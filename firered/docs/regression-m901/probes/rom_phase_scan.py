#!/usr/bin/env python3
"""M901 探针 B：从 `intro_pikachu.ss1` 起**每一帧都抓**，覆盖迭代 8、9（两次翻页）
和迭代 10（离场 press）—— 用来量真机上两块动画的相位：

  * 皮卡丘身体（`sPikachuIntro_PikachuBody_Anim`：30 帧 image 0 + 30 帧 image 16，
    即每 30 帧跳一格），
  * 文字光标那颗 Ⓐ 的 y2（`[1,2,1,0]` 每 9 帧一格）。

端口这两块的相位分别由 `pika_frames` 和 `text_cursor_y2()` 决定，离场窗口的头几帧
正好落在它们身上（f004 = 身体那一跳），所以相位必须对齐 —— 读这张表就是为了知道
真机在窗口第 0 帧处在哪个相位。

用法：
  python3 docs/regression-m901/probes/rom_phase_scan.py [--frames 300]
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
    ap.add_argument("--frames", type=int, default=300)
    args = ap.parse_args()
    work = Path(args.work)
    shots = work / "phase"
    shots.mkdir(parents=True, exist_ok=True)
    if not (work / "rom.gba").exists():
        shutil.copy(vo.ROM_SRC, work / "rom.gba")
    mgba = ensure_mgba()
    lines = ["load " + str(args.state)]
    # 迭代 8、9：setup 驱动的 `hold A 4` + `wait 40`，只是这里一帧一张
    # （`shot` 自己跑一帧，所以 44 张 shot 正好是那 44 帧）
    for it in (8, 9):
        lines += ["press A"]
        lines += [f"shot {shots / f'i{it}_{k:02d}.png'}" for k in range(4)]
        lines += ["release A"]
        lines += [f"shot {shots / f'i{it}_{k:02d}.png'}" for k in range(4, 44)]
    # 迭代 10：离场 press，抓 --frames 帧
    lines += ["press A"]
    lines += [f"shot {shots / f'x000.png'}"]
    lines += ["release A"]
    lines += [f"shot {shots / f'x{k:03d}.png'}" for k in range(1, args.frames + 1)]
    log = vo.run_rom_script(work, lines, "rom_phase_scan", mgba)
    print(log.strip().splitlines()[-2:])


if __name__ == "__main__":
    main()
