//! Original main.c InitKeys/ReadKeys state, separate from physical transport.

pub(crate) const A_BUTTON: u16 = 0x0001;
pub(crate) const L_BUTTON: u16 = 0x0200;
pub(crate) const BUTTON_MODE_HELP: u8 = 0;
pub(crate) const BUTTON_MODE_LR: u8 = 1;
pub(crate) const BUTTON_MODE_L_EQUALS_A: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceKeys {
    pub held_raw: u16,
    pub new_raw: u16,
    pub held: u16,
    pub new_keys: u16,
    pub repeated: u16,
    pub counter: u16,
    pub start_delay: u16,
    pub continue_delay: u16,
    pub watched_mask: u16,
    pub watched_pressed: bool,
}

impl Default for SourceKeys {
    fn default() -> Self {
        // gMain starts in zero-initialized storage. InitKeys itself does not
        // write keyRepeatCounter or either watched-keys field.
        Self {
            held_raw: 0,
            new_raw: 0,
            held: 0,
            new_keys: 0,
            repeated: 0,
            counter: 0,
            start_delay: 40,
            continue_delay: 5,
            watched_mask: 0,
            watched_pressed: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceFrame {
    pub previous_held: u16,
    pub held_raw: u16,
    pub new_raw: u16,
    pub held: u16,
    pub new_keys: u16,
    pub repeated: u16,
}

impl SourceKeys {
    pub fn init_keys(&mut self) {
        self.continue_delay = 5;
        self.start_delay = 40;
        self.held = 0;
        self.new_keys = 0;
        self.repeated = 0;
        self.held_raw = 0;
        self.new_raw = 0;
    }

    pub fn read_raw(&mut self, raw: u16, button_mode: u8) -> SourceFrame {
        let previous_held = self.held;
        self.new_raw = raw & !self.held_raw;
        self.new_keys = self.new_raw;
        self.repeated = self.new_raw;

        // The source compares the previous *remapped* held set to current
        // raw input. Holding L in L=A therefore restarts repeat every frame.
        if raw != 0 && self.held == raw {
            self.counter = self.counter.wrapping_sub(1);
            if self.counter == 0 {
                self.repeated = raw;
                self.counter = self.continue_delay;
            }
        } else {
            self.counter = self.start_delay;
        }

        self.held_raw = raw;
        self.held = raw;
        if button_mode == BUTTON_MODE_L_EQUALS_A {
            if self.new_keys & L_BUTTON != 0 {
                self.new_keys |= A_BUTTON;
            }
            if self.held & L_BUTTON != 0 {
                self.held |= A_BUTTON;
            }
        }
        // JOY_NEW(watchedKeysMask) tests any intersection and sets a sticky
        // flag. Neither ReadKeys nor InitKeys clears that flag.
        if self.new_keys & self.watched_mask != 0 {
            self.watched_pressed = true;
        }
        SourceFrame {
            previous_held,
            held_raw: self.held_raw,
            new_raw: self.new_raw,
            held: self.held,
            new_keys: self.new_keys,
            repeated: self.repeated,
        }
    }
}

#[cfg(test)]
#[path = "input_keys_oracle_tests.rs"]
mod oracle_tests;
