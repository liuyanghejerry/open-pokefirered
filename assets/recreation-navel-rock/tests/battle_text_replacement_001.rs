use super::*;
use dotzuki_renderer::input::GbButton;
#[test]
fn replacement_is_same_window_old_vram_before_vblank_new_live_cpu_after_vblank() {
    let policy = Policy {
        text_speed: 2,
        ..Policy::default()
    };
    let idle = InputState::new();
    let mut previous = Message::new(267, "OLD CAUGHT TEXT", &[0xfb], policy);
    for _ in 0..100 {
        previous.controller();
        previous.printer(&idle, false);
        previous.vblank();
        if previous.projection()["waiting_new_ab"] == true {
            break;
        }
    }
    assert_eq!(previous.projection()["waiting_new_ab"], true);
    let old_visible = previous.printer.battle_window_hashes().1;
    let mut edge = InputState::new();
    edge.press(GbButton::B);
    previous.printer(&edge, false); // arrow copy followed by CPU-only CLEAR.
    let mut next = Message::new(271, "NEW DATA ADDED", &[0xfb], policy);
    next.reuse_window(&previous);
    assert_eq!(
        next.printer.battle_window_hashes().1,
        old_visible,
        "register is a CPU/window operation, not publication"
    );
    next.controller();
    next.printer(&idle, false);
    let (cpu, visible) = next.printer.battle_window_hashes();
    assert_eq!(visible, old_visible);
    assert_ne!(cpu, old_visible);
    next.vblank();
    assert_eq!(
        next.printer.battle_window_hashes(),
        (cpu, cpu),
        "all pending source pointers target the current same window CPU buffer"
    );
}
#[test]
fn actual_se_players_include_same_callback_ball_effect_but_exclude_bgm_and_cry() {
    let mut bus = crate::sfx::SfxBus::new();
    bus.bgm(firered_data::sfx::MUS_VS_WILD);
    assert!(!bus.native_se_playing());
    bus.cry("HO_OH", firered_data::cries::CryMode::Normal, 25);
    assert!(!bus.native_se_playing());
    let mut message = Message::from_raw(
        267,
        vec![0xfc, 10, 0xff],
        Policy {
            text_speed: 2,
            ..Policy::default()
        },
    );
    message.printer(&InputState::new(), bus.native_se_playing());
    assert_eq!(message.projection()["state"], 5);
    // This is the real priority-gated bus, not `pending_sfx != empty`.
    bus.request(crate::sfx::SfxRequest {
        id: firered_data::sfx::SE_BALL_OPEN,
        pan: None,
        source: crate::sfx::SfxSource::BallAnim,
        cry_mode: None,
    });
    assert!(bus.native_se_playing());
    message.printer(&InputState::new(), bus.native_se_playing());
    assert_eq!(
        message.projection()["state"],
        5,
        "WAIT_SE sees sprite audio flushed earlier in the same actual callback"
    );
}
