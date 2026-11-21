import unittest
from unittest.mock import Mock, patch

import frlg
import icefall_playthrough as icefall
import playthrough_frlg as playthrough


class SurfElevationTests(unittest.TestCase):
    def game(self):
        # Northern shortcut crosses a 3->2 cliff; southern shore is reachable.
        grid = {'w': 3, 'h': 3, 'grid': ['..~', '.#~', '..~'],
                'elev': ['320', '3f0', '330']}
        g = frlg.Game.__new__(frlg.Game)
        g.grid = Mock(return_value=grid)
        g.st = Mock(return_value={'x': 0, 'y': 0, 'party': [], 'mode': 'overworld'})
        g.d = Mock()
        g.d.npcs.return_value = []
        return g

    def planned_route(self, **options):
        g = self.game()
        path = []
        def navigate(x, y, *, water, elev_aware, **_):
            path.extend(g.bfs(g.grid(), (0, 0), (x, y), water=water, elev_aware=elev_aware))
            return g.st()
        g.nav_to = navigate
        with patch.object(playthrough, 'spray_repel'), patch.object(icefall, 'road_item', return_value=None):
            icefall.surf_walk(g, 2, 0, **options)
        return path

    def test_elevation_route_enters_water_from_the_reachable_shore(self):
        self.assertEqual(self.planned_route(elev_aware=True),
                         [(0, 1), (0, 2), (1, 2), (2, 2), (2, 1), (2, 0)])

    def test_default_route_preserves_existing_flat_map_contract(self):
        self.assertEqual(self.planned_route(), [(1, 0), (2, 0)])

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
