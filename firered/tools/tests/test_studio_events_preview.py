import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import test_studio_authoring_transactions as transactions

class EventsPreview(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def test_final_events_collect_new_script_roots_without_writing(self):
        ops=self.operations();original=copy.deepcopy(ops);before=a.read()['revision']
        result=a.projected_events_preview(ops,['MAP_PALLET_TOWN'])
        self.assertEqual(result['script_roots'],['Studio_Test_Script'])
        npc=next(o for o in result['events']['PalletTown']['objects'] if o['local_id']=='STUDIO_TEST_NPC')
        self.assertEqual(npc['script'],'Studio_Test_Script');npc['x']=0
        self.assertEqual(ops,original);self.assertEqual(a.read()['revision'],before)

    operations=transactions.ContentTransactionTests.operations

    def test_editing_bound_script_projects_existing_events(self):
        ops=self.operations();a.save(dict(operations=ops),a.read()['revision'])
        script=copy.deepcopy(ops[2]['value']);script['stmts']['Studio_Test_Script']=[['end',[]]]
        before=a.read()['revision'];result=a.projected_events_preview([dict(action='put',table='scripts',id='Studio_Test_Script',value=script)],['PalletTown'])
        self.assertIn('PalletTown',result['events']);self.assertEqual(result['script_roots'],['Studio_Test_Script']);self.assertEqual(a.read()['revision'],before)

    def test_text_only_change_collects_npc_script(self):
        ops=self.operations();a.save(dict(operations=ops),a.read()['revision'])
        before=a.read()['revision']
        result=a.projected_events_preview([dict(action='put',table='texts',id='Studio_Test_Text',value='Edited greeting!$')],['PalletTown'])
        self.assertEqual(result['script_roots'],['Studio_Test_Script']);self.assertIn('PalletTown',result['events']);self.assertEqual(a.read()['revision'],before)

    def test_changed_external_subroutine_reaches_caller(self):
        ops=self.operations();ops[2]['value']['stmts']['Studio_Test_Script'].insert(0,['call',['Studio_Event_Shared']])
        ops.append(dict(action='create',table='scripts',id='Studio_Event_Shared',value=dict(runnable=True,gap=None,stmts={'Studio_Event_Shared':[['return',[]]]})))
        a.save(dict(operations=ops),a.read()['revision'])
        result=a.projected_events_preview([dict(action='put',table='scripts',id='Studio_Event_Shared',value=dict(runnable=True,gap=None,stmts={'Studio_Event_Shared':[['setflag',['FLAG_STUDIO_EVENT_SHARED']],['return',[]]]}))],['PalletTown'])
        self.assertEqual(result['script_roots'],['Studio_Test_Script'])

    def test_encounter_projection_includes_all_groups_and_explicit_removal(self):
        table=dict(rate=0,mons=[],water=dict(rate=60,mons=[dict(species='MAGIKARP',min_level=5,max_level=8)]*5),fishing=None,rock_smash=None)
        ops=[dict(action='put',table='encounters',id='PalletTown',value=table)]
        before=a.read()['revision'];result=a.projected_events_preview(ops,['MAP_PALLET_TOWN','ViridianCity_PokemonCenter_1F'])
        self.assertEqual(result['encounters']['PalletTown'],table)
        self.assertIsNone(result['encounters']['ViridianCity_PokemonCenter_1F'])
        result['encounters']['PalletTown']['water']['mons'][0]['species']='MISSING'
        self.assertEqual(table['water']['mons'][0]['species'],'MAGIKARP');self.assertEqual(a.read()['revision'],before)

    def test_unchanged_routes_discover_remote_modified_content(self):
        state=a.snapshot();source='PalletTown'
        # A saved native connection must be followed even though its event
        # table is not itself part of the draft.
        target=next(c['map_name'] for c in state['events'][source]['connections'] if c.get('map_name'))
        table=dict(rate=0,mons=[],water=dict(rate=100,mons=[dict(species='MAGIKARP',min_level=7,max_level=7)]*5))
        ops=[dict(action='put',table='encounters',id=target,value=table)]
        before=a.read()['revision'];result=a.projected_events_preview(ops,[source])
        self.assertIn(target,result['related_maps']);self.assertNotIn(source,result['events'])
        self.assertNotIn(target,result['encounters'])
        final=a.projected_events_preview(ops,[source,target]);self.assertEqual(final['encounters'][target],table)
        self.assertEqual(a.read()['revision'],before)
        self.assertEqual(a.projected_events_preview([], [source])['related_maps'],[])

    def test_unchanged_maps_stay_native_and_invalid_maps_reject(self):
        result=a.projected_events_preview([],['PalletTown'])
        self.assertEqual(result['events'],{});self.assertEqual(result['script_roots'],[])
        for maps in [None,['MISSING'],[1],['PalletTown']*129]:
            with self.assertRaises(ValueError):a.projected_events_preview([],maps)

if __name__=='__main__':unittest.main()
