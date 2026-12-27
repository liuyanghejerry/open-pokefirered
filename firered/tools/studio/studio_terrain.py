"""Native quadrant terrain definitions. Synthesized metatiles reuse existing tiles.
No palette invention, raster resampling, or changed water-animation tile indices.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import struct


def material_groups(info, valid):
    valid=set(valid)
    groups=[]
    def add(id,label,ids):
        tiles=sorted(valid&set(ids))
        if tiles:groups.append(dict(id=id,label=label,tiles=tiles))
    if info.get('primary_tileset')=='gTileset_General':
        ground={1,8,9,16,17,486}|set(range(208,214))|set(range(216,222))|set(range(224,230))|set(range(258,264))
        vegetation={14,15,20,21,22,23,28,29,30,31,36,37,38,39}
        water={256,257}|set(range(264,309))
        add('ground','地面与道路',ground)
        add('vegetation','植被 · 树木',vegetation)
        add('water','水域与岸线',water)
        add('fixtures','建筑、设施及其他',set(range(640))-ground-vegetation-water)
    else:add('primary','公共素材',range(640))
    add('secondary','当前地图专用素材',range(640,640+len(info['metatiles_secondary'].read_bytes())//16))
    return groups


def catalog(info):
    if info.get('primary_tileset') != 'gTileset_General': return []
    return [dict(id='grass',label='草坪 / 清除地形',kind='ground',tiles=[1,8,9,16,17],collision=0),
            dict(id='pond',label='池塘 · 自动岸线',kind='blob',center=299,
                 outer=[290,292,306,308],edges=[291,300,307,298],inner=[305,304,297,296],collision=0),
            dict(id='path',label='道路 · 草地过渡',kind='blob',center=220,
                 outer=[211,213,227,229],edges=[212,221,228,219],inner=[258,259,260,261],collision=0),
            dict(id='forest',label='森林 · 完整树组',kind='forest',tiles=[14,15,20,21,22,23,28,29,30,31,36,37,38,39],collision=3)]


def pieces(preset,mask):
    result=[]
    for q,(a,b,diag) in enumerate([(1,8,16),(1,2,32),(4,8,128),(4,2,64)]):
        if mask&a and mask&b: tile=preset['center'] if mask&diag else preset['inner'][q]
        elif mask&a: tile=preset['edges'][3 if q%2==0 else 1]
        elif mask&b: tile=preset['edges'][0 if q<2 else 2]
        else: tile=preset['outer'][q]
        source_q=q
        flip_y=False
        if preset['id']=='pond' and q>=2:
            # The native southern land strip (306..308) cannot close a
            # water-cell brush: it cuts the corner off at a different height.
            # Mirror matching north-facing 8px bank/cap components instead.
            # Hardware flips preserve the native palette and animated water.
            side=8 if q%2==0 else 2
            if not mask&4:
                tile=preset['edges'][0] if mask&side else preset['outer'][q%2]
                source_q=q%2;flip_y=True
            elif mask&side and not mask&diag:
                tile=preset['inner'][q%2];source_q=q%2;flip_y=True
        piece=dict(id=tile,q=source_q)
        if flip_y:piece.update(flip_y=True,base_id=preset['center'],base_q=q)
        result.append(piece)
    return result


def definitions(info):
    entries={}
    attrs={}
    for offset,part in [(0,'primary'),(640,'secondary')]:
        for i,row in enumerate(struct.iter_unpack('<8H',info['metatiles_'+part].read_bytes())):entries[offset+i]=list(row)
        for i,(a,) in enumerate(struct.iter_unpack('<I',info['attributes_'+part].read_bytes())):attrs[offset+i]=a
    return entries,attrs


def assemble(entries,src):
    row=[]
    for q in range(8):
        piece=src[q%4]
        if q<4 and 'base_id' in piece:
            row.append(entries[piece['base_id']][piece['base_q']])
        else:
            row.append(entries[piece['id']][piece['q']+(4 if q>=4 else 0)] ^ (2048 if piece.get('flip_y') else 0))
    return row


def extension(info,extra):
    if not isinstance(extra,list): raise ValueError('扩展图块格式错误')
    start=640+len(info['metatiles_secondary'].read_bytes())//16
    if start+len(extra)>1024: raise ValueError('当前素材集已达到 1024 元瓦片上限，请减少形状种类')
    entries,attrs=definitions(info)
    presets={p['id']:p for p in catalog(info)}
    result=[]
    for item in extra:
        if not isinstance(item,dict) or set(item)!={'terrain','mask'}:raise ValueError('未知自动地形图块')
        preset=presets.get(item['terrain']);mask=item['mask']
        if not preset or preset['kind']!='blob' or type(mask) is not int or not 0<=mask<=255:raise ValueError('无效地形连接掩码')
        src=pieces(preset,mask)
        row=assemble(entries,src)
        result.append(dict(entries=row,attributes=attrs[preset['center']]))
    return result


def brushes(info):
    entries,attrs=definitions(info)
    lookup={(tuple(row),attrs.get(i,0)):i for i,row in entries.items()}
    result=catalog(info)
    for p in result:
        if p['kind']=='blob':
            p['family']=sorted({p['center'],*p['outer'],*p['edges'],*p['inner']})
            p['variants']=[]
            for mask in range(256):
                src=pieces(p,mask)
                row=tuple(assemble(entries,src))
                p['variants'].append(dict(id=lookup.get((row,attrs[p['center']])),pieces=src))
            # Native duplicate metatiles can be selected by the lookup (e.g.
            # road 486). They must remain members on the next brush stroke.
            p['family']=sorted(set(p['family'])|{v['id'] for v in p['variants'] if v['id'] is not None})
    return result
