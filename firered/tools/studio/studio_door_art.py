"""Palette-preserving, editable three-frame doors attached to named metatiles."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,re
import studio_metatile_copy


def specifications(root):
    source=(root/'crates/firered-data/src/doors_gen.rs').read_text();result={}
    for body in re.findall(r'DoorAnim\s*\{(.*?)\n\s*\}',source,re.S):
        number=re.search(r'metatile_id:\s*(\d+)',body)
        if not number:continue
        field=lambda key:re.search(key+r':\s*(\w+)',body)[1]
        raw_banks=re.search(r'palettes:\s*\[([^\]]+)\]',body)[1]
        banks=([int(raw_banks.split(';')[0])]*int(raw_banks.split(';')[1]) if ';' in raw_banks else [int(n) for n in raw_banks.split(',') if n.strip()])
        resource=re.search(r'include_bytes!\("[^"]*assets/([^"]+)"\)',body)[1]
        result[int(number[1])]=dict(sliding=field('sliding')=='true',double=field('double')=='true',height=int(field('frame_h')),banks=banks,path=root/'assets'/resource)
    return result


def validate_bindings(bundle):
    bindings=bundle.get('door_animations',{})
    if not isinstance(bindings,dict) or len(bindings)>128:raise ValueError('门动画绑定需要最多128项的对象')
    metas={m['id']:m for m in bundle.get('metatiles',[])};prefabs={p['id']:p for p in bundle.get('prefabs',[])};tiles={t['id']:t for t in bundle.get('tiles',[])}
    for identity,binding in bindings.items():
        if identity not in metas or metas[identity].get('behavior',0)!=0x69:raise ValueError('门动画目标需要行为105（0x69）的门元瓦片')
        if not isinstance(binding,dict) or set(binding)!={'frames','sliding'} or type(binding['sliding'])is not bool:raise ValueError('门动画需要 frames 和 sliding')
        frames=binding['frames']
        if not isinstance(frames,list) or len(frames)!=3 or any(not isinstance(f,str) or f not in prefabs for f in frames):raise ValueError('门动画需要三个已存在的预制件帧')
        shape=None;palette_positions=None
        for frame in frames:
            p=prefabs[frame]
            if p['width']!=1 or p['height'] not in (1,2) or None in p['cells']:raise ValueError('门帧需要完整的1×1或1×2预制件')
            if shape is None:shape=p['height']
            if shape!=p['height']:raise ValueError('三个门帧尺寸必须一致')
            banks=[]
            for cell in p['cells']:
                m=metas[cell]
                if any(part is None for part in m['tiles'][:4]) or any(part is not None for part in m['tiles'][4:]):raise ValueError('门帧需要四块底层图块，上层为空；透明像素保留索引0')
                for part in m['tiles'][:4]:
                    t=tiles[part['tile']]
                    if t.get('frames'):raise ValueError('门帧不能使用独立循环动画图块')
                    banks.append(t.get('palette_index',0))
            if palette_positions is None:palette_positions=banks
            if palette_positions!=banks:raise ValueError('三个门帧相同象限需要使用同一调色板')


def bind(bundle,args):
    if set(args)!={'metatile','frames','sliding'}:raise ValueError('需要 metatile、frames 和 sliding')
    result=copy.deepcopy(bundle);identity=args['metatile']
    if not isinstance(identity,str):raise ValueError('门元瓦片标识需要文本')
    if args['frames'] is None:
        if type(args['sliding'])is not bool:raise ValueError('sliding 需要布尔值')
        result.setdefault('door_animations',{}).pop(identity,None)
    else:result.setdefault('door_animations',{})[identity]=dict(frames=args['frames'],sliding=args['sliding'])
    __import__('studio_assets').validate(result);return result


def create(studio,identity,args,info=None):
    if set(args)-{'map','block','above','name'} or not isinstance(args.get('map'),str) or type(args.get('block'))is not int or not 0<=args['block']<=65535:raise ValueError('复制门动画需要 map、block，可选 above 与 name')
    info=info or studio.map_info(args['map']);mt=args['block']&1023
    from studio_terrain import definitions
    _,attrs=definitions(info)
    if attrs.get(mt,0)&511!=0x69:raise ValueError('来源元瓦片不是门（行为105）')
    spec=specifications(studio.ROOT).get(mt)
    if info['secondary_tileset']=='gTileset_StudioCave' and mt>=640:spec=None
    if spec is None:raise ValueError('来源门没有可复制的原生开合动画')
    height=spec['height'];above=args.get('above')
    if height==32 and (type(above)is not int or not 0<=above<=65535):raise ValueError('两格高的门还需要 above 上方格')
    blocks=[above,args['block']] if height==32 else [args['block']]
    bundle=studio_metatile_copy.pattern(studio,identity,dict(map=args['map'],width=1,height=height//16,blocks=blocks,name=args.get('name','门动画 · '+args['map'])),info)
    bundle['prefabs'][0].update(id='closed',name='关闭的门')
    palettes=[bundle['palette'],*bundle.get('extra_palettes',[])];raw=__import__('studio_map_palettes').raw(info);bank_ids=[]
    for bank in spec['banks']:
        colors=['#'+raw[bank*64+i*4:bank*64+i*4+3].hex() for i in range(16)]
        if colors not in palettes:palettes.append(colors)
        bank_ids.append(palettes.index(colors))
    bundle['palette']=palettes[0];bundle['extra_palettes']=palettes[1:]
    # gbagfx ConvertBitDepth reduces indexed PNG colors modulo 16 for 4bpp.
    # Older imports retained the PNG's palette-page bits on some elevator art.
    pixels=bytes(p&15 for p in spec['path'].read_bytes())
    if len(pixels)!=height*16*3:raise ValueError('原生门动画数据不完整')
    lookup={(t.get('palette_index',0),tuple(t['pixels'])):t['id'] for t in bundle['tiles']}
    frames=[]
    for frame in range(3):
        cells=[]
        for my in range(height//16):
            parts=[]
            for q in range(4):
                px=q%2*8;py=my*16+q//2*8;bank=bank_ids[my*4+q]
                indices=tuple(pixels[(frame*height+py+y)*16+px+x] for y in range(8) for x in range(8));key=(bank,indices)
                if key not in lookup:
                    tile='door_tile_'+str(len(bundle['tiles']));lookup[key]=tile;bundle['tiles'].append(dict(id=tile,name=tile,pixels=list(indices),palette_index=bank))
                parts.append(dict(tile=lookup[key]))
            mid=f'opening_{frame}_{my}';cells.append(mid);bundle['metatiles'].append(dict(id=mid,name=mid,tiles=parts+[None]*4,layer=1,behavior=0,collision=0,elevation=3))
        fid=f'opening_{frame}';frames.append(fid);bundle['prefabs'].append(dict(id=fid,name='开门帧 '+str(frame+1),width=1,height=height//16,cells=cells))
    bottom=bundle['prefabs'][0]['cells'][-1]
    bundle['door_animations']={bottom:dict(frames=frames,sliding=spec['sliding'])}
    bundle['source_resource'].update(kind='door-animation',closed_prefab='closed',door_metatile=bottom)
    return __import__('studio_assets').validate(bundle)


def compile_bindings(bundle,mtids,resolved):
    """Use the same palette assignment as mounted static tiles, without loss."""
    validate_bindings(bundle);out=[];prefabs={p['id']:p for p in bundle['prefabs']};metas={m['id']:m for m in bundle['metatiles']};tiles={t['id']:t for t in bundle['tiles']}
    for identity,binding in bundle.get('door_animations',{}).items():
        frames=[];banks=None;height=None
        for fid in binding['frames']:
            p=prefabs[fid];height=p['height']*16;pixels=[0]*(16*height);current=[]
            for my,cell in enumerate(p['cells']):
                for q,part in enumerate(metas[cell]['tiles'][:4]):
                    tile=tiles[part['tile']];bank,mapping=resolved[tile.get('palette_index',0)];current.append(bank)
                    for y in range(8):
                        for x in range(8):
                            ink=tile['pixels'][(7-y if part.get('flip_y') else y)*8+(7-x if part.get('flip_x') else x)]
                            pixels[(my*16+q//2*8+y)*16+q%2*8+x]=mapping[ink]
            banks=current;frames.extend(pixels)
        out.append(dict(metatile_id=mtids[identity],sliding=binding['sliding'],double=height==32,frame_h=height,palettes=banks+[0]*(8-len(banks)),pixels=frames))
    return out
