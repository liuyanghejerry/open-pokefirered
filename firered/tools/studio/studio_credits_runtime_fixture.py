"""Saved staff order and independently decoded font pixels, through the real roll."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,re

def expected(studio,output):
 pages=studio.read_record('credits','overview')['value']['pages'];(output/'expected-pages.json').write_text(json.dumps(pages))
 cmap=json.loads((studio.ROOT/'assets/font/charmap.json').read_text());widths=(studio.ROOT/'assets/font/latin_widths.bin').read_bytes();glyphs=(studio.ROOT/'assets/font/latin_normal.bin').read_bytes()
 for index,page in enumerate(pages):
  mask=bytearray(240*160*4)
  for text in (page['title'],page['names']):
   for row,line in enumerate(text.split('\n')):
    line=re.sub(r'\{CLEAR_TO 0x[0-9a-fA-F]{1,2}\}','',line)
    # Tokenize the native PK/MN ligature independently of Studio validation.
    codes=[]
    for part in re.findall(r'PKMN|.',line):codes.extend([0x53,0x54] if part=='PKMN' else [cmap[part]])
    x=(240-sum(widths[c]+1 for c in codes))//2;y=10+20*row
    for code in codes:
     for gy in range(16):
      for gx in range(16):
       shade=(glyphs[code*64+gy*4+gx//4]>>((3-gx%4)*2))&3
       if shade not in (1,2):continue
       assert 0<=x+gx<240 and 0<=y+gy<160
       pos=((y+gy)*240+x+gx)*4;v=248 if shade==1 else 88;mask[pos:pos+4]=bytes([v,v,v,255])
     x+=widths[code]+1
  (output/f'text-{index}.rgba').write_bytes(mask)

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_credits {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0))}
 fn tick(g:&mut FireRedGame,b:GbButton){let mut input=InputState::new();input.begin_frame();input.press(b);g.update(&input);}
 #[test] fn saved_order_text_and_every_visible_glyph_match_independent_font_decode(){
  let expected:Vec<firered_data::credits::CreditsPage>=serde_json::from_slice(&std::fs::read(out().join("expected-pages.json")).unwrap()).unwrap();assert_eq!(firered_data::credits::pages(),&expected);
  for page in 0..expected.len(){let screen=CreditsScreen{timeline:None,page,frame:0,scroll:0};let mut fb=canvas();screen.draw(&mut fb);let mask=std::fs::read(out().join(format!("text-{page}.rgba"))).unwrap();let mut checked=0;
   for (p,px) in mask.chunks_exact(4).enumerate(){if px[3]!=0{assert_eq!(&fb.data[p*4..p*4+4],px,"page {page}, {},{}",p%240,p/240);checked+=1;}}
   assert!(checked>0);if page<3||page+1==expected.len(){fb.save_png(&out().join(format!("staff-{page}.png"))).unwrap();}
  }
 }
 #[test] fn stable_page_lookup_uses_saved_ids_instead_of_display_order(){
  let expected:Vec<firered_data::credits::CreditsPage>=serde_json::from_slice(&std::fs::read(out().join("expected-pages.json")).unwrap()).unwrap();let mut ids=std::collections::HashSet::new();
  for page in &expected{assert!(!page.id.is_empty());assert!(ids.insert(page.id.clone()));assert_eq!(firered_data::credits::page_by_id(&page.id),Some(page));}
  let mut absent="__studio_missing_page".to_string();while ids.contains(&absent){absent.push('_');}assert!(firered_data::credits::page_by_id(&absent).is_none());
 }
 #[test] fn authored_roll_automatic_timing_skip_closing_and_field_return(){
  let mut g=FireRedGame::new("PalletTown").unwrap();g.credits=Some(CreditsScreen::new());let count=firered_data::credits::pages().len();
  if count>0{for _ in 1..firered_data::credits::playback().page_frames{g.update(&InputState::new());}assert_eq!(g.credits.as_ref().unwrap().page,0);g.update(&InputState::new());assert_eq!(g.credits.as_ref().unwrap().page,1);for _ in 1..count{tick(&mut g,GbButton::A);}}
  assert_eq!(g.credits.as_ref().unwrap().page,count);let mut fb=canvas();g.draw(&mut fb);assert_eq!(fb.data,firered_data::credits_image("credits_copyright").unwrap().pixels);tick(&mut g,GbButton::A);g.draw(&mut fb);assert_eq!(fb.data,firered_data::credits_image("credits_the_end").unwrap().pixels);tick(&mut g,GbButton::B);assert!(g.credits.is_none());
  let before=g.actor.tile();crate::debug_proto::run_script(&mut g,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(g.actor.tile(),before);g.draw(&mut fb);fb.save_png(&out().join("field-return.png")).unwrap();
 }
}
'''
