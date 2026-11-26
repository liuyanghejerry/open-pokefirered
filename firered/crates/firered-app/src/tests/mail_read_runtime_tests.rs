use super::*;
use controller::ShowCallback;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::InputState;

fn mail(item: u16) -> NativeMail {
    let mut m = NativeMail([0; 34]);
    for i in 0..9 {
        m.set_word(i, 65535);
    }
    m.0[18] = 255;
    m.set_item(item);
    m.set_species(0);
    m
}
fn key(new: u16, held: u16) -> InputState {
    InputState::from_explicit_channels(held, held, new)
}
fn settled(owner: &mut MailRead) {
    for _ in 0..80 {
        owner.vblank();
        assert!(!owner.callback(&key(0, 0)));
        if owner.core.resources.as_ref().unwrap().show == ShowCallback::WaitButton {
            owner.vblank();
            return;
        }
    }
    panic!("native fade did not settle")
}
macro_rules! pair {
    ($name:literal) => {
        [
            include_bytes!(concat!(
                "../../../../../assets/recreation-mailbox/reference/background-preview-001/",
                $name,
                "-male.rgb5"
            ))
            .as_slice(),
            include_bytes!(concat!(
                "../../../../../assets/recreation-mailbox/reference/background-preview-001/",
                $name,
                "-female.rgb5"
            ))
            .as_slice(),
        ]
    };
}
const EXPECTED: [[&[u8]; 2]; 12] = [
    pair!("00-orange_mail"),
    pair!("01-harbor_mail"),
    pair!("02-glitter_mail"),
    pair!("03-mech_mail"),
    pair!("04-wood_mail"),
    pair!("05-wave_mail"),
    pair!("06-bead_mail"),
    pair!("07-shadow_mail"),
    pair!("08-tropic_mail"),
    pair!("09-dream_mail"),
    pair!("10-fab_mail"),
    pair!("11-retro_mail"),
];

#[test]
fn mail_read_all_twelve_stationery_gender_backgrounds_match_independent_native_assets() {
    for paper in 0..12 {
        for female in [false, true] {
            let mut owner = MailRead::new(mail(121 + paper as u16), female, true, false).unwrap();
            assert!(!owner.callback(&key(0, 0)));
            assert_eq!(owner.core.do_init_entries, 19);
            assert_eq!(owner.callbacks, 1);
            assert_eq!(owner.take_effects(), vec![Effect::HelpContext(30)]);
            settled(&mut owner);
            let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
            owner.draw(&mut fb);
            let bytes = EXPECTED[paper][usize::from(female)];
            assert_eq!(bytes.len(), 240 * 160 * 2);
            for (pixel, p) in bytes.chunks_exact(2).enumerate() {
                let raw = u16::from_le_bytes([p[0], p[1]]);
                let expand = |v: u16| ((v << 3) | (v >> 2)) as u8;
                let expected = [
                    expand(raw & 31),
                    expand((raw >> 5) & 31),
                    expand((raw >> 10) & 31),
                    255,
                ];
                assert_eq!(
                    &fb.data[pixel * 4..pixel * 4 + 4],
                    &expected,
                    "paper{paper},female{female},pixel{pixel}"
                );
            }
        }
    }
}
#[test]
fn mail_read_real_native_words_preserve_nine_positions_and_raw_sender() {
    let mut raw = mail(121);
    raw.set_word(0, 1);
    raw.set_word(8, firered_data::native_easy_chat::NONE);
    raw.0[18..26].copy_from_slice(&[0xbb, 0xbc, 0xbd, 255, 0xd1, 0xd2, 0xd3, 0xd4]);
    raw.0[26..30].copy_from_slice(&[4, 3, 2, 1]);
    let mut owner = MailRead::new(raw, false, false, true).unwrap();
    owner.callback(&key(0, 0));
    assert_eq!(owner.core.mail, raw);
    let r = owner.core.resources.as_ref().unwrap();
    assert_eq!(
        &r.author[..8],
        &[0xfc, 0x15, 0xbb, 0xbc, 0xbd, 0xfc, 0x16, 255]
    );
    assert_eq!(r.lines[1][0], 255);
    assert_eq!(r.lines[2][0], 255);
    assert_eq!(r.lines[3][0], 255);
    let native = firered_data::native_easy_chat::copy_word(firered_data::native_easy_chat::NONE);
    assert_eq!(&r.lines[4][..native.len()], native);
    assert_eq!(
        mail_read_render::string_width(mail_read_render::FROM, 0).unwrap(),
        29
    );
    assert_eq!(owner.take_effects(), vec![Effect::HelpContext(34)]);
    assert!(owner.core.services.graphics.error.is_none());
}
#[test]
fn mail_read_actual_fade_and_saved_owner_handoff_keep_VBlank_until_next_callback() {
    let mut owner = MailRead::new(mail(121), false, false, true).unwrap();
    owner.callback(&key(0, 0));
    while owner.core.resources.as_ref().unwrap().show == ShowCallback::WaitFadeIn {
        owner.vblank();
        assert!(!owner.callback(&key(1, 1)));
    }
    assert_eq!(
        owner.core.resources.as_ref().unwrap().show,
        ShowCallback::WaitButton
    );
    owner.vblank();
    assert!(!owner.callback(&key(0, 3)));
    assert_eq!(
        owner.core.resources.as_ref().unwrap().show,
        ShowCallback::WaitButton
    );
    owner.vblank();
    assert!(!owner.callback(&key(2, 2)));
    assert_eq!(
        owner.core.resources.as_ref().unwrap().show,
        ShowCallback::Teardown
    );
    for _ in 0..80 {
        owner.vblank();
        assert!(!owner.callback(&key(0, 0)));
        if owner.resources_freed() {
            break;
        }
    }
    assert!(owner.resources_freed());
    assert!(!owner.returned);
    assert_eq!(owner.core.vblank, VBlankCallback::Mail);
    owner.vblank();
    assert!(owner.callback(&key(0, 0)));
    assert!(owner.take_effects().contains(&Effect::Returned));
}
