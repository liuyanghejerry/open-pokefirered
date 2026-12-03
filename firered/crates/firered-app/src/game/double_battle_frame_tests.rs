//! Declared encounter/party preconditions, then only ordinary Game input.
//! No window or audio output device is created by these tests.
use super::*;
use crate::double_battle::{DPhase, DoubleBattle};
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};
use firered_data::{Mon, StatusCondition};

#[path = "double_battle_frame_tests/baton_pass.rs"]
mod baton_pass;
#[path = "double_battle_frame_tests/fainted_replacement.rs"]
mod fainted_replacement;
#[path = "double_battle_frame_tests/held_items.rs"]
mod held_items;
#[path = "double_battle_frame_tests/mirror_move.rs"]
mod mirror_move;
#[path = "double_battle_frame_tests/ordinary_switch.rs"]
mod ordinary_switch;
#[path = "double_battle_frame_tests/opening.rs"]
mod opening;
#[path = "double_battle_frame_tests/outcome.rs"]
mod outcome;
#[path = "double_battle_frame_tests/initial_party.rs"]
mod initial_party;
#[path = "double_battle_frame_tests/initialization.rs"]
mod initialization;
#[path = "double_battle_frame_tests/party_icons.rs"]
mod party_icons;
#[path = "double_battle_frame_tests/party_input.rs"]
mod party_input;
#[path = "double_battle_frame_tests/party_messages.rs"]
mod party_messages;
#[path = "double_battle_frame_tests/party_switch.rs"]
mod party_switch;
#[path = "double_battle_frame_tests/pursuit.rs"]
mod pursuit;
#[path = "double_battle_frame_tests/replacement_finish.rs"]
mod replacement_finish;
#[path = "double_battle_frame_tests/residual_items.rs"]
mod residual_items;
#[path = "double_battle_frame_tests/transform.rs"]
mod transform;
#[path = "double_battle_frame_tests/weather.rs"]
mod weather;

fn fixture(incoming_player: bool, animate: bool) -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.set_flag("FLAG_SYS_POKEDEX_GET");
    g.text_speed = 2;
    g.battle_anim = animate;
    let attacking = vec![
        Mon::new(
            &g.pokedex,
            "CHARIZARD",
            80,
            &[if incoming_player { "WHIRLWIND" } else { "ROAR" }],
        ),
        Mon::new(&g.pokedex, "MAGIKARP", 80, &["SPLASH"]),
    ];
    let mut defending: Vec<_> = ["STARMIE", "BLISSEY", "GROUDON"]
        .into_iter()
        .map(|s| Mon::new(&g.pokedex, s, 50, &["SPLASH"]))
        .collect();
    for mon in &mut defending[..2] {
        mon.ability = Some("NATURAL_CURE".into());
        mon.status = Some(StatusCondition::Poison);
    }
    defending[2].ability = Some("DROUGHT".into());
    defending[2].ot_id = 0;
    defending[2].personality = if animate { 0 } else { 10000 };
    defending[2].shiny = animate;
    let (player, enemy) = if incoming_player {
        (defending, attacking)
    } else {
        (attacking, defending)
    };
    g.party = player;
    let mut battle = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "REPLACEMENT_FIXTURE",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    );
    battle.spikes[usize::from(!incoming_player)] = 1;
    if incoming_player {
        battle.enemy[0].sub_hp = 30;
    } else {
        battle.player[0].sub_hp = 30;
    }
    g.double_battle = Some(Box::new(battle));
    g
}

fn raster(g: &mut FireRedGame) -> Vec<u8> {
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    g.draw(&mut fb);
    fb.data.to_vec()
}

// A keyboard driver waits for the selected callback's interactive screen.
// Blind A taps through a fade can legitimately open the lead's action window
// on the first ready frame, before the driver has navigated to its reserve.
fn party_transition_owns_input(b: &DoubleBattle) -> bool {
    matches!(b.debug_phase(), "battle_to_party" | "party_enter" | "party_to_battle"
        | "battle_reshow" | "battle_enter")
}

