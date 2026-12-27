import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_dialogue as dialogue
import studio_links

class DialogueTests(unittest.TestCase):
    def test_choice_proposal_saves_all_branches_and_rejects_broken_links(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        operations=[op('text.create','Choice_Question',value='Will you help?$'),op('text.create','Choice_Yes',value='Thanks!$'),op('text.create','Choice_No',value='Later.$'),op('script.choice','Custom_Choice',question='Choice_Question',yes='Choice_Yes',no='Choice_No')]
        proposal=content.preview(dict(operations=operations))
        content.save_batch(proposal['drafts'])
        record=studio.read_record('scripts','Custom_Choice')
        self.assertEqual(dialogue.choice_template('Custom_Choice',record['value']),['Choice_Question','Choice_Yes','Choice_No'])
        bad=copy.deepcopy(record['value']);bad['stmts']['Custom_Choice'][3][1][2]='Missing_Branch'
        with self.assertRaises(ValueError):studio.save_record('scripts','Custom_Choice',bad,record['revision'])
        bad=copy.deepcopy(record['value']);bad['stmts']['Custom_Choice_No'][0][1][0]='Missing_Text'
        with self.assertRaises(ValueError):studio.save_record('scripts','Custom_Choice',bad,record['revision'])
        self.assertEqual(studio.read_record('scripts','Custom_Choice')['value'],record['value'])
        operations[-1]=op('script.choice','Custom_BadChoice',question='Choice_Question',yes='Choice_Yes',no='Missing_Text')
        with self.assertRaises(ValueError):content.preview(dict(operations=operations[-1:]))
        with self.assertRaises(ValueError):dialogue.choice_script('A'*125,'Q','Y','N')

    def test_choice_actions_validate_and_roundtrip(self):
        actions=[dict(kind='setvar',name='VAR_CUSTOM_QUEST',value=65535),dict(kind='setflag',name='FLAG_CUSTOM_QUEST'),dict(kind='clearflag',name='FLAG_CUSTOM_OTHER')]
        value=dialogue.choice_script('Quest','Q','Y','N',actions,[])
        self.assertEqual(dialogue.choice_template('Quest',value),['Q','Y','N'])
        self.assertEqual(dialogue.decode_actions(value['stmts']['Quest_Yes'][1:-2]),actions)
        for bad in ([dict(kind='setvar',name='VAR_CUSTOM',value=True)],[dict(kind='setvar',name='VAR_CUSTOM',value=65536)],[dict(kind='setflag',name='INVALID')],[dict(kind='warp',name='FLAG_CUSTOM')],actions*11):
            with self.subTest(actions=bad),self.assertRaises(ValueError):dialogue.choice_script('Quest','Q','Y','N',bad)
        broken=copy.deepcopy(value);broken['stmts']['Quest_Yes'][1][1][1]='-1'
        self.assertIsNone(dialogue.choice_template('Quest',broken))

    def test_conditional_dialogue_preview_save_and_reference_validation(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        for kind,condition in [('Flag',dict(kind='flag',name='FLAG_CUSTOM_MET')),('Var',dict(kind='variable',name='VAR_CUSTOM_QUEST',value=7))]:
            name='Conditional_'+kind
            plan=content.preview(dict(operations=[op('text.create',name+'_True',value='Welcome back.$'),op('text.create',name+'_False',value='Hello.$'),op('script.condition',name,condition=condition,matched=name+'_True',otherwise=name+'_False')]))
            content.save_batch(plan['drafts'])
            record=studio.read_record('scripts',name)
            self.assertEqual(dialogue.condition_template(name,record['value']),[name+'_True',name+'_False'])
            bad=copy.deepcopy(record['value']);bad['stmts'][name][2][1][-1]='Missing_Branch'
            with self.assertRaises(ValueError):studio.save_record('scripts',name,bad,record['revision'])
        for condition in (dict(kind='flag',name='VAR_WRONG'),dict(kind='variable',name='VAR_TEST',value=-1),dict(kind='variable',name='VAR_TEST',value=True),dict(kind='unknown',name='FLAG_TEST')):
            with self.assertRaises(ValueError):dialogue.condition_script('Test',condition,'Yes','No')

    def test_existing_choice_can_add_remove_actions_without_rebinding(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        create=content.preview(dict(operations=[op('text.create','EditChoice_Text',value='Hello.$'),op('script.choice','EditChoice',question='EditChoice_Text',yes='EditChoice_Text',no='EditChoice_Text')]))
        content.save_batch(create['drafts'])
        action=dict(kind='setvar',name='VAR_CUSTOM_PROGRESS',value=9)
        update=op('script.choice','EditChoice',question='EditChoice_Text',yes='EditChoice_Text',no='EditChoice_Text',yes_actions=[action],replace=True)
        plan=content.preview(dict(operations=[update]));content.save_batch(plan['drafts'])
        record=studio.read_record('scripts','EditChoice')
        self.assertEqual(record['value']['stmts']['EditChoice_Yes'][1],['setvar',['VAR_CUSTOM_PROGRESS','9']])
        with self.assertRaises(FileExistsError):content.save_batch(plan['drafts'])
        changed=copy.deepcopy(record['value']);changed['stmts']['EditChoice_Yes'].pop(1)
        studio.save_record('scripts','EditChoice',changed,record['revision'])
        self.assertEqual(len(studio.read_record('scripts','EditChoice')['value']['stmts']['EditChoice_Yes']),3)
        with self.assertRaises(FileExistsError):content.preview(dict(operations=[op('script.choice','EditChoice',question='EditChoice_Text',yes='EditChoice_Text',no='EditChoice_Text')]))

    def test_condition_can_switch_between_flag_and_variable(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        args=dict(condition=dict(kind='flag',name='FLAG_CUSTOM_MET'),matched='ConditionEdit_Text',otherwise='ConditionEdit_Text')
        create=content.preview(dict(operations=[op('text.create','ConditionEdit_Text',value='Hello.$'),op('script.condition','ConditionEdit',**args)]));content.save_batch(create['drafts'])
        args.update(condition=dict(kind='variable',name='VAR_CUSTOM_QUEST',value=9),replace=True)
        update=content.preview(dict(operations=[op('script.condition','ConditionEdit',**args)]));content.save_batch(update['drafts'])
        record=studio.read_record('scripts','ConditionEdit');self.assertEqual(record['value']['stmts']['ConditionEdit'][2],['goto_if_eq',['VAR_CUSTOM_QUEST','9','ConditionEdit_Match']])
        value=dialogue.condition_script('ConditionEdit',dict(kind='flag',name='FLAG_CUSTOM_OTHER'),'ConditionEdit_Text','ConditionEdit_Text')
        studio.save_record('scripts','ConditionEdit',value,record['revision'])
        self.assertEqual(studio.read_record('scripts','ConditionEdit')['value'],value)
        with self.assertRaises(ValueError):content.preview(dict(operations=[op('script.condition','MissingCondition',**args)]))

    def test_npc_movement_creation_and_update_preserve_ranges(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        plan=self.plan();plan['operations'].append(op('npc.create','PalletTown',local_id='LOCALID_WALKER',graphics_id='OBJ_EVENT_GFX_BOY',x=4,y=11,script='Custom_Script_Dialogue',movement_type='MOVEMENT_TYPE_WALK_LEFT_AND_RIGHT',movement_range_x=2,movement_range_y=0))
        content.save_batch(content.preview(plan)['drafts'])
        update=op('npc.update','PalletTown',local_id='LOCALID_WALKER',changes=dict(movement_type='MOVEMENT_TYPE_WANDER_AROUND',movement_range_y=3))
        content.save_batch(content.preview(dict(operations=[update]))['drafts'])
        npc=studio.read_record('events','PalletTown')['value']['objects'][-1]
        self.assertEqual((npc['movement_range_x'],npc['movement_range_y']),(2,3))
        for bad in (-1,256,True):
            with self.assertRaises(ValueError):content.preview(dict(operations=[op('npc.update','PalletTown',local_id='LOCALID_WALKER',changes=dict(movement_range_x=bad))]))

    def test_npc_visibility_flag_update_and_invalid_rejection(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        update=content.preview(dict(operations=[op('npc.update','PalletTown',local_id=self.npc,changes=dict(flag='FLAG_CUSTOM_HIDDEN'))]))
        content.save_batch(update['drafts'])
        record=studio.read_record('events','PalletTown');self.assertEqual(record['value']['objects'][0]['flag'],'FLAG_CUSTOM_HIDDEN')
        for flag in ('WRONG',1,None,'FLAG_bad'):
            with self.assertRaises(ValueError):content.preview(dict(operations=[op('npc.update','PalletTown',local_id=self.npc,changes=dict(flag=flag))]))
        value=copy.deepcopy(record['value']);value['objects'][0]['flag']='0'
        studio.save_record('events','PalletTown',value,record['revision'])
        self.assertEqual(studio.read_record('events','PalletTown')['value']['objects'][0]['flag'],'0')

    def test_event_removal_preview_save_and_conflict(self):
        path=self.info['events'];original=json.loads(path.read_text())
        first=dict(type='sign',x=1,y=1,script='',text='First')
        second=dict(type='sign',x=2,y=1,script='',text='Second')
        original['bg_events']=[first,second];path.write_text(json.dumps(original))
        before=path.read_bytes()
        op=dict(tool='event.remove',target='PalletTown',args_json=json.dumps(dict(group='bg_events',index=0)))
        proposal=content.preview(dict(operations=[op]))
        self.assertEqual(path.read_bytes(),before)
        self.assertEqual(proposal['drafts'][0]['value']['bg_events'],[second])
        content.save_batch(proposal['drafts'])
        saved=json.loads(path.read_text());self.assertEqual(saved['bg_events'],[second])
        self.assertEqual(saved['objects'],original['objects']);self.assertEqual(saved['warps'],original['warps'])
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])

    def test_authored_npc_identity_is_allocated_and_locked(self):
        proposal=content.preview(self.plan());content.save_batch(proposal['drafts'])
        before=studio.read_record('events','PalletTown')
        op=dict(tool='npc.create',target='PalletTown',args_json=json.dumps(dict(local_id='LOCALID_STABLE',graphics_id='OBJ_EVENT_GFX_BOY',x=4,y=11,script='Custom_Script_Dialogue')))
        proposal=content.preview(dict(operations=[op]));npc=proposal['drafts'][0]['value']['objects'][-1]
        self.assertEqual(npc['object_id'],len(before['value']['objects'])+1)
        content.save_batch(proposal['drafts'])
        saved=studio.read_record('events','PalletTown');changed=copy.deepcopy(saved['value']);changed['objects'][-1]['object_id']=99
        with self.assertRaises(ValueError):studio.save_record('events','PalletTown',changed,saved['revision'])
        self.assertEqual(studio.read_record('events','PalletTown')['value']['objects'][-1],npc)

    def test_npc_removal_retires_ids_and_keeps_survivors(self):
        proposal=content.preview(self.plan());content.save_batch(proposal['drafts'])
        op=lambda tool,**args:dict(tool=tool,target='PalletTown',args_json=json.dumps(args))
        operations=[op('npc.create',local_id='LOCALID_REMOVE_ME',graphics_id='OBJ_EVENT_GFX_BOY',x=4,y=11,script='Custom_Script_Dialogue'),op('npc.create',local_id='LOCALID_KEEP_ME',graphics_id='OBJ_EVENT_GFX_BOY',x=4,y=12,script='Custom_Script_Dialogue')]
        content.save_batch(content.preview(dict(operations=operations))['drafts'])
        before=studio.read_record('events','PalletTown');removed=before['value']['objects'][-2];kept=before['value']['objects'][-1]
        proposal=content.preview(dict(operations=[op('npc.remove',local_id='LOCALID_REMOVE_ME')]))
        self.assertEqual(studio.read_record('events','PalletTown'),before)
        content.save_batch(proposal['drafts']);saved=studio.read_record('events','PalletTown')
        self.assertEqual(saved['value']['objects'][-1],kept)
        self.assertEqual(saved['value']['retired_objects'],[dict(local_id=removed['local_id'],object_id=removed['object_id'])])
        self.assertEqual([n['object_id'] for n in saved['value']['objects'][:-1]],list(range(1,len(before['value']['objects'])-1)))
        # Deleting the highest ID still reserves it for old references/saves.
        content.save_batch(content.preview(dict(operations=[op('npc.remove',local_id='LOCALID_KEEP_ME')]))['drafts'])
        created=content.preview(dict(operations=[op('npc.create',local_id='LOCALID_REPLACEMENT',graphics_id='OBJ_EVENT_GFX_BOY',x=4,y=11,script='Custom_Script_Dialogue')]))
        self.assertEqual(created['drafts'][0]['value']['objects'][-1]['object_id'],kept['object_id']+1)
        content.save_batch(created['drafts'])
        with self.assertRaises(ValueError):content.preview(dict(operations=[operations[0]]))
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])

    def test_npc_removal_reports_named_script_reference(self):
        proposal=content.preview(self.plan());content.save_batch(proposal['drafts'])
        path=self.root/'assets/scripts/map_scripts.json';doc=json.loads(path.read_text())
        doc['scripts']['Removal_Reference']=dict(stmts={'Removal_Reference':[['removeobject',[self.npc]]]},runnable=True)
        path.write_text(json.dumps(doc))
        before=self.info['events'].read_bytes()
        op=dict(tool='npc.remove',target='PalletTown',args_json=json.dumps(dict(local_id=self.npc)))
        with self.assertRaisesRegex(ValueError,'Removal_Reference'):content.preview(dict(operations=[op]))
        self.assertEqual(self.info['events'].read_bytes(),before)
        # A direct save cannot bypass reference protection.
        record=studio.read_record('events','PalletTown');value=copy.deepcopy(record['value']);value['objects'].pop(0)
        with self.assertRaisesRegex(ValueError,'Removal_Reference'):studio.save_record('events','PalletTown',value,record['revision'])

    def test_hidden_items_create_update_remove_and_retire_collection_flag(self):
        op=lambda tool,**args:dict(tool=tool,target='PalletTown',args_json=json.dumps(args))
        before=studio.read_record('events','PalletTown');index=len(before['value'].get('bg_events',[]))
        create=op('hidden-item.create',id='TEST_PICKUP',item='POTION',x=4,y=11,quantity=2,underfoot=False)
        proposal=content.preview(dict(operations=[create]));self.assertEqual(studio.read_record('events','PalletTown'),before)
        content.save_batch(proposal['drafts']);record=studio.read_record('events','PalletTown');event=record['value']['bg_events'][index]
        self.assertEqual(event['item'],'ITEM_POTION');self.assertEqual(event['quantity'],2)
        self.assertTrue(any('隐藏道具' in c['label'] for c in record['resources']['cards']))
        proposal=content.preview(dict(operations=[op('hidden-item.update',index=index,changes=dict(quantity=3,underfoot=True))]))
        content.save_batch(proposal['drafts']);updated=studio.read_record('events','PalletTown')['value']['bg_events'][index]
        self.assertEqual(updated['flag'],event['flag']);self.assertEqual(updated['quantity'],3)
        for changes in (dict(flag='FLAG_OTHER'),dict(quantity=0),dict(quantity=True),dict(item='MISSING')):
            with self.assertRaises(ValueError):content.preview(dict(operations=[op('hidden-item.update',index=index,changes=changes)]))
        content.save_batch(content.preview(dict(operations=[op('event.remove',group='bg_events',index=index)]))['drafts'])
        removed=studio.read_record('events','PalletTown')['value'];self.assertEqual(removed['bg_events'],before['value']['bg_events']);self.assertIn(event['flag'],removed['retired_hidden_flags'])
        with self.assertRaises(ValueError):content.preview(dict(operations=[create]))

    def test_structural_script_creation_edit_and_invalid_program(self):
        name='Custom_Structural'
        op=lambda args:dict(tool='script.program',target=name,args_json=json.dumps(args))
        plan=content.preview(dict(operations=[op(dict(stmts={name:[['delay',['1']],['end',[]]]}))]))
        content.save_batch(plan['drafts']);record=studio.read_record('scripts',name)
        value=copy.deepcopy(record['value']);value['stmts'][name].insert(0,['setvar',['VAR_STUDIO_TEST','7']])
        studio.save_record('scripts',name,value,record['revision'])
        record=studio.read_record('scripts',name)
        self.assertEqual(record['value']['stmts'][name][0][0],'setvar')
        for command in (['made_up',[]],['setvar',['VAR_STUDIO_TEST']],['goto',['MissingTarget']],['msgbox',['MissingText','MSGBOX_DEFAULT']]):
            bad=copy.deepcopy(value);bad['stmts'][name][0]=command
            with self.assertRaises(ValueError):studio.save_record('scripts',name,bad,record['revision'])
            self.assertEqual(studio.read_record('scripts',name)['value'],value)
        bad=copy.deepcopy(value);bad['stmts'][name].pop()
        with self.assertRaises(ValueError):studio.save_record('scripts',name,bad,record['revision'])

    def setUp(self):
        real=studio.ROOT;self.info=dict(studio.map_info('PalletTown'))
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        (self.root/'assets').mkdir();(self.root/'crates').symlink_to(real/'crates')
        for source in (real/'assets').iterdir():
            target=self.root/'assets'/source.name
            if source.name in ('text','scripts','editor','trainers.json','items.json','item_icons.json'):
                shutil.copytree(source,target) if source.is_dir() else shutil.copy2(source,target)
            else:target.symlink_to(source)
        path=self.root/'assets/isolated-events.json';path.write_bytes(self.info['events'].read_bytes());self.info['events']=path
        self.patches=[patch.object(studio,'ROOT',self.root),patch.object(studio,'map_info',return_value=self.info)]
        for p in self.patches:p.start()
        self.npc=json.loads(path.read_text())['objects'][0]['local_id']
    def tearDown(self):
        for p in reversed(self.patches):p.stop()
        self.temp.cleanup()
    def plan(self):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        return dict(operations=[op('text.create','Custom_Text_Dialogue',value='Welcome {PLAYER}!$'),op('script.dialogue','Custom_Script_Dialogue',text='Custom_Text_Dialogue'),op('npc.bind-script','PalletTown',local_id=self.npc,script='Custom_Script_Dialogue')],notes=[])
    def test_new_map_and_trigger_scripts_create_rename_bind_and_save(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        for table in ('map-scripts','trigger-scripts'):
            name='CustomAuth_'+table.replace('-','_')
            target=table+':'+name
            operations=[op('script.program',target,stmts={name:[['call',[name+'_Old']],['end',[]]],name+'_Old':[['return',[]]]}),
                op('script.rename-label',target,old=name+'_Old',new=name+'_New')]
            proposal=content.preview(dict(operations=operations));self.assertEqual(proposal['drafts'][0]['table'],table)
            content.save_batch(proposal['drafts'])
            record=studio.read_record(table,name)
            self.assertIn(name+'_New',record['value']['stmts']);self.assertNotIn(name+'_Old',record['value']['stmts'])
            self.assertIn(name,studio.studio_script_flow.event_scripts(studio.ROOT))
            with self.assertRaises((ValueError,FileExistsError)):
                content.save_batch(content.preview(dict(operations=[op('script.program','scripts:'+name,stmts={name:[['end',[]]]})]))['drafts'])
        plan=content.preview(dict(operations=[op('map.bind-script','PalletTown',tag='on_load',script='CustomAuth_map_scripts'),
            op('event.create','PalletTown',kind='sign',x=0,y=0,script='CustomAuth_trigger_scripts')]))
        content.save_batch(plan['drafts'])
        self.assertEqual(studio.read_record('map-bindings','PalletTown')['value']['on_load'],'CustomAuth_map_scripts')
        self.assertEqual(studio.read_record('events','PalletTown')['value']['bg_events'][-1]['script'],'CustomAuth_trigger_scripts')
        self.assertIn('CustomAuth_trigger_scripts',studio.read_record('events','PalletTown')['choices']['event_script'])

    def test_map_entry_and_trigger_script_editing(self):
        related=studio_links.context(studio,'PalletTown','objects',0)['records']
        entry=next(r for r in related if r['table']=='map-scripts' and r['id']=='PalletTown_OnTransition')
        self.assertIn('setobjectxyperm',str(entry['value']))
        self.assertTrue(any(r['id']=='PalletTown_OnTransition' for r in studio_links.context(studio,'PalletTown','map',0)['records']))
        for table in ('map-scripts','trigger-scripts'):
            key=entry['id'] if table=='map-scripts' else next(iter(studio.table_root(table)[3]))
            record=studio.read_record(table,key)
            branch,commands=next((k,v) for k,v in record['value']['stmts'].items() if any(c[1] for c in v))
            index=next(i for i,c in enumerate(commands) if c[1])
            operand=0
            replacement=commands[index][1][0]
            if table=='map-scripts':
                branch,commands=next((k,v) for k,v in record['value']['stmts'].items() if any(c[0]=='setobjectxyperm' for c in v))
                index=next(i for i,c in enumerate(commands) if c[0]=='setobjectxyperm')
                operand=1;replacement='7'
            path=['stmts',branch,index,1,operand]
            before=studio.table_root(table)[1]
            plan=content.preview(dict(operations=[dict(tool='record.patch',target=table+':'+key,args_json=json.dumps(dict(path=path,value=replacement)))]))
            self.assertEqual(studio.table_root(table)[1],before)
            content.save_batch(plan['drafts'])
            self.assertEqual(studio.read_record(table,key)['value']['stmts'][branch][index][1][operand],replacement)
            bad=copy.deepcopy(record['value']);bad['stmts'][branch][index][0]='end'
            current=studio.read_record(table,key)
            with self.assertRaises(ValueError):studio.save_record(table,key,bad,current['revision'])
    def test_appended_map_interactions_share_authored_script(self):
        self.patches[-1].stop()  # New map identities must use the real registry.
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        plan=content.preview(dict(operations=[
            op('map.create','Custom_Events',template='PalletTown',width=12,height=10,fill=0x3001),
            op('text.create','Custom_Event_Text',value='A new interaction.$'),
            op('script.dialogue','Custom_Event_Script',text='Custom_Event_Text'),
            op('event.create','Custom_Events',kind='sign',x=4,y=3,script='Custom_Event_Script'),
            op('event.create','Custom_Events',kind='trigger',x=5,y=4,script='Custom_Event_Script',var='VAR_STUDIO_TEST',var_value='1')]))
        content.save_batch(plan['drafts'])
        events=studio.read_record('events','Custom_Events')['value']
        self.assertEqual(events['bg_events'][0]['type'],'studio_sign')
        self.assertEqual(events['coord_events'][0]['var_value'],'1')
        update=content.preview(dict(operations=[
            op('text.create','Custom_Rebound_Text',value='Updated interaction.$'),
            op('script.dialogue','Custom_Rebound_Script',text='Custom_Rebound_Text'),
            op('event.update','Custom_Events',group='bg_events',index=0,changes=dict(script='Custom_Rebound_Script')),
            op('event.update','Custom_Events',group='coord_events',index=0,changes=dict(script='Custom_Rebound_Script',var_value='2',x=6))]))
        content.save_batch(update['drafts'])
        rebound=studio.read_record('events','Custom_Events')['value']
        self.assertEqual(rebound['bg_events'][0]['script'],'Custom_Rebound_Script')
        self.assertEqual(rebound['coord_events'][0]['var_value'],'2')
        self.assertEqual(rebound['coord_events'][0]['x'],6)
        for changes in (dict(script='Missing'),dict(var_value='-1'),dict(x=99),dict(type='hidden_item')):
            with self.assertRaises(ValueError):content.preview(dict(operations=[op('event.update','Custom_Events',group='coord_events',index=0,changes=changes)]))
        # Explicitly rebinding a native sign preserves its metadata and opts into execution.
        record=studio.read_record('events','Custom_Events');native=copy.deepcopy(record['value'])
        native['bg_events'][0]['type']='sign';native['bg_events'][0]['player_facing_dir']='BG_EVENT_PLAYER_FACING_ANY'
        layer=studio.studio_layouts.entry(studio.ROOT,'Custom_Events');layer['events_json']=json.dumps(native);studio.studio_layouts.put(studio.ROOT,'Custom_Events',layer)
        migration=content.preview(dict(operations=[op('event.update','Custom_Events',group='bg_events',index=0,changes=dict(script='Custom_Event_Script'))]))
        content.save_batch(migration['drafts'])
        migrated=studio.read_record('events','Custom_Events')['value']['bg_events'][0]
        self.assertEqual(migrated['type'],'studio_sign');self.assertEqual(migrated['player_facing_dir'],'BG_EVENT_PLAYER_FACING_ANY')

        for args in (dict(kind='trigger',x=6,y=4,script='Custom_Event_Script'),dict(kind='sign',x=40,y=3,script='Custom_Event_Script'),dict(kind='sign',x=2,y=3,script='Missing')):
            with self.assertRaises(ValueError):content.preview(dict(operations=[op('event.create','Custom_Events',**args)]))

    def test_gift_template_preserves_success_and_failure_branches(self):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        plan=dict(operations=[op('item.create','CUSTOM_GIFT_POTION',template='POTION'),op('text.create','Gift_Received',value='Here you go.$'),op('text.create','Gift_After',value='Already received.$'),op('text.create','Gift_Full',value='Bag full.$'),
            op('script.gift','Custom_Gift',item='CUSTOM_GIFT_POTION',quantity=2,received='Gift_Received',after='Gift_After',full='Gift_Full'),
            op('npc.bind-script','PalletTown',local_id=self.npc,script='Custom_Gift')])
        preview=content.preview(plan);content.save_batch(list(reversed(preview['drafts'])))
        saved=studio.read_record('scripts','Custom_Gift');item,quantity,texts=dialogue.studio_gifts.template('Custom_Gift',saved['value'])
        self.assertEqual((item,quantity),('CUSTOM_GIFT_POTION',2));self.assertEqual(texts,['Gift_Received','Gift_After','Gift_Full'])
        bad=copy.deepcopy(saved['value']);bad['stmts']['Custom_Gift'][4][1][1]='1'
        with self.assertRaises(ValueError):studio.save_record('scripts','Custom_Gift',bad,saved['revision'])
        with self.assertRaises(ValueError):dialogue.validate_script('Other_Gift',dialogue.studio_gifts.script('Other_Gift','MISSING',2,*texts),set(texts),[],studio.table_root('items')[3])
    def test_full_chain_preview_atomic_save_and_context_links(self):
        files=[self.info['events'],self.root/'assets/text/lines.json',self.root/'assets/scripts/objects.json']
        before=[p.read_bytes() for p in files]
        preview=content.preview(self.plan())
        self.assertEqual([p.read_bytes() for p in files],before)
        # Save accepts a different presentation order and resolves dependencies.
        content.save_batch(list(reversed(preview['drafts'])))
        script=studio.read_record('scripts','Custom_Script_Dialogue')['value']
        self.assertEqual(script,dialogue.script('Custom_Script_Dialogue','Custom_Text_Dialogue'))
        records=studio_links.context(studio,'PalletTown','objects',0)['records']
        self.assertIn('Custom_Script_Dialogue',[r['id'] for r in records])
        self.assertIn('Custom_Text_Dialogue',[r['id'] for r in records])
        with self.assertRaises(FileExistsError):content.save_batch(preview['drafts'])
    def test_missing_reference_and_malformed_template_rejected(self):
        with self.assertRaisesRegex(ValueError,'不存在'):dialogue.validate('Custom_Script',dialogue.script('Custom_Script','Missing_Text'),set())
        value=dialogue.script('Custom_Script','Known_Text');value['stmts']['Custom_Script'].pop(-2)
        with self.assertRaisesRegex(ValueError,'完整'):dialogue.validate('Custom_Script',value,{'Known_Text'})
        plan=self.plan();plan['operations'][-1]['args_json']=json.dumps(dict(local_id='missing',script='Custom_Script_Dialogue'))
        with self.assertRaisesRegex(ValueError,'标识或对象索引'):content.preview(plan)
    def test_invalid_final_event_rolls_back_created_text_and_script(self):
        files=[self.info['events'],self.root/'assets/text/lines.json',self.root/'assets/scripts/objects.json'];before=[p.read_bytes() for p in files]
        preview=content.preview(self.plan());preview['drafts'][-1]['value']['objects'][0]['x']=999
        with self.assertRaises(ValueError):content.save_batch(preview['drafts'])
        self.assertEqual([p.read_bytes() for p in files],before)
    def test_unbound_or_existing_script_is_not_overwritten(self):
        preview=content.preview(self.plan());content.save_batch(preview['drafts'])
        with self.assertRaises(FileExistsError):content.preview(self.plan())
        value=studio.read_record('events','PalletTown');value['value']['objects'][0]['script']='Missing_Script'
        with self.assertRaisesRegex(ValueError,'已存在'):studio.save_record('events','PalletTown',value['value'],value['revision'])

    def npc_plan(self):
        plan=self.plan();plan['operations'][-1]=dict(tool='npc.create',target='PalletTown',args_json=json.dumps(dict(local_id='LOCALID_STUDIO_NEW',graphics_id='OBJ_EVENT_GFX_WOMAN_1',x=4,y=11,script='Custom_Script_Dialogue')))
        return plan
    def test_append_npc_preserves_existing_objects_and_sprite_preview(self):
        before=studio.read_record('events','PalletTown')['value']['objects']
        plan=content.preview(self.npc_plan())
        self.assertNotEqual(plan['drafts'][-1]['image'],plan['drafts'][-1]['before_image'])
        content.save_batch(plan['drafts'])
        record=studio.read_record('events','PalletTown')
        self.assertEqual(record['value']['objects'][:-1],before)
        npc=record['value']['objects'][-1];self.assertEqual(npc['local_id'],'LOCALID_STUDIO_NEW')
        self.assertEqual((npc['x'],npc['y']),(4,11))
        cards=studio.studio_resources.npc_sprites(self.root,record['value'])
        self.assertTrue(cards[-1]['image'].startswith('data:image/png;base64,'))
    def test_new_npc_rejects_overlap_unknown_sprite_and_duplicate_id(self):
        for change in ({'x':3,'y':10},{'x':999},{'graphics_id':'OBJ_EVENT_GFX_MISSING'},{'local_id':self.npc}):
            with self.subTest(change=change):
                plan=self.npc_plan();args=json.loads(plan['operations'][-1]['args_json']);args.update(change);plan['operations'][-1]['args_json']=json.dumps(args)
                with self.assertRaises(ValueError):content.preview(plan)

    def test_npc_appearance_update_preserves_identity_and_script(self):
        before=studio.read_record('events','PalletTown')['value']['objects'][0]
        plan=content.preview(dict(operations=[dict(tool='npc.update',target='PalletTown',args_json=json.dumps(dict(local_id=self.npc,changes=dict(graphics_id='OBJ_EVENT_GFX_BALDING_MAN',movement_type='MOVEMENT_TYPE_FACE_UP'))))],notes=[]))
        content.save_batch(plan['drafts'])
        after=studio.read_record('events','PalletTown')['value']['objects'][0]
        self.assertEqual(after['graphics_id'],'OBJ_EVENT_GFX_BALDING_MAN')
        self.assertEqual(after['movement_type'],'MOVEMENT_TYPE_FACE_UP')
        self.assertEqual(after['local_id'],before['local_id']);self.assertEqual(after['script'],before['script'])
        data=studio.read_record('events','PalletTown');data['value']['objects'][0]['graphics_id']='OBJ_EVENT_GFX_NOT_REAL'
        with self.assertRaisesRegex(ValueError,'未知'):studio.save_record('events','PalletTown',data['value'],data['revision'])
        self.assertEqual(studio.read_record('events','PalletTown')['value']['objects'][0],after)

    def test_new_trainer_battle_binding_batch(self):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        ops=[op('trainer.create','Custom_Battle_Test',template='YOUNGSTER_BEN',name='ALEX')]
        ops += [op('text.create','Custom_Battle_'+t,value=t+'$') for t in ('intro','defeat','after')]
        ops += [op('script.trainer','Custom_Battle_Script',trainer='Custom_Battle_Test',intro='Custom_Battle_intro',defeat='Custom_Battle_defeat',after='Custom_Battle_after'),op('npc.bind-script','PalletTown',index=0,script='Custom_Battle_Script')]
        plan=content.preview(dict(operations=ops));self.assertEqual(studio.read_record('trainers','Custom_Battle_Test')['revision'],'new')
        content.save_batch(list(reversed(plan['drafts'])))
        npc=studio.read_record('events','PalletTown')['value']['objects'][0]
        self.assertEqual(npc['trainer_id'],'Custom_Battle_Test');self.assertEqual(npc['trainer_type'],'TRAINER_TYPE_NONE')
        self.assertEqual(npc['script'],'Custom_Battle_Script')
        sight_plan=content.preview(dict(operations=[op('npc.bind-script','PalletTown',index=0,script='Custom_Battle_Script',sight=3)]))
        content.save_batch(sight_plan['drafts'])
        updated=studio.read_record('events','PalletTown')['value']['objects'][0]
        self.assertEqual(updated['trainer_type'],'TRAINER_TYPE_NORMAL');self.assertEqual(updated['trainer_sight_or_berry_tree_id'],'3')
        for radius in (-1,16,True,'3'):
            with self.assertRaises(ValueError):content.preview(dict(operations=[op('npc.bind-script','PalletTown',index=0,script='Custom_Battle_Script',sight=radius)]))
        bad=studio.read_record('events','PalletTown');bad['value']['objects'][0]['trainer_sight_or_berry_tree_id']='100'
        with self.assertRaises(ValueError):studio.save_record('events','PalletTown',bad['value'],bad['revision'])
        forged=studio.read_record('events','PalletTown');forged['value']['objects'][0]['trainer_id']='YOUNGSTER_BEN'
        with self.assertRaisesRegex(ValueError,'不一致'):studio.save_record('events','PalletTown',forged['value'],forged['revision'])
        off=content.preview(dict(operations=[op('npc.bind-script','PalletTown',index=0,script='Custom_Battle_Script',sight=0)]));content.save_batch(off['drafts'])
        self.assertEqual(studio.read_record('events','PalletTown')['value']['objects'][0]['trainer_type'],'TRAINER_TYPE_NONE')
        related=studio_links.context(studio,'PalletTown','objects',0)['records']
        self.assertEqual(next(r for r in related if r['table']=='trainers')['value']['id'],'Custom_Battle_Test')
        value=studio.read_record('scripts','Custom_Battle_Script')['value']
        self.assertEqual(value['stmts']['Custom_Battle_Script'][2][1][0],'TRAINER_Custom_Battle_Test')
        with self.assertRaises(ValueError):dialogue.validate_script('Custom_Battle_Script',value,{},studio.table_root('trainers')[3])

    def test_double_trainer_template_and_party_requirements(self):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        ops=[op('trainer.create','Custom_Double_Test',template='RS_YOUNG_COUPLE',name='TWINS')]
        ops += [op('text.create','Custom_Double_'+t,value=t+'$') for t in ('intro','defeat','after','not_enough')]
        args=dict(trainer='Custom_Double_Test',intro='Custom_Double_intro',defeat='Custom_Double_defeat',after='Custom_Double_after',not_enough='Custom_Double_not_enough')
        ops += [op('script.trainer','Custom_Double_Script',**args),op('npc.bind-script','PalletTown',index=0,script='Custom_Double_Script',sight=3)]
        plan=content.preview(dict(operations=ops));content.save_batch(list(reversed(plan['drafts'])))
        script=studio.read_record('scripts','Custom_Double_Script')['value']
        self.assertEqual(script['stmts']['Custom_Double_Script'][2][0],'trainerbattle_double')
        bad=studio.read_record('trainers','Custom_Double_Test');bad['value']['party']=bad['value']['party'][:1]
        with self.assertRaisesRegex(ValueError,'至少需要两只'):studio.save_record('trainers','Custom_Double_Test',bad['value'],bad['revision'])
        with self.assertRaisesRegex(ValueError,'不一致'):
            dialogue.validate_script('Wrong',dialogue.trainer_script('Wrong','Custom_Double_Test',args['intro'],args['defeat'],args['after']),set(args.values()),studio.table_root('trainers')[3])

    def test_custom_ow_binding_preview_and_in_use_protection(self):
        import studio_assets
        import studio_ow
        asset=dict(version=1,id='Art-A',name='自制角色',palette=['#000000','#12abcd']+['#000000']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='walker',name='行走角色',width=16,height=32,frames=[[1 if 4<=i%16<12 and i//16>8 else 0 for i in range(512)] for _ in range(9)],fps=6)])
        before_library=studio_assets.library(self.root)
        plan=content.preview(dict(operations=[dict(tool='assets.replace',target='Art-A',args_json=json.dumps(dict(value=asset))),dict(tool='npc.bind-ow',target='PalletTown',args_json=json.dumps(dict(local_id=self.npc,asset='Art-A',sprite='walker')))],notes=[]))
        self.assertEqual(studio_assets.library(self.root),before_library)
        resumed=content.preview(dict(operations=[dict(tool='npc.bind-ow',target='PalletTown',args_json=json.dumps(dict(local_id=self.npc,asset='Art-A',sprite='walker')))]),dict(drafts=[plan['drafts'][0]]))
        self.assertEqual({(d['table'],d['id']) for d in resumed['drafts']},{('assets','Art-A'),('events','PalletTown')})
        event_draft=next(d for d in plan['drafts'] if d['table']=='events')
        self.assertNotEqual(event_draft['before_image'],event_draft['image'])
        before_events=studio.read_record('events','PalletTown')['value']
        def fail_after_asset(*args,**kwargs):
            self.assertEqual(studio_assets.read(self.root,'Art-A')['value'],asset)
            raise OSError('simulated event write failure')
        with patch.object(studio,'save_record',side_effect=fail_after_asset):
            with self.assertRaisesRegex(OSError,'simulated'):content.save_batch(plan['drafts'])
        self.assertEqual(studio_assets.library(self.root),before_library)
        self.assertEqual(studio.read_record('events','PalletTown')['value'],before_events)
        # Submission order must not determine dependency save order.
        content.save_batch(list(reversed(plan['drafts'])))
        events=studio.read_record('events','PalletTown')['value']
        gfx=events['objects'][0]['graphics_id']
        self.assertEqual(gfx,'OBJ_EVENT_GFX_'+studio_ow.name('Art-A','walker').upper())
        self.assertIn(gfx,studio.studio_npcs.graphics(self.root))
        # Put the isolated event record in a custom map layout for the reference scan.
        studio.studio_layouts.put(self.root,'Custom_Test',dict(template_map='PalletTown',width=20,height=18,blocks=[0x3001]*360,extra=[],custom_tilesets=[],metatiles=[],events_json=json.dumps(events),tileset='stub'))
        saved=studio_assets.read(self.root,'Art-A')
        invalid=copy.deepcopy(asset);invalid['sprites'][0]['frames']=invalid['sprites'][0]['frames'][:2]
        with self.assertRaisesRegex(ValueError,'正在|正被'):studio_assets.save(self.root,invalid,saved['revision'])
        self.assertEqual(len(studio_assets.read(self.root,'Art-A')['value']['sprites'][0]['frames']),9)

if __name__=='__main__':unittest.main()
