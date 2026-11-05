use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
    let mut m = Mon::new(&dex(), species, level, moves);
    m.speed = 50;
    m.max_hp = 200;
    m.hp = 200;
    m
}

/// The ROM's own two-on-two opening — a Charmander pair against the young
/// couple's Nidoran — stopped on slot 0's action menu with the boxes
/// settled: the frame the visual oracle's `double_battle` scene captures.
fn at_menu() -> DoubleBattle {
    let d = dex();
    let c = chart();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
            mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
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
    // Let the four boxes finish their slide-in: the bounce is measured
    // against their calibrated places.
    for _ in 0..90 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
    b
}

fn frame(b: &DoubleBattle) -> FrameBuffer {
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    b.draw(&mut fb);
    fb
}

fn px(fb: &FrameBuffer, x: i32, y: i32) -> Rgba {
    fb.get_pixel(x as u32, y as u32).unwrap()
}

/// How many pixels inside `rect` carry one of `colors`.
fn count_colors(fb: &FrameBuffer, colors: &[Rgba], rect: (i32, i32, i32, i32)) -> usize {
    let mut n = 0;
    for y in rect.1..rect.3 {
        for x in rect.0..rect.2 {
            if colors.contains(&px(fb, x, y)) {
                n += 1;
            }
        }
    }
    n
}

fn press(b: &mut DoubleBattle, btn: GbButton) {
    let (d, c) = (dex(), chart());
    let mut input = InputState::new();
    input.begin_frame();
    input.press(btn);
    b.update_ui(&d, &c, &input);
}

/// The action menu is the ROM's 2x2 grid — FIGHT / BAG / POKéMON / RUN —
/// and the ▶ walks the four cells (`ActionSelectionCreateCursorAt`'s tile
/// `(16 + 7*(cursor&1), 35 + (cursor&2))`, battle_controller_player.c:1448).
/// A two-entry menu (FIGHT/SWITCH) leaves the bottom row blank, which is
/// what this asserts against.
#[test]
fn the_action_menu_lists_the_roms_four_actions() {
    let mut b = at_menu();
    assert!(b.action_list, "the menu is up");
    let fb = frame(&b);
    for (name, rect) in [
        ("FIGHT", (136, 122, 190, 138)),
        ("BAG", (192, 122, 240, 138)),
        ("POKéMON", (136, 138, 190, 154)),
        ("RUN", (192, 138, 240, 154)),
    ] {
        let ink = count_colors(&fb, &[crate::battle::MENU_INK], rect);
        assert!(ink > 10, "{name}'s cell prints its label ({ink} px)");
    }
    // The cursor's own ink starts on FIGHT (left column, top row)...
    let cursor = Rgba::new(41, 49, 49, 255);
    assert!(
        count_colors(&fb, &[cursor], (127, 122, 140, 136)) > 3,
        "the ▶ sits on FIGHT"
    );
    // ...and RUN's press-free step takes it to the bottom-right cell.
    b.cursor = 3;
    let fb2 = frame(&b);
    assert_eq!(
        count_colors(&fb2, &[cursor], (127, 122, 140, 136)),
        0,
        "the ▶ left FIGHT"
    );
    assert!(
        count_colors(&fb2, &[cursor], (183, 138, 196, 152)) > 3,
        "the ▶ arrived on RUN"
    );
}

/// LEFT/RIGHT toggle the cursor's column, UP/DOWN its row
/// (HandleInputChooseAction's bit 0 / bit 2, battle_controller_player.c
/// :246-300), so FIGHT 0, BAG 1, POKéMON 2, RUN 3 are the four corners of
/// the grid.
#[test]
fn the_action_cursor_walks_the_two_by_two_grid() {
    let mut b = at_menu();
    b.take_sfx_requests(); // the intro's own cues, before the menu's
    press(&mut b, GbButton::Right);
    assert_eq!(b.cursor, 1, "RIGHT steps into BAG");
    press(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 3, "DOWN steps into RUN");
    press(&mut b, GbButton::Left);
    assert_eq!(b.cursor, 2, "LEFT steps back to POKéMON");
    press(&mut b, GbButton::Up);
    assert_eq!(b.cursor, 0, "UP steps back to FIGHT");
    assert!(b.action_list, "the menu never left");
    // Every accepted step (and A) is a cue; a refused one is silent.
    assert_eq!(b.take_sfx_requests().len(), 4, "the four steps clicked");
    press(&mut b, GbButton::Up);
    assert!(b.take_sfx_requests().is_empty(), "UP on FIGHT is refused");
}

/// A two-mon party whose lead knows `moves`, stopped on the action menu.
fn at_menu_with_moves(moves: &[&str]) -> DoubleBattle {
    let d = dex();
    let c = chart();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[mon("CHARMANDER", 6, moves), mon("CHARMANDER", 6, &["SCRATCH"])],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![mon("NIDORAN_M", 24, &["TACKLE"]), mon("NIDORAN_F", 24, &["TACKLE"])],
        7,
    );
    settle_intro(&mut b, &d, &c);
    for _ in 0..90 {
        b.update_ui(&d, &c, &InputState::new());
    }
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
    b.take_sfx_requests();
    b
}

