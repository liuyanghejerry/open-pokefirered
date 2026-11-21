use super::*;

/// M428: the double battle renders the field — the terrain plus the four
/// battlers at `sBattlerCoords[IS_DOUBLE_BATTLE]` (player left (32,80),
/// opponent left (200,40), player right (90,88), opponent right (152,32)),
/// each a 64x64 canvas centred there.
#[test]
fn field_draws_four_battlers_at_the_doubles_coordinates() {
    use dotzuki_engine::render_config::RenderConfig;
    let mut b = session();
    // Walk the boxes' entry slide out (115 px at 5 px a frame, the
    // player's right box 20 frames late) so they sit at their slots.
    for _ in 0..45 {
        b.update_ui(&dex(), &chart(), &InputState::new());
    }
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    let terrain = firered_data::BattleTerrain::from_id(b.terrain).image().unwrap();
    b.draw(&mut fb);
    let differs = |x0: i32, y0: i32| {
        let mut n = 0;
        for y in 0..64usize {
            for x in 0..64usize {
                let tx = (x0 as usize + x).min(SCREEN_W as usize - 1);
                let ty = (y0 as usize + y).min(SCREEN_H as usize - 1);
                let o = (ty * SCREEN_W as usize + tx) * 4;
                // The asset's *view* pixel (M881): the margin's columns are
                // not what the screen shows at scroll 0.
                let t = terrain.view_pixel(tx, ty);
                if t[3] == 0 {
                    continue;
                }
                if fb.data[o] != t[0] || fb.data[o + 1] != t[1] || fb.data[o + 2] != t[2] {
                    n += 1;
                }
            }
        }
        n
    };
    let icons = b.studio_icons.as_deref().unwrap_or_else(||firered_data::icons::IconDb::shared());
    let _ = icons;
    // The four doubles boxes sit at InitBattlerHealthboxCoords' centres
    // less the 64x32 corner vector: (127,59), (12,3), (139,84), (0,28).
    for (name, center, expect) in [
        ("player left", (159, 75), (127, 59)),
        ("opponent left", (44, 19), (12, 3)),
        ("player right", (171, 100), (139, 84)),
        ("opponent right", (32, 44), (0, 28)),
    ] {
        assert_eq!(
            firered_data::battle_bg::healthbox_origin(center),
            expect,
            "{name} box corner"
        );
    }
    // The box content lands on the same relative slots as the single
    // battle's opponent box: the player-left box's art starts at (127,59),
    // so its 48-px HP bar strip begins at (167,75) and its nickname row at
    // (135,62) — both must differ from the terrain underneath.
    let bar_px = |x: i32, y: i32| {
        let o = ((y as usize) * SCREEN_W as usize + x as usize) * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    };
    let t = |x: i32, y: i32| {
        let p = terrain.view_pixel(x as usize, y as usize);
        [p[0], p[1], p[2]]
    };
    let drawn_in = |x0: i32, y0: i32, w: i32, h: i32| {
        let mut n = 0;
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                if bar_px(x, y) != t(x, y) {
                    n += 1;
                }
            }
        }
        n
    };
    assert!(drawn_in(167, 75, 48, 8) > 20, "the bar strip is drawn");
    assert!(drawn_in(135, 62, 48, 9) > 20, "the nickname row is drawn");
    let (plx, ply) = firered_data::battle_bg::player_pic_origin_doubles(
        &b.player[0].mon.species,
        false,
    );
    let (prx, pry) = firered_data::battle_bg::player_pic_origin_doubles(
        &b.player[1].mon.species,
        true,
    );
    let (olx, oly) = firered_data::battle_bg::enemy_pic_origin_doubles(
        &b.enemy[0].mon.species,
        false,
    );
    let (orx, ory) = firered_data::battle_bg::enemy_pic_origin_doubles(
        &b.enemy[1].mon.species,
        true,
    );
    let _ = icons;
    for (name, (ox, oy), species) in [
        ("player left", (plx, ply), &b.player[0].mon.species),
        ("player right", (prx, pry), &b.player[1].mon.species),
        ("opponent left", (olx, oly), &b.enemy[0].mon.species),
        ("opponent right", (orx, ory), &b.enemy[1].mon.species),
    ] {
        assert!(
            differs(ox, oy) > 200,
            "{name} ({species}) draws over the field at ({ox},{oy})"
        );
    }
    // The canvases sit on the doubles slots: the player's left one starts
    // at x = 32 - 32 = 0, the foe's right at 152 - 32 = 120, and their
    // heights follow the species' back/front offsets (same formulas as the
    // single battle, with the doubles centres).
    let (c0, _) = firered_data::battle_bg::mon_coords(&b.player[0].mon.species);
    assert_eq!((plx, ply), (0, 80 + c0.back_y as i32 - 32 + 1));
    assert_eq!(olx, 200 - 32);
    assert_eq!(prx, 90 - 32);
    assert_eq!(orx, 152 - 32);
}

/// M433: the doubles screen carries the ROM's message box (BG0's frame
/// graphic) and prints the battle's own line in it, like a single battle.
#[test]
fn message_box_uses_the_rom_frame() {
    use dotzuki_engine::render_config::RenderConfig;
    let mut b = session();
    for _ in 0..45 {
        b.update_ui(&dex(), &chart(), &InputState::new());
    }
    // The action menu (M434) opens over the box's right end; settle the
    // phase so the box's own art is what the frame shows — the single
    // battle's chrome test settles it the same way.
    b.phase = DPhase::Resolve;
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    b.draw(&mut fb);
    // The frame's fill and border colours straight off the BG0 art: the
    // box's interior at (230,150) is the textbox fill, and the box's
    // border row (y 115) is the frame's gold. (The probe sits below both
    // text rows and right of the resolving page's own line, M436.)
    let px = |x: usize, y: usize| {
        let o = (y * SCREEN_W as usize + x) * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    };
    let fill = firered_data::battle_bg::textbox_color(15);
    assert_eq!(px(230, 150), fill, "the message box's interior");
    let gold = firered_data::battle_bg::textbox_color(14);
    let header = (0..SCREEN_W as usize).filter(|x| px(*x, 115) == gold).count();
    assert!(header > 100, "the box's gold border row ({header} px)");
}

