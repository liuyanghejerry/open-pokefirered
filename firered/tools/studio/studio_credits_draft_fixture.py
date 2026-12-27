import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json
import firered_studio as studio,studio_credits_timeline as timeline
import studio_native_species_art_fixture as species_art

MAP='Custom_Credits_Draft';MON='DRAFT_CREDITS_MON';ASSET='credits_draft_art';PAGE='draft_credits_card'
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def value():
 def stage(kind,**kw):return dict(copy.deepcopy(timeline.TEMPLATES[kind]),**kw)
 return dict(enabled=True,commands=[stage('map',map=MAP,x=4,y=4,avatar='none',ground='none',duration=12,pan_frames=0),stage('staff',page=PAGE,duration=12),stage('mon',sprite='species:'+MON,backdrop='black',duration=12),stage('closing',duration=3,wait=True),stage('wait',duration=0,button=True)])
def plan():
 pages=copy.deepcopy(studio.read_record('credits','overview')['value']);pages['pages'].append(dict(id=PAGE,title='Draft Studio',names='\nALICE'))
 bundle=species_art.bundle();bundle['id']=ASSET;bundle['palette'][1]='#e521bc'
 return dict(operations=[op('map.create',MAP,template='PalletTown',width=12,height=10,fill=0x3001),op('assets.replace',ASSET,value=bundle),op('species.create',MON,template='RATTATA',changes=dict(base_hp=80,display='DRAFT MON')),op('species.bind-art',MON,slot='front',asset=ASSET,sprite='front'),op('credits.replace','overview',**pages),op('credits.timeline','overview',**value())])
