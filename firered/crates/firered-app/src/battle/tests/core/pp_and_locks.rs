//! Pp and locks regression tests.

use super::*;

#[test]
fn single_focus_punch_substitute_hits_do_not_interrupt_and_failure_pays_pp() {
    let d=dex();let c=chart();
    for player in [true,false] {for incoming in ["SCRATCH","WATER_GUN"] {for sub in [0,1,5000] {for pressure in [true,false] {
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"FOCUS_PUNCH"} else {incoming}])];
        let mut b=Battle::new(&d,party,"SNORLAX",30,5);b.ai_flags=0;
        b.enemy.moves=vec![(if player {incoming} else {"FOCUS_PUNCH"}.into(),5)];b.player.moves[0].1=5;
        b.player.hp=5000;b.enemy.hp=5000;b.player.max_hp=5000;b.enemy.max_hp=5000;
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        let target=if player {&mut b.enemy} else {&mut b.player};target.ability=pressure.then(||"PRESSURE".into());
        if player {b.player_sub=sub;} else {b.enemy_sub=sub;}
        let steps=b.plan_turn(&d,&c,if player {"FOCUS_PUNCH"} else {incoming});
        let lost=steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="It lost its focus!"));
        assert_eq!(lost,sub==0);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name=="FOCUS_PUNCH")),sub!=0);
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},if pressure {3} else {4});
        assert_eq!(b.took_body_damage(player),sub==0);
        assert!(!steps.iter().any(|s|matches!(s,Step::End(_))));
    }}}}
}

/// AreAllMovesUnusable (battle_util.c:405): picking a dry move when every
/// move is dry becomes STRUGGLE (and its recoil bites).
#[test]
fn all_moves_dry_becomes_struggle() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 40, &["SCRATCH", "GROWL"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 3);
    b.player.moves.iter_mut().for_each(|(_, pp)| *pp = 0);
    let hp_before = b.player.hp;
    let mut input = InputState::new();
    for _ in 0..400 {
        input.begin_frame();
        input.press(GbButton::A);
        b.update(&d, &c, &input);
        input.release(GbButton::A);
        if b.player_last_move.as_deref() == Some("STRUGGLE") {
            break;
        }
    }
    assert_eq!(
        b.player_last_move.as_deref(),
        Some("STRUGGLE"),
        "all-dry moves fall back to STRUGGLE (phase {:?}, msg {:?})",
        b.debug_ball_phase(),
        b.message
    );
    assert!(b.player.hp < hp_before, "STRUGGLE's recoil applies");
}

#[test]
fn all_moves_dry_against_haunter_can_finish_the_saffron_gym_fight() {
    let d = dex();
    let c = chart();
    let mut lead = Mon::new(&d, "VENUSAUR", 55, &["RETURN", "CUT", "SYNTHESIS", "GIGA_DRAIN"]);
    for (_, pp) in &mut lead.moves { *pp = 0; }
    let mut b = Battle::new(&d, vec![lead], "HAUNTER", 33, 3);
    b.enemy.hp = 4;
    let mut input = InputState::new();
    for _ in 0..2000 {
        input.begin_frame();
        input.press(GbButton::A);
        b.update(&d, &c, &input);
        input.release(GbButton::A);
        if b.enemy.hp == 0 { break; }
    }
    assert_eq!(b.player_last_move.as_deref(), Some("STRUGGLE"));
    assert_eq!(b.enemy.hp, 0);
    assert!(b.player.hp > 0);
}