/// M434: the doubles screen's action menu is the ROM's own window
/// (B_WIN_ACTION_MENU) — the same 120x48 frame a single battle opens over
/// the message box's right end. This engine's two actions sit on the
/// window's first row at the ROM's columns (x 136 and 192, ink y 122) with
/// the ▶ at the window's cursor column (x 129, first row y 124), and the
/// window hides the message box's right end underneath.
#[test]
fn action_menu_window_covers_the_message_boxes_right_end() {
    use dotzuki_engine::render_config::RenderConfig;
    let mut b = session();
    for _ in 0..45 {
        b.update_ui(&dex(), &chart(), &InputState::new());
    }
    assert!(b.action_list, "the battle stalls at the action menu");
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    b.draw(&mut fb);
    let px = |x: usize, y: usize| {
        let o = (y * SCREEN_W as usize + x) * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    };
    // The window's left edge is the frame's dark outline and its field is
    // white (MENU_RECT is (120,112,120,48)); over the box's right end, so
    // no gold border of the message box survives at y 115 there.
    assert_eq!(px(120, 130), [41, 49, 49], "the window's dark left outline");
    assert_eq!(px(215, 132), [255, 255, 255], "the window's white field");
    let gold = firered_data::battle_bg::textbox_color(14);
    let covered = (120..SCREEN_W as usize)
        .filter(|x| px(*x, 115) == gold)
        .count();
    assert_eq!(covered, 0, "no message-box border shows under the window");
    // The ▶ on the first row, in the window frame's dark colour: its tip
    // row is the triangle's first 2-px run.
    assert_eq!(px(129, 124), [41, 49, 49], "the ▶'s tip on the first row");
    assert_eq!(px(130, 124), [41, 49, 49], "the ▶'s top run is 2 px");
    // FIGHT and SWITCH print in the window's ink on the ROM's slots: the
    // first column's ink at (136, 122) and the second's at (192, 122).
    let ink = [74, 74, 74];
    let label_px = |x0: usize, w: usize| {
        (122..138)
            .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
            .filter(|(x, y)| px(*x, *y) == ink)
            .count()
    };
    assert!(
        label_px(136, 48) > 20,
        "FIGHT's glyphs ({} px)",
        label_px(136, 48)
    );
    assert!(
        label_px(192, 40) > 20,
        "SWITCH's glyphs ({} px)",
        label_px(192, 40)
    );
}

/// M435: FIGHT opens the ROM's move-select windows on the doubles screen
/// too — the shared `draw_move_list` over the message box, fed from the
/// acting slot's own moves (slot 0's CHARMANDER: SCRATCH, EARTHQUAKE).
#[test]
fn move_list_opens_the_rom_windows() {
    use dotzuki_engine::render_config::RenderConfig;
    let mut b = session();
    let (d, c) = (dex(), chart());
    for _ in 0..45 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update_ui(&d, &c, &a);
    assert!(!b.action_list, "FIGHT opens the move list");
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    b.draw(&mut fb);
    let px = |x: usize, y: usize| {
        let o = (y * SCREEN_W as usize + x) * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    };
    // The list window's white field sits where the message box's middle
    // used to be, and the ▶ rides the first row's slot (x 9, y 124).
    assert_eq!(px(60, 130), [255, 255, 255], "the list window's field");
    assert_eq!(px(9, 124), [41, 49, 49], "the list ▶'s tip row");
    assert_eq!(px(10, 124), [41, 49, 49], "the ▶'s 2-px top run");
    // The slot's two moves print in the window ink on the ROM's two
    // columns (names at x 16 and 88, ink rows 125..132).
    let ink = [74, 74, 74];
    let glyphs = |x0: usize, y0: usize, w: usize, h: usize| {
        (y0..y0 + h)
            .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
            .filter(|(x, y)| px(*x, *y) == ink)
            .count()
    };
    assert!(
        glyphs(16, 121, 56, 14) > 20,
        "SCRATCH's glyphs ({} px)",
        glyphs(16, 121, 56, 14)
    );
    assert!(
        glyphs(88, 121, 56, 14) > 20,
        "EARTHQUAKE's glyphs ({} px)",
        glyphs(88, 121, 56, 14)
    );
    // The PP window over on the right prints in its own two inks.
    let pp_ink = [33, 33, 33];
    let pp_px = (122..150)
        .flat_map(|y| (168..238).map(move |x| (x, y)))
        .filter(|(x, y)| px(*x, *y) == pp_ink)
        .count();
    assert!(pp_px > 20, "the PP window's text ({pp_px} px)");
}

