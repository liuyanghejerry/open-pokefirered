use super::*;
use crate::double_battle::{settle_intro, Action, DPhase, PreparedDoubleStrike};
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{EncounterRng, Mon, Pokedex, TypeChart};

fn action(id: usize, target: usize, name: &str) -> Action {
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

fn board(dex: &Pokedex) -> DoubleBattle {
    let mut m = Mon::new(dex, "SNORLAX", 50, &["POUND", "POUND", "SPLASH", "SPLASH"]);
    m.hp = 83;
    m.max_hp = 155;
    m.ability = None;
    m.held_item = None;
    m.moves
        .iter_mut()
        .enumerate()
        .for_each(|(i, p)| p.1 = 9 + i as u8);
    DoubleBattle::new_trainer(
        dex,
        &[m.clone(), m.clone()],
        "FAINT",
        "TRAINER",
        0,
        vec![m.clone(), m],
        41,
    )
}

fn committed(dex: &Pokedex, actor: usize, target: usize, name: &str) -> CommittedDoubleStrike {
    let a = action(actor, target, name);
    let (foe_side, target_slot) = battler_at(target);
    let mv = dex.move_(name).unwrap().clone();
    CommittedDoubleStrike {
        prepared: PreparedDoubleStrike {
            action: a,
            mv: mv.clone(),
            mv_use: mv,
            foe_side,
            target_slot,
            dmg: 1,
            eff: 100,
            fixed_damage: None,
            actor_name: "unused".into(),
            def_name: "unused".into(),
            broken_screen: None,
            ohko_result: None,
            ohko_effectiveness: None,
            focus_banded: false,
            critical: false,
        },
        hp_before: 1,
        ko: true,
        sub_hp: None,
        results: Vec::new(),
    }
}

#[test]
fn original_c_child_admission_and_physical_pp_requests_match_all_pairs() {
    let dex = Pokedex::load();
    let names = ["TACKLE", "GROWL", "METRONOME", "POUND"];
    for line in include_str!("../../../tests/fixtures/hit_faint/trace.csv").lines() {
        let row: Vec<i32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (actor, target, profile, cell) =
            (row[0] as usize, row[1] as usize, row[2], row[3] as usize);
        let (side, slot) = battler_at(actor);
        let (ts, ti) = battler_at(target);
        let mut b = board(&dex);
        b.current_move_slot = Some((side, slot, cell));
        for (i, name) in names.iter().enumerate() {
            b.battler_mut(side, slot).mon.moves[i].0 = (*name).into();
        }
        let t = b.battler_mut(ts, ti);
        t.mon.hp = if profile == 5 { 1 } else { 0 };
        t.grudge = !matches!(profile, 1 | 3);
        t.destiny_bond = !matches!(profile, 2 | 3);
        if profile == 4 {
            b.battler_mut(side, slot).mon.hp = 0;
        }
        if matches!(profile, 6 | 11) {
            b.native_absent[target] = true;
        }
        if matches!(profile, 7 | 11) {
            b.native_absent[actor] = true;
        }
        if profile == 9 {
            b.battler_mut(side, slot).mon.moves[cell].1 = 0;
        }
        if profile == 10 {
            b.battler_mut(side, slot).sub_hp = 31;
        }
        let hit = committed(
            &dex,
            actor,
            target,
            if profile == 8 { "STRUGGLE" } else { "POUND" },
        );
        let rng = (b.rng.state(), b.rng.calls());
        let call = b.prepare_hit_faint(&hit);
        assert_eq!(call.is_some(), row[4] != 0, "{line}");
        assert_eq!(
            call.as_ref().is_some_and(|c| c.destiny_bond),
            row[5] != 0,
            "{line}"
        );
        assert_eq!(
            call.as_ref().is_some_and(|c| c.grudge.is_some()),
            row[6] != 0,
            "{line}"
        );
        if let Some(call) = call {
            b.begin_hit_faint(&call);
            if let Some((index, name)) = &call.grudge {
                assert_eq!(
                    (call.actor as i32, *index as i32, 0),
                    (row[7], row[8], row[9]),
                    "{line}"
                );
                assert_eq!(
                    name,
                    names[row[10] as usize - 100],
                    "buffer uses the chosen slot"
                );
            }
            if call.destiny_bond {
                assert_eq!(i32::from(b.battler(side, slot).mon.hp), row[15]);
            }
        }
        assert_eq!(
            b.battler(side, slot)
                .mon
                .moves
                .iter()
                .map(|m| i32::from(m.1))
                .collect::<Vec<_>>(),
            row[11..15],
            "{line}"
        );
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
    }
}

#[test]
fn grudge_uses_the_chosen_physical_cell_name_and_always_writes_party_pp() {
    let dex = Pokedex::load();
    for id in 0..4 {
        for temporary in ["METRONOME", "MIMIC", "TRANSFORM"] {
            let mut b = board(&dex);
            let (side, slot) = battler_at(id);
            let (ts, ti) = battler_at(id ^ 1);
            b.battler_mut(ts, ti).mon.hp = 0;
            b.battler_mut(ts, ti).grudge = true;
            // A called damaging move still buffers the chosen cell's name.
            b.battler_mut(side, slot).mon.moves[1].0 = "METRONOME".into();
            b.battler_mut(side, slot).party_moves[1] = (temporary.into(), 17);
            if temporary == "TRANSFORM" {
                let a = b.battler_mut(side, slot);
                a.pre_transform = Some(a.mon.clone());
                a.transformed = true;
            }
            if side == Side::Player {
                b.player_party[slot].moves[1] = (temporary.into(), 17);
            }
            b.current_move_slot = Some((side, slot, 1));
            let hit = committed(&dex, id, id ^ 1, "POUND");
            let call = b.prepare_hit_faint(&hit).unwrap();
            let rng = (b.rng.state(), b.rng.calls());
            b.begin_hit_faint(&call);
            assert_eq!(b.battler(side, slot).mon.moves[0].1, 9);
            assert_eq!(b.battler(side, slot).mon.moves[1].1, 0);
            assert_eq!(
                b.battler(side, slot).party_moves[1].1,
                17,
                "controller has not run"
            );
            b.commit_grudge_pp(&call);
            assert_eq!(b.battler(side, slot).party_moves[1], (temporary.into(), 0));
            if side == Side::Player {
                assert_eq!(b.player_party[slot].moves[1].1, 0);
            }
            assert_eq!(
                b.grudge_caption(&call),
                format!(
                    "{}'s METRONOME lost\nall its PP due to the GRUDGE!",
                    b.prefixed_battler_name(side, slot)
                )
            );
            assert_eq!(rng, (b.rng.state(), b.rng.calls()));
        }
    }
}

#[test]
fn destiny_bond_is_passive_body_damage_and_does_not_consume_survival_rng() {
    let dex = Pokedex::load();
    for id in 0..4 {
        let mut b = board(&dex);
        let (side, slot) = battler_at(id);
        let a = b.battler_mut(side, slot);
        a.sub_hp = 31;
        a.endured = true;
        a.mon.held_item = Some("FOCUS_BAND".into());
        a.bide_phase = 2;
        a.bide_stored = 7;
        a.took_phys = 13;
        a.took_spec = 17;
        let rng = (b.rng.state(), b.rng.calls());
        b.commit_destiny_bond(id, id ^ 1);
        let a = b.battler(side, slot);
        assert_eq!((a.mon.hp, a.sub_hp, a.bide_stored), (0, 31, 90));
        assert_eq!(a.bide_source, Some(battler_at(id ^ 1)));
        assert_eq!((a.took_phys, a.took_spec), (13, 17));
        assert!(a.faint_announced);
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
    }
}

#[test]
fn live_faint_children_wait_for_pp_caption_hp_and_both_movies_in_all_four_positions() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for id in 0..4 {
        let mut b = board(&dex);
        settle_intro(&mut b, &dex, &chart);
        b.live_action_callbacks = true;
        b.anim_on = false;
        b.grants_exp = false;
        b.text_speed = 2;
        b.obedience.exempt = true;
        let (side, slot) = battler_at(id);
        let (ts, ti) = battler_at(id ^ 1);
        b.battler_mut(side, slot).sub_hp = 31;
        b.battler_mut(side, slot).endured = true;
        b.battler_mut(ts, ti).mon.hp = 1;
        b.battler_mut(ts, ti).grudge = true;
        b.battler_mut(ts, ti).destiny_bond = true;
        for slot in 0..2 {
            b.player_party[slot] = b.player[slot].outgoing_party_mon();
        }
        let mut actions = std::array::from_fn(|i| action(i, i, "SPLASH"));
        actions[id] = action(id, id ^ 1, "POUND");
        let order: [usize; 4] = std::iter::once(id)
            .chain((0..4).filter(|i| *i != id))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        b.selected_move_slots = [Some(2); 4];
        b.selected_move_slots[id] = Some(1);
        b.last_order = order;
        b.messages.clear();
        b.phase = DPhase::Resolve;
        b.rng = EncounterRng::from_native_state(41);
        b.continue_turn(&dex, &chart, actions, order, 0);
        let mut grudge_controller = false;
        let mut bond_wait = 0;
        let mut bar_changed = false;
        let mut order_seen = Vec::new();
        let mut done = false;
        for frame in 0..12_000 {
            let Some(page) = b.live_strike.as_ref() else {
                panic!("hit owner disappeared before contact");
            };
            let phase = page.phase;
            if let Some(call) = &page.hit_faint {
                assert_eq!(b.action_finished_projection()["completed"], 0);
                if call.phase == Phase::GrudgeData {
                    assert_eq!(b.battler(side, slot).mon.moves[1].1, 0);
                    assert_eq!(b.battler(side, slot).party_moves[1].1, 9);
                    grudge_controller = true;
                }
            }
            if page
                .hp_effect
                .as_ref()
                .is_some_and(|p| matches!(p.kind, PostHpKind::DestinyBond { .. }))
            {
                assert_eq!(b.battler(side, slot).mon.hp, 83);
                if side == Side::Player {
                    assert_eq!(b.player_party[slot].hp, 83);
                }
                assert_eq!(b.battler(side, slot).sub_hp, 31);
                assert!(!b.faint_hidden[id] && !b.faint_hidden[id ^ 1]);
                if phase == DoubleStrikePhase::PostHpCaptionWait && page.printer.typed() {
                    bond_wait += 1;
                }
                bar_changed |= page
                    .post_hp_bar
                    .as_ref()
                    .is_some_and(|bar| bar.shown < 83 && bar.shown > 0);
            }
            if let Some(v) = &page.faint_visual {
                assert_eq!(b.battler(side, slot).mon.hp, 0);
                if side == Side::Player {
                    assert_eq!(b.player_party[slot].hp, 0);
                }
                if order_seen.last() != Some(&v.battler) {
                    order_seen.push(v.battler);
                }
                if v.battler == id {
                    assert!(
                        b.battler(ts, ti).destiny_bond,
                        "target clear waits for attacker movie"
                    );
                }
            }
            if phase == DoubleStrikePhase::SynchronizeTarget {
                assert!(page.hit_faint.is_none());
                assert!(b.faint_hidden[id] && b.faint_hidden[id ^ 1]);
                assert!(!b.battler(ts, ti).destiny_bond && !b.battler(ts, ti).grudge);
                done = true;
                break;
            }
            if phase == DoubleStrikePhase::PostHpCaptionWait && bond_wait == 1 {
                let rng = (b.rng.state(), b.rng.calls());
                let before = b.debug_strike_controller();
                let mut f = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
                b.draw(&mut f);
                let pixels = f.data.to_vec();
                b.draw(&mut f);
                assert_eq!(pixels, f.data);
                assert_eq!(before, b.debug_strike_controller());
                assert_eq!(rng, (b.rng.state(), b.rng.calls()));
            }
            let mut input = InputState::new();
            // Leave Grudge/DB waitmessage unaccelerated, but acknowledge the
            // move prompt and both fainted-text \p controls normally.
            if frame % 2 == 0
                && matches!(
                    phase,
                    DoubleStrikePhase::Text
                        | DoubleStrikePhase::FaintCaption
                        | DoubleStrikePhase::FaintEmpty
                )
            {
                input.press(GbButton::A);
            }
            assert!(b.update_ui(&dex, &chart, &input));
            b.native_present_text_printer(&input, false);
        }
        assert!(done && grudge_controller && bar_changed, "actor {id}");
        assert_eq!(
            bond_wait, 65,
            "native waitmessage64 includes its printer-completion callback"
        );
        assert_eq!(order_seen, vec![id, id ^ 1]);
        assert_eq!(b.battler(side, slot).mon.moves[0].1, 9);
        assert_eq!(b.battler(side, slot).persistent_moves()[1].1, 0);
    }
}
