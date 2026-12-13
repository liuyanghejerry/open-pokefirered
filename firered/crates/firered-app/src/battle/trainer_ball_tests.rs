//! Real selected Bag input. Only the initial combatants/items are fixtures;
//! all printer/movie/wait/AF/enemy command completion uses Battle::update.
use super::*;

fn tick(b: &mut Battle, d: &Pokedex, c: &TypeChart, key: Option<GbButton>) {
    let mut input = InputState::new();
    input.begin_frame();
    if let Some(key) = key {
        input.press(key);
    }
    b.update(d, c, &input);
}
fn tap(b: &mut Battle, d: &Pokedex, c: &TypeChart, key: GbButton) {
    tick(b, d, c, Some(key));
    tick(b, d, c, None);
}
fn board(d: &Pokedex, ball: &str) -> Battle {
    let mut player = Mon::new(d, "PORYGON", 50, &["TACKLE"]);
    player.hp = 500;
    player.max_hp = 500;
    player.defense = 500;
    player.held_item = None;
    let mut enemy = Mon::new(d, "RATTATA", 5, &["TACKLE"]);
    enemy.ability = Some("SHELL_ARMOR".into());
    enemy.held_item = None;
    let mut b = Battle::new_trainer(d, vec![player], vec![enemy], "JOEY".into(), 5);
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.enemy_stages.accuracy = 6;
    b.bag = firered_data::Bag::default();
    assert!(b.bag.add(ball, 2));
    b
}
fn menu(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    for n in 0..20000 {
        if matches!(b.phase, BattlePhase::Menu) && !b.single_action_active() {
            return;
        }
        tick(b, d, c, (n % 2 == 0).then_some(GbButton::A));
    }
    panic!(
        "queue did not return: {} {:?} {}",
        b.debug_phase(),
        b.message,
        b.single_action_owner.projection()
    );
}
fn throw(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    assert!(matches!(b.phase, BattlePhase::Menu));
    tap(b, d, c, GbButton::Right);
    tap(b, d, c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::BagMenu));
    tap(b, d, c, GbButton::Right); // native POKE BALLS pocket
    tap(b, d, c, GbButton::A);
    tap(b, d, c, GbButton::A);
}

#[test]
fn selected_trainer_ball_uses_original_printers_special_ack_three_waits_and_finishaction() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, "POKE_BALL");
    menu(&mut b, &d, &c);
    let hp = b.player.hp;
    let pp = b.enemy.moves[0].1;
    let ppp = b.player.moves[0].1;
    let history = b.single_history_projection();
    let caught = b.caught_species.clone();
    throw(&mut b, &d, &c);
    assert_eq!(b.bag.count("POKE_BALL"), 1);
    assert_eq!(b.single_action_owner.completed(), 0);
    assert_eq!(
        b.single_action_owner.pending().unwrap().kind,
        action_finished::Kind::Item
    );
    assert_eq!(b.enemy.moves[0].1, pp, "planning has not executed enemy PP");
    let mut prints = Vec::new();
    let mut waits = [0; 3];
    let mut saw_movie = false;
    let mut saw_early_ack = false;
    let mut saw_ball = false;
    let mut saw_impact = false;
    let mut saw_free = false;
    let mut first_af = false;
    for n in 0..30000 {
        if let Some(p) = &b.trainer_ball {
            if !p.movie {
                if let Some(last) = &p.last_animation {
                    assert_eq!(last["frees"], 1);
                    assert_eq!(last["loads"], 1);
                    assert_eq!(last["loaded"], false);
                    assert_eq!(last["sprite"]["in_use"], false);
                    saw_free = true;
                }
            }
            if b.trainer_ball_exec(p) == 0 {
                match p.pc {
                    Pc::WaitUsed => waits[0] += 1,
                    Pc::WaitBlocked => waits[1] += 1,
                    Pc::WaitThief => waits[2] += 1,
                    _ => {}
                }
            }
            if let Some(anim) = &b.move_anim {
                saw_movie = true;
                saw_ball |= anim.drawn_trainer_ball().is_some();
                saw_impact |= anim
                    .sprites()
                    .iter()
                    .any(|s| s.template == "gBasicHitSplatSpriteTemplate");
                if matches!(p.controller, Controller::Idle) && !anim.is_done() {
                    saw_early_ack = true;
                }
                assert!(prints.contains(&257), "used257 precedes launching Special");
                assert_eq!(b.enemy.moves[0].1, pp);
                assert_eq!(b.player.hp, hp);
            }
        }
        if let Some(text) = b.native_text_debug() {
            let id = text["string_id"].as_u64().unwrap() as u16;
            if [257, 259, 260].contains(&id) && prints.last() != Some(&id) {
                prints.push(id);
            }
        }
        if b.single_action_owner.completed() == 1 && !first_af {
            first_af = true;
            let af = b.single_action_owner.projection();
            assert_eq!(af["last"]["terminal"], "FinishAction");
            assert_eq!(
                b.enemy.moves[0].1, pp,
                "enemy starts only after actual player AF"
            );
            assert_eq!(
                b.single_history_projection()["last_moves"],
                history["last_moves"],
                "no ball MoveEnd"
            );
        }
        if b.single_action_owner.completed() == 2 && matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, &d, &c, (n % 2 == 0).then_some(GbButton::A));
    }
    assert_eq!(prints, vec![257, 259, 260]);
    assert_eq!(waits, [64, 64, 64]);
    assert!(
        saw_movie && saw_ball && saw_impact,
        "actual Special_BallThrow and impact branch ran"
    );
    assert!(
        saw_early_ack,
        "Doing=false ACK is not delayed to Special EOF"
    );
    assert!(
        saw_free,
        "actual terminal callback retained FreeBallGfx evidence after early ACK"
    );
    assert!(first_af);
    assert_eq!(b.single_action_owner.completed(), 2);
    assert_eq!(b.enemy.moves[0].1, pp - 1);
    assert!(b.player.hp < hp);
    assert_eq!(b.player.moves[0].1, ppp);
    assert_eq!(b.caught_species, caught);
    assert!(b.caught.is_none());
    assert!(b.ball_anim.is_none());
    assert!(b.trainer_ball.is_none());
}

