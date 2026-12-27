"""Custom interactive scenes; layout reuses the native title layer contract."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re
import copy
import json
import studio_assets


def custom_id(value):
    return isinstance(value,str) and re.fullmatch(r'STUDIO_UI_[A-Z0-9_]{1,64}',value) is not None


def default():
    return dict(kind='interface',layout=dict(enabled=True,background='#183040',layers=[]),
                buttons=[dict(id='CLOSE',label='CLOSE',x=80,y=120,width=80,height=24,result=0)],
                initial=0,cancel_result=127,navigation='spatial',colors=dict(button='#304858',selected='#587868',text='#FFFFFF',border='#A0B8C0'))


def validate(root,value,assets):
    import studio_ui
    if not isinstance(value,dict) or set(value)-{'navigation','list_layout','details'}!={'kind','layout','buttons','initial','cancel_result','colors'} or value['kind']!='interface':
        raise ValueError('自定义界面需要 kind=interface、layout、buttons、initial、cancel_result、colors')
    if value.get('navigation','list') not in ('list','spatial'):raise ValueError('导航方式需要 list 或 spatial')
    scrolling=value.get('list_layout')
    if 'list_layout' in value:
        if not isinstance(scrolling,dict) or set(scrolling)!={'x','y','width','row_height','rows'}:raise ValueError('滚动列表需要 x/y/width/row_height/rows')
        for k,lo,hi in [('x',0,239),('y',0,159),('width',20,240),('row_height',20,160),('rows',1,8)]:studio_assets.integer(scrolling[k],lo,hi)
        if scrolling['x']+scrolling['width']>240 or scrolling['y']+scrolling['row_height']*scrolling['rows']>160:raise ValueError('滚动列表超出画布')
        if value.get('navigation','list')!='list':raise ValueError('滚动列表使用 list 导航')
    details=value.get('details')
    if 'details' in value:
        if not isinstance(details,dict) or set(details)!={'x','y','width','height','color'}:raise ValueError('详情区域需要 x/y/width/height/color')
        for k,lo,hi in [('x',0,239),('y',0,159),('width',1,240),('height',16,160)]:studio_assets.integer(details[k],lo,hi)
        if details['x']+details['width']>240 or details['y']+details['height']>160:raise ValueError('详情区域超出画布')
        if not isinstance(details['color'],str) or not re.fullmatch(r'#[0-9A-Fa-f]{6}',details['color']):raise ValueError('详情文字颜色无效')
    layout=copy.deepcopy(value['layout'])
    if isinstance(layout,dict) and isinstance(layout.get('layers'),list):
        glyphs=studio_ui.font(root);digit=max('0123456789',key=lambda c:glyphs[c]['width'])
        for layer in layout['layers']:
            if isinstance(layer,dict) and 'binding' in layer:
                binding=layer.pop('binding')
                if layer.get('kind')!='text' or not isinstance(binding,dict) or set(binding)!={'var','suffix'}:raise ValueError('动态文字需要 text 图层及 binding.var/suffix')
                if not isinstance(binding['var'],str) or not re.fullmatch(r'VAR_[A-Za-z0-9_]+',binding['var']):raise ValueError('动态文字变量标识无效')
                if not isinstance(binding['suffix'],str) or not isinstance(layer.get('text'),str):raise ValueError('动态文字前后缀需要字符串')
                layer['text']=layer['text']+digit*5+binding['suffix']
    studio_ui.validate(root,'title',layout,assets)
    if not value['layout']['enabled']:raise ValueError('自定义界面布局必须启用')
    buttons=value['buttons']
    if not isinstance(buttons,list) or not 1<=len(buttons)<=(64 if scrolling else 16):raise ValueError('自由布局需要 1–16 个按钮，滚动列表需要 1–64 个按钮')
    glyphs=studio_ui.font(root);ids=set()
    for button in buttons:
        if not isinstance(button,dict) or set(button)-{'condition','description'}!={'id','label','x','y','width','height','result'}:raise ValueError('界面按钮字段无效')
        if 'description' in button:
            description=button['description']
            if not isinstance(description,str) or len(description)>640:raise ValueError('按钮说明需要最多640字符的文字')
            lines=description.split('\n')
            if len(lines)>10 or any(len(line)>80 or any(c not in glyphs for c in line) for line in lines):raise ValueError('按钮说明需要最多10行受支持文字，每行最多80字符')
            if details and (len(lines)*16>details['height'] or any(sum(glyphs[c]['width'] for c in line)>details['width'] for line in lines)):raise ValueError('按钮说明超出详情区域，请调整换行或区域尺寸')
        if 'condition' in button:
            c=button['condition']
            if not isinstance(c,dict) or c.get('kind') not in ('flag','var'):raise ValueError('按钮条件需要 flag 或 var')
            if set(c)!=({'kind','id','value'} if c['kind']=='flag' else {'kind','id','value','op'}):raise ValueError('按钮条件字段无效')
            if not isinstance(c['id'],str) or not re.fullmatch(('FLAG' if c['kind']=='flag' else 'VAR')+r'_[A-Za-z0-9_]+',c['id']):raise ValueError('按钮条件状态标识无效')
            if c['kind']=='flag':
                if type(c['value']) is not bool:raise ValueError('按钮标记条件需要布尔值')
            else:
                studio_assets.integer(c['value'],0,65535)
                if c['op'] not in ('eq','ne','ge','le'):raise ValueError('按钮变量比较需要 eq/ne/ge/le')
        id=button['id']
        if not isinstance(id,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',id) or id in ids:raise ValueError('按钮标识需要唯一大写标识')
        ids.add(id)
        for key,lo,hi in [('x',0,239),('y',0,159),('width',12,240),('height',20,160),('result',0,65535)]:studio_assets.integer(button[key],lo,hi)
        if button['x']+button['width']>240 or button['y']+button['height']>160:raise ValueError('按钮超出界面画布')
        label=button['label']
        if not isinstance(label,str) or not label or any(c not in glyphs for c in label) or sum(glyphs[c]['width'] for c in label)>(scrolling['width']-16 if scrolling else button['width']-8):raise ValueError('按钮文字不受支持或超出按钮')
    studio_assets.integer(value['initial'],0,len(buttons)-1)
    if value['cancel_result'] is not None:studio_assets.integer(value['cancel_result'],0,65535)
    if value['cancel_result'] is None and all('condition' in b for b in buttons):raise ValueError('禁止取消的界面至少需要一个无条件按钮')
    colors=value['colors']
    if not isinstance(colors,dict) or set(colors)!={'button','selected','text','border'} or any(not isinstance(c,str) or not re.fullmatch(r'#[0-9A-Fa-f]{6}',c) for c in colors.values()):raise ValueError('界面按钮颜色无效')


def rename(root,state,old,new,references):
    """Rename an authored scene and only typed showinterface operands."""
    rows=state['tables']['ui_scenes']
    if not custom_id(old) or not custom_id(new):raise ValueError('仅自定义 STUDIO_UI_ 界面支持重命名')
    if old not in rows:raise ValueError('待重命名界面不存在')
    if old==new or new in rows or references(state,new):raise ValueError('新界面标识已存在或被引用')
    def contains(value):
        if isinstance(value,dict):return old in value or new in value or any(contains(v) for v in value.values())
        if isinstance(value,list):return any(contains(v) for v in value)
        return value in (old,new)
    for source in (root/'assets/editor').rglob('*.json'):
        if source not in state['docs'] and contains(json.loads(source.read_text())):
            raise ValueError('界面仍被未支持迁移的编辑器资源引用：'+str(source))
    edits=[]
    for ref in references(state,old):
        table=ref.get('table');at=ref.get('path',[])
        if table in ('texts','states'):continue
        if table=='scripts' and len(at)==5 and at[0]=='stmts' and at[3:]==[1,0]:
            step=state['tables']['scripts'][ref['id']]['stmts'][at[1]][at[2]]
            if step[0]=='showinterface' and len(step[1])==1:
                edits.append((ref['id'],step));continue
        raise ValueError('界面仍被引擎或未支持迁移的资源引用：'+str(ref))
    affected={('ui_scenes',old),('ui_scenes',new)}
    for id,step in edits:step[1][0]=new;affected.add(('scripts',id))
    rows[new]=rows.pop(old)
    return affected
