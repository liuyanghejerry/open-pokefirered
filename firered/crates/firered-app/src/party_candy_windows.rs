//! Original 10x11 stat window and shared Party YES/NO window.
use super::*;

const LABELS: [&[u8]; 6] = [
    include_bytes!("../../../assets/rare_candy_native/MaxHP.bin"),
    include_bytes!("../../../assets/rare_candy_native/Attack.bin"),
    include_bytes!("../../../assets/rare_candy_native/Defense.bin"),
    include_bytes!("../../../assets/rare_candy_native/SpAtk.bin"),
    include_bytes!("../../../assets/rare_candy_native/SpDef.bin"),
    include_bytes!("../../../assets/rare_candy_native/Speed.bin"),
];
impl Candy {
    pub(super) fn stats_window(&mut self, page: u8) -> Result<(), String> {
        let mut window = TextWindow::new(80, 88, 1);
        let paint = |w: &mut TextWindow, text: &[u8], x: u8, y: u8| {
            crate::native_menu_text::walk_text(text, 2, [1, 2, 3], |px, py, c| {
                w.set(i32::from(x) + px, i32::from(y) + py, c);
            })
        };
        // The storage order is HP/ATK/DEF/SPEED/SPATK/SPDEF; the window
        // puts SPEED last. Font changes inside MAX. and +/- are native bytes.
        for (row, stat) in [0, 1, 2, 4, 5, 3].into_iter().enumerate() {
            let y = row as u8 * 15;
            paint(&mut window, LABELS[row], 0, y)?;
            if page == 1 {
                let diff = self.after[stat] as i16 - self.before[stat] as i16;
                let sign: &[u8] = if diff >= 0 {
                    include_bytes!("../../../assets/rare_candy_native/Plus.bin")
                } else { include_bytes!("../../../assets/rare_candy_native/Minus.bin") };
                paint(&mut window, sign, 56, y)?;
                let n = diff.unsigned_abs();
                let x = if n < 10 { 68 } else { 62 };
                paint(&mut window, &firered_data::quest_log::text::encode_name(&format!(" {n}")), x, y)?;
            } else {
                let n = self.after[stat];
                let digits = if n >= 100 { 3 } else if n >= 10 { 2 } else { 1 };
                paint(&mut window, &firered_data::quest_log::text::encode_name(&n.to_string()), 56 + 6 * (4 - digits), y)?;
            }
        }
        self.page = page; self.queued = Some(Some(window));
        Ok(())
    }
    pub(super) fn yesno(&mut self) -> Result<(), String> {
        let mut w = TextWindow::new(48, 32, 1);
        crate::mailbox_render::paint(&mut w, include_bytes!("../../../assets/mailbox_native/gText_YesNo.bin"), 8, 2, 1, 0)
            .and_then(|_| crate::mailbox_render::paint(&mut w, include_bytes!("../../../assets/mailbox_native/gText_SelectorArrow2.bin"), 0, 2 + self.yesno_cursor * 14, 1, 0))
            .map_err(|e| format!("Candy YES/NO: {e:?}"))?;
        self.yesno_queued = Some(Some(w)); Ok(())
    }
    pub(super) fn yesno_input(&mut self, game: &mut FireRedGame, input: &InputState, error: &mut Option<String>) -> Option<bool> {
        let keys = input.pressed_mask();
        if keys & 3 != 0 {
            game.sfx.play(firered_data::sfx::SE_SELECT);
            self.yesno_queued = Some(None);
            return Some(keys & 1 != 0 && self.yesno_cursor == 0);
        }
        let next = if keys & 64 != 0 { 0 } else if keys & 128 != 0 { 1 } else { self.yesno_cursor };
        if next != self.yesno_cursor {
            self.yesno_cursor = next; game.sfx.play(firered_data::sfx::SE_SELECT);
            if let Err(e) = self.yesno() { *error = Some(e); }
        }
        None
    }
    pub(in super::super) fn vblank(&mut self) {
        if let Some(next) = self.queued.take() { self.visible = next; }
        if let Some(next) = self.yesno_queued.take() { self.yesno_visible = next; }
    }
    pub(in super::super) fn draw(&self, game: &FireRedGame, fb: &mut FrameBuffer, fade: u8) {
        let mut layer = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::new(0, 0, 0, 0));
        crate::battle::set_user_frame_type(game.frame_type);
        for (w, x, y) in [(&self.visible, 152, 8), (&self.yesno_visible, 168, 72)] {
            if let Some(w) = w { super::super::super::super::party_mail_game::draw_window(&mut layer, w, x, y); }
        }
        super::super::super::super::field_tutor_game::blend_layer(fb, &layer, fade);
    }
}
