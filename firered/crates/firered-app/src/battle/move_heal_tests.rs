//! Live, selected healing actions must obey the movie/controller boundary.
//!
//! These are admitted action fixtures, not a claim to have acquired the moves,
//! weather, poison or Stockpile on prior turns. The action itself enters through
//! begin_live_turn and ExecuteSingleAction; only update advances its controllers.
//! Original scripts run attackanimation/waitanimation before healthbarupdate and
//! datahpupdate (battle_scripts_1.s:673-686, :735-747, :1726-1733,
//! :2028-2037, :2115-2126 at pret/pokefirered 037335f4).
use super::*;

const START_HP:u16=34;
const MAX_HP:u16=155;

#[test]
fn refresh_clears_party_data_before_the_movie_and_the_badge_after_the_caption() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for player in [true, false] {
        for status in [StatusCondition::Poison, StatusCondition::Burn, StatusCondition::Paralysis] {
            let mut b = board(&dex, player, "REFRESH");
            if player {
                b.player_status = status;
                b.player.status = Some(status);
                b.party[0].status = Some(status);
                b.player_toxic_turns = 4;
            } else {
                b.enemy_status = status;
                b.enemy.status = Some(status);
                b.enemy_toxic_turns = 4;
            }
            isolated_action(&mut b, player, "REFRESH");
            single_test_tick_until(&mut b, &dex, &chart, |b| b.move_anim.is_some());
            assert_eq!(actor(&b, player).status, None);
            assert_eq!(b.healthbox_status(player), status);
            assert_eq!(actor(&b, player).moves[0].1, 9);
            assert_eq!(if player { b.player_toxic_turns } else { b.enemy_toxic_turns }, 0);
            single_test_tick_until(&mut b, &dex, &chart, |b| b.single_move_heal.as_ref().is_some_and(|p| p.pc == move_heal::Pc::StatusIcon));
            assert_eq!(b.healthbox_status(player), status);
            single_test_tick_until(&mut b, &dex, &chart, |b| b.healthbox_status(player) == StatusCondition::None);
            assert_eq!(actor(&b, player).hp, START_HP);
        }
    }
}

fn actor(b:&Battle,player:bool)->&Mon {if player {&b.player}else {&b.enemy}}

fn board(d:&Pokedex,player:bool,name:&str)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CLEFABLE",50,&[if player {name}else {"SPLASH"}])],"CLEFABLE",50,41);
    b.enemy.moves=vec![(if player {"SPLASH"}else {name}.into(),10)];
    for m in [&mut b.player,&mut b.enemy] {
        m.hp=START_HP;m.max_hp=MAX_HP;m.ability=None;m.held_item=None;m.traded=false;
        m.moves[0].1=10;
    }
    b.player.speed=if player {999}else {1};
    b.enemy.speed=if player {1}else {999};
    b.party[0]=b.player.clone();b.obedience.exempt=true;b
}

fn begin(b:&mut Battle,d:&Pokedex,c:&TypeChart,player:bool,name:&str) {
    let chosen=if player {name}else {"SPLASH"};
    b.script=b.begin_live_turn(d,c,chosen,true);
    b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
    assert!(matches!(b.script.first(),Some(Step::ExecuteSingleAction {player:p,move_name,..}) if *p==player && move_name==name),"fixture must select the healing action first: {name}/{player}");
}

fn assert_prefix(b:&Battle,player:bool,name:&str) {
    assert_eq!(actor(b,player).moves[0].1,9,"{name}: one physical PP bill before the movie");
    if player {assert_eq!(b.party[0].moves[0].1,9,"permanent PP owner");}
    if name=="REST" {
        assert_eq!(if player {b.player_status}else {b.enemy_status},StatusCondition::Sleep(3),"trysetrest precedes attackanimation; HP must not be delayed by restoring the whole Mon");
    }
    if name=="SWALLOW" {
        assert_eq!(if player {b.player_stockpile}else {b.enemy_stockpile},0,"stockpiletohpheal consumes the bank before attackanimation");
    }
}

fn assert_uncommitted(b:&Battle,player:bool,name:&str) {
    assert_eq!(actor(b,player).hp,START_HP,"{name}/{player}: actual battle HP must remain old while the actual move animation controller is busy");
    assert_eq!(b.party[0].hp,START_HP,"{name}/{player}: permanent party HP must remain old while the actual move animation controller is busy");
    if player {assert_eq!(b.player_hp_shown(),START_HP,"healthbox live HP");}
    assert!(b.hp_anim.is_none(),"healthbarupdate follows waitanimation");
    assert_prefix(b,player,name);
}

