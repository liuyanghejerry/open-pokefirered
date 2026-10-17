#!/usr/bin/env python3
"""Additional native Teachy demonstration bag frames/bitmap inputs, ROM proven."""
import argparse,hashlib,importlib.util,json,struct,sys
from pathlib import Path
from PIL import Image
sys.dont_write_bytecode=True
p=argparse.ArgumentParser();p.add_argument('--ref',type=Path,required=True);p.add_argument('--rom',type=Path,required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args()
s=importlib.util.spec_from_file_location('teachy_extract',Path(__file__).with_name('extract_teachy_tv_native.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
rom=a.rom.read_bytes();entries=[];a.out.mkdir(parents=True,exist_ok=True)
def put(name,raw,source):
 row={'name':name,'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest(),'source':source,**m.locate(rom,raw)}
 (a.out/name).write_bytes(raw);entries.append(row)
for i in range(1,11):
 path=a.ref/f'graphics/text_window/type{i}.png';im=Image.open(path);colors=im.getpalette()
 put(f'userframe_{i-1}.4bpp',m.png4(path),str(path.relative_to(a.ref)))
 raw=b''.join(struct.pack('<H',sum((colors[j*3+k]//8)<<(5*k)for k in range(3)))for j in range(16))
 put(f'userframe_{i-1}.gbapal',raw,str(path.relative_to(a.ref)))
for name,rel in [('standard_frame.4bpp','graphics/text_window/std.png'),('select_button.4bpp','graphics/interface/select_button.png')]:put(name,m.png4(a.ref/rel),rel)
put('standard_frame.gbapal',m.pal(a.ref/'graphics/text_window/stdpal_3.pal'),'graphics/text_window/stdpal_3.pal')
data={'rom_sha256':hashlib.sha256(rom).hexdigest(),'entries':entries}
(a.out/'bag_manifest.json').write_text(json.dumps(data,indent=2)+'\n');print(json.dumps({'assets':len(entries),'sha256':hashlib.sha256((a.out/'bag_manifest.json').read_bytes()).hexdigest()}))
