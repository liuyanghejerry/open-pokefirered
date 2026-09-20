#!/usr/bin/env python3
"""Title-screen comparison — the ROM's title vs the Rust TitleScreen.

The port's title runs the ROM's own startup first (`CB2_InitTitleScreen` →
`Task_TitleScreenMain`'s scenes: the sprite flash, the box art's greyed palette
fading in, the two sweeps), and only then the settled screen. Both tiers are
compared against the ROM itself, captured through the headless driver — there
is no checked-in reference frame.

* startup tier — boot frames inside that startup (1465 is the ROM's first
  filled frame, the flash's own; the box art's palette lands its full grey on
  1598). The port is captured with `--boot --frames`, which addresses the whole
  chain by boot frame, and every one of these must match exactly;
* settled tier — the drifting ember particles and the slash sprite are a field
  whose phase the port does not reproduce, so single frames are compared as
  medians of nine frames (which is also how the port's baked plate was made)
  and the residue is *reported* rather than gated, as the plate's own milestone
  did. The settled art under it is the plate, unchanged.

  python3 scripts/title_compare.py --output /tmp/title-cmp
  python3 scripts/title_compare.py --output /tmp/title-cmp --rom-boot 2200

Exit 1 only when a gated tier differs or a capture fails.
"""
import argparse
import json
import statistics
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops

from frlg import ROOT, require

MGBA = Path("/tmp/mgba-headless")
ROM_BIN = Path("/Users/liuyanghe02/develop/open-pokefirered/assets/1636 - Pokemon Fire Red (U)(Squirrels).gba")
# Boot frames of the startup the port must match frame for frame: the flash's
# first and last visible rows, the black stretch, one frame either side of each
# of the fade's eleven-frame steps, and the window's whole sweep — the border's
# 24-px reveal (1643-1652), the ten-frame hold, the copyright line's slide
# (1663-1673) and the frames either side of both. The frame the run scene takes
# over on (1726) is the last of them: from there the settled plate and its
# embers are the settled tier's business.
STARTUP_FRAMES = [
    1465, 1470, 1476, 1480, 1484, 1488, 1489, 1500, 1510, 1520, 1521, 1526, 1532, 1537, 1543,
    1548, 1554, 1559, 1565, 1570, 1576, 1581, 1587, 1592, 1598, 1603, 1610, 1620, 1630, 1642,
    1643, 1645, 1648, 1652, 1655, 1660, 1662, 1663, 1664, 1666, 1668, 1670, 1672, 1673, 1674,
    1680, 1690, 1694, 1700, 1710, 1720, 1726,
]


def q(path):
    return Image.open(path).convert("RGB").point(lambda v: (v >> 3) << 3)


def diff_px(a, b):
    d = ImageChops.difference(a, b)
    return sum(1 for p in d.getdata() if p != (0, 0, 0))


def rom_shot(frame, png):
    """One ROM frame through the headless driver (`wait` + `shot`)."""
    sidecar = ROOT / "tools" / "mgba" / "visual_script.txt"
    script = png.with_suffix(".txt")
    script.write_text(f"wait {frame}\nshot {png}\n")
    sidecar.write_text(f"{script}\n{png.with_suffix('.log')}\n")
    rom = png.parent / "rom.gba"
    if not rom.exists():
        import shutil

        shutil.copy(ROM_BIN, rom)
    subprocess.run(
        [str(MGBA), str(rom), "visual.lua"],
        cwd=str(ROOT / "tools" / "mgba"),
        check=True,
        capture_output=True,
        timeout=300,
    )
    require(png.exists(), f"no ROM frame at {frame}")


def port_shot(frame, png):
    """One port frame, addressed by boot frame (`--boot` runs the whole chain
    and then the title's own startup)."""
    subprocess.run(
        [
            str(ROOT / "target" / "release" / "firered-app"),
            "--screenshot",
            str(png),
            "--boot",
            "--frames",
            str(frame),
        ],
        cwd=str(ROOT),
        check=True,
        capture_output=True,
        timeout=120,
    )
    require(png.exists(), f"no port frame at {frame}")


