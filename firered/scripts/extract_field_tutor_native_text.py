#!/usr/bin/env python3
"""Extract eight original party-tutor messages and verify their complete ROM bytes.

Only original strings.c/charmap and the supplied retail ROM provide text.
Placeholders, paragraph/wait controls, pauses, sound IDs and EOS stay encoded.
No product text, renderer output or oracle output is an extraction input.
"""
import argparse
import hashlib
import json
import pathlib
import re


ROM_SHA256 = '3d0c79f1627022e18765766f6cb5ea067f6b5bf7dca115552189ad65a5c3a8ac'
SYMBOLS = [
    ('gText_PkmnCantLearnMove', 'cant_learn.bin'),
    ('gText_PkmnAlreadyKnows', 'already_knows.bin'),
    ('gText_PkmnLearnedMove3', 'learned_move.bin'),
    ('gText_PkmnNeedsToReplaceMove', 'needs_replace.bin'),
    ('gText_WhichMoveToForget', 'which_move.bin'),
    ('gText_12PoofForgotMove', 'poof_forgot.bin'),
    ('gText_StopLearningMove2', 'stop_learning.bin'),
    ('gText_MoveNotLearned', 'not_learned.bin'),
]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=pathlib.Path, required=True)
    parser.add_argument('--rom', type=pathlib.Path, required=True)
    parser.add_argument('--output', type=pathlib.Path,
                        default=pathlib.Path(__file__).resolve().parents[1] / 'assets/field_tutor_native')
    parser.add_argument('--check', action='store_true', help='Verify all outputs without changing them.')
    args = parser.parse_args()
    reference, output = args.reference.resolve(), args.output.resolve()
    rom = args.rom.read_bytes()
    if sha(rom) != ROM_SHA256:
        raise ValueError('The supplied ROM is not the qualified BPRE revision0 ROM.')
    strings_path = reference / 'src/strings.c'
    charmap_path = reference / 'charmap.txt'
    party_path = reference / 'src/party_menu.c'
    strings, party = strings_path.read_text(), party_path.read_text()
    charmap = {}
    for line in charmap_path.read_text().splitlines():
        match = re.match(r"^('(?:\\.|[^'])*'|[A-Za-z_][A-Za-z_0-9]*)\s*=\s*"
                         r"([0-9A-Fa-f]{2}(?:\s+[0-9A-Fa-f]{2})*)(?:\s*@.*)?$", line)
        if match:
            key = match[1]
            if key.startswith("'"):
                key = key[1:-1].replace("\\'", "'")
            charmap[key] = bytes.fromhex(match[2])

    def encode(raw):
        encoded, controls, position = bytearray(), [], 0
        while position < len(raw):
            start = position
            if raw[position] == '{':
                end = raw.index('}', position)
                token = raw[position:end + 1]
                payload = bytearray()
                for part in raw[position + 1:end].split():
                    if re.fullmatch(r'0x[0-9a-fA-F]+|[0-9]+', part):
                        value = int(part, 16 if part.startswith('0x') else 10)
                        if not 0 <= value <= 255:
                            raise ValueError(f'Native control argument is not a byte: {part}')
                        payload.append(value)
                    else:
                        payload.extend(charmap[part])
                position = end + 1
                controls.append({'source_token': token, 'source_offset': start,
                                 'encoded_offset': len(encoded), 'encoded_hex': payload.hex()})
            elif raw[position] == '\\':
                token = raw[position:position + 2]
                payload = charmap[token] if token in charmap else charmap[token[1]]
                position += 2
                controls.append({'source_token': token, 'source_offset': start,
                                 'encoded_offset': len(encoded), 'encoded_hex': payload.hex()})
            else:
                payload = charmap[raw[position]]
                position += 1
            encoded.extend(payload)
        encoded.append(255)
        return bytes(encoded), controls

    entries, outputs = [], {}
    for symbol, filename in SYMBOLS:
        match = re.search(r'\b' + symbol + r'\[\]\s*=\s*_\("((?:\\.|[^"\\])*)"\);', strings)
        if match is None:
            raise ValueError(f'Original source symbol missing: {symbol}')
        calls = [number for number, line in enumerate(party.splitlines(), 1) if symbol in line]
        if not calls:
            raise ValueError(f'Original party-menu caller missing: {symbol}')
        raw = match[1]
        encoded, controls = encode(raw)
        positions, at = [], 0
        while (at := rom.find(encoded, at)) >= 0:
            positions.append(at)
            at += 1
        if not positions:
            raise ValueError(f'Entire native text including EOS absent from ROM: {symbol}')
        outputs[filename] = encoded
        entries.append({'symbol': symbol, 'file': filename, 'source': 'src/strings.c',
                        'source_line': strings.count('\n', 0, match.start()) + 1,
                        'source_raw_contents': raw, 'source_party_menu_call_lines': calls,
                        'encoded_hex': encoded.hex(), 'bytes': len(encoded), 'sha256': sha(encoded),
                        'rom_offsets': positions, 'controls_and_placeholders': controls})
    manifest = {
        'status': 'original_source_charmap_complete_native_text_and_eos_verified_against_rom',
        'producer_sha256': sha(pathlib.Path(__file__).read_bytes()),
        'rom_sha256': sha(rom), 'rom_bytes': len(rom),
        'source_hashes': {str(path.relative_to(reference)): sha(path.read_bytes())
                          for path in [strings_path, charmap_path, party_path]},
        'entries': entries,
        'placeholder_contract': {'STR_VAR_1': charmap['STR_VAR_1'].hex(),
                                 'STR_VAR_2': charmap['STR_VAR_2'].hex()},
        'scope': 'Exact original encoded string resources only. No placeholder expansion, text-printer '
                 'execution, UI/task timing, audio playback or original symbol-address proof is asserted. '
                 'All complete byte-match offsets are recorded when identical text occurs more than once.',
    }
    outputs['manifest.json'] = (json.dumps(manifest, ensure_ascii=False, indent=2) + '\n').encode()
    if args.check:
        for filename, expected in outputs.items():
            if (output / filename).read_bytes() != expected:
                raise ValueError(f'Asset differs from original source/ROM: {filename}')
    else:
        output.mkdir(parents=True, exist_ok=True)
        if any((output / filename).exists() for filename in outputs):
            raise ValueError('Refusing to overwrite existing extraction outputs; use --check or a new output directory.')
        for filename, payload in outputs.items():
            with (output / filename).open('xb') as file:
                file.write(payload)
    print(json.dumps({'mode': 'check' if args.check else 'extract', 'entries': len(entries),
                      'manifest_sha256': sha(outputs['manifest.json'])}))


if __name__ == '__main__':
    main()
