"""Editable field menu presentation; actions retain native game semantics."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re

ACTIONS={'pokedex':'图鉴','party':'队伍','bag':'背包','player':'训练师卡','save':'保存','options':'设置','exit':'退出'}
COLORS={'background':'面板底色','border':'边框','ink':'菜单文字','shadow':'文字阴影','help_background':'说明底色','help_ink':'说明文字'}

def default():
    labels=['POKEDEX','POKEMON','BAG','{PLAYER}','SAVE','OPTION','EXIT']
    descriptions=['View your POKEDEX.','View your party.','Open your BAG.','View your trainer card.','Save your progress.','Change game options.','Return to the adventure.']
    return dict(enabled=False,x=132,y=4,width=104,rows=5,row_height=18,colors=dict(background='#F8F8F8',border='#404040',ink='#585858',shadow='#D6D6CE',help_background='#007BC6',help_ink='#FFFFFF'),entries=[dict(action=a,label=l,description=d,visible=True) for a,l,d in zip(ACTIONS,labels,descriptions)])

def validate(value,glyphs):
    if not isinstance(value,dict) or set(value)!=set(default()) or type(value['enabled']) is not bool:raise ValueError('暂停菜单字段不完整')
    for key,lo,hi in [('x',0,239),('y',0,119),('width',48,240),('rows',1,6),('row_height',16,24)]:
        if type(value[key]) is not int or not lo<=value[key]<=hi:raise ValueError('暂停菜单尺寸或坐标无效：'+key)
    if value['x']+value['width']>240 or value['y']+16+value['rows']*value['row_height']>120:raise ValueError('暂停菜单超出画面或覆盖底部说明区')
    colors=value['colors']
    if not isinstance(colors,dict) or set(colors)!=set(COLORS) or any(not isinstance(v,str) or not re.fullmatch('#[0-9A-Fa-f]{6}',v) for v in colors.values()):raise ValueError('暂停菜单颜色需要 #RRGGBB')
    entries=value['entries']
    if not isinstance(entries,list) or len(entries)!=len(ACTIONS):raise ValueError('暂停菜单需要七个动作，可排序或隐藏')
    seen=set()
    def width(text):
        if any(c not in glyphs for c in text):raise ValueError('菜单文字需要游戏字体支持的可打印拉丁字符')
        return sum(glyphs[c]['width'] for c in text)
    for e in entries:
        if not isinstance(e,dict) or set(e)!={'action','label','description','visible'} or not isinstance(e['action'],str) or e['action'] not in ACTIONS or e['action'] in seen or type(e['visible']) is not bool:raise ValueError('菜单动作无效或重复')
        seen.add(e['action'])
        if not isinstance(e['label'],str) or not 1<=len(e['label'])<=40:raise ValueError('菜单文字长度无效')
        label_width=7*max(v['width'] for v in glyphs.values()) if e['label']=='{PLAYER}' else width(e['label'])
        if label_width>value['width']-24:raise ValueError('菜单文字超出面板宽度')
        if not isinstance(e['description'],str) or len(e['description'])>160:raise ValueError('菜单说明过长')
        lines=e['description'].split('\n')
        if len(lines)>2 or any(width(line)>236 for line in lines):raise ValueError('菜单说明最多两行，每行须在画面内')
    if not any(e['visible'] for e in entries):raise ValueError('至少保留一个可见菜单动作')
