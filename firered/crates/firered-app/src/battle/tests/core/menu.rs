//! Menu regression tests.

use super::*;

#[test]
fn move_list_cursor_follows_the_rom_bit_grid() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH", "EMBER", "GROWL"])];
    let mut b = Battle::new(&d, party, "PIDGEOT", 28, 42);
    settle_intro(&mut b, &d, &c);
    b.take_sfx_requests(); // the intro's own cues, before the menu's
    let mut step = |b: &mut Battle, btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update(&d, &c, &i);
    };
    step(&mut b, GbButton::A); // FIGHT
    assert!(matches!(b.phase, BattlePhase::MoveSelect));
    assert_eq!(b.debug_move_cursor(), 0);
    // FIGHT's own press is a cue too (PlaySE(SE_SELECT) on A).
    let opened = b.take_sfx_requests();
    assert_eq!(opened.len(), 1);
    assert_eq!(opened[0].id, firered_data::sfx::SE_SELECT);
    // LEFT/UP in the first column/row are refused (the ROM never wraps).
    step(&mut b, GbButton::Left);
    assert_eq!(b.debug_move_cursor(), 0, "LEFT at column 0 does nothing");
    step(&mut b, GbButton::Up);
    assert_eq!(b.debug_move_cursor(), 0, "UP on row 0 does nothing");
    assert_eq!(b.take_sfx_requests().len(), 0, "a refused step is silent");
    // DOWN toggles the row bit — 0 → 2, the third move (2 < 3) — and UP
    // back; both are accepted steps, so both play the cue.
    step(&mut b, GbButton::Down);
    assert_eq!(b.debug_move_cursor(), 2);
    step(&mut b, GbButton::Up);
    assert_eq!(b.debug_move_cursor(), 0);
    assert_eq!(b.take_sfx_requests().len(), 2, "the two accepted steps fired");
    // RIGHT moves into the second column — 0 → 1 — and is then refused
    // there (the column bit is already set), while DOWN from 1 would land
    // on 3 with the row bit clear: the count check refuses that one.
    step(&mut b, GbButton::Right);
    assert_eq!(b.debug_move_cursor(), 1);
    step(&mut b, GbButton::Right);
    assert_eq!(b.debug_move_cursor(), 1, "RIGHT with the column bit set does nothing");
    step(&mut b, GbButton::Down);
    assert_eq!(b.debug_move_cursor(), 1, "DOWN past the third move does nothing");
    assert_eq!(b.take_sfx_requests().len(), 1, "only the accepted step fired");
    // LEFT brings the cursor back to the first column and DOWN drops to
    // the third move (2 < 3); there the row bit is set, so DOWN is
    // refused, and RIGHT would leave the list ((2 ^ 1) = 3 !< 3).
    step(&mut b, GbButton::Left);
    assert_eq!(b.debug_move_cursor(), 0);
    step(&mut b, GbButton::Down);
    assert_eq!(b.debug_move_cursor(), 2);
    assert_eq!(b.take_sfx_requests().len(), 2, "the two accepted steps fired");
    step(&mut b, GbButton::Down);
    assert_eq!(b.debug_move_cursor(), 2, "DOWN with the row bit set does nothing");
    step(&mut b, GbButton::Right);
    assert_eq!(b.debug_move_cursor(), 2, "RIGHT past the third move does nothing");
    assert!(b.take_sfx_requests().is_empty());
    // LEFT is refused here too — slot 2 already sits in the first column
    // — and every direction that could reach a *new* slot (RIGHT, DOWN)
    // is count-checked, so the empty fourth slot stays out of reach.
    step(&mut b, GbButton::Left);
    assert_eq!(b.debug_move_cursor(), 2, "LEFT at column 0 does nothing");
    // B leaves the list, and the cursor keeps its slot: the ROM clears it
    // only at a switch-in, a faint or a transform.
    step(&mut b, GbButton::B);
    assert!(matches!(b.phase, BattlePhase::Menu));
    // B is a cue as well, and A's cue comes before the pick's own checks
    // (`PlaySE(SE_SELECT)`, lines 447 and 505).
    let cues = b.take_sfx_requests();
    assert_eq!(cues.len(), 1, "the B press clicked once");
    assert_eq!(cues[0].id, firered_data::sfx::SE_SELECT);
    step(&mut b, GbButton::A); // FIGHT again
    assert!(matches!(b.phase, BattlePhase::MoveSelect));
    assert_eq!(b.debug_move_cursor(), 2, "the cursor keeps its place");
    step(&mut b, GbButton::A); // pick it: the A cue, then the turn
    let cues = b.take_sfx_requests();
    assert!(cues.iter().any(|r| r.id == firered_data::sfx::SE_SELECT));
    // A four-move mon's row below is full, so the count check lets
    // DOWN through: slot 1 → 3 (1 ^ 2 = 3 < 4), and UP toggles back.
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH", "EMBER", "GROWL", "TACKLE"])];
    let mut b4 = Battle::new(&d, party, "PIDGEOT", 28, 42);
    settle_intro(&mut b4, &d, &c);
    b4.take_sfx_requests();
    let mut step4 = |b: &mut Battle, btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update(&d, &c, &i);
    };
    step4(&mut b4, GbButton::A);
    step4(&mut b4, GbButton::Right);
    assert_eq!(b4.debug_move_cursor(), 1);
    step4(&mut b4, GbButton::Down);
    assert_eq!(b4.debug_move_cursor(), 3, "DOWN reaches the fourth move");
    step4(&mut b4, GbButton::Up);
    assert_eq!(b4.debug_move_cursor(), 1);
    // LEFT/RIGHT toggle the column bit within the row.
    step4(&mut b4, GbButton::Left);
    assert_eq!(b4.debug_move_cursor(), 0);
    step4(&mut b4, GbButton::Right);
    assert_eq!(b4.debug_move_cursor(), 1);
}

