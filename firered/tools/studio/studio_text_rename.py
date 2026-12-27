"""Rename a text label and known interpreter text operands as one reviewable batch."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json

TEXT_FIRST={'msgbox','message','messageautoscroll','braillemessage','giveitem_msg','msgreceiveditem'}

def operations(studio,old,new,records):
    studio.validate_text_label(old);studio.validate_text_label(new)
    texts=studio.table_root('texts')[3]
    if old not in texts:raise ValueError('只能重命名已保存的文本')
    if new==old or new in texts or ('texts',new) in records:raise ValueError('新文本标签已存在或与原标签相同')
    current=records.get(('texts',old),{}).get('value',texts[old])
    if not isinstance(current,str):raise ValueError('待删除文本不能重命名')
    def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
    result=[op('text.create',new,value=current)]
    for table in studio.studio_script_flow.TABLES:
        scripts=copy.deepcopy(studio.table_root(table)[3])
        for (t,key),record in records.items():
            if t==table:scripts[key]=record['value']
        for key,value in scripts.items():
            if not isinstance(value,dict) or studio.studio_record_removal.pending(value):continue
            changed=copy.deepcopy(value)
            for rows in changed.get('stmts',{}).values():
                for command,args in rows:
                    indices=[0] if command in TEXT_FIRST else [1,2] if command=='trainerbattle_single' else [1,2,3] if command=='trainerbattle_double' else []
                    for i in indices:
                        if i<len(args) and args[i]==old:args[i]=new
            if changed!=value:result.append(op('record.patch',table+':'+key,path=[],value=changed))
    result.append(op('record.remove','texts:'+old))
    # The deletion reference audit rejects engine references and any unsupported
    # operands instead of silently leaving them pointing at a missing label.
    return result
