"""Compile editable cave sources into atomic Studio map layouts."""
import copy
import struct
import johto_editor_model as model
import studio_layouts


def prepare(name,value,original,info,events,root):
    doc=value.get('source_document')
    if not isinstance(doc,dict) or doc.get('id')!=LEGACY.get(name,name) or doc.get('kind')!='cave':raise ValueError('洞穴源文档需要匹配地图标识')
    if (doc.get('width'),doc.get('height'))!=(value.get('width'),value.get('height')):raise ValueError('洞穴源尺寸与地图尺寸不一致')
    if value.get('custom_tilesets') or value.get('extra'):raise ValueError('洞穴源图层暂不接受独立元瓦片覆盖')
    compiled=model.compile_cave_assets(doc)
    blocks=[v[0] for v in struct.iter_unpack('<H',compiled['files']['map.bin'])]
    w,h=compiled['width'],compiled['height']
    for group in ('objects','warps','coord_events','bg_events'):
        entries=events.get(group,[])
        if not isinstance(entries,list):raise ValueError('地图事件需要列表')
        for e in entries:
            if not isinstance(e,dict) or any(type(e.get(k)) is not int for k in ('x','y')):raise ValueError('地图事件坐标需要整数')
    studio_layouts.bounds(events,w,h)
    for event in events.get('objects',[])+events.get('warps',[]):
        if blocks[event['y']*w+event['x']]&0xC00:raise ValueError('洞穴 NPC 与出口需要可通行地面')
    result=dict(original,width=w,height=h,blocks=blocks,extra=[],custom_tilesets=[],metatiles=[],
                graphics=dict(tiles=[],palettes=[]),border_fill=compiled['border_fill'],
                source_document=copy.deepcopy(doc),cave_assets={k:list(v) for k,v in compiled['files'].items() if k!='map.bin'},
                tileset=studio_layouts.signature(info))
    if name in LEGACY:result['source_project']=LEGACY[name]
    return result


LEGACY={'Johto_Azalea_SlowpokeWell_B1F':'slowpoke-well'}

def legacy_path(root,name):
    return model.project_path(LEGACY[name]) if root==model.ROOT else root/'assets/johto/editor'/f'{LEGACY[name]}.json'


def legacy_document(root,name):
    import json
    path=legacy_path(root,name)
    return json.loads(path.read_text()) if path.exists() else model.default_document(LEGACY[name])
