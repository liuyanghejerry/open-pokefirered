use super::*;

const TRACE:&str=include_str!("../../../../assets/recreation-story-coverage/effects/hof/oracle-expanded-002/trace.csv");

fn trainer()->TrainerInfo {TrainerInfo{name:"LEAF".into(),tid:0x1234abcd,female:true,hours:12,minutes:34}}
fn team(count:usize)->HallOfFameTeam {
    let dex=firered_data::Pokedex::shared();
    let party=(0..count).map(|_|firered_data::Mon::new(dex,"PIKACHU",50,&["THUNDERBOLT"])).collect::<Vec<_>>();
    HallOfFameTeam::from_party(&party,dex)
}

#[test]
fn hof_ui_mon_arrival_matches_complete_original_sprite_callback() {
    let mut current=None;let mut sprite=None;let mut rows=0;
    for line in TRACE.lines().filter(|s|s.starts_with("M,")) {
        let v=line.split(',').skip(1).map(|s|s.parse::<i32>().unwrap()).collect::<Vec<_>>();
        if current!=Some((v[0],v[1])) {
            current=Some((v[0],v[1]));let p=if v[0]==0 {FULL[v[1]as usize]}else{HALF[v[1]as usize]};
            sprite=Some(MonSprite{x:p[0],y:p[1],dst:(p[2],p[3]),arrived:false,behind:false,tint:0});
        }
        let s=sprite.as_mut().unwrap();s.tick();
        assert_eq!((i32::from(s.x),i32::from(s.y),i32::from(s.arrived)),(v[3],v[4],v[5]),"{line}");rows+=1;
    }
    assert_eq!(rows,288);
}

#[test]
fn hof_ui_confetti_physical_slots_and_rng_match_complete_original_c() {
    let mut current_seed=None;let mut screen=None;let mut rng=EncounterRng::from_native_state(0);
    let input=InputState::new();let mut frames=0;let mut particles=0;
    for line in TRACE.lines().filter(|s|s.starts_with("G,")||s.starts_with("P,")) {
        let v=line.split(',').collect::<Vec<_>>();let seed=v[1].parse::<u32>().unwrap();
        if v[0]=="G" {
            if current_seed!=Some(seed) {
                current_seed=Some(seed);let mut s=HallOfFameScreen::new(team(6),trainer());
                s.phase=Phase::Confetti;s.counter=400;s.bg_visible=true;screen=Some(s);rng=EncounterRng::from_native_state(seed);
            }
            let s=screen.as_mut().unwrap();assert!(s.tick(&input,&mut rng).is_none());
            assert_eq!(rng.state(),v[3].parse::<u32>().unwrap(),"{line}");
            assert_eq!(s.confetti.len(),v[5].parse::<usize>().unwrap(),"{line}");frames+=1;
        } else {
            assert_eq!(v[0],"P");let s=screen.as_ref().unwrap();let slot=v[3].parse::<u8>().unwrap();
            let p=s.confetti.iter().find(|p|p.slot==slot).unwrap_or_else(||panic!("missing source slot: {line}"));
            let got=[p.x,p.y,p.x2,p.y2,p.angle,i16::from(p.fast),i16::from(p.image)];
            let want=v[4..].iter().map(|x|x.parse::<i16>().unwrap()).collect::<Vec<_>>();
            assert_eq!(got.as_slice(),want.as_slice(),"{line}");particles+=1;
        }
    }
    assert_eq!(frames,2080);assert!(particles>20000);
}

#[test]
fn hof_ui_prepare_and_real_write_are_separate_original_task_callbacks() {
    let mut s=HallOfFameScreen::new(team(1),trainer());s.phase=Phase::InitSave;
    let input=InputState::new();let mut rng=EncounterRng::from_native_state(0);
    let mut prepares=0;let mut saves=0;let mut save_sounds=0;let mut rows=0;
    for line in TRACE.lines().filter(|s|s.starts_with("B,")) {
        let v=line.split(',').skip(1).map(|s|s.parse::<i32>().unwrap()).collect::<Vec<_>>();
        match s.tick(&input,&mut rng) {
            Some(Action::PrepareSave)=>{prepares+=1;assert_eq!(s.dialog,Dialog::Saving);},
            Some(Action::Save)=>{saves+=1;s.save_completed(Ok(()));},None=>{},other=>panic!("{other:?}"),
        }
        save_sounds+=s.take_audio().iter().filter(|a|matches!(a,AudioCue::PlaySe(_))).count();
        let phase=if s.phase==Phase::TrySave {1}else{2};
        assert_eq!((phase,prepares,saves,save_sounds as i32,s.counter as i32),(v[1],v[3],v[4],v[5],v[6]),"{line}");rows+=1;
    }
    assert_eq!(rows,3);
}

