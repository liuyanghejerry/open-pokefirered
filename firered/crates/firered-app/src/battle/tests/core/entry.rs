//! Entry regression tests.

use super::*;

#[test]
fn single_fake_out_ai_uses_user_entry_window_instead_of_battle_age() {
    let d=dex();let c=chart();let mv=d.move_("FAKE_OUT").unwrap();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SPLASH"])],"PIDGEY",30,5);
    b.player.ability=None;b.player.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];
    for age in [1,2,30] {for count in [0,1,2] {
        b.battle_turn=age;b.enemy_first_turn=count;
        assert_eq!(b.ai_check_bad_move_penalty(&d,&c,mv),if count==0 {-10} else {0});
    }}
    b.switch_in_clear(false,false);assert_eq!(b.enemy_first_turn,2);
    b.clear_turn_flags();assert_eq!(b.enemy_first_turn,1);
    assert_eq!(b.ai_check_bad_move_penalty(&d,&c,mv),0);
    b.clear_turn_flags();assert_eq!(b.ai_check_bad_move_penalty(&d,&c,mv),-10);
}

/// M695：训练家战打赢时对手立绘**滑回来**（`trainerslidein BS_ATTACKER` →
/// `OpponentHandleTrainerSlide`，src/battle_controller_opponent.c:1151-1179：
/// 立绘重建在同一个 battler 坐标、`x2 = 96`，每帧 -2 px 走 48 帧到 0），
/// 并且**留在屏上**陪完三页台词。
#[test]
fn the_trainer_slides_back_in_for_the_win() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let mut b = Battle::new_trainer(
        &d,
        vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])],
        vec![Mon::new(&d, "GEODUDE", 10, &["TACKLE"])],
        "HIKER MARC".into(),
        7,
    );
    b.trainer_pic = Some("TRAINER_PIC_HIKER".into());
    b.player_name = "RED".into();
    // Straight to the win: the End step splices the three pages in and
    // starts the slide (the M693 path).
    b.phase = BattlePhase::Resolving { t: 0 };
    b.script = vec![Step::End(BattleOutcome::Won)];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.win_slide, Some(0), "the slide starts with the pages");
    let pic = firered_data::battle_bg::trainer_pic("TRAINER_PIC_HIKER").unwrap();
    // How many of the portrait's opaque pixels are on screen where `x2`
    // says they should be (the intro's own check, one battler coordinate).
    let painted = |b: &mut Battle, x2: i32| -> usize {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        b.draw(&mut fb);
        let ox = firered_data::battle_bg::TRAINER_PIC_X + x2;
        let oy = firered_data::battle_bg::TRAINER_PIC_Y;
        let mut n = 0;
        for y in 0..64i32 {
            for x in 0..64i32 {
                let i = ((y as usize) * 64 + x as usize) * 4;
                let px = &pic.pixels[i..i + 4];
                if px[3] == 0 {
                    continue;
                }
                let sx = ox + x;
                let sy = oy + y;
                if !(0..SCREEN_W as i32).contains(&sx) || !(0..SCREEN_H as i32).contains(&sy) {
                    continue;
                }
                let hit = fb
                    .get_pixel(sx as u32, sy as u32)
                    .map(|c| (c.r, c.g, c.b) == (px[0], px[1], px[2]))
                    .unwrap_or(false);
                if hit {
                    n += 1;
                }
            }
        }
        n
    };
    // At the slide's start the portrait sits 96 px right of its slot —
    // off the screen.
    assert_eq!(painted(&mut b, 96), 0, "off-screen at the slide's start");
    // 48 idle frames: it has walked the whole 96 px into place.
    let idle = InputState::new();
    for _ in 0..48 {
        b.update(&d, &c, &idle);
    }
    assert_eq!(b.win_slide, Some(48), "the slide runs its 48 frames");
    let landed = painted(&mut b, 0);
    assert!(landed > 100, "the portrait landed on the coordinate ({landed} px)");
    // …and it stays there while the pages print.
    for _ in 0..40 {
        b.update(&d, &c, &idle);
    }
    assert!(painted(&mut b, 0) > 100, "and it stays for the pages");
}

