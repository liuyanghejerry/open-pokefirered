#[derive(Clone,Copy)]
struct StaticOriginalCase {
    map:&'static str,label:&'static str,species:&'static str,level:u8,
    fought:&'static str,hidden:&'static str,legacy:&'static str,
}
const STATIC_ORIGINAL_CASES:[StaticOriginalCase;6]=[
    StaticOriginalCase {map:"CeruleanCave_B1F",label:"CeruleanCave_B1F_EventScript_Mewtwo",species:"MEWTWO",level:70,fought:"FLAG_FOUGHT_MEWTWO",hidden:"FLAG_HIDE_MEWTWO",legacy:"mewtwo_fought"},
    StaticOriginalCase {map:"PowerPlant",label:"PowerPlant_EventScript_Zapdos",species:"ZAPDOS",level:50,fought:"FLAG_FOUGHT_ZAPDOS",hidden:"FLAG_HIDE_ZAPDOS",legacy:"zapdos_fought"},
    StaticOriginalCase {map:"PowerPlant",label:"PowerPlant_EventScript_Electrode1",species:"ELECTRODE",level:34,fought:"FLAG_FOUGHT_POWER_PLANT_ELECTRODE_1",hidden:"FLAG_HIDE_POWER_PLANT_ELECTRODE_1",legacy:"electrode1_fought"},
    StaticOriginalCase {map:"PowerPlant",label:"PowerPlant_EventScript_Electrode2",species:"ELECTRODE",level:34,fought:"FLAG_FOUGHT_POWER_PLANT_ELECTRODE_2",hidden:"FLAG_HIDE_POWER_PLANT_ELECTRODE_2",legacy:"electrode2_fought"},
    StaticOriginalCase {map:"SeafoamIslands_B4F",label:"SeafoamIslands_B4F_EventScript_Articuno",species:"ARTICUNO",level:50,fought:"FLAG_FOUGHT_ARTICUNO",hidden:"FLAG_HIDE_ARTICUNO",legacy:"articuno_fought"},
    StaticOriginalCase {map:"MtEmber_Summit",label:"MtEmber_Summit_EventScript_Moltres",species:"MOLTRES",level:50,fought:"FLAG_FOUGHT_MOLTRES",hidden:"FLAG_HIDE_MOLTRES",legacy:"moltres_fought"},
];
fn static_original_fixture(c:StaticOriginalCase,full_party:bool,weak:bool)->FireRedGame {
    let mut g=game_on(c.map,0,0);g.text_speed=2;g.set_flag("FLAG_BADGE08_GET");
    let (species,level,moves)=if weak {("MAGIKARP",1,vec!["SPLASH"])}else{("DODRIO",100,vec!["HYPER_BEAM"])};
    let mut mon=Mon::new_with_ivs(&g.pokedex,species,level,&moves,[31;6]);
    mon.apply_personality(3,&g.pokedex); // legal Adamant, with speed sufficient to escape
    mon.ot_id=g.trainer_id;mon.ot_name=g.player_name.clone();mon.ot_female=Some(g.player_female);
    g.party=vec![mon];
    if full_party {while g.party.len()<6 {g.party.push(g.party[0].clone());}}
    g.bag=firered_data::Bag::default();assert!(g.bag.add("MASTER_BALL",1));
    let n=g.npcs.iter().find(|n|n.script==c.label).expect("original static object");let (x,y)=n.tile();
    let (sx,sy,face)=[(x,y+1,Direction::Up),(x+1,y,Direction::Left),(x-1,y,Direction::Right),(x,y-1,Direction::Down)]
        .into_iter().find(|&(x,y,_)|!g.map.is_blocked(x,y)&&!g.npcs.iter().any(|n|n.active&&n.tile()==(x,y))).unwrap();
    g.teleport(sx,sy);g.actor.set_facing(face);g
}
fn static_original_present(g:&FireRedGame,c:StaticOriginalCase)->bool {
    on_field(g).any(|n|n.script==c.label)
}
fn static_original_begin(g:&mut FireRedGame,c:StaticOriginalCase,hold:bool) {
    assert!(static_original_present(g,c));
    field082_tap(g,GbButton::A);
    assert!(g.script_run.is_some(),"{} must use its original script",c.label);
    assert!(g.dialogue.is_none(),"no replacement dialogue");
    if c.species!="ELECTRODE" {
        let text=field082_read_text(g,"original static-mon cry message");
        let source=if c.species=="MEWTWO" {"CeruleanCave_B1F_Text_Mew"}else{"Text_Gyaoo"};
        assert_eq!(g.native_field_message.debug()["source"],source,"{text}");
        assert!(g.battle.is_none());assert!(!g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
        assert!(!g.dex_seen.iter().any(|s|s==c.species),"no eager Seen write at A interaction");
        if hold {
            idle_frames(g,600);
            assert!(g.battle.is_none(),"unacknowledged cry message owns the encounter");
            assert!(!g.has_flag(c.fought));assert!(!g.has_flag(c.hidden));
        }
    }
    let mut blur=false;
    for _ in 0..12000 {
        if let Some(i)=&g.encounter_intro {
            if c.species!="ELECTRODE" {assert_eq!(i.transition,firered_data::battle_transition::Transition::Blur);blur=true;}
        }
        if g.battle.is_some() {break;}
        assert!(!g.dex_seen.iter().any(|s|s==c.species));
        field029_text_step(g);
    }
    let b=g.battle.as_ref().expect("actual script starts the battle");
    assert_eq!(b.enemy.species,c.species);assert_eq!(b.enemy.level,c.level);
    assert!(g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));assert!(!g.has_flag(c.fought));
    assert_eq!(b.ai_flags,if c.species=="ELECTRODE" {0}else{7});
    if c.species!="ELECTRODE" {assert!(blur);assert_eq!(g.sfx.current_bgm(),Some(FireRedGame::legendary_battle_music(c.species)));}
}
fn static_original_menu(g:&mut FireRedGame) {
    for _ in 0..12000 {
        if g.battle.as_ref().is_some_and(|b|b.debug_phase()=="menu") {return;}
        assert!(g.battle.is_some(),"battle ended before player command");
        field082_tap(g,GbButton::B);
    }
    panic!("static battle never reached its own command menu");
}
fn static_original_finish(g:&mut FireRedGame,button:GbButton)->Vec<String> {
    for _ in 0..24000 {
        if g.battle.is_none() {return field082_finish(g,"original static-mon field return");}
        field082_tap(g,button);
    }
    panic!("static battle did not finish: {}",g.debug_server_state());
}
fn static_original_win(g:&mut FireRedGame) {
    static_original_menu(g);static_original_finish(g,GbButton::A);
    assert_eq!(g.battle_outcome,1);
}
fn static_original_capture(g:&mut FireRedGame)->Mon {
    static_original_menu(g);
    let enemy=g.battle.as_ref().unwrap().enemy.clone();
    field082_tap(g,GbButton::Right);field082_tap(g,GbButton::A);
    for _ in 0..600 {if g.battle.as_ref().unwrap().debug_phase()=="bag" {break;}idle_frames(g,1);}
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(),"bag");
    field082_tap(g,GbButton::Right);field082_tap(g,GbButton::A);field082_tap(g,GbButton::A);
    static_original_finish(g,GbButton::B);
    assert_eq!(g.battle_outcome,7);enemy
}
fn static_original_assert_permanent(g:&mut FireRedGame,c:StaticOriginalCase) {
    assert!(g.has_flag(c.fought));assert!(g.has_flag(c.hidden));
    assert!(!g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
    assert!(!static_original_present(g,c));
    assert!(!g.story_flags.iter().any(|f|f==c.legacy));
    assert!(!g.notice.as_ref().is_some_and(|s|s.contains("Ghost")));
    let (x,y)=g.actor.tile();g.enter_map(c.map,x,y);
    assert!(!static_original_present(g,c),"permanent result survives OnTransition");
    let save=g.to_save();let mut loaded=FireRedGame::new(c.map).unwrap();loaded.load_save(&save);
    assert!(loaded.has_flag(c.fought));assert!(loaded.has_flag(c.hidden));
    assert!(!static_original_present(&loaded,c),"permanent result survives ordinary SAVE");
}
#[test]
fn static_original_all_six_preludes_use_the_original_text_wait_cry_setup_and_battle_identity() {
    for c in STATIC_ORIGINAL_CASES {let mut g=static_original_fixture(c,false,false);static_original_begin(&mut g,c,true);static_original_menu(&mut g);assert!(g.dex_seen.iter().any(|s|s==c.species));}
}
#[test]
fn static_original_all_six_wins_remove_the_object_and_persist_the_native_flags() {
    for c in STATIC_ORIGINAL_CASES {let mut g=static_original_fixture(c,false,false);static_original_begin(&mut g,c,false);static_original_win(&mut g);static_original_assert_permanent(&mut g,c);}
}
#[test]
fn static_original_all_six_catches_and_full_party_pc_delivery_remove_the_same_object_on_resume() {
    for c in STATIC_ORIGINAL_CASES {for full in [false,true] {
        if full&&c.species!="ZAPDOS" {continue;}
        let mut g=static_original_fixture(c,full,false);static_original_begin(&mut g,c,false);
        let enemy=static_original_capture(&mut g);
        assert_eq!(g.bag.count("MASTER_BALL"),0);assert!(g.dex_caught.iter().any(|s|s==c.species));
        let caught=if full {g.pc_boxes.iter().flat_map(|b|b.mons.iter()).find(|m|m.species==c.species)}else{g.party.iter().find(|m|m.species==c.species)}.expect("same captured individual delivered once");
        assert_eq!(caught.personality,enemy.personality);assert_eq!(caught.ivs,enemy.ivs);assert_eq!(caught.level,c.level);assert_eq!(caught.met_level,c.level);
        static_original_assert_permanent(&mut g,c);
    }}
}
#[test]
fn static_original_escape_reappears_on_reentry_for_legends_but_permanently_removes_electrodes() {
    for c in STATIC_ORIGINAL_CASES {
        let mut g=static_original_fixture(c,false,false);static_original_begin(&mut g,c,false);static_original_menu(&mut g);
        field082_tap(&mut g,GbButton::Right);field082_tap(&mut g,GbButton::Down);field082_tap(&mut g,GbButton::A);
        let texts=static_original_finish(&mut g,GbButton::B).join(" ");assert_eq!(g.battle_outcome,4);
        assert_eq!(g.bag.count("MASTER_BALL"),1);assert!(!g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));assert!(!static_original_present(&g,c));
        if c.species=="ELECTRODE" {static_original_assert_permanent(&mut g,c);}else {
            assert!(!g.has_flag(c.fought));assert!(g.has_flag(c.hidden));
            assert!(texts.contains("flew away"),"{}: {texts}",c.species);
            let (x,y)=g.actor.tile();g.enter_map(c.map,x,y);
            assert!(static_original_present(&g,c));assert!(!g.has_flag(c.hidden));assert!(!g.has_flag(c.fought));
        }
    }
}
#[test]
fn static_original_whiteout_abandons_the_caller_without_marking_the_encounter_complete() {
    for c in STATIC_ORIGINAL_CASES {
        let mut g=static_original_fixture(c,false,true);let stand=g.actor.tile();
        static_original_begin(&mut g,c,false);static_original_menu(&mut g);
        let whites=g.whiteouts;static_original_finish(&mut g,GbButton::A);
        assert_eq!(g.whiteouts,whites+1);assert!(matches!(g.battle_outcome,2|3));assert!(!g.has_flag(c.fought));
        g.enter_map(c.map,stand.0,stand.1);assert!(static_original_present(&g,c));
    }
}
#[test]
fn static_original_legacy_completed_save_markers_migrate_without_restoring_the_object() {
    for c in STATIC_ORIGINAL_CASES {
        let g=static_original_fixture(c,false,false);let mut save=g.to_save();save.story_flags.push(c.legacy.into());
        let unchanged=serde_json::to_value(&save).unwrap();let mut loaded=FireRedGame::new(c.map).unwrap();loaded.load_save(&save);
        assert_eq!(serde_json::to_value(&save).unwrap(),unchanged);
        assert!(loaded.has_flag(c.fought));assert!(loaded.has_flag(c.hidden));assert!(!static_original_present(&loaded,c));
        assert!(!loaded.story_flags.iter().any(|f|f==c.legacy));
        let next=loaded.to_save();assert!(next.flags.iter().any(|f|f==c.fought));assert!(next.flags.iter().any(|f|f==c.hidden));
    }
}

#[test]
fn static_original_teleport_uses_the_original_flee_branch_for_all_six_encounters() {
    for c in STATIC_ORIGINAL_CASES {
        let mut g=static_original_fixture(c,false,false);
        let mut mon=Mon::new_with_ivs(&g.pokedex,"ABRA",100,&["TELEPORT"],[31;6]);
        mon.apply_personality(10,&g.pokedex); // legal Timid outspeeds each encounter
        mon.ot_id=g.trainer_id;mon.ot_name=g.player_name.clone();mon.ot_female=Some(g.player_female);
        g.party=vec![mon];
        static_original_begin(&mut g,c,false);static_original_menu(&mut g);
        let texts=static_original_finish(&mut g,GbButton::A).join(" ");
        assert_eq!(g.battle_outcome,5);assert!(!g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
        assert!(!static_original_present(&g,c));
        if c.species=="ELECTRODE" {static_original_assert_permanent(&mut g,c);}else {
            assert!(!g.has_flag(c.fought));assert!(g.has_flag(c.hidden));assert!(texts.contains("flew away"));
            let (x,y)=g.actor.tile();g.enter_map(c.map,x,y);assert!(static_original_present(&g,c));
        }
    }
}
