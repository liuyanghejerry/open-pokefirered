//! Voluntary party entry, native action/refusal windows, cancellation and the
//! delayed ChoosePokemon response. Only Game input after declared setup.
use super::party_icons::{encounter, tap};
use super::*;

fn state(g: &FireRedGame) -> serde_json::Value {
    g.double_battle
        .as_ref()
        .unwrap()
        .required_party_debug()
        .unwrap()
}

fn wait(g: &mut FireRedGame, condition: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..1600 {
        if condition(g) {
            return;
        }
        g.update(&InputState::new());
    }
    panic!(
        "party callback did not finish: {}",
        g.double_battle.as_ref().unwrap().studio_snapshot()
    );
}

fn enter_battle(g: &mut FireRedGame) {
    for frame in 0..20_000 {
        if g.double_battle.as_ref().unwrap().debug_phase() == "choose0" {
            return;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    panic!("opening did not release action input");
}

fn open(g: &mut FireRedGame) {
    if g.double_battle.as_ref().unwrap().cursor == 0 {
        tap(g, GbButton::Down);
    }
    assert_eq!(g.double_battle.as_ref().unwrap().cursor, 2);
    tap(g, GbButton::A);
    assert!(state(g)["selected"].is_null());
    wait(g, |g| state(g)["phase"] == "Picking");
    assert_eq!(state(g)["backgrounds"]["menus"]["shift"], true);
}

fn select(g: &mut FireRedGame, target: usize) {
    for _ in 0..8 {
        let cursor = g.double_battle.as_ref().unwrap().cursor;
        if cursor == target {
            return;
        }
        tap(
            g,
            if cursor < target {
                GbButton::Down
            } else {
                GbButton::Up
            },
        );
    }
    panic!("unreachable party slot {target}");
}

fn choose_shift(g: &mut FireRedGame, target: usize) {
    select(g, target);
    tap(g, GbButton::A);
    assert_eq!(
        state(g)["backgrounds"]["menus"]["action"],
        serde_json::json!([0, 0])
    );
    tap(g, GbButton::A);
}

fn capture(g: &mut FireRedGame, name: &str) {
    let before = g.double_battle.as_ref().unwrap().studio_snapshot();
    let rng = (g.rng.state(), g.rng.calls());
    assert_eq!(raster(g), raster(g));
    assert_eq!(g.double_battle.as_ref().unwrap().studio_snapshot(), before);
    assert_eq!((g.rng.state(), g.rng.calls()), rng);
    if let Ok(path) = std::env::var("FIRERED_SWITCH_PARTY_CAPTURE") {
        let path = std::path::Path::new(&path);
        std::fs::create_dir_all(path).unwrap();
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        g.draw(&mut fb);
        fb.save_png(&path.join(format!("{name}.png"))).unwrap();
    }
}

fn acknowledge(g: &mut FireRedGame, expected: &str, page_clear: bool) {
    assert_eq!(state(g)["refusal"], true);
    assert_eq!(
        g.double_battle.as_ref().unwrap().bench_msg.as_deref(),
        Some(expected)
    );
    let mut input = InputState::new();
    input.press(GbButton::A);
    for _ in 0..1600 {
        g.update(&input);
        input.begin_frame();
        if state(g)["backgrounds"]["menus"]["printer"]["waiting_new_ab"] == true {
            break;
        }
    }
    assert_eq!(
        state(g)["backgrounds"]["menus"]["printer"]["waiting_new_ab"],
        true
    );
    let raw = state(g)["backgrounds"]["menus"]["printer"]["raw"].clone();
    let ending = if page_clear {
        vec![serde_json::json!(251), serde_json::json!(255)]
    } else {
        vec![
            serde_json::json!(252),
            serde_json::json!(9),
            serde_json::json!(255),
        ]
    };
    assert!(raw.as_array().unwrap().ends_with(&ending));
    for _ in 0..12 {
        g.update(&input);
        input.begin_frame();
    }
    assert_eq!(
        state(g)["refusal"],
        true,
        "held A must not dismiss the refusal"
    );
    if page_clear {
        capture(g, "ability-refusal");
    }
    input.release(GbButton::A);
    g.update(&input);
    input.begin_frame();
    input.press(GbButton::B);
    g.update(&input);
    wait(g, |g| state(g)["refusal"] == false);
    assert_eq!(state(g)["backgrounds"]["menus"]["prompt"], "Choose");
    assert!(state(g)["action_cursor"].is_null());
}

#[test]
fn repeated_switches_keep_the_previous_party_order_through_summary_and_cancel() {
    let mut g = encounter();
    for mon in &mut g.party {
        mon.hp = 100;
        mon.is_egg = false;
        mon.status = Some(StatusCondition::None);
        mon.held_item = None;
        mon.moves = vec![("SPLASH".into(), 40)];
    }
    let enemies = g.double_battle.as_ref().unwrap().enemy.each_ref().map(|b| b.mon.clone());
    g.double_battle = Some(Box::new(DoubleBattle::new_trainer_shared(
        &g.pokedex, &g.party, "PARTY_ORDER", "TRAINER", 1, enemies.to_vec(), &mut g.rng,
    )));
    let species: Vec<_> = g.party.iter().map(|m| m.species.clone()).collect();
    enter_battle(&mut g);
    let mut expected = vec![0, 1, 2, 3, 4, 5];
    let mut before_install = std::collections::HashSet::new();
    for (turn, (incoming, after)) in [
        ([2, 3], [2, 3, 0, 1, 4, 5]),
        ([4, 5], [4, 5, 0, 1, 2, 3]),
        ([0, 1], [0, 1, 4, 5, 2, 3]),
    ].into_iter().enumerate() {
        for (slot, physical) in incoming.into_iter().enumerate() {
            open(&mut g);
            assert_eq!(g.double_battle.as_ref().unwrap().bench_order(), expected);
            let row = expected.iter().position(|&id| id == physical).unwrap();
            choose_shift(&mut g, row);
            assert_eq!(state(&g)["selected"], physical);
            wait(&mut g, |g| g.double_battle.as_ref().unwrap().required_party_debug().is_none());
            if slot == 0 {
                let b = g.double_battle.as_ref().unwrap();
                assert_eq!(b.debug_phase(), "choose1");
                assert_eq!(b.bench_order(), expected, "selection alone does not commit an order");
            }
        }
        for frame in 0..20_000 {
            let b = g.double_battle.as_ref().unwrap();
            if let Some(r) = b.native_replacement_debug() {
                assert_eq!(r["reason"], "Switch");
                let slot = r["target"].as_u64().unwrap() as usize / 2;
                match r["phase"].as_str().unwrap() {
                    "SwitchOutAbility" | "Return" | "WaitReturn" | "DrawSummary" | "SelectIncoming" => {
                        assert_eq!(b.bench_order()[slot], b.slot_party_index[slot]);
                    }
                    "GetData" | "DataUpdate" => {
                        assert_eq!(b.bench_order()[slot], incoming[slot]);
                        assert_ne!(b.slot_party_index[slot], incoming[slot]);
                        before_install.insert((turn, slot));
                    }
                    _ => {}
                }
            }
            if b.turn as usize == turn + 1 && b.debug_phase() == "choose0" { break; }
            let mut input = InputState::new();
            if frame % 2 == 0 { input.press(GbButton::A); }
            g.update(&input);
        }
        let b = g.double_battle.as_ref().unwrap();
        assert_eq!(b.turn as usize, turn + 1);
        assert_eq!(b.slot_party_index, incoming);
        assert_eq!(b.bench_order(), after);
        expected = after.to_vec();
    }
    assert_eq!(before_install.len(), 6, "each script swaps order before GetMonData");
    open(&mut g);
    select(&mut g, 2); // physical slot 4, not the sorted reserve slot 2
    tap(&mut g, GbButton::A);
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A);
    wait(&mut g, |g| g.double_battle.as_ref().unwrap().debug_phase() == "summary");
    assert_eq!(g.double_battle.as_ref().unwrap().bench_order(), expected);
    tap(&mut g, GbButton::B);
    wait(&mut g, |g| g.double_battle.as_ref().unwrap().debug_phase() == "party");
    assert_eq!(g.double_battle.as_ref().unwrap().cursor, 2);
    assert_eq!(g.double_battle.as_ref().unwrap().bench_order(), expected);
    capture(&mut g, "cumulative-party");
    tap(&mut g, GbButton::B);
    tap(&mut g, GbButton::B);
    wait(&mut g, |g| g.double_battle.as_ref().unwrap().required_party_debug().is_none());
    assert_eq!(g.double_battle.as_ref().unwrap().bench_order(), expected);
    assert_eq!(g.party.iter().map(|m| &m.species).collect::<Vec<_>>(), species.iter().collect::<Vec<_>>());
}

#[test]
fn ordinary_party_shift_summary_cancel_and_partner_duplicate_use_native_callbacks() {
    let mut g = encounter();
    enter_battle(&mut g);
    open(&mut g);
    tap(&mut g, GbButton::A);
    capture(&mut g, "shift-menu");
    tap(&mut g, GbButton::A);
    acknowledge(&mut g, "SQUIRTLE is already\nin battle!", false);

    select(&mut g, 4); // the egg offers SUMMARY and CANCEL only
    tap(&mut g, GbButton::A);
    assert_eq!(
        state(&g)["backgrounds"]["menus"]["action"],
        serde_json::json!([1, 0])
    );
    capture(&mut g, "egg-menu");
    tap(&mut g, GbButton::A);
    wait(&mut g, |g| {
        g.double_battle.as_ref().unwrap().debug_phase() == "summary"
    });
    tap(&mut g, GbButton::B);
    wait(&mut g, |g| {
        g.double_battle.as_ref().unwrap().debug_phase() == "party"
    });
    assert_eq!(g.double_battle.as_ref().unwrap().cursor, 4);
    assert_eq!(
        state(&g)["backgrounds"]["menus"]["action"],
        serde_json::json!([1, 0])
    );
    tap(&mut g, GbButton::B); // action Cancel, remains in party
    assert!(state(&g)["action_cursor"].is_null());
    tap(&mut g, GbButton::B); // whole-menu Cancel, waits for Reshow
    assert_eq!(state(&g)["cancelled"], true);
    assert_eq!(g.double_battle.as_ref().unwrap().cursor, 6);
    wait(&mut g, |g| {
        g.double_battle
            .as_ref()
            .unwrap()
            .required_party_debug()
            .is_none()
    });
    let b = g.double_battle.as_ref().unwrap();
    assert_eq!(b.debug_phase(), "choose0");
    assert_eq!(b.cursor, 2);
    assert_eq!(b.slot_party_index, [0, 1]);
    assert_eq!(
        b.studio_snapshot()["pending_choices"],
        serde_json::json!([null, null])
    );
    capture(&mut g, "cancelled-battle");

    open(&mut g);
    choose_shift(&mut g, 2);
    assert_eq!(state(&g)["selected"], 2);
    assert!(
        g.double_battle.as_ref().unwrap().studio_snapshot()["pending_choices"][0].is_null(),
        "member response must wait for BattleMainCB2 and the hardware fade"
    );
    wait(&mut g, |g| {
        g.double_battle
            .as_ref()
            .unwrap()
            .required_party_debug()
            .is_none()
    });
    let b = g.double_battle.as_ref().unwrap();
    assert_eq!(b.debug_phase(), "choose1");
    assert_eq!(
        b.studio_snapshot()["pending_choices"][0],
        serde_json::json!({"switch":true,"target":2})
    );
    assert_eq!(
        b.slot_party_index,
        [0, 1],
        "selection does not install the battler"
    );
    capture(&mut g, "partner-action");
    open(&mut g);
    choose_shift(&mut g, 2);
    acknowledge(&mut g, "UNOWN has already been\nselected.", false);
    choose_shift(&mut g, 3);
    for frame in 0..20_000 {
        let b = g.double_battle.as_ref().unwrap();
        if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    let b = g.double_battle.as_ref().unwrap();
    assert_eq!(b.turn, 1);
    assert_eq!(b.slot_party_index, [2, 3]);
    assert_eq!(b.player[0].mon.species, "UNOWN");
    assert_eq!(b.player[1].mon.species, "DEOXYS");
}

#[test]
fn ordinary_party_refuses_traps_in_the_party_printer_and_preserves_cancellation() {
    for case in 0..9 {
        let mut g = encounter();
        let steel = g.pokedex.type_id("TYPE_STEEL").unwrap();
        let b = g.double_battle.as_mut().unwrap();
        let expected = match case {
            0 => {
                b.player[0].bound = 3;
                b.enemy[0].mon.ability = Some("SHADOW_TAG".into());
                "SQUIRTLE can't be switched\nout!"
            }
            1 => {
                b.player[0].trapped = true;
                "SQUIRTLE can't be switched\nout!"
            }
            2 => {
                b.player[0].rooted = true;
                "SQUIRTLE can't be switched\nout!"
            }
            3 => {
                for e in &mut b.enemy {
                    e.mon.ability = Some("SHADOW_TAG".into());
                }
                "Foe MAGIKARP's SHADOW TAG\nprevents switching!"
            }
            4 => {
                b.enemy[0].mon.ability = Some("ARENA_TRAP".into());
                "Foe MAGIKARP's ARENA TRAP\nprevents switching!"
            }
            5 => {
                b.player[0].mon.type_ids = vec![steel, steel];
                b.enemy[0].mon.ability = Some("MAGNET_PULL".into());
                "Foe MAGIKARP's MAGNET PULL\nprevents switching!"
            }
            6 => {
                b.player[0].mon.type_ids = vec![steel, steel];
                b.player[1].mon.ability = Some("MAGNET_PULL".into());
                "MAGIKARP's MAGNET PULL\nprevents switching!"
            }
            7 => {
                b.player[0].mon.ability = Some("LEVITATE".into());
                b.enemy[0].mon.ability = Some("ARENA_TRAP".into());
                ""
            }
            _ => {
                b.player[0].mon.ability = Some("MAGNET_PULL".into());
                b.player[0].mon.type_ids = vec![steel, steel];
                ""
            }
        };
        enter_battle(&mut g);
        open(&mut g);
        if case == 3 {
            choose_shift(&mut g, 5);
            acknowledge(&mut g, "BULBASAUR has no energy\nleft to battle!", false);
        }
        choose_shift(&mut g, 2);
        if expected.is_empty() {
            assert_eq!(state(&g)["selected"], 2);
            wait(&mut g, |g| {
                g.double_battle
                    .as_ref()
                    .unwrap()
                    .required_party_debug()
                    .is_none()
            });
            assert_eq!(g.double_battle.as_ref().unwrap().debug_phase(), "choose1");
        } else {
            acknowledge(&mut g, expected, case >= 3);
            assert_eq!(
                g.double_battle.as_ref().unwrap().studio_snapshot()["pending_choices"],
                serde_json::json!([null, null])
            );
            tap(&mut g, GbButton::B);
            wait(&mut g, |g| {
                g.double_battle
                    .as_ref()
                    .unwrap()
                    .required_party_debug()
                    .is_none()
            });
            assert_eq!(g.double_battle.as_ref().unwrap().debug_phase(), "choose0");
        }
        assert_eq!(g.double_battle.as_ref().unwrap().slot_party_index, [0, 1]);
        assert_eq!(g.double_battle.as_ref().unwrap().turn, 0);
    }
}
