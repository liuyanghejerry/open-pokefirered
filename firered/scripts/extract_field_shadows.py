#!/usr/bin/env python3
"""Extract native shadow masks and all object graphics height/shadow metadata."""
import argparse
import json
import re
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SIZES = [("small", 8, 8), ("medium", 16, 8), ("large", 32, 8), ("extra_large", 64, 32)]

def extract(ref):
    ids = json.loads((ROOT / "assets/object_graphics.json").read_text())
    info = (ref / "src/data/object_events/object_event_graphics_info.h").read_text()
    blocks = dict(re.findall(r"const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\n\};", info, re.S))
    pointers = (ref / "src/data/object_events/object_event_graphics_info_pointers.h").read_text()
    rows = [None] * 152
    for token, symbol in re.findall(r"\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)", pointers):
        body = blocks[symbol]
        height = int(re.search(r"\.height = (\d+),", body)[1])
        size = {"S": 0, "M": 1, "L": 2, "XL": 3}[re.search(r"\.shadowSize = SHADOW_SIZE_(\w+),", body)[1]]
        rows[ids[token]] = [height, size]
    assert len(rows) == 152 and all(row is not None for row in rows)
    outputs = {ROOT / "assets/field_effects/shadow_metadata.json": (json.dumps(rows, separators=(",", ":")) + "\n").encode()}
    for name, width, height in SIZES:
        image = Image.open(ref / f"graphics/field_effects/pics/shadow_{name}.png")
        assert image.mode == "P" and image.size == (width, height)
        pixels = image.tobytes()
        assert set(pixels) == {0, 15} and image.getpalette()[45:48] == [0, 0, 0]
        # Port's linear 4bpp format, high nibble first, not raw GBA tile order.
        packed = bytes((pixels[i] << 4) | pixels[i + 1] for i in range(0, len(pixels), 2))
        outputs[ROOT / f"assets/field_effects/shadow_{name}.bin"] = packed
    return outputs

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("decomp", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for path, content in extract(args.decomp).items():
        if args.check:
            assert path.read_bytes() == content, f"stale artifact: {path}"
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
    print("verified" if args.check else "wrote", "152 graphics entries and four native shadow masks")

if __name__ == "__main__":
    main()
