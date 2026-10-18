use super::*;
use firered_data::mystery_gift_native::calc_crc16;

fn save()->SaveState {
    let mut save=crate::game::FireRedGame::new("PalletTown").unwrap().to_save();
    save.flags.push("FLAG_SYS_MYSTERY_GIFT_ENABLED".into());
    save.mystery_gift=Some(MysteryGiftSave876::cleared());save.ram_script=Some(RamScript1004::cleared());save
}
fn card_menu()->MysteryGiftMenu {
    let mut save=save();Wc3Receipt::parse(AURORA).unwrap().receive(save.mystery_gift.as_mut().unwrap(),save.ram_script.as_mut().unwrap());
    MysteryGiftMenu::new(Box::new(save))
}
fn tick(menu:&mut MysteryGiftMenu,input:&InputState)->bool {
    let input=crate::game::read_keys(input);
    menu.tick_owned(&input,false,|_|panic!("viewing cards/news must not write a save"))
}
fn key(menu:&mut MysteryGiftMenu,button:GbButton) {
    let list=matches!(menu.phase(),Phase::Top|Phase::Source|Phase::Carrier|Phase::CardOptions);
    let mut input=InputState::new();input.press(button);tick(menu,&input);
    if list {tick(menu,&InputState::new());}
}
fn ready(menu:&mut MysteryGiftMenu) {
    for _ in 0..1200 {if menu.ready(){return;}tick(menu,&InputState::new());}
    panic!("native menu owner did not reach input readiness: {:?}",menu.native_snapshot());
}

#[test]
fn original_setup_has_four_callbacks_and_installs_vblank_before_menu_input() {
    let mut menu=card_menu();
    assert!(!menu.ready());
    let initial=menu.native_snapshot();assert_eq!((initial.callback,initial.setup_state),(0,0));
    assert!(!initial.vblank_enabled);assert_eq!(initial.bg_enabled,[false;4]);
    for state in 1..=3 {tick(&mut menu,&InputState::new());let snapshot=menu.native_snapshot();assert_eq!(snapshot.setup_state,state);assert!(!menu.ready());}
    tick(&mut menu,&InputState::new());let snapshot=menu.native_snapshot();
    assert_eq!(snapshot.callback,1);assert!(snapshot.vblank_enabled);assert_eq!(snapshot.bg_enabled,[true,false,false,true]);
    ready(&mut menu);assert_eq!(menu.phase(),Phase::Top);
}

fn source_states(direction:u8)->Vec<(u8,bool,[bool;3],usize,usize)> {
    include_str!("../../../assets/recreation-mystery-gift/native/ui/oracle/card-lifecycle.trace")
        .lines().filter(|line|line.starts_with("state ")).filter_map(|line| {
            let r:Vec<u16>=line.split_whitespace().skip(1).map(|s|s.parse().unwrap()).collect();
            if r[1]!=u16::from(direction)||r[2]==r[3] {return None;}
            Some((r[3] as u8,r[5]!=0,[r[6]!=0,r[7]!=0,r[8]!=0],r[9] as usize,r[10] as usize))
        }).collect()
}
fn summary(s:&NativeSnapshot)->(u8,bool,[bool;3],usize,usize) {
    (s.gift_state,s.palette_transfer_disabled,[s.bg_enabled[0],s.bg_enabled[1],s.bg_enabled[2]],s.card_window_count,s.card_sprite_count)
}

#[test]
fn card_enter_original_c_state_channels_and_input_wait_until_real_fade_finishes() {
    let mut menu=card_menu();ready(&mut menu);key(&mut menu,GbButton::A);
    assert!(!menu.ready());assert_eq!(menu.native_snapshot().task_state,18); // MG_STATE_LOAD_GIFT
    let mut previous=menu.native_snapshot().gift_state;let mut observed=vec![];
    for frame in 0..1200 {
        if menu.ready(){break;}
        let mut input=InputState::new();input.press(if frame%2==0{GbButton::A}else{GbButton::B});tick(&mut menu,&input);
        let snapshot=menu.native_snapshot();
        if snapshot.gift_state!=previous {observed.push(summary(&snapshot));previous=snapshot.gift_state;}
    }
    assert!(menu.ready());assert_eq!(menu.phase(),Phase::Card,"input while entering/fading may not reopen or exit the card");
    assert_eq!(observed,source_states(0),"dispatch/window/palette/BG/sprite channels from frozen original WonderCard_Enter");
    let final_state=menu.native_snapshot();assert!(!final_state.palette_active);assert_eq!(final_state.task_state,20);
}

