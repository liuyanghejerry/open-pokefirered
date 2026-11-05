use super::*;

#[test]
fn single_immunity_cures_all_original_kinds_without_hp_or_absence_gates() {
    let d = Pokedex::shared();
    for id in 0..2 {
        for ability in [
            "IMMUNITY",
            "OWN_TEMPO",
            "LIMBER",
            "INSOMNIA",
            "VITAL_SPIRIT",
            "WATER_VEIL",
            "MAGMA_ARMOR",
            "OBLIVIOUS",
        ] {
            let mut b = battle(d);
            b.player.ability = None;
            b.enemy.ability = None;
            let status = match ability {
                "LIMBER" => StatusCondition::Paralysis,
                "INSOMNIA" | "VITAL_SPIRIT" => StatusCondition::Sleep(3),
                "WATER_VEIL" => StatusCondition::Burn,
                "MAGMA_ARMOR" => StatusCondition::Freeze,
                _ => StatusCondition::Poison,
            };
            let (mon, s, toxic, confusion, love, nightmare) = if id == 0 {
                (
                    &mut b.player,
                    &mut b.player_status,
                    &mut b.player_toxic_turns,
                    &mut b.player_confusion,
                    &mut b.player_love,
                    &mut b.player_nightmare,
                )
            } else {
                (
                    &mut b.enemy,
                    &mut b.enemy_status,
                    &mut b.enemy_toxic_turns,
                    &mut b.enemy_confusion,
                    &mut b.enemy_love,
                    &mut b.enemy_nightmare,
                )
            };
            mon.ability = Some(ability.into());
            mon.hp = 0;
            mon.status = Some(status);
            *s = status;
            *toxic = 3;
            *confusion = 4;
            *love = 1;
            *nightmare = true;
            b.single_absent[id] = true;
            let rng = (b.rng.state(), b.rng.calls());
            let cure = b
                .next_single_immunity_cure()
                .expect("native scan has no HP/absent gate");
            assert_eq!(usize::from(cure.id), id);
            b.apply_single_immunity_cure(cure);
            let (s, toxic, confusion, love, nightmare) = if id == 0 {
                (
                    b.player_status,
                    b.player_toxic_turns,
                    b.player_confusion,
                    b.player_love,
                    b.player_nightmare,
                )
            } else {
                (
                    b.enemy_status,
                    b.enemy_toxic_turns,
                    b.enemy_confusion,
                    b.enemy_love,
                    b.enemy_nightmare,
                )
            };
            assert_eq!(
                s,
                if matches!(ability, "OWN_TEMPO" | "OBLIVIOUS") {
                    status
                } else {
                    StatusCondition::None
                },
                "{ability}"
            );
            assert_eq!(
                toxic,
                if matches!(ability, "OWN_TEMPO" | "OBLIVIOUS") {
                    3
                } else {
                    0
                }
            );
            assert_eq!(confusion, if ability == "OWN_TEMPO" { 0 } else { 4 });
            assert_eq!(love, if ability == "OBLIVIOUS" { 0 } else { 1 });
            assert_eq!(nightmare, !matches!(ability, "INSOMNIA" | "VITAL_SPIRIT"));
            assert!(b.next_single_immunity_cure().is_none());
            assert_eq!((b.rng.state(), b.rng.calls()), rng);
        }
    }
}

#[test]
fn single_immunity_native_status_printer_wait_and_icon_return_before_the_next_battler() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.player.ability = Some("LIMBER".into());
    b.player.status = Some(StatusCondition::Paralysis);
    b.player_status = StatusCondition::Paralysis;
    b.party[0].status = b.player.status;
    b.enemy.ability = Some("MAGMA_ARMOR".into());
    b.enemy.status = Some(StatusCondition::Freeze);
    b.enemy_status = StatusCondition::Freeze;
    b.native_single_action_actor(1);
    b.single_move_registers.target = 0;
    let rng = (b.rng.state(), b.rng.calls());
    b.play_steps(vec![Step::SingleImmunityScan]);
    let mut order = Vec::new();
    let mut waits = [0; 2];
    let mut icons = [false; 2];
    for frame in 0..4000 {
        if let Some(r) = b.single_replacement_debug() {
            let scan = &r["immunity"];
            if let Some(id) = scan["battler"].as_u64().map(|n| n as usize) {
                if order.last() != Some(&id) {
                    order.push(id);
                }
                assert_eq!(b.single_action_owner.native_attacker(), 1);
                assert_eq!(b.single_move_registers.target, 0);
                if id == 0 {
                    assert_eq!(
                        b.enemy_status,
                        StatusCondition::Freeze,
                        "next bank waits for the first icon"
                    );
                }
                assert_eq!(
                    if id == 0 {
                        b.player_status
                    } else {
                        b.enemy_status
                    },
                    StatusCondition::None
                );
                if id == 0 {
                    assert_eq!(
                        b.party[0].status, None,
                        "SetMonData response precedes printstring"
                    );
                }
                if scan["phase"] == "Wait"
                    && b.native_sendout.as_ref().unwrap().owner.state.exec_mask == 0
                {
                    waits[id] += 1;
                }
                icons[id] |= scan["phase"] == "Return";
            }
        }
        if order.len() == 2 && matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    assert_eq!(order, [0, 1]);
    assert_eq!(waits, [64, 64]);
    assert_eq!(icons, [true, true]);
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
}

#[test]
fn ordinary_single_switch_cures_the_incoming_status_before_the_selected_enemy_action() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.party[1].ability = Some("LIMBER".into());
    b.party[1].status = Some(StatusCondition::Paralysis);
    let pp = b.enemy.moves[0].1;
    tap(&mut b, d, &c, GbButton::Down);
    tap(&mut b, d, &c, GbButton::A);
    choose(&mut b, d, &c, 1);
    let mut scan = false;
    for frame in 0..5000 {
        if b.single_replacement_debug()
            .is_some_and(|v| v["reason"] == "Immunity")
        {
            scan = true;
            assert_eq!(b.enemy.moves[0].1, pp);
            let ticket = b.single_action_owner.pending().expect("switch still owns its tail");
            assert_eq!(ticket.stage, crate::battle::action_finished::Stage::Script);
            assert_eq!(ticket.terminal, None, "end2 waits for the immunity child to return");
        }
        if scan && matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    assert!(scan && matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "PIKACHU");
    assert_eq!(b.player_status, StatusCondition::None);
    assert_eq!(b.party[0].status, None);
    assert_eq!(b.enemy.moves[0].1, pp - 1);
}
