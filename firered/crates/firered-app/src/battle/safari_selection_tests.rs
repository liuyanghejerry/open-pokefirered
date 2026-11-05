use super::*;

/// This host has precisely the selection fixture's admitted leaves: immediate
/// nonlink packet ACK, synchronous window copy, and344 printer ACK on A.
/// It is not a glyph/DMA-duration or whole-battle simulator.
struct LiteralHost {
    rng: EncounterRng,
    full: bool,
    key: bool,
    mode: u64,
    printing: bool,
}
impl SelectServices for LiteralHost {
    fn full(&self) -> bool {
        self.full
    }
    fn random(&mut self, n: u32) -> u32 {
        self.rng.next(n)
    }
    fn flee_percent(&self) -> u8 {
        match self.mode {
            1 => 5,
            2 => 70,
            _ => 35,
        }
    }
    fn assign_actor(&mut self, _id: usize) {} // not an observed field in the old 30-case host
    fn open_menu(&mut self) {}
    fn window_ready(&self) -> bool {
        true
    }
    fn input(&mut self) -> Option<Action> {
        self.key.then_some(Action::Ball)
    }
    fn print_full(&mut self) {
        self.printing = true;
    }
    fn printer_done(&mut self) -> bool {
        self.printing && self.key
    }
    fn end_selection_script(&mut self) {
        self.printing = false;
    }
}

#[test]
fn original_c_all30_selection_traces_preserve_five_draws_and_both_bank_states() {
    let rows: Vec<serde_json::Value> = include_str!(
        "../../../../assets/recreation-battle-pp/safari-selection-native/trace-O2.jsonl"
    )
    .lines()
    .map(|l| serde_json::from_str(l).unwrap())
    .collect();
    assert_eq!(rows.len(), 1290);
    let mut groups = 0;
    for group in rows.chunks(43) {
        groups += 1;
        let mut h = LiteralHost {
            rng: EncounterRng::from_native_state(group[0]["seed"].as_u64().unwrap() as u32),
            full: group[0]["capacity_full"].as_bool().unwrap(),
            key: false,
            mode: group[0]["bait_rock_mode"].as_u64().unwrap(),
            printing: false,
        };
        let mut p = Selection::default();
        // The older literal witness explicitly memset chosen[] to0 at its
        // admitted entry. Real intro/turn setup uses NONE255 (covered below).
        p.chosen = [Action::UseMove; 2];
        for row in group {
            let frame = row["frame"].as_u64().unwrap();
            h.key = row["new_keys"] == 1;
            if frame != 0 && !p.ordered {
                p.main(&mut h);
                p.controllers(&mut h);
            }
            assert_eq!(
                serde_json::json!(p.state),
                row["selection_state"],
                "seed={} frame={frame} mode={} full={}",
                group[0]["seed"],
                h.mode,
                h.full
            );
            assert_eq!(
                serde_json::json!(p.chosen.map(|a| a as u8)),
                row["chosen"],
                "frame{frame}"
            );
            assert_eq!(
                serde_json::json!(p.reply.map(|a| a as u8)),
                row["returned_actions"],
                "frame{frame}"
            );
            assert_eq!(
                u64::from(p.exec),
                row["exec"].as_u64().unwrap(),
                "frame{frame}"
            );
            assert_eq!(h.rng.calls(), row["rng_calls"].as_u64().unwrap());
            assert_eq!(u64::from(h.rng.state()), row["rng_state"].as_u64().unwrap());
            assert_eq!(
                u64::from(p.capacity_checks),
                row["capacity_checks"].as_u64().unwrap()
            );
            assert_eq!(u64::from(p.refusals), row["refusals"].as_u64().unwrap());
            assert_eq!(p.ordered, row["next_is_turn_order"].as_bool().unwrap());
            if let Some(sim) = p.simulated {
                let draws = row["draws"].as_array().unwrap();
                assert_eq!(
                    sim,
                    std::array::from_fn(|i| 100 - (draws[i].as_u64().unwrap() % 16) as u8)
                );
            }
        }
    }
    assert_eq!(groups, 30);
}

