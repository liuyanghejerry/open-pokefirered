"""Single-frame 24x24 item icons authored in the pixel editor."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_assets,studio_ow

def sprites(root,overrides=()):
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for bundle in overrides:
        studio_assets.validate(bundle);bundles[bundle['id']]=bundle
    result={}
    for bundle in bundles.values():
        for sprite in bundle.get('sprites',[]):
            if (sprite['width'],sprite['height'],len(sprite['frames']))!=(24,24,1):continue
            colors=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255]) for i,c in enumerate(bundle['palette'])]
            result[studio_ow.name(bundle['id'],sprite['id'])]=dict(label=bundle['name']+' / '+sprite['name'],size=24,frames=[b''.join(colors[i] for i in sprite['frames'][0])])
    return result

def validate(root,key,overrides=()):
    if not isinstance(key,str):raise ValueError('道具图标标识需要文本')
    if key.startswith('studio_'):
        if key not in sprites(root,overrides):raise ValueError('道具图标需要 24×24 单帧精灵')
    elif key not in json.loads((root/'assets/item_icons.json').read_text())['icons']:raise ValueError('道具图标不存在')

def protect_bindings(root,old,new):
    if not old:return
    removed=set(sprites(root,[old]))-set(sprites(root,[new]))
    path=root/'assets/item_icons.json'
    if removed and path.exists() and removed.intersection(json.loads(path.read_text())['items'].values()):
        raise ValueError('此精灵正被道具使用，请先解除绑定，再删除或改变尺寸与帧数')
