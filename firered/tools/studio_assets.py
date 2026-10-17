"""Editable indexed tilesets, metatiles, prefabs and sprite frames."""
import copy
import hashlib
import json
import re
from pathlib import Path


def revision(value):return hashlib.sha256(json.dumps(value,sort_keys=True).encode()).hexdigest()
def path(root):return root/'assets/editor/tilesets.json'
def library(root):
    p=path(root)
    return json.loads(p.read_text()) if p.exists() else dict(version=1,tilesets=[])
def identifier(value):
    if not isinstance(value,str) or not re.fullmatch(r'[a-zA-Z0-9_-]{1,64}',value):raise ValueError('素材标识只能使用字母、数字、下划线及短横线，最长 64 字符')
def integer(value,lo,hi):
    if type(value) is not int or not lo<=value<=hi:raise ValueError(f'数值需要 {lo}–{hi}')
def pixels(value,size):
    if not isinstance(value,list) or len(value)!=size or any(type(i) is not int or not 0<=i<=15 for i in value):raise ValueError('像素需要 0–15 的调色板索引，且尺寸一致')
def validate(bundle):
    if not isinstance(bundle,dict) or bundle.get('version')!=1:raise ValueError('需要 version=1 的素材集')
    identifier(bundle.get('id'))
    if not isinstance(bundle.get('name'),str) or not 1<=len(bundle['name'])<=80:raise ValueError('素材集名称需要 1–80 字符')
    target=bundle.get('source_target')
    if target is not None and (not isinstance(target,dict) or set(target)!={'table','id','slot'} or target.get('table')!='species' or target.get('slot') not in ('front','back','icon','footprint') or not isinstance(target.get('id'),str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',target['id'])):raise ValueError('原图绑定目标无效')
    palette=bundle.get('palette')
    if not isinstance(palette,list) or len(palette)!=16 or any(not isinstance(c,str) or not re.fullmatch(r'#[0-9a-fA-F]{6}',c) for c in palette):raise ValueError('调色板需要 16 个 #RRGGBB 颜色，索引 0 透明')
    extras=bundle.get('extra_palettes',[])
    if not isinstance(extras,list) or len(extras)>12:raise ValueError('最多 13 套地图调色板')
    for colors in extras:
        if not isinstance(colors,list) or len(colors)!=16 or any(not isinstance(c,str) or not re.fullmatch(r'#[0-9a-fA-F]{6}',c) for c in colors):raise ValueError('附加调色板需要 16 个 #RRGGBB 颜色')
    sets={}
    for group,limit in [('tiles',1024),('metatiles',384),('prefabs',128),('sprites',128)]:
        values=bundle.setdefault(group,[])
        if not isinstance(values,list) or len(values)>limit:raise ValueError('素材数量超限')
        ids=set()
        for value in values:
            if not isinstance(value,dict):raise ValueError('无效素材')
            identifier(value.get('id'))
            if value['id']=='__transparent':raise ValueError('此标识保留给透明图块')
            if value['id'] in ids:raise ValueError('素材标识重复')
            ids.add(value['id'])
            if not isinstance(value.get('name'),str) or not 1<=len(value['name'])<=80:raise ValueError('素材名称需要 1–80 字符')
        sets[group]=ids
    for tile in bundle.get('tiles',[]):
        pixels(tile.get('pixels'),64);integer(tile.get('palette_index',0),0,len(extras))
        __import__('studio_tile_animation').validate_tile(tile)
    animated_ids={t['id'] for t in bundle['tiles'] if 'frames' in t}
    if any(isinstance(ids,list) and animated_ids.intersection(ids) for ids in bundle.get('ui_tile_banks',{}).values()):raise ValueError('地图动画 tile 不能绑定界面图块库，请先解除绑定')
    if sum(len(t.get('frames',[]))*64 for t in bundle.get('tiles',[]))>262144:raise ValueError('素材集地图动画总帧像素最多 262144')
    for mt in bundle.get('metatiles',[]):
        parts=mt.get('tiles')
        if not isinstance(parts,list) or len(parts)!=8:raise ValueError('metatile 需要上下两层各四个 tile')
        for part in parts:
            if part is not None and (not isinstance(part,dict) or part.get('tile') not in sets['tiles'] or type(part.get('flip_x',False)) is not bool or type(part.get('flip_y',False)) is not bool):raise ValueError('metatile 引用了未知 tile')
        for key,lo,hi in [('layer',0,2),('collision',0,3),('elevation',0,15),('behavior',0,511)]:integer(mt.get(key,0),lo,hi)
    for prefab in bundle.get('prefabs',[]):
        w,h=prefab.get('width'),prefab.get('height');integer(w,1,32);integer(h,1,32)
        if not isinstance(prefab.get('cells'),list) or len(prefab['cells'])!=w*h or any(v is not None and v not in sets['metatiles'] for v in prefab['cells']):raise ValueError('预制件尺寸或 metatile 引用错误')
    for sprite in bundle.get('sprites',[]):
        w,h=sprite.get('width'),sprite.get('height');integer(w,8,128);integer(h,8,128)
        frames=sprite.get('frames')
        if not isinstance(frames,list) or not 1<=len(frames)<=64:raise ValueError('精灵需要 1–64 帧')
        if w*h*len(frames)>262144:raise ValueError('精灵表过大')
        for frame in frames:pixels(frame,w*h)
        integer(sprite.get('fps',6),1,30)
    import studio_battle_art
    studio_battle_art.validate_bindings(bundle)
    import studio_player_art
    studio_player_art.validate_bindings(bundle)
    import studio_window_art
    studio_window_art.validate_bindings(bundle)
    import studio_title_art
    studio_title_art.validate_bindings(bundle)
    import studio_screen_art
    studio_screen_art.validate_bindings(bundle)
    import studio_ui_art
    studio_ui_art.validate_bindings(bundle)
    import studio_ui_tiles
    studio_ui_tiles.validate_bindings(bundle)
    import studio_intro_art
    studio_intro_art.validate_bindings(bundle)
    import studio_tileset_animation_art
    studio_tileset_animation_art.validate_bindings(bundle)
    __import__('studio_door_art').validate_bindings(bundle)
    return bundle

def read(root,id):
    for b in library(root)['tilesets']:
        if b['id']==id:return dict(value=b,revision=revision(b))
    raise ValueError('未知素材集')
def save(root,bundle,expected,*,battle_overrides=None,timeline_value=None):
    validate(bundle);doc=library(root);old=next((b for b in doc['tilesets'] if b['id']==bundle['id']),None)
    if (revision(old) if old else 'new')!=expected:raise FileExistsError('素材集已改变，请重新载入或另存副本')
    import studio_battle_art
    studio_battle_art.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_player_art
    studio_player_art.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_window_art
    studio_window_art.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_title_art
    studio_title_art.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_screen_art
    studio_screen_art.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_intro_art
    studio_intro_art.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_ui_art
    studio_ui_art.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_ui_tiles
    studio_ui_tiles.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_tileset_animation_art
    studio_tileset_animation_art.validate_library(root,{**(battle_overrides or {}),bundle['id']:bundle})
    import studio_ow
    studio_ow.protect_bindings(root,old,bundle)
    import studio_item_art
    studio_item_art.protect_bindings(root,old,bundle)
    import studio_trainer_art
    studio_trainer_art.protect_bindings(root,old,bundle)
    import studio_species_art
    studio_species_art.protect_bindings(root,old,bundle)
    import studio_credits_timeline
    studio_credits_timeline.validate_pixel_references(root,{**(battle_overrides or {}),bundle['id']:bundle},timeline_value)
    if old:doc['tilesets'][doc['tilesets'].index(old)]=copy.deepcopy(bundle)
    else:doc['tilesets'].append(copy.deepcopy(bundle))
    p=path(root);p.parent.mkdir(parents=True,exist_ok=True);tmp=p.with_suffix('.tmp');tmp.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n');tmp.replace(p)
    return dict(revision=revision(bundle))

def animation_reservations(info):
    """Native animation destinations shared by compilation and capacity reporting."""
    animations=json.loads((Path(__file__).resolve().parents[1]/'assets/tileset_anims.json').read_text())
    animated=set()
    def reserve(value):
        if isinstance(value,dict):
            if 'tile_offset' in value and 'tiles' in value:
                animated.update(range(value['tile_offset'],value['tile_offset']+value['tiles']))
            for v in value.values():reserve(v)
        elif isinstance(value,list):
            for v in value:reserve(v)
    for key in (info.get('primary_tileset',''),info.get('secondary_tileset','')):
        reserve(animations['tilesets'].get(key.removeprefix('gTileset_').replace('_','').lower(),{}))
    return animated

def compile_mounts(info,extra,mounts):
    """Append only. Never overwrite a native tile or palette used by a metatile."""
    import studio_terrain
    entries,_=studio_terrain.definitions(info)
    tiles_raw=info['tiles'].read_bytes();base_count=len(tiles_raw)//64
    import studio_map_palettes
    raw_palettes=studio_map_palettes.raw(info)
    palettes=[list(raw_palettes[i*64:(i+1)*64]) for i in range(13)]
    used={e>>12 for row in entries.values() for e in row}|{int(bank)for bank in info.get(studio_map_palettes.KEY,{})}
    graphics=dict(tiles=[],palettes=[]);metatiles=[];packs=[]
    if not isinstance(mounts,list) or len(mounts)>16:raise ValueError('最多挂载 16 个素材集')
    custom_start=1024-sum(len(b.get('metatiles',[])) for b in mounts)
    minimum=640+len(info['metatiles_secondary'].read_bytes())//16+len(extra)
    if custom_start<minimum:raise ValueError('地图 metatile 已满（1024），请减少自动接边或素材种类')
    seen=set();animated=animation_reservations(info)
    base_count=max(base_count,max(animated,default=-1)+1)
    tile_lookup={tuple(tiles_raw[i*64:i*64+64]):i for i in range(len(tiles_raw)//64) if i not in animated}
    graphics['tiles']=[[0]*64 for _ in range(base_count-len(tiles_raw)//64)]
    for bundle in mounts:
        validate(bundle)
        if bundle['id'] in seen:raise ValueError('重复挂载素材集')
        seen.add(bundle['id']);resolved=[];remapped=False
        for source_palette in [bundle['palette'],*bundle.get('extra_palettes',[])]:
            colors=[[int(c[j:j+2],16) for j in (1,3,5)]+[0 if i==0 else 255] for i,c in enumerate(source_palette)]
            flat=sum(colors,[]);bank=next((i for i,p in enumerate(palettes) if all(p[j:j+3]==flat[j:j+3] for j in range(4,64,4))),None)
            if bank is None:
                bank=next((i for i in range(13) if i not in used),None)
                if bank is not None:palettes[bank]=flat;graphics['palettes'].append(dict(bank=bank,colors=colors))
                else:
                    def distance(p):return sum(min(sum((c[k]-p[j*4+k])**2 for k in range(3)) for j in range(1,16)) for c in colors[1:])
                    bank=min(range(13),key=lambda i:distance(palettes[i]));remapped=remapped or distance(palettes[bank])>0
            used.add(bank);p=palettes[bank];mapping=[0]+[min(range(1,16),key=lambda j:sum((c[k]-p[j*4+k])**2 for k in range(3))) for c in colors[1:]]
            resolved.append((bank,mapping))
        ids={};tile_banks={}
        for tile in [dict(id='__transparent',pixels=[0]*64),*bundle.get('tiles',[])]:
            bank,mapping=resolved[tile.get('palette_index',0)]
            frames=tile.get('frames');raw=tuple(mapping[i] for i in (frames[0] if frames else tile['pixels']));tid=None if frames else tile_lookup.get(raw)
            if tid is None:
                tid=len(tiles_raw)//64+len(graphics['tiles']);graphics['tiles'].append(list(raw))
                if not frames:tile_lookup[raw]=tid
            if frames:
                period=tile.get('period',8);phase=tile.get('phase',0)
                signature=revision(dict(frames=frames,period=period,phase=phase))[:16]
                key='studio:'+bundle['id']+':'+tile['id']+':'+signature
                graphics.setdefault('animations',[]).append(dict(key=key,tile=tid,period=period,phase=phase,frames=[[mapping[i] for i in frame] for frame in frames]))
            if tid>=1024:raise ValueError('地图硬件 tile 已满（1024），请减少素材或复用已有 tile')
            ids[tile['id']]=tid;tile_banks[tile['id']]=bank
        mtids={};start=custom_start+len(metatiles)
        for n,mt in enumerate(bundle.get('metatiles',[])):
            row=[]
            for part in mt['tiles']:row.append((ids[part['tile']]|(1024 if part.get('flip_x') else 0)|(2048 if part.get('flip_y') else 0)|(tile_banks[part['tile']]<<12)) if part else ids['__transparent']|(resolved[0][0]<<12))
            id=start+n
            if id>=1024:raise ValueError('地图 metatile 已满（1024），请减少自动接边或素材种类')
            mtids[mt['id']]=id;metatiles.append(dict(entries=row,attributes=(mt.get('layer',0)<<29)|mt.get('behavior',0)))
        doors=__import__('studio_door_art').compile_bindings(bundle,mtids,resolved)
        if doors:graphics.setdefault('doors',[]).extend(doors)
        packs.append(dict(id=bundle['id'],name=bundle['name'],bank=resolved[0][0],banks=[r[0] for r in resolved],remapped=remapped,metatiles=mtids,prefabs=bundle.get('prefabs',[])))
    return dict(graphics=graphics,metatiles=metatiles,packs=packs,start=custom_start)
