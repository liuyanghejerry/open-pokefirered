use super::*;

#[test]
fn portrait_callback_constructor_matches_complete_original_c_481280_rows() {
    let mut count = 0;
    for line in include_str!("../../../../assets/recreation-storage-roundtrip/oracle/summary-sprites/constructor.csv").lines().skip(1) {
        let v: Vec<u16> = line.split(',').map(|s|s.parse().unwrap()).collect();
        let clock = PortraitClock::new(v[0]!=0,v[1] as u8,v[2] as u8,v[3],v[4]);
        let kind = match clock.callback { Callback::Still=>0, Callback::Mon=>1, Callback::Egg=>2 };
        assert_eq!((kind,u16::from(clock.vigor)),(v[5],v[6]),"{line}");
        count += 1;
    }
    assert_eq!(count,481280);
}

#[test]
fn portrait_callbacks_match_original_c_all655360_clock_snapshots() {
    let mut id = u32::MAX;
    let mut clock = PortraitClock::new(false,0,0,0,0);
    let mut count = 0;
    for line in include_str!("../../../../assets/recreation-storage-roundtrip/oracle/summary-sprites/trace.csv").lines().skip(1) {
        let v: Vec<i32> = line.split(',').map(|s|s.parse().unwrap()).collect();
        if id != v[0] as u32 {
            id=v[0] as u32;
            clock=PortraitClock::new(v[1]!=0,v[2] as u8,v[3] as u8,v[4] as u16,v[5] as u16);
        }
        clock.tick();
        let kind = match clock.callback { Callback::Still=>0, Callback::Mon=>1, Callback::Egg=>2 };
        assert_eq!([kind,i32::from(clock.vigor),i32::from(clock.init_delay),i32::from(clock.anim_frame),
            i32::from(clock.bounces),i32::from(clock.pose().x),i32::from(clock.pose().y)],
            [v[7],v[8],v[9],v[10],v[11],v[12],v[13]],"{line}");
        count+=1;
    }
    assert_eq!(count,655360);
}

#[test]
fn species_direction_and_ball_selector_match_complete_original_functions() {
    let mut count=0;
    for line in include_str!("../../../../assets/recreation-storage-roundtrip/oracle/summary-sprites/species.csv").lines().skip(1) {
        let (species,flip)=line.split_once(',').unwrap();
        assert_eq!(no_flip(species),flip=="1","{species}");count+=1;
    }
    assert_eq!(count,386);
    let names=["poke","great","safari","ultra","master","net","dive","nest","repeat","timer","luxury","premier"];
    for line in include_str!("../../../../assets/recreation-storage-roundtrip/oracle/summary-sprites/balls.csv").lines().skip(1) {
        let (item,ball)=line.split_once(',').unwrap();let item=item.parse().unwrap();
        assert_eq!(ball_art(item,false),names[ball.parse::<usize>().unwrap()],"{line}");
        assert_eq!(ball_art(item,true),"poke","egg{line}");
    }
}

#[test]
fn source_species_directions_and_callback_offsets_reach_portrait_and_detail_icon_pixels() {
    use dotzuki_engine::render::{FrameBuffer,Rgba};
    use dotzuki_engine::render_config::RenderConfig;
    let icons=firered_data::IconDb::shared();
    let mut compared=0;
    for line in include_str!("../../../../assets/recreation-storage-roundtrip/oracle/summary-sprites/species.csv").lines().skip(1) {
        let (species,flip)=line.split_once(',').unwrap();let flip=flip=="0";
        if let Some(art)=icons.front_for(species,0x12345678) {
            let pose=PortraitPose{x:3,y:-4};
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            super::super::draw_mon_pic(&mut fb,species,0x12345678,false,pose);
            for y in 0..64usize {for x in 0..64usize {
                let i=(y*64+x)*4;if art[i+3]==0 {continue;}
                let out=((y+29)*240+31+if flip {63-x}else{x})*4;
                assert_eq!(&fb.data[out..out+4],&art[i..i+4],"portrait {species} {x},{y}");
            }}
            compared+=1;
        }
        if let Some(art)=icons.icon_for(species,0x12345678) {
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            super::super::draw_mon_icon(&mut fb,species,0x12345678);
            for y in 0..32usize {for x in 0..32usize {
                let i=(y*32+x)*4;if art[i+3]==0 {continue;}
                let out=((y+16)*240+8+if flip {31-x}else{x})*4;
                assert_eq!(&fb.data[out..out+4],&art[i..i+4],"icon {species} {x},{y}");
            }}
        }
    }
    assert!(compared>=380,"complete available species portraits {compared}");
}

