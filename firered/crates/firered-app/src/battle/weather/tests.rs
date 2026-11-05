//! Original CastformDataTypeChange/WeatherFormChanges ordering, exercised
//! through the ordinary single-battle input/controllers without audio devices.
use super::super::{Battle, BattlePhase, Step};
use super::flow::Phase;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{castform::Form, Mon, Pokedex, TypeChart};

fn mon(species: &str, ability: &str, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(Pokedex::shared(), species, 50, moves);
    m.ability = Some(ability.into());
    m.speed = speed;
    m.held_item = None;
    m.traded = false;
    m
}

fn board(animate: bool) -> Battle {
    let mut b = Battle::new_trainer(
        Pokedex::shared(),
        vec![mon("CASTFORM", "FORECAST", &["RAIN_DANCE", "SPLASH"], 150)],
        vec![mon("CASTFORM", "FORECAST", &["SPLASH"], 80)],
        "WEATHER TEST".into(),
        202,
    );
    b.anim_on = animate;
    b.text_speed = 2;
    b.obedience.exempt = true;
    b
}

fn chart() -> &'static TypeChart {
    static CHART: std::sync::OnceLock<TypeChart> = std::sync::OnceLock::new();
    CHART.get_or_init(TypeChart::load)
}

fn tick(b: &mut Battle, button: Option<GbButton>) {
    let mut input = InputState::new();
    if let Some(button) = button {
        input.press(button);
    }
    b.update(Pokedex::shared(), chart(), &input);
}

fn menu(b: &mut Battle, mut observe: impl FnMut(&mut Battle)) {
    for frame in 0..32_000 {
        if matches!(b.phase, BattlePhase::Menu) {
            return;
        }
        observe(b);
        tick(b, (frame % 2 == 0).then_some(GbButton::A));
    }
    panic!(
        "single weather stalled: {} {:?}, {:?}",
        b.debug_phase(),
        b.message,
        b.weather_forms.active
    );
}

fn tap(b: &mut Battle, button: GbButton) {
    tick(b, Some(button));
    tick(b, None);
}

fn choose(b: &mut Battle, second: bool) {
    assert!(matches!(b.phase, BattlePhase::Menu));
    tap(b, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::MoveSelect));
    tap(b, GbButton::Left);
    if second {
        tap(b, GbButton::Right);
    }
    tap(b, GbButton::A);
}

#[test]
fn single_castform_types_wait_for_each_controller_and_expire_after_five_turns() {
    for animate in [false, true] {
        let mut b = board(animate);
        menu(&mut b, |_| {});
        let enemy_pp = b.enemy.moves[0].1;
        choose(&mut b, false);
        let mut order = Vec::new();
        let mut frames = [0; 2];
        let mut before_swap = false;
        let mut after_swap = false;
        menu(&mut b, |b| {
            if let Some(effect) = &b.weather_forms.active {
                assert_eq!(
                    b.enemy.moves[0].1, enemy_pp,
                    "next action is still owned by weather"
                );
                if let Some(change) = effect.change {
                    if order.last() != Some(&change.actor) {
                        order.push(change.actor);
                    }
                    assert_eq!(b.player.type_ids, [11, 11]);
                    if change.actor == 0 {
                        assert!(b.enemy.type_ids.iter().all(|&t| t == 0));
                    }
                    if effect.phase == Phase::FormAnimation {
                        frames[change.actor] += 1;
                        before_swap |= b.weather_forms.forms[change.actor] == Form::Normal;
                        after_swap |= b.weather_forms.forms[change.actor] == Form::Rain;
                    }
                }
            }
        });
        assert_eq!(order, [0, 1]);
        assert!(
            frames.iter().all(|&n| n >= 93),
            "form animation also runs with option OFF: {frames:?}"
        );
        assert!(before_swap && after_swap);
        assert_eq!(b.weather_forms.forms, [Form::Rain; 2]);
        assert_eq!(b.weather_turns, 4);
        for _ in 0..4 {
            choose(&mut b, true);
            menu(&mut b, |_| {});
        }
        assert_eq!(b.weather, 0);
        assert_eq!(b.weather_forms.forms, [Form::Normal; 2]);
        assert_eq!(b.player.type_ids, [0, 0]);
        assert_eq!(b.enemy.type_ids, [0, 0]);
        assert!(b.party[0].type_ids.iter().all(|&t| t == 0));
    }
}