/// Observe a real movie, including the Substitute controller's wrapper movies.
/// No movie completion, HP phase or acknowledgement is installed by the test.
fn through_movie(b:&mut Battle,d:&Pokedex,c:&TypeChart,player:bool,name:&str)->[bool;4] {
    let id=usize::from(!player);
    single_test_tick_until(b,d,c,|b|b.move_heal_projection().is_some_and(|p|p["pc"]=="WaitAnimation" && p["exec"].as_u64().unwrap()&(1<<id)!=0));
    let mut input=InputState::new();let mut seen=[false;4];let mut frames=0;let mut actual_movie=false;
    loop {
        let p=b.move_heal_projection().expect("real healing script owns its movie");
        if p["pc"]!="WaitAnimation" {break;}
        assert_uncommitted(b,player,name);
        if let Some(state)=p["animation_state"].as_u64() {seen[state as usize]=true;}
        actual_movie|=b.move_anim.is_some();
        input.begin_frame();if frames%2==0 {input.press(GbButton::A);}else {input.release(GbButton::A);}
        b.update(d,c,&input);frames+=1;
        assert!(frames<8000,"actual move controller did not complete: {name}/{player}");
    }
    assert!(actual_movie,"the test must observe an actual animation VM callback");seen
}

fn through_hp_commit(b:&mut Battle,d:&Pokedex,c:&TypeChart,player:bool,name:&str,expected:u16) {
    single_test_tick_until(b,d,c,|b|actor(b,player).hp==expected && (!player || b.party[0].hp==expected));
    assert_eq!(actor(b,player).hp,expected,"HP data eventually commits after the real movie");
    if player {assert_eq!(b.party[0].hp,expected,"SetMonData updates the permanent party owner");}
    assert_eq!(actor(b,!player).hp,START_HP,"a self-heal does not update the other battler");
    assert_prefix(b,player,name);
}

fn isolated_action(b:&mut Battle,player:bool,name:&str) {
    let input=b.selected_single_action(player,name);
    b.play_steps(vec![Step::ExecuteSingleAction {player,move_name:name.into(),rebound:false,selection:Some(input)}]);
}

#[test]
fn belly_drum_and_pain_split_hold_the_health_bars_until_their_movies_end() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        for name in ["BELLY_DRUM","PAIN_SPLIT"] {
            let mut b=board(&d,player,name);
            if player { b.player.hp=MAX_HP; } else { b.enemy.hp=MAX_HP; }
            b.party[0]=b.player.clone();
            isolated_action(&mut b,player,name);
            single_test_tick_until(&mut b,&d,&c,|b|b.move_anim.is_some());
            assert_eq!(b.hp_show[usize::from(!player)],Some(MAX_HP),"{name}/{player}");
            if name=="PAIN_SPLIT" {
                assert_eq!(b.hp_show[usize::from(player)],Some(START_HP));
            }
            single_test_tick_until(&mut b,&d,&c,|b|b.move_anim.is_none());
            let expected=if name=="PAIN_SPLIT" {(MAX_HP+START_HP)/2} else {MAX_HP-MAX_HP/2};
            assert_eq!(actor(&b,player).hp,expected);
            if name=="PAIN_SPLIT" { assert_eq!(actor(&b,!player).hp,expected); }
        }
    }
}

#[test]
fn sunlight_heals_keep_actual_hp_old_through_real_movies_on_both_sides() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for name in ["MORNING_SUN","SYNTHESIS","MOONLIGHT"] {for (weather,expected) in [(0,111),(1,72),(2,137)] {
        let mut b=board(&d,player,name);b.weather=weather;b.weather_turns=5;
        begin(&mut b,&d,&c,player,name);
        through_movie(&mut b,&d,&c,player,name);
        through_hp_commit(&mut b,&d,&c,player,name,expected);
    }}}
}

#[test]
fn half_health_heals_keep_actual_hp_old_through_real_movies_on_both_sides() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for name in ["RECOVER","SOFT_BOILED","MILK_DRINK"] {
        let mut b=board(&d,player,name);begin(&mut b,&d,&c,player,name);
        through_movie(&mut b,&d,&c,player,name);
        through_hp_commit(&mut b,&d,&c,player,name,111);
    }}
}

