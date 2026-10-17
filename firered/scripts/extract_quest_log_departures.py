#!/usr/bin/env python3
"""Extract the original indexed indoor/outdoor Quest Log location pairs."""
import argparse
import json
import re
from pathlib import Path

def extract(reference):
    constants = (reference/'include/constants/quest_log.h').read_text()
    ids = {name: int(value) for name, value in re.findall(
        r'^#define\s+(QL_LOCATION_\w+)\s+(\d+)\s*$', constants, re.M)}
    maps = {}
    for path in sorted((reference/'data/maps').glob('*/map.json')):
        data = json.loads(path.read_text())
        maps[data['id']] = data['name']
    source = (reference/'src/field_specials.c').read_text()
    table = source.split('sInsideOutsidePairs[] = {', 1)[1].split('};', 1)[0]
    rows = []
    for name, inside, outside in re.findall(
        r'\[(QL_LOCATION_\w+)\]\s*=\s*\{MAP\((MAP_\w+)\),\s*MAP\((MAP_\w+)\)\}', table):
        rows.append({'id': ids[name], 'name': name,
                     'inside': maps[inside], 'outside': maps[outside]})
    rows.sort(key=lambda row: row['id'])
    assert [row['id'] for row in rows] == list(range(51))
    return rows

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('reference', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    args.output.write_text(json.dumps(extract(args.reference), indent=2)+'\n')
