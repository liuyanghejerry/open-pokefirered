import copy,json,shutil,unittest
from unittest.mock import patch
import firered_studio as studio,studio_content_tools as content,studio_cave_mounts as mounts,johto_editor_model as model
import studio_custom_tile_animation_fixture as fixture
from test_studio_record_removal import RecordRemovalTests
from check_studio_assistant_script_catalog import hashes
MAP='Johto_Azalea_SlowpokeWell_B1F'
class CaveMountTests(unittest.TestCase):
 op=RecordRemovalTests.op
 def setUp(self):
  self.original=studio.ROOT;self.original_hash=hashes(self.original);RecordRemovalTests.setUp(self);p=self.root/'assets/johto';original=p.resolve();p.unlink();shutil.copytree(original,p);self.model_patch=patch.object(model,'ROOT',self.root);self.model_patch.start()
 def tearDown(self):
  self.model_patch.stop();RecordRemovalTests.tearDown(self);self.assertEqual(self.original_hash,hashes(self.original))
 def plan(self,*ops,context=None):return content.preview(dict(operations=list(ops)),context)
 def point(self,doc):return next((x,y) for y,row in enumerate(doc['terrain']) for x in range(doc['width']-2) if all(row[x+i] in model.FLOORS and (x+i,y) not in mounts.ANCHORS and doc.get('props',['-'*doc['width']]*doc['height'])[y][x+i]=='-' for i in range(3)))
 def test_source_preview_save_named_cells_and_preserved_semantic_brushes(self):
  doc=content.read_target('maps',MAP)['value']['source_document'];x,y=self.point(doc);before=hashes(self.root);base=model.preview(doc)['image'];p=self.plan(*fixture.initial_plan()['operations'],*fixture.refinement(),self.op('map.mount',MAP,asset=fixture.BUNDLE),self.op('map.stamp',MAP,prefab=fixture.BUNDLE+':three_lights',x=x,y=y));v=next(d for d in p['drafts'] if d['table']=='maps')['value'];self.assertNotEqual(base,model.preview(v['source_document'])['image']);self.assertEqual(len(v['source_document']['custom_cells']),3);self.assertEqual(before,hashes(self.root));content.save_batch(p['drafts']);saved=content.read_target('maps',MAP)['value'];self.assertEqual(saved['source_document']['custom_cells'],v['source_document']['custom_cells']);self.assertEqual(saved['custom_tilesets'],v['source_document']['custom_tilesets']);self.assertEqual(doc['terrain'],saved['source_document']['terrain']);self.assertTrue(studio.studio_layouts.entry(self.root,MAP)['source_project'])
  p=self.plan(self.op('cave.paint',MAP,material=',',points=[[x,y]]));content.save_batch(p['drafts']);self.assertEqual(content.read_target('maps',MAP)['value']['source_document']['custom_cells'],v['source_document']['custom_cells'])
 def test_bounds_references_anchors_and_cropped_placements_reject_without_writes(self):
  doc=content.read_target('maps',MAP)['value']['source_document'];x,y=self.point(doc);p=self.plan(*fixture.initial_plan()['operations'],self.op('map.mount',MAP,asset=fixture.BUNDLE));context=dict(drafts=p['drafts']);before=hashes(self.root)
  for ax,ay in [(17,15),(-1,y),(doc['width']-1,y)]:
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