#[test]
fn rest_sets_three_sleep_ticks_before_its_movie_but_commits_hp_after_it() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,player,"REST");
        if player {b.player_status=StatusCondition::Poison;}else {b.enemy_status=StatusCondition::Poison;}
        begin(&mut b,&d,&c,player,"REST");through_movie(&mut b,&d,&c,player,"REST");
        through_hp_commit(&mut b,&d,&c,player,"REST",MAX_HP);
    }
}

#[test]
fn rest_in_the_first_rival_battle_keeps_the_tutorial_healthbox_icon() {
    let d=Pokedex::load();let c=TypeChart::load();
    let mut b=board(&d,true,"REST");
    b.is_trainer=true;
    b.configure_early_rival(3);
    b.player_status=StatusCondition::Poison;
    begin(&mut b,&d,&c,true,"REST");
    single_test_tick_until(&mut b,&d,&c,|b|b.move_anim.is_some());
    assert_eq!(b.healthbox_status(true),StatusCondition::Poison);
    assert_eq!(b.player_status,StatusCondition::Sleep(3));
    through_hp_commit(&mut b,&d,&c,true,"REST",MAX_HP);
}

#[test]
fn swallow_consumes_each_declared_bank_before_its_movie_but_commits_hp_after_it() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for (bank,expected) in [(1,72),(2,111),(3,155)] {
        let mut b=board(&d,player,"SWALLOW");
        if player {b.player_stockpile=bank;}else {b.enemy_stockpile=bank;}
        begin(&mut b,&d,&c,player,"SWALLOW");through_movie(&mut b,&d,&c,player,"SWALLOW");
        through_hp_commit(&mut b,&d,&c,player,"SWALLOW",expected);
    }}
}

#[test]
fn self_heal_waits_for_all_real_substitute_controller_phases_before_hp_changes() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,player,"RECOVER");
        if player {b.player_sub=20;}else {b.enemy_sub=20;}
        begin(&mut b,&d,&c,player,"RECOVER");
        let seen=through_movie(&mut b,&d,&c,player,"RECOVER");
        assert_eq!(seen,[true;4],"actual doll-to-body, move, body-to-doll and completion callbacks");
        assert!(b.shown_substitute(player));assert_eq!(if player {b.player_sub}else {b.enemy_sub},20);
        through_hp_commit(&mut b,&d,&c,player,"RECOVER",111);
    }
}

#[test]
fn real_healing_bar_and_its_closing_callback_precede_battle_and_party_hp_commit() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for name in ["MOONLIGHT","RECOVER","REST","SWALLOW"] {
        let mut b=board(&d,player,name);b.weather=2;
        if name=="SWALLOW" {if player {b.player_stockpile=2;}else {b.enemy_stockpile=2;}}
        let expected=match name {"MOONLIGHT"=>137,"REST"=>155,_=>111};
        begin(&mut b,&d,&c,player,name);through_movie(&mut b,&d,&c,player,name);
        single_test_tick_until(&mut b,&d,&c,|b|b.hp_anim.is_some());
        let mut intermediate=false;let mut closing=false;
        for _ in 0..8000 {
            let p=b.move_heal_projection().expect("live native healing healthbar");
            assert_eq!(p["battle_hp"],START_HP,"healthbar controller does not commit battle data");
            assert_eq!(p["party_hp"],START_HP,"healthbar controller does not commit permanent data");
            assert_eq!(p["pc"],"DataHp");
            if let Some((side,shown,target))=b.hp_anim {
                assert_eq!(side,!player);assert_eq!(target,expected);
                intermediate|=shown>i32::from(START_HP)&&shown<i32::from(expected);
            }
            b.update(&d,&c,&InputState::new());
            if b.hp_anim.is_none() {
                let p=b.move_heal_projection().expect("bar completion retains script owner");
                assert_eq!(p["pc"],"DataHp","controller acknowledgement cannot execute another script command in the same CB1");
                assert_eq!(p["battle_hp"],START_HP);assert_eq!(p["party_hp"],START_HP);
                assert_eq!(p["shown"],expected);assert_eq!(p["exec"],0);
                closing=true;break;
            }
        }
        assert!(intermediate&&closing,"the actual native bar must crawl and acknowledge");
        let rng=(b.rng.state(),b.rng.calls());
        b.update(&d,&c,&InputState::new());
        let p=b.move_heal_projection().expect("data HP command retains recovery-string continuation");
        assert_eq!(p["pc"],"ResultString");assert_eq!(p["battle_hp"],expected);assert_eq!(p["party_hp"],expected);
        assert_eq!((b.rng.state(),b.rng.calls()),rng,"bar/data controllers consume no Random");
        assert_prefix(&b,player,name);
    }}
}

