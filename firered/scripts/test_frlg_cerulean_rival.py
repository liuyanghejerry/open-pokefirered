"""The Cerulean milestone follows the original flag and finishes its gift scene."""
from contextlib import ExitStack
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

import playthrough_frlg as p


class NativeRival:
    def __init__(self, *, give_item=True, prize=288):
        self.give_item, self.prize = give_item, prize
        self.item = 0
        self.events = []
        self.state = {'map': 'CeruleanCity', 'mode': 'overworld',
                      'party': [{'sp': 'CHARMELEON', 'hp': 64, 'max': 64}],
                      'flags': [], 'bag': [], 'money': 1496,
                      'script': None, 'locked': False}
        self.d = SimpleNamespace(press=self.press)

    def st(self):
        return self.state

    def pos(self):
        return 'CeruleanCity', 23, 6

    def nav_to(self, *args, **kwargs):
        pass

    def face(self, direction):
        pass

    def step(self, frames):
        pass

    def press(self, button):
        assert button == 'up'
        if 'FLAG_GOT_FAME_CHECKER' not in self.state['flags']:
            self.state['mode'] = 'battle'

    def in_battle_chain(self, state=None):
        return (state or self.state)['mode'] == 'battle'

    def battle_state(self):
        return {'foe': 'PIDGEOTTO', 'foe_lv': 17, 'phase': 'menu', 'hp': 64, 'max': 64}

    def finish_battle(self):
        self.events.append('battle')
        # The original scene sets this before giveitem and its exit movement.
        self.state.update(mode='overworld', flags=['FLAG_GOT_FAME_CHECKER'],
                          script='CeruleanCity_EventScript_Rival', locked=True)
        self.state['money'] += self.prize

    def finish_scene(self):
        self.events.append('gift')
        self.item = int(self.give_item)
        self.state.update(script=None, locked=False,
                          bag=['FAME_CHECKERx1'] if self.item else [])
        return True

    def bag_count(self, item):
        assert item == 'FAME_CHECKER'
        return self.item


class CeruleanRival(unittest.TestCase):
    def run_leg(self, game, milestone):
        with ExitStack() as stack:
            for name in ('pocket_to_cerulean', 'heal_at_center', 'leave_center'):
                stack.enter_context(patch.object(p, name))
            stack.enter_context(patch.object(p, 'fight', side_effect=lambda *a, **k: game.finish_battle()))
            stack.enter_context(patch.object(p, 'clear_prompts', side_effect=lambda g: g.finish_scene()))
            p.m11_rival(game, milestone, resume='m11b_trainee')

    def test_native_completion_waits_for_the_gift_and_exit_without_legacy_alias(self):
        game = NativeRival()
        milestone = Mock(side_effect=lambda *a: game.events.append('milestone'))
        self.run_leg(game, milestone)
        self.assertEqual(game.events, ['battle', 'gift', 'milestone'])
        self.assertNotIn('cerulean_rival_done', game.st()['flags'])
        self.assertEqual(game.item, 1)
        self.assertEqual(game.st()['money'], 1784)
        milestone.assert_called_once_with('m11', game.st())

    def test_flag_alone_does_not_replace_the_real_gift(self):
        milestone = Mock()
        with self.assertRaisesRegex(AssertionError, 'FAME CHECKER'):
            self.run_leg(NativeRival(give_item=False), milestone)
        milestone.assert_not_called()

    def test_gift_alone_does_not_replace_the_battle_prize(self):
        milestone = Mock()
        with self.assertRaisesRegex(AssertionError, 'prize did not land'):
            self.run_leg(NativeRival(prize=0), milestone)
        milestone.assert_not_called()


if __name__ == '__main__':
    unittest.main()
