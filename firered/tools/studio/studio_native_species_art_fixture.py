"""Distinct-color native species art fixture, never final game artwork."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
BUNDLE='native_species_art'
def bundle():
 def sprite(id,size,frames):return dict(id=id,name=id,width=size,height=size,frames=[[ink]*(size*size) for ink in frames],fps=6)
 return dict(version=1,id=BUNDLE,name='Native species art fixture',palette=['#000000','#ff0000','#0000ff','#00ff00','#ffff00']+['#000000']*11,tiles=[],metatiles=[],prefabs=[],sprites=[sprite('front',64,[1]),sprite('back',64,[2]),sprite('icon',32,[3,4])])
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def plan():
 operations=[op('assets.replace',BUNDLE,value=bundle())]
 for species in ('RATTATA','UNOWN'):
  for slot in ('front','back','icon'):operations.append(op('species.bind-art',species,slot=slot,asset=BUNDLE,sprite=slot))
 return dict(operations=operations)
