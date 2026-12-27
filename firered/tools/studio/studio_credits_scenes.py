"""Validated credits scene sequence shared by the manual and AI editors."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,io,json
from PIL import Image

def identity(key):
    if key!='overview':raise ValueError('片尾场景目标应为 overview')

def choices(root):
    return dict(sprite=['none',*json.loads((root/'assets/credits_scenes.json').read_text())],ground=['cycle','none','city','dirt','grass'])

def integer(value,lo,hi):
    if type(value) is not int or not lo<=value<=hi:raise ValueError(f'片尾场景数值需要 {lo}–{hi}')

def validate(root,value):
    if not isinstance(value,dict) or set(value)!={'page_frames','copyright_frames','scroll_speed','scenes'}:raise ValueError('片尾场景需要完整的播放配置')
    for k in ('page_frames','copyright_frames'):integer(value[k],1,3600)
    integer(value['scroll_speed'],0,8)
    if not isinstance(value['scenes'],list) or len(value['scenes'])>64:raise ValueError('片尾场景需要 0–64 个片段')
    options=choices(root)
    for scene in value['scenes']:
        if not isinstance(scene,dict) or set(scene)!={'sprite','ground','halo','pages','x','y','frame_ticks'}:raise ValueError('场景字段不完整或存在未知字段')
        for key in ('sprite','ground'):
            if not isinstance(scene[key],str) or scene[key] not in options[key]:raise ValueError('未知片尾图片或地面：'+key)
        if type(scene['halo']) is not bool:raise ValueError('光环开关需要布尔值')
        integer(scene['pages'],1,256);integer(scene['x'],0,240);integer(scene['y'],-128,159);integer(scene['frame_ticks'],1,120)

def read(studio,key):
    identity(key);path,raw,doc,_=studio.table_root('credits-scenes')
    return dict(value=doc,revision=studio.revision(raw),source=str(path.relative_to(studio.ROOT)),choices=choices(studio.ROOT),resources=dict(cards=[]))

def save(studio,key,value,expected):
    identity(key);validate(studio.ROOT,value)
    return studio.write_checked(studio.table_root('credits-scenes')[0],(json.dumps(value,indent=2)+'\n').encode(),expected)

def select(value,page):
    scenes=value['scenes']
    if not scenes:return None,0
    total=sum(s['pages'] for s in scenes);cycles,remaining=divmod(page,total)
    for i,scene in enumerate(scenes):
        if remaining<scene['pages']:return scene,cycles*len(scenes)+i
        remaining-=scene['pages']

def art_image(studio,slot,packs=None):
    import studio_assets,studio_battle_art,studio_screen_art
    if packs is None:packs=studio_assets.library(studio.ROOT)['tilesets']
    e=studio_screen_art.CREDITS[slot];size=(e['w'],e['h'])
    owner=next((b for b in packs if slot in b.get('screen_layers',{})),None)
    if owner:
        image=Image.new('RGBA',studio_screen_art.SLOTS[slot][1:])
        for layer in owner['screen_layers'][slot]:image.alpha_composite(studio_battle_art.render(owner,layer))
        return image.crop((0,0,*size))
    return studio_screen_art.native(studio,slot).crop((0,0,*size))

def circle_image(studio,packs=None):
    import studio_assets
    if packs is None:packs=studio_assets.library(studio.ROOT)['tilesets']
    art=lambda slot:art_image(studio,slot,packs)
    if any('credits_circle' in b.get('screen_layers',{}) for b in packs):return art('credits_circle')
    legacy=next((b for b in packs if 'credits_scene_white_circle' in b.get('screen_layers',{})),None)
    if not legacy:return art('credits_circle')
    atlas=art('credits_scene_white_circle');layout=(studio.ROOT/'assets/credits_circle_map.bin').read_bytes();image=Image.new('RGBA',(160,160))
    for ty in range(20):
        for tx in range(20):
            tile=layout[(ty+6)*32+tx+6];sx=tile%8*8;sy=tile//8*8;image.paste(atlas.crop((sx,sy,sx+8,sy+8)),(tx*8,ty*8))
    return image


def frame(studio,value,page,tick,packs=None):
    validate(studio.ROOT,value);integer(page,0,65535);integer(tick,0,2**32-1)
    import studio_assets,studio_battle_art,studio_screen_art
    if packs is None:packs=studio_assets.library(studio.ROOT)['tilesets']
    art=lambda slot:art_image(studio,slot,packs)
    circle=lambda:circle_image(studio,packs)
    image=Image.new('RGBA',(240,160),(0,0,0,255));scene,ordinal=select(value,page)
    if scene:
        ground=scene['ground']
        if ground=='cycle':ground=['city','dirt','grass'][ordinal%3]
        if ground!='none':
            g=art('credits_ground_'+ground);pose=tick*value['scroll_speed']//8%8
            image.alpha_composite(g.crop((0,pose*32,64,(pose+1)*32)),(scene['x']-32,scene['y']+54))
        if scene['halo']:image.alpha_composite(circle(),(scene['x']-80,scene['y']-24))
        if scene['sprite']!='none':
            sprite=circle() if scene['sprite']=='white_circle' else art('credits_scene_'+scene['sprite'])
            if scene['sprite'] in ('player_male','player_female','rival'):
                pose=tick//scene['frame_ticks']%6;sprite=sprite.crop((0,pose*64,64,(pose+1)*64))
            image.alpha_composite(sprite,(scene['x']-sprite.width//2,scene['y']))
    return image

def preview(studio,value,page=0,tick=0):
    image=frame(studio,value,page,tick);output=io.BytesIO();image.save(output,format='PNG')
    return dict(image='data:image/png;base64,'+base64.b64encode(output.getvalue()).decode(),width=240,height=160,scope='Saved artwork bindings; staff text is edited separately.')