#[test]
fn single_initial_weather_uses_speed_order_and_waits_before_next_holder() {
    let mut b = Battle::new_trainer(
        Pokedex::shared(),
        vec![mon("KYOGRE", "DRIZZLE", &["SPLASH"], 150)],
        vec![mon("GROUDON", "DROUGHT", &["SPLASH"], 80)],
        "WEATHER TEST".into(),
        202,
    );
    b.anim_on = false;
    b.text_speed = 2;
    let mut skies = Vec::new();
    let mut off = 0;
    let mut pause = 0;
    menu(&mut b, |b| {
        if let Some(effect) = &b.weather_forms.active {
            if skies.last() != Some(&b.weather) {
                skies.push(b.weather);
            }
            off += usize::from(matches!(effect.phase, Phase::NoAnimation(_)));
            pause += usize::from(matches!(effect.phase, Phase::Pause(_)));
            assert_eq!(effect.weather, b.weather);
        }
    });
    assert_eq!(skies, [1, 2]);
    assert_eq!((pause, off), (64, 64));
    assert_eq!(b.weather, 2);
    assert!(b.weather_permanent);
}

#[test]
fn single_forecast_substitute_and_hidden_picture_follow_original_branches() {
    for (substitute, invisible) in [(false, false), (true, false), (false, true)] {
        let mut b = board(false);
        b.enemy.ability = Some("NONE".into());
        b.weather = 2;
        if substitute {
            b.player_sub = 20;
        }
        if invisible {
            b.invuln_phase = 1;
            b.invuln_lock = Some("FLY".into());
        }
        b.play_steps(vec![Step::SingleForecast]);
        let mut frames = 0;
        let mut wait = 0;
        menu(&mut b, |b| {
            if let Some(effect) = &b.weather_forms.active {
                frames += usize::from(effect.phase == Phase::FormAnimation);
                wait += usize::from(
                    matches!(effect.phase, Phase::FormText(_))
                        && b.native_text.as_ref().is_some_and(|t| t.complete()),
                );
            }
        });
        assert_eq!(b.weather_forms.forms[0], Form::Sun);
        assert_eq!(wait, 64, "button presses cannot skip waitmessage");
        if substitute {
            assert_eq!(frames, 0);
        } else if invisible {
            assert!(frames < 10, "{frames}");
        } else {
            assert!(frames >= 93, "{frames}");
        }
    }
}

#[test]
fn single_castform_suppression_faint_and_recall_restore_party_types() {
    let mut b = board(false);
    b.weather = 1;
    b.single_forecast_immediate(&mut Vec::new());
    let party_types = b.weather_forms.party_types[1].clone();
    assert_eq!(b.weather_forms.forms, [Form::Rain; 2]);
    assert_eq!(b.enemy_party_mon().type_ids, party_types);
    b.player.ability = Some("CLOUD_NINE".into());
    b.single_forecast_immediate(&mut Vec::new());
    assert_eq!(
        b.weather_forms.forms,
        [Form::Rain, Form::Normal],
        "losing Forecast does not itself revert a form"
    );
    b.player.hp = 0;
    b.single_forecast_immediate(&mut Vec::new());
    assert_eq!(
        b.weather_forms.forms[1],
        Form::Rain,
        "a fainted suppressor has no effect"
    );
    b.enemy = b.enemy_party_mon();
    b.switch_in_clear(false, false);
    assert_eq!(b.weather_forms.forms[1], Form::Normal);
    assert_eq!(b.enemy.type_ids, party_types);
}

