#!/usr/bin/env python3
"""M905 的真机「停下那一刻」扫描：盒子 A 之后**不按第二个 A**，200..245 帧
一帧一张 —— 找端到端的两件事：

  * 打印机停在 `\\l` 的哪一帧（最后一个「箭头格之外还有变化」的帧）；
  * 之后屏幕上还在动的是什么（等待光标自己的钟：只有箭头格在变）。

然后与 `field_scroll` 场景的第一张（按键后第 1 帧）比一次：差值应当**只有箭头
那一格**（`TextPrinterClearDownArrow` 的擦除），右边（滚动）这时候还没有。

    python3 docs/regression-m905/probes/rom_scroll_scan.py \\
        --work /tmp/m905/pre1 --out /tmp/m905/rom-park
"""
import argparse
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402
from PIL import ImageChops  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True, help="跑过 oracle 的目录（有 rom.gba/states/）")
    ap.add_argument("--out", required=True)
    ap.add_argument("--first", type=int, default=200)
    ap.add_argument("--last", type=int, default=245)
    ap.add_argument("--mgba", type=Path, default=vo.MGBA_HEADLESS)
    args = ap.parse_args()
    work, out = Path(args.work), Path(args.out)
    shots = out / "shots"
    shots.mkdir(parents=True, exist_ok=True)
    if not (out / "rom.gba").exists():
        shutil.copy(work / "rom.gba", out / "rom.gba")
    if not (out / "states").exists():
        shutil.copytree(work / "states", out / "states")
    lines = [
        "load " + str(work / "states" / "house_1f.ss1"),
        f"wait {vo.SETTLE_FRAMES}",
        "hold UP 32", "wait 20",
        "hold LEFT 64", "wait 20",
        "hold UP 16", "wait 20",
        "hold A 1",                       # the box opens (frame 0)
        f"wait {args.first - 1}",         # frames 1..first-1
    ] + [f"shot {shots / f'rom_park_f{i:03d}.png'}"
         for i in range(args.first, args.last + 1)]
    vo.run_rom_script(out, lines, "rom_park", args.mgba)
    # 一帧一格：文字还在打字时差值的 bbox 横跨盒内一整行（宽几十像素），
    # 光标自己的钟只动它那一格（宽 ≤ 16、在 y ≥ 130 那一条带子里）。
    prev = None
    parked = None
    print(f"# 真机 {args.first}..{args.last} 逐帧（自差）", flush=True)
    for i in range(args.first, args.last + 1):
        p = shots / f"rom_park_f{i:03d}.png"
        img = vo.load(p)
        if prev is None:
            print(f"f{i:03d}        -", flush=True)
        else:
            bbox = ImageChops.difference(prev, img).getbbox()
            st = vo.diff_stats(prev, img)
            # 等待光标那一格在笔尖上（x = 200..210，`(200,138)-(210,145)`
            # 量到的），行尾的字也在这一条带子里、但起点在 200 左边。
            cursor = bool(bbox) and bbox[0] >= 196
            print(f"f{i:03d}  {st['diff_pixels']:>6}px bbox={bbox}"
                  f"{'  ← 光标格子' if cursor and bbox else ''}", flush=True)
            if st["diff_pixels"] and not cursor:
                parked = i
        prev = img
    print(f"# 最后一个「不是光标格」的变化帧 = 打印机停在 `\\l` 的那一帧："
          f"{parked}", flush=True)
    scene0 = work / "shots" / "rom_field_scroll_f00.png"
    if scene0.exists() and parked is not None:
        a = vo.load(shots / f"rom_park_f{parked:03d}.png")
        b = vo.load(scene0)
        st = vo.diff_stats(a, b)
        print(f"# 停住那一帧 vs 按键后第 1 帧：{st['diff_pixels']}px "
              f"bbox={st['bbox']}", flush=True)
        print(f"#   （差值应当只有等待光标那一格 = TextPrinterClearDownArrow "
              f"的擦除）", flush=True)


if __name__ == "__main__":
    raise SystemExit(main())
