"""Rematch evidence must distinguish first-clear teams and duplicate species."""

import copy
import unittest

from league_rematch_playthrough import RematchRoster, ROSTERS


class RematchEvidence(unittest.TestCase):
    def test_first_clear_level_is_rejected(self):
        observer = RematchRoster('LORELEI')
        with self.assertRaisesRegex(AssertionError, 'original rematch roster'):
            observer({'battle': {'foe': 'DEWGONG', 'foe_lv': 52}})

    def test_both_steelix_levels_are_required_and_observation_is_read_only(self):
        observer = RematchRoster('BRUNO')
        for species, level in reversed(ROSTERS['BRUNO']):
            if (species, level) == ('STEELIX', 65):
                continue
            state = {'battle': {'foe': species, 'foe_lv': level}, 'rng': 123, 'rng_calls': 4}
            before = copy.deepcopy(state)
            observer(state)
            self.assertEqual(state, before)
        with self.assertRaisesRegex(AssertionError, 'missing opponents'):
            observer.complete()
        observer({'battle': {'foe': 'STEELIX', 'foe_lv': 65}})
        self.assertEqual(observer.complete(), sorted(ROSTERS['BRUNO']))


if __name__ == '__main__':
    unittest.main()