/// The move list's cursor is the same two-bit grid the single battle's list
/// uses (`HandleInputChooseMove`, battle_controller_player.c:511-564):
/// LEFT/UP toggle a bit only where it is set, DOWN/RIGHT are count-checked
/// against the moveset, nothing wraps — and the list is drawn by the shared
/// `draw_move_list`, whose cells are that same grid.
#[test]
fn empty_and_dry_movesets_allow_struggle_selection() {
    for empty in [false,true] {
        let mut b=at_menu_with_moves(&["SCRATCH"]);
        for enemy in &mut b.enemy {enemy.mon.moves=vec![("SPLASH".into(),40)];}
        let hp=b.player[0].mon.hp;
        if empty {b.player[0].mon.moves.clear();} else {b.player[0].mon.moves[0].1=0;}
        press(&mut b,GbButton::A);
        let d=dex();let c=chart();
        for _ in 0..600 {
            if b.move_selection_page.as_ref().is_some_and(|page| page.printer.waiting()) { break; }
            b.update_ui(&d,&c,&InputState::new());
        }
        assert!(b.move_selection_page.as_ref().is_some_and(|page| page.printer.waiting()));
        press(&mut b,GbButton::A);
        for _ in 0..8 { b.update_ui(&d,&c,&InputState::new()); }
        if b.picking_target {press(&mut b,GbButton::A);}
        assert_eq!(b.pending[0].as_ref().map(|a|a.move_name.as_str()),Some("STRUGGLE"));
        b.choose_action(&dex(),&chart(),1,"SCRATCH",0);
        assert_eq!(b.player[0].last_move.as_deref(),Some("STRUGGLE"));
        assert!(b.player[0].mon.hp<hp,"Struggle recoil executes in doubles");
    }
}

#[test]
fn the_move_list_cursor_walks_the_two_by_two_grid() {
    let mut b = at_menu_with_moves(&["SCRATCH", "GROWL", "EMBER", "TACKLE"]);
    press(&mut b, GbButton::A); // FIGHT
    assert!(!b.action_list, "FIGHT opens the move list");
    assert_eq!(b.cursor, 0);
    b.take_sfx_requests();
    press(&mut b, GbButton::Up);
    assert_eq!(b.cursor, 0, "UP on the top row does nothing");
    press(&mut b, GbButton::Left);
    assert_eq!(b.cursor, 0, "LEFT in the first column does nothing");
    assert!(b.take_sfx_requests().is_empty(), "a refused step is silent");
    press(&mut b, GbButton::Right);
    assert_eq!(b.cursor, 1, "RIGHT steps into the second column");
    press(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 3, "DOWN steps into the bottom row");
    press(&mut b, GbButton::Up);
    assert_eq!(b.cursor, 1);
    press(&mut b, GbButton::Left);
    assert_eq!(b.cursor, 0, "LEFT toggles the column bit back");
    assert_eq!(b.take_sfx_requests().len(), 4, "the four accepted steps clicked");
    // B backs out to the action menu, with its own cue.
    press(&mut b, GbButton::B);
    assert!(b.action_list, "B leaves the list");
    assert_eq!(b.take_sfx_requests().len(), 1);
}

/// With three moves the bottom row is short: the count check refuses DOWN
/// from the top-right cell ((1 ^ 2) = 3 !< 3) and RIGHT from the
/// bottom-left one ((2 ^ 1) = 3 !< 3), exactly as in the single battle.
#[test]
fn the_move_list_cursor_respects_the_move_count() {
    let mut b = at_menu_with_moves(&["SCRATCH", "GROWL", "EMBER"]);
    press(&mut b, GbButton::A); // FIGHT
    assert!(!b.action_list, "FIGHT opens the move list");
    press(&mut b, GbButton::Right);
    assert_eq!(b.cursor, 1);
    press(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 1, "DOWN past the third move does nothing");
    press(&mut b, GbButton::Left);
    assert_eq!(b.cursor, 0);
    press(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 2, "DOWN to the third move (2 < 3)");
    press(&mut b, GbButton::Right);
    assert_eq!(b.cursor, 2, "RIGHT past the third move does nothing");
    press(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 2, "DOWN with the row bit set does nothing");
}

