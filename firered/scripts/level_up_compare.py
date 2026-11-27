#!/usr/bin/env python3
"""Level-up comparison (M845) — the ROM's own flash and level-up box, frame by
frame against the port.

Two windows of the ROM's first battle (the Oak's-lab rival fight the M844 notes
measured; the drive and the savestate are the visual oracle's):

  flash  the 24 frames from the bar's landing — `B_ANIM_LVL_UP`'s palette blend
         on the healthbox (src/battle_anim_special.c:562-608) — compared
         against the port's, over the healthbox art's opaque pixels only (the
         rest is terrain, and the two renders' backgrounds differ);
  box    `drawlvlupbox`'s page 1 and page 2 (src/battle_script_commands.c:
         5665-5765), compared over the whole box — both pages come out
         pixel-exact.

The port's side is the `level_up_frame_dump` test's frames (it uses the ROM
save's Charmander, down to its IVs and nature, so the box's rows and the HP
numbers read the same); the ROM's side is this script's own capture through
tools/mgba/exp_bar_capture.lua. The mGBA runs are sequential (the headless
driver's Lua side is shared state).

  python3 scripts/level_up_compare.py [--state ../tmp/vo-082/states/battle_oaks_lab_rival.ss1]
                                      [--output ../tmp/level-up-cmp] [--no-rom]

The savestate is self-provisioning (M871): when `--state`'s path has no file,
the script asks `visual_oracle.ensure_rom_state` for it — the oracle's own
setup drive builds the whole state set (~30s) into `../tmp/vo-states` the first
time, and every later run (the battery included) reads that cache. A drive
that cannot produce it raises instead of silently skipping the ROM side.

Exit 1 when the box misses its gate (the flash window's one-frame text skew is
reported, not gated — docs/regression-m845).
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image

from frlg import MGBA_HEADLESS, SCRATCH_ROOT, ROOT, ensure_mgba

_ROM_CANDIDATES = [
    ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba",
    ROOT.parent / "assets" / "Pokemon - Fire Red.GBA",
]
ROM = next((p for p in _ROM_CANDIDATES if p.exists()), _ROM_CANDIDATES[0])
# 默认值；`main()` 里会过一遍 `frlg.ensure_mgba()`（缺了就照
# tools/mgba/headless.c 现编，编不出来报错退出）。
MGBA = MGBA_HEADLESS
CAPTURE_LUA = ROOT / "tools" / "mgba" / "exp_bar_capture.lua"
# 这一招的那份 savestate：`visual_oracle.ensure_rom_state` 认这个名字。
STATE_NAME = "battle_oaks_lab_rival.ss1"

# The ROM's own frames (stable for this savestate and drive — the M844/M845
# notes): the bar's landing, and the two box pages.
LAND = 27479
BOX1 = 27640
BOX2 = 27700
PORT_DIR = SCRATCH_ROOT / "m845"
PORT_LOG = PORT_DIR / "port_frames.log"


def q(img):
    return img.convert("RGB").point(lambda v: (v >> 3) << 3)


def rom_capture(mgba: Path, out: Path, state: Path, lo: int, hi: int,
                tag: str) -> None:
    d = (out / tag).resolve()
    state = state.resolve()
    d.mkdir(parents=True, exist_ok=True)
    if all((d / f"rom_{f}.png").exists() for f in range(lo, hi + 1)):
        return
    env = dict(os.environ, M844_LO=str(lo), M844_HI=str(hi), M844_DIR=str(d),
               M844_STATE=str(state))
    subprocess.run([str(mgba), str(ROM), str(CAPTURE_LUA)],
                   cwd=str(ROOT / "tools" / "mgba"), check=True,
                   capture_output=True, timeout=600, env=env)


def dump_port_frames() -> int:
    """Run the ignored dump test and turn its raw frames into PNGs."""
    # M871: the dump test writes into its own directory (the env var, default
    # ../tmp/m845) — make sure it exists in case this machine's /tmp never held it.
    PORT_DIR.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cargo", "test", "-p", "firered-app", "--lib", "--",
                    "--ignored", "level_up_frame_dump"],
                   cwd=str(ROOT), check=True, capture_output=True, timeout=900,
                   env=dict(os.environ, M845_DIR=str(PORT_DIR)))
    rows = []
    for line in PORT_LOG.read_text().splitlines():
        m = re.match(r"(\d+) pos=\d+ flash=(\d+) box=(\d+)", line)
        if m:
            rows.append((int(m.group(1)), int(m.group(2)), int(m.group(3))))
    land = next(f for f, flash, _ in rows if flash == 0)
    box1 = next(f for f, _, box in rows if box == 1)
    box2 = next(f for f, _, box in rows if box == 2)
    for f in list(range(land, land + 24)) + [box1, box2]:
        raw = (PORT_DIR / f"port_{f:04}.rgba").read_bytes()
        Image.frombytes("RGBA", (240, 160), raw).convert("RGB").save(
            PORT_DIR / f"port_{f}.png")
    return land, box1, box2


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--state", type=Path,
                    default=SCRATCH_ROOT / "vo-082/states/battle_oaks_lab_rival.ss1")
    ap.add_argument("--output", type=Path, default=SCRATCH_ROOT / "level-up-cmp")
    ap.add_argument("--rom", type=Path, default=None,
                    help="an existing ROM capture tree to read (flash/, box/)")
    ap.add_argument("--mgba", type=Path, default=None,
                    help="mGBA headless 驱动（默认 ../tmp/mgba-headless，缺了就现编）")
    args = ap.parse_args()
    rom_root = args.rom or args.output
    rom_root.mkdir(parents=True, exist_ok=True)

    if args.rom is None:
        mgba = ensure_mgba(args.mgba)
        # 缺 savestate 就自己造一套（oracle 的 setup 驱动，~90 秒，之后走缓存）。
        from visual_oracle import ensure_rom_state
        state = ensure_rom_state(STATE_NAME, args.state, mgba,
                                 out_dir=args.output)
        rom_capture(mgba, rom_root, state, LAND, LAND + 23, "flash")
        rom_capture(mgba, rom_root, state, BOX1, BOX2, "box")
    land, box1, box2 = dump_port_frames()

    healthbox = Image.frombytes(
        "RGBA", (128, 64),
        (ROOT / "assets" / "battle_interface" / "healthbox_player.bin").read_bytes())
    a = healthbox.load()
    mask = [(x, y) for y in range(64) for x in range(128) if a[x, y][3] != 0]

    flash_total = 0
    flash_by_frame = {}
    for i in range(24):
        r = q(Image.open(rom_root / "flash" / f"rom_{LAND + i}.png"))
        p = q(Image.open(PORT_DIR / f"port_{land + i}.png"))
        d = sum(1 for (x, y) in mask
                if 126 + x < 240
                and r.getpixel((126 + x, 72 + y)) != p.getpixel((126 + x, 72 + y)))
        flash_total += d
        if d:
            flash_by_frame[i] = d
    box = {}
    for label, rom_f, port_f in (("page1", BOX1, box1), ("page2", BOX2, box2)):
        r = q(Image.open(rom_root / "box" / f"rom_{rom_f}.png"))
        p = q(Image.open(PORT_DIR / f"port_{port_f}.png"))
        box[label] = sum(1 for y in range(57, 159) for x in range(145, 239)
                         if r.getpixel((x, y)) != p.getpixel((x, y)))
    report = {
        "flash": {"diff_px": flash_total, "by_frame": flash_by_frame,
                  "of": len(mask) * 24},
        "box": box,
    }
    print(json.dumps(report, indent=1))
    ok = box["page1"] == 0 and box["page2"] == 0
    print("verdict:", "pass" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