/// A move turned aside by an ability still costs its PP: the ROM's
/// `ppreduce` runs at the head of every move script
/// (BattleScript_EffectExplosion:379, BattleScript_SoundproofProtected:
/// 4121-4123).
#[test]
fn blocked_moves_still_cost_pp() {
    let d = dex();
    let c = chart();
    let pp_after = |move_name: &str, enemy_ability: Option<&str>| -> u8 {
        let (b, _) = ability_run(
            &d, &c, "KOFFING", &[move_name], "RATTATA", move_name, 47,
            &|b| {
                b.enemy.ability = enemy_ability.map(String::from);
                b.player.speed = 999;
                b.enemy.max_hp = 900;
                b.enemy.hp = 900;
            },
        );
        b.player.moves[0].1
    };
    // STURDY turns FISSURE aside — and it still costs a PP.
    assert_eq!(pp_after("FISSURE", None), 4, "control: the move is used");
    assert_eq!(pp_after("FISSURE", Some("STURDY")), 4, "blocked, still spent");
    // DAMP stops the explosion: same rule.
    assert_eq!(pp_after("SELF_DESTRUCT", Some("DAMP")), 4, "DAMP-blocked, still spent");
    // PRESSURE still bills the extra point on a blocked move.
    assert_eq!(
        pp_after("FISSURE", Some("PRESSURE")),
        3,
        "the move lands, PRESSURE makes it cost 2"
    );
}

#[test]
fn primary_sleep_talk_and_snore_tick_sleep_and_fail_when_waking() {
    let d = dex(); let c = chart();
    for name in ["SNORE", "SLEEP_TALK"] {
        for turns in [1, 2] {
            let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &[name, "TACKLE"])], "PIDGEY", 25, 9);
            b.player_status = StatusCondition::Sleep(turns);
            b.enemy_status = StatusCondition::Sleep(5);
            let pp = b.player.moves[0].1;
            let steps = b.plan_turn(&d, &c, name);
            assert_eq!(b.player.moves[0].1, pp - 1, "{name}/{turns}");
            assert_eq!(b.player_status, if turns == 1 { StatusCondition::None } else { StatusCondition::Sleep(1) });
            assert!(!steps.iter().any(|s| matches!(s, Step::Immobile { is_player: true, .. })));
            assert_eq!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")), turns == 1);
            assert_eq!(steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, .. })), turns == 2);
        }
    }
}

#[test]
fn primary_thaw_hit_waits_for_disable_gate() {
    let d = dex(); let c = chart(); let mut stayed_frozen = 0;
    for disabled in [false, true] {
        for seed in 0..20 {
            let mut b = Battle::new(&d, vec![Mon::new(&d, "GROWLITHE", 30, &["FLAME_WHEEL"])], "PIDGEY", 25, seed);
            b.player_status = StatusCondition::Freeze;
            b.enemy_status = StatusCondition::Sleep(5);
            if disabled { b.player_disabled = Some(("FLAME_WHEEL".into(), 2)); }
            let pp = b.player.moves[0].1;
            let steps = b.plan_turn(&d, &c, "FLAME_WHEEL");
            if disabled {
                assert_eq!(b.player.moves[0].1, pp);
                assert!(b.player_couldnt_move);
                assert!(!steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, .. })));
                if b.player_status == StatusCondition::Freeze { stayed_frozen += 1; }
            } else {
                assert_eq!(b.player_status, StatusCondition::None);
                assert_eq!(b.player.moves[0].1, pp - 1);
                assert!(steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, .. })));
            }
        }
    }
    assert!(stayed_frozen > 0, "disabled thaw-hit does not clear FREEZE unless natural thaw rolled");
}

#[test]
fn native_wild_choice_rejects_empty_slots_without_scoring_or_pp_filtering() {
    let d = dex(); let c = chart();
    for moves in [vec![("TACKLE".into(), 10)], vec![("TACKLE".into(), 0), ("SPLASH".into(), 30)],
        vec![("".into(), 0), ("SPLASH".into(), 30), ("".into(), 0), ("TACKLE".into(), 10)]] {
        let mut saw_rejection = false; let mut saw_exhausted = false;
        for seed in 0..64 {
            let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH"])], "SNORLAX", 30, seed);
            b.enemy.moves = moves.clone(); b.rng = EncounterRng::new(seed);
            b.player_last_move = Some("SPLASH".into());
            let mut expected = b.rng.clone(); let slot = loop {
                let slot = expected.next(4) as usize;
                if moves.get(slot).is_some_and(|(name, _)| !name.is_empty()) { break slot; }
                saw_rejection = true;
            };
            saw_exhausted |= moves[slot].1 == 0;
            assert_eq!(b.pick_enemy_move(&d, &c), moves[slot].0);
            assert_eq!((b.rng.state(), b.rng.calls()), (expected.state(), expected.calls()));
            assert!(b.player_used_moves.is_empty(), "wild controller never records an AI scoring history");
            assert_eq!(b.enemy.moves, moves);
        }
        assert!(saw_rejection);
        if moves.iter().any(|(name, pp)| !name.is_empty() && *pp == 0) { assert!(saw_exhausted); }
    }
}

