//! Original coins.c ShowCoinsWindow / PrintCoinsString standard window.
use dotzuki_engine::render::FrameBuffer;

fn amount_text(mut coins: u32) -> String {
    // ConvertIntToDecimalStringN RIGHT_ALIGN, four places. Preserve its
    // question-mark overflow glyph rather than widening the native string.
    let mut digits = String::new();
    let mut started = false;
    for power in [1000, 100, 10, 1] {
        let digit = coins / power;
        coins %= power;
        if started || digit != 0 || power == 1 {
            started = true;
            digits.push(if digit <= 9 { (b'0' + digit as u8) as char } else { '?' });
        }
    }
    format!("{:>4} COINS", digits)
}

/// Coordinates are script tiles; content begins at (x+1,y+1), like the C API.
pub(crate) fn draw(fb: &mut FrameBuffer, x: i32, y: i32, coins: u32) {
    crate::money_box::draw_amount_window(fb, x, y, "COINS", &amount_text(coins));
}
