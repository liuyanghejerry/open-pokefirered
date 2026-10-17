#!/usr/bin/env python3
"""Extract original PC marking editor sprites and the storage popup frames.

This extractor is intentionally separate from the broad map converter. It uses
the editor's markings2 sheet and each player's chosen frame's own palette.
"""
import argparse
import struct
from pathlib import Path
from PIL import Image


def png_palette(image):
    values = image.getpalette()
    if image.mode != "P" or values is None:
        raise ValueError("expected original indexed image")
    return [tuple(((values[i * 3 + c] // 8) * 255) // 31 for c in range(3))
            for i in range(16)]


def jasc_palette(path):
    lines = path.read_text().splitlines()
    assert lines[:3] == ["JASC-PAL", "0100", "16"]
    return [tuple(((int(v) // 8) * 255) // 31 for v in line.split()) for line in lines[3:19]]


def linear_sprite(image, colors, offset, width, height):
    return compose_tiles([rgba_tile(image, colors, i) for i in
                          range(offset, offset + width * height // 64)], width, height)


def rgba_tile(image, colors, tile):
    x0 = (tile % (image.width // 8)) * 8
    y0 = (tile // (image.width // 8)) * 8
    data = bytearray()
    for y in range(8):
        for x in range(8):
            index = image.getpixel((x0 + x, y0 + y)) & 15
            data.extend((*colors[index], 255) if index else (0, 0, 0, 0))
    return bytes(data)


def compose_tiles(tiles, width, height):
    result = bytearray(width * height * 4)
    columns = width // 8
    for tile, pixels in enumerate(tiles):
        tx, ty = tile % columns, tile // columns
        for y in range(8):
            dest = ((ty * 8 + y) * width + tx * 8) * 4
            result[dest:dest + 32] = pixels[y * 32:y * 32 + 32]
    return result


def extract(ref, out):
    target = out / "mon_markings"
    target.mkdir(parents=True, exist_ok=True)
    image = Image.open(ref / "graphics/misc/markings2.png")
    colors = png_palette(image)
    tiles = [rgba_tile(image, colors, i) for i in range(25)]
    (target / "menu_icons.bin").write_bytes(b"".join(tiles[:9]))
    (target / "menu_text.bin").write_bytes(compose_tiles(tiles[9:25], 32, 32))
    image = Image.open(ref / "graphics/misc/mon_markings.png")
    colors = png_palette(image)
    (target / "combo.bin").write_bytes(b"".join(
        linear_sprite(image, colors, frame * 4, 32, 8) for frame in range(16)))
    windows, frame_tiles = bytearray(), bytearray()
    for frame in range(1, 11):
        image = Image.open(ref / f"graphics/text_window/type{frame}.png")
        colors = png_palette(image)
        parts = [rgba_tile(image, colors, i) for i in range(9)]
        frame_tiles.extend(b"".join(parts))
        rows = [0, *([1] * 12), 2]
        buffered = [parts[row * 3 + column] for row in rows
                    for column in [0, *([1] * 6), 2]]
        windows.extend(compose_tiles(buffered, 64, 128))
    (target / "menu_frames.bin").write_bytes(windows)
    (target / "user_frame_tiles.bin").write_bytes(frame_tiles)

    image = Image.open(ref / "graphics/pokemon_storage/item_info_frame.png")
    colors = png_palette(image)
    (target / "popup_palette.bin").write_bytes(bytes(v for i, rgb in enumerate(colors)
                                                 for v in (*rgb, 255 if i else 0)))
    pal = (ref / "graphics/text_window/stdpal_3.pal").read_text().splitlines()
    assert pal[:3] == ["JASC-PAL", "0100", "16"]
    colors = [tuple(((int(v) // 8) * 255) // 31 for v in line.split()) for line in pal[3:19]]
    image = Image.open(ref / "graphics/text_window/std.png")
    (target / "message_frame_tiles.bin").write_bytes(
        b"".join(rgba_tile(image, colors, i) for i in range(9)))
    (target / "message_palette.bin").write_bytes(bytes(v for i, rgb in enumerate(colors)
                                                   for v in (*rgb, 255 if i else 0)))

    # Party's BG1 tilemap and dynamic filled/empty slot patches. Its sliding
    # rectangle is chosen by the controller, not baked into the static screen.
    storage = ref / "graphics/pokemon_storage"
    image = Image.open(storage / "menu.png")
    colors = jasc_palette(storage / "party_menu.pal")
    (target / "party_bg_tiles.bin").write_bytes(b"".join(
        rgba_tile(image, colors, i) for i in range(image.width * image.height // 64)))
    for source, name in [("party_menu.bin", "party_map.bin"),
                         ("party_slot_filled.bin", "party_slot_filled.bin"),
                         ("party_slot_empty.bin", "party_slot_empty.bin")]:
        raw = (storage / source).read_bytes()
        assert all((entry >> 12) == 1 for entry, in struct.iter_unpack("<H", raw))
        (target / name).write_bytes(raw)

    # The box selector always requests loadPal=false and uses already-loaded
    # PALTAG_MISC1. Its arrows retain PALTAG_MISC2 from their sprite template.
    colors = jasc_palette(storage / "misc1.pal")
    image = Image.open(storage / "choose_box_menu_center.png")
    (target / "choose_box_center.bin").write_bytes(linear_sprite(image, colors, 0, 64, 64))
    image = Image.open(storage / "choose_box_menu_corners.png")
    corners = bytearray()
    for offset, height in [(0, 32), (4, 16), (6, 32), (10, 16)]:
        # Keep fixed8x32 records. Lower sprites draw only16 rows but retain
        # their original8x32 center-to-corner vector after the size change.
        sprite = linear_sprite(image, colors, offset, 8, height)
        corners.extend(sprite)
        corners.extend(bytes(8 * (32 - height) * 4))
    (target / "choose_box_corners.bin").write_bytes(corners)
    (target / "choose_box_palette.bin").write_bytes(bytes(v for i, rgb in enumerate(colors)
                                                      for v in (*rgb, 255 if i else 0)))
    colors = jasc_palette(storage / "misc2.pal")
    image = Image.open(storage / "box_scroll_arrow.png")
    (target / "choose_box_arrows.bin").write_bytes(b"".join(
        linear_sprite(image, colors, offset, 8, 16) for offset in (0, 2)))
    colors = png_palette(Image.open(storage / "scrolling_bg.png"))
    (target / "display_palette.bin").write_bytes(bytes(v for i, rgb in enumerate(colors)
                                                     for v in (*rgb, 255 if i else 0)))
    image = Image.open(ref / "graphics/pokemon/egg/front.png")
    colors = jasc_palette(ref / "graphics/pokemon/egg/normal.pal")
    (target / "egg_front.bin").write_bytes(linear_sprite(image, colors, 0, 64, 64))
    image = Image.open(storage / "cursor.png")
    shadow = Image.open(storage / "cursor_shadow.png")
    for mode, name in [(0,"misc2"),(1,"misc1")]:
        colors = jasc_palette(storage / f"{name}.pal")
        (target / f"hand{mode}.bin").write_bytes(b"".join(
            linear_sprite(image, colors, offset, 32, 32) for offset in (0,16,32,48)))
        (target / f"hand_shadow{mode}.bin").write_bytes(linear_sprite(shadow, colors, 0, 16, 16))
    image = Image.open(storage / "waveform.png")
    colors = jasc_palette(storage / "misc2.pal")
    (target / "waveform.bin").write_bytes(b"".join(
        linear_sprite(image, colors, frame*2, 16, 8) for frame in range(7)))
    print(f"PC editor: {len(windows)} frame RGBA bytes, 9 icons, text32x32, popup/message frames")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--ref", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    extract(args.ref, args.out)
