"""Distinct recolored indexed portrait saved through the same AI content operations."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def operations(root,output,op):
    from PIL import Image
    raw=(root/'assets/trainer_pics/hiker_front_pic.bin').read_bytes()
    pixels=[tuple(raw[i:i+4]) for i in range(0,len(raw),4)]
    colors=sorted({p[:3] for p in pixels if p[3]});assert len(colors)<=15
    # Exchange channels for an unmistakable fixture, preserving the source silhouette.
    palette=['#000000']+['#%02x%02x%02x'%(b,r,g) for r,g,b in colors]
    palette+=['#000000']*(16-len(palette))
    indices=[0 if not p[3] else colors.index(p[:3])+1 for p in pixels]
    rgba=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255]) for i,c in enumerate(palette)]
    Image.frombytes('RGBA',(64,64),b''.join(rgba[i] for i in indices)).save(output/'portrait.png')
    bundle=dict(version=1,id='battle_portrait',name='Custom portrait proof',palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='hiker',name='Recolored hiker',width=64,height=64,frames=[indices])])
    return [op('assets.replace',bundle['id'],value=bundle),op('trainer.bind-art','Custom_Studio_Runtime_Trainer',asset=bundle['id'],sprite='hiker')]

def test(base):
    import studio_ow
    key=studio_ow.name('battle_portrait','hiker')
    needle='  crate::debug_proto::run_script(&mut game,&format!("shot {}\\n",output.join("battle.png").display())).unwrap();'
    assert needle in base
    return base.replace(needle,f'  assert_eq!(game.battle.as_ref().unwrap().trainer_pic.as_deref(),Some("{key}"));\n'+needle,1)

def verify_frame(output):
    from PIL import Image
    art=Image.open(output/'portrait.png').convert('RGBA')
    frame=Image.open(output/'battle.png').convert('RGBA')
    # At this fixture's step 160 the intro slide is at x=22, y=8.
    count=0
    for y in range(64):
        for x in range(64):
            pixel=art.getpixel((x,y))
            if pixel[3]:
                assert frame.getpixel((22+x,8+y))[:3]==pixel[:3],(x,y)
                count+=1
    assert count>1000
    return dict(matched=count,opaque=count,screen_origin=[22,8],exact_rgb=True)
