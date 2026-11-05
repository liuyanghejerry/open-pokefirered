//! Audio regression tests.

use super::*;

/// SOUNDPROOF (decomp sSoundMovesTable): voltorb/electrode block sound
/// moves like GROWL/SUPERSONIC; non-sound moves pass.
#[test]
fn soundproof_precedes_event_disobedience_for_all_original_sound_moves() {
    let d = dex(); let c = chart();
    for name in ["GROWL", "ROAR", "SING", "SUPERSONIC", "SCREECH", "SNORE",
        "UPROAR", "METAL_SOUND", "GRASS_WHISTLE", "HYPER_VOICE"] {
        let mut mon = Mon::new(&d, "MEW", 100, &[name, "TACKLE"]);
        mon.ability = None; mon.held_item = Some("CHOICE_BAND".into());
        let mut b = Battle::new(&d, vec![mon], "VOLTORB", 25, 6);
        b.enemy_status = StatusCondition::Sleep(5);
        let hp = b.player.hp; let pp = b.player.moves[0].1;
        let steps = b.plan_turn(&d, &c, name);
        assert_eq!(b.player.hp, hp, "{name}: no disobedience self-hit");
        assert_eq!(b.player.moves[0].1, pp - 1, "{name}: blocked script pays PP");
        assert!(b.player_choiced.is_none(), "{name}: no obedience marker, no Choice Band record");
        assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(a, _) if a.contains("SOUNDPROOF"))), "{name}");
        assert!(!steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, .. } | Step::SelfHit { is_player: true, .. })), "{name}: no animation");
        assert_eq!(b.enemy_stages, StatStages::default(), "{name}: no stat effect");
    }
}

#[test]
fn soundproof_rechecks_magic_coat_target_and_charges_original_actor() {
    let d = dex(); let c = chart();
    for pressure in [false, true] {
        let mut mon = Mon::new(&d, "MEW", 100, &["SCREECH"]);
        mon.modern_fateful_encounter = true; mon.ability = Some("SOUNDPROOF".into());
        let mut b = Battle::new(&d, vec![mon], "PIDGEY", 25, 6);
        b.enemy.moves = vec![("MAGIC_COAT".into(), 10)];
        b.enemy.ability = if pressure { Some("PRESSURE".into()) } else { None };
        let pp = b.player.moves[0].1;
        let steps = b.plan_turn(&d, &c, "SCREECH");
        assert_eq!(b.player_stages, StatStages::default());
        assert_eq!(b.player.moves[0].1, pp - if pressure { 2 } else { 1 });
        assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(a, t) if a == "MEW's SOUNDPROOF" && t == "blocks SCREECH!")));
    }
}

#[test]
fn soundproof_blocks_zero_pp_and_forced_uproar_without_extra_pp() {
    let d = dex(); let c = chart();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "MEW", 100, &["GROWL", "TACKLE"])], "VOLTORB", 25, 6);
    b.enemy_status = StatusCondition::Sleep(5); b.player.moves[0].1 = 0;
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(a, _) if a.contains("SOUNDPROOF"))));
    assert!(!steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("no PP"))));
    b.player.moves = vec![("UPROAR".into(), 8)]; b.player_uproar = 3;
    b.enemy_status = StatusCondition::Sleep(5);
    b.plan_turn(&d, &c, "UPROAR");
    assert_eq!(b.player.moves[0].1, 8);
}

#[test]
fn soundproof_checks_single_sleep_talk_and_mirror_move_calls() {
    let d = dex(); let c = chart();
    for caller in ["SLEEP_TALK", "MIRROR_MOVE"] {
        let mut mon = Mon::new(&d, "MEW", 100, &[caller, "SING"]);
        mon.modern_fateful_encounter = true;
        let mut b = Battle::new(&d, vec![mon], "VOLTORB", 25, 6);
        b.enemy_status = StatusCondition::Sleep(5);
        if caller == "SLEEP_TALK" { b.player_status = StatusCondition::Sleep(3); }
        else { b.single_history.mirror.last[0] = Some("GROWL".into()); } // Incoming move, as recorded by native case 15.
        let pp = b.player.moves[0].1;
        let steps = b.plan_turn(&d, &c, caller);
        assert_eq!(b.player.moves[0].1, pp - 1, "{caller}: caller pays once");
        assert_eq!(b.enemy_stages, StatStages::default());
        assert_eq!(b.enemy_status, StatusCondition::Sleep(4), "{caller}: called status blocked");
        assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(a, _) if a.contains("SOUNDPROOF"))), "{caller}");
    }
}

