//! Expected callback values are the frozen, independently compiled original C.
//! The allocator/geometry leaves are declared inputs, not expected Rust output.
use super::*;
use firered_data::object_animation::ObjectAnimation;
use serde_json::{json, Value};

const ORIGINAL: &str =
    include_str!("../../../../assets/recreation-battle-pp/safari-animation-native/trace.jsonl");

fn rows(suite: &str) -> Vec<Value> {
    ORIGINAL
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|row| row["suite"] == suite)
        .collect()
}

fn player_snapshot(state: &safari::State) -> Value {
    let p = &state.projection()["player"];
    let callback = match p["callback"].as_str().unwrap() {
        "Idle" => "Idle",
        "Init" => "PlayerThrowInit",
        "Update" => "PlayerThrowUpdate",
        other => panic!("unexpected player callback {other}"),
    };
    json!({"callback":callback,"anim_num":p["number"],
        "anim_command":p["command"],"anim_delay":p["delay"],
        "anim_ended":u8::from(p["ended"].as_bool().unwrap()),
        "frame":p["image"],"corner_x":p["corner_x"]})
}

fn check_player(state: &safari::State, row: &Value) {
    let actual = player_snapshot(state);
    for (key, value) in actual.as_object().unwrap() {
        assert_eq!(value, &row["player"][key], "player {key}: {row}");
    }
}

fn check_projectile(projectile: &safari::Projectile, row: &Value) {
    let expected = &row["projectile"];
    assert_eq!(
        json!([projectile.raw.x, projectile.raw.y]),
        expected["xy"],
        "{row}"
    );
    assert_eq!(
        json!([projectile.raw.x2, projectile.raw.y2]),
        expected["xy2"],
        "{row}"
    );
    assert_eq!(json!(projectile.raw.data), expected["data"], "{row}");
    let p = projectile.projection();
    assert_eq!(p["callback"], expected["callback"], "{row}");
    assert_eq!(
        u8::from(projectile.invisible),
        expected["hidden"].as_u64().unwrap() as u8,
        "{row}"
    );
    assert_eq!(
        u8::from(projectile.raw.in_use),
        expected["in_use"].as_u64().unwrap() as u8,
        "{row}"
    );
    assert_eq!(
        u8::from(!projectile.raw.in_use),
        row["sprite_destroys"].as_u64().unwrap() as u8,
        "{row}"
    );
}

#[test]
fn safari_projectile_and_player_match_every_original_callback_in_both_sprite_orders() {
    let all = rows("projectile-player-image");
    let mut compared = 0;
    for gender in ["Red", "Leaf"] {
        for order in ["player-first", "projectile-first"] {
            for kind in ["bait", "rock"] {
                let case: Vec<_> = all
                    .iter()
                    .filter(|row| {
                        row["gender"] == gender
                            && row["sprite_order"] == order
                            && row["kind"] == kind
                    })
                    .collect();
                let mut state = safari::State::new(0);
                // The C host starts after BeginAnim(idle), before its next
                // ContinueAnim. The real game has already idled the trainer.
                // This is the one declared pre-initializer fixture boundary.
                state.player_image = ObjectAnimation::default();
                state
                    .player_image
                    .advance(&[[0, 0], [-1, 0]], false)
                    .unwrap();
                check_player(&state, case[0]);
                assert_eq!(case[0]["projectile"]["data"], json!(vec![0; 8]));
                assert_eq!(case[0]["projectile"]["callback"], "Init");
                assert_eq!(case[0]["projectile"]["xy"], json!([176, 40]));
                compared += 1;

                // These are the literal host's (72,80) attacker and (176,40)
                // opponent coordinates plus the original script arguments.
                // No initialized output row is used as an input to the port.
                let (start, target, init) = if kind == "bait" {
                    ([54, 92], [176, 72], (-18, 12))
                } else {
                    ([55, 94], [184, 40], (-17, 14))
                };
                if order == "player-first" {
                    state.animate_player();
                }
                let mut projectile = safari::Projectile::new(start, target, init, &mut state);
                if order == "projectile-first" {
                    state.animate_player();
                }
                // CreateSpriteAndAnimate calls the initializer immediately.
                // The fixture's first AnimateSprites pass reaches that same
                // initializer; its frame 1 is the common post-init boundary.
                check_player(&state, case[1]);
                check_projectile(&projectile, case[1]);
                compared += 1;
                for row in &case[2..] {
                    if order == "player-first" {
                        state.animate_player();
                    }
                    if projectile.raw.in_use {
                        projectile.step(&mut state);
                    }
                    if order == "projectile-first" {
                        state.animate_player();
                    }
                    check_player(&state, row);
                    check_projectile(&projectile, row);
                    compared += 1;
                }
                assert!(!projectile.raw.in_use);
                assert_eq!(state.projection()["player"]["callback"], "Idle");
            }
        }
    }
    assert_eq!(compared, 500);
}

