"""Joined cave rock silhouettes sampled from FireRed's native cave tiles."""
from pathlib import Path
import struct
from PIL import Image, ImageDraw


def cave_materials(ts, cells):
    source=Path(__file__).resolve().parents[1]/'assets/maps/MtMoon_1F'
    tiles=(source/'tiles.bin').read_bytes()
    metas=(source/'metatiles_secondary.bin').read_bytes()
    pal=(source/'palettes.bin').read_bytes()
    for bank in (8,9):
        for i in range(16):ts.color(bank,i,tuple(pal[(bank*16+i)*4:(bank*16+i)*4+3]))
    # The off-map border remains dark even when every in-map cell is rock.
    ts.color(7,1,(20,27,31))

    def native(mt):
        im=Image.new('P',(16,16))
        for q,e in enumerate(struct.unpack_from('<8H',metas,(mt-640)*16)):
            pixels=tiles[(e&1023)*64:((e&1023)+1)*64]
            for y in range(8):
                for x in range(8):
                    v=pixels[(7-y if e&2048 else y)*8+(7-x if e&1024 else x)]
                    if v:im.putpixel((q%2*8+x,(q%4)//2*8+y),v)
        return im

    floor=native(641)
    # Native cliffs include a flat cap between their side faces. Keep that
    # cap even on Crystal's one-cell ridges: cropping only the outer halves
    # of the side tiles removes the entire plateau from a narrow wall.
    rock=Image.new('P',(48,48))
    for y,row in enumerate(((648,649,650),(656,657,658),(664,665,666))):
        for x,mt in enumerate(row):rock.paste(native(mt),(x*16,y*16))
    height,width=len(cells),len(cells[0])
    def cell(x,y):
        return cells[y][x] if 0<=x<width and 0<=y<height else 'VOID'
    def solid(x,y):return cell(x,y) not in ('VOID','FLOOR','LADDER','WATER')

    blocks=[]
    for y,row in enumerate(cells):
        result=[]
        for x,c in enumerate(row):
            im=floor.copy()
            if c=='VOID':
                im=Image.new('P',(16,16),1)
                result.append(ts.metatile(im,0,0,7,covered=True));continue
            if c not in ('FLOOR','LADDER','WATER'):
                left,right=not solid(x-1,y),not solid(x+1,y)
                back,front=not solid(x,y-1),not solid(x,y+1)
                # Four-pixel side/back slopes leave a visible eight-pixel
                # top on a one-cell vertical ridge. The front face occupies
                # the lower half, so adjoining walls share the same height.
                for py in range(16):
                    sy=py*4 if back and py<4 else 32+(py-8)*2 if front and py>=8 else 16+py
                    for px in range(16):
                        sx=px*4 if left and px<4 else 32+(px-12)*4 if right and px>=12 else 16+px
                        im.putpixel((px,py),rock.getpixel((sx,sy)))
            elif c=='WATER':
                # The water remains animated beneath a narrow irregular bank.
                # All four sides and both kinds of corner use the same mask.
                im=Image.new('P',(16,16))
                for py in range(16):
                    for px in range(16):
                        edge=(cell(x,y-1)!='WATER' and py<2+(px//3)%2 or
                              cell(x,y+1)!='WATER' and py>12+(px//4)%2 or
                              cell(x-1,y)!='WATER' and px<2+(py//4)%2 or
                              cell(x+1,y)!='WATER' and px>12+(py//3)%2)
                        corner=any(cell(x+dx,y+dy)!='WATER' and
                                   (px if dx<0 else 15-px)+(py if dy<0 else 15-py)<4
                                   for dx,dy in ((-1,-1),(1,-1),(-1,1),(1,1)))
                        if edge or corner:im.putpixel((px,py),floor.getpixel((px,py)))
                result.append(ts.metatile(im,0,0,8,covered=True,base=299));continue
            result.append(ts.metatile(im,0,0,8,covered=True))
        blocks.append(result)
    ladder=[]
    for e in struct.unpack_from('<8H',metas,(645-640)*16):
        ladder.append(ts.tile(tiles[(e&1023)*64:((e&1023)+1)*64])|(e&~1023))
    return dict(blocks=blocks,ladder=ts.add_metatile(ladder,(1<<29)|0x61),
                boulder=ts.metatile(native(642),0,0,8,covered=True),
                void=ts.metatile(Image.new('P',(16,16),1),0,0,7,covered=True))
