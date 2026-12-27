"""Read-only discovery and previews of native art supported by copy tools."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import importlib,math
from types import SimpleNamespace
from PIL import Image
import studio_resources

FAMILIES={
 'screen':('界面图片','studio_screen_art','assets.copy-screen','prefabs'),
 'title':('标题图层','studio_title_art','assets.copy-title','prefabs'),
 'intro':('开场人物','studio_intro_art','assets.copy-intro-portrait','prefabs'),
 'player':('主角动作','studio_player_art','assets.copy-player','sprites'),
 'window':('窗口边框','studio_window_art','assets.copy-window','sprites'),
 'icons':('界面图标','studio_ui_art','assets.copy-ui-icons','sprites'),
 'tiles':('界面图块','studio_ui_tiles','assets.copy-ui-tiles','tiles'),
}
LABELS={
 'hp_bar_hp_text':'血条 · HP 字样',
 'hp_bar_green':'血条 · 绿色填充',
 'hp_bar_yellow':'血条 · 黄色填充',
 'hp_bar_red':'血条 · 红色填充',
 'exp_bar':'经验条填充',
 'hp_bar_left_border':'血条左端',
 'status_psn':'战斗状态 · 中毒',
 'status_par':'战斗状态 · 麻痹',
 'status_slp':'战斗状态 · 睡眠',
 'status_frz':'战斗状态 · 冰冻',
 'status_brn':'战斗状态 · 灼伤',
 'ball_party_summary':'队伍托盘精灵球',
 'ball_caught':'战斗已捕获标记',
 'battle_back_red':'男主角 · 战斗背面动画',
 'battle_back_leaf':'女主角 · 战斗背面动画','ferry_boat':'渡轮 · 船体','ferry_wake':'渡轮 · 尾浪','ferry_water':'渡轮 · 海面与双向布局','hatch_egg':'孵蛋 · 破壳动画','hatch_shards':'孵蛋 · 蛋壳碎片','hatch_trade':'孵蛋／交换 · 背景图块与布局',
 'battle_healthbox_colors':'战斗血条与文字配色',
 'battle_message_colors':'战斗消息文字配色',

 'healthbox_opponent':'单打 · 对手血条',
 'healthbox_player':'单打 · 我方血条',
 'healthbox_doubles_player':'双打 · 我方血条',
 'healthbox_doubles_opponent':'双打 · 对手血条',
 'healthbox_safari':'狩猎区 · 血条',
 'party_summary_bar':'战斗队伍托盘',
 'bag_swap':'背包交换指示条',
 'red_arrow':'列表红箭头',
 'scroll_arrow':'列表滚动箭头',
 'enemy_mon_shadow':'对手脚下阴影',
 'battle_textbox':'战斗对话框背景',
 'evolution_bg':'进化背景',

 'storage_bg':'宝可梦存储 · 背景','storage_pattern':'宝可梦存储 · 滚动纹理','storage_panel':'宝可梦存储 · 信息面板','storage_waveform':'存储波形','storage_markings':'存储标记组合','storage_cursor':'存储手形光标','storage_shadow':'存储光标阴影',
 'berry_pouch_bg':'树果袋 · 背景','berry_pouch_sprite':'树果袋 · 袋子','bag_bg':'背包 · 背景','bag_sprite':'背包 · 袋子','item_pc_bg':'物品 PC · 背景',
 'box':'主角图','logo':'Logo','field':'标题背景','copyright':'开始提示 / 版权','oak':'大木博士','red':'男主角','leaf':'女主角',
 'walk_female':'女主角行走','surf_female':'女主角冲浪','field_move_female':'女主角场景动作','walk':'行走','surf':'冲浪','field_move':'场景动作','standard':'地图名 / 保存信息','dialogue':'普通对话框','signpost':'告示牌',
 'party_ball':'队伍精灵球','held_item':'携带道具','status':'状态','types':'属性','caught':'已捕获','keypad':'按键',
 'party':'队伍','summary':'宝可梦摘要','learn_move':'招式回忆 · 底图','learn_move_sprites':'招式回忆 · 指示图标','menu_info':'菜单信息图块',
}
LABELS.update({'battle_ball_poke': '战斗精灵球 · 精灵球', 'battle_ball_great': '战斗精灵球 · 超级球', 'battle_ball_ultra': '战斗精灵球 · 高级球', 'battle_ball_master': '战斗精灵球 · 大师球', 'battle_ball_safari': '战斗精灵球 · 狩猎球', 'battle_ball_net': '战斗精灵球 · 捕网球', 'battle_ball_dive': '战斗精灵球 · 潜水球', 'battle_ball_nest': '战斗精灵球 · 巢穴球', 'battle_ball_repeat': '战斗精灵球 · 重复球', 'battle_ball_timer': '战斗精灵球 · 计时球', 'battle_ball_luxury': '战斗精灵球 · 豪华球', 'battle_ball_premier': '战斗精灵球 · 纪念球', 'battle_ball_particles': '战斗精灵球 · 开球粒子'})
LABELS.update({'field_grass': '场景特效 · 草丛摇动', 'field_dust': '场景特效 · 推石尘土', 'field_heal_ball': '场景特效 · 治疗发光精灵球', 'field_heal_monitor': '场景特效 · 治疗显示屏', 'field_hof_monitor': '场景特效 · 名人堂显示屏', 'field_streaks_outdoors': '场景特效 · 户外秘传技条纹图块', 'field_streaks_indoors': '场景特效 · 室内秘传技条纹图块', 'field_emotes': '场景特效 · 人物表情气泡'})
LABELS.update({'credits_the_end': '片尾 · the_end', 'credits_copyright': '片尾 · copyright', 'credits_ground_city': '片尾 · ground_city', 'credits_ground_dirt': '片尾 · ground_dirt', 'credits_ground_grass': '片尾 · ground_grass', 'credits_scene_white_circle': '片尾 · scene_white_circle', 'credits_scene_pokeball': '片尾 · scene_pokeball', 'credits_scene_charizard_1': '片尾 · scene_charizard_1', 'credits_scene_charizard_2': '片尾 · scene_charizard_2', 'credits_scene_blastoise_1': '片尾 · scene_blastoise_1', 'credits_scene_blastoise_2': '片尾 · scene_blastoise_2', 'credits_scene_venusaur_1': '片尾 · scene_venusaur_1', 'credits_scene_venusaur_2': '片尾 · scene_venusaur_2', 'credits_scene_pikachu_1': '片尾 · scene_pikachu_1', 'credits_scene_pikachu_2': '片尾 · scene_pikachu_2', 'credits_scene_player_male': '片尾 · scene_player_male', 'credits_scene_player_female': '片尾 · scene_player_female', 'credits_scene_rival': '片尾 · scene_rival'})
from studio_screen_art import MOVE_BACKGROUNDS
LABELS.update({slot:"招式背景 · "+e["name"] for slot,e in MOVE_BACKGROUNDS.items()})
LABELS.update({'mail_'+name:'信纸 · '+label for name,label in [('orange','橙色'),('harbor','港口'),('glitter','闪光'),('mech','机械'),('wood','木纹'),('wave','波浪'),('bead','珠子'),('shadow','阴影'),('tropic','热带'),('dream','梦幻'),('fab','华丽'),('retro','复古')]})
LABELS.update({'storage_wallpaper_'+name:'存储壁纸 · '+label for name,label in [('forest','森林'),('city','城市'),('desert','沙漠'),('savanna','草原'),('crag','岩山'),('volcano','火山'),('snow','雪地'),('cave','洞穴'),('beach','海滩'),('seafloor','海底'),('river','河流'),('sky','天空'),('stars','星空'),('pokecenter','宝可梦中心'),('tiles','瓷砖'),('simple','简约')]})
def catalog(root,family=None,slot=None):
 if family is not None and (not isinstance(family,str) or family not in FAMILIES):raise ValueError('未知原图分类')
 result=[]
 for group,(label,module_name,tool,kind) in FAMILIES.items():
  if family is not None and family!=group:continue
  module=importlib.import_module(module_name)
  for key,spec in module.SLOTS.items():
   frames=1;palettes=None
   if group=='screen':_,w,h=spec
   elif group=='title':w,h=256,160
   elif group=='intro':w,h=64,96
   elif group=='player':w,h,frames=16,32,spec[1]
   elif group=='window':_,w,h=spec
   elif group=='icons':_,w,h,frames=spec
   else:
    _,count,palettes=spec;w,h=128,math.ceil(count/16)*8
   name=LABELS.get(key, '用户窗口 '+key[5:] if key.startswith('user_') else '训练家卡 · '+key[13:]+' 星' if key.startswith('trainer_card_') else key)
   if group=='tiles' and key.startswith('field_streaks_'):name+='与布局'
   row=dict(id=group+':'+key,family=group,group=label,slot=key,label=name,width=w,height=h,frames=frames,kind=kind,copy=dict(tool=tool,args=dict(slot=key)))
   if palettes is not None:row.update(palettes=palettes,preview_note='原生调色板色卡 · 调色板 0' if key in getattr(module,'COLOR_SLOTS',{}) else '原始图块表 · 调色板 0')
   elif frames>1:row['preview_note']='原始帧表 · '+str(frames)+' 帧'
   else:row['preview_note']='原始图片'
   if slot is None or key==slot:result.append(row)
 if slot is not None and not result:raise ValueError('未知原图素材')
 return result

def preview(root,family,slot):
 if not isinstance(family,str) or not isinstance(slot,str):raise ValueError('需要原图分类与标识')
 row=catalog(root,family,slot)[0];module=importlib.import_module(FAMILIES[family][1]);studio=SimpleNamespace(ROOT=root)
 if family in ('screen','title'):image=module.native(studio,slot)
 elif family=='tiles':
  raw,rgba=module.native_bank(studio,slot);bank=getattr(module,'PREVIEW_PALETTES',{}).get(slot,0);rgba=rgba[bank*64:(bank+1)*64];w,h=row['width'],row['height'];image=Image.new('RGBA',(w,h))
  for tile in range(len(raw)//64):
   for y in range(8):
    for x in range(8):
     ink=raw[tile*64+y*8+x];c=rgba[ink*4:ink*4+3];alpha=255 if ink or slot in ('party','learn_move','hatch_trade','ferry_water','battle_healthbox_colors','battle_message_colors') else 0
     image.putpixel((tile%16*8+x,tile//16*8+y),tuple(c)+(alpha,))
 else:
  bundle=module.create(studio,'native_source_preview',dict(slot=slot))
  if row['kind']=='prefabs':
   import studio_battle_art
   image=Image.new('RGBA',(row['width'],row['height']))
   for key in bundle.get('source_resource',{}).get('prefab_layers',[p['id'] for p in bundle['prefabs']]):image.alpha_composite(studio_battle_art.render(bundle,key))
  else:
   sprite=bundle['sprites'][0];w,h=sprite['width'],sprite['height'];frames=sprite['frames'];cols=3 if family=='player' and len(frames)==9 else min(4,len(frames));image=Image.new('RGBA',(w*cols,h*math.ceil(len(frames)/cols)))
   colors=[tuple(bytes.fromhex(c[1:]))+(255,) if i else (0,0,0,0) for i,c in enumerate(bundle['palette'])]
   for f,frame in enumerate(frames):
    image.paste(Image.frombytes('RGBA',(w,h),b''.join(bytes(colors[i]) for i in frame)),(f%cols*w,f//cols*h))
 return dict(**row,image=studio_resources.png(image),preview_width=image.width,preview_height=image.height)
