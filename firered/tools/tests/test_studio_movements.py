import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class MovementTests(unittest.TestCase):
 def setUp(self):
  self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name);(self.root/'crates').symlink_to(studio.ROOT/'crates');(self.root/'assets').mkdir()
  for p in (studio.ROOT/'assets').iterdir():
   dst=self.root/'assets'/p.name
   if p.name in ('editor','text','scripts'):shutil.copytree(p,dst)
   elif p.name=='movements.json':shutil.copy2(p,dst)
   else:dst.symlink_to(p)
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
 def tearDown(self):self.patch.stop();self.tmp.cleanup()
 def op(self,target,steps):return dict(tool='movement.replace',target=target,args_json=json.dumps(dict(steps=steps)))
 def test_creation_edit_scope_and_invalid_actions(self):
  key='common/Studio_Test';steps=['walk_right','delay_8','face_player','step_end'];path=self.root/'assets/movements.json';before=path.read_bytes()
  proposal=content.preview(dict(operations=[self.op(key,steps)]));self.assertEqual(path.read_bytes(),before);content.save_batch(proposal['drafts'])
  self.assertEqual(studio.read_record('movements',key)['value'],steps)
  with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
  for bad in ([],['unknown','step_end'],['walk_down'],['step_end','walk_down','step_end'],['delay_256','step_end']):
   saved=path.read_bytes()
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op(key,bad)]))
   self.assertEqual(path.read_bytes(),saved)
  content.save_batch(content.preview(dict(operations=[self.op('PalletTown/Studio_Test',['face_up','step_end'])]))['drafts'])
  self.assertEqual(studio.read_record('movements',key)['value'],steps)
 def test_same_batch_new_map_and_rollback(self):
  create=dict(tool='map.create',target='Custom_Move',args_json=json.dumps(dict(template='PalletTown',width=8,height=8,fill=0x3001)))
  proposal=content.preview(dict(operations=[create,self.op('Custom_Move/Studio_Test',['walk_down','step_end'])]));before=(self.root/'assets/movements.json').read_bytes()
  with patch.object(studio.studio_movements,'save',side_effect=OSError('write failed')):
   with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertNotIn('Custom_Move',studio.map_registry());self.assertEqual((self.root/'assets/movements.json').read_bytes(),before)
  content.save_batch(proposal['drafts']);self.assertIn('Custom_Move/Studio_Test',{r['id'] for r in studio.records('movements')})
 def test_npc_context_resolves_map_scoped_sequence(self):
  import studio_movement_runtime_fixture as fixture
  def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  content.save_batch(content.preview(fixture.plan(op))['drafts'])
  linked=studio.studio_links.context(studio,'Custom_MovementRoom','objects',0)['records']
  moves=[r for r in linked if r['table']=='movements']
  self.assertEqual([r['id'] for r in moves],['Custom_MovementRoom/Studio_Movement_Welcome'])
  self.assertEqual(moves[0]['value'][:2],['walk_right','walk_right'])
 def test_script_movement_references_and_same_batch_creation(self):
  def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  name='Studio_MoveRef';value=dict(gap=None,runnable=True,studio_flow=True,stmts={name:[['applymovement',['LOCALID_PLAYER','Studio_Missing_Move']],['waitmovement',['LOCALID_PLAYER']],['end',[]]]})
  script=op('script.program',name,stmts=value['stmts'])
  before=studio.table_root('scripts')[1]
  with self.assertRaisesRegex(ValueError,'动作标签不存在'):content.preview(dict(operations=[script]))
  with self.assertRaisesRegex(ValueError,'动作标签不存在'):studio.save_record('scripts',name,value,'new')
  self.assertEqual(studio.table_root('scripts')[1],before)
  movement=self.op('common/Studio_Missing_Move',['face_up','step_end'])
  proposal=content.preview(dict(operations=[script,movement]))
  # A script-only save cannot pretend the sequence from its proposal was saved.
  with self.assertRaisesRegex(ValueError,'动作标签不存在'):content.save_batch([d for d in proposal['drafts'] if d['table']=='scripts'])
  content.save_batch(proposal['drafts'])
  old=studio.read_record('scripts',name)
  value['stmts'][name][0][1][1]='Studio_Another_Missing'
  with self.assertRaisesRegex(ValueError,'动作标签不存在'):studio.save_record('scripts',name,value,old['revision'])
 def test_facing_lock_sequence_roundtrips(self):
  steps=['face_right','lock_facing_direction','walk_left','unlock_facing_direction','step_end']
  content.save_batch(content.preview(dict(operations=[self.op('common/Studio_Push',steps)]))['drafts'])
  record=studio.read_record('movements','common/Studio_Push')
  self.assertEqual(record['value'],steps)
  self.assertIn('lock_facing_direction',record['choices']['actions'])
  self.assertIn('unlock_facing_direction',record['choices']['actions'])
 def test_bound_npc_rejects_other_map_sequence_and_accepts_global(self):
  import studio_movement_runtime_fixture as fixture
  def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  plan=fixture.plan(op)
  plan['operations']=[p for p in plan['operations'] if not(p['tool']=='movement.replace' and p['target'].startswith('common/'))]
  # The label exists, but only on an unrelated map.
  for p in plan['operations']:
   if p['tool']=='movement.replace':p['target']='PalletTown/Studio_Movement_Welcome'
  before=studio.table_root('scripts')[1]
  with self.assertRaisesRegex(ValueError,'Custom_MovementRoom.*不可用动作'):content.preview(plan)
  self.assertEqual(studio.table_root('scripts')[1],before)
  plan['operations'].append(self.op('common/Studio_Movement_Welcome',['face_up','step_end']))
  proposal=content.preview(plan);content.save_batch(proposal['drafts'])
  # Editing an already bound script must not introduce a map-local-only label.
  content.save_batch(content.preview(dict(operations=[self.op('PalletTown/Studio_OtherOnly',['face_up','step_end'])]))['drafts'])
  record=studio.read_record('scripts','Studio_Movement_Script');value=record['value'];value['stmts']['Studio_Movement_Script'][1][1][1]='Studio_OtherOnly'
  with self.assertRaisesRegex(ValueError,'Custom_MovementRoom.*不可用动作'):studio.save_record('scripts','Studio_Movement_Script',value,record['revision'])
 def test_bound_script_call_chain_checks_scoped_sequence(self):
  import studio_movement_runtime_fixture as fixture
  def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  plan=fixture.plan(op);plan['operations']=[p for p in plan['operations'] if p['tool']!='movement.replace']
  movement=self.op('PalletTown/Studio_Movement_Welcome',['face_up','step_end']);plan['operations'].insert(1,movement)
  for p in plan['operations']:
   if p['tool']=='script.program':p['target']='Studio_Called_Move';p['args_json']=json.dumps({'stmts':{'Studio_Called_Move':[['applymovement',['LOCALID_WALKER','Studio_Movement_Welcome']],['return',[]]]}})
  plan['operations'].insert(-1,op('script.program','Studio_Movement_Script',stmts={'Studio_Movement_Script':[['call',['Studio_Called_Move']],['end',[]]]}))
  with self.assertRaisesRegex(ValueError,'Studio_Called_Move.*不可用动作'):content.preview(plan)
 def test_rebinding_existing_script_checks_destination_map(self):
  import studio_movement_runtime_fixture as fixture
  def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  plan=fixture.plan(op)
  plan['operations']=[p for p in plan['operations'] if not(p['tool']=='movement.replace' and p['target'].startswith('common/'))]
  plan['operations'].append(op('map.create','Custom_SecondMovementRoom',template='PalletTown',width=20,height=20,fill=0x3001))
  content.save_batch(content.preview(plan)['drafts'])
  record=studio.read_record('events','Custom_SecondMovementRoom');value=copy.deepcopy(record['value'])
  source=studio.read_record('events','Custom_MovementRoom')['value']['objects'][0]
  value['objects']=[copy.deepcopy(source)]
  with self.assertRaisesRegex(ValueError,'Custom_SecondMovementRoom.*不可用动作'):
   studio.save_record('events','Custom_SecondMovementRoom',value,record['revision'])
  self.assertEqual(studio.read_record('events','Custom_SecondMovementRoom')['value'],record['value'])
if __name__=='__main__':unittest.main()
