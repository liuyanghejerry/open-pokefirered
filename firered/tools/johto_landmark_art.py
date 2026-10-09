"""Editable, tile-sized pixel art based on the approved Johto landmark board.

No runtime overlay images: every surface is exported through the native
8px indexed tiles / 16px metatiles, including the foreground column caps.
"""
from PIL import Image, ImageDraw
from pathlib import Path
import struct
import json
from functools import lru_cache

ART = Path(__file__).resolve().parents[1] / 'assets/johto/source_art'


@lru_cache(maxsize=None)
def source_sprite(name, box, size):
    """Sample approved raster art onto its native game grid, preserving alpha.

    A 3x3 center sample stabilizes the pseudo-pixels in generated source art;
    no interpolated colors or dither are added to the final hardware pixels.
    """
    source = Image.open(ART/name).convert('RGBA').crop(box)
    image = Image.new('RGBA', size)
    for y in range(size[1]):
        for x in range(size[0]):
            sx = min(source.width-2, max(1, int((x+.5)*source.width/size[0])))
            sy = min(source.height-2, max(1, int((y+.5)*source.height/size[1])))
            values = [source.getpixel((sx+dx,sy+dy)) for dy in [-1,0,1] for dx in [-1,0,1]]
            image.putpixel((x,y), tuple(sorted(v[c] for v in values)[4] for c in range(4)))
    return image


def indexed_sprite(ts, name, box, size, bank, allowed=tuple(range(1,16))):
    source = source_sprite(name, box, size)
    colors = [tuple(ts.pal[(bank*16+i)*4:(bank*16+i)*4+3]) for i in range(16)]
    result = Image.new('P',size)
    cache = {}
    for y in range(size[1]):
        for x in range(size[0]):
            rgba=source.getpixel((x,y))
            if rgba[3]<160:continue
            if rgba not in cache:
                cache[rgba]=min(allowed,key=lambda i:sum(w*(a-b)**2 for w,a,b in zip((2,3,2),rgba,colors[i])))
            result.putpixel((x,y),cache[rgba])
    return result


ATLAS_BOXES = {
    'column': (124,50,335,417), 'wall': (506,121,753,375),
    'lamp': (899,121,1144,375), 'floor': (74,456,399,778),
    'bookshelf': (517,506,742,754), 'stairs': (885,477,1167,776),
    'scroll': (85,881,385,1167), 'deck': (485,880,774,1161),
    'stone': (878,880,1167,1171),
}


def atlas(ts, name, size, bank, allowed=tuple(range(1,16))):
    return indexed_sprite(ts,'timber-atlas-v2.png',ATLAS_BOXES[name],size,bank,allowed)


def opaque_panel(im, background=7):
    result=Image.new('P',im.size,background)
    mask=Image.frombytes('L',im.size,bytes(255 if v else 0 for v in im.tobytes()))
    result.paste(im,(0,0),mask)
    return result


def palette(ts, bank, colors):
    for i, rgb in enumerate(colors):
        ts.color(bank, i, rgb)


