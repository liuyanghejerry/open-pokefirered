#!/usr/bin/env python3
"""Cross-compare the ROM's per-frame shots against the port's captures (same
frame index = the same frame after the box press)."""
import sys
from pathlib import Path
from PIL import Image, ImageChops


def q(im):
    """Quantize to GBA 5-bit colour per channel (the oracle's own rule)."""
    return im.convert("RGB").point(lambda v: (v >> 3) << 3)


def d(a, b, exclude=None):
    diff = ImageChops.difference(q(a), q(b))
    if exclude:
        x0, y0, x1, y1 = exclude
        for y in range(y0, y1):
            for x in range(x0, x1):
                diff.putpixel((x, y), (0, 0, 0))
    px = diff.load()
    n, box = 0, None
    xs, ys = [], []
    for y in range(diff.height):
        for x in range(diff.width):
            if px[x, y] != (0, 0, 0):
                n += 1
                xs.append(x)
                ys.append(y)
    if n:
        box = (min(xs), min(ys), max(xs) + 1, max(ys) + 1)
    return n, box


rom_dir = Path(sys.argv[1])
port_dir = Path(sys.argv[2])
lo, hi = int(sys.argv[3]), int(sys.argv[4])
exclude = None
if len(sys.argv) > 5:
    exclude = tuple(int(v) for v in sys.argv[5].split(","))

for f in range(lo, hi + 1):
    a = rom_dir / f"r_{f:04d}.png"
    b = port_dir / f"p_{f:04d}.png"
    if not a.exists() or not b.exists():
        print(f"f{f:>4}  (missing)")
        continue
    n, box = d(Image.open(a), Image.open(b), exclude)
    print(f"f{f:>4}  {n:>5} px  bbox={box}")
