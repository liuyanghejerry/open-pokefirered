#!/usr/bin/env python3
"""Compare native engine views with the current art and Crystal layout references."""
import argparse
from pathlib import Path
import subprocess

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
SHOTS = [
    ('cave', 'Johto_Route31', '34,5'),
    ('tower', 'Johto_VioletCity', '23,4'),  # Upper floors; the complete tower is assembled below.
    ('bridge', 'Johto_VioletCity', '23,14'),
    ('room', 'Johto_SproutTower_1F', '10,10'),
    ('room2', 'Johto_SproutTower_2F', '11,7'),
    ('room3', 'Johto_SproutTower_3F', '10,3'),
    ('gen3-cave', 'Route10', '8,21'),
    ('tower-stairs', 'Johto_SproutTower_1F', '5,4'),
    ('tower-statue', 'Johto_SproutTower_1F', '6,15'),
    ('tower-south1', 'Johto_SproutTower_1F', '9,14'),
    ('tower-south2', 'Johto_SproutTower_2F', '11,14'),
    ('tower-south3', 'Johto_SproutTower_3F', '9,14'),
    ('gen3-house-stairs', 'PalletTown_PlayersHouse_1F', '9,2'),
    ('gen3-tower-stairs', 'PokemonTower_1F', '17,9'),
    ('gym', 'Johto_VioletCity', '18,18'),
    ('tower-railings', 'Johto_SproutTower_1F', '5,6'),
    ('tower-portrait', 'Johto_SproutTower_3F', '9,2'),
    ('gym-floor', 'Johto_VioletGym', '5,11'),
    ('school-floor', 'Johto_EarlsAcademy', '6,10'),
    ('cave-barrier', 'Johto_Route31', '34,6'),
    ('bridge-approach', 'Johto_VioletCity', '23,17'),
    ('center-violet', 'Johto_VioletCity', '31,26'),
    ('center-cherrygrove', 'Johto_CherrygroveCity', '14,6'),
    ('bridge-planks', 'Johto_VioletCity', '24,11'),
    ('tower-door', 'Johto_VioletCity', '23,12'),
    ('tower-threshold', 'Johto_SproutTower_1F', '9,13'),
]


