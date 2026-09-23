#!/usr/bin/env python3
"""M903 的快速探针：只跑端口那一侧。

真机的 46 帧由 oracle 的 `intro_guide_turn` 场景抓好
（`shots/rom_intro_guide_turn_f*.png`），这个探针把那些帧拷进一个临时目录、
只驱一次端口（`rust_scenes` 里那个自己的 server，与整场 oracle 走的完全是同一
条路），逐帧比一遍 —— 改一处代码 ~40 秒就知道门控红不红。判别性验证也是在它
上面做的（`revert_probes.py`）。

用法：
  python3 docs/regression-m903/probes/intro_guide_turn_probe.py \\
      --work /tmp/m903/pre3 --out /tmp/m903/probe1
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
                    help="oracle 的 output 目录（里面有 shots/rom_intro_guide_turn_f*.png）")
    ap.add_argument("--out", required=True, help="探针自己的临时目录（必须为空或不存）")
    ap.add_argument("--quiet", action="store_true", help="只打印红的那几帧")
    args = ap.parse_args()
    work, out = Path(args.work), Path(args.out)
    shots = work / "shots"
    out_shots = out / "shots"
    out_shots.mkdir(parents=True, exist_ok=True)
    for name in ("rom.gba",):
        if not (out / name).exists() and (work / name).exists():
            shutil.copy(work / name, out / name)
    if (work / "states").exists() and not (out / "states").exists():
        shutil.copytree(work / "states", out / "states")
    for i in range(vo.SCENE_INTRO_GUIDE_TURN_FRAMES):
        src = shots / f"rom_intro_guide_turn_f{i:02d}.png"
        if not src.exists():
            raise SystemExit(f"缺真机帧 {src}（先跑一次 oracle 的 intro_guide_turn）")
        shutil.copy(src, out_shots / src.name)
    pngs = vo.rust_scenes(out, out_shots, ["intro_guide_turn"],
                          save_name="ours-intro_guide_turn.json")
    off = []
    for i in range(vo.SCENE_INTRO_GUIDE_TURN_FRAMES):
        rom = shots / f"rom_intro_guide_turn_f{i:02d}.png"
        ours = pngs[f"intro_guide_turn_f{i:02d}"]
        st = vo.diff_stats(vo.load(rom), vo.load(ours),
                           exclude=vo.SCENE_EXCLUDE.get("intro_guide_turn"))
        if st["diff_pixels"]:
            off.append((i, st["diff_pixels"]))
        if st["diff_pixels"] or not args.quiet:
            print(f"f{i:02d}: {st['diff_pixels']}px bbox={st['bbox']}", flush=True)
    print("diff frames:", off, f"({len(off)}/{vo.SCENE_INTRO_GUIDE_TURN_FRAMES})")
    return 1 if off else 0


if __name__ == "__main__":
    raise SystemExit(main())
