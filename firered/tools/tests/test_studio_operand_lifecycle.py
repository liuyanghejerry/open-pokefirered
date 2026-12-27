"""Stable resource identities survive display-name collisions and pending retirement."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import firered_studio as studio
import studio_content_tools as content
import studio_script_operands as operands
import test_studio_new_game as setup
class OperandLifecycleTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_new_trainer_id_matching_native_display_name_does_not_hide_native(self):
  native=next(r for r in studio.table_root('trainers')[3] if r['id']=='YOUNGSTER_BEN');self.assertEqual(native['name'],'BEN')
  new=copy.deepcopy(native);new.update(id='BEN',name='JACK')
  pool=operands.choices(studio,{('trainers','BEN'):new})['trainers'];self.assertIn('TRAINER_YOUNGSTER_BEN',pool);self.assertEqual(pool['TRAINER_BEN'],'JACK')
 def test_metadata_maps_numeric_and_stable_keys_to_same_symbol(self):
  data=studio.script_operand_metadata();index=next(i for i,r in enumerate(studio.table_root('trainers')[3]) if r['id']=='YOUNGSTER_BEN')
  ids=data['identities']['trainers'];self.assertEqual(ids[str(index)],ids['YOUNGSTER_BEN']);self.assertEqual(ids[str(index)],'TRAINER_YOUNGSTER_BEN');self.assertNotIn('BEN',ids)
 def test_numeric_delete_removes_only_its_stable_symbol(self):
  index=next(i for i,r in enumerate(studio.table_root('trainers')[3]) if r['id']=='YOUNGSTER_BEN');pool=operands.choices(studio,{('trainers',str(index)):{'_studio_delete':True}})['trainers'];self.assertNotIn('TRAINER_YOUNGSTER_BEN',pool);self.assertIn('TRAINER_BUG_CATCHER_RICK',pool)
 def test_display_edit_preserves_stable_symbol_and_undo_restores_catalog(self):
  initial=operands.catalog(studio);row=copy.deepcopy(next(r for r in studio.table_root('trainers')[3] if r['id']=='YOUNGSTER_BEN'));row['name']='RENAMED';pool=operands.choices(studio,{('trainers','YOUNGSTER_BEN'):row})['trainers'];self.assertEqual(pool['TRAINER_YOUNGSTER_BEN'],'RENAMED');self.assertNotIn('TRAINER_RENAMED',pool);self.assertEqual(operands.catalog(studio),initial)
 def test_complete_proposal_can_add_ben_and_reference_youngster_ben(self):
  def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  operations=[op('trainer.create','BEN',template='YOUNGSTER_BEN',name='JACK')]
  for id in ['Studio_Identity_Intro','Studio_Identity_Defeat','Studio_Identity_After']:operations.append(op('text.create',id,value='Hello.$'))
  operations.append(op('script.trainer','Studio_Identity_Battle',trainer='YOUNGSTER_BEN',intro='Studio_Identity_Intro',defeat='Studio_Identity_Defeat',after='Studio_Identity_After'))
  result=content.preview(dict(operations=operations));content.save_batch(result['drafts']);self.assertEqual(next(r for r in studio.table_root('trainers')[3] if r['id']=='YOUNGSTER_BEN')['name'],'BEN');self.assertEqual(next(r for r in studio.table_root('trainers')[3] if r['id']=='BEN')['name'],'JACK')
 def test_unused_trainer_with_shared_display_name_can_retire(self):
  op=dict(tool='trainer.create',target='BEN',args_json=json.dumps(dict(template='YOUNGSTER_BEN',name='JACK')));content.save_batch(content.preview(dict(operations=[op]))['drafts'])
  removal=content.preview(dict(operations=[dict(tool='record.remove',target='trainers:BEN',args_json='{}')]));content.save_batch(removal['drafts']);rows=studio.table_root('trainers')[3];self.assertTrue(next(r for r in rows if r['id']=='BEN')['studio_retired']);self.assertFalse(next(r for r in rows if r['id']=='YOUNGSTER_BEN').get('studio_retired',False))
 def test_bare_trainer_id_in_script_still_blocks_retirement(self):
  content.save_batch(content.preview(dict(operations=[dict(tool='trainer.create',target='BEN',args_json=json.dumps(dict(template='YOUNGSTER_BEN',name='JACK')))]))['drafts'])
  path=self.root/'assets/scripts/objects.json';doc=json.loads(path.read_text());doc['scripts']['Studio_Bare_Trainer']={'runnable':True,'stmts':{'Studio_Bare_Trainer':[['trainerbattle_single',['BEN','Intro','Defeat']],['end',[]]]}};path.write_text(json.dumps(doc))
  with self.assertRaisesRegex(ValueError,'objects.json'):content.preview(dict(operations=[dict(tool='record.remove',target='trainers:BEN',args_json='{}')]))
 def test_engine_comments_are_not_lookups_but_bare_code_symbols_remain_guarded(self):
  import re,studio_record_removal as removal
  pattern=re.compile(r'(?<![A-Za-z0-9_])BEN(?![A-Za-z0-9_])')
  for line in ["// BEN's chain",'  /// BEN description','//! BEN note']:self.assertFalse(removal.engine_reference(pattern,line))
  self.assertTrue(removal.engine_reference(pattern,'db.get("BEN");'));self.assertTrue(removal.engine_reference(pattern,'let id = BEN;'))
if __name__=='__main__':unittest.main()
