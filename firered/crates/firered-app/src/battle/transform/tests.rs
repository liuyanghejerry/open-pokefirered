//! Ordinary battle input and controller ownership, without an audio device.
use super::*;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{castform::Form, Mon, TypeChart};

fn board(animate: bool, substitute: bool) -> Battle {
    let dex = Pokedex::shared();
    let mut actor = Mon::new(dex, "DITTO", 5, &["TRANSFORM"]);
    actor.speed = 150;
    actor.shiny = true;
    let mut target = Mon::new(dex, "CASTFORM", 5, &["SUNNY_DAY"]);
    target.speed = 50;
    target.ability = Some("FORECAST".into());
    target.shiny = false;
    let mut b = Battle::new_trainer(dex, vec![actor], vec![target], "TEST".into(), 202);
    b.anim_on = animate;
    b.text_speed = 2;
    b.obedience.exempt = true;
    b.set_map_weather(1);
    if substitute {
        b.player_sub = 10;
    }
    b
}

fn tick(b: &mut Battle, pressed: bool) {
    static CHART: std::sync::OnceLock<TypeChart> = std::sync::OnceLock::new();
    let mut input = InputState::new();
    if pressed {
        input.press(GbButton::A);
    }
    b.update(
        Pokedex::shared(),
        CHART.get_or_init(TypeChart::load),
        &input,
    );
}

fn menu(b: &mut Battle, mut observe: impl FnMut(&mut Battle)) {
    for frame in 0..24000 {
        if matches!(b.phase, BattlePhase::Menu) {
            return;
        }
        observe(b);
        tick(b, frame % 2 == 0);
    }
    panic!("Transform stalled: {} {:?}", b.debug_phase(), b.message);
}

fn choose(b: &mut Battle) {
    for _ in 0..2 {
        tick(b, true);
        tick(b, false);
    }
}

#[test]
fn single_transform_owns_data_mosaic_substitute_and_caption_even_with_animations_off() {
    for animate in [false, true] {
        for substitute in [false, true] {
            let mut b = board(animate, substitute);
            menu(&mut b, |_| {});
            assert_eq!(b.single_form(1), Form::Rain);
            let pp = b.player.moves[0].1;
            let enemy_pp = b.enemy.moves[0].1;
            choose(&mut b);
            let mut before = false;
            let mut lag = false;
            let mut after = false;
            let mut animation_frames = 0;
            let mut wait = 0;
            let mut scripts = Vec::new();
            menu(&mut b, |b| {
                if let Some(flow) = &b.transform.active {
                    assert_eq!(
                        b.enemy.moves[0].1, enemy_pp,
                        "next action waits for Transform"
                    );
                    wait += usize::from(
                        matches!(flow.phase, Phase::Text(_))
                            && b.native_text.as_ref().is_some_and(|t| t.complete()),
                    );
                    if let Some(a) = &b.move_anim {
                        if scripts.last().map(String::as_str) != Some(a.script_label()) {
                            scripts.push(a.script_label().to_string());
                        }
                        if a.script_label() == "Move_TRANSFORM" {
                            animation_frames += 1;
                        }
                    }
                }
                if let Some(p) = &b.transform.pictures[0] {
                    assert_eq!(b.player.species, "CASTFORM");
                    if !p.applied {
                        before = true;
                        assert_eq!(b.single_animation_species(0), "DITTO");
                        assert_eq!(b.single_form(0), Form::Normal);
                    } else if !p.published {
                        lag = true;
                        assert_eq!(b.single_animation_species(0), "DITTO");
                        assert_eq!(b.single_form(0), Form::Rain);
                    } else {
                        after = true;
                        assert_eq!(b.single_animation_species(0), "CASTFORM");
                    }
                }
            });
            assert!(before && lag && after);
            assert!(animation_frames >= 93, "{animation_frames}");
            assert_eq!(wait, 64);
            assert_eq!(
                scripts,
                if substitute {
                    vec![
                        "Special_SubstituteToMon",
                        "Move_TRANSFORM",
                        "Special_MonToSubstitute",
                    ]
                } else {
                    vec!["Move_TRANSFORM"]
                }
            );
            assert_eq!(
                b.single_form(0),
                Form::Sun,
                "copied Forecast still follows later weather"
            );
            assert_eq!(b.player.type_ids, [10, 10]);
            assert_eq!(b.player.moves[0].1, 5);
            assert_eq!(b.party[0].species, "DITTO");
            assert_eq!(b.party[0].moves[0], ("TRANSFORM".into(), pp - 1));
            let mut expected = firered_data::castform::pixels(Form::Sun, true, true).to_vec();
            for pixel in expected.chunks_exact_mut(4).filter(|p| p[3] != 0) {
                for channel in &mut pixel[..3] {
                    let five = (u16::from(*channel >> 3) * 10 + 186) / 16;
                    *channel = ((five << 3) | (five >> 2)) as u8;
                }
            }
            assert_eq!(b.single_transform_art(true).unwrap().as_ref(), expected);
            b.switch_in_clear(true, false);
            assert!(b.transform.pictures[0].is_none());
        }
    }
}

#[test]
fn single_transform_failure_spends_pp_but_preserves_picture_and_waits() {
    for transformed in [false, true] {
        let mut b = board(false, false);
        menu(&mut b, |_| {});
        // Declared target checkpoint: already transformed or in Fly's hidden turn.
        if transformed {
            b.enemy_transformed = true;
        } else {
            b.enemy_chargeup = Some("FLY".into());
        }
        let pp = b.player.moves[0].1;
        choose(&mut b);
        let mut pause = 0;
        let mut wait = 0;
        menu(&mut b, |b| {
            if let Some(flow) = &b.transform.active {
                pause += usize::from(matches!(flow.phase, Phase::Pause(_)));
                wait += usize::from(
                    matches!(flow.phase, Phase::Text(_))
                        && b.native_text.as_ref().is_some_and(|t| t.complete()),
                );
                assert!(b.move_anim.is_none());
            }
            assert!(b.transform.pictures[0].is_none());
        });
        assert_eq!((pause, wait), (32, 64));
        assert_eq!(b.player.species, "DITTO");
        assert_eq!(b.player.moves[0].1, pp - 1);
    }
}
