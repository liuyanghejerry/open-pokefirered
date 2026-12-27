"""Distinct indexed colors for exact preview assertions, never final game artwork."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
from PIL import Image
import firered_studio as studio
import studio_native_species_art_fixture as source
import studio_image_prefab

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def plan():
 bundle=source.bundle();bundle['id']='preview_pending_art';bundle['palette'][1]='#ff00ff';bundle['palette'][2]='#00ffff'
 background=studio_image_prefab.create(Image.new('RGBA',(240,160),(18,52,86,255)),'preview_pending_ground','Preview background fixture','background',dict(battle_terrain='grass',viewport=[240,160]));background['battle_backgrounds']={'grass':'background'}
 operations=[]
 for old in studio.studio_assets.library(studio.ROOT)['tilesets']:
  if 'grass' in old.get('battle_backgrounds',{}):
   import copy
   old=copy.deepcopy(old);old['battle_backgrounds'].pop('grass');operations.append(op('assets.replace',old['id'],value=old))
 operations.extend([op('assets.replace',bundle['id'],value=bundle),op('species.bind-art','RATTATA',slot='front',asset=bundle['id'],sprite='front'),op('species.bind-art','CHARMANDER',slot='back',asset=bundle['id'],sprite='back'),op('assets.replace',background['id'],value=background)])
 return dict(operations=operations)
