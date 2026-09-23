#!/usr/bin/env python3
"""M900 probe A1: replay the drive from intro_pikachu.ss1 with one shot per
44-frame iteration, so the iteration the gender question types on can be found.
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
    shots.mkdir(parents=True, exist_ok=True)
    mgba = ensure_mgba()
    state = Path("/tmp/vo-states/states/intro_pikachu.ss1")
    lines = ["load " + str(state)]
    for i in range(8, 60):
        lines += ["hold A 4", "wait 39", f"shot {shots / f'grid_{i:02d}.png'}"]
    log = vo.run_rom_script(work, lines, "rom_grid_probe", mgba)
    print(log.strip().splitlines()[-3:])


if __name__ == "__main__":
    main()