def tower_exterior(ts):
    # The source is the approved design extracted as a transparent sprite.
    # Keep the bank's semantic slots shared with Violet's ordinary houses.
    colors=[(0,0,0),(186,196,228),(130,148,192),(85,105,153),
            (51,69,114),(29,42,75),(246,224,166),(211,183,123),
            (166,148,114),(167,119,62),(111,76,40),(63,43,30),
            (169,224,244),(82,167,228),(38,91,145),(22,30,45)]
    palette(ts,6,colors)
    im=indexed_sprite(ts,'tower-v2.png',(76,97,1147,1132),(112,128),6)
    # A solid timber leaf suits the tower's framing and lattice windows.
    # Keep the single-tile aperture aligned with the existing hinged animation.
    d=ImageDraw.Draw(im)
    d.rectangle((50,97,63,126),fill=11)
    d.rectangle((51,98,62,104),fill=9);d.line((51,98,62,98),fill=8)
    d.rectangle((51,106,62,125),fill=9)
    for x in (54,58):
        d.line((x,106,x,125),fill=10)
        d.line((x+1,107,x+1,124),fill=8)
    d.line((51,106,51,125),fill=7)
    d.line((62,106,62,125),fill=10)
    for y in (110,121):
        d.rectangle((51,y,61,y+1),fill=10)
        d.line((51,y,61,y),fill=8)
        d.point((60,y+1),fill=11)
    # A small ring pull is on the free edge; the right jamb remains the hinge.
    d.rectangle((52,115,54,117),fill=11)
    d.point((53,115),fill=7);d.point((52,116),fill=8)
    d.point((53,117),fill=10)
    d.line((59,114,59,117),fill=10)
    # Keep the approved eaves at native resolution, giving both upper storeys
    # their own wall height. Stretching the complete sprite would also enlarge
    # the doorway and roof tiles relative to an OW actor.
    tall=Image.new('P',(112,176))
    tall.paste(im.crop((0,0,112,32)),(0,0))
    tall.paste(im.crop((0,32,112,64)),(0,56))
    tall.paste(im.crop((0,64,112,128)),(0,112))
    for start,source_y in ((32,34),(88,59)):
        for dy in range(24):tall.paste(im.crop((0,source_y,112,source_y+1)),(0,start+dy))
        d=ImageDraw.Draw(tall)
        # Recessed timber windows give the upper floors readable human scale.
        for x in ((37,66) if start==32 else (24,50,77)):
            d.rectangle((x,start+4,x+10,start+18),fill=11)
            d.rectangle((x+1,start+5,x+9,start+17),fill=15)
            for dx in (3,6,9):d.line((x+dx,start+5,x+dx,start+17),fill=8)
            d.line((x,start+19,x+10,start+19),fill=9)
    pic=ts.picture(tall,6,covered_from=144)
    pic[-1][3]=ts.door(tall.crop((48,144,64,176)),6,pic[-1][3])
    return pic


