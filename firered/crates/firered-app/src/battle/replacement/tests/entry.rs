use super::*;
use crate::battle::BattleOutcome;

fn enter(b: &mut Battle, player: bool) {
    b.play_steps(vec![Step::SingleReplacementEntry { player }]);
}

#[test]
fn spikes_bar_and_printer_finish_before_hp_commit_and_the_64_frame_wait() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for player in [true, false] {
        for layers in 1..=3 {
            let mut b = battle(&d);
            b.player.hp = 160;
            b.player.max_hp = 160;
            b.party[0].hp = 160;
            b.party[0].max_hp = 160;
            b.enemy.hp = 160;
            b.enemy.max_hp = 160;
            b.enemy_spikes = layers;
            b.player_spikes = layers;
            b.player_sub = 31;
            b.enemy_sub = 29;
            b.player_took_phys = 23;
            b.enemy_took_special = 17;
            b.bide_stored = 37;
            b.enemy_bide_stored = 41;
            b.single_damage_record(0, 37, 23, Some(true));
            b.single_damage_record(1, 41, 17, Some(false));
            let banks = b.single_move_registers.special;
            let damage = 160 / ((5 - u16::from(layers)) * 2);
            enter(&mut b, player);
            let mut bar = false;
            let mut endpoint = false;
            let mut waits = 0;
            for frame in 0..4000 {
                if let Some(r) = b
                    .single_replacement_debug()
                    .filter(|r| !r["entry"].is_null())
                {
                    let state = &b.native_sendout.as_ref().unwrap().owner.state;
                    if r["entry"]["phase"] == "DataHp" {
                        assert_eq!(if player { b.player.hp } else { b.enemy.hp }, 160);
                        assert_eq!(b.party[0].hp, 160);
                        bar |= state.hp_bars[usize::from(!player)].is_some();
                        endpoint |= state.exec_mask == 0;
                    }
                    if r["entry"]["phase"] == "WaitSpikes" && state.exec_mask == 0 {
                        waits += 1;
                    }
                }
                if matches!(
                    b.script.get(b.script_pos),
                    Some(Step::SingleEntryEffects { .. })
                ) {
                    break;
                }
                tick(&mut b, &d, &c, frame);
            }
            assert!(bar && endpoint);
            assert_eq!(waits, 64, "A can accelerate printing, not Cmd_waitmessage");
            assert_eq!(if player { b.player.hp } else { b.enemy.hp }, 160 - damage);
            assert_eq!((b.player_sub, b.enemy_sub), (31, 29));
            assert_eq!((b.player_took_phys, b.enemy_took_special), (23, 17));
            assert_eq!((b.bide_stored, b.enemy_bide_stored), (37, 41));
            assert_eq!(b.single_move_registers.special, banks);
            assert_eq!(b.single_move_registers.damage, i32::from(damage));
            assert!(matches!(
                b.script.get(b.script_pos),
                Some(Step::SingleEntryEffects { .. })
            ));
        }
    }
}

#[test]
fn spikes_faint_restores_the_passed_substitute_then_clears_status_and_waits_for_acknowledgement() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for player in [true, false] {
        let mut b = battle(&d);
        b.player.hp = 1;
        b.party[0].hp = 1;
        b.enemy.hp = 1;
        b.player.max_hp = 160;
        b.enemy.max_hp = 160;
        b.enemy_spikes = 3;
        b.player_spikes = 3;
        b.player_sub = 31;
        b.enemy_sub = 29;
        b.player_status = StatusCondition::Poison;
        b.enemy_status = StatusCondition::Poison;
        b.player.status = Some(StatusCondition::Poison);
        b.enemy.status = Some(StatusCondition::Poison);
        b.player.friendship = 210;
        b.enemy.level = b.player.level + 30;
        enter(&mut b, player);
        let mut special = false;
        let mut native_faint = false;
        let mut printed = false;
        let mut returned = false;
        let mut pause = 0;
        let id = usize::from(!player);
        for frame in 0..5000 {
            if let Some(r) = b
                .single_replacement_debug()
                .filter(|r| !r["entry"].is_null())
            {
                let n = &b.native_sendout.as_ref().unwrap().owner;
                special |= n.state.health[id].special_active;
                native_faint |= matches!(n.state.controllers[id], sendout::Controller::Faint(_));
                if r["entry"]["phase"] == "FaintPause" && n.state.exec_mask == 0 {
                    pause += 1;
                }
                if r["entry"]["phase"] == "FaintClear" && n.state.exec_mask != 0 {
                    assert_eq!(
                        if player { b.player_sub } else { b.enemy_sub },
                        if player { 31 } else { 29 }
                    );
                    assert_eq!(
                        if player {
                            b.player_status
                        } else {
                            b.enemy_status
                        },
                        StatusCondition::Poison
                    );
                }
                if r["entry"]["phase"] == "EmptyString" {
                    printed = true;
                    assert!(n.live_battler_sprite(id as u8).is_none());
                    assert_eq!(if player { b.player_sub } else { b.enemy_sub }, 0);
                    assert_eq!(
                        if player {
                            b.player_status
                        } else {
                            b.enemy_status
                        },
                        StatusCondition::None
                    );
                }
            }
            if matches!(
                b.script.get(b.script_pos),
                Some(Step::SingleSpikesFaint { .. })
            ) {
                returned = true;
                break;
            }
            tick(&mut b, &d, &c, frame);
        }
        assert!(special && native_faint && printed && returned);
        assert_eq!(pause, 64);
        assert!(b.single_pending_faints[id]);
        if player {
            assert_eq!(b.player.friendship, 200);
            assert_eq!(b.party[0].friendship, 200);
        }
    }
}

