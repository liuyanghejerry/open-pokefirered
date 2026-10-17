#!/usr/bin/env python3
"""BattleCreateYesNoCursorAt: indexed textbox tiles 1/2.
LoadBattleMenuWindowGfx replaces BG palette 1 with the selected user frame.
"""
import pathlib
import sys
from PIL import Image

reference = pathlib.Path(sys.argv[1])
image = Image.open(reference / 'graphics/battle_interface/textbox.png')
assert image.mode == 'P' and image.width % 8 == 0
indices = bytearray()
for tile in [1, 2]:
    tx, ty = (tile % (image.width // 8))*8, (tile // (image.width // 8))*8
    indices.extend(image.crop((tx, ty, tx+8, ty+8)).tobytes())
assert len(indices) == 128 and max(indices) < 16
(pathlib.Path(__file__).resolve().parents[2] / 'assets/battle_yes_no_cursor.bin').write_bytes(indices)
