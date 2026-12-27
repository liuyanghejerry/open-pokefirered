"""Stable native ferry port identities and authored, guarded arrival positions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
PORT_IDS=('VERMILION_CITY','ONE_ISLAND','TWO_ISLAND','THREE_ISLAND','FOUR_ISLAND','FIVE_ISLAND','SIX_ISLAND','SEVEN_ISLAND','CINNABAR_ISLAND','NAVEL_ROCK','BIRTH_ISLAND')
def identity(key):
 if not isinstance(key,str) or not key.isascii() or not key.isdigit() or str(int(key))!=key or not 0<=int(key)<=126:raise ValueError('渡轮港口编号需要为规范整数 0–126；新编号从11开始')
def retired(studio):return studio.table_root('ferry-ports')[2].get('retired',[])
def read(studio,key):
 identity(key);p,raw,_,source=studio.table_root('ferry-ports')
 return dict(value=copy.deepcopy(source.get(key)),revision=studio.revision(raw) if key in source or int(key) in retired(studio) else 'new',source=str(p.relative_to(studio.ROOT)),choices=dict(retired=retired(studio),maps=list(studio.map_registry()),port=PORT_IDS[int(key)] if int(key)<11 else 'STUDIO_PORT_'+key),resources=dict(cards=[]))
def validate(studio,key,value,overrides=None):
 identity(key)
 if int(key) in retired(studio):raise ValueError('港口编号已删除并保留，不能复用：'+key)
 if not isinstance(value,dict) or set(value)!={'name','map','x','y'}:raise ValueError('港口需要 name、map、x、y')
 if int(key)<8 or int(key)>=11:
  name=value['name']
  if not isinstance(name,str) or not 1<=len(name)<=14 or not re.fullmatch(r"[A-Za-z0-9 .'-]+",name) or not name.strip():raise ValueError('港口菜单名称需要 1–14 个可显示的英文字符')
  charmap=json.loads((studio.ROOT/'assets/font/charmap.json').read_text());widths=(studio.ROOT/'assets/font/latin_widths.bin').read_bytes()
  if any(c not in charmap for c in name) or sum(widths[charmap[c]]+1 for c in name)>80:raise ValueError('港口菜单名称超过 80 像素或包含不支持的字符')
 elif value['name'] is not None:raise ValueError('此特殊目的地不占原作菜单行，name 必须保留 null')
 name=value['map']
 if not isinstance(name,str):raise ValueError('港口需要靠岸地图标识')
 layout=studio.studio_heal_locations.layout(studio,name,overrides or {})
 x,y=value['x'],value['y']
 if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:raise ValueError('渡轮靠岸落点超出地图范围：'+name)
 if layout['blocks'][y*layout['width']+x]&0xC00:raise ValueError('渡轮靠岸落点不能位于阻挡图块：'+name)
 return value
def effective(studio,overrides=None):
 rows=copy.deepcopy(studio.table_root('ferry-ports')[3])
 for (table,key),value in (overrides or {}).items():
  if table=='ferry-ports':
   if studio.studio_record_removal.pending(value):rows.pop(key,None)
   else:rows[key]=value
 return rows
def validate_scopes(studio,overrides):
 if not any(table in ('maps','ferry-ports') for table,key in overrides):return
 changed={key for table,key in overrides if table=='maps'}
 for key,value in effective(studio,overrides).items():
  if ('ferry-ports',key) in overrides or value.get('map') in changed:validate(studio,key,value,overrides)
def save(studio,key,value,expected,overrides=None):
 current=read(studio,key)
 if expected!=current['revision']:raise FileExistsError('渡轮港口配置已变化，请重新载入')
 if current['value'] is None and int(key)<11:raise ValueError('新港口编号从11开始，原作编号不能重建')
 validate(studio,key,value,overrides);p,raw,doc,source=studio.table_root('ferry-ports');source[key]=copy.deepcopy(value)
 return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))
