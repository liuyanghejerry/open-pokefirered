"""Read-only project diagnostics shared by Studio and the Codex CLI.

Checks explicit references, not gameplay reachability or arbitrary script values.
Native dynamic destinations and unconverted scripts are reported as coverage gaps.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from collections import Counter
import studio_authoring as authoring


def inspect(state):
    studio=authoring.studio
    tables=state['tables'];events=state['events'];issues=[];skipped=Counter()
    def issue(table,id,path,code,message,severity='error'):
        issues.append(dict(severity=severity,table=table,id=id,path=list(path),code=code,message=message))
    def check(table,id,fn):
        try:fn()
        except (ValueError,KeyError,TypeError,IndexError) as e:issue(table,id,[], 'invalid_record',str(e))
    species={r['name'] for r in tables['species'] if not r.get('studio_retired')};moves={r['name'] for r in tables['moves'] if not r.get('studio_retired')};items={r['name'] for r in tables['items'] if not r.get('studio_retired')}
    trainers={authoring.row_id(r) for r in tables['trainers'] if not r.get('studio_retired')}
    script_doc=state['docs'][studio.table_root('scripts')[0]]
    scripts=tables['scripts'];engine_scripts=script_doc.get('engine',{}).get('scripts',{});external=set(scripts)|set(engine_scripts)
    native_scripts={}
    for name in ('triggers','map_scripts'):
        path=studio.ROOT/'assets/scripts'/f'{name}.json'
        if path.exists():native_scripts.update(json.loads(path.read_text()).get('scripts',{}))
    external.update(native_scripts)
    known_scripts=engine_scripts|native_scripts|scripts
    graphics=set(authoring.schema_graphics(state['assets']))
    def reference(table,id,path,target,choices,kind):
        if target not in choices:issue(table,id,path,'missing_reference',f'{kind}不存在：{target}')
    nodes={name:dict(width=state['overlays']['maps'].get(name,{}).get('width',info['width']),height=state['overlays']['maps'].get(name,{}).get('height',info['height'])) for name,info in state['registry'].items()}
    for name,ev in events.items():
        node=nodes[name];ids=set()
        original=json.loads(state['registry'][name]['events'].read_text()) if not state['registry'][name].get('template_map') else {}
        for group in ('objects','warps','coord_events','bg_events'):
            for i,e in enumerate(ev.get(group,[])):
                path=[group,i]
                old_entries=original.get(group,[])
                native=next((old for old in old_entries if old.get('local_id')==e.get('local_id')),None) if group=='objects' and e.get('local_id') is not None else (old_entries[i] if i<len(old_entries) else None)
                native_bounds=native is not None and all(native.get(k)==e.get(k) for k in ('x','y'))
                native_script=native is not None and native.get('script')==e.get('script')
                native_graphics=native is not None and native.get('graphics_id')==e.get('graphics_id')
                if any(type(e.get(k)) is not int or not 0<=e[k]<node[dim] for k,dim in [('x','width'),('y','height')]):issue('events',name,path,'event_bounds','事件坐标超出地图'+('；原生对象可能由剧情移动入场，需试玩核查' if native_bounds else ''),'warning' if native_bounds else 'error')
                script=e.get('script')
                if script and script not in ('0','0x0','NULL'):
                    if script not in external:issue('events',name,path+['script'],'native_script_unresolved' if native_script else 'missing_reference',f'静态脚本表未找到：{script}'+('；原生绑定需检查引擎处理' if native_script else ''),'warning' if native_script else 'error')
                    if script in known_scripts and not known_scripts[script].get('runnable'):issue('events',name,path+['script'],'script_unavailable','事件引用尚未转换为可执行内容的脚本','warning')
                if group=='objects':
                    trainer=e.get('trainer_id')
                    if trainer is not None:
                        target='TRAINER_'+trainer.removeprefix('TRAINER_') if isinstance(trainer,str) else None
                        reference('events',name,path+['trainer_id'],target,trainers,'NPC 训练师')
                    local=e.get('local_id')
                    if local is not None:
                        if local in ids:issue('events',name,path+['local_id'],'duplicate_npc','同地图 NPC 标识重复')
                        ids.add(local)
                    if e.get('graphics_id') in authoring.DYNAMIC_GRAPHICS:
                        slot=e['graphics_id'].removeprefix('OBJ_EVENT_GFX_VAR_')
                        issue('events',name,path+['graphics_id'],'dynamic_graphics',f'动态外观由 VAR_OBJ_GFX_ID_{slot} 决定；静态检查不执行赋值脚本，请在场景预览中验证','warning')
                    if e.get('graphics_id') not in graphics:issue('events',name,path+['graphics_id'],'native_graphics_unresolved' if native_graphics else 'missing_reference',f'精灵注册表未找到：{e.get("graphics_id")}'+('；原生对象需检查专用绘制' if native_graphics else ''),'warning' if native_graphics else 'error')
                if group=='bg_events' and e.get('type')=='hidden_item':reference('events',name,path+['item'],str(e.get('item','')).removeprefix('ITEM_'),items,'隐藏道具')
                if group=='warps':
                    target=e.get('dest_map_name');index=e.get('dest_warp_id')
                    if target is None:
                        skipped['dynamic_warps']+=1
                        continue
                    if target not in events:issue('events',name,path+['dest_map_name'],'missing_warp_map',f'入口目标地图不存在：{target}')
                    elif type(index) is not int or not 0<=index<len(events[target].get('warps',[])):issue('events',name,path+['dest_warp_id'],'missing_warp',f'目标入口编号不存在：{target} / {index}')
        for i,link in enumerate(ev.get('connections',[])):
            target=link.get('map_name')
            if target is None:skipped['dynamic_connections']+=1;continue
            if target not in nodes:issue('events',name,['connections',i,'map_name'],'missing_connection',f'连接目标地图不存在：{target}')
        links=[l for l in ev.get('connections',[]) if l.get('map_name') is not None]
        check('events',name,lambda:authoring.studio_connections.validate(name,links,nodes))
        for label,stock in [*ev.get('marts',{}).items(),('mart',ev.get('mart',[]))]:
            for i,item in enumerate(stock):reference('events',name,['marts',label,i],item,items,'商品')
    for id,script in scripts.items():
        if not script.get('runnable'):
            skipped['unconverted_scripts']+=1
            issue('scripts',id,[], 'script_unconverted','脚本尚未转换为可执行内容：'+str(script.get('gap') or '未提供转换原因')+'；未展开内部引用，请先核查支持情况再用于剧情','warning')
            continue
        labels=script.get('stmts',{})
        for label,commands in labels.items():
            for i,(cmd,args) in enumerate(commands):
                path=['stmts',label,i,1]
                if cmd in ('msgbox','message','messageautoscroll','braillemessage') and args:
                    # ScrCmd_message, messageautoscroll and braillemessage resolve a null
                    # operand through ctx->data[0]. msgbox instead loads its literal first.
                    operand = args[0]
                    local_pointer = cmd != 'msgbox' and operand in ('0', '0x0', 'NULL')
                    if local_pointer or operand.startswith(('VAR_', 'STR_VAR_')) or operand in ('gStringVar1', 'gStringVar2', 'gStringVar3', 'gStringVar4'):
                        skipped['dynamic_texts'] += 1
                    else:
                        target=state['docs'][studio.table_root('texts')[0]].get('braille',{}) if cmd=='braillemessage' else tables['texts']
                        reference('scripts',id,path+[0],args[0],target,'盲文文本' if cmd=='braillemessage' else '对话文本')
                if cmd.startswith(('goto','call')) and args:
                    reference('scripts',id,path+[len(args)-1],args[-1],set(labels)|external,'脚本目标')
                if cmd=='trainerbattle_single' and len(args)>=3:
                    reference('scripts',id,path+[0],args[0],trainers,'训练师')
                    for j in (1,2):reference('scripts',id,path+[j],args[j],tables['texts'],'战斗对话')
                    if len(args)>3 and args[3] not in ('','TRUE','FALSE'):reference('scripts',id,path+[3],args[3],set(labels)|external,'战后脚本')
                if cmd in ('trainerbattle_rematch','trainerbattle_rematch_double'):
                    count=4 if cmd=='trainerbattle_rematch_double' else 3
                    if len(args)!=count:issue('scripts',id,path,'invalid_record',f'{cmd} 需要 {count} 个参数')
                    if args:reference('scripts',id,path+[0],args[0],trainers,'训练师')
                    for j in range(1,min(len(args),count)):reference('scripts',id,path+[j],args[j],tables['texts'],'再战对话')
                if cmd in ('giveitem','additem','removeitem','checkitem','checkitemspace') and args and args[0].startswith('ITEM_'):reference('scripts',id,path+[0],args[0][5:],items,'道具')
                if cmd in ('playse','playbgm','savebgm','fadenewbgm') and args and args[0].startswith('AUDIO_'):
                    kind='sfx' if cmd=='playse' else 'bgm'
                    if tables['audio'].get(args[0],{}).get('kind')!=kind:issue('scripts',id,path+[0],'audio_kind',f'{cmd} 需要存在的 {kind} 音频：{args[0]}')
    for row in tables['trainers']:
        id=authoring.row_id(row)
        for i,mon in enumerate(row.get('party',[])):
            reference('trainers',id,['party',i,'species'],mon.get('species'),species,'队伍物种')
            for j,move in enumerate(mon.get('moves',[])):reference('trainers',id,['party',i,'moves',j],move,moves,'队伍招式')
            held=mon.get('held_item')
            if held and held not in ('NONE','ITEM_NONE'):reference('trainers',id,['party',i,'held_item'],held.removeprefix('ITEM_'),items,'携带道具')
        for i,item in enumerate(row.get('items',[])):reference('trainers',id,['items',i],item.removeprefix('ITEM_'),items,'训练师道具')
    for id,row in tables['encounters'].items():
        reference('encounters',id,[],id,nodes,'遭遇地图')
        for i,mon in enumerate(row.get('mons',[])):reference('encounters',id,['mons',i,'species'],mon.get('species'),species,'遭遇物种')
        for kind in ('water','fishing','rock_smash'):
            for i,mon in enumerate((row.get(kind) or {}).get('mons',[])):reference('encounters',id,[kind,'mons',i,'species'],mon.get('species'),species,kind+' 遭遇物种')
    check('assets','registrations',lambda:authoring.studio_assets.registered_sprites(studio.ROOT,state['assets']))
    check('assets','registrations',lambda:authoring.studio_assets.registered_resources(studio.ROOT,state['assets']))
    for bundle in state['assets']['tilesets']:
        check('assets',bundle['id'],lambda:authoring.studio_assets.validate(copy.deepcopy(bundle)))
    for table,validate in [('rematches',lambda id,v:authoring.studio_rematches.validate(studio.ROOT,state,id,v)),('abilities',lambda id,v:authoring.studio_abilities.validate(studio.ROOT,id,v)),('audio',lambda id,v:authoring.studio_audio.validate(id,v)),('ui_scenes',lambda id,v:authoring.studio_ui.validate(studio.ROOT,id,v,state['assets'])),('map_settings',lambda id,v:authoring.studio_map_settings.validate(studio.ROOT,id,v,state)),('states',lambda id,v:authoring.studio_states.validate(id,v)),('starts',lambda id,v:authoring.studio_starts.validate(studio.ROOT,id,v,state))]:
        for id,value in tables[table].items():check(table,id,lambda:validate(id,value))
    for item in tables['items']:
        if 'studio_held' in item or 'studio_held_consume' in item:check('items',item['name'],lambda:authoring.studio_items.validate_held(studio.ROOT,item['name'],item.get('studio_held',[]),item.get('studio_held_consume',False)))
    known_abilities=authoring.studio_abilities.native_ids(studio.ROOT)|set(tables['abilities'])
    for id,mon in tables['pokemon'].items():
        for i,ability in enumerate(mon['species']['abilities']):reference('pokemon',id,['species','abilities',i],ability,known_abilities,'特性')
        cry=mon.get('cry_source','')
        if cry.startswith('AUDIO_') and tables['audio'].get(cry,{}).get('kind')!='cry':issue('pokemon',id,['cry_source'],'audio_kind','叫声引用需要存在的 cry 音频：'+cry)
    counts=Counter(i['severity'] for i in issues)
    return dict(revision=state['revision'],issues=issues,counts=dict(error=counts['error'],warning=counts['warning']),checked=dict(maps=len(nodes),scripts=len(scripts)-skipped['unconverted_scripts'],trainers=len(trainers),rematches=len(tables['rematches']),encounters=len(tables['encounters']),assets=len(state['assets']['tilesets'])),skipped=dict(skipped),limitations=['检查已解析的静态引用；动态出入口、指针文本和未转换脚本需实际试玩。','不检测地图可达性、岩层接缝、演出时序、原生引擎硬编码或存档迁移兼容。','只扫描可编辑脚本的内部引用；原生触发/地图脚本用于解析目标，不展开其内部指令。','无错误不代表已通过构建或完整章节试玩。'])


def report(operations=None,revision=None):
    state=authoring.snapshot();draft_error=None
    if operations:
        try:
            if revision is not None and revision!=state['revision']:raise ValueError('项目来源已变化，请重新载入草稿后检查')
            state=authoring.plan(operations,with_state=True)['state']
        except (ValueError,KeyError,TypeError,IndexError,FileExistsError) as e:draft_error=str(e)
    result=inspect(state);result['includes_draft']=bool(operations) and draft_error is None
    result['draft_error']=draft_error
    if draft_error:
        result['issues'].insert(0,dict(severity='error',table='project',id='content',path=['operations'],code='draft_invalid',message=draft_error))
        result['counts']['error']+=1
    return result