fn assert_summary_scope(r: &serde_json::Value) {
    let id = r["target"].as_u64().unwrap();
    let bars = r["party_summary"]["bars"].as_array().unwrap();
    if id & 1 == 0 || r["reason"] == "Forced" || r["reason"] == "BatonPass" {
        assert!(bars.is_empty(), "this controller/script must not create a party summary: {r}");
    } else {
        for bar in bars {
            assert_eq!(bar["x"], 8);
            assert_eq!(bar["y"], if id == 1 { 16 } else { 40 });
            assert_eq!(bar["balls"].as_array().unwrap().len(), 6);
        }
    }
}

#[test]
fn game_waiting_trace_retries_after_roar_intimidate_and_not_before_sendout() {
    for animate in [true, false] {
        let mut g = fixture(false, animate);
        let db = g.double_battle.as_mut().unwrap();
        // Trace initially has no eligible foe. The only reserve is later
        // dragged in by normal ROAR input and has Intimidate.
        for b in db.player.iter_mut().chain(db.enemy.iter_mut()) {
            b.mon.ability = Some("NONE".into());
            b.status = StatusCondition::None;
            b.mon.status = Some(StatusCondition::None);
        }
        db.player[1].mon.ability = Some("TRACE".into());
        for slot in 0..2 {
            db.player_party[slot] = db.player[slot].mon.clone();
        }
        db.enemy_bench[0].ability = Some("INTIMIDATE".into());
        g.party = db.player_party.clone();
        let mut effects = Vec::new();
        let mut animation_frames = 0;
        let mut sent_out = false;
        let mut observed_text = std::collections::HashSet::new();
        for tick in 0..32_000 {
            let db = g.double_battle.as_ref().unwrap();
            let entry = db.entry_effect_projection();
            if let Some(replacement) = db.native_replacement_debug() {
                assert_summary_scope(&replacement);
                sent_out |= replacement["phase"] == "WaitSwitchIn";
                assert_eq!(db.player[1].mon.ability.as_deref(), Some("TRACE"));
                assert_eq!(
                    db.player[1].stages.attack, 0,
                    "Intimidate crossed the switch-in barrier"
                );
                assert!(entry["active"].is_null());
            }
            if let Some(ability) = entry["active"]["ability"].as_str() {
                assert!(sent_out && db.turn == 0);
                if effects.last().is_none_or(|s: &String| s != ability) {
                    effects.push(ability.into());
                }
                if ability == "INTIMIDATE" {
                    assert_eq!(db.player[1].mon.ability.as_deref(), Some("TRACE"));
                }
                if let Some(anim) = db.debug_animation() {
                    if anim["label"] == "General_StatsChange" {
                        animation_frames += 1;
                        assert_eq!(anim["actor_side"], "player");
                        assert_eq!(anim["actor_slot"], 1);
                        if animation_frames == 35 {
                            let state = (g.rng.state(), g.rng.calls());
                            let pixels = raster(&mut g);
                            assert_eq!(pixels, raster(&mut g));
                            assert_eq!(state, (g.rng.state(), g.rng.calls()));
                            if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                                std::fs::write(
                                    std::path::Path::new(&dir)
                                        .join(format!("entry_anim{}.rgba", u8::from(animate))),
                                    pixels,
                                )
                                .unwrap();
                            }
                        }
                    }
                }
            }
            let db = g.double_battle.as_ref().unwrap();
            if let Some(text) = db.box_text() {
                observed_text.insert(text);
            }
            if sent_out && db.turn == 1 && matches!(db.phase, DPhase::Choose { .. }) {
                break;
            }
            let mut input = InputState::new();
            if tick % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        let db = g.double_battle.as_ref().unwrap();
        assert_eq!(effects, ["INTIMIDATE", "TRACE"]);
        assert!(
            animation_frames > 32,
            "stat animation is required with battle animations OFF too"
        );
        assert_eq!(db.turn, 1, "{}", db.studio_snapshot());
        assert_eq!(db.player[1].mon.ability.as_deref(), Some("INTIMIDATE"));
        assert_eq!(db.player[1].stages.attack, -1);
        assert_eq!(
            db.player[0].stages.attack, 0,
            "Substitute blocks Intimidate"
        );
        assert!(
            db.enemy.iter().all(|b| b.stages.attack == 0),
            "copied Intimidate must not activate"
        );
        assert!(observed_text
            .iter()
            .any(|t| t.contains("cuts MAGIKARP's ATTACK")));
        assert!(observed_text.iter().any(|t| t.contains("MAGIKARP TRACED")));
        assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
    }
}

