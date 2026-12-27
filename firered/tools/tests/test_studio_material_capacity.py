import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import struct
import unittest

import firered_studio as studio
import studio_assets
import studio_material_capacity as capacity
from studio_cave_mounts import BytesResource
import studio_custom_tile_animation_fixture as fixture


class MaterialCapacityTests(unittest.TestCase):
    def info(self, secondary=0, tiles=640):
        info = dict(primary_tileset='', secondary_tileset='', border=BytesResource(struct.pack('<H', 0)))
        for name, count in [('primary', 640), ('secondary', secondary)]:
            info['metatiles_'+name] = BytesResource(bytes(count*16))
            info['attributes_'+name] = BytesResource(bytes(count*4))
        info.update(tiles=BytesResource(bytes(tiles*64)), palettes=BytesResource(bytes(13*64)))
        return info

    def test_full_native_table_is_not_free_even_on_empty_map(self):
        info=self.info(384)
        value=dict(blocks=[0],custom_tilesets=[fixture.bundle()])
        before=copy.deepcopy(value)
        report=capacity.analyze(info,value)
        self.assertFalse(report['fits'])
        self.assertEqual(report['metatiles']['visible_native'],1)
        self.assertEqual(report['metatiles']['free'],-len(value['custom_tilesets'][0]['metatiles']))
        self.assertIn('metatile',report['errors'][0])
        self.assertEqual(value,before)

    def test_mount_report_uses_actual_dedup_and_palette_compiler(self):
        info=studio.map_info('PalletTown')
        value=dict(blocks=[0x3001],custom_tilesets=[fixture.bundle()])
        expected=studio_assets.compile_mounts(info,[],value['custom_tilesets'])
        report=capacity.analyze(info,value)
        self.assertTrue(report['fits'])
        self.assertEqual(report['tiles']['compiled_total'],len(info['tiles'].read_bytes())//64+len(expected['graphics']['tiles']))
        self.assertEqual(report['metatiles']['custom_start'],expected['start'])
        self.assertEqual(report['palettes']['compiled_allocated_banks'],[p['bank']for p in expected['graphics']['palettes']])

    def test_tile_failure_is_independent_of_metatile_budget(self):
        info=self.info(0,1024)
        report=capacity.analyze(info,dict(blocks=[0],custom_tilesets=[fixture.bundle()]))
        self.assertGreater(report['metatiles']['free'],0)
        self.assertFalse(report['fits'])
        self.assertIsNone(report['tiles']['free'])
        self.assertIn('硬件 tile',report['errors'][0])

    def test_animation_destinations_and_border_usage_are_retained(self):
        info=self.info(3,1);info['primary_tileset']='gTileset_General'
        value=dict(blocks=[0],border_pattern=dict(width=1,height=1,blocks=[642]))
        report=capacity.analyze(info,value)
        self.assertEqual(report['metatiles']['visible_native'],2)
        expected=max(studio_assets.animation_reservations(info))+1
        self.assertEqual(report['tiles']['reserved_end'],expected)
        self.assertEqual(report['tiles']['compiled_total'],expected)
        self.assertEqual(report['tiles']['free'],1024-expected)

    def test_validation_defaults_cannot_mutate_submitted_bundle(self):
        bundle=dict(version=1,id='minimal',name='Minimal',palette=['#000000']*16)
        value=dict(blocks=[0],custom_tilesets=[bundle]);before=copy.deepcopy(value)
        self.assertTrue(capacity.analyze(self.info(),value)['fits'])
        self.assertEqual(value,before)

    def test_pending_new_map_and_independent_cave(self):
        value=studio.new_map_value('Custom_Capacity_Pending','PalletTown',10,10,0x3001)
        before=copy.deepcopy(value)
        self.assertTrue(capacity.read(studio,'Custom_Capacity_Pending',value)['fits'])
        self.assertEqual(value,before)
        import studio_cave_source
        doc=studio_cave_source.create('Custom_Capacity_Cave',10,10)
        doc['border']=dict(width=1,height=1,terrain=['#'])
        value=dict(template_map=studio_cave_source.TEMPLATE,source_document=doc)
        report=capacity.read(studio,'Custom_Capacity_Cave',value)
        self.assertTrue(report['fits'])
        self.assertGreater(report['metatiles']['visible_native'],0)
        self.assertNotIn('blocks',value)


if __name__=='__main__':unittest.main()
