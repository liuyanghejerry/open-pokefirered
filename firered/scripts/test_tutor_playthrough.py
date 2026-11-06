"""Native Move Reminder inputs must respect ownership and the selected lesson."""

from types import SimpleNamespace
import unittest
from unittest.mock import Mock, call, patch

import tutor_playthrough as tutor


class RelearnerInputs(unittest.TestCase):
    def test_deleter_waits_for_native_summary_and_returns_to_final_confirmation(self):
        party = [{'sp': 'MEWTWO', 'moves': ['PSYCHIC', 'STRENGTH']}]
        def summary(ready):
            return {'party': party, 'move_deleter_native': {'mon': 0, 'scene': 'Summary'},
                    'menu': {'state': 'summary', 'locked': False, 'summary_cursor': 1,
                             'summary_selection_task': {'input_ready': ready}}}
        returned = {'party': party, 'field_interaction': {'yes_no': {'input_ready': True}}}
        game = SimpleNamespace(st=Mock(side_effect=[{'party': party}, {'party': party},
            summary(False), summary(True), summary(False), returned, returned, returned]),
            step=Mock(), tap=Mock())
        with patch.object(tutor, 'scene') as scene:
            tutor.deleter_select(game, 'MEWTWO', 'STRENGTH')
        self.assertEqual(game.step.call_args_list, [call(4), call(4)])
        # Only select the Summary row. The caller still decides the final YES/NO.
        game.tap.assert_called_once_with('a', gap=1)
        self.assertTrue(scene.call_args.kwargs['stop_when'](returned))

    def test_deleter_refuses_a_different_summary_member(self):
        state = {'party': [{'sp': 'MEWTWO', 'moves': ['PSYCHIC', 'STRENGTH']}],
                 'move_deleter_native': {'mon': 1, 'scene': 'Summary'}}
        game = SimpleNamespace(st=lambda: state, step=Mock(), tap=Mock())
        with self.assertRaisesRegex(AssertionError, 'selected member'):
            tutor.deleter_select(game, 'MEWTWO', 'STRENGTH')
        game.tap.assert_not_called()

    def test_wait_does_not_press_through_entry_or_running_text(self):
        hosts = [
            {'stage': 9, 'ready': False, 'printer': {'waiting_new_ab': False}},
            {'stage': 9, 'ready': False, 'printer': {'waiting_new_ab': True}},
            {'stage': 9, 'ready': True, 'yes_no': 0},
        ]
        game = SimpleNamespace(st=Mock(side_effect=[{'move_relearner_native': h} for h in hosts]),
                               step=Mock(), tap=Mock())
        self.assertEqual(tutor.relearner_wait(game, 9), hosts[-1])
        game.step.assert_called_once_with(4)
        game.tap.assert_called_once_with('a', gap=1)

    def test_scrolled_move_list_uses_the_absolute_row(self):
        moves = ['HEAT_WAVE', 'GROWL', 'EMBER', 'SMOKESCREEN', 'SCARY_FACE',
                 'FLAMETHROWER', 'WING_ATTACK', 'SLASH', 'DRAGON_RAGE', 'FIRE_SPIN']
        confirmation = {'stage': 9, 'ready': True, 'yes_no': 0}
        hosts = [{'moves': moves, 'scroll': 4, 'row': 3},
                 {'moves': moves, 'scroll': 4, 'row': 4}, confirmation]
        game = SimpleNamespace(tap=Mock())
        with patch.object(tutor, 'relearner_wait', side_effect=hosts):
            self.assertEqual(tutor.relearner_move(game, 'DRAGON_RAGE'), confirmation)
        self.assertEqual(game.tap.call_args_list, [call('down', gap=1), call('a', gap=1)])

    def test_wrong_member_or_move_cannot_be_confirmed_and_charged(self):
        party = [{'sp': 'CHARIZARD', 'moves': ['SCRATCH', 'CUT', 'STRENGTH', 'METAL_CLAW']}]
        for mon, moves in [(1, ['DRAGON_RAGE']), (0, ['EMBER'])]:
            with self.subTest(mon=mon, moves=moves):
                game = SimpleNamespace(st=lambda: {'party': party}, tap=Mock(),
                                       bag_count=lambda name: int(name == 'BIG_MUSHROOM'))
                with patch.object(tutor, 'relearner_wait', return_value={
                        'mon': mon, 'moves': moves, 'selected': 0}):
                    with self.assertRaisesRegex(AssertionError, 'actual member and selected move'):
                        tutor.finish_relearning(game, 'CHARIZARD', 'DRAGON_RAGE', 0)
                game.tap.assert_not_called()


if __name__ == '__main__':
    unittest.main()