/// M436: the box carries the ROM's action prompt while choosing
/// (`gText_WhatWillPkmnDo`, "What will\n{name} do?") — the acting slot's
/// own mon — and the current page while resolving. The menu screens only
/// come up once the four boxes' entry slide is over.
#[test]
fn box_carries_the_prompt_and_the_pages() {
    use dotzuki_engine::render_config::RenderConfig;
    let (d, c) = (dex(), chart());
    let mut b = session();
    b.box_entry_t=0; // Isolate healthbox slide after a completed entry.
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    let px = |fb: &FrameBuffer, x: usize, y: usize| {
        let o = (y * SCREEN_W as usize + x) * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    };
    // Still in the send-out: the box carries its last line and the ROM
    // opens no menu screen yet.
    for _ in 0..10 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(!b.entry_done(), "10 frames in, the boxes are still moving");
    assert_eq!(b.box_text().unwrap(), "RATTATA, come on!");
    b.draw(&mut fb);
    let fill = firered_data::battle_bg::textbox_color(15);
    assert_eq!(px(&fb, 215, 132), fill, "no action menu during the send-out");
    // Entry done (45 frames > 43): the box prompts for the acting slot.
    for _ in 10..45 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(b.entry_done());
    assert_eq!(b.box_text().unwrap(), "What will\nCHARMANDER do?");
    b.draw(&mut fb);
    let ink = firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK);
    let ink_px = |x0: usize, y0: usize, w: usize, h: usize| {
        (y0..y0 + h)
            .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == ink)
            .count()
    };
    assert!(
        ink_px(10, 122, 90, 14) > 20,
        "What will ({})",
        ink_px(10, 122, 90, 14)
    );
    assert!(
        ink_px(10, 138, 90, 14) > 20,
        "CHARMANDER do? ({})",
        ink_px(10, 138, 90, 14)
    );
    assert_eq!(px(&fb, 215, 132), [255, 255, 255], "the action menu is up");
    // Slot 1 prompts for its own mon once slot 0's action is in ...
    b.choose_action(&d, &c, 0, "SCRATCH", 0);
    assert_eq!(b.box_text().unwrap(), "What will\nSQUIRTLE do?");
    // ... and the turn then resolves into pages: the box carries the
    // front one and page() walks the queue.
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(matches!(b.phase, DPhase::Resolve));
    let first = b.box_text().unwrap();
    assert_eq!(first, *b.messages.first().unwrap());
    // The send-out's lines were the entry's text, not the turn's pages.
    assert!(
        !b.messages.iter().any(|m| m.contains("come on!")),
        "the send-out lines stay out of the resolution pages"
    );
    b.page();
    assert_eq!(b.box_text().unwrap(), *b.messages.first().unwrap());
    assert_ne!(b.box_text().unwrap(), first, "the page moved on");
}

/// M437/M544: target picking is the ROM's blink cursor — the chosen
/// battler's sprite disappears every other 8 frames
/// (SpriteCB_ShowAsMoveTarget / SpriteCB_BlinkVisible, battle_main.c:2020)
/// while the box keeps the action prompt up; no window opens. The D-pad
/// walks `sTargetIdentities` and the cursor opens on the left foe
/// (HandleInputChooseMove, battle_controller_player.c:493).
#[test]
fn target_picking_blinks_the_chosen_foe() {
    use dotzuki_engine::render_config::RenderConfig;
    let (d, c) = (dex(), chart());
    let mut b = session();
    for _ in 0..45 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let tap = |b: &mut DoubleBattle, btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update_ui(&d, &c, &i);
    };
    // FIGHT (A) then SCRATCH (A): a plain target-0 move opens the cursor.
    tap(&mut b, GbButton::A);
    tap(&mut b, GbButton::A);
    assert!(b.picking_target, "SCRATCH needs a target");
    assert_eq!(
        b.target_pick(),
        (Side::Enemy, 0),
        "the cursor opens on the left foe"
    );
    assert_eq!(b.box_text().unwrap(), "What will\nCHARMANDER do?");
    tap(&mut b, GbButton::Right);
    assert_eq!(
        b.target_pick(),
        (Side::Player, 1),
        "down/right walks on to the partner, the commanded battler skipped"
    );
    tap(&mut b, GbButton::Up);
    assert_eq!(
        b.target_pick(),
        (Side::Enemy, 0),
        "up/left walks back the way it came"
    );
    // Let the send-out's materialise finish: from here the frames differ
    // only by the blink — and by the picked box's own ±1 px sway, so the
    // count is taken over the sprite's own art window.
    for _ in 0..crate::battle::SEND_OUT_MATERIALIZE + crate::battle::SEND_OUT_MATERIALIZE_LEN {
        b.update_ui(&d, &c, &InputState::new());
    }
    let foe = b.enemy[0].mon.species.clone();
    let (ox, oy) = firered_data::battle_bg::enemy_pic_origin_doubles(&foe, false);
    let front = firered_data::icons::IconDb::shared()
        .front_for(&foe, b.enemy[0].mon.personality)
        .expect("the left foe's front art");
    let sprite_diff = |a: &FrameBuffer, b: &FrameBuffer| {
        (0..64)
            .flat_map(|ay| (0..64).map(move |ax| (ax, ay)))
            .filter(|&(ax, ay)| front[(ay * 64 + ax) * 4 + 3] != 0)
            .filter(|&(ax, ay)| {
                a.get_pixel((ox + ax as i32) as u32, (oy + ay as i32) as u32)
                    != b.get_pixel((ox + ax as i32) as u32, (oy + ay as i32) as u32)
            })
            .count()
    };
    let frame = |b: &DoubleBattle| {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        fb
    };
    // The ROM's 8-frame toggle, starting visible: the sprite blinks off
    // for frames 8..15, 24..31, ... and is lit for the rest. Take the lit
    // frame *on* a lit phase — where the materialise loop above leaves
    // `target_t` depends on the send-out's own clock, so pinning the phase
    // is what the comparison needs (M917).
    while b.target_t % 16 != 0 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let lit = frame(&b);
    while b.target_t % 16 != 8 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let dark = frame(&b);
    let off = sprite_diff(&lit, &dark);
    assert!(off > 300, "the chosen foe's sprite blinks off ({off} px)");
    // One blink period on, the sprite is lit again: two *lit* frames are
    // the same screen (the box sway is the only thing left moving, so the
    // count stays over the sprite's own art).
    while b.target_t % 16 != 0 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let back = sprite_diff(&lit, &frame(&b));
    assert!(back < 60, "the sprite is back ({back} px differ)");
}

