//! Shared fixtures and feature groups for `tests_deferred_double_faints`.

use super::*;

fn mon(d: &Pokedex, species: &str, mv: &str, speed: u16) -> Mon {
    let mut m = Mon::new(d, species, 40, &[mv]);
    m.hp = 500;
    m.max_hp = 500;
    m.speed = speed;
    m.moves[0].1 = 40;
    m
}

fn fixture() -> DoubleBattle {
    let d = Pokedex::load();
    let player = vec![mon(&d, "CHARMANDER", "SWIFT", 10), mon(&d, "SQUIRTLE", "SPLASH", 100),
        mon(&d, "PIDGEY", "SWIFT", 50), mon(&d, "SLAKING", "SWIFT", 40)];
    let mut b = DoubleBattle::new_trainer(&d, &player, "YOUNG_COUPLE_GIA_JES", "GIA & JES", 20,
        vec![mon(&d, "MEOWTH", "SWIFT", 999), mon(&d, "RATTATA", "SPLASH", 200)], 23);
    settle_intro(&mut b, &d, &TypeChart::load());
    b
}

fn turn(b: &mut DoubleBattle, left: &str) {
    let d = Pokedex::load();
    let c = TypeChart::load();
    b.phase = DPhase::Choose { slot: 0 };
    b.choose_action(&d, &c, 0, left, 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
}

fn harmless_foes(b: &mut DoubleBattle) {
    for foe in &mut b.enemy {
        foe.mon.moves = vec![("SPLASH".into(), 40)];
        foe.restore_party_moves(&foe.mon.moves.clone());
        foe.mon.ability = None;
    }
}

fn assist_action(side: Side) -> Action {
    Action { side, slot: 0, move_name: "ASSIST".into(), target: 0,
        target_side: side.other(), is_switch: false, is_item: false, item: None }
}

fn copied_mimic() -> DoubleBattle {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    harmless_foes(&mut b);
    let mut actor = mon(&d, "SMEARGLE", "MIMIC", 50); actor.moves[0].1 = 10;
    b.player[0] = DoubleBattler::new(actor.clone()); b.player_party[0] = actor;
    b.enemy[0].mon.ability = Some("PRESSURE".into());
    b.enemy[0].last_move = Some("SURF".into());
    let mut a = assist_action(Side::Player); a.move_name = "MIMIC".into();
    b.execute_action(&d, &c, &a);
    b
}

#[path = "replacement_flow/ability_effects.rs"]
mod ability_effects;
#[path = "replacement_flow/animation.rs"]
mod animation;
#[path = "replacement_flow/audio.rs"]
mod audio;
#[path = "replacement_flow/bag.rs"]
mod bag;
#[path = "replacement_flow/combat_effects.rs"]
mod combat_effects;
#[path = "replacement_flow/copy_moves.rs"]
mod copy_moves;
#[path = "replacement_flow/damage.rs"]
mod damage;
#[path = "replacement_flow/faints.rs"]
mod faints;
#[path = "replacement_flow/held_items.rs"]
mod held_items;
#[path = "replacement_flow/menu.rs"]
mod menu;
#[path = "replacement_flow/multi_hit.rs"]
mod multi_hit;
#[path = "replacement_flow/outcome.rs"]
mod outcome;
#[path = "replacement_flow/party.rs"]
mod party;
#[path = "replacement_flow/pp_and_locks.rs"]
mod pp_and_locks;
#[path = "replacement_flow/render.rs"]
mod render;
#[path = "replacement_flow/status.rs"]
mod status;