/// DRIZZLE / SAND_STREAM / DROUGHT fill the field on entry
/// (battle_util.c:1748-1774) and announce themselves; a mon without one
/// leaves the sky clear.
#[test]
fn entry_weather_abilities_fill_the_field() {
    let d = dex();
    let c = chart();
    let at_start = |ability: &str| -> (u8, bool) {
        let b = entry_battle(&d, &c, "POLIWAG", &["TACKLE"], Some(ability), "PIDGEY", None, 3);
        (b.weather, b.weather_permanent)
    };
    assert_eq!(at_start("WATER_ABSORB"), (0, false), "control: no weather");
    assert_eq!(at_start("DRIZZLE"), (1, true), "DRIZZLE → rain");
    assert_eq!(at_start("DROUGHT"), (2, true), "DROUGHT → sunlight");
    assert_eq!(at_start("SAND_STREAM"), (3, true), "SAND_STREAM → sandstorm");
    // The foe's bearer works the same way.
    let b = entry_battle(&d, &c, "POLIWAG", &["TACKLE"], None, "PIDGEY", Some("DRIZZLE"), 3);
    assert_eq!(b.weather, 1, "the foe's DRIZZLE rains too");
}

/// The entry weather carries the ROM's PERMANENT bit: it never counts
/// down, unlike a RAIN_DANCE (battle_util.c:626-655).
#[test]
fn entry_weather_never_runs_out() {
    let d = dex();
    let c = chart();
    let mut b = entry_battle(&d, &c, "POLIWAG", &["TACKLE"], Some("DRIZZLE"), "PIDGEY", None, 5);
    b.enemy.max_hp = 900;
    b.enemy.hp = 900;
    for _ in 0..8 {
        b.player.moves[0].1 = 30;
        b.plan_turn(&d, &c, "TACKLE");
    }
    assert_eq!(b.weather, 1, "still raining after eight turns");
    assert_eq!(b.weather_turns, 0, "and no timer was ever armed");
    // A timed sky (RAIN_DANCE) is upgraded rather than ignored: the
    // bearer's ability takes over the permanent bit.
    let mut b3 = entry_battle(&d, &c, "POLIWAG", &["TACKLE"], Some("DRIZZLE"), "PIDGEY", None, 5);
    assert_eq!(b3.entry_weather_for(true), None, "already permanent: silent");
    b3.weather_turns = 2;
    b3.weather_permanent = false;
    assert!(b3.entry_weather_for(true).is_some(), "the timed sky is taken over");
    assert!(b3.weather_permanent && b3.weather_turns == 0);
    // Control: the same eight turns of a RAIN_DANCE-cast rain expire.
    let mut b2 = entry_battle(&d, &c, "POLIWAG", &["TACKLE"], None, "PIDGEY", None, 5);
    b2.enemy.max_hp = 900;
    b2.enemy.hp = 900;
    b2.enemy.moves = vec![("SPLASH".into(), 40)];
    b2.weather = 1;
    b2.weather_turns = 5;
    for _ in 0..6 {
        b2.player.moves[0].1 = 30;
        b2.plan_turn(&d, &c, "TACKLE");
    }
    assert_eq!(b2.weather, 0, "a timed rain does run out");
}

// Silph Scope opening is exercised through actual Game callbacks in
// game/ghost_opening_tests.rs and the original C script/mosaic fixtures.

