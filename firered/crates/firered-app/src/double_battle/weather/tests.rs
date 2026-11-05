use super::*;
use crate::double_battle::{DPhase, DoubleBattler};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{encounters::EncounterRng, Mon, Pokedex, TypeChart};

fn board() -> DoubleBattle {
    let dex = Pokedex::load();
    let mons: [Mon; 4] = std::array::from_fn(|id| {
        let mut mon = Mon::new(&dex, "CASTFORM", 30, &["RAIN_DANCE", "SPLASH"]);
        mon.ability = Some("FORECAST".into());
        mon.speed = [10, 80, 100, 40][id];
        mon
    });
    let mut b = DoubleBattle::new_trainer_rng(
        &dex,
        &[mons[0].clone(), mons[2].clone()],
        "TEST",
        "TEST",
        20,
        vec![mons[1].clone(), mons[3].clone()],
        EncounterRng::from_native_state(1),
        false,
        0,
    );
    b.messages.clear();
    b.text_speed = 2;
    b
}

fn input(frame: usize) -> InputState {
    let mut input = InputState::new();
    if frame % 2 == 0 {
        input.press(GbButton::A);
    }
    input
}

#[test]
fn castform_uses_actual_species_ability_hp_and_native_dual_type_predicate() {
    let mut b = board();
    b.weather = 2;
    b.player[0].mon.type_ids = vec![10, 11];
    assert!(
        b.prepare_castform(0).is_none(),
        "one FIRE type already suffices"
    );
    for (species, ability, hp) in [
        ("DITTO", "FORECAST", 20),
        ("CASTFORM", "NONE", 20),
        ("CASTFORM", "FORECAST", 0),
    ] {
        b.player[0].mon.species = species.into();
        b.player[0].mon.ability = Some(ability.into());
        b.player[0].mon.hp = hp;
        b.player[0].mon.type_ids = vec![0; 2];
        assert!(b.prepare_castform(0).is_none());
    }
    b.player[0].mon.ability = Some("FORECAST".into());
    b.player[0].mon.hp = 1;
    let change = b.prepare_castform(0).unwrap();
    assert_eq!(change.form, Form::Sun);
    assert_eq!(b.player[0].mon.type_ids, [10, 10]);
    assert_eq!(
        b.player[0].castform_form,
        Form::Normal,
        "graphics wait for their controller"
    );
}

#[test]
fn castform_suppression_ends_on_faint_and_types_do_not_escape_to_party() {
    let mut b = board();
    b.live_action_callbacks = false;
    b.weather = 1;
    assert!(b.poll_forecast());
    assert_eq!(b.enemy[0].castform_form, Form::Rain);
    assert_eq!(b.enemy[0].outgoing_party_mon().type_ids, [0, 0]);
    assert_eq!(b.enemy[0].mon.type_ids, [11, 11]);
    b.player[1].mon.ability = Some("CLOUD_NINE".into());
    assert!(b.poll_forecast());
    assert_eq!(b.eff_weather(), 0);
    assert_eq!(b.enemy[0].castform_form, Form::Normal);
    // Losing Forecast does not itself revert Castform's type or form.
    assert_eq!(b.player[1].castform_form, Form::Rain);
    b.player[1].mon.hp = 0;
    assert!(b.poll_forecast());
    assert_eq!(b.eff_weather(), 1);
    assert_eq!(b.enemy[0].castform_form, Form::Rain);
    let outgoing = b.enemy[0].outgoing_party_mon();
    b.install_battler(Side::Enemy, 0, DoubleBattler::switch_in(outgoing), false);
    assert_eq!(b.enemy[0].castform_form, Form::Normal);
    assert_eq!(b.enemy[0].mon.type_ids, [0, 0]);
}

#[test]
fn castform_live_entry_scans_only_after_each_animation_and_caption_returns() {
    use flow::Phase;
    for animate in [false, true] {
        let mut b = board();
        b.anim_on = animate;
        b.player[1].mon.ability = Some("DROUGHT".into());
        assert!(b.start_weather_on_entry(Side::Player, 1, false));
        let mut page = b.live_strike.take().unwrap();
        let mut order = Vec::new();
        let mut off = 0;
        let mut forms = 0;
        let mut finished = false;
        for frame in 0..12000 {
            let e = page.weather_effect.as_ref().unwrap();
            off += usize::from(matches!(e.phase, Phase::NoAnimation(_)));
            forms += usize::from(e.phase == Phase::FormAnimation);
            if let Some(c) = e.change {
                if order.last() != Some(&c.actor) {
                    for id in [0, 1, 3] {
                        let (s, i) = battler_at(id);
                        assert_eq!(
                            b.battler(s, i).mon.type_ids,
                            if id == c.actor || order.contains(&id) {
                                vec![10; 2]
                            } else {
                                vec![0; 2]
                            }
                        );
                        assert_eq!(
                            b.battler(s, i).castform_form,
                            if order.contains(&id) {
                                Form::Sun
                            } else {
                                Form::Normal
                            }
                        );
                    }
                    order.push(c.actor);
                }
            }
            if b.tick_weather_effect(&mut page, &input(frame)) {
                finished = true;
                break;
            }
        }
        assert!(finished);
        assert_eq!(order, [0, 1, 3]);
        assert_eq!(off, if animate { 0 } else { 32 });
        assert!(
            forms >= 3 * 92,
            "option OFF still runs Castform graphics task"
        );
        for id in [0, 1, 3] {
            let (s, i) = battler_at(id);
            assert_eq!(b.battler(s, i).castform_form, Form::Sun);
        }
        assert_eq!(b.rng.calls(), 0);
    }
}

