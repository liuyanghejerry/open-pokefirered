"""Distinct-color test assets for the linked resource pipeline; never formal game art."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
MAP='Custom_Linked_Art';BUNDLE='linked_preview';SPECIES='STUDIO_PREVIEW_MON';ITEM='STUDIO_PREVIEW_ITEM';TRAINER='STUDIO_PREVIEW_TRAINER';SCRIPT='Studio_Preview_Battle'
def bundle():
 def sprite(id,w,h,ink):return dict(id=id,name=id,width=w,height=h,frames=[[ink]*(w*h)],fps=6)
 return dict(version=1,id=BUNDLE,name='Linked preview fixture',palette=['#000000','#ff0000','#00ff00','#0000ff','#ffff00']+['#000000']*11,tiles=[],metatiles=[],prefabs=[],sprites=[sprite('portrait',64,64,1),sprite('mon',64,64,2),sprite('item',24,24,3),sprite('ow',16,32,4)])
def plan():
 import studio_ow
 def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 ops=[op('map.create',MAP,template='PalletTown',width=12,height=10,fill=12289),op('assets.replace',BUNDLE,value=bundle()),op('species.create',SPECIES,template='RATTATA',changes=dict(front_sprite=studio_ow.name(BUNDLE,'mon'))),op('item.create',ITEM,template='POTION'),op('item.bind-art',ITEM,asset=BUNDLE,sprite='item'),op('trainer.create',TRAINER,template='YOUNGSTER_BEN',name='PREVIEW',party=[dict(species=SPECIES,level=6,iv=0,moves=['TACKLE'],held_item=ITEM)]),op('trainer.bind-art',TRAINER,asset=BUNDLE,sprite='portrait')]
 for id,text in [('Studio_Preview_Intro','Preview battle.$'),('Studio_Preview_Defeat','Nice preview.$'),('Studio_Preview_After','Thanks.$')]:ops.append(op('text.create',id,value=text))
 ops += [op('script.trainer',SCRIPT,trainer=TRAINER,intro='Studio_Preview_Intro',defeat='Studio_Preview_Defeat',after='Studio_Preview_After'),op('npc.create',MAP,local_id='LOCALID_PREVIEW',graphics_id='OBJ_EVENT_GFX_BOY',x=5,y=4,script=SCRIPT),op('npc.bind-ow',MAP,local_id='LOCALID_PREVIEW',asset=BUNDLE,sprite='ow')]
 return dict(operations=ops)
