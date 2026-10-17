import copy,json,unittest
from PIL import Image
import firered_studio as studio,studio_assets,studio_door_art as doors,studio_battle_art
import studio_content_tools as content
import test_studio_record_removal as fixtures
from studio_cave_mounts import BytesResource


def expected(studio,spec,info,frame):
    raw=spec['path'].read_bytes();pal=__import__('studio_map_palettes').raw(info);h=spec['height'];image=Image.new('RGBA',(16,h))
    for y in range(h):
        for x in range(16):
            ink=raw[(frame*h+y)*16+x]&15
            if ink:
                bank=spec['banks'][y//8*2+x//8];offset=bank*64+ink*4;image.putpixel((x,y),tuple(pal[offset:offset+4]))
    return image


class DoorArtTests(unittest.TestCase):
    def test_native_single_double_and_multi_palette_copy_are_lossless(self):
        for name,block,above in [('PalletTown',1699,None),('CeladonCity_DepartmentStore_1F',1677,1669),('RocketHideout_B1F',1707,1699)]:
            info=studio.map_info(name);spec=doors.specifications(studio.ROOT)[block&1023]
            args=dict(map=name,block=block)
            if above is not None:args['above']=above
            b=doors.create(studio,'door_probe',args);binding=next(iter(b['door_animations'].values()))
            for frame,id in enumerate(binding['frames']):
                image=studio_battle_art.render(b,id)
                self.assertEqual(image.tobytes(),expected(studio,spec,info,frame).tobytes(),(name,frame))
            # Elevator source tables use all 1024 slots. Copy stays lossless,
            # while mounting must respect their real hardware budget. Exercise
            # assembly in a roomy independent base with the source colors.
            if 640+len(info['metatiles_secondary'].read_bytes())//16+len(b['metatiles'])>1024:
                with self.assertRaisesRegex(ValueError,'metatile 已满'):studio_assets.compile_mounts(info,[],[b])
            target=dict(studio.map_info('PalletTown'),tiles=BytesResource(studio.map_info('PalletTown')['tiles'].read_bytes()[:640*64]),palettes=info['palettes'],metatiles_secondary=BytesResource(b''),attributes_secondary=BytesResource(b''))
            compiled=studio_assets.compile_mounts(target,[],[b]);d=compiled['graphics']['doors'][0];self.assertEqual(d['frame_h'],spec['height']);self.assertEqual(d['sliding'],spec['sliding'])
            palettes=bytearray(info['palettes'].read_bytes())
            for p in compiled['graphics']['palettes']:palettes[p['bank']*64:(p['bank']+1)*64]=bytes(v for c in p['colors'] for v in c)
            for frame in range(3):
                image=Image.new('RGBA',(16,d['frame_h']))
                for y in range(d['frame_h']):
                    for x in range(16):
                        ink=d['pixels'][(frame*d['frame_h']+y)*16+x]
                        if ink:
                            offset=d['palettes'][y//8*2+x//8]*64+ink*4;image.putpixel((x,y),tuple(palettes[offset:offset+4]))
                self.assertEqual(image.tobytes(),expected(studio,spec,info,frame).tobytes())
            if name=='RocketHideout_B1F':self.assertGreater(len(set(spec['banks'])),1)

    def test_johto_wooden_double_copy_and_reference_guards(self):
        info=studio.map_info('Johto_VioletCity');raw=info['map'].read_bytes();blocks=[int.from_bytes(raw[i:i+2],'little')for i in range(0,len(raw),2)];specs=doors.specifications(studio.ROOT,True);index=next(i for i,b in enumerate(blocks)if b&1023 in specs and i>=info['width']);block=blocks[index]
        b=doors.create(studio,'wooden_door',dict(map='Johto_VioletCity',block=block,above=blocks[index-info['width']]))
        binding=next(iter(b['door_animations'].values()))
        for frame,id in enumerate(binding['frames']):self.assertEqual(studio_battle_art.render(b,id).tobytes(),expected(studio,specs[block&1023],info,frame).tobytes())
        for mutate in [lambda v:v['prefabs'].pop(),lambda v:next(m for m in v['metatiles'] if m['id']==v['source_resource']['door_metatile']).update(behavior=0),lambda v:v['prefabs'][1].update(width=2,cells=v['prefabs'][1]['cells']*2),lambda v:v['metatiles'][-1]['tiles'].__setitem__(4,copy.deepcopy(v['metatiles'][-1]['tiles'][0]))]:
            broken=copy.deepcopy(b);mutate(broken)
            with self.assertRaises(ValueError):studio_assets.validate(broken)
        unbound=doors.bind(b,dict(metatile=b['source_resource']['door_metatile'],frames=None,sliding=False));self.assertFalse(unbound['door_animations']);self.assertTrue(b['door_animations'])


class DoorAuthoringTests(unittest.TestCase):
    setUp=fixtures.RecordRemovalTests.setUp
    tearDown=fixtures.RecordRemovalTests.tearDown
    op=fixtures.RecordRemovalTests.op
    def test_tools_mount_save_snapshot_removal_and_unbind(self):
        plan=dict(operations=[self.op('assets.copy-door','new_door',map='PalletTown',block=1699),self.op('assets.recolor','new_door',palette_index=1,colors={'6':'#b833dd'}),self.op('map.create','Custom_Door_Probe',template='PalletTown',width=16,height=14,fill=12289),self.op('map.mount','Custom_Door_Probe',asset='new_door'),self.op('map.stamp','Custom_Door_Probe',prefab='new_door:closed',x=7,y=6)])
        plan['operations'].extend([self.op('map.create','Custom_Cave_Door',kind='cave',width=16,height=14),self.op('map.mount','Custom_Cave_Door',asset='new_door'),self.op('map.stamp','Custom_Cave_Door',prefab='new_door:closed',x=7,y=6),self.op('warp.connect','Custom_Cave_Door',destination='Custom_Door_Probe',x=7,y=6,dest_x=7,dest_y=6)])
        result=content.preview(plan);content.save_batch(result['drafts']);layer=studio.studio_layouts.entry(self.root,'Custom_Door_Probe');self.assertEqual(len(layer['graphics']['doors']),1);saved=copy.deepcopy(layer)
        source=studio.studio_layouts.entry(self.root,'Custom_Cave_Door');self.assertEqual(len(source['graphics']['doors']),1)
        import studio_cave_mounts
        doc=source['source_document'];studio_cave_mounts.protect(doc,dict(warps=[dict(x=7,y=6)]))
        with self.assertRaisesRegex(ValueError,'NPC'):
            studio_cave_mounts.protect(doc,dict(objects=[dict(x=7,y=6)]))
        plain=copy.deepcopy(doc);plain['custom_tilesets'][0]['door_animations']={};plain['custom_tilesets'][0]['metatiles'][0]['behavior']=0
        with self.assertRaisesRegex(ValueError,'出口格'):
            studio_cave_mounts.protect(plain,dict(warps=[dict(x=7,y=6)]))
        with self.assertRaisesRegex(ValueError,'三个已存在'):
            content.preview(dict(operations=[self.op('assets.remove-item','new_door',kind='prefabs',id='opening_0')]))
        result=content.preview(dict(operations=[self.op('assets.bind-door','new_door',metatile='metatile_0',frames=None,sliding=False)]));content.save_batch(result['drafts'])
        self.assertEqual(studio.studio_layouts.entry(self.root,'Custom_Door_Probe'),saved,'saved map keeps its own door animation snapshot')
        content.save_batch(content.preview(dict(operations=[self.op('map.mount','Custom_Door_Probe',asset='new_door')]))['drafts'])
        self.assertFalse(studio.studio_layouts.entry(self.root,'Custom_Door_Probe')['graphics'].get('doors'))


if __name__=='__main__':unittest.main()
