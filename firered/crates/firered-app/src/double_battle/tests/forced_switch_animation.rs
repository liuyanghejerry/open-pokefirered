//! Roar updates the menu order before animation and installs the mon after it.
use super::*;
use crate::double_battle::{
    opponent_switch_tests::{board, mon},
    DPhase,
};
use dotzuki_renderer::input::GbButton;
use firered_data::{battle::StatusCondition, TypeChart};

fn enemy_picture_band(b: &DoubleBattle) -> Vec<u8> {
    use dotzuki_engine::{
        render::{FrameBuffer, Rgba},
        render_config::RenderConfig,
    };
    let mut pixels = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    b.draw_field(&mut pixels);
    (0..56)
        .flat_map(|y| {
            pixels.data[(y * 240 + 128) * 4..(y * 240 + 240) * 4]
                .iter()
                .copied()
        })
        .collect()
}

fn frame(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart, tick: usize) {
    let mut input = InputState::new();
    input.begin_frame();
    if tick % 2 == 0 {
        input.press(GbButton::A);
    }
    b.update_ui(dex, chart, &input);
    b.native_present_text_printer(&input, false);
}

#[test]
fn ordinary_roar_and_whirlwind_wait_for_the_move_before_switch_effects() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for move_name in ["ROAR", "WHIRLWIND"] {
        for substitute in [false, true] {
            let mut outgoing = mon(&dex, "STARMIE", &["SPLASH"], 100);
            outgoing.ability = Some("NATURAL_CURE".into());
            outgoing.status = Some(StatusCondition::Poison);
            let mut incoming = mon(&dex, "GROUDON", &["SPLASH"], 60);
            incoming.ability = Some("DROUGHT".into());
            let mut b = board(
                &dex,
                &[
                    mon(&dex, "CHARIZARD", &[move_name], 200),
                    mon(&dex, "CHARIZARD", &["SPLASH"], 180),
                ],
                vec![outgoing, mon(&dex, "MAGIKARP", &["SPLASH"], 80), incoming],
                202,
            );
            // Battle-entry declarations; only ordinary input runs after this.
            b.player[0].sub_hp = if substitute { 30 } else { 0 };
            b.spikes[1] = 1;
            let mut observed_move = 0;
            let mut saw_substitute_out = false;
            let mut saw_substitute_back = false;
            let mut saw_commit = false;
            let mut caption = false;
            let mut before_substitute_return = None;
            for tick in 0..32_000 {
                if let Some(roar) = b.live_strike.as_ref().and_then(|p| p.roar.as_ref()) {
                    assert_eq!(b.turn, 0, "the action still owns this round");
                    assert_eq!(b.party_order[1].slots(), if roar.selected.is_some() {
                        [2, 1, 0, 3, 4, 5]
                    } else { [0, 1, 2, 3, 4, 5] }, "forcerandomswitch precedes animation");
                    assert_eq!(b.party_order[0].slots(), [0, 1, 2, 3, 4, 5]);
                    assert_eq!(
                        b.enemy_party_slots,
                        [0, 1],
                        "outgoing rows survive every animation frame"
                    );
                    assert_eq!(
                        b.enemy[0].status,
                        StatusCondition::Poison,
                        "Natural Cure follows the animation"
                    );
                    assert_eq!(
                        b.enemy_bench[0].hp, 200,
                        "Spikes must not hit an uninstalled member"
                    );
                    assert_eq!(b.weather, 0, "Drought must not run from the bench");
                    assert_eq!(b.player[0].party_moves[0].1, 19, "PP is paid once");
                    match roar.phase {
                        Phase::Animation(AnimationPart::Move) => {
                            observed_move += 1;
                            assert!(
                                b.live_roar_animation().is_some(),
                                "the live renderer receives the actual move"
                            );
                            assert_eq!(roar.selected.unwrap().reserve, 0);
                        }
                        Phase::Animation(AnimationPart::SubstituteOut) => saw_substitute_out = true,
                        Phase::Controller(AnimationPart::Move) if substitute => {
                            before_substitute_return = Some(enemy_picture_band(&b));
                        }
                        Phase::Animation(AnimationPart::SubstituteBack) => {
                            if !saw_substitute_back {
                                let rng = (b.rng.state(), b.rng.calls());
                                let pixels = enemy_picture_band(&b);
                                assert_eq!(pixels, *before_substitute_return.as_ref().unwrap(),
                                    "the blown-away mon must not flash back while the attacker restores its substitute");
                                assert_eq!(
                                    pixels,
                                    enemy_picture_band(&b),
                                    "extra draws do not advance the movie"
                                );
                                assert_eq!((b.rng.state(), b.rng.calls()), rng);
                            }
                            saw_substitute_back = true
                        }
                        Phase::Commit => saw_commit = true,
                        _ => {}
                    }
                }
                if b.messages
                    .iter()
                    .any(|s| s == "Foe GROUDON was\ndragged out!")
                {
                    caption = true;
                    assert!(saw_commit && observed_move > 1);
                    assert_eq!(b.enemy_party_slots, [2, 1]);
                    assert_eq!(b.party_order[1].slots(), [2, 1, 0, 3, 4, 5],
                        "installing the chosen member must not swap the order again");
                    assert_eq!(b.enemy[0].mon.hp, 175);
                    assert_eq!(b.weather, 2);
                    assert_eq!(b.enemy_bench[0].status, Some(StatusCondition::None));
                }
                if b.turn != 0 && matches!(b.phase, DPhase::Choose { .. }) {
                    break;
                }
                frame(&mut b, &dex, &chart, tick);
            }
            assert!(
                caption && b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }),
                "{move_name}: round stalled"
            );
            assert_eq!(saw_substitute_out, substitute);
            assert_eq!(saw_substitute_back, substitute);
            assert_eq!(b.player[0].sub_hp, if substitute { 30 } else { 0 });
        }
    }
}

