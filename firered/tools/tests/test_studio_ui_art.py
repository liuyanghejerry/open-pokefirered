import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_assets as assets,studio_ui_art as art,studio_content_tools as content

class UiArtTests(unittest.TestCase):
 def test_battle_element_ranges_match_generated_runtime_metadata(self):
  import re
  generated=(studio.ROOT/'crates/firered-data/src/battle_gen.rs').read_text().split('pub static BATTLE_IFACE_ELEMENTS:')[1].split('];',1)[0]
  expected={name:(int(offset),int(count)) for name,count,offset in re.findall(r'name: "([^\"]+)",\s+tiles: (\d+),\s+offset: (\d+)',generated)}
  self.assertEqual(art.ELEMENTS,expected)
 def test_lossless_native_frames(self):
  for slot,(path,w,h,n) in art.SLOTS.items():
   with self.subTest(slot=slot):
    b=art.create(studio,'ui_test',{'slot':slot});s=b['sprites'][0]
    self.assertEqual((s['width'],s['height'],len(s['frames'])),(w,h,n))
    colors=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
    cols=1
    restored=bytearray(w*h*n*4)
    for f,frame in enumerate(s['frames']):
     for y in range(h):
      for x in range(w):
       dst=(((f//cols)*h+y)*w*cols+(f%cols)*w+x)*4
       restored[dst:dst+4]=colors[frame[y*w+x]]
    raw=bytearray(art.native(studio,slot))
    for i in range(0,len(raw),4):
     if not raw[i+3]:raw[i:i+3]=bytes(3)
    for i in range(0,len(restored),4):
     if not restored[i+3]:restored[i:i+3]=bytes(3)
    self.assertEqual(restored,raw)
 def test_field_indices_and_duplicate_palette_roles_are_not_quantized(self):
  for slot,(path,pal,offset,w,h,n) in art.FIELDS.items():
   with self.subTest(slot=slot):
    b=art.create(studio,'field_test',{'slot':slot});pixels=[i for f in b['sprites'][0]['frames'] for i in f]
    packed=bytes((pixels[i]<<4)|pixels[i+1] for i in range(0,len(pixels),2))
    original=(studio.ROOT/'assets/field_effects'/path).read_bytes()[offset:offset+w*h*n//2]
    self.assertEqual(packed,original)
    self.assertEqual(b''.join(bytes.fromhex(c[1:]) for c in b['palette']),(studio.ROOT/'assets/field_effects'/pal).read_bytes())
 def test_hatch_frames_preserve_native_tile_order_and_palette(self):
  for slot,(path,w,h,n) in art.HATCH.items():
   b=art.create(studio,'hatch_test',{'slot':slot});frames=b['sprites'][0]['frames']
   restored=bytes(frames[f][(ty*8+y)*w+tx*8+x] for f in range(n) for ty in range(h//8) for tx in range(w//8) for y in range(8) for x in range(8))
   self.assertEqual(restored,(studio.ROOT/'assets/hatch'/path).read_bytes())
   colors=(studio.ROOT/'assets/hatch/egg_pal.bin').read_bytes()
   self.assertEqual(b''.join(bytes.fromhex(c[1:]) for c in b['palette']),b''.join(colors[i:i+3] for i in range(0,64,4)))
 def test_ferry_frames_preserve_tiles_and_palette(self):
  for slot,(path,w,h,n) in art.FERRY.items():
   b=art.create(studio,'ferry_test',{'slot':slot});frames=b['sprites'][0]['frames']
   raw=bytes(f[(ty*8+y)*w+tx*8+x] for f in frames for ty in range(h//8) for tx in range(w//8) for y in range(8) for x in range(8))
   self.assertEqual(raw,(studio.ROOT/'assets/seagallop'/path).read_bytes())
 def test_proposal_binding_and_frame_guards(self):
  for slot in art.SLOTS:
   def op(tool,**args):return dict(tool=tool,target='ui_test',args_json=json.dumps(args))
   ops=[op('assets.copy-ui-icons',slot=slot),op('assets.bind-ui-icons',slot=slot,sprite=slot)]
   b=content.preview({'operations':ops})['drafts'][0]['value']
   self.assertEqual(b['ui_icons'],{slot:slot})
   with self.assertRaises(ValueError):
    content.preview({'operations':ops+[op('assets.remove-item',kind='sprites',id=slot)]})
   bad=copy.deepcopy(b);bad['sprites'][0]['frames'].append(bad['sprites'][0]['frames'][0])
   with self.assertRaises(ValueError):assets.validate(bad)
   result=content.preview({'operations':ops+[op('assets.bind-ui-icons',slot=slot,sprite=None),op('assets.remove-item',kind='sprites',id=slot)]})
   self.assertEqual(result['drafts'][0]['value']['sprites'],[])
 def test_duplicate_owner_and_atomic_migration(self):
  a=art.create(studio,'a',{'slot':'caught'});a['ui_icons']={'caught':'caught'}
  with tempfile.TemporaryDirectory() as tmp,patch.object(studio,'ROOT',Path(tmp)):
   assets.save(studio.ROOT,a,'new');b=copy.deepcopy(a);b['id']='b'
   with self.assertRaises(ValueError):assets.save(studio.ROOT,b,'new')
   cleared=copy.deepcopy(a);cleared['ui_icons']={}
   drafts=[dict(table='assets',id='b',value=b,revision='new'),dict(table='assets',id='a',value=cleared,revision=assets.revision(a))]
   before=assets.path(studio.ROOT).read_bytes();save=assets.save
   def fail(root,b,*args,**kwargs):
    if b['id']=='a':raise OSError('late failure')
    return save(root,b,*args,**kwargs)
   with patch.object(assets,'save',side_effect=fail):
    with self.assertRaises(OSError):content.save_batch(drafts)
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   content.save_batch(drafts)
   self.assertEqual(assets.read(studio.ROOT,'b')['value']['ui_icons'],{'caught':'caught'})
if __name__=='__main__':unittest.main()
