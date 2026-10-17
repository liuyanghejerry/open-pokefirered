//! The BERRY POUCH screen (`src/berry_pouch.c`): the basket background, the
//! pouch sprite and the berry list with its description window — what
//! `FieldUseFunc_BerryPouch` opens from the KEY ITEMS pocket.
//!
//! Geometry from the ROM's `sWindowTemplates_Main` and
//! `SetUpListMenuTemplate`: the list is window 0 at (11,1) 18x14 = (88, 8)
//! 144x112 whose rows ride `item_X` 9 / `cursor_X` 1 / `upText_Y` 2 with
//! `itemVerticalPadding` 2 (so FONT_NORMAL's 14-px letters step 16) and
//! `maxShowed` `min(numItems + 1, 7)`; the description window 1 is (5,16) 25x4
//! = (40, 128) 200x32 with its text at (0,2); the header "BERRY POUCH" sits
//! centered in window 2 at (1,1) 9x2 = (8, 8) 72x16; the pouch sprite
//! (`CreateBerryPouchSprite`) is a 64x64 at (40, 76). The rows carry
//! `GetBerryNameAndIndexForMenu`'s own "{NO}{CLEAR 0x01}{NN} " in the small
//! font before the name (NN = the item's table index minus FIRST_BERRY_INDEX
//! plus one) and the quantity in the small font at window x 110
//! (`BerryPouchItemPrintFunc`, "×" over three right-aligned digits). Row
//! `numItems` is the trailing CLOSE (`gText_Close`).
//!
//! Every window carries `paletteNum` 15 — `gStandardMenuPalette`, whose entry
//! 0 is white — and `BerryPouchInitWindows` fills each of them with
//! `PIXEL_FILL(0)`, so the windows paint white over the art's own boxes and
//! only the frames the art draws *around* the window rects stay visible. The
//! backgrounds' priorities (`sBgTemplates`: BG2 0, BG0 1, BG1 2) put the
//! header window in front of the list window, and both in front of the art.

use crate::battle;
use dotzuki_engine::render::{FrameBuffer, Rgba};

/// What the screen shows: the pocket's berries in its own order, the cursor and
/// the selected row's description — plus the A menu (`CreateNormalContextMenu`)
/// and the toss flow's own windows, when they are up.
pub struct PouchScreen<'a> {
    /// (item name, quantity) of every berry the pouch holds.
    pub rows: &'a [(String, u16)],
    pub cursor: usize,
    /// The selected berry's description, or the CLOSE row's own line.
    pub description: &'a str,
    /// The A menu's own row (window 13, `sOptions_UseGiveTossExit`), when it is
    /// up.
    pub menu: Option<usize>,
    /// The line one of the flow's message windows prints, when one is up.
    pub message: Option<PouchMessage>,
    /// The toss flow's own `×NNN` strip (window 0), when it is up.
    pub quantity: Option<u16>,
    /// The toss flow's YES/NO window (window 3) and its cursor.
    pub yes_no: Option<bool>,
}

/// One piece of a message window's line.
pub enum PouchPiece {
    /// Plain text in the normal font.
    Text(String),
    /// The row's own label: the small font's "No.NN" and the name — the ROM
    /// copies the *list row* itself into `{STR_VAR_1}`
    /// (`CopySelectedListMenuItemName`), control codes and all.
    Label,
}

/// A message window's own two lines, in pen order.
pub struct PouchMessage {
    /// The `sWindowTemplates_Variable` index (6..9 — all std-framed).
    pub window: usize,
    pub lines: [Vec<PouchPiece>; 2],
}

impl PouchMessage {
    /// A plain line of text.
    pub fn text(s: &str) -> PouchPiece {
        PouchPiece::Text(s.to_string())
    }
}

/// `sWindowTemplates_Variable`: (x, y, width, height) in pixels for every
/// window index the screen's flows use.
const VARIABLE_WINDOWS: [(i32, i32, i32, i32); 14] = [
    (192, 120, 40, 32),
    (136, 72, 96, 32),
    (8, 8, 64, 24),
    (184, 120, 48, 32),
    (168, 72, 48, 32),
    (16, 120, 208, 32),
    (48, 120, 112, 32),
    (48, 120, 120, 32),
    (48, 120, 128, 32),
    (48, 120, 184, 32),
    (176, 136, 56, 16),
    (176, 120, 56, 32),
    (176, 104, 56, 48),
    (176, 88, 56, 64),
];

