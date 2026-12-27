"""Native battle HUD layout and color overrides shared by Studio and AI."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import io
import json
import re
from PIL import Image

ROLES={
    'single_player':dict(label='单打 · 我方',x=126,y=73,width=104,height=39,art='player'),
    'single_opponent':dict(label='单打 · 对方',x=12,y=14,width=101,height=31,art='opponent'),
    'double_player_left':dict(label='双打 · 我方左',x=127,y=59,width=101,height=28,art='doubles_player'),
    'double_opponent_left':dict(label='双打 · 对方左',x=12,y=3,width=101,height=28,art='doubles_opponent'),
    'double_player_right':dict(label='双打 · 我方右',x=139,y=84,width=101,height=28,art='doubles_player'),
    'double_opponent_right':dict(label='双打 · 对方右',x=0,y=28,width=101,height=28,art='doubles_opponent'),
    'safari':dict(label='狩猎区 · 球数',x=126,y=56,width=112,height=38,art='safari'),
}

def rgb(p):return '#'+bytes(p[:3]).hex().upper()

def colors(root):
    base=root/'assets/battle_interface';pal=(base/'palette.bin').read_bytes();rows={}
    labels=['黑色','文字','面板底色','文字阴影','装饰浅色','装饰中间色','边框','经验槽底色','装饰深色','黄色','女性符号','男性符号 / 经验条','蓝色','绿色','红色','浅蓝']
    for i in range(16):rows[rgb(pal[i*4:i*4+4])]=labels[i]
    raw=(base/'elements.bin').read_bytes()
    for name,e in json.loads((base/'elements.json').read_text())['elements'].items():
        pixels=raw[e['offset']:e['offset']+e['tiles']*256]
        for i in range(0,len(pixels),4):
            if pixels[i+3]:rows.setdefault(rgb(pixels[i:i+4]),name)
    return rows

def default(root):return dict(enabled=False,positions={id:dict(x=v['x'],y=v['y']) for id,v in ROLES.items()},colors={c:c for c in colors(root)})

def validate(root,value):
    if not isinstance(value,dict) or set(value)!={'enabled','positions','colors'} or type(value['enabled']) is not bool:raise ValueError('战斗 HUD 需要 enabled / positions / colors')
    positions=value['positions']
    if not isinstance(positions,dict) or set(positions)!=set(ROLES):raise ValueError('HUD 需要全部单打、双打及狩猎区布局')
    for id,at in positions.items():
        r=ROLES[id]
        if not isinstance(at,dict) or set(at)!={'x','y'} or any(type(at[k]) is not int for k in ('x','y')):raise ValueError('HUD 坐标需要整数 x / y')
        if not 0<=at['x']<=240-r['width'] or not 0<=at['y']<=112-r['height']:raise ValueError('HUD 的静止位置必须位于消息框上方的战斗区域内')
    palette=value['colors']
    if not isinstance(palette,dict) or set(palette)!=set(colors(root)) or any(not isinstance(c,str) or not re.fullmatch('#[0-9A-Fa-f]{6}',c) for c in palette.values()):raise ValueError('HUD 配色需保留全部原色键，颜色为 #RRGGBB')

def schema(root,preview=True):
    result=dict(roles=ROLES,colors=[dict(id=c,label=label) for c,label in colors(root).items()])
    if not preview:return result
    base=root/'assets/battle_interface'
    def png(raw,w,h):
        out=io.BytesIO();Image.frombytes('RGBA',(w,h),raw).save(out,format='PNG');return 'data:image/png;base64,'+base64.b64encode(out.getvalue()).decode()
    result['images']={name:png((base/f'healthbox_{name}.bin').read_bytes(),128,h) for name,h in [('player',64),('opponent',32),('doubles_player',32),('doubles_opponent',32),('safari',64)]}
    raw=(base/'elements.bin').read_bytes();result['elements']={}
    for name,e in json.loads((base/'elements.json').read_text())['elements'].items():
        data=raw[e['offset']:e['offset']+e['tiles']*256];width=e['tiles']*8
        raster=b''.join(data[t*256+y*32:t*256+y*32+32] for y in range(8) for t in range(e['tiles']))
        result['elements'][name]=png(raster,width,8)
    codes=json.loads((root/'assets/font/charmap.json').read_text());codes['<LV>']=0x105
    raw=(root/'assets/font/latin_small.bin').read_bytes();widths=(root/'assets/font/small_widths.bin').read_bytes()
    result['font']={c:dict(width=widths[code],pixels=[(raw[code*32+y*2+x//4]>>((3-x%4)*2))&3 for y in range(16) for x in range(8)]) for c,code in codes.items() if (len(c)==1 and 32<=ord(c)<=126 or c=='<LV>') and isinstance(code,int) and code<len(widths) and code*32+32<=len(raw)}
    return result
