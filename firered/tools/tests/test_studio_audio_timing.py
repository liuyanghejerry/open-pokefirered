import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import tempfile
import unittest
from pathlib import Path
import studio_audio

class AudioTimingTests(unittest.TestCase):
    def test_native_script_wait_uses_song_hold_not_wave_tail(self):
        root=Path(__file__).resolve().parents[2]
        timing=studio_audio.sfx_timing(root,{'tables':{'audio':{}}})
        self.assertEqual(timing['SE_SELECT'],dict(frames=9,player=2,priority=5,gate=True))
        self.assertEqual(timing['SE_BAG_CURSOR']['frames'],4)
        self.assertTrue(all(name.startswith('SE_') for name in timing))

    def test_custom_rounds_up_like_runtime_and_ignores_music_cries(self):
        audio={'AUDIO_SHORT':dict(kind='sfx',rate=8000,samples=[0]*134),'AUDIO_SECOND':dict(kind='sfx',rate=8000,samples=[0]*8000),'AUDIO_CRY':dict(kind='cry'), 'AUDIO_MUSIC':dict(kind='bgm')}
        before=json.dumps(audio)
        with tempfile.TemporaryDirectory() as tmp:
            timing=studio_audio.sfx_timing(Path(tmp),{'tables':{'audio':audio}})
        self.assertEqual(timing['AUDIO_SHORT'],dict(frames=2,player=1,priority=5,gate=True))
        self.assertEqual(timing['AUDIO_SECOND']['frames'],60)
        self.assertEqual(set(timing),{'AUDIO_SHORT','AUDIO_SECOND'})
        self.assertEqual(before,json.dumps(audio))
