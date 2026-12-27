"""Map-local shop inventories used by pokemart scripts."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,re,json

def stock(items,known):
    if not isinstance(items,list) or not 1<=len(items)<=64:raise ValueError('商店需要 1–64 种商品')
    if any(not isinstance(i,str) or i=='NONE' or i not in known for i in items):raise ValueError('商店包含未知或无效道具')
    if len(set(items))!=len(items):raise ValueError('商店商品不能重复')

def replace(events,label,items,known):
    if not isinstance(label,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',label):raise ValueError('库存标签需要合法标识')
    stock(items,known);result=copy.deepcopy(events);marts=result.setdefault('marts',{})
    if label not in marts and len(marts)>=64:raise ValueError('每张地图最多 64 个库存清单')
    old=marts.get(label)
    if old is not None and result.get('mart')==old:result['mart']=copy.deepcopy(items)
    marts[label]=copy.deepcopy(items)
    return result

def shape(old,value,known,root=None,overrides=None):
    result=copy.deepcopy(old);before=old.get('marts',{});after=value.get('marts',{})
    if not isinstance(after,dict) or len(after)>64:raise ValueError('每张地图最多 64 个库存清单')
    for label in set(before)-set(after):
        if root is None:raise ValueError('删除库存需要引用校验')
        remove(root,old,label,overrides=overrides,after=value)
    for label,items in after.items():
        if before.get(label)==items:continue
        replace(old,label,items,known)
    if 'marts' in value:result['marts']=copy.deepcopy(after)
    if old.get('mart')!=value.get('mart'):
        stock(value.get('mart'),known);result['mart']=copy.deepcopy(value['mart'])
    return result


def references(value,label,path=''):
    found=[]
    if isinstance(value,dict):
        if value.get('mart_label')==label:found.append(path+'/mart_label')
        for key,child in value.items():found.extend(references(child,label,path+'/'+str(key)))
    elif isinstance(value,list):
        if len(value)==2 and value[0]=='pokemart' and isinstance(value[1],list) and label in value[1]:found.append(path)
        else:
            for index,child in enumerate(value):found.extend(references(child,label,path+'/'+str(index)))
    return found


def remove(root,events,label,overrides=None,after=None,check=True):
    if not isinstance(label,str) or label not in events.get('marts',{}):raise ValueError('库存标签不存在')
    if check:
        effective=events if after is None else after
        if effective.get('mart')==events['marts'][label]:raise ValueError('库存仍作为默认商店使用，请先调整默认库存')
        refs=references(effective,label,'events')
        for table,name in (('scripts','objects.json'),('map-scripts','map_scripts.json'),('trigger-scripts','triggers.json')):
            path=root/'assets/scripts'/name
            doc=json.loads(path.read_text()) if path.exists() else {'scripts':{}}
            for (kind,key),value in (overrides or {}).items():
                if kind==table:
                    if value=={'_studio_delete':True}:doc['scripts'].pop(key,None)
                    else:doc['scripts'][key]=value
            refs.extend(references(doc,label,name))
        if refs:raise ValueError('库存仍被引用：'+'、'.join(refs[:6]))
    result=copy.deepcopy(events);del result['marts'][label];return result


def validate_batch(root,drafts,pending=(),read=None):
    overrides={(d['table'],d['id']):d['value'] for d in [*pending,*drafts]}
    for draft in drafts:
        if draft.get('table')!='events' or not isinstance(draft.get('value'),dict):continue
        old=(read('events',draft['id'])['value'] if read else draft.get('before')) or {};value=draft['value']
        for label in set(old.get('marts',{}))-set(value.get('marts',{})):
            remove(root,old,label,overrides=overrides,after=value)
