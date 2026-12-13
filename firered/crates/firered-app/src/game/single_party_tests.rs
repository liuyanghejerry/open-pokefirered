//! Actual Game input from battle entry through party/Summary and Reshow. No
//! runtime setters, audio output device or personal-save writes.
use super::*;
use dotzuki_engine::render_config::RenderConfig;

#[path = "single_party_tests/shift.rs"]
mod shift;
#[path = "single_party_tests/item_transfer.rs"]
mod item_transfer;

fn fixture(trainer: bool) -> FireRedGame {
    fixture_with_moves(trainer, &["SPLASH", "TACKLE"])
}

fn fixture_with_moves(trainer: bool, moves: &[&str]) -> FireRedGame {
    fixture_with_party(trainer, moves, |_| {})
}

fn fixture_with_party(trainer: bool, moves: &[&str], configure: impl FnOnce(&mut [Mon])) -> FireRedGame {
    let mut g = FireRedGame::new("Route1").unwrap();
    g.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.player_name = "RED".into();
    g.text_speed = 2;
    g.battle_anim = false;
    g.party = [
        "CHARMANDER",
        "SQUIRTLE",
        "BULBASAUR",
        "TOGEPI",
        "MAGIKARP",
        "BUTTERFREE",
    ]
    .map(|name| {
        let mut mon = Mon::new(&g.pokedex, name, 35, moves);
        mon.ot_id = g.trainer_id;
        mon.personality = 10000;
        mon.shiny = false;
        mon
    })
    .to_vec();
    g.party[3].is_egg = true;
    g.party[4].hp = 0;
    configure(&mut g.party);
    if trainer {
        g.start_trainer_battle("BUG_CATCHER_RICK");
    } else {
        g.start_wild_battle("PIDGEY", 5);
    }
    g
}

fn summary_ready(g: &mut FireRedGame) {
    wait(g, |g| state(g)["summary"]["ready"] == true);
}

#[test]
fn single_party_outbound_keeps_the_action_window_until_its_palette_reaches_black() {
    let mut g = fixture(false);
    opening(&mut g);
    tap(&mut g, GbButton::Down);
    let mut before = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    g.draw(&mut before);
    step(&mut g, Some(GbButton::A));
    for _ in 0..12 {
        let menu = state(&g);
        assert_eq!(menu["phase"], "BattleOut");
        let coeff = menu["visible_fade"][0].as_u64().unwrap() as u8;
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        g.draw(&mut fb);
        for y in 112..159 {
            for x in 118..238 {
                let expected = crate::fade::blend_rgb(
                    before.get_pixel(x, y).unwrap(),
                    crate::fade::FadeColor::Black,
                    coeff,
                );
                assert_eq!(
                    fb.get_pixel(x, y).unwrap(),
                    expected,
                    "action window at {x},{y}, fade {coeff}"
                );
            }
        }
        step(&mut g, None);
    }
}

#[test]
fn single_party_readkeys_summary_pages_and_member_return_preserve_the_party() {
    let mut g = fixture(false);
    g.button_mode = 1;
    opening(&mut g);
    open(&mut g);
    select(&mut g, 2);
    tap(&mut g, GbButton::Left);
    assert_eq!(state(&g)["cursor"], 0);
    tap(&mut g, GbButton::Right);
    assert_eq!(state(&g)["cursor"], 2);
    for keys in [
        [GbButton::A, GbButton::B],
        [GbButton::Up, GbButton::Down],
        [GbButton::Start, GbButton::Left],
    ] {
        let mut input = InputState::new();
        for key in keys {
            input.press(key);
        }
        g.update(&input);
        step(&mut g, None);
        assert_eq!(state(&g)["cursor"], 2);
        assert!(state(&g)["action"].is_null());
    }
    let party = state(&g)["party"].clone();
    tap(&mut g, GbButton::A);
    tap(&mut g, GbButton::Down);
    tap(&mut g, GbButton::A);
    summary_ready(&mut g);
    for page in ["Skills", "Moves"] {
        tap(&mut g, GbButton::Right);
        summary_ready(&mut g);
        assert_eq!(state(&g)["summary"]["page"], page);
    }
    tap(&mut g, GbButton::A);
    summary_ready(&mut g);
    assert_eq!(state(&g)["summary"]["page"], "MovesInfo");
    tap(&mut g, GbButton::A);
    tap(&mut g, GbButton::Down);
    summary_ready(&mut g);
    tap(&mut g, GbButton::A);
    summary_ready(&mut g);
    assert!(
        state(&g)["summary"]["swap"].is_null(),
        "in-battle details cannot reorder moves"
    );
    capture(&mut g, "move-details");
    tap(&mut g, GbButton::B);
    summary_ready(&mut g);
    tap(&mut g, GbButton::Down);
    summary_ready(&mut g);
    assert_eq!(state(&g)["summary"]["cursor"], 4, "Moves skips the egg");
    for _ in 0..2 {
        tap(&mut g, GbButton::Left);
        summary_ready(&mut g);
    }
    tap(&mut g, GbButton::Up);
    summary_ready(&mut g);
    assert_eq!(state(&g)["summary"]["cursor"], 3, "Info can visit the egg");
    tap(&mut g, GbButton::B);
    wait(&mut g, |g| state(g)["summary"].is_null());
    assert_eq!(state(&g)["cursor"], 3);
    assert_eq!(state(&g)["party"], party);
    tap(&mut g, GbButton::B);
    tap(&mut g, GbButton::Left);
    tap(&mut g, GbButton::Right);
    assert_eq!(
        state(&g)["cursor"],
        3,
        "new visit records its first left jump"
    );
    tap(&mut g, GbButton::L);
    assert_eq!(state(&g)["cursor"], 2);
    tap(&mut g, GbButton::R);
    assert_eq!(state(&g)["cursor"], 3);
    let mut held = InputState::new();
    held.press(GbButton::Down);
    let mut moves = 0;
    for frame in 0..65 {
        let old = state(&g)["cursor"].as_u64().unwrap();
        g.update(&held);
        let keys = crate::game::input_keys_snapshot();
        assert_eq!(keys.new_keys, if frame == 0 { 0x80 } else { 0 });
        if keys.repeated == 0x80 {
            let next = if old == 7 {
                0
            } else if old == 5 {
                7
            } else {
                old + 1
            };
            assert_eq!(state(&g)["cursor"], next);
            moves += 1;
        } else {
            assert_eq!(state(&g)["cursor"], old);
        }
        held.begin_frame();
    }
    assert!(moves > 1);
    assert!(state(&g)["response"].is_null());
    assert_eq!(state(&g)["party"], party);
}

