use super::{
    tests::{board, give},
    *,
};
use firered_data::battle::StatKind;

#[test]
fn leppa_uses_party_slots_caps_pp_and_preserves_temporary_battle_moves() {
    for id in 0..4 {
        for temporary in 0..3 {
            let mut b = board();
            let (side, slot) = battler_at(id);
            let mon = &mut b.battler_mut(side, slot).mon;
            mon.moves = vec![
                ("SPLASH".into(), 10),
                ("FIRE_BLAST".into(), 0),
                ("BLIZZARD".into(), 0),
            ];
            mon.pp_ups[1] = 3;
            let party = mon.moves.clone();
            b.battler_mut(side, slot).party_moves = party;
            if side == Side::Player {
                b.player_party[b.slot_party_index[slot]] = b.battler(side, slot).mon.clone();
            }
            give(&mut b, id, "LEPPA_BERRY");
            if temporary != 0 {
                let holder = b.battler_mut(side, slot);
                holder.mon.moves[1] = ("TACKLE".into(), 0);
                holder.transformed = temporary == 2;
            }
            let e = b.prepare_normal_item(side, slot, false).unwrap();
            assert!(e.caption.ends_with("restored FIRE BLAST's PP!"));
            assert_eq!(
                b.battler(side, slot).party_moves[1].1,
                0,
                "party controller has not returned"
            );
            assert_eq!(
                b.battler(side, slot).mon.moves[1].1,
                if temporary == 0 { 8 } else { 0 }
            );
            b.apply_held_item_immediate(e);
            let holder = b.battler(side, slot);
            assert_eq!(holder.persistent_moves()[1], ("FIRE_BLAST".into(), 8));
            assert_eq!(
                holder.persistent_moves()[2].1,
                0,
                "only the first exhausted slot"
            );
            if side == Side::Player {
                assert_eq!(b.player_party[slot].moves[1].1, 8);
            }
            assert_eq!(b.rng.calls(), 0);
        }
    }
    let mut b = board();
    give(&mut b, 0, "LEPPA_BERRY");
    b.player[0].mon.moves[0] = ("FIRE_BLAST".into(), 0);
    assert!(
        b.prepare_normal_item(Side::Player, 0, false).is_none(),
        "temporary zero PP does not exhaust a party move"
    );
}

#[test]
fn flavor_confusion_waits_for_heal_and_respects_own_tempo_existing_confusion_and_rng() {
    for (ability, confusion, draws) in [("NONE", 0, 1), ("OWN_TEMPO", 0, 0), ("NONE", 3, 0)] {
        let mut b = board();
        give(&mut b, 0, "FIGY_BERRY");
        b.player[0].mon.hp = 40;
        b.player[0].mon.max_hp = 160;
        b.player[0].mon.nature = 5; // Bold dislikes spicy.
        b.player[0].mon.ability = Some(ability.into());
        b.player[0].confusion = confusion;
        let e = b.prepare_normal_item(Side::Player, 0, false).unwrap();
        assert_eq!(
            (b.player[0].mon.hp, b.player[0].confusion, b.rng.calls()),
            (40, confusion, 0)
        );
        b.apply_held_item_immediate(e);
        assert_eq!(b.player[0].mon.hp, 60);
        assert_eq!(b.rng.calls(), draws);
        assert_eq!(b.player[0].confusion > 0, ability != "OWN_TEMPO");
        assert!(b.messages[1].ends_with("FIGY BERRY was too spicy!"));
        assert_eq!(b.messages.len(), if draws == 1 { 3 } else { 2 });
    }
}

