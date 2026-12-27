import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import struct
import unittest
import studio_authoring as a
import firered_studio as studio
import test_studio_authoring_transactions as transactions

class MapsPreview(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def test_successive_map_deltas_preserve_identity_and_save_final_geometry(self):
        name='Studio_Map_Delta'
        ops=[dict(action='create',table='maps',id=name,value=dict(template_map='PalletTown',width=4,height=4,fill=0x3001))]
        first=a.projected_maps_preview(ops,[name])['layouts'][name]
        value=dict(width=4,height=4,blocks=list(first['blocks']))
        value['blocks'][0]^=0x400
        ops.append(dict(action='put',table='maps',id=name,value=copy.deepcopy(value)))
        value['blocks'][1]^=0x400
        ops.append(dict(action='put',table='maps',id=name,value=copy.deepcopy(value)))
        before=a.read()['revision'];original=copy.deepcopy(ops)
        projected=a.projected_maps_preview(ops,[name])['layouts'][name]
        self.assertEqual(projected['blocks'],value['blocks'])
        self.assertEqual(a.read()['revision'],before);self.assertEqual(ops,original)
        with self.assertRaises(FileExistsError):a.plan([*ops,ops[0]])
        bad=copy.deepcopy(ops);bad[-1]['value']['blocks']=[]
        with self.assertRaises(ValueError):a.plan(bad)
        a.save(dict(operations=ops),before)
        final=a.projected_maps_preview([],[name])
        self.assertEqual(final['layouts'][name]['blocks'],value['blocks'])
        self.assertEqual(final['templates'][name],'PalletTown')

    def test_native_snapshot_and_input_validation(self):
        before=a.read()['revision'];info=studio.map_info('PalletTown')
        result=a.projected_maps_preview([],['MAP_PALLET_TOWN','PalletTown'])
        self.assertEqual(list(result['layouts']),['PalletTown'])
        self.assertEqual(bytes(result['layouts']['PalletTown']['assets']['tiles']),info['tiles'].read_bytes())
        self.assertEqual(result['templates']['PalletTown'],'PalletTown')
        self.assertEqual(a.read()['revision'],before)
        for maps in [None,[1],['MISSING'],['PalletTown']*129]:
            with self.assertRaises(ValueError):a.projected_maps_preview([],maps)

    def test_expanded_map_and_event_use_the_same_final_geometry(self):
        info=studio.map_info('PalletTown');layout=copy.deepcopy(studio.studio_layouts.effective(studio.ROOT,'PalletTown',info))
        width=layout['width'];height=layout['height'];floor=layout['blocks'][9*width+8]
        layout['width']=width+2
        layout['blocks']=[cell for y in range(height) for cell in layout['blocks'][y*width:(y+1)*width]+[floor,floor|0x400]]
        ops=transactions.ContentTransactionTests.operations(self)
        ops[-1]['value']['objects'][-1].update(x=width,y=9)
        ops.append(dict(action='put',table='maps',id='PalletTown',value=layout))
        before=a.read()['revision'];result=a.projected_maps_preview(ops,['PalletTown'])['layouts']['PalletTown']
        events=a.projected_events_preview(ops,['PalletTown'])['events']['PalletTown']
        self.assertEqual(result['width'],width+2);self.assertEqual(result['blocks'][9*(width+2)+width+1],floor|0x400)
        self.assertEqual(events['objects'][-1]['x'],width);self.assertEqual(a.read()['revision'],before)

    def test_settings_use_final_overrides_and_null_restores_native_defaults(self):
        import studio_map_settings as settings
        state=a.snapshot();base=settings.preview_settings(studio.ROOT,'PalletTown',state)
        ops=[dict(action='put',table='map_settings',id='PalletTown',value=dict(map_type='MAP_TYPE_INDOOR',battle_scene='MAP_BATTLE_SCENE_GYM',allow_running=False,allow_cycling=False,weather='WEATHER_RAIN',battle_weather='field',music='MUS_NONE'))]
        result=a.projected_maps_preview(ops,['PalletTown'])['layouts']['PalletTown']['settings']
        self.assertEqual(result['map_type'],'MAP_TYPE_INDOOR');self.assertEqual(result['weather'],3);self.assertFalse(result['allow_cycling']);self.assertEqual(result['battle_weather'],'field')
        self.assertEqual(result['default_music'],base['default_music'])
        ops.append(dict(action='create',table='maps',id='Studio_Defaults',value=dict(template_map='PalletTown',width=4,height=4,fill=0x3001)))
        child=a.projected_maps_preview(ops,['Studio_Defaults'])['layouts']['Studio_Defaults']['settings']
        self.assertEqual(child,base) # Parent's overrides are not inherited by saved template maps either.
        ops[0]['value']={key:None for key in ops[0]['value']}
        restored=a.projected_maps_preview(ops,['PalletTown'])['layouts']['PalletTown']['settings']
        self.assertEqual(restored,base)

    def test_flash_defaults_validation_and_saved_projection(self):
        before=a.read()['revision']
        ops=[dict(action='create',table='maps',id='Studio_Dark',value=dict(template_map='RockTunnel_1F',width=4,height=4,fill=0x3001)),
             dict(action='put',table='map_settings',id='RockTunnel_1F',value=dict(requires_flash=False)),
             dict(action='put',table='map_settings',id='PalletTown',value=dict(requires_flash=True))]
        result=a.projected_maps_preview(ops,['Studio_Dark','RockTunnel_1F','PalletTown'])['layouts']
        self.assertTrue(result['Studio_Dark']['settings']['requires_flash'])
        self.assertFalse(result['RockTunnel_1F']['settings']['requires_flash'])
        self.assertTrue(result['PalletTown']['settings']['requires_flash'])
        for bad in [0,1,'true',[],{}]:
            with self.assertRaises(ValueError):a.plan([dict(action='put',table='map_settings',id='PalletTown',value=dict(requires_flash=bad))])
        self.assertEqual(a.read()['revision'],before)
        a.save(dict(operations=ops),before)
        self.assertEqual(a.projected_maps_preview([],list(result))['layouts'],result)
        reset=[dict(action='put',table='map_settings',id=name,value=dict(requires_flash=None)) for name in ['Studio_Dark','RockTunnel_1F','PalletTown']]
        result=a.projected_maps_preview(reset,[o['id'] for o in reset])['layouts']
        self.assertTrue(result['Studio_Dark']['settings']['requires_flash']);self.assertTrue(result['RockTunnel_1F']['settings']['requires_flash'])
        self.assertFalse(result['PalletTown']['settings']['requires_flash'])

    def test_cave_projection_uses_compiled_layers_not_template_art(self):
        import studio_cave_model as model
        doc=model.new_cave_document('Studio_Preview_Cave',12,10)
        ops=[dict(action='create',table='maps',id=doc['id'],value=dict(template_map='MtMoon_1F',width=12,height=10,fill=12289,source_document=doc))]
        state=a.plan(ops,with_state=True)['state'];source=state['overlays']['maps'][doc['id']]
        result=a.projected_maps_preview(ops,[doc['id']])['layouts'][doc['id']]
        self.assertTrue(result['cave']);self.assertEqual(result['blocks'],source['blocks'])
        for key in result['assets']:self.assertEqual(result['assets'][key],source['cave_assets'][key+'.bin'])
        self.assertNotEqual(bytes(result['assets']['tiles']),studio.map_info('MtMoon_1F')['tiles'].read_bytes())

    def test_new_map_final_mounted_resources_and_isolation(self):
        bundle=dict(version=1,id='studio-floor',name='Floor',palette=['#000000','#ff0000']+['#ffffff']*14,
                    tiles=[dict(id='floor',name='Floor',pixels=[1]*64)],
                    metatiles=[dict(id='floor',name='Floor',tiles=[dict(tile='floor')]*4+[None]*4)],prefabs=[],sprites=[])
        ops=[dict(action='create',table='maps',id='Studio_Preview_Floor',value=dict(template_map='PalletTown',width=4,height=4,blocks=[0x33ff]*16,fill=0x3001,custom_tilesets=[dict(asset=bundle['id'])])),
             dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        original=copy.deepcopy(ops);before=a.read()['revision']
        result=a.projected_maps_preview(ops,['Studio_Preview_Floor']);layout=result['layouts']['Studio_Preview_Floor'];assets=layout['assets']
        self.assertEqual(result['templates']['Studio_Preview_Floor'],'PalletTown')
        self.assertEqual(layout['blocks'],[0x33ff]*16)
        self.assertEqual(len(assets['metatiles_secondary']),384*16)
        entry=struct.unpack('<H',bytes(assets['metatiles_secondary'][-16:-14]))[0];tile=entry&1023;bank=entry>>12
        self.assertEqual(assets['tiles'][tile*64:(tile+1)*64],[1]*64)
        self.assertEqual(assets['palettes'][bank*64+4:bank*64+8],[255,0,0,255])
        assets['tiles'][tile*64]=2
        self.assertEqual(ops,original);self.assertEqual(a.read()['revision'],before)
        self.assertEqual(a.projected_maps_preview(list(reversed(ops)),['Studio_Preview_Floor'])['layouts']['Studio_Preview_Floor']['assets']['tiles'][tile*64],1)
        a.save(dict(operations=ops),before)
        saved=a.projected_maps_preview([],['Studio_Preview_Floor'])['layouts']['Studio_Preview_Floor']
        assets['tiles'][tile*64]=1
        self.assertEqual(saved,layout) # Reopening never appends the same mounted art twice.

if __name__=='__main__':unittest.main()
