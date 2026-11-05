use super::*;

/// `gKeyRepeatContinueDelay` (`InitKeys`, src/main.c:286). The *start* delay
/// is a mutable global in the ROM — the naming screen sets it to 16
/// (`NamingScreen_Init`, src/naming_screen.c:497) and never restores it, so a
/// saved game that has been through name entry repeats at 16 frames ever
/// after; the PC's boxes and the union room set 20 of their own. 40 is
/// `InitKeys`' own value.
thread_local! {
    pub(super) static SOURCE_KEYS: std::cell::Cell<crate::input_keys::SourceKeys> =
        std::cell::Cell::new(crate::input_keys::SourceKeys::default());
    pub(super) static INPUT_BUTTON_MODE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

pub(crate) fn current_raw_keys() -> u16 {
    SOURCE_KEYS.with(|v| v.get().held_raw)
}

pub(crate) fn input_keys_snapshot() -> crate::input_keys::SourceKeys {
    SOURCE_KEYS.with(|v| v.get())
}

#[cfg(test)]
pub(crate) fn set_watched_keys_mask(mask: u16) {
    SOURCE_KEYS.with(|v| { let mut state = v.get(); state.watched_mask = mask; v.set(state); });
}

pub(crate) fn repeated_keys() -> u16 {
    SOURCE_KEYS.with(|v| v.get().repeated)
}

pub(crate) fn input_button_mode() -> u8 {
    INPUT_BUTTON_MODE.with(|v| v.get())
}

pub(crate) fn set_input_button_mode(mode: u8) {
    INPUT_BUTTON_MODE.with(|v| v.set(mode));
}

pub(crate) fn set_key_repeat_start_delay(delay: i32) {
    SOURCE_KEYS.with(|v| { let mut state = v.get(); state.start_delay = delay as u16; v.set(state); });
}

#[cfg(test)]
pub(crate) fn key_repeat_start_delay() -> i32 {
    SOURCE_KEYS.with(|v| i32::from(v.get().start_delay))
}

/// Only the cold boot owns InitKeys. Counter and watched-key state survive it.
pub(crate) fn init_keys() {
    SOURCE_KEYS.with(|v| { let mut state = v.get(); state.init_keys(); v.set(state); });
}

/// Original ReadKeys, once per outer frame. Physical input remains separate
/// from the remapped HELD/NEW channels; repeated keys remain physical.
pub(crate) fn read_keys(input: &InputState) -> InputState {
    let mode = INPUT_BUTTON_MODE.with(|v| v.get());
    let frame = SOURCE_KEYS.with(|v| {
        let mut state = v.get();
        let frame = state.read_raw(input.raw_current(), mode);
        v.set(state);
        frame
    });
    InputState::from_explicit_channels(frame.held, frame.previous_held, frame.new_keys)
}

pub(crate) fn joy_rept(button: GbButton) -> bool {
    repeated_keys() & button.bit_mask() != 0
}
