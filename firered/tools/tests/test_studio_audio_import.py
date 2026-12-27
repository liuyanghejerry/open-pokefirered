import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,io,json,shutil,struct,tempfile,unittest,wave
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_audio_import as imported
import studio_audio

def sample(channels=2,depth=2):
    out=io.BytesIO()
    with wave.open(out,'wb') as w:
        w.setnchannels(channels);w.setsampwidth(depth);w.setframerate(8000)
        w.writeframes((struct.pack('<hh',1200,-800) if depth==2 and channels==2 else b'\x90')*800)
    return out.getvalue()
def args(kind='bgm'):return dict(kind=kind,wav_base64=base64.b64encode(sample()).decode(),loop_start_frame=80 if kind=='bgm' else 0)
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
class AudioImportTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name);(self.root/'assets').mkdir();(self.root/'crates').symlink_to(studio.ROOT/'crates',target_is_directory=True)
        for p in (studio.ROOT/'assets').iterdir():
            if p.name in ('editor','scripts','text'):shutil.copytree(p,self.root/'assets'/p.name)
            else:(self.root/'assets'/p.name).symlink_to(p,target_is_directory=p.is_dir())
        self.p=patch.object(studio,'ROOT',self.root);self.p.start()
    def tearDown(self):self.p.stop();self.tmp.cleanup()
    def test_import_and_map_binding_are_atomic(self):
        before=imported.path(self.root).read_bytes()
        plan=content.preview(dict(operations=[op('audio.import','MUS_STUDIO_TEST',**args()),op('map.settings','PalletTown',changes={'music':'MUS_STUDIO_TEST'})]))
        self.assertEqual(imported.path(self.root).read_bytes(),before)
        saved=studio.save_record
        with patch.object(studio,'save_record',side_effect=OSError('save failed')):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        self.assertEqual(imported.path(self.root).read_bytes(),before)
        self.assertFalse(imported.wav_path(self.root,'MUS_STUDIO_TEST').exists())
        content.save_batch(plan['drafts'])
        self.assertEqual(studio.read_record('map-settings','PalletTown')['value']['music'],'MUS_STUDIO_TEST')
        row=next(r for r in studio_audio.catalog(self.root) if r['id']=='MUS_STUDIO_TEST')
        self.assertAlmostEqual(row['loop_seconds'],.09)
        self.assertEqual(studio_audio.wav(self.root,'bgm','MUS_STUDIO_TEST'),sample())
        with self.assertRaises(FileExistsError):content.save_batch(plan['drafts'])
        with self.assertRaises(ValueError):content.preview(dict(operations=[op('audio.import','MUS_STUDIO_TEST',**args())]))
    def test_reject_invalid_audio_and_keep_ids_stable(self):
        for value in [dict(args(),loop_start_frame=800),dict(args(),loop_start_frame=True),dict(args(),wav_base64='broken'),dict(args(),kind='sfx')]:
            with self.assertRaises(ValueError):imported.validate(self.root,'MUS_STUDIO_TEST',value)
        with self.assertRaises(ValueError):imported.wav_path(self.root,'../x')
        for name,kind in [('SE_STUDIO_FIRST','sfx'),('MUS_STUDIO_SECOND','bgm')]:
            content.save_batch(content.preview(dict(operations=[op('audio.import',name,**args(kind))]))['drafts'])
        rows=imported.library(self.root)['sounds'];self.assertEqual([r['id'] for r in rows],[32768,32769]);self.assertEqual(rows[0]['channels'],2)
        raw=sample()[:-2]
        with self.assertRaises(ValueError):imported.validate(self.root,'MUS_STUDIO_BAD',dict(args(),wav_base64=base64.b64encode(raw).decode()))
if __name__=='__main__':unittest.main()
