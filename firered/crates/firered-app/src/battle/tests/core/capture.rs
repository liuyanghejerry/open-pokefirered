//! Capture regression tests.

use super::*;

/// M478: every battle message that names a mon prints its nickname
/// (`GetMonNickname`, pokemon.c) — the action prompt is the simplest
/// wired site: "What will X do?".
#[test]
fn battle_messages_print_the_nickname() {
    let mut b = test_battle(42);
    b.player.nickname = "SPARKY".into();
    b.prompt();
    assert_eq!(b.message, vec!["What will".to_string(), "SPARKY do?".to_string()]);
    // Nameless mons keep printing the species (the pre-M478 behaviour).
    b.player.nickname.clear();
    b.prompt();
    assert_eq!(
        b.message,
        vec!["What will".to_string(), "CHARMELEON do?".to_string()]
    );
}

#[test]
fn revealed_ghost_dodges_even_master_ball_and_keeps_enemy_turn() {
    let d = dex();
    for ball in ["POKE_BALL", "MASTER_BALL"] {
        let party = vec![Mon::new(&d, "SNORLAX", 50, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "MAROWAK", 30, 3);
        b.ghost_battle = true;
        settle_intro(&mut b, &d, &chart());
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b.bag.add(ball, 2);
        let before = b.bag.count(ball);
        b.use_item(&d, ball); b.finish_capture_prefix_for_test(&d);
        assert_eq!(b.bag.count(ball), before - 1);
        assert!(b.caught.is_none());
        let anim = b.ball_anim.as_ref().expect("a thrown ball, not a menu refusal");
        for t in 0..crate::ball_anim::choreo_len(&anim.choreo) {
            let frame = crate::ball_anim::frame_at(&anim.choreo, t);
            assert_eq!(frame.mon_scale, 1.0, "ghost is never pulled inside the ball");
            assert!(!frame.open);
        }
        for _ in 0..100 {
            b.update(&d, &chart(), &InputState::new());
            if b.ball_anim.is_none() { break; }
        }
        assert!(b.ball_anim.is_none(), "dodge animation returns to turn resolution");
        assert!(b.pending_ball.is_none());
        assert!(b.caught.is_none());
        assert!(b.script.iter().any(|s| matches!(s, Step::ShowText(text) if text.contains("dodged"))));
        assert!(b.script.iter().any(|s| matches!(s, Step::ExecuteSingleAction { player: false, .. })));
        single_test_tick_until(&mut b, &d, &chart(), |b| b.script.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, .. })));
        assert!(b.script.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, .. })));
        assert!(!b.script.iter().any(|s| matches!(s, Step::DexInfo { .. })));
    }
    // A living wild Marowak is still catchable; species is not the rule.
    let mut wild = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 50, &["TACKLE"])], "MAROWAK", 30, 3);
    wild.bag.add("MASTER_BALL", 1);
    wild.use_item(&d, "MASTER_BALL"); wild.finish_capture_prefix_for_test(&d);
    wild.finish_ball_throw(&d);
    assert_eq!(wild.caught.as_ref().unwrap().species, "MAROWAK");
}

#[test]
fn owned_capture_rate_and_breakout_move_use_scene_catalog() {
    let mut d=dex();
    let mut species=d.species("RATTATA").unwrap().clone();species.name="STUDIO_CAPTURE_FOE".into();species.catch_rate=3;
    d.apply_species_overrides([(species,firered_data::growth::SpeciesGrowth{growth_rate:"GROWTH_FAST".into(),learnset:vec![(1,"TACKLE".into())],evolutions:vec![],machines:vec![]})]);
    let mut mv=d.move_("TACKLE").unwrap().clone();mv.name="STUDIO_BREAKOUT_HIT".into();mv.accuracy=100;mv.power=60;
    d.apply_move_overrides([mv]);
    d.set_species_display_name("STUDIO_CAPTURE_FOE",Some("SPROUT".into())).unwrap();
    d.set_species_habitat("STUDIO_CAPTURE_FOE",3).unwrap();
    let party=vec![Mon::new(&d,"SNORLAX",50,&["TACKLE"])];
    let mut b=Battle::new(&d,party,"STUDIO_CAPTURE_FOE",20,3);
    b.enemy=Mon::new(&d,"STUDIO_CAPTURE_FOE",20,&["STUDIO_BREAKOUT_HIT"]);
    assert_eq!(b.enemy_catch_rate_for(&d),3);
    let hp=b.player.hp;
    let steps=b.plan_enemy_free_hit_with_catalog(&d);
    assert!(steps.iter().any(|s|matches!(s,Step::Attack{move_name,attacker_is_player:false,missed:false,..} if move_name=="STUDIO_BREAKOUT_HIT")));
    assert!(b.player.hp<hp);
    b.player.hp=hp;
    b.pending_ball=Some(PendingBall{outcome:firered_data::CatchOutcome::BrokeOut(0),ball:"POKE_BALL".into(),safari:false,safari_flee:false});
    b.finish_ball_throw(&d);
    single_test_tick_until(&mut b, &d, &chart(), |b| b.player.hp < hp);
    assert!(b.script.iter().any(|s|matches!(s,Step::Attack{move_name,attacker_is_player:false,..} if move_name=="STUDIO_BREAKOUT_HIT")));
    assert!(b.player.hp<hp);
    b.caught_new_dex=true;
    b.pending_ball=Some(PendingBall{outcome:firered_data::CatchOutcome::Caught,ball:"POKE_BALL".into(),safari:false,safari_flee:false});b.finish_ball_throw(&d);
    let index=b.script.iter().position(|step|matches!(step,Step::DexInfo{species} if species=="STUDIO_CAPTURE_FOE")).expect("registration must carry identity, not SPROUT display label");
    b.script_pos=index;b.apply_step_text();let info=b.dex_info.as_ref().unwrap();let expected=d.habitats().locate("STUDIO_CAPTURE_FOE").unwrap();assert_eq!((info.screen.category,info.screen.page,info.screen.slot),expected);
    assert!(DexInfo::for_species("STUDIO_CAPTURE_FOE").is_none());
    assert!(Pokedex::shared().species("STUDIO_CAPTURE_FOE").is_none());
    assert!(Pokedex::shared().move_("STUDIO_BREAKOUT_HIT").is_none());
}

/// Conditional ball bonuses reproduce Cmd_handleballthrow's ball
/// switch (NET/NEST/REPEAT/TIMER; DIVE stays ×1 — no underwater maps).
#[test]
fn conditional_ball_bonuses_match_decomp() {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 3);
    // NET ×3 on Water/Bug only (PSYDUCK is WATER).
    b.enemy = Mon::new(&d, "PSYDUCK", 10, &["TACKLE"]);
    assert_eq!(b.conditional_ball_bonus_for(&d, "NET_BALL"), 30);
    b.enemy = Mon::new(&d, "RATTATA", 10, &["TACKLE"]);
    assert_eq!(b.conditional_ball_bonus_for(&d, "NET_BALL"), 10);
    // NEST: 40-level below 40 (floor 10), ×1 from 40 up.
    b.enemy = Mon::new(&d, "RATTATA", 5, &["TACKLE"]);
    assert_eq!(b.conditional_ball_bonus_for(&d, "NEST_BALL"), 35);
    b.enemy = Mon::new(&d, "RATTATA", 45, &["TACKLE"]);
    assert_eq!(b.conditional_ball_bonus_for(&d, "NEST_BALL"), 10);
    // REPEAT ×3 only when the species is already caught.
    b.caught_species = vec!["RATTATA".into()];
    assert_eq!(b.conditional_ball_bonus_for(&d, "REPEAT_BALL"), 30);
    b.caught_species.clear();
    assert_eq!(b.conditional_ball_bonus_for(&d, "REPEAT_BALL"), 10);
    // TIMER: counter+10 cap 40 (battle_turn starts at 1).
    b.battle_turn = 1;
    assert_eq!(b.conditional_ball_bonus_for(&d, "TIMER_BALL"), 10);
    b.battle_turn = 31;
    assert_eq!(b.conditional_ball_bonus_for(&d, "TIMER_BALL"), 40);
    for ball in ["LUXURY_BALL", "PREMIER_BALL", "DIVE_BALL"] {
        assert_eq!(b.conditional_ball_bonus_for(&d, ball), 10, "{ball}");
    }
}

