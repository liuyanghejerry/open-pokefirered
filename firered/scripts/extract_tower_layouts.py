#!/usr/bin/env python3
"""Import the native Trainer Tower floor selector and complete layout grids."""
import argparse
import json
import re
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'assets/trainer_tower_layouts.json'


def extract(ref):
    source = (ref / 'src/trainer_tower.c').read_text()
    body = re.search(r'sFloorLayouts\[[^;]+?=\s*\{(.*?)\n\};', source, re.S)[1]
    floors = [re.findall(r'LAYOUT_\w+', row) for row in re.findall(r'\{([^{}]+)\}', body)]
    assert len(floors) == 8 and all(len(row) == 3 for row in floors)
    native = json.loads((ref / 'data/layouts/layouts.json').read_text())['layouts']
    by_id = {layout['id']: layout for layout in native if 'id' in layout}
    layouts = {}
    for floor, row in enumerate(floors, 1):
        for challenge, key in zip(['', '_DOUBLES', '_KNOCKOUT'], row):
            assert key == f'LAYOUT_TRAINER_TOWER_{floor}F{challenge}'
            layout = by_id[key]
            assert layout['primary_tileset'] == 'gTileset_Building'
            assert layout['secondary_tileset'] == 'gTileset_TrainerTower'
            fields = {field: layout[field] for field in ['width', 'height', 'border_width',
                      'border_height', 'primary_tileset', 'secondary_tileset']}
            for name, path, width, height in [
                ('blocks', 'blockdata_filepath', 'width', 'height'),
                ('border', 'border_filepath', 'border_width', 'border_height'),
            ]:
                raw = (ref / layout[path]).read_bytes()
                assert len(raw) == layout[width] * layout[height] * 2
                fields[name] = list(struct.unpack('<' + 'H' * (len(raw) // 2), raw))
                # Converted single layouts must already be the same raw grid.
                if not challenge:
                    filename = 'map.bin' if name == 'blocks' else 'border.bin'
                    assert (ROOT / f'assets/maps/TrainerTower_{floor}F' / filename).read_bytes() == raw
            layouts[key] = fields
    assert len(layouts) == 24
    return {'floors': floors, 'layouts': layouts}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('decomp', type=Path)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    result = extract(args.decomp)
    text = json.dumps(result, indent=2, sort_keys=True) + '\n'
    if args.check:
        assert OUT.read_text() == text, 'tower layouts are stale'
    else:
        OUT.write_text(text)
    print('Trainer Tower: verified 8 floor selectors / 24 complete native layouts')


if __name__ == '__main__':
    main()
