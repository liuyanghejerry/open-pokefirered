use super::*;

fn board() -> Battle {
    let d = Pokedex::shared();
    let mut mon = Mon::new(
        d,
        "SNORLAX",
        50,
        &["MIRROR_MOVE", "MIRROR_MOVE", "POUND", "AGILITY"],
    );
    mon.hp = 4000;
    mon.max_hp = 4000;
    mon.ability = None;
    mon.held_item = None;
    mon.moves[0].1 = 9;
    mon.moves[1].1 = 7;
    let mut b = Battle::new_trainer(d, vec![mon.clone()], vec![mon], "MIRROR".into(), 41);
    b.anim_on = false;
    b.text_speed = 2;
    b.phase = BattlePhase::Menu;
    b
}

fn native_name(id: u32) -> Option<String> {
    match id {
        0 => None,
        65535 => Some("UNAVAILABLE".into()),
        _ => Some(Pokedex::shared().move_by_id(id).unwrap().name.clone()),
    }
}

#[test]
fn single_mirror_original_c_chooser_preserves_one_source_draw_and_empty_failure() {
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/mirror_move/choose_single.csv").lines() {
        let row: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (actor, profile, seed) = (row[0] as usize, row[1], row[2]);
        let mut h = firered_data::battle::mirror_move::History::<2>::default();
        h.from[actor][actor ^ 1] = match profile {
            1 => Some("GROWL".into()),
            2 | 6 | 7 => Some("POUND".into()),
            5 => Some("UNAVAILABLE".into()),
            _ => None,
        };
        h.last[actor] = match profile {
            0 => Some("POUND".into()),
            2 => Some("UNAVAILABLE".into()),
            6 => Some("MIRROR_MOVE".into()),
            _ => None,
        };
        if profile == 4 {
            h.from[actor][actor] = Some("GROWL".into());
        }
        let before = h.clone();
        let mut rng = EncounterRng::from_native_state(seed);
        let chosen = h.choose(actor, &mut rng);
        assert_eq!(chosen, native_name(row[3]), "{line}");
        assert_eq!(rng.state(), row[4], "{line}");
        assert_eq!(
            rng.calls(),
            u64::from(matches!(profile, 1 | 2 | 7)),
            "{line}"
        );
        assert_eq!(chosen.is_none(), row[5] != 0, "{line}");
        assert_eq!(h, before);
        count += 1;
    }
    assert_eq!(count, 128);
}

#[test]
fn single_mirror_case15_matches_original_c_with_actual_roles_and_all_result_gates() {
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/mirror_move/write.csv").lines() {
        let row: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (a, t, profile) = (row[0] as usize, row[1] as usize, row[2]);
        if a >= 2 || t >= 2 {
            continue;
        }
        let mut b = board();
        b.native_single_action_actor(a);
        b.single_absent[a] = profile == 1;
        b.single_selected_absent[a] = profile == 2;
        b.native_move_marker = if profile == 3 {
            0
        } else {
            native_action::OBEYS
        };
        *b.single_move_registers = Registers {
            chosen: Some(
                match profile {
                    11 => "MIRROR_MOVE",
                    12 => "UNAVAILABLE",
                    13 => "WATER_PULSE",
                    14 => "GROWL",
                    _ => "POUND",
                }
                .into(),
            ),
            target: t,
            result: match profile {
                4 => 1,
                5 => 8,
                6 => 32,
                7 => 2,
                8 => 4,
                _ => 0,
            },
            fainted: match profile {
                9 => 1 << t,
                10 => 1 << a,
                _ => 0,
            },
            ..Default::default()
        };
        let rng = (b.rng.state(), b.rng.calls());
        b.native_single_mirror_move_end();
        for id in 0..2 {
            assert_eq!(
                b.single_history.mirror.last[id],
                if id == t { native_name(row[3]) } else { None },
                "{line}"
            );
            for source in 0..2 {
                assert_eq!(
                    b.single_history.mirror.from[id][source],
                    if id == t && source == a {
                        native_name(row[4])
                    } else {
                        None
                    },
                    "{line}"
                );
            }
        }
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        count += 1;
    }
    assert_eq!(count, 60);
}

