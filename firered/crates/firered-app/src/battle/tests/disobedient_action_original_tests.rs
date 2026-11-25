//! Expected rows come from unchanged original C, not a second Rust action model.
//! The matrix starts at a controlled completed inner-canceller boundary; the
//! independent eager/live courses below exercise the real first canceller too.
use super::*;
const ORIGINAL: &str = include_str!("../../../../../../assets/recreation-battle-pp/drafts/disobedient-action-next-001/actual-original-004/plain-run-1.stdout");
const CONFUSION_PREFIX: &str = include_str!("../../../../../../assets/recreation-battle-pp/drafts/disobedient-action-next-001/actual-confusion-prefix-002/plain-run-1.stdout");
const MINIMIZE: &str = include_str!("../../../../../../assets/recreation-battle-pp/drafts/disobedient-action-next-001/actual-minimize-001/plain-run-1.stdout");

fn board(called: &str, selected: usize, pressure: bool, seed: u32) -> Battle {
    let d = Pokedex::shared();
    let mut mon = Mon::new(d, "SMEARGLE", 50, &["SPLASH", called, "SPLASH"]);
    mon.ot_id = 8;
    mon.ot_name = "LEAF".into();
    mon.modern_fateful_encounter = true;
    mon.ability = None;
    for (_, pp) in &mut mon.moves { *pp = 7; }
    let mut b = Battle::new(d, vec![mon], "SMEARGLE", 50, seed);
    b.enemy.ability = pressure.then(|| "PRESSURE".into());
    b.enemy.moves = vec![("SPLASH".into(), 7)];
    b.player.hp = 20000; b.player.max_hp = 20000;
    b.enemy.hp = 20000; b.enemy.max_hp = 20000;
    b.party[0] = b.player.clone();
    b.obedience.identity = Some((7, "RED".into()));
    b.move_cursor = selected;
    b.rng = EncounterRng::from_native_state(seed);
    b
}
fn act(b: &mut Battle, live: bool) -> Vec<Step> {
    act_observe(b, live, |_| {})
}
fn act_observe(b: &mut Battle, live: bool, mut observe: impl FnMut(&Battle)) -> Vec<Step> {
    let d = Pokedex::shared(); let c = TypeChart::load();
    if !live {
        let mut steps = Vec::new();
        strike_inner(b, d, &c, &mut steps, true, "SPLASH".into(), false);
        observe(b);
        return steps;
    }
    b.script = vec![Step::ExecuteSingleAction { player: true, move_name: "SPLASH".into(), rebound: false, selection: None }];
    b.script_pos = 0; b.phase = BattlePhase::Resolving { t: 0 }; b.apply_step_text();
    for _ in 0..16000 {
        observe(b);
        if matches!(b.phase, BattlePhase::Menu) { return b.script.clone(); }
        b.update(d, &c, &InputState::new());
    }
    panic!("real disobedient action did not retire");
}
fn id(d: &Pokedex, name: &str) -> u32 { d.all_moves().position(|m| m.name == name).unwrap() as u32 }

