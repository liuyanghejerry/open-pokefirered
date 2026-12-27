"""Lossless native window sheets and globally unique pixel-library bindings."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,re
import studio_assets
SLOTS={'standard':('std.bin',24,24),'dialogue':('frame.bin',48,24),'signpost':('signpost.bin',40,32),**{f'user_{i+1}':('user_frames.bin',24,24) for i in range(10)}}

def native(studio,slot):
    if slot not in SLOTS:raise ValueError('未知窗口边框')
    filename,w,h=SLOTS[slot]
    raw=(studio.ROOT/'assets/text_window'/filename).read_bytes()
    if slot=='standard':
        colors=[[0,0,0] for _ in range(16)]
        colors[1]=[255,255,255];colors[11]=[206,214,214];colors[13]=[99,115,123]
        if len(raw)!=w*h//2:raise ValueError('原生标准窗口素材尺寸不符')
        return raw,colors
    source=studio.ROOT/'crates/firered-data/src'
    if slot.startswith('user_'):
        i=int(slot[5:])-1;raw=raw[i*288:(i+1)*288]
        text=(source/'text_window_gen.rs').read_text();symbol='USER_FRAME_PALETTES'
    else:
        text=(source/'text_codes.rs').read_text();symbol='SIGNPOST_PALETTE' if slot=='signpost' else 'WINDOW_PALETTE'
    # Read only the named Rust array initializer; comments are not JSON.
    match=re.search(r'pub const '+symbol+r'\s*:[^=]+=(.*?);',text,re.S)
    if not match:raise ValueError('找不到原生窗口调色板')
    initializer=re.sub(r'//[^\n]*','',match[1])
    colors=json.loads(re.sub(r',\s*]',']',initializer))
    if slot.startswith('user_'):colors=colors[i]
    if len(raw)!=w*h//2 or len(colors)!=16:raise ValueError('原生窗口素材尺寸不符')
    return raw,colors

def create(studio,id,args):
    slot=args.get('slot');raw,colors=native(studio,slot);_,w,h=SLOTS[slot]
    pixels=[v for byte in raw for v in (byte>>4,byte&15)]
    return studio_assets.validate(dict(version=1,id=id,name=args.get('name','窗口 · '+slot),palette=['#'+bytes(c).hex() for c in colors],tiles=[],metatiles=[],prefabs=[],sprites=[dict(id=slot,name=slot,width=w,height=h,frames=[pixels],fps=1)]))

def validate_bindings(bundle):
    bindings=bundle.get('window_frames',{})
    if not isinstance(bindings,dict):raise ValueError('窗口边框绑定需要对象')
    sprites={s['id']:s for s in bundle.get('sprites',[])}
    for slot,key in bindings.items():
        if slot not in SLOTS or not isinstance(key,str) or key not in sprites:raise ValueError('未知窗口边框或精灵')
        s=sprites[key];_,w,h=SLOTS[slot]
        if (s['width'],s['height'],len(s['frames']))!=(w,h,1):raise ValueError(f'窗口 {slot} 需要 {w}×{h} 单帧；请先解除绑定再改变规格')

def validate_library(root,overrides):
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for id,b in overrides.items():
        if b.get('_studio_delete'):bundles.pop(id,None)
        else:bundles[id]=b
    owners={}
    for b in bundles.values():
        validate_bindings(b)
        for slot in b.get('window_frames',{}):
            if slot in owners:raise ValueError('窗口边框重复绑定：'+slot)
            owners[slot]=b['id']