/// `GetOrCreateVariableWindow`: windows 2 and 6..9 draw the standard frame
/// (`DrawStdFrameWithCustomTileAndPalette(…, 0x00A, 12)`), every other one the
/// player's own (`…, 0x001, 14` — frame type 1).
fn draw_variable_window(fb: &mut FrameBuffer, idx: usize) {
    let (x, y, w, h) = VARIABLE_WINDOWS[idx];
    if matches!(idx, 2 | 6 | 7 | 8 | 9) {
        // The std frame's own six pixels: two dark rings, one light, three fill.
        battle::draw_std_window(fb, x - 6, y - 6, x + w + 5, y + h + 5);
    } else {
        battle::draw_user_window(fb, x, y, w, h);
    }
}

impl<'a> PouchScreen<'a> {
    /// The plain list screen (the module's own tests build it directly).
    fn plain(rows: &'a [(String, u16)], cursor: usize) -> Self {
        Self { rows, cursor, description: "", menu: None, message: None, quantity: None, yes_no: None }
    }

    /// `SortAndCountBerries`: `maxShowed = min(numItems + 1, 7)`.
    fn max_showed(&self) -> usize {
        (self.rows.len() + 1).min(7)
    }

    /// The list's own window: `maxShowed` rows, the last one CLOSE.
    fn scroll_window(&self) -> (usize, usize) {
        let rows = self.max_showed();
        (self.cursor.saturating_sub(rows - 1), rows)
    }
}

/// `gStandardMenuPalette` (graphics/interface/std_menu.pal): entry 0 is the
/// windows' own fill, 2 their text and 3 its shadow.
const FILL: Rgba = Rgba::new(0xFF, 0xFF, 0xFF, 255);
const INK: Rgba = Rgba::new(98, 98, 98, 255);
const SHADOW: Rgba = Rgba::new(213, 213, 205, 255);

/// A window's own fill (`FillWindowPixelBuffer(w, PIXEL_FILL(0))`).
fn fill_rect(fb: &mut FrameBuffer, x: i32, y: i32, w: i32, h: i32, fill: Rgba) {
    for py in y..y + h {
        for px in x..x + w {
            if (0..240).contains(&px) && (0..160).contains(&py) {
                fb.set_pixel(px as u32, py as u32, fill);
            }
        }
    }
}

/// `sSpriteAffineAnim_Wobble`'s own angle, in 1/256 turns: -2 for two frames,
/// +2 for four, -2 for four and +2 for two. The anim's first command *sets* the
/// angle and every later one accumulates it (src/sprite.c:1276/1298), so the
/// twelve frames read -2, 0, -2, 0 — the sprite has come back to rest by frame
/// twelve (docs/GAP_ANALYSIS.md).
pub(crate) fn wobble_angle(frame: u32) -> i32 {
    match frame {
        0 | 1 => -2,
        2..=5 => 0,
        6..=9 => -2,
        10 | 11 => 0,
        _ => 0,
    }
}

pub fn draw(fb: &mut FrameBuffer, screen: &PouchScreen, frame: u32, wobble: u32) {
    draw_scrolled(fb, screen, frame, wobble, None);
}

