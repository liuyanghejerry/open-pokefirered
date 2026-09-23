#!/usr/bin/env python3
"""M896: read rom_task.lua's IWRAM dumps — find the priority-80 task
(`Task_DrawFieldMessageBox`) and walk its data[0] case index frame by frame,
plus the VRAM BG-tilemap change per frame, so the ROM's own step from the
press to the box's pixels can be named frame by frame."""
from pathlib import Path

D = Path("/tmp/m896")
TAGS = ["P-1", "P"] + [f"P+{k}" for k in range(1, 9)]
BASE = 0x03000000
# struct Task: func(4) isActive(1) prev(1) next(1) priority(1) data[16] s16
STRIDE = 0x28


def tasks(buf):
    out = []
    for off in range(0, len(buf) - STRIDE + 1, 4):
        func = int.from_bytes(buf[off:off + 4], "little")
        if 0x08000000 <= func < 0x09000000 and buf[off + 4] == 1:
            data = [int.from_bytes(buf[off + 8 + 2 * i:off + 10 + 2 * i], "little",
                                   signed=True) for i in range(16)]
            out.append((BASE + off, func, buf[off + 7], data))
    return out


print("== priority-80 task (field message box) ==")
for t in TAGS:
    buf = (D / "iwram" / f"iw_{t}.bin").read_bytes()
    hits = [x for x in tasks(buf) if x[2] == 80]
    print(f"  {t:>4}: " + ("; ".join(
        f"{a:08X} func={f:08X} data0={d[0]} data1={d[1]}" for a, f, p, d in hits)
        or "(none)"))

print("== VRAM BG tilemap diffs ==")
prev = None
for t in TAGS:
    cur = (D / "vram2" / f"vr_{t}.bin").read_bytes()
    if prev is not None:
        base, name = prev
        n = sum(1 for i in range(len(cur)) if cur[i] != base[i])
        print(f"  {name:>4} -> {t:>4}: {n} bytes")
    prev = (cur, t)
