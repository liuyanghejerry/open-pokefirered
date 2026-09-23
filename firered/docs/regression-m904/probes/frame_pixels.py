#!/usr/bin/env python3
"""M904 的量尺（像素侧）：把一串逐帧 PNG 读成「每帧与上一帧的差 + 那颗 Ⓐ 光标
自己的 `y2`」。

    python3 docs/regression-m904/probes/frame_pixels.py \
        --pattern '/tmp/m904-work/shots/rom_intro_guide_turn_f*.png' \
        --box 225,144,240,157

`--box x0,y0,x1,y1` 是那颗光标的格子（不含屏幕底边那条带子）。`y2` 是用**红通道**
读的：精灵的墨是 `gStandardMenuPalette` 的红（5bit (28,1,1)），底图那几种颜色红
通道要么是 0（引导屏的蓝）要么不红（皮卡丘页的白/浅蓝），所以「格子里最上面一行
红通道 > 0 的像素」就是箭头的顶 —— 淡出到 16 时它整颗等于底色，那一格报 `-`。

输出：`fNNN d=<与上一帧差多少 px> bbox=… ink_top=<箭头最上面一行|-> ink_px=<红像素数>`。
"""
import argparse
import glob
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts"))
from visual_oracle import load  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pattern", required=True, nargs="+")
    ap.add_argument("--box", required=True, help="x0,y0,x1,y1 —— 光标那一格")
    args = ap.parse_args()
    x0, y0, x1, y1 = (int(v) for v in args.box.split(","))
    files = sorted({f for p in args.pattern for f in glob.glob(p)})
    if not files:
        raise SystemExit(f"没有匹配 {args.pattern}")
    prev = None
    for i, f in enumerate(files):
        img = Image.open(f).convert("RGB")
        data = list(img.getdata())
        line = f"f{i:03d}"
        if prev is not None:
            diff = [j for j, (a, b) in enumerate(zip(prev, data)) if a != b]
            if diff:
                xs = [j % 240 for j in diff]
                ys = [j // 240 for j in diff]
                line += (f" d={len(diff):5d} bbox=({min(xs)},{min(ys)})-"
                         f"({max(xs)},{max(ys)})")
            else:
                line += " d=    0"
        else:
            line += " d=    -"
        ink_top, ink_px = "-", 0
        for y in range(y0, y1):
            n = 0
            for x in range(x0, x1):
                if data[y * 240 + x][0] > 6:
                    n += 1
            if n and ink_top == "-":
                ink_top = y
            ink_px += n
        line += f" ink_top={ink_top:>3} ink_px={ink_px:3d}"
        print(line, flush=True)
        prev = data


if __name__ == "__main__":
    sys.exit(main())
