use super::*;

fn board(d: &Pokedex, seed: u32) -> Battle {
    let mut b = Battle::new(d, vec![Mon::new(d, "SNORLAX", 40, &["SPLASH", "TACKLE"]),
        Mon::new(d, "RATTATA", 40, &["SPLASH"])], "SNORLAX", 40, seed);
    b.player.hp = 5000; b.player.max_hp = 5000; b.enemy.hp = 5000; b.enemy.max_hp = 5000;
    b.player.ability = None; b.enemy.ability = None;
    b.player.speed = 999; b.enemy.speed = 1;
    b.player_stages.accuracy = 6; b.enemy_stages.accuracy = 6;
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.bag = firered_data::Bag::default();
    b.rng = EncounterRng::new(seed); b
}

#[test]
fn independent_confusion_fatigue_preserves_primary_and_native_guards() {
    let d = Pokedex::load(); let mut durations = [false; 4];
    for player in [true, false] {
        for status in [StatusCondition::None, StatusCondition::Poison, StatusCondition::Burn,
            StatusCondition::Paralysis, StatusCondition::Sleep(3), StatusCondition::Freeze] {
            for guard in 0..6 { for seed in 0..8u32 {
                let mut b = board(&d, seed.wrapping_mul(0x9e3779b9));
                if player { b.player_status = status; b.player_rampage = 1; b.forced_move = Some("THRASH".into()); }
                else { b.enemy_status = status; b.enemy_rampage = 1; b.enemy_forced_move = Some("THRASH".into()); }
                if guard == 1 { if player { b.player_confusion = 3; } else { b.enemy_confusion = 3; } }
                if guard == 2 {
                    if player { b.player.ability = Some("OWN_TEMPO".into()); }
                    else { b.enemy.ability = Some("OWN_TEMPO".into()); }
                }
                if guard == 3 { if player { b.player_couldnt_move = true; } else { b.enemy_couldnt_move = true; } }
                // Fatigue is a primary user effect: neither substitute,
                // Safeguard nor Shield Dust can stop it.
                if guard == 4 {
                    if player { b.player_sub = 20; b.player_safeguard = 5; }
                    else { b.enemy_sub = 20; b.enemy_safeguard = 5; }
                }
                if guard == 5 {
                    if player { b.player.ability = Some("SHIELD_DUST".into()); }
                    else { b.enemy.ability = Some("SHIELD_DUST".into()); }
                }
                let mut expected = b.rng.clone();
                let turns = if matches!(guard, 0 | 4 | 5) { 2 + expected.next(4) as u8 }
                    else if guard == 1 { 3 } else { 0 };
                let mut steps = Vec::new(); b.ent_thrash(player, &mut steps);
                assert_eq!(if player { b.player_status } else { b.enemy_status }, status);
                assert_eq!(if player { b.player_confusion } else { b.enemy_confusion }, turns);
                assert_eq!((b.rng.state(), b.rng.calls()), (expected.state(), expected.calls()));
                assert_eq!(steps.iter().filter(|s| matches!(s, Step::ShowText(t) if t.contains("confused due to fatigue"))).count(),
                    usize::from(matches!(guard, 0 | 4 | 5)));
                assert_eq!(if player { b.player_rampage } else { b.enemy_rampage }, 0);
                assert!(if player { b.forced_move.is_none() } else { b.enemy_forced_move.is_none() });
                if matches!(guard, 0 | 4 | 5) { durations[(turns - 2) as usize] = true; }
            }}
        }
    }
    assert_eq!(durations, [true; 4]);
}

#[test]
fn independent_confusion_action_preserves_burn_poison_and_sleep() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player in [true, false] { for status in [StatusCondition::Poison, StatusCondition::Burn] {
        let mut b = board(&d, 11);
        if player { b.player_status = status; b.player_confusion = 1; b.enemy_status = StatusCondition::Sleep(5); }
        else { b.enemy_status = status; b.enemy_confusion = 1; b.player_status = StatusCondition::Sleep(5); }
        let steps = b.plan_turn(&d, &c, "SPLASH");
        assert_eq!(if player { b.player_status } else { b.enemy_status }, status);
        assert_eq!(if player { b.player_confusion } else { b.enemy_confusion }, 0);
        assert_eq!(if player { b.player.hp } else { b.enemy.hp }, 4375);
        assert!(steps.iter().any(|s| matches!(s, Step::Residual { is_player, status: actual, .. } if *is_player == player && *actual == status)));
    }}
    let mut b = board(&d, 11); b.player_status = StatusCondition::Sleep(3); b.player_confusion = 4;
    b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.player_status, StatusCondition::Sleep(2));
    assert_eq!(b.player_confusion, 4, "sleep cancellation precedes the confusion gate");
    let mut self_hits = 0; let mut paralysis = 0;
    for seed in 0..64 {
        let mut b = board(&d, seed); b.player_status = StatusCondition::Paralysis; b.player_confusion = 3;
        b.enemy_status = StatusCondition::Sleep(5);
        let steps = b.plan_turn(&d, &c, "TACKLE");
        assert_eq!(b.player_status, StatusCondition::Paralysis); assert_eq!(b.player_confusion, 2);
        if steps.iter().any(|s| matches!(s, Step::SelfHit { is_player: true, .. })) { self_hits += 1; }
        if steps.iter().any(|s| matches!(s, Step::Immobile { is_player: true, reason: "is fully paralyzed" })) { paralysis += 1; }
    }
    assert!(self_hits > 0 && paralysis > 0, "both gates operate with the primary status retained");
}

