use super::*;
use firered_data::{Mon, Pokedex};

fn with_host(actor: u8, present: bool, test: impl FnOnce(&mut Host<'_>)) {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mut player = Mon::new(dex, "EEVEE", 30, &["TACKLE"]);
    let mut enemy = Mon::new(dex, "RATTATA", 30, &["TACKLE"]);
    if !present {
        if actor == 0 {
            player.hp = 0;
        } else {
            enemy.hp = 0;
        }
    }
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
            sprite_present: b != actor || present,
            visible: b != actor || present,
            healthbox_visible: b != actor || present,
            hp_numbers: false,
        })
        .collect();
    h.seed_replacement(&battlers);
    test(&mut h);
}
fn tasks(h: &mut Host<'_>) {
    let mut id = h.tasks.pool.first_active();
    while id < 16 {
        let i = usize::from(id);
        if h.tasks.pool.slots[i].active {
            if let Function::Battle(f) = h.tasks.pool.slots[i].function {
                h.task_callback(id, f);
            }
        }
        id = h.tasks.pool.slots[i].next;
    }
}
fn vblank(h: &mut Host<'_>) {
    h.state.backgrounds.vblank_registers();
    h.sprites.vblank();
    h.palettes.vblank_transfer();
    h.state.backgrounds.global_dma_tail();
}

#[test]
fn smoke_ball_general_uses_both_mon_backgrounds_and_releases_every_cloud() {
    for actor in 0..2 {
        for present in [false, true] {
            with_host(actor, present, |h| {
                h.cb2_sprites_and_oam();
                vblank(h);
                let matrices = h.sprites.matrix_used;
                let slots = h.sprites.slots.iter().filter(|s| s.in_use).count();
                let mon = h.state.mon_sprites[usize::from(actor)];
                h.command_general_animation(actor, GeneralAnimation::SmokeBallEscape);
                let (mut clouds, mut fade, mut bg, mut done) = (false, false, false, false);
                let mut published_picture = false;
                for _ in 0..500 {
                    vblank(h);
                    h.sfx.begin_frame();
                    h.run_controllers();
                    assert_eq!(h.state.active, 1, "controller loop ends on opponent");
                    assert_eq!(
                        h.state.animation_battlers, [actor; 2],
                        "animation keeps its own battlers"
                    );
                    h.cb2_sprites_and_oam();
                    h.palette_tail();
                    tasks(h);
                    h.sfx.finish_frame();
                    clouds |= h
                        .sprites
                        .slots
                        .iter()
                        .any(|s| s.in_use && s.callback == SpriteFunction::SmokeCloud);
                    fade |= h.state.backgrounds.bldalpha == 0x0808;
                    if h.state.reaction.as_ref().unwrap().monbg_task.is_some() {
                        bg = true;
                        let plane = usize::from(actor == 0);
                        let picture = h.sprites.slot(mon);
                        let bank = picture.image_bank.unwrap() as usize;
                        let tile_start = 0x4000 + plane * 0x2000;
                        // The queued DMA still borrows the correct half of the
                        // shared animation tile buffer when VBlank publishes it.
                        if h.state.backgrounds.vram[tile_start..tile_start + 0x800]
                            == h.sprites.image_banks[bank][0][..0x800]
                        {
                            published_picture = true;
                            let [x, y] = h.state.backgrounds.planes[plane].live_scroll;
                            for yy in 0..64 {
                                for xx in 0..64 {
                                    let raw = h.sprites.image_banks[bank][0]
                                        [(yy / 8 * 8 + xx / 8) * 32 + (yy % 8) * 4 + xx % 8 / 2];
                                    let q = (raw >> ((xx & 1) * 4)) & 15;
                                    let sx = (xx as i16 - x).rem_euclid(512) as usize;
                                    let sy = (yy as i16 - y).rem_euclid(256) as usize;
                                    assert_eq!(
                                        h.state.backgrounds.pixel(plane, sx, sy),
                                        (q != 0).then_some((2, (8 + plane) * 16 + usize::from(q)))
                                    );
                                }
                            }
                        }
                    }
                    if h.state.exec_mask == 0 {
                        done = true;
                        break;
                    }
                }
                assert!(
                    done && clouds && fade,
                    "actor {actor} present {present}: {:?}",
                    h.state.reaction
                );
                assert_eq!(bg, present);
                assert_eq!(
                    published_picture, present,
                    "actual queued BG picture reached VRAM"
                );
                assert_eq!(h.sprites.matrix_used, matrices);
                assert_eq!(h.sprites.slots.iter().filter(|s| s.in_use).count(), slots);
                assert!(!h.tasks.pool.slots.iter().any(|t| t.active));
                assert!(h.sheet(smoke_escape::PINK_CLOUD).is_none());
                assert_eq!(
                    [h.state.backgrounds.bldcnt, h.state.backgrounds.bldalpha],
                    [0, 0]
                );
                if present {
                    assert!(h.sprites.slot(mon).invisible);
                }
                let r = h.state.reaction.as_ref().unwrap();
                assert!(!r.active && !r.loaded && r.visual == 0 && r.monbg_task.is_none());
            });
        }
    }
}

