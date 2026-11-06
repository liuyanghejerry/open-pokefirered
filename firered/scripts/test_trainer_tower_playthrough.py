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
    def test_elevator_accepts_walking_friendship_but_preserves_party_during_the_ride(self):
        for damaged in (False, True):
            with self.subTest(damaged_during_ride=damaged):
                before = saved()
                before.update(tower_records=[[0, 117238]], tower_prize_modes=[0])
                before['party'][0].update(friendship=70, hp=100)
                at_console = deepcopy(before)
                at_console['party'][0]['friendship'] = 71
                after = deepcopy(at_console)
                if damaged:
                    after['party'][0]['hp'] -= 1
                position = [('TrainerTower_Roof', 9, 8)]
                game = SimpleNamespace(pos=lambda: position[0], st=lambda: {},
                                       face=lambda direction: None, tap=lambda button: None,
                                       step=lambda frames: None)

                def ride(*args):
                    position[0] = (tower.LOBBY, 17, 10)

                with patch.object(tower.p, 'enter_warp'), patch.object(tower.p, 'walk'), \
                     patch.object(tower, 'choose', side_effect=ride), patch.object(tower, 'scene'), \
                     patch.object(tower.island, 'saved', side_effect=[before, at_console, after]):
                    if damaged:
                        with self.assertRaisesRegex(AssertionError, 'ride.*party'):
                            tower.roof_to_lobby(game)
                    else:
                        tower.roof_to_lobby(game)

    def full_roof_saves(self):
        catalog = json.loads((tower.p.ROOT / 'assets/items.json').read_text())
        names = [item['name'] for item in catalog if item['pocket'] == 'ITEMS'
                 and item['name'] not in ('NONE', 'UP_GRADE')
                 and not item['name'].startswith('ITEM_')]
        before = saved()
        before['bag']['slots'] = [[name, 1] for name in names[:42]]
        before['tower_prize_modes'] = [1]
        before['tower_records'] = [[1, 120]]
        before['tower_challenge'] = {'mode': 0, 'floors_cleared': 8, 'clock_frames': 79,
                                     'spoke_to_owner': False, 'received_prize': False,
                                     'checked_final_time': False}
        after = deepcopy(before)
        after['tower_challenge'].update(clock_frames=80, spoke_to_owner=True, checked_final_time=True)
        after['tower_records'].append([0, 80])
        return before, after

    def test_full_pocket_keeps_the_prize_pending_but_records_the_clear_time(self):
        before, after = self.full_roof_saves()
        tower.check_roof_prize(before, after, expect_full=True)
        after['tower_records'] = before['tower_records']
        with self.assertRaisesRegex(AssertionError, 'actual clear time'):
            tower.check_roof_prize(before, after, expect_full=True)

    def test_full_pocket_refusal_cannot_set_either_prize_receipt(self):
        for receipt in ('challenge', 'modes'):
            with self.subTest(receipt=receipt):
                before, after = self.full_roof_saves()
                if receipt == 'challenge':
                    after['tower_challenge']['received_prize'] = True
                else:
                    after['tower_prize_modes'].append(0)
                with self.assertRaisesRegex(AssertionError, 'prize'):
                    tower.check_roof_prize(before, after, expect_full=True)

    def test_full_pocket_cannot_receive_or_replace_an_item(self):
        before, after = self.full_roof_saves()
        after['bag']['slots'][-1] = ['UP_GRADE', 1]
        with self.assertRaisesRegex(AssertionError, 'preserve the actual bag'):
            tower.check_roof_prize(before, after, expect_full=True)

    def test_an_existing_prize_stack_is_not_a_full_pocket_refusal(self):
        before, after = self.full_roof_saves()
        before['bag']['slots'][0] = ['UP_GRADE', 1]
        with self.assertRaisesRegex(AssertionError, 'new ITEMS slot'):
            tower.check_roof_prize(before, after, expect_full=True)

    def test_making_room_delivers_one_pending_prize_without_changing_the_record(self):
        _, before = self.full_roof_saves()
        before['bag']['slots'].pop()
        after = deepcopy(before)
        after['bag']['slots'].append(['UP_GRADE', 1])
        after['tower_prize_modes'].append(0)
        after['tower_challenge']['received_prize'] = True
        tower.check_roof_prize(before, after)
        tower.check_roof_prize(after, deepcopy(after))

    def test_repeated_challenge_retains_the_prize_receipt_and_only_improves_the_record(self):
        _, before = self.full_roof_saves()
        before['tower_prize_modes'].append(0)
        before['tower_challenge'].update(received_prize=True, spoke_to_owner=False,
                                         checked_final_time=False)
        for elapsed, expected in ((95, 80), (60, 60)):
            with self.subTest(elapsed=elapsed):
                after = deepcopy(before)
                after['tower_challenge'].update(clock_frames=elapsed, spoke_to_owner=True,
                                                checked_final_time=True)
                after['tower_records'][-1][1] = expected
                tower.check_roof_prize(before, after)
                after['bag']['slots'].append(['UP_GRADE', 1])
                with self.assertRaisesRegex(AssertionError, 'only once per mode'):
                    tower.check_roof_prize(before, after)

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
