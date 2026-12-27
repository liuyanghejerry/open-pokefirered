import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import studio_content_tools as tools
import studio_authoring as authoring
import test_studio_authoring_transactions as transactions
from studio_pixel_patch import compose

def bundle():
 return dict(version=1,id='compose-test',name='Composite test',palette=['#000000']*16,tiles=[dict(id='wood',name='Wood',pixels=[1]*64)],metatiles=[dict(id='floor',name='Floor',tiles=[None]*8,collision=0,elevation=3,behavior=0,layer=0)],prefabs=[dict(id='house',name='House',width=2,height=2,cells=['floor']*4)],sprites=[])

def operation(args):return dict(tool='assets.compose',target='compose-test',args_json=json.dumps(args))

class CompositeTests(unittest.TestCase):
 def test_sparse_layers_and_prefab_preserve_sources(self):
  b=bundle();before=copy.deepcopy(b);args=dict(kind='metatiles',item='floor',cells=[[0,{'tile':'wood','flip_x':True}],[7,{'tile':'wood','flip_y':True}]],properties={'collision':1})
  expected=copy.deepcopy(b);expected['metatiles'][0]['tiles'][0]={'tile':'wood','flip_x':True};expected['metatiles'][0]['tiles'][7]={'tile':'wood','flip_y':True};expected['metatiles'][0]['collision']=1
  self.assertEqual(compose(b,args),expected);self.assertEqual(b,before)
  context=dict(table='assets',id=b['id'],value=b,revision='new')
  edits=[operation(args),operation(dict(kind='prefabs',item='house',cells=[[2,None]]))]
  result=tools.preview(dict(operations=edits),context);expected['prefabs'][0]['cells'][2]=None
  self.assertEqual(result['drafts'][0]['value'],expected);self.assertEqual(context['value'],before)
 def test_bad_slots_references_and_properties_leave_input_unchanged(self):
  b=bundle();before=copy.deepcopy(b)
  bad=[{},dict(cells=[[True,None]]),dict(cells=[[8,None]]),dict(cells=[[0,None],[0,None]]),dict(cells=[[0,{'tile':'missing'}]]),dict(cells=[[0,{'tile':'wood','flip_x':1}]]),dict(cells=[[0,{'tile':'wood','extra':1}]]),dict(properties={'collision':4}),dict(properties={'name':'oops'}),dict(kind='prefabs',item='house',properties={'layer':1}),dict(kind='prefabs',item='house',cells=[[0,'missing']]),dict(extra=1,cells=[[0,None]])]
  for change in bad:
   with self.subTest(change=change),self.assertRaises(ValueError):compose(b,dict(kind='metatiles',item='floor')|change)
   self.assertEqual(b,before)

class CompositeProjectTests(unittest.TestCase):
 setUp=transactions.ContentTransactionTests.setUp
 tearDown=transactions.ContentTransactionTests.tearDown
 def test_new_asset_compose_and_save_in_one_transaction(self):
  b=bundle();args=dict(kind='metatiles',item='floor',cells=[[1,{'tile':'wood'}]],properties={'behavior':1})
  plan=dict(operations=[dict(tool='content.batch',target='project',args_json=json.dumps({'operations':[dict(action='create',table='assets',id=b['id'],value=b)]})),operation(args)])
  result=tools.preview(plan);self.assertEqual(len(result['drafts']),1);self.assertEqual(result['drafts'][0]['table'],'project')
  tools.save_batch(result['drafts']);self.assertEqual(tools.read_target('assets',b['id'])['value'],compose(b,args))
 def test_mount_compiles_mirrors_layers_collision_and_empty_prefab_cells(self):
  import firered_studio as studio
  import studio_assets as assets
  b=bundle();b['palette'][1]='#b6814b';b['palette'][2]='#ffe0a0';b['tiles'][0]['pixels'][0]=2
  edited=compose(b,dict(kind='metatiles',item='floor',cells=[[3,{'tile':'wood','flip_x':True}],[4,{'tile':'wood','flip_y':True}]],properties={'collision':1,'behavior':1}))
  edited=compose(edited,dict(kind='prefabs',item='house',cells=[[2,None]]))
  raw=studio.map_info('PalletTown');compiled=assets.compile_mounts(raw,[],[edited]);mt=compiled['start'];entries=compiled['metatiles'][0]['entries']
  self.assertEqual(entries[3]&3072,1024);self.assertEqual(entries[4]&3072,2048)
  self.assertEqual(compiled['metatiles'][0]['attributes']&511,1)
  atlas,_=studio.atlas(raw,mounts=[edited]);tile=atlas.crop((mt%16*16,mt//16*16,mt%16*16+16,mt//16*16+16))
  self.assertEqual(tile.getpixel((15,8)),(255,224,160,255));self.assertEqual(tile.getpixel((0,7)),(255,224,160,255))
  self.assertEqual(tile.getpixel((0,8))[3],0);self.assertEqual(tile.getpixel((8,0))[3],0)
  info={'prefabs':{'items':[]},'door_tiles':[]};tools.enrich_map_info({'custom_tilesets':[edited]},info,raw)
  self.assertEqual(info['prefabs']['items'][0]['pattern']['cells'],[mt|(1<<10)|(3<<12),mt|(1<<10)|(3<<12),None,mt|(1<<10)|(3<<12)])

 def test_conflicting_standalone_draft_rejected(self):
  b=bundle();context=authoring.read();context['value']={'operations':[dict(action='create',table='assets',id=b['id'],value=b)]}
  context['drafts']=[dict(table='assets',id=b['id'],value=b,revision='new')]
  with self.assertRaisesRegex(ValueError,'独立草稿'):tools.preview(dict(operations=[operation(dict(kind='prefabs',item='house',cells=[[0,None]]))]),context)
if __name__=='__main__':unittest.main()
