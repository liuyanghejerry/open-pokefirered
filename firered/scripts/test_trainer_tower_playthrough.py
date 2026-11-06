"""Inventory and menu evidence must not accept a lossy Tower battle return."""

from copy import deepcopy
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch
import trainer_tower_playthrough as tower


def saved():
    return {'money': 40088,
            'bag': {'slots': [['HM03', 1], ['RAINBOW_PASS', 1], ['HYPER_POTION', 7], ['ULTRA_BALL', 19]]},
            'party': [{'ot_id': 7, 'personality': 11, 'species': 'MEWTWO', 'level': 70,
                       'exp': 428750, 'evs': [0, 0, 0, 0, 0, 3]}]}


class TowerEvidence(unittest.TestCase):
    def test_mart_restock_stays_within_actual_money_after_a_long_challenge(self):
        money, bag, purchases = [10088], {}, []
        game = SimpleNamespace(pos=lambda: (tower.LOBBY, 14, 11),
                               st=lambda: {'money': money[0]},
                               bag_count=lambda item: bag.get(item, 0),
                               face=lambda direction: None, tap=lambda key: None,
                               shop_close=lambda: None)

        def buy(item, quantity):
            cost = tower.item_price(item) * quantity
            self.assertLessEqual(cost, money[0], 'the native chooser caps unaffordable quantities')
            money[0] -= cost
            bag[item] = bag.get(item, 0) + quantity
            purchases.append((item, quantity))

        game.shop_buy = buy
        with patch.object(tower.p, 'walk'), patch.object(tower, 'scene'):
            tower.stock_medicine(game)
            self.assertEqual(bag, {'HYPER_POTION': 3, 'REVIVE': 3, 'FULL_HEAL': 3})
            self.assertEqual(money[0], 188)
            tower.stock_medicine(game)
        self.assertEqual(len(purchases), 3, 'no further affordable purchases remain')

    def test_knockout_evidence_requires_three_trainers_not_one_three_mon_team(self):
        for names in [('ONE', 'ONE', 'ONE'), ('ONE', 'TWO', 'THREE')]:
            with self.subTest(names=names):
                run = {'mode': 2, 'floors_cleared': 0}
                game = SimpleNamespace(pos=lambda: ('TrainerTower_1F', 10, 13),
                                       st=lambda: {'tower': run}, in_battle_chain=lambda *args: False)
                inventory = saved()
                inventory['party'][0]['is_egg'] = False
                inventory.update(tower_records=[], tower_prize_modes=[])

                def battles(g, *, observe, **kwargs):
                    for foe, trainer in zip(('MAGBY', 'TOGEPI', 'SMOOCHUM'), names):
                        observe({'battle': {'foe': foe, 'foe_lv': 70, 'trainer': trainer}})
                    run['floors_cleared'] = 1

                def walk(g, x, y, *, battle_handler):
                    battle_handler(g)

                with patch.object(tower.p, 'walk', side_effect=walk), \
                     patch.object(tower.p, 'road_battle', side_effect=battles), \
                     patch.object(tower.p, 'road_item', return_value=None), \
                     patch.object(tower.island, 'saved', return_value=inventory), \
                     patch.object(tower, 'scene'):
                    if len(set(names)) == 1:
                        with self.assertRaisesRegex(AssertionError, 'number of original trainer encounters'):
                            tower.challenge_floor(game, 1)
                    else:
                        self.assertEqual(tower.challenge_floor(game, 1), ['MAGBY', 'TOGEPI', 'SMOOCHUM'])

    def test_save_waits_for_a_consumed_start_edge_and_menu_entry_lock(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            slot = root / 'save.json'
            slot.write_text(json.dumps({'game_stats': [['GAME_STAT_SAVED_GAME', 7]]}))
            game = SimpleNamespace(proc=SimpleNamespace(pid=123), save_path=slot,
                                   starts=0, mode='overworld', locked=0, selected=False)
            keys = []

            def state():
                return {'mode': game.mode, 'menu': None if game.mode == 'overworld' else {
                    'state': 'root', 'root_items': ['POKéMON', 'BAG', 'SAVE', 'EXIT'],
                    'cursor': 0, 'entry': None, 'locked': game.locked > 0}}

            def tap(key):
                keys.append(key)
                if key == 'start':
                    game.starts += 1
                    if game.starts == 2:
                        game.mode, game.locked = 'menu', 12
                elif key == 'a':
                    self.assertTrue(game.selected)
                    self.assertEqual(game.locked, 0)
                    slot.write_text(json.dumps({'game_stats': [['GAME_STAT_SAVED_GAME', 8]]}))
                    game.mode = 'overworld'
                else:
                    self.fail(f'unexpected early menu input: {key}')

            def select(action):
                self.assertEqual(action, 'SAVE')
                self.assertEqual(game.locked, 0)
                game.selected = True

            game.st, game.tap, game.menu_action_to = state, tap, select
            game.step = lambda frames: setattr(game, 'locked', max(0, game.locked - frames))
            # Only the process-directory observation is stubbed; SAVE still
            # writes and reads a real private file through the menu action.
            with patch.object(tower, 'Path', return_value=SimpleNamespace(resolve=lambda: root)):
                result = tower.save_with_menu(game)
            self.assertEqual(dict(result['game_stats'])['GAME_STAT_SAVED_GAME'], 8)
            self.assertEqual(keys, ['start', 'start', 'a'])

    def test_idle_lobby_warp_waits_for_the_pending_loss_greeting(self):
        game = SimpleNamespace(frame=0)
        game.pos = lambda: (tower.LOBBY, 9, 8 if game.frame == 2 else 7)
        game.st = lambda: {'tower': {'has_lost': game.frame == 0}}
        waits = []

        def step(frames):
            waits.append(frames)
            game.frame += frames

        def greeting(g, texts, braille):
            if g.frame == 1:
                texts.append('Please come back and try again!')
                g.frame = 2

        game.step = step
        texts = []
        with patch.object(tower, 'scene', side_effect=greeting):
            tower.finish_loss_return(game, texts)
        self.assertEqual(waits, [1])
        self.assertEqual(texts, ['Please come back and try again!'])

    def test_warp_alone_cannot_prove_failure_recovery(self):
        game = SimpleNamespace(pos=lambda: (tower.LOBBY, 9, 7),
                               st=lambda: {'tower': {'has_lost': True}}, step=lambda frames: None)
        with patch.object(tower, 'scene'), self.assertRaisesRegex(AssertionError, 'loss greeting'):
            tower.finish_loss_return(game, [])

    def test_spent_medicine_is_allowed_without_changing_critical_items(self):
        before = saved()
        after = deepcopy(before)
        after['bag']['slots'][2][1] = 6
        tower.check_battle_inventory(before, after)

    def test_default_battle_bag_is_not_the_players_inventory(self):
        after = saved()
        after['bag']['slots'] = [['POTION', 3], ['ANTIDOTE', 2], ['PARALYZE_HEAL', 1], ['POKE_BALL', 5]]
        with self.assertRaises(AssertionError):
            tower.check_battle_inventory(saved(), after)

    def test_no_money_or_growth_can_be_awarded_by_the_tower(self):
        for field in ('money', 'level', 'exp', 'evs'):
            with self.subTest(field=field):
                after = saved()
                if field == 'money':
                    after[field] += 100
                elif field == 'evs':
                    after['party'][0][field][0] += 1
                else:
                    after['party'][0][field] += 1
                with self.assertRaises(AssertionError):
                    tower.check_battle_inventory(saved(), after)

    def test_an_unused_ball_cannot_be_spent_in_a_trainer_battle(self):
        after = saved()
        after['bag']['slots'][-1][1] -= 1
        with self.assertRaisesRegex(AssertionError, 'unused item'):
            tower.check_battle_inventory(saved(), after)

    def test_an_empty_medicine_stack_can_disappear_but_cannot_be_refilled(self):
        after = saved()
        after['bag']['slots'].pop(2)
        tower.check_battle_inventory(saved(), after)
        with self.assertRaisesRegex(AssertionError, 'invented medicine'):
            tower.check_battle_inventory(after, saved())

    def test_a_different_individual_cannot_replace_the_saved_party_member(self):
        after = saved()
        after['party'][0]['personality'] += 1
        with self.assertRaises(AssertionError):
            tower.check_battle_inventory(saved(), after)

    def test_cancel_uses_b_on_the_expected_mode_menu(self):
        keys = []
        game = SimpleNamespace(st=lambda: {'mchoice': {'items': list(tower.MODES), 'cursor': 0}},
                               tap=keys.append)
        with patch.object(tower, 'scene'):
            tower.choose(game, [], tower.MODES, None)
        self.assertEqual(keys, ['b'])

    def test_an_unrelated_menu_cannot_be_answered_by_row_number(self):
        keys = []
        game = SimpleNamespace(st=lambda: {'mchoice': {'items': ['YES', 'NO'], 'cursor': 0}},
                               tap=keys.append)
        with patch.object(tower, 'scene'), self.assertRaisesRegex(AssertionError, 'unexpected tower menu'):
            tower.choose(game, [], tower.MODES, 'SINGLE')
        self.assertEqual(keys, [])


if __name__ == '__main__':
    unittest.main()
