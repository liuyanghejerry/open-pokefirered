import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import test_studio_authoring_transactions as transactions

class NpcPreview(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def bundle(self,target='OBJ_EVENT_GFX_FAT_MAN'):
        return dict(version=1,id='npc-preview-art',name='NPC',palette=['#000000','#173B59']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='person',name='Person',width=16,height=32,frames=[[1]*512 for _ in range(3)],npc_graphics=target)])

    def test_ai_contract_matches_accepted_npc_dimensions(self):
        import studio_assets
        contract=a.schema(preview=False)['npc_sprite_contract']
        self.assertEqual(contract['sizes'],[[16,16],[16,32],[32,32]])
        self.assertEqual(contract['frames'],[3,9])
        for width,height in contract['sizes']:
            for count in contract['frames']:
                with self.subTest(size=(width,height),frames=count):
                    bundle=self.bundle()
                    bundle['sprites'][0].update(width=width,height=height,frames=[[1]*(width*height) for _ in range(count)])
                    studio_assets.validate(bundle)
        for width,height,count in [(32,16,3),(16,32,4),(32,32,1)]:
            with self.subTest(invalid=(width,height,count)):
                bundle=self.bundle()
                bundle['sprites'][0].update(width=width,height=height,frames=[[1]*(width*height) for _ in range(count)])
                with self.assertRaises(ValueError):studio_assets.validate(bundle)

    def test_wide_npc_preview_and_saved_resource_keep_frame_stride(self):
        import studio_resources as resources
        import test_studio_resources as images
        bundle=self.bundle('OBJ_EVENT_GFX_STUDIO_WIDE')
        sprite=bundle['sprites'][0];sprite['width']=32
        sprite['frames']=[[0 if x<16 else frame+1 for y in range(32) for x in range(32)] for frame in range(3)]
        ops=[dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        projected=a.projected_npc_preview(ops)['npc_assets']
        self.assertEqual(projected['tilesets'][0]['sprites'][0]['width'],32)
        a.save(dict(operations=ops),a.read()['revision'])
        for direction,ink in [('DOWN',1),('UP',2),('LEFT',3),('RIGHT',3)]:
            card=resources.npc_sprites(self.root,{'objects':[dict(x=4,y=4,graphics_id=sprite['npc_graphics'],movement_type='MOVEMENT_TYPE_FACE_'+direction)]})[0]
            image=images.decode(card);self.assertEqual(image.size,(32,32))
            opaque_x=0 if direction=='RIGHT' else 31
            self.assertEqual(image.getpixel((opaque_x,10))[3],255)
            self.assertEqual(image.getpixel((31-opaque_x,10))[3],0)
            expected=tuple(int(bundle['palette'][ink][i:i+2],16) for i in (1,3,5))
            self.assertEqual(image.getpixel((opaque_x,10))[:3],expected)

    def test_final_pixels_and_scope_are_owned_and_read_only(self):
        bundle=self.bundle();ops=[dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        before=a.read()['revision'];original=copy.deepcopy(ops)
        result=a.projected_npc_preview(ops)['npc_assets']
        self.assertEqual(result['authoritative_npcs'],['fat_man'])
        self.assertEqual(result['tilesets'][0]['sprites'][0]['frames'],bundle['sprites'][0]['frames'])
        result['tilesets'][0]['sprites'][0]['frames'][0][0]=0
        self.assertEqual(ops,original);self.assertEqual(a.read()['revision'],before)
        self.assertFalse((self.root/'assets/editor/tilesets.json').exists())

    def test_removed_and_reassigned_bindings_keep_old_scope(self):
        bundle=self.bundle();a.save(dict(operations=[dict(action='create',table='assets',id=bundle['id'],value=bundle)]),a.read()['revision'])
        before=a.read()['revision'];changed=copy.deepcopy(bundle);changed['sprites'][0]['npc_graphics']='OBJ_EVENT_GFX_WOMAN_1'
        result=a.projected_npc_preview([dict(action='put',table='assets',id=bundle['id'],value=changed)])['npc_assets']
        self.assertEqual(result['authoritative_npcs'],['fat_man','woman_1'])
        self.assertEqual(result['tilesets'][0]['sprites'][0]['npc_graphics'],'OBJ_EVENT_GFX_WOMAN_1')
        changed['sprites'][0].pop('npc_graphics')
        removed=a.projected_npc_preview([dict(action='put',table='assets',id=bundle['id'],value=changed)])['npc_assets']
        self.assertEqual(removed,dict(tilesets=[],authoritative_npcs=['fat_man']))
        self.assertEqual(a.read()['revision'],before)

    def test_silent_warp_script_is_accepted_with_assets(self):
        bundle=self.bundle();script='Studio_Npc_Preview_Trip'
        ops=[dict(action='create',table='assets',id=bundle['id'],value=bundle),dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['warpsilent',['MAP_PALLET_TOWN','8','8']],['end',[]]]}))]
        self.assertEqual(a.projected_npc_preview(ops)['npc_assets']['authoritative_npcs'],['fat_man'])
        ops[1]['value']['stmts'][script][0][1].pop()
        with self.assertRaisesRegex(ValueError,'参数数量'):a.projected_npc_preview(ops)

    def test_invalid_palette_rejected_and_unbound_generic_art_omitted(self):
        bundle=self.bundle();bundle['sprites'][0].pop('npc_graphics')
        ops=[dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        self.assertEqual(a.projected_npc_preview(ops)['npc_assets'],dict(tilesets=[],authoritative_npcs=[]))
        bundle['sprites'][0]['npc_graphics']='OBJ_EVENT_GFX_FAT_MAN';bundle['sprites'][0]['frames'][0][0]=16
        with self.assertRaises(ValueError):a.projected_npc_preview(ops)

if __name__=='__main__':unittest.main()
