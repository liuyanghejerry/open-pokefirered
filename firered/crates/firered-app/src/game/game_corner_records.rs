//! Two Island's local results windows, from pokemon_jump.c and dodrio_berry_picking.c.
use super::*;
use crate::field_tasks::Function;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Jump,
    Berries,
}

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Jump => "pokemon_jump_records",
            Self::Berries => "dodrio_berry_picking_records",
        }
    }
}

#[derive(Clone, Copy)]
struct Board {
    kind: Kind,
    values: [u32; 3],
}

#[derive(Default)]
pub(super) struct Window {
    caller: Option<ScriptEngine>,
    pending: Option<Board>,
    visible: Option<Board>,
}

impl Window {
    pub(super) fn active(&self) -> bool { self.caller.is_some() }
    pub(super) fn kind(&self) -> Option<Kind> { self.visible.map(|board| board.kind) }
    pub(super) fn vblank(&mut self) { self.visible = self.pending; }

    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        let Some(board) = self.visible else { return };
        let (title, labels, x, top, height, ys, number_y, right, digits) = match board.kind {
            Kind::Jump => ("POKéMON JUMP RECORDS", ["Jumps in a row:", "Best score:", "EXCELLENTS in a row:"],
                0, 0, 9, [20, 34, 48], [20, 34, 48], 222, [5, 5, 5]),
            Kind::Berries => ("DODRIO BERRY-PICKING RECORDS", ["BERRIES picked:", "Best score:", "BERRIES picked in a row with\nfive players:"],
                1, 1, 11, [24, 40, 56], [24, 40, 70], 224, [4, 7, 4]),
        };
        draw_std_tiles_window(fb, 8, 8, 224, height * 8);
        let (ink, shadow) = (text_window_ink(), text_window_shadow());
        crate::battle::draw_text_shadow_ls(fb, 8 + x, 8 + top, title, ink, shadow, 0);
        for i in 0..3 {
            crate::battle::draw_text_lines(fb, 8 + x, 8 + ys[i], labels[i], ink, shadow, 14);
            let raw = firered_data::field_text_native::left_aligned_decimal(board.values[i], digits[i]);
            let codes: Vec<u16> = raw.into_iter().take_while(|&byte| byte != 255).map(u16::from).collect();
            let width: usize = codes.iter().map(|&code| LatinFont::width(code)).sum();
            crate::battle::draw_glyph_run(fb, 8 + right - width as i32, 8 + number_y[i], &codes, ink, shadow, 0, None);
        }
    }
}

impl FireRedGame {
    pub(super) fn show_game_corner_records(&mut self, kind: Kind, caller: ScriptEngine) {
        if self.game_corner_window.active() || !self.native_field_tasks.pool.slots.iter().any(|t| !t.active) {
            self.script_field_engine_fault(Some(caller), "Game Corner record window unavailable".into());
            return;
        }
        let scores = self.game_corner_scores;
        let values = match kind {
            Kind::Jump => [u32::from(self.pokemon_jump_best), scores.jump_score, u32::from(scores.excellents_in_row)],
            Kind::Berries => [u32::from(self.berry_picking_best), scores.picking_score, u32::from(scores.berries_in_row)],
        };
        let id = self.native_field_tasks.pool.create(Function::GameCornerRecords, 0);
        self.game_corner_window.caller = Some(caller);
        self.game_corner_window.pending = Some(Board { kind, values });
        // Both original specials call their priority-zero task's state 0 immediately.
        self.native_field_tasks.pool.slots[id as usize].data[0] = 1;
    }

    pub(crate) fn run_game_corner_records_task(&mut self, id: u8) {
        let slot = usize::from(id);
        match self.native_field_tasks.pool.slots[slot].data[0] {
            1 if self.game_corner_window.visible.is_some() => {
                self.native_field_tasks.pool.slots[slot].data[0] = 2;
            }
            2 => {
                let keys = self.native_field_message_keys();
                if keys.is_just_pressed(GbButton::A) || keys.is_just_pressed(GbButton::B) {
                    self.game_corner_window.pending = None;
                    self.native_field_tasks.pool.slots[slot].data[0] = 3;
                }
            }
            3 if self.game_corner_window.visible.is_none() => {
                self.native_field_tasks.pool.destroy(id);
                match self.game_corner_window.caller.take() {
                    Some(ScriptEngine::Native) => self.native_script_enable(),
                    Some(ScriptEngine::Legacy) => {
                        if let Some(run) = &mut self.script_run {
                            if run.wait == ScriptWait::GameCornerRecords { run.wait = ScriptWait::None; }
                        }
                    }
                    None => {}
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_corner_record_signs_show_saved_results_and_close_on_fresh_a_or_b() {
        for (kind, x, close) in [(Kind::Jump, 1, GbButton::A), (Kind::Berries, 0, GbButton::B)] {
            let mut g = crate::game::tests::game_on("TwoIsland_JoyfulGameCorner", x, 2);
            g.set_var("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 4);
            g.pokemon_jump_best = 234;
            g.berry_picking_best = 456;
            g.game_corner_scores = firered_data::save::GameCornerScores {
                jump_score: 99990, excellents_in_row: 67, picking_score: 1234567, berries_in_row: 8765,
            };
            g.actor.set_facing(Direction::Up);
            let save = g.to_save();
            let mut loaded = FireRedGame::new("PalletTown").unwrap();
            loaded.load_save(&SaveState::from_json(&save.to_json()).unwrap());
            loaded.vars.set("VAR_RESULT", 12345);
            let mut input = InputState::new();
            input.press(GbButton::A);
            for _ in 0..100 {
                loaded.update(&input);
                input.begin_frame();
            }
            let board = loaded.game_corner_window.visible.expect("sign interaction publishes the window");
            assert_eq!(board.kind.name(), kind.name());
            assert_eq!(board.values, match kind {Kind::Jump => [234, 99990, 67], Kind::Berries => [456, 1234567, 8765]});
            assert!(loaded.script_run.as_ref().is_some_and(|s| s.wait == ScriptWait::GameCornerRecords));
            assert_eq!(loaded.vars.get("VAR_RESULT"), 0, "the sign's GetQuestLogState guard ran");
            loaded.vars.set("VAR_RESULT", 12345); // the record window's close task returns no value
            input.release(GbButton::A);
            loaded.update(&input);
            input.begin_frame(); input.press(close); loaded.update(&input);
            input.begin_frame(); input.release(close);
            for _ in 0..30 { loaded.update(&input); input.begin_frame(); }
            assert!(loaded.game_corner_window.visible.is_none() && !loaded.game_corner_window.active());
            assert!(loaded.script_run.is_none() && !loaded.script_lock_all);
            assert_eq!(loaded.vars.get("VAR_RESULT"), 12345);
            assert_eq!(loaded.game_corner_scores, save.game_corner_scores);
        }
    }
}
