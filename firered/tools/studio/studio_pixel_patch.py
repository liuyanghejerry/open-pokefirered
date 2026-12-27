"""Sparse indexed-pixel edits; never rebuild unrelated frames or bindings."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import studio_assets


def apply(bundle, args):
    if set(args)-{'kind','item','frame','pixels'} or args.get('kind') not in ('tiles','sprites'):
        raise ValueError('像素修改需要 tiles 或 sprites 类型及明确条目')
    kind=args['kind'];item=args.get('item');frame=args.get('frame',0);pixels=args.get('pixels')
    if not isinstance(item,str) or type(frame) is not int or frame<0 or kind=='tiles' and frame!=0:
        raise ValueError('条目标识或零基帧号无效')
    if not isinstance(pixels,list) or not 1<=len(pixels)<=16384:
        raise ValueError('像素修改需要 1–16384 个 [x,y,颜色索引]')
    result=copy.deepcopy(bundle)
    target=next((v for v in result.get(kind,[]) if v['id']==item),None)
    if target is None:raise ValueError('像素条目不存在：'+item)
    if kind=='sprites':
        if frame>=len(target['frames']):raise ValueError('精灵帧号越界')
        width,height=target['width'],target['height'];out=target['frames'][frame]
    else:width=height=8;out=target['pixels']
    seen=set()
    for p in pixels:
        if not isinstance(p,list) or len(p)!=3 or any(type(v) is not int for v in p):raise ValueError('像素坐标和颜色索引需要整数')
        x,y,ink=p
        if not 0<=x<width or not 0<=y<height or not 0<=ink<16:raise ValueError('像素坐标或颜色索引越界')
        if (x,y) in seen:raise ValueError('同一操作内像素坐标重复')
        seen.add((x,y));out[y*width+x]=ink
    studio_assets.validate(result)
    return result


def copy_frame(bundle,args):
    """Copy an existing frame within a sprite, optionally mirroring its pixels."""
    if not isinstance(args,dict) or set(args)-{'item','source_frame','target_frame','flip_x','flip_y'}:
        raise ValueError('复制帧参数无效')
    item=args.get('item');source=args.get('source_frame');target=args.get('target_frame')
    if not isinstance(item,str) or any(type(v) is not int or v<0 for v in (source,target)):
        raise ValueError('复制帧需要条目标识及零基源帧/目标帧')
    if any(type(args.get(k,False)) is not bool for k in ('flip_x','flip_y')):raise ValueError('帧镜像参数需要布尔值')
    result=copy.deepcopy(bundle);sprite=next((v for v in result.get('sprites',[]) if v['id']==item),None)
    if sprite is None:raise ValueError('精灵条目不存在：'+item)
    if max(source,target)>=len(sprite['frames']):raise ValueError('精灵帧号越界')
    width,height=sprite['width'],sprite['height'];pixels=sprite['frames'][source]
    sprite['frames'][target]=[pixels[(height-1-y if args.get('flip_y') else y)*width+(width-1-x if args.get('flip_x') else x)] for y in range(height) for x in range(width)]
    studio_assets.validate(result)
    return result


def palette(bundle,args):
    """Edit selected palette slots without reconstructing indexed pixel arrays."""
    if set(args)!={'colors'} or not isinstance(args['colors'],list) or not 1<=len(args['colors'])<=16:raise ValueError('调色板修改需要1–16个颜色槽')
    out=copy.deepcopy(bundle);seen=set()
    for entry in args['colors']:
        if not isinstance(entry,list) or len(entry)!=2 or type(entry[0]) is not int or not 0<=entry[0]<16 or entry[0] in seen:raise ValueError('颜色槽无效或重复')
        seen.add(entry[0]);out['palette'][entry[0]]=entry[1]
    studio_assets.validate(out);return out


def bind_resource(bundle,args):
    if set(args)!={'item','resource'} or not isinstance(args['item'],str):raise ValueError('图片绑定需要item及resource（解除使用null）')
    out=copy.deepcopy(bundle);sprite=next((s for s in out.get('sprites',[]) if s['id']==args['item']),None)
    if sprite is None:raise ValueError('精灵条目不存在')
    if args['resource'] is None:sprite.pop('resource',None)
    else:sprite['resource']=copy.deepcopy(args['resource'])
    studio_assets.validate(out);return out


def compose(bundle,args):
    """Edit explicit composite slots without replacing source artwork."""
    if not isinstance(args,dict) or set(args)-{'kind','item','cells','properties'} or args.get('kind') not in ('metatiles','prefabs'):
        raise ValueError('拼装修改需要 metatiles 或 prefabs 类型')
    kind=args['kind'];item=args.get('item');cells=args.get('cells',[]);props=args.get('properties',{})
    if not isinstance(item,str) or not isinstance(cells,list) or not isinstance(props,dict) or not (cells or props):raise ValueError('需要条目标识及格子或属性修改')
    if set(props)-{'layer','collision','elevation','behavior'} or kind=='prefabs' and props:raise ValueError('仅元瓦片支持图层、碰撞、高度和行为属性')
    out=copy.deepcopy(bundle);target=next((v for v in out.get(kind,[]) if v['id']==item),None)
    if target is None:raise ValueError('拼装条目不存在：'+item)
    slots=target['tiles'] if kind=='metatiles' else target['cells']
    if len(cells)>len(slots):raise ValueError('拼装修改超过条目格子数')
    seen=set()
    for cell in cells:
        if not isinstance(cell,list) or len(cell)!=2 or type(cell[0]) is not int or not 0<=cell[0]<len(slots) or cell[0] in seen:raise ValueError('格子需要不重复的零基索引和值')
        index,value=cell;seen.add(index)
        if kind=='metatiles':
            if value is not None and (not isinstance(value,dict) or set(value)-{'tile','flip_x','flip_y'} or not isinstance(value.get('tile'),str)):raise ValueError('元瓦片格子需要tile引用与可选镜像，或null')
        elif value is not None and not isinstance(value,str):raise ValueError('预制件格子需要metatile标识或null')
        slots[index]=copy.deepcopy(value)
    target.update(copy.deepcopy(props));studio_assets.validate(out);return out
