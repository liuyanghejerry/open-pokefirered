use super::*;
use dotzuki_renderer::input::GbButton;
use firered_data::{mystery_gift_native::{Wc3Receipt,MysteryGiftSave876}, ram_script_native::RamScript1004};

const AURORA: &[u8; 1420] = include_bytes!("../../../assets/recreation-mystery-gift/native/aurora-eng-us.wc3");
const MYSTIC: &[u8; 1420] = include_bytes!("../../../assets/recreation-mystery-gift/native/mystic-eng-us.wc3");
fn save() -> SaveState {
    let mut game = crate::game::FireRedGame::new("PalletTown").unwrap();
    game.flags.set("FLAG_SYS_MYSTERY_GIFT_ENABLED");
    let mut save=game.to_save();
    // Explicit native receive fixture, independently of absent legacy banks.
    save.mystery_gift=Some(MysteryGiftSave876::cleared());
    save.ram_script=Some(RamScript1004::cleared());
    save
}
fn press(menu: &mut MysteryGiftMenu, key: GbButton, writes: &mut Vec<SaveState>) {
    for _ in 0..1200 {if menu.ready(){break;}menu.tick_with_save(&InputState::new(),|save|{writes.push(save.clone());Ok(())});}
    assert!(menu.ready(),"native owner must be ready before a real key edge");
    let mut input = InputState::new(); input.press(key);
    menu.tick_with_save(&input, |save| { writes.push(save.clone()); Ok(()) });
    menu.tick_with_save(&InputState::new(), |save| { writes.push(save.clone()); Ok(()) });
}
fn receive_from_empty(menu: &mut MysteryGiftMenu, writes: &mut Vec<SaveState>) {
    press(menu, GbButton::A, writes); // Wonder Cards
    assert_eq!(menu.phase(), Phase::NoGift);
    press(menu, GbButton::A, writes); // acknowledge original empty message
    assert_eq!(menu.phase(), Phase::Source);
    press(menu, GbButton::A, writes); // selected queued/offline source
}
fn settle_save(menu: &mut MysteryGiftMenu, writes: &mut Vec<SaveState>) {
    for _ in 0..600 {
        menu.tick_with_save(&InputState::new(), |save| { writes.push(save.clone()); Ok(()) });
        if matches!(menu.phase(), Phase::SaveResult | Phase::Error) { return; }
    }
    panic!("original SAVE_NORMAL lifecycle did not finish");
}

#[test]
fn queued_packet_does_not_install_until_receive_and_save_preserves_loaded_owners() {
    let mut original = save();
    original.map = "FourIsland".into(); original.x = 3; original.y = 11;
    original.flags.push("FLAG_RECEIVED_MYSTIC_TICKET".into());
    let mut menu = MysteryGiftMenu::new(Box::new(original.clone()));
    menu.queue_packet(AURORA.to_vec()).unwrap();
    assert_eq!(menu.committed_save(), &original);
    let mut writes = vec![];
    receive_from_empty(&mut menu, &mut writes);
    settle_save(&mut menu, &mut writes);
    assert_eq!(writes.len(), 1, "receive performs exactly one normal atomic save");
    let mut expected = original;
    let receipt = Wc3Receipt::parse(AURORA).unwrap();
    receipt.receive(expected.mystery_gift.as_mut().unwrap(), expected.ram_script.as_mut().unwrap());
    assert_eq!(menu.committed_save(), &expected, "the loaded save, not TitleScreen's fresh Field, is the transaction owner");
    assert_eq!(writes[0], expected);
}

#[test]
fn cancel_source_or_exit_never_writes_or_modifies_the_loaded_save() {
    let original = save(); let mut writes = vec![];
    let mut menu = MysteryGiftMenu::new(Box::new(original.clone()));
    menu.queue_packet(AURORA.to_vec()).unwrap();
    press(&mut menu, GbButton::A, &mut writes);
    press(&mut menu, GbButton::A, &mut writes);
    assert_eq!(menu.phase(), Phase::Source);
    press(&mut menu, GbButton::B, &mut writes);
    assert_eq!(menu.phase(), Phase::Top);
    assert_eq!(menu.committed_save(), &original); assert!(writes.is_empty());
    receive_from_empty(&mut menu, &mut writes);
    assert_eq!(menu.phase(), Phase::Carrier, "canceling the source discards its old pending packet");
    press(&mut menu, GbButton::B, &mut writes); // carrier -> source
    press(&mut menu, GbButton::B, &mut writes); // source -> top
    press(&mut menu, GbButton::B, &mut writes);
    assert_eq!(menu.phase(), Phase::Exit); assert!(writes.is_empty());
}

