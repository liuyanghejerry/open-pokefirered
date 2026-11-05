//! `money.c`'s standard 8x3 money window, independent of user frame options.
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{LatinFont, SmallFont, TextWindow};

pub(crate) fn amount_text(mut money: u32) -> String {
    // Original six-place ConvertIntToDecimalStringN LEFT_ALIGN. Legal money
    // is 0..999999; an oversized first digit uses the original '?' glyph.
    let mut digits = String::new();
    let mut started = false;
    for power in [100_000, 10_000, 1_000, 100, 10, 1] {
        let digit = money / power;
        money %= power;
        if started || digit != 0 || power == 1 {
            started = true;
            digits.push(if digit <= 9 { (b'0' + digit as u8) as char } else { '?' });
        }
    }
    format!("{}¥{digits}", " ".repeat(6 - digits.len()))
}

fn print(window: &mut TextWindow, x: i32, y: i32, text: &str, small: bool) {
    let mut pen = x;
    for ch in text.chars() {
        let code = if small { SmallFont::code_char(ch) } else { LatinFont::code_char(ch) };
        let Some(code) = code else { continue; };
        let width = if small { SmallFont::width(code) } else { LatinFont::width(code) };
        // CopyGlyphToWindow clips by native advance and glyph height. Latin
        // text advances by glyph width; FONT_NORMAL's Japanese spacing is
        // not applied to this English string.
        window.put_glyph(pen, y, width, if small { 13 } else { 14 }, 2, 1, 3,
                         |gx, gy| if small { SmallFont::shade(code, gx, gy) }
                                  else { LatinFont::shade(code, gx, gy) });
        pen += width as i32;
    }
}

/// Script coordinates are tiles; DrawMoneyBox's content starts at (x+1,y+1).
pub(crate) fn draw(fb: &mut FrameBuffer, x: i32, y: i32, money: u32) {
    draw_amount_window(fb, x, y, "MONEY", &amount_text(money));
}

/// Shared native 8x3 content window used by money.c and coins.c. The
/// standard frame lies outside the content; text is clipped to the window.
pub(crate) fn draw_amount_window(fb: &mut FrameBuffer, x: i32, y: i32,
                                 label: &str, amount: &str) {
    let (wx, wy) = ((x + 1) * 8, (y + 1) * 8);
    crate::game::draw_std_tiles_window(fb, wx, wy, 64, 24);
    let window = amount_window(label, amount);
    for py in 0..24 {
        for px in 0..64 {
            let color = firered_data::text_codes::WINDOW_PALETTE[window.at(px, py) as usize];
            fb.set_pixel((wx + px as i32) as u32, (wy + py as i32) as u32,
                         Rgba::rgb(color[0], color[1], color[2]));
        }
    }
}

/// CPU pixels for an owned money window; the caller schedules its upload.
pub(crate) fn amount_window(label: &str, amount: &str) -> TextWindow {
    let mut window = TextWindow::new(64, 24, 1);
    print(&mut window, 0, 0, label, false);
    let left = 64 - SmallFont::text_width(amount);
    print(&mut window, left, 12, amount, true);
    window
}

#[cfg(test)]
#[path = "../../../../assets/recreation-photo-printer/tests/money_box_tests.rs"]
mod tests;
