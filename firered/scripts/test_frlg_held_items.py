"""Held-item collection waits for the native receipt and preserves the party."""
from copy import deepcopy
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, call

from frlg import Game


class HeldItemInputs(unittest.TestCase):
    def course(self, *, owner=0, changed_hp=False):
        party = [{'sp': 'KRABBY', 'item': 'TINY_MUSHROOM', 'hp': 22,
                  'moves': ['THIEF', 'SURF', 'CUT'], 'pp': [9, 15, 30]}]
        after = deepcopy(party)
        after[0]['item'] = None
        if changed_hp:
            after[0]['hp'] -= 1
        receipt = {'taking': True, 'mon': owner, 'item': 'TINY_MUSHROOM'}
        states = [
            {'mode': 'overworld', 'party': party},
            {'menu': {'state': 'party', 'entry': 'fade-in'}},
            {'menu': {'state': 'party'}},
            {'menu': {'state': 'other'}},
            {'party_item_native': receipt},
            {'party_item_native': dict(receipt, message={'waiting_new_ab': False})},
            {'party_item_native': dict(receipt, message={'waiting_new_ab': True})},
            {'menu': {'state': 'party'}},
            {'menu': {'state': 'root', 'entry': 'return-to-field'}},
            {'mode': 'overworld', 'party': after},
        ]
        return SimpleNamespace(st=Mock(side_effect=states), step=Mock(), tap=Mock(),
                               bag_count=Mock(side_effect=[2, 3]), menu_action_to=Mock(),
                               menu_cursor_to=Mock())

    def test_waits_for_party_entry_and_printer_then_takes_one_item(self):
        g = self.course()
        self.assertIsNone(Game.take_held_item(g)['party'][0]['item'])
        self.assertEqual(g.menu_cursor_to.call_args_list,
                         [call('party_cursor', 0), call('sub_cursor', 4)])
        self.assertEqual(g.step.call_args_list, [call(4)] * 3)
        self.assertEqual(g.tap.call_args_list, [call('start'), call('a'), call('a'),
            call('a'), call('down'), call('a'), call('a', gap=1), call('b')])

    def test_wrong_native_member_cannot_count_as_success(self):
        with self.assertRaisesRegex(AssertionError, 'native TAKE receipt'):
            Game.take_held_item(self.course(owner=1))

    def test_other_party_changes_cannot_count_as_item_collection(self):
        with self.assertRaisesRegex(AssertionError, 'only clear'):
            Game.take_held_item(self.course(changed_hp=True))

    def test_empty_hands_eggs_and_mail_are_rejected_before_buttons(self):
        for item, egg in [(None, False), ('ORANGE_MAIL', False), ('TINY_MUSHROOM', True)]:
            g = SimpleNamespace(st=lambda: {'mode': 'overworld', 'party': [
                {'item': item, 'is_egg': egg}]}, tap=Mock())
            with self.subTest(item=item, egg=egg), self.assertRaisesRegex(AssertionError, 'ordinary item'):
                Game.take_held_item(g)
            g.tap.assert_not_called()


if __name__ == '__main__':
    unittest.main()