#[test]
fn single_baton_pass_waits_for_its_move_and_keeps_pursuit_in_normal_turn_order() {
    for fast in [false, true] {
        let mut g = fixture_with_moves(false, &["BATON_PASS"]);
        g.battle_anim = fast;
        let b = g.battle.as_mut().unwrap();
        b.anim_on = fast;
        b.player.speed = if fast { 200 } else { 1 };
        b.enemy.speed = 100;
        b.enemy.moves = vec![("PURSUIT".into(), 20)];
        b.enemy.ability = Some("SHADOW_TAG".into());
        opening(&mut g);
        let hp = g.battle.as_ref().unwrap().player.hp;
        let pp = g.battle.as_ref().unwrap().player.moves[0].1;
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        assert!(
            g.battle.as_ref().unwrap().single_party_debug().is_none(),
            "selection cannot open a move's child"
        );
        for frame in 0..20_000 {
            if g.battle.as_ref().unwrap().single_party_debug().is_some() {
                break;
            }
            step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
        }
        wait(&mut g, |g| state(g)["phase"] == "Picking");
        assert_eq!(state(&g)["purpose"], "BatonPass");
        assert_eq!(g.battle.as_ref().unwrap().player.moves[0].1, pp - 1);
        assert_eq!(
            g.battle.as_ref().unwrap().enemy.moves[0].1,
            if fast { 20 } else { 19 }
        );
        if fast {
            assert_eq!(g.battle.as_ref().unwrap().player.hp, hp);
        } else {
            assert!(g.battle.as_ref().unwrap().player.hp < hp);
        }
        tap(&mut g, GbButton::B);
        assert!(state(&g)["response"].is_null());
        select(&mut g, 1);
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        return_to_battle(&mut g, "CHARMANDER");
        for frame in 0..20_000 {
            if g.battle.as_ref().unwrap().debug_phase() == "menu" {
                break;
            }
            step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
        }
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.debug_phase(), "menu");
        assert_eq!(b.player.species, "SQUIRTLE");
        assert_eq!(
            b.enemy.moves[0].1, 19,
            "Pursuit acts once, without an interception child"
        );
        open(&mut g);
        assert_eq!(
            state(&g)["party"][1]["moves"][0][1],
            pp - 1,
            "the passer retains spent PP"
        );
    }
}

