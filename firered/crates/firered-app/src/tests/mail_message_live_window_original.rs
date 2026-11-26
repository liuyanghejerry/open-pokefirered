// Shared window publication regressions.
// Expected ownership is independently established by original Window -> Bg ->
// RequestDma3Copy -> ProcessDma3Requests C trace, not this implementation.
use super::*;
fn idle() -> InputState {
    InputState::new()
}
fn fresh_a() -> InputState {
    let mut pad = InputState::new();
    pad.press(GbButton::A);
    pad
}
fn pixels(window: &TextWindow) -> Vec<u8> {
    (0..window.height())
        .flat_map(|y| (0..window.width()).map(move |x| window.at(x, y)))
        .collect()
}

#[test]
fn same_callback_arrow_request_and_clear_publish_the_live_cleared_window() {
    let mut page = MailMessage::party(vec![0xfb, 0xff], 2).unwrap();
    page.run(&idle(), false).unwrap(); // HANDLE_CHAR -> CLEAR, no copy.
    assert!(!page.pending_copy);
    assert_eq!(page.copies, 0);
    page.run(&fresh_a(), false).unwrap(); // arrow redraw queues before clear.
    assert_eq!(page.copies, 1);
    assert!(page.pending_copy);
    let cleared = pixels(&page.buffer);
    assert!(cleared.iter().all(|&c| c == 1));
    page.vblank();
    assert_eq!(pixels(page.visible().unwrap()), cleared);
    assert!(
        !page.pending_copy,
        "a completed DMA request does not persist into the next VB"
    );
}

#[test]
fn non_redraw_ack_clears_cpu_without_manufacturing_a_vblank_request() {
    let mut page = MailMessage::party(vec![0xfb, 0xff], 2).unwrap();
    page.run(&idle(), false).unwrap();
    page.run(&idle(), false).unwrap();
    page.vblank();
    let arrow = pixels(page.visible().unwrap());
    assert!(arrow.iter().any(|&c| c != 1));
    assert!(!page.pending_copy);
    page.run(&fresh_a(), false).unwrap();
    assert!(!page.pending_copy);
    assert!(pixels(&page.buffer).iter().all(|&c| c == 1));
    page.vblank();
    assert_eq!(
        pixels(page.visible().unwrap()),
        arrow,
        "no DMA means existing VRAM stays visible"
    );
}

#[test]
fn false_reuse_before_vblank_keeps_the_old_request_pointing_to_the_same_new_cpu_window() {
    let mut old = MailMessage::party(vec![0xbb, 0xff], 2).unwrap();
    old.run(&idle(), false).unwrap();
    assert!(old.pending_copy);
    let mut next = MailMessage::party(vec![0xff], 2).unwrap();
    next.reuse_window(&old).unwrap();
    assert!(next.pending_copy);
    assert_eq!(next.copies, 0, "FALSE reuse adds no copy operation");
    let new_cpu = pixels(&next.buffer);
    next.vblank();
    assert_eq!(pixels(next.visible().unwrap()), new_cpu);
    assert!(
        new_cpu.iter().all(|&c| c == 1),
        "the old glyph snapshot cannot overwrite the replacement buffer"
    );
}

#[test]
fn true_reuse_keeps_previous_vram_until_the_requested_copy_runs() {
    let mut old = MailMessage::new(vec![0xbb, 0xff], 2, 2).unwrap();
    old.run(&idle(), false).unwrap();
    old.vblank();
    let previous = pixels(old.visible().unwrap());
    assert!(previous.iter().any(|&c| c != 1));
    let mut next = MailMessage::new(vec![0xff], 2, 2).unwrap();
    next.reuse_window(&old).unwrap();
    assert_eq!(next.copies, 1);
    assert!(next.pending_copy);
    assert_eq!(pixels(next.visible().unwrap()), previous);
    next.vblank();
    assert!(pixels(next.visible().unwrap()).iter().all(|&c| c == 1));
}

#[test]
fn false_party_helper_clear_before_pending_dma_publishes_clear_without_an_extra_copy() {
    let mut page = MailMessage::party(vec![0xbb, 0xff], 2).unwrap();
    page.run(&idle(), false).unwrap();
    page.run(&idle(), false).unwrap();
    assert!(!page.active());
    let copies = page.copies;
    assert!(page.pending_copy);
    page.finish_party_helper(false).unwrap();
    assert_eq!(page.copies, copies);
    page.vblank();
    assert!(pixels(page.visible().unwrap()).iter().all(|&c| c == 0));
    assert!(!page.pending_copy);
}
