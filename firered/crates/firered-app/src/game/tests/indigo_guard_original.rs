const INDIGO_GUARD_LABEL:&str="IndigoPlateau_PokemonCenter_1F_EventScript_DoorGuard";
const INDIGO_GUARD_GOOD:&str="IndigoPlateau_PokemonCenter_1F_Text_FaceEliteFourGoodLuck";
const INDIGO_GUARD_CLOSED:&str="IndigoPlateau_PokemonCenter_1F_Text_LoreleiIsAbsentClosedForTimeBeing";
fn indigo_guard_fixture(bits:u8,link:bool,legacy:bool)->FireRedGame {
    let mut g=game_on("IndigoPlateau_PokemonCenter_1F",5,4);g.text_speed=2;g.set_flag("FLAG_SYS_GAME_CLEAR");
    g.national_dex_magic=if bits&1!=0{0xB9}else{0xB8};g.vars.set("VAR_NATIONAL_DEX",if bits&2!=0{0x6258}else{0x6259});
    if bits&4!=0{g.set_flag("FLAG_SYS_NATIONAL_DEX");}else{g.clear_flag("FLAG_SYS_NATIONAL_DEX");}
    if link{g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");}else{g.clear_flag("FLAG_SYS_CAN_LINK_WITH_RS");}
    g.story_flags.retain(|f|f!="sapphire_given"&&f!="national_dex_ready");
    if legacy{g.story_flags.push("national_dex_ready".into());if !link{g.story_flags.push("sapphire_given".into());}}
    let (x,y)=if bits==7&&!link{(4,3)}else{(5,4)};g.enter_map("IndigoPlateau_PokemonCenter_1F",x,y);g.actor.set_facing(Direction::Up);g
}
fn indigo_guard_talk(g:&mut FireRedGame,source:&str)->String {
    field082_tap(g,GbButton::A);assert!(g.script_run.is_some(),"the original guard script owns A");assert!(g.dialogue.is_none());
    let text=field082_read_text(g,"original League guard branch");assert_eq!(g.native_field_message.debug()["source"],source);
    idle_frames(g,600);assert!(g.script_run.is_some(),"the original message requires acknowledgement");
    field082_finish(g,"original guard release");assert!(!g.script_lock&&!g.script_lock_all);text
}
#[test]
fn indigo_guard_original_all_32_magic_link_and_legacy_combinations_use_native_script() {
    for bits in 0..8 {for link in [false,true] {for legacy in [false,true] {
        let mut g=indigo_guard_fixture(bits,link,legacy);let closed=bits==7&&!link;
        let guard=g.npcs.iter().find(|n|n.script==INDIGO_GUARD_LABEL).unwrap();assert_eq!(guard.tile(),if closed{(4,2)}else{(5,3)});
        indigo_guard_talk(&mut g,if closed{INDIGO_GUARD_CLOSED}else{INDIGO_GUARD_GOOD});
        assert_eq!(g.national_dex_enabled(),bits==7);assert_eq!(g.has_flag("FLAG_SYS_CAN_LINK_WITH_RS"),link);
    }}}
}
#[test]
fn indigo_guard_original_physical_door_is_blocked_only_for_enabled_dex_without_link() {
    for bits in 0..8 {for link in [false,true] {
        let mut g=indigo_guard_fixture(bits,link,false);g.actor.place(4,3,Direction::Up);
        let mut input=InputState::new();input.press(GbButton::Up);for _ in 0..4{g.update(&input);}idle_frames(&mut g,40);
        assert_eq!(g.actor.tile(),if bits==7&&!link{(4,3)}else{(4,2)},"bits={bits} link={link}");
    }}
}
#[test]
fn indigo_guard_original_continue_preserves_visit_template_but_reentry_restores_open_door() {
    let mut g=indigo_guard_fixture(7,false,false);g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");g.story_flags.retain(|f|f!="sapphire_given");
    let save=g.to_save();let mut loaded=FireRedGame::new("IndigoPlateau_PokemonCenter_1F").unwrap();loaded.load_save(&save);
    assert_eq!(loaded.npcs.iter().find(|n|n.script==INDIGO_GUARD_LABEL).unwrap().tile(),(4,2),"Continue keeps the saved visit's object template");
    indigo_guard_talk(&mut loaded,INDIGO_GUARD_GOOD);
    loaded.enter_map("IndigoPlateau_PokemonCenter_1F",5,4);loaded.actor.set_facing(Direction::Up);
    assert_eq!(loaded.npcs.iter().find(|n|n.script==INDIGO_GUARD_LABEL).unwrap().tile(),(5,3));indigo_guard_talk(&mut loaded,INDIGO_GUARD_GOOD);
}
#[test]
fn indigo_guard_original_legacy_sapphire_completion_restores_native_link_without_guessing_items() {
    for count in [0,1] {
        let g=indigo_guard_fixture(7,false,false);let mut save=g.to_save();save.story_flags.push("sapphire_given".into());
        if count>0{assert!(save.bag.add("SAPPHIRE",count));}let before=save.to_json();
        let mut loaded=FireRedGame::new("IndigoPlateau_PokemonCenter_1F").unwrap();loaded.load_save(&save);
        assert_eq!(loaded.flags.get("FLAG_SYS_CAN_LINK_WITH_RS"),Some(true));assert_eq!(save.to_json(),before);
        indigo_guard_talk(&mut loaded,INDIGO_GUARD_GOOD);assert_eq!(loaded.bag.count("SAPPHIRE"),count);
        loaded.enter_map("IndigoPlateau_PokemonCenter_1F",5,4);loaded.actor.set_facing(Direction::Up);
        assert_eq!(loaded.npcs.iter().find(|n|n.script==INDIGO_GUARD_LABEL).unwrap().tile(),(5,3));
        assert!(loaded.to_save().flags.iter().any(|f|f=="FLAG_SYS_CAN_LINK_WITH_RS"));
    }
}
