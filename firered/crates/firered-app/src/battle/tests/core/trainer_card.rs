//! Trainer card regression tests.

use super::*;

#[test]
fn user_report_trainer_card_renders_both_genders_at_every_star_count() {
    let mut fb = super::FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        super::Rgba::BLACK);
    for female in [false, true] {
        for stars in 0..=5 {
            super::draw_trainer_card(&mut fb, "LEAF", 12345, 3000, 0, 1, 0,
                                    false, female, stars, &[], 0);
        }
    }
}
