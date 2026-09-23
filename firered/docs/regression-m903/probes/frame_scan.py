#!/usr/bin/env python3
"""M903 的量尺：把一张张 PNG 读成「每帧亮度 + 与上一帧的差」。

用法：
  python3 docs/regression-m903/probes/frame_scan.py <glob> [--step N] [--mean-only]

每一行：`fNNN mean=… dBG=…(bbox)`；`dBG` 是与**上一帧**的差（像素数 + bbox），
用来找那条淡一帧一格踩在哪几帧上。`--mean-only` 只打亮度（M902 那张表就是这个）。
"""
import argparse
import glob
import sys
from pathlib import Path


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("pattern", nargs="+")
    ap.add_argument("--step", type=int, default=1)
    ap.add_argument("--start", type=int, default=0,
                    help="从第几张开始打（帧号仍按整串数）")
    ap.add_argument("--mean-only", action="store_true")
    ap.add_argument("--limit", type=int, default=0)
    args = ap.parse_args()
    files = sorted({f for p in args.pattern for f in glob.glob(p)})
    if not files:
        raise SystemExit(f"没有匹配 {args.pattern}")
    prev = None
    for i, f in enumerate(files):
        if i < args.start:
            continue
        if (i - args.start) % args.step:
            continue
        if args.limit and i - args.start > args.limit:
            break
        img = Image.open(f).convert("RGB")
        px = list(img.getdata())
        mean = sum(sum(p) for p in px) / (len(px) * 3)
        line = f"f{i:03d} mean={mean:8.3f}"
        if prev is not None and not args.mean_only:
            diff = [j for j, (a, b) in enumerate(zip(prev, px)) if a != b]
            if diff:
                xs = [j % 240 for j in diff]
                ys = [j // 240 for j in diff]
                line += (f"  d={len(diff):5d} bbox=({min(xs)},{min(ys)})-"
                         f"({max(xs)},{max(ys)})")
            else:
                line += "  d=    0"
        print(line, flush=True)
        prev = px
    if not args.mean_only:
        # 收尾再打一遍「与上一帧相同」的连续段，方便找空档
        pass


if __name__ == "__main__":
    from PIL import Image  # noqa: E402
    sys.exit(main())