#[test]
fn timer_ball_all_native_counter_bytes_match_complete_rom_command() {
    let observed: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../assets/recreation-battle-pp/capture-command-rom/fixtures.json"
    )).unwrap();
    let d = dex();
    let mut b = Battle::new(&d,
        vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH"])], "RATTATA", 5, 3);
    let mut checked = 0;
    let mut saturated = None;
    for row in observed["cases"].as_array().unwrap() {
        if !row["label"].as_str().unwrap().starts_with("timer.") { continue; }
        let turn = row["input"]["turn"].as_u64().unwrap() as u32;
        let expected = row["multiplier"].as_u64().unwrap() as u8;
        b.battle_turn = turn + 1;
        assert_eq!(b.conditional_ball_bonus_for(&d, "TIMER_BALL"), expected,
            "actual Cmd_handleballthrow at counter byte {turn}");
        if turn == 255 { saturated = Some(expected); }
        checked += 1;
    }
    assert_eq!(checked, 256, "every native counter byte, including wrap");
    for turn in [257, 512, 65536, u32::MAX] {
        b.battle_turn = turn;
        assert_eq!(b.conditional_ball_bonus_for(&d, "TIMER_BALL"), saturated.unwrap(),
            "gBattleResults counter saturates at255; port turn={turn}");
    }
}

#[test]
fn actual_timer_ball_use_does_not_panic_on_long_battles_or_bill_player_pp() {
    let d = dex();
    for turn in [1, 31, 246, 247, 248, 256, 257, u32::MAX] {
        let mut b = Battle::new(&d,
            vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH"])], "RATTATA", 5, 3);
        settle_intro(&mut b, &d, &chart());
        b.battle_turn = turn;
        b.bag = firered_data::Bag::default();
        assert!(b.bag.add_with_items(d.items(), "TIMER_BALL", 1));
        let moves = b.player.moves.clone();
        b.use_item(&d, "TIMER_BALL"); b.finish_capture_prefix_for_test(&d);
        assert_eq!(b.bag.count("TIMER_BALL"), 0, "one physical ball at turn {turn}");
        assert!(b.pending_ball.is_some(), "actual ball use admitted at turn {turn}");
        assert_eq!(b.player.moves, moves, "ball command does not spend player move PP");
    }
}

/// MASTER_BALL bypasses the capture roll (the decomp forces 3 shakes
/// after the fact — battle_script_commands.c:9607).
#[test]
fn owned_ball_rules_drive_capture_animation_and_keep_identity() {
    let mut d=dex();let mut item=firered_data::ItemDb::shared().get("POKE_BALL").unwrap().clone();
    item.name="STUDIO_DRAFT_BALL".into();item.display="DRAFT BALL".into();
    d.set_preview_items(firered_data::ItemDb::with_overrides([item]));
    d.set_preview_item_effects(r#"{"STUDIO_DRAFT_BALL":{"kind":"ball","base":10,"bonus":10,"rule":"fixed","guaranteed":true,"art_source":"ULTRA_BALL"}}"#).unwrap();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",10,&["SCRATCH"])],"MEWTWO",70,7);
    b.bag=firered_data::Bag::default();assert!(b.bag.add_with_items(d.items(),"STUDIO_DRAFT_BALL",1));
    settle_intro(&mut b,&d,&chart());b.use_item(&d,"STUDIO_DRAFT_BALL"); b.finish_capture_prefix_for_test(&d);
    assert_eq!(b.bag.count("STUDIO_DRAFT_BALL"),0);assert_eq!(b.ball_anim.as_ref().unwrap().kind,crate::ball_anim::BallKind::Ultra);
    assert!(b.message.iter().any(|m|m.contains("DRAFT BALL")));
    for _ in 0..800 {b.update(&d,&chart(),&InputState::new());if b.debug_caught().is_some(){break;}}
    let caught=b.debug_caught().unwrap();assert_eq!(caught.species,"MEWTWO");assert_eq!(caught.capture_ball,"STUDIO_DRAFT_BALL");
    assert_eq!(crate::ball_anim::BallKind::from_mon(caught),crate::ball_anim::BallKind::Ultra);
    let stored=serde_json::to_string(caught).unwrap();assert!(!stored.contains("preview_item_effects"));assert!(stored.contains("STUDIO_DRAFT_BALL"));
    d.set_preview_item_effects(r#"{"STUDIO_DRAFT_BALL":{"kind":"ball","base":10,"bonus":10,"rule":"fixed","guaranteed":true,"art_source":"GREAT_BALL"}}"#).unwrap();
    assert_eq!(crate::ball_anim::BallKind::from_mon(caught),crate::ball_anim::BallKind::Ultra);
    let mut fresh=Mon::new(&d,"CHARMANDER",10,&["SCRATCH"]);fresh.capture_ball="STUDIO_DRAFT_BALL".into();assert_eq!(crate::ball_anim::BallKind::from_mon(&fresh),crate::ball_anim::BallKind::Great);
    let mut trainer=Battle::new_trainer(&d,vec![fresh],vec![Mon::new(&d,"RATTATA",10,&["TACKLE"])],"TESTER".into(),5);
    trainer.bag.add_with_items(d.items(),"STUDIO_DRAFT_BALL",1);trainer.use_item(&d,"STUDIO_DRAFT_BALL"); trainer.finish_capture_prefix_for_test(&d);assert_eq!(trainer.bag.count("STUDIO_DRAFT_BALL"),0);assert!(trainer.ball_anim.is_none());assert!(trainer.trainer_ball.is_some(),"owned physical ball enters the original trainer-block script");
    // A non-guaranteed draft ball must use the native random capture roll.
    d.set_preview_item_effects(r#"{"STUDIO_DRAFT_BALL":{"kind":"ball","base":10,"bonus":10,"rule":"fixed","guaranteed":false,"art_source":"GREAT_BALL"}}"#).unwrap();
    for seed in [1,7,31] {
        let party=vec![Mon::new(&d,"CHARMANDER",10,&["SCRATCH"])];
        let mut draft=Battle::new(&d,party.clone(),"MEWTWO",70,seed);
        let mut native=Battle::new(&d,party,"MEWTWO",70,seed);
        draft.bag=firered_data::Bag::default();draft.bag.add_with_items(d.items(),"STUDIO_DRAFT_BALL",1);
        native.bag=firered_data::Bag::default();native.bag.add("POKE_BALL",1);
        draft.use_item(&d,"STUDIO_DRAFT_BALL"); draft.finish_capture_prefix_for_test(&d);native.use_item(&d,"POKE_BALL"); native.finish_capture_prefix_for_test(&d);
        assert_eq!(draft.pending_ball.as_ref().unwrap().outcome,native.pending_ball.as_ref().unwrap().outcome);
        assert_eq!(draft.bag.count("STUDIO_DRAFT_BALL"),0);
    }
    assert!(firered_data::studio_items::effect("STUDIO_DRAFT_BALL").is_none());
}

#[test]
fn master_ball_always_catches() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH"])];
    // MEWTWO: catch rate 3, full HP — a normal roll would never land.
    let mut b = Battle::new(&d, party, "MEWTWO", 70, 7);
    b.bag = firered_data::Bag::starter();
    b.bag.slots.clear();
    b.bag.add("MASTER_BALL", 1);
    settle_intro(&mut b, &d, &c);
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::Right); // cursor to BAG (the grid's top-right cell)
    b.update(&d, &c, &a);
    let mut a2 = InputState::new();
    a2.begin_frame();
    a2.press(GbButton::A); // open the bag
    b.update(&d, &c, &a2);
    // The ball's pocket (POKE BALLS), its row, then the A menu's USE
    // (`OpenContextMenu` → `Task_ItemMenuAction_BattleUse`).
    let mut tap = |btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update(&d, &c, &i);
    };
    tap(GbButton::Right); // pocket tab
    tap(GbButton::A); // the row's A menu
    tap(GbButton::A); // USE
    // Advance only the real used-item printer/controller prefix, leaving
    // the movie at its initial frame for the existing result assertions.
    b.finish_capture_prefix_for_test(&d);
    // The throw now plays the ball choreography; run it to the landing.
    let idle = InputState::new();
    for _ in 0..700 {
        if b.ball_anim.is_none() {
            break;
        }
        b.update(&d, &c, &idle);
    }
    // The result text needs one more A (or the 60-frame auto-advance).
    let idle2 = InputState::new();
    for _ in 0..80 {
        if b.debug_caught().is_some() {
            break;
        }
        b.update(&d, &c, &idle2);
    }
    assert!(
        b.debug_caught().map(|m| m.species == "MEWTWO").unwrap_or(false),
        "master ball never fails"
    );
}

#[test]
fn quick_claw_native_nonholders_and_safari_consume_shared_turn_draw() {
    let d=dex();let c=chart();
    for seed in 0..32 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"PIDGEY",30,seed);
        b.player.held_item=None;b.enemy.held_item=None;b.enemy.moves=vec![("SPLASH".into(),40)];
        b.player.speed=1;b.enemy.speed=999;b.rng=EncounterRng::new(seed);
        let mut expected=b.rng.clone();
        for _ in 0..2 {
            let draw=expected.next(65536);advance_wild_opponent_choice_rng(&mut expected,&[0]);
            b.plan_turn(&d,&c,"SPLASH");
            assert_eq!(u32::from(b.random_turn_number),draw);
            assert!(!b.player_quick_claw && !b.enemy_quick_claw);
            assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
        }
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();let draw=expected.next(65536);
        for _ in 0..4 {expected.next(16);}
        let fled=expected.next(100)<b.safari_flee_pct_now();
        b.safari=true;b.begin_safari_selection();
        for _ in 0..8 {b.update(&d,&c,&InputState::new());}
        assert_eq!(b.safari_projection().unwrap()["enemy_action"],if fled {"Flee"}else{"Watch"});
        assert_eq!(u32::from(b.random_turn_number),draw);
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }
}