#[test]
fn disobedient_original_15172_rows_preserve_rng_slots_jump0_markers_and_pp() {
    use firered_data::obedience::{decide, Check, Decision};
    let d = Pokedex::shared(); let c = TypeChart::load();
    let mut b = board("WISH", 0, false, 23);
    let mut rows = 0; let mut random_rows = 0; let mut changed_names = 0;
    for line in [ORIGINAL, CONFUSION_PREFIX, MINIMIZE].into_iter().flat_map(|trace| trace.lines().skip(1)) {
        let n: Vec<u32> = line.split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!(n.len(), 42); rows += 1;
        let name = d.move_by_id(n[1]).unwrap().name.clone();
        b.player = Mon::new(d, "SMEARGLE", 50, &["SPLASH", &name, "SPLASH"]);
        b.player.ability = None;
        for (_, pp) in &mut b.player.moves { *pp = 7; }
        b.player.moves[n[3] as usize].1 = if n[7] == 0 { 7 } else { 0 };
        b.enemy = Mon::new(d, "SMEARGLE", 50, &[&name]);
        b.enemy.ability = (n[4] != 0).then(|| "PRESSURE".into());
        b.party = vec![b.player.clone()];
        b.player_disabled = None; b.player_tormented = false; b.player_taunted = 0;
        b.enemy_imprison = false; b.player_encore = None; b.player_choiced = None;
        b.player_last_move = None; b.player_last_printed_move = None;
        b.player_wish = 0; b.player_ingrain = false; b.player_perish = 0; b.enemy_perish = 0;
        b.player_minimized = false; b.player_stages = StatStages::default();
        b.player_status = StatusCondition::None; b.enemy_status = StatusCondition::None;
        b.player_transformed = n[6] == 1; b.move_cursor = n[3] as usize;
        if n[6] == 2 { for (name, _) in &mut b.party[0].moves { *name = "MIMIC".into(); } }
        let mask = n[2];
        if mask & 1 != 0 { b.player_disabled = Some((name.clone(), 2)); }
        if mask & 2 != 0 { b.player_tormented = true; b.player_last_move = Some(name.clone()); }
        if mask & 4 != 0 { b.player_taunted = 2; }
        if mask & 8 != 0 { b.enemy_imprison = true; }
        if mask & 16 != 0 { b.player_encore = Some(("SPLASH".into(), 2)); }
        if mask & 32 != 0 { b.player.held_item = Some("CHOICE_BAND".into()); b.player_choiced = Some("SPLASH".into()); }
        if mask & 64 != 0 { b.player.held_item = Some("CHOICE_BAND".into()); b.player_choiced = None; }
        b.rng = EncounterRng::from_native_state(n[5]);
        let mut ctx = native_action::ActionContext::selected(&b, true, "SPLASH".into(), false);
        let forbidden = native_action::disobedience_mask(&b, d, &ctx);
        assert_eq!(u32::from(forbidden), n[8], "full native limitations row{}", n[0]);
        // C's explicit inner leaf completes its tracker and the first outer
        // ability query returns NONE at self-target. This is not a sleep oracle.
        b.native_last_used_ability = 0; ctx.last_used_ability = 0;
        let decision = if ctx.current_has_no_pp(&b) { None } else {
            Some(decide(Check { level: 50, limit: Some(10), move_name: "SPLASH", forbidden, asleep: false, can_nap: true }, |bound| b.rng.next(bound)))
        };
        let random = matches!(decision, Some(Decision::RandomMove(_)));
        assert_eq!(u32::from(random), n[9], "native return2 selection row{}", n[0]);
        if let Some(Decision::RandomMove(slot)) = decision {
            random_rows += 1;
            ctx.disobedient_called(&mut b, d, slot);
            assert_eq!(id(d, &ctx.current), n[10]);
            assert_eq!(id(d, ctx.native_chosen.as_deref().unwrap()), n[11]);
            assert_eq!(id(d, ctx.called.as_deref().unwrap()), n[12]);
            assert_eq!(ctx.current_slot.unwrap() as u32, n[13]);
            assert_eq!(ctx.native_chosen_slot.unwrap() as u32, n[14]);
            assert_eq!(ctx.target as u32, n[15]);
            assert_eq!(ctx.marker, n[16]);
            assert_eq!(ctx.chosen, "SPLASH"); assert_eq!(ctx.chosen_slot, Some(n[3] as usize));
            assert!(ctx.obeyed && ctx.canceller == native_action::Canceller::Complete);
            if ctx.called.as_deref() != Some("SPLASH") { changed_names += 1; }
        }
        // Includes all nonrandom outcomes: no Rust damage/nap-script RNG is
        // advanced past the C's first attackcanceler boundary.
        assert_eq!(b.rng.state(), n[17], "first canceller RNG row{}", n[0]);
        assert_eq!(b.rng.calls() as u32, n[18]);
        if random {
            ctx.activate_called(); ctx.call_pending = false;
            assert_eq!(id(d, &ctx.current), n[19]);
            assert_eq!(id(d, ctx.native_chosen.as_deref().unwrap()), n[20]);
            assert_eq!(ctx.current_slot.unwrap() as u32, n[21]);
            assert_eq!(ctx.native_chosen_slot.unwrap() as u32, n[22]);
            assert_eq!(ctx.target as u32, n[23]);
            let current = ctx.current.clone(); let mut steps = Vec::new();
            if current == "TACKLE" {
                // C ends before accuracy/damage. Compare the real completed-
                // tracker outer canceller and PP command at that same boundary.
                let mv = d.move_(&current).unwrap();
                let blocked = native_action::called_cancel(&mut b, &mut ctx, mv, &mut steps);
                assert_eq!(u32::from(blocked), n[30]);
                if !blocked { steps.extend(ctx.attack_string(&b)); ctx.pp(&mut b, mv, false); }
            } else {
                dispatch_effect(&mut b, d, &c, &mut steps, true, current, false, None, &mut ctx);
            }
            assert_eq!(ctx.marker, n[24], "jump0 called script marker row{}", n[0]);
            assert_eq!(b.rng.state(), n[25]); assert_eq!(b.rng.calls() as u32, n[26]);
            assert_eq!(b.player.moves.iter().map(|(_, p)| u32::from(*p)).collect::<Vec<_>>(), vec![n[27], n[28], n[29]]);
            assert_eq!(u32::from(b.native_last_used_ability), n[36]);
            assert_eq!(u32::from(b.player_wish), n[37]);
            assert_eq!(u32::from(b.player_ingrain), n[38]);
            assert_eq!(u32::from(b.player_perish != 0), n[39]);
            assert_eq!(u32::from(b.enemy_perish != 0), n[40]);
            assert_eq!(u32::from(b.player_minimized), n[41]);
            assert_eq!((n[31], n[32], n[33], n[34]), (1, 2, 1, 2), "original first+called outer gates and only one inner pass");
            assert_eq!(n[35] == 0, n[6] != 0, "original temporary-slot controller write suppression");
        } else { assert_eq!(u32::from(ctx.current_has_no_pp(&b)), n[30]); }
    }
    assert_eq!((rows, random_rows, changed_names), (15172, 2208, 152));
}

