//! Copy moves regression tests.

use super::*;

#[test]
fn sketch_rules_use_full_pp_and_allow_mimic_and_metronome() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for copied in ["MIMIC", "METRONOME", "TACKLE", "SURF"] {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "SMEARGLE", "SKETCH", 40));
        b.player_party[0] = b.player[0].mon.clone();
        b.enemy[0].last_printed_move = Some(copied.into());
        let mut a = assist_action(Side::Player); a.move_name = "SKETCH".into();
        b.execute_action(&d, &c, &a);
        let expected = (copied.to_string(), d.move_(copied).unwrap().pp);
        assert_eq!(b.player[0].mon.moves[0], expected);
        assert_eq!(b.player_party[0].moves[0], expected, "permanent party write is immediate");
        assert_eq!(b.player[0].party_moves[0], expected);
    }
    let mut blocked = fixture(); blocked.player[0] = DoubleBattler::new(mon(&d, "SMEARGLE", "SKETCH", 40));
    blocked.enemy[0].last_printed_move = Some("EMBER".into()); blocked.enemy[0].sub_hp = 1;
    let mut a = assist_action(Side::Player); a.move_name = "SKETCH".into();
    blocked.execute_action(&d, &c, &a);
    assert!(blocked.player[0].sketched.is_none());
    for copied in ["SKETCH", "STRUGGLE", "NONE"] {
        let mut b = fixture(); b.player[0] = DoubleBattler::new(mon(&d, "SMEARGLE", "SKETCH", 40));
        b.enemy[0].last_printed_move = Some(copied.into());
        let mut a = assist_action(Side::Player); a.move_name = "SKETCH".into();
        b.execute_action(&d, &c, &a);
        assert!(b.player[0].sketched.is_none());
        assert!(b.messages.iter().any(|m| m == "But it failed!"));
    }
}
