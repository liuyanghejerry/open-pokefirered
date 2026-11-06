"""Story drivers must observe native gates, real steps and caught individuals."""

from copy import deepcopy
from types import SimpleNamespace
import unittest

import tanoby_playthrough as tanoby


def boxed_save(mons, positions):
    return {"pc_boxes": [{"mons": mons, "slot_positions": positions}],
            "trainer_id": 7, "dex_caught": ["CHARIZARD", "UNOWN"]}


def unown(personality):
    return dict(species="UNOWN", personality=personality, is_egg=False,
                level=25, met_level=25, ot_id=7)


class TanobyDriver(unittest.TestCase):
    def test_final_message_waits_without_acknowledging_it(self):
        state = dict(flags=[], native_field_message={"source": "other"})
        waits = []

        def step(frames):
            waits.append(frames)
            state["native_field_message"]["source"] = tanoby.RUMBLE

        game = SimpleNamespace(st=lambda: deepcopy(state), step=step)
        tanoby.wait_for_final_rumble(game)
        self.assertEqual(waits, [1, 600])

    def test_unlocking_before_the_final_message_is_rejected(self):
        game = SimpleNamespace(st=lambda: dict(flags=[tanoby.UNLOCKED]))
        with self.assertRaisesRegex(AssertionError, "before acknowledgement"):
            tanoby.wait_for_final_rumble(game)

    def test_a_message_that_unlocks_without_input_is_rejected(self):
        state = dict(flags=[], native_field_message={"source": tanoby.RUMBLE})
        game = SimpleNamespace(st=lambda: deepcopy(state),
                               step=lambda frames: state["flags"].append(tanoby.UNLOCKED))
        with self.assertRaisesRegex(AssertionError, "gate intact"):
            tanoby.wait_for_final_rumble(game)

    def test_an_unrelated_message_cannot_stand_in_for_the_final_rumble(self):
        game = SimpleNamespace(st=lambda: dict(flags=[], native_field_message={"source": "other"}),
                               step=lambda frames: None)
        with self.assertRaisesRegex(AssertionError, "did not print"):
            tanoby.wait_for_final_rumble(game, frames=3)

    def test_a_refused_chamber_step_cannot_prove_the_encounter_gate(self):
        state = dict(mode="overworld", map="Chamber", x=10, y=14, steps=20)
        game = SimpleNamespace(st=lambda: dict(state), face=lambda direction: None,
                               d=SimpleNamespace(press=lambda direction: None), step=lambda frames: None)
        with self.assertRaisesRegex(AssertionError, "really complete"):
            tanoby.chamber_step(game, (11, 14))

    def test_a_real_encounter_is_returned_to_the_capture_owner(self):
        state = dict(mode="overworld", map="Chamber", x=10, y=14, steps=20)

        def step(frames):
            state.update(mode="encounter", x=11, steps=21)

        game = SimpleNamespace(st=lambda: dict(state), face=lambda direction: None,
                               d=SimpleNamespace(press=lambda direction: None), step=step,
                               in_battle_chain=lambda state: state["mode"] == "encounter")
        self.assertTrue(tanoby.chamber_step(game, (11, 14)))

    def test_personality_uses_the_original_byte_bits_and_punctuation_forms(self):
        for personality, letter in ((0, "A"), (0x03030303, "D"), (0x03000000, "Y"),
                                    (0x00010201, "Z"), (0x00010202, "!"), (0x00010203, "?")):
            with self.subTest(letter=letter):
                self.assertEqual(tanoby.unown_letter(personality), letter)

    def test_a_second_form_is_a_real_capture_without_another_dex_species(self):
        old, caught = unown(0), unown(0x00010202)
        before = boxed_save([old], [7])
        after = boxed_save([old, caught], [7, 4])
        self.assertEqual(tanoby.new_boxed_unown(before, after, "Z!"), caught)
        self.assertEqual(before["dex_caught"], after["dex_caught"])

    def test_the_existing_dex_flag_alone_does_not_prove_a_capture(self):
        save = boxed_save([unown(0)], [7])
        with self.assertRaisesRegex(AssertionError, "exactly one actual"):
            tanoby.new_boxed_unown(save, deepcopy(save), "A?")

    def test_a_capture_must_not_move_an_existing_individual_to_a_different_slot(self):
        old, caught = unown(0), unown(0x00010202)
        with self.assertRaisesRegex(AssertionError, "preserve existing"):
            tanoby.new_boxed_unown(boxed_save([old], [7]), boxed_save([old, caught], [6, 4]), "Z!")

    def test_a_form_from_another_chamber_is_rejected(self):
        with self.assertRaisesRegex(AssertionError, "original chamber"):
            tanoby.new_boxed_unown(boxed_save([], []), boxed_save([unown(0)], [4]), "Z!")

    def test_catching_unown_cannot_silently_change_another_boxed_species(self):
        old = dict(species="PIDGEY", personality=123)
        changed = dict(species="PIDGEY", personality=456)
        with self.assertRaisesRegex(AssertionError, "preserve other boxed"):
            tanoby.new_boxed_unown(boxed_save([old], [7]), boxed_save([changed, unown(0)], [7, 4]), "A?")

    def test_a_wrong_level_cannot_be_accepted_as_the_original_encounter(self):
        mon = unown(0)
        mon["level"] = 26
        with self.assertRaisesRegex(AssertionError, "original wild level"):
            tanoby.new_boxed_unown(boxed_save([], []), boxed_save([mon], [4]), "A?")


if __name__ == "__main__":
    unittest.main()
