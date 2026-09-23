#!/usr/bin/env python3
"""M903 的判别性探针：把这一片每一处被门控证明的语义**单独**改回旧行为，看门控红不红。

只跑端口那一侧（复用 oracle / 探针抓好的真机帧），每一轮：改一处 `game.rs` → 重编
release → 跑一遍 `intro_guide_turn_probe`（逐帧比）→ 记下红掉的帧号 → 还原
（`finally`；进程被杀会留下那一轮的临时回退，所以跑完必须 `md5` 复验）。

用法：
  python3 docs/regression-m903/probes/revert_probes.py --work /tmp/m903/pre3 \\
      --log docs/regression-m903/probes/revert_probes.log [--only A,C]
"""
import argparse
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "docs" / "regression-m903" / "probes"))

import visual_oracle as vo  # noqa: E402
import frlg  # noqa: E402

GAME = ROOT / "crates" / "firered-app" / "src" / "game.rs"

VARIANTS = [
    ("A", "整条链退回旧的 12 帧模型（每帧 3 格、往黑里淡）",
     [("""            out: Some(crate::fade::PaletteFade::begin_target5(
                -1,
                0,
                16,
                Self::BLEND5,
                false,
            )),""",
       """            out: None,"""),
      ("    const BAR: u32 = 20;", "    const BAR: u32 = 1;"),
      ("    const LOAD: u32 = 28;", "    const LOAD: u32 = 1;"),
      ("    const INPUT: u32 = 47;", "    const INPUT: u32 = 13;"),
      ("    const BLEND5: [i32; 3] = [0, 15, 24];", "    const BLEND5: [i32; 3] = [0, 0, 0];")]),
    ("B", "淡的底色退回黑（`BLEND5` → 全 0：整屏往黑里淡）",
     [("    const BLEND5: [i32; 3] = [0, 15, 24];",
       "    const BLEND5: [i32; 3] = [0, 0, 0];")]),
    ("C", "淡混了调色板 13 那几条带（不跳过分隔线与顶条）",
     [("""                let start = 24 * SCREEN_W as usize * 4;
                let end = 152 * SCREEN_W as usize * 4;
                for px in fb.data[start..end].chunks_exact_mut(4) {""",
       """                for px in fb.data.chunks_exact_mut(4) {""")]),
    ("D", "整页在顶条那一帧就换（不等到 `LOAD`）",
     [("    const BAR: u32 = 20;", "    const BAR: u32 = 28;")]),
    ("E", "整页晚一帧载入（`LOAD` 28 → 29，那条淡回整条晚一帧）",
     [("    const LOAD: u32 = 28;", "    const LOAD: u32 = 29;")]),
    ("F", "输入早交回来（`INPUT` 47 → 44：驱动器那一场看不见，单测钉）",
     [("    const INPUT: u32 = 47;", "    const INPUT: u32 = 44;")]),
    ("G", "文字光标的底色退回黑（OBJ 那一半往黑里淡）",
     [("""                None => match self.guide_flip_fade() {
                    Some((_bg, obj)) => (obj, GuideFlip::BLEND5),""",
       """                None => match self.guide_flip_fade() {
                    Some((_bg, obj)) => (obj, [0, 0, 0]),""")]),
    ("H", "顶条不换新页（`BAR` 20 → 200：顶条整条翻页都是旧页的）",
     [("    const BAR: u32 = 20;", "    const BAR: u32 = 200;")]),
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
        (out / "states").mkdir(parents=True, exist_ok=True)
        for name_ in ("rom.gba",):
            if (work / name_).exists():
                shutil.copy(work / name_, out / name_)
        pngs = vo.rust_scenes(out, out / "shots", ["intro_guide_turn"],
                              save_name=f"ours-{name}.json")
        off = []
        for i in range(vo.SCENE_INTRO_GUIDE_TURN_FRAMES):
            rom = work / "shots" / f"rom_intro_guide_turn_f{i:02d}.png"
            ours = pngs[f"intro_guide_turn_f{i:02d}"]
            st = vo.diff_stats(vo.load(rom), vo.load(ours),
                               exclude=vo.SCENE_EXCLUDE.get("intro_guide_turn"))
            if st["diff_pixels"]:
                off.append((i, st["diff_pixels"]))
        return off
    finally:
        GAME.write_text(original)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", default="/tmp/m903/pre3")
    ap.add_argument("--out", default="/tmp/m903/revert")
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
        row = (f"{name}: {len(off)}/{vo.SCENE_INTRO_GUIDE_TURN_FRAMES} 帧红 —— {desc}\n"
               f"    {head}{' …' if len(off) > 8 else ''}")
        print(row, flush=True)
        lines.append(row)
    pathlib.Path(args.log).write_text("\n".join(lines) + "\n")
    print("log:", args.log)


if __name__ == "__main__":
    main()
