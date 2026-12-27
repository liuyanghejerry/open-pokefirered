"""Static shared ferry menu captions; row meanings and source metadata stay stable."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,re

FIELDS={'other':'其他目的地','exit':'退出航行'}

def identity(key):
 if key!='overview':raise ValueError('渡轮菜单文案目标必须为 overview')

def read(studio,key):
 identity(key);p,raw,doc,_=studio.table_root('ferry-menu')
 return dict(value={k:doc[k] for k in FIELDS},revision=studio.revision(raw),source=str(p.relative_to(studio.ROOT)),choices=dict(labels=FIELDS),resources=dict(cards=[]))

def validate(studio,value):
 if not isinstance(value,dict) or set(value)!=set(FIELDS):raise ValueError('渡轮菜单文案需要 other 和 exit')
 charmap=json.loads((studio.ROOT/'assets/font/charmap.json').read_text());widths=(studio.ROOT/'assets/font/latin_widths.bin').read_bytes()
 for key,text in value.items():
  if not isinstance(text,str) or not re.fullmatch(r"[A-Za-z0-9 .'-]{1,14}",text) or not text.strip():raise ValueError(FIELDS[key]+'需要1–14个可显示英文字符')
  if any(c not in charmap for c in text) or sum(widths[charmap[c]]+1 for c in text)>80:raise ValueError(FIELDS[key]+'超过80像素或包含不支持字符')
 return value

def save(studio,key,value,expected):
 identity(key);validate(studio,value);p,raw,doc,_=studio.table_root('ferry-menu')
 if studio.revision(raw)!=expected:raise FileExistsError('渡轮菜单文案已变化，请重新载入')
 doc.update(value)
 return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)