fn step(g: &mut FireRedGame, key: Option<GbButton>) {
    let mut input = InputState::new();
    if let Some(key) = key {
        input.press(key);
    }
    g.update(&input);
}
fn tap(g: &mut FireRedGame, key: GbButton) {
    step(g, Some(key));
    step(g, None);
}
fn state(g: &FireRedGame) -> serde_json::Value {
    g.battle.as_ref().unwrap().single_party_debug().unwrap()
}
fn wait(g: &mut FireRedGame, ready: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..2400 {
        if ready(g) {
            return;
        }
        step(g, None);
    }
    panic!(
        "single party did not release callback: {} / {:?}",
        g.battle.as_ref().unwrap().debug_phase(),
        g.battle.as_ref().unwrap().single_party_debug()
    );
}
fn opening(g: &mut FireRedGame) {
    for frame in 0..20_000 {
        if g.battle.as_ref().unwrap().debug_phase() == "menu" {
            return;
        }
        step(g, (frame % 2 == 0).then_some(GbButton::A));
    }
    panic!("battle opening did not finish");
}
fn open(g: &mut FireRedGame) {
    if g.battle.as_ref().unwrap().debug_action_cursor() == 0 {
        tap(g, GbButton::Down);
    }
    assert_eq!(g.battle.as_ref().unwrap().debug_action_cursor(), 2);
    tap(g, GbButton::A);
    assert_eq!(state(g)["phase"], "BattleOut");
    wait(g, |g| state(g)["phase"] == "Picking");
}
fn select(g: &mut FireRedGame, target: u64) {
    for _ in 0..8 {
        let cursor = state(g)["cursor"].as_u64().unwrap();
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
    let s = state(g);
    panic!("party slot {target} unreachable: cursor={}, action={}, refusal={}", s["cursor"], s["action"], s["refusal"]);
}

pub(super) fn confirm_battle_party_member(g: &mut FireRedGame, target: u64) {
    wait(g, |g| {
        g.battle.as_ref().and_then(|b| b.single_party_debug())
            .is_some_and(|menu| menu["phase"] == "Picking")
    });
    select(g, target);
    tap(g, GbButton::A);
    tap(g, GbButton::A); // SEND OUT
    assert_eq!(state(g)["response"], format!("Member({target})"));
}
fn capture(g: &mut FireRedGame, name: &str) {
    let before = state(g);
    let rng = (g.rng.state(), g.rng.calls());
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    g.draw(&mut fb);
    let first = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(first, fb.data);
    assert_eq!(state(g), before);
    assert_eq!((g.rng.state(), g.rng.calls()), rng);
    if let Ok(dir) = std::env::var("FIRERED_SINGLE_PARTY_CAPTURE") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        fb.save_png(&dir.join(format!("{name}.png"))).unwrap();
    }
}
fn acknowledge(g: &mut FireRedGame, ability: bool) {
    assert_eq!(state(g)["refusal"], true);
    let mut input = InputState::new();
    input.press(GbButton::A);
    for _ in 0..1600 {
        g.update(&input);
        input.begin_frame();
        if state(g)["video"]["menus"]["printer"]["waiting_new_ab"] == true {
            break;
        }
    }
    let printer = state(g)["video"]["menus"]["printer"].clone();
    assert_eq!(printer["waiting_new_ab"], true);
    let ending: Vec<serde_json::Value> = if ability {
        vec![251.into(), 255.into()]
    } else {
        vec![252.into(), 9.into(), 255.into()]
    };
    assert!(printer["raw"].as_array().unwrap().ends_with(&ending));
    for _ in 0..12 {
        g.update(&input);
        input.begin_frame();
    }
    assert_eq!(
        state(g)["refusal"],
        true,
        "held A does not dismiss a new prompt"
    );
    capture(
        g,
        if ability {
            "ability-refusal"
        } else {
            "party-refusal"
        },
    );
    input.release(GbButton::A);
    g.update(&input);
    tap(g, GbButton::B);
    wait(g, |g| state(g)["refusal"] == false);
    assert!(state(g)["action"].is_null());
}
fn return_to_battle(g: &mut FireRedGame, outgoing: &str) {
    let party = g.party.clone();
    let calls = g.rng.calls();
    let mut frames = 0;
    let mut loaders = std::collections::BTreeSet::new();
    let mut hardware = false;
    let mut expected_vblank_draws = 0u64;
    while let Some(menu) = g.battle.as_ref().unwrap().single_party_debug() {
        assert_eq!(
            g.battle.as_ref().unwrap().player.species,
            outgoing,
            "menu selection cannot install a battler"
        );
        assert_eq!(
            g.party, party,
            "menu/Summary must not reorder the field party"
        );
        if menu["phase"] == "Reshow" {
            loaders.insert(menu["reshow"][0].as_u64().unwrap());
        }
        if menu["phase"] == "BattleIn" {
            hardware = true;
            assert!(menu["response"].is_string());
        }
        assert!(frames < 300);
        let battle_vb = g.battle.as_ref().is_some_and(|b| {
            b.single_party_battle_vblank() && b.battle_vblank_rng_active()
        });
        expected_vblank_draws += 1 + u64::from(battle_vb);
        step(g, None);
        frames += 1;
    }
    assert_eq!(loaders, (0..21).collect());
    assert!(hardware);
    // A selected switch starts turn preparation after the response; cancellation
    // is the branch that must consume only the game's VBlank draws.
    if g.battle.as_ref().unwrap().debug_phase() == "menu" {
        assert_eq!(g.rng.calls() - calls, expected_vblank_draws);
    }
}

