#!/usr/bin/env python3
"""Extract the original mailbox GIVE prompt/results and qualify their ROM bytes."""
import argparse
import hashlib
import json
import pathlib
import re


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', required=True, type=pathlib.Path)
    parser.add_argument('--rom', required=True, type=pathlib.Path)
    parser.add_argument('--output', type=pathlib.Path,
                        default=pathlib.Path(__file__).resolve().parents[1] / 'assets/party_mail_give_native')
    parser.add_argument('--check', action='store_true', help='Verify without changing outputs.')
    args = parser.parse_args()
    reference, output = args.reference.resolve(), args.output.resolve()
    rom = args.rom.read_bytes()
    strings_path = reference / 'src/strings.c'
    strings = strings_path.read_text()
    party_path = reference / 'src/party_menu.c'
    party = party_path.read_text()
    data_path = reference / 'src/data/party_menu.h'
    data = data_path.read_text()
    charmap_path = reference / 'charmap.txt'
    charmap = {}
    for line in charmap_path.read_text().splitlines():
        match = re.match(r"(?:'([^']*)'|([A-Z_][A-Z_0-9]*))\s*=\s*((?:[0-9A-F]{2}(?:\s+|$))+)", line)
        if match:
            token = match[1] if match[1] is not None else '{' + match[2] + '}'
            charmap[token] = bytes.fromhex(match[3])
        if line.startswith("'\\''"):
            charmap["'"] = bytes.fromhex(line.split('=', 1)[1].strip())
    charmap['\n'] = b'\xfe'

    def encode(text):
        encoded, position = bytearray(), 0
        while position < len(text):
            end = text.index('}', position) + 1 if text[position] == '{' else position + 1
            encoded.extend(charmap[text[position:end]])
            position = end
        encoded.append(0xff)
        return bytes(encoded)

    entry_call = ('InitPartyMenu(PARTY_MENU_TYPE_FIELD, PARTY_LAYOUT_SINGLE, '
                  'PARTY_ACTION_GIVE_MAILBOX_MAIL, FALSE, PARTY_MSG_GIVE_TO_WHICH_MON, '
                  'Task_HandleChooseMonInput, Mailbox_ReturnToMailListAfterDeposit);')
    assert entry_call in party
    assert re.search(r'\[PARTY_MSG_GIVE_TO_WHICH_MON\]\s*=\s*gText_GiveToWhichPokemon,', data)
    assert 'DisplayPartyMenuMessage(gText_PkmnHoldingItemCantHoldMail, TRUE);' in party
    assert 'DisplayPartyMenuMessage(gText_MailTransferredFromMailbox, TRUE);' in party
    symbols = [
        ('gText_GiveToWhichPokemon', 'party_prompt'),
        ('gText_PkmnHoldingItemCantHoldMail', 'held_item_refusal'),
        ('gText_MailTransferredFromMailbox', 'transfer_success'),
    ]
    entries, outputs = [], {}
    for symbol, role in symbols:
        match = re.search(r'\b' + symbol + r'\[\]\s*=\s*_\(("(?:\\.|[^"\\])*")\);', strings)
        if match is None:
            raise ValueError(f'Original text missing: {symbol}')
        text = json.loads(match[1])
        encoded = encode(text)
        offsets, position = [], 0
        while (position := rom.find(encoded, position)) >= 0:
            offsets.append(position)
            position += 1
        if not offsets:
            raise ValueError(f'Entire native text with EOS not found in ROM: {symbol}')
        filename = symbol + '.bin'
        outputs[filename] = encoded
        entries.append({'symbol': symbol, 'role': role, 'file': filename,
                        'source': 'src/strings.c', 'source_line': strings.count('\n', 0, match.start()) + 1,
                        'source_text': text, 'encoded_hex': encoded.hex(),
                        'bytes': len(encoded), 'sha256': sha(encoded), 'rom_offsets': offsets})
    manifest = {
        'status': 'source_text_native_bytes_and_eos_verified_against_rom',
        'producer_sha256': sha(pathlib.Path(__file__).read_bytes()),
        'rom_sha256': sha(rom),
        'source_hashes': {str(path.relative_to(reference)): sha(path.read_bytes())
                          for path in [strings_path, charmap_path, party_path, data_path]},
        'entries': entries,
        'original_calls': {
            'entry': 'ChooseMonToGiveMailFromMailbox',
            'prompt_index': 'PARTY_MSG_GIVE_TO_WHICH_MON',
            'prompt_table': 'sActionStringTable',
            'selection': 'TryGiveMailToSelectedMon',
            'both_results_keep_open': True,
            'next_task': 'Task_UpdateHeldItemSpriteAndClosePartyMenu',
            'return_callback': 'Mailbox_ReturnToMailListAfterDeposit',
        },
        'scope': 'Production strings come from original source/charmap and complete ROM byte matches. '
                 'No C oracle markers, generated expected outputs, or reconstructed player/sender text were inputs.',
    }
    outputs['manifest.json'] = (json.dumps(manifest, indent=2, ensure_ascii=False) + '\n').encode()
    if args.check:
        for name, expected in outputs.items():
            if (output / name).read_bytes() != expected:
                raise ValueError(f'Asset differs from source/ROM extraction: {name}')
    else:
        output.mkdir(parents=True, exist_ok=True)
        for name, payload in outputs.items():
            (output / name).write_bytes(payload)
    print(json.dumps({'mode': 'check' if args.check else 'extract', 'entries': len(entries),
                      'manifest_sha256': sha(outputs['manifest.json'])}))


if __name__ == '__main__':
    main()
