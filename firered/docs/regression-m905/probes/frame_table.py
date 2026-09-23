#!/usr/bin/env python3
"""逐帧读数表：一串 PNG 的相邻帧差（+ bbox），可选与另一串同号帧逐帧比。

    # 真机那一串自己的台阶（`shot i` = 按键后第 i+1 帧）
    python3 docs/regression-m905/probes/frame_table.py \\
        --shots /tmp/m905/pre1/shots --prefix rom_field_scroll_f --press 0

    # 跨侧逐帧比（真机 vs 端口，同一帧号）
    python3 docs/regression-m905/probes/frame_table.py \\
        --shots /tmp/m905/pre1/shots --prefix rom_field_scroll_f \\
        --against /tmp/m905/pre1/shots --prefix2 ours_field_scroll_f --press 0

`--press N` 表示「第 0 张 = 按键后第 N+1 帧」，打印时把绝对帧号也算出来。
"""
import argparse
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402
from PIL import ImageChops  # noqa: E402


def bbox_of(a, b):
    return ImageChops.difference(a, b).getbbox()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--shots", required=True, type=Path)
    ap.add_argument("--prefix", required=True)
    ap.add_argument("--start", type=int, default=0)
    ap.add_argument("--end", type=int, default=None)
    ap.add_argument("--against", type=Path, default=None)
    ap.add_argument("--prefix2", default=None)
    ap.add_argument("--press", type=int, default=0,
                    help="第 0 张是按键后第 press+1 帧")
    args = ap.parse_args()

    def frames(d, prefix):
        out = []
        i = args.start
        while args.end is None or i <= args.end:
            p = d / f"{prefix}{i:02d}.png"
            if not p.exists():
                break
            out.append((i, p))
            i += 1
        return out

    fs = frames(args.shots, args.prefix)
    if not fs:
        raise SystemExit(f"没有帧：{args.shots}/{args.prefix}*.png")
    prev = None
    print(f"# {args.prefix}*：{len(fs)} 帧", flush=True)
    for i, p in fs:
        img = vo.load(p)
        if prev is None:
            step = f"{'-':>7} {'-':>22}"
        else:
            step = f"{vo.diff_stats(prev, img)['diff_pixels']:>7} " \
                   f"{str(bbox_of(prev, img)):>22}"
        line = f"f{i:02d} (按键+{i + 1 + args.press:3d})  自差 {step}"
        if args.against and args.prefix2:
            q = args.against / f"{args.prefix2}{i:02d}.png"
            if q.exists():
                st = vo.diff_stats(vo.load(q), img)
                line += f"   跨侧 {st['diff_pixels']:>6}px " \
                        f"bbox={st['bbox']}"
            else:
                line += "   跨侧 缺帧"
        print(line, flush=True)
        prev = img


if __name__ == "__main__":
    raise SystemExit(main())
