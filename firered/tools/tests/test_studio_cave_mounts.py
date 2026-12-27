import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import firered_studio as studio,studio_content_tools as content,studio_cave_mounts as mounts,studio_cave_model as model
import studio_custom_tile_animation_fixture as fixture
import test_studio_record_removal as _record_removal
from check_studio_assistant_script_catalog import hashes
MAP='Custom_Cave_Mounts'
class CaveMountTests(unittest.TestCase):
 op=_record_removal.RecordRemovalTests.op
 def setUp(self):
  self.original=studio.ROOT;self.original_hash=hashes(self.original);_record_removal.RecordRemovalTests.setUp(self);self.model_patch=patch.object(model,'ROOT',self.root);self.model_patch.start();studio.create_map(MAP,'MtMoon_1F',20,18,0,'cave')
 def tearDown(self):
  self.model_patch.stop();_record_removal.RecordRemovalTests.tearDown(self);self.assertEqual(self.original_hash,hashes(self.original))
 def plan(self,*ops,context=None):return content.preview(dict(operations=list(ops)),context)
 def point(self,doc):return next((x,y) for y,row in enumerate(doc['terrain']) for x in range(doc['width']-2) if all(row[x+i] in model.FLOORS and (x+i,y) not in mounts.anchors(doc) and doc.get('props',['-'*doc['width']]*doc['height'])[y][x+i]=='-' for i in range(3)))
 def test_source_preview_save_named_cells_and_preserved_semantic_brushes(self):
  doc=content.read_target('maps',MAP)['value']['source_document'];x,y=self.point(doc);before=hashes(self.root);base=model.preview(doc)['image'];p=self.plan(*fixture.initial_plan()['operations'],*fixture.refinement(),self.op('map.mount',MAP,asset=fixture.BUNDLE),self.op('map.stamp',MAP,prefab=fixture.BUNDLE+':three_lights',x=x,y=y));v=next(d for d in p['drafts'] if d['table']=='maps')['value'];self.assertNotEqual(base,model.preview(v['source_document'])['image']);self.assertEqual(len(v['source_document']['custom_cells']),3);self.assertEqual(before,hashes(self.root));content.save_batch(p['drafts']);saved=content.read_target('maps',MAP)['value'];self.assertEqual(saved['source_document']['custom_cells'],v['source_document']['custom_cells']);self.assertEqual(saved['custom_tilesets'],v['source_document']['custom_tilesets']);self.assertEqual(doc['terrain'],saved['source_document']['terrain']);self.assertIn('source_document',studio.studio_layouts.entry(self.root,MAP))
  p=self.plan(self.op('cave.paint',MAP,material=',',points=[[x,y]]));content.save_batch(p['drafts']);self.assertEqual(content.read_target('maps',MAP)['value']['source_document']['custom_cells'],v['source_document']['custom_cells'])
 def test_bounds_references_anchors_and_cropped_placements_reject_without_writes(self):
  doc=content.read_target('maps',MAP)['value']['source_document'];x,y=self.point(doc);p=self.plan(*fixture.initial_plan()['operations'],self.op('map.mount',MAP,asset=fixture.BUNDLE));context=dict(drafts=p['drafts']);before=hashes(self.root)
  for ax,ay in [(0,0),(-1,y),(doc['width']-1,y)]:
   with self.assertRaises(ValueError):self.plan(self.op('map.stamp',MAP,prefab=fixture.BUNDLE+':three_lights',x=ax,y=ay),context=context)
  with self.assertRaises(ValueError):self.plan(self.op('map.stamp',MAP,prefab='missing:foo',x=x,y=y),context=context)
  self.assertEqual(before,hashes(self.root))
 def test_clear_rollback_retry_and_library_reference_protection(self):
  doc=content.read_target('maps',MAP)['value']['source_document'];x,y=self.point(doc);p=self.plan(*fixture.initial_plan()['operations'],*fixture.refinement(),self.op('map.mount',MAP,asset=fixture.BUNDLE),self.op('map.stamp',MAP,prefab=fixture.BUNDLE+':three_lights',x=x,y=y));before=hashes(self.root);put=studio.studio_layouts.put
  def late(*args):put(*args);raise OSError('late cave layer failure')
  with patch.object(studio.studio_layouts,'put',side_effect=late):
   with self.assertRaisesRegex(OSError,'late cave layer failure'):content.save_batch(p['drafts'])
  self.assertEqual(before,hashes(self.root));content.save_batch(p['drafts'])
  with self.assertRaises(ValueError):self.plan(self.op('record.remove','assets:'+fixture.BUNDLE))
  cleared=self.plan(self.op('cave.paint',MAP,material='clear-custom',rect=[x,y,x+2,y]));content.save_batch(cleared['drafts']);self.assertEqual(content.read_target('maps',MAP)['value']['source_document']['custom_cells'],[])
if __name__=='__main__':unittest.main()