#[test]
fn normal_item_gates_cover_second_pass_fainted_maxed_and_low_hp_limits() {
    for item in [
        "LEFTOVERS",
        "ORAN_BERRY",
        "SITRUS_BERRY",
        "BERRY_JUICE",
        "LEPPA_BERRY",
        "FIGY_BERRY",
        "LIECHI_BERRY",
        "LANSAT_BERRY",
        "STARF_BERRY",
    ] {
        let mut b = board();
        give(&mut b, 0, item);
        b.player[0].mon.hp = 1;
        b.player[0].mon.moves[0].1 = 0;
        assert!(
            b.prepare_normal_item(Side::Player, 0, true).is_none(),
            "{item}: ITEMS2"
        );
        b.player[0].mon.hp = 0;
        assert!(
            b.prepare_normal_item(Side::Player, 0, false).is_none(),
            "{item}: fainted"
        );
    }
    let mut b = board();
    give(&mut b, 0, "STARF_BERRY");
    b.player[0].mon.hp = 1;
    for kind in [
        StatKind::Attack,
        StatKind::Defense,
        StatKind::Speed,
        StatKind::SpAtk,
        StatKind::SpDef,
    ] {
        b.player[0].stages.modify(kind, 6);
    }
    assert!(b.prepare_normal_item(Side::Player, 0, false).is_none());
    assert_eq!(b.rng.calls(), 0);
    b.player[0].stages.sp_def = 5;
    let e = b.prepare_normal_item(Side::Player, 0, false).unwrap();
    assert_eq!(
        b.player[0].stages.sp_def, 5,
        "statbuffchange follows held-item animation"
    );
    assert!(b.rng.calls() > 0);
    b.apply_held_item_immediate(e);
    assert_eq!(b.player[0].stages.sp_def, 6);
    assert!(b.messages[0].contains("sharply rose!"));
    give(&mut b, 0, "LEFTOVERS");
    b.player[0].mon.hp = 160;
    b.player[0].mon.max_hp = 161;
    let e = b.prepare_normal_item(Side::Player, 0, false).unwrap();
    b.apply_held_item_immediate(e);
    assert_eq!(b.player[0].mon.hp, 161);
    assert_eq!(b.player[0].mon.held_item.as_deref(), Some("LEFTOVERS"));
}

#[test]
fn pinch_stat_script_keeps_animation_exception_and_substitute_controller_gate() {
    use crate::double_battle::Action;
    use dotzuki_renderer::input::{GbButton, InputState};
    for animate in [false, true] {
        for substitute in [false, true] {
            for hidden in [false, true] {
                let mut b = board();
                b.live_action_callbacks = true;
                b.anim_on = animate;
                give(&mut b, 0, "LIECHI_BERRY");
                b.player[0].mon.hp = 1;
                b.player[0].sub_hp = if substitute { 10 } else { 0 };
                if hidden {
                    b.player[0].charging = true;
                    b.player[0].locked_action = Some(Action {
                        side: Side::Player,
                        slot: 0,
                        move_name: "FLY".into(),
                        target_side: Side::Enemy,
                        target: 0,
                        is_switch: false,
                        is_item: false,
                        item: None,
                    });
                }
                b.ent_items(Side::Player, 0, false);
                let mut page = b.live_strike.take().unwrap();
                let mut held_frames = 0;
                let mut stat_frames = 0;
                let mut done = false;
                for tick in 0..4000 {
                    let phase = page.held_item.as_ref().unwrap().phase;
                    held_frames += usize::from(phase == flow::Phase::Animation);
                    stat_frames += usize::from(phase == flow::Phase::EffectAnimation);
                    if matches!(phase, flow::Phase::Animation | flow::Phase::Pause(_)) {
                        assert_eq!(b.player[0].stages.attack, 0);
                    }
                    let mut input = InputState::new();
                    if tick % 2 == 0 {
                        input.press(GbButton::A);
                    }
                    if b.tick_held_item(&mut page, &input) {
                        done = true;
                        break;
                    }
                }
                assert!(done);
                assert_eq!(held_frames > 0, animate && !substitute && !hidden);
                assert_eq!(
                    stat_frames > 0,
                    !substitute,
                    "playanimation stats precedes OFF and semi-invulnerability gates"
                );
                assert_eq!(b.player[0].stages.attack, 1);
                assert!(b.player[0].mon.held_item.is_none());
            }
        }
    }
}
