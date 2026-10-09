#!/usr/bin/env python3
"""Review Azalea's complete layouts using overlapping actual engine captures."""
import argparse
from pathlib import Path
import subprocess
from PIL import Image, ImageDraw

ROOT=Path(__file__).resolve().parents[1]
MAPS=[('town','Johto_AzaleaTown',40,22),
      ('kurt','Johto_Azalea_KurtsHouse',16,8),
      ('charcoal','Johto_Azalea_CharcoalKiln',8,8),
      ('gym','Johto_Azalea_Gym',10,16),
      ('well','Johto_Azalea_SlowpokeWell_B1F',20,18),
      ('gate','Johto_Azalea_IlexGate',10,8),
      ('violet-gym','Johto_VioletGym',10,16),
      ('violet','Johto_VioletCity',40,36)]


def capture_map(label,name,w,h,output,binary):
    result=Image.new('RGB',(w*16,h*16));covered=set()
    xs=sorted({1,w-2,*range(3,w-2,6)})
    ys=sorted({1,h-2,*range(3,h-2,4)})
    for sy in ys:
        for sx in xs:
            stem=output/f'{label}-{sx}-{sy}'
            subprocess.run([str(binary),'--map',name,f'--spawn={sx},{sy}',
                            '--frames','120','--screenshot',str(stem)+'.png',
                            '--debug-tilemap',str(stem)+'.txt'],check=True,stdout=subprocess.DEVNULL)
            header=Path(str(stem)+'.txt').read_text().splitlines()[0]
            cx,cy=map(int,header.split()[-2:]);shot=Image.open(str(stem)+'.png').convert('RGB')
            for y in range(max(0,cy),min(h*16,cy+160)):
                for x in range(max(0,cx),min(w*16,cx+240)):
                    if sx*16-8<=x<sx*16+24 and sy*16-20<=y<sy*16+20:continue
                    if (x,y) not in covered:
                        result.putpixel((x,y),shot.getpixel((x-cx,y-cy)));covered.add((x,y))
    assert len(covered)==w*h*256,f'{label}: incomplete engine mosaic'
    result.save(output/f'{label}-full.png')
    print(f'{name}: complete {w}x{h} engine view')
    return result


def render(output,binary):
    output.mkdir(parents=True,exist_ok=True)
    for label,name,w,h in MAPS:
        capture_map(label,name,w,h,output,binary)
    for label,reference in [('town','azalea-town'),('gym','azalea-gym'),('kurt','kurts-house'),
                            ('violet-gym','violet-gym')]:
        original=Image.open(ROOT/f'docs/references/johto/{reference}-crystal-layout.png').convert('RGB')
        actual=Image.open(output/f'{label}-full.png')
        scale=1 if label=='town' else 2
        w=max(original.width,actual.width)*scale
        board=Image.new('RGB',(w*2+48,max(original.height,actual.height)*scale+48),'#19242b')
        d=ImageDraw.Draw(board)
        d.text((16,12),'Crystal source / original geometry',fill='white')
        d.text((w+32,12),'Actual Gen3 engine',fill='white')
        for x,im in [(16,original),(w+32,actual)]:
            board.paste(im.resize((im.width*scale,im.height*scale),Image.Resampling.NEAREST),(x,36))
        board.save(output/f'{label}-comparison.png')
    shots=[('Town center','Johto_AzaleaTown',19,10),
           ('Kurt workshop','Johto_Azalea_KurtsHouse',14,4),
           ('Charcoal kiln','Johto_Azalea_CharcoalKiln',3,6),
           ('Azalea Gym','Johto_Azalea_Gym',5,8),
           ('Slowpoke Well B1F','Johto_Azalea_SlowpokeWell_B1F',15,14),
           ('Ilex Forest gate','Johto_Azalea_IlexGate',4,5),
           ('Pokemon Center','Johto_Azalea_PokemonCenter_1F',7,6),
           ('Poke Mart','Johto_Azalea_Mart',6,4),
           ('Violet Gym walkway','Johto_VioletGym',5,8),
           ('Taller Sprout Tower','Johto_VioletCity',19,8)]
    board=Image.new('RGB',(992,350*((len(shots)+1)//2)),'#19242b');d=ImageDraw.Draw(board)
    for i,(label,name,x,y) in enumerate(shots):
        path=output/f'play-{i}.png'
        subprocess.run([str(binary),'--map',name,f'--spawn={x},{y}',
                        '--frames','120','--screenshot',str(path)],check=True,stdout=subprocess.DEVNULL)
        x=i%2*496+8;y=i//2*350+8;d.text((x,y),label,fill='white')
        board.paste(Image.open(path).resize((480,320),Image.Resampling.NEAREST),(x,y+20))
    board.save(output/'gameplay.png')
    tower=Image.open(output/'violet-full.png').crop((272,0,464,256))
    tower.resize((576,768),Image.Resampling.NEAREST).save(output/'tower-exterior.png')
    board=Image.new('RGB',(1120,1160),'#19242b');d=ImageDraw.Draw(board)
    for label,name,box,xy,scale in [
        ('Sprout Tower / three full-height floors','violet-full',(272,0,464,256),(8,28),2),
        ('Violet Gym / original Crystal route','violet-gym-full',None,(416,28),2),
        ('Slowpoke Well / joined rock and water edges','well-full',None,(416,564),2),
        ('Azalea / cedar house and white apricorns','town-full',(72,16,192,112),(8,564),3),
        ('Ilex gate / plaster, tile floor and entrance mat','gate-full',None,(8,880),2)]:
        im=Image.open(output/(name+'.png'))
        if box:im=im.crop(box)
        d.text((xy[0],xy[1]-17),label,fill='white')
        board.paste(im.resize((im.width*scale,im.height*scale),Image.Resampling.NEAREST),xy)
    board.save(output/'refinements.png')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,default=Path('/tmp/johto-azalea-review'))
    parser.add_argument('--binary',type=Path,default=ROOT/'target/debug/firered-app')
    args=parser.parse_args();render(args.output.resolve(),args.binary.resolve())
