"""Lossless editable Oak and player portraits used by the new-game introduction."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_image_prefab
SLOTS={'oak':'oak_pic.bin','red':'red_pic.bin','leaf':'leaf_pic.bin'}

def create(studio,id,args):
    slot=args.get('slot')
    if not isinstance(slot,str) or slot not in SLOTS:raise ValueError('未知开场人物')
    raw=(studio.ROOT/'assets/intro'/SLOTS[slot]).read_bytes()
    image=Image.frombytes('RGBA',(64,96),raw)
    return studio_image_prefab.create_layered(image,id,args.get('name','开场人物 · '+slot),'portrait',dict(intro_portrait=slot,viewport=[64,96]))

def validate_bindings(bundle):
    bindings=bundle.get('intro_portraits',{})
    if not isinstance(bindings,dict):raise ValueError('开场人物绑定需要对象')
    prefabs={p['id']:p for p in bundle.get('prefabs',[])}
    for slot,layers in bindings.items():
        if slot not in SLOTS:raise ValueError('未知开场人物')
        if not isinstance(layers,list) or not 1<=len(layers)<=13 or any(not isinstance(k,str) for k in layers) or len(set(layers))!=len(layers):raise ValueError('开场人物需要 1–13 个不重复的预制件')
        for key in layers:
            if key not in prefabs:raise ValueError('开场人物引用了不存在的预制件')
            p=prefabs[key]
            if (p['width'],p['height'])!=(4,6):raise ValueError('开场人物预制件需要 4×6；请先解除绑定再改变尺寸')

def validate_library(root,overrides):
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for id,b in overrides.items():
        if b.get('_studio_delete'):bundles.pop(id,None)
        else:bundles[id]=b
    owners={}
    for b in bundles.values():
        validate_bindings(b)
        for slot in b.get('intro_portraits',{}):
            if slot in owners:raise ValueError('开场人物重复绑定：'+slot)
            owners[slot]=b['id']
