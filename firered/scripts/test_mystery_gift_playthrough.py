"""The activity driver must use native UI owners and wait for real Continue."""
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import mystery_gift_playthrough as gift


class ActivityInput(unittest.TestCase):
    def test_forced_hall_of_fame_continue_checks_destination_without_editing_save(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            saved = json.dumps({'map': 'PokemonLeague_HallOfFame', 'x': 5, 'y': 4})
            (root / 'save.json').write_text(saved)
            host = gift.Startup.__new__(gift.Startup)
            host.directory = root
            host.main_menu = lambda: None
            host.step = lambda frames: self.fail('already at the final input owner')
            for mode in ('overworld', 'dialog'):
                game = {'map': 'PalletTown', 'x': 6, 'y': 8, 'mode': mode}
                if mode == 'dialog':
                    game.update(locked=True, script='PalletTown_OnFrame')
                host.state = lambda: {'started': True, 'game': game}
                for expected, accepted in ((None, False), (('PalletTown', 6, 8), True),
                                           (('PalletTown', 6, 9), False)):
                    with self.subTest(mode=mode, expected=expected):
                        keys = []
                        host.tap = keys.append
                        if accepted:
                            self.assertEqual(host.continue_game(expected_position=expected)['game'],
                                             game)
                        else:
                            with self.assertRaisesRegex(AssertionError, 'expected position'):
                                host.continue_game(expected_position=expected)
                        self.assertEqual(keys, ['a'])
                        self.assertEqual((root / 'save.json').read_text(), saved)

    def test_questionnaire_stops_at_native_yes_no_instead_of_auto_accepting(self):
        ready = {'field_interaction': {'yes_no': {'input_ready': True}}}
        keys = []
        game = SimpleNamespace(cmd=lambda **kw: {'behaviors': [[0, 0x8F], [0, 0]]},
                               st=lambda: ready, face=lambda key: None, tap=keys.append)

        def scene(g, texts, braille, *, stop_when=None):
            if stop_when:
                self.assertFalse(stop_when({'mchoice': {'items': ['YES', 'NO']}}))
                self.assertFalse(stop_when({'field_interaction': {'yes_no': {'input_ready': False}}}))
                self.assertTrue(stop_when(ready))

        with patch.object(gift.p, 'walk'), patch.object(gift, 'scene', side_effect=scene):
            gift.questionnaire(game, decline=True)
        self.assertEqual(keys, ['a', 'down', 'a'])

    def test_continue_does_not_accept_the_overworld_inside_a_quest_recap(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'save.json').write_text(json.dumps({'map': 'VermilionCity_Mart', 'x': 1, 'y': 5}))
            host = gift.Startup.__new__(gift.Startup)
            host.directory = root
            phase, keys = [0], []

            def state():
                return {'started': phase[0] > 0, 'game': {
                    'mode': 'overworld', 'locked': False, 'map': 'VermilionCity_Mart' if phase[0] == 3 else 'Route5',
                    'x': 1, 'y': 5, 'quest_log_playback': {
                        'controller': {'phase': 'Scene'} if phase[0] == 1 else None,
                        'pending': 'RestoreSavedGame' if phase[0] == 2 else None,
                        'error': None}}}

            def tap(key):
                keys.append(key)
                if key == 'a':
                    phase[0] = 1

            host.state, host.tap = state, tap
            host.main_menu = lambda: None
            host.step = lambda frames: phase.__setitem__(0, min(3, phase[0] + 1))
            result = host.continue_game()
            self.assertEqual(result['game']['map'], 'VermilionCity_Mart')
            self.assertEqual(keys, ['a', 'b', 'b'])
            self.assertIsNone(result['game']['quest_log_playback']['controller'])

    def test_title_gift_entry_requires_the_saved_questionnaire_flag(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'save.json').write_text(json.dumps({'flags': [], 'story_flags': []}))
            host = gift.Startup.__new__(gift.Startup)
            host.directory = root
            host.main_menu = lambda: self.fail('must not navigate NEW GAME without the gift row')
            with self.assertRaisesRegex(AssertionError, 'enabled by the saved questionnaire'):
                host.enter_gift()

    def test_an_unavailable_native_word_is_not_selected_by_a_guessed_row(self):
        game = SimpleNamespace()
        snapshots = [{'stage': 'Field'}, {'stage': 'Group', 'groups': [1, 10]},
                     {'stage': 'Word', 'word_ids': [0x1400]}]
        keys = []
        with patch.object(gift, 'chat_ready', side_effect=snapshots), \
             patch.object(gift, 'chat_grid'), \
             patch.object(gift, 'chat_key', side_effect=lambda g, k: keys.append(k)):
            with self.assertRaisesRegex(AssertionError, 'native word must actually be available'):
                gift.chat_word(game, 1, gift.PHRASE[1])
        self.assertEqual(keys, ['a', 'a'])


if __name__ == '__main__':
    unittest.main()
