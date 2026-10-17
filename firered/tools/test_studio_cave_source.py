"""Independent cave compilation; no generated or editable game assets are saved."""
import copy
import json
import os
import unittest
from pathlib import Path
from PIL import Image

import johto_editor_model as model
import studio_cave_source as cave
import studio_cave_mounts as mounts
import studio_custom_tile_animation_fixture as fixture
from studio_map_composition import decode


def scene():
    doc = cave.create('Custom_Cave_Compiler', 24, 20)
    terrain = [list(row) for row in doc['terrain']]
    for y in range(7, 12):
        for x in range(4, 10 if y < 10 else 8):
            terrain[y][x] = '~'
    for y in range(5, 14):
        for x in range(13, 19 if y < 9 else 17):
            terrain[y][x] = '#'
    terrain[16][5] = 'L'
    terrain[11][7] = '.'
    doc['terrain'] = [''.join(row) for row in terrain]
    footprint = model.terrace_footprint(model.cave_cells(doc))
    doc['upper'] = [''.join('1' if (x, y) in footprint else '0' for x in range(48)) for y in range(40)]
    doc['props'] = ['-'*24 for _ in range(20)]
    doc['props'][13] = '-'*5+'c'+'-'*18
    doc['border'] = dict(width=2, height=2, terrain=['H#', '#-'])
    doc['palette_overrides'] = {'8': {'1': '#b88e75', '2': '#765b66'}}
    bundle = fixture.bundle()
    bundle['tiles'][0].update(frames=[[1]*64, [2]*64, [3]*64], period=4, phase=1)
    doc['custom_tilesets'] = [bundle]
    doc = mounts.stamp(doc, dict(prefab=bundle['id']+':three_lights', x=7, y=4))
    return doc


