//! The MAIL read view (src/mail.c): what `ReadMail` opens — the stationery
//! the mail is written on, the message its nine easy-chat words spell out,
//! the "From <name>" line and, for BEAD and DREAM mails, the holder's icon.
//!
//! The ROM's own layering (src/mail.c `sBgTemplates` + `DoInitMailView`):
//! BG2 is filled edge to edge with the art sheet's tile 1
//! (`FillBgTilemapBufferRect_Palette0(2, 0x001, …)`), BG1 carries the
//! stationery's 32x20 tilemap and BG0 the two text windows. Both the
//! backdrop tile and the stationery put their transparent pixels *through*
//! (`PIXEL_FILL(0)`), so what the player sees is the stripe field in the
//! letter's border band and the art's own writing area behind the text —
//! verified against the ROM's own frame (docs/regression-m506).
//!
//! Window 0 is (24, 32) 24x10 tiles = 192x80 and window 1 (120, 120) 13x3
//! tiles = 104x24 (`sWindowTemplates`); the message rows sit at the window's
//! own (8, 3) and step 16 px, the sender line at each stationery's own
//! `nameX` / `nameY` (`sMessageLayouts_5x2`).

use crate::battle;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::mail;

/// THE WINDOWS of `sWindowTemplates` (pixel rects): the message's own
/// (24, 32) 192x80 and the sender line's (120, 120) 104x24.
pub const MESSAGE_RECT: (i32, i32, i32, i32) = (24, 32, 192, 80);
pub const SENDER_RECT: (i32, i32, i32, i32) = (120, 120, 104, 24);

/// `gText_From` (src/strings.c:1226).
pub const FROM: &str = "From ";

/// Everything the screen draws.
pub struct MailScreen<'a> {
    /// The stationery (`ItemIsMail`): its art, ink and layout all follow.
    pub item: &'a str,
    /// `messageExists` (src/mail.c:490): false for the BAG's own read — the
    /// stationery alone — true for the party page's READ.
    pub message: bool,
    /// The mail's easy-chat words, slot order (`MAIL_WORDS_COUNT`).
    pub words: &'a [String],
    /// `mail->playerName`, the sender the "From" line names.
    pub author: &'a str,
    /// The holder whose icon a BEAD / DREAM mail prints.
    pub holder: Option<&'a str>,
    /// The player's gender — `sGenderPals` picks the backdrop's two colours.
    pub female: bool,
}

/// `BufferMailMessage` + `sLayout_5x2`: the five lines the words fall into —
/// two words to a line, one on the last. A line's words are joined by a
/// single space (`ConvertEasyChatWordsToString` writes one after each defined
/// word), and undefined words leave nothing at all behind.
pub fn lines(words: &[String]) -> [String; 5] {
    let mut out: [String; 5] = Default::default();
    let mut start = 0usize;
    for (row, take) in [2usize, 2, 2, 2, 1].iter().enumerate() {
        let end = (start + take).min(words.len());
        let parts: Vec<&str> = words[start..end]
            .iter()
            .map(|w| w.as_str())
            .filter(|w| !w.is_empty())
            .collect();
        out[row] = parts.join(" ");
        start = end;
    }
    out
}

/// `AddMailMessagePrinters`: the rows that print, and where — a row with
/// nothing on it is skipped *without* advancing the pen (`y` only steps for
/// the rows that actually print).
pub fn printed_rows(lines: &[String; 5]) -> Vec<(i32, &str)> {
    let mut out = Vec::new();
    let mut y = mail::MESSAGE_POS.1;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        out.push((y, line.as_str()));
        y += mail::LINE_HEIGHT;
    }
    out
}

/// `GetStringWidth(FONT_NORMAL_COPY_1, str, 0)` — the sender line prints the
/// name right after the "From ".
fn text_width(s: &str) -> i32 {
    firered_data::font::LatinFont::expand_codes(s)
        .iter()
        .map(|c| firered_data::font::LatinFont::width(*c) as i32)
        .sum()
}