def render(output, binary):
    output.mkdir(parents=True, exist_ok=True)
    for name, world, spawn in SHOTS:
        subprocess.run([
            str(binary), '--map', world, '--spawn='+spawn, '--frames', '120',
            *(['--hold','left'] if name=='tower-railings' else []),
            '--screenshot', str(output/(name+'.png')),
        ], check=True)

    # Always use integer enlargement for actual game pixels.
    contact = Image.new('RGB', (1536, 752), '#19242b')
    draw = ImageDraw.Draw(contact)
    for i, (name, world, _) in enumerate(SHOTS[:6]):
        x, y = 16+i%3*512, 12+i//3*376
        draw.text((x, y), world, fill='white')
        shot = Image.open(output/(name+'.png'))
        contact.paste(shot.resize((480, 320), Image.Resampling.NEAREST), (x, y+24))
    contact.save(output/'johto-landmarks-v2-in-game.png')

    from render_johto_azalea import capture_map
    violet = capture_map('violet', 'Johto_VioletCity', 40, 36, output, binary)
    reference = Image.open(ROOT/'docs/reviews/johto-landmarks-preview-v1.png')
    board = Image.new('RGB', (1040, 1816), '#19242b')
    draw = ImageDraw.Draw(board)
    rows = [
        ('Tower silhouette, eaves, facade', (12, 12, 619, 583), 'tower'),
        ('Tower interior: Crystal 1F layout', (245, 414, 562, 734), 'room'),
        ('Bridge deck, rails and stone treads', (12, 647, 619, 1207), 'bridge'),
        ('Entrance scale: native Gen3 reference', None, 'cave'),
    ]
    for i, (label, box, name) in enumerate(rows):
        y = 12+i*452
        draw.text((16, y), label, fill='white')
        draw.text((16, y+18), 'Reference', fill='#b8c8cc')
        draw.text((536, y+18), 'Actual game / 2x integer scale', fill='#b8c8cc')
        if box:
            source = Image.open(ROOT/'docs/references/johto/sprout-tower-version-layouts-user.png') if name=='room' else reference
            art = source.crop(box)
            art.thumbnail((480, 398), Image.Resampling.NEAREST)
        else:
            art = Image.open(output/'gen3-cave.png').resize((480, 320), Image.Resampling.NEAREST)
        board.paste(art, (16+(480-art.width)//2, y+42))
        shot = violet.crop((272,0,464,176)) if name=='tower' else Image.open(output/(name+'.png'))
        board.paste(shot.resize((shot.width*2, shot.height*2), Image.Resampling.NEAREST), (536, y+42))
    board.save(output/'johto-landmarks-v2-comparison.png')

    # Audit all statue groups and compact stairs at the same actual game scale.
    details = Image.new('RGB', (1488, 712), '#19242b')
    draw = ImageDraw.Draw(details)
    for i, (name, label) in enumerate([
        ('tower-stairs', 'Single-tile stairs'),
        ('tower-statue', 'Bellsprout statue / OW character scale'),
        ('tower-south1', '1F / entrance pair'),
        ('tower-south2', '2F / south statue'),
        ('room3', '3F / north pair'),
        ('tower-south3', '3F / south pair'),
    ]):
        x, y = 8+i%3*496, 8+i//3*352
        draw.text((x, y), label, fill='white')
        shot = Image.open(output/(name+'.png'))
        details.paste(shot.resize((480, 320), Image.Resampling.NEAREST), (x, y+20))
    details.save(output/'johto-tower-stairs-and-statues.png')

    scale = Image.new('RGB', (1488, 360), '#19242b')
    draw = ImageDraw.Draw(scale)
    for i, (name, label) in enumerate([
        ('gen3-house-stairs', 'Native Gen3 / player house'),
        ('gen3-tower-stairs', 'Native Gen3 / Pokemon Tower'),
        ('tower-stairs', 'Johto / compact stair opening'),
    ]):
        x = 8+i*496
        draw.text((x, 8), label, fill='white')
        shot = Image.open(output/(name+'.png'))
        scale.paste(shot.resize((480, 320), Image.Resampling.NEAREST), (x, 28))
    scale.save(output/'johto-tower-stair-scale.png')

    exterior=Image.new('RGB',(1472,520),'#19242b');draw=ImageDraw.Draw(exterior)
    for i,(name,label) in enumerate([('cave','Dark Cave / timber barrier'),('gym','Violet Gym / GYM facade plate')]):
        x=8+i*736;draw.text((x,8),label,fill='white')
        exterior.paste(Image.open(output/(name+'.png')).resize((720,480),Image.Resampling.NEAREST),(x,32))
    exterior.save(output/'johto-violet-details.png')
    timber=Image.new('RGB',(1488,712),'#19242b');draw=ImageDraw.Draw(timber)
    for i,(name,label) in enumerate([
        ('room','Continuous staggered planks'),
        ('tower-stairs','Complete stair treads / stringers'),
        ('tower-railings','Railing footprint beside the player'),
        ('tower-portrait','Bellsprout portrait / layered statue background'),
        ('gym-floor','Shared timber floor / Violet Gym'),
        ('school-floor','Shared timber floor / Academy'),
    ]):
        x,y=8+i%3*496,8+i//3*352
        draw.text((x,y),label,fill='white')
        shot=Image.open(output/(name+'.png'))
        timber.paste(shot.resize((480,320),Image.Resampling.NEAREST),(x,y+20))
    timber.save(output/'johto-tower-timber-details.png')
    exterior_detail_review(output)
    entry_material_review(output,binary)
    tower_layout_review(output,binary)
    retro_detail_review(output)


def entry_material_review(output,binary):
    board=Image.new('RGB',(1472,1040),'#19242b');draw=ImageDraw.Draw(board)
    for i,(name,label) in enumerate([
        ('bridge-planks','Bridge / twelve planks with varied grain'),
        ('tower-door','Sprout Tower / solid timber door'),
        ('tower-threshold','Tower hall / restored red entrance mat'),
        ('center-violet','Pokemon Center / clear space above the door frame'),
    ]):
        x,y=8+i%2*736,8+i//2*520
        draw.text((x,y),label,fill='white')
        shot=Image.open(output/(name+'.png'))
        board.paste(shot.resize((720,480),Image.Resampling.NEAREST),(x,y+24))
    board.save(output/'johto-entry-material-details.png')
    opening=Image.new('RGB',(1152,424),'#19242b');draw=ImageDraw.Draw(opening)
    for i,frames in enumerate((6,10,14)):
        path=output/f'tower-door-opening-{frames}.png'
        subprocess.run([str(binary),'--map','Johto_VioletCity','--spawn=23,11',
                        '--hold','up','--frames',str(frames),'--screenshot',str(path)],
                       check=True,stdout=subprocess.DEVNULL)
        draw.text((i*384+16,8),f'Actual door entry / frame {frames}',fill='white')
        detail=Image.open(path).crop((100,26,140,90))
        opening.paste(detail.resize((240,384),Image.Resampling.NEAREST),(i*384+72,32))
    opening.save(output/'johto-tower-door-opening.png')


def exterior_detail_review(output):
    """Unobstructed real game views and integer crops of the three shared props."""
    board=Image.new('RGB',(1536,736),'#19242b');draw=ImageDraw.Draw(board)
    for i,(name,label,box,scale) in enumerate([
        ('cave-barrier','Dark Cave / complete timber barrier',(88,28,152,68),6),
        ('center-violet','Pokemon Center / enamel medallion',(76,4,164,80),4),
        ('bridge-approach','Bridge / continuous stone treads',(96,0,160,64),5),
    ]):
        x=16+i*512
        draw.text((x,12),label,fill='white')
        shot=Image.open(output/(name+'.png'))
        board.paste(shot.resize((480,320),Image.Resampling.NEAREST),(x,36))
        draw.text((x,376),f'Native pixel detail / {scale}x',fill='#b8c8cc')
        detail=shot.crop(box)
        detail=detail.resize((detail.width*scale,detail.height*scale),Image.Resampling.NEAREST)
        board.paste(detail,(x+(480-detail.width)//2,402))
    board.save(output/'johto-exterior-material-details.png')


def retro_detail_review(output):
    """Check the original carving silhouette alongside actual floor variation."""
    board=Image.new('RGB',(1008,664),'#19242b');draw=ImageDraw.Draw(board)
    reference=Image.open(ROOT/'docs/references/johto/sprout-tower-painting-crystal.png')
    actual=Image.open(output/'tower3-full.png').crop((144,0,176,16))
    for x,im,label in [
        (16,reference,'Crystal original / 32x16 native detail'),
        (512,actual,'Actual game / original carving silhouette'),
    ]:
        draw.text((x,12),label,fill='white')
        board.paste(im.resize((448,224),Image.Resampling.NEAREST),(x,36))
    for x,name,label in [
        (16,'room3','Actual 3F / portrait and floor variation'),
        (512,'room','Actual 1F / floor across the wider hall'),
    ]:
        draw.text((x,298),label,fill='white')
        board.paste(Image.open(output/(name+'.png')).resize((480,320),Image.Resampling.NEAREST),(x,324))
    board.save(output/'johto-tower-retro-details.png')


def tower_layout_review(output,binary):
    """Assemble full plans from overlapping real engine captures.

    The tilemap debug header supplies the actual camera offset. Choose pixels
    away from each capture's player; all scenery and NPC pixels remain untouched.
    """
    for floor in (1,2,3):
        result=Image.new('RGB',(320,256));covered=set()
        for sx,sy in [(7,4),(12,4),(7,11),(12,11)]:
            stem=output/f'tower{floor}-{sx}-{sy}'
            subprocess.run([str(binary),'--map',f'Johto_SproutTower_{floor}F',
                            '--spawn',f'{sx},{sy}','--frames','120','--screenshot',str(stem)+'.png',
                            '--debug-tilemap',str(stem)+'.txt'],check=True,stdout=subprocess.DEVNULL)
            header=Path(str(stem)+'.txt').read_text().splitlines()[0]
            cx,cy=map(int,header.split()[-2:])
            shot=Image.open(str(stem)+'.png').convert('RGB')
            for y in range(max(0,cy),min(256,cy+160)):
                for x in range(max(0,cx),min(320,cx+240)):
                    if sx*16-8<=x<sx*16+24 and sy*16-20<=y<sy*16+20:continue
                    if (x,y) not in covered:
                        result.putpixel((x,y),shot.getpixel((x-cx,y-cy)));covered.add((x,y))
        assert len(covered)==320*256,'incomplete engine mosaic'
        result.save(output/f'tower{floor}-full.png')
    source=Image.open(ROOT/'docs/references/johto/sprout-tower-version-layouts-user.png')
    board=Image.new('RGB',(1584,1104),'#19242b');draw=ImageDraw.Draw(board)
    for i,(x0,x1) in enumerate([(245,562),(650,967),(1056,1373)]):
        x=16+i*528;draw.text((x,12),f'Crystal reference / {i+1}F',fill='white')
        ref=source.crop((x0,414,x1,734)).resize((512,512),Image.Resampling.NEAREST)
        board.paste(ref,(x,36))
        draw.text((x,562),f'Actual Gen3 engine mosaic / {i+1}F',fill='white')
        actual=Image.open(output/f'tower{i+1}-full.png').crop((32,0,288,256))
        board.paste(actual.resize((512,512),Image.Resampling.NEAREST),(x,586))
    board.save(output/'johto-crystal-tower-layout-comparison.png')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=Path('/tmp/johto-landmarks-review'))
    parser.add_argument('--binary', type=Path, default=ROOT/'target/debug/firered-app')
    args = parser.parse_args()
    render(args.output.resolve(), args.binary.resolve())
