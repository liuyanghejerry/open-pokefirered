import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
import firered_studio as studio,studio_content_tools as content,studio_assets
import studio_custom_tile_animation_fixture as fixture
from test_studio_record_removal import RecordRemovalTests
from check_studio_assistant_script_catalog import hashes
class CustomTileTests(unittest.TestCase):
 setUp=RecordRemovalTests.setUp
 tearDown=RecordRemovalTests.tearDown
 op=RecordRemovalTests.op
 def plan(self,*ops,context=None):return content.preview(dict(operations=list(ops)),context)
 def test_initial_refinement_mount_snapshot_and_static_tile_isolation(self):
  before=hashes(self.root);initial=content.preview(fixture.initial_plan());initial['drafts'][0]['value']['tiles'][1]['pixels'][7]=13
  proposal=self.plan(*fixture.refinement(),*fixture.map_operations(),context=dict(drafts=initial['drafts']));self.assertEqual(before,hashes(self.root))
  map_draft=next(d for d in proposal['drafts'] if d['table']=='maps' and d['id']==fixture.MAP);mount=map_draft['value']['custom_tilesets'][0];self.assertEqual(mount['tiles'][1]['pixels'][7],13);self.assertEqual(len(mount['tiles'][0]['frames']),3)
  compiled=studio_assets.compile_mounts(studio.map_info('PalletTown'),[],[mount]);self.assertEqual(len(compiled['graphics']['animations']),1);a=compiled['graphics']['animations'][0];self.assertEqual((a['period'],a['phase']),(4,1));self.assertEqual(len(a['frames']),3)
  pack=compiled['packs'][0];rows={id:compiled['metatiles'][v-compiled['start']]['entries'] for id,v in pack['metatiles'].items()};self.assertNotEqual(rows['moving'][0]&1023,rows['static_twin'][0]&1023);self.assertEqual(rows['moving'][0]&1023,a['tile']);self.assertTrue(rows['moving'][1]&1024);self.assertTrue(rows['moving'][2]&2048)
  content.save_batch(proposal['drafts']);saved=studio.read_map(fixture.MAP);self.assertEqual(saved['custom_tilesets'][0],mount)
  edited=self.plan(self.op('assets.paint-tile-frame',fixture.BUNDLE,tile='moving',frame=1,color=3,points=[[0,0]]));content.save_batch(edited['drafts']);self.assertEqual(studio.read_map(fixture.MAP)['custom_tilesets'][0],mount)
  refreshed=self.plan(self.op('map.mount',fixture.MAP,asset=fixture.BUNDLE));content.save_batch(refreshed['drafts']);self.assertNotEqual(studio.read_map(fixture.MAP)['custom_tilesets'][0]['tiles'][0]['frames'][1][0],mount['tiles'][0]['frames'][1][0])
 def test_retiming_disable_invalid_no_write_and_distinct_clocks(self):
  p=self.plan(*fixture.initial_plan()['operations'],*fixture.refinement());context=dict(drafts=p['drafts']);before=hashes(self.root)
  for args in [dict(tile='moving',period=0),dict(tile='moving',period=4,phase=4),dict(tile='moving',period=True),dict(tile='moving',frames=2),dict(tile='moving',period=3600,frames=64),dict(tile='missing')]:
   with self.assertRaises(ValueError):self.plan(self.op('assets.tile-animation',fixture.BUNDLE,**args),context=context)
  for args in [dict(tile='moving',frame=3,color=2,points=[[0,0]]),dict(tile='moving',frame=0,color=2,points=[[8,0]]),dict(tile='moving',frame=0,color=16,points=[[0,0]])]:
   with self.assertRaises(ValueError):self.plan(self.op('assets.paint-tile-frame',fixture.BUNDLE,**args),context=context)
  retimed=self.plan(self.op('assets.tile-animation',fixture.BUNDLE,tile='moving',period=7,phase=6),context=context);self.assertEqual(retimed['drafts'][0]['value']['tiles'][0]['frames'],p['drafts'][0]['value']['tiles'][0]['frames'])
  disabled=self.plan(self.op('assets.tile-animation',fixture.BUNDLE,tile='moving',enabled=False,frame=1),context=context);tile=disabled['drafts'][0]['value']['tiles'][0];self.assertNotIn('frames',tile);self.assertEqual(tile['pixels'],[2]*64)
  info=studio.map_info('PalletTown');a=studio_assets.compile_mounts(info,[],[p['drafts'][0]['value']])['graphics']['animations'][0];b=studio_assets.compile_mounts(info,[],[retimed['drafts'][0]['value']])['graphics']['animations'][0];self.assertNotEqual(a['key'],b['key']);self.assertEqual(before,hashes(self.root))
 def test_visual_contract_uses_selected_tile_frame_and_rejects_static_extra_frames(self):
  import studio_assistant_visuals as visuals
  value=self.plan(*fixture.initial_plan()['operations'],*fixture.refinement())['drafts'][0]['value'];v=dict(value=value,item_kind='tiles',item_id='moving',frame=1,scale=8)
  self.assertEqual(visuals.pixel_picture(v)[0],(64,64))
  with self.assertRaises(ValueError):visuals.pixel_picture(dict(v,frame=3))
  with self.assertRaises(ValueError):visuals.pixel_picture(dict(v,item_id='static_twin',frame=1))
if __name__=='__main__':unittest.main()
