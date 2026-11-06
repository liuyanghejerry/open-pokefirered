"""Hatch automation follows the native prompt and actual completed steps."""

from types import SimpleNamespace
import unittest
from unittest.mock import patch

import egg_hatch_playthrough as egg


class Floor:
    def __init__(self):
        self.state = dict(map="House", x=4, y=5, steps=100, mode="overworld", script=None, locked=False)
        self.presses = []
        self.pending = None
        self.d = SimpleNamespace(npcs=lambda: [], press=self.press)

    def grid(self):
        return {"grid": ["......"] * 7}

    def st(self):
        return dict(self.state)

    def pos(self):
        return self.state["map"], self.state["x"], self.state["y"]

    def face(self, direction):
        pass

    def press(self, direction):
        self.pending = direction
        self.presses.append(direction)

    def step(self, frames):
        assert frames == 24 and self.pending in ("left", "right")
        self.state["x"] += -1 if self.pending == "left" else 1
        self.state["steps"] += 1
        self.pending = None


class EggHatchDriver(unittest.TestCase):
    def test_only_the_ready_native_nickname_choice_receives_b(self):
        rows = [dict(mode="dialog", script="EventScript_EggHatch", locked=True),
                *[dict(mode="hatch", hatch=dict(phase=phase, naming=False)) for phase in (0, 6, 9, 10, 11)],
                dict(mode="overworld", script="EventScript_EggHatch", locked=True),
                dict(mode="overworld", script=None, locked=False)]
        actions = []

        def step(frames):
            self.assertEqual(frames, 1)
            rows.pop(0)

        def tap(key, gap):
            self.assertEqual(rows[0]["hatch"]["phase"], 10)
            actions.append((key, gap))
            rows.pop(0)

        def interact():
            self.assertNotIn("hatch", rows[0])
            actions.append("field")
            rows.pop(0)

        game = SimpleNamespace(st=lambda: rows[0], step=step, tap=tap, interact=interact)
        self.assertEqual(egg.finish_hatch(game), {0, 6, 9, 10, 11})
        self.assertEqual(actions, ["field", ("b", 1), "field"])

    def test_an_unexpected_naming_screen_is_not_blindly_cancelled(self):
        game = SimpleNamespace(st=lambda: dict(mode="hatch", hatch=dict(phase=10, naming=True)))
        with self.assertRaisesRegex(AssertionError, "must not enter naming"):
            egg.finish_hatch(game)

    def test_missing_nickname_phase_is_not_reported_as_a_hatch(self):
        game = SimpleNamespace(st=lambda: dict(mode="overworld", script=None, locked=False))
        with self.assertRaisesRegex(AssertionError, "never observed"):
            egg.finish_hatch(game)

    def test_each_direction_press_must_really_move_one_floor_tile(self):
        game = Floor()
        self.assertEqual(egg.walk_floor_steps(game, 3), 0)
        self.assertEqual(game.presses, ["left", "right", "left"])
        self.assertEqual(game.state["steps"], 103)
        self.assertEqual(game.pos(), ("House", 3, 5))

    def test_an_occupied_floor_lane_cannot_be_used_to_fake_steps(self):
        game = Floor()
        game.d.npcs = lambda: [{"x": 3, "y": 5}]
        with self.assertRaisesRegex(AssertionError, "unoccupied"):
            egg.walk_floor_steps(game, 250)
        self.assertEqual(game.presses, [])

    def test_a_refused_press_does_not_count_as_a_step(self):
        game = Floor()
        game.step = lambda frames: None
        with self.assertRaisesRegex(AssertionError, "step did not finish"):
            egg.walk_floor_steps(game, 1)

    def test_stop_on_hatch_preserves_the_immediate_hatch_result(self):
        game = Floor()
        ordinary_step = game.step

        def step(frames):
            ordinary_step(frames)
            game.state["script"] = "EventScript_EggHatch"

        def hatch(g):
            g.state["script"] = None

        game.step = step
        with patch.object(egg, "finish_hatch", side_effect=hatch) as finish:
            self.assertEqual(egg.walk_floor_steps(game, 256, stop_on_hatch=True), 1)
        finish.assert_called_once_with(game)
        self.assertEqual(game.state["steps"], 101)
        self.assertEqual(game.presses, ["left"])


if __name__ == "__main__":
    unittest.main()
