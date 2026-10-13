"""Terrain-aware rocky water brush assembled from native General components.

The bank is authored pixel art, including the submerged shadow.  The shape
selector combines complete 8x8 component quadrants; it never fabricates a
shore by cutting a noisy strip out of the floor texture.  South-facing rock
caps are drawn by the neighbouring rock cell over the same animated water.
"""
import json
from pathlib import Path
import struct
from johto_cave_catalog import GROUND_NAMES


class CaveWaterBrush:
    # Native Gen3 rock bank: pool corners, front, sides, and protruding tips.
    COMPONENTS = dict(northwest=288, northeast=289, north=291,
                      east=296, west=298, water=299,
                      northeast_tip=304, northwest_tip=305)

    def __init__(self, ts):
        root = Path(__file__).resolve().parents[1]
        source = root / 'assets/maps/PalletTown'
        tiles = (source / 'tiles.bin').read_bytes()
        metas = (source / 'metatiles_primary.bin').read_bytes()
        palettes = (source / 'palettes.bin').read_bytes()
        animations = json.loads((root / 'assets/tileset_anims.json').read_text())
        animated = {i for a in animations['tilesets']['general']['anims']
                    for i in range(a['tile_offset'], a['tile_offset'] + a['tiles'])}
        # Private well tileset: bank 6 supplies the native submerged shadows.
        # The outdoor generator uses this bank for roofs, so restore it here.
        for i in range(16):
            off = (6 * 16 + i) * 4
            ts.color(6, i, tuple(palettes[off:off + 3]))
        self.ts = ts
        self.components = {}
        for name, mt in self.COMPONENTS.items():
            entries = []
            for entry in struct.unpack_from('<8H', metas, mt * 16):
                index = entry & 1023
                # Animation destinations stay at their native indices. Static
                # pieces are imported before reclaimed General slots are used.
                if index not in animated:
                    index = ts.tile(tiles[index * 64:(index + 1) * 64])
                entries.append(index | (entry & ~1023))
            self.components[name] = entries

    def water(self, x, y, cell):
        # This cave family closes the south edge with the neighbouring raised
        # rock cap. Reject flat southern banks until that family is supplied.
        assert cell(x, y + 1) not in GROUND_NAMES | {'VOID'}, \
            f'water at {x},{y} needs a southern rock cap or a flat-bank family'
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
        return self.ts.add_metatile(ground + bank, 1 << 29)
