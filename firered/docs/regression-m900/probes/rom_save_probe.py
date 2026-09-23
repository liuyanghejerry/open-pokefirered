#!/usr/bin/env python3
"""M900 probe A3: check the frame the Oak speech's first message prints on and
that a `save`/`load` pair around it replays byte-identically.

Replays the setup drive from `intro_pikachu.ss1` to iteration 16 (the drive's
own grid), saves one frame before the box's arrival, shoots 60 frames, then
loads the savestate back and shoots 60 more — the two sets must be identical.
"""
import sys
from pathlib import Path

ROOT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered")
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402
from frlg import ensure_mgba  # noqa: E402


def main():
    work = Path("/tmp/m900/probe")
    shots = work / "shots"
    states = work / "states"
    states.mkdir(parents=True, exist_ok=True)
    mgba = ensure_mgba()
    state = Path("/tmp/vo-states/states/intro_pikachu.ss1")
    saved = states / "intro_typing.ss1"
    lines = ["load " + str(state)]
    for _ in range(8, 16):
        lines += ["hold A 4", "wait 40"]
    lines += ["hold A 4", "wait 21", "save " + str(saved)]
    lines += [f"shot {shots / f'pre_{i:02d}.png'}" for i in range(60)]
    lines += ["load " + str(saved)]
    lines += [f"shot {shots / f'post_{i:02d}.png'}" for i in range(60)]
    vo.run_rom_script(work, lines, "rom_save_probe", mgba)

    bad = []
    for i in range(60):
        a = vo.load(shots / f"pre_{i:02d}.png")
        b = vo.load(shots / f"post_{i:02d}.png")
        st = vo.diff_stats(a, b)
        if st["diff_pixels"]:
            bad.append((i, st["diff_pixels"]))
    print("save/load mismatch frames:", bad)
    # …and the fine sweep's own frames (probe A2) for the same drive offsets
    bad2 = []
    for i in range(60):
        a = vo.load(shots / f"pre_{i:02d}.png")
        b = vo.load(shots / f"fine_{25 + i:03d}.png")
        st = vo.diff_stats(a, b)
        if st["diff_pixels"]:
            bad2.append((i, st["diff_pixels"], st["bbox"]))
    print("vs the probe-A2 fine sweep:", bad2)


if __name__ == "__main__":
    main()
