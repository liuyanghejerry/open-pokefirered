#!/usr/bin/env python3
"""Restore native BG index-zero transparency without changing any RGB colors.

Sources: pret/pokefirered graphics/credits/{charizard,blastoise,venusaur,pikachu}_{1,2}.png
Use the paletted original PNGs; no RGB color-key heuristic is used.
"""
import argparse,json,hashlib
from pathlib import Path
from PIL import Image
NAMES=[p+'_'+str(n) for p in ('charizard','blastoise','venusaur','pikachu') for n in (1,2)]
def extract(source,assets,check=False):
 path=assets/'credits_scenes.bin';before=path.read_bytes();raw=bytearray(before);index=json.loads((assets/'credits_scenes.json').read_text());proof=[]
 for name in NAMES:
  png=source/(name+'.png');image=Image.open(png);entry=index[name];assert image.mode=='P';assert image.size==(entry['w'],entry['h']);rgb=image.convert('RGB').tobytes();start=entry['off']
  assert bytes(v for i,v in enumerate(raw[start:start+image.width*image.height*4]) if i%4!=3)==rgb
  pixels=image.tobytes();changed=0
  for i,p in enumerate(pixels):
   offset=start+i*4+3;alpha=0 if p==0 else 255
   if raw[offset]!=alpha:changed+=1
   raw[offset]=alpha
  proof.append(dict(name=name,source_sha256=hashlib.sha256(png.read_bytes()).hexdigest(),transparent_pixels=pixels.count(0),changed_alpha=changed))
 if check:assert bytes(raw)==before,'Native alpha is stale'
 elif bytes(raw)!=before:path.write_bytes(raw)
 return dict(source='https://github.com/pret/pokefirered/tree/master/graphics/credits',rgb_preserved=True,source_index_zero_transparent=True,images=proof)
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('--source-dir',type=Path,required=True);p.add_argument('--assets',type=Path,required=True);p.add_argument('--check',action='store_true');a=p.parse_args();print(json.dumps(extract(a.source_dir,a.assets,a.check),indent=2))
