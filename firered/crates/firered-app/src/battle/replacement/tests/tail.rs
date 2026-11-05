use super::*;
use crate::battle::{
    action_finished::{Kind, Stage},
    native_action,
};

fn name(id: u32) -> Option<&'static str> {
    match id {
        0 => None,
        1 => Some("POUND"),
        45 => Some("GROWL"),
        226 => Some("BATON_PASS"),
        352 => Some("WATER_PULSE"),
        65535 => Some("UNAVAILABLE"),
        _ => panic!("unexpected source move {id}"),
    }
}

#[test]
fn single_switch_and_spikes_history_and_visibility_match_original_c() {
    let d = Pokedex::shared();
    let mut count = 0;
    for line in include_str!("../../../../tests/fixtures/switch_tail/trace.csv").lines() {
        let r: Vec<u32> = line.split(',').map(|n| n.parse().unwrap()).collect();
        let (a, t, full, profile) = (r[0] as usize, r[1] as usize, r[2] != 0, r[3]);
        if a >= 2 || t >= 2 {
            continue;
        }
        let mut b = battle(d);
        b.player_last_move = Some("GROWL".into());
        b.enemy_last_move = Some("GROWL".into());
        b.player_last_printed_move = Some("GROWL".into());
        b.enemy_last_printed_move = Some("GROWL".into());
        b.single_history.resulting = [Some("GROWL".into()), Some("GROWL".into())];
        b.single_history.landed = [Some("WATER_PULSE".into()), Some("WATER_PULSE".into())];
        b.player_last_hit_type = Some(11);
        b.enemy_last_hit_type = Some(11);
        b.native_single_action_actor(a);
        b.single_move_registers.target = t;
        b.single_move_registers.chosen = Some(
            match profile {
                7 => "BATON_PASS",
                8 => "UNAVAILABLE",
                _ => "POUND",
            }
            .into(),
        );
        if profile == 1 || profile >= 3 {
            b.native_move_marker |= native_action::OBEYS;
        }
        if profile >= 2 {
            b.native_move_marker |= native_action::ATTACKSTRING_PRINTED;
        }
        b.single_absent[a] = profile == 4;
        b.single_selected_absent[a] = profile == 5;
        if full {
            if a == 0 {
                b.player.hp = 0;
            } else {
                b.enemy.hp = 0;
            }
            b.native_single_move_fainted(a);
        }
        if profile == 6 {
            b.native_single_move_fainted(t);
        }
        let rng = (b.rng.state(), b.rng.calls());
        let mut visibility = 0;
        if full {
            b.single_replacement_choice();
            for phase in 0..3 {
                if let Some((id, visible)) = b.single_moveend_visibility(phase) {
                    assert!(visible);
                    visibility = visibility * 5 + u32::from(id) + 1;
                }
            }
            b.single_replacement_history();
        } else {
            b.native_single_mirror_move_end();
        }
        assert_eq!(
            (if a == 0 {
                &b.player_last_move
            } else {
                &b.enemy_last_move
            })
            .as_deref(),
            name(r[4]),
            "last: {line}"
        );
        assert_eq!(
            b.single_history.resulting[a].as_deref(),
            name(r[5]),
            "resulting: {line}"
        );
        assert_eq!(
            (if a == 0 {
                &b.player_last_printed_move
            } else {
                &b.enemy_last_printed_move
            })
            .as_deref(),
            name(r[6]),
            "printed: {line}"
        );
        assert_eq!(
            b.single_history.landed[t].as_deref(),
            name(r[7]),
            "landed: {line}"
        );
        assert_eq!(
            b.single_history.source[t].map(|v| v as u32).unwrap_or(255),
            r[8],
            "source: {line}"
        );
        assert_eq!(
            if t == 0 {
                b.player_last_hit_type
            } else {
                b.enemy_last_hit_type
            },
            Some(r[9] as u8),
            "type: {line}"
        );
        assert_eq!(
            b.single_history.mirror.last[t].as_deref(),
            name(r[10]),
            "mirror: {line}"
        );
        assert_eq!(
            b.single_history.mirror.from[t][a].as_deref(),
            name(r[11]),
            "mirror bank: {line}"
        );
        assert_eq!(visibility, r[12], "visibility requests: {line}");
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
        count += 1;
    }
    assert_eq!(count, 72);
}

