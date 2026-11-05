//! The move-relearner / learn-move screen (src/learn_move.c): the tiered
//! plate background, the relearnable-move list on the right, the selected
//! move's info chips and description on the left, and the script's message
//! box at the bottom.
//!
//! Geometry comes from the decomp's own tables: `sWindowTemplates` places
//! the list at (19,1) 10x12 tiles — (152, 8) 80x96 — with `ListMenu`'s
//! 14-px rows, the description window at (2,6) 15x8 — (16, 48), its text at
//! the window's (1,0) — and the message window at (2,15) 26x4 — (16, 120)
//! with the text at (0,2). The info chips are `sMenuInfoIcons`'s slices of
//! menu_info.png, blitted at the same coordinates `LoadMoveInfoUI` and
//! `PrintMoveInfo` use.

use crate::battle;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::TextWindow;

pub(crate) mod list;
pub(crate) mod flow;

const TILE: i32 = 8;

/// One chip of the sheet: `sMenuInfoIcons` gives the tile offset and the
/// pixel size.
fn blit_chip(fb: &mut FrameBuffer, tiles: &[u8], pal: &[u8], offset: usize, w: i32, h: i32, x: i32, y: i32) {
    for py in 0..h {
        for px in 0..w {
            // The sheet is 128 px wide (16 tiles a row) and the asset is one
            // byte per pixel (64 a tile), like every other extracted sheet.
            const SHEET_TILES_PER_ROW: i32 = 16;
            let tile = (offset as i32
                + (py / TILE) * SHEET_TILES_PER_ROW
                + px / TILE) as usize;
            let at = tile * 64 + ((py % TILE) * TILE + (px % TILE)) as usize;
            let Some(&nibble) = tiles.get(at) else { continue };
            let nibble = nibble as usize;
            if nibble == 0 {
                continue;
            }
            let o = nibble * 4;
            if o + 3 >= pal.len() {
                continue;
            }
            let (dx, dy) = (x + px, y + py);
            if (0..240).contains(&dx) && (0..160).contains(&dy) {
                fb.set_pixel(
                    dx as u32,
                    dy as u32,
                    Rgba::new(pal[o], pal[o + 1], pal[o + 2], 255),
                );
            }
        }
    }
}

/// One 16x8 scroll indicator at `(x, y)` (the sheet's tiles 4-5 down / 6-7 up).
fn blit_indicator(fb: &mut FrameBuffer, up: bool, x: i32, y: i32) {
    let px = firered_data::learn_move::scroll_indicator(up);
    for row in 0..8i32 {
        for col in 0..16i32 {
            let o = ((row * 16 + col) * 4) as usize;
            if px[o + 3] == 0 {
                continue;
            }
            let (dx, dy) = (x + col, y + row);
            if (0..240).contains(&dx) && (0..160).contains(&dy) {
                fb.set_pixel(dx as u32, dy as u32, Rgba::new(px[o], px[o + 1], px[o + 2], 255));
            }
        }
    }
}

/// What the screen prints: the list rows, the cursor and the selected move's
/// own figures.
pub struct LearnMoveScreen<'a> {
    /// Relearnable moves; the renderer appends the original CANCEL row.
    pub rows: &'a [String],
    pub cursor: usize,
    /// ListMenu.cursorPos, retained independently of its visible row.
    pub scroll: usize,
    /// The selected move's name (None on the CANCEL row).
    pub move_name: Option<&'a str>,
    /// Its type id (255 = none), power, accuracy and PP.
    pub type_id: u8,
    pub power: u16,
    pub accuracy: u16,
    pub pp: u16,
    /// Its description (`gMoveDescriptionPointers`), with the game's `\n`s.
    pub description: &'a str,
    /// The script's message line.
    pub message: &'a str,
    /// Frame counter (`SpriteCB_ListMenuScrollIndicators`' data[1]); the
    /// renderer multiplies by ten once to obtain the sine-table phase.
    pub phase: u8,
    /// A live YES/NO row over the screen (`sMoveRelearnerYesNoMenuTemplate` at
    /// (21,8) = (168,64) 48x32): the options and the cursor's row.
    pub choice: Option<(Vec<String>, usize)>,
}

