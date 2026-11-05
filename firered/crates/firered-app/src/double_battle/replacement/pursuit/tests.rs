use super::*;
use firered_data::{Mon, StatusCondition};

fn action(id: usize, name: &str, target: usize) -> Action {
    let (side, slot) = battler_at(id);
    let (target_side, target) = battler_at(target);
    Action {
        side,
        slot,
        move_name: name.into(),
        target_side,
        target,
        is_switch: false,
        is_item: false,
        item: None,
    }
}

fn battle(dex: &Pokedex) -> DoubleBattle {
    let mut mon = Mon::new(
        dex,
        "UMBREON",
        50,
        &["PURSUIT", "PURSUIT", "PURSUIT", "PURSUIT"],
    );
    mon.ability = Some("NONE".into());
    DoubleBattle::new_trainer(
        dex,
        &[mon.clone(), mon.clone()],
        "PURSUIT_TEST",
        "TRAINER",
        1,
        vec![mon.clone(), mon],
        7,
    )
}

#[test]
fn original_c_admission_preserves_selected_roles_slots_and_try_finish_actions() {
    let dex = Pokedex::load();
    for line in include_str!("../../../../tests/fixtures/pursuit/admission.csv").lines() {
        let row: Vec<usize> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let (id, case) = (row[0], row[1]);
        let right = (id ^ 1) | 2;
        let left = right ^ 2;
        let mut b = battle(&dex);
        b.current_move = Some("POUND".into());
        b.current_chosen_move = Some("SKETCH".into());
        b.current_move_slot = Some((Side::Player, 0, 7));
        let mut selected = action(id, "NONE", id);
        selected.is_switch = true;
        let mut switch = Switch {
            action: selected,
            candidates: [
                (action(right, "PURSUIT", id), Some(3 - right)),
                (action(left, "PURSUIT", id), Some(3 - left)),
            ],
            next: 0,
            flags: 0,
            banded: false,
            caption_done: true,
            waiting_exp: false,
        };
        let (rs, ri) = battler_at(right);
        let (ls, li) = battler_at(left);
        let (ts, ti) = battler_at(id);
        match case {
            1 => b.battler_mut(rs, ri).status = StatusCondition::Sleep(3),
            2 => b.battler_mut(rs, ri).status = StatusCondition::Freeze,
            3 => b.battler_mut(rs, ri).status = StatusCondition::Paralysis,
            4 => b.battler_mut(rs, ri).truant_slack = true,
            5 => {
                switch.candidates[0].0.target ^= 1;
            }
            6 => switch.candidates[0].0.move_name = "TACKLE".into(),
            7 => switch.candidates[0].0.is_switch = true,
            8 => switch.candidates[0].0.is_item = true,
            9 => b.battler_mut(ts, ti).mon.hp = 0,
            10 => b.battler_mut(rs, ri).mon.hp = 0,
            11 => b.battler_mut(rs, ri).mon.moves[3 - right].1 = 0,
            12 => {
                b.battler_mut(rs, ri).flinched = true;
                b.battler_mut(rs, ri).confusion = 3;
            }
            13 => b.battler_mut(ls, li).status = StatusCondition::Sleep(1),
            14 => {
                b.battler_mut(ls, li).status = StatusCondition::Sleep(1);
                b.battler_mut(rs, ri).status = StatusCondition::Sleep(1);
            }
            _ => {}
        }
        let rng = (b.rng.state(), b.rng.calls());
        let mut sequence = 0;
        let mut mask = 0;
        while let Some((a, slot)) = b.next_switch_pursuit(&mut switch) {
            let actor = battler_index(a.side, a.slot);
            sequence = sequence * 10 + actor + 1;
            mask |= 1 << actor;
            assert_eq!(slot, 3 - actor, "{line}");
            if case == 15 {
                b.battler_mut(ts, ti).mon.hp = 0;
            }
        }
        assert_eq!(
            (
                sequence,
                mask,
                b.native_global_target as usize,
                b.current_move_slot.unwrap().2
            ),
            (row[2], row[3], row[4], row[5]),
            "{line}"
        );
        assert_eq!(
            b.current_move.as_deref(),
            Some(if row[6] == 228 { "PURSUIT" } else { "POUND" })
        );
        assert_eq!(b.current_chosen_move.as_deref(), Some("SKETCH"));
        let observed = b.action_finished_projection()["pursuit_consumed"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .fold(0, |bits, (i, v)| bits | (usize::from(v == true) << i));
        assert_eq!(observed, mask);
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
    }
}

#[test]
fn original_c_dark_damage_matches_items_critical_stages_screens_badges_and_absence() {
    let dex = Pokedex::load();
    let profiles = [
        ("UMBREON", "STARMIE", "NONE", "NONE"),
        ("UMBREON", "STARMIE", "BLACK_GLASSES", "NONE"),
        ("UMBREON", "STARMIE", "CHOICE_BAND", "NONE"),
        ("LATIAS", "LATIOS", "SOUL_DEW", "SOUL_DEW"),
        ("PIKACHU", "CLAMPERL", "LIGHT_BALL", "DEEP_SEA_SCALE"),
        ("CLAMPERL", "STARMIE", "DEEP_SEA_TOOTH", "NONE"),
        ("UMBREON", "STARMIE", "NONE", "NONE"),
    ];
    for line in include_str!("../../../../tests/fixtures/pursuit/damage.csv").lines() {
        let row: Vec<i32> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let id = row[0] as usize;
        let target = id ^ 1;
        let profile = row[1] as usize;
        let (aspecies, dspecies, aitem, ditem) = profiles[profile];
        let mut b = battle(&dex);
        for which in 0..4 {
            let (s, i) = battler_at(which);
            let live = b.battler_mut(s, i);
            let mut mon = Mon::new(
                &dex,
                if which == id { aspecies } else { dspecies },
                37,
                &["PURSUIT"],
            );
            mon.hp = 100;
            mon.max_hp = 100;
            mon.attack = 79;
            mon.defense = 67;
            mon.sp_atk = 111;
            mon.sp_def = 123;
            mon.ability = Some("NONE".into());
            mon.held_item = Some(
                if which == id {
                    aitem
                } else if which == target {
                    ditem
                } else {
                    "NONE"
                }
                .into(),
            );
            live.mon = mon;
        }
        let (as_, ai) = battler_at(id);
        let (ds, di) = battler_at(target);
        let (ps, pi) = battler_at(target ^ 2);
        b.battler_mut(ps, pi).mon.hp = 0;
        b.native_absent[target ^ 2] = row[5] != 0;
        let stages = [(0, 0), (-3, 4), (4, -3)][row[2] as usize];
        b.battler_mut(as_, ai).stages.sp_atk = stages.0;
        b.battler_mut(ds, di).stages.sp_def = stages.1;
        b.battler_mut(as_, ai).helping_hand = row[6] != 0;
        b.light_screen[target & 1] = row[4] as u8;
        b.badges.atk = profile & 1 != 0;
        b.badges.def = profile & 1 != 0;
        b.badges.sp_atk = profile & 1 != 0;
        if profile == 6 {
            b.battler_mut(as_, ai).mon.ability = Some("HUSTLE".into());
            b.battler_mut(ds, di).mon.ability = Some("MARVEL_SCALE".into());
            b.battler_mut(as_, ai).status = StatusCondition::Burn;
            b.battler_mut(ds, di).status = StatusCondition::Burn;
        }
        let mut p = Hit::new(action(id, "PURSUIT", target), 0, 0, false);
        p.critical = row[3] != 0;
        b.pursuit_base(&dex, &mut p);
        assert_eq!(p.base.as_ref().unwrap().damage, row[7], "{line}");
        assert_eq!(p.base.as_ref().unwrap().move_power, 40);
    }
}

#[test]
fn original_c_script_typecalc_retains_flags_between_pursuit_calls() {
    let dex = Pokedex::load();
    let mut b = battle(&dex);
    for line in include_str!("../../../../tests/fixtures/pursuit/type.csv").lines() {
        let r: Vec<i32> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let mut p = Hit::new(action(0, "PURSUIT", 1), 0, r[2] as u8, false);
        b.pursuit_base(&dex, &mut p);
        let s = p.base.as_mut().unwrap();
        s.damage = r[5];
        s.battlers[0].types = [if r[4] != 0 { 17 } else { 0 }; 2];
        s.battlers[1].types = [r[0] as u8, r[1] as u8];
        s.battlers[1].ability = if r[3] != 0 {
            native::native::ABILITY_WONDER_GUARD
        } else {
            0
        };
        b.pursuit_type(&mut p);
        assert_eq!((p.damage, p.flags), (r[6], r[7] as u8), "{line}");
    }
}

#[test]
fn pursuit_damage_uses_special_dark_base_and_post_base_multiplier() {
    let dex = Pokedex::load();
    let mut a = Mon::new(&dex, "UMBREON", 50, &["PURSUIT"]);
    let mut d = Mon::new(&dex, "STARMIE", 50, &["SPLASH"]);
    a.sp_atk = 111;
    d.sp_def = 123;
    a.ability = Some("NONE".into());
    d.ability = Some("NONE".into());
    let mut b = DoubleBattle::new_trainer(
        &dex,
        &[a.clone(), a],
        "PURSUIT_TEST",
        "TRAINER",
        1,
        vec![d.clone(), d],
        7,
    );
    let action = Action {
        side: Side::Player,
        slot: 0,
        move_name: "PURSUIT".into(),
        target: 0,
        target_side: Side::Enemy,
        is_switch: false,
        is_item: false,
        item: None,
    };
    let mut p = Hit::new(action, 0, 0, false);
    b.pursuit_base(&dex, &mut p);
    let normal = 22 * 111 * 40 / 123 / 50 + 2;
    assert_eq!(p.base.as_ref().unwrap().damage, normal * 2);
    b.pursuit_type(&mut p);
    assert_eq!(p.damage, normal * 2 * 15 / 10 * 2);
    assert_eq!(p.flags, 2);
}

#[test]
fn pursuit_pp_uses_pressure_and_preserves_temporary_moves_without_a_canceller() {
    let dex = Pokedex::load();
    for pp in [0, 1, 7] {
        for temporary in 0..3 {
            let mut b = battle(&dex);
            b.enemy[0].mon.ability = Some("PRESSURE".into());
            b.player[0].mon.moves[2].1 = pp;
            b.player[0].party_moves[2].1 = 7;
            b.player_party[0].moves[2].1 = 7;
            if temporary == 1 {
                b.player[0].transformed = true;
            }
            if temporary == 2 {
                b.player[0].party_moves[2].0 = "MIMIC".into();
            }
            let mut hit = Hit::new(action(0, "PURSUIT", 1), 2, 0, false);
            let rng = (b.rng.state(), b.rng.calls());
            b.pursuit_pay_pp(&mut hit);
            assert_eq!(b.player[0].mon.moves[2].1, pp.saturating_sub(2));
            assert_eq!(
                b.player[0].party_moves[2].1, 7,
                "permanent controller has not returned"
            );
            b.pursuit_commit_pp(&mut hit);
            assert_eq!(
                b.player[0].party_moves[2].1,
                if temporary == 0 && pp > 0 {
                    pp.saturating_sub(2)
                } else {
                    7
                }
            );
            assert_eq!(b.player_party[0].moves[2].1, b.player[0].party_moves[2].1);
            assert_eq!(rng, (b.rng.state(), b.rng.calls()));
        }
    }
}

#[test]
fn pursuit_partial_tail_preserves_history_and_uses_the_previous_chosen_register() {
    let dex = Pokedex::load();
    for (held, obeyed, chosen, lock) in [
        ("SHELL_BELL", false, "PURSUIT", None),
        ("CHOICE_BAND", false, "PURSUIT", None),
        ("CHOICE_BAND", true, "PURSUIT", Some("PURSUIT")),
        ("CHOICE_BAND", true, "STRUGGLE", None),
    ] {
        let mut b = battle(&dex);
        let old = "TACKLE".to_string();
        b.player[0].mon.hp = 50;
        b.player[0].mon.held_item = Some(held.into());
        b.player[0].last_move = Some(old.clone());
        b.player[0].last_printed_move = Some(old.clone());
        b.player[0].last_resulting_move = Some(old.clone());
        b.player[0].flinched = true;
        b.player[0].confusion = 3;
        b.enemy[0].mon.hp = 500;
        b.enemy[0].mon.max_hp = 500;
        b.enemy[0].mon.held_item = Some("LUM_BERRY".into());
        b.enemy[0].status = StatusCondition::Poison;
        b.current_chosen_move = Some(chosen.into());
        b.current_move_obeyed = obeyed;
        let mut selected = action(1, "NONE", 1);
        selected.is_switch = true;
        let mut switch = Switch {
            action: selected,
            candidates: [
                (action(0, "PURSUIT", 1), Some(2)),
                (action(2, "SPLASH", 1), Some(0)),
            ],
            next: 0,
            flags: 0,
            banded: false,
            caption_done: true,
            waiting_exp: false,
        };
        let (a, cell) = b.next_switch_pursuit(&mut switch).unwrap();
        let calls = b.rng.calls();
        b.pursuit_immediate(&dex, &mut switch, a, cell);
        assert_eq!(
            b.rng.calls() - calls,
            2,
            "crit and damage only, no accuracy/confusion/secondary/item draws"
        );
        assert_eq!(b.player[0].mon.hp, 50);
        assert_eq!(b.player[0].confusion, 3);
        assert_eq!(b.player[0].last_move.as_deref(), Some("TACKLE"));
        assert_eq!(b.player[0].last_printed_move.as_deref(), Some("TACKLE"));
        assert_eq!(b.player[0].last_resulting_move.as_deref(), Some("TACKLE"));
        assert_eq!(b.player[0].choiced.as_deref(), lock);
        assert_eq!(b.current_chosen_move.as_deref(), Some(chosen));
        assert_eq!(b.enemy[0].status, StatusCondition::Poison);
        assert_eq!(b.enemy[0].mon.held_item.as_deref(), Some("LUM_BERRY"));
        assert!(b.enemy[0].mon.hp < 500);
    }
}

#[test]
fn pursuit_contact_type_change_and_focus_band_persist_between_child_calls() {
    let dex = Pokedex::load();
    let mut b = battle(&dex);
    b.enemy[0].mon = Mon::new(&dex, "STARMIE", 50, &["SPLASH"]);
    b.enemy[0].mon.hp = 500;
    b.enemy[0].mon.max_hp = 500;
    b.enemy[0].mon.ability = Some("COLOR_CHANGE".into());
    let mut selected = action(1, "NONE", 1);
    selected.is_switch = true;
    let mut switch = Switch {
        action: selected,
        candidates: [
            (action(2, "PURSUIT", 1), Some(3)),
            (action(0, "PURSUIT", 1), Some(2)),
        ],
        next: 0,
        flags: 0,
        banded: false,
        caption_done: true,
        waiting_exp: false,
    };
    let (a, cell) = b.next_switch_pursuit(&mut switch).unwrap();
    b.pursuit_immediate(&dex, &mut switch, a, cell);
    assert_eq!(
        b.enemy[0].mon.type_ids,
        vec![dex.type_id("TYPE_DARK").unwrap()]
    );
    assert_eq!(switch.flags, 2);
    let (a, cell) = b.next_switch_pursuit(&mut switch).unwrap();
    b.pursuit_immediate(&dex, &mut switch, a, cell);
    assert_eq!(
        switch.flags, 0,
        "the second resistance cancels the inherited super-effective flag"
    );
    b.enemy[0].mon.hp = 1;
    b.enemy[0].mon.held_item = Some("FOCUS_BAND".into());
    let mut p = Hit::new(action(0, "PURSUIT", 1), 2, 2, true);
    p.damage = 100;
    let calls = b.rng.calls();
    b.pursuit_adjust(&mut p);
    assert!(p.banded);
    assert_eq!(p.damage, 0);
    assert_eq!(p.flags, 0x82);
    assert_eq!(
        b.rng.calls() - calls,
        2,
        "each adjust still rolls spread and Focus Band"
    );
    b.pursuit_result_strings(&mut p);
    assert_eq!(p.flags, 2);
}
