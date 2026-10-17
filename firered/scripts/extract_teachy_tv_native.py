#!/usr/bin/env python3
"""Export retail Teachy TV tile/sprite/text inputs; prove each against the supplied ROM.

The route-map compiler below follows teachy_tv.c's palette allocation and opaque
nibble overlay, retaining tilemap/palette indices rather than flattened RGBA.
"""
import argparse, hashlib, json, re, struct
from pathlib import Path
from PIL import Image


def png4(path, frame=None):
    im = Image.open(path)
    assert im.mode == 'P'
    fw, fh = frame or im.size
    out = bytearray()
    for oy in range(0, im.height, fh):
        for ox in range(0, im.width, fw):
            for ty in range(0, fh, 8):
                for tx in range(0, fw, 8):
                    for y in range(8):
                        for x in range(0, 8, 2):
                            out.append((im.getpixel((ox+tx+x, oy+ty+y)) & 15) |
                                       (im.getpixel((ox+tx+x+1, oy+ty+y)) & 15) << 4)
    return bytes(out)


def pal(path):
    lines = path.read_text().splitlines()
    n = int(lines[2])
    return b''.join(struct.pack('<H', sum((int(v)//8) << (i*5)
                        for i, v in enumerate(line.split()))) for line in lines[3:3+n])


def lz(rom, at):
    n = int.from_bytes(rom[at+1:at+4], 'little'); at += 4
    out = bytearray()
    while len(out) < n:
        flags = rom[at]; at += 1
        for bit in range(7, -1, -1):
            if flags & (1 << bit):
                a, b = rom[at:at+2]; at += 2
                disp = ((a & 15) << 8 | b) + 1
                if disp > len(out): raise ValueError('invalid LZ displacement')
                for _ in range((a >> 4) + 3): out.append(out[-disp])
            else: out.append(rom[at]); at += 1
            if len(out) >= n: return bytes(out[:n])


def locate(rom, data, compressed=False):
    at = rom.find(data)
    if at >= 0: return {'rom_offset': at, 'encoding': 'raw'}
    header = bytes((16,)) + len(data).to_bytes(3, 'little')
    at = -1
    while True:
        at = rom.find(header, at+1)
        if at < 0: break
        try:
            if lz(rom, at) == data: return {'rom_offset': at, 'encoding': 'lz10'}
        except (ValueError, IndexError): pass
    raise AssertionError(f'asset not found in retail ROM ({len(data)} bytes, {hashlib.sha256(data).hexdigest()})')


def main():
    p = argparse.ArgumentParser(); p.add_argument('--ref', type=Path, required=True)
    p.add_argument('--rom', type=Path, required=True); p.add_argument('--out', type=Path, required=True)
    a = p.parse_args(); r, out = a.ref, a.out
    out.mkdir(parents=True, exist_ok=True); rom = a.rom.read_bytes(); entries = []
    def put(name, data, sources, compressed=False, derived=False):
        row = {'name': name, 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest(), 'sources': sources}
        if not derived: row.update(locate(rom, data, compressed))
        (out/name).write_bytes(data); entries.append(row); return data
    gfx = put('tiles.4bpp', png4(r/'graphics/teachy_tv/tiles.png')[:233*32], ['graphics/teachy_tv/tiles.png','graphics_file_rules.mk:-num_tiles 233'], True)
    put('screen.bin', (r/'graphics/teachy_tv/screen.bin').read_bytes(), ['graphics/teachy_tv/screen.bin'], True)
    put('title.bin', (r/'graphics/teachy_tv/title.bin').read_bytes(), ['graphics/teachy_tv/title.bin'], True)
    colors = bytearray(512); colors[:128] = put('tiles.gbapal', pal(r/'graphics/teachy_tv/palettes.pal'), ['graphics/teachy_tv/palettes.pal'], True)
    colors[:2] = b'\0\0'
    for name, path, frame in [
        ('host.4bpp','graphics/object_events/pics/people/teachy_tv_host.png',(16,32)),
        ('grass.4bpp','graphics/field_effects/pics/tall_grass.png',(16,16)),
        ('pokedude_back.4bpp','graphics/trainers/back_pics/pokedude_back_pic.png',(64,64)),
        ('scroll_arrow.4bpp','graphics/interface/red_arrow_other.png',None),
    ]: put(name, png4(r/path,frame),[path],name=='scroll_arrow.4bpp')
    for name,path,compressed in [
        ('host.gbapal','graphics/object_events/palettes/npc_white.pal',False),
        ('grass.gbapal','graphics/field_effects/palettes/general_1.pal',False),
        ('pokedude_back.gbapal','graphics/trainers/palettes/pokedude_back_pic.pal',True),
        ('scroll_arrow.gbapal','graphics/interface/red_arrow.pal',False),
    ]: put(name,pal(r/path),[path],compressed)
    put('down_arrows.4bpp',png4(r/'graphics/fonts/down_arrows.png'),['graphics/fonts/down_arrows.png'])
    arrow=Image.open(r/'graphics/fonts/down_arrows.png')
    put('down_arrows.shades',arrow.tobytes(),['down_arrows.4bpp'],derived=True)
    sine=[int(float(x)*256) for x in re.findall(r'Q_8_8\((-?[\d.]+)\)',(r/'src/trig.c').read_text())]
    put('sine.bin',struct.pack('<'+str(len(sine))+'h',*sine),['src/trig.c'])
    cmap = {s: bytes.fromhex(h) for s,h in re.findall(r"^'(.*?)'\s*=\s*([0-9A-F ]+)", (r/'charmap.txt').read_text(), re.M)}
    cmap["'"] = cmap['’']
    strings = {}
    for name,body in re.findall(r'const u8 ((?:gTeachyTv|gPokedude)\w+)\[\]\s*=\s*_\((.*?)\);',(r/'src/data/text/teachy_tv.h').read_text(),re.S):
        text = ''.join(re.findall(r'"(.*?)"',body,re.S))
        native = bytearray(); i=0
        while i < len(text):
            if text[i] == '\\':
                native.extend({'n':b'\xfe','p':b'\xfb','l':b'\xfa'}[text[i+1]]); i += 2
            else:
                native.extend(cmap[text[i]]); i += 1
        native.append(255); location = locate(rom, bytes(native))
        strings[name] = {'bytes':list(native), 'text':text.replace('\\n','\n').replace('\\p','\\p').replace('\\l','\\l'), **location}
    put('text.json',(json.dumps(strings,ensure_ascii=False,indent=2)+'\n').encode(),['src/data/text/teachy_tv.h','charmap.txt'],derived=True)
    for which in ['male','normal']:
        im=Image.open(r/f'graphics/fonts/latin_{which}.png'); native=bytearray(); shades=bytearray()
        for glyph in range(im.width//16*im.height//16):
            x0,y0=(glyph%16)*16,(glyph//16)*16
            shades.extend(im.getpixel((x0+x,y0+y)) for y in range(16) for x in range(16))
            for tile in range(4):
                for y in range(8):
                    px=[im.getpixel((x0+(tile%2)*8+x,y0+(tile//2)*8+y)) for x in range(8)]
                    native.extend((sum(px[x+4] << (6-2*x) for x in range(4)),sum(px[x] << (6-2*x) for x in range(4))))
        put(f'{which}.fwlatfont',bytes(native),[f'graphics/fonts/latin_{which}.png'])
        put(f'{which}.shades',bytes(shades),[f'{which}.fwlatfont'],derived=True)
        body=re.search(r'sFont'+which.title()+r'LatinGlyphWidths\[\]\s*=\s*\{(.*?)\}',(r/'src/text.c').read_text(),re.S)[1]
        put(f'{which}.widths',bytes(map(int,re.findall(r'\d+',body))),['src/text.c'])
    # Raw compiler inputs are also exported so the independent original-C host
    # oracle compiles the map itself, rather than reading this compiler's result.
    primary=r/'data/tilesets/primary/general'; secondary=r/'data/tilesets/secondary/pallet_town'
    tiles=bytearray(1024*32)
    for name,base,first in [('primary',primary,0),('secondary',secondary,640)]:
        t=png4(base/'tiles.png')
        if name=='secondary': t=t[:76*32]  # retail secondary sheet omits four padding tiles
        t=put(f'route_{name}.4bpp',t,[str((base/'tiles.png').relative_to(r))],True)
        tiles[first*32:first*32+len(t)]=t
        put(f'route_{name}_metatiles.bin',(base/'metatiles.bin').read_bytes(),[str((base/'metatiles.bin').relative_to(r))])
        pals=b''.join(pal(base/'palettes'/f'{i:02}.pal') for i in range(13))
        put(f'route_{name}.gbapal',pals,[str((base/'palettes').relative_to(r))],derived=True)
    mapdata=put('route_map.bin',(r/'data/layouts/Route1/map.bin').read_bytes(),['data/layouts/Route1/map.bin'])
    mt=[(primary/'metatiles.bin').read_bytes(),(secondary/'metatiles.bin').read_bytes()]
    allpal=[(out/'route_primary.gbapal').read_bytes(),(out/'route_secondary.gbapal').read_bytes()]
    ids=[]; pals=[]; screen=[0]*1024; compiled=bytearray()
    def pidx(v):
        if v not in pals:pals.append(v)
        return 15-pals.index(v)
    def overlay(tile,flip,dest):
        for y in range(8):
            for x in range(8):
                sx=7-x if flip&1 else x; sy=7-y if flip&2 else y
                b=tiles[tile*32+sy*4+sx//2]; n=b >> (4*(sx%2)) & 15
                if n: dest[y*4+x//2]=(dest[y*4+x//2]& ~(15 << (4*(x%2)))) | n << (4*(x%2))
    for y in range(9):
        for x in range(16):
            block=struct.unpack_from('<H',mapdata,((y+6)*24+x+8)*2)[0]&1023
            if block not in ids: ids.append(block)
            n=ids.index(block); src=mt[0 if block<640 else 1]; base=(block if block<640 else block-640)*16
            words=struct.unpack_from('<8H',src,base)
            for k in range(4):screen[(y*2+k//2)*32+x*2+k%2]=(pidx(words[k]>>12)<<12)+n*4+k
    for block in ids:
        src=mt[0 if block<640 else 1]; base=(block if block<640 else block-640)*16; words=struct.unpack_from('<8H',src,base)
        for k in range(4):
            tile=bytearray(32)
            for word in [words[k],words[k+4]]: overlay(word&1023,(word>>10)&3,tile)
            compiled.extend(tile)
    for i,p in enumerate(pals):colors[(15-i)*32:(16-i)*32]=allpal[0 if p<7 else 1][p*32:(p+1)*32]
    put('route_bg.4bpp',bytes(compiled),['src/teachy_tv.c:TeachyTvLoadBg3Map'],derived=True)
    put('route_bg.bin',struct.pack('<1024H',*screen),['src/teachy_tv.c:TeachyTvLoadBg3Map'],derived=True)
    put('bg.gbapal',bytes(colors),['tiles.gbapal','route_primary.gbapal','route_secondary.gbapal'],derived=True)
    manifest={'rom_sha256':hashlib.sha256(rom).hexdigest(),'route_blocks':ids,'route_palette_source_indices':pals,'entries':entries}
    (out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    print(json.dumps({'assets':len(entries),'text_count':len(strings),'route_blocks':len(ids),'palettes':pals,'manifest_sha256':hashlib.sha256((out/'manifest.json').read_bytes()).hexdigest()}))


if __name__=='__main__': main()