#[test]
fn master_ball_trainer_block_is_not_a_capture_or_master_ball_roll() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut normal = board(&d, "POKE_BALL");
    let mut master = board(&d, "MASTER_BALL");
    menu(&mut normal, &d, &c);
    menu(&mut master, &d, &c);
    assert_eq!(normal.rng.state(), master.rng.state());
    throw(&mut normal, &d, &c);
    throw(&mut master, &d, &c);
    assert_eq!(
        normal.rng.calls(),
        master.rng.calls(),
        "no MasterBall catch draw in trainer branch"
    );
    assert_eq!(normal.rng.state(), master.rng.state());
    assert_eq!(master.bag.count("MASTER_BALL"), 1);
    assert!(master.pending_ball.is_none());
    assert!(master.caught.is_none());
    assert!(!master.capture_stat_requested);
    menu(&mut master, &d, &c);
    assert_eq!(master.single_action_owner.completed(), 2);
}

#[test]
fn ghost_precedes_trainer_and_full_storage_precedes_both_without_a_turn() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut ghost = board(&d, "MASTER_BALL");
    menu(&mut ghost, &d, &c);
    ghost.ghost_battle = true; // declared Tower branch fixture
    ghost.use_item(&d, "MASTER_BALL"); ghost.finish_capture_prefix_for_test(&d);
    assert_eq!(ghost.bag.count("MASTER_BALL"), 1);
    assert!(ghost.trainer_ball.is_none());
    assert!(
        ghost.ball_anim.is_some(),
        "Cmd_handleballthrow's GHOST test precedes TRAINER"
    );
    let mut full = board(&d, "MASTER_BALL");
    menu(&mut full, &d, &c);
    full.set_capture_storage_full(true);
    // First Menu frame runs HandleTurnActionSelectionState's opponent preselection once.
    full.update(&d, &c, &InputState::new());
    let rng = (full.rng.state(), full.rng.calls());
    throw(&mut full, &d, &c);
    assert!(matches!(full.phase, BattlePhase::BagMenu));
    assert_eq!(full.bag_state.msg.as_deref(), Some("The BOX is full."));
    assert_eq!(full.bag.count("MASTER_BALL"), 2);
    assert_eq!((full.rng.state(), full.rng.calls()), rng);
    assert!(full.trainer_ball.is_none());
    assert!(!full.single_action_active());
    tap(&mut full, &d, &c, GbButton::A);
    assert!(full.bag_state.msg.is_none());
    assert!(matches!(full.phase, BattlePhase::BagMenu));
    assert_eq!(full.bag.count("MASTER_BALL"), 2);
}

