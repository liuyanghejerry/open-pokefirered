#!/usr/bin/env python3
"""M904 的判别性探针：把新钟的每一处语义单独退回旧行为，量门控红不红。

每一组都是对**当前树**做一处最小的文本回退（`game.rs` 或 `visual_oracle.py`），
然后用 oracle 那两条驱动器（`rust_scenes`，与整场 oracle 同一条路）在
`intro_guide_turn` 与 `intro_guide_handoff` 两场上逐帧比 —— 报「红了几帧、各多少
px」。跑完把文件还原（`finally`）并打一遍 md5 自检。

    python3 docs/regression-m904/probes/revert_probes.py --work /tmp/m904-oracle2 \\
        --out /tmp/m904-probe/revert

`--work` 是已经跑过一次 oracle 的目录（里面有 `rom.gba` / `states/` / `shots/` 的
真机帧）。**会重建端口二进制**（每组一次，约 30 秒），所以整轮约 6 分钟。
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
ORACLE = ROOT / "scripts" / "visual_oracle.py"

# (名字, 文件, 原串, 替换串)
REVERTS = [
    ("A 常数 17 → 19（旧的相位）", GAME,
     """    if frames < 17 {
        return 0;
    }
    [1, 2, 1, 0][(((frames - 17) / 9) % 4) as usize]""",
     """    let t = frames as i32 - 19;
    if t < 0 {
        return 0;
    }
    [1, 2, 1, 0][((t / 9) % 4) as usize]"""),
    ("B 翻页那 9 帧不冻（少走的一步没了）", GAME,
     """            if f.frame < GuideFlip::BAR || f.frame > GuideFlip::LOAD {
                self.cursor_frames += 1;
            }""",
     """            self.cursor_frames += 1;"""),
    ("C 交棒读数 2 → 3（= 旧的 head start）", GAME,
     """                intro.cursor_frames = NEW_GAME_CURSOR_HEAD_START;""",
     """                intro.cursor_frames = NEW_GAME_GUIDE_HEAD_START;"""),
    ("D 画的时候不扣那一格（lead 1 → 0）", GAME,
     """        let age = self.cursor_frames.saturating_sub(TEXT_CURSOR_PORT_LEAD);""",
     """        let age = self.cursor_frames;"""),
    ("E 皮卡丘页载入不重起这台钟", GAME,
     """                self.cursor_frames = 0;
                self.pika_fade = 0;""",
     """                self.pika_fade = 0;"""),
    ("F 去掉 intro_guide_handoff 的相位等", ORACLE,
     """                    phase = (intro.get("cursor_frames", 0)
                             - INTRO_GUIDE_HANDOFF_CURSOR_PHASE)
                    if phase % INTRO_GUIDE_HANDOFF_CURSOR_CYCLE:
                        g15.step(1)
                        continue
                    break""",
     """                    break"""),
]

SCENES = ["intro_guide_turn", "intro_guide_handoff"]


def md5(path):
    return hashlib.md5(path.read_bytes()).hexdigest()


def run(work, out, tag):
    """一趟端口驱动 + 逐帧比；返回 {场景: [(帧号, px), …]}。

    `frlg.ensure_binary` 每个进程只建一次，所以每趟都要把它的 run 级缓存清掉
    —— 否则回退写进了 game.rs，跑的却还是上一版二进制（M904 的第一轮判别性读数
    就是这么全 0 的）。"""
    frlg._built_this_run = False
    # `ensure_binary` 的「旧不旧」是按 mtime 比的，回退/还原都在同一秒里发生时就
    # 认不出来 —— 直接让 cargo 按内容判一次（内容没变它什么也不做）。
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
    pngs = vo.rust_scenes(out, out_shots, ["bedroom"] + SCENES,
                          save_name=f"ours-{tag}.json")
    off = {}
    for scene in SCENES:
        n = {"intro_guide_turn": vo.SCENE_INTRO_GUIDE_TURN_FRAMES,
             "intro_guide_handoff": vo.SCENE_INTRO_GUIDE_HANDOFF_FRAMES}[scene]
        bad = []
        for i in range(n):
            rom = shots / f"rom_{scene}_f{i:02d}.png"
            ours = pngs[f"{scene}_f{i:02d}"]
            st = vo.diff_stats(vo.load(rom), vo.load(ours),
                              exclude=vo.SCENE_EXCLUDE.get(scene))
            if st["diff_pixels"]:
                bad.append((i, st["diff_pixels"]))
        off[scene] = bad
    return off


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True, help="跑过 oracle 的目录")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    work, out = Path(args.work), Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    print("[baseline] 未回退的树：", flush=True)
    base = run(work, out, "baseline")
    for scene, bad in base.items():
        print(f"  {scene}: {len(bad)} 帧红 {bad[:6]}", flush=True)
    log = []
    for name, path, old, new in REVERTS:
        src = path.read_text()
        if src.count(old) != 1:
            raise SystemExit(f"{name}: 锚串在 {path.name} 里出现 {src.count(old)} 次")
        before = md5(path)
        try:
            path.write_text(src.replace(old, new))
            got = run(work, out, name.split()[0])
            line = f"{name}: " + "; ".join(
                f"{s}={len(b)} 帧红 {[p for _, p in b[:4]]}" for s, b in got.items())
        finally:
            path.write_text(src)
            assert md5(path) == before, f"{path} 没还原干净"
        print(line, flush=True)
        log.append(line)
    # 还原自检：再跑一遍基线
    again = run(work, out, "restored")
    for scene, bad in again.items():
        print(f"[restored] {scene}: {len(bad)} 帧红", flush=True)
        log.append(f"[restored] {scene}: {len(bad)}")
    (Path(args.out) / "revert_probes.log").write_text("\n".join(log) + "\n")


if __name__ == "__main__":
    sys.exit(main())