def cave_entrance(ts):
    """A native Gen3 cliff with a one-tile opening, at overworld actor scale."""
    source=Path(__file__).resolve().parents[1]/'assets/maps/Route4'
    tiles=(source/'tiles.bin').read_bytes()
    metas=(source/'metatiles_primary.bin').read_bytes()
    native_pal=(source/'palettes.bin').read_bytes()
    colors=[tuple(native_pal[(16+i)*4:(16+i)*4+3]) for i in range(16)]
    colors[7]=(79,174,147); colors[15]=(110,199,164)
    palette(ts,3,colors)
    layout=[[104,105,105,105,105,105,106],
            [112,113,113,113,113,113,114],
            [120,121,121,169,121,121,122]]
    im=Image.new('P',(112,48))
    for my,row in enumerate(layout):
        for mx,mt in enumerate(row):
            entries=struct.unpack_from('<8H',metas,mt*16)
            for layer in range(2):
                for y in range(16):
                    for x in range(16):
                        e=entries[layer*4+(y//8)*2+x//8]
                        # Native grass is supplied by the map beneath the cliff.
                        if e>>12!=1:continue
                        xx=7-x%8 if e&1024 else x%8
                        yy=7-y%8 if e&2048 else y%8
                        ink=tiles[(e&1023)*64+yy*8+xx]
                        if ink:im.putpixel((mx*16+x,my*16+y),ink)
    return ts.picture(im,3,covered_from=0)


def bridge_materials(ts):
    # The first eight colors exactly match soft shore foregrounds. This lets
    # rails and shore share a foreground above animated water at both ends.
    colors=[(0,0,0),(74,123,205),(106,164,230),(213,235,222),(231,219,174),
            (199,184,139),(110,199,164),(79,174,147),(241,215,155),
            (200,166,105),(162,123,69),(118,84,45),(71,53,35),
            (194,204,212),(128,146,164),(66,80,101)]
    palette(ts,2,colors)
    # Twelve full-width planks span this bridge without a short tile repeat.
    # Keep the board joints regular, but give the wood grain breathing room.
    deck=Image.new('P',(32,96),12);d=ImageDraw.Draw(deck)
    grain=[
        [(8,3,17),(20,5,25)], [], [(5,4,11),(13,3,22)],
        [(18,5,26)], [(7,3,20)], [(5,5,12),(20,3,26)],
        [(11,4,23)], [], [(5,3,15),(18,5,24)],
        [(7,5,17)], [(5,4,9),(13,3,25)], [(9,3,20)],
    ]
    for plank,marks in enumerate(grain):
        y=plank*8
        d.rectangle((0,y,31,y+6),fill=10)
        d.line((0,y,31,y),fill=9)
        d.line((0,y+6,31,y+6),fill=11)
        # Small recessed fasteners stay quiet beside the larger grain shapes.
        for x,dy in ((2,3),(29,4 if plank%3==0 else 3)):
            d.point((x,y+dy),fill=12)
            d.point((x+1,y+dy-1),fill=9)
        for x,dy,end in marks:
            d.line((x,y+dy,end,y+dy),fill=11)
        if plank in (2,6,10):
            x=8 if plank==2 else 18
            d.line((x,y+2,x+5,y+2),fill=9)
        if plank==3:
            d.line((9,y+2,11,y+2),fill=11)
            d.point((8,y+3),fill=11);d.point((12,y+3),fill=11)
            d.line((9,y+4,11,y+4),fill=11)
            d.point((10,y+3),fill=12)
        elif plank==9:
            d.line((22,y+2,24,y+2),fill=11)
            d.point((25,y+3),fill=11);d.line((21,y+3,22,y+3),fill=9)
    rails={}
    for side in ['left','right']:
        for post in [False,True]:
            im=Image.new('P',(16,16));d=ImageDraw.Draw(im)
            d.rectangle((10,0,15,15),fill=12)
            d.rectangle((10,0,13,15),fill=10)
            d.line((10,0,10,15),fill=8);d.line((11,0,11,15),fill=9)
            d.line((13,1,13,5),fill=11);d.line((12,9,12,14),fill=11)
            if post:
                d.rectangle((8,3,15,12),fill=12);d.rectangle((9,4,14,10),fill=10)
                d.rectangle((9,3,14,6),fill=9);d.line((10,3,13,3),fill=8)
                d.point((9,4),fill=8);d.line((10,5,12,5),fill=10)
                d.line((9,7,9,10),fill=9);d.line((14,6,14,11),fill=11)
                d.line((9,10,14,10),fill=12);d.point((10,9),fill=13)
            if side=='right':im=im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            rails[side,post]=ts.metatile(im,0,0,2,covered=True)
    # Four complete stone treads. Draw at game resolution so the nosings
    # remain straight across the two metatiles, without sampled stone noise.
    stairs=Image.new('P',(32,32),15);d=ImageDraw.Draw(stairs)
    for y in range(0,32,8):
        d.rectangle((0,y,31,y+3),fill=14)
        d.line((0,y+3,31,y+3),fill=13)
        d.line((0,y+4,31,y+4),fill=13)
        # The riser catches a little reflected light below its cast shadow.
        d.line((0,y+7,31,y+7),fill=14)
    # Small wear marks stay inside the top planes, away from the tread lips.
    for x,y,length in [(4,1,3),(24,9,2),(8,17,2),(25,25,3)]:
        d.line((x,y,x+length,y),fill=13)
    cheeks={}
    for side in ['left','right']:
        im=Image.new('P',(16,32));d=ImageDraw.Draw(im)
        # A coping stone, lit outer bevel and shaded inner face give the
        # cheek walls thickness. Course joints stop short of the lit edge.
        d.rectangle((8,0,15,30),fill=15)
        d.rectangle((9,1,13,28),fill=14)
        d.line((9,2,9,27),fill=13)
        d.rectangle((9,0,14,2),fill=13)
        d.line((10,3,14,3),fill=15)
        for y in (11,21):
            d.line((10,y,13,y),fill=15)
            d.line((10,y+1,12,y+1),fill=13)
        d.rectangle((8,27,14,28),fill=13)
        d.rectangle((9,29,14,30),fill=14)
        d.line((9,31,15,31),fill=15)
        if side=='right':im=im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
        cheeks[side]=ts.picture(im,2,covered_from=0)
    barrier=Image.new('P',(48,16));d=ImageDraw.Draw(barrier)
    # One complete fence, with finished ends and three individually grained
    # posts. Keep bright endgrain on the caps, rather than striping every face.
    for x in (3,22,41):
        d.polygon([(x,14),(x+5,14),(x+7,15),(x+1,15)],fill=7)
    for y in (6,11):
        d.rectangle((2,y,45,y+2),fill=10)
        d.line((2,y,45,y),fill=9);d.line((2,y+2,45,y+2),fill=11)
        # Sawn rail ends and the shadow just beyond each post's right face.
        d.line((1,y+1,1,y+2),fill=11);d.line((46,y+1,46,y+2),fill=12)
        for x in (8,27):d.line((x,y+1,x+1,y+2),fill=11)
    for x0,x1,y in [(12,17,7),(33,36,7),(9,13,12),(29,34,12)]:
        d.line((x0,y,x1,y),fill=11)
    for i,x in enumerate((3,22,41)):
        d.rectangle((x,3,x+4,14),fill=12)
        d.rectangle((x,4,x+2,13),fill=10)
        d.line((x,4,x,12),fill=9);d.line((x+3,4,x+3,13),fill=11)
        # A bevelled cap exposes a small top plane; light comes from upper left.
        d.polygon([(x,2),(x+1,1),(x+3,1),(x+4,2),(x+4,3),(x,3)],fill=9)
        d.line((x+1,1,x+3,1),fill=8);d.point((x+3,2),fill=10)
        d.line((x,3,x+3,3),fill=11)
        # Wooden pegs sit in the joints, with restrained grain between them.
        d.point((x+1,7),fill=11);d.point((x+1,12),fill=11)
        if i==0:
            d.line((x+2,9,x+2,11),fill=11)
        elif i==1:
            d.line((x+2,5,x+2,6),fill=11);d.point((x+1,10),fill=9)
        else:
            d.line((x+1,8,x+1,9),fill=11);d.point((x+2,10),fill=9)
    return dict(deck=ts.picture(deck,2,covered_from=0),rails=rails,
                barrier=ts.picture(barrier,2,covered_from=0),
                stairs=ts.picture(stairs,2,covered_from=0),cheeks=cheeks)


def bellsprout_statue(ts):
    """Crystal's 16x32 Bellsprout silhouette, shaded in bronze over a stone base.

    Shape reference: pret/pokecrystal gfx/tilesets/tower.png, as assembled in
    SproutTower1F.blk. Keep the bell mouth, paired leaves and separate pedestal;
    this is a native pixel grid, not a scaled generic temple ornament.
    """
    palette(ts,8,[(0,0,0),(65,70,43),(131,107,51),(188,161,85),
                  (232,215,141),(208,183,106),(165,137,66),
                  (57,68,69),(94,111,112),(151,165,158),(213,223,207),
                  (0,0,0),(0,0,0),(0,0,0),(0,0,0),(0,0,0)])
    rows=[
        '      ####      ', '    ##....##    ', '   #........#   ',
        '  #.o.o.o.oo.#  ', ' #oo.o.o.oooox# ', ' #oooooooooooo# ',
        '#xoooooooooooox#', '#xoo#oooooo#oox#', '#xxooooooooooxx#',
        '#xxooooooooooxx#', ' #xoooooooooox# ', ' #xxooooooooxx# ',
        '  #xxo####oxx#  ', '   #x#.oox#x#   ', '#####ox##xx#####',
        '#..o#xx##xx#xxx#', ' #oox#xxxx#xxx# ', '  ##xx#####x##  ',
        '    ###xxx##    ', '  ###xx#o.x###  ', ' #oo#o.x#xx#oo# ',
        '#o.oo#oox##ooxo#', '#o.ooo#xxx#ooxo#', '##o.ooo###ooxo##',
        '#.#oooooooooo#x#', '#..##########xx#', '#..ooooooooooxx#',
        '#..ooooooooooxx#', '#..ooooooooooxx#', ' #.oooooooooox# ',
        '  #oooooooooo#  ', '   ##########   ',
    ]
    im=Image.new('P',(16,32))
    for y,row in enumerate(rows):
        assert len(row)==16
        inks={'#':1,'x':2,'o':3,'.':4} if y<24 else {'#':7,'x':8,'o':9,'.':10}
        for x,c in enumerate(row):
            if c==' ':continue
            ink=inks[c]
            if ink==3 and x<5:ink=5
            elif ink==3 and x>10:ink=6
            im.putpixel((x,y),ink)
    return ts.picture(im,8,covered_from=16)


def timber_floor():
    """A periodic 128px floor with intact joints and varied, quiet board grain.

    Draw whole boards beyond both horizontal edges. Cropping a sampled atlas,
    or copying its outer pixels, cannot align the joints inside a repeat.
    """
    # Hand-authored clusters, including nearly bare boards. A motif is a set
    # of (ink, connected points); only two of the 64 boards carry small knots.
    grains=[
        [],
        [(5,[(12,4),(19,4)])],
        [(5,[(4,3),(8,3),(10,2),(14,2)]),(5,[(23,5),(27,5)])],
        [(5,[(5,5),(11,5),(14,4),(24,4)])],
        [(5,[(8,2),(13,2)]),(4,[(19,5),(24,5)])],
        [(5,[(3,4),(7,4)]),(5,[(17,3),(21,3),(23,4),(28,4)])],
        [(4,[(9,3),(15,3),(17,2),(22,2)])],
        [(5,[(6,2),(11,2),(14,3),(21,3)]),(5,[(12,5),(18,5)])],
        [(5,[(17,4),(25,4)])],
        [(5,[(5,5),(9,5),(11,4),(15,4)]),(4,[(21,2),(25,2)])],
        [(5,[(7,3),(13,3),(16,4),(23,4)]),(5,[(13,3),(17,2)])],
        [],
    ]
    im=Image.new('P',(128,128),3);d=ImageDraw.Draw(im)
    for row,offset in enumerate((0,20,8,28,16,4,24,12,4,24,12,0,20,8,28,16)):
        y=row*8
        for board in range(-1,4):
            x=offset+board*32
            d.rectangle((x,y,x+31,y+7),fill=3)
            d.line((x+1,y,x+31,y),fill=4)
            d.line((x,y+7,x+31,y+7),fill=2)
            d.line((x,y,x,y+6),fill=2)
            d.line((x+1,y+1,x+1,y+5),fill=4)
            # The board index wraps with the texture, including cropped boards.
            # Mirror / shift grain inside planks, never their structural joints.
            index=board%4
            motif=grains[(row*7+index*5+row//3)%len(grains)]
            mirror=(row+index)%2
            shift=(row*3+index)%3-1
            for ink,points in motif:
                points=[(x+(31-px if mirror else px)+shift,y+py) for px,py in points]
                d.line(points,fill=ink)
            if (row,index) in ((3,1),(12,3)):
                d.line([(x+9,y+4),(x+12,y+4),(x+14,y+2),(x+18,y+2),
                        (x+20,y+4),(x+24,y+4)],fill=5)
                d.line([(x+12,y+4),(x+14,y+5),(x+18,y+5),(x+20,y+4)],fill=5)
                d.line((x+15,y+3,x+17,y+3),fill=2)
    return im


def room_floor(art,x,y):
    pattern=art['floors']
    return pattern[y%len(pattern)][x%len(pattern[0])]


def timber_stairs(ts,down=False):
    """One actor-wide stairwell with unbroken stringers and complete treads."""
    im=Image.new('P',(16,16));d=ImageDraw.Draw(im)
    d.rectangle((2,0,13,14),fill=15)
    for y in (4,8,12):
        inset=(12-y)//4 if down else 0
        d.line((3+inset,y,12-inset,y),fill=6)
        d.line((3+inset,y+1,12-inset,y+1),fill=4)
        d.line((3+inset,y+2,12-inset,y+2),fill=2)
    for x in (0,13):
        d.rectangle((x,2,x+2,15),fill=1)
        d.line((x,3,x,14),fill=6)
        d.line((x+1,3,x+1,14),fill=3)
        d.line((x,2,x+2,2),fill=4)
        d.point((x+1,12),fill=2)
    if down:
        d.line((1,0,14,0),fill=6);d.line((2,1,13,1),fill=1)
    else:
        d.line((13,0,15,0),fill=6);d.line((14,1,14,2),fill=3)
    d.line((3,15,12,15),fill=1)
    return ts.metatile(im,0,0,5,covered=True,behavior=0x61)


def room_materials(ts):
    palette(ts,5,[(0,0,0),(91,61,38),(133,86,47),(162,115,63),(180,138,82),
                  (148,107,58),(206,163,96),(51,40,33),(213,191,145),
                  (239,221,178),(92,108,130),(160,175,198),(48,62,86),
                  (219,163,69),(255,233,162),(21,30,43)])
    # Furniture accents retain the same wood ramp as the room.
    palette(ts,4,[(0,0,0),(91,61,38),(133,86,47),(162,115,63),(180,138,82),
                  (43,86,78),(206,163,96),(51,40,33),(213,191,145),
                  (239,221,178),(51,92,142),(85,147,199),(32,55,87),
                  (84,126,80),(165,176,103),(21,30,43)])
    floor=timber_floor()
    pattern=ts.picture(floor,5,covered_from=0)
    wall=atlas(ts,'wall',(32,32),5)
    # Opaque frame cells avoid translucent light fringes around wall joins.
    wall=opaque_panel(wall)
    walls=ts.picture(wall,5,covered_from=0)
    side=Image.new('P',(16,16),15)
    side.paste(wall.crop((0,8,8,24)),(8,0))
    front=Image.new('P',(16,16),15)
    front.paste(wall.crop((8,24,24,32)),(0,0))
    column=atlas(ts,'column',(28,48),5)
    big=Image.new('P',(32,48));big.paste(column,(2,0))
    small=Image.new('P',(32,48));small.paste(column.resize((20,48),Image.Resampling.NEAREST),(6,0))
    lamp=opaque_panel(atlas(ts,'lamp',(32,32),5))
    scroll=opaque_panel(atlas(ts,'scroll',(32,32),4))
    # One 16px-wide stair opening, scaled against an OW actor. The previous
    # 2x2 stamp made both the stairwell and its collision twice as wide.
    stair_warp=timber_stairs(ts)
    rug=Image.new('P',(32,16),1);d=ImageDraw.Draw(rug)
    d.rectangle((1,1,30,14),fill=6);d.rectangle((3,2,28,12),fill=8)
    for y in range(3,13,2):
        for x in range(4,29,3):d.point((x,y),fill=4)
    d.line((3,13,28,13),fill=2)
    mat=ts.picture(rug,5,covered_from=0)
    # Gym / school exit is at (6,13): preserve that cell's floor phase
    # above the threshold rather than inserting a mismatched partial plank.
    ex,ey=6*16%floor.width,13*16%floor.height
    exit_im=floor.crop((ex,ey,ex+16,ey+16));d=ImageDraw.Draw(exit_im)
    d.rectangle((0,4,15,15),fill=1);d.line((0,5,15,5),fill=6)
    d.polygon([(5,9),(10,9),(8,12)],fill=8)
    void=Image.new('P',(16,16),15)
    return dict(wood=pattern[0][0],floors=pattern,wall=walls[0][0],walls=walls,
                side=ts.metatile(side,0,0,5,covered=True),
                side_right=ts.metatile(side.transpose(Image.Transpose.FLIP_LEFT_RIGHT),0,0,5,covered=True),
                front=ts.metatile(front,0,0,5,covered=True),
                column=ts.picture(big,5,covered_from=32),small_column=ts.picture(small,5,covered_from=32),
                lamp=ts.picture(lamp,5,covered_from=0),scroll=ts.picture(scroll,4,covered_from=0),
                statue=bellsprout_statue(ts),stair_warp=stair_warp,
                mat=mat[0][0],rug=mat,exit=ts.metatile(exit_im,0,0,5,covered=True,behavior=0x65),
                void=ts.metatile(void,0,0,5,covered=True))


def room_prop(m,ts,x,y,pic,base_blocked=True):
    for dy,row in enumerate(pic):
        for dx,tile in enumerate(row):
            tile=ts.on_ground(tile,m.blocks[y+dy][x+dx]&1023)
            m.rect(x+dx,y+dy,1,1,tile,base_blocked and dy==len(pic)-1)


def tower_materials(ts):
    """Gen3 timber surfaces on Crystal's original 16px collision grid."""
    result={};rail_images={}
    for kind in ('h','v','j'):
        im=Image.new('P',(16,16));d=ImageDraw.Draw(im)
        if kind in ('h','j'):
            d.rectangle((0,6,15,8),fill=1);d.line((0,6,15,6),fill=6)
            for x in (1,9):
                d.rectangle((x,2,x+5,13),fill=1)
                d.rectangle((x+1,3,x+4,11),fill=3)
                d.line((x+1,4,x+1,10),fill=6)
                d.line((x+4,4,x+4,12),fill=2)
                d.rectangle((x+1,1,x+4,3),fill=4)
                d.line((x+2,1,x+3,1),fill=8)
                d.point((x+3,9),fill=2)
        if kind in ('v','j'):
            # A 14px footprint reads as the blocked 16px cell. The former
            # 6px rail left a broad strip of apparently walkable floor.
            d.rectangle((1,0,14,15),fill=2)
            d.rectangle((2,0,13,15),fill=3)
            d.line((2,0,2,15),fill=4);d.line((13,0,13,15),fill=1)
            d.rectangle((5,0,10,15),fill=1)
            d.rectangle((6,0,9,15),fill=4);d.line((6,0,6,15),fill=6)
            for y in (2,10):
                d.rectangle((1,y,14,y+3),fill=1)
                d.line((2,y,13,y),fill=6);d.line((2,y+1,12,y+1),fill=4)
                d.line((2,y+2,12,y+2),fill=3);d.point((11,y+2),fill=2)
        rail_images[kind]=im
        result[kind]=ts.metatile(im,0,0,5,covered=True)
    for kind in '1234':
        im=Image.new('P',(16,16),15);d=ImageDraw.Draw(im)
        for x in (4,12):
            d.line((x,0,x,15),fill=2);d.line((x+1,0,x+1,15),fill=1)
        for y in (4,10,15):
            d.line((0,y,15,y),fill=4)
            if y<15:d.line((0,y+1,15,y+1),fill=1)
        # Thin edge beams distinguish the cut floor from an ordinary wood floor.
        if kind in '12':
            d.rectangle((0,0,15,2),fill=2);d.line((0,0,15,0),fill=6)
        if kind in '13':
            d.rectangle((0,0,2,15),fill=2);d.line((0,0,0,15),fill=6)
        result[kind]=ts.metatile(im,0,0,5,covered=True)
    core=Image.new('P',(32,48),15);d=ImageDraw.Draw(core)
    # A beam passing through a dark upper opening; no exposed round log cap.
    d.rectangle((0,0,31,47),fill=7);d.rectangle((2,2,29,19),fill=15)
    body=atlas(ts,'column',(28,48),5).crop((2,12,26,38))
    core.paste(body.resize((24,30),Image.Resampling.NEAREST),(4,18))
    d.line((3,18,3,47),fill=1);d.line((4,19,4,46),fill=6)
    d.line((27,18,27,47),fill=1);d.line((28,20,28,47),fill=7)
    d.rectangle((3,19,28,22),fill=1);d.line((4,19,27,19),fill=4)
    for x in (6,24):d.point((x,21),fill=8)
    result['core']=ts.picture(core,5,covered_from=32)
    result['down']=timber_stairs(ts,down=True)
    for i,color in enumerate([(110,49,42),(176,65,46),(220,92,58),(241,207,139)],11):
        ts.color(8,i,color)
    carpet=Image.new('P',(32,16));d=ImageDraw.Draw(carpet)
    d.rectangle((0,2,31,15),fill=11);d.rectangle((1,2,30,14),fill=14)
    d.rectangle((2,3,29,14),fill=12);d.rectangle((3,4,28,13),fill=13)
    d.line((3,14,28,14),fill=11)
    result['exit']=[[ts.metatile(carpet,x,0,8,covered=True,behavior=0x65)for x in (0,16)]]
    painting=Image.new('P',(32,16))
    painting.paste(rail_images['h'],(0,0));painting.paste(rail_images['h'],(16,0))
    # The original is a square four-tone carving between timber posts, not
    # a wide cream canvas. Preserve its native 16x16 pixels and tilted pose.
    # Source: pret/pokecrystal tower tiles, SproutTower3F at (9,0)..(10,0).
    # Exact reference: docs/references/johto/sprout-tower-painting-crystal.png.
    portrait=[
        '################', '.              .', '.    ....      .',
        'xxxx.    #xxx.xx', 'x...     .#x.x.x', 'x.x. #  #.#x...x',
        'x...   ..x#x  .x', 'x...#...x##  ..x', 'xx   #xx##x..#.x',
        'xx.   ####xx#x.x', 'x.xx...x####...x', 'x...x#x###xx..xx',
        'xx......x###x..x', 'x..x .###x..#x.x', 'xxxxxxxxxxxxxxxx',
        '################',
    ]
    inks={'#':7,'x':2,'.':6,' ':9}
    for y,row in enumerate(portrait):
        assert len(row)==16
        for x,c in enumerate(row):
            painting.putpixel((8+x,y),inks[c])
    result['painting']=ts.picture(painting,5,covered_from=0)
    return result


def tower_room(m,ts,art,floor):
    source=json.loads((ART.parent/'source_maps/sprout-tower-crystal.json').read_text())
    spec=source['floors'][floor-1]
    assert (m.w,m.h)==(source['width'],source['height'])
    for y,row in enumerate(spec['layout']):
        for x,kind in enumerate(row):
            ground=room_floor(art,x,y)
            tile=ground;blocked=kind not in '.UD<>'
            if kind=='#':tile=art['void']
            elif kind in 'hvj1234':tile=ts.on_ground(art['tower'][kind],ground)
            elif kind=='U':tile=ts.on_ground(art['stair_warp'],ground)
            elif kind=='D':tile=ts.on_ground(art['tower']['down'],ground)
            elif kind in '<>':tile=ts.on_ground(art['tower']['exit'][0]['<>'.index(kind)],ground)
            elif kind in 'Ss':
                if y==0:
                    ground=ts.flatten_ground(ts.on_ground(art['tower']['h'],ground))
                tile=ts.on_ground(art['statue']['Ss'.index(kind)][0],ground)
            elif kind in '[]':tile=ts.on_ground(art['tower']['painting'][0]['[]'.index(kind)],ground)
            m.rect(x,y,1,1,tile,blocked)
    m.stamp(9,6,art['tower']['core'])
    return spec
