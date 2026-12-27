"""Configure native starter gifts and their confirmation text as one draft group."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
BALLS=('Bulbasaur','Squirtle','Charmander')
PREFIX='PalletTown_ProfessorOaksLab_'

def operations(studio,target,args,drafts):
    if target not in ('0','1','2'):raise ValueError('初始伙伴槽位需要 0、1 或 2')
    if set(args)!={'species','level','prompt'}:raise ValueError('需要 species、level 和 prompt')
    species=args['species'];level=args['level'];prompt=args['prompt']
    if species=='NONE' or species not in {v['name'] for v in studio.table_root('species')[3]}:raise ValueError('初始伙伴种族不存在')
    if type(level) is not int or not 1<=level<=100:raise ValueError('初始伙伴等级需要 1–100')
    if not isinstance(prompt,str) or not prompt.strip():raise ValueError('需要确认文案')
    ball=BALLS[int(target)];root=PREFIX+'EventScript_'+ball+'Ball';gift=PREFIX+'EventScript_ChoseStarter';confirm=PREFIX+'EventScript_Confirm'+ball
    data=drafts.get(('scripts',root)) or studio.read_record('scripts',root)
    rows=data['value'].get('stmts',{})
    def one(label,cmd,predicate):
        found=[(i,params) for i,(op,params) in enumerate(rows.get(label,[])) if op==cmd and predicate(params)]
        if len(found)!=1:raise ValueError('选球剧情已改变，请通过剧情编辑器处理：'+label)
        return found[0]
    pick,_=one(root,'setvar',lambda p:len(p)==2 and p[0]=='VAR_TEMP_2')
    give,_=one(gift,'givemon',lambda p:len(p)>=2 and p[0]=='VAR_TEMP_2')
    _,text=one(confirm,'msgbox',lambda p:len(p)==2 and p[1]=='MSGBOX_YESNO')
    def patch(table,key,path,value):return dict(tool='record.patch',target=table+':'+key,args_json=json.dumps(dict(path=path,value=value)))
    return [patch('scripts',root,['stmts',root,pick,1,1],'SPECIES_'+species),
            patch('scripts',root,['stmts',gift,give,1,1],str(level)),
            patch('texts',text[0],[],prompt)]