/// A 5-bit `RGB()` component as the 8-bit a GBA screen shows it (`v` five
/// bits over the byte's top: `v << 3 | v >> 2`, the expansion the ROM's own
/// frames carry).
fn rgb5(v: u8) -> u8 {
    (v << 3) | (v >> 2)
}

/// The screen: the backdrop, the stationery, then the words (they are the
/// ROM's `FONT_NORMAL_COPY_1` prints). `fade` is the palette fade the ROM
/// runs — 16 = black, 0 = fully shown.
pub fn draw(fb: &mut FrameBuffer, screen: &MailScreen, fade: u8) {
    let pattern = mail::pattern();
    let tint = mail::GENDER_PALS[screen.female as usize];
    let colours: [Rgba; 2] = [
        Rgba::rgb(rgb5(tint[0].0), rgb5(tint[0].1), rgb5(tint[0].2)),
        Rgba::rgb(rgb5(tint[1].0), rgb5(tint[1].1), rgb5(tint[1].2)),
    ];
    // BG2: the art sheet's tile 1 tiled over the whole screen, its indices
    // 10 and 11 taking the two `sGenderPals` colours.
    for y in 0..mail::SCREEN_H {
        for x in 0..mail::SCREEN_W {
            let idx = pattern[(y % 8) * 8 + (x % 8)];
            fb.set_pixel(x as u32, y as u32, colours[(idx == 11) as usize]);
        }
    }
    // BG1: the stationery, whose border band (tile index 0) is transparent.
    if let Some(art) = mail::art(screen.item) {
        for y in 0..mail::SCREEN_H {
            for x in 0..mail::SCREEN_W {
                let o = (y * mail::SCREEN_W + x) * 4;
                if art[o + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    Rgba::rgb(art[o], art[o + 1], art[o + 2]),
                );
            }
        }
    }
    if !screen.message {
        fade_out(fb, fade);
        return;
    }
    let ((ink, shadow), sender_pos) = match (
        mail::text_colors(screen.item),
        mail::sender_pos(screen.item),
    ) {
        (Some(colors), Some(pos)) => (colors, pos),
        _ => {
            fade_out(fb, fade);
            return;
        }
    };
    let ink = Rgba::rgb(rgb5(ink.0), rgb5(ink.1), rgb5(ink.2));
    let shadow = Rgba::rgb(rgb5(shadow.0), rgb5(shadow.1), rgb5(shadow.2));
    // Window 0's own rows (its paint is transparent: only the glyphs land).
    let (mx, my, ..) = MESSAGE_RECT;
    let words = lines(screen.words);
    for (row, line) in printed_rows(&words) {
        battle::draw_text_shadow_ls(
            fb,
            mx + mail::MESSAGE_POS.0,
            my + row,
            line,
            ink,
            shadow,
            0,
        );
    }
    // Window 1: "From " and the sender, at the stationery's own offset.
    let (sx, sy, ..) = SENDER_RECT;
    let x = sx + sender_pos.0;
    let y = sy + sender_pos.1;
    battle::draw_text_shadow_ls(fb, x, y, FROM, ink, shadow, 0);
    battle::draw_text_shadow_ls(fb, x + text_width(FROM), y, screen.author, ink, shadow, 0);
    // `MAIL_ICON_BEAD` / `MAIL_ICON_DREAM`: the holder's 32x32 icon sprite,
    // drawn centred on `CreateMonIcon_HandleDeoxys`'s own (x, y).
    if let (Some((ix, iy)), Some(holder)) = (mail::icon_pos(screen.item), screen.holder) {
        let icons = firered_data::IconDb::shared();
        if let Some(icon) = icons.icon(holder) {
            for y in 0..32usize {
                for x in 0..32usize {
                    let o = (y * 32 + x) * 4;
                    if icon[o + 3] == 0 {
                        continue;
                    }
                    let (px, py) = (ix - 16 + x as i32, iy - 16 + y as i32);
                    if !(0..mail::SCREEN_W as i32).contains(&px)
                        || !(0..mail::SCREEN_H as i32).contains(&py)
                    {
                        continue;
                    }
                    fb.set_pixel(
                        px as u32,
                        py as u32,
                        Rgba::rgb(icon[o], icon[o + 1], icon[o + 2]),
                    );
                }
            }
        }
    }
    fade_out(fb, fade);
}