#[test]
fn thrown_ball_is_visible_but_native_priority_zero_healthbox_occludes_it() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, "POKE_BALL");
    menu(&mut b, &d, &c);
    throw(&mut b, &d, &c);
    let mut visible = false;
    let mut covered = 0;
    for n in 0..2000 {
        let ball = b.move_anim.as_ref().and_then(|a| a.drawn_trainer_ball());
        if let Some((kind, bx, by)) = ball {
            // Drawing-only isolation at the identical callback. No update,
            // sprite/history/RNG/HP mutation or fabricated ball position.
            let mut with = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            b.draw(&mut with);
            let movie = b.move_anim.take();
            let mut without = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            b.draw(&mut without);
            b.move_anim = movie;
            let shell = firered_data::battle_balls::frame(kind.art_name(), 0);
            let box_art = firered_data::battle_bg::healthbox_opponent();
            let mut overlap = 0;
            for y in 0..16i32 {
                for x in 0..16i32 {
                    if shell[((y * 16 + x) * 4 + 3) as usize] == 0 {
                        continue;
                    }
                    let (px, py) = (bx + x - 8, by + y - 8);
                    if !(0..240).contains(&px) || !(0..160).contains(&py) {
                        continue;
                    }
                    let cell = ((py * 240 + px) * 4) as usize;
                    let in_box = (12..140).contains(&px)
                        && (14..46).contains(&py)
                        && box_art[(((py - 14) * 128 + px - 12) * 4 + 3) as usize] != 0;
                    if in_box {
                        overlap += 1;
                        assert_eq!(
                            &with.data[cell..cell + 4],
                            &without.data[cell..cell + 4],
                            "priority0 healthbox must cover ball priority2/sub29 at ({px},{py})"
                        );
                    } else {
                        visible |= with.data[cell..cell + 4] != without.data[cell..cell + 4];
                    }
                }
            }
            covered = covered.max(overlap);
            if visible && covered >= 16 {
                break;
            }
        }
        tick(&mut b, &d, &c, (n % 2 == 0).then_some(GbButton::A));
    }
    assert!(visible, "real ball OBJ was painted outside the healthbox");
    assert!(
        covered >= 16,
        "actual original arc reached an opaque healthbox overlap"
    );
}

fn choose_first_move(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    assert!(matches!(b.phase, BattlePhase::Menu));
    tap(b, d, c, GbButton::Left);
    tap(b, d, c, GbButton::Up);
    assert_eq!(b.cursor, 0);
    tap(b, d, c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::MoveSelect));
    tap(b, d, c, GbButton::Left);
    tap(b, d, c, GbButton::Up);
    assert_eq!(b.move_cursor, 0);
    tap(b, d, c, GbButton::A);
}

#[test]
fn real_fury_cutter_ball_fury_cutter_queue_breaks_consecutive_hit_count() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut player = Mon::new(&d, "SCYTHER", 50, &["FURY_CUTTER"]);
    player.held_item = None;
    player.ability = Some("SHELL_ARMOR".into());
    let mut foe = Mon::new(&d, "SNORLAX", 50, &["SPLASH"]);
    foe.hp = 4000;
    foe.max_hp = 4000;
    foe.held_item = None;
    foe.ability = Some("SHELL_ARMOR".into());
    let mut b = Battle::new_trainer(&d, vec![player], vec![foe], "JOEY".into(), 5);
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.player_stages.accuracy = 6;
    b.bag = firered_data::Bag::default();
    assert!(b.bag.add("POKE_BALL", 2));
    menu(&mut b, &d, &c);
    let pp = b.player.moves[0].1;
    choose_first_move(&mut b, &d, &c);
    menu(&mut b, &d, &c);
    assert_eq!(
        b.fury_count[0], 1,
        "the first real hit, not an injected counter"
    );
    assert_eq!(b.player.moves[0].1, pp - 1);
    assert_eq!(b.single_action_owner.completed(), 2);
    throw(&mut b, &d, &c);
    assert_eq!(
        b.fury_count[0], 0,
        "UseItem clears the streak before native257"
    );
    assert_eq!(b.bag.count("POKE_BALL"), 1);
    menu(&mut b, &d, &c);
    assert_eq!(b.single_action_owner.completed(), 4);
    assert_eq!(
        b.player.moves[0].1,
        pp - 1,
        "the blocked ball is not another move"
    );
    choose_first_move(&mut b, &d, &c);
    menu(&mut b, &d, &c);
    assert_eq!(
        b.fury_count[0], 1,
        "the next actual hit restarts at the first multiplier"
    );
    assert_eq!(b.player.moves[0].1, pp - 2);
    assert_eq!(b.single_action_owner.completed(), 6);
    assert_eq!(b.enemy.moves[0].1, d.move_("SPLASH").unwrap().pp - 3);
}

