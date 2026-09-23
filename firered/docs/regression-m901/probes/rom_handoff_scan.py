#!/usr/bin/env python3
"""M901 探针 A：从 `intro_pikachu.ss1`（皮卡丘第 1 页打好的那格）往下打点，找出
「皮卡丘第 3 页按下 A = 离场」是 setup 驱动的哪一次 press，并把离场那一帧起
N 帧一帧一张地抓下来。

驱动形状（与 setup 驱动逐字一致，见 visual_oracle.rom_setup_states）：

    wait 30
    hold A 4, wait 40      # 迭代 8：第 1 页 -> 第 2 页
    hold A 4, wait 40      # 迭代 9：第 2 页 -> 第 3 页
    press A                # 迭代 10 那一帧 = 离场 press（shot f000 抓的就是它）
    release A
    shot f001 … f340

`shot` = 跑一帧再截图（tools/mgba/visual.lua），所以 `fNNN` 就是「离场那一帧 +
NNN」。跑完 `analyse_handoff_scan.py` 读这张表。

用法：
  python3 docs/regression-m901/probes/rom_handoff_scan.py [--frames 340]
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
    ap.add_argument("--work", default="/tmp/m901/work")
    ap.add_argument("--state", default="/tmp/vo-states/states/intro_pikachu.ss1")
    ap.add_argument("--frames", type=int, default=340)
    args = ap.parse_args()
    work = Path(args.work)
    shots = work / "scan"
    shots.mkdir(parents=True, exist_ok=True)
    if not (work / "rom.gba").exists():
        shutil.copy(vo.ROM_SRC, work / "rom.gba")
    mgba = ensure_mgba()
    lines = [
        "load " + str(args.state),
        "wait 30",
        "hold A 4", "wait 40",   # iteration 8: Pikachu page 1 -> page 2
        "hold A 4", "wait 40",   # iteration 9: page 2 -> page 3
        "press A",               # iteration 10's press, the frame f000 carries
        f"shot {shots / 'f000.png'}",
        "release A",
    ] + [f"shot {shots / f'f{i:03d}.png'}" for i in range(1, args.frames + 1)]
    log = vo.run_rom_script(work, lines, "rom_handoff_scan", mgba)
    print(log.strip().splitlines()[-2:])


if __name__ == "__main__":
    main()
