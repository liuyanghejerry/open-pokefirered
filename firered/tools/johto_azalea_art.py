"""Native-scale props for Azalea's stone well and traditional workshops."""
import struct
from PIL import Image, ImageDraw


def outdoor_props(ts):
    # Bank 1 is unused by the retained outdoor General tiles. Keep limestone,
    # foliage and white apricorns intact instead of quantizing into metal gray
    # or the lawn's green-only palette.
    colors=[(0,0,0),(61,57,45),(90,85,69),(124,121,98),(165,160,132),
            (204,199,169),(228,222,189),(24,32,31),(36,76,46),
            (71,129,62),(111,170,76),(167,198,93),(94,64,37),
            (148,107,55),(199,156,87),(251,242,199)]
    for i,color in enumerate(colors):ts.color(1,i,color)
    well=Image.new('P',(48,48));d=ImageDraw.Draw(well)
    # Low masonry rim; its inner face descends into a dark, actor-wide shaft.
    d.polygon([(10,7),(36,7),(42,13),(42,36),(36,42),(10,42),(4,36),(4,13)],fill=1)
    d.polygon([(11,8),(35,8),(41,14),(41,34),(35,40),(11,40),(5,34),(5,14)],fill=3)
    d.rectangle((13,15,34,35),fill=2)
    d.rectangle((16,20,31,37),fill=7)
    stones=[(11,8,21,13),(23,8,34,13),(6,14,12,23),(35,14,40,23),
            (6,25,12,34),(35,25,40,34),(10,35,15,40),(32,35,37,40)]
    for j,(x,y,x1,y1) in enumerate(stones):
        d.rectangle((x,y,x1,y1),fill=4)
        d.line((x+1,y,x1-1,y),fill=6)
        d.line((x,y+1,x,y1-1),fill=5)
        d.line((x+1,y1,x1,y1),fill=2)
        d.point((x1,y+1),fill=3)
        if j%3==0:d.line((x+2,y+3,x+3,y+3),fill=5)
    # Mortar lines continue around the inside; steps visibly recede downwards.
    d.line((13,16,33,16),fill=3);d.line((14,17,14,32),fill=3)
    d.line((33,17,33,32),fill=1)
    d.rectangle((16,34,31,46),fill=1)
    for y,x0,x1 in ((34,19,28),(38,18,29),(42,17,30),(46,16,31)):
        d.line((x0,y-1,x1,y-1),fill=5);d.line((x0,y,x1,y),fill=3)
    pic=ts.picture(well,1,covered_from=16)
    entry=ts.metatile(well,16,16,1,covered=True,behavior=0x61)
    apricorn=Image.new('P',(16,32));d=ImageDraw.Draw(apricorn)
    d.rectangle((7,19,9,29),fill=12);d.line((7,22,7,28),fill=13)
    d.line((5,30,11,30),fill=8)
    d.ellipse((0,4,15,24),fill=8);d.ellipse((1,4,13,21),fill=9)
    for box in ((3,2,10,11),(0,9,7,17),(7,7,14,16),(4,15,11,21)):
        d.ellipse(box,fill=10)
    d.line((5,3,8,3),fill=11);d.line((1,11,3,9),fill=11)
    # Two complete fruits, each with a cap, stem, curved body and shaded base.
    for x,y in ((3,11),(9,17)):
        d.line((x+2,y-3,x+2,y-1),fill=12)
        d.ellipse((x,y,x+4,y+5),fill=3)
        d.rectangle((x+1,y,x+3,y+3),fill=15)
        d.line((x,y+1,x,y+3),fill=6)
        d.line((x+1,y+4,x+3,y+4),fill=5)
        d.line((x+1,y-1,x+3,y-1),fill=13)
    return {'well':pic,'well_entry':entry,'apricorn':ts.picture(apricorn,1,covered_from=16)}


