"""Lossless native trainer-card tilemap layouts, shared by manual and AI authoring."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import struct

POSITIONS={
 'front_name':(28,37,120,16,'正面姓名'), 'front_id':(150,18,80,16,'训练师编号'),
 'front_money':(28,64,116,16,'金钱'), 'front_dex':(28,80,148,16,'图鉴数量'),
 'front_time':(28,96,116,16,'游戏时间'), 'front_portrait':(165,44,64,64,'训练师人物'),
 'back_name':(146,19,84,16,'背面姓名'), 'back_hof':(18,43,216,16,'首次名人堂'),
 'back_links':(18,59,216,16,'联机胜负'), 'back_trades':(18,75,216,16,'交换次数'),
 'back_union':(18,91,216,16,'联盟房间'), 'back_berry':(18,107,216,16,'树果粉碎'),
}

MAPS={'background':'bg.bin','front':'front.bin','back':'back.bin'}

def default(root):
    return dict(enabled=False,card_positions={k:dict(x=v[0],y=v[1]) for k,v in POSITIONS.items()},card_maps={k:list(struct.unpack('<600H',(root/'assets/trainer_card'/file).read_bytes())) for k,file in MAPS.items()})

def validate(value):
    if not isinstance(value,dict) or not {'enabled','card_maps'}<=set(value) or set(value)-{'enabled','card_maps','card_positions'} or type(value['enabled']) is not bool:raise ValueError('训练师卡布局需要enabled与card_maps')
    positions=value.get('card_positions',{})
    if not isinstance(positions,dict) or set(positions)-set(POSITIONS):raise ValueError('卡片控件标识无效')
    for key,p in positions.items():
        if not isinstance(p,dict) or set(p)!={'x','y'} or any(type(n) is not int for n in p.values()):raise ValueError('卡片控件坐标需要整数')
        _,_,w,h,_=POSITIONS[key]
        if p['x']<0 or p['y']<0 or p['x']+w>240 or p['y']+h>160:raise ValueError('卡片控件超出画布：'+key)
    maps=value['card_maps']
    if not isinstance(maps,dict) or set(maps)!=set(MAPS):raise ValueError('训练师卡需要背景、正面、背面三张布局')
    for name,cells in maps.items():
        if not isinstance(cells,list) or len(cells)!=600:raise ValueError('训练师卡布局为30×20格')
        for entry in cells:
            if type(entry) is not int or not 0<=entry<=65535 or entry&1023>=192 or entry>>12>4:raise ValueError('卡片图块编号或调色板无效')

def schema(root):
    import studio_resources
    portrait=studio_resources.rgba(root,'trainer_pics/red_front_pic.bin',64,64)
    raw=(root/'assets/trainer_card/cards_pal.bin').read_bytes()[:144]
    raw+=(root/'assets/trainer_card/badges_pal.bin').read_bytes()
    raw+=(root/'assets/trainer_card/star_pal.bin').read_bytes()
    return dict(portrait=studio_resources.png(portrait) if portrait else None,positions={k:dict(x=x,y=y,width=w,height=h,label=label) for k,(x,y,w,h,label) in POSITIONS.items()},width=30,height=20,tiles=192,palettes=['#'+raw[i:i+3].hex() for i in range(0,len(raw),3)],maps=list(MAPS))
