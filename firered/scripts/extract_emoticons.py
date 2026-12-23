#!/usr/bin/env python3
"""Extract the emote bubble sheet (M561).

`MovementAction_Emote*` starts the `FLDEFF_*_ICON` field effects
(`src/event_object_movement.c:7068-7100`), whose sprite template is
`sSpriteTemplate_Emoticons` (`src/trainer_see.c:647-655`) with
`sGfx_Emoticons` = `graphics/misc/emoticons.png` (`:46`). The sheet is 3 × 5
16×16 frames — exclamation (0-2), double exclamation (3-5), X (6-8), smile
(9-11), question mark (12-14). The native sprite image table swaps the middle
two rows; the runtime resolves that table before sampling this raw sheet.
Each emote's animation is three frames of
4 / 4 / 52 (`sAnimCmd_ExclamationMark1` and its four siblings, `:604-638`), so
a bubble lives 60 frames.

Usage:  python3 scripts/extract_emoticons.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "field_effects"
INDEX = OUT / "emoticons.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")
FRAME = 16


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    ref = Path(args[0] if args else DEFAULT_DECOMP)
    src = ref / "graphics" / "misc" / "emoticons.png"
    img = Image.open(src)
    pal = img.getpalette() or []
    px = img.tobytes()
    cols = img.width // FRAME
    rows = img.height // FRAME
    frames = []
    for k in range(cols * rows):
        fx, fy = k % cols, k // cols
        out = bytearray()
        for y in range(FRAME):
            for x in range(FRAME):
                i = px[(fy * FRAME + y) * img.width + fx * FRAME + x]
                if i == 0:
                    out += bytes((0, 0, 0, 0))
                else:
                    o = i * 3
                    out += bytes((pal[o], pal[o + 1], pal[o + 2], 255))
        frames.append(bytes(out))
    blob = b"".join(frames)
    table = (ref / "src/trainer_see.c").read_text().split("sSpriteImages_Emoticons[] =", 1)[1].split("};", 1)[0]
    sprite_frames = [int(n) for n in re.findall(r"overworld_frame\(sGfx_Emoticons,\s*2,\s*2,\s*(\d+)\)", table)]
    assert len(sprite_frames) == len(frames)
    index = {
        "source": "graphics/misc/emoticons.png",
        "frame_px": FRAME,
        "frames": len(frames),
        "bytes": len(blob),
        "sprite_frame_sources": sprite_frames,
        # Animation slots, resolved through sprite_frame_sources at runtime.
        "emotes": {
            "exclamation": [0, 1, 2],
            "x": [3, 4, 5],
            "double_exclamation": [6, 7, 8],
            "smile": [9, 10, 11],
            "question": [12, 13, 14],
        },
        "anim_frames": [4, 4, 52],
    }
    text = json.dumps(index, indent=1) + "\n"
    if "--check" in sys.argv:
        have = INDEX.read_text() if INDEX.exists() else ""
        if have.strip() != text.strip() or (OUT / "emoticons.bin").read_bytes() != blob:
            print("emoticons assets are stale — re-run without --check")
            return 1
        print("emoticons assets are up to date")
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "emoticons.bin").write_bytes(blob)
    INDEX.write_text(text)
    print(f"wrote {len(frames)} frames ({len(blob)} bytes) to {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
