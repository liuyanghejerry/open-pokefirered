#!/usr/bin/env python3
"""Extract the seven native party TAKE callbacks' real text from source/ROM."""
import argparse
import hashlib
import json
import pathlib
import re


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--reference', required=True, type=pathlib.Path)
    p.add_argument('--rom', required=True, type=pathlib.Path)
    p.add_argument('--output', type=pathlib.Path,
                   default=pathlib.Path(__file__).resolve().parents[1] / 'assets/party_mail_native')
    args = p.parse_args()
    ref, out = args.reference.resolve(), args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    rom = args.rom.read_bytes()
    cmap_source = (ref / 'charmap.txt').read_text()
    cmap = {}
    for line in cmap_source.splitlines():
        m = re.match(r"(?:'([^']*)'|([A-Z_][A-Z_0-9]*))\s*=\s*((?:[0-9A-F]{2}(?:\s+|$))+)", line)
        if m:
            key = m[1] if m[1] is not None else '{' + m[2] + '}'
            cmap[key] = bytes.fromhex(m[3])
        if line.startswith("'\\''"):
            cmap["'"] = bytes.fromhex(line.split('=', 1)[1].strip())
    cmap['\n'] = b'\xfe'

    def encode(text):
        encoded, at = bytearray(), 0
        while at < len(text):
            if text[at] == '{':
                end = text.index('}', at) + 1
                token = text[at:end]
            else:
                token, end = text[at], at + 1
            encoded.extend(cmap[token]); at = end
        encoded.append(255)
        return bytes(encoded)

    def offsets(data):
        found, at = [], 0
        while (at := rom.find(data, at)) >= 0:
            found.append(at); at += 1
        return found

    strings_path = ref / 'src/strings.c'
    strings = strings_path.read_text()
    symbols = ['gText_SendMailToPC', 'gText_MailSentToPC', 'gText_PCMailboxFull',
               'gText_MailMessageWillBeLost', 'gText_MailTakenFromPkmn',
               'gText_BagFullCouldNotRemoveItem', 'gText_MenuBag', 'gText_ChoosePokemon']
    entries = []
    for symbol in symbols:
        literal = re.search(r'\b' + symbol + r'\[\]\s*=\s*_\(("(?:\\.|[^"\\])*")\);', strings)[1]
        text = json.loads(literal)
        encoded = encode(text)
        matches = offsets(encoded)
        if not matches:
            raise ValueError(f'Entire native text/EOS not found in ROM: {symbol}')
        (out / (symbol + '.bin')).write_bytes(encoded)
        entries.append({'symbol': symbol, 'file': symbol + '.bin', 'source_text': text,
                        'encoded_hex': encoded.hex(), 'sha256': sha(encoded),
                        'bytes': len(encoded), 'rom_offsets': matches})
    # BufferBagFullCantTakeItemMessage selects the container name, not an item
    # name, player name or nickname. All twelve stationery items use ITEMS.
    items_path = ref / 'src/data/items.json'
    items = {item['itemId']: item for item in json.loads(items_path.read_text())['items']}
    names = ['ORANGE', 'HARBOR', 'GLITTER', 'MECH', 'WOOD', 'WAVE', 'BEAD',
             'SHADOW', 'TROPIC', 'DREAM', 'FAB', 'RETRO']
    item_pockets = []
    for name in names:
        symbol = 'ITEM_' + name + '_MAIL'
        pocket = items[symbol]['pocket']
        assert pocket == 'POCKET_ITEMS'
        item_pockets.append({'symbol': symbol, 'source_pocket': pocket})
    manifest = {'status': 'source_text_native_bytes_and_eos_verified_against_rom',
                'producer_sha256': sha(pathlib.Path(__file__).read_bytes()),
                'rom_sha256': sha(rom),
                'source_hashes': {str(p.relative_to(ref)): sha(p.read_bytes()) for p in
                                  [strings_path, ref / 'charmap.txt', items_path, ref / 'src/party_menu.c']},
                'entries': entries, 'mail_item_pockets': item_pockets,
                'dynamic_template': {'symbol': 'gText_BagFullCouldNotRemoveItem',
                                     'placeholder': 'FD 02 = STR_VAR_1',
                                     'value_for_all_twelve_mail_items': 'gText_MenuBag',
                                     'source_function': 'BufferBagFullCantTakeItemMessage'},
                'scope': 'Actual source/ROM text only. Oracle message markers 1..6 and Rust expected outputs were not inputs.'}
    (out / 'manifest.json').write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + '\n')
    print(json.dumps({'entries': len(entries), 'mail_item_pockets': len(item_pockets),
                      'manifest_sha256': sha((out / 'manifest.json').read_bytes())}))


if __name__ == '__main__':
    main()
