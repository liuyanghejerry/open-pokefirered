//! Encounter preconditions followed by ordinary Game input. No audio device.
use super::*;

fn fixture(receive: bool, animate: bool) -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = animate;
    let make = |species: &str, moves: &[&str], speed: u16| {
        let mut m = Mon::new(&g.pokedex, species, 60, moves);
        m.speed = speed;
        m.hp = 4000;
        m.max_hp = 4000;
        m.ability = Some("NONE".into());
        m.held_item = None;
        m
    };
    g.party = vec![
        make(
            "SNORLAX",
            &["FOLLOW_ME", "MIRROR_MOVE", "MIRROR_MOVE", "SPLASH"],
            400,
        ),
        make("MAGIKARP", &["SPLASH"], 100),
    ];
    g.party[0].moves[1].1 = 9;
    g.party[0].moves[2].1 = 7;
    let mut enemy = vec![
        make("CLEFAIRY", &[if receive { "POUND" } else { "SPLASH" }], 200),
        make("PSYDUCK", &["SPLASH"], 90),
    ];
    // The copied move can choose either foe; both charge Pressure. Nothing
    // changes the selected action, target, history or RNG after play starts.
    for mon in &mut enemy {
        mon.ability = Some("PRESSURE".into());
    }
    g.double_battle = Some(Box::new(DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "MIRROR_MOVE",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    )));
    g
}

fn input(b: &DoubleBattle, receive: bool, frame: usize) -> InputState {
    let mut input = InputState::new();
    if frame == 0 || frame % 2 != 0 {
        return input;
    }
    let selecting_mirror = matches!(b.phase, DPhase::Choose { slot: 0 })
        && !b.action_list
        && !b.picking_target
        && (!receive || b.turn > 0);
    input.press(if selecting_mirror && b.cursor != 2 {
        GbButton::Down
    } else {
        GbButton::A
    });
    input
}

#[test]
fn game_mirror_move_uses_a_real_incoming_hit_and_returns_after_copied_hit_or_failure() {
    for receive in [false, true] {
        for animate in [false, true] {
            let mut g = fixture(receive, animate);
            let mut incoming = false;
            let mut pause_frames = 0;
            let mut copied = false;
            let mut failed = false;
            let mut pp_controller = false;
            let mut captured = false;
            for frame in 0..24000 {
                let b = g.double_battle.as_ref().unwrap();
                let history = b.mirror_move_debug();
                if receive && b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                    assert_eq!(history["last"][0], "POUND");
                    assert_eq!(history["from"][0][1], "POUND");
                    incoming = true;
                }
                if !history["call"].is_null() {
                    assert_eq!(receive, incoming);
                    assert_eq!(
                        b.action_finished_projection()["completed"],
                        if receive { 4 } else { 0 }
                    );
                    let phase = history["call"]["phase"].as_str().unwrap();
                    if phase.starts_with("Pause(") {
                        pause_frames += 1;
                        assert_eq!(b.player[0].mon.moves[2].1, 7);
                        assert_eq!(b.player_party[0].moves[2].1, 7);
                    }
                    if phase == "FailureData" {
                        assert_eq!(b.player[0].mon.moves[2].1, 6);
                        assert_eq!(b.player_party[0].moves[2].1, 7);
                        pp_controller = true;
                    }
                }
                if let Some(page) = b.debug_strike_controller() {
                    let caption = page["caption"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(|line| line.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    let copying = page["attacker"] == 0
                        && caption.contains("used")
                        && caption.contains("POUND");
                    let failing = caption.contains("MIRROR MOVE failed!");
                    copied |= copying;
                    failed |= failing;
                    if !captured && (copying || failing) && page["typed"] == true {
                        let before = b.studio_snapshot();
                        let rng = (g.rng.state(), g.rng.calls());
                        let art = raster(&mut g);
                        assert_eq!(art, raster(&mut g));
                        assert_eq!(before, g.double_battle.as_ref().unwrap().studio_snapshot());
                        assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                        if let Ok(dir) = std::env::var("FIRERED_MIRROR_CAPTURE") {
                            std::fs::write(
                                std::path::Path::new(&dir)
                                    .join(format!("mirror_{receive}_{animate}.rgba")),
                                art,
                            )
                            .unwrap();
                        }
                        captured = true;
                    }
                }
                let b = g.double_battle.as_ref().unwrap();
                if b.turn == if receive { 2 } else { 1 } && matches!(b.phase, DPhase::Choose { .. })
                {
                    break;
                }
                g.update(&input(b, receive, frame));
            }
            let b = g.double_battle.as_ref().unwrap();
            assert_eq!(
                b.turn,
                if receive { 2 } else { 1 },
                "{}",
                b.studio_snapshot()
            );
            assert_eq!(pause_frames, 64);
            assert_eq!(copied, receive);
            assert_eq!(failed, !receive);
            assert_eq!(pp_controller, !receive);
            assert!(captured, "{}", b.studio_snapshot());
            assert_eq!(b.player[0].mon.moves[1].1, 9);
            assert_eq!(b.player[0].mon.moves[2].1, if receive { 5 } else { 6 });
            assert_eq!(b.player_party[0].moves[2].1, if receive { 5 } else { 6 });
            assert_eq!(b.player[0].last_move.as_deref(), Some("MIRROR_MOVE"));
            assert_eq!(
                b.studio_snapshot()["battlers"][0]["last_resulting"],
                if receive { "POUND" } else { "MIRROR_MOVE" }
            );
            assert_eq!(b.enemy.iter().any(|mon| mon.mon.hp < 4000), receive);
            assert!(b.debug_strike_controller().is_none());
        }
    }
}
