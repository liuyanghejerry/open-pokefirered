"""Copy native 8-part metatiles without flattening layers, flips or block attributes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets,studio_terrain


def create(studio,id,args,info=None):
    name=args.get('map');block=args.get('block')
    if not isinstance(name,str) or not name:raise ValueError('需要来源地图')
    if type(block) is not int or not 0<=block<=65535:raise ValueError('block 需要 0–65535')
    info=info or studio.map_info(name);entries,attrs=studio_terrain.definitions(info);mt=block&1023
    if mt not in entries:raise ValueError('只能复制原生元瓦片；自动接边或挂载素材请在所属素材集中编辑')
    raw=info['tiles'].read_bytes();pal=__import__('studio_map_palettes').raw(info);colors=[];tiles=[];parts=[];lookup={}
    for entry in entries[mt]:
        offset=(entry&1023)*64;pixels=raw[offset:offset+64]
        if len(pixels)!=64:raise ValueError('来源图块像素不完整')
        indices=[]
        for ink in pixels:
            if ink==0:indices.append(0);continue
            off=((entry>>12)*16+ink)*4;color=tuple(pal[off:off+3])
            if len(color)!=3:raise ValueError('来源调色板不完整')
            if color not in colors:colors.append(color)
            if len(colors)>15:raise ValueError('此元瓦片跨调色板超过 15 色，不能无损合并为单个素材集')
            indices.append(colors.index(color)+1)
        key=tuple(indices)
        if key not in lookup:
            tile='tile_'+str(len(tiles));lookup[key]=tile;tiles.append(dict(id=tile,name=tile,pixels=indices))
        parts.append(dict(tile=lookup[key],flip_x=bool(entry&1024),flip_y=bool(entry&2048)))
    palette=['#000000']+['#%02x%02x%02x'%c for c in colors];palette+=['#000000']*(16-len(palette))
    title=args.get('name',name+' / '+str(mt));attribute=attrs[mt]
    bundle=dict(version=1,id=id,name=title,palette=palette,tiles=tiles,metatiles=[dict(id='metatile',name=title,tiles=parts,layer=(attribute>>29)&3,behavior=attribute&511,collision=(block>>10)&3,elevation=(block>>12)&15)],sprites=[],prefabs=[],source_resource=dict(map=name,block=block))
    return studio_assets.validate(bundle)


def pattern(studio,id,args,info=None):
    import copy
    w,h=args.get('width'),args.get('height');cells=args.get('blocks');name=args.get('map')
    if any(type(v) is not int or not 1<=v<=32 for v in (w,h)):raise ValueError('预制件宽高需要 1–32 格')
    if not isinstance(cells,list) or len(cells)!=w*h or not any(v is not None for v in cells):raise ValueError('需要与宽高一致的非空选区，可用 null 留空')
    if any(v is not None and (type(v) is not int or not 0<=v<=65535) for v in cells):raise ValueError('选区 block 需要 0–65535 或 null')
    if not isinstance(name,str) or not name:raise ValueError('需要来源地图')
    info=info or studio.map_info(name);entries,attrs=studio_terrain.definitions(info)
    raw=info['tiles'].read_bytes();pal=__import__('studio_map_palettes').raw(info);banks=[];tiles=[];metas=[];by_tile={};by_block={}
    for block in cells:
        if block is None or block in by_block:continue
        mt=block&1023
        if mt not in entries:raise ValueError('只能复制原生元瓦片；自动接边或挂载素材请编辑其源素材')
        parts=[]
        for entry in entries[mt]:
            bank=entry>>12;tid=entry&1023;key=(bank,tid)
            if bank not in banks:banks.append(bank)
            if key not in by_tile:
                pixels=list(raw[tid*64:tid*64+64]);tile_id='tile_'+str(len(tiles));by_tile[key]=tile_id
                tiles.append(dict(id=tile_id,name=tile_id,pixels=pixels,palette_index=banks.index(bank)))
            parts.append(dict(tile=by_tile[key],flip_x=bool(entry&1024),flip_y=bool(entry&2048)))
        mid='metatile_'+str(len(metas));by_block[block]=mid
        metas.append(dict(id=mid,name=name+' / '+str(mt),tiles=parts,layer=(attrs[mt]>>29)&3,behavior=attrs[mt]&511,collision=(block>>10)&3,elevation=(block>>12)&15))
    palettes=[]
    for bank in banks:
        colors=['#'+pal[bank*64+i*4:bank*64+i*4+3].hex() for i in range(16)];palettes.append(colors)
    title=args.get('name',name+' 选区')
    bundle=dict(version=1,id=id,name=title,palette=palettes[0],extra_palettes=palettes[1:],tiles=tiles,metatiles=metas,sprites=[],prefabs=[dict(id='selection',name=title,width=w,height=h,cells=[by_block[v] if v is not None else None for v in cells])],source_resource=dict(map=name,width=w,height=h,blocks=cells))
    return studio_assets.validate(bundle)