/// M686: the action menu is the ROM's 2x2 grid as well — FIGHT/BAG on the
/// top row, POKéMON/RUN below — and every accepted step plays SE_SELECT
/// (`HandleInputChooseAction`, battle_controller_player.c:225-285).
#[test]
fn action_menu_cursor_follows_the_rom_bit_grid() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH", "EMBER"])];
    let mut b = Battle::new(&d, party, "PIDGEOT", 28, 42);
    settle_intro(&mut b, &d, &c);
    b.take_sfx_requests();
    let mut step = |b: &mut Battle, btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update(&d, &c, &i);
    };
    // Slot 0 (FIGHT): UP and LEFT are refused, and stay quiet.
    step(&mut b, GbButton::Up);
    assert_eq!(b.debug_action_cursor(), 0, "UP on the top row does nothing");
    step(&mut b, GbButton::Left);
    assert_eq!(b.debug_action_cursor(), 0, "LEFT at column 0 does nothing");
    assert!(b.take_sfx_requests().is_empty(), "a refused step is silent");
    // RIGHT steps into the second column — slot 1, the BAG cell.
    step(&mut b, GbButton::Right);
    assert_eq!(b.debug_action_cursor(), 1);
    assert_eq!(b.take_sfx_requests().len(), 1);
    // DOWN from the BAG cell reaches RUN (slot 3), UP comes back.
    step(&mut b, GbButton::Down);
    assert_eq!(b.debug_action_cursor(), 3);
    step(&mut b, GbButton::Up);
    assert_eq!(b.debug_action_cursor(), 1);
    // A linear list would run FIGHT → BAG → POKéMON → RUN; the grid's
    // DOWN from FIGHT lands on POKéMON (slot 2) instead.
    step(&mut b, GbButton::Left);
    assert_eq!(b.debug_action_cursor(), 0);
    step(&mut b, GbButton::Down);
    assert_eq!(b.debug_action_cursor(), 2, "DOWN from FIGHT reaches POKéMON");
    step(&mut b, GbButton::Down);
    assert_eq!(b.debug_action_cursor(), 2, "the row bit is already set");
    assert_eq!(b.take_sfx_requests().len(), 4, "the accepted steps fired");
    // A on POKéMON opens the party page (and is a cue of its own).
    step(&mut b, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::SwitchMenu));
    assert_eq!(b.take_sfx_requests().len(), 1);
}

