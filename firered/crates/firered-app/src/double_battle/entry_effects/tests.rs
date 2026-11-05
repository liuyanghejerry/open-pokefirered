use super::*;
use crate::double_battle::{action_finished::Terminal, Action, DoubleBattler};
use dotzuki_renderer::input::GbButton;
use firered_data::{encounters::EncounterRng, Mon, Pokedex};

fn board(abilities: [&str; 4]) -> DoubleBattle {
    let dex = Pokedex::load();
    let mons: [Mon; 4] = std::array::from_fn(|id| {
        let mut mon = Mon::new(&dex, "PORYGON", 30, &["SPLASH"]);
        mon.ability = Some(abilities[id].into());
        mon.speed = 200 - id as u16 * 20;
        mon
    });
    DoubleBattle::new_trainer_rng(
        &dex,
        &[mons[0].clone(), mons[2].clone()],
        "TEST",
        "TEST",
        0,
        vec![mons[1].clone(), mons[3].clone()],
        EncounterRng::from_native_state(1),
        false,
        0,
    )
}

#[test]
fn switch_in_arms_once_and_delayed_scan_prioritizes_all_intimidate_before_trace() {
    let mut b = board(["TRACE", "INTIMIDATE", "INTIMIDATE", "TRACE"]);
    b.messages.clear();
    for id in (0..4).rev() {
        let (side, slot) = battler_at(id);
        b.entry_abilities(side, slot);
        b.entry_abilities(side, slot);
    }
    assert!(b.messages.is_empty());
    assert_eq!(b.rng.calls(), 0);
    assert!(b
        .player
        .iter()
        .chain(&b.enemy)
        .all(|m| m.stages.attack == 0));
    let first = b.next_entry_effect().unwrap();
    assert_eq!((first.holder, first.trace), (1, false));
    b.entry_abilities(Side::Enemy, 0); // same switchineffects callback repeats
    let second = b.next_entry_effect().unwrap();
    assert_eq!((second.holder, second.trace), (2, false));
    let third = b.next_entry_effect().unwrap();
    assert_eq!((third.holder, third.trace), (0, true));
    let fourth = b.next_entry_effect().unwrap();
    assert_eq!((fourth.holder, fourth.trace), (3, true));
    assert!(b.next_entry_effect().is_none());
    assert_eq!(
        b.rng.calls(),
        2,
        "exactly one native coin per two-foe Trace"
    );
}

#[test]
fn trace_without_a_source_survives_action_cleanup_and_retries_after_replacement() {
    for second_alive in [true, false] {
        for second in ["NONE", "TRACE", "STURDY"] {
            let mut b = board(["TRACE", "NONE", "NONE", "NONE"]);
            b.entry_abilities(Side::Player, 0);
            for _ in 0..4 {
                assert!(b.next_entry_effect().is_none());
                b.clear_entry_action_flags();
            }
            assert_eq!(b.rng.calls(), 0);
            assert!(b.player[0].entry_flags.trace_pending);
            b.enemy[1].mon.ability = Some(second.into());
            if !second_alive {
                b.enemy[1].mon.hp = 0;
            }
            let effect = b.next_entry_effect();
            let eligible = second != "NONE" && second_alive;
            assert_eq!(effect.is_some(), eligible);
            assert_eq!(b.player[0].entry_flags.trace_pending, !eligible);
            assert_eq!(b.rng.calls(), 0, "single/zero eligible foe never draws");
            if eligible {
                assert_eq!(b.player[0].mon.ability.as_deref(), Some(second));
                assert!(
                    b.next_entry_effect().is_none(),
                    "copying Trace does not re-arm it"
                );
            }
        }
    }
}

#[test]
fn faint_and_replacement_clear_old_pending_flags_but_action_cleanup_does_not() {
    let mut b = board(["TRACE", "INTIMIDATE", "NONE", "NONE"]);
    b.entry_abilities(Side::Player, 0);
    b.entry_abilities(Side::Enemy, 0);
    b.clear_entry_action_flags();
    assert!(b.player[0].entry_flags.trace_pending && b.enemy[0].entry_flags.intimidate_pending);
    let dex = b.catalog.clone();
    b.player[0].mon.hp = 0;
    b.clear_fainted_battler(&dex, Side::Player, 0);
    let mon = b.enemy[0].mon.clone();
    b.install_battler(Side::Enemy, 0, DoubleBattler::switch_in(mon), false);
    assert!(b.next_entry_effect().is_none());
}