#[test]
fn replacement_requires_both_original_confirmations_if_old_gift_is_unreceived() {
    let mut original = save();
    Wc3Receipt::parse(AURORA).unwrap().receive(original.mystery_gift.as_mut().unwrap(), original.ram_script.as_mut().unwrap());
    let mut menu = MysteryGiftMenu::new(Box::new(original.clone()));
    menu.queue_packet(MYSTIC.to_vec()).unwrap(); let mut writes = vec![];
    press(&mut menu, GbButton::A, &mut writes); assert_eq!(menu.phase(), Phase::Card);
    press(&mut menu, GbButton::A, &mut writes); assert_eq!(menu.phase(), Phase::CardOptions);
    press(&mut menu, GbButton::A, &mut writes); assert_eq!(menu.phase(), Phase::Source);
    press(&mut menu, GbButton::A, &mut writes); assert_eq!(menu.phase(), Phase::ReplaceConfirm);
    press(&mut menu, GbButton::A, &mut writes); assert_eq!(menu.phase(), Phase::UnreceivedReplaceConfirm);
    press(&mut menu, GbButton::B, &mut writes);
    assert_eq!(menu.committed_save(), &original); assert!(writes.is_empty());
}

fn select_carrier_from_saved_card(menu: &mut MysteryGiftMenu, mystic: bool, writes: &mut Vec<SaveState>) {
    press(menu, GbButton::A, writes); assert_eq!(menu.phase(), Phase::Card);
    press(menu, GbButton::A, writes); assert_eq!(menu.phase(), Phase::CardOptions);
    press(menu, GbButton::A, writes); assert_eq!(menu.phase(), Phase::Source);
    press(menu, GbButton::A, writes);
    assert_eq!(menu.phase(), Phase::Carrier, "a completed/canceled attempt must allow a fresh carrier choice");
    if mystic { press(menu, GbButton::Down, writes); }
    press(menu, GbButton::A, writes);
}

#[test]
fn duplicate_offline_card_does_not_trap_the_next_receive_on_the_same_packet() {
    let mut original = save();
    Wc3Receipt::parse(MYSTIC).unwrap().receive(original.mystery_gift.as_mut().unwrap(), original.ram_script.as_mut().unwrap());
    original.flags.push("FLAG_RECEIVED_MYSTIC_TICKET".into());
    let mut menu = MysteryGiftMenu::new(Box::new(original.clone()));
    let mut writes = vec![];
    select_carrier_from_saved_card(&mut menu, true, &mut writes);
    assert_eq!(menu.phase(), Phase::NoGift);
    assert_eq!(menu.notice, "gText_AlreadyHadCard");
    assert_eq!(menu.committed_save(), &original); assert!(writes.is_empty());
    press(&mut menu, GbButton::A, &mut writes);
    select_carrier_from_saved_card(&mut menu, false, &mut writes);
    assert_eq!(menu.phase(), Phase::ReplaceConfirm);
    press(&mut menu, GbButton::A, &mut writes);
    settle_save(&mut menu, &mut writes);
    assert_eq!(menu.phase(), Phase::SaveResult);
    assert_eq!(writes.len(), 1);
    assert_eq!(menu.committed_save().mystery_gift.as_ref().unwrap().card().as_bytes(), Wc3Receipt::parse(AURORA).unwrap().card);
    assert!(menu.committed_save().flags.contains(&"FLAG_RECEIVED_MYSTIC_TICKET".into()));
}

