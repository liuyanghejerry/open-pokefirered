import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,copy,io,tempfile,unittest
from pathlib import Path
from PIL import Image
import studio_assistant_visuals as visuals


def png(size):
 out=io.BytesIO();Image.new('RGB',size,(30,90,150)).save(out,format='PNG');return 'data:image/png;base64,'+base64.b64encode(out.getvalue()).decode()


def map_context():
 value=dict(width=80,height=70,blocks=[12289]*5600)
 return dict(table='maps',id='Custom_Visual',value=value,visuals=[dict(kind='map',id='Custom_Visual',value=copy.deepcopy(value),rect=dict(x=20,y=10,width=40,height=30),image=png((640,480)))])


def pixel_context(kind='sprites'):
 item=dict(id='sample',width=2 if kind=='prefabs' else 16,height=3 if kind=='prefabs' else 32,frames=[[1]*512,[2]*512])
 if kind=='tiles':item.update(width=8,height=8,pixels=[1]*64,frames=[[1]*64,[2]*64],period=8,phase=0)
 value={kind:[item]};scale=4;size=(8,8) if kind=='tiles' else (16,16) if kind=='metatiles' else (32,48) if kind=='prefabs' else (16,32)
 return dict(table='assets',id='visual_art',value=value,visuals=[dict(kind='pixels',id='visual_art',value=copy.deepcopy(value),item_kind=kind,item_id='sample',frame=1 if kind=='sprites' else 0,scale=scale,image=png(tuple(n*scale for n in size)))])


class EditorVisualTests(unittest.TestCase):
 def test_map_crop_coordinates_and_original_pixels(self):
  c=map_context()
  with tempfile.TemporaryDirectory() as tmp:
   text,paths,receipts=visuals.prepare(c,Path(tmp))
   with Image.open(paths[0]) as rendered:self.assertEqual(rendered.size,(640,480))
   self.assertEqual(receipts[0]['rect'],dict(x=20,y=10,width=40,height=30));self.assertNotIn('value',text['visuals'][0]);self.assertIn('Static',receipts[0]['scope'])
 def test_map_crop_rejects_out_of_bounds_and_image_size_mismatch(self):
  for rect in [dict(x=-1,y=0,width=40,height=30),dict(x=70,y=10,width=40,height=30),dict(x=0,y=0,width=65,height=30),dict(x=0,y=0,width=40,height=29)]:
   c=map_context();c['visuals'][0]['rect']=rect
   with self.subTest(rect=rect),self.assertRaises(ValueError):visuals.prepare(c)
 def test_all_pixel_component_types_keep_exact_scale_and_transparency_metadata(self):
  for kind in ('tiles','metatiles','prefabs','sprites'):
   c=pixel_context(kind);text,_,receipts=visuals.prepare(c);r=receipts[0]
   with self.subTest(kind=kind):self.assertEqual(r['width'],r['native_width']*4);self.assertEqual(r['item_kind'],kind);self.assertIn('Checkerboard',r['background']);self.assertNotIn('image',text['visuals'][0])
 def test_pixel_frame_and_selected_item_must_match_active_context(self):
  for key,value in [('frame',0),('kind','tiles'),('selected','another')]:
   c=pixel_context();c.update(kind='sprites',selected='sample',frame=1);c[key]=value
   with self.subTest(key=key),self.assertRaisesRegex(ValueError,'不一致'):visuals.prepare(c)

 def test_pixel_selection_receipt_bounds_and_mismatch(self):
  c=pixel_context();rect=dict(x=2,y=5,w=3,h=4);c.update(kind='sprites',selected='sample',frame=1,selection=rect);c['visuals'][0]['selection']=copy.deepcopy(rect)
  text,_,receipts=visuals.prepare(c);self.assertEqual(receipts[0]['selection'],rect);self.assertNotIn('image',text['visuals'][0])
  for selection in [None,dict(x=3,y=5,w=3,h=4)]:
   bad=copy.deepcopy(c);bad['selection']=selection
   with self.subTest(selection=selection),self.assertRaisesRegex(ValueError,'不一致'):visuals.prepare(bad)
  for selection in [dict(x=-1,y=0,w=1,h=1),dict(x=16,y=0,w=1,h=1),dict(x=0,y=0,w=0,h=1),dict(x=True,y=0,w=1,h=1),dict(x=0,y=0,w=1,h=1,extra=1)]:
   bad=copy.deepcopy(c);bad['selection']=bad['visuals'][0]['selection']=selection
   with self.subTest(selection=selection),self.assertRaises(ValueError):visuals.prepare(bad)
  bad=copy.deepcopy(c);bad['frame']=True
  with self.assertRaises(ValueError):visuals.prepare(bad)
  legacy=pixel_context();legacy['visuals'][0]['selection']=None;visuals.prepare(legacy)

 def test_pixel_stale_source_missing_item_and_invalid_frame_rejected(self):
  for key,value in [('item_id','missing'),('frame',2),('scale',0),('scale',True),('item_kind','unknown')]:
   c=pixel_context();c['visuals'][0][key]=value
   with self.subTest(key=key),self.assertRaises(ValueError):visuals.prepare(c)
  c=pixel_context();c['value']['sprites'][0]['width']=32
  with self.assertRaisesRegex(ValueError,'不一致'):visuals.prepare(c)

if __name__=='__main__':unittest.main()