/// Native list row and scroll are persistent separately across Give callbacks.
pub(crate) fn draw_scrolled(fb: &mut FrameBuffer, screen: &PouchScreen, frame: u32,
    wobble: u32, scroll: Option<usize>) {
    let db = firered_data::ItemDb::shared();
    // BG1: the screen's own art (`gBerryPouchBgGfx` + `gBerryPouchBg1Tilemap`),
    // which already carries the three windows' frames.
    let bg = firered_data::berry_pouch::bg();
    for y in 0..160usize {
        for x in 0..240usize {
            let o = (y * 240 + x) * 4;
            fb.set_pixel(
                x as u32,
                y as u32,
                Rgba::new(bg[o], bg[o + 1], bg[o + 2], bg[o + 3]),
            );
        }
    }
    // The header's window (window 2 at (1,1) 9x2) and the list's (window 0 at
    // (11,1) 18x14), then the description's (window 1 at (5,16) 25x4).
    fill_rect(fb, 8, 8, 72, 16, FILL);
    fill_rect(fb, 88, 8, 144, 112, FILL);
    fill_rect(fb, 40, 128, 200, 32, FILL);
    // The header: `PrintBerryPouchHeaderCentered` prints it at `slack / 2`
    // (`slack = 72 - GetStringWidth(FONT_NORMAL_COPY_1, …)`) and y 1.
    let title = "BERRY POUCH";
    let width: i32 = firered_data::font::LatinFont::expand_codes(title)
        .iter()
        .map(|c| firered_data::font::LatinFont::width(*c) as i32)
        .sum();
    battle::draw_text_shadow_ls(fb, 8 + (72 - width) / 2, 9, title, INK, SHADOW, 0);
    // The list (window 0 at (11,1) 18x14).
    let (default_start, rows) = screen.scroll_window();
    let start = scroll.unwrap_or(default_start);
    for (i, (name, count)) in screen.rows.iter().enumerate().skip(start).take(rows) {
        let y = 10 + (i - start) as i32 * 16;
        if i == screen.cursor {
            // `ListMenuDrawCursor` case 0: `gText_SelectorArrow2` (the font's
            // own ▶, code 0xEF) at `cursor_X` 1 with the row's own y.
            battle::draw_text_shadow_ls(fb, 89, y, "▶", INK, SHADOW, 0);
        }
        draw_row(fb, db, name, y);
        // `BerryPouchItemPrintFunc` prints "×{STR_VAR_1}" (the amount right
        // aligned over three digits) in the small font at window x 110.
        battle::draw_text_small(fb, 198, y, &format!("×{:>3}", count), INK, SHADOW);
    }
    // …and the trailing CLOSE row (`gText_Close`), the list's own last label.
    let close_row = screen.rows.len();
    if close_row >= start && close_row < start + rows {
        let y = 10 + (close_row - start) as i32 * 16;
        if screen.cursor == close_row {
            battle::draw_text_shadow_ls(fb, 89, y, "▶", INK, SHADOW, 0);
        }
        battle::draw_text_shadow_ls(fb, 97, y, "CLOSE", INK, SHADOW, 0);
    }
    // The scroll arrows (`CreateScrollIndicatorArrows_BerryPouchList`: a 16x16
    // pair centred x 160 at y 8 / 120 — the art at (152, 0) and (152, 112) —
    // hidden at the list's head and its end, bobbing on the ROM's own sine).
    // `numItems - maxShowed + 1` in the ROM's signed arithmetic: a pouch that
    // already fits gets 0 (both arrows hidden, their offsets equal).
    let fully_down =
        (screen.rows.len() as i32 - screen.max_showed() as i32 + 1).max(0) as usize;
    if start > 0 {
        battle::draw_scroll_arrow(fb, 152, 0, 2, frame, 1);
    }
    if start < fully_down {
        battle::draw_scroll_arrow(fb, 152, 112, 3, frame, -1);
    }
    // The description window (window 1 at (5,16) 25x4), its text at (0,2) on
    // the printer's own letterSpacing 2.
    for (i, line) in screen.description.split('\n').take(2).enumerate() {
        battle::draw_text_shadow_ls(fb, 40, 130 + i as i32 * 14, line, INK, SHADOW, 2);
    }
    // The A menu, the toss flow's own windows and the item messages sit over
    // the list (BG2, whose priority 0 keeps them in front of everything).
    if let Some(row) = screen.menu {
        draw_menu(fb, row);
    }
    if let Some(msg) = &screen.message {
        if let Some((name, _)) = screen.rows.get(screen.cursor) {
            draw_message(fb, db, msg, name);
        }
    }
    if let Some(qty) = screen.quantity {
        // `InitTossQuantitySelectUI` + `PrintxQuantityOnWindow(0, qty, 3)`: the
        // amount in the small font at the window's (4, 10), leading zeros over
        // three digits.
        draw_variable_window(fb, 0);
        let (x, y, ..) = VARIABLE_WINDOWS[0];
        battle::draw_text_small(fb, x + 4, y + 10, &format!("×{:03}", qty), INK, SHADOW);
        // `CreateScrollIndicatorArrows_TossQuantity`: a pair centred x 212 at
        // y 120 / 152 — the art at (204, 112) and (204, 144), both bobbing on
        // the same clock.
        battle::draw_scroll_arrow(fb, 204, 112, 2, frame, 1);
        battle::draw_scroll_arrow(fb, 204, 144, 3, frame, -1);
    }
    if let Some(yes) = screen.yes_no {
        // `sWindowTemplates_Variable[3]`: the toss YES/NO in the user frame.
        draw_variable_window(fb, 3);
        let (x, y, ..) = VARIABLE_WINDOWS[3];
        let labels = ["YES", "NO"];
        for (i, label) in labels.iter().enumerate() {
            battle::draw_text_shadow_ls(fb, x + 12, y + 2 + i as i32 * 16, label, INK, SHADOW, 0);
        }
        let row = y + 2 + if yes { 0 } else { 16 };
        battle::draw_text_shadow_ls(fb, x + 1, row, "▶", INK, SHADOW, 0);
    }
    // The pouch sprite (`CreateBerryPouchSprite` at (40, 76); its 64x64 has
    // index 0 transparent) rides the OAM layer, so it covers the windows.
    // `StartBerryPouchSpriteWobbleAnim` turns it around its own centre on every
    // cursor move, so the blit samples the art back through that rotation.
    let pouch = firered_data::berry_pouch::pouch();
    let angle = wobble_angle(wobble);
    let (sin, cos) = if angle == 0 {
        (0.0f32, 1.0f32)
    } else {
        let rad = angle as f32 * (std::f32::consts::TAU / 256.0);
        (rad.sin(), rad.cos())
    };
    const C: f32 = 32.0;
    for y in 0..64usize {
        for x in 0..64usize {
            let (sx, sy) = if angle == 0 {
                (x as i32, y as i32)
            } else {
                let (dx, dy) = (x as f32 - C, y as f32 - C);
                (
                    (dx * cos + dy * sin + C).round() as i32,
                    (-dx * sin + dy * cos + C).round() as i32,
                )
            };
            if !(0..64).contains(&sx) || !(0..64).contains(&sy) {
                continue;
            }
            let o = (sy as usize * 64 + sx as usize) * 4;
            if pouch[o + 3] == 0 {
                continue;
            }
            fb.set_pixel(
                (40 + x) as u32,
                (76 + y) as u32,
                Rgba::new(pouch[o], pouch[o + 1], pouch[o + 2], 255),
            );
        }
    }
}

