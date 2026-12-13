//! Real input reaches the replacement tails; no audio device or save writes.
use super::*;

#[test]
fn game_roar_returns_through_full_moveend_before_action_finished() {
    for animate in [false, true] {
        let mut g = fixture(false, animate);
        let b = g.double_battle.as_mut().unwrap();
        for bank in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            bank.mon.ability = Some("NONE".into());
            bank.status = StatusCondition::None;
            bank.mon.status = Some(StatusCondition::None);
        }
        let incoming = &mut b.enemy_bench[0];
        incoming.ability = Some("NONE".into());
        incoming.status = Some(StatusCondition::Burn);
        incoming.held_item = Some("RAWST_BERRY".into());
        let mut item_seen = false;
        let mut history_seen = false;
        let mut captured = false;
        for frame in 0..20_000 {
            let b = g.double_battle.as_ref().unwrap();
            if let Some(returning) = b.replacement_return_debug() {
                assert_eq!(returning["parent"], "ForcedMove");
                if returning["stage"].as_str().unwrap().starts_with("Tail(") {
                    assert!(returning["current"].is_null());
                    assert_eq!(returning["chosen"], "ROAR");
                    assert_eq!(b.action_finished_projection()["pending"]["stage"], "Script");
                    let item = b.held_item_projection();
                    if item["active"]["item"] == "RAWST_BERRY" {
                        item_seen = true;
                        assert_eq!(b.enemy[0].status, StatusCondition::None);
                        assert!(
                            b.action_finished_battlers_projection()[0]["last_resulting"].is_null()
                        );
                        if item["active"]["phase"] == "RemoveItem" && !captured {
                            captured = true;
                            let state = (g.rng.state(), g.rng.calls());
                            let pixels = raster(&mut g);
                            assert_eq!(pixels, raster(&mut g));
                            assert_eq!(state, (g.rng.state(), g.rng.calls()));
                            if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                                std::fs::write(
                                    std::path::Path::new(&dir)
                                        .join(format!("roar_berry_{}.rgba", u8::from(animate))),
                                    pixels,
                                )
                                .unwrap();
                            }
                        }
                    }
                    if returning["stage"].as_str().unwrap().contains("Return") {
                        let b = g.double_battle.as_ref().unwrap();
                        history_seen = true;
                        assert!(item_seen);
                        assert_eq!(b.player[0].last_move.as_deref(), Some("ROAR"));
                        assert!(
                            b.action_finished_battlers_projection()[0]["last_resulting"].is_null()
                        );
                        assert_eq!(b.enemy[0].mon.held_item, None);
                    }
                }
            }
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
        assert!(
            item_seen && history_seen && captured && b.turn == 1,
            "{}",
            b.studio_snapshot()
        );
        assert!(b.replacement_return_debug().is_none());
        assert!(b.native_replacement_debug().is_none());
        assert!(g
            .native_field_tasks
            .pool
            .slots
            .iter()
            .all(|task| !task.active));
    }
}

#[test]
fn game_fainted_replacement_spikes_retains_attack_damage_for_kings_rock() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = false;
    let make = |species, mv| {
        let mut mon = Mon::new(&g.pokedex, species, 100, &[mv]);
        mon.ability = Some("NONE".into());
        mon.ot_id = 0;
        mon.personality = 10000;
        mon.shiny = false;
        mon
    };
    let mut actor = make("SNORLAX", "POUND");
    actor.speed = 500;
    actor.held_item = Some("KINGS_ROCK".into());
    let mut victim = make("MAGIKARP", "SPLASH");
    victim.hp = 1;
    let mut reserve = make("GROUDON", "SPLASH");
    reserve.hp = 1;
    g.party = vec![actor, make("MAGIKARP", "SPLASH")];
    let enemy = vec![victim, make("MAGIKARP", "SPLASH"), reserve];
    let mut b = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "FAINT_TAIL",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    );
    b.spikes[1] = 1;
    g.double_battle = Some(Box::new(b));
    let mut tail_start = None;
    let mut checked = false;
    for frame in 0..20_000u64 {
        let b = g.double_battle.as_ref().unwrap();
        if let Some(returning) = b.replacement_return_debug() {
            assert_eq!(returning["parent"], "Fainted");
            let stage = returning["stage"].as_str().unwrap();
            if stage.starts_with("Tail(") && tail_start.is_none() {
                let registers = b.script_registers_debug();
                assert_eq!(registers["printed"], true);
                assert_eq!(registers["obeyed"], true);
                assert_eq!(registers["special"][1]["physical"], 1);
                assert!(returning["current"].is_null());
                assert_eq!(returning["chosen"], "POUND");
                tail_start = Some((frame, g.rng.calls()));
            }
            if stage.contains("phase: Return") && !checked {
                let (start_frame, start_calls) =
                    tail_start.expect("full tail before party request");
                assert_eq!(
                    g.rng.calls() - start_calls,
                    (frame - start_frame) * 2 + 1,
                    "VBlankIntr + VBlankCB_Battle draws per frame plus King's Rock before checking NONE/target HP"
                );
                assert_eq!(b.player[0].last_move.as_deref(), Some("POUND"));
                assert!(b.action_finished_battlers_projection()[0]["last_resulting"].is_null());
                assert_eq!(b.enemy[0].mon.hp, 0);
                checked = true;
            }
        }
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
    assert!(checked && b.turn == 1, "{}", b.studio_snapshot());
    assert!(b.replacement_return_debug().is_none());
    assert!(b.native_replacement_debug().is_none());
    assert_eq!(
        b.script_registers_debug()["special"][1]["physical"],
        0,
        "ActionFinished eventually clears the retained banks"
    );
}
