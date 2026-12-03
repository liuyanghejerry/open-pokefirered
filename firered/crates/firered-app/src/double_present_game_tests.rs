//! Game-owned audio/options integration, using an actual selected double turn.
use super::*;
use crate::double_battle::{DPhase, DoubleBattle};

fn frame(g: &mut FireRedGame, confirm: bool) {
    let mut input = InputState::new();
    if confirm {
        input.press(GbButton::A);
    }
    g.update(&input);
}
fn present(g: &FireRedGame) -> serde_json::Value {
    g.double_battle.as_ref().unwrap().studio_snapshot()["present"].clone()
}
fn board() -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    let make = |species, moves: &[&str], speed| {
        let mut m = Mon::new(&g.pokedex, species, 37, moves);
        m.speed = speed;
        m.ability = None;
        m.held_item = None;
        m.attack = 103;
        m.defense = 73;
        m.max_hp = 155;
        m.hp = 83;
        m
    };
    g.party = vec![
        make("DELIBIRD", &["PRESENT"], 400),
        make("CLEFABLE", &["SPLASH"], 300),
    ];
    let enemies = vec![
        make("RATTATA", &["SPLASH"], 200),
        make("MEOWTH", &["SPLASH"], 100),
    ];
    g.double_battle = Some(Box::new(DoubleBattle::new_trainer_shared(
        &g.pokedex, &g.party, "TEST", "TEST", 0, enemies, &mut g.rng,
    )));
    for n in 0..4000 {
        let b = g.double_battle.as_ref().unwrap();
        if matches!(b.phase, DPhase::Choose { slot: 0 }) && b.entry_done() {
            break;
        }
        frame(&mut g, n % 4 == 0);
    }
    assert_eq!(
        g.double_battle.as_ref().unwrap().phase,
        DPhase::Choose { slot: 0 }
    );
    let db = g.double_battle.as_mut().unwrap();
    db.choose_action(&g.pokedex, &g.chart, 0, "PRESENT", 0);
    db.choose_action(&g.pokedex, &g.chart, 1, "SPLASH", 0);
    assert_eq!(
        present(&g)["pc"],
        "Accuracy",
        "real selected action installed its script"
    );
    // Declared native state at the first script opcode, not a selected outcome
    // or a controller/movie completion. Accuracy/chooser still execute normally.
    let seed = (0..10000)
        .find(|seed| {
            let mut r = EncounterRng::from_native_state(*seed);
            r.next(100) < 90 && r.next(256) < 204
        })
        .unwrap();
    g.rng = EncounterRng::from_native_state(seed);
    g
}
fn until(g: &mut FireRedGame, pc: &str) {
    for _ in 0..3000 {
        if present(g)["pc"] == pc {
            return;
        }
        frame(g, false);
    }
    panic!("actual Game callbacks did not reach {pc}: {}", present(g));
}

#[test]
fn game_double_present_waits_for_both_real_se_players_and_stops_them_after_thirty_busy_observations(
) {
    let mut g = board();
    g.battle_anim = true;
    until(&mut g, "AttackAnimation");
    let music = g.sfx.player_state(0);
    for player in [1, 2] {
        let song = firered_data::sfx::songs()
            .iter()
            .filter(|s| s.player == player)
            .max_by_key(|s| s.frames)
            .unwrap();
        assert!(
            song.frames > 32,
            "real song remains busy throughout the native wait"
        );
        assert!(g.sfx.play(song.id).started);
    }
    assert!(g.sfx.native_se_playing());
    for n in 1..=30 {
        frame(&mut g, false);
        let p = present(&g);
        assert!(p["movie"].is_null(), "no movie before native DoMove state0");
        assert_eq!(
            p["controllers"][0],
            if n < 30 { "HandleMove" } else { "DoMove(0)" },
            "busy observation {n}"
        );
        assert_eq!(
            g.sfx.native_se_playing(),
            n < 30,
            "Game drains the actual stop request"
        );
    }
    assert_eq!(g.sfx.player_state(0), music, "SE timeout preserves BGM");
    assert_eq!(
        g.sfx.last().unwrap().source,
        crate::sfx::SfxSource::StopSePlayers
    );
    for _ in 0..6 {
        frame(&mut g, false);
        if present(&g)["movie"] == "Main" {
            return;
        }
    }
    panic!("real native Present movie did not start after the audio controller released");
}

#[test]
fn game_double_present_honors_the_saved_animation_option_and_runs_native_text_cb2() {
    let mut g = board();
    g.battle_anim = false;
    until(&mut g, "AttackAnimation");
    assert_eq!(present(&g)["native_text"]["string_id"], 4);
    assert_eq!(
        present(&g)["native_text"]["active"],
        false,
        "Game advanced the actual used-move printer"
    );
    frame(&mut g, false);
    assert_eq!(present(&g)["pc"], "NoAnimationPause");
    for n in 1..=32 {
        frame(&mut g, false);
        let p = present(&g);
        assert!(p["movie"].is_null());
        assert_eq!(
            p["pc"],
            if n < 32 {
                "NoAnimationPause"
            } else {
                "WaitAnimation"
            }
        );
    }
    assert!(!g.double_battle.as_ref().unwrap().anim_on);
}