#[test]
fn soundproof_blocks_assist_called_growl_before_early_stat_effect() {
    let d = dex(); let c = chart();
    let mut mon = Mon::new(&d, "MEW", 100, &["ASSIST"]); mon.modern_fateful_encounter = true;
    let mut b = Battle::new(&d, vec![mon, Mon::new(&d, "MEOWTH", 20, &["GROWL"])], "VOLTORB", 25, 6);
    b.enemy_status = StatusCondition::Sleep(5);
    let pp = b.player.moves[0].1;
    let steps = b.plan_turn(&d, &c, "ASSIST");
    assert_eq!(b.enemy_stages, StatStages::default());
    assert_eq!(b.player.moves[0].1, pp - 1);
    assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(a, t) if a.contains("SOUNDPROOF") && t == "blocks GROWL!")));
}

#[test]
fn soundproof_blocks_sound_moves() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["GROWL", "CONFUSE_RAY", "TACKLE"])];
    let mut b = Battle::new(&d, party, "VOLTORB", 25, 6);
    assert_eq!(b.enemy.ability.as_deref(), Some("SOUNDPROOF"));
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    // GROWL is a sound move: blocked.
    let s1 = b.plan_turn(&d, &c, "GROWL");
    assert!(s1.iter().any(|s| matches!(s, Step::ShowTextPage(t, _) if t.contains("SOUNDPROOF"))), "growl blocked");
    // SUPERSONIC (sound) also blocked; CONFUSE_RAY is not a sound move.
    let s2 = b.plan_turn(&d, &c, "CONFUSE_RAY");
    assert!(!s2.iter().any(|s| matches!(s, Step::ShowTextPage(t, _) if t.contains("SOUNDPROOF"))), "confuse ray not sound");
}

#[test]
fn learned_move_success_pages_wait_for_confirm_and_play_sounds_at_their_own_pages() {
    let d = dex(); let c = chart();
    let mut mon = Mon::new(&d,"CHARMANDER",19,&["SCRATCH","GROWL","EMBER","METAL_CLAW"]);
    mon.nickname = "FLAME".into();
    let mut b = Battle::new(&d,vec![mon],"RATTATA",5,7);
    b.script = vec![Step::LearnMoveAsk {party_slot:0,name:"SMOKESCREEN".into()}, Step::ShowText("AFTER".into())];
    b.script_pos=0; b.phase=BattlePhase::Resolving {t:0}; b.apply_step_text();
    b.take_sfx_requests();
    assert!(b.finish_move_learning(Some(1),&d));
    assert_eq!(b.message[0],"1, 2, and… … … Poof!");
    assert_eq!(b.typed_revealed(),0,"PAUSE 32 before the first glyph");
    assert!(b.take_sfx_requests().is_empty(),"fanfare must not start before Poof");
    let mut input=InputState::default();
    // Even held A cannot skip the leading pause or acknowledge a page.
    input.begin_frame(); input.press(GbButton::A);
    for _ in 0..32 { b.update(&d,&c,&input); input.begin_frame(); }
    assert_eq!(b.typed_revealed(),0);
    input.release(GbButton::A);
    for _ in 0..600 {b.update(&d,&c,&InputState::default());}
    assert_eq!(b.script_pos,1); assert!(b.message_waits_for_a());
    let audio=b.take_sfx_requests();
    assert_eq!(audio.iter().filter(|e|e.id==firered_data::sfx::SE_BALL_BOUNCE_1).count(),1);
    assert!(!audio.iter().any(|e|e.id==firered_data::sfx::MUS_LEVEL_UP));
    for (position,lines) in [(2,vec!["FLAME forgot","GROWL."]),
        (3,vec!["And…"]),(4,vec!["FLAME learned","SMOKESCREEN!"])] {
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
        assert_eq!(b.script_pos,position);assert_eq!(b.message,lines);
        let audio=b.take_sfx_requests();
        assert_eq!(audio.iter().filter(|e|e.id==firered_data::sfx::MUS_LEVEL_UP).count(),usize::from(position==4));
        for _ in 0..600 {b.update(&d,&c,&InputState::default());}
        assert_eq!(b.script_pos,position,"no automatic page advance");
    }
    input.begin_frame();input.press(GbButton::B);b.update(&d,&c,&input);input.release(GbButton::B);
    assert!(!b.message_waits_for_a(),"acknowledged learned page has no arrow during waitmessage");
    for _ in 0..63 { b.update(&d,&c,&InputState::default()); assert_eq!(b.script_pos,4); }
    b.update(&d,&c,&InputState::default());
    assert_eq!(b.script_pos,5);assert_eq!(b.message[0],"AFTER");
    assert_eq!(b.party[0].moves[1],("SMOKESCREEN".into(),20));
}

