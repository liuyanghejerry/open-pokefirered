use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn commit(g:&mut TeachyTvGraphics) {
    g.apply(GraphicsOp::ScheduledBgCopies);g.apply(GraphicsOp::AnimateSprites);
    g.apply(GraphicsOp::BuildOamBuffer);g.apply(GraphicsOp::VBlankLoadOam);
    g.apply(GraphicsOp::VBlankSpriteCopies);g.apply(GraphicsOp::VBlankTransferPalette);
}
fn noise()->Vec<u16> {
    let mut state=0x12345678u32;(0..312).map(|_|{state=state.wrapping_mul(1103515245).wrapping_add(24691);(state>>16)as u16}).collect()
}
fn rgb555(c:Rgba)->u16 {u16::from(c.r>>3)|u16::from(c.g>>3)<<5|u16::from(c.b>>3)<<10}

#[test]
fn teachy_tv_original_c_map_and_font_22_static_backgrounds_match_every_pixel() {
    let cases:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/recreation-teachy-tv/oracle/graphics-001/cases.json")).unwrap();
    let expected=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-001/frames-a.rgb555");
    for(i,c)in cases.as_array().unwrap().iter().enumerate() {
        let mut g=TeachyTvGraphics::new();g.apply(GraphicsOp::LoadAssets);g.apply(GraphicsOp::SetupWindows);
        let mut fade=0;
        match c["kind"].as_str().unwrap() {
            "menu"=>{
                g.apply(GraphicsOp::Menu{has_tm_case:c["tm"].as_bool().unwrap(),scroll:c["scroll"].as_u64().unwrap()as u16,row:c["row"].as_u64().unwrap()as u16});
                g.apply(GraphicsOp::WindowRegs{menu:true});g.static_noise(&noise());fade=c["fade"].as_u64().unwrap()as u8;
                // This independent original-C oracle covers all four BG planes;
                // native arrow OBJ pixels are exercised separately below.
                g.sprites.arrows=false;
            }
            "title"=>{g.apply(GraphicsOp::HideMenu);g.apply(GraphicsOp::ShowTitle);}
            "route"=>{g.apply(GraphicsOp::HideMenu);g.apply(GraphicsOp::MapScroll{x:32,y:-8});}
            "text"=>{g.apply(GraphicsOp::HideMenu);g.set_text_lines(&["Hey, all you TRAINERS out there!".into(),"HELLO, TRAINERS!".into()],1000,0,None);}
            "end"=>{g.apply(GraphicsOp::HideMenu);g.apply(GraphicsOp::EndGraphic{shown:true});}
            other=>panic!("unexpected oracle case {other}"),
        }
        for bg in 0..4 {g.apply(GraphicsOp::ScheduleBgCopy(bg));}commit(&mut g);
        let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb,fade,fade);
        for y in 0..160 {for x in 0..240 {
            let offset=(i*240*160+y*240+x)*2;let want=u16::from_le_bytes([expected[offset],expected[offset+1]]);
            assert_eq!(rgb555(fb.get_pixel(x as u32,y as u32).unwrap()),want,"case{i} {c} ({x},{y})");
        }}
    }
}

#[test]
fn teachy_tv_copy_and_vblank_do_not_advance_from_draw() {
    let mut g=TeachyTvGraphics::new();g.apply(GraphicsOp::LoadAssets);g.apply(GraphicsOp::SetupWindows);
    g.apply(GraphicsOp::Menu{has_tm_case:false,scroll:0,row:0});g.static_noise(&noise());
    let mut a=FrameBuffer::new(RenderConfig::new(240,160),Rgba::WHITE);g.draw(&mut a,0,0);
    assert_eq!(a.get_pixel(40,30),Some(Rgba::BLACK));
    g.apply(GraphicsOp::ScheduledBgCopies);g.apply(GraphicsOp::VBlankTransferPalette);
    let before=g.debug_snapshot();let mut b=FrameBuffer::new(RenderConfig::new(240,160),Rgba::WHITE);g.draw(&mut b,0,0);
    for _ in 0..5 {g.draw(&mut a,0,0);}assert_eq!(before,g.debug_snapshot());
    for y in 0..160 {for x in 0..240 {assert_eq!(a.get_pixel(x,y),b.get_pixel(x,y));}}
    g.apply(GraphicsOp::Host{x:120,y:56,anim:7,visible:true,restart_anim:true});
    g.apply(GraphicsOp::AnimateSprites);g.apply(GraphicsOp::BuildOamBuffer);
    assert!(!g.oam.host.visible);g.apply(GraphicsOp::VBlankLoadOam);assert!(g.oam.host.visible);
    assert_eq!(g.images.host.frame,0);g.apply(GraphicsOp::VBlankSpriteCopies);assert_eq!(g.images.host.frame,7);
}

