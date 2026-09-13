#!/usr/bin/env python3
"""Locate the healthbox art inside a battle screenshot.

The battle HP boxes are OAM sprites made of the ROM's own art
(`assets/battle_interface/healthbox_{opponent,player}.bin`), so their screen
position can be recovered from any frame that shows them: slide the art over the
image and keep the offset where the most opaque art pixels match exactly.

Usage:
  locate_healthbox.py FRAME.png [--self-test]

Prints the best offset for the opponent's (128x32) and player's (128x64) box,
the match count behind it, and — with 5-bit colour quantisation like the visual
oracle — whether the match survives quantisation.
"""
import argparse
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ART = ROOT / "assets" / "battle_interface"
SCREEN_W, SCREEN_H = 240, 160


def art(name, w, h):
    blob = (ART / f"{name}.bin").read_bytes()
    img = Image.frombytes("RGBA", (w, h), blob)
    return img


def quantise(img):
    px = img.convert("RGB").load()
    out = {}
    for y in range(img.height):
        for x in range(img.width):
            r, g, b = px[x, y]
            out[(x, y)] = (r >> 3, g >> 3, b >> 3)
    return out


def best_offset(frame, box, region, step=1):
    """Slide `box` over `region` of `frame`; return (score, x, y, total)."""
    fpx = quantise(frame)
    bpx = box.load()
    x0, y0, x1, y1 = region
    best = (-1, None, None)
    for oy in range(y0, y1 + 1, step):
        for ox in range(x0, x1 + 1, step):
            score = 0
            total = 0
            ok = True
            for by in range(box.height):
                for bx in range(box.width):
                    r, g, b, a = bpx[bx, by]
                    if a == 0:
                        continue
                    total += 1
                    fx, fy = ox + bx, oy + by
                    if not (0 <= fx < SCREEN_W and 0 <= fy < SCREEN_H):
                        ok = False
                        break
                    q = fpx[(fx, fy)]
                    if q == (r >> 3, g >> 3, b >> 3):
                        score += 1
                if not ok:
                    break
            if not ok:
                continue
            if score > best[0]:
                best = (score, ox, oy, total)
    return best


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("frame", type=Path, nargs="?")
    ap.add_argument("--self-test", action="store_true", help="render a synthetic frame and locate it")
    args = ap.parse_args()

    if args.self_test:
        frame = Image.new("RGBA", (SCREEN_W, SCREEN_H), (0x28, 0x50, 0x88, 255))
        opp, ply = art("healthbox_opponent", 128, 32), art("healthbox_player", 128, 64)
        frame.alpha_composite(opp, (12, 14))
        frame.alpha_composite(ply, (100, 80))
        truth = {"opponent": (12, 14), "player": (100, 80)}
        frame = frame.convert("RGB")
    else:
        if args.frame is None:
            ap.error("FRAME.png or --self-test is required")
        frame = Image.open(args.frame).convert("RGB")
        truth = None

    results = []
    for name, size, region in (
        ("opponent", (128, 32), (0, 0, 120, 100)),
        ("player", (128, 64), (60, 40, 190, 120)),
    ):
        box = art(f"healthbox_{name}", *size)
        score, ox, oy, total = best_offset(frame, box, region)
        pct = 100.0 * score / total if total else 0.0
        results.append((name, ox, oy, score, total, pct))

    for name, ox, oy, score, total, pct in results:
        line = f"{name:9} best offset ({ox}, {oy})  match {score}/{total} = {pct:.1f}%"
        if truth:
            line += f"  (expected {truth[name]})"
        print(line)

    if args.self_test:
        ok = all(
            (ox, oy) == truth[name] for name, ox, oy, *_ in results
        )
        print("SELF-TEST:", "pass" if ok else "FAIL")
        return 0 if ok else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
