import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
import studio_content_tools as content,firered_studio as studio,studio_map_composition as comp,studio_regions as regions
import test_studio_cave_mounts as base
import studio_map_occlusion_fixture as fixture
from check_studio_assistant_script_catalog import hashes
class OcclusionTests(unittest.TestCase):
 op=base.CaveMountTests.op
 def setUp(self):
  base.CaveMountTests.setUp(self);crates=self.root/'crates';source=crates.resolve();crates.unlink();shutil.copytree(source,crates)
 tearDown=base.CaveMountTests.tearDown
 def test_saved_and_pending_composition_and_property_guards(self):
  plan,positions=fixture.seed();seed=content.preview(plan);before=hashes(self.root);ctx=dict(drafts=seed['drafts']);p=content.preview(fixture.refinement(),ctx)
  expected=fixture.bundle();expected['metatiles'][0]['layer']=0;self.assertEqual(next(d['value']for d in p['drafts']if d['table']=='assets'),expected)
  for name,coords in [(fixture.MAP,positions['ordinary']),(fixture.CAVE,positions['source'])]:
   d=next(d for d in p['drafts']if d['table']=='maps'and d['id']==name);image=comp.decode(d['image']);old=comp.decode(d['before_image']);x,y=coords[0];self.assertNotEqual(image.getpixel((x*16+2,y*16+2)),old.getpixel((x*16+2,y*16+2)))
   for layer,(x,y)in enumerate(coords):
    self.assertEqual(image.getpixel((x*16+2,y*16+2)),(214,71,215,255) if layer==1 else (227,73,54,255))
  self.assertEqual(before,hashes(self.root));content.save_batch(seed['drafts']);p=content.preview(fixture.refinement());content.save_batch(p['drafts'])
  for name in [fixture.MAP,fixture.CAVE]:
   d=next(d for d in p['drafts']if d['table']=='maps'and d['id']==name);self.assertEqual(comp.decode(regions.thumbnail(name)).tobytes(),comp.decode(d['image']).tobytes())
  asset=content.read_target('assets',fixture.BUNDLE)['value'];unchanged=copy.deepcopy(asset)
  for args in [dict(metatiles=['normal'],changes={'layer':True}),dict(metatiles=['missing'],changes={'layer':1}),dict(metatiles=['normal','normal'],changes={'layer':1}),dict(metatiles=['normal'],changes={'pixels':[]})]:
   with self.assertRaises(ValueError):content.preview(dict(operations=[fixture.op('assets.metatile-properties',fixture.BUNDLE,**args)]))
  self.assertEqual(content.read_target('assets',fixture.BUNDLE)['value'],unchanged)
if __name__=='__main__':unittest.main()
