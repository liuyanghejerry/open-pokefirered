"""Editable existing Game Corner counters; numeric identities and currency remain intact."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
KINDS=('mons','tms','items')
NATIVE={'mons':['ABRA','CLEFAIRY','DRATINI','SCYTHER','PORYGON'],'tms':['TM13','TM23','TM24','TM30','TM35'],'items':['SMOKE_BALL','MIRACLE_SEED','CHARCOAL','MYSTIC_WATER','YELLOW_FLUTE']}
def ordered(value,kind):
 rows=value.get(kind,{})
 return value.get('order',{}).get(kind,[k for k in NATIVE[kind] if k in rows]+sorted(set(rows)-set(NATIVE[kind])))
def normalize(value):
 value=copy.deepcopy(value);value['order']={kind:ordered(value,kind) for kind in KINDS};return value
def validate(studio,value,extra_species=(),extra_items=()):
 if not isinstance(value,dict) or set(value)!={*KINDS,'order'}:raise ValueError('奖品需要 mons/tms/items/order')
 if not isinstance(value['order'],dict) or set(value['order'])!=set(KINDS):raise ValueError('缺少三类奖品顺序')
 species={r['name'] for r in studio.table_root('species')[3] if not r.get('studio_retired')}|set(extra_species)
 items={r['name']:r for r in studio.table_root('items')[3] if not r.get('studio_retired')}
 for item in extra_items:
  if isinstance(item,dict):items[item['name']]=item
 def coins(n):
  if type(n) is not int or not 1<=n<=9999:raise ValueError('奖品价格需要 1–9999 代币')
 for kind in KINDS:
  rows=value[kind];order=value['order'][kind]
  if not isinstance(rows,dict) or len(rows)>7:raise ValueError('每个柜台最多七种奖品')
  if not isinstance(order,list) or any(not isinstance(k,str) for k in order) or len(set(order))!=len(order) or set(order)!=set(rows):raise ValueError('奖品顺序必须恰好包含各项且不重复')
  for key,row in rows.items():
   if kind=='mons':
    if key=='NONE' or key not in species:raise ValueError('奖品宝可梦不存在或已退役：'+str(key))
    if not isinstance(row,dict) or set(row)!={'coins','level'}:raise ValueError('宝可梦奖品需要 coins 和 level')
    coins(row['coins'])
    if type(row['level']) is not int or not 1<=row['level']<=100:raise ValueError('奖品宝可梦等级需要 1–100')
   else:
    if key=='NONE' or key not in items:raise ValueError('奖品道具不存在或已退役：'+str(key))
    if kind=='tms' and not items[key].get('teach'):raise ValueError('技能机柜台需要可教学招式的道具')
    coins(row)
 return value
def read(studio,key):
 path,raw,doc,rows=studio.table_root('prizes')
 value=normalize(rows[key]) if key in rows else None;choices=studio.field_choices()
 return dict(value=value,revision=studio.revision(raw) if key in rows else 'new',source=str(path.relative_to(studio.ROOT)),choices=dict(species=[s for s in choices['species'] if s!='NONE'],item=[r['name'] for r in studio.table_root('items')[3] if r['name']!='NONE' and not r.get('studio_retired')],tm=[r['name'] for r in studio.table_root('items')[3] if r.get('teach') and not r.get('studio_retired')]),resources=studio.studio_resources.record_resources(studio.ROOT,'prizes',key,value) if value else dict(cards=[]))

def validate_scopes(studio,overrides):
 if not any(table in ('prizes','events') for table,key in overrides):return
 path=studio.ROOT/'assets/prizes.json'
 import json
 prizes=json.loads(path.read_text()) if path.exists() else {}
 for (table,key),value in overrides.items():
  if table=='prizes':
   if studio.studio_record_removal.pending(value):prizes.pop(key,None)
   else:prizes[key]=value
 maps=(set(studio.map_registry())|{key for table,key in overrides if table=='maps'}) if any(table=='prizes' for table,key in overrides) else set()
 removed={key for (table,key),v in overrides.items() if table=='maps' and studio.studio_record_removal.pending(v)}
 for (table,key),value in overrides.items():
  if table=='prizes' and (key not in maps or key in removed):raise ValueError('奖品配置需要存在的地图，不能与删除地图同时编辑')
  if table=='events' and isinstance(value,dict):
   for npc in value.get('objects',[]):
    kind=npc.get('prize_counter')
    if kind is not None and (kind not in KINDS or key not in prizes):raise ValueError('奖品柜台需要有效类型和同地图奖品配置')

def save(studio,key,value,expected,overrides=None):
 path,raw,doc,rows=studio.table_root('prizes')
 current=studio.revision(raw) if key in rows else 'new'
 if current!=expected:raise FileExistsError('奖品配置已变化，请重新预览')
 validate(studio,value);validate_scopes(studio,{**(overrides or {}),('prizes',key):value})
 rows[key]=value;import json
 return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))