#[test]
fn real_called_and_snatched_heals_keep_hp_old_through_the_called_movie_and_bill_only_original_slots() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,player,"METRONOME");b.weather=2;
        let moves=vec![("SYNTHESIS".into(),9),("SPLASH".into(),20),("METRONOME".into(),7)];
        if player {b.player.moves=moves;b.move_cursor=2;b.enemy.ability=Some("PRESSURE".into());}
        else {b.enemy.moves=moves;b.player.ability=Some("PRESSURE".into());}
        b.party[0]=b.player.clone();
        // Frozen original C chooser seed: Cmd_metronome selects Synthesis.
        // Isolate this actual selected action so no prior AI chooser consumes it.
        b.rng=EncounterRng::from_native_state(981);isolated_action(&mut b,player,"METRONOME");
        through_movie(&mut b,&d,&c,player,"SYNTHESIS");
        assert_eq!(actor(&b,player).moves[2].1,6,"called user target pays the caller once, despite the other battler's Pressure");
        assert_eq!(actor(&b,player).moves[0].1,9,"known copy of called move is not the PP owner");
        through_hp_commit(&mut b,&d,&c,player,"SYNTHESIS",137);
        assert_eq!(actor(&b,player).moves[2].1,6);

        // This turn really executes Snatch first via its +4 priority, then
        // the selected Synthesis hands off to the thief's live healing owner.
        let mut b=board(&d,player,"SYNTHESIS");b.weather=2;
        if player {b.enemy.moves=vec![("SNATCH".into(),10)];}
        else {b.player.moves=vec![("SNATCH".into(),10)];}
        b.party[0]=b.player.clone();
        let chosen=if player {"SYNTHESIS"}else {"SNATCH"};
        b.script=b.begin_live_turn(&d,&c,chosen,true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        through_movie(&mut b,&d,&c,!player,"SYNTHESIS");
        assert_eq!(actor(&b,player).moves[0].1,9,"original healing caller paid once");
        assert_eq!(actor(&b,!player).moves[0].1,9,"thief paid Snatch only");
        through_hp_commit(&mut b,&d,&c,!player,"SYNTHESIS",137);
        assert_eq!(actor(&b,player).hp,START_HP);
    }
}

#[test]
fn failed_healing_scripts_never_create_a_success_movie_bar_or_heal_owner() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for name in ["MOONLIGHT","RECOVER","REST","SWALLOW"] {for full in [false,true] {
        if !full && !matches!(name,"REST"|"SWALLOW") {continue;}
        let mut b=board(&d,player,name);
        if full {
            if player {b.player.hp=MAX_HP;}else {b.enemy.hp=MAX_HP;}
            if name=="SWALLOW" {if player {b.player_stockpile=2;}else {b.enemy_stockpile=2;}}
        }else if name=="REST" {
            if player {b.player.ability=Some("INSOMNIA".into());}else {b.enemy.ability=Some("INSOMNIA".into());}
        }
        b.party[0]=b.player.clone();let hp=actor(&b,player).hp;
        isolated_action(&mut b,player,name);
        let mut input=InputState::new();let mut returned=false;
        for frame in 0..8000 {
            assert!(b.single_move_heal.is_none()&&b.move_anim.is_none()&&b.hp_anim.is_none(),"failed {name}/{player} must branch before attackanimation");
            assert_eq!(actor(&b,player).hp,hp);assert_eq!(b.party[0].hp,b.player.hp);
            if matches!(b.phase,BattlePhase::Menu) {returned=true;break;}
            input.begin_frame();if frame%2==0 {input.press(GbButton::A);}else {input.release(GbButton::A);}
            b.update(&d,&c,&input);
        }
        assert!(returned);assert_eq!(actor(&b,player).moves[0].1,9);
        if name=="SWALLOW" {assert_eq!(if player {b.player_stockpile}else {b.enemy_stockpile},0);}
    }}}
}

