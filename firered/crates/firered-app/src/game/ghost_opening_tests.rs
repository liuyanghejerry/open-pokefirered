//! Silph Scope through real Game callbacks and shared render resources.
use super::wild_opening_tests::{capture, fixture_at};
use super::*;

fn picture(g: &FireRedGame, ghost: bool) -> Vec<u8> {
    if ghost {
        return include_bytes!("../../../../assets/battle_ghost.rgba").to_vec();
    }
    let enemy = &g.battle.as_ref().unwrap().enemy;
    let art = firered_data::IconDb::shared()
        .front_for("MAROWAK", enemy.personality)
        .unwrap();
    if enemy.shiny {
        firered_data::battle_bg::tint_shiny("MAROWAK", &art).unwrap()
    } else {
        art.into_owned()
    }
}

fn check_picture(fb: &FrameBuffer, art: &[u8], ghost: bool, mosaic: usize) {
    let (ox, oy) = if ghost {
        (144, 8)
    } else {
        firered_data::battle_bg::enemy_pic_origin("MAROWAK")
    };
    let mut pixels = 0;
    // MonBG applies BG mosaic to display coordinates, before scrolling.
    // Opaque source pixels in this region cannot be covered by a healthbox.
    for y in 0..100usize {
        for x in 120..240usize {
            let sx = (x - x % mosaic) as i32 - ox;
            let sy = (y - y % mosaic) as i32 - oy;
            if !(0..64).contains(&sx) || !(0..64).contains(&sy) {
                continue;
            }
            let color = &art[((sy * 64 + sx) * 4) as usize..][..4];
            if color[3] == 0 {
                continue;
            }
            let actual = fb.get_pixel(x as u32, y as u32).unwrap();
            assert!(
                [actual.r, actual.g, actual.b]
                    .iter()
                    .zip(color)
                    .all(|(&a, &b)| a.abs_diff(b) <= 1),
                "ghost={ghost} mosaic={mosaic} pixel {x},{y}: actual {actual:?}, source {color:?}"
            );
            pixels += 1;
        }
    }
    assert!(pixels > 0);
}

