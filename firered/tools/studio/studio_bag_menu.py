"""Bag layout shared by field/battle rendering and the editor."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re
import studio_resources

POSITIONS={'list':'道具列表','title':'口袋标题','bag':'背包图案','description':'道具说明','icon':'道具图标'}
POCKETS=['ITEMS','POKE_BALLS','TM_CASE','BERRY_POUCH','KEY_ITEMS']
ACTIONS=['USE','GIVE','TOSS','CANCEL','REGISTER','DESELECT','CHECK','WALK','OPEN']
COLORS={'background':'页面底色','panel':'列表底色','border':'边框','ink':'列表文字','shadow':'文字阴影','description':'说明底色','description_ink':'说明文字'}

def default():
    return dict(enabled=False,positions=dict(list=dict(x=80,y=0),title=dict(x=4,y=8),bag=dict(x=8,y=36),description=dict(x=40,y=114),icon=dict(x=8,y=124)),list_width=160,rows=6,row_height=16,colors=dict(background='#1888B8',panel='#F8F8F8',border='#404040',ink='#636363',shadow='#D6D6CE',description='#007BC6',description_ink='#FFFFFF'),pockets=dict(zip(POCKETS,['ITEMS','BALLS','TMS','BERRIES','KEY ITEMS'])),actions={a:a for a in ACTIONS},cancel_label='CANCEL',close_description='CLOSE BAG')

def schema(root,preview=True):
    result=dict(positions=POSITIONS,pockets=POCKETS,actions=ACTIONS,colors=COLORS)
    if preview:
        result['images']={}
        bag=studio_resources.rgba(root,'bag/bag_male.bin',64,64)
        if bag:result['images']['bag']=studio_resources.png(bag)
        cards=studio_resources.record_resources(root,'items','POTION',dict(name='POTION',display='POTION'))
        if cards['cards']:result['images']['icon']=cards['cards'][0]['image']
    return result

def validate(value,glyphs):
    if not isinstance(value,dict) or set(value)!=set(default()) or type(value['enabled']) is not bool:raise ValueError('背包界面字段不完整')
    for key,lo,hi in [('list_width',120,240),('rows',1,6),('row_height',16,24)]:
        if type(value[key]) is not int or not lo<=value[key]<=hi:raise ValueError('背包列表尺寸无效')
    p=value['positions']
    if not isinstance(p,dict) or set(p)!=set(POSITIONS):raise ValueError('背包布局需要全部组件')
    sizes={'list':(value['list_width'],value['rows']*value['row_height']+8),'title':(72,16),'bag':(64,64),'description':(160,44),'icon':(24,24)}
    for key,pos in p.items():
        w,h=sizes[key]
        if not isinstance(pos,dict) or set(pos)!={'x','y'} or any(type(v) is not int or v<0 for v in pos.values()) or pos['x']+w>240 or pos['y']+h>160:raise ValueError('背包组件超出画面：'+key)
        if key=='list' and pos['y']+h>112:raise ValueError('道具列表须位于说明区上方')
    colors=value['colors']
    if not isinstance(colors,dict) or set(colors)!=set(COLORS) or any(not isinstance(v,str) or not re.fullmatch('#[0-9A-Fa-f]{6}',v) for v in colors.values()):raise ValueError('背包颜色需要 #RRGGBB')
    def text(v,maxwidth):
        if not isinstance(v,str) or not v or len(v)>80 or any(c not in glyphs for c in v) or sum(glyphs[c]['width'] for c in v)>maxwidth:raise ValueError('背包文字无效或超过可显示宽度')
    for key,ids,width in [('pockets',POCKETS,72),('actions',ACTIONS,64)]:
        if not isinstance(value[key],dict) or set(value[key])!=set(ids):raise ValueError('背包口袋/动作标识不完整')
        for v in value[key].values():text(v,width)
    text(value['cancel_label'],value['list_width']-48);text(value['close_description'],160)
