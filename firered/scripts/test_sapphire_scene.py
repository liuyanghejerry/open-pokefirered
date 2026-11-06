"""Sapphire story reader follows real printer waits and retains braille."""
import unittest
import json
import tempfile
from pathlib import Path
from unittest.mock import patch
from sapphire_playthrough import scene, examine, celio_handover, wait_warehouse_admin2, sail


class Timeline:
    def __init__(self, rows):
        self.rows, self.frame, self.presses, self.captures = rows, 0, [], []
        self.save_path = Path('/tmp/private-scene-test/save.json')

    def st(self):
        return self.rows[min(self.frame, len(self.rows) - 1)]

    def step(self, n):
        self.frame += n

    def tap(self, key, gap=6):
        self.presses.append((self.frame, key))
        self.frame += 1 + gap

    def in_battle_chain(self, st):
        return False

    def cmd(self, **kw):
        self.captures.append(kw)

    def pos(self):
        return ('SixIsland_DottedHole_SapphireRoom', 7, 8)


def row(*, raw=None, button=False, braille=None, choice=None, done=False):
    return dict(mode='overworld' if done else 'dialog',
                script=None if done else 'Thief', locked=not done,
                braille=braille, dtext=[], native_field_message={
                    'script_owner': 'Native', 'source': 'Thief',
                    'printer': {'raw': raw, 'active': not button}},
                field_interaction={'terminal_button': button, 'yes_no': choice})


