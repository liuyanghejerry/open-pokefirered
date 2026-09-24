#!/usr/bin/env python3
"""M910 探针 A 的分析：把 `rom_nidoran_scan.py` 抓的那串帧读成一帧一行的表，
并把每一个拐点标出来（球出现/开/壳/消失、精灵的现身与落点、白闪的两趟）。

读数（每帧）：
  * `ball`   球那一块 (94,60)-(106,72) 里非背景的像素数（红顶 + 白的下半）
  * `ink`    消息窗口那一条 (16,124)-(224,152) 的深色像素数
  * `wash`   背景那一块 (0,140)-(8,152) 的平均亮度 —— 白闪的台阶一眼看出来
  * `prev`   与上一帧的像素差

用法：
  python3 docs/regression-m910/probes/analyse_nidoran_scan.py [--shots ...]
"""
import argparse
from pathlib import Path

from PIL import Image, ImageChops


def stats(path, prev):
    img = Image.open(path).convert("RGB")
    d = img.load()
    ball = 0
    for y in range(60, 72):
        for x in range(94, 106):
            r, g, b = d[x, y]
            if not (200 < r < 240 and 230 < g < 250):  # the Oak backdrop's pale green
                ball += 1
    ink = sum(1 for y in range(124, 152) for x in range(16, 224) if sum(d[x, y]) < 480)
    wash = sum(sum(d[x, y]) for y in range(140, 152) for x in range(0, 8)) / 96.0
    n1 = -1
    if prev is not None:
        n1 = sum(1 for p in ImageChops.difference(img, prev).getdata() if p != (0, 0, 0))
    return ball, ink, round(wash, 1), n1


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--shots", default="/tmp/m910/work/scan")
    ap.add_argument("--frames", type=int, default=0)
    ap.add_argument("--first", type=int, default=560)
    args = ap.parse_args()
    shots = Path(args.shots)
    files = sorted(shots.glob("f*.png"))
    if args.frames:
        files = files[: args.frames]
    prev = None
    for p in files:
        i = int(p.stem[1:])
        if i < args.first:
            prev = Image.open(p).convert("RGB")
            continue
        ball, ink, wash, n1 = stats(p, prev)
        mark = ""
        if ball and (prev is not None):
            mark = " ball"
        print(f"{p.stem} ball={ball:4d} ink={ink:4d} wash={wash:6.1f} prev={n1:6d}{mark}",
              flush=True)
        prev = Image.open(p).convert("RGB")


if __name__ == "__main__":
    main()