def raster(packet, foreground=False):
    """Decode the exported contract independently of the compiler/preview ts."""
    source = packet['source_tileset']
    tiles = source['tiles']+packet['graphics']['tiles']
    palettes = copy.deepcopy(source['palettes'])
    for p in packet['graphics']['palettes']:
        palettes[p['bank']] = p['colors']
    metas = source['primary']+source['secondary']+packet['metatiles']
    image = Image.new('RGBA', (packet['width']*16, packet['height']*16))
    for i, block in enumerate(packet['blocks']):
        mt = metas[block & 1023]
        if foreground and (mt['attributes'] >> 29) & 3 == 1:
            continue
        for q in range(4 if foreground else 0, 8):
            e = mt['entries'][q]
            pixels, palette = tiles[e & 1023], palettes[e >> 12]
            for y in range(8):
                for x in range(8):
                    ink = pixels[(7-y if e & 2048 else y)*8+(7-x if e & 1024 else x)]
                    if ink:
                        image.putpixel((i % packet['width']*16+q % 2*8+x,
                                        i // packet['width']*16+(q % 4)//2*8+y), tuple(palette[ink]))
    return image


class CaveSourceTests(unittest.TestCase):
    def test_independent_sizes_identity_and_ladders(self):
        for w, h in [(1, 1), (2, 5), (3, 3), (9, 7), (24, 20)]:
            doc = cave.create('Custom_Dimensions', w, h)
            result = cave.preview(doc)
            self.assertEqual(result['errors'], [])
            self.assertEqual(result['anchors'], [])
            self.assertEqual((result['width'], result['height']), (w*16, h*16))
        doc = cave.create('Custom_Ladder', 3, 3)
        floor = cave.compile(doc)
        doc['terrain'][1] = '#L#'
        value = cave.compile(doc)
        self.assertEqual(value['blocks'][4] & 0xC00, 0)
        mt = value['source_tileset']['secondary'][(value['blocks'][4] & 1023)-640]
        self.assertEqual(mt['attributes'] & 0x1FF, 0x61)
        self.assertNotEqual(raster(value).tobytes(), raster(floor).tobytes())
        for name in ['PalletTown', '../Custom_X', 'Custom_X/../../bad', '', None]:
            with self.assertRaises(ValueError):
                cave.create(name)
        for w, h in [(0, 4), (True, 4), (4, 1.2), (256, 1), (255, 255)]:
            with self.assertRaises(ValueError):
                cave.create('Custom_Invalid', w, h)

    def test_complete_art_geometry_palette_mounts_and_animation_contract(self):
        doc = scene()
        before = copy.deepcopy(doc)
        result, packet = cave.preview(doc), cave.compile(doc)
        self.assertEqual(result['errors'], [])
        self.assertEqual(doc, before)
        self.assertEqual(raster(packet).tobytes(), decode(result['image']).tobytes())
        self.assertEqual(raster(packet, True).tobytes(), decode(result['foreground_image']).tobytes())
        self.assertEqual(packet, cave.compile(doc))
        self.assertEqual(len(packet['source_tileset']['primary']), 640)
        self.assertEqual(len(packet['source_tileset']['palettes']), 13)
        for y, row in enumerate(doc['terrain']):
            for x, c in enumerate(row):
                if (x, y) in {(7, 4), (8, 4), (9, 4)}:
                    continue
                blocked = c in '#~' or doc['props'][y][x] != '-'
                self.assertEqual(bool(packet['blocks'][y*24+x] & 0xC00), blocked, (x, y, c))
        self.assertEqual(packet['blocks'][11*24+7] & 0xC00, 0, 'old Well boulder must not block new maps')
        self.assertEqual(len(packet['graphics']['animations']), 1)
        animation = packet['graphics']['animations'][0]
        self.assertGreaterEqual(animation['tile'], len(packet['source_tileset']['tiles']))
        self.assertEqual((animation['period'], animation['phase'], len(animation['frames'])), (4, 1, 3))
        self.assertTrue(all(b & 0xC00 for b in packet['border_pattern']['blocks']))
        output = os.environ.get('CAVE_SOURCE_OUTPUT')
        if output:
            path = Path(output);path.mkdir(parents=True, exist_ok=True)
            decode(result['image']).resize((768, 640), Image.Resampling.NEAREST).save(path/'preview.png')
            decode(result['foreground_image']).save(path/'foreground.png')
            for name, value in [('source.json', doc), ('compiled.json', packet)]:
                (path/name).write_text(json.dumps(value, ensure_ascii=False, indent=2)+'\n')

    def test_resize_preserves_source_and_rejects_lost_events_or_custom_cells(self):
        doc = scene();before = copy.deepcopy(doc)
        grown = cave.resize(doc, 26, 22)
        self.assertEqual(doc, before)
        self.assertEqual([r[:24] for r in grown['terrain'][:20]], doc['terrain'])
        self.assertEqual([r[:48] for r in grown['upper'][:40]], doc['upper'])
        self.assertEqual(cave.resize(grown, 24, 20), doc)
        with self.assertRaisesRegex(ValueError, '裁掉'):
            cave.resize(grown, 24, 20, events={'warps': [dict(x=25, y=21)]})
        with self.assertRaisesRegex(ValueError, '越界'):
            cave.resize(doc, 8, 20)
        tiny = cave.create('Custom_Tiny', 2, 2)
        self.assertEqual(cave.resize(tiny, 1, 1)['terrain'], ['.'])

    def test_floating_upper_and_invalid_placements_reject(self):
        doc = cave.create('Custom_Invalid', 9, 7)
        row = list(doc['upper'][6]);row[6] = '1';doc['upper'][6] = ''.join(row)
        with self.assertRaisesRegex(ValueError, '下方不是岩层'):
            cave.compile(doc)
        self.assertTrue(cave.preview(doc)['errors'])
        doc = scene();doc['custom_cells'][0]['x'] = 0
        with self.assertRaisesRegex(ValueError, '普通洞穴地面'):
            cave.compile(doc)

    def test_fixed_well_policy_remains_protected(self):
        doc, _ = model.read_document('slowpoke-well')
        self.assertEqual(model.preview(doc)['errors'], [])
        self.assertEqual(len(model.preview(doc)['anchors']), 5)
        self.assertEqual(mounts.anchors(doc), mounts.ANCHORS)
        with self.assertRaises(ValueError):
            model.resize_cave(doc, 9, 7)
        doc = copy.deepcopy(doc)
        doc['terrain'][15] = doc['terrain'][15][:17]+'#'+doc['terrain'][15][18:]
        self.assertTrue(any('出口' in error for error in model.diagnostics(doc)))
        with self.assertRaisesRegex(ValueError, '未知项目'):
            model.project_path(cave.create('Custom_Not_Registered')['id'])


if __name__ == '__main__':
    unittest.main()
