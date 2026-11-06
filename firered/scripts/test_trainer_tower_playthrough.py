"""Inventory and menu evidence must not accept a lossy Tower battle return."""

from copy import deepcopy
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
