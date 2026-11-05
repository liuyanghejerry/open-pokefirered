fn captain_original_fixture(female:bool,count:u16,received:bool) -> FireRedGame {
    let mut g=game_on("SSAnne_CaptainsOffice",5,5);
    g.player_female=female;g.actor.set_facing(Direction::Up);
    if count!=0 {assert!(g.bag.add("HM01",count));}
    if received {g.set_flag("FLAG_GOT_HM01");}
    g
}
fn captain_original_begin(g:&mut FireRedGame,source:&str)->String {
    field082_tap(g,GbButton::A);
    assert!(g.script_run.is_some(),"original captain script must own the scene");
    assert!(g.dialogue.is_none(),"no handwritten combined Dialogue");
    let text=field082_read_text(g,"captain original message");
    assert_eq!(g.native_field_message.debug()["source"],format!("SSAnne_CaptainsOffice_Text_{source}"));
    text
}
fn captain_original_cue_count(g:&FireRedGame,cue:&str)->usize {
    g.sfx.recent().iter().filter(|e|e.name==cue).count()
}
#[test]
fn captain_original_sequence_both_genders_waits_for_final_explanation_before_flag_and_departure() {
    for female in [false,true] {
        let mut g=captain_original_fixture(female,0,false);
        g.party[0].hp=1;g.party[0].status=Some(firered_data::StatusCondition::Burn);
        let party=serde_json::to_value(&g.party).unwrap();
        let captain=g.npcs.iter().position(|n|n.is_captain).unwrap();
        let text=captain_original_begin(&mut g,"CaptainIFeelSeasick");
        assert!(text.contains("Seasick"));assert_eq!(g.npcs[captain].facing,Direction::Up);
        idle_frames(&mut g,600);
        assert_eq!(g.bag.count("HM01"),0);assert!(!g.has_flag("FLAG_GOT_HM01"));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VERMILION_CITY"),0);
        field029_drive_until(&mut g,"rub back neutral narration",|g|
            g.native_field_message.debug()["source"]=="SSAnne_CaptainsOffice_Text_RubbedCaptainsBack");
        assert_eq!(g.vars.get("VAR_TEXT_COLOR"),3);
        assert_eq!(g.npcs[captain].facing,Direction::Up);
        idle_frames(&mut g,600);
        assert_eq!(g.bag.count("HM01"),0);
        assert_eq!(captain_original_cue_count(&g,"MUS_HEAL"),0,"rub paragraph still needs a real press");
        field029_drive_until(&mut g,"captain recovery and delayed turn",|g|
            g.native_field_message.debug()["source"]=="SSAnne_CaptainsOffice_Text_ThankYouHaveHMForCut");
        assert_eq!(g.npcs[captain].facing,Direction::Down);
        assert_eq!(g.vars.get("VAR_TEXT_COLOR"),255,"restore the NPC's prior color");
        assert_eq!(captain_original_cue_count(&g,"MUS_HEAL"),1);
        assert_eq!(g.bag.count("HM01"),0);
        field029_drive_until(&mut g,"captain original HM01 receipt",|g|
            g.native_field_message.debug()["source"]=="SSAnne_CaptainsOffice_Text_ObtainedHM01FromCaptain");
        assert_eq!(g.bag.count("HM01"),1);assert!(!g.has_flag("FLAG_GOT_HM01"));
        field029_drive_until(&mut g,"captain original CUT explanation",|g|
            g.native_field_message.debug()["source"]=="SSAnne_CaptainsOffice_Text_ExplainCut");
        idle_frames(&mut g,600);
        assert!(!g.has_flag("FLAG_GOT_HM01"));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VERMILION_CITY"),0,"departure is not armed while the player reads");
        field082_finish(&mut g,"captain full original scene");
        assert!(g.has_flag("FLAG_GOT_HM01"));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VERMILION_CITY"),1);
        assert_eq!(captain_original_cue_count(&g,"MUS_OBTAIN_KEY_ITEM"),1);
        assert_eq!(serde_json::to_value(&g.party).unwrap(),party,"MUS_HEAL is a fanfare, not a party heal or CUT lesson");
        let save=g.to_save();let mut loaded=FireRedGame::new("SSAnne_CaptainsOffice").unwrap();loaded.load_save(&save);
        captain_original_begin(&mut loaded,"SSAnneWillSetSailSoon");
        field082_finish(&mut loaded,"captain farewell after ordinary SAVE reload");
        assert_eq!(loaded.bag.count("HM01"),1);
        assert_eq!(loaded.vars.get("VAR_MAP_SCENE_VERMILION_CITY"),1);
        assert_eq!(captain_original_cue_count(&loaded,"MUS_HEAL"),0);
        assert_eq!(captain_original_cue_count(&loaded,"MUS_OBTAIN_KEY_ITEM"),0);
    }
}
#[test]
fn captain_original_flag_controls_repeat_independently_of_hm_inventory() {
    let mut g=captain_original_fixture(false,0,true);
    captain_original_begin(&mut g,"SSAnneWillSetSailSoon");
    field082_finish(&mut g,"native receipt flag without an inventory copy");
    assert_eq!(g.bag.count("HM01"),0);
    assert_eq!(g.vars.get("VAR_MAP_SCENE_VERMILION_CITY"),0,"repeat branch does not repair unrelated scene state");
    let mut g=captain_original_fixture(true,1,false);
    captain_original_begin(&mut g,"CaptainIFeelSeasick");
    field082_finish(&mut g,"unrelated HM01 is not the captain's receipt flag");
    assert_eq!(g.bag.count("HM01"),2);assert!(g.has_flag("FLAG_GOT_HM01"));
}
#[test]
fn captain_original_full_hm_stack_keeps_the_original_unchecked_gift_flow() {
    let mut g=captain_original_fixture(false,firered_data::items::MAX_ITEM_QUANTITY,false);
    captain_original_begin(&mut g,"CaptainIFeelSeasick");
    let said=field082_finish(&mut g,"captain has no checkitemspace branch").join(" ");
    assert!(said.contains("obtained HM01"),"{said}");
    assert!(!said.contains("no room"),"the reference NoRoomForCut label is unused");
    assert_eq!(g.bag.count("HM01"),firered_data::items::MAX_ITEM_QUANTITY);
    assert!(g.has_flag("FLAG_GOT_HM01"));
    assert_eq!(g.vars.get("VAR_MAP_SCENE_VERMILION_CITY"),1);
    assert_eq!(captain_original_cue_count(&g,"MUS_HEAL"),1);
    assert_eq!(captain_original_cue_count(&g,"MUS_OBTAIN_KEY_ITEM"),1);
}
#[test]
fn captain_original_farewell_faces_each_accessible_side_without_replaying_the_scene() {
    let mut approaches=0;
    for (x,y,face,expected) in [(5,5,Direction::Up,Direction::Down),
        (4,4,Direction::Right,Direction::Left),(6,4,Direction::Left,Direction::Right)] {
        let mut g=captain_original_fixture(false,0,true);
        if g.map.is_blocked(x,y) {continue;}
        approaches+=1;g.teleport(x,y);g.actor.set_facing(face);
        captain_original_begin(&mut g,"SSAnneWillSetSailSoon");
        let captain=g.npcs.iter().find(|n|n.is_captain).unwrap();
        assert_eq!(captain.facing,expected);
        field082_finish(&mut g,"captain farewell from another side");
        assert_eq!(g.bag.count("HM01"),0);
        assert_eq!(captain_original_cue_count(&g,"MUS_HEAL"),0);
    }
    assert_eq!(approaches,3);
}
