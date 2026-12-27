"""Pixel-editor sprite bindings shared by species forms and resource previews."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_assets,studio_ow

FIELDS={'front_sprite':64,'back_sprite':64,'icon_sprite':32,'footprint_sprite':16}

def sprites(root,overrides=()):
    result={}
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for bundle in overrides:
        studio_assets.validate(bundle);bundles[bundle['id']]=bundle
    for bundle in bundles.values():
        for sprite in bundle.get('sprites',[]):
            size=sprite['width']
            if sprite['height']!=size or size not in (16,32,64):continue
            if size==32 and len(sprite['frames']) not in (1,2):continue
            if size in (16,64) and len(sprite['frames'])!=1:continue
            colors=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255]) for i,c in enumerate(bundle['palette'])]
            result[studio_ow.name(bundle['id'],sprite['id'])]=dict(
                size=size,label=bundle['name']+' / '+sprite['name'],
                frames=[b''.join(colors[i] for i in frame) for frame in sprite['frames']])
    return result

def validate(root,value,overrides=()):
    available=sprites(root,overrides)
    for field,size in FIELDS.items():
        key=value.get(field,'')
        if not isinstance(key,str):raise ValueError('精灵绑定需要文本')
        if key and (key not in available or available[key]['size']!=size):raise ValueError(f'{field} 需要 {size}×{size} 的兼容精灵')
    return available

def protect_bindings(root,old,new):
    if not old:return
    old_shapes={studio_ow.name(old['id'],s['id']):(s['width'],s['height'],len(s['frames'])) for s in old.get('sprites',[])}
    new_shapes={studio_ow.name(new['id'],s['id']):(s['width'],s['height'],len(s['frames'])) for s in new.get('sprites',[])}
    changed={key for key,shape in old_shapes.items() if new_shapes.get(key)!=shape}
    if not changed:return
    path=root/'assets/pokedex.json'
    if not path.exists():return
    for species in json.loads(path.read_text())['species']:
        if any(species.get(field) in changed for field in FIELDS):
            raise ValueError('此精灵正被宝可梦使用，请先解除绑定，再删除或改变尺寸与帧数')