fn draw_background(fb: &mut FrameBuffer) {
    let bg = firered_data::learn_move::tiles();
    let pal = firered_data::learn_move::palette();
    let map = firered_data::learn_move::map();
    for row in 0..20 {
        for col in 0..30 {
            let e = ((row * 32 + col) * 2) as usize;
            let entry = u16::from_le_bytes([map[e], map[e + 1]]);
            let idx = (entry & 0x3FF) as usize;
            let (hflip, vflip) = (entry & 0x400 != 0, entry & 0x800 != 0);
            for y in 0..TILE {
                for x in 0..TILE {
                    let gx = if hflip { TILE - 1 - x } else { x };
                    let gy = if vflip { TILE - 1 - y } else { y };
                    let nibble = bg[idx * 64 + (gy * TILE + gx) as usize] as usize;
                    let o = nibble * 4;
                    let (px, py) = (col * TILE + x, row * TILE + y);
                    fb.set_pixel(
                        px as u32,
                        py as u32,
                        Rgba::new(pal[o], pal[o + 1], pal[o + 2], 255),
                    );
                }
            }
        }
    }
}

fn window_text(window: &mut TextWindow, x: u8, y: u8, text: &str) {
    // The list's FONT_NORMAL and the prompts' FONT_NORMAL_COPY_2 use the
    // same original glyphs. Keep window clipping and palette indices.
    let raw = firered_data::quest_log::text::encode_name(text);
    crate::mailbox_render::paint(window, &raw, x, y, 1, 1)
        .expect("relearner menu glyphs");
}

pub(crate) fn draw_window(fb: &mut FrameBuffer, window: &TextWindow, x: i32, y: i32) {
    battle::draw_user_window(fb, x, y, window.width() as i32, window.height() as i32);
    for py in 0..window.height() {
        for px in 0..window.width() {
            let c = firered_data::text_codes::WINDOW_PALETTE[usize::from(window.at(px, py))];
            fb.set_pixel((x + px as i32) as u32, (y + py as i32) as u32,
                Rgba::rgb(c[0], c[1], c[2]));
        }
    }
}

pub(crate) fn draw_base(fb: &mut FrameBuffer, screen: &LearnMoveScreen) {
    draw_background(fb);
    // The info chips (`sMenuInfoIcons`): the type chip and the four labels
    // with the values beside them (`LoadMoveInfoUI` / `PrintMoveInfo`).
    let chips = firered_data::learn_move::menu_info::tiles();
    // `MoveRelearnerLoadBgGfx` loads `ListMenuLoadStdPalAt(BG_PLT_ID(13), 1)`
    // — palId 1 is `gMenuInfoElements2_Pal`, the one every chip in this
    // screen's windows 0-2 draws with (white on the chips' dark plates).
    let chip_pal = firered_data::learn_move::menu_info::pal2();
    blit_chip(fb, chips, chip_pal, 0xA8, 40, 12, 1, 4); // TYPE, window 0
    // PrintMoveInfo uses window 2 at tile (5,0), with this same palette13.
    if let Some(offset) = screen.move_name.and_then(|_|
        firered_data::learn_move::menu_info::type_tile_offset(usize::from(screen.type_id))) {
        blit_chip(fb, chips, chip_pal, offset, 32, 12, 41, 4);
    }
    blit_chip(fb, chips, chip_pal, 0xE0, 40, 12, 1, 19); // PP
    blit_chip(fb, chips, chip_pal, 0xE8, 40, 12, 1, 34); // EFFECT
    blit_chip(fb, chips, chip_pal, 0xC0, 40, 12, 80, 4); // POWER
    blit_chip(fb, chips, chip_pal, 0xC8, 40, 12, 80, 19); // ACCURACY
    let ink = Rgba::new(0x58, 0x58, 0x58, 255);
    let shadow = Rgba::new(0xD6, 0xD6, 0xCE, 255);
    let value = |fb: &mut FrameBuffer, x: i32, y: i32, text: &str| {
        battle::draw_text_shadow_ls(fb, x, y, text, ink, shadow, 0);
    };
    if screen.move_name.is_some() {
        if screen.power < 2 {
            value(fb, 121, 4, "---");
        } else {
            value(fb, 121, 4, &format!("{:>3}", screen.power));
        }
        if screen.accuracy == 0 {
            value(fb, 121, 18, "---");
        } else {
            value(fb, 121, 18, &format!("{:>3}", screen.accuracy));
        }
        value(fb, 42, 18, &format!("{}", screen.pp));
        // The description (window 5 at (16, 48), its text at (1, 0)).
        for (i, line) in screen.description.split('\n').take(4).enumerate() {
            value(fb, 17, 48 + i as i32 * 14, line);
        }
    }
    // The list (window 6 at (152, 8)): `sMoveRelearnerListMenuTemplate`'s own
    // metrics — maxShowed 7, upText_Y 0, item_X 8, cursor_X 0, letterSpacing 1
    // and `itemVerticalPadding` 0 (so FONT_NORMAL's maxLetterHeight, 14, is
    // the whole row pitch).
    const VISIBLE: usize = list::VISIBLE_ROWS as usize;
    let start = screen.scroll;
    let mut list_window = TextWindow::new(80, 96, 1);
    for (i, row) in screen.rows.iter().enumerate().skip(start).take(VISIBLE) {
        let y = ((i - start) * 14) as u8;
        if i == screen.cursor {
            crate::mailbox_render::paint(&mut list_window, &[0xef, 255], 0, y, 1, 0)
                .expect("original list cursor");
        }
        // The list carries engine identifiers; the ROM's own names print
        // here (`gMoveNames`), so `TAIL WHIP` does not come out `TAILWHIP`.
        window_text(&mut list_window, 8, y, battle::move_label(row));
    }
    // The two scroll indicators (`SpawnListMenuScrollIndicatorSprites`: 16x8
    // sprites at (200, 4) and (200, 108), i.e. the art at (192, 0) and
    // (192, 104)) — shown only once more than six moves are learnable, the top
    // one tucked away at the list's head and the bottom one at
    // `numLearnableMoves - 6` (`MoveRelearnerMenuHandleInput`), each riding
    // `Sin((data[1] * 10) & 0xFF, 1)` at ±1 px.
    // …and the trailing CANCEL row the list's build appends
    // (`gFameCheckerText_Cancel`, index 0xFE) — no indicator concerns of its
    // own, it just sits after the moves.
    let cancel_row = screen.rows.len();
    if cancel_row >= start && cancel_row < start + VISIBLE {
        let y = ((cancel_row - start) * 14) as u8;
        if screen.cursor == cancel_row {
            crate::mailbox_render::paint(&mut list_window, &[0xef, 255], 0, y, 1, 0)
                .expect("original list cursor");
        }
        window_text(&mut list_window, 8, y, "CANCEL");
    }
    draw_window(fb, &list_window, 152, 8);
    battle::draw_user_window(fb, 16, 120, 208, 32);
}

