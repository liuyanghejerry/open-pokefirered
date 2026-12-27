"""Native menu artwork as editable palette-preserving metatile layers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import json,math
from pathlib import Path
import studio_image_prefab
SLOTS={'battle_textbox':('battle_interface/textbox_frame.bin', 240, 160),'evolution_bg':('battle_terrain/plain_evolution.bin', 240, 160),'berry_pouch_bg':('berry_pouch/bg.bin',240,160),'berry_pouch_sprite':('berry_pouch/pouch.bin',64,64),'bag_bg':('bag/bg.bin',240,160),'bag_sprite':('bag/bag_male.bin',64,64),'item_pc_bg':('item_pc/bg.bin',240,160),'storage_bg':('pokemon_storage/screen_base.bin',240,160),'storage_pattern':('pokemon_storage/scroll_pattern.bin',32,32),'storage_panel':('pokemon_storage/pkmn_data_display.bin',64,16)}
MAIL_NAMES=('orange','harbor','glitter','mech','wood','wave','bead','shadow','tropic','dream','fab','retro')
SLOTS.update({'mail_'+name:('mail/'+name+'.bin',240,160) for name in MAIL_NAMES})
WALLPAPER_NAMES=('forest','city','desert','savanna','crag','volcano','snow','cave','beach','seafloor','river','sky','stars','pokecenter','tiles','simple')
SLOTS.update({'storage_wallpaper_'+name:('pokemon_storage/wallpapers/'+name+'.bin',160,144) for name in WALLPAPER_NAMES})
MOVE_BACKGROUNDS={"move_bg_"+str(e["id"]):e for e in json.loads((Path(__file__).resolve().parents[2]/"assets/move_anim_bgs.json").read_text())}
SLOTS.update({slot:("move_anim_bgs.bin",240,112) for slot in MOVE_BACKGROUNDS})
CREDITS={'credits_the_end': {'path': 'credits_the_end.bin', 'w': 112, 'h': 8, 'off': 0}, 'credits_copyright': {'path': 'credits_copyright.bin', 'w': 88, 'h': 56, 'off': 0}, 'credits_ground_city': {'path': 'credits_ground_city.bin', 'w': 64, 'h': 256, 'off': 0}, 'credits_ground_dirt': {'path': 'credits_ground_dirt.bin', 'w': 64, 'h': 256, 'off': 0}, 'credits_ground_grass': {'path': 'credits_ground_grass.bin', 'w': 64, 'h': 256, 'off': 0}, 'credits_scene_white_circle': {'path': 'credits_scenes.bin', 'w': 64, 'h': 128, 'off': 0}, 'credits_scene_pokeball': {'path': 'credits_scenes.bin', 'w': 128, 'h': 128, 'off': 32768}, 'credits_scene_charizard_1': {'path': 'credits_scenes.bin', 'w': 80, 'h': 80, 'off': 98304}, 'credits_scene_charizard_2': {'path': 'credits_scenes.bin', 'w': 96, 'h': 104, 'off': 123904}, 'credits_scene_blastoise_1': {'path': 'credits_scenes.bin', 'w': 80, 'h': 80, 'off': 163840}, 'credits_scene_blastoise_2': {'path': 'credits_scenes.bin', 'w': 80, 'h': 96, 'off': 189440}, 'credits_scene_venusaur_1': {'path': 'credits_scenes.bin', 'w': 80, 'h': 80, 'off': 220160}, 'credits_scene_venusaur_2': {'path': 'credits_scenes.bin', 'w': 96, 'h': 80, 'off': 245760}, 'credits_scene_pikachu_1': {'path': 'credits_scenes.bin', 'w': 80, 'h': 80, 'off': 276480}, 'credits_scene_pikachu_2': {'path': 'credits_scenes.bin', 'w': 96, 'h': 96, 'off': 302080}, 'credits_scene_player_male': {'path': 'credits_scenes.bin', 'w': 64, 'h': 384, 'off': 338944}, 'credits_scene_player_female': {'path': 'credits_scenes.bin', 'w': 64, 'h': 384, 'off': 437248}, 'credits_scene_rival': {'path': 'credits_scenes.bin', 'w': 64, 'h': 384, 'off': 535552}}
for slot,source_w,source_h in [('credits_the_end',112,8),('credits_copyright',88,56)]:CREDITS[slot].update(w=240,h=160,source_w=source_w,source_h=source_h,map=slot+'_map.bin')
CREDITS['credits_circle']=dict(path='credits_circle.bin',w=160,h=160,off=0)
SLOTS.update({slot:(e['path'],math.ceil(e['w']/16)*16,math.ceil(e['h']/16)*16) for slot,e in CREDITS.items()})
def native(studio,slot):
    if not isinstance(slot,str) or slot not in SLOTS:raise ValueError('未知界面图片')
    path,w,h=SLOTS[slot];raw=(studio.ROOT/'assets'/path).read_bytes()
    if slot in MOVE_BACKGROUNDS:
        e=MOVE_BACKGROUNDS[slot];raw=raw[e['offset']:e['offset']+e['len']]
    if slot in CREDITS:
        e=CREDITS[slot]
        if 'map' in e:
            layout=(studio.ROOT/'assets'/e['map']).read_bytes();composed=bytearray()
            for y in range(e['h']):
                for x in range(e['w']):
                    k=(y//8*32+x//8)*2;v=int.from_bytes(layout[k:k+2],'little');tile=v&1023;sx=7-x%8 if v&1024 else x%8;sy=7-y%8 if v&2048 else y%8
                    source=((tile//(e['source_w']//8)*8+sy)*e['source_w']+tile%(e['source_w']//8)*8+sx)*4;composed+=raw[source:source+4]
            raw=bytes(composed)
        pixels=raw[e['off']:e['off']+e['w']*e['h']*4]
        image=Image.frombytes('RGBA',(e['w'],e['h']),pixels);padded=Image.new('RGBA',(w,h));padded.paste(image,(0,0));raw=padded.tobytes()
    if len(raw)!=w*h*4:raise ValueError('原生界面图片尺寸错误')
    raw=b''.join(raw[i:i+4] if raw[i+3] else bytes(4) for i in range(0,len(raw),4))
    return Image.frombytes('RGBA',(w,h),raw)
def create(studio,id,args):
    slot=args.get('slot');image=native(studio,slot)
    return studio_image_prefab.create_layered(image,id,args.get('name','界面图片 · '+slot),'screen_layer',dict(screen_layer=slot,viewport=[image.width,image.height]))
def validate_bindings(bundle):
    bindings=bundle.get('screen_layers',{})
    if not isinstance(bindings,dict):raise ValueError('界面图片绑定需要对象')
    prefabs={p['id']:p for p in bundle.get('prefabs',[])}
    for slot,layers in bindings.items():
        if slot not in SLOTS:raise ValueError('未知界面图片')
        if not isinstance(layers,list) or not 1<=len(layers)<=13 or any(not isinstance(k,str) for k in layers) or len(set(layers))!=len(layers):raise ValueError('界面图片需要 1–13 个不重复的预制件')
        _,w,h=SLOTS[slot]
        for key in layers:
            if key not in prefabs:raise ValueError('界面图片引用了不存在的预制件')
            p=prefabs[key]
            if (p['width'],p['height'])!=(w//16,h//16):raise ValueError('界面预制件尺寸不符；请先解除绑定再改变尺寸')
def validate_library(root,overrides):
    import studio_assets
    bundles={b['id']:b for b in studio_assets.library(root)['tilesets']}
    for id,b in overrides.items():
        if b.get('_studio_delete'):bundles.pop(id,None)
        else:bundles[id]=b
    owners={}
    for b in bundles.values():
        validate_bindings(b)
        for slot in b.get('screen_layers',{}):
            if slot in owners:raise ValueError('界面图片重复绑定：'+slot)
            owners[slot]=b['id']