def median_image(paths):
    """Per-pixel median of same-sized RGB frames (the ember field cancels)."""
    ims = [q(p) for p in paths]
    w, h = ims[0].size
    data = [im.tobytes() for im in ims]
    out = bytearray(w * h * 3)
    n = len(data)
    for i in range(w * h * 3):
        out[i] = statistics.median(data[k][i] for k in range(n))
    return Image.frombytes("RGB", (w, h), bytes(out))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--output", type=Path, default=Path("/tmp/title-cmp"))
    ap.add_argument("--rom-boot", type=int, default=2200,
                    help="boot frame of the settled title (the median's centre)")
    ap.add_argument("--span", type=int, default=4,
                    help="frames either side of --rom-boot in the median")
    ap.add_argument("--startup-frames", default=",".join(str(f) for f in STARTUP_FRAMES),
                    help="boot frames of the startup to compare frame for frame")
    ap.add_argument("--skip-startup", action="store_true")
    ap.add_argument("--skip-settled", action="store_true")
    args = ap.parse_args()
    out = args.output
    out.mkdir(parents=True, exist_ok=True)

    report = {"tiers": {}, "verdict": "pass"}
    failures = 0

    if not args.skip_startup:
        startup = {}
        for frame in [int(f) for f in str(args.startup_frames).split(",") if f.strip()]:
            rom_png = out / f"rom_boot_{frame}.png"
            ours_png = out / f"ours_boot_{frame}.png"
            if not rom_png.exists():
                rom_shot(frame, rom_png)
            port_shot(frame, ours_png)
            n = diff_px(q(rom_png), q(ours_png))
            startup[str(frame)] = n
            if n:
                failures += 1
            panel = Image.new("RGB", (240 * 3 + 20, 160), (24, 24, 24))
            panel.paste(Image.open(rom_png).convert("RGB"), (0, 0))
            panel.paste(Image.open(ours_png).convert("RGB"), (250, 0))
            heat = ImageChops.difference(q(rom_png), q(ours_png)).convert("L")
            panel.paste(
                Image.merge("RGB", (heat, Image.new("L", heat.size, 0), Image.new("L", heat.size, 0))),
                (500, 0),
            )
            panel.resize((panel.width * 2, panel.height * 2), Image.NEAREST).save(
                out / f"cmp_boot_{frame}.png"
            )
        report["tiers"]["startup"] = startup
        print(json.dumps({"startup": startup}))

    if not args.skip_settled:
        # The settled title, embers and all: nine frames a side, medianed.
        rom_frames, ours_frames = [], []
        for k in range(9):
            frame = args.rom_boot - args.span * 4 + k * args.span
            rom_png = out / f"rom_settled_{frame}.png"
            ours_png = out / f"ours_settled_{frame}.png"
            if not rom_png.exists():
                rom_shot(frame, rom_png)
            port_shot(frame, ours_png)
            rom_frames.append(rom_png)
            ours_frames.append(ours_png)
        rom_med = median_image(rom_frames)
        ours_med = median_image(ours_frames)
        rom_med.save(out / "rom_title.png")
        ours_med.save(out / "ours_title.png")
        n = diff_px(rom_med, ours_med)
        report["tiers"]["settled"] = {
            "median_frames": len(rom_frames), "diff_px": n,
            "note": "the settling frames' own ember/slash phase; reported, not gated",
        }
        # A single pair, for the record: the ember phase differs by design.
        single = diff_px(q(out / f"rom_settled_{args.rom_boot}.png"),
                         q(out / f"ours_settled_{args.rom_boot}.png"))
        report["tiers"]["settled_single_frame"] = {
            "boot": args.rom_boot, "diff_px": single,
            "note": "the ember field's own phase; reported, not gated",
        }
        panel = Image.new("RGB", (240 * 3 + 20, 160), (24, 24, 24))
        panel.paste(rom_med, (0, 0))
        panel.paste(ours_med, (250, 0))
        heat = ImageChops.difference(rom_med, ours_med).convert("L")
        panel.paste(
            Image.merge("RGB", (heat, Image.new("L", heat.size, 0), Image.new("L", heat.size, 0))),
            (500, 0),
        )
        panel.resize((panel.width * 2, panel.height * 2), Image.NEAREST).save(out / "cmp_title.png")
        print(json.dumps({"settled": report["tiers"]["settled"],
                          "settled_single_frame": report["tiers"]["settled_single_frame"]}))

    report["verdict"] = "pass" if failures == 0 else "fail"
    (out / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"verdict: {report['verdict']}")
    return int(report["verdict"] != "pass")


if __name__ == "__main__":
    sys.exit(main())
