use super::super::{
    BattlerHandoff, LiveParty, NativeFlags, Opening, PictureKind, PictureRequest, SpriteFunction,
};
use super::*;
use crate::{field_tasks::FieldTasks, sfx::SfxBus};
use firered_data::{Mon, Pokedex};

fn rows() -> Vec<Vec<i32>> {
    include_str!("../../tests/fixtures/return_to_ball/expected.csv")
        .lines()
        .map(|line| line.split(',').map(|n| n.parse().unwrap()).collect())
        .collect()
}

fn host(b: u8, name: &str, substitute: bool, f: impl FnOnce(&mut Host<'_>)) {
    host_form(b, name, substitute, 0, f);
}

fn host_form(b: u8, name: &str, substitute: bool, form: u8, f: impl FnOnce(&mut Host<'_>)) {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mon = Mon::new(dex, name, 50, &["SPLASH"]);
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
    let species = h.state.species_id(name);
    h.seed_double_replacement(std::array::from_fn(|id| BattlerHandoff {
        health: mon.clone(),
        picture: PictureRequest {
            species,
            species_name: name.into(),
            kind: PictureKind::RealMon,
            ot_id: mon.ot_id,
            personality: mon.personality,
            form: if id == usize::from(b) { form } else { 0 },
            side: (id & 1) as u8,
        },
        substitute: substitute && id == usize::from(b),
        transformed: false,
        sprite_present: true,
        visible: true,
        healthbox_visible: true,
        hp_numbers: false,
    }));
    f(&mut h);
}

#[test]
fn original_shrink_and_substitute_tasks_match_all_native_sprite_and_task_writes() {
    let rows = rows();
    let mut checked = 0;
    for b in 0..4u8 {
        for (case, species) in ["BULBASAUR", "CHARIZARD", "PORYGON", "CASTFORM"]
            .into_iter()
            .enumerate()
        {
            for kind in 0..2 {
                host(b, species, kind == 1, |h| {
                    let function = if kind == 0 {
                        TaskFunction::RecallShrink
                    } else {
                        TaskFunction::RecallSubstitute
                    };
                    let task = h.create_task(function, 2);
                    h.state.recall = Some(Special {
                        battler: b,
                        label: "Special_SubstituteToMon",
                        pc: 0,
                        wait: None,
                        visual: 1,
                        sound_wait: 0,
                    });
                    let id = h.state.mon_sprites[usize::from(b)];
                    let before = h.sprites.image_banks[usize::from(b)].clone();
                    for row in rows
                        .iter()
                        .filter(|r| r[0] == kind && r[1] == i32::from(b) && r[2] == case as i32)
                    {
                        h.recall_visual(task, function, b, true);
                        let data = &h.tasks.pool.slots[usize::from(task)];
                        let s = h.sprites.slot(id);
                        let matrix = s.matrix.unwrap() as usize;
                        let actual = [
                            i32::from(data.active),
                            i32::from(data.data[if kind == 0 { 0 } else { 10 }]),
                            i32::from(data.data[if kind == 0 { 10 } else { 11 }]),
                            i32::from(s.x2),
                            i32::from(s.y2),
                            i32::from(s.invisible),
                            i32::from(h.sprites.matrices[matrix][3]),
                            i32::from(s.affine_double),
                            i32::from(s.affine.as_ref().unwrap().paused),
                        ];
                        assert_eq!(&actual, &row[4..13], "{row:?}");
                        assert_eq!(i32::from(s.y), row[14], "{row:?}");
                        if kind == 1 {
                            assert_eq!(h.sprites.image_banks[usize::from(b)] == before, row[13] == 0,
                                "LoadBattleMonGfxAndAnimate must replace the doll's actual image bank");
                        }
                        if kind == 1 && row[13] != 0 {
                            assert_eq!(
                                h.state.pictures[usize::from(b)]
                                    .as_ref()
                                    .unwrap()
                                    .species_name,
                                species
                            );
                            assert!(
                                h.state.behind_substitute[usize::from(b)],
                                "restoring the picture does not clear the substitute bit"
                            );
                        }
                        checked += 1;
                    }
                    assert_eq!(h.state.recall.as_ref().unwrap().visual, 0);
                });
            }
        }
    }
    assert_eq!(checked, 832);
}

#[test]
fn substitute_restores_every_castform_frame_without_an_out_of_bounds_image_request() {
    for b in 0..4u8 {
        for (form, variant) in [
            firered_data::castform::Form::Normal,
            firered_data::castform::Form::Sun,
            firered_data::castform::Form::Rain,
            firered_data::castform::Form::Hail,
        ]
        .into_iter()
        .enumerate()
        {
            host_form(b, "CASTFORM", true, form as u8, |h| {
                let task = h.create_task(TaskFunction::RecallSubstitute, 2);
                h.state.recall = Some(Special {
                    battler: b,
                    label: "Special_SubstituteToMon",
                    pc: 0,
                    wait: None,
                    visual: 1,
                    sound_wait: 0,
                });
                let original = h.sprites.image_banks[usize::from(b)].clone();
                assert_eq!(original.len(), 4);
                for _ in 0..80 {
                    if !h.tasks.pool.slots[usize::from(task)].active {
                        break;
                    }
                    h.recall_visual(task, TaskFunction::RecallSubstitute, b, true);
                    h.cb2_sprites_and_oam();
                }
                assert!(!h.tasks.pool.slots[usize::from(task)].active);
                assert_ne!(h.sprites.image_banks[usize::from(b)], original);
                let id = h.state.mon_sprites[usize::from(b)];
                let y = h.coord(b, ball::Coord::Y)
                    + if b & 1 == 0 {
                        0
                    } else {
                        (variant.front_y() - variant.elevation()) as i16
                    };
                assert_eq!(h.sprites.slot(id).y, y);
                assert_eq!(h.state.forms[usize::from(b)], form as u8);
            });
        }
    }
}

#[test]
fn original_recall_controller_waits_for_special_and_releases_only_on_ack() {
    let mut checked = 0;
    for row in rows().into_iter().filter(|r| r[0] == 2) {
        let b = row[1] as u8;
        let mode = row[4];
        host(b, "PORYGON", row[2] != 0, |h| {
            let i = usize::from(b);
            let mon = h.state.mon_sprites[i];
            let matrix = h.sprites.slot(mon).matrix.unwrap() as usize;
            h.state.exec_mask = 1 << b;
            h.state.health[i].special_active = row[3] != 0;
            if b & 1 != 0 {
                h.sprites.slot_mut(h.state.shadow_sprites[i]).callback =
                    SpriteFunction::EnemyShadow;
            }
            match mode {
                0 => h.command_return_to_ball(b),
                4 => h.command_return_to_ball_immediate(b),
                _ => {
                    let phase = match mode {
                        1 => Phase::Substitute,
                        2 => Phase::Recall,
                        _ => Phase::Release,
                    };
                    h.state.controllers[i] = Controller::ReturnToBall(phase);
                    h.step_return_to_ball(b, phase);
                }
            }
            let phase = match h.state.controllers[i] {
                Controller::ReturnToBall(Phase::Substitute) => 0,
                Controller::ReturnToBall(Phase::Recall) => 1,
                Controller::ReturnToBall(Phase::Release) => 2,
                Controller::RunCommand => 3,
                c => panic!("{c:?}"),
            };
            let launch = h
                .state
                .recall
                .as_ref()
                .map(|r| match r.label {
                    "Special_SubstituteToMon" => 2,
                    "Special_SwitchOutPlayerMon" => 3,
                    _ => 4,
                })
                .unwrap_or(0);
            let shadow = b & 1 != 0
                && h.sprites.slot(h.state.shadow_sprites[i]).callback
                    == SpriteFunction::SetInvisible;
            let actual = [
                phase,
                i32::from(h.state.health[i].special_active),
                i32::from(h.sprites.slot(h.state.healthbox_sprites[i]).invisible),
                i32::from(!h.sprites.matrix_used[matrix]),
                i32::from(shadow),
                launch,
            ];
            assert_eq!(&actual, &row[5..], "{row:?}");
            assert_eq!(h.state.exec_mask == 0, phase == 3);
            assert_eq!(h.sprites.slot(mon).in_use, phase != 3);
        });
        checked += 1;
    }
    assert_eq!(checked, 80);
}
