#!/usr/bin/env python3
"""Production Mail assets from retail ROM/source; never reads oracle pixels."""
import hashlib
import json
from pathlib import Path
import subprocess

ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'firered/assets/mail_native'
ROM=ROOT/'assets/Pokemon - Fire Red.GBA'
STAGE=ROOT/'assets/recreation-mailbox'
SOURCE=Path('/tmp/open-pokefirered-audit-reference')
def sha(data):return hashlib.sha256(data).hexdigest()
def decompress(data,start):
    assert data[start]==0x10;size=int.from_bytes(data[start+1:start+4],'little');pos=start+4;out=bytearray()
    while len(out)<size:
        flag=data[pos];pos+=1
        for bit in range(7,-1,-1):
            if len(out)>=size:break
            if flag&(1<<bit):
                a,b=data[pos:pos+2];pos+=2;count=(a>>4)+3;distance=((a&15)<<8|b)+1;assert distance<=len(out)
                for _ in range(count):
                    if len(out)<size:out.append(out[-distance])
            else:out.append(data[pos]);pos+=1
    return bytes(out)
def main():
    OUT.mkdir(exist_ok=True);rom=ROM.read_bytes();assert sha(rom)=='3d0c79f1627022e18765766f6cb5ea067f6b5bf7dca115552189ad65a5c3a8ac'
    native=STAGE/'reference/native-graphics-002/manifest.json';assert sha(native.read_bytes())=='9afc63b928d7bccfd7ba0420662c9b59e01d03c38cbf1edbd31825a3545d698d';m=json.loads(native.read_text());entries=[]
    assert sha(rom[m['original_pointer_table_offset']:m['original_pointer_table_offset']+12*20])==m['original_pointer_table_sha256']
    def write(name,raw,origin):
        p=OUT/name;p.write_bytes(raw);entries.append({'name':name,'bytes':len(raw),'sha256':sha(raw),'origin':origin})
    for e in m['entries']:
        raw=decompress(rom,e['rom_offset'])if e['encoding']=='lz10'else rom[e['rom_offset']:e['rom_offset']+e['bytes']]
        assert len(raw)==e['bytes']and sha(raw)==e['sha256'];write(e['name'],raw,{'kind':'retail_rom','rom_offset':e['rom_offset'],'rom_pointer':e['rom_pointer'],'encoding':e['encoding']})
    font=STAGE/'reference/mail-fonts-002/receipt.json';assert sha(font.read_bytes())=='c017fd156cd62c46fc3bb747adb4cce36baa6ae3a331966b4dd59d159e943c00';f=json.loads(font.read_text())
    for e,name in[(f['fonts'][0],'latin-normal.2bpp'),(f['fonts'][1],'japanese-tall.2bpp'),(f['latin_widths'],'normal-copy1-latin.widths')]:
        matches=e['byte_identical_rom_offsets'];raw=rom[matches[0]:matches[0]+e['bytes']];assert sha(raw)==e['sha256'];assert all(rom[p:p+e['bytes']]==raw for p in matches)
        write(name,raw,{'kind':'retail_rom','byte_identical_rom_offsets':matches,'no_unique_address_claim':True})
    source=SOURCE/'graphics/text_window/stdpal_0.pal';target=OUT/'stdpal-0.gbapal';command=[str(SOURCE/'tools/gbagfx/gbagfx'),str(source),str(target)];p=subprocess.run(command,capture_output=True);assert p.returncode==0,p.stderr
    raw=target.read_bytes();assert len(raw)==32;offsets=[];at=rom.find(raw)
    while at>=0:offsets.append(at);at=rom.find(raw,at+1)
    assert offsets;write(target.name,raw,{'kind':'original_source_gbagfx','source':str(source),'source_sha256':sha(source.read_bytes()),'command':command,'actual_exit_code':p.returncode,'byte_identical_rom_offsets':offsets})
    manifest={'status':'production_mail_assets_extracted_from_original_rom_and_source','rom_sha256':sha(rom),'producer_sha256':sha(Path(__file__).read_bytes()),'pointer_table_sha256':m['original_pointer_table_sha256'],'native_graphics_reference_sha256':sha(native.read_bytes()),'font_reference_sha256':sha(font.read_bytes()),'oracle_expected_pixels_read':False,'unused_gfx_header_size_not_used_for_trimming':True,'assets':entries}
    path=OUT/'manifest.json';path.write_text(json.dumps(manifest,indent=2)+'\n');print(json.dumps({'manifest':str(path),'sha256':sha(path.read_bytes()),'assets':len(entries),'bytes':sum(e['bytes']for e in entries)},indent=2))
if __name__=='__main__':main()
