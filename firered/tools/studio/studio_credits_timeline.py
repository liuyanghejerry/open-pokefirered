"""Typed credits commands with stable staff-page and map references."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json

MON_OPTIONAL={'frame':0,'cry_species':'none','cry_frame':0,'layers':[],'ring_mode':'scale','ring_affine_from':256,'ring_affine_to':256}

MAP_OPTIONAL={'camera':[]}

VISUAL={'duration':150,'fade_in':0,'fade_out':0}
TEMPLATES={
 'map':dict(kind='map',map='PalletTown',x=6,y=8,dx=0,dy=0,pan_frames=1280,avatar='player',ground='city',ground_speed=1,avatar_x=208,avatar_y=80,avatar_motion='none',**MAP_OPTIONAL,**VISUAL),
 'staff':dict(kind='staff',page='native_000',**VISUAL),
 'mon':dict(kind='mon',sprite='charizard_1',backdrop='ring',x=120,y=40,scale_from=100,scale_to=100,ring_from=100,ring_to=100,ring_y=80,**MON_OPTIONAL,**VISUAL),
 'closing':dict(kind='closing',screen='the_end',wait=False,**VISUAL),
 'wait':dict(kind='wait',duration=60,button=False,clear_text=True),
 'legacy':dict(kind='legacy',page='native_000',**VISUAL),
}

def integer(v,lo,hi):
 if type(v) is not int or not lo<=v<=hi:raise ValueError(f'片尾时间线数值需要 {lo}–{hi}')

def identity(key):
 if key!='overview':raise ValueError('片尾时间线目标应为 overview')

def species_rows(studio,overrides=None):
 rows={str(i):r for i,r in enumerate(studio.table_root('species')[3]) if r and not r.get('studio_retired')}
 for (table,key),value in (overrides or {}).items():
  if table=='species':
   at=str(key) if str(key) in rows else next((i for i,r in rows.items() if r['name']==key),str(key))
   if studio.studio_record_removal.pending(value):rows.pop(at,None)
   else:rows[at]=value
 return {r['name']:r for r in rows.values()}

def has_front(studio,name,row):
 return bool(row.get('front_sprite')) or name=='UNOWN' or (row.get('template_species') or name).lower() in json.loads((studio.ROOT/'assets/battle_fronts.json').read_text())

def has_cry(studio,name,row,overrides=None):
 source=row.get('cry') or name
 pending=(overrides or {}).get(('audio',source))
 if pending is not None:return pending.get('kind')=='sfx' and not studio.studio_record_removal.pending(pending)
 if (studio.ROOT/'assets/cries'/(source+'.wav')).is_file():return True
 if source.startswith('SE_STUDIO_'):
  import studio_audio
  return any(r['id']==source for r in studio_audio.catalog(studio.ROOT,'sfx'))
 return False

def pixel_sprites(root,overrides=None):
 import studio_assets
 bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
 for key,value in (overrides or {}).items():
  if value.get('_studio_delete'):bundles.pop(key,None)
  else:bundles[key]=value
 return {f"asset:{b['id']}/{s['id']}":dict(bundle=b,sprite=s) for b in bundles.values() for s in b.get('sprites',[])}

def validate_pixel_source(sprite,frame,pixels):
 if not isinstance(sprite,str) or not sprite.startswith('asset:'):return
 value=pixels.get(sprite)
 if value is None:raise ValueError('片尾时间线引用了不存在的像素精灵：'+sprite)
 integer(frame,-1,len(value['sprite']['frames'])-1)

def validate_pixel_references(root,bundles=None,timeline_value=None):
 explicit=timeline_value is not None;path=root/'assets/credits_timeline.json'
 if timeline_value is None:
  if not path.exists():return
  timeline_value=json.loads(path.read_text())
 pixels=pixel_sprites(root,bundles);old_pixels=pixel_sprites(root) if not explicit else {}
 for c in timeline_value.get('commands',[]):
  if c.get('kind')!='mon':continue
  for art in [c,*c.get('layers',[])]:
   source=art.get('sprite');frame=art.get('frame',0)
   if not isinstance(source,str) or not source.startswith('asset:'):continue
   validate_pixel_source(source,frame,pixels)
   if frame>=0 and source in old_pixels and source in pixels:
    old=old_pixels[source]['sprite']['frames'];new=pixels[source]['sprite']['frames']
    if len(old)!=len(new) and old[:frame+1]!=new[:frame+1]:raise ValueError('被引用帧的索引发生变化，请在同组时间线中明确迁移：'+source)

def choices(studio):
 pages=studio.studio_credits.read(studio,'overview')['value']['pages'];pixels=pixel_sprites(studio.ROOT)
 return dict(legacy_timing={k:studio.studio_credits_scenes.read(studio,'overview')['value'][k] for k in ('page_frames','copyright_frames')},maps=list(studio.map_registry()),pages=[dict(id=p['id'],label=(p['title'].strip().replace('\n',' / ') or p['names'].strip().replace('\n',' / ') or '空白页')) for p in pages],sprites=studio.studio_credits_scenes.choices(studio.ROOT)['sprite']+['species:'+name for name,row in species_rows(studio).items() if has_front(studio,name,row)]+list(pixels),pixel_sprites=[dict(id=k,label=v['bundle']['name']+' / '+v['sprite']['name'],width=v['sprite']['width'],height=v['sprite']['height'],frames=len(v['sprite']['frames']),fps=v['sprite'].get('fps',6)) for k,v in pixels.items()],cry_species=['none',*[name for name,row in species_rows(studio).items() if has_cry(studio,name,row)]],templates=copy.deepcopy(TEMPLATES))

def validate_sprite(studio,sprite,species,sprites,check_refs):
 if not isinstance(sprite,str):raise ValueError('图片资源需要文本标识')
 if sprite.startswith('species:'):
  name=sprite[8:]
  if check_refs and name not in species:raise ValueError('片尾时间线引用了不存在或已退役的宝可梦：'+name)
  if check_refs and not has_front(studio,name,species[name]):raise ValueError('此宝可梦缺少正面图：'+name)
 elif sprite.startswith('asset:'):
  if len(sprite[6:].split('/'))!=2:raise ValueError('像素精灵需要 asset:素材集/精灵 标识')
 elif sprite not in sprites:raise ValueError('未知的宝可梦画面：'+sprite)

def validate(studio,value,overrides=None,check_refs=True):
 if not isinstance(value,dict) or set(value)!={'enabled','commands'} or type(value['enabled']) is not bool or not isinstance(value['commands'],list) or len(value['commands'])>512:raise ValueError('片尾时间线需要 enabled 开关和 0–512 条 commands')
 overrides=overrides or {};ids=set();maps=None;registry=None
 if check_refs and any(c.get('kind') in ('staff','legacy') for c in value['commands'] if isinstance(c,dict)):
  previous=studio.studio_credits.read(studio,'overview')['value'];pages=studio.studio_credits.normalize(studio.ROOT,overrides.get(('credits','overview'),previous),previous)['pages'];ids={p['id'] for p in pages}
 pixels=pixel_sprites(studio.ROOT,{i:v for (t,i),v in overrides.items() if t=='assets'}) if check_refs else {};sprites=studio.studio_credits_scenes.choices(studio.ROOT)['sprite'];species=species_rows(studio,overrides) if check_refs else {}
 for index,c in enumerate(value['commands']):
  if not isinstance(c,dict) or not isinstance(c.get('kind'),str) or c.get('kind') not in TEMPLATES or set(c)-set(TEMPLATES[c['kind']]) or set(TEMPLATES[c['kind']])-set(c)-(set(MON_OPTIONAL) if c['kind']=='mon' else set(MAP_OPTIONAL) if c['kind']=='map' else set()):raise ValueError(f'第 {index+1} 条片尾指令字段不完整或类型未知')
  kind=c['kind'];integer(c['duration'],0 if kind=='wait' and c['button'] is True else 1,36000)
  if kind!='wait':
   for k in ('fade_in','fade_out'):integer(c[k],0,c['duration'])
   if c['fade_in']+c['fade_out']>c['duration']:raise ValueError('淡入与淡出总时长不能超过指令时长')
  if kind in ('staff','legacy'):
   if not isinstance(c['page'],str) or not c['page'] or check_refs and c['page'] not in ids:raise ValueError(f'片尾时间线第 {index+1} 条引用了不存在的职员页：{c["page"]}；先移除对应分镜，或在同组方案迁移引用')
  elif kind=='map':
   if not isinstance(c['map'],str):raise ValueError('地图镜头需要地图标识')
   for k in ('dx','dy'):integer(c[k],-4,4)
   for k in ('x','y'):integer(c[k],0,4095)
   integer(c['pan_frames'],0,36000);integer(c['ground_speed'],0,8);integer(c['avatar_x'],-128,368);integer(c['avatar_y'],-128,288)
   keys=c.get('camera',[])
   if not isinstance(keys,list) or len(keys)>32:raise ValueError('镜头关键帧需要0–32项；空列表沿用固定速度')
   previous=-1
   for at,key in enumerate(keys):
    if not isinstance(key,dict) or set(key)!={'frame','cx','cy','zoom'}:raise ValueError('镜头关键帧需要 frame/cx/cy/zoom')
    integer(key['frame'],0,c['pan_frames']);integer(key['cx'],-65536,65536);integer(key['cy'],-65536,65536);integer(key['zoom'],25,400)
    if key['frame']<=previous or at==0 and key['frame']!=0:raise ValueError('镜头关键帧从0帧开始，帧数严格递增')
    previous=key['frame']
   if c['avatar_motion'] not in ('none','enter_right','enter_bottom','exit_left'):raise ValueError('未知的镜头人物移动模式')
   if c['avatar'] not in ('none','player','player_male','player_female','rival') or c['ground'] not in ('none','city','dirt','grass'):raise ValueError('未知的镜头人物或地面')
   if check_refs:
    if maps is None:
     registry=studio.map_registry();maps=set(registry)
     for (t,id),v in overrides.items():
      if t=='maps':
       if studio.studio_record_removal.pending(v):maps.discard(id)
       else:maps.add(id)
    if c['map'] not in maps:raise ValueError('片尾时间线引用不存在的地图：'+c['map'])
    info=overrides.get(('maps',c['map'])) or registry[c['map']]
    if c['x']>=info['width'] or c['y']>=info['height']:raise ValueError('片尾镜头起点越过地图边界：'+c['map'])
  elif kind=='mon':
   validate_sprite(studio,c['sprite'],species,sprites,check_refs)
   integer(c.get('frame',0),-1,63)
   if not c['sprite'].startswith('asset:') and c.get('frame',0)!=0:raise ValueError('帧选择仅适用于自制像素精灵')
   if check_refs:validate_pixel_source(c['sprite'],c.get('frame',0),pixels)
   if c['backdrop'] not in ('ring','ball','black'):raise ValueError('未知的底图')
   layers=c.get('layers',[])
   if not isinstance(layers,list) or len(layers)>8:raise ValueError('特写最多叠放8个图片图层')
   for layer in layers:
    if not isinstance(layer,dict) or set(layer)-{'sprite','x','y','scale','replace','frame'} or {'sprite','x','y','scale','replace'}-set(layer) or type(layer['replace']) is not bool:raise ValueError('图层需要 sprite/x/y/scale/replace')
    validate_sprite(studio,layer['sprite'],species,sprites,check_refs)
    integer(layer.get('frame',0),-1,63)
    if not layer['sprite'].startswith('asset:') and layer.get('frame',0)!=0:raise ValueError('帧选择仅适用于自制像素精灵')
    if check_refs:validate_pixel_source(layer['sprite'],layer.get('frame',0),pixels)
    integer(layer['x'],-128,368);integer(layer['y'],-160,288);integer(layer['scale'],1,400)
   if c.get('ring_mode','scale') not in ('scale','affine'):raise ValueError('未知的圆环缩放模式')
   for k in ('ring_affine_from','ring_affine_to'):integer(c.get(k,256),0,4096)
   cry=c.get('cry_species','none')
   if not isinstance(cry,str) or not cry or check_refs and cry!='none' and cry not in species:raise ValueError('未知的片尾叫声种族：'+str(cry))
   if check_refs and cry!='none' and not has_cry(studio,cry,species[cry],overrides):raise ValueError('此宝可梦缺少已保存的叫声：'+cry)
   integer(c.get('cry_frame',0),0,c['duration']-1)
   integer(c['x'],0,240);integer(c['y'],-160,159);integer(c['ring_y'],0,160)
   for k in ('scale_from','scale_to'):integer(c[k],1,400)
   for k in ('ring_from','ring_to'):integer(c[k],1,1600)
  elif kind=='closing':
   if c['screen'] not in ('copyright','the_end') or type(c['wait']) is not bool:raise ValueError('结束画面需要有效图片与等待开关')
  elif kind=='wait':
   if type(c['button']) is not bool or type(c['clear_text']) is not bool:raise ValueError('等待指令的按键和清字开关需要布尔值')

def read(studio,key):
 identity(key);path,raw,doc,_=studio.table_root('credits-timeline')
 return dict(value=doc,revision=studio.revision(raw),source=str(path.relative_to(studio.ROOT)),choices=choices(studio),resources=dict(cards=[]))

def validate_scopes(studio,overrides):
 if not any(t in ('credits','credits-timeline','maps','species','assets') for t,id in overrides):return
 path=studio.ROOT/'assets/credits_timeline.json'
 if not path.exists() and ('credits-timeline','overview') not in overrides:return
 value=overrides.get(('credits-timeline','overview')) or json.loads(path.read_text())
 changed_maps={id for table,id in overrides if table=='maps'}
 if changed_maps and all(table=='maps' for table,id in overrides) and not any(c.get('map') in changed_maps for c in value.get('commands',[])):return
 if any(t=='assets' for t,i in overrides):validate_pixel_references(studio.ROOT,{i:v for (t,i),v in overrides.items() if t=='assets'},overrides.get(('credits-timeline','overview')))
 validate(studio,value,overrides)

def save(studio,key,value,expected,overrides=None):
 identity(key);validate(studio,value,overrides)
 return studio.write_checked(studio.table_root('credits-timeline')[0],(json.dumps(value,indent=2)+'\n').encode(),expected)
