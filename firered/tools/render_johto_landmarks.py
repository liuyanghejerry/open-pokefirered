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


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=Path('/tmp/johto-landmarks-review'))
    parser.add_argument('--binary', type=Path, default=ROOT/'target/debug/firered-app')
    args = parser.parse_args()
    render(args.output.resolve(), args.binary.resolve())
