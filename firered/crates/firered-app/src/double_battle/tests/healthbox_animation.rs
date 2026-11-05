use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
    let mut m = Mon::new(&dex(), species, level, moves);
    m.speed = 50;
    m.max_hp = 200;
    m.hp = 200;
    m
}

/// Slot 0's action menu, the boxes settled: the picker is one A away.
fn at_menu() -> DoubleBattle {
    let d = dex();
    let c = TypeChart::load();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            mon("CHARMANDER", 6, &["SCRATCH", "TAIL_WHIP"]),
            mon("SQUIRTLE", 6, &["TACKLE", "TAIL_WHIP"]),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            mon("NIDORAN_M", 24, &["TACKLE"]),
            mon("NIDORAN_F", 24, &["TACKLE"]),
        ],
        7,
    );
    settle_intro(&mut b, &d, &c);
    for _ in 0..400 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
    b
}

fn tap(b: &mut DoubleBattle, btn: GbButton) {
    let d = dex();
    let c = TypeChart::load();
    let mut i = InputState::new();
    i.begin_frame();
    i.press(btn);
    b.update_ui(&d, &c, &i);
}

fn frame(b: &DoubleBattle) -> FrameBuffer {
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    b.draw(&mut fb);
    fb
}

/// Open the picker on slot 0's first move list entry (FIGHT, then the
/// move cursor's own A).
fn open_picker() -> DoubleBattle {
    let mut b = at_menu();
    tap(&mut b, GbButton::A);
    tap(&mut b, GbButton::A);
    assert!(b.picking_target, "SCRATCH asks for a target");
    assert_eq!(b.target_pick(), (Side::Enemy, 0), "it opens on the left foe");
    b
}

/// M544: the cursor walks `sTargetIdentities` — player left, player
/// right, opponent right, opponent left — one cell per D-pad press, and
/// steps over the battler being commanded (HandleInputChooseTarget,
/// battle_controller_player.c:171, 319-434). The commanded battler is
/// slot 0, so the ring it can reach is the partner and the two foes.
#[test]
fn the_target_cursor_walks_all_four_battlers() {
    let mut b = open_picker();
    // Forward: left foe → (its own slot, skipped) → partner → right foe.
    tap(&mut b, GbButton::Right);
    assert_eq!(
        b.target_pick(),
        (Side::Player, 1),
        "the commanded battler is stepped over"
    );
    tap(&mut b, GbButton::Down);
    assert_eq!(b.target_pick(), (Side::Enemy, 1), "on to the right foe");
    tap(&mut b, GbButton::Right);
    assert_eq!(
        b.target_pick(),
        (Side::Enemy, 0),
        "the ring closes on the left foe"
    );
    // Backwards: left foe → right foe → partner → left foe.
    tap(&mut b, GbButton::Left);
    assert_eq!(b.target_pick(), (Side::Enemy, 1), "left walks backwards");
    tap(&mut b, GbButton::Up);
    assert_eq!(b.target_pick(), (Side::Player, 1), "and on to the partner");
    tap(&mut b, GbButton::Up);
    assert_eq!(b.target_pick(), (Side::Enemy, 0), "the ring closes again");
    // The commanded battler never comes up.
    for _ in 0..8 {
        tap(&mut b, GbButton::Right);
        assert_ne!(
            b.target_pick(),
            (Side::Player, 0),
            "the user is not a candidate (no MOVE_TARGET_USER_OR_SELECTED move)"
        );
    }
}

/// The other half of the skip rule: a battler that is absent (down) is
/// walked over too (`gAbsentBattlerFlags`, battle_controller_player.c:381).
#[test]
fn the_target_cursor_steps_over_a_down_battler() {
    let mut b = open_picker();
    b.player[1].mon.hp = 0;
    b.player[1].fainted = true;
    tap(&mut b, GbButton::Right);
    assert_eq!(
        b.target_pick(),
        (Side::Enemy, 1),
        "the fainted partner is skipped, the right foe is next"
    );
    // The same walk backwards from the left foe.
    let mut b = open_picker();
    b.enemy[1].mon.hp = 0;
    b.enemy[1].fainted = true;
    tap(&mut b, GbButton::Right);
    assert_eq!(
        b.target_pick(),
        (Side::Player, 1),
        "the downed right foe is skipped on the way round"
    );
}

/// M544: a move confirmed on the partner lands on the partner — the
/// action carries its own target side into the damage pipeline (strike
/// is handed the picked battler's side, not `side.other()`).
#[test]
fn an_ally_aimed_attack_lands_on_the_partner() {
    let d = dex();
    let c = TypeChart::load();
    let mut b = open_picker();
    for enemy in &mut b.enemy {enemy.mon.moves = vec![("SPLASH".into(),40)];}
    b.player[0].stages.accuracy = 6;
    tap(&mut b, GbButton::Right); // the cursor settles on the partner
    assert_eq!(b.target_pick(), (Side::Player, 1));
    tap(&mut b, GbButton::A);
    assert!(!b.picking_target, "A takes the pick");
    let queued = b.pending[0].as_ref().expect("slot 0's action");
    assert_eq!(queued.move_name, "SCRATCH");
    assert_eq!(queued.target_battler(), (Side::Player, 1), "aimed at the ally");
    // Slot 1 swings at the left foe, so the turn resolves into a hit on
    // both sides of the board.
    b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
    assert!(
        (1..200).contains(&b.player[1].mon.hp),
        "the partner took the scratch ({} HP left)",
        b.player[1].mon.hp
    );
    assert_eq!(b.player[0].mon.hp, 200, "the user is untouched by its own move");
    assert_eq!(
        (b.enemy[0].mon.hp, b.enemy[1].mon.hp),
        (200, 200),
        "the scratch went to the ally, not across the board"
    );
}