fn declared_useitem_boundary(d: &Pokedex) -> Battle {
    let mut b = board(d, "POKE_BALL");
    // Admitted original HandleAction_UseItem boundary snapshot. The bit
    // combinations are command inputs, not a claim that prior turns were
    // naturally executed or that Destiny Bond's wider lifetime is complete.
    b.phase = BattlePhase::Menu;
    b.fury_count[0] = 3;
    b.player_destiny = true;
    b.player_grudge = true;
    b.enemy_destiny = true;
    b.enemy_grudge = true;
    b.player_confusion = 3;
    b.enemy_confusion = 2;
    b.player_ingrain = true;
    b.player_taunted = 2;
    b.player_stages.attack = -2;
    b
}

#[test]
fn trainer_item_entry_clears_only_actor_fury_destiny_grudge_at_declared_command_boundary() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let rows = include_str!(
        "../../../../assets/recreation-battle-pp/useitem-entry-clear-native/trace-O2.jsonl"
    )
    .lines()
    .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
    .filter(|row| row["suite"] == "literal-full-UseItem-ball-entry" && row["actor"] == 0);
    let mut checked = 0;
    for row in rows {
        let before = &row["before"];
        let after = &row["after"];
        let value = |state: &serde_json::Value, key: &str, id: usize| {
            state[key][id].as_u64().unwrap() as u32
        };
        let ball = match row["returned_item"].as_u64().unwrap() {
            1 => "MASTER_BALL",
            4 => "POKE_BALL",
            5 => "SAFARI_BALL",
            12 => "PREMIER_BALL",
            id => panic!("undeclared original ball {id}"),
        };
        let mut b = declared_useitem_boundary(&d);
        b.bag = firered_data::Bag::default();
        assert!(b.bag.add(ball, 2));
        b.fury_count[0] = value(before, "fury_count", 0);
        b.player_destiny = value(before, "status2", 0) & 0x0200_0000 != 0;
        b.player_grudge = value(before, "status3", 0) & 0x4000 != 0;
        b.enemy_destiny = value(before, "status2", 1) & 0x0200_0000 != 0;
        b.enemy_grudge = value(before, "status3", 1) & 0x4000 != 0;
        // Project only represented fields from the original four-bank raw
        // command fixture. This is not a claim of complete status/ABI parity.
        let hp = (b.player.hp, b.enemy.hp);
        let pp = (b.player.moves.clone(), b.enemy.moves.clone());
        tap(&mut b, &d, &c, GbButton::Right);
        tap(&mut b, &d, &c, GbButton::A);
        assert!(matches!(b.phase, BattlePhase::BagMenu));
        tap(&mut b, &d, &c, GbButton::Right);
        tap(&mut b, &d, &c, GbButton::A);
        assert!(b.bag_state.menu.is_some(), "real ball USE context");
        tick(&mut b, &d, &c, Some(GbButton::A)); // actual admission, before next CB1's257
        assert_eq!(b.fury_count[0], value(after, "fury_count", 0), "{row}");
        assert_eq!(
            b.player_destiny,
            value(after, "status2", 0) & 0x0200_0000 != 0,
            "{row}"
        );
        assert_eq!(
            b.player_grudge,
            value(after, "status3", 0) & 0x4000 != 0,
            "{row}"
        );
        assert_eq!(
            b.enemy_destiny,
            value(after, "status2", 1) & 0x0200_0000 != 0,
            "other bank {row}"
        );
        assert_eq!(
            b.enemy_grudge,
            value(after, "status3", 1) & 0x4000 != 0,
            "other bank {row}"
        );
        assert_eq!((b.player_confusion, b.enemy_confusion), (3, 2));
        assert!(b.player_ingrain);
        assert_eq!(b.player_taunted, 2);
        assert_eq!(b.player_stages.attack, -2);
        assert_eq!((b.player.hp, b.enemy.hp), hp);
        assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), pp);
        assert_eq!(b.bag.count(ball), 1);
        assert_eq!(b.trainer_ball.as_ref().unwrap().pc, Pc::Used);
        assert!(b.native_text.is_none(), "clear happens before native257");
        assert_eq!(
            b.single_action_owner.pending().unwrap().native_attacker,
            after["attacker"].as_u64().unwrap() as usize
        );
        checked += 1;
    }
    assert_eq!(
        checked, 40,
        "all actor0 full UseItem entries: eight counters times five raw bit patterns"
    );
}

