"""Independent credit artwork composition, original-size crops and scene frames."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_battle_art,studio_screen_art
SCROLLS=(0,8,16,24,32,40,255,256)
CYCLE=('charizard_1','blastoise_1','venusaur_1','pikachu_1','player_male','player_female','rival','pokeball')

def expected(studio,output):
    images={}
    for b in studio_assets.library(studio.ROOT)['tilesets']:
        for slot,layers in b.get('screen_layers',{}).items():
            if slot not in studio_screen_art.CREDITS:continue
            _,w,h=studio_screen_art.SLOTS[slot];image=Image.new('RGBA',(w,h))
            for layer in layers:image.alpha_composite(studio_battle_art.render(b,layer))
            e=studio_screen_art.CREDITS[slot];image=image.crop((0,0,e['w'],e['h']))
            (output/(slot+'.rgba')).write_bytes(image.tobytes());images[slot]=image
    assert set(images)==set(studio_screen_art.CREDITS)
    for group,name in enumerate(CYCLE):
        for scroll in SCROLLS:
            frame=Image.new('RGBA',(240,160),(0,0,0,255))
            if group in (4,5,6):
                ground=images['credits_ground_'+('city','dirt','grass')[group%3]];pose=scroll//8%8
                frame.alpha_composite(ground.crop((0,pose*32,64,(pose+1)*32)),(88,78))
            if group<4:frame.alpha_composite(images['credits_circle'],(40,0))
            sprite=images['credits_scene_'+name]
            if name in ('player_male','player_female','rival'):
                pose=scroll//8%6;sprite=sprite.crop((0,pose*64,64,(pose+1)*64))
            frame.alpha_composite(sprite,((240-sprite.width)//2,24))
            (output/f'page-{group*4}-{scroll}.rgba').write_bytes(frame.tobytes())
    (output/'ending.rgba').write_bytes(images['credits_the_end'].tobytes())
    (output/'copyright.rgba').write_bytes(images['credits_copyright'].tobytes())

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_credits_art {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into()}
 fn raw(name:&str)->Vec<u8>{std::fs::read(out().join(format!("{name}.rgba"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0))}
 #[test] fn all_saved_art_getters_crop_padding_without_losing_original_geometry(){
  for name in ["credits_the_end","credits_copyright"]{let art=firered_data::credits_image(name).unwrap();assert_eq!(art.pixels,raw(name));assert_eq!(art.pixels.len(),(art.w*art.h*4)as usize);}
  for art in firered_data::credits::grounds(){assert_eq!(art.pixels,raw(&format!("credits_{}",art.name)));}
  let index:serde_json::Value=serde_json::from_str(include_str!("../../../assets/credits_scenes.json")).unwrap();
  for (name,e) in index.as_object().unwrap(){let (w,h,art)=firered_data::credits::scene_sprite(name).unwrap();assert_eq!(w,e["w"].as_u64().unwrap()as u32);assert_eq!(h,e["h"].as_u64().unwrap()as u32);assert_eq!(art,raw(&format!("credits_scene_{name}")));}
  assert_eq!(firered_data::credits::circle().2,raw("credits_circle"));
  assert!(firered_data::credits::scene_sprite("missing").is_none());
 }
 fn text_mask(page:usize)->FrameBuffer{
  let p=&firered_data::credits::pages()[page];let mut mask=canvas();
  for text in [&p.title,&p.names]{for (i,line) in text.split('\n').enumerate(){let line=CreditsScreen::staff_line(line);crate::battle::draw_text(&mut mask,(240-CreditsScreen::line_px(&line))/2,10+i as i32*20,&line,Rgba::rgb(255,255,255));}}mask
 }
 #[test] fn all_scene_groups_and_six_walk_poses_match_saved_unobscured_pixels(){
  for group in 0..8{let page=group*4;let mask=text_mask(page);
   for scroll in [0,8,16,24,32,40,255,256]{let screen=CreditsScreen{timeline:None,page,frame:0,scroll};let mut fb=canvas();screen.draw(&mut fb);let name=format!("page-{page}-{scroll}");let expected=raw(&name);let mut checked=0;
    for p in 0..240*160{let i=p*4;if mask.data[i..i+3]!=[0,0,0]{continue}assert_eq!(&fb.data[i..i+4],&expected[i..i+4],"{name}: {},{}",p%240,p/240);checked+=1;}assert!(checked>30000);
    if scroll==0||group>=4&&scroll<48{fb.save_png(&out().join(format!("{name}.png"))).unwrap();}
   }
  }
 }
 #[test] fn ending_pages_use_native_tilemaps_and_separate_authored_images(){
  for (offset,name) in [(0,"copyright"),(1,"ending")]{let screen=CreditsScreen{timeline:None,page:firered_data::credits::pages().len()+offset,frame:0,scroll:0};let mut fb=canvas();screen.draw(&mut fb);assert_eq!(fb.data,raw(name));fb.save_png(&out().join(format!("{name}.png"))).unwrap();}
 }
 fn tick(g:&mut FireRedGame,b:GbButton){let mut input=InputState::new();input.begin_frame();input.press(b);g.update(&input);}
 #[test] fn full_game_roll_skips_to_authored_ending_then_releases_the_field(){
  let mut g=FireRedGame::new("PalletTown").unwrap();g.credits=Some(CreditsScreen::new());let mut first=canvas();g.draw(&mut first);first.save_png(&out().join("game-first.png")).unwrap();
  for _ in 0..firered_data::credits::pages().len(){tick(&mut g,GbButton::A);}assert_eq!(g.credits.as_ref().unwrap().page,firered_data::credits::pages().len());
  let mut fb=canvas();g.draw(&mut fb);assert_eq!(fb.data,raw("copyright"));tick(&mut g,GbButton::A);g.draw(&mut fb);assert_eq!(fb.data,raw("ending"));fb.save_png(&out().join("game-ending.png")).unwrap();tick(&mut g,GbButton::B);assert!(g.credits.is_none());
  let before=g.actor.tile();crate::debug_proto::run_script(&mut g,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(g.actor.tile(),before);let mut fb=canvas();g.draw(&mut fb);fb.save_png(&out().join("game-return.png")).unwrap();
 }
}
'''