#[test]
fn disobedient_actual_eager_live_status_and_damage_use_random_slot_and_target() {
    for called in ["WISH", "INGRAIN", "PERISH_SONG", "TACKLE"] { for selected in [0, 2] { for live in [false, true] { for pressure in [false, true] {
        let mut b = board(called, selected, pressure, 23);
        let hp = b.enemy.hp; let mut saw_obeys = false;
        let steps = act_observe(&mut b, live, |b| {
            if !live {saw_obeys = b.current_move_obeyed;}
            else if let Some(Step::FinishChosenAction(ctx)) = b.script.get(b.script_pos) {
                assert!(ctx.obeyed && ctx.marker & native_action::OBEYS != 0,
                    "native return2 OBEYS is not linguistic obedience");
                assert!(b.current_move_obeyed, "the real move still owns OBEYS before ActionFinished");
                assert_eq!(ctx.current, called); assert_eq!(ctx.native_chosen.as_deref(), Some(called));
                saw_obeys = true;
            }
        });
        assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, z) if z == "orders!")));
        let cost = 1 + u8::from(pressure && matches!(called, "PERISH_SONG" | "TACKLE"));
        assert_eq!(b.player.moves.iter().map(|(_, p)| *p).collect::<Vec<_>>(), [7, 7 - cost, 7]);
        assert_eq!(b.party[0].moves, b.player.moves);
        assert_eq!(b.player_last_move.as_deref(), Some(called));
        assert_eq!(b.player_last_printed_move.as_deref(), Some(called));
        assert!(saw_obeys, "observe actual OBEYS at MoveEnd, not after its ActionFinished cleanup");
        assert_eq!(b.current_move_obeyed, !live, "only the real selected ActionFinished clears OBEYS");
        match called {
            "WISH" => assert_eq!(b.player_wish, 2),
            "INGRAIN" => assert!(b.player_ingrain),
            "PERISH_SONG" => assert_eq!((b.player_perish, b.enemy_perish), (4, 4)),
            _ => { assert!(b.enemy.hp < hp); assert!(steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, move_name, .. } if move_name == called))); }
        }
    }}}}
}