/// SPITE (2-5 PP off the move the target last used), DREAM_EATER (sleeping
/// target only, with the absorb heal), MIND_READER/LOCK_ON (next
/// strike never misses, consumed on use).
#[test]
fn move_effect_pp_sleep_lock() {
    let d = dex();
    let c = chart();
    // SPITE: the target's last *used* move loses (Random() & 3) + 2 PP.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SPITE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.moves = vec![("TACKLE".into(), 20), ("GUST".into(), 5)];
    b.enemy_last_move = Some("TACKLE".into());
    b.player.speed = 200; b.enemy.speed = 1; // consume prior LastMove before target sleeping MoveEnd invalidates it
    let steps = b.plan_turn(&d, &c, "SPITE");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The foe's last move was PP-reduced!")),
        "spite landed"
    );
    assert!(
        (15..=18).contains(&b.enemy.moves[0].1),
        "the used move lost 2-5 pp, got {} left",
        b.enemy.moves[0].1
    );
    assert_eq!(b.enemy.moves[1].1, 5, "the other slot is untouched");
    // DREAM_EATER: sleeping target gets drained; awake is unaffected.
    let party = vec![Mon::new(&d, "GASTLY", 30, &["DREAM_EATER"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 7);
    b.enemy.hp = 300;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.hp = (b.player.max_hp / 2).max(1); // not full: heal must show
    let before = b.player.hp;
    let steps = b.plan_turn(&d, &c, "DREAM_EATER");
    let dmg = steps.iter().find_map(|st| match st {
        Step::Attack { move_name, damage, .. } if move_name == "DREAM_EATER" => Some(*damage as u32),
        _ => None,
    }).unwrap_or(0);
    assert!(dmg > 0, "dream eater hits a sleeping target");
    assert_eq!(b.player.hp as u32 - before as u32, (dmg / 2).max(1), "dream eater drains half");
    // Awake target: "wasn't affected".
    let party = vec![Mon::new(&d, "GASTLY", 30, &["DREAM_EATER"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 7);
    b.enemy.hp = 300;
    b.enemy.max_hp = 500;
    let steps = b.plan_turn(&d, &c, "DREAM_EATER");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "It wasn't affected!")), "awake resists");
    // LOCK_ON: 100 seeds — the locked strike always hits vs +6 evasion;
    // the plain same-seed strike misses often enough to matter.
    let mut locked_hits = 0usize;
    let mut plain_misses = 0usize;
    for seed in 0..100u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIND_READER", "TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.plan_turn(&d, &c, "MIND_READER");
        // Cmd_setalwayshitflag arms two turns of clock; the setting turn's
        // own end-turn pass ticks it down to 1 (battle_util.c:1017-1021).
        assert_eq!(b.player_lock_enemy, 1, "armed at 2, one tick spent");
        b.enemy_stages.evasion = 6;
        let steps = b.plan_turn(&d, &c, "TACKLE");
        if steps.iter().any(|st| matches!(st, Step::Attack { move_name, missed, .. } if move_name == "TACKLE" && !*missed)) {
            locked_hits += 1;
        }
        assert_eq!(b.player_lock_enemy, 0, "ENDTURN_LOCK_ON runs the mark out");
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.enemy_stages.evasion = 6;
        let steps = b.plan_turn(&d, &c, "TACKLE");
        if steps.iter().any(|st| matches!(st, Step::Attack { move_name, missed, .. } if move_name == "TACKLE" && *missed)) {
            plain_misses += 1;
        }
    }
    assert_eq!(locked_hits, 100, "locked strike always hits");
    assert!(plain_misses > 0, "evasion actually hurts ({plain_misses}/100)");
}

