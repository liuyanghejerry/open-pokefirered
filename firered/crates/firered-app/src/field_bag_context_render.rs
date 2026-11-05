//! Original field Bag context, quantity, toss and move-item windows.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Panel {
    None,
    Context,
    Quantity,
    Confirm,
    Receipt,
    Message,
    Moving,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Use,
    Give,
    Toss,
    Cancel,
    Register,
    Deselect,
    Open,
    Check,
    Walk,
}
impl Choice {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Use => "USE",
            Self::Give => "GIVE",
            Self::Toss => "TOSS",
            Self::Cancel => "CANCEL",
            Self::Register => "REGISTER",
            Self::Deselect => "DESELECT",
            Self::Open => "OPEN",
            Self::Check => "CHECK",
            Self::Walk => "WALK",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct View {
    pub panel: Panel,
    pub choices: Vec<Choice>,
    pub cursor: u8,
    pub quantity: u16,
    pub item: u16,
    pub text: String,
    pub source: u16,
    pub row: u16,
    pub scroll: u16,
    pub age: u32,
}
impl Default for View {
    fn default() -> Self {
        Self {
            panel: Panel::None,
            choices: vec![],
            cursor: 0,
            quantity: 1,
            item: 0,
            text: String::new(),
            source: 0,
            row: 0,
            scroll: 0,
            age: 0,
        }
    }
}
fn native(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| {
            if c == '\n' {
                254
            } else {
                firered_data::LatinFont::code_char(c).unwrap_or(0xac) as u8
            }
        })
        .chain([255])
        .collect()
}
fn framed(
    fb: &mut FrameBuffer,
    b: (i32, i32, i32, i32),
    text: &[u8],
    small: bool,
    user: bool,
    frame: u8,
    fade: u8,
) {
    let pal = if user {
        BAG_TEXT_PAL
    } else {
        teachy::STD_FRAME_PAL
    };
    teachy::box_frame(
        fb,
        b,
        if user {
            teachy::USER_FRAMES[usize::from(frame.min(9))]
        } else {
            teachy::STD_FRAME
        },
        if user {
            teachy::USER_PALS[usize::from(frame.min(9))]
        } else {
            pal
        },
        fade,
    );
    for y in b.1..b.1 + b.3 {
        for x in b.0..b.0 + b.2 {
            put(fb, x, y, font_rgb(word(pal, 1), fade));
        }
    }
    print(
        fb,
        b,
        if small { 0 } else { 2 },
        text,
        if small { (4, 10) } else { (0, 2) },
        1,
        0,
        [1, 2, 3],
        pal,
        fade,
        None,
    );
}
fn item_text(ui: &View, tail: &str) -> Vec<u8> {
    let mut raw = row_label(BagScreen::Main, ui.item);
    raw.pop();
    append(&mut raw, &native(tail));
    raw.push(255);
    raw
}
pub(crate) fn draw(fb: &mut FrameBuffer, ui: &View, view: &BagView<'_>, frame: u8, fade: u8) {
    match ui.panel {
        Panel::None => {}
        Panel::Context => {
            let top = 152 - ui.choices.len() as i32 * 16;
            let b = (176, top, 56, ui.choices.len() as i32 * 16);
            framed(fb, b, &[255], false, true, frame, fade);
            for (i, c) in ui.choices.iter().enumerate() {
                print(
                    fb,
                    b,
                    2,
                    &native(c.label()),
                    (10, 2 + i as i32 * 16),
                    1,
                    0,
                    [1, 2, 3],
                    BAG_TEXT_PAL,
                    fade,
                    None,
                );
            }
            print(
                fb,
                b,
                2,
                &[239, 255],
                (0, 2 + ui.cursor as i32 * 16),
                0,
                0,
                [1, 2, 3],
                BAG_TEXT_PAL,
                fade,
                None,
            );
            framed(
                fb,
                (48, 120, 112, 32),
                &item_text(ui, " is\nselected."),
                false,
                false,
                frame,
                fade,
            );
        }
        Panel::Quantity => {
            let mut text = native("Toss out how many\n");
            text.pop();
            let mut item = row_label(BagScreen::Main, ui.item);
            item.pop();
            text.extend(item);
            append(&mut text, &native("(s)?"));
            text.push(255);
            framed(fb, (48, 120, 128, 32), &text, false, false, frame, fade);
            let mut qty = vec![0xb9];
            number(&mut qty, ui.quantity, 3, true);
            qty.push(255);
            framed(fb, (192, 120, 40, 32), &qty, true, true, frame, fade);
            let phase = if ui.age < 2 {
                0
            } else {
                ((ui.age - 2) * 8 & 255) as usize
            };
            let sine = firered_data::trig::sine_table();
            draw_obj(
                fb,
                ARROW_TILES,
                ARROW_PAL,
                16,
                128,
                (212, 120 + ((i32::from(sine[phase]) * 2) >> 8)),
                (256, 0, 0, 256),
                view.fade_obj,
            );
            let cy = 152 + ((i32::from(sine[(256 - phase) & 255]) * 2) >> 8);
            for y in 0..16 {
                for x in 0..16 {
                    let n = tile_pixel(ARROW_TILES, 128, 2, x, 15 - y);
                    if n != 0 {
                        put(
                            fb,
                            204 + x as i32,
                            cy - 8 + y as i32,
                            font_rgb(word(ARROW_PAL, n as usize), view.fade_obj),
                        );
                    }
                }
            }
        }
        Panel::Confirm => {
            framed(
                fb,
                (48, 120, 120, 32),
                &native(&format!("Throw away {} of\nthis item?", ui.quantity)),
                false,
                false,
                frame,
                fade,
            );
            let b = (184, 120, 48, 32);
            framed(fb, b, &[255], false, true, frame, fade);
            print(
                fb,
                b,
                2,
                &native("YES\nNO"),
                (8, 2),
                1,
                0,
                [1, 2, 3],
                BAG_TEXT_PAL,
                fade,
                None,
            );
            print(
                fb,
                b,
                2,
                &[239, 255],
                (0, 2 + ui.cursor as i32 * 14),
                0,
                0,
                [1, 2, 3],
                BAG_TEXT_PAL,
                fade,
                None,
            );
        }
        Panel::Receipt => {
            let mut text = native(&format!("Threw away {}\n", ui.quantity));
            text.pop();
            let mut name = row_label(BagScreen::Main, ui.item);
            name.pop();
            text.extend(name);
            append(&mut text, &native("(s)."));
            text.push(255);
            framed(fb, (48, 120, 184, 32), &text, false, false, frame, fade);
        }
        Panel::Message => framed(
            fb,
            (16, 120, 208, 32),
            &native(&ui.text),
            false,
            true,
            frame,
            fade,
        ),
        Panel::Moving => {
            // Remove the ordinary live cursor with the actual BG tiles, then retain
            // the source row cursor and original nine-sprite insertion line.
            let mut back = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            draw_bg(&mut back, view, BAG_TILES, BAG_MAP, false);
            for y in 112..160 {
                for x in 40..224 {
                    let at = ((y * 240 + x) * 4) as usize;
                    fb.data[at..at + 4].copy_from_slice(&back.data[at..at + 4]);
                }
            }
            let mut message = native("Where should the ");
            message.pop();
            let mut item = row_label(BagScreen::Main, ui.item);
            item.pop();
            message.extend(item);
            append(&mut message, &native("\nbe placed?"));
            message.push(255);
            print(
                fb,
                (40, 112, 184, 48),
                2,
                &message,
                (0, 3),
                0,
                0,
                [0, 3, 2],
                BAG_TEXT_PAL,
                fade,
                None,
            );
            let y = 10 + i32::from(ui.row) * 16;
            for dy in 0..16 {
                for dx in 0..8 {
                    let at = (((y + dy) * 240 + 88 + dx) * 4) as usize;
                    fb.data[at..at + 4].copy_from_slice(&back.data[at..at + 4]);
                }
            }
            if ui.source >= ui.scroll && ui.source < ui.scroll + 6 {
                print(
                    fb,
                    (88, 8, 144, 96),
                    2,
                    &[239, 255],
                    (0, 2 + i32::from(ui.source - ui.scroll) * 16),
                    0,
                    0,
                    [0, 3, 3],
                    BAG_TEXT_PAL,
                    fade,
                    None,
                );
            }
            const PIXELS: &[u8] = include_bytes!("../../../assets/field_bag_native/bag_swap.idx");
            const PAL: &[u8] = include_bytes!("../../../assets/field_bag_native/bag_swap.pal");
            for i in 0..9 {
                for py in 0..16 {
                    for px in 0..16 {
                        let sx = if i == 8 { 15 - px } else { px };
                        let sy = if i == 0 || i == 8 { py } else { py + 16 };
                        let n = PIXELS[sy * 16 + sx];
                        if n != 0 {
                            put(
                                fb,
                                88 + i * 16 + px as i32,
                                y - 1 + py as i32,
                                font_rgb(word(PAL, n as usize), view.fade_obj),
                            );
                        }
                    }
                }
            }
        }
    }
}
