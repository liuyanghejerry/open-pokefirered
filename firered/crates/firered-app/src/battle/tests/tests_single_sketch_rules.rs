use super::*;

fn fixture() -> Battle {
    let d = Pokedex::load();
    let mut actor = Mon::new(&d, "SMEARGLE", 40, &["SKETCH"]);
    actor.speed = 500; actor.hp = 500; actor.max_hp = 500;
    let mut b = Battle::new(&d, vec![actor, Mon::new(&d, "SQUIRTLE", 40, &["SPLASH"])], "PIDGEY", 20, 3);
    b.enemy.hp = 1000; b.enemy.max_hp = 1000; b.enemy.speed = 20;
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.enemy_status = StatusCondition::Sleep(5);
    b
}

#[test]
fn single_sketch_rules_use_full_pp_and_own_exclusions() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for copied in ["MIMIC", "METRONOME", "EMBER"] {
        let mut b = fixture(); b.enemy_last_printed_move = Some(copied.into());
        let steps = b.plan_turn(&d, &c, "SKETCH");
        assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(a, _) if a == "SMEARGLE SKETCHED")));
        let expected = (copied.to_string(), d.move_(copied).unwrap().pp);
        assert_eq!(b.player.moves[0], expected);
        assert_eq!(b.party[0].moves[0], expected);
    }
    let mut blocked = fixture(); blocked.enemy_last_printed_move = Some("EMBER".into());
    blocked.enemy_sub = 1; blocked.plan_turn(&d, &c, "SKETCH");
    assert!(blocked.sketched.is_none());
    assert_eq!(blocked.player.moves[0].0, "SKETCH");
    for copied in ["SKETCH", "STRUGGLE", "NONE"] {
        let mut b = fixture(); b.enemy_last_printed_move = Some(copied.into());
        b.plan_turn(&d, &c, "SKETCH");
        assert_eq!(b.player.moves[0].0, "SKETCH");
        assert_eq!(b.player.moves[0].1, 0, "copy failure still spends SKETCH's PP");
        assert!(b.sketched.is_none());
    }
}

#[test]
fn single_sketch_rules_copy_a_real_soundproof_blocked_attack_string() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player.ability = Some("SOUNDPROOF".into());
    b.enemy_status = StatusCondition::None; b.enemy.speed = 1000;
    b.enemy.moves = vec![("GROWL".into(), 40)];
    b.plan_turn(&d, &c, "SKETCH");
    assert_eq!(b.enemy_last_move.as_deref(), Some("UNAVAILABLE"), "Soundproof blocks before OBEYS: original MoveEnd writes FFFF");
    assert_eq!(b.enemy_last_printed_move.as_deref(), Some("GROWL"));
    assert_eq!(b.player.moves[0], ("GROWL".into(), d.move_("GROWL").unwrap().pp));
}

#[test]
fn single_sketch_rules_spent_pp_and_owner_survive_switch_and_finish() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    let mut party = b.party.clone(); b.enemy_last_printed_move = Some("TACKLE".into());
    b.plan_turn(&d, &c, "SKETCH"); b.plan_turn(&d, &c, "TACKLE");
    let remaining = d.move_("TACKLE").unwrap().pp - 1;
    b.try_switch_with(1, false).unwrap();
    assert!(b.sketched.is_none(), "the active's annotation cannot leak to the replacement");
    b.finish(&mut party, &mut firered_data::Bag::default());
    assert_eq!(party[0].moves[0], ("TACKLE".into(), remaining));
    assert_eq!(party[1].moves[0].0, "SPLASH", "the replacement never learned the lead's sketch");
}

#[test]
fn single_sketch_rules_permanent_move_survives_a_later_transform() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player.moves.push(("TRANSFORM".into(), 10)); b.party[0].moves = b.player.moves.clone();
    let mut party = b.party.clone(); b.enemy_last_printed_move = Some("TACKLE".into());
    b.plan_turn(&d, &c, "SKETCH");
    b.plan_turn(&d, &c, "TRANSFORM");
    assert!(b.player_transformed);
    b.finish(&mut party, &mut firered_data::Bag::default());
    assert_eq!(party[0].moves[0], ("TACKLE".into(), d.move_("TACKLE").unwrap().pp));
    assert_eq!(party[0].moves[1].0, "TRANSFORM");
}

#[test]
fn single_sketch_rules_mimic_original_pp_bill_survives_the_temporary_copy() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player.moves = vec![("MIMIC".into(), 10)]; b.party[0].moves = b.player.moves.clone();
    let mut party = b.party.clone(); b.enemy_last_move = Some("SURF".into());
    b.enemy.ability = Some("PRESSURE".into());
    b.plan_turn(&d, &c, "MIMIC");
    assert_eq!(b.player.moves[0], ("SURF".into(), 5));
    b.finish(&mut party, &mut firered_data::Bag::default());
    assert_eq!(party[0].moves[0], ("MIMIC".into(), 8));
}

#[test]
fn single_copy_items_ether_restores_mimic_original_slot_without_erasing_copy() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player.moves = vec![("MIMIC".into(), 10)]; b.party[0].moves = b.player.moves.clone();
    let mut party = b.party.clone(); b.enemy_last_move = Some("SURF".into());
    b.plan_turn(&d, &c, "MIMIC");
    assert_eq!(b.party[0].moves[0], ("MIMIC".into(), 9));
    b.bag.add("ETHER", 1); b.apply_pp_item(&d, "ETHER", 0, 0);
    assert_eq!(b.party[0].moves[0], ("MIMIC".into(), 10));
    assert_eq!(b.player.moves[0], ("SURF".into(), 5));
    b.finish(&mut party, &mut firered_data::Bag::default());
    assert_eq!(party[0].moves[0], ("MIMIC".into(), 10));
}