#[test]
fn rest_keeps_the_old_visible_status_until_the_actual_status_icon_controller() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,player,"REST");
        if player {b.player_status=StatusCondition::Poison;}else {b.enemy_status=StatusCondition::Poison;}
        begin(&mut b,&d,&c,player,"REST");
        single_test_tick_until(&mut b,&d,&c,|b|b.move_heal_projection().is_some_and(|p|p["pc"]=="RestPause"));
        let p=b.move_heal_projection().unwrap();
        assert_eq!(p["visible_status"],"Poison");
        assert_eq!(if player {b.player_status}else {b.enemy_status},StatusCondition::Sleep(3));
        assert_eq!(actor(&b,player).hp,START_HP);assert_eq!(b.party[0].hp,START_HP);
        single_test_tick_until(&mut b,&d,&c,|b|b.move_heal_projection().is_some_and(|p|p["pc"]=="StatusIcon"));
        assert_eq!(b.move_heal_projection().unwrap()["visible_status"],"Poison");
        // Sound-engine busy is an explicit controller input. It must delay
        // this real StatusIcon command, rather than exposing Sleep eagerly.
        b.native_se_playing=true;
        for _ in 0..3 {
            b.update(&d,&c,&InputState::new());
            let p=b.move_heal_projection().unwrap();
            assert_eq!(p["pc"],"WaitStatus");assert_eq!(p["visible_status"],"Poison");
            assert_eq!(p["battle_hp"],START_HP);assert_ne!(p["exec"],0);
        }
        b.native_se_playing=false;
        b.update(&d,&c,&InputState::new());
        let p=b.move_heal_projection().unwrap();
        assert_eq!(p["pc"],"WaitStatus");assert_eq!(p["visible_status"],"Sleep(3)");
        assert_ne!(p["exec"],0,"StatusIcon callback acknowledgement has its own boundary");
        single_test_tick_until(&mut b,&d,&c,|b|b.move_heal_projection().is_some_and(|p|p["pc"]=="AttackAnimation"));
        assert_eq!(b.move_heal_projection().unwrap()["visible_status"],"Sleep(3)");
        through_movie(&mut b,&d,&c,player,"REST");
    }
}

#[test]
fn another_battlers_shared_exec_bit_blocks_bar_and_data_commands() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,player,"RECOVER");
        // Admitted completed-opening boundary, specifically to share the real
        // controller word. This test does not claim to execute that opening.
        b.enable_native_single_sendout(0);b.request_native_single_sendout();
        b.native_sendout.as_mut().unwrap().stage=battle_bridge::Stage::Done;
        begin(&mut b,&d,&c,player,"RECOVER");through_movie(&mut b,&d,&c,player,"RECOVER");
        assert_eq!(b.move_heal_projection().unwrap()["pc"],"IgnoreSubstitute");
        let other=usize::from(player);let mask=1<<other;
        b.native_sendout.as_mut().unwrap().owner.state.exec_mask|=mask;
        // Cmd_orword itself has no local guard, but the real outer
        // RunBattleScriptCommands never dispatches any opcode while busy.
        for _ in 0..4 {
            b.update(&d,&c,&InputState::new());let p=b.move_heal_projection().unwrap();
            assert_eq!(p["pc"],"IgnoreSubstitute");assert_eq!(p["ignore_substitute"],false);
            assert_eq!(p["battle_hp"],START_HP);assert_eq!(p["party_hp"],START_HP);assert!(b.hp_anim.is_none());
        }
        b.native_sendout.as_mut().unwrap().owner.state.exec_mask&=!mask;
        b.update(&d,&c,&InputState::new());
        let p=b.move_heal_projection().unwrap();assert_eq!(p["pc"],"HealthBar");assert_eq!(p["ignore_substitute"],true);
        b.native_sendout.as_mut().unwrap().owner.state.exec_mask|=mask;
        for _ in 0..4 {
            b.update(&d,&c,&InputState::new());let p=b.move_heal_projection().unwrap();
            assert_eq!(p["pc"],"HealthBar");assert_eq!(p["battle_hp"],START_HP);assert_eq!(p["party_hp"],START_HP);assert!(b.hp_anim.is_none());
        }
        b.native_sendout.as_mut().unwrap().owner.state.exec_mask&=!mask;
        single_test_tick_until(&mut b,&d,&c,|b|b.hp_anim.is_some());
        single_test_tick_until(&mut b,&d,&c,|b|b.hp_anim.is_none());
        assert_eq!(b.move_heal_projection().unwrap()["pc"],"DataHp");
        b.native_sendout.as_mut().unwrap().owner.state.exec_mask|=mask;
        for _ in 0..4 {
            b.update(&d,&c,&InputState::new());let p=b.move_heal_projection().unwrap();
            assert_eq!(p["pc"],"DataHp");assert_eq!(p["battle_hp"],START_HP);assert_eq!(p["party_hp"],START_HP);
        }
        b.native_sendout.as_mut().unwrap().owner.state.exec_mask&=!mask;
        through_hp_commit(&mut b,&d,&c,player,"RECOVER",111);
    }
}

