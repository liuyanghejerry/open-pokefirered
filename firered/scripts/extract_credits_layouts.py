#!/usr/bin/env python3
"""Compose the affine circle map; verify the native eight ground frames.
Sources: pret/pokefirered graphics/credits and src/credits.c.
"""
import argparse,hashlib,json
from pathlib import Path
from PIL import Image

def extract(source,assets,check=False):
 atlas=Image.open(source/'white_circle.png');assert atlas.mode=='P' and atlas.size==(64,128)
 layout=(source/'white_circle.bin').read_bytes();assert len(layout)==1024 and max(layout)<128
 palette=atlas.getpalette();raw=bytearray()
 # Native affine background: 32x32 one-byte tile IDs, 8bpp tiles.
 # The visible ring occupies [48,208) on each axis of the 256x256 plane.
 for y in range(48,208):
  for x in range(48,208):
   tile=layout[y//8*32+x//8];index=atlas.getpixel((tile%8*8+x%8,tile//8*8+y%8));raw+=bytes(palette[index*3:index*3+3]+[255 if index else 0])
 for name in ['city','dirt','grass']:
  image=Image.open(source/f'ground_{name}.png');assert image.mode=='P' and image.size==(64,256)
  existing=(assets/f'credits_ground_{name}.bin').read_bytes();rgba=bytearray();pal=image.getpalette()
  for i in image.tobytes():rgba+=bytes(pal[i*3:i*3+3]+[255 if i else 0])
  assert bytes(rgba)==existing,f'Ground pixels/frame order do not match original: {name}'
 for name,data in [('credits_circle.bin',raw),('credits_circle_map.bin',layout)]:
  p=assets/name
  if check:assert p.read_bytes()==data,name
  else:p.write_bytes(data)
 return dict(source='https://github.com/pret/pokefirered/blob/master/src/credits.c',affine_map=dict(width=32,height=32,entry_bytes=1),logical_circle=dict(width=160,height=160,crop=[48,48,208,208]),ground=dict(frame_width=64,frame_height=32,frames=8,native_frame_ticks=8,character_center_to_ground_center_y=38),source_sha256={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in source.iterdir() if f.suffix in ('.png','.bin','.c')})
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('--source-dir',type=Path,required=True);p.add_argument('--assets',type=Path,required=True);p.add_argument('--check',action='store_true');a=p.parse_args();print(json.dumps(extract(a.source_dir,a.assets,a.check),indent=2))
