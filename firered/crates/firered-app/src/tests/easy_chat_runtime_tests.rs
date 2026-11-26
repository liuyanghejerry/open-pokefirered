//! Joined real owner/graphics services. Native rule expectations are from
//! easy_chat_2.c Task/Confirm/Cancel and _3.c explicit DMA/window callbacks.
use super::*;
fn step(chat: &mut EasyChat, mask: u16) -> bool {
    chat.vblank();
    chat.main_callback(&InputState::from_explicit_channels(mask, 0, mask))
}
fn ready(chat: &mut EasyChat) {
    for _ in 0..512 {
        if chat.ready_for_input() || chat.returned() {
            return;
        }
        step(chat, 0);
    }
    panic!("{}", chat.debug_snapshot());
}
fn key(chat: &mut EasyChat, mask: u16) {
    ready(chat);
    step(chat, mask);
    ready(chat);
}
#[test]
fn init_waits_for_actual_vblank_dma_and_draw_debug_do_not_complete_services() {
    let mut chat = EasyChat::new(&[], false, false);
    chat.main_callback(&InputState::new());
    assert!(!chat.ready_for_input());
    assert_eq!(chat.debug_snapshot()["graphics"]["dma_pending"], true);
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let before = chat.debug_snapshot();
    draw(&mut fb, &chat);
    draw(&mut fb, &chat);
    assert_eq!(chat.debug_snapshot(), before);
    for _ in 0..8 {
        chat.main_callback(&InputState::new());
        assert!(!chat.ready_for_input());
        assert_eq!(chat.debug_snapshot()["graphics"]["dma_pending"], true);
    }
    ready(&mut chat);
    assert!(chat.ready_for_input());
}
#[test]
fn all_ffff_routes_default_no_cancel_but_literal_none_is_nonempty_confirm() {
    let mut empty = EasyChat::new(&[], false, false);
    assert!(!empty.has_copied_words());
    key(&mut empty, 8);
    assert_eq!(empty.yes_no, Some((Dialog::Cancel, false)));
    key(&mut empty, 2);
    assert!(empty.yes_no.is_none());
    assert!(!empty.returned());
    let mut words = [native::UNDEFINED; 9];
    words[0] = native::NONE;
    let mut chat = EasyChat::new(&[], false, false).with_native_words(&words);
    key(&mut chat, 8);
    assert_eq!(chat.yes_no, Some((Dialog::Confirm, true)));
    // Confirmation copies external raw words even unchanged, then starts the
    // actual fade; completion is neither this key nor a synthetic menu ACK.
    step(&mut chat, 1);
    assert_eq!(chat.committed_native_words(), words);
    assert!(chat.has_copied_words());
    assert!(!chat.wrote);
    assert!(!chat.returned());
    ready(&mut chat);
    assert!(chat.returned());
}
#[test]
fn cancel_after_actual_native_selection_preserves_external_words() {
    let mut chat = EasyChat::new(&[], false, false);
    key(&mut chat, 1);
    key(&mut chat, 1);
    key(&mut chat, 1);
    assert_eq!(chat.edited_native_words()[0], 533); // native TRAINER first ID BAG
    assert_eq!(chat.committed_native_words(), [native::UNDEFINED; 9]);
    key(&mut chat, 2);
    assert_eq!(chat.yes_no, Some((Dialog::Cancel, false)));
    key(&mut chat, 64);
    step(&mut chat, 1);
    assert!(!chat.returned());
    assert_eq!(chat.committed_native_words(), [native::UNDEFINED; 9]);
    ready(&mut chat);
    assert!(chat.returned());
    assert_eq!(chat.edited_native_words()[0], 533);
    assert_eq!(chat.committed_native_words(), [native::UNDEFINED; 9]);
    assert!(!chat.has_copied_words());
}

#[test]
fn actual_main_callback_uses_external_physical_repeat_without_repeating_held_keys() {
    let mut chat = EasyChat::new(&[], false, false);
    key(&mut chat, 1);
    assert_eq!(chat.stage, Stage::Group);
    // A key may already be held across entry/command callbacks. The global
    // ReadKeys channel alone says when it repeats, including changed delays.
    let held = InputState::from_explicit_channels(128, 128, 0);
    let row = chat.group_row;
    for _ in 0..12 {
        chat.vblank();
        chat.main_callback_with_repeated_keys(&held, 0);
        assert_eq!(chat.group_row, row);
    }
    chat.vblank();
    chat.main_callback_with_repeated_keys(&held, 128);
    assert_eq!(chat.group_row, row + 1);
    ready(&mut chat);
    key(&mut chat, 1);
    assert_eq!(chat.stage, Stage::Word);
    let row = chat.word_row;
    for _ in 0..12 {
        chat.vblank();
        chat.main_callback_with_repeated_keys(&held, 0);
        assert_eq!(chat.word_row, row);
    }
    chat.vblank();
    chat.main_callback_with_repeated_keys(&held, 128);
    assert_eq!(chat.word_row, row + 1);
}
