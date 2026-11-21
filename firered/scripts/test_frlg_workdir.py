"""Native ordinary SAVE isolation must not redirect driver asset reads."""

from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch
import frlg


class WorkDirectory(unittest.TestCase):
    def test_private_native_slot_keeps_the_original_asset_root(self):
        root = frlg.ROOT
        with tempfile.TemporaryDirectory() as temp, patch.object(frlg, 'ensure_binary'), \
                patch.object(frlg, 'DebugClient'), patch.object(frlg.subprocess, 'Popen') as spawn:
            game = frlg.Game(save_path=Path(temp)/'save.json', cwd=temp)
            try:
                self.assertEqual(spawn.call_args.kwargs['cwd'], temp)
                self.assertEqual(frlg.ROOT, root)
                self.assertEqual(frlg.pocket_of('HYPER_POTION'), 0)
            finally:
                game.close()
                shutil.rmtree(game.run_dir)

    def test_default_process_directory_remains_the_repository_runtime_root(self):
        with patch.object(frlg, 'ensure_binary'), patch.object(frlg, 'DebugClient'), \
                patch.object(frlg.subprocess, 'Popen') as spawn:
            game = frlg.Game()
            try:
                self.assertEqual(spawn.call_args.kwargs['cwd'], str(frlg.ROOT))
                self.assertEqual(game.run_dir.parent, frlg.ROOT.parent / 'tmp')
            finally:
                game.close()
                shutil.rmtree(game.run_dir)


if __name__ == '__main__':
    unittest.main()