#[test]
fn wild_victory_music_checks_native_recipients_and_waits_for_replay() {
    let d=dex();
    for (lead_level,lead_hp,backup,expected) in [
        (100,1,false,false),
        (100,1,true,true), // fainted sent-in mon still reaches music branch
        (30,0,true,false), // no music while active battler is fainted
    ] {
        let mut party=vec![Mon::new(&d,"PIDGEOT",lead_level,&["TACKLE"])];
        if backup {let mut m=Mon::new(&d,"RATTATA",15,&["TACKLE"]);m.hp=0;party.push(m);}
        let mut b=Battle::new(&d,party,"RATTATA",2,7);
        b.player.hp=lead_hp;b.party[0].hp=lead_hp;b.sent_in.fill(true);
        b.fainted_enemies=vec![("RATTATA".into(),2,vec![0])];
        b.take_sfx_requests();
        let mut steps=b.grant_faint_exp(&d);
        assert!(b.take_sfx_requests().is_empty(),"planning cannot change live music");
        steps.push(Step::End(BattleOutcome::Won));b.script=steps;b.script_pos=0;
        b.apply_step_text();
        let cues=b.take_sfx_requests();
        assert_eq!(cues.iter().filter(|r|r.id==firered_data::sfx::MUS_VICTORY_WILD
            && r.source==crate::sfx::SfxSource::PlayBgm).count(),usize::from(expected));
    }
}

#[test]
fn trainer_victory_music_precedes_speech_and_stops_low_hp() {
    let d=dex();
    for (id,song) in [
        ("LEADER_BROCK",firered_data::sfx::MUS_VICTORY_GYM_LEADER),
        ("CHAMPION_FIRST_CHARMANDER",firered_data::sfx::MUS_VICTORY_GYM_LEADER),
        ("ELITE_FOUR_LORELEI",firered_data::sfx::MUS_VICTORY_TRAINER),
        ("BUG_CATCHER_RICK",firered_data::sfx::MUS_VICTORY_TRAINER),
        ("TOWER_0_1_UNKNOWN",firered_data::sfx::MUS_VICTORY_TRAINER),
    ] {
        if !id.starts_with("TOWER_") {assert!(firered_data::TrainerDb::load().get(id).is_some(),"{id}");}
        let mut b=Battle::new_trainer(&d,vec![Mon::new(&d,"CHARMANDER",20,&["SCRATCH"])],
            vec![Mon::new(&d,"GEODUDE",12,&["TACKLE"])],"TRAINER".into(),7);
        b.trainer_id=Some(id.into());b.player.hp=1;
        b.take_sfx_requests();b.sync_low_hp_sound();b.take_sfx_requests();
        b.script=vec![Step::End(BattleOutcome::Won)];b.script_pos=0;
        b.apply_step_text();
        assert_eq!(b.message[0],"Player defeated");assert!(b.outcome.is_none());
        let cues=b.take_sfx_requests();
        assert_eq!(cues.iter().map(|r|(r.id,r.source)).collect::<Vec<_>>(),vec![
            (firered_data::sfx::SE_LOW_HEALTH,crate::sfx::SfxSource::LoopSeStop),
            (song,crate::sfx::SfxSource::PlayBgm)]);
        b.sync_low_hp_sound();assert!(b.take_sfx_requests().is_empty(),"red HP stays silent during speech");
        b.script_pos=b.script.len()-1;b.apply_step_text();
        assert!(b.take_sfx_requests().is_empty(),"End does not replay victory music");
    }
}