/// The palette fade the ROM opens and closes the screen with
/// (`BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`).
fn fade_out(fb: &mut FrameBuffer, fade: u8) {
    if fade == 0 {
        return;
    }
    let keep = 16u32.saturating_sub(fade as u32) as u8;
    for y in 0..mail::SCREEN_H {
        for x in 0..mail::SCREEN_W {
            let i = (y * mail::SCREEN_W + x) * 4;
            for c in 0..3 {
                fb.data[i + c] = (fb.data[i + c] as u32 * keep as u32 / 16) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn frame() -> FrameBuffer {
        FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK)
    }

    fn screen<'a>(words: &'a [String], author: &'a str) -> MailScreen<'a> {
        MailScreen {
            item: "ORANGE_MAIL",
            message: true,
            words,
            author,
            holder: None,
            female: false,
        }
    }

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn at(fb: &FrameBuffer, x: i32, y: i32) -> [u8; 3] {
        let i = ((y as usize) * 240 + x as usize) * 4;
        [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
    }

    /// `sLayout_5x2` + `AddMailMessagePrinters`: two words to a line, one on
    /// the last, and an empty line leaves no gap (the pen only steps where a
    /// row prints).
    #[test]
    fn the_words_fall_into_the_roms_five_lines() {
        let nine = words(&["I AM", "A POKéMON", "FRIEND", "TO", "YOU", "HI", "BYE", "YES", "!"]);
        let rows = lines(&nine);
        assert_eq!(rows[0], "I AM A POKéMON");
        assert_eq!(rows[1], "FRIEND TO");
        assert_eq!(rows[2], "YOU HI");
        assert_eq!(rows[3], "BYE YES");
        assert_eq!(rows[4], "!");
        // Undefined words drop out without leaving their space behind
        // (`CopyEasyChatWord` writes nothing for EC_WORD_UNDEFINED).
        let sparse = words(&["I AM", "", "FRIEND", "", "", "HI", "", "", "!"]);
        let rows = lines(&sparse);
        assert_eq!(rows[0], "I AM");
        assert_eq!(rows[1], "FRIEND");
        assert_eq!(rows[2], "HI");
        assert_eq!(rows[3], "");
        assert_eq!(rows[4], "!");
        // …so a hole in the middle steps the pen back-to-back: MESSAGE_POS's
        // 3 then 19, 35 … — never a gap for the empty row.
        assert_eq!(
            printed_rows(&rows),
            vec![(3, "I AM"), (19, "FRIEND"), (35, "HI"), (51, "!")]
        );
        // A mail nobody wrote prints nothing at all — but the sender line
        // still goes up (it is window 1's own print).
        let empty = lines(&[]);
        assert!(printed_rows(&empty).is_empty());
    }

    /// The stationery's own pixels: the ROM's border band is transparent, so
    /// the backdrop's stripe field shows through around the letter, and the
    /// art covers the middle.
    #[test]
    fn the_stationery_rides_the_backdrop() {
        let words = words(&["HI"]);
        let mut fb = frame();
        draw(&mut fb, &screen(&words, "RED"), 0);
        // (2, 80): the border band — the backdrop's own stripes (male
        // `sGenderPals`: index 11 = (5,13,20) 5-bit = (41,107,165)).
        assert_eq!(at(&fb, 2, 80), [41, 107, 165]);
        assert_eq!(at(&fb, 2, 81), [107, 181, 214]);
        // (120, 60): the orange stationery's writing area (255,255,148).
        assert_eq!(at(&fb, 120, 60), [255, 255, 148]);
        // The female palette swaps the two stripes (`sGenderPals[1]`).
        let mut her = frame();
        let mut hers = screen(&words, "RED");
        hers.female = true;
        draw(&mut her, &hers, 0);
        assert_eq!(at(&her, 2, 80), [165, 49, 115]);
        assert_eq!(at(&her, 2, 81), [231, 123, 140]);
    }

    /// The words print in the stationery's own ink, at window 0's (8, 3) and
    /// 16 px apart — and the BAG's read (`messageExists` false) prints none
    /// of them.
    #[test]
    fn the_message_prints_in_the_stationerys_ink() {
        let words = words(&["HI", "YOU"]);
        let mut fb = frame();
        draw(&mut fb, &screen(&words, "RED"), 0);
        let ink = |fb: &FrameBuffer, x0: i32, y0: i32| {
            (y0..y0 + 12)
                .flat_map(|y| (x0..x0 + 60).map(move |x| (x, y)))
                .map(|(x, y)| at(fb, x, y))
                .filter(|c| *c != [255, 255, 148])
                .count()
        };
        // ORANGE MAIL's textpals: ink (10,10,10) = (82,82,82) 5-bit, shadow
        // (25,25,25) = (205,205,205) — so the row band is not the bare art.
        assert!(ink(&fb, 24, 35) > 0, "the first row prints at window 0's (8,3)");
        assert_eq!(ink(&fb, 24, 51), 0, "and nothing one row down (one word)");
        // The sender line rides each stationery's own nameX/nameY: ORANGE
        // MAIL's (8, 0) inside window 1 at (120, 120).
        assert!(ink(&fb, 128, 120) > 0, "the From line prints");
        // The BAG's own read (messageExists = FALSE) shows the stationery
        // alone: no window is even placed (`AddMailMessagePrinters` is inside
        // the `if (messageExists)`).
        let mut bag = frame();
        let mut bare = screen(&words, "RED");
        bare.message = false;
        draw(&mut bag, &bare, 0);
        assert_eq!(ink(&bag, 24, 35), 0);
        assert_eq!(ink(&bag, 128, 120), 0);
        assert_eq!(at(&bag, 120, 60), [255, 255, 148], "the letter is unchanged");
    }

    /// The fade the ROM opens with: 16 is black, 0 the plain screen.
    #[test]
    fn the_fade_opens_from_black() {
        let words = words(&["HI"]);
        let mut dark = frame();
        draw(&mut dark, &screen(&words, "RED"), 16);
        assert_eq!(at(&dark, 120, 60), [0, 0, 0]);
        let mut half = frame();
        draw(&mut half, &screen(&words, "RED"), 8);
        assert_eq!(at(&half, 120, 60), [127, 127, 74]);
    }

    /// BEAD and DREAM mails print the holder's 32x32 icon, centred on the
    /// ROM's own `CreateMonIcon_HandleDeoxys` coordinates.
    #[test]
    fn the_bead_and_dream_mails_print_their_holder() {
        let words = words(&["HI"]);
        let mut plain = frame();
        draw(&mut plain, &screen(&words, "RED"), 0);
        let mut beaded = frame();
        let mut s = screen(&words, "RED");
        s.item = "BEAD_MAIL";
        s.holder = Some("CHARMANDER");
        draw(&mut beaded, &s, 0);
        let box_diff = |a: &FrameBuffer, b: &FrameBuffer, x0: i32, y0: i32| {
            (y0..y0 + 32)
                .flat_map(|y| (x0..x0 + 32).map(move |x| (x, y)))
                .filter(|(x, y)| at(a, *x, *y) != at(b, *x, *y))
                .count()
        };
        assert!(box_diff(&plain, &beaded, 64, 96) > 40, "the icon lands at (96,128)");
    }
}
