use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn at(steps: &[Step], needle: &str) -> usize {
    steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.contains(needle)))
        .unwrap_or_else(|| panic!("no {needle:?} among {} steps", steps.len()))
}

fn residual_at(steps: &[Step], is_player: bool) -> usize {
    steps
        .iter()
        .position(|s| matches!(s, Step::Residual { is_player: p, .. } if *p == is_player))
        .unwrap_or_else(|| panic!("no residual for player={is_player}"))
}

fn test_battle(seed: u32) -> Battle {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH", "TACKLE"])];
    Battle::new(&d, party, "PIDGEOT", 28, seed)
}

/// ① The battler chain runs per battler, not per effect: the player's
/// poison tick sits *before* the enemy's LEFTOVERS when the player moves
/// first, and after it when the enemy does (ENDTURN_ITEMS1 belongs to the
/// enemy's own chain, ENDTURN_POISON to the player's).
#[test]
fn poison_and_leftovers_follow_the_strike_order() {
    // Player first: poison (its own chain) then the enemy's leftovers.
    let mut b = test_battle(11);
    b.player.speed = 999;
    b.enemy.speed = 1;
    b.player_status = StatusCondition::Poison;
    b.enemy.held_item = Some("LEFTOVERS".into());
    b.enemy.hp = b.enemy.max_hp / 2;
    let steps = b.plan_turn(&dex(), &chart(), "TACKLE");
    let (p, l) = (residual_at(&steps, true), at(&steps, "LEFTOVERS"));
    assert!(p < l, "player first: poison at {p} should beat leftovers at {l}");
    // Enemy first: the enemy's chain (leftovers) runs first.
    let mut b = test_battle(11);
    b.player.speed = 1;
    b.enemy.speed = 999;
    b.player_status = StatusCondition::Poison;
    b.enemy.held_item = Some("LEFTOVERS".into());
    b.enemy.hp = b.enemy.max_hp / 2;
    let steps = b.plan_turn(&dex(), &chart(), "TACKLE");
    let (l, p) = (at(&steps, "LEFTOVERS"), residual_at(&steps, true));
    assert!(l < p, "enemy first: leftovers at {l} should beat poison at {p}");
}

/// ② Inside one battler's chain, LEECH_SEED comes before POISON
/// (ENDTURN_LEECH_SEED, then ENDTURN_POISON at :722-741) — the seed's sap
/// lands before the poison tick on the same mon.
#[test]
fn leech_seed_precedes_poison_in_the_chain() {
    let mut b = test_battle(12);
    b.player.speed = 999;
    b.player_seeded = true;
    b.player_status = StatusCondition::Poison;
    let steps = b.plan_turn(&dex(), &chart(), "TACKLE");
    let seed = steps
        .iter()
        .position(|s| matches!(s, Step::SeedDrain { is_player: true, .. }))
        .expect("the seed drains");
    let p = residual_at(&steps, true);
    assert!(seed < p, "leech seed at {seed} should beat poison at {p}");
}

/// ③ RAIN_DISH is an ENDTURN_ABILITIES item and LEFTOVERS an ENDTURN_ITEMS1
/// one, so for the same battler the rain heal comes first.
#[test]
fn rain_dish_heals_before_leftovers() {
    let mut b = test_battle(13);
    b.player.speed = 999;
    b.player.ability = Some("RAIN_DISH".into());
    b.player.held_item = Some("LEFTOVERS".into());
    b.player.hp = b.player.max_hp / 2;
    b.weather = 1;
    b.weather_turns = 5;
    let steps = b.plan_turn(&dex(), &chart(), "TACKLE");
    let (r, l) = (at(&steps, "RAIN DISH"), at(&steps, "LEFTOVERS"));
    assert!(r < l, "rain dish at {r} should beat leftovers at {l}");
}

/// ④ WISH is the *field* pass (ENDTURN_WISH), so its payout lands before
/// any battler's chain — including LEFTOVERS.
#[test]
fn wish_pays_out_before_leftovers() {
    let mut b = test_battle(14);
    b.player.speed = 999;
    b.player.held_item = Some("LEFTOVERS".into());
    b.player.hp = b.player.max_hp / 2;
    b.player_wish = 1; // the counter that pays out this turn
    let steps = b.plan_turn(&dex(), &chart(), "TACKLE");
    let (w, l) = (at(&steps, "came true!"), at(&steps, "LEFTOVERS"));
    assert!(w < l, "wish at {w} should beat leftovers at {l}");
}
