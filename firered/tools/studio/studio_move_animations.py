"""Isolated move-animation programs compiled into the existing interpreter database."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re

TABLE='move-animations'
TARGETS={'call':(0,),'goto':(0,),'choosetwoturnanim':(0,1),'jumpargeq':(2,),'jumpreteq':(1,),'jumpretfalse':(0,),'jumprettrue':(0,),'jumpifcontest':(0,),'jumpifmoveturn':(1,)}
TERMINAL={'end','return','goto','choosetwoturnanim'}

def schema(doc):
 commands={};symbols={}
 # Source labels remain immutable; authored programs never expand the command catalog.
 for name,body in doc['labels'].items():
  if name.startswith('StudioAnim_'):continue
  for row in body:
   op=row[0];arity=len(row)-1
   item=commands.setdefault(op,dict(min=arity,max=arity));item['min']=min(item['min'],arity);item['max']=max(item['max'],arity)
   if op in ('createsprite','createvisualtask','createsoundtask'):symbols.setdefault(op,set()).add(row[1])
 return dict(commands=commands,symbols={k:sorted(v) for k,v in symbols.items()},targets={k:list(v) for k,v in TARGETS.items()})

def original(doc,key):return doc.get('studio_sources',{}).get(key,doc['moves'][key])

def expand(doc,key):
 entry=original(doc,key)['entry'];labels={};queue=[entry];order=doc.get('label_order',list(doc['labels']))
 while queue:
  name=queue.pop(0)
  if name in labels:continue
  if name not in doc['labels']:raise ValueError('动画分支不存在：'+name)
  body=copy.deepcopy(doc['labels'][name])
  if not body or body[-1][0] not in TERMINAL:
   i=order.index(name)
   body.append(['goto',order[i+1]] if i+1<len(order) else ['end'])
  labels[name]=body
  for row in body:
   for i in TARGETS.get(row[0],()):queue.append(row[i+1])
 return dict(enabled=False,entry=entry,labels=labels)

def read(studio,key):
 p,raw,doc,_=studio.table_root(TABLE)
 choices=dict(schema(doc),species=[r['name'] for r in studio.table_root('species')[3] if r['name']!='NONE' and not r.get('studio_retired')])
 if key not in doc['moves']:
  studio.studio_moves.identifier(key)
  return dict(value=None,revision='new',source=str(p.relative_to(studio.ROOT)),choices=choices,resources=dict(cards=[]))
 value=copy.deepcopy(doc.get('studio_programs',{}).get(key)) or expand(doc,key)
 return dict(value=value,revision=studio.revision(raw),source=str(p.relative_to(studio.ROOT)),choices=choices,resources=dict(cards=[]))

def validate(studio,value):
 if not isinstance(value,dict) or set(value)-{'enabled','entry','labels','template'} or not {'enabled','entry','labels'}<=set(value) or type(value['enabled']) is not bool:raise ValueError('动画需要 enabled、entry 和 labels')
 if 'template' in value and (not isinstance(value['template'],str) or value['template'] not in studio.table_root(TABLE)[3]):raise ValueError('新动画需要已保存的原作／模板动画')
 labels=value['labels']
 if not isinstance(labels,dict) or not 1<=len(labels)<=256 or not isinstance(value['entry'],str) or value['entry'] not in labels:raise ValueError('动画入口必须存在，分支数量1–256')
 choices=schema(studio.table_root(TABLE)[2]);graph={k:set() for k in labels};total=0
 for name,body in labels.items():
  if not isinstance(name,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_.]{0,127}',name):raise ValueError('动画分支标识无效')
  if not isinstance(body,list) or not body:raise ValueError('动画分支不能为空')
  total+=len(body)
  if total>4096:raise ValueError('动画最多4096条指令')
  for row in body:
   if not isinstance(row,list) or not row or not isinstance(row[0],str) or row[0] not in choices['commands']:raise ValueError('不支持的动画指令')
   op=row[0];spec=choices['commands'][op]
   if not spec['min']<=len(row)-1<=spec['max']:raise ValueError(op+' 参数数量无效')
   targets=TARGETS.get(op,())
   for i,arg in enumerate(row[1:]):
    if i in targets:
     if not isinstance(arg,str) or arg not in labels:raise ValueError(op+' 引用不存在的分支')
     graph[name].add(arg)
    elif i==0 and op in choices['symbols']:
     if arg not in choices['symbols'][op]:raise ValueError('动画模板／任务不存在')
    elif type(arg) is not int or not -2147483648<=arg<=2147483647:raise ValueError(op+' 数值参数需要32位整数')
   if op in ('setarg','jumpargeq') and not 0<=row[1]<=15:raise ValueError('动画参数寄存器范围0–15')
   if op=='delay' and not 0<=row[1]<=65535:raise ValueError('动画等待范围0–65535帧')
  if body[-1][0] not in TERMINAL:raise ValueError('每个动画分支需要明确 end/return/goto/choosetwoturnanim，不能隐式跨越其他动画')
 # Animation scripts must terminate; particle and visual tasks provide timed loops.
 visited=set();active=set()
 def visit(name):
  if name in active:raise ValueError('动画分支存在循环／递归；请使用有限指令或定时视觉任务')
  if name in visited:return
  active.add(name)
  for target in graph[name]:visit(target)
  active.remove(name);visited.add(name)
 for name in labels:visit(name)
 return value

def validate_scopes(studio,overrides):
 if not any(table in ('moves',TABLE) for table,key in overrides):return
 rows=studio.table_root(TABLE)[3]
 programs={k:v for (t,k),v in overrides.items() if t==TABLE}
 for (table,key),value in overrides.items():
  if table=='moves' and isinstance(value,dict) and not studio.studio_record_removal.pending(value):studio.studio_moves.validate(studio,value,programs)
 for (table,key),value in overrides.items():
  if table!=TABLE:continue
  validate(studio,value)
  if key not in rows:
   parent=overrides.get(('moves',key))
   if not parent or parent.get('name')!=key or parent.get('_studio_delete') or parent.get('studio_retired'):raise ValueError('新动画需要同组的新招式')
   if value.get('template') not in rows:raise ValueError('新动画缺少有效的回退模板')


def rebind(doc,moves):
 # Capture immutable animation sources before remapping runtime consumers.
 for key,entry in doc['moves'].items():doc.setdefault('studio_sources',{}).setdefault(key,copy.deepcopy(entry))
 for move in moves:
  key=move['name'];chosen=move.get('animation',key)
  if key not in doc['moves'] or chosen not in doc['moves']:continue
  program=doc.get('studio_programs',{}).get(chosen)
  doc['moves'][key]['entry']='StudioAnim_'+chosen.encode().hex()+'_'+program['entry'] if program else original(doc,chosen)['entry']


def save(studio,key,value,expected):
 validate(studio,value);p,raw,doc,_=studio.table_root(TABLE)
 if key not in doc['moves']:raise ValueError('未知动画')
 if studio.revision(raw)!=expected:raise FileExistsError('动画源版本已变化，请重新载入')
 rebind(doc,studio.table_root('moves')[3])
 prefix='StudioAnim_'+key.encode().hex()+'_'
 doc['labels']={n:b for n,b in doc['labels'].items() if not n.startswith(prefix)}
 doc['label_order']=[n for n in doc.get('label_order',[]) if not n.startswith(prefix)]
 source=copy.deepcopy(original(doc,key));doc.setdefault('studio_sources',{}).setdefault(key,source)
 if value['enabled']:
  names={n:prefix+n for n in value['labels']}
  for name,body in value['labels'].items():
   body=copy.deepcopy(body)
   for row in body:
    for i in TARGETS.get(row[0],()):row[i+1]=names[row[i+1]]
   doc['labels'][names[name]]=body;doc['label_order'].append(names[name])
  doc.setdefault('studio_programs',{})[key]=copy.deepcopy(value)
 else:
  doc.setdefault('studio_programs',{}).pop(key,None)
 rebind(doc,studio.table_root('moves')[3])
 return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)