#[test]
fn teachy_tv_native_host_walk_frames_position_updates_and_grass_lifecycle() {
    let mut g=TeachyTvGraphics::new();g.apply(GraphicsOp::Host{x:120,y:56,anim:7,visible:true,restart_anim:true});
    let mut frames=vec![];
    for n in 0..32 {
        g.apply(GraphicsOp::Host{x:120+n,y:56,anim:7,visible:true,restart_anim:false});g.apply(GraphicsOp::AnimateSprites);
        frames.push(g.sprites.host.frame);assert!(g.sprites.host.flip);
    }
    assert_eq!(frames,[vec![7;8],vec![2;8],vec![8;8],vec![2;8]].concat());
    g.apply(GraphicsOp::Host{x:120,y:56,anim:7,visible:true,restart_anim:true});g.apply(GraphicsOp::AnimateSprites);
    assert_eq!(g.sprites.host.frame,7);assert_eq!(g.sprites.host.age,1);
    g.apply(GraphicsOp::SpawnGrass{x:120,y:64,mode:false});
    for n in 0..51 {g.apply(GraphicsOp::AnimateSprites);let grass=g.sprites.grass[0].as_ref().unwrap();
        assert_eq!(grass.frame,[1,2,3,4,0][(n/10).min(4)]);}
    g.apply(GraphicsOp::GrassMotion{dx:-16,dy:0,disabled:false});g.apply(GraphicsOp::AnimateSprites);
    assert!(g.sprites.grass[0].is_none());
    g.apply(GraphicsOp::SpawnGrass{x:120,y:64,mode:true});g.apply(GraphicsOp::AnimateSprites);
    assert_eq!(g.sprites.grass[0].as_ref().unwrap().frame,0);
    g.apply(GraphicsOp::GrassMotion{dx:0,dy:0,disabled:true});g.apply(GraphicsOp::AnimateSprites);assert!(g.sprites.grass[0].is_none());
}

#[test]
fn teachy_tv_all_native_text_and_exact_original_male_widths_are_present() {
    assert_eq!(texts().len(),22);assert!(text_string("gTeachyTvText_RegisterScript2").unwrap().contains("POKCET"));
    assert!(text_string("gTeachyTvText_PokedudeSaysHello").unwrap().contains("\\p"));
    assert_eq!(text_bytes("gTeachyTvString_Cancel").unwrap(),&[0xbd,0xbb,0xc8,0xbd,0xbf,0xc6,255]);
    assert_ne!(male_text_width("TRAINERS"),0);assert_eq!(male_width(0),6);
}

#[test]
fn teachy_tv_native_down_arrow_preserves_background_twelve_in_all_four_phases() {
    let indices=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-arrows-001/indices-a.bin");
    let pixels=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-arrows-001/pixels-a.rgb555");
    for phase in 0..4 {
        let mut g=TeachyTvGraphics::new();g.apply(GraphicsOp::LoadAssets);g.apply(GraphicsOp::SetupWindows);
        g.apply(GraphicsOp::HideMenu);g.set_arrow_phase(phase);g.set_text_lines(&[],0,0,Some((50,1)));
        for bg in 0..4 {g.apply(GraphicsOp::ScheduleBgCopy(bg));}commit(&mut g);
        let mut image=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut image,0,0);
        let mut preserved=0;
        for y in 0..12 {for x in 0..10 {
            let at=phase*120+y*10+x;let want=indices[at];
            assert_eq!(g.cpu.text.at(50+x,1+y),want,"native arrow indices phase{phase}({x},{y})");
            let want_rgb=u16::from_le_bytes([pixels[at*2],pixels[at*2+1]]);
            assert_eq!(rgb555(image.get_pixel(66+x as u32,121+y as u32).unwrap()),want_rgb,
                "native TV arrow pixels phase{phase}({x},{y})");
            preserved+=usize::from(want==12);
        }}
        assert_eq!(preserved,80,"source color-key0 leaves80 background pixels");
    }
}

