import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from pathlib import Path
from unittest.mock import patch
from test_studio_audio_import import AudioImportTests,args,op
import firered_studio as studio,studio_content_tools as content,studio_audio_import as audio,studio_audio_removal as removal,studio_audio

class AudioRemovalTests(unittest.TestCase):
 setUp=AudioImportTests.setUp
 tearDown=AudioImportTests.tearDown
 def seed(self,name='MUS_STUDIO_REMOVE'):
  content.save_batch(content.preview(dict(operations=[op('audio.import',name,**args('bgm' if name.startswith('MUS_') else 'sfx'))]))['drafts']);return name
 def plan(self,*operations):return content.preview(dict(operations=list(operations)))['drafts']
 def test_unused_delete_reserves_name_and_numeric_identity(self):
  name=self.seed();before=audio.read(self.root,name);drafts=self.plan(op('record.remove','audio:'+name));self.assertTrue(audio.wav_path(self.root,name).exists());content.save_batch(drafts)
  self.assertFalse(audio.wav_path(self.root,name).exists());self.assertIsNone(audio.read(self.root,name)['value']);self.assertFalse(any(r['id']==name for r in studio_audio.catalog(self.root)))
  with self.assertRaises(ValueError):self.plan(op('audio.import',name,**args()))
  other=self.seed('MUS_STUDIO_NEXT');self.assertGreater(audio.read(self.root,other)['value']['id'],before['value']['id'])
 def test_map_reference_must_be_migrated_and_stale_plan_rejected(self):
  name=self.seed();content.save_batch(self.plan(op('map.settings','PalletTown',changes={'music':name})))
  with self.assertRaisesRegex(ValueError,'map-settings|map.settings'):self.plan(op('record.remove','audio:'+name))
  drafts=self.plan(op('record.remove','audio:'+name),op('map.settings','PalletTown',changes={'music':'MUS_NONE'}));content.save_batch(drafts);self.assertEqual(studio.read_record('map-settings','PalletTown')['value']['music'],'MUS_NONE')
  with self.assertRaises(FileExistsError):content.save_batch(drafts)
 def test_reference_added_after_preview_blocks_save(self):
  name=self.seed();drafts=self.plan(op('record.remove','audio:'+name));content.save_batch(self.plan(op('map.settings','PalletTown',changes={'music':name})))
  with self.assertRaisesRegex(ValueError,'音频仍被引用'):content.save_batch(drafts)
  self.assertTrue(audio.wav_path(self.root,name).exists());self.assertEqual(studio.read_record('map-settings','PalletTown')['value']['music'],name)
 def test_species_cry_migrates_in_same_batch(self):
  p=studio.table_root('species')[0];raw=p.read_bytes();p.unlink();p.write_bytes(raw)
  name=self.seed('SE_STUDIO_REMOVE');content.save_batch(self.plan(op('record.patch','species:PIKACHU',path=['cry'],value=name)))
  with self.assertRaisesRegex(ValueError,'cry'):self.plan(op('record.remove','audio:'+name))
  content.save_batch(self.plan(op('record.remove','audio:'+name),op('record.patch','species:PIKACHU',path=['cry'],value='PIKACHU')))
  self.assertEqual(studio.read_record('species','PIKACHU')['value']['cry'],'PIKACHU')
 def test_script_numeric_and_symbolic_references_and_migration(self):
  name=self.seed('SE_STUDIO_REMOVE');p=self.root/'assets/scripts/objects.json'
  # Use the actual table path; isolated script documents are owned by the fixture.
  p,_,doc,rows=studio.table_root('scripts');label='Audio_Remove_Test';rows[label]={'stmts':{label:[['playse',['0x8000']],['end',[]]]},'runnable':True};p.write_text(json.dumps(doc))
  with self.assertRaisesRegex(ValueError,'数字编号'):self.plan(op('record.remove','audio:'+name))
  content.save_batch(self.plan(op('record.remove','audio:'+name),op('record.remove','scripts:'+label)))
 def test_native_and_missing_protected_and_source_change_conflicts(self):
  for name in ['MUS_PALLET','MUS_STUDIO_MISSING']:
   with self.assertRaises(ValueError):self.plan(op('record.remove','audio:'+name))
  name=self.seed();drafts=self.plan(op('record.remove','audio:'+name));content.save_batch(self.plan(op('audio.edit',name,loop_start_frame=90)))
  with self.assertRaises(FileExistsError):content.save_batch(drafts)
  self.assertTrue(audio.wav_path(self.root,name).exists())
 def test_direct_failure_and_later_delete_restore_samples_catalog_and_migration(self):
  first=self.seed();second=self.seed('MUS_STUDIO_SECOND');content.save_batch(self.plan(op('map.settings','PalletTown',changes={'music':first})))
  drafts=self.plan(op('map.settings','PalletTown',changes={'music':'MUS_NONE'}),op('record.remove','audio:'+first),op('record.remove','audio:'+second));paths=[audio.path(self.root),audio.wav_path(self.root,first),audio.wav_path(self.root,second),studio.table_root('map-settings')[0]];before={p:p.read_bytes() for p in paths};save=removal.save
  def fail(st,key,*a,**kw):
   if key==second:raise OSError('late deletion failure')
   return save(st,key,*a,**kw)
  with patch.object(removal,'save',side_effect=fail),self.assertRaises(OSError):content.save_batch(drafts)
  self.assertEqual({p:p.read_bytes() for p in paths},before)
  replace=Path.replace
  def fail_replace(p,target):
   if p==audio.path(self.root).with_suffix('.tmp'):raise OSError('catalog failure')
   return replace(p,target)
  with patch.object(Path,'replace',fail_replace),self.assertRaises(OSError):removal.save(studio,second,{'_studio_delete':True},audio.read(self.root,second)['revision'])
  self.assertEqual({p:p.read_bytes() for p in paths},before)
 def test_numeric_song_arguments_exclude_fade_speed(self):
  self.assertTrue(removal.hits([['savebgm',['0x8000']]],'MUS_STUDIO_X',32768,'test'))
  self.assertFalse(removal.hits([['fadeoutbgm',['32768']],['fadeinbgm',['32768']]],'MUS_STUDIO_X',32768,'test'))
 def test_retired_reference_cannot_be_reintroduced(self):
  name=self.seed('SE_STUDIO_REMOVE');content.save_batch(self.plan(op('record.remove','audio:'+name)))
  for node in [{'cry':name},{'stmts':{'test':[['playse',['32768']]]}}]:
   with self.assertRaises(ValueError):removal.reject_retired(studio,node)
if __name__=='__main__':unittest.main()