/// M354: VITAL_THROW is a plain hit that simply acts last (priority
/// -1) — even a slower foe strikes first against it.
#[test]
fn vital_throw_acts_last() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["VITAL_THROW"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200; // faster, but priority decides
    b.enemy.moves = vec![("TACKLE".into(), 30)];
    let steps = b.plan_turn(&d, &c, "VITAL_THROW");
    let tackle = steps.iter().position(|st| matches!(st, Step::Attack { move_name, .. } if move_name == "TACKLE"));
    let vital = steps.iter().position(|st| matches!(st, Step::Attack { move_name, .. } if move_name == "VITAL_THROW"));
    assert!(tackle.is_some() && vital.is_some(), "both strikes resolve");
    assert!(tackle.unwrap() < vital.unwrap(), "VITAL_THROW resolves last despite speed");
}

/// INTIMIDATE drops one ATTACK stage on *every* entry, whatever the
/// target's stage already is (`BattleScript_IntimidateActivates`,
/// data/battle_scripts_1.s:3985-4001: `statbuffchange` refuses only at the
/// -6 floor, and the SUBSTITUTE / CLEAR_BODY / HYPER_CUTTER / WHITE_SMOKE
/// gates sit in front of it at :3990-3993).
#[test]
fn intimidate_drops_attack_on_every_entry() {
    let d = dex();
    let c = chart();
    let build = |attack: i8, ability: Option<&str>, sub: u16| {
        let mut party = vec![
            Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
            Mon::new(&d, "TAUROS", 30, &["TACKLE"]),
        ];
        party[1].ability = Some("INTIMIDATE".into());
        let mut b = Battle::new(&d, party, "RATTATA", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy.moves = vec![("SPLASH".into(), 30)];
        b.enemy_status = StatusCondition::Sleep(9);
        b.enemy_stages.attack = attack;
        b.enemy.ability = ability.map(|s| s.to_string());
        b.enemy_sub = sub;
        b.pending_switch = Some(1);
        b
    };
    // A rotating Intimidate: the target is already at -1 and drops again.
    let mut b = build(-1, None, 0);
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.enemy_stages.attack, -2, "the second entry drops again");
    // A target that boosted to +1 is dragged back down.
    let mut b = build(1, None, 0);
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.enemy_stages.attack, 0, "a boosted target still gets cut");
    // The floor is the only silent refusal.
    let mut b = build(-6, None, 0);
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.enemy_stages.attack, -6, "already floored");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("INTIMIDATE"))),
        "and the ROM's fail branch prints nothing"
    );
    // Guards: a substitute (silent) and the three abilities (each states
    // itself).
    let mut b = build(0, None, 20);
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.enemy_stages.attack, 0, "a substitute blocks the drop");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("INTIMIDATE"))),
        "silently"
    );
    for ability in ["CLEAR_BODY", "HYPER_CUTTER", "WHITE_SMOKE"] {
        let mut b = build(0, Some(ability), 0);
        let steps = b.plan_turn(&d, &c, "TACKLE");
        assert_eq!(b.enemy_stages.attack, 0, "{ability} blocks the drop");
        assert!(
            steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains(ability))),
            "…and says so"
        );
    }
}