#[test]
fn empty_moveset_reaches_struggle_through_actual_input() {
    let (d,c)=(dex(),chart());let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",40,&[])],"RATTATA",5,3);
    let hp=b.player.hp;let mut input=InputState::new();
    for _ in 0..400 {
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
        if b.player_last_move.as_deref()==Some("STRUGGLE"){break;}
    }
    assert_eq!(b.player_last_move.as_deref(),Some("STRUGGLE"));assert!(b.player.hp<hp);assert!(b.player.moves.is_empty());
}

#[test]
fn concealed_ghost_cancels_moves_without_spending_pp_and_can_be_escaped() {
    let d = dex();
    for move_name in ["TACKLE", "PROTECT", "EXPLOSION", "STRUGGLE"] {
        let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &[move_name])], "MAROWAK", 30, 5);
        b.ghost_battle = true;
        b.ghost_concealed = true;
        let pp = b.player.moves.clone();
        let hp = (b.player.hp, b.enemy.hp);
        let steps = b.plan_turn(&d, &chart(), move_name);
        assert_eq!((b.player.hp, b.enemy.hp), hp, "{move_name}");
        assert_eq!(b.player.moves, pp, "no PP spent for {move_name}");
        assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("scared"))));
        assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("Get out"))));
        assert!(!b.player_protect);
        assert!(!steps.iter().any(|s| matches!(s, Step::Attack { .. })));
        assert!(b.try_single_escape());
        assert_eq!(b.foe_name(), "GHOST");
        b.player.ability = Some("INTIMIDATE".into());
        assert!(b.intimidate_drop(true).is_empty());
        b.player.ability = Some("TRACE".into());
        assert!(b.entry_trace_for(true).is_none());
        if move_name == "TACKLE" {
            settle_intro(&mut b, &d, &chart());
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
            b.draw(&mut fb);
            if let Ok(dir) = std::env::var("STUDIO_GHOST_EVIDENCE_DIR") {
                fb.save_png(&std::path::Path::new(&dir).join("concealed-ghost.png")).unwrap();
            }
        }
    }
}

#[test]
fn confusion_self_hit_cancels_bide_and_uses_own_hp_display() {
    let d = dex();
    let party = vec![Mon::new(&d, "GASTLY", 25, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "DRATINI", 30, 7);
    b.player.ability = None;
    b.bide_phase = 1; b.bide_lock = Some("BIDE".into()); b.bide_stored = 10;
    b.player_uproar = 3; b.player_rampage = 2;
    b.invuln_lock = Some("FLY".into()); b.invuln_phase = 1;
    let hp = b.player.hp; let mut steps = Vec::new();
    b.self_hit(true, "TACKLE", &mut steps);
    assert!(b.player.hp < hp);
    assert_eq!(b.hp_show[0], Some(hp));
    assert_eq!((b.bide_phase, b.bide_stored, b.player_uproar, b.player_rampage), (0, 0, 0, 0));
    assert!(b.bide_lock.is_none() && b.invuln_lock.is_none());
    assert!(matches!(steps[0], Step::SelfHit { is_player: true, .. }));
}

/// RAMPAGE (THRASH): locks the user into the move 2-3 turns; at the end
/// it snaps into confusion.
#[test]
fn rampage_locks_and_confuses() {
    let d = dex();
    let c = chart();
    let mut landed = None;
    for seed in 0..40u32 {
        let party = vec![Mon::new(&d, "TAUROS", 30, &["THRASH", "TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 24, seed);
        b.enemy.hp = 2000;
        b.enemy.max_hp = 2000;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "THRASH");
        if !steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "THRASH" && *damage > 0)) {
            continue;
        }
        assert!(b.player_rampage > 0, "raging");
        assert_eq!(b.forced_move.as_deref(), Some("THRASH"));
        // Second turn: force THRASH despite the request, then the timer
        // reaches zero (ENDTURN_THRASH, battle_util.c:953-1000) and the
        // fatigue confusion follows.
        let steps2 = b.plan_turn(&d, &c, "TACKLE");
        let forced = steps2.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "THRASH"));
        assert!(forced, "locked into THRASH");
        if b.player_rampage == 0 {
            assert!(steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("confused"))), "confusion at end");
            assert!(b.forced_move.is_none(), "lock cleared");
        }
        landed = Some(seed);
        break;
    }
    assert!(landed.is_some(), "THRASH lands");
}

