#!/usr/bin/env python3
"""Extract all original map-preview records, matching source headers to retail ROM."""
import argparse
import hashlib
import json
import re
import struct
from pathlib import Path

ROM_SHA1 = '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'

def decode_lz77(rom, address):
    offset=address-0x08000000
    assert rom[offset]==0x10, f"native LZ77 header at {address:#x}"
    length=int.from_bytes(rom[offset+1:offset+4],"little")
    data=bytearray();cursor=offset+4
    while len(data)<length:
        flags=rom[cursor];cursor+=1
        for bit in range(7,-1,-1):
            if len(data)>=length:break
            if flags & (1<<bit):
                a,b=rom[cursor:cursor+2];cursor+=2
                count=(a>>4)+3;distance=((a&15)<<8|b)+1
                assert distance<=len(data)
                for _ in range(count):
                    if len(data)>=length:break
                    data.append(data[-distance])
            else:
                data.append(rom[cursor]);cursor+=1
    return bytes(data)


def export_graphics(rom, rows, directory, check):
    from PIL import Image
    import io
    directory.mkdir(parents=True,exist_ok=True)
    manifest={}
    for row in rows:
        tiles=decode_lz77(rom,row['tiles'])
        tilemap=decode_lz77(rom,row['tilemap'])
        offset=row['palette']-0x08000000;palette=rom[offset:offset+96]
        assert len(tiles)%32==0 and len(tilemap)==1280 and len(palette)==96
        colors=[]
        for value in struct.unpack('<48H',palette):
            components=[(value>>shift)&31 for shift in (0,5,10)]
            colors.append(tuple((v<<3)|(v>>2) for v in components)+(255,))
        image=Image.new('RGBA',(240,160))
        for y in range(160):
            for x in range(240):
                entry=struct.unpack_from('<H',tilemap,2*((y//8)*32+x//8))[0]
                index=entry&1023;bank=entry>>12
                assert bank in (13,14,15),f"native preview palette bank {bank}"
                px=7-x%8 if entry&1024 else x%8
                py=7-y%8 if entry&2048 else y%8
                byte=tiles[index*32+py*4+px//2]
                color=(byte>>4) if px%2 else (byte&15)
                image.putpixel((x,y),colors[(bank-13)*16+color])
        buffer=io.BytesIO();image.save(buffer,format='PNG');name=row['map_section']
        assets={name+'.4bpp':tiles,name+'.tilemap.bin':tilemap,name+'.gbapal':palette,name+'.png':buffer.getvalue()}
        for filename,data in assets.items():
            path=directory/filename
            if check:assert path.read_bytes()==data,filename
            else:path.write_bytes(data)
            manifest[filename]=hashlib.sha256(data).hexdigest()
    return manifest


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference',type=Path,required=True)
    parser.add_argument('--rom',type=Path,required=True)
    parser.add_argument('--output',type=Path)
    parser.add_argument('--report',type=Path,required=True)
    parser.add_argument('--check',action='store_true')
    parser.add_argument('--graphics-dir',type=Path)
    args=parser.parse_args()
    root=Path(__file__).resolve().parents[2]
    output=args.output or root/'assets/map_previews.json'
    source_path=args.reference/'src/map_preview_screen.c'
    source=source_path.read_text()
    body=source.split('sMapPreviewScreenData[MPS_COUNT] = {',1)[1].split('\n};',1)[0]
    declarations=re.findall(r'\.mapsec = (\w+),\s*\.type = (\w+),\s*\.flagId = (\w+)',body)
    assert len(declarations)==28, 'original MPS_COUNT'
    sections=json.loads((root/'assets/quest_log_map_sections.json').read_text())
    flags=json.loads((root/'assets/flags.json').read_text())['flags']
    rom=args.rom.read_bytes()
    assert hashlib.sha1(rom).hexdigest()==ROM_SHA1,'original BPRE ROM'
    kinds={'MPS_TYPE_CAVE':0,'MPS_TYPE_FOREST':1}
    headers=[struct.pack('<BBH',sections[section],kinds[kind],flags[flag])
             for section,kind,flag in declarations]
    matches=[]
    position=rom.find(headers[0])
    while position!=-1:
        if all(rom[position+i*16:position+i*16+4]==header
               for i,header in enumerate(headers)):
            matches.append(position)
        position=rom.find(headers[0],position+1)
    assert len(matches)==1, f'unique complete native table, found {matches}'
    offset=matches[0]
    rows=[]
    for i,(section,kind,flag) in enumerate(declarations):
        section_id,type_id,flag_id,tiles,tilemap,palette=struct.unpack_from('<BBHIII',rom,offset+i*16)
        assert all(0x08000000<=p<0x08000000+len(rom) for p in (tiles,tilemap,palette))
        rows.append(dict(map_section=section,section_id=section_id,type=type_id,
                         flag=flag,flag_id=flag_id,tiles=tiles,tilemap=tilemap,palette=palette))
    assert len({r['map_section'] for r in rows})==28
    if args.check:
        assert json.loads(output.read_text())==rows, 'embedded preview table differs from ROM'
    else:
        output.parent.mkdir(parents=True,exist_ok=True)
        output.write_text(json.dumps(rows,indent=2)+'\n')
    raw=rom[offset:offset+16*len(rows)]
    report=dict(rom_sha1=ROM_SHA1,table_address=hex(offset+0x08000000),records=len(rows),
                cave_records=sum(r['type']==0 for r in rows),forest_records=sum(r['type']==1 for r in rows),
                table_sha256=hashlib.sha256(raw).hexdigest(),source_sha256=hashlib.sha256(source_path.read_bytes()).hexdigest(),
                scope='All 28 native mapsec/type/flag headers match source, all graphics pointers read from retail ROM. Metadata and pointers only, not rendered preview/task timing equivalence.')
    if args.graphics_dir:
        report['graphics']=export_graphics(rom,rows,args.graphics_dir,args.check)
        report['graphics_scope']='Original LZ77 tiles/tilemaps and 48 BGR555 colors, native palette banks13-15, flips applied. PNG backgrounds only: map-name window and transition task not yet rendered.'
    args.report.parent.mkdir(parents=True,exist_ok=True)
    args.report.write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report))

if __name__=='__main__':main()
