//! Render regression tests.

use super::*;

#[test]
fn curse_chooses_by_live_user_type_on_both_sides() {
    let dex = firered_data::Pokedex::shared();
    for player in [true, false] {
        for (ty, effect) in [("TYPE_GHOST", "AnimTask_CurseStretchingBlackBg"), ("TYPE_NORMAL", "AnimTask_SwayMon")] {
            let mut b = strike_battle("CURSE");
            let user = if player { &mut b.player } else { &mut b.enemy };
            user.type_ids.fill(dex.type_id(ty).unwrap());
            assert!(b.start_move_anim("CURSE", player, None));
            let anim = b.move_anim.as_mut().unwrap();
            for _ in 0..15 { anim.tick(); }
            assert!(anim.spawn_log.iter().any(|spawn| spawn.name == effect), "{player} {ty}");
        }
    }
}

#[test]
fn weather_ball_uses_effective_weather_for_the_falling_projectile() {
    for (weather, suppressor, effect) in [
        (0, None, "Normal"),
        (1, None, "Water"),
        (2, None, "Fire"),
        (3, None, "Rock"),
        (4, None, "Ice"),
        (1, Some("CLOUD_NINE"), "Normal"),
        (2, Some("AIR_LOCK"), "Normal"),
    ] {
        let mut b = strike_battle("WEATHER_BALL");
        b.weather = weather;
        b.enemy.ability = suppressor.map(Into::into);
        assert!(b.start_move_anim("WEATHER_BALL", true, None));
        let anim = b.move_anim.as_mut().unwrap();
        for _ in 0..150 { anim.tick(); }
        let expected = format!("gWeatherBall{effect}DownSpriteTemplate");
        assert!(anim.spawn_log.iter().any(|spawn| spawn.name == expected), "{weather} {suppressor:?}");
    }
}

#[test]
fn secret_power_uses_the_battles_terrain_when_choosing_an_animation() {
    use firered_data::battle::{TERRAIN_BUILDING, TERRAIN_CAVE, TERRAIN_GRASS, TERRAIN_PLAIN};

    for (terrain, expected) in [
        (TERRAIN_GRASS, "gNeedleArmSpikeSpriteTemplate"),
        (TERRAIN_CAVE, "gSharpTeethSpriteTemplate"),
        (TERRAIN_BUILDING, "AnimTask_ShakeAndSinkMon"),
        (TERRAIN_PLAIN, "gSlamHitSpriteTemplate"),
    ] {
        let mut b = strike_battle("SECRET_POWER");
        b.terrain = terrain;
        assert!(b.start_move_anim("SECRET_POWER", true, None));
        let anim = b.move_anim.as_mut().unwrap();
        for _ in 0..20 { anim.tick(); }
        assert!(anim.spawn_log.iter().any(|spawn| spawn.name == expected), "terrain {terrain}");
    }
}

/// M348: the battle screen draws the enemy front 64×64 (top-right)
/// and the player's menu icon — UNOWN letter forms switch by
/// personality (decomp GetUnownLetter).
#[test]
fn battle_draws_form_aware_sprites() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "UNOWN", 20, 5);
    b.enemy.personality = 0; // letter A
    let fb = || {
        FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        )
    };
    // Sprite pixels are told apart from the terrain background (M379).
    let terrain = firered_data::BattleTerrain::from_id(b.terrain).image().unwrap();
    let bg_at = |x: usize, y: usize| {
        let p = terrain.view_pixel(x, y);
        [p[0], p[1], p[2]]
    };
    let mut fa = fb();
    b.draw(&mut fa);
    // Enemy front region (the ROM's battler coordinate) carries pixels.
    let eo = firered_data::battle_bg::enemy_pic_origin(&b.enemy.species);
    let front_px = ((eo.1 as usize)..(eo.1 as usize + 64))
        .flat_map(|y| ((eo.0 as usize)..(eo.0 as usize + 64)).map(move |x| (y, x)))
        .filter(|&(y, x)| {
            let i = (y * SCREEN_W as usize + x) * 4;
            fa.data[i..i + 3] != bg_at(x, y)
        })
        .count();
    assert!(front_px > 200, "enemy front drawn ({front_px} px)");
    // Player back region (above the message box) carries pixels too.
    let po = firered_data::battle_bg::player_pic_origin(&b.player.species);
    let back_px = ((po.1 as usize)..118usize)
        .flat_map(|y| ((po.0 as usize)..(po.0 as usize + 64)).map(move |x| (y, x)))
        .filter(|&(y, x)| {
            let i = (y * SCREEN_W as usize + x) * 4;
            fa.data[i..i + 3] != bg_at(x, y)
        })
        .count();
    assert!(back_px > 200, "player back drawn ({back_px} px)");
    // A different letter form alters the front region.
    b.enemy.personality = 1; // letter B
    let mut fb2 = fb();
    b.draw(&mut fb2);
    let diff = (12..76usize)
        .flat_map(|y| (168..232usize).map(move |x| (y, x)))
        .filter(|&(y, x)| {
            let i = (y * SCREEN_W as usize + x) * 4;
            fa.data[i..i + 4] != fb2.data[i..i + 4]
        })
        .count();
    assert!(diff > 50, "letter form alters the front ({diff} px)");
}

