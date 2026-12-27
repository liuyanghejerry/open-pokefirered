import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
from unittest.mock import patch
import test_studio_ferry_ports as fixture
from test_studio_audio_import import op
import firered_studio as studio,studio_content_tools as content,studio_ferry_routes as routes
NORTH='Studio_AI_FerryNorth';SOUTH='Studio_AI_FerrySouth';Q='Studio_Ferry_Question';C='Studio_Ferry_Cancel'
def operations():
 return [op('map.create',NORTH,template='PalletTown',width=12,height=10,fill=12289),op('map.create',SOUTH,template='PalletTown',width=12,height=10,fill=12289),op('ferry.port','11',changes=dict(name='NORTH DOCK',map=NORTH,x=4,y=6)),op('ferry.port','12',changes=dict(name='SOUTH DOCK',map=SOUTH,x=7,y=6)),op('ferry.route','11:12',eastbound=False,number=42),op('ferry.route','12:11',eastbound=True,number=42),op('text.create',Q,value='Where would you like to sail?$'),op('text.create',C,value='Come back any time!$'),op('script.ferry','Studio_Ferry_North',origin=11,question=Q,cancel=C),op('script.ferry','Studio_Ferry_South',origin=12,question=Q,cancel=C),op('npc.create',NORTH,local_id='LOCALID_STUDIO_CAPTAIN',graphics_id='OBJ_EVENT_GFX_SAILOR',x=4,y=5,script='Studio_Ferry_North'),op('npc.create',SOUTH,local_id='LOCALID_STUDIO_CAPTAIN',graphics_id='OBJ_EVENT_GFX_SAILOR',x=7,y=5,script='Studio_Ferry_South')]
class FerryNetworkTests(unittest.TestCase):
 setUp=fixture.FerryPortTests.setUp
 tearDown=fixture.FerryPortTests.tearDown
 def preview(self,*ops,context=None):return content.preview(dict(operations=list(ops)),context)['drafts']
 def seed(self):p=self.preview(*operations());content.save_batch(p);return p
 def test_new_ports_routes_scripts_and_captains_save_atomically(self):
  p=self.seed();self.assertEqual(len(studio.records('ferry-ports')),13);self.assertEqual(routes.read(studio,'11:12')['value'],dict(eastbound=False,number=42))
  for name in [NORTH,SOUTH]:self.assertEqual(studio.read_record('events',name)['value']['objects'][0]['local_id'],'LOCALID_STUDIO_CAPTAIN')
  with self.assertRaises(FileExistsError):content.save_batch(p)
 def test_pending_graph_and_text_dependencies_promoted_for_script(self):
  pending=self.preview(*operations()[:8]);p=self.preview(operations()[8],context=dict(drafts=pending));keys={(d['table'],d['id']) for d in p}
  self.assertTrue({('maps',NORTH),('maps',SOUTH),('ferry-ports','11'),('ferry-ports','12'),('ferry-routes','11:12'),('texts',Q),('texts',C)}<=keys)
  content.save_batch(p);self.assertIsNotNone(studio.read_record('scripts','Studio_Ferry_North')['value'])
 def test_invalid_graph_types_and_missing_endpoints(self):
  self.seed()
  for target,args in [('11:11',dict(eastbound=True,number=1)),('11:13',dict(eastbound=True,number=1)),('011:12',dict(eastbound=True,number=1)),('11:127',dict(eastbound=True,number=1)),('11:12',dict(eastbound=1,number=1)),('11:12',dict(eastbound=True,number=True)),('11:12',dict(eastbound=True,number=100))]:
   with self.subTest(target=target,args=args),self.assertRaises(ValueError):self.preview(op('ferry.route',target,**args))
 def test_script_origin_and_text_validation(self):
  self.seed()
  with self.assertRaises(ValueError):self.preview(op('script.ferry','Studio_BadOrigin',origin=13,question=Q,cancel=C))
  with self.assertRaises(ValueError):self.preview(op('script.ferry','Studio_BadText',origin=11,question='No_Text',cancel=C))
  value=studio.read_record('scripts','Studio_Ferry_North');v=copy.deepcopy(value['value']);v['stmts']['Studio_Ferry_North'][3][1][1]='13'
  with self.assertRaises(ValueError):studio.save_record('scripts','Studio_Ferry_North',v,value['revision'])
 def test_late_route_failure_rolls_back_entire_scene(self):
  p=self.preview(*operations());files=[studio.table_root(t)[0] for t in ['ferry-ports','ferry-routes','scripts','texts']]+[studio.studio_layouts.path(self.root)];before={p:p.read_bytes() for p in files};real=routes.save
  def fail(studio,key,*a,**kw):
   if key=='12:11':raise OSError('late route failure')
   return real(studio,key,*a,**kw)
  with patch.object(routes,'save',side_effect=fail),self.assertRaises(OSError):content.save_batch(p)
  self.assertEqual({p:p.read_bytes() for p in files},before);self.assertNotIn(NORTH,studio.map_registry())
if __name__=='__main__':unittest.main()