#[test]
fn hof_ui_save_ack_freezes_tasks_failure_requires_a_then_resumes_same_delay() {
    let mut s=HallOfFameScreen::new(team(1),trainer());s.phase=Phase::TrySave;
    let mut rng=EncounterRng::from_native_state(3);let mut input=InputState::new();
    assert_eq!(s.tick(&input,&mut rng),Some(Action::Save));assert_eq!(s.counter,32);
    for _ in 0..100 {assert!(s.tick(&input,&mut rng).is_none());}assert_eq!(s.counter,32);
    s.save_completed(Err("private write denied".into()));assert_eq!(s.failed.as_ref().unwrap().state,0);
    assert!(s.take_audio().contains(&AudioCue::PlaySe(firered_data::sfx::id_of("SE_SAVE").unwrap())));
    for state in 1..=5 {assert!(s.tick(&input,&mut rng).is_none());assert_eq!(s.failed.as_ref().unwrap().state,state);}
    assert_eq!(s.tick(&input,&mut rng),Some(Action::RetrySave{max_attempts:3}));
    for _ in 0..30 {assert!(s.tick(&input,&mut rng).is_none());}assert_eq!(s.counter,32);
    s.save_completed(Err("all three real attempts failed".into()));assert_eq!(s.failed.as_ref().unwrap().outcome,Some(false));
    for _ in 0..100 {s.tick(&input,&mut rng);}assert_eq!(s.failed.as_ref().unwrap().state,6);
    input.begin_frame();input.press(GbButton::B);s.tick(&input,&mut rng);assert_eq!(s.failed.as_ref().unwrap().state,6);
    input.begin_frame();input.release(GbButton::B);input.press(GbButton::A);s.tick(&input,&mut rng);assert_eq!(s.failed.as_ref().unwrap().state,7);
    input.begin_frame();input.release(GbButton::A);s.tick(&input,&mut rng);assert_eq!(s.failed.as_ref().unwrap().state,8);
    s.tick(&input,&mut rng);assert!(s.failed.is_none());assert_eq!(s.counter,32);
    assert_eq!(s.take_audio(),vec![AudioCue::BgmVolume(128),AudioCue::BgmVolume(256)]);
    s.tick(&input,&mut rng);assert_eq!(s.counter,31);
}

#[test]
fn hof_ui_full_ceremony_only_requests_one_save_and_a_delayed_credits_handoff() {
    for count in [1,3,6] {
        let mut s=HallOfFameScreen::new(team(count),trainer());let mut rng=EncounterRng::from_native_state(0x31415926);
        let mut input=InputState::new();let mut saves=0;let mut prepares=0;let mut prepare_frame=0;let mut cries=0;let mut reached=false;
        for frame in 0..4000 {
            s.set_play_time(12,35);
            match s.tick(&input,&mut rng) {
                Some(Action::PrepareSave)=>{prepares+=1;prepare_frame=frame;assert_eq!(s.dialog,Dialog::Saving);},
                Some(Action::Save)=>{saves+=1;assert_eq!(frame,prepare_frame+1,"source InitTeamSaveData precedes TrySave callback");s.save_completed(Ok(()));},
                None=>{},other=>panic!("early handoff {other:?}"),
            }
            cries+=s.take_audio().iter().filter(|a|matches!(a,AudioCue::Cry(_))).count();
            if s.phase==Phase::ExitInput {reached=true;assert!(frame>800);break;}
        }
        assert!(reached);assert_eq!(prepares,1);assert_eq!(saves,1);assert_eq!(cries,count);assert_eq!(s.printed_play_time,(12,35));
        assert_eq!(s.trainer_x,Some(192));assert!(s.sprites[..count].iter().all(|s|s.is_some_and(|s|s.arrived&&s.behind&&s.tint==12)));
        s.set_play_time(12,36);assert_eq!(s.printed_play_time,(12,35),"already printed trainer time stays frozen");
        for _ in 0..20 {assert!(s.tick(&input,&mut rng).is_none());}assert_eq!(s.phase,Phase::ExitInput);
        input.begin_frame();input.press(GbButton::B);assert!(s.tick(&input,&mut rng).is_none());assert_eq!(s.phase,Phase::ExitInput);
        input.begin_frame();input.release(GbButton::B);input.press(GbButton::A);assert!(s.tick(&input,&mut rng).is_none());assert_eq!(s.phase,Phase::ExitPalette);
        input.begin_frame();input.release(GbButton::A);assert!(s.tick(&input,&mut rng).is_none());
        let mut waits=0;while s.phase!=Phase::Done&&waits<500 {if let Some(a)=s.tick(&input,&mut rng) {assert_eq!(a,Action::Credits);}waits+=1;}
        assert_eq!(s.phase,Phase::Done);assert!(waits>70,"delay8 source fade is not instant");
    }
}