#[test]
fn safari_sway_matches_all_original_four_bank_task_data_and_offsets() {
    let all = rows("sway-task");
    let mut compared = 0;
    for actor in 0..4 {
        for role in 0..2 {
            for axis in 0..2 {
                let target = actor ^ 1;
                // The literal host maps gBattlerSpriteIds[n] == n. Keeping
                // both data[4] (sprite) and data[5] (battler) is intentional.
                let slot = if role == 0 { actor } else { target };
                let mut sway = safari::Sway::new(&[axis, 8, 1536, 2, role], slot, actor, target);
                let mut mon = BattlerAnchor {
                    x: 0,
                    y: 0,
                    x2: 0,
                    y2: 0,
                };
                let mut active = true;
                for row in all.iter().filter(|row| {
                    row["actor"] == actor && row["role"] == role && row["axis"] == axis
                }) {
                    if row["frame"] != 0 {
                        active = sway.step(&mut mon);
                    }
                    assert_eq!(json!(sway.data), row["data"], "{row}");
                    assert_eq!(json!([mon.x2, mon.y2]), row["offset"], "{row}");
                    assert_eq!(
                        u8::from(active),
                        row["active"].as_u64().unwrap() as u8,
                        "{row}"
                    );
                    compared += 1;
                }
                assert!(!active);
            }
        }
    }
    assert_eq!(compared, 704);
}

fn task_db(name: &str, argv: &[i32]) -> MoveAnimsDb {
    let mut command = vec![json!("createvisualtask"), json!(name), json!(2)];
    command.extend(argv.iter().map(|v| json!(v)));
    serde_json::from_value(json!({"moves":{"TEST":{"id":1,"entry":"E"}},
        "labels":{"E":[command, [json!("waitforvisualfinish")], [json!("end")]]}}))
    .unwrap()
}

#[test]
fn safari_original_instant_tasks_preserve_unknown_side_arg_and_clamp_reaction() {
    for row in rows("decide-sides") {
        let d = task_db(
            "AnimTask_SafariOrGhost_DecideAnimSides",
            &[row["arg"].as_i64().unwrap() as i32],
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.bind_double_participants(2, 3, std::array::from_fn(|_| String::new()));
        a.bind_safari(0);
        let mut rng = firered_data::EncounterRng::from_native_state(1);
        for _ in 0..10 {
            if a.is_done() {
                break;
            }
            a.native_special_cb2_shared(&mut rng);
        }
        assert!(a.is_done());
        assert_eq!(
            a.attacker_slot(),
            row["attacker"].as_u64().unwrap() as usize,
            "{row}"
        );
        assert_eq!(
            a.battler_slot_of(ANIM_TARGET),
            row["target"].as_u64().unwrap() as usize,
            "{row}"
        );
        assert!(a.spawn_log.iter().all(|s| !s.default_lifetime));
    }
    for row in rows("reaction-query") {
        let d = task_db("AnimTask_SafariGetReaction", &[]);
        let mut a = MoveAnim::new(&d, "TEST", false, false, 0).unwrap();
        a.bind_safari(row["chooser"].as_u64().unwrap() as u8);
        let mut rng = firered_data::EncounterRng::from_native_state(1);
        for _ in 0..10 {
            if a.is_done() {
                break;
            }
            a.native_special_cb2_shared(&mut rng);
        }
        assert!(a.is_done());
        assert_eq!(a.args[7], row["result"].as_i64().unwrap() as i32, "{row}");
        assert_eq!(a.rng_calls, 0);
    }
}

fn run_general(
    label: &str,
    actor: usize,
    target: usize,
    reaction: u8,
    zero_defaults: bool,
) -> MoveAnim<'static> {
    let mut a = MoveAnim::from_label(
        MoveAnimsDb::shared(),
        label,
        actor & 1 == 0,
        target & 1 == 0,
        0,
    )
    .unwrap();
    a.bind_double_participants(actor, target, std::array::from_fn(|_| String::new()));
    a.bind_safari(reaction);
    a.zero_all_defaults = zero_defaults;
    let mut rng = firered_data::EncounterRng::from_native_state(1);
    for _ in 0..1000 {
        if a.is_done() {
            break;
        }
        // General animations run in their priority-10 CB2 task, after the
        // native sprite callbacks, rather than in a move's Main CB1 owner.
        a.native_special_cb2_shared(&mut rng);
        if a.is_done() {
            assert!(
                a.sprites.iter().all(|s| !s.counted),
                "General EOF still has an original counted sprite"
            );
            assert!(
                a.visual_tasks.is_empty(),
                "General EOF precedes visual-task return"
            );
        }
    }
    assert!(
        a.is_done(),
        "General animation did not reach its real end: {label}"
    );
    assert!(!a.spawn_log.is_empty());
    assert!(
        a.spawn_log.iter().all(|s| !s.default_lifetime),
        "{label}: {:?}",
        a.spawn_log
    );
    assert_eq!(
        a.rng_calls, 0,
        "these original General scripts have no Random callback"
    );
    a
}

