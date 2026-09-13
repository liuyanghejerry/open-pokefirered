#!/usr/bin/env python3
"""Where does the battle scene's diff live? (M381 evidence helper)

Region breakdown of `battle_oaks_lab_rival`, run over the two frames the
oracle wrote. Non-overlapping partition of the 240x160 screen; the rects
are placed on the ROM frame's own chrome. Also re-measures the health box
ink extents using `healthbox.pal`'s border colour, and the two battler
sprites, so the "background and sprites are identical" claim is checked by
the same run that prints the numbers.

  python3 docs/regression-m381/visual_oracle/region_breakdown.py \
      /tmp/vo-battle/shots /tmp/vo-battle/shots/rom_battle_oaks_lab_rival.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
import visual_oracle as vo  # noqa: E402

SHOTS = Path(sys.argv[1] if len(sys.argv) > 1
             else "/tmp/vo-battle/shots")
REGIONS = [
    ("opponent health box", (0, 8, 120, 48)),
    ("opponent mon slot", (120, 8, 240, 72)),
    ("player health box", (120, 72, 240, 112)),
    ("player mon slot", (0, 48, 120, 112)),
    ("message box", (0, 112, 124, 160)),
    ("action menu box", (124, 112, 240, 160)),
]
SPRITES = [("opponent front pic core", (144, 20, 208, 60)),
           ("player back pic core", (36, 52, 100, 108))]


def main():
    rom_png = SHOTS / "rom_battle_oaks_lab_rival.png"
    ours_png = SHOTS / "ours_battle_oaks_lab_rival.png"
    rq, oq = vo.load(rom_png), vo.load(ours_png)
    rom, ours = Image.open(rom_png).convert("RGB"), Image.open(ours_png).convert("RGB")
    w, h = rq.size
    rb, ob = rq.tobytes(), oq.tobytes()
    mask = bytearray(w * h)
    for y in range(h):
        for x in range(w):
            i = (y * w + x) * 3
            if rb[i:i + 3] != ob[i:i + 3]:
                mask[y * w + x] = 1
    def rect_diff(x0, y0, x1, y1):
        return sum(mask[y * w + x] for y in range(y0, y1) for x in range(x0, x1))

    stats = vo.diff_stats(rq, oq)
    print(f"total diff: {sum(mask)} px of {w * h} ({stats['diff_pct']}%)  "
          f"offset {stats['best_offset']}  bbox {stats['bbox']}")
    print()
    used = bytearray(w * h)
    for name, (x0, y0, x1, y1) in REGIONS:
        for y in range(y0, y1):
            for x in range(x0, x1):
                used[y * w + x] = 1
        n, tot = rect_diff(x0, y0, x1, y1), (x1 - x0) * (y1 - y0)
        print(f"{name:22s} rect=({x0:3d},{y0:3d})-({x1:3d},{y1:3d})  "
              f"{n:5d}px /{tot:5d} = {100 * n / tot:5.1f}% of the rect")
    bg_n = bg_tot = 0
    for y in range(h):
        for x in range(w):
            if not used[y * w + x]:
                bg_tot += 1
                bg_n += mask[y * w + x]
    print(f"{'everything else':22s} (背景与精灵带)              "
          f"{bg_n:5d}px /{bg_tot:5d} = {100 * bg_n / bg_tot:5.1f}% of the rect")
    print()
    for label, (x0, y0, x1, y1) in SPRITES:
        print(f"{label:22s} ({x0},{y0})-({x1},{y1}): {rect_diff(x0, y0, x1, y1)} px")
    print()
    pal = (ROOT / "assets" / "battle_interface" / "palette.bin").read_bytes()
    border = (pal[6 * 4], pal[6 * 4 + 1], pal[6 * 4 + 2])
    print(f"health box ink extents (border colour {border} = healthbox.pal slot 6):")
    for label, img, box in (("ROM  opponent", rom, (0, 0, 160, 60)),
                            ("OURS opponent", ours, (0, 0, 160, 60)),
                            ("ROM  player", rom, (100, 60, 240, 125)),
                            ("OURS player", ours, (100, 60, 240, 125))):
        px = img.load()
        pts = [(x, y) for y in range(box[1], box[3]) for x in range(box[0], box[2])
               if all(abs(px[x, y][k] - border[k]) <= 8 for k in range(3))]
        xs = [p[0] for p in pts]
        ys = [p[1] for p in pts]
        print(f"  {label:14s} {(min(xs), min(ys))}-{(max(xs), max(ys))}  "
              f"{max(xs) - min(xs) + 1}x{max(ys) - min(ys) + 1}  ({len(pts)} px)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
