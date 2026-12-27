"""Recolored native fixtures to prove saved indexed art reaches real game renderers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_ow

def assets(root,output):
    entries=json.loads((root/'assets/pokedex.json').read_text())['species']
    index=next(i for i,v in enumerate(entries) if v['name']=='PIKACHU')
    bundles=[];bindings={}
    for role in ('front','back','icon'):
        size=32 if role=='icon' else 64;count=2 if role=='icon' else 1
        if role=='icon':
            data=(root/'assets/pokemon_icons.bin').read_bytes()[index*8192:(index+1)*8192]
        else:
            asset='battle_fronts' if role=='front' else 'battle_backs'
            offset=json.loads((root/'assets'/(asset+'.json')).read_text())['pikachu']
            data=(root/'assets'/(asset+'.bin')).read_bytes()[offset:offset+16384]
        pixels=[tuple(data[i:i+4]) for i in range(0,len(data),4)]
        colors=sorted({p[:3] for p in pixels if p[3]})
        assert len(colors)<=15
        palette=['#000000']+['#30b8e8' if r>180 and g>130 and b<100 else f'#{r:02x}{g:02x}{b:02x}' for r,g,b in colors]
        palette+=['#000000']*(16-len(palette))
        indices=[0 if p[3]==0 else colors.index(p[:3])+1 for p in pixels]
        frames=[indices[f*size*size:(f+1)*size*size] for f in range(count)]
        bundle=dict(version=1,id='runtime_'+role,name='Runtime '+role,palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='art',name=role,width=size,height=size,frames=frames,fps=6)])
        bundles.append(bundle);bindings[role+'_sprite']=studio_ow.name(bundle['id'],'art')
        rgba=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255]) for i,c in enumerate(palette)]
        for f,frame in enumerate(frames):(output/f'{role}-{f}.rgba').write_bytes(b''.join(rgba[i] for i in frame))
    return bundles,bindings

def test(base):
    for role,method in [('front','front'),('back','back'),('icon','icon')]:
        old=f'  assert_eq!(icons.{method}("CUSTOM_RUNTIME_MOUSE").unwrap(),icons.{method}("PIKACHU").unwrap());'
        new=f'  assert_eq!(icons.{method}("CUSTOM_RUNTIME_MOUSE").unwrap(),std::fs::read(output.join("{role}-0.rgba")).unwrap());'
        assert old in base;base=base.replace(old,new,1)
    base=base.replace('  let growth=firered_data::Growth::load();','  assert_eq!(icons.icon_frame("CUSTOM_RUNTIME_MOUSE",1).unwrap(),std::fs::read(output.join("icon-1.rgba")).unwrap());\n  let growth=firered_data::Growth::load();',1)
    return base.replace('"CHARIZARD",100','"CUSTOM_RUNTIME_MOUSE",100',1)
