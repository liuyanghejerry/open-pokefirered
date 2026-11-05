use super::*;
use crate::{
    battle_sendout::{LiveParty, NativeFlags, Opening},
    field_tasks::FieldTasks,
    sfx::SfxBus,
};
use firered_data::{Mon, Pokedex};

#[test]
fn wild_sprite_and_controller_match_original_gate_cry_healthbox_and_shiny_ack() {
    let rows: Vec<Vec<i64>> = include_str!("../../tests/fixtures/double_opening/wild_sprite.txt")
        .lines()
        .filter(|s| s.starts_with("W,"))
        .map(|line| {
            line.split(',')
                .skip(1)
                .map(|s| s.parse().unwrap())
                .collect()
        })
        .collect();
    let dex = Pokedex::shared();
    let growth = dex.growth();
    // A floating species makes the original shadow callback request observable;
    // a ground species legitimately keeps SetInvisible even when it is called.
    let mut mon = Mon::new(dex, "GASTLY", 5, &["TACKLE"]);
    mon.ot_id = 0;
    mon.personality = 10000; // no shiny tasks in this C controller fixture
    let load: Vec<Vec<i64>> = include_str!("../../tests/fixtures/double_opening/wild_sprite.txt")
        .lines()
        .filter(|s| s.starts_with("L,"))
        .map(|s| s.split(',').skip(1).map(|v| v.parse().unwrap()).collect())
        .collect();
    for profile in 0..4 {
        let mut o = Opening::new(NativeFlags(0), [0, 1, 2, 3], [0; 4], 0);
        let mut tasks = FieldTasks::default();
        let mut sfx = SfxBus::new();
        let mut h = Host {
            state: &mut o.state,
            sprites: &mut o.sprites,
            palettes: &mut o.palettes,
            tasks: &mut tasks,
            sfx: &mut sfx,
            mons: LiveParty {
                player: vec![&mon],
                enemy: vec![&mon],
            },
            growth: &growth,
            dex_seen: &[],
            dex_caught: &[],
        };
        // Existing resource fixture; only the tested LoadMon command replaces
        // its already visible foe with the actual original wild entrance.
        h.seed_post_greeting_single();
        let old = h.state.mon_sprites[1];
        h.sprites.free_matrix(old);
        h.sprites.destroy(old);
        h.hide_healthbox(1);
        h.sprites.slot_mut(h.state.shadow_sprites[1]).callback = SpriteFunction::SetInvisible;
        if profile >= 2 {
            h.state.flags = NativeFlags(0x8000);
        }
        h.command_load_wild_mon(1);
        let id = h.state.mon_sprites[1];
        assert_eq!(h.sprites.slot(id).x2, -240);
        assert_eq!(h.state.exec_mask, 2);
        let ghost = h.state.pictures[1].as_ref().unwrap().kind == super::super::PictureKind::Ghost;
        let shadow =
            h.sprites.slot(h.state.shadow_sprites[1]).callback == SpriteFunction::EnemyShadow;
        if ghost {
            assert_eq!(h.sprites.slot(id).y, 40);
        }
        assert_eq!(
            [
                profile as i64,
                i64::from(ghost),
                i64::from(ghost),
                i64::from(shadow),
                i64::from(h.state.health[1].tried_shiny),
                i64::from(h.state.health[1].finished_shiny),
            ],
            load[profile].as_slice(),
            "original LoadMon branches"
        );
        for frame in 0..150 {
            h.state.intro_slide_active =
                profile % 2 == 1 && (frame < 7 || (25..30).contains(&frame));
            let previous_callback = h.sprites.slot(id).callback;
            h.run_controller(1);
            h.cb2_sprites_and_oam();
            if matches!(
                previous_callback,
                SpriteFunction::WildMonStart | SpriteFunction::WildMonHealthbox
            ) {
                assert_eq!(
                    h.palettes.selected, 0x20000,
                    "fade begins in callback at frame {frame}"
                );
            }
            h.palettes.update();
            h.sprites.vblank();
            h.palettes.vblank_transfer();
            let sprite = h.sprites.slot(id);
            let callback = match sprite.callback {
                SpriteFunction::WildMonSlide => 1,
                SpriteFunction::WildMonHealthbox => 2,
                SpriteFunction::IdleMon => 3,
                other => panic!("unexpected callback {other:?}"),
            };
            let expected = &rows[profile * 150 + frame];
            let health = h.state.health[1];
            let visible = !h.sprites.slot(h.state.healthbox_sprites[1]).invisible;
            let cries = h
                .sfx
                .recent()
                .iter()
                .filter(|e| e.cry_mode.is_some())
                .collect::<Vec<_>>();
            assert!(cries
                .iter()
                .all(|e| e.pan == 25 && e.cry_mode == Some("normal")));
            let actual = [
                profile as i64,
                frame as i64,
                i64::from(sprite.x2),
                callback,
                i64::from(h.state.exec_mask),
                i64::from(health.tried_shiny),
                i64::from(health.finished_shiny),
                i64::from(visible),
                cries.len() as i64,
            ];
            assert_eq!(
                actual,
                expected[..9],
                "original callback profile{profile} frame{frame}"
            );
            // The original fade owner clears the mask when a fade finishes.
            assert!(matches!(h.palettes.selected, 0 | 0x20000));
            assert_eq!(h.palettes.fade.as_ref().unwrap().target5(), [8, 8, 8]);
            if frame == 149 {
                assert_eq!(
                    &h.palettes.published[272..288],
                    &h.palettes.unfaded[272..288]
                );
            }
        }
    }
}
