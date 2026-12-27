"""Validate native in-game trade records without changing their script identity."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def validate(studio,old,value,extra_species=(),extra_mail=()):
    studio.validate_shape(old,value)
    if value['mail_num']!=255 and str(value['mail_num']) not in set(studio.table_root('trade-mail')[3])|set(extra_mail):raise ValueError('交换邮件模板不存在')
    if value['mail_num']!=255 and not value['held_item'].endswith('_MAIL'):raise ValueError('使用邮件模板时需要携带信纸道具')
    species={r['name'] for r in studio.table_root('species')[3]}|set(extra_species)
    for field in ('species','requested_species'):
        if value[field]=='NONE' or value[field] not in species:raise ValueError('交换宝可梦种族无效: '+field)
    items={r['name'] for r in studio.table_root('items')[3] if not r.get('studio_retired')}
    if value['held_item'] not in items:raise ValueError('交换携带道具不存在')
    for field,limit in (('nickname',10),('ot_name',7)):
        text=value[field]
        if not isinstance(text,str) or not text.strip() or len(text)>limit or any(ord(c)<32 for c in text):raise ValueError(f'{field} 需要 1–{limit} 个可显示字符')
    if value['ot_gender'] not in ('MALE','FEMALE'):raise ValueError('原训练家性别无效')
    for field,limit in (('ability_num',1),('ot_id',4294967295),('personality',4294967295),('mail_num',255),('sheen',255)):
        if type(value[field]) is not int or not 0<=value[field]<=limit:raise ValueError(f'{field} 范围 0–{limit}')
    for field,count,limit in (('ivs',6,31),('conditions',5,255)):
        if len(value[field])!=count or any(type(v) is not int or not 0<=v<=limit for v in value[field]):raise ValueError(f'{field} 需要 {count} 个 0–{limit} 整数')


def identity(key):
    if not isinstance(key,str) or not key.isascii() or not key.isdigit() or str(int(key))!=key or not 0<=int(key)<=65535:raise ValueError('交换编号需要 0–65535 的规范整数')


def create(studio,key,template,name,changes=None,extra_species=(),extra_mail=()):
    import copy,re
    identity(key);records=studio.table_root('trades')[3]
    if key in records:raise FileExistsError('交换编号已存在')
    if not isinstance(name,str) or not re.fullmatch(r'INGAME_TRADE_[A-Z][A-Z0-9_]{0,63}',name):raise ValueError('交换标识需为 INGAME_TRADE_ 加大写字母、数字或下划线')
    if any(v['name']==name for v in records.values()):raise FileExistsError('交换标识已存在')
    if str(template) not in records:raise ValueError('交换模板不存在')
    old=copy.deepcopy(records[str(template)]);old['name']=name;value=copy.deepcopy(old)
    if changes is not None:
        if not isinstance(changes,dict) or 'name' in changes:raise ValueError('通过 name 参数设置交换标识')
        value.update(changes)
    validate(studio,old,value,extra_species,extra_mail);return value


def save_new(studio,key,value,expected):
    import json,re
    identity(key)
    path,raw,doc,records=studio.table_root('trades')
    if expected!='new' or key in records:raise FileExistsError('交换编号已存在')
    if not isinstance(value,dict) or not re.fullmatch(r'INGAME_TRADE_[A-Z][A-Z0-9_]{0,63}',value.get('name','')):raise ValueError('交换标识无效')
    if any(v['name']==value['name'] for v in records.values()):raise FileExistsError('交换标识已存在')
    shape=dict(records['0'],name=value['name']);studio.validate_shape(shape,value);validate(studio,value,value)
    records[key]=value;doc['count']=len(records)
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))


def script(name,trade,question,thanks,after,declined,wrong):
    """One-time exchange with party selection, cancellation and species checks."""
    import hashlib
    import studio_dialogue
    identity(str(trade))
    for ref in (name,name+'_Already',name+'_Declined',name+'_Wrong',question,thanks,after,declined,wrong):
        studio_dialogue.label(ref)
    flag='FLAG_STUDIO_TRADE_'+hashlib.sha256(name.encode()).hexdigest()[:24].upper()
    end=lambda text:[['msgbox',[text,'MSGBOX_DEFAULT']],['release',[]],['end',[]]]
    return dict(gap=None,runnable=True,studio_flow=True,stmts={name:[
        ['lock',[]],['faceplayer',[]],
        ['goto_if_set',[flag,name+'_Already']],
        ['setvar',['VAR_0x8008',str(trade)]],['copyvar',['VAR_0x8004','VAR_0x8008']],
        ['specialvar',['VAR_0x8009','GetInGameTradeSpeciesInfo']],
        ['msgbox',[question,'MSGBOX_YESNO']],
        ['goto_if_eq',['VAR_RESULT','0',name+'_Declined']],
        ['special',['ChoosePartyMon']],['waitstate',[]],['lock',[]],['faceplayer',[]],
        ['goto_if_ge',['VAR_0x8004','6',name+'_Declined']],
        ['copyvar',['VAR_0x8005','VAR_0x8004']],
        ['specialvar',['VAR_RESULT','GetTradeSpecies']],
        ['goto_if_ne',['VAR_RESULT','VAR_0x8009',name+'_Wrong']],
        ['copyvar',['VAR_0x8004','VAR_0x8008']],
        ['special',['CreateInGameTradePokemon']],['special',['DoInGameTradeScene']],
        ['waitstate',[]],['lock',[]],['faceplayer',[]],['setflag',[flag]],*end(thanks)],
        name+'_Already':end(after),name+'_Declined':end(declined),
        name+'_Wrong':[['bufferspeciesname',['STR_VAR_1','VAR_0x8009']],*end(wrong)]})


def removable(studio,key):
    identity(key)
    if int(key)<9:raise ValueError('原生交换编号 0–8 由游戏剧情使用，不能删除')
    if key not in studio.table_root('trades')[3]:raise ValueError('只能删除已保存交换记录')


def references(studio,key,overrides=None):
    """Find symbolic and literal trade indices across final script records."""
    import re
    removable(studio,key);overrides=overrides or {};name=studio.table_root('trades')[3][key]['name'];found=[];tables={}
    for table in ('scripts','map-scripts','trigger-scripts'):
        records=dict(studio.table_root(table)[3])
        for (t,k),value in overrides.items():
            if t==table:
                if studio.studio_record_removal.pending(value):records.pop(k,None)
                else:records[k]=value
        tables[table]=records
    specials={'GetInGameTradeSpeciesInfo','CreateInGameTradePokemon','DoInGameTradeScene','GetTradeSpecies'}
    trade_labels=set()
    while True:
        before=len(trade_labels)
        for records in tables.values():
            for owner,record in records.items():
                labels=record.get('stmts',{})
                if any(set(args)&(specials|trade_labels) for rows in labels.values() for cmd,args in rows):trade_labels.update([owner,*labels])
        if len(trade_labels)==before:break
    for table,records in tables.items():
        for owner,record in records.items():
            for label,rows in record.get('stmts',{}).items():
                for index,(cmd,args) in enumerate(rows):
                    hit=name in args
                    if owner in trade_labels and cmd in ('setvar','copyvar') and len(args)==2 and args[0] in ('VAR_0x8004','VAR_0x8008'):
                        try:hit |= int(args[1],16 if args[1].lower().startswith('0x') else 10)==int(key)
                        except ValueError:pass
                    if hit:found.append(f'{table}:{owner}/{label}[{index}]')
    pattern=re.compile(r'(?<![A-Za-z0-9_])'+re.escape(name)+r'(?![A-Za-z0-9_])')
    for crate in ('firered-app','firered-data'):
        for path in (studio.ROOT/'crates'/crate/'src').rglob('*.rs'):
            for line,text in enumerate(path.read_text().splitlines(),1):
                if pattern.search(text):found.append(f'{path.relative_to(studio.ROOT)}:{line}')
    return sorted(set(found))