#[test]
fn castform_substitute_changes_record_without_animation_and_invisible_uses_short_branch() {
    use flow::Phase;
    for substitute in [false, true] {
        let mut b = board();
        b.weather = 4;
        b.anim_on = false;
        b.player[0].sub_hp = if substitute { 10 } else { 0 };
        if !substitute {
            b.faint_hidden[0] = true;
        }
        let change = b.prepare_castform(0).unwrap();
        b.start_weather_page(WeatherEffect::one(change), None);
        let mut page = b.live_strike.take().unwrap();
        let mut ticks = 0;
        let mut text = 0;
        let mut finished = false;
        for frame in 0..2000 {
            let phase = page.weather_effect.as_ref().unwrap().phase;
            ticks += usize::from(phase == Phase::FormAnimation);
            text += usize::from(phase == Phase::FormText);
            if b.tick_weather_effect(&mut page, &input(frame)) {
                finished = true;
                break;
            }
        }
        assert!(finished && text >= 64);
        assert!(ticks < 10);
        assert_eq!(ticks == 0, substitute);
        assert_eq!(b.player[0].castform_form, Form::Hail);
        assert_eq!(b.messages[0], "CASTFORM transformed!");
    }
}

#[test]
fn castform_initial_entry_finishes_weather_before_intimidate_and_returns_input() {
    let mut b = board();
    b.anim_on = false;
    b.player[1].mon.ability = Some("DROUGHT".into());
    b.enemy[0].mon.ability = Some("INTIMIDATE".into());
    let dex = b.catalog.clone();
    let chart = TypeChart::load();
    b.begin_initial_entry();
    b.advance_initial_entry(&dex);
    for frame in 0..12000 {
        if b.live_strike
            .as_ref()
            .is_some_and(|p| p.weather_effect.is_some())
        {
            assert_eq!(b.player[0].stages.attack, 0);
            assert_eq!(b.player[1].stages.attack, 0);
        }
        b.update_ui(&dex, &chart, &input(frame));
        if b.phase != DPhase::Entry {
            break;
        }
    }
    assert_eq!(b.phase, DPhase::Choose { slot: 0 });
    assert!(b.messages.is_empty() && b.live_strike.is_none());
    assert_eq!(b.player[0].castform_form, Form::Sun);
    assert_eq!(b.enemy[1].castform_form, Form::Sun);
    assert_eq!(b.player[0].stages.attack, -1);
    assert_eq!(b.player[1].stages.attack, -1);
    assert_eq!(b.rng.calls(), 0);
}

#[test]
fn castform_cloud_nine_entry_repeats_single_form_scripts_before_returning() {
    let mut b = board();
    b.weather = 1;
    b.live_action_callbacks = false;
    assert!(b.poll_forecast());
    b.messages.clear();
    b.live_action_callbacks = true;
    b.phase = DPhase::Resolve;
    b.enemy[1].mon.ability = Some("CLOUD_NINE".into());
    b.entry_abilities(Side::Enemy, 1);
    let dex = b.catalog.clone();
    let mut order = Vec::new();
    for frame in 0..6000 {
        let Some(page) = b.live_strike.as_ref() else {
            break;
        };
        if let Some(change) = page.weather_effect.as_ref().unwrap().change {
            if order.last() != Some(&change.actor) {
                order.push(change.actor);
            }
        }
        b.update_live_strike(&dex, &input(frame));
    }
    assert!(b.live_strike.is_none());
    assert_eq!(order, [0, 1, 2]);
    assert_eq!(b.player[0].castform_form, Form::Normal);
    assert_eq!(b.enemy[0].castform_form, Form::Normal);
    assert_eq!(b.player[1].castform_form, Form::Normal);
    assert_eq!(
        b.enemy[1].castform_form,
        Form::Rain,
        "without Forecast the holder stays unchanged"
    );
}

#[test]
fn castform_weather_move_swaps_substitute_only_when_animation_is_enabled() {
    let mut b = board();
    let dex = b.catalog.clone();
    for animate in [false, true] {
        b.anim_on = animate;
        b.messages.clear();
        b.player[0].sub_hp = 10;
        b.weather = 1;
        let action = Action {
            side: Side::Player,
            slot: 0,
            move_name: "RAIN_DANCE".into(),
            target_side: Side::Player,
            target: 0,
            is_switch: false,
            is_item: false,
            item: None,
        };
        b.messages.push("CASTFORM used RAIN DANCE!".into());
        b.start_weather_move(
            &action,
            dex.move_("RAIN_DANCE").unwrap(),
            "Rain started to fall!",
        );
        let mut page = b.live_strike.take().unwrap();
        let mut labels = Vec::new();
        let mut finished = false;
        for frame in 0..8000 {
            if let Some(a) = page.anim.as_ref() {
                let label = a.script_label().to_string();
                if labels.last() != Some(&label) {
                    labels.push(label);
                }
            }
            if b.tick_weather_effect(&mut page, &input(frame)) {
                finished = true;
                break;
            }
        }
        assert!(finished);
        assert_eq!(
            labels.iter().any(|s| s == "Special_SubstituteToMon"),
            animate
        );
        assert_eq!(
            labels.iter().any(|s| s == "Special_MonToSubstitute"),
            animate
        );
        assert_eq!(b.player[0].sub_hp, 10);
        assert_eq!(b.player[0].castform_form, Form::Rain);
    }
}
