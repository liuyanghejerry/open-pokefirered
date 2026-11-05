#!/usr/bin/env python3
"""Extract original indexed move-item line art without resampling or recoloring."""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import subprocess

from PIL import Image

REVISION = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
SOURCE_SHA256 = "c842135b5874b59e7670500f77a04819873f657505b2cbae381af2a43238e48a"


def extract(source_root: Path, output: Path) -> None:
    revision = subprocess.check_output(
        ["git", "-C", str(source_root), "rev-parse", "HEAD"], text=True
    ).strip()
    if revision != REVISION:
        raise ValueError(f"source revision differs: {revision}")
    source = source_root / "graphics/interface/bag_swap.png"
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    if digest != SOURCE_SHA256:
        raise ValueError(f"source art differs: {digest}")
    with Image.open(source) as image:
        if image.mode != "P" or image.size != (16, 32):
            raise ValueError("expected original 16x32 indexed image")
        pixels = image.tobytes()
        if max(pixels) >= 16:
            raise ValueError("expected 4bpp palette indices")
        rgb = image.getpalette()[:48]
        palette = b"".join(
            struct.pack("<H", (r >> 3) | ((g >> 3) << 5) | ((b >> 3) << 10))
            for r, g, b in zip(rgb[::3], rgb[1::3], rgb[2::3])
        )
    output.mkdir(parents=True, exist_ok=True)
    (output / "bag_swap.idx").write_bytes(pixels)
    (output / "bag_swap.pal").write_bytes(palette)
    (output / "art-manifest.json").write_text(
        json.dumps({"source": str(source), "source_sha256": digest, "size": [16, 32]}, indent=2)
        + "\n"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    extract(args.source_root.resolve(), args.output.resolve())
