"""Terrain-aware rocky water brush assembled from native General components."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
from pathlib import Path
import struct
from studio_cave_catalog import GROUND_NAMES


class CaveWaterBrush:
    COMPONENTS = dict(northwest=288, northeast=289, north=291,
                      east=296, west=298, water=299,
                      northeast_tip=304, northwest_tip=305)

    def __init__(self, ts):
        root = Path(__file__).resolve().parents[2]
        source = root / 'assets/maps/PalletTown'
        tiles = (source / 'tiles.bin').read_bytes()
        metas = (source / 'metatiles_primary.bin').read_bytes()
        palettes = (source / 'palettes.bin').read_bytes()
        animations = json.loads((root / 'assets/tileset_anims.json').read_text())
        animated = {i for a in animations['tilesets']['general']['anims']
                    for i in range(a['tile_offset'], a['tile_offset'] + a['tiles'])}
        for i in range(16):
            off = (6 * 16 + i) * 4
            ts.color(6, i, tuple(palettes[off:off + 3]))
        self.ts = ts
        self.components = {}
        for name, mt in self.COMPONENTS.items():
            entries = []
            for entry in struct.unpack_from('<8H', metas, mt * 16):
                index = entry & 1023
                if index not in animated:
                    index = ts.tile(tiles[index * 64:(index + 1) * 64])
                entries.append(index | (entry & ~1023))
            self.components[name] = entries

    def water(self, x, y, cell):
        north = cell(x, y - 1) != 'WATER'
        west = cell(x - 1, y) != 'WATER'
        east = cell(x + 1, y) != 'WATER'
        nw_tip = cell(x - 1, y - 1) != 'WATER'
        ne_tip = cell(x + 1, y - 1) != 'WATER'
        names = [
            'northwest' if north and west else 'north' if north else
            'west' if west else 'northwest_tip' if nw_tip else 'water',
            'northeast' if north and east else 'north' if north else
            'east' if east else 'northeast_tip' if ne_tip else 'water',
            'west' if west else 'water',
            'east' if east else 'water',
        ]
        ground = [self.components[name][q] for q, name in enumerate(names)]
        bank = [self.components[name][q + 4] for q, name in enumerate(names)]
        south = cell(x, y + 1) in GROUND_NAMES | {'VOID'}
        for q, side, corner, tip, dx in ((2, west, 'northwest', 'northwest_tip', -1),
                                         (3, east, 'northeast', 'northeast_tip', 1)):
            diagonal = cell(x + dx, y + 1) in GROUND_NAMES | {'VOID'}
            name = (corner if side else 'north') if south else tip if not side and diagonal else None
            if name:
                ground[q] = self.components['water'][q]
                bank[q] = self.components[name][q - 2 + 4] ^ 2048
        return self.ts.add_metatile(ground + bank, 1 << 29)
