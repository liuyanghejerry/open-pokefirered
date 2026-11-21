#!/usr/bin/env python3
"""Boot-chain comparison (M826) — the ROM's © notice vs the port's.

The copyright screen is a static picture once its fade-in is over: capture the
ROM at a boot frame inside the hold (the default 90) and the port at the same
frame, quantize both to the GBA's 5-bit channels and require zero differing
pixels. The fade's own frames (0..16 in, 140..156 out) are reported, never
gated — the ROM's boot counter and the port's own clock start a few frames
apart.

  python3 scripts/boot_compare.py --output ../tmp/boot-cmp [--frames 90,130]

Exit 1 only when a held frame differs or a capture fails.
"""
import argparse
import json
import subprocess
from pathlib import Path

from PIL import Image, ImageChops

from frlg import MGBA_HEADLESS, SCRATCH_ROOT, ROOT, ensure_mgba, require

ROM_BIN = ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba"
# 默认值；`main()` 里会过一遍 `frlg.ensure_mgba()`（缺了就照
# tools/mgba/headless.c 现编，编不出来报错退出）。
MGBA = MGBA_HEADLESS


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
    # The headless driver wants a `.gba` path it can hand to libmgba.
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


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--output", type=Path, default=SCRATCH_ROOT / "boot-cmp")
    ap.add_argument(
        "--frames",
        default=(
            "90,130,158,170,200,206,500,700,705,708,712,716,722,728,740,745,750,755,759,"
            "760,766,780,800,820,830,833,850,880,894,898,910,930,950,962,970,980,986,990,1010,1030,1046,1050,"
            "1158,1202,1215,1250,1251,1302,1330,1372,1380,1385,1389,1458"
        ),
        help=(
            "boot frames to compare: inside the © notice's hold (90/130) and "
            "its fade-out (158/170), the GAME FREAK scene (200/206 the window "
            "opening, 500/700 the text/logo beats), the first shot (705 the "
            "black setup frames, 708/712/716 its white lead-in and steps, "
            "722/728/740 the grass cycle, 745/750 the zoom and the scroll, "
            "755/759 the wipe) and the second one (760/766 its lead-in's steps, "
            "780/800/820/830 the forest pan, 833/850/880 the close-up's, 894 "
            "the last frame before the fight scene's wipe) and its third's "
            "entrance (898 where the picture lands, 910/930 Nidorino walking "
            "in and the Gengar layer sliding, 950/962 the grass clump and the "
            "pan slowing, 970/980/986 up to the frame before the cry), its "
            "fight's two earlier beats (990/1010/1030 the cry, 1046/1050 up to "
            "the handover) and the whole of its tail (1158 the recoil's return "
            "hop, 1202/1215 the two short ones, 1250/1251 the four Gengar back "
            "sprites and `HideBg`, 1302/1330 the white fade's first and last "
            "steps, 1372/1380 the zoom's identity frame and its 2x, "
            "1385/1389 the black fade's two halves, 1458 the hand-over to the "
            "title) — the frames the port matches exactly"
        ),
    )
    ap.add_argument(
        "--tolerance",
        type=int,
        default=0,
        help="differing pixels allowed per frame before the verdict fails",
    )
    args = ap.parse_args()
    # M871: /tmp 里的 mGBA 驱动缺失就现编（`frlg.ensure_mgba`）。
    global MGBA
    MGBA = ensure_mgba()
    out = args.output
    out.mkdir(parents=True, exist_ok=True)
    frames = [int(f) for f in str(args.frames).split(",") if f.strip()]

    report = {"frames": {}, "verdict": "pass", "tolerance": args.tolerance}
    for frame in frames:
        rom_png = out / f"rom_boot_{frame}.png"
        ours_png = out / f"ours_boot_{frame}.png"
        rom_shot(frame, rom_png)
        subprocess.run(
            [
                str(ROOT / "target" / "release" / "firered-app"),
                "--screenshot",
                str(ours_png),
                "--boot",
                "--frames",
                str(frame),
            ],
            cwd=str(ROOT),
            check=True,
            capture_output=True,
            timeout=120,
        )
        require(ours_png.exists(), f"no port frame at {frame}")
        n = diff_px(q(rom_png), q(ours_png))
        report["frames"][str(frame)] = {"diff_px": n}
        if n > args.tolerance:
            report["verdict"] = "fail"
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

    (out / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report["frames"]))
    print(f"verdict: {report['verdict']}")
    return int(report["verdict"] != "pass")


if __name__ == "__main__":
    raise SystemExit(main())
