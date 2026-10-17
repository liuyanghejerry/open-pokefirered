#!/usr/bin/env python3
"""Append/check Skill Swap's task-created private template and indexed source tiles."""
import argparse, hashlib, json
from pathlib import Path
from PIL import Image
import gen_move_anim_sprites as gen

def extract(decomp, check=False):
    gen.DECOMP = Path(decomp)
    root = Path(__file__).resolve().parents[1]
    meta_path = root/'assets/move_anim_sprites.json'
    blob_path = root/'assets/move_anim_gfx.bin'
    meta = json.loads(meta_path.read_text())
    blob = blob_path.read_bytes()
    name = 'sSkillSwapOrbSpriteTemplate'
    info = gen.parse_templates()[name]
    tag = info['tileTag']
    raster = gen.DECOMP/'graphics/battle_anims/sprites/bluegreen_orb.png'
    im = Image.open(raster)
    assert im.mode == 'P' and im.size == (16,16)
    tiles = bytes(im.getpixel((tx*8+x,ty*8+y)) for ty in range(2) for tx in range(2) for y in range(8) for x in range(8))
    palette = im.getpalette()[:48]
    old = meta['tags'].get(tag)
    off = old['off'] if old else len(blob)
    record = {'off':off,'tiles':4,'pal':[palette[i:i+3] for i in range(0,48,3)]}
    variants, loops = gen.resolve_anim_table(info['anims'], {})
    if variants is None: variants = [[{'off':0,'dur':1,'hf':False,'vf':False}]]
    affine_name, affine = gen.resolve_affine_table(info['affineAnims'], {})
    assert len(affine)==4
    w,h = gen.oam_size(info['oam'])
    template = {'tag':tag,'w':w,'h':h,'blend':gen.oam_blend(info['oam']),'variants':variants,'loop':loops,'affine':{'table':affine_name,'variants':affine}}
    assert (w,h)==(16,16) and not template['blend']
    if check:
        assert old==record and meta['templates'].get(name)==template
        assert blob[off:off+len(tiles)]==tiles
        print('Skill Swap private template, four affine variants, palette and 256 indexed pixels match source')
        return
    if old:
        assert old==record and blob[off:off+len(tiles)]==tiles
    else:
        blob_path.write_bytes(blob+tiles)
    meta['tags'][tag]=record
    meta['templates'][name]=template
    meta_path.write_text(json.dumps(meta,separators=(',',':')))
    print('Added',name,'at',off,'source PNG SHA256',hashlib.sha256(raster.read_bytes()).hexdigest())

if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('decomp',type=Path);parser.add_argument('--check',action='store_true');args=parser.parse_args();extract(args.decomp,args.check)
