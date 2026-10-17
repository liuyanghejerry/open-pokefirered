import copy
import json
import tempfile
import shutil
import unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_authoring as authoring
import studio_content_tools as content
import studio_assets
import studio_resources

class ContentTransactionTests(unittest.TestCase):
    def test_authored_script_dispatch_metadata_follows_lifecycle(self):
        name='Studio_Dispatch_Test';renamed='Studio_Dispatch_Renamed'
        def save(ops):authoring.save({'operations':ops},authoring.read()['revision'])
        def marked():return json.loads((self.root/'assets/scripts/objects.json').read_text()).get('studio_authored_scripts',[])
        save([dict(action='create',table='scripts',id=name,value=dict(runnable=True,gap=None,stmts={name:[['end',[]]]}))])
        self.assertIn(name,marked())
        save([dict(action='rename',table='scripts',id=name,new_id=renamed)])
        self.assertIn(renamed,marked());self.assertNotIn(name,marked())
        save([dict(action='delete',table='scripts',id=renamed)])
        self.assertNotIn(renamed,marked())
        _,raw,_,records=studio.table_root('scripts')
        native='Route3_EventScript_Calvin'
        studio.save_record('scripts',native,copy.deepcopy(records[native]),studio.revision(raw))
        self.assertIn(native,marked())

    def setUp(self):
        self.real=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        (self.root/'crates').symlink_to(self.real/'crates',target_is_directory=True)
        for table,(_,file,_) in studio.TABLES.items():
            if table=='map-settings':continue  # Optional native overrides are created only by an explicit save.
            dest=self.root/'assets'/file;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes((self.real/'assets'/file).read_bytes())
        for name in ('growth.json','tmhm_learnsets.json','move_anims.json','heal_locations.json'):(self.root/'assets'/name).write_bytes((self.real/'assets'/name).read_bytes())
        (self.root/'assets/bgm').mkdir();(self.root/'assets/bgm/index.json').write_bytes((self.real/'assets/bgm/index.json').read_bytes())
        shutil.copytree(self.real/'assets/summary',self.root/'assets/summary',dirs_exist_ok=True)
        shutil.copytree(self.real/'assets/pokemon_storage',self.root/'assets/pokemon_storage')
        shutil.copytree(self.real/'assets/font',self.root/'assets/font')
        shutil.copytree(self.real/'assets/text_window',self.root/'assets/text_window')
        shutil.copytree(self.real/'assets/trainer_card',self.root/'assets/trainer_card')
        shutil.copytree(self.real/'assets/party_menu',self.root/'assets/party_menu')
        shutil.copytree(self.real/'assets/battle_interface',self.root/'assets/battle_interface')
        (self.root/'assets/editor').mkdir(exist_ok=True);(self.root/'assets/editor/map-layouts.json').write_text('{"version":1,"maps":{}}')
        (self.root/'assets/editor/world-maps.json').write_bytes((self.real/'assets/editor/world-maps.json').read_bytes())
        (self.root/'assets/maps').mkdir(exist_ok=True);(self.root/'assets/maps/index.json').write_bytes((self.real/'assets/maps/index.json').read_bytes())
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def operations(self):
        trainer=authoring.record_template('trainers','TRAINER_YOUNGSTER_BEN','TRAINER_STUDIO_TEST');trainer['party']=[dict(level=5,species='PIDGEY',iv=0,moves=['TACKLE']),dict(level=7,species='RATTATA',iv=10,moves=[])]
        events=copy.deepcopy(authoring.snapshot()['events']['PalletTown']);npc=copy.deepcopy(events['objects'][0]);npc.update(local_id='STUDIO_TEST_NPC',graphics_id='OBJ_EVENT_GFX_BOY',x=9,y=9,script='Studio_Test_Script',flag='0');events['objects'].append(npc)
        return [dict(action='create',table='texts',id='Studio_Test_Text',value='Hello, trainer!$'),dict(action='create',table='trainers',id='TRAINER_STUDIO_TEST',value=trainer),dict(action='create',table='scripts',id='Studio_Test_Script',value=dict(gap=None,runnable=True,stmts={'Studio_Test_Script':[['lock',[]],['msgbox',['Studio_Test_Text']],['trainerbattle_single',['TRAINER_STUDIO_TEST','Studio_Test_Text','Studio_Test_Text']],['release',[]],['end',[]]]})),dict(action='put',table='events',id='PalletTown',value=events)]
    def preview(self,ops):return content.preview(dict(summary='create chapter',operations=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=ops)))]))
    def test_audio_projection_resolves_clones_for_choreography(self):
        ops=[dict(action='create',table='audio',id='AUDIO_TIMELINE_SOURCE',value=dict(name='Timeline sound',kind='sfx',rate=8000,samples=[0]*134)),dict(action='clone',table='audio',id='AUDIO_TIMELINE_COPY',template='AUDIO_TIMELINE_SOURCE')]
        record=authoring.projected_record('audio','AUDIO_TIMELINE_COPY',ops)['value']
        self.assertEqual(record['kind'],'sfx');self.assertEqual(len(record['samples']),134)
        self.assertFalse((self.root/'assets/editor/audio.json').exists())

    def test_movement_projection_resolves_clones_and_deletes_without_writing(self):
        path=self.root/'assets/movements.json';before=path.read_bytes()
        ops=[dict(action='create',table='movements',id='Studio_Timeline_Move',value=['walk_right','step_end']),dict(action='clone',table='movements',id='Studio_Timeline_Copy',template='Studio_Timeline_Move')]
        result=authoring.projected_record('movements','Studio_Timeline_Copy',ops)
        self.assertEqual(result['value'],['walk_right','step_end'])
        result['value'][0]='walk_left'
        self.assertEqual(authoring.projected_record('movements','Studio_Timeline_Copy',ops)['value'][0],'walk_right')
        ops.append(dict(action='delete',table='movements',id='Studio_Timeline_Copy'))
        with self.assertRaisesRegex(ValueError,'不存在'):authoring.projected_record('movements','Studio_Timeline_Copy',ops)
        self.assertEqual(path.read_bytes(),before)

    def test_engine_script_targets_are_entries_not_container_keys(self):
        schema=authoring.schema()
        self.assertIn('EventScript_FieldPoison',schema['script_targets'])
        self.assertNotIn('scripts',schema['script_targets'])
        state=authoring.snapshot()
        def script(target):
            return dict(gap=None,runnable=True,stmts={'Studio_Engine_Call':[['call',[target]],['end',[]]]})
        authoring.validate_script('Studio_Engine_Call',script('EventScript_FieldPoison'),state)
        with self.assertRaises(ValueError):authoring.validate_script('Studio_Engine_Call',script('scripts'),state)
        unsupported=next(k for k,v in state['tables']['scripts'].items() if not v['runnable'])
        with self.assertRaisesRegex(ValueError,'尚不能运行'):
            authoring.validate_script('Studio_Engine_Call',script(unsupported),state)

    def test_coordinate_sign_and_hidden_item_transaction(self):
        ops=self.operations();events=ops[-1]['value']
        events.setdefault('coord_events',[]).append(dict(type='trigger',x=8,y=9,elevation=3,var='VAR_STUDIO_VISIT',var_value='0',script='Studio_Test_Script'))
        events.setdefault('bg_events',[]).extend([
            dict(type='sign',x=7,y=9,script='Studio_Test_Script',text=None),
            dict(type='hidden_item',x=8,y=11,script='0',item='ITEM_STUDIO_HIDDEN',flag='FLAG_STUDIO_HIDDEN',quantity=2,underfoot=True),
        ])
        item=authoring.record_template('items','POTION','STUDIO_HIDDEN')
        ops.append(dict(action='create',table='items',id='STUDIO_HIDDEN',value=item))
        for group,index,key,value in [('coord_events',-1,'var','invalid'),('coord_events',-1,'var_value','65536'),('coord_events',-1,'script','0'),('coord_events',-1,'x',999),('bg_events',-2,'script',[]),('bg_events',-1,'item','ITEM_MISSING'),('bg_events',-1,'quantity',0),('bg_events',-1,'underfoot','yes'),('bg_events',-1,'flag','invalid'),('bg_events',-2,'player_facing_dir','diagonal')]:
            with self.subTest(group=group,key=key):
                invalid=copy.deepcopy(ops);invalid[3]['value'][group][index][key]=value
                with self.assertRaises(ValueError):self.preview(invalid)
        result=self.preview(ops);content.save_batch(result['drafts'])
        actual=authoring.snapshot()['events']['PalletTown']
        self.assertEqual(actual['coord_events'][-1],events['coord_events'][-1])
        self.assertEqual(actual['bg_events'][-2:],events['bg_events'][-2:])

    def test_story_state_catalog_references_and_safe_deletion(self):
        state=dict(kind='variable',label='任务阶段',description='0 未开始；1 已接取；2 已完成')
        flag=dict(kind='flag',label='取得奖励',description='防止重复领取')
        ops=self.operations()
        ops[2]['value']['stmts']['Studio_Test_Script'].insert(0,['setvar',['VAR_STUDIO_QUEST','1']])
        ops[2]['value']['stmts']['Studio_Test_Script'].insert(1,['setflag',['FLAG_STUDIO_REWARD']])
        ops += [dict(action='create',table='states',id='VAR_STUDIO_QUEST',value=state),dict(action='create',table='states',id='FLAG_STUDIO_REWARD',value=flag)]
        refs=authoring.reference_report('VAR_STUDIO_QUEST',ops)['references']
        self.assertTrue(any(r.get('table')=='scripts' and r.get('id')=='Studio_Test_Script' for r in refs))
        result=self.preview(ops);content.save_batch(result['drafts'])
        self.assertEqual(content.read_target('states','VAR_STUDIO_QUEST')['value'],state)
        catalog=authoring.schema()['state_options'];self.assertTrue(any(r['id']=='VAR_STUDIO_QUEST' and r['documented'] for r in catalog))
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.preview([dict(action='delete',table='states',id='VAR_STUDIO_QUEST')])
        for bad in [dict(state,kind='flag'),dict(state,label=''),dict(state,initial=7)]:
            with self.assertRaises(ValueError):self.preview([dict(action='put',table='states',id='VAR_STUDIO_QUEST',value=bad)])
        with self.assertRaises(ValueError):self.preview([dict(action='create',table='states',id='WRONG_PREFIX',value=state)])
        fresh=dict(action='create',table='states',id='VAR_STUDIO_UNUSED',value=state)
        content.save_batch(self.preview([fresh])['drafts'])
        content.save_batch(self.preview([dict(action='delete',table='states',id='VAR_STUDIO_UNUSED')])['drafts'])
        self.assertNotIn('VAR_STUDIO_UNUSED',authoring.snapshot()['tables']['states'])

    def test_state_rename_migrates_references_and_preserves_save_aliases(self):
        old='VAR_STUDIO_RENAME_QUEST';new='VAR_STUDIO_RENAMED_QUEST';last='VAR_STUDIO_FINAL_QUEST'
        ops=self.operations()
        ops[2]['value']['stmts']['Studio_Test_Script'].insert(0,['setvar',[old,'2']])
        ops[3]['value'].setdefault('coord_events',[]).append(dict(type='trigger',x=8,y=9,elevation=0,var=old,var_value='2',script='Studio_Test_Script'))
        ops.append(dict(action='create',table='states',id=old,value=dict(kind='variable',label='任务',description=old)))
        ops.append(dict(action='create',table='texts',id='Studio_State_Prose',value=old))
        ops.append(dict(action='rename',table='states',id=old,new_id=new))
        before=authoring.snapshot()['revision'];plan=authoring.plan(ops,with_state=True)
        self.assertEqual(authoring.snapshot()['revision'],before)
        self.assertEqual(plan['state']['tables']['scripts']['Studio_Test_Script']['stmts']['Studio_Test_Script'][0][1][0],new)
        self.assertEqual(plan['state']['events']['PalletTown']['coord_events'][-1]['var'],new)
        self.assertEqual(plan['state']['tables']['texts']['Studio_State_Prose'],old)
        preview=self.preview(ops);before={f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')};real=Path.replace;counter=0
        def fail(path,target):
            nonlocal counter
            if path.suffix=='.authoring-tmp':
                counter+=1
                if counter==2:raise OSError('rename disk failure')
            return real(path,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaisesRegex(OSError,'rename disk failure'):content.save_batch(preview['drafts'])
        self.assertEqual({f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')},before)
        content.save_batch(preview['drafts'])
        content.save_batch(self.preview([dict(action='rename',table='states',id=new,new_id=last)])['drafts'])
        doc=json.loads((self.root/'assets/editor/story-state.json').read_text())
        self.assertEqual(doc['aliases'],{old:last,new:last})
        for invalid in [dict(action='create',table='states',id=old,value=doc['states'][last]),dict(action='delete',table='states',id=last),dict(action='rename',table='states',id=last,new_id='FLAG_STUDIO_CHANGED_KIND')]:
            with self.assertRaises(ValueError):self.preview([invalid])
        script=copy.deepcopy(authoring.snapshot()['tables']['scripts']['Studio_Test_Script']);script['stmts']['Studio_Test_Script'][0][1][0]=old
        with self.assertRaisesRegex(ValueError,'已重命名'):self.preview([dict(action='put',table='scripts',id='Studio_Test_Script',value=script)])

    def test_title_ui_scene_roundtrip_and_validation(self):
        import studio_ui
        scene=studio_ui.default();scene['enabled']=True;scene['layers'].insert(0,dict(kind='rect',x=4,y=4,width=232,height=60,color='#406080'))
        op=dict(action='put',table='ui_scenes',id='title',value=scene)
        preview=self.preview([op]);content.save_batch(preview['drafts'])
        self.assertEqual(content.read_target('ui_scenes','title')['value'],scene)
        for key,value in [('background','red'),('enabled',1),('layers',[dict(kind='text',x=230,y=0,text='TOO WIDE',color='#ffffff',scale=1,blink=0)]),('layers',[dict(kind='text',x=0,y=0,text='中文',color='#ffffff',scale=1,blink=0)]),('layers',[dict(kind='rect',x=0,y=0,width=241,height=20,color='#ffffff')])]:
            invalid=copy.deepcopy(scene);invalid[key]=value
            with self.assertRaises(ValueError):self.preview([dict(op,value=invalid)])
        scene['enabled']=False;content.save_batch(self.preview([dict(op,value=scene)])['drafts']);self.assertFalse(content.read_target('ui_scenes','title')['value']['enabled'])

    def test_title_images_share_assets_and_protect_references(self):
        import studio_ui
        bundle=dict(version=1,id='ui-art',name='Title art',palette=['#000000','#ff8800']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='logo',name='Logo',width=16,height=16,frames=[[0,1]*128,[1,0]*128],fps=6)])
        scene=studio_ui.default();scene['layers'].append(dict(kind='image',x=10,y=80,asset='ui-art',sprite='logo',frame=1,scale=2))
        op=dict(action='put',table='ui_scenes',id='title',value=scene)
        # Title first deliberately: references resolve in the final batch state.
        content.save_batch(self.preview([op,dict(action='create',table='assets',id='ui-art',value=bundle)])['drafts'])
        self.assertEqual(content.read_target('ui_scenes','title')['value'],scene)
        self.assertEqual(authoring.schema()['ui_images'][0]['frames'],2)
        for key,val in [('asset','missing'),('sprite','missing'),('frame',2),('frame',True),('scale',0),('x',230)]:
            invalid=copy.deepcopy(scene);invalid['layers'][-1][key]=val
            with self.assertRaises(ValueError):self.preview([dict(op,value=invalid)])
        removed=copy.deepcopy(bundle);removed['sprites']=[]
        with self.assertRaisesRegex(ValueError,'引用未知图片'):self.preview([dict(action='put',table='assets',id='ui-art',value=removed)])
        with self.assertRaisesRegex(ValueError,'引用未知图片'):studio_assets.save(self.root,removed,studio_assets.read(self.root,'ui-art')['revision'])
        resized=copy.deepcopy(bundle);resized['sprites'][0].update(height=64,frames=[[1]*1024]*2)
        with self.assertRaisesRegex(ValueError,'超出画布'):self.preview([dict(action='put',table='assets',id='ui-art',value=resized)])
        scene['layers'][-1].update(frame=0,animation=dict(frames=[1,0,1],ticks=2,delay=3,mode='ping_pong'))
        content.save_batch(self.preview([dict(op,value=scene)])['drafts'])
        self.assertEqual(content.read_target('ui_scenes','title')['value'],scene)
        for key,val in [('frames',[]),('frames',[2]),('frames',[True]),('frames',[0]*65),('ticks',0),('ticks',601),('delay',-1),('mode','random')]:
            invalid=copy.deepcopy(scene);invalid['layers'][-1]['animation'][key]=val
            with self.assertRaises(ValueError):self.preview([dict(op,value=invalid)])
        shrunk=copy.deepcopy(bundle);shrunk['sprites'][0]['frames']=shrunk['sprites'][0]['frames'][:1]
        with self.assertRaises(ValueError):self.preview([dict(action='put',table='assets',id='ui-art',value=shrunk)])
        with self.assertRaises(ValueError):studio_assets.save(self.root,shrunk,studio_assets.read(self.root,'ui-art')['revision'])
        # Replace the scene and asset together, even while scene is disabled.
        scene['layers'].pop();content.save_batch(self.preview([dict(op,value=scene),dict(action='put',table='assets',id='ui-art',value=removed)])['drafts'])
        self.assertEqual(studio_assets.read(self.root,'ui-art')['value']['sprites'],[])

    def test_dialogue_ui_styles_and_frame_reference_validation(self):
        import studio_ui
        self.assertFalse(content.read_target('ui_scenes','dialogue')['value']['enabled'])
        style=studio_ui.window_default();style.update(enabled=True,y=8,frame=dict(asset='dialog-art',sprite='frame',frame=0));style['palette'][1]='#203040'
        bundle=dict(version=1,id='dialog-art',name='Dialog frame',palette=['#000000','#ccaa44']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='frame',name='Frame',width=24,height=24,frames=[[1]*576],fps=6)])
        op=dict(action='put',table='ui_scenes',id='dialogue',value=style)
        content.save_batch(self.preview([op,dict(action='create',table='assets',id=bundle['id'],value=bundle)])['drafts'])
        self.assertEqual(content.read_target('ui_scenes','dialogue')['value'],style)
        self.assertFalse(content.read_target('ui_scenes','signpost')['value']['enabled'])
        for key,val in [('y',113),('y',True),('enabled',1),('palette',['#abcdef']),('palette',['oops']*16),('frame',dict(asset='missing',sprite='frame',frame=0)),('frame',dict(asset='dialog-art',sprite='frame',frame=1))]:
            invalid=copy.deepcopy(style);invalid[key]=val
            with self.assertRaises(ValueError):self.preview([dict(op,value=invalid)])
        resized=copy.deepcopy(bundle);resized['sprites'][0].update(width=16,frames=[[1]*384])
        with self.assertRaisesRegex(ValueError,'24×24'):studio_assets.save(self.root,resized,studio_assets.read(self.root,bundle['id'])['revision'])
        with self.assertRaisesRegex(ValueError,'24×24'):self.preview([dict(action='put',table='assets',id=bundle['id'],value=resized)])
        style['frame']=None;style['enabled']=False
        content.save_batch(self.preview([dict(op,value=style),dict(action='put',table='assets',id=bundle['id'],value=resized)])['drafts'])
        previews=studio_ui.window_previews(self.root)
        self.assertEqual(len(previews['dialogue']),240*48)
        self.assertEqual(previews['dialogue'][3*240+120],15)
        self.assertNotEqual(previews['dialogue'],previews['signpost'])
        compact=authoring.schema(preview=False)
        self.assertEqual(compact['ui_windows']['text_width'],208)
        self.assertEqual(compact['ui_font']['A']['width'],studio_ui.font(self.root)['A']['width'])
        self.assertNotIn('pixels',compact['ui_font']['A'])

    def test_battle_hud_layout_colors_and_validation(self):
        import studio_hud
        hud=content.read_target('ui_scenes','battle_hud')['value'];hud['enabled']=True
        hud['positions']['single_player']=dict(x=100,y=65);hud['colors']['#FFFFDE']='#183040'
        op=dict(action='put',table='ui_scenes',id='battle_hud',value=hud)
        content.save_batch(self.preview([op])['drafts'])
        self.assertEqual(content.read_target('ui_scenes','battle_hud')['value'],hud)
        for at in (dict(x=-1,y=65),dict(x=200,y=65),dict(x=100,y=100),dict(x=True,y=65)):
            invalid=copy.deepcopy(hud);invalid['positions']['single_player']=at
            with self.assertRaises(ValueError):self.preview([dict(op,value=invalid)])
        for colors in ({},dict(hud['colors'],unknown='#abcdef'),dict(hud['colors'],**{'#FFFFDE':'red'})):
            with self.assertRaises(ValueError):self.preview([dict(op,value=dict(hud,colors=colors))])
        options=studio_hud.schema(self.root,False);self.assertEqual(set(options['roles']),set(hud['positions']));self.assertNotIn('images',options)
        hud['enabled']=False;content.save_batch(self.preview([dict(op,value=hud)])['drafts']);self.assertFalse(content.read_target('ui_scenes','battle_hud')['value']['enabled'])

    def test_map_local_movement_transaction_preserves_scope_and_references(self):
        label='Studio_Local_Move';state=authoring.snapshot()
        names=['PalletTown','ViridianCity'];ops=[]
        for map_id,action in zip(names,['walk_left','walk_right']):
            original=state['tables']['map_movements'].get(map_id)
            value=copy.deepcopy(original or {});value[label]=[action,'step_end']
            ops.append(dict(action='put' if original is not None else 'create',table='map_movements',id=map_id,value=value))
        content.save_batch(self.preview(ops)['drafts'])
        for map_id,action in zip(names,['walk_left','walk_right']):
            self.assertEqual(content.read_target('map_movements',map_id)['value'][label],[action,'step_end'])
        self.assertNotIn(label,authoring.snapshot()['tables']['movements'])
        before=content.read_target('map_movements','PalletTown')['value']
        script='Studio_Local_Move_Caller'
        content.save_batch(self.preview([dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['applymovement',['VAR_LAST_TALKED',label]],['waitmovement',['0']],['end',[]]]}))])['drafts'])
        value=copy.deepcopy(before);del value[label]
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.preview([dict(action='put',table='map_movements',id='PalletTown',value=value)])
        invalid=copy.deepcopy(before);invalid[label]=['teleport','step_end']
        with self.assertRaises(ValueError):self.preview([dict(action='put',table='map_movements',id='PalletTown',value=invalid)])
        with self.assertRaisesRegex(ValueError,'存在的地图'):self.preview([dict(action='create',table='map_movements',id='Missing_Map',value={label:['step_end']})])
        self.assertEqual(content.read_target('map_movements','PalletTown')['value'],before)

    def test_extended_native_movements_save_through_ai_transaction(self):
        import studio_movements
        sequence=['nurse_joy_bow','walk_in_place_faster_down','jump_in_place_down_up',
                  'face_left_fast','player_run_right_slow','cut_tree','rock_smash_break','delay_0','step_end']
        label='Studio_Extended_Native_Movement'
        content.save_batch(self.preview([dict(action='create',table='movements',id=label,value=sequence)])['drafts'])
        self.assertEqual(content.read_target('movements',label)['value'],sequence)
        options=studio_movements.options();meta={v['id']:v for v in options}
        self.assertEqual(len(meta),len(options))
        self.assertEqual([meta[v]['frames'] for v in sequence],[48,4,16,0,8,56,64,0,0])
        self.assertEqual(sum(meta[v]['dx'] for v in sequence),1)
        self.assertEqual(sum(meta[v]['dy'] for v in sequence),0)
        for invalid in ['jump_in_place_down_diagonal','walk_in_place_faster_sideways','delay_256']:
            with self.assertRaises(ValueError):self.preview([dict(action='put',table='movements',id=label,value=[invalid,'step_end'])])

    def test_movement_sequences_and_script_references(self):
        ops=self.operations();label='Studio_Test_Movement'
        ops[2]['value']['stmts']['Studio_Test_Script'][1:1]=[['applymovement',['VAR_LAST_TALKED',label]],['waitmovement',['0']]]
        sequence=['walk_right','delay_8','face_left','step_end']
        ops.append(dict(action='create',table='movements',id=label,value=sequence))
        content.save_batch(self.preview(ops)['drafts'])
        self.assertEqual(content.read_target('movements',label)['value'],sequence)
        for invalid in [[],['walk_teleport','step_end'],['step_end','walk_up'],['delay_256','step_end'],['walk_up'],['step_end']*1025]:
            with self.assertRaises(ValueError):self.preview([dict(action='put',table='movements',id=label,value=invalid)])
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.preview([dict(action='delete',table='movements',id=label)])
        script=copy.deepcopy(authoring.snapshot()['tables']['scripts']['Studio_Test_Script']);script['stmts']['Studio_Test_Script'][1][1][1]='MISSING_MOVEMENT'
        with self.assertRaisesRegex(ValueError,'移动序列'):self.preview([dict(action='put',table='scripts',id='Studio_Test_Script',value=script)])
        copied='Studio_Test_Movement_Copy';content.save_batch(self.preview([dict(action='clone',table='movements',id=copied,template=label)])['drafts'])
        self.assertEqual(content.read_target('movements',copied)['value'],sequence)
        content.save_batch(self.preview([dict(action='delete',table='movements',id=copied)])['drafts'])
        native=next(iter(json.loads((self.root/'assets/movements.json').read_text())['maps'].values()))
        collision=next(iter(native))
        with self.assertRaises(ValueError):self.preview([dict(action='create',table='movements',id=collision,value=sequence)])

    def test_narrative_rename_updates_typed_refs_and_keeps_local_scope(self):
        ops=self.operations();old='Studio_Test_Script';new='Studio_Renamed_Script';text='Studio_Renamed_Text'
        other=dict(gap=None,runnable=True,stmts={'Studio_Caller':[['call',[old]],['end',[]]]})
        shadow=dict(gap=None,runnable=True,stmts={'Studio_Shadow':[['call',[old]],['end',[]]],old:[['return',[]]]})
        ops.extend([dict(action='create',table='scripts',id='Studio_Caller',value=other),dict(action='create',table='scripts',id='Studio_Shadow',value=shadow),dict(action='create',table='texts',id='Studio_Literal',value=old)])
        ops[2]['value']['stmts'][old].insert(0,['goto_if_set',['FLAG_STUDIO_LOOP',old]])
        ops.extend([dict(action='rename',table='texts',id='Studio_Test_Text',new_id=text),dict(action='rename',table='scripts',id=old,new_id=new)])
        projected=authoring.projected_record('scripts',new,ops)['value']
        self.assertNotIn(old,projected['stmts']);self.assertIn(new,projected['stmts'])
        self.assertEqual(projected['stmts'][new][0][1][-1],new)
        self.assertEqual(projected['stmts'][new][2][1][0],text)
        before=authoring.snapshot()['revision'];preview=self.preview(ops);self.assertEqual(authoring.snapshot()['revision'],before)
        content.save_batch(preview['drafts']);state=authoring.snapshot()
        self.assertEqual(state['tables']['scripts']['Studio_Caller']['stmts']['Studio_Caller'][0][1],[new])
        self.assertEqual(state['tables']['scripts']['Studio_Shadow']['stmts']['Studio_Shadow'][0][1],[old])
        self.assertEqual(state['tables']['texts']['Studio_Literal'],old)
        self.assertEqual(state['events']['PalletTown']['objects'][-1]['script'],new)
        self.assertNotIn('Studio_Test_Text',state['tables']['texts']);self.assertNotIn(old,state['tables']['scripts'])

    def test_narrative_rename_rejects_external_and_shadowing_and_rolls_back(self):
        ops=self.operations();content.save_batch(self.preview(ops)['drafts'])
        rename=dict(action='rename',table='scripts',id='Studio_Test_Script',new_id='Studio_Renamed_Script')
        source=self.root/'assets/extra-rename-reference.json';source.write_text(json.dumps({'script':'Studio_Test_Script'}))
        with self.assertRaisesRegex(ValueError,'不支持迁移'):self.preview([rename])
        source.unlink()
        caller=dict(gap=None,runnable=True,stmts={'Studio_Collision':[['call',['Studio_Test_Script']],['end',[]]],'Studio_Renamed_Script':[['return',[]]]})
        with self.assertRaisesRegex(ValueError,'局部分支冲突'):self.preview([dict(action='create',table='scripts',id='Studio_Collision',value=caller),rename])
        before={f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')};preview=self.preview([rename]);real=Path.replace;count=0
        def fail(path,target):
            nonlocal count
            if path.suffix=='.authoring-tmp':
                count+=1
                if count==2:raise OSError('rename failure')
            return real(path,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaisesRegex(OSError,'rename failure'):content.save_batch(preview['drafts'])
        self.assertEqual({f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')},before)

    def test_state_rename_updates_npc_hide_flag(self):
        ops=self.operations();old='FLAG_STUDIO_RENAME_HIDE';new='FLAG_STUDIO_RENAMED_HIDE'
        ops[3]['value']['objects'][-1]['flag']=old
        ops[2]['value']['stmts']['Studio_Test_Script'].insert(0,['setflag',[old]])
        ops.extend([dict(action='create',table='states',id=old,value=dict(kind='flag',label='隐藏',description='')),dict(action='rename',table='states',id=old,new_id=new)])
        content.save_batch(self.preview(ops)['drafts']);state=authoring.snapshot()
        self.assertEqual(state['events']['PalletTown']['objects'][-1]['flag'],new)
        self.assertEqual(state['tables']['scripts']['Studio_Test_Script']['stmts']['Studio_Test_Script'][0][1],[new])

    def test_state_rename_rejects_native_and_special_states(self):
        for old,new in [('FLAG_SYS_B_DASH','FLAG_STUDIO_RUN'),('VAR_TEMP_1','VAR_TEMP_STUDIO')]:
            kind='flag' if old.startswith('FLAG_') else 'variable'
            ops=[dict(action='create',table='states',id=old,value=dict(kind=kind,label='native',description='')),dict(action='rename',table='states',id=old,new_id=new)]
            with self.assertRaises(ValueError):self.preview(ops)

    def test_shop_stock_and_script_share_new_item_transaction(self):
        ops=self.operations();events=ops[3]['value']
        events['marts']={'Studio_Shop_Items':['STUDIO_SHOP_TONIC','POTION']};events['mart']=['STUDIO_SHOP_TONIC']
        ops[2]['value']['stmts']['Studio_Test_Script'].insert(1,['pokemart',['Studio_Shop_Items']])
        item=authoring.record_template('items','POTION','STUDIO_SHOP_TONIC');item['price']=137
        ops.append(dict(action='create',table='items',id='STUDIO_SHOP_TONIC',value=item))
        invalid=copy.deepcopy(ops);invalid[3]['value']['marts']=None
        with self.assertRaisesRegex(ValueError,'商店商品表需要对象'):self.preview(invalid)
        for stock in [['MISSING_ITEM'],['POTION','POTION'],[{}]]:
            invalid=copy.deepcopy(ops);invalid[3]['value']['marts']['Studio_Shop_Items']=stock
            with self.assertRaises(ValueError):self.preview(invalid)
        bad=copy.deepcopy(ops);bad[2]['value']['stmts']['Studio_Test_Script'][1][1]=['Missing_Shop']
        with self.assertRaisesRegex(ValueError,'商品表不存在'):self.preview(bad)
        # A helper can only open stock that exists in the caller's map.
        wrong=copy.deepcopy(ops)
        foreign=next(label for name,event in authoring.snapshot()['events'].items() if name!='PalletTown' for label in event.get('marts',{}))
        wrong[2]['value']['stmts']['Studio_Test_Script'][1]=['call',['Studio_Shop_Helper']]
        wrong.append(dict(action='create',table='scripts',id='Studio_Shop_Helper',value=dict(gap=None,runnable=True,stmts={'Studio_Shop_Helper':[['pokemart',[foreign]],['return',[]]]})))
        with self.assertRaisesRegex(ValueError,'不在当前地图'):self.preview(wrong)
        content.save_batch(self.preview(ops)['drafts'])
        actual=authoring.snapshot()['events']['PalletTown'];self.assertEqual(actual['marts']['Studio_Shop_Items'],['STUDIO_SHOP_TONIC','POTION'])
        del actual['marts']['Studio_Shop_Items']
        with self.assertRaisesRegex(ValueError,'商品表仍被脚本引用'):self.preview([dict(action='put',table='events',id='PalletTown',value=actual)])

    def test_healing_location_and_script_transaction(self):
        ops=self.operations();point=dict(map='PalletTown',x=8,y=9,center='PalletTown',respawn=[8,10],healer='STUDIO_TEST_NPC',recovery_script='Studio_Test_Script')
        ops += [dict(action='create',table='heal_locations',id='STUDIO_CAMP',value=point)]
        ops[2]['value']['stmts']['Studio_Test_Script'].insert(0,['setrespawn',['HEAL_LOCATION_STUDIO_CAMP']])
        for key,value in [('respawn',[999,0]),('center','MISSING_MAP'),('healer','UNKNOWN_NPC'),('recovery_script','Missing_Script')]:
            bad=copy.deepcopy(ops);bad[-1]['value'][key]=value
            with self.assertRaises(ValueError):self.preview(bad)
        bad=copy.deepcopy(ops);bad[-1]['id']='HEAL_LOCATION_STUDIO_CAMP'
        bad[2]['value']['stmts']['Studio_Test_Script'][0][1]=['HEAL_LOCATION_HEAL_LOCATION_STUDIO_CAMP']
        with self.assertRaisesRegex(ValueError,'填写后缀'):self.preview(bad)
        content.save_batch(self.preview(ops)['drafts'])
        self.assertEqual(content.read_target('heal_locations','STUDIO_CAMP')['value'],point)
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.preview([dict(action='delete',table='heal_locations',id='STUDIO_CAMP')])
        events=authoring.snapshot()['events']['PalletTown'];events['objects']=[o for o in events['objects'] if o.get('local_id')!='STUDIO_TEST_NPC']
        with self.assertRaisesRegex(ValueError,'治疗者不在目标地图'):self.preview([dict(action='put',table='events',id='PalletTown',value=events)])

    def test_start_profiles_validate_position_and_bind_heal_point(self):
        point=dict(enabled=True,map='PalletTown',x=8,y=9,facing='left',heal_location='STUDIO_START_CAMP')
        heal=dict(map='PalletTown',x=8,y=9,center='PalletTown',respawn=[8,10],healer=None,recovery_script='')
        ops=[dict(action='put',table='starts',id='firered',value=point),dict(action='create',table='heal_locations',id='STUDIO_START_CAMP',value=heal)]
        for key,value in [('x',999),('x',True),('facing','diagonal'),('map','MISSING'),('heal_location','MISSING'),('enabled',1)]:
            bad=copy.deepcopy(ops);bad[0]['value'][key]=value
            with self.assertRaises(ValueError):self.preview(bad)
        bad=copy.deepcopy(ops);bad[0]['value'].update(x=13,y=17)
        with self.assertRaises(ValueError):self.preview(bad)
        bad=copy.deepcopy(ops);bad[0]['value'].update(x=0,y=0)
        with self.assertRaises(ValueError):self.preview(bad)
        bad=copy.deepcopy(ops);bad[0]['id']='johto'
        with self.assertRaisesRegex(ValueError,'城都地图'):self.preview(bad)
        content.save_batch(self.preview(ops)['drafts'])
        self.assertEqual(content.read_target('starts','firered')['value'],point)
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.preview([dict(action='delete',table='heal_locations',id='STUDIO_START_CAMP')])
        with self.assertRaises(ValueError):self.preview([dict(action='delete',table='starts',id='firered')])

    def test_player_atlas_binds_same_batch_map_and_protects_flight_ids(self):
        atlas=content.read_target('world_maps','atlas');value=copy.deepcopy(atlas['value'])
        value['regions'][0]['locations'].append(dict(id='STUDIO_ATLAS_PLACE',name='New village',x=1,y=1,width=1,height=1,kind='city',maps=['Studio_Atlas_Map']))
        value['regions'][0]['locations'][-1]['fly']=dict(enabled=True,map='Studio_Atlas_Map',x=2,y=4,flag='FLAG_STUDIO_FLY')
        ops=[dict(action='put',table='world_maps',id='atlas',value=value,source_revision=atlas['source_revision']),dict(action='create',table='maps',id='Studio_Atlas_Map',value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))]
        for field,invalid in [('x',99),('flag','bad_flag'),('enabled',1),('map','MISSING')]:
            bad=copy.deepcopy(ops);bad[0]['value']['regions'][0]['locations'][-1]['fly'][field]=invalid
            with self.assertRaises(ValueError):self.preview(bad)
        bad=copy.deepcopy(ops);bad[0]['value']['regions'][0]['cells'][0]=99
        with self.assertRaises(ValueError):self.preview(bad)
        bad=copy.deepcopy(ops);bad[0]['value']['regions'][0]['locations']=[l for l in bad[0]['value']['regions'][0]['locations'] if l['id']!='PALLET_TOWN']
        with self.assertRaisesRegex(ValueError,'飞行地点'):self.preview(bad)
        blocked=copy.deepcopy(ops);blocked[1]['value']['fill']=0x3C01
        with self.assertRaisesRegex(ValueError,'不可通行'):self.preview(blocked)
        npc=copy.deepcopy(self.operations()[-1]['value']['objects'][-1]);npc.update(x=2,y=4,script='0',text='')
        overlap=copy.deepcopy(ops)+[dict(action='put',table='events',id='Studio_Atlas_Map',value=dict(objects=[npc],warps=[],connections=[],coord_events=[],bg_events=[]))]
        with self.assertRaisesRegex(ValueError,'重叠'):self.preview(overlap)
        stale=copy.deepcopy(ops);stale[0]['source_revision']='old'
        with self.assertRaises(FileExistsError):self.preview(stale)
        content.save_batch(self.preview(ops)['drafts'])
        self.assertEqual(content.read_target('world_maps','atlas')['value'],value)
        self.assertIn('Studio_Atlas_Map',studio.map_registry())

    def test_legacy_cave_source_and_content_share_atomic_save(self):
        import johto_editor_model as model,studio_caves
        name='Johto_Azalea_SlowpokeWell_B1F'
        source=studio_caves.legacy_path(self.root,name);source.parent.mkdir(parents=True,exist_ok=True)
        doc=model.default_cave_document();source.write_text(json.dumps(doc))
        changed=copy.deepcopy(doc);changed['terrain'][7]=changed['terrain'][7][:14]+','+changed['terrain'][7][15:]
        self.assertEqual(model.diagnostics(changed),[])
        events=copy.deepcopy(authoring.snapshot()['events'][name]);events['objects'][-1]['script']='Studio_Well_Script'
        ops=[dict(action='put',table='maps',id=name,value=dict(width=20,height=18,source_document=changed)),dict(action='create',table='texts',id='Studio_Well_Text',value='A new cave.$'),dict(action='create',table='scripts',id='Studio_Well_Script',value=dict(gap=None,runnable=True,stmts={'Studio_Well_Script':[['msgbox',['Studio_Well_Text']],['end',[]]]})),dict(action='put',table='events',id=name,value=events)]
        ops[0]['source_revision']=studio.map_revision(studio.map_info(name))
        planned=self.preview(ops);before_source=source.read_bytes();before_layout=(self.root/'assets/editor/map-layouts.json').read_bytes()
        replace=Path.replace
        def fail_source(path,dest):
            if Path(dest)==source:raise OSError('test interrupted source save')
            return replace(path,dest)
        with patch.object(Path,'replace',fail_source),self.assertRaises(OSError):content.save_batch(planned['drafts'])
        self.assertEqual(source.read_bytes(),before_source);self.assertEqual((self.root/'assets/editor/map-layouts.json').read_bytes(),before_layout)
        self.assertNotIn('Studio_Well_Text',authoring.snapshot()['tables']['texts'])
        content.save_batch(planned['drafts'])
        saved=studio.read_map(name);self.assertEqual(saved['authoring']['document'],changed)
        self.assertEqual(json.loads(source.read_text()),changed)
        self.assertEqual(saved['events']['objects'][-1]['script'],'Studio_Well_Script')
        record=studio.read_record('events',name)
        studio.save_record('events',name,record['value'],record['revision'])
        self.assertEqual(studio.read_map(name)['authoring']['document'],changed)
        self.assertIn('cave_assets',json.loads((self.root/'assets/editor/map-layouts.json').read_text())['maps'][name])
        with self.assertRaisesRegex(FileExistsError,'地图源版本'):authoring.plan(ops)

        # Legacy editor also updates the compiled overlay, rather than leaving stale graphics.
        with patch.object(model,'ROOT',self.root):
            current,revision=model.read_document('slowpoke-well');current['terrain'][7]=current['terrain'][7][:14]+';'+current['terrain'][7][15:]
            model.save_document(current,revision)
            self.assertEqual(studio.read_map(name)['authoring']['document'],current)
        stale=authoring.read()['revision'];source.write_text(json.dumps(changed))
        with self.assertRaises(FileExistsError):authoring.save(dict(operations=[dict(action='put',table='maps',id=name,value=dict(width=20,height=18,source_document=changed))]),stale)

    def test_generic_cave_atomic_source_events_and_resize(self):
        import johto_editor_model as model
        doc=model.new_cave_document('Studio_Cave_Test',12,10);doc['terrain'][0]='#'*12
        doc['terrain'][2]='L'+'.'*11
        npc=copy.deepcopy(authoring.snapshot()['events']['PalletTown']['objects'][0]);npc.update(x=3,y=3)
        events=dict(objects=[npc],warps=[],coord_events=[],bg_events=[],connections=[])
        ops=[dict(action='put',table='events',id=doc['id'],value=events),dict(action='create',table='maps',id=doc['id'],value=dict(template_map='MtMoon_1F',width=12,height=10,fill=12289,source_document=doc))]
        preview=authoring.preview_map(ops,doc['id']);self.assertEqual(preview['authoring']['document'],doc)
        self.assertNotIn(doc['id'],studio.map_registry())
        content.save_batch(self.preview(ops)['drafts'])
        saved=studio.read_map(doc['id']);self.assertEqual(saved['authoring']['document'],doc)
        self.assertEqual(saved['blocks'][0]&0xC00,0xC00);self.assertEqual(saved['blocks'][24]&0xC00,0)
        self.assertEqual(saved['atlas'],preview['atlas'])
        proposal=dict(summary='Resize generic cave',operations=[dict(tool='cave.resize',target=doc['id'],args_json=json.dumps(dict(width=15,height=12)))])
        ai=content.preview(proposal);self.assertEqual(ai['drafts'][0]['value']['source_document']['width'],15)
        ai_project=dict(table='project',id='content',value=dict(operations=[dict(action='create',table='texts',id='Studio_Cave_Text',value='Cave!$')]),revision=authoring.read()['revision'])
        content.save_batch(ai['drafts']+[ai_project]);self.assertEqual(studio.read_map(doc['id'])['width'],15)

        bad=copy.deepcopy(events);bad['objects'][0]['y']=0
        with self.assertRaisesRegex(ValueError,'可通行'):self.preview([dict(action='put',table='events',id=doc['id'],value=bad)])
        resized=model.new_cave_document(doc['id'],16,13)
        value=dict(width=16,height=13,source_document=resized)
        source=content.read_target('maps',doc['id']);studio.save_map(doc['id'],[],source['revision'],16,13,source_document=resized)
        self.assertEqual(studio.read_map(doc['id'])['width'],16)
        paint=content.preview(dict(summary='Paint cave',operations=[dict(tool='cave.paint',target=doc['id'],args_json=json.dumps(dict(material='#',points=[[7,5]])))]))
        self.assertEqual(paint['drafts'][0]['value']['source_document']['terrain'][5][7],'#')
        content.save_batch(paint['drafts']);self.assertEqual(studio.read_map(doc['id'])['blocks'][5*16+7]&0xC00,0xC00)

        small=model.new_cave_document(doc['id'],2,2)
        with self.assertRaisesRegex(ValueError,'裁掉'):self.preview([dict(action='put',table='maps',id=doc['id'],value=dict(width=2,height=2,source_document=small))])
        self.assertEqual(studio.read_map(doc['id'])['width'],16)
        with self.assertRaisesRegex(ValueError,'保留源文档'):self.preview([dict(action='put',table='maps',id=doc['id'],value=dict(width=16,height=13,blocks=[12289]*208))])

    def test_map_properties_roundtrip_and_strict_types(self):
        value=dict(music=None,map_type='MAP_TYPE_UNDERGROUND',battle_scene='MAP_BATTLE_SCENE_GYM',allow_running=False,allow_cycling=True,weather='WEATHER_RAIN',battle_weather='field')
        ops=[dict(action='put',table='map_settings',id='Studio_Properties_Map',value=value),dict(action='create',table='maps',id='Studio_Properties_Map',value=dict(template_map='PalletTown',width=8,height=8,fill=12289))]
        content.save_batch(self.preview(ops)['drafts'])
        self.assertEqual(content.read_target('map_settings','Studio_Properties_Map')['value'],value)
        for key,bad in [('battle_weather','snow'),('battle_weather',True),('weather','WEATHER_INVALID'),('weather',3),('weather',{}),('map_type','INVALID'),('battle_scene','INVALID'),('allow_running',0),('allow_cycling','false')]:
            with self.subTest(key=key),self.assertRaises(ValueError):self.preview([dict(action='put',table='map_settings',id='Studio_Properties_Map',value={**value,key:bad})])
        reset={key:None for key in value}
        content.save_batch(self.preview([dict(action='put',table='map_settings',id='Studio_Properties_Map',value=reset)])['drafts'])
        self.assertEqual(content.read_target('map_settings','Studio_Properties_Map')['value'],reset)
        self.preview([dict(action='put',table='map_settings',id='PalletTown',value=dict(allow_running=False))])

    def test_map_music_settings_same_batch_and_reference_protection(self):
        audio=dict(name='Map theme',kind='bgm',rate=8000,channels=1,samples=[1000]*80,loop_start=10,loop_end=80,volume=90)
        ops=[dict(action='put',table='map_settings',id='Studio_Music_Map',value=dict(music='AUDIO_TRANSACTION_MAP_THEME')),dict(action='create',table='maps',id='Studio_Music_Map',value=dict(template_map='PalletTown',width=8,height=8,fill=12289)),dict(action='create',table='audio',id='AUDIO_TRANSACTION_MAP_THEME',value=audio)]
        result=self.preview(ops);self.preview(list(reversed(ops)));content.save_batch(result['drafts'])
        self.assertEqual(content.read_target('map_settings','Studio_Music_Map')['value'],dict(music='AUDIO_TRANSACTION_MAP_THEME'))
        self.assertEqual(content.read_target('map_settings','PalletTown')['value'],dict(music=None))
        for value in [dict(music='AUDIO_MISSING'),dict(music='SE_SELECT'),dict(music=1),dict(music=None,extra=True)]:
            with self.subTest(value=value),self.assertRaises(ValueError):self.preview([dict(action='put',table='map_settings',id='PalletTown',value=value)])
        with self.assertRaisesRegex(ValueError,'未知地图'):self.preview([dict(action='put',table='map_settings',id='MissingMap',value=dict(music=None))])
        with self.assertRaisesRegex(ValueError,'引用'):self.preview([dict(action='delete',table='audio',id='AUDIO_TRANSACTION_MAP_THEME')])
        with self.assertRaisesRegex(ValueError,'引用'):self.preview([dict(action='put',table='audio',id='AUDIO_TRANSACTION_MAP_THEME',value=dict(name='wrong',kind='sfx',rate=8000,samples=[0]))])
        cleared=self.preview([dict(action='delete',table='audio',id='AUDIO_TRANSACTION_MAP_THEME'),dict(action='put',table='map_settings',id='Studio_Music_Map',value=dict(music=None))]);content.save_batch(cleared['drafts'])
        self.assertNotIn('AUDIO_TRANSACTION_MAP_THEME',authoring.snapshot()['tables']['audio'])
        for music in ('MUS_NONE','MUS_PALLET'):
            content.save_batch(self.preview([dict(action='put',table='map_settings',id='PalletTown',value=dict(music=music))])['drafts'])
            self.assertEqual(content.read_target('map_settings','PalletTown')['value']['music'],music)

    def test_bgm_import_loop_validation_and_script_references(self):
        import base64,io,struct,wave,studio_audio
        out=io.BytesIO()
        with wave.open(out,'wb') as wav:
            wav.setnchannels(2);wav.setsampwidth(2);wav.setframerate(8000)
            wav.writeframes(struct.pack('<hhhhhh',1000,-1000,2000,-2000,3000,-3000))
        audio=studio_audio.import_wav(base64.b64encode(out.getvalue()).decode(),'Loop theme','bgm')
        self.assertEqual(audio['samples'],[1000,-1000,2000,-2000,3000,-3000])
        self.assertEqual((audio['channels'],audio['loop_start'],audio['loop_end']),(2,0,3))
        audio.update(loop_start=1,loop_end=2,volume=64)
        for key,value in [('loop_start',2),('loop_start',-1),('loop_end',4),('volume',128),('channels',True),('loop_end',1.5)]:
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):studio_audio.validate('AUDIO_THEME',dict(audio,**{key:value}))
        script=dict(gap=None,runnable=True,stmts={'Studio_Music_Test':[['playbgm',['AUDIO_THEME','0']],['savebgm',['AUDIO_THEME']],['end',[]]]})
        ops=[dict(action='create',table='scripts',id='Studio_Music_Test',value=script),dict(action='create',table='audio',id='AUDIO_THEME',value=audio)]
        result=self.preview(ops);self.preview(list(reversed(ops)));content.save_batch(result['drafts'])
        self.assertEqual(content.read_target('audio','AUDIO_THEME')['value'],audio)
        with self.assertRaisesRegex(ValueError,'引用'):self.preview([dict(action='delete',table='audio',id='AUDIO_THEME')])
        with self.assertRaisesRegex(ValueError,'引用'):self.preview([dict(action='put',table='audio',id='AUDIO_THEME',value=dict(name='wrong kind',kind='sfx',rate=8000,samples=[0]))])
        bad=dict(gap=None,runnable=True,stmts={'Studio_Missing_Music':[['playbgm',['AUDIO_MISSING','0']],['end',[]]]})
        with self.assertRaisesRegex(ValueError,'bgm'):self.preview([dict(action='create',table='scripts',id='Studio_Missing_Music',value=bad)])
        long_audio=dict(audio,channels=1,samples=[0]*88000,loop_start=100,loop_end=88000)
        studio_audio.validate('AUDIO_LONG_MUSIC',long_audio)
        with self.assertRaises(ValueError):studio_audio.validate('AUDIO_TOO_LONG',dict(long_audio,samples=[0]*960001))

    def test_sfx_script_binding_and_kind_changes_are_checked(self):
        audio=dict(name='Door chime',kind='sfx',rate=32000,samples=[-1000,0,1000])
        script=dict(gap=None,runnable=True,stmts={'Studio_Sound_Test':[['playse',['AUDIO_CHIME']],['waitse',[]],['end',[]]]})
        ops=[dict(action='create',table='scripts',id='Studio_Sound_Test',value=script),dict(action='create',table='audio',id='AUDIO_CHIME',value=audio)]
        self.preview(list(reversed(ops)))
        bad=copy.deepcopy(ops);bad[1]['value']['kind']='cry'
        with self.assertRaises(ValueError):self.preview(bad)
        content.save_batch(self.preview(ops)['drafts'])
        with self.assertRaisesRegex(ValueError,'引用'):self.preview([dict(action='put',table='audio',id='AUDIO_CHIME',value=dict(audio,kind='cry'))])
        with self.assertRaisesRegex(ValueError,'引用'):self.preview([dict(action='delete',table='audio',id='AUDIO_CHIME')])
        with self.assertRaisesRegex(ValueError,'sfx'):self.preview([dict(action='create',table='scripts',id='Studio_Missing_Sound',value=dict(gap=None,runnable=True,stmts={'Studio_Missing_Sound':[['playse',['AUDIO_MISSING']],['end',[]]]}))])
        content.save_batch(self.preview([dict(action='delete',table='scripts',id='Studio_Sound_Test'),dict(action='delete',table='audio',id='AUDIO_CHIME')])['drafts'])
        self.assertNotIn('AUDIO_CHIME',authoring.snapshot()['tables']['audio'])

    def test_custom_cry_import_binding_and_reference_protection(self):
        import base64,io,struct,wave,studio_audio
        out=io.BytesIO()
        with wave.open(out,'wb') as wav:
            wav.setnchannels(2);wav.setsampwidth(2);wav.setframerate(22050)
            wav.writeframes(struct.pack('<hhhh',-32768,0,32767,1))
        audio=studio_audio.import_wav(base64.b64encode(out.getvalue()).decode(),'Test cry')
        self.assertEqual(audio['samples'],[-16384,16384])
        mon=authoring.record_template('pokemon','PIDGEY','STUDIO_CRY_BIRD');mon['cry_source']='AUDIO_TEST_CRY'
        ops=[dict(action='create',table='pokemon',id='STUDIO_CRY_BIRD',value=mon),dict(action='create',table='audio',id='AUDIO_TEST_CRY',value=audio)]
        for field,value in [('rate',7999),('samples',[]),('samples',[32768]),('samples',[True]),('kind','music')]:
            bad=copy.deepcopy(ops);bad[1]['value'][field]=value
            with self.assertRaises(ValueError):self.preview(bad)
        self.preview(list(reversed(ops)))
        result=self.preview(ops);content.save_batch(result['drafts'])
        self.assertEqual(content.read_target('audio','AUDIO_TEST_CRY')['value'],audio)
        self.assertEqual(content.read_target('pokemon','STUDIO_CRY_BIRD')['value']['cry_source'],'AUDIO_TEST_CRY')
        with self.assertRaisesRegex(ValueError,'引用'):self.preview([dict(action='delete',table='audio',id='AUDIO_TEST_CRY')])
        mon['cry_source']='PIDGEY'
        result=self.preview([dict(action='delete',table='audio',id='AUDIO_TEST_CRY'),dict(action='put',table='pokemon',id='STUDIO_CRY_BIRD',value=mon)])
        content.save_batch(result['drafts']);self.assertNotIn('AUDIO_TEST_CRY',authoring.snapshot()['tables']['audio'])
        with self.assertRaises(ValueError):studio_audio.import_wav('not a wav','bad')

    def test_region_layout_and_new_map_are_atomic_and_revision_checked(self):
        layout=content.read_target('regions','layout')['value']
        layout['regions'][0]['positions']['Studio_Region_Map']=dict(x=777,y=444)
        ops=[dict(action='put',table='regions',id='layout',value=layout),dict(action='create',table='maps',id='Studio_Region_Map',value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))]
        rendered=authoring.preview_regions(ops)
        self.assertEqual(rendered['value']['regions'][0]['positions']['Studio_Region_Map'],dict(x=777,y=444))
        node=next(n for n in rendered['nodes'] if n['id']=='Studio_Region_Map')
        self.assertEqual((node['width'],node['height']),(8,8));self.assertTrue(node['preview_image'].startswith('data:image/png;base64,'))
        self.assertNotIn('Studio_Region_Map',studio.map_registry())
        self.assertEqual(rendered['source_revision'],content.read_target('regions','layout')['source_revision'])
        bad=copy.deepcopy(ops);bad[0]['value']['regions'][0]['positions'].pop('PalletTown')
        with self.assertRaisesRegex(ValueError,'区域归属'):self.preview(bad)
        stale=copy.deepcopy(ops);stale[0]['source_revision']='stale-region'
        with self.assertRaises(FileExistsError):self.preview(stale)
        preview=self.preview(ops);before=(self.root/'assets/editor/map-layouts.json').read_bytes();real=Path.replace;counter=0
        def fail(path,target):
            nonlocal counter
            if path.suffix=='.authoring-tmp':
                counter+=1
                if counter==2:raise OSError('region disk failure')
            return real(path,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaisesRegex(OSError,'disk failure'):content.save_batch(preview['drafts'])
        self.assertFalse((self.root/'assets/editor/regions.json').exists());self.assertEqual((self.root/'assets/editor/map-layouts.json').read_bytes(),before)
        content.save_batch(preview['drafts'])
        self.assertEqual(content.read_target('regions','layout')['value']['regions'][0]['positions']['Studio_Region_Map'],dict(x=777,y=444))
        op=dict(action='put',table='regions',id='layout',value=content.read_target('regions','layout')['value']);preview=self.preview([op])
        path=self.root/'assets/editor/regions.json';path.write_text(path.read_text()+'\n')
        with self.assertRaises(FileExistsError):content.save_batch(preview['drafts'])

    def test_new_maps_connect_and_pair_warps_in_same_batch(self):
        ops=[]
        for name,target,direction in [('Studio_Link_A','Studio_Link_B','right'),('Studio_Link_B','Studio_Link_A','left')]:
            events=dict(objects=[],coord_events=[],bg_events=[],connections=[dict(direction=direction,offset=-3 if direction=='right' else 3,map_name=target)],warps=[dict(x=1,y=1,elevation=0,dest_map_name=target,dest_warp_id=0)])
            ops += [dict(action='put',table='events',id=name,value=events),dict(action='create',table='maps',id=name,value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))]
        for replacement in ([dict(direction='right',offset=8,map_name='Studio_Link_B')],[dict(direction='right',offset=0,map_name='MISSING')],[dict(direction='sideways',offset=0,map_name='Studio_Link_B')],None):
            bad=copy.deepcopy(ops);bad[0]['value']['connections']=replacement
            with self.assertRaises(ValueError):self.preview(bad)
        content.save_batch(self.preview(ops)['drafts'])
        self.assertEqual(content.read_target('events','Studio_Link_A')['value']['connections'][0]['map_name'],'Studio_Link_B')
        # Changing an endpoint invalidates existing incoming links too.
        events=content.read_target('events','Studio_Link_B')['value'];events['connections']=[]
        content.save_batch(self.preview([dict(action='put',table='events',id='Studio_Link_B',value=events)])['drafts'])
        value=content.read_target('maps','Studio_Link_B')['value'];value.update(height=2,blocks=value['blocks'][:16])
        with self.assertRaisesRegex(ValueError,'边界没有重叠'):self.preview([dict(action='put',table='maps',id='Studio_Link_B',value=value)])

    def test_create_map_with_npc_script_and_start_in_one_batch(self):
        info=studio.map_info('PalletTown');base=studio.studio_layouts.effective(studio.ROOT,'PalletTown',info)
        fill=base['blocks'][9*base['width']+8]
        events=dict(objects=[],warps=[],coord_events=[],bg_events=[],connections=[])
        npc=copy.deepcopy(self.operations()[-1]['value']['objects'][-1]);npc.update(x=3,y=3,script='Studio_New_Map_Script');events['objects'].append(npc)
        ops=[dict(action='put',table='events',id='Studio_New_Map',value=events),
             dict(action='create',table='scripts',id='Studio_New_Map_Script',value=dict(gap=None,runnable=True,stmts={'Studio_New_Map_Script':[['setflag',['FLAG_STUDIO_NEW_MAP']],['end',[]]]})),
             dict(action='put',table='starts',id='firered',value=dict(enabled=True,map='Studio_New_Map',x=3,y=4,facing='up',heal_location=None)),
             dict(action='create',table='maps',id='Studio_New_Map',value=dict(template_map='PalletTown',width=8,height=8,fill=fill))]
        # A created map may carry authored geometry, validated with its final events.
        blocks=[fill]*64;blocks[0]=fill ^ 0x400
        ops[-1]['value']['blocks']=blocks
        for invalid in ([fill]*63, [65535]*64, [True]*64):
            bad=copy.deepcopy(ops);bad[-1]['value']['blocks']=invalid
            with self.assertRaises(ValueError):self.preview(bad)
            self.assertNotIn('Studio_New_Map',studio.map_registry())
        bad=copy.deepcopy(ops);bad[-1]['value']['blocks'][4*8+3]=fill | 0xC00
        with self.assertRaisesRegex(ValueError,'通行'):self.preview(bad)
        self.preview(list(reversed(ops)))
        result=self.preview(ops)
        self.assertNotIn('Studio_New_Map',studio.map_registry())
        content.save_batch(result['drafts'])
        self.assertIn('Studio_New_Map',studio.map_registry())
        layer=studio.studio_layouts.effective(studio.ROOT,'Studio_New_Map',studio.map_info('Studio_New_Map'))
        self.assertEqual((layer['width'],layer['height']),(8,8));self.assertEqual(layer['template_map'],'PalletTown');self.assertEqual(layer['blocks'],blocks)
        self.assertEqual(json.loads(layer['events_json'])['objects'][0]['script'],'Studio_New_Map_Script')
        with self.assertRaises((ValueError,FileExistsError)):self.preview([ops[-1]])

    def test_new_map_mounts_same_batch_asset_snapshot(self):
        bundle=dict(version=1,id='studio-floor',name='Floor',palette=['#000000','#ff0000']+['#ffffff']*14,
                    tiles=[dict(id='floor',name='Floor',pixels=[1]*64)],
                    metatiles=[dict(id='floor',name='Floor',tiles=[dict(tile='floor')]*4+[None]*4)],prefabs=[],sprites=[])
        value=dict(template_map='PalletTown',width=4,height=4,fill=0x3001,
                   blocks=[0x33ff]*16,custom_tilesets=[dict(asset=bundle['id'])])
        ops=[dict(action='create',table='maps',id='Studio_Painted',value=value),
             dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        self.preview(list(reversed(ops)))
        rendered=authoring.preview_map(ops,'Studio_Painted')
        self.assertEqual(rendered['blocks'],[0x33ff]*16)
        self.assertEqual(rendered['custom_start'],1023)
        self.assertTrue(rendered['atlas'].startswith('data:image/png;base64,'))
        bad=copy.deepcopy(ops);bad[0]['value']['custom_tilesets'][0]['asset']='missing'
        with self.assertRaisesRegex(ValueError,'未知素材集'):self.preview(bad)
        self.assertNotIn('Studio_Painted',studio.map_registry())
        self.assertFalse(studio_assets.path(self.root).exists())
        preview=self.preview(ops)
        before={f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')}
        replace=Path.replace;writes=0
        def fail(path,target):
            nonlocal writes
            if path.suffix=='.authoring-tmp':
                writes+=1
                if writes==2:raise OSError('simulated mounted-map save failure')
            return replace(path,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaises(OSError):content.save_batch(preview['drafts'])
        self.assertEqual({f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')},before)
        content.save_batch(preview['drafts'])
        layer=studio.studio_layouts.effective(studio.ROOT,'Studio_Painted',studio.map_info('Studio_Painted'))
        self.assertEqual(layer['blocks'],[0x33ff]*16)
        self.assertEqual(layer['custom_tilesets'][0]['tiles'],bundle['tiles'])
        self.assertEqual(len(layer['metatiles'][-1]['entries']),8)
        compiled=studio_assets.compile_mounts(studio.map_info('Studio_Painted'),[],layer['custom_tilesets'])
        self.assertEqual(layer['metatiles'][-1],compiled['metatiles'][-1])
        self.assertEqual(studio_assets.read(self.root,bundle['id'])['value']['tiles'],bundle['tiles'])

    def test_geometry_and_new_npc_script_share_atomic_transaction(self):
        info=studio.map_info('PalletTown');original=studio.studio_layouts.effective(studio.ROOT,'PalletTown',info)
        w,h=original['width'],original['height'];value=copy.deepcopy(original);value['width']=w+2
        value['blocks']=[cell for y in range(h) for cell in original['blocks'][y*w:(y+1)*w]+[original['blocks'][9*w+8]]*2]
        ops=self.operations();ops[-1]['value']['objects'][-1].update(x=w+1,y=9)
        geometry=dict(action='put',table='maps',id='PalletTown',value=value)
        # Expanded geometry resolves before events regardless of operation order.
        for batch in (ops+[geometry],[geometry]+ops):self.preview(batch)
        before=(self.root/'assets/editor/map-layouts.json').read_bytes()
        bad=copy.deepcopy(ops+[geometry]);bad[-1]['value']['blocks'][0]=65535
        with self.assertRaises(ValueError):self.preview(bad)
        self.assertEqual((self.root/'assets/editor/map-layouts.json').read_bytes(),before)
        proposal=dict(operations=[dict(tool='map.resize',target='PalletTown',args_json=json.dumps(dict(width=w+2,height=h,fill=original['blocks'][9*w+8]))),dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=ops)))])
        preview=content.preview(proposal)
        self.assertEqual(len(preview['drafts']),2)
        files={f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')};real=Path.replace;counter=0
        def fail(path,target):
            nonlocal counter
            if path.suffix=='.authoring-tmp':
                counter+=1
                if counter==2:raise OSError('mixed transaction disk failure')
            return real(path,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaisesRegex(OSError,'disk failure'):content.save_batch(preview['drafts'])
        for f,raw in files.items():self.assertEqual(f.read_bytes(),raw)
        content.save_batch(preview['drafts'])
        saved=studio.studio_layouts.effective(studio.ROOT,'PalletTown',info)
        self.assertEqual(saved['width'],w+2)
        events=json.loads(saved['events_json']);self.assertEqual(events['objects'][-1]['x'],w+1)
        self.assertEqual(events['objects'][-1]['script'],'Studio_Test_Script')
        self.assertIn('Studio_Test_Script',content.read_target('scripts','Studio_Test_Script')['value']['stmts'])
        # Shrinking without moving the event is rejected, keeping all content intact.
        with self.assertRaises(ValueError):self.preview([dict(action='put',table='maps',id='PalletTown',value=original)])

    def test_start_inventory_and_party_resolve_new_content(self):
        point=dict(enabled=False,map='PalletTown',x=8,y=9,facing='left',heal_location=None,
                   money=12345,party=[dict(species='STUDIO_START_BIRD',level=5,moves=['STUDIO_START_MOVE'],held_item='STUDIO_START_ITEM')],
                   bag=[dict(item='STUDIO_START_ITEM',quantity=3)])
        ops=[dict(action='put',table='starts',id='firered',value=point)]
        for table,template,id in [('pokemon','PIDGEY','STUDIO_START_BIRD'),('moves','EMBER','STUDIO_START_MOVE'),('items','POTION','STUDIO_START_ITEM')]:
            ops.append(dict(action='create',table=table,id=id,value=authoring.record_template(table,template,id)))
        for key,value in [('money',True),('money',1000000),('party',[dict(species=[],level=5)]),('party',[dict(species='PIDGEY',level=0)]),('party',[dict(species='PIDGEY',level=5,moves=['TACKLE','TACKLE'])]),('bag',[dict(item='POTION',quantity=0)]),('bag',[dict(item='POTION',quantity=1)]*2)]:
            bad=copy.deepcopy(ops);bad[0]['value'][key]=value
            with self.assertRaises(ValueError):self.preview(bad)
        content.save_batch(self.preview(ops)['drafts'])
        self.assertEqual(content.read_target('starts','firered')['value'],point)
        for value in (None,[]):
            updated=copy.deepcopy(point);updated.update(party=value,bag=value,money=0)
            content.save_batch(self.preview([dict(action='put',table='starts',id='firered',value=updated)])['drafts'])
            self.assertEqual(content.read_target('starts','firered')['value'],updated)

    def test_new_move_and_species_share_transaction_and_animation(self):
        old=copy.deepcopy(studio.table_root('moves')[3])
        move=authoring.record_template('moves','EMBER','STUDIO_FLAME');move['power']=65
        mon=authoring.record_template('pokemon','PIDGEY','STUDIO_FIREBIRD');mon['learnset']=[[1,'STUDIO_FLAME']]
        ops=[dict(action='create',table='pokemon',id='STUDIO_FIREBIRD',value=mon),dict(action='create',table='moves',id='STUDIO_FLAME',value=move)]
        p=self.preview(ops);content.save_batch(p['drafts'])
        rows=studio.table_root('moves')[3];self.assertEqual(rows[:-1],old);self.assertEqual(rows[-1]['power'],65)
        anim=json.loads((self.root/'assets/move_anims.json').read_text())
        self.assertEqual(anim['moves']['STUDIO_FLAME'],dict(id=len(old),entry=anim['moves']['EMBER']['entry']))
        self.assertIn('STUDIO_FLAME',anim['custom_moves']);self.assertNotIn('EMBER',anim['custom_moves'])
        for field,value,message in [('pp',0,'pp'),('type_id',99,'属性'),('effect','EFFECT_UNKNOWN','效果'),('animation_source','MISSING','动画')]:
            bad=copy.deepcopy(move);bad[field]=value
            with self.assertRaisesRegex(ValueError,message):self.preview([dict(action='put',table='moves',id='STUDIO_FLAME',value=bad)])
        clone_plan=authoring.plan([dict(action='clone',table='moves',id='STUDIO_FLAME_2',template='STUDIO_FLAME')],with_state=True)
        self.assertIn('STUDIO_FLAME_2',clone_plan['state']['docs'][self.root/'assets/move_anims.json']['custom_moves'])
        self.assertNotIn('STUDIO_FLAME_2',json.loads((self.root/'assets/move_anims.json').read_text())['custom_moves'])

    def test_authored_item_rules_and_same_batch_script(self):
        old=copy.deepcopy(studio.table_root('items')[3]);item=authoring.record_template('items','POTION','STUDIO_TONIC')
        item['studio_effect']=dict(kind='heal',amount=37,full=False,cure_all=True)
        ops=[dict(action='create',table='scripts',id='Studio_Gift',value=dict(gap=None,runnable=True,stmts={'Studio_Gift':[['giveitem',['ITEM_STUDIO_TONIC','1']],['end',[]]]})),dict(action='create',table='items',id='STUDIO_TONIC',value=item)]
        content.save_batch(self.preview(ops)['drafts']);rows=studio.table_root('items')[3]
        self.assertEqual(rows[:-1],old);self.assertEqual(rows[-1]['heal'],37);self.assertEqual(rows[-1]['battle_usage'],1)
        self.assertEqual(rows[-1]['icon_source'],'POTION')
        identities=self.root/'assets/editor/items.json'
        self.assertEqual(json.loads(identities.read_text())['custom_items'],['STUDIO_TONIC'])
        for rule in [dict(kind='heal',amount=0,full=False,cure_all=False),dict(kind='vitamin',stat=6),dict(kind='cure',status='UNKNOWN')]:
            bad=copy.deepcopy(item);bad['studio_effect']=rule
            with self.assertRaises(ValueError):self.preview([dict(action='put',table='items',id='STUDIO_TONIC',value=bad)])
        duplicate=authoring.record_template('items','POTION','STUDIO__TONIC')
        with self.assertRaisesRegex(ValueError,'重复'):self.preview([dict(action='create',table='items',id='STUDIO__TONIC',value=duplicate)])
        self.preview([dict(action='clone',table='items',id='STUDIO_TONIC_2',template='STUDIO_TONIC')])
        plan=authoring.plan([dict(action='clone',table='items',id='STUDIO_TONIC_2',template='STUDIO_TONIC')],with_state=True)
        self.assertEqual(plan['state']['docs'][identities]['custom_items'],['STUDIO_TONIC','STUDIO_TONIC_2'])
        self.assertEqual(json.loads(identities.read_text())['custom_items'],['STUDIO_TONIC'])

    def test_authored_ball_routes_and_conditions(self):
        item=authoring.record_template('items','NET_BALL','STUDIO_NET')
        self.assertEqual(item['studio_effect']['rule'],'net')
        item['studio_effect'].update(base=12,bonus=45,art_source='GREAT_BALL')
        p=self.preview([dict(action='create',table='items',id='STUDIO_NET',value=item)])
        content.save_batch(p['drafts']);saved=studio.table_root('items')[3][-1]
        self.assertEqual(saved['pocket'],'POKE_BALLS');self.assertEqual(saved['battle_usage'],2);self.assertEqual(saved['ball_bonus'],12)
        for key,value in [('base',0),('bonus',256),('rule','unknown'),('art_source','POTION'),('guaranteed',1)]:
            bad=copy.deepcopy(item);bad['studio_effect'][key]=value
            with self.assertRaises(ValueError):self.preview([dict(action='put',table='items',id='STUDIO_NET',value=bad)])

    def test_teaching_and_evolution_cross_reference_new_content(self):
        move=authoring.record_template('moves','EMBER','STUDIO_LEARNED')
        mon=authoring.record_template('pokemon','PIDGEY','STUDIO_LEARNER')
        mon['evolutions']=[dict(kind='EVO_ITEM',param='ITEM_STUDIO_CATALYST',to='PIDGEOTTO')]
        teach=authoring.record_template('items','TM01','STUDIO_BOOK');teach['studio_effect']=dict(kind='teach',move_name='STUDIO_LEARNED',species=['STUDIO_LEARNER'],all_species=False,consume=False)
        stone=authoring.record_template('items','MOON_STONE','STUDIO_CATALYST')
        ops=[dict(action='create',table='items',id='STUDIO_BOOK',value=teach),dict(action='create',table='items',id='STUDIO_CATALYST',value=stone),dict(action='create',table='pokemon',id='STUDIO_LEARNER',value=mon),dict(action='create',table='moves',id='STUDIO_LEARNED',value=move)]
        content.save_batch(self.preview(ops)['drafts']);saved=next(r for r in studio.table_root('items')[3] if r['name']=='STUDIO_BOOK')
        self.assertEqual(saved['teach'],'STUDIO_LEARNED');self.assertEqual(saved['battle_usage'],0);self.assertEqual(saved['item_type'],'PARTY_MENU')
        for field,value in [('move_name','MISSING_MOVE'),('species',['MISSING_MON']),('species',[]),('consume',1)]:
            bad=copy.deepcopy(teach);bad['studio_effect'][field]=value
            with self.assertRaises(ValueError):self.preview([dict(action='put',table='items',id='STUDIO_BOOK',value=bad)])

    def test_field_items_routes_limits_and_references(self):
        repel=authoring.record_template('items','REPEL','STUDIO_REPEL');repel['studio_effect'].update(steps=137,consume=False)
        escape=authoring.record_template('items','ESCAPE_ROPE','STUDIO_ESCAPE');escape['studio_effect']['maps']=['MtMoon_1F']
        candy=authoring.record_template('items','RARE_CANDY','STUDIO_CANDY')
        ops=[dict(action='create',table='items',id=v['name'],value=v) for v in (repel,escape,candy)]
        content.save_batch(self.preview(ops)['drafts'])
        rows={v['name']:v for v in studio.table_root('items')[3]}
        self.assertEqual(rows['STUDIO_REPEL']['item_type'],'FIELD');self.assertEqual(rows['STUDIO_CANDY']['item_type'],'PARTY_MENU')
        self.assertEqual(rows['STUDIO_ESCAPE']['battle_usage'],0)
        bad=copy.deepcopy(repel);bad['studio_effect']['steps']=0
        with self.assertRaisesRegex(ValueError,'步数'):self.preview([dict(action='put',table='items',id=bad['name'],value=bad)])
        bad=copy.deepcopy(escape);bad['studio_effect']['maps']=['NO_SUCH_MAP']
        with self.assertRaisesRegex(ValueError,'地图'):self.preview([dict(action='put',table='items',id=bad['name'],value=bad)])

    def test_ai_batch_preview_then_save_cross_references_and_events(self):
        old=(self.root/'assets/scripts/objects.json').read_bytes();p=self.preview(self.operations());self.assertEqual(old,(self.root/'assets/scripts/objects.json').read_bytes())
        self.assertEqual(p['drafts'][0]['before'],{'operations':[]});content.save_batch(p['drafts'])
        self.assertIn('Studio_Test_Script',studio.table_root('scripts')[3]);self.assertIn('Studio_Test_Text',studio.table_root('texts')[3])
        self.assertEqual(studio.table_root('trainers')[3][-1]['id'],'STUDIO_TEST')
        self.assertEqual(authoring.snapshot()['events']['PalletTown']['objects'][-1]['script'],'Studio_Test_Script')
        self.assertNotIn('STUDIO_TEST_NPC',studio.map_info('PalletTown')['events'].read_text())
        with self.assertRaises((FileExistsError,ValueError)):content.save_batch(p['drafts'])
    def test_dangling_script_and_invalid_party_fail_without_writing(self):
        ops=self.operations();ops[2]['value']['stmts']['Studio_Test_Script'][1][1]=['Studio_No_Text']
        with self.assertRaisesRegex(ValueError,'文本不存在'):self.preview(ops)
        ops=self.operations();ops[1]['value']['party'][0]['level']=101
        with self.assertRaisesRegex(ValueError,'等级'):self.preview(ops)
        self.assertNotIn('Studio_Test_Text',studio.table_root('texts')[3])
    def test_double_trainer_requires_two_authored_members(self):
        ops=self.operations();trainer=ops[1]['value'];trainer['double_battle']=True
        self.preview(ops)
        trainer['party']=trainer['party'][:1]
        with self.assertRaisesRegex(ValueError,'双打训练师至少需要两名队员'):self.preview(ops)
        trainer['double_battle']='false'
        with self.assertRaisesRegex(ValueError,'必须为布尔值'):self.preview(ops)
        trainer['double_battle']=False
        self.preview(ops)
    def test_trainer_after_battle_argument_is_a_script_not_text(self):
        ops=self.operations();script=ops[2]['value']
        script['stmts']['Studio_Test_After']=[['msgbox',['Studio_Test_Text']],['end',[]]]
        script['stmts']['Studio_Test_Script'][2][1].append('Studio_Test_After')
        self.preview(ops)
        script['stmts']['Studio_Test_Script'][2][1][-1]='Studio_Test_Text'
        with self.assertRaisesRegex(ValueError,'战后脚本'):self.preview(ops)
    def test_existing_implicit_npc_can_be_edited_without_inventing_an_id(self):
        state=authoring.snapshot()
        name,index=next((name,i) for name,events in state['events'].items() for i,o in enumerate(events.get('objects',[])) if o.get('local_id') is None and o.get('graphics_id') in authoring.schema_graphics())
        events=copy.deepcopy(state['events'][name]);npc=events['objects'][index]
        npc['movement_range_x']=1 if npc.get('movement_range_x')!=1 else 2
        self.preview([dict(action='put',table='events',id=name,value=events)])
        self.assertIsNone(npc.get('local_id'))
    def test_new_graphics_and_npc_share_one_transaction_and_cannot_dangle(self):
        ops=self.operations();ops[-1]['value']['objects'][-1]['graphics_id']='OBJ_EVENT_GFX_STUDIO_GUARD'
        bundle=dict(version=1,id='studio-guard',name='Guard',palette=['#000000','#ff0000','#00ff00','#0000ff']+['#ffffff']*12,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='guard',name='Guard',width=16,height=32,fps=6,frames=[[i+1]*512 for i in range(3)],npc_graphics='OBJ_EVENT_GFX_STUDIO_GUARD')])
        # Asset operation follows the NPC to verify order-independent references.
        ops.append(dict(action='create',table='assets',id=bundle['id'],value=bundle))
        p=self.preview(ops);content.save_batch(p['drafts'])
        self.assertIn('OBJ_EVENT_GFX_STUDIO_GUARD',authoring.schema()['graphics'])
        events=authoring.snapshot()['events']['PalletTown'];npc=events['objects'][-1];npc['movement_type']='MOVEMENT_TYPE_FACE_UP'
        preview=studio_resources.npc_sprites(self.root,dict(objects=[npc]))[0]
        import base64,io
        from PIL import Image
        image=Image.open(io.BytesIO(base64.b64decode(preview['image'].split(',')[1])))
        self.assertEqual(image.getpixel((0,0)),(0,255,0,255))
        changed=copy.deepcopy(bundle);del changed['sprites'][0]['npc_graphics']
        with self.assertRaisesRegex(ValueError,'仍被地图引用'):studio_assets.save(self.root,changed,studio_assets.read(self.root,bundle['id'])['revision'])
        # Rebinding in the same transaction allows retiring the custom graphics.
        events['objects'][-1]['graphics_id']='OBJ_EVENT_GFX_BOY'
        p=self.preview([dict(action='put',table='assets',id=bundle['id'],value=changed),dict(action='put',table='events',id='PalletTown',value=events)])
        content.save_batch(p['drafts'])
    def test_registered_graphics_reject_incompatible_dimensions_and_duplicates(self):
        bundle=dict(version=1,id='guard',name='Guard',palette=['#ffffff']*16,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='guard',name='Guard',width=16,height=32,fps=6,frames=[[1]*512],npc_graphics='OBJ_EVENT_GFX_STUDIO_GUARD')])
        with self.assertRaisesRegex(ValueError,'行走帧'):studio_assets.validate(bundle)
        bundle['sprites'][0]['frames']*=3
        studio_assets.save(self.root,bundle,'new')
        bundle['id']='guard2'
        with self.assertRaisesRegex(ValueError,'重复注册'):studio_assets.save(self.root,bundle,'new')
    def test_resource_images_preview_and_trainer_portrait_reference(self):
        bundle=dict(version=1,id='studio-art',name='Art',palette=['#000000','#aabbcc']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[])
        for kind,target,w,h in [('battle_front','PIDGEY',64,64),('battle_back','PIDGEY',64,64),('species_icon','PIDGEY',32,32),('item_icon','POTION',24,24),('trainer_pic','TRAINER_PIC_STUDIO_GUARD',64,64)]:
            bundle['sprites'].append(dict(id=kind,name=kind,width=w,height=h,fps=6,frames=[[1]*(w*h)],resource=dict(kind=kind,target=target)))
        trainer=authoring.record_template('trainers','TRAINER_YOUNGSTER_BEN','TRAINER_STUDIO_ART');trainer['pic']='TRAINER_PIC_STUDIO_GUARD'
        p=self.preview([dict(action='create',table='trainers',id='TRAINER_STUDIO_ART',value=trainer),dict(action='create',table='assets',id=bundle['id'],value=bundle)])
        content.save_batch(p['drafts'])
        self.assertEqual(len(studio_resources.species_cards(self.root,'PIDGEY')),3)
        self.assertIn('editor/tilesets.json',studio_resources.record_resources(self.root,'trainers','TRAINER_STUDIO_ART',trainer)['cards'][0]['source'])
        changed=copy.deepcopy(bundle);changed['sprites']=[s for s in changed['sprites'] if s['resource']['kind']!='trainer_pic']
        with self.assertRaisesRegex(ValueError,'仍被游戏内容引用'):studio_assets.save(self.root,changed,studio_assets.read(self.root,bundle['id'])['revision'])
        duplicate=copy.deepcopy(bundle);duplicate['id']='other-art'
        with self.assertRaisesRegex(ValueError,'重复注册'):studio_assets.save(self.root,duplicate,'new')
    def test_delete_checks_new_references_and_unreferenced_text_can_be_removed(self):
        p=self.preview(self.operations());content.save_batch(p['drafts'])
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.preview([dict(action='delete',table='texts',id='Studio_Test_Text')])
        p=self.preview([dict(action='create',table='texts',id='Studio_Unused',value='Unused.$')]);content.save_batch(p['drafts'])
        p=self.preview([dict(action='delete',table='texts',id='Studio_Unused')]);content.save_batch(p['drafts']);self.assertNotIn('Studio_Unused',studio.table_root('texts')[3])
    def test_conflict_and_failure_roll_back_all_files(self):
        p=self.preview(self.operations());path=self.root/'assets/text/lines.json';path.write_text(path.read_text()+'\n')
        with self.assertRaises(FileExistsError):content.save_batch(p['drafts'])
        p=self.preview(self.operations());before={f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')};real=Path.replace;counter=0
        def fail(path,target):
            nonlocal counter
            if path.suffix=='.authoring-tmp':
                counter+=1
                if counter==2:raise OSError('simulated disk failure')
            return real(path,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaisesRegex(OSError,'disk failure'):content.save_batch(p['drafts'])
        for f,raw in before.items():self.assertEqual(f.read_bytes(),raw)
    def test_species_bundle_keeps_ids_and_updates_dex_growth_machines(self):
        old=copy.deepcopy(studio.table_root('species')[3])
        mon=authoring.record_template('pokemon','PIDGEY','STUDIO_BIRD')
        mon['species']['base_hp']=80;mon['dex']['desc']='A newly authored bird.'
        mon['machines']=[1,58];mon['learnset']=[[1,'TACKLE'],[5,'GUST']]
        trainer=authoring.record_template('trainers','TRAINER_YOUNGSTER_BEN','TRAINER_STUDIO_BIRD')
        trainer['party'][0]['species']='STUDIO_BIRD'
        p=self.preview([dict(action='create',table='trainers',id='TRAINER_STUDIO_BIRD',value=trainer),dict(action='create',table='pokemon',id='STUDIO_BIRD',value=mon)])
        content.save_batch(p['drafts'])
        rows=studio.table_root('species')[3];self.assertEqual(rows[:-1],old);self.assertEqual(rows[-1]['name'],'STUDIO_BIRD')
        self.assertEqual(rows[-1]['tmhm'],[1,1<<25])
        self.assertEqual(studio.table_root('dex')[3]['STUDIO_BIRD']['desc'],'A newly authored bird.')
        growth=json.loads((self.root/'assets/growth.json').read_text())
        self.assertEqual(growth['learnsets']['STUDIO_BIRD'],[[1,'TACKLE'],[5,'GUST']])
        mon['evolutions']=[dict(kind='EVO_LEVEL',param='12',to='MISSING_MON')]
        with self.assertRaisesRegex(ValueError,'进化'):self.preview([dict(action='put',table='pokemon',id='STUDIO_BIRD',value=mon)])
        mon['evolutions']=[];mon['learnset']=[[5,'GUST'],[1,'TACKLE']]
        with self.assertRaisesRegex(ValueError,'递增'):self.preview([dict(action='put',table='pokemon',id='STUDIO_BIRD',value=mon)])

if __name__=='__main__':unittest.main()