#[test]
fn canceling_either_replacement_question_allows_a_new_offline_carrier() {
    for second_question in [false, true] {
        for cancel_with_b in [false, true] {
            let mut original = save();
            Wc3Receipt::parse(MYSTIC).unwrap().receive(original.mystery_gift.as_mut().unwrap(), original.ram_script.as_mut().unwrap());
            let mut menu = MysteryGiftMenu::new(Box::new(original.clone()));
            let mut writes = vec![];
            select_carrier_from_saved_card(&mut menu, false, &mut writes);
            assert_eq!(menu.phase(), Phase::ReplaceConfirm);
            if second_question {
                press(&mut menu, GbButton::A, &mut writes);
                assert_eq!(menu.phase(), Phase::UnreceivedReplaceConfirm);
            }
            if !cancel_with_b { press(&mut menu, GbButton::Down, &mut writes); }
            press(&mut menu, if cancel_with_b { GbButton::B } else { GbButton::A }, &mut writes);
            assert_eq!(menu.phase(), Phase::NoGift);
            assert_eq!(menu.committed_save(), &original); assert!(writes.is_empty());
            press(&mut menu, GbButton::A, &mut writes);
            select_carrier_from_saved_card(&mut menu, true, &mut writes);
            assert_eq!(menu.notice, "gText_AlreadyHadCard", "the new choice, not the canceled Aurora packet, must be examined");
            assert_eq!(menu.committed_save(), &original); assert!(writes.is_empty());
        }
    }
}

#[test]
fn save_error_rolls_back_both_raw_banks_and_unrelated_progress() {
    let original = save(); let mut menu = MysteryGiftMenu::new(Box::new(original.clone()));
    menu.queue_packet(AURORA.to_vec()).unwrap(); let mut writes = vec![];
    press(&mut menu, GbButton::A, &mut writes); press(&mut menu, GbButton::A, &mut writes);
    let mut input = InputState::new(); input.press(GbButton::A);
    let empty = InputState::new();
    let mut attempts = 0;
    for frame in 0..600 {
        menu.tick_with_save(if frame == 0 { &input } else { &empty }, |_| { attempts += 1; Err("private test storage denial".into()) });
        if menu.phase() == Phase::Error { break; }
    }
    assert_eq!(attempts, 1); assert_eq!(menu.phase(), Phase::Error);
    assert_eq!(menu.committed_save(), &original); assert!(writes.is_empty());
}

#[test]
fn toss_clears_only_original_card_temporary_owners_after_both_confirmations() {
    let mut original = save();
    Wc3Receipt::parse(AURORA).unwrap().receive(original.mystery_gift.as_mut().unwrap(), original.ram_script.as_mut().unwrap());
    let mut menu = MysteryGiftMenu::new(Box::new(original.clone())); let mut writes = vec![];
    press(&mut menu, GbButton::A, &mut writes); press(&mut menu, GbButton::A, &mut writes);
    press(&mut menu, GbButton::Down, &mut writes); // no SEND for sendType0
    press(&mut menu, GbButton::A, &mut writes); assert_eq!(menu.phase(), Phase::DiscardConfirm);
    press(&mut menu, GbButton::A, &mut writes); assert_eq!(menu.phase(), Phase::UnreceivedDiscardConfirm);
    press(&mut menu, GbButton::A, &mut writes); settle_save(&mut menu, &mut writes);
    let mut expected = original;
    expected.mystery_gift.as_mut().unwrap().clear_saved_wonder_card_and_related(expected.ram_script.as_mut().unwrap());
    assert_eq!(menu.committed_save(), &expected); assert_eq!(writes, [expected]);
    assert_eq!(menu.committed_save().ram_script.as_ref().unwrap(), &RamScript1004::cleared());
}

#[test]
fn invalid_receive_packet_does_not_replace_the_queued_or_saved_card() {
    let original = save(); let mut menu = MysteryGiftMenu::new(Box::new(original.clone()));
    assert!(menu.queue_packet(vec![0; 1420]).is_err());
    assert_eq!(menu.committed_save(), &original);
    let mut writes = vec![];
    receive_from_empty(&mut menu, &mut writes);
    assert_eq!(menu.phase(), Phase::Carrier, "an absent packet requests explicit offline carrier selection");
    assert!(writes.is_empty());
}

#[test]
fn original_receive_success_waits_for_shared_fanfare_task_after_native_timer() {
    let original=save();let mut menu=MysteryGiftMenu::new(Box::new(original.clone()));
    menu.queue_packet(AURORA.to_vec()).unwrap();let mut writes=vec![];
    receive_from_empty(&mut menu,&mut writes);
    for _ in 0..600 {menu.tick_owned(&InputState::new(),true,|save|{writes.push(save.clone());Ok(())});}
    assert_eq!(menu.phase(),Phase::ReceiveSuccess);
    assert!(writes.is_empty());assert_eq!(menu.committed_save(),&original);
    menu.tick_owned(&InputState::new(),false,|save|{writes.push(save.clone());Ok(())});
    settle_save(&mut menu,&mut writes);
    assert_eq!(writes.len(),1);
}

