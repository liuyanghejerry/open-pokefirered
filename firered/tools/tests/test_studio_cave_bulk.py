import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,unittest
import studio_content_tools as content,firered_studio as studio,studio_cave_model as model,studio_cave_mounts as mounts
import studio_custom_tile_animation_fixture as fixture
import test_studio_cave_mounts as cave_fixture
MAP=cave_fixture.MAP
from check_studio_assistant_script_catalog import hashes
class CaveBulkTests(unittest.TestCase):
 setUp=cave_fixture.CaveMountTests.setUp
 tearDown=cave_fixture.CaveMountTests.tearDown
 op=cave_fixture.CaveMountTests.op
 plan=cave_fixture.CaveMountTests.plan
 point=cave_fixture.CaveMountTests.point
 def seed(self):
  p=self.plan(*fixture.initial_plan()['operations'],*fixture.refinement(),self.op('map.mount',MAP,asset=fixture.BUNDLE));return p,dict(drafts=p['drafts'])
 def stamp(self,**args):return self.op('cave.stamp',MAP,prefab=fixture.BUNDLE+':three_lights',**args)
 def value(self,p):return next(d['value']for d in p['drafts']if d['table']=='maps')
 def test_points_rect_and_fill_save_preserve_source(self):
  seed,ctx=self.seed();doc=self.value(seed)['source_document'];x,y=self.point(doc);before=hashes(self.root)
  p=self.plan(self.stamp(mode='points',points=[[x,y],[0,0],[doc['width']-1,y]]),context=ctx);self.assertEqual(len(self.value(p)['source_document']['custom_cells']),3)
  events=json.loads(studio.studio_layouts.entry(self.root,MAP).get('events_json') or '{}');protected=set(mounts.anchors(doc))|{(e['x'],e['y']) for k in ('objects','warps','coord_events','bg_events')for e in events.get(k,[])}
  for mode,args in [('rect',dict(rect=[0,0,doc['width']-1,doc['height']-1])),('fill',dict(start=[x,y])),('fill',dict(start=[x,y],global_=True))]:
   if 'global_'in args:args['global']=args.pop('global_')
   p=self.plan(self.stamp(mode=mode,**args),context=ctx);v=self.value(p)['source_document'];self.assertTrue(v['custom_cells']);self.assertTrue(all(v.get(k)==doc.get(k)for k in ('terrain','upper','props')))
   for c in v['custom_cells']:self.assertNotIn((c['x'],c['y']),protected);self.assertIn(doc['terrain'][c['y']][c['x']],model.FLOORS);self.assertEqual(doc.get('props',['-'*doc['width']]*doc['height'])[c['y']][c['x']],'-')
  self.assertEqual(before,hashes(self.root));content.save_batch(p['drafts']);self.assertEqual(content.read_target('maps',MAP)['value']['source_document'],v)
 def test_invalid_args_and_missing_mount_reject_without_writes(self):
  seed,ctx=self.seed();doc=self.value(seed)['source_document'];x,y=self.point(doc);before=hashes(self.root)
  for args in [dict(mode='points',points=[[True,y]]),dict(mode='rect',rect=[0,0,doc['width'],1]),dict(mode='fill',start=[x,y],**{'global':1}),dict(mode='fill',start=[-1,y]),dict(mode='fill',start=[x,y],rect=[0,0,1,1]),dict(mode='unknown',start=[x,y])]:
   with self.assertRaises(ValueError):self.plan(self.stamp(**args),context=ctx)
  with self.assertRaisesRegex(ValueError,'未知洞穴自制预制件'):self.plan(self.op('cave.stamp',MAP,prefab='missing:foo',mode='points',points=[[x,y]]))
  self.assertEqual(before,hashes(self.root))
if __name__=='__main__':unittest.main()