#[test]
fn game_simultaneous_faints_replace_both_sides_before_intimidate_and_trace() {
    for animate in [false, true] {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.text_speed = 2;
        g.battle_anim = animate;
        let make = |species: &str, ability: &str, mv: &str, hp: Option<u16>| {
            let mut m = Mon::new(&g.pokedex, species, 100, &[mv]);
            m.ability = Some(ability.into());
            if let Some(hp) = hp {
                m.hp = hp;
            }
            m
        };
        // One normal EXPLOSION action faints all four initial members. Each
        // side has two reserves; player-left's Trace enters before either foe.
        let mut player = vec![
            make("SNORLAX", "NONE", "EXPLOSION", None),
            make("MAGIKARP", "NONE", "SPLASH", Some(1)),
            make("PORYGON", "TRACE", "SPLASH", None),
            make("PIKACHU", "NONE", "SPLASH", None),
        ];
        player[0].speed = 500;
        let enemy = vec![
            make("MAGIKARP", "NONE", "SPLASH", Some(1)),
            make("MAGIKARP", "NONE", "SPLASH", Some(1)),
            make("TAUROS", "INTIMIDATE", "SPLASH", None),
            make("GENGAR", "LEVITATE", "SPLASH", None),
        ];
        g.party = player;
        g.double_battle = Some(Box::new(DoubleBattle::new_trainer_shared(
            &g.pokedex,
            &g.party,
            "ENTRY_FIXTURE",
            "TRAINER",
            1,
            enemy,
            &mut g.rng,
        )));
        let mut effects = Vec::new();
        let mut party_seen = [false; 2];
        let mut sendouts = Vec::new();
        let mut ball_frames = [0; 4];
        let mut finished = false;
        for frame in 0..40_000 {
            let b = g.double_battle.as_ref().expect("both sides have reserves");
            if let Some(r) = b.native_replacement_debug() {
                let id = r["target"].as_u64().unwrap() as usize;
                assert_eq!(r["fainted_replacement"], true);
                let phase = r["phase"].as_str().unwrap();
                assert!(!matches!(
                    phase,
                    "SwitchOutAbility" | "Return" | "WaitReturn"
                ));
                if phase == "IncomingText" {
                    assert_eq!(r["mon_hidden"][id], true, "caption precedes sendout");
                    assert_eq!(
                        r["mon_obj_count"].as_u64().unwrap() as usize,
                        sendouts.len(),
                        "completed faints must not allocate hidden mon sprites"
                    );
                }
                if phase == "WaitSwitchIn" && sendouts.last() != Some(&id) {
                    sendouts.push(id);
                }
                if r["ball_active"][id] == true {
                    ball_frames[id] += 1;
                }
                assert!(
                    b.entry_effect_projection()["active"].is_null(),
                    "Intimidate and Trace must wait for all replacement controllers"
                );
            }
            let effect = b.entry_effect_projection();
            let ability = effect["active"]["ability"].as_str();
            if let Some(ability) = ability {
                assert_eq!(b.player[0].mon.species, "PORYGON");
                assert_eq!(b.player[1].mon.species, "PIKACHU");
                assert!(b
                    .enemy
                    .iter()
                    .all(|m| m.mon.hp > 0 && m.mon.species != "MAGIKARP"));
                assert_eq!(b.debug_phase(), "resolve");
                if effects.last().is_none_or(|last: &String| last != ability) {
                    effects.push(ability.into());
                }
            }
            if b.player[0].mon.species == "PORYGON" && effects.is_empty() {
                assert_eq!(b.player[0].mon.ability.as_deref(), Some("TRACE"));
                assert_eq!(b.player[0].stages.attack, 0);
                assert!(b.enemy.iter().all(|m| m.stages.attack == 0));
            }
            if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                finished = true;
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 && !party_transition_owns_input(b) {
                let button = if b.debug_phase() == "party" {
                    let second = b.slot_party_index.contains(&2);
                    party_seen[usize::from(second)] = true;
                    let target = if second { 3 } else { 2 };
                    if b.cursor < target {
                        GbButton::Down
                    } else {
                        GbButton::A
                    }
                } else {
                    GbButton::A
                };
                input.press(button);
            }
            g.update(&input);
        }
        let b = g.double_battle.as_ref().unwrap();
        assert!(finished, "{}", b.studio_snapshot());
        assert_eq!(party_seen, [true, true]);
        assert_eq!(sendouts, [0, 1, 2, 3]);
        assert!(
            ball_frames.iter().all(|&frames| frames > 30),
            "{ball_frames:?}"
        );
        assert_eq!(effects, ["INTIMIDATE", "TRACE"]);
        assert!(matches!(
            b.player[0].mon.ability.as_deref(),
            Some("INTIMIDATE" | "LEVITATE")
        ));
        assert_eq!(b.player_party[2].ability.as_deref(), Some("TRACE"));
        assert!(b.player.iter().all(|m| m.stages.attack == -1));
        assert!(b.enemy.iter().all(|m| m.stages.attack == 0));
        assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
    }
}

