use super::*;
use crate::battle::action_finished::{Kind, Stage};

#[test]
fn single_moveend_items_match_original_c_status_stats_and_dispatch_matrix() {
    const ITEMS: [&str; 14] = [
        "CHERI_BERRY",
        "PECHA_BERRY",
        "RAWST_BERRY",
        "ASPEAR_BERRY",
        "CHESTO_BERRY",
        "PERSIM_BERRY",
        "MENTAL_HERB",
        "LUM_BERRY",
        "WHITE_HERB",
        "ORAN_BERRY",
        "LEPPA_BERRY",
        "LIECHI_BERRY",
        "LEFTOVERS",
        "SHELL_BELL",
    ];
    let d = Pokedex::shared();
    let rows = include_str!("../../../../tests/fixtures/switch_tail/restores.csv");
    let mut count = 0;
    for line in rows.lines() {
        let v: Vec<u32> = line.split(',').map(|n| n.parse().unwrap()).collect();
        let [id, item, profile, lower, alive] = <[u32; 5]>::try_from(&v[..5]).unwrap();
        for absent in [false, true] {
            let mut b = battle(d);
            b.single_absent[id as usize] = absent;
            b.native_single_action_actor(1);
            b.single_move_registers.target = 0;
            let (mon, status, toxic, confusion, love, nightmare, stages) = if id == 0 {
                (
                    &mut b.player,
                    &mut b.player_status,
                    &mut b.player_toxic_turns,
                    &mut b.player_confusion,
                    &mut b.player_love,
                    &mut b.player_nightmare,
                    &mut b.player_stages,
                )
            } else {
                (
                    &mut b.enemy,
                    &mut b.enemy_status,
                    &mut b.enemy_toxic_turns,
                    &mut b.enemy_confusion,
                    &mut b.enemy_love,
                    &mut b.enemy_nightmare,
                    &mut b.enemy_stages,
                )
            };
            mon.held_item = Some(ITEMS[item as usize].into());
            mon.hp = if alive != 0 { 90 } else { 0 };
            *status = match profile {
                1 | 9 => StatusCondition::Poison,
                2 | 8 => StatusCondition::Sleep(3),
                3 => StatusCondition::Paralysis,
                4 => StatusCondition::Burn,
                5 => StatusCondition::Freeze,
                _ => StatusCondition::None,
            };
            mon.status = (!status.is_none()).then_some(*status);
            *toxic = if profile == 9 { 3 } else { 0 };
            *confusion = if matches!(profile, 6 | 8) { 4 } else { 0 };
            *love = u8::from(profile == 7);
            *nightmare = matches!(profile, 2 | 8);
            stages.attack = if lower != 0 { -3 } else { 0 };
            stages.sp_atk = if lower != 0 { -5 } else { 0 };
            stages.speed = 2;
            let rng = (b.rng.state(), b.rng.calls());
            let effect = b.next_single_held_restore();
            assert_eq!(effect.is_some(), v[5] != 0, "{line}, absent={absent}");
            if let Some(effect) = effect {
                assert_eq!(u32::from(effect.id), id);
                assert_eq!(u32::from(effect.write_status), v[11]);
                assert_eq!(u32::from(effect.string_id), v[14]);
                if v[15] != 0 {
                    let condition = [
                        "",
                        "poison",
                        "sleep",
                        "paralysis",
                        "burn",
                        "ice",
                        "confusion",
                        "love",
                    ][v[15] as usize];
                    assert!(
                        effect
                            .caption
                            .ends_with(&format!("cured its {condition} problem!")),
                        "{line}"
                    );
                }
                assert_eq!(effect.update_icon, !matches!(v[14], 296 | 300));
                assert_eq!(v[12], 1);
                assert_eq!(v[13], v[11] << id);
            }
            let (mon, status, toxic, confusion, love, nightmare, stages) = if id == 0 {
                (
                    &b.player,
                    b.player_status,
                    b.player_toxic_turns,
                    b.player_confusion,
                    b.player_love,
                    b.player_nightmare,
                    b.player_stages,
                )
            } else {
                (
                    &b.enemy,
                    b.enemy_status,
                    b.enemy_toxic_turns,
                    b.enemy_confusion,
                    b.enemy_love,
                    b.enemy_nightmare,
                    b.enemy_stages,
                )
            };
            let raw_status = match status {
                StatusCondition::Sleep(n) => u32::from(n),
                StatusCondition::Poison if toxic != 0 => 128 | (u32::from(toxic) << 8),
                StatusCondition::Poison => 8,
                StatusCondition::Burn => 16,
                StatusCondition::Freeze => 32,
                StatusCondition::Paralysis => 64,
                _ => 0,
            };
            let raw_volatile =
                u32::from(confusion) | (u32::from(love) << 16) | (u32::from(nightmare) << 27);
            assert_eq!([raw_status, raw_volatile], [v[6], v[7]], "{line}");
            assert_eq!(
                [
                    i32::from(stages.attack) + 6,
                    i32::from(stages.sp_atk) + 6,
                    i32::from(stages.speed) + 6
                ],
                [v[8] as i32, v[9] as i32, v[10] as i32],
                "{line}"
            );
            assert_eq!(
                mon.held_item.as_deref(),
                Some(ITEMS[item as usize]),
                "removeitem is later"
            );
            assert_eq!(b.single_action_owner.native_attacker(), 1);
            assert_eq!(b.single_move_registers.target, 0);
            assert_eq!((b.rng.state(), b.rng.calls()), rng);
        }
        count += 1;
    }
    assert_eq!(count, 1120);
}

