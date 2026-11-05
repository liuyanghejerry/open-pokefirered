use super::*;
use crate::double_battle::{DPhase, DoubleBattler};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{encounters::EncounterRng, Mon, Pokedex, TypeChart};

pub(super) fn board() -> DoubleBattle {
    let dex = Pokedex::load();
    let mons: [Mon; 4] = std::array::from_fn(|id| {
        let mut mon = Mon::new(&dex, "PORYGON", 30, &["SPLASH"]);
        mon.ability = Some("NONE".into());
        mon.speed = [10, 80, 100, 40][id];
        mon
    });
    let mut b = DoubleBattle::new_trainer_rng(
        &dex,
        &[mons[0].clone(), mons[2].clone()],
        "TEST",
        "TEST",
        20,
        vec![mons[1].clone(), mons[3].clone()],
        EncounterRng::from_native_state(1),
        false,
        0,
    );
    b.messages.clear();
    b.text_speed = 2;
    b
}

pub(super) fn give(b: &mut DoubleBattle, id: usize, item: &str) {
    let (side, slot) = battler_at(id);
    b.battler_mut(side, slot).mon.held_item = Some(item.into());
    if side == Side::Player {
        b.store_battler(slot);
    }
}

#[test]
fn switch_in_only_admits_white_herb_and_coin_not_status_or_hp_berries() {
    let mut b = board();
    for item in [
        "CHERI_BERRY",
        "CHESTO_BERRY",
        "PECHA_BERRY",
        "RAWST_BERRY",
        "ASPEAR_BERRY",
        "PERSIM_BERRY",
        "LUM_BERRY",
        "MENTAL_HERB",
        "SITRUS_BERRY",
    ] {
        give(&mut b, 0, item);
        let p = &mut b.player[0];
        p.status = StatusCondition::Paralysis;
        p.confusion = 4;
        p.infatuated = true;
        p.mon.hp = 1;
        p.stages.attack = -2;
        assert!(
            b.prepare_held_restore(Side::Player, 0, true).is_none(),
            "{item}"
        );
    }
    give(&mut b, 0, "WHITE_HERB");
    b.player[0].stages.defense = 3;
    b.player[0].stages.accuracy = -1;
    b.player[0].stages.evasion = -6;
    let e = b.prepare_held_restore(Side::Player, 0, true).unwrap();
    assert_eq!(
        (
            b.player[0].stages.attack,
            b.player[0].stages.defense,
            b.player[0].stages.accuracy,
            b.player[0].stages.evasion
        ),
        (0, 3, 0, 0)
    );
    assert!(!e.write_status && !e.update_icon);
    assert_eq!(b.player[0].mon.held_item.as_deref(), Some("WHITE_HERB"));
    assert_eq!(b.rng.calls(), 0);
}

#[test]
fn restoration_preserves_unrelated_volatile_states_and_uses_native_captions() {
    let cases = [
        (
            "CHERI_BERRY",
            StatusCondition::Paralysis,
            0,
            false,
            true,
            true,
            "cured paralysis!",
        ),
        (
            "CHESTO_BERRY",
            StatusCondition::Sleep(3),
            0,
            false,
            true,
            true,
            "woke it from its sleep!",
        ),
        (
            "PECHA_BERRY",
            StatusCondition::Poison,
            0,
            false,
            true,
            true,
            "cured poison!",
        ),
        (
            "RAWST_BERRY",
            StatusCondition::Burn,
            0,
            false,
            true,
            true,
            "healed its burn!",
        ),
        (
            "ASPEAR_BERRY",
            StatusCondition::Freeze,
            0,
            false,
            true,
            true,
            "defrosted it!",
        ),
        (
            "PERSIM_BERRY",
            StatusCondition::Poison,
            3,
            false,
            false,
            false,
            "snapped it out of confusion!",
        ),
        (
            "LUM_BERRY",
            StatusCondition::Sleep(3),
            3,
            false,
            true,
            true,
            "normalized its status!",
        ),
        (
            "LUM_BERRY",
            StatusCondition::None,
            3,
            false,
            true,
            true,
            "cured its confusion problem!",
        ),
        (
            "LUM_BERRY",
            StatusCondition::Freeze,
            0,
            false,
            true,
            true,
            "cured its ice problem!",
        ),
        (
            "MENTAL_HERB",
            StatusCondition::Burn,
            3,
            true,
            false,
            true,
            "cured its love problem!",
        ),
    ];
    for id in 0..4 {
        for (item, status, confusion, love, data, icon, caption) in cases {
            let mut b = board();
            give(&mut b, id, item);
            let (side, slot) = battler_at(id);
            let p = b.battler_mut(side, slot);
            p.status = status;
            p.mon.status = Some(status);
            p.confusion = confusion;
            p.infatuated = love;
            p.infatuated_by = Some((side.other(), 1));
            p.nightmare = true;
            p.toxic = u8::from(status == StatusCondition::Poison) * 3;
            let e = b.prepare_held_restore(side, slot, false).unwrap();
            assert_eq!(
                (e.actor, e.write_status, e.update_icon),
                (id, data, icon),
                "{item}"
            );
            assert!(e.caption.ends_with(caption), "{}", e.caption);
            assert_eq!(e.caption.starts_with("Foe "), side == Side::Enemy);
            let p = b.battler(side, slot);
            assert_eq!(p.status, if data { StatusCondition::None } else { status });
            assert_eq!(
                p.mon.status,
                Some(status),
                "no party write before controller"
            );
            assert_eq!(
                p.confusion,
                if matches!(item, "PERSIM_BERRY" | "LUM_BERRY") {
                    0
                } else {
                    confusion
                }
            );
            assert_eq!(
                p.nightmare,
                !(data && matches!(status, StatusCondition::Sleep(_)))
            );
            assert_eq!(
                p.toxic,
                if data {
                    0
                } else {
                    u8::from(status == StatusCondition::Poison) * 3
                }
            );
            assert!(!p.infatuated);
            assert_eq!(p.mon.held_item.as_deref(), Some(item));
            assert_eq!(b.rng.calls(), 0);
        }
    }
}

