import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from unittest.mock import patch
import test_studio_audio_import as fixtures
import firered_studio as studio,studio_content_tools as content,studio_ferry_ports as ferry
NAME='Studio_TestHarbor'
def operations():return [fixtures.op('map.create',NAME,template='PalletTown',width=12,height=10,fill=0x3001),fixtures.op('ferry.port','3',changes=dict(name='TEST HARBOR',map=NAME,x=4,y=6))]
class FerryPortTests(unittest.TestCase):
 def setUp(self):
  fixtures.AudioImportTests.setUp(self);p=self.root/'assets/seagallop';source=p.resolve();p.unlink();shutil.copytree(source,p)
 tearDown=fixtures.AudioImportTests.tearDown
 def plan(self,*ops,context=None):return content.preview(dict(operations=list(ops)),context)['drafts']
 def seed(self):
  p=self.plan(*operations());content.save_batch(p);return p
 def test_default_catalog_and_stable_ports(self):
  self.assertEqual(len(studio.records('ferry-ports')),11)
  self.assertEqual(ferry.read(studio,'0')['value'],dict(name='VERMILION',map='VermilionCity',x=23,y=32))
  self.assertIsNone(ferry.read(studio,'8')['value']['name'])
  for key in ['127','01','-1','MORE']:
   with self.assertRaises(ValueError):ferry.read(studio,key)
 def test_grouped_new_map_port_and_stale_save(self):
  p=self.seed();self.assertEqual(ferry.read(studio,'3')['value'],dict(name='TEST HARBOR',map=NAME,x=4,y=6))
  with self.assertRaises(FileExistsError):content.save_batch(p)
 def test_unsaved_map_context_is_promoted(self):
  pending=self.plan(operations()[0]);p=self.plan(operations()[1],context=dict(drafts=pending));self.assertEqual({(d['table'],d['id']) for d in p},{('maps',NAME),('ferry-ports','3')});content.save_batch(p);self.assertIn(NAME,studio.map_registry())
 def test_bounds_collision_name_and_native_identity_validation(self):
  self.seed()
  for changes in [dict(x=True),dict(y=10),dict(x=-1),dict(name='W'*14),dict(name='Bad$'),dict(map='NoSuchMap')]:
   with self.subTest(changes=changes),self.assertRaises((ValueError,KeyError)):self.plan(fixtures.op('ferry.port','3',changes=changes))
  with self.assertRaises(ValueError):self.plan(fixtures.op('ferry.port','8',changes=dict(name='HIDDEN')))
  with self.assertRaises(ValueError):self.plan(fixtures.op('ferry.port','11',changes=dict(x=2)))
  with self.assertRaises(ValueError):self.plan(fixtures.op('record.remove','ferry-ports:3'))
  m=content.read_target('maps',NAME);m['value']['blocks'][6*12+4]|=0xC00
  with self.assertRaisesRegex(ValueError,'阻挡'):content.save_batch([m])
 def test_resize_requires_final_port_migration(self):
  self.seed()
  resize=fixtures.op('map.resize',NAME,width=12,height=6,fill=0x3001)
  with self.assertRaisesRegex(ValueError,'靠岸'):self.plan(resize)
  content.save_batch(self.plan(fixtures.op('ferry.port','3',changes=dict(y=4)),resize));self.assertEqual(ferry.read(studio,'3')['value']['y'],4)
 def test_retirement_requires_reference_migration(self):
  self.seed()
  with self.assertRaises(ValueError):self.plan(fixtures.op('record.remove','maps:'+NAME))
  content.save_batch(self.plan(fixtures.op('ferry.port','3',changes=dict(map='PalletTown',x=8,y=10)),fixtures.op('record.remove','maps:'+NAME)));self.assertNotIn(NAME,studio.map_registry())
 def test_late_port_save_failure_restores_maps_and_all_ports(self):
  p=self.plan(*operations());files=[studio.studio_layouts.path(self.root),studio.table_root('ferry-ports')[0]];before={p:p.read_bytes() for p in files}
  with patch.object(ferry,'save',side_effect=OSError('late failure')),self.assertRaises(OSError):content.save_batch(p)
  self.assertEqual({p:p.read_bytes() for p in files},before);self.assertNotIn(NAME,studio.map_registry())
if __name__=='__main__':unittest.main()
