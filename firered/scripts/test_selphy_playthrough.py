"""Requests use native species IDs and preserve physical PC identity."""

from copy import deepcopy
import json
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

import pc_playthrough as pc
import selphy_playthrough as selphy


class SelphyRequestDriver(unittest.TestCase):
    def full_bag(self):
        catalog = json.loads((selphy.p.ROOT / 'assets/items.json').read_text())
        names = [item['name'] for item in catalog if item['pocket'] == 'ITEMS'
                 and item['name'] not in ('NONE', 'NUGGET') and not item['name'].startswith('ITEM_')]
        before = {'party': [{'species': 'PIDGEY', 'is_egg': False}],
                  'bag': {'slots': [(name, 1) for name in names[:42]]},
                  'vars': [(selphy.REQUEST, 16), (selphy.REWARD, selphy.item_names().index('NUGGET')),
                           (selphy.STEPS, 120)], 'dex_seen': ['PIDGEY'], 'flags': [], 'money': 1000}
        after = deepcopy(before)
        after['vars'][0] = (selphy.REQUEST, 0)
        after['flags'] = ['FLAG_TEMP_2']
        return before, after

    def test_full_pocket_refusal_finishes_the_request_without_a_pending_reward(self):
        before, after = self.full_bag()
        game = SimpleNamespace(bag_count=Mock(return_value=0))
        checkpoint = Mock()
        with patch.object(selphy.island, 'saved', side_effect=[before, after, after]), \
                patch.object(selphy.island, 'talk', side_effect=[
                    'Please accept this as her thanks. Your BAG appears to be unfortunately full. Oh, how disappointing!',
                    'I wish you the best of luck!']):
            self.assertEqual(selphy.show_requested(game, checkpoint, expect_full=True), 'NUGGET')
        checkpoint.assert_called_once_with('selphy_full_bag')

    def test_an_existing_reward_stack_is_not_a_full_pocket_refusal(self):
        before, _ = self.full_bag()
        before['bag']['slots'][0] = ('NUGGET', 1)
        game = SimpleNamespace(bag_count=Mock(return_value=1))
        with patch.object(selphy.island, 'saved', return_value=before), \
                patch.object(selphy.island, 'talk') as talk:
            with self.assertRaisesRegex(AssertionError, 'new ITEMS slot'):
                selphy.show_requested(game, Mock(), expect_full=True)
            talk.assert_not_called()

    def test_full_pocket_refusal_cannot_award_an_item_or_leave_the_request_open(self):
        for mutation, message in [('award', 'must not receive'), ('pending', 'finish this visit')]:
            with self.subTest(mutation=mutation):
                before, after = self.full_bag()
                if mutation == 'award':
                    after['bag']['slots'].append(('NUGGET', 1))
                else:
                    after['vars'][0] = (selphy.REQUEST, 16)
                game = SimpleNamespace(bag_count=Mock(side_effect=[0, int(mutation == 'award')]))
                with patch.object(selphy.island, 'saved', side_effect=[before, after]), \
                        patch.object(selphy.island, 'talk', return_value='Please accept my thanks.'):
                    with self.assertRaisesRegex(AssertionError, message):
                        selphy.show_requested(game, Mock(), expect_full=True)

    def test_native_hoenn_ids_are_not_misread_as_national_dex_numbers(self):
        for number, species in ((46, "PARAS"), (410, "DEOXYS"), (411, "CHIMECHO")):
            with self.subTest(species=species):
                save = {"vars": [(selphy.REQUEST, number), (selphy.REWARD, 11), (selphy.STEPS, 249)],
                        "dex_seen": [species]}
                self.assertEqual(selphy.request(save), (species, "LUXURY_BALL", 249))

    def test_absent_and_expired_requests_are_not_valid_species(self):
        for number in (0, 0xffff):
            with self.subTest(number=number):
                with self.assertRaisesRegex(AssertionError, "active original request"):
                    selphy.request({"vars": [(selphy.REQUEST, number)]})

    def test_unseen_request_is_not_silently_accepted(self):
        with self.assertRaisesRegex(AssertionError, "actually seen"):
            selphy.request({"vars": [(selphy.REQUEST, 46)], "dex_seen": ["PIKACHU"]})

    def test_duplicate_species_keep_their_own_sparse_slots_and_skip_eggs(self):
        egg = dict(species="GLOOM", is_egg=True)
        first = dict(species="GLOOM", is_egg=False, personality=123)
        second = dict(species="GLOOM", is_egg=False, personality=456)
        save = {"pc_boxes": [{"mons": [egg, first, second], "slot_positions": [23, 6, 1]}]}
        self.assertEqual(pc.box_members(save, "GLOOM"), [(0, 23, egg), (0, 6, first), (0, 1, second)])
        self.assertEqual(selphy.box_candidate(save, "GLOOM"), (0, 6, first))
        with self.assertRaisesRegex(AssertionError, "expected one boxed GLOOM"):
            pc.box_member(save, "GLOOM")

    def test_invalid_slot_maps_still_fail_when_choosing_among_duplicates(self):
        save = {"pc_boxes": [{"mons": [dict(species="PARAS", is_egg=False)] * 2,
                              "slot_positions": [3, 3]}]}
        with self.assertRaisesRegex(AssertionError, "slot map is invalid"):
            selphy.box_candidate(save, "PARAS")


if __name__ == "__main__":
    unittest.main()
