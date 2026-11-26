use super::*;
use dotzuki_engine::render_config::RenderConfig;

#[test]
fn mailbox_normal_latin_and_japanese_glyphs_and_original_clipped_copies() {
    let raw = include_bytes!("../../../../../assets/recreation-mailbox/audits/mailbox-render-font-original-001/run-1.bin");
    assert_eq!(&raw[..8], b"MBXFONT1");
    let rows = u32::from_le_bytes(raw[8..12].try_into().unwrap());
    assert_eq!(rows, 7232);
    assert_eq!(raw.len(), 12 + 7232 * 265);
    let colors = [[0, 10, 11], [1, 2, 3], [6, 3, 9], [0, 0, 0]];
    for (number, r) in raw[12..].chunks_exact(265).enumerate() {
        let code = u16::from_le_bytes([r[0], r[1]]);
        let japanese = r[2] != 0;
        let glyph = normal_glyph(code, japanese, colors[r[3] as usize]).unwrap();
        assert_eq!(
            (glyph.width, glyph.height),
            (r[4], r[5]),
            "row{number} code{code} jp{japanese}"
        );
        assert_eq!(glyph.pixels, r[9..137], "row{number} whole original glyph");
        let mut window = TextWindow::new(16, 16, 2);
        if r[8] != 0 {
            for y in 0..16 {
                for x in 0..16 {
                    window.set(x, y, if x & 1 == 0 { 5 } else { 10 });
                }
            }
        }
        blit(&mut window, &glyph, r[6], r[7]);
        let mut packed = [0u8; 128];
        for y in 0..16 {
            for x in 0..16 {
                let at = (y / 8) * 64 + (x / 8) * 32 + (y % 8) * 4 + x % 8 / 2;
                packed[at] |= window.at(x, y) << ((x & 1) * 4);
            }
        }
        assert_eq!(
            packed,
            r[137..265],
            "row{number} actual original CopyGlyphToWindow"
        );
    }
    assert_eq!(
        normal_glyph(280, true, [0, 2, 3]),
        Err(FontError::GlyphOutOfRange(280, true))
    );
    assert_eq!(
        normal_glyph(512, false, [0, 2, 3]),
        Err(FontError::GlyphOutOfRange(512, false))
    );
}

fn framebuffer() -> FrameBuffer {
    FrameBuffer::new(RenderConfig::new(240, 160), Rgba::rgb(8, 24, 40))
}
fn bank() -> NativeMailBank {
    let mut b = NativeMailBank::cleared();
    for i in 0..10 {
        b.0[6 + i].0[18..26].copy_from_slice(&[0xbb + i as u8, 0xbc, 0xbd, 255, 1, 2, 3, 4]);
    }
    b
}
#[test]
fn mailbox_windows_publish_at_vblank_and_leave_uncovered_field_pixels_intact() {
    let mut graphics = MailboxGraphics::new(0);
    let b = bank();
    graphics.apply(&Request::GetAddWindow { role: 0, id: 1 }, &b);
    graphics.apply(&Request::GetAddWindow { role: 1, id: 2 }, &b);
    let width = normal_string_width(&text_bytes(Text::Mailbox));
    graphics.apply(
        &Request::MailboxTitleText {
            window: 1,
            x: ((80 - width) / 2) as u8,
        },
        &b,
    );
    graphics.apply(&Request::BgCopy, &b);
    graphics.apply(
        &Request::InitList {
            count: 1,
            page: 2,
            scroll: 0,
            row: 0,
            id: 7,
        },
        &b,
    );
    graphics.apply(
        &Request::AddArrows {
            count: 1,
            page: 2,
            scroll: 0,
            id: 11,
        },
        &b,
    );
    let initial = framebuffer();
    let mut before = framebuffer();
    graphics.draw(&mut before);
    assert_eq!(before.data, initial.data);
    graphics.vblank();
    let mut visible = framebuffer();
    graphics.draw(&mut visible);
    assert_ne!(visible.data, before.data);
    assert_eq!(
        &visible.data[(100 * 240 + 120) * 4..(100 * 240 + 120) * 4 + 4],
        &before.data[(100 * 240 + 120) * 4..(100 * 240 + 120) * 4 + 4]
    );
    // A short list's both scroll thresholds are zero: neither OBJ arrow draws.
    assert_eq!(graphics.visible.arrows, Some((0, 0, 0)));
    assert_eq!(
        graphics
            .visible
            .windows
            .iter()
            .find(|w| w.role == Role::List)
            .unwrap()
            .pixels
            .width(),
        80
    );
    assert!(graphics.error().is_none());
    graphics.apply(&Request::MailboxRemoveWindow(0), &b);
    graphics.apply(&Request::MailboxRemoveWindow(1), &b);
    graphics.apply(&Request::RemoveArrows(11), &b);
    graphics.apply(&Request::BgCopy, &b);
    let mut still = framebuffer();
    graphics.draw(&mut still);
    assert_eq!(visible.data, still.data);
    graphics.vblank();
    let mut after = framebuffer();
    graphics.draw(&mut after);
    assert_eq!(after.data, initial.data);
}
#[test]
fn mailbox_raw_sender_and_original_placeholder_bytes_survive_the_graphics_boundary() {
    let name = [0xfc, 0x15, 0x01, 0x02, 0x03, 0xfc, 0x16, 255];
    let bytes = expanded_selected(&name);
    assert!(!bytes.windows(2).any(|b| b == [0xfd, 2]));
    assert!(bytes
        .windows(name.len() - 1)
        .any(|b| b == &name[..name.len() - 1]));
    assert_eq!(bytes.last(), Some(&255));
    assert!(text_bytes(Text::NoMail).ends_with(&[0xfc, 9, 255]));
    assert_eq!(normal_string_width(&text_bytes(Text::Mailbox)), 42);
    let b = bank();
    let mut graphics = MailboxGraphics::new(9);
    graphics.apply(&Request::GetAddWindow { role: 2, id: 1 }, &b);
    graphics.apply(&Request::SubmenuText { window: 1, left: 8 }, &b);
    graphics.apply(
        &Request::MenuInit {
            window: 1,
            count: 4,
        },
        &b,
    );
    graphics.apply(&Request::BgCopy, &b);
    graphics.vblank();
    graphics.apply(&Request::YesNoDefault, &b);
    graphics.set_menu_cursor(1);
    graphics.vblank();
    assert_eq!(graphics.menu, Some((254, 2, 1, 14)));
    graphics.apply(&Request::YesNoInput(1), &b);
    graphics.vblank();
    assert!(graphics
        .visible
        .windows
        .iter()
        .all(|w| w.role != Role::YesNo));
    assert!(graphics
        .visible
        .windows
        .iter()
        .any(|w| w.role == Role::Submenu));
}