#[test]
fn capacity_refusal_and_real_bag_cancel_do_not_run_useitem_entry_clear() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = declared_useitem_boundary(&d);
    b.set_capture_storage_full(true);
    let rng = (b.rng.state(), b.rng.calls());
    b.use_item(&d, "POKE_BALL");
    assert_eq!(
        (b.fury_count[0], b.player_destiny, b.player_grudge),
        (3, true, true)
    );
    assert!(b.enemy_destiny && b.enemy_grudge);
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
    assert_eq!(b.bag.count("POKE_BALL"), 2);
    assert!(!b.single_action_active());
    assert!(b.trainer_ball.is_none());
    // A acknowledges the refusal in place; the following genuine B returns
    // the unchanged Bag selection to the command menu, without UseItem.
    tap(&mut b, &d, &c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::BagMenu));
    tap(&mut b, &d, &c, GbButton::B);
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(
        (b.fury_count[0], b.player_destiny, b.player_grudge),
        (3, true, true)
    );
    assert_eq!(b.bag.count("POKE_BALL"), 2);
    assert!(!b.single_action_active());
    assert_eq!((b.player_confusion, b.enemy_confusion), (3, 2));
    assert!(b.player_ingrain);
}

// Same unchanged original HandleAction_UseItem oracle as the trainer branch,
// but enter through the actual wild/ghost Bag UI. Initial volatile bits are
// declared command-boundary inputs, not naturally acquired status histories.
#[test]
fn ordinary_ball_useitem_entry_matches_original_actor_cleanup() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut checked = 0;
    for ghost in [false, true] {
        for line in include_str!("../../../../assets/recreation-battle-pp/useitem-entry-clear-native/trace-O2.jsonl").lines() {
            let row: serde_json::Value = serde_json::from_str(line).unwrap();
            if row["suite"] != "literal-full-UseItem-ball-entry" || row["actor"] != 0 { continue; }
            let value = |state: &serde_json::Value, key: &str, id: usize| state[key][id].as_u64().unwrap() as u32;
            let ball = match row["returned_item"].as_u64().unwrap() {
                1 => "MASTER_BALL", 4 => "POKE_BALL", 5 => "SAFARI_BALL", 12 => "PREMIER_BALL",
                id => panic!("undeclared original ball {id}"),
            };
            let mut b = Battle::new(&d, vec![Mon::new(&d, "PORYGON", 50, &["TACKLE"])], "RATTATA", 5, 5);
            b.phase = BattlePhase::Menu;
            b.ghost_battle = ghost;
            b.enemy.moves = vec![("SPLASH".into(), 40)];
            b.bag = firered_data::Bag::default();
            assert!(b.bag.add(ball, 2));
            b.fury_count[0] = value(&row["before"], "fury_count", 0);
            b.player_destiny = value(&row["before"], "status2", 0) & 0x0200_0000 != 0;
            b.player_grudge = value(&row["before"], "status3", 0) & 0x4000 != 0;
            b.enemy_destiny = value(&row["before"], "status2", 1) & 0x0200_0000 != 0;
            b.enemy_grudge = value(&row["before"], "status3", 1) & 0x4000 != 0;
            b.player_confusion = 3;
            b.enemy_confusion = 2;
            b.player_ingrain = true;
            b.player_taunted = 2;
            b.player_stages.attack = -2;
            let hp = (b.player.hp, b.enemy.hp);
            let pp = (b.player.moves.clone(), b.enemy.moves.clone());
            tap(&mut b, &d, &c, GbButton::Right);
            tap(&mut b, &d, &c, GbButton::A);
            assert!(matches!(b.phase, BattlePhase::BagMenu));
            tap(&mut b, &d, &c, GbButton::Right);
            tap(&mut b, &d, &c, GbButton::A);
            assert!(b.bag_state.menu.is_some());
            tick(&mut b, &d, &c, Some(GbButton::A));
            assert_eq!(b.fury_count[0], value(&row["after"], "fury_count", 0), "ghost={ghost}: {row}");
            assert_eq!(b.player_destiny, value(&row["after"], "status2", 0) & 0x0200_0000 != 0);
            assert_eq!(b.player_grudge, value(&row["after"], "status3", 0) & 0x4000 != 0);
            assert_eq!(b.enemy_destiny, value(&row["after"], "status2", 1) & 0x0200_0000 != 0);
            assert_eq!(b.enemy_grudge, value(&row["after"], "status3", 1) & 0x4000 != 0);
            assert_eq!((b.player_confusion, b.enemy_confusion), (3, 2));
            assert!(b.player_ingrain);
            assert_eq!(b.player_taunted, 2);
            assert_eq!(b.player_stages.attack, -2);
            assert_eq!((b.player.hp, b.enemy.hp), hp);
            assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), pp);
            assert_eq!(b.bag.count(ball), 1);
            assert!(b.capture_prefix.is_some(), "UseItem entry precedes print257/ball opcode");
            assert!(b.pending_ball.is_none());
            checked += 1;
        }
    }
    assert_eq!(checked, 80);
}

