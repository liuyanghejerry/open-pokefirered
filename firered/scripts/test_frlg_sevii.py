"""Sevii story drivers must observe the current field message owners."""
import unittest
from types import SimpleNamespace
from unittest.mock import patch

import playthrough_frlg as driver


class BillCourse:
    whiteouts = 0

    def __init__(self, source='CinnabarIsland_PokemonCenter_1F_Text_ReadyToSailToOneIsland'):
        self.phase = 'idle'
        self.ready_in = 2
        self.cursor = 1
        self.source = source
        self.keys = []
        self.d = self

    def st(self):
        sailed = self.phase == 'sailed'
        asking = self.phase == 'asking'
        return {'map': 'OneIsland_Harbor' if sailed else 'CinnabarIsland_PokemonCenter_1F',
                'x': 8 if sailed else 10, 'y': 5, 'mode': 'overworld',
                'script': 'Bill' if asking else None, 'locked': asking,
                'native_field_message': {'source': self.source,
                    'script_owner': 'Native' if asking else None,
                    'yes_no': {'cursor': self.cursor},
                    'printer': {'raw': [187, 255]}},
                'field_interaction': {'yes_no': {'input_ready': self.ready_in == 0}
                                     if asking else None}}

    def pos(self):
        s = self.st()
        return s['map'], s['x'], s['y']

    def face(self, direction):
        pass

    def press(self, key):
        self.tap(key)

    def tap(self, key, gap=1):
        self.keys.append(key)
        if self.phase == 'idle':
            assert key == 'a'
            self.phase = 'asking'
        else:
            assert self.ready_in == 0, 'the YES/NO task does not own input yet'
            if key == 'up':
                self.cursor = 0
            else:
                assert key == 'a' and self.cursor == 0
                self.phase = 'sailed'

    def step(self, frames):
        self.ready_in = max(0, self.ready_in - 1)

    def interact(self):
        # The generic helper defaults to YES. It must not consume this prompt
        # before the caller has observed and selected its actual cursor.
        self.phase = 'sailed'
        return 'Ready to sail to ONE ISLAND?'


class SeviiPrompts(unittest.TestCase):
    def test_bill_native_yesno_is_observed_before_the_crossing(self):
        g = BillCourse()
        with patch.object(driver, 'walk'):
            self.assertEqual(driver.cinnabar_bill_sails(g), 'A')
        self.assertEqual(g.keys, ['a', 'up', 'a'])
        self.assertEqual(g.pos(), ('OneIsland_Harbor', 8, 5))

    def test_bill_does_not_answer_an_unrelated_native_choice(self):
        g = BillCourse(source='SomeOtherNpc')
        with patch.object(driver, 'walk'), self.assertRaisesRegex(AssertionError, 'unexpected choice'):
            driver.cinnabar_bill_sails(g)
        self.assertEqual(g.keys, ['a'])

    def test_celio_meeting_records_actual_native_text(self):
        state = {'map': 'OneIsland_PokemonCenter_1F', 'x': 14, 'y': 7,
                 'mode': 'dialog', 'script': 'MeetCelio', 'locked': True,
                 'native_field_message': {'script_owner': 'Native',
                    'printer': {'raw': [ord(c) - ord('A') + 187 for c in 'METEORITE'] + [255]}},
                 'field_interaction': {'terminal_button': True}}
        def tap(key):
            self.assertEqual(key, 'a')
            state.update(mode='overworld', script=None, locked=False, native_field_message={})
        g = SimpleNamespace(whiteouts=0, st=lambda: state, tap=tap,
                            pos=lambda: ('OneIsland_PokemonCenter_1F', 14, 7))
        self.assertEqual(driver.celio_meet_scene(g), 'METEORITE')

    def test_retained_unowned_printer_is_not_reported_as_a_new_scene(self):
        texts = []
        state = {'native_field_message': {'script_owner': None,
                    'printer': {'raw': [187, 255]}}, 'dtext': ['Legacy scene']}
        driver.remember_field_text(state, texts)
        driver.remember_field_text(state, texts)
        self.assertEqual(texts, ['Legacy scene'])
        state['native_field_message']['script_owner'] = 'Native'
        driver.remember_field_text(state, texts)
        self.assertEqual(texts, ['Legacy scene', 'A'])


if __name__ == '__main__':
    unittest.main()