#[test]
fn normal_true_never_heals_hp_pp_or_activates_a_fainted_holder() {
    let mut b = board();
    for item in [
        "ORAN_BERRY",
        "SITRUS_BERRY",
        "BERRY_JUICE",
        "LEFTOVERS",
        "LEPPA_BERRY",
        "FIGY_BERRY",
        "LIECHI_BERRY",
        "STARF_BERRY",
        "LANSAT_BERRY",
    ] {
        give(&mut b, 0, item);
        b.player[0].mon.hp = 1;
        b.player[0].mon.moves[0].1 = 0;
        assert!(
            b.prepare_held_restore(Side::Player, 0, false).is_none(),
            "{item}"
        );
        assert_eq!(b.player[0].mon.hp, 1);
        assert_eq!(b.player[0].mon.moves[0].1, 0);
    }
    give(&mut b, 0, "LUM_BERRY");
    b.player[0].status = StatusCondition::Burn;
    b.player[0].mon.hp = 0;
    assert!(b.prepare_held_restore(Side::Player, 0, false).is_none());
    assert_eq!(b.player[0].status, StatusCondition::Burn);
    b.player[0].mon.hp = 1;
    give(&mut b, 0, "MENTAL_HERB");
    b.player[0].taunted = 3;
    b.player[0].tormented = true;
    assert!(b.prepare_held_restore(Side::Player, 0, false).is_none());
    assert_eq!(b.rng.calls(), 0);
}

#[test]
fn faint_action_boundary_checks_only_native_bank_zero_and_sets_attacker() {
    let mut b = board();
    b.live_action_callbacks = false;
    b.native_action_begin(&crate::double_battle::Action {
        side: Side::Enemy,
        slot: 1,
        move_name: "SPLASH".into(),
        target_side: Side::Player,
        target: 0,
        is_switch: false,
        is_item: false,
        item: None,
    });
    for id in 0..4 {
        give(&mut b, id, "PERSIM_BERRY");
        let (side, slot) = battler_at(id);
        b.battler_mut(side, slot).confusion = 3;
    }
    assert!(b.poll_after_entry_item());
    assert_eq!(b.player[0].confusion, 0);
    assert!(b.player[0].mon.held_item.is_none());
    for id in 1..4 {
        let (side, slot) = battler_at(id);
        assert_eq!(b.battler(side, slot).confusion, 3);
        assert_eq!(
            b.battler(side, slot).mon.held_item.as_deref(),
            Some("PERSIM_BERRY")
        );
    }
    assert!(b.poll_after_entry_item());
    assert_eq!(b.messages.len(), 1);
    assert_eq!(
        b.action_finished_projection()["pending"]["native_attacker"],
        0
    );
}

#[test]
fn coin_latches_only_on_entry_and_survives_loss_or_switch_on_either_side() {
    for id in 0..4 {
        let mut b = board();
        let mut reserve = b.player_party[0].clone();
        reserve.held_item = Some("AMULET_COIN".into());
        b.player_party.push(reserve);
        give(&mut b, id, "AMULET_COIN");
        assert_eq!(b.money_multiplier(), 1, "holding alone is not entry");
        let (side, slot) = battler_at(id);
        b.switch_in_held_item(side, slot);
        assert_eq!(b.money_multiplier(), 2);
        b.battler_mut(side, slot).mon.held_item = None;
        let mon = b.battler(side, slot).mon.clone();
        b.install_battler(side, slot, DoubleBattler::switch_in(mon), false);
        assert_eq!(
            b.money_multiplier(),
            2,
            "loss or withdrawal does not reset latch"
        );
        assert!(b.live_strike.is_none() && b.messages.is_empty());
    }
}