#[test]
fn single_castform_picture_waits_for_mosaic_swap_and_draw_is_pure() {
    use dotzuki_engine::render::{FrameBuffer, Rgba};
    use dotzuki_engine::render_config::RenderConfig;
    let mut b = board(true);
    b.set_map_weather(2);
    let mut count = [0; 2];
    menu(&mut b, |b| {
        let Some(effect) = &b.weather_forms.active else {
            return;
        };
        let Some(change) = effect.change else {
            return;
        };
        if effect.phase != Phase::FormAnimation {
            return;
        }
        let id = change.actor;
        count[id] += 1;
        if !matches!(count[id], 2 | 30 | 52 | 78 | 94) {
            return;
        }
        let rng = (b.rng.state(), b.rng.calls());
        let forms = b.weather_forms.forms;
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        b.draw(&mut fb);
        let first = fb.data.clone();
        b.draw(&mut fb);
        assert_eq!(first, fb.data);
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
        assert_eq!(forms, b.weather_forms.forms);
        if let Ok(dir) = std::env::var("FIRERED_WEATHER_CAPTURE") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("single_{id}_{}.rgba", count[id])),
                &fb.data,
            )
            .unwrap();
        }
    });
    assert!(count.iter().all(|&n| n >= 93));
    assert_eq!(b.weather_forms.forms, [Form::Sun; 2]);
}

#[test]
fn single_castform_origins_use_original_form_tables_not_species_fallback() {
    let mut b = board(true);
    for (form, y) in [
        (Form::Normal, 12),
        (Form::Sun, 3),
        (Form::Rain, 4),
        (Form::Hail, 3),
    ] {
        b.weather_forms.forms = [form; 2];
        assert_eq!(
            b.single_picture_origin(firered_data::IconDb::shared(), true),
            (40, 49)
        );
        assert_eq!(
            b.single_picture_origin(firered_data::IconDb::shared(), false),
            (144, y)
        );
    }
}

#[test]
fn single_switch_weather_runs_after_spikes_and_blocks_the_later_selected_action() {
    for knocked_out in [false, true] {
        let mut incoming = mon("GROUDON", "DROUGHT", &["SPLASH"], 150);
        if knocked_out {
            incoming.hp = 1;
        }
        let mut b = Battle::new_trainer(
            Pokedex::shared(),
            vec![mon("SQUIRTLE", "NONE", &["SPLASH"], 100), incoming],
            vec![mon("CASTFORM", "FORECAST", &["SPLASH"], 80)],
            "WEATHER TEST".into(),
            202,
        );
        b.enemy_spikes = 1;
        b.set_map_weather(1);
        b.anim_on = false;
        b.text_speed = 2;
        b.obedience.exempt = true;
        menu(&mut b, |_| {});
        let pp = b.enemy.moves[0].1;
        tap(&mut b, GbButton::Down);
        tap(&mut b, GbButton::A);
        crate::battle::party::tests::choose(&mut b, Pokedex::shared(), chart(), 1);
        let mut weather = false;
        let mut required = 0;
        menu(&mut b, |b| {
            if knocked_out {
                assert_eq!(b.weather, 1, "a Spikes KO cannot trigger Drought");
            }
            if b.weather_forms.active.is_some() {
                weather = true;
                assert!(b.player.hp > 0 && b.player.hp < b.player.max_hp);
                assert_eq!(
                    b.enemy.moves[0].1, pp,
                    "switch-in effects precede the later move"
                );
            }
            if b.single_required_switch && b.single_party_debug().is_some() {
                assert!(knocked_out);
                assert_eq!(b.player.species, "GROUDON");
                assert_eq!(b.player.hp, 0);
                required += 1;
                crate::battle::party::tests::choose(b, Pokedex::shared(), chart(), 1);
            }
        });
        assert_eq!(weather, !knocked_out);
        assert_eq!(b.weather, if knocked_out { 1 } else { 2 });
        assert_eq!(
            b.weather_forms.forms[1],
            if knocked_out { Form::Rain } else { Form::Sun }
        );
        assert_eq!(required, usize::from(knocked_out));
        assert_eq!(b.player.species, if knocked_out { "SQUIRTLE" } else { "GROUDON" });
        // A surviving voluntary switch preserves the opponent's action;
        // FaintedMonSendOutNew ends with cancelallactions in singles.
        assert_eq!(b.enemy.moves[0].1, pp - u8::from(!knocked_out));
    }
}
