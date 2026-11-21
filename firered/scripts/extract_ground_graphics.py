#!/usr/bin/env python3
"""Extract the original footprint, hot-spring and horizontal fog graphics."""
import argparse
import json
from pathlib import Path
import re
import struct

from PIL import Image

ASSETS = Path(__file__).resolve().parents[1] / "assets"


def extract(source):
    graphics = source / "graphics"
    outputs = {}
    for name in ("sand_footprints", "bike_tire_tracks", "hot_springs_water"):
        im = Image.open(graphics / "field_effects/pics" / (name + ".png"))
        assert im.mode == "P"
        pixels = [im.getpixel((tx+x, ty+y)) for ty in range(0, im.height, 16)
                  for tx in range(0, im.width, 16) for y in range(16) for x in range(16)]
        outputs["field_effects/" + name + ".bin"] = bytes(a << 4 | b for a, b in zip(pixels[::2], pixels[1::2]))
    info = source / "src/data/object_events"
    blocks = dict(re.findall(r"const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\n\};",
                             (info/"object_event_graphics_info.h").read_text(), re.S))
    ids = json.loads((ASSETS/"object_graphics.json").read_text())
    tracks = [None] * 152
    for key, sym in re.findall(r"\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)", (info/"object_event_graphics_info_pointers.h").read_text()):
        tracks[ids[key]] = {"NONE":0, "FOOT":1, "BIKE_TIRE":2}[re.search(r"\.tracks = TRACKS_(\w+)",blocks[sym])[1]]
    outputs["field_effects/tracks_by_graphics.bin"] = bytes(tracks)
    fog = Image.open(graphics/"weather/fog_horizontal.png")
    assert fog.size == (64, 64) and fog.mode == "P"
    palette = [list(map(int, row.split())) for row in (graphics/"weather/default.pal").read_text().splitlines()[3:]]
    outputs["weather/fog_horizontal.bin"] = fog.tobytes()
    outputs["weather/default.gbapal"] = b"".join(struct.pack("<H", r//8 | g//8 << 5 | b//8 << 10) for r,g,b in palette)
    return outputs


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name, data in extract(args.source).items():
        if args.check:
            assert (ASSETS/name).read_bytes() == data, name
        else:
            (ASSETS/name).write_bytes(data)
