#!/usr/bin/env python3
"""Extract the original two diploma layouts, tiles, palettes and native text.

Reads pinned Git objects, including assets omitted by a sparse checkout.
No ROM, save, generated image or hand-drawn replacement is required.
"""
import argparse
import hashlib
import io
import json
import re
import struct
import subprocess
from pathlib import Path
from PIL import Image
from reproduce_tm_field_context_original import COMMIT


def extract(reference):
    inputs = {}
    def read(path):
        raw = subprocess.check_output(['git', '-C', str(reference), 'show', f'{COMMIT}:{path}'])
        inputs[path] = hashlib.sha256(raw).hexdigest()
        return raw

    image = Image.open(io.BytesIO(read('graphics/diploma/diploma.png')))
    assert image.mode == 'P' and image.size == (128, 128)
    pixels = [image.getpixel((tx+x, ty+y)) & 15
              for ty in range(0, 128, 8) for tx in range(0, 128, 8)
              for y in range(8) for x in range(8)]
    tiles = bytes(pixels[i] | pixels[i+1] << 4 for i in range(0, len(pixels), 2))
    palette = image.getpalette()
    def gba_palette(rgb):
        return b''.join(struct.pack('<H', (r >> 3) | (g >> 3) << 5 | (b >> 3) << 10)
                        for r, g, b in rgb)
    outputs = {
        'diploma.4bpp': tiles,
        'diploma.gbapal': gba_palette(zip(palette[::3], palette[1::3], palette[2::3])),
        'diploma.bin': read('graphics/diploma/diploma.bin'),
    }
    # Diploma does not reload text bank15: InitOverworldBgs supplied this
    # palette before the designer's message. Keep that inherited source.
    text_palette = read('graphics/text_window/stdpal_0.pal').decode().splitlines()
    outputs['field-text.gbapal'] = gba_palette([tuple(map(int, row.split())) for row in text_palette[3:]])
    charmap = read('charmap.txt').decode()
    chars = {m[1]: bytes.fromhex(m[2]) for m in re.finditer(
        r"^'(.*)'\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)", charmap, re.M)}
    tokens = {m[1]: bytes.fromhex(m[2]) for m in re.finditer(
        r'^([A-Z][A-Z0-9_]*)\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)', charmap, re.M)}
    strings = read('src/strings.c').decode()
    for name in ['Player', 'ThisDocument', 'GameFreak', 'National', 'Kanto']:
        value = re.search(r'gText_Diploma_' + name + r'\[\] = _\("(.*?)"\);', strings)[1]
        result = bytearray()
        i = 0
        while i < len(value):
            if value[i] == '{':
                end = value.index('}', i)
                for token in value[i+1:end].split():
                    result.extend(bytes([int(token, 16)]) if token.startswith('0x') else tokens[token])
                i = end + 1
            elif value[i:i+2] == '\\n':
                result.append(254); i += 2
            else:
                result.extend(chars[value[i]]); i += 1
        outputs[name + '.bin'] = bytes(result) + b'\xff'
    assert len(outputs['diploma.bin']) == 4096 and len(outputs['diploma.gbapal']) == 64
    outputs['source.json'] = (json.dumps(dict(commit=COMMIT, inputs=inputs,
        outputs={name: hashlib.sha256(raw).hexdigest() for name, raw in outputs.items()}), indent=2) + '\n').encode()
    return outputs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--output', type=Path, default=Path(__file__).resolve().parents[2] / 'assets/diploma_native')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    outputs = extract(args.reference)
    if not args.check: args.output.mkdir(parents=True, exist_ok=True)
    for name, raw in outputs.items():
        if args.check: assert (args.output/name).read_bytes() == raw, name
        else: (args.output/name).write_bytes(raw)
    print(f"{'Verified' if args.check else 'Extracted'} {len(outputs)} original diploma assets")


if __name__ == '__main__': main()
