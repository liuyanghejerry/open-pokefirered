use super::*;
use crate::{
    battle_sendout::{assets, LiveParty, NativeFlags, Opening},
    field_tasks::FieldTasks,
    sfx::SfxBus,
};
use firered_data::{Mon, Pokedex};

#[test]
fn startup_resources_match_original_callbacks_including_real_dma_wait_and_tile_order() {
    let rows: Vec<Vec<i32>> =
        include_str!("../../tests/fixtures/battle_initialization/expected.csv")
            .lines()
            .filter_map(|s| s.strip_prefix("I,"))
            .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
            .collect();
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let party: Vec<_> = [
        "BULBASAUR",
        "SQUIRTLE",
        "CHARMANDER",
        "PIKACHU",
        "STARMIE",
        "MAGIKARP",
    ]
    .into_iter()
    .map(|s| Mon::new(dex, s, 30, &["TACKLE"]))
    .collect();
    for profile in 0..2 {
        let mut o = Opening::new(NativeFlags(9), [0, 1, 2, 3], [2, 1, 4, 3], 0);
        let mut tasks = FieldTasks::default();
        let mut sfx = SfxBus::new();
        let mut init = Initialization::default();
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
        h.initialize_double_video(9, 0);
        let mut done = false;
        for row in rows.iter().filter(|r| r[0] == profile) {
            let frame = row[1];
            if frame >= if profile == 0 { 0 } else { 3 } {
                h.state.backgrounds.vblank_registers();
                h.sprites.vblank();
                h.palettes.vblank_transfer();
                h.state.backgrounds.global_dma_tail();
            }
            // A selected-bank sentinel must remain unadvanced in this CB2.
            h.palettes.selected = 1;
            h.palettes.transfer_pending = 0;
            done = h.initialization_frame(&mut init);
            assert_eq!(h.palettes.transfer_pending, 0);
            let (mut health, mut coords, mut paint, mut tiles) = (0, 0, 0, 0);
            for b in 0..4 {
                if let Some((start, _)) = h.state.healthbox_tiles[b] {
                    tiles += 64;
                    let name = if b & 1 == 0 {
                        "interface/healthbox_doubles_player"
                    } else {
                        "interface/healthbox_doubles_opponent"
                    };
                    let base = usize::from(start) * 32;
                    if h.sprites.obj_vram[base..base + 0x800] != assets::art(name)[..0x800] {
                        paint |= 1 << b;
                    }
                }
                if h.state.healthbar_tiles[b].is_some() {
                    tiles += if b & 1 == 0 { 8 } else { 9 };
                }
                let id = h.state.healthbox_sprites[b];
                if id < 64 && h.sprites.slot(id).in_use {
                    health |= 1 << b;
                    let s = h.sprites.slot(id);
                    if (s.x, s.y) != (240, 160) {
                        coords |= 1 << b;
                    }
                    assert!(s.invisible);
                }
            }
            let palettes = (h.state.palette_tags.contains(&55039) as i32)
                | ((h.state.palette_tags.contains(&55044) as i32) << 1);
            let shadows = h
                .state
                .shadow_sprites
                .iter()
                .filter(|&&id| id < 64 && h.sprites.slot(id).in_use)
                .count() as i32;
            let controllers = h
                .state
                .controllers
                .iter()
                .enumerate()
                .fold(0, |mask, (b, c)| {
                    mask | if *c == Controller::Initialize {
                        1 << b
                    } else {
                        0
                    }
                });
            let shown = h
                .state
                .backgrounds
                .planes
                .iter()
                .enumerate()
                .fold(0, |mask, (b, p)| mask | if p.enabled { 1 << b } else { 0 });
            let mut actual = vec![
                i32::from(init.state),
                i32::from(init.sprites),
                i32::from(init.battler),
                i32::from(done),
                palettes,
                tiles,
                health,
                coords,
                paint,
                shadows,
                controllers,
                shown,
            ];
            let mut expected = row[2..14].to_vec();
            // The C harness also records RunTasks/AnimateSprites/OAM service
            // order; the separate live gate test exercises that dependency.
            for b in 0..4 {
                actual.push(h.state.healthbox_tiles[b].map_or(-1, |(tile, _)| i32::from(tile)));
                actual.push(h.state.healthbar_tiles[b].map_or(-1, i32::from));
            }
            expected.extend_from_slice(&row[17..]);
            assert_eq!(actual, expected, "profile {profile}, frame {frame}");
        }
        assert!(done);
    }
}

#[test]
fn loading_cb2_runs_the_live_task_gate_before_trainer_sprite_callbacks() {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mon = Mon::new(dex, "BULBASAUR", 5, &["TACKLE"]);
    let mut o = Opening::new(NativeFlags(9), [0, 1, 2, 3], [0; 4], 0);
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
    h.initialize_double_video(9, 0);
    h.command_draw_trainer(0, None);
    h.command_intro_slide(9);
    let id = h.tasks.pool.first_active();
    h.tasks.pool.slots[usize::from(id)].data[0] = 2;
    h.state.backgrounds.scanline.as_mut().unwrap().win0v = 0x3170;
    h.initialization_frame(&mut Initialization::default());
    assert!(!h.state.intro_slide_active);
    assert_eq!(h.sprites.slot(h.state.mon_sprites[0]).x2, 238);
}

#[test]
fn mon_data_controllers_reply_from_physical_party_slots_and_retain_each_response() {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mut party: Vec<_> = (0..6)
        .map(|i| {
            let mut m = Mon::new(dex, "BULBASAUR", 10 + i, &["TACKLE", "GROWL"]);
            m.hp = 20 + u16::from(i);
            m.moves[0].1 = 10 + i;
            m.personality = 100 + u32::from(i);
            m
        })
        .collect();
    let mut o = Opening::new(NativeFlags(9), [0, 1, 2, 3], [2, 1, 4, 3], 0);
    let mut tasks = FieldTasks::default();
    let mut sfx = SfxBus::new();
    {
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
        for (b, slot) in [2, 1, 4, 3].into_iter().enumerate() {
            h.command_get_mon_data(b as u8);
            assert_eq!(h.state.exec_mask, 1 << b);
            assert!(h.state.mon_data[b].is_none());
            h.run_controller(b as u8);
            assert_eq!(h.state.exec_mask, 0);
            assert_eq!(h.state.controllers[b], Controller::RunCommand);
            let reply = h.state.mon_data[b].as_ref().unwrap();
            assert_eq!(
                (reply.level, reply.hp, reply.personality),
                (party[slot].level, party[slot].hp, party[slot].personality)
            );
            assert_eq!(reply.moves, party[slot].moves);
        }
    }
    party[2].hp = 1;
    party[2].moves[0].1 = 1;
    let reply = o.state.mon_data[0].as_ref().unwrap();
    assert_eq!(reply.hp, 22);
    assert_eq!(reply.moves[0].1, 12);
}
