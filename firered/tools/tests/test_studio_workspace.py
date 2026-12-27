"""Atomic region/event reconciliation keeps NPC drafts and rejects divergent edits."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_regions as regions
import test_studio_new_game as fixtures
from check_studio_assistant_script_catalog import hashes

def op(tool,selector,**args):return dict(tool=tool,target=selector,args_json=json.dumps(args))
class WorkspaceTests(unittest.TestCase):
 setUp=fixtures.NewGameTests.setUp
 tearDown=fixtures.NewGameTests.tearDown
 def scene(self):
  return content.preview(dict(operations=[op('map.create','Custom_Work_A',template='PalletTown',width=12,height=10,fill=0x3001),op('map.create','Custom_Work_B',template='PalletTown',width=12,height=10,fill=0x3001),op('script.program','Studio_Work_Npc',stmts={'Studio_Work_Npc':[['setflag',['FLAG_STUDIO_WORK_DONE']],['end',[]]]}),op('npc.create','Custom_Work_A',local_id='LOCALID_WORK',graphics_id='OBJ_EVENT_GFX_BOY',x=5,y=4,script='Studio_Work_Npc'),op('warp.connect','Custom_Work_A',destination='Custom_Work_B',x=3,y=3,dest_x=4,dest_y=4),op('region.connect','Custom_Work_A',target='Custom_Work_B',direction='right')]))['drafts']
 def modified(self):
  drafts=self.scene();region=next(d for d in drafts if d['table']=='regions');a=next(d for d in drafts if (d['table'],d['id'])==('events','Custom_Work_A'));b=next(d for d in drafts if (d['table'],d['id'])==('events','Custom_Work_B'))
  a['value']['objects'][0]['x']=6;region['warp_bases']={d['id']:copy.deepcopy(d['value']['warps']) for d in (a,b)};region['value']['warps']={d['id']:copy.deepcopy(d['value']['warps']) for d in (a,b)};region['value']['warps']['Custom_Work_A'][0]['x']=7
  return drafts
 def test_new_maps_npc_pending_warps_and_region_edits_save_together(self):
  drafts=self.modified();result=content.save_batch(drafts);self.assertTrue(result['saved']);a=studio.read_record('events','Custom_Work_A')['value'];self.assertEqual(a['objects'][0]['x'],6);self.assertEqual(a['warps'][0]['x'],7);self.assertEqual(a['warps'][0]['dest_map_name'],'Custom_Work_B');self.assertEqual(a['connections'],[dict(direction='right',offset=0,map_name='Custom_Work_B')]);self.assertEqual(studio.read_record('events','Custom_Work_B')['value']['warps'][0]['dest_warp_id'],0)
 def test_later_conflicting_warp_edit_rejected_before_any_write(self):
  drafts=self.modified();a=next(d for d in drafts if (d['table'],d['id'])==('events','Custom_Work_A'));a['value']['warps'][0]['y']=8;before=hashes(self.root)
  with self.assertRaisesRegex(ValueError,'出入口草稿冲突'):content.save_batch(drafts)
  self.assertEqual(before,hashes(self.root));self.assertNotIn('Custom_Work_A',studio.map_registry())
 def test_connections_preserve_event_edits_and_guard_competing_changes(self):
  content.save_batch(self.scene());region=content.read_target('regions','overview');a=content.read_target('events','Custom_Work_A');a['value']['objects'][0]['x']=6;a['value']['connections'][0]['offset']=1
  content.save_batch([region,a]);self.assertEqual(studio.read_record('events','Custom_Work_A')['value']['objects'][0]['x'],6);self.assertEqual(studio.read_record('events','Custom_Work_A')['value']['connections'][0]['offset'],1)
  region=content.read_target('regions','overview');a=content.read_target('events','Custom_Work_A');region['value']['links']=copy.deepcopy(region['value']['links']);next(l for l in region['value']['links'] if l['source']=='Custom_Work_A')['offset']=2;a['value']['connections'][0]['offset']=3;before=hashes(self.root)
  with self.assertRaisesRegex(ValueError,'边界通路草稿冲突'):content.save_batch([region,a])
  self.assertEqual(before,hashes(self.root))
  region['connection_bases']={'Custom_Work_A':copy.deepcopy(a['value']['connections'])};content.save_batch([region,a]);self.assertEqual(studio.read_record('events','Custom_Work_A')['value']['connections'][0]['offset'],2)
 def test_late_region_failure_rolls_back_all_associated_writes(self):
  drafts=self.modified();before=hashes(self.root)
  with patch.object(regions,'save',side_effect=OSError('region write failed')),self.assertRaisesRegex(OSError,'region write'):content.save_batch(drafts)
  self.assertEqual(before,hashes(self.root));self.assertNotIn('Custom_Work_A',studio.map_registry());self.assertNotIn('Studio_Work_Npc',studio.table_root('scripts')[3])
 def test_ai_preview_preserves_manual_region_event_baselines(self):
  drafts=self.modified();region=next(d for d in drafts if d['table']=='regions')
  proposal=content.preview(dict(operations=[op('region.connect','Custom_Work_A',target='Custom_Work_B',direction='right',offset=1,replace=True)]),dict(drafts=drafts))
  revised=next(d for d in proposal['drafts'] if d['table']=='regions');self.assertEqual(revised['warp_bases'],region['warp_bases'])
  combined={(d['table'],d['id']):d for d in drafts};combined.update({(d['table'],d['id']):d for d in proposal['drafts']});content.save_batch(list(combined.values()));a=studio.read_record('events','Custom_Work_A')['value'];self.assertEqual(a['objects'][0]['x'],6);self.assertEqual(a['warps'][0]['x'],7);self.assertEqual(a['connections'][0]['offset'],1)
 def test_original_inputs_are_not_mutated_and_stale_event_revision_rejects(self):
  drafts=self.modified();original=copy.deepcopy(drafts);content.save_batch(drafts);self.assertEqual(drafts,original)
  region=content.read_target('regions','overview');a=content.read_target('events','Custom_Work_A');a['revision']='stale';before=hashes(self.root)
  with self.assertRaises(FileExistsError):content.save_batch([region,a])
  self.assertEqual(before,hashes(self.root))
if __name__=='__main__':unittest.main()
