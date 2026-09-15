#!/usr/bin/env python3
"""M549 before/after: the same two screens, pre-fix and post-fix, stacked.

  python3 docs/regression-m549/compare.py

Writes `side-by-side.png` (each screen's message box, pre-fix row above the
post-fix row, 3x nearest-neighbour so the pixels can be read) and prints the
number of differing pixels inside each box.
"""
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
# The message box's own rectangle on the 240x160 screen (both screens put the
# text in the same bottom box).
BOX = (0, 112, 240, 160)
SCALE = 3
LABELS = ["1-battle", "2-nes", "3-lab"]

rows = []
report = {}
for label in LABELS:
    before = Image.open(HERE / "before" / f"{label}.png").convert("RGB").crop(BOX)
    after = Image.open(HERE / f"{label}.png").convert("RGB").crop(BOX)
    diff = sum(
        1
        for a, b in zip(before.getdata(), after.getdata())
        if a != b
    )
    report[label] = diff
    rows.append((label, before, after))

w, h = BOX[2] - BOX[0], BOX[3] - BOX[1]
gap = 6
canvas = Image.new("RGB", (w * SCALE, (h * SCALE + gap) * len(rows) * 2 + gap), (24, 24, 32))
d = ImageDraw.Draw(canvas)
y = gap
for label, before, after in rows:
    for tag, img in (("before", before), ("after", after)):
        canvas.paste(img.resize((w * SCALE, h * SCALE), Image.NEAREST), (0, y))
        d.text((4, y + 2), f"{label} {tag}", fill=(255, 224, 96))
        y += h * SCALE + gap
canvas.save(HERE / "side-by-side.png")
for label, diff in report.items():
    print(f"{label}: {diff} differing pixels in the message box (of {w * h})")
print(f"wrote {HERE / 'side-by-side.png'}")
