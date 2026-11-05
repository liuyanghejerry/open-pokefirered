use super::*;

fn fixture(mv: &str) -> Battle {
    let d = Pokedex::load();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 40, &["TACKLE"])], "RATTATA", 30, 23);
    b.enemy.moves = vec![(mv.into(), 40)];
    b.player.ability = None;
    b.player.max_hp = 1000;
    b.player.hp = 1000;
    b.enemy.max_hp = 1000;
    b.enemy.hp = 1000;
    b
}

#[test]
fn potion_party_confirmation_matches_rom_item_turn() {
    let d = Pokedex::load();
    let mut b = fixture("SPLASH");
    b.player.max_hp = 500;
    b.player.hp = 100;
    b.party[0].max_hp = 500;
    b.party[0].hp = 100;
    b.player.ability = Some("TRUANT".into());
    b.player_status = StatusCondition::Poison;
    b.enemy_status = StatusCondition::Sleep(2);
    b.use_item(&d, "POTION");
    b.apply_medicine(&d, "POTION", 0);
    for _ in 0..20 { b.tick_item_party_hp(); }
    assert_eq!(b.player.hp, 120);
    let mut input = InputState::new();
    input.begin_frame();
    input.press(GbButton::A);
    assert!(b.item_screen_input(&d, &input));
    assert!(b.item_party.is_none());
    assert_eq!(b.player.hp,120,"acknowledgment does not apply future turn-end poison");
    single_test_tick_until(&mut b,&d,&TypeChart::load(),|b|b.battle_turn==2);
    assert_eq!(b.player.hp, 58, "100 + POTION 20 - poison floor(500/8)");
    assert_eq!(b.enemy_status, StatusCondition::Sleep(1));
    assert_eq!(b.enemy.moves[0].1, 40);
    assert!(b.player_truant, "using an item still advances TRUANT at turn end");
    assert_eq!(b.battle_turn, 2);
}

#[test]
fn victory_does_not_process_poison_weather_or_truant_turn_end() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture("SPLASH");
    b.player.moves = vec![("SWIFT".into(), 40)];
    b.player_status = StatusCondition::Poison;
    b.player.ability = Some("TRUANT".into());
    b.player.speed = 999;
    b.enemy.speed = 0;
    b.enemy.hp = 1;
    b.weather = 1;
    b.weather_turns = 3;
    let steps = b.plan_turn(&d, &c, "SWIFT");
    assert!(steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::Won))));
    assert_eq!(b.player.hp, 1000);
    assert_eq!(b.weather_turns, 3);
    assert!(!b.player_truant);
    assert_eq!(b.battle_turn, 1);
}

#[test]
fn item_residuals_rebuild_speed_order_after_item_action() {
    let mut b = fixture("SPLASH");
    b.player_status = StatusCondition::Poison;
    b.enemy_status = StatusCondition::Poison;
    b.player.speed = 1;
    b.enemy.speed = 999;
    let steps = b.plan_enemy_free_hit();
    let statuses: Vec<bool> = steps.iter().filter_map(|s| match s {
        Step::Residual { is_player, .. } => Some(*is_player),
        _ => None,
    }).collect();
    assert_eq!(statuses, vec![false, true], "the item acts first, but the faster enemy's residuals precede the player");
}

#[test]
fn pending_switch_keeps_enemy_multi_turn_move_lock() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture("SPLASH");
    b.enemy.moves.push(("SWIFT".into(), 20));
    b.enemy_forced_move = Some("SWIFT".into());
    let mut backup = Mon::new(&d, "PIDGEY", 30, &["TACKLE"]);
    backup.max_hp = 1000;
    backup.hp = 1000;
    b.party.push(backup);
    b.pending_switch = Some(1);
    let steps = b.plan_turn(&d, &c, "STRUGGLE");
    assert!(steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, move_name, .. } if move_name == "SWIFT")));
    assert!(b.player.hp < 1000);
    assert_eq!(b.party[1].hp, 1000);
}

#[test]
fn item_turn_enemy_spends_pp_and_player_does_not_attack() {
    let mut b = fixture("SWIFT");
    let player_pp = b.player.moves[0].1;
    let hp = b.player.hp;
    let steps = b.plan_enemy_free_hit();
    assert_eq!(b.enemy.moves[0].1, 39);
    assert_eq!(b.player.moves[0].1, player_pp);
    assert!(b.player.hp < hp);
    assert_eq!(b.battle_turn, 2);
    assert!(steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, move_name, .. } if move_name == "SWIFT")));
    assert!(!steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, .. })));
}

#[test]
fn item_turn_status_move_uses_its_effect_and_residuals() {
    let mut b = fixture("TOXIC");
    // Neutral accuracy with an overwhelming accuracy stage avoids a miss.
    b.enemy_stages.accuracy = 6;
    let hp = b.player.hp;
    b.plan_enemy_free_hit();
    assert_eq!(b.player_status, StatusCondition::Poison);
    assert!(b.player_toxic_turns > 0);
    assert!(b.player.hp < hp, "new toxic status is processed at this turn's end");
    let mut b = fixture("GROWL");
    b.plan_enemy_free_hit();
    assert_eq!(b.player_stages.attack, -1, "status moves cannot collapse into zero-damage hits");
}

