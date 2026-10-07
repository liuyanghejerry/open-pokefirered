#!/usr/bin/env python3
"""Build the Johto MVP's native 8px tiles / 16px metatiles.

The editable source is this file. General terrain and interior art reuse the
FireRed assets; the mint roofs, ivory facades and gravel are authored here.
Generated assets live separately from the ROM converter's output.
"""
from pathlib import Path
import argparse
import json
import random
import struct
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets/johto"
SRC = ROOT / "assets/maps"
NAMES = []
BORDER_SIZES = {}
BORDER_PAD = 16  # More than a full screen beyond every playable map edge.
CHECK = False
TREE = [[14,15],[28,29],[36,37]]


def write(path, data):
    data = data.encode() if isinstance(data, str) else data
    if CHECK:
        assert path.exists() and path.read_bytes() == data, f"stale asset: {path}"
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def jwrite(path, data):
    write(path, json.dumps(data, indent=2) + "\n")


def events():
    return dict(warps=[], objects=[], bg_events=[], connections=[])


def npc(e, sprite, x, y, text, script="Johto_Dialogue", **extra):
    e["objects"].append(dict(graphics_id="OBJ_EVENT_GFX_" + sprite,
                             x=x, y=y, movement_type="MOVEMENT_TYPE_FACE_DOWN",
                             script=script, text=text, **extra))


def warp(e, x, y, dest, index=0):
    e["warps"].append(dict(x=x, y=y, dest_map_name=dest, dest_warp_id=index))


def sign(e, x, y, text, script="Johto_Sign"):
    e["bg_events"].append(dict(type="sign", x=x, y=y, text=text, script=script))


class Tileset:
    def __init__(self):
        p = SRC / "PalletTown"
        self.tiles = bytearray((p / "tiles.bin").read_bytes()[:640 * 64])
        self.primary = (p / "metatiles_primary.bin").read_bytes()
        self.attributes = bytearray((p / "attributes_primary.bin").read_bytes())
        # Grass keeps its encounter / movement behavior, but its decorative
        # blades are ground art, not a foreground mask over a nearby head.
        grass_attr=struct.unpack_from('<I',self.attributes,10*4)[0]
        struct.pack_into('<I',self.attributes,10*4,grass_attr|(1<<29))
        self.pal = bytearray((p / "palettes.bin").read_bytes())
        self.extra = []
        self.attrs = []
        self.tile_ids = {}
        self.meta_ids = {}
        self.doors = {}
        # Bit order: north / east / south / west. Shore pieces only expose
        # grass on their dry sides; the water side must not sprout a fringe.
        self.grass_edges = {mt:15 for mt in {1,4,5,10,*[mt for row in TREE for mt in row]}}
        # Four foliage shades plus a quieter mint lawn. Original grass / tree
        # indices remain intact, including the terrain animation's palettes.
        colors = {1:(177,218,101), 2:(119,184,96), 3:(66,130,91), 4:(43,78,66),
                  8:(105,192,164), 12:(152,215,174), 13:(110,199,164),
                  14:(79,174,147), 15:(58,156,136)}
        for i, c in colors.items(): self.color(0, i, c)
        house = [(0,0,0), (163,219,190), (116,198,169), (94,177,153),
                 (50,117,96), (35,73,65), (255,249,211), (234,224,170),
                 (204,189,130), (194,141,72), (151,102,51), (102,70,42),
                 (140,206,230), (84,151,208), (48,99,151), (53,66,67)]
        for bank in [7,8,9]:
            for i,c in enumerate(house): self.color(bank,i,c)
        for i,c in enumerate([(248,174,132),(231,117,104),(202,82,79),(151,61,61),(96,48,52)],1): self.color(8,i,c)
        for i,c in enumerate([(155,207,245),(103,166,223),(70,126,196),(47,87,152),(35,59,104)],1): self.color(9,i,c)
        road = [(0,0,0),(222,230,211),(157,187,180),(198,214,201),(179,200,190),
                (110,199,164),(151,216,185),(65,155,130)]
        for i,c in enumerate(road): self.color(11,i,c)
        for i,c in enumerate([(204,174,112),(183,136,77),(130,93,55),(80,66,44)],8):
            self.color(11,i,c)
        foliage = [(0,0,0),(182,218,99),(146,195,92),(107,172,91),
                   (78,143,90),(56,113,83),(42,85,69),(38,63,57),
                   (142,119,72),(93,85,56),(188,158,95),(66,154,128),
                   (153,216,183),(110,199,164),(87,179,151),(51,145,122)]
        for i,c in enumerate(foliage): self.color(12,i,c)

    def color(self, bank, index, rgb):
        o=(bank*16+index)*4
        self.pal[o:o+4]=bytes((*rgb, 0 if index == 0 else 255))

    def tile(self, pixels):
        data=bytes(pixels)
        if data not in self.tile_ids:
            self.tile_ids[data]=len(self.tiles)//64
            self.tiles.extend(data)
        assert len(self.tiles)//64 <= 1024, "hardware tile budget exceeded"
        return self.tile_ids[data]

    def metatile(self, im, x, y, bank, covered=False, behavior=0, base=1):
        top=[]
        for dy,dx in [(0,0),(0,8),(8,0),(8,8)]:
            crop=im.crop((x+dx,y+dy,x+dx+8,y+dy+8))
            top.append(self.tile(crop.tobytes()) | bank<<12)
        ground=list(struct.unpack_from("<8H",self.primary,base*16))[:4]
        attr=(1<<29 if covered else 0)|behavior
        return self.add_metatile(ground+top,attr)

    def add_metatile(self, entries, attr):
        key=(tuple(entries),attr)
        if key not in self.meta_ids:
            self.meta_ids[key]=640+len(self.extra)
            self.extra.append(entries);self.attrs.append(attr)
        return self.meta_ids[key]

    def on_ground(self, overlay, ground):
        # The authored road / lawn is opaque on its top half. Put that half
        # below the transparent sign art, preserving the sign's layer type.
        return self.add_metatile(self.extra[ground-640][4:]+self.extra[overlay-640][4:],
                                 self.attrs[overlay-640])

    def covered_tree(self, mt):
        attr=struct.unpack_from('<I',self.attributes,mt*4)[0]
        if not attr&(1<<29):
            mt=self.add_metatile(struct.unpack_from('<8H',self.primary,mt*16),attr|(1<<29))
        self.grass_edges[mt]=15
        return mt

    def picture(self, im, bank, covered_from=None):
        return [[self.metatile(im,x,y,bank,covered=covered_from is not None and y>=covered_from)
                 for x in range(0,im.width,16)]
                for y in range(0,im.height,16)]

    def door(self, im, bank, bottom):
        # Give each two-tile doorway its own identity: equal bottom tiles
        # can still have different lintels / wall art in the tile above.
        mt=640+len(self.extra)
        self.extra.append(self.extra[bottom-640][:])
        self.attrs.append((self.attrs[bottom-640]&~0x1FF)|0x69)
        stem=f'door_{len(self.doors)}'
        panel=im.crop((3,10,15,30));frames=[]
        # The handle is on the left, so the right jamb is the fixed hinge.
        # Project the leaf into the room: its free edge narrows and recedes
        # upward, producing a slanted lower edge like Gen3's wooden doors.
        # Clip to the aperture so the lintel / threshold never move.
        for width,depth in [(9,3),(5,5),(0,7)]:
            frame=im.copy();d=ImageDraw.Draw(frame)
            d.rectangle((3,10,14,29),fill=15)
            if width:
                left=14-width
                for x in range(left,15):
                    u=(x-left)/width
                    recess=depth*(1-u)
                    for y in range(10,30):
                        source_y=round(y-10+recess)
                        if source_y<20:
                            frame.putpixel((x,y),panel.getpixel((round(u*11),source_y)))
                d.line((left,10,left,29-depth),fill=11)
                d.line((left,29-depth,14,29),fill=11)
                d.point((left,28-depth),fill=9)
            # A nearly edge-on leaf is a thin shaded edge in the right jamb.
            d.line((14,10,14,29),fill=11)
            frames.append(frame.tobytes())
        write(OUT/'door_anims'/f'{stem}.bin',b''.join(frames))
        self.doors[mt]=(bank,stem)
        return mt

    def save(self):
        write(OUT/"common/tiles.bin",self.tiles)
        write(OUT/"common/palettes.bin",self.pal)
        write(OUT/"common/metatiles_primary.bin",self.primary)
        write(OUT/"common/attributes_primary.bin",self.attributes)
        write(OUT/"common/metatiles_secondary.bin",b"".join(struct.pack("<8H",*m) for m in self.extra))
        write(OUT/"common/attributes_secondary.bin",b"".join(struct.pack("<I",a) for a in self.attrs))