/// Ordinary wild controller samples occupied slots without running AI.
#[test]
fn capture_native_choice_precedes_shakes_and_failure_never_reselects() {
    let d=dex();let c=chart();let mut observed=[false;4];
    for seed in 0..128 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"PIDGEY",30,seed);
        b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy.ability=None;
        b.enemy.max_hp=15;b.enemy.hp=15;b.bag.add("POKE_BALL",1);
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
        expected.next(65536);advance_wild_opponent_choice_rng(&mut expected,&[0]);
        let result=(0..4).find(|_|expected.next(65536)>=49931)
            .map_or(firered_data::CatchOutcome::Caught,|n|firered_data::CatchOutcome::BrokeOut(n as u8));
        b.use_item(&d, "POKE_BALL"); b.finish_capture_prefix_for_test(&d);
        assert_eq!(b.pending_ball.as_ref().unwrap().outcome,result,"seed {seed}");
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
        assert_eq!(b.pending_ball_enemy_action,Some(EnemyChoice::Move("SPLASH".into())));
        let first=b.enemy_first_turn;let before=b.rng.clone();
        // Continuation consumes the saved choice without another RNG pick.
        b.finish_ball_throw(&d);
        assert_eq!((b.rng.state(),b.rng.calls()),(before.state(),before.calls()),"no second selection or damage RNG for Splash");
        assert!(b.pending_ball_enemy_action.is_none());
        if let firered_data::CatchOutcome::BrokeOut(n)=result {
            observed[n as usize]=true;
            assert_eq!(b.enemy.moves[0].1,40,"breakout text precedes opponent action");
            single_test_tick_until(&mut b,&d,&c,|b|b.enemy.moves[0].1==39);
            assert_eq!(b.enemy.moves[0].1,39);assert_eq!(b.enemy_first_turn,first);
            assert!(b.script.iter().any(|step|matches!(step,Step::Attack {attacker_is_player:false,move_name,..} if move_name=="SPLASH")));
        } else {assert_eq!(b.enemy.moves[0].1,40);}
    }
    assert_eq!(observed,[true;4]);
    // Invalid throw never selects an action.
    let mut b=roaming_board(&d,"SPLASH");b.bag=firered_data::Bag::default();let before=b.rng.clone();b.use_item(&d, "POKE_BALL"); b.finish_capture_prefix_for_test(&d);
    assert_eq!((b.rng.state(),b.rng.calls()),(before.state(),before.calls()));
    assert!(b.pending_ball_enemy_action.is_none());
    let _=c;
}

#[test]
fn capture_native_automatic_catch_still_selects_enemy_without_using_move() {
    let d=dex();let mut b=Battle::new(&d,vec![Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"PIDGEY",30,19);
    b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy.hp=1;b.enemy_status=StatusCondition::Sleep(4);
    b.bag.add("POKE_BALL",1);let mut expected=b.rng.clone();expected.next(65536);advance_wild_opponent_choice_rng(&mut expected,&[0]);
    b.use_item(&d, "POKE_BALL"); b.finish_capture_prefix_for_test(&d);
    assert_eq!(b.pending_ball.as_ref().unwrap().outcome,firered_data::CatchOutcome::Caught);
    assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    b.finish_ball_throw(&d);assert!(b.pending_ball_enemy_action.is_none());
    assert_eq!(b.enemy.moves[0].1,40);assert_eq!(b.enemy_status,StatusCondition::Sleep(4));
}

#[test]
fn capture_native_master_ball_consumes_one_shake_draw_after_choice() {
    let d=dex();
    for seed in 0..32 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"SUICUNE",50,seed);
        b.enemy.moves=vec![("SPLASH".into(),40)];b.bag.add("MASTER_BALL",1);
        let mut expected=b.rng.clone();expected.next(65536);advance_wild_opponent_choice_rng(&mut expected,&[0]);expected.next(65536);
        b.use_item(&d, "MASTER_BALL"); b.finish_capture_prefix_for_test(&d);
        assert_eq!(b.pending_ball.as_ref().unwrap().outcome,firered_data::CatchOutcome::Caught);
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
        b.finish_ball_throw(&d);assert_eq!(b.enemy.moves[0].1,40);assert!(b.pending_ball_enemy_action.is_none());
    }
}

#[test]
fn capture_native_focus_prepares_before_ball_and_saved_roamer_run_survives_changes() {
    let d=dex();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"PIDGEY",30,0);
    b.enemy.moves=vec![("FOCUS_PUNCH".into(),20)];b.bag.add("POKE_BALL",1);
    let seed=(0..10000).find(|seed| {
        let mut rng=EncounterRng::new(*seed);rng.next(65536);advance_wild_opponent_choice_rng(&mut rng,&[0]);
        rng.next(65536)>=49931
    }).unwrap();
    b.rng=EncounterRng::new(seed);b.use_item(&d, "POKE_BALL"); b.finish_capture_prefix_for_test(&d);
    assert!(b.ball_anim.is_none());assert!(b.pending_ball.is_none());
    assert!(matches!(b.script.first(),Some(Step::PlayLabelAnim {label:"General_FocusPunchSetUp",..})));
    assert!(matches!(b.script.last(),Some(Step::BeginBallThrow {..})));
    let c=chart();let mut input=InputState::new();
    for frame in 0..1000 {
        if b.ball_anim.is_some() {break;}
        input.begin_frame();if frame%2==0 {input.press(GbButton::A);} else {input.release(GbButton::A);}
        b.update(&d,&c,&input);
    }
    assert!(b.ball_anim.is_some(),"the controller reaches the throw after preparation");
    assert!(b.move_anim.is_none(),"Focus Punch preparation ended before the ball starts");
    b.finish_ball_throw(&d);
    assert!(!b.script.iter().any(|step|matches!(step,Step::PlayLabelAnim {label:"General_FocusPunchSetUp",..})),"no second preparation after break-out");
    let mut b=roaming_board(&d,"SPLASH");b.enemy.species="PIDGEY".into();b.enemy.max_hp=15;b.enemy.hp=15;
    let seed=(0..10000).find(|seed| {
        let mut rng=EncounterRng::new(*seed);rng.next(65536);for _ in 0..4 {rng.next(16);}
        rng.next(65536)>=49931
    }).unwrap();
    b.bag.add("POKE_BALL",1);b.rng=EncounterRng::new(seed);b.use_item(&d, "POKE_BALL"); b.finish_capture_prefix_for_test(&d);
    assert_eq!(b.pending_ball_enemy_action,Some(EnemyChoice::Run));
    assert!(matches!(b.pending_ball.as_ref().unwrap().outcome,firered_data::CatchOutcome::BrokeOut(_)));
    b.player.ability=Some("SHADOW_TAG".into());
    let before=b.rng.clone();b.finish_ball_throw(&d);
    assert!(b.script.iter().any(|s|matches!(s,Step::ExecuteSingleRun)));
    single_test_tick_until(&mut b,&d,&c,|b|b.script.iter().any(|s|matches!(s,Step::End(BattleOutcome::Fled))));
    assert!(b.script.iter().any(|step|matches!(step,Step::End(BattleOutcome::Fled))));
    assert_eq!((b.rng.state(),b.rng.calls()),(before.state(),before.calls()));
}

