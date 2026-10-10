"""Joined cave rock silhouettes sampled from FireRed's native cave tiles."""
from pathlib import Path
import struct
from PIL import Image
from johto_water_brush import CaveWaterBrush
from johto_rock_terraces import upper_rock_terrace, concave_components
from johto_cave_catalog import GROUND_NAMES, PROPS, floor_tile


def cave_materials(ts, cells, upper_mask=None, corner_mode='legacy', props=None):
    source=Path(__file__).resolve().parents[1]/'assets/maps/MtMoon_1F'
    tiles=(source/'tiles.bin').read_bytes()
    metas=(source/'metatiles_secondary.bin').read_bytes()
    pal=(source/'palettes.bin').read_bytes()
    for bank in (8,9):
        for i in range(16):ts.color(bank,i,tuple(pal[(bank*16+i)*4:(bank*16+i)*4+3]))
    # The off-map border remains dark even when every in-map cell is rock.
    ts.color(7,1,(20,27,31))

    def native(mt):
        if isinstance(mt,tuple):
            im=native(mt[0])
            if 'x' in mt[1]:im=im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            if 'y' in mt[1]:im=im.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
            return im
        im=Image.new('P',(16,16))
        for q,e in enumerate(struct.unpack_from('<8H',metas,(mt-640)*16)):
            pixels=tiles[(e&1023)*64:((e&1023)+1)*64]
            for y in range(8):
                for x in range(8):
                    v=pixels[(7-y if e&2048 else y)*8+(7-x if e&1024 else x)]
                    if v:im.putpixel((q%2*8+x,(q%4)//2*8+y),v)
        return im

    floor=native(641)
    floor_inks=set(floor.tobytes())
    water_brush=CaveWaterBrush(ts)
    # Native cliffs include a flat cap between their side faces. Keep that
    # cap even on Crystal's one-cell ridges: cropping only the outer halves
    # of the side tiles removes the entire plateau from a narrow wall.
    rock=Image.new('P',(48,48))
    for y,row in enumerate(((648,649,650),(656,657,658),(664,665,666))):
        for x,mt in enumerate(row):rock.paste(native(mt),(x*16,y*16))
    upper=upper_rock_terrace(cells,rock,floor_inks,upper_mask,
                             {mt: native(mt) for mt in (667,668,675,676)} if corner_mode == 'native' else None)
    height,width=len(cells),len(cells[0])
    def cell(x,y):
        return cells[y][x] if 0<=x<width and 0<=y<height else 'VOID'
    def solid(x,y):
        c=cells[max(0,min(height-1,y))][max(0,min(width-1,x))]
        return c not in GROUND_NAMES | {'VOID','WATER'}
    base_joints=Image.new('P',(width*16,height*16))
    joint_mask=Image.new('L',base_joints.size)
    if corner_mode=='native':
        occupied={(x,y) for y in range(-1,height+1) for x in range(-1,width+1) if solid(x,y)}
        pieces=[(0,0,676,4),(-4,0,675,4),(0,-8,668,8),(-4,-8,667,8)]
        for vx,vy,missing in concave_components(occupied,width,height):
            ox,oy,mt,h=pieces[missing]
            patch=native(mt).resize((4,h),Image.Resampling.NEAREST)
            base_joints.paste(patch,(vx*16+ox,vy*16+oy))
            joint_mask.paste(255,(vx*16+ox,vy*16+oy,vx*16+ox+4,vy*16+oy+h))

    blocks=[]
    for y,row in enumerate(cells):
        result=[]
        for x,c in enumerate(row):
            im=native(floor_tile(c)) if c in GROUND_NAMES else floor.copy()
            if c=='VOID':
                im=Image.new('P',(16,16),1)
                result.append(ts.metatile(im,0,0,7,covered=True));continue
            if c not in GROUND_NAMES | {'WATER'}:
                left,right=not solid(x-1,y),not solid(x+1,y)
                back,front=not solid(x,y-1),not solid(x,y+1)
                wet_left=cell(x-1,y)=='WATER';wet_right=cell(x+1,y)=='WATER'
                wet_back=cell(x,y-1)=='WATER';wet_front=cell(x,y+1)=='WATER'
                wet=wet_left or wet_right or wet_back or wet_front
                # Four-pixel side/back slopes leave a visible eight-pixel
                # top on a one-cell vertical ridge. The front face occupies
                # the lower half, so adjoining walls share the same height.
                for py in range(16):
                    sy=py*4 if back and py<4 else 32+(py-8)*2 if front and py>=8 else 16+py
                    for px in range(16):
                        sx=px*4 if left and px<4 else 32+(px-12)*4 if right and px>=12 else 16+px
                        ink=rock.getpixel((sx,sy))
                        # The native rock silhouette has floor in its margins.
                        # At a wet contact that margin reveals animated water,
                        # rather than inserting a strip of gravel in the lake.
                        water_margin=(wet_left and px<4 or wet_right and px>=12 or
                                      wet_back and py<4 or wet_front and py>=8)
                        im.putpixel((px,py),0 if water_margin and ink in floor_inks else ink)
                        if joint_mask.getpixel((x*16+px,y*16+py)):
                            im.putpixel((px,py),base_joints.getpixel((x*16+px,y*16+py)))
                        raised=upper.getpixel((x*16+px,y*16+py))
                        if raised:im.putpixel((px,py),raised)
                result.append(ts.metatile(im,0,0,8,covered=True,base=299 if wet else 1));continue
            elif c=='WATER':
                result.append(water_brush.water(x,y,cell));continue
            prop=props[y][x] if props else '-'
            if prop in PROPS:
                stone=native(PROPS[prop][1])
                mask=Image.frombytes('L',(16,16),bytes(0 if v in floor_inks or v==0 else 255 for v in stone.tobytes()))
                im.paste(stone,(0,0),mask)
            result.append(ts.metatile(im,0,0,8,covered=True))
        blocks.append(result)
    ladder=[]
    for e in struct.unpack_from('<8H',metas,(645-640)*16):
        ladder.append(ts.tile(tiles[(e&1023)*64:((e&1023)+1)*64])|(e&~1023))
    return dict(blocks=blocks,ladder=ts.add_metatile(ladder,(1<<29)|0x61),
                boulder=ts.metatile(native(642),0,0,8,covered=True),
                void=ts.metatile(Image.new('P',(16,16),1),0,0,7,covered=True))
