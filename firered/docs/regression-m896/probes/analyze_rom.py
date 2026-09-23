#!/usr/bin/env python3
"""M896: read the ROM scan (rom_scan.lua's dumps) — which frame's pixels carry
the box, which frame's VRAM carries its tilemap, which frame's EWRAM carries
the draw task — and name the frames relative to the press."""
import json
from pathlib import Path

from PIL import Image, ImageChops

D = Path("/tmp/m896")
TAGS = ["P-1", "P"] + [f"P+{k}" for k in range(1, 13)]


def load(p):
    return Image.open(p).convert("RGB").point(lambda v: (v >> 3) << 3)


print("== pixels ==")
prev = None
for t in TAGS:
    im = load(D / "rom" / f"rom_{t}.png")
    if prev is not None:
        d = ImageChops.difference(prev[1], im)
        n = sum(1 for x in d.convert("L").getdata() if x)
        print(f"  {prev[0]:>4} -> {t:>4}: {n:6d} px  bbox {d.getbbox()}")
    prev = (t, im)

# rows of interest: the box text area
BOX = (8, 100, 184, 145)


def ink(im, rect):
    n = 0
    for y in range(rect[1], rect[3]):
        for x in range(rect[0], rect[2]):
            r, g, b = im.getpixel((x, y))
            if r + g + b < 300:
                n += 1
    return n


print("== ink in the box band (8,100)-(184,145) ==")
for t in TAGS:
    im = load(D / "rom" / f"rom_{t}.png")
    print(f"  {t:>4}: {ink(im, BOX)}")

print("== EWRAM diffs ==")
prev = None
for t in TAGS:
    cur = (D / "ewram" / f"ew_{t}.bin").read_bytes()
    if prev is not None:
        base, name = prev
        addrs = [i for i in range(len(cur)) if cur[i] != base[i]]
        print(f"  {name:>4} -> {t:>4}: {len(addrs)} bytes change")
    prev = (cur, t)

print("== VRAM (BG tiles+map) diffs ==")
prev = None
for t in TAGS:
    cur = (D / "vram" / f"vr_{t}.bin").read_bytes()
    if prev is not None:
        base, name = prev
        addrs = [i for i in range(len(cur)) if cur[i] != base[i]]
        print(f"  {name:>4} -> {t:>4}: {len(addrs)} bytes change  first={addrs[:3]}")
    prev = (cur, t)


def scan_tasks(buf, base=0x02000000):
    """struct Task: func (4), isActive (1), priority (1): ROM pointers with
    priority 80 are the field message box's own task."""
    out = []
    for a in range(0, len(buf) - 0x28, 4):
        ptr = int.from_bytes(buf[a:a + 4], "little")
        if 0x08000000 <= ptr < 0x09000000 and buf[a + 4] == 1:
            out.append((base + a, ptr, buf[a + 5],
                        int.from_bytes(buf[a + 6:a + 8], "little")))
    return out


print("== candidate tasks (ROM func ptr + isActive), priority 80 flagged ==")
for t in TAGS:
    buf = (D / "ewram" / f"ew_{t}.bin").read_bytes()
    cands = scan_tasks(buf)
    prio = [c for c in cands if c[2] == 80]
    print(f"  {t:>4}: {len(cands)} tasks, prio80: "
          + ", ".join(f"{a:08X}/data0={d}" for a, p, pr, d in prio))
