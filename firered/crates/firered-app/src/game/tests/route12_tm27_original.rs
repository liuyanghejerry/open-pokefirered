fn route12_tm27_fixture(female: bool, count: u16, received: bool) -> FireRedGame {
    let mut g=game_on("Route12_NorthEntrance_2F",7,6);
    g.player_female=female;
    g.actor.set_facing(Direction::Up);
    if count!=0 {assert!(g.bag.add("TM27",count));}
    if received {g.set_flag("FLAG_GOT_TM27");}
    g
}
fn route12_tm27_begin(g:&mut FireRedGame,source:&str) -> String {
    field082_tap(g,GbButton::A);
    assert!(g.script_run.is_some(),"original Lass script owns the gift");
    assert!(g.dialogue.is_none(),"no replacement story Dialogue");
    let text=field082_read_text(g,"original Route 12 TM27 message");
    assert_eq!(g.native_field_message.debug()["source"],source);
    text
}
fn route12_tm27_music(g:&FireRedGame)->usize {
    g.sfx.recent().iter().filter(|e|e.name=="MUS_LEVEL_UP").count()
}
#[test]
fn route12_tm27_original_both_gender_branches_wait_through_all_messages_before_flag() {
    for female in [false,true] {
        let mut g=route12_tm27_fixture(female,0,false);
        let gender=if female {"Female"}else{"Male"};
        let source=format!("Route12_NorthEntrance_2F_Text_TakeTMDontNeedAnymore{gender}");
        let text=route12_tm27_begin(&mut g,&source);
        assert!(text.contains("ashes are stored in"),"{text}");
        assert!(!text.contains("DEPARTMENT"));
        assert_eq!(g.bag.count("TM27"),0);
        assert_eq!(g.flags.get("FLAG_GOT_TM27"),Some(false));
        idle_frames(&mut g,600);
        assert_eq!(g.bag.count("TM27"),0,"offer waits for actual acknowledgement");
        field029_drive_until(&mut g,"original received message",|g|
            g.native_field_message.debug()["source"]=="Route12_NorthEntrance_2F_Text_ReceivedTM27FromLittleGirl");
        assert_eq!(g.bag.count("TM27"),1);
        assert_eq!(g.flags.get("FLAG_GOT_TM27"),Some(false));
        field029_drive_until(&mut g,"original RETURN explanation",|g|
            g.native_field_message.debug()["source"]=="Route12_NorthEntrance_2F_Text_ExplainTM27");
        idle_frames(&mut g,600);
        assert_eq!(g.flags.get("FLAG_GOT_TM27"),Some(false),"final explanation still owns completion");
        field082_finish(&mut g,"original TM27 scene completion");
        assert_eq!(g.flags.get("FLAG_GOT_TM27"),Some(true));
        assert_eq!(route12_tm27_music(&g),1);
        assert!(!g.story_flags.iter().any(|f|f=="got_tm27"));
        let save=g.to_save();
        assert!(save.flags.iter().any(|f|f=="FLAG_GOT_TM27"));
        let mut loaded=FireRedGame::new("Route12_NorthEntrance_2F").unwrap();loaded.load_save(&save);
        assert_eq!(loaded.flags.get("FLAG_GOT_TM27"),Some(true));
        let text=route12_tm27_begin(&mut loaded,"Route12_NorthEntrance_2F_Text_ExplainTM27");
        assert!(text.contains("RETURN"));
        field082_finish(&mut loaded,"repeat after ordinary SAVE reload");
        assert_eq!(loaded.bag.count("TM27"),1);
        assert_eq!(route12_tm27_music(&loaded),0);
    }
}
#[test]
fn route12_tm27_original_full_stack_refuses_after_offer_and_allows_a_later_retry() {
    for female in [false,true] {
        let mut g=route12_tm27_fixture(female,firered_data::items::MAX_ITEM_QUANTITY,false);
        field082_tap(&mut g,GbButton::A);
        let text=field082_read_text(&mut g,"full TM stack still gets the original offer");
        assert!(text.contains("ashes are stored in"),"{text}");
        let texts=field082_finish(&mut g,"original full-stack refusal").join(" ");
        assert!(texts.contains("You don't have room for this."),"{texts}");
        assert_eq!(g.bag.count("TM27"),firered_data::items::MAX_ITEM_QUANTITY);
        assert_eq!(g.flags.get("FLAG_GOT_TM27"),Some(false));
        assert_eq!(route12_tm27_music(&g),0);
        assert!(g.bag.take("TM27"));
        field082_tap(&mut g,GbButton::A);
        field082_finish(&mut g,"retry original gift with space");
        assert_eq!(g.bag.count("TM27"),firered_data::items::MAX_ITEM_QUANTITY);
        assert_eq!(g.flags.get("FLAG_GOT_TM27"),Some(true));
        assert_eq!(route12_tm27_music(&g),1);
    }
}
#[test]
fn route12_tm27_original_native_flag_controls_repeat_independently_of_inventory() {
    let mut g=route12_tm27_fixture(false,0,true);
    route12_tm27_begin(&mut g,"Route12_NorthEntrance_2F_Text_ExplainTM27");
    field082_finish(&mut g,"spent TM does not permit another gift");
    assert_eq!(g.bag.count("TM27"),0);
    assert_eq!(route12_tm27_music(&g),0);
    let mut g=route12_tm27_fixture(true,1,false);
    field082_tap(&mut g,GbButton::A);
    field082_finish(&mut g,"existing unrelated TM is not a receipt flag");
    assert_eq!(g.bag.count("TM27"),2);
    assert_eq!(g.flags.get("FLAG_GOT_TM27"),Some(true));
}
#[test]
fn route12_tm27_original_legacy_save_marker_becomes_the_native_flag_without_another_gift() {
    for count in [0,1] {
        let g=route12_tm27_fixture(false,count,false);
        let mut save=g.to_save();save.story_flags.push("got_tm27".into());
        let serialized=serde_json::to_value(&save).unwrap();
        let mut loaded=FireRedGame::new("Route12_NorthEntrance_2F").unwrap();loaded.load_save(&save);
        assert_eq!(loaded.flags.get("FLAG_GOT_TM27"),Some(true));
        assert!(!loaded.story_flags.iter().any(|f|f=="got_tm27"));
        assert_eq!(serde_json::to_value(&save).unwrap(),serialized,"Continue does not rewrite the input save");
        route12_tm27_begin(&mut loaded,"Route12_NorthEntrance_2F_Text_ExplainTM27");
        field082_finish(&mut loaded,"legacy gift remains once only");
        assert_eq!(loaded.bag.count("TM27"),count);
        assert_eq!(route12_tm27_music(&loaded),0);
        let ordinary=loaded.to_save();
        assert!(ordinary.flags.iter().any(|f|f=="FLAG_GOT_TM27"));
        assert!(!ordinary.story_flags.iter().any(|f|f=="got_tm27"));
    }
}
