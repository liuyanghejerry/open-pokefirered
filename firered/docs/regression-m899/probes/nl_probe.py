#!/usr/bin/env python3
"""M899 的快速探针：只跑端口那一侧。

真机的 17 帧由 oracle 的 `field_typing_nl` 场景抓好（`rom_field_typing_nl_f*.png`，
它要 setup + 一次真机驱动，约 3 分钟），这个探针复用那些帧，只驱一次端口
（`rust_scenes` 里那个自己的 server，与整场 oracle 走的完全是同一条路），
逐帧比一遍 —— 改一处代码只要 ~40 秒就能知道门控红不红。

用法：
  python3 docs/regression-m899/probes/nl_probe.py --work /tmp/m899/pre
"""
import argparse
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True,
                    help="oracle 的 output 目录（里面要有 shots/rom_field_typing_nl_f*.png）")
    args = ap.parse_args()
    work = Path(args.work)
    shots = work / "shots"
    pngs = vo.rust_scenes(work, shots, ["field_typing_nl"],
                          save_name="ours-field_typing_nl.json")
    off = []
    for i in range(vo.SCENE_NL_FRAMES):
        rom = shots / f"rom_field_typing_nl_f{i:02d}.png"
        ours = pngs[f"field_typing_nl_f{i:02d}"]
        # `vo.load` 就是 oracle 自己那条路（240x160 校验 + 5 bit 量化）—— 端口
        # 渲染器的 8 bit 取整差在这里被抹掉，与整场 oracle 的读数一致。
        st = vo.diff_stats(vo.load(rom), vo.load(ours))
        print(f"f{i:02d} ({vo.SCENE_NL_FIRST + i} after the press): "
              f"{st['diff_pixels']}px bbox={st['bbox']}", flush=True)
        if st["diff_pixels"]:
            off.append((i, st["diff_pixels"]))
    print("diff frames:", off)
    return 1 if off else 0


if __name__ == "__main__":
    raise SystemExit(main())