#[test]
fn game_forced_switch_runs_real_resources_before_caption_hazards_and_weather() {
    for incoming_player in [false, true] {
        for animate in [true, false] {
            let mut g = fixture(incoming_player, animate);
            let mut stages = std::collections::HashSet::new();
            let mut transitions = Vec::new();
            let mut saw_ball_task = false;
            let mut selected = None;
            let mut numeric_selected = false;
            let mut ball_frames = 0;
            let mut bar_frames = 0;
            let mut capture_names = std::collections::HashSet::new();
            for tick in 0..32_000 {
                let db = g.double_battle.as_ref().unwrap();
                if let Some(state) = db.native_replacement_debug() {
                    let phase = state["phase"].as_str().unwrap().to_owned();
                    let target = state["target"].as_u64().unwrap() as usize;
                    assert_eq!(target & 1, usize::from(!incoming_player));
                    assert_eq!(*selected.get_or_insert(target), target);
                    assert_eq!(state["party_order"][target / 2], state["party_index"],
                        "Roar commits party order before the return controller");
                    stages.insert(phase.clone());
                    if transitions.last() != Some(&phase) {
                        transitions.push(phase.clone());
                    }
                    assert_eq!(db.turn, 0);
                    assert_eq!(
                        db.weather,
                        if phase == "AwaitScript" { 2 } else { 0 },
                        "entry ability must follow send-out and its message"
                    );
                    assert!(
                        state["numeric_hp"][0].as_bool().unwrap()
                            && state["numeric_hp"][2].as_bool().unwrap()
                    );
                    let active = if incoming_player {
                        &db.player[target / 2]
                    } else {
                        &db.enemy[target / 2]
                    };
                    if matches!(
                        phase.as_str(),
                        "SwitchIn"
                            | "WaitSwitchIn"
                            | "PrintIncoming"
                            | "IncomingText"
                            | "EntryEffects"
                            | "AwaitScript"
                    ) {
                        assert_eq!(active.mon.species, "GROUDON");
                        if phase != "EntryEffects" && phase != "AwaitScript"
                            || state["entry"].is_null()
                            || state["entry"] == "DataHp"
                        {
                            assert_eq!(
                                active.mon.hp,
                                if phase == "AwaitScript" {
                                    active.mon.max_hp - active.mon.max_hp / 8
                                } else {
                                    active.mon.max_hp
                                },
                                "Spikes cannot precede bar completion"
                            );
                        } else {
                            assert_eq!(active.mon.hp, active.mon.max_hp - active.mon.max_hp / 8);
                        }
                    } else {
                        assert_ne!(active.mon.species, "GROUDON");
                    }
                    if phase == "DataUpdate" {
                        assert_eq!(state["packet"], "GROUDON");
                        assert!(state["mon_hidden"][target].as_bool().unwrap());
                    }
                    if phase == "WaitSwitchIn" {
                        ball_frames += 1;
                    }
                    if !state["hp_bar"][target].is_null() {
                        bar_frames += 1;
                        assert_eq!(state["exec"], 1 << target);
                        assert_eq!(active.mon.hp, active.mon.max_hp);
                        if incoming_player {
                            assert_eq!(
                                db.player_party[db.slot_party_index[target / 2]].hp,
                                active.mon.max_hp
                            );
                        }
                    }
                    if phase == "IncomingText" {
                        assert_eq!(state["exec"], 0);
                        assert!(state["ball_active"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .all(|b| b == false));
                        assert!(!state["mon_hidden"][target].as_bool().unwrap());
                        assert!(db.box_text().unwrap().contains("GROUDON was"));
                    }
                    saw_ball_task |= g.native_field_tasks.pool.slots.iter().any(|t| {
                        t.active
                            && matches!(
                                t.function,
                                crate::field_tasks::Function::Battle(
                                    crate::battle_sendout::TaskFunction::DoBall
                                )
                            )
                    });
                    let capture = phase == "EntryEffects"
                        || phase == "DataUpdate"
                        || phase == "IncomingText"
                        || (phase == "WaitSwitchIn" && ball_frames == 35);
                    if capture && capture_names.insert(phase.clone()) {
                        let rng = (g.rng.state(), g.rng.calls());
                        let pixels = raster(&mut g);
                        assert_eq!(pixels, raster(&mut g), "drawing must not run callbacks");
                        assert_eq!((g.rng.state(), g.rng.calls()), rng);
                        if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                            let name = format!(
                                "side{}_anim{}_{}.rgba",
                                u8::from(incoming_player),
                                u8::from(animate),
                                phase
                            );
                            std::fs::write(std::path::Path::new(&dir).join(name), pixels).unwrap();
                        }
                    }
                }
                let db = g.double_battle.as_ref().unwrap();
                if selected.is_some() && db.turn == 1 && matches!(db.phase, DPhase::Choose { .. }) {
                    break;
                }
                let toggle =
                    !numeric_selected && db.box_text().is_some_and(|s| s.starts_with("What will"));
                let mut input = InputState::new();
                if toggle {
                    input.press(GbButton::Start);
                    numeric_selected = true;
                } else if tick % 2 == 0 {
                    input.press(GbButton::A);
                }
                g.update(&input);
            }
            let db = g.double_battle.as_ref().unwrap();
            assert!(
                numeric_selected && saw_ball_task && ball_frames > 32 && bar_frames > 1,
                "real shared ball tasks were not reached"
            );
            assert_eq!(db.turn, 1, "round stalled: {}", db.studio_snapshot());
            for stage in [
                "WaitReturn",
                "DataUpdate",
                "SwitchIn",
                "WaitSwitchIn",
                "IncomingText",
                "EntryEffects",
            ] {
                assert!(stages.contains(stage), "missing {stage}");
            }
            assert_eq!(
                transitions,
                [
                    "SwitchOutAbility",
                    "Return",
                    "WaitReturn",
                    "GetData",
                    "DataUpdate",
                    "SwitchIn",
                    "WaitSwitchIn",
                    "PrintIncoming",
                    "IncomingText",
                    "EntryEffects",
                    "AwaitScript"
                ]
            );
            let target = selected.unwrap();
            let incoming = if incoming_player {
                &db.player[target / 2]
            } else {
                &db.enemy[target / 2]
            };
            assert_eq!(incoming.mon.species, "GROUDON");
            assert!(incoming.mon.hp < incoming.mon.max_hp);
            assert_eq!(db.weather, 2);
            assert!(db.native_replacement_debug().is_none());
            assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
            if !incoming_player {
                assert!(g.dex_seen.iter().any(|s| s == "GROUDON"));
            }
            let outgoing = if incoming_player {
                &db.player_party[target / 2]
            } else {
                &db.enemy_bench[0]
            };
            assert_eq!(
                outgoing.status,
                Some(StatusCondition::None),
                "Natural Cure follows the departing member"
            );
            // A second ordinary round must acquire a fresh resource owner and
            // use the now-reordered real party, with no leaked tasks or IDs.
            let mut second_movie = false;
            for tick in 0..32_000 {
                let db = g.double_battle.as_ref().unwrap();
                second_movie |= db
                    .native_replacement_debug()
                    .is_some_and(|s| s["phase"] == "WaitSwitchIn");
                if db.turn == 2 && matches!(db.phase, DPhase::Choose { .. }) {
                    break;
                }
                let mut input = InputState::new();
                if tick % 2 == 0 {
                    input.press(GbButton::A);
                }
                g.update(&input);
            }
            let db = g.double_battle.as_ref().unwrap();
            assert!(
                second_movie && db.turn == 2 && db.native_replacement_debug().is_none(),
                "second replacement did not release: {}",
                db.studio_snapshot()
            );
            assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
        }
    }
}