/// DISABLE (the target's *last used* move is unusable 2-5 turns) and
/// ENCORE (the target repeats its last used move 3-6 turns).
#[test]
fn disable_and_encore() {
    let d = dex();
    let c = chart();
    // DISABLE cancels the already selected move; on the next selection
    // its sole move is unusable, so it uses STRUGGLE. `gLastMoves[target]`
    // is what the command reads, so
    // the foe has to have moved for the lock to land at all.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["DISABLE", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.enemy.moves = vec![("GROWL".into(), 30)];
    b.enemy_last_move = Some("GROWL".into());
    let steps = b.plan_turn(&d, &c, "DISABLE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "The foe's move was disabled!")), "disabled set");
    assert!(b.enemy_disabled.is_some(), "lock stored");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "It was disabled!")), "the already selected move is cancelled");
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:false,move_name,..} if move_name=="STRUGGLE")), "sole disabled move selects STRUGGLE");
    assert_eq!(b.enemy.moves[0].1, 30, "pp not spent on the locked use");
    // ENCORE: the enemy's only move is forced; player's TACKLE gets
    // replaced by the encored move for the locked side.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ENCORE", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.enemy.moves = vec![("GROWL".into(), 30)];
    b.enemy_last_move = Some("GROWL".into());
    let steps = b.plan_turn(&d, &c, "ENCORE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "The foe got an ENCORE!")), "encore set");
    assert!(b.enemy_encore.is_some(), "encore stored");
    b.plan_turn(&d, &c, "TACKLE");
    // One GROWL each turn: the encore turn plus the first turn.
    assert_eq!(b.player_stages.attack, -2, "encored enemy keeps using GROWL");
    // Encore turns tick down and expire.
    let (_, t0) = b.enemy_encore.as_ref().unwrap();
    let t0 = *t0;
    b.plan_turn(&d, &c, "TACKLE");
    let (_, t1) = b.enemy_encore.as_ref().unwrap();
    assert_eq!(*t1, t0.saturating_sub(1), "ticked");
}

/// DISABLE / ENCORE / SPITE read the move the target actually used — the
/// ROM's `gLastMoves[gBattlerTarget]` (recorded at
/// src/battle_script_commands.c:4253, read by `Cmd_disablelastusedattack`
/// :7617-7640, `Cmd_trysetencore` :7642-7677 and `Cmd_tryspiteppreduce`
/// :7943-7982) — not the last slot of its moveset.
#[test]
fn disable_encore_and_spite_read_the_used_move() {
    let d = dex();
    let c = chart();
    let scene = |opener: &str| -> Battle {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &[opener, "TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.player.speed = 200;
        b.enemy.moves = vec![
            ("GROWL".to_string(), 30u8),
            ("TACKLE".to_string(), 30),
            ("SAND_ATTACK".to_string(), 30),
            ("QUICK_ATTACK".to_string(), 30),
        ];
        // GROWL is slot 0; QUICK_ATTACK (slot 3) is what the old
        // `.last()` read used to lock.
        b.enemy_last_move = Some("GROWL".into());
        // Keeps the foe's own turn out of the books.
        b.enemy_status = StatusCondition::Sleep(8);
        b
    };
    // DISABLE locks the used move.
    let mut b = scene("DISABLE");
    b.plan_turn(&d, &c, "DISABLE");
    match b.enemy_disabled.as_ref() {
        Some((name, turns)) => {
            assert_eq!(name, "GROWL", "the used move is the one disabled");
            // `disableTimer = (Random() & 3) + 2` (:7635), one turn of
            // which the same turn's ENDTURN_DISABLE already ticked off.
            assert!((1..=4).contains(turns), "disable timer 2-5, got {turns}");
        }
        None => panic!("disable never landed"),
    }
    // ENCORE forces the used move, and the foe repeats it.
    let mut b = scene("ENCORE");
    b.plan_turn(&d, &c, "ENCORE");
    match b.enemy_encore.as_ref() {
        Some((name, turns)) => {
            assert_eq!(name, "GROWL", "the used move is the one encored");
            // `encoreTimer = (Random() & 3) + 3` (:7668), ticked once.
            assert!((2..=5).contains(turns), "encore timer 3-6, got {turns}");
        }
        None => panic!("encore never landed"),
    }
    b.enemy_status = StatusCondition::None;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "GROWL")),
        "an encored foe repeats the move it used"
    );
    // SPITE takes `(Random() & 3) + 2` PP off the used move and leaves the
    // last slot alone; a last move with 1 PP left refuses the whole move.
    let mut b = scene("SPITE");
    b.plan_turn(&d, &c, "SPITE");
    assert!(
        (25..=28).contains(&b.enemy.moves[0].1),
        "GROWL lost 2-5 PP, got {} left",
        b.enemy.moves[0].1
    );
    assert_eq!(b.enemy.moves[3].1, 30, "the last slot keeps its PP");
    let mut b = scene("SPITE");
    b.enemy.moves[0].1 = 1;
    let steps = b.plan_turn(&d, &c, "SPITE");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")),
        "a last move with 1 PP left refuses SPITE"
    );
    assert_eq!(b.enemy.moves[0].1, 1, "…and takes nothing");
    // No last move at all (the target never moved since it came in):
    // `gLastMoves == MOVE_NONE` fails all three.
    for opener in ["DISABLE", "ENCORE", "SPITE"] {
        let mut b = scene(opener);
        b.enemy_last_move = None;
        let steps = b.plan_turn(&d, &c, opener);
        assert!(
            steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")),
            "{opener} fails against a target that never moved"
        );
    }
}

