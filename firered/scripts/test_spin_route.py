import unittest
from spin_route import landing, plan

def grid(rows):
    return {'w': len(rows[0]), 'h': len(rows), 'grid': ['.' * len(rows[0]) for _ in rows], 'behaviors': rows}

class SpinRoute(unittest.TestCase):
    def test_plain_floor_retains_last_arrow_until_stop(self):
        g = grid([[0, 0x54, 0, 0, 0x58, 0]])
        self.assertEqual(landing(g, (0, 0), 'right'), (4, 0))
        self.assertEqual(plan(g, (0, 0), (2, 0)), [((0, 0), 'right', (4, 0)), ((4, 0), 'left', (3, 0)), ((3, 0), 'left', (2, 0))])
    def test_next_arrow_redirects_chain_across_plain_tiles(self):
        self.assertEqual(landing(grid([[0, 0, 0x58], [0, 0, 0], [0, 0x54, 0x56]]), (0, 2), 'right'), (2, 0))
    def test_collision_ends_chain_before_occupied_tile(self):
        g = grid([[0, 0x54, 0, 0x58]])
        self.assertEqual(landing(g, (0, 0), 'right', {(3, 0)}), (2, 0))
        self.assertIsNone(landing(g, (0, 0), 'right', {(1, 0)}))
    def test_edges_and_elevation_apply_to_every_forced_step(self):
        g = grid([[0, 0x54, 0, 0x58]]); g['edges'] = ['0080']
        self.assertEqual(landing(g, (0, 0), 'right'), (2, 0))
        g['edges'] = ['0000']; g['elev'] = ['3334']
        self.assertEqual(landing(g, (0, 0), 'right'), (2, 0))
    def test_forced_cycle_has_no_controllable_endpoint(self):
        g = grid([[0x54, 0x57], [0x56, 0x55]])
        self.assertIsNone(landing(g, (0, 0), 'right'))
        with self.assertRaisesRegex(AssertionError, 'no spin route'): plan(g, (0, 0), (1, 0))

if __name__ == '__main__': unittest.main()
