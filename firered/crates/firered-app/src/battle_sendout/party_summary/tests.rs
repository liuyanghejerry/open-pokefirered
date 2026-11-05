use super::{Host, Opening, SpriteFunction, TaskFunction};
use crate::{
    battle_sendout::{LiveParty, NativeFlags},
    field_tasks::{FieldTasks, Function},
    sfx::SfxBus,
};
use firered_data::{Mon, Pokedex, StatusCondition};

fn host(flags: u32, f: impl FnOnce(&mut Host<'_>)) {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mut party = vec![Mon::new(dex, "BULBASAUR", 50, &["TACKLE"]); 5];
    for (mon, hp) in party.iter_mut().zip([100, 0, 10, 40, 30]) {
        mon.hp = hp;
    }
    party[2].is_egg = true;
    party[3].status = Some(StatusCondition::Burn);
    let mut o = Opening::new(NativeFlags(flags), [0, 1, 2, 3], [0, 0, 1, 1], 0);
    let mut tasks = FieldTasks::default();
    let mut sfx = SfxBus::new(); // No audio backend/device is opened.
    f(&mut Host {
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
    });
}

fn tail(h: &mut Host<'_>) {
    h.cb2_sprites_and_oam();
    h.palette_tail();
    let mut task = h.tasks.pool.first_active();
    while task < 16 {
        if let Function::Battle(f) = h.tasks.pool.slots[usize::from(task)].function {
            h.task_callback(task, f);
        }
        task = h.tasks.pool.slots[usize::from(task)].next;
    }
    h.sprites.vblank();
    h.palettes.vblank_transfer();
}

fn hash_sprites(h: &Host<'_>) -> u32 {
    let mut hash = 2166136261u32;
    for (id, s) in h
        .sprites
        .slots
        .iter()
        .take(64)
        .enumerate()
        .filter(|(_, s)| s.in_use)
    {
        let callback = match s.callback {
            SpriteFunction::Dummy => 0,
            SpriteFunction::PartySummaryBar => 1,
            SpriteFunction::PartySummaryBarExit => 2,
            SpriteFunction::PartySummaryBallEnter => 3,
            SpriteFunction::PartySummaryBallExit => 4,
            SpriteFunction::PartySummaryBallFollow => 5,
            _ => panic!("unexpected summary sprite"),
        };
        let values = [
            id as i32,
            callback,
            i32::from(s.x),
            i32::from(s.y),
            i32::from(s.x2),
            i32::from(s.y2),
            i32::from(s.tile_num),
            i32::from(s.oam_hflip),
            i32::from(s.semi_transparent),
            i32::from(s.invisible),
            s.subsprites.len() as i32,
        ];
        for v in values.into_iter().chain(s.data.into_iter().map(i32::from)) {
            hash = (hash ^ v as u32).wrapping_mul(16777619);
        }
    }
    hash
}

#[test]
fn native_summary_matches_original_controllers_sprites_fades_and_frees() {
    let rows: Vec<Vec<i64>> = include_str!("../../../tests/fixtures/party_summary/expected.csv")
        .lines()
        .map(|s| s.split(',').map(|n| n.parse().unwrap()).collect())
        .collect();
    let mut checked = 0;
    for profile in 0..8 {
        let b = if profile < 4 {
            profile as u8
        } else if profile == 4 || profile == 7 {
            0
        } else {
            1
        };
        host(if profile >= 6 { 0x49 } else { 9 }, |h| {
            for frame in 0..160 {
                if frame == 0 {
                    h.command_draw_party_summary(b, if profile < 4 { 1 } else { 0x80 });
                } else if frame == 120 {
                    h.command_hide_party_summary(b);
                } else {
                    h.run_controller(b);
                }
                tail(h);
                let health = h.state.health[usize::from(b)];
                let task = &h.tasks.pool.slots[0];
                let function = if !task.active {
                    -1
                } else {
                    match task.function {
                        Function::Dummy => 0,
                        Function::Battle(TaskFunction::PartySummaryHide) => 1,
                        Function::Battle(TaskFunction::PartySummaryIntroFade) => 2,
                        Function::Battle(TaskFunction::PartySummaryIntroFree) => 3,
                        Function::Battle(TaskFunction::PartySummaryBattleFade) => 4,
                        _ => panic!("unexpected task"),
                    }
                };
                let actual = [
                    profile as i64,
                    frame as i64,
                    i64::from(h.state.exec_mask),
                    i64::from(health.party_summary_shown),
                    i64::from(health.party_summary_delay),
                    i64::from(health.opponent_party_summary_delay),
                    function,
                    i64::from(task.data[10]),
                    i64::from(task.data[11]),
                    i64::from(task.data[15]),
                    i64::from(h.state.backgrounds.bldcnt),
                    i64::from(h.state.backgrounds.bldalpha),
                    h.state.sheet_tags.iter().flatten().count() as i64,
                    h.state
                        .palette_tags
                        .iter()
                        .filter(|&&tag| tag != 0xffff)
                        .count() as i64,
                    h.sfx.recent().iter().map(|s| i64::from(s.id)).sum(),
                    h.sfx.recent().iter().map(|s| i64::from(s.pan)).sum(),
                    i64::from(hash_sprites(h)),
                ];
                assert_eq!(
                    actual.as_slice(),
                    rows[checked],
                    "profile={profile}, frame={frame}"
                );
                checked += 1;
            }
            assert!(h.tasks.pool.slots.iter().all(|t| !t.active));
            assert!(h.sprites.slots.iter().all(|s| !s.in_use));
            assert!(h.state.sheet_tags.iter().all(Option::is_none));
            assert!(h.state.palette_tags.iter().all(|&tag| tag == 0xffff));
        });
    }
    assert_eq!(checked, 1280);
}

#[test]
fn repeated_opponent_summaries_release_tags_without_consuming_unrelated_slots() {
    host(9, |h| {
        let unrelated = h.create_task(TaskFunction::StartPlayerSendout, 2);
        h.tasks.pool.slots[usize::from(unrelated)].function = Function::Dummy;
        let sprite = h.sprites.create(super::Slot::new(8, 8, 80, 80, 7));
        for b in [1, 3, 1, 3] {
            h.command_draw_party_summary(b, 1);
            for _ in 0..95 {
                h.run_controller(b);
                tail(h);
            }
            assert_eq!(h.state.exec_mask, 0);
            h.command_hide_party_summary(b);
            for _ in 0..21 {
                tail(h);
            }
            assert!(h.state.sheet_tags.iter().all(Option::is_none));
            assert!(h.state.palette_tags.iter().all(|&tag| tag == 0xffff));
            assert_eq!(h.tasks.total_active_count(), 1);
            assert!(h.tasks.pool.slots[usize::from(unrelated)].active);
            assert!(h.sprites.slot(sprite).in_use);
            assert_eq!(h.sprites.slots.iter().filter(|s| s.in_use).count(), 1);
        }
    });
}