#[test]
fn roamer_run_after_failed_capture_and_switch_keeps_native_action() {
    let d=dex();let c=chart();
    let mut b=roaming_board(&d,"SPLASH");
    b.pending_ball=Some(PendingBall {outcome:firered_data::CatchOutcome::BrokeOut(0),ball:"POKE_BALL".into(),safari:false,safari_flee:false});
    let hp=b.player.hp;b.finish_ball_throw(&d);
    assert!(matches!(b.script.first(),Some(Step::ShowText(text)) if text.contains("broke free")));
    assert!(b.script.iter().any(|s|matches!(s,Step::ExecuteSingleRun)));
    single_test_tick_until(&mut b,&d,&c,|b|b.script.iter().any(|s|matches!(s,Step::End(BattleOutcome::Fled))));
    assert!(b.script.iter().any(|step|matches!(step,Step::End(BattleOutcome::Fled))));
    assert_eq!(b.player.hp,hp);
    let mut b=roaming_board(&d,"SPLASH");
    b.party.push(Mon::new(&d,"WOBBUFFET",30,&["SPLASH"]));b.pending_switch=Some(1);
    let steps=b.plan_turn(&d,&c,"SPLASH");
    assert_eq!(b.player.species,"WOBBUFFET");assert_eq!(b.player.ability.as_deref(),Some("SHADOW_TAG"));
    assert!(steps.iter().any(|step|matches!(step,Step::End(BattleOutcome::Fled))),
        "ability was checked before switch; HandleAction_Run only rechecks escape bits");
}

#[test]
fn capture_stat_request_precedes_registration_and_is_consumed_once() {
    let d = dex();
    for ball in ["POKE_BALL", "MASTER_BALL", "SAFARI_BALL"] {
        for safari in [false, true] {
            let mut b = Battle::new(&d, vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])], "RATTATA", 2, 1);
            b.caught_new_dex = true;
            b.start_ball_anim(ball.into(), firered_data::CatchOutcome::Caught, safari, false);
            b.finish_ball_throw(&d);
            assert!(b.caught.is_some());
            assert!(b.dex_info.is_none());
            assert!(!b.is_over());
            assert_eq!(b.caught_in_safari, ball == "SAFARI_BALL");
            assert_eq!(b.take_capture_stat_request(), ball != "SAFARI_BALL");
            assert!(!b.take_capture_stat_request(), "one script increment per catch");
        }
    }
    let mut failed = Battle::new(&d, vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])], "RATTATA", 2, 1);
    failed.start_ball_anim("POKE_BALL".into(), firered_data::CatchOutcome::BrokeOut(3), false, false);
    failed.finish_ball_throw(&d);
    assert!(!failed.take_capture_stat_request());
}

#[test]
fn caught_transform_keeps_original_identity_and_live_wounds() {
    let d = dex(); let c = chart();
    let mut player = Mon::new(&d,"MAGIKARP",40,&["SPLASH"]); player.speed = 1;
    let mut b = Battle::new(&d,vec![player],"DITTO",40,0);
    b.enemy.moves = vec![("TRANSFORM".into(),10)]; b.enemy.speed = 250;
    let original = b.enemy.clone();
    b.plan_turn(&d,&c,"SPLASH"); assert!(b.enemy_transformed);
    assert_eq!(b.enemy.species,"MAGIKARP");
    // Cmd_handleballthrow intentionally uses the transformed species;
    // Cmd_givecaughtmon instead gives the original gEnemyParty member.
    assert_eq!(b.enemy_catch_rate(),d.species("MAGIKARP").unwrap().catch_rate);
    assert_eq!(b.conditional_ball_bonus("NET_BALL"),30);
    b.enemy.hp -= 7; let hp = b.enemy.hp;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.held_item = Some("LEFTOVERS".into());
    b.enemy.moves[0].1 = 1;
    b.start_ball_anim("MASTER_BALL".into(),firered_data::CatchOutcome::Caught,false,false);
    b.finish_ball_throw(&d);
    let caught = b.caught.as_ref().unwrap();
    assert_eq!(caught.species,"DITTO"); assert_eq!(caught.nickname,original.nickname);
    assert_eq!(caught.ivs,original.ivs); assert_eq!(caught.ability,original.ability);
    assert_eq!(caught.personality,original.personality);
    assert_eq!(caught.moves,vec![("TRANSFORM".into(),9)]);
    assert_eq!(caught.hp,hp); assert_eq!(caught.status,Some(StatusCondition::Sleep(3)));
    assert_eq!(caught.held_item.as_deref(),Some("LEFTOVERS"));
    let mut party = b.party.clone(); b.finish(&mut party,&mut firered_data::Bag::default());
    assert_eq!(party[1].species,"DITTO"); assert_eq!(party[1].hp,hp);
    assert_eq!(party[1].moves,vec![("TRANSFORM".into(),9)]);
}

#[test]
fn capture_backdrop_survives_dex_close_with_original_form_and_shiny_palette() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex(); let c = chart();
    for (species,personality) in [("CHARMANDER",0),("UNOWN",1),("SPINDA",0x12345678)] {
        for shiny in [false,true] {
            let mut b = Battle::new(&d,vec![Mon::new(&d,"SQUIRTLE",40,&["SPLASH"])],species,40,0);
            // This regression exercises the retained registration page,
            // including non-Kanto forms after the National Dex upgrade.
            b.national_dex_enabled = true;
            b.enemy.apply_personality(personality,&d); b.enemy.shiny = shiny;
            b.caught_new_dex = true;
            b.start_ball_anim("MASTER_BALL".into(),firered_data::CatchOutcome::Caught,false,false);
            b.finish_ball_throw(&d);
            b.script_pos = b.script.iter().position(|s| matches!(s,Step::DexInfo {..})).unwrap();
            b.apply_step_text();
            assert!(!b.dex_info.as_ref().unwrap().uses_registration_gate());
            // Drive the real displaydexinfo white fade and page owner;
            // changing the page's zoom clock cannot retire case1's fade.
            for _ in 0..600 {
                if b.dex_info.as_ref().unwrap().screen.ready() { break; }
                b.dex_registration_vblank();
                b.update(&d,&c,&InputState::new());
            }
            assert!(b.dex_info.as_ref().unwrap().screen.ready());
            let mut key = InputState::new(); key.begin_frame(); key.press(GbButton::A);
            b.dex_registration_vblank();
            b.update(&d,&c,&key);
            for _ in 0..100 {
                if b.dex_info.is_none() {break;}
                b.dex_registration_vblank();
                b.update(&d,&c,&InputState::new());
            }
            assert!(b.dex_info.is_none()); assert!(b.caught_backdrop);
            assert!(matches!(b.phase,BattlePhase::NicknameAsk {cursor:0}));
            wait_for_capture_nickname_choice(&mut b,&d,&c);
            let icons = firered_data::IconDb::shared();
            let normal = icons.front_for(species,personality).unwrap();
            let tinted = if shiny {firered_data::battle_bg::tint_shiny(species,&normal)} else {None};
            let art = tinted.as_deref().unwrap_or(&normal);
            let mut fb = FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK); b.draw(&mut fb);
            for y in 0..64usize {for x in 0..64usize {
                let i=(y*64+x)*4;
                if art[i+3] != 0 {
                    let o=((y+32)*240+x+88)*4;
                    assert_eq!(&fb.data[o..o+4],&art[i..i+4],"{species},shiny={shiny}");
                }
            }}
            let before = fb.data.clone();
            b.dex_registration_vblank();
            b.update(&d,&c,&InputState::new()); b.draw(&mut fb);
            assert_eq!(fb.data,before,"the nickname wait keeps the rebuilt screen");
        }
    }
}

