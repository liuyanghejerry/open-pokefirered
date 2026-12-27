"""PCM oracles for gain/fades, bounded independent-channel waveforms and saves."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,io,struct,unittest,wave
from unittest.mock import patch
import test_studio_audio_import as fixtures
import studio_audio_import as audio,studio_content_tools as content,firered_studio as studio,studio_audio

def encoded(values,channels=1,depth=2):
 out=io.BytesIO()
 with wave.open(out,'wb') as w:
  w.setnchannels(channels);w.setsampwidth(depth);w.setframerate(8000)
  w.writeframes(bytes(values) if depth==1 else struct.pack('<'+'h'*len(values),*values))
 return base64.b64encode(out.getvalue()).decode()

def decoded(value):
 with wave.open(io.BytesIO(base64.b64decode(value['wav_base64'])),'rb') as w:
  raw=w.readframes(w.getnframes())
  return list(raw) if w.getsampwidth()==1 else list(struct.unpack('<'+'h'*(len(raw)//2),raw))

class AudioProcessingTests(unittest.TestCase):
 setUp=fixtures.AudioImportTests.setUp
 tearDown=fixtures.AudioImportTests.tearDown
 def plan(self,values,channels=1,depth=2,**edit):
  name='MUS_STUDIO_PROCESS';seed=dict(kind='bgm',wav_base64=encoded(values,channels,depth),loop_start_frame=0)
  return content.preview(dict(operations=[fixtures.op('audio.import',name,**seed),fixtures.op('audio.edit',name,**edit)]))
 def test_stereo_gain_fades_have_independent_signed_channels(self):
  p=self.plan([1000,-1000]*6,channels=2,gain_percent=200,fade_in_frames=3,fade_out_frames=3)
  self.assertEqual(decoded(p['drafts'][0]['value']),[0,0,1000,-1000,2000,-2000,2000,-2000,1000,-1000,0,0])
  self.assertEqual(p['drafts'][0]['audio_metadata']['channels'],2)
  self.assertFalse(audio.wav_path(self.root,'MUS_STUDIO_PROCESS').exists())
  content.save_batch(p['drafts']);saved=audio.read(self.root,'MUS_STUDIO_PROCESS')['value']
  self.assertEqual(saved['id'],32768);self.assertEqual(saved['wav_base64'],p['drafts'][0]['value']['wav_base64'])
  self.assertEqual(studio_audio.wav(self.root,'bgm','MUS_STUDIO_PROCESS'),base64.b64decode(saved['wav_base64']))
 def test_unsigned_8bit_silence_and_saturation(self):
  p=self.plan([0,64,128,192,255],depth=1,gain_percent=200)
  self.assertEqual(decoded(p['drafts'][0]['value']),[0,0,128,255,255])
  p=self.plan([0,64,128,192,255],depth=1,gain_percent=0)
  self.assertEqual(decoded(p['drafts'][0]['value']),[128]*5)
 def test_signed_clipping_and_rounding_toward_zero(self):
  p=self.plan([-32768,-20000,-1,1,20000,32767],gain_percent=400)
  self.assertEqual(decoded(p['drafts'][0]['value']),[-32768,-32768,-4,4,32767,32767])
  p=self.plan([-3,-1,1,3],gain_percent=50)
  self.assertEqual(decoded(p['drafts'][0]['value']),[-1,0,0,1])
 def test_overlap_single_frame_endpoints_and_noop(self):
  p=self.plan([1000]*3,fade_in_frames=3,fade_out_frames=3)
  self.assertEqual(decoded(p['drafts'][0]['value']),[0,250,0])
  p=self.plan([1000]*3,fade_in_frames=1,fade_out_frames=1)
  self.assertEqual(decoded(p['drafts'][0]['value']),[0,1000,0])
  p=self.plan([-32768,-1,0,1,32767],gain_percent=100)
  self.assertEqual(p['drafts'][0]['value']['wav_base64'],encoded([-32768,-1,0,1,32767]))
 def test_crop_precedes_processing_and_preserves_loop(self):
  p=self.plan([1000]*10,start_frame=2,end_frame=8,loop_start_frame=2,gain_percent=200,fade_in_frames=3)
  self.assertEqual(decoded(p['drafts'][0]['value']),[0,1000,2000,2000,2000,2000])
  self.assertEqual(p['drafts'][0]['value']['loop_start_frame'],2)
 def test_invalid_processing_never_writes(self):
  before=audio.path(self.root).read_bytes()
  for args in [dict(gain_percent=v) for v in [True,1.5,-1,401,'100']]+[dict(fade_in_frames=v) for v in [True,1.5,-1,4]]+[dict(fade_out_frames=4)]:
   with self.subTest(args=args),self.assertRaises(ValueError):self.plan([1,2,3],**args)
  self.assertEqual(audio.path(self.root).read_bytes(),before)
 def test_waveform_is_bounded_and_preserves_channel_extremes(self):
  p=self.plan([1000,-2000]*300,channels=2,gain_percent=100);w=p['drafts'][0]['audio_waveform']
  self.assertEqual(w['frames'],300);self.assertEqual(len(w['bins']),256)
  self.assertTrue(all(b==[[1000,1000],[-2000,-2000]] for b in w['bins']))
  # Construct a stereo source explicitly, independently of the edit path.
  w=audio.waveform(base64.b64decode(encoded([1000,-2000]*300,2)))
  self.assertEqual(w['channels'],2);self.assertEqual(len(w['bins']),256)
  self.assertTrue(all(b==[[1000,1000],[-2000,-2000]] for b in w['bins']))
  self.assertEqual(w['peak_percent'],6.1)
 def test_late_batch_failure_rolls_back_processed_samples(self):
  p=self.plan([1000,-1000]*6,2,gain_percent=100);content.save_batch(p['drafts'])
  files=[audio.path(self.root),audio.wav_path(self.root,'MUS_STUDIO_PROCESS'),self.root/'assets/text/lines.json'];before={p:p.read_bytes() for p in files}
  p=content.preview(dict(operations=[fixtures.op('audio.edit','MUS_STUDIO_PROCESS',gain_percent=200,fade_out_frames=6),fixtures.op('text.create','Audio_Process_Rollback',value='Test$')]))
  real=studio.save_record
  def fail(table,*a,**kw):
   if table=='texts':raise OSError('late failure')
   return real(table,*a,**kw)
  with patch.object(studio,'save_record',side_effect=fail),self.assertRaises(OSError):content.save_batch(p['drafts'])
  self.assertEqual({p:p.read_bytes() for p in files},before)
if __name__=='__main__':unittest.main()