#[test]
fn disobedient_live_ignored_orders_precedes_jump0_and_choice_move_end() {
    let d = Pokedex::shared(); let c = TypeChart::load();
    let mut b = board("INGRAIN", 2, false, 23);
    b.player.held_item = Some("CHOICE_BAND".into()); b.party[0].held_item = b.player.held_item.clone();
    b.script = vec![Step::ExecuteSingleAction { player: true, move_name: "SPLASH".into(), rebound: false, selection: None }];
    b.script_pos = 0; b.phase = BattlePhase::Resolving { t: 0 }; b.apply_step_text();
    let mut saw_ignored = false; let mut saw_resume = false; let mut saw_finish = false;
    for _ in 0..16000 {
        saw_ignored |= b.message.iter().any(|line| line == "orders!");
        if let Some(Step::ResumeCalledAction(ctx)) = b.script.get(b.script_pos) {
            assert!(saw_ignored, "original waitmessage precedes jumptocalledmove0");
            assert_eq!((ctx.current.as_str(), ctx.native_chosen.as_deref(), ctx.called.as_deref()), ("SPLASH", Some("SPLASH"), Some("INGRAIN")));
            assert_eq!((ctx.chosen_slot, ctx.current_slot, ctx.native_chosen_slot), (Some(2), Some(1), Some(1)));
            assert_eq!(ctx.target, 0); assert!(ctx.obeyed);
            assert_eq!(ctx.marker & (native_action::OBEYS | native_action::DISOBEDIENT_MOVE), native_action::OBEYS | native_action::DISOBEDIENT_MOVE);
            assert!(!b.player_ingrain); assert_eq!(b.player.moves[1].1, 7); assert!(b.player_choiced.is_none()); saw_resume = true;
        }
        if let Some(Step::FinishChosenAction(ctx)) = b.script.get(b.script_pos) {
            assert!(saw_resume); assert_eq!(ctx.native_chosen.as_deref(), Some("INGRAIN"));
            assert!(b.player_ingrain);
            // First entry precedes Choice. The same step remains pending
            // while its later MoveEnd controllers return.
            if !saw_finish { assert!(b.player_choiced.is_none()); }
            saw_finish = true;
        }
        if matches!(b.phase, BattlePhase::Menu) { break; }
        b.update(d, &c, &InputState::new());
    }
    assert!(saw_ignored && saw_resume && saw_finish);
    assert_eq!(b.player_choiced.as_deref(), Some("INGRAIN"));
    assert_eq!(b.player_last_move.as_deref(), Some("INGRAIN"));
}

#[test]
fn disobedient_duplicate_name_is_a_different_native_slot_and_existing_choice_is_retained() {
    for live in [false, true] { for locked in [false, true] {
        // Original C seed1 selects slot2 SPLASH with selected slot0 barred.
        let mut b = board("WISH", 0, false, 1);
        // Native MOVE_NONE is barred even if its otherwise-unused PP byte is
        // nonzero. A present portable NONE placeholder is not a legal move.
        b.player.moves.push(("NONE".into(), 7)); b.party[0].moves = b.player.moves.clone();
        let ctx = native_action::ActionContext::selected(&b, true, "SPLASH".into(), false);
        assert_eq!(native_action::disobedience_mask(&b, Pokedex::shared(), &ctx), 9);
        b.player.held_item = Some("CHOICE_BAND".into()); b.party[0].held_item = b.player.held_item.clone();
        b.player_choiced = locked.then(|| "SPLASH".into());
        let _ = act(&mut b, live);
        assert_eq!(b.player.moves.iter().map(|(_, p)| *p).collect::<Vec<_>>(), [7, 7, 6, 7]);
        assert_eq!(b.player_choiced.as_deref(), Some("SPLASH")); assert_eq!(b.player_wish, 0);
        assert_eq!(b.player_last_move.as_deref(), Some("SPLASH"));
    }}
}

#[test]
fn disobedient_temporary_slots_update_only_live_pp_and_selected_zero_pp_stops_before_rng() {
    for live in [false, true] { for transformed in [false, true] {
        let mut b = board("WISH", 0, false, 23);
        if transformed { b.player_transformed = true; }
        else { b.party[0].moves[1].0 = "MIMIC".into(); }
        let saved = b.party[0].clone(); let _ = act(&mut b, live);
        assert_eq!(b.party[0], saved); assert_eq!(b.player.moves[1].1, 6); assert_eq!(b.player_wish, 2);
        let mut b = board("WISH", 0, false, 23); b.player.moves[0].1 = 0; b.party[0].moves = b.player.moves.clone();
        let pp = b.player.moves.clone(); let steps = act(&mut b, live);
        assert_eq!(b.player.moves, pp); assert_eq!(b.rng.calls(), 0); assert_eq!(b.player_wish, 0);
        assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("no PP left"))));
        assert!(!steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, z) if z == "orders!")));
    }}
}