#[test]
fn hof_ui_frame_uses_original_bg_egg_and_trainer_assets_and_failure_palette() {
    use dotzuki_engine::render_config::RenderConfig;
    let mut s=HallOfFameScreen::new(team(1),trainer());s.bg_visible=true;
    let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);s.draw(&mut fb);
    assert_eq!(fb.get_pixel(100,80),Some(HallOfFameScreen::pal(BG_PAL,2)));
    assert_eq!(fb.get_pixel(100,81),Some(HallOfFameScreen::pal(BG_PAL,4)));
    assert_ne!(fb.get_pixel(100,0),fb.get_pixel(100,80),"source BG1 darkens the border");
    assert_eq!(BG_TILES.len(),2048);assert_eq!(CONFETTI.len(),17*256);assert_eq!(EGG.len(),64*64*4);
    s.failed=Some(SaveFailure{state:5,outcome:None,awaiting_retry:false});s.draw(&mut fb);
    assert_eq!(fb.get_pixel(0,0),Some(HallOfFameScreen::pal(FAILED_PAL,0)));
    assert_eq!(fb.get_pixel(9,41),Some(HallOfFameScreen::pal(FAILED_PAL,1)));
    if let Ok(out)=std::env::var("HOF_UI_DUMP_DIR") {
        let out=std::path::Path::new(&out);std::fs::create_dir_all(out).unwrap();
        std::fs::write(out.join("save-failed.rgba"),&fb.data).unwrap();
        s.failed=None;s.dialog=Dialog::Saving;s.draw(&mut fb);std::fs::write(out.join("saving.rgba"),&fb.data).unwrap();
        s.dialog=Dialog::Mon;s.sprites[0]=Some(MonSprite{x:120,y:64,dst:(120,64),arrived:true,behind:false,tint:0});
        s.draw(&mut fb);std::fs::write(out.join("mon.rgba"),&fb.data).unwrap();
        s.dialog=Dialog::Welcome;s.draw(&mut fb);std::fs::write(out.join("welcome.rgba"),&fb.data).unwrap();
        s.dialog=Dialog::League;s.trainer_x=Some(192);s.trainer_info=true;s.border_b=16;s.draw(&mut fb);std::fs::write(out.join("trainer.rgba"),&fb.data).unwrap();
    }
}

#[test]
fn hof_ui_english_save_and_champion_dialog_pixels_follow_original_c_pen_trace() {
    use dotzuki_engine::render_config::RenderConfig;
    use firered_data::font::{LatinFont,GLYPH_H,GLYPH_W};
    // This source fixture executes the original newline/advance branches with
    // its own Latin widths, strings and charmap. Paint each glyph at its C pen
    // position: this fails if the renderer incorrectly adds English spacing1.
    const PENS:&str=include_str!("../../../../assets/recreation-story-coverage/effects/hof/oracle-text-001/trace.csv");
    for(message,dialog)in [Dialog::Saving,Dialog::League].into_iter().enumerate() {
        let mut screen=HallOfFameScreen::new(team(1),trainer());screen.bg_visible=true;
        let mut expected=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
        screen.draw(&mut expected);screen.dialog_frame(&mut expected);
        let mut glyphs=0;
        for line in PENS.lines().filter(|line|line.starts_with(&format!("G,{message},"))) {
            let row=line.split(',').skip(2).map(|s|s.parse::<u16>().unwrap()).collect::<Vec<_>>();
            let(code,x,y,advance)=(row[0],row[1],row[2],row[3]);
            assert_eq!(LatinFont::width(code),usize::from(advance),"source glyph metrics: {line}");
            for gy in 0..GLYPH_H {for gx in 0..GLYPH_W {
                let color=match LatinFont::shade(code,gx,gy) {
                    1=>HallOfFameScreen::pal(DIALOG_PAL,2),
                    2=>HallOfFameScreen::pal(DIALOG_PAL,3),_=>continue,
                };
                let(px,py)=(usize::from(x)+gx,usize::from(y)+gy);
                if px<240&&py<160 {expected.set_pixel(px as u32,py as u32,color);}
            }}
            glyphs+=1;
        }
        assert_eq!(glyphs,32,"both complete original strings are covered");
        screen.dialog=dialog;let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);screen.draw(&mut actual);
        assert_eq!(actual.data,expected.data,"dialog {message}: source C pen pixels");
    }
}