#[test]
fn single_moveend_items_wait_for_animation_text_icon_and_item_response_before_rescanning() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for animate in [false, true] {
        let mut b = battle(d);
        b.anim_on = animate;
        b.player.held_item = Some("LUM_BERRY".into());
        b.party[0].held_item = b.player.held_item.clone();
        b.player_status = StatusCondition::Sleep(3);
        b.player.status = Some(b.player_status);
        b.party[0].status = b.player.status;
        b.player_confusion = 4;
        b.player_nightmare = true;
        b.enemy.held_item = Some("CHERI_BERRY".into());
        b.enemy_status = StatusCondition::Paralysis;
        b.enemy.status = Some(b.enemy_status);
        b.begin_single_action(1, Kind::Move);
        b.native_single_action_actor(1);
        b.single_move_registers.target = 0;
        let pp = [b.player.moves[0].1, b.enemy.moves[0].1];
        b.play_steps(vec![Step::SingleMoveEndItems, Step::EndSingleSwitch]);
        let mut order = Vec::new();
        let mut waits = [0; 2];
        let mut pauses = [0; 2];
        let mut animations = [false; 2];
        let mut responses = [false; 2];
        for frame in 0..6000 {
            if let Some(effect) = &b.single_replacement.held {
                let id = usize::from(effect.id);
                if order.last() != Some(&id) {
                    order.push(id);
                }
                assert_eq!(
                    b.single_action_owner.pending().unwrap().stage,
                    Stage::Script
                );
                assert_eq!(b.single_action_owner.native_attacker(), 1);
                assert_eq!(b.single_move_registers.target, 0);
                assert_eq!([b.player.moves[0].1, b.enemy.moves[0].1], pp);
                if id == 0 {
                    assert_eq!(
                        b.enemy_status,
                        StatusCondition::Paralysis,
                        "next bank is still untouched"
                    );
                    assert_eq!(
                        b.party[0].status, None,
                        "data is written before animation/text"
                    );
                }
                if let Some(old) = effect.old_icon {
                    assert_eq!(b.healthbox_status(id == 0), old);
                }
                if matches!(
                    b.script.get(b.script_pos),
                    Some(Step::SingleHeldItemAnimation)
                ) {
                    pauses[id] += 1;
                }
                animations[id] |= b.move_anim.is_some();
                if let Some(r) = &b.single_replacement.active {
                    if r.reason == Reason::HeldItemReturn {
                        let phase = r.items.debug();
                        if phase["phase"] == "Wait"
                            && b.native_sendout.as_ref().unwrap().owner.state.exec_mask == 0
                        {
                            waits[id] += 1;
                        }
                        if phase["phase"] == "Return" {
                            responses[id] = true;
                            assert!((if id == 0 { &b.player } else { &b.enemy })
                                .held_item
                                .is_none());
                            if id == 0 {
                                assert!(b.party[0].held_item.is_none());
                            }
                        } else {
                            assert!(
                                (if id == 0 { &b.player } else { &b.enemy })
                                    .held_item
                                    .is_some(),
                                "item survives the icon response"
                            );
                        }
                    }
                }
            }
            if order.len() == 2 && matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            tick(&mut b, d, &c, frame);
        }
        assert!(
            matches!(b.phase, BattlePhase::Menu),
            "{:?}",
            b.single_replacement_debug()
        );
        assert_eq!(order, [0, 1]);
        assert_eq!(waits, [64, 64]);
        assert_eq!(pauses, if animate { [1, 1] } else { [32, 32] });
        assert_eq!(animations, [animate; 2]);
        assert_eq!(responses, [true; 2]);
        assert_eq!(
            (b.player_status, b.enemy_status),
            (StatusCondition::None, StatusCondition::None)
        );
        assert_eq!(b.player_confusion, 0);
        assert!(!b.player_nightmare);
        assert_eq!(b.player_last_consumed.as_deref(), Some("LUM_BERRY"));
        assert_eq!(b.enemy_last_consumed.as_deref(), Some("CHERI_BERRY"));
    }
}

