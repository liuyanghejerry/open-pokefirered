"""Lossless copy of a displayed game resource into an independent indexed bundle."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,io
from PIL import Image
import studio_assets


def create(studio,id,args):
    table=args.get('table');source=args.get('id');index=args.get('card',0)
    if table not in ('species','trainers','items','moves'):raise ValueError('资源来源应为宝可梦、训练师、道具或招式')
    if not isinstance(source,str) or not source:raise ValueError('需要来源记录标识')
    if type(index) is not int or index<0:raise ValueError('资源卡片编号需要非负整数')
    record=studio.read_record(table,source)
    cards=record.get('resources',{}).get('cards',[])
    if index>=len(cards):raise ValueError('来源图片不存在，请先读取记录的 resources.cards')
    card=cards[index];image=Image.open(io.BytesIO(base64.b64decode(card['image'].split(',',1)[1]))).convert('RGBA')
    w,h=image.size
    if not(8<=w<=128 and 8<=h<=128):raise ValueError('独立精灵图片尺寸需要 8–128 像素')
    pixels=list(image.getdata());colors=sorted({p[:3] for p in pixels if p[3]})
    if any(p[3] not in (0,255) for p in pixels) or len(colors)>15:raise ValueError('无损复制需要最多 15 个不透明颜色；请在像素编辑器手工量化')
    palette=['#000000']+['#%02x%02x%02x'%c for c in colors];palette+=['#000000']*(16-len(palette))
    indices={c:i+1 for i,c in enumerate(colors)}
    name=args.get('name',card['label']);sprite=args.get('sprite','art')
    bundle=dict(version=1,id=id,name=name,palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id=sprite,name=name,width=w,height=h,frames=[[indices[p[:3]] if p[3] else 0 for p in pixels]],fps=6)],source_resource=card['source'])
    return studio_assets.validate(bundle)


def preview(bundle):
    """All tile pixels and the first frame of each sprite, without resampling."""
    if not bundle:return None
    studio_assets.validate(bundle)
    tiles=bundle['tiles'];sprites=bundle['sprites']
    if not tiles and not sprites:return None
    cols=min(4,len(sprites));cell_w=max((s['width'] for s in sprites),default=0)+8;cell_h=max((s['height'] for s in sprites),default=0)+8
    width=max(1,min(32,len(tiles))*8,cols*cell_w-8);tile_height=((len(tiles)+31)//32)*8
    sprite_height=((len(sprites)+3)//4)*cell_h-8 if sprites else 0
    canvas=Image.new('RGBA',(width,max(1,tile_height+sprite_height)))
    colors=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255]) for i,c in enumerate(bundle['palette'])]
    for i,tile in enumerate(tiles):
        tile_palette=[bundle['palette'],*bundle.get('extra_palettes',[])][tile.get('palette_index',0)]
        tile_colors=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255]) for i,c in enumerate(tile_palette)]
        image=Image.frombytes('RGBA',(8,8),b''.join(tile_colors[p] for p in tile['pixels']))
        canvas.paste(image,((i%32)*8,(i//32)*8))
    for i,sprite in enumerate(sprites):
        image=Image.frombytes('RGBA',(sprite['width'],sprite['height']),b''.join(colors[p] for p in sprite['frames'][0]))
        canvas.paste(image,((i%4)*cell_w,tile_height+(i//4)*cell_h))
    buf=io.BytesIO();canvas.save(buf,format='PNG')
    return 'data:image/png;base64,'+base64.b64encode(buf.getvalue()).decode()
