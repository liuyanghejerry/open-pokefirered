import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import tempfile
import unittest
from pathlib import Path
import studio_script_flow as flow

class ScriptFlowTests(unittest.TestCase):
    def test_catalog_forms_match_arities_and_validate(self):
        import firered_studio as studio
        catalog=flow.commands(studio.ROOT)
        for op,entry in catalog.items():
            self.assertEqual(entry['arities'],sorted(entry['arities']))
            self.assertEqual(set(entry['forms']),{str(n) for n in entry['arities']})
            for arity,args in entry['forms'].items():self.assertEqual(len(args),int(arity))
        for args in [['ITEM_POTION'],['ITEM_POTION','3']]:
            value=dict(gap=None,runnable=True,studio_flow=True,stmts={'StudioFormTest':[['giveitem',args],['end',[]]]})
            flow.validate_program(studio.ROOT,value,name='StudioFormTest')
        value['stmts']['StudioFormTest'][0][1].append('unexpected')
        with self.assertRaisesRegex(ValueError,'参数格式'):flow.validate_program(studio.ROOT,value,name='StudioFormTest')

    def test_supported_commands_without_native_samples_are_authorable(self):
        import firered_studio as studio
        supported=set(json.loads((studio.ROOT/'assets/scripts/objects.json').read_text())['supported'])
        catalog=flow.commands(studio.ROOT);self.assertEqual(set(catalog),supported)
        for op,forms in flow.UNSAMPLED_FORMS.items():
            for args in forms:
                value=dict(gap=None,runnable=True,studio_flow=True,stmts={'Studio_Unsampled':[[op,args],['end',[]]],'Studio_Target':[['return',[]]]})
                flow.validate_program(studio.ROOT,value,name='Studio_Unsampled')
                value['stmts']['Studio_Unsampled'][0]=[op,args+['extra']]
                with self.assertRaisesRegex(ValueError,'参数格式'):flow.validate_program(studio.ROOT,value,name='Studio_Unsampled')
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);p=root/'assets/scripts';p.mkdir(parents=True)
            (p/'objects.json').write_text(json.dumps(dict(supported=['end'],scripts={'Root':{'stmts':{'Root':[['end',[]]]}}})))
            self.assertEqual(set(flow.commands(root)),{'end'},'fallbacks never invent unsupported engine commands')

    def test_item_message_text_references_are_validated(self):
        import firered_studio as studio
        for op in ('giveitem_msg','msgreceiveditem'):
            value=dict(gap=None,runnable=True,studio_flow=True,stmts={'StudioItemMessage':[[op,['StudioItemText','ITEM_POTION']],['end',[]]]})
            with self.assertRaisesRegex(ValueError,'文本标签不存在'):
                flow.validate_program(studio.ROOT,value,name='StudioItemMessage')
            flow.validate_program(studio.ROOT,value,name='StudioItemMessage',texts={'StudioItemText'})

    def test_ai_item_message_can_reference_same_batch_text(self):
        import studio_content_tools as content
        import uuid
        name='StudioItem_'+uuid.uuid4().hex
        stmts={name:[['giveitem_msg',[name+'_Text','ITEM_POTION','3']],['end',[]]]}
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        program=op('script.program',name,stmts=stmts)
        with self.assertRaisesRegex(ValueError,'文本标签不存在'):content.preview(dict(operations=[program]))
        result=content.preview(dict(operations=[program,op('text.create',name+'_Text',value='Here is your item.$')]))
        self.assertEqual(len(result['drafts']),2)
        script=next(d for d in result['drafts'] if d['table']=='scripts')
        self.assertEqual(script['value']['stmts'],stmts)

    def test_remove_unused_branch_and_reject_referenced_branch(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);folder=root/'assets/scripts';folder.mkdir(parents=True)
            old=dict(gap=None,runnable=True,studio_flow=True,stmts={'Entry':[['end',[]]],'Unused':[['end',[]]]})
            value=dict(old,stmts={'Entry':[['end',[]]]})
            doc=dict(supported=['end','call'],scripts={'Entry':old})
            path=folder/'objects.json';path.write_text(json.dumps(doc))
            flow.validate_program(root,value,old,name='Entry')
            # A retained internal instruction cannot keep calling the removed label.
            bad=dict(value,stmts={'Entry':[['call',['Unused']],['end',[]]]})
            with self.assertRaisesRegex(ValueError,'当前脚本'):flow.validate_program(root,bad,old,name='Entry')
            # References created by a concurrent AI proposal also block removal.
            with self.assertRaisesRegex(ValueError,'同批草稿'):
                flow.validate_program(root,value,old,name='Entry',programs=[{'script':'Unused'}])
            sources=[
                ('assets/scripts/map_scripts.json',{'maps':{'Town':{'on_load':'Unused'}}}),
                ('assets/maps/Town/events.json',{'objects':[{'script':'Unused'}]}),
                ('assets/editor/map-layouts.json',{'maps':{'Custom':{'events_json':json.dumps({'bg_events':[{'script':'Unused'}]})}}}),
            ]
            for filename,record in sources:
                file=root/filename;file.parent.mkdir(parents=True,exist_ok=True);file.write_text(json.dumps(record))
                with self.assertRaisesRegex(ValueError,'仍被引用'):flow.validate_program(root,value,old,name='Entry')
                file.unlink()
            doc['scripts']['Other']={'stmts':{'Other':[['call',['Unused']],['end',[]]]}}
            path.write_text(json.dumps(doc))
            with self.assertRaisesRegex(ValueError,'objects.json/scripts/Other'):flow.validate_program(root,value,old,name='Entry')
            del doc['scripts']['Other'];path.write_text(json.dumps(doc))
            native=root/'crates/firered-app/src/story.rs';native.parent.mkdir(parents=True);native.write_text('start_script("Unused");')
            with self.assertRaisesRegex(ValueError,'引擎引用'):flow.validate_program(root,value,old,name='Entry')
            native.unlink();flow.validate_program(root,value,old,name='Entry')

    def test_branch_rename_preserves_order_and_updates_only_script_operands(self):
        old=dict(studio_flow=True,stmts={
            'Entry':[['call',['Branch']],['goto_if_eq',['VAR_RESULT','1','Branch']],['trainerbattle_single',['T','Intro','Defeat','Branch']],['end',[]]],
            'Branch':[['msgbox',['Branch','MSGBOX_DEFAULT']],['goto',['Branch']]],
            'Last':[['end',[]]],
        })
        result=flow.rename_label('Entry',old,'Branch','Renamed')
        self.assertEqual(list(result['stmts']),['Entry','Renamed','Last'])
        self.assertEqual([flow.target(row) for row in result['stmts']['Entry']],['Renamed','Renamed','Renamed',None])
        self.assertEqual(result['stmts']['Renamed'][0][1][0],'Branch','text references are not branch references')
        self.assertEqual(result['stmts']['Renamed'][1][1],['Renamed'])
        self.assertIn('Branch',old['stmts'])
        for source,target in [('Entry','Other'),('Missing','Other'),('Branch','Last'),('Branch','bad name')]:
            with self.assertRaises(ValueError):flow.rename_label('Entry',old,source,target)
        self.assertIsNone(flow.target(['trainerbattle_single',['T','I','D','FALSE']]))
        self.assertEqual(flow.target(['trainerbattle_double',['T','I','D','NotEnough','Branch']]),'Branch')

    def test_ai_rename_branch_proposal(self):
        import studio_content_tools as content
        import uuid
        name='StudioRename_'+uuid.uuid4().hex
        old=dict(gap=None,runnable=True,studio_flow=True,stmts={name:[['call',[name+'_Old']],['end',[]]],name+'_Old':[['return',[]]]})
        operation=dict(tool='script.rename-label',target=name,args_json=json.dumps(dict(old=name+'_Old',new=name+'_New')))
        context=dict(table='scripts',id=name,value=old,revision='new')
        proposal=content.preview(dict(operations=[operation]),context)
        value=proposal['drafts'][0]['value']
        self.assertNotIn(name+'_Old',value['stmts']);self.assertIn(name+'_New',value['stmts'])
        self.assertEqual(value['stmts'][name][0][1],[name+'_New'])
        self.assertIn(name+'_Old',old['stmts'])

    def test_targets_and_edited_references(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);p=root/'assets/scripts';p.mkdir(parents=True)
            (p/'objects.json').write_text(json.dumps(dict(scripts={'Other':{'stmts':{'Inner':[]}}},engine={'scripts':{'Builtin':{'stmts':{'Builtin':[]}}}})))
            self.assertEqual(flow.owners(root)['Inner']['id'],'Other')
            self.assertTrue(flow.owners(root)['Builtin']['engine'])
            old={'stmts':{'Start':[['goto',['LegacyMissing']]],'Done':[['end',[]]]}}
            flow.validate_changes(root,old,old)
            for target in ('Inner','Builtin','Done'):
                value={'stmts':{'Start':[['goto',[target]]],'Done':[['end',[]]]}}
                flow.validate_changes(root,old,value)
            value={'stmts':{'Start':[['goto',['NewTarget']]]}}
            with self.assertRaisesRegex(ValueError,'NewTarget'):flow.validate_changes(root,old,value)
            flow.validate_changes(root,old,value,extra={'NewTarget'})
            self.assertIsNone(flow.target(['msgbox',['Text','MSGBOX_DEFAULT']]))
            self.assertEqual(flow.target(['call_if_eq',['VAR_RESULT','1','Done']]),'Done')

    def test_ai_preview_rejects_missing_and_accepts_same_group_script(self):
        import firered_studio as studio
        import studio_content_tools as content
        import uuid
        scripts=studio.table_root('scripts')[3]
        key,label,index=next((key,label,i) for key,row in scripts.items() for label,rows in row['stmts'].items() for i,(op,args) in enumerate(rows) if op=='goto')
        target='StudioFlow_'+uuid.uuid4().hex
        edit=dict(tool='record.patch',target='scripts:'+key,args_json=json.dumps(dict(path=['stmts',label,index,1,0],value=target)))
        with self.assertRaisesRegex(ValueError,'跳转目标不存在'):content.preview(dict(operations=[edit]))
        text=next(iter(studio.table_root('texts')[3]))
        create=dict(tool='script.dialogue',target=target,args_json=json.dumps(dict(text=text)))
        proposal=content.preview(dict(operations=[edit,create]))
        self.assertEqual(len(proposal['drafts']),2)
        self.assertNotIn(target,studio.table_root('scripts')[3])

if __name__=='__main__':unittest.main()
