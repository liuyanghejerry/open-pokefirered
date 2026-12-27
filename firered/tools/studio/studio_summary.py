"""Summary presentation configuration; native pages and controls retain behavior."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re

def colors(root):
    raw=(root/'assets/summary/bg_pal.bin').read_bytes()
    return sorted(set('#'+raw[i:i+3].hex().upper() for i in range(0,len(raw),4))|{'#636B7B','#CEADEF','#FFFFFF','#EFEFEF','#E7DE9C','#C6BD73'})
def default(root):return dict(enabled=False,portrait=dict(x=28,y=33),page_titles=dict(info='POKEMON INFO',skills='POKEMON SKILLS',moves='KNOWN MOVES'),colors={c:c for c in colors(root)})
def validate(root,v,glyphs):
    if not isinstance(v,dict) or set(v)!=set(default(root)) or type(v['enabled']) is not bool:raise ValueError('摘要页需要 enabled / portrait / page_titles / colors')
    p=v['portrait']
    if not isinstance(p,dict) or set(p)!={'x','y'} or type(p['x']) is not int or type(p['y']) is not int or not 0<=p['x']<=56 or not 16<=p['y']<=35:raise ValueError('摘要立绘需要位于左侧 120×83 图片区域')
    titles=v['page_titles']
    if not isinstance(titles,dict) or set(titles)!={'info','skills','moves'}:raise ValueError('摘要页需要三个页面标题')
    for text in titles.values():
        if not isinstance(text,str) or not text or any(c not in glyphs for c in text) or sum(glyphs[c]['width'] for c in text)>106:raise ValueError('摘要标题须使用游戏字体，宽度不超过106像素')
    palette=v['colors']
    if not isinstance(palette,dict) or set(palette)!=set(colors(root)) or any(not isinstance(c,str) or not re.fullmatch('#[0-9a-fA-F]{6}',c) for c in palette.values()):raise ValueError('摘要背景颜色需要全部原色键与 #RRGGBB 值')


def schema(root,preview=True):
    out=dict(colors=colors(root),portrait=dict(width=64,height=64,min_x=0,max_x=56,min_y=16,max_y=35),pages=['info','skills','moves','moves_info'])
    if not preview:return out
    from PIL import Image
    import studio_resources
    base=root/'assets/summary';tiles=(base/'bg_tiles.bin').read_bytes();pal=(base/'bg_pal.bin').read_bytes()
    images={}
    for page in out['pages']:
        im=Image.new('RGBA',(240,160),(255,0,255,255))
        for y in range(99,160):
            for x in range(120):im.putpixel((x,y),(231,206,255,255) if y%2==0 else (206,173,239,255))
        lilac=page=='moves_info'
        for y in range(16,100):
            for x in range(121):
                if x==0 and y==99:continue
                d=min(x,120-x,y-16,99-y)
                if d<=1:c=(99,107,123)
                elif d==2:c=(206,173,239)
                elif d==3 and not lilac and 32<=y<=95:c=(181,140,214)
                elif y<=31 or y>=96 or lilac:c=(206,173,239)
                elif y in (32,95):c=(181,140,214)
                else:c=(255,255,255) if y%4==0 else (239,239,239)
                im.putpixel((x,y),(*c,255))
        maps=['moves' if page=='moves_info' else page]+(['moves_info'] if page=='moves_info' else [])
        for m in maps:
            data=(base/f'page_{m}_map.bin').read_bytes()
            for y in range(160):
                for x in range(240):
                    i=((y//8)*32+x//8)*2;e=int.from_bytes(data[i:i+2],'little')
                    xx=7-x%8 if e&1024 else x%8;yy=7-y%8 if e&2048 else y%8
                    off=(e&1023)*64+yy*8+xx
                    if off>=len(tiles):continue
                    n=tiles[off];j=((e>>12)*16+n)*4
                    if n and j+4<=len(pal):im.putpixel((x,y),tuple(pal[j:j+4]))
        for y in range(16):
            for x in range(114):im.putpixel((x,y),(198,189,115,255) if y==15 else (231,222,156,255))
        images[page]=studio_resources.png(im)
        header=Image.new('RGBA',(136,16))
        progress=Image.frombytes('RGBA',(48,16),(base/('page_progress'+('' if page=='info' else '_'+page)+'.bin')).read_bytes())
        header.paste(progress,(0,0))
        for y in range(16):
            for x in range(46,136):header.putpixel((x,y),(0,123,198,255))
        images['header_'+page]=studio_resources.png(header)
    for card in studio_resources.species_cards(root,'CHARMANDER'):
        if card['label']=='正面':images['portrait']=card['image']
        elif card['label']=='菜单图标':images['icon']=card['image']
    out['images']=images
    return out
