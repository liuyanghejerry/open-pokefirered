//! Keep a quick browser key tap until the next game frame. The generic shell
//! stores only held keys, so a down/up pair between frames otherwise disappears.
use dotzuki_renderer::input::{GbButton, InputState};

const BUTTONS: [GbButton; 8] = [
    GbButton::A,
    GbButton::B,
    GbButton::Start,
    GbButton::Select,
    GbButton::Up,
    GbButton::Down,
    GbButton::Left,
    GbButton::Right,
];

#[derive(Default)]
pub struct BufferedInput {
    held: u8,
    pending: u8,
    frame: InputState,
}

impl BufferedInput {
    fn key(&mut self, button: GbButton, down: bool) {
        let bit = button.bit_mask();
        if down {
            if self.held & bit == 0 {
                self.pending |= bit;
            }
            self.held |= bit;
        } else {
            self.held &= !bit;
        }
    }

    pub fn next_frame(&mut self) -> InputState {
        self.frame.begin_frame();
        for button in BUTTONS {
            if (self.held | self.pending) & button.bit_mask() != 0 {
                self.frame.press(button);
            } else {
                self.frame.release(button);
            }
        }
        self.pending = 0;
        self.frame.clone()
    }
}

#[cfg(target_arch = "wasm32")]
pub fn install(
    keys: std::rc::Rc<std::cell::RefCell<BufferedInput>>,
) -> Result<(), wasm_bindgen::JsValue> {
    use wasm_bindgen::{closure::Closure, JsCast};
    let canvas = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("game-canvas")
        .unwrap();
    for (event, down) in [("keydown", true), ("keyup", false)] {
        let keys = keys.clone();
        let callback = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                let button = match event.code().as_str() {
                    "KeyZ" => Some(GbButton::A),
                    "KeyX" => Some(GbButton::B),
                    "Enter" | "Space" => Some(GbButton::Start),
                    "ShiftRight" | "Backspace" => Some(GbButton::Select),
                    "ArrowUp" | "KeyW" => Some(GbButton::Up),
                    "ArrowDown" | "KeyS" => Some(GbButton::Down),
                    "ArrowLeft" | "KeyA" => Some(GbButton::Left),
                    "ArrowRight" | "KeyD" => Some(GbButton::Right),
                    _ => None,
                };
                if let Some(button) = button {
                    event.prevent_default();
                    keys.borrow_mut().key(button, down);
                }
            },
        );
        canvas.add_event_listener_with_callback(event, callback.as_ref().unchecked_ref())?;
        callback.forget();
    }
    let callback = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        *keys.borrow_mut() = BufferedInput::default();
    });
    canvas.add_event_listener_with_callback("blur", callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quick_taps_survive_and_held_keys_do_not_repeat_edges() {
        let mut keys = BufferedInput::default();
        keys.key(GbButton::Start, true);
        keys.key(GbButton::Start, false);
        assert!(keys.next_frame().is_just_pressed(GbButton::Start));
        assert!(!keys.next_frame().is_held(GbButton::Start));
        keys.key(GbButton::Right, true);
        assert!(keys.next_frame().is_just_pressed(GbButton::Right));
        let next = keys.next_frame();
        assert!(next.is_held(GbButton::Right));
        assert!(!next.is_just_pressed(GbButton::Right));
        keys.key(GbButton::Right, false);
        assert!(!keys.next_frame().any_held());
    }
}
