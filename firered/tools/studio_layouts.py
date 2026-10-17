"""Persistent editor source, consumed by both Studio and GameMap::from_files."""
import hashlib
import json
import struct


def path(root): return root/'assets/editor/map-layouts.json'


def document(root):
    p=path(root)
    return json.loads(p.read_text()) if p.exists() else dict(version=1,maps={})


def entry(root,name): return document(root)['maps'].get(name)


def signature(info):
    return hashlib.sha256(b''.join(info[k].read_bytes() for k in
        ('tiles','palettes','metatiles_primary','metatiles_secondary','attributes_primary','attributes_secondary'))).hexdigest()


def source_signature(info):
    # Persistence guards the unmodified source, while atlas caches fingerprint
    # the effective sliced bytes through signature().
    return signature(info.get('_studio_material_native',info))


def effective(root,name,info):
    layer=entry(root,name)
    base=dict(width=info['width'],height=info['height'],blocks=[v[0] for v in struct.iter_unpack('<H',info['map'].read_bytes())],extra=[])
    if name=='Johto_Azalea_SlowpokeWell_B1F' and (not layer or layer.get('source_project')) and not (layer or {}).get('cave_assets'):
        import johto_editor_model as model
        doc,_=model.read_document('slowpoke-well');model.validate(doc)
        if layer and 'events_json' in layer:base['events_json']=layer['events_json']
        return model.source_layout(base,doc)
    if layer:
        if not layer.get('cave_assets') and layer.get('tileset')!=source_signature(info):
            raise ValueError(f'{name}: 素材集已变化，请先迁移 assets/editor/map-layouts.json 中的地图图块，避免错配')
        base.update(layer)
    return base


def put(root,name,value):
    doc=document(root);doc['maps'][name]=value
    p=path(root);p.parent.mkdir(parents=True,exist_ok=True)
    tmp=p.with_suffix('.json.tmp');tmp.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n');tmp.replace(p)


def bounds(events,width,height):
    for group in ('objects','warps','coord_events','bg_events'):
        for e in events.get(group,[]):
            if not 0<=e.get('x',0)<width or not 0<=e.get('y',0)<height:
                raise ValueError(f"缩小会裁掉 {group} ({e.get('x')},{e.get('y')})，请先移动该事件")


def reserved_map_ids(root):
    p=root/'assets/maps/index.json'
    return {m.get('map_id') for m in json.loads(p.read_text()).get('maps',[])} if p.exists() else set()
def validate_border(pattern, valid):
    if pattern is None:return
    if not isinstance(pattern,dict) or set(pattern)!={'width','height','blocks'}:
        raise ValueError('边界图案需要 width、height 和 blocks')
    w,h=pattern['width'],pattern['height']
    if any(type(v) is not int or not 1<=v<=255 for v in (w,h)):
        raise ValueError('边界图案宽高应为 1–255 格')
    if w*h>16384:raise ValueError('边界图案最多 16384 格')
    cells=pattern['blocks']
    if not isinstance(cells,list) or len(cells)!=w*h or any(type(v) is not int or not 0<=v<=65535 or (v&1023) not in valid for v in cells):
        raise ValueError('边界图案包含无效元瓦片或尺寸不匹配')
