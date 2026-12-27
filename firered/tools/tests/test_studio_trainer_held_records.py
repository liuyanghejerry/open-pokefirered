import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
class TrainerHeldTests(unittest.TestCase):
 def setUp(self):
  self.original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir();(self.root/'crates').symlink_to(self.original/'crates')
  self.owned=('trainers.json','items.json','item_icons.json');self.source={n:(self.original/'assets'/n).read_bytes() for n in self.owned}
  for source in (self.original/'assets').iterdir():
   if source.name in self.owned:shutil.copy2(source,self.root/'assets'/source.name)
   elif source.name=='editor':shutil.copytree(source,self.root/'assets'/source.name)
   else:(self.root/'assets'/source.name).symlink_to(source)
  self.p=patch.object(studio,'ROOT',self.root);self.p.start()
 def tearDown(self):
  self.p.stop();self.temp.cleanup()
  for n,b in self.source.items():self.assertEqual((self.original/'assets'/n).read_bytes(),b)
 def bind(self,name):return op('record.patch','trainers:MAGMA_GRUNT_M',path=['party',0,'held_item'],value=name)
 def create(self):return op('item.create','AI_TEST_HELD',template='FOCUS_BAND',changes={'display':'TEST BAND'})
 def test_default_read_bind_clear_and_invalid_types(self):
  data=studio.read_record('trainers','MAGMA_GRUNT_M');self.assertEqual(data['value']['party'][0]['held_item'],'NONE')
  content.save_batch(content.preview({'operations':[self.bind('FOCUS_BAND')]})['drafts']);self.assertEqual(studio.read_record('trainers','MAGMA_GRUNT_M')['value']['party'][0]['held_item'],'FOCUS_BAND')
  for bad in ('UNKNOWN_HELD',None,True,1):
   with self.subTest(bad=bad),self.assertRaises(ValueError):content.preview({'operations':[self.bind(bad)]})
  content.save_batch(content.preview({'operations':[self.bind('NONE')]})['drafts']);self.assertEqual(studio.read_record('trainers','MAGMA_GRUNT_M')['value']['party'][0]['held_item'],'NONE')
 def test_same_group_item_saves_before_trainer_even_with_reversed_drafts(self):
  p=content.preview({'operations':[self.create(),self.bind('AI_TEST_HELD')]});content.save_batch(list(reversed(p['drafts'])))
  self.assertEqual(studio.read_record('trainers','MAGMA_GRUNT_M')['value']['party'][0]['held_item'],'AI_TEST_HELD')
 def test_new_trainer_can_reference_same_group_new_item(self):
  party=[dict(species='RATTATA',level=20,iv=128,moves=['TACKLE'],held_item='AI_TEST_HELD')]
  p=content.preview({'operations':[self.create(),op('trainer.create','AI_HELD_TRAINER',template='MAGMA_GRUNT_M',party=party)]});content.save_batch(list(reversed(p['drafts'])))
  self.assertEqual(studio.read_record('trainers','AI_HELD_TRAINER')['value']['party'],party)
 def test_pending_context_item_promoted_and_retirement_requires_migration(self):
  pending=content.preview({'operations':[self.create()]});p=content.preview({'operations':[self.bind('AI_TEST_HELD')]},{'drafts':pending['drafts']});self.assertEqual({d['table'] for d in p['drafts']},{'items','trainers'});content.save_batch(p['drafts'])
  with self.assertRaises(ValueError):content.preview({'operations':[op('record.remove','items:AI_TEST_HELD')]})
  p=content.preview({'operations':[self.bind('NONE'),op('record.remove','items:AI_TEST_HELD')]});content.save_batch(p['drafts']);self.assertTrue(studio.read_record('items','AI_TEST_HELD').get('retired'))
 def test_failed_group_save_restores_item_icon_and_trainer_bytes(self):
  p=content.preview({'operations':[self.create(),self.bind('AI_TEST_HELD')]});before={n:(self.root/'assets'/n).read_bytes() for n in self.owned};write=studio.write_checked
  def fail(path,*args,**kwargs):
   if Path(path).name=='trainers.json':raise OSError('held save failure')
   return write(path,*args,**kwargs)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(p['drafts'])
  self.assertEqual(before,{n:(self.root/'assets'/n).read_bytes() for n in self.owned})
if __name__=='__main__':unittest.main()
