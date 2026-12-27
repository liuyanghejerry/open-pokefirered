"""Shop presentation shared by authoring, AI and native shop rendering."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re

POSITIONS = dict(money=(8,8),tabs=(13,40),list=(88,8),tm_list=(88,8),
                 quantity=(136,72),bag_count=(8,88),message=(16,120),
                 description=(40,112),tm_description=(96,96),tm_name=(8,112),
                 icon=(8,124),confirm=(168,72))
SIZES = dict(money=(64,24),tabs=(64,28),list=(136,96),tm_list=(136,80),
             quantity=(96,32),bag_count=(104,16),message=(208,32),
             description=(200,48),tm_description=(144,64),tm_name=(80,32),
             icon=(24,24),confirm=(48,32))
COLORS = dict(panel='#F8F8F8',border='#404040',ink='#585858',accent='#C03030')

def default():
    return dict(enabled=False,shop_positions={k:dict(x=x,y=y) for k,(x,y) in POSITIONS.items()},
                rows=dict(normal=6,tm=5),colors=dict(COLORS))

def schema():return dict(sizes={k:dict(width=w,height=h) for k,(w,h) in SIZES.items()},colors=list(COLORS),row_height=16)

def validate(v):
    if not isinstance(v,dict) or set(v)!=set(default()) or type(v['enabled']) is not bool:raise ValueError('商店界面需要完整配置和布尔启用开关')
    rows=v['rows']
    if not isinstance(rows,dict) or set(rows)!={'normal','tm'} or any(type(n) is not int or not 2<=n<=6 for n in rows.values()) or rows['tm']>5:raise ValueError('普通商店2–6行，TM商店2–5行')
    positions=v['shop_positions']
    if not isinstance(positions,dict) or set(positions)!=set(POSITIONS):raise ValueError('商店窗口位置字段不完整')
    for key,p in positions.items():
        if not isinstance(p,dict) or set(p)!={'x','y'} or any(type(n) is not int for n in p.values()):raise ValueError('商店位置须为整数坐标')
        w,h=SIZES[key]
        if key in ('list','tm_list'):h=rows['tm' if key=='tm_list' else 'normal']*16
        if p['x']<0 or p['y']<0 or p['x']+w>240 or p['y']+h>160:raise ValueError('商店窗口越出240×160画面：'+key)
        # Keep the native eight-pixel arrow margin; its bob may clip as in the native layout.
        if key in ('list','tm_list') and (p['y']<8 or p['y']+h+8>160):
            raise ValueError('列表上下须为滚动箭头留出8像素')
        if key=='quantity' and (p['y']<10 or p['y']+h+10>160):raise ValueError('数量窗口上下须为箭头留出10像素')
    if not isinstance(v['colors'],dict) or set(v['colors'])!=set(COLORS) or any(not isinstance(c,str) or not re.fullmatch('#[0-9A-Fa-f]{6}',c) for c in v['colors'].values()):raise ValueError('商店颜色须使用#RRGGBB')