/// One row's label, `GetBerryNameAndIndexForMenu`'s own composite string:
/// `{FONT_SMALL}{NO}{CLEAR 0x01}` then the two-digit berry number, a space and
/// the name in `{FONT_NORMAL}` — every break the printer makes is a pen
/// advance, so each piece is drawn at the x the previous one ended on.
fn draw_row(fb: &mut FrameBuffer, db: &firered_data::ItemDb, name: &str, y: i32) {
    let pen = draw_row_label(fb, db, name, 97, y);
    let _ = pen;
}

/// The same label from a given pen position: returns the x it ended on (the
/// message windows paste the whole row into their own sentences).
fn draw_row_label(
    fb: &mut FrameBuffer,
    db: &firered_data::ItemDb,
    name: &str,
    x: i32,
    y: i32,
) -> i32 {
    use firered_data::{SmallFont, NO_GLYPH};
    let mut pen = x;
    battle::draw_glyph_small(fb, pen, y, NO_GLYPH, INK, SHADOW);
    pen += SmallFont::width(NO_GLYPH) as i32 + 1; // {CLEAR 0x01}'s single pixel
    let number = db
        .index_of(name)
        .map(|id| format!("{:02}", id.saturating_sub(133) + 1))
        .unwrap_or_default();
    battle::draw_text_small(fb, pen, y, &number, INK, SHADOW);
    pen += number
        .chars()
        .filter_map(SmallFont::code_char)
        .map(|c| SmallFont::width(c) as i32)
        .sum::<i32>();
    pen += SmallFont::width(SmallFont::code_char(' ').unwrap_or(0)) as i32;
    let name = db.display_name(name);
    battle::draw_text_shadow_ls(fb, pen, y, &name, INK, SHADOW, 0);
    pen + firered_data::font::LatinFont::expand_codes(&name)
        .iter()
        .map(|c| firered_data::font::LatinFont::width(*c) as i32)
        .sum::<i32>()
}

/// The A menu's four rows (`sContextMenuActions` through
/// `sOptions_UseGiveTossExit`), the ▶ at the window's (0, 2) and the labels at
/// its (8, 2) — sixteen pixels a row (`AddItemMenuActionTextPrinters` +
/// `Menu_InitCursor`).
pub(crate) const MENU_ROWS: [&str; 4] = ["USE", "GIVE", "TOSS", "EXIT"];