class SapphireScene(unittest.TestCase):
    def test_completed_printer_hands_input_to_multichoice(self):
        # CoinsClerk's waitmessage has finished: no dialogue/YESNO/terminal
        # button remains, but the 50/500 COINS list still owns the scene.
        printing = row(raw=[187, 255])
        waiting = row(raw=[187, 255])
        waiting['native_field_message']['printer']['active'] = False
        waiting['field_interaction']['wait'] = 'Multichoice'
        waiting['mchoice'] = {'items': ['50 COINS', '500 COINS', 'EXIT'],
                              'cursor': 1, 'rows': 3}
        g = Timeline([printing] * 5 + [waiting, row(), row(done=True)])
        texts = []
        scene(g, texts, [], budget=3)
        self.assertEqual(g.presses, [(5, 'a')])
        self.assertEqual(texts, ['A'])

    def test_scene_can_yield_to_a_choice_owner_without_answering_it(self):
        waiting = dict(row(raw=[187, 255], button=True),
                       mchoice={'items': ['YES', 'NO', 'INFO'], 'cursor': 0})
        g = Timeline([waiting])
        texts = []
        scene(g, texts, [], stop_when=lambda state: bool(state.get('mchoice')))
        self.assertEqual(texts, ['A'])
        self.assertEqual(g.presses, [])
        self.assertEqual(g.frame, 0)

    def test_battle_aftermath_is_observed_before_the_battle_driver_acknowledges_it(self):
        g = Timeline([dict(row(), mode='battle'), row(done=True)])
        g.in_battle_chain = lambda state: state['mode'] == 'battle'

        def battle(game, *, observe):
            observe(row(raw=[187, 254, 188, 255], button=True))
            game.frame = 1

        texts = []
        with patch('sapphire_playthrough.quest_battle', side_effect=battle):
            scene(g, texts, [])
        self.assertEqual(texts, ['A\nB'])
        self.assertEqual(g.presses, [])

    def test_road_observer_sees_field_message_without_changing_inputs(self):
        from types import SimpleNamespace
        from playthrough_frlg import road_battle

        def run(observe=None):
            states = [row(raw=[187, 255], button=True), row(done=True)]
            actions = []
            game = SimpleNamespace(whiteouts=0, battles=0, st=lambda: states[0],
                                   steer_level_up_learning=lambda state: False,
                                   wait=lambda *args, **kwargs: None)

            def tap(key):
                actions.append(key)
                states.pop(0)

            game.tap = tap
            road_battle(game, max_iters=3, observe=observe)
            return actions

        seen = []
        self.assertEqual(run(), run(lambda state: seen.append(state['mode'])))
        self.assertEqual(seen, ['dialog', 'overworld'])

    def test_rainbow_ferry_uses_kanto_boarding_row_and_preserves_island_sailor(self):
        for current, destination, stand, presses in (
            ('VermilionCity', 'OneIsland', (22, 32), ['down', 'a']),
            ('VermilionCity', 'SevenIsland', (22, 32),
             ['down'] * 5 + ['a', 'down', 'down', 'a']),
            ('OneIsland', 'VermilionCity', (8, 5), ['a', 'a']),
        ):
            with self.subTest(current=current, destination=destination):
                class Ferry:
                    page = None
                    cursor = 0
                    keys = []

                    def pos(self):
                        return current, 22, 31

                    def face(self, direction):
                        self.direction = direction

                    def st(self):
                        return {'script_pos': [f'EventScript_SeviiDestinationsPage{self.page}', 3],
                                'map': destination if destination == 'VermilionCity'
                                else destination + '_Harbor'}

                    def tap(self, key):
                        self.keys.append(key)
                        if self.page is None:
                            self.page = 1
                        elif key == 'down':
                            self.cursor += 1
                        elif key == 'a' and self.page == 1 and self.cursor == 4:
                            self.page, self.cursor = 2, 0

                game = Ferry()
                with patch('sapphire_playthrough.quest_walk') as walk, \
                        patch('sapphire_playthrough.settle_field'):
                    sail(game, current, destination)
                walk.assert_called_once_with(game, *stand)
                self.assertEqual(game.direction, 'down')
                self.assertEqual(game.keys, presses)

    def test_admin2_sight_gets_next_cb1_after_coordinate_script_release(self):
        class Field:
            callbacks = 0
            flags = []

            def st(self):
                return {'mode': 'sight' if self.callbacks else 'overworld',
                        'flags': self.flags, 'script': None, 'locked': False}

            def in_battle_chain(self, state):
                return state['mode'] == 'sight'

            def step(self, frames):
                self.callbacks += frames

        g = Field()

        def owned_scene(game, texts, braille, **kwargs):
            self.assertEqual(game.callbacks, 1)
            self.assertEqual(game.st()['mode'], 'sight')
            game.flags = ['FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE']

        with patch('sapphire_playthrough.scene', side_effect=owned_scene):
            wait_warehouse_admin2(g, [], [])
        self.assertEqual(g.callbacks, 1, 'one real idle callback, no talk/input injection')

    def test_admin2_missing_sight_is_not_a_pass(self):
        class Idle:
            def st(self):
                return {'mode': 'overworld', 'flags': []}

            def in_battle_chain(self, state):
                return False

            def step(self, frames):
                pass

        with self.assertRaisesRegex(AssertionError, 'must complete ADMIN_2'):
            wait_warehouse_admin2(Idle(), [], [], callbacks=2)

    def test_celio_handover_checks_original_words_across_authored_linebreaks(self):
        pages = ['RED handed the SAPPHIRE\nto CELIO.',
                 'I did it!\nI linked up with LANETTE!',
                 'Finally, the Network Machine is\nfully operational!']

        class Handover:
            delivered = False

            def pos(self):
                return ('OneIsland_PokemonCenter_1F', 15, 7)

            def bag_count(self, item):
                return 0 if self.delivered else 1

            def face(self, direction):
                pass

            def tap(self, key):
                pass

            def st(self):
                return {'flags': ['FLAG_SYS_CAN_LINK_WITH_RS',
                                 'FLAG_HIDE_CERULEAN_CAVE_GUARD',
                                 'FLAG_HIDE_LORELEI_IN_HER_HOUSE']}

            def save(self):
                self.save_path.write_text(json.dumps({
                    'vars': [['VAR_STARTER_MON', 0]],
                    'roamer': {'active': True, 'level': 50, 'species': 'ENTEI'}}))

        with tempfile.TemporaryDirectory() as directory:
            g = Handover()
            g.save_path = Path(directory) / 'save.json'
            texts, checkpoints = [], []

            def observed_scene(game, transcript, braille, **kwargs):
                game.delivered = True
                transcript.extend(pages)

            with patch('sapphire_playthrough.scene', side_effect=observed_scene), \
                    patch('sapphire_playthrough.saved_var', side_effect=[5, 6]):
                celio_handover(g, checkpoints.append, texts, [])
            self.assertEqual(checkpoints, ['network_operational'])
            self.assertEqual(texts, pages, 'raw pages keep their authored layout')

    def test_examination_waits_for_repel_then_starts_separate_sign(self):
        class Interrupted(Timeline):
            def face(self, direction):
                self.assert_field = not self.st().get('script')
                if not self.assert_field:
                    raise AssertionError('turn attempted while Repel owns input')

            def tap(self, key, gap=6):
                super().tap(key, gap)
                if self.frame == 9:
                    # Only a NEW A after the prompt returned to field can
                    # admit the actual stone script.
                    self.rows[9:] = [row(braille='RIGHT', button=True),
                                     row(), row(done=True)]

        g = Interrupted([row(raw=[187, 255])] * 5 +
                        [row(raw=[187, 255], button=True), row(),
                         row(done=True), row(done=True), row(done=True)])
        texts, braille = [], []
        examine(g, texts, braille, budget=10)
        self.assertEqual(texts, ['A'])
        self.assertEqual(braille, ['RIGHT'])
        self.assertEqual(g.presses, [(5, 'a'), (7, 'a'), (9, 'a')])

    def test_raw_printer_wait_and_movement_gap_keep_transcript(self):
        raw = [187, 254, 188, 255]
        g = Timeline([row(raw=raw)] * 5 + [row(raw=raw, button=True),
                     row(), row(), row(raw=[189, 255], button=True),
                     row(), row(done=True)])
        texts, braille = [], []
        scene(g, texts, braille, budget=10)
        self.assertEqual(texts, ['A\nB', 'C'])
        self.assertEqual(g.presses, [(5, 'a'), (8, 'a')])

    def test_braille_capture_and_yesno_wait_use_actual_readiness(self):
        g = Timeline([row(braille='CUT', choice={'input_ready': False})] * 5 +
                     [row(braille='CUT', choice={'input_ready': True}),
                      row(), row(done=True)])
        texts, braille = [], []
        scene(g, texts, braille, budget=10)
        self.assertEqual(braille, ['CUT'])
        self.assertEqual(len(g.captures), 1)
        self.assertEqual(g.presses, [(5, 'a')])

    def test_callback_timeout_is_failure(self):
        with self.assertRaisesRegex(AssertionError, 'scene did not finish'):
            scene(Timeline([row(raw=[187, 255])]), [], [], budget=1)


if __name__ == '__main__':
    unittest.main()