#[test]
fn live_cure_orders_status_data_animation_text_badge_and_item_removal() {
    use flow::Phase;
    for animate in [true, false] {
        for substitute in [false, true] {
            let mut b = board();
            b.anim_on = animate;
            give(&mut b, 0, "CHESTO_BERRY");
            b.player[0].status = StatusCondition::Sleep(3);
            b.player[0].mon.status = Some(StatusCondition::Sleep(3));
            b.player_party[0].status = Some(StatusCondition::Sleep(3));
            b.player[0].nightmare = true;
            b.player[0].sub_hp = if substitute { 20 } else { 0 };
            assert!(!b.poll_after_entry_item());
            assert_eq!(b.player[0].status, StatusCondition::None);
            assert!(!b.player[0].nightmare);
            let mut page = b.live_strike.take().unwrap();
            assert_eq!(page.icon_holds[0], Some(Some(StatusCondition::Sleep(3))));
            let mut pause_frames = 0;
            let mut animation_frames = 0;
            let mut text_frames = 0;
            let mut finished = false;
            for frame in 0..4000 {
                let phase = page.held_item.as_ref().unwrap().phase;
                pause_frames += usize::from(matches!(phase, Phase::Pause(_)));
                animation_frames += usize::from(phase == Phase::Animation);
                text_frames += usize::from(phase == Phase::Text);
                if !matches!(phase, Phase::Data) {
                    assert_eq!(b.player_party[0].status, Some(StatusCondition::None));
                }
                if matches!(
                    phase,
                    Phase::Data
                        | Phase::DataController
                        | Phase::StartAnimation
                        | Phase::Pause(_)
                        | Phase::Animation
                        | Phase::AnimationController
                        | Phase::Caption
                        | Phase::Text
                        | Phase::Icon
                ) {
                    assert_eq!(page.icon_holds[0], Some(Some(StatusCondition::Sleep(3))));
                } else {
                    assert_eq!(page.icon_holds[0], None);
                }
                assert_eq!(
                    b.player[0].mon.held_item.is_none(),
                    matches!(phase, Phase::ItemData | Phase::End)
                );
                assert_eq!(b.player_party[0].held_item.is_none(), phase == Phase::End);
                let mut input = InputState::new();
                if frame % 2 == 0 {
                    input.press(GbButton::A);
                }
                if b.tick_held_item(&mut page, &input) {
                    finished = true;
                    break;
                }
            }
            assert!(finished && text_frames >= 64);
            assert_eq!(pause_frames, if animate { 0 } else { 32 });
            assert_eq!(animation_frames > 32, animate && !substitute);
            assert_eq!(b.player[0].last_consumed.as_deref(), Some("CHESTO_BERRY"));
            assert!(b.messages[0].ends_with("woke it from its sleep!"));
            assert_eq!(b.rng.calls(), 0);
        }
    }
}

