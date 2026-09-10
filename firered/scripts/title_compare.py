#!/usr/bin/env python3
"""Title-screen comparison (M359) — the ROM title vs the Rust TitleScreen.

The title has two visual tiers with different verdict semantics:

* static tier  — wordmark, FIRERED VERSION banner, Charizard art, PRESS
  START, copyright bar (all baked into the median plate): must match the
  ROM exactly (0 px after 5-bit quantization);
* dynamic tier — the drifting ember particles (a chaotic particle system
  ported from Task_FlameSpawner): same generator and density, but the
  spawn-phase offset to the ROM's scene start is unknowable, so this band
  is reported, never gated.

  python3 scripts/title_compare.py --output /tmp/title-cmp [--frames 0]

Exit 1 only when the static tier differs or a capture fails.
"""
import argparse
import subprocess
from pathlib import Path

from PIL import Image, ImageChops

from frlg import ROOT, require

ROM_SHOT_FRAMES = 2200  # boot frames before the settled title reference
EMBER_BAND = (0, 56, 240, 114)


def q(path):
    return Image.open(path).convert("RGB").point(lambda v: (v >> 3) << 3)


def diff_px(a, b):
    d = ImageChops.difference(a, b)
    return sum(1 for p in d.getdata() if p != (0, 0, 0))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--output", type=Path, default=Path("/tmp/title-cmp"))
    ap.add_argument("--frames", type=int, default=0,
                    help="title frames advanced on the Rust side before capture")
    ap.add_argument("--rom-frame", type=Path,
                    default=Path("/tmp/vo-shots/tt_0600.png"),
                    help="ROM reference frame (boot+2200, full title)")
    args = ap.parse_args()
    out = args.output
    out.mkdir(parents=True, exist_ok=True)

    rom_png = out / "rom_title.png"
    if args.rom_frame.exists():
        shutil_copy(args.rom_frame, rom_png)
    else:
        # capture the reference with the headless driver
        sidecar = ROOT / "tools" / "mgba" / "visual_script.txt"
        script = out / "rom_title_script.txt"
        script.write_text(
            f"wait {ROM_SHOT_FRAMES}\nshot {rom_png}\n")
        sidecar.write_text(f"{script}\n{out / 'rom_title.log'}\n")
        subprocess.run(
            ["/tmp/mgba-headless", str(out / "rom.gba"), "visual.lua"],
            cwd=str(ROOT / "tools" / "mgba"), check=True,
            capture_output=True, timeout=300)
    require(rom_png.exists(), "no ROM title frame")

    ours_png = out / f"ours_title_{args.frames}.png"
    subprocess.run(
        [str(ROOT / "target" / "release" / "firered-app"), "--screenshot",
         str(ours_png), "--title", "--frames", str(args.frames)],
        cwd=str(ROOT), check=True, capture_output=True, timeout=120)
    require(ours_png.exists(), "no Rust title frame")

    a, b = q(rom_png), q(ours_png)
    static_boxes = [(0, 0, 240, EMBER_BAND[1]), (0, EMBER_BAND[3], 240, 160)]
    report = {"rust_frames": args.frames, "tiers": {}}
    static_diff = 0
    for i, box in enumerate(static_boxes):
        n = diff_px(a.crop(box), b.crop(box))
        static_diff += n
        report["tiers"][f"static_{i}"] = {"box": list(box), "diff_px": n}
    n_dyn = diff_px(a.crop(EMBER_BAND), b.crop(EMBER_BAND))
    report["tiers"]["ember_dynamic"] = {
        "box": list(EMBER_BAND), "diff_px": n_dyn,
        "note": "chaotic particle phase; reported, not gated",
    }
    # composites
    panel = Image.new("RGB", (240 * 3 + 20, 160), (24, 24, 24))
    panel.paste(Image.open(rom_png).convert("RGB"), (0, 0))
    panel.paste(Image.open(ours_png).convert("RGB"), (250, 0))
    heat = ImageChops.difference(a, b).convert("L")
    panel.paste(Image.merge("RGB", (heat, Image.new("L", heat.size, 0),
                                    Image.new("L", heat.size, 0))), (500, 0))
    panel = panel.resize((panel.width * 2, panel.height * 2), Image.NEAREST)
    panel.save(out / "cmp_title.png")

    report["static_diff_px"] = static_diff
    report["verdict"] = "pass" if static_diff == 0 else "fail"
    (out / "report.json").write_text(__import__("json").dumps(report, indent=2) + "\n")
    print(__import__("json").dumps(report["tiers"]))
    print(f"verdict: {report['verdict']} (static {static_diff}px, "
          f"ember {n_dyn}px reported)")
    return int(report["verdict"] != "pass")


def shutil_copy(src, dst):
    import shutil
    shutil.copy(src, dst)


if __name__ == "__main__":
    raise SystemExit(main())
