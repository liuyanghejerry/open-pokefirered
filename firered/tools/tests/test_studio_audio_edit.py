import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,copy,io,json,struct,unittest,wave
from pathlib import Path
from unittest.mock import patch
from test_studio_audio_import import AudioImportTests,args,op,sample
import firered_studio as studio,studio_content_tools as content,studio_audio_import as audio

class AudioEditTests(unittest.TestCase):
 setUp=AudioImportTests.setUp
 tearDown=AudioImportTests.tearDown
 def seed(self,kind='bgm'):
  name='MUS_STUDIO_EDIT' if kind=='bgm' else 'SE_STUDIO_EDIT';content.save_batch(content.preview(dict(operations=[op('audio.import',name,**args(kind))]))['drafts']);return name
 def test_replace_and_loop_edit_preserve_ids_and_other_resources(self):
  name=self.seed();other=self.seed('sfx');before=audio.read(self.root,name);second=audio.read(self.root,other)
  p=content.preview(dict(operations=[op('audio.replace',name,loop_start_frame=160,revision=before['revision'])]));self.assertEqual(audio.read(self.root,name),before);content.save_batch(p['drafts']);after=audio.read(self.root,name);self.assertEqual(after['value']['id'],before['value']['id']);self.assertEqual(after['value']['loop_start_frame'],160);self.assertEqual(after['value']['wav_base64'],before['value']['wav_base64']);self.assertEqual(audio.read(self.root,other),second)
  with self.assertRaises(FileExistsError):content.save_batch(p['drafts'])
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[op('audio.replace',name,loop_start_frame=0,revision=before['revision'])]))
 def test_trim_preserves_interleaved_pcm_and_moves_loop_relative_to_clip(self):
  name=self.seed();out=io.BytesIO();frames=[struct.pack('<hh',100+i,-100-i) for i in range(800)]
  with wave.open(out,'wb') as w:w.setnchannels(2);w.setsampwidth(2);w.setframerate(8000);w.writeframes(b''.join(frames))
  content.save_batch(content.preview(dict(operations=[op('audio.replace',name,wav_base64=base64.b64encode(out.getvalue()).decode())]))['drafts']);p=content.preview(dict(operations=[op('audio.edit',name,start_frame=40,end_frame=400)]));content.save_batch(p['drafts']);value=audio.read(self.root,name)['value'];self.assertEqual((value['frames'],value['loop_start_frame'],value['id']),(360,40,32768))
  with wave.open(io.BytesIO(base64.b64decode(value['wav_base64'])),'rb') as w:self.assertEqual(w.readframes(360),b''.join(frames[40:400]))
 def test_crop_excluding_old_loop_requires_explicit_new_loop(self):
  name=self.seed()
  with self.assertRaises(ValueError):content.preview(dict(operations=[op('audio.edit',name,start_frame=100,end_frame=400)]))
  p=content.preview(dict(operations=[op('audio.edit',name,start_frame=100,end_frame=400,loop_start_frame=10)]));content.save_batch(p['drafts']);self.assertEqual(audio.read(self.root,name)['value']['loop_start_frame'],10)
 def test_import_edit_replace_chain_uses_unsaved_context(self):
  name='MUS_STUDIO_CHAIN';p=content.preview(dict(operations=[op('audio.import',name,**args()),op('audio.edit',name,start_frame=40,end_frame=400),op('audio.replace',name,loop_start_frame=80)]));self.assertEqual(len(p['drafts']),1);content.save_batch(p['drafts']);self.assertEqual(audio.read(self.root,name)['value']['frames'],360)
  draft=content.read_target('audio',name);draft['value']['loop_start_frame']=90;p=content.preview(dict(operations=[op('audio.edit',name,start_frame=10,end_frame=300)]),dict(drafts=[draft]));self.assertEqual(p['drafts'][0]['value']['loop_start_frame'],80)
 def test_replacement_preview_and_save_share_normalized_pcm(self):
  name=self.seed();encoded=base64.b64encode(sample()+b'ignored trailing bytes').decode();p=content.preview(dict(operations=[op('audio.replace',name,wav_base64=encoded)]));self.assertEqual(base64.b64decode(p['drafts'][0]['value']['wav_base64']),sample());content.save_batch(p['drafts']);self.assertEqual(audio.wav_path(self.root,name).read_bytes(),sample())
 def test_invalid_native_kind_and_trim_ranges_rejected(self):
  name=self.seed()
  for tool,values in [('audio.replace',dict(kind='sfx')),('audio.edit',dict(start_frame=True)),('audio.edit',dict(end_frame=801)),('audio.edit',dict(start_frame=400,end_frame=400)),('audio.replace',dict(wav_base64='bad'))]:
   with self.subTest(tool=tool,values=values),self.assertRaises(ValueError):content.preview(dict(operations=[op(tool,name,**values)]))
  with self.assertRaises(ValueError):content.preview(dict(operations=[op('audio.replace','MUS_PALLET',loop_start_frame=0)]))
  name=self.seed('sfx')
  with self.assertRaises(ValueError):content.preview(dict(operations=[op('audio.edit',name,loop_start_frame=1)]))
 def test_direct_partial_write_restores_original_wav_and_catalog(self):
  name=self.seed();before=audio.read(self.root,name);paths=[audio.path(self.root),audio.wav_path(self.root,name)];raw={p:p.read_bytes() for p in paths};replace=Path.replace
  def fail(p,target):
   if p==audio.path(self.root).with_suffix('.tmp'):raise OSError('catalog replace failed')
   return replace(p,target)
  with patch.object(Path,'replace',fail),self.assertRaises(OSError):audio.save(self.root,name,dict(args(),loop_start_frame=200),before['revision'])
  self.assertEqual({p:p.read_bytes() for p in paths},raw)
 def test_batch_late_failure_restores_replaced_audio(self):
  name=self.seed();p=content.preview(dict(operations=[op('audio.edit',name,start_frame=40,end_frame=400),op('text.create','Audio_Edit_Failure',value='test$')]));paths=[audio.path(self.root),audio.wav_path(self.root,name),self.root/'assets/text/lines.json'];before={p:p.read_bytes() for p in paths};save=studio.save_record
  def fail(table,*a,**kw):
   if table=='texts':raise OSError('late text failure')
   return save(table,*a,**kw)
  with patch.object(studio,'save_record',side_effect=fail),self.assertRaises(OSError):content.save_batch(p['drafts'])
  self.assertEqual({p:p.read_bytes() for p in paths},before)
if __name__=='__main__':unittest.main()