#[test]
fn native_moveend_visibility_does_not_resurrect_the_fainted_sprite_or_touch_its_reused_slot() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.player.hp = 0;
    b.party[0].hp = 0;
    b.faint_hidden[0] = true;
    b.native_single_action_actor(0);
    b.single_move_registers.target = 1;
    b.play_steps(vec![
        Step::SingleReplacementVisible,
        Step::ShowText("returned".into()),
    ]);
    let mut hidden = false;
    let mut restored = false;
    for frame in 0..300 {
        if let Some(r) = &b.single_replacement.active {
            if r.reason == Reason::Visible && r.phase == Phase::MoveEnd {
                let n = &mut b.native_sendout.as_mut().unwrap().owner;
                assert!(n.live_battler_sprite(0).is_none());
                let target = n.live_battler_sprite(1).unwrap();
                if !hidden {
                    n.sprites.slot_mut(target).invisible = true;
                    hidden = true;
                }
                if r.tail.debug()["phase"] == 3 {
                    assert!(!n.sprites.slot(target).invisible);
                    restored = true;
                }
            }
        }
        if restored && !b.single_replacement_active() {
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    assert!(hidden && restored);
    assert!(b
        .native_sendout
        .as_ref()
        .unwrap()
        .owner
        .live_battler_sprite(0)
        .is_none());
    assert_eq!(b.player.hp, 0);
}

#[test]
fn retained_fire_damage_defrosts_before_immunity_items_and_history_with_native_responses() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for target in 0..2 {
        let mut b = battle(d);
        let mon = if target == 0 {
            &mut b.player
        } else {
            &mut b.enemy
        };
        mon.status = Some(StatusCondition::Freeze);
        if target == 0 {
            b.player_status = StatusCondition::Freeze;
            b.party[0].status = Some(StatusCondition::Freeze);
        } else {
            b.enemy_status = StatusCondition::Freeze;
        }
        b.begin_single_action(target ^ 1, Kind::Switch);
        b.native_single_action_actor(target ^ 1);
        b.single_move_registers.target = target;
        b.single_move_registers.special[target].special_damage = 23;
        b.single_move_registers.dynamic_type = 0x8A;
        b.play_steps(vec![
            Step::SingleReplacementMoveEnd,
            Step::ShowText("returned".into()),
        ]);
        let mut seen = false;
        let mut wait = 0;
        for frame in 0..1000 {
            assert_eq!(
                b.single_action_owner.pending().unwrap().stage,
                Stage::Script
            );
            if let Some(r) = &b.single_replacement.active {
                if r.reason == Reason::Defrost {
                    seen = true;
                    let phase = r.tail.debug()["phase"].as_u64().unwrap();
                    if (1..=3).contains(&phase) {
                        assert_eq!(b.healthbox_status(target == 0), StatusCondition::Freeze);
                        assert!((if target == 0 { &b.player } else { &b.enemy })
                            .status
                            .is_none());
                        if target == 0 {
                            assert!(b.party[0].status.is_none());
                        }
                    }
                    if phase == 2 && b.native_sendout.as_ref().unwrap().owner.state.exec_mask == 0 {
                        wait += 1;
                    }
                }
            }
            if seen && matches!(b.script.get(b.script_pos), Some(Step::SingleImmunityScan)) {
                break;
            }
            tick(&mut b, d, &c, frame);
        }
        assert!(seen);
        assert_eq!(wait, 64);
        assert_eq!(b.healthbox_status(target == 0), StatusCondition::None);
        assert!(matches!(
            b.script.get(b.script_pos),
            Some(Step::SingleImmunityScan)
        ));
        assert_eq!(b.single_action_owner.native_attacker(), target ^ 1);
        assert_eq!(b.single_move_registers.target, target);
    }
}
