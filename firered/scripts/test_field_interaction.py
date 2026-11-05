"""Driver regression cases for observed field ownership and raw transcripts."""
import unittest
import frlg
from field_text_snapshot import decode_field_text


def state(*, script=None, printer=None, source=None, **interaction):
    return {'mode': 'dialog' if printer else 'overworld', 'script': script,
            'locked': bool(script), 'native_field_message': {
                'script_owner': 'Native' if source else None,
                'source': source, 'printer': printer},
            'field_interaction': interaction}


class Timeline:
    interact = frlg.Game.interact

    def __init__(self, rows):
        self.rows, self.frame, self.presses = rows, 0, []
        self.d = self

    def st(self):
        return self.rows[min(self.frame, len(self.rows)-1)]

    def in_battle_chain(self):
        return False

    def step(self, n):
        self.frame += n

    def tap(self, key, gap):
        self.presses.append((self.frame, key))
        self.frame += 1 + gap

    def drive(self, buttons, frames):
        self.presses.append((self.frame, tuple(buttons), frames))
        self.frame += frames


class FieldInteraction(unittest.TestCase):
    def test_actual_raw_text_survives_movement_gap_and_retained_window(self):
        first = {'raw': [187, 254, 188, 255], 'active': True}
        second = {'raw': [189, 255], 'active': False}
        g = Timeline([
            state(),
            state(script='NPC', printer=first, source='First'),
            state(script='NPC', printer=first, source='First'),
            state(script='NPC', printer=first, source='First', terminal_button=True),
            state(script='NPC'), state(script='NPC', wait='Movement'),
            state(script='NPC', printer=second, source='Second', terminal_button=True),
            state(script='NPC'),
            state(printer=second, source='Second'),
        ])
        # Completed window may remain, but genuine unlocked field returns.
        g.rows[-1]['mode'] = 'overworld'
        self.assertEqual(g.interact(), 'A B C')
        self.assertEqual(g.presses, [(0, 'a'), (3, 'a'), (6, 'a')])

    def test_yesno_waits_for_actual_task_input_readiness(self):
        p = {'raw': [172, 255], 'active': False}
        rows = [state(script='Q', printer=p, source='Question',
                      yes_no={'input_ready': False, 'timer': n}) for n in range(5)]
        rows += [state(script='Q', printer=p, source='Question',
                       yes_no={'input_ready': True, 'timer': 5}), state(script='Q'), state()]
        g = Timeline(rows)
        self.assertEqual(g.interact(), '?')
        self.assertEqual(g.presses, [(5, 'a')])

    def test_legacy_yesno_menu_is_acknowledged_without_a_dialogue_object(self):
        prompt = state(script='Nurse', wait='Multichoice')
        prompt['mode'] = 'dialog'
        prompt['mchoice'] = {'items': ['YES', 'NO'], 'cursor': 0, 'rows': 2}
        g = Timeline([prompt, state(script='Nurse'), state()])
        self.assertEqual(g.interact(), '')
        self.assertEqual(g.presses, [(0, 'a')])

    def test_legacy_yesno_stop_at_choice_leaves_selection_to_caller(self):
        prompt = state(script='Nurse', wait='Multichoice')
        prompt['mode'] = 'dialog'
        prompt['mchoice'] = {'items': ['YES', 'NO'], 'cursor': 1, 'rows': 2}
        g = Timeline([prompt])
        self.assertEqual(g.interact(stop_at_choice=True), '')
        self.assertEqual(g.presses, [])
        self.assertEqual(g.frame, 0)

    def test_general_legacy_menu_is_not_guessed_as_yes(self):
        prompt = state(script='NPC', wait='Multichoice')
        prompt['mode'] = 'dialog'
        prompt['mchoice'] = {'items': ['TRADE', 'BATTLE', 'CANCEL'], 'cursor': 0}
        g = Timeline([prompt])
        with self.assertRaisesRegex(AssertionError, 'explicit selection'):
            g.interact()
        self.assertEqual(g.presses, [])

        self.assertEqual(g.interact(stop_at_choice=True), '')
        self.assertEqual(g.presses, [])

    def test_stop_at_choice_waits_for_ready_without_answering(self):
        p = {'raw': [172, 255], 'active': False}
        rows = [state(script='Q', printer=p, source='Question',
                      yes_no={'input_ready': False, 'timer': n}) for n in range(5)]
        rows += [state(script='Q', printer=p, source='Question',
                       yes_no={'input_ready': True, 'timer': 5})]
        g = Timeline(rows)
        self.assertEqual(g.interact(stop_at_choice=True), '?')
        self.assertEqual(g.frame, 5)
        self.assertEqual(g.presses, [])

    def test_acceleration_stops_at_inactive_printer_and_preserves_choice(self):
        p = {'raw': [172, 255], 'active': True, 'state': 'Glyph', 'delay': 2}
        g = Timeline([
            state(script='Q', printer=p, source='Question'),
            state(script='Q', printer={**p, 'delay': 0, 'sped_up': True}, source='Question'),
            state(script='Q', printer={**p, 'active': False}, source='Question',
                  yes_no={'input_ready': False, 'timer': 0}),
            state(script='Q', printer={**p, 'active': False}, source='Question',
                  yes_no={'input_ready': True, 'timer': 5})])
        self.assertEqual(g.interact(accelerate=True, stop_at_choice=True), '?')
        self.assertEqual(g.presses, [(0, ('a',), 1), (1, ('a',), 1)])
        self.assertEqual(g.frame, 3)

    def test_active_printer_receives_no_ack_until_real_wait(self):
        p = {'raw': [187, 255], 'active': True}
        g = Timeline([state(script='NPC', printer=p, source='Source')]*10 + [
            state(script='NPC', printer={**p, 'waiting_new_ab': True}, source='Source'),
            state(script='NPC'), state()])
        self.assertEqual(g.interact(), 'A')
        self.assertEqual(g.presses, [(10, 'a')])

    def test_sight_is_field_script_ownership_until_battle_handoff(self):
        sight = state(script='Trainer')
        sight['mode'] = 'sight'
        speech = state(script='Trainer', source='Intro',
                       printer={'raw': [187, 255]}, terminal_button=True)
        battle = state()
        battle['mode'] = 'trainer_intro'
        g = Timeline([sight, sight, speech, state(script='Trainer'), battle])
        self.assertEqual(g.interact(), 'A')
        self.assertEqual(g.presses, [(2, 'a')])

    def test_immediate_screen_handoff_needs_no_observed_dialogue(self):
        # A short script can hand control away within the initial tap's two
        # callbacks, before the driver samples a printer or field lock.
        for mode in ('battle', 'trainer_intro', 'menu', 'hall_of_fame'):
            with self.subTest(mode=mode):
                owner = state()
                owner['mode'] = mode
                g = Timeline([state(), owner, owner])
                self.assertEqual(g.interact(frame_budget=7), '')
                self.assertEqual(g.presses, [(0, 'a')])
                self.assertEqual(g.frame, 2)

    def test_page_scene_keeps_native_transcript_without_decorative_dialogue(self):
        from playthrough_frlg import page_scene
        g = Timeline([state(script='Gift', source='Receipt',
                            printer={'raw': [187, 255]}, terminal_button=True),
                      state(script='Gift'), state()])
        self.assertEqual(page_scene(g), 'A')
        self.assertEqual(g.presses, [(0, 'a')])

    def test_page_scene_reads_raw_script_when_mode_is_overworld(self):
        from playthrough_frlg import page_scene
        prompt = state(script='Miguel', source='Intro',
                       printer={'raw': [187, 255]}, terminal_button=True)
        prompt['mode'] = 'overworld'
        g = Timeline([prompt, state(script='Miguel'), state()])
        self.assertEqual(page_scene(g), 'A')
        self.assertEqual(g.presses, [(0, 'a')])

    def test_navigation_reads_raw_owned_script_before_accepting_goal(self):
        class Navigation:
            nav_to = frlg.Game.nav_to
            def __init__(self):self.phase=0;self.whiteouts=0;self.events=[]
            def st(self):
                s=state(script='Miguel' if self.phase==0 else None,
                        source='Intro' if self.phase==0 else None)
                s.update(map='MtMoon_B2F',x=13,y=12,moving=False)
                return s
            def in_battle_chain(self,s=None):return False
            def interact(self):self.events.append('read');self.phase=1
            def grid(self):
                if not self.phase:raise AssertionError('planned while raw field text owned input')
                return {}
        g=Navigation();g.nav_to(13,12);self.assertEqual(g.events,['read'])

    def test_scene_pager_returns_at_rival_battle_handoff(self):
        from playthrough_frlg import page_scene
        for mode in ('battle', 'dbattle', 'encounter', 'trainer_intro'):
            with self.subTest(mode=mode):
                snapshot = state(script='Rival', source='RivalIntro',
                                 printer={'raw': [187, 255], 'active': False})
                snapshot['mode'] = mode
                g = Timeline([snapshot])
                self.assertEqual(page_scene(g, budget=3), '')
                self.assertEqual(g.frame, 0)
                self.assertEqual(g.presses, [])

    def test_retained_rival_intro_does_not_own_battle_input(self):
        from playthrough_frlg import clear_prompts
        # Observed at the genuine Cerulean ambush: ScriptWait::Battle keeps
        # the original intro window and owner, while Battle owns the pad.
        for mode in ('battle', 'dbattle', 'encounter', 'trainer_intro'):
            with self.subTest(mode=mode):
                snapshot = state(script='CeruleanCity_EventScript_RivalTriggerMid',
                                 source='CeruleanCity_Text_RivalIntro',
                                 printer={'raw': [187, 255], 'active': False})
                snapshot['mode'] = mode
                snapshot['field_interaction']['wait'] = 'Battle("RIVAL_CERULEAN_SQUIRTLE")'
                self.assertFalse(frlg.script_dialogue_active(snapshot))
                class Driver:
                    def st(self):return snapshot
                    def interact(self):raise AssertionError('field A sent during battle')
                self.assertFalse(clear_prompts(Driver()))

    def test_page_scene_waits_for_movement_before_bare_button_predicate(self):
        from playthrough_frlg import page_scene
        g = Timeline([state(script='NPC', wait='Movement')]*4 + [
            state(script='NPC', terminal_button=True), state(script='NPC'), state()])
        self.assertEqual(page_scene(g), '')
        self.assertEqual(g.presses, [(4, 'a')])

    def test_script_fault_and_callback_timeout_are_not_success(self):
        with self.assertRaisesRegex(AssertionError, 'field script error'):
            Timeline([state(script='Bad', error='unconnected callback')]).interact()
        g = Timeline([state(script='NeverDone')])
        with self.assertRaisesRegex(AssertionError, '7 callbacks'):
            g.interact(frame_budget=7)
        self.assertEqual(g.presses, [])

    def test_list_handoff_does_not_ack_retained_printer_or_select_a_row(self):
        g = Timeline([state(), state(script='NPC'),
                      state(script='NPC', source='ListIntro', overlay='list_menu',
                            printer={'raw': [187, 255], 'waiting_new_ab': True})])
        self.assertEqual(g.interact(), 'A')
        self.assertEqual(g.presses, [(0, 'a')])
        self.assertEqual(g.frame, 2)

    def test_expanded_names_and_control_arguments_are_not_reparsed(self):
        # Literal A, sound ID contains FF, B, paragraph, C, actual EOS.
        self.assertEqual(decode_field_text([187, 252, 16, 255, 253, 188, 251, 189, 255]),
                         'AB\nC')
        self.assertEqual(decode_field_text([83, 84, 255]), '{PK}{GLYPH 54}')
        self.assertEqual(decode_field_text([252, 21, 1, 252, 22, 187, 255]), 'あA')
        for raw in ([253, 1, 255], [252, 16, 255], [187], [255, 187]):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                decode_field_text(raw)


if __name__ == '__main__':
    unittest.main()
