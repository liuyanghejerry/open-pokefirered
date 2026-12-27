"""Deterministic tile/prefab scene; model refinement is recorded separately."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
BUNDLE='custom_tile_lights';MAP='Custom_Animated_Tiles';NEIGHBOUR='Custom_Animated_Neighbour'
def op(tool,identity,**args):return dict(tool=tool,target=identity,args_json=json.dumps(args))
def bundle():
 tiles=[dict(id=id,name=id,pixels=[1]*64) for id in ['moving','static_twin','other']]
 mts=[]
 for id in ['moving','static_twin','other']:mts.append(dict(id=id,name=id,tiles=[dict(tile=id,flip_x=i%2==1,flip_y=i>1) for i in range(4)]+[None]*4,layer=0,collision=0,elevation=3,behavior=0))
 return dict(version=1,id=BUNDLE,name='自制动态地砖',palette=['#000000','#da4545','#4177d7','#f2d965']+['#ffffff']*12,tiles=tiles,metatiles=mts,prefabs=[dict(id='three_lights',name='动态／静态对照',width=3,height=1,cells=['moving','static_twin','other'])],sprites=[])
def initial_plan():return dict(operations=[op('assets.replace',BUNDLE,value=bundle())])
def refinement():return [op('assets.tile-animation',BUNDLE,tile='moving',frames=3,period=4,phase=1),op('assets.paint-tile-frame',BUNDLE,tile='moving',frame=1,color=2,rect=[0,0,7,7]),op('assets.paint-tile-frame',BUNDLE,tile='moving',frame=2,color=3,rect=[0,0,7,7])]
def map_operations():
 ops=[]
 for name in [MAP,NEIGHBOUR]:
  ops += [op('map.create',name,template='PalletTown',width=20,height=20,fill=0x3001),op('map.mount',name,asset=BUNDLE),op('map.stamp',name,prefab=BUNDLE+':three_lights',x=7,y=6)]
 ops.append(op('region.connect',MAP,direction='right',target=NEIGHBOUR,offset=0))
 return ops
