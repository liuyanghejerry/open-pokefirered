import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest

import firered_studio as studio
import studio_authoring as authoring
import studio_content_tools as content
import test_studio_authoring_transactions as fixtures
from test_studio_content import bundle


def tool(name, target, **args):
    return dict(tool=name,target=target,args_json=json.dumps(args))


class ProjectedTerrainTests(unittest.TestCase):
    setUp = fixtures.ContentTransactionTests.setUp
    tearDown = fixtures.ContentTransactionTests.tearDown

    def base(self):
        return [dict(action='create',table='maps',id='Studio_Terrain_Draft',
                     value=dict(template_map='PalletTown',width=12,height=10,fill=0x3001))]

    def test_create_paint_resize_and_save_share_one_transaction(self):
        ops=self.base()
        npc=copy.deepcopy(authoring.snapshot()['events']['PalletTown']['objects'][0])
        npc.update(local_id='STUDIO_PAINT_NPC',x=5,y=5)
        ops.append(dict(action='put',table='events',id='Studio_Terrain_Draft',
                        value=dict(objects=[npc],warps=[],coord_events=[],bg_events=[],connections=[])))
        plan=dict(operations=[tool('content.batch','project',operations=ops),
                              tool('map.paint','Studio_Terrain_Draft',brush='pond',rect=[3,3,7,7]),
                              tool('map.resize','Studio_Terrain_Draft',width=14,height=10,fill=0x3001)])
        before={p:p.read_bytes() for p in (self.root/'assets').rglob('*.json')}
        result=content.preview(plan)
        self.assertEqual(len(result['drafts']),1)
        operations=result['drafts'][0]['value']['operations']
        view=authoring.preview_map(operations,'Studio_Terrain_Draft')
        self.assertEqual((view['width'],view['height']),(14,10))
        self.assertEqual(view['blocks'][5*14+5],0x3001,'NPC tile must be protected')
        self.assertNotEqual(view['blocks'][4*14+4],0x3001)
        self.assertEqual(before,{p:p.read_bytes() for p in (self.root/'assets').rglob('*.json')})
        self.assertNotIn('Studio_Terrain_Draft',studio.map_registry())
        content.save_batch(result['drafts'])
        saved=studio.read_map('Studio_Terrain_Draft')
        self.assertEqual(saved['blocks'],view['blocks'])
        self.assertEqual(saved['events']['objects'][0]['local_id'],'STUDIO_PAINT_NPC')

    def test_unsaved_context_mounts_and_stamps_same_batch_bundle(self):
        ops=self.base()+[dict(action='create',table='assets',id='test_pack',value=bundle())]
        initial=content.preview(dict(operations=[tool('content.batch','project',operations=ops)]))
        context={'drafts':initial['drafts']}
        result=content.preview(dict(operations=[tool('map.mount','Studio_Terrain_Draft',asset='test_pack'),
            tool('map.stamp','Studio_Terrain_Draft',prefab='test_pack:house',x=2,y=2)]),context)
        rendered=authoring.preview_map(result['drafts'][0]['value']['operations'],'Studio_Terrain_Draft')
        self.assertEqual(rendered['blocks'][2*12+2]&1023,1023)
        self.assertEqual(rendered['blocks'][2*12+3]&1023,1023)
        self.assertEqual(initial['drafts'][0]['value']['operations'],ops,'context must not be mutated')
        self.assertEqual(result['drafts'][0]['before'],initial['drafts'][0]['value'],
                         'apply conflict checks must compare with the actual unsaved context')
        stale=copy.deepcopy(context);stale['drafts'][0]['revision']='stale'
        with self.assertRaises(FileExistsError):
            content.preview(dict(operations=[tool('map.paint','Studio_Terrain_Draft',brush='grass',rect=[0,0,1,1])]),stale)

    def test_connected_paths_recompute_both_pending_maps(self):
        a,b='Studio_Seam_A','Studio_Seam_B'
        ops=[dict(action='create',table='maps',id=n,value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001)) for n in (a,b)]
        for name,target,direction in ((a,b,'right'),(b,a,'left')):
            ops.append(dict(action='put',table='events',id=name,value=dict(objects=[],warps=[],coord_events=[],bg_events=[],connections=[dict(direction=direction,offset=0,map_name=target)])))
        plan=dict(operations=[tool('content.batch','project',operations=ops)]+[tool('map.paint',n,brush='path',rect=[0,2,7,5]) for n in (a,b)])
        initial=content.preview(plan)
        result=content.preview(dict(operations=[tool('map.reconnect',a,brush='path')]),{'drafts':initial['drafts']})
        self.assertEqual(len(result['drafts']),1)
        before=authoring.preview_map(initial['drafts'][0]['value']['operations'],a)
        after=authoring.preview_map(result['drafts'][0]['value']['operations'],a)
        self.assertNotEqual(before['blocks'][3*8+7],after['blocks'][3*8+7])
        self.assertEqual(before['blocks'][3*8+3],after['blocks'][3*8+3])
        self.assertEqual(result['drafts'][0]['before'],initial['drafts'][0]['value'])
        content.save_batch(result['drafts'])
        self.assertEqual(studio.read_map(a)['blocks'],after['blocks'])
        again=content.preview(dict(operations=[tool('map.reconnect',a,brush='path')]))
        self.assertEqual(again['drafts'][0]['value']['operations'][0]['value']['blocks'],after['blocks'],'saved edges are already connected')

    def test_project_patch_resolves_same_proposal_species_and_rejects_missing(self):
        trainer=copy.deepcopy(next(t for t in authoring.snapshot()['tables']['trainers'] if t.get('party')))
        trainer['id']='STUDIO_DRAFT_TRAINER';trainer['party']=trainer['party'][:1]
        trainer['party'][0]['species']='PIDGEY'
        initial=content.preview(dict(operations=[tool('content.batch','project',operations=[dict(action='create',table='trainers',id='TRAINER_STUDIO_DRAFT_TRAINER',value=trainer)])]))
        context={'drafts':initial['drafts']}
        patch=tool('record.patch','project:content',path=['operations',0,'value','party',0,'species'],value='STUDIO_DRAFT_BIRD')
        with self.assertRaises(ValueError):content.preview(dict(operations=[patch]),context)
        species=copy.deepcopy(content.read_target('pokemon','PIDGEY')['value']);species['species']['name']='STUDIO_DRAFT_BIRD'
        result=content.preview(dict(operations=[patch,tool('content.batch','project',operations=[dict(action='create',table='pokemon',id='STUDIO_DRAFT_BIRD',value=species)])]),context)
        self.assertEqual(initial['drafts'][0]['value']['operations'][0]['value']['party'][0]['species'],'PIDGEY')
        self.assertEqual(result['drafts'][0]['before'],initial['drafts'][0]['value'])
        content.save_batch(result['drafts'])
        self.assertEqual(next(t for t in authoring.snapshot()['tables']['trainers'] if t['id']=='STUDIO_DRAFT_TRAINER')['party'][0]['species'],'STUDIO_DRAFT_BIRD')

    def test_maze_pending_create_preserves_context_and_saves(self):
        ops=self.base();ops[0]['value'].update(width=22,height=22)
        initial=content.preview(dict(operations=[tool('content.batch','project',operations=ops)]))
        context={'drafts':initial['drafts']};before=copy.deepcopy(context)
        plan=dict(operations=[tool('map.maze','Studio_Terrain_Draft',brush='forest',rect=[2,2,19,19],seed=0)])
        result=content.preview(plan,context)
        self.assertEqual(context,before)
        view=authoring.preview_map(result['drafts'][0]['value']['operations'],'Studio_Terrain_Draft')
        self.assertNotEqual(view['blocks'],[0x3001]*484)
        self.assertEqual(result['drafts'][0]['before'],initial['drafts'][0]['value'])
        self.assertNotIn('Studio_Terrain_Draft',studio.map_registry())
        content.save_batch(result['drafts'])
        self.assertEqual(studio.read_map('Studio_Terrain_Draft')['blocks'],view['blocks'])

    def test_maze_rejects_pending_event_and_invalid_inputs(self):
        ops=self.base();ops[0]['value'].update(width=22,height=22)
        npc=copy.deepcopy(authoring.snapshot()['events']['PalletTown']['objects'][0]);npc.update(x=3,y=20)
        ops.append(dict(action='put',table='events',id='Studio_Terrain_Draft',value=dict(objects=[npc],warps=[],coord_events=[],bg_events=[],connections=[])))
        with self.assertRaisesRegex(ValueError,'包含事件'):
            content.preview(dict(operations=[tool('content.batch','project',operations=ops),tool('map.maze','Studio_Terrain_Draft',brush='forest',rect=[2,2,19,19],seed=42)]))
        for args in [dict(brush='forest',rect=[0,0,9,9],seed=True),dict(brush='forest',rect=[0,0,9,9],seed=-1),dict(brush='forest',rect=[0,0,9,9],seed=1,floor=1),dict(brush='forest',rect=[0,0,99,99],seed=1)]:
            with self.assertRaises(ValueError):
                content.preview(dict(operations=[tool('map.maze','PalletTown',**args)]))
        self.assertNotIn('Studio_Terrain_Draft',studio.map_registry())

    def test_project_read_pending_map_text_and_stale_context(self):
        ops=self.base()+[dict(action='create',table='texts',id='Studio_Reading_Text',value='DRAFT$')]
        npc=copy.deepcopy(authoring.snapshot()['events']['PalletTown']['objects'][0]);npc.update(x=4,y=4)
        ops.append(dict(action='put',table='events',id='Studio_Terrain_Draft',value=dict(objects=[npc],warps=[],coord_events=[],bg_events=[],connections=[])))
        initial=content.preview(dict(operations=[tool('content.batch','project',operations=ops)]))
        context={'drafts':initial['drafts']};before=copy.deepcopy(context)
        result=content.read_project_target('maps','Studio_Terrain_Draft',context)
        self.assertEqual((result['value']['width'],result['value']['height']),(12,10))
        self.assertEqual(result['value']['events']['objects'][0]['x'],4)
        self.assertTrue(result['value']['terrain']);self.assertNotIn('atlas',result['value'])
        self.assertTrue(all('image' not in n for n in result['value']['npcs']))
        self.assertEqual(content.read_project_target('texts','Studio_Reading_Text',context)['value'],'DRAFT$')
        self.assertEqual(context,before)
        deleted=copy.deepcopy(context)
        deleted['drafts'][0]['value']['operations'].append(dict(action='delete',table='texts',id='Studio_Reading_Text'))
        with self.assertRaises(ValueError):content.read_project_target('texts','Studio_Reading_Text',deleted)
        stale=copy.deepcopy(context);stale['drafts'][0]['revision']='stale'
        with self.assertRaises(FileExistsError):content.read_project_target('texts','Studio_Reading_Text',stale)
        with self.assertRaises(ValueError):content.read_project_target('texts','Studio_Absent_Text',context)
        standalone=copy.deepcopy(context);standalone['drafts'].append(dict(table='maps',id='Studio_Terrain_Draft',revision='new',value={}))
        with self.assertRaisesRegex(ValueError,'独立编辑草稿'):content.read_project_target('maps','Studio_Terrain_Draft',standalone)
        self.assertNotIn('Studio_Terrain_Draft',studio.map_registry())

    def test_ai_building_stretches_pending_native_and_mounted_prefabs(self):
        ops=self.base()
        (self.root/'assets/editor/prefabs.json').write_bytes((self.real/'assets/editor/prefabs.json').read_bytes())
        native=content.preview(dict(operations=[tool('content.batch','project',operations=ops),tool('map.building','Studio_Terrain_Draft',prefab='真新镇住宅',rect=[1,1,10,8])]))
        native_view=authoring.preview_map(native['drafts'][0]['value']['operations'],'Studio_Terrain_Draft')
        self.assertEqual(sum((b&1023) in native_view['door_tiles'] for b in native_view['blocks']),1)
        pack=bundle();pack['prefabs']=[dict(id='house',name='House',width=4,height=5,cells=['floor']*20)]
        door=copy.deepcopy(pack['metatiles'][0]);door.update(id='door',name='Door',behavior=0x69)
        pack['metatiles'].append(door);pack['prefabs'][0]['cells'][17]='door'
        ops.append(dict(action='create',table='assets',id=pack['id'],value=pack))
        initial=content.preview(dict(operations=[tool('content.batch','project',operations=ops),tool('map.mount','Studio_Terrain_Draft',asset=pack['id'])]))
        context={'drafts':initial['drafts']};before=copy.deepcopy(context)
        info=content.read_project_target('maps','Studio_Terrain_Draft',context)['value']
        prefab=next(p for p in info['prefabs']['items'] if p['name']=='test_pack:house')
        door_id=prefab['pattern']['cells'][17]&1023
        self.assertIn(door_id,info['door_tiles'])
        result=content.preview(dict(operations=[tool('map.building','Studio_Terrain_Draft',prefab='test_pack:house',rect=[1,1,10,8])]),context)
        view=authoring.preview_map(result['drafts'][0]['value']['operations'],'Studio_Terrain_Draft')
        self.assertEqual(sum((b&1023)==door_id for b in view['blocks']),1)
        self.assertEqual(view['blocks'][8*12+6]&1023,door_id)
        self.assertEqual(view['blocks'][0],0x3001)
        self.assertEqual(context,before)
        content.save_batch(result['drafts'])
        self.assertEqual(studio.read_map('Studio_Terrain_Draft')['blocks'],view['blocks'])

    def test_ai_building_rejects_small_rect_and_pending_event(self):
        (self.root/'assets/editor/prefabs.json').write_bytes((self.real/'assets/editor/prefabs.json').read_bytes())
        ops=self.base()
        npc=copy.deepcopy(authoring.snapshot()['events']['PalletTown']['objects'][0]);npc.update(x=4,y=4)
        ops.append(dict(action='put',table='events',id='Studio_Terrain_Draft',value=dict(objects=[npc],warps=[],coord_events=[],bg_events=[],connections=[])))
        context={'drafts':content.preview(dict(operations=[tool('content.batch','project',operations=ops)]))['drafts']}
        for rect,reason in [([1,1,9,8],'包含事件'),([1,1,3,3],'小于')]:
            with self.assertRaisesRegex(ValueError,reason):content.preview(dict(operations=[tool('map.building','Studio_Terrain_Draft',prefab='真新镇住宅',rect=rect)]),context)
        with self.assertRaises(ValueError):content.preview(dict(operations=[tool('map.building','Studio_Terrain_Draft',prefab='真新镇住宅',rect=[-1,0,10,8])]),context)
        self.assertNotIn('Studio_Terrain_Draft',studio.map_registry())

    def test_project_map_images_compare_unsaved_before_and_final_after(self):
        initial=content.preview(dict(operations=[tool('content.batch','project',operations=self.base())]))
        first=initial['drafts'][0]['map_reviews'][0]
        self.assertIsNone(first['before']);self.assertEqual(first['after']['width'],12)
        context={'drafts':initial['drafts']};before=copy.deepcopy(context)
        result=content.preview(dict(operations=[tool('map.paint','Studio_Terrain_Draft',brush='pond',rect=[2,2,7,7])]),context)
        review=result['drafts'][0]['map_reviews'][0]
        self.assertEqual(review['before']['image'],first['after']['image'])
        self.assertNotEqual(review['before']['image'],review['after']['image'])
        self.assertFalse(review['after']['downsampled'])
        self.assertEqual(context,before)
        self.assertNotIn('Studio_Terrain_Draft',studio.map_registry())
        import base64,io
        from PIL import Image
        im=Image.open(io.BytesIO(base64.b64decode(review['after']['image'].split(',')[1])))
        self.assertEqual(im.size,(192,160))

    def test_ai_smartpath_pending_preset_attributes_and_event_protection(self):
        pack=bundle();pack['metatiles']=[{**copy.deepcopy(pack['metatiles'][0]),'id':f'edge{i}','collision':3} for i in range(9)]
        pack['prefabs']=[dict(id='road',name='Road',width=3,height=3,cells=[f'edge{i}' for i in range(9)])]
        pack['prefabs'].append(dict(id='small',name='Small',width=2,height=1,cells=['edge0','edge1']))
        ops=self.base();ops[0]['value']['blocks']=[0x3001]*120;ops[0]['value']['blocks'][4*12+9]=0x1000|299
        ops.append(dict(action='create',table='assets',id=pack['id'],value=pack))
        npc=copy.deepcopy(authoring.snapshot()['events']['PalletTown']['objects'][0]);npc.update(x=5,y=5)
        ops.append(dict(action='put',table='events',id='Studio_Terrain_Draft',value=dict(objects=[npc],warps=[],coord_events=[],bg_events=[],connections=[])))
        initial=content.preview(dict(operations=[tool('content.batch','project',operations=ops),tool('map.mount','Studio_Terrain_Draft',asset=pack['id'])]))
        context={'drafts':initial['drafts']};before=copy.deepcopy(context)
        info=content.read_project_target('maps','Studio_Terrain_Draft',context)['value']
        pattern=next(p['pattern'] for p in info['prefabs']['items'] if p['name']=='test_pack:road')
        for attributes in (False,True):
            result=content.preview(dict(operations=[tool('map.smartpath','Studio_Terrain_Draft',prefab='test_pack:road',points=[[2,2],[4,2],[4,4]],copy_attributes=attributes)]),context)
            view=authoring.preview_map(result['drafts'][0]['value']['operations'],'Studio_Terrain_Draft')
            self.assertEqual(view['blocks'][2*12+2]&1023,pattern['cells'][0]&1023)
            self.assertEqual(view['blocks'][2*12+5]&1023,pattern['cells'][2]&1023)
            self.assertEqual(view['blocks'][2*12+2]&0xc00,0xc00 if attributes else 0)
            self.assertEqual(view['blocks'][5*12+5]&0xfc00,0x3000)
            if attributes:self.assertEqual(view['blocks'][5*12+5],0x3001)
            self.assertEqual(view['events'],info['events'])
            self.assertEqual(view['blocks'][4*12+9],0x1000|299)
        self.assertEqual(context,before)
        for args in [dict(points=[],copy_attributes=False),dict(points=[[2,2]],rect=[2,2,3,3]),dict(points=[[2,2]],copy_attributes=1),dict(points=[[-1,0]])]:
            with self.assertRaises(ValueError):content.preview(dict(operations=[tool('map.smartpath','Studio_Terrain_Draft',prefab='test_pack:road',**args)]),context)
        with self.assertRaisesRegex(ValueError,'3×3'):content.preview(dict(operations=[tool('map.smartpath','Studio_Terrain_Draft',prefab='test_pack:small',points=[[2,2]])]),context)
        content.save_batch(result['drafts'])
        self.assertEqual(studio.read_map('Studio_Terrain_Draft')['blocks'],view['blocks'])

    def test_event_only_project_opens_map_with_pending_npc(self):
        events=copy.deepcopy(authoring.snapshot()['events']['PalletTown']);events['objects'][0].update(x=4,y=4)
        original=studio.read_map('PalletTown')
        result=authoring.preview_map([dict(action='put',table='events',id='PalletTown',value=events)],'PalletTown')
        self.assertTrue(result['draft_map']);self.assertEqual(result['blocks'],original['blocks'])
        self.assertEqual(result['events']['objects'][0]['x'],4)
        self.assertTrue(any(n['x']==4 and n['y']==4 for n in result['npcs']))
        self.assertEqual(studio.read_map('PalletTown')['events'],original['events'])

    def test_ai_map_attributes_preserve_art_and_reject_event_collision(self):
        ops=self.base();npc=copy.deepcopy(authoring.snapshot()['events']['PalletTown']['objects'][0]);npc.update(x=5,y=5)
        ops.append(dict(action='put',table='events',id='Studio_Terrain_Draft',value=dict(objects=[npc],warps=[],coord_events=[],bg_events=[],connections=[])))
        initial=content.preview(dict(operations=[tool('content.batch','project',operations=ops)]));context={'drafts':initial['drafts']};before=copy.deepcopy(context)
        result=content.preview(dict(operations=[tool('map.attributes','Studio_Terrain_Draft',rect=[1,1,2,2],collision=3,elevation=5),tool('map.attributes','Studio_Terrain_Draft',points=[[1,1]],elevation=7)]),context)
        view=authoring.preview_map(result['drafts'][0]['value']['operations'],'Studio_Terrain_Draft')
        self.assertTrue(all(b&1023==1 for b in view['blocks']))
        self.assertEqual(view['blocks'][13],0x7c01);self.assertEqual(view['blocks'][14],0x5c01)
        self.assertEqual(view['blocks'][5*12+5],0x3001)
        diff=result['drafts'][0]['map_reviews'][0]
        self.assertEqual(diff['changes'],dict(tiles=0,collision=4,elevation=4,added=0,removed=0))
        self.assertEqual(diff['before']['image'],diff['after']['image'],'attributes do not repaint art')
        with self.assertRaisesRegex(ValueError,'事件格碰撞'):content.preview(dict(operations=[tool('map.attributes','Studio_Terrain_Draft',points=[[1,1],[5,5]],collision=3)]),context)
        self.assertEqual(context,before)
        for args in [dict(points=[[1,1]],collision=True),dict(points=[[1,1]],collision=4),dict(points=[[1,1]],elevation=16),dict(points=[[1,1]],elevation=1.5),dict(points=[] ,collision=0),dict(points=[[1,1]]),dict(rect=[-1,0,1,1],collision=0)]:
            with self.assertRaises(ValueError):content.preview(dict(operations=[tool('map.attributes','Studio_Terrain_Draft',**args)]),context)
        content.save_batch(result['drafts'])
        self.assertEqual(studio.read_map('Studio_Terrain_Draft')['blocks'],view['blocks'])

    def test_projected_event_prevents_cropping(self):
        ops=self.base()
        npc=copy.deepcopy(authoring.snapshot()['events']['PalletTown']['objects'][0]);npc.update(x=10,y=8)
        ops.append(dict(action='put',table='events',id='Studio_Terrain_Draft',value=dict(objects=[npc],warps=[],coord_events=[],bg_events=[],connections=[])))
        with self.assertRaises(ValueError):
            content.preview(dict(operations=[tool('content.batch','project',operations=ops),
                tool('map.resize','Studio_Terrain_Draft',width=4,height=4,fill=0x3001)]))
        self.assertNotIn('Studio_Terrain_Draft',studio.map_registry())


if __name__=='__main__':unittest.main()
