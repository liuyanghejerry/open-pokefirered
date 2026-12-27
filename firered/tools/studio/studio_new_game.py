"""New-game content settings, separate from saved player state and MVP checkpoints."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re,functools
from pathlib import Path
FIELDS={'enabled','intro','identity','spawn','money','coins','party','bag','pc_items','story','storage_boxes'}
def default_boxes():return [dict(name='BOX'+str(i+1),wallpaper=i%4) for i in range(14)]
@functools.lru_cache(maxsize=8)
def _wallpaper_choices(stamps):
 from PIL import Image
 import studio_art_sources,studio_resources
 return [dict(id=i,name=n,label=studio_art_sources.LABELS['storage_wallpaper_'+n],image=studio_resources.png(Image.frombytes('RGBA',(160,144),Path(path).read_bytes()))) for i,(n,path,mtime,size) in enumerate(stamps)]
def wallpaper_choices(studio):
 import studio_screen_art
 stamps=[]
 for n in studio_screen_art.WALLPAPER_NAMES:
  p=(studio.ROOT/'assets/pokemon_storage/wallpapers'/f'{n}.bin').resolve();s=p.stat();stamps.append((n,str(p),s.st_mtime_ns,s.st_size))
 return copy.deepcopy(_wallpaper_choices(tuple(stamps)))
def identity(key):
 if key!='overview':raise ValueError('开局配置目标应为 overview')
def story_choices(studio):
 flags=json.loads((studio.ROOT/'assets/flags.json').read_text())['flags']
 variables=set()
 for file in ('objects.json','map_scripts.json','triggers.json'):
  path=studio.ROOT/'assets/scripts'/file
  if path.exists():variables.update(re.findall(r'\bVAR_[A-Za-z0-9_]+\b',path.read_text()))
 return flags,sorted(v for v in variables if persistent_var(v))
def persistent_var(value):
 return bool(re.fullmatch(r'VAR_[A-Za-z0-9_]+',value)) and not value.startswith(('VAR_TEMP_','VAR_0x8','VAR_FACING')) and value not in ('VAR_RESULT','VAR_LAST_TALKED')
def validate_story(studio,value):
 if not isinstance(value,dict) or set(value)!={'flags','vars'}:raise ValueError('初始剧情需要 flags 和 vars')
 flags,variables=story_choices(studio)
 for field,prefix,known in [('flags','FLAG_',flags),('vars','VAR_',variables)]:
  rows=value[field];seen=set()
  if not isinstance(rows,list) or len(rows)>256:raise ValueError('每类初始剧情最多256项')
  for row in rows:
   if not isinstance(row,dict) or set(row)!={'name','value'} or not isinstance(row['name'],str):raise ValueError('初始剧情行需要 name 和 value')
   key=row['name'];custom=bool(re.fullmatch(prefix+r'STUDIO_[A-Z0-9_]+',key))
   if key not in known and not custom:raise ValueError('未知初始剧情标识：'+key)
   if field=='flags':
    if key.startswith('FLAG_TEMP_'):raise ValueError('初始剧情不能使用临时标记')
    if type(row['value'])is not bool:raise ValueError('剧情标记需要布尔值')
    physical=flags.get(key,key)
   else:
    if not persistent_var(key):raise ValueError('初始剧情只能设置持久变量')
    integer(row['value'],0,65535);physical=key
   if physical in seen:raise ValueError('初始剧情标识重复或别名冲突：'+key)
   seen.add(physical)
def read(studio,key):
 identity(key);p,raw,_,value=studio.table_root('new-game');flags,variables=story_choices(studio)
 value=copy.deepcopy(value);value.setdefault('storage_boxes',default_boxes())
 wallpapers=wallpaper_choices(studio)
 return dict(value=value,revision=studio.revision(raw),source=str(p.relative_to(studio.ROOT)),choices=dict(wallpapers=wallpapers,flags=sorted(k for k in flags if not k.startswith('FLAG_TEMP_')),vars=variables,maps=list(studio.map_registry()),species=[s['name'] for s in studio.table_root('species')[3] if s['name']!='NONE' and not s.get('studio_retired')],moves=[m['name'] for m in studio.table_root('moves')[3] if m['name']!='NONE' and not m.get('studio_retired')],items=[i['name'] for i in studio.table_root('items')[3] if i['name']!='NONE' and not i.get('studio_retired')]),resources=dict(cards=[]))
def integer(n,lo,hi):
 if type(n)is not int or not lo<=n<=hi:raise ValueError(f'数值需要 {lo}–{hi} 的整数')
def name(studio,s):
 if not isinstance(s,str) or not 1<=len(s)<=7 or s!=s.strip() or any(ord(c)<32 for c in s):raise ValueError('开局名字需要1–7个单行字符，不含首尾空格')
 cm=json.loads((studio.ROOT/'assets/font/charmap.json').read_text())
 if any(c not in cm for c in s):raise ValueError('名字含游戏字体不支持的字符')
def validate(studio,value,overrides=None,check_refs=True):
 overrides=overrides or {}
 if isinstance(value,dict) and 'story' not in value:
  existing=studio.table_root('new-game')[3].get('story',{})
  if existing.get('flags') or existing.get('vars'):raise ValueError('完整配置必须保留已有 story；显式空列表可清除')
 if not isinstance(value,dict) or not FIELDS-{'story','storage_boxes'}<=set(value)<=FIELDS:raise ValueError('开局配置字段不正确')
 if 'storage_boxes' not in value and studio.table_root('new-game')[3].get('storage_boxes',default_boxes())!=default_boxes():raise ValueError('完整配置必须保留已有 storage_boxes；请显式恢复原生默认值')
 boxes=value.get('storage_boxes',default_boxes())
 if not isinstance(boxes,list) or len(boxes)!=14:raise ValueError('初始存储盒需要固定14个，不改变存档槽位')
 charmap=json.loads((studio.ROOT/'assets/font/charmap.json').read_text())
 for box in boxes:
  if not isinstance(box,dict) or set(box)!={'name','wallpaper'}:raise ValueError('存储盒需要 name 和 wallpaper')
  n=box['name']
  if not isinstance(n,str) or not 1<=len(n)<=8 or n!=n.strip() or any(ord(c)<32 or c not in charmap for c in n):raise ValueError('盒名需要1–8个游戏字体支持的字符，不含首尾空格')
  integer(box['wallpaper'],0,15)
 if type(value['enabled'])is not bool or value['intro'] not in ('native','skip'):raise ValueError('请选择开局启用状态及 native/skip 开场')
 validate_story(studio,value.get('story',dict(flags=[],vars=[])))
 who=value['identity'];spawn=value['spawn']
 if not isinstance(who,dict) or set(who)!={'name','rival','female'} or type(who['female'])is not bool:raise ValueError('开局身份字段不正确')
 name(studio,who['name']);name(studio,who['rival'])
 if not isinstance(spawn,dict) or set(spawn)!={'map','x','y','facing'} or not isinstance(spawn['map'],str) or spawn['facing'] not in ('up','down','left','right'):raise ValueError('出生点需要地图、坐标和朝向')
 integer(spawn['x'],0,65535);integer(spawn['y'],0,65535);integer(value['money'],0,999999);integer(value['coins'],0,9999)
 party=value['party']
 if not isinstance(party,list) or len(party)>6:raise ValueError('初始队伍最多6只宝可梦')
 for row in party:
  if not isinstance(row,dict) or set(row)!={'species','level','moves','held_item'} or not isinstance(row['species'],str) or not isinstance(row['held_item'],str):raise ValueError('初始宝可梦需要种族、等级、招式和携带道具')
  integer(row['level'],1,100);moves=row['moves']
  if not isinstance(moves,list) or len(moves)>4 or any(not isinstance(m,str) for m in moves) or len(set(moves))!=len(moves):raise ValueError('每只宝可梦最多4个不重复招式；空列表按等级生成')
 for field,limit in [('bag',186),('pc_items',30)]:
  rows=value[field]
  if not isinstance(rows,list) or len(rows)>limit:raise ValueError('初始物品数量超出容量')
  seen=set()
  for row in rows:
   if not isinstance(row,dict) or set(row)!={'item','quantity'} or not isinstance(row['item'],str) or row['item'] in seen:raise ValueError('初始物品需要不重复的道具及数量')
   integer(row['quantity'],1,999);seen.add(row['item'])
 if not check_refs:return
 def effective(table):
  values={r['name']:r for r in studio.table_root(table)[3] if not r.get('studio_retired')}
  for (t,k),v in overrides.items():
   if t==table:
    if studio.studio_record_removal.pending(v):
     source=studio.table_root(table)[3];retired=source[int(k)]['name'] if str(k).isdigit() and int(k)<len(source) else k;values.pop(retired,None)
    elif isinstance(v,dict):values[v['name']]=v
  return values
 species=effective('species');moves=effective('moves');items=effective('items');items.pop('NONE',None)
 for row in party:
  if row['species']=='NONE' or row['species'] not in species or any(m=='NONE' or m not in moves for m in row['moves']) or row['held_item']!='NONE' and row['held_item'] not in items:raise ValueError('初始队伍引用未知或退役内容')
 for field in ('bag','pc_items'):
  if any(r['item'] not in items for r in value[field]):raise ValueError('初始物品引用未知或退役道具')
 counts={};names={r['item'] for r in value['bag']}
 for item in list(names):
  if items[item].get('pocket')=='TM_CASE':names.add('TM_CASE')
  if items[item].get('pocket')=='BERRY_POUCH':names.add('BERRY_POUCH')
 for item in names:
  pocket=items[item].get('pocket');counts[pocket]=counts.get(pocket,0)+1
 for pocket,cap in [('ITEMS',42),('KEY_ITEMS',30),('POKE_BALLS',13),('TM_CASE',58),('BERRY_POUCH',43)]:
  if counts.get(pocket,0)>cap:raise ValueError('初始背包口袋容量不足：'+pocket)
 try:studio.studio_heal_locations.landing(studio,spawn['map'],spawn['x'],spawn['y'],overrides)
 except ValueError as error:raise ValueError('出生点无效：'+str(error)) from error
 events=studio.studio_heal_locations.events(studio,spawn['map'],overrides)
 if any((n.get('x'),n.get('y'))==(spawn['x'],spawn['y']) for n in events.get('objects',[])):raise ValueError('出生点不能与NPC初始位置重叠')
 if any((w.get('x'),w.get('y'))==(spawn['x'],spawn['y']) for w in events.get('warps',[])):raise ValueError('出生点不能与出口重叠')
 return value
def validate_scopes(studio,overrides):
 current=overrides.get(('new-game','overview'))
 if current is None:
  if not any(t in ('maps','events') for t,k in overrides) or not (studio.ROOT/'assets/editor/new-game.json').exists():return
  _,_,_,current=studio.table_root('new-game')
  if not any(k==current['spawn']['map'] and t in ('maps','events') for t,k in overrides):return
 validate(studio,current,overrides)
def save(studio,key,value,expected,overrides=None):
 identity(key);validate(studio,value,overrides);p,raw,doc,_=studio.table_root('new-game')
 if studio.revision(raw)!=expected:raise FileExistsError('开局配置已变化，请重新载入')
 doc['settings']=copy.deepcopy(value);return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)