#[test]
fn caught_naming_fast_fade_preserves_the_registered_backdrop_and_yes_no() {
    use dotzuki_engine::render_config::RenderConfig;
    let d=dex(); let c=chart();
    for (species,pid) in [("RATTATA",0),("UNOWN",1),("SPINDA",0x12345678)] { for shiny in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SQUIRTLE",40,&["SPLASH"])],species,40,0);
        b.enemy.apply_personality(pid,&d); b.enemy.shiny=shiny;
        b.start_ball_anim("MASTER_BALL".into(),firered_data::CatchOutcome::Caught,false,false);
        b.finish_ball_throw(&d); b.caught_backdrop=true;
        b.script_pos=b.script.iter().position(|s|matches!(s,Step::NicknameAsk)).unwrap();
        b.apply_step_text();
        wait_for_capture_nickname_choice(&mut b,&d,&c);
        let mut raw=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK); b.draw(&mut raw);
        let icons=firered_data::IconDb::shared();
        let art=icons.front_for(species,pid).unwrap();
        let mut obj=vec![false;240*160];
        for y in 0..64usize {for x in 0..64usize {
            if art[(y*64+x)*4+3]!=0 {obj[(y+32)*240+x+88]=true;}
        }}
        let original_name=b.caught.as_ref().unwrap().nickname.clone();
        let script_pos=b.script_pos;
        let mut key=InputState::new(); key.begin_frame(); key.press(GbButton::A); b.update(&d,&c,&key);
        let mut frames=0;
        while !b.awaiting_caught_naming() {
            let fade=b.caught_naming_enter_fade().unwrap();
            let (bg_reduction,obj_reduction)=(fade.bg_reduction(),fade.obj_reduction());
            let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK); b.draw(&mut actual);
            for (i,(got,original)) in actual.data.chunks_exact(4).zip(raw.data.chunks_exact(4)).enumerate() {
                let reduction=if obj[i] {obj_reduction} else {bg_reduction};
                for channel in 0..3 {
                    let v=if reduction==0 {original[channel]} else {
                        let n=(original[channel]>>3).saturating_sub(reduction); (n<<3)|(n>>2)
                    };
                    assert_eq!(got[channel],v,"{species} shiny={shiny} frame={frames} pixel={i} channel={channel}");
                }
            }
            assert!(!b.caught_was_delivered());
            assert_eq!(b.script_pos,script_pos);
            assert_eq!(b.caught.as_ref().unwrap().nickname,original_name);
            let mut noise=InputState::new(); noise.begin_frame(); noise.press(GbButton::B); noise.press(GbButton::Down);
            b.update(&d,&c,&noise);
            frames+=1; assert!(frames<=40);
        }
        assert_eq!(frames,36,"two passes in YES frame, thirty remaining passes, five finishing calls, then case 2");
        assert!(b.nicknaming);
    } }
}

#[test]
fn capture_nickname_yes_no_window_draws_and_moves_native_cursor() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex(); let c = chart();
    let mut b = Battle::new(&d,vec![Mon::new(&d,"SQUIRTLE",40,&["SPLASH"])],"DITTO",40,0);
    b.start_ball_anim("MASTER_BALL".into(),firered_data::CatchOutcome::Caught,false,false);
    b.finish_ball_throw(&d); b.caught_backdrop = true;
    b.script_pos = b.script.iter().position(|s| matches!(s,Step::NicknameAsk)).unwrap(); b.apply_step_text();
    wait_for_capture_nickname_choice(&mut b,&d,&c);
    let mut fb = FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK); b.draw(&mut fb);
    let top = fb.data.clone();
    let mut key = InputState::new(); key.begin_frame(); key.press(GbButton::Down); b.update(&d,&c,&key);
    assert!(matches!(b.phase,BattlePhase::NicknameAsk {cursor:1})); b.draw(&mut fb);
    let mut opaque = 0;
    for y in 0..16usize { for x in 0..8usize {
        let index=BATTLE_YES_NO_CURSOR[y*8+x];
        if index != 0 {
            opaque += 1;
            let p=((y+72)*240+x+192)*4;
            let q=((y+88)*240+x+192)*4;
            let colour=firered_data::text_window_gen::USER_FRAME_PALETTES[user_frame_type() as usize % 10][index as usize];
            let expected=[colour[0],colour[1],colour[2],255];
            assert_eq!(&top[p..p+4],&expected);
            assert_eq!(&fb.data[q..q+4],&expected);
            assert_eq!(&fb.data[p..p+4],&[255,255,255,255]);
        }
    }}
    assert!(opaque > 20,"native two-tile cursor is visible");
    let mut key = InputState::new(); key.begin_frame(); key.press(GbButton::A); b.update(&d,&c,&key);
    assert!(!b.nicknaming); assert_eq!(b.outcome,None);
    for _ in 0..2 { // case4, givecaughtmon; neither writes the outcome.
        b.update(&d,&c,&InputState::new());
        assert_eq!(b.outcome,None);
    }
    b.update(&d,&c,&InputState::new());
    assert_eq!(b.outcome,Some(BattleOutcome::Caught));
    assert!(!b.is_over(),"the outer action runner must still finish");
}

#[test]
fn capture_registration_uses_original_species_not_nickname_or_transform() {
    let d = dex(); let c = chart();
    for nickname in ["", "COPY"] { for transformed in [false,true] {
        let mut player = Mon::new(&d,"MAGIKARP",40,&["SPLASH"]); player.speed = 1;
        let mut b = Battle::new(&d,vec![player],"DITTO",40,0);
        b.enemy.nickname = nickname.into(); b.enemy.speed = 250;
        b.enemy.moves = vec![("TRANSFORM".into(),10)];
        if transformed { b.plan_turn(&d,&c,"SPLASH"); }
        b.caught_new_dex = true;
        b.start_ball_anim("MASTER_BALL".into(),firered_data::CatchOutcome::Caught,false,false);
        b.finish_ball_throw(&d);
        let who = if nickname.is_empty() {"DITTO"} else {nickname};
        assert!(b.script.iter().any(|s| matches!(s,Step::NativeText {string_id:271,text:t,suffix}
            if t == &format!("{who}'s data was\nadded to the POKéDEX.") && suffix == &[0xfb])));
        let page = b.script.iter().position(|s| matches!(s,Step::DexInfo {species} if species == "DITTO")).unwrap();
        b.script_pos = page; b.apply_step_text();
        assert_eq!(b.dex_info.as_ref().unwrap().screen.species,"DITTO");
        assert_eq!(b.caught.as_ref().unwrap().species,"DITTO");
    } }
}

#[test]
fn repeat_ball_checks_transformed_species_caught_flag() {
    let d = dex(); let c = chart();
    for original_caught in [false,true] { for copied_caught in [false,true] {
        let mut player = Mon::new(&d,"MAGIKARP",40,&["SPLASH"]); player.speed = 1;
        let mut b = Battle::new(&d,vec![player],"DITTO",40,0);
        b.enemy.moves = vec![("TRANSFORM".into(),10)]; b.enemy.speed = 250;
        if original_caught { b.caught_species.push("DITTO".into()); }
        if copied_caught { b.caught_species.push("MAGIKARP".into()); }
        assert_eq!(b.conditional_ball_bonus("REPEAT_BALL"),if original_caught {30} else {10});
        b.plan_turn(&d,&c,"SPLASH"); assert!(b.enemy_transformed);
        assert_eq!(b.conditional_ball_bonus("REPEAT_BALL"),if copied_caught {30} else {10});
    } }
}

/// FRLG shiny odds: GET_SHINY_VALUE(otId, personality) < 8 of 65536
/// (exactly 1/8192). Over one fixed upper half and all 65536 lower
/// halves the XOR fold visits every 16-bit value exactly once, so the
/// hit count is exactly SHINY_ODDS.
#[test]
fn shiny_odds_match_frlg() {
    let ot_id = 0xA35B_1E4D_u32;
    let hits = (0..65536u32)
        .map(|lo| (ot_id & 0xFFFF_0000) | lo)
        .filter(|&p| {
            let v = ot_id ^ p;
            ((v >> 16) ^ (v & 0xFFFF)) < 8
        })
        .count();
    assert_eq!(hits, 8, "8 of 65536 personalities are shiny at 1/8192");
    // Known pair: TID 0 + personality 0 folds to 0 — shiny.
    let mut m = Mon::new(&dex(), "PIDGEY", 3, &["TACKLE"]);
    m.ot_id = 0;
    m.personality = 0;
    assert_eq!(m.shiny_value(), 0);
}