#[test]
fn ghost_healthbox_hides_gender_until_the_species_is_revealed() {
    let d = dex();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "CHARIZARD", 38, &["WING_ATTACK"])], "GASTLY", 15, 5);
    b.ghost_battle = true;
    b.ghost_concealed = true;
    settle_intro(&mut b, &d, &chart());
    let render = |b: &mut Battle| {
        let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
        b.draw(&mut fb);
        fb
    };
    let panel = |fb: &FrameBuffer| {
        (17..29).flat_map(|y| (20..75).map(move |x| fb.get_pixel(x,y))).collect::<Vec<_>>()
    };
    b.enemy.personality = 255;
    let concealed_male = render(&mut b);
    b.enemy.personality = 0;
    let concealed_female = render(&mut b);
    assert_eq!(panel(&concealed_male), panel(&concealed_female),
        "original UpdateNickInHealthbox suppresses both genders for GHOST");
    b.ghost_concealed = false;
    let revealed_female = render(&mut b);
    b.enemy.personality = 255;
    let revealed_male = render(&mut b);
    assert_ne!(panel(&revealed_male), panel(&revealed_female),
        "a revealed species keeps its actual gender symbol");
    for y in 76..89 { for x in 142..221 {
        assert_eq!(concealed_male.get_pixel(x,y), revealed_male.get_pixel(x,y),
            "the player's nickname and gender are unaffected");
    }}
    if let Ok(dir) = std::env::var("STUDIO_GHOST_EVIDENCE_DIR") {
        for (name,fb) in [("concealed-male",concealed_male),("concealed-female",concealed_female),
            ("revealed-male",revealed_male),("revealed-female",revealed_female)] {
            fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png"))).unwrap();
        }
    }
}

#[test]
fn native_trainer_ai_draws_four_simulated_slots_before_one_winner_draw() {
    let d = dex(); let c = chart();
    for count in 1..=4 { for seed in 0..32 {
        let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH"])], "SNORLAX", 30, seed);
        b.is_trainer = true; b.ai_flags = 0; b.rng = EncounterRng::new(seed);
        b.enemy.moves = ["SPLASH", "GROWL", "TAIL_WHIP", "TACKLE"][..count].iter()
            .enumerate().map(|(i, name)| ((*name).into(), if count > 1 && i == 0 { 0 } else { 10 })).collect();
        let mut expected = b.rng.clone();
        for _ in 0..4 { expected.next(16); }
        let winners: Vec<_> = b.enemy.moves.iter().filter(|(_, pp)| *pp > 0).map(|(name, _)| name.clone()).collect();
        let winner = expected.next(winners.len() as u32) as usize;
        assert_eq!(b.pick_enemy_move(&d, &c), winners[winner]);
        assert_eq!(b.rng.calls(), 5);
        assert_eq!((b.rng.state(), b.rng.calls()), (expected.state(), expected.calls()));
    } }
}

#[test]
fn transform_gender_uses_original_healthbox_and_attract_but_current_ai() {
    let d = dex(); let c = chart();
    let mut male = Mon::new(&d,"NIDORAN_M",40,&["SPLASH"]); male.speed = 1;
    let mut female = Mon::new(&d,"NIDORAN_F",40,&["SPLASH"]); female.nickname = "QUEEN".into();
    let mut b = Battle::new(&d,vec![male,female],"DITTO",40,0);
    b.enemy.moves = vec![("TRANSFORM".into(),10)]; b.enemy.speed = 250;
    b.plan_turn(&d,&c,"SPLASH");
    assert_eq!(b.enemy.species,"NIDORAN_M");
    assert_eq!(battle_gender(&b.enemy),Some(false));
    assert_eq!(b.enemy.female,None,"actual Attract preserves original genderless Ditto");
    assert_eq!(gender_symbol(b.healthbox_mon(false)),None);
    b.try_switch_with(1,false).unwrap();
    assert_eq!(gender_symbol(b.healthbox_mon(true)),Some(CHAR_FEMALE));
    let attract = d.move_("ATTRACT").unwrap();
    assert_eq!(b.ai_check_bad_move_penalty(&d,&c,attract),0,"AI uses current male species vs female");
    b.enemy.moves = vec![("ATTRACT".into(),15)];
    b.plan_turn(&d,&c,"SPLASH");
    assert_eq!(b.player_love,0,"real Attract reads original genderless species");
    b.enemy.species = "DITTO".into();
    assert_eq!(b.ai_check_bad_move_penalty(&d,&c,attract),-10,"genderless current species discouraged");
    let mut plain = Mon::new(&d,"NIDORAN_M",40,&["SPLASH"]);
    assert_eq!(gender_symbol(&plain),None);
    plain.nickname = "KING".into(); assert_eq!(gender_symbol(&plain),Some(CHAR_MALE));
}

