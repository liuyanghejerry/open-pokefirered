//! Original BattleUseFunc_Medicine party selection, through actual bag input.
use super::*;

fn tick(b: &mut Battle, d: &Pokedex, c: &TypeChart, key: Option<GbButton>) {
    let mut input = InputState::new();
    input.begin_frame();
    if let Some(key) = key { input.press(key); }
    let input = crate::game::read_keys(&input);
    b.update(d, c, &input);
}
fn tap(b: &mut Battle, d: &Pokedex, c: &TypeChart, key: GbButton) {
    tick(b, d, c, Some(key)); tick(b, d, c, None);
}
fn board(d: &Pokedex, item: &str) -> Battle {
    crate::game::set_input_button_mode(0);
    crate::game::init_keys();
    let mut lead = Mon::new(d, "SNORLAX", 50, &["TACKLE"]);
    lead.max_hp = 1000; lead.hp = 1000; lead.ability = None;
    let mut first = Mon::new(d, "PIDGEY", 10, &["TACKLE"]); first.hp = 0;
    let mut second = Mon::new(d, "RATTATA", 10, &["TACKLE"]); second.max_hp = 31; second.hp = 0;
    let mut egg = Mon::new(d, "TOGEPI", 5, &["GROWL"]); egg.is_egg = true; egg.hp = 0;
    let mut enemy = Mon::new(d, "MAGIKARP", 5, &["SPLASH"]); enemy.ability = None;
    let mut b = Battle::new_trainer(d, vec![lead, first, second, egg], vec![enemy], "JOEY".into(), 5);
    b.obedience.exempt = true; b.text_speed = 2;
    b.bag = firered_data::Bag::default(); assert!(b.bag.add(item, 2));
    b
}
fn open_item(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    single_test_tick_until(b, d, c, |b| matches!(b.phase, BattlePhase::Menu) && !b.single_action_active());
    tap(b, d, c, GbButton::Right); tap(b, d, c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::BagMenu));
    tap(b, d, c, GbButton::A); tap(b, d, c, GbButton::A);
}

#[test]
fn selected_revive_and_max_revive_wait_for_chosen_fainted_member_and_one_item_turn() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for (item, hp) in [("REVIVE", 15), ("MAX_REVIVE", 31)] {
        let mut b = board(&d, item); open_item(&mut b, &d, &c);
        assert!(b.item_party.is_some(), "{item} opens original party target selection");
        assert_eq!(b.party[1].hp, 0, "first fainted backup is not automatically chosen");
        assert_eq!(b.party[2].hp, 0); assert_eq!(b.bag.count(item), 2);
        let turn = b.battle_turn; let pp = b.enemy.moves[0].1;
        tap(&mut b, &d, &c, GbButton::Down); tap(&mut b, &d, &c, GbButton::Down);
        tap(&mut b, &d, &c, GbButton::A);
        assert_eq!(b.bag.count(item), 1); assert_eq!(b.battle_turn, turn);
        for _ in 0..2000 {
            if b.item_party_hp.is_none() { break; }
            tick(&mut b, &d, &c, None);
            assert_eq!(b.party[1].hp, 0); assert_eq!(b.battle_turn, turn);
        }
        assert_eq!(b.party[2].hp, hp); assert_eq!(b.party[1].hp, 0);
        assert_eq!(b.enemy.moves[0].1, pp, "foe waits for the party result owner");
        let line = b.item_party_line.as_deref().unwrap();
        assert!(line.contains("RATTATA") && line.contains("HP was restored"), "{line}");
        tap(&mut b, &d, &c, GbButton::B);
        assert!(b.item_party.is_none());
        single_test_tick_until(&mut b, &d, &c, |b| b.battle_turn == turn + 1);
        assert_eq!(b.enemy.moves[0].1, pp - 1, "exactly one normal enemy turn");
        assert_eq!(b.player.hp, 1000); assert_eq!(b.bag.count(item), 1);
    }
}

#[test]
fn revive_target_cancel_living_member_and_egg_preserve_item_and_turn() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for item in ["REVIVE", "MAX_REVIVE"] {
        let mut b = board(&d, item); open_item(&mut b, &d, &c);
        assert!(b.item_party.is_some()); let turn = b.battle_turn; let pp = b.enemy.moves[0].1;
        tap(&mut b, &d, &c, GbButton::A); // living active member
        assert!(!b.item_party_used); assert!(b.item_party_line.is_some());
        assert_eq!(b.bag.count(item), 2); assert_eq!(b.battle_turn, turn);
        tap(&mut b, &d, &c, GbButton::B); // clear refusal, keep chooser
        assert!(b.item_party.is_some() && b.item_party_line.is_none());
        for _ in 0..3 { tap(&mut b, &d, &c, GbButton::Down); }
        tap(&mut b, &d, &c, GbButton::A); // egg
        assert!(!b.item_party_used); assert_eq!(b.party[3].hp, 0);
        assert!(b.item_party_line.is_none(), "original Egg rejection is SE_FAILURE without a message");
        assert_eq!(b.pending_sfx.last().map(|event| event.id), Some(26));
        tap(&mut b, &d, &c, GbButton::A); tap(&mut b, &d, &c, GbButton::B);
        assert!(b.item_party.is_none()); assert!(matches!(b.phase, BattlePhase::BagMenu));
        assert_eq!(b.bag.count(item), 2); assert_eq!(b.battle_turn, turn);
        assert_eq!(b.enemy.moves[0].1, pp); assert_eq!(b.party[1].hp, 0); assert_eq!(b.party[2].hp, 0);
    }
}

#[test]
fn revive_party_cursor_uses_original_side_memory_and_cancel_button() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut b = board(&d, "REVIVE"); open_item(&mut b, &d, &c);
    for _ in 0..2 { tap(&mut b, &d, &c, GbButton::Down); }
    assert_eq!(b.item_party.as_ref().unwrap().1, 2);
    tap(&mut b, &d, &c, GbButton::Left);
    assert_eq!(b.item_party.as_ref().unwrap().1, 0);
    tap(&mut b, &d, &c, GbButton::Right);
    assert_eq!(b.item_party.as_ref().unwrap().1, 2, "right restores last selected side row");
    tap(&mut b, &d, &c, GbButton::Left); tap(&mut b, &d, &c, GbButton::Up);
    assert_eq!(b.item_party.as_ref().unwrap().1, 7, "native SLOT_CANCEL");
    tap(&mut b, &d, &c, GbButton::A);
    assert!(b.item_party.is_none()); assert_eq!(b.bag.count("REVIVE"), 2);
    assert_eq!(b.party[1].hp, 0); assert_eq!(b.party[2].hp, 0);
}
