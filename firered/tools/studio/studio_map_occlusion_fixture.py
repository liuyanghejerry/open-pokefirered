"""Small named diagnostic map/actor scene; no production artwork."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_content_tools as content,studio_cave_mounts as mounts,studio_cave_model as model,firered_studio as studio
BUNDLE='occlusion_probe';MAP='Custom_Occlusion';CAVE='Custom_Cave_Mounts'
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def bundle():
 refs=lambda tile:[dict(tile=tile,flip_x=i%2==1,flip_y=i>1)for i in range(4)]
 return dict(version=1,id=BUNDLE,name='遮挡诊断',palette=['#000000','#367b46','#e34936','#d647d7','#4279df']+['#ffffff']*11,tiles=[dict(id='ground',name='地面',pixels=[1]*64),dict(id='canopy',name='条纹上层',pixels=[2 if i%8<4 else 0 for i in range(64)])],metatiles=[dict(id=id,name=id,tiles=refs('ground')+refs('canopy'),layer=layer,collision=0,elevation=3,behavior=0)for id,layer in [('normal',1),('covered',1),('split',2)]],prefabs=[dict(id=id,name=id,width=1,height=1,cells=[id])for id in ['normal','covered','split']],sprites=[dict(id=id,name=id,width=32,height=48,fps=6,frames=[[ink if 1<=i%32<31 and 1<=i//32<47 else 0 for i in range(32*48)]])for id,ink in [('actor',3),('other',4)]])
def seed():
 doc=content.read_target('maps',CAVE)['value']['source_document'];events=studio.read_map(CAVE)['events'];protected=set(mounts.anchors(doc))|{(e['x'],e['y'])for k in ('objects','warps','coord_events','bg_events')for e in events.get(k,[])};pairs=[]
 for y in range(doc['height']-1):
  for x in range(2,doc['width']-2):
   if all(doc['terrain'][y+i][x] in model.FLOORS and (x,y+i)not in protected and doc.get('props',['-'*doc['width']]*doc['height'])[y+i][x]=='-'for i in (0,1)) and all(abs(x-a)>3 or abs(y-b)>3 for a,b in pairs):pairs.append((x,y))
   if len(pairs)==3:break
  if len(pairs)==3:break
 assert len(pairs)==3,pairs
 ops=[op('assets.replace',BUNDLE,value=bundle()),op('text.create','Studio_Occlusion_Text',value='Layer test.$'),op('script.dialogue','Studio_Occlusion_Script',text='Studio_Occlusion_Text'),op('map.create',MAP,template='PalletTown',width=20,height=18,fill=0x3001),op('map.mount',MAP,asset=BUNDLE),op('map.mount',CAVE,asset=BUNDLE)]
 for name,positions in [(MAP,[(4,5),(8,5),(12,5)]),(CAVE,pairs)]:
  for i,((x,y),mt)in enumerate(zip(positions,['normal','covered','split'])):
   ops += [op('map.stamp',name,prefab=BUNDLE+':'+mt,x=x,y=y),op('npc.create',name,local_id='LOCALID_OCCLUSION_'+str(i),graphics_id='OBJ_EVENT_GFX_BOY',x=x,y=y+1,script='Studio_Occlusion_Script',movement_type='MOVEMENT_TYPE_FACE_DOWN'),op('npc.bind-ow',name,local_id='LOCALID_OCCLUSION_'+str(i),asset=BUNDLE,sprite='actor')]
 ops += [op('npc.create',MAP,local_id='LOCALID_OCCLUSION_TIE',graphics_id='OBJ_EVENT_GFX_BOY',x=5,y=6,script='Studio_Occlusion_Script',movement_type='MOVEMENT_TYPE_FACE_DOWN'),op('npc.bind-ow',MAP,local_id='LOCALID_OCCLUSION_TIE',asset=BUNDLE,sprite='other')]
 return dict(operations=ops),dict(ordinary=[(4,5),(8,5),(12,5)],source=pairs)
def refinement():return dict(operations=[op('assets.metatile-properties',BUNDLE,metatiles=['normal'],changes=dict(layer=0)),op('map.mount',MAP,asset=BUNDLE),op('map.mount',CAVE,asset=BUNDLE)])
