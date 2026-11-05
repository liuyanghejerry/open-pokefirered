"""Extract original party OBJ sheets, icon indices and RGB555 palettes.

Native icons retain their original palette indices; this is not RGBA palette
reconstruction. Deoxys uses the FireRed image and every Unown form is retained.
"""
import argparse
import json
import re
import struct
import subprocess
from pathlib import Path
from PIL import Image
from reproduce_forced_switch_original import PIN


def tiles(path):
    image = Image.open(path)
    assert image.mode == 'P' and image.width % 8 == image.height % 8 == 0, path
    pixels = image.load()
    result = bytearray()
    for ty in range(0, image.height, 8):
        for tx in range(0, image.width, 8):
            for y in range(8):
                for x in range(0, 8, 2):
                    a, b = pixels[tx + x, ty + y], pixels[tx + x + 1, ty + y]
                    assert 0 <= a < 16 and 0 <= b < 16, path
                    result.append(a | b << 4)
    return bytes(result)


def palette(colors):
    return b''.join(struct.pack('<H', r >> 3 | (g >> 3) << 5 | (b >> 3) << 10)
                    for r, g, b in colors)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    ref = args.reference
    assert subprocess.check_output(['git', '-C', str(ref), 'rev-parse', 'HEAD'], text=True).strip() == PIN
    source = (ref / 'src/pokemon_icon.c').read_text()
    table = source.split('const u8 *const gMonIconTable[] = {', 1)[1].split('};', 1)[0]
    indices = source.split('const u8 gMonIconPaletteIndices[] = {', 1)[1].split('};', 1)[0]
    indices = dict((name, int(value)) for name, value in re.findall(r'\[SPECIES_(\w+)\]\s*=\s*(\d+)', indices))
    graphics = (ref / 'src/graphics.c').read_text() + (ref / 'src/data/graphics/pokemon.h').read_text()
    symbols = {}
    for name, paths in re.findall(r'const u8 (gMonIcon_\w+)\[\]\s*=\s*INCBIN_U8\((.*?)\);', graphics):
        symbols.setdefault(name, re.findall(r'"([^"]+)"', paths))  # FireRed precedes LeafGreen
    entries, chunks, data = {}, {}, bytearray()

    def add(name, path, bank):
        path = Path(path).with_suffix('.png')
        if path not in chunks:
            chunk = tiles(ref / path)
            chunks[path] = [len(data), len(chunk)]
            data.extend(chunk)
        entries[name] = [*chunks[path], bank]

    for species, symbol in re.findall(r'\[SPECIES_(\w+)\]\s*=\s*(gMonIcon_\w+)', table):
        assert indices[species] < 3
        add(species, symbols[symbol][0], 3 + indices[species])
    add('DEOXYS_ATTACK', symbols['gMonIcon_Deoxys'][1], 3 + indices['DEOXYS'])
    palettes = bytearray()
    for name, path, bank in [
        ('held', 'graphics/party_menu/hold_icons.png', 0),
        ('ball', 'graphics/party_menu/pokeball.png', 1),
        ('status', 'graphics/interface/status_icons.png', 2),
    ]:
        add(name, path, bank)
        colors = Image.open(ref / path).getpalette()[:48]
        palettes.extend(palette(zip(colors[::3], colors[1::3], colors[2::3])))
    add('small_ball', 'graphics/party_menu/pokeball_small.png', 1)
    for bank in range(3):
        lines = (ref / f'graphics/pokemon/icon_palettes/icon_palette_{bank}.pal').read_text().splitlines()
        assert lines[:3] == ['JASC-PAL', '0100', '16']
        palettes.extend(palette([list(map(int, line.split())) for line in lines[3:19]]))
    outputs = {
        'obj_tiles.4bpp': bytes(data),
        'obj_palettes.u16le': bytes(palettes),
        'obj_catalog.json': (json.dumps({'reference': PIN, 'entries': entries}, sort_keys=True, separators=(',', ':')) + '\n').encode(),
    }
    directory = Path(__file__).resolve().parents[2] / 'assets/party_menu'
    for name, content in outputs.items():
        if args.write:
            (directory / name).write_bytes(content)
        else:
            assert (directory / name).read_bytes() == content, name
    print(f'PASS: {len(entries)} party OBJ/icon entries, {len(data)} indexed bytes, six RGB555 palettes')


if __name__ == '__main__':
    main()
