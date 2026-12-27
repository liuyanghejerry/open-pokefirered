"""Presentation of the shared single/double/Safari two-by-two action menu."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re
PALETTE=['#293131','#8C8CCE','#736B84','#DED6DE','#4A4A6B','#ADBDAD','#FFFFFF','#4A4A4A','#D6D6CE','#D6CED6']
def default():
    return dict(enabled=False,action_origin=dict(x=120,y=112),labels=dict(fight='FIGHT',bag='BAG',party='POKEMON',run='RUN',ball='BALL',bait='BAIT',rock='ROCK'),colors={k:k for k in PALETTE})
def schema(root,preview=True):
    out=dict(width=120,height=48,label_offsets=[[16,10],[72,10],[16,26],[72,26]],colors=PALETTE)
    if preview:
        from PIL import Image,ImageColor
        import studio_resources
        image=Image.new('RGBA',(120,48))
        top=['#293131','#293131','#8C8CCE','#736B84','#736B84','#DED6DE']
        bottom=['#293131','#293131','#4A4A6B','#736B84','#736B84','#DED6DE']
        for y in range(48):
            for x in range(120):
                a=min(x,y);b=min(119-x,47-y);d=min(a,b)
                c='#FFFFFF' if d>=6 else (top if a<=b else bottom)[d]
                image.putpixel((x,y),(*ImageColor.getrgb(c),255))
        source=(root/'crates/firered-app/src/battle/windows.rs').read_text()
        colors=dict(K='#293131',X='#4A4A6B',A='#8C8CCE',L='#736B84',G='#ADBDAD',s='#DED6DE')
        colors['.']='#FFFFFF'
        for name,ox,oy in [('TL',0,0),('TR',112,0),('BL',0,40),('BR',112,40)]:
            match=re.search(r'const WINB_'+name+r': \[&str; 8\] = \[(.*?)\];',source,re.S)
            if not match:raise ValueError('战斗菜单原生边框数据缺失')
            rows=re.findall(r'"([^"\n]+)"',match.group(1))
            for y,row in enumerate(rows):
                for x,c in enumerate(row):
                    if c in colors:image.putpixel((ox+x,oy+y),(*ImageColor.getrgb(colors[c]),255))
        out['images']={'window':studio_resources.png(image)}
    return out
def validate(v,glyphs):
    if not isinstance(v,dict) or set(v)!=set(default()) or type(v['enabled']) is not bool:raise ValueError('战斗行动菜单需要完整配置')
    p=v['action_origin']
    if not isinstance(p,dict) or set(p)!={'x','y'} or any(type(n) is not int for n in p.values()) or not 0<=p['x']<=120 or not 0<=p['y']<=112:raise ValueError('行动菜单120×48窗口须在画面内')
    labels=v['labels']
    if not isinstance(labels,dict) or set(labels)!=set(default()['labels']):raise ValueError('必须保留普通与Safari全部动作标签')
    for key,text in labels.items():
        width=42 if key in ('bag','run','bait') else 49
        if not isinstance(text,str) or not text or any(c not in glyphs for c in text) or sum(glyphs[c]['width'] for c in text)>width:raise ValueError('行动标签超出列宽或包含不支持字符：'+key)
    if not isinstance(v['colors'],dict) or set(v['colors'])!=set(PALETTE) or any(not isinstance(c,str) or not re.fullmatch('#[0-9A-Fa-f]{6}',c) for c in v['colors'].values()):raise ValueError('行动菜单需要完整原色与#RRGGBB颜色')
