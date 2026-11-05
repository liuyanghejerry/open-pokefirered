use super::*;
use dotzuki_engine::{render::Rgba,render_config::RenderConfig};

fn frame() -> FrameBuffer {FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK)}
fn screen(rows: &[(String,u16)],cursor: usize) -> PouchScreen<'_> {
    PouchScreen {rows,cursor,description:"",menu:None,message:None,quantity:None,yes_no:None}
}
fn berries() -> Vec<(String,u16)> {
    ["CHERI_BERRY","CHESTO_BERRY","PECHA_BERRY","RAWST_BERRY","ASPEAR_BERRY",
        "LEPPA_BERRY","ORAN_BERRY","PERSIM_BERRY","LUM_BERRY","SITRUS_BERRY"]
        .into_iter().map(|s|(s.to_owned(),1)).collect()
}

#[test]
fn original_gender_background_and_centered_sprite_reach_the_field_pouch() {
    let rows=vec![("ORAN_BERRY".to_owned(),1)];
    let art=firered_data::berry_pouch::pouch();
    for (female,bg) in [
        (false,include_bytes!("../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/berry-male.rgba").as_slice()),
        (true,include_bytes!("../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/berry-female.rgba").as_slice()),
    ] {
        let mut fb=frame();let sprites=new_sprites(&rows,0,0);
        draw_owned(&mut fb,&screen(&rows,0),&sprites,0,female,0,0);
        // Original CreateSprite takes a center; all opaque art pixels are inside
        // (8,44)..(72,108), clear of every text window and item icon.
        let mut sprite_pixels=0;
        for y in 0..64 {for x in 0..64 {
            let a=(y*64+x)*4;let p=((44+y)*240+8+x)*4;
            if art[a+3]!=0 {assert_eq!(&fb.data[p..p+4],&art[a..a+4]);sprite_pixels+=1;}
        }}
        assert!(sprite_pixels>500);
        for y in 28..44 {for x in 0..80 {
            let at=(y*240+x)*4;assert_eq!(&fb.data[at..at+4],&bg[at..at+4],"gender {female} ({x},{y})");
        }}
    }
}

#[test]
fn berry_descriptions_use_original_latin_advances_and_window_bounds() {
    use firered_data::LatinFont;
    const PAL: &[u8]=include_bytes!("../../../../assets/recreation-storage-items/effects/baggraphics/assets/standard_menu_palette.gbapal");
    const BG: &[u8]=include_bytes!("../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/berry-male.rgba");
    let db=firered_data::ItemDb::shared();
    // Independent glyph composition of the original encoded descriptions.
    // The Latin branch ignores the template's letterSpacing=2 (RenderText).
    for item in 133..=175u16 {
        let name=&db.iter().nth(item as usize).unwrap().name;
        let rows=vec![(name.to_owned(),1)];let mut fb=frame();
        draw_owned(&mut fb,&screen(&rows,0),&new_sprites(&rows,0,0),0,false,0,0);
        let mut expected=BG.to_vec();let (mut x,mut y)=(0usize,2usize);
        for &code in crate::storage_item_icons::item_description(item) {
            if code==255 {break;}
            if code==254 {x=0;y+=14;continue;}
            assert_ne!(code,252,"description control requires an explicit oracle branch");
            let width=LatinFont::width(u16::from(code)) as usize;
            for dy in 0..14 {for dx in 0..width {
                let shade=LatinFont::shade(u16::from(code),dx,dy);
                if !matches!(shade,1|2)||x+dx>=200||y+dy>=32 {continue;}
                let color=u16::from_le_bytes([PAL[shade as usize*2],PAL[shade as usize*2+1]]);
                let rgb=[0,5,10].map(|shift|{let c=((color>>shift)&31) as u8;(c<<3)|(c>>2)});
                let at=((128+y+dy)*240+40+x+dx)*4;
                expected[at..at+3].copy_from_slice(&rgb);
            }}
            x+=width;
        }
        for y in 128..160 {let start=(y*240+40)*4;let end=(y*240+240)*4;
            assert_eq!(&fb.data[start..end],&expected[start..end],"item {item}, row {y}");
        }
    }
}

#[test]
fn original_pouch_affine_actor_survives_continuous_cursor_input() {
    let rows=berries();let mut sprites=new_sprites(&rows,0,0);
    for _ in 0..3 {sprites.animate();}
    sprites.refresh_pouch(134,true,true);
    let mut pictures=Vec::new();
    for i in 0..15 {
        if i==5 {sprites.refresh_pouch(135,true,true);} // unfinished shake is not restarted
        sprites.animate();let mut fb=frame();
        draw_owned(&mut fb,&screen(&rows,if i<5 {1} else {2}),&sprites,0,false,0,0);
        pictures.push((44..108).flat_map(|y|fb.data[(y*240+8)*4..(y*240+72)*4].to_vec()).collect::<Vec<_>>());
    }
    let mut settled=frame();draw_owned(&mut settled,&screen(&rows,2),&new_sprites(&rows,2,0),0,false,0,0);
    let settled=(44..108).flat_map(|y|settled.data[(y*240+8)*4..(y*240+72)*4].to_vec()).collect::<Vec<_>>();
    assert_ne!(pictures[0],pictures[1]); // -2 then -4, not the removed -2,-2 approximation
    assert_eq!(pictures[11],settled);
    assert_eq!(pictures[14],settled);
}

#[test]
fn pouch_context_windows_keep_the_sprite_clear_and_mask_list_arrows() {
    let rows=berries();let mut s=screen(&rows,3);s.menu=Some(0);
    s.message=Some(PouchMessage {window:6,lines:[vec![PouchPiece::Label,PouchMessage::text(" is")],vec![PouchMessage::text("selected.")]]});
    let mut sprites=new_sprites(&rows,3,0);sprites.refresh_pouch(136,false,false);
    let mut a=frame();draw_owned(&mut a,&s,&sprites,0,false,0,0);
    for _ in 0..10 {sprites.animate();}
    let mut b=frame();draw_owned(&mut b,&s,&sprites,0,false,0,10);
    assert_eq!(a.data,b.data,"context has no live list arrows or unsolicited initial shake");
    // Same window geometry under two user frame choices, with actual distinct frame tiles.
    let mut c=frame();draw_owned(&mut c,&s,&sprites,0,false,9,10);
    assert_ne!(c.data,b.data);
}