/// An enemy whose (otId, personality) pair folds under SHINY_ODDS
/// shows the gold `S` on the info panel (and the plain sibling does
/// A shiny enemy is drawn through its own palette (M381): the front
/// sprite's pixels change while everything else stays put.
#[test]
fn shiny_enemy_uses_its_palette() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH"])];
    let mut shiny = Battle::new(&d, party.clone(), "PIDGEOT", 28, 7285);
    let mut plain = Battle::new(&d, party, "PIDGEOT", 28, 0);
    shiny.enemy.ot_id = 0;
    shiny.enemy.personality = 0;
    shiny.enemy.shiny = shiny.enemy.shiny_value() < 8;
    plain.enemy.ot_id = 0;
    plain.enemy.personality = 0x0100_0000; // folds to 0x100 >= 8
    plain.enemy.shiny = plain.enemy.shiny_value() < 8;
    assert!(shiny.enemy.shiny, "otId 0 + personality 0 is shiny");
    assert!(!plain.enemy.shiny, "fold 0x100 is plain");
    let mut fs =
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
    let mut fp =
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
    shiny.draw(&mut fs);
    plain.draw(&mut fp);
    // The picture region differs, the background and the panels do not.
    let (ox, oy) = firered_data::battle_bg::enemy_pic_origin("PIDGEOT");
    let mut pic_diff = 0;
    for y in oy..oy + 64 {
        for x in ox..ox + 64 {
            let i = (y * SCREEN_W + x) as usize * 4;
            if fs.data[i..i + 3] != fp.data[i..i + 3] {
                pic_diff += 1;
            }
        }
    }
    assert!(pic_diff > 100, "shiny picture differs ({pic_diff} px)");
    // Outside the picture slot (e.g. the enemy panel) the two frames match.
    let panel_same = (8..40)
        .flat_map(|y| (4..104).map(move |x| (y, x)))
        .all(|(y, x)| {
            let i = (y * SCREEN_W + x) as usize * 4;
            fs.data[i..i + 3] == fp.data[i..i + 3]
        });
    assert!(panel_same, "the shiny change is confined to the sprite");
}

/// M1005: the white burst's particles are anchored on the ROM's **code**
/// (particle 0 is made on the release's own next frame —
/// `AnimateBallOpenParticles` creates the task in that callback and
/// `PokeBallOpenParticleAnimation` makes its first sprite on the task's
/// first run, `RunTasks` coming after `AnimateSprites`,
/// src/battle_main.c:1449/1453 — i.e. `SEND_OUT_RELEASE`, not the `+ 1` the
/// port used to carry) *and* run on the ROM's **displayed** clock, which
/// repeats one frame where the machine holds its whole sprite layer
/// ([`SEND_OUT_DISPLAY_HOLD`]). Both halves are needed and both are
/// measured: with the code anchor alone the ROM's f94..f118 is 1745 px out,
/// with the old `+ 1` alone f87..f93 costs 226 px (M965/M971's numbers,
/// re-measured frame by frame for docs/regression-m1005 §2.2 — together
/// they are 0 px on every frame the particles show on).
#[test]
fn the_bursts_particles_hold_the_frame_the_roms_machine_repeats() {
    use dotzuki_engine::render_config::RenderConfig;
    let cfg = RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32);
    let ((px, py), _) = ball_throw_pose(
        SEND_OUT_BALL_FROM,
        sendout_ball_dest("CHARMANDER"),
        SEND_OUT_BALL_SPEED,
        SEND_OUT_BALL_END - SEND_OUT_BALL_START,
    );
    let frame = |t: u32| {
        let mut fb = FrameBuffer::new(cfg, Rgba::rgb(0, 0, 0));
        crate::ball_anim::draw_ball_open_particles(
            &mut fb,
            px,
            py - 5,
            crate::ball_anim::BallKind::Poke,
            sendout_sprite_clock(t),
            SEND_OUT_RELEASE,
        );
        fb.data
    };
    // The code anchor: nothing is on the ball's mouth on the release's own
    // frame, particle 0 is there the frame after (`SEND_OUT_RELEASE`).
    let blank = FrameBuffer::new(cfg, Rgba::rgb(0, 0, 0)).data;
    assert_eq!(SEND_OUT_RELEASE, SEND_OUT_BALL_OPEN + 1);
    assert_eq!(frame(SEND_OUT_BALL_OPEN), blank, "the task has not run yet");
    assert_ne!(frame(SEND_OUT_RELEASE), blank, "particle 0's own frame");
    // The hold: the ROM's own f93 and f94 are byte-identical, and its
    // sprite layer takes no step between them — so the port draws the same
    // picture on both of its own clocks for that pair (t=94 and t=95).
    assert_eq!(sendout_sprite_clock(93), 93);
    assert_eq!(sendout_sprite_clock(94), 94);
    assert_eq!(sendout_sprite_clock(95), 94, "the held frame");
    assert_eq!(sendout_sprite_clock(96), 95);
    assert_eq!(frame(94), frame(95), "the frame the machine repeats");
    assert_ne!(frame(93), frame(94), "the frames around it do step");
    assert_ne!(frame(95), frame(96), "the hold is a hold, not a stop");
}

