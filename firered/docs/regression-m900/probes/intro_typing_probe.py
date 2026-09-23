#!/usr/bin/env python3
"""M900 的快速探针：只跑端口那一侧。

真机的 60 帧由 oracle 的 `intro_typing` 场景抓好（`rom_intro_typing_f*.png`，
它要 setup + 一次真机驱动），这个探针把那些帧拷进一个临时目录、只驱一次端口
（`rust_scenes` 里那个自己的 server，与整场 oracle 走的完全是同一条路），逐帧
比一遍 —— 改一处代码只要 ~40 秒就能知道门控红不红。判别性验证就是在这个探针
上做的：把 `fresh_print_reveal()` 改回 0、`tick_printer` 里的
`break_wait += …` 改回不收费，读数见 `intro_typing_probe_pre_fix.log`。

用法：
  python3 docs/regression-m900/probes/intro_typing_probe.py \\
      --work /tmp/m900/oracle64/oracle --out /tmp/m900/probe-fixed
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
                    help="oracle 的 output 目录（里面要有 shots/rom_intro_typing_f*.png）")
    ap.add_argument("--out", required=True, help="探针自己的临时目录（必须为空或不存）")
    args = ap.parse_args()
    work, out = Path(args.work), Path(args.out)
    shots = work / "shots"
    out_shots = out / "shots"
    out_shots.mkdir(parents=True, exist_ok=True)
    for i in range(vo.SCENE_INTRO_TYPING_FRAMES):
        src = shots / f"rom_intro_typing_f{i:02d}.png"
        if not src.exists():
            raise SystemExit(f"缺真机帧 {src}（先跑一次 oracle 的 intro_typing）")
        shutil.copy(src, out_shots / src.name)
    pngs = vo.rust_scenes(out, out_shots, ["intro_typing"],
                          save_name="ours-intro_typing.json")
    off = []
    for i in range(vo.SCENE_INTRO_TYPING_FRAMES):
        rom = shots / f"rom_intro_typing_f{i:02d}.png"
        ours = pngs[f"intro_typing_f{i:02d}"]
        # `vo.load` 就是 oracle 自己那条路（240x160 校验 + 5 bit 量化）—— 端口
        # 渲染器的 8 bit 取整差在这里被抹掉，与整场 oracle 的读数一致。
        st = vo.diff_stats(vo.load(rom), vo.load(ours))
        print(f"f{i:02d} (box frame + {i}): {st['diff_pixels']}px bbox={st['bbox']}",
              flush=True)
        if st["diff_pixels"]:
            off.append((i, st["diff_pixels"]))
    print("diff frames:", off)
    return 1 if off else 0


if __name__ == "__main__":
    raise SystemExit(main())
