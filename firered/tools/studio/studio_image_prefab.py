"""Lossless indexed multi-palette prefabs from tile-aligned RGBA images."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets

def create(image,identifier,title,prefab_id,source_resource):
    if image.mode!="RGBA" or image.width%16 or image.height%16:raise ValueError("图片需要 RGBA 格式及 16 像素对齐尺寸")
    palettes=[];tiles=[];lookup={};grid=[]
    for y in range(0,image.height,8):
        for x in range(0,image.width,8):
            pixels=list(image.crop((x,y,x+8,y+8)).getdata())
            if any(p[3] not in (0,255) for p in pixels):raise ValueError('背景包含半透明像素')
            colors=set(p[:3] for p in pixels if p[3])
            if len(colors)>15:raise ValueError('单个图块超过 15 色，无法无损复制')
            candidates=[(len(colors-set(p)),i) for i,p in enumerate(palettes) if len(set(p)|colors)<=15]
            if candidates:
                bank=min(candidates)[1];palettes[bank].extend(sorted(colors-set(palettes[bank])))
            else:
                bank=len(palettes);palettes.append(sorted(colors))
            if len(palettes)>13:raise ValueError('背景超过 13 套调色板容量')
            indices=tuple(palettes[bank].index(p[:3])+1 if p[3] else 0 for p in pixels)
            key=(bank,indices)
            if key not in lookup:
                tid='tile_'+str(len(tiles));lookup[key]=tid
                tiles.append(dict(id=tid,name=tid,palette_index=bank,pixels=list(indices)))
            grid.append(lookup[key])
    metas=[];cells=[];by_parts={}
    for y in range(image.height//16):
        for x in range(image.width//16):
            parts=tuple(grid[(y*2+dy)*(image.width//8)+x*2+dx] for dy,dx in ((0,0),(0,1),(1,0),(1,1)))
            if parts not in by_parts:
                mid='metatile_'+str(len(metas));by_parts[parts]=mid
                metas.append(dict(id=mid,name=mid,tiles=[dict(tile=t) for t in parts]+[None]*4,layer=0,collision=0,elevation=0,behavior=0))
            cells.append(by_parts[parts])
    colors=[['#000000']+['#%02x%02x%02x'%c for c in p]+['#000000']*(15-len(p)) for p in palettes]
    return studio_assets.validate(dict(version=1,id=identifier,name=title,palette=colors[0],extra_palettes=colors[1:],tiles=tiles,metatiles=metas,sprites=[],prefabs=[dict(id=prefab_id,name=title,width=image.width//16,height=image.height//16,cells=cells)],source_resource=source_resource))

def create_layered(image,identifier,title,prefab_id,source_resource,color_groups=None):
    """Preserve >15 colors per tile as ordered, disjoint palette layers."""
    from PIL import Image
    colors=sorted({p[:3] for p in image.getdata() if p[3]})
    if len(colors)>195:raise ValueError('图片超过 13 套调色板容量')
    chunks=color_groups or [set(colors[i:i+15]) for i in range(0,len(colors),15)] or [set()]
    source=list(image.getdata());result=None
    for bank,allowed in enumerate(chunks):
        raw=b''.join(bytes(p) if p[:3] in allowed and p[3] else bytes(4) for p in source)
        layer=create(Image.frombytes('RGBA',image.size,raw),identifier,title,f'{prefab_id}_{bank}',source_resource)
        prefix=f'layer{bank}_'
        for t in layer['tiles']:t['id']=prefix+t['id'];t['name']=f'色层 {bank+1} · '+t['name'];t['palette_index']=bank
        for m in layer['metatiles']:
            m['id']=prefix+m['id'];m['name']=f'色层 {bank+1} · '+m['name']
            for part in m['tiles']:
                if part:part['tile']=prefix+part['tile']
        for prefab in layer['prefabs']:prefab['cells']=[prefix+c for c in prefab['cells']];prefab['name']=f'{title} · 色层 {bank+1}'
        if result is None:result=layer
        else:
            result['extra_palettes'].append(layer['palette'])
            for group in ('tiles','metatiles','prefabs'):result[group].extend(layer[group])
    result['source_resource']={**source_resource,'prefab_layers':[p['id'] for p in result['prefabs']]}
    return studio_assets.validate(result)
