//! Tutorial regression tests.

use super::*;

#[test]
fn oak_intro_darkening_and_window_are_exclusive_to_the_tutorial() {
    let d = dex();
    let c = chart();
    for (name, flags) in [("trainer", None), ("route22", Some(0)), ("lab", Some(3))] {
        let mut b = Battle::new_trainer(
            &d,
            vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])],
            vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])],
            "RIVAL BLUE".into(),
            3,
        );
        if let Some(flags) = flags {
            b.configure_early_rival(flags);
        }
        b.text_speed = 2;
        let mut before = None;
        let mut after = None;
        for frame in 0..2000 {
            let mut input = InputState::new();
            if b.sendout_t.is_none() && frame % 2 == 0 {
                input.press(GbButton::A);
            }
            b.update(&d, &c, &input);
            if matches!(b.sendout_t, Some(120 | 220)) {
                let mut fb = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160),
                    Rgba::BLACK,
                );
                let state = (b.sendout_t, b.rng.state(), b.rng.calls());
                b.draw(&mut fb);
                let pixels = fb.data.clone();
                b.draw(&mut fb);
                assert!(pixels == fb.data, "drawing cannot advance the tutorial intro");
                assert_eq!(state, (b.sendout_t, b.rng.state(), b.rng.calls()));
                if b.sendout_t == Some(120) {
                    before = Some(fb);
                } else {
                    after = Some(fb);
                    break;
                }
            }
        }
        assert!(matches!(b.phase, BattlePhase::Intro));
        let before = before.expect("real throw reaches the frame before Oak's fade");
        let after = after.expect("idle input leaves the real intro visible");
        if let Ok(dir) = std::env::var("FIRERED_OAK_CAPTURE") {
            let dir = std::path::Path::new(&dir);
            std::fs::create_dir_all(dir).unwrap();
            after.save_png(&dir.join(format!("{name}.png"))).unwrap();
        }
        // These patches contain only the backdrop and the message frame,
        // outside the moving sprites and text. Both stay unchanged in a
        // normal battle; the lab alone dims and replaces its message frame.
        let patch = |fb: &FrameBuffer, top| {
            (top..top + 8)
                .flat_map(|y| (0..16).map(move |x| fb.get_pixel(x, y)))
                .collect::<Vec<_>>()
        };
        for (top, label) in [(0, "background"), (112, "message frame")] {
            assert_eq!(
                patch(&before, top) != patch(&after, top),
                flags == Some(3),
                "{name}: only the tutorial changes the {label} for Oak"
            );
        }
    }
}

#[test]
fn oak_lessons_require_the_encounters_type_not_a_loss_message() {
    let d = dex();
    for trainer in [false, true] {
        for loss in 0..=2 {
            let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
            let mut b = if trainer {
                Battle::new_trainer(
                    &d,
                    party,
                    vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])],
                    "TRAINER".into(),
                    3,
                )
            } else {
                Battle::new(&d, party, "PIDGEY", 3, 3)
            };
            b.loss_multistring = loss;
            assert!(!b.has_first_battle_tutorial());
            assert!(!b.start_oak_page(OakPageKind::InflictingDamage));
            assert!(!b.start_oak_page(OakPageKind::LoweringStats));
            assert_eq!(b.oak_pages_shown, 0);
        }
    }
    // StartTrainerBattle tests (flags & RIVAL_BATTLE_TUTORIAL), where the
    // source constant is 3. HEAL_AFTER is independently only bit 0.
    for (flags, tutorial, loss) in [
        (0, false, 2),
        (1, true, 1),
        (2, true, 2),
        (3, true, 1),
        (4, false, 2),
    ] {
        let mut b = Battle::new_trainer(
            &d,
            vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])],
            vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])],
            "RIVAL".into(),
            3,
        );
        b.configure_early_rival(flags);
        assert_eq!(b.has_first_battle_tutorial(), tutorial);
        assert_eq!(b.loss_multistring, loss);
        assert_eq!(b.start_oak_page(OakPageKind::InflictingDamage), tutorial);
    }
}

