"""Native title layers as editable, lossless 256×160 metatile prefabs."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_image_prefab
SLOTS={'box':('title_box_art.bin','title_box_pal.bin'),'logo':('title_logo_art.bin','title_logo_pal.bin'),'field':('title_field_art.bin','title_bg_pal.bin'),'copyright':('title_copy_art.bin','title_bg_pal.bin')}

def native(studio,slot):
    if not isinstance(slot,str) or slot not in SLOTS:raise ValueError('未知标题图层')
    pixels,palette=SLOTS[slot];raw=(studio.ROOT/'assets'/pixels).read_bytes();pal=(studio.ROOT/'assets'/palette).read_bytes()
    if len(raw)!=256*160 or len(pal)%2:raise ValueError('标题图层尺寸或调色板无效')
    colors=[]
    for i in range(256):
        c=int.from_bytes(pal[i*2:i*2+2],'little')
        rgb=[(v<<3)|(v>>2) for v in ((c>>shift)&31 for shift in (0,5,10))]
        colors.append(bytes(rgb)+bytes([255 if i else 0]))
    # Match transparent pixels to the editor's canonical transparent black.
    colors[0]=bytes(4)
    return Image.frombytes('RGBA',(256,160),b''.join(colors[i] for i in raw))

def create(studio,id,args):
    slot=args.get('slot');image=native(studio,slot)
    if slot=='logo':
        raw=(studio.ROOT/'assets/title_logo_art.bin').read_bytes()
        rgba=list(image.getdata());groups=[];seen=set()
        # Keep source palette locality: arbitrary RGB sorting scatters a logo
        # tile across too many layers and exhausts editable tile capacity.
        for bank in range(13):
            colors=sorted({p[:3] for i,p in zip(raw,rgba) if i and i//16==bank}-seen)
            seen.update(colors)
            groups.extend(set(colors[i:i+15]) for i in range(0,len(colors),15))
        return studio_image_prefab.create_layered(image,id,args.get('name','标题 · '+slot),'title_layer',dict(title_layer=slot,viewport=[256,160]),groups)
    return studio_image_prefab.create(image,id,args.get('name','标题 · '+slot),'title_layer',dict(title_layer=slot,viewport=[256,160]))

def validate_bindings(bundle):
    bindings=bundle.get('title_layers',{})
    if not isinstance(bindings,dict):raise ValueError('标题图层绑定需要对象')
    prefabs={p['id']:p for p in bundle.get('prefabs',[])}
    for slot,layers in bindings.items():
        if slot not in SLOTS:raise ValueError('未知标题图层')
        if not isinstance(layers,list) or not 1<=len(layers)<=13 or any(not isinstance(k,str) for k in layers) or len(set(layers))!=len(layers):raise ValueError('标题图层需要 1–13 个不重复的预制件')
        for key in layers:
            if key not in prefabs:raise ValueError('标题引用了不存在的预制件')
            p=prefabs[key]
            if (p['width'],p['height'])!=(16,10):raise ValueError('标题预制件需要 16×10；请先解除绑定再改变尺寸')

def validate_library(root,overrides):
    import studio_assets
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for id,b in overrides.items():
        if b.get('_studio_delete'):bundles.pop(id,None)
        else:bundles[id]=b
    owners={}
    for b in bundles.values():
        validate_bindings(b)
        for slot in b.get('title_layers',{}):
            if slot in owners:raise ValueError('标题图层重复绑定：'+slot)
            owners[slot]=b['id']
