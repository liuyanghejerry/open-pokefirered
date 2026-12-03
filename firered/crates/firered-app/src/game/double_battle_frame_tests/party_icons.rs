//! Real encounter → Baton Pass → party → summary → restored party.
//! No direct post-start animation calls, save I/O, window or audio output.
use super::*;

fn icons(g: &FireRedGame) -> serde_json::Value {
    g.double_battle
        .as_ref()
        .unwrap()
        .required_party_debug()
        .unwrap()["icons"]
        .clone()
}

pub(super) fn tap(g: &mut FireRedGame, key: GbButton) {
    let mut input = InputState::new();
    input.press(key);
    g.update(&input);
    input.begin_frame();
    input.release(key);
    g.update(&input);
}

pub(super) fn encounter() -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = false;
    g.party = [
        "SQUIRTLE",
        "MAGIKARP",
        "UNOWN",
        "DEOXYS",
        "PIKACHU",
        "BULBASAUR",
    ]
    .into_iter()
    .zip([100, 80, 50, 20, 1, 0])
    .enumerate()
    .map(|(slot, (species, hp))| {
        let mut m = Mon::new(
            &g.pokedex,
            species,
            50,
            &[if slot == 0 { "BATON_PASS" } else { "SPLASH" }],
        );
        m.max_hp = 100;
        m.hp = hp;
        m.speed = if slot == 0 { 300 } else { 50 };
        m.ability = Some("NONE".into());
        m.personality = 3;
        m.shiny = false;
        m.is_egg = slot == 4;
        m.held_item = match slot {
            2 => Some("ORANGE_MAIL"),
            3 => Some("POTION"),
            4 => Some("PECHA_BERRY"),
            _ => None,
        }
        .map(str::to_owned);
        m.status = match slot {
            2 => Some(StatusCondition::Paralysis),
            3 => Some(StatusCondition::Burn),
            5 => Some(StatusCondition::Poison),
            _ => None,
        };
        m
    })
    .collect();
    let enemy: Vec<_> = (0..2)
        .map(|_| {
            let mut m = Mon::new(&g.pokedex, "MAGIKARP", 50, &["SPLASH"]);
            m.ability = Some("NONE".into());
            m.personality = 10000;
            m.shiny = false;
            m
        })
        .collect();
    g.double_battle = Some(Box::new(DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "PARTY_ICONS",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    )));
    g
}

