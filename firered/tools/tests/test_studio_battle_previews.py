import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,io,json,unittest
from PIL import Image
import firered_studio as studio
import studio_battle_previews as previews
class BattlePreviewTests(unittest.TestCase):
 def test_every_terrain_uses_runtime_scroll_zero_crop(self):
  cards=previews.resources(studio.ROOT)['battle_terrains']
  index=json.loads((studio.ROOT/'assets/battle_terrain/index.json').read_text())['terrains'];self.assertEqual(set(cards),set(index))
  for name,row in index.items():
   with self.subTest(name=name):
    image=Image.open(io.BytesIO(base64.b64decode(cards[name]['image'].split(',')[1]))).convert('RGBA')
    raw=Image.frombytes('RGBA',(row['width'],row['height']),(studio.ROOT/'assets/battle_terrain'/row['file']).read_bytes())
    x=(row['width']-240)//2;y=(row['height']-160)//2
    self.assertEqual(image.size,(240,160));self.assertEqual(image.tobytes(),raw.crop((x,y,x+240,y+160)).tobytes())
 def test_map_settings_supplies_terrain_resources(self):
  row=studio.read_record('map-settings','PalletTown')
  self.assertIn('gym',row['resources']['battle_terrains'])
  studio.validate_record_value('map-settings',row['value'],row['value'])
  import studio_content_tools
  compact=studio_content_tools.read_target('map-settings','PalletTown')['resources']['battle_terrains']
  self.assertIn('gym',compact);self.assertNotIn('image',compact['gym'])
if __name__=='__main__':unittest.main()