#[test]
fn initial_items_wait_for_all_intimidate_and_trace_then_use_original_speed_order() {
    let mut b = board();
    let dex = b.catalog.clone();
    let chart = TypeChart::load();
    b.enemy[0].mon.ability = Some("INTIMIDATE".into());
    b.player[1].mon.ability = Some("INTIMIDATE".into());
    for id in 0..4 {
        give(&mut b, id, "WHITE_HERB");
    }
    b.begin_initial_entry();
    b.advance_initial_entry(&dex);
    let mut order = Vec::new();
    for frame in 0..12000 {
        if let Some(e) = b.live_strike.as_ref().and_then(|p| p.held_item.as_ref()) {
            if order.last() != Some(&e.actor) {
                for id in 0..4 {
                    let (side, slot) = battler_at(id);
                    assert_eq!(
                        b.battler(side, slot).stages.attack,
                        if id == e.actor || order.contains(&id) {
                            0
                        } else {
                            -1
                        }
                    );
                }
                order.push(e.actor);
            }
        }
        if b.phase != DPhase::Entry {
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update_ui(&dex, &chart, &input);
    }
    assert_eq!(b.phase, DPhase::Choose { slot: 0 });
    assert_eq!(order, [2, 1, 3, 0]);
    assert!(b
        .player
        .iter()
        .chain(&b.enemy)
        .all(|m| m.mon.held_item.is_none() && m.stages.attack == 0));
    assert!(b.messages.is_empty());
    assert_eq!(
        b.rng.calls(),
        0,
        "reusing initial sort must not add another RNG pass"
    );
}

#[test]
fn moveend_restoration_keeps_its_distinct_hp_data_and_lum_rules() {
    for id in 0..4 {
        for item in ["LUM_BERRY", "PERSIM_BERRY", "MENTAL_HERB", "WHITE_HERB"] {
            let mut b = board();
            give(&mut b, id, item);
            let (side, slot) = battler_at(id);
            let holder = b.battler_mut(side, slot);
            holder.mon.hp = 0;
            holder.status = StatusCondition::Sleep(3);
            holder.confusion = 4;
            holder.infatuated = true;
            holder.nightmare = true;
            holder.stages.attack = -3;
            assert!(
                b.prepare_held_restore(side, slot, false).is_none(),
                "NORMAL has an HP gate"
            );
            assert!(b.moveend_items_needed());
            assert_eq!(
                b.battler(side, slot).status,
                StatusCondition::Sleep(3),
                "probe is pure"
            );
            let e = b.next_moveend_held_restore().unwrap();
            assert_eq!(e.actor, id);
            assert_eq!(e.write_status, item != "WHITE_HERB");
            assert_eq!(
                e.update_icon,
                !matches!(item, "PERSIM_BERRY" | "WHITE_HERB")
            );
            if item == "LUM_BERRY" {
                assert!(e.caption.ends_with("cured its confusion problem!"));
                assert_eq!(b.battler(side, slot).status, StatusCondition::None);
                assert!(!b.battler(side, slot).nightmare);
            }
            assert_eq!(b.rng.calls(), 0);
        }
    }
}

#[test]
fn moveend_scan_awaits_each_item_and_preserves_the_move_attacker() {
    use crate::double_battle::{Action, DoubleStrikePhase};
    for animate in [false, true] {
        let mut b = board();
        b.anim_on = animate;
        let action = Action {
            side: Side::Enemy,
            slot: 1,
            move_name: "SPLASH".into(),
            target_side: Side::Player,
            target: 1,
            is_switch: false,
            is_item: false,
            item: None,
        };
        b.native_action_begin(&action);
        b.begin_native_move(Pokedex::shared(), &action);
        b.observe_native_action(&action);
        for id in 0..4 {
            give(&mut b, id, "PERSIM_BERRY");
            let (s, i) = battler_at(id);
            b.battler_mut(s, i).confusion = 3;
        }
        assert!(b.start_moveend_held_restore());
        assert!(
            b.player.iter().chain(&b.enemy).all(|p| p.confusion == 3),
            "nothing changes while prior messages print"
        );
        let mut page = b.live_strike.take().unwrap();
        assert_eq!(page.phase, DoubleStrikePhase::MoveEndReturn);
        let mut seen = Vec::new();
        let mut finished = false;
        for frame in 0..8000 {
            if let Some(e) = &page.held_item {
                if seen.last() != Some(&e.actor) {
                    seen.push(e.actor);
                }
                for id in e.actor + 1..4 {
                    let (s, i) = battler_at(id);
                    assert_eq!(b.battler(s, i).confusion, 3);
                }
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            if b.tick_moveend_items(&mut page, &input) {
                finished = true;
                break;
            }
            assert_eq!(
                b.action_finished_projection()["pending"]["native_attacker"],
                3
            );
        }
        assert!(finished);
        assert_eq!(seen, [0, 1, 2, 3]);
        assert!(!b.native_items_pending());
        assert!(b
            .player
            .iter()
            .chain(&b.enemy)
            .all(|p| p.confusion == 0 && p.mon.held_item.is_none()));
        assert_eq!(b.rng.calls(), 0);
    }
}

#[test]
fn moveend_does_not_run_hp_pp_pinch_or_leftovers_branches() {
    let mut b = board();
    for item in [
        "ORAN_BERRY",
        "SITRUS_BERRY",
        "BERRY_JUICE",
        "LEFTOVERS",
        "LEPPA_BERRY",
        "FIGY_BERRY",
        "LIECHI_BERRY",
        "STARF_BERRY",
        "LANSAT_BERRY",
    ] {
        give(&mut b, 3, item);
        b.enemy[1].mon.hp = 1;
        b.enemy[1].mon.moves[0].1 = 0;
        b.enemy[1].status = StatusCondition::Burn;
        b.enemy[1].confusion = 4;
        b.enemy[1].stages.attack = -6;
        assert!(!b.moveend_items_needed(), "{item}");
        assert!(b.next_moveend_held_restore().is_none());
    }
}
