import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
from PIL import Image
import firered_studio as studio,studio_screen_art as art,studio_battle_art,studio_image_prefab,studio_credits_scenes as scenes

class LayoutTests(unittest.TestCase):
 def config(self):
  return dict(page_frames=150,copyright_frames=224,scroll_speed=1,scenes=[dict(sprite='none',ground='grass',halo=False,pages=1,x=120,y=24,frame_ticks=8)])
 def test_native_circle_and_copy_have_logical_dimensions_and_transparent_hole(self):
  native=art.native(studio,'credits_circle');self.assertEqual(native.size,(160,160));self.assertEqual(native.getpixel((0,0))[3],0);self.assertEqual(native.getpixel((80,80))[3],0);self.assertEqual(native.getpixel((80,0)),(255,255,255,255))
  bundle=art.create(studio,'ring',dict(slot='credits_circle'));self.assertEqual(bundle['source_resource']['viewport'],[160,160]);image=Image.new('RGBA',(160,160))
  for layer in bundle['source_resource']['prefab_layers']:image.alpha_composite(studio_battle_art.render(bundle,layer))
  self.assertEqual(image.tobytes(),native.tobytes())
 def test_ground_all_eight_frames_anchor_speed_wrap_and_empty_background(self):
  sheet=Image.new('RGBA',(64,256));colors=[]
  for frame in range(8):
   color=(32+frame*24,72,104,255);colors.append(color);sheet.paste(color,(0,frame*32,64,(frame+1)*32))
  pack=studio_image_prefab.create_layered(sheet,'ground','Ground','screen_layer',{});pack['screen_layers']={'credits_ground_grass':[p['id'] for p in pack['prefabs']]};value=self.config()
  with patch('studio_assets.library',return_value=dict(tilesets=[pack])):
   for frame in range(8):
    expected=Image.new('RGBA',(240,160),(0,0,0,255));expected.paste(colors[frame],(88,78,152,110));self.assertEqual(scenes.frame(studio,value,0,frame*8).tobytes(),expected.tobytes())
   self.assertEqual(scenes.frame(studio,value,0,0).tobytes(),scenes.frame(studio,value,0,64).tobytes());value['scroll_speed']=0;self.assertEqual(scenes.frame(studio,value,0,0).tobytes(),scenes.frame(studio,value,0,256).tobytes())
 def test_legacy_atlas_composition_and_new_canvas_priority(self):
  legacy=art.create(studio,'legacy',dict(slot='credits_scene_white_circle'));legacy['screen_layers']={'credits_scene_white_circle':legacy['source_resource']['prefab_layers']};new=art.create(studio,'logical',dict(slot='credits_circle'));new['screen_layers']={'credits_circle':new['source_resource']['prefab_layers']}
  value=self.config();value['scenes'][0].update(ground='none',halo=True)
  atlas=art.native(studio,'credits_scene_white_circle');layout=(studio.ROOT/'assets/credits_circle_map.bin').read_bytes();expected=Image.new('RGBA',(240,160),(0,0,0,255))
  for row in range(20):
   for col in range(20):
    tile=layout[(row+6)*32+col+6];sx=tile%8*8;sy=tile//8*8;expected.alpha_composite(atlas.crop((sx,sy,sx+8,sy+8)),(40+col*8,row*8))
  with patch('studio_assets.library',return_value=dict(tilesets=[legacy])):self.assertEqual(scenes.frame(studio,value,0,0).tobytes(),expected.tobytes())
  # An edited new canvas takes precedence over a still-bound legacy atlas.
  ink=next(i for i,c in enumerate(new['palette']) if i and c=='#ffffff');new['palette'][ink]='#2468ac';image=Image.new('RGBA',(160,160))
  for layer in new['screen_layers']['credits_circle']:image.alpha_composite(studio_battle_art.render(new,layer))
  expected=Image.new('RGBA',(240,160),(0,0,0,255));expected.alpha_composite(image,(40,0))
  with patch('studio_assets.library',return_value=dict(tilesets=[legacy,new])):self.assertEqual(scenes.frame(studio,value,0,0).tobytes(),expected.tobytes())
if __name__=='__main__':unittest.main()