/// The same pick through a status move: SAND_ATTACK's stage drop resolves
/// against the picked battler's side (the stat-effect branch reads the
/// pair `pick_target` handed back).
#[test]
fn an_ally_aimed_status_move_lands_on_the_partner() {
    let d = dex();
    let c = TypeChart::load();
    let mut b = at_menu();
    b.player[0].mon.moves = vec![("SAND_ATTACK".into(), 10)];
    tap(&mut b, GbButton::A); // action menu -> the move list
    tap(&mut b, GbButton::A); // SAND_ATTACK opens the picker
    tap(&mut b, GbButton::Right); // on to the partner
    assert_eq!(b.target_pick(), (Side::Player, 1));
    tap(&mut b, GbButton::A);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(
        b.player[1].stages.accuracy, -1,
        "the partner's ACCURACY fell"
    );
    assert_eq!(b.enemy[0].stages.accuracy, 0, "the foes are untouched");
    assert_eq!(b.enemy[1].stages.accuracy, 0, "the foes are untouched");
}

/// M544: the picker's own markings — the battler under the cursor blinks
/// off every other 8 frames (SpriteCB_ShowAsMoveTarget) and its healthbox
/// rides the ±1 px sine `DoBounceEffect(cursor, BOUNCE_HEALTHBOX, 15, 1)`
/// starts, whichever side it is on.
#[test]
fn the_picked_ally_blinks_and_its_box_sways() {
    let d = dex();
    let c = TypeChart::load();
    let mut b = open_picker();
    tap(&mut b, GbButton::Right); // the partner
    // Frames differ from each other only through the blink and the sway,
    // so compare the battler's own art window.
    let (ox, oy) = firered_data::battle_bg::player_pic_origin_doubles("SQUIRTLE", true);
    let art = firered_data::icons::IconDb::shared()
        .back_for("SQUIRTLE", b.player[1].mon.personality)
        .expect("squirtle back art");
    let art_mask = |ay: i32, ax: i32| art[((ay * 64 + ax) * 4 + 3) as usize] != 0;
    // Differing pixels inside the art's own mask: the sprite swaps places
    // with the terrain behind it when the blink takes it off.
    let window_diff = |a: &FrameBuffer, b: &FrameBuffer| {
        let mut n = 0;
        for ay in 0..64 {
            for ax in 0..64 {
                if !art_mask(ay, ax) {
                    continue;
                }
                if a.get_pixel((ox + ax) as u32, (oy + ay) as u32)
                    != b.get_pixel((ox + ax) as u32, (oy + ay) as u32)
                {
                    n += 1;
                }
            }
        }
        n
    };
    while b.target_t % 16 != 0 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let lit = frame(&b);
    while b.target_t % 16 != 8 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let dark = frame(&b);
    let off = window_diff(&lit, &dark);
    assert!(off > 300, "the chosen partner blinks off ({off} px)");
    while b.target_t % 16 != 0 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let back = frame(&b);
    assert_eq!(
        window_diff(&dark, &back),
        off,
        "and comes back on the next toggle"
    );
    // The box sway: the ROM's `DoBounceEffect(cursor, BOUNCE_HEALTHBOX,
    // 15, 1)` sine — `Sin(128 + 15t, 1)`, i.e. a whole ±1 px swing every
    // 256/15 frames, which the first 24 frames only sample as 0 and -1.
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..280 {
        b.update_ui(&d, &c, &InputState::new());
        seen.insert(b.target_bounce_off());
    }
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        vec![-1, 0, 1],
        "the chosen box rides the full sine"
    );
    // ... and the swing lands on the *partner's* box: the player's second
    // slot is the array's third entry, so an off-by-one there (parity
    // instead of the half) would sway the wrong box and leave this frame
    // pair identical.
    let center = firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[2];
    let (bx, by) = firered_data::battle_bg::healthbox_origin(center);
    // The cursor's own battler is back on the lit half of the blink, so
    // the only difference between the two frames is the box's row.
    while b.target_t % 16 != 0 {
        b.update_ui(&d, &c, &InputState::new());
    }
    while b.target_bounce_off() >= 0 {
        b.update_ui(&d, &c, &InputState::new());
        if b.target_t > 600 {
            break;
        }
    }
    let low = frame(&b);
    while b.target_bounce_off() <= 0 {
        b.update_ui(&d, &c, &InputState::new());
        if b.target_t > 900 {
            break;
        }
    }
    let high = frame(&b);
    assert_eq!(b.target_bounce_off(), 1, "the swing reaches +1");
    let moved = (0..firered_data::battle_bg::HEALTHBOX_W as i32)
        .flat_map(|x| {
            (0..firered_data::battle_bg::HEALTHBOX_DOUBLES_H as i32 + 1).map(move |y| (x, y))
        })
        .filter(|&(x, y)| {
            low.get_pixel((bx + x) as u32, (by + y) as u32)
                != high.get_pixel((bx + x) as u32, (by + y) as u32)
        })
        .count();
    assert!(
        moved > 100,
        "the partner's own box rides the swing ({moved} px differ)"
    );
}
