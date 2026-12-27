import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,tempfile,unittest
from pathlib import Path
from PIL import Image
import studio_assistant_visuals as visuals
from test_studio_editor_visuals import png

def context(world=False):
 value=dict(regions=[dict(id='test',name='Pending region',positions={'Alpha':dict(x=-5,y=7)},locations=[dict(id='CITY',x=3,y=4)])],links=[])
 picture=dict(kind='world' if world else 'region',id='overview',value=copy.deepcopy(value),region_id='test',selected='CITY' if world else 'Alpha',viewport=dict(x=100,y=-20,z=4,width=800,height=600),image=png((800,600)))
 if not world:picture['maps']=[dict(id='Alpha',x=-5,y=7,width=10,height=12)]
 return dict(table='world-maps' if world else 'regions',id='overview',value=value,visuals=[picture])

class RegionVisualTests(unittest.TestCase):
 def test_both_overviews_keep_viewport_and_strip_duplicate_source(self):
  for world in (False,True):
   c=context(world)
   with tempfile.TemporaryDirectory() as tmp:
    text,paths,receipts=visuals.prepare(c,Path(tmp));r=receipts[0]
    self.assertEqual(r['region_id'],'test');self.assertEqual(r['selected'],'CITY' if world else 'Alpha');self.assertNotIn('image',text['visuals'][0]);self.assertNotIn('value',r)
    with Image.open(paths[0]) as im:self.assertEqual(im.size,(800,600))
 def test_viewport_and_region_mismatch_rejected_before_job(self):
  changes=[('region_id','missing'),('selected','missing'),('viewport',dict(x=0,y=0,z=float('nan'),width=800,height=600)),('viewport',dict(x=0,y=0,z=0,width=800,height=600)),('viewport',dict(x=0,y=0,z=1,width=2049,height=600)),('image',png((400,300)))]
  for key,value in changes:
   c=context();c['visuals'][0][key]=value
   with self.subTest(key=key),self.assertRaises(ValueError):visuals.prepare(c)
  c=context();c['value']['regions'][0]['name']='Changed after capture'
  with self.assertRaisesRegex(ValueError,'不一致'):visuals.prepare(c)
 def test_region_map_metadata_matches_positions_and_visible_bounds(self):
  for maps in [[dict(id='Alpha',x=0,y=7,width=10,height=12)],[dict(id='Missing',x=-5,y=7,width=10,height=12)],[dict(id='Alpha',x=-5,y=7,width=True,height=12)],context()['visuals'][0]['maps']*2]:
   c=context();c['visuals'][0]['maps']=maps
   with self.subTest(maps=maps),self.assertRaises(ValueError):visuals.prepare(c)
  c=context();c['visuals'][0]['viewport']['x']=-1000
  with self.assertRaisesRegex(ValueError,'视口外'):visuals.prepare(c)
 def test_world_selection_and_exact_fields(self):
  c=context(True);c['visuals'][0]['selected']='Alpha'
  with self.assertRaisesRegex(ValueError,'地点不存在'):visuals.prepare(c)
  c=context(True);c['visuals'][0]['maps']=[]
  with self.assertRaisesRegex(ValueError,'字段'):visuals.prepare(c)
  c=context();c['table']='world-maps'
  with self.assertRaisesRegex(ValueError,'不一致'):visuals.prepare(c)

if __name__=='__main__':unittest.main()
