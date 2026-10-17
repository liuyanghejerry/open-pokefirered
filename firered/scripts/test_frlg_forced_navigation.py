"""Forced rides own control and may leave the planned walking segment."""
import unittest
from types import SimpleNamespace
import frlg


class Ride:
    nav_to = frlg.Game.nav_to
    bfs = frlg.Game.bfs
    in_battle_chain = frlg.Game.in_battle_chain

    def __init__(self, already_riding=False):
        self.xy = (0, 5) if already_riding else (0, 7)
        self.forced_frames = 32 if already_riding else 0
        self.pending = None
        self.keys = []
        self.whiteouts = 0
        self.d = SimpleNamespace(press=self.press, npcs=lambda: [])

    def st(self):
        # Between held movements the step can report stationary while the
        # native forced-movement owner still holds the field.
        return {'map': 'SpinRoom', 'x': self.xy[0], 'y': self.xy[1],
                'mode': 'overworld', 'moving': False, 'locked': False,
                'script': None, 'party': [{'hp': 100, 'max': 100}], 'bag': [], 'repel': 0}

    def pos(self):
        return 'SpinRoom', *self.xy

    def grid(self):
        behaviors = [[0] * 3 for _ in range(8)]
        behaviors[6][0] = 0x56  # native UP arrow
        behaviors[1][0] = 0x58  # native stop
        return {'map': 'SpinRoom', 'w': 3, 'h': 8, 'grid': ['...'] * 8,
                'behaviors': behaviors, 'forced_movement': bool(self.forced_frames)}

    def press(self, key):
        self.keys.append(key)
        if not self.forced_frames:
            self.pending = key

    def step(self, frames):
        if self.forced_frames:
            self.forced_frames = max(0, self.forced_frames - frames)
            if not self.forced_frames:
                self.xy = (0, 1)
            return
        key, self.pending = self.pending, None
        if key is None:
            return
        if self.xy == (0, 7) and key == 'up':
            # The input enters the arrow, then the native rider already
            # starts its next cell before the driver's observation.
            self.xy, self.forced_frames = (0, 5), 32
            return
        dx, dy = {'up': (0, -1), 'down': (0, 1), 'left': (-1, 0), 'right': (1, 0)}[key]
        candidate = self.xy[0] + dx, self.xy[1] + dy
        if 0 <= candidate[0] < 3 and 0 <= candidate[1] < 8:
            self.xy = candidate


class Expiry(Ride):
    def __init__(self):
        super().__init__();self.expiry_frames=48;self.waited=0
    def st(self):
        state=super().st()
        if self.expiry_frames:
            state.update(mode='vs_seeker',vs_seeker_task={'phase':4,'effect':3},locked=False)
        return state
    def step(self,frames):
        if self.expiry_frames:
            self.expiry_frames=max(0,self.expiry_frames-frames);self.waited+=frames;return
        super().step(frames)
    def press(self,key):
        assert not self.expiry_frames,'native expiry task still owns the field'
        super().press(key)


class ForcedNavigation(unittest.TestCase):
    def test_native_expiry_cleanup_waits_without_queueing_directions(self):
        g=Expiry();g.nav_to(2,7,tries=20)
        self.assertEqual(g.xy,(2,7));self.assertEqual(g.keys,['right','right'])
        self.assertGreaterEqual(g.waited,48)
    def test_native_expiry_cleanup_finishes_even_when_already_at_goal(self):
        g=Expiry();result=g.nav_to(0,7,tries=20)
        self.assertEqual(result['mode'],'overworld');self.assertEqual(g.keys,[])
        self.assertFalse(g.expiry_frames)

    def test_goal_stop_ends_segment_without_extra_pad_input(self):
        g = Ride()
        g.nav_to(0, 1, tries=20)
        self.assertEqual(g.xy, (0, 1))
        self.assertEqual(g.keys, ['up'])

    def test_displaced_segment_replans_from_native_stop(self):
        g = Ride()
        g.nav_to(2, 1, tries=20)
        self.assertEqual(g.xy, (2, 1))
        self.assertEqual(g.keys, ['up', 'right', 'right'])

    def test_arrow_goal_returns_the_ride_landing_with_control_released(self):
        g = Ride()
        result = g.nav_to(0, 6, tries=20)
        self.assertEqual((result['x'], result['y']), (0, 1))
        self.assertFalse(g.forced_frames)
        self.assertEqual(g.keys, ['up'])

    def test_existing_forced_owner_blocks_directions_between_steps(self):
        g = Ride(already_riding=True)
        g.nav_to(2, 1, tries=20)
        self.assertEqual(g.keys, ['right', 'right'])


if __name__ == '__main__':
    unittest.main()