#[test]
fn single_paralysis_and_endturn_sleep_cancel_hidden_action_but_freeze_preserves_it() {
    let d = dex(); let c = chart();
    for player in [true, false] {
        for name in ["FLY", "DIG", "DIVE", "BOUNCE"] {
            let mut blocked = 0; let mut acted = 0;
            for seed in 0..32u32 {
                let party = vec![Mon::new(&d, "RATTATA", 30, &[name])];
                let mut b = Battle::new(&d, party, "MEOWTH", 30, seed.wrapping_mul(0x9e3779b9));
                b.player_stages.accuracy = 6; b.enemy_stages.accuracy = 6;
                b.player.hp = 5000; b.player.max_hp = 5000;
                b.enemy.hp = 5000; b.enemy.max_hp = 5000;
                b.player.speed = 250; b.enemy.speed = 1;
                if player {
                    b.invuln_lock = Some(name.into()); b.invuln_phase = 1;
                    b.player.moves[0].1 = 0; b.player_status = StatusCondition::Paralysis;
                    b.enemy.moves = vec![("TACKLE".into(), 35)];
                } else {
                    b.enemy_chargeup = Some(name.into());
                    b.enemy.moves = vec![(name.into(), 0)]; b.enemy_status = StatusCondition::Paralysis;
                    b.player.moves = vec![("TACKLE".into(), 35)];
                }
                let steps = b.plan_turn(&d, &c, if player { name } else { "TACKLE" });
                let stopped = steps.iter().any(|s| matches!(s, Step::Immobile {
                    is_player, reason: "is fully paralyzed" } if *is_player == player));
                if stopped { blocked += 1; } else { acted += 1; }
                assert!(semi_target_move(&b, !player).is_none());
                assert_eq!(steps.iter().any(|s| matches!(s, Step::Attack {
                    attacker_is_player, move_name, damage, .. }
                    if *attacker_is_player == player && move_name == name && *damage > 0)), !stopped);
                assert_eq!(if player { b.player.moves[0].1 } else { b.enemy.moves[0].1 }, 0);
            }
            assert!(blocked > 0 && acted > 0);
            for status in [StatusCondition::Sleep(2), StatusCondition::Freeze] {
                let mut preserved = 0;
                for seed in 0..8u32 {
                    let party = vec![Mon::new(&d, "RATTATA", 30, &[name])];
                    let mut b = Battle::new(&d, party, "MEOWTH", 30, seed.wrapping_mul(0x9e3779b9));
                b.player_stages.accuracy = 6; b.enemy_stages.accuracy = 6;
                    b.player.hp = 5000; b.player.max_hp = 5000;
                    b.enemy.hp = 5000; b.enemy.max_hp = 5000;
                    if player {
                        b.invuln_lock = Some(name.into()); b.invuln_phase = 1;
                        b.player.moves[0].1 = 0; b.player_status = status;
                        b.enemy.moves = vec![("TACKLE".into(), 35)];
                    } else {
                        b.enemy_chargeup = Some(name.into());
                        b.enemy.moves = vec![(name.into(), 0)]; b.enemy_status = status;
                        b.player.moves = vec![("TACKLE".into(), 35)];
                    }
                    b.plan_turn(&d, &c, if player { name } else { "TACKLE" });
                    if matches!(status,StatusCondition::Sleep(_)) {
                        assert!(semi_target_move(&b,!player).is_none());
                        preserved += 1;
                    } else if semi_target_move(&b, !player).is_some() {
                        preserved += 1;
                        assert_eq!(semi_target_move(&b, !player), Some(name));
                        if player { b.player_status = StatusCondition::None; }
                        else { b.enemy_status = StatusCondition::None; }
                        b.plan_turn(&d, &c, if player { name } else { "TACKLE" });
                        assert!(semi_target_move(&b, !player).is_none());
                    }
                }
                assert!(preserved > 0, "{name}/{player}/{status:?}");
            }
        }
    }
}