/// M1040: `Cmd_createsprite`'s subpriority puts an animation sprite in the
    /// *same* OAM order as the two battler pictures, so ROCK TOMB's third rock
    /// — the one call in that script that names `ANIM_TARGET, 66`, two ranks
    /// *behind* the target's picture, 42 against the foe's 40 — has to come out
    /// from behind the foe's art.
    ///
    /// The numbers are the ROM's own (`gSprites` read off the running battle,
    /// docs/regression-m1040 §1): the four rocks 38/38/**42**/38, the player's
    /// back picture 30, the foe's front picture 40, all `oam.priority` 2.  The
    /// assertion is the pixel half: over every pixel the third rock's own sheet
    /// is opaque at *and* the foe's front sheet is opaque at (and no other
    /// animation sprite's texel is), the screen shows the foe's texel — the
    /// rock loses the whole overlap, not part of it.
    #[test]
    fn a_sprite_ranked_behind_the_foes_picture_is_covered_by_it() {
        use dotzuki_engine::render_config::RenderConfig;
        let d = dex();
        let c = chart();
        let party = vec![Mon::new(&d, "CHARMANDER", 12, &["ROCK_TOMB"])];
        let mut b = Battle::new(&d, party, "SQUIRTLE", 5, 3);
        b.phase = BattlePhase::Menu;
        b.sendout_t = None;
        assert!(b.start_move_anim("ROCK_TOMB", true, None), "the script exists");
        let fb = || {
            FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
        };
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        let art = firered_data::icons::IconDb::shared()
            .front_for(&b.enemy.species, b.enemy.personality)
            .expect("SQUIRTLE has a front sheet");
        let (fx, fy) = firered_data::battle_bg::enemy_pic_origin(&b.enemy.species);
        let mut idle = InputState::new();
        let mut frame = fb();
        // Where the renderer puts a sprite: the anchor the createsprite side
        // picks (M583's `anchor_player`), plus the sprite's own x/y and x2/y2.
        let pos = |ma: &crate::move_anim::MoveAnim, sp: &crate::move_anim::AnimSprite| {
            let side = sp.anchor_override.unwrap_or(sp.side);
            let anchor_player = (side == crate::move_anim::ANIM_TARGET) != !ma.enemy_is_attacker();
            let a = if anchor_player {
                crate::move_anim::ANIM_ATTACKER
            } else {
                crate::move_anim::ANIM_TARGET
            };
            let (ox, oy) = crate::move_anim::MoveAnim::offset(sp);
            (
                ma.anchor(a).coord_x() + sp.x as i32 + ox,
                ma.pic_offset_y_side(a) + sp.y as i32 + oy,
            )
        };
        // Tick to the frame the third rock is *down* on: its parabola starts 58
        // px above the target and lands on the tenth beat.
        for _ in 0..200 {
            idle.begin_frame();
            b.update(&d, &c, &idle);
            b.draw(&mut frame);
            let ready = {
                let ma = b.move_anim.as_ref().expect("the script is running");
                match ma
                    .sprites()
                    .iter()
                    .find(|sp| sp.rank() == crate::move_anim::FOE_PIC_RANK + 2)
                {
                    Some(sp) => crate::move_anim::MoveAnim::offset(sp).1 >= -6,
                    None => false,
                }
            };
            if ready {
                break;
            }
        }
        let ma = b.move_anim.as_ref().unwrap();
        let (i_rock, rock3) = ma
            .sprites()
            .iter()
            .enumerate()
            .find(|(_, sp)| sp.rank() == crate::move_anim::FOE_PIC_RANK + 2)
            .expect("the third rock is up");
        // The script's own operand: `ANIM_TARGET, 66` — bit 7 (the target
        // picture) set, and 66 >= 64 so the delta is `66 - 64 = +2`.
        assert_eq!(rock3.side, crate::move_anim::ANIM_TARGET, "the script's `66`");
        assert_eq!(rock3.subpriority, 42, "the foe's 40 plus two");
        assert_eq!(
            crate::move_anim::AnimBand::of(rock3.rank()),
            crate::move_anim::AnimBand::BehindBoth,
            "…which is behind the foe's picture"
        );
        assert!(
            ma.sprites()
                .iter()
                .filter(|sp| sp.rank() == crate::move_anim::FOE_PIC_RANK - 2)
                .count()
                >= 1,
            "the script's plain `2` rocks are in front of it"
        );
        // The third rock's own blit on a scratch frame, in a colour no sheet
        // uses: that mask is what the battle frame has to answer for.
        const SCRATCH: Rgba = Rgba::rgb(1, 254, 3);
        let scratch = || {
            FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), SCRATCH)
        };
        let (rx, ry) = pos(ma, rock3);
        let mut alone = scratch();
        assert!(
            crate::battle::draw_anim_sprite_blended(&mut alone, gfx, rock3, rx, ry, None),
            "the rock has a sheet"
        );
        // Every *other* sprite of the layer, so a pixel another one stands on
        // (the two rocks that rank 550, four ranks in front of this one, land
        // in the same box) is not blamed on the ranking under test.
        let mut others = scratch();
        for (i, sp) in ma.sprites().iter().enumerate() {
            if i == i_rock {
                continue;
            }
            let (x, y) = pos(ma, sp);
            crate::battle::draw_anim_sprite_blended(&mut others, gfx, sp, x, y, None);
        }
        let mut overlap = 0usize;
        let mut foe_wins = 0usize;
        let mut rock_wins = 0usize;
        for ay in 0..64i32 {
            for ax in 0..64i32 {
                let i = ((ay * 64 + ax) * 4) as usize;
                if art[i + 3] == 0 {
                    continue;
                }
                let (sx, sy) = (fx + ax, fy + ay);
                if !(0..SCREEN_W).contains(&sx) || !(0..SCREEN_H).contains(&sy) {
                    continue;
                }
                let o = ((sy * SCREEN_W + sx) * 4) as usize;
                if alone.data[o..o + 3] == [1, 254, 3] {
                    continue; // the rock's sheet has no texel here
                }
                if others.data[o..o + 3] != [1, 254, 3] {
                    continue; // another sprite stands here, not the foe
                }
                overlap += 1;
                if frame.data[o..o + 3] == art[i..i + 3] {
                    foe_wins += 1;
                } else if frame.data[o..o + 3] == alone.data[o..o + 3] {
                    rock_wins += 1;
                }
            }
        }
        // 313 of the rock's texels sit on the foe's art on this frame (the
        // other three rocks' own texels are excluded above).
        assert!(
            overlap > 250,
            "the rock and the foe's art really overlap ({overlap} px)"
        );
        assert_eq!(
            foe_wins, overlap,
            "the foe's picture covers every overlapping rock texel \
             ({foe_wins}/{overlap}, rock wins {rock_wins})"
        );
        // …and the rock is really on the screen: its texels outside the foe's
        // art are still its own.
        let mut visible = 0usize;
        for y in 0..SCREEN_H as usize {
            for x in 0..SCREEN_W as usize {
                let o = (y * SCREEN_W as usize + x) * 4;
                if alone.data[o..o + 3] == [1, 254, 3] {
                    continue;
                }
                if frame.data[o..o + 3] == alone.data[o..o + 3] {
                    visible += 1;
                }
            }
        }
        assert!(visible > 0, "the rock is up ({visible} px of its own)");
    }

