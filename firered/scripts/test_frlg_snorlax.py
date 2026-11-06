"""A route reload must not conceal a missing native Snorlax removal."""

import unittest
from unittest.mock import Mock, patch

import playthrough_frlg as driver


class RoadGame:
    def __init__(self, *, body=False, hidden=True):
        self.xy = (14, 25)
        self.body = body
        self.state = {"map": "Route12", "flags":
                      ["FLAG_HIDE_ROUTE_12_SNORLAX"] if hidden else []}

    def st(self):
        return self.state

    def pos(self):
        return self.state["map"], *self.xy

    def npc_at(self, x, y):
        # The debug server only reports loaded objects. Before approaching,
        # even a broken OnResume result looks absent from this camera view.
        return {"script": "Route12_EventScript_Snorlax"} if (
            self.body and (x, y) == driver.ROUTE12_SNORLAX
            and abs(self.xy[1] - y) <= 8) else None


class SnorlaxResupply(unittest.TestCase):
    def setUp(self):
        def walk(game, x, y, **kwargs):
            game.xy = (x, y)
        self.walk = self.enterContext(patch.object(driver, "walk", side_effect=walk))
        self.reachable = self.enterContext(patch.object(driver, "reachable", return_value=True))
        self.door = self.enterContext(patch.object(
            driver, "take_door", side_effect=AssertionError("unexpected map reload")))

    def test_open_road_without_supply_request_stays_on_current_map(self):
        game = RoadGame()
        self.assertIs(driver.route12_resupply(game), game.state)
        self.assertEqual(game.pos(), ("Route12", *driver.ROUTE12_SNORLAX_STAND))
        self.door.assert_not_called()

    def test_offscreen_body_must_be_checked_before_requested_supply_trip(self):
        game = RoadGame(body=True)
        self.assertIsNone(game.npc_at(*driver.ROUTE12_SNORLAX))
        kit = Mock()
        with self.assertRaisesRegex(AssertionError, "must leave the current map"):
            driver.route12_resupply(game, kit=kit)
        self.assertEqual(game.pos(), ("Route12", *driver.ROUTE12_SNORLAX_STAND))
        kit.assert_not_called()
        self.door.assert_not_called()

    def test_absent_body_does_not_substitute_for_completed_encounter(self):
        with self.assertRaisesRegex(AssertionError, "finish the original Snorlax encounter"):
            driver.route12_resupply(RoadGame(hidden=False))
        self.door.assert_not_called()

    def test_removed_body_must_also_leave_a_walkable_road(self):
        self.reachable.return_value = False
        with self.assertRaisesRegex(AssertionError, "must open the road south"):
            driver.route12_resupply(RoadGame())
        self.door.assert_not_called()

    def test_another_map_cannot_prove_snorlax_was_removed(self):
        game = RoadGame()
        game.state["map"] = "LavenderTown"
        with self.assertRaisesRegex(AssertionError, "before leaving Route 12"):
            driver.route12_resupply(game)
        self.walk.assert_not_called()
        self.door.assert_not_called()


if __name__ == "__main__":
    unittest.main()