fn execute(b: &mut Battle, player: bool, slot: usize, target: usize) -> Vec<Step> {
    let name = if player {
        &b.player.moves[slot].0
    } else {
        &b.enemy.moves[slot].0
    }
    .clone();
    let mut steps = Vec::new();
    strike_selected_inner(
        b,
        Pokedex::shared(),
        &TypeChart::load(),
        &mut steps,
        player,
        name,
        false,
        Some(native_action::SelectedAction {
            slot: Some(slot),
            target,
            no_valid_moves: false,
        }),
    );
    steps
}

#[test]
fn single_mirror_keeps_the_incoming_move_across_self_buffs_failures_and_called_scripts() {
    let mut b = board();
    execute(&mut b, false, 2, 0);
    assert_eq!(b.single_history.mirror.last[0].as_deref(), Some("POUND"));
    execute(&mut b, false, 3, 1);
    assert_eq!(b.enemy_last_move.as_deref(), Some("AGILITY"));
    b.player_protect = true;
    execute(&mut b, false, 2, 0);
    b.player_protect = false;
    assert_eq!(b.single_history.mirror.last[0].as_deref(), Some("POUND"));
    b.enemy.ability = Some("PRESSURE".into());
    let hp = b.enemy.hp;
    let steps = execute(&mut b, true, 1, 1);
    assert!(steps
        .iter()
        .any(|s| matches!(s,Step::Attack {move_name,..} if move_name=="POUND")));
    assert!(b.enemy.hp < hp);
    assert_eq!(b.player.moves[0].1, 9);
    assert_eq!(b.player.moves[1].1, 5);
    assert_eq!(b.player_last_move.as_deref(), Some("MIRROR_MOVE"));
    assert_eq!(b.single_history.resulting[0].as_deref(), Some("POUND"));
    assert!(
        b.single_history.mirror.last[1].is_none(),
        "chosen MIRROR_MOVE is not mirrorable"
    );
}

#[test]
fn single_mirror_switch_and_faint_clear_both_last_cells_and_departing_sources() {
    for id in 0..2 {
        for faint in [false, true] {
            let mut b = board();
            b.single_history.mirror.last = std::array::from_fn(|_| Some("POUND".into()));
            b.single_history.mirror.from =
                std::array::from_fn(|_| std::array::from_fn(|_| Some("GROWL".into())));
            if faint {
                b.clear_effects_on_faint(id == 0, Pokedex::shared());
            } else {
                b.switch_in_clear(id == 0, true);
            }
            assert!(b.single_history.mirror.last.iter().all(Option::is_none));
            for t in 0..2 {
                for a in 0..2 {
                    assert_eq!(
                        b.single_history.mirror.from[t][a].is_none(),
                        t == id || a == id
                    );
                }
            }
        }
    }
}

#[test]
fn single_mirror_live_printer_pause_and_pp_use_the_selected_physical_slot() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for success in [false, true] {
        let mut b = board();
        b.enemy.ability = Some("PRESSURE".into());
        b.enemy_last_move = Some("POUND".into()); // This alone must never qualify.
        if success {
            b.single_history.mirror.last[0] = Some("POUND".into());
        }
        let rng = (b.rng.state(), b.rng.calls());
        b.play_steps(vec![Step::ExecuteSingleAction {
            player: true,
            move_name: "MIRROR_MOVE".into(),
            rebound: false,
            selection: Some(native_action::SelectedAction {
                slot: Some(1),
                target: 1,
                no_valid_moves: false,
            }),
        }]);
        let mut pauses = 0;
        let mut seen = false;
        let mut failure = false;
        for frame in 0..4000 {
            if let Some(p) = b.present_projection() {
                assert_eq!(p["script"], "MirrorMove");
                seen = true;
                if p["pc"] == "Pause" || p["pc"] == "Choose" {
                    assert_eq!((b.rng.state(), b.rng.calls()), rng);
                    assert_eq!(b.player.moves[1].1, 7);
                    if p["pc"] == "Pause" && p["exec"] == 0 {
                        pauses += 1;
                    }
                }
            }
            failure |= b.message.join(" ").contains("The MIRROR MOVE failed!");
            if seen && matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            b.update(d, &c, &input);
        }
        assert!(seen && matches!(b.phase, BattlePhase::Menu));
        assert_eq!(pauses, 64);
        assert_eq!(failure, !success);
        assert_eq!(b.player.moves[0].1, 9);
        assert_eq!(b.player.moves[1].1, if success { 5 } else { 6 });
        assert_eq!(b.party[0].moves[1].1, b.player.moves[1].1);
        if !success {
            assert_eq!((b.rng.state(), b.rng.calls()), rng);
        }
    }
}
