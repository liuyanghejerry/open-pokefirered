"""Read-only before/after map images from validated project states."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import io
import copy
from PIL import Image
import firered_studio as studio
import studio_layouts


def document(state,name):
    if name not in state['registry']:return None
    info=state['registry'][name]
    layout=state['overlays']['maps'].get(name)
    if layout is None:layout=studio_layouts.effective(studio.ROOT,name,info)
    return dict(layout=copy.deepcopy(layout),events=state['events'][name])


def render(state,name,doc):
    if doc is None:return None
    layout=doc['layout'];info=state['registry'][name];w,h=layout['width'],layout['height']
    atlas,_=studio.atlas(info,layout.get('extra',[]),mounts=layout.get('custom_tilesets',[]),cave_assets=layout.get('cave_assets'))
    image=Image.new('RGBA',(w*16,h*16),(38,49,57,255));tiles={}
    for i,b in enumerate(layout['blocks']):
        tile=b&1023
        if tile not in tiles:tiles[tile]=atlas.crop((tile%16*16,tile//16*16,tile%16*16+16,tile//16*16+16))
        image.alpha_composite(tiles[tile],(i%w*16,i//w*16))
    missing=[]
    for npc in sorted(studio.studio_resources.npc_sprites(studio.ROOT,doc['events'],state['assets']),key=lambda n:n['y']):
        if npc.get('missing'):missing.append(dict(x=npc['x'],y=npc['y']));continue
        sprite=Image.open(io.BytesIO(base64.b64decode(npc['image'].split(',',1)[1]))).convert('RGBA')
        image.alpha_composite(sprite,(npc['x']*16+(16-npc['width'])//2,npc['y']*16+16-npc['height']))
    image.thumbnail((640,640),Image.Resampling.NEAREST)
    return dict(image=studio.png(image),width=w,height=h,pixel_width=image.width,pixel_height=image.height,downsampled=image.width!=w*16 or image.height!=h*16,missing_npcs=missing)


def changes(old,new):
    a=old['layout'] if old else {'width':0,'height':0,'blocks':[]}
    b=new['layout'] if new else {'width':0,'height':0,'blocks':[]}
    common=min(a['width'],b['width'])*min(a['height'],b['height'])
    result=dict(tiles=0,collision=0,elevation=0,added=b['width']*b['height']-common,removed=a['width']*a['height']-common)
    for y in range(min(a['height'],b['height'])):
        for x in range(min(a['width'],b['width'])):
            left=a['blocks'][y*a['width']+x];right=b['blocks'][y*b['width']+x]
            for key,mask in (('tiles',1023),('collision',3072),('elevation',61440)):
                if left&mask!=right&mask:result[key]+=1
    return result


def reviews(before,after,operations):
    names=set()
    for op in operations:
        if op.get('table') in ('maps','events'):
            names.add(op['id'])
            if op.get('new_id'):names.add(op['new_id'])
    result=[]
    for name in sorted(names):
        old,new=document(before,name),document(after,name)
        if old==new:continue
        result.append(dict(id=name,before=render(before,name,old),after=render(after,name,new),scope='editor_map_snapshot',changes=changes(old,new)))
    return result
