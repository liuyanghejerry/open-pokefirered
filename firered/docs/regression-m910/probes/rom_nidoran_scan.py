#!/usr/bin/env python3
"""M910 探针 A：从 `intro_typing.ss1`（Oak 演讲第一条消息落地前一帧）按 setup 驱动
逐字重放，找出 **NidoranF 现身那一段**（`Task_OakSpeech_ReleaseNidoranFFromPokeBall`
那一格）在真机上是哪一帧，并把这一整段一帧一张抓下来。

`intro_typing.ss1` = 迭代 16 的第 24 帧（见 `INTRO_TYPING_ITER`/`INTRO_TYPING_WAIT`），
所以它的下一帧就是盒子落地那一帧 = **f1**（本探针的编号：`fN` = state 之后第 N 帧。
一张 `shot` 跑一帧，第一张跑的就是它）。驱动本身与 `rom_setup_states` 逐字同形：

    f1 …                                     # 盒子落地
    f20 … f23                                # 迭代 17 的 `hold A 4`
    f64 … f67                                # 迭代 18 的 `hold A 4`
    …                                        # 每 44 帧一次，每次按 4 帧

用法：
  python3 docs/regression-m910/probes/rom_nidoran_scan.py [--frames 700] [--tag t]
"""
import argparse
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402
from frlg import ensure_mgba  # noqa: E402

# 迭代 17 的 press = state + 20 帧（state = 迭代 16 第 24 帧，迭代 17 从第 44 帧起）。
FIRST_PRESS = 20
ITER = 44
HOLD = 4


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", default="/tmp/m910/work")
    ap.add_argument("--state", default="/tmp/vo-states/states/intro_typing.ss1")
    ap.add_argument("--frames", type=int, default=700)
    ap.add_argument("--from", dest="first", type=int, default=1,
                    help="只从这一帧起抓图（之前那些帧照样跑，只是不截图）")
    ap.add_argument("--tag", default="rom_nidoran_scan")
    args = ap.parse_args()
    work = Path(args.work)
    shots = work / "scan"
    shots.mkdir(parents=True, exist_ok=True)
    if not (work / "rom.gba").exists():
        shutil.copy(vo.ROM_SRC, work / "rom.gba")
    mgba = ensure_mgba()
    lines = ["load " + str(args.state)]
    presses, held, n = [], 0, 0
    while n < args.frames:
        if n == FIRST_PRESS - 1 + len(presses) * ITER:
            lines.append("press A")
            presses.append(n + 1)
            held = HOLD
        n += 1
        if n >= args.first:
            lines.append(f"shot {shots / f'f{n:04d}.png'}")
        else:
            lines.append("wait 1")
        held -= 1
        if held == 0:
            lines.append("release A")
    log = vo.run_rom_script(work, lines, args.tag, mgba)
    print("presses:", " ".join(str(p) for p in presses))
    print(log.strip().splitlines()[-2:])


if __name__ == "__main__":
    main()
