"""Stable named custom placements above a cave's regenerating source terrain."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,re,struct
import studio_assets
from studio_cave_catalog import FLOORS

def anchors(doc):
 del doc
 return set()

class BytesResource:
 def __init__(self,raw):self.raw=bytes(raw)
 def read_bytes(self):return self.raw

def validate(doc):
 mounts=doc.get('custom_tilesets',[]);cells=doc.get('custom_cells',[])
 if not isinstance(mounts,list) or len(mounts)>16:raise ValueError('洞穴最多挂载16个素材集')
 bundles={}
 for b in mounts:
  studio_assets.validate(b)
  if b['id'] in bundles:raise ValueError('洞穴重复挂载素材集')
  bundles[b['id']]=b
 if not isinstance(cells,list) or len(cells)>16384:raise ValueError('洞穴自制格数超限')
 seen=set()
 for cell in cells:
  if not isinstance(cell,dict) or set(cell)!={'x','y','asset','metatile'}:raise ValueError('洞穴自制格需要 x/y/asset/metatile')
  x,y=cell['x'],cell['y']
  if type(x)is not int or type(y)is not int or not 0<=x<doc['width'] or not 0<=y<doc['height'] or (x,y) in anchors(doc):raise ValueError('自制素材越界或覆盖固定出口／NPC')
  if (x,y) in seen:raise ValueError('洞穴同一格不能重复放置')
  seen.add((x,y))
  if not isinstance(cell['asset'],str) or not isinstance(cell['metatile'],str):raise ValueError('自制格引用需要文本')
  b=bundles.get(cell['asset']);m=next((m for m in b['metatiles'] if m['id']==cell['metatile']),None) if b else None
  if m is None:raise ValueError('自制格引用了未知素材／元瓦片')
  if doc['terrain'][y][x] not in FLOORS or doc.get('props',['-'*doc['width']]*doc['height'])[y][x]!='-':raise ValueError('自制素材只能放在普通洞穴地面，不能覆盖岩壁、水岸或道具')
 return bundles

def protect(doc,events):
 protected={(r['x'],r['y']) for group in ('objects','coord_events','bg_events') for r in events.get(group,[]) if 'x' in r and 'y' in r}
 warps={(r['x'],r['y']) for r in events.get('warps',[]) if 'x' in r and 'y' in r}
 bundles=validate(doc)
 for cell in doc.get('custom_cells',[]):
  point=(cell['x'],cell['y'])
  meta=next(m for m in bundles[cell['asset']]['metatiles'] if m['id']==cell['metatile'])
  # A named door is the visible terrain for its warp, not an object placed on
  # top of the event. Other custom art still cannot conceal an existing event.
  if point in protected or point in warps and meta.get('behavior',0)!=0x69:raise ValueError('洞穴自制素材不能覆盖现有 NPC 或事件；出口格只允许门元瓦片')

def blocks(doc):
 bundles=validate(doc);start=1024-sum(len(b['metatiles']) for b in bundles.values());ids={};at=start
 for b in bundles.values():
  for m in b['metatiles']:ids[b['id'],m['id']]=(at,m);at+=1
 return [(c['x'],c['y'],ids[c['asset'],c['metatile']][0]|(ids[c['asset'],c['metatile']][1].get('collision',0)<<10)|(ids[c['asset'],c['metatile']][1].get('elevation',0)<<12)) for c in doc.get('custom_cells',[])]

def stamp(doc,args):
 if set(args)!={'prefab','x','y'} or not isinstance(args.get('prefab'),str) or ':' not in args['prefab']:raise ValueError('洞穴放置需要已挂载的 asset:prefab 和 x/y')
 asset,name=args['prefab'].split(':',1);bundles=validate(doc);bundle=bundles.get(asset);p=next((p for p in bundle['prefabs'] if p['id']==name),None) if bundle else None
 if p is None:raise ValueError('未知洞穴自制预制件')
 x,y=args['x'],args['y']
 if type(x)is not int or type(y)is not int:raise ValueError('放置坐标需要整数')
 result=copy.deepcopy(doc);cells={(c['x'],c['y']):c for c in result.get('custom_cells',[])}
 for i,id in enumerate(p['cells']):
  if id is not None:cells[x+i%p['width'],y+i//p['width']]=dict(x=x+i%p['width'],y=y+i//p['width'],asset=asset,metatile=id)
 result['custom_cells']=list(cells.values());validate(result);return result

def clear(doc,points):
 result=copy.deepcopy(doc);points={tuple(p) for p in points};result['custom_cells']=[c for c in result.get('custom_cells',[]) if (c['x'],c['y']) not in points];return result

def compile(info,doc):
 import studio_map_palettes
 info=studio_map_palettes.info(info,{'palette_overrides':doc.get('palette_overrides',{})})
 mounted=studio_assets.compile_mounts(info,[],doc.get('custom_tilesets',[]));mounted['graphics']=studio_map_palettes.graphics(info,mounted['graphics']);native=640+len(info['metatiles_secondary'].read_bytes())//16
 metas=[dict(entries=[0]*8,attributes=0)]*(mounted['start']-native)+mounted['metatiles'] if doc.get('custom_tilesets') else []
 return dict(graphics=mounted['graphics'],metatiles=metas,source_overlays=[dict(x=x,y=y,block=b) for x,y,b in blocks(doc)],custom_start=mounted['start'],custom_packs=mounted['packs'])

def ts_info(ts):
 return dict(primary_tileset='gTileset_General',secondary_tileset='gTileset_StudioCave',tiles=BytesResource(ts.tiles),palettes=BytesResource(ts.pal),metatiles_primary=BytesResource(ts.primary),attributes_primary=BytesResource(ts.attributes),metatiles_secondary=BytesResource(b''.join(struct.pack('<8H',*row) for row in ts.extra)),attributes_secondary=BytesResource(b''.join(struct.pack('<I',a) for a in ts.attrs)))

def render(ts,doc,image):
 if not doc.get('custom_tilesets')and not doc.get('palette_overrides'):return image,None
 compiled=compile(ts_info(ts),doc)
 ts.tiles.extend(bytes(i for row in compiled['graphics']['tiles'] for i in row))
 for p in compiled['graphics']['palettes']:ts.pal[p['bank']*64:(p['bank']+1)*64]=bytes(i for c in p['colors'] for i in c)
 ts.extra.extend(m['entries'] for m in compiled['metatiles']);ts.attrs.extend(m['attributes'] for m in compiled['metatiles'])
 import studio_cave_model as model
 for c in compiled['source_overlays']:
  tile=model.render_metatiles(ts,[[c['block']&1023]]);image.paste(tile,(c['x']*16,c['y']*16))
 return image,compiled

def export_layer(studio,doc,info,pending,layer):
 # Compile against the final source-generated bytes, before committing any file.
 effective={k:(BytesResource(pending[v]) if v in pending else v) for k,v in info.items() if k in ('tiles','palettes','metatiles_primary','metatiles_secondary','attributes_primary','attributes_secondary','primary_tileset','secondary_tileset')}
 compiled=compile(effective,doc)
 result={k:v for k,v in (layer or {}).items() if k not in ('graphics','metatiles','source_overlays','custom_start','custom_packs')}
 result.update(source_project=doc['id'],**{k:compiled[k] for k in ('graphics','metatiles','source_overlays')});return result
