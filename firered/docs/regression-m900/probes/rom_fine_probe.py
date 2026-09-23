#!/usr/bin/env python3
"""M900 probe A2: per-frame shots from the phase of grid_15 (the frame the
first Oak message is about to print).  Presses are replayed up to iteration 15;
from there every frame is shot, so the box's arrival, the printer's first run,
the glyph beat and the `\\n` can be read off one by one.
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
    mgba = ensure_mgba()
    state = Path("/tmp/vo-states/states/intro_pikachu.ss1")
    lines = ["load " + str(state)]
    # 迭代 8..15 照抄 setup 驱动（hold A 4 + wait 40），到 grid_15 的相位
    for _ in range(8, 16):
        lines += ["hold A 4", "wait 40"]
    # …然后一帧一张：第一张 = 迭代 15 的 press 之后第 45 帧
    lines += [f"shot {shots / f'fine_{i:03d}.png'}" for i in range(200)]
    log = vo.run_rom_script(work, lines, "rom_fine_probe", mgba)
    print(log.strip().splitlines()[-3:])


if __name__ == "__main__":
    main()
