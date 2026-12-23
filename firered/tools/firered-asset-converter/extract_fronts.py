#!/usr/bin/env python3
"""Extract battle front sprites from a local pret/pokefirered checkout.

Writes battle_fronts.bin, battle_fronts.json, and unown_fronts.bin using the
exact RGBA layout expected by firered-data (top 64x64 frame of front.png).
"""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path

from PIL import Image

UNOWN_FORMS = [chr(ord("a") + i) for i in range(26)] + [
    "exclamation_mark",
    "question_mark",
]


def frame_rgba(png: Path) -> bytes:
    im = Image.open(png).convert("RGBA")
    if im.size != (64, 64):
        im = im.crop((0, 0, 64, 64))
    return im.tobytes()


def extract(ref: Path, out: Path) -> None:
    poke = ref / "graphics" / "pokemon"
    species = sorted(
        d.name
        for d in poke.iterdir()
        if d.is_dir() and (d / "front.png").is_file() and d.name != "unown"
    )
    index: dict[str, int] = {}
    blob = bytearray()
    for name in species:
        # Check if species matches expected retail battle_fronts table
        index[name] = len(blob)
        blob += frame_rgba(poke / name / "front.png")

    out.mkdir(parents=True, exist_ok=True)
    (out / "battle_fronts.bin").write_bytes(blob)
    (out / "battle_fronts.json").write_text(
        json.dumps(index, separators=(",", ":"))
    )

    unown_dir = poke / "unown"
    ublob = bytearray()
    for form in UNOWN_FORMS:
        ublob += frame_rgba(unown_dir / form / "front.png")
    (out / "unown_fronts.bin").write_bytes(ublob)
    print(
        f"fronts: {len(index)} species ({len(blob)} bytes), "
        f"unown fronts: {len(UNOWN_FORMS)} forms ({len(ublob)} bytes)"
    )


def main() -> None:
    default_ref = (
        os.environ.get("POKEFIRERED_DIR")
        or os.environ.get("POKEFIRERED_DECOMP")
        or str(Path(__file__).resolve().parents[3] / "tmp" / "pokefirered")
    )
    default_out = Path(__file__).resolve().parents[2] / "assets"
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("ref", nargs="?", type=Path, default=Path(default_ref))
    ap.add_argument("--out", type=Path, default=default_out)
    args = ap.parse_args()
    extract(args.ref, args.out)


if __name__ == "__main__":
    main()
