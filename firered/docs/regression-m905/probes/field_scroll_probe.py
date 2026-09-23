#!/usr/bin/env python3
"""M905 的快速探针：只跑端口那一侧。

真机的帧由 oracle 的 `field_scroll` 场景抓好（`shots/rom_field_scroll_f*.png`），
这个探针把它们拷进一个临时目录、只驱一次端口（`rust_scenes`，与整场 oracle 完全
同一条路），逐帧比一遍 —— 改一处代码 ~40 秒就知道门控红不红（判别性验证也在它
上面做）。

    python3 docs/regression-m905/probes/field_scroll_probe.py \\
        --work /tmp/m905/pre1 --out /tmp/m905/probe1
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
    ap.add_argument("--work", required=True, help="oracle 的 output 目录")
    ap.add_argument("--out", required=True)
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
    for i in range(vo.SCENE_SCROLL_FRAMES):
        src = shots / f"rom_field_scroll_f{i:02d}.png"
        if not src.exists():
            raise SystemExit(f"缺真机帧 {src}（先跑一次 oracle 的 field_scroll）")
        shutil.copy(src, out_shots / src.name)
    pngs = vo.rust_scenes(out, out_shots, ["field_scroll"],
                          save_name="ours-field_scroll.json")
    off = []
    for i in range(vo.SCENE_SCROLL_FRAMES):
        rom = shots / f"rom_field_scroll_f{i:02d}.png"
        ours = pngs[f"field_scroll_f{i:02d}"]
        st = vo.diff_stats(vo.load(rom), vo.load(ours),
                           exclude=vo.SCENE_EXCLUDE.get("field_scroll"))
        if st["diff_pixels"]:
            off.append((i, st["diff_pixels"]))
        if st["diff_pixels"] or not args.quiet:
            print(f"f{i:02d} (按键+{i + 1:2d}): {st['diff_pixels']:>6}px "
                  f"bbox={st['bbox']}", flush=True)
    print("diff frames:", off, f"({len(off)}/{vo.SCENE_SCROLL_FRAMES})")
    return 1 if off else 0


if __name__ == "__main__":
    raise SystemExit(main())
