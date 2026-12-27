"""Native map-animation index frames, editable without changing map palettes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
from pathlib import Path
import studio_assets
ROOT=Path(__file__).resolve().parents[2]
def slots(root=ROOT):
 d=json.loads((root/'assets/tileset_anims.json').read_text());return {ts+'/'+a['name']:dict(a,tileset=ts,cycle=t['cycle']) for ts,t in d['tilesets'].items() for a in t['anims']}
SLOTS=slots()
def shape(spec):
 n=spec['tiles'];cols=min((x for x in range(1,min(n,8)+1) if n%x==0),key=lambda x:(abs(x-n//x),-x));return cols*8,n//cols*8,spec['frames']
def catalog():return {key:dict(width=shape(v)[0],height=shape(v)[1],frames=v['frames'],period=v['period'],phase=v['phase'],tiles=v['tiles']) for key,v in SLOTS.items()}
def create(studio,id,args):
 if set(args)-{'slot','name'} or args.get('slot') not in SLOTS:raise ValueError('需要有效的地图动画 slot，可选 name')
 slot=args['slot'];spec=SLOTS[slot];w,h,count=shape(spec);raw=(studio.ROOT/'assets/tileset_anims.bin').read_bytes();frames=[]
 for f in range(count):
  start=spec['blob_offset']+f*spec['frame_bytes'];data=raw[start:start+spec['frame_bytes']]
  if len(data)!=spec['tiles']*64 or any(i>15 for i in data):raise ValueError('原生动画像素数据无效')
  frames.append([data[((y//8)*(w//8)+x//8)*64+(y%8)*8+x%8] for y in range(h) for x in range(w)])
 # A representative map palette is for viewing only. Runtime index bytes are
 # shared across maps and retain each metatile's own palette selection.
 key=lambda value:value.removeprefix('gTileset_').replace('_','').lower()
 info=next((v for v in studio.map_registry().values() if spec['tileset'] in (key(v.get('primary_tileset','')),key(v.get('secondary_tileset','')))),None)
 if info is None:raise ValueError('没有使用此原生动画的地图')
 import struct,collections
 banks=collections.Counter(e>>12 for field in ('metatiles_primary','metatiles_secondary') for (e,) in struct.iter_unpack('<H',info[field].read_bytes()) if spec['tile_offset']<=(e&1023)<spec['tile_offset']+spec['tiles']);bank=banks.most_common(1)[0][0] if banks else 0
 palette_raw=info['palettes'].read_bytes()[bank*64:(bank+1)*64];palette=['#'+palette_raw[i:i+3].hex() for i in range(0,64,4)]
 return studio_assets.validate(dict(version=1,id=id,name=args.get('name','地图动画 · '+slot),palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='animation',name=slot,width=w,height=h,frames=frames,fps=max(1,min(30,round(60/spec['period']))))],source_resource=dict(kind='tileset-animation',slot=slot,palette_bank=bank)))
def validate_bindings(bundle):
 bindings=bundle.get('tileset_animations',{})
 if not isinstance(bindings,dict):raise ValueError('地图动画绑定需要对象')
 sprites={s['id']:s for s in bundle.get('sprites',[])}
 for slot,key in bindings.items():
  if slot not in SLOTS or not isinstance(key,str) or key not in sprites:raise ValueError('未知地图动画或精灵')
  s=sprites[key]
  if (s['width'],s['height'],len(s['frames']))!=shape(SLOTS[slot]):raise ValueError('地图动画 '+slot+' 需保持原图尺寸与帧数；请先解除绑定')
def validate_library(root,overrides):
 bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
 for id,b in overrides.items():
  if b.get('_studio_delete'):bundles.pop(id,None)
  else:bundles[id]=b
 owners={}
 for b in bundles.values():
  validate_bindings(b)
  for slot in b.get('tileset_animations',{}):
   if slot in owners:raise ValueError('地图动画重复绑定：'+slot)
   owners[slot]=b['id']
def paint_sprite(bundle,args,*,validate=True):
 if set(args)-{'sprite','frame','color','points','rect'} or not {'sprite','frame','color'}<=set(args) or ('points' in args)==('rect' in args):raise ValueError('需要 sprite、frame、color 和 points 或 rect')
 s=next((s for s in bundle['sprites'] if s['id']==args['sprite']),None)
 if s is None:raise ValueError('未知精灵')
 studio_assets.integer(args['frame'],0,len(s['frames'])-1);studio_assets.integer(args['color'],0,15)
 if 'rect' in args:
  r=args['rect']
  if not isinstance(r,list) or len(r)!=4 or any(type(i)is not int for i in r) or not 0<=r[0]<=r[2]<s['width'] or not 0<=r[1]<=r[3]<s['height']:raise ValueError('像素矩形超出精灵范围')
  points=[[x,y] for y in range(r[1],r[3]+1) for x in range(r[0],r[2]+1)]
 else:points=args['points']
 if not isinstance(points,list) or not 1<=len(points)<=16384 or any(not isinstance(p,list) or len(p)!=2 or any(type(i)is not int for i in p) or not 0<=p[0]<s['width'] or not 0<=p[1]<s['height'] for p in points):raise ValueError('像素坐标超出精灵范围')
 for x,y in points:s['frames'][args['frame']][y*s['width']+x]=args['color']
 if validate:studio_assets.validate(bundle)