#[test]
fn ordinary_ball_refusal_empty_bag_and_cancel_preserve_useitem_entry_state() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for ghost in [false, true] {
        for refusal in ["full", "empty", "cancel"] {
            let mut b = Battle::new(&d, vec![Mon::new(&d, "PORYGON", 50, &["TACKLE"])], "RATTATA", 5, 5);
            b.phase = BattlePhase::Menu;
            b.ghost_battle = ghost;
            b.fury_count[0] = 3;
            b.player_destiny = true;
            b.player_grudge = true;
            b.enemy_destiny = true;
            b.enemy_grudge = true;
            b.bag = firered_data::Bag::default();
            if refusal != "empty" { assert!(b.bag.add("POKE_BALL", 2)); }
            // First Menu frame runs HandleTurnActionSelectionState's opponent preselection once.
            b.update(&d, &c, &InputState::new());
            let rng = (b.rng.state(), b.rng.calls());
            if refusal == "cancel" {
                tap(&mut b, &d, &c, GbButton::Right);
                tap(&mut b, &d, &c, GbButton::A);
                assert!(matches!(b.phase, BattlePhase::BagMenu));
                tap(&mut b, &d, &c, GbButton::B);
                assert!(matches!(b.phase, BattlePhase::Menu));
            } else {
                b.set_capture_storage_full(refusal == "full");
                b.use_item(&d, "POKE_BALL");
            }
            assert_eq!((b.fury_count[0], b.player_destiny, b.player_grudge), (3, true, true));
            assert!(b.enemy_destiny && b.enemy_grudge);
            assert_eq!((b.rng.state(), b.rng.calls()), rng);
            assert_eq!(b.bag.count("POKE_BALL"), if refusal == "empty" { 0 } else { 2 });
            assert!(b.pending_ball.is_none());
            assert!(!b.single_action_active());
        }
    }
}

