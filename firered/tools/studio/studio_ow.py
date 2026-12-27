"""Shared identity and rasterization for editable static or nine-frame NPC art."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_assets

def name(bundle,sprite):return 'studio_'+bundle.encode().hex()+'_'+sprite.encode().hex()
def compatible(sprite):return all(type(sprite.get(k)) is int and 8<=sprite[k]<=128 for k in ('width','height')) and len(sprite.get('frames',[])) in (1,9)
def sheets(root,overrides=()):
    result={}
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for bundle in overrides:
        studio_assets.validate(bundle)
        bundles[bundle['id']]=bundle
    for bundle in bundles.values():
        for sprite in bundle.get('sprites',[]):
            if not compatible(sprite):continue
            colors=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255]) for i,c in enumerate(bundle['palette'])]
            width=sprite['width'];height=sprite['height'];count=len(sprite['frames'])
            raw=b''.join(colors[sprite['frames'][f][y*width+x]] for y in range(height) for f in range(count) for x in range(width))
            key=name(bundle['id'],sprite['id'])
            result[key]=dict(width=width*count,height=height,frame_width=width,raw=raw,label=bundle['name']+' / '+sprite['name'])
    for key,(bundle,sprite) in studio_assets.registered_sprites(root,dict(tilesets=list(bundles.values()))).items():
        colors=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255])for i,c in enumerate(bundle['palette'])]
        width,height=sprite['width'],sprite['height'];count=len(sprite['frames'])
        raw=b''.join(colors[sprite['frames'][f][y*width+x]]for y in range(height)for f in range(count)for x in range(width))
        result[key.removeprefix('OBJ_EVENT_GFX_').lower()]=dict(width=width*count,height=height,frame_width=width,raw=raw,label=bundle['name']+' / '+sprite['name'])
    return result

def protect_bindings(root,old,new):
    if not old:return
    removed={name(old['id'],s['id']) for s in old.get('sprites',[]) if compatible(s)}-{name(new['id'],s['id']) for s in new.get('sprites',[]) if compatible(s)}
    if not removed:return
    documents=[json.loads(p.read_text()) for p in (root/'assets/maps').glob('*/events.json')]
    layouts=root/'assets/editor/map-layouts.json'
    if layouts.exists():documents.extend(json.loads(v['events_json']) for v in json.loads(layouts.read_text()).get('maps',{}).values() if v.get('events_json'))
    for events in documents:
        for npc in events.get('objects',[]):
            key=npc.get('graphics_id','').removeprefix('OBJ_EVENT_GFX_').lower()
            if key in removed:raise ValueError('此 OW 正被 NPC 使用，请先更换角色外观，再删除或改变帧规格')
