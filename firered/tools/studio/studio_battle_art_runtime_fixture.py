"""Saved, recolored multi-palette background exercised in an actual NPC battle."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_battle_art

def operations(studio,output,op):
    bundle=studio_battle_art.create(studio,'runtime_cave_background',{'terrain':'cave'})
    for palette in [bundle['palette'],*bundle['extra_palettes']]:
        for i in range(1,16):
            color=bytes.fromhex(palette[i][1:]);palette[i]='#%02x%02x%02x'%(color[2],color[0],color[1])
    expected=studio_battle_art.render(bundle,'background');expected.save(output/'expected.png');(output/'expected.rgba').write_bytes(expected.tobytes())
    return [op('assets.replace',bundle['id'],value=bundle),op('assets.bind-battle-background',bundle['id'],terrain='cave',prefab='background'),op('map.settings','PalletTown',changes={'map_type':'MAP_TYPE_UNDERGROUND'})]

def test(base):
    needle='  crate::debug_proto::run_script(&mut game,&format!("shot {}\\n",output.join("battle.png").display())).unwrap();'
    extra=r'''  let expected=std::fs::read(output.join("expected.rgba")).unwrap();
  let art=firered_data::battle_bg::battle_terrain_image("cave").unwrap();
  let mx=(art.width-240)/2;let my=(art.height-160)/2;
  for y in 0..160 {for x in 0..240 {
   assert_eq!(&art.pixels[((y+my)*art.width+x+mx)*4..((y+my)*art.width+x+mx+1)*4],&expected[(y*240+x)*4..(y*240+x+1)*4]);
  }}
'''
    assert needle in base
    return base.replace(needle,extra+needle,1)

def verify(output):
    from PIL import Image
    expected=Image.open(output/'expected.png').convert('RGB');frame=Image.open(output/'battle.png').convert('RGB')
    # The central upper strip is clear of the intro trainer and health boxes.
    for y in range(8):
        for x in range(240):assert frame.getpixel((x,y))==expected.getpixel((x,y)),(x,y)
    matched=sum(frame.getpixel((x,y))==expected.getpixel((x,y)) for y in range(112) for x in range(240))
    assert matched>15000,matched
    return dict(exact_backdrop_pixels=matched,top_strip_exact=True)
