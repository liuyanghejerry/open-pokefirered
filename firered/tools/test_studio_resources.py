"""Check preview decoding against runtime asset layout, including transparency."""
import base64
import io
import unittest
from pathlib import Path
from PIL import Image, ImageOps
import studio_resources as resources

ROOT = Path(__file__).resolve().parents[1]


def decode(card):
    return Image.open(io.BytesIO(base64.b64decode(card['image'].split(',', 1)[1])))


class ResourcesTest(unittest.TestCase):
    def test_species_and_footprint(self):
        cards = resources.species_cards(ROOT, 'BULBASAUR')
        self.assertEqual([c['width'] for c in cards], [64, 64, 32, 16])
        index = resources.read(ROOT, 'battle_fronts.json')['bulbasaur']
        raw = (ROOT / 'assets/battle_fronts.bin').read_bytes()[index:index + 16384]
        self.assertEqual(decode(cards[0]).tobytes(), raw)
        self.assertIsNotNone(decode(cards[-1]).getbbox())
        self.assertEqual(decode(cards[0]).getpixel((0, 0))[3], 0)

    def test_item_shared_icon_and_move_refs(self):
        items = resources.read(ROOT, 'items.json')
        for name in ['MASTER_BALL', 'SUPER_POTION', 'TM01']:
            value = next(v for v in items if v['name'] == name)
            cards = resources.record_resources(ROOT, 'items', 'unused', value)['cards']
            self.assertEqual(decode(cards[0]).size, (24, 24))
            self.assertIsNotNone(decode(cards[0]).getbbox())
        cards = resources.move_cards(ROOT, 'THUNDERBOLT')
        self.assertTrue(any('Electricity' in c['label'] for c in cards))
        self.assertTrue(all(decode(c).getbbox() for c in cards))
        self.assertEqual(resources.move_cards(ROOT, 'UNKNOWN_MOVE'), [])

    def test_npc_direction_and_missing_dynamic_graphic(self):
        events = {'objects': [dict(x=3, y=5, graphics_id='OBJ_EVENT_GFX_WOMAN_1',
                  movement_type='MOVEMENT_TYPE_FACE_RIGHT'),
                  dict(x=1, y=2, graphics_id='OBJ_EVENT_GFX_VAR_0')]}
        sprites = resources.npc_sprites(ROOT, events)
        sheet = ROOT / 'assets/sprites/woman_1.bin'
        raw = sheet.read_bytes()
        image = Image.frombytes('RGBA', (len(raw) // 128, 32), raw)
        expected = ImageOps.mirror(image.crop((32, 0, 48, 32)))
        self.assertEqual(decode(sprites[0]).tobytes(), expected.tobytes())
        self.assertEqual((sprites[0]['x'], sprites[0]['y']), (3, 5))
        self.assertTrue(sprites[1]['missing'])


if __name__ == '__main__':
    unittest.main()
