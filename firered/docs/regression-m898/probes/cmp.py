#!/usr/bin/env python3
"""M898 探针：把两侧的对战开场逐帧对齐，报出每一帧的差（量化到 GBA 5 bit）。

两侧的帧是这样抓的（都在 `docs/regression-m898/probes/` 里）：

* 真机：`rom_typing_frames_script.txt`（8 次 A 点按 + 42 帧等待 + 每帧一张
  `shot`），日志里每张 `h_NNN.png` 的帧号都写着（`h_000` = 帧 21215）；`shot`
  先跑一帧再截图，所以 `h_i` 就是帧 21215 + i 的屏幕内容。
* 端口：`port_probe.py`（`rust_walk_into_rival_battle` 之后每帧一张
  `capture_frame`，不跑帧），`p_000` = 进战斗的那一帧。

用法：

    python3 cmp.py <rom_shots> <port_shots> <port_first> <offset> <n> [x0,y0,x1,y1]…

`offset` 是量出来的两侧帧号差（rom_frame = port_frame + offset）：M898 量到
21128（盒子到达那一带逐帧全 0 px），而且**文字以外的整屏**在那个 offset 上
许多帧逐字节相同。可选的矩形参数按 `SCENE_EXCLUDE` 的口径排除后另报
`gated`。
"""
import sys
from pathlib import Path

from PIL import Image

ROM_FRAME0 = 21215  # the frame `h_000.png` carries


def load(p):
    return Image.open(p).convert("RGB").point(lambda v: (v >> 3) << 3)


def main(argv):
    rom_dir, port_dir = Path(argv[0]), Path(argv[1])
    port_first, offset, n = int(argv[2]), int(argv[3]), int(argv[4])
    rects = [tuple(int(v) for v in a.split(",")) for a in argv[5:]]

    def inside(x, y):
        return any(r[0] <= x < r[2] and r[1] <= y < r[3] for r in rects)

    gated_frames = 0
    for i in range(n):
        rom_f = port_first + i + offset
        rom = load(rom_dir / f"h_{rom_f - ROM_FRAME0:03d}.png")
        port = load(port_dir / f"p_{port_first + i:03d}.png")
        ra, pb = rom.tobytes(), port.tobytes()
        nall = ngated = 0
        for k in range(0, len(ra), 3):
            if ra[k:k + 3] != pb[k:k + 3]:
                nall += 1
                if not inside((k // 3) % 240, (k // 3) // 240):
                    ngated += 1
        if ngated:
            gated_frames += 1
        print(f"rom {rom_f} / port p_{port_first + i}: gated={ngated:4d} all={nall:4d}")
    print(f"frames with a gated diff: {gated_frames}/{n}")


if __name__ == "__main__":
    main(sys.argv[1:])
