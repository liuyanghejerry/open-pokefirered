"""Directed authored ferry graph, independent of original ticket menus."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json
import studio_ferry_conditions as conditions

def identity(studio,key):
 if not isinstance(key,str) or len(key.split(':'))!=2:raise ValueError('航线标识需要 起点编号:终点编号')
 a,b=key.split(':');studio.studio_ferry_ports.identity(a);studio.studio_ferry_ports.identity(b)
 if a==b:raise ValueError('航线不能通往同一港口')
 return a,b

def read(studio,key):
 identity(studio,key);p,raw,_,source=studio.table_root('ferry-routes')
 return dict(value=copy.deepcopy(source.get(key)),revision=studio.revision(raw) if key in source else 'new',source=str(p.relative_to(studio.ROOT)),choices=dict(ports=[dict(id=k,**v) for k,v in studio.studio_ferry_ports.effective(studio).items()],item=conditions.items(studio)),resources=dict(cards=[]))

def validate(studio,key,value,overrides=None):
 a,b=identity(studio,key)
 if not isinstance(value,dict) or set(value)-{'eastbound','number','requirements'} or not {'eastbound','number'}<=set(value) or type(value['eastbound']) is not bool or type(value['number']) is not int or not 1<=value['number']<=99:raise ValueError('航线需要 eastbound 布尔值和1–99的船号 number，可选 requirements')
 conditions.validate(studio,value.get('requirements',[]),overrides)
 ports=studio.studio_ferry_ports.effective(studio,overrides)
 if a not in ports or b not in ports:raise ValueError('航线起点或终点港口不存在')
 return value

def effective(studio,overrides=None):
 rows=copy.deepcopy(studio.table_root('ferry-routes')[3])
 for (table,key),value in (overrides or {}).items():
  if table=='ferry-routes':
   if studio.studio_record_removal.pending(value):rows.pop(key,None)
   else:rows[key]=value
 return rows

def validate_scopes(studio,overrides):
 if any(t in ('ferry-routes','ferry-ports','items') for t,k in overrides):
  for key,value in effective(studio,overrides).items():validate(studio,key,value,overrides)
 # Template entry origins must resolve against the final registry.
 for (table,key),value in overrides.items():
  if table not in studio.studio_script_flow.TABLES or not isinstance(value,dict) or studio.studio_record_removal.pending(value):continue
  for label,commands in value.get('stmts',{}).items():
   if any(op=='special' and args==['DrawStudioFerryDestinationMenu'] for op,args in commands):
    ports=studio.studio_ferry_ports.effective(studio,overrides)
    origins=[args[1] for op,args in commands if op=='setvar' and len(args)==2 and args[0]=='VAR_0x8004']
    if len(origins)!=1 or origins[0] not in ports:raise ValueError('自制渡轮菜单需要一个有效的固定起点港口')

 import studio_ferry_removal
 studio_ferry_removal.validate_script_refs(studio,overrides)

def save(studio,key,value,expected,overrides=None):
 current=read(studio,key)
 if expected!=current['revision']:raise FileExistsError('渡轮航线已变化，请重新载入')
 validate(studio,key,value,overrides);p,raw,doc,source=studio.table_root('ferry-routes');source[key]=copy.deepcopy(value)
 return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))

def script(studio,name,args):
 if set(args)!={'origin','question','cancel'}:raise ValueError('渡轮剧情需要 origin、question 和 cancel 文本标签')
 studio.studio_ferry_ports.identity(str(args['origin']))
 for label in (name,name+'_Cancel',args['question'],args['cancel']):studio.validate_text_label(label)
 return dict(gap=None,runnable=True,studio_flow=True,stmts={name:[['lock',[]],['faceplayer',[]],['msgbox',[args['question'],'MSGBOX_DEFAULT']],['setvar',['VAR_0x8004',str(args['origin'])]],['special',['DrawStudioFerryDestinationMenu']],['waitstate',[]],['goto_if_eq',['VAR_RESULT','127',name+'_Cancel']],['copyvar',['VAR_0x8006','VAR_RESULT']],['special',['DoSeagallopFerryScene']],['waitstate',[]],['release',[]],['end',[]]],name+'_Cancel':[['msgbox',[args['cancel'],'MSGBOX_DEFAULT']],['release',[]],['end',[]]]})