#[test]
fn independent_confusion_switch_baton_and_finish_keep_primary_party_records() {
    let d = Pokedex::load();
    for baton in [false, true] {
        let mut b = board(&d, 3); b.player_status = StatusCondition::Poison; b.player_confusion = 4;
        b.party[1].status = Some(StatusCondition::Burn);
        b.try_switch_with(1, baton).unwrap();
        assert_eq!(b.player_status, StatusCondition::Burn);
        assert_eq!(b.player_confusion, if baton { 4 } else { 0 });
        assert_eq!(b.party[1].status, Some(StatusCondition::Poison));
        assert_eq!(b.party[0].status, Some(StatusCondition::Burn));
        let mut party = b.party.clone(); b.finish(&mut party, &mut firered_data::Bag::default());
        assert_eq!(party[0].status, Some(StatusCondition::Poison));
        assert_eq!(party[1].status, Some(StatusCondition::Burn));
    }
    let mut b = board(&d, 3); b.enemy_status = StatusCondition::Poison; b.enemy_confusion = 4;
    assert_eq!(b.enemy_party_mon().status, Some(StatusCondition::Poison));
    b.enemy.status = Some(StatusCondition::Burn); b.switch_in_clear(false, false);
    assert_eq!((b.enemy_status, b.enemy_confusion), (StatusCondition::Burn, 0));
}

#[test]
fn independent_confusion_medicine_and_held_cures_separate_both_conditions() {
    let d = Pokedex::load();
    for item in ["PERSIM_BERRY", "PECHA_BERRY", "ANTIDOTE", "FULL_HEAL", "FULL_RESTORE", "LUM_BERRY"] {
        let mut b = board(&d, 3); b.player_status = StatusCondition::Poison; b.player_confusion = 4;
        b.player_toxic_turns = 3; b.bag.add(item, 1); b.apply_medicine(&d, item, 0);
        assert_eq!(b.bag.count(item), 0);
        assert_eq!(b.player_status, if item == "PERSIM_BERRY" { StatusCondition::Poison } else { StatusCondition::None });
        assert_eq!(b.player_confusion, if matches!(item, "PECHA_BERRY" | "ANTIDOTE") { 4 } else { 0 });
        assert_eq!(b.player_toxic_turns, if item == "PERSIM_BERRY" { 3 } else { 0 });
    }
    for item in ["FULL_HEAL", "FULL_RESTORE", "PERSIM_BERRY"] {
        let mut b = board(&d, 3); b.player_confusion = 3; b.bag.add(item, 1); b.apply_medicine(&d, item, 0);
        assert_eq!(b.bag.count(item), 0, "confusion alone makes the item usable at full HP");
        assert_eq!((b.player_status, b.player_confusion), (StatusCondition::None, 0));
    }
    let mut b = board(&d, 3); b.player_confusion = 3; b.bag.add("ANTIDOTE", 1); b.apply_medicine(&d, "ANTIDOTE", 0);
    assert_eq!(b.bag.count("ANTIDOTE"), 1); assert_eq!(b.player_confusion, 3);
    for player in [true, false] { for item in ["PERSIM_BERRY", "PECHA_BERRY", "LUM_BERRY"] {
        let mut b = board(&d, 3);
        if player { b.player_status = StatusCondition::Poison; b.player_confusion = 4; b.player.held_item = Some(item.into()); }
        else { b.enemy_status = StatusCondition::Poison; b.enemy_confusion = 4; b.enemy.held_item = Some(item.into()); }
        b.ent_items(player, true, &mut Vec::new());
        assert_eq!(if player { b.player_status } else { b.enemy_status }, if item == "PERSIM_BERRY" { StatusCondition::Poison } else { StatusCondition::None });
        assert_eq!(if player { b.player_confusion } else { b.enemy_confusion }, if item == "PECHA_BERRY" { 4 } else { 0 });
    }}
}

