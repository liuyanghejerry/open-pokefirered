"""Lossless editable battle-background copies using existing multi-palette prefabs."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
from PIL import Image
import studio_assets


def create(studio, identifier, args):
    name=args.get('terrain')
    index=json.loads((studio.ROOT/'assets/battle_terrain/index.json').read_text())['terrains']
    if not isinstance(name,str) or name not in index:raise ValueError('未知战斗背景')
    row=index[name]
    image=Image.frombytes('RGBA',(row['width'],row['height']),(studio.ROOT/'assets/battle_terrain'/row['file']).read_bytes())
    # Copy the visible scroll-zero frame; preserve source and margins as metadata.
    x=max(0,image.width-240)//2;y=max(0,image.height-160)//2
    image=image.crop((x,y,x+240,y+160))
    import studio_image_prefab
    return studio_image_prefab.create(image,identifier,args.get('name',name+' 战斗背景'),'background',dict(battle_terrain=name,viewport=[240,160]))

TERRAINS=set('grass long_grass sand underwater water pond mountain cave building plain link gym leader indoor_2 indoor_1 lorelei bruno agatha lance champion'.split())

def validate_bindings(bundle):
    bindings=bundle.get('battle_backgrounds',{})
    if not isinstance(bindings,dict):raise ValueError('战斗背景绑定需要对象')
    prefabs={p['id']:p for p in bundle.get('prefabs',[])}
    for terrain,key in bindings.items():
        if terrain not in TERRAINS or not isinstance(key,str) or key not in prefabs:raise ValueError('未知战斗背景或预制件')
        prefab=prefabs[key]
        if (prefab['width'],prefab['height'])!=(15,10) or any(c is None for c in prefab['cells']):raise ValueError('战斗背景需要完整的 15×10 预制件')
        if render(bundle,key).getchannel('A').getextrema()!=(255,255):raise ValueError('战斗背景必须填满不透明像素')

def validate_library(root,overrides):
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for key,b in overrides.items():
        if b.get('_studio_delete'):bundles.pop(key,None)
        else:bundles[key]=b
    owners={}
    for b in bundles.values():
        validate_bindings(b)
        for terrain in b.get('battle_backgrounds',{}):
            if terrain in owners:raise ValueError('战斗背景重复绑定：'+terrain+'（'+owners[terrain]+' / '+b['id']+'）')
            owners[terrain]=b['id']

def render(bundle,key):
    prefab=next(p for p in bundle['prefabs'] if p['id']==key)
    canvas=Image.new('RGBA',(prefab['width']*16,prefab['height']*16))
    palettes=[bundle['palette'],*bundle.get('extra_palettes',[])];tiles={t['id']:t for t in bundle['tiles']};metas={m['id']:m for m in bundle['metatiles']}
    for i,mid in enumerate(prefab['cells']):
        if mid is None:continue
        for n,part in enumerate(metas[mid]['tiles']):
            if part is None:continue
            tile=tiles[part['tile']];colors=palettes[tile.get('palette_index',0)]
            raw=b''.join(bytes.fromhex(colors[p][1:])+bytes([255 if p else 0]) for p in tile['pixels'])
            image=Image.frombytes('RGBA',(8,8),raw)
            if part.get('flip_x'):image=image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            if part.get('flip_y'):image=image.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
            canvas.alpha_composite(image,(i%prefab['width']*16+n%2*8,i//prefab['width']*16+n%4//2*8))
    return canvas
