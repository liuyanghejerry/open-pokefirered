import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import copy
import io
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import studio_assistant_visuals as visuals


def context():
    image = io.BytesIO()
    Image.new('RGB', (720, 180), (20, 80, 140)).save(image, format='PNG')
    value = {'enabled': True, 'entry': 'Move_TACKLE', 'labels': {'Move_TACKLE': [['end']]}}
    return dict(table='move-animations', id='TACKLE', value=value, visuals=[dict(
        kind='animation', id='TACKLE', value=copy.deepcopy(value), frames=[0, 12, 38], selected=12,
        total_frames=38, terminated=True, scene=dict(doubles=False, attacker=0, target=1, turn=0),
        image='data:image/png;base64,' + base64.b64encode(image.getvalue()).decode())])


class VisualTests(unittest.TestCase):
    def test_normalized_pixels_and_metadata_no_base64_or_caller_path_in_model_context(self):
        current = context()
        with tempfile.TemporaryDirectory() as tmp:
            text, paths, receipts = visuals.prepare_editor(current, Path(tmp))
            self.assertEqual(Image.open(paths[0]).getpixel((10, 10)), (20, 80, 140))
            self.assertNotIn('image', text['visuals'][0])
            self.assertEqual(text['visuals'][0]['frames'], [0, 12, 38])
            self.assertEqual(len(receipts[0]['sha256']), 64)
            self.assertIn('image', current['visuals'][0])
        self.assertFalse(paths[0].exists())

    def test_stale_program_and_cross_record_visual_rejected(self):
        for key, value in [('value', {}), ('id', 'SURF'), ('table', 'moves')]:
            c = context(); c[key] = value
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, '不一致'):
                visuals.prepare_editor(c)

    def test_invalid_frame_scene_or_image_never_starts_a_model_job(self):
        import studio_assistant as assistant
        before = set(assistant.JOBS)
        for key, value in [('image', '/etc/passwd'), ('image', 'https://example.com/a.png'), ('image', 'data:image/png;base64,broken!'), ('frames', [12, 0]), ('selected', 17), ('scene', dict(doubles=False, attacker=2, target=1, turn=0))]:
            c = context(); c['visuals'][0][key] = value
            with self.subTest(key=key, value=value), patch('studio_assistant.shutil.which', return_value='/test/codex'), self.assertRaisesRegex(ValueError, '附图|PNG|帧编号|场景'):
                assistant.start('检查附图', c)
        self.assertEqual(set(assistant.JOBS), before)

    def test_non_png_and_dimensions_rejected(self):
        for format, size in [('JPEG', (720, 180)), ('PNG', (2048, 2048))]:
            out = io.BytesIO(); Image.new('RGB', size).save(out, format=format)
            c = context(); c['visuals'][0]['image'] = 'data:image/png;base64,' + base64.b64encode(out.getvalue()).decode()
            with self.subTest(format=format, size=size), self.assertRaises(ValueError):
                visuals.prepare_editor(c)


if __name__ == '__main__':
    unittest.main()
