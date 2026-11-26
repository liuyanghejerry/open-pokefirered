use super::*;
use dotzuki_engine::render_config::RenderConfig;
fn fb()->FrameBuffer {FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK)}

#[test]
fn native_graphics_cpu_windows_and_oam_require_their_explicit_commits() {
    let snap=Snapshot::default();let mut gfx=DexGraphics::new(&snap);gfx.load_resources();
    let mut pal=[0;512];for p in gfx.take_palette_writes(){pal[p.offset..p.offset+p.colors.len()].copy_from_slice(&p.colors);}
    for bg in 0..4 {gfx.show_bg(bg);gfx.copy_bg(bg);}
    let mut before=fb();gfx.draw(&mut before,&pal);gfx.vblank();let mut committed=fb();gfx.draw(&mut committed,&pal);assert!(before.data!=committed.data,"original background/map uploads become visible at VBlank");
    // Original theme bank15 entry1 is white, while entry10 is black. Use a
    // visibly different original index to observe the queued graphics copy.
    gfx.fill_window(0,10);gfx.put_window(0);gfx.copy_bg(0);gfx.vblank();let mut map_only=fb();gfx.draw(&mut map_only,&pal);
    gfx.copy_window(0,2);let mut pending=fb();gfx.draw(&mut pending,&pal);assert_eq!(pending.data,map_only.data,"CopyWindow queued data remains invisible until VBlank");
    gfx.vblank();let mut transferred=fb();gfx.draw(&mut transferred,&pal);assert!(transferred.data!=map_only.data,"window graphics transfer changes original white to black");
    gfx.create_cursor(7);gfx.update_cursor(7,24,24);gfx.build_oam();assert!(gfx.oam.iter().all(Option::is_none));gfx.vblank();assert!(gfx.oam.iter().any(Option::is_some));
    gfx.destroy_cursor(7);assert!(gfx.oam.iter().any(Option::is_some));gfx.build_oam();gfx.vblank();assert!(gfx.oam.iter().all(Option::is_none));
}

#[test]
fn native_picture_dispatch_covers_all_386_and_saved_personality_color_forms() {
    assert_eq!(DexGraphics::native_codes("+"),vec![0x104],"source gText_PickFlipPageCheckCancel uses F9 04");
    for n in 1..=386 {let species=firered_data::pokedex::species_numbers::national_to_native(n).unwrap();let (pixels,pal)=DexGraphics::mon_pixels(species,0);assert_eq!(pixels.len(),4096,"national{n}");assert_eq!(pal.len(),16);assert!(pixels.iter().all(|&q|q<16));}
    let (normal,normpal)=DexGraphics::mon_pixels(201,0);let (shiny,shinypal)=DexGraphics::mon_pixels(201,8);
    assert!(normal==shiny,"PID0 and8 both select original Unown A; shiny does not alter its indices");assert_ne!(normpal,shinypal,"OTID8 XOR PID8 legitimately selects shiny");
    assert!(normal!=DexGraphics::mon_pixels(201,9).0,"PID9 independently selects original Unown B");
    for letter in 0..28u32 {let pid=(letter&3)|((letter&12)<<6)|((letter&48)<<12)|((letter&192)<<18);assert_eq!(DexGraphics::unown_letter(pid),letter as usize);let (p,_)=DexGraphics::mon_pixels(201,pid);assert_eq!(p.len(),4096);}
}

#[test]
fn integer_oam_sampling_uses_inverse_q8_and_fixed_normal_destination_bounds() {
    let mut pixels=vec![0;4096];pixels[32*64+32]=7;pixels[32*64+33]=9;
    let mut o=Object{pixels,width:64,height:64,left:8,top:72,scale:128,priority:1,bank:2,visible:true,arrow:None};
    assert_eq!(DexGraphics::object_pixel(&o,40,104),Some(295));assert_eq!(DexGraphics::object_pixel(&o,41,104),Some(295));assert_eq!(DexGraphics::object_pixel(&o,42,104),Some(297));
    o.scale=512;assert_eq!(DexGraphics::object_pixel(&o,41,104),None);assert_eq!(DexGraphics::object_pixel(&o,7,104),None);assert_eq!(DexGraphics::object_pixel(&o,72,104),None);
}
