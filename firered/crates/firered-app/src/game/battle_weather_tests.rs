//! Ordinary Game callbacks and A/directional input; no window, audio device or
//! save file. Declared encounter fixtures are the only direct state writes.
use super::*;
use crate::battle::Battle;
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};

fn pad(button: Option<GbButton>) -> InputState {
    let mut input = InputState::new();
    if let Some(button) = button {
        input.press(button);
    }
    input
}

fn tap(g: &mut FireRedGame, button: GbButton) {
    g.update(&pad(None));
    g.update(&pad(Some(button)));
    g.update(&pad(None));
}

fn menu(g: &mut FireRedGame, mut observe: impl FnMut(&mut FireRedGame)) {
    for frame in 0..32000 {
        if g.battle.as_ref().unwrap().debug_phase_is_menu() {
            return;
        }
        observe(g);
        g.update(&pad((frame % 2 == 0).then_some(GbButton::A)));
    }
    panic!(
        "single Game weather stalled: {:?}",
        g.battle.as_ref().unwrap().message
    );
}

#[test]
fn game_single_rain_changes_both_pictures_and_restores_after_expiry() {
    for animate in [true, false] {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.text_speed = 2;
        g.battle_anim = animate;
        let mon = |moves: &[&str], speed: u16| {
            let mut m = Mon::new(&g.pokedex, "CASTFORM", 5, moves);
            m.ability = Some("FORECAST".into());
            m.speed = speed;
            m
        };
        g.party = vec![mon(&["RAIN_DANCE", "SPLASH"], 150)];
        let enemy = mon(&["SPLASH"], 80);
        let mut b = Battle::new_trainer(
            &g.pokedex,
            g.party.clone(),
            vec![enemy],
            "WEATHER TEST".into(),
            202,
        );
        b.anim_on = animate;
        g.battle = Some(Box::new(b));
        menu(&mut g, |_| {});
        let start_turn = g.battle.as_ref().unwrap().single_weather_projection()["turn"]
            .as_u64()
            .unwrap();
        tap(&mut g, GbButton::A);
        assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "moves");
        tap(&mut g, GbButton::A);
        let mut actors = Vec::new();
        let mut frame_counts = [0; 2];
        menu(&mut g, |g| {
            let state = g.battle.as_ref().unwrap().single_weather_projection();
            if state["active"]["phase"] != "FormAnimation" {
                return;
            }
            let id = state["active"]["actor"].as_u64().unwrap() as usize;
            if actors.last() != Some(&id) {
                actors.push(id);
            }
            frame_counts[id] += 1;
            if !matches!(frame_counts[id], 2 | 30 | 52 | 78 | 94) {
                return;
            }
            let rng = (g.rng.state(), g.rng.calls());
            let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
            g.draw(&mut fb);
            let first = fb.data.clone();
            g.draw(&mut fb);
            assert_eq!(first, fb.data);
            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
            assert_eq!(
                state,
                g.battle.as_ref().unwrap().single_weather_projection()
            );
            if animate {
                if let Ok(dir) = std::env::var("FIRERED_WEATHER_CAPTURE") {
                    std::fs::write(
                        std::path::Path::new(&dir)
                            .join(format!("game_{id}_{}.rgba", frame_counts[id])),
                        &fb.data,
                    )
                    .unwrap();
                }
            }
        });
        assert_eq!(actors, [0, 1]);
        assert!(frame_counts.iter().all(|&n| n >= 93));
        assert_eq!(
            g.battle.as_ref().unwrap().single_weather_projection()["turn"],
            start_turn + 1
        );
        assert_eq!(
            g.battle.as_ref().unwrap().single_weather_projection()["forms"],
            serde_json::json!([2, 2])
        );
        for _ in 0..4 {
            tap(&mut g, GbButton::A);
            tap(&mut g, GbButton::Right);
            tap(&mut g, GbButton::A);
            menu(&mut g, |_| {});
        }
        let b = g.battle.as_ref().unwrap();
        let state = b.single_weather_projection();
        assert_eq!(state["turn"], start_turn + 5);
        assert_eq!(state["weather"], 0);
        assert_eq!(state["forms"], serde_json::json!([0, 0]));
        assert_eq!(b.player.type_ids, [0, 0]);
        assert_eq!(b.enemy.type_ids, [0, 0]);
        assert!(g.party[0].type_ids.iter().all(|&t| t == 0));
    }
}
