"""Safari controller reports must retain the actual successful encounter cost."""

from types import SimpleNamespace
import unittest
from unittest.mock import patch

import playthrough_frlg as driver


class SafariGame:
    """Declared input fixture; capture probabilities/physics are not simulated."""

    def __init__(self, required_throws):
        self.required_throws = required_throws
        self.throws = 0
        self.done = False
        self.d = SimpleNamespace(press=self.press)

    def st(self):
        return {"safari": [1, 300], "mode": "overworld" if self.done else "battle",
                "dex": [40, 18 if self.throws >= self.required_throws else 17],
                "battle": self.battle_state()}

    def battle_state(self):
        return None if self.done else {"foe": "NIDORAN_F", "foe_lv": 24,
                                       "trainer": None, "phase": "menu"}

    def in_battle_chain(self, state=None):
        return not self.done

    def bag_count(self, item):
        assert item == "SAFARI_BALL"
        return 30 - self.throws

    def battle_menu_to(self, row):
        assert row == 0  # The real Safari action menu's BALL option.

    def press(self, button):
        assert button == "a"
        self.throws += 1

    def step(self, frames):
        pass


class SafariCaptureCost(unittest.TestCase):
    def capture(self, throws):
        game = SafariGame(throws)

        def finish_pages(g):
            self.assertGreaterEqual(g.throws, g.required_throws)
            g.done = True

        with patch.object(driver, "clear_prompts", return_value=False), \
                patch.object(driver, "page_caught_mon", side_effect=finish_pages):
            caught = driver.safari_catch(game, ["NIDORAN_F"], laps=1)
        self.assertTrue(game.done)
        self.assertEqual(game.bag_count("SAFARI_BALL"), 30 - throws)
        return caught

    def test_first_throw_capture_costs_one_ball(self):
        self.assertEqual(self.capture(1), [{"sp": "NIDORAN_F", "ball": "SAFARI_BALL",
                                           "balls": 1, "lv": 24}])

    def test_capture_cost_includes_prior_breakouts(self):
        self.assertEqual(self.capture(3), [{"sp": "NIDORAN_F", "ball": "SAFARI_BALL",
                                           "balls": 3, "lv": 24}])


if __name__ == "__main__":
    unittest.main()
