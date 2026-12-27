"""Guarded graph removal; native ports protected and retired port IDs reserved."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
MARKER={'_studio_delete':True}
FERRY_SPECIALS={'DrawStudioFerryDestinationMenu','DrawSeagallopDestinationMenu','DoSeagallopFerryScene','GetSeagallopNumber'}

def existing(studio,table,key):
 if table=='ferry-ports':
  studio.studio_ferry_ports.identity(key)
  if int(key)<11:raise ValueError('原作港口不能删除')
 else:studio.studio_ferry_routes.identity(studio,key)
 rows=studio.table_root(table)[3]
 if key not in rows:raise ValueError('只能删除已保存的港口或航线')
 return rows[key]

def programs(studio,overrides):
 result={}
 for table in studio.studio_script_flow.TABLES:
  _,_,doc,rows=studio.table_root(table);rows=copy.deepcopy(rows)
  for (t,key),value in overrides.items():
   if t==table:
    if studio.studio_record_removal.pending(value):rows.pop(key,None)
    else:rows[key]=value
  for key,value in rows.items():result[table+':'+key]=value
  for key,value in doc.get('engine',{}).get('scripts',{}).items():result['engine:'+table+':'+key]=value
 return result

def literal(value):
 if isinstance(value,str) and re.fullmatch(r'(?:[0-9]+|0[xX][0-9a-fA-F]+)',value):return int(value,16 if value.lower().startswith('0x') else 10)
 return None

def special_name(op,args):
 return args[0] if op=='special' and args else args[1] if op=='specialvar' and len(args)>1 else None

def script_references(studio,overrides):
 """Only typed ferry operands, never unrelated numbers in maps/items/flags."""
 entries=programs(studio,overrides);labels={label:(key,commands) for key,value in entries.items() for label,commands in value.get('stmts',{}).items()}
 relevant={label for label,(_,rows) in labels.items() if any(special_name(op,args) in FERRY_SPECIALS for op,args in rows)}
 def target(op,args):return args[-1] if args and (op in ('call','goto') or op.startswith(('call_if_','goto_if_'))) else None
 changed=True
 while changed:
  changed=False
  for label,(_,rows) in labels.items():
   if label not in relevant and any(target(op,args) in relevant for op,args in rows):relevant.add(label);changed=True
 ports=[];pairs=[]
 for label in relevant:
  key,rows=labels[label];known={}
  for i,(op,args) in enumerate(rows):
   if op in ('setvar','copyvar','setorcopyvar') and len(args)==2 and args[0] in ('VAR_0x8004','VAR_0x8006'):
    value=literal(args[1]) if op in ('setvar','setorcopyvar') else None
    known[args[0]]=value
    if value is not None:ports.append((value,f'{key}/{label}[{i}] {args[0]}'))
   if special_name(op,args)=='DoSeagallopFerryScene' or target(op,args) in relevant:
    a,b=known.get('VAR_0x8004'),known.get('VAR_0x8006')
    if a is not None and b is not None:pairs.append((f'{a}:{b}',f'{key}/{label}[{i}]'))
 return ports,pairs

def references(studio,table,key,overrides=None):
 existing(studio,table,key);overrides=overrides or {};ports,pairs=script_references(studio,overrides)
 if table=='ferry-routes':return sorted({source for pair,source in pairs if pair==key})
 found=[source for port,source in ports if port==int(key)]
 for route in studio.studio_ferry_routes.effective(studio,overrides):
  if key in route.split(':'):found.append('ferry-routes:'+route)
 return sorted(set(found))

def validate(studio,table,key,value,overrides=None):
 if value!=MARKER:raise ValueError('无效渡轮删除草稿')
 refs=references(studio,table,key,overrides)
 if refs:raise ValueError('渡轮内容仍被引用，请同组迁移航线或船员剧情：\n'+'\n'.join(refs[:30]))

def validate_script_refs(studio,overrides):
 changed={t+':'+key for t,key in overrides if t in studio.studio_script_flow.TABLES}
 deleting={int(key) for (t,key),v in overrides.items() if t=='ferry-ports' and studio.studio_record_removal.pending(v)}
 if not changed and not deleting:return
 retired=set(studio.studio_ferry_ports.retired(studio))|deleting
 if not retired:return
 ports,_=script_references(studio,overrides)
 for port,source in ports:
  if port in retired and (deleting or any(source.startswith(key+'/') for key in changed)):raise ValueError('剧情引用已删除或待删除的港口：'+str(port)+' · '+source)

def save(studio,table,key,value,expected,overrides=None):
 p,raw,doc,rows=studio.table_root(table)
 if studio.revision(raw)!=expected:raise FileExistsError('渡轮删除目标已变化，请重新预览')
 validate(studio,table,key,value,overrides);del rows[key]
 if table=='ferry-ports':doc['retired']=sorted(set(doc.get('retired',[]))|{int(key)})
 return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)