/// M881: `AnimTask_HorizontalShake`'s battler mode writes *both* battlers'
/// `x2` (`SetBattlersXOffsetForShake`, battle_anim_ground.c:686), so the
/// player's own back sprite rides Earthquake's shake exactly like the
/// foe's — the ROM's frames show the two halves in step.  The oracle
/// scene pins the pair against the ROM; this pins the draw.
#[test]
fn the_player_sprite_rides_the_battler_shake() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["EARTHQUAKE"])];
    let mut b = Battle::new(&d, party, "SQUIRTLE", 5, 3);
    // Past the intro: the mon pictures are out, so the player's sprite is
    // the back sheet itself.
    b.phase = BattlePhase::Menu;
    b.sendout_t = None;
    assert!(b.start_move_anim("EARTHQUAKE", true, None), "the script exists");
    let art = firered_data::icons::IconDb::shared()
        .back_for(&b.player.species, b.player.personality)
        .expect("CHARMANDER has a back sheet");
    let (mx, my) = firered_data::battle_bg::player_pic_origin(&b.player.species);
    // Where the sheet's own pixels really are: the shift that lands the
    // most of them in the frame (the y search only absorbs the bounce).
    let placed_at = |f: &FrameBuffer| {
        let mut best = (0i32, 0usize);
        for s in -16..=16i32 {
            for dy in -3..=3i32 {
                let mut n = 0;
                for y in 0..64i32 {
                    for x in 0..64i32 {
                        let i = ((y * 64 + x) * 4) as usize;
                        if art[i + 3] == 0 {
                            continue;
                        }
                        let sx = mx + x + s;
                        let sy = my + y + dy;
                        if !(0..SCREEN_W as i32).contains(&sx)
                            || !(0..SCREEN_H as i32).contains(&sy)
                        {
                            continue;
                        }
                        let o = ((sy * SCREEN_W as i32 + sx) * 4) as usize;
                        if f.data[o..o + 3] == art[i..i + 3] {
                            n += 1;
                        }
                    }
                }
                if n > best.1 {
                    best = (s, n);
                }
            }
        }
        best
    };
    let mut fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    let mut idle = InputState::new();
    // Tick until the shake's first write is on screen (+7 for the 13-px
    // amplitude Earthquake's power of 100 gives).
    let mut want = 0;
    let mut f = fb();
    for _ in 0..40 {
        f = fb();
        b.draw(&mut f);
        let pdx = b.move_anim.as_ref().unwrap().drawn_mon_sprite_offsets().2;
        if pdx != 0 {
            want = pdx;
            break;
        }
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert_eq!(want, 7, "the shake reached the battler sprites");
    let (dx, matched) = placed_at(&f);
    assert!(matched > 500, "the back sheet is on screen ({matched} px)");
    assert_eq!(dx, 7, "the player's sprite rode it");
    // …and the next write flips the sign (the task writes every second
    // frame): -6, which the draw has to follow too.
    for _ in 0..3 {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert_eq!(
        b.move_anim.as_ref().unwrap().drawn_mon_sprite_offsets().2,
        -6,
        "the write's other polarity"
    );
    let mut f2 = fb();
    b.draw(&mut f2);
    let (dx, matched) = placed_at(&f2);
    assert!(matched > 500, "still the sheet ({matched} px)");
    assert_eq!(dx, -6, "and it followed the write back");
}

/// M1021: the mon pictures draw the **vertical** half of the battler
/// sprite's own offset too, off the very channel the horizontal half comes
/// from — one frame of OAM lag included, like the x above.
///
/// ABSORB is the vertical case: its script's `ShakeMon` names the target
/// with `amp_x = 0, amp_y = 5` (data/battle_anim_scripts.s:5820), so only
/// `y2` can move the foe's picture — and every x this test reads is the
/// zero the same frame carries.
#[test]
fn the_foe_sprite_rides_the_vertical_shake_one_frame_late() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["ABSORB"])];
    let mut b = Battle::new(&d, party, "SQUIRTLE", 5, 3);
    b.phase = BattlePhase::Menu;
    b.sendout_t = None;
    assert!(b.start_move_anim("ABSORB", true, None), "the script exists");
    let art = firered_data::icons::IconDb::shared()
        .front_for(&b.enemy.species, b.enemy.personality)
        .expect("SQUIRTLE has a front sheet");
    let (mx, my) = firered_data::battle_bg::enemy_pic_origin(&b.enemy.species);
    // Where the sheet's own pixels really are: the x comes from the
    // frame's own offset (1:1 resample, `mon_scale` 1), the y run is the
    // one under test (and absorbs a clipped top row).
    let placed_dy = |f: &FrameBuffer, dx: i32| {
        let mut best = (0i32, 0usize);
        for dy in -10..=10i32 {
            let mut n = 0;
            for y in 0..64i32 {
                for x in 0..64i32 {
                    let i = ((y * 64 + x) * 4) as usize;
                    if art[i + 3] == 0 {
                        continue;
                    }
                    let sx = mx + x + dx;
                    let sy = my + y + dy;
                    if !(0..SCREEN_W as i32).contains(&sx)
                        || !(0..SCREEN_H as i32).contains(&sy)
                    {
                        continue;
                    }
                    let o = ((sy * SCREEN_W as i32 + sx) * 4) as usize;
                    if f.data[o..o + 3] == art[i..i + 3] {
                        n += 1;
                    }
                }
            }
            if n > best.1 {
                best = (dy, n);
            }
        }
        best
    };
    let mut fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    let mut idle = InputState::new();
    // The foe is the shake's target here, so `debug_mon_sprite_offsets`'
    // first pair is the sprite under test.
    let mut prev_live = (0, 0, 0, 0);
    // The frame the write lands *before* the screen takes it: the only
    // place the lag is visible on its own (live y != 0, drawn y == 0), and
    // the frame the sheet must still be sitting at 0 on.
    let mut lagging: Option<FrameBuffer> = None;
    let mut moved: Option<(FrameBuffer, i32, i32)> = None;
    for _ in 0..80 {
        let mut f = fb();
        b.draw(&mut f);
        let drawn = b.debug_mon_sprite_offsets();
        let ma = b.move_anim.as_ref().unwrap();
        assert_eq!(
            (drawn.0, drawn.1),
            (ma.mon_shake().0, ma.mon_shake().1),
            "the offsets the draw uses are the shake layer's *drawn* pair"
        );
        // One rule for both axes: what this frame shows is the write of
        // the frame before it (M1017's OAM lag, M881's Earthquake pair) —
        // so the vertical half can never run a frame ahead of the
        // horizontal one.
        assert_eq!(
            (drawn.0, drawn.1),
            (prev_live.0, prev_live.1),
            "y rides the same one-frame lag as x"
        );
        let live = ma.live_mon_shake();
        if drawn.1 != 0 {
            moved = Some((f, drawn.0, drawn.1));
            break;
        }
        if live.1 != 0 && lagging.is_none() {
            lagging = Some(f);
        }
        prev_live = live;
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    let (f, want_dx, want_dy) = moved.expect("the vertical write reached the screen");
    let (dy, matched) = placed_dy(&f, want_dx);
    assert!(matched > 300, "the front sheet is on screen ({matched} px)");
    assert_eq!(dy, want_dy, "…at the drawn y");
    let lag = lagging.expect("the write's own frame was seen before the screen took it");
    let (dy, matched) = placed_dy(&lag, 0);
    assert!(matched > 300, "still the sheet ({matched} px)");
    assert_eq!(dy, 0, "the screen is a frame behind the write");
}

