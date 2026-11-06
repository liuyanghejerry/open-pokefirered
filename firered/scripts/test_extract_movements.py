"""Assembly labels share movement bytes; only step_end terminates a program."""
from pathlib import Path
import tempfile
import unittest

import extract_movements as extract


class MovementExtraction(unittest.TestCase):
    def extract(self, source):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'scripts.inc'
            path.write_text(source)
            return {name: extract.keep(name, body)
                    for name, body in extract.sequences(path, extract.macros(path)).items()}

    def test_tower_doubles_exit_includes_the_shared_knockout_suffix(self):
        rows = self.extract('''TrainerTower_Movement_DoublesTrainer2OutOfWay::
    walk_right
TrainerTower_Movement_LastKnockoutTrainerOutOfWay:
    walk_up
    face_down
    step_end
''')
        self.assertEqual(rows['TrainerTower_Movement_DoublesTrainer2OutOfWay'],
                         ['walk_right', 'walk_up', 'face_down', 'step_end'])
        self.assertEqual(rows['TrainerTower_Movement_LastKnockoutTrainerOutOfWay'],
                         ['walk_up', 'face_down', 'step_end'])

    def test_empty_aliases_and_expanded_macros_retain_the_same_program(self):
        rows = self.extract('''.macro turn_and_step
    face_up @ inline explanation
    walk_up
    .endm
First:: @ another entry address
Second:
    turn_and_step
Tail:
    step_end
Unrelated:
    walk_down
    step_end
''')
        self.assertEqual(rows['First'], ['face_up', 'walk_up', 'step_end'])
        self.assertEqual(rows['First'], rows['Second'])
        self.assertEqual(rows['Tail'], ['step_end'])
        self.assertEqual(rows['Unrelated'], ['walk_down', 'step_end'])

    def test_unterminated_or_unsupported_prefix_cannot_become_a_partial_program(self):
        for gap in ('', '.byte 0', 'unknown_action'):
            with self.subTest(gap=gap):
                rows = self.extract(f'''Broken:
    walk_right
    {gap}
''')
                self.assertIsNone(rows['Broken'])
        rows = self.extract('''Broken:
    walk_right
    .align 2
Next:
    walk_up
    step_end
''')
        self.assertIsNone(rows['Broken'])
        self.assertEqual(rows['Next'], ['walk_up', 'step_end'])

    def test_explicit_end_prevents_consuming_following_data_or_program(self):
        rows = self.extract('''Done:
    walk_left
    step_end
    .byte 0xff
Next:
    walk_right
    step_end
''')
        self.assertEqual(rows['Done'], ['walk_left', 'step_end'])
        self.assertEqual(rows['Next'], ['walk_right', 'step_end'])


if __name__ == '__main__':
    unittest.main()
