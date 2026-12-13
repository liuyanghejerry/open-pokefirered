//! Real Game callbacks, controller replies and shared VBlank RNG.
//!
//! Party, PC occupancy, Safari encounter and initial seed are declared test
//! inputs. Every subsequent operation is a physical InputState/Game.update;
//! no owner, chosen reply, counter, capture outcome or live RNG is rewritten.
//! The independent original-C selection fixture covers the raw command/state
//! matrix; these tests cover its actual Game/SFX/input integration.
use super::*;
use serde_json::{json, Value};

struct Driver {
    game: FireRedGame,
    input: InputState,
}

impl Driver {
    fn new(full: bool, seed: u32) -> Self {
        let mut game = FireRedGame::new("SafariZone_Center").unwrap();
        for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
            game.story_flags.push(flag.into());
        }
        game.set_flag("FLAG_SYS_POKEMON_GET");
        game.set_flag("FLAG_SYS_POKEDEX_GET");
        game.text_speed = 2;
        game.battle_anim = true;
        let mon = Mon::new(&game.pokedex, "BLASTOISE", 70, &["TACKLE"]);
        game.party = vec![mon.clone(); if full { 6 } else { 1 }];
        if full {
            for b in &mut game.pc_boxes {
                for cell in 0..firered_data::save::PC_BOX_CAPACITY {
                    b.insert_slot(cell, mon.clone()).unwrap();
                }
            }
        }
        game.bag = firered_data::Bag::default();
        game.bag.add("SAFARI_BALL", 30);
        game.safari_active = true;
        game.safari_steps = 400;
        game.rng = firered_data::EncounterRng::from_native_state(seed);
        game.start_wild_battle("RHYHORN", 25);
        Self {
            game,
            input: InputState::new(),
        }
    }

    fn frame(&mut self, button: Option<GbButton>) {
        self.input.begin_frame();
        self.input
            .set_from_bitmask(button.map_or(0, GbButton::bit_mask));
        self.game.update(&self.input);
    }

    fn tap(&mut self, button: GbButton) {
        self.frame(None);
        self.frame(Some(button));
        self.frame(None);
    }

    fn owner(&self) -> Value {
        self.game
            .battle
            .as_ref()
            .map(|b| b.debug_substitute_state()["safari_selection"].clone())
            .unwrap_or(Value::Null)
    }

    fn ready(&self) -> bool {
        let p = self.owner();
        self.game
            .battle
            .as_ref()
            .is_some_and(|b| b.debug_phase() == "menu")
            && p["phase"] == "Selecting"
            && p["selection_state"][1] == 4
            && p["controllers"][0] == "Input"
    }

    fn until(&mut self, label: &str, ready: impl Fn(&Self) -> bool) {
        for _ in 0..16000 {
            if ready(self) {
                return;
            }
            self.frame(None);
        }
        panic!("{label}: {}", self.game.debug_state());
    }

    fn open(&mut self) {
        for frame in 0..16000 {
            if !self.owner().is_null() {
                return;
            }
            // A real intro B press may advance a manual legacy greeting. It
            // cannot become a BALL confirmation at the Safari command menu.
            self.frame((frame % 32 == 0).then_some(GbButton::B));
        }
        panic!("Safari selection never opened: {}", self.game.debug_state());
    }

    fn menu(&mut self) {
        self.open();
        self.until("both original selection banks ready", Self::ready);
    }

    fn grid(&mut self, cell: usize) {
        assert!(self.ready());
        for _ in 0..12 {
            let cursor = self.game.battle.as_ref().unwrap().debug_action_cursor();
            if cursor == cell {
                return;
            }
            self.tap(if cursor & 2 != cell & 2 {
                if cell & 2 != 0 {
                    GbButton::Down
                } else {
                    GbButton::Up
                }
            } else if cell & 1 != 0 {
                GbButton::Right
            } else {
                GbButton::Left
            });
        }
        panic!("physical Safari cursor: {}", self.game.debug_state());
    }
}

fn identity(p: &Value) -> Value {
    json!({"generation":p["generation"], "enemy":p["enemy_action"],
        "simulated":p["simulated_rng"], "rng_before":p["rng_before"],
        "rng_after":p["rng_after"], "turn_random":p["turn_random"]})
}

fn permanent(d: &Driver) -> Value {
    json!({"party":d.game.party, "pc":d.game.pc_boxes,
        "bag":d.game.bag, "seen":d.game.dex_seen, "caught":d.game.dex_caught})
}

fn af(d: &Driver) -> Value {
    d.game.battle.as_ref().unwrap().debug_substitute_state()["action_finished"].clone()
}

