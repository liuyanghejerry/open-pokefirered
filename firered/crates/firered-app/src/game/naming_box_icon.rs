//! NAMING_SCREEN_BOX's PC sprite. Source naming_screen.c creates it at
//! (56,41), three 16x8 subsprites with offsets (-8,-12/-4/4), priority3.
//! BeginAnim/AnimCmd_frame/jump subtract one from duration2 before storing
//! delay, hence two callbacks each OFF/ON frame, starting on first Animate.
pub(crate) const WIDTH: usize = 16;
pub(crate) const HEIGHT: usize = 24;
pub(crate) const X: usize = 48;
pub(crate) const Y: usize = 29;
const OFF: &[u8; WIDTH * HEIGHT * 4] = include_bytes!("../../../../../assets/recreation-storage-roundtrip/effects/naming/pc_icon_off.rgba");
const ON: &[u8; WIDTH * HEIGHT * 4] = include_bytes!("../../../../../assets/recreation-storage-roundtrip/effects/naming/pc_icon_on.rgba");

pub(crate) fn frame(animated_callbacks: u32) -> &'static [u8] {
    if (animated_callbacks.saturating_sub(1) / 2) % 2 == 0 { OFF } else { ON }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn box_icon_original_off_on_two_callback_frames_and_three_subsprite_extent() {
        let expected = [OFF, OFF, OFF, ON, ON, OFF, OFF, ON, ON, OFF, OFF, ON, ON];
        for (callback, art) in expected.into_iter().enumerate() {
            assert_eq!(frame(callback as u32), art);
        }
        assert_ne!(OFF, ON);
        assert_eq!((X,Y,WIDTH,HEIGHT),(48,29,16,24));
        for art in [OFF,ON] {
            assert!(art.chunks_exact(4).any(|p|p[3]==0));
            assert!(art.chunks_exact(4).any(|p|p[3]==255));
            assert!(art.chunks_exact(4).all(|p|matches!(p[3],0|255)));
        }
    }
}