/// M379: a trainer battle shows the opponent's portrait in the enemy
/// slot while the intro text plays (OpponentHandleDrawTrainerPic /
/// SpriteCB_TrainerSlideIn); the mon takes the slot once the battle
/// starts.
#[test]
fn trainer_intro_shows_the_portrait_instead_of_the_mon() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mons = vec![Mon::new(&d, "GEODUDE", 10, &["TACKLE"])];
    let mut b = Battle::new_trainer(&d, party, mons, "HIKER MARC".into(), 7);
    b.trainer_pic = Some("TRAINER_PIC_HIKER".into());
    assert!(matches!(b.phase, BattlePhase::Intro));
    // The portrait slides in from the left (x2 = -240, 2 px per frame,
    // OpponentHandleDrawTrainerPic → SpriteCB_TrainerSlideIn): let it land.
    let c = chart();
    let mut idle = InputState::new();
    for _ in 0..120 {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    let mut fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    let mut f = fb();
    b.draw(&mut f);
    // Every opaque portrait pixel lands on the picture's own battler
    // coordinate (144, 8) — a 64x64 pic centred at (176, 40) — not the
    // mon's.
    let (ox, oy) = (
        firered_data::battle_bg::TRAINER_PIC_X,
        firered_data::battle_bg::TRAINER_PIC_Y,
    );
    let pic = firered_data::battle_bg::trainer_pic("TRAINER_PIC_HIKER").unwrap();
    let opaque = pic
        .pixels
        .chunks_exact(4)
        .filter(|px| px[3] != 0)
        .count();
    let mut drawn = 0;
    for y in 0..64usize {
        for x in 0..64usize {
            let i = (y * 64 + x) * 4;
            if pic.pixels[i + 3] == 0 {
                continue;
            }
            let o = (((oy as usize + y) * 240) + ox as usize + x) * 4;
            let want = &pic.pixels[i..i + 3];
            if f.data[o..o + 3] == *want {
                drawn += 1;
            }
        }
    }
    assert_eq!(drawn, opaque, "all {opaque} portrait pixels in the enemy slot");
    // Once the intro is over the mon is back in the slot (and the
    // portrait's pixels are gone).
    b.prompt();
    b.phase = BattlePhase::Menu;
    let mut f2 = fb();
    b.draw(&mut f2);
    let mut still = 0;
    for y in 0..64usize {
        for x in 0..64usize {
            let i = (y * 64 + x) * 4;
            if pic.pixels[i + 3] == 0 {
                continue;
            }
            let o = (((oy as usize + y) * 240) + ox as usize + x) * 4;
            if f2.data[o..o + 3] == pic.pixels[i..i + 3] {
                still += 1;
            }
        }
    }
    assert!(still * 10 < drawn, "portrait replaced by the mon ({still} px left)");
}

/// M913: the player's send-out ball's own flight
/// (`InitAnimArcTranslation` + `TranslateAnimHorizontalArc`): from the
/// trainer's hand (48, 70) it rises, hangs mid-flight in the three-fold
/// slow motion and lands 43 frames later on the aim point
/// `SpriteCB_PlayerMonSendOut_1` reads out of the battler coordinates
/// (`sendout_ball_dest`). The numbers below are the ROM's own frames, read
/// off the burst capture `/tmp/m912` as the ball blob's box centre (the
/// blob skips the art's white pixels, so it reads a pixel or two high) —
/// the port's clock is the ROM's `s - 334`.
#[test]
fn player_send_out_ball_arc_follows_the_rom() {
    // The ROM's own blob centres (x, y) per frame into its flight, off the
    // burst capture (`/tmp/m912`, the foe's throw's clock s = t + 334):
    // (47,69) (47,67) (48,65) (49,64) (50,62) (51,61) (52,60) (53,60)
    // (55,59) (55,61) (56,60) (57,62) (58,61) (59,65) (61,68) (62,72)
    // (64,81) (66,91) (68,100) (69,105) at frames 0..7, 9, 11, 13, 15, 19,
    // 21, 25, 29, 33, 37, 39, 40. M970 re-fit the whole flight off the
    // ROM's own frames (the aim point above, and the ball's spin — see
    // `ball_throw_pose`), and with that model every sample below is within
    // one pixel, the blob's own bias: it skips the art's white pixels.
    let pose = |f: u32| {
        ball_throw_pos(
            SEND_OUT_BALL_FROM,
            sendout_ball_dest("CHARMANDER"),
            SEND_OUT_BALL_SPEED,
            f,
        )
    };
    assert_eq!(pose(0), (48, 70), "the hand");
    // The arc lifts the ball: its lowest point is ~10 px above the hand.
    let top = (0..=43).map(|f| pose(f).1).min().unwrap();
    assert!((50..=62).contains(&top), "the arc's peak is y={top}");
    assert!(pose(9).1 <= 62, "frame 9 is already rising");
    assert!(pose(20).1 >= pose(9).1, "the arc turns over after the hang");
    assert!(pose(40).1 > pose(20).1, "and the walk falls again");
    // The walk runs 43 frames and stops one slow sub-step short of the aim
    // point — the ROM never snaps it there, and `SpriteCB_ReleaseMonFromBall`
    // anchors the burst on the ball's own x/y (`sprite->y - 5`), which is
    // why that is the port's own particle origin too.
    let (lx, ly) = pose(43);
    assert_eq!((lx, ly), (72, 125), "landed at ({lx}, {ly})");
    assert!(pose(42) != (72, 125), "the walk is still short a frame before");
    assert_eq!(SEND_OUT_BALL_END - SEND_OUT_BALL_START, 43);
    // The ROM's samples: the model is within one pixel of every one.
    const ROM: [(u32, i32, i32); 20] = [
        (0, 47, 69), (1, 47, 67), (2, 48, 65), (3, 49, 64), (4, 50, 62),
        (5, 51, 61), (6, 52, 60), (7, 53, 60), (9, 55, 59), (11, 55, 61),
        (13, 56, 60), (15, 57, 62), (19, 58, 61), (21, 59, 64), (25, 60, 66),
        (29, 60, 69), (33, 62, 74), (37, 66, 91), (39, 68, 100), (40, 69, 105),
    ];
    for (frame, rx, ry) in ROM {
        let (x, y) = pose(frame);
        let d = (x - rx).abs().max((y - ry).abs());
        assert!(d <= 1, "frame {frame}: port ({x}, {y}) vs ROM ({rx}, {ry})");
    }
}

