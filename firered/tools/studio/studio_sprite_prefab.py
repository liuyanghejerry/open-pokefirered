"""Turn an authored sprite frame into editable map tiles without color conversion."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import studio_assets


def convert(bundle,args):
    result=copy.deepcopy(bundle);studio_assets.validate(result)
    source=next((s for s in result['sprites'] if s['id']==args.get('sprite')),None)
    if source is None:raise ValueError('未知来源精灵')
    frame=args.get('frame',0);identity=args.get('prefab')
    studio_assets.identifier(identity)
    if type(frame) is not int or not 0<=frame<len(source['frames']):raise ValueError('无效精灵帧')
    if any(p['id']==identity for p in result['prefabs']):raise FileExistsError('预制件标识已存在')
    attributes={k:args.get(k,v) for k,v in [('collision',0),('elevation',3),('behavior',0),('layer',0)]}
    for k,maximum in [('collision',3),('elevation',15),('behavior',511),('layer',2)]:studio_assets.integer(attributes[k],0,maximum)
    ground_id=args.get('ground')
    ground=None
    if ground_id is not None:
        ground=next((m for m in result['metatiles'] if m['id']==ground_id),None)
        if ground is None:raise ValueError('未知底层地面元瓦片')
        tiles={t['id']:t for t in result['tiles']}
        if any(p is not None for p in ground['tiles'][4:]) or any(p is None or 0 in tiles[p['tile']]['pixels'] for p in ground['tiles'][:4]):
            raise ValueError('底层地面需要四块完全不透明的底层图块，且上层为空')
    def part_key(parts):
        return tuple(None if p is None else (p['tile'],bool(p.get('flip_x')),bool(p.get('flip_y'))) for p in parts)
    width=(source['width']+15)//16;height=(source['height']+15)//16
    def unique(group,prefix):
        used={v['id'] for v in result[group]};n=0
        while prefix+str(n) in used:n+=1
        return prefix+str(n)
    lookup={tuple(t['pixels']):t['id'] for t in result['tiles'] if t.get('palette_index',0)==0}
    meta_lookup={part_key(m['tiles']):m['id'] for m in result['metatiles'] if all(m.get(k,0)==v for k,v in attributes.items())}
    cells=[];pixels=source['frames'][frame]
    for my in range(height):
        for mx in range(width):
            parts=[]
            for dy,dx in ((0,0),(0,8),(8,0),(8,8)):
                ink=tuple(pixels[y*source['width']+x] if x<source['width'] and y<source['height'] else 0 for y in range(my*16+dy,my*16+dy+8) for x in range(mx*16+dx,mx*16+dx+8))
                if not any(ink):parts.append(None);continue
                if ink not in lookup:
                    tid=unique('tiles','sprite_tile_');lookup[ink]=tid;result['tiles'].append(dict(id=tid,name=tid,pixels=list(ink)))
                parts.append(lookup[ink])
            if all(p is None for p in parts):cells.append(None);continue
            sprite_parts=[dict(tile=p) if p else None for p in parts]
            composed=copy.deepcopy(ground['tiles'][:4])+sprite_parts if ground else sprite_parts+[None]*4
            key=part_key(composed)
            if key not in meta_lookup:
                mid=unique('metatiles','sprite_meta_');meta_lookup[key]=mid;result['metatiles'].append(dict(id=mid,name=mid,tiles=composed,**attributes))
            cells.append(meta_lookup[key])
    result['prefabs'].append(dict(id=identity,name=args.get('name',source['name']+' · 地图预制件'),width=width,height=height,cells=cells))
    return studio_assets.validate(result)