def town_house(ts,height,door,kind):
    from johto_editor_model import read_document, validate
    from johto_building_components import house_image
    doc,_=read_document('azalea-houses');validate(doc)
    if doc['style']=='legacy':return legacy_town_house(ts,height,door,kind)
    for i,c in enumerate(doc['palette']):ts.color(5,i,tuple(int(c[j:j+2],16) for j in (1,3,5)))
    im=house_image(doc,height,door,kind)
    pic=ts.picture(im,5,covered_from=im.height-28)
    x=door*16
    pic[-1][door]=ts.door(im.crop((x,im.height-32,x+16,im.height)),5,pic[-1][door])
    return pic


def legacy_town_house(ts,height,door,kind):
    """Azalea's plaster and cedar buildings, under weathered gray-green tiles."""
    colors=[(0,0,0),(165,183,159),(125,151,136),(89,118,107),(62,86,80),(43,61,58),
            (243,231,190),(218,203,159),(184,163,120),(187,145,84),(137,93,50),
            (82,57,35),(164,204,205),(94,152,165),(54,100,120),(35,44,41)]
    for i,color in enumerate(colors):ts.color(5,i,color)
    w,h=64,height*16;rh=h-32
    im=Image.new('P',(w,h));d=ImageDraw.Draw(im)
    d.rectangle((3,rh,60,h-1),fill=11)
    d.rectangle((5,rh,58,h-4),fill=7)
    d.rectangle((6,rh+4,57,h-14),fill=6)
    # Horizontal cedar wainscot grounds the pale wall without brick noise.
    d.rectangle((5,h-13,58,h-5),fill=9)
    for y in (h-12,h-8):d.line((5,y,58,y),fill=10)
    for x in (4,59):
        d.line((x,rh,x,h-3),fill=10);d.line((x+1,rh,x+1,h-4),fill=8)
    d.line((5,h-3,58,h-3),fill=8)
    # Tile courses follow a single continuous slope, with a solid eave.
    roof=[(7,1),(56,1),(63,rh-5),(63,rh),(0,rh),(0,rh-5)]
    d.polygon(roof,fill=5)
    for y in range(2,rh-3,4):
        inset=max(1,7-y//3)
        d.line((inset,y,63-inset,y),fill=2)
        d.line((inset,y+1,63-inset,y+1),fill=3)
        for x in range(inset+2+(y//4%2)*3,63-inset,6):
            d.line((x,y,x,y+2),fill=4);d.point((x+1,y),fill=1)
    d.line((7,1,56,1),fill=1)
    d.line((1,rh-3,62,rh-3),fill=1);d.line((0,rh-2,63,rh-2),fill=3)
    d.line((2,rh+1,61,rh+1),fill=11)
    windows=((9,10),(51,6)) if door==2 else ((9,10),(46,10))
    for x,ww in windows:
        if abs(x-door*16)<12:continue
        d.rectangle((x-1,h-26,x+ww+1,h-14),fill=11)
        d.rectangle((x,h-25,x+ww,h-16),fill=14)
        d.rectangle((x+1,h-24,x+ww-1,h-17),fill=13)
        d.line((x+2,h-24,x+5,h-24),fill=12)
        for dx in range(4,ww,4):d.line((x+dx,h-25,x+dx,h-16),fill=10)
        d.line((x-1,h-14,x+ww+1,h-14),fill=9)
    x=door*16
    d.rectangle((x+1,h-31,x+15,h-1),fill=11)
    d.rectangle((x+2,h-30,x+14,h-2),fill=9)
    d.line((x+2,h-30,x+14,h-30),fill=8)
    d.rectangle((x+3,h-22,x+13,h-3),fill=10)
    for dx in (4,8,12):d.line((x+dx,h-21,x+dx,h-4),fill=9)
    d.line((x+3,h-13,x+13,h-13),fill=11);d.point((x+4,h-11),fill=6)
    if kind=='kurt':
        # The house sign is mounted on the facade; no freestanding metal legs.
        d.rectangle((2,h-14,13,h-5),fill=11);d.rectangle((3,h-13,12,h-6),fill=9)
        d.line((3,h-13,12,h-13),fill=8)
        d.ellipse((5,h-12,10,h-7),fill=6);d.line((5,h-9,10,h-9),fill=10)
        d.point((7,h-9),fill=11)
    if kind=='kiln':
        d.rectangle((45,0,53,12),fill=11);d.rectangle((46,1,52,10),fill=8)
        for y in (3,7):d.line((46,y,52,y),fill=10)
        d.line((44,0,54,0),fill=5);d.line((45,1,53,1),fill=3)
    pic=ts.picture(im,5,covered_from=rh)
    pic[-1][door]=ts.door(im.crop((x,h-32,x+16,h)),5,pic[-1][door])
    return pic


def home_materials(ts):
    """Small domestic boards, plaster walls and a separate tiled gate floor."""
    colors=[(0,0,0),(67,57,45),(153,116,72),(195,155,100),(210,175,121),
            (183,143,91),(232,212,164),(236,226,198),(216,203,174),
            (172,154,121),(91,111,102),(178,192,181),(207,216,199),
            (130,62,48),(198,93,66),(27,36,45)]
    for i,color in enumerate(colors):ts.color(5,i,color)
    result={}
    floor=Image.new('P',(96,32),3);d=ImageDraw.Draw(floor)
    for row in range(8):
        y=row*4;offset=(row*9)%24
        d.line((0,y+3,95,y+3),fill=5)
        for board in range(-1,5):
            x=board*24+offset;d.line((x,y,x,y+2),fill=5)
            if (row+board)%3==0:d.line((x+7,y+1,x+12+(row%3),y+1),fill=4)
            if (row+board)%5==0:d.line((x+15,y+2,x+20,y+2),fill=5)
    result['floors']=ts.picture(floor,5,covered_from=0)
    wall=Image.new('P',(16,16),7);d=ImageDraw.Draw(wall)
    d.line((0,0,15,0),fill=9);d.line((0,1,15,1),fill=6)
    d.rectangle((0,11,15,15),fill=3);d.line((0,11,15,11),fill=2)
    d.line((0,12,15,12),fill=6);d.line((0,15,15,15),fill=1)
    result['wall']=ts.metatile(wall,0,0,5,covered=True)
    gate=Image.new('P',(32,32),11);d=ImageDraw.Draw(gate)
    for y in (0,16):
        for x in (0,16):
            d.rectangle((x+1,y+1,x+15,y+15),fill=12)
            d.line((x+2,y+14,x+14,y+14),fill=11)
    result['gate_floor']=ts.picture(gate,5,covered_from=0)
    carpet=Image.new('P',(32,16),13);d=ImageDraw.Draw(carpet)
    d.rectangle((1,0,30,15),fill=6);d.rectangle((3,1,28,15),fill=14)
    d.line((3,1,28,1),fill=13);d.line((4,2,27,2),fill=14)
    result['exits']=[ts.metatile(carpet,x,0,5,covered=True,behavior=0x65) for x in (0,16)]
    result['void']=ts.metatile(Image.new('P',(16,16),15),0,0,5,covered=True)
    return result


def room_props(ts):
    # Workshop accents have their own bank, so existing tower wood stays intact.
    colors=[(0,0,0),(53,39,29),(99,64,37),(155,108,57),(195,151,86),
            (230,192,120),(242,225,178),(51,70,58),(78,119,77),(140,171,99),
            (69,89,111),(135,155,167),(201,214,205),(120,47,41),(203,88,63),(240,170,85)]
    for i,color in enumerate(colors):ts.color(9,i,color)
    result={}
    shelf=Image.new('P',(16,32));d=ImageDraw.Draw(shelf)
    d.rectangle((1,0,14,30),fill=1);d.rectangle((2,1,13,28),fill=2)
    for y in (4,14):
        for x,height,ink in ((3,6,10),(6,7,8),(9,5,4),(11,7,13)):
            d.rectangle((x,y+8-height,x+1,y+7),fill=ink)
            d.point((x,y+9-height),fill=6)
        d.line((2,y+9,13,y+9),fill=5)
    d.line((2,1,13,1),fill=5);d.line((2,2,2,28),fill=4)
    d.rectangle((2,25,13,29),fill=3);d.line((3,25,12,25),fill=5)
    d.point((7,27),fill=1);d.line((13,2,13,29),fill=1)
    result['shelf']=ts.picture(shelf,9,covered_from=16)
    table=Image.new('P',(32,32));d=ImageDraw.Draw(table)
    d.rectangle((3,8,28,25),fill=1);d.rectangle((4,9,27,22),fill=3)
    d.rectangle((5,9,26,20),fill=4);d.line((5,9,26,9),fill=6)
    d.line((5,10,5,20),fill=5);d.line((6,21,26,21),fill=2)
    for x in (5,24):d.rectangle((x,25,x+2,28),fill=2)
    d.line((11,13,20,13),fill=3);d.line((8,18,13,18),fill=3)
    result['table']=ts.picture(table,9,covered_from=16)
    bench=Image.new('P',(64,32));d=ImageDraw.Draw(bench)
    d.rectangle((0,7,63,30),fill=1);d.rectangle((1,8,62,25),fill=3)
    d.rectangle((1,7,62,15),fill=4);d.line((1,7,62,7),fill=6)
    d.line((2,15,61,15),fill=2)
    for x in (3,19,35,51):
        d.rectangle((x,18,x+10,25),fill=2);d.line((x,18,x+10,18),fill=5)
        d.point((x+5,21),fill=1)
    # Apricorns, a finished ball, a small mallet and a cloth on the worktop.
    for x,ink in ((9,8),(22,13),(31,4)):
        d.ellipse((x,9,x+4,13),fill=1);d.ellipse((x,8,x+4,11),fill=ink)
        d.point((x+1,8),fill=6)
    d.rectangle((43,9,52,13),fill=12);d.line((45,9,50,9),fill=6)
    d.line((57,9,57,13),fill=2);d.rectangle((55,8,59,10),fill=10)
    result['bench']=ts.picture(bench,9,covered_from=16)
    side=Image.new('P',(16,32));d=ImageDraw.Draw(side)
    d.rectangle((0,0,15,31),fill=1);d.rectangle((1,0,12,29),fill=4)
    d.rectangle((13,1,14,29),fill=2);d.line((1,0,12,0),fill=6)
    d.line((1,1,1,28),fill=5);d.line((2,15,12,15),fill=3)
    d.line((5,5,5,11),fill=3);d.line((7,21,7,26),fill=3)
    d.line((1,30,14,30),fill=2)
    result['bench_side']=ts.picture(side,9,covered_from=0)
    furnace=Image.new('P',(32,32));d=ImageDraw.Draw(furnace)
    d.rectangle((9,0,22,10),fill=1);d.rectangle((10,0,21,9),fill=2)
    d.rounded_rectangle((2,7,29,31),radius=5,fill=1)
    d.rounded_rectangle((3,7,28,29),radius=5,fill=2)
    for y in (9,15,21,27):
        d.line((5,y,26,y),fill=3)
        for x in range(5+(y//6%2)*4,27,8):d.line((x,y,x,y+4),fill=1)
    d.rectangle((9,16,22,27),fill=1);d.line((10,27,21,27),fill=13)
    d.polygon([(11,26),(12,22),(14,24),(16,19),(19,25),(21,23),(21,27)],fill=14)
    d.line((15,25,18,25),fill=15)
    result['furnace']=ts.picture(furnace,9,covered_from=16)
    logs=Image.new('P',(32,16));d=ImageDraw.Draw(logs)
    for x,y in ((1,5),(12,6),(6,0),(21,1)):
        d.rectangle((x,y,x+8,y+8),fill=1);d.rectangle((x+1,y+1,x+7,y+6),fill=2)
        d.line((x+1,y+1,x+6,y+1),fill=4)
        d.ellipse((x+3,y+2,x+9,y+8),fill=4);d.ellipse((x+5,y+4,x+7,y+6),outline=2)
    result['logs']=ts.picture(logs,9,covered_from=0)
    # Crystal uses compact bonsai and hedges. Preserve the native Gen3 leaf
    # clusters, removing the outdoor lawn pixels before putting them indoors.
    native=Image.new('P',(32,48))
    for my,row in enumerate(((14,15),(28,29),(36,37))):
        for mx,mt in enumerate(row):
            entries=struct.unpack_from('<8H',ts.primary,mt*16)
            for q,entry in enumerate(entries[4:]):
                assert entry>>12==entries[q]>>12==0
                combined=bytes(a or b for a,b in zip(ts.tile_pixels(entry),ts.tile_pixels(entries[q])))
                pixels=bytes(v if 1<=v<=7 else 0 for v in combined)
                native.paste(Image.frombytes('P',(8,8),pixels),(mx*16+q%2*8,my*16+q//2*8))
    shrub=native.resize((16,16),Image.Resampling.NEAREST)
    result['shrub']=ts.metatile(shrub,0,0,0,covered=True)
    result['gym_tree']=ts.picture(native.resize((32,32),Image.Resampling.NEAREST),0,covered_from=16)
    # Use the existing Gen3 gym statue's foreground pixels at their native scale.
    from pathlib import Path
    source=Path(__file__).resolve().parents[1]/'assets/maps/PewterCity_Gym'
    palettes=(source/'palettes.bin').read_bytes()
    for i in range(16):ts.color(10,i,tuple(palettes[i*4:i*4+3]))
    tiles=(source/'tiles.bin').read_bytes();metas=(source/'metatiles_secondary.bin').read_bytes()
    statue=Image.new('P',(16,32))
    for row,mt in enumerate((687,690)):
        for q,entry in enumerate(struct.unpack_from('<8H',metas,(mt-640)*16)[4:]):
            assert entry>>12==0
            tile=Image.frombytes('P',(8,8),tiles[(entry&1023)*64:((entry&1023)+1)*64])
            if entry&1024:tile=tile.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            if entry&2048:tile=tile.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
            statue.paste(tile,(q%2*8,row*16+q//2*8))
    result['gym_statue']=ts.picture(statue,10,covered_from=16)
    # Keep Crystal's small shrine and young Oak portrait at their original
    # pixel scale, recolored into the house's warm four-tone wood ramp.
    reference=Image.open(source.parents[2]/'docs/references/johto/kurts-house-crystal-layout.png').convert('L')
    for key,box in [('oak_photo',(128,0,160,16)),('forest_shrine',(64,0,80,32))]:
        crop=reference.crop(box)
        grays=sorted(set(crop.getdata()));inks=[1,2,4,6]
        lookup={gray:inks[i] for i,gray in enumerate(grays)}
        prop=Image.new('P',crop.size);prop.putdata([lookup[p] for p in crop.getdata()])
        result[key]=ts.picture(prop,9,covered_from=16 if key=='forest_shrine' else 0)
    radio=Image.new('P',(16,16));d=ImageDraw.Draw(radio)
    d.rectangle((1,3,14,14),fill=1);d.rectangle((2,4,13,12),fill=10)
    d.line((3,4,12,4),fill=12);d.rectangle((3,6,8,10),fill=1)
    for y in (7,9):d.line((4,y,7,y),fill=11)
    d.rectangle((10,6,12,7),fill=15);d.point((11,10),fill=12)
    d.line((11,2,11,0),fill=11)
    result['radio']=ts.picture(radio,9,covered_from=0)
    # A quiet grassy gym floor, with sparse tufts distributed across 4 cells.
    for i,color in enumerate([(0,0,0),(192,204,132),(174,189,119),(212,218,151),
                              (147,169,108),(76,101,70),(231,226,177)],0):ts.color(11,i,color)
    floor=Image.new('P',(32,32),1);d=ImageDraw.Draw(floor)
    for x,y in ((5,8),(24,5),(15,26),(29,22)):
        d.line((x-2,y-1,x,y+1,x+2,y-1),fill=2);d.point((x,y),fill=3)
    result['gym_floor']=ts.picture(floor,11,covered_from=0)
    for x in (0,1):
        exit_im=floor.crop((x*16,16,x*16+16,32));d=ImageDraw.Draw(exit_im)
        d.rectangle((0,8,15,15),fill=5);d.line((0,8,15,8),fill=6)
        result[f'gym_exit_{x}']=ts.metatile(exit_im,0,0,11,covered=True,behavior=0x65)
    return result
