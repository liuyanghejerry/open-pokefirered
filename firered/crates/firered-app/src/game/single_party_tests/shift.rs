//! Actual ReadKeys, native paragraph/YES-NO, party and Reshow callbacks.
use super::*;

fn progress(g: &mut FireRedGame, ready: impl Fn(&FireRedGame) -> bool) {
    for frame in 0..20000 {
        if ready(g) {
            return;
        }
        let picking = g.battle.as_ref().unwrap().single_party_debug().is_some();
        step(g, (!picking && frame % 2 == 0).then_some(GbButton::A));
    }
    panic!(
        "Game SHIFT stalled: {:?}",
        g.battle.as_ref().unwrap().single_replacement_debug()
    );
}

#[test]
fn single_game_shift_pages_wait_for_new_keys_and_yes_no_cancel_return_to_the_same_turn() {
    for response in ["yes", "no", "cancel"] {
        let mut g = fixture_with_moves(true, &["TACKLE"]);
        opening(&mut g);
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        progress(&mut g, |g| {
            g.battle
                .as_ref()
                .unwrap()
                .single_replacement_debug()
                .is_some_and(|r| r["reason"] == "ShiftOffer")
        });
        let old_enemy = g.battle.as_ref().unwrap().enemy.species.clone();
        let old_pp = g.battle.as_ref().unwrap().player.moves[0].1;
        // Hold A through Print/Reset. It may accelerate the printer, never
        // acknowledge the paragraph or implicitly accept the YES selection.
        let mut held = InputState::new();
        held.press(GbButton::A);
        for _ in 0..500 {
            g.update(&held);
            held.begin_frame();
        }
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.native_text_debug().unwrap()["waiting_new_ab"], true);
        assert_eq!(
            b.single_replacement_debug().unwrap()["decision"]["phase"],
            "Reset"
        );
        assert_eq!(b.enemy.hp, 0);
        capture_single_switch(&mut g, "shift-announcement");
        step(&mut g, None);
        tap(&mut g, GbButton::A);
        progress(&mut g, |g| {
            g.battle
                .as_ref()
                .unwrap()
                .single_replacement_debug()
                .is_some_and(|r| r["decision"]["phase"] == "Input")
        });
        capture_single_switch(&mut g, "shift-question");
        if response == "no" {
            tap(&mut g, GbButton::Down);
            tap(&mut g, GbButton::A);
        } else {
            tap(&mut g, GbButton::A);
            progress(&mut g, |g| {
                g.battle
                    .as_ref()
                    .unwrap()
                    .single_party_debug()
                    .is_some_and(|p| p["phase"] == "Picking")
            });
            assert_eq!(state(&g)["purpose"], "Shift");
            if response == "cancel" {
                tap(&mut g, GbButton::B);
            } else {
                select(&mut g, 1);
                tap(&mut g, GbButton::A);
                capture_single_switch(&mut g, "shift-party-actions");
                tap(&mut g, GbButton::A);
            }
            // Until the real hardware fade hands the choice back, both
            // battle records still describe the previous participants.
            for _ in 0..2400 {
                let b = g.battle.as_ref().unwrap();
                if b.single_party_debug().is_none() {
                    break;
                }
                assert_eq!(b.player.species, "CHARMANDER");
                assert_eq!(b.enemy.species, old_enemy);
                assert_eq!(b.enemy.hp, 0);
                step(&mut g, None);
            }
            assert!(g.battle.as_ref().unwrap().single_party_debug().is_none());
        }
        progress(&mut g, |g| {
            g.battle.as_ref().unwrap().debug_phase() == "menu"
        });
        let b = g.battle.as_ref().unwrap();
        assert_ne!(b.enemy.species, old_enemy);
        assert_eq!(
            b.player.species,
            if response == "yes" {
                "SQUIRTLE"
            } else {
                "CHARMANDER"
            }
        );
        assert!(b
            .enemy
            .moves
            .iter()
            .all(|(name, pp)| *pp == g.pokedex.move_(name).unwrap().pp));
        capture_single_switch(&mut g, &format!("shift-return-{response}"));
        open(&mut g);
        let menu = state(&g);
        let outgoing = menu["party"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["species"] == "CHARMANDER")
            .unwrap();
        assert_eq!(
            outgoing["moves"][0][1], old_pp,
            "no additional selected action"
        );
    }
}
