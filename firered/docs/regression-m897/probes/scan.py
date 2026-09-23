#!/usr/bin/env python3
"""Frame-by-frame read of a capture dir: ink in the box's text area, the diff
against the previous captured frame, and the bbox of that diff."""
import json
import sys
from pathlib import Path
from PIL import Image, ImageChops

DIR = Path(sys.argv[1])
LO = int(sys.argv[2]) if len(sys.argv) > 2 else 0
HI = int(sys.argv[3]) if len(sys.argv) > 3 else 10 ** 9
PAT = sys.argv[4] if len(sys.argv) > 4 else "p_*.png"

INK_BOX = (8, 100, 184, 145)


def ink(im):
    px = im.load()
    n = 0
    for y in range(INK_BOX[1], INK_BOX[3]):
        for x in range(INK_BOX[0], INK_BOX[2]):
            r, g, b = px[x, y][:3]
            if r < 128 and g < 128 and b < 128:
                n += 1
    return n


files = sorted(DIR.glob(PAT))
prev = None
rows = []
for f in files:
    idx = int(f.stem.split("_")[-1])
    if idx < LO or idx > HI:
        prev = None if idx < LO else prev
        if idx < LO:
            prev = Image.open(f).convert("RGB")
            continue
    im = Image.open(f).convert("RGB")
    row = {"frame": idx, "ink": ink(im)}
    if prev is not None:
        d = ImageChops.difference(im, prev)
        bbox = d.getbbox()
        n = sum(1 for p in d.getdata() if p != (0, 0, 0))
        row["diff"] = n
        row["bbox"] = list(bbox) if bbox else None
    rows.append(row)
    prev = im

for r in rows:
    print(f"f{r['frame']:>4} ink={r['ink']:>5} diff={r.get('diff', '-'):>6} "
          f"bbox={r.get('bbox')}")
