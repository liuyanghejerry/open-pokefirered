use super::*;

fn fixture() -> Battle {
    let d = Pokedex::load();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 40, &["SPLASH"])], "RATTATA", 30, 23);
    b.player.ability = None;
    b.player.hp = 500;
    b.player.max_hp = 500;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b
}

fn push_backup(b: &mut Battle, mon: Mon) {
    b.origin.push(b.party.len());
    b.sent_in.push(false);
    b.party.push(mon);
}

fn residual(b: &mut Battle, kind: &str, player: bool) {
    if player { b.player.hp = 1; } else { b.enemy.hp = 1; }
    match (kind, player) {
        ("poison", true) => b.player_status = StatusCondition::Poison,
        ("poison", false) => b.enemy_status = StatusCondition::Poison,
        ("burn", true) => b.player_status = StatusCondition::Burn,
        ("burn", false) => b.enemy_status = StatusCondition::Burn,
        ("weather", _) => { b.weather = 4; b.weather_turns = 5; },
        ("curse", true) => b.player_cursed = true,
        ("curse", false) => b.enemy_cursed = true,
        ("nightmare", true) => { b.player_nightmare = true; b.player_status = StatusCondition::Sleep(2); },
        ("nightmare", false) => { b.enemy_nightmare = true; b.enemy_status = StatusCondition::Sleep(2); },
        ("wrap", true) => { b.player_trapped = 2; b.player_wrap_move = Some("BIND".into()); },
        ("wrap", false) => { b.enemy_trapped = 2; b.enemy_wrap_move = Some("BIND".into()); },
        ("seed", true) => b.player_seeded = true,
        ("seed", false) => b.enemy_seeded = true,
        _ => panic!("unknown residual"),
    }
}

#[test]
fn weather_backup_replay_enters_after_residuals_and_loafs_next_turn() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture();
    let mut backup = Mon::new(&d, "SLAKING", 40, &["SPLASH"]);
    backup.max_hp = 500;
    backup.hp = 500;
    push_backup(&mut b, backup);
    b.player.hp = 1;
    b.weather = 3;
    b.weather_turns = 5;
    b.script = b.plan_turn(&d, &c, "SPLASH");
    b.script_pos = b.script.iter().position(|s| matches!(s, Step::AutoSwitchBackup { slot: 1 })).unwrap();
    b.apply_step_text();
    assert_eq!(b.player.species, "SLAKING");
    assert_eq!(b.player.hp, 500, "the entering member avoids this turn's sandstorm");
    assert!(b.player_truant);
    let pp = b.player.moves[0].1;
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.player.hp, 469, "sandstorm starts applying on the next turn");
    assert_eq!(b.player.moves[0].1, pp);
    assert!(steps.iter().any(|s| matches!(s, Step::Immobile { is_player: true, reason: "is loafing around" })));
}

#[test]
fn residual_kos_use_player_backup_and_announce_once() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for kind in ["poison", "burn", "weather", "curse", "nightmare", "wrap", "seed"] {
        let mut b = fixture();
        push_backup(&mut b, Mon::new(&d, "SLAKING", 40, &["SPLASH"]));
        let backup_hp = b.party[1].hp;
        residual(&mut b, kind, true);
        let steps = b.plan_turn(&d, &c, "SPLASH");
        assert!(!steps.iter().any(|s| matches!(s, Step::End(_))), "{kind}: healthy backup keeps battle alive");
        assert_eq!(steps.iter().filter(|s| matches!(s, Step::Faint { enemy_fainted: false })).count(), 1, "{kind}");
        assert!(steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { slot: 1 })), "{kind}");
        assert_eq!(b.party[1].hp, backup_hp, "{kind}: incoming member receives no residual from the turn before entry");
    }
}

#[test]
fn residual_kos_use_trainer_backup_and_award_one_faint() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for kind in ["poison", "burn", "weather", "curse", "nightmare", "wrap", "seed"] {
        let mut b = fixture();
        b.is_trainer = true;
        b.admit_test_enemy(Mon::new(&d, "SLAKING", 40, &["SPLASH"]));
        let backup_hp = b.enemy_queue[0].hp;
        residual(&mut b, kind, false);
        let steps = b.plan_turn(&d, &c, "SPLASH");
        assert!(!steps.iter().any(|s| matches!(s, Step::End(_))), "{kind}");
        assert_eq!(b.enemy.species, "SLAKING", "{kind}");
        assert_eq!(b.enemy.hp, backup_hp, "{kind}: new foe has no current-turn residual");
        assert!(b.enemy_truant, "{kind}: post-residual entry remains initialized to one");
        assert_eq!(steps.iter().filter(|s| matches!(s, Step::Faint { enemy_fainted: true })).count(), 1, "{kind}");
        assert_eq!(b.fainted_enemies.len(), 1, "{kind}: one EXP award source");
    }
}

