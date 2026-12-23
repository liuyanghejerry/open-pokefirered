#!/usr/bin/env python3
"""Extract player-back battle sprites (M350) from the decomp
graphics/pokemon/<species>/back.png (64x64 palette, index 0 transparent)
into assets/battle_backs.bin + battle_backs.json, matching the
battle_fronts.* layout. Unown letter forms (graphics/pokemon/unown/<f>/)
go to unown_backs.bin (28 x 64x64 RGBA).
"""
import os
import json, os, sys
from PIL import Image

DECOMP = sys.argv[1] if len(sys.argv) > 1 else (os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or os.path.join(os.path.dirname(__file__), "..", "..", "..", "tmp", "pokefirered"))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
POKE = os.path.join(DECOMP, "graphics", "pokemon")

fronts = json.load(open(os.path.join(ROOT, "assets", "battle_fronts.json")))
species = sorted(fronts.keys())

def frame(path):
    # Top 64x64 frame (multi-form sheets like deoxys stack 64-high frames).
    im = Image.open(path)
    assert im.size[0] == 64 and im.size[1] % 64 == 0, (path, im.size)
    pal = im.getpalette()
    idx = im.load()
    trans = im.info.get("transparency", 0)
    out = bytearray()
    for y in range(64):
        for x in range(64):
            i = idx[x, y]
            if i == trans:
                out += b"\0\0\0\0"
            else:
                r, g, b = pal[i * 3:i * 3 + 3]
                out += bytes((r, g, b, 255))
    return bytes(out)

back_index = {}
blob = bytearray()
missing = []
for sp in species:
    p = os.path.join(POKE, sp, "back.png")
    if not os.path.exists(p):
        missing.append(sp)
        continue
    back_index[sp] = len(blob)
    blob += frame(p)

with open(os.path.join(ROOT, "assets", "battle_backs.bin"), "wb") as f:
    f.write(blob)
json.dump(back_index, open(os.path.join(ROOT, "assets", "battle_backs.json"), "w"))
print(f"backs: {len(back_index)} species, {missing and 'missing: %s' % missing or 'none'}")

# Unown letter forms: graphics/pokemon/unown/<form>/back.png, 28 forms in
# decomp letter order (a..z, exclamation, question).
unown_dir = os.path.join(POKE, "unown")
# Decomp letter order: a..z (letters 0..25), exclamation_mark (26),
# question_mark (27) — NOT filesystem sort order.
forms = [chr(ord("a") + i) for i in range(26)] + [
    "exclamation_mark", "question_mark"]
present = set(d for d in os.listdir(unown_dir) if os.path.isdir(os.path.join(unown_dir, d)))
assert set(forms) == present, (sorted(present))
print("unown forms: 28 in letter order")
ublob = bytearray()
for f in forms:
    ublob += frame(os.path.join(unown_dir, f, "back.png"))
open(os.path.join(ROOT, "assets", "unown_backs.bin"), "wb").write(ublob)
json.dump(forms, open(os.path.join(ROOT, "assets", "unown_backs.json"), "w"))
print(f"unown backs: {len(forms)} forms, {len(ublob)} bytes; backs.bin {len(blob)} bytes")
