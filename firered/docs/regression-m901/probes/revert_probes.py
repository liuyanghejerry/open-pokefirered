#!/usr/bin/env python3
"""M901 的判别性探针：把每一处被门控证明的语义**单独**改回旧行为，看门控红不红。

只跑端口那一侧（复用 oracle 抓好的真机帧，`--work` 那个目录里的
`shots/rom_intro_handoff_f*.png`），每一轮：改一处 `game.rs` → 重编 release →
跑一遍 `intro_handoff_probe.main()`（逐帧比）→ 记下红掉的帧号 → 还原。

用法：
  python3 docs/regression-m901/probes/revert_probes.py --work /tmp/m901/gate1 \\
      --log docs/regression-m901/probes/revert_probes.log [--only A,C]
"""
import argparse
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "docs" / "regression-m901" / "probes"))

import visual_oracle as vo  # noqa: E402
import frlg  # noqa: E402

GAME = ROOT / "crates" / "firered-app" / "src" / "game.rs"

# 每一处：名字、说明、以及 (旧片段, 新片段) —— 从当前（改后）的源码里替换
VARIANTS = [
    ("A", "离场那条链整个退回旧行为（第 3 页按下 A 走 26 帧的 `Flip` 到页面 6，"
          "第 18 帧跳去 Oak 演讲背景 + 盒子）",
     [("""                if !back && to_page >= Self::oak_speech_start() {
                    self.exit = Some(PikaExit::new());
                    self.oak_box = false;
                    return None;
                }
                if to_page >= pika_first {""",
       """                if to_page >= pika_first {""")]),
    ("B", "光标消失的那一帧：`CURSOR_LAST` 1 → 0（退到「第 1 帧就没」）",
     [("const CURSOR_LAST: u32 = 1;", "const CURSOR_LAST: u32 = 0;")]),
    ("C", "淡到黑起头那一帧：`FADE_OUT` 26 → 25（早一帧）",
     [("const FADE_OUT: u32 = 26;", "const FADE_OUT: u32 = 25;")]),
    ("D", "皮卡丘那三块 sprite 走的是 BG 那一半的系数（OBJ 慢一帧那条不成立）",
     [("""            0,
            1,
            fade.1,
        );
        blit_intro_sprite_frame(
            fb,
            firered_data::intro_gen::PIKACHU_EARS,""",
       """            0,
            1,
            fade.0,
        );
        blit_intro_sprite_frame(
            fb,
            firered_data::intro_gen::PIKACHU_EARS,""")]),
    ("E", "盒子不等打印（页面 6 一上来就画盒子）",
     [("""        if !box_up {
            return;
        }""",
       """        if false {
            return;
        }""")]),
    ("F", "打印那一帧也 tick 一次打印机（每个字早一帧）",
     [("""            // 打印那一帧就是 `OakSpeechPrintMessage` 的那一趟 —— 打印机的第一趟
            // 已经印在 `fresh_print_reveal` 里了，这一帧不能再 tick 一次
            // （ROM 的 `RunTextPrinters` 一帧只跑一趟），否则后面每个字都早一帧。
            return None;
        }""",
       """        }""")]),
    ("G", "Oak 那一屏的底图不混那条淡入的系数",
     [("""        if fade.0 > 0 {
            apply_black_fade(fb, fade.0 as i32);
        }
        // The platform is OBJ (three `gOamData_AffineOff_ObjBlend_32x32`""",
       """        // The platform is OBJ (three `gOamData_AffineOff_ObjBlend_32x32`""")]),
    ("H", "那条淡入的 delay 5 退回 0（每两帧一步）",
     [("""            self.fade_in = Some(crate::fade::PaletteFade::begin(
                5,""",
       """            self.fade_in = Some(crate::fade::PaletteFade::begin(
                0,""")]),
    ("I", "黑屏那 80 帧退回 79 帧",
     [("const BLACK_HOLD: u32 = 80;", "const BLACK_HOLD: u32 = 79;")]),
    ("J", "淡到黑那条的步长 2 退回 0（每帧一步）",
     [("""            self.out = Some(crate::fade::PaletteFade::begin(
                2,""",
       """            self.out = Some(crate::fade::PaletteFade::begin(
                0,""")]),
]


def build_release():
    """Rebuild the debug-server binary the harness drives (the *feature* build,
    which `frlg.ensure_binary` owns: it caches per process, so the flag is reset
    for each variant)."""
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
        pngs = vo.rust_scenes(out, out / "shots", ["intro_handoff"],
                              save_name=f"ours-{name}.json")
        off = []
        for i in range(vo.SCENE_INTRO_HANDOFF_FRAMES):
            rom = work / "shots" / f"rom_intro_handoff_f{i:02d}.png"
            ours = pngs[f"intro_handoff_f{i:02d}"]
            st = vo.diff_stats(vo.load(rom), vo.load(ours))
            if st["diff_pixels"]:
                off.append((i, st["diff_pixels"]))
        return off
    finally:
        GAME.write_text(original)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", default="/tmp/m901/gate1")
    ap.add_argument("--out", default="/tmp/m901/revert")
    ap.add_argument("--log", default=str(Path(__file__).with_suffix(".log")))
    ap.add_argument("--only", default="")
    args = ap.parse_args()
    work, out = Path(args.work), Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    only = {s.strip() for s in args.only.split(",") if s.strip()}
    lines = []
    for name, desc, patches in VARIANTS:
        if only and name not in only:
            continue
        off = run_variant(name, desc, patches, work, out)
        head = ", ".join(f"f{i}={n}px" for i, n in off[:8])
        row = (f"{name}: {len(off)}/{vo.SCENE_INTRO_HANDOFF_FRAMES} 帧红 —— {desc}\n"
               f"    {head}{' …' if len(off) > 8 else ''}")
        print(row, flush=True)
        lines.append(row)
    Path(args.log).write_text("\n".join(lines) + "\n")
    print("log:", args.log)


if __name__ == "__main__":
    main()