#[test]
fn receive_clears_temporary_native_and_legacy_aliases_but_keeps_all_permanent_gifts() {
    let mut original=save();
    original.flags.extend(["FLAG_MYSTERY_GIFT_DONE","0x3D9","FLAG_RECEIVED_MYSTIC_TICKET"].map(str::to_string));
    original.story_flags.extend(["hidden:FLAG_MYSTERY_GIFT_2","mystery_gift_done","received_mystic_ticket","unrelated_story"].map(str::to_string));
    original.vars.extend([("VAR_EVENT_PICHU_SLOT".into(),5),("mystery_gift_1".into(),3),("VAR_ALTERING_CAVE_WILD_SET".into(),4),("unrelated_var".into(),9)]);
    let mut menu=MysteryGiftMenu::new(Box::new(original.clone()));menu.queue_packet(AURORA.to_vec()).unwrap();let mut writes=vec![];
    receive_from_empty(&mut menu,&mut writes);settle_save(&mut menu,&mut writes);
    let saved=menu.committed_save();
    assert!(saved.flags.iter().all(|s|flag_id(s).is_none_or(|id|!MYSTERY_GIFT_TEMP_FLAGS.contains(&id))));
    assert!(saved.story_flags.iter().all(|s|flag_id(s).is_none_or(|id|!MYSTERY_GIFT_TEMP_FLAGS.contains(&id))));
    assert!(saved.flags.contains(&"FLAG_RECEIVED_MYSTIC_TICKET".into()));
    assert!(saved.story_flags.contains(&"received_mystic_ticket".into()));
    assert!(saved.story_flags.contains(&"unrelated_story".into()));
    assert!(saved.vars.contains(&("unrelated_var".into(),9)));
    assert_eq!(saved.party,original.party);assert_eq!(saved.pc_boxes,original.pc_boxes);assert_eq!(saved.native_mail,original.native_mail);
}

