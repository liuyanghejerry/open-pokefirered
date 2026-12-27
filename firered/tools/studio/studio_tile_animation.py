"""Custom 8x8 map tile frames, clock settings and precise indexed edits."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import studio_assets

def validate_tile(tile):
 if 'frames' not in tile:
  if 'period' in tile or 'phase' in tile:raise ValueError('静态 tile 不能带动画时序')
  return
 frames=tile['frames']
 if not isinstance(frames,list) or not 2<=len(frames)<=64:raise ValueError('地图 tile 动画需要 2–64 帧')
 for frame in frames:studio_assets.pixels(frame,64)
 period=tile.get('period',8);phase=tile.get('phase',0)
 studio_assets.integer(period,1,3600);studio_assets.integer(phase,0,period-1)
 if period*len(frames)>65535:raise ValueError('地图 tile 动画完整周期最多 65535 游戏帧')

def configure(bundle,args):
 if set(args)-{'tile','enabled','frames','period','phase','frame'} or not isinstance(args.get('tile'),str):raise ValueError('需要 tile 及合法动画配置')
 tile=next((t for t in bundle['tiles'] if t['id']==args['tile']),None)
 if tile is None:raise ValueError('未知 tile')
 enabled=args.get('enabled',True)
 if type(enabled)is not bool:raise ValueError('enabled 需要布尔值')
 if not enabled:
  if set(args)-{'tile','enabled','frame'}:raise ValueError('停用动画仅指定 frame')
  frames=tile.get('frames',[tile['pixels']]);frame=args.get('frame',0);studio_assets.integer(frame,0,len(frames)-1);tile['pixels']=list(frames[frame])
  for field in ('frames','period','phase'):tile.pop(field,None)
 else:
  if 'frame' in args:raise ValueError('启用动画不使用 frame')
  count=args.get('frames',len(tile.get('frames',[])) or 2);studio_assets.integer(count,2,64)
  if 'frames' in tile and len(tile['frames'])!=count:raise ValueError('已有动画请通过像素编辑器增删帧，避免覆盖手改')
  tile.setdefault('frames',[list(tile['pixels']) for _ in range(count)]);tile['period']=args.get('period',tile.get('period',8));tile['phase']=args.get('phase',tile.get('phase',0))
  validate_tile(tile);tile['pixels']=list(tile['frames'][0])
 studio_assets.validate(bundle)

def paint(bundle,args):
 if 'tile' not in args or set(args)-{'tile','frame','color','points','rect'}:raise ValueError('需要 tile、frame、color 及 points 或 rect')
 tile=next((t for t in bundle['tiles'] if t['id']==args['tile']),None)
 if tile is None:raise ValueError('未知 tile')
 import studio_tileset_animation_art
 proxy=dict(sprites=[dict(id=tile['id'],width=8,height=8,frames=copy.deepcopy(tile.get('frames',[tile['pixels']])))])
 # Reuse the strict coordinate/type checks; validate the real bundle afterwards.
 sprite_args={k:v for k,v in args.items() if k!='tile'};sprite_args['sprite']=tile['id']
 studio_tileset_animation_art.paint_sprite(proxy,sprite_args,validate=False)
 frames=proxy['sprites'][0]['frames'];tile['pixels']=list(frames[0])
 if 'frames' in tile:tile['frames']=frames
 studio_assets.validate(bundle)
