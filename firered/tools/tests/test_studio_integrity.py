import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
from unittest.mock import patch
import studio_authoring as authoring
import studio_integrity as integrity


class ProjectIntegrityTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):cls.base=authoring.snapshot()

    def test_unconverted_scripts_are_named_with_gaps_and_still_counted_as_skipped(self):
        state=copy.deepcopy(self.base)
        state['tables']['scripts']['Studio_Unsupported']=dict(runnable=False,gap='special UnsupportedFixture',stmts={'Studio_Unsupported':[['call',['MissingInternal']]]})
        result=integrity.inspect(state);issues=[i for i in result['issues'] if i['id']=='Studio_Unsupported']
        self.assertEqual(len(issues),1);self.assertEqual(issues[0]['code'],'script_unconverted')
        self.assertEqual(issues[0]['table'],'scripts');self.assertEqual(issues[0]['path'],[])
        self.assertEqual(issues[0]['severity'],'warning');self.assertIn('special UnsupportedFixture',issues[0]['message'])
        self.assertEqual(result['skipped']['unconverted_scripts'],sum(not s.get('runnable') for s in state['tables']['scripts'].values()))
        self.assertEqual(result['checked']['scripts'],sum(bool(s.get('runnable')) for s in state['tables']['scripts'].values()))
        state['tables']['scripts']['Studio_Unsupported']['runnable']=True
        result=integrity.inspect(state);issues=[i for i in result['issues'] if i['id']=='Studio_Unsupported']
        self.assertFalse(any(i['code']=='script_unconverted' for i in issues));self.assertTrue(any(i['severity']=='error' for i in issues))

    def test_event_projection_includes_native_callback_navigation(self):
        result=authoring.projected_record('events','PalletTown')
        hook=next(h for h in result['map_callbacks'] if h['tag']=='on_transition')
        self.assertEqual(hook['script'],'PalletTown_OnTransition');self.assertTrue(hook['editable']);self.assertTrue(hook['runnable'])
        self.assertNotIn('map_callbacks',result['value'])
        result['map_callbacks'].clear();self.assertTrue(authoring.projected_record('events','PalletTown')['map_callbacks'])

    def test_new_dynamic_graphics_are_supported_with_runtime_warning(self):
        state=copy.deepcopy(self.base);name='PalletTown';before=copy.deepcopy(state['events'][name]);event=state['events'][name]
        event['objects'][0]['graphics_id']='OBJ_EVENT_GFX_VAR_F'
        authoring.validate_events(name,event,state,before)
        issues=[i for i in integrity.inspect(state)['issues'] if i['id']==name and i['path']==['objects',0,'graphics_id']]
        self.assertEqual([i['code'] for i in issues],['dynamic_graphics']);self.assertEqual(issues[0]['severity'],'warning');self.assertIn('VAR_OBJ_GFX_ID_F',issues[0]['message'])
        for invalid in ('OBJ_EVENT_GFX_VAR_16','OBJ_EVENT_GFX_VAR_10','OBJ_EVENT_GFX_VAR_f'):
            event['objects'][0]['graphics_id']=invalid
            with self.assertRaises(ValueError):authoring.validate_events(name,event,state,before)
        self.assertTrue(set(authoring.DYNAMIC_GRAPHICS)<=set(authoring.schema_graphics()))

    def test_engine_script_targets_are_records_not_metadata_keys(self):
        state=copy.deepcopy(self.base)
        doc=state['docs'][authoring.studio.table_root('scripts')[0]]
        doc['engine']['scripts']['Studio_Engine_Target']=dict(runnable=True,gap=None,stmts={'Studio_Engine_Target':[['end',[]]]})
        state['tables']['scripts']['Studio_Engine_Caller']=dict(runnable=True,gap=None,stmts={'Studio_Engine_Caller':[['call',['Studio_Engine_Target']],['call',['compiled']]]})
        issues=[i for i in integrity.inspect(state)['issues'] if i['id']=='Studio_Engine_Caller']
        self.assertEqual(len(issues),1)
        self.assertEqual(issues[0]['path'],['stmts','Studio_Engine_Caller',1,1,0])
        self.assertIn('compiled',issues[0]['message'])

    def test_native_message_null_uses_the_script_local_pointer(self):
        state = copy.deepcopy(self.base)
        label = 'Studio_LocalPointer'
        commands = [['message', ['0x0']], ['messageautoscroll', ['0']],
                    ['braillemessage', ['NULL']], ['message', ['Absent_Dialogue']]]
        state['tables']['scripts'][label] = dict(runnable=True, stmts={label: commands})
        before = integrity.inspect(self.base)
        result = integrity.inspect(state)
        self.assertEqual(result['skipped']['dynamic_texts'], before['skipped']['dynamic_texts'] + 3)
        issues = [issue for issue in result['issues'] if issue['id'] == label]
        self.assertEqual([issue['path'] for issue in issues], [['stmts', label, 3, 1, 0]])

    def test_braille_references_use_separate_native_text_table(self):
        state=copy.deepcopy(self.base)
        state['tables']['scripts']['Studio_Braille']=dict(runnable=True,gap=None,stmts={'Studio_Braille':[['braillemessage',['Braille_Text_ABC']],['braillemessage',['Missing_Braille']],['message',['Braille_Text_ABC']]]})
        issues=[i for i in integrity.inspect(state)['issues'] if i['id']=='Studio_Braille']
        self.assertEqual([i['path'] for i in issues],[['stmts','Studio_Braille',1,1,0],['stmts','Studio_Braille',2,1,0]])
        self.assertIn('盲文',issues[0]['message'])
        self.assertIn('对话',issues[1]['message'])

    def test_collects_independent_errors_with_locations_without_mutation(self):
        state=copy.deepcopy(self.base)
        e=state['events']['PalletTown']
        e['warps'].append(dict(x=1,y=1,dest_map_name='MISSING_MAP',dest_warp_id=0))
        e['warps'].append(dict(x=1,y=1,dest_map_name='PalletTown',dest_warp_id=999))
        npc=copy.deepcopy(e['objects'][0]);npc.update(local_id='BAD_NPC',x=999,script='Missing_Script',graphics_id='OBJ_EVENT_GFX_MISSING');e['objects'].append(npc)
        state['tables']['scripts']['Studio_Bad']=dict(runnable=True,gap=None,stmts={'Studio_Bad':[['msgbox',['Missing_Text']],['goto',['Missing_Label']]]})
        state['tables']['trainers'][0]['party'][0]['species']='MISSING_MON'
        before=copy.deepcopy(state)
        result=integrity.inspect(state)
        codes={i['code'] for i in result['issues'] if i['severity']=='error'}
        self.assertTrue({'event_bounds','missing_warp','missing_warp_map','missing_reference'}<=codes)
        self.assertTrue(any(i['id']=='Studio_Bad' and i['path']==['stmts','Studio_Bad',0,1,0] for i in result['issues']))
        self.assertEqual(state,before)

    def test_aquatic_encounters_report_exact_nested_slots(self):
        state=copy.deepcopy(self.base)
        for kind in ('water','fishing','rock_smash'):
            state['tables']['encounters']['PalletTown'][kind]=dict(rate=20,mons=[dict(species='MISSING_AQUATIC',min_level=5,max_level=5)])
        before=copy.deepcopy(state);result=integrity.inspect(state)
        paths=[i['path'] for i in result['issues'] if i['table']=='encounters' and i['id']=='PalletTown' and i['severity']=='error']
        for kind in ('water','fishing','rock_smash'):self.assertIn([kind,'mons',0,'species'],paths)
        self.assertEqual(state,before)

    def test_invalid_held_rule_is_reported_without_mutation(self):
        state=copy.deepcopy(self.base);state['tables']['items'][0]['studio_held']=[dict(kind='entry_weather',weather='rain',turns=5)]
        before=copy.deepcopy(state);result=integrity.inspect(state)
        self.assertTrue(any(i['table']=='items' and i['severity']=='error' for i in result['issues']))
        self.assertEqual(state,before)

    def test_rematch_chains_and_dialogues_are_checked_without_mutation(self):
        state=copy.deepcopy(self.base)
        chains=state['tables']['rematches']
        base=next(iter(chains));valid=copy.deepcopy(chains[base])
        for patch_value in ({'map':'MISSING_MAP'}, {'stages':[base]}, {'stages':[base,'MISSING_TRAINER']}, {'stages':['YOUNGSTER_BEN_2',base]}, {'stages':'invalid'}):
            with self.subTest(patch_value=patch_value):
                chains[base]={**valid,**patch_value};before=copy.deepcopy(state)
                result=integrity.inspect(state)
                self.assertTrue(any(i['table']=='rematches' and i['id']==base and i['severity']=='error' for i in result['issues']))
                self.assertEqual(state,before)
        chains[base]=valid
        state['tables']['scripts']['Studio_BadRematch']=dict(runnable=True,gap=None,stmts={'Studio_BadRematch':[
            ['trainerbattle_rematch',['TRAINER_MISSING','Missing_Intro','Missing_Defeat']],
            ['trainerbattle_rematch_double',['TRAINER_MISSING','Missing_Intro','Missing_Defeat','Missing_Party']],
        ]})
        before=copy.deepcopy(state);result=integrity.inspect(state)
        paths=[i['path'] for i in result['issues'] if i['id']=='Studio_BadRematch']
        for command,count in ((0,3),(1,4)):
            for operand in range(count):self.assertIn(['stmts','Studio_BadRematch',command,1,operand],paths)
        self.assertEqual(result['checked']['rematches'],len(chains));self.assertEqual(state,before)
        self.assertFalse(any(i['table']=='rematches' for i in result['issues']))

    def test_retired_rematch_trainer_and_bad_argument_count(self):
        state=copy.deepcopy(self.base);base=next(iter(state['tables']['rematches']))
        next(row for row in state['tables']['trainers'] if row['id']==base)['studio_retired']=True
        state['tables']['scripts']['Studio_ShortRematch']=dict(runnable=True,gap=None,stmts={'Studio_ShortRematch':[['trainerbattle_rematch',[]]]})
        result=integrity.inspect(state)
        self.assertTrue(any(i['table']=='rematches' and i['id']==base and '已删除' in i['message'] for i in result['issues']))
        self.assertTrue(any(i['id']=='Studio_ShortRematch' and i['code']=='invalid_record' for i in result['issues']))

    def test_npc_trainers_and_retired_content_are_not_live_references(self):
        state=copy.deepcopy(self.base)
        npc=state['events']['PalletTown']['objects'][0]
        trainer=next(r for r in state['tables']['trainers'] if r.get('party'))
        raw=trainer['id'];trainer_id=authoring.row_id(trainer)
        for identity in (raw,trainer_id):
            npc['trainer_id']=identity
            report=integrity.inspect(state)
            self.assertFalse(any(i['table']=='events' and i['id']=='PalletTown' and i['path']==['objects',0,'trainer_id'] for i in report['issues']))
        npc['trainer_id']='MISSING_TRAINER'
        report=integrity.inspect(state)
        self.assertTrue(any(i['table']=='events' and i['id']=='PalletTown' and i['path']==['objects',0,'trainer_id'] for i in report['issues']))
        npc['trainer_id']=raw;trainer['studio_retired']=True
        species=state['tables']['species'][1];species['studio_retired']=True
        move=state['tables']['moves'][1];move['studio_retired']=True
        item=next(r for r in state['tables']['items'] if r['name']=='POTION');item['studio_retired']=True
        live=next(r for r in state['tables']['trainers'] if r.get('party') and not r.get('studio_retired'))
        live['party'][0].update(species=species['name'],moves=[move['name']],held_item=item['name'])
        state['tables']['scripts']['Studio_RetiredReference']=dict(runnable=True,gap=None,stmts={'Studio_RetiredReference':[['trainerbattle_single',[trainer_id,'Missing_Intro','Missing_Defeat']],['giveitem',['ITEM_POTION','1']]]})
        before=copy.deepcopy(state);report=integrity.inspect(state)
        locations={(i['table'],str(i['id']),tuple(i['path'])) for i in report['issues'] if i['severity']=='error'}
        self.assertIn(('events','PalletTown',('objects',0,'trainer_id')),locations)
        for path in [('party',0,'species'),('party',0,'moves',0),('party',0,'held_item')]:self.assertIn(('trainers',authoring.row_id(live),path),locations)
        for row in (0,1):self.assertIn(('scripts','Studio_RetiredReference',('stmts','Studio_RetiredReference',row,1,0)),locations)
        self.assertEqual(state,before)

    def test_native_dynamic_cases_are_not_invented_errors(self):
        state=copy.deepcopy(self.base)
        result=integrity.inspect(state)
        self.assertGreater(result['skipped'].get('dynamic_warps',0),0)
        self.assertGreater(result['skipped'].get('dynamic_texts',0),0)
        self.assertEqual(result['counts']['error'],0)
        self.assertFalse(any('gStringVar4' in i['message'] for i in result['issues']))
        self.assertEqual(result['counts']['error'],sum(i['severity']=='error' for i in result['issues']))
        script_id=state['events']['PalletTown']['objects'][0]['script']
        state['tables']['scripts'].pop(script_id,None)
        warned=integrity.inspect(state)
        self.assertTrue(any(i['code']=='native_script_unresolved' and i['severity']=='warning' for i in warned['issues']))

    def test_draft_projection_and_failed_projection_are_explicit(self):
        op=dict(action='create',table='texts',id='Studio_Check_Text',value='Check.$')
        # Project a valid shared transaction; no save or source writes occur.
        with patch.object(authoring,'snapshot',side_effect=lambda:copy.deepcopy(self.base)):
            result=integrity.report([op],self.base['revision'])
            self.assertTrue(result['includes_draft']);self.assertIsNone(result['draft_error'])
            failed=integrity.report([op],'stale')
            self.assertFalse(failed['includes_draft']);self.assertEqual(failed['issues'][0]['code'],'draft_invalid')
            op['table']='not_a_table';failed=integrity.report([op])
            self.assertFalse(failed['includes_draft']);self.assertIn('尚未接入',failed['draft_error'])
        self.assertNotIn('Studio_Check_Text',authoring.snapshot()['tables']['texts'])

if __name__=='__main__':unittest.main()