pub(crate) fn draw_indicators(fb: &mut FrameBuffer, phase: u8, show_down: bool) {
    if show_down {
        blit_indicator(fb, false, 192, 104 + battle::sin_scaled(phase.wrapping_mul(10), 1));
    }
}

pub fn draw(fb: &mut FrameBuffer, screen: &LearnMoveScreen) {
    draw_base(fb, screen);
    let (up_indicator, down_indicator) = screen.indicators();
    if up_indicator || down_indicator {
        let bob = |up: bool| -> i32 {
            let sine = screen.phase.wrapping_mul(10);
            let v = battle::sin_scaled(sine, 1);
            if up { -v } else { v }
        };
        if up_indicator {
            blit_indicator(fb, true, 192, bob(true));
        }
        if down_indicator {
            blit_indicator(fb, false, 192, 104 + bob(false));
        }
    }
    // The script's message box (window 7 at (16, 120), its text at (0, 2)).
    let mut message_window = TextWindow::new(208, 32, 1);
    for (i, line) in screen.message.split('\n').take(2).enumerate() {
        window_text(&mut message_window, 0, 2 + i as u8 * 15, line);
    }
    draw_window(fb, &message_window, 16, 120);
    // …and the YES/NO row the flow may be asking for, at this screen's own
    // window (21,8).
    if let Some((choices, cursor)) = &screen.choice {
        let mut window = TextWindow::new(48, 32, 1);
        for (row, text) in choices.iter().take(2).enumerate() {
            window_text(&mut window, 8, 2 + row as u8 * 14, text);
        }
        crate::mailbox_render::paint(&mut window, &[0xef, 255], 0, 2 + *cursor as u8 * 14, 1, 0)
            .expect("original YES/NO cursor");
        draw_window(fb, &window, 168, 64);
    }
}

