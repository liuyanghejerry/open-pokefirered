#!/usr/bin/env python3
"""Extract every native field-object AnimCmd, pointer table and step position.

Commands retain their four-byte union words. Graphics bindings cover all 152
IDs; absent pointer-table slots stay null rather than inventing animations.
"""
import argparse
import json
import re
from pathlib import Path
from extract_flags import defines, evaluate

ROOT = Path(__file__).resolve().parent.parent

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('decomp', type=Path)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    src = args.decomp
    env = {}
    for name, expression in defines(src / 'include/constants/event_object_movement.h'):
        try:
            env[name] = evaluate(expression, env)
        except (ValueError, KeyError, SyntaxError):
            pass
    source = (src / 'src/data/object_events/object_event_anims.h').read_text()
    source = re.sub(r'/\*.*?\*/|//[^\n]*', '', source, flags=re.S)
    animations = {}
    for name, block in re.findall(r'static const union AnimCmd (\w+)\[\] = \{(.*?)\};', source, re.S):
        commands = []
        for statement in block.splitlines():
            statement = statement.strip().rstrip(',')
            if not statement:
                continue
            if statement == 'ANIMCMD_END':
                commands.append([-1, 0])
                continue
            match = re.fullmatch(r'ANIMCMD_(FRAME|JUMP|LOOP)\((.*?)\)', statement)
            assert match, (name, statement)
            kind, arguments = match.groups()
            parts = [part.strip() for part in arguments.split(',')]
            if kind == 'FRAME':
                image, duration = [evaluate(part, env) for part in parts[:2]]
                assert 0 <= image < 32768 and 0 <= duration < 64
                flags = 0
                for part in parts[2:]:
                    flag = re.fullmatch(r'\.(hFlip|vFlip)\s*=\s*(TRUE|FALSE)', part)
                    assert flag, (name, part)
                    if flag[2] == 'TRUE':
                        flags |= 64 if flag[1] == 'hFlip' else 128
                commands.append([image, duration | flags])
            else:
                value = evaluate(arguments, env)
                assert 0 <= value < 64
                commands.append([-2 if kind == 'JUMP' else -3, value])
        assert commands
        animations[name] = commands
    tables = {}
    for name, block in re.findall(r'static const union AnimCmd \*const (\w+)\[\] = \{(.*?)\};', source, re.S):
        slots = {}
        next_index = 0
        for statement in block.splitlines():
            statement = statement.strip().rstrip(',')
            if not statement:
                continue
            match = re.fullmatch(r'(?:\[(.*?)\]\s*=\s*)?(\w+)', statement)
            assert match, (name, statement)
            index = evaluate(match[1], env) if match[1] is not None else next_index
            assert index not in slots and match[2] in animations
            slots[index] = match[2]
            next_index = index + 1
        tables[name] = [slots.get(index) for index in range(max(slots) + 1)]
    ids = json.loads((ROOT / 'assets/object_graphics.json').read_text())
    info = (src / 'src/data/object_events/object_event_graphics_info.h').read_text()
    blocks = dict(re.findall(r'const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\};', info, re.S))
    pointers = (src / 'src/data/object_events/object_event_graphics_info_pointers.h').read_text()
    bindings = [None] * 152
    for token, pointer in re.findall(r'\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)', pointers):
        table = re.search(r'\.anims\s*=\s*(\w+)', blocks[pointer])[1]
        assert table in tables and bindings[ids[token]] is None
        bindings[ids[token]] = table
    assert all(bindings)
    step_block = source.split('sStepAnimTables[] = {', 1)[1]
    positions = {}
    for table, values in re.findall(r'\.anims\s*=\s*(\w+),\s*\.animPos\s*=\s*\{([^}]*)\}', step_block):
        pos = [int(value.strip()) for value in values.split(',')]
        assert table in tables and len(pos) == 4
        positions[table] = pos
    result = dict(animations=animations, tables=tables, graphics=bindings, step_positions=positions)
    out = ROOT / 'assets/object_animations.json'
    text = json.dumps(result, sort_keys=True, indent=2) + '\n'
    if args.check:
        assert out.read_text() == text, 'native object animation tables differ'
    else:
        out.write_text(text)
    print(f'{len(animations)} animation programs, {len(tables)} tables, 152 graphics bindings, {len(positions)} step tables verified')

if __name__ == '__main__':
    main()
