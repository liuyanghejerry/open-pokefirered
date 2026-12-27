import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_layouts as layouts
import studio_regions as regions
import studio_world_map as world
import studio_content_tools as content

class RegionTests(unittest.TestCase):
    def test_new_maps_have_atomic_reciprocal_warps(self):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        plan=content.preview(dict(operations=[
            op('map.create','Custom_WarpA',template='PalletTown',width=12,height=10,fill=0x3001),
            op('map.create','Custom_WarpB',template='PalletTown',width=12,height=10,fill=0x3001),
            op('record.patch','maps:Custom_WarpA',path=['blocks',51],value=0x30a9),
            op('warp.connect','Custom_WarpA',destination='Custom_WarpB',x=3,y=4,dest_x=6,dest_y=7)]))
        saved=studio.save_record
        def fail(table,key,*args,**kwargs):
            if table=='events' and key=='Custom_WarpB':raise OSError('second endpoint failed')
            return saved(table,key,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        self.assertNotIn('Custom_WarpA',studio.map_registry())
        self.assertNotIn('Custom_WarpB',studio.map_registry())
        content.save_batch(plan['drafts'])
        a=studio.read_record('events','Custom_WarpA')['value']['warps']
        b=studio.read_record('events','Custom_WarpB')['value']['warps']
        self.assertEqual((a[0]['dest_map_name'],a[0]['dest_warp_id']),('Custom_WarpB',0))
        self.assertEqual((b[0]['dest_map_name'],b[0]['dest_warp_id']),('Custom_WarpA',0))
        second=content.preview(dict(operations=[op('warp.connect','Custom_WarpA',destination='Custom_WarpB',x=4,y=4,dest_x=7,dest_y=7)]))
        content.save_batch(second['drafts'])
        self.assertEqual(studio.read_record('events','Custom_WarpA')['value']['warps'][0],a[0])
        self.assertEqual(studio.read_record('events','Custom_WarpB')['value']['warps'][1]['dest_warp_id'],1)
        with self.assertRaises(ValueError):content.preview(dict(operations=[op('warp.connect','Custom_WarpA',destination='Custom_WarpB',x=4,y=4,dest_x=7,dest_y=7)]))
    def test_new_map_encounters_share_batch_and_reject_invalid_slots(self):
        slots=lambda n:[dict(species='RATTATA',min_level=3,max_level=7) for _ in range(n)]
        value=dict(rate=20,mons=slots(12),water=dict(rate=2,mons=slots(5)),fishing=dict(rate=20,mons=slots(10)),rock_smash=dict(rate=50,mons=slots(5)))
        before=(self.root/'assets/encounters.json').read_bytes()
        plan=content.preview(dict(operations=[dict(tool='map.create',target='Custom_Wild',args_json=json.dumps(dict(template='PalletTown',width=12,height=10,fill=0x3001))),dict(tool='encounters.replace',target='Custom_Wild',args_json=json.dumps(dict(value=value)))]))
        self.assertEqual((self.root/'assets/encounters.json').read_bytes(),before)
        bad=copy.deepcopy(plan['drafts']);bad[-1]['value']['water']['mons'].pop()
        with self.assertRaises(ValueError):content.save_batch(bad)
        self.assertNotIn('Custom_Wild',studio.map_registry());self.assertEqual((self.root/'assets/encounters.json').read_bytes(),before)
        content.save_batch(plan['drafts'])
        self.assertEqual(studio.read_record('encounters','Custom_Wild')['value'],value)
        old=json.loads(before)['maps'];saved=json.loads((self.root/'assets/encounters.json').read_text())['maps']
        self.assertEqual({k:v for k,v in saved.items() if k!='Custom_Wild'},old)
        for update in (dict(rate=20,mons=[]),dict(rate=20,mons=slots(11)),dict(rate=20,mons=[dict(species='UNKNOWN',min_level=1,max_level=3)]*12)):
            with self.assertRaises(ValueError):studio.studio_encounters.validate(studio,'Custom_Wild',update)
    def test_ai_connects_new_map_and_rolls_back_region_failure(self):
        ops=[dict(tool='map.create',target='Custom_Linked',args_json=json.dumps(dict(template='PalletTown',width=12,height=10,fill=0x3001))),
             dict(tool='region.connect',target='PalletTown',args_json=json.dumps(dict(target='Custom_Linked',direction='right',offset=2)))]
        plan=content.preview(dict(operations=ops));self.assertNotIn('Custom_Linked',studio.map_registry())
        value=next(d['value'] for d in plan['drafts'] if d['table']=='regions')
        self.assertIn(dict(source='Custom_Linked',target='PalletTown',direction='left',offset=-2),value['links'])
        with patch.object(regions,'save',side_effect=OSError('region failure')):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        self.assertNotIn('Custom_Linked',studio.map_registry());self.assertFalse(regions.path().exists())
        content.save_batch(plan['drafts'])
        result=regions.read();self.assertCountEqual(result['value']['links'],value['links'])
        positions=next(r['positions'] for r in result['value']['regions'] if 'Custom_Linked' in r['positions'])
        self.assertEqual(positions['Custom_Linked']['x'],positions['PalletTown']['x']+studio.map_info('PalletTown')['width'])
        self.assertEqual(positions['Custom_Linked']['y'],positions['PalletTown']['y']+2)
        with self.assertRaises(FileExistsError):content.save_batch(plan['drafts'])
        with self.assertRaisesRegex(ValueError,'已有连接'):
            content.preview(dict(operations=[dict(tool='region.connect',target='PalletTown',args_json=json.dumps(dict(target='Route1',direction='right')))]))
        replacement=content.preview(dict(operations=[dict(tool='region.connect',target='PalletTown',args_json=json.dumps(dict(target='Route1',direction='right',replace=True,align=False)))]))
        links=replacement['drafts'][0]['value']['links']
        self.assertNotIn(dict(source='Custom_Linked',target='PalletTown',direction='left',offset=-2),links)
        self.assertIn(dict(source='Route1',target='PalletTown',direction='left',offset=0),links)
    def test_ai_map_dialogue_npc_batch_and_late_rollback(self):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        before={n:(self.root/'assets'/n).read_bytes() for n in ('text/lines.json','scripts/objects.json')}
        plan=content.preview(dict(operations=[
            op('map.create','Custom_Village',template='PalletTown',width=12,height=10,fill=0x3001),
            op('text.create','Custom_Village_Text',value='Welcome to our village.$'),
            op('script.dialogue','Custom_Village_Script',text='Custom_Village_Text'),
            op('npc.create','Custom_Village',local_id='LOCALID_VILLAGER',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=3,script='Custom_Village_Script')]))
        self.assertNotIn('Custom_Village',studio.map_registry())
        for n,raw in before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
        event=next(d for d in plan['drafts'] if d['table']=='events')
        self.assertIsNone(event['before']);self.assertEqual(event['revision'],'new');self.assertTrue(event['image'])
        save=studio.save_record
        def fail(table,*args,**kwargs):
            if table=='events':raise OSError('last write failed')
            return save(table,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        self.assertNotIn('Custom_Village',studio.map_registry())
        for n,raw in before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
        content.save_batch(plan['drafts'])
        objects=studio.read_map('Custom_Village')['events']['objects']
        self.assertEqual(objects[0]['script'],'Custom_Village_Script')
        self.assertEqual((objects[0]['x'],objects[0]['y']),(3,3))
        self.assertEqual(studio.read_record('scripts','Custom_Village_Script')['value']['stmts']['Custom_Village_Script'][2][1][0],'Custom_Village_Text')
    def test_ai_creates_and_paints_map_without_preview_writes(self):
        def op(tool,**args):return dict(tool=tool,target='Custom_AI',args_json=json.dumps(args))
        plan=content.preview(dict(operations=[op('map.create',template='PalletTown',width=12,height=10,fill=0x3001),
            op('map.resize',width=14,height=12,fill=0x3001),op('map.paint',brush='pond',rect=[3,3,6,6])]))
        self.assertNotIn('Custom_AI',studio.map_registry())
        draft=plan['drafts'][0];self.assertIsNone(draft['before']);self.assertEqual(draft['revision'],'new')
        self.assertTrue(draft['image'].startswith('data:image/png'))
        self.assertNotEqual(draft['value']['blocks'],[0x3001]*168)
        stale=copy.deepcopy(plan['drafts']);stale[0]['value']['tileset']='stale'
        with self.assertRaises(FileExistsError):content.save_batch(stale)
        self.assertNotIn('Custom_AI',studio.map_registry())
        bad=copy.deepcopy(plan['drafts']);bad[0]['value']['blocks'][0]=-1
        with self.assertRaises(ValueError):content.save_batch(bad)
        self.assertNotIn('Custom_AI',studio.map_registry())
        content.save_batch(plan['drafts'])
        saved=studio.read_map('Custom_AI')
        self.assertEqual((saved['width'],saved['height']),(14,12))
        self.assertEqual(saved['blocks'],draft['value']['blocks'])
        self.assertEqual(saved['events']['objects'],[])
        self.assertEqual(studio.map_info('Custom_AI')['template_map'],'PalletTown')
        with self.assertRaises(FileExistsError):content.save_batch(plan['drafts'])
    def test_region_preview_preserves_native_pixels_on_long_routes(self):
        import base64
        import io
        from PIL import Image
        for name in ('Route16', 'Route17'):
            with self.subTest(map=name):
                info=studio.map_info(name)
                layout=layouts.effective(studio.ROOT,name,info)
                image=Image.open(io.BytesIO(base64.b64decode(regions.thumbnail(name).split(',',1)[1])))
                self.assertEqual(image.size,(layout['width']*16,layout['height']*16))
                # The upper-left terrain tile must survive without resampling.
                atlas=studio.atlas(info,layout.get('extra'),mounts=layout.get('custom_tilesets'))[0]
                tile=layout['blocks'][0]&1023
                expected=Image.new('RGBA',(16,16),(38,49,57,255))
                expected.alpha_composite(atlas.crop((tile%16*16,tile//16*16,tile%16*16+16,tile//16*16+16)))
                self.assertEqual(image.crop((0,0,16,16)).tobytes(),expected.tobytes())
    def test_warp_removal_reindexes_references_and_rolls_back_as_a_group(self):
        from unittest.mock import patch
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        a,b='Custom_DeleteGateA','Custom_DeleteGateB'
        operations=[op('map.create',name,template='PalletTown',width=12,height=10,fill=0x3001) for name in (a,b)]
        operations += [op('warp.connect',a,destination=b,x=x,y=4,dest_x=x,dest_y=7) for x in (2,4,6)]
        content.save_batch(content.preview(dict(operations=operations))['drafts'])
        before=layouts.path(self.root).read_bytes()
        with self.assertRaisesRegex(ValueError,'替代出口'):content.preview(dict(operations=[op('warp.remove',a,index=1)]))
        proposal=content.preview(dict(operations=[op('warp.remove',a,index=1,replacement=2)]))
        self.assertEqual(layouts.path(self.root).read_bytes(),before)
        drafts={d['id']:d for d in proposal['drafts']}
        self.assertEqual([w['x'] for w in drafts[a]['value']['warps']],[2,6])
        self.assertEqual([w['dest_warp_id'] for w in drafts[b]['value']['warps']],[0,1,1])
        with self.assertRaisesRegex(ValueError,'整组'):studio.save_record('events',a,drafts[a]['value'],drafts[a]['revision'])
        with self.assertRaises(ValueError):content.save_batch([drafts[a]])
        saved=studio.save_record
        def fail(table,key,*args,**kwargs):
            if table=='events' and key==b:raise OSError('failed second map')
            return saved(table,key,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual(layouts.path(self.root).read_bytes(),before)
        content.save_batch(proposal['drafts'])
        self.assertNotIn('_studio_warp_removal',studio.read_record('events',a)['value'])
        self.assertEqual([w['dest_warp_id'] for w in studio.read_record('events',b)['value']['warps']],[0,1,1])

    def test_map_shift_wraps_tiles_and_all_events_atomically(self):
        from unittest.mock import patch
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        a,b='Custom_ShiftA','Custom_ShiftB'
        operations=[op('map.create',name,template='PalletTown',width=8,height=8,fill=0x3001) for name in (a,b)]
        operations += [op('text.create','ShiftText',value='Shifted.$'),op('script.dialogue','ShiftScript',text='ShiftText'),
            op('npc.create',a,local_id='LOCALID_SHIFT',graphics_id='OBJ_EVENT_GFX_BOY',x=6,y=6,script='ShiftScript'),
            op('event.create',a,kind='sign',x=7,y=2,script='ShiftScript'),op('event.create',a,kind='trigger',x=2,y=7,script='ShiftScript'),
            op('hidden-item.create',a,id='SHIFT_LOOT',x=1,y=1,item='POTION'),
            op('record.patch','maps:'+a,path=['blocks',10],value=0x3c01),op('warp.connect',a,destination=b,x=7,y=7,dest_x=2,dest_y=2)]
        content.save_batch(content.preview(dict(operations=operations))['drafts'])
        source=studio.read_map(a);before=layouts.path(self.root).read_bytes()
        proposal=content.preview(dict(operations=[op('map.shift',a,dx=2,dy=3)]));drafts={d['table']:d for d in proposal['drafts']}
        events=drafts['events']['value'];self.assertEqual((events['objects'][0]['x'],events['objects'][0]['y']),(0,1));self.assertEqual((events['warps'][0]['x'],events['warps'][0]['y']),(1,2))
        self.assertEqual((events['coord_events'][0]['x'],events['coord_events'][0]['y']),(4,2));self.assertEqual([(e['x'],e['y']) for e in events['bg_events']],[(1,5),(3,4)])
        self.assertEqual(drafts['maps']['value']['blocks'][4*8+4],0x3c01)
        self.assertEqual(layouts.path(self.root).read_bytes(),before)
        with self.assertRaises(ValueError):content.save_batch([drafts['maps']])
        saved=studio.save_record
        def fail(table,key,*args,**kwargs):
            if table=='events':raise OSError('event write failed')
            return saved(table,key,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual(layouts.path(self.root).read_bytes(),before)
        content.save_batch(proposal['drafts']);result=studio.read_map(a)
        self.assertEqual(result['blocks'],drafts['maps']['value']['blocks']);self.assertNotIn('_studio_map_shift',result['events'])
        # The inverse operation restores tiles and event values exactly.
        content.save_batch(content.preview(dict(operations=[op('map.shift',a,dx=-2,dy=-3)]))['drafts'])
        restored=studio.read_map(a);self.assertEqual(restored['blocks'],source['blocks']);self.assertEqual(restored['events'],source['events'])

    def test_border_pattern_ai_roundtrip_and_invalid_save(self):
        op=lambda tool,target,args:dict(tool=tool,target=target,args_json=json.dumps(args))
        name='Custom_BorderTest'
        pattern=dict(width=2,height=2,blocks=[0x3001,0x3c02,0x6003,0x6c04])
        plan=content.preview(dict(operations=[op('map.create',name,dict(template='PalletTown',width=8,height=8,fill=0x3001)),op('map.border',name,pattern)]))
        self.assertNotIn(name,layouts.document(self.root)['maps'])
        content.save_batch(plan['drafts'])
        result=studio.read_map(name)
        self.assertEqual(result['border_pattern'],pattern)
        self.assertEqual(result['blocks'],[0x3001]*64)
        raw=layouts.path(self.root).read_bytes()
        for bad in (dict(pattern,width=0),dict(pattern,blocks=[1]),dict(pattern,blocks=[True]*4),dict(pattern,blocks=[65536]*4),dict(pattern,blocks=[next(i for i in range(1024) if i not in result['valid'])]*4)):
            with self.assertRaises(ValueError):studio.save_map(name,result['blocks'],result['revision'],border_pattern=bad)
            self.assertEqual(layouts.path(self.root).read_bytes(),raw)
        studio.save_map(name,result['blocks'],result['revision'])
        self.assertEqual(studio.read_map(name)['border_pattern'],pattern)

    def test_new_map_script_binding_batch_rollback_and_unbind(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        name='Custom_HookTest';script='Studio_HookTest'
        plan=content.preview(dict(operations=[op('map.bind-script',name,tag='on_load',script=script),op('map.create',name,template='PalletTown',width=8,height=8,fill=0x3001),op('script.program',script,stmts={script:[['setvar',['VAR_STUDIO_HOOK','7']],['end',[]]]})]))
        path=self.root/'assets/scripts/map_scripts.json';before=path.read_bytes()
        with patch.object(studio.studio_map_bindings,'save',side_effect=OSError('binding failed')):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        self.assertEqual(path.read_bytes(),before);self.assertNotIn(name,layouts.document(self.root)['maps']);self.assertNotIn(script,studio.table_root('scripts')[3])
        content.save_batch(plan['drafts'])
        record=studio.read_record('map-bindings',name)
        self.assertEqual(record['value'],{'on_load':script})
        self.assertEqual(json.loads(path.read_text())['studio_bindings'][name],['on_load'])
        for bad in ({'on_load':'Missing'},{'on_frame':script}):
            with self.assertRaises(ValueError):studio.save_record('map-bindings',name,bad,record['revision'])
        proposal=content.preview(dict(operations=[op('map.bind-script',name,tag='on_load',script=None)]));content.save_batch(proposal['drafts'])
        self.assertEqual(studio.read_record('map-bindings',name)['value'],{})

    def test_condition_binding_order_roundtrip_and_validation(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        name='Custom_ConditionTest';script='Studio_ConditionTest';row=dict(var='VAR_STUDIO_TEST',value='0',script=script)
        plan=content.preview(dict(operations=[op('map.set-conditions',name,tag='on_frame',rows=[row,dict(row,value='1')]),op('map.create',name,template='PalletTown',width=8,height=8,fill=0x3001),op('script.program',script,stmts={script:[['setvar',['VAR_STUDIO_TEST','2']],['end',[]]]})]))
        content.save_batch(plan['drafts']);record=studio.read_record('map-bindings',name)
        self.assertEqual(record['value']['on_frame'],[row,dict(row,value='1')])
        path=self.root/'assets/scripts/map_scripts.json';before=path.read_bytes()
        for bad in ([dict(row,value='65536')],[dict(row,var='bad')],[dict(row,script='Missing')],[dict(row,script=[])],[row]*65):
            with self.assertRaises(ValueError):studio.save_record('map-bindings',name,dict(on_frame=bad),record['revision'])
            self.assertEqual(path.read_bytes(),before)
        # A direct hook edit retains the condition list and its order.
        studio.save_record('map-bindings',name,dict(record['value'],on_load=script),record['revision'])
        record=studio.read_record('map-bindings',name);self.assertEqual(record['value']['on_frame'],[row,dict(row,value='1')])
        studio.save_record('map-bindings',name,dict(on_load=script),record['revision'])
        doc=json.loads(path.read_text());self.assertNotIn(studio.studio_map_bindings.condition_label(name,'on_frame'),doc['studio_conditions'])
        self.assertNotIn('on_frame',studio.read_record('map-bindings',name)['value'])
        native=studio.read_record('map-bindings','PalletTown')['value']
        content.save_batch(content.preview(dict(operations=[op('map.set-conditions','PalletTown',tag='on_frame',rows=[row])]))['drafts'])
        content.save_batch(content.preview(dict(operations=[op('map.set-conditions','PalletTown',tag='on_frame',source=native['on_frame'])]))['drafts'])
        self.assertEqual(studio.read_record('map-bindings','PalletTown')['value'],native)
        self.assertNotIn('on_frame',json.loads(path.read_text())['studio_bindings']['PalletTown'])

    def setUp(self):
        self.real=studio.ROOT
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
        (self.root/'crates').symlink_to(self.real/'crates',target_is_directory=True)
        (self.root/'assets').mkdir();(self.root/'assets/editor').mkdir()
        for p in (self.real/'assets').iterdir():
            if p.name in ('text','scripts'):shutil.copytree(p,self.root/'assets'/p.name)
            elif p.name=='encounters.json':shutil.copy2(p,self.root/'assets'/p.name)
            elif p.name!='editor':(self.root/'assets'/p.name).symlink_to(p,target_is_directory=p.is_dir())
        (self.root/'assets/editor/world-maps.json').write_bytes((self.real/'assets/editor/world-maps.json').read_bytes())
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
    def tearDown(self):self.patch.stop();self.tmp.cleanup()
    def create(self,name='Custom_Test',w=12,h=10):studio.create_map(name,'PalletTown',w,h,0x3001)
    def test_long_region_preview_keeps_native_tile_pixels(self):
        import base64,io
        from PIL import Image
        for name in ('Route16','Route17'):
            info=studio.map_info(name);layout=layouts.effective(studio.ROOT,name,info)
            image=Image.open(io.BytesIO(base64.b64decode(regions.thumbnail(name).split(',')[1])))
            self.assertEqual(image.size,(layout['width']*16,layout['height']*16))
            atlas=studio.atlas(info)[0];tile=layout['blocks'][0]&1023
            self.assertEqual(image.crop((0,0,16,16)).tobytes(),atlas.crop((tile%16*16,tile//16*16,tile%16*16+16,tile//16*16+16)).tobytes())
            self.assertEqual(regions.thumbnail(name),regions.thumbnail(name,info,layout))
    def test_new_map_resize_events_isolation_and_metadata(self):
        self.create();info=studio.map_info('Custom_Test');self.assertEqual(info['template_map'],'PalletTown')
        before=studio.read_map('Custom_Test');self.assertEqual(before['blocks'],[0x3001]*120)
        self.assertEqual(before['events']['objects'],[]);self.assertEqual(before['events']['warps'],[])
        studio.save_map('Custom_Test',[0x3001]*156,before['revision'],13,12)
        self.assertEqual(layouts.entry(self.root,'Custom_Test')['template_map'],'PalletTown')
        self.assertEqual(studio.map_info('Custom_Test')['width'],13)
        self.assertIsNone(layouts.entry(self.root,'PalletTown'))
        with self.assertRaises(FileExistsError):self.create()
        with self.assertRaises(ValueError):studio.create_map('../oops','PalletTown',2,2,0x3001)
        with self.assertRaises(ValueError):studio.create_map('Bad','Custom_Test',2,2,0x3001)
        with self.assertRaises(ValueError):studio.create_map('Bad','PalletTown',255,255,0x3001)
    def test_multiple_connection_segments_and_overlap_rejection(self):
        self.create('Segment_A',8,12);self.create('Segment_B',8,4);self.create('Segment_C',8,5)
        r=regions.read();v=copy.deepcopy(r['value'])
        v['links'] += [dict(source='Segment_A',target='Segment_B',direction='right',offset=0),dict(source='Segment_A',target='Segment_C',direction='right',offset=6)]
        after=regions.save(v,r['revision'])
        links=json.loads(layouts.entry(self.root,'Segment_A')['events_json'])['connections'];self.assertEqual(len(links),2)
        bad=copy.deepcopy(after['value']);bad['links'][-1]['offset']=3
        with self.assertRaisesRegex(ValueError,'区段重叠'):regions.save(bad,after['revision'])
        # Touching ends are allowed; clipping outside the source edge is allowed.
        v=copy.deepcopy(after['value']);v['links'][-1]['offset']=4
        regions.save(v,after['revision'])

    def test_connections_warps_and_conflict_are_atomic(self):
        self.create('Custom_A');self.create('Custom_B')
        r=regions.read();v=copy.deepcopy(r['value'])
        v['links'] += [dict(source='Custom_A',target='Custom_B',direction='right',offset=2),dict(source='Custom_B',target='Custom_A',direction='left',offset=-2)]
        v['warps']={'Custom_A':[dict(x=2,y=2,elevation=0,dest_map_name='Custom_B',dest_warp_id=0)],'Custom_B':[dict(x=3,y=3,elevation=0,dest_map_name='Custom_A',dest_warp_id=0)]}
        after=regions.save(v,r['revision'])
        events=json.loads(layouts.entry(self.root,'Custom_A')['events_json'])
        self.assertEqual(events['connections'][0]['map_name'],'Custom_B');self.assertEqual(events['warps'][0]['dest_warp_id'],0)
        self.assertEqual(layouts.entry(self.root,'Custom_A')['template_map'],'PalletTown')
        with self.assertRaises(FileExistsError):regions.save(v,r['revision'])
        bad=copy.deepcopy(after['value']);bad['links'][-1]['offset']=255
        original=layouts.path(self.root).read_bytes()
        with self.assertRaises(ValueError):regions.save(bad,after['revision'])
        self.assertEqual(layouts.path(self.root).read_bytes(),original)
        bad=copy.deepcopy(after['value']);bad['warps']={'Custom_A':[dict(x=2,y=2,elevation=0,dest_map_name='Custom_B',dest_warp_id=99)]}
        with self.assertRaises(ValueError):regions.save(bad,after['revision'])
        self.assertEqual(layouts.path(self.root).read_bytes(),original)
        # Shrinking must not orphan newly authored entry coordinates.
        m=studio.read_map('Custom_A')
        with self.assertRaisesRegex(ValueError,'裁掉'):studio.save_map('Custom_A',[0x3001]*4,m['revision'],2,2)
    def test_defaults_connections_align_and_native_noop_does_not_copy_maps(self):
        r=regions.read();p=r['value']['regions'][0]['positions'];pallet=next(n for n in r['nodes'] if n['id']=='PalletTown');route=next(n for n in r['nodes'] if n['id']=='Route1')
        self.assertEqual(p['Route1']['x'],p['PalletTown']['x'])
        self.assertEqual(p['Route1']['y']+route['height'],p['PalletTown']['y'])
        regions.save(r['value'],r['revision']);self.assertEqual(layouts.document(self.root)['maps'],{})
    def test_world_fly_landing_validates_pending_map_and_collision(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        loc=dict(id='FLY_CUSTOM',name='Fly Haven',x=2,y=2,width=1,height=1,kind='city',maps=['Custom_Fly'],fly=dict(map='Custom_Fly',x=3,y=4))
        proposal=content.preview(dict(operations=[op('map.create','Custom_Fly',template='PalletTown',width=8,height=8,fill=0x3001),op('world.location','kanto',value=loc)]))
        content.save_batch(proposal['drafts']);saved=world.read()['value'];self.assertEqual(next(l for r in saved['regions'] for l in r['locations'] if l['id']=='FLY_CUSTOM')['fly'],loc['fly'])
        for fly in [dict(map='Missing',x=0,y=0),dict(map='PalletTown',x=0,y=0),dict(map='Custom_Fly',x=8,y=0),dict(map='Custom_Fly',x=True,y=0)]:
            bad=copy.deepcopy(saved);next(l for r in bad['regions'] for l in r['locations'] if l['id']=='FLY_CUSTOM')['fly']=fly
            with self.assertRaises(ValueError):world.validate(bad)
        info=studio.map_info('Custom_Fly');layout=layouts.effective(studio.ROOT,'Custom_Fly',info);layout['blocks'][4*8+3]|=0xC00
        with self.assertRaisesRegex(ValueError,'阻挡'):world.validate(saved,{'Custom_Fly':layout})
        with self.assertRaisesRegex(ValueError,'阻挡'):studio.save_map('Custom_Fly',layout['blocks'],studio.map_revision(info),8,8)

    def test_world_fly_relocation_and_resize_save_final_state_atomically(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        loc=dict(id='FLY_RELOCATE',name='Relocate',x=2,y=2,width=1,height=1,kind='city',maps=['Custom_Fly_Move'],fly=dict(map='Custom_Fly_Move',x=6,y=6))
        content.save_batch(content.preview(dict(operations=[op('map.create','Custom_Fly_Move',template='PalletTown',width=8,height=8,fill=0x3001),op('world.location','kanto',value=loc)]))['drafts'])
        resize=op('map.resize','Custom_Fly_Move',width=4,height=4,fill=0x3001)
        with self.assertRaisesRegex(ValueError,'范围'):content.preview(dict(operations=[resize]))
        moved=copy.deepcopy(loc);moved['fly'].update(x=1,y=1)
        proposal=content.preview(dict(operations=[resize,op('world.location','kanto',value=moved,replace=True)]))
        paths=[world.path(),layouts.path(self.root)];before={p:p.read_bytes() for p in paths}
        save=world.save
        def fail(*args):save(*args);raise OSError('late fly save failure')
        with patch.object(world,'save',side_effect=fail),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        for p,raw in before.items():self.assertEqual(p.read_bytes(),raw)
        content.save_batch(proposal['drafts']);self.assertEqual(studio.map_info('Custom_Fly_Move')['width'],4)
        saved=next(l for r in world.read()['value']['regions'] for l in r['locations'] if l['id']==loc['id']);self.assertEqual(saved['fly'],moved['fly'])

    def test_world_fly_uses_cave_source_collision_before_export(self):
        import studio_cave_model as model
        doc=model.new_cave_document('Cave',12,10);w,h=doc['width'],doc['height'];doc['terrain']=['.'*w for _ in range(h)];doc['props']=['-'*w for _ in range(h)]
        layout=dict(width=w,height=h,blocks=[0x3000]*(w*h),source_document=doc)
        atlas=dict(regions=[dict(locations=[dict(fly=dict(map='Cave',x=2,y=3))])])
        world.validate_map_landings('Cave',layout,atlas)
        for material in ['#','~']:
            doc['terrain'][3]='..'+material+doc['terrain'][3][3:]
            with self.assertRaisesRegex(ValueError,'阻挡'):world.validate_map_landings('Cave',layout,atlas)
        doc['terrain'][3]='.'*w;doc['props'][3]='--r'+doc['props'][3][3:]
        with self.assertRaisesRegex(ValueError,'阻挡'):world.validate_map_landings('Cave',layout,atlas)

    def test_semantic_world_tools_preserve_unrelated_content(self):
        from test_studio_audio_import import op
        before=world.read()['value'];location=dict(id='STUDIO_SEMANTIC',name='Haven',x=2,y=3,width=1,height=1,kind='city',maps=[])
        plan=content.preview(dict(operations=[op('world.region','new_region',name='New Region',fill=0),op('world.paint','new_region',material=1,rect=[1,2,3,4]),op('world.location','new_region',value=location)]))
        result=plan['drafts'][0]['value'];self.assertEqual(result['regions'][:-1],before['regions'])
        region=result['regions'][-1];self.assertEqual(region['locations'],[location]);self.assertEqual(sum(region['cells']),9)
        content.save_batch(plan['drafts']);self.assertEqual(world.read()['value'],result)
        with self.assertRaises(FileExistsError):content.preview(dict(operations=[op('world.location','new_region',value=location)]))
        replacement=dict(location,x=5)
        plan=content.preview(dict(operations=[op('world.location','kanto',value=replacement,replace=True)]))
        result=plan['drafts'][0]['value'];self.assertEqual(result['regions'][-1]['locations'],[])
        self.assertEqual(next(r for r in result['regions'] if r['id']=='kanto')['locations'][-1],replacement)
        for operation in [op('world.paint','new_region',material=5,points=[[0,0]]),op('world.paint','new_region',material=1,points=[[20,0]]),op('world.region','new_region',name='Oops',fill=2),op('world.location','missing',value=location)]:
            with self.assertRaises(ValueError):content.preview(dict(operations=[operation]))
    def test_ai_world_map_and_new_map_save_atomically(self):
        from test_studio_audio_import import op
        value=copy.deepcopy(world.read()['value']);before=world.path().read_bytes()
        value['regions'][0]['cells'][0]=4
        value['regions'][0]['locations'].append(dict(id='STUDIO_AI_HAVEN',name='AI Haven',x=1,y=1,width=1,height=1,kind='city',maps=['Custom_AI_Haven']))
        plan=content.preview(dict(operations=[op('map.create','Custom_AI_Haven',template='PalletTown',width=12,height=10,fill=0x3001),op('world.replace','overview',value=value)]))
        self.assertEqual(world.path().read_bytes(),before)
        save=world.save
        def fail(*args):save(*args);raise OSError('late world failure')
        with patch.object(world,'save',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        self.assertEqual(world.path().read_bytes(),before);self.assertNotIn('Custom_AI_Haven',studio.map_registry())
        content.save_batch(list(reversed(plan['drafts'])))
        self.assertEqual(world.read()['value'],value)
        self.assertIn('Custom_AI_Haven',studio.map_registry())
        with self.assertRaises(FileExistsError):content.save_batch(plan['drafts'])
    def test_ai_world_map_preserves_drafts_and_rejects_invalid_bindings(self):
        from test_studio_audio_import import op
        saved=content.read_target('world-maps','overview');value=copy.deepcopy(saved['value']);value['regions'][0]['name']='Draft Region'
        context=dict(saved,value=value)
        result=content.preview(dict(operations=[op('world.replace','overview',value=value)]),context)
        self.assertEqual(result['drafts'][0]['before'],value)
        value['regions'][0]['locations'].append(dict(id='STUDIO_BAD',name='Bad',x=1,y=1,width=1,height=1,kind='city',maps=['MissingMap']))
        with self.assertRaises(ValueError):content.preview(dict(operations=[op('world.replace','overview',value=value)]))
        with self.assertRaises(ValueError):content.read_target('world-maps','bad-id')
    def test_world_roundtrip_bounds_bindings_and_preserve_fly(self):
        self.create();r=world.read();v=copy.deepcopy(r['value']);w=v['regions'][1]
        w['cells'][0]=3;w['locations'].append(dict(id='CUSTOM_PLACE',name='TEST PLACE',x=1,y=1,width=2,height=1,kind='landmark',maps=['Custom_Test']))
        saved=world.save(v,r['revision']);self.assertEqual(saved['value'],v)
        with self.assertRaises(FileExistsError):world.save(v,r['revision'])
        bad=copy.deepcopy(v);bad['regions'][1]['locations'][-1]['width']=20
        with self.assertRaisesRegex(ValueError,'超出'):world.save(bad,saved['revision'])
        bad=copy.deepcopy(v);bad['regions'][0]['locations'].pop(0)
        with self.assertRaisesRegex(ValueError,'飞行地点'):world.save(bad,saved['revision'])
        bad=copy.deepcopy(v);bad['regions'][1]['locations'][0]['maps'].append('Custom_Test')
        with self.assertRaisesRegex(ValueError,'重复'):world.save(bad,saved['revision'])

if __name__=='__main__':unittest.main()