#[test]
fn hof_ui_portraits_match_original_native_palettes_and_deoxys_second_frame() {
    use dotzuki_engine::render_config::RenderConfig;
    const PIKACHU:&[u8]=include_bytes!("../../../../assets/recreation-story-coverage/effects/hof/oracle-portraits-001/pikachu-normal.rgba");
    const PIKACHU_SHINY:&[u8]=include_bytes!("../../../../assets/recreation-story-coverage/effects/hof/oracle-portraits-001/pikachu-shiny.rgba");
    const DEOXYS_FRONT:&[u8]=include_bytes!("../../../../assets/recreation-story-coverage/effects/hof/oracle-portraits-001/deoxys-normal.rgba");
    const DEOXYS_SHINY:&[u8]=include_bytes!("../../../../assets/recreation-story-coverage/effects/hof/oracle-portraits-001/deoxys-shiny.rgba");
    const RED:&[u8]=include_bytes!("../../../../assets/recreation-story-coverage/effects/hof/oracle-portraits-001/red.rgba");
    const LEAF:&[u8]=include_bytes!("../../../../assets/recreation-story-coverage/effects/hof/oracle-portraits-001/leaf.rgba");
    fn compare(screen:&HallOfFameScreen,source:&[u8],origin:(u32,u32),label:&str) {
        let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);screen.draw(&mut actual);
        let mut background=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
        let mut bare=HallOfFameScreen::new(team(1),trainer());bare.bg_visible=true;bare.draw(&mut background);
        let mut opaque=0;
        for y in 0..64u32 {for x in 0..64u32 {
            let p=((y*64+x)*4)as usize;
            let expected=if source[p+3]==0 {background.get_pixel(origin.0+x,origin.1+y).unwrap()}else{
                opaque+=1;Rgba::new(source[p],source[p+1],source[p+2],source[p+3])
            };
            assert_eq!(actual.get_pixel(origin.0+x,origin.1+y),Some(expected),"{label} original PNG/PAL pixel {x},{y}");
        }}
        assert!(opaque>400,"a full original portrait was compared");
    }
    for(species,shiny,source)in [("PIKACHU",false,PIKACHU),("PIKACHU",true,PIKACHU_SHINY),("DEOXYS",false,DEOXYS_FRONT),("DEOXYS",true,DEOXYS_SHINY)] {
        let dex=firered_data::Pokedex::shared();
        let mon=firered_data::Mon::new(dex,species,70,&["TACKLE"]);
        let mut record=HallOfFameTeam::from_party(&[mon],dex);
        record.mons[0].ot_id=0;record.mons[0].personality=if shiny {0}else{8};
        let mut screen=HallOfFameScreen::new(record,trainer());screen.bg_visible=true;
        screen.sprites[0]=Some(MonSprite{x:120,y:64,dst:(120,64),arrived:true,behind:false,tint:0});
        compare(&screen,source,(88,32),&format!("{species} shiny={shiny}"));
    }
    for(female,source)in [(false,RED),(true,LEAF)] {
        let mut info=trainer();info.female=female;
        let mut screen=HallOfFameScreen::new(team(1),info);screen.bg_visible=true;screen.trainer_x=Some(120);
        compare(&screen,source,(88,40),if female {"LEAF"}else{"RED"});
    }
}
