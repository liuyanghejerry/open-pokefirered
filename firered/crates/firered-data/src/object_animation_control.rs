//! ObjectEvent animation control flags, independent of Sprite pause/inanimate.
use crate::object_events::{Flag, ObjectEvent};
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AnimationControl {
    pub disable: bool,
    pub enable: bool,
}
impl AnimationControl {
    /// TryEnableObjectEventAnim, before executing movement in the callback.
    pub fn begin_callback(&mut self, paused: &mut bool) {
        if self.enable {
            *paused = false;
            self.disable = false;
            self.enable = false;
        }
    }
    /// UpdateObjectEventSpriteAnimPause, after ground passes, before animation.
    pub fn finish_callback(self, paused: &mut bool) {
        if self.disable {
            *paused = true;
        }
    }
    pub fn from_native(event: ObjectEvent) -> Self {
        Self {
            disable: event.has_flag(Flag::DisableAnim),
            enable: event.has_flag(Flag::EnableAnim),
        }
    }
    pub fn write_native(self, event: &mut ObjectEvent) {
        event.set_flag(Flag::DisableAnim, self.disable);
        event.set_flag(Flag::EnableAnim, self.enable);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_cpu_all_sprite_bytes_and_both_callback_orders() {
        let csv = include_str!("../../../docs/regression-object-animation-control-rom/control.csv");
        let mut count = 0;
        for line in csv.lines().skip(1) {
            let row: Vec<u32> = line.split(',').map(|s| s.parse().unwrap()).collect();
            let (mode, control, byte) = (row[0], row[1], row[2]);
            let mut bytes = [0; 36];
            bytes[..4].copy_from_slice(
                &(0x96a5b135u32 | ((control & 1) << 10) | ((control >> 1) << 11)).to_le_bytes(),
            );
            let mut event = ObjectEvent::from_bytes(bytes);
            let mut state = AnimationControl::from_native(event);
            let mut paused = byte & 64 != 0;
            for action in match mode {
                0 => vec![0],
                1 => vec![1],
                2 => vec![1, 0],
                _ => vec![0, 1],
            } {
                if action == 1 {
                    state.begin_callback(&mut paused);
                } else {
                    state.finish_callback(&mut paused);
                }
            }
            state.write_native(&mut event);
            assert_eq!(
                u32::from_le_bytes(event.bytes()[..4].try_into().unwrap()),
                row[3],
                "{line}"
            );
            assert_eq!((byte & !64) | ((paused as u32) << 6), row[4], "{line}");
            count += 1;
        }
        assert_eq!(count, 4096);
    }
}