struct ActorHost {
    rng: EncounterRng,
    actor: usize,
    draws: Vec<(usize, u32)>,
    full: bool,
    mode: u64,
    frame: u64,
    busy_until: u64,
    keys: u16,
    cursor: usize,
    printing: bool,
}
impl SelectServices for ActorHost {
    fn full(&self) -> bool {
        self.full
    }
    fn random(&mut self, n: u32) -> u32 {
        let raw = self.rng.next(65536);
        self.draws.push((self.actor, raw));
        raw % n
    }
    fn flee_percent(&self) -> u8 {
        match self.mode {
            1 => 5,
            2 => 70,
            _ => 35,
        }
    }
    fn assign_actor(&mut self, id: usize) {
        self.actor = id;
    }
    fn open_menu(&mut self) {}
    fn window_ready(&self) -> bool {
        self.frame > self.busy_until
    }
    fn input(&mut self) -> Option<Action> {
        // Original GBA JOY_NEW constants. Events below come from cases.json,
        // not from expected choices/actors or future Random results.
        if self.keys & 1 != 0 {
            return Some(Action::player(self.cursor));
        }
        if self.keys & 32 != 0 {
            self.cursor &= !1;
        } else if self.keys & 16 != 0 {
            self.cursor |= 1;
        } else if self.keys & 64 != 0 {
            self.cursor &= !2;
        } else if self.keys & 128 != 0 {
            self.cursor |= 2;
        }
        None
    }
    fn print_full(&mut self) {
        self.printing = true;
    }
    fn printer_done(&mut self) -> bool {
        self.printing && self.keys & 1 != 0
    }
    fn end_selection_script(&mut self) {
        self.printing = false;
    }
}

