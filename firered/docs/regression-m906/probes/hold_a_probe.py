#!/usr/bin/env python3
"""M906 的快速探针：真机那一串自己的台阶 + 只跑端口那一侧的跨侧逐帧比。

真机的帧由 oracle 的 `field_hold_a` 场景抓好（`shots/rom_field_hold_a_f*.png`
外加按键**前**那一帧 `rom_field_hold_a_pre.png`），这个探针把它们拷进一个临时
目录、只驱一次端口（`rust_scenes`，与整场 oracle 完全同一条路），然后：

* 「自差」列：真机相邻帧的差 + bbox —— 「上膛那一帧画面不动」「按住之间一帧一
  个字」「松手之后回到 4 帧一拍」这三条都是从它读出来的；
* 「跨侧」列：真机 vs 端口，同一帧号，门控就是这一列。

    python3 docs/regression-m906/probes/hold_a_probe.py \\
        --work /tmp/m906/pre1 --out /tmp/m906/probe1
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
    names = ["rom_field_hold_a_pre.png"] + [
        f"rom_field_hold_a_f{i:02d}.png" for i in range(vo.SCENE_HOLD_FRAMES)]
    for name in names:
        src = shots / name
        if not src.exists():
            raise SystemExit(f"缺真机帧 {src}（先跑一次 oracle 的 field_hold_a）")
        shutil.copy(src, out_shots / name)
    pngs = vo.rust_scenes(out, out_shots, ["field_hold_a"],
                          save_name="ours-field_hold_a.json")
    pre_rom = vo.load(work / "shots" / "rom_field_hold_a_pre.png")
    pre_ours = vo.load(pngs["field_hold_a_pre"])
    st = vo.diff_stats(pre_rom, pre_ours)
    print(f"pre (按键前一帧 = 42 帧打字): 跨侧 {st['diff_pixels']:>6}px "
          f"bbox={st['bbox']}", flush=True)
    off = []
    prev = pre_rom
    for i in range(vo.SCENE_HOLD_FRAMES):
        rom = vo.load(work / "shots" / f"rom_field_hold_a_f{i:02d}.png")
        ours = vo.load(pngs[f"field_hold_a_f{i:02d}"])
        st = vo.diff_stats(rom, ours, exclude=vo.SCENE_EXCLUDE.get("field_hold_a"))
        self_st = vo.diff_stats(prev, rom)
        pad = ImageChops.difference(prev, rom).getbbox()
        if st["diff_pixels"]:
            off.append((i, st["diff_pixels"]))
        if st["diff_pixels"] or not args.quiet:
            print(f"f{i:02d} (按键+{i:2d}): 自差 {self_st['diff_pixels']:>6}px "
                  f"bbox={str(pad):>22}   跨侧 {st['diff_pixels']:>6}px "
                  f"bbox={st['bbox']}", flush=True)
        prev = rom
    print("diff frames:", off, f"({len(off)}/{vo.SCENE_HOLD_FRAMES})")
    return 1 if off else 0


if __name__ == "__main__":
    raise SystemExit(main())