#[test]
fn actual_wild_fury_cutter_ball_fury_cutter_restarts_streak() {
    // After the first move the scene has native resources. Its ball movie
    // requires Game's controller / RunTasks / VBlank callbacks as in play.
    fn tick(g: &mut crate::game::FireRedGame, key: Option<GbButton>) {
        let mut input = InputState::new();
        if let Some(key) = key {input.press(key);}
        g.update(&input);
    }
    fn tap(g: &mut crate::game::FireRedGame, key: GbButton) {
        tick(g, Some(key));tick(g, None);
    }
    fn menu(g: &mut crate::game::FireRedGame) {
        for frame in 0..20_000 {
            let b = g.battle.as_ref().expect("failed throw retains the encounter");
            if matches!(b.phase, BattlePhase::Menu) && !b.single_action_active() {return;}
            tick(g, (frame % 2 == 0).then_some(GbButton::A));
        }
        panic!("game-owned battle did not return: {}", g.debug_state());
    }
    fn attack(g: &mut crate::game::FireRedGame) {
        for key in [GbButton::Left, GbButton::Up, GbButton::A, GbButton::Left, GbButton::Up, GbButton::A] {tap(g, key);}
    }
    let d = Pokedex::load();
    let mut player = Mon::new(&d, "SCYTHER", 50, &["FURY_CUTTER"]);
    player.held_item = None;
    player.ability = Some("SHELL_ARMOR".into());
    let mut b = Battle::new(&d, vec![player], "SNORLAX", 50, 5);
    b.enemy.hp = 4000;
    b.enemy.max_hp = 4000;
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.enemy.held_item = None;
    b.enemy.ability = Some("SHELL_ARMOR".into());
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.player_stages.accuracy = 6;
    b.bag = firered_data::Bag::default();
    assert!(b.bag.add("POKE_BALL", 2));
    let mut g = crate::game::FireRedGame::new("Route1").unwrap();
    g.party = b.party.clone();g.rng = b.rng.clone();g.bag = b.bag.clone();
    g.text_speed = 2;g.battle = Some(Box::new(b));
    menu(&mut g);
    let pp = g.battle.as_ref().unwrap().player.moves[0].1;
    attack(&mut g);menu(&mut g);
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.fury_count[0], 1, "first real Fury Cutter hit");
    assert_eq!(b.player.moves[0].1, pp - 1);
    for key in [GbButton::Right, GbButton::A, GbButton::Right, GbButton::A, GbButton::A] {tap(&mut g, key);}
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.fury_count[0], 0, "actual Bag USE ends the consecutive streak");
    assert_eq!(b.bag.count("POKE_BALL"), 1);
    let mut movie = false;
    let mut broke_out = false;
    for frame in 0..20_000 {
        let b = g.battle.as_ref().expect("declared seed produces a failed throw");
        movie |= b.native_sendout.as_ref().is_some_and(|n| n.owner.state.capture.as_ref().is_some_and(|c| c.active));
        broke_out |= b.pending_ball.as_ref().is_some_and(|p| matches!(p.outcome, firered_data::CatchOutcome::BrokeOut(_)));
        if matches!(b.phase, BattlePhase::Menu) && !b.single_action_active() {break;}
        tick(&mut g, (frame % 2 == 0).then_some(GbButton::A));
    }
    assert!(movie && broke_out, "actual native throw and failed result must both run");
    menu(&mut g);
    assert_eq!(g.battle.as_ref().unwrap().player.moves[0].1, pp - 1, "throw spends no move PP");
    attack(&mut g);menu(&mut g);
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.fury_count[0], 1, "next real hit starts at the first multiplier");
    assert_eq!(b.player.moves[0].1, pp - 2);
    assert_eq!(b.enemy.moves[0].1, 37, "one Splash per actual turn, including failed ball");
}

fn wild_master_boundary(d: &Pokedex) -> Battle {
    let mut b = Battle::new(d, vec![Mon::new(d, "PORYGON", 50, &["TACKLE"])], "MAGIKARP", 20, 5);
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.phase = BattlePhase::Menu;
    b.text_speed = 2;
    b.bag = firered_data::Bag::default();
    assert!(b.bag.add("MASTER_BALL", 2));
    b
}

fn reach_capture_printer(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    for _ in 0..3 {
        if b.native_text.as_ref().is_some_and(|t| t.projection()["string_id"] == 257) { return; }
        assert!(b.pending_ball.is_none());
        tick(b, d, c, None);
    }
    assert_eq!(b.native_text.as_ref().unwrap().projection()["string_id"], 257);
}

#[test]
fn ordinary_throw_type_checks_take_separate_globally_guarded_callbacks() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut b = wild_master_boundary(&d);
    b.native_sendout_enabled = true;
    b.request_native_single_sendout();
    // Declared UseItem command-entry boundary; real selected Bag admission is
    // covered below. Original ThrowBall: old-man check, DUDE check, print257.
    b.use_item(&d, "MASTER_BALL");
    let rng = (b.rng.state(), b.rng.calls());
    assert!(b.native_text.is_none());
    tick(&mut b, &d, &c, None); // first jumpifbattletype
    assert!(b.native_text.is_none());
    for check in 0..2 {
        b.native_sendout.as_mut().unwrap().owner.state.exec_mask = 2;
        for _ in 0..20 { tick(&mut b, &d, &c, None); }
        assert!(b.native_text.is_none(), "foreign bit holds opcode {check}");
        assert!(b.pending_ball.is_none());
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        b.native_sendout.as_mut().unwrap().owner.state.exec_mask = 0;
        tick(&mut b, &d, &c, None);
        if check == 0 { assert!(b.native_text.is_none(), "second jump cannot also print"); }
    }
    assert_eq!(b.native_text.as_ref().unwrap().projection()["string_id"], 257);
    assert_eq!(b.native_sendout.as_ref().unwrap().owner.state.exec_mask, 1);
    assert!(!b.native_capture_results.used_master);
    assert!(b.ball_anim.is_none());
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
}

