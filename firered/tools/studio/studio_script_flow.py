"""Script label ownership and validation of edited control-flow references."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,re

TABLES={'scripts':'objects.json','map-scripts':'map_scripts.json','trigger-scripts':'triggers.json'}

def event_scripts(root):
    result={}
    for file in TABLES.values():
        path=root/'assets/scripts'/file
        if not path.exists():continue
        for key,value in json.loads(path.read_text()).get('scripts',{}).items():
            if value.get('runnable') and not any(op=='map_script_2' for rows in value.get('stmts',{}).values() for op,args in rows):result[key]=value
    return result


def owners(root):
    result={}
    for table,file in TABLES.items():
        path=root/'assets/scripts'/file
        if not path.exists():continue
        doc=json.loads(path.read_text())
        for engine,records in ((False,doc.get('scripts',{})),(True,doc.get('engine',{}).get('scripts',{}))):
            for key,row in records.items():
                if not isinstance(row,dict):continue
                for label in {key}|set(row.get('stmts',{})):
                    result.setdefault(label,dict(table=table,id=key,engine=engine))
    return result


def target_index(command):
    op,args=command
    if args and (op in ('goto','call') or op.startswith(('goto_if_','call_if_'))):return len(args)-1
    index={'trainerbattle_single':3,'trainerbattle_double':4}.get(op)
    if index is not None and len(args)>index and args[index] not in ('FALSE','TRUE',''):return index
    return None


def target(command):
    index=target_index(command)
    return command[1][index] if index is not None else None


def rename_label(name,value,old,new):
    import copy,re
    if not value or not value.get('studio_flow'):raise ValueError('请先启用结构编辑')
    if not isinstance(old,str) or old not in value['stmts']:raise ValueError('分支不存在')
    if old==name:raise ValueError('入口标签不能通过分支改名')
    if not isinstance(new,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',new):raise ValueError('新标签名称无效')
    if new in value['stmts']:raise ValueError('标签名称已存在')
    result=copy.deepcopy(value)
    result['stmts']={new if label==old else label:rows for label,rows in result['stmts'].items()}
    for rows in result['stmts'].values():
        for command in rows:
            index=target_index(command)
            if index is not None and command[1][index]==old:command[1][index]=new
    return result


MONEY_COMMANDS={'addmoney','removemoney','checkmoney'}
def validate_money(op,args):
    if op not in MONEY_COMMANDS:return
    if not isinstance(args,list) or not 1<=len(args)<=2 or any(not isinstance(a,str) for a in args):raise ValueError('金钱指令需要金额及可选忽略标志')
    token=args[0]
    if not re.fullmatch(r'VAR_[A-Za-z0-9_]+',token):
        if not re.fullmatch(r'(?:[0-9]+|0[xX][0-9a-fA-F]+)',token) or int(token,16 if token.lower().startswith('0x') else 10)>4294967295:raise ValueError('金钱金额需要0–4294967295的整数或变量')
    if len(args)==2:
        token=args[1]
        if token not in ('TRUE','FALSE') and (not token.isascii() or not token.isdecimal() or not 0<=int(token)<=255):raise ValueError('金钱忽略标志需要0–255或TRUE/FALSE')

def validate_givemon(op,args):
    if op!='givemon' or len(args)<2:return
    level=args[1]
    if re.fullmatch(r'VAR_[A-Za-z0-9_]+',level):return
    if not re.fullmatch(r'(?:[0-9]+|0[xX][0-9a-fA-F]+)',level) or not 1<=int(level,16 if level.lower().startswith('0x') else 10)<=100:raise ValueError('赠送等级需要1–100整数或VAR_变量')

def validate_changes(root,old,value,extra=(),movement_extra=()):
    known=set(owners(root))|set(value.get('stmts',{}))|set(extra)
    path=root/'assets/movements.json'
    movements=json.loads(path.read_text()) if path.exists() else {'common':{},'maps':{}}
    movement_labels=set(movements['common'])|{label for rows in movements['maps'].values() for label in rows}|{key.split('/',1)[-1] for key in movement_extra}
    for label,rows in value.get('stmts',{}).items():
        before=old.get('stmts',{}).get(label,[])
        for i,command in enumerate(rows):
            if i>=len(before) or command!=before[i]:
                validate_money(command[0],command[1]);validate_givemon(command[0],command[1])
                if command[0] in ('special','specialvar'):
                    import studio_authoring
                    studio_authoring.validate_service_command(command[0],command[1])
            if command[0]=='applymovement' and len(command[1])>1:
                ref=command[1][1]
                unchanged=i<len(before) and before[i][0]=='applymovement' and len(before[i][1])>1 and before[i][1][1]==ref
                if not unchanged and ref not in movement_labels:raise ValueError(f'{label} 第 {i+1} 条指令的动作标签不存在：{ref}')
            ref=target(command)
            if ref is None or i<len(before) and target(before[i])==ref:continue
            if ref not in known:raise ValueError(f'{label} 第 {i+1} 条指令的跳转目标不存在：{ref}')


# Interpreter-supported forms without a direct exported corpus sample.
# Keep these gated by objects.json.supported; examples are executable operands,
# not proof of any engine feature outside that exported vocabulary.
UNSAMPLED_FORMS={
 'addmoney':[['100','0']],
 'call_if_gt':[['VAR_RESULT','0','Studio_Target']],
 'checkflag':[['FLAG_SYS_POKEDEX_GET']],
 'delayvar':[['VAR_STUDIO_DELAY']],
 'fadeout':[[]],
 'getgamestat':[['VAR_STUDIO_STAT','GAME_STAT_SAVED_GAME']],
 'goto_if_gt':[['VAR_RESULT','0','Studio_Target']],
 'setmonmove':[['0','0','MOVE_TACKLE']],
 'seteventmon':[['SPECIES_DEOXYS','30','ITEM_NONE']],
 'setorcopyvar':[['VAR_STUDIO_VALUE','1']],
}

def commands(root):
    """Use exported vocabulary, native samples and verified interpreter-only forms."""
    path=root/'assets/scripts/objects.json'
    if not path.exists():return {}
    supported=set(json.loads(path.read_text()).get('supported',[]));result={}
    for file in TABLES.values():
        path=root/'assets/scripts'/file
        if not path.exists():continue
        doc=json.loads(path.read_text())
        for records in (doc.get('scripts',{}),doc.get('engine',{}).get('scripts',{})):
            for row in records.values():
                for rows in row.get('stmts',{}).values():
                    for op,args in rows:
                        if op not in supported:continue
                        entry=result.setdefault(op,dict(arities=[],example=args,forms={}))
                        if len(args) not in entry['arities']:entry['arities'].append(len(args))
                        entry['forms'].setdefault(str(len(args)),args)
    for op,forms in UNSAMPLED_FORMS.items():
        if op not in supported:continue
        entry=result.setdefault(op,dict(arities=[],example=forms[0],forms={}))
        for args in forms:
            if len(args) not in entry['arities']:entry['arities'].append(len(args))
            entry['forms'].setdefault(str(len(args)),args)
    for op in MONEY_COMMANDS & supported:
        entry=result.setdefault(op,dict(arities=[],example=['100'],forms={}))
        entry['help']='金额支持0–4294967295的十进制或0x十六进制；VAR_变量沿用16位值。省略忽略标志或填0/FALSE时执行，非零/TRUE时忽略；钱包上限999999。'
        for args in [['100'],['100','0']]:
            if len(args) not in entry['arities']:entry['arities'].append(len(args))
            entry['forms'].setdefault(str(len(args)),args)
    # Native exports usually omit the macro's defaulted quantity operand.
    # The interpreter accepts explicit quantities for both acquisition macros.
    for op in ('giveitem','finditem'):
        if op not in supported:continue
        entry=result.setdefault(op,dict(arities=[],example=['ITEM_POTION'],forms={}))
        for args in [['ITEM_POTION'],['ITEM_POTION','1']]:
            if len(args) not in entry['arities']:entry['arities'].append(len(args))
            entry['forms'].setdefault(str(len(args)),args)
    if 'givemon' in supported:
        entry=result.setdefault('givemon',dict(arities=[],example=['SPECIES_EEVEE','25'],forms={}))
        entry['help']='种族、1–100级或VAR_等级，可选携带道具（默认NONE）。VAR_RESULT：0进队伍，1送入电脑，2无空位；仅成功后记录领取。变量等级在运行时限制为1–100。'
        for args in [['SPECIES_EEVEE','25'],['SPECIES_EEVEE','25','ITEM_NONE']]:
            if len(args) not in entry['arities']:entry['arities'].append(len(args))
            entry['forms'].setdefault(str(len(args)),args)
    for entry in result.values():entry['arities'].sort()
    return dict(sorted(result.items()))


def removed_label_references(root, removed, name, value, programs=()):
    """Check persisted script/event/engine references, plus the replacement body."""
    import os
    import re
    found=[]
    owner_file=TABLES.get(owners(root).get(name,{}).get('table'))
    def scan(node, source):
        if isinstance(node,dict):
            for key,item in node.items():
                if key in removed:found.append(f'{source}/{key}（标签定义）')
                scan(item,f'{source}/{key}')
        elif isinstance(node,list):
            for i,item in enumerate(node):scan(item,f'{source}[{i}]')
        elif isinstance(node,str):
            if node in removed:found.append(f'{source} → {node}')
            elif node.startswith(('{','[')):
                try:scan(json.loads(node),source)
                except (ValueError,TypeError):pass
    scan(value,'当前脚本')
    for i,program in enumerate(programs):scan(program,f'同批草稿[{i}]')
    for file in TABLES.values():
        path=root/'assets/scripts'/file
        if not path.exists():continue
        doc=json.loads(path.read_text())
        for field in ('scripts','engine'):
            records=doc.get(field,{}) if field=='scripts' else doc.get(field,{}).get('scripts',{})
            for key,row in records.items():
                if field=='scripts' and key==name and file==owner_file:continue
                scan(row,f'{file}/{field}/{key}')
        for key,row in doc.items():
            if key not in ('scripts','engine'):scan(row,f'{file}/{key}')
    # Follow fixture and project map-directory symlinks; only authoritative
    # event files and layout overrides participate, never saved AI proposals.
    for directory,_,files in os.walk(root/'assets',followlinks=True):
        if 'events.json' in files:
            path=__import__('pathlib').Path(directory)/'events.json'
            scan(json.loads(path.read_text()),str(path.relative_to(root)))
    path=root/'assets/editor/map-layouts.json'
    if path.exists():scan(json.loads(path.read_text()),'editor/map-layouts.json')
    pattern=re.compile(r'(?<![A-Za-z0-9_])(?:'+'|'.join(re.escape(label) for label in removed)+r')(?![A-Za-z0-9_])')
    for crate in ('firered-app','firered-data'):
        for path in (root/'crates'/crate/'src').rglob('*.rs'):
            for i,line in enumerate(path.read_text().splitlines(),1):
                if pattern.search(line):found.append(f'{path.relative_to(root)}:{i}（引擎引用）')
    return sorted(set(found))


def validate_program(root,value,old=None,texts=None,extra=(),name=None,programs=(),movement_extra=()):
    import re
    if not isinstance(value,dict) or set(value)!={'gap','runnable','stmts','studio_flow'} or value['studio_flow'] is not True or value['runnable'] is not True or value['gap'] is not None:
        raise ValueError('结构脚本需要可执行的完整 Studio 流程')
    if old and (not old.get('runnable') or old.get('gap') is not None):raise ValueError('含未支持指令的原作脚本暂不能转换为结构编辑')
    labels=value['stmts']
    if not isinstance(labels,dict) or not 1<=len(labels)<=128:raise ValueError('脚本需要 1–128 个标签')
    if name and name not in labels:raise ValueError('缺少入口标签：'+name)
    removed=set(old['stmts'])-set(labels) if old else set()
    if removed:
        refs=removed_label_references(root,removed,name,value,programs)
        if refs:raise ValueError('分支仍被引用，不能删除：'+'；'.join(refs[:8]))
    vocabulary=commands(root);known=owners(root)
    # The caller supplies the project's text table; never guess its schema.
    if texts is None:texts=set()
    count=0
    for label,rows in labels.items():
        if not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',label):raise ValueError('无效脚本标签：'+label)
        if label in known and (not old or label not in old['stmts']):raise ValueError('脚本标签已存在：'+label)
        if not isinstance(rows,list) or not rows:raise ValueError('标签需要指令：'+label)
        count+=len(rows)
        if count>4096:raise ValueError('每个脚本最多 4096 条指令')
        for i,row in enumerate(rows):
            if not isinstance(row,list) or len(row)!=2 or not isinstance(row[0],str) or row[0] not in vocabulary:raise ValueError(f'{label} 第 {i+1} 条不是可用指令')
            op,args=row
            if not isinstance(args,list) or len(args) not in vocabulary[op]['arities'] or any(not isinstance(a,str) or not a or len(a)>512 for a in args):raise ValueError(f'{label} 第 {i+1} 条 {op} 参数格式不正确')
            if op in ('msgbox','message','messageautoscroll','braillemessage','giveitem_msg','msgreceiveditem') and args[0] not in texts:raise ValueError('对话文本标签不存在：'+args[0])
        if rows[-1][0] not in ('end','return','goto'):raise ValueError('每个标签必须以 end、return 或 goto 结束：'+label)
    validate_changes(root,{},value,extra,movement_extra)
    return value
