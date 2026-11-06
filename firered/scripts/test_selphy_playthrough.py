"""Requests use native species IDs and preserve physical PC identity."""

import unittest

import pc_playthrough as pc
import selphy_playthrough as selphy


class SelphyRequestDriver(unittest.TestCase):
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