#[test]
fn naturally_reached_healing_bars_match_every_original_c_callback_in_all_six_profiles() {
    let d=Pokedex::load();let c=TypeChart::load();
    let original:Vec<serde_json::Value>=include_str!("../../../../assets/recreation-battle-pp/healing-controller-native-003/native-controller.trace.jsonl")
        .lines().map(|line|serde_json::from_str(line).expect("original C trace row")).collect();
    let mut callbacks=0;let mut cases=0;
    // Exactly the six original command-domain profiles, including clamping,
    // Q8 bars below 48 maxHP, the 48 boundary, and a high raw healing value.
    // 714 HP is a raw command fixture, not a naturally obtainable Clefable stat.
    for player in [true,false] {for substitute in [false,true] {for (profile,(hp,max,amount)) in
        [(34u16,148u16,98u16),(38,155,103),(147,148,98),(1,33,22),(1,48,32),(1,714,476)].into_iter().enumerate() {
        let id=usize::from(!player);
        let case=format!("prepared-self-actor{id}-sub{}-profile{profile}",u8::from(substitute));
        let rows:Vec<_>=original.iter().filter(|r|r["case"]==case).collect();assert!(!rows.is_empty());
        let mut b=board(&d,player,"MOONLIGHT");b.weather=2;
        if player {b.player.hp=hp;b.player.max_hp=max;if substitute {b.player_sub=20;}}
        else {b.enemy.hp=hp;b.enemy.max_hp=max;if substitute {b.enemy_sub=20;}}
        b.party[0]=b.player.clone();begin(&mut b,&d,&c,player,"MOONLIGHT");
        let mut input=InputState::new();let mut main_movie=false;let mut bar_started=false;
        for frame in 0..8000 {
            assert_eq!(actor(&b,player).hp,hp,"{case}: movie/script cannot commit HP before the bar");
            if let Some(p)=b.move_heal_projection() {
                assert_eq!(p["party_hp"],hp);
                main_movie|=b.move_anim.is_some()&&p["movie"]=="Main";
            }
            if b.hp_anim.is_some() {bar_started=true;break;}
            input.begin_frame();if frame%2==0 {input.press(GbButton::A);}else {input.release(GbButton::A);}
            b.update(&d,&c,&input);
        }
        assert!(main_movie&&bar_started,"{case}: actual selected action must reach its actual VM and native healthbar");
        let p=b.move_heal_projection().unwrap();assert_eq!(p["raw_damage"],-i32::from(amount));
        let expected:u16=hp.saturating_add(amount).min(max);
        let bar_rows:Vec<_>=rows.iter().filter(|r|r["event"]=="healthbar-callback").collect();
        assert!(bar_rows.len()>=2,"original must contain a changing callback and separate terminal callback");
        for (callback,native) in bar_rows.iter().enumerate() {
            assert!(b.hp_anim.is_some(),"{case}: host acknowledged before native callback {callback}");
            b.update(&d,&c,&InputState::new());
            let p=b.move_heal_projection().expect("actual native healing owner");
            assert_eq!(p["pc"],"DataHp","{case}/{callback}");
            assert_eq!(p["battle_hp"],native["battle_hp"][id],"{case}/{callback}: actual HP");
            assert_eq!(p["party_hp"],native["party_hp"][id],"{case}/{callback}: permanent HP");
            assert_eq!(p["shown"],native["display_hp"][id],"{case}/{callback}: displayed HP");
            assert_eq!(p["exec"],native["exec"],"{case}/{callback}: native controller acknowledgement");
            let terminal=native["controller"][id]=="run-command";
            assert_eq!(b.hp_anim.is_none(),terminal,"{case}/{callback}: terminal callback");
            if terminal {
                assert_eq!(callback,bar_rows.len()-1);assert!(p["bar"].is_null());
            }else {
                assert_eq!(p["bar"]["current"],native["bar_current"],"{case}/{callback}: integer/Q8 accumulator");
                let pixels=p["bar"]["pixels"].as_i64().unwrap();
                let tiles:Vec<_>=(0..6).map(|tile|(pixels-8*tile).clamp(0,8)).collect();
                assert_eq!(serde_json::json!(tiles),native["bar_tiles"],"{case}/{callback}: all six original graphical tile counts");
            }
            callbacks+=1;
        }
        // The original callback trace has separate direct command observations;
        // the real host executes datahpupdate then SetMonData in the next CB1,
        // matching its independently reproduced native scheduler cycle.
        let native=rows.iter().find(|r|r["event"]=="bar-controller-ack-is-not-datahp-execution").unwrap();
        let p=b.move_heal_projection().unwrap();assert_eq!(p["battle_hp"],native["battle_hp"][id]);assert_eq!(p["party_hp"],native["party_hp"][id]);
        b.update(&d,&c,&InputState::new());
        let native=rows.iter().find(|r|r["event"]=="setmondata-native-party-hp-write-and-ack").unwrap();
        let p=b.move_heal_projection().unwrap();assert_eq!(p["pc"],"ResultString");
        assert_eq!(p["battle_hp"],native["battle_hp"][id]);assert_eq!(p["party_hp"],native["party_hp"][id]);assert_eq!(p["battle_hp"],expected);
        assert_eq!(actor(&b,player).moves[0].1,9);cases+=1;
    }}}
    assert_eq!(cases,24);assert_eq!(callbacks,2992,"every original self-heal callback, not a sample");
}

