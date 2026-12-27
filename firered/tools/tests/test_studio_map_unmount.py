import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
import firered_studio as studio,studio_content_tools as content,studio_assets
import studio_custom_tile_animation_fixture as fixture
from test_studio_cave_mounts import CaveMountTests,MAP
from check_studio_assistant_script_catalog import hashes
class UnmountTests(unittest.TestCase):
 setUp=CaveMountTests.setUp
 tearDown=CaveMountTests.tearDown
 op=CaveMountTests.op
 plan=CaveMountTests.plan
 point=CaveMountTests.point
 def test_source_clear_unmount_save_restore_and_delete_library(self):
  doc=content.read_target('maps',MAP)['value']['source_document'];x,y=self.point(doc);proposal=self.plan(*fixture.initial_plan()['operations'],*fixture.refinement(),self.op('map.mount',MAP,asset=fixture.BUNDLE),self.op('map.stamp',MAP,prefab=fixture.BUNDLE+':three_lights',x=x,y=y));content.save_batch(proposal['drafts']);before=hashes(self.root)
  with self.assertRaisesRegex(ValueError,'仍有'):self.plan(self.op('map.unmount',MAP,asset=fixture.BUNDLE))
  self.assertEqual(before,hashes(self.root));p=self.plan(self.op('cave.paint',MAP,material='clear-custom',rect=[x,y,x+2,y]),self.op('map.unmount',MAP,asset=fixture.BUNDLE));v=p['drafts'][0]['value'];self.assertEqual(v['custom_tilesets'],[]);self.assertEqual(v['source_document']['custom_tilesets'],[]);self.assertEqual(v['source_document']['terrain'],doc['terrain']);content.save_batch(p['drafts']);self.assertEqual(content.read_target('maps',MAP)['value']['custom_tilesets'],[]);self.assertIsNotNone(studio_assets.read(self.root,fixture.BUNDLE));content.save_batch(self.plan(self.op('record.remove','assets:'+fixture.BUNDLE))['drafts'])
  with self.assertRaises(ValueError):studio_assets.read(self.root,fixture.BUNDLE)
 def test_ordinary_grid_and_border_guards_remap_remaining_mount(self):
  other=copy.deepcopy(fixture.bundle());other['id']='unused_mount';name='Custom_Unmount_Borders'
  ops=[*fixture.initial_plan()['operations'],self.op('assets.replace',other['id'],value=other),self.op('map.create',name,template='PalletTown',width=20,height=20,fill=0x3001),self.op('map.mount',name,asset=fixture.BUNDLE),self.op('map.mount',name,asset=other['id']),self.op('map.stamp',name,prefab=fixture.BUNDLE+':three_lights',x=7,y=6)];content.save_batch(self.plan(*ops)['drafts']);old=content.read_target('maps',name)['value'];compiled=studio_assets.compile_mounts(studio.map_info(name),[],old['custom_tilesets']);a,b=compiled['packs'];raw=a['metatiles']['moving']|0x3400
  content.save_batch(self.plan(self.op('map.border',name,width=2,height=1,blocks=[raw,0x3001]))['drafts']);before=hashes(self.root)
  with self.assertRaises(ValueError):self.plan(self.op('map.unmount',name,asset=fixture.BUNDLE))
  self.assertEqual(before,hashes(self.root));v=content.read_target('maps',name)['value'];bad=copy.deepcopy(v);bad['border_fill']=b['metatiles']['moving']|0x3000
  with self.assertRaises(ValueError):studio.unmount_asset(name,bad,other['id'])
  bad=copy.deepcopy(v);bad['border_pattern']['blocks']=[b['metatiles']['moving']|0x3000,0x3001]
  with self.assertRaises(ValueError):studio.unmount_asset(name,bad,other['id'])
  p=self.plan(self.op('map.unmount',name,asset=other['id']));new=p['drafts'][0]['value'];compiled_new=studio_assets.compile_mounts(studio.map_info(name),[],new['custom_tilesets']);next_id=compiled_new['packs'][0]['metatiles']['moving'];self.assertNotEqual(next_id,a['metatiles']['moving']);self.assertEqual(new['border_pattern']['blocks'],[next_id|0x3400,0x3001]);self.assertEqual(new['blocks'][6*20+7]&1023,next_id);content.save_batch(p['drafts']);self.assertEqual(studio.read_map(name)['border_pattern']['blocks'],[next_id|0x3400,0x3001]);self.assertIsNotNone(studio_assets.read(self.root,other['id']))
if __name__=='__main__':unittest.main()