#[test]
fn the_low_hp_beep_loops_until_the_bar_leaves_the_red() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 20, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 4);
    settle_intro(&mut b, &d, &c);
    b.take_sfx_requests();
    let mut input = InputState::new();
    // Healthy: silence.
    for _ in 0..5 {
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    assert!(b.take_sfx_requests().is_empty(), "no beep at full HP");

    // Into the red band (20 % of 40 = 8 HP or less)…
    b.player.hp = 8;
    for _ in 0..5 {
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    let reqs = b.take_sfx_requests();
    let starts: Vec<_> = reqs
        .iter()
        .filter(|r| r.source == crate::sfx::SfxSource::LoopSe)
        .collect();
    assert_eq!(starts.len(), 1, "the beep starts once: {reqs:?}");
    assert_eq!(starts[0].id, firered_data::sfx::SE_LOW_HEALTH);
    assert!(
        firered_data::sfx::loops(starts[0].id),
        "and the cue is a looping one"
    );

    // …back out of it: the stop.
    b.player.hp = 20;
    for _ in 0..3 {
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    let reqs = b.take_sfx_requests();
    assert_eq!(
        reqs.iter().filter(|r| r.source == crate::sfx::SfxSource::LoopSeStop).count(),
        1,
        "the beep stops once: {reqs:?}"
    );

    // Into the red again, then the battle ends: `BattleStopLowHpSound`.
    b.player.hp = 4;
    for _ in 0..3 {
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    assert_eq!(
        b.take_sfx_requests()
            .iter()
            .filter(|r| r.source == crate::sfx::SfxSource::LoopSe)
            .count(),
        1,
        "the second red band starts it again"
    );
    b.outcome = Some(BattleOutcome::Won);
    for _ in 0..3 {
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    assert_eq!(
        b.take_sfx_requests()
            .iter()
            .filter(|r| r.source == crate::sfx::SfxSource::LoopSeStop)
            .count(),
        1,
        "the battle's end silences it"
    );
}

#[test]
fn the_battle_queues_its_cues_in_the_bus_shape() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    b.bag.add("POKE_BALL", 1);
    b.use_item(&dex(), "POKE_BALL");
    b.finish_capture_prefix_for_test(&d);
    assert!(b.ball_anim.is_some(), "the throw starts the animation");
    let mut input = InputState::new();
    for _ in 0..700 {
        if b.ball_anim.is_none() {
            break;
        }
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    let reqs = b.take_sfx_requests();
    let names: Vec<&str> = reqs
        .iter()
        .map(|r| firered_data::sfx::name_of(r.id))
        .collect();
    assert!(names.contains(&"SE_BALL_THROW"), "{names:?}");
    assert!(names.contains(&"SE_BALL_OPEN"), "{names:?}");
    assert!(names.contains(&"SE_BALL_TRADE"), "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("SE_BALL_BOUNCE")), "{names:?}");
    // The throw is the panned call, the rest are plain PlaySEs, and the
    // catch's success is the MUS_CAUGHT BGM request.
    let throw_ = reqs
        .iter()
        .find(|r| r.id == firered_data::sfx::SE_BALL_THROW)
        .unwrap();
    assert_eq!(throw_.pan, Some(0), "PlaySE12WithPanning(SE_BALL_THROW, 0)");
    assert_eq!(throw_.source, crate::sfx::SfxSource::BallAnim);
    assert!(reqs.iter().any(|r| r.pan.is_none()), "…and the plain PlaySEs");
    assert!(b.take_sfx_requests().is_empty(), "the drain takes them all");
}