#[test]
fn expanded_original_c_initial_next_and_refused_selection_assign_the_real_attacker() {
    let rows:Vec<serde_json::Value>=include_str!("../../../../assets/recreation-battle-pp/safari-selection-callback-native-002/trace-O2.jsonl")
        .lines().map(|l|serde_json::from_str(l).unwrap()).collect();
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../assets/recreation-battle-pp/safari-selection-callback-native-002/cases.json"
    ))
    .unwrap();
    assert_eq!(rows.len(), 4477);
    let mut segments = 0;
    let mut next_segments = 0;
    let mut refusal_callbacks = 0;
    let mut compared_draws = 0;
    for case in cases["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let states: Vec<_> = rows
            .iter()
            .filter(|r| {
                r["case"] == name
                    && r["clock"] == 0
                    && r["row"] == "state"
                    && (r["phase"] == "declared-selection-entry"
                        || r["phase"] == "after-original-CB1-before-clock")
            })
            .collect();
        // Each first/next entry is an explicit native-C admission boundary.
        // Its RNG/retained actor are fixture inputs. We do NOT pretend these
        // unit admissions executed preceding text/General/capture scripts.
        let mut index = 0;
        while index < states.len() {
            let entry = states[index];
            if entry["native_main"] != "Selection"
                || entry["selection_state"] != serde_json::json!([0, 0])
            {
                index += 1;
                continue;
            }
            segments += 1;
            if entry["frame"] != 0 {
                next_segments += 1;
            }
            let mut h = ActorHost {
                rng: EncounterRng::from_native_state(entry["rng_state"].as_u64().unwrap() as u32),
                actor: entry["native_attacker"].as_u64().unwrap() as usize,
                draws: Vec::new(),
                full: case["capacity_full"].as_bool().unwrap(),
                mode: case["initial_bait_rock_mode"].as_u64().unwrap(),
                frame: entry["frame"].as_u64().unwrap(),
                busy_until: case["declared_DMA_busy_until"].as_u64().unwrap(),
                keys: 0,
                cursor: 0,
                printing: false,
            };
            // Counter-dependent next selections read their real admitted
            // counter state, rather than reusing initial bait/rock mode.
            h.mode = if entry["rock_counter"].as_u64().unwrap() > 0 {
                2
            } else if entry["bait_counter"].as_u64().unwrap() > 0 {
                1
            } else {
                0
            };
            let mut p = Selection::default();
            assert_eq!(p.chosen.map(|a| a as u8), [255; 2]);
            p.reply = std::array::from_fn(|i| match entry["returned"][i].as_u64().unwrap() {
                0 => Action::UseMove,
                3 => Action::Flee,
                4 => Action::Watch,
                5 => Action::Ball,
                6 => Action::Bait,
                7 => Action::Rock,
                8 => Action::Run,
                other => panic!("unadmitted return buffer{other}"),
            });
            let before_calls = entry["engine_calls"].as_u64().unwrap();
            let before_checks = entry["capacity_checks"].as_u64().unwrap();
            let before_refusals = entry["refusals"].as_u64().unwrap();
            let start_frame = h.frame;
            let mut end_frame = start_frame;
            index += 1;
            while index < states.len() {
                let row = states[index];
                h.frame = row["frame"].as_u64().unwrap();
                if !["Selection", "SetOrder"].contains(&row["native_main"].as_str().unwrap_or("")) {
                    break;
                }
                h.keys = case["events"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|e| e["callback"].as_u64() == Some(h.frame))
                    .map_or(0, |e| match e["native_new_keys_macro"].as_str().unwrap() {
                        "A_BUTTON" => 1,
                        "DPAD_RIGHT" => 16,
                        "DPAD_LEFT" => 32,
                        "DPAD_UP" => 64,
                        "DPAD_DOWN" => 128,
                        "0" => 0,
                        other => panic!("unadmitted event{other}"),
                    });
                p.main(&mut h);
                p.controllers(&mut h);
                end_frame = h.frame;
                assert_eq!(
                    serde_json::json!(p.state),
                    row["selection_state"],
                    "{name} frame{}",
                    h.frame
                );
                assert_eq!(
                    serde_json::json!(p.chosen.map(|a| a as u8)),
                    row["chosen"],
                    "{name} frame{}",
                    h.frame
                );
                assert_eq!(serde_json::json!(p.reply.map(|a| a as u8)), row["returned"]);
                assert_eq!(u64::from(p.exec), row["exec"].as_u64().unwrap());
                assert_eq!(
                    h.actor as u64,
                    row["native_attacker"].as_u64().unwrap(),
                    "{name} frame{}",
                    h.frame
                );
                assert_eq!(u64::from(h.rng.state()), row["rng_state"].as_u64().unwrap());
                assert_eq!(
                    h.rng.calls(),
                    row["engine_calls"].as_u64().unwrap() - before_calls
                );
                assert_eq!(
                    u64::from(p.capacity_checks),
                    row["capacity_checks"].as_u64().unwrap() - before_checks
                );
                assert_eq!(
                    u64::from(p.refusals),
                    row["refusals"].as_u64().unwrap() - before_refusals
                );
                if p.state[0] == 5 {
                    refusal_callbacks += 1;
                }
                index += 1;
                if p.ordered {
                    break;
                }
            }
            let gold: Vec<_> = rows
                .iter()
                .filter(|r| {
                    r["case"] == name
                        && r["clock"] == 0
                        && r["row"] == "draw"
                        && r["domain"] == "engine"
                        && r["frame"]
                            .as_u64()
                            .is_some_and(|f| f > start_frame && f <= end_frame)
                })
                .map(|r| {
                    (
                        r["native_attacker"].as_u64().unwrap() as usize,
                        r["returned"].as_u64().unwrap() as u32,
                    )
                })
                .collect();
            assert_eq!(
                h.draws, gold,
                "{name}: all four simulation draws precede actor assignment; flee follows it"
            );
            compared_draws += h.draws.len();
        }
    }
    assert!(segments >= 20);
    assert!(next_segments > 0);
    assert!(refusal_callbacks > 0);
    assert!(compared_draws >= 100);
}

