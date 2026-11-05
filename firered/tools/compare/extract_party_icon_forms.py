"""Verify/extract both Unown poses and FireRed's Deoxys Attack menu icon.

Existing unown_icons.bin remains the first-pose table consumed by Studio.
Index zero is transparent, independently of PNG transparency metadata.
"""
import argparse
import subprocess
from pathlib import Path
from PIL import Image
from reproduce_forced_switch_original import PIN


def rgba(path, frame):
    image = Image.open(path)
    assert image.mode == 'P' and image.size == (32, 64), path
    palette = image.getpalette()
    return bytes(channel for index in image.crop((0, frame * 32, 32, frame * 32 + 32)).tobytes()
                 for channel in (*palette[index * 3:index * 3 + 3], 0 if index == 0 else 255))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    assert subprocess.check_output(['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True).strip() == PIN
    graphics = args.reference / 'graphics/pokemon'
    assets = Path(__file__).resolve().parents[2] / 'assets'
    letters = list('abcdefghijklmnopqrstuvwxyz') + ['exclamation_mark', 'question_mark']
    paths = [graphics / 'unown' / letter / 'icon.png' for letter in letters]
    assert b''.join(rgba(path, 0) for path in paths) == (assets / 'unown_icons.bin').read_bytes()
    outputs = {
        'unown_icons_frame1.bin': b''.join(rgba(path, 1) for path in paths),
        'deoxys_icon_attack.bin': b''.join(rgba(graphics / 'deoxys/icon_attack.png', frame) for frame in range(2)),
    }
    for name, data in outputs.items():
        if args.write:
            (assets / name).write_bytes(data)
        else:
            assert (assets / name).read_bytes() == data, name
    print('PASS: 28 Unown forms x 2 frames and both Deoxys Attack icon frames')


if __name__ == '__main__':
    main()