/// M1014：第二页 —— 我方打出"…的防御下降！"那一条时，原作在我方控制器里插
/// `gText_LoweringStats`（`OakOldManHandlePrintString` 的
/// `STRINGID_DEFENDERSSTATFELL` 那一支，src/battle_controller_oak_old_man.c:
/// 1766-1775）。端口这一条挂在"目标是敌方 + 文字含 fell + 最后一击是我方"
/// 上（真机的判据是"这一侧的控制器打出了那条字串"，两侧在"敌方自降能力"的
/// 招式上会分叉 —— docs/regression-m1014 §5.2）。
#[test]
fn lowering_the_foes_stats_pages_the_oak_lesson() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 20, &["GROWL"])];
    let mut b = Battle::new_trainer(
        &d,
        party,
        vec![Mon::new(&d, "SQUIRTLE", 20, &["TACKLE"])],
        "RIVAL".into(),
        3,
    );
    b.configure_early_rival(3);
    b.enemy.attack = 12; // so GROWL's drop lands
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(
        steps.iter().any(|s| matches!(
            s,
            Step::Attack {
                attacker_is_player: true,
                ..
            }
        )),
        "the player's own attack step is what carries the hook"
    );
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::StatChange { text, .. } if text.contains("fell"))),
        "and its rider is the 'fell!' line"
    );
    b.script = steps;
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    // Walk the script until the stat page goes up (the attack string, the
    // animation, the bar and the stat line all run first).
    let mut input = InputState::new();
    for _ in 0..4000 {
        if b.oak_page.is_some() {
            break;
        }
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    let page = b.oak_page.as_ref().expect("the stats page is up");
    assert_eq!(page.lines[0], "OAK: Lowering the foe's stats");
    assert_eq!(page.lines[1], "will put you at an advantage.");
    assert!(
        !b.start_oak_page(OakPageKind::LoweringStats),
        "and it is one-shot, like the ROM's `STAT_CHG` flag"
    );
}

