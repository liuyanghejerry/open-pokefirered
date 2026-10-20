#!/usr/bin/env python3
"""Execute literal LoadBallGfx on declared decoded-GBA resource leaves."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess

from PIL import Image

HERE = Path(__file__).resolve().parent
KINDS = ('poke', 'great', 'safari', 'ultra', 'master', 'net', 'dive',
         'nest', 'repeat', 'timer', 'luxury', 'premier')
COMMIT = '037335f4c725d7c9aecdac87066f2002b4bd7e14'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def literal_inputs(reference):
    source = (reference / 'src/pokeball.c').read_text()
    header = (reference / 'include/pokeball.h').read_text()
    begin = source.index('void LoadBallGfx(u8 ballId)\n{')
    end = source.index('\nvoid FreeBallGfx', begin)
    function = source[begin:end].rstrip('\n') + '\n'
    begin = source.index('#define GFX_TAG_POKE_BALL')
    end = source.index('static const struct OamData', begin)
    tables = source[begin:end].rstrip('\n') + '\n'
    enum = re.search(r'enum\n\{\n    BALL_POKE,.*?\n\};', header, re.S)[0] + '\n'
    return {'original-function.c': function.encode(),
            'original-tables.h': tables.encode(), 'original-ball-ids.h': enum.encode()}


def tiles(image):
    assert image.mode == 'P' and image.width == 16 and image.height in (16, 48)
    pixels = image.load()
    output = bytearray()
    for frame_y in range(0, image.height, 16):
        for tile_y in range(2):
            for tile_x in range(2):
                for y in range(8):
                    for x in range(0, 8, 2):
                        left = pixels[tile_x * 8 + x, frame_y + tile_y * 8 + y]
                        right = pixels[tile_x * 8 + x + 1, frame_y + tile_y * 8 + y]
                        assert 0 <= left < 16 and 0 <= right < 16
                        output.append(left | (right << 4))
    return bytes(output)


def palette(image):
    rgb = image.getpalette()[:48]
    assert len(rgb) == 48
    return b''.join(struct.pack('<H', (r >> 3) | ((g >> 3) << 5) | ((b >> 3) << 10))
                    for r, g, b in zip(rgb[::3], rgb[1::3], rgb[2::3]))


def decode(resource):
    assert len(resource) == 416
    graphics, colors = resource[:384], struct.unpack('<16H', resource[384:])
    rgba = bytearray()
    for frame in range(3):
        for y in range(16):
            for x in range(16):
                tile = frame * 4 + (y // 8) * 2 + x // 8
                byte = graphics[tile * 32 + (y % 8) * 4 + (x % 8) // 2]
                index = (byte >> (4 * (x % 2))) & 15
                color = colors[index]
                if index == 0:
                    rgba.extend((0, 0, 0, 0))
                else:
                    for shift in (0, 5, 10):
                        value = (color >> shift) & 31
                        rgba.append((value << 3) | (value >> 2))
                    rgba.append(255)
    assert len(rgba) == 3072
    return bytes(rgba)


HOST = r'''#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
struct CompressedSpriteSheet { const void *data; u16 size, tag; };
struct CompressedSpritePalette { const void *data; u16 tag; };
#include "original-ball-ids.h"
#define DECLARE(kind) static u8 gBallGfx_##kind[384], gBallPal_##kind[32];
DECLARE(Poke) DECLARE(Great) DECLARE(Safari) DECLARE(Ultra)
DECLARE(Master) DECLARE(Net) DECLARE(Dive) DECLARE(Nest)
DECLARE(Repeat) DECLARE(Timer) DECLARE(Luxury) DECLARE(Premier)
static u8 gOpenPokeballGfx[128];
#include "original-tables.h"
static u8 sVram[2048], sPalette[32];
static u16 sLoadedTag;
static unsigned sSheets, sPalettes, sOpenCopies;
#define TAG_NONE 0xffff
#define OBJ_VRAM0 ((uintptr_t)sVram)
static u16 GetSpriteTileStartByTag(u16 tag) { return tag == sLoadedTag ? 5 : TAG_NONE; }
static void LoadCompressedSpriteSheetUsingHeap(const struct CompressedSpriteSheet *sheet) {
    if (sheet->size != 384) abort();
    memcpy(sVram + 5 * 32, sheet->data, sheet->size);
    sLoadedTag = sheet->tag; ++sSheets;
}
static void LoadCompressedSpritePaletteUsingHeap(const struct CompressedSpritePalette *palette) {
    memcpy(sPalette, palette->data, 32); ++sPalettes;
}
/* Declared leaf: already decoded source 4bpp bytes, no emulated LZ/VRAM latency. */
static void LZDecompressVram(const u8 *source, void *target) {
    memcpy(target, source, 128); ++sOpenCopies;
}
#include "original-function.c"
static void read_exact(FILE *input, void *target, size_t size) {
    if (fread(target, 1, size, input) != size) abort();
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    FILE *input = fopen(argv[1], "rb"); if (!input) return 3;
    for (unsigned id = 0; id < POKEBALL_COUNT; ++id) {
        read_exact(input, (void *)gBallSpriteSheets[id].data, 384);
        read_exact(input, (void *)gBallSpritePalettes[id].data, 32);
    }
    read_exact(input, gOpenPokeballGfx, 128);
    if (fgetc(input) != EOF) abort();
    fclose(input);
    for (unsigned id = 0; id < POKEBALL_COUNT; ++id) {
        memset(sVram, 0xee, sizeof(sVram)); memset(sPalette, 0xdd, sizeof(sPalette));
        sLoadedTag = TAG_NONE; sSheets = sPalettes = sOpenCopies = 0;
        for (unsigned mode = 0; mode < 2; ++mode) {
            LoadBallGfx((u8)id);
            char filename[2048];
            int length = snprintf(filename, sizeof(filename), "%s/%02u-%u.bin", argv[2], id, mode);
            if (length < 0 || length >= (int)sizeof(filename)) abort();
            FILE *output = fopen(filename, "wb"); if (!output) return 4;
            if (fwrite(sVram + 5 * 32, 1, 384, output) != 384) abort();
            if (fwrite(sPalette, 1, 32, output) != 32) abort();
            fclose(output);
            printf("{\"ball\":%u,\"warm\":%u,\"sheet_loads\":%u,\"palette_loads\":%u,\"open_copies\":%u,\"tag\":%u}\n",
                   id, mode, sSheets, sPalettes, sOpenCopies, sLoadedTag);
        }
    }
    return 0;
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    reference = args.reference.resolve() if args.reference else None
    output = args.output.resolve()
    if reference:
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=reference, text=True).strip() == COMMIT
    output.mkdir(parents=True, exist_ok=False)
    literals = literal_inputs(reference) if reference else {
        name: (HERE / name).read_bytes()
        for name in ('original-function.c', 'original-tables.h', 'original-ball-ids.h')}
    for name, data in literals.items():
        (output / name).write_bytes(data)
        if (HERE / name).exists():
            assert (HERE / name).read_bytes() == data, f'changed literal source {name}'
    (output / 'host-driver.c').write_text(HOST)
    if reference:
        packed = bytearray()
        inputs = {}
        for kind in KINDS:
            asset = reference / f'graphics/interface/ball/{kind}.png'
            image = Image.open(asset)
            packed.extend(tiles(image)); packed.extend(palette(image))
            inputs[str(asset.relative_to(reference))] = sha(asset.read_bytes())
        asset = reference / 'graphics/interface/ball_open.png'
        packed.extend(tiles(Image.open(asset)))
        inputs[str(asset.relative_to(reference))] = sha(asset.read_bytes())
    else:
        provenance = json.loads((HERE / 'provenance.json').read_text())
        packed = (HERE / 'decoded-resources.bin').read_bytes()
        inputs = provenance['PNG_inputs']
        assert sha(packed) == provenance['decoded_resource_sha256']
        assert {name: sha(data) for name, data in literals.items()} == provenance['literal_hashes']
    (output / 'decoded-resources.bin').write_bytes(packed)
    results = []
    for optimization in ('O0', 'O2'):
        target = output / optimization; target.mkdir()
        executable = output / ('original-' + optimization)
        compile_run = subprocess.run(['cc', '-std=c11', '-' + optimization, '-Wall', '-Wextra',
                                      str(output / 'host-driver.c'), '-o', str(executable)],
                                     capture_output=True, text=True)
        (output / f'compile-{optimization}.log').write_text(compile_run.stdout + compile_run.stderr)
        assert compile_run.returncode == 0, compile_run.stderr
        run = subprocess.run([str(executable), str(output / 'decoded-resources.bin'), str(target)],
                             capture_output=True, check=True)
        (output / f'trace-{optimization}.jsonl').write_bytes(run.stdout)
        rows = [json.loads(line) for line in run.stdout.splitlines()]
        assert len(rows) == 24
        for row in rows:
            assert row['sheet_loads'] == row['palette_loads'] == 1
            assert row['open_copies'] == (0 if row['ball'] in (6, 10, 11) else row['warm'] + 1)
        results.append({'optimization': optimization, 'compile_exit': compile_run.returncode,
                        'run_exit': run.returncode, 'trace_sha256': sha(run.stdout)})
    assert (output / 'trace-O0.jsonl').read_bytes() == (output / 'trace-O2.jsonl').read_bytes()
    sheets = output / 'expected'; sheets.mkdir()
    for index, kind in enumerate(KINDS):
        resources = [(output / mode / f'{index:02d}-{warm}.bin').read_bytes()
                     for mode in ('O0', 'O2') for warm in (0, 1)]
        assert all(resource == resources[0] for resource in resources)
        rgba = decode(resources[0])
        frozen = HERE / 'expected' / f'{kind}.rgba'
        if frozen.exists():
            assert rgba == frozen.read_bytes(), f'changed original output for {kind}'
        (sheets / f'{kind}.rgba').write_bytes(rgba)
    receipt = {'reference_commit': COMMIT, 'reference_verified_this_run': reference is not None,
               'literal_hashes': {n: sha(b) for n, b in literals.items()},
               'PNG_inputs': inputs, 'decoded_resource_sha256': sha(packed), 'rows': 24,
               'results': results, 'expected_sheets': {p.name: sha(p.read_bytes()) for p in sorted(sheets.iterdir())},
               'scope': 'One complete literal original LoadBallGfx, literal sheet/palette tables and enum. '
                        'Declared decoded PNG-to-GBA4bpp/RGB5 resource and immediate-tag/heap/LZ-copy leaves; '
                        'no raw ROM decompression/VRAM timing/OAM/animation/GPU/ABI/device equivalence.'}
    (output / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps({'rows': 24, 'compiled_functions': 1, 'O0_O2_equal': True,
                      'cold_warm_equal': True, 'expected_sheets': len(receipt['expected_sheets'])}))


if __name__ == '__main__':
    main()