#[test]
fn animations_off_uses_the_original_thirty_two_callback_pause_without_a_movie_or_animation_rng() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for name in ["MORNING_SUN","RECOVER","REST","SWALLOW"] {
        let mut b=board(&d,player,name);b.anim_on=false;b.weather=2;
        if name=="SWALLOW" {if player {b.player_stockpile=2;}else {b.enemy_stockpile=2;}}
        begin(&mut b,&d,&c,player,name);let rng=(b.rng.state(),b.rng.calls());
        single_test_tick_until(&mut b,&d,&c,|b|b.move_heal_projection().is_some_and(|p|p["pc"]=="NoAnimationPause"));
        assert_eq!(b.move_heal_projection().unwrap()["counter"],0);
        for callback in 1..=32 {
            assert!(b.move_anim.is_none()&&b.single_move_controller.is_none());
            assert!(b.strike.is_none()&&b.hit_anim.is_none()&&b.pending_anim.is_none(),"animation OFF must not fall back to a generic hit or dash");
            assert_uncommitted(&b,player,name);
            b.update(&d,&c,&InputState::new());
            let p=b.move_heal_projection().unwrap();
            assert_eq!(p["pc"],if callback<32 {"NoAnimationPause"}else {"WaitAnimation"},"{name}/{player}: literal pause 0x20 callback {callback}");
            assert_eq!(p["counter"],if callback<32 {callback}else {0});
            assert_eq!(p["exec"],0);assert!(p["movie"].is_null());
            assert_eq!(actor(&b,player).hp,START_HP);assert_eq!(b.party[0].hp,START_HP);
        }
        for next in ["IgnoreSubstitute","HealthBar","DataHp"] {
            b.update(&d,&c,&InputState::new());
            assert_eq!(b.move_heal_projection().unwrap()["pc"],next);
            assert!(b.move_anim.is_none()&&b.hit_anim.is_none()&&b.strike.is_none());
            assert_eq!(actor(&b,player).hp,START_HP);assert_eq!(b.party[0].hp,START_HP);
        }
        assert!(b.hp_anim.is_some(),"a real native bar follows the pause");
        let expected=match name {"MORNING_SUN"=>137,"REST"=>155,_=>111};
        through_hp_commit(&mut b,&d,&c,player,name,expected);
        assert_eq!((b.rng.state(),b.rng.calls()),rng,"disabled MorningSun must not consume its fifteen original animation draws");
    }}
}

#[test]
fn a_continuously_busy_sound_engine_blocks_twenty_nine_movie_callbacks_then_stops_both_se_players() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,player,"RECOVER");begin(&mut b,&d,&c,player,"RECOVER");
        single_test_tick_until(&mut b,&d,&c,|b|b.move_heal_projection().is_some_and(|p|p["pc"]=="AttackAnimation"&&p["exec"]==0));
        let id=usize::from(!player);
        let stops=|b:&Battle|b.pending_sfx.iter().filter(|request|request.source==crate::sfx::SfxSource::StopSePlayers).count();
        let before=stops(&b);let rng=(b.rng.state(),b.rng.calls());
        // Explicit controller input: this test does not invent a movie end or
        // assume a duration for the sound engine. Its thirty busy observations
        // are exactly IsBattleSEPlaying's native timeout rule.
        b.native_se_playing=true;
        for callback in 1..=29 {
            b.update(&d,&c,&InputState::new());let p=b.move_heal_projection().unwrap();
            assert_eq!(p["pc"],"WaitAnimation");assert_eq!(p["controller"][id],"HandleMove");
            assert_eq!(p["sound_timer"][id],callback);assert!(p["animation_state"].is_null());
            assert!(p["movie"].is_null()&&b.move_anim.is_none());
            assert_eq!(stops(&b),before,"no premature sound-player stop at callback {callback}");
            assert_uncommitted(&b,player,"RECOVER");
        }
        b.update(&d,&c,&InputState::new());let p=b.move_heal_projection().unwrap();
        assert_eq!(p["pc"],"WaitAnimation");assert_eq!(p["animation_state"],0);
        assert_eq!(p["sound_timer"][id],0);assert_eq!(stops(&b),before+1,"one real StopSePlayers output request on the thirtieth observation");
        assert_eq!(b.pending_sfx.iter().find(|request|request.source==crate::sfx::SfxSource::StopSePlayers).unwrap().id,u16::MAX);
        assert_uncommitted(&b,player,"RECOVER");assert!(b.move_anim.is_none());
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
        // The actual SfxBus stop behavior is separately tested at its device
        // boundary. Release this controlled busy input and run the real movie.
        b.native_se_playing=false;
        assert_eq!(through_movie(&mut b,&d,&c,player,"RECOVER"),[true;4]);
        through_hp_commit(&mut b,&d,&c,player,"RECOVER",111);
    }
}