#[test]
fn single_party_actions_egg_summary_cancel_and_switch_wait_for_the_real_return() {
    for trainer in [false, true] {
        let mut g = fixture(trainer);
        opening(&mut g);
        open(&mut g);
        capture(&mut g, "single-party");
        tap(&mut g, GbButton::A);
        assert_eq!(
            state(&g)["video"]["menus"]["action"],
            serde_json::json!([0, 0])
        );
        capture(&mut g, "shift-actions");
        tap(&mut g, GbButton::A);
        acknowledge(&mut g, false);
        select(&mut g, 4);
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        acknowledge(&mut g, false);
        select(&mut g, 3);
        tap(&mut g, GbButton::A);
        assert_eq!(
            state(&g)["video"]["menus"]["action"],
            serde_json::json!([1, 0])
        );
        capture(&mut g, "egg-actions");
        tap(&mut g, GbButton::A);
        wait(&mut g, |g| state(g)["summary"]["ready"] == true);
        capture(&mut g, "egg-summary");
        tap(&mut g, GbButton::B);
        wait(&mut g, |g| state(g)["summary"].is_null());
        assert_eq!(state(&g)["cursor"], 3);
        assert_eq!(state(&g)["action"], 0);
        tap(&mut g, GbButton::B);
        tap(&mut g, GbButton::B);
        return_to_battle(&mut g, "CHARMANDER");
        assert_eq!(g.battle.as_ref().unwrap().debug_action_cursor(), 2);
        open(&mut g);
        confirm_battle_party_member(&mut g, 1);
        return_to_battle(&mut g, "CHARMANDER");
        for frame in 0..16_000 {
            if g.battle.as_ref().unwrap().debug_phase() == "menu" {
                break;
            }
            step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
        }
        assert_eq!(g.battle.as_ref().unwrap().player.species, "SQUIRTLE");
        open(&mut g);
        let view = state(&g);
        assert_eq!(view["party"][0]["species"], "SQUIRTLE");
        assert_eq!(view["party"][1]["species"], "CHARMANDER");
        assert_eq!(view["party"][0]["hp"], g.battle.as_ref().unwrap().player.hp);
        assert_eq!(g.party[0].species, "CHARMANDER");
    }
}

#[test]
fn single_party_trapping_ability_refusals_and_exemptions_use_the_current_battlers() {
    for (ability, flying, levitate, steel, blocked) in [
        ("SHADOW_TAG", false, false, false, true),
        ("ARENA_TRAP", false, false, false, true),
        ("ARENA_TRAP", true, false, false, false),
        ("ARENA_TRAP", false, true, false, false),
        ("MAGNET_PULL", false, false, true, true),
        ("MAGNET_PULL", false, false, false, false),
    ] {
        let mut g = fixture(true);
        let b = g.battle.as_mut().unwrap();
        b.enemy.ability = Some(ability.into());
        if levitate {
            b.player.ability = Some("LEVITATE".into());
        }
        b.player.type_ids = vec![g
            .pokedex
            .type_id(if flying {
                "TYPE_FLYING"
            } else if steel {
                "TYPE_STEEL"
            } else {
                "TYPE_NORMAL"
            })
            .unwrap()];
        opening(&mut g);
        open(&mut g);
        select(&mut g, 1);
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        if blocked {
            acknowledge(&mut g, true);
            tap(&mut g, GbButton::B);
            return_to_battle(&mut g, "CHARMANDER");
            assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "menu");
        } else {
            assert_eq!(state(&g)["response"], "Member(1)");
        }
    }
}

#[test]
fn single_party_faint_replacement_ignores_cancel_and_returns_before_installing_the_choice() {
    let mut g = fixture(true);
    g.party[0].hp = 1;
    let b = g.battle.as_mut().unwrap();
    b.player.hp = 1;
    b.enemy.moves = vec![("TACKLE".into(), 35)];
    b.enemy.attack = 200;
    opening(&mut g);
    tap(&mut g, GbButton::A);
    tap(&mut g, GbButton::A);
    for frame in 0..20_000 {
        if g.battle.as_ref().unwrap().single_party_debug().is_some() {
            break;
        }
        step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
    }
    wait(&mut g, |g| state(g)["phase"] == "Picking");
    assert_eq!(state(&g)["purpose"], "Required");
    tap(&mut g, GbButton::B);
    assert_eq!(state(&g)["phase"], "Picking");
    assert!(state(&g)["response"].is_null());
    select(&mut g, 1);
    tap(&mut g, GbButton::A);
    tap(&mut g, GbButton::A);
    return_to_battle(&mut g, "CHARMANDER");
    for frame in 0..16_000 {
        if g.battle.as_ref().unwrap().debug_phase() == "menu" {
            break;
        }
        step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
    }
    assert_eq!(g.battle.as_ref().unwrap().player.species, "SQUIRTLE");
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "menu");
}