/// Dump the safari battle screen for eyeballing (writes /tmp, ignored by
/// default): `cargo test -p firered-app -- --ignored safari_frame_dump`.
#[test]
#[ignore]
fn safari_frame_dump() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new_safari(&d, party, "NIDORAN_F", 22, 3, [31; 6]);
    settle_intro(&mut b, &d, &c);
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    b.draw(&mut fb);
    let mut png = Vec::new();
    png.extend_from_slice(&[0x89, b'P', b'N', b'G']);
    std::fs::write(crate::regression_scratch_dir().join("safari_frame.rgba"), &fb.data).unwrap();
    let _ = png;
}

/// M412: the player's side shows the trainer's back picture until the
/// send-out swaps in the mon's back sprite (`PlayerHandleDrawTrainerPic`,
/// sliding in from x2 = 240 at 2 px per frame), and a Safari Zone battle
/// keeps it — no mon is ever sent there. The ROM's own intro frame pins
/// the rest position (48, 48) pixel-for-pixel (docs/regression-m412).
#[test]
fn player_back_pic_slides_in_and_stays_in_safari() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
    let art = firered_data::battle_bg::trainer_back_pic("red").unwrap();
    let fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    // How many of the picture's pixels are on screen at its rest position.
    let matches = |f: &FrameBuffer| {
        let mut n = 0;
        for y in 0..64usize {
            for x in 0..64usize {
                let i = (y * 64 + x) * 4;
                if art[i + 3] == 0 {
                    continue;
                }
                let sx = firered_data::battle_bg::TRAINER_BACK_PIC_X as usize + x;
                let sy = firered_data::battle_bg::TRAINER_BACK_PIC_Y as usize + y;
                if sx >= 240 {
                    continue;
                }
                let o = (sy * 240 + sx) * 4;
                if f.data[o..o + 3] == art[i..i + 3] {
                    n += 1;
                }
            }
        }
        n
    };

    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 5, 3);
    let mut f = fb();
    b.draw(&mut f);
    assert_eq!(matches(&f), 0, "the picture starts off-screen (x2 = 240)");
    let mut idle = InputState::new();
    for _ in 0..120 {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    let mut f2 = fb();
    b.draw(&mut f2);
    assert!(matches(&f2) > 500, "the picture slid home ({} px)", matches(&f2));

    // The greeting only types once the lead-in has played.
    for _ in 0..INTRO_LEAD_FRAMES {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }

    // Clearing the intro sends the mon out; the picture slides away with
    // the throw (SEND_OUT_TRAINER_OUT frames, docs/regression-m420).
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    // "Go!" types out (SEND_OUT_LEAD past its last character) and then the
    // throw carries the picture off.
    for _ in 0..(SEND_OUT_LEAD + 64 + SEND_OUT_TRAINER_OUT + 4) {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    let mut f3 = fb();
    b.draw(&mut f3);
    assert!(matches(&f3) < 50, "the mon replaced the picture ({} px)", matches(&f3));

    // Safari: it stays for the whole battle (and the slide still runs out).
    let mut s = Battle::new_safari(&d, party, "NIDORAN_F", 22, 3, [31; 6]);
    settle_intro(&mut s, &d, &c);
    for _ in 0..120 {
        idle.begin_frame();
        s.update(&d, &c, &idle);
    }
    let mut f4 = fb();
    s.draw(&mut f4);
    assert!(matches(&f4) > 500, "safari keeps the picture ({} px)", matches(&f4));
}

/// M411: a Safari Zone battle draws the real safari healthbox in the
/// player's slot (healthbox_safari.png at (126, 56) — two 64x64 sprites at
/// the player's healthbox centre) with the ROM's two runtime texts:
/// "SAFARI BALLS" pasted from tile 2 and "Left: N" right-aligned to x 47
/// of the block pasted at tile 22.
#[test]
fn safari_battle_draws_the_safari_healthbox() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new_safari(&d, party, "NIDORAN_F", 22, 3, [31; 6]);
    b.bag = firered_data::Bag::starter();
    settle_intro(&mut b, &d, &c);
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    b.draw(&mut fb);
    let at = |x: usize, y: usize| {
        let o = (y * 240 + x) * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    };
    // The box art lands at (126, 56): its first opaque pixel is the top
    // border at art (1, 2).
    let art = firered_data::battle_bg::healthbox_safari();
    let art_px = |x: usize, y: usize| {
        let i = (y * 128 + x) * 4;
        [art[i], art[i + 1], art[i + 2]]
    };
    let first_opaque = (0..128 * 64)
        .map(|i| (i % 128, i / 128))
        .find(|&(x, y)| art[(y * 128 + x) * 4 + 3] != 0)
        .expect("safari art has opaque pixels");
    assert_eq!(
        at(126 + first_opaque.0, 56 + first_opaque.1),
        art_px(first_opaque.0, first_opaque.1),
        "safari box art lands at (126, 56)"
    );
    // The two texts are drawn in the healthbox ink near their slots.
    let ink = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
    let text_px = (56..70)
        .flat_map(|y| (140..210).map(move |x| (x, y)))
        .filter(|(x, y)| at(*x as usize, *y as usize) == ink)
        .count();
    assert!(text_px > 20, "SAFARI BALLS ink drawn ({text_px} px)");
    let left_px = (72..86)
        .flat_map(|y| (170..226).map(move |x| (x, y)))
        .filter(|(x, y)| at(*x as usize, *y as usize) == ink)
        .count();
    assert!(left_px > 10, "Left: N ink drawn ({left_px} px)");
}

/// The safari flee table is `Cmd_if_random_safari_flee`'s own
/// (src/battle_ai_script_commands.c:1713-1736): a live rock counter
/// doubles the escape factor (cap 20), bait quarters it (floor 1), and
/// either is `* 5` percent. The bait branch divides *before* it
/// multiplies, so a CHANSEY (factor 9) calms to 10%, not the 11% a
/// `(factor * 5) / 4` reading gives.
#[test]
fn the_safari_flee_table_is_the_ais_own() {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    // MAGIKARP's own flee rate is 0, so the factor floors at 2.
    let mut magi = Battle::new_safari(&d, party.clone(), "MAGIKARP", 20, 3, [0; 6]);
    assert_eq!(magi.debug_safari_flee_pct_now(), 10, "no counter");
    magi.debug_set_safari_counters(1, 0);
    assert_eq!(magi.debug_safari_flee_pct_now(), 20, "rock doubles");
    magi.debug_set_safari_counters(0, 1);
    assert_eq!(magi.debug_safari_flee_pct_now(), 5, "bait quarters");
    let mut chansey = Battle::new_safari(&d, party, "CHANSEY", 20, 3, [0; 6]);
    assert_eq!(chansey.debug_safari_flee_pct_now(), 45, "125 -> factor 9");
    chansey.debug_set_safari_counters(1, 0);
    assert_eq!(chansey.debug_safari_flee_pct_now(), 90, "9 * 2 * 5");
    chansey.debug_set_safari_counters(0, 1);
    assert_eq!(chansey.debug_safari_flee_pct_now(), 10, "9 / 4 = 2 -> 10%");
    // The rock's doubling caps at 20 before the ×5, so 100% is its ceiling.
    chansey.debug_set_safari_escape_factor(15);
    chansey.debug_set_safari_counters(1, 0);
    assert_eq!(chansey.debug_safari_flee_pct_now(), 100, "cap 20");
}

