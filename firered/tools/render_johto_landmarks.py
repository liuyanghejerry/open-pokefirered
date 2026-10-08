#!/usr/bin/env python3
"""Capture native engine views and compare them with the approved art board."""
import argparse
from pathlib import Path
import subprocess

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
SHOTS = [
    ('cave', 'Johto_Route31', '34,5'),
    ('tower', 'Johto_VioletCity', '23,4'),  # Fixed camera for the entire building.
    ('bridge', 'Johto_VioletCity', '23,14'),
    ('room', 'Johto_SproutTower_1F', '6,4'),
    ('room2', 'Johto_SproutTower_2F', '6,8'),
    ('room3', 'Johto_SproutTower_3F', '6,4'),
    ('gen3-cave', 'Route10', '8,21'),
    ('tower-stairs', 'Johto_SproutTower_1F', '10,3'),
    ('tower-statue', 'Johto_SproutTower_1F', '5,11'),
    ('tower-south1', 'Johto_SproutTower_1F', '6,9'),
    ('tower-south2', 'Johto_SproutTower_2F', '6,9'),
    ('tower-south3', 'Johto_SproutTower_3F', '6,9'),
    ('gen3-house-stairs', 'PalletTown_PlayersHouse_1F', '9,2'),
    ('gen3-tower-stairs', 'PokemonTower_1F', '17,9'),
]


def render(output, binary):
    output.mkdir(parents=True, exist_ok=True)
    for name, world, spawn in SHOTS:
        subprocess.run([
            str(binary), '--map', world, '--spawn='+spawn, '--frames', '120',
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

    reference = Image.open(ROOT/'docs/reviews/johto-landmarks-preview-v1.png')
    board = Image.new('RGB', (1040, 1816), '#19242b')
    draw = ImageDraw.Draw(board)
    rows = [
        ('Tower silhouette, eaves, facade', (12, 12, 619, 583), 'tower'),
        ('Timber floor, columns, wall fixtures', (638, 12, 1241, 583), 'room'),
        ('Bridge deck, rails and stone treads', (12, 647, 619, 1207), 'bridge'),
        ('Entrance scale: native Gen3 reference', None, 'cave'),
    ]
    for i, (label, box, name) in enumerate(rows):
        y = 12+i*452
        draw.text((16, y), label, fill='white')
        draw.text((16, y+18), 'Reference', fill='#b8c8cc')
        draw.text((536, y+18), 'Actual game / 2x integer scale', fill='#b8c8cc')
        if box:
            art = reference.crop(box)
            art.thumbnail((480, 398), Image.Resampling.NEAREST)
        else:
            art = Image.open(output/'gen3-cave.png').resize((480, 320), Image.Resampling.NEAREST)
        board.paste(art, (16+(480-art.width)//2, y+42))
        shot = Image.open(output/(name+'.png'))
        board.paste(shot.resize((480, 320), Image.Resampling.NEAREST), (536, y+42))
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


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=Path('/tmp/johto-landmarks-review'))
    parser.add_argument('--binary', type=Path, default=ROOT/'target/debug/firered-app')
    args = parser.parse_args()
    render(args.output.resolve(), args.binary.resolve())