#[test]
fn ordinary_surviving_switch_does_not_run_the_spikes_moveend_item_scan() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.enemy.held_item = Some("CHERI_BERRY".into());
    b.enemy_status = StatusCondition::Paralysis;
    b.enemy.status = Some(b.enemy_status);
    let pp = b.enemy.moves[0].1;
    tap(&mut b, d, &c, GbButton::Down);
    tap(&mut b, d, &c, GbButton::A);
    choose(&mut b, d, &c, 1);
    let mut finished = false;
    for frame in 0..6000 {
        assert!(
            b.single_replacement.held.is_none(),
            "ActionSwitch only runs case4 and case15"
        );
        assert_eq!(b.enemy.moves[0].1, pp);
        if b.single_action_owner.projection()["last"]["kind"] == "Switch" {
            finished = true;
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    assert!(finished);
    assert_eq!(b.player.species, "PIKACHU");
    assert_eq!(b.enemy_status, StatusCondition::Paralysis);
    assert_eq!(b.enemy.held_item.as_deref(), Some("CHERI_BERRY"));
}

#[test]
fn single_spikes_faint_runs_moveend_items_before_the_required_party_screen() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.enemy_spikes = 3;
    b.party[1].hp = 1;
    b.enemy.held_item = Some("LUM_BERRY".into());
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.status = Some(b.enemy_status);
    b.enemy_confusion = 4;
    b.enemy_nightmare = true;
    let pp = b.enemy.moves[0].1;
    tap(&mut b, d, &c, GbButton::Down);
    tap(&mut b, d, &c, GbButton::A);
    choose(&mut b, d, &c, 1);
    let mut item = false;
    for frame in 0..8000 {
        item |= b.single_replacement.held.is_some();
        assert_eq!(b.enemy.moves[0].1, pp);
        if b.single_party_debug()
            .is_some_and(|p| p["phase"] == "Picking")
        {
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    assert!(item);
    assert!(b
        .single_party_debug()
        .is_some_and(|p| p["purpose"] == "Required" && p["phase"] == "Picking"));
    assert_eq!(b.player.hp, 0);
    assert_eq!(b.enemy_status, StatusCondition::None);
    assert_eq!(b.enemy_confusion, 0);
    assert!(!b.enemy_nightmare);
    assert_eq!(b.enemy_last_consumed.as_deref(), Some("LUM_BERRY"));
}
