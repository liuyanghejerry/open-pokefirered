#!/usr/bin/env python3
"""Extract mailbox graphics/text from the original source; verify raw ROM bytes.

No renderer, oracle output, or golden image is used as an extraction input.
Requires the reference tree's built tools/gbagfx/gbagfx executable.
"""
import argparse
import hashlib
import json
import pathlib
import re
import struct
import subprocess
from fractions import Fraction


def sha(data):
    return hashlib.sha256(data).hexdigest()


def positions(rom, data):
    found, at = [], 0
    while (at := rom.find(data, at)) >= 0:
        found.append(at)
        at += 1
    return found


def lz_payload(rom, at, size):
    result, cursor = bytearray(), at + 4
    while len(result) < size:
        flag = rom[cursor]; cursor += 1
        for bit in range(7, -1, -1):
            if len(result) >= size:
                break
            if flag & (1 << bit):
                hi, lo = rom[cursor:cursor+2]; cursor += 2
                distance, length = ((hi & 15) << 8 | lo) + 1, (hi >> 4) + 3
                if distance > len(result):
                    raise ValueError('invalid LZ distance')
                for _ in range(length):
                    result.append(result[-distance])
            else:
                result.append(rom[cursor]); cursor += 1
    return bytes(result[:size])


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--reference', type=pathlib.Path, required=True)
    p.add_argument('--rom', type=pathlib.Path, required=True)
    p.add_argument('--output', type=pathlib.Path,
                   default=pathlib.Path(__file__).resolve().parents[1] / 'assets/mailbox_native')
    args = p.parse_args()
    ref, out = args.reference.resolve(), args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    rom = args.rom.read_bytes()
    gfx = ref / 'tools/gbagfx/gbagfx'
    entries = []

    def record(name, data, sources, verify=True):
        matches = positions(rom, data) if verify else []
        verification = 'raw_complete' if matches else 'derived_table'
        if verify and not matches:
            header = b'\x10' + len(data).to_bytes(3, 'little')
            for at in positions(rom, header):
                try:
                    if lz_payload(rom, at, len(data)) == data:
                        matches.append(at)
                except (IndexError, ValueError):
                    continue
            verification = 'gba_lz77_complete_payload'
        if verify and not matches:
            raise ValueError(f'{name}: source bytes absent from supplied ROM')
        (out / name).write_bytes(data)
        entries.append({'file': name, 'bytes': len(data), 'sha256': sha(data),
                        'sources': sources, 'rom_offsets': matches,
                        'rom_verification': verification})

    def convert(source, name):
        src = ref / source
        subprocess.run([str(gfx), str(src), str(out / name)], check=True,
                       capture_output=True)
        data = (out / name).read_bytes()
        record(name, data, [{'path': source, 'sha256': sha(src.read_bytes())}])

    convert('graphics/fonts/latin_normal.png', 'latin-normal.fwlatfont')
    convert('graphics/fonts/japanese_normal.png', 'japanese-normal.fwjpnfont')
    for i in range(10):
        convert(f'graphics/text_window/type{i+1}.png', f'userframe-{i}.4bpp')
        convert(f'graphics/text_window/type{i+1}.png', f'userframe-{i}.gbapal')
    convert('graphics/interface/std_menu.pal', 'std-menu.gbapal')
    convert('graphics/text_window/stdpal_0.pal', 'text-window.gbapal')
    convert('graphics/interface/red_arrow.png', 'arrows.gbapal')
    # The native scroll pair uses the uncompressed payload of red_arrow_other.
    convert('graphics/interface/red_arrow_other.png', 'arrows.4bpp')

    text_source = (ref / 'src/text.c').read_text()
    for symbol, name in [('sFontNormalLatinGlyphWidths', 'latin-normal.widths'),
                         ('sFontNormalJapaneseGlyphWidths', 'japanese-normal.widths')]:
        body = re.search(r'\b' + symbol + r'\[\]\s*=\s*\{(.*?)\};', text_source, re.S)[1]
        data = bytes(int(n) for n in re.findall(r'\d+', body))
        assert len(data) == (280 if 'Japanese' in symbol else 512)
        record(name, data, [{'path': 'src/text.c', 'symbol': symbol,
                             'sha256': sha((ref / 'src/text.c').read_bytes())}])
    trig = (ref / 'src/trig.c').read_text()
    body = re.search(r'gSineTable\[\]\s*=\s*\{(.*?)\};', trig, re.S)[1]
    body = re.sub(r'/\*.*?\*/|//[^\n]*', '', body, flags=re.S)
    sine = [int(Fraction(n) * 256) for n in re.findall(r'Q_8_8\(([^)]+)\)', body)]
    assert len(sine) >= 256
    record('sine256.bin', struct.pack('<256h', *sine[:256]),
           [{'path': 'src/trig.c', 'symbol': 'gSineTable'}])

    cmap = {}
    for line in (ref / 'charmap.txt').read_text().splitlines():
        m = re.match(r"(?:'([^']*)'|([A-Z_][A-Z_0-9]*))\s*=\s*((?:[0-9A-F]{2}(?:\s+|$))+)", line)
        if m:
            key = m[1] if m[1] is not None else '{' + m[2] + '}'
            cmap[key] = bytes.fromhex(m[3])
    for line in (ref / 'charmap.txt').read_text().splitlines():
        if line.startswith("'\\''"):
            cmap["'"] = bytes.fromhex(line.split('=', 1)[1].strip())
    cmap['\n'] = b'\xfe'
    def encode(s):
        encoded, at = bytearray(), 0
        while at < len(s):
            if s[at] == '{':
                end = s.index('}', at) + 1
                token = s[at:end]
            else:
                token, end = s[at], at + 1
            if token not in cmap:
                raise ValueError(f'unmapped source text token {token!r}')
            encoded.extend(cmap[token]); at = end
        encoded.append(255)
        return bytes(encoded)

    symbols = ['gText_ItemStorage', 'gText_Mailbox', 'gText_TurnOff', 'gOtherText_Read',
               'gOtherText_MoveToBag', 'gOtherText_Give2', 'gOtherText_Exit',
               'gText_WhatWouldYouLikeToDo', 'gText_TheresNoMailHere',
               'gText_WhatWouldYouLikeToDoWithPlayersMail', 'gText_MessageWillBeLost',
               'gText_BagIsFull', 'gText_MailReturnedToBagMessageErased',
               'gText_ThereIsNoPokemon', 'gFameCheckerText_Cancel',
               'gText_SelectorArrow2', 'gText_YesNo']
    strings = (ref / 'src/strings.c').read_text()
    texts = []
    for symbol in symbols:
        literal = re.search(r'\b' + symbol + r'\[\]\s*=\s*_\(("(?:\\.|[^"\\])*")\);', strings)[1]
        s = json.loads(literal)
        b = encode(s)
        record(symbol + '.bin', b, [{'path': 'src/strings.c', 'symbol': symbol}])
        texts.append({'symbol': symbol, 'source_text': s, 'encoded_hex': b.hex()})
    (out / 'texts.json').write_text(json.dumps(texts, ensure_ascii=False, indent=2) + '\n')
    manifest = {'status': 'source_native_assets_verified_against_rom',
                'rom_sha256': sha(rom), 'producer_sha256': sha(pathlib.Path(__file__).read_bytes()),
                'gbagfx_sha256': sha(gfx.read_bytes()), 'entries': entries,
                'qualified_scope': 'Source glyph/frame/palette/text bytes; no oracle or product expected pixels used.',
                'notes': ['Compressed matches verify the entire decoded payload, independently of encoder choices.']}
    (out / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
    print(json.dumps({'output': str(out), 'entries': len(entries), 'rom_sha256': sha(rom)}))


if __name__ == '__main__':
    main()
