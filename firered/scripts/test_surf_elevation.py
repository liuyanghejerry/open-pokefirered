import unittest
from unittest.mock import Mock, patch

import frlg
import icefall_playthrough as icefall


class SurfElevationTests(unittest.TestCase):
    def game(self):
        # Northern shortcut crosses a 3->2 cliff; southern shore is reachable.
        grid = {'w': 3, 'h': 3, 'grid': ['..~', '.#~', '..~'],
                'elev': ['320', '3f0', '330']}
        g = frlg.Game.__new__(frlg.Game)
        g.grid = Mock(return_value=grid)
        g.st = Mock(return_value={'x': 0, 'y': 0})
        g.d = Mock()
        g.d.npcs.return_value = []
        return g

    def test_elevation_route_enters_water_from_the_reachable_shore(self):
        g = self.game()
        with patch.object(icefall, 'walk') as walk, patch.object(icefall, 'surf_water') as surf, patch.object(icefall, 'road_item', return_value=None):
            icefall.surf_walk(g, 2, 0, elev_aware=True)
        self.assertEqual(walk.call_args_list[0].args, (g, 1, 2))
        self.assertTrue(walk.call_args_list[0].kwargs['elev_aware'])
        self.assertEqual(walk.call_args_list[1].args, (g, 2, 0))
        self.assertTrue(walk.call_args_list[1].kwargs['elev_aware'])
        self.assertTrue(walk.call_args_list[1].kwargs['water'])
        surf.assert_called_once_with(g, facing='right')

    def test_default_route_preserves_existing_flat_map_contract(self):
        g = self.game()
        with patch.object(icefall, 'walk') as walk, patch.object(icefall, 'surf_water'), patch.object(icefall, 'road_item', return_value=None):
            icefall.surf_walk(g, 2, 0)
        self.assertEqual(walk.call_args_list[0].args, (g, 1, 0))


    def test_surf_never_climbs_a_height_four_bank(self):
        g = self.game()
        for cells in ['~.', '~~']:
            with self.subTest(cells=cells):
                grid = {'w': 2, 'h': 1, 'grid': [cells], 'elev': ['14']}
                with self.assertRaisesRegex(AssertionError, 'no path'):
                    g.bfs(grid, (0, 0), (1, 0), water=True, elev_aware=True)

    def test_native_height_three_shore_admits_boarding_and_dismount(self):
        g = self.game()
        for cells, elev in [('~.', '13'), ('.~', '31'), ('~~', '13'), ('~~', '31')]:
            with self.subTest(cells=cells, elev=elev):
                grid = {'w': 2, 'h': 1, 'grid': [cells], 'elev': [elev]}
                self.assertEqual(g.bfs(grid, (0, 0), (1, 0), water=True, elev_aware=True), [(1, 0)])


if __name__ == '__main__':
    unittest.main()