#[test]
fn single_switch_game_runs_recall_data_ball_and_return_in_order_without_reordering_field_party() {
    for trainer in [false, true] {
        let mut g = fixture(trainer);
        g.battle.as_mut().unwrap().enemy.moves = vec![("SPLASH".into(), 40)];
        opening(&mut g);
        let field_party = g.party.clone();
        for (slot, incoming) in [(1, "SQUIRTLE"), (2, "BULBASAUR")] {
            let outgoing = g.battle.as_ref().unwrap().player.species.clone();
            open(&mut g);
            select(&mut g, slot);
            tap(&mut g, GbButton::A);
            tap(&mut g, GbButton::A);
            return_to_battle(&mut g, &outgoing);
            let mut recall = false;
            let mut packet = false;
            let mut ball = false;
            let mut recall_frames = 0;
            let mut ball_frames = 0;
            for frame in 0..8000 {
                let b = g.battle.as_ref().unwrap();
                if let Some(r) = b.single_replacement_debug() {
                    let scene = b.native_sendout_debug().unwrap();
                    assert_eq!(g.party, field_party, "the battle owns its private party order");
                    if r["reason"] == "Switch" {
                        if r["phase"] == "WaitReturn" && !scene["recall"].is_null() {
                            assert_eq!(b.player.species, outgoing);
                            recall_frames += 1;
                            if recall_frames == 12 { capture_single_switch(&mut g, "recall"); }
                            recall = true;
                        } else if r["phase"] == "DataUpdate" {
                            assert!(recall);
                            assert_eq!(r["packet"], incoming);
                            assert_eq!(b.player.species, outgoing);
                            packet = true;
                        } else if scene["health"][0]["ball"] == true {
                            assert!(packet);
                            assert_eq!(b.player.species, incoming);
                            ball_frames += 1;
                            if ball_frames == 12 { capture_single_switch(&mut g, "ball"); }
                            ball = true;
                        }
                    }
                }
                if g.battle.as_ref().unwrap().debug_phase() == "menu" {
                    break;
                }
                step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
            }
            assert!(recall && packet && ball);
            assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "menu");
            assert_eq!(g.battle.as_ref().unwrap().player.species, incoming);
            capture_single_switch(&mut g, "returned");
        }
    }
}