#[test]
fn card_enter_waits_on_actual_dma_completion_before_palette_and_text_ownership() {
    let mut menu=card_menu();ready(&mut menu);menu.native_hold_dma(true);key(&mut menu,GbButton::A);
    for _ in 0..600 {tick(&mut menu,&InputState::new());}
    let blocked=menu.native_snapshot();assert_eq!(blocked.gift_state,3);assert!(blocked.dma_busy);
    assert!(!blocked.palette_transfer_disabled);assert!(!menu.ready());assert_eq!(blocked.card_window_count,3);
    menu.native_hold_dma(false);ready(&mut menu);
    assert_eq!(menu.phase(),Phase::Card);assert!(!menu.native_snapshot().dma_busy);
}

#[test]
fn original_window_copy_is_pending_until_next_vblank_and_draw_does_not_flush_it() {
    let mut menu=card_menu();ready(&mut menu);key(&mut menu,GbButton::A);
    for _ in 0..1200 {if menu.native_snapshot().gift_state==6 {break;}tick(&mut menu,&InputState::new());}
    let pending=menu.native_snapshot();assert_eq!(pending.gift_state,6);
    assert_ne!(pending.cpu_window_hash,pending.vram_window_hash,"DrawCardWindow queues COPYWIN_FULL; render is not VBlank");
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),dotzuki_engine::render::Rgba::BLACK);
    menu.draw(&mut fb);menu.draw(&mut fb);assert_eq!(menu.native_snapshot(),pending);
    tick(&mut menu,&InputState::new());let committed=menu.native_snapshot();
    assert_eq!(committed.cpu_window_hash,committed.vram_window_hash);
}

#[test]
fn card_exit_original_c_channels_finish_fades_windows_sprites_before_reopening_top() {
    let mut menu=card_menu();ready(&mut menu);key(&mut menu,GbButton::A);ready(&mut menu);key(&mut menu,GbButton::B);
    assert!(!menu.ready());assert!(menu.native_snapshot().exiting_gift);
    let mut previous=menu.native_snapshot().gift_state;let mut observed=vec![];
    for _ in 0..1200 {
        tick(&mut menu,&InputState::new());let snapshot=menu.native_snapshot();
        if snapshot.gift_state!=previous {observed.push(summary(&snapshot));previous=snapshot.gift_state;}
        if !snapshot.exiting_gift {break;}
    }
    assert_eq!(observed,source_states(1),"frozen WonderCard_Exit, including removing windows before destroying sprites");
    ready(&mut menu);assert_eq!(menu.phase(),Phase::Top);
    let snapshot=menu.native_snapshot();assert_eq!(snapshot.card_window_count,0);assert_eq!(snapshot.card_sprite_count,0);
}

fn news_menu()->MysteryGiftMenu {
    let mut save=save();let gift=save.mystery_gift.as_mut().unwrap();let news=&mut gift.0[4..0x1c0];
    news.fill(255);news[..4].copy_from_slice(&[1,0,0,2]);
    for line in 0..9 {news[44+line*40]=0xbb+line as u8;}
    let crc=u32::from(calc_crc16(news));gift.0[..4].copy_from_slice(&crc.to_le_bytes());
    MysteryGiftMenu::new(Box::new(save))
}
#[test]
fn news_scroll_uses_original_two_pixels_eight_callbacks_and_ignores_a_b_mid_scroll() {
    let mut menu=news_menu();ready(&mut menu);key(&mut menu,GbButton::Down);key(&mut menu,GbButton::A);ready(&mut menu);
    assert_eq!(menu.phase(),Phase::Card);key(&mut menu,GbButton::Down);
    let start=menu.native_snapshot();assert!(start.news_scrolling);assert_eq!(start.news_scroll_pixels,0);
    for frame in 1..=8 {
        let mut input=InputState::new();input.press(if frame%2==0{GbButton::A}else{GbButton::B});tick(&mut menu,&input);
        let snapshot=menu.native_snapshot();assert_eq!(snapshot.news_scroll_pixels,frame*2);
        assert_eq!(menu.phase(),Phase::Card);assert_eq!(snapshot.news_scrolling,frame<8);
    }
    assert_eq!(menu.native_snapshot().news_scroll_offset,1);
    key(&mut menu,GbButton::Down);assert!(!menu.native_snapshot().news_scrolling,"only body row8 is populated; row9 is EOS");
    key(&mut menu,GbButton::Up);for _ in 0..8 {tick(&mut menu,&InputState::new());}
    assert_eq!(menu.native_snapshot().news_scroll_pixels,0);
}

