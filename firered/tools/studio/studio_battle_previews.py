"""Read-only battle terrain previews, matching runtime scroll-zero margins."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
from functools import lru_cache
from pathlib import Path
import studio_resources

@lru_cache(maxsize=64)
def _card(root,name,width,height,mtime,size):
    image=studio_resources.rgba(Path(root),'battle_terrain/'+name+'.bin',width,height)
    if image is None:return None
    x=max(0,width-240)//2;y=max(0,height-160)//2
    return studio_resources.card(image.crop((x,y,x+240,y+160)),name,'battle_terrain/'+name+'.bin')

def resources(root):
    index=json.loads((root/'assets/battle_terrain/index.json').read_text())['terrains'];cards={}
    for name,row in index.items():
        path=root/'assets/battle_terrain'/row['file']
        stat=path.stat();card=_card(str(root),name,row['width'],row['height'],stat.st_mtime_ns,stat.st_size)
        if card:cards[name]=card
    import studio_assets,studio_battle_art
    for bundle in studio_assets.library(root)['tilesets']:
        for name,key in bundle.get('battle_backgrounds',{}).items():
            cards[name]=studio_resources.card(studio_battle_art.render(bundle,key),name,'editor/tilesets.json')
    return dict(battle_terrains=cards)
