#!/usr/bin/env python3
"""M900 probe B1: the port's own frames when the Oak speech's first page starts
typing.  Same drive as visual_oracle's `intro_pikachu`/`intro_oak` (a fresh
newgame, A while parked), stopped on the last Pikachu page, then ONE press and
one capture per frame.
"""
import json
import sys
from pathlib import Path

ROOT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered")
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game  # noqa: E402


def main():
    shots = Path("/tmp/m900/probe/port")
    shots.mkdir(parents=True, exist_ok=True)
    g = Game()
    try:
        g.cmd(cmd="newgame")
        last_page = None
        for _ in range(3000):
            st = g.st()
            intro = st.get("intro") or {}
            if st.get("mode") != "intro":
                raise AssertionError("left the intro")
            if intro.get("naming"):
                g.d.press_sequence(["a"] * 7)
                g.step(30)
                g.d.press_sequence(["a"])
                g.step(30)
                continue
            page = intro.get("page") or 0
            if page != last_page:
                print(f"page -> {page} (shown {intro.get('shown')})", flush=True)
                last_page = page
            if page < 5:
                g.d.press("a")
                g.step(4)
                continue
            if intro.get("pika_fade", 0) != 0 or intro.get("flip") is not None:
                g.step(1)
                continue
            break
        print("at the last pika page:", json.dumps(g.st().get("intro")), flush=True)
        g.d.press("a")
        for i in range(90):
            g.step(1)
            g.cmd(cmd="capture_frame", path=str(shots / f"ours_f{i:02d}.png"))
            if i % 10 == 0:
                print(f"f{i:02d}: {json.dumps(g.st().get('intro'))}", flush=True)
    finally:
        g.close()
    print("shots in", shots)


if __name__ == "__main__":
    main()
