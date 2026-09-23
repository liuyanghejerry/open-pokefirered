#!/usr/bin/env python3
"""M900 probe helper: frame-to-frame delta per shot (bbox + pixel count)."""
import sys
from pathlib import Path

from PIL import Image, ImageChops


def main():
    pat = sys.argv[1]
    base = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("/tmp/m900/probe/shots")
    prev = None
    for p in sorted(base.glob(pat)):
        im = Image.open(p).convert("RGB")
        if prev is not None:
            d = ImageChops.difference(im, prev[1]).convert("L")
            bbox = d.getbbox()
            n = sum(1 for v in d.getdata() if v)
            print(f"{p.name}: {n}px bbox={bbox}")
        prev = (p, im)


if __name__ == "__main__":
    main()