#[test]
fn teachy_tv_original_c_sprite_interpreter_and_grass_callbacks_match_928_rows() {
    let rows:Vec<Vec<&str>>=include_str!("../../../../../assets/recreation-teachy-tv/oracle/graphics-sprites-001/trace-a.csv").lines().skip(1).map(|s|s.split(',').collect()).collect();
    assert_eq!(rows.len(),928);
    let mut g=TeachyTvGraphics::new();let expected=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-sprites-001/pixels-a.rgb555");let mut offset=0;
    for row in rows {
        let n=|i:usize|row[i].parse::<i32>().unwrap();
        let(kind,case,callback)=(row[0],n(1),n(2));
        if callback==0 {
            g=TeachyTvGraphics::new();
            if kind=="host" {g.apply(GraphicsOp::Host{x:120,y:56,anim:case as u8,visible:true,restart_anim:true});}
            else {g.apply(GraphicsOp::Host{x:120,y:56,anim:0,visible:true,restart_anim:true});g.apply(GraphicsOp::SpawnGrass{x:120,y:64,mode:case!=0});}
        }
        if kind=="grass" {
            if callback==20 {g.apply(GraphicsOp::GrassMotion{dx:-1,dy:0,disabled:false});}
            if callback==64 {g.apply(GraphicsOp::GrassMotion{dx:-1,dy:0,disabled:true});}
        }
        g.apply(GraphicsOp::AnimateSprites);
        if kind=="host" {assert_eq!((i32::from(g.sprites.host.frame),g.sprites.host.flip),(n(3),n(4)!=0),"{row:?}");}
        else {
            let sprite=g.sprites.grass[0].as_ref();assert_eq!(sprite.is_some(),n(11)!=0,"alive {row:?}");
            if let Some(s)=sprite {
                assert_eq!((i32::from(s.frame),s.ended,i32::from(s.x),i32::from(s.y),s.split),
                    (n(3),n(7)!=0,n(8),n(9),n(10)!=0),"{row:?}");
            }
        }
        let mut out=vec![None;240*160];let height=if kind=="host"{32}else{16};
        if kind=="host" {let h=&g.sprites.host;g.obj(&mut out,HOST,HOST_PAL,h.frame as usize*8,16,32,0,0,h.flip,false,2);}
        else if let Some(s)=g.sprites.grass[0].as_ref(){g.obj(&mut out,GRASS,GRASS_PAL,s.frame as usize*4,16,16,0,0,false,false,2);}
        for y in 0..height {for x in 0..16 {
            let want=u16::from_le_bytes([expected[offset],expected[offset+1]]);offset+=2;
            assert_eq!(out[y*240+x].map(|p|p.0).unwrap_or(0x8000),want,"nativeOBJpixels {row:?} ({x},{y})");
        }}
    }
    assert_eq!(offset,expected.len());
}

#[test]
fn teachy_tv_slice_hblank_overwrites_route_hofs_without_shifting_host_oam() {
    let mut g=TeachyTvGraphics::new();g.apply(GraphicsOp::LoadAssets);g.apply(GraphicsOp::SetupWindows);
    g.apply(GraphicsOp::HideMenu);g.apply(GraphicsOp::Host{x:120,y:56,anim:0,visible:true,restart_anim:true});
    g.cpu.maps[1].fill(0);g.cpu.text_shown=false;
    for bg in 0..4{g.apply(GraphicsOp::ScheduleBgCopy(bg));}commit(&mut g);
    g.apply(GraphicsOp::MapScroll{x:32,y:40});let mut expected=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut expected,0,0);
    g.apply(GraphicsOp::MapScroll{x:-16,y:40});let before=g.debug_snapshot();let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
    g.draw_with_bg_scroll(&mut actual,0,0,Some(&[32;160]));
    for y in 0..160{for x in 0..240{assert_eq!(actual.get_pixel(x,y),expected.get_pixel(x,y),"({x},{y})");}}
    assert_eq!(g.debug_snapshot(),before);
}
