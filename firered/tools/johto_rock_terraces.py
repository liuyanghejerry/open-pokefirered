"""Inset rock terraces built from the native cave's cap and cliff faces."""
from PIL import Image


def terrace_footprint(cells):
    """Raise thick rock masses while keeping the lower ledge and paths clear.

    Work on the hardware's 8px grid. The south-facing cliff needs a wider
    setback than the side faces: otherwise its foot touches the lower cliff
    directly and the intermediate platform disappears. Thin partitions never
    gain an upper tier. Boundary rock continues beyond the cropped map.
    """
    height, width = len(cells) * 2, len(cells[0]) * 2
    # Include surrounding rock before the inset/opening operations. Clamping
    # only their results would erase tiers whose centres lie just off-map.
    pad = 8
    base = {(x, y) for y in range(-pad, height + pad)
            for x in range(-pad, width + pad)
            if cells[max(0, min(height - 1, y)) // 2]
                    [max(0, min(width - 1, x)) // 2]
            not in ('VOID', 'FLOOR', 'LADDER', 'WATER')}

    def contains(mask, x, y):
        return (x, y) in mask

    upper = {(x, y) for x, y in base
             if all(contains(base, x + dx, y + dy)
                    for dx in (-1, 0, 1) for dy in (-1, 0, 1, 2))}

    # Open the footprint with a 5x4 component. Requiring complete patches,
    # rather than only wide rows/columns, removes unsupported corner spurs.
    # The 40x32px minimum leaves an 8px cap between the native 16px sides,
    # 8px back bevel and 16px front face. Outer rock continues off-map.
    offsets = [(dx, dy) for dx in (-2, -1, 0, 1, 2) for dy in (-1, 0, 1, 2)]
    cores = {(x, y) for x, y in upper
             if all(contains(upper, x + dx, y + dy) for dx, dy in offsets)}
    upper = {(x, y) for x, y in upper
             if any(contains(cores, x - dx, y - dy) for dx, dy in offsets)}

    return upper


def upper_rock_terrace(cells, rock, floor_inks, mask=None, corners=None):
    height, width = len(cells) * 2, len(cells[0]) * 2
    if mask is None:
        upper = terrace_footprint(cells)
    else:
        upper = {(x, y) for y in range(-8, height + 8) for x in range(-8, width + 8)
                 if mask[max(0, min(height - 1, y))][max(0, min(width - 1, x))] == '1'}

    def contains(mask, x, y):
        return (x, y) in mask

    result = Image.new('P', (width * 8, height * 8))
    for x, y in sorted((x, y) for x, y in upper
                       if 0 <= x < width and 0 <= y < height):
        def distance(dx, dy):
            count = 0
            while count < 2 and contains(upper, x + dx * (count + 1),
                                         y + dy * (count + 1)):
                count += 1
            return count * 8

        west, east = distance(-1, 0), distance(1, 0)
        north, south = distance(0, -1), distance(0, 1)
        for py in range(8):
            dn, ds = north + py, south + 7 - py
            sy = dn if dn < 8 else 47 - ds if ds < 16 else 16 + (y * 8 + py) % 16
            for px in range(8):
                dw, de = west + px, east + 7 - px
                sx = dw if dw < 16 else 47 - de if de < 16 else 16 + (x * 8 + px) % 16
                ink = rock.getpixel((sx, sy))
                # Native floor around the cliff becomes transparent, exposing
                # the lower rock platform instead of planting gravel on it.
                if ink not in floor_inks:
                    result.putpixel((x * 8 + px, y * 8 + py), ink)
    # Concave junctions are native components, not independent edge samples.
    # The missing quadrant determines which solid diagonal receives the tile.
    if corners:
        quadrants = [(-1, -1), (0, -1), (-1, 0), (0, 0)]
        placements = [(0, 0, 676), (-16, 0, 675), (0, -16, 668), (-16, -16, 667)]
        for vy in range(height + 1):
            for vx in range(width + 1):
                occupied = [(vx + dx, vy + dy) in upper for dx, dy in quadrants]
                if sum(occupied) != 3:
                    continue
                ox, oy, mt = placements[occupied.index(False)]
                tile = corners[mt]
                for py in range(16):
                    for px in range(16):
                        x, y = vx * 8 + ox + px, vy * 8 + oy + py
                        if 0 <= x < width * 8 and 0 <= y < height * 8 and (x // 8, y // 8) in upper:
                            ink = tile.getpixel((px, py))
                            result.putpixel((x, y), 0 if ink in floor_inks else ink)
    return result
