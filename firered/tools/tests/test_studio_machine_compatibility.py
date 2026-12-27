import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
class MachineTests(unittest.TestCase):
 def setUp(self):
  original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir();(self.root/'crates').symlink_to(original/'crates')
  for src in (original/'assets').iterdir():
   dst=self.root/'assets'/src.name
   if src.name in (*studio.studio_species.FILES,'items.json','item_icons.json','move_anims.json'):shutil.copy2(src,dst)
   elif src.name in ('editor','scripts','text'):shutil.copytree(src,dst)
   else:dst.symlink_to(src)
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def test_native_default_and_custom_list_empty_and_reset(self):
  self.assertEqual(studio.read_record('items','TM27')['value']['machine_compatibility'],dict(mode='template',species=[]))
  value=studio.studio_items.create(studio,'CUSTOM_MANUAL','TM27',dict(machine_compatibility=dict(mode='list',species=['MAGIKARP'])))
  studio.save_record('items','CUSTOM_MANUAL',value,'new')
  for config in [dict(mode='list',species=[]),dict(mode='template',species=[]),dict(mode='list',species=['RATTATA','MAGIKARP'])]:
   r=studio.read_record('items','CUSTOM_MANUAL');r['value']['machine_compatibility']=config;studio.save_record('items','CUSTOM_MANUAL',r['value'],r['revision']);self.assertEqual(studio.read_record('items','CUSTOM_MANUAL')['value']['machine_compatibility'],config)
  r=studio.read_record('items','TM27');r['value']['machine_compatibility']=dict(mode='list',species=['MAGIKARP']);studio.save_record('items','TM27',r['value'],r['revision']);self.assertEqual(studio.read_record('items','TM27')['value']['machine_compatibility']['species'],['MAGIKARP'])
 def test_invalid_configuration_no_writes(self):
  before=(self.root/'assets/items.json').read_bytes()
  for config in [None,{},dict(mode='bad',species=[]),dict(mode='list',species=['NONE']),dict(mode='list',species=['MISSING']),dict(mode='list',species=['RATTATA']*2),dict(mode='list',species=[True]),dict(mode='template',species=['RATTATA']),dict(mode='list',species=[],extra=1)]:
   with self.subTest(config=config),self.assertRaises(ValueError):studio.studio_items.create(studio,'BAD_MACHINE','TM27',dict(machine_compatibility=config))
  with self.assertRaises(ValueError):studio.studio_items.create(studio,'BAD_POTION','POTION',dict(machine_compatibility=dict(mode='list',species=[])))
  self.assertEqual(before,(self.root/'assets/items.json').read_bytes())
 def test_same_batch_new_species_move_and_item_save_and_retirement_guard(self):
  operations=[op('species.create','CUSTOM_FISH',template='MAGIKARP'),op('move.create','CUSTOM_WAVE',template='TACKLE',changes=dict(display='ZEN WAVE')),op('item.create','CUSTOM_MANUAL',template='TM27',changes=dict(teach='CUSTOM_WAVE',machine_compatibility=dict(mode='list',species=['CUSTOM_FISH'])))]
  p=content.preview(dict(operations=operations));content.save_batch(p['drafts']);self.assertEqual(studio.read_record('items','CUSTOM_MANUAL')['value']['machine_compatibility']['species'],['CUSTOM_FISH'])
  with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(dict(operations=[op('record.remove','species:CUSTOM_FISH')]))
 def test_pending_references_promoted_into_saveable_group(self):
  pending=content.preview(dict(operations=[op('species.create','CUSTOM_FISH',template='MAGIKARP'),op('move.create','CUSTOM_WAVE',template='TACKLE')]))
  p=content.preview(dict(operations=[op('item.create','CUSTOM_MANUAL',template='TM27',changes=dict(teach='CUSTOM_WAVE',machine_compatibility=dict(mode='list',species=['CUSTOM_FISH'])))]),dict(drafts=pending['drafts']))
  self.assertEqual({d['table'] for d in p['drafts']},{'items','species','moves'});content.save_batch(p['drafts'])
 def test_linked_batch_failure_restores_every_asset(self):
  files=(*studio.studio_species.FILES,'items.json','item_icons.json','move_anims.json');before={n:(self.root/'assets'/n).read_bytes() for n in files}
  operations=[op('species.create','CUSTOM_FISH',template='MAGIKARP'),op('move.create','CUSTOM_WAVE',template='TACKLE'),op('item.create','CUSTOM_MANUAL',template='TM27',changes=dict(teach='CUSTOM_WAVE',machine_compatibility=dict(mode='list',species=['CUSTOM_FISH'])))]
  p=content.preview(dict(operations=operations));write=studio.write_checked
  def fail(path,*args):
   if path.name=='item_icons.json':raise OSError('icon failure')
   return write(path,*args)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(p['drafts'])
  self.assertEqual(before,{n:(self.root/'assets'/n).read_bytes() for n in files})
 def test_saved_override_cannot_be_silently_omitted(self):
  v=studio.studio_items.create(studio,'CUSTOM_MANUAL','TM27',dict(machine_compatibility=dict(mode='list',species=['MAGIKARP'])));studio.save_record('items','CUSTOM_MANUAL',v,'new');r=studio.read_record('items','CUSTOM_MANUAL');del r['value']['machine_compatibility']
  with self.assertRaises(ValueError):studio.save_record('items','CUSTOM_MANUAL',r['value'],r['revision'])
if __name__=='__main__':unittest.main()