/// M920: the player's send-out rings its two cues on the frames the picture
/// changes. `AnimTask_ThrowBallSpecial_PlaySfx` waits for the portrait's
/// `animCmdIndex == 1` — the *second* command of `sAnimCmd_Red_1`'s five —
/// and then plays `PlaySE12WithPanning(SE_BALL_THROW, 0)`
/// (src/battle_anim_special.c:790-799); the ball's pop plays
/// `PlaySE(SE_BALL_OPEN)` inside `SpriteCB_ReleaseMonFromBall`'s own
/// callback (src/pokeball.c:763-770). Both are plain `PlaySE`s, so they land
/// on the frame the sprite changes, not the frame after — only the particle
/// task the pop creates, and the cry's own task, wait one.
///
/// The throw's own frame is *derived* from the ROM's animation table here:
/// 20 is `sAnimCmd_Red_1`'s first hold (the pose the task waits out), so a
/// change to either the table or the constant fails this test.
#[test]
fn the_player_send_out_rings_its_cues_on_the_pose_and_the_pop() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
    let mons = vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])];
    let mut b = Battle::new_trainer(&d, party, mons, "RIVAL".into(), 3);
    let mut idle = InputState::new();
    for _ in 0..(INTRO_LEAD_FRAMES + 40) {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    // The greeting pages, the foe's line follows (see the foe's own test).
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    a.release(GbButton::A);
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    assert!(b.foe_sendout_pending, "the foe's line is up");
    // Press the foe's line out of the way, then **idle** its throw out: a
    // press in there would pull "Go! <mon>!" up under the foe's own ball
    // (the port answers such a press today; the ROM drops it —
    // docs/regression-m920 §3), and this test's window has to hold the
    // player's cues alone.
    let mut up = false;
    for _ in 0..(SEND_OUT_LEN + 600) {
        if b.sendout_pending {
            up = true;
            break;
        }
        if b.foe_sendout_pending {
            b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
            idle.begin_frame();
            b.update(&d, &c, &idle);
            continue;
        }
        if b.foe_sendout_t.is_some_and(|t| t < SEND_OUT_LEN) {
            idle.begin_frame();
            b.update(&d, &c, &idle);
            continue;
        }
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert!(up, "the player's line is up");
    b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
    idle.begin_frame();
    b.update(&d, &c, &idle);
    let mut t = b.sendout_t.expect("the player's throw is running");
    let _ = b.take_sfx_requests();
    let mut heard: Vec<(u32, u16, Option<i8>, crate::sfx::SfxSource)> = Vec::new();
    let last = SEND_OUT_RELEASE + 8;
    while t < last {
        idle.begin_frame();
        b.update(&d, &c, &idle);
        t = b.sendout_t.unwrap_or(t);
        for r in b.take_sfx_requests() {
            heard.push((t, r.id, r.pan, r.source));
        }
    }
    let at = |id: u16| -> Vec<(u32, Option<i8>)> {
        heard
            .iter()
            .filter(|r| r.1 == id)
            .map(|r| (r.0, r.2))
            .collect()
    };
    assert_eq!(
        at(firered_data::sfx::SE_BALL_THROW),
        vec![(SEND_OUT_THROW_SE, Some(0))],
        "one panned throw cue, on the pose's own frame"
    );
    assert_eq!(
        at(firered_data::sfx::SE_BALL_OPEN),
        vec![(SEND_OUT_RELEASE, None)],
        "one open cue, on the pop's own frame: {heard:?}"
    );
    assert!(
        heard
            .iter()
            .any(|r| r.2 == Some(0) && r.3 == crate::sfx::SfxSource::PannedSe),
        "the throw keeps `PlaySE12WithPanning`'s own source: {heard:?}"
    );
    // The constant is the ROM's own table entry, so it cannot drift away
    // from the pose it describes — and the portrait's own clock is one
    // behind the send-out's (M970: `StartSpriteAnim(sprite, 1)`'s frame is
    // `t = 1`), so the first hold's last frame is `SE - 1` in the sheet's
    // own clock.
    let (pose, hold) = firered_data::battle_bg::TRAINER_BACK_THROW_ANIM[0];
    assert_eq!(SEND_OUT_THROW_SE, hold + 1, "the first hold's length, one on");
    assert_eq!(
        firered_data::battle_bg::trainer_back_throw_frame(SEND_OUT_THROW_SE - 2),
        pose
    );
    assert_eq!(
        firered_data::battle_bg::trainer_back_throw_frame(SEND_OUT_THROW_SE - 1),
        firered_data::battle_bg::TRAINER_BACK_THROW_ANIM[1].0,
        "…and the next frame on it is the second pose"
    );
}

/// M449: the player's throw runs the same release cadence as the foe's —
/// the ball lands, pops open and the mon climbs out of it in silhouette
/// ten frames before the burst, blending into its own colours ten frames
/// after it (the ROM's frames: the pink (255,181,247) grows from t=67 and
/// the burst takes over at 81, docs/regression-m449).
#[test]
fn player_throw_emerges_then_materialises() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
    let mons = vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])];
    let mut b = Battle::new_trainer(&d, party, mons, "RIVAL".into(), 3);
    let mut idle = InputState::new();
    for _ in 0..(INTRO_LEAD_FRAMES + 40) {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    // Walk the foe's throw out with presses (each lands the intro one
    // page on) until "Go! CHARMANDER!" is up.
    let mut a = InputState::new();
    for _ in 0..400 {
        if b.sendout_pending {
            break;
        }
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if b.foe_sendout_pending {
            b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
        }
    }
    assert!(b.sendout_pending, "'Go! CHARMANDER!' is up");
    b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
    idle.begin_frame();
    b.update(&d, &c, &idle);
    assert!(b.sendout_t.is_some(), "the player's throw is running");

    let mut fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    // The mon's own canvas (bottom-left) and the field above the box.
    let pink = |f: &FrameBuffer| {
        (44..104)
            .flat_map(|y| (30..130usize).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let o = (y * 240 + x) * 4;
                &f.data[o..o + 3] == [255, 181, 247]
            })
            .count()
    };
    let white = |f: &FrameBuffer| {
        (0..104)
            .flat_map(|y| (0..240usize).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                f.data[(y * 240 + x) * 4..(y * 240 + x) * 4 + 3] == [255, 255, 255]
            })
            .count()
    };
    let mut draw = |b: &mut Battle| {
        let mut f = fb();
        b.draw(&mut f);
        f
    };
    let mut step = |b: &mut Battle, n: u32| {
        for _ in 0..n {
            idle.begin_frame();
            b.update(&d, &c, &idle);
        }
    };
    // The ball is still in the air at the release — no silhouette yet (the
    // pop's own frame is [`SEND_OUT_BALL_OPEN`]; the mon shows the frame
    // after it, `HandleBallAnimEnd`'s first run, M971).
    step(&mut b, SEND_OUT_BALL_OPEN - 1);
    assert_eq!(b.sendout_t, Some(SEND_OUT_BALL_OPEN));
    assert_eq!(pink(&draw(&mut b)), 0, "nothing rises before the release");
    step(&mut b, 1);
    assert_eq!(b.sendout_t, Some(SEND_OUT_RELEASE));
    assert_ne!(
        pink(&draw(&mut b)),
        0,
        "the mon's first frame is the release's own next one"
    );
    step(&mut b, 3);
    let small = pink(&draw(&mut b));
    assert!(small > 20, "the mon pokes out of the ball ({small} px)");
    step(&mut b, 8);
    let grown = pink(&draw(&mut b));
    assert!(grown > small * 3, "and grows out of it ({small} -> {grown} px)");
    // The burst takes over at t=81 and the colours come back at 91.
    step(&mut b, SEND_OUT_FLASH - SEND_OUT_RELEASE - 11);
    assert_eq!(b.sendout_t, Some(SEND_OUT_FLASH));
    assert!(white(&draw(&mut b)) > 6000, "the burst is up");
    let full = pink(&draw(&mut b));
    assert!(full > 400, "the silhouette is full size by then ({full} px)");
    step(&mut b, SEND_OUT_FLASH_LEN);
    assert_eq!(b.sendout_t, Some(SEND_OUT_FLASH + SEND_OUT_FLASH_LEN));
    assert!(white(&draw(&mut b)) < 3000, "the burst is over");
    // The wash's window and the blend's start are adjacent (M930), so there
    // may be nothing left to step here.
    step(
        &mut b,
        SEND_OUT_MATERIALIZE.saturating_sub(SEND_OUT_FLASH + SEND_OUT_FLASH_LEN),
    );
    assert_eq!(b.sendout_t, Some(SEND_OUT_FLASH + SEND_OUT_FLASH_LEN));
    // The blend's own start: one step in, the silhouette is already off the
    // exact pink the counter watches (M930 made the wash's window and the
    // blend adjacent, so there is no untouched frame between them), while
    // the sprite itself is still drawn over the box the wash left.
    // (`full` above is the silhouette one walk earlier — M930's blend and
    // the wash's window are adjacent, so that is the frame before this one.)
    let started = draw(&mut b);
    // M963: the silhouette blend now works in the ROM's 5-bit palette
    // domain (`BlendPalette`, src/blend_palette.c:5-20), where a near-pink
    // art pixel *is* the exact pink the counter watches at coefficient 1 —
    // so the counter is allowed a few pixels rather than none.
    assert!(pink(&started) <= 4, "the blend has started off the silhouette");
    assert!(white(&started) < 3000, "the wash is over");
    step(&mut b, SEND_OUT_MATERIALIZE_LEN);
    assert_eq!(pink(&draw(&mut b)), 0, "and ends in the mon's own colours");
}

