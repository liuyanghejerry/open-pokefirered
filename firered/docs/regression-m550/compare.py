#!/usr/bin/env python3
"""M550 before/after: the `\\l` scroll and the SYMBOLS page, stacked.

  python3 docs/regression-m550/compare.py

`before/` holds the same drive run against a pre-M550 build. Each pair is
written 3x nearest-neighbour into `side-by-side.png`, and the differing pixels
inside the region that matters (the dialogue box / the keyboard block) are
printed.
"""
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
SCALE = 3
# label -> (crop box, what it shows)
ROWS = [
    ("1-sign", (0, 112, 240, 160), "plaque parked on the `\\l`"),
    ("2-scrolled", (0, 112, 240, 160), "after the window scrolled a line"),
    ("3-symbols", (0, 50, 180, 130), "naming screen: SYMBOLS page"),
    ("4-typed", (0, 20, 140, 60), "the name row after the apostrophe key"),
]

tiles = []
report = {}
for label, box, note in ROWS:
    before = Image.open(HERE / "before" / f"{label}.png").convert("RGB").crop(box)
    after = Image.open(HERE / f"{label}.png").convert("RGB").crop(box)
    diff = sum(1 for a, b in zip(before.getdata(), after.getdata()) if a != b)  # noqa: E501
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