fn tick(b: &mut Battle, d: &Pokedex, c: &TypeChart, key: Option<GbButton>) {
    let mut input = InputState::new();
    if let Some(key) = key {
        input.press(key);
    }
    b.update(d, c, &input);
}
fn tap(b: &mut Battle, d: &Pokedex, c: &TypeChart, key: GbButton) {
    tick(b, d, c, None);
    tick(b, d, c, Some(key));
    tick(b, d, c, None);
}
fn board(d: &Pokedex, seed: u32, species: &str) -> Battle {
    let mut p = Mon::new(d, "CHARMANDER", 20, &["SCRATCH"]);
    // Declared initial ordinary party state. Safari must not execute its
    // normal-battle ability, item, PP or residual owners.
    p.held_item = Some("RAWST_BERRY".into());
    p.status = Some(StatusCondition::Burn);
    let mut b = Battle::new_safari(d, vec![p], species, 20, seed, [0; 6]);
    b.text_speed = 2;
    b.bag = firered_data::Bag::default();
    b.bag.add("SAFARI_BALL", 30);
    b
}
fn until(b: &mut Battle, d: &Pokedex, c: &TypeChart, ready: impl Fn(&Battle) -> bool) {
    for _ in 0..20000 {
        if ready(b) {
            return;
        }
        let key = (matches!(b.phase, BattlePhase::Intro)
            || b.native_text_debug()
                .is_some_and(|t| t["waiting_new_ab"] == true))
        .then_some(GbButton::B);
        tick(b, d, c, key);
    }
    panic!(
        "Safari actual queue stalled: {} {:?} {:?}",
        b.debug_phase(),
        b.safari_projection(),
        b.single_action_owner.projection()
    );
}
fn menu(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    until(b, d, c, |b| {
        b.safari_projection().is_some_and(|p| {
            p["phase"] == "Selecting"
                && p["selection_state"][1] == 4
                && p["controllers"][0] == "Input"
        })
    });
}
fn choose(b: &mut Battle, d: &Pokedex, c: &TypeChart, cursor: usize) {
    let start = b.cursor;
    if start & 1 != cursor & 1 {
        tap(
            b,
            d,
            c,
            if cursor & 1 == 0 {
                GbButton::Left
            } else {
                GbButton::Right
            },
        );
    }
    if b.cursor & 2 != cursor & 2 {
        tap(
            b,
            d,
            c,
            if cursor & 2 == 0 {
                GbButton::Up
            } else {
                GbButton::Down
            },
        );
    }
    tap(b, d, c, GbButton::A);
}

#[test]
fn actual_intro_preselects_before_a_and_idle_directions_never_reselect() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, 29, "MAGIKARP");
    assert!(
        b.safari_projection().is_none(),
        "constructor is before the selection boundary"
    );
    menu(&mut b, &d, &c);
    let p = b.safari_projection().unwrap();
    assert_eq!(p["generation"], 1);
    assert_eq!(
        p["native_attacker"], 1,
        "SetupAI's actual post-simulation assignment"
    );
    assert_eq!(
        b.rng.calls(),
        6,
        "turn number + actual SetupAI four + Safari one"
    );
    assert_eq!(
        p["rng_after"][1].as_u64().unwrap() - p["rng_before"][1].as_u64().unwrap(),
        5
    );
    let frozen = (
        b.rng.state(),
        b.rng.calls(),
        p["enemy_action"].clone(),
        p["simulated_rng"].clone(),
    );
    for _ in 0..120 {
        tick(&mut b, &d, &c, None);
    }
    tap(&mut b, &d, &c, GbButton::Right);
    tap(&mut b, &d, &c, GbButton::Down);
    let p = b.safari_projection().unwrap();
    assert_eq!(
        (
            b.rng.state(),
            b.rng.calls(),
            p["enemy_action"].clone(),
            p["simulated_rng"].clone()
        ),
        frozen
    );
    assert_eq!(
        b.box_entry,
        Some(24),
        "the global healthbox slide keeps running while controllers await input"
    );
    assert_eq!(b.foe_box_entry, Some(24));
    assert_eq!(b.single_action_owner.completed(), 0);
    assert!(!b.single_action_active());
    assert_eq!(b.bag.count("SAFARI_BALL"), 30);
}

#[test]
fn actual_full_box_retry_restores_only_player_and_preserves_the_selected_enemy() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, 0, "CHANSEY");
    b.capture_storage_full = true;
    menu(&mut b, &d, &c);
    let baseline = b.safari_projection().unwrap();
    let rng = (b.rng.state(), b.rng.calls());
    let party = b.party.clone();
    let balls = b.bag.count("SAFARI_BALL");
    for refusal in 1..=3 {
        choose(&mut b, &d, &c, 0);
        until(&mut b, &d, &c, |b| {
            b.native_text_debug()
                .is_some_and(|t| t["string_id"] == 344 && t["waiting_new_ab"] == true)
        });
        assert_eq!(b.bag.count("SAFARI_BALL"), balls);
        assert_eq!(b.party, party);
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        assert!(!b.single_action_active());
        let p = b.safari_projection().unwrap();
        assert_eq!(p["refusals"], refusal);
        for field in [
            "generation",
            "enemy_action",
            "simulated_rng",
            "turn_random",
            "rng_before",
            "rng_after",
        ] {
            assert_eq!(p[field], baseline[field], "{field}");
        }
        tap(&mut b, &d, &c, GbButton::B);
        menu(&mut b, &d, &c);
    }
    // RUN bypasses the capacity check, preserves the already-selected enemy,
    // and must not enter ordinary TryRun or execute either selected AF.
    choose(&mut b, &d, &c, 3);
    until(&mut b, &d, &c, |b| b.is_over());
    assert_eq!(b.outcome, Some(BattleOutcome::Ran));
    assert_eq!(b.single_action_owner.completed(), 0);
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
    assert_eq!(b.party, party);
}

