"""Editor-authored 240x160 interface scenes, shared with the game renderer."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import re
import studio_assets
import studio_interfaces
import studio_hud
import studio_start_menu
import studio_bag_menu
import studio_party_menu
import studio_summary
import studio_pc
import studio_card_layout
import studio_shop
import studio_battle_actions


def path(root):return root/'assets/editor/ui-scenes.json'

SCENES={'trainer_card':'训练师卡图块布局','battle_actions':'战斗行动菜单','shop':'商店界面','pc_storage':'PC箱子','summary':'宝可梦摘要','party_menu':'队伍页面','bag_menu':'背包页面','start_menu':'暂停菜单','title':'静态标题布局','dialogue':'剧情对话框','signpost':'告示牌对话框','battle_hud':'战斗状态框'}

def default():return dict(enabled=False,background='#183040',layers=[dict(kind='text',x=60,y=40,text='MY ADVENTURE',color='#F8D878',scale=1,blink=0),dict(kind='text',x=76,y=120,text='PRESS START',color='#FFFFFF',scale=1,blink=30)])


def window_default(signpost=False):
    colors=['#73CEA5','#FFFFFF','#636363','#D6D6CE','#E70808','#FFBD73','#219C08','#94F794','#3152CE','#A5C6F7','#FFFFFF','#D6E7F7','#A5D6E7','#E7F7FF','#73A5C6','#4A73A5']
    if signpost:
        for i in (11,12,14):colors[i]='#CECEDE'
        colors[15]='#6B737B'
    return dict(enabled=False,y=112,palette=colors,frame=None)


def window_previews(root):
    result={}
    for name,file,w in [('dialogue','frame.bin',48),('signpost','signpost.bin',40)]:
        raw=(root/'assets/text_window'/file).read_bytes();out=[0]*(240*48)
        def put(tile,flip,col,row):
            for y in range(8):
                for x in range(8):
                    sx=tile%(w//8)*8+x;sy=tile//(w//8)*8+(7-y if flip else y)
                    b=raw[sy*(w//2)+sx//2];out[(row*8+y)*240+col*8+x]=(b>>4 if sx%2==0 else b&15)
        for x in range(2,28):put(2,False,x,0);put(2,True,x,5)
        for tile,col in [(0,0),(1,1),(3,28),(4,29)]:put(tile,False,col,0);put(tile,True,col,5)
        for row in range(1,5):
            taper=row in (1,3 if name=='signpost' else 4)
            for tile,col in zip((5,6,8,9) if taper else (10,11,12,13),(0,1,28,29)):put(tile,row>=3,col,row)
        result[name]=out
    return result

def attach(root,state,digest):
    p=path(root);raw=p.read_bytes() if p.exists() else b'';doc=json.loads(raw) if raw else dict(version=1,scenes={'title':default()})
    for id in ('dialogue','signpost'):doc['scenes'].setdefault(id,window_default(id=='signpost'))
    doc['scenes'].setdefault('battle_actions',studio_battle_actions.default())
    doc['scenes'].setdefault('shop',studio_shop.default())
    doc['scenes'].setdefault('trainer_card',studio_card_layout.default(root))
    doc['scenes'].setdefault('pc_storage',studio_pc.default(root))
    doc['scenes'].setdefault('summary',studio_summary.default(root))
    doc['scenes'].setdefault('party_menu',studio_party_menu.default(root))
    doc['scenes'].setdefault('bag_menu',studio_bag_menu.default())
    doc['scenes'].setdefault('start_menu',studio_start_menu.default())
    doc['scenes'].setdefault('battle_hud',studio_hud.default(root))
    state['docs'][p]=doc;state['tables']['ui_scenes']=doc['scenes'];digest.update(str(p).encode()+raw)

def font(root):
    codes=json.loads((root/'assets/font/charmap.json').read_text());raw=(root/'assets/font/latin_normal.bin').read_bytes();widths=(root/'assets/font/latin_widths.bin').read_bytes()
    return {c:dict(width=widths[code],pixels=[(raw[code*64+y*4+x//4]>>((3-x%4)*2))&3 for y in range(16) for x in range(16)]) for c,code in codes.items() if len(c)==1 and 32<=ord(c)<=126 and c!='$' and isinstance(code,int) and code<len(widths) and code*64+64<=len(raw)}

def images(assets):
    return [dict(asset=b['id'],sprite=s['id'],name=b['name']+' / '+s['name'],width=s['width'],height=s['height'],frames=len(s['frames'])) for b in assets['tilesets'] for s in b.get('sprites',[])]


def validate_saved_images(root,assets):
    p=path(root)
    if p.exists():
        for id,scene in json.loads(p.read_text())['scenes'].items():validate(root,id,scene,assets)


def validate(root,id,value,assets=None):
    if studio_interfaces.custom_id(id):return studio_interfaces.validate(root,value,assets)
    if id=='battle_actions':return studio_battle_actions.validate(value,font(root))
    if id=='trainer_card':return studio_card_layout.validate(value)
    if id=='shop':return studio_shop.validate(value)
    if id=='pc_storage':return studio_pc.validate(root,value)
    if id=='summary':return studio_summary.validate(root,value,font(root))
    if id=='party_menu':return studio_party_menu.validate(root,value)
    if id=='bag_menu':return studio_bag_menu.validate(value,font(root))
    if id=='start_menu':return studio_start_menu.validate(value,font(root))
    if id=='battle_hud':return studio_hud.validate(root,value)
    if id in ('dialogue','signpost'):return validate_window(root,value,assets)
    if id!='title':raise ValueError('未知界面场景')
    if not isinstance(value,dict) or set(value)!={'enabled','background','layers'} or type(value['enabled']) is not bool:raise ValueError('界面场景需要 enabled / background / layers')
    def color(v):
        if not isinstance(v,str) or not re.fullmatch('#[0-9A-Fa-f]{6}',v):raise ValueError('颜色需要 #RRGGBB')
    def integer(v,lo,hi):
        if type(v) is not int or not lo<=v<=hi:raise ValueError('界面坐标或尺寸超出范围')
    color(value['background']);layers=value['layers']
    if not isinstance(layers,list) or len(layers)>64:raise ValueError('界面最多 64 个图层')
    glyphs=font(root)
    available={(v["asset"],v["sprite"]):v for v in images(assets if assets is not None else studio_assets.library(root))}
    for layer in layers:
        if not isinstance(layer,dict):raise ValueError('界面图层格式错误')
        kind=layer.get('kind');keys={'kind','x','y'}|({'color','width','height'} if kind=='rect' else {'color','text','scale','blink'} if kind=='text' else {'asset','sprite','frame','scale'} if kind=='image' else set())
        if kind not in ('text','rect','image') or not keys<=set(layer) or set(layer)-keys-({'animation'} if kind=='image' else set()):raise ValueError('图层支持 text / rect / image 及对应字段')
        integer(layer['x'],0,239);integer(layer['y'],0,159)
        if kind!='image':color(layer['color'])
        if kind=='rect':integer(layer['width'],1,240-layer['x']);integer(layer['height'],1,160-layer['y'])
        elif kind=='image':
            if not isinstance(layer['asset'],str) or not isinstance(layer['sprite'],str):raise ValueError('图片图层需要素材集和精灵标识')
            sprite=available.get((layer['asset'],layer['sprite']))
            if sprite is None:raise ValueError('界面引用未知图片：'+layer['asset']+'/'+layer['sprite'])
            integer(layer['frame'],0,sprite['frames']-1);integer(layer['scale'],1,3)
            animation=layer.get('animation')
            if animation is not None:
                if not isinstance(animation,dict) or set(animation)!={'frames','ticks','delay','mode'}:raise ValueError('图片动画需要 frames/ticks/delay/mode')
                frames=animation['frames']
                if not isinstance(frames,list) or not 1<=len(frames)<=64:raise ValueError('图片动画需要 1–64 个帧索引')
                for frame in frames:integer(frame,0,sprite['frames']-1)
                integer(animation['ticks'],1,600);integer(animation['delay'],0,3600)
                if animation['mode'] not in ('loop','once','ping_pong'):raise ValueError('图片动画模式需要 loop/once/ping_pong')
            if layer['x']+sprite['width']*layer['scale']>240 or layer['y']+sprite['height']*layer['scale']>160:raise ValueError('界面图片超出画布')
        else:
            text=layer['text']
            if not isinstance(text,str) or not 1<=len(text)<=80 or any(c not in glyphs for c in text):raise ValueError('标题文字需要游戏字体支持的可打印拉丁字符，1–80 字符')
            integer(layer['scale'],1,3);integer(layer['blink'],0,240)
            if layer['x']+sum(glyphs[c]['width'] for c in text)*layer['scale']>240 or layer['y']+16*layer['scale']>160:raise ValueError('标题文字超出画布')


def validate_window(root,value,assets=None):
    if not isinstance(value,dict) or set(value)!={'enabled','y','palette','frame'} or type(value['enabled']) is not bool:raise ValueError('对话框需要 enabled / y / palette / frame')
    studio_assets.integer(value['y'],0,112)
    if not isinstance(value['palette'],list) or len(value['palette'])!=16 or any(not isinstance(c,str) or not re.fullmatch('#[0-9A-Fa-f]{6}',c) for c in value['palette']):raise ValueError('对话框需要 16 个 #RRGGBB 颜色')
    frame=value['frame']
    if frame is None:return
    if not isinstance(frame,dict) or set(frame)!={'asset','sprite','frame'} or any(not isinstance(frame[k],str) for k in ('asset','sprite')):raise ValueError('边框图片需要 asset / sprite / frame')
    available=images(assets if assets is not None else studio_assets.library(root))
    sprite=next((s for s in available if (s['asset'],s['sprite'])==(frame['asset'],frame['sprite'])),None)
    if sprite is None:raise ValueError('对话框引用未知图片')
    if (sprite['width'],sprite['height'])!=(24,24):raise ValueError('对话边框需要 24×24 九宫格精灵，每格 8×8')
    studio_assets.integer(frame['frame'],0,sprite['frames']-1)
