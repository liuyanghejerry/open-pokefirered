#!/usr/bin/env python3
"""Import original region-map tiles, palettes, layouts and section metadata.

PNG indices are preserved in GBA tile order; palettes are stored as BGR555.
No redraw or approximation of the original map artwork is involved.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import struct
from PIL import Image


def extract(source):
    result = {}
    inputs = {}

    def read(name):
        data = (source / name).read_bytes()
        inputs[name] = hashlib.sha256(data).hexdigest()
        return data

    for name in ['region_map', 'background', 'cursor', 'player_icon_red',
                 'player_icon_leaf', 'fly_icon', 'dungeon_icon', 'switch_map_menu',
                 'switch_map_cursor_left', 'switch_map_cursor_right', 'map_edge',
                 'map_edge_top_left', 'map_edge_mid_left', 'map_edge_bottom_left',
                 'map_edge_top_right', 'map_edge_mid_right', 'map_edge_bottom_right']:
        filename = f'graphics/region_map/{name}.png'
        read(filename)
        im = Image.open(source / filename)
        assert im.mode == 'P' and im.width % 8 == im.height % 8 == 0
        # gbagfx's 4bpp output retains the low nibble; palette-bank colour
        # indices in this source PNG are selected by the map entry instead.
        pixels = bytes(im.getpixel((tx+x, ty+y)) & 15
                       for ty in range(0, im.height, 8)
                       for tx in range(0, im.width, 8)
                       for y in range(8) for x in range(8))
        assert max(pixels) < 16
        result[name + '.tiles'] = pixels
    for name in ['region_map', 'top_bar', 'cursor', 'player_icon_red',
                 'player_icon_leaf', 'misc_icon', 'switch_map_cursor']:
        lines = read(f'graphics/region_map/{name}.pal').decode().splitlines()
        colors = [tuple(map(int, line.split())) for line in lines[3:]]
        assert len(colors) == int(lines[2])
        result[name + '.pal'] = b''.join(struct.pack('<H', (r//8) | (g//8)<<5 | (b//8)<<10)
                                       for r, g, b in colors)
    edge_colors = Image.open(source / 'graphics/region_map/map_edge.png').getpalette()[:48]
    result['map_edge.pal'] = b''.join(struct.pack('<H', r//8 | g//8 << 5 | b//8 << 10)
                                      for r,g,b in zip(edge_colors[::3], edge_colors[1::3], edge_colors[2::3]))
    maps = ['kanto', 'sevii_123', 'sevii_45', 'sevii_67']
    grids = []
    for name in maps:
        result[name + '.map'] = read(f'graphics/region_map/{name}.bin')
        assert len(result[name + '.map']) == 30 * 20 * 2
        layout = read(f'src/data/region_map/region_map_layout_{name}.h').decode()
        sections = re.findall(r'MAPSEC_(\w+)', layout)
        assert len(sections) == 2 * 22 * 15
        grids.append([sections[:330], sections[330:]])
    for name in ['map_edge', 'switch_map_kanto_sevii_123', 'switch_map_kanto_sevii_all']:
        result[name + '.map'] = read(f'graphics/region_map/{name}.bin')
    result['background.map'] = read('graphics/region_map/background.bin')
    text = read('src/region_map.c').decode()
    rows = json.loads(read('src/data/region_map/region_map_sections.json'))['map_sections']
    sections = {row['id'][7:]: {k:v for k,v in row.items() if k != 'id'}
                for row in rows if 'x' in row}
    for name in sections:
        sections[name]['region'] = 0
    sevii = text.split('static const u8 sSeviiMapsecs[3][30] = {')[1].split('\n};', 1)[0]
    for region, body in enumerate(re.split(r'\[REGIONMAP_SEVII\w+ - 1\]\s*=', sevii)[1:], 1):
        for name in re.findall(r'MAPSEC_(\w+)', body):
            if name != 'NONE':
                sections[name]['region'] = region
    for fn, key in [('GetMapsecType', 'visit'), ('GetDungeonMapsecType', 'dungeon_visit')]:
        body = text.split(f'static u8 {fn}(u8 mapsec)\n{{')[1].split('\n}\n', 1)[0]
        for name, flag in re.findall(r'case MAPSEC_(\w+):(.*?)(?=\n    case |\n    default:)', body, re.S):
            match = re.search(r'FlagGet\((FLAG_\w+)\)', flag)
            if match:
                sections[name][key] = match[1]
    strings = read('src/strings.c').decode()
    descriptions = dict(re.findall(r'const u8 (gText_RegionMap_\w+)\[\] = _\("(.*?)"\);', strings))
    for section, key in re.findall(r'\.id = MAPSEC_(\w+),\s*\.name = \w+,\s*\.desc = (\w+)', text):
        sections[section]['description'] = descriptions[key].replace(r'\n', '\n')
    result['data.json'] = (json.dumps({'grids':grids, 'sections':sections}, indent=2) + '\n').encode()
    result['source.json'] = (json.dumps({'source':'pret/pokefirered', 'sha256':inputs}, indent=2) + '\n').encode()
    return result


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source',type=Path,required=True)
    parser.add_argument('--output',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fly_map_native')
    parser.add_argument('--check',action='store_true')
    args=parser.parse_args()
    outputs=extract(args.source)
    if not args.check: args.output.mkdir(parents=True,exist_ok=True)
    for name,data in outputs.items():
        if args.check: assert (args.output/name).read_bytes()==data,name
        else: (args.output/name).write_bytes(data)
    print(f"{'Verified' if args.check else 'Extracted'} {len(outputs)} original map assets")


if __name__=='__main__': main()
