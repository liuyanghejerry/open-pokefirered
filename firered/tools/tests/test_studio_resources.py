"""Check preview decoding against runtime asset layout, including transparency."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import io
import unittest
from pathlib import Path
from PIL import Image, ImageOps
import studio_resources as resources

ROOT = Path(__file__).resolve().parents[2]


def decode(card):
    return Image.open(io.BytesIO(base64.b64decode(card['image'].split(',', 1)[1])))


class ResourcesTest(unittest.TestCase):
    def test_native_large_objects_use_shared_dimensions(self):
        import json
        sizes=json.loads((ROOT/'assets/object_graphics_sizes.json').read_text())
        index=json.loads((ROOT/'assets/sprites/npc_index.json').read_text())
        for name in ['meteorite','deoxys_n','deoxys_a','deoxys_d','snorlax']:
            with self.subTest(name=name):
                w,h=sizes[name]
                npc=resources.npc_sprites(ROOT,{'objects':[dict(x=3,y=5,graphics_id='OBJ_EVENT_GFX_'+name.upper(),movement_type='MOVEMENT_TYPE_FACE_DOWN')]})[0]
                self.assertNotIn('missing',npc)
                self.assertEqual(decode(npc).size,(w,h))
                sheet=resources.rgba(ROOT,'sprites/'+name+'.bin',index[name]['width'],index[name]['height'])
                self.assertEqual(decode(npc).tobytes(),sheet.crop((0,0,w,h)).tobytes())

    def test_biker_uses_complete_wide_frame(self):
        sheet=resources.rgba(ROOT,'sprites/biker.bin',320,32)
        for direction,frame in [('DOWN',0),('UP',1),('LEFT',2),('RIGHT',2)]:
            npc=resources.npc_sprites(ROOT,{'objects':[dict(x=3,y=5,graphics_id='OBJ_EVENT_GFX_BIKER',movement_type='MOVEMENT_TYPE_FACE_'+direction)]})[0]
            expected=sheet.crop((frame*32,0,(frame+1)*32,32))
            if direction=='RIGHT':expected=ImageOps.mirror(expected)
            self.assertEqual(decode(npc).size,(32,32))
            self.assertEqual(decode(npc).tobytes(),expected.tobytes())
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

    def test_walking_previews_match_native_initial_facings(self):
        raw=(ROOT/'assets/sprites/woman_1.bin').read_bytes();sheet=Image.frombytes('RGBA',(len(raw)//128,32),raw)
        for family in ('WALK','WANDER'):
            for suffix,direction in [('UP_AND_DOWN','UP'),('DOWN_AND_UP','DOWN'),('LEFT_AND_RIGHT','LEFT'),('RIGHT_AND_LEFT','RIGHT')]:
                event=dict(x=0,y=0,graphics_id='OBJ_EVENT_GFX_WOMAN_1',movement_type='MOVEMENT_TYPE_'+family+'_'+suffix,flag='0')
                card=resources.npc_sprites(ROOT,dict(objects=[event]))[0]
                frame=1 if direction=='UP' else 2 if direction in ('LEFT','RIGHT') else 0
                expected=sheet.crop((frame*16,0,frame*16+16,32))
                if direction=='RIGHT':expected=ImageOps.mirror(expected)
                self.assertEqual(decode(card).tobytes(),expected.tobytes(),event['movement_type'])
                self.assertFalse(card['conditional'])
        for flag,conditional in [(None,False),(0,False),('',False),('FLAG_CUSTOM_HIDDEN',True)]:
            event['flag']=flag
            self.assertEqual(resources.npc_sprites(ROOT,dict(objects=[event]))[0]['conditional'],conditional)

    def test_every_exposed_route_exists_in_engine_and_previews_first_direction(self):
        import studio_npcs
        source=(ROOT/'crates/firered-app/src/game/npc_state.rs').read_text()
        routes=[m for m in studio_npcs.MOVEMENTS if m.startswith('MOVEMENT_TYPE_WALK_SEQUENCE_')]
        self.assertEqual(len(routes),24)
        for route in routes:
            self.assertIn('"'+route+'"',source)
            direction=route.removeprefix('MOVEMENT_TYPE_WALK_SEQUENCE_').split('_')[0]
            events=lambda movement:dict(objects=[dict(x=0,y=0,graphics_id='OBJ_EVENT_GFX_WOMAN_1',movement_type=movement)])
            actual=resources.npc_sprites(ROOT,events(route))[0]
            expected=resources.npc_sprites(ROOT,events('MOVEMENT_TYPE_FACE_'+direction))[0]
            self.assertEqual(decode(actual).tobytes(),decode(expected).tobytes(),route)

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
