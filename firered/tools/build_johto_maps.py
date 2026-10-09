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
from johto_landmark_art import tower_exterior, cave_entrance, bridge_materials, room_materials, room_floor, room_prop, tower_room, tower_materials
from johto_azalea_art import outdoor_props as azalea_outdoor_props, room_props as azalea_room_props, town_house, home_materials
from johto_cave_art import cave_materials

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets/johto"
SRC = ROOT / "assets/maps"
NAMES = []
BORDER_SIZES = {}
BORDER_PAD = 16  # More than a full screen beyond every playable map edge.
CHECK = False
MAP_WRITES = {}
TREE = [[14,15],[28,29],[36,37]]
# Native General pieces actually used by this map family. Retain their IDs
# and animation destinations; unused FireRed buildings need no Johto VRAM.
NATIVE_METATILES = {0,1,4,5,10,14,15,20,21,22,23,28,29,30,31,36,37,38,39,299}


def write(path, data):
    data = data.encode() if isinstance(data, str) else data
    if path.name in ('map.bin','border.bin') and OUT in path.parents:
        MAP_WRITES[path]=data
        return
    write_asset(path,data)


def write_asset(path,data):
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
        self.primary = bytearray((p / "metatiles_primary.bin").read_bytes())
        self.attributes = bytearray((p / "attributes_primary.bin").read_bytes())
        # Grass keeps its encounter / movement behavior, but its decorative
        # blades are ground art, not a foreground mask over a nearby head.
        grass_attr=struct.unpack_from('<I',self.attributes,10*4)[0]
        struct.pack_into('<I',self.attributes,10*4,grass_attr|(1<<29))
        self.pal = bytearray((p / "palettes.bin").read_bytes())
        self.extra = []
        self.attrs = []
        self.tile_ids = {}
        # Reclaim duplicate static General graphics without moving animated
        # tile ranges. Every primary reference is redirected before reuse.
        anims=json.loads((ROOT/'assets/tileset_anims.json').read_text())['tilesets']['general']['anims']
        animated={i for a in anims for i in range(a['tile_offset'],a['tile_offset']+a['tiles'])}
        aliases={};self.free_tiles=[]
        for i in range(640):
            if i in animated:continue
            data=bytes(self.tiles[i*64:(i+1)*64])
            if data in self.tile_ids:
                aliases[i]=self.tile_ids[data];self.free_tiles.append(i)
            else:self.tile_ids[data]=i
        for off in range(0,len(self.primary),2):
            entry=struct.unpack_from('<H',self.primary,off)[0]
            struct.pack_into('<H',self.primary,off,(entry&~1023)|aliases.get(entry&1023,entry&1023))
        live=animated|{entry&1023 for mt in NATIVE_METATILES
                       for entry in struct.unpack_from('<8H',self.primary,mt*16)}
        self.free_tiles=sorted(set(range(640))-live)
        self.tile_ids={bytes(self.tiles[i*64:(i+1)*64]):i for i in sorted(live-animated)}
        for mt in range(640):
            if mt not in NATIVE_METATILES:
                self.primary[mt*16:(mt+1)*16]=bytes(16)
                self.attributes[mt*4:(mt+1)*4]=bytes(4)
        self.meta_ids = {}
        self.doors = {}
        # Bit order: north / east / south / west. Shore pieces only expose
        # grass on their dry sides; the water side must not sprout a fringe.
        self.grass_edges = {mt:15 for mt in {1,4,5,10,*[mt for row in TREE for mt in row]}}
        # Four foliage shades plus a quieter mint lawn. Original grass / tree
        # indices remain intact, including the terrain animation's palettes.
        colors = {1:(153,198,88), 2:(96,163,82), 3:(53,112,77), 4:(35,67,56),
                  8:(105,192,164), 12:(152,215,174), 13:(110,199,164),
                  14:(79,174,147), 15:(58,156,136)}
        for i, c in colors.items(): self.color(0, i, c)
        house = [(0,0,0), (163,219,190), (116,198,169), (94,177,153),
                 (50,117,96), (35,73,65), (255,249,211), (234,224,170),
                 (204,189,130), (194,141,72), (151,102,51), (102,70,42),
                 (140,206,230), (84,151,208), (48,99,151), (53,66,67)]
        for bank in [6,7,8,9]:
            for i,c in enumerate(house): self.color(bank,i,c)
        for i,c in enumerate([(186,179,229),(132,126,193),(101,94,155),(69,64,112),(43,43,76)],1): self.color(6,i,c)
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
        # Interior planks get their own quiet, warm ramp; the exterior wall
        # highlights are too pale and contrasty for a whole room of flooring.
        for i,c in enumerate([(133,99,58),(162,126,76),(176,141,89),(153,114,66)],1):
            self.color(5,i,c)

    def color(self, bank, index, rgb):
        o=(bank*16+index)*4
        self.pal[o:o+4]=bytes((*rgb, 0 if index == 0 else 255))

    def tile(self, pixels):
        data=bytes(pixels)
        if data not in self.tile_ids:
            if self.free_tiles:
                index=self.free_tiles.pop(0);self.tiles[index*64:(index+1)*64]=data
            else:
                index=len(self.tiles)//64;self.tiles.extend(data)
            self.tile_ids[data]=index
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
            assert len(self.extra)<384,'compact metatiles before adding more map pieces'
            self.meta_ids[key]=640+len(self.extra)
            self.extra.append(entries);self.attrs.append(attr)
        return self.meta_ids[key]

    def on_ground(self, overlay, ground):
        # The authored road / lawn is opaque on its top half. Put that half
        # below the transparent sign art, preserving the sign's layer type.
        if ground>=640 and all(e>>12==2 for e in self.extra[overlay-640][4:]) and all(e>>12 in (7,10) for e in self.extra[ground-640][4:]):
            # Bridge rails over a transparent shore need to retain animated
            # water UNDER the shore, not turn transparent shore pixels black.
            top=[]
            for below,above in zip(self.extra[ground-640][4:],self.extra[overlay-640][4:]):
                a=self.tile_pixels(above);b=self.tile_pixels(below)
                if below>>12==7:
                    lookup={0:0,2:6,3:7,6:3,8:9,9:10,10:11,11:12}
                    b=bytes(lookup[v] for v in b)
                else:assert all(v<8 for v in b),'bridge palette reserves shore colors 0..7'
                top.append(self.tile(bytes(x or y for x,y in zip(a,b)))|(2<<12))
            return self.add_metatile(self.extra[ground-640][:4]+top,self.attrs[overlay-640])
        entries=(self.extra[ground-640][4:] if ground>=640 else
                 list(struct.unpack_from('<8H',self.primary,ground*16))[:4])
        return self.add_metatile(entries+self.extra[overlay-640][4:],
                                 self.attrs[overlay-640])

    def tile_pixels(self, entry):
        data=self.tiles[(entry&1023)*64:((entry&1023)+1)*64]
        return bytes(data[(7-y if entry&2048 else y)*8+(7-x if entry&1024 else x)] for y in range(8) for x in range(8))

    def flatten_ground(self, metatile):
        # Three visual layers (floor, railing, statue) must fit the engine's
        # two tile layers. Bake same-palette floor/rail pixels before adding
        # the statue; retaining only the transparent rail loses the floor.
        entries=self.extra[metatile-640];top=[]
        for below,above in zip(entries[:4],entries[4:]):
            assert below>>12==above>>12,'ground layers need a shared palette'
            pixels=bytes(a or b for a,b in zip(self.tile_pixels(above),self.tile_pixels(below)))
            assert all(pixels),'flattened prop background must be opaque'
            top.append(self.tile(pixels)|(above&0xf000))
        return self.add_metatile(entries[:4]+top,self.attrs[metatile-640])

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
        assert len(self.extra)<384,'door metatile exceeds the 10-bit map index'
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

    def save(self,folder='common'):
        assert len(self.extra)<=384,'metatile budget exceeded'
        write(OUT/folder/"tiles.bin",self.tiles)
        write(OUT/folder/"palettes.bin",self.pal)
        write(OUT/folder/"metatiles_primary.bin",self.primary)
        write(OUT/folder/"attributes_primary.bin",self.attributes)
        write(OUT/folder/"metatiles_secondary.bin",b"".join(struct.pack("<8H",*m) for m in self.extra))
        write(OUT/folder/"attributes_secondary.bin",b"".join(struct.pack("<I",a) for a in self.attrs))

    def compact_maps(self,keep=()):
        """Discard construction-only metatiles before adding another town.

        Composed terrain, door overlays and unstamped atlas cells leave unused
        intermediates. Remap saved outdoor maps together, preserving native IDs
        and the actual 10-bit hardware budget.
        """
        paths=[OUT/name/file for name,_,_,base,_ in NAMES if base=='common'
               for file in ('map.bin','border.bin')]
        used=set(keep)|{v&1023 for path in paths for (v,) in struct.iter_unpack('<H',MAP_WRITES[path])}
        live=sorted(used-{*range(640)})
        remap={old:640+i for i,old in enumerate(live)}
        for path in paths:
            MAP_WRITES[path]=b''.join(struct.pack('<H',(v&~1023)|remap.get(v&1023,v&1023))
                                    for (v,) in struct.iter_unpack('<H',MAP_WRITES[path]))
        self.extra=[self.extra[i-640] for i in live]
        self.attrs=[self.attrs[i-640] for i in live]
        self.meta_ids={(tuple(e),a):640+i for i,(e,a) in enumerate(zip(self.extra,self.attrs))}
        self.doors={remap[i]:v for i,v in self.doors.items() if i in remap}
        self.grass_edges={remap.get(i,i):v for i,v in self.grass_edges.items() if i<640 or i in remap}
        return remap