/// The menu window (`sWindowTemplates_Variable[13]`, the user frame).
fn draw_menu(fb: &mut FrameBuffer, cursor: usize) {
    draw_variable_window(fb, 13);
    let (x, y, ..) = VARIABLE_WINDOWS[13];
    for (i, label) in MENU_ROWS.iter().enumerate() {
        let row = y + 2 + i as i32 * 16;
        battle::draw_text_shadow_ls(fb, x + 8, row, label, INK, SHADOW, 0);
        if i == cursor {
            // The cursor is the font's own ▶ at the window's x 0.
            battle::draw_text_shadow_ls(fb, x, row, "▶", INK, SHADOW, 0);
        }
    }
}

/// One of the flow's message windows with its own lines.
fn draw_message(fb: &mut FrameBuffer, db: &firered_data::ItemDb, msg: &PouchMessage, name: &str) {
    draw_variable_window(fb, msg.window);
    let (x, y, ..) = VARIABLE_WINDOWS[msg.window];
    // `BerryPouchPrint(…, 0, 2, 1, 2, …)`: the text sits at the window's (0, 2)
    // on the printer's own letterSpacing 1 and this screen's lineSpacing 2, so
    // the second line lands 16 px down.
    for (i, line) in msg.lines.iter().enumerate() {
        let row = y + 2 + i as i32 * 16;
        let mut pen = x;
        for piece in line {
            match piece {
                PouchPiece::Text(t) => {
                    battle::draw_text_shadow_ls(fb, pen, row, t, INK, SHADOW, 1);
                    pen += text_width(t, 1);
                }
                PouchPiece::Label => pen = draw_row_label(fb, db, name, pen, row),
            }
        }
    }
}

