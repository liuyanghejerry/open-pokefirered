#!/usr/bin/env python3
"""Extract BPRE rev0 map object headers and Continue's 64 script words.

Validate every normal/clone header against the decomp before emitting bytes.
The loader resolves clones at runtime and deliberately preserves trailing slots.
"""
import argparse
import ast
import operator
import hashlib
import json
import re
import struct
from pathlib import Path


def extract(rom_path, decomp):
    rom = rom_path.read_bytes()
    assert hashlib.sha1(rom).hexdigest() == '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc', 'requires BPRE rev0'
    def offset(pointer):
        assert 0x08000000 <= pointer < 0x08000000 + len(rom), hex(pointer)
        return pointer - 0x08000000
    def word(at):
        return struct.unpack_from('<I', rom, at)[0]
    groups = json.loads((decomp / 'data/maps/map_groups.json').read_text())
    identities = {name: (group, num) for group, key in enumerate(groups['group_order'])
                  for num, name in enumerate(groups[key])}
    maps = {name: json.loads((decomp / f'data/maps/{name}/map.json').read_text()) for name in identities}
    map_ids = {data['id']: identities[name] for name, data in maps.items()}
    definitions = {}
    for file in (decomp / 'include/constants').glob('*.h'):
        for name, expr in re.findall(r'^#define[ \t]+(\w+)[ \t]+([^\n]+)', file.read_text(), re.M):
            definitions[name] = expr.split('//')[0].split('/*')[0].strip()
    for data in maps.values():
        for i, obj in enumerate(data.get("object_events", [])):
            if obj.get("local_id"):
                definitions[obj["local_id"]] = str(i+1)
    operators = {ast.Add: operator.add, ast.Sub: operator.sub, ast.LShift: operator.lshift,
                 ast.BitOr: operator.or_, ast.BitAnd: operator.and_}
    def evaluate(node):
        if isinstance(node, ast.Constant) and isinstance(node.value, int):
            return node.value
        if isinstance(node, ast.Name):
            assert node.id in definitions, node.id
            return number(node.id)
        if isinstance(node, ast.BinOp) and type(node.op) in operators:
            return operators[type(node.op)](evaluate(node.left), evaluate(node.right))
        raise ValueError(ast.dump(node))
    def number(value):
        if isinstance(value, int):
            return value
        return evaluate(ast.parse(definitions.get(value, value), mode='eval').body)
    result = {}
    for name, (group, num) in sorted(identities.items()):
        header = offset(word(offset(word(0x3526a8 + 4 * group)) + 4 * num))
        events = offset(word(header + 4))
        source_objects = maps[name].get('object_events', [])
        assert rom[events] == len(source_objects) <= 64, name
        if not source_objects:
            # Empty headers can have a null source pointer. Continue still
            # dereferences it in C, but no template exists to restore there.
            result[name] = {'objects': [], 'scripts': None}
            continue
        objects = offset(word(events + 4))
        raw = []
        for i, obj in enumerate(source_objects):
            if obj['type'] == 'object':
                expected = struct.pack('<BBBBhhBBBBHHIH2x', i+1, number(obj['graphics_id']), 0, 0,
                    obj['x'], obj['y'], obj['elevation'], number(obj['movement_type']),
                    obj['movement_range_x'] | obj['movement_range_y'] << 4, 0,
                    number(obj['trainer_type']), number(obj['trainer_sight_or_berry_tree_id']), 0,
                    number(obj['flag']))
            else:
                assert obj['type'] == 'clone', (name, obj)
                target_group, target_num = map_ids[obj['target_map']]
                expected = struct.pack('<BBBBhhBBBBHHIH2x', i+1, number(obj['graphics_id']), 255, 0,
                    obj['x'], obj['y'], number(obj['target_local_id']), 0, 0, 0,
                    target_num, target_group, 0, 0)
            record = rom[objects + i*24: objects + (i+1)*24]
            assert record[:16] == expected[:16] and record[20:] == expected[20:], (name, i, record.hex(), expected.hex())
            script = word(objects + i*24 + 16)
            if obj['type'] == 'object' and obj['script'] != '0x0':
                offset(script)
            else:
                assert script == 0, (name, i, script)
            raw.append(list(record))
        result[name] = {'objects': raw, 'scripts': [word(objects + i*24 + 16) for i in range(64)]}
    movement_types = {name: number(name) for name in definitions
                      if name.startswith("MOVEMENT_TYPE_")}
    ranged_source = (decomp / "src/event_object_movement.c").read_text().split(
        "static const bool8 gRangedMovementTypes[MOVEMENT_TYPES_COUNT] = {", 1)[1].split("};", 1)[0]
    ranged = [False] * number("MOVEMENT_TYPES_COUNT")
    for token in re.findall(r"\[(MOVEMENT_TYPE_\w+)\] = TRUE", ranged_source):
        ranged[number(token)] = True
    return result, movement_types, ranged


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--rom', type=Path, required=True)
    p.add_argument('--decomp', type=Path, required=True)
    p.add_argument('--check', action='store_true')
    args = p.parse_args()
    result, movement_types, ranged = extract(args.rom, args.decomp)
    assets = Path(__file__).resolve().parent.parent / 'assets'
    for name, value in [('object_template_headers.json', result), ('object_movement_types.json', movement_types), ('object_ranged_movement.json', ranged)]:
        output = assets / name
        text = json.dumps(value, sort_keys=True, separators=(',', ':')) + '\n'
        if args.check:
            assert output.read_text() == text, f'{name} differs from native source'
        else:
            output.write_text(text)
    print(f'{len(result)} map headers, {sum(len(v["objects"]) for v in result.values())} native templates verified')



if __name__ == '__main__':
    main()