impl LearnMoveScreen<'_> {
    /// Which of the two scroll indicators are up
    /// (`MoveRelearnerMenuHandleInput`): only once the list runs past six
    /// entries — the learnable moves *plus* the CANCEL row its build appends
    /// (`MoveRelearnerInitListMenuBuffersEtc` increments `numLearnableMoves`
    /// for it) — and then only the bottom one: the ROM zeroes
    /// `scrollPositionMaybe` in `InitMoveRelearnerStateVariables` and never
    /// writes it again, so the top indicator's own `== 0` test always hides it.
    fn indicators(&self) -> (bool, bool) {
        (false, self.rows.len() + 1 > 6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The screen's rows: the learnable moves only — the renderer appends the
    /// CANCEL row the ROM's list build adds.
    fn rows(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("MOVE{i}")).collect()
    }

    fn screen(rows: &[String], cursor: usize, phase: u8) -> LearnMoveScreen<'_> {
        LearnMoveScreen {
            rows,
            cursor,
            scroll: 0,
            move_name: None,
            type_id: 255,
            power: 0,
            accuracy: 0,
            pp: 0,
            description: "",
            message: "",
            phase,
            choice: None,
        }
    }

    fn frame() -> FrameBuffer {
        FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::new(0, 0, 0, 255),
        )
    }

    /// Ink changes at `(x, y)`..`(x+16, y+9)` between two frames.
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

    /// The indicators' visibility rule (`MoveRelearnerMenuHandleInput`) and
    /// their slots: the two 16x8 sprites at (200, 4) / (200, 108) with the art
    /// at (192, 0) / (192, 104). Two frames a sine quarter apart bob the
    /// sprites ±1 px, so comparing them shows ink exactly where an indicator
    /// is up (the list's own text does not move).
    #[test]
    fn scroll_indicator_rides_the_decomps_slot() {
        // Nine entries (eight moves + the appended CANCEL) is past the six-entry
        // threshold; five is not.
        let eight = rows(8);
        let head_a = screen(&eight, 0, 0);
        // Phase 16 puts the sine at index 160 (−181/256), i.e. a 1-px bob.
        let head_b = screen(&eight, 0, 16);
        let (mut fa, mut fb) = (frame(), frame());
        draw(&mut fa, &head_a);
        draw(&mut fb, &head_b);
        assert_eq!(head_a.indicators(), (false, true));
        assert_eq!(ink_diff(&fa, &fb, 192, 0), 0, "the top indicator stays down");
        assert!(ink_diff(&fa, &fb, 192, 104) > 0, "the bottom indicator is up");
        let five = rows(5);
        let short = screen(&five, 0, 0);
        assert_eq!(short.indicators(), (false, false));
        let mut fe = frame();
        draw(&mut fe, &short);
        let mut ff = frame();
        draw(&mut ff, &screen(&five, 0, 16));
        assert_eq!(ink_diff(&fe, &ff, 192, 104), 0, "no indicator on a short list");
    }

    /// M858: the list prints the ROM's own move names (`gMoveNames`), not the
    /// engine's identifiers — the font has no glyph for `_`, so `TAIL_WHIP`
    /// used to come out `TAILWHIP`.  Rendering the row from the identifier is
    /// the same picture as rendering it from the printed name, and two
    /// different names still render differently.
    #[test]
    fn the_list_prints_the_roms_move_names() {
        /// The first row's own ink: how many pixels it covers and how far
        /// right it reaches (the row sits at (160, 8), FONT_NORMAL's 14-px
        /// pitch).
        fn row_ink(name: &str) -> (usize, usize) {
            let mut fb = frame();
            draw(&mut fb, &screen(&[name.to_string()], 0, 0));
            let (mut n, mut last) = (0usize, 0usize);
            for y in 8..18usize {
                for x in 160..240usize {
                    let i = (y * 240 + x) * 4;
                    if fb.data[i..i + 4] == [99, 99, 99, 255] {
                        n += 1;
                        last = last.max(x);
                    }
                }
            }
            (n, last)
        }
        for (identifier, printed) in [
            ("TAIL_WHIP", "TAIL WHIP"),
            ("CONVERSION_2", "CONVERSION 2"),
            ("DOUBLE_EDGE", "DOUBLE-EDGE"),
            ("SAND_ATTACK", "SAND-ATTACK"),
            ("WILL_O_WISP", "WILL-O-WISP"),
        ] {
            assert_eq!(row_ink(identifier), row_ink(printed), "{identifier}");
        }
        assert_ne!(row_ink("TAIL_WHIP"), row_ink("TAILXWHIP"), "different names");
    }
}