/// A run's own advance in the normal font at `spacing` (`GetStringWidth`).
fn text_width(s: &str, spacing: i32) -> i32 {
    let n = firered_data::font::LatinFont::expand_codes(s).len() as i32;
    firered_data::font::LatinFont::expand_codes(s)
        .iter()
        .map(|c| firered_data::font::LatinFont::width(*c) as i32)
        .sum::<i32>()
        + spacing * n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(n: usize) -> Vec<(String, u16)> {
        (0..n)
            .map(|i| (format!("BERRY{i}"), (i + 1) as u16))
            .collect()
    }

    fn frame() -> FrameBuffer {
        FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::new(0, 0, 0, 255),
        )
    }

    fn ink_diff(a: &FrameBuffer, b: &FrameBuffer, x: usize, y: usize) -> usize {
        let mut n = 0;
        for dy in 0..10 {
            for dx in 0..16 {
                let i = ((y + dy) * 240 + x + dx) * 4;
                if a.data[i..i + 4] != b.data[i..i + 4] {
                    n += 1;
                }
            }
        }
        n
    }

    /// The list's own window (`SortAndCountBerries`' `min(numItems + 1, 7)`) and
    /// its two arrow slots, told apart by comparing frames whose sine clock
    /// differs (the background and the rows do not move).
    #[test]
    fn the_list_window_and_arrows_follow_the_decomp() {
        let many = rows(8);
        let head = PouchScreen::plain(&many, 0);
        assert_eq!(head.max_showed(), 7);
        assert_eq!(head.scroll_window(), (0, 7));
        let scrolled = PouchScreen::plain(&many, 8);
        assert_eq!(scrolled.scroll_window(), (2, 7));
        let few = rows(3);
        let short = PouchScreen::plain(&few, 0);
        assert_eq!(short.max_showed(), 4, "numItems + 1 when under seven");
        assert_eq!(short.scroll_window(), (0, 4));
        // The bottom arrow only shows while the list can still scroll.
        let (mut a, mut b) = (frame(), frame());
        draw(&mut a, &head, 0, 0);
        // Frame 8 puts the sine at index 64 (its peak), a 2-px bob.
        draw(&mut b, &head, 8, 0);
        assert!(ink_diff(&a, &b, 152, 112) > 0, "the bottom arrow is up");
        assert_eq!(ink_diff(&a, &b, 152, 0), 0, "no top arrow at the head");
        let (mut c, mut d) = (frame(), frame());
        draw(&mut c, &short, 0, 0);
        draw(&mut d, &short, 8, 0);
        assert_eq!(ink_diff(&c, &d, 152, 112), 0, "no arrow on a short list");
    }

    /// The wobble's own twelve frames (`sSpriteAffineAnim_Wobble`'s set-then-
    /// accumulate angles, docs/GAP_ANALYSIS.md).
    #[test]
    fn the_pouch_wobble_follows_the_roms_affine_table() {
        let want: Vec<i32> = (0..12).map(wobble_angle).collect();
        assert_eq!(want, vec![-2, -2, 0, 0, 0, 0, -2, -2, -2, -2, 0, 0]);
        assert_eq!(wobble_angle(12), 0, "the anim ends where it started");
        assert_eq!(wobble_angle(400), 0, "a finished wobble stays at rest");
    }

    /// A wobbling frame is what the screen blits (the sprite's own art moved).
    #[test]
    fn the_wobble_turns_the_sprite() {
        let few = rows(2);
        let short = PouchScreen::plain(&few, 0);
        let sprite_diff = |a: &FrameBuffer, b: &FrameBuffer| {
            let mut n = 0;
            for y in 76..140 {
                for x in 40..104 {
                    let i = (y * 240 + x) * 4;
                    if a.data[i..i + 4] != b.data[i..i + 4] {
                        n += 1;
                    }
                }
            }
            n
        };
        let (mut a, mut b) = (frame(), frame());
        draw(&mut a, &short, 0, 2); // the wobble's own rest frame
        draw(&mut b, &short, 0, 1); // …and its tilted one
        assert!(sprite_diff(&a, &b) > 0, "the wobbling frame turns the sprite");
        let (mut c, mut d) = (frame(), frame());
        draw(&mut c, &short, 0, 12); // past the anim: at rest
        draw(&mut d, &short, 0, 2); // the anim's own rest frames
        assert_eq!(sprite_diff(&c, &d), 0, "settled again");
    }

    /// The three windows fill with `gStandardMenuPalette`'s entry 0 and the
    /// rows lay out the way the composite string's own pen advances do — the
    /// {NO} ligature keeps the name clear of the quantity's column at 198.
    #[test]
    fn the_windows_fill_and_the_rows_advance_like_the_printer() {
        let many = rows(8);
        let head = PouchScreen::plain(&many, 0);
        let mut fb = frame();
        draw(&mut fb, &head, 0, 0);
        let px = |x: usize, y: usize| {
            let i = (y * 240 + x) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        assert_eq!(px(120, 60), [0xFF, 0xFF, 0xFF], "the list window's fill");
        assert_eq!(px(40, 140), [0xFF, 0xFF, 0xFF], "the description window's fill");
        assert_eq!(px(40, 10), [0xFF, 0xFF, 0xFF], "the header window's fill");
        // The art's own frames stay outside the windows: the list's box border
        // at x 86..87 and the header's at y 4..7.
        assert_ne!(px(87, 60), [0xFF, 0xFF, 0xFF], "the frame is not painted over");
        assert_ne!(px(40, 5), [0xFF, 0xFF, 0xFF]);
        // The rows start at 97 ({NO} = the small font's 8-px ligature + the
        // clear's single pixel) and the longest berry name still ends clear of
        // the quantity's own column at 198 (`PERSIM BERRY` is the widest).
        let digits = 2 * firered_data::SmallFont::width(
            firered_data::SmallFont::code_char('0').unwrap(),
        );
        let name_x = 97 + firered_data::SmallFont::width(firered_data::NO_GLYPH) as i32 + 1
            + digits as i32
            + firered_data::SmallFont::width(firered_data::SmallFont::code_char(' ').unwrap())
                as i32;
        assert_eq!(name_x, 97 + 8 + 1 + 10 + 5, "the name column");
        let widest: i32 = firered_data::LatinFont::expand_codes("PERSIM BERRY")
            .iter()
            .map(|c| firered_data::LatinFont::width(*c) as i32)
            .sum();
        assert!(name_x + widest < 198, "the name clears the quantity column");
        // The literal "No." the small font spells out is wider than the
        // ligature, which is why the row prints the escape.
        let literal: i32 = "No."
            .chars()
            .filter_map(firered_data::SmallFont::code_char)
            .map(|c| firered_data::SmallFont::width(c) as i32)
            .sum();
        assert!(literal > firered_data::SmallFont::width(firered_data::NO_GLYPH) as i32);
    }
}