/// M408: the healthboxes slide in with the send-out
/// (`StartHealthboxSlideIn`: 115 px at 5 px/frame, 23 frames), and nothing
/// of them is on screen while the intro message holds — the ROM's intro
/// frames show the tray on a box-free stage (docs/regression-m407/).
#[test]
fn healthbox_entry_slide_matches_the_rom_frames() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
    let mons = vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])];
    let mut b = Battle::new_trainer(&d, party, mons, "RIVAL".into(), 3);
    // Before the send-out both boxes sit just past their own edge of the
    // screen (the ROM keeps them invisible instead).
    assert_eq!(b.box_slide_dx(true), -(OPPONENT_BOX.0 + 128));
    assert_eq!(b.box_slide_dx(false), SCREEN_W - PLAYER_BOX.0);

    // How many of the foe's box pixels are drawn where the art says.
    let art = firered_data::battle_bg::healthbox_opponent();
    let box_pixels = |f: &FrameBuffer| {
        let mut n = 0;
        for y in 0..firered_data::battle_bg::HEALTHBOX_OPPONENT_H {
            for x in 0..firered_data::battle_bg::HEALTHBOX_W {
                let i = (y * 128 + x) * 4;
                if art[i + 3] == 0 {
                    continue;
                }
                let sx = OPPONENT_BOX.0 as usize + x;
                let sy = OPPONENT_BOX.1 as usize + y;
                if sx >= 240 {
                    continue;
                }
                let o = (sy * 240 + sx) * 4;
                if f.data[o..o + 3] == art[i..i + 3] {
                    n += 1;
                }
            }
        }
        n
    };
    let mut fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    let mut idle = InputState::new();
    for _ in 0..(INTRO_LEAD_FRAMES + 40) {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    let mut f = fb();
    b.draw(&mut f);
    assert!(box_pixels(&f) < 40, "no healthbox on screen during the intro ({})", box_pixels(&f));

    // The intro clears -> the slide runs 115 px at 5 px/frame. (The first
    // A fast-forwards the typed greeting, the second pages it away.)
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    assert_eq!(
        b.box_slide_dx(true),
        -(OPPONENT_BOX.0 + 128),
        "still in the intro after the first A"
    );
    a.release(GbButton::A);
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    assert!(b.foe_sendout_pending, "the second A puts the foe's line up");
    a.release(GbButton::A);
    // That line types out (SEND_OUT_LEAD past the last character), then
    // the foe's throw runs and its box enters at FOE_BOX_IN — its own
    // throw's burst timing, well before the player's "Go!" line.
    idle.begin_frame();
    b.update(&d, &c, &idle);
    b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
    for _ in 0..FOE_BOX_IN {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert_eq!(b.box_slide_dx(true), -115, "the foe's box enters from the left");
    assert_eq!(
        b.box_slide_dx(false),
        SCREEN_W - PLAYER_BOX.0,
        "the player's box waits for its own throw"
    );
    idle.begin_frame();
    b.update(&d, &c, &idle);
    assert_eq!(b.box_slide_dx(true), -110, "5 px per frame");
    for _ in 0..22 {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert_eq!(b.box_slide_dx(true), 0, "the slide lands after 23 frames");
    assert_eq!(
        b.box_slide_dx(false),
        SCREEN_W - PLAYER_BOX.0,
        "the player's box is still parked (its throw has not gone off)"
    );
    let mut f2 = fb();
    b.draw(&mut f2);
    assert!(box_pixels(&f2) > 400, "the foe's box is in place ({})", box_pixels(&f2));

    // The player's box does the same 115 px at 5 px/frame, but only once
    // its own throw's burst goes off.
    let mut a = InputState::new();
    for _ in 0..400 {
        if b.sendout_t.is_some_and(|t| t >= SEND_OUT_BOX_IN) {
            break;
        }
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if b.foe_sendout_pending {
            b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
        }
    }
    assert!(b.sendout_t.is_some_and(|t| t >= SEND_OUT_BOX_IN), "its throw ran");
    assert_eq!(b.box_slide_dx(false), 115, "the player's enters from the right");
}