#[test]
fn spikes_opponent_exp_is_after_faint_controller_and_before_returning_to_the_caller() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = battle(&d);
    b.enemy.hp = 1;
    b.enemy.max_hp = 160;
    b.player_spikes = 3;
    let exp = b.party[0].exp;
    let original_slot = b.enemy_slot;
    enter(&mut b, false);
    let mut faint = false;
    let mut move_end = false;
    for frame in 0..8000 {
        if b.enemy_slot == original_slot
            && b.single_replacement_debug()
                .is_some_and(|r| r["reason"] == "Entry")
        {
            assert_eq!(b.party[0].exp, exp);
            assert!(b.fainted_enemies.is_empty());
            faint |= b.single_replacement_debug().unwrap()["entry"]["fainted"] == true;
        } else if b
            .single_replacement_debug()
            .is_some_and(|r| r["reason"] == "Immunity")
        {
            assert!(
                b.party[0].exp > exp,
                "Spikes getexp precedes its MoveEnd immunity scan"
            );
            assert_eq!(b.fainted_enemies.len(), 1);
            move_end = true;
        }
        if faint && matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, &d, &c, frame);
    }
    assert!(faint && move_end);
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(
        b.enemy.species, "RATTATA",
        "HandleFaintedMon sends the next member before returning"
    );
    assert!(!b.single_pending_faints[1]);
    assert!(b.party[0].exp > exp);
    assert_eq!(b.fainted_enemies.len(), 1);
    assert!(!b.single_exp_due);
}

#[test]
fn spikes_without_a_selected_action_still_finishes_the_team_outcome() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for player in [true, false] {
        let mut b = battle(d);
        b.party.truncate(1);
        b.origin.truncate(1);
        b.enemy_queue.clear();
        b.enemy_queue_slots.clear();
        if player {
            b.player.hp = 1;
            b.party[0].hp = 1;
            b.enemy_spikes = 3;
        } else {
            b.enemy.hp = 1;
            b.player_spikes = 3;
        }
        enter(&mut b, player);
        for frame in 0..8000 {
            if b.outcome.is_some() {
                break;
            }
            tick(&mut b, d, &c, frame);
        }
        assert_eq!(
            b.outcome,
            Some(if player {
                BattleOutcome::Lost
            } else {
                BattleOutcome::Won
            })
        );
        assert!(b.single_action_owner.pending().is_none());
    }
}

#[test]
fn flying_and_levitate_entries_skip_spikes_without_allocating_a_healthbar() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for player in [true, false] {
        for name in ["PIDGEY", "GASTLY"] {
            let mut b = battle(&d);
            let mon = Mon::new(&d, name, 30, &["SPLASH"]);
            let hp = mon.hp;
            if player {
                b.player = mon.clone();
                b.party[0] = mon;
            } else {
                b.enemy = mon;
            }
            b.enemy_spikes = 3;
            b.player_spikes = 3;
            enter(&mut b, player);
            for frame in 0..400 {
                if let Some(n) = &b.native_sendout {
                    assert!(n.owner.state.hp_bars.iter().all(Option::is_none));
                }
                if matches!(
                    b.script.get(b.script_pos),
                    Some(Step::SingleEntryEffects { .. })
                ) {
                    break;
                }
                tick(&mut b, &d, &c, frame);
            }
            assert_eq!(if player { b.player.hp } else { b.enemy.hp }, hp);
            assert!(matches!(
                b.script.get(b.script_pos),
                Some(Step::SingleEntryEffects { .. })
            ));
        }
    }
}
