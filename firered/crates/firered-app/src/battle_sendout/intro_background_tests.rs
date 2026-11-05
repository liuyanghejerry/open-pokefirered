use super::*;
use crate::{
    battle_sendout::{LiveParty, NativeFlags, Opening},
    field_tasks::FieldTasks,
    sfx::SfxBus,
};
use firered_data::{Mon, Pokedex};

fn state_hash(h: &Host<'_>) -> u32 {
    let bg = &h.state.backgrounds;
    let scan = bg.scanline.as_ref().unwrap();
    let task = &h.tasks.pool.slots[0];
    let mut hash = 2166136261u32;
    let mut mix = |value: u32| hash = (hash ^ value).wrapping_mul(16777619);
    for word in &task.data[..7] {
        mix(u32::from(*word as u16));
    }
    mix(u32::from(task.active));
    mix(u32::from(h.state.intro_slide_active));
    for plane in &bg.planes[..2] {
        for value in plane.scroll {
            mix(u32::from(value as u16));
        }
    }
    mix(u32::from(scan.win0v));
    for plane in &bg.planes[..2] {
        let gpu = plane.gpu;
        mix(u32::from(gpu.priority)
            | (u32::from(gpu.char_base) << 2)
            | (u32::from(gpu.map_base) << 8)
            | (u32::from(gpu.screen_size) << 14));
    }
    for value in [bg.bldcnt, bg.bldalpha, bg.bldy, bg.winin, bg.winout] {
        mix(u32::from(value));
    }
    for plane in &bg.planes[..2] {
        mix(u32::from(plane.char_base));
    }
    mix(scan.source as u32);
    mix(u32::from(scan.state));
    for rows in &scan.buffers {
        for value in rows {
            mix(u32::from(*value as u16));
        }
    }
    for y in 0..160 {
        mix(scan.live.as_ref().map_or(0, |r| u32::from(r[y] as u16)));
    }
    for value in &bg.vram[0xe000..0xe800] {
        mix(u32::from(*value));
    }
    hash
}

#[test]
fn all_ten_intro_terrains_match_original_tasks_and_vblank_for_1600_frames() {
    let rows: Vec<Vec<u32>> = include_str!("../../tests/fixtures/intro_background/expected.csv")
        .lines()
        .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mons = [
        Mon::new(dex, "BULBASAUR", 5, &["TACKLE"]),
        Mon::new(dex, "SQUIRTLE", 5, &["TACKLE"]),
    ];
    for terrain in 0..10 {
        let mut opening = Opening::new(NativeFlags(9), [0, 1, 2, 3], [0, 0, 1, 1], 0);
        opening.state.terrain = terrain;
        let mut tasks = FieldTasks::default();
        let mut sfx = SfxBus::new();
        let mut h = Host {
            state: &mut opening.state,
            sprites: &mut opening.sprites,
            palettes: &mut opening.palettes,
            tasks: &mut tasks,
            sfx: &mut sfx,
            mons: LiveParty {
                player: mons.iter().collect(),
                enemy: mons.iter().collect(),
            },
            growth: &growth,
            dex_seen: &[],
            dex_caught: &[],
        };
        h.seed_double_intro();
        h.prepare_intro_background(terrain, 0);
        // A known VRAM service precondition makes the exact clear boundary
        // observable independently of the nine different image sheets.
        h.state.backgrounds.vram[0xe000..0xe800].fill(0xa5);
        h.command_intro_slide(terrain);
        for frame in 0..160 {
            let old = h.state.backgrounds.scanline.as_ref().unwrap().live;
            if h.tasks.pool.slots[0].active {
                h.task_callback(0, TaskFunction::IntroSlide);
            }
            assert_eq!(
                h.state.backgrounds.scanline.as_ref().unwrap().live,
                old,
                "RunTasks must not publish HBlank rows"
            );
            h.state.backgrounds.vblank_registers();
            let row = &rows[usize::from(terrain) * 160 + frame];
            assert_eq!(row[..2], [u32::from(terrain), frame as u32]);
            assert_eq!(
                state_hash(&h),
                row[2],
                "terrain {terrain}, frame {frame}, task {:?}",
                h.tasks.pool.slots[0].data
            );
            assert_eq!(
                h.state.backgrounds.window_registers[1],
                h.state.backgrounds.scanline.as_ref().unwrap().win0v
            );
        }
        assert!(h.tasks.pool.slots.iter().all(|t| !t.active));
        assert!(!h.state.intro_slide_active);
    }
    assert_eq!(rows.len(), 1600);
}