def house(ts, width, height, door, bank=7, clinic=False, mart=False, gym=False):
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
        # The enamel medallion straddles the red eave, above the door frame.
        # Explicit pixel arcs leave room for a legible band and round button.
        cy=rh-3
        d.polygon([(cx-12,cy-3),(cx+12,cy-3),(cx+12,cy+3),
                   (cx+9,cy+5),(cx-9,cy+5),(cx-12,cy+3)],fill=5)
        d.rectangle((cx-11,cy-3,cx+11,cy+2),fill=3)
        d.line((cx-11,cy-3,cx+11,cy-3),fill=1)
        arcs=[3,5,6,7,7,8,8,8,8,8,8,8,7,7,6,5,3]
        for y,half in enumerate(arcs):
            yy=cy-8+y
            d.line((cx-half,yy+1,cx+half,yy+1),fill=5)
        for y,half in enumerate(arcs):
            yy=cy-8+y
            d.line((cx-half,yy,cx+half,yy),fill=15)
            if 0<y<16:
                inner=min(half-1,arcs[y-1],arcs[y+1])
                d.line((cx-inner,yy,cx+inner,yy),fill=2 if y<8 else 6)
        d.line((cx-5,cy-6,cx-2,cy-6),fill=1)
        d.line((cx-6,cy-5,cx-6,cy-3),fill=1)
        d.line((cx+6,cy-4,cx+6,cy-1),fill=3)
        d.line((cx-7,cy,cx+7,cy),fill=15)
        d.line((cx-4,cy+6,cx+4,cy+6),fill=7)
        d.line((cx-2,cy+7,cx+2,cy+7),fill=8)
        # Five-pixel button: dark bevel, ivory lens, one shaded lower pixel.
        d.rectangle((cx-2,cy-1,cx+2,cy+1),fill=15)
        d.rectangle((cx-1,cy-2,cx+1,cy+2),fill=15)
        d.rectangle((cx-1,cy-1,cx+1,cy+1),fill=6)
        d.point((cx+1,cy+1),fill=7)
    if mart:
        d.rectangle((cx-10,rh,cx+10,rh+9),fill=15)
        d.rectangle((cx-9,rh+1,cx+9,rh+8),fill=2)
        letters=['101111111101101','010101111101101','110101110101101','111010010010010']
        for i,letter in enumerate(letters):
            for y in range(5):
                for x in range(3):
                    if letter[y*3+x]=='1':d.point((cx-7+i*4+x,rh+3+y),fill=6)
    if gym:
        # A framed GYM plate straddles the eave, leaving the animated door clear.
        d.rectangle((cx-14,rh-6,cx+14,rh+6),fill=15)
        d.rectangle((cx-13,rh-5,cx+13,rh+4),fill=8)
        d.rectangle((cx-12,rh-4,cx+12,rh+3),fill=5)
        d.line((cx-12,rh-4,cx+12,rh-4),fill=1)
        letters=['0111010000101101000101110','1000110001010100010000100','1000111011101011000110001']
        for i,letter in enumerate(letters):
            for y in range(5):
                for x in range(5):
                    if letter[y*5+x]=='1':d.point((cx-8+i*6+x,rh-2+y),fill=6)
        for sx in (cx-12,cx+12):d.point((sx,rh+3),fill=13)
    # Pure roof tiles retain their foreground layer. Any tile containing
    # facade / doorway pixels is below walkers standing in front of it.
    pic=ts.picture(im,bank,covered_from=(rh//16)*16)
    pic[-1][door]=ts.door(im.crop((door*16,h-32,door*16+16,h)),bank,pic[-1][door])
    return pic


def signboard(ts):
    colors={8:(224,230,227),9:(167,183,194),10:(118,141,163),11:(55,64,81),
            12:(102,132,151),13:(181,199,203),14:(76,94,114),15:(143,167,186)}
    for i,c in colors.items():ts.color(10,i,c)
    # Continuous side rails join the bevelled cap and lower crossbar.
    # Keep the inset notice face tall; separated horizontal highlights and
    # long empty legs make this small 16px object read as broken slats.
    pixels=[
        '..BBBBBBBBBBBB..',
        '.BEEEEEEEEEEEAB.',
        '.BEHHHHHHHHHEAB.',
        '.BEAAAAAAAAAEAB.',
        '.BEBCCCCCCCCBAB.',
        '.BEBIIIIIIIIBAB.',
        '.BEBIIIIIIIIBAB.',
        '.BEBIKIIKIJIBAB.',
        '.BEBIJIJIIJIBAB.',
        '.BEBIJIJIKJIBAB.',
        '.BEBEEEEEEEEBAB.',
        '.BEBCCCCCCCCBAB.',
        '.BEHHHHHHHHHEAB.',
        '.BEAAAAAAAAAEAB.',
        '.BEBCCCCCCCCBAB.',
        '.BBB........BBB.',
    ]
    ink={'.':0,'H':8,'E':9,'A':10,'B':11,'I':12,'J':13,'C':14,'K':15}
    im=Image.new('P',(16,16))
    im.putdata([ink[p] for row in pixels for p in row])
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
        self.forest_fill=set()

    def rect(self,x,y,w,h,tile,blocked=False):
        assert tile>=640 or tile in NATIVE_METATILES, 'register a retained native metatile before use'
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

    def connection(self,dest,direction,offset=0):
        self.e['connections'].append(dict(direction=direction,offset=offset,map_name=dest))

    def finish_forest(self,ts):
        # Keep the authored forest area and whole-tree cleanup, then join its
        # surviving boundary trees using Pallet Town's even-row canopy grid.
        area={(x+dx,y+dy) for x,y in self.boundary_tree_origins
              if all((self.blocks[y+dy][x+dx]&1023)==mt
                     for dy,row in enumerate(TREE) for dx,mt in enumerate(row))
              for dy,row in enumerate(TREE) for dx in range(len(row))}|self.forest_fill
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

    def save(self,world,offset):
        x_offset,y_offset=offset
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
                wx,wy=x+x_offset,y+y_offset
                block=(world.blocks[wy][wx] if 0<=wx<world.w and 0<=wy<world.h
                       else world.outside[wx,wy])
                border[(y%bh)*bw+x%bw]=block|0xC00
        write(OUT/name/"border.bin",struct.pack(f'<{len(border)}H',*border))
        jwrite(OUT/name/"events.json",self.e)


def finish_outdoors(ts,road,placements,outside_ground):
    """Finish one world grid, including offset north/south connections."""
    min_x=min(x for _,x,_ in placements);min_y=min(y for _,_,y in placements)
    width=max(x+m.w for m,x,_ in placements)-min_x
    height=max(y+m.h for m,_,y in placements)-min_y
    assert all(m.w%2==m.h%2==x%2==y%2==0 for m,x,y in placements)
    world=Map('Johto_Exterior',width,height)
    occupied=set();offsets={}
    for m,x,y in placements:
        ox,oy=x-min_x,y-min_y;offsets[m.name]=(ox,oy)
        for my,row in enumerate(m.blocks):
            world.blocks[oy+my][ox:ox+m.w]=row
            for mx in range(m.w):
                assert (ox+mx,oy+my) not in occupied,'overlapping maps'
                occupied.add((ox+mx,oy+my))
        world.tree_origins.extend((tx+ox,ty+oy) for tx,ty in m.tree_origins)
        world.boundary_tree_origins.extend((tx+ox,ty+oy) for tx,ty in m.boundary_tree_origins)
        world.forest_fill.update((tx+ox,ty+oy) for tx,ty in m.forest_fill)
        world.overlays.update({(tx+ox,ty+oy):value for (tx,ty),value in m.overlays.items()})
    for y in range(-BORDER_PAD-4,world.h+BORDER_PAD+4):
        for x in range(-BORDER_PAD-4,world.w+BORDER_PAD+4):
            if (x,y) in occupied:continue
            ground=outside_ground(x+min_x,y+min_y)
            if 0<=x<world.w and 0<=y<world.h:
                world.blocks[y][x]=ground|0xC00
                if ground==1:world.forest_fill.add((x,y))
            else:world.outside[x,y]=ground
    world.clear_partial_trees()
    world.finish_forest(ts)
    world.finish_terrain(ts,road)
    for m,_,_ in placements:
        ox,oy=offsets[m.name]
        m.blocks=[row[ox:ox+m.w] for row in world.blocks[oy:oy+m.h]]
    return world,offsets


def interior(name,template,dest,index,text,kind="house",upstairs=None,resident='WOMAN_1'):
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
    elif kind!='bedroom':npc(e,resident,8,4,text)
    blocks=bytearray((p/'map.bin').read_bytes())
    if kind=='center':
        # Remove the 2F escalator warp and turn it into a blocked wall.
        e['warps']=e['warps'][:3]
        struct.pack_into('<H',blocks,(6*meta['map_width']+1)*2,0xC00)
    write(OUT/name/'map.bin',blocks)
    write(OUT/name/'border.bin',(p/'border.bin').read_bytes())
    jwrite(OUT/name/'events.json',e)
    NAMES.append((name,meta['map_width'],meta['map_height'],template,False))


def landmark_tiles(ts,kinds=('fence',)):
    """Small existing town fences and public-room furniture."""
    result={}
    for kind in kinds:
        bank=10 if kind=='fence' else 7
        im=Image.new('P',(16,16),0 if kind=='fence' else 9);d=ImageDraw.Draw(im)
        if kind=='fence':
            d.rectangle((0,7,15,10),fill=11);d.line((0,7,15,7),fill=9)
            for x in [2,11]:
                d.rectangle((x,3,x+3,14),fill=11);d.line((x+1,4,x+1,12),fill=8)
                d.line((x+2,5,x+2,13),fill=10)
        elif kind=='pillar':
            d.rectangle((0,0,15,15),fill=11);d.rectangle((2,0,13,15),fill=10)
            d.line((3,0,3,15),fill=8);d.line((5,0,5,15),fill=9)
            d.line((12,0,12,15),fill=11)
        elif kind=='desk':
            d.rectangle((0,2,15,13),fill=11);d.rectangle((1,2,14,10),fill=8)
            d.line((2,3,13,3),fill=6);d.rectangle((4,4,10,8),fill=6)
            d.line((5,5,9,5),fill=13);d.line((1,14,2,15),fill=10);d.line((13,14,14,15),fill=10)
        else:raise ValueError(kind)
        result[kind]=ts.metatile(im,0,0,bank,covered=True)
    return result


def pond(m,ts,x,y,w,h,rocky=False):
    m.rect(x,y,w,h,299,True)
    # coast() names the WATER side, so every shore faces into this pool.
    m.rect(x,y,1,h,coast(ts,'right',rocky),True);m.rect(x+w-1,y,1,h,coast(ts,'left',rocky),True)
    m.rect(x,y,w,1,coast(ts,'down',rocky),True);m.rect(x,y+h-1,w,1,coast(ts,'up',rocky),True)
    for xx,yy,a,b in [(x,y,'right','down'),(x+w-1,y,'left','down'),
                       (x,y+h-1,'right','up'),(x+w-1,y+h-1,'left','up')]:
        m.rect(xx,yy,1,1,coast(ts,a,rocky,corner=b),True)


def northern_maps(ts,road,sign_tile):
    art=landmark_tiles(ts)
    bridge=bridge_materials(ts)
    a=Map('Johto_Route30',20,54);a.forest()
    # The west walking route and east Mr. Pokemon branch meet above the pond.
    a.rect(8,27,4,27,road);a.rect(4,8,4,23,road);a.rect(5,0,4,12,road)
    a.rect(5,27,11,4,road);a.rect(13,7,3,23,road);a.rect(13,6,6,4,road)
    a.rect(5,39,7,4,road);a.stamp(6,37,house(ts,4,3,1))
    a.stamp(14,3,house(ts,4,3,2))
    pond(a,ts,12,35,6,12);pond(a,ts,1,43,5,7)
    for x,y,w,h in [(2,12,3,9),(8,15,3,8),(3,32,4,4),(13,48,4,3)]:a.rect(x,y,w,h,10)
    for x,y in [(10,13),(10,20),(10,32),(16,31),(3,40)]:a.plant_tree(x,y)
    a.rect(2,26,2,2,4);a.rect(16,11,2,2,4)
    for x,y,label in [(7,44,'ROUTE 30\\nNorth: VIOLET CITY'),(12,29,"MR. POKEMON'S HOUSE\\nFollow the eastern path."),(18,6,"MR. POKEMON'S HOUSE")]:
        a.decorate(x,y,sign_tile);sign(a.e,x,y,label)
    warp(a.e,7,39,'Johto_Route30_BerryHouse');warp(a.e,16,5,'Johto_MrPokemonsHouse')
    npc(a.e,'YOUNGSTER',6,25,'Two paths meet here.\\nThe western trail leads north.')
    npc(a.e,'BUG_CATCHER',6,15,'Listen to the leaves!\\nThis path reaches ROUTE 31.')
    a.connection('Johto_CherrygroveCity','down',-10);a.connection('Johto_Route31','up',-20)

    b=Map('Johto_Route31',40,18);b.forest()
    b.rect(0,6,30,3,road);b.rect(25,7,4,11,road);b.rect(26,5,10,3,road)
    pond(b,ts,12,2,9,4)
    b.rect(9,10,12,5,10);b.rect(30,10,7,5,10)
    for x,y in [(6,11),(22,11),(34,7)]:b.plant_tree(x,y)
    b.rect(7,3,2,2,4);b.rect(22,3,2,2,4)
    # Stone escarpment and a clearly closed cave approach for a later batch.
    b.stamp(31,1,cave_entrance(ts))
    for dx,tile in enumerate(bridge['barrier'][0]):b.decorate(33+dx,4,tile)
    for x,y,label in [(7,5,'ROUTE 31\\nWest: VIOLET CITY'),(31,5,'DARK CAVE\\nThis entrance is closed in this map trial.')]:
        b.decorate(x,y,sign_tile);sign(b.e,x,y,label)
    npc(b.e,'FISHER',17,8,'A quiet pond and a little shade.\\nA good place to take a break.')
    npc(b.e,'YOUNGSTER',10,7,'SPROUT TOWER stands beside\\nthe lake in VIOLET CITY.')
    b.connection('Johto_Route30','down',20);b.connection('Johto_VioletCity','left',-18)

    v=Map('Johto_VioletCity',40,36);v.forest()
    v.rect(3,16,34,6,road);v.rect(18,20,5,12,road)
    v.rect(19,24,21,4,road);v.rect(2,13,8,5,road);v.rect(8,28,25,5,road)
    v.rect(27,17,5,11,road);v.rect(23,10,5,8,road)
    pond(v,ts,15,2,16,12,rocky=True);v.rect(18,1,11,11,1)
    # The tower's peninsula has its own shoreline, interrupted only by the bridge.
    for x,side in [(18,'left'),(28,'right')]:
        v.rect(x,2,1,9,coast(ts,side,True),True)
        v.rect(x,2,1,1,coast(ts,side,True,corner='down'),True)
    v.rect(18,11,11,1,coast(ts,'down',True),True)
    for x,side in [(18,'left'),(28,'right')]:
        v.rect(x,11,1,1,coast(ts,side,True,corner='down',outer=True),True)
    v.stamp(20,0,tower_exterior(ts))
    v.stamp(23,11,bridge['deck'][:3],False)
    for y in range(11,14):
        v.decorate(22,y,bridge['rails']['left',y%2==0 or y==13])
        v.decorate(25,y,bridge['rails']['right',y%2==0 or y==13])
    v.rect(22,14,6,2,road);v.stamp(23,14,bridge['stairs'],False)
    for y in range(14,16):
        v.decorate(22,y,bridge['cheeks']['left'][y-14][0])
        v.decorate(25,y,bridge['cheeks']['right'][y-14][0])
    for x,y in [(19,9),(27,9)]:v.rect(x,y,1,1,4)
    v.stamp(8,14,house(ts,4,4,1,9,mart=True))
    v.stamp(16,14,house(ts,6,4,2,6,gym=True))
    v.stamp(29,14,house(ts,5,4,1,6))
    v.stamp(2,13,house(ts,4,3,1,6))
    v.stamp(29,22,house(ts,5,4,2,8,clinic=True))
    v.stamp(20,27,house(ts,4,3,1,6))
    # Quiet western garden, northern grove and southern verge.
    for x,y in [(3,4),(6,5),(9,7),(11,2),(33,4),(35,8),(5,24),(8,24),(11,24),(27,29)]:v.plant_tree(x,y)
    for x,y,w,h in [(4,21,4,1),(12,20,3,1),(25,29,2,2),(32,28,3,1)]:v.rect(x,y,w,h,4)
    for x in range(3,13):v.decorate(x,31,art['fence'])
    for x,y,dest in [(9,17,'Johto_Violet_Mart'),(18,17,'Johto_VioletGym'),
                     (30,17,'Johto_EarlsAcademy'),(3,15,'Johto_Violet_NicknameHouse'),
                     (31,25,'Johto_Violet_PokemonCenter_1F'),(21,29,'Johto_Violet_KylesHouse'),
                     (23,10,'Johto_SproutTower_1F')]:
        warp(v.e,x,y,dest,1 if dest.endswith('_Mart') or 'PokemonCenter' in dest else 0)
    for x,y,label in [(24,20,'VIOLET CITY\\nThe city of nostalgic scents.'),
                      (15,17,'VIOLET GYM\\nFALKNER studies Flying-type POKEMON.'),
                      (27,15,'SPROUT TOWER\\nClimb to the third floor.'),
                      (28,17,"EARL'S POKEMON ACADEMY"),
                      (15,30,'ROUTE 32\\nThe next map batch continues south.'),
                      (3,19,'ROUTE 36\\nThe western route opens later.')]:
        v.decorate(x,y,sign_tile);sign(v.e,x,y,label)
    npc(v.e,'OLD_MAN_1',19,21,'The tower sways gently\\nwith the wind. Take a look inside!')
    npc(v.e,'LASS',28,28,'The bridge is my favorite\\nview of SPROUT TOWER.')
    v.connection('Johto_Route31','right',18)
    return a,b,v,art


def public_room(ts,art,name,kind,dest,index):
    m=Map(name,20 if kind=='tower' else 14,16 if kind=='tower' else 14,art['wood'])
    if kind=='tower':
        floor=int(name[-2]);spec=tower_room(m,ts,art,floor)
        m.e['warps']=spec['warps']
        for x,y in spec['statues']:
            sign(m.e,x,y,'A majestic BELLSPROUT statue.',script='Johto_Statue')
        for person in spec['npcs']:
            x,y=person['x'],person['y']
            sprite={'SAGE':'OLD_MAN_1','GRANNY':'WOMAN_1','TEACHER':'WOMAN_2'}[person['kind']]
            text='We train here with BELLSPROUT.\\nThe stairs wind around the tower.'
            if floor==3 and (x,y)==(10,2):
                text='You reached the top of SPROUT TOWER.\\pThank you for exploring this map batch!'
            elif person['kind']=='TEACHER':text='The central pillar reaches\\nthrough every floor of the tower.'
            elif person['kind']=='GRANNY':text='The BELLSPROUT statues\\nwatch over this old tower.'
            npc(m.e,sprite,x,y,text)
    else:
        for y in range(14):
            for x in range(14):m.rect(x,y,1,1,room_floor(art,x,y))
        m.rect(0,0,14,2,art['wall'],True);m.rect(0,0,1,14,art['wall'],True)
        m.rect(13,0,1,14,art['wall'],True);m.rect(0,13,14,1,art['wall'],True)
        m.stamp(6,12,art['rug'],False)
        m.rect(6,13,1,1,art['exit']);warp(m.e,6,13,dest,index)
    if kind=='gym':
        m.rect(6,3,2,9,art['mat'])
        for x in [3,10]:
            for y in [4,8]:m.rect(x,y,1,2,art['pillar'],True)
        npc(m.e,'COOLTRAINER_M',6,2,'FALKNER: Welcome to VIOLET GYM!\\pExplore the hall for now.\\nGym battles will arrive separately.')
        npc(m.e,'YOUNGSTER',9,7,'Flying POKEMON see the whole\\ncity from above.')
    elif kind=='school':
        for y in [4,7]:
            for x in [3,8]:m.rect(x,y,2,1,art['desk'],True)
        npc(m.e,'GENTLEMAN',6,2,'EARL: Welcome, welcome!\\nThere is always more to learn.')
        npc(m.e,'YOUNGSTER',4,5,'A POKEMON and its trainer\\nlearn together.')
    write(OUT/name/'map.bin',b''.join(struct.pack('<H',v)for row in m.blocks for v in row))
    write(OUT/name/'border.bin',struct.pack('<4H',*[art['void']|0xC00]*4))
    jwrite(OUT/name/'events.json',m.e)
    BORDER_SIZES[name]=(2,2);NAMES.append((name,m.w,m.h,'rooms',False))


def azalea_town(ts,road,sign_tile):
    """Crystal's landmark positions with room for complete Gen3 forest roots."""
    m=Map('Johto_AzaleaTown',40,22);m.forest()
    # Two-row Pallet forest joins behind the roofs; the taller Gen3 trees
    # also need a complete southern belt beyond Crystal's 18-row clearing.
    m.forest_fill.update((x,y) for x in range(m.w) for y in (0,1,18,19,20,21))
    art=azalea_outdoor_props(ts)
    # Keep the town's long east/west clearing and short paths to its houses.
    m.rect(3,9,34,3,road)
    m.rect(8,5,3,5,road);m.rect(14,9,3,5,road)
    m.rect(20,5,3,10,road);m.rect(9,12,3,5,road)
    m.rect(29,8,5,4,road);m.rect(6,15,20,2,road)
    for x,y in [(4,2),(12,2),(16,2),(24,2),(27,2),(34,2),(36,4),
                (24,6),(27,6),(3,14),(15,15),(18,15),(24,15),(28,14),(32,15),(36,13)]:
        m.plant_tree(x,y)
    # Door coordinates match the original town; reuse the accepted facades.
    m.stamp(13,6,house(ts,5,4,2,8,clinic=True))
    m.stamp(20,11,town_house(ts,3,1,'kiln'))
    m.stamp(20,2,house(ts,4,4,1,9,mart=True))
    m.stamp(7,2,town_house(ts,4,2,'kurt'))
    m.stamp(8,12,house(ts,6,4,2,6,gym=True))
    m.stamp(2,8,town_house(ts,3,1,'gate'))
    m.stamp(30,6,art['well'])
    m.rect(31,7,1,1,art['well_entry'])
    m.rect(31,8,1,1,art['well'][2][1])
    for dy,row in enumerate(art['apricorn']):
        m.decorate(6,3+dy,row[0])
    for x,y,w,h in [(11,6,2,1),(18,5,1,2),(25,12,2,1),(6,14,1,2),(34,11,2,1)]:m.rect(x,y,w,h,4)
    doors=[(15,9,'PokemonCenter_1F'),(21,13,'CharcoalKiln'),(21,5,'Mart'),
           (9,5,'KurtsHouse'),(10,15,'Gym'),(31,7,'SlowpokeWell_B1F'),(3,10,'IlexGate')]
    for x,y,suffix in doors:
        warp(m.e,x,y,'Johto_Azalea_'+suffix,1 if suffix in ('PokemonCenter_1F','Mart') else 0)
    for x,y,label in [
        (17,11,'AZALEA TOWN\\nLiving happily with POKEMON.'),
        (7,5,"KURT'S HOUSE\\nAPRICORN POKE BALL craftsman."),
        (7,15,'AZALEA GYM\\nLEADER: BUGSY'),
        (29,8,'SLOWPOKE WELL\\nThe town treasures its SLOWPOKE.'),
        (24,13,'CHARCOAL KILN'),
        (6,10,'ILEX FOREST GATE'),
        (36,9,'ROUTE 33\\nRoutes open in a later batch.')]:
        if (x,y)!=(7,5):m.decorate(x,y,sign_tile)
        sign(m.e,x,y,label)
    sign(m.e,6,4,'A WHITE APRICORN tree.\\nKURT makes POKE BALLS from these.')
    npc(m.e,'OLD_MAN_1',22,9,'SLOWPOKE are cherished here.\\nTheir yawns are said to bring rain.')
    npc(m.e,'WOMAN_1',15,13,'KURT lives in the house\\nby the APRICORN tree.')
    npc(m.e,'YOUNGSTER',8,10,'BUGSY studies Bug-type POKEMON.\\nThe GYM is south of here.')
    for x,y in [(18,10),(28,10),(17,17)]:npc(m.e,'SLOWPOKE',x,y,'SLOWPOKE: ...Yawn?')
    # Azalea is a clearing in woodland, with groves separating the northern
    # buildings and wrapping around the south, as in the original town.
    forest_ground={1,*[mt for row in TREE for mt in row]}
    for x,y,w,h in [(2,2,4,6),(12,2,8,4),(24,2,6,7),(34,2,4,7),
                    (2,13,4,9),(26,13,12,9)]:
        m.forest_fill.update((xx,yy) for yy in range(y,y+h) for xx in range(x,x+w)
                             if m.blocks[yy][xx]&1023 in forest_ground)
    world,offsets=finish_outdoors(ts,road,[(m,0,0)],lambda x,y:1)
    m.save(world,offsets[m.name])
    return m


def save_authored_room(m,art,base='azalea_rooms'):
    write(OUT/m.name/'map.bin',b''.join(struct.pack('<H',v)for row in m.blocks for v in row))
    write(OUT/m.name/'border.bin',struct.pack('<4H',*[art['void']|0xC00]*4))
    jwrite(OUT/m.name/'events.json',m.e)
    BORDER_SIZES[m.name]=(2,2);NAMES.append((m.name,m.w,m.h,base,False))


def violet_gym(ts,town):
    """Crystal's staggered bird-training walkway, with native-scale fixtures."""
    art=home_materials(ts);art.update(azalea_room_props(ts))
    spec=json.loads((OUT/'source_maps/violet-gym-crystal.json').read_text())
    grid=spec['collision'];m=Map('Johto_VioletGym',10,16,art['void'])
    stone_spots={(x,y) for y,xs in [(2,(2,3,6,7)),(12,(0,1,8,9)),(14,(0,1,8,9))] for x in xs}
    fixture_floor=stone_spots|{(x,y) for x in (3,6) for y in (12,13)}
    # A blocked ornament stands ON the platform. Its collision must not make
    # the surrounding floor generate a pit rim around the object's footprint.
    def has_floor(x,y):
        return 0<=x<10 and 0<=y<16 and (grid[y][x]!='WALL' or (x,y) in fixture_floor)
    # Gray cedar and blue trim distinguish the flying gym from the old tower.
    for i,c in {2:(105,114,119),3:(159,166,163),4:(185,190,181),
                5:(136,145,145),6:(220,222,202),7:(211,220,216),
                8:(178,193,195),9:(99,129,155)}.items():ts.color(5,i,c)
    for y,row in enumerate(grid):
        for x,c in enumerate(row):
            m.rect(x,y,1,1,art['void'] if c=='WALL' else room_floor(art,x,y),c=='WALL')
    for x in range(10):m.rect(x,0,1,1,art['wall'],True)
    # A continuous blue edge follows the playable platform, including the
    # bends. It belongs to the floor so the visible edge matches collision.
    for y in range(1,16):
        for x in range(10):
            if not has_floor(x,y):continue
            floor=room_floor(art,x,y)
            edge=Image.new('P',(16,16));d=ImageDraw.Draw(edge)
            for dx,dy,box,light in [(-1,0,(0,0,1,15),(1,0,1,15)),
                                    (1,0,(14,0,15,15),(14,0,14,15)),
                                    (0,1,(0,14,15,15),(0,14,15,14))]:
                if not has_floor(x+dx,y+dy):d.rectangle(box,fill=1);d.line(light,fill=9)
            overlay=ts.metatile(edge,0,0,5,covered=True)
            m.rect(x,y,1,1,ts.on_ground(overlay,floor),grid[y][x]=='WALL')
    # Crystal marks these blocked cells with paired carved stone posts.
    # Preserve their relief, giving the cap, front and right side distinct
    # stone shades instead of turning the pair into a glass-like railing.
    for i,c in enumerate([(0,0,0),(56,62,70),(76,84,94),(112,125,138),
                          (158,171,181),(198,210,210),(235,236,217),(132,147,159)]):
        ts.color(7,i,c)
    post=Image.new('P',(16,16));d=ImageDraw.Draw(post)
    # One chamfered silhouette: a lit cap, a broad carved face and a shaded
    # right side. No rectangular inset frame or bright bottom picture rail.
    d.polygon([(2,12),(13,12),(14,14),(13,15),(3,15),(1,14)],fill=2)
    d.polygon([(2,3),(13,3),(14,5),(14,12),(12,14),(2,14),(1,12),(1,5)],fill=4)
    d.polygon([(12,4),(14,4),(14,12),(12,14)],fill=3)
    d.line((2,5,2,11),fill=5)
    d.polygon([(3,0),(11,0),(14,2),(14,4),(2,4),(1,3),(1,2)],fill=5)
    d.line((3,0,11,0),fill=6);d.line((2,1,2,3),fill=6)
    d.line((13,2,13,3),fill=4)
    source=Image.open(ROOT/'docs/references/johto/violet-gym-crystal-layout.png').convert('L')
    relief=source.crop((35,34,45,43))
    grays=sorted(set(relief.tobytes()));inks=dict(zip(grays,(2,3,4,6)))
    for py in range(relief.height):
        for px in range(relief.width):post.putpixel((px+3,py+4),inks[relief.getpixel((px,py))])
    d.line((3,14,11,14),fill=7)
    stone=ts.metatile(post,0,0,7,covered=True)
    for x,y in sorted(stone_spots):m.rect(x,y,1,1,ts.on_ground(stone,room_floor(art,x,y)),True)
    for x in (3,6):
        # Place statues over opaque lobby boards, not the empty platform edge.
        for y in (12,13):m.rect(x,y,1,1,room_floor(art,x,y))
        room_prop(m,ts,x,12,art['gym_statue'])
        sign(m.e,x,13,'VIOLET GYM\\nLEADER: FALKNER',script='Johto_Statue')
    for dx in range(2):
        m.rect(4+dx,15,1,1,art['exits'][dx]);warp(m.e,4+dx,15,town,1)
    npc(m.e,'COOLTRAINER_M',5,1,'FALKNER: Welcome to VIOLET GYM!\\pFollow the training walkway.\\nGym battles will arrive separately.')
    npc(m.e,'YOUNGSTER',7,6,'Flying POKEMON see the whole\\ncity from above.')
    m.e['objects'][-1]['movement_type']='MOVEMENT_TYPE_FACE_LEFT'
    npc(m.e,'YOUNGSTER',2,10,'Steady steps and good balance!')
    m.e['objects'][-1]['movement_type']='MOVEMENT_TYPE_FACE_RIGHT'
    npc(m.e,'GYM_GUY',7,13,'Yo! FALKNER waits at the back.\\nFollow the turns in the platform.')
    save_authored_room(m,art,'violet_gym')


def azalea_rooms(ts,town):
    art=home_materials(ts);art.update(azalea_room_props(ts))
    source=json.loads((OUT/'source_maps/azalea-crystal.json').read_text())
    def home(suffix,w,h):
        m=Map('Johto_Azalea_'+suffix,w,h)
        for y in range(h):
            for x in range(w):
                floor=art['gate_floor'][y%2][x%2] if suffix=='IlexGate' else room_floor(art,x,y)
                m.rect(x,y,1,1,floor)
        for x in range(w):m.rect(x,0,1,1,art['wall'],True)
        return m
    def prop(m,x,y,key):room_prop(m,ts,x,y,art[key])
    def exit_pair(m,x,y,index):
        for dx in range(2):
            m.rect(x+dx,y,1,1,art['exits'][dx]);warp(m.e,x+dx,y,town,index)
    # The original 16x8 room separates living space from the workbench.
    m=home('KurtsHouse',16,8)
    for x in (2,3,5,10,11):prop(m,x,0,'shelf')
    prop(m,4,0,'forest_shrine');prop(m,6,1,'radio')
    prop(m,12,1,'bench');prop(m,7,3,'table')
    m.stamp(12,3,art['bench_side'])
    m.stamp(8,0,art['oak_photo'])
    exit_pair(m,3,7,3)
    npc(m.e,'OLD_MAN_1',14,3,'KURT: Each APRICORN needs care.\\pMy tools shape its shell\\ninto a POKE BALL.')
    npc(m.e,'LITTLE_GIRL',5,3,'Grandpa makes POKE BALLS\\nby hand, one at a time.')
    npc(m.e,'SLOWPOKE',6,3,'SLOWPOKE is keeping KURT company.')
    for x in (8,9):sign(m.e,x,0,'A photo of a young PROF. OAK.',script='Johto_Photo')
    sign(m.e,4,1,"A small statue of\\nthe forest's protector.",script='Johto_Statue')
    sign(m.e,6,1,'A small radio plays quietly.',script='Johto_Radio')
    sign(m.e,13,2,'APRICORNS, a small mallet,\\nand a freshly polished POKE BALL.',script='Johto_Workbench')
    save_authored_room(m,art)
    m=home('CharcoalKiln',8,8)
    prop(m,1,0,'shelf');prop(m,5,0,'furnace');prop(m,6,5,'logs')
    prop(m,3,4,'table');exit_pair(m,2,7,1)
    npc(m.e,'BLACK_BELT',2,3,'We make CHARCOAL from wood\\ncollected in ILEX FOREST.')
    npc(m.e,'YOUNGSTER',5,3,'Our FARFETCH\'D helps us\\nfind suitable branches in the forest.')
    save_authored_room(m,art)
    # Preserve Crystal's narrow tree-ring routes instead of inventing a hall.
    m=Map('Johto_Azalea_Gym',10,16)
    spec=source['rooms']['AzaleaGym']
    for y,row in enumerate(spec['collision']):
        for x,cell in enumerate(row):
            floor=art['gym_floor'][y%2][x%2]
            prop_cell=(x in (4,5) and y in (5,6)) or (x in (3,6) and y in (12,13))
            # A statue/tree already has transparent foreground pixels. Keep
            # its original floor instead of layering it over another shrub.
            tile=ts.on_ground(art['shrub'],floor) if cell=='#' and not prop_cell else floor
            m.rect(x,y,1,1,tile,cell=='#')
    prop(m,4,5,'gym_tree')
    for x in (3,6):
        prop(m,x,12,'gym_statue')
        sign(m.e,x,13,'AZALEA GYM\\nLEADER: BUGSY\\pThe Walking Bug POKEMON\\nEncyclopedia',script='Johto_Statue')
    for x in (4,5):
        m.rect(x,15,1,1,art[f'gym_exit_{x-4}']);warp(m.e,x,15,town,4)
    npc(m.e,'BUG_CATCHER',5,7,'BUGSY: I study Bug-type POKEMON!\\pLook around the GYM.\\nBattles will arrive in a later update.')
    npc(m.e,'BUG_CATCHER',5,3,'Bugs hide among the trees.\\nWalk around the ring to reach BUGSY.')
    npc(m.e,'BUG_CATCHER',8,8,'Small POKEMON can be strong, too!')
    npc(m.e,'BUG_CATCHER',0,2,'There is always more to learn\\nabout Bug-type POKEMON.')
    npc(m.e,'LITTLE_GIRL',4,10,'We train together!')
    npc(m.e,'LITTLE_GIRL',5,10,'Try the paths on either side.')
    npc(m.e,'GYM_GUY',7,13,'Yo! BUGSY is at the center.\\nFollow the gaps between the trees.')
    save_authored_room(m,art)
    # A small resting gate previews the western forest boundary without a
    # dangling warp into maps that are outside this review batch.
    m=home('IlexGate',10,8)
    prop(m,1,0,'shelf');prop(m,6,1,'table')
    exit_pair(m,4,7,6)
    npc(m.e,'POLICEMAN',6,3,'This gate leads to ILEX FOREST.\\pThe forest opens\\nin a later map batch.')
    npc(m.e,'WOMAN_1',2,4,'People say the forest\\nhas a guardian spirit.')
    save_authored_room(m,art)


def slowpoke_well(ts,town):
    """Original B1F paths, surfaced with native Gen3 cave tiles."""
    source=json.loads((OUT/'source_maps/azalea-crystal.json').read_text())['rooms']['SlowpokeWellB1F']
    grid=source['collision'];m=Map('Johto_Azalea_SlowpokeWell_B1F',20,18)
    # Crystal's blank exterior has FLOOR collision. It is the solid rock
    # mass around the excavation, not another walkable room or a black pit.
    # Only flood from the map edge; preserve the enclosed B2F island.
    outside={(x,y) for y in range(18) for x in range(20)
             if (x in (0,19) or y in (0,17)) and grid[y][x]=='FLOOR'}
    pending=list(outside)
    while pending:
        x,y=pending.pop()
        for nx,ny in ((x-1,y),(x+1,y),(x,y-1),(x,y+1)):
            if 0<=nx<20 and 0<=ny<18 and grid[ny][nx]=='FLOOR' and (nx,ny) not in outside:
                outside.add((nx,ny));pending.append((nx,ny))
    def cell(x,y):
        if x<0 or y<0 or x>=20 or y>=18:return 'VOID'
        if (x,y) in outside:return 'ROCK'
        return grid[y][x]
    art=cave_materials(ts,[[cell(x,y) for x in range(20)] for y in range(18)])
    for y in range(18):
        for x in range(20):
            c=cell(x,y)
            m.rect(x,y,1,1,art['blocks'][y][x],c not in ('FLOOR','LADDER'))
    m.blocks[15][17]=art['ladder']
    warp(m.e,17,15,town,5)
    # B2F needs Surf/Strength and is outside this map batch: seal its ladder
    # with a visible boulder rather than leave a nonfunctional staircase.
    m.blocks[11][7]=art['boulder']|0xC00
    npc(m.e,'SLOWPOKE',7,4,'A SLOWPOKE rests beside\\nthe cool cave wall.')
    npc(m.e,'SLOWPOKE',6,2,'SLOWPOKE: ...Yawn?')
    npc(m.e,'OLD_MAN_1',16,14,'These SLOWPOKE are safe.\\nThe lower pool is beyond those rocks.')
    save_authored_room(m,art,'well')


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
    c.rect(19,0,2,7,road);c.decorate(18,1,sign_tile)
    sign(c.e,18,1,'ROUTE 30\\nNorth: VIOLET CITY')
    npc(c.e,'OLD_MAN_1',34,8,'Welcome to CHERRYGROVE!\\pThe red roof is a POKéMON CENTER.\\nThe blue roof is our shop.')
    npc(c.e,'LASS',10,8,'Listen to the waves…\\nI love this little seaside city.')
    c.connection('Johto_Route29','right')
    c.connection('Johto_Route30','up',10)
    a,b,v,art=northern_maps(ts,road,sign_tile)
    def outside_ground(x,y):
        # Continue Cherrygrove's open western / southern sea and its shore;
        # do not replace water at the map rectangle with a forest wall.
        if x<0 and y>=2:return south_shore if y==2 else 299
        if y>=c.h and x<=29:return left_shore if x==29 else 299
        return 1
    placements=[(c,0,0),(r,40,0),(n,100,0),(a,10,-54),(b,-10,-72),(v,-50,-90)]
    world,offsets=finish_outdoors(ts,road,placements,outside_ground)
    for m in [n,r,c,a,b,v]:m.save(world,offsets[m.name])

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
    interior('Johto_Route30_BerryHouse','PalletTown_RivalsHouse',a.name,0,
             'Berries grow along these paths.\\nTake a rest before the northern trail.',resident='OLD_MAN_1')
    interior('Johto_MrPokemonsHouse','PalletTown_RivalsHouse',a.name,1,
             'MR. POKEMON: Welcome!\\nThere is so much to discover in JOHTO.',resident='GENTLEMAN')
    interior('Johto_Violet_Mart','ViridianCity_Mart',v.name,0,
             'Welcome to VIOLET CITY!\\nThe clerk has supplies for your trip.',kind='mart')
    interior('Johto_Violet_PokemonCenter_1F','ViridianCity_PokemonCenter_1F',v.name,4,
             'The nurse will help your POKEMON\\nrest after the long walk.',kind='center')
    for name,index,text in [('Johto_Violet_NicknameHouse',3,'A nickname can tell a story.\\nWhat would you call your partner?'),
                            ('Johto_Violet_KylesHouse',5,'Every POKEMON has its own strengths.\\nEven a little BELLSPROUT!')]:
        interior(name,'PalletTown_RivalsHouse',v.name,index,text)
    room_ts=Tileset()
    room_art=landmark_tiles(room_ts,('pillar','desk'))
    room_art.update(room_materials(room_ts))
    gym_ts=Tileset()
    violet_gym(gym_ts,v.name)
    public_room(room_ts,room_art,'Johto_EarlsAcademy','school',v.name,2)
    room_art['tower']=tower_materials(room_ts)
    for floor in range(1,4):
        public_room(room_ts,room_art,f'Johto_SproutTower_{floor}F','tower',v.name,6)
    remap=ts.compact_maps((road,sign_tile))
    road=remap.get(road,road);sign_tile=remap.get(sign_tile,sign_tile)
    azalea=azalea_town(ts,road,sign_tile)
    interior('Johto_Azalea_PokemonCenter_1F','ViridianCity_PokemonCenter_1F',azalea.name,0,
             'SLOWPOKE are part of life\\nhere in AZALEA.',kind='center')
    interior('Johto_Azalea_Mart','ViridianCity_Mart',azalea.name,2,
             'Stock up before exploring\\nILEX FOREST.',kind='mart')
    azalea_ts=Tileset()
    azalea_rooms(azalea_ts,azalea.name)
    well_ts=Tileset()
    slowpoke_well(well_ts,azalea.name)
    ts.save()
    room_ts.save('rooms')
    azalea_ts.save('azalea_rooms')
    gym_ts.save('violet_gym')
    well_ts.save('well')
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
        authored=base in ('common','rooms','azalea_rooms','violet_gym','well')
        root='johto/'+base if authored else 'maps/'+base
        meta = {} if authored else json.loads((SRC/base/'meta.json').read_text())
        primary = 'gTileset_General' if authored else meta['primary_tileset']
        secondary = ('gTileset_Johto' if base=='common' else 'gTileset_JohtoRooms') if authored else meta['secondary_tileset']
        rows.extend(['    MapFiles {',f'        name: "{name}", width: {w}, height: {h},',
          f'        border_width: {BORDER_SIZES[name][0] if authored else meta["border_width"]},',
          f'        border_height: {BORDER_SIZES[name][1] if authored else meta["border_height"]},',
          *[f'        {key}: include_bytes!("../../../assets/{root}/{key}.bin"),'for key in ['tiles','palettes','metatiles_primary','metatiles_secondary','attributes_primary','attributes_secondary']],
          f'        map: include_bytes!("../../../assets/johto/{name}/map.bin"),',
          f'        border: include_bytes!("../../../assets/johto/{name}/border.bin"),',
          f'        events: include_str!("../../../assets/johto/{name}/events.json"),',
          f'        show_map_name: {str(outdoor).lower()},',
          f'        primary_tileset: "{primary}", secondary_tileset: "{secondary}",',
          '    },'])
    rows.append('];')
    write(ROOT/'crates/firered-data/src/johto_maps_gen.rs','\n'.join(rows)+'\n')
    for path,data in MAP_WRITES.items():write_asset(path,data)
    print(f'{len(NAMES)} maps; outdoor: {len(ts.tiles)//64} tiles / {len(ts.extra)} metatiles; rooms: {len(room_ts.tiles)//64} tiles / {len(room_ts.extra)} metatiles')
    print(f'Azalea rooms: {len(azalea_ts.tiles)//64} tiles / {len(azalea_ts.extra)} metatiles')


if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('--check',action='store_true')
    CHECK=parser.parse_args().check
    build()