#[test]
fn silph_scope_uses_original_script_real_mosaic_identity_and_new_ab_gates() {
    let oracle: Vec<Vec<u16>> = include_str!("../../tests/fixtures/ghost_unveil/transform.txt")
        .lines()
        .map(|s| s.split(',').skip(1).map(|v| v.parse().unwrap()).collect())
        .collect();
    for (animations, shiny, owned) in [
        (false, false, false),
        (true, false, false),
        (false, true, true),
        (true, true, true),
    ] {
        let mut g = fixture_at("PokemonTower_6F", "MAROWAK", shiny);
        g.player_female = shiny;
        g.battle_anim = animations;
        g.bag.add("SILPH_SCOPE", 1);
        if owned {
            g.dex_caught.push("MAROWAK".into());
        } // old save missing Seen
        g.pending_marowak = true;
        g.start_wild_battle("MAROWAK", 5);
        let identity = (
            g.battle.as_ref().unwrap().enemy.species.clone(),
            g.battle.as_ref().unwrap().enemy.personality,
        );
        let pp = g.battle.as_ref().unwrap().player.moves.clone();
        let hp = (
            g.battle.as_ref().unwrap().player.hp,
            g.battle.as_ref().unwrap().enemy.hp,
        );
        let idle = InputState::new();
        let mut held = InputState::new();
        held.press(GbButton::A);
        let mut confirm = InputState::new();
        confirm.press(GbButton::B);
        let (mut first_wait, mut identity_wait, mut sample) = (0, 0, 0);
        let mut pages = Vec::new();
        let mut confirmed = false;
        let mut menu = false;
        for _ in 0..5000 {
            let b = g.battle.as_ref().unwrap();
            assert_eq!((b.enemy.species.clone(), b.enemy.personality), identity);
            assert_eq!(b.player.moves, pp);
            assert_eq!((b.player.hp, b.enemy.hp), hp);
            assert!(b.debug_oak_page().is_none());
            assert!(b.marowak_event && b.ghost_battle && !b.ghost_concealed);
            let Some(o) = b.single_opening_debug() else {
                assert_eq!(b.debug_phase(), "menu");
                menu = true;
                let art = picture(&g, false);
                let fb = capture(&mut g, &format!("scope_menu_{animations}_{shiny}"));
                check_picture(&fb, &art, false, 1);
                break;
            };
            let before_draw = matches!(
                o["stage"].as_str().unwrap(),
                "InitVideo"
                    | "StartBattle"
                    | "Begin"
                    | "GetMonData"
                    | "PrepareSlide"
                    | "DrawTrainers"
            );
            assert_eq!(
                g.dex_seen.contains(&"MAROWAK".to_owned()),
                !before_draw,
                "original DrawTrainers records the scoped species before reveal"
            );
            if !before_draw {
                assert_eq!(b.caught_new_dex, !owned);
            }
            let n = &o["native"];
            let revealed = n["pictures"][1] == "RealMon";
            assert_eq!(
                b.enemy.display_name(),
                if revealed { "MAROWAK" } else { "GHOST" }
            );
            assert!(!n["sprites"].as_array().unwrap().iter().any(|s| matches!(
                s["callback"].as_str(),
                Some("ShinyOrbit" | "ShinyDiagonal" | "EnemyShadow")
            )));
            if let Some(t) = n["reaction"]["transform"].as_array() {
                if sample < oracle.len() {
                    let row = &oracle[sample];
                    let actual: Vec<u16> = t.iter().map(|v| v.as_u64().unwrap() as u16).collect();
                    assert_eq!(
                        actual,
                        [row[1], row[2], row[3], row[6]],
                        "callback {sample}"
                    );
                    assert_eq!(n["mosaic"], row[4]);
                    assert_eq!(n["bg1_mosaic"], row[5] != 0);
                    assert_eq!(revealed, row[6] != 0);
                    assert_eq!(n["reaction"]["visual"], u16::from(row[8] == 0));
                    assert_eq!(n["exec"], 2, "actual opponent controller retains the gate");
                    if [0, 24, 45, 46, 47, 60, 91, 92].contains(&sample) {
                        // Game publishes the preceding CB2's BG tiles/palette
                        // and MOSAIC at VBlank before this callback executes.
                        // CPU identity above changes now; the BG image follows
                        // at the next publication, not during draw().
                        let published = &oracle[sample.saturating_sub(1)];
                        let ghost = published[6] == 0;
                        let art = picture(&g, ghost);
                        let fb = capture(
                            &mut g,
                            &format!("scope_mosaic_{sample}_{animations}_{shiny}"),
                        );
                        check_picture(&fb, &art, ghost, usize::from(published[3]) + 1);
                    }
                    sample += 1;
                }
            }
            let mut input = if first_wait >= 30 && !confirmed {
                &held
            } else {
                &idle
            };
            if let Some(id) = o["text"]["string_id"].as_u64() {
                if pages.last() != Some(&id) {
                    pages.push(id);
                }
                if id == 380 {
                    assert_ne!(
                        o["text"]["waiting_new_ab"], true,
                        "unveiled text has no extra prompt"
                    );
                }
                if o["text"]["waiting_new_ab"] == true {
                    assert_eq!(n["mon_sprites"][0].as_u64().unwrap() < 64, true);
                    assert_eq!(
                        o["mon_count"], 1,
                        "player throw follows the complete revelation"
                    );
                    assert_eq!(n["exec"], 1, "the message controller owns paragraph waits");
                    match id {
                        0 => {
                            first_wait += 1;
                            assert_eq!(o["ghost_script"], serde_json::json!([0, 0]));
                            if first_wait == 30 {
                                capture(&mut g, &format!("scope_greeting_{animations}_{shiny}"));
                                input = &held;
                            }
                        }
                        381 => {
                            identity_wait += 1;
                            assert_eq!(o["ghost_script"], serde_json::json!([6, 0]));
                            if identity_wait == 100 {
                                capture(&mut g, &format!("scope_identity_{animations}_{shiny}"));
                                input = &idle; // release the held A before accepting B
                            } else if identity_wait == 101 {
                                input = &confirm;
                                confirmed = true;
                            }
                        }
                        _ => panic!("unexpected prompt {id}"),
                    }
                }
            }
            g.update(input);
        }
        assert!(menu && confirmed);
        assert_eq!(pages, [0, 380, 381, 1]);
        assert_eq!(sample, oracle.len());
        assert_eq!(
            identity_wait, 101,
            "held A cannot skip the identity paragraph"
        );
        assert_eq!(
            g.dex_seen
                .iter()
                .filter(|s| s.as_str() == "MAROWAK")
                .count(),
            1
        );
        assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
        let n = g.battle.as_ref().unwrap().native_sendout_debug().unwrap();
        assert_eq!(n["exec"], 0);
        assert_eq!(n["mosaic"], 0);
        assert_eq!(n["bg1_mosaic"], false);
        assert_eq!(n["anim_bg_nonzero"], 0);
        assert_eq!(n["reaction"]["active"], false);
        let sounds: Vec<_> = g
            .sfx
            .recent()
            .iter()
            .filter(|e| e.id == 196 || e.id == 197)
            .collect();
        assert_eq!(sounds.len(), 2);
        assert_eq!(
            (sounds[0].id, sounds[1].id, sounds[0].pan, sounds[1].pan),
            (196, 197, 63, 63)
        );
        assert_eq!(
            sounds[1].frame - sounds[0].frame,
            49,
            "Task_WaitAndPlaySE uses post-decrement"
        );
    }
}
