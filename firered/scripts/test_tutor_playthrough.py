"""Native tutor results and Move Reminder inputs must match the selected lesson."""

from copy import deepcopy
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, call, patch

import tutor_playthrough as tutor


class TutorLessonResults(unittest.TestCase):
    def completed_lesson(self, before, after):
        flag = 'FLAG_TUTOR_SEISMIC_TOSS'
        state = {'party': [{'sp': 'MANKEY', 'moves': before}], 'flags': []}

        def confirm(button):
            self.assertEqual(button, 'a')
            state.update(party=[{'sp': 'MANKEY', 'moves': after}], flags=[flag],
                         mode='overworld', locked=False)

        return SimpleNamespace(st=lambda: state, face=Mock(), tap=Mock(side_effect=confirm))

    def test_completed_lesson_fills_free_slot_or_replaces_selected_full_slot(self):
        for before, after, forget in [
            (['SCRATCH', 'LEER', 'LOW_KICK'],
             ['SCRATCH', 'LEER', 'LOW_KICK', 'SEISMIC_TOSS'], 0),
            (['SCRATCH', 'LEER', 'LOW_KICK'],
             ['SCRATCH', 'LEER', 'LOW_KICK', 'SEISMIC_TOSS'], 3),
            (['SCRATCH', 'LEER', 'LOW_KICK', 'FOCUS_ENERGY'],
             ['SEISMIC_TOSS', 'LEER', 'LOW_KICK', 'FOCUS_ENERGY'], 0),
        ]:
            with self.subTest(before=before, forget=forget):
                game = self.completed_lesson(before, after)
                tutor.teach(game, 'MANKEY', 'SEISMIC_TOSS', forget, 'FLAG_TUTOR_SEISMIC_TOSS')

    def test_completion_flag_does_not_hide_the_wrong_move_result(self):
        for before, after in [
            (['SCRATCH', 'LEER', 'LOW_KICK'],
             ['SEISMIC_TOSS', 'LEER', 'LOW_KICK']),
            (['SCRATCH', 'LEER', 'LOW_KICK', 'FOCUS_ENERGY'],
             ['SCRATCH', 'SEISMIC_TOSS', 'LOW_KICK', 'FOCUS_ENERGY']),
        ]:
            with self.subTest(before=before):
                game = self.completed_lesson(before, after)
                with self.assertRaisesRegex(AssertionError, 'wrong move or party member'):
                    tutor.teach(game, 'MANKEY', 'SEISMIC_TOSS', 0, 'FLAG_TUTOR_SEISMIC_TOSS')