pub(super) fn fixture() -> FireRedGame {
    let mut g = encounter();
    for frame in 0..20_000 {
        if g.double_battle
            .as_ref()
            .unwrap()
            .required_party_debug()
            .is_some_and(|s| s["phase"] == "PartyIn")
        {
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    assert_eq!(
        g.double_battle
            .as_ref()
            .unwrap()
            .required_party_debug()
            .unwrap()["phase"],
        "PartyIn"
    );
    g
}

#[test]
fn game_party_icons_follow_hp_callbacks_publish_only_at_vblank_and_reload_after_summary() {
    let mut g = fixture();
    let loaded = icons(&g);
    assert!(loaded["visible"]
        .as_array()
        .unwrap()
        .iter()
        .all(serde_json::Value::is_null));
    let original: Vec<Vec<i16>> = include_str!("../../../tests/fixtures/party_icons/expected.csv")
        .lines()
        .filter_map(|line| line.strip_prefix("S,"))
        .map(|line| line.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    let mut cursors = std::collections::BTreeSet::new();
    for frame in 0..180 {
        let before = icons(&g);
        let bg_before = g.double_battle.as_ref().unwrap().required_party_debug().unwrap()["backgrounds"].clone();
        let mut input = InputState::new();
        if let Some(key) = match frame {
            40 | 60 | 80 | 100 | 120 | 140 => Some(GbButton::Down),
            160 => Some(GbButton::Up),
            _ => None,
        } {
            input.press(key);
        }
        g.update(&input);
        let actual = icons(&g);
        let bg_after = g.double_battle.as_ref().unwrap().required_party_debug().unwrap()["backgrounds"].clone();
        assert_eq!(bg_after["palette"]["published"], bg_before["palette"]["cpu"],
            "BG palette shares the OBJ VBlank boundary, frame {frame}");
        assert_eq!(bg_after["cancel"][1], bg_before["cancel"][0],
            "CANCEL map uses queued BG DMA, frame {frame}");
        if frame > 0 {
            let oam = actual["objects"]["oam"].as_array().unwrap();
            let cpu = before["objects"]["cpu"].as_array().unwrap();
            assert_eq!(cpu.len(), 25, "six native groups of four and CANCEL");
            for (id, sprite) in cpu.iter().enumerate() {
                let visible = oam.iter().find(|o| o[0] == id);
                assert_eq!(
                    visible.is_none(),
                    sprite[8] == 1,
                    "hidden OBJ {id}, frame {frame}"
                );
                if let Some(visible) = visible {
                    assert_eq!(
                        visible[3], sprite[4],
                        "VBlank tile for OBJ {id}, frame {frame}"
                    );
                }
            }
        }
        for slot in 0..6 {
            let row = &original[frame * 6 + slot];
            assert_eq!(
                actual["cpu"][slot].as_array().unwrap()[..4],
                serde_json::json!(&row[3..7]).as_array().unwrap()[..],
                "frame {frame}, slot {slot}"
            );
            if frame > 0 {
                let cpu = &before["cpu"][slot];
                assert_eq!(
                    actual["visible"][slot],
                    serde_json::json!([cpu[3], cpu[4], cpu[5]]),
                    "VBlank publishes the previous CB2: frame {frame}, slot {slot}"
                );
            }
        }
        cursors.insert(g.double_battle.as_ref().unwrap().cursor);
        if [40, 80, 120, 160].contains(&frame) {
            let rng = (g.rng.state(), g.rng.calls());
            let pixels = raster(&mut g);
            assert_eq!(pixels, raster(&mut g));
            assert_eq!(actual, icons(&g));
            assert_eq!(bg_after, g.double_battle.as_ref().unwrap().required_party_debug().unwrap()["backgrounds"]);
            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
            if let Ok(path) = std::env::var("FIRERED_PARTY_ICONS_CAPTURE") {
                let dir = std::path::Path::new(&path);
                std::fs::create_dir_all(dir).unwrap();
                let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
                g.draw(&mut fb);
                fb.save_png(&dir.join(format!("party-{frame}.png")))
                    .unwrap();
            }
        }
    }
    assert_eq!(
        cursors.len(),
        7,
        "all six members and CANCEL must be reachable"
    );
    // At this point UP has returned from CANCEL to slot 5. Open slot 2's
    // SUMMARY and observe destruction/recreation through actual callbacks.
    for _ in 0..3 {
        tap(&mut g, GbButton::Up);
    }
    assert_eq!(g.double_battle.as_ref().unwrap().cursor, 2);
    for key in [GbButton::A, GbButton::Down, GbButton::A] {
        tap(&mut g, key);
    }
    for _ in 0..400 {
        if g.double_battle.as_ref().unwrap().debug_phase() == "summary" {
            break;
        }
        g.update(&InputState::new());
    }
    assert_eq!(g.double_battle.as_ref().unwrap().debug_phase(), "summary");
    assert!(
        icons(&g).is_null(),
        "party icons released before SUMMARY owns the scene"
    );
    tap(&mut g, GbButton::B);
    let mut reloaded = false;
    for _ in 0..400 {
        let current = icons(&g);
        if !current.is_null() {
            assert!(current["cpu"]
                .as_array()
                .unwrap()
                .iter()
                .all(|i| i[1] == 0 && i[2] == 0));
            assert!(current["visible"]
                .as_array()
                .unwrap()
                .iter()
                .all(serde_json::Value::is_null));
            reloaded = true;
            break;
        }
        g.update(&InputState::new());
    }
    assert!(
        reloaded,
        "CB2_InitPartyMenu reloads icons without animating them"
    );
    g.update(&InputState::new());
    g.update(&InputState::new());
    assert_eq!(icons(&g)["visible"][2], serde_json::json!([0, 0, -3]));
    assert_eq!(g.double_battle.as_ref().unwrap().cursor, 2);
}
