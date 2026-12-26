#!/usr/bin/env python3
"""Extract all native object pic-table aliases and exact RGBA picture geometry.

Only writes the dedicated object_pictures assets; preserves existing NPC PNG
conversions. Source graphics can differ within one native table (player run).
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from PIL import Image
ROOT = Path(__file__).resolve().parent.parent

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('decomp',type=Path);parser.add_argument('--check',action='store_true')
    parser.add_argument('--verify-gbagfx',type=Path)
    args=parser.parse_args();source=args.decomp
    definitions=(source/'src/data/object_events/object_event_graphics.h').read_text(encoding='utf-8')
    paths=dict(re.findall(r'const u(?:16|32) (gObjectEventPic_\w+)\[\] = INCBIN_U(?:16|32)\("([^"]+)"\)',definitions))
    text=(source/'src/data/object_events/object_event_pic_tables.h').read_text(encoding='utf-8')
    text=re.sub(r'/\*.*?\*/|//[^\n]*','',text,flags=re.S)
    rules=(source/'spritesheet_rules.mk').read_text(encoding='utf-8')
    packing={}
    for suffix,mw,mh in re.findall(r'\$\(OBJEVENTGFXDIR\)/(\S+\.4bpp):[^\n]*\n\s*\$\(GFX\) \$< \$@ -mwidth (\d+) -mheight (\d+)',rules):
        packing['graphics/object_events/pics/'+suffix]=(int(mw),int(mh))
    tables={};pictures=[];keys={};bank=bytearray();images={};streams={};indices=[]

    for table,block in re.findall(r'static const struct SpriteFrameImage (\w+)\[\] = \{(.*?)\};',text,re.S):
        entries=[]
        for statement in block.splitlines():
            statement=statement.strip().rstrip(',')
            if not statement:continue
            match=re.fullmatch(r'overworld_frame\((\w+), (\d+), (\d+), (\d+)\)',statement)
            assert match,(table,statement)
            symbol=match[1];width,height,frame=[int(x) for x in match.groups()[1:]]
            width*=8;height*=8;key=(symbol,width,height,frame)
            if key not in keys:
                path=paths[symbol];png=source/Path(path).with_suffix('.png')
                if symbol not in images:
                    image=Image.open(png);assert image.mode=='P',(png,image.mode)
                    images[symbol]=image
                image=images[symbol]
                if symbol not in streams:
                    mw,mh=packing.get(path,(1,1))
                    assert image.width%(mw*8)==0 and image.height%(mh*8)==0,(png,mw,mh,image.size)
                    # gbagfx ConvertToTiles4Bpp: metatile-major, then tile rows.
                    pixels=image.tobytes();stream=[]
                    for my in range(0,image.height,mh*8):
                        for mx in range(0,image.width,mw*8):
                            for ty in range(mh):
                                for tx in range(mw):
                                    for py in range(8):
                                        pos=(my+ty*8+py)*image.width+mx+tx*8
                                        stream.extend(pixels[pos:pos+8])
                    assert all(value<16 for value in stream)
                    if args.verify_gbagfx:
                        with tempfile.TemporaryDirectory(prefix='object-pic-') as temp:
                            target=Path(temp)/'pic.4bpp'
                            subprocess.run([str(args.verify_gbagfx),str(png),str(target),
                                '-mwidth',str(mw),'-mheight',str(mh)],check=True)
                            decoded=[value for byte in target.read_bytes() for value in (byte&15,byte>>4)]
                            assert decoded==stream,(symbol,'native gbagfx tile bytes differ')
                    streams[symbol]=stream
                stream=streams[symbol];palette=image.getpalette();raw=bytearray()
                tile_w,tile_h=width//8,height//8
                start=frame*tile_w*tile_h*64
                assert start+width*height<=len(stream),(table,symbol,frame,len(stream))
                picture_indices=[]
                for y in range(height):
                    for x in range(width):
                        tile=(y//8)*tile_w+x//8
                        value=stream[start+tile*64+(y%8)*8+x%8]
                        picture_indices.append(value)
                        raw.extend((0,0,0,0) if value==0 else (*palette[value*3:value*3+3],255))
                assert len(raw)==width*height*4
                keys[key]=len(pictures)
                pictures.append(dict(source=path,frame=frame,width=width,height=height,offset=len(bank),size=len(raw)))
                bank.extend(raw);indices.append(picture_indices)
            entries.append(keys[key])
        assert entries;tables[table]=entries
    ids=json.loads((ROOT/'assets/object_graphics.json').read_text(encoding='utf-8'))
    info=(source/'src/data/object_events/object_event_graphics_info.h').read_text(encoding='utf-8')
    blocks=dict(re.findall(r'const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\};',info,re.S))
    pointers=(source/'src/data/object_events/object_event_graphics_info_pointers.h').read_text(encoding='utf-8')
    # PNG palettes are authoring previews. Native graphicsInfo chooses a
    # tagged palette, including a few shared picture tables with other colours.
    palette_paths=dict(re.findall(r'const u16 (gObjectEventPal_\w+)\[\] = INCBIN_U16\("([^"]+)"\)',definitions))
    movement=(source/'src/event_object_movement.c').read_text(encoding='utf-8')
    palette_symbols={tag:symbol for symbol,tag in re.findall(
        r'\{(gObjectEventPal_\w+),\s+(OBJ_EVENT_PAL_TAG_\w+)\}',movement)}
    variants={}
    bindings=[None]*152
    for token,pointer in re.findall(r'\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)',pointers):
        table=re.search(r'\.images\s*=\s*(\w+)',blocks[pointer])[1]
        assert table in tables and bindings[ids[token]] is None
        tag=re.search(r'\.paletteTag\s*=\s*(\w+)',blocks[pointer])[1]
        palette_path=Path(palette_paths[palette_symbols[tag]]).with_suffix('.pal')
        palette=[int(value) for line in (source/palette_path).read_text(encoding='utf-8').splitlines()[3:] for value in line.split()]
        assert len(palette)==48,(tag,palette_path)
        variant=(table,tag)
        if variant not in variants:
            mapped=[]
            for index in tables[table]:
                pic=pictures[index];raw=bytearray()
                for value in indices[index]:
                    raw.extend((0,0,0,0) if value==0 else (*palette[value*3:value*3+3],255))
                if raw == bank[pic['offset']:pic['offset']+pic['size']]:mapped.append(index)
                else:
                    mapped.append(len(pictures))
                    pictures.append(dict(pic,palette_source=palette_path.as_posix(),offset=len(bank)))
                    indices.append(indices[index]);bank.extend(raw)
            if mapped==tables[table]:variants[variant]=table
            else:
                variant_table=table+'__'+tag
                tables[variant_table]=mapped;variants[variant]=variant_table
        bindings[ids[token]]=variants[variant]
    assert all(bindings)
    result=dict(pictures=pictures,tables=tables,graphics=bindings)
    encoded=json.dumps(result,sort_keys=True,indent=2)+'\n'
    base=ROOT/'assets/object_pictures'
    if args.check:
        assert (base.with_suffix('.json')).read_text()==encoded,'native picture mapping differs'
        assert (base.with_suffix('.bin')).read_bytes()==bank,'native picture pixels differ'
    else:
        base.with_suffix('.json').write_text(encoded);base.with_suffix('.bin').write_bytes(bank)
    print(f'{len(pictures)} unique pictures, {len(tables)} tables, 152 graphics, {len(bank)} RGBA bytes verified')
if __name__=='__main__':main()
