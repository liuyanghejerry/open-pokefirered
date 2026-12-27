import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import io,json,struct,tempfile,unittest,wave
from pathlib import Path
import firered_studio as studio
import studio_audio as audio
import studio_content_tools as content

class AudioTests(unittest.TestCase):
    def test_bfp_stereo_decodes_to_standard_pcm(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);folder=root/'assets/bgm';folder.mkdir(parents=True)
            # Six-bit code +1 shifted once, then code -1 shifted twice.
            payload=bytes([1])+bytes([4,16,65])*4+bytes([2])+bytes([255])*12
            raw=b'RIFF'+struct.pack('<I',36+len(payload))+b'WAVEfmt '+struct.pack('<IHHIIHH',16,1,2,8000,16000,2,6)+b'data'+struct.pack('<I',len(payload))+payload
            (folder/'shared.wav').write_bytes(raw)
            row=dict(name='MUS_TEST',label='different_label',file='shared.wav',seconds=.002,rate=8000)
            (folder/'index.json').write_text(json.dumps({'songs':[row]}))
            converted=audio.wav(root,'bgm','MUS_TEST')
            with wave.open(io.BytesIO(converted)) as wav:
                self.assertEqual((wav.getnchannels(),wav.getsampwidth(),wav.getframerate(),wav.getnframes()),(2,2,8000,16))
                self.assertEqual(struct.unpack('<32h',wav.readframes(16)),(2,-4)*16)
            self.assertEqual((folder/'shared.wav').read_bytes(),raw)
            self.assertEqual(audio.catalog(root)[0]['source'],'assets/bgm/shared.wav')
            with self.assertRaises(ValueError):audio.wav(root,'bgm','../../elsewhere')
            with self.assertRaises(ValueError):audio.catalog(root,'../bgm')
    def test_real_catalog_aliases_sfx_and_map_resource(self):
        rows=audio.catalog(studio.ROOT);self.assertEqual(len(rows),91)
        alias=next(r for r in rows if r['id']=='MUS_VIRIDIAN_FOREST')
        self.assertEqual(alias['source'],'assets/bgm/mus_sevii_dungeon.wav')
        source=studio.ROOT/'assets/sfx/se_select.wav'
        self.assertEqual(audio.wav(studio.ROOT,'sfx','SE_SELECT'),source.read_bytes())
        record=content.read_target('map-settings','PalletTown')
        self.assertEqual(record['resources']['sounds'][0]['id'],record['value']['music'])
        self.assertFalse(audio.resources(studio.ROOT,'MUS_NONE')['sounds'])
    def test_audio_byte_ranges(self):
        self.assertEqual(audio.byte_range(None,100),(0,99,False))
        self.assertEqual(audio.byte_range('bytes=10-19',100),(10,19,True))
        self.assertEqual(audio.byte_range('bytes=90-',100),(90,99,True))
        self.assertEqual(audio.byte_range('bytes=-8',100),(92,99,True))
        for value in ('bytes=100-','bytes=20-10','bytes=-0','bytes=0-1,3-4','bytes=-'):
            with self.assertRaises(ValueError):audio.byte_range(value,100)

if __name__=='__main__':unittest.main()
