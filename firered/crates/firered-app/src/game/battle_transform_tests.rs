//! Shared Game callbacks and ordinary input. No audio device, window or save.
use super::*;
use crate::battle::Battle;
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};

fn pad(pressed: bool) -> InputState {
    let mut input = InputState::new();
    if pressed {
        input.press(GbButton::A);
    }
    input
}

#[test]
fn game_single_transform_publishes_copied_form_then_forecast_updates_white_picture() {
    for animate in [false, true] {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.text_speed = 2;
        g.battle_anim = animate;
        let mut actor = Mon::new(&g.pokedex, "DITTO", 5, &["TRANSFORM"]);
        actor.speed = 150;
        let mut target = Mon::new(&g.pokedex, "CASTFORM", 5, &["SUNNY_DAY"]);
        target.speed = 50;
        target.ability = Some("FORECAST".into());
        g.party = vec![actor];
        let mut b = Battle::new_trainer(
            &g.pokedex,
            g.party.clone(),
            vec![target],
            "TRANSFORM FIXTURE".into(),
            202,
        );
        b.anim_on = animate;
        b.set_map_weather(1);
        g.battle = Some(Box::new(b));
        for frame in 0..24000 {
            if g.battle.as_ref().unwrap().debug_phase_is_menu() {
                break;
            }
            g.update(&pad(frame % 2 == 0));
        }
        assert!(g.battle.as_ref().unwrap().debug_phase_is_menu());
        for _ in 0..2 {
            g.update(&pad(false));
            g.update(&pad(true));
            g.update(&pad(false));
        }
        let mut before = false;
        let mut lag = false;
        let mut after = false;
        let mut frames = 0;
        for frame in 0..24000 {
            let b = g.battle.as_ref().unwrap();
            if b.debug_phase_is_menu() {
                break;
            }
            let state = b.single_transform_projection();
            let p = &state["pictures"][0];
            if !p.is_null() {
                before |= p["applied"] == false;
                lag |= p["applied"] == true && p["published"] == false;
                after |= p["published"] == true;
            }
            if state["active"] == "Animation" {
                frames += 1;
                if matches!(frames, 2 | 30 | 52 | 78 | 94) {
                    let rng = (g.rng.state(), g.rng.calls());
                    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
                    g.draw(&mut fb);
                    let first = fb.data.clone();
                    g.draw(&mut fb);
                    assert_eq!(first, fb.data);
                    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                    assert_eq!(
                        state,
                        g.battle.as_ref().unwrap().single_transform_projection()
                    );
                    if animate {
                        if let Ok(dir) = std::env::var("FIRERED_TRANSFORM_CAPTURE") {
                            std::fs::write(
                                std::path::Path::new(&dir).join(format!("single_{frames}.rgba")),
                                fb.data,
                            )
                            .unwrap();
                        }
                    }
                }
            }
            g.update(&pad(frame % 2 == 0));
        }
        let b = g.battle.as_ref().unwrap();
        assert!(b.debug_phase_is_menu());
        assert!(before && lag && after);
        assert!(frames >= 93);
        assert_eq!(b.player.species, "CASTFORM");
        assert_eq!(
            b.single_weather_projection()["forms"],
            serde_json::json!([1, 1])
        );
        assert_eq!(g.party[0].species, "DITTO");
        assert_eq!(b.single_transform_projection()["party_moves"][0][0], serde_json::json!(["TRANSFORM",9]));
        // The field party is handed back by the existing battle-exit bridge.
        assert_eq!(g.party[0].moves[0], ("TRANSFORM".into(), 10));
    }
}
