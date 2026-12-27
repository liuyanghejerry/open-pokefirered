"""One-time item gifts with explicit success, repeat and full-bag branches."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import hashlib,re

def script(name,item,quantity,received,after,full):
    for ref in (name,item,received,after,full):
        if not isinstance(ref,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,109}',ref):raise ValueError('赠送脚本标识需要 1–110 个字母、数字或下划线')
    if type(quantity) is not int or not 1<=quantity<=99:raise ValueError('赠送数量需要 1–99')
    flag='FLAG_STUDIO_GIFT_'+hashlib.sha256(name.encode()).hexdigest()[:24].upper()
    end=lambda text:[['msgbox',[text,'MSGBOX_DEFAULT']],['release',[]],['end',[]]]
    return dict(gap=None,runnable=True,stmts={name:[['lock',[]],['faceplayer',[]],
        ['goto_if_set',[flag,name+'_Already']],['additem',['ITEM_'+item,str(quantity)]],
        ['goto_if_eq',['VAR_RESULT','0',name+'_Full']],['setflag',[flag]],*end(received)],
        name+'_Already':end(after),name+'_Full':end(full)})

def template(name,value):
    try:
        rows=value['stmts'][name];item=rows[3][1][0].removeprefix('ITEM_');quantity=int(rows[3][1][1])
        received=rows[6][1][0];after=value['stmts'][name+'_Already'][0][1][0];full=value['stmts'][name+'_Full'][0][1][0]
        if value==script(name,item,quantity,received,after,full):return item,quantity,[received,after,full]
    except (KeyError,IndexError,TypeError,ValueError,AttributeError):pass
    return None