#[test]
fn locked_multi_turn_actions_skip_menu_and_enemy_selection_draw() {
    let d=dex();let c=chart();
    for kind in 0..6 {
        let name=match kind {0=>"FLY",1=>"BIDE",2=>"THRASH",3=>"UPROAR",4=>"ROLLOUT",_=>"HYPER_BEAM"};
        let party=vec![Mon::new(&d,"SNORLAX",30,&[name,"TACKLE"])];
        let mut b=Battle::new(&d,party,"MEOWTH",30,7);
        b.enemy.hp=5000;b.enemy.max_hp=5000;b.player.hp=5000;b.player.max_hp=5000;
        b.enemy.moves=vec![("SPLASH".into(),40)];b.player_stages.accuracy=6;
        match kind {
            0=>{b.invuln_lock=Some(name.into());b.invuln_phase=1;}
            1=>{b.bide_lock=Some(name.into());b.bide_phase=1;}
            2=>{b.forced_move=Some(name.into());b.player_rampage=2;}
            3=>{b.player_uproar=2;}
            4=>{b.forced_move=Some(name.into());b.rollout_count=1;}
            _=>{b.player_recharging=true;b.player_recharge_move=Some(name.into());b.player_last_move=Some(name.into());}
        }
        b.phase=BattlePhase::Menu;b.update(&d,&c,&InputState::new());
        assert!(matches!(b.phase,BattlePhase::Resolving {..}),"{name}");
        if kind==5 {
            assert!(b.player_recharging,"selection cannot clear recharge before execution");
            single_test_tick_until(&mut b,&d,&c,|b|b.script.iter().any(|s|matches!(s,Step::ShowText(t) if t=="It's recharging!")));
            assert!(b.script.iter().any(|s|matches!(s,Step::ShowText(t) if t=="It's recharging!")));
        }
        else {assert_eq!(b.turn_player_move.as_deref(),Some(name));}
        b.cancel_multi_turn(true);b.player_recharging=false;
        b.enemy.moves=vec![(name.into(),5),("TACKLE".into(),35)];
        match kind {
            0=>b.enemy_chargeup=Some(name.into()),
            1=>b.enemy_bide_lock=Some(name.into()),
            2|4=>b.enemy_forced_move=Some(name.into()),
            3=>b.enemy_uproar=2,
            _=>{b.enemy_recharging=true;b.enemy_recharge_move=Some(name.into());b.enemy_last_move=Some(name.into());}
        }
        let calls=b.rng.calls();assert_eq!(b.pick_enemy_move(&d,&c),name);assert_eq!(b.rng.calls(),calls);
        let mut steps=Vec::new();
        // Recharge is a separate flag, not MULTIPLETURNS.
        if kind!=5 {
            b.enemy_status=StatusCondition::Sleep(2);b.finish_turn(&d,&mut steps);
            assert!(b.multi_turn_move(false).is_none());
        }
    }
}