/// TORMENT: the target cannot repeat its previous move; TELEPORT fails
/// in trainer battles.
#[test]
fn torment_blocks_repeat() {
    let d = dex();
    let c = chart();
    // Enemy uses GROWL (recorded), player torments it: with no other
    // move available the next selection is STRUGGLE.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TORMENT", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.enemy.moves = vec![("GROWL".into(), 30)]; // AI picks the only move
    // Turn 1: the enemy GROWLs (recorded as its last move) while the
    // player torments it; turn 2 cannot select GROWL.
    b.plan_turn(&d, &c, "TORMENT");
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:false,move_name,..} if move_name=="STRUGGLE")), "TORMENT leaves no usable moves");
    assert_eq!(b.player_stages.attack, -1, "only the first growl landed");
    assert_eq!(b.enemy.moves[0].1,29,"STRUGGLE does not spend GROWL PP");
    let steps=b.plan_turn(&d,&c,"TACKLE");
    assert!(steps.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:false,move_name,..} if move_name=="GROWL")), "GROWL is usable after STRUGGLE");
    assert_eq!(b.player_stages.attack,-2);
    // TELEPORT in a trainer battle fails.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TELEPORT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    let steps = b.plan_turn(&d, &c, "TELEPORT");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "trainer teleport fails");
    assert!(!steps.iter().any(|st| matches!(st, Step::End(BattleOutcome::Ran | BattleOutcome::PlayerTeleported))), "no run or teleport from trainer battle");
}

