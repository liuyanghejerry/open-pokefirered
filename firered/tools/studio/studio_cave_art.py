"""Joined cave rock silhouettes sampled from FireRed's native Mt. Moon cave tiles."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from pathlib import Path
import struct
from PIL import Image
from studio_water_brush import CaveWaterBrush
from studio_rock_terraces import upper_rock_terrace, concave_components
from studio_cave_catalog import GROUND_NAMES, PROPS, floor_tile


def cave_materials(ts, cells, upper_mask=None, corner_mode='native', props=None):
    source = Path(__file__).resolve().parents[2] / 'assets/maps/MtMoon_1F'
    tiles = (source / 'tiles.bin').read_bytes()
    metas = (source / 'metatiles_secondary.bin').read_bytes()
    pal = (source / 'palettes.bin').read_bytes()
    for bank in (8, 9):
        for i in range(16):
            ts.color(bank, i, tuple(pal[(bank * 16 + i) * 4:(bank * 16 + i) * 4 + 3]))
    ts.color(7, 1, (20, 27, 31))

    native_cache = {}

    def native(mt):
        cached = native_cache.get(mt)
        if cached is not None:
            return cached
        if isinstance(mt, tuple):
            im = native(mt[0])
            if 'x' in mt[1]:
                im = im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            if 'y' in mt[1]:
                im = im.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
            native_cache[mt] = im
            return im
        buf = bytearray(256)
        for q, e in enumerate(struct.unpack_from('<8H', metas, (mt - 640) * 16)):
            pixels = tiles[(e & 1023) * 64:((e & 1023) + 1) * 64]
            qx, qy = q % 2 * 8, (q % 4) // 2 * 8
            flip_x, flip_y = bool(e & 1024), bool(e & 2048)
            for y in range(8):
                sy = 7 - y if flip_y else y
                row_off = (qy + y) * 16 + qx
                src_off = sy * 8
                for x in range(8):
                    v = pixels[src_off + (7 - x if flip_x else x)]
                    if v:
                        buf[row_off + x] = v
        im = Image.frombytes('P', (16, 16), bytes(buf))
        native_cache[mt] = im
        return im

    floor = native(641)
    floor_inks = set(floor.tobytes())
    water_brush = CaveWaterBrush(ts)
    rock = Image.new('P', (48, 48))
    for y, row in enumerate(((648, 649, 650), (656, 657, 658), (664, 665, 666))):
        for x, mt in enumerate(row):
            rock.paste(native(mt), (x * 16, y * 16))
    upper = upper_rock_terrace(
        cells, rock, floor_inks, upper_mask,
        {mt: native(mt) for mt in (667, 668, 675, 676)} if corner_mode == 'native' else None,
    )
    height, width = len(cells), len(cells[0])

    def cell(x, y):
        return cells[y][x] if 0 <= x < width and 0 <= y < height else 'VOID'

    def solid(x, y):
        c = cells[max(0, min(height - 1, y))][max(0, min(width - 1, x))]
        return c not in GROUND_NAMES | {'VOID', 'WATER'}

    base_joints = Image.new('P', (width * 16, height * 16))
    joint_mask = Image.new('L', base_joints.size)
    if corner_mode == 'native':
        occupied = {(x, y) for y in range(-1, height + 1) for x in range(-1, width + 1) if solid(x, y)}
        pieces = [(0, 0, 676, 8), (-8, 0, 675, 8), (0, -8, 668, 8), (-8, -8, 667, 8)]
        for vx, vy, missing in concave_components(occupied, width, height):
            ox, oy, mt, h = pieces[missing]
            patch = native(mt).resize((8, h), Image.Resampling.NEAREST)
            base_joints.paste(patch, (vx * 16 + ox, vy * 16 + oy))
            joint_mask.paste(255, (vx * 16 + ox, vy * 16 + oy, vx * 16 + ox + 8, vy * 16 + oy + h))

    rock_bytes = rock.tobytes()
    joint_mask_bytes = joint_mask.tobytes()
    base_joints_bytes = base_joints.tobytes()
    upper_bytes = upper.tobytes()
    stride = width * 16
    void_tile = Image.new('P', (16, 16), 1)
    blocks = []
    for y, row in enumerate(cells):
        result = []
        y16 = y * 16
        for x, c in enumerate(row):
            if c == 'VOID':
                result.append(ts.metatile(void_tile, 0, 0, 7, covered=True))
                continue
            if c not in GROUND_NAMES | {'WATER'}:
                left, right = not solid(x - 1, y), not solid(x + 1, y)
                back, front = not solid(x, y - 1), not solid(x, y + 1)
                sx_lut = [px * 2 if left and px < 8 else 32 + (px - 8) * 2 if right and px >= 8 else 16 + px for px in range(16)]
                buf = bytearray(256)
                x16 = x * 16
                for py in range(16):
                    sy48 = (py * 2 if back and py < 8 else 32 + (py - 8) * 2 if front and py >= 8 else 16 + py) * 48
                    map_row = (y16 + py) * stride + x16
                    dst_row = py * 16
                    for px in range(16):
                        idx = map_row + px
                        raised = upper_bytes[idx]
                        if raised:
                            buf[dst_row + px] = raised
                        elif joint_mask_bytes[idx]:
                            buf[dst_row + px] = base_joints_bytes[idx]
                        else:
                            buf[dst_row + px] = rock_bytes[sy48 + sx_lut[px]]
                result.append(ts.metatile(Image.frombytes('P', (16, 16), bytes(buf)), 0, 0, 8, covered=True, base=1))
                continue
            if c == 'WATER':
                result.append(water_brush.water(x, y, cell))
                continue
            prop = props[y][x] if props else '-'
            im = native(floor_tile(c))
            if prop in PROPS:
                im = im.copy()
                stone = native(PROPS[prop][1])
                mask = Image.frombytes('L', (16, 16), bytes(0 if v in floor_inks or v == 0 else 255 for v in stone.tobytes()))
                im.paste(stone, (0, 0), mask)
            result.append(ts.metatile(im, 0, 0, 8, covered=True))
        blocks.append(result)
    ladder = []
    for e in struct.unpack_from('<8H', metas, (645 - 640) * 16):
        ladder.append(ts.tile(tiles[(e & 1023) * 64:((e & 1023) + 1) * 64]) | (e & ~1023))
    return dict(
        blocks=blocks,
        ladder=ts.add_metatile(ladder, (1 << 29) | 0x61),
        boulder=ts.metatile(native(642), 0, 0, 8, covered=True),
        void=ts.metatile(Image.new('P', (16, 16), 1), 0, 0, 7, covered=True),
    )
