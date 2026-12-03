//! Ordinary Game inputs reach end-turn items; no device or save is opened.
use super::*;

#[test]
fn game_residual_items_await_hp_pp_stats_flavor_and_yawn_before_next_holder_or_turn() {
    for animate in [false, true] {
        for item in [
            "LEFTOVERS",
            "LEPPA_BERRY",
            "LIECHI_BERRY",
            "GANLON_BERRY",
            "SALAC_BERRY",
            "PETAYA_BERRY",
            "APICOT_BERRY",
            "LANSAT_BERRY",
            "STARF_BERRY",
        ] {
            let mut g = FireRedGame::new("PalletTown").unwrap();
            g.text_speed = 2;
            g.battle_anim = animate;
            let make = |held: &str, speed: u16, hp: u16| {
                let mut m = Mon::new(&g.pokedex, "PORYGON", 5, &["SPLASH"]);
                m.ability = Some("NONE".into());
                m.held_item = Some(held.into());
                m.speed = speed;
                m.max_hp = 160;
                m.hp = hp;
                m
            };
            let initial_hp = if item == "LEFTOVERS" { 80 } else { 40 };
            g.party = vec![make(item, 300, initial_hp), make("FIGY_BERRY", 100, 40)];
            g.party[1].nature = 5; // Bold dislikes spicy.
            if item == "LEFTOVERS" {
                g.party[0].status = Some(StatusCondition::Poison);
            }
            if item == "LEPPA_BERRY" {
                g.party[0].moves.push(("FIRE_BLAST".into(), 0));
            }
            let enemies = vec![make("SITRUS_BERRY", 200, 60), make("CHESTO_BERRY", 80, 160)];
            let mut b = DoubleBattle::new_trainer_shared(
                &g.pokedex,
                &g.party,
                "RESIDUAL_ITEMS",
                "TRAINER",
                1,
                enemies,
                &mut g.rng,
            );
            b.enemy[1].yawn = 1;
            g.double_battle = Some(Box::new(b));
            let mut holders = Vec::new();
            let mut text_frames = [0; 4];
            let mut saw_bar = false;
            let mut saw_flavor = false;
            let mut saw_confusion = false;
            let mut saw_stat_anim = false;
            for tick in 0..24_000 {
                let b = g.double_battle.as_ref().unwrap();
                let effect = b.held_item_projection();
                if let Some(id) = effect["active"]["holder"].as_u64() {
                    let id = id as usize;
                    let phase = effect["active"]["phase"].as_str().unwrap();
                    if holders.last() != Some(&id) {
                        holders.push(id);
                    }
                    assert_eq!(b.turn, 0, "end-turn children still own the old turn");
                    if id == 0 {
                        assert_eq!(b.enemy[0].mon.hp, 60, "later holder cannot heal early");
                        assert_eq!(b.player[1].mon.hp, 40);
                        assert_eq!(b.enemy[1].yawn, 1);
                        if item == "LEFTOVERS"
                            && matches!(phase, "Text" | "Healthbar" | "HealthData")
                        {
                            assert_eq!(
                                b.player[0].mon.hp, initial_hp,
                                "caption/bar precede datahpupdate and poison"
                            );
                            assert_eq!(b.player_party[0].hp, initial_hp);
                            saw_bar |= phase == "Healthbar";
                        }
                    }
                    if id == 1 {
                        assert_eq!(b.player[1].mon.hp, 40);
                        assert_eq!(
                            b.player[0].mon.hp,
                            if item == "LEFTOVERS" { 70 } else { 40 }
                        );
                    }
                    if id == 2 && phase == "FlavorText" {
                        saw_flavor = true;
                        assert_eq!((b.player[1].mon.hp, b.player[1].confusion), (60, 0));
                        assert_eq!(b.player[1].mon.held_item.as_deref(), Some("FIGY_BERRY"));
                    }
                    if id == 2 && phase == "ConfusionText" {
                        saw_confusion = true;
                        assert!((2..=5).contains(&b.player[1].confusion));
                    }
                    if phase == "Text" {
                        text_frames[id] += 1;
                        if id == 1 {
                            assert_eq!(b.enemy[0].mon.hp, 60);
                        }
                        if id == 3 {
                            assert_eq!(b.enemy[1].yawn, 0, "ITEMS2 follows Yawn");
                            assert_eq!(b.enemy[1].status, StatusCondition::None);
                            assert_eq!(b.enemy[1].mon.held_item.as_deref(), Some("CHESTO_BERRY"));
                        }
                        if text_frames[id] == 60 {
                            let rng = (g.rng.state(), g.rng.calls());
                            let pixels = raster(&mut g);
                            assert_eq!(pixels, raster(&mut g));
                            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                            assert_eq!(
                                effect,
                                g.double_battle.as_ref().unwrap().held_item_projection()
                            );
                            if animate && item == "LEFTOVERS"
                                || item == "LIECHI_BERRY" && !animate && id == 0
                            {
                                if let Ok(dir) = std::env::var("FIRERED_RESIDUAL_ITEMS_CAPTURE") {
                                    std::fs::write(
                                        std::path::Path::new(&dir)
                                            .join(format!("{item}_{id}.rgba")),
                                        pixels,
                                    )
                                    .unwrap();
                                }
                            }
                        }
                    }
                    let b = g.double_battle.as_ref().unwrap();
                    if id == 0
                        && b.debug_animation()
                            .is_some_and(|a| a["label"] == "General_StatsChange")
                    {
                        saw_stat_anim = true;
                    }
                }
                let b = g.double_battle.as_ref().unwrap();
                if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                    break;
                }
                let mut input = InputState::new();
                if tick % 2 == 0 {
                    input.press(GbButton::A);
                }
                g.update(&input);
            }
            let b = g.double_battle.as_ref().unwrap();
            assert_eq!(b.turn, 1, "{item}: {}", b.studio_snapshot());
            assert_eq!(
                holders,
                [0, 1, 2, 3],
                "{item}: snapshot order survives stat changes"
            );
            assert!(text_frames.iter().all(|&n| n >= 64));
            assert!(saw_flavor && saw_confusion);
            assert_eq!(b.enemy[0].mon.hp, 90);
            assert_eq!(b.player[1].mon.hp, 60);
            assert!(b.enemy.iter().all(|b| b.mon.held_item.is_none()));
            assert_eq!(b.player[0].mon.held_item.is_some(), item == "LEFTOVERS");
            assert_eq!(saw_bar, item == "LEFTOVERS");
            let stages = b.player[0].stages;
            let sum = stages.attack + stages.defense + stages.speed + stages.sp_atk + stages.sp_def;
            let is_stat = matches!(
                item,
                "LIECHI_BERRY"
                    | "GANLON_BERRY"
                    | "SALAC_BERRY"
                    | "PETAYA_BERRY"
                    | "APICOT_BERRY"
                    | "STARF_BERRY"
            );
            assert_eq!(
                saw_stat_anim, is_stat,
                "stat animation also runs with animations OFF"
            );
            assert_eq!(
                sum,
                if item == "STARF_BERRY" {
                    2
                } else {
                    i8::from(is_stat)
                }
            );
            assert_eq!(b.player[0].focus_energy, item == "LANSAT_BERRY");
            if item == "LEPPA_BERRY" {
                assert_eq!(b.player[0].mon.moves[1].1, 5);
                assert_eq!(b.player_party[0].moves[1].1, 5);
            }
        }
    }
}