#[test]
fn enemy_semi_invulnerable_prepares_locks_releases_and_pays_pp_once() {
    let d = dex(); let c = chart();
    for name in ["FLY", "DIG", "DIVE", "BOUNCE"] {
        for enemy_fast in [false, true] {
            let party = vec![Mon::new(&d, "RATTATA", 30, &["TACKLE", "SWIFT"])];
            let mut b = Battle::new(&d, party, "MEOWTH", 30, 7);
            b.player.hp = 5000; b.player.max_hp = 5000;
            b.enemy.hp = 5000; b.enemy.max_hp = 5000;
            b.enemy.moves = vec![(name.into(), 1)];
            b.enemy_stages.accuracy = 6; b.player_stages.accuracy = 6;
            b.enemy.speed = if enemy_fast { 250 } else { 1 };
            b.player.speed = if enemy_fast { 1 } else { 250 };
            let first = b.plan_turn(&d, &c, "TACKLE");
            assert!(first.iter().any(|s| matches!(s, Step::Attack {
                attacker_is_player: false, move_name, damage: 0, .. } if move_name == name)));
            assert_eq!(b.enemy.moves[0].1, 0);
            assert_eq!(semi_target_move(&b, true), Some(name));
            assert_eq!(first.iter().any(|s| matches!(s, Step::Attack {
                attacker_is_player: true, damage, .. } if *damage > 0)), !enemy_fast);
            // AI must retain the locked move despite exhausted PP and an
            // available alternative, without consuming a selection draw.
            b.enemy.moves.push(("SCRATCH".into(), 35));
            let rng = b.rng.state();
            assert_eq!(b.pick_enemy_move(&d, &c), name);
            assert_eq!(b.rng.state(), rng);
            let second = b.plan_turn(&d, &c, "SWIFT");
            assert!(second.iter().any(|s| matches!(s, Step::Attack {
                attacker_is_player: false, move_name, damage, .. }
                if move_name == name && *damage > 0)), "{name}/{enemy_fast}");
            assert_eq!(second.iter().any(|s| matches!(s, Step::Attack {
                attacker_is_player: true, damage, .. } if *damage > 0)), enemy_fast);
            assert!(semi_target_move(&b, true).is_none());
            assert_eq!(b.enemy.moves[0].1, 0); assert_eq!(b.enemy.moves[1].1, 35);
        }
        let party = vec![Mon::new(&d, "RATTATA", 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "MEOWTH", 30, 7);
        b.enemy_chargeup = Some(name.into());
        b.cancel_multi_turn(false);
        assert!(semi_target_move(&b, true).is_none());
        b.enemy_chargeup = Some(name.into());
        b.switch_in_clear(false, false);
        assert!(semi_target_move(&b, true).is_none());
    }
}

#[test]
fn solar_beam_both_sides_charge_without_sun_and_pay_pp_once() {
    let d=dex();let c=chart();
    for player in [true,false] {for weather in [0,1,2,3,4] {for suppress in [false,true] {
        let party=vec![Mon::new(&d,"VENUSAUR",30,&[if player {"SOLAR_BEAM"} else {"SPLASH"}])];
        let mut b=Battle::new(&d,party,"MEOWTH",30,11);
        b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.ability=None;b.enemy.ability=None;
        if suppress {if player {b.player.ability=Some("CLOUD_NINE".into());} else {b.enemy.ability=Some("AIR_LOCK".into());}}
        b.weather=weather;b.weather_turns=5;b.weather_permanent=true;
        b.player.moves=vec![(if player {"SOLAR_BEAM"} else {"SPLASH"}.into(),1),("TACKLE".into(),35)];
        b.enemy.moves=vec![(if player {"SPLASH"} else {"SOLAR_BEAM"}.into(),1)];
        let pick=if player {"SOLAR_BEAM"} else {"SPLASH"};
        let first=b.plan_turn(&d,&c,pick);
        let instant=weather==2 && !suppress;
        assert_eq!(first.iter().any(|s|matches!(s,Step::Attack {attacker_is_player,move_name,damage,..}
            if *attacker_is_player==player && move_name=="SOLAR_BEAM" && *damage>0)),instant);
        assert!(!invuln_active_for(&b));assert!(semi_target_move(&b,!player).is_none());
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},0);
        if !instant {
            assert_eq!(if player {b.player_chargeup.as_deref()} else {b.enemy_chargeup.as_deref()},Some("SOLAR_BEAM"));
            if !player {b.enemy.moves.push(("TACKLE".into(),35));}
            // Sun appearing after preparation must still release the saved action.
            b.weather=2;
            let second=b.plan_turn(&d,&c,if player {"TACKLE"} else {"SPLASH"});
            assert!(second.iter().any(|s|matches!(s,Step::Attack {attacker_is_player,move_name,damage,..}
                if *attacker_is_player==player && move_name=="SOLAR_BEAM" && *damage>0)));
            assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},0);
            assert_eq!(if player {b.player.moves[1].1} else {b.enemy.moves[1].1},35);
        }
        assert!(if player {b.player_chargeup.is_none()} else {b.enemy_chargeup.is_none()});
    }}}
}

