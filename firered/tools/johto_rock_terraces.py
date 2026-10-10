"""Inset rock terraces built from the native cave's cap and cliff faces."""
from PIL import Image
from johto_cave_catalog import GROUND_NAMES


def terrace_footprint(cells):
    """Generate whole native tiers directly from the supported rock area."""
    h,w=len(cells)*2,len(cells[0])*2
    candidate=[''.join('1' if cells[y//2][x//2] not in GROUND_NAMES|{'VOID','WATER'} else '0'
                       for x in range(w)) for y in range(h)]
    rows,_=resolve_upper(cells,candidate)
    return {(x,y) for y,row in enumerate(rows) for x,c in enumerate(row) if c=='1'}


def resolve_upper(cells, mask):
    """Fit native cliff widths and retain a supported lower terrace.

    Alignment and opening remove incomplete components without filling holes. The
    returned mask is shared by preview/export; the editor reports removed cells
    and provides an explicit action to accept this resolved outline.
    """
    h, w = len(mask), len(mask[0])
    def rock(x, y):
        return cells[max(0,min(h-1,y))//2][max(0,min(w-1,x))//2] not in GROUND_NAMES | {'VOID','WATER'}
    occupied = {(x,y) for y in range(-8,h+8) for x in range(-8,w+8)
                if mask[max(0,min(h-1,y))][max(0,min(w-1,x))]=='1'
                and all(rock(x+dx,y+dy) for dx in (-1,0,1) for dy in (-1,0,1,2))}
    # Complete native corners are 16px squares. Keep whole 2x2 microcells
    # instead of clipping a corner into independently sampled 8px strips.
    aligned=set()
    for y in range(-7,h+8,2):
        for x in range(-7,w+8,2):
            square={(x+dx,y+dy) for dy in (0,1) for dx in (0,1)}
            if square<=occupied:aligned.update(square)
    # A 48x32 footprint leaves a cap between two 16px side faces.
    offsets=[(dx,dy) for dx in range(6) for dy in range(4)]
    cores={(x,y) for x,y in aligned if x%2==1 and y%2==1
           and all((x+dx,y+dy) in aligned for dx,dy in offsets)}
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
        automatic=terrace_footprint(cells)
        mask=[''.join('1' if (x,y) in automatic else '0' for x in range(width)) for y in range(height)]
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
            sy = dn if dn < 8 else 47 - ds if ds < 16 else 16 + (y * 8 + py - 8) % 16
            for px in range(8):
                dw, de = west + px, east + 7 - px
                sx = dw if dw < 16 else 47 - de if de < 16 else 16 + (x * 8 + px - 8) % 16
                ink = rock.getpixel((sx, sy))
                # Native floor around the cliff becomes transparent, exposing
                # the lower rock platform instead of planting gravel on it.
                if ink not in floor_inks:
                    result.putpixel((x * 8 + px, y * 8 + py), ink)
    # Every accepted footprint vertex is aligned to a complete native tile.
    # Compose entire corners; pixel-wise ownership/clipping tears cliff faces.
    if corners:
        placements=[(0,0,676),(-16,0,675),(0,-16,668),(-16,-16,667)]
        for vx,vy,missing in concave_components(upper,width,height):
            ox,oy,mt=placements[missing]
            x,y=vx*8+ox,vy*8+oy
            if not all((xx,yy) in upper for yy in range(y//8,y//8+2) for xx in range(x//8,x//8+2)):
                continue
            tile=corners[mt].copy()
            tile.putdata([0 if v in floor_inks else v for v in tile.tobytes()])
            result.paste(tile,(x,y))
    return result
