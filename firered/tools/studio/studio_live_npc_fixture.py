"""Pending existing OW refinement and independent new OW used directly by npc.create."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
MAP='Custom_Live_Npc';BUNDLE='live_npc_art'
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def bundle(id=BUNDLE):return dict(version=1,id=id,name='待保存角色',palette=['#000000','#426fba','#e7c258','#d84ea4']+['#ffffff']*12,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='walker',name='新角色',width=16,height=32,fps=6,frames=[[1 if x%16<6 else 2 if 1<=x%16<=14 else 0 for x in range(512)]for _ in range(9)])])
def seed():return dict(operations=[op('map.create',MAP,template='PalletTown',width=20,height=18,fill=0x3001),op('assets.replace',BUNDLE,value=bundle())])
def pending():return dict(operations=[op('assets.paint-sprite',BUNDLE,sprite='walker',frame=0,color=3,rect=[1,1,5,30]),op('assets.replace','new_live_npc',value=bundle('new_live_npc')),op('text.create','Studio_Live_Npc_Text',value='Pending actor.$'),op('script.dialogue','Studio_Live_Npc_Script',text='Studio_Live_Npc_Text')])
def create_ops():
 import studio_ow
 return [op('npc.create',MAP,local_id='LOCALID_LIVE_'+str(i),graphics_id='OBJ_EVENT_GFX_'+studio_ow.name(asset,'walker').upper(),x=x,y=6,script='Studio_Live_Npc_Script',movement_type='MOVEMENT_TYPE_FACE_DOWN')for i,(asset,x)in enumerate([(BUNDLE,4),('new_live_npc',9)])]
