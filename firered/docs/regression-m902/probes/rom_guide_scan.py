#!/usr/bin/env python3
"""M902 探针 A：找出「操作说明第 3 页按下 A」是 setup 驱动（
`visual_oracle.rom_setup_states`）的第几次迭代，并把那一帧起 N 帧一帧一张抓下来。

驱动形状与 setup 驱动逐字一致（`wait 1900` / `hold START 8` / `wait 90` /
`hold A 4` / `wait 60`，然后 146 次 `hold A 4` + `wait 40`）。这里只是把
**迭代 4..8** 的每一次 `hold A 4` + `wait 40` 拆成一帧一张（`press A` + 4 张 +
`release A` + 40 张 = 同样的 44 帧，`shot` 自己会走一帧），这样第 4 次迭代的
press 帧就是 `f000`，第 5 次的 press 帧是 `f044`，依此类推。

用法：
  python3 docs/regression-m902/probes/rom_guide_scan.py [--work /tmp/m902/work]
"""
import argparse
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402
from frlg import ensure_mgba  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", default="/tmp/m902/work")
    ap.add_argument("--first", type=int, default=4, help="第一个逐帧抓的迭代")
    ap.add_argument("--last", type=int, default=8, help="最后一个逐帧抓的迭代")
    args = ap.parse_args()
    work = Path(args.work)
    shots = work / "scan"
    shots.mkdir(parents=True, exist_ok=True)
    if not (work / "rom.gba").exists():
        shutil.copy(vo.ROM_SRC, work / "rom.gba")
    mgba = ensure_mgba()
    lines = ["wait 1900", "hold START 8", "wait 90", "hold A 4", "wait 60"]
    for it in range(0, args.first):
        lines += ["hold A 4", "wait 40"]
    g = 0
    for it in range(args.first, args.last + 1):
        lines += ["press A"]
        for _ in range(4):
            lines += [f"shot {shots / f'g{g:03d}.png'}"]
            g += 1
        lines += ["release A"]
        for _ in range(40):
            lines += [f"shot {shots / f'g{g:03d}.png'}"]
            g += 1
    log = vo.run_rom_script(work, lines, "rom_guide_scan", mgba)
    print(log.strip().splitlines()[-2:])
    print(f"{g} frames; f000 = iteration {args.first}'s press frame; "
          f"iteration {args.first + 1} starts at f044, …")


if __name__ == "__main__":
    main()
