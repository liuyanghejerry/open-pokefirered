#!/usr/bin/env python3
"""M551 before/after: speaker colours and the keyboard's column table.

  python3 docs/regression-m551/compare.py

`before/` holds the same drive run against a pre-M551 build.
"""
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
SCALE = 3
ROWS = [
    ("1-lady", (0, 112, 240, 160), "the sign lady (WOMAN_1) speaking"),
    ("2-sign", (0, 112, 240, 160), "the house sign (no speaker)"),
    ("3-man", (0, 112, 240, 160), "the fat man (FAT_MAN) speaking"),
    ("5-letters", (0, 50, 180, 130), "naming screen: letters page"),
    ("4-symbols", (0, 50, 180, 130), "naming screen: symbols page"),
]

tiles = []
report = {}
for label, box, note in ROWS:
    before = Image.open(HERE / "before" / f"{label}.png").convert("RGB").crop(box)
    after = Image.open(HERE / f"{label}.png").convert("RGB").crop(box)
    diff = sum(1 for a, b in zip(before.getdata(), after.getdata()) if a != b)
    report[label] = (diff, box[2] - box[0], box[3] - box[1], note)
    tiles.append((label, before, after))

gap = 8
width = max(im.width for _, b, a in tiles for im in (b, a)) * SCALE
height = sum((max(b.height, a.height) * SCALE + gap + 12) * 2 for _, b, a in tiles) + gap
canvas = Image.new("RGB", (width, height), (24, 24, 32))
draw = ImageDraw.Draw(canvas)
y = gap
for label, before, after in tiles:
    for tag, img in (("before", before), ("after", after)):
        draw.text((4, y + 2), f"{label} {tag}", fill=(255, 224, 96))
        canvas.paste(
            img.resize((img.width * SCALE, img.height * SCALE), Image.NEAREST),
            (0, y + 12),
        )
        y += img.height * SCALE + gap + 12
canvas.save(HERE / "side-by-side.png")

for label, (diff, w, h, note) in report.items():
    print(f"{label}: {diff} differing pixels of {w * h} ({note})")
print(f"wrote {HERE / 'side-by-side.png'}")
