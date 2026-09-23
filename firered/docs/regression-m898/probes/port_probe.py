#!/usr/bin/env python3
"""Port-side per-frame capture of the rival battle's intro (M898 probe)."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path("/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")))
from frlg import Game, require          # noqa: E402
from visual_oracle import rust_walk_into_rival_battle  # noqa: E402

out = Path("/tmp/m898/port")
shots = out / "shots"
shots.mkdir(parents=True, exist_ok=True)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 400
press = len(sys.argv) > 2 and sys.argv[2] == "press"

g = Game()
try:
    rust_walk_into_rival_battle(g)
    st = g.st()
    require(st["mode"] == "battle", f"not in battle: {st['mode']}")
    log = []
    for i in range(N):
        png = shots / f"p_{i:03d}.png"
        g.cmd(cmd="capture_frame", path=str(png))
        s = g.st()
        b = s.get("battle") or {}
        log.append({"i": i, "phase": b.get("phase"), "msg": b.get("msg"),
                    "sendout": b.get("sendout"), "foe_sendout": b.get("foe_sendout")})
        if press and i == 4:
            g.d.drive(["a"], frames=1)   # the oracle's one-frame A press
            continue
        g.step(1)
    (out / "frames.json").write_text(json.dumps(log, indent=1))
finally:
    g.close()
print("done", N)
