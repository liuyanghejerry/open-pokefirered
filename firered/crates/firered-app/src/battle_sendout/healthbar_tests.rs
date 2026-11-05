use super::*;
use crate::battle_sendout::{
    BattlerHandoff, LiveParty, NativeFlags, Opening, PictureKind, PictureRequest,
};
use crate::{field_tasks::FieldTasks, sfx::SfxBus};
use firered_data::{Mon, Pokedex};

#[test]
fn native_healthbar_controller_publishes_original_q8_pixels_and_numeric_hp() {
    let rows: Vec<Vec<i32>> = include_str!("../../tests/fixtures/hp_bar_original.csv")
        .lines()
        .map(|line| line.split(',').map(|n| n.parse().unwrap()).collect())
        .collect();
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mut cases = 0;
    for b in 0..4u8 {
        for numbers in [false, true] {
            if numbers && b & 1 != 0 {
                continue;
            }
            // Native HP text has three digits. The separate arithmetic oracle
            // covers u16 maxima too; real healthboxes use ordinary battle stats.
            for case in 0..113 {
                let frames: Vec<_> = rows
                    .iter()
                    .filter(|r| r[0] == case && r[1] <= 999)
                    .collect();
                if frames.is_empty() {
                    continue;
                }
                let first = frames[0];
                let mut mon = Mon::new(dex, "PIKACHU", 50, &["TACKLE"]);
                mon.max_hp = first[1] as u16;
                mon.hp = first[2] as u16;
                let party = [mon.clone(), mon.clone()];
                let mut o = Opening::new(NativeFlags(9), [0, 1, 2, 3], [0, 0, 1, 1], 0);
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
                    hp_numbers: numbers && id == usize::from(b),
                }));
                h.state.exec_mask = 1 << b;
                h.command_health_bar(b, (first[2] - first[3]) as i16);
                let main = h.state.healthbox_sprites[usize::from(b)];
                let bar_id = h.sprites.slot(main).data[5] as u8;
                let base = usize::from(h.sprites.slot(bar_id).tile_num) * 32;
                for r in frames {
                    h.run_controllers();
                    assert_eq!(
                        h.mon(h.party_mon(b)).hp,
                        mon.hp,
                        "a graphical controller cannot write party HP"
                    );
                    assert_eq!(h.state.exec_mask == 0, r[5] == -1, "case {case}: {r:?}");
                    if !numbers {
                        let element = if r[8] > 24 {
                            3
                        } else if r[8] > 9 {
                            47
                        } else {
                            56
                        };
                        let art = assets::art("interface/healthbox_elements");
                        for tile in 0..6 {
                            let fill = (r[8] - tile as i32 * 8).clamp(0, 8) as usize;
                            assert_eq!(
                                &h.sprites.obj_vram[base + (tile + 2) * 32..base + (tile + 3) * 32],
                                &art[(element + fill) * 32..(element + fill + 1) * 32],
                                "case {case}: {r:?}"
                            );
                        }
                    } else {
                        let font = include_bytes!("../../../../assets/font/battle_bold_hp.bin");
                        for (i, ch) in format!("{:>3}", r[7]).chars().enumerate() {
                            let glyph = ch.to_digit(10).map_or(0, |n| n as usize + 1);
                            for y in 0..8 {
                                for x in 0..8 {
                                    let shade = font[glyph * 64 + y * 8 + x];
                                    let color = match shade {
                                        0 => 0,
                                        1 => 1,
                                        _ => 3,
                                    };
                                    let packed =
                                        h.sprites.obj_vram[base + (i + 1) * 32 + y * 4 + x / 2];
                                    assert_eq!(
                                        (packed >> ((x & 1) * 4)) & 15,
                                        color,
                                        "case {case}: {r:?}"
                                    );
                                }
                            }
                        }
                    }
                }
                assert!(h.state.hp_bars[usize::from(b)].is_none());
                cases += 1;
            }
        }
    }
    assert!(cases > 500);
}
