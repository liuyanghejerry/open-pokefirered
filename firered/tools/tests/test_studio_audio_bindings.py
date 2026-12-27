import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
from test_studio_audio_import import AudioImportTests,args,op,sample
import firered_studio as studio,studio_content_tools as content,studio_audio_import as audio,studio_audio_bindings as bindings,studio_audio

class AudioBindingTests(unittest.TestCase):
 setUp=AudioImportTests.setUp
 tearDown=AudioImportTests.tearDown
 def plan(self,*operations):return content.preview(dict(operations=list(operations)))['drafts']
 def seed(self):
  content.save_batch(self.plan(op('audio.import','MUS_STUDIO_BIND',**args()),op('audio.import','SE_STUDIO_BIND',**args('sfx'))))
 def test_import_bind_and_restore_preserve_native_assets(self):
  native=self.root/'assets/bgm/index.json';before=native.read_bytes();drafts=self.plan(op('audio.import','MUS_STUDIO_BIND',**args()),op('audio.bind','MUS_PALLET',source='MUS_STUDIO_BIND'));self.assertEqual(bindings.read(self.root)['value']['bindings'],{});content.save_batch(drafts)
  self.assertEqual(bindings.read(self.root)['value']['bindings'],{'MUS_PALLET':'MUS_STUDIO_BIND'});self.assertEqual(studio_audio.wav(self.root,'bgm','MUS_PALLET'),sample());self.assertNotEqual(studio_audio.wav(self.root,'bgm','MUS_PALLET',original=True),sample());self.assertEqual(native.read_bytes(),before)
  row=next(r for r in studio_audio.catalog(self.root) if r['id']=='MUS_PALLET');self.assertEqual(row['replacement'],'MUS_STUDIO_BIND');self.assertAlmostEqual(row['seconds'],.1)
  content.save_batch(self.plan(op('audio.bind','MUS_PALLET',source=None)));self.assertEqual(studio_audio.wav(self.root,'bgm','MUS_PALLET'),studio_audio.wav(self.root,'bgm','MUS_PALLET',original=True))
 def test_kinds_native_targets_missing_sources_and_cycles_rejected(self):
  self.seed()
  for target,source in [('SE_SELECT','MUS_STUDIO_BIND'),('MUS_PALLET','SE_STUDIO_BIND'),('MUS_NONE','MUS_STUDIO_BIND'),('MUS_STUDIO_BIND','MUS_PALLET'),('MUS_PALLET','MUS_PALLET'),('MUS_PALLET','MUS_STUDIO_MISSING')]:
   with self.subTest(target=target,source=source),self.assertRaises(ValueError):self.plan(op('audio.bind',target,source=source))
 def test_stale_binding_draft_conflicts(self):
  self.seed();drafts=self.plan(op('audio.bind','MUS_PALLET',source='MUS_STUDIO_BIND'));content.save_batch(self.plan(op('audio.bind','SE_SELECT',source='SE_STUDIO_BIND')))
  with self.assertRaises(FileExistsError):content.save_batch(drafts)
 def test_unsaved_bindings_are_preserved(self):
  self.seed();draft=content.read_target('audio-bindings','overview');draft['value']['bindings']['SE_SELECT']='SE_STUDIO_BIND';p=content.preview(dict(operations=[op('audio.bind','MUS_PALLET',source='MUS_STUDIO_BIND')]),dict(drafts=[draft]));self.assertEqual(set(p['drafts'][0]['value']['bindings']),{'SE_SELECT','MUS_PALLET'})
 def test_bound_source_cannot_retire_until_unbound_same_batch(self):
  self.seed();content.save_batch(self.plan(op('audio.bind','MUS_PALLET',source='MUS_STUDIO_BIND')))
  with self.assertRaises(ValueError):self.plan(op('record.remove','audio:MUS_STUDIO_BIND'))
  content.save_batch(self.plan(op('audio.bind','MUS_PALLET',source=None),op('record.remove','audio:MUS_STUDIO_BIND')));self.assertFalse(audio.wav_path(self.root,'MUS_STUDIO_BIND').exists())
 def test_failure_after_binding_restores_source_and_binding(self):
  before={p:p.read_bytes() for p in [audio.path(self.root),bindings.path(self.root),studio.table_root('texts')[0]]};drafts=self.plan(op('audio.import','MUS_STUDIO_BIND',**args()),op('audio.bind','MUS_PALLET',source='MUS_STUDIO_BIND'),op('text.create','Audio_Binding_Fail',value='test$'));save=studio.save_record
  def fail(table,*a,**kw):
   if table=='texts':raise OSError('later save failed')
   return save(table,*a,**kw)
  with patch.object(studio,'save_record',side_effect=fail),self.assertRaises(OSError):content.save_batch(drafts)
  self.assertEqual({p:p.read_bytes() for p in before},before);self.assertFalse(audio.wav_path(self.root,'MUS_STUDIO_BIND').exists())
if __name__=='__main__':unittest.main()