#[test]
fn original_exit_task_then_cleanup_callback_precede_title_handoff() {
    let mut menu=card_menu();ready(&mut menu);
    let mut input=InputState::new();input.press(GbButton::B);
    assert!(!tick(&mut menu,&input),"MAIN_MENU input sets MG_STATE_EXIT, does not run its body in the same switch");
    assert_eq!(menu.native_snapshot().task_state,1,"DoMysteryGiftListMenu clears the selection first");
    assert!(!tick(&mut menu,&InputState::new()));
    assert_eq!(menu.native_snapshot().task_state,37);
    assert!(!tick(&mut menu,&InputState::new()),"EXIT installs cleanup callback for the following frame");
    assert_eq!(menu.native_snapshot().callback,2);
    assert!(tick(&mut menu,&InputState::new()),"cleanup releases all windows/BG/OAM before title owns display");
}

/// All child callbacks, not only state transitions. Palette expectations come
/// from the independently compiled original C, including idle finishing calls.
#[test]
fn all_155_original_c_callbacks_match_real_video_and_palette_control_channels() {
    let golden:Vec<serde_json::Value>=serde_json::from_str(include_str!("../../../assets/recreation-mystery-gift/native/ui/oracle/native-palette/expected-callbacks.json")).unwrap();
    let mut compared=0;
    for case in ["enter-normal","exit-normal","enter-dma-held"] {
        let mut menu=card_menu();ready(&mut menu);key(&mut menu,GbButton::A);
        assert_eq!(menu.native_snapshot().task_state,18);
        tick(&mut menu,&InputState::new()); // HandleLoadGift Init, not Enter0.
        assert_eq!(menu.native_snapshot().gift_state,0);
        if case=="exit-normal" {ready(&mut menu);key(&mut menu,GbButton::B);assert!(menu.native_snapshot().exiting_gift);}
        for expected in golden.iter().filter(|r|r["case"]==case) {
            let frame=expected["frame"].as_u64().unwrap();
            // The original trace's late VBlank drains AFTER callback28;
            // this owner's equivalent boundary is the start of callback29.
            if case=="enter-dma-held" {menu.native_hold_dma(frame<=28);}
            tick(&mut menu,&InputState::new());
            let actual=serde_json::to_value(menu.native_snapshot()).unwrap();
            for (channel,wanted) in expected["snapshot"].as_object().unwrap() {
                assert_eq!(&actual[channel],wanted,"{case} child callback{frame} channel {channel}");
            }
            let (y,obj,pending,finishing,finish_count)=menu.video.pal.channels();
            let actual=serde_json::json!({"y":y,"obj":u8::from(obj),"pending":pending,"finishing":u8::from(finishing),"finish_count":finish_count});
            assert_eq!(actual,expected["palette"],"{case} child callback{frame} complete original palette controls");
            compared+=1;
        }
        menu.native_hold_dma(false);
        if case=="exit-normal" {assert_eq!(menu.native_snapshot().task_state,0);ready(&mut menu);assert_eq!(menu.phase(),Phase::Top);}
        else {assert!(menu.ready());assert_eq!(menu.phase(),Phase::Card);}
    }
    assert_eq!(compared,155);
}
