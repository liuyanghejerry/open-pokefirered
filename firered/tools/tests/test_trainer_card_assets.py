"""Reference-backed resource checks; set FIRERED_REFERENCE to the decomp checkout."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import importlib.util
import os
from pathlib import Path
import tempfile
import unittest
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
REFERENCE = Path(os.environ.get('FIRERED_REFERENCE', '/tmp/open-pokefirered-audit-reference'))

@unittest.skipUnless((REFERENCE/'graphics/trainer_card/stickers.png').exists(), 'requires FIRERED_REFERENCE')
class TrainerCardAssets(unittest.TestCase):
    def test_original_sticker_pixels_palettes_and_back_map(self):
        source = REFERENCE/'graphics/trainer_card'
        assets = ROOT/'assets/trainer_card'
        self.assertEqual((assets/'back.bin').read_bytes(), (source/'back.bin').read_bytes())
        image = Image.open(source/'stickers.png')
        packed = (assets/'stickers.bin').read_bytes()
        self.assertEqual(len(packed), image.width*image.height//2)
        # Decode every output pixel independently of the extraction helper.
        for y in range(image.height):
            for x in range(image.width):
                tile = (y//8)*(image.width//8)+x//8
                byte = packed[tile*32+(y%8)*4+(x%8)//2]
                self.assertEqual((byte>>(4 if x%2==0 else 0))&15,image.getpixel((x,y)))
        for tier in range(1,5):
            colors = [tuple(map(int,line.split())) for line in (source/f'stickers{tier}.pal').read_text().splitlines()[3:19]]
            expected = bytes((channel//8)*8+(channel//8)//4 for color in colors for channel in color)
            self.assertEqual((assets/f'stickers{tier}_pal.bin').read_bytes(),expected)

    def test_egg_photo_icon_uses_gba_transparency_without_png_trns(self):
        source=Image.open(REFERENCE/'graphics/pokemon/egg/icon.png')
        actual=(ROOT/'assets/egg_icon.bin').read_bytes()
        rgba=source.convert('RGBA')
        for y in range(64):
            for x in range(32):
                offset=(y*32+x)*4
                self.assertEqual(actual[offset+3],0 if source.getpixel((x,y))==0 else 255)
                self.assertEqual(tuple(actual[offset:offset+3]),rgba.getpixel((x,y))[:3])

    def test_converter_reproduces_all_committed_card_assets(self):
        spec=importlib.util.spec_from_file_location('trainer_card_converter',ROOT/'tools/firered-asset-converter/convert.py')
        converter=importlib.util.module_from_spec(spec);spec.loader.exec_module(converter)
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            converter.extract_trainer_card(REFERENCE,output)
            for asset in (ROOT/'assets/trainer_card').iterdir():
                self.assertEqual((output/'trainer_card'/asset.name).read_bytes(),asset.read_bytes(),asset.name)

if __name__=='__main__':unittest.main()
