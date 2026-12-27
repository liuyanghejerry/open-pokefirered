"""Author script multichoice lists without renumbering existing branch results."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,re

def identity(key):
    if not isinstance(key,str) or not key.isascii() or not key.isdigit() or str(int(key))!=key or not 0<=int(key)<=255:raise ValueError('菜单编号需要 0–255 的规范整数')

def validate(old,value):
    if not isinstance(value,dict) or set(value)!={'name','items'}:raise ValueError('菜单需要 name 和 items')
    if old is None and (not isinstance(value['name'],str) or not re.fullmatch(r'MULTICHOICE_[A-Z][A-Z0-9_]{0,63}',value['name'])):raise ValueError('菜单标识需为 MULTICHOICE_ 加大写字母、数字或下划线')
    if not isinstance(value['items'],list) or not 1<=len(value['items'])<=12:raise ValueError('菜单需要 1–12 项')
    for index,text in enumerate(value['items']):
        if old is not None and index<len(old['items']) and text==old['items'][index]:continue
        if not isinstance(text,str) or not text.strip() or len(text)>256 or any(ord(c)<32 for c in text):raise ValueError('每项需要 1–256 个可显示字符')
    if old is not None:
        if value['name']!=old['name']:raise ValueError('菜单标识不可修改')
        if len(value['items'])!=len(old['items']):raise ValueError('已有菜单选项数量不可改变，以保留剧情分支编号；请新建独立菜单')
    return value

def create(studio,key,name,items):
    identity(key);records=studio.table_root('menus')[3]
    if key in records:raise FileExistsError('菜单编号已存在')
    value=validate(None,dict(name=name,items=items))
    if any(row['name']==name for row in records.values()):raise FileExistsError('菜单标识已存在')
    return value

def save_new(studio,key,value,expected):
    if expected!='new':raise FileExistsError('新菜单版本不匹配')
    create(studio,key,value.get('name'),value.get('items'));validate(None,value)
    path,raw,doc,records=studio.table_root('menus');records[key]=value;doc['count']=len(records)
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))


def script(name,menu,responses,cancel):
    import studio_dialogue
    if not isinstance(responses,list) or len(responses)!=len(menu['items']):raise ValueError('每个菜单选项都需要对应的分支对话')
    for label in [name,name+'_Cancel',cancel,*responses,*[name+'_Option_'+str(i) for i in range(len(responses))]]:studio_dialogue.label(label)
    end=lambda text:[['msgbox',[text,'MSGBOX_DEFAULT']],['release',[]],['end',[]]]
    rows=[['lock',[]],['faceplayer',[]],['multichoice',['0','0',menu['name'],'FALSE']]]
    for i,text in enumerate(responses):rows.append(['goto_if_eq',['VAR_RESULT',str(i),name+'_Option_'+str(i)]])
    rows.append(['goto',[name+'_Cancel']]);labels={name:rows,name+'_Cancel':end(cancel)}
    for i,text in enumerate(responses):labels[name+'_Option_'+str(i)]=end(text)
    return dict(gap=None,runnable=True,studio_flow=True,stmts=labels)


def removable(studio,key):
    identity(key)
    if int(key)<65:raise ValueError('原作菜单不可删除')
    rows=studio.table_root('menus')[3]
    if key not in rows:raise ValueError('只能删除已保存菜单')
    return rows[key]


def references(studio,key,overrides=None):
    import copy
    import studio_record_removal as removal
    name=removable(studio,key)['name'];overrides=overrides or {};found=[]
    def scan(node,source):
        if isinstance(node,dict):
            for k,v in node.items():scan(v,source+'/'+k)
        elif isinstance(node,list):
            if len(node)==2 and node[0] in ('multichoice','multichoicedefault','multichoicegrid') and isinstance(node[1],list) and len(node[1])>2:
                arg=str(node[1][2])
                try:matches=int(arg,16 if arg.lower().startswith('0x') else 10)==int(key)
                except ValueError:matches=False
                if matches:found.append(source+' → '+arg)
            for i,v in enumerate(node):scan(v,source+'['+str(i)+']')
        elif node==name:found.append(source+' → '+name)
    for table in ('scripts','map-scripts','trigger-scripts'):
        rows=copy.deepcopy(studio.table_root(table)[3])
        for (t,k),v in overrides.items():
            if t==table:
                if removal.pending(v):rows.pop(k,None)
                else:rows[k]=v
        scan(rows,table)
    pattern=re.compile(r'(?<![A-Za-z0-9_])'+re.escape(name)+r'(?![A-Za-z0-9_])')
    for crate in ('firered-app','firered-data'):
        for path in (studio.ROOT/'crates'/crate/'src').rglob('*.rs'):
            for i,line in enumerate(path.read_text().splitlines(),1):
                if pattern.search(line):found.append(str(path.relative_to(studio.ROOT))+':'+str(i)+'（引擎引用）')
    return sorted(set(found))