#[test]
fn leech_seed_transfer_caps_at_victim_hp_and_faints_victim_first() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for ooze in [false, true] {
        let mut b = fixture();
        b.is_trainer = true;
        b.admit_test_enemy(Mon::new(&d, "MAGIKARP", 30, &["SPLASH"]));
        b.enemy.hp = 1;
        b.enemy_seeded = true;
        b.player.hp = 2;
        if ooze { b.enemy.ability = Some("LIQUID_OOZE".into()); }
        let steps = b.plan_turn(&d, &c, "SPLASH");
        assert_eq!(b.player.hp, if ooze { 1 } else { 3 }, "only one HP was taken from the victim");
        assert!(!steps.iter().any(|s| matches!(s, Step::End(_))));
    }
    let mut b = fixture();
    push_backup(&mut b, Mon::new(&d, "PIDGEY", 30, &["SPLASH"]));
    b.is_trainer = true;
    b.admit_test_enemy(Mon::new(&d, "MAGIKARP", 30, &["SPLASH"]));
    b.enemy.hp = 1;
    b.player.hp = 1;
    b.enemy_seeded = true;
    b.enemy.ability = Some("LIQUID_OOZE".into());
    let steps = b.plan_turn(&d, &c, "SPLASH");
    let order: Vec<bool> = steps.iter().filter_map(|s| match s { Step::Faint { enemy_fainted } => Some(*enemy_fainted), _ => None }).collect();
    assert_eq!(order, vec![true, false], "tryfaintmon attacker (victim), then target (planter)");
    assert!(!steps.iter().any(|s| matches!(s, Step::End(_))));
}

#[test]
fn liquid_ooze_faints_the_planter_and_uses_backup() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture();
    push_backup(&mut b, Mon::new(&d, "PIDGEY", 30, &["SPLASH"]));
    b.player.hp = 1;
    b.enemy.ability = Some("LIQUID_OOZE".into());
    b.enemy_seeded = true;
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.player.hp, 0);
    assert_eq!(b.enemy.hp, 438);
    assert!(steps.iter().any(|s| matches!(s, Step::Faint { enemy_fainted: false })));
    assert!(steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { slot: 1 })));
    assert!(!steps.iter().any(|s| matches!(s, Step::End(_))));
}

#[test]
fn residual_backup_spikes_cascade_skips_eggs_and_stops_at_survivor() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture();
    let mut egg = Mon::new(&d, "TOGEPI", 5, &["SPLASH"]);
    egg.is_egg = true;
    push_backup(&mut b, egg);
    let mut doomed = Mon::new(&d, "MANKEY", 20, &["SPLASH"]);
    doomed.hp = 1;
    push_backup(&mut b, doomed);
    push_backup(&mut b, Mon::new(&d, "GEODUDE", 30, &["SPLASH"]));
    let max = b.party[3].max_hp;
    b.enemy_spikes = 3;
    residual(&mut b, "poison", true);
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.party[2].hp, 0);
    assert_eq!(b.party[3].hp, max - (max / 4).max(1));
    assert!(steps.iter().any(|s| matches!(s, Step::FaintNamed { is_player: true, species, .. } if species == "MANKEY")));
    assert!(steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { slot: 3 })));
    assert!(!steps.iter().any(|s| matches!(s, Step::End(_))));
    assert!(b.try_switch(1).is_err(), "an egg cannot be a manual replacement either");
}

#[test]
fn egg_only_backup_is_a_loss_and_simultaneous_kos_do_not_send_mon_out() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture();
    let mut egg = Mon::new(&d, "TOGEPI", 5, &["SPLASH"]);
    egg.is_egg = true;
    push_backup(&mut b, egg);
    residual(&mut b, "poison", true);
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert!(steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::Lost))));
    assert!(!steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { .. })));
    let mut b = fixture();
    b.is_trainer = true;
    b.admit_test_enemy(Mon::new(&d, "MAGIKARP", 30, &["SPLASH"]));
    residual(&mut b, "poison", true);
    residual(&mut b, "poison", false);
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert!(steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::Lost))));
    assert_eq!(b.enemy.species, "RATTATA", "no send-out after the player's party is exhausted");
    assert_eq!(steps.iter().filter(|s| matches!(s, Step::Faint { .. })).count(), 2);
}
