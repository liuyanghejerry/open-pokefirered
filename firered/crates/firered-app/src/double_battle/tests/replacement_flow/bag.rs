//! Bag regression tests.

use super::*;

#[test]
fn copy_persistence_items_restore_party_pp_without_erasing_temporary_moves() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = copied_mimic();
    b.bag.add("ETHER", 1); b.apply_pp_item(&d, "ETHER", 0, 0);
    assert_eq!(b.player_party[0].moves[0], ("MIMIC".into(), 10));
    assert_eq!(b.player[0].mon.moves[0], ("SURF".into(), 5));
    assert_eq!(b.player[0].persistent_moves()[0], ("MIMIC".into(), 10));
    b.player[0].mon.hp = 100; b.bag.add("POTION", 1);
    b.give_item_to_party(&d, "POTION", 0);
    assert!(b.player[0].mon.hp > 100);
    assert_eq!(b.player[0].mon.moves[0], ("SURF".into(), 5));
    let mut transform = Mon::new(&d, "DITTO", 40, &["TRANSFORM"]);
    transform.hp = 500; transform.max_hp = 500;
    b.player[0] = DoubleBattler::new(transform.clone()); b.player_party[0] = transform;
    let mut a = assist_action(Side::Player); a.move_name = "TRANSFORM".into();
    b.execute_action(&d, &c, &a);
    assert!(b.player[0].transformed);
    let temporary = b.player[0].mon.moves.clone();
    b.bag.add("ETHER", 1); b.apply_pp_item(&d, "ETHER", 0, 0);
    assert_eq!(b.player[0].mon.moves, temporary);
    assert_eq!(b.player[0].persistent_moves()[0], ("TRANSFORM".into(), 10));
}

#[test]
fn copy_persistence_enemy_transform_restores_identity_and_original_pp() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    let original = mon(&d, "DITTO", "TRANSFORM", 40);
    let mut original = original; original.moves[0].1 = 10; original.ivs = [31; 6];
    b.player[0].mon.ivs = [0; 6];
    b.player[0].mon.personality = 1;
    b.enemy[0] = DoubleBattler::new(original.clone());
    let mut a = assist_action(Side::Enemy); a.move_name = "TRANSFORM".into();
    b.execute_action(&d, &c, &a);
    assert_eq!(b.enemy[0].mon.species, "CHARMANDER");
    assert_eq!(b.enemy[0].mon.ivs, [0; 6]);
    assert_eq!(b.enemy[0].picture_personality, Some(1));
    b.admit_test_enemy_bench(vec![mon(&d, "MAGIKARP", "SPLASH", 40)]);
    b.force_switch(Side::Enemy, 0, &d); b.force_switch(Side::Enemy, 0, &d);
    assert_eq!(b.enemy[0].mon.species, "DITTO");
    assert_eq!(b.enemy[0].mon.ivs, [31; 6], "enemy switch-in restores original IVs");
    assert_eq!(b.enemy[0].picture_personality, None);
    assert_eq!(b.enemy[0].mon.personality, original.personality);
    assert_eq!(b.enemy[0].mon.ability, original.ability);
    assert_eq!(b.enemy[0].mon.type_ids, original.type_ids);
    assert_eq!(b.enemy[0].mon.attack, original.attack);
    assert_eq!(b.enemy[0].mon.moves[0], ("TRANSFORM".into(), 9));
    assert!(!b.enemy[0].transformed);
}