/// RUN in a trainer battle is refused with the ROM's own line
/// (battle_main.c:3243 -> BattleScript_PrintCantRunFromTrainer, whose
/// text is sText_NoRunningFromTrainers, battle_message.c:332), and the
/// menu stays up; the next input takes the line away.
#[test]
fn running_from_a_trainer_battle_is_refused() {
    let mut b = at_menu();
    b.cursor = 3;
    press(&mut b, GbButton::A);
    assert!(b.action_list, "the menu stays up");
    assert_eq!(
        b.box_text().as_deref(),
        Some("No! There's no running\nfrom a TRAINER battle!")
    );
    press(&mut b, GbButton::Up);
    assert!(
        b.box_text().unwrap().starts_with("What will"),
        "the prompt comes back: {:?}",
        b.box_text()
    );
}

/// The action menu's bounce (DoBounceEffect from HandleInputChooseAction,
/// battle_main.c:2091): the commanded battler's box and mon ride
/// `y2 = Sin(index, 1) + 1` — index 128 for the box, 192 for the mon, both
/// advancing 7 a frame — and nothing else on the board moves.
#[test]
fn the_commanded_slot_bounces_its_box_and_mon() {
    let mut b = at_menu();
    assert_eq!(b.bouncing_slot(), Some(0), "slot 0 is being commanded");
    b.bounce_t = Some(0);
    let start = frame(&b);
    // index 128 + 7t: the box opens at 128 (Sin 0, the art's rest) and the
    // mon half a cycle on at 192 (Sin -1, a pixel up).
    assert_eq!(b.bounce_off(false), 0, "the box opens at rest");
    assert_eq!(b.bounce_off(true), -1, "the mon opens a pixel up");
    // t = 18 -> index 254, Sin -1: the box is a pixel above its rest.
    b.bounce_t = Some(18);
    let late = frame(&b);
    assert_eq!(b.bounce_off(false), -1, "the box is up at t=18");

    // Rows 60..84 are the left box alone: the partner's box starts at
    // y 84 and would cover the bounce below that.
    let mut shifted = 0;
    let mut plain = 0;
    for y in 60..84 {
        for x in 128..238 {
            if px(&late, x, y) == px(&start, x, y + 1) {
                shifted += 1;
            }
            if px(&late, x, y) == px(&start, x, y) {
                plain += 1;
            }
        }
    }
    // Flat fill matches either way, so the bar is a margin, not a count.
    assert!(
        shifted > 2000 && shifted > plain + 300,
        "the box rides the sine ({shifted} shifted vs {plain} in place)"
    );
    // The partner's box and the foes stand still (rows below the bouncing
    // box's own 59..91 band — the two player boxes overlap above it).
    for y in 92..116 {
        for x in 140..238 {
            assert_eq!(
                px(&late, x, y),
                px(&start, x, y),
                "slot 1's box does not bounce ({x},{y})"
            );
        }
    }
    // With the menu closed the ROM pins y2 = 0, i.e. one pixel up again
    // (EndBounceEffect), so the box sits where the running bounce never
    // leaves it and the rendered frame differs from the menu's own.
    // With the menu gone the timer is dropped (`EndBounceEffect`) and the
    // boxes fall back to their idle art.
    b.bounce_t = None;
    assert_eq!(b.bounce_off(false), 0, "no menu: the idle phase");
    assert_eq!(b.bouncing_slot(), None, "nothing is being commanded");
}

/// The boxes' text wears healthbox.pal's own colours
/// (AddTextPrinterAndCreateWindowOnHealthbox's color[] = {2, 1, 3}), not
/// the action menu's ink — the doubles path used MENU_INK, whose (74,74,74)
/// is 8 steps off the ROM frame's (64,64,64).
#[test]
fn the_boxes_print_in_the_healthbox_palette() {
    let b = at_menu();
    let fb = frame(&b);
    let hb = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
    let ink = Rgba::new(hb[0], hb[1], hb[2], 255);
    let n = count_colors(&fb, &[ink], (127, 58, 238, 92));
    assert!(n > 100, "the box rows carry the healthbox ink ({n} px)");
    let menu = count_colors(&fb, &[crate::battle::MENU_INK], (127, 58, 238, 92));
    assert_eq!(menu, 0, "the action menu's ink never lands inside a box");
}

/// The Nidoran pair: the ROM's species names carry the glyphs
/// (src/data/text/species_names.h:31/34) and `UpdateNickInHealthbox`
/// skips the separate gender symbol for exactly these two names
/// (battle_interface.c:1503) — so their boxes print the glyph once, inside
/// the name, and never twice.
#[test]
fn the_nidoran_boxes_print_their_gendered_names() {
    let b = at_menu();
    assert_eq!(b.enemy[0].mon.display_name(), "NIDORAN♂");
    assert_eq!(b.enemy[1].mon.display_name(), "NIDORAN♀");
    assert!(
        crate::battle::gender_symbol(&b.enemy[0].mon).is_none(),
        "the male Nidoran needs no second glyph"
    );
    assert!(crate::battle::gender_symbol(&b.enemy[1].mon).is_none());
    // The player's Charmander pair still gets its separate symbol.
    assert_eq!(b.player[0].mon.display_name(), "CHARMANDER");
}
