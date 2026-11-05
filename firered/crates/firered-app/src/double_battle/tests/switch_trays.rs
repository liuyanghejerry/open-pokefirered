use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
    let mut m = Mon::new(&dex(), species, level, moves);
    m.speed = 50;
    m.max_hp = 200;
    m.hp = 200;
    m
}

/// A board parked on slot 0's action menu with a third mon on the bench,
/// so a switch is possible.
fn at_menu() -> DoubleBattle {
    let d = dex();
    let c = TypeChart::load();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
            mon("SQUIRTLE", 6, &["TACKLE", "TAIL_WHIP"]),
            mon("PIDGEY", 6, &["TACKLE", "SAND_ATTACK"]),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            mon("NIDORAN_M", 24, &["TACKLE"]),
            mon("NIDORAN_F", 24, &["TACKLE"]),
        ],
        7,
    );
    settle_intro(&mut b, &d, &c);
    for _ in 0..400 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
    b
}

/// PlayerHandleDrawPartyStatusSummary immediately ACKs the switching flag.
/// The standalone rule path must not fabricate a visible player tray either.
#[test]
fn a_player_switch_does_not_create_a_party_tray() {
    let d = dex();
    let c = TypeChart::load();
    let mut b = at_menu();
    assert!(b.party_tray.is_none(), "no tray at the menu");
    b.choose_switch(&d, &c, 0, 2);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b.party_tray.is_none(), "player switch controller skips the tray");
    assert_eq!(b.player[0].mon.display_name(), "PIDGEY");
}

#[test]
fn forced_switch_and_baton_pass_have_no_summary_commands() {
    let d = dex();
    for baton in [false, true] {
        let mut b = at_menu();
        if baton { assert!(b.baton_pass_switch(Side::Player, 0, &d)); }
        else { b.force_switch(Side::Player, 0, &d); }
        assert!(b.party_tray.is_none());
        assert_eq!(b.player[0].mon.display_name(), "PIDGEY");
    }
}
