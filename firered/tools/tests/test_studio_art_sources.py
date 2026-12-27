import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,hashlib,io,json,unittest
from PIL import Image
import firered_studio as studio
import studio_art_sources as sources
import studio_content_tools as content

def image(row):return Image.open(io.BytesIO(base64.b64decode(row['image'].split(',',1)[1]))).convert('RGBA')
def canonical(raw):return b''.join(raw[i:i+4] if raw[i+3] else bytes(4) for i in range(0,len(raw),4))
class ArtSourcesTests(unittest.TestCase):
 def test_every_advertised_copy_is_a_valid_readonly_proposal(self):
  path=studio.ROOT/'assets/editor/tilesets.json';before=path.read_bytes();rows=sources.catalog(studio.ROOT)
  self.assertEqual(len({r['id'] for r in rows}),len(rows));self.assertEqual({r['family'] for r in rows},set(sources.FAMILIES))
  for index,row in enumerate(rows):
   with self.subTest(id=row['id']):
    self.assertIn(row['copy']['tool'],content.TOOLS)
    p=content.preview({'operations':[dict(tool=row['copy']['tool'],target='catalog_test_'+str(index),args_json=json.dumps(row['copy']['args']))]})
    self.assertEqual(p['drafts'][0]['table'],'assets');self.assertEqual(p['drafts'][0]['revision'],'new')
  self.assertEqual(path.read_bytes(),before)
 def test_all_previews_decode_and_do_not_change_pixel_library(self):
  path=studio.ROOT/'assets/editor/tilesets.json';before=path.read_bytes()
  for row in sources.catalog(studio.ROOT):
   with self.subTest(id=row['id']):
    preview=sources.preview(studio.ROOT,row['family'],row['slot']);png=image(preview)
    self.assertEqual(png.size,(preview['preview_width'],preview['preview_height']));self.assertTrue(any(p[3] for p in png.getdata()))
  self.assertEqual(path.read_bytes(),before)
 def test_native_screen_pixels_and_icon_frame_order(self):
  import studio_screen_art,studio_ui_art
  for slot,(path,w,h) in studio_screen_art.SLOTS.items():
   raw=(studio.ROOT/'assets'/path).read_bytes()
   if slot in studio_screen_art.CREDITS:
    e=studio_screen_art.CREDITS[slot]
    if 'map' in e:
     atlas=Image.frombytes('RGBA',(e['source_w'],e['source_h']),raw);layout=(studio.ROOT/'assets'/e['map']).read_bytes();expected_image=Image.new('RGBA',(w,h))
     for ty in range(h//8):
      for tx in range(w//8):
       k=(ty*32+tx)*2;v=int.from_bytes(layout[k:k+2],'little');tile=v&1023;sx=tile%(e['source_w']//8)*8;sy=tile//(e['source_w']//8)*8;piece=atlas.crop((sx,sy,sx+8,sy+8))
       if v&1024:piece=piece.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
       if v&2048:piece=piece.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
       expected_image.paste(piece,(tx*8,ty*8))
    else:expected_image=Image.frombytes('RGBA',(e['w'],e['h']),raw[e['off']:e['off']+e['w']*e['h']*4])
    padded=Image.new('RGBA',(w,h));padded.paste(expected_image,(0,0));raw=padded.tobytes()
   if slot in studio_screen_art.MOVE_BACKGROUNDS:
    entry=studio_screen_art.MOVE_BACKGROUNDS[slot];raw=raw[entry['offset']:entry['offset']+entry['len']]
   self.assertEqual(image(sources.preview(studio.ROOT,'screen',slot)).tobytes(),canonical(raw))
  for slot,(path,w,h,n) in studio_ui_art.SLOTS.items():
   raw=studio_ui_art.native(studio,slot);preview=image(sources.preview(studio.ROOT,'icons',slot));cols=min(4,n)
   for f in range(n):self.assertEqual(preview.crop((f%cols*w,f//cols*h,f%cols*w+w,f//cols*h+h)).tobytes(),canonical(raw[f*w*h*4:(f+1)*w*h*4]))
 def test_tile_preview_keeps_opaque_zero_where_native_requires_it(self):
  for slot,alpha in [('party',255),('learn_move',255),('battle_healthbox_colors',255),('battle_message_colors',255),('summary',0)]:
   import studio_ui_tiles
   raw,_=studio_ui_tiles.native_bank(studio,slot);i=raw.index(0);tile,pixel=divmod(i,64);x,y=tile%16*8+pixel%8,tile//16*8+pixel//8
   self.assertEqual(image(sources.preview(studio.ROOT,'tiles',slot)).getpixel((x,y))[3],alpha)
 def test_unknown_sources_cannot_be_interpreted_as_paths(self):
  for family,slot in [('screen','../../pokedex.json'),('missing','bag_bg'),([], 'bag_bg'),(None,'bag_bg')]:
   with self.subTest(family=family),self.assertRaises(ValueError):sources.preview(studio.ROOT,family,slot)
if __name__=='__main__':unittest.main()