class RelearnerInputs(unittest.TestCase):
    def lesson(self, counts, remaining, *, cancel_b=False, early_charge=False,
               wrong_receipt=False, other_item_change=False):
        def bag(values):
            return ['HYPER_POTIONx7'] + [f'{name}x{count}' for name, count in
                zip(('TINY_MUSHROOM', 'BIG_MUSHROOM'), values) if count]
        initial = {'party': [{'sp': 'CHARIZARD', 'moves': ['SCRATCH', 'CUT', 'STRENGTH', 'METAL_CLAW']}],
                   'bag': bag(counts)}
        waiting = dict(initial, move_relearner_native={'scene': 'Summary'},
                       menu={'state': 'summary', 'locked': False, 'summary_cursor': 0,
                             'summary_selection_task': {'input_ready': False}})
        ready = deepcopy(waiting)
        ready['menu']['summary_selection_task']['input_ready'] = True
        learned = {'party': [{'sp': 'CHARIZARD', 'moves': ['DRAGON_RAGE', 'CUT', 'STRENGTH', 'METAL_CLAW']}],
                   'bag': bag(counts), 'mode': 'overworld', 'locked': True}
        final = dict(learned, bag=bag(remaining), locked=False)
        if other_item_change:
            final['bag'][0] = 'HYPER_POTIONx6'
        states = [initial, waiting, ready, learned, learned]
        observed_counts = list(counts)
        mixed = counts[0] >= 2 and counts[1] >= 1
        if mixed:
            menu = dict(learned, mchoice={'rows': 2, 'cursor': 0,
                         'items': ['2 TINYMUSHROOMS', '1 BIG MUSHROOM']})
            states.extend([menu, dict(menu, mchoice=None) if cancel_b else menu, menu])
            if remaining[1] < counts[1]:
                moved = deepcopy(menu)
                moved['mchoice']['cursor'] = 1
                states.append(moved)
            observed_counts.extend([counts[0] - 2, counts[1]] if early_charge else counts)
            observed_counts.extend(counts)
        states.append(final)
        observed_counts.extend(remaining)
        game = SimpleNamespace(st=Mock(side_effect=states), step=Mock(), tap=Mock(),
                               bag_count=Mock(side_effect=observed_counts))
        def scene(g, texts, braille, **kwargs):
            if kwargs.get('stop_when'):
                self.assertTrue(kwargs['stop_when'](menu))
            else:
                texts.append('Wrong receipt' if wrong_receipt else
                    'RED handed over two\nTINYMUSHROOMS in exchange.'
                    if remaining[0] < counts[0] else
                    'RED handed over one\nBIG MUSHROOM in exchange.')
        return game, scene

    def run_lesson(self, game, scene, payment):
        with patch.object(tutor, 'scene', side_effect=scene), patch.object(
                tutor, 'relearner_wait', return_value={
                    'mon': 0, 'moves': ['DRAGON_RAGE'], 'selected': 0}):
            return tutor.finish_relearning(game, 'CHARIZARD', 'DRAGON_RAGE', 0, payment=payment)

    def test_summary_native_gate_and_all_original_payment_branches(self):
        for counts, remaining, payment, buttons in [
            ((0, 1), (0, 0), None, ['a']),
            ((4, 0), (2, 0), None, ['a']),
            ((4, 1), (2, 1), 'TINY_MUSHROOM', ['a', 'b', 'a']),
            ((4, 1), (4, 0), 'BIG_MUSHROOM', ['a', 'b', 'down', 'a']),
        ]:
            with self.subTest(counts=counts, payment=payment):
                game, scene = self.lesson(counts, remaining)
                self.assertTrue(self.run_lesson(game, scene, payment))
                game.step.assert_called_once_with(4)
                self.assertEqual(game.tap.call_args_list, [call(key, gap=1) for key in buttons])

    def test_learned_move_cannot_escape_payment_with_b(self):
        game, scene = self.lesson((4, 1), (2, 1), cancel_b=True)
        with self.assertRaisesRegex(AssertionError, 'B cannot cancel payment'):
            self.run_lesson(game, scene, 'TINY_MUSHROOM')

    def test_early_or_duplicate_charge_cannot_count_as_success(self):
        for counts, remaining, payment, options, message in [
            ((4, 1), (2, 1), 'TINY_MUSHROOM', {'early_charge': True}, 'before its selection'),
            ((4, 0), (0, 0), None, {}, 'exactly once'),
        ]:
            with self.subTest(options=options):
                game, scene = self.lesson(counts, remaining, **options)
                with self.assertRaisesRegex(AssertionError, message):
                    self.run_lesson(game, scene, payment)

    def test_two_materials_require_an_explicit_choice_before_teaching(self):
        game, scene = self.lesson((4, 1), (2, 1))
        with self.assertRaisesRegex(AssertionError, 'choose an available'):
            self.run_lesson(game, scene, None)
        game.tap.assert_not_called()

    def test_receipt_and_other_bag_items_are_checked(self):
        for options, message in [({'wrong_receipt': True}, 'payment receipt'),
                                  ({'other_item_change': True}, 'other bag items')]:
            with self.subTest(options=options):
                game, scene = self.lesson((4, 0), (2, 0), **options)
                with self.assertRaisesRegex(AssertionError, message):
                    self.run_lesson(game, scene, None)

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
