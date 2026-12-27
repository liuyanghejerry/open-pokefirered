"""PC box presentation. Slot identity and storage operations remain native."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re

def colors(root):
    result=set()
    for name in ('screen','scroll_pattern','pkmn_data_display'):
        raw=(root/f'assets/pokemon_storage/{name}.bin').read_bytes()
        result.update('#'+raw[i:i+3].hex().upper() for i in range(0,len(raw),4) if raw[i+3])
    return sorted(result)
def default(root):return dict(enabled=False,box_grid=dict(x=84,y=28,dx=24,dy=24),portrait=dict(x=8,y=16),scroll_background=True,colors={c:c for c in colors(root)})
def validate(root,v):
    if not isinstance(v,dict) or set(v)!=set(default(root)) or type(v['enabled']) is not bool or type(v['scroll_background']) is not bool:raise ValueError('PC界面需要完整配置和布尔开关')
    grid=v['box_grid'];p=v['portrait']
    if not isinstance(grid,dict) or set(grid)!={'x','y','dx','dy'} or any(type(n) is not int for n in grid.values()):raise ValueError('箱子网格字段无效')
    if not (80<=grid['x']<=100 and 28<=grid['y']<=40 and 20<=grid['dx']<=28 and 20<=grid['dy']<=28 and grid['x']+5*grid['dx']+32<=240 and grid['y']+4*grid['dy']+32<=160):raise ValueError('箱子6×5网格及光标必须在右侧画面内')
    if not isinstance(p,dict) or set(p)!={'x','y'} or type(p['x']) is not int or type(p['y']) is not int or not 0<=p['x']<=16 or not 16<=p['y']<=24:raise ValueError('PC立绘必须在左侧80×72图片区内')
    if not isinstance(v['colors'],dict) or set(v['colors'])!=set(colors(root)) or any(not isinstance(c,str) or not re.fullmatch('#[0-9a-fA-F]{6}',c) for c in v['colors'].values()):raise ValueError('PC背景颜色须保留原色键并使用#RRGGBB')


def schema(root, preview=True):
    out = dict(colors=colors(root), columns=6, rows=5, icon_size=32,
                box_grid=dict(x=[80,100],y=[28,40],dx=[20,28],dy=[20,28]),
                portrait=dict(x=[0,16],y=[16,24],width=64,height=64),
                constraints=['x + 5 * dx + 32 <= 240', 'y + 4 * dy + 32 <= 160'])

    if preview:
        from PIL import Image
        import studio_resources
        images = {}
        for name, w, h in [('screen',240,160),('scroll_pattern',32,32),('pkmn_data_display',64,16),('cursor',32,32),('cursor_shadow',16,16)]:
            raw=(root/f'assets/pokemon_storage/{name}.bin').read_bytes()
            images[name]=studio_resources.png(Image.frombytes('RGBA',(w,h),raw[:w*h*4]))
        for card in studio_resources.species_cards(root,'CHARMANDER'):
            if card['label']=='正面':images['portrait']=card['image']
            elif card['label']=='菜单图标':images['icon']=card['image']
        out['images']=images
    return out
