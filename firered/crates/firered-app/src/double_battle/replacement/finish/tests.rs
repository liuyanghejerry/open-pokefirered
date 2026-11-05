//! Command-level bank cases from unchanged original C. Game regressions own
//! the script entry, EXP, item/ability children and controller acknowledgements.
use super::*;
use crate::double_battle::Action;
use firered_data::Mon;

fn move_name(id: u32) -> Option<&'static str> {
    match id {
        0 => None,
        1 => Some("POUND"),
        45 => Some("GROWL"),
        226 => Some("BATON_PASS"),
        352 => Some("WATER_PULSE"),
        65535 => Some("UNAVAILABLE"),
        _ => panic!("unexpected original move {id}"),
    }
}

#[test]
fn ordinary_switch_history_commands_match_original_c_normal_and_spikes_tails() {
    let dex = Pokedex::load();
    let mut count = 0;
    for line in include_str!("../../../../tests/fixtures/switch_tail/trace.csv").lines() {
        let row: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (actor, target, full, profile) =
            (row[0] as usize, row[1] as usize, row[2] != 0, row[3]);
        let mut mon = Mon::new(&dex, "SNORLAX", 50, &["POUND", "SPLASH"]);
        mon.ability = None;
        mon.held_item = None;
        let mut b = DoubleBattle::new_trainer(
            &dex,
            &[mon.clone(), mon.clone()],
            "SWITCH_TAIL",
            "TRAINER",
            0,
            vec![mon.clone(), mon],
            41,
        );
        for id in 0..4 {
            let (side, slot) = battler_at(id);
            let bank = b.battler_mut(side, slot);
            bank.mon.hp = 100;
            bank.last_move = Some("GROWL".into());
            bank.last_resulting_move = Some("GROWL".into());
            bank.last_printed_move = Some("GROWL".into());
            bank.last_hit_move = Some("WATER_PULSE".into());
            bank.last_hit_by = None;
            bank.last_hit_type = Some(11);
        }
        let (side, slot) = battler_at(actor);
        let (target_side, target_slot) = battler_at(target);
        if profile == 4 {
            b.native_absent[actor] = true;
        }
        if profile == 5 {
            b.battler_mut(side, slot).mon.hp = 0;
            b.native_action_round();
            b.battler_mut(side, slot).mon.hp = 100;
        }
        b.current_chosen_move = Some(
            match profile {
                7 => "BATON_PASS",
                8 => "UNAVAILABLE",
                _ => "POUND",
            }
            .into(),
        );
        b.current_move = None;
        b.current_move_obeyed = profile == 1 || profile >= 3;
        let action = Action {
            side,
            slot,
            target_side,
            target: target_slot,
            move_name: "SWITCH".into(),
            is_switch: true,
            is_item: false,
            item: None,
        };
        b.native_action_actor(&action);
        b.native_global_target = target as u8;
        b.begin_native_switch(&action);
        if profile >= 2 {
            b.native_attack_string();
        }
        if full {
            b.battler_mut(side, slot).mon.hp = 0;
            b.native_move_fainted(side, slot);
        }
        if profile == 6 {
            b.native_move_fainted(target_side, target_slot);
        }
        let rng = (b.rng.state(), b.rng.calls());
        if full {
            b.prepare_switch_spikes_moveend();
            b.immunity_scan_immediate();
            b.moveend_held_restore_immediate();
            b.commit_native_move_pass();
        } else {
            b.immunity_scan_immediate();
            b.switch_mirror_moveend();
        }
        let attacker = b.battler(side, slot);
        let receiver = b.battler(target_side, target_slot);
        assert_eq!(
            attacker.last_move.as_deref(),
            move_name(row[4]),
            "last chosen: {line}"
        );
        assert_eq!(
            attacker.last_resulting_move.as_deref(),
            move_name(row[5]),
            "last resulting: {line}"
        );
        assert_eq!(
            attacker.last_printed_move.as_deref(),
            move_name(row[6]),
            "last printed: {line}"
        );
        assert_eq!(
            receiver.last_hit_move.as_deref(),
            move_name(row[7]),
            "last landed: {line}"
        );
        assert_eq!(
            receiver
                .last_hit_by
                .map(|(s, i)| battler_index(s, i) as u32)
                .unwrap_or(255),
            row[8],
            "source: {line}"
        );
        assert_eq!(receiver.last_hit_type, Some(row[9] as u8), "type: {line}");
        assert_eq!(
            b.mirror_move.last[target].as_deref(),
            move_name(row[10]),
            "mirror last: {line}"
        );
        assert_eq!(
            b.mirror_move.from[target][actor].as_deref(),
            move_name(row[11]),
            "mirror from: {line}"
        );
        assert_eq!(rng, (b.rng.state(), b.rng.calls()), "no hidden RNG: {line}");
        b.end_native_switch();
        count += 1;
    }
    assert_eq!(count, 288);
}

#[test]
fn replacement_attacker_item_matches_original_c_retained_damage_and_rng() {
    let dex = Pokedex::load();
    let mut count = 0;
    for line in include_str!("../../../../tests/fixtures/switch_tail/items.csv").lines() {
        let row: Vec<i64> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (actor, target, shell, profile) =
            (row[0] as usize, row[1] as usize, row[2] != 0, row[3]);
        let mon = Mon::new(&dex, "SNORLAX", 50, &["SPLASH"]);
        let mut b = DoubleBattle::new_trainer(
            &dex,
            &[mon.clone(), mon.clone()],
            "TAIL",
            "TRAINER",
            0,
            vec![mon.clone(), mon],
            41,
        );
        for id in 0..4 {
            let (side, slot) = battler_at(id);
            b.battler_mut(side, slot).mon.hp = 0;
        }
        let (side, slot) = battler_at(actor);
        let holder = b.battler_mut(side, slot);
        holder.mon.max_hp = 100;
        holder.mon.hp = match profile {
            3 => 0,
            4 => 100,
            _ => 90,
        };
        holder.mon.held_item = Some(if shell { "SHELL_BELL" } else { "KINGS_ROCK" }.into());
        b.native_action_item_actor(actor);
        b.rng = firered_data::EncounterRng::from_native_state(41);
        b.native_global_target = target as u8;
        b.current_move = None;
        b.script_registers.result = if profile == 1 { 0x20 } else { 0 };
        b.script_registers.damage = if profile == 2 { 0 } else { 20 };
        b.script_registers.special[target].first_damage = match profile {
            5 => 0,
            6 => u16::MAX,
            7 => 1,
            _ => 160,
        };
        b.script_registers.special[target].physical_damage = if profile == 8 { 0 } else { 20 };
        let hp = b.battler(side, slot).mon.hp;
        let effect = b.prepare_replacement_attacker_item();
        assert_eq!(b.rng.state(), row[4] as u32, "RNG: {line}");
        assert_eq!(
            b.script_registers.damage, row[5] as i32,
            "HP packet: {line}"
        );
        assert_eq!(
            b.script_registers.special[target].first_damage, row[6] as u16,
            "first damage: {line}"
        );
        assert_eq!(effect.is_some(), row[7] != 0, "child admission: {line}");
        assert_eq!(row[7], row[8]);
        assert_eq!(row[7], row[9]);
        assert_eq!(
            b.battler(side, slot).mon.hp,
            hp,
            "child must own the HP commit: {line}"
        );
        count += 1;
    }
    assert_eq!(count, 288);
}