#[test]
fn smoke_cloud_timer_and_fade_match_original_c_callbacks() {
    let rows: Vec<Vec<i16>> = include_str!("../../tests/fixtures/escape_ending/animation.csv")
        .lines()
        .map(|l| l.split(',').map(|s| s.parse().unwrap()).collect())
        .collect();
    let db = firered_data::move_anims::MoveAnimsDb::shared();
    let clouds: Vec<_> = db
        .label("General_SmokeballEscape")
        .unwrap()
        .iter()
        .filter(|c| c.op() == "createsprite")
        .collect();
    assert_eq!(clouds.len(), 10);
    for side in 0..2 {
        for cloud in 0..10 {
            with_host(side as u8, true, |h| {
                h.state.active = side as u8;
                h.state.target = side as u8;
                h.start_general("General_SmokeballEscape", side as u8, 0);
                let mut r = h.state.reaction.take().unwrap();
                h.safari_general_load(smoke_escape::PINK_CLOUD);
                h.smoke_cloud(&mut r, clouds[cloud]);
                let id = h
                    .sprites
                    .slots
                    .iter()
                    .position(|s| s.in_use && s.callback == SpriteFunction::SmokeCloud)
                    .unwrap() as u8;
                h.state.reaction = Some(r);
                let mut before = None;
                for row in rows
                    .iter()
                    .filter(|r| r[0] == 0 && r[1] == side && r[2] == cloud as i16)
                {
                    if row[3] != 0 {
                        h.smoke_cloud_step(id);
                        h.sprites.animate_one(id);
                    }
                    let s = h.sprites.slot(id);
                    let origin = [
                        h.coord(side as u8, ball::Coord::X2),
                        h.coord(side as u8, ball::Coord::YPictureOffset),
                    ];
                    let expected_origin = if side == 0 { [48, 80] } else { [176, 40] };
                    let position = if s.in_use {
                        [
                            s.x - origin[0] + expected_origin[0],
                            s.y - origin[1] + expected_origin[1],
                        ]
                    } else {
                        [s.x, s.y]
                    };
                    assert_eq!(
                        [position[0], position[1], s.data[0], i16::from(s.in_use)],
                        row[4..8],
                        "{row:?}"
                    );
                    if s.in_use {
                        // Original BeginAnim sees imageValue -1 and leaves
                        // animBeginning TRUE; it never enters ContinueAnim.
                        assert!(s.image.native_beginning() && !s.image.ended());
                        assert_eq!((s.image.cmd_index(), s.image.native_delay()), (0, 0));
                        assert_eq!(s.tile_num, s.sheet_start);
                        before = Some(s.matrix.unwrap());
                        assert_eq!(s.affine.as_ref().unwrap().anim_num as i16, row[8]);
                    } else {
                        assert!(!h.sprites.matrix_used[usize::from(before.unwrap())]);
                    }
                    assert_eq!(
                        i16::from(h.state.reaction.as_ref().unwrap().visual),
                        row[10]
                    );
                }
            });
        }
        with_host(side as u8, true, |h| {
            h.start_general("General_SmokeballEscape", side as u8, 0);
            let mut r = h.state.reaction.take().unwrap();
            h.begin_attacker_fade(&mut r, 2, 2);
            let task = h
                .tasks
                .pool
                .slots
                .iter()
                .position(|t| {
                    t.active && t.function == Function::Battle(TaskFunction::AttackerFade)
                })
                .unwrap() as u8;
            h.state.reaction = Some(r);
            for row in rows.iter().filter(|r| r[0] == 1 && r[1] == side) {
                if row[2] != 0 {
                    h.attacker_fade(task);
                }
                let t = &h.tasks.pool.slots[usize::from(task)];
                assert_eq!(
                    [
                        h.state.backgrounds.bldalpha as i16,
                        h.state.backgrounds.bldcnt as i16,
                        i16::from(t.active)
                    ],
                    row[3..6]
                );
                if t.active {
                    assert_eq!(t.data[..3], row[6..9]);
                }
                assert_eq!(
                    i16::from(h.sprites.slot(h.state.mon_sprites[side as usize]).invisible),
                    row[9]
                );
            }
        });
    }
}
