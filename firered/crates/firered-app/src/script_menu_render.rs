//! Vertical script menus: native user-frame BG14 and clipped BG15 text.
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{LatinFont, SmallFont, TextWindow};

pub(crate) struct Row<'a> {
    pub label: &'a str,
    pub small_label: bool,
    pub clear_to: i32,
    pub tail: &'a str,
}

fn put_codes(window: &mut TextWindow, x: i32, y: i32, codes: &[u16], small: bool) -> i32 {
    let mut pen = x;
    for &code in codes {
        let width = if small { SmallFont::width(code) } else { LatinFont::width(code) };
        window.put_glyph(pen, y, width, if small { 13 } else { 14 }, 2, 1, 3,
                         |gx, gy| if small { SmallFont::shade(code, gx, gy) }
                                  else { LatinFont::shade(code, gx, gy) });
        // RenderText's English branch ignores Japanese letter spacing.
        pen += width as i32;
    }
    pen
}

/// The caller supplies CreateWindowFromRect's CONTENT rectangle, including
/// its +1/+1 tile offset. The original std-menu border uses user frame tiles
/// 0x214/palette14; money.c's fixed std frame 0x21D/palette13 is different.
pub(crate) fn draw_vertical(fb: &mut FrameBuffer, wx: i32, wy: i32, ww: i32, wh: i32,
                           rows: &[Row<'_>], cursor: usize) {
    draw_vertical_with_pitch(fb, wx, wy, ww, wh, rows, cursor, 14);
}

/// PrintTextArray/Menu_InitCursor share the caller's row pitch.
pub(crate) fn draw_vertical_with_pitch(fb: &mut FrameBuffer, wx: i32, wy: i32, ww: i32, wh: i32,
                                      rows: &[Row<'_>], cursor: usize, pitch: i32) {
    crate::battle::draw_user_window(fb, wx, wy, ww, wh);
    let mut window = TextWindow::new(ww.max(0) as usize, wh.max(0) as usize, 1);
    for (index, row) in rows.iter().enumerate() {
        let y = 2 + index as i32 * pitch;
        let end = put_codes(&mut window, 8, y, &LatinFont::expand_codes(row.label), row.small_label);
        if !row.tail.is_empty() {
            let tail_x = end.max(8 + row.clear_to);
            put_codes(&mut window, tail_x, y, &LatinFont::expand_codes(row.tail), true);
        }
    }
    if cursor < rows.len() {
        // gText_SelectorArrow2 = native CHAR_BLACK_TRIANGLE_RIGHT EF. A
        // font glyph has its own shadow/background, unlike an approximate
        // software triangle. Menu_InitCursor runs after printing all rows.
        put_codes(&mut window, 0, 2 + cursor as i32 * pitch, &[0xef], false);
    }
    blit_window(fb, &window, wx, wy);
}

fn blit_window(fb: &mut FrameBuffer, window: &TextWindow, wx: i32, wy: i32) {
    for y in 0..window.height() {
        for x in 0..window.width() {
            let color = firered_data::text_codes::WINDOW_PALETTE[window.at(x, y) as usize];
            fb.set_pixel((wx + x as i32) as u32, (wy + y as i32) as u32,
                         Rgba::rgb(color[0], color[1], color[2]));
        }
    }
}

/// ListMenuPrintEntries/DrawCursor use FONT_NORMAL, a14px pitch and origin0.
/// Keep encoded CLEAR_TO and FONT_SMALL in the same printer as the item name.
fn script_list_window(width: usize, height: usize, rows: &[&[u8]], cursor: usize) -> TextWindow {
    let mut window = TextWindow::new(width, height, 1);
    for (row, raw) in rows.iter().enumerate() {
        crate::native_menu_text::walk_text(raw, 2, [1, 2, 3], |x, y, color| {
            window.set(8 + x, row as i32 * 14 + y, color);
        }).expect("admitted original script-list label");
    }
    if cursor < rows.len() {
        crate::native_menu_text::walk_text(&[0xef, 0xff], 2, [1, 2, 3], |x, y, color| {
            window.set(x, cursor as i32 * 14 + y, color);
        }).expect("original list cursor glyph");
    }
    window
}

pub(crate) fn draw_script_list(fb: &mut FrameBuffer, wx: i32, wy: i32, ww: i32, wh: i32,
                              rows: &[&[u8]], cursor: usize) {
    // SetStdWindowBorderStyle loads the player's frame at tile0x214/pal14;
    // the window's own text pixels use palette15 with indices1/2/3.
    crate::battle::draw_user_window(fb, wx, wy, ww, wh);
    let window = script_list_window(ww as usize, wh as usize, rows, cursor);
    blit_window(fb, &window, wx, wy);
}

const ELEVATOR_FLOOR_LABELS: [&str;16] = [
    "gText_B4F","gText_B3F","gText_B2F","gText_B1F","gText_1F","gText_2F",
    "gText_3F","gText_4F","gText_5F","gText_6F","gText_7F","gText_8F",
    "gText_9F","gText_10F","gText_11F","gText_Rooftop",
];
fn elevator_floor_window(floor: u16) -> TextWindow {
    let source = firered_data::field_text_native::source;
    let now = source("gText_NowOn").expect("original elevator heading");
    let label = source(ELEVATOR_FLOOR_LABELS.get(usize::from(floor)).unwrap_or(&"gText_1F"))
        .expect("original elevator floor name");
    let mut window = TextWindow::new(56,32,1);
    crate::native_menu_text::walk_text(now,2,[1,2,3],|x,y,c|window.set(x,2+y,c))
        .expect("original elevator heading printer");
    let left = 56-crate::help_render::string_width(2,label);
    crate::native_menu_text::walk_text(label,2,[1,2,3],|x,y,c|window.set(left+x,16+y,c))
        .expect("original elevator floor printer");
    window
}
/// field_specials.c's7x4 content window at tile22,1. Frame13 is fixed;
/// text uses palette15, independently of the player's chosen list frame.
pub(crate) fn draw_elevator_current_floor(fb: &mut FrameBuffer, floor: u16) {
    crate::game::draw_std_tiles_window(fb,176,8,56,32);
    blit_window(fb,&elevator_floor_window(floor),176,8);
}

#[cfg(test)]
#[path = "../../../../assets/recreation-photo-printer/tests/script_menu_render_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "script_list_render_tests.rs"]
mod list_tests;