#[test]
fn early_a_is_a_controller_reply_not_an_ai_draw_or_frozen_frame_delay() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, 1, "MAGIKARP");
    b.capture_storage_full = true;
    // Initial fixture ends at the same admitted post-intro boundary as the
    // C witness. Actual subsequent controller callbacks/input are untouched.
    b.begin_safari_selection();
    let turn_calls = b.rng.calls();
    tick(&mut b, &d, &c, Some(GbButton::A)); // ChooseAction initializes the real window; no input callback yet.
    assert_eq!(b.rng.calls(), turn_calls);
    tick(&mut b, &d, &c, Some(GbButton::A)); // WaitWindow -> Input, AI independently chooses.
    assert_eq!(b.rng.calls(), turn_calls + 5);
    let choice = b.safari_projection().unwrap()["enemy_action"].clone();
    tick(&mut b, &d, &c, Some(GbButton::A));
    until(&mut b, &d, &c, |b| {
        b.native_text_debug().is_some_and(|t| t["string_id"] == 344)
    });
    assert_eq!(b.rng.calls(), turn_calls + 5);
    assert_eq!(b.safari_projection().unwrap()["enemy_action"], choice);
}

#[test]
fn actual_bait_and_rock_finish_end2_then_watch_and_start_only_one_new_selection() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for cursor in [1, 2] {
        let mut seen = false;
        // Independent declared initial seeds; no seed/HP/choice mutation in a
        // live action. Both naturally selected Flee and Watch are retained.
        for seed in 0..16 {
            let mut b = board(&d, seed, "MAGIKARP");
            menu(&mut b, &d, &c);
            let before = b.safari_projection().unwrap();
            let baseline = b.rng.calls();
            let party = b.party.clone();
            let watch = before["enemy_action"] == "Watch";
            choose(&mut b, &d, &c, cursor);
            let mut waits = std::collections::BTreeSet::new();
            let mut movie = false;
            for _ in 0..5000 {
                if b.safari_projection().is_some_and(|p| p["generation"] == 2) || b.is_over() {
                    break;
                }
                if let Some(p) = b.safari_projection() {
                    if p["action"]["actor"] == 0 && p["action"]["pc"] == "Wait" {
                        waits.insert(p["action"]["counter"].as_u64().unwrap());
                    }
                    movie |= p["action"]["movie"] == true;
                }
                tick(&mut b, &d, &c, None);
            }
            assert!(
                movie,
                "real General VM executes, not a caption/duration fallback"
            );
            assert_eq!(waits, (0..64).collect());
            assert_eq!(
                b.party, party,
                "Safari TryFinish bypasses ordinary RAWST/party/status/PP effects"
            );
            assert_eq!(b.bag.count("SAFARI_BALL"), 30);
            if watch {
                assert!(!b.is_over());
                let p = b.safari_projection().unwrap();
                assert_eq!(p["generation"], 2);
                assert_eq!(b.single_action_owner.completed(), 2);
                let last = b.single_action_owner.projection();
                assert_eq!(last["last"]["scheduled_actor"], 1);
                assert_eq!(last["last"]["terminal"], "End2");
                assert_eq!(last["last"]["kind"], "SafariWatch");
                let counter = if cursor == 1 {
                    b.safari_bait
                } else {
                    b.safari_rock
                };
                assert!((1..=5).contains(&counter));
                assert_eq!(
                    b.rng.calls() - baseline,
                    2,
                    "one actual duration draw and the next turn-number only"
                );
                seen = true;
            } else {
                assert_eq!(b.outcome, Some(BattleOutcome::Fled));
                assert_eq!(
                    b.single_action_owner.completed(),
                    1,
                    "enemy flee cursor skip is not AF"
                );
                assert_eq!(
                    b.rng.calls() - baseline,
                    1,
                    "one actual duration draw, no replacement of frozen flee"
                );
            }
            if seen {
                break;
            }
        }
        assert!(seen, "at least one real Watch continuation exercised");
    }
}

