use super::*;
use firered_data::{EncounterRng, Mon, Pokedex};

fn task_pass(h: &mut Host<'_>, rng: &mut EncounterRng) {
    let mut id = h.tasks.pool.first_active();
    while id < 16 {
        let index = usize::from(id);
        if h.tasks.pool.slots[index].active {
            if let Function::Battle(f) = h.tasks.pool.slots[index].function {
                if f == TaskFunction::SafariReactionScript {
                    h.safari_reaction_script(id, &mut || rng.next(65536) as u16);
                } else {
                    h.task_callback(id, f);
                }
            }
        }
        id = h.tasks.pool.slots[index].next;
    }
}

fn vblank(h: &mut Host<'_>) {
    h.state.backgrounds.vblank_registers();
    h.sprites.vblank();
    h.palettes.vblank_transfer();
    if let Some([cnt, y]) = h.palettes.take_blend_register_write() {
        h.state.backgrounds.bldcnt = cnt;
        h.state.backgrounds.bldy = y;
    }
    h.state.backgrounds.global_dma_tail();
}

#[test]
fn both_ghost_general_scripts_use_real_resources_rng_and_release_their_children() {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let player = Mon::new(dex, "CHARMANDER", 20, &["SCRATCH"]);
    let mut enemy = Mon::new(dex, "GASTLY", 5, &["LICK"]);
    enemy.nickname = "GHOST".into();
    for animation in [GeneralAnimation::MonScared, GeneralAnimation::GhostGetOut] {
        let mut opening = Opening::new(NativeFlags(0x8000), [0, 1, 2, 3], [0; 4], 0);
        let mut tasks = FieldTasks::default();
        let mut sfx = SfxBus::new();
        let mut h = Host {
            state: &mut opening.state,
            sprites: &mut opening.sprites,
            palettes: &mut opening.palettes,
            tasks: &mut tasks,
            sfx: &mut sfx,
            mons: LiveParty {
                player: vec![&player],
                enemy: vec![&enemy],
            },
            growth: &growth,
            dex_seen: &[],
            dex_caught: &[],
        };
        let battlers: Vec<_> = (0..2)
            .map(|b| BattlerHandoff {
                health: h.mon(h.party_mon(b)).clone(),
                picture: h.request_picture(b),
                substitute: false,
                transformed: false,
                sprite_present: true,
                visible: true,
                healthbox_visible: true,
                hp_numbers: false,
            })
            .collect();
        h.seed_replacement(&battlers);
        h.cb2_sprites_and_oam();
        vblank(&mut h);
        let matrices = h.sprites.matrix_used;
        let slots = h.sprites.slots.iter().filter(|s| s.in_use).count();
        let obj_palettes = h.palettes.unfaded[256..288].to_vec();
        let key = firered_data::BattleTerrain::from_id(h.state.terrain).asset_name();
        let terrain_tiles = assets::art(&format!("terrain/{key}/tiles"));
        let terrain_map = assets::art(&format!("terrain/{key}/map"));
        let mut rng = EncounterRng::from_native_state(0x12345678);
        let actor = u8::from(animation == GeneralAnimation::GhostGetOut);
        h.command_general_animation(actor, animation);
        let (mut droplets, mut distorted, mut face, mut wave, mut finished) =
            (false, false, false, false, false);
        for _ in 0..1600 {
            vblank(&mut h);
            h.sfx.begin_frame();
            h.run_controllers();
            h.cb2_sprites_and_oam();
            h.palette_tail();
            task_pass(&mut h, &mut rng);
            h.sfx.finish_frame();
            let sweat: Vec<_> = h
                .sprites
                .slots
                .iter()
                .filter(|s| s.in_use && s.callback == SpriteFunction::SprayWaterDroplet)
                .collect();
            if sweat.len() == 2 {
                droplets = true;
                assert_eq!(sweat[0].oam_hflip, sweat[0].data[2] != 0);
                assert_eq!(sweat[1].oam_hflip, sweat[1].data[2] != 0);
            }
            let player = h.sprites.slot(h.state.mon_sprites[0]);
            distorted |=
                h.sprites.matrices[usize::from(player.matrix.unwrap())] != [256, 0, 0, 256];
            face |= h.state.backgrounds.planes[1].gpu.char_base == 1;
            wave |= h
                .state
                .backgrounds
                .scanline
                .as_ref()
                .is_some_and(|s| s.plane == 0 && s.live.is_some());
            if h.state.exec_mask == 0 {
                finished = true;
                break;
            }
        }
        assert!(finished && droplets && distorted, "{animation:?}");
        assert_eq!(face, animation == GeneralAnimation::GhostGetOut);
        assert_eq!(wave, face);
        assert_eq!(
            rng.calls(),
            4,
            "the two droplets use the live RNG, twice each"
        );
        assert_eq!(h.sprites.matrix_used, matrices);
        assert_eq!(h.sprites.slots.iter().filter(|s| s.in_use).count(), slots);
        assert!(!h.tasks.pool.slots.iter().any(|t| t.active));
        assert!(h.sheet(fear::SWEAT).is_none());
        assert_eq!(&h.palettes.faded[256..288], obj_palettes);
        assert!(
            h.state.backgrounds.vram[0x8000..0x8000 + terrain_tiles.len()] == *terrain_tiles,
            "restored original terrain tiles"
        );
        assert!(
            h.state.backgrounds.vram[0xd000..0xd000 + terrain_map.len()] == *terrain_map,
            "restored original terrain map"
        );
        if animation == GeneralAnimation::GhostGetOut {
            let ghost = include_bytes!("../../../../assets/battle_anim_native/ghost.4bpp");
            // LoadDefaultBg overwrites its decompressed tile extent only;
            // unused trailing ghost tiles remain in physical VRAM.
            if terrain_tiles.len() < ghost.len() {
                assert!(
                    h.state.backgrounds.vram[0x8000 + terrain_tiles.len()..0x8000 + ghost.len()]
                        == ghost[terrain_tiles.len()..]
                );
            }
        }
        assert_eq!(h.state.backgrounds.blend_registers()[..2], [0, 0]);
        assert!(!h.palettes.active());
        for b in 0..2 {
            let s = h.sprites.slot(h.state.mon_sprites[b]);
            assert_eq!(
                (s.x2, s.y2, s.affine_double, s.semi_transparent, s.invisible),
                (0, 0, false, false, false)
            );
        }
    }
}

