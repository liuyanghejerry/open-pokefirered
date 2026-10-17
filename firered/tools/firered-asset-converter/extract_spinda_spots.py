#!/usr/bin/env python3
"""Extract DrawSpindaSpots' indexed front, palette and four native masks."""
import pathlib
import sys
from PIL import Image

reference = pathlib.Path(sys.argv[1])
output = pathlib.Path(__file__).resolve().parents[2] / 'assets'
image = Image.open(reference / 'graphics/pokemon/spinda/front.png')
assert image.mode == 'P' and image.size == (64, 64)
indices = image.tobytes()
assert max(indices) < 16
palette = image.getpalette()
rgba = bytes(c for i in range(16) for c in (*palette[i*3:i*3+3], 0 if i == 0 else 255))
masks = b''.join((reference / f'graphics/spinda_spots/spot_{i}.bin').read_bytes() for i in range(4))
assert len(masks) == 128
(output / 'spinda_front_indices.bin').write_bytes(indices)
(output / 'spinda_palette.bin').write_bytes(rgba)
(output / 'spinda_spots.bin').write_bytes(masks)
