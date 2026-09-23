#!/usr/bin/env python3
"""M902 的判别性探针：把每一处被门控证明的语义**单独**改回旧行为，看门控红不红。

只跑端口那一侧（复用 oracle 抓好的真机帧），每一轮：改一处 `game.rs` → 重编
release → 跑一遍 `intro_guide_handoff_probe.main()`（逐帧比）→ 记下红掉的帧号 →
还原（`finally`；进程被杀会留下那一轮的临时回退，所以跑完必须 `md5` 复验）。

用法：
  python3 docs/regression-m902/probes/revert_probes.py --work /tmp/m902/oracle1 \\
      --log docs/regression-m902/probes/revert_probes.log [--only A,C]
"""
import argparse
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "docs" / "regression-m902" / "probes"))

import visual_oracle as vo  # noqa: E402
import frlg  # noqa: E402

GAME = ROOT / "crates" / "firered-app" / "src" / "game.rs"

VARIANTS = [
    ("A", "整条链退回旧行为（按键那一帧直接把皮卡丘第 1 页摆上屏，没有那 125 帧）",
     [("""                self.guide_exit = Some(GuideExit::new());
                return None;""",
       """                self.page += 1;
                return None;""")]),
    ("B", "按键那一帧就起淡出（原作是下一帧的 `ChangePage` 才起）",
     [("    const FADE_OUT: u32 = 1;", "    const FADE_OUT: u32 = 0;")]),
    ("C", "载入早一帧（`LOAD` 84 → 83：淡入整条早一帧）",
     [("    const CLEAR: u32 = 51;", "    const CLEAR: u32 = 50;")]),
    ("D", "载入晚一帧（`LOAD` 84 → 85）",
     [("    const CLEAR: u32 = 51;", "    const CLEAR: u32 = 52;")]),
    ("E", "黑屏那 32 帧退回 31 帧",
     [("    const BLACK_HOLD: u32 = 32;", "    const BLACK_HOLD: u32 = 31;")]),
    ("F", "那条淡入不混三块精灵（OBJ 那半退回不混）",
     [("""        if let Some((bg, obj)) = self.guide_exit_fade() {
            return (bg, obj);
        }""",
       """        if let Some((bg, _obj)) = self.guide_exit_fade() {
            return (bg, 0);
        }""")]),
    ("G", "文字光标的 bob 退回旧相位（M902 量到的 18 → 19）",
     [("    let t = frames as i32 - 18;", "    let t = frames as i32 - 19;")]),
    ("H", "链在手上时 `pika_fade` 那一遍照走（淡到黑的系数被减回去）",
     [("        if self.pika_fade > 0 && !self.guide_exit_owns_fade() {",
       "        if self.pika_fade > 0 {")]),
    ("I", "文字光标不销毁（`CURSOR_LAST` 51 → 200）",
     [("    const CURSOR_LAST: u32 = Self::CLEAR;",
       "    const CURSOR_LAST: u32 = 200;")]),
    ("J", "输入早 100 帧交回来（`INPUT` 125 → 25）",
     [("    const INPUT: u32 = Self::LOAD + 41;",
       "    const INPUT: u32 = 25;")]),
]


def build_release():
    frlg._built_this_run = False
    frlg.ensure_binary()


def run_variant(name, desc, patches, work, out_dir):
    original = GAME.read_text()
    patched = original
    for old, new in patches:
        if patched.count(old) != 1:
            raise SystemExit(f"variant {name}: pattern appears "
                             f"{patched.count(old)} times:\n{old[:200]}")
        patched = patched.replace(old, new)
    try:
        GAME.write_text(patched)
        build_release()
        out = out_dir / name
        if out.exists():
            shutil.rmtree(out)
        (out / "shots").mkdir(parents=True, exist_ok=True)
        pngs = vo.rust_scenes(out, out / "shots", ["intro_guide_handoff"],
                              save_name=f"ours-{name}.json")
        off = []
        for i in range(vo.SCENE_INTRO_GUIDE_HANDOFF_FRAMES):
            rom = work / "shots" / f"rom_intro_guide_handoff_f{i:02d}.png"
            ours = pngs[f"intro_guide_handoff_f{i:02d}"]
            st = vo.diff_stats(vo.load(rom), vo.load(ours))
            if st["diff_pixels"]:
                off.append((i, st["diff_pixels"]))
        return off
    finally:
        GAME.write_text(original)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", default="/tmp/m902/oracle1")
    ap.add_argument("--out", default="/tmp/m902/revert")
    ap.add_argument("--log", default=str(pathlib.Path(__file__).with_suffix(".log")))
    ap.add_argument("--only", default="")
    args = ap.parse_args()
    work, out = pathlib.Path(args.work), pathlib.Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    only = {s.strip() for s in args.only.split(",") if s.strip()}
    lines = []
    for name, desc, patches in VARIANTS:
        if only and name not in only:
            continue
        off = run_variant(name, desc, patches, work, out)
        head = ", ".join(f"f{i}={n}px" for i, n in off[:8])
        row = (f"{name}: {len(off)}/{vo.SCENE_INTRO_GUIDE_HANDOFF_FRAMES} 帧红 —— {desc}\n"
               f"    {head}{' …' if len(off) > 8 else ''}")
        print(row, flush=True)
        lines.append(row)
    pathlib.Path(args.log).write_text("\n".join(lines) + "\n")
    print("log:", args.log)


if __name__ == "__main__":
    main()
