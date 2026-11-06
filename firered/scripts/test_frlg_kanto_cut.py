"""Route 2's distant tree must enter the camera before its absence is trusted."""

import unittest
from types import SimpleNamespace
from unittest.mock import patch

import playthrough_frlg as p


class KantoCutGate(unittest.TestCase):
    def test_offscreen_tree_is_observed_before_entering_the_cave(self):
        for standing in (True, False):
            with self.subTest(standing=standing):
                state = {'map': 'Route2', 'x': 9, 'y': 1}
                tree = {'standing': standing, 'visible': False}
                game = SimpleNamespace(st=lambda: state,
                                       npc_at=lambda x, y: {'sprite': 'cut_tree'}
                                       if tree['standing'] and tree['visible'] else None)

                def approach(g, x, y, **_):
                    self.assertEqual((x, y), (11, 12), 'the north stand is walkable; (10,13) is a wall')
                    state.update(x=x, y=y)
                    tree['visible'] = True

                def cut(g, tile, **_):
                    self.assertTrue(tree['visible'])
                    self.assertEqual(tile, (11, 13))
                    tree['standing'] = False

                def enter(g, destination, **_):
                    self.assertFalse(tree['standing'], 'the actual gate must be open')
                    self.assertEqual(destination, 'DiglettsCave_NorthEntrance')
                    state['map'] = 'VermilionCity'  # remainder of the existing road is outside this test

                with patch.object(p, 'walk', side_effect=approach) as walk, \
                        patch.object(p, 'cut_tree', side_effect=cut) as fell, \
                        patch.object(p, 'leave_map_by_warp', side_effect=enter):
                    p.the_kanto_road(game, item='POTION')
                self.assertEqual(walk.call_count, 1)
                self.assertEqual(fell.call_count, int(standing))


if __name__ == '__main__':
    unittest.main()
