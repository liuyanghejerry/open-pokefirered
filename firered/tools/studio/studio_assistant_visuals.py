"""Render selected assets and validated runtime snapshots for Codex, without reading user paths."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import base64
import io
import hashlib
import math
from PIL import Image, ImageDraw
import studio_assets


def raster(bundle, kind, item, frame=0):
    palette=[tuple(bytes.fromhex(c[1:]))+(255 if i else 0,) for i,c in enumerate(bundle['palette'])]
    def indexed(pixels,w,h):
        image=Image.new('RGBA',(w,h));image.putdata([palette[i] for i in pixels]);return image
    tiles={t['id']:t for t in bundle['tiles']}
    def metatile(mt):
        image=Image.new('RGBA',(16,16))
        for i,part in enumerate(mt['tiles']):
            if part is None:continue
            tile=indexed(tiles[part['tile']]['pixels'],8,8)
            if part.get('flip_x'):tile=tile.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            if part.get('flip_y'):tile=tile.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
            image.alpha_composite(tile,((i%4%2)*8,(i%4//2)*8))
        return image
    if kind=='tiles':return indexed(item['pixels'],8,8)
    if kind=='sprites':
        if type(frame) is not int or not 0<=frame<len(item['frames']):raise ValueError('AI 预览精灵帧无效')
        return indexed(item['frames'][frame],item['width'],item['height'])
    if kind=='metatiles':return metatile(item)
    if kind=='prefabs':
        image=Image.new('RGBA',(item['width']*16,item['height']*16));mts={m['id']:m for m in bundle['metatiles']}
        for i,id in enumerate(item['cells']):
            if id is not None:image.alpha_composite(metatile(mts[id]),((i%item['width'])*16,(i//item['width'])*16))
        return image
    raise ValueError('AI 预览素材类型无效')


def prepare_asset(context, folder):
    """Return trusted generated paths and a public image-to-record manifest."""
    if context.get('table')!='assets' or not isinstance(context.get('value'),dict):return [],[]
    bundle=studio_assets.validate(copy.deepcopy(context['value']))
    if bundle['id']!=context.get('id'):raise ValueError('AI 预览素材集标识不匹配')
    editing=context.get('editing') or {}
    kind=editing.get('kind',context.get('kind'))
    selected=editing.get('item_id',context.get('selected'))
    if kind is None or selected is None:return [],[]
    if editing and (editing.get('table')!='assets' or editing.get('id')!=bundle['id']):raise ValueError('AI 预览选区来源不匹配')
    if kind not in ('tiles','sprites','metatiles','prefabs'):raise ValueError('AI 预览素材类型无效')
    item=next((v for v in bundle[kind] if v['id']==selected),None)
    if item is None:raise ValueError('AI 预览选中素材已不存在')
    frame=editing.get('frame',0) if kind=='sprites' else 0
    image=raster(bundle,kind,item,frame)
    scale=max(1,min(8,512//max(image.size)))
    enlarged=image.resize((image.width*scale,image.height*scale),Image.Resampling.NEAREST)
    # Checkerboard is display-only, never written back into indexed pixels.
    background=Image.new('RGBA',enlarged.size)
    background.putdata([(210,218,218,255) if (x//(4*scale)+y//(4*scale))%2 else (242,246,246,255) for y in range(enlarged.height) for x in range(enlarged.width)])
    background.alpha_composite(enlarged)
    path=folder/'selected-asset.png';background.convert('RGB').save(path)
    info=dict(image_index=1,table='assets',id=bundle['id'],kind=kind,item_id=selected,frame=frame if kind=='sprites' else None,
              width=image.width,height=image.height,scale=scale,source='current_unsaved_asset_snapshot',scope='whole_selected_item_frame',
              transparency='checkerboard is display-only; palette index 0 remains transparent',sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    for key in ('resource','npc_graphics'):
        if key in item:info[key]=copy.deepcopy(item[key])
    paths,metadata=[path],[info]
    if kind=='sprites' and len(item['frames'])>1:
        count=len(item['frames']);columns=min(8,math.ceil(math.sqrt(count)));rows=math.ceil(count/columns)
        cell_width=max(image.width,24)+8;cell_height=image.height+16
        sheet=Image.new('RGB',(columns*cell_width,rows*cell_height),(35,43,49));draw=ImageDraw.Draw(sheet);rects=[]
        for index in range(count):
            left=(index%columns)*cell_width+4;top=(index//columns)*cell_height+12
            rects.append(dict(frame=index,x=left,y=top,width=image.width,height=image.height))
            draw.text((left,top-11),str(index)+(' *' if index==frame else ''),fill=(255,220,120) if index==frame else (235,240,240))
            checker=Image.new('RGBA',image.size)
            checker.putdata([(210,218,218,255) if (x//4+y//4)%2 else (242,246,246,255) for y in range(image.height) for x in range(image.width)])
            checker.alpha_composite(raster(bundle,kind,item,index));sheet.paste(checker.convert('RGB'),(left,top))
        sheet_scale=max(1,min(4,1024//max(sheet.size)))
        sheet_path=folder/'selected-sprite-frames.png';sheet.resize((sheet.width*sheet_scale,sheet.height*sheet_scale),Image.Resampling.NEAREST).save(sheet_path)
        sheet_info=dict(image_index=2,table='assets',id=bundle['id'],kind='sprite_sheet',item_id=selected,
            source='current_unsaved_asset_snapshot',scope='whole_selected_sprite_all_frames',width=sheet.width,height=sheet.height,
            scale=sheet_scale,columns=columns,rows=rows,frame_count=count,selected_frame=frame,frame_rects=rects,fps=item.get('fps'),
            frame_order='zero-based array order, row-major; labels and selected-frame star are display-only; no inferred direction or playback order',
            transparency=info['transparency'],sha256=hashlib.sha256(sheet_path.read_bytes()).hexdigest())
        for key in ('resource','npc_graphics'):
            if key in info:sheet_info[key]=copy.deepcopy(info[key])
        paths.append(sheet_path);metadata.append(sheet_info)
    return paths,metadata


def prepare_asset_overview(context,folder):
    """Optional bounded contact sheets: every item, first frame of each sprite."""
    if not context.get('asset_overview'):return [],[]
    if context.get('asset_overview') is not True or context.get('table')!='assets':raise ValueError('素材总览需要当前素材集上下文')
    bundle=studio_assets.validate(copy.deepcopy(context.get('value')))
    if bundle['id']!=context.get('id'):raise ValueError('素材总览标识不匹配')
    paths,metadata=[],[]
    for kind in ('tiles','metatiles','prefabs','sprites'):
        items=bundle[kind]
        if not items:continue
        edge=32 if kind in ('tiles','metatiles') else 64
        columns=min(32 if kind=='tiles' else 16 if kind=='metatiles' else 8,math.ceil(math.sqrt(len(items))))
        cell_width=edge+8;cell_height=edge+16;rows=math.ceil(len(items)/columns)
        image=Image.new('RGB',(columns*cell_width,rows*cell_height),(35,43,49));draw=ImageDraw.Draw(image);entries=[]
        for i,item in enumerate(items):
            source=raster(bundle,kind,item,0);w,h=source.size
            # Whole-item thumbnails retain aspect ratio; do not imply exact pixel inspection.
            ratio=min(edge/w,edge/h);ratio=max(1,int(ratio)) if ratio>=1 else ratio
            tw,th=max(1,round(w*ratio)),max(1,round(h*ratio));left=(i%columns)*cell_width+4;top=(i//columns)*cell_height+12
            thumb=source.resize((tw,th),Image.Resampling.NEAREST);checker=Image.new('RGBA',(tw,th))
            checker.putdata([(210,218,218,255) if (x//4+y//4)%2 else (242,246,246,255) for y in range(th) for x in range(tw)])
            checker.alpha_composite(thumb);image.paste(checker.convert('RGB'),(left,top));draw.text((left,top-11),str(i),fill=(235,240,240))
            entries.append(dict(index=i,item_id=item['id'],x=left,y=top,width=tw,height=th,source_width=w,source_height=h,frame=0 if kind=='sprites' else None,downsampled=ratio<1))
        path=folder/('asset-overview-'+kind+'.png');image.save(path);paths.append(path)
        metadata.append(dict(kind='asset_overview',table='assets',id=bundle['id'],group=kind,source='current_unsaved_asset_snapshot',scope='all_items_in_group_first_sprite_frame',width=image.width,height=image.height,scale=1,columns=columns,item_count=len(items),items=entries,
            notes='Zero-based labels map to items. Sprites show frame 0 only. Thumbnails may be downsampled; use selected asset attachment and indexed source for exact edits. Checkerboard and labels are display-only. This does not authorize edits to other items.',sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
    return paths,metadata


def prepare_scene(context, folder):
    observed=context.get('scene_preview')
    if not isinstance(observed,dict) or 'rendered_image' not in observed:return [],[]
    packet=observed['rendered_image']
    if observed.get('scope')!='runtime_observation_only' or observed.get('error') or not isinstance(observed.get('state'),dict):raise ValueError('AI 场景图片缺少有效运行观测')
    if not isinstance(packet,dict) or packet.get('width')!=240 or packet.get('height')!=160:raise ValueError('AI 场景图片需要240×160')
    frame=packet.get('frame')
    if type(frame) is not int or not 0<=frame<=6000 or frame!=observed.get('frame') or frame!=observed['state'].get('frame'):raise ValueError('AI 场景图片与观测帧不一致')
    if any(type(observed.get(k)) is not bool for k in ('project_matches','form_matches')):raise ValueError('AI 场景图片缺少版本状态')
    data=packet.get('data_url');prefix='data:image/png;base64,'
    if not isinstance(data,str) or not data.startswith(prefix) or len(data)>350000:raise ValueError('AI 场景图片格式或大小无效')
    try:
        raw=base64.b64decode(data[len(prefix):],validate=True)
        with Image.open(io.BytesIO(raw)) as source:
            if source.format!='PNG' or source.size!=(240,160) or getattr(source,'n_frames',1)!=1:raise ValueError('AI 场景图片尺寸或格式无效')
            source.load();image=source.convert('RGB')
    except (ValueError,OSError) as e:raise ValueError('AI 场景 PNG 无效') from e
    path=folder/'observed-scene.png';image.resize((720,480),Image.Resampling.NEAREST).save(path)
    info=dict(kind='scene',width=240,height=160,scale=3,frame=frame,source='runtime_observation_only',
        project_matches=observed['project_matches'],form_matches=observed['form_matches'],
        stale=not(observed['project_matches'] and observed['form_matches']),sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    return [path],[info]


def prepare_map(context, folder):
    observed=context.get('map_preview')
    if not isinstance(observed,dict) or 'rendered_image' not in observed:return [],[]
    editing=context.get('editing') or {}
    if observed.get('scope')!='map_editor_observation_only' or observed.get('omitted_reason') or editing.get('editor')!='map_canvas' or editing.get('table')!='maps' or observed.get('map_id')!=editing.get('id'):raise ValueError('AI 地图图片来源不匹配')
    w,h=observed.get('width'),observed.get('height')
    if any(type(n) is not int or not 1<=n<=256 for n in (w,h)) or observed.get('tile_size')!=16 or (w,h)!=(editing.get('width'),editing.get('height')):raise ValueError('AI 地图图片尺寸不匹配')
    if context.get('table')=='maps':
        value=context.get('value') or {}
        if context.get('id')!=observed['map_id'] or (w,h)!=(value.get('width'),value.get('height')):raise ValueError('AI 地图图片与当前地图不一致')
    elif context.get('table')!='project':raise ValueError('AI 地图图片缺少地图草稿')
    overlays=observed.get('overlays')
    if not isinstance(overlays,dict) or set(overlays)!={'grid','collision','upper','events','cursor','selection'} or any(type(v) is not bool for v in overlays.values()):raise ValueError('AI 地图图片缺少辅助显示状态')
    packet=observed['rendered_image']
    if not isinstance(packet,dict) or (packet.get('width'),packet.get('height'))!=(w*16,h*16):raise ValueError('AI 地图像素尺寸不匹配')
    data=packet.get('data_url');prefix='data:image/png;base64,'
    if not isinstance(data,str) or not data.startswith(prefix) or len(data)>12000000:raise ValueError('AI 地图图片格式或大小无效')
    try:
        raw=base64.b64decode(data[len(prefix):],validate=True)
        with Image.open(io.BytesIO(raw)) as source:
            if source.format!='PNG' or source.size!=(w*16,h*16) or getattr(source,'n_frames',1)!=1:raise ValueError('AI 地图 PNG 尺寸或格式无效')
            source.load();image=source.convert('RGB')
    except (ValueError,OSError) as e:raise ValueError('AI 地图 PNG 无效') from e
    path=folder/'observed-map.png';image.save(path)
    info=dict(kind='map',id=observed['map_id'],width=w*16,height=h*16,tile_size=16,scale=1,
              source='map_editor_observation_only',scope='whole_map_editor_canvas',overlays=copy.deepcopy(overlays),
              sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    return [path],[info]


def prepare(context,folder):
    paths,meta=prepare_asset(context,folder)
    overview_paths,overview_meta=prepare_asset_overview(context,folder)
    paths+=overview_paths;meta+=overview_meta
    scene_paths,scene_meta=prepare_scene(context,folder)
    paths+=scene_paths;meta+=scene_meta
    map_paths,map_meta=prepare_map(context,folder)
    paths+=map_paths;meta+=map_meta
    for i,entry in enumerate(meta):entry['image_index']=i+1
    return paths,meta


def prepare_editor(context, directory=None):
    """Validate the typed editor picture packet and return text, paths, receipts."""
    from studio_assistant_editor_visuals import prepare
    return prepare(context,directory)


prepare_observations = prepare

def prepare(context,folder=None):
    # Original observation packets return (paths, receipts); the typed editor
    # packet returns (sanitized context, paths, receipts). Its explicit visuals
    # field and optional validation-only call distinguish the established APIs.
    if folder is None or isinstance(context,dict) and 'visuals' in context:
        return prepare_editor(context,folder)
    return prepare_observations(context,folder)


def __getattr__(name):
    import studio_assistant_editor_visuals as editor
    return getattr(editor,name)
