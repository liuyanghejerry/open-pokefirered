import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from unittest.mock import patch
import test_studio_ferry_ports as fixture
from test_studio_audio_import import op
import firered_studio as studio,studio_content_tools as content,studio_ferry_routes as routes

REQUIREMENTS=[dict(kind='flag',flag='FLAG_STUDIO_FERRY_OPEN',value=True),dict(kind='flag',flag='FLAG_STUDIO_FERRY_CLOSED',value=False),dict(kind='var',var='VAR_STUDIO_FERRY_PROGRESS',op='ge',value=3),dict(kind='item',item='ITEM_TRI_PASS',count=1)]
def operations():return [op('ferry.route','11:12',eastbound=False,number=42,requirements=REQUIREMENTS),op('ferry.route','12:11',eastbound=True,number=42,requirements=[])]
def seed_operations():
 from test_studio_ferry_network import operations as network
 name='Studio_ConditionalDirect'
 return network()+[op('script.program',name,stmts={name:[['lock',[]],['setvar',['VAR_0x8004','11']],['setvar',['VAR_0x8006','12']],['special',['DoSeagallopFerryScene']],['waitstate',[]],['release',[]],['end',[]]]})]

class FerryConditionTests(unittest.TestCase):
 def setUp(self):
  fixture.FerryPortTests.setUp(self)
  for name in ['items.json','item_icons.json']:
   p=self.root/'assets'/name;source=p.resolve();p.unlink();shutil.copy2(source,p)
 tearDown=fixture.FerryPortTests.tearDown
 def plan(self,*ops,context=None):return content.preview(dict(operations=list(ops)),context)['drafts']
 def test_schema_and_legacy_default(self):
  base=dict(eastbound=True,number=4)
  for requirements in [None,[],REQUIREMENTS,*[[dict(kind='var',var='VAR_0x8007',op=cmp,value=65535)] for cmp in ('eq','ne','lt','le','gt','ge')]]:
   row=base if requirements is None else dict(base,requirements=requirements);routes.validate(studio,'0:1',row)
  bad=[{},[dict(kind='flag',flag='OPEN',value=True)],[dict(kind='flag',flag='FLAG_OPEN',value=1)],[dict(kind='var',var='VAR_X',op='unknown',value=1)],[dict(kind='var',var='VAR_X',op='ge',value=True)],[dict(kind='var',var='VAR_X',op='ge',value=65536)],[dict(kind='item',item='ITEM_NONE',count=1)],[dict(kind='item',item='ITEM_TRI_PASS',count=True)],[dict(kind='item',item='ITEM_TRI_PASS',count=0)],REQUIREMENTS*5,[dict(kind='item',item='ITEM_TRI_PASS',count=1,consume=True)]]
  for requirements in bad:
   with self.subTest(requirements=requirements),self.assertRaises(ValueError):routes.validate(studio,'0:1',dict(base,requirements=requirements))
 def test_direct_save_persistence_and_stale_revision(self):
  p=self.plan(op('ferry.route','0:1',eastbound=True,number=7,requirements=REQUIREMENTS));content.save_batch(p)
  self.assertEqual(routes.read(studio,'0:1')['value']['requirements'],REQUIREMENTS)
  with self.assertRaises(FileExistsError):content.save_batch(p)
  row=routes.read(studio,'0:1');row['value']['requirements']=[];studio.save_record('ferry-routes','0:1',row['value'],row['revision']);self.assertEqual(routes.read(studio,'0:1')['value']['requirements'],[])
 def test_pending_item_is_promoted_and_cannot_retire_while_referenced(self):
  item=self.plan(op('item.create','STUDIO_FERRY_PASS',template='POTION',changes=dict(display='Harbor Pass')))
  args=dict(eastbound=True,number=7,requirements=[dict(kind='item',item='ITEM_STUDIO_FERRY_PASS',count=2)])
  p=self.plan(op('ferry.route','0:1',**args),context=dict(drafts=item));self.assertEqual({d['table'] for d in p},{'items','ferry-routes'});content.save_batch(p)
  with self.assertRaisesRegex(ValueError,'引用'):self.plan(op('record.remove','items:STUDIO_FERRY_PASS'))
  content.save_batch(self.plan(op('ferry.route','0:1',eastbound=True,number=7,requirements=[]),op('record.remove','items:STUDIO_FERRY_PASS')))
  with self.assertRaises(ValueError):self.plan(op('ferry.route','0:1',**args))
 def test_late_condition_save_rolls_back_item_creation(self):
  p=self.plan(op('item.create','STUDIO_FERRY_PASS',template='POTION',changes=dict(display='Harbor Pass')),op('ferry.route','0:1',eastbound=True,number=7,requirements=[dict(kind='item',item='ITEM_STUDIO_FERRY_PASS',count=1)]));files=[studio.table_root(t)[0] for t in ['items','ferry-routes']]+[self.root/'assets/item_icons.json'];before={p:p.read_bytes() for p in files}
  with patch.object(routes,'save',side_effect=OSError('late ferry condition failure')),self.assertRaises(OSError):content.save_batch(p)
  self.assertEqual({p:p.read_bytes() for p in files},before)
 def test_condition_edit_and_route_delete_are_atomic(self):
  content.save_batch(self.plan(op('ferry.route','0:1',eastbound=True,number=7,requirements=REQUIREMENTS)))
  content.save_batch(self.plan(op('record.remove','ferry-routes:0:1')));self.assertIsNone(routes.read(studio,'0:1')['value'])

if __name__=='__main__':unittest.main()
