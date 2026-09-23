#!/usr/bin/env python3
"""M904 的量尺（ROM 侧）：跑 `cursor_clock.lua`，把那条命令流喂给它。

    python3 docs/regression-m904/probes/cursor_clock.py --out /tmp/m904/p1.log \
        --cmd "load /tmp/m904-work/states/intro_guide_turn.ss1" \
        --cmd "press a" --cmd "dump 4" --cmd "release a" --cmd "dump 56"

sidecar 写在 `tools/mgba/cursor_clock.txt`（mGBA 的 cwd 就是那里），跑完删掉。
**mGBA 不能并行**：oracle / 别的探针在跑的时候不要跑这个。
"""
import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MGBA = Path("/tmp/mgba-headless")
MGBA_DIR = ROOT / "tools" / "mgba"
SCRIPT = ROOT / "docs" / "regression-m904" / "probes" / "cursor_clock.lua"
ROM = ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True, help="探针输出日志")
    ap.add_argument("--cmd", action="append", default=[], help="命令（可多次，按序）")
    ap.add_argument("--rom", type=Path, default=ROM)
    args = ap.parse_args()

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    sidecar = MGBA_DIR / "cursor_clock.txt"
    sidecar.write_text("\n".join([str(out)] + args.cmd) + "\n")
    try:
        proc = subprocess.run(
            [str(MGBA), str(args.rom), str(SCRIPT)],
            cwd=str(MGBA_DIR), capture_output=True, text=True, timeout=3600)
    finally:
        sidecar.unlink(missing_ok=True)
    if "cursor_clock.lua: done" not in proc.stdout + proc.stderr:
        print(proc.stdout[-800:], file=sys.stderr)
        print(proc.stderr[-800:], file=sys.stderr)
        raise SystemExit("cursor_clock.lua 没跑完")
    lines = out.read_text(encoding="utf-8").splitlines()
    print(f"{len(lines)} lines -> {out}")
    for line in lines[:6]:
        print("  " + line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