#[test]
fn safari_bait_and_rock_run_imported_general_scripts_to_real_visual_eof() {
    for label in ["General_BaitThrow", "General_SafariRockThrow"] {
        for actor in 0..4 {
            let a = run_general(label, actor, actor, 0, false);
            let without_fallback = run_general(label, actor, actor, 0, true);
            assert_eq!(
                a.frame, without_fallback.frame,
                "a guessed lifetime controls {label}"
            );
            assert_eq!(a.spawn_log, without_fallback.spawn_log);
            assert_eq!(a.sfx_log, without_fallback.sfx_log);
            assert_eq!((a.attacker_slot(), a.battler_slot_of(ANIM_TARGET)), (0, 1));
            let view = a.safari_animation_projection().unwrap();
            assert_eq!(view["projectile"]["in_use"], false);
            assert_eq!(view["projectile"]["invisible"], true);
            assert_eq!(view["projectile"]["data"][0], 1);
            if label == "General_BaitThrow" {
                assert_eq!(view["bait_loads"], 1);
                assert_eq!(view["bait_frees"], 1);
                assert_eq!(view["bait_loaded"], false);
                assert_eq!(view["sway"]["alive"], false);
                assert!(a.spawn_log.iter().any(|s| s.name == "AnimTask_SwayMon"));
            } else {
                assert_eq!(view["bait_loads"], 0);
                assert!(a
                    .spawn_log
                    .iter()
                    .any(|s| s.name == "gBasicHitSplatSpriteTemplate"));
                assert_eq!(a.blend_eva, None);
                assert_eq!(a.blend_evb, None);
            }
        }
    }
}

#[test]
fn safari_reaction_original_branches_run_for_every_actual_role_without_default_lifetimes() {
    for actor in 0..4 {
        for reaction in 0..6 {
            let a = run_general("General_SafariReaction", actor, actor, reaction, false);
            let no_fallback = run_general("General_SafariReaction", actor, actor, reaction, true);
            assert_eq!(a.frame, no_fallback.frame);
            assert_eq!(a.spawn_log, no_fallback.spawn_log);
            assert_eq!(a.sfx_log, no_fallback.sfx_log);
            assert_eq!(a.attacker_slot(), actor);
            assert_eq!(a.battler_slot_of(ANIM_TARGET), actor);
            let effective = if reaction < 3 { reaction } else { 0 };
            let anger = a
                .spawn_log
                .iter()
                .filter(|s| s.name == "gAngerMarkSpriteTemplate")
                .count();
            let rotate = a
                .spawn_log
                .iter()
                .filter(|s| s.name == "AnimTask_RotateMonToSideAndRestore")
                .count();
            assert_eq!(
                (anger, rotate),
                if effective == 1 { (2, 0) } else { (0, 2) }
            );
            assert_eq!(a.args[7], i32::from(effective));
        }
    }
}
