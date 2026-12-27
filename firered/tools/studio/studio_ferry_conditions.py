"""Typed, non-consuming ferry availability requirements, evaluated as a conjunction."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re

OPS=('eq','ne','lt','le','gt','ge')

def items(studio,overrides=None):
 rows={str(i):v for i,v in enumerate(studio.table_root('items')[3])}
 for (table,key),value in (overrides or {}).items():
  if table=='items':
   key=next((i for i,v in rows.items() if v.get('name')==key),key)
   if studio.studio_record_removal.pending(value):rows.pop(key,None)
   else:rows[key]=value
 return ['ITEM_'+v['name'] for v in rows.values() if v.get('name') not in (None,'NONE') and not v.get('studio_retired')]

def validate(studio,rows,overrides=None):
 if not isinstance(rows,list) or len(rows)>16:raise ValueError('航线开放条件需要最多16项的列表')
 known=None
 for row in rows:
  if not isinstance(row,dict):raise ValueError('航线开放条件需要对象')
  kind=row.get('kind')
  if kind=='flag':
   if set(row)!={'kind','flag','value'} or not isinstance(row['flag'],str) or not re.fullmatch(r'FLAG_[A-Z0-9_]{1,120}',row['flag']) or type(row['value']) is not bool:raise ValueError('标记条件需要 FLAG_标识和布尔 value')
  elif kind=='var':
   if set(row)!={'kind','var','op','value'} or not isinstance(row['var'],str) or not re.fullmatch(r'VAR_(?:[A-Z0-9_]{1,120}|0x[0-9A-Fa-f]{4})',row['var']) or row['op'] not in OPS or type(row['value']) is not int or not 0<=row['value']<=65535:raise ValueError('变量条件需要 VAR_标识、eq/ne/lt/le/gt/ge 和0–65535的 value')
  elif kind=='item':
   if known is None:known=items(studio,overrides)
   if set(row)!={'kind','item','count'} or type(row['count']) is not int or not 1<=row['count']<=999:raise ValueError('道具条件需要有效 ITEM_标识和1–999的 count')
   if row['item'] not in known:raise ValueError('航线条件引用的道具不存在或已退役：'+str(row['item']))
  else:raise ValueError('未知航线条件类型：'+str(kind))