#[test]
fn a_real_tackle_commits_permanent_party_hp_before_the_next_morning_sun_reads_its_bar_start() {
    let d=Pokedex::load();let c=TypeChart::load();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"ESPEON",60,&["SUNNY_DAY","MORNING_SUN"])],"RATTATA",2,41);
    b.enemy.moves=vec![("TACKLE".into(),10)];
    b.player.hp=37;b.player.max_hp=148;b.player.ability=None;b.enemy.ability=None;
    b.player.held_item=None;b.enemy.held_item=None;b.player.speed=999;b.enemy.speed=1;
    b.enemy_stages.accuracy=6;b.player_stages.evasion=-6;
    b.party[0]=b.player.clone();b.obedience.exempt=true;
    begin(&mut b,&d,&c,true,"SUNNY_DAY");
    // Sunny Day and the opposing Tackle execute in the real first turn. Stop
    // at damage preparation, then its actual datahp boundary, before any next
    // healing action exists. A heal-start synchronization cannot satisfy this.
    single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_some());
    let damage=b.pending_single_damage.as_ref().unwrap();
    assert!(!damage.attacker_is_player);assert_eq!(damage.mv_name,"TACKLE");
    let damaged_hp=damage.preview_hp;assert!(damaged_hp>0&&damaged_hp<37);
    assert_eq!(b.player.hp,37);assert_eq!(b.party[0].hp,37);
    single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_none());
    assert_eq!(b.player.hp,damaged_hp);
    assert_eq!(b.party[0].hp,damaged_hp,"Tackle's own datahp controller must update its permanent player party owner");
    single_test_tick_until(&mut b,&d,&c,|b|matches!(b.phase,BattlePhase::Menu));
    assert_eq!(b.weather,2);assert_eq!(b.player.hp,damaged_hp);assert_eq!(b.party[0].hp,damaged_hp);
    let pp=b.player.moves[1].1;b.move_cursor=1;
    begin(&mut b,&d,&c,true,"MORNING_SUN");
    let mut input=InputState::new();let mut main_movie=false;let mut bar_started=false;
    for frame in 0..8000 {
        assert_eq!(b.player.hp,damaged_hp);assert_eq!(b.party[0].hp,damaged_hp);
        if let Some(p)=b.move_heal_projection() {
            assert_eq!(p["start"],damaged_hp);assert_eq!(p["party_hp"],damaged_hp);
            main_movie|=b.move_anim.is_some()&&p["movie"]=="Main";
        }
        if b.hp_anim.is_some() {bar_started=true;break;}
        input.begin_frame();if frame%2==0 {input.press(GbButton::A);}else {input.release(GbButton::A);}
        b.update(&d,&c,&input);
    }
    assert!(main_movie&&bar_started);
    let expected=damaged_hp+98;
    assert_eq!(b.hp_anim,Some((false,i32::from(damaged_hp),expected)),"the real healing bar must begin at Tackle's final permanent HP, with no extra HP from an obsolete party row");
    let p=b.move_heal_projection().unwrap();assert_eq!(p["raw_damage"],-98);assert_eq!(p["final"],expected);
    single_test_tick_until(&mut b,&d,&c,|b|b.player.hp==expected&&b.party[0].hp==expected);
    assert_eq!(b.player.moves[1].1,pp-1);assert_eq!(b.party[0].moves[1].1,pp-1);
}