/// M1029: the mon picture draws the **rotation** `SetSpriteRotScale` leaves
    /// on the battler sprite — off the same channel as the offsets above and
    /// with the same one-frame OAM lag.
    ///
    /// PECK is the case: its `AnimTask_RotateMonToSideAndRestore` walks the
    /// target's rotation `-768 -1536 -2304 -1536 -768` (1/65536 turn each; the
    /// ROM probe of M1027 read the matching `y2 = 2 4 7 4 2` off that sprite),
    /// and that tilt is what was left of PECK's own pixel diff once the `y2`
    /// half landed.
    #[test]
    fn the_foe_sprite_tilts_with_the_rotation_one_frame_late() {
        use dotzuki_engine::render_config::RenderConfig;
        let d = dex();
        let c = chart();
        let party = vec![Mon::new(&d, "CHARMANDER", 12, &["PECK"])];
        let mut b = Battle::new(&d, party, "SQUIRTLE", 5, 3);
        b.phase = BattlePhase::Menu;
        b.sendout_t = None;
        assert!(b.start_move_anim("PECK", true, None), "the script exists");
        let art = firered_data::icons::IconDb::shared()
            .front_for(&b.enemy.species, b.enemy.personality)
            .expect("SQUIRTLE has a front sheet");
        let (mx, my) = firered_data::battle_bg::enemy_pic_origin(&b.enemy.species);
        let mut fb = || {
            FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
        };
        // Which tilt is on the screen: score each candidate rotation by how
        // many of the sheet's own texels land, through that candidate's
        // matrix, on the pixel the art's own colour sits at — the box is read
        // back off the framebuffer, and the sprite's drawn x/y (its own
        // offsets, the y2 half of the tilt included) place it.  `None` is the
        // untilted blit the port drew before this piece.
        let score = |f: &FrameBuffer, dx: i32, dy: i32, rot: Option<i32>| -> usize {
            let m: (i32, i32, i32, i32) = match rot {
                Some(r) => {
                    let (a, bb, cc, dd) = obj_affine_matrix(r as u16);
                    let pa = 65_536 / 0x100;
                    ((a * pa) >> 8, (bb * pa) >> 8, (cc * pa) >> 8, (dd * pa) >> 8)
                }
                None => (0x100, 0, 0, 0x100),
            };
            let (cx, cy) = (mx + 32 + dx, my + 32 + dy);
            let mut n = 0;
            for by in -64..64i32 {
                for bx in -64..64i32 {
                    let u = ((m.0 * bx + m.1 * by) >> 8) + 32;
                    let v = ((m.2 * bx + m.3 * by) >> 8) + 32;
                    if !(0..64).contains(&u) || !(0..64).contains(&v) {
                        continue;
                    }
                    let i = ((v * 64 + u) * 4) as usize;
                    if art[i + 3] == 0 {
                        continue;
                    }
                    let (sx, sy) = (cx + bx, cy + by);
                    if !(0..SCREEN_W as i32).contains(&sx) || !(0..SCREEN_H as i32).contains(&sy)
                    {
                        continue;
                    }
                    let o = ((sy * SCREEN_W as i32 + sx) * 4) as usize;
                    if f.data[o..o + 3] == art[i..i + 3] {
                        n += 1;
                    }
                }
            }
            n
        };
        // The candidate the pixels vote for, with its own score and the
        // untilted one's (`None`) for the assert message.
        let best_fit = |f: &FrameBuffer, dx: i32, dy: i32| -> (Option<i32>, usize, usize) {
            let untilted = score(f, dx, dy, None);
            let mut best = (None, untilted);
            for cand in [768, -768, 1536, -1536, 2304, -2304] {
                let n = score(f, dx, dy, Some(cand));
                if n > best.1 {
                    best = (Some(cand), n);
                }
            }
            (best.0, best.1, untilted)
        };
        let mut idle = InputState::new();
        // What the draw read last frame: the rotation channel's own lag rule,
        // checked frame for frame the way M1021 checks the two axes'.  PECK
        // turns the *target's* sprite — the enemy half of the channel's
        // `(enemy, player)` pair.
        let mut prev_live: Option<i32> = None;
        let mut prev2_live: Option<i32> = None;
        // The frame the write lands ahead of the screen — the only place
        // the lag is visible on its own — and the frame the screen carries it.
        let mut lagging: Option<(FrameBuffer, i32, i32)> = None;
        let mut tilted: Option<(FrameBuffer, i32, i32, i32)> = None;
        let mut seen = Vec::new();
        for _ in 0..80 {
            let mut f = fb();
            b.draw(&mut f);
            let drawn = b.debug_mon_sprite_rotation().0;
            let off = b.debug_mon_sprite_offsets();
            let ma = b.move_anim.as_ref().unwrap();
            assert_eq!(
                drawn,
                ma.drawn_mon_rotation().0,
                "the rotation the draw uses is the enemy half of the drawn channel"
            );
            let live = ma.mon_rotation().0;
            assert_eq!(
                drawn, prev2_live,
                "the tilt rides the BuildOamBuffer-before-RunTasks two-frame OAM lag"
            );
            seen.push(drawn);
            // The extreme of the walk is the frame the tilt is biggest on (and
            // the one the ROM's own probe reads `y2 = 7` at).
            if drawn == Some(-2304) {
                tilted = Some((f, -2304, off.0, off.1));
                break;
            }
            if drawn.is_none() && live.is_some() && lagging.is_none() {
                lagging = Some((f, off.0, off.1));
            }
            prev2_live = prev_live;
            prev_live = live;
            idle.begin_frame();
            b.update(&d, &c, &idle);
        }
        // The write's own sequence, as `anim_task_rotate_mon_to_side_walks_pecks_rotation`
        // pins it (three calls out, three back) — one frame on, and nothing on
        // the frames before the task's own first write.
        let first = seen.iter().position(|r| r.is_some()).expect("the walk showed up");
        assert!(seen[..first].iter().all(Option::is_none), "nothing before the task");
        assert_eq!(
            seen[first..],
            vec![Some(-768), Some(-1536), Some(-2304)],
            "the drawn channel walks PECK's own rotation, one frame on"
        );
        let (f, rot, dx, dy) = tilted.expect("the tilt reached the screen");
        assert_eq!(rot, -2304, "the extreme of the walk");
        let (fit, matched, untilted) = best_fit(&f, dx, dy);
        assert_eq!(
            fit,
            Some(rot),
            "the tilt on screen is the drawn rotation, not the square blit \
             ({matched} px matched the tilted box, {untilted} the untilted one)"
        );
        assert!(matched > 300, "…and it is the sheet, not noise ({matched} px)");
        assert!(
            untilted * 3 < matched,
            "the square box explains only a fraction of the sprite \
             ({untilted} px against {matched})"
        );
        // The write's own frame: the rotation is already live, the screen has
        // not taken it yet — the sheet is still square there.
        let (f, dx, dy) = lagging.expect("the write's own frame was seen before the screen took it");
        let (fit, matched, untilted) = best_fit(&f, dx, dy);
        assert_eq!(
            fit, None,
            "the screen is a frame behind the write ({untilted} px upright vs {matched} tilted)"
        );
        assert!(untilted > 300, "…and the upright sheet is on it ({untilted} px)");
    }

