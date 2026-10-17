#!/usr/bin/env python3
"""Retail BPRE cave transition inputs, cross-checked against primary graphics."""
import argparse
import hashlib
import importlib.util
import json
import struct
from pathlib import Path
from PIL import Image

ROM_SHA1='41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
ADDRESSES={'tiles.4bpp':138369604,'tilemap.bin':138369124,'tiles.gbapal':138369092}

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('--rom',type=Path,required=True)
    ap.add_argument('--reference',type=Path,required=True)
    ap.add_argument('--output',type=Path,required=True)
    ap.add_argument('--report',type=Path,required=True)
    ap.add_argument('--check',action='store_true')
    args=ap.parse_args()
    rom=args.rom.read_bytes()
    assert hashlib.sha1(rom).hexdigest()==ROM_SHA1
    spec=importlib.util.spec_from_file_location('preview_decoder',Path(__file__).with_name('extract_map_previews.py'))
    decoder=importlib.util.module_from_spec(spec);spec.loader.exec_module(decoder)
    ref=args.reference/'graphics/cave_transition'
    im=Image.open(ref/'tiles.png');assert im.mode=='P' and im.size==(32,64)
    tiles=bytearray()
    for ty in range(8):
        for tx in range(4):
            for y in range(8):
                for x in range(0,8,2):
                    a=im.getpixel((tx*8+x,ty*8+y));b=im.getpixel((tx*8+x+1,ty*8+y))
                    assert a<16 and b<16
                    tiles.append(a|(b<<4))
    raw={'tiles.4bpp':decoder.decode_lz77(rom,ADDRESSES['tiles.4bpp']),
         'tilemap.bin':decoder.decode_lz77(rom,ADDRESSES['tilemap.bin'])}
    assert raw['tiles.4bpp']==tiles and raw['tilemap.bin']==(ref/'tilemap.bin').read_bytes()
    palette=im.getpalette()[:48]
    expected=struct.pack('<16H',*[sum((palette[i+c]>>3)<<shift for c,shift in enumerate([0,5,10])) for i in range(0,48,3)])
    offset=ADDRESSES['tiles.gbapal']-0x08000000
    raw['tiles.gbapal']=rom[offset:offset+32];assert raw['tiles.gbapal']==expected
    for name in ['white','black']:
        colors=[tuple(map(int,line.split())) for line in (ref/(name+'.pal')).read_text().splitlines()[3:]]
        assert len(colors)==16
        raw[name+'.gbapal']=struct.pack('<16H',*[sum((rgb[c]>>3)<<shift for c,shift in enumerate([0,5,10])) for rgb in colors])
    args.output.mkdir(parents=True,exist_ok=True)
    for name,data in raw.items():
        dest=args.output/name
        if args.check:assert dest.read_bytes()==data,name
        else:dest.write_bytes(data)
    args.report.parent.mkdir(parents=True,exist_ok=True)
    args.report.write_text(json.dumps({'status':'checked' if args.check else 'extracted','rom_sha1':ROM_SHA1,
        'addresses':ADDRESSES,'assets':{n:{'bytes':len(d),'sha256':hashlib.sha256(d).hexdigest()} for n,d in raw.items()}},indent=2)+'\n')
if __name__=='__main__':main()