/// Every safari turn ends with the mon's own action — its slot comes
/// second in `SetActionsAndBattlersTurnOrder`'s safari branch
/// (src/battle_main.c:3534-3546), after the player's throw. The roll was
/// made when the action was picked (`AI_Safari`, data/battle_ai_scripts.s:
/// 3242-3244): a "watch" ticks the live counter with
/// `HandleAction_WatchesCarefully`'s own line, a "flee" runs off with
/// `B_OUTCOME_MON_FLED` and the watch beat never happens.
#[test]
fn the_wild_mon_watches_or_flees_after_the_ball() {
    let lines = |b: &Battle| -> Vec<String> {
        b.script
            .iter()
            .filter_map(|s| match s {
                Step::ShowText(t) => Some(t.clone()),
                _ => None,
            })
            .collect()
    };
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    // Watch with a rock still running: the counter ticks 2 -> 1, the box
    // says "is angry!" and the catch factor keeps its doubled value.
    let mut b = Battle::new_safari(&d, party.clone(), "CHANSEY", 20, 3, [0; 6]);
    b.bag.add("SAFARI_BALL", 5);
    let base = b.debug_safari_catch_factor();
    b.debug_set_safari_counters(2, 0);
    b.debug_set_safari_catch_factor((base * 2).min(20));
    b.pending_ball = Some(PendingBall {
        outcome: firered_data::CatchOutcome::BrokeOut(0),
        ball: "SAFARI_BALL".into(),
        safari: true,
        safari_flee: false,
    });
    b.finish_ball_throw(&dex());
    let shown = lines(&b);
    assert!(shown[0].contains("broke free"), "{shown:?}");
    assert_eq!(shown[1], "CHANSEY is angry!", "the watch's own line");
    assert_eq!(b.debug_safari_rock(), 1, "the watch ticked it down");
    assert_eq!(b.debug_safari_catch_factor(), (base * 2).min(20));
    assert_eq!(b.debug_script_len(), 2, "the throw's line and the watch's");
    assert!(matches!(b.script.last(), Some(Step::ShowText(_))), "battle runs on");
    // The rock's last turn: 1 -> 0 is `B_MSG_MON_WATCHING`, and the expiry
    // puts the catch factor back to its base (battle_main.c:4343-4345).
    let mut b = Battle::new_safari(&d, party.clone(), "CHANSEY", 20, 3, [0; 6]);
    b.bag.add("SAFARI_BALL", 5);
    let base = b.debug_safari_catch_factor();
    b.debug_set_safari_counters(1, 0);
    b.debug_set_safari_catch_factor((base * 2).min(20));
    b.pending_ball = Some(PendingBall {
        outcome: firered_data::CatchOutcome::BrokeOut(0),
        ball: "SAFARI_BALL".into(),
        safari: true,
        safari_flee: false,
    });
    b.finish_ball_throw(&dex());
    assert_eq!(lines(&b)[1], "CHANSEY is watching\ncarefully!");
    assert_eq!(b.debug_safari_catch_factor(), base, "expiry resets the factor");
    // Bait, same beat: "is eating!" while the counter still has turns on it.
    let mut b = Battle::new_safari(&d, party.clone(), "CHANSEY", 20, 3, [0; 6]);
    b.bag.add("SAFARI_BALL", 5);
    b.debug_set_safari_counters(0, 2);
    b.pending_ball = Some(PendingBall {
        outcome: firered_data::CatchOutcome::BrokeOut(0),
        ball: "SAFARI_BALL".into(),
        safari: true,
        safari_flee: false,
    });
    b.finish_ball_throw(&dex());
    assert_eq!(lines(&b)[1], "CHANSEY is eating!");
    assert_eq!(b.debug_safari_bait(), 1, "one turn spent");
    // Flee: the mon runs, the counter is left alone, the battle is over.
    let mut b = Battle::new_safari(&d, party, "CHANSEY", 20, 3, [0; 6]);
    b.bag.add("SAFARI_BALL", 5);
    b.debug_set_safari_counters(3, 0);
    b.pending_ball = Some(PendingBall {
        outcome: firered_data::CatchOutcome::BrokeOut(0),
        ball: "SAFARI_BALL".into(),
        safari: true,
        safari_flee: true,
    });
    b.finish_ball_throw(&dex());
    let shown = lines(&b);
    assert_eq!(shown[1], "Wild CHANSEY fled!");
    assert_eq!(b.debug_safari_rock(), 3, "no watch on the turn it leaves");
    assert!(b.script.iter().any(|s| matches!(
        s,
        Step::End(BattleOutcome::Fled)
    )));
}

#[test]
fn battle_script_newline_places_safari_announcer_on_two_rows() {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new_safari(&d, party, "CHANSEY", 20, 3, [0; 6]);
    b.pending_ball = Some(PendingBall {
        outcome: firered_data::CatchOutcome::BrokeOut(0),
        ball: "SAFARI_BALL".into(),
        safari: true,
        safari_flee: false,
    });
    b.finish_ball_throw(&d);
    // The preceding escape line uses the same original newline token.
    assert_eq!(b.message, vec!["Oh, no!", "The POKéMON broke free!"]);
    b.script_pos = 1;
    b.apply_step_text();
    assert_eq!(b.message, vec!["ANNOUNCER: You're out of", "SAFARI BALLS! Game over!"]);
}

/// `BattleScript_ShakeBallThrow` (data/battle_scripts_2.s:104-113): the
/// break that empties the count prints the ANNOUNCER line and sets
/// `B_OUTCOME_NO_SAFARI_BALLS` — the field reads `safari_no_balls` and
/// runs the visit's own way out, and neither the watch beat nor the flee
/// roll happens.
#[test]
fn the_last_ball_that_breaks_ends_the_visit() {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    // One ball left: the break is the visit's last beat.
    let mut b = Battle::new_safari(&d, party.clone(), "CHANSEY", 20, 3, [0; 6]);
    b.debug_set_safari_counters(2, 0);
    b.pending_ball = Some(PendingBall {
        outcome: firered_data::CatchOutcome::BrokeOut(0),
        ball: "SAFARI_BALL".into(),
        safari: true,
        safari_flee: false,
    });
    b.finish_ball_throw(&dex());
    assert!(b.safari_no_balls, "the field runs the out-of-balls branch");
    let shown: Vec<&String> = b
        .script
        .iter()
        .filter_map(|s| match s {
            Step::ShowText(t) => Some(t),
            _ => None,
        })
        .collect();
    assert!(
        shown.iter().any(|l| l.contains("ANNOUNCER: You're out of")),
        "{shown:?}"
    );
    assert_eq!(b.debug_safari_rock(), 2, "the watch beat never came");
    assert!(b.script.iter().any(|s| matches!(
        s,
        Step::End(BattleOutcome::Ran)
    )));
    // A ball still in the bag leaves the turn to the mon's watch instead.
    let mut b = Battle::new_safari(&d, party, "CHANSEY", 20, 3, [0; 6]);
    b.bag.add("SAFARI_BALL", 1);
    b.pending_ball = Some(PendingBall {
        outcome: firered_data::CatchOutcome::BrokeOut(0),
        ball: "SAFARI_BALL".into(),
        safari: true,
        safari_flee: false,
    });
    b.finish_ball_throw(&dex());
    assert!(!b.safari_no_balls);
    assert!(!b
        .script
        .iter()
        .any(|s| matches!(s, Step::ShowText(t) if t.contains("ANNOUNCER"))));
}

