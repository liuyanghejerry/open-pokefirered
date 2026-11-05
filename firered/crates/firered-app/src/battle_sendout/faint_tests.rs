use super::*;
use crate::battle_sendout::{
    BattlerHandoff, LiveParty, NativeFlags, Opening, PictureKind, PictureRequest,
};
use crate::{field_tasks::FieldTasks, sfx::SfxBus};
use firered_data::{Mon, Pokedex};

#[test]
fn original_faint_callbacks_match_native_sprite_rows_and_release() {
    let rows: Vec<Vec<&str>> = include_str!("../../../../assets/forced_switch_native/faint.csv")
        .lines()
        .skip(1)
        .map(|l| l.split(',').collect())
        .collect();
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mut checked = 0;
    for b in 0..4u8 {
        for case in 0..9 {
            let frames: Vec<_> = rows
                .iter()
                .filter(|r| {
                    r[0].parse::<u8>().unwrap() == b && r[1].parse::<usize>().unwrap() == case
                })
                .collect();
            let first = frames[0];
            let form = first[3].parse::<u8>().unwrap();
            let mut mon = Mon::new(dex, first[2], 40, &["TACKLE"]);
            mon.personality = first[4].parse().unwrap();
            let party = [mon.clone(), mon.clone()];
            let mut owner = Opening::new(NativeFlags(9), [0, 1, 2, 3], [0, 0, 1, 1], 0);
            let mut tasks = FieldTasks::default();
            let mut sfx = SfxBus::new();
            let mut h = Host {
                state: &mut owner.state,
                sprites: &mut owner.sprites,
                palettes: &mut owner.palettes,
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
            let species = h.state.species_id(&mon.species);
            h.seed_double_replacement(std::array::from_fn(|id| BattlerHandoff {
                health: mon.clone(),
                picture: PictureRequest {
                    species,
                    species_name: mon.species.clone(),
                    kind: PictureKind::RealMon,
                    ot_id: mon.ot_id,
                    personality: mon.personality,
                    form: 0,
                    side: (id & 1) as u8,
                },
                substitute: false,
                transformed: false,
                sprite_present: true,
                visible: true,
                healthbox_visible: true,
                hp_numbers: false,
            }));
            let id = h.state.mon_sprites[usize::from(b)];
            let matrix = h.sprites.slot(id).matrix.unwrap();
            h.sprites.image_banks[usize::from(b)] = vec![vec![0xa5; 2048]; 4];
            h.state.forms[usize::from(b)] = form;
            let sprite = h.sprites.slot_mut(id);
            sprite.data = [0; 8];
            sprite.data[0] = i16::from(b);
            sprite.data[2] = species as i16;
            sprite.y = if b & 1 == 0 { 80 } else { 40 };
            sprite.callback = SpriteFunction::Dummy;
            h.state.exec_mask = 1 << b;
            for r in frames {
                let n = |i: usize| r[i].parse::<i32>().unwrap();
                if n(5) == 0 {
                    h.command_faint(b);
                } else {
                    h.run_controllers();
                }
                h.cb2_sprites_and_oam();
                let controller = match h.state.controllers[usize::from(b)] {
                    Controller::Faint(Phase::WaitSpecial) => 0,
                    Controller::Faint(Phase::WaitSprite) => 1,
                    Controller::RunCommand => 2,
                    other => panic!("unexpected {other:?}"),
                };
                assert_eq!(controller, n(6), "{r:?}");
                let s = h.sprites.slot(id);
                assert_eq!(s.in_use, n(11) != 0, "{r:?}");
                if s.in_use {
                    let callback = match s.callback {
                        SpriteFunction::Dummy => 0,
                        SpriteFunction::FaintPlayerSlide => 1,
                        SpriteFunction::FaintOpponentStart => 2,
                        SpriteFunction::FaintOpponentErase => 3,
                        other => panic!("{other:?}"),
                    };
                    assert_eq!(
                        [
                            callback,
                            i32::from(s.y2),
                            i32::from(s.data[3]),
                            i32::from(s.data[4])
                        ],
                        [n(7), n(8), n(9), n(10)],
                        "{r:?}"
                    );
                }
                let box_id = h.state.healthbox_sprites[usize::from(b)];
                assert_eq!(h.sprites.slot(box_id).invisible, n(12) != 0, "{r:?}");
                assert_eq!(
                    !h.sprites.matrix_used[usize::from(matrix)],
                    n(13) != 0,
                    "{r:?}"
                );
                let erased = h.sprites.image_banks[usize::from(b)][usize::from(form)]
                    .chunks_exact(256)
                    .enumerate()
                    .fold(0, |mask, (i, row)| {
                        if row.iter().all(|v| *v == 0) {
                            mask | 1 << i
                        } else {
                            mask
                        }
                    });
                assert_eq!(erased, n(14), "{r:?}");
                assert_eq!(h.state.exec_mask == 0, controller == 2);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, rows.len());
}