fn capture_single_switch(g: &mut FireRedGame, name: &str) {
    let state = |g: &FireRedGame| {
        let b = g.battle.as_ref().unwrap();
        (b.single_replacement_debug(), b.native_sendout_debug(), b.debug_substitute_state(), g.rng.state(), g.rng.calls())
    };
    let before = state(g);
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(pixels, fb.data);
    assert_eq!(before, state(g), "drawing cannot execute a switch command");
    if let Ok(dir) = std::env::var("FIRERED_SINGLE_SWITCH_CAPTURE") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        fb.save_png(&dir.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
fn single_game_mirror_received_move_and_switch_immunity_use_real_input_and_return_to_menu() {
    let mut g=fixture_with_party(false,&["SPLASH","MIRROR_MOVE"],|party| {
        party[1].ability=Some("LIMBER".into());
        party[1].status=Some(firered_data::StatusCondition::Paralysis);
    });
    let b=g.battle.as_mut().unwrap();
    b.player.speed=1000;
    b.enemy.moves=vec![("TACKLE".into(),35)];
    b.enemy.hp=4000;b.enemy.max_hp=4000;
    opening(&mut g);
    step(&mut g,None);tap(&mut g,GbButton::A);tap(&mut g,GbButton::A);
    opening(&mut g);
    assert_eq!(g.battle.as_ref().unwrap().single_history_projection()["mirror"]["last"][0],"TACKLE");
    let hp=g.battle.as_ref().unwrap().enemy.hp;
    let pp=g.battle.as_ref().unwrap().player.moves[1].1;
    step(&mut g,None);tap(&mut g,GbButton::A);tap(&mut g,GbButton::Right);tap(&mut g,GbButton::A);
    let mut mirror=false;
    for frame in 0..12000 {
        let b=g.battle.as_ref().unwrap();
        let p=b.debug_substitute_state();
        if !mirror && p["present_prefix"]["script"]=="MirrorMove" && p["present_prefix"]["pc"]=="Pause"
            && p["present_prefix"]["counter"].as_u64().unwrap() > 40 {
            assert_eq!(b.player.moves[1].1,pp);
            capture_single_switch(&mut g,"mirror-prefix");mirror=true;
        }
        if g.battle.as_ref().unwrap().debug_phase()=="menu" {break;}
        step(&mut g,(frame%2==0).then_some(GbButton::A));
    }
    let b=g.battle.as_ref().unwrap();
    assert!(mirror && b.debug_phase()=="menu");
    assert!(b.enemy.hp<hp);assert_eq!(b.player.moves[1].1,pp-1);
    assert_eq!(b.single_history_projection()["resulting"][0],"TACKLE");
    step(&mut g,None);open(&mut g);select(&mut g,1);tap(&mut g,GbButton::A);tap(&mut g,GbButton::A);
    let mut immunity=false;
    for frame in 0..12000 {
        if !immunity && g.battle.as_ref().unwrap().single_replacement_debug().is_some_and(|r|
            r["reason"]=="Immunity" && r["immunity"]["phase"]=="Wait" && r["immunity"]["wait"].as_u64().unwrap()>40) {
            capture_single_switch(&mut g,"switch-immunity");immunity=true;
        }
        if g.battle.as_ref().unwrap().debug_phase()=="menu" {break;}
        step(&mut g,(frame%2==0).then_some(GbButton::A));
    }
    let b=g.battle.as_ref().unwrap();
    assert!(immunity && b.debug_phase()=="menu");
    assert_eq!(b.player.species,"SQUIRTLE");assert!(b.player.status.is_none());
    assert!(b.single_history_projection()["mirror"]["last"][1].is_null());
    capture_single_switch(&mut g,"immunity-returned");
}

#[test]
fn single_game_baton_pass_restores_the_receivers_status_before_returning_to_actions() {
    for animate in [false, true] {
        let mut g = fixture_with_party(true, &["BATON_PASS", "SPLASH"], |party| {
            party[1].status = Some(firered_data::StatusCondition::Paralysis);
            party[1].held_item = Some("CHERI_BERRY".into());
        });
        g.battle_anim = animate;
        let b = g.battle.as_mut().unwrap();
        b.anim_on = animate;
        b.enemy.moves = vec![("SPLASH".into(), 40)];
        b.player.speed = 1000;
        opening(&mut g);
        let field_party = g.party.clone();
        step(&mut g, None);
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        for frame in 0..12000 {
            if g.battle.as_ref().unwrap().single_party_debug().is_some_and(|s| s["phase"] == "Picking") { break; }
            let party = g.battle.as_ref().unwrap().single_party_debug().is_some();
            step(&mut g, (!party && frame % 2 == 0).then_some(GbButton::A));
        }
        assert_eq!(state(&g)["purpose"], "BatonPass");
        select(&mut g, 1);
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        return_to_battle(&mut g, "CHARMANDER");
        let mut caption = false;
        let mut animation_frames = 0;
        for frame in 0..16000 {
            let b = g.battle.as_ref().unwrap();
            assert_eq!(g.party, field_party, "battle keeps physical party/save ownership");
            if b.player.species == "SQUIRTLE"
                && (b.native_general_animation_label() == Some("General_HeldItemEffect")
                    || b.move_anim.as_ref().is_some_and(|a| a.script_label() == "General_HeldItemEffect"))
            {
                animation_frames += 1;
                assert_eq!(b.enemy.moves[0].1, 40);
                assert_eq!(b.player.held_item.as_deref(), Some("CHERI_BERRY"));
                if animation_frames == 24 { capture_single_switch(&mut g, "held-item-animation"); }
            }
            let b = g.battle.as_ref().unwrap();
            if !caption && b.single_replacement_debug().is_some_and(|r| r["reason"] == "HeldItemReturn"
                && r["items"]["phase"] == "Wait" && r["items"]["wait"].as_u64().unwrap() == 40) {
                assert_eq!(b.enemy.moves[0].1, 40);
                assert!(b.player.status.is_none());
                assert_eq!(b.player.held_item.as_deref(), Some("CHERI_BERRY"));
                assert_eq!(b.debug_substitute_state()["action_finished"]["pending"]["stage"], "Script");
                capture_single_switch(&mut g, if animate {"held-item-caption-on"} else {"held-item-caption-off"});
                caption = true;
            }
            if g.battle.as_ref().unwrap().debug_phase() == "menu" { break; }
            step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
        }
        let b = g.battle.as_ref().unwrap();
        assert!(caption && b.debug_phase() == "menu");
        assert_eq!(animation_frames > 0, animate);
        assert_eq!(b.player.species, "SQUIRTLE");
        assert!(b.player.status.is_none() && b.player.held_item.is_none());
        assert_eq!(b.enemy.moves[0].1, 39);
        capture_single_switch(&mut g, if animate {"held-item-returned-on"} else {"held-item-returned-off"});
    }
}

#[test]
fn single_spikes_game_repeats_native_faint_and_required_sendout_then_cancels_remaining_actions() {
    for baton in [false, true] {
        let mut g = fixture_with_party(true, &[if baton {"SUBSTITUTE"} else {"SPLASH"}, "BATON_PASS"], |party| {
            party[1].hp = 1;
            party[2].hp = 1;
        });
        let b = g.battle.as_mut().unwrap();
        b.enemy.moves = vec![("SPIKES".into(), 20)];
        b.player.speed = 1000;
        opening(&mut g);
        // Establish the hazard (and the passed substitute) through real moves.
        step(&mut g, None);
        tap(&mut g, GbButton::A);
        assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "moves");
        tap(&mut g, GbButton::A);
        for frame in 0..12000 {
            if g.battle.as_ref().unwrap().debug_phase() == "menu" { break; }
            step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
        }
        assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "menu");
        assert_eq!(g.battle.as_ref().unwrap().enemy.moves[0].1, 19,
            "hazard setup: {} {:?}, player {:?}", g.battle.as_ref().unwrap().enemy.species,
            g.battle.as_ref().unwrap().enemy.moves, g.battle.as_ref().unwrap().player.moves);
        let field_party = g.party.clone();
        if baton {
            assert!(g.battle.as_ref().unwrap().debug_substitute_state()["hp"][0].as_u64().unwrap() > 0);
            step(&mut g, None);
            tap(&mut g, GbButton::A);
            assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "moves");
            assert_eq!(g.battle.as_ref().unwrap().debug_move_cursor(), 0);
            tap(&mut g, GbButton::Right);
            tap(&mut g, GbButton::A);
            for frame in 0..12000 {
                if g.battle.as_ref().unwrap().single_party_debug().is_some_and(|s| s["phase"] == "Picking") { break; }
                let in_party = g.battle.as_ref().unwrap().single_party_debug().is_some();
                step(&mut g, (!in_party && frame % 2 == 0).then_some(GbButton::A));
            }
            assert_eq!(state(&g)["purpose"], "BatonPass");
        } else { open(&mut g); }
        select(&mut g, 1);
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        return_to_battle(&mut g, "CHARMANDER");
        let mut fainted = std::collections::BTreeSet::new();
        let mut required = Vec::new();
        let mut bar_frames = 0;
        let mut faint_frames = 0;
        let mut substitute_restored = false;
        for frame in 0..24000 {
            let b = g.battle.as_ref().unwrap();
            assert_eq!(g.party, field_party);
            if let Some(r) = b.single_replacement_debug() {
                if r["reason"] == "Entry" {
                    if r["entry"]["fainted"] == true {
                        fainted.insert(b.player.species.clone());
                    }
                    substitute_restored |= !b.native_sendout_debug().unwrap()["recall"].is_null();
                    if r["entry"]["phase"] == "DataHp" {
                        assert_eq!(b.player.hp, 1, "actual HP waits for the bar callback");
                        bar_frames += 1;
                        if bar_frames == 2 { capture_single_switch(&mut g, "spikes-bar"); }
                    }
                    if r["entry"]["phase"] == "FaintClear" {
                        faint_frames += 1;
                        if faint_frames == 12 { capture_single_switch(&mut g, "spikes-faint"); }
                    }
                }
            }
            if g.battle.as_ref().unwrap().single_party_debug().is_some_and(|s| s["phase"] == "Picking") {
                assert_eq!(state(&g)["purpose"], "Required");
                assert!(state(&g)["action"].is_null());
                let outgoing = g.battle.as_ref().unwrap().player.species.clone();
                assert_eq!(g.battle.as_ref().unwrap().player.hp, 0);
                let ticket = &g.battle.as_ref().unwrap().debug_substitute_state()["action_finished"]["pending"];
                assert_eq!(ticket["stage"], "Script", "Spikes jumps to HandleFaintedMon before end2");
                assert!(ticket["terminal"].is_null(), "the abandoned switch/Baton tail must not end the action");
                capture_single_switch(&mut g, "spikes-required-party");
                let target = [2, 5][required.len()];
                required.push(outgoing.clone());
                select(&mut g, target);
                tap(&mut g, GbButton::A);
                tap(&mut g, GbButton::A);
                return_to_battle(&mut g, &outgoing);
            }
            let b = g.battle.as_ref().unwrap();
            if b.debug_phase() == "menu" { break; }
            let in_party = b.single_party_debug().is_some();
            step(&mut g, (!in_party && frame % 2 == 0).then_some(GbButton::A));
        }
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.debug_phase(), "menu");
        assert_eq!(b.player.species, "BUTTERFREE");
        assert_eq!(b.player.hp, b.player.max_hp, "the Flying survivor never pays Spikes");
        assert_eq!(b.enemy.moves[0].1, 19, "cancelallactions skips the opponent's selected move");
        assert_eq!(required, ["SQUIRTLE", "BULBASAUR"]);
        assert_eq!(fainted, ["SQUIRTLE".to_string(), "BULBASAUR".to_string()].into_iter().collect());
        assert!(bar_frames > 0 && faint_frames > 0);
        assert_eq!(substitute_restored, baton);
        assert_eq!(b.debug_substitute_state()["hp"][0], 0, "the second receiver cannot inherit the fainted substitute");
        capture_single_switch(&mut g, "spikes-returned");
    }
}

