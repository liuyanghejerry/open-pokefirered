"""Editable field-move presentation; callback and party selection remain game logic."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json

# label, native default, inclusive range. Pixels are native 240x160 screen units.
FIELDS={
 'toss_frames':('投球准备帧数',24,0,180),
 'hold_frames':('宝可梦停留帧数',30,0,300),
 'mon_speed':('宝可梦移动速度',20,1,64),
 'scroll_speed':('横幅滚动速度',16,0,64),
 'mon_stop_x':('宝可梦停留 X',120,0,176),
 'mon_y':('宝可梦顶部 Y',80,0,96),
 'outdoor_top':('室外窗口顶部',40,0,158),
 'outdoor_bottom':('室外窗口底部',120,1,159),
 'outdoor_center':('室外窗口收合中心',80,0,158),
 'open_x_speed':('室外横向展开速度',16,1,64),
 'open_y_speed':('室外纵向展开速度',2,1,32),
 'close_y_speed':('室外收合速度',6,1,32),
 'indoor_top':('室内窗口顶部',40,0,158),
 'indoor_bottom':('室内窗口底部',120,1,159),
 'banner_speed':('室内横幅展开速度',2,1,32),
}

def defaults():return {k:v[1] for k,v in FIELDS.items()}
def identity(key):
 if key!='overview':raise ValueError('秘传技动画目标必须为 overview')
def read(studio,key):
 identity(key);p,raw,_,value=studio.table_root('field-animation')
 return dict(value=copy.deepcopy(value),revision=studio.revision(raw),source=str(p.relative_to(studio.ROOT)),choices=dict(fields={k:dict(label=v[0],default=v[1],min=v[2],max=v[3]) for k,v in FIELDS.items()},species=[r['name'] for r in studio.table_root('species')[3] if r['name']!='NONE' and not r.get('studio_retired')]),resources=dict(cards=[]))
def validate(studio,value):
 if not isinstance(value,dict) or set(value)!=set(FIELDS):raise ValueError('秘传技动画配置字段不完整或包含未知字段')
 for key,(label,_,lo,hi) in FIELDS.items():
  if type(value[key])is not int or not lo<=value[key]<=hi:raise ValueError(f'{label}需要 {lo}–{hi} 的整数')
 if not value['outdoor_top']<=value['outdoor_center']<value['outdoor_bottom']:raise ValueError('室外窗口需要 顶部 ≤ 收合中心 < 底部')
 if value['indoor_top']>=value['indoor_bottom']:raise ValueError('室内窗口顶部必须小于底部')
 return value
def save(studio,key,value,expected):
 identity(key);validate(studio,value);p,raw,doc,_=studio.table_root('field-animation')
 if studio.revision(raw)!=expected:raise FileExistsError('秘传技动画已变化，请重新载入')
 doc['settings']=copy.deepcopy(value)
 return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)
