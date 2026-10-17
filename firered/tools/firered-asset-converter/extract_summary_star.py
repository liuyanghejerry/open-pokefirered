#!/usr/bin/env python3
"""Extract summary shiny-star ANIMCMD_FRAME(1) with GBA palette colours."""
import pathlib
import sys
from PIL import Image

reference = pathlib.Path(sys.argv[1])
image = Image.open(reference / 'graphics/summary_screen/shiny_star.png')
assert image.mode == 'P' and image.size == (8, 16)
palette = image.getpalette()
indices = image.crop((0, 8, 8, 16)).tobytes()
rgba = bytearray()
for index in indices:
    for colour in palette[index*3:index*3+3]:
        value = colour >> 3
        rgba.append((value << 3) | (value >> 2))
    rgba.append(0 if index == 0 else 255)
output = pathlib.Path(__file__).resolve().parents[2] / 'assets/summary_shiny_star.bin'
output.write_bytes(rgba)
