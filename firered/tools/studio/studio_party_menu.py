"""Party card layouts and native palette shared by editor, AI and runtime."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re
from PIL import Image
import studio_resources

LAYOUTS={'single':[(8,24,80,56),(96,8,144,24),(96,32,144,24),(96,56,144,24),(96,80,144,24),(96,104,144,24)],'double':[(8,8,80,56),(8,64,80,56),(96,8,144,24),(96,40,144,24),(96,72,144,24),(96,104,144,24)]}
def colors(root):
    raw=(root/'assets/party_menu/bg_pal.bin').read_bytes()
    return list(dict.fromkeys('#'+raw[i:i+3].hex().upper() for i in range(0,len(raw),4)))
def default(root):return dict(enabled=False,layouts={k:[dict(x=x,y=y) for x,y,w,h in rows] for k,rows in LAYOUTS.items()},colors={c:c for c in colors(root)})
def validate(root,v):
    if not isinstance(v,dict) or set(v)!={'enabled','layouts','colors'} or type(v['enabled']) is not bool:raise ValueError('队伍界面需要 enabled / layouts / colors')
    if not isinstance(v['layouts'],dict) or set(v['layouts'])!=set(LAYOUTS):raise ValueError('队伍需要单打和双打布局')
    for name,rows in v['layouts'].items():
        if not isinstance(rows,list) or len(rows)!=6:raise ValueError('每种队伍布局需要六个卡片')
        bounds=[]
        for i,p in enumerate(rows):
            w,h=LAYOUTS[name][i][2:]
            if not isinstance(p,dict) or set(p)!={'x','y'} or any(type(n) is not int for n in p.values()) or not 8<=p['x']<=240-w or not 8<=p['y']<=128-h:raise ValueError('队伍卡片须位于 240×128 的上方区域，保留图标边距')
            rect=(p['x'],p['y'],p['x']+w,p['y']+h)
            if any(rect[0]<b[2] and rect[2]>b[0] and rect[1]<b[3] and rect[3]>b[1] for b in bounds):raise ValueError('队伍卡片不能重叠')
            bounds.append(rect)
    if not isinstance(v['colors'],dict) or set(v['colors'])!=set(colors(root)) or any(not isinstance(c,str) or not re.fullmatch('#[0-9a-fA-F]{6}',c) for c in v['colors'].values()):raise ValueError('队伍调色需要保留全部原色键，值为 #RRGGBB')
def schema(root,preview=True):
    out=dict(layouts={name:[dict(x=x,y=y,width=w,height=h) for x,y,w,h in rows] for name,rows in LAYOUTS.items()},colors=colors(root))
    if not preview:return out
    base=root/'assets/party_menu';tiles=(base/'bg_tiles.bin').read_bytes();pal=(base/'bg_pal.bin').read_bytes()
    out['ink']='#'+pal[51*4:51*4+3].hex().upper();out['shadow']='#'+pal[50*4:50*4+3].hex().upper()
    def col(bank,n):return tuple(pal[(bank*16+n)*4:(bank*16+n)*4+4])
    bg=Image.new('RGBA',(240,160));m=(base/'bg_map.bin').read_bytes()
    for y in range(160):
        for x in range(240):
            i=((y//8)*32+x//8)*2;e=int.from_bytes(m[i:i+2],'little');xx=7-x%8 if e&1024 else x%8;yy=7-y%8 if e&2048 else y%8;n=tiles[(e&1023)*64+yy*8+xx];bg.putpixel((x,y),col(e>>12,n))
    out['images']={'background':studio_resources.png(bg)}
    for kind,w,h in [('main',80,56),('wide',144,24)]:
        m=(base/f'slot_{kind}.bin').read_bytes()
        for state in ['normal','selected','fainted','active','empty']:
            data=(base/('slot_wide_empty.bin' if kind=='wide' else 'slot_main_no_hp.bin')).read_bytes() if state=='empty' else m
            im=Image.new('RGBA',(w,h))
            for y in range(h):
                for x in range(w):
                    n=tiles[data[(y//8)*(w//8)+x//8]*64+(y%8)*8+x%8]
                    if not n:continue
                    bank=3
                    if state in ('selected','fainted','active'):
                        if n in (4,5,6):bank={'selected':7,'fainted':5,'active':6}[state]
                        elif n in (1,7,8):bank=5 if state=='fainted' else 6
                    im.putpixel((x,y),col(bank,n))
            out['images'][kind+'_'+state]=studio_resources.png(im)
    return out
