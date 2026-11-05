#!/usr/bin/env python3
"""Preserve original PSA indexed art, palettes, native strings and mon attributes."""
from pathlib import Path
import argparse, hashlib, json, re, struct, subprocess
from PIL import Image
COMMIT='037335f4c725d7c9aecdac87066f2002b4bd7e14'
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/tm_learning_native');a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
 inputs={}
 def read(path):
  b=(r/path).read_bytes();inputs[path]=hashlib.sha256(b).hexdigest();return b
 def palette(values):return b''.join(struct.pack('<H',(values[i]>>3)|((values[i+1]>>3)<<5)|((values[i+2]>>3)<<10)) for i in range(0,48,3))
 for name in ['bg','star','outward_spiral_dots']:
  path='graphics/pokemon_special_anim/'+name+'.png';read(path);im=Image.open(r/path);assert im.mode=='P';(o/(name+'.idx')).write_bytes(im.tobytes());(o/(name+'.pal')).write_bytes(palette(im.getpalette()[:48]))
 raw=read('graphics/pokemon_special_anim/bg_tm_hm.pal').decode();cols=[int(x) for line in raw.splitlines()[3:] for x in line.split()];(o/'bg_tm_hm.pal').write_bytes(palette(cols))
 (o/'bg.map').write_bytes(read('graphics/pokemon_special_anim/bg.bin'))
 cmap=read('charmap.txt').decode();chars={m[1]:int(m[2],16) for m in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2})\b",cmap,re.M)}
 src=read('src/strings.c').decode();names=['Counting_1','Counting_2And','Poof','MonForgotMove','And','MachineSet','MonLearnedTMHM']
 for name in names:
  raw=re.search(r'gText_'+name+r'\[\] = _\("(.*?)"\);',src).group(1);b=bytearray();i=0
  while i<len(raw):
   if raw.startswith('{DYNAMIC ',i):end=raw.index('}',i);b.extend([247,int(raw[i+9:end],0)]);i=end+1
   elif raw[i]=='\\':b.append({'n':254,'p':251}[raw[i+1]]);i+=2
   else:b.append(chars[raw[i]]);i+=1
  b.append(255);(o/(name+'.bin')).write_bytes(b)
 src=read('src/menu2.c').decode();attrs={m[1]:[int(n.strip()) for n in m[2].split(',')] for m in re.finditer(r'\[SPECIES_(\w+)\s*-\s*1\]\s*=\s*\{([0-9, ]+)\}',src)}
 assert attrs['CHARMELEON']==[13,17,48,15,34]
 (o/'mon_attributes.json').write_text(json.dumps(attrs,sort_keys=True,separators=(',',':'))+'\n')
 (o/'manifest.json').write_text(json.dumps({'upstream_commit':COMMIT,'input_sha256':inputs,'output_sha256':{f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(o.iterdir()) if f.is_file() and f.name!='manifest.json'},'scope':'Original indexed pixels and JASC/PNG RGB555 palettes, native strings, PSA mon coordinate table; no scene timing claim'},indent=2)+'\n')
 print('Extracted original TM teaching scene assets:',len(attrs),'species/form records')
if __name__=='__main__':main()
