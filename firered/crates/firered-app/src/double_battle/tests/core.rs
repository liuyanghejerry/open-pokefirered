//! Shared fixtures and feature groups for `tests`.

use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn battler(dex: &Pokedex, species: &str, level: u8, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(dex, species, level, moves);
    m.speed = speed;
    m.max_hp = 200;
    m.hp = 200;
    m
}

fn setup() -> DoubleBattle {
    let d = dex();
    let player = vec![
        battler(&d, "CHARMANDER", 30, &["SCRATCH", "EARTHQUAKE", "HELPING_HAND", "GROWL"], 999),
        battler(&d, "SQUIRTLE", 30, &["TACKLE", "BUBBLE", "TAIL_WHIP", "SWORDS_DANCE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            battler(&d, "MEOWTH", 24, &["TACKLE"], 10),
            battler(&d, "RATTATA", 24, &["SCRATCH"], 20),
        ],
        42,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

fn ability_setup(d: &Pokedex, c: &TypeChart, seed: u32) -> DoubleBattle {
    let player = vec![
        battler(d, "CHARMANDER", 30, &["SCRATCH", "GROWL", "FISSURE"], 100),
        battler(d, "SQUIRTLE", 30, &["TACKLE", "TAIL_WHIP", "TAKE_DOWN"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            battler(d, "MEOWTH", 24, &["TACKLE"], 10),
            battler(d, "RATTATA", 24, &["SCRATCH"], 20),
        ],
        seed,
    );
    settle_intro(&mut b, d, c);
    b
}

// ── M518: the weather family, the drain guard, PP ────────────────────────

/// A doubles battle built from chosen mons: the entry abilities fire
/// inside `new_trainer`, so the caller tunes the rosters first.
fn doubles_with(
    d: &Pokedex,
    c: &TypeChart,
    player: Vec<Mon>,
    enemy: Vec<Mon>,
    seed: u32,
) -> DoubleBattle {
    let mut b = DoubleBattle::new_trainer(
        d, &player, "YOUNG_COUPLE_GIA_JES", "GIA & JES", 20, enemy, seed,
    );
    settle_intro(&mut b, d, c);
    b
}

#[path = "core/ability_effects.rs"]
mod ability_effects;
#[path = "core/animation.rs"]
mod animation;
#[path = "core/audio.rs"]
mod audio;
#[path = "core/bag.rs"]
mod bag;
#[path = "core/combat_effects.rs"]
mod combat_effects;
#[path = "core/strike_effects.rs"]
mod strike_effects;
#[path = "core/damage.rs"]
mod damage;
#[path = "core/entry.rs"]
mod entry;
#[path = "core/experience.rs"]
mod experience;
#[path = "core/future_attacks.rs"]
mod future_attacks;
#[path = "core/held_items.rs"]
mod held_items;
#[path = "core/interception.rs"]
mod interception;
#[path = "core/menu.rs"]
mod menu;
#[path = "core/messages.rs"]
mod messages;
#[path = "core/move_rules.rs"]
mod move_rules;
#[path = "core/multi_hit.rs"]
mod multi_hit;
#[path = "core/party.rs"]
mod party;
#[path = "core/pp_and_locks.rs"]
mod pp_and_locks;
#[path = "core/render.rs"]
mod render;
#[path = "core/residuals.rs"]
mod residuals;
#[path = "core/status.rs"]
mod status;
#[path = "core/summary.rs"]
mod summary;
#[path = "core/turn_order.rs"]
mod turn_order;
