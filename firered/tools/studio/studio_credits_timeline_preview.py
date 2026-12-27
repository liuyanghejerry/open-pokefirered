"""Read-only timeline compositor used by the editor and runtime pixel checks."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,hashlib,json,struct
import studio_species_art,studio_resources
from PIL import Image
import studio_credits_scenes as scenes
import studio_credits_timeline as timeline

class Resources:
 """One immutable composition batch; callers discard it after content changes."""
 def __init__(self,studio,context=None):
  from studio_draft_links import DraftLinks
  from studio_resource_view import ResourceView
  import studio_animation_preview
  self.context=copy.deepcopy(context or {});self.links=DraftLinks(studio,self.context);self.overrides={k:d['value'] for k,d in self.links.local.items()};self.view=ResourceView(studio.ROOT,self.overrides,self.links.check_resource)
  snapshot=studio_animation_preview.resources(studio,self.context,[]);self.packs=snapshot['library']['tilesets'];self.maps={}
  base=studio.studio_credits.read(studio,'overview')['value'];draft=self.overrides.get(('credits','overview'),base);self.links.check_resource('credits','overview');self.pages=studio.studio_credits.normalize(studio.ROOT,draft,base)['pages']
  self.links.check_resource('credits-scenes','overview');self.legacy=copy.deepcopy(self.overrides.get(('credits-scenes','overview'),studio.studio_credits_scenes.read(studio,'overview')['value']));scenes.validate(studio.ROOT,self.legacy)
  self.species=timeline.species_rows(studio,self.overrides);self.view.bundles();self.species_art={k:v for k,v in studio_species_art.sprites(studio.ROOT,self.packs).items() if k in self.view.targets};self.fronts=json.loads((studio.ROOT/'assets/battle_fronts.json').read_text());self.front_cache={};self.pixel_sprites=timeline.pixel_sprites(studio.ROOT,{k:v for (t,k),v in self.overrides.items() if t=='assets'});self.pixel_cache={}
 def front(self,studio,name):
  if name not in self.front_cache:
   self.links.check_resource('species',name);row=self.species[name];binding=row.get('front_sprite');bound=self.view.art('species',binding) if binding else None
   if binding and (not bound or bound['size']!=64):raise ValueError('片尾宝可梦图片绑定缺少兼容素材：'+name)
   if bound:image=Image.frombytes('RGBA',(64,64),bound['frames'][0])
   elif name=='UNOWN':image=Image.frombytes('RGBA',(64,64),(studio.ROOT/'assets/unown_fronts.bin').read_bytes()[:16384])
   else:
    offset=self.fronts.get((row.get('template_species') or name).lower())
    if offset is None:raise ValueError('此宝可梦缺少正面图：'+name)
    with (studio.ROOT/'assets/battle_fronts.bin').open('rb') as f:f.seek(offset);raw=f.read(16384)
    image=Image.frombytes('RGBA',(64,64),raw)
   self.front_cache[name]=image
  return self.front_cache[name]
 def pixel(self,name,selected,tick):
  v=self.pixel_sprites[name];sprite=v['sprite'];index=tick*sprite.get('fps',6)//60%len(sprite['frames']) if selected==-1 else selected;key=(name,index)
  if key not in self.pixel_cache:
   colors=[bytes.fromhex(c[1:])+bytes([0 if i==0 else 255]) for i,c in enumerate(v['bundle']['palette'])]
   raw=b''.join(colors[i] for i in sprite['frames'][index]);self.pixel_cache[key]=Image.frombytes('RGBA',(sprite['width'],sprite['height']),raw)
  return self.pixel_cache[key]
 def map(self,studio,name):
  import studio_content_tools as content
  pending=self.links.pending('maps',name)
  if pending:
   if not isinstance(pending['value'],dict):raise ValueError('片尾地图草稿需要对象')
   current=content.read_target('maps',name)
   if current['revision']!=pending['revision']:raise FileExistsError('片尾地图草稿源版本已变化：'+name)
   if self.links.removed(pending['value']):raise ValueError('片尾地图已在草稿中删除：'+name)
  existing=self.maps.get(name)
  source=(pending['value'].get('template_map') if pending and pending['revision']=='new' else name)
  info=studio.map_info(source)
  fields=('map','border','tiles','palettes','metatiles_primary','metatiles_secondary','attributes_primary','attributes_secondary')
  signature=tuple(hashlib.sha256(info[k].read_bytes()).digest() for k in fields)
  if existing is None or signature!=existing[3]:
   layout=copy.deepcopy(pending['value'] if pending else studio.studio_layouts.effective(studio.ROOT,name,info));tileset=studio.studio_tilesets.info(studio,info,layout)
   if pending and layout.get('tileset_revision') and not layout.get('source_document') and layout['tileset_revision']!=studio.studio_layouts.signature(tileset):raise FileExistsError('片尾地图素材源版本已变化：'+name)
   atlas,valid=studio.atlas(tileset,layout.get('extra',[]),mounts=layout.get('custom_tilesets',[]));valid=set(valid)
   w,h=layout.get('width'),layout.get('height');blocks=layout.get('blocks')
   if any(type(n)is not int or not 1<=n<=255 for n in (w,h)) or w*h>16384 or not isinstance(blocks,list) or len(blocks)!=w*h or any(type(n)is not int or not 0<=n<=65535 or n&1023 not in valid for n in blocks):raise ValueError('片尾地图草稿尺寸或图块无效')
   studio.studio_layouts.validate_border(layout.get('border_pattern'),valid)
   fill=layout.get('border_fill')
   if fill is not None and (type(fill)is not int or not 0<=fill<=65535 or fill&1023 not in valid):raise ValueError('片尾地图边框图块无效')
   if pending and layout.get('source_document') is not None:
    import studio_cave_model as model,base64,io
    doc=layout['source_document']
    if not isinstance(doc,dict) or doc.get('id') not in {'cave:'+name,name}:raise ValueError('片尾洞穴源图层与地图不匹配')
    rendered=model.preview(doc);layout=model.source_layout(layout,doc);layout['_raster']=Image.open(io.BytesIO(base64.b64decode(rendered['image'].split(',',1)[1]))).convert('RGBA')
    if rendered.get('border_image'):layout['_raster_border']=Image.open(io.BytesIO(base64.b64decode(rendered['border_image'].split(',',1)[1]))).convert('RGBA')
   if len(self.maps)>=16:self.maps.pop(next(iter(self.maps)))
   self.maps[name]=(layout,info,atlas,signature)
  return self.maps[name][:3]

_CACHE={}
def cached_resources(studio):
 root=studio.ROOT
 paths=[root/'assets/credits.json',root/'assets/pokedex.json',root/'assets/battle_fronts.json',root/'assets/maps/index.json',*sorted((root/'assets/editor').glob('*.json'))]
 signature=tuple((str(p),hashlib.sha256(p.read_bytes()).digest() if p.exists() else None) for p in paths)
 key=str(root);existing=_CACHE.get(key)
 if existing is None or existing[0]!=signature:
  if len(_CACHE)>=4:_CACHE.pop(next(iter(_CACHE)))
  _CACHE[key]=(signature,Resources(studio))
 return _CACHE[key][1]


def stage_state(value,index,tick):
 timeline.integer(index,0,len(value['commands'])-1);timeline.integer(tick,0,36000)
 shot=None;prior=None;clock=0
 for i,c in enumerate(value['commands'][:index+1]):
  if c['kind']=='map':shot=dict(command=c,elapsed=0)
  if c['kind']=='wait' and c['clear_text']:prior=None
  if i==index:return shot,prior,clock+tick
  elapsed=c['duration']
  if c['kind'] in ('map','staff','wait') and shot:shot['elapsed']+=elapsed
  if c['kind']!='wait':prior=(c,max(0,elapsed-1))
  clock+=elapsed

def interpolate(a,b,t,duration):
 # Rust integer division truncates toward zero for negative deltas.
 if duration<=1:return b
 delta=(b-a)*min(t,duration-1);return a+(abs(delta)//(duration-1))*(1 if delta>=0 else -1)

def camera(command,elapsed):
 keys=command.get('camera',[])
 if not keys:return command['x']*16+8+command['dx']*elapsed,command['y']*16+8+command['dy']*elapsed,100
 for left,right in zip(keys,keys[1:]):
  if elapsed<=right['frame']:
   tick=max(0,elapsed-left['frame']);duration=right['frame']-left['frame']+1
   return tuple(interpolate(left[k],right[k],tick,duration) for k in ('cx','cy','zoom'))
 return tuple(keys[-1][k] for k in ('cx','cy','zoom'))

def scaled(canvas,image,cx,y,scale):
 w=max(1,image.width*scale//100);h=max(1,image.height*scale//100)
 # Exact integer pixel-center sampling, shared with the native renderer.
 # Pillow's float resize can select the adjacent texel at exact half boundaries.
 x=cx-w//2;source=image.load();target=canvas.load()
 for dy in range(max(0,y),min(canvas.height,y+h)):
  sy=min(image.height-1,(2*(dy-y)+1)*image.height//(2*h))
  for dx in range(max(0,x),min(canvas.width,x+w)):
   sx=min(image.width-1,(2*(dx-x)+1)*image.width//(2*w));pixel=source[sx,sy]
   if pixel[3]:target[dx,dy]=(*pixel[:3],255)

def affine(canvas,image,cx,cy,coefficient):
 source=image.load();target=canvas.load()
 for y in range(canvas.height):
  sy=(image.height//2*256+(y-cy)*coefficient)//256
  if not 0<=sy<image.height:continue
  for x in range(canvas.width):
   sx=(image.width//2*256+(x-cx)*coefficient)//256
   if 0<=sx<image.width and source[sx,sy][3]:target[x,y]=(*source[sx,sy][:3],255)

def staff(studio,image,page,y=24,line_height=16):
 cmap=json.loads((studio.ROOT/'assets/font/charmap.json').read_text());widths=(studio.ROOT/'assets/font/latin_widths.bin').read_bytes();glyphs=(studio.ROOT/'assets/font/latin_normal.bin').read_bytes()
 for text in (page['title'],page['names']):
  for row,line in enumerate(text.split('\n')[:7]):
   line=studio.studio_credits.CLEAR_TO.sub('',line);codes=studio.studio_credits.codes(line,cmap);x=(240-sum(widths[c]+1 for c in codes))//2
   for code in codes:
    for gy in range(16):
     for gx in range(16):
      shade=(glyphs[code*64+gy*4+gx//4]>>((3-gx%4)*2))&3
      if shade in (1,2) and 0<=x+gx<240 and 0<=y+row*line_height+gy<160:
       ink=248 if shade==1 else 88;image.putpixel((x+gx,y+row*line_height+gy),(ink,ink,ink,255))
    x+=widths[code]+1

def frame(studio,value,index,tick,female=False,resources=None,check=True):
 if check:timeline.validate(studio,value,resources.overrides if resources and hasattr(resources,'overrides') else None)
 if type(female) is not bool:raise ValueError('主角预览性别需要布尔值')
 shot,prior,clock=stage_state(value,index,tick);current=value['commands'][index]
 if shot and current['kind'] in ('map','staff','wait'):shot['elapsed']+=tick
 resources=resources or Resources(studio);packs=resources.packs;art=lambda slot:scenes.art_image(studio,slot,packs)
 pages=resources.pages;by_id={p['id']:p for p in pages}
 def map_frame(image):
  if not shot:return
  c=shot['command'];layout,info,atlas=resources.map(studio,c['map'])
  border=layout.get('border_pattern')
  if not border:
   if layout.get('border_fill') is not None:border=dict(width=1,height=1,blocks=[layout['border_fill']])
   else:
    raw=info['border'].read_bytes();border=dict(width=info['border_width'],height=info['border_height'],blocks=list(struct.unpack('<'+'H'*(len(raw)//2),raw)))
  elapsed=min(shot['elapsed'],c['pan_frames']);cx,cy,zoom=camera(c,elapsed)
  right=cx+119*100//zoom;bottom=cy+79*100//zoom
  # Floor division for negative world samples agrees with the engine's div_euclid.
  left=cx+(-120*100)//zoom;top=cy+(-80*100)//zoom
  plane=Image.new('RGBA',(right-left+1,bottom-top+1),(0,0,0,255))
  for my in range(top//16,bottom//16+1):
   for mx in range(left//16,right//16+1):
    block=layout['blocks'][my*layout['width']+mx] if 0<=mx<layout['width'] and 0<=my<layout['height'] else border['blocks'][my%border['height']*border['width']+mx%border['width']]
    raster=layout.get('_raster');raster_border=layout.get('_raster_border')
    if raster is not None and 0<=mx<layout['width'] and 0<=my<layout['height']:tile_image=raster.crop((mx*16,my*16,mx*16+16,my*16+16))
    elif raster_border is not None:
     bx=mx%(raster_border.width//16)*16;by=my%(raster_border.height//16)*16;tile_image=raster_border.crop((bx,by,bx+16,by+16))
    else:
     tile=block&1023;tile_image=atlas.crop((tile%16*16,tile//16*16,tile%16*16+16,tile//16*16+16))
    plane.alpha_composite(tile_image,(mx*16-left,my*16-top))
  source=plane.load();target=image.load();columns=[cx+(x-120)*100//zoom-left for x in range(240)]
  for y in range(160):
   row=cy+(y-80)*100//zoom-top
   for x,column in enumerate(columns):target[x,y]=source[column,row]
  x,y=c['avatar_x'],c['avatar_y'];elapsed=shot['elapsed']
  if c['avatar_motion']=='enter_right':x+=max(0,64-elapsed)
  elif c['avatar_motion']=='enter_bottom':y+=max(0,80-elapsed//2)
  elif c['avatar_motion']=='exit_left':x-=min(elapsed,1000)
  if c['ground']!='none':
   g=art('credits_ground_'+c['ground']);pose=clock*c['ground_speed']//8%8;image.alpha_composite(g.crop((0,pose*32,64,(pose+1)*32)),(x-32,y+22))
  name=('player_female' if female else 'player_male') if c['avatar']=='player' else c['avatar']
  if name!='none':
   sprite=art('credits_scene_'+name);pose=clock//8%6;image.alpha_composite(sprite.crop((0,pose*64,64,(pose+1)*64)),(x-32,y-32))
 def visual(c,t):
  image=Image.new('RGBA',(240,160),(0,0,0,255));kind=c['kind']
  if kind in ('map','staff'):
   map_frame(image)
   if kind=='staff':staff(studio,image,by_id[c['page']])
  elif kind=='mon':
   ring=interpolate(c['ring_from'],c['ring_to'],t,c['duration'])
   if c['backdrop']=='ring':
    circle=scenes.circle_image(studio,packs)
    if c.get('ring_mode','scale')=='affine':affine(image,circle,c['x'],c['ring_y'],interpolate(c.get('ring_affine_from',256),c.get('ring_affine_to',256),t,c['duration']))
    else:scaled(image,circle,c['x'],c['ring_y']-(circle.height*ring//100)//2,ring)
   elif c['backdrop']=='ball':
    ball=art('credits_scene_pokeball');image.alpha_composite(ball,(120-ball.width//2,80-ball.height//2))
   background=image.copy()
   def draw_art(name,x,y,scale,replace=False,selected=0):
    if name=='none':return
    sprite=resources.pixel(name,selected,t) if name.startswith('asset:') else resources.front(studio,name[8:]) if name.startswith('species:') else scenes.circle_image(studio,packs) if name=='white_circle' else art('credits_scene_'+name)
    if name in ('player_male','player_female','rival'):
     pose=t//8%6;sprite=sprite.crop((0,pose*64,64,(pose+1)*64))
    if replace:
     w=max(1,sprite.width*scale//100);h=max(1,sprite.height*scale//100);left=x-w//2;box=(max(0,left),max(0,y),min(240,left+w),min(160,y+h))
     if box[0]<box[2] and box[1]<box[3]:image.paste(background.crop(box),box[:2])
    scaled(image,sprite,x,y,scale)
   draw_art(c['sprite'],c['x'],c['y'],interpolate(c['scale_from'],c['scale_to'],t,c['duration']),selected=c.get('frame',0))
   for layer in c.get('layers',[]):draw_art(layer['sprite'],layer['x'],layer['y'],layer['scale'],layer['replace'],layer.get('frame',0))
  elif kind=='closing':image=art('credits_'+('copyright' if c['screen']=='copyright' else 'the_end')).copy()
  elif kind=='legacy':
   page=next(i for i,p in enumerate(pages) if p['id']==c['page']);legacy=resources.legacy;image=scenes.frame(studio,legacy,page,clock,packs=resources.packs);staff(studio,image,by_id[c['page']],10,20)
  dark=0
  if c['fade_in'] and t<c['fade_in']:dark=(c['fade_in']-t)*16//c['fade_in']
  if c['fade_out'] and t>=c['duration']-c['fade_out']:dark=max(dark,(t+1-(c['duration']-c['fade_out']))*16//c['fade_out'])
  if dark:
   factor=16-min(16,max(0,dark));data=bytearray(image.tobytes())
   for i in range(0,len(data),4):
    for k in range(3):data[i+k]=data[i+k]*factor//16
   image=Image.frombytes('RGBA',(240,160),bytes(data))
  return image
 if current['kind']=='wait':
  if not current['clear_text'] and prior:return visual(*prior)
  image=Image.new('RGBA',(240,160),(0,0,0,255));map_frame(image);return image
 return visual(current,tick)

def preview(studio,value,index=0,tick=0,female=False,context=None):
 if context is not None and not isinstance(context,dict):raise ValueError('片尾预览上下文需要对象')
 if context and context.get('table')=='credits-timeline' and (context.get('id')!='overview' or context.get('value')!=value):raise ValueError('片尾预览与当前时间线草稿不一致')
 resources=Resources(studio,context) if context else cached_resources(studio);timeline.validate(studio,value,resources.overrides)
 import studio_animation_preview
 names={a['sprite'][8:] for c in value['commands'] if c['kind']=='mon' for a in [c,*c.get('layers',[])] if a['sprite'].startswith('species:')}
 if names:studio_animation_preview.resources(studio,resources.context,names)
 image=frame(studio,value,index,tick,female,resources=resources,check=False);c=value['commands'][index];name=c.get('cry_species','none');sounds=[]
 if c['kind']=='mon' and name!='none' and not resources.links.pending('audio',resources.species[name].get('cry') or name):sounds=studio_resources.record_resources(studio.ROOT,'species',name,resources.species[name])['sounds']
 return dict(image=studio.png(image),sounds=sounds,width=240,height=160,scope='Current timeline and draft-aware map, page and pixel resources. Static maps without NPC/scripts; position assumes previous commands use configured durations.')