def house(ts, width, height, door, bank=7, clinic=False, mart=False):
    w,h=width*16,height*16
    im=Image.new("P",(w,h));d=ImageDraw.Draw(im)
    rh=30 if height>=4 else 19
    # Ivory brickwork, timber sill, side pillars and the eave's cast shadow.
    d.rectangle((2,rh,w-2,h-1),fill=15)
    d.rectangle((4,rh+1,w-4,h-4),fill=6)
    for y in range(rh+4,h-7,4):
        for x in range(6+((y-rh)//4%2)*3,w-5,7):
            d.rectangle((x,y,min(x+3,w-5),y+1),fill=7)
            if ((x+y)//4)%3==0:d.point((x,y+1),fill=8)
    d.rectangle((3,rh+1,5,h-5),fill=8)
    d.line((4,rh+2,4,h-6),fill=7)
    d.rectangle((w-6,rh+1,w-4,h-5),fill=8)
    d.line((w-4,rh+2,w-4,h-3),fill=10)
    d.rectangle((5,rh,w-6,rh+2),fill=8)
    d.line((6,rh+2,w-7,rh+2),fill=7)
    d.rectangle((3,h-6,w-3,h-3),fill=9)
    d.line((4,h-6,w-4,h-6),fill=7)
    d.line((3,h-3,w-3,h-3),fill=10)
    # Corrugated panels have a lit upper half, shaded lower half, narrow ribs
    # and a dark gutter. Highlights repeat at an 8px panel rhythm.
    d.rectangle((0,1,w-1,rh-1),fill=15)
    d.rectangle((2,2,w-3,rh-4),fill=2)
    d.rectangle((2,rh//2,w-3,rh-4),fill=3)
    for x in range(3,w-3,8):
        d.line((x,2,x,rh-5),fill=4)
        d.line((x+1,2,x+1,rh-5),fill=1)
        d.line((x+2,3,x+2,rh-5),fill=2)
        d.line((x+6,2,x+6,rh-5),fill=3)
        d.point((x+2,3),fill=1)
    d.line((2,2,w-3,2),fill=1)
    d.line((2,rh-5,w-3,rh-5),fill=4)
    d.rectangle((1,rh-3,w-2,rh-2),fill=5)
    for x in range(3,w-2,8):d.rectangle((x,rh-3,x+3,rh-3),fill=4)
    dx=door*16+2
    # Recessed oak door, frame, small glass pane and individual wood panels.
    d.rectangle((dx,h-23,dx+13,h-2),fill=15)
    d.rectangle((dx+1,h-22,dx+12,h-3),fill=9)
    d.line((dx+1,h-22,dx+12,h-22),fill=7)
    d.line((dx+12,h-21,dx+12,h-3),fill=11)
    d.rectangle((dx+3,h-20,dx+10,h-4),fill=10)
    d.rectangle((dx+3,h-19,dx+10,h-14),fill=14)
    d.rectangle((dx+4,h-18,dx+9,h-16),fill=12)
    d.line((dx+4,h-16,dx+8,h-16),fill=13)
    d.line((dx+3,h-12,dx+10,h-12),fill=11)
    d.rectangle((dx+4,h-10,dx+5,h-5),fill=9)
    d.rectangle((dx+8,h-10,dx+9,h-5),fill=9)
    d.point((dx+3,h-8),fill=6)
    d.line((dx+1,h-2,dx+12,h-2),fill=8)
    # Glazing uses discrete diagonal reflections and a shaded interior edge.
    for wx in [10,w-25]:
        if abs(wx-dx)<15:continue
        d.rectangle((wx,h-24,wx+15,h-13),fill=8)
        d.rectangle((wx+1,h-23,wx+14,h-14),fill=15)
        d.rectangle((wx+2,h-22,wx+13,h-15),fill=14)
        d.rectangle((wx+3,h-21,wx+13,h-15),fill=13)
        for yy in range(6):
            for xx in range(10):
                if (xx+yy)%6 in (0,1):d.point((wx+3+xx,h-21+yy),fill=12)
        d.line((wx+1,h-13,wx+14,h-13),fill=7)
    cx=dx+7
    if clinic:
        cy=rh+5;box=(cx-5,cy-5,cx+5,cy+5)
        d.ellipse(box,fill=6)
        d.pieslice(box,180,360,fill=3)
        d.ellipse(box,outline=15)
        d.line((cx-4,cy,cx+4,cy),fill=15)
        d.ellipse((cx-1,cy-1,cx+1,cy+1),fill=6,outline=15)
    if mart:
        d.rectangle((cx-10,rh,cx+10,rh+9),fill=15)
        d.rectangle((cx-9,rh+1,cx+9,rh+8),fill=2)
        letters=['101111111101101','010101111101101','110101110101101','111010010010010']
        for i,letter in enumerate(letters):
            for y in range(5):
                for x in range(3):
                    if letter[y*3+x]=='1':d.point((cx-7+i*4+x,rh+3+y),fill=6)
    # Pure roof tiles retain their foreground layer. Any tile containing
    # facade / doorway pixels is below walkers standing in front of it.
    pic=ts.picture(im,bank,covered_from=(rh//16)*16)
    pic[-1][door]=ts.door(im.crop((door*16,h-32,door*16+16,h)),bank,pic[-1][door])
    return pic


def signboard(ts):
    colors={8:(230,235,232),9:(168,184,190),10:(104,127,145),11:(53,64,82),
            12:(164,195,207),13:(204,219,222),14:(71,99,122),15:(94,113,125)}
    for i,c in colors.items():ts.color(10,i,c)
    im=Image.new('P',(16,16));d=ImageDraw.Draw(im)
    # A wide notice case on two slim posts: the transparent space below
    # its sill shows the actual road / lawn instead of a solid stone plinth.
    d.line((1,15,3,15),fill=15);d.line((12,15,14,15),fill=15)
    d.rectangle((1,3,2,14),fill=11);d.rectangle((13,3,14,14),fill=11)
    d.rectangle((2,1,13,12),fill=11)
    d.line((3,0,12,0),fill=11);d.line((3,1,12,1),fill=9)
    d.line((2,2,13,2),fill=8);d.line((2,3,13,3),fill=9)
    # Recessed blue-grey board, a shallow top shadow and small paper marks.
    d.rectangle((3,4,12,10),fill=11)
    d.rectangle((3,5,12,9),fill=14);d.rectangle((3,6,12,9),fill=12)
    for x,y in [(4,6),(5,6),(7,7),(8,7),(10,7),(11,7)]:d.point((x,y),fill=13)
    for x,y in [(4,7),(7,8),(8,8),(10,6),(11,6),(11,8)]:d.point((x,y),fill=10)
    d.line((3,10,12,10),fill=10);d.line((3,11,12,11),fill=8)
    d.line((2,4,2,14),fill=9);d.line((13,4,13,14),fill=10)
    d.point((2,14),fill=8);d.point((13,14),fill=9)
    return ts.metatile(im,0,0,10,covered=True)


def terrain(ts, grass=False, variant=0, fringe=0, corners=0):
    rng=random.Random(710+variant+grass*30);im=Image.new('P',(16,16),13 if grass else 1)
    d=ImageDraw.Draw(im)
    if grass:
        for _ in range(17):
            x,y=rng.randrange(16),rng.randrange(16)
            d.point((x,y),fill=rng.choice([12,14,14]))
        if variant in (1,3):
            x,y=(5,8) if variant==1 else (10,5)
            d.line((x-3,y-3,x-1,y),fill=15);d.line((x,y-4,x,y),fill=15)
            d.line((x+3,y-2,x+1,y),fill=15);d.line((x-2,y,x+2,y),fill=14)
    else:
        for _ in range(21):
            x,y=rng.randrange(16),rng.randrange(16);c=rng.choice([2,3,3,4])
            d.point((x,y),fill=c)
            if rng.randrange(3)==0:d.point(((x+1)%16,(y+1)%16),fill=3)
        for edge,bit in [('up',1),('right',2),('down',4),('left',8)]:
            if not fringe&bit:continue
            for n in range(16):
                # A broken 2-4px grass lip keeps the lawn / flower-bed
                # background from ending on a perfectly straight tile edge.
                depth=[2,3,3,2,2,4,3,2,2,3,4,3,2,3,3,2][n]
                for p in range(depth):
                    x,y=(n,p) if edge=='up' else (n,15-p) if edge=='down' else (p,n) if edge=='left' else (15-p,n)
                    d.point((x,y),fill=6 if p>0 and (n+p)%7==0 else 5)
                if n%3==0:
                    x,y=(n,depth) if edge=='up' else (n,15-depth) if edge=='down' else (depth,n) if edge=='left' else (15-depth,n)
                    d.point((x,y),fill=6)
        # Diagonal-only contacts close the four corners of a flower bed;
        # adjoining grass edges also round off a convex road corner.
        for bit,a,b,flip_x,flip_y in [(1,1,8,False,False),(2,1,2,True,False),
                                     (4,4,2,True,True),(8,4,8,False,True)]:
            joined=fringe&(a|b)==(a|b)
            if not (corners&bit or joined):continue
            radius=6 if joined else 4
            for y in range(radius):
                for x in range(radius):
                    if x+y>=radius:continue
                    px,py=(15-x if flip_x else x),(15-y if flip_y else y)
                    d.point((px,py),fill=5 if x+y<radius-1 else 6)
    return ts.metatile(im,0,0,12 if grass else 11,covered=True)


def coast(ts, direction, rocky=False, corner=None, outer=False):
    """Water-backed shore pieces, including convex / concave pixel corners."""
    for i,c in enumerate([(0,0,0),(74,123,205),(106,164,230),(213,235,222),
                           (231,219,174),(199,184,139),(110,199,164),(79,174,147)]):
        ts.color(10,i,c)
    def score(side,x,y):
        along=y if side in ('left','right') else x
        ripple=[0,0,1,1,1,0,0,-1,-1,-1,0,0,1,1,0,0][along]
        return {'left':9+ripple-x,'right':x-6-ripple,
                'up':9+ripple-y,'down':y-6-ripple}[side]
    im=Image.new('P',(16,16))
    for y in range(16):
        for x in range(16):
            s=score(direction,x,y)
            if corner:
                other=score(corner,x,y)
                s=max(s,other) if outer else min(s,other)
                bevel=max(0,4-abs(score(direction,x,y)-other)//2)
                s+=bevel if outer else -bevel
            if s>=2:c=0 # actual animated General water, without a palette seam
            elif s==1:c=(6 if rocky else 3) if (x+y)%7 else 0
            elif s>=-4:
                if rocky:
                    # Broken rock faces, tiny lit facets and recessed seams.
                    c=11 if s==0 or (x*3+y)%9==0 else 10 if (x+y//3)%4==0 else 9
                    if s in (-3,-4) and (x+y)%5==0:c=8
                else:c=5 if s==0 or (x*7+y)%13==0 else 4
            else:
                c=(2 if rocky else 6)
                if (x*11+y*7)%19==0:c=3 if rocky else 7
            im.putpixel((x,y),c)
    mt=ts.metatile(im,0,0,7 if rocky else 10,covered=True,base=299)
    dry_face={'left':2,'right':8,'up':4,'down':1}
    ts.grass_edges[mt]=dry_face[direction]|(dry_face[corner] if corner else 0)
    return mt


def ledge(ts, cap=None):
    im=Image.new('P',(16,16),5);d=ImageDraw.Draw(im)
    d.rectangle((0,0,15,5),fill=1)
    for x,y in [(3,1),(11,3),(7,4)]:d.point((x,y),fill=3)
    d.line((0,6,15,6),fill=3)
    d.line((0,7,15,7),fill=8)
    d.rectangle((0,8,15,11),fill=9)
    d.line((0,12,15,12),fill=11)
    for x in [4,11]:d.line((x,9,x,11),fill=10)
    d.point((7,8),fill=8);d.point((14,10),fill=10)
    if cap:
        for x in range(4):
            xx=x if cap=='left' else 15-x
            for y in range(6+x,13):im.putpixel((xx,y),5 if y>7 else 1)
    return ts.metatile(im,0,0,11,covered=True,behavior=0x3B)


class Map:
    def __init__(self,name,w,h,fill=1):
        self.name,self.w,self.h=name,w,h
        self.blocks=[[fill for _ in range(w)]for _ in range(h)]
        self.e=events()
        self.tree_origins=[]
        self.boundary_tree_origins=[]
        self.overlays={}
        self.outside={}

    def rect(self,x,y,w,h,tile,blocked=False):
        for yy in range(y,y+h):
            for xx in range(x,x+w):
                if 0<=xx<self.w and 0<=yy<self.h:
                    self.blocks[yy][xx]=tile|(0xC00 if blocked else 0)

    def stamp(self,x,y,pic,blocked=True):
        for yy,row in enumerate(pic):
            for xx,tile in enumerate(row):self.rect(x+xx,y+yy,1,1,tile,blocked)

    def decorate(self,x,y,tile):
        ground=self.blocks[y][x]&1023
        if ground in {mt for row in TREE for mt in row}:ground=1
        self.overlays[(x,y)]=(tile,ground)
        self.rect(x,y,1,1,tile,True)

    def forest(self):
        for y in range(0,self.h-len(TREE)+1,len(TREE)):
            for x in range(0,self.w,2):
                if x<2 or x>=self.w-2 or y<2 or y>=self.h-len(TREE):
                    self.plant_tree(x,y)
                    self.boundary_tree_origins.append((x,y))

    def plant_tree(self,x,y):
        for dy,row in enumerate(TREE):
            for dx,mt in enumerate(row):self.rect(x+dx,y+dy,1,1,mt,blocked=dy>0)
        self.tree_origins.append((x,y))

    def connection(self,dest,direction):
        self.e['connections'].append(dict(direction=direction,offset=0,map_name=dest))

    def finish_forest(self,ts):
        # Keep the authored forest area and whole-tree cleanup, then join its
        # surviving boundary trees using Pallet Town's even-row canopy grid.
        area={(x+dx,y+dy) for x,y in self.boundary_tree_origins
              if all((self.blocks[y+dy][x+dx]&1023)==mt
                     for dy,row in enumerate(TREE) for dx,mt in enumerate(row))
              for dy,row in enumerate(TREE) for dx in range(len(row))}
        # Include the surround in connectivity: roots and side caps must
        # also terminate at clearings or ocean beyond the playable rectangle.
        def available(x,y):
            if 0<=x<self.w and 0<=y<self.h:return (x,y) in area
            return self.outside.get((x,y),1)==1
        cells={(x,y) for y in range(-BORDER_PAD-2,self.h+BORDER_PAD+2,2)
               for x in range(-BORDER_PAD-2,self.w+BORDER_PAD+2,2)
               if all(available(xx,yy) for yy in range(y-1,y+2) for xx in [x,x+1])}
        for x,y in area:self.blocks[y][x]=1
        def put(x,y,mt,crown=False):
            if 0<=x<self.w and 0<=y<self.h:self.rect(x,y,1,1,mt,not crown)
            else:self.outside[x,y]=(ts.covered_tree(mt) if crown else mt)|0xC00
        for x,y in sorted(cells):
            left,right=(x-2,y) not in cells,(x+2,y) not in cells
            body=[30 if left else 28,31 if right else 29]
            roots=([22 if left else 20,23 if right else 21] if (x,y+2) in cells
                   else [38 if left else 36,39 if right else 37])
            for dy,row in enumerate([body,roots]):
                for dx,mt in enumerate(row):put(x+dx,y+dy,ts.covered_tree(mt))
            if (x,y-2) not in cells:
                for dx,mt in enumerate(TREE[0]):put(x+dx,y-1,mt,crown=True)
        grass=[terrain(ts,True,i) for i in range(4)]
        for y in range(-BORDER_PAD,self.h+BORDER_PAD):
            for x in range(-BORDER_PAD,self.w+BORDER_PAD):
                if 0<=x<self.w and 0<=y<self.h:continue
                mt=self.outside.get((x,y),1)&1023
                self.outside[x,y]=(grass[(x*13+y*7)%4] if mt==1 else mt)|0xC00

    def clear_partial_trees(self):
        # A tree is one complete crown / canopy / trunk prefab. Any house, path or coast that
        # intersects it removes the whole tree instead of leaving half a crown.
        tree=TREE
        for x,y in self.tree_origins:
            if any((self.blocks[y+dy][x+dx]&1023)!=mt
                   for dy,row in enumerate(tree)for dx,mt in enumerate(row)):
                for dy,row in enumerate(tree):
                    for dx,mt in enumerate(row):
                        if self.blocks[y+dy][x+dx]&1023==mt:self.blocks[y+dy][x+dx]=1

    def finish_terrain(self,ts,road):
        old=[row[:]for row in self.blocks];cache={}
        # Restore the floor for adjacency decisions, then composite the
        # decoration over its finished floor. A road sign is not a grass tile.
        for (x,y),(_,ground) in self.overlays.items():
            old[y][x]=(old[y][x]&~1023)|ground
        def is_grassy(x,y,face):
            return (0<=x<self.w and 0<=y<self.h
                    and ts.grass_edges.get(old[y][x]&1023,0)&face==face)
        for y,row in enumerate(old):
            for x,block in enumerate(row):
                mt=block&1023;new=mt
                if mt==1:
                    key=('grass',(x*13+y*7)%4,0)
                    if key not in cache:cache[key]=terrain(ts,True,key[1])
                    new=cache[key]
                elif mt==road:
                    fringe=0;corners=0
                    for dx,dy,bit,face in [(0,-1,1,4),(1,0,2,8),(0,1,4,1),(-1,0,8,2)]:
                        if is_grassy(x+dx,y+dy,face):fringe|=bit
                    for dx,dy,bit,a,b,face in [(-1,-1,1,1,8,6),(1,-1,2,1,2,12),
                                               (1,1,4,4,2,9),(-1,1,8,4,8,3)]:
                        if not fringe&(a|b) and is_grassy(x+dx,y+dy,face):corners|=bit
                    variant=0 if fringe or corners else (x*3+y*11)%4
                    key=('road',variant,fringe,corners)
                    if key not in cache:cache[key]=terrain(ts,False,variant,fringe,corners)
                    new=cache[key]
                if (x,y) in self.overlays:new=ts.on_ground(self.overlays[(x,y)][0],new)
                self.blocks[y][x]=(block&~1023)|new

    def save(self,world,x_offset):
        name=self.name
        NAMES.append((name,self.w,self.h,"common",True))
        write(OUT/name/"map.bin",b"".join(struct.pack('<H',v)for row in self.blocks for v in row))
        # The standard repeating border format can also hold an authored
        # surround. Its 16-tile margins keep all four edge treatments apart.
        bw,bh=self.w+BORDER_PAD*2,self.h+BORDER_PAD*2
        BORDER_SIZES[name]=(bw,bh)
        border=[0]*(bw*bh)
        for y in range(-BORDER_PAD,self.h+BORDER_PAD):
            for x in range(-BORDER_PAD,self.w+BORDER_PAD):
                wx=x+x_offset
                block=(world.blocks[y][wx] if 0<=wx<world.w and 0<=y<world.h
                       else world.outside[wx,y])
                border[(y%bh)*bw+x%bw]=block|0xC00
        write(OUT/name/"border.bin",struct.pack(f'<{len(border)}H',*border))
        jwrite(OUT/name/"events.json",self.e)


def finish_outdoors(ts,road,maps,outside_ground):
    """Compose connected maps west to east before capping their forest edges."""
    assert all(m.h==maps[0].h and m.h%2==0 and m.w%2==0 for m in maps)
    world=Map('Johto_Exterior',sum(m.w for m in maps),maps[0].h)
    world.blocks=[[block for m in maps for block in m.blocks[y]] for y in range(world.h)]
    offsets={};offset=0
    for m in maps:
        offsets[m.name]=offset
        world.tree_origins.extend((x+offset,y) for x,y in m.tree_origins)
        world.boundary_tree_origins.extend((x+offset,y) for x,y in m.boundary_tree_origins)
        offset+=m.w
    for y in range(-BORDER_PAD-4,world.h+BORDER_PAD+4):
        for x in range(-BORDER_PAD-4,world.w+BORDER_PAD+4):
            if not (0<=x<world.w and 0<=y<world.h):world.outside[x,y]=outside_ground(x,y)
    world.clear_partial_trees()
    world.finish_forest(ts)
    for m in maps:
        offset=offsets[m.name]
        m.blocks=[row[offset:offset+m.w] for row in world.blocks]
        m.finish_terrain(ts,road)
        for y,row in enumerate(m.blocks):world.blocks[y][offset:offset+m.w]=row
    return world,offsets


def interior(name,template,dest,index,text,kind="house",upstairs=None):
    p=SRC/template
    meta=json.loads((p/'meta.json').read_text());source=json.loads((p/'events.json').read_text())
    e=events()
    for sw in source['warps']:
        if '_2F' in (sw['dest_map_name'] or ''):
            warp(e,sw['x'],sw['y'],upstairs or dest,0 if upstairs else index)
        else:warp(e,sw['x'],sw['y'],dest,index)
    if kind=='lab':
        npc(e,'SCIENTIST',6,3,text)
        npc(e,'SCIENTIST',3,10,"The map trial is ready.\\nEnjoy your visit to JOHTO!")
        for x in [8,9,10]:npc(e,'ITEM_BALL',x,4,"A research POKé BALL.")
    elif kind=='center':
        npc(e,'NURSE',7,2,None,script='ViridianCity_PokemonCenter_1F_EventScript_Nurse')
        npc(e,'GENTLEMAN',12,5,text)
        # The unused upper floor is physically closed in this MVP.
    elif kind=='mart':
        npc(e,'CLERK',2,3,None,mart_label='Johto_Stock')
        npc(e,'YOUNGSTER',6,2,text)
        e['mart']=['POKE_BALL','POTION','ANTIDOTE']
        e['marts']={'Johto_Stock':e['mart']}
    elif kind!='bedroom':npc(e,'WOMAN_1',8,4,text)
    blocks=bytearray((p/'map.bin').read_bytes())
    if kind=='center':
        # Remove the 2F escalator warp and turn it into a blocked wall.
        e['warps']=e['warps'][:3]
        struct.pack_into('<H',blocks,(6*meta['map_width']+1)*2,0xC00)
    write(OUT/name/'map.bin',blocks)
    write(OUT/name/'border.bin',(p/'border.bin').read_bytes())
    jwrite(OUT/name/'events.json',e)
    NAMES.append((name,meta['map_width'],meta['map_height'],template,False))


def build():
    ts=Tileset()
    im=Image.new('P',(16,16),1);d=ImageDraw.Draw(im)
    for x,y,c in [(3,3,2),(11,7,3),(5,12,2),(13,14,3)]:d.point((x,y),fill=c)
    road=ts.metatile(im,0,0,11,covered=True)
    # Freestanding sign, using the existing General tile vocabulary.
    sign_tile=signboard(ts)
    n=Map('Johto_NewBarkTown',20,18);n.forest()
    n.rect(2,5,15,10,road);n.rect(0,8,20,2,road)
    n.stamp(3,0,house(ts,6,4,3));n.stamp(11,2,house(ts,4,4,2))
    n.stamp(2,9,house(ts,4,3,1));n.stamp(10,11,house(ts,4,3,1))
    n.rect(17,7,3,5,299,True)
    n.rect(17,7,1,5,coast(ts,'right',True),True)
    # Close the pond before the east map edge repeats the forest border.
    n.rect(19,7,1,5,coast(ts,'left',True),True)
    n.rect(18,7,2,1,coast(ts,'down',True),True)
    n.rect(18,11,2,1,coast(ts,'up',True),True)
    n.rect(17,7,1,1,coast(ts,'right',True,corner='down'),True)
    n.rect(17,11,1,1,coast(ts,'right',True,corner='up'),True)
    n.rect(19,7,1,1,coast(ts,'left',True,corner='down'),True)
    n.rect(19,11,1,1,coast(ts,'left',True,corner='up'),True)
    for x,y,dest in [(6,3,'Johto_ElmsLab'),(13,5,'Johto_PlayersHouse_1F'),
                      (3,11,'Johto_NeighborsHouse'),(11,13,'Johto_ElmsHouse')]:
        warp(n.e,x,y,dest,1 if dest=='Johto_PlayersHouse_1F' else 0)
    for x,y,text in [(2,3,'ELM POKéMON LAB'),(11,6,'A house in NEW BARK TOWN.'),
                     (8,8,'NEW BARK TOWN\\nWinds of a new beginning.'),
                     (16,8,'ROUTE 27\\nThis area opens in a later trial.')]:
        n.decorate(x,y,sign_tile);sign(n.e,x,y,text)
    n.rect(2,13,2,1,4)
    npc(n.e,'WOMAN_1',6,7,'Welcome to JOHTO!\\nWalk west to ROUTE 29.\\pSTART opens the map trial menu.')
    npc(n.e,'FISHER',15,11,'A gentle wind blows from the sea.')
    n.connection('Johto_Route29','left')

    r=Map('Johto_Route29',60,18);r.forest()
    r.rect(0,8,60,3,road)
    r.rect(5,4,16,3,10);r.rect(31,4,19,3,10)
    r.rect(8,12,13,2,10);r.rect(36,12,12,2,10)
    # One-way south-facing ledges; gaps keep a dry return route accessible.
    for x,width in [(8,12),(31,18)]:
        r.rect(x,10,width,1,ledge(ts),True)
        r.rect(x,10,1,1,ledge(ts,'left'),True)
        r.rect(x+width-1,10,1,1,ledge(ts,'right'),True)
    r.rect(24,4,3,4,road)
    r.plant_tree(26,3)
    r.rect(25,6,1,1,5,True)
    sign(r.e,25,6,'An ORAN BERRY tree.',script='Johto_Berry')
    r.decorate(51,8,sign_tile)
    sign(r.e,51,8,'ROUTE 29\\nWest: CHERRYGROVE CITY\\nEast: NEW BARK TOWN')
    npc(r.e,'YOUNGSTER',23,9,'These ledges are easy to jump down.\\nHold B to run on open paths.')
    npc(r.e,'BUG_CATCHER',42,5,'The tall grass feels like home.\\nWild battles come in a later trial.')
    r.connection('Johto_NewBarkTown','right');r.connection('Johto_CherrygroveCity','left')

    c=Map('Johto_CherrygroveCity',40,18);c.forest()
    left_shore=coast(ts,'left');south_shore=coast(ts,'down')
    c.rect(0,3,8,15,299,True);c.rect(8,3,1,15,left_shore,True)
    c.rect(9,13,20,5,299,True);c.rect(9,13,20,1,south_shore,True)
    c.rect(0,3,8,1,south_shore,True)
    c.rect(0,2,1,1,coast(ts,'left',corner='down'),True)
    c.rect(0,3,1,1,coast(ts,'left',corner='down',outer=True),True)
    c.rect(8,3,1,1,coast(ts,'left',corner='down'),True)
    c.rect(8,13,1,1,coast(ts,'left',corner='down',outer=True),True)
    c.rect(8,14,1,4,299,True)
    c.rect(28,14,1,4,left_shore,True)
    c.rect(28,13,1,1,coast(ts,'left',corner='down'),True)
    c.rect(28,17,1,1,coast(ts,'left',corner='down',outer=True),True)
    c.rect(29,17,1,1,coast(ts,'left',corner='down'),True)
    c.rect(9,5,27,8,road);c.rect(9,8,31,3,road)
    c.stamp(12,2,house(ts,5,4,2,8,clinic=True))
    c.stamp(21,2,house(ts,4,4,1,9,mart=True))
    for x in [11,20,29]:c.stamp(x,9,house(ts,4,3,1))
    c.rect(2,10,3,3,1)
    c.rect(2,10,1,3,left_shore,True);c.rect(4,10,1,3,coast(ts,'right'),True)
    c.rect(2,10,3,1,coast(ts,'up'),True);c.rect(2,12,3,1,south_shore,True)
    for x,y,a,b in [(2,10,'left','up'),(4,10,'right','up'),
                    (2,12,'left','down'),(4,12,'right','down')]:
        c.rect(x,y,1,1,coast(ts,a,corner=b,outer=True),True)
    c.rect(3,11,1,1,5,True)
    for x,y in [(10,6),(17,11),(25,7),(33,11)]:c.rect(x,y,1,1,4)
    for x,y,dest in [(14,5,'Johto_Cherrygrove_PokemonCenter_1F'),(22,5,'Johto_Cherrygrove_Mart'),
                     (12,11,'Johto_GuideHouse'),(21,11,'Johto_Cherrygrove_House1'),(30,11,'Johto_Cherrygrove_House2')]:
        warp(c.e,x,y,dest,1 if 'PokemonCenter' in dest or dest.endswith('_Mart') else 0)
    c.decorate(27,6,sign_tile);sign(c.e,27,6,'CHERRYGROVE CITY\\nThe city of fragrant flowers.')
    c.rect(19,2,2,5,road);c.decorate(19,1,sign_tile)
    sign(c.e,19,1,'ROUTE 30\\nThis area opens in a later trial.')
    npc(c.e,'OLD_MAN_1',34,8,'Welcome to CHERRYGROVE!\\pThe red roof is a POKéMON CENTER.\\nThe blue roof is our shop.')
    npc(c.e,'LASS',10,8,'Listen to the waves…\\nI love this little seaside city.')
    c.connection('Johto_Route29','right')
    def outside_ground(x,y):
        # Continue Cherrygrove's open western / southern sea and its shore;
        # do not replace water at the map rectangle with a forest wall.
        if x<0 and y>=2:return south_shore if y==2 else 299
        if y>=c.h and x<=29:return left_shore if x==29 else 299
        return 1
    world,offsets=finish_outdoors(ts,road,[c,r,n],outside_ground)
    for m in [n,r,c]:m.save(world,offsets[m.name])

    interior('Johto_ElmsLab','PalletTown_ProfessorOaksLab',n.name,0,
             'ELM: Welcome!\\nThis is our JOHTO map trial.\\pYour CYNDAQUIL is ready to explore.',kind='lab')
    interior('Johto_PlayersHouse_1F','PalletTown_PlayersHouse_1F',n.name,1,
             'Enjoy your trip!\\nCHERRYGROVE is west of here.',upstairs='Johto_PlayersHouse_2F')
    interior('Johto_PlayersHouse_2F','PalletTown_PlayersHouse_2F','Johto_PlayersHouse_1F',2,'',kind='bedroom')
    for name,index in [('Johto_NeighborsHouse',2),('Johto_ElmsHouse',3)]:
        interior(name,'PalletTown_RivalsHouse',n.name,index,'NEW BARK is small,\\nbut there is a whole region ahead!')
    interior('Johto_Cherrygrove_PokemonCenter_1F','ViridianCity_PokemonCenter_1F',c.name,0,
             'The nurse restores your POKéMON.\\nThere is no charge.',kind='center')
    interior('Johto_Cherrygrove_Mart','ViridianCity_Mart',c.name,1,
             'A few supplies are always useful.\\nTalk to the clerk to buy items.',kind='mart')
    for name,index in [('Johto_GuideHouse',2),('Johto_Cherrygrove_House1',3),('Johto_Cherrygrove_House2',4)]:
        interior(name,'PalletTown_RivalsHouse',c.name,index,'The flowers and the sea\\nmake this city a peaceful place.')
    ts.save()
    door_rows=['// Generated by tools/build_johto_maps.py.','use crate::doors_gen::DoorAnim;',
               'pub static JOHTO_DOOR_ANIMS: &[DoorAnim] = &[']
    for mt,(bank,stem) in ts.doors.items():
        door_rows.extend(['    DoorAnim {',f'        metatile_id: {mt},',
                          '        sliding: false, double: true, frame_h: 32,',
                          f'        palettes: [{bank}; 8],',
                          f'        pixels: include_bytes!("../../../assets/johto/door_anims/{stem}.bin"),',
                          '    },'])
    door_rows.append('];')
    write(ROOT/'crates/firered-data/src/johto_doors_gen.rs','\n'.join(door_rows)+'\n')
    rows=['// Generated by tools/build_johto_maps.py.','use crate::maps_gen::MapFiles;','pub static JOHTO_MAP_ASSETS: &[MapFiles] = &[']
    for name,w,h,base,outdoor in NAMES:
        root='johto/common' if outdoor else 'maps/'+base
        meta = {} if outdoor else json.loads((SRC/base/'meta.json').read_text())
        primary = 'gTileset_General' if outdoor else meta['primary_tileset']
        secondary = 'gTileset_Johto' if outdoor else meta['secondary_tileset']
        rows.extend(['    MapFiles {',f'        name: "{name}", width: {w}, height: {h},',
          f'        border_width: {BORDER_SIZES[name][0] if outdoor else meta["border_width"]},',
          f'        border_height: {BORDER_SIZES[name][1] if outdoor else meta["border_height"]},',
          *[f'        {key}: include_bytes!("../../../assets/{root}/{key}.bin"),'for key in ['tiles','palettes','metatiles_primary','metatiles_secondary','attributes_primary','attributes_secondary']],
          f'        map: include_bytes!("../../../assets/johto/{name}/map.bin"),',
          f'        border: include_bytes!("../../../assets/johto/{name}/border.bin"),',
          f'        events: include_str!("../../../assets/johto/{name}/events.json"),',
          f'        show_map_name: {str(outdoor).lower()},',
          f'        primary_tileset: "{primary}", secondary_tileset: "{secondary}",',
          '    },'])
    rows.append('];')
    write(ROOT/'crates/firered-data/src/johto_maps_gen.rs','\n'.join(rows)+'\n')
    print(f'{len(NAMES)} maps; {len(ts.tiles)//64} hardware tiles; {len(ts.extra)} custom metatiles')


if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('--check',action='store_true')
    CHECK=parser.parse_args().check
    build()