fn only_vblank(d: &mut Driver, frames: u32) {
    let before = (d.game.rng.state(), d.game.rng.calls(), d.game.sfx.frame());
    let mut expected = before.0;
    for _ in 0..frames {
        d.frame(None);
        // VBlankIntr (08000788) + VBlankCB_Battle (080116F6).
        expected = expected.wrapping_mul(0x41c6_4e6d).wrapping_add(0x6073);
        expected = expected.wrapping_mul(0x41c6_4e6d).wrapping_add(0x6073);
    }
    assert_eq!(d.game.sfx.frame().wrapping_sub(before.2), frames);
    assert_eq!(d.game.rng.calls() - before.1, u64::from(frames) * 2);
    assert_eq!(d.game.rng.state(), expected, "original VBlankIntr + VBlankCB_Battle Random only");
}

#[test]
fn early_held_a_is_not_replayed_when_the_safari_input_controller_becomes_ready() {
    let mut d = Driver::new(false, 0);
    d.open();
    assert_ne!(d.owner()["controllers"][0], "Input");
    d.frame(Some(GbButton::A));
    for _ in 0..180 {
        d.frame(Some(GbButton::A));
    }
    assert!(d.ready(), "{}", d.game.debug_state());
    assert_eq!(d.owner()["capacity_checks"], 0);
    assert_eq!(d.owner()["chosen"][0], 255);
    assert_eq!(d.game.bag.count("SAFARI_BALL"), 30);
    assert_eq!(af(&d)["completed"], 0);
    d.frame(None);
    d.frame(Some(GbButton::A));
    d.until("fresh A returns real BALL reply", |d| {
        d.owner()["phase"] == "Order"
    });
    assert_eq!(d.owner()["chosen"][0], 5);
    assert_eq!(d.owner()["capacity_checks"], 1);
    assert_eq!(
        d.game.bag.count("SAFARI_BALL"),
        30,
        "selection is not throw"
    );
}

#[test]
fn actual_game_enemy_controller_spends_four_simulations_and_one_choice_before_player_a() {
    let mut d = Driver::new(false, 3);
    d.open();
    for _ in 0..100 {
        if !d.owner()["simulated_rng"].is_null() {
            panic!(
                "AI callback was skipped by test observer: {}",
                d.game.debug_state()
            );
        }
        let before = (d.game.rng.state(), d.game.rng.calls());
        d.frame(None);
        let p = d.owner();
        if !p["simulated_rng"].is_null() {
            // Literal BattleAI_SetupAIData + AI_Safari consume five Random
            // calls. The actual enclosing battle VBlank has VBlankIntr + VBlankCB_Battle.
            assert_eq!(d.game.rng.calls() - before.1, 7);
            let expected = (0..7).fold(before.0, |s, _| {
                s.wrapping_mul(0x41c6_4e6d).wrapping_add(0x6073)
            });
            assert_eq!(d.game.rng.state(), expected);
            assert_eq!(p["simulated_rng"].as_array().unwrap().len(), 4);
            assert_eq!(p["capacity_checks"], 0);
            assert_eq!(p["reply"][0], 0);
            assert_eq!(d.game.bag.count("SAFARI_BALL"), 30);
            return;
        }
    }
    panic!(
        "actual opponent selection never returned: {}",
        d.game.debug_state()
    );
}

#[test]
fn safari_menu_wait_and_physical_cursor_moves_preserve_the_already_returned_enemy_selection() {
    let mut d = Driver::new(false, 1);
    d.menu();
    let p = d.owner();
    assert!([json!("Watch"), json!("Flee")].contains(&p["enemy_action"]));
    assert_eq!(p["simulated_rng"].as_array().unwrap().len(), 4);
    let before = identity(&p);
    let saved = permanent(&d);
    only_vblank(&mut d, 180);
    for cell in [1, 3, 2, 0] {
        d.grid(cell);
        assert_eq!(identity(&d.owner()), before);
    }
    assert_eq!(d.owner()["phase"], "Selecting");
    assert_eq!(d.owner()["capacity_checks"], 0);
    assert_eq!(permanent(&d), saved);
    assert_eq!(af(&d)["completed"], 0);
}

