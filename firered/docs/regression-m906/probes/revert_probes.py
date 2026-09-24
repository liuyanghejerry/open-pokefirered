#!/usr/bin/env python3
"""M906 的判别性探针：把新语义的每一处**单独**退回旧行为，重编，只跑端口的
`field_hold_a` 探针，看门控红不红；跑完还原。

    python3 docs/regression-m906/probes/revert_probes.py \\
        --work /tmp/m906/pre2 --out /tmp/m906/reverts

`--work` 是那一跑 oracle 的输出目录（要 `shots/rom_field_hold_a_f*.png` +
`rom_field_hold_a_pre.png`）。每一轮都会把 `game.rs` 的 md5 打出来（改前/改后），
最后恢复原样并再打一次。
"""
import argparse
import hashlib
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

GAME = ROOT / "crates" / "firered-app" / "src" / "game.rs"

# 每一组：名字、说明、要在 game.rs 里做的替换（old 必须唯一）
GROUPS = [
    ("baseline", "不回退（基线）", None),
    (
        "A",
        "上膛那一帧就多印一个字（`Armed` 直接印）",
        (
            """    if can_ab_speed_up_print && pad.new {
        *sped_up = true;
        return SpeedUp::Armed;""",
            """    if can_ab_speed_up_print && pad.new {
        *sped_up = true;
        return SpeedUp::Glyph;""",
        ),
    ),
    (
        "B",
        "打印机不晚一帧读 A/B（去掉 `pad_prev` 的那道 mem::replace）",
        (
            """        // 打印机看到的是**上一帧**的那两位（见 [`Dialogue::pad_prev`]）。
        let pad = std::mem::replace(&mut self.pad_prev, pad);""",
            """        // （判别性探针 B：不晚这一帧。）
        let _ = &mut self.pad_prev;""",
        ),
    ),
    (
        "C",
        "按住那一半不做（`JOY_HELD && hasPrintBeenSpedUp` → 每帧一个字没了）",
        (
            """    if zero_at_top || (pad.held && *sped_up) {
        return SpeedUp::Glyph;
    }""",
            """    if zero_at_top {
        return SpeedUp::Glyph;
    }""",
        ),
    ),
    (
        "D",
        "场地框那位 `canABSpeedUpPrint` 置 FALSE（按键完全不影响）",
        (
            """            pad_prev: SpeedUpPad::NONE,
            sped_up: false,
            can_ab_speed_up_print: true,
        }
    }

    /// The `FONT_SMALL` id""",
            """            pad_prev: SpeedUpPad::NONE,
            sped_up: false,
            can_ab_speed_up_print: false,
        }
    }

    /// The `FONT_SMALL` id""",
        ),
    ),
    (
        "E",
        "按键回到旧语义（`advance()` 把本段剩下的字一次打完）",
        (
            """            // `canABSpeedUpPrint` FALSE reads nothing at all, which is the same
            // no-op here (src/text.c:645).
            return true;
        }""",
            """            // `canABSpeedUpPrint` FALSE reads nothing at all, which is the same
            // no-op here (src/text.c:645). —— 探针 E：退回旧的「一次打完」。
            let page = &self.pages[self.page];
            self.revealed = page
                .scrolls
                .get(self.scrolls_done)
                .map(|k| page.chars_before(k + 1))
                .unwrap_or(self.page_len);
            self.break_wait = 0;
            self.apply_controls();
            return true;
        }""",
        ),
    ),
    (
        "F",
        "等待位那一帧也跑打字机（去掉 `wait_before`/`wait_after` 那道闸）",
        (
            """                        if d.tick_box() && !wait_before && !wait_after {""",
            """                        if d.tick_box() {""",
        ),
    ),
]


def md5(p: Path) -> str:
    return hashlib.md5(p.read_bytes()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True, help="oracle 的输出目录（真机帧在那里）")
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", default=None, help="只跑这一组（名字）")
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)

    original = GAME.read_text()
    print(f"[md5] baseline game.rs {md5(GAME)}", flush=True)
    try:
        for name, why, patch in GROUPS:
            if args.only and name != args.only:
                continue
            if patch is None:
                probe_out = out / "probe_baseline"
            else:
                old, new = patch
                if original.count(old) != 1:
                    print(f"[skip] {name}: 锚点不唯一（{original.count(old)} 次）", flush=True)
                    continue
                GAME.write_text(original.replace(old, new, 1))
                print(f"[{name}] {why} —— game.rs {md5(GAME)}", flush=True)
                subprocess.run(
                    ["cargo", "build", "--release", "--features", "debug-server",
                     "-p", "firered-app"],
                    cwd=str(ROOT), check=True, capture_output=True)
                probe_out = out / f"probe_{name}"
            if probe_out.exists():
                shutil.rmtree(probe_out)
            r = subprocess.run(
                [sys.executable, str(ROOT / "docs" / "regression-m906" / "probes"
                                     / "hold_a_probe.py"),
                 "--work", args.work, "--out", str(probe_out), "--quiet"],
                cwd=str(ROOT), capture_output=True, text=True)
            off = re.search(r"diff frames: \[(.*?)\] \((\d+)/", r.stdout)
            tail = off.group(0) if off else (r.stdout.strip().splitlines()[-1:] or ["?"])[0]
            print(f"[{name}] {why}\n      -> {tail}", flush=True)
            print(f"[restore] game.rs {md5(GAME)}", flush=True)
    finally:
        GAME.write_text(original)
        print(f"[md5] restored game.rs {md5(GAME)}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