/// M1014：拍长不再是常数 60 —— 一拍的余量是脚本自己的
/// `waitmessage B_WAIT_TIME_LONG`（64，`Cmd_waitmessage` 从 controller 的
/// 那次打印结束那一刻起数），而按键是 `canABSpeedUpPrint`：它把**打字**结
/// 束掉，不推进脚本（src/text.c:645-655）。
#[test]
fn a_step_beat_is_the_printers_own_time_plus_its_wait() {
    let d = dex();
    let c = chart();
    let mut b = strike_battle("SCRATCH");
    b.script = vec![Step::ShowText("one".into()), Step::ShowText("two".into())];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    assert_eq!(b.step_beat, b.typed_cost() + B_WAIT_TIME_LONG);
    let mut input = InputState::new();
    // No press: the step advances exactly when the line is up plus 64.
    for i in 0..b.step_beat {
        input.begin_frame();
        b.update(&d, &c, &input);
        assert_eq!(b.script_pos, 0, "still the first step at frame {i}");
    }
    input.begin_frame();
    b.update(&d, &c, &input);
    assert_eq!(b.script_pos, 1, "and the next one lands on the beat's own frame");
    // A press mid-print is `canABSpeedUpPrint`: the line finishes, and the
    // 64-frame count runs from there.
    let mut b = strike_battle("SCRATCH");
    b.script = vec![Step::ShowText("one".into()), Step::ShowText("two".into())];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    input.begin_frame();
    input.press(GbButton::A);
    b.update(&d, &c, &input);
    input.release(GbButton::A);
    assert!(b.message_typed(), "the press finished the line");
    // The press landed on the step's own first frame (`t` = 0), so the
    // count runs out 64 frames from here — not from the line's full
    // printing time.
    assert_eq!(b.step_beat, B_WAIT_TIME_LONG, "the wait counts from here");
    assert_eq!(b.script_pos, 0, "and the script has not moved on");
}

/// The escape message follows the shake count table
/// (gBallEscapeStringIds, battle_message.c:470-473).
#[test]
fn breakout_messages_match_the_shake_table() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    b.bag.add("POKE_BALL", 1);
    for (shakes, expected) in [
        (0u8, "Oh, no!"),
        (1, "Aww!"),
        (2, "Aargh!"),
        (3, "Shoot!"),
    ] {
        b.pending_ball = Some(PendingBall {
            outcome: firered_data::CatchOutcome::BrokeOut(shakes),
            ball: "POKE_BALL".into(),
            safari: false,
            safari_flee: false,
        });
        b.ball_anim = Some(crate::ball_anim::BallAnim::start(
            crate::ball_anim::BallKind::Poke,
            shakes,
            crate::ball_anim::BallOutcome::BrokeFree,
        ));
        b.finish_ball_throw(&dex());
        let text = b.message.join("\n");
        assert!(text.contains(expected), "shakes {shakes}: {text}");

    }
}

#[test]
fn declined_move_waits_for_its_page_but_has_no_success_fanfare_or_long_wait() {
    let d=dex();let c=chart();
    let mon=Mon::new(&d,"CHARMANDER",19,&["SCRATCH","GROWL","EMBER","METAL_CLAW"]);
    let mut b=Battle::new(&d,vec![mon],"RATTATA",5,7);
    b.script=vec![Step::LearnMoveAsk {party_slot:0,name:"SMOKESCREEN".into()},Step::ShowText("AFTER".into())];
    b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();b.take_sfx_requests();
    assert!(b.finish_move_learning(None,&d));
    for _ in 0..600 {b.update(&d,&c,&InputState::default());}
    assert_eq!(b.script_pos,1);assert_eq!(b.message,vec!["CHARMANDER did not learn","SMOKESCREEN."]);
    assert!(b.take_sfx_requests().is_empty());
    let mut input=InputState::default();input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);
    assert_eq!(b.script_pos,2);assert_eq!(b.message[0],"AFTER");
    assert_eq!(b.party[0].moves[1].0,"GROWL");
}