#[test]
fn wild_faint_game_uses_real_readkeys_for_question_party_return_and_escape() {
    for escape in [false, true] {
        let mut g = fixture_with_party(false, &["SPLASH"], |party| {
            party[0].hp = 1;
            party[0].speed = if escape { 300 } else { 1 };
        });
        let b = g.battle.as_mut().unwrap();
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b.enemy.speed = 100;
        b.enemy.ability = Some("SHADOW_TAG".into());
        opening(&mut g);
        tap(&mut g, GbButton::A);
        tap(&mut g, GbButton::A);
        for frame in 0..16000 {
            if g.battle.as_ref().unwrap().single_replacement_debug().is_some_and(|r| r["reason"] == "UseNext") { break; }
            step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
        }
        assert_eq!(g.battle.as_ref().unwrap().single_replacement_debug().unwrap()["reason"], "UseNext");
        // Hold A throughout printing and choice creation. The actual ReadKeys
        // edges must not turn the same held key into an implicit YES.
        let mut held = InputState::new();
        held.press(GbButton::A);
        for _ in 0..240 {
            g.update(&held);
            held.begin_frame();
        }
        let r = g.battle.as_ref().unwrap().single_replacement_debug().unwrap();
        assert_eq!(r["decision"]["phase"], "Input");
        assert_eq!(r["decision"]["cursor"], 0);
        assert_eq!(g.battle.as_ref().unwrap().player.hp, 0);
        assert!(g.battle.as_ref().unwrap().single_party_debug().is_none());
        capture_single_switch(&mut g, "wild-use-next");
        step(&mut g, None);
        tap(&mut g, if escape { GbButton::B } else { GbButton::A });
        if escape {
            for frame in 0..16000 {
                if g.battle.is_none() { break; }
                assert!(g.battle.as_ref().unwrap().single_party_debug().is_none());
                step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
            }
            assert!(g.battle.is_none());
            assert_eq!(g.party[0].hp, 0);
            assert_eq!(g.map.name(), "Route1");
        } else {
            wait(&mut g, |g| g.battle.as_ref().unwrap().single_party_debug().is_some_and(|m| m["phase"] == "Picking"));
            assert_eq!(state(&g)["purpose"], "Required");
            select(&mut g, 5);
            tap(&mut g, GbButton::A);
            tap(&mut g, GbButton::A);
            return_to_battle(&mut g, "CHARMANDER");
            opening(&mut g);
            let b = g.battle.as_ref().unwrap();
            assert_eq!(b.player.species, "BUTTERFREE");
            assert!(b.enemy.moves[0].1 < 35, "enemy Tackle spent PP to KO Charmander");
            assert_eq!(b.player.hp, b.player.max_hp);
            capture_single_switch(&mut g, "wild-replacement-return");
        }
    }
}

