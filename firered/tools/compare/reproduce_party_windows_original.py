"""Original party box bitmaps, HP window fills, and palette writes.

Native source functions are unchanged. Window services provide clipped 4bpp
storage; text glyph interpretation has its own shared printer tests. Fixture
assets are verified against hashes of the pinned original indexed PNG/binaries.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from PIL import Image
from reproduce_forced_switch_original import PIN, digest
from reproduce_party_icons_original import function
from extract_party_objects import palette

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / 'crates/firered-app/tests/fixtures/party_windows'
GROUPS = {
    'party': ('src/party_menu.c', [
        'PartyPaletteBufferCopy', 'BlitBitmapToPartyWindow',
        'BlitBitmapToPartyWindow_LeftColumn', 'BlitBitmapToPartyWindow_RightColumn',
        'DrawEmptySlot', 'LoadPartyBoxPalette', 'DisplayPartyPokemonHPBar',
    ]),
    'hp': ('src/battle_interface.c', ['GetScaledHPFraction', 'GetHPBarLevel']),
    'menu': ('src/menu.c', ['DrawStdFrameWithCustomTileAndPalette',
        'WindowFunc_DrawStdFrameWithCustomTileAndPalette',
        'ClearStdWindowAndFrameToTransparent', 'WindowFunc_ClearStdWindowAndFrameToTransparent']),
}
MAPS = ['slot_main', 'slot_main_no_hp', 'slot_wide', 'slot_wide_no_hp', 'slot_wide_empty']


def assets(reference=None):
    if reference:
        directory = reference / 'graphics/party_menu'
        colors = Image.open(directory / 'bg.png').getpalette()
        image = Image.open(directory / 'bg.png')
        # gbagfx reduces the source image's palette indices to 4bpp.
        gfx = bytes((image.getpixel((tx + x, ty + y)) & 15)
                    | (image.getpixel((tx + x + 1, ty + y)) & 15) << 4
                    for ty in range(0, 64, 8) for tx in range(0, 64, 8)
                    for y in range(8) for x in range(0, 8, 2))
        pal = palette(zip(colors[::3], colors[1::3], colors[2::3]))
    else:
        directory = ROOT / 'assets/party_menu'
        data = (directory / 'bg_tiles.bin').read_bytes()
        gfx = bytes(a | b << 4 for a, b in zip(data[::2], data[1::2]))
        rgba = (directory / 'bg_pal.bin').read_bytes()
        pal = palette(tuple(rgba[i:i + 3]) for i in range(0, len(rgba), 4))
    return gfx + pal + b''.join((directory / (name + '.bin')).read_bytes() for name in MAPS)


def window_frames(reference=None):
    """Hash original GBA tile order independently of the Rust converter."""
    frames = {}
    for index, name in enumerate(['std'] + [f'type{n}' for n in range(1, 11)]):
        if reference:
            image = Image.open(reference / 'graphics/text_window' / f'{name}.png')
            assert image.mode == 'P' and image.size == (24, 24)
            pixels = image.tobytes()
        else:
            directory = ROOT / 'assets/text_window'
            if index == 0:
                raster = (directory / 'std.bin').read_bytes()
            else:
                raster = (directory / 'user_frames.bin').read_bytes()[(index - 1) * 288:index * 288]
            pixels = bytes(n for byte in raster for n in (byte >> 4, byte & 15))
        tiles = bytes((pixels[(ty + y) * 24 + tx + x] & 15)
                      | (pixels[(ty + y) * 24 + tx + x + 1] & 15) << 4
                      for ty in range(0, 24, 8) for tx in range(0, 24, 8)
                      for y in range(8) for x in range(0, 8, 2))
        hash32 = 2166136261
        for byte in tiles:
            hash32 = ((hash32 ^ byte) * 16777619) & 0xffffffff
        frames[name] = {'sha256': digest(tiles), 'fnv1a32': hash32}
    return frames


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    manifest = FIXTURE / 'provenance.json'
    if args.write:
        assert args.reference
        assert subprocess.check_output(['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True).strip() == PIN
        data = {'reference': PIN, 'scope': __doc__, 'functions': {}}
        for group, (file, names) in GROUPS.items():
            source = (args.reference / file).read_text()
            bodies = [function(source, name) for name in names]
            (FIXTURE / (group + '.inc')).write_text('\n\n'.join(bodies) + '\n')
            for name, body in zip(names, bodies): data['functions'][name] = digest(body.encode())
        source = (args.reference / 'src/party_menu.c').read_text()
        macros = re.findall(r'^#define PARTY_PAL_.*$', source, re.M)
        macros.append(source[source.index('#define LOAD_PARTY_BOX_PAL'):source.index('static void LoadPartyBoxPalette(', source.index('#define LOAD_PARTY_BOX_PAL'))])
        tables = (args.reference / 'src/data/party_menu.h').read_text()
        macros.extend(re.findall(r'^static const u8 (?:sGender\w+|sHPBar\w+|sPartyBox\w+)\[\] = \{[^;]+;', tables, re.M))
        start = tables.index('static const struct PartyMenuBoxInfoRects sPartyBoxInfoRects')
        macros.append(tables[start:tables.index('\n};', start) + 3])
        (FIXTURE / 'tables.inc').write_text('\n\n'.join(macros) + '\n')
        original = assets(args.reference)
        data['assets_sha256'] = digest(original)
        data['window_frames'] = window_frames(args.reference)
    else:
        data = json.loads(manifest.read_text())
        assert data['reference'] == PIN
        for name, sha in data['files'].items(): assert digest((FIXTURE / name).read_bytes()) == sha, name
    content = assets()
    assert digest(content) == data['assets_sha256'], 'indexed assets differ from original'
    assert window_frames() == data['window_frames'], 'window frames differ from original tiles'
    for group, (_, names) in GROUPS.items():
        source = (FIXTURE / (group + '.inc')).read_text()
        for name in names: assert digest(function(source, name).encode()) == data['functions'][name], name
    with tempfile.TemporaryDirectory(prefix='firered-party-windows-') as temporary:
        binary = Path(temporary) / 'windows'
        source_assets = Path(temporary) / 'indexed.bin'
        source_assets.write_bytes(content)
        subprocess.run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-Wno-unused-const-variable', '-Wno-unused-parameter', str(FIXTURE / 'runner.c'), '-o', str(binary)], check=True)
        output = subprocess.check_output([str(binary), str(source_assets)])
    if args.write:
        (FIXTURE / 'expected.csv').write_bytes(output)
        data['files'] = {name: digest((FIXTURE / name).read_bytes()) for name in ['runner.c', 'party.inc', 'hp.inc', 'menu.inc', 'tables.inc', 'expected.csv']}
        manifest.write_text(json.dumps(data, indent=2, sort_keys=True) + '\n')
    else:
        assert output == (FIXTURE / 'expected.csv').read_bytes()
    print(f'original party windows: {len(output.splitlines())} observations and 11 window tile sets verified')


if __name__ == '__main__':
    main()
