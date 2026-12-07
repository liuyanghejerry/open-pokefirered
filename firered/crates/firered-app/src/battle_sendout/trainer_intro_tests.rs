use super::*;
use crate::{
    battle_sendout::{LiveParty, NativeFlags, Opening},
    field_tasks::FieldTasks,
    sfx::SfxBus,
};
use firered_data::{Mon, Pokedex};

#[test]
fn trainer_slide_matches_original_gate_and_next_cb1_ack_for_both_genders() {
    let rows: Vec<Vec<i64>> = include_str!("../../tests/fixtures/double_opening/expected.txt")
        .lines()
        .filter_map(|s| s.strip_prefix("S,"))
        .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let party = [
        Mon::new(dex, "BULBASAUR", 5, &["TACKLE"]),
        Mon::new(dex, "SQUIRTLE", 5, &["TACKLE"]),
    ];
    for gender in 0..2 {
        for profile in 0..2 {
            let mut o = Opening::new(NativeFlags(9), [0, 1, 2, 3], [0, 0, 1, 1], gender);
            let mut tasks = FieldTasks::default();
            let mut sfx = SfxBus::new();
            let mut h = Host {
                state: &mut o.state,
                sprites: &mut o.sprites,
                palettes: &mut o.palettes,
                tasks: &mut tasks,
                sfx: &mut sfx,
                mons: LiveParty {
                    player: party.iter().collect(),
                    enemy: party.iter().collect(),
                },
                growth: &growth,
                dex_seen: &[],
                dex_caught: &[],
            };
            h.seed_double_intro();
            h.command_draw_trainer(0, None);
            h.command_draw_trainer(1, Some("TRAINER_PIC_YOUNG_COUPLE"));
            let p = h.state.mon_sprites[0];
            let e = h.state.mon_sprites[1];
            let key = if gender == 0 {
                "trainer_back/red"
            } else {
                "trainer_back/leaf"
            };
            assert_eq!(h.sprites.slot(p).frames.concat(), assets::art(key));
            assert_eq!((h.sprites.slot(p).x, h.sprites.slot(p).y), (80, 80));
            assert_eq!((h.sprites.slot(e).x, h.sprites.slot(e).y), (176, 40));
            let (trainer_id, _, _) =
                firered_data::static_catalogs::sendout_trainer("TRAINER_PIC_YOUNG_COUPLE")
                    .unwrap();
            assert_eq!(h.sprites.slot(e).affine_param, trainer_id);
            assert_ne!(h.sprites.slot(e).tile_num, h.sprites.slot(e).data[5] as u16);
            assert!(h
                .sprites
                .slots
                .iter()
                .all(|s| !s.in_use || s.image_bank.is_none()));
            for frame in 0..145 {
                h.state.intro_slide_active =
                    profile == 1 && (frame < 7 || (25..30).contains(&frame));
                h.run_controllers();
                h.cb2_sprites_and_oam();
                h.sprites.vblank();
                h.palettes.vblank_transfer();
                let player = h.sprites.slot(p);
                let enemy = h.sprites.slot(e);
                let actual = [
                    profile,
                    frame,
                    i64::from(player.x2),
                    i64::from(enemy.x2),
                    i64::from(h.state.exec_mask),
                    i64::from(player.callback == SpriteFunction::Dummy),
                    i64::from(enemy.callback == SpriteFunction::Dummy),
                ];
                assert_eq!(
                    actual.as_slice(),
                    rows[(profile * 145 + frame) as usize],
                    "gender={gender} frame={frame}"
                );
            }
        }
    }
}