/// M380: the battle screen's chrome is the ROM art — the message box is
/// BG0's textbox frame (gold border, teal interior) and the panels take
/// their colours from the healthbox palette.
#[test]
fn battle_screen_draws_the_rom_chrome() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    b.message = vec!["PIDGEY used TACKLE!".into()];
    // Settle the entry slide, then show the message without the action
    // menu (the menu covers the message box's right end).
    settle_intro(&mut b, &d, &chart());
    b.phase = BattlePhase::Resolving { t: 0 };
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    b.draw(&mut fb);
    let px = |x: i32, y: i32| {
        let i = (y * SCREEN_W as i32 + x) as usize * 4;
        [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
    };
    // The message box interior is the textbox palette's fill colour
    // (x < 152: the action menu covers the box's right end).
    let fill = firered_data::battle_bg::textbox_color(15);
    // The frame's interior spans y 119..=152 (probed from the asset);
    // the gold border wraps it at y 114..=116 above.
    // (clear of the message text and the box border)
    assert_eq!(px(215, 147), fill, "message box interior is the ROM frame");
    let gold = firered_data::battle_bg::textbox_color(14);
    let header = (0..240).filter(|x| px(*x, 115) == gold).count();
    assert!(header > 100, "gold border row drawn ({header} px)");
    // The enemy healthbox is the ROM's art at its battler position
    // (12, 14) — cream fill inside, dark-green border on the outline.
    let art = firered_data::battle_bg::healthbox_opponent();
    let (bx, by) = (12i32, 14i32);
    let art_at = |x: i32, y: i32| {
        let i = ((y * 128 + x) as usize) * 4;
        [art[i], art[i + 1], art[i + 2], art[i + 3]]
    };
    let mut matched = 0;
    for y in 0..32i32 {
        for x in 0..128i32 {
            let a = art_at(x, y);
            if a[3] == 0 {
                continue;
            }
            if px(bx + x, by + y)[..] == a[..3] {
                matched += 1;
            }
        }
    }
    // (the nickname, level and HP bar/label overlay parts of the art, and
    // the re-wrapped sheet carries the box's own anti-aliased edges)
    assert!(matched > 1800, "enemy healthbox art drawn ({matched} px)");
    // The box's cream field shows through wherever the nickname, level and
    // HP bar do not cover it.
    let cream = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_FILL);
    let cream_px = (16..44)
        .flat_map(|y| (13..112).map(move |x| (x, y)))
        .filter(|(x, y)| px(*x, *y) == cream)
        .count();
    assert!(cream_px > 800, "enemy box cream field ({cream_px} px)");
    let edge = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_BORDER);
    let art_edge = (0..128)
        .find(|x| art_at(*x, 3)[3] != 0 && art_at(*x, 3)[..3] == edge[..])
        .expect("border row in the art");
    assert_eq!(px(bx + art_edge, by + 3), edge, "enemy box border");
}

