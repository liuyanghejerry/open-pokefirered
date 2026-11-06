"""Ending input belongs to Hall of Fame, then credits, then a cold SAVE load."""
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

import frlg
import playthrough_frlg as driver


class EndingCourse:
    whiteouts = 0

    def __init__(self, credits=False):
        self.keys = []
        self.state = {'mode': 'credits' if credits else 'hall_of_fame',
                      'map': driver.HOF_ROOM, 'hof_screen': {'phase': 'DisplayMon'},
                      'credits_at_end': False}

    def st(self):
        return self.state

    def step(self, frames):
        self.keys.append(('wait', frames))
        if self.state['mode'] == 'hall_of_fame':
            self.state['hof_screen']['phase'] = 'ExitInput'
        elif self.state['mode'] == 'credits':
            self.state['credits_at_end'] = True

    def tap(self, key, gap=1):
        assert key == 'a'
        self.keys.append(key)
        if self.state['mode'] == 'hall_of_fame':
            assert self.state['hof_screen']['phase'] == 'ExitInput'
            self.state['mode'] = 'credits'
        else:
            assert self.state['credits_at_end'], 'A cannot skip original staff/map scenes'
            self.state['mode'] = 'soft_reset'


class Ending(unittest.TestCase):
    def test_hall_of_fame_waits_for_its_final_input_before_credits(self):
        g = EndingCourse()
        self.assertEqual(driver.league_ending(g, budget=4)['mode'], 'credits')
        self.assertEqual(g.keys, [('wait', 4), 'a'])

    def test_save_failure_is_not_mashed_past_or_reported_as_game_clear(self):
        g = EndingCourse()
        g.state['hof_screen'].update(save_failed_state=6, last_save_error='write denied')
        with self.assertRaisesRegex(AssertionError, 'Hall of Fame SAVE failed: write denied'):
            driver.league_ending(g, budget=4)
        self.assertEqual(g.keys, [])

    def test_credits_reach_soft_reset_without_inventing_an_overworld_handoff(self):
        g = EndingCourse(credits=True)
        self.assertEqual(driver.league_credits(g, budget=180)['mode'], 'soft_reset')
        self.assertEqual(g.keys, [('wait', 60), 'a'])

    def test_unexpected_credits_exit_fails_instead_of_settling_a_fake_field(self):
        g = EndingCourse(credits=True)
        g.state['mode'] = 'overworld'
        with self.assertRaisesRegex(AssertionError, 'unexpected credits exit'):
            driver.league_credits(g)

    def test_cold_load_preserves_reporting_counts_without_saving_old_ram(self):
        with tempfile.TemporaryDirectory() as tmp:
            save = Path(tmp)/'forced.json'
            save.write_text('the actual forced save')
            g = object.__new__(frlg.Game)
            g.proc = object()
            g.persistent = True
            g.save_path, g.run_dir = save, Path(tmp)
            g.cwd = Path(tmp)
            g.frame0, g.battles, g.whiteouts, g.last_whiteout = 1.5, 5, 2, ('Center', 1, 2)
            g.traced = None
            g.st = lambda: {'mode': 'soft_reset'}
            g.close = Mock()
            g.save = Mock(side_effect=AssertionError('post-save RAM must not overwrite forced SAVE'))
            fresh = SimpleNamespace(proc=object(), run_dir=Path(tmp)/'fresh', save_path=save,
                                    st=lambda: {'mode': 'overworld', 'map': 'PalletTown'},
                                    whiteouts=0, battles=0, frame0=9.0)
            with patch.object(frlg, 'Game', return_value=fresh) as constructor:
                self.assertEqual(g.continue_after_reset()['map'], 'PalletTown')
            constructor.assert_called_once_with(save_path=save, cwd=Path(tmp))
            g.close.assert_called_once()
            g.save.assert_not_called()
            self.assertEqual(save.read_text(), 'the actual forced save')
            self.assertEqual((g.frame0, g.battles, g.whiteouts), (1.5, 5, 2))
            g._sync_whiteout({'whiteouts': 1, 'map': 'NewCenter', 'x': 3, 'y': 4})
            self.assertEqual((g.whiteouts, g.last_whiteout), (3, ('NewCenter', 3, 4)))


if __name__ == '__main__':
    unittest.main()