/// IMPRISON: moves the imprisoner knows are barred to the foe; the
/// barrier ends when the user switches out.
#[test]
fn imprison_bars_shared_moves() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["IMPRISON", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("TACKLE".into(), 35), ("GUST".into(), 20)];
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "IMPRISON");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "SNORLAX sealed the\nopponent's move(s)!")), "imprison set");
    // Turn 2: the foe's shared TACKLE is barred (the AI rerolls GUST),
    // so the foe still acts but our TACKLE lands on it.
    let hp_after_t1 = b.player.hp;
    b.plan_turn(&d, &c, "TACKLE");
    assert!(b.enemy.hp < 500, "our tackle lands");
    assert!(b.player.hp <= hp_after_t1, "unshared gust still hits back");
}

#[test]
fn imprison_checks_all_four_moves_and_charges_pressure_before_the_overlap_test() {
    let (d, c) = (dex(), chart());
    for shared in [false, true] {
        for armed in [false, true] {
            let party = vec![Mon::new(&d, "SNORLAX", 30, &["IMPRISON", "NONE", "GROWL", "TACKLE"])];
            let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
            b.player_imprison = armed;
            b.enemy.ability = Some("PRESSURE".into());
            b.enemy_status = StatusCondition::Sleep(3);
            b.enemy.moves = vec![("SPLASH".into(), 20), ("NONE".into(), 0),
                ("GUST".into(), 10), (if shared { "TACKLE" } else { "PECK" }.into(), 0)];
            b.player.moves[0].1 = 4;
            let steps = b.plan_turn(&d, &c, "IMPRISON");
            let success = shared && !armed;
            assert_eq!(b.player_imprison, armed || success);
            assert_eq!(b.player.moves[0].1, if armed { 3 } else { 2 });
            assert_eq!(steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name=="IMPRISON")), success);
        }
    }
}

/// M1057: the other arm of the same rule — a **foe's** IMPRISON bars only
/// the moves *that foe* knows (`GetImprisonedMovesCount` walks the
/// imprisonee's list against every opposing imprisonee; the ROM's own
/// "Imprison fails if the user doesn't share any moves with any of the
/// foes", battle_script_commands.c:9056).  The player-side arm used to read
/// the player's own move list — the very list the move name comes from —
/// so a foe's IMPRISON barred everything and the fight could not be won
/// (Cinnabar's BURGLAR QUINN: NINETALES L36 opens with IMPRISON, its
/// initial moveset's own row, and CHARIZARD's every move printed "It was
/// imprisoned!" until the party was ground down).
#[test]
fn a_foes_imprison_bars_only_what_the_foe_knows() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE", "GUST"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("GUST".into(), 20)];
    b.enemy_imprison = true;
    // Our GUST is one of the imprisoner's moves: barred.
    let steps = b.plan_turn(&d, &c, "GUST");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "It was imprisoned!")),
        "the shared GUST is barred"
    );
    // Our TACKLE is not: it lands.
    let mut b2 = Battle::new(&d, party, "PIDGEY", 22, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy.moves = vec![("GUST".into(), 20)];
    b2.enemy_imprison = true;
    b2.player.speed = 200;
    let steps = b2.plan_turn(&d, &c, "TACKLE");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "It was imprisoned!")),
        "TACKLE is not one of the imprisoner's moves"
    );
    assert!(b2.enemy.hp < 500, "…so it lands");
}

/// The ROM's second ENCORE exit (battle_util.c:1006-1013): a run-out move
/// clears the lock *with the line*, not silently.
#[test]
fn an_encore_that_runs_out_of_pp_announces_itself() {
    let mut b = test_battle(14);
    b.player.moves = vec![("TACKLE".into(), 0)];
    b.player_encore = Some(("TACKLE".into(), 3));
    let mut steps = Vec::new();
    b.ent_encore(true, &mut steps);
    assert!(b.player_encore.is_none(), "the lock clears");
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.ends_with("'s ENCORE ended!"))),
        "and says so"
    );
}