/// M437: the ROM's rules for when the cursor is needed
/// (HandleInputChooseMove, battle_controller_player.c:470) — moves that
/// pick their own targets skip it, and so does a board with a single
/// other live battler, which auto-targets.
#[test]
fn target_picking_follows_the_roms_rules() {
    let (d, c) = (dex(), chart());
    let mut b = session();
    for _ in 0..45 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(b.needs_target(&d, 0, "SCRATCH"), "target-0 moves pick");
    assert!(
        b.needs_target(&d, 0, "SLEEP_POWDER"),
        "a plain status move picks"
    );
    assert!(!b.needs_target(&d, 0, "GROWL"), "BOTH (8) never picks");
    assert!(!b.needs_target(&d, 0, "SWIFT"), "BOTH (8) never picks");
    assert!(
        !b.needs_target(&d, 0, "EXPLOSION"),
        "FOES_AND_ALLY (32) never picks"
    );
    assert!(!b.needs_target(&d, 0, "HELPING_HAND"), "USER (16) never picks");
    assert!(
        !b.needs_target(&d, 0, "COUNTER"),
        "DEPENDS (1) never picks"
    );
    // A fainted ally still leaves two foes to choose between ...
    b.player[1].mon.hp = 0;
    assert!(b.needs_target(&d, 0, "SCRATCH"));
    // ... and with one other live battler the game auto-targets.
    b.enemy[0].mon.hp = 0;
    assert!(!b.needs_target(&d, 0, "SCRATCH"));
    // The cursor opens on the left foe, or the right one when it is out.
    assert_eq!(
        TARGET_IDENTITIES[b.default_target()],
        (Side::Enemy, 1),
        "the left foe is out: the right one opens"
    );
    b.enemy[0].mon.hp = 10;
    assert_eq!(
        TARGET_IDENTITIES[b.default_target()],
        (Side::Enemy, 0),
        "with it back the cursor opens on the left foe"
    );
}

