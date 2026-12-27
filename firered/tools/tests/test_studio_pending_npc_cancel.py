import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import firered_studio as studio,studio_content_tools as content
import studio_live_npc_fixture as fixture
import test_studio_record_removal as base
from check_studio_assistant_script_catalog import hashes
class PendingCancelTests(unittest.TestCase):
 setUp=base.RecordRemovalTests.setUp
 tearDown=base.RecordRemovalTests.tearDown
 op=base.RecordRemovalTests.op
 def context(self):
  content.save_batch(content.preview(fixture.seed())['drafts']);pending=content.preview(fixture.pending());created=content.preview(dict(operations=fixture.create_ops()),dict(drafts=pending['drafts']));ctx=dict(drafts=created['drafts']);events=next(d for d in ctx['drafts']if d['table']=='events');events['value']['objects'][1]['x']=10;return ctx
 def cancel(self,ctx):return content.preview(dict(operations=[fixture.op('npc.remove',fixture.MAP,local_id='LOCALID_LIVE_0')]),ctx)
 def test_cancel_keeps_sibling_id_manual_edits_and_unreferenced_art(self):
  ctx=self.context();original=copy.deepcopy(ctx);before=hashes(self.root);p=self.cancel(ctx);events=next(d['value']for d in p['drafts']if d['table']=='events');self.assertEqual(events['objects'],[next(d['value']for d in ctx['drafts']if d['table']=='events')['objects'][1]]);self.assertEqual(events.get('retired_objects',[]),[]);self.assertEqual(before,hashes(self.root));self.assertEqual(ctx,original);content.save_batch(p['drafts']);self.assertEqual(studio.read_record('events',fixture.MAP)['value'],events);self.assertEqual(content.read_target('assets',fixture.BUNDLE)['value'],fixture.bundle());self.assertEqual(events['objects'][0]['object_id'],2)
  # Subsequent additions advance from surviving IDs; saved objects still retire.
  op=fixture.op('npc.create',fixture.MAP,local_id='LOCALID_AFTER_CANCEL',graphics_id='OBJ_EVENT_GFX_BOY',x=14,y=6,script='Studio_Live_Npc_Script');new=content.preview(dict(operations=[op]));content.save_batch(new['drafts']);self.assertEqual(studio.read_record('events',fixture.MAP)['value']['objects'][1]['object_id'],3)
  retired=content.preview(dict(operations=[fixture.op('npc.remove',fixture.MAP,local_id='LOCALID_LIVE_1')]));content.save_batch(retired['drafts']);self.assertEqual(studio.read_record('events',fixture.MAP)['value']['retired_objects'],[dict(local_id='LOCALID_LIVE_1',object_id=2)])
 def check_reference(self,handle):
  ctx=self.context();events=next(d for d in ctx['drafts']if d['table']=='events');events['value']['objects'][1]['script']='Studio_Cancel_Ref'
  row=dict(gap=None,runnable=True,studio_flow=True,stmts={'Studio_Cancel_Ref':[['removeobject',[handle]],['end',[]]]});ctx['drafts'].append(dict(table='scripts',id='Studio_Cancel_Ref',value=row,revision='new'));before=hashes(self.root)
  with self.assertRaisesRegex(ValueError,'仍被引用'):self.cancel(ctx)
  self.assertEqual(before,hashes(self.root));clean=fixture.op('script.program','Studio_Cancel_Ref',replace=True,stmts={'Studio_Cancel_Ref':[['end',[]]]});p=content.preview(dict(operations=[clean,fixture.op('npc.remove',fixture.MAP,local_id='LOCALID_LIVE_0')]),ctx);content.save_batch(p['drafts']);self.assertEqual(studio.read_record('events',fixture.MAP)['value']['objects'][0]['object_id'],2)
 def test_pending_named_reference(self):self.check_reference('LOCALID_LIVE_0')
 def test_pending_numeric_reference(self):self.check_reference('1')
 def test_pending_variable_reference(self):self.check_reference('VAR_TEMP_4')
 def test_cancellation_with_new_map_group_and_gap_validation(self):
  pending=fixture.pending();ops=[fixture.op('map.create','Custom_Cancel_New',template='PalletTown',width=20,height=18,fill=0x3001),fixture.op('assets.replace',fixture.BUNDLE,value=fixture.bundle()),*pending['operations']]
  for i,x in enumerate((4,9)):ops.append(fixture.op('npc.create','Custom_Cancel_New',local_id='LOCALID_NEW_'+str(i),graphics_id='OBJ_EVENT_GFX_BOY',x=x,y=6,script='Studio_Live_Npc_Script'))
  staged=content.preview(dict(operations=ops));p=content.preview(dict(operations=[fixture.op('npc.remove','Custom_Cancel_New',local_id='LOCALID_NEW_0')]),dict(drafts=staged['drafts']));content.save_batch(p['drafts']);self.assertEqual(studio.read_record('events','Custom_Cancel_New')['value']['objects'][0]['object_id'],2)
 def test_later_reference_and_reuse_are_guarded(self):
  ctx=self.context();cancel=fixture.op('npc.remove',fixture.MAP,local_id='LOCALID_LIVE_0');ref=fixture.op('script.program','Studio_Late_Cancel_Ref',stmts={'Studio_Late_Cancel_Ref':[['removeobject',['LOCALID_LIVE_0']],['end',[]]]})
  with self.assertRaisesRegex(ValueError,'方案后续仍被引用'):content.preview(dict(operations=[cancel,ref]),ctx)
  # Cancelling the highest pending number cannot retarget a later new actor in this plan.
  cancel_high=fixture.op('npc.remove',fixture.MAP,local_id='LOCALID_LIVE_1');create=fixture.op('npc.create',fixture.MAP,local_id='LOCALID_REPLACEMENT',graphics_id='OBJ_EVENT_GFX_BOY',x=14,y=6,script='Studio_Live_Npc_Script');p=content.preview(dict(operations=[cancel_high,create]),ctx);events=next(d['value']for d in p['drafts']if d['table']=='events');self.assertEqual([n['object_id']for n in events['objects']],[1,3]);self.assertFalse(events.get('retired_objects'));content.save_batch(p['drafts'])
if __name__=='__main__':unittest.main()