#[test]
fn game_spikes_faint_keeps_resources_through_exp_party_and_repeated_replacement() {
    for incoming_player in [false, true] {
        for cascade in [false, true] {
            let mut g = fixture(incoming_player, true);
            // A declared encounter: the dragged reserve has one HP. For the
            // cascade, its outgoing replacement also has one HP. No state is
            // injected once ordinary Game input begins.
            let db = g.double_battle.as_mut().unwrap();
            if incoming_player {
                db.player_party[2].hp = 1;
                db.player_party[2].friendship = 210;
                for slot in 0..2 {
                    db.player[slot].status = StatusCondition::None;
                    db.player[slot].mon.status = Some(StatusCondition::None);
                    if cascade {
                        db.player[slot].mon.hp = 1;
                    }
                    db.player_party[slot] = db.player[slot].mon.clone();
                }
                g.party = db.player_party.clone();
            } else {
                db.enemy_bench[0].hp = 1;
                for slot in 0..2 {
                    db.enemy[slot].status = StatusCondition::None;
                    db.enemy[slot].mon.status = Some(StatusCondition::None);
                    if cascade {
                        db.enemy[slot].mon.hp = 1;
                    }
                }
            }
            let mut captions = std::collections::HashSet::new();
            let mut returning_balls = 0;
            let mut party_opened = false;
            let mut exp_seen = false;
            let mut target = None;
            let mut captured = std::collections::HashSet::new();
            let mut capture_ink = std::collections::HashMap::new();
            let mut faint_frames = 0;
            let mut completed_tails = std::collections::HashSet::new();
            for tick in 0..40_000 {
                let db = g.double_battle.as_ref().unwrap();
                if let Some(returning) = db.replacement_return_debug() {
                    assert_eq!(returning["parent"], "ForcedMove");
                    if returning["stage"]
                        .as_str()
                        .unwrap()
                        .contains("phase: Return")
                    {
                        assert!(returning["current"].is_null());
                        assert_eq!(returning["target"], target.unwrap());
                        assert!(!returning["experience"]["printer"].as_bool().unwrap());
                        assert!(!returning["experience"]["learning"].as_bool().unwrap());
                        completed_tails.insert(returning["spikes_faints"].as_u64().unwrap());
                    }
                }
                if let Some(r) = db.native_replacement_debug() {
                    let id = r["target"].as_u64().unwrap() as usize;
                    target.get_or_insert(id);
                    assert_eq!(db.weather, 0, "a Spikes KO cannot activate Drought");
                    if r["entry"] == "FaintText" {
                        captions.insert(r["party_index"].as_u64().unwrap());
                    }
                    if r["fainted_replacement"] == true && r["phase"] == "WaitSwitchIn" {
                        returning_balls += 1;
                    }
                    if r["phase"] == "AwaitReplacement" {
                        assert!(r["mon_hidden"][id].as_bool().unwrap());
                        exp_seen |= db.box_text().is_some_and(|text| text.contains("EXP."));
                    }
                    if r["entry"] == "FaintClear" {
                        faint_frames += 1;
                    }
                    let label = format!(
                        "{}_{}",
                        r["phase"].as_str().unwrap(),
                        r["entry"].as_str().unwrap_or("none")
                    );
                    if r["entry"] == "FaintText"
                        || r["entry"] == "FaintClear"
                            && faint_frames == 6
                            && captured.insert(label.clone())
                    {
                        let state = (g.rng.state(), g.rng.calls());
                        let pixels = raster(&mut g);
                        assert_eq!(pixels, raster(&mut g));
                        assert_eq!(state, (g.rng.state(), g.rng.calls()));
                        if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                            // Retain the most complete visible caption, before
                            // the original prompt/EMPTYSTRING3 clears the box.
                            // This selects a review artifact, never game input.
                            let ink = (118..153)
                                .flat_map(|y| (8..232).map(move |x| (y * 240 + x) * 4))
                                .filter(|&i| {
                                    pixels[i] > 200 && pixels[i + 1] > 200 && pixels[i + 2] > 200
                                })
                                .count();
                            let best = capture_ink.entry(label.clone()).or_insert(0);
                            if ink > *best {
                                *best = ink;
                                std::fs::write(
                                    std::path::Path::new(&dir).join(format!(
                                        "faint_side{}_cascade{}_{}.rgba",
                                        u8::from(incoming_player),
                                        u8::from(cascade),
                                        label
                                    )),
                                    pixels,
                                )
                                .unwrap();
                            }
                        }
                    }
                }
                let db = g.double_battle.as_ref().unwrap();
                if !captions.is_empty() && db.turn == 1 && matches!(db.phase, DPhase::Choose { .. })
                {
                    break;
                }
                let mut input = InputState::new();
                if tick % 2 == 0 && !party_transition_owns_input(db) {
                    let button = if db.debug_phase() == "party" {
                        party_opened = true;
                        assert!(
                            !completed_tails.is_empty(),
                            "full moveend must precede the replacement menu"
                        );
                        assert!(
                            db.native_replacement_debug().is_some(),
                            "party return retains the battle resource owner"
                        );
                        if db.cursor < 2 {
                            GbButton::Down
                        } else {
                            GbButton::A
                        }
                    } else {
                        GbButton::A
                    };
                    input.press(button);
                }
                g.update(&input);
            }
            let db = g.double_battle.as_ref().unwrap();
            assert_eq!(db.turn, 1, "cascade stalled: {}", db.studio_snapshot());
            assert_eq!(captions.len(), if cascade { 2 } else { 1 });
            assert_eq!(completed_tails.len(), if cascade { 2 } else { 1 });
            assert!(
                returning_balls > 30,
                "mandatory replacement did not run native ball callbacks"
            );
            assert_eq!(party_opened, incoming_player);
            if !incoming_player {
                assert!(exp_seen, "faint EXP was skipped");
            }
            let id = target.unwrap();
            let mon = if incoming_player {
                &db.player[id / 2].mon
            } else {
                &db.enemy[id / 2].mon
            };
            assert_ne!(mon.species, "GROUDON");
            assert_eq!(mon.hp == 0, cascade);
            assert_eq!(db.weather, 0);
            if incoming_player {
                assert_eq!(
                    db.player_party[2].friendship, 200,
                    "level difference of 30 at friendship >= 200 costs ten"
                );
            }
            assert!(db.native_replacement_debug().is_none());
            assert!(g
                .native_field_tasks
                .pool
                .slots
                .iter()
                .all(|task| !task.active));
        }
    }
}
