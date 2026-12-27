import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,unittest
import test_studio_record_removal as fixture
import firered_studio as studio
import studio_content_tools as content

class MovementRemovalTests(unittest.TestCase):
 op=fixture.RecordRemovalTests.op
 plan=fixture.RecordRemovalTests.plan
 tearDown=fixture.RecordRemovalTests.tearDown
 def setUp(self):
  fixture.RecordRemovalTests.setUp(self)
  path=self.root/'assets/movements.json';raw=path.read_bytes();path.unlink();path.write_bytes(raw)

 def test_remove_common_and_map_sequences(self):
  path=self.root/'assets/movements.json';path.write_text(json.dumps(dict(common={'Studio_Unused':['step_end'],'Kept':['walk_down','step_end']},maps={'PalletTown':{'Studio_Local':['step_end']}})))
  for key in ('common/Studio_Unused','PalletTown/Studio_Local'):
   p=content.preview(dict(operations=[dict(tool='record.remove',target='movements:'+key,args_json='{}')]))
   self.assertIn(key,studio.table_root('movements')[3]);content.save_batch(p['drafts']);self.assertNotIn(key,studio.table_root('movements')[3])
  self.assertEqual(studio.table_root('movements')[3],{'common/Kept':['walk_down','step_end']})
 def test_script_reference_blocks_until_removed_in_same_batch(self):
  path=self.root/'assets/movements.json';path.write_text(json.dumps(dict(common={'Studio_Used':['step_end']},maps={})))
  script_path=self.root/'assets/scripts/objects.json';doc=json.loads(script_path.read_text());doc['scripts']['Studio_User']={'runnable':True,'stmts':{'Studio_User':[['applymovement',['LOCALID_PLAYER','Studio_Used']],['end',[]]]}};script_path.write_text(json.dumps(doc))
  op=lambda table,key:dict(tool='record.remove',target=table+':'+key,args_json='{}')
  with self.assertRaisesRegex(ValueError,'Studio_Used'):content.preview(dict(operations=[op('movements','common/Studio_Used')]))
  proposal=content.preview(dict(operations=[op('scripts','Studio_User'),op('movements','common/Studio_Used')]))
  content.save_batch(proposal['drafts']);self.assertNotIn('common/Studio_Used',studio.table_root('movements')[3])

if __name__=='__main__':unittest.main()
