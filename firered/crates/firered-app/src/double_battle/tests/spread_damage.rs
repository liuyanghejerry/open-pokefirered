use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(&dex(), species, 40, moves);
    m.speed = speed;
    m.max_hp = 200;
    m.hp = 200;
    m
}

fn session() -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["SCRATCH", "SURF"], 200),
        strong("SQUIRTLE", &["TACKLE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        7,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// TARGET_BOTH (SURF): both foes take the hit, the ally stays clean —
/// unlike TARGET_FOES_AND_ALLY (EARTHQUAKE), which also catches the
/// ally. The ally is made a Ghost here so the foes' TACKLE cannot touch
/// it: the only move that could is SURF itself.
#[test]
fn surf_sweeps_both_foes_without_ally() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[1] = DoubleBattler::new(strong("GASTLY", &["TACKLE"], 90));
    let f0 = b.enemy[0].mon.hp;
    let f1 = b.enemy[1].mon.hp;
    let ally = b.player[1].mon.hp;
    b.choose_action(&d, &c, 0, "SURF", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b.enemy[0].mon.hp < f0 && b.enemy[1].mon.hp < f1, "both hit");
    assert_eq!(b.player[1].mon.hp, ally, "ally untouched by TARGET_BOTH");
}

/// Status-move type immunity: THUNDER_WAVE can't paralyze a GROUND
/// foe (CanParalyzeType), and the powder rule keeps Grass immune.
#[test]
fn status_moves_honor_type_immunity() {
    let d = dex();
    let c = chart();
    // GROUND foe: THUNDER_WAVE fizzles.
    let mut b = session();
    b.enemy[0].mon.type_ids = vec![d.type_id("TYPE_GROUND").unwrap()];
    b.player[0].mon.moves = vec![("THUNDER_WAVE".to_string(), 15)];
    b.choose_action(&d, &c, 0, "THUNDER_WAVE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    let db = b;
    assert!(db
        .messages
        .iter()
        .any(|m| m.contains("It doesn't affect")));
    // GRASS foe: powders fizzle too.
    let mut b2 = session();
    b2.enemy[0].mon.type_ids = vec![d.type_id("TYPE_GRASS").unwrap()];
    b2.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
    b2.player[0].mon.moves = vec![("SLEEP_POWDER".to_string(), 15)];
    b2.player[1].mon.moves = vec![("TACKLE".to_string(), 35)];
    b2.choose_action(&d, &c, 0, "SLEEP_POWDER", 0);
    b2.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(
        !matches!(b2.enemy[0].status, StatusCondition::Sleep(_)),
        "grass shrugs off powder"
    );
}

/// Manual replacement (PKMN): the bench member enters at the slot's
/// turn-order position, and finish writes the active state back to
/// the right party index.
#[test]
fn manual_switch_consumes_turn_and_writes_back() {
    let d = dex();
    let c = chart();
    let mut b = session();
    // A damaged third mon waits on the bench (party index 2).
    let mut reserve = strong("PIKACHU", &["THUNDER_SHOCK"], 50);
    reserve.hp = 80;
    b.player_party.push(reserve);
    // The lead is nearly out (the *live* battler — the party row is what
    // the switch copies back into, M545) and steps aside.
    b.player[0].mon.hp = 1;
    b.choose_switch(&d, &c, 0, 2); // slot 0's turn consumed
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    // Both enemies faster than nothing — the switch is slot 0's turn:
    // PIKACHU is in, CHARMANDER preserved at 1 HP on the party.
    assert_eq!(b.player[0].mon.species, "PIKACHU");
    assert_eq!(b.slot_party_index[0], 2);
    // Original STRINGID_RETURNMON / STRINGID_SWITCHINMON text.
    assert!(b.messages.iter().any(|m| m == "CHARMANDER, that's enough!\nCome back!"));
    assert!(b.messages.iter().any(|m| m == "Go! PIKACHU!"));
    assert_eq!(
        b.player_party[0].hp, 1,
        "the outgoing lead's party row took the live HP (M545's sync)"
    );
    // M435: the move list's PP/type cache followed the switch (the
    // refresh resolve_turn runs), so FIGHT shows PIKACHU's own move.
    let shock = d.move_("THUNDER_SHOCK").unwrap();
    assert_eq!(
        b.move_info[0],
        vec![(shock.pp, shock.move_type.clone())],
        "the slot's move info refreshed to the replacement"
    );
}

#[test]
fn pp_window_refreshes_both_live_slots_with_bonuses() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("TACKLE".into(), 45)];
    b.player[0].mon.pp_ups[0] = 3;
    b.player[1].mon.moves = vec![("RECOVER".into(), 21)];
    b.player[1].mon.pp_ups[0] = 1;
    b.refresh_move_info(&d);
    assert_eq!(b.move_info[0][0].0, 56);
    assert_eq!(b.move_info[1][0].0, 24);
    // The switch path refreshes the live replacement's own bonus slots.
    let mut reserve = Mon::new(&d, "PIKACHU", 50, &["THUNDER_SHOCK"]);
    reserve.pp_ups[0] = 2;
    b.player_party.push(reserve);
    b.choose_switch(&d, &c, 0, 2);
    b.choose_action(&d, &c, 1, "RECOVER", 1);
    assert_eq!(b.player[0].mon.species, "PIKACHU");
    assert_eq!(b.move_info[0][0].0, 42);
}

#[test]
fn critical_hits_double_damage() {
    let d = dex();
    let c = chart();
    // SLASH's high-crit effect + searched seed → crit fires. Slot 1
    // aims at the OTHER foe so the HP deltas stay attributable, and
    // the crit must sit right after the SLASH message.
    for seed in 0..200u32 {
        let player = vec![
            strong("CHARMANDER", &["SLASH"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 0),
                strong("RATTATA", &["TACKLE"], 0),
            ],
            seed,
        );
    let c = chart();
    settle_intro(&mut b, &d, &c);
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "SLASH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let msgs = b.messages.clone();
        let slash_pos = msgs.iter().position(|m| m.contains("used SLASH"));
        let crit_after = slash_pos
            .and_then(|i| msgs.get(i + 1))
            .map(|m| m == "A critical hit!")
            .unwrap_or(false);
        if crit_after {
            let dealt = before - b.enemy[0].mon.hp;
            let mv = d.move_("SLASH").unwrap();
            let (base, _) = calc_damage_ctx(
                &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
                &b.enemy[0].mon, &b.enemy[0].stages, mv,
            );
            assert_within_spread(dealt as u32, base as u32 * 2, "crit doubles the roll");
            return;
        }
    }
    panic!("no crit found in 200 seeds — crit roll broken?");
}