#[test]
fn full_safari_storage_printer_ack_and_retry_do_not_replace_the_pending_enemy_action() {
    let mut d = Driver::new(true, 2);
    d.menu();
    let before = identity(&d.owner());
    let saved = permanent(&d);
    for refused in 1..=2 {
        d.tap(GbButton::A);
        d.until("original full-box printer waiting on a new A/B", |d| {
            d.game
                .battle
                .as_ref()
                .unwrap()
                .native_text_debug()
                .is_some_and(|p| p["string_id"] == 344 && p["waiting_new_ab"] == true)
        });
        assert_eq!(d.owner()["refusals"], refused);
        assert_eq!(d.owner()["capacity_checks"], refused);
        assert_eq!(d.owner()["selection_state"][0], 5);
        assert_eq!(identity(&d.owner()), before);
        assert_eq!(
            d.game.battle.as_ref().unwrap().message,
            vec!["The BOX is full!", "You can't catch any more!"]
        );
        assert_eq!(permanent(&d), saved);
        assert_eq!(af(&d)["completed"], 0);
        only_vblank(&mut d, 90);
        assert_eq!(identity(&d.owner()), before);
        d.tap(GbButton::B);
        d.until(
            "full-box selection script returns same input controller",
            Driver::ready,
        );
        assert_eq!(identity(&d.owner()), before);
        assert_eq!(permanent(&d), saved);
    }
    d.grid(1);
    d.tap(GbButton::A);
    d.until("BAIT remains allowed with full storage", |d| {
        d.owner()["action"]["kind"] == "Bait"
    });
    assert_eq!(identity(&d.owner()), before);
    assert_eq!(d.game.bag.count("SAFARI_BALL"), 30);
}

// Find a declared initial fixture whose actual enemy reply is WATCH. This is
// a test precondition search, not a live seed/owner/result mutation or an oracle
// for the selected probability. All subsequent callbacks use that same game.
fn watching() -> Driver {
    for seed in 0..16 {
        let mut d = Driver::new(false, seed);
        d.menu();
        if d.owner()["enemy_action"] == "Watch" {
            return d;
        }
    }
    panic!("no WATCH among declared initial fixtures");
}

fn round(d: &mut Driver, cursor: usize, action: &str, text_id: u16, reaction_id: u16, label: &str) {
    d.grid(cursor);
    let before = d.owner();
    let generation = before["generation"].as_u64().unwrap();
    let completed = af(d)["completed"].as_u64().unwrap();
    let selected = identity(&before);
    let mut texts = std::collections::BTreeSet::new();
    let mut movies = std::collections::BTreeSet::new();
    d.tap(GbButton::A);
    for _ in 0..16000 {
        let p = d.owner();
        if p["generation"] == generation {
            assert_eq!(
                identity(&p),
                selected,
                "actual old enemy selection must be consumed unchanged"
            );
        }
        if let Some(id) = d
            .game
            .battle
            .as_ref()
            .unwrap()
            .native_text_debug()
            .and_then(|t| t["string_id"].as_u64())
        {
            texts.insert(id as u16);
        }
        let battle=d.game.battle.as_ref().unwrap();
        let native=battle.native_sendout_debug().expect("registered shared Safari owner");
        if native["reaction"]["active"]==true {
            assert!(battle.move_anim.is_none(),"shared General must own the actual movie alone");
            movies.insert(native["reaction"]["label"].as_str().unwrap().to_owned());
        }
        if d.ready() && p["generation"].as_u64() == Some(generation + 1) {
            assert_eq!(
                af(d)["completed"].as_u64(),
                Some(completed + 2),
                "{action} then actual WATCH each finish once"
            );
            assert!(
                texts.contains(&text_id),
                "actual {action} native string missing: {texts:?}"
            );
            assert!(
                texts.contains(&reaction_id),
                "actual WATCH reaction native string missing: {texts:?}"
            );
            assert!(
                movies.contains(label),
                "real General VM missing: {movies:?}"
            );
            only_vblank(d, 60);
            return;
        }
        assert!(
            d.game.battle.is_some(),
            "natural declared WATCH unexpectedly ended battle"
        );
        d.frame(None);
    }
    panic!(
        "{action} did not finish actual next selection: {}",
        d.game.debug_state()
    );
}

#[test]
fn real_game_bait_watch_and_rock_watch_each_open_one_new_preselection_after_the_native_animation() {
    let mut d = watching();
    let base = d.owner()["catch_factor"].as_u64().unwrap();
    round(&mut d, 1, "Bait", 284, 287, "General_BaitThrow");
    let bait = d.owner();
    assert!((1..=5).contains(&bait["bait"].as_u64().unwrap()));
    assert_eq!(bait["rock"], 0);
    assert_eq!(bait["catch_factor"].as_u64(), Some((base / 2).max(3)));
    // The next preselection may naturally be FLEE. Declare another ordinary
    // initial fixture for the ROCK control rather than altering that reply.
    let mut rock = watching();
    let base = rock.owner()["catch_factor"].as_u64().unwrap();
    round(&mut rock, 2, "Rock", 283, 286, "General_SafariRockThrow");
    assert!((1..=5).contains(&rock.owner()["rock"].as_u64().unwrap()));
    assert_eq!(rock.owner()["bait"], 0);
    assert_eq!(
        rock.owner()["catch_factor"].as_u64(),
        Some((base * 2).min(20))
    );
}
