"""Once-only Pokémon gifts with explicit party/PC/full outcomes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import hashlib,re

def script(name,args):
    required={'species','level','received','boxed','after','full'}
    if not isinstance(args,dict) or not required<=set(args)<=required|{'held_item'}:raise ValueError('赠送宝可梦需要种族、等级和收到／送入电脑／已领取／无空位四个文本标签')
    species=args['species'];item=args.get('held_item','NONE')
    for token in [name,species,item,*[args[k] for k in ('received','boxed','after','full')]]:
        if not isinstance(token,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,109}',token):raise ValueError('赠送宝可梦标识需要1–110个字母、数字或下划线')
    if type(args['level']) is not int or not 1<=args['level']<=100:raise ValueError('赠送等级需要1–100')
    flag='FLAG_STUDIO_MON_GIFT_'+hashlib.sha256(name.encode()).hexdigest()[:24].upper()
    def finish(text):return [['msgbox',[text,'MSGBOX_DEFAULT']],['release',[]],['end',[]]]
    return dict(gap=None,runnable=True,studio_flow=True,stmts={
        name:[['lock',[]],['faceplayer',[]],['goto_if_set',[flag,name+'_Already']],['givemon',['SPECIES_'+species,str(args['level']),'ITEM_'+item]],['goto_if_eq',['VAR_RESULT','2',name+'_Full']],['setflag',[flag]],['goto_if_eq',['VAR_RESULT','1',name+'_Boxed']],*finish(args['received'])],
        name+'_Boxed':finish(args['boxed']),name+'_Already':finish(args['after']),name+'_Full':finish(args['full'])})
