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
    crate::battle::draw_user_window(fb, wx, wy, ww, wh);
    let mut window = TextWindow::new(ww.max(0) as usize, wh.max(0) as usize, 1);
    for (index, row) in rows.iter().enumerate() {
        let y = 2 + index as i32 * 14;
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
        put_codes(&mut window, 0, 2 + cursor as i32 * 14, &[0xef], false);
    }
    for y in 0..window.height() {
        for x in 0..window.width() {
            let color = firered_data::text_codes::WINDOW_PALETTE[window.at(x, y) as usize];
            fb.set_pixel((wx + x as i32) as u32, (wy + y as i32) as u32,
                         Rgba::rgb(color[0], color[1], color[2]));
        }
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-photo-printer/tests/script_menu_render_tests.rs"]
mod tests;
