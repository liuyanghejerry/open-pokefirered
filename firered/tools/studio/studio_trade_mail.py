"""Stable mail template IDs, with final-batch trade reference checks."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json

def identity(key):
    if not isinstance(key,str) or not key.isascii() or not key.isdigit() or str(int(key))!=key or not 0<=int(key)<255:raise ValueError('邮件模板编号需要 0–254 的规范整数')

def validate(value):
    if not isinstance(value,dict) or set(value)!={'words'} or not isinstance(value['words'],list) or len(value['words'])!=9 or any(not isinstance(w,str) or len(w)>16 or any(ord(c)<32 for c in w) for w in value['words']):raise ValueError('交换邮件需要九段文本，每段最多16个字符')

def create(studio,key,words):
    identity(key)
    if key in studio.table_root('trade-mail')[3]:raise FileExistsError('邮件模板编号已存在')
    value=dict(words=words);validate(value);return value

def save_new(studio,key,value,expected):
    if expected!='new':raise FileExistsError('新邮件模板版本不匹配')
    value=create(studio,key,value.get('words'))
    path,raw,doc,rows=studio.table_root('trade-mail');rows[key]=value
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))

def removable(studio,key):
    identity(key)
    if key=='0':raise ValueError('原作邮件模板不可删除')
    if key not in studio.table_root('trade-mail')[3]:raise ValueError('只能删除已保存模板')

def references(studio,key,overrides=None):
    import studio_record_removal as removal
    removable(studio,key);rows=dict(studio.table_root('trades')[3])
    for (table,id),value in (overrides or {}).items():
        if table=='trades':
            if removal.pending(value):rows.pop(id,None)
            else:rows[id]=value
    return [f'trades:{id} → mail_num {key}' for id,value in rows.items() if value.get('mail_num')==int(key)]
