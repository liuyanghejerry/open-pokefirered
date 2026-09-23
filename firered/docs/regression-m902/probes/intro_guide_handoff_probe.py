#!/usr/bin/env python3
"""M902 的快速探针：只跑端口那一侧。

真机的 120 帧由 oracle 的 `intro_guide_handoff` 场景抓好
（`shots/rom_intro_guide_handoff_f*.png`），这个探针把那些帧拷进一个临时目录、
只驱一次端口（`rust_scenes` 里那个自己的 server，与整场 oracle 走的完全是同一
条路），逐帧比一遍 —— 改一处代码 ~40 秒就知道门控红不红。判别性验证也是在它
上面做的（`revert_probes.py`）。

用法：
  python3 docs/regression-m902/probes/intro_guide_handoff_probe.py \\
      --work /tmp/m902/oracle1 --out /tmp/m902/probe1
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
                    help="oracle 的 output 目录（里面有 shots/rom_intro_guide_handoff_f*.png）")
    ap.add_argument("--out", required=True, help="探针自己的临时目录（必须为空或不存）")
    ap.add_argument("--quiet", action="store_true", help="只打印红的那几帧")
    args = ap.parse_args()
    work, out = Path(args.work), Path(args.out)
    shots = work / "shots"
    out_shots = out / "shots"
    out_shots.mkdir(parents=True, exist_ok=True)
    for i in range(vo.SCENE_INTRO_GUIDE_HANDOFF_FRAMES):
        src = shots / f"rom_intro_guide_handoff_f{i:02d}.png"
        if not src.exists():
            raise SystemExit(f"缺真机帧 {src}（先跑一次 oracle 的 intro_guide_handoff）")
        shutil.copy(src, out_shots / src.name)
    pngs = vo.rust_scenes(out, out_shots, ["intro_guide_handoff"],
                          save_name="ours-intro_guide_handoff.json")
    off = []
    for i in range(vo.SCENE_INTRO_GUIDE_HANDOFF_FRAMES):
        rom = shots / f"rom_intro_guide_handoff_f{i:02d}.png"
        ours = pngs[f"intro_guide_handoff_f{i:02d}"]
        st = vo.diff_stats(vo.load(rom), vo.load(ours))
        if st["diff_pixels"]:
            off.append((i, st["diff_pixels"]))
        if st["diff_pixels"] or not args.quiet:
            print(f"f{i:03d}: {st['diff_pixels']}px bbox={st['bbox']}", flush=True)
    print("diff frames:", off, f"({len(off)}/{vo.SCENE_INTRO_GUIDE_HANDOFF_FRAMES})")
    return 1 if off else 0


if __name__ == "__main__":
    raise SystemExit(main())