#[test]
fn single_copy_items_transform_pp_and_identity_survive_ether_and_switch() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player.moves = vec![("TRANSFORM".into(), 10)]; b.party[0].moves = b.player.moves.clone();
    let mut party = b.party.clone();
    b.plan_turn(&d, &c, "TRANSFORM");
    assert!(b.player_transformed);
    assert_eq!(b.party[0].moves[0], ("TRANSFORM".into(), 9));
    let temporary = b.player.moves.clone();
    b.bag.add("ETHER", 1); b.apply_pp_item(&d, "ETHER", 0, 0);
    assert_eq!(b.party[0].moves[0], ("TRANSFORM".into(), 10));
    assert_eq!(b.player.moves, temporary);
    b.try_switch_with(1, false).unwrap();
    b.finish(&mut party, &mut firered_data::Bag::default());
    assert_eq!(party[0].species, "SMEARGLE");
    assert_eq!(party[0].moves[0], ("TRANSFORM".into(), 10));
}

#[test]
fn single_copy_items_full_permanent_pp_refuses_ether_even_if_copy_has_no_pp() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player.moves = vec![("MIMIC".into(), 10)]; b.party[0].moves = b.player.moves.clone();
    b.enemy_last_move = Some("SURF".into()); b.plan_turn(&d, &c, "MIMIC");
    b.party[0].moves[0].1 = 10;
    b.player.moves[0].1 = 0;
    b.bag.add("ETHER", 1); b.apply_pp_item(&d, "ETHER", 0, 0);
    assert_eq!(b.bag.count("ETHER"), 1);
    assert!(b.item_party_line.is_some());
    assert!(b.item_move.is_none());
    assert_eq!(b.player.moves[0], ("SURF".into(), 0));
    assert_eq!(b.party[0].moves[0], ("MIMIC".into(), 10));
}

fn pp_menu_fixture() -> Battle {
    let d = Pokedex::load(); let mut b = fixture();
    let mut actor = Mon::new(&d, "SQUIRTLE", 40, &["TACKLE", "GROWL"]);
    actor.moves[0].1 = 1; actor.moves[1].1 = 2;
    b.player = actor.clone(); b.party[0] = actor; b.phase = BattlePhase::BagMenu;
    b
}
fn pp_menu_tap(b: &mut Battle, button: GbButton) {
    let mut input = InputState::new(); input.begin_frame(); input.press(button);
    b.update(&Pokedex::load(), &TypeChart::load(), &input);
}
#[test]
fn pp_menu_elixir_skips_move_choice_and_waits_for_result_confirmation() {
    let mut b = pp_menu_fixture(); b.bag.add("ELIXIR", 1); b.use_item(Pokedex::shared(), "ELIXIR");
    pp_menu_tap(&mut b, GbButton::A);
    assert!(b.item_move.is_none());
    assert_eq!((b.player.moves[0].1, b.player.moves[1].1), (11, 12));
    assert_eq!(b.item_party_line.as_deref(), Some("PP was restored."));
    assert!(b.item_party_used && b.item_party.is_some());
    assert_eq!(b.bag.count("ELIXIR"), 0);
    assert!(matches!(b.phase, BattlePhase::BagMenu), "the result page owns input before the enemy turn");
    pp_menu_tap(&mut b, GbButton::A);
    assert!(b.item_party.is_none());
    assert!(matches!(b.phase, BattlePhase::Resolving { .. }));
}
#[test]
fn pp_menu_ether_result_and_refusal_return_to_the_correct_screen() {
    let mut b = pp_menu_fixture(); b.bag.add("ETHER", 2); b.use_item(Pokedex::shared(), "ETHER");
    pp_menu_tap(&mut b, GbButton::A); assert!(b.item_move.is_some());
    pp_menu_tap(&mut b, GbButton::Down); pp_menu_tap(&mut b, GbButton::A);
    assert_eq!((b.player.moves[0].1, b.player.moves[1].1), (1, 12));
    assert!(b.item_move.is_none()); assert!(b.item_party.is_some());
    assert_eq!(b.item_party_line.as_deref(), Some("PP was restored."));
    pp_menu_tap(&mut b, GbButton::B);
    assert!(matches!(b.phase, BattlePhase::Resolving { .. }));
    let mut b = pp_menu_fixture(); b.player.moves[0].1 = 35; b.party[0].moves[0].1 = 35;
    b.bag.add("ETHER", 1); b.use_item(Pokedex::shared(), "ETHER");
    pp_menu_tap(&mut b, GbButton::A); pp_menu_tap(&mut b, GbButton::A);
    assert!(b.item_move.is_none()); assert!(!b.item_party_used);
    assert_eq!(b.item_party_line.as_deref(), Some("It won't have any effect."));
    pp_menu_tap(&mut b, GbButton::A);
    assert!(b.item_party.is_some() && b.item_party_line.is_none());
    assert!(matches!(b.phase, BattlePhase::BagMenu));
    assert_eq!(b.bag.count("ETHER"), 1);
}