/// M1014：第一场战斗的大木教程页（`gText_InflictingDamageIsKey`）自己的
/// 时间线 —— 敌箱血条落位那一刻起，4 步 6 帧的暗场、换窗、打字机、等按键、
/// 往回提亮，每一页只上一次（原作的 `FIRST_BATTLE_MSG_FLAG_*`）。
#[test]
fn the_oak_page_runs_the_roms_own_timeline() {
    let d = dex();
    let c = chart();
    // The actual EARLY_RIVAL flags, not its loss-message selector.
    let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
    let mut b = Battle::new_trainer(
        &d,
        party,
        vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])],
        "RIVAL".into(),
        3,
    );
    b.configure_early_rival(3);
    b.text_speed = 1; // MID: four frames a character
                      // The page is inserted mid-strike: settle the intro (which walks the
                      // battle to its own frames) and park the battle on a Resolving step
                      // whose line — the attack string the hook fires behind — is up.
    settle_intro(&mut b, &d, &c);
    b.script = vec![Step::ShowText("after".into())];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.message = vec!["CHARMANDER used".into(), "SCRATCH!".into()];
    b.typing = false;
    assert!(b.message_typed(), "the box's own line is up");
    assert!(b.start_oak_page(OakPageKind::InflictingDamage));
    assert!(!b.start_oak_page(OakPageKind::InflictingDamage), "one-shot");
    let per = b.per_char();
    // The page's state 0 sits on `!IsTextPrinterActive(0)`: while the box
    // is still printing its own line the page's clock has not started.
    let page = b.oak_page.as_ref().expect("up");
    assert_eq!(page.t, 0, "t=0 is the healthbar's own frame");
    assert_eq!(page.keep(), 8, "the dark stage has not started");
    let mut input = InputState::new();
    fn stamp(b: &mut Battle, d: &Pokedex, c: &TypeChart, t: u32) {
        let mut idle = InputState::new();
        for _ in 0..t {
            idle.begin_frame();
            b.update(d, c, &idle);
        }
    }
    // The greeting prints first; the page's own clock starts behind it.
    for _ in 0..600 {
        if b.message_typed() {
            break;
        }
        stamp(&mut b, &d, &c, 1);
    }
    assert!(b.message_typed(), "the box's own line is up");
    // The fade's four visible steps, six frames apart: the first lands
    // `OAK_PAGE_DARK_START` frames in, each following one six later.
    stamp(&mut b, &d, &c, OAK_PAGE_DARK_START);
    assert_eq!(b.oak_page.as_ref().unwrap().keep(), 7, "first step");
    stamp(&mut b, &d, &c, OAK_PAGE_DARK_STEP);
    assert_eq!(b.oak_page.as_ref().unwrap().keep(), 6);
    stamp(&mut b, &d, &c, OAK_PAGE_DARK_STEP);
    assert_eq!(b.oak_page.as_ref().unwrap().keep(), 5);
    stamp(&mut b, &d, &c, OAK_PAGE_DARK_STEP);
    assert_eq!(
        b.oak_page.as_ref().unwrap().keep(),
        4,
        "the page's own value"
    );
    // The window swaps in with the line's first character, seven frames
    // after that last step.
    stamp(
        &mut b,
        &d,
        &c,
        OAK_PAGE_SWAP - OAK_PAGE_DARK_START - 3 * OAK_PAGE_DARK_STEP,
    );
    let page = b.oak_page.as_ref().expect("still up");
    assert!(page.swapped(), "the window is in");
    assert_eq!(page.t, OAK_PAGE_SWAP, "the swap frame");
    assert_eq!(
        page.revealed(per),
        1,
        "the first character, with the window"
    );
    assert!(!page.typed(per), "and the line is still printing");
    // Type it out, then wait for the press.
    let cost = crate::game::glyphs_total_frames(&page.lines, per);
    stamp(&mut b, &d, &c, cost);
    assert!(b.oak_page.as_ref().unwrap().typed(per), "the line is up");
    stamp(&mut b, &d, &c, 30);
    assert!(
        b.oak_page.as_ref().unwrap().pressed_at.is_none(),
        "a press is what pages it, not the clock"
    );
    // The press clears the window and starts the fade back.
    input.begin_frame();
    input.press(GbButton::A);
    b.update(&d, &c, &input);
    input.release(GbButton::A);
    let page = b.oak_page.as_ref().unwrap();
    assert_eq!(page.revealed(per), 0, "the prompt's clear took the line");
    let press = page.pressed_at.expect("the press is recorded");
    stamp(&mut b, &d, &c, OAK_PAGE_UNDARK_START);
    assert_eq!(
        b.oak_page.as_ref().unwrap().keep(),
        5,
        "the fade back starts"
    );
    stamp(&mut b, &d, &c, OAK_PAGE_DARK_STEPS * OAK_PAGE_DARK_STEP);
    assert!(
        b.oak_page.is_none(),
        "the page hands the frame back at {} (press at {press})",
        press + OAK_PAGE_END
    );
}

#[test]
fn first_battle_tutorial_skips_player_accuracy_rng_until_damage_hint() {
    let d = dex();
    let mut b = Battle::new_trainer(
        &d,
        vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])],
        vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])],
        "RIVAL".into(),
        3,
    );
    b.configure_early_rival(3);
    let before = b.rng.calls();
    assert!(b.native_accuracy_hits(true, 1), "Oak tutorial guarantees player hit before damage hint");
    assert_eq!(b.rng.calls(), before, "Oak tutorial skips Random() in Cmd_accuracycheck");

    let enemy_before = b.rng.calls();
    let _ = b.native_accuracy_hits(false, 100);
    assert_eq!(b.rng.calls(), enemy_before + 1, "enemy moves still draw accuracy RNG");

    b.oak_pages_shown |= 2;
    let after_hint = b.rng.calls();
    let _ = b.native_accuracy_hits(true, 100);
    assert_eq!(b.rng.calls(), after_hint + 1, "player moves draw accuracy RNG after damage hint");
}
