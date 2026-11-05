#!/usr/bin/env python3
"""Extract native Fame Checker art, text streams and source tables (no redraws)."""
import argparse
import hashlib
import io
import json
import re
import struct
import subprocess
import tempfile
from pathlib import Path
from PIL import Image
from reproduce_tm_field_context_original import COMMIT


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--decomp', type=Path, default=Path('/tmp/open-pokefirered-audit-reference'))
    parser.add_argument('--rom', type=Path, help='Optionally verify raw text bytes against a local BPRE rev0 ROM')
    parser.add_argument('--out', type=Path, default=Path(__file__).resolve().parents[2] / 'assets/fame_checker_native')
    args = parser.parse_args()
    root, out = args.decomp, args.out
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip() == COMMIT
    out.mkdir(parents=True, exist_ok=True)
    inputs = {}

    def read(path):
        raw = (root / path).read_bytes()
        inputs[path] = hashlib.sha256(raw).hexdigest()
        return raw

    def source(path):
        return read(path).decode()

    def array(src, name):
        return re.search(r'\b' + name + r'\s*\[[^]]*\]\s*=\s*\{(.*?)\n\};', src, re.S)[1]

    def words(raw):
        return list(struct.unpack('<' + 'H' * (len(raw) // 2), raw))

    # Use the upstream conversion tool, including the original truncated tile counts.
    gfx = root / 'tools/gbagfx/gbagfx'
    if not gfx.exists():
        subprocess.run(['make', '-C', str(gfx.parent)], check=True)
    read('graphics_file_rules.mk')
    for path in sorted((gfx.parent).glob('*.c')):
        read(str(path.relative_to(root)))

    def converted(path, extension, options=()):
        read(path)
        with tempfile.TemporaryDirectory(prefix='fame-art-') as temp:
            dest = Path(temp) / ('asset.' + extension)
            subprocess.run([str(gfx), str(root / path), str(dest), *options], check=True)
            return dest.read_bytes()

    def art(path, tiles=None, palette_path=None):
        im = Image.open(io.BytesIO(read(path)))
        assert im.mode == 'P'
        opts = [] if tiles is None else ['-num_tiles', str(tiles), '-Wnum_tiles']
        return dict(width=im.width, height=im.height,
                    tiles=list(converted(path, '4bpp', opts)),
                    palette=words(converted(palette_path or path, 'gbapal')))

    src = source('src/fame_checker.c')
    text_c = source('src/strings.c')
    text_inc = source('data/text/fame_checker.inc')
    cmap = source('charmap.txt')
    chars = {m[1]: bytes.fromhex(m[2]) for m in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)", cmap, re.M)}
    chars["'"] = chars["\\'"]
    tokens = {m[1]: bytes.fromhex(m[2]) for m in re.finditer(r'^([A-Z][A-Z0-9_]*)\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)', cmap, re.M)}

    def encode(text):
        raw = bytearray()
        i = 0
        while i < len(text):
            if text[i] == '{':
                end = text.index('}', i)
                for token in text[i+1:end].split():
                    raw.extend(tokens[token])
                i = end + 1
            elif text[i] == '\\':
                escape = text[i+1]
                raw.extend({'n': b'\xfe', 'p': b'\xfb', 'l': b'\xfa'}[escape])
                i += 2
            else:
                raw.extend(chars[text[i]])
                i += 1
        if not raw or raw[-1] != 255:
            raw.append(255)
        assert raw[-1] == 255
        return list(raw)

    texts = {}
    for match in re.finditer(r'^(gFameChecker\w+)::[^\n]*\n(.*?)(?=^\w+::|\Z)', text_inc, re.M | re.S):
        texts[match[1]] = encode(''.join(re.findall(r'\.string "((?:\\.|[^"\\])*)"', match[2])))
    for match in re.finditer(r'const u8 (gFameChecker\w+)\[\] = _\("((?:\\.|[^"\\])*)"\);', text_c):
        texts[match[1]] = encode(match[2])

    tables = {}
    for name in ['sFameCheckerNameAndQuotesPointers', 'sFameCheckerFlavorTextPointers',
                 'sFlavorTextOriginLocationTexts', 'sFlavorTextOriginObjectNameTexts']:
        names = re.findall(r'\bgFameChecker\w+', array(src, name))
        assert len(names) == (32 if name == 'sFameCheckerNameAndQuotesPointers' else 96)
        assert all(name in texts for name in names)
        tables[name] = names
    npc_ids = re.findall(r'\bOBJ_EVENT_GFX_\w+', array(src, 'sFameCheckerArrayNpcGraphicsIds'))
    assert len(npc_ids) == 96
    graphics = {}
    for name in ['bg', 'bill', 'cursor', 'daisy', 'mr_fuji', 'prof_oak', 'question_mark', 'spinning_pokeball']:
        graphics[name] = art('graphics/fame_checker/' + name + '.png', {'bg': 165, 'spinning_pokeball': 15}.get(name))
    graphics['silhouette'] = dict(palette=words(converted('graphics/fame_checker/silhouette.pal', 'gbapal')))
    source('src/menu_indicators.c')
    graphics['scroll_arrows'] = art('graphics/interface/red_arrow_other.png', palette_path='graphics/interface/red_arrow.pal')
    source('src/new_menu_helpers.c')
    source('src/text_window.c')
    source('src/text_window_graphics.c')
    graphics['message_frame'] = art('graphics/text_window/menu_message.png', palette_path='graphics/text_window/stdpal_0.pal')
    graphics['help_palette'] = dict(palette=words(converted('graphics/text_window/stdpal_2.pal', 'gbapal')))

    maps = {str(i): words(read(f'graphics/fame_checker/tilemap{i}.bin')) for i in [1, 2, 3]}

    ptrs = source('src/data/object_events/object_event_graphics_info_pointers.h')
    infos = source('src/data/object_events/object_event_graphics_info.h')
    pics = source('src/data/object_events/object_event_pic_tables.h')
    objects = source('src/data/object_events/object_event_graphics.h')
    movement = source('src/event_object_movement.c')
    # FCSetup_ResetTasksAndSpriteResources calls InitObjectEventPalettes(0),
    # which patches all ten normal slots, including player/reflection slots.
    object_tags = re.findall(r'\bOBJ_EVENT_PAL_TAG_\w+', array(movement, 'sObjectPaletteTags0'))
    assert len(object_tags) == 10
    for slot, tag in enumerate(object_tags):
        symbol = re.search(r'\{(\w+),\s*' + tag + r'\}', movement)[1]
        path = re.search(r'\b' + symbol + r'\[\] = INCBIN_U16\("([^"]+)"', objects)[1].replace('.gbapal', '.pal')
        graphics[f'initial_object_palette_{slot}'] = dict(palette=words(converted(path, 'gbapal')))
    anims = source('src/data/object_events/object_event_anims.h')
    slots = source('include/event_object_movement.h')
    slot_names = re.findall(r'\bPALSLOT_\w+', re.search(r'enum\s*\{(.*?)\};', slots, re.S)[1])
    npc_art = {}
    for gfx_id in sorted(set(npc_ids)):
        info = re.search(r'\[' + gfx_id + r'\]\s*=\s*&([\w]+)', ptrs)[1]
        body = re.search(r'\b' + info + r'\s*=\s*\{(.*?)\};', infos, re.S)[1]
        field = lambda key: re.search(r'\.' + key + r'\s*=\s*([\w]+)', body)[1]
        frame = re.search(r'overworld_frame\((\w+),\s*(\d+),\s*(\d+),\s*(\d+)\)', array(pics, field('images')))
        symbol, tw, th, index = frame.groups()
        assert int(index) == 0
        # Every used object starts on south/still frame 0; reject other tables.
        assert field('anims') in ['sAnimTable_Standard', 'sAnimTable_Inanimate']
        assert re.search(r'ANIMCMD_FRAME\(0,', array(anims, 'sAnim_FaceSouth'))
        assert re.search(r'ANIMCMD_FRAME\(0,', array(anims, 'sAnim_StayStill'))
        path = re.search(r'\b' + symbol + r'\[\] = INCBIN_U16\("([^"]+)"', objects)[1].replace('.4bpp', '.png')
        width, height = int(field('width')), int(field('height'))
        im = Image.open(io.BytesIO(read(path)))
        assert im.mode == 'P' and width == int(tw)*8 and height == int(th)*8
        # overworld_frame frame 0 is the top-left frame in the original sheet.
        pixels = list(im.crop((0, 0, width, height)).tobytes())
        assert max(pixels) < 16
        pal_symbol = re.search(r'\{(\w+),\s*' + field('paletteTag') + r'\}', movement)[1]
        pal_path = re.search(r'\b' + pal_symbol + r'\[\] = INCBIN_U16\("([^"]+)"', objects)[1].replace('.gbapal', '.pal')
        npc_art[gfx_id] = dict(width=width, height=height, pixels=pixels,
                              palette=words(converted(pal_path, 'gbapal')),
                              palette_slot=slot_names.index(field('paletteSlot')))

    trainer_graphics = source('src/data/graphics/trainers.h')
    trainers = source('src/data/trainers.h')
    people = re.findall(r'\[FAMECHECKER_(\w+)\]\s*=\s*(\w+)', array(src, 'sTrainerIdxs'))
    assert len(people) == 16
    list_names, portraits = [], []
    nontrainers = re.findall(r'\bgFameChecker\w+', array(src, 'sNonTrainerNamePointers'))
    for key, trainer in people:
        if trainer.startswith('FAME_CHECKER_'):
            index = {'OAK': 0, 'DAISY': 1, 'BILL': 2, 'MRFUJI': 3}[key]
            list_names.append(texts[nontrainers[index]])
            portraits.append(['prof_oak', 'daisy', 'bill', 'mr_fuji'][index])
        else:
            body = re.search(r'\[' + trainer + r'\]\s*=\s*\{(.*?)\n    \},', trainers, re.S)[1]
            list_names.append(encode(re.search(r'\.trainerName\s*=\s*_\("([^"]*)"\)', body)[1]))
            pic = re.search(r'\.trainerPic\s*=\s*TRAINER_PIC_(\w+)', body)[1].lower()
            image_path = 'graphics/trainers/front_pics/' + pic + '_front_pic.png'
            pal_path = 'graphics/trainers/palettes/' + pic + '.pal'
            assert image_path.replace('.png', '.4bpp.lz') in trainer_graphics
            graphics[key] = art(image_path, palette_path=pal_path)
            portraits.append(key)
    windows = []
    for body in re.findall(r'\[FCWINDOWID_\w+\]\s*=\s*\{(.*?)\}', array(src, 'sUIWindowTemplates'), re.S):
        window = {}
        for name, expr in re.findall(r'\.(\w+)\s*=\s*([^,\n]+)', body):
            assert re.fullmatch(r'[\d +*]+', expr)
            window[name] = eval(expr, {'__builtins__': {}}, {})
        windows.append(window)
    assert len(windows) == 4
    data = dict(texts=texts, tables=tables, graphics=graphics, maps=maps, npc_ids=npc_ids,
                npcs=npc_art, list_names=list_names, portraits=portraits, windows=windows)
    if args.rom:
        rom = args.rom.read_bytes()
        assert rom[0xac:0xb0] == b'BPRE' and rom[0xbc] == 0
        addresses = dict(re.findall(r'^(\w+):: @ (0x[0-9A-Fa-f]+)', text_inc, re.M))
        checks = []
        for name, value in texts.items():
            raw = bytes(value)
            if name in addresses:
                offset = int(addresses[name], 16) - 0x8000000
                method = 'annotated_source_address'
                matched = rom[offset:offset+len(raw)] == raw
            else:
                offset = rom.find(raw)
                method = 'byte_search'
                matched = offset >= 0
            checks.append(dict(name=name, offset=offset, bytes=len(raw), method=method, match=matched))
        assert all(check['match'] for check in checks), [check for check in checks if not check['match']]
        (out / 'ui-rom-text-check.json').write_text(json.dumps(dict(rom_sha256=hashlib.sha256(rom).hexdigest(), strings=checks), indent=2) + '\n')
    (out / 'ui-data.json').write_text(json.dumps(data, separators=(',', ':')) + '\n')
    (out / 'ui-manifest.json').write_text(json.dumps(dict(commit=COMMIT, source_sha256=inputs,
        output_sha256=hashlib.sha256((out / 'ui-data.json').read_bytes()).hexdigest(),
        scope='Original indexed tiles, RGB555 palettes, text controls, pointer order, NPC frame zero and window templates. No UI callback timing claim.'), indent=2) + '\n')
    print(f'{len(texts)} native strings, {len(npc_art)} NPC icons, {len(portraits)} portraits, {len(windows)} windows')

if __name__ == '__main__':
    main()
