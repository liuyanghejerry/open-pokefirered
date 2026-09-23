#!/usr/bin/env python3
"""M901 探针 A 的分析：把 `rom_handoff_scan.py` 抓的那串帧读成一帧一行的表。

每帧报四个数：
  * `vs0`   与 f000（离场 press 那一帧，皮卡丘第 3 页的稳态）的像素差
  * `prev`  与上一帧的像素差 —— 静止段 = 0，写字/换页/加载都是尖峰
  * `ink`   非黑像素数 —— 淡到黑是 0，Oak 演讲底图是几千上万
  * `cur`   皮卡丘那颗文字光标自己的格 (217,137)-(240,160) 的非黑像素数

用法：
  python3 docs/regression-m901/probes/analyse_handoff_scan.py [--shots ...]
"""
import argparse
from pathlib import Path

from PIL import Image, ImageChops

CURSOR = (217, 137, 241, 161)


def stats(path, ref, prev):
    img = Image.open(path).convert("RGB")
    ink = sum(1 for p in img.getdata() if p != (0, 0, 0))
    cur = sum(1 for p in img.crop(CURSOR).getdata() if p != (0, 0, 0))
    d0 = ImageChops.difference(img, ref).getbbox()
    n0 = sum(1 for p in ImageChops.difference(img, ref).getdata() if p != (0, 0, 0))
    n1 = sum(1 for p in ImageChops.difference(img, prev).getdata() if p != (0, 0, 0))
    return {"ink": ink, "cur": cur, "vs0": n0, "vs0_bbox": d0, "prev": n1}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--shots", default="/tmp/m901/work/scan")
    ap.add_argument("--frames", type=int, default=340)
    args = ap.parse_args()
    shots = Path(args.shots)
    ref = Image.open(shots / "f000.png").convert("RGB")
    prev = ref
    rows = []
    for i in range(args.frames + 1):
        p = shots / f"f{i:03d}.png"
        if not p.exists():
            break
        st = stats(p, ref, prev)
        prev = Image.open(p).convert("RGB")
        rows.append((i, st))
        print(f"f{i:03d} ink={st['ink']:5d} cur={st['cur']:3d} "
              f"vs0={st['vs0']:5d} prev={st['prev']:5d} bbox={st['vs0_bbox']}",
              flush=True)
    # 拐点小结：静止段、第一次变黑、第一次变亮、盒子落地
    still = [i for i, st in rows if st["prev"] == 0]
    print("\n== 静止帧（与上一帧 0 px）==", flush=True)
    runs, start = [], None
    for i, st in rows:
        if st["prev"] == 0:
            start = i if start is None else start
        elif start is not None:
            runs.append((start, i - 1))
            start = None
    if start is not None:
        runs.append((start, rows[-1][0]))
    print(" ".join(f"{a}-{b}" if a != b else str(a) for a, b in runs if b - a >= 1), flush=True)
    print("\n== ink 的走势（每帧都列，密集段折叠）==", flush=True)


if __name__ == "__main__":
    main()
