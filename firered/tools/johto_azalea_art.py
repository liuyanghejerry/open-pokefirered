"""Native-scale props for Azalea's stone well and traditional workshops."""
import struct
from PIL import Image, ImageDraw


def outdoor_props(ts):
    colors=[(0,0,0),(30,43,39),(60,77,67),(104,121,103),(154,171,144),
            (214,223,187),(53,112,77),(96,163,82),(153,198,88),
            (88,60,35),(150,107,57),(204,172,111),(249,240,197),
            (178,122,62),(126,75,44),(70,55,40)]
    def recolor(im,bank):
        # Outdoor palette 12 is also the lawn: share established ramps instead
        # of replacing its colors for one new landmark.
        palette=[tuple(ts.pal[(bank*16+i)*4:(bank*16+i)*4+3]) for i in range(16)]
        lookup=[0]+[min(range(1,16),key=lambda i:sum((a-b)**2 for a,b in zip(c,palette[i]))) for c in colors[1:]]
        return im.point(lookup+[0]*240)
    well=Image.new('P',(48,48));d=ImageDraw.Draw(well)
    # Crystal's well is a low square stone opening, with a single-tile stair.
    d.rounded_rectangle((5,8,42,39),radius=8,fill=1)
    d.rectangle((17,17,30,36),fill=1)
    stones=[(10,9,18,15),(20,7,28,13),(30,9,37,15),
            (5,16,13,24),(34,16,42,24),(5,26,13,34),(34,26,42,34),
            (9,35,15,41),(32,35,38,41)]
    for x,y,x1,y1 in stones:
        d.rectangle((x,y,x1,y1),fill=2)
        d.rectangle((x+1,y,x1-1,y1-2),fill=4)
        d.line((x+2,y,x1-1,y),fill=5)
        d.line((x+1,y1-1,x1-1,y1-1),fill=3)
        d.point((x1-1,y+2),fill=3)
    # A 16px aperture and approach share the same grid column as the actor.
    d.rectangle((16,32,31,46),fill=2)
    for y in (32,36,40,44):
        d.line((17,y,30,y),fill=4)
        d.line((17,y+1,30,y+1),fill=3)
    well=recolor(well,10)
    pic=ts.picture(well,10,covered_from=16)
    entry=ts.metatile(well,16,16,10,covered=True,behavior=0x61)
    apricorn=Image.new('P',(16,32));d=ImageDraw.Draw(apricorn)
    d.rectangle((7,20,9,29),fill=9);d.line((7,21,7,28),fill=10)
    d.ellipse((1,4,14,23),fill=1);d.ellipse((2,4,13,20),fill=6)
    d.polygon([(3,9),(5,4),(9,2),(12,7),(11,13),(7,17),(2,15)],fill=7)
    d.line((5,6,8,4),fill=8);d.line((3,12,5,10),fill=8)
    for x,y in ((4,12),(10,9),(9,18)):
        d.rectangle((x,y,x+2,y+2),fill=4)
        d.rectangle((x,y,x+1,y+1),fill=12);d.point((x+1,y-1),fill=6)
    return {'well':pic,'well_entry':entry,'apricorn':ts.picture(recolor(apricorn,12),12,covered_from=16)}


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
