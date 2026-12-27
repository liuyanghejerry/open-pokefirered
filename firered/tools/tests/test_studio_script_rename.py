import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import test_studio_record_removal as removal_tests

class ScriptRenameTests(unittest.TestCase):
    setUp=removal_tests.RecordRemovalTests.setUp
    tearDown=removal_tests.RecordRemovalTests.tearDown
    op=removal_tests.RecordRemovalTests.op
    plan=removal_tests.RecordRemovalTests.plan
    def test_script_branches_callers_npc_and_map_hooks(self):
        old='Studio_Delete_Script';new='Studio_Renamed_Script'
        content.save_batch(self.plan(
            self.op('script.program',old,replace=True,stmts={old:[['goto',[old+'_Branch']]],old+'_Branch':[['end',[]]]}),
            self.op('script.program','map-scripts:Studio_Rename_Caller',stmts={'Studio_Rename_Caller':[['call',[old+'_Branch']],['end',[]]]}),
            self.op('script.program','trigger-scripts:Studio_Rename_Trigger',stmts={'Studio_Rename_Trigger':[['call',[old]],['end',[]]]}),
            self.op('map.create','Custom_RenameRoom',template='PalletTown',width=10,height=10,fill=0x3001),
            self.op('npc.create','Custom_RenameRoom',local_id='LOCALID_RENAME',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=3,script=old),
            self.op('map.bind-script','Custom_RenameRoom',tag='on_load',script=old),
            self.op('map.set-conditions','Custom_RenameRoom',tag='on_frame',rows=[dict(var='VAR_TEMP_0',value='1',script=old)])
        )['drafts'])
        record=content.read_target('scripts',old);record['value']['stmts'][old+'_Branch'].insert(0,['setvar',['VAR_TEMP_1','3']])
        before=studio.table_root('scripts')[1]
        proposal=content.preview({'operations':[self.op('script.rename','scripts:'+old,name=new)]},{'drafts':[record]})
        self.assertEqual(studio.table_root('scripts')[1],before)
        content.save_batch(proposal['drafts'])
        rows=studio.table_root('scripts')[3];self.assertNotIn(old,rows)
        authored=studio.table_root('scripts')[2]['studio_authored_scripts']
        self.assertIn(new,authored);self.assertNotIn(old,authored)
        self.assertEqual(rows[new]['stmts'][new+'_Branch'][0],['setvar',['VAR_TEMP_1','3']])
        self.assertEqual(studio.table_root('map-scripts')[3]['Studio_Rename_Caller']['stmts']['Studio_Rename_Caller'][0][1],[new+'_Branch'])
        self.assertEqual(studio.table_root('trigger-scripts')[3]['Studio_Rename_Trigger']['stmts']['Studio_Rename_Trigger'][0][1],[new])
        self.assertEqual(studio.read_record('events','Custom_RenameRoom')['value']['objects'][0]['script'],new)
        bindings=studio.read_record('map-bindings','Custom_RenameRoom')['value']
        self.assertEqual(bindings['on_load'],new);self.assertEqual(bindings['on_frame'][0]['script'],new)
    def test_map_and_trigger_entries_rebind_signs_and_hooks(self):
        content.save_batch(self.plan(
            self.op('map.create','Custom_RenameOther',template='PalletTown',width=10,height=10,fill=0x3001),
            self.op('script.program','map-scripts:Studio_MapOld',stmts={'Studio_MapOld':[['end',[]]]}),
            self.op('script.program','trigger-scripts:Studio_TriggerOld',stmts={'Studio_TriggerOld':[['end',[]]]}),
            self.op('map.bind-script','Custom_RenameOther',tag='on_load',script='Studio_MapOld'),
            self.op('event.create','Custom_RenameOther',kind='sign',x=4,y=4,script='Studio_TriggerOld')
        )['drafts'])
        content.save_batch(self.plan(
            self.op('script.rename','map-scripts:Studio_MapOld',name='Studio_MapNew'),
            self.op('script.rename','trigger-scripts:Studio_TriggerOld',name='Studio_TriggerNew')
        )['drafts'])
        self.assertEqual(studio.read_record('map-bindings','Custom_RenameOther')['value']['on_load'],'Studio_MapNew')
        self.assertEqual(studio.read_record('events','Custom_RenameOther')['value']['bg_events'][0]['script'],'Studio_TriggerNew')
        self.assertNotIn('Studio_MapOld',studio.table_root('map-scripts')[3])
        self.assertNotIn('Studio_TriggerOld',studio.table_root('trigger-scripts')[3])
    def test_trainer_rename_preserves_sight_and_identity(self):
        old='Studio_TrainerRename';new='Studio_TrainerRenamed'
        content.save_batch(self.plan(
            self.op('script.trainer',old,trainer='YOUNGSTER_BEN',intro='Studio_Delete_Text',defeat='Studio_Delete_Text',after='Studio_Delete_Text'),
            self.op('map.create','Custom_RenameTrainer',template='PalletTown',width=10,height=10,fill=0x3001),
            self.op('npc.create','Custom_RenameTrainer',local_id='LOCALID_RENAME',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=3,script=old),
            self.op('npc.bind-script','Custom_RenameTrainer',local_id='LOCALID_RENAME',script=old,sight=5)
        )['drafts'])
        before=studio.read_record('events','Custom_RenameTrainer')['value']['objects'][0]
        content.save_batch(self.plan(self.op('script.rename',old,name=new))['drafts'])
        after=studio.read_record('events','Custom_RenameTrainer')['value']['objects'][0]
        self.assertEqual(after,{**before,'script':new})
    def test_conflicts_engine_refs_and_rollback(self):
        old='Studio_Delete_Script';new='Studio_Renamed_Script'
        with self.assertRaises(ValueError):self.plan(self.op('script.rename',old,name=old))
        proposal=self.plan(self.op('script.rename',old,name=new))
        before=studio.table_root('scripts')[1]
        with patch.object(studio.studio_record_removal,'save',side_effect=OSError('late failure')):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual(studio.table_root('scripts')[1],before)
        # Unknown operands must never be silently renamed.
        path,raw,doc,rows=studio.table_root('trigger-scripts')
        doc.setdefault('engine',{}).setdefault('scripts',{})['Engine_Rename_Ref']={'stmts':{'Engine_Rename_Ref':[['call',[old]]]}}
        import json
        path.write_text(json.dumps(doc))
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.plan(self.op('script.rename',old,name=new))

if __name__=='__main__':unittest.main()