#[test]
fn ordinary_used_item_printer_precedes_capture_random_metadata_and_movie() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut b = wild_master_boundary(&d);
    let old_ball = b.enemy.pokeball;
    throw(&mut b, &d, &c);
    reach_capture_printer(&mut b, &d, &c);
    assert!(b.ball_anim.is_none(), "native257 printer owns the callback before handleballthrow");
    assert!(b.pending_ball.is_none());
    assert!(!b.native_capture_results.used_master);
    assert_eq!(b.enemy.pokeball, old_ball);
    assert_eq!(b.native_text.as_ref().unwrap().projection()["string_id"], 257);
    let rng = (b.rng.state(), b.rng.calls());
    for _ in 0..1000 {
        if b.ball_anim.is_some() { break; }
        assert_eq!((b.rng.state(), b.rng.calls()), rng, "printer cannot draw capture RNG");
        assert!(!b.native_capture_results.used_master);
        tick(&mut b, &d, &c, None);
    }
    assert!(b.ball_anim.is_some(), "actual printer ACK reaches command");
    assert!(b.native_capture_results.used_master);
    assert_eq!(b.rng.calls(), rng.1 + 1, "retail Master command consumes exactly one draw");
    assert_eq!(b.enemy.pokeball, 1);
    assert_eq!(b.bag.count("MASTER_BALL"), 1);
}

#[test]
fn another_battlers_exec_bit_holds_ordinary_capture_after_printer_ack() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut b = wild_master_boundary(&d);
    // Declared shared-controller boundary, not a replay of the opening host.
    b.native_sendout_enabled = true;
    b.request_native_single_sendout();
    throw(&mut b, &d, &c);
    reach_capture_printer(&mut b, &d, &c);
    b.native_sendout.as_mut().unwrap().owner.state.exec_mask |= 2;
    let rng = (b.rng.state(), b.rng.calls());
    for _ in 0..500 { tick(&mut b, &d, &c, None); }
    assert!(b.native_text.as_ref().unwrap().complete());
    assert!(b.ball_anim.is_none(), "foreign exec bit blocks the original command");
    assert!(!b.native_capture_results.used_master);
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
    assert_eq!(b.native_sendout.as_ref().unwrap().owner.state.exec_mask, 2);
    b.native_sendout.as_mut().unwrap().owner.state.exec_mask = 0;
    tick(&mut b, &d, &c, None);
    assert!(b.ball_anim.is_some());
    assert!(b.native_capture_results.used_master);
    assert_eq!(b.rng.calls(), rng.1 + 1);
}

#[test]
fn capture_admission_keeps_another_controllers_printer_until_global_ack() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut b = wild_master_boundary(&d);
    b.native_sendout_enabled = true;
    b.request_native_single_sendout();
    b.put_native_message(99, "Previous controller's message".into(), &[]);
    b.native_sendout.as_mut().unwrap().owner.state.exec_mask = 2;
    b.use_item(&d, "MASTER_BALL");
    assert_eq!(b.native_text.as_ref().unwrap().projection()["string_id"], 99);
    let rng = (b.rng.state(), b.rng.calls());
    for _ in 0..500 { tick(&mut b, &d, &c, None); }
    assert_eq!(b.native_text.as_ref().unwrap().projection()["string_id"], 99);
    assert!(b.native_text.as_ref().unwrap().complete());
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
    assert!(b.pending_ball.is_none());
    b.native_sendout.as_mut().unwrap().owner.state.exec_mask = 0;
    reach_capture_printer(&mut b, &d, &c);
    assert_eq!(b.native_text.as_ref().unwrap().projection()["string_id"], 257);
    assert!(b.pending_ball.is_none());
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
}
