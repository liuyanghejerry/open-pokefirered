#!/usr/bin/env python3
"""Extract original tutor party-box labels, independently of the frozen eight messages."""
import argparse
import hashlib
import json
import pathlib
import re


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=pathlib.Path, required=True)
    parser.add_argument('--rom', type=pathlib.Path, required=True)
    parser.add_argument('--output', type=pathlib.Path,
                        default=pathlib.Path(__file__).resolve().parents[1] / 'assets/field_tutor_native/labels')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    reference, output = args.reference.resolve(), args.output.resolve()
    rom = args.rom.read_bytes()
    if sha(rom) != '3d0c79f1627022e18765766f6cb5ea067f6b5bf7dca115552189ad65a5c3a8ac':
        raise ValueError('ROM does not match qualified BPRE revision0.')
    paths = ['src/strings.c', 'charmap.txt', 'src/data/party_menu.h',
             'include/constants/party_menu.h', 'src/party_menu.c']
    source = {path: (reference / path).read_text() for path in paths}
    charmap = {}
    for line in source['charmap.txt'].splitlines():
        match = re.match(r"^('(?:\\.|[^'])*'|[A-Za-z_][A-Za-z_0-9]*)\s*=\s*"
                         r"([0-9A-Fa-f]{2}(?:\s+[0-9A-Fa-f]{2})*)(?:\s*@.*)?$", line)
        if match:
            key = match[1]
            charmap[key[1:-1].replace("\\'", "'") if key.startswith("'") else key] = bytes.fromhex(match[2])
    constants = {name: int(value) for name, value in re.findall(
        r'^#define\s+(PARTYBOX_DESC_\w+)\s+(\d+)\b', source['include/constants/party_menu.h'], re.M)}
    symbols = [('gText_Able3', 'PARTYBOX_DESC_ABLE_2', 'able.bin'),
               ('gText_NotAble2', 'PARTYBOX_DESC_NOT_ABLE_2', 'not_able.bin'),
               ('gText_Learned', 'PARTYBOX_DESC_LEARNED', 'learned_label.bin')]
    outputs, entries = {}, []
    for symbol, description, filename in symbols:
        assert re.search(r'\[' + description + r'\]\s*=\s*' + symbol + r',', source['src/data/party_menu.h'])
        match = re.search(r'\b' + symbol + r'\[\]\s*=\s*_\(("(?:\\.|[^"\\])*")\);', source['src/strings.c'])
        if match is None:
            raise ValueError(f'Original symbol absent: {symbol}')
        text = json.loads(match[1])
        encoded = b''.join(charmap[character] for character in text) + b'\xff'
        offsets, at = [], 0
        while (at := rom.find(encoded, at)) >= 0:
            offsets.append(at)
            at += 1
        if not offsets:
            raise ValueError(f'Entire label/EOS absent from ROM: {symbol}')
        outputs[filename] = encoded
        entries.append({'symbol': symbol, 'file': filename, 'source_text': text,
                        'source_line': source['src/strings.c'].count('\n', 0, match.start()) + 1,
                        'description_constant': description, 'description_id': constants[description],
                        'bytes': len(encoded), 'sha256': sha(encoded), 'encoded_hex': encoded.hex(),
                        'rom_offsets': offsets})
    assert [entry['description_id'] for entry in entries] == [7, 8, 9]
    assert 'FONT_NORMAL_COPY_1, menuBox->infoRects->descTextLeft' in source['src/party_menu.c']
    manifest = {'status': 'original_tutor_description_labels_source_and_complete_ROM_bytes_verified',
                'producer_sha256': sha(pathlib.Path(__file__).read_bytes()), 'rom_sha256': sha(rom),
                'source_hashes': {path: sha((reference / path).read_bytes()) for path in paths},
                'entries': entries, 'font': 'FONT_NORMAL_COPY_1',
                'caller': 'DisplayPartyPokemonDescriptionText -> sDescriptionStringTable[stringId]',
                'scope': 'Exact original text/description-ID/font selection source proof only; no renderer or product output inputs, pixel/timing execution or unique symbol-address claim.'}
    outputs['manifest.json'] = (json.dumps(manifest, ensure_ascii=False, indent=2) + '\n').encode()
    if args.check:
        for filename, expected in outputs.items():
            if (output / filename).read_bytes() != expected:
                raise ValueError(f'Changed label extraction: {filename}')
    else:
        output.mkdir(parents=True, exist_ok=True)
        if any((output / filename).exists() for filename in outputs):
            raise ValueError('Refusing to overwrite existing outputs; use --check.')
        for filename, payload in outputs.items():
            with (output / filename).open('xb') as file:
                file.write(payload)
    print(json.dumps({'mode': 'check' if args.check else 'extract', 'entries': 3,
                      'manifest_sha256': sha(outputs['manifest.json'])}))


if __name__ == '__main__':
    main()
