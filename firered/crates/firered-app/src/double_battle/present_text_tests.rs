//! Real queued Present actions produce these bytes in the actual native
//! Message window. Goldens use frozen original C literals + original charmap,
//! with declared name/item placeholders, never the Rust production encoder.
use super::*;

fn seed_for(id: u16) -> u32 {
    if matches!(id, 153 | 303 | 221 | 26 | 27) {
        return 1527;
    }
    (0..1_000_000)
        .find(|seed| {
            let mut r = EncounterRng::from_native_state(*seed);
            let accuracy = r.next(100) + 1;
            if id == 23 {
                return accuracy > 90;
            }
            if accuracy > 90 {
                return false;
            }
            let choice = r.next(256);
            if matches!(id, 75 | 76) {
                return choice >= 204;
            }
            choice < 102 && (id != 217 || r.next(16) == 0)
        })
        .unwrap()
}
fn real_raw_case(id: u16) {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let make = |species, moves: &[&str]| {
        let mut m = Mon::new(&d, species, 37, moves);
        m.hp = 1000;
        m.max_hp = 1000;
        m.speed = 200;
        m.attack = 103;
        m.defense = 73;
        m.ability = None;
        m.held_item = None;
        m.traded = false;
        m
    };
    let mut victim = make(
        if id == 221 {
            "RHYHORN"
        } else if matches!(id, 26 | 27) {
            "GENGAR"
        } else {
            "RATTATA"
        },
        &["SPLASH"],
    );
    if matches!(id, 26 | 27) {
        victim.nickname = "RATTATA".into();
    }
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            make("DELIBIRD", &["PRESENT"]),
            make("CLEFABLE", &["SPLASH"]),
        ],
        "TEST",
        "TEST",
        0,
        vec![victim, make("MEOWTH", &["SPLASH"])],
        41,
    );
    settle_intro(&mut b, &d, &c);
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    if id == 24 {
        b.enemy[0].protected = true;
    }
    if id == 26 {
        b.enemy[0].mon.ability = Some("WONDER_GUARD".into());
    }
    if matches!(id, 153 | 303) {
        b.enemy[0].mon.hp = 1;
    }
    if id == 153 {
        b.enemy[0].endured = true;
    }
    if id == 303 {
        b.enemy[0].mon.held_item = Some("FOCUS_BAND".into());
    }
    if id == 75 {
        b.enemy[0].mon.hp = 100;
    }
    let actions = std::array::from_fn(|n| {
        let (side, slot) = battler_at(n);
        Action {
            side,
            slot,
            move_name: if n == 0 { "PRESENT" } else { "SPLASH" }.into(),
            target: if n == 0 { 0 } else { slot },
            target_side: if n == 0 { Side::Enemy } else { side },
            is_switch: false,
            is_item: false,
            item: None,
        }
    });
    b.messages.clear();
    b.phase = DPhase::Resolve;
    b.last_order = [0, 1, 2, 3];
    b.turn_priority = [0; 4];
    b.selected_move_slots = [Some(0); 4];
    b.rng = EncounterRng::from_native_state(seed_for(id));
    b.continue_turn(&d, &c, actions, [0, 1, 2, 3], 0);
    let frozen: Vec<serde_json::Value> =
        include_str!("../../../../assets/recreation-battle-pp/present-text-native/trace.jsonl")
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
    assert_eq!(frozen.len(), 12);
    let expected = |id: u16| {
        frozen.iter().find(|r| r["id"] == id).unwrap()["raw"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u8)
            .collect::<Vec<_>>()
    };
    let mut used = false;
    let mut result = false;
    for _ in 0..5000 {
        if let Some((actual, raw)) = b.test_present_raw_message() {
            if actual == 4 {
                assert_eq!(raw, expected(4), "original used payload");
                used = true;
            }
            if actual == id {
                assert_eq!(raw, expected(id), "actual native Message id{id}");
                result = true;
                break;
            }
        }
        let input = InputState::new();
        assert!(b.update_ui(&d, &c, &input));
        b.native_present_text_printer(&input, false);
    }
    assert!(
        used && result,
        "actual queued action failed to print original id{id}: {:?}",
        b.double_present_projection()
    );
}

#[test]
fn actual_endure_and_focus_band_raw_preserve_native_prefix_case_linebreak_and_last_item() {
    for id in [153, 303] {
        real_raw_case(id);
    }
}
#[test]
fn actual_resisted_present_raw_uses_the_single_native_ellipsis_glyph() {
    real_raw_case(221);
}
#[test]
fn remaining_reachable_native_present_payloads_match_original_literal_charmap_bytes() {
    // Normal has no native super-effective matchup;222 remains source-only.
    for id in [23, 24, 26, 27, 75, 76, 217] {
        real_raw_case(id);
    }
}