#[test]
fn disobedient_called_runs_new_outer_protect_and_snatch_without_second_inner_gate() {
    for live in [false, true] {
        let mut b = board("TACKLE", 0, false, 23); b.enemy_protect = true;
        let hp = b.enemy.hp; let steps = act(&mut b, live);
        assert_eq!(b.enemy.hp, hp); assert_eq!(b.player.moves[1].1, 6);
        assert!(!steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, move_name, .. } if move_name == "TACKLE")));
        let mut b = board("INGRAIN", 0, false, 23); b.enemy_snatch = true;
        let _ = act(&mut b, live); assert!(!b.player_ingrain); assert!(b.enemy_ingrain);
        assert_eq!(b.player.moves[0].1, 7); assert_eq!(b.player.moves[1].1, 6);
        let mut b = board("HYPER_VOICE", 0, false, 23); b.enemy.ability = Some("SOUNDPROOF".into());
        let hp = b.enemy.hp; let steps = act(&mut b, live);
        assert_eq!(b.enemy.hp, hp); assert_eq!(b.player.moves[1].1, 6);
        assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(t, _) if t.contains("SOUNDPROOF"))));
        assert!(!steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, move_name, .. } if move_name == "HYPER_VOICE")));
        // Prefix C replay: Random(seed42) returns odd51849, so confusion
        // continues; remaining actual IsMonDisobedient starts at3397992021,
        // picks Wish in3draws. A duplicate inner pass would decrement3→1.
        let mut b = board("WISH", 0, false, 42); b.player_confusion = 3; b.player_status = StatusCondition::Sleep(1);
        if !live {
            let _ = act(&mut b, false);
            assert_eq!(b.rng.calls(), 4); assert_eq!(b.rng.state(), 1052882606);
        } else {
            let d = Pokedex::shared(); let c = TypeChart::load();
            b.script = vec![Step::ExecuteSingleAction { player: true, move_name: "SPLASH".into(), rebound: false, selection: None }];
            b.script_pos = 0; b.phase = BattlePhase::Resolving { t: 0 }; b.apply_step_text();
            let mut saw_prefix = false; let mut retired = false;
            for _ in 0..16000 {
                if let Some(Step::ResumeCalledAction(ctx)) = b.script.get(b.script_pos) {
                    assert_eq!(ctx.called.as_deref(), Some("WISH"));
                    assert_eq!(ctx.current, "SPLASH"); assert_eq!(b.player_wish, 0);
                    assert_eq!(b.player_confusion, 2); assert_eq!(b.player_status, StatusCondition::None);
                    // This is exactly the C boundary, before the Wish animation
                    // legitimately consumes the shared native Random stream.
                    assert_eq!(b.rng.calls(), 4); assert_eq!(b.rng.state(), 1052882606);
                    saw_prefix = true;
                }
                if matches!(b.phase, BattlePhase::Menu) { retired = true; break; }
                b.update(d, &c, &InputState::new());
            }
            assert!(saw_prefix && retired);
        }
        assert_eq!(b.player_confusion, 2); assert_eq!(b.player_wish, 2);
        assert_eq!(b.player_status, StatusCondition::None);
        assert_eq!(b.player.moves[0].1, 7); assert_eq!(b.player.moves[1].1, 6);
    }
}

#[test]
fn disobedient_other_return2_self_hit_keeps_native_obeys_without_spending_selected_pp() {
    for live in [false, true] {
        // Original full attackcanceler seed16 returns2 to self-hit, sets
        // OBEYS|UNABLE, and has not run attackstring/ppreduce/jump0.
        let mut b = board("WISH", 0, false, 16);
        b.player.held_item = Some("CHOICE_BAND".into()); b.party[0].held_item = b.player.held_item.clone();
        let hp = b.player.hp; let pp = b.player.moves.clone(); let steps = act(&mut b, live);
        assert!(b.player.hp < hp); assert_eq!(b.player.moves, pp); assert_eq!(b.player_wish, 0);
        assert_eq!(b.player_last_move.as_deref(), Some("SPLASH"));
        assert!(b.player_last_printed_move.is_none()); assert_eq!(b.player_choiced.as_deref(), Some("SPLASH"));
        assert!(!steps.iter().any(|s| matches!(s, Step::Attack { .. } | Step::MultiAttack { .. })));
    }
}

#[test]
fn disobedient_real_minimize_reads_native_obeys_and_establishes_its_actual_choice() {
    for live in [false, true] {
        let mut b = board("MINIMIZE", 0, false, 23);
        b.player.held_item = Some("CHOICE_BAND".into()); b.party[0].held_item = b.player.held_item.clone();
        let _ = act(&mut b, live);
        assert!(b.player_minimized); assert_eq!(b.player_stages.evasion, 1);
        assert_eq!(b.player.moves[0].1, 7); assert_eq!(b.player.moves[1].1, 6);
        assert_eq!(b.player_last_move.as_deref(), Some("MINIMIZE")); assert_eq!(b.player_choiced.as_deref(), Some("MINIMIZE"));
    }
}