#[test]
fn single_battle_held_item_and_weather_vfx_drive_live_native_sendout() {
    let mut g = fixture_with_party(false, &["SANDSTORM", "SPLASH"], |party| {
        party[0].held_item = Some("LEFTOVERS".into());
        party[0].hp = party[0].max_hp - 10;
    });
    g.battle_anim = true;
    {
        let b = g.battle.as_mut().unwrap();
        b.anim_on = true;
        b.enemy.moves = vec![("SPLASH".into(), 40)];
        b.player.held_item = Some("LEFTOVERS".into());
        b.player.hp = b.player.max_hp - 10;
    }
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    opening(&mut g);
    g.draw(&mut fb);
    step(&mut g, None);
    g.draw(&mut fb);
    tap(&mut g, GbButton::A);
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "moves");
    tap(&mut g, GbButton::A);
    assert_ne!(g.battle.as_ref().unwrap().debug_phase(), "menu");

    let mut saw_native_weather = false;
    let mut saw_native_held_item = false;

    for frame in 0..4000 {
        let (label, phase) = {
            let b = g.battle.as_ref().unwrap();
            (
                b.native_general_animation_label().map(str::to_string),
                b.debug_phase().to_string(),
            )
        };
        if let Some(label) = label.as_deref() {
            if matches!(label, "General_Sandstorm" | "Move_SANDSTORM") {
                if !saw_native_weather {
                    g.draw(&mut fb);
                }
                saw_native_weather = true;
            } else if matches!(label, "General_HeldItemEffect" | "GrantingStarsEffect") {
                if !saw_native_held_item {
                    g.draw(&mut fb);
                }
                saw_native_held_item = true;
            }
        }
        if frame > 40 && phase == "menu" {
            break;
        }
        step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
    }

    let b = g.battle.as_ref().unwrap();
    assert_eq!(
        b.debug_phase(),
        "menu",
        "returned cleanly to turn-2 menu after Sandstorm + Leftovers end-turn VFX"
    );
    assert!(
        saw_native_weather,
        "end-turn Sandstorm weather VFX ran on NativeSendout"
    );
    assert!(
        saw_native_held_item,
        "end-turn Leftovers HeldItemEffect VFX ran on NativeSendout"
    );
}
