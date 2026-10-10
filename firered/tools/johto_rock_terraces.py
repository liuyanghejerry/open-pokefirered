"""Inset rock terraces built from the native cave's cap and cliff faces."""
from PIL import Image
from johto_cave_catalog import GROUND_NAMES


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
            not in GROUND_NAMES | {'VOID', 'WATER'}}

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


def resolve_upper(cells, mask):
    """Fit native cliff widths and retain a supported lower terrace.

    Opening removes narrow spurs without filling user-painted holes. The
    returned mask is shared by preview/export; the editor reports removed cells
    and provides an explicit action to accept this resolved outline.
    """
    h, w = len(mask), len(mask[0])
    def rock(x, y):
        return cells[max(0,min(h-1,y))//2][max(0,min(w-1,x))//2] not in GROUND_NAMES | {'VOID','WATER'}
    occupied = {(x,y) for y in range(-8,h+8) for x in range(-8,w+8)
                if mask[max(0,min(h-1,y))][max(0,min(w-1,x))]=='1'
                and all(rock(x+dx,y+dy) for dx in (-1,0,1) for dy in (-1,0,1,2))}
    offsets=[(dx,dy) for dx in range(-2,3) for dy in range(-1,3)]
    cores={(x,y) for x,y in occupied if all((x+dx,y+dy) in occupied for dx,dy in offsets)}
    resolved={(x+dx,y+dy) for x,y in cores for dx,dy in offsets}
    rows=[''.join('1' if (x,y) in resolved else '0' for x in range(w)) for y in range(h)]
    removed=[(x,y) for y in range(h) for x in range(w) if mask[y][x]=='1' and rows[y][x]=='0']
    return rows, removed


def concave_components(mask, width, height):
    """Yield each inward vertex once, including map-edge vertices."""
    quadrants=[(-1,-1),(0,-1),(-1,0),(0,0)]
    for y in range(height+1):
        for x in range(width+1):
            occupied=[(x+dx,y+dy) in mask for dx,dy in quadrants]
            if sum(occupied)==3:
                yield x,y,occupied.index(False)


def upper_rock_terrace(cells, rock, floor_inks, mask=None, corners=None):
    height, width = len(cells) * 2, len(cells[0]) * 2
    if mask is None:
        upper = terrace_footprint(cells)
    else:
        if corners: mask,_=resolve_upper(cells,mask)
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
    # Resolve overlapping inward pieces by distance to their vertex, rather
    # than traversal order. Outer silhouette pixels remain owned by the outer
    # wall: an inner corner may not overwrite a nearby convex edge.
    if corners:
        placements=[(0,0,676),(-16,0,675),(0,-16,668),(-16,-16,667)]
        owners={}
        for vx,vy,missing in concave_components(upper,width,height):
            ox,oy,mt=placements[missing]
            tile=corners[mt]
            for py in range(16):
                for px in range(16):
                    x,y=vx*8+ox+px,vy*8+oy+py
                    if not (0<=x<width*8 and 0<=y<height*8):continue
                    if (x//8,y//8) not in upper:continue
                    # A patch is only valid inside its solid diagonal.
                    # Do not flatten an exposed outer edge at a thin neck.
                    if any((nx//8,ny//8) not in upper for nx,ny in
                           ((x-8,y),(x+8,y),(x,y-4),(x,y+8))):continue
                    priority=((x-vx*8)**2+(y-vy*8)**2,vy,vx)
                    if (x,y) in owners and owners[x,y]<=priority:continue
                    owners[x,y]=priority
                    ink=tile.getpixel((px,py))
                    result.putpixel((x,y),0 if ink in floor_inks else ink)
    return result
