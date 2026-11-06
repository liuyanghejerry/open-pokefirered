"""The Warden's pickup proof must distinguish existing candy from his reward."""

import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

import playthrough_frlg as driver


CANDY_FLAG = "FLAG_HIDE_FUCHSIA_CITY_WARDENS_HOUSE_RARE_CANDY"


class WardenGame:
    def __init__(self, save_path, *, collected=False):
        self.save_path = save_path
        self.candy = 1  # An earlier ordinary pickup, e.g. Pokemon Tower.
        self.pushed = False
        self.d = Mock()
        self.d.press.side_effect = self.press
        self.state = {
            "map": "FuchsiaCity_WardensHouse", "mode": "overworld",
            "x": 12, "y": 6, "steps": 0,
            "party": [{"sp": "CHARIZARD", "moves": ["STRENGTH"]}],
            "flags": [CANDY_FLAG] if collected else [],
        }

    def st(self):
        self.state["bag"] = ["HM04x1", f"RARE_CANDYx{self.candy}"]
        return self.state

    def pos(self):
        return self.state["map"], self.state["x"], self.state["y"]

    def bag_count(self, item):
        return self.candy if item == "RARE_CANDY" else 1 if item == "HM04" else 0

    def face(self, direction):
        pass

    def step(self, frames):
        pass

    def press(self, direction):
        assert direction == "left"
        self.pushed = True
        self.state["x"] = 11

    def in_battle_chain(self, state):
        return False

    def save(self):
        # Declared controller fixture: persistence/physics have separate live checks.
        self.save_path.write_text(json.dumps({"boulder_moves": [{
            "map": "FuchsiaCity_WardensHouse", "x": 11, "y": 6, "nx": 10, "ny": 6,
        }]}))


class WardenRareCandy(unittest.TestCase):
    def setUp(self):
        directory = self.enterContext(tempfile.TemporaryDirectory())
        self.save_path = Path(directory) / "save.json"
        self.enterContext(patch.object(driver, "walk"))
        self.enterContext(patch.object(driver, "pick_field_move", side_effect=
            lambda game, *args, **kwargs: game.state["flags"].append("FLAG_SYS_USE_STRENGTH")))
        self.enterContext(patch.object(driver, "clear_prompts", return_value=False))
        self.enterContext(patch.object(driver, "boulder_tiles", side_effect=
            lambda game: [driver.WARDEN_BOULDER_LAND if game.pushed else driver.WARDEN_BOULDER]))
        self.pickup = self.enterContext(patch.object(driver, "take_item_ball"))

    def test_new_pickup_adds_to_an_existing_candy(self):
        game = WardenGame(self.save_path)

        def collect(game, *args, **kwargs):
            game.candy += 1
            game.state["flags"].append(CANDY_FLAG)

        self.pickup.side_effect = collect
        driver.warden_push(game)
        self.assertEqual(game.candy, 2)
        self.pickup.assert_called_once()

    def test_an_earlier_candy_does_not_prove_this_pickup_succeeded(self):
        game = WardenGame(self.save_path)
        with self.assertRaisesRegex(AssertionError, "item ball must be collected"):
            driver.warden_push(game)

    def test_revisiting_the_nook_does_not_reclaim_the_item(self):
        game = WardenGame(self.save_path, collected=True)
        driver.warden_push(game)
        self.assertEqual(game.candy, 1)
        self.pickup.assert_not_called()


if __name__ == "__main__":
    unittest.main()