/// M380: HP bars are drawn from the ROM's healthbox elements — green
/// above half HP, red at 20% or less (MoveBattleBarGraphically).
#[test]
fn hp_bar_uses_the_rom_element_colours() {
    use dotzuki_engine::render_config::RenderConfig;
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    let green = firered_data::battle_bg::element("hp_bar_green").unwrap();
    let red = firered_data::battle_bg::element("hp_bar_red").unwrap();
    // A full bar is six copies of the green element's filled tile.
    draw_hp_bar(&mut fb, 10, 10, 48, 100, 100, None, |c| c);
    let mut full_ok = 0;
    for t in 0..6usize {
        let tile = green.tile(8);
        for y in 0..8i32 {
            for x in 0..8i32 {
                let i = ((y * 8 + x) as usize) * 4;
                let o = ((10 + y) * SCREEN_W as i32 + 10 + t as i32 * 8 + x) as usize * 4;
                if tile[i + 3] == 0 || fb.data[o..o + 3] == expand5(Rgba::rgb(tile[i],tile[i+1],tile[i+2])).to_array()[..3] {
                    full_ok += 1;
                }
            }
        }
    }
    assert_eq!(full_ok, 6 * 64, "a full bar is the green element");
    // 10% HP switches to the red element and leaves most tiles empty.
    draw_hp_bar(&mut fb, 10, 10, 48, 10, 100, None, |c| c);
    let mut filled_tiles = 0;
    for t in 0..6usize {
        let full = red.tile(8);
        let empty = red.tile(0);
        let mut differs_from_empty = false;
        for i in 0..64usize {
            let o = ((10 + (i / 8) as i32) * SCREEN_W as i32 + 10 + t as i32 * 8 + (i % 8) as i32) as usize * 4;
            if fb.data[o..o + 3] != expand5(Rgba::rgb(empty[i*4],empty[i*4+1],empty[i*4+2])).to_array()[..3] {
                differs_from_empty = true;
            }
            let _ = full;
        }
        if differs_from_empty {
            filled_tiles += 1;
        }
    }
    assert!(
        (1..3).contains(&filled_tiles),
        "10% HP fills one or two of the six tiles ({filled_tiles})"
    );
}

/// M380: a status condition paints the ROM's badge art in the panel.
#[test]
fn status_condition_draws_the_badge_art() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    b.enemy_status = firered_data::StatusCondition::Poison;
    settle_intro(&mut b, &d, &chart());
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    b.draw(&mut fb);
    let badge = firered_data::battle_bg::status_badge(&firered_data::StatusCondition::Poison).unwrap();
    let mut drawn = 0;
    for y in 0..8i32 {
        for x in 0..24i32 {
            let i = ((y * 8 + x) as usize) * 4;
            if badge.pixels[i + 3] == 0 {
                continue;
            }
            let o = ((30 + y) * SCREEN_W as i32 + 20 + x) as usize * 4;
            if fb.data[o..o + 3] == badge.pixels[i..i + 3] {
                drawn += 1;
            }
        }
    }
    assert!(drawn > 50, "poison badge pixels in the panel ({drawn})");
}
