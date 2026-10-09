#!/usr/bin/env python3
"""Capture every outdoor Johto edge with the actual game renderer.

Run `cargo build -p firered-app` first. The player position fixes the camera;
some samples deliberately sit in blocked forest or water to inspect corners.
"""
import argparse
from pathlib import Path
import subprocess

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
MAPS = [
    ("Johto_NewBarkTown", 20, 18),
    ("Johto_Route29", 60, 18),
    ("Johto_CherrygroveCity", 40, 18),
    ("Johto_Route30", 20, 54),
    ("Johto_Route31", 40, 18),
    ("Johto_VioletCity", 40, 36),
    ("Johto_AzaleaTown", 40, 22),
]


def capture(output, binary):
    output.mkdir(parents=True, exist_ok=True)
    for name, width, height in MAPS:
        xs = list(range(0, width, 10)) + [width - 1]
        poses = [(x, 0, "north") for x in xs]
        poses += [(x, height - 1, "south") for x in xs]
        ys = sorted({6, height - 6, *range(6, height - 5, 10)})
        poses += [(x, y, side) for side, x in [("west", 0), ("east", width - 1)]
                  for y in ys]
        if name == "Johto_NewBarkTown":
            poses.append((12, 1, "reported"))
        sheet = Image.new("RGB", (1024, ((len(poses) + 3) // 4) * 188 + 22), (32, 32, 32))
        draw = ImageDraw.Draw(sheet)
        draw.text((8, 5), name + " | boundary camera samples", fill=(230, 230, 230))
        for index, (x, y, side) in enumerate(poses):
            path = output / f"{name}-{side}-{x}-{y}.png"
            subprocess.run([
                str(binary), "--map", name, f"--spawn={x},{y}",
                "--frames", "120", "--screenshot", str(path),
            ], check=True, cwd=ROOT, stdout=subprocess.DEVNULL)
            sx, sy = index % 4 * 256, index // 4 * 188 + 22
            draw.text((sx + 8, sy + 5), f"{side}: {x},{y}", fill=(230, 230, 230))
            with Image.open(path) as frame:
                sheet.paste(frame, (sx + 8, sy + 22))
        sheet.save(output / f"{name}-edges.png")
        print(f"{name}: {len(poses)} edge views")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=Path("/tmp/johto-edge-audit"))
    parser.add_argument("--binary", type=Path, default=ROOT / "target/debug/firered-app")
    args = parser.parse_args()
    if not args.binary.is_file():
        parser.error("game binary is missing; run cargo build -p firered-app first")
    capture(args.output.resolve(), args.binary.resolve())