fn link_stat_packet(footer:&[u8])->Vec<u8> {
    let mut packet=AURORA.to_vec();packet[4+8]=(packet[4+8]&!3)|2;
    packet[4+290..4+330].fill(255);packet[4+290..4+290+footer.len()].copy_from_slice(footer);
    let crc=u32::from(firered_data::mystery_gift_native::calc_crc16(&packet[4..0x150]));
    packet[..4].copy_from_slice(&crc.to_le_bytes());
    assert!(Wc3Receipt::parse(&packet).is_ok(),"fixture has original-valid card fields and CRC");packet
}
#[test]
fn truncated_dynamic_stat_footer_is_rejected_before_replacing_queued_card_or_save() {
    for at in [38,39] {
        let mut footer=vec![0;40];footer[at]=0xf7;
        let packet=link_stat_packet(&footer);let original=save();let mut menu=MysteryGiftMenu::new(Box::new(original.clone()));
        menu.queue_packet(AURORA.to_vec()).unwrap();
        assert!(menu.queue_packet(packet).is_err(),"CHAR_DYNAMIC at{at} lacks its original id/width tuple");
        assert_eq!(menu.queued.as_deref(),Some(AURORA.as_slice()));assert_eq!(menu.committed_save(),&original);
    }
}
#[test]
fn complete_native_stat_tuples_and_invalid_id_skip_remain_admissible() {
    // Original BufferCardText consumes CHAR_DYNAMIC,id,width. Valid IDs0..2
    // format stats; complete invalid IDs are skipped rather than rejecting it.
    for id in [0,1,2,3] {
        let mut footer=vec![0;40];footer[37..40].copy_from_slice(&[0xf7,id,4]);
        let mut menu=MysteryGiftMenu::new(Box::new(save()));assert!(menu.queue_packet(link_stat_packet(&footer)).is_ok());
    }
}
#[test]
fn loaded_raw_truncated_stat_footer_cannot_hang_or_rewrite_saved_bytes() {
    const CHILD:&str="FIRERED_TRUNCATED_STAT_CARD_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut original=save();let mut footer=vec![0;40];footer[39]=0xf7;
        let packet=link_stat_packet(&footer);Wc3Receipt::parse(&packet).unwrap().receive(original.mystery_gift.as_mut().unwrap(),original.ram_script.as_mut().unwrap());
        let mut menu=MysteryGiftMenu::new(Box::new(original.clone()));let mut writes=vec![];
        press(&mut menu,GbButton::A,&mut writes);
        for _ in 0..1200 {if menu.ready(){break;}menu.tick_with_save(&InputState::new(),|_|panic!("viewing raw card cannot save"));}
        assert!(menu.ready(),"raw card view must return to a finite input state");
        assert_eq!(menu.committed_save(),&original);assert!(writes.is_empty());return;
    }
    // This specifically guards a synchronous infinite loop inside one callback.
    // Run in a bounded child so a red regression cannot strand the whole suite.
    let mut child=std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact","mystery_gift_menu::tests::loaded_raw_truncated_stat_footer_cannot_hang_or_rewrite_saved_bytes","--nocapture"])
        .env(CHILD,"1").spawn().unwrap();
    let deadline=std::time::Instant::now()+std::time::Duration::from_secs(10);
    loop {
        if let Some(status)=child.try_wait().unwrap(){assert!(status.success(),"raw-card child failed");break;}
        if std::time::Instant::now()>=deadline {child.kill().unwrap();child.wait().unwrap();panic!("loaded raw CHAR_DYNAMIC footer hung inside native video callback");}
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn loaded_unsupported_card_text_enters_error_without_touching_raw_save_or_queued_packet() {
    let mut original=save();let mut packet=AURORA.to_vec();
    packet[4+10]=0xf7; // CHAR_DYNAMIC has no meaning in the title's text printer.
    let crc=u32::from(firered_data::mystery_gift_native::calc_crc16(&packet[4..0x150]));packet[..4].copy_from_slice(&crc.to_le_bytes());
    Wc3Receipt::parse(&packet).unwrap().receive(original.mystery_gift.as_mut().unwrap(),original.ram_script.as_mut().unwrap());
    let mut menu=MysteryGiftMenu::new(Box::new(original.clone()));menu.queue_packet(MYSTIC.to_vec()).unwrap();let mut writes=vec![];
    press(&mut menu,GbButton::A,&mut writes);
    for _ in 0..1200 {if menu.ready(){break;}menu.tick_with_save(&InputState::new(),|_|panic!("viewing unsupported raw card cannot save"));}
    assert!(menu.ready());assert_eq!(menu.phase(),Phase::Error);
    assert!(menu.failure().is_some());assert_eq!(menu.committed_save(),&original);
    assert_eq!(menu.queued.as_deref(),Some(MYSTIC.as_slice()));assert!(writes.is_empty());
    press(&mut menu,GbButton::B,&mut writes);assert_eq!(menu.phase(),Phase::Top);
    assert_eq!(menu.committed_save(),&original);assert!(writes.is_empty());
}

fn make_shareable_packet(send_type: u8, card_type: u8, max_stamps: u8) -> Vec<u8> {
    let mut packet = AURORA.to_vec();
    packet[4 + 8] = (card_type & 3) | (2 << 2) | ((send_type & 3) << 6);
    packet[4 + 9] = max_stamps;
    let crc = u32::from(firered_data::mystery_gift_native::calc_crc16(&packet[4..0x150]));
    packet[..4].copy_from_slice(&crc.to_le_bytes());
    packet
}

#[test]
fn two_instance_wireless_wonder_card_stamp_and_wonder_news_sharing_over_link_dir() {
    let dir = std::env::temp_dir().join(format!(
        "firered-mg-unit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();

    // 1. Stamp Wonder Card (maxStamps = 2, sendType = 2) shared from RED to LEAF:
    let mut red = save();
    red.player_name = "RED".into();
    red.trainer_id = 0x0001_1234;
    let stamp_pkt = make_shareable_packet(2, 1, 2);
    Wc3Receipt::parse(&stamp_pkt)
        .unwrap()
        .receive(red.mystery_gift.as_mut().unwrap(), red.ram_script.as_mut().unwrap());

    let mut leaf = save();
    leaf.player_name = "LEAF".into();
    leaf.trainer_id = 0x0002_5678;
    leaf.party = vec![firered_data::Mon::new(
        firered_data::Pokedex::shared(),
        "PIKACHU",
        15,
        &["THUNDERBOLT"],
    )];

    let mut menu_a = MysteryGiftMenu::new_with_link_dir(Box::new(red.clone()), Some(dir.clone()));
    let mut menu_b = MysteryGiftMenu::new_with_link_dir(Box::new(leaf.clone()), Some(dir.clone()));
    let (mut writes_a, mut writes_b) = (vec![], vec![]);

    // RED: WONDER CARDS -> Card -> CardOptions -> SEND (index 1: RECEIVE, SEND, TOSS, CANCEL)
    press(&mut menu_a, GbButton::A, &mut writes_a);
    assert_eq!(menu_a.phase(), Phase::Card);
    press(&mut menu_a, GbButton::A, &mut writes_a);
    assert_eq!(menu_a.phase(), Phase::CardOptions);
    assert_eq!(menu_a.menu_options(), vec!["RECEIVE", "SEND", "TOSS", "CANCEL"]);
    press(&mut menu_a, GbButton::Down, &mut writes_a);
    press(&mut menu_a, GbButton::A, &mut writes_a);
    assert_eq!(menu_a.phase(), Phase::Sending);

    // LEAF: WONDER CARDS -> NoGift -> Source -> FRIEND (index 1)
    press(&mut menu_b, GbButton::A, &mut writes_b);
    press(&mut menu_b, GbButton::A, &mut writes_b);
    press(&mut menu_b, GbButton::Down, &mut writes_b);
    press(&mut menu_b, GbButton::A, &mut writes_b);

    settle_save(&mut menu_b, &mut writes_b);
    settle_save(&mut menu_a, &mut writes_a);
    assert_eq!(menu_b.committed_save().mystery_gift.as_ref().unwrap().card().flag_id(), 1000);
    assert_eq!(menu_a.saved_stamps(), vec![(25, 0x5678)]);
    assert_eq!(menu_a.saved_max_stamps(), 2);

    // Surface stamps on TrainerCard:
    let mut game_a = crate::game::FireRedGame::new("PalletTown").unwrap();
    game_a.load_save(menu_a.committed_save());
    let tc = game_a.generated_trainer_card();
    assert_eq!(tc.stamps, vec![(25, 0x5678)]);
    assert_eq!(tc.max_stamps, 2);

    // 2. Wonder News wireless SEND -> RECEIVE:
    let mut news_sender = save();
    news_sender.player_name = "OAK".into();
    let mut raw_news = [0u8; 444];
    raw_news[0..2].copy_from_slice(&77u16.to_le_bytes());
    raw_news[2] = 1; // sendType = 1 (shareable)
    raw_news[3] = 1; // bg = 1
    raw_news[4..44].fill(0xFF);
    raw_news[4..8].copy_from_slice(&[0xCA, 0xBF, 0xD1, 0xCD]); // NEWS
    for line in 0..10 {
        raw_news[44 + line * 40..84 + line * 40].fill(0xFF);
    }
    news_sender.mystery_gift.as_mut().unwrap().save_wonder_news(&raw_news);
    let news_receiver = save();

    let mut news_a = MysteryGiftMenu::new_with_link_dir(Box::new(news_sender), Some(dir.clone()));
    let mut news_b = MysteryGiftMenu::new_with_link_dir(Box::new(news_receiver), Some(dir.clone()));
    let (mut nw_a, mut nw_b) = (vec![], vec![]);

    // OAK: WONDER NEWS -> Card -> CardOptions -> SEND
    press(&mut news_a, GbButton::Down, &mut nw_a);
    press(&mut news_a, GbButton::A, &mut nw_a);
    press(&mut news_a, GbButton::A, &mut nw_a);
    press(&mut news_a, GbButton::Down, &mut nw_a);
    press(&mut news_a, GbButton::A, &mut nw_a);
    assert_eq!(news_a.phase(), Phase::Sending);

    // Receiver: WONDER NEWS -> NoGift -> Source -> WIRELESS COMMUNICATION (or FRIEND)
    press(&mut news_b, GbButton::Down, &mut nw_b);
    press(&mut news_b, GbButton::A, &mut nw_b);
    press(&mut news_b, GbButton::A, &mut nw_b);
    press(&mut news_b, GbButton::A, &mut nw_b);

    settle_save(&mut news_b, &mut nw_b);
    settle_save(&mut news_a, &mut nw_a);
    assert!(news_b.committed_save().mystery_gift.as_ref().unwrap().validate_saved_wonder_news());
    assert_eq!(
        &news_b.committed_save().mystery_gift.as_ref().unwrap().0[4..0x1C0],
        &raw_news[..]
    );

    let _ = std::fs::remove_dir_all(&dir);
}

