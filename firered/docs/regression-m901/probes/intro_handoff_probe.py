#!/usr/bin/env python3
"""M901 的快速探针：只跑端口那一侧。

真机的 305 帧由 oracle 的 `intro_handoff` 场景抓好（`rom_intro_handoff_f*.png`，
要一次 setup + 一次真机驱动），这个探针把那些帧拷进一个临时目录、只驱一次端口
（`rust_scenes` 里那个自己的 server，与整场 oracle 走的完全是同一条路），逐帧比
一遍 —— 改一处代码只要 ~40 秒就能知道门控红不红。判别性验证也是在这个探针上做
的（`--revert` 选择要退化哪一处语义）。

用法：
  python3 docs/regression-m901/probes/intro_handoff_probe.py \\
      --work /tmp/m901/gate1 --out /tmp/m901/probe
"""
import argparse
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True,
                    help="oracle 的 output 目录（里面有 shots/rom_intro_handoff_f*.png）")
    ap.add_argument("--out", required=True, help="探针自己的临时目录（必须为空或不存）")
    ap.add_argument("--quiet", action="store_true", help="只打印红的那几帧")
    args = ap.parse_args()
    work, out = Path(args.work), Path(args.out)
    shots = work / "shots"
    out_shots = out / "shots"
    out_shots.mkdir(parents=True, exist_ok=True)
    for i in range(vo.SCENE_INTRO_HANDOFF_FRAMES):
        src = shots / f"rom_intro_handoff_f{i:02d}.png"
        if not src.exists():
            raise SystemExit(f"缺真机帧 {src}（先跑一次 oracle 的 intro_handoff）")
        shutil.copy(src, out_shots / src.name)
    pngs = vo.rust_scenes(out, out_shots, ["intro_handoff"],
                          save_name="ours-intro_handoff.json")
    off = []
    for i in range(vo.SCENE_INTRO_HANDOFF_FRAMES):
        rom = shots / f"rom_intro_handoff_f{i:02d}.png"
        ours = pngs[f"intro_handoff_f{i:02d}"]
        # `vo.load` 就是 oracle 自己那条路（240x160 校验 + 5 bit 量化）—— 端口
        # 渲染器的 8 bit 取整差在这里被抹掉，与整场 oracle 的读数一致。
        st = vo.diff_stats(vo.load(rom), vo.load(ours))
        if st["diff_pixels"]:
            off.append((i, st["diff_pixels"]))
        if st["diff_pixels"] or not args.quiet:
            print(f"f{i:03d}: {st['diff_pixels']}px bbox={st['bbox']}", flush=True)
    print("diff frames:", off, f"({len(off)}/{vo.SCENE_INTRO_HANDOFF_FRAMES})")
    return 1 if off else 0


if __name__ == "__main__":
    raise SystemExit(main())
