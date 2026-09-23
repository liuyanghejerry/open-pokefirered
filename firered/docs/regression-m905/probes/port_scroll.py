#!/usr/bin/env python3
"""M905 的端口侧读数：`\\l` 停止那一格、按键那一格、以及整条滚动链的逐帧状态。

两个驱动（都只跑端口，不与 oracle / mGBA 并行）：

  --mode park   盒子 A 之后一帧一张地走 200..245（**不按第二个 A**）：看
                端口自己的打印机停在 `\\l` 的哪一帧（`dscroll.wait` 变非空的
                那一帧）、以及那一格之后屏幕上还有什么在动（等待光标自己的
                钟）。
  --mode press  盒子 A + 第 `SCENE_SCROLL_PRESS` 帧按 A，然后从按键后第一帧
                起逐帧抓图 + 读状态（与 oracle 的 `field_scroll` 场景同一条
                驱动），落进 `shots/`。

    python3 docs/regression-m905/probes/port_scroll.py --mode park \\
        --out /tmp/m905/port-park
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402
from frlg import Game, m01_boot  # noqa: E402


def state_row(g, i):
    s = g.cmd(cmd="get_state")
    d = s.get("dscroll") or {}
    return {
        "frame": i,
        "page": s.get("dpage"),
        "ready": s.get("dready"),
        "done": d.get("done"),
        "px": d.get("px"),
        "running": d.get("running"),
        "wait": d.get("wait"),
        "top": d.get("top"),
    }


def boot_to_tv(g):
    m01_boot(g)
    g.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=2)
    g.step(30)
    g.face("up")
    g.step(4)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--mode", choices=["park", "press"], required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--first", type=int, default=200)
    ap.add_argument("--last", type=int, default=245)
    args = ap.parse_args()
    out = Path(args.out)
    shots = out / "shots"
    shots.mkdir(parents=True, exist_ok=True)
    rows = []
    g = Game(save_path=out / "ours-scroll.json")
    try:
        boot_to_tv(g)
        g.d.drive(["a"], frames=1)               # the box opens (frame 0)
        if args.mode == "park":
            g.d.step(args.first - 2)             # frames 2..first-1
            for i in range(args.first, args.last + 1):
                rows.append(state_row(g, i))
                png = shots / f"ours_park_f{i:03d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                g.d.step(1)
        else:
            g.d.step(vo.SCENE_SCROLL_PRESS - 2)  # frames 2..239
            rows.append(state_row(g, vo.SCENE_SCROLL_PRESS - 1))
            g.d.drive(["a"], frames=1)           # the `\l` press (frame 240)
            for i in range(1, vo.SCENE_SCROLL_FRAMES + 1):
                png = shots / f"ours_scroll_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                rows.append(state_row(g, f"press+{i}"))
                g.d.step(1)
    finally:
        g.close()
    (out / "port_state.json").write_text(json.dumps(rows, indent=2) + "\n")
    for r in rows:
        print(r, flush=True)


if __name__ == "__main__":
    raise SystemExit(main())