fn callback_host(run: impl FnOnce(&mut Host<'_>)) {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let player = Mon::new(dex, "CHARMANDER", 20, &["SCRATCH"]);
    let enemy = Mon::new(dex, "GASTLY", 5, &["LICK"]);
    let mut opening = Opening::new(NativeFlags(0x8000), [0, 1, 2, 3], [0; 4], 0);
    let mut tasks = FieldTasks::default();
    let mut sfx = SfxBus::new();
    let mut h = Host {
        state: &mut opening.state,
        sprites: &mut opening.sprites,
        palettes: &mut opening.palettes,
        tasks: &mut tasks,
        sfx: &mut sfx,
        mons: LiveParty {
            player: vec![&player],
            enemy: vec![&enemy],
        },
        growth: &growth,
        dex_seen: &[],
        dex_caught: &[],
    };
    for b in 0..2 {
        let mut s = sprites::Slot::new(
            64,
            64,
            if b == 0 { 72 } else { 176 },
            if b == 0 { 80 } else { 40 },
            30 + b * 10,
        );
        s.palette = b;
        s.priority = 2;
        assert_eq!(h.sprites.create(s), b);
        h.state.mon_sprites[usize::from(b)] = b;
    }
    h.start_general("General_GhostGetOut", 1, 0);
    let script = h.tasks.pool.first_active();
    h.tasks.pool.destroy(script);
    h.state.animation_battlers[1] = 0;
    run(&mut h);
}

fn rows(kind: char) -> Vec<Vec<i64>> {
    include_str!("../../tests/fixtures/ghost_animation/expected.txt")
        .lines()
        .filter(|line| line.starts_with(kind))
        .map(|line| {
            line.split(',')
                .skip(1)
                .map(|s| s.parse().unwrap())
                .collect()
        })
        .collect()
}
fn rows_hash(rows: &[i16; 160]) -> i64 {
    i64::from(rows.iter().fold(2166136261u32, |h, &v| {
        (h ^ u32::from(v as u16)).wrapping_mul(16777619)
    }))
}

#[test]
fn ghost_get_out_matches_224_original_callback_and_wave_buffer_rows() {
    callback_host(|h| {
        for i in 0..512 {
            h.palettes.unfaded[i] = ((i * 17) & 0x7fff) as u16;
            h.palettes.faded[i] = h.palettes.unfaded[i];
        }
        h.state.backgrounds.planes[0].scroll = [-144, -8];
        let mut reaction = h.state.reaction.take().unwrap();
        h.begin_ghost_get_out(&mut reaction, 2);
        h.state.reaction = Some(reaction);
        let expected = rows('G');
        assert_eq!(expected.len(), 224);
        for row in expected {
            let frame = row[0];
            if frame != 0 {
                h.state.backgrounds.vblank_registers();
                if h.tasks.pool.slots[1].active {
                    h.ghost_wave_task(1);
                }
                let Function::Battle(TaskFunction::GhostGetOut(phase)) =
                    h.tasks.pool.slots[0].function
                else {
                    panic!("ghost callback")
                };
                h.ghost_get_out(0, phase);
            }
            let t = &h.tasks.pool.slots[0];
            let s = h.sprites.slot(1);
            let bg = &h.state.backgrounds;
            let mut got = vec![frame, i64::from(t.active)];
            got.extend(t.data.map(i64::from));
            got.extend([
                i64::from(bg.planes[0].gpu.priority),
                i64::from(bg.planes[1].gpu.priority),
                i64::from(bg.planes[1].gpu.char_base),
                i64::from(bg.planes[1].gpu.screen_size),
                i64::from(bg.bldcnt),
                i64::from(bg.bldalpha),
                i64::from(bg.dispcnt & 0x200 != 0),
                i64::from(s.priority),
                i64::from(s.semi_transparent),
                i64::from(h.palettes.faded[272]),
                i64::from(h.palettes.faded[128]),
                bg.scanline.as_ref().map_or(0, |s| i64::from(s.state)),
                bg.scanline.as_ref().map_or(0, |s| s.source as i64),
                i64::from(h.tasks.pool.slots[1].active),
            ]);
            got.extend(
                h.tasks.pool.slots[1].data[..8]
                    .iter()
                    .copied()
                    .map(i64::from),
            );
            for b in 0..2 {
                got.push(rows_hash(
                    bg.scanline.as_ref().map_or(&[0; 160], |s| &s.buffers[b]),
                ));
            }
            assert_eq!(got, row, "original GetOut frame {frame}");
        }
        assert_eq!(h.state.reaction.as_ref().unwrap().visual, 0);
    });
}

#[test]
fn shake_and_sweat_match_original_task_words_callbacks_and_rng() {
    use firered_data::move_anims::MoveAnimsDb;
    let stream = MoveAnimsDb::shared().label("General_MonScared").unwrap();
    for amplitude in [2, 4] {
        callback_host(|h| {
            let cmd = stream
                .iter()
                .find(|c| {
                    c.args().first().and_then(|a| a.sym()) == Some("AnimTask_ShakeMon2")
                        && c.arg(3) == amplitude
                })
                .unwrap();
            let mut r = h.state.reaction.take().unwrap();
            h.fear_visual(&mut r, "AnimTask_ShakeMon2", cmd);
            h.state.reaction = Some(r);
            for row in rows('S')
                .into_iter()
                .filter(|r| r[0] == i64::from(amplitude))
            {
                if row[1] != 0 {
                    h.fear_task(0, TaskFunction::ShakeMon);
                }
                let task = &h.tasks.pool.slots[0];
                let s = h.sprites.slot(0);
                let mut got = vec![
                    i64::from(amplitude),
                    row[1],
                    i64::from(task.active),
                    i64::from(s.x2),
                    i64::from(s.y2),
                ];
                got.extend(task.data[..6].iter().copied().map(i64::from));
                assert_eq!(got, row);
            }
            assert_eq!(h.state.reaction.as_ref().unwrap().visual, 0);
        });
    }
    for seed in 0..8 {
        for side in 0..2 {
            callback_host(|h| {
                let cmd = stream
                    .iter()
                    .find(|c| {
                        c.args().first().and_then(|a| a.sym())
                            == Some("gSprayWaterDropletSpriteTemplate")
                            && c.arg(3) == side
                    })
                    .unwrap();
                h.safari_general_load(fear::SWEAT);
                let mut r = h.state.reaction.take().unwrap();
                let mut rng = EncounterRng::from_native_state(seed);
                h.fear_sprite(&mut r, cmd, &mut || rng.next(65536) as u16);
                h.state.reaction = Some(r);
                for row in rows('D')
                    .into_iter()
                    .filter(|r| r[0] == i64::from(seed) && r[1] == i64::from(side))
                {
                    if row[2] != 0 {
                        h.sprite_callback(2);
                        if h.sprites.slot(2).in_use {
                            h.sprites.animate_one(2);
                        }
                    }
                    let s = h.sprites.slot(2);
                    let mut got = vec![
                        i64::from(seed),
                        i64::from(side),
                        row[2],
                        i64::from(s.in_use),
                        i64::from(rng.state()),
                        rng.calls() as i64,
                        i64::from(s.x),
                        i64::from(s.y),
                        i64::from(s.x2),
                        i64::from(s.y2),
                        if s.oam_hflip { 8 } else { 0 },
                    ];
                    got.extend(s.data[..4].iter().copied().map(i64::from));
                    assert_eq!(got, row);
                }
                assert_eq!(h.state.reaction.as_ref().unwrap().visual, 0);
            });
        }
    }
}
