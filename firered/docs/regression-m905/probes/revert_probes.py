#!/usr/bin/env python3
"""M905 的判别性探针：把新链的每一处语义单独退回旧行为，量门控红不红。

每一组都是对**当前树**做一处最小的文本回退（`game.rs`），然后用与整场 oracle
同一条路的端口驱动（`rust_scenes` 的 `field_scroll`）在那一场上逐帧比 —— 报
「红了几帧、各多少 px」。跑完把文件还原（`finally`）并打一遍 md5 自检。

    python3 docs/regression-m905/probes/revert_probes.py \\
        --work /tmp/m905/pre1 --out /tmp/m905/revert

`--work` 是跑过 oracle 的目录（里面有 `rom.gba` / `states/` /
`shots/rom_field_scroll_f*.png` 的真机帧）。**每组重编一次**（~20 秒），整轮
约 2 分钟。
"""
import argparse
import hashlib
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402
import frlg  # noqa: E402

GAME = ROOT / "crates" / "firered-app" / "src" / "game.rs"

# (名字, 原串, 替换串) —— 每一处都是新链的一个语义
REVERTS = [
    ("A 整条链退回旧行为（按键就当场上滚、没有起手帧、没有尾巴帧）",
     """        if self.scroll_start {
            // `TextPrinterClearDownArrow` fills the arrow's cell in the
            // window's *buffer* and the copy that lifts it onto the screen is
            // the next frame's — the same frame the first step's copy lands
            // on (src/text.c:873-879).
            self.scroll_start = false;
            self.scroll_running = true;
            return true;
        }
        if !self.scroll_running {
            return false;
        }""",
     """        if self.scroll_start {
            self.scroll_start = false;
            self.scroll_px += speed.max(1);
            if self.scroll_px >= FIELD_LINE_PX {
                self.scroll_px = 0;
                self.scrolls_done += 1;
                return false;
            }
            self.scroll_running = true;
            return true;
        }
        if !self.scroll_running {
            return false;
        }"""),
    ("B 滚动从「按键后第 1 帧」就开始（起手帧也走一格）",
     """            self.scroll_start = false;
            self.scroll_running = true;
            return true;""",
     """            self.scroll_start = false;
            self.scroll_running = true;
            self.scroll_px += speed.max(1);
            return true;"""),
    ("C 滚完立刻接着打印（没有尾巴那两帧）",
     """            self.scroll_settle = 2;""",
     """            self.scroll_settle = 0;"""),
    ("D 窗口少滚 1 px（第 8 帧就落到 15，最后一格不存在）",
     """        if self.scroll_px >= FIELD_LINE_PX {""",
     """        if self.scroll_px + speed.max(1) >= FIELD_LINE_PX {"""),
    # 这一组**不进门槛**：门控的窗口从按键后第 1 帧起，而这条语义只在按键那一帧
    # 的屏幕上（M897 §6.3 同一条：端口那套 `press` + `step` 的驱动抓不到按键帧
    # 本身）。留着是为了证明「门控看不见它」是**量到的**，不是猜的。
    ("E 下箭头在按键那一帧就被拿掉（门控看不见这一帧 —— 预期 0 红）",
     """    fn printer_waits_with_arrow(&self) -> bool {
        !self.scroll_running
            && (self.scroll_wait().is_some()""",
     """    fn printer_waits_with_arrow(&self) -> bool {
        !self.scroll_running
            && !self.scroll_start
            && (self.scroll_wait().is_some()"""),
]


def md5(path):
    return hashlib.md5(path.read_bytes()).hexdigest()


def run(work, out, tag):
    """一趟端口驱动 + 逐帧比；返回 [(帧号, px), …]。"""
    frlg._built_this_run = False
    subprocess.run(["cargo", "build", "--release", "--features", "debug-server",
                    "-p", "firered-app"], cwd=str(ROOT), check=True,
                   capture_output=True)
    shots = work / "shots"
    out_shots = out / tag / "shots"
    out_shots.mkdir(parents=True, exist_ok=True)
    for name in ("rom.gba",):
        if not (out / name).exists() and (work / name).exists():
            shutil.copy(work / name, out / name)
    if (work / "states").exists() and not (out / "states").exists():
        shutil.copytree(work / "states", out / "states")
    for i in range(vo.SCENE_SCROLL_FRAMES):
        src = shots / f"rom_field_scroll_f{i:02d}.png"
        shutil.copy(src, out_shots / src.name)
    pngs = vo.rust_scenes(out, out_shots, ["field_scroll"],
                          save_name=f"ours-{tag}.json")
    bad = []
    for i in range(vo.SCENE_SCROLL_FRAMES):
        rom = shots / f"rom_field_scroll_f{i:02d}.png"
        ours = pngs[f"field_scroll_f{i:02d}"]
        st = vo.diff_stats(vo.load(rom), vo.load(ours),
                           exclude=vo.SCENE_EXCLUDE.get("field_scroll"))
        if st["diff_pixels"]:
            bad.append((i, st["diff_pixels"]))
    return bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True, help="跑过 oracle 的目录")
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", default=None, help="只跑名字以它开头的组")
    args = ap.parse_args()
    work, out = Path(args.work), Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    original = GAME.read_text()
    baseline = md5(GAME)
    print(f"[baseline] {GAME} md5={baseline}", flush=True)
    bad = run(work, out, "baseline")
    print(f"[baseline] 未回退的树：{len(bad)}/{vo.SCENE_SCROLL_FRAMES} 帧红 "
          f"{bad}", flush=True)
    rc = 0
    try:
        for name, old, new in REVERTS:
            if args.only and not name.startswith(args.only):
                continue
            src = GAME.read_text()
            if old not in src:
                print(f"[{name}] 找不到原串 —— 跳过", flush=True)
                rc = 2
                continue
            GAME.write_text(src.replace(old, new, 1))
            try:
                bad = run(work, out, name.split()[0])
            finally:
                GAME.write_text(original)
            print(f"[{name}] 红 {len(bad)}/{vo.SCENE_SCROLL_FRAMES} 帧：{bad}",
                  flush=True)
    finally:
        GAME.write_text(original)
        now = md5(GAME)
        print(f"[restore] md5={now} "
              f"{'一致' if now == baseline else '不一致 —— 快还原！'}", flush=True)
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
