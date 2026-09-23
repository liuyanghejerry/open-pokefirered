#!/usr/bin/env python3
"""M904 的量尺（端口侧）：把 oracle 那几条开场驱动器**逐帧的状态**打出来。

真机那一侧是 `cursor_clock.lua`（OAM 里的 `y2`/`sDelay`/`sState`）+ 逐帧 PNG；
端口这一侧没有 OAM，但 `get_state` 里有 `intro` 那一坨（`guide_frames` /
`pika_frames` / `guide_flip` / `guide_entry` / `exit` / `guide_exit` / `page`），
本探针把 oracle 那几个驱动器**逐字照抄**（同一台 debug server、同一条
`capture_frame` + `step` 的栅格），每抓一帧就把状态打一行 —— 于是「端口在第 i 个
capture 上的钟值是多少」不再需要从代码里推。

    python3 docs/regression-m904/probes/port_clock.py --scene intro_guide_turn \\
        --shots /tmp/m904-probe/port_turn/shots
"""
import argparse
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402
from frlg import Game, require  # noqa: E402


def state_line(i, st):
    intro = st.get("intro") or {}
    return (
        f"cap{i:03d} page={intro.get('page')} cursor_frames={intro.get('cursor_frames')}"
        f" guide_frames={intro.get('guide_frames')}"
        f" pika_frames={intro.get('pika_frames')} flip={intro.get('flip')}"
        f" guide_flip={intro.get('guide_flip')} guide_entry={intro.get('guide_entry')}"
        f" pika_fade={intro.get('pika_fade')} exit={intro.get('exit')}"
    )


def drive_guide_turn(shots):
    """oracle 的 intro_guide_turn 驱动器（visual_oracle.py:4834-4900 的逐字副本，
    只是把每一帧的状态打出来）。"""
    g = Game()
    try:
        g.cmd(cmd="newgame")
        for _ in range(6000):
            st = g.st()
            intro = st.get("intro")
            if intro is None:
                g.step(1)
                continue
            require(st.get("mode") == "intro", "left the intro")
            if intro.get("naming"):
                g.d.press_sequence(["a"] * 7)
                g.step(30)
                g.d.press_sequence(["a"])
                g.step(30)
                continue
            if (intro.get("guide_flip") is not None
                    or intro.get("guide_entry", 0) != 0
                    or intro.get("pika_fade", 0) != 0):
                g.step(1)
                continue
            phase = (intro.get("guide_frames", 0) - vo.INTRO_GUIDE_TURN_CURSOR_PHASE)
            if phase % vo.INTRO_GUIDE_TURN_CURSOR_CYCLE:
                g.step(1)
                continue
            break
        else:
            raise AssertionError("the guide's first page never settled")
        print(state_line(-1, g.st()), "  <- the state read before the press")
        g.d.drive(["a"], frames=1)
        for i in range(vo.SCENE_INTRO_GUIDE_TURN_FRAMES):
            st = g.st()
            print(state_line(i, st), flush=True)
            g.cmd(cmd="capture_frame", path=str(shots / f"ours_f{i:02d}.png"))
            g.step(1)
    finally:
        g.close()


def drive_guide_handoff(shots):
    """oracle 的 intro_guide_handoff 驱动器（visual_oracle.py:4782-4834 的逐字副本）。"""
    g = Game()
    try:
        g.cmd(cmd="newgame")
        for _ in range(6000):
            st = g.st()
            intro = st.get("intro") or {}
            require(st.get("mode") == "intro", "left the intro")
            if intro.get("naming"):
                g.d.press_sequence(["a"] * 7)
                g.step(30)
                g.d.press_sequence(["a"])
                g.step(30)
                continue
            if (intro.get("guide_flip") is not None
                    or intro.get("pika_fade", 0) != 0):
                g.step(1)
                continue
            if (intro.get("page") or 0) < vo.GUIDE_PAGE_3_INDEX:
                g.d.press("a")
                g.step(4)
                continue
            break
        else:
            raise AssertionError("never reached the third guide page")
        print(state_line(-1, g.st()), "  <- the state read before the press")
        g.d.drive(["a"], frames=1)
        for i in range(vo.SCENE_INTRO_GUIDE_HANDOFF_FRAMES):
            st = g.st()
            print(state_line(i, st), flush=True)
            g.cmd(cmd="capture_frame", path=str(shots / f"ours_f{i:03d}.png"))
            g.step(1)
    finally:
        g.close()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--scene", required=True)
    ap.add_argument("--shots", required=True)
    args = ap.parse_args()
    shots = Path(args.shots)
    shots.mkdir(parents=True, exist_ok=True)
    if args.scene == "intro_guide_turn":
        drive_guide_turn(shots)
    elif args.scene == "intro_guide_handoff":
        drive_guide_handoff(shots)
    else:
        raise SystemExit(f"还不支持 {args.scene}")


if __name__ == "__main__":
    sys.exit(main())