#[test]
fn animation_disabled_waits_32_frames_without_move_or_substitute_controllers() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for move_name in ["ROAR", "WHIRLWIND"] {
        for substitute in [false, true] {
            let mut b = board(
                &dex,
                &[
                    mon(&dex, "CHARIZARD", &[move_name], 200),
                    mon(&dex, "CHARIZARD", &["SPLASH"], 180),
                ],
                vec![
                    mon(&dex, "STARMIE", &["SPLASH"], 100),
                    mon(&dex, "MAGIKARP", &["SPLASH"], 80),
                    mon(&dex, "SQUIRTLE", &["SPLASH"], 60),
                ],
                202,
            );
            b.anim_on = false;
            b.player[0].sub_hp = if substitute { 30 } else { 0 };
            let mut pauses = 0;
            let mut pause_rng = None;
            let mut replaced = false;
            for tick in 0..32_000 {
                if let Some(roar) = b.live_strike.as_ref().and_then(|p| p.roar.as_ref()) {
                    assert!(b.live_roar_animation().is_none());
                    assert!(!matches!(roar.phase, Phase::Animation(_)));
                    assert!(!roar.substitute, "no move controller owns the doll");
                    assert!(!b.roar_target_offscreen(1));
                    assert_eq!(b.enemy_party_slots, [0, 1]);
                    if let Phase::NoAnimationPause(elapsed) = roar.phase {
                        assert_eq!(usize::from(elapsed), pauses);
                        let rng = (b.rng.state(), b.rng.calls());
                        assert_eq!(*pause_rng.get_or_insert(rng), rng);
                        pauses += 1;
                    }
                }
                if b.enemy_party_slots == [2, 1] {
                    replaced = true;
                    assert_eq!(pauses, 32, "native pause precedes the replacement");
                }
                if b.turn != 0 && matches!(b.phase, DPhase::Choose { .. }) {
                    break;
                }
                frame(&mut b, &dex, &chart, tick);
            }
            assert!(replaced && b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }));
            assert_eq!(b.player[0].sub_hp, if substitute { 30 } else { 0 });
        }
    }
}

#[test]
fn forced_departure_cures_only_the_active_natural_cure_owner_on_both_sides() {
    let dex = Pokedex::load();
    for side in [Side::Player, Side::Enemy] {
        for slot in 0..2 {
            for cure in [false, true] {
                let party: Vec<_> = ["STARMIE", "BLISSEY", "SQUIRTLE"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, species)| {
                        let mut m = mon(&dex, species, &["SPLASH"], 200 - 20 * i as u16);
                        m.status = Some(StatusCondition::Poison);
                        m
                    })
                    .collect();
                let mut b = board(&dex, &party, party.clone(), 1);
                let outgoing = b.battler_mut(side, slot);
                outgoing.mon.ability = cure.then(|| "NATURAL_CURE".into());
                outgoing.mon.hp = 123;
                b.force_switch(side, slot, &dex);
                let rows = if side == Side::Player {
                    b.player_party.clone()
                } else {
                    b.enemy_party_in_original_order()
                };
                assert_eq!(rows[slot].hp, 123);
                assert_eq!(
                    rows[slot].status,
                    Some(if cure {
                        StatusCondition::None
                    } else {
                        StatusCondition::Poison
                    })
                );
                assert_eq!(b.battler(side, slot ^ 1).status, StatusCondition::Poison);
                assert_eq!(
                    b.battler(side, slot).status,
                    StatusCondition::Poison,
                    "incoming status is independent"
                );
            }
        }
    }
}
