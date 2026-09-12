#!/usr/bin/env python3
"""Locate the player sprite in FRLG screenshots by the red-cap colour
cluster. Usage: player_locator.py <png> [<png>...] — prints (px_x, px_y,
cluster_size) per file, or None when no red cap is visible.

Caveat (M365): the indoor doormat / sign tiles also match the red rule;
disambiguate by cluster size (cap ~15-30 px at step-2 sampling) or by
tracking the cluster that MOVES between consecutive shots.
"""
import sys
from PIL import Image

def player_pos(path):
    im = Image.open(path).convert("RGB")
    w, h = im.size
    px = im.load()
    xs, ys, n = 0, 0, 0
    for y in range(0, h, 2):
        for x in range(0, w, 2):
            r, g, b = px[x, y]
            if r > 190 and 40 < g < 130 and b < 90:
                xs += x; ys += y; n += 1
    if n == 0:
        return None
    return (xs // n, ys // n, n)

for p in sys.argv[1:]:
    print(p, "->", player_pos(p))
