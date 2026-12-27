"""Editable copies and bindings for the engine's three player animation sheets."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets
SLOTS={'walk':('player',9),'surf':('player_surf',3),'field_move':('player_field_move',5),'walk_female':('player_female',9),'surf_female':('player_female_surf',3),'field_move_female':('player_female_field_move',5)}

def create(studio,id,args):
    slot=args.get('slot')
    if slot not in SLOTS:raise ValueError('未知主角动作槽位')
    name,count=SLOTS[slot];raw=(studio.ROOT/'assets/sprites'/f'{name}.bin').read_bytes()
    if len(raw)!=16*32*count*4:raise ValueError('主角原图尺寸不符')
    rgba=[raw[i:i+4] for i in range(0,len(raw),4)]
    colors=sorted({c[:3] for c in rgba if c[3]})
    if len(colors)>15 or any(c[3] not in (0,255) for c in rgba):raise ValueError('主角原图无法无损转换为 16 色')
    palette=['#000000']+['#'+c.hex() for c in colors];palette+=['#000000']*(16-len(palette));indices={c:i+1 for i,c in enumerate(colors)}
    frames=[]
    for f in range(count):
        frames.append([indices[c[:3]] if c[3] else 0 for y in range(32) for x in range(16) for c in [rgba[y*16*count+f*16+x]]])
    return studio_assets.validate(dict(version=1,id=id,name=args.get('name','主角 · '+slot),palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id=slot,name=slot,width=16,height=32,frames=frames,fps=6)]))

def validate_bindings(bundle):
    bindings=bundle.get('player_sheets',{})
    if not isinstance(bindings,dict):raise ValueError('主角动作绑定需要对象')
    sprites={s['id']:s for s in bundle.get('sprites',[])}
    for slot,key in bindings.items():
        if slot not in SLOTS or not isinstance(key,str) or key not in sprites:raise ValueError('未知主角动作或精灵')
        s=sprites[key]
        if (s['width'],s['height'],len(s['frames']))!=(16,32,SLOTS[slot][1]):raise ValueError('主角 '+slot+' 需要 16×32、'+str(SLOTS[slot][1])+' 帧；请先解除绑定再改变规格')

def validate_library(root,overrides):
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for id,b in overrides.items():
        if b.get('_studio_delete'):bundles.pop(id,None)
        else:bundles[id]=b
    owners={}
    for b in bundles.values():
        validate_bindings(b)
        for slot in b.get('player_sheets',{}):
            if slot in owners:raise ValueError('主角动作重复绑定：'+slot+'（'+owners[slot]+' / '+b['id']+'）')
            owners[slot]=b['id']
