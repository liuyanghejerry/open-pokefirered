import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import studio_authoring as authoring
import studio_content_tools as content
import json

class ScriptServiceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):cls.state=authoring.snapshot()
    def validate(self,cmd,args):
        return authoring.validate_script('Studio_Service_Validation',dict(runnable=True,gap=None,stmts={'Studio_Service_Validation':[[cmd,args],['end',[]]]}),self.state)
    def test_ai_schema_exposes_native_and_dynamic_graphics_contract(self):
        contract=authoring.schema(preview=False)['npc_sprite_contract']
        self.assertEqual(contract['native_graphics_numbers']['OBJ_EVENT_GFX_DEOXYS_N'],150)
        self.assertEqual(contract['native_frame_sizes']['deoxys_n'],[32,32])
        self.assertEqual(len(contract['dynamic']['slots']),16)
        self.assertEqual(contract['dynamic']['slots'][-1],'VAR_OBJ_GFX_ID_F')
        self.validate('setvar',['VAR_OBJ_GFX_ID_0','OBJ_EVENT_GFX_DEOXYS_N'])

    def test_native_deoxys_closure_is_editable(self):
        name='BirthIsland_Exterior_EventScript_Triangle'
        record=self.state['tables']['scripts'][name]
        self.assertTrue(record['runnable'])
        authoring.validate_script(name,record,self.state)
        self.validate('special',['DoDeoxysTriangleInteraction'])
        self.validate('special',['SetDeoxysTrianglePalette'])
        contracts=authoring.schema(preview=False)['script_services']['contracts']
        self.assertEqual(set(contracts['DoDeoxysTriangleInteraction']['results']),{'0','1','2','3'})
        self.assertIn('waitstate',contracts['DoDeoxysTriangleInteraction']['rule'])

    def test_native_designer_is_editable_through_shared_validator(self):
        id='CeladonCity_Condominiums_3F_EventScript_Designer'
        record=self.state['tables']['scripts'][id]
        self.assertTrue(record['runnable'])
        self.assertIsNone(record['gap'])
        authoring.validate_script(id,record,self.state)

    def test_native_lugia_is_editable_without_rewriting_its_script(self):
        name='NavelRock_Base_EventScript_Lugia'
        record=self.state['tables']['scripts'][name]
        self.assertTrue(record['runnable']);self.assertIsNone(record['gap'])
        authoring.validate_script(name,record,self.state)
        commands=record['stmts'][name];event=commands.index(['special',['CreateEnemyEventMon']])
        self.assertEqual(commands[event-3:event],[['setvar',['VAR_0x8004','SPECIES_LUGIA']],['setvar',['VAR_0x8005','70']],['setvar',['VAR_0x8006','ITEM_NONE']]])

    def test_cape_brink_services_and_native_script(self):
        for name in ['CapeBrinkGetMoveToTeachLeadPokemon','HasLearnedAllMovesFromCapeBrinkTutor']:
            self.validate('specialvar',['VAR_RESULT',name]);self.validate('special',[name])
        contracts=authoring.schema(preview=False)['script_services']['contracts']
        self.assertIn('Marks',contracts['HasLearnedAllMovesFromCapeBrinkTutor']['mutation'])
        name='TwoIsland_CapeBrink_House_EventScript_StarterTutor';record=self.state['tables']['scripts'][name]
        self.assertTrue(record['runnable']);authoring.validate_script(name,record,self.state)

    def test_trainer_card_photo_service_contract(self):
        self.validate('special',['UpdateTrainerCardPhotoIcons'])
        contract=authoring.schema(preview=False)['script_services']['contracts']['UpdateTrainerCardPhotoIcons']
        self.assertEqual(contract['input_variable'],'VAR_0x8004')
        self.assertEqual(set(contract['tints']),{'0','1','2','3'})

    def test_native_photo_printer_closure_validates_for_authoring(self):
        import firered_studio as studio
        name='CeladonCity_GameCorner_EventScript_PhotoPrinter'
        record=json.loads((studio.ROOT/'assets/scripts/triggers.json').read_text())['scripts'][name]
        self.assertTrue(record['runnable']);self.assertIsNone(record['gap'])
        authoring.validate_script(name,record,self.state)

    def test_sticker_achievement_contract_and_native_script(self):
        name='StickerManGetBragFlags'
        self.validate('special',[name]);self.validate('specialvar',['VAR_RESULT',name])
        contract=authoring.schema(preview=False)['script_services']['contracts'][name]
        self.assertEqual(set(contract['outputs']),{'VAR_0x8004','VAR_0x8005','VAR_0x8006'})
        name='FourIsland_House2_EventScript_StickerMan';record=self.state['tables']['scripts'][name]
        self.assertTrue(record['runnable']);self.assertIsNone(record['gap'])
        authoring.validate_script(name,record,self.state)

    def test_resort_gorgeous_sampler_contract(self):
        self.validate('special',['SampleResortGorgeousMonAndReward'])
        contract=authoring.schema(preview=False)['script_services']['contracts']['SampleResortGorgeousMonAndReward']
        self.assertIn('VAR_RESORT_GOREGEOUS_STEP_COUNTER',contract['outputs'])
        self.assertIn('250',contract['rule'])
        name='FiveIsland_ResortGorgeous_House_EventScript_Selphy';record=self.state['tables']['scripts'][name]
        self.assertTrue(record['runnable']);authoring.validate_script(name,record,self.state)

    def test_relearner_service_contracts_and_instructions(self):
        for name in ['ChooseMonForMoveRelearner','TeachMoveRelearnerMove']:self.validate('special',[name])
        contracts=authoring.schema(preview=False)['script_services']['contracts']
        self.assertEqual(contracts['TeachMoveRelearnerMove']['result_variable'],'VAR_0x8004')
        self.assertIn('No payment',contracts['TeachMoveRelearnerMove']['rule'])

    def test_native_relearner_payment_script_passes_authoring(self):
        name='TwoIsland_House_EventScript_MoveManiac';record=self.state['tables']['scripts'][name]
        self.assertTrue(record['runnable']);self.assertIsNone(record['gap']);authoring.validate_script(name,record,self.state)

    def test_hooh_native_scene_and_wing_task_are_editable(self):
        self.validate('special',['LoopWingFlapSound'])
        name='NavelRock_Summit_EventScript_HoOh';record=self.state['tables']['scripts'][name]
        self.assertTrue(record['runnable']);self.assertIsNone(record['gap'])
        authoring.validate_script(name,record,self.state)
        contract=authoring.schema(preview=False)['wing_flap_contract']
        self.assertIn('live',contract['rule']);self.assertIn('immediate',contract['count'])

    def test_ghost_battle_service_and_ai_contract(self):
        self.validate('special',['StartMarowakBattle'])
        contract=authoring.schema(preview=False)['ghost_battle_contract']
        self.assertIn('0 only on victory',contract['result'])
        self.assertIn('caller must branch',contract['progression'])
        self.assertIn('31 IVs',contract['attributes'])
        name='PokemonTower_6F_EventScript_MarowakGhost'
        record=self.state['tables']['scripts'][name]
        self.assertTrue(record['runnable'])
        authoring.validate_script(name,record,self.state)

    def test_safari_native_entries_and_capacity_services(self):
        for suffix in ['Left','Mid','Right']:
            name='FuchsiaCity_SafariZone_Entrance_EventScript_EntryTrigger'+suffix
            record=self.state['tables']['scripts'][name]
            self.assertTrue(record['runnable']);self.assertIsNone(record['gap'])
            authoring.validate_script(name,record,self.state)
        contracts=authoring.schema(preview=False)['script_services']['contracts']
        self.assertIn('Does not charge money',contracts['EnterSafariMode']['rule'])
        self.assertIn('all PC boxes',contracts['IsThereRoomInAnyBoxForMorePokemon']['rule'])
        self.validate('special',['EnterSafariMode'])
        self.validate('specialvar',['VAR_RESULT','IsThereRoomInAnyBoxForMorePokemon'])

    def test_warphole_requires_explicit_existing_destination(self):
        for target in ['MAP_FOUR_ISLAND_ICEFALL_CAVE_B1F','FourIsland_IcefallCave_B1F']:
            self.validate('warphole',[target])
        for args in [[],['MAP_UNDEFINED'],['MAP_MISSING'],['PalletTown','1']]:
            with self.subTest(args=args),self.assertRaisesRegex(ValueError,'warphole'):self.validate('warphole',args)

    def test_native_icefall_scripts_and_step_callback_options(self):
        for phase in ['OnLoad','OnResume','OnFrame']:
            name='FourIsland_IcefallCave_1F_'+phase
            record=self.state['tables']['scripts'][name]
            self.assertTrue(record['runnable']);authoring.validate_script(name,record,self.state)
        self.validate('special',['SetIcefallCaveCrackedIceMetatiles'])
        for value in ['STEP_CB_ICE','STEP_CB_DUMMY','4','0']:self.validate('setstepcallback',[value])
        for args in [[],['STEP_CB_ASH'],['7'],['4','0']]:
            with self.assertRaisesRegex(ValueError,'setstepcallback'):self.validate('setstepcallback',args)

    def test_supported_actions_and_queries(self):
        for name in ['HealPlayerParty','ShowDiploma','SpawnCameraObject']:
            self.validate('special',[name]);self.assertIn(name,authoring.script_services())
        for name in ['GetBattleOutcome','HasAllKantoMons','HasAllMons','PlayerPartyContainsSpeciesWithPlayerID']:
            self.validate('specialvar',['VAR_RESULT',name])
    def test_original_trainer_query_contract_and_script(self):
        service='PlayerPartyContainsSpeciesWithPlayerID'
        contract=authoring.schema(preview=False)['script_services']['contracts'][service]
        self.assertEqual(contract['input_variable'],'VAR_0x8004')
        id='Studio_Owner_Query'
        for species in ['SPECIES_TOGEPI','SPECIES_EGG']:
            record=dict(runnable=True,gap=None,stmts={id:[['setvar',['VAR_0x8004',species]],['specialvar',['VAR_RESULT',service]],['end',[]]]})
            authoring.validate_script(id,record,self.state)

    def test_givemon_arguments_and_original_variable_scripts(self):
        for args in [['SPECIES_EEVEE','25'],['SPECIES_EEVEE','25','ITEM_POTION'],['VAR_TEMP_1','5','VAR_0x8004'],['SPECIES_EEVEE','25','']]:self.validate('givemon',args)
        for args in [[],['SPECIES_EEVEE'],['SPECIES_EEVEE','0'],['SPECIES_EEVEE','101'],['SPECIES_MISSING','5'],['SPECIES_NONE','5'],['SPECIES_EEVEE','25','ITEM_MISSING'],['SPECIES_EEVEE','25','ITEM_NONE','extra']]:
            with self.subTest(args=args),self.assertRaisesRegex(ValueError,'赠送宝可梦'):self.validate('givemon',args)
        for id,record in self.state['tables']['scripts'].items():
            if record['runnable'] and any(cmd=='givemon' for rows in record['stmts'].values() for cmd,args in rows):
                authoring.validate_script(id,record,self.state)

    def test_ai_parameter_patch_rejects_invalid_gift_level(self):
        id='CeladonCity_Condominiums_RoofRoom_EventScript_EeveeBall'
        record=self.state['tables']['scripts'][id]
        label,index=next((label,i) for label,rows in record['stmts'].items() for i,(cmd,args) in enumerate(rows) if cmd=='givemon')
        proposal=dict(summary='invalid gift level',operations=[dict(tool='record.patch',target='scripts:'+id,args_json=json.dumps(dict(path=['stmts',label,index,1,1],value='0')))])
        with self.assertRaisesRegex(ValueError,'1–100'):content.preview(proposal)

    def test_gift_egg_and_native_gentleman_are_editable(self):
        id='FiveIsland_WaterLabyrinth_EventScript_EggGentleman'
        authoring.validate_script(id,self.state['tables']['scripts'][id],self.state)
        self.validate('giveegg',['SPECIES_TOGEPI'])
        self.validate('getpartysize',[])
        with self.assertRaisesRegex(ValueError,'参数数量'):self.validate('getpartysize',['extra'])
        for args in [[],['SPECIES_MISSING_EGG'],['SPECIES_NONE'],['SPECIES_TOGEPI','5']]:
            with self.assertRaisesRegex(ValueError,'赠蛋'):self.validate('giveegg',args)
        self.assertEqual(authoring.schema(preview=False)['gift_egg_contract']['results']['2'],'no space')

    def test_unknown_and_unimplemented_rejected(self):
        for name in ['ShowDiplomaa','Studio_MadeUpService','ChooseHalfPartyForBattle']:
            for cmd,args in [('special',[name]),('specialvar',['VAR_RESULT',name])]:
                with self.subTest(cmd=cmd,name=name),self.assertRaisesRegex(ValueError,'未知或尚未实现'):
                    self.validate(cmd,args)
    def test_shared_ai_preview_rejects_unknown_service(self):
        plan=dict(summary='service check',operations=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=[dict(action='create',table='scripts',id='Studio_Service_Validation',value=dict(runnable=True,gap=None,stmts={'Studio_Service_Validation':[['special',['ShowDiplomaa']],['end',[]]]}))])))])
        with self.assertRaisesRegex(ValueError,'未知或尚未实现'):content.preview(plan)

    def test_parameter_patch_uses_same_service_validation(self):
        for id,record in self.state['tables']['scripts'].items():
            found=next(((label,i) for label,commands in record['stmts'].items() for i,(cmd,args) in enumerate(commands) if cmd=='special' and args and args[-1] in authoring.script_services()),None)
            if found:break
        label,i=found
        plan=dict(summary='parameter typo',operations=[dict(tool='record.patch',target='scripts:'+id,args_json=json.dumps(dict(path=['stmts',label,i,1,0],value='Studio_UnknownService')))])
        with self.assertRaisesRegex(ValueError,'未知或尚未实现'):content.preview(plan)
        unchanged={'stmts':{'Legacy':[['special',['UnimplementedLegacy']]]}}
        authoring.validate_service_changes(unchanged,unchanged)

    def test_query_arguments_are_checked(self):
        for args in [[],['VAR_RESULT'],['VAR_RESULT','HasAllMons','extra']]:
            with self.assertRaisesRegex(ValueError,'参数数量'):self.validate('specialvar',args)
        for variable in ['', 'FLAG_BADGE01_GET','not a variable']:
            with self.assertRaisesRegex(ValueError,'VAR_'):self.validate('specialvar',[variable,'HasAllMons'])
    def test_ai_event_proposal_uses_shared_validation(self):
        record=dict(runnable=True,gap=None,stmts={'Studio_AI_Event_Validation':[['seteventmon',['SPECIES_LUGIA','70','ITEM_LEFTOVERS']],['dowildbattle',[]],['end',[]]]})
        def proposal():
            return dict(summary='event encounter',operations=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=[dict(action='create',table='scripts',id='Studio_AI_Event_Validation',value=record)])))])
        content.preview(proposal())
        record['stmts']['Studio_AI_Event_Validation'][0][1][1]='101'
        with self.assertRaisesRegex(ValueError,'1–100'):content.preview(proposal())

    def test_event_encounter_contract_and_changed_record_validation(self):
        contract=authoring.schema(preview=False)['event_encounter_contract']
        self.assertEqual(contract['command'],'seteventmon')
        valid=['SPECIES_LUGIA','70','ITEM_LEFTOVERS']
        self.validate('seteventmon',valid)
        for args in [[],['LUGIA','70'],['SPECIES_NONE','70'],['SPECIES_LUGIA','0'],['SPECIES_LUGIA','101'],['SPECIES_LUGIA','70','ITEM_MISSING']]:
            with self.subTest(args=args),self.assertRaises(ValueError):
                authoring.validate_service_changes({'stmts':{'Event':[['seteventmon',args]]}},{'stmts':{}})
        for item in ['', '0', 'ITEM_NONE']:
            self.validate('seteventmon',['SPECIES_LUGIA','70',item])
        from studio_species_rename import species_operand
        from studio_item_rename import ITEM_OPERANDS
        self.assertTrue(species_operand('seteventmon',0,'SPECIES_LUGIA'))
        self.assertEqual(ITEM_OPERANDS['seteventmon'],2)

if __name__=='__main__':unittest.main()