/// M449: the foe's send-out is the ROM's other path
/// (`SpriteCB_OpponentMonSendOut`): the ball appears on the mon's spot
/// (176, 64) two frames in, holds its closed frame for sixteen frames,
/// plays the opening frame and then the lid-off shell, and is gone after
/// ten more — while the burst whitens the field and the mon rises out of
/// the ball in silhouette. The counts are the ROM art's own pixels per
/// frame (docs/regression-m449).
#[test]
fn foe_send_out_is_a_static_ball_that_pops_open() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
    let mons = vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])];
    let mut b = Battle::new_trainer(&d, party, mons, "RIVAL".into(), 3);
    let mut idle = InputState::new();
    for _ in 0..(INTRO_LEAD_FRAMES + 40) {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    // The greeting, then the foe's line ("RIVAL sent out SQUIRTLE!").
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    a.release(GbButton::A);
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    assert!(b.foe_sendout_pending, "the foe's line is up");
    b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
    idle.begin_frame();
    b.update(&d, &c, &idle);
    assert_eq!(b.foe_sendout_t, Some(1), "the foe's throw starts");
    // The foe's throw takes its own tray down (Task_HidePartyStatusSummary
    // runs in OpponentHandleIntroTrainerBallThrow); the player's stays up
    // until its own throw (docs/regression-m449).
    assert_eq!(b.party_tray.as_ref().unwrap().alpha(0), 1.0, "the player's tray is still up");

    let mut fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    // The ball's own palette reds, in its 16x16 canvas centred on the
    // mon's spot: the terrain and the sliding portrait carry none.
    let ball_red = |f: &FrameBuffer| {
        (54..74)
            .flat_map(|y| (166..186).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let o = (y * 240 + x) * 4;
                matches!(
                    &f.data[o..o + 3],
                    [214, 41, 41] | [173, 0, 0] | [132, 0, 0]
                )
            })
            .count()
    };
    let white = |f: &FrameBuffer| {
        (0..104)
            .flat_map(|y| (0..240usize).map(move |x| (x, y)))
            .filter(|&(x, y)| f.data[(y * 240 + x) * 4..(y * 240 + x) * 4 + 3] == [255, 255, 255])
            .count()
    };
    let pink = |f: &FrameBuffer| {
        (30..104)
            .flat_map(|y| (140..215usize).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let o = (y * 240 + x) * 4;
                &f.data[o..o + 3] == [255, 181, 247]
            })
            .count()
    };
    let mut draw = |b: &mut Battle| {
        let mut f = fb();
        b.draw(&mut f);
        f
    };
    let mut step = |b: &mut Battle, n: u32| {
        for _ in 0..n {
            idle.begin_frame();
            b.update(&d, &c, &idle);
        }
    };

    // t=0: the portrait is still there and no ball yet.
    let f = draw(&mut b);
    assert_eq!(ball_red(&f), 0, "no ball before t=2");
    step(&mut b, 1);
    assert_eq!(b.foe_sendout_t, Some(2));
    let f = draw(&mut b);
    assert_eq!(ball_red(&f), 37, "the closed ball's reds (art frame 0)");
    assert!(
        b.party_tray.as_ref().unwrap().alpha(1) < 1.0,
        "the foe's tray fades from its own throw"
    );
    assert_eq!(b.party_tray.as_ref().unwrap().alpha(0), 1.0);
    assert_eq!(white(&f) < 3000, true, "no burst yet");
    // Sixteen frames of hold: still the closed ball at t=17.
    step(&mut b, 15);
    assert_eq!(b.foe_sendout_t, Some(17));
    assert_eq!(ball_red(&draw(&mut b)), 37, "still held closed");
    let held: Vec<u16> = b.take_sfx_requests().iter().map(|r| r.id).collect();
    assert!(
        !held.contains(&firered_data::sfx::SE_BALL_OPEN),
        "the open cue is not a frame early: {held:?}"
    );
    // t=18: the ball opens (art frame 1), the shell follows at 23.
    step(&mut b, 1);
    assert_eq!(b.foe_sendout_t, Some(FOE_BALL_OPEN));
    // …and the cue rides that same frame: `SpriteCB_ReleaseMonFromBall` calls
    // `StartSpriteAnim(sprite, 1)` and `AnimateBallOpenParticles` in one
    // callback, and the latter ends with a plain `PlaySE(SE_BALL_OPEN)`
    // (src/pokeball.c:763-770, src/battle_anim_special.c:1438) — a `PlaySE`
    // is synchronous, so only the particle *task* waits a frame.
    let open: Vec<u16> = b.take_sfx_requests().iter().map(|r| r.id).collect();
    assert!(
        open.contains(&firered_data::sfx::SE_BALL_OPEN),
        "the open cue is on the open frame itself: {open:?}"
    );
    // The opening frame is **bare**: the burst's first particle lands the
    // frame after (`AnimateBallOpenParticles` is called in the same
    // callback as `StartSpriteAnim(sprite, 1)`, but the particle task only
    // runs the frame after). The ROM's own frames read 26 reds with no
    // orange here and 23 at t=19 — where the first particle's five orange
    // pixels hide three reds (M912, docs/regression-m912).
    assert_eq!(ball_red(&draw(&mut b)), 26, "the opening frame, before the burst");
    assert!(pink(&draw(&mut b)) > 0, "the mon starts rising out of it");
    step(&mut b, 1);
    assert_eq!(ball_red(&draw(&mut b)), 23, "and the first particle hides three");
    step(&mut b, 4);
    assert_eq!(b.foe_sendout_t, Some(FOE_BALL_OPEN + 5));
    // The shell under the burst's particles: 34 here, the ROM's own 34 on
    // this frame. The radius rule is shared with the intro (M911), which
    // pinned it against the ROM's own 72 frames of the Oak speech's
    // release: a particle's radius is `2 * (age - 1)` —
    // `PokeBallOpenParticleAnimation_Step1` spends the creation frame just
    // swapping callbacks and Step2's first frame still reads radius 0
    // (src/battle_anim_special.c).
    assert_eq!(ball_red(&draw(&mut b)), 34, "the lid-off shell under the burst");
    // The shell holds **six** frames: `ANIMCMD_END` leaves the last art up
    // for the frame it is read on, and the callback that hides the sprite
    // runs before `AnimateSprite`. The ROM's own frame 28 reads 38 reds and
    // t=29 reads zero (M912).
    step(&mut b, 5);
    assert_eq!(b.foe_sendout_t, Some(FOE_BALL_GONE - 1));
    assert_eq!(ball_red(&draw(&mut b)), 38, "the shell's sixth frame");
    step(&mut b, 1);
    assert_eq!(b.foe_sendout_t, Some(FOE_BALL_GONE));
    assert_eq!(ball_red(&draw(&mut b)), 0, "the ball is gone");
    // Its burst washes the field from t=33 to t=42 — the box slides in
    // underneath it (a sprite above the palette flash) and the mon
    // materialises out of the silhouette (its colours from t=43).
    step(&mut b, FOE_FLASH - FOE_BALL_GONE);
    assert_eq!(b.foe_sendout_t, Some(FOE_FLASH));
    assert!(white(&draw(&mut b)) > 6000, "the foe's burst is up");
    let silhouette = pink(&draw(&mut b));
    assert!(silhouette > 100, "the mon rides the burst as a silhouette ({silhouette})");
    step(&mut b, FOE_BOX_IN - FOE_FLASH);
    assert_eq!(b.foe_sendout_t, Some(FOE_BOX_IN));
    assert_eq!(b.box_slide_dx(true), -115, "the foe's box enters under its own burst");
    // The colours come back as the burst's last frame is up (the ROM's
    // frames read the silhouette's 660 pink pixels through t=41 and the
    // blend's own colours from 42, docs/regression-m449/450).
    step(&mut b, FOE_MATERIALIZE - FOE_BOX_IN);
    assert_eq!(b.foe_sendout_t, Some(FOE_MATERIALIZE));
    assert_eq!(b.box_slide_dx(true), -100, "its box is mid-slide (5 px a frame)");
    assert!(
        pink(&draw(&mut b)) >= 600,
        "still the silhouette as the blend starts ({silhouette} during the burst)"
    );
    step(&mut b, 1);
    assert!(white(&draw(&mut b)) < 3000, "the burst is over");
    step(&mut b, SEND_OUT_MATERIALIZE_LEN - 1);
    assert!(pink(&draw(&mut b)) < 100, "and the mon's own colours are in");
}

/// POKE_DOLL is NOT a ball: it ends a wild battle outright
/// (BattleScript_UseFluffyTail: SE_FLEE + B_OUTCOME_RAN, no text).
#[test]
fn poke_doll_flees_instead_of_capturing() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    b.bag.add("POKE_DOLL", 1);
    b.use_item(&dex(), "POKE_DOLL");
    assert_eq!(b.bag.count("POKE_DOLL"), 0, "the doll is consumed");
    // The script ends the battle with Ran on the next step.
    b.script_pos = b.script.len().saturating_sub(1);
    if let Some(Step::End(outcome)) = b.script.last() {
        assert!(matches!(outcome, BattleOutcome::Ran), "doll flees the wild battle");
    } else {
        panic!("expected an End(Ran) step");
    }
}

/// The ball throw plays a choreography whose SFX triggers carry the
/// decomp ids in order (SE_BALL_THROW → SE_BALL_OPEN → SE_BALL_TRADE
/// → bounces → shake → result).
#[test]
fn ball_throw_logs_decomp_sfx_order() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    b.bag.add("POKE_BALL", 1);
    b.use_item(&dex(), "POKE_BALL"); b.finish_capture_prefix_for_test(&dex());
    assert!(b.ball_anim.is_some(), "the throw starts the animation");
    let mut input = InputState::new();
    for _ in 0..700 {
        if b.ball_anim.is_none() {
            break;
        }
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    assert!(b.ball_anim.is_none(), "the animation lands");
    let events: Vec<_> = b.sfx_log.iter().map(|(_, e)| *e).collect();
    assert!(matches!(events.first(), Some(crate::ball_anim::BallSfx::Throw)));
    assert!(events.contains(&crate::ball_anim::BallSfx::Open));
    assert!(events.contains(&crate::ball_anim::BallSfx::Trade));
    assert!(events.iter().any(|e| matches!(e, crate::ball_anim::BallSfx::Bounce(_))));
}