/// M443: the send-out itself — each side's two balls fly together, its
/// mons stay in the ball until the burst and then materialise out of the
/// pink silhouette; the other side waits for its own line.
#[test]
fn the_send_out_throws_and_materialises() {
    use dotzuki_engine::render_config::RenderConfig;
    let (d, c) = (dex(), chart());
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            strong("CHARMANDER", &["SCRATCH"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        9,
    );
    let terrain = firered_data::BattleTerrain::from_id(b.terrain).image().unwrap();
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    // The message box covers the field's bottom: probe above it.
    let drawn = |fb: &FrameBuffer, x0: i32, y0: i32| {
        let mut n = 0;
        for y in 0..64 {
            for x in 0..64 {
                let (tx, ty) = ((x0 + x) as usize, (y0 + y) as usize);
                if ty >= 100 {
                    continue;
                }
                let o = (ty * SCREEN_W as usize + tx) * 4;
                let t = terrain.view_pixel(tx, ty);
                if t[3] == 0 {
                    continue;
                }
                if fb.data[o] != t[0] || fb.data[o + 1] != t[1] || fb.data[o + 2] != t[2] {
                    n += 1;
                }
            }
        }
        n
    };
    // The opening line: no ball has been thrown, nobody is out yet.
    b.draw(&mut fb);
    let (plx, ply) = firered_data::battle_bg::player_pic_origin_doubles(
        &b.player[0].mon.species,
        false,
    );
    let (olx, oly) = firered_data::battle_bg::enemy_pic_origin_doubles(
        &b.enemy[0].mon.species,
        false,
    );
    assert!(drawn(&fb, plx, ply) < 40, "the player's mon is still in its ball");
    assert!(drawn(&fb, olx, oly) < 40, "the foe's too");
    // Page to "Go! ...": the player's two balls leave the hand together.
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update_ui(&d, &c, &a);
    assert!(b.sendout[0].is_some() && b.sendout[1].is_none(), "only the player's");
    while b.sendout[0].unwrap_or(0) < crate::battle::SEND_OUT_BALL_START + 4 {
        b.update_ui(&d, &c, &InputState::new());
    }
    b.draw(&mut fb);
    // The ball is somewhere on its arc: the two actives' balls leave the
    // hand together, so probe around the spot the first one is at.
    let t = b.sendout[0].unwrap();
    let p = (t - crate::battle::SEND_OUT_BALL_START) as f32
        / (crate::battle::SEND_OUT_BALL_END - crate::battle::SEND_OUT_BALL_START) as f32;
    let (ex, ey) = (plx as f32 + 32.0, ply as f32 + 32.0);
    let (bx, by) = (ex - 8.0 * (1.0 - p), ey - 51.0 * (1.0 - p * p));
    let ball_px = (by as i32 - 6..by as i32 + 6)
        .flat_map(|y| (bx as i32 - 6..bx as i32 + 6).map(move |x| (x, y)))
        .filter(|(x, y)| {
            let (tx, ty) = ((*x).max(0) as usize, (*y).max(0) as usize);
            let o = ((ty * SCREEN_W as usize + tx) * 4) as usize;
            let tp = terrain.view_pixel(tx, ty);
            fb.data[o] != tp[0] || fb.data[o + 1] != tp[1] || fb.data[o + 2] != tp[2]
        })
        .count();
    assert!(ball_px > 20, "a ball is in the air ({ball_px} px)");
    assert!(drawn(&fb, plx, ply) < 40, "the player's mon is still inside");
    // Past the burst the player's left mon materialises; the right-hand
    // one waits RELEASE2_DELAY frames longer, its own ball still closed
    // on its spot (`SpriteCB_ReleaseMon2FromBall`, docs/regression-m451).
    while b.sendout[0].unwrap_or(0)
        < crate::battle::SEND_OUT_MATERIALIZE + crate::battle::SEND_OUT_MATERIALIZE_LEN + 2
    {
        b.update_ui(&d, &c, &InputState::new());
    }
    b.draw(&mut fb);
    assert!(drawn(&fb, plx, ply) > 200, "the player's left mon came out");
    assert!(b.sendout_blend(0, false).is_some(), "and is drawn");
    assert!(
        b.sendout_blend(0, true).is_none(),
        "its right one is still inside (both canvases overlap, so the              state is the probe)"
    );
    while b.sendout[0].unwrap_or(0)
        < crate::battle::SEND_OUT_MATERIALIZE + 25 + crate::battle::SEND_OUT_MATERIALIZE_LEN + 2
    {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(
        b.sendout_blend(0, true).is_some_and(|blend| blend >= 16),
        "the right one follows 25 frames later"
    );
    // The foe's own clock (its "come on!" page) runs the static-ball path
    // — release 18, colours at 42 — so by now both of them are out too.
    assert!(drawn(&fb, olx, oly) > 200, "the foe's line has run by now");
}

/// M451: the foe's side of a double send-out is the ROM's *other* path —
/// its balls never leave their spots (`SpriteCB_OpponentMonSendOut`), hold
/// closed for sixteen frames and pop open at t=18 with the burst's first
/// particle; the mon comes out at 42 and the right-hand one waits 25 more
/// frames (`SpriteCB_ReleaseMon2FromBall`).
#[test]
fn the_foes_double_send_out_is_a_static_ball() {
    use dotzuki_engine::render_config::RenderConfig;
    let (d, c) = (dex(), chart());
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            strong("CHARMANDER", &["SCRATCH"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        9,
    );
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    // Page to the foes' line so their own clock starts.
    for _ in 0..4 {
        if b.sendout[1].is_some() {
            break;
        }
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        b.update_ui(&d, &c, &a);
        for _ in 0..INTRO_PAGE_FRAMES {
            b.update_ui(&d, &c, &InputState::new());
        }
    }
    assert!(b.sendout[1].is_some(), "the foe's send-out is running");
    // Each ball sits on its own mon's spot, 24 px below its centre.
    let spots: Vec<(i32, i32)> = (0..2)
        .map(|i| {
            let (ox, oy) = firered_data::battle_bg::enemy_pic_origin_doubles(
                &b.enemy[i].mon.species,
                i == 1,
            );
            (ox + 32, oy + 32 + 24)
        })
        .collect();
    let reds = |fb: &FrameBuffer, cx: i32, cy: i32| {
        (cy - 7..cy + 7)
            .flat_map(|y| (cx - 7..cx + 7).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                if !(0..SCREEN_W).contains(&x) || !(0..SCREEN_H).contains(&y) {
                    return false;
                }
                let o = ((y * SCREEN_W + x) * 4) as usize;
                matches!(&fb.data[o..o + 3], [214, 41, 41] | [173, 0, 0] | [132, 0, 0])
            })
            .count()
    };
    let orange = |fb: &FrameBuffer, x0: i32| {
        (0..SCREEN_H)
            .flat_map(|y| (x0..SCREEN_W).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let o = ((y * SCREEN_W + x) * 4) as usize;
                &fb.data[o..o + 3] == [255, 173, 0]
            })
            .count()
    };
    while b.sendout[1].unwrap_or(0) < 1 {
        b.update_ui(&d, &c, &InputState::new());
    }
    b.draw(&mut fb);
    assert_eq!(reds(&fb, spots[0].0, spots[0].1), 0, "no ball before t=2");
    assert_eq!(orange(&fb, 0), 0, "no burst yet");
    while b.sendout[1].unwrap_or(0) < 2 {
        b.update_ui(&d, &c, &InputState::new());
    }
    b.draw(&mut fb);
    assert!(reds(&fb, spots[0].0, spots[0].1) >= 30, "the left ball is on its spot");
    assert!(reds(&fb, spots[1].0, spots[1].1) >= 30, "and the right one on its own");
    while b.sendout[1].unwrap_or(0) < 17 {
        b.update_ui(&d, &c, &InputState::new());
    }
    b.draw(&mut fb);
    assert!(reds(&fb, spots[0].0, spots[0].1) >= 30, "still held closed at t=17");
    while b.sendout[1].unwrap_or(0) < 18 {
        b.update_ui(&d, &c, &InputState::new());
    }
    b.draw(&mut fb);
    let open = reds(&fb, spots[0].0, spots[0].1);
    assert!((1..30).contains(&open), "the opening frame is up ({open} reds)");
    // The foe's own half: the player's side throws later, so a global count
    // would pass on *its* particles (M919 caught this test doing exactly
    // that). The burst's own first particle lands the frame *after* the
    // ball's switch (`release + 1`, M912's rule off the single battle's ROM
    // frames) — so it is out at 19, not 18.
    assert_eq!(
        orange(&fb, SCREEN_W / 2),
        0,
        "nothing out on the opening frame itself"
    );
    while b.sendout[1].unwrap_or(0) < 19 {
        b.update_ui(&d, &c, &InputState::new());
    }
    b.draw(&mut fb);
    assert!(
        orange(&fb, SCREEN_W / 2) > 0,
        "the burst's first particle is out"
    );
    assert!(b.sendout_blend(1, false).is_none(), "the mon is still inside");
    while b.sendout[1].unwrap_or(0) < 41 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(b.sendout_blend(1, false).is_none(), "still inside at 41");
    while b.sendout[1].unwrap_or(0) < 42 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(b.sendout_blend(1, false).is_some(), "the left one is out at 42");
    assert!(b.sendout_blend(1, true).is_none(), "the right one still waits");
    // The emergence runs from the release (`SpriteCB_ReleaseMonFromBall`'s
    // BATTLER_AFFINE_EMERGE, docs/regression-m453): six frames in the mon
    // is 148/256 of its size and about seven pixels low.
    let (scale, rise) = crate::battle::sendout_emergence(18 + 6, 18).unwrap();
    assert!((scale - 148.0 / 256.0).abs() < 1e-6, "the doubles' curve ({scale})");
    assert!((rise - 9).abs() <= 1, "and its climb ({rise})");
    while b.sendout[1].unwrap_or(0) < 67 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(b.sendout_blend(1, true).is_some(), "the right one is out at 67");
    // Its ball is gone by then (the release's two frames run ten).
    b.draw(&mut fb);
    assert_eq!(reds(&fb, spots[1].0, spots[1].1), 0, "the right ball is done");
}

/// M442: the double battle opens with its send-out — the battle's own
/// lines page through the box (one every INTRO_PAGE_FRAMES, A skips one),
/// the four boxes stay parked until they are through, and the menu comes
/// up only then. The last line stays in the box behind the slide-in.
#[test]
fn the_send_out_pages_before_the_menu() {
    let (d, c) = (dex(), chart());
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            strong("CHARMANDER", &["SCRATCH"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        9,
    );
    assert!(matches!(b.phase, DPhase::Intro), "the battle opens on the send-out");
    assert_eq!(b.intro_pages, 4, "want to battle / Go! / two come-ons");
    assert_eq!(b.box_text().unwrap(), "GIA & JES\nwould like to battle!");
    // The page turns itself over after INTRO_PAGE_FRAMES.
    for _ in 0..INTRO_PAGE_FRAMES {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert_eq!(b.box_text().unwrap(), "Go! CHARMANDER SQUIRTLE!");
    assert_eq!(b.box_slide_dx(0, false), 115, "the boxes have not moved");
    // A skips the rest of the send-out; the menu comes up on the last one.
    for _ in 0..3 {
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        b.update_ui(&d, &c, &a);
    }
    assert!(matches!(b.phase,DPhase::Entry),"A cannot skip the send-out controller or ability stage");
    assert_eq!(b.box_text().unwrap(), "RATTATA, come on!", "the last line stays");
    assert!(
        !b.messages.iter().any(|m| m.contains("come on!")),
        "the send-out's lines are not resolution pages"
    );
    // The boxes then walk in; the prompt replaces the line once they land.
    settle_intro(&mut b,&d,&c);
    assert!(matches!(b.phase,DPhase::Choose {slot:0}));
    assert!(b.entry_done());
    assert_eq!(b.box_text().unwrap(), "What will\nCHARMANDER do?");
    assert_eq!(b.box_slide_dx(0, false), 0, "the boxes landed");
}

/// M439: switching opens the battle's party screen (a double battle uses
/// PARTY_LAYOUT_DOUBLE): the cursor walks the six screen slots and the
/// CANCEL button, the actives are refused ("is already in battle!"), a
/// fainted mon ("has no energy left to battle!"), and the screen replaces
/// the battle's own drawing while it is up.
#[test]
fn bench_picking_opens_the_party_screen() {
    use dotzuki_engine::render_config::RenderConfig;
    let (d, c) = (dex(), chart());
    let mut b = session();
    // A third mon on the bench, and a fourth that is out of energy.
    b.player_party.push(strong("PIKACHU", &["THUNDER_SHOCK"], 50));
    let mut down = strong("RATTATA", &["TACKLE"], 30);
    down.hp = 0;
    b.player_party.push(down);
    for _ in 0..45 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let tap = |b: &mut DoubleBattle, btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update_ui(&d, &c, &i);
    };
    // The action menu's SWITCH row opens the party screen.
    tap(&mut b, GbButton::Down);
    tap(&mut b, GbButton::A);
    assert!(b.bench_picking, "SWITCH opens the party screen");
    assert_eq!(b.cursor, 0, "the cursor opens on the first screen slot");
    assert_eq!(
        b.bench_order(),
        vec![0, 1, 2, 3],
        "the screen's order: the two actives, then the bench"
    );
    // The screen replaces the battle view: the cursor slot's box carries
    // the selection bank (7 for the frame's nibble 5).
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    b.draw(&mut fb);
    let px = |x: usize, y: usize| {
        let o = (y * SCREEN_W as usize + x) * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    };
    let sel = firered_data::party_menu::colour(7 * 16 + 5);
    let cursor_px = (8..64)
        .flat_map(|y| (8..88).map(move |x| (x, y)))
        .filter(|(x, y)| px(*x, *y) == sel)
        .count();
    assert!(cursor_px > 500, "the party screen drew ({cursor_px} px)");
    // The active mon's slot is refused ...
    tap(&mut b, GbButton::A);
    assert!(
        b.bench_msg
            .as_deref()
            .is_some_and(|m| m.contains("is already")),
        "an active mon is refused: {:?}",
        b.bench_msg
    );
    assert!(b.bench_picking, "the screen stays up");
    // ... and so is the fainted fourth slot.
    tap(&mut b, GbButton::Down);
    tap(&mut b, GbButton::Down);
    tap(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 3);
    tap(&mut b, GbButton::A);
    assert!(
        b.bench_msg
            .as_deref()
            .is_some_and(|m| m.contains("no energy")),
        "a fainted mon is refused: {:?}",
        b.bench_msg
    );
    // Up from the first slot reaches CANCEL; A leaves the screen.
    tap(&mut b, GbButton::Up);
    tap(&mut b, GbButton::Up);
    tap(&mut b, GbButton::Up);
    tap(&mut b, GbButton::Up);
    assert_eq!(b.cursor, BENCH_CANCEL, "the CANCEL button ends the walk");
    tap(&mut b, GbButton::A);
    assert!(!b.bench_picking, "CANCEL closes the party screen");
    assert!(b.action_list, "back to the action menu");
}

/// M439: confirming a healthy bench mon queues the switch for the acting
/// slot (the party screen's own click).
#[test]
fn bench_picking_queues_the_switch() {
    let (d, c) = (dex(), chart());
    let mut b = session();
    b.player_party.push(strong("PIKACHU", &["THUNDER_SHOCK"], 50));
    for _ in 0..45 {
        b.update_ui(&d, &c, &InputState::new());
    }
    let tap = |b: &mut DoubleBattle, btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update_ui(&d, &c, &i);
    };
    tap(&mut b, GbButton::Down);
    tap(&mut b, GbButton::A);
    tap(&mut b, GbButton::Down);
    tap(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 2, "the bench mon's screen slot");
    tap(&mut b, GbButton::A);
    assert!(!b.bench_picking);
    let pending = b.pending[0].as_ref().expect("slot 0's action");
    assert!(pending.is_switch && pending.target == 2, "the switch is queued");
}

/// Capture the doubles screen's menu states as PNGs — inspection aid for
/// a screen the visual oracle has no scenario for yet. Run with:
///   cargo test -p firered-app -- --ignored capture_doubles_screens
/// (writes tmp/doubles-screens/ in the checkout).
#[test]
#[ignore]
fn capture_doubles_screens() {
    use dotzuki_engine::render_config::RenderConfig;
    let dir = crate::regression_scratch_dir().join("doubles-screens");
    std::fs::create_dir_all(&dir).unwrap();
    let (d, c) = (dex(), chart());
    let mut b = session();
    let shot = |b: &DoubleBattle, name: &str| {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        fb.save_png(&dir.join(format!("{name}.png"))).unwrap();
    };
    // A fresh battle opens on the send-out: the box carries its first
    // line and no box has moved yet.
    let fresh = DoubleBattle::new_trainer(
        &d,
        &[
            strong("CHARMANDER", &["SCRATCH"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        9,
    );
    shot(&fresh, "sendout_page");
    // The ball in flight, then a mon materialising out of the burst.
    let mut flying = DoubleBattle::new_trainer(
        &d,
        &[
            strong("CHARMANDER", &["SCRATCH"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        9,
    );
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    flying.update_ui(&d, &c, &a);
    while flying.sendout[0].unwrap_or(0) < crate::battle::SEND_OUT_BALL_START + 12 {
        flying.update_ui(&d, &c, &InputState::new());
    }
    shot(&flying, "sendout_ball");
    while flying.sendout[0].unwrap_or(0)
        < crate::battle::SEND_OUT_MATERIALIZE + 4
    {
        flying.update_ui(&d, &c, &InputState::new());
    }
    shot(&flying, "sendout_materialise");
    for _ in 0..10 {
        b.update_ui(&d, &c, &InputState::new());
    }
    shot(&b, "entry");
    for _ in 10..45 {
        b.update_ui(&d, &c, &InputState::new());
    }
    shot(&b, "choose_slot0");
    b.choose_action(&d, &c, 0, "SCRATCH", 0);
    shot(&b, "choose_slot1");
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update_ui(&d, &c, &a);
    shot(&b, "moves_slot1");
    // TACKLE needs a target: the foe's sprite blinks — lit, then dark.
    let mut a2 = InputState::new();
    a2.begin_frame();
    a2.press(GbButton::A);
    b.update_ui(&d, &c, &a2);
    shot(&b, "target_lit");
    while b.target_t % 16 != 8 {
        b.update_ui(&d, &c, &InputState::new());
    }
    shot(&b, "target_dark");
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    shot(&b, "resolve");
    // The party screen (SWITCH opens it): the two actives' boxes stacked
    // left, with the cursor on the first slot.
    b.player_party.push(strong("PIKACHU", &["THUNDER_SHOCK"], 50));
    for _ in 0..8 {
        b.update_ui(&d, &c, &InputState::new());
    }
    while !matches!(b.phase, crate::double_battle::DPhase::Choose { .. }) {
        b.page();
    }
    b.action_list = true;
    b.bench_picking = true;
    b.cursor = 0;
    shot(&b, "party_screen");
}

/// M432: the four boxes enter like the ROM's StartHealthboxSlideIn — 115
/// px at 5 px a frame, the player's right box 20 frames late.
#[test]
fn boxes_slide_in_with_the_rom_timing() {
    let mut b = session();
    b.box_entry_t=0; // Test the slide clock, independent of ability waits.
    let dx = |b: &DoubleBattle, slot: usize, foe: bool| b.box_slide_dx(slot, foe);
    assert_eq!(dx(&b, 0, false), 115, "the player's left box starts off-screen");
    assert_eq!(dx(&b, 1, true), -115, "the foe's boxes too");
    assert_eq!(dx(&b, 3, true), -115);
    assert_eq!(dx(&b, 2, false), 115, "the right box waits with the others");
    for _ in 0..20 {
        b.update_ui(&dex(), &chart(), &InputState::new());
    }
    assert_eq!(dx(&b, 2, false), 115, "the right box is still parked at 20 frames");
    // After the delay it walks in at the same 5 px a frame ...
    b.update_ui(&dex(), &chart(), &InputState::new());
    assert_eq!(dx(&b, 2, false), 110);
    assert_eq!(dx(&b, 0, false), 10, "the others are 21 frames in (115 - 5*21)");
    for _ in 0..22 {
        b.update_ui(&dex(), &chart(), &InputState::new());
    }
    assert_eq!(dx(&b, 2, false), 0, "the delayed box lands 20 frames later");
}

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(&dex(), species, 40, moves);
    m.speed = speed;
    m.max_hp = 200;
    m.hp = 200;
    m
}

fn session() -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["SCRATCH", "EARTHQUAKE"], 200),
        strong("SQUIRTLE", &["TACKLE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        9,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// LEFTOVERS heals 1/16 at turn end; crisis berries (SITRUS 30 at
/// half HP) fire and are consumed.
#[test]
fn leftovers_and_berry_hold_effects() {
    let d = dex();
    let c = chart();
    let mut b = session();
    // Leftovers on the lead, sitrus on the wounded ally. The lead is
    // wounded by hand and the ally is made a Ghost (the foes' TACKLE
    // cannot touch it): the AI's target is a coin flip now, so neither
    // HP reading may be left to the turn's hits.
    b.player[0].mon.held_item = Some("LEFTOVERS".into());
    b.player[0].mon.hp = b.player[0].mon.max_hp - 40;
    b.player[1] = DoubleBattler::new(strong("GASTLY", &["TACKLE"], 90));
    b.player[1].mon.held_item = Some("SITRUS_BERRY".into());
    b.player[1].mon.hp = b.player[1].mon.max_hp / 2;
    let ally_hp = b.player[1].mon.hp;
    b.choose_action(&d, &c, 0, "SCRATCH", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("LEFTOVERS")), "leftovers healed");
    assert_eq!(b.player[1].mon.held_item, None, "sitrus consumed");
    assert_eq!(b.player[1].last_consumed.as_deref(), Some("SITRUS_BERRY"));
    assert!(b.player[1].mon.hp > ally_hp, "sitrus healed 30");
    let _ = d;
}

/// …and the doubles keep the same order (src/battle_util.c:722-741):
/// ITEMS1's LEFTOVERS lands before POISON, and the poison's own line is
/// printed (BattleScript_PoisonTurnDmg — the doubles used to chip in
/// silence).
#[test]
fn the_doubles_end_turn_heals_before_it_poisons() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.held_item = Some("LEFTOVERS".into());
    b.player[0].mon.hp = b.player[0].mon.max_hp - 40;
    b.player[0].status = firered_data::StatusCondition::Poison;
    b.player[1] = DoubleBattler::new(strong("GASTLY", &["TACKLE"], 90));
    b.choose_action(&d, &c, 0, "SCRATCH", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    let heal = b
        .messages
        .iter()
        .position(|m| m.contains("LEFTOVERS"))
        .unwrap_or_else(|| panic!("no leftovers line: {:?}", b.messages));
    let poison = b
        .messages
        .iter()
        .position(|m| m.contains("hurt by poison"))
        .unwrap_or_else(|| panic!("no poison line: {:?}", b.messages));
    assert!(heal < poison, "LEFTOVERS before POISON: {:?}", b.messages);
    let _ = d;
}

/// LEVITATE: a floating foe ignores the EARTHQUAKE sweep while its
/// grounded partner takes the hit.
#[test]
fn levitate_blocks_earthquake() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.enemy[0].mon.ability = Some("LEVITATE".into());
    let f0 = b.enemy[0].mon.hp;
    let f1 = b.enemy[1].mon.hp;
    b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(b.enemy[0].mon.hp, f0, "levitate blocks ground");
    assert!(b.enemy[1].mon.hp < f1, "grounded partner still hit");
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("GROUND") && m.contains("LEVITATE")));
}

/// INTIMIDATE at battle start: both foes lose one ATTACK stage.
#[test]
fn intimidate_cuts_both_foes_on_entry() {
    let d = dex();
    let mut tauros = strong("TAUROS", &["TACKLE"], 200);
    tauros.ability = Some("INTIMIDATE".into());
    let player = vec![
        tauros,
        strong("SQUIRTLE", &["TACKLE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d, &player, "YOUNG_COUPLE_GIA_JES", "GIA & JES", 20,
        vec![strong("MEOWTH", &["TACKLE"], 10), strong("RATTATA", &["TACKLE"], 20)],
        3,
    );
    let c = chart();

    assert_eq!(b.enemy[0].stages.attack, -1);
    assert_eq!(b.enemy[1].stages.attack, -1);
    assert!(
        b.messages
            .iter()
            .any(|m| m.contains("INTIMIDATE") && m.contains("cut")),
        "the ROM's own line (`sText_PkmnCutsAttackWith`): {:?}",
        b.messages
    );
    settle_intro(&mut b,&d,&c);
    assert!(b.messages.is_empty(),"initial messages are consumed before the action menu");
}

/// KNOCKOUT floors: the trainer's whole team fights as one continuous
/// gauntlet (queue replays fainted mons without player relief).
#[test]
fn knockout_floor_uses_the_full_team() {
    let d = dex();
    let c = chart();
    let set = firered_data::trainer_tower::floor_set(
        firered_data::trainer_tower::CHALLENGE_KNOCKOUT,
        1,
    )
    .unwrap();
    assert_eq!(set.challenge, "KNOCKOUT");
    let team = firered_data::trainer_tower::build_floor_mons(
        &set.trainers[0],
        40,
        &d,
    );
    assert!(team.len() >= 2, "knockout teams run multiple mons");
    let player = vec![
        strong("CHARMANDER", &["EARTHQUAKE"], 200),
        strong("SQUIRTLE", &["EARTHQUAKE"], 190),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d, &player, "TOWER_KNOCKOUT", "KNOCKOUT", 20, team.clone(), 5,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    // Wipe both actives: the bench feeds the gauntlet.
    for e in b.enemy.iter_mut() {
        e.mon.hp = 1;
    }
    b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
    b.choose_action(&d, &c, 1, "EARTHQUAKE", 1);
    let seen = b.fainted_foes.len();
    assert!(seen >= 2, "sweep cleared the actives");
    finish_exp_interruption(&mut b);
    // The gauntlet continues from the bench.
    assert!(
        b.enemy.iter().any(|e| e.alive()),
        "knockout keeps coming"
    );
}