#[test]
fn independent_confusion_primary_moves_and_acquired_own_tempo() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for name in ["CONFUSE_RAY", "SWAGGER", "FLATTER"] {
        let mut b = board(&d, 13); b.enemy.moves = vec![(name.into(), 20)]; b.player_status = StatusCondition::Burn;
        let steps = b.plan_turn(&d, &c, "SPLASH");
        assert_eq!(b.player_status, StatusCondition::Burn); assert!((2..=5).contains(&b.player_confusion));
        assert!(steps.iter().any(|s| matches!(s, Step::StatusInflict { is_player_target: true, status: StatusCondition::Confusion(_), .. })));
        if name == "SWAGGER" { assert_eq!(b.player_stages.attack, 2); }
        if name == "FLATTER" { assert_eq!(b.player_stages.sp_atk, 1); assert_eq!(b.player_stages.attack, 0); }
    }
    let mut b = board(&d, 13); b.player.moves = vec![("SKILL_SWAP".into(), 20)];
    b.player.ability = Some("OWN_TEMPO".into()); b.enemy.ability = Some("KEEN_EYE".into());
    b.enemy_confusion = 4; b.enemy_status = StatusCondition::Sleep(5);
    let steps = b.plan_turn(&d, &c, "SKILL_SWAP");
    assert_eq!(b.enemy.ability.as_deref(), Some("OWN_TEMPO")); assert_eq!(b.enemy_confusion, 0);
    assert_eq!(b.enemy_status, StatusCondition::Sleep(4));
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("OWN TEMPO\ncured its confusion problem!"))));
}

#[test]
fn independent_confusion_secondary_uses_post_hp_guards_and_exact_draws() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut landed = 0;
    for guard in 0..7 { for seed in 0..32u32 {
        let mut b = board(&d, seed.wrapping_mul(0x9e3779b9)); b.enemy.moves = vec![("CONFUSION".into(), 20)];
        b.player_status = StatusCondition::Burn; b.player.ability = Some("BATTLE_ARMOR".into());
        if guard == 1 { b.player_sub = 20; }
        if guard == 2 { b.player.ability = Some("OWN_TEMPO".into()); }
        if guard == 3 { b.player.ability = Some("SHIELD_DUST".into()); }
        if guard == 4 { b.player_safeguard = 5; }
        if guard == 5 || guard == 6 { b.player.hp = 1; }
        if guard == 6 { b.player.held_item = Some("FOCUS_BAND".into()); }
        let mut expected = b.rng.clone(); advance_wild_turn_choice_rng(&mut expected, &[0]);
        expected.next(100); if guard == 2 || guard == 3 { expected.next(65536); } expected.next(16);
        let survived = if guard == 6 { expected.next(100) < 10 } else { guard != 5 };
        let fires = expected.next(100) <= 10;
        let turns = if (guard == 0 || guard == 6 && survived) && fires { 2 + expected.next(4) as u8 } else { 0 };
        let steps = b.plan_turn(&d, &c, "SPLASH");
        assert_eq!((b.rng.state(), b.rng.calls()), (expected.state(), expected.calls()), "{guard}/{seed}");
        assert_eq!((b.player_status, b.player_confusion), (StatusCondition::Burn, turns));
        if turns > 0 { landed += 1; assert!(steps.iter().any(|s| matches!(s, Step::StatusInflict { is_player_target: true, .. }))); }
    }}
    assert!(landed > 0);
}

#[test]
fn independent_confusion_flavor_berry_and_trainer_cure_keep_primary() {
    let d = Pokedex::load();
    for player in [true, false] { for blocked in [false, true] {
        let mut b = board(&d, 11);
        let mon = if player { &mut b.player } else { &mut b.enemy };
        mon.hp = 2500; mon.nature = 5; mon.held_item = Some("FIGY_BERRY".into());
        mon.ability = if blocked { Some("OWN_TEMPO".into()) } else { None };
        if player { b.player_status = StatusCondition::Poison; } else { b.enemy_status = StatusCondition::Poison; }
        let mut expected = b.rng.clone(); let turns = if blocked { 0 } else { 2 + expected.next(4) as u8 };
        b.ent_items(player, false, &mut Vec::new());
        assert_eq!(if player { b.player_status } else { b.enemy_status }, StatusCondition::Poison);
        assert_eq!(if player { b.player_confusion } else { b.enemy_confusion }, turns);
        assert_eq!(if player { b.player.hp } else { b.enemy.hp }, 3125);
        assert_eq!((b.rng.state(), b.rng.calls()), (expected.state(), expected.calls()));
    }}
    let mut b = board(&d, 3); b.is_trainer = true; b.enemy_status = StatusCondition::Poison; b.enemy_confusion = 4;
    b.trainer_items = TrainerItems::from_names(&["FULL_HEAL"]);
    assert_eq!(b.ai_cure_flags("FULL_HEAL"), ai_item_flags::POISON | ai_item_flags::CONFUSION);
    assert!(!b.try_enemy_item().is_empty());
    assert_eq!((b.enemy_status, b.enemy_confusion), (StatusCondition::None, 0));
    assert_eq!(b.trainer_items.len(), 0);
}
