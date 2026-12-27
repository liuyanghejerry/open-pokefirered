"""Editable native UI icon sheets, stored in native sequential frame order."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets
SLOTS={
 'healthbox_opponent':('battle_interface/healthbox_opponent.bin', 128, 32, 1),
 'healthbox_player':('battle_interface/healthbox_player.bin', 128, 64, 1),
 'healthbox_doubles_player':('battle_interface/healthbox_doubles_player.bin', 128, 32, 1),
 'healthbox_doubles_opponent':('battle_interface/healthbox_doubles_opponent.bin', 128, 32, 1),
 'healthbox_safari':('battle_interface/healthbox_safari.bin', 128, 64, 1),
 'party_summary_bar':('battle_interface/party_summary_bar.bin', 128, 8, 1),
 'bag_swap':('interface/bag_swap.bin', 16, 16, 2),
 'red_arrow':('interface/red_arrow.bin', 16, 16, 1),
 'scroll_arrow':('interface/scroll_arrows.bin', 16, 16, 4),
 'enemy_mon_shadow':('battle_interface/shadow.bin', 32, 8, 1),

 'storage_waveform':('pokemon_storage/waveform.bin',16,8,7),
 'storage_markings':('pokemon_storage/markings.bin',32,8,16),
 'storage_cursor':('pokemon_storage/cursor.bin',32,32,4),
 'storage_shadow':('pokemon_storage/cursor_shadow.bin',16,16,1),
 'party_ball':('party_menu/pokeball.bin',32,32,2),
 'held_item':('party_menu/hold_icons.bin',8,8,2),
 'status':('party_menu/status_icons.bin',32,8,8),
 'types':('summary/type_icons.bin',32,12,18),
 'caught':('summary/caught_icon.bin',12,12,1),
 'keypad':('summary/keypad_icons.bin',8,12,6),
}
ELEMENTS={'hp_bar_hp_text': (0, 2), 'hp_bar_green': (512, 9), 'exp_bar': (2816, 9), 'status_psn': (5120, 3), 'status_par': (5888, 3), 'status_slp': (6656, 3), 'status_frz': (7424, 3), 'status_brn': (8192, 3), 'hp_bar_yellow': (8960, 9), 'hp_bar_red': (11264, 9), 'hp_bar_left_border': (13568, 1), 'ball_party_summary': (13824, 4), 'ball_caught': (14848, 1)}
SLOTS.update({name:("battle_interface/elements.bin",8,8,count) for name,(_,count) in ELEMENTS.items()})
SLOTS.update({"battle_back_red":("trainer_back_pics/red_back_pic.bin",64,64,5),"battle_back_leaf":("trainer_back_pics/leaf_back_pic.bin",64,64,5)})
BALLS=('poke', 'great', 'ultra', 'master', 'safari', 'net', 'dive', 'nest', 'repeat', 'timer', 'luxury', 'premier')
SLOTS.update({'battle_ball_'+name:('battle_balls/'+name+'.bin',16,16,3) for name in BALLS})
SLOTS['battle_ball_particles']=('battle_balls/particles.bin',8,8,8)
FIELDS={'field_grass': ('tall_grass.bin', 'tall_grass.pal', 0, 16, 16, 5), 'field_dust': ('dust.bin', 'dust.pal', 0, 16, 8, 3), 'field_heal_ball': ('pokecenter.bin', 'pokecenter.pal', 0, 8, 8, 1), 'field_heal_monitor': ('pokecenter.bin', 'pokecenter.pal', 32, 32, 16, 4), 'field_hof_monitor': ('hof_monitor.bin', 'hof_monitor.pal', 0, 16, 16, 4), 'field_streaks_outdoors': ('field_move_streaks.bin', 'field_move_streaks.pal', 0, 8, 8, 16), 'field_streaks_indoors': ('field_move_streaks_indoors.bin', 'field_move_streaks_indoors.pal', 0, 8, 8, 4)}
SLOTS.update({slot:('field_effects/'+path,w,h,n) for slot,(path,pal,offset,w,h,n) in FIELDS.items()})
SLOTS['field_emotes']=('field_effects/emoticons.bin',16,16,15)
HATCH={'hatch_egg':('egg.bin',32,32,4),'hatch_shards':('shard.bin',8,8,4)}
SLOTS.update({slot:('hatch/'+path,w,h,n) for slot,(path,w,h,n) in HATCH.items()})
FERRY={'ferry_boat':('ferry.bin',64,40,1),'ferry_wake':('wake.bin',32,32,4)}
SLOTS.update({slot:('seagallop/'+path,w,h,n) for slot,(path,w,h,n) in FERRY.items()})
def indexed_native(studio,slot):
 if slot in HATCH or slot in FERRY:
  path,w,h,n=(HATCH if slot in HATCH else FERRY)[slot];root=studio.ROOT/'assets'/('hatch' if slot in HATCH else 'seagallop');raw=(root/path).read_bytes();palette=(root/('egg_pal.bin' if slot in HATCH else 'ferry_pal.bin')).read_bytes()
  if len(raw)!=w*h*n or len(palette)!=64:raise ValueError('原生孵蛋素材尺寸不符')
  pixels=bytes(raw[f*w*h+((y//8)*(w//8)+x//8)*64+(y%8)*8+x%8] for f in range(n) for y in range(h) for x in range(w))
  return pixels,['#'+palette[i:i+3].hex() for i in range(0,64,4)]
 path,pal,offset,w,h,n=FIELDS[slot];root=studio.ROOT/'assets/field_effects'
 packed=(root/path).read_bytes()[offset:offset+w*h*n//2];colors=(root/pal).read_bytes()
 if len(packed)!=w*h*n//2 or len(colors)!=48:raise ValueError('原生场景特效尺寸不符')
 return bytes(i for b in packed for i in (b>>4,b&15)),['#'+colors[i:i+3].hex() for i in range(0,48,3)]
def native(studio,slot):
 if slot in FIELDS or slot in HATCH or slot in FERRY:
  indices,palette=indexed_native(studio,slot);colors=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(palette)]
  return b''.join(colors[i] for i in indices)
 path,w,h,n=SLOTS[slot];raw=(studio.ROOT/"assets"/path).read_bytes()
 if slot in ELEMENTS:
  offset,count=ELEMENTS[slot];raw=raw[offset:offset+count*256]
 if len(raw)!=w*h*n*4:raise ValueError("原生图标尺寸不符")
 return raw

def create(studio,id,args):
 slot=args.get('slot')
 if not isinstance(slot,str) or slot not in SLOTS:raise ValueError('未知界面图标')
 path,w,h,n=SLOTS[slot]
 if slot in FIELDS or slot in HATCH or slot in FERRY:
  indices,palette=indexed_native(studio,slot);frames=[list(indices[f*w*h:(f+1)*w*h]) for f in range(n)]
  return studio_assets.validate(dict(version=1,id=id,name=args.get('name','场景特效 · '+slot),palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id=slot,name=slot,width=w,height=h,frames=frames,fps=6)]))
 raw=native(studio,slot)
 if len(raw)!=w*h*n*4:raise ValueError('原生图标尺寸不符')
 rgba=[raw[i:i+4] for i in range(0,len(raw),4)]
 colors=sorted({c[:3] for c in rgba if c[3]})
 if len(colors)>15 or any(c[3] not in (0,255) for c in rgba):raise ValueError('图标无法无损转换为 16 色')
 palette=['#000000']+['#'+c.hex() for c in colors];palette+=['#000000']*(16-len(palette))
 indices={c:i+1 for i,c in enumerate(colors)}
 cols=1
 frames=[[indices[c[:3]] if c[3] else 0 for y in range(h) for x in range(w) for c in [rgba[((f//cols)*h+y)*w*cols+(f%cols)*w+x]]] for f in range(n)]
 return studio_assets.validate(dict(version=1,id=id,name=args.get('name','界面图标 · '+slot),palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id=slot,name=slot,width=w,height=h,frames=frames,fps=6)]))
def validate_bindings(bundle):
 bindings=bundle.get('ui_icons',{})
 if not isinstance(bindings,dict):raise ValueError('界面图标绑定需要对象')
 sprites={s['id']:s for s in bundle.get('sprites',[])}
 for slot,key in bindings.items():
  if slot not in SLOTS or not isinstance(key,str) or key not in sprites:raise ValueError('未知界面图标或精灵')
  s=sprites[key]
  if (s['width'],s['height'],len(s['frames']))!=SLOTS[slot][1:]:raise ValueError('界面图标规格不符；请先解除绑定再改变尺寸或帧数')
def validate_library(root,overrides):
 bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
 for id,b in overrides.items():
  if b.get('_studio_delete'):bundles.pop(id,None)
  else:bundles[id]=b
 owners={}
 for b in bundles.values():
  validate_bindings(b)
  for slot in b.get('ui_icons',{}):
   if slot in owners:raise ValueError('界面图标重复绑定：'+slot)
   owners[slot]=b['id']
