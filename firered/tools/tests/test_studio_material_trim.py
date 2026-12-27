import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest

import firered_studio as studio
import studio_content_tools as content
import studio_material_trim as trim
import studio_material_capacity as capacity
import studio_custom_tile_animation_fixture as art
import test_studio_record_removal as fixture

MAP='Custom_Material_Trim'


class MaterialTrimTests(unittest.TestCase):
    setUp=fixture.RecordRemovalTests.setUp
    tearDown=fixture.RecordRemovalTests.tearDown
    op=fixture.RecordRemovalTests.op

    def value(self, template='CeladonCity_DepartmentStore_Elevator'):
        return studio.new_map_value(MAP,template,12,12,0x3001)

    def test_copy_is_readonly_preserves_native_ids_border_and_animation_slots(self):
        value=self.value();value['blocks'][0]=0x3280;value['border_pattern']=dict(width=1,height=1,blocks=[0x3281])
        before=copy.deepcopy(value);out=trim.edit(studio,MAP,value,{})
        self.assertEqual(value,before);self.assertEqual(out['blocks'],value['blocks']);self.assertEqual(out['border_pattern'],value['border_pattern'])
        self.assertEqual(out['material_trim']['secondary_count'],2)
        raw=studio.map_info(value['template_map']);info=studio.studio_tilesets.info(studio,raw,out)
        self.assertEqual(info['metatiles_secondary'].read_bytes(),raw['metatiles_secondary'].read_bytes()[:32])
        self.assertEqual(info['attributes_secondary'].read_bytes(),raw['attributes_secondary'].read_bytes()[:8])
        self.assertGreaterEqual(len(info['tiles'].read_bytes())//64,max(studio.studio_assets.animation_reservations(raw))+1)
        self.assertLess(len(info['tiles'].read_bytes()),len(raw['tiles'].read_bytes()))
        self.assertEqual(studio.studio_layouts.source_signature(info),studio.studio_layouts.signature(raw))
        self.assertNotEqual(studio.studio_layouts.signature(info),studio.studio_layouts.signature(raw))

    def test_pending_script_references_and_opaque_or_dynamic_commands(self):
        value=self.value();events=dict(objects=[dict(script='Trim_Root')])
        script=dict(runnable=True,stmts={'Trim_Root':[['call',['Trim_Branch']],['end',[]]],'Trim_Branch':[['setmetatile',['1','1','650','0']],['return',[]]]})
        scopes={('events',MAP):events,('scripts','Trim_Root'):script}
        out=trim.edit(studio,MAP,value,{},scopes);self.assertEqual(out['material_trim']['secondary_count'],11)
        script['stmts']['Trim_Branch'][0][1][2]='VAR_RESULT'
        with self.assertRaisesRegex(ValueError,'动态元瓦片'):trim.edit(studio,MAP,value,{},scopes)
        script['stmts']['Trim_Branch']=[['special',['SomeNativeSpecial']],['return',[]]]
        with self.assertRaisesRegex(ValueError,'尚未审查'):trim.edit(studio,MAP,value,{},scopes)
        script['stmts']['Trim_Branch']=[['setmaplayoutindex',['1']],['return',[]]]
        with self.assertRaisesRegex(ValueError,'setmaplayoutindex'):trim.edit(studio,MAP,value,{},scopes)

    def test_terrain_recipes_remap_without_changing_flags_or_pixels(self):
        value=self.value('PalletTown');base=studio.map_info('PalletTown');start=640+len(base['metatiles_secondary'].read_bytes())//16
        value['extra']=[dict(terrain='path',mask=33)];value['blocks'][2]=0x3400|start;value['border_pattern']=dict(width=1,height=1,blocks=[0x3400|start])
        image=content.map_preview('PalletTown',value,{})
        out=trim.edit(studio,MAP,value,{})
        self.assertEqual(out['blocks'][2],0x3400|640)
        self.assertEqual(out['border_pattern']['blocks'],[0x3400|640])
        self.assertEqual(content.map_preview('PalletTown',out,{}),image)
        restored=trim.edit(studio,MAP,out,dict(restore=True))
        self.assertEqual(restored['blocks'],value['blocks']);self.assertNotIn('material_trim',restored)
        trimmed=studio.studio_tilesets.info(studio,base,out)
        restored_info=studio.studio_tilesets.info(studio,trimmed,restored)
        self.assertNotIn(trim.KEY,restored_info)
        self.assertEqual(studio.studio_layouts.signature(restored_info),studio.studio_layouts.signature(base))

    def test_guards_source_and_native_maps_and_restoration_budget(self):
        value=self.value();out=trim.edit(studio,MAP,value,{})
        for bad in [dict(out['material_trim'],source='stale'),dict(out['material_trim'],tile_count=640)]:
            with self.assertRaises((ValueError,FileExistsError)):trim.apply(trim.raw_info(studio,studio.map_info(value['template_map']),value),bad)
        with self.assertRaisesRegex(ValueError,'自制普通'):trim.edit(studio,'PalletTown',value,{})
        kit=art.bundle();kit['tiles'][0]['pixels']=[(i*3+i//8)%4 for i in range(64)];out['custom_tilesets']=[kit]
        self.assertTrue(capacity.read(studio,MAP,out)['fits'])
        with self.assertRaises(ValueError):trim.edit(studio,MAP,out,dict(restore=True))

    def test_ai_new_trim_mount_stamp_save_reload_and_script_guard(self):
        ops=[self.op('map.create',MAP,template='CeladonCity_DepartmentStore_Elevator',width=12,height=12,fill=0x3001),self.op('map.trim-materials',MAP),self.op('assets.replace',art.BUNDLE,value=art.bundle()),self.op('map.mount',MAP,asset=art.BUNDLE),self.op('map.stamp',MAP,prefab=art.BUNDLE+':'+art.bundle()['prefabs'][0]['id'],x=3,y=4)]
        proposal=content.preview(dict(operations=ops));value=next(d['value']for d in proposal['drafts']if d['table']=='maps')
        self.assertEqual(value['material_trim']['secondary_count'],0)
        content.save_batch(proposal['drafts']);saved=studio.read_map(MAP)
        self.assertEqual(saved['material_trim'],value['material_trim']);self.assertEqual(saved['blocks'],value['blocks'])
        self.assertEqual(saved['extra_start'],640)
        layer=studio.studio_layouts.entry(self.root,MAP);self.assertEqual(layer['source_tileset']['native_map'],'CeladonCity_DepartmentStore_Elevator')
        self.assertEqual(layer['source_tileset']['secondary'],[])
        self.assertEqual(content.read_target('maps',MAP)['value']['material_trim'],value['material_trim'])
        # Adding a future hook cannot reactivate a deleted native definition.
        script=dict(runnable=True,stmts={'Trim_Later':[['setmetatile',['1','1','650','0']],['end',[]]]})
        with self.assertRaisesRegex(ValueError,'编号'):
            trim.validate_scopes(studio,{('map-bindings',MAP):dict(on_load='Trim_Later'),('scripts','Trim_Later'):script})
        hook=studio.read_record('map-bindings',MAP)
        studio.save_record('map-bindings',MAP,dict(on_load='Studio_Delete_Script'),hook['revision'])
        record=studio.read_record('scripts','Studio_Delete_Script');changed=copy.deepcopy(record['value'])
        changed['stmts']['Studio_Delete_Script']=[['setmetatile',['1','1','650','0']],['end',[]]]
        with self.assertRaisesRegex(ValueError,'编号'):
            studio.save_record('scripts','Studio_Delete_Script',changed,record['revision'])
        self.assertEqual(studio.read_record('scripts','Studio_Delete_Script')['value'],record['value'])


if __name__=='__main__':unittest.main()