#[test]
fn traced_ability_is_live_only_and_reentry_uses_the_original_party_ability() {
    let mut b = board(["STURDY", "TRACE", "NONE", "NONE"]);
    b.entry_abilities(Side::Enemy, 0);
    assert!(b.next_entry_effect().unwrap().trace);
    assert_eq!(b.enemy[0].mon.ability.as_deref(), Some("STURDY"));
    // Further temporary changes cannot replace the original party identity.
    b.enemy[0].set_temporary_ability(Some("LEVITATE".into()));
    let outgoing = b.enemy[0].outgoing_party_mon();
    assert_eq!(outgoing.ability.as_deref(), Some("TRACE"));
    b.install_battler(Side::Enemy, 0, DoubleBattler::switch_in(outgoing), false);
    b.entry_abilities(Side::Enemy, 0);
    assert!(b.next_entry_effect().unwrap().trace);
}

#[test]
fn action_finish_waits_for_every_required_replacement_before_trace_draws() {
    let mut b = board(["TRACE", "STURDY", "NONE", "KEEN_EYE"]);
    b.messages.clear();
    b.entry_abilities(Side::Player, 0);
    let action = Action {
        side: Side::Player,
        slot: 0,
        move_name: "SPLASH".into(),
        target_side: Side::Enemy,
        target: 0,
        is_switch: false,
        is_item: false,
        item: None,
    };
    b.native_action_begin(&action);
    b.native_action_script_end(Terminal::End);
    // Declared simultaneous faint; this player reserve requires menu input.
    b.player[1].mon.hp = 0;
    b.player_party[1].hp = 0;
    let mut reserve = b.player_party[1].clone();
    reserve.hp = reserve.max_hp;
    b.player_party.push(reserve);
    let dex = b.catalog.clone();
    for _ in 0..4 {
        assert!(!b.native_action_poll(&dex));
        assert_eq!(b.player[0].mon.ability.as_deref(), Some("TRACE"));
        assert_eq!(b.rng.calls(), 0);
    }
}

#[test]
fn live_intimidate_preserves_pause_target_order_animation_and_guard_before_floor() {
    for animate in [true, false] {
        let mut b = board(["INTIMIDATE", "NONE", "NONE", "HYPER_CUTTER"]);
        b.anim_on = animate;
        b.text_speed = 2;
        b.enemy[1].stages.attack = -6;
        b.messages.clear();
        b.entry_abilities(Side::Player, 0);
        assert!(!b.poll_deferred_entry_effects());
        let mut page = b.live_strike.take().unwrap();
        let mut input = InputState::new();
        input.press(GbButton::A);
        for _ in 0..32 {
            assert!(!b.tick_entry_effect(&mut page, &input));
            assert_eq!(b.enemy[0].stages.attack, 0);
        }
        let mut animation_frames = 0;
        let mut guard_pause = 0;
        let mut captions = std::collections::HashSet::new();
        let mut finished = false;
        for frame in 0..3000 {
            input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            if b.tick_entry_effect(&mut page, &input) {
                finished = true;
                break;
            }
            match page.entry_effect.as_ref().unwrap().phase {
                Phase::Animation => animation_frames += 1,
                Phase::GuardPause(_) => guard_pause += 1,
                Phase::Text => {
                    captions.insert(b.messages[0].clone());
                }
                _ => {}
            }
        }
        assert!(
            finished && animation_frames > 32,
            "finished={finished}, animation={animation_frames}, phase={:?}, caption={:?}",
            page.entry_effect.as_ref().map(|e| e.phase),
            b.messages
        );
        assert_eq!(guard_pause, 32);
        assert_eq!(
            (b.enemy[0].stages.attack, b.enemy[1].stages.attack),
            (-1, -6)
        );
        assert!(captions
            .iter()
            .any(|s| s.contains("cuts Foe PORYGON's ATTACK!")));
        assert!(captions
            .iter()
            .any(|s| s.contains("HYPER CUTTER") && s.contains("prevented PORYGON's")));
        assert_eq!(b.rng.calls(), 0);
    }
}
