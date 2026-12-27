"""Custom item records retain independent identity, art, and effect templates."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
import studio_item_art
import studio_machine_compatibility as machines

def identifier(name):
    if not isinstance(name,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',name):raise ValueError('道具标识需要 1–64 个大写字母、数字或下划线，以字母开头')

def with_icon(studio,value,icons=None):
    value=copy.deepcopy(value)
    if icons is None:icons=json.loads((studio.ROOT/'assets/item_icons.json').read_text())['items']
    value.setdefault('icon',icons.get(value['name'],'question_mark'))
    return machines.with_default(value)

def validate(studio,value,extra_moves=(),extra_assets=(),extra_species=()):
    if not isinstance(value,dict):raise ValueError('道具需要对象')
    import studio_item_removal
    studio_item_removal.reject_retired(studio,value)
    if value.get('studio_retired'):raise ValueError('不能编辑或恢复已退役道具')
    machines.validate(studio,value,extra_species)
    description=value.get('description')
    if not isinstance(description,str) or len(description.split('\n'))>3:
        raise ValueError('道具说明最多 3 行，请合并文字后保存')
    if 'behavior' not in value:
        studio_item_art.validate(studio.ROOT,value.get('icon'),extra_assets)
        studio.validate_references(value,extra_moves,extra_species)
        return
    identifier(value.get('name'))
    items=studio.table_root('items')[3]
    template=next((i for i in items if i['name']==value.get('behavior') and 'behavior' not in i),None)
    if template is None:raise ValueError('道具效果模板不存在')
    shape=copy.deepcopy(template);shape.update(name=value['name'],behavior=template['name'],icon=value.get('icon'))
    studio.validate_shape(machines.shape(shape,value),value)
    studio_item_art.validate(studio.ROOT,value.get('icon'),extra_assets)
    if not isinstance(value.get('display'),str) or not value['display'].strip() or len(value['display'])>40:raise ValueError('道具显示名称需要 1–40 个字符')
    for field in ('pocket','item_type','field_use_func','battle_usage'):
        if value.get(field)!=template.get(field):raise ValueError('道具分类和使用入口由效果模板决定')
    if 'heal' in value and not 1<=value['heal']<=65535:raise ValueError('回复量需要 1–65535')
    if 'ball_bonus' in value and not 1<=value['ball_bonus']<=255:raise ValueError('捕获倍率需要 1–255')
    if 'cures' in value and value['cures'] not in {i.get('cures') for i in items if i.get('cures')}:raise ValueError('未知状态治疗类型')
    if 'teach' in value and value['teach'] not in {m['name'] for m in studio.table_root('moves')[3]}|set(extra_moves):raise ValueError('教授招式不存在')

def create(studio,name,template,changes=None,extra_moves=(),extra_species=()):
    identifier(name)
    if any(i['name']==name for i in studio.table_root('items')[3]):raise FileExistsError('道具标识已存在')
    old=studio.read_record('items',str(template))['value']
    if old is None:raise ValueError('道具模板不存在')
    icons=json.loads((studio.ROOT/'assets/item_icons.json').read_text())['items']
    value=copy.deepcopy(old);value.update(name=name,behavior=old.get('behavior',old['name']),icon=old.get('icon',icons.get(old['name'])))
    if changes is not None:
        if not isinstance(changes,dict) or set(changes)-set(value) or set(changes)&{'name','behavior'}:raise ValueError('无效道具修改字段')
        value.update(copy.deepcopy(changes))
    validate(studio,value,extra_moves,extra_species=extra_species);return value

def save(studio,key,value,expected):
    path,raw,doc,items=studio.table_root('items')
    if expected=='new':
        if 'behavior' not in value:raise ValueError('新道具需要效果模板')
        identifier(key)
        if value.get('name')!=key:raise ValueError('道具标识与目标不一致')
        if any(i['name']==key for i in items):raise FileExistsError('道具标识已存在')
        index=len(items)
    else:
        if studio.revision(raw)!=expected:raise FileExistsError('道具表已改变，请重新载入')
        index=int(key) if str(key).isdigit() else next((i for i,v in enumerate(items) if v['name']==key),-1)
        if not 0<=index<len(items):raise ValueError('未知道具')
        if items[index]['name']!=value.get('name'):raise ValueError('道具标识不能改变')
        studio.validate_shape(machines.shape(with_icon(studio,items[index]),value),value)
        if items[index].get('behavior')!=value.get('behavior'):raise ValueError('道具效果模板不能改变')
    validate(studio,value)
    stored=copy.deepcopy(value)
    if index==len(items):items.append(stored)
    else:items[index]=stored
    art_path=studio.ROOT/'assets/item_icons.json';art_raw=art_path.read_bytes();art=json.loads(art_raw);art['items'][value['name']]=value['icon']
    payload=(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode()
    revision=studio.write_checked(path,payload,studio.revision(raw))
    try:studio.write_checked(art_path,(json.dumps(art,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(art_raw))
    except Exception:
        if path.read_bytes()==payload:path.write_bytes(raw)
        raise
    return revision