#[test]
fn item_turn_forced_disabled_move_cancels_lock_without_pp() {
    let mut b = fixture("TACKLE");
    b.enemy_forced_move = Some("TACKLE".into());
    b.enemy_disabled = Some(("TACKLE".into(), 3));
    b.enemy_bide_phase = 2;
    let hp = b.player.hp;
    let steps = b.plan_enemy_free_hit();
    assert_eq!(b.enemy.moves[0].1, 40);
    assert_eq!(b.player.hp, hp);
    assert!(b.enemy_couldnt_move);
    assert!(b.enemy_forced_move.is_none());
    assert_eq!(b.enemy_bide_phase, 0);
    assert!(!steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, .. })));
}

#[test]
fn item_turn_sleep_truant_and_poison_all_advance() {
    let mut b = fixture("SPLASH");
    b.player.ability = Some("TRUANT".into());
    b.player_status = StatusCondition::Poison;
    b.enemy_status = StatusCondition::Sleep(2);
    b.enemy.ability = Some("TRUANT".into());
    b.plan_enemy_free_hit();
    assert!(b.player_truant && b.enemy_truant);
    assert_eq!(b.enemy_status, StatusCondition::Sleep(1));
    assert_eq!(b.player.hp, 875);
    let steps = b.plan_enemy_free_hit();
    assert_eq!(b.enemy_status, StatusCondition::None);
    assert!(!b.player_truant && !b.enemy_truant);
    assert!(steps.iter().any(|s| matches!(s, Step::Immobile { is_player: false, reason: "is loafing around" })));
    assert_eq!(b.enemy.moves[0].1, 40);
}

#[test]
fn failed_ball_uses_same_enemy_action_and_end_turn() {
    let mut b = fixture("SWIFT");
    b.player_status = StatusCondition::Poison;
    b.pending_ball = Some(PendingBall { outcome: firered_data::CatchOutcome::BrokeOut(0), ball: "POKE_BALL".into(), safari: false, safari_flee: false });
    b.finish_ball_throw(Pokedex::shared());
    assert_eq!(b.enemy.moves[0].1,40);assert_eq!(b.battle_turn,1);
    single_test_tick_until(&mut b,&Pokedex::load(),&TypeChart::load(),|b|b.battle_turn==2);
    assert_eq!(b.enemy.moves[0].1, 39);
    assert_eq!(b.battle_turn, 2);
    assert!(b.script.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, move_name, .. } if move_name == "SWIFT")));
    assert!(b.player.hp < 875, "both the move and poison apply");
}

#[test]
fn item_turn_enemy_ko_uses_healthy_backup() {
    let d = Pokedex::load();
    let mut b = fixture("SWIFT");
    b.party.push(Mon::new(&d, "PIDGEY", 30, &["TACKLE"]));
    b.player.hp = 1;
    let steps = b.plan_enemy_free_hit();
    assert!(steps.iter().any(|s| matches!(s, Step::Faint { enemy_fainted: false })));
    assert!(steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { .. })));
    assert!(!steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::Lost))));
}

#[test]
fn normal_switch_enemy_hits_incoming_member_after_sendout() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture("SWIFT");
    let mut incoming = Mon::new(&d, "PIDGEY", 30, &["TACKLE"]);
    incoming.max_hp = 1000;
    incoming.hp = 1000;
    b.party.push(incoming);
    b.pending_switch = Some(1);
    let steps = b.plan_turn(&d, &c, "STRUGGLE");
    assert_eq!(b.party[1].hp, 1000, "the outgoing member was not hit");
    assert_eq!(b.player.species, "PIDGEY");
    assert!(b.player.hp < 1000);
    let go = steps.iter().position(|s| matches!(s, Step::ShowText(t) if t.starts_with("Go, "))).unwrap();
    let hit = steps.iter().position(|s| matches!(s, Step::Attack { attacker_is_player: false, .. })).unwrap();
    assert!(go < hit);
    assert_eq!(b.enemy.moves[0].1, 39);
    assert_eq!(b.battle_turn, 2);
}

#[test]
fn pursuit_sleep_gate_preserves_outgoing_hp_and_pp() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture("PURSUIT");
    b.party.push(Mon::new(&d, "PIDGEY", 30, &["TACKLE"]));
    b.enemy_status = StatusCondition::Sleep(2);
    b.pending_switch = Some(1);
    let steps = b.plan_turn(&d, &c, "STRUGGLE");
    assert_eq!(b.party[1].hp, 1000);
    assert_eq!(b.enemy.moves[0].1, 40);
    assert_eq!(b.enemy_status, StatusCondition::Sleep(1));
    assert!(!steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, .. })));
    assert_eq!(b.battle_turn, 2);
}