#[test]
fn original_ball_item_selection_reaches_source_art_and_obj_fade() {
    use dotzuki_engine::render::{FrameBuffer,Rgba};
    use dotzuki_engine::render_config::RenderConfig;
    let mut text=super::super::tests::page_text();
    let names=["poke","great","safari","ultra","master","net","dive","nest","repeat","timer","luxury","premier"];
    for line in include_str!("../../../../assets/recreation-storage-roundtrip/oracle/summary-sprites/balls.csv").lines().skip(1) {
        let (item,ball)=line.split_once(',').unwrap();text.pokeball=item.parse().unwrap();
        for egg in [false,true] {
            text.is_egg=egg;
            let art=firered_data::battle_balls::frame(names[if egg {0}else{ball.parse().unwrap()}],0);
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            super::super::draw_ball_mark(&mut fb,&text);
            for y in 0..16usize {for x in 0..16usize {
                let i=(y*16+x)*4;let out=((y+80)*240+x+98)*4;
                assert_eq!(&fb.data[out..out+4],&art[i..i+4],"ball{item} egg{egg} {x},{y}");
            }}
        }
    }
    text.is_egg=false;text.pokeball=1;
    let mut base=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
    super::super::draw(&mut base,"CHARMANDER",0,&text,super::super::Page::Info);
    let mut fade=crate::fade::PaletteFade::begin(0,0,16,crate::fade::FadeColor::Black,false);
    fade.tick();fade.tick();assert_ne!(fade.bg_coeff(),fade.obj_coeff());
    let mut faded=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
    super::super::draw_palette_faded(&mut faded,"CHARMANDER",0,&text,super::super::Page::Info,&fade);
    let art=firered_data::battle_balls::frame("master",0);
    for y in 0..16usize {for x in 0..16usize {
        let i=(y*16+x)*4;if art[i+3]==0 {continue;}
        let expected=crate::fade::blend_rgb(Rgba::new(art[i],art[i+1],art[i+2],255),fade.color(),fade.obj_coeff());
        assert_eq!(faded.get_pixel((x+98) as u32,(y+80) as u32),Some(expected));
    }}
}

#[test]
fn shiny_background_banks_follow_original_load_callback_without_recolouring_obj() {
    use dotzuki_engine::render::{FrameBuffer,Rgba};
    use dotzuki_engine::render_config::RenderConfig;
    use firered_data::summary as sm;
    for line in include_str!("../../../../assets/recreation-storage-roundtrip/oracle/summary-palette/palette.csv").lines().skip(1) {
        let v:Vec<usize>=line.split(',').map(|n|n.parse().unwrap()).collect();
        if v[3]!=1 {continue;}
        for map in [sm::page_info_map(),sm::page_skills_map(),sm::page_moves_map(),
            sm::page_moves_info_map(),sm::moves_backdrop_map(false),sm::moves_backdrop_map(true)] {
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            super::super::blit_map_palette(&mut fb,map,v[0]!=0 && v[1]==0);
            let tiles=sm::bg_tiles();let pal=sm::bg_pal();
            for y in 0..160usize {for x in 0..240usize {
                let (tile,hf,vf,bank)=sm::entry(map,x/8,y/8);
                let (sx,sy)=(if hf {7-x%8}else{x%8},if vf {7-y%8}else{y%8});
                let nib=usize::from(tiles[tile*64+sy*8+sx]);
                let index=match bank {0=>v[4]+nib,1=>v[5]+nib,_=>bank*16+nib};
                let expected=if nib==0 {&[0,0,0,0]}else{&pal[index*4..index*4+4]};
                let out=(y*240+x)*4;assert_eq!(&fb.data[out..out+4],expected,"{line} {x},{y}");
            }}
        }
    }
}

#[test]
fn generic_info_flip_keeps_source_mon_with_live_portrait_and_real_owner_memo() {
    use dotzuki_engine::render::{FrameBuffer,Rgba};
    use dotzuki_engine::render_config::RenderConfig;
    use super::super::{GenericPageView,Page};
    let mut cached=super::super::tests::page_text();
    cached.trainer_memo=Some(super::super::memo::Memo::new(false,88,4,5,false));
    let mut live=cached.clone();
    live.trainer_memo=Some(super::super::memo::Memo::new(true,88,4,5,false));
    live.portrait_pose=PortraitPose{x:0,y:-5};
    let mut view=GenericPageView::new_generic(Page::Skills,Page::Info,true,&cached);
    for step in 0..10 {view.apply_generic_step(step,&cached);view.commit_vblank();}
    view.set_generic_slide(0,0);
    let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
    view.draw(&mut actual,"CHARMANDER",0,&live);
    let mut expected=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
    super::super::draw(&mut expected,"CHARMANDER",0,&live,Page::Info);
    for y in 112..160usize {for x in 0..240usize {
        let i=(y*240+x)*4;assert_eq!(&actual.data[i..i+4],&expected.data[i..i+4],"memo at{x},{y}");
    }}
    for y in 32..100usize {for x in 28..92usize {
        let i=(y*240+x)*4;assert_eq!(&actual.data[i..i+4],&expected.data[i..i+4],"portrait at{x},{y}");
    }}
}
