"""Compile editable particle sequences to the native animation interpreter."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re
from pathlib import Path
from functools import lru_cache

# Independent sprite callbacks; each has a finite native lifetime with these
# parameters. Keep arbitrary callback operands out of the authoring contract.
PRESETS={
 'hit':dict(name='命中闪光',command=['createsprite','gBasicHitSplatSpriteTemplate',1,2,-8,0,1,2]),
 'ember':dict(name='火花',command=['createsprite','gLargeFlameScatterSpriteTemplate',1,2,0,0,30,30,-1,0]),
 'sparkle':dict(name='闪烁',command=['createsprite','gEyeSparkleSpriteTemplate',0,0,-16,-8]),
}

PALETTE_SCOPES={'attacker':('施术者',2),'target':('目标',4),'attacker_partner':('施术者队友（双打）',8),'target_partner':('目标队友（双打）',16),'field':('战场地形',1),'background':('效果背景',96)}

@lru_cache(maxsize=1)
def backgrounds():
    return {row['id']:row['name'] for row in json.loads((Path(__file__).resolve().parents[2]/'assets/move_anim_bgs.json').read_text())}

def schema(assets=None):
    sprites=[dict(asset=b['id'],sprite=s['id'],name=b['name']+' / '+s['name'],width=s['width'],height=s['height'],frames=len(s['frames'])) for b in (assets or {}).get('tilesets',[]) for s in b.get('sprites',[])]
    return dict(palette=dict(scopes={k:v[0] for k,v in PALETTE_SCOPES.items()},start=[0,16],end=[0,16],delay=[0,30]),backgrounds=[dict(id=id,name=name) for id,name in backgrounds().items()],sprites=sprites,custom_particle=dict(x=[-128,128],y=[-128,128],duration=[1,600],frame_ticks=[1,60]),presets={k:v['name'] for k,v in PRESETS.items()},max_steps=64,max_delay=600,max_total_delay=3600)

def compile(steps,assets=None):
    if not isinstance(steps,list) or not 1<=len(steps)<=64:raise ValueError('动画需要1–64个步骤')
    result=[];total=0
    for step in steps:
        if not isinstance(step,dict):raise ValueError('动画步骤需要对象')
        kind=step.get('kind')
        if kind=='particle':
            if set(step)!={'kind','preset','side'} or not isinstance(step['preset'],str) or step['preset'] not in PRESETS or step['side'] not in ('attacker','target'):raise ValueError('动画粒子或锚点无效')
            cmd=copy.deepcopy(PRESETS[step['preset']]['command']);cmd[2]=0 if step['side']=='attacker' else 1
            if step['preset']=='hit':cmd[6]=cmd[2]  # Hit callback selects its anchor from argv[2].
            result.append(cmd)
        elif kind=='custom_particle':
            if set(step)!={'kind','asset','sprite','side','x','y','duration','frame_ticks'}:raise ValueError('自制粒子字段不完整')
            if not isinstance(step['asset'],str) or not isinstance(step['sprite'],str):raise ValueError('自制粒子素材标识无效')
            if step['side'] not in ('attacker','target'):raise ValueError('自制粒子锚点无效')
            for key,lo,hi in [('x',-128,128),('y',-128,128),('duration',1,600),('frame_ticks',1,60)]:
                if type(step[key]) is not int or not lo<=step[key]<=hi:raise ValueError(f'自制粒子 {key} 超出范围')
            sprite=next((s for b in (assets or {}).get('tilesets',[]) if b['id']==step['asset'] for s in b.get('sprites',[]) if s['id']==step['sprite']),None)
            if sprite is None:raise ValueError('自制粒子引用的像素精灵不存在：'+step['asset']+'/'+step['sprite'])
            if ':' in step['asset'] or ':' in step['sprite']:raise ValueError('自制粒子标识不能含冒号')
            result.append(['createsprite',f"StudioSprite:{step['asset']}:{step['sprite']}:{step['frame_ticks']}",0 if step['side']=='attacker' else 1,2,step['x'],step['y'],step['duration']])
        elif kind=='palette':
            if set(step)!={'kind','scope','color','start','end','delay'}:raise ValueError('变色步骤字段不完整')
            if not isinstance(step['scope'],str) or step['scope'] not in PALETTE_SCOPES:raise ValueError('变色对象无效')
            if not isinstance(step['color'],str) or not re.fullmatch(r'#[0-9a-fA-F]{6}',step['color']):raise ValueError('变色颜色需要 #RRGGBB')
            for key,hi in [('start',16),('end',16),('delay',30)]:
                if type(step[key]) is not int or not 0<=step[key]<=hi:raise ValueError(f'变色 {key} 超出范围')
            channels=[int(step['color'][i:i+2],16)>>3 for i in (1,3,5)]
            color=channels[0]|channels[1]<<5|channels[2]<<10
            total+=2*(abs(step['end']-step['start'])+2)*(step['delay']+1)+16
            result.extend([['waitforvisualfinish'],['createsprite','gSimplePaletteBlendSpriteTemplate',0,5,PALETTE_SCOPES[step['scope']][1],step['delay'],step['start'],step['end'],color],['waitforvisualfinish']])
        elif kind=='background':
            if set(step)!={'kind','id','fade'} or type(step['id']) is not int or step['id'] not in backgrounds() or type(step['fade']) is not bool:raise ValueError('背景或过渡类型无效')
            if step['fade']:
                result.append(['restorebg'] if step['id']==0 else ['fadetobg',step['id']])
                result.append(['waitbgfadein'])
            else:result.append(['changebg',step['id']])
        elif kind=='delay':
            if set(step)!={'kind','frames'} or type(step['frames']) is not int or not 1<=step['frames']<=600:raise ValueError('动画延时需要1–600帧')
            total+=step['frames'];result.append(['delay',step['frames']])
        elif kind=='wait':
            if set(step)!={'kind'}:raise ValueError('等待粒子步骤含未知字段')
            result.append(['waitforvisualfinish'])
        else:raise ValueError('未知动画步骤')
    if total>3600:raise ValueError('动画总延时与变色耗时不能超过3600帧预算')
    cleanup=[]
    if any(s['kind']=='palette' for s in steps):
        cleanup=[['createsprite','gSimplePaletteBlendSpriteTemplate',0,5,127,0,0,0,0],['waitforvisualfinish']]
    return result+[['waitforvisualfinish']]+cleanup+([['changebg',0]] if any(s['kind']=='background' for s in steps) else [])+[['end']]

def register(root,state,row):
    doc=state['docs'][root/'assets/move_anims.json']
    index=next(i for i,r in enumerate(state['tables']['moves']) if r['name']==row['name'])
    label=f'Studio_MoveSequence_{index}'
    doc['labels'][label]=compile(row['animation_steps'],state['assets'])
    return dict(id=index,entry=label)

def validate_references(root,assets,rows=None):
    if rows is None:
        import json
        path=root/'assets/pokedex.json'
        if not path.exists():return
        rows=json.loads(path.read_text())['moves']
    for row in rows:
        if 'animation_steps' in row:compile(row['animation_steps'],assets)

def preview(steps,assets=None):
    import studio_assets
    assets=assets or dict(tilesets=[])
    if not isinstance(assets,dict) or not isinstance(assets.get('tilesets'),list) or len(assets['tilesets'])>64:raise ValueError('动画预览素材库无效')
    ids=set()
    for bundle in assets['tilesets']:
        studio_assets.validate(bundle)
        if bundle['id'] in ids:raise ValueError('动画预览素材集重复')
        ids.add(bundle['id'])
    commands=compile(steps,assets)
    needed={(s['asset'],s['sprite']) for s in steps if s['kind']=='custom_particle'}
    selected=[]
    for b in assets['tilesets']:
        sprites=[{k:copy.deepcopy(s[k]) for k in ('id','width','height','frames')} for s in b.get('sprites',[]) if (b['id'],s['id']) in needed]
        if sprites:selected.append(dict(id=b['id'],palette=b['palette'],sprites=sprites))
    return dict(commands=commands,assets=dict(tilesets=selected))