#[test]
fn animation_off_uses_the_original_pause32_subscript_then_real_end2() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, 29, "MAGIKARP");
    b.anim_on = false;
    menu(&mut b, &d, &c);
    choose(&mut b, &d, &c, 1);
    let mut pause = std::collections::BTreeSet::new();
    let mut actual_vm = false;
    for _ in 0..3000 {
        let p = b.safari_projection().unwrap();
        if p["generation"] == 2 || b.is_over() {
            break;
        }
        actual_vm |= b.move_anim.is_some();
        if p["action"]["actor"] == 0 && p["action"]["pc"] == "PauseNoAnimation" {
            pause.insert(p["action"]["counter"].as_u64().unwrap());
        }
        tick(&mut b, &d, &c, None);
    }
    assert_eq!(pause, (0..32).collect());
    assert!(!actual_vm);
    assert!(b.single_action_owner.completed() >= 1);
}

#[test]
fn actual_failed_ball_keeps_selection_through_movie_and_never_reselects() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut exercised = false;
    for seed in 0..16 {
        let mut b = board(&d, seed, "CHANSEY");
        menu(&mut b, &d, &c);
        let before = b.safari_projection().unwrap();
        choose(&mut b, &d, &c, 0);
        until(&mut b, &d, &c, |b| b.pending_ball.is_some());
        assert_eq!(b.bag.count("SAFARI_BALL"), 29);
        assert_eq!(b.pending_ball_safari_generation, Some(1));
        assert_eq!(b.single_action_owner.completed(), 0);
        assert!(b.single_action_active());
        let capture = b.pending_ball.as_ref().unwrap().outcome.clone();
        if matches!(capture, firered_data::CatchOutcome::Caught) {
            continue;
        }
        let after_capture = b.rng.calls();
        until(&mut b, &d, &c, |b| {
            b.is_over() || b.safari_projection().is_some_and(|p| p["generation"] == 2)
        });
        assert_eq!(b.bag.count("SAFARI_BALL"), 29);
        assert!(b.pending_ball_safari_generation.is_none());
        if before["enemy_action"] == "Watch" {
            assert_eq!(b.single_action_owner.completed(), 2);
            assert_eq!(b.rng.calls() - after_capture, 1);
        } else {
            assert_eq!(b.single_action_owner.completed(), 1);
            assert_eq!(b.rng.calls(), after_capture);
            assert_eq!(b.outcome, Some(BattleOutcome::Fled));
        }
        exercised = true;
        break;
    }
    assert!(exercised);
}

#[test]
fn selected_capture_outcome_overrides_both_slots_with_retained_actual_actor() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, 29, "MAGIKARP");
    menu(&mut b, &d, &c);
    // Declared original command boundary: the catch story's actual give-mon
    // child has returned and the next opcode writes CAUGHT before finishturn.
    // This is not a claim that a whole catch/naming/PC UI ran in this test.
    b.begin_single_action(0, action_finished::Kind::SafariBall);
    b.native_single_action_actor(0);
    b.pending_ball_safari_generation = Some(1);
    b.safari_selection.as_mut().unwrap().mode = Mode::LegacyCapture;
    let rng = (b.rng.state(), b.rng.calls());
    b.script = vec![Step::CaughtOutcome];
    b.script_pos = 0;
    until(&mut b, &d, &c, |b| b.is_over());
    assert_eq!(b.outcome, Some(BattleOutcome::Caught));
    assert_eq!(b.single_action_owner.completed(), 2);
    let af = b.single_action_owner.projection();
    assert_eq!(af["last"]["scheduled_actor"], 1);
    assert_eq!(af["last"]["native_attacker"], 0);
    assert_eq!(af["last"]["terminal"], "Outcome");
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
    assert_eq!(b.safari_projection().unwrap()["generation"], 1);
    assert_eq!(b.safari_projection().unwrap()["cursor"], 2);
}
