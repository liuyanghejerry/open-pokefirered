"""Five Island navigation must preserve real connection and scene ownership."""

from types import SimpleNamespace
import unittest
from unittest.mock import patch

import five_island_playthrough as quests


class Coast:
    def __init__(self):
        self.map = "Source"
        self.xy = (1, 1)
        self.water_tiles = []
        self.d = SimpleNamespace(npcs=lambda: [])

    def grid(self):
        return {"w": 3, "h": 3, "grid": ["~~~"] * 3}

    def pos(self):
        return self.map, *self.xy

    def st(self):
        return {"x": self.xy[0], "y": self.xy[1]}

    def bfs(self, grid, start, target, **kwargs):
        return [target]

    def face(self, direction):
        pass

    def in_battle_chain(self):
        return False

    def wait(self, condition, frames):
        assert self.map == "Destination"

    def surf(self, game, x, y, **kwargs):
        self.xy = (x, y)
        self.water_tiles.append(self.xy)


class FiveIslandNavigation(unittest.TestCase):
    def test_refused_destination_wall_tries_next_real_connection_tile(self):
        game = Coast()

        def cross(g, direction, destination, **kwargs):
            if g.xy == (0, 0):
                raise AssertionError("walking left never reached Destination: source wall")
            g.map = destination

        with patch.object(quests, "surf_walk", side_effect=game.surf), \
                patch.object(quests.p, "road_item", return_value=None), \
                patch.object(quests.p, "walk_to_map", side_effect=cross):
            quests.cross_water_edge(game, "left", "Destination", range(3))
        self.assertEqual(game.water_tiles, [(0, 0), (0, 1)])

    def test_connection_retry_does_not_hide_battle_or_script_failures(self):
        game = Coast()
        with patch.object(quests, "surf_walk", side_effect=game.surf), \
                patch.object(quests.p, "road_item", return_value=None), \
                patch.object(quests.p, "walk_to_map", side_effect=AssertionError("battle input lost")):
            with self.assertRaisesRegex(AssertionError, "battle input lost"):
                quests.cross_water_edge(game, "left", "Destination", range(3))
        self.assertEqual(game.water_tiles, [(0, 0)])

    def test_refused_connection_must_still_be_on_source_map_without_battle(self):
        for changed_map, battle in ((True, False), (False, True)):
            with self.subTest(changed_map=changed_map, battle=battle):
                game = Coast()
                game.in_battle_chain = lambda: battle

                def cross(g, *args, **kwargs):
                    if changed_map:
                        g.map = "WrongMap"
                    raise AssertionError("walking left never reached Destination: interrupted")

                with patch.object(quests, "surf_walk", side_effect=game.surf), \
                        patch.object(quests.p, "road_item", return_value=None), \
                        patch.object(quests.p, "walk_to_map", side_effect=cross):
                    with self.assertRaisesRegex(AssertionError, "on the source map"):
                        quests.cross_water_edge(game, "left", "Destination", range(3))

    def test_unreachable_source_tiles_are_not_walked(self):
        game = Coast()

        def no_path(*args, **kwargs):
            raise AssertionError("no path")

        game.bfs = no_path
        with patch.object(quests, "surf_walk") as surf:
            with self.assertRaisesRegex(AssertionError, "no reachable original connection"):
                quests.cross_water_edge(game, "left", "Destination", range(3))
        surf.assert_not_called()

    def test_sea_arrival_lands_before_using_the_center_door(self):
        game = SimpleNamespace(pos=lambda: ("FiveIsland", 7, 0))
        actions = []
        with patch.object(quests, "surf_walk", side_effect=lambda g, x, y, **kw: actions.append(("bank", x, y))), \
                patch.object(quests.p, "heal_at_center", side_effect=lambda *args, **kw: actions.append(("heal",))):
            quests.five_island_heal(game)
        self.assertEqual(actions, [("bank", 18, 7), ("heal",)])

    def test_rescue_and_homecoming_each_get_their_next_native_map_callback(self):
        state = {"map": "FiveIsland_LostCave_Room10", "mode": "overworld",
                 "script": None, "locked": False,
                 "flags": ["FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY"]}
        callbacks, owners = [], []

        def step(frames):
            self.assertEqual(frames, 1)
            callbacks.append(frames)
            state["script"] = "rescue" if len(callbacks) == 1 else "homecoming"

        def scene(g, texts, braille, **kwargs):
            owners.append(state["script"])
            if state["script"] == "homecoming":
                state["flags"] = []
            state["map"] = "FiveIsland_ResortGorgeous"
            state["script"] = None

        game = SimpleNamespace(st=lambda: state, step=step, in_battle_chain=lambda st: False)
        with patch.object(quests, "scene", side_effect=scene):
            quests.wait_selphy_homecoming(game, [])
        self.assertEqual(callbacks, [1, 1])
        self.assertEqual(owners, ["rescue", "homecoming"])

    def test_missing_native_rescue_fails_without_fabricating_progress(self):
        state = {"map": "FiveIsland_LostCave_Room10", "mode": "overworld",
                 "script": None, "locked": False, "flags": []}
        callbacks = []
        game = SimpleNamespace(st=lambda: state, step=callbacks.append,
                               in_battle_chain=lambda st: False)
        with self.assertRaisesRegex(AssertionError, "did not finish"):
            quests.wait_selphy_homecoming(game, [], callbacks=3)
        self.assertEqual(callbacks, [1, 1, 1])


if __name__ == "__main__":
    unittest.main()
