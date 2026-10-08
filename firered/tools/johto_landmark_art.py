"""Editable, tile-sized pixel art based on the approved Johto landmark board.

No runtime overlay images: every surface is exported through the native
8px indexed tiles / 16px metatiles, including the foreground column caps.
"""
from PIL import Image, ImageDraw
from pathlib import Path
import struct


def palette(ts, bank, colors):
    for i, rgb in enumerate(colors):
        ts.color(bank, i, rgb)


def timber(d, box, dark=11, mid=10, light=9):
    x,y,r,b=box
    d.rectangle(box,fill=dark)
    d.rectangle((x+1,y,r-1,b),fill=mid)
    d.line((x+2,y,x+2,b),fill=light)
    for yy in range(y+4,b-2,11):
        d.line((x+4,yy,x+4,min(yy+4,b)),fill=dark)


def tower_exterior(ts):
    # Indigo tiles, warm plaster, worn timber, blue glass, charcoal outline.
    colors=[(0,0,0),(190,198,225),(133,146,186),(89,105,150),
            (59,72,115),(38,44,75),(247,231,173),(210,190,135),
            (172,145,91),(171,128,66),(121,84,44),(70,49,33),
            (158,216,233),(83,154,195),(45,94,128),(31,38,49)]
    palette(ts,6,colors)
    im=Image.new('P',(112,128));d=ImageDraw.Draw(im)
    # Timber-framed storeys, visible beneath each overlapping roof.
    for x,y,r,b in [(29,27,81,51),(22,55,88,83),(15,86,95,125)]:
        d.rectangle((x,y,r,b),fill=11)
        d.rectangle((x+3,y+3,r-3,b-4),fill=6)
        d.rectangle((x+4,y+5,r-4,y+8),fill=7)
        for xx in [x+1,(x+r)//2-1,r-3]:timber(d,(xx,y,xx+3,b))
        d.line((x+2,b-2,r-2,b-2),fill=9)
    # Four short rows of individual barrel tiles per eave: never long stripes.
    for left,top,right,bottom in [(26,5,84,30),(14,32,96,61),(3,66,107,98)]:
        ridge_l,ridge_r=left+13,right-13
        outline=[(left,bottom-5),(left+5,bottom-7),(ridge_l,top+5),
                 (ridge_l+1,top),(ridge_r-1,top),(ridge_r,top+5),
                 (right-5,bottom-7),(right,bottom-5),(right,bottom),(left,bottom)]
        d.polygon(outline,fill=15)
        d.polygon([(left+3,bottom-6),(ridge_l+2,top+5),(ridge_r-2,top+5),
                   (right-3,bottom-6)],fill=4)
        mask=Image.new('1',im.size);md=ImageDraw.Draw(mask)
        md.polygon([(left+4,bottom-7),(ridge_l+2,top+6),(ridge_r-2,top+6),
                    (right-4,bottom-7)],fill=1)
        for yy in range(top+6,bottom-6,5):
            for xx in range(left+3,right-2,6):
                for dx,dy,c in [(0,0,5),(1,0,2),(2,0,1),(3,0,2),(4,0,3),
                                (1,1,2),(2,1,2),(3,1,3),(4,1,3),
                                (1,2,3),(2,2,3),(3,2,3),(4,2,4),
                                (1,3,2),(2,3,2),(3,3,4),(4,3,4)]:
                    px,py=xx+dx,yy+dy
                    if mask.getpixel((px,py)):im.putpixel((px,py),c)
        d.line((left+2,bottom-5,right-2,bottom-5),fill=1)
        d.line((left+1,bottom-4,right-1,bottom-4),fill=3)
        d.rectangle((left+1,bottom-3,right-1,bottom-1),fill=5)
        for xx in range(left+5,right-3,6):d.point((xx,bottom-2),fill=4)
        for xx in [left,right]:
            d.line((xx,bottom-8,xx,bottom-4),fill=4)
            d.point((xx,bottom-9),fill=1)
        d.line((ridge_l+1,top+2,ridge_r-1,top+2),fill=1)
        d.line((ridge_l+1,top+3,ridge_r-1,top+3),fill=3)
    # Small ridge finial.
    d.rectangle((53,0,57,7),fill=15);d.rectangle((54,1,56,6),fill=2)
    d.line((54,1,54,5),fill=1)
    # Recessed lattice windows in the lower storey.
    for x in [23,75]:
        d.rectangle((x-2,103,x+14,120),fill=8)
        d.rectangle((x,105,x+12,118),fill=15)
        for xx in range(x+2,x+12,3):
            d.line((xx,106,xx,117),fill=9);d.line((xx+1,106,xx+1,117),fill=7)
        d.line((x-1,120,x+13,120),fill=6)
    # Door is one native 16x32 hinged animation cell, centered on tile 3.
    x=50
    d.rectangle((x,105,x+13,126),fill=15);d.rectangle((x+1,106,x+12,125),fill=9)
    d.rectangle((x+3,108,x+10,124),fill=10)
    d.rectangle((x+3,109,x+10,114),fill=14);d.rectangle((x+4,110,x+9,112),fill=13)
    d.line((x+5,110,x+8,110),fill=12)
    d.line((x+3,116,x+10,116),fill=11);d.point((x+3,120),fill=6)
    d.rectangle((15,126,95,127),fill=8);d.line((16,126,94,126),fill=7)
    pic=ts.picture(im,6,covered_from=96)
    pic[-1][3]=ts.door(im.crop((48,96,64,128)),6,pic[-1][3])
    return pic


def cave_entrance(ts):
    colors=[(0,0,0),(54,49,44),(83,72,62),(113,96,77),(144,124,99),
            (176,154,121),(203,183,147),(20,28,31),(35,40,40),(97,85,68),
            (53,112,77),(96,163,82),(153,198,88),(110,199,164),
            (222,230,211),(179,200,190)]
    palette(ts,3,colors)
    im=Image.new('P',(112,64));d=ImageDraw.Draw(im)
    silhouette=[(0,32),(7,22),(14,21),(19,10),(35,8),(43,1),(67,1),(75,7),
                (90,9),(96,21),(104,23),(111,37),(110,55),(101,62),(12,63),(2,56)]
    d.polygon(silhouette,fill=1)
    facets=[([(3,32),(12,23),(25,26),(29,39),(19,47),(4,44)],4),
            ([(4,45),(18,47),(20,61),(10,61),(3,55)],3),
            ([(15,22),(21,12),(34,10),(42,20),(36,33),(26,27)],5),
            ([(21,46),(29,39),(37,41),(38,58),(22,62)],4),
            ([(27,28),(36,33),(41,29),(45,20),(42,20),(37,30)],3),
            ([(36,9),(45,3),(64,3),(70,13),(59,24),(43,20)],4),
            ([(43,21),(58,25),(51,33),(37,41),(36,33)],5),
            ([(65,4),(75,9),(87,11),(89,22),(77,29),(68,20)],5),
            ([(61,25),(69,21),(77,30),(73,40),(66,35),(53,33)],4),
            ([(90,24),(99,25),(108,37),(98,43),(85,37),(78,30)],4),
            ([(78,31),(85,38),(84,53),(76,60),(71,44)],3),
            ([(86,39),(97,45),(98,61),(86,61),(80,55)],5),
            ([(100,44),(109,39),(108,54),(101,61)],3)]
    # Use the original General rock's clustered grain within the new facets.
    source=Path(__file__).resolve().parents[1]/'assets/maps/PalletTown'
    native=(source/'tiles.bin').read_bytes(); entries=struct.unpack_from('<8H',(source/'metatiles_primary.bin').read_bytes(),113*16)
    native_pal=(source/'palettes.bin').read_bytes();grain=[]
    for y in range(16):
        for x in range(16):
            q=(y//8)*2+x//8;e=entries[4+q]
            xx=7-x%8 if e&1024 else x%8;yy=7-y%8 if e&2048 else y%8
            ink=native[(e&1023)*64+yy*8+xx]
            rgb=native_pal[((e>>12)*16+ink)*4:((e>>12)*16+ink)*4+3]
            grain.append(sum(rgb)//3)
    lo,hi=min(grain),max(grain)
    for facet,(poly,c) in enumerate(facets):
        d.polygon(poly,fill=c)
        mask=Image.new('1',im.size);md=ImageDraw.Draw(mask);md.polygon(poly,fill=1);md.line(poly+[poly[0]],fill=0,width=2)
        for y in range(min(p[1] for p in poly),max(p[1] for p in poly)+1):
            for x in range(min(p[0] for p in poly),max(p[0] for p in poly)+1):
                if mask.getpixel((x,y)):
                    value=grain[((y+facet*3)%16)*16+(x+facet*7)%16]
                    offset=-1 if value<lo+(hi-lo)//3 else 1 if value>lo+(hi-lo)*4//5 else 0
                    im.putpixel((x,y),max(2,min(6,c+offset)))
        a,b=poly[0],poly[1];d.line((a,b),fill=min(6,c+1))
    # Fractures follow faces; short clustered highlights do not tile as pebbles.
    for x,y in [(9,33),(24,17),(47,9),(75,15),(96,31),(89,47),(28,50)]:
        d.line((x,y,x+2,y+5),fill=3);d.point((x+3,y+5),fill=2)
        d.line((x+4,y-1,x+7,y-2),fill=6)
    # Short mineral bands and split facets give the large rock masses scale.
    for x,y in [(7,38),(22,22),(29,16),(46,14),(57,7),(77,20),(91,30),(93,50),(26,55)]:
        d.line((x,y,x+5,y-2),fill=4);d.line((x+1,y+1,x+5,y-1),fill=3)
        d.point((x,y-1),fill=5);d.line((x+5,y+3,x+7,y+4),fill=2)
    # Outer arch, inner shadow and the gravel disappearing into darkness.
    d.polygon([(35,62),(35,43),(39,34),(48,26),(61,26),(71,33),(77,44),(77,62)],fill=2)
    d.polygon([(40,62),(40,44),(44,36),(51,31),(59,31),(67,36),(72,45),(72,62)],fill=7)
    d.polygon([(40,62),(40,48),(43,42),(44,54),(49,58),(66,58),(70,52),(72,47),(72,62)],fill=8)
    d.polygon([(40,62),(48,58),(65,58),(73,62)],fill=9)
    for x,y in [(46,60),(51,59),(60,60),(66,61),(55,62)]:d.line((x,y,x+2,y),fill=3)
    # Moss shelves interrupt the outer silhouette without covering the arch.
    for x,y,w in [(18,10,18),(42,2,24),(77,10,12),(4,31,12),(89,39,17)]:
        for xx in range(x,x+w):
            yy=y+(xx%5==0)
            d.line((xx,yy,xx,yy+3+(xx%7==1)),fill=10)
            d.line((xx,yy,xx,yy+1),fill=11)
            if xx%3==0:d.point((xx,yy),fill=12)
    return ts.picture(im,3,covered_from=0)


def bridge_materials(ts):
    # The first eight colors exactly match soft shore foregrounds. This lets
    # rails and shore share a foreground above animated water at both ends.
    colors=[(0,0,0),(74,123,205),(106,164,230),(213,235,222),(231,219,174),
            (199,184,139),(110,199,164),(79,174,147),(241,215,155),
            (200,166,105),(162,123,69),(118,84,45),(71,53,35),
            (194,204,212),(128,146,164),(66,80,101)]
    palette(ts,2,colors)
    deck=Image.new('P',(32,16),10);d=ImageDraw.Draw(deck)
    for y in [0,8]:
        d.line((0,y,31,y),fill=12);d.line((0,y+1,31,y+1),fill=9)
        d.line((0,y+7,31,y+7),fill=11)
        for x in [2,29]:d.point((x,y+3),fill=12)
    d.line((8,4,17,4),fill=11);d.line((19,12,26,12),fill=9)
    rails={}
    for side in ['left','right']:
        for post in [False,True]:
            im=Image.new('P',(16,16));d=ImageDraw.Draw(im)
            d.rectangle((10,0,14,15),fill=12)
            d.line((10,0,10,15),fill=9);d.line((11,0,11,15),fill=10)
            if post:
                d.rectangle((8,3,15,12),fill=12);d.rectangle((9,4,14,10),fill=10)
                d.rectangle((9,3,14,6),fill=9);d.line((10,3,13,3),fill=8)
                d.line((9,7,9,10),fill=11);d.line((14,6,14,11),fill=11)
            if side=='right':im=im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            rails[side,post]=ts.metatile(im,0,0,2,covered=True)
    stairs=Image.new('P',(32,32),15);d=ImageDraw.Draw(stairs)
    for y in range(0,32,8):
        d.rectangle((0,y,31,y+5),fill=14)
        d.line((0,y,31,y),fill=13);d.line((0,y+6,31,y+6),fill=15)
        for x in [5+(y//8%2)*8,24-(y//8%2)*7]:d.point((x,y+3),fill=13)
    cheeks={}
    for side in ['left','right']:
        im=Image.new('P',(16,32));d=ImageDraw.Draw(im)
        d.rectangle((8,0,15,31),fill=15);d.rectangle((9,1,14,29),fill=14)
        d.line((9,1,9,28),fill=13);d.rectangle((8,0,15,3),fill=13)
        d.line((9,30,14,30),fill=15)
        if side=='right':im=im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
        cheeks[side]=ts.picture(im,2,covered_from=0)
    barrier=Image.new('P',(16,16));d=ImageDraw.Draw(barrier)
    d.rectangle((0,6,15,8),fill=11);d.line((0,6,15,6),fill=9)
    d.rectangle((0,11,15,12),fill=12)
    d.rectangle((3,3,7,15),fill=12);d.rectangle((4,4,6,14),fill=10)
    d.line((4,3,6,3),fill=8)
    return dict(deck=ts.picture(deck,2,covered_from=0),rails=rails,
                barrier=ts.metatile(barrier,0,0,2,covered=True),
                stairs=ts.picture(stairs,2,covered_from=0),cheeks=cheeks)


def room_materials(ts):
    palette(ts,5,[(0,0,0),(104,75,43),(143,106,62),(166,128,75),(182,147,90),
                  (156,116,67),(194,159,99),(76,55,35),(220,199,142),
                  (237,220,172),(116,127,138),(160,174,182),(60,69,80),
                  (227,181,79),(251,229,147),(32,35,38)])
    floor=Image.new('P',(64,16),3);d=ImageDraw.Draw(floor)
    d.line((0,0,63,0),fill=2);d.line((0,1,63,1),fill=4)
    d.line((0,15,63,15),fill=2);d.line((0,0,0,15),fill=2)
    for x,y,w in [(7,5,14),(28,10,21),(44,4,11),(12,12,7)]:d.line((x,y,x+w,y),fill=5 if y%2 else 4)
    floors=ts.picture(floor,5,covered_from=0)[0]
    # Back wall and side wall. Plaster bays sit behind a timber sill.
    wall=Image.new('P',(32,32),7);d=ImageDraw.Draw(wall)
    d.rectangle((2,3,29,25),fill=8);d.rectangle((4,5,28,23),fill=9)
    d.line((3,3,28,3),fill=6);d.rectangle((0,27,31,31),fill=1)
    d.line((0,28,31,28),fill=4);d.rectangle((0,0,2,31),fill=1)
    d.line((1,0,1,26),fill=4)
    walls=ts.picture(wall,5,covered_from=0)
    side=Image.new('P',(16,16),15);d=ImageDraw.Draw(side)
    d.rectangle((6,0,15,15),fill=7);d.line((7,0,7,15),fill=4);d.line((9,0,9,15),fill=2)
    front=Image.new('P',(16,16),15);d=ImageDraw.Draw(front)
    d.rectangle((0,0,15,10),fill=7);d.rectangle((0,1,15,5),fill=2)
    d.line((0,1,15,1),fill=4);d.line((0,7,15,7),fill=1)
    # Props include their own floor, so no mint rectangles show indoors.
    def ground(w,h):
        im=Image.new('P',(w,h))
        for y in range(0,h,16):
            for x in range(0,w,64):im.paste(floor,(x,y))
        return im
    def column(w,h,small=False):
        im=Image.new('P',(w,h));d=ImageDraw.Draw(im);cx=w//2
        d.ellipse((1,h-13,w-1,h-1),fill=7)
        d.ellipse((2,h-15,w-3,h-3),fill=12)
        d.rectangle((2,h-12,w-3,h-7),fill=10)
        d.ellipse((2,h-17,w-3,h-7),fill=11)
        for x in range(4,w-4,5):d.line((x,h-11,x,h-6),fill=12)
        d.rectangle((4,8,w-5,h-13),fill=1)
        d.rectangle((6,8,cx+1,h-13),fill=3)
        d.line((7,9,7,h-14),fill=6);d.line((w-7,9,w-7,h-15),fill=2)
        for x in range(10,w-6,5):
            d.line((x,12,x,h-15),fill=5)
            d.line((x+1,20,x+1,min(26,h-15)),fill=1)
        d.ellipse((4,2,w-5,14),fill=7);d.ellipse((5,2,w-6,12),fill=6)
        d.ellipse((6,3,w-7,11),fill=3)
        for x,y in [(cx-4,5),(cx+2,8),(cx,4)]:d.point((x,y),fill=4)
        if small:
            # Keep 16px of wood plus a 22px foot in a two-tile prefab.
            cut=im.crop((2,0,w-2,h)).resize((22,h),Image.Resampling.NEAREST)
            im=Image.new('P',(w,h));im.paste(cut,(5,0))
        pic=ts.picture(im,5,covered_from=h-16)
        return [[ts.on_ground(tile,floors[x]) for x,tile in enumerate(row)] for row in pic]
    lamp=wall.copy();d=ImageDraw.Draw(lamp)
    d.arc((13,4,19,10),180,360,fill=7);d.rectangle((11,8,21,24),fill=7)
    d.rectangle((13,9,19,21),fill=13);d.rectangle((14,10,18,19),fill=14)
    d.line((12,8,20,8),fill=6);d.line((13,22,19,22),fill=6)
    d.line((14,24,18,24),fill=1);d.point((16,25),fill=7)
    scroll=wall.copy();d=ImageDraw.Draw(scroll)
    d.rectangle((9,3,23,26),fill=12);d.rectangle((11,5,21,23),fill=9)
    d.rectangle((8,3,24,4),fill=4);d.rectangle((8,26,24,27),fill=4)
    for line in [(14,10,17,10),(17,10,18,14),(13,13,13,17),(14,16,18,18),(19,14,19,16)]:d.line(line,fill=7)
    book=Image.new('P',(32,32));d=ImageDraw.Draw(book)
    d.rectangle((3,2,28,29),fill=15);d.rectangle((4,3,27,28),fill=11)
    d.rectangle((5,4,26,27),fill=15);d.line((4,3,27,3),fill=8)
    for y in [5,15]:
        for x,c,h in [(6,13,7),(10,6,6),(14,3,8),(18,9,7),(22,12,8)]:
            d.rectangle((x,y+8-h,x+2,y+8),fill=c);d.point((x,y+9-h),fill=9)
        d.line((4,y+9,27,y+9),fill=8)
    book_pic=ts.picture(book,7,covered_from=16)
    book_pic=[[ts.on_ground(tile,floors[x]) for x,tile in enumerate(row)] for row in book_pic]
    # A single tile walking lane, with rail and stairwell in the next tile.
    ladder=ground(32,32);d=ImageDraw.Draw(ladder)
    d.rectangle((0,0,31,31),fill=7)
    for y in range(1,31,6):
        d.rectangle((1,y,17,y+3),fill=3);d.line((1,y,17,y),fill=6)
    d.rectangle((19,0,23,31),fill=1);d.line((20,0,20,31),fill=6)
    for y in [0,24]:d.rectangle((18,y,25,y+7),fill=7);d.rectangle((19,y,24,y+3),fill=4)
    d.rectangle((26,0,31,31),fill=15)
    stairs=ts.picture(ladder,5,covered_from=0)
    stair_warp=ts.add_metatile(ts.extra[stairs[1][0]-640],(1<<29)|0x61)
    rug=ground(32,16);d=ImageDraw.Draw(rug)
    d.rectangle((1,0,30,14),fill=1);d.rectangle((3,1,28,12),fill=8)
    for y in range(2,13,2):
        for x in range(4,29,3):d.point((x,y),fill=4)
    d.line((3,13,28,13),fill=6)
    mat=ts.picture(rug,5,covered_from=0)
    exit_im=ground(16,16);d=ImageDraw.Draw(exit_im)
    d.rectangle((0,4,15,15),fill=1);d.line((0,5,15,5),fill=6)
    d.polygon([(5,9),(10,9),(8,12)],fill=8)
    void=Image.new('P',(16,16),15)
    return dict(wood=floors[0],floors=floors,wall=walls[0][0],walls=walls,
                side=ts.metatile(side,0,0,5,covered=True),
                side_right=ts.metatile(side.transpose(Image.Transpose.FLIP_LEFT_RIGHT),0,0,5,covered=True),
                front=ts.metatile(front,0,0,5,covered=True),
                column=column(32,48),small_column=column(32,48,True),
                lamp=ts.picture(lamp,5,covered_from=0),scroll=ts.picture(scroll,5,covered_from=0),
                bookshelf=book_pic,stairs=stairs,stair_warp=stair_warp,
                mat=mat[0][0],rug=mat,exit=ts.metatile(exit_im,0,0,5,covered=True,behavior=0x65),
                void=ts.metatile(void,0,0,5,covered=True))


def tower_room(m,ts,art,floor):
    for y in range(m.h):
        for x in range(m.w):m.rect(x,y,1,1,art['floors'][(x+(2 if y%2 else 0))%4])
    for x in range(0,m.w,2):m.stamp(x,0,art['walls'])
    m.rect(0,2,1,m.h-2,art['side'],True)
    m.rect(m.w-1,2,1,m.h-2,art['side_right'],True)
    m.rect(0,m.h-1,m.w,1,art['front'],True)
    for x in [3,9]:m.stamp(x,0,art['lamp'])
    m.stamp(6,0,art['scroll'])
    m.stamp(1,2,art['bookshelf'])
    # The center column retains a clear walking aisle on all sides.
    for x,y,pic in [(6,5,art['column']),*[(x,y,art['small_column']) for x,y in [(2,5),(10,5),(4,9),(10,9)]]]:
        m.stamp(x,y,pic,False)
        for dx,tile in enumerate(pic[-1]):m.rect(x+dx,y+len(pic)-1,1,1,tile,True)
    if floor==2:
        m.stamp(8,9,art['bookshelf'])
    if floor==3:
        m.stamp(5,2,art['rug'],False);m.stamp(7,2,art['rug'],False)
    m.stamp(6,12,art['rug'],False)
