"""Indexed UI tile banks retain native tile numbering and palette-bank semantics."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import studio_assets
SLOTS={'party':('party_menu',64,11),'summary':('summary',512,7),'learn_move':('learn_move',32,1),'learn_move_sprites':('learn_move',12,1),'menu_info':('menu_info',256,2)}
SLOTS['hatch_trade']=('hatch',160,4)
SLOTS['ferry_water']=('seagallop',48,1)
FIELD_STREAKS={'field_streaks_outdoors':('field_move_streaks',16),'field_streaks_indoors':('field_move_streaks_indoors',4)}
SLOTS.update({slot:('field_effects',count,1) for slot,(_,count) in FIELD_STREAKS.items()})
PREVIEW_PALETTES={'hatch_trade':3}
COLOR_SLOTS={'battle_healthbox_colors':('palette.bin',1),'battle_message_colors':('textbox_pal.bin',2)}
SLOTS.update({slot:('battle_interface',1,banks) for slot,(_,banks) in COLOR_SLOTS.items()})
CARD_SLOTS={f'trainer_card_{i}':i for i in range(5)}
SLOTS.update({slot:('trainer_card',224,6) for slot in CARD_SLOTS})
LAYOUTS={'party':{'bg_map':1024},'summary':{'page_info_map':640,'page_skills_map':640,'page_moves_map':1024,'page_moves_info_map':640}}
LAYOUTS.update({slot:{} for slot in COLOR_SLOTS})
LAYOUTS.update({'learn_move':{'bg_map':1024},'learn_move_sprites':{},'menu_info':{}})
LAYOUTS.update({slot:{'front':600,'bg':600} for slot in CARD_SLOTS})
def layout_width(slot):return 64 if slot=='hatch_trade' else 30 if slot in CARD_SLOTS else 32
LAYOUTS['hatch_trade']={'shadow':2048}
LAYOUTS['ferry_water']={'wb_tilemap':1024,'eb_tilemap':1024}
LAYOUTS.update({slot:{'banner':320} for slot in FIELD_STREAKS})
def native_layout(studio,slot,name):
 if slot in FIELD_STREAKS:
  data=(studio.ROOT/'assets/field_effects'/(FIELD_STREAKS[slot][0]+'_map.bin')).read_bytes()
  return [int.from_bytes(data[i:i+2],'little') for i in range(0,len(data),2)]
 if slot=='ferry_water':
  data=(studio.ROOT/'assets/seagallop'/(name+'.bin')).read_bytes()
  # Native palette bank 4 contains the one water palette; map it to editable bank 0.
  return [int.from_bytes(data[i:i+2],'little')&0x0fff for i in range(0,len(data),2)]
 if slot=='hatch_trade':
  data=(studio.ROOT/'assets/hatch/trade_map.bin').read_bytes()
  return [int.from_bytes(data[((x//32)*1024+y*32+x%32)*2:((x//32)*1024+y*32+x%32)*2+2],'little') for y in range(32) for x in range(64)]
 data=(studio.ROOT/'assets'/SLOTS[slot][0]/(name+'.bin')).read_bytes()
 return [int.from_bytes(data[i:i+2],'little') for i in range(0,len(data),2)]
def native_bank(studio,slot):
 directory,_,_=SLOTS[slot];root=studio.ROOT/'assets'/directory
 if slot in FIELD_STREAKS:
  name=FIELD_STREAKS[slot][0];packed=(root/(name+'.bin')).read_bytes();colors=(root/(name+'.pal')).read_bytes()
  return bytes(n for byte in packed for n in (byte>>4,byte&15)),b''.join(colors[i:i+3]+b'\xff' for i in range(0,len(colors),3))
 if slot=='ferry_water':return (root/'water.bin').read_bytes(),(root/'water_pal.bin').read_bytes()
 if slot=='hatch_trade':return (root/'trade_tiles.bin').read_bytes(),(studio.ROOT/'assets/battle_interface/textbox_pal.bin').read_bytes()[:64]+(root/'trade_pal.bin').read_bytes()
 if slot in COLOR_SLOTS:
  # A color reference tile, not a native game tile; only its palettes are read.
  return bytes(i%16 for i in range(64)),(root/COLOR_SLOTS[slot][0]).read_bytes()
 if slot=='learn_move_sprites':return (root/'sprite_tiles.bin').read_bytes(),(root/'sprite_pal.bin').read_bytes()
 if slot=='menu_info':return (root/'tiles.bin').read_bytes(),(root/'pal1.bin').read_bytes()+(root/'pal2.bin').read_bytes()
 if slot in CARD_SLOTS:
  packed=(root/'tiles.bin').read_bytes()+(root/'badges.bin').read_bytes()
  raw=bytes(n for b in packed for n in (b>>4,b&15))
  palettes=(root/'cards_pal.bin').read_bytes();offset=CARD_SLOTS[slot]*144
  rgb=palettes[offset:offset+144]+(root/'badges_pal.bin').read_bytes()+(root/'star_pal.bin').read_bytes()+palettes[720:768]
  return raw,b''.join(rgb[i:i+3]+b'\xff' for i in range(0,len(rgb),3))
 return (root/'bg_tiles.bin').read_bytes(),(root/'bg_pal.bin').read_bytes()

def create(studio,id,args):
 slot=args.get('slot')
 if not isinstance(slot,str) or slot not in SLOTS:raise ValueError('未知界面图块组')
 directory,count,banks=SLOTS[slot]
 raw,colors=native_bank(studio,slot)
 if len(raw)!=count*64 or len(colors)!=banks*64 or any(c>15 for c in raw):raise ValueError('原生界面图块格式错误')
 palettes=[['#'+colors[(bank*16+i)*4:(bank*16+i)*4+3].hex() for i in range(16)] for bank in range(banks)]
 names=LAYOUTS[slot]
 layouts={}
 for name in names:
  layouts[name]=native_layout(studio,slot,name)
 tiles=[dict(id=f'tile_{i}',name=f'原生图块 {i}',pixels=list(raw[i*64:(i+1)*64]),palette_index=PREVIEW_PALETTES.get(slot,0)) for i in range(count)]
 return studio_assets.validate(dict(version=1,id=id,name=args.get('name','界面图块 · '+slot),palette=palettes[0],extra_palettes=palettes[1:],tiles=tiles,metatiles=[],prefabs=[],sprites=[],source_resource=dict(ui_tiles=slot,tile_order=[t['id'] for t in tiles],ui_layouts=layouts)))
def validate_bindings(bundle):
 bindings=bundle.get('ui_tile_banks',{})
 if not isinstance(bindings,dict):raise ValueError('界面图块绑定需要对象')
 tiles={t['id'] for t in bundle.get('tiles',[])}
 for slot,ids in bindings.items():
  if slot not in SLOTS:raise ValueError('未知界面图块组')
  _,count,banks=SLOTS[slot]
  if not isinstance(ids,list) or len(ids)!=count or any(not isinstance(i,str) or i not in tiles for i in ids) or len(set(ids))!=len(ids):raise ValueError('界面图块需要完整且不重复的原生编号列表')
  if 1+len(bundle.get('extra_palettes',[]))!=banks:raise ValueError('界面图块调色板数量不符')
 layouts=bundle.get('ui_tilemaps',{})
 if not isinstance(layouts,dict):raise ValueError('界面布局需要对象')
 for slot,maps in layouts.items():
  if slot not in SLOTS or not isinstance(maps,dict):raise ValueError('未知界面布局组')
  _,count,banks=SLOTS[slot]
  for name,entries in maps.items():
   if name not in LAYOUTS[slot] or not isinstance(entries,list) or len(entries)!=LAYOUTS[slot][name]:raise ValueError('界面布局名称或尺寸错误')
   if any(type(e) is not int or not 0<=e<=65535 or (e&1023)>=count or (e>>12)>=banks for e in entries):raise ValueError('界面布局含无效图块或调色板编号')
def paint(studio,bundle,args):
 if set(args)-{'slot','layout','x','y','width','height','entries','restore'}:raise ValueError('未知布局参数')
 slot=args.get('slot');name=args.get('layout')
 if not isinstance(slot,str) or slot not in SLOTS or not isinstance(name,str) or name not in LAYOUTS[slot]:raise ValueError('未知界面布局')
 result=copy.deepcopy(bundle)
 if args.get('restore') is True:
  if set(args)!={'slot','layout','restore'}:raise ValueError('恢复布局只需要 slot/layout/restore')
  result.setdefault('ui_tilemaps',{}).setdefault(slot,{}).pop(name,None)
  return result
 if 'restore' in args:raise ValueError('restore 仅支持 true')
 stride=layout_width(slot)
 x,y,w,h=[args.get(k) for k in ('x','y','width','height')]
 if any(type(v) is not int for v in (x,y,w,h)) or x<0 or y<0 or w<1 or h<1 or x+w>stride or (y+h)*stride>LAYOUTS[slot][name]:raise ValueError('绘制区域超出界面布局')
 entries=args.get('entries')
 if not isinstance(entries,list) or len(entries)!=w*h:raise ValueError('entries 数量需要与绘制区域一致')
 maps=result.setdefault('ui_tilemaps',{}).setdefault(slot,{})
 if name not in maps:
  maps[name]=native_layout(studio,slot,name)
 for row in range(h):maps[name][(y+row)*stride+x:(y+row)*stride+x+w]=entries[row*w:(row+1)*w]
 validate_bindings(result)
 return result
def validate_library(root,overrides):
 bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
 for id,b in overrides.items():
  if b.get('_studio_delete'):bundles.pop(id,None)
  else:bundles[id]=b
 owners={}
 for b in bundles.values():
  validate_bindings(b)
  for slot in b.get('ui_tile_banks',{}):
   if slot in owners:raise ValueError('界面图块重复绑定：'+slot)
   owners[slot]=b['id']
