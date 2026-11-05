//! Four Island's ShowDaycareLevelMenu: ListMenuDummyTask0 and input task3.
//! The shared field callback runs input after scripts; BG copies publish at
//! VBlank. Windows are host buffers, not a second native window/VRAM registry.
use super::{FireRedGame, ScriptEngine, ScriptWait};
use crate::{field_tasks::Function, storage_item_bag::BagPosition};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::GbButton;
use firered_data::{pokedex::Gender, DaycareSlot, Pokedex, TextWindow};
use std::sync::Arc;

#[derive(Clone)]
struct Window {
    text: TextWindow,
    frame: Arc<[Rgba]>,
}

struct Session {
    caller: ScriptEngine,
    list_task: u8,
    handler_task: u8,
    position: BagPosition,
}

#[derive(Default)]
pub(super) struct Menu {
    session: Option<Session>,
    cpu: Option<Window>,
    pending: bool,
    visible: Option<Window>,
    #[cfg(test)]
    events: Vec<&'static str>,
}

impl Menu {
    pub(super) fn active(&self) -> bool {
        self.session.is_some()
    }

    pub(super) fn vblank(&mut self) {
        if std::mem::take(&mut self.pending) {
            self.visible = self.cpu.clone();
        }
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        let Some(window) = &self.visible else { return };
        for (i, &color) in window.frame.iter().enumerate() {
            if color.a != 0 {
                fb.set_pixel(88 + (i % 152) as u32, (i / 152) as u32, color);
            }
        }
        for y in 0..40 {
            for x in 0..136 {
                let color = firered_data::text_codes::WINDOW_PALETTE[window.text.at(x, y) as usize];
                fb.set_pixel(
                    96 + x as u32,
                    8 + y as u32,
                    Rgba::rgb(color[0], color[1], color[2]),
                );
            }
        }
    }

    fn record(&mut self, _event: &'static str) {
        #[cfg(test)]
        self.events.push(_event);
    }
}

fn print(window: &mut TextWindow, x: i32, y: i32, raw: &[u8]) -> Result<(), String> {
    crate::native_menu_text::walk_text(raw, 3, [1, 2, 3], |dx, dy, color| {
        window.set(x + dx, y + dy, color);
    })?;
    Ok(())
}

/// DayCare_GetBoxMonNickname / AppendMonGenderSymbol. The original copies
/// ten encoded bytes, then appends the gender only if it is not unambiguous.
fn nickname(slot: &DaycareSlot, dex: &Pokedex) -> Vec<u8> {
    let mut raw: Vec<_> = firered_data::hall_of_fame::encode_nickname(&slot.mon)
        .into_iter()
        .take_while(|&b| b != 255)
        .collect();
    let (male, female) = (raw.contains(&0xb5), raw.contains(&0xb6));
    match slot.mon.gender_with(dex) {
        Gender::Male if !male || female => raw.push(0xb5),
        Gender::Female if !female || male => raw.push(0xb6),
        _ => {}
    }
    raw.push(255);
    raw
}

fn text_window(slots: [&DaycareSlot; 2], dex: &Pokedex) -> Result<TextWindow, String> {
    let mut window = TextWindow::new(136, 40, 1);
    for (row, slot) in slots.into_iter().enumerate() {
        let y = row as i32 * 14;
        print(&mut window, 8, y, &nickname(slot, dex))?;
        // gText_Lv is an extra glyph, not two Latin letters. The level is
        // computed from boxed EXP + steps, without withdrawing/recalculating.
        let mut level = vec![0xf9, 5];
        level.extend(
            slot.level_after_steps(dex)
                .to_string()
                .bytes()
                .map(|b| 0xa1 + b - b'0'),
        );
        level.push(255);
        let x = 132 - crate::help_render::string_width(3, &level);
        print(&mut window, x, y, &level)?;
    }
    print(
        &mut window,
        8,
        28,
        &firered_data::field_text_native::literal_buffer("EXIT")?,
    )?;
    print(&mut window, 0, 0, &[0xef, 255])?;
    Ok(window)
}

impl FireRedGame {
    pub(super) fn show_daycare_level_menu(&mut self, caller: ScriptEngine) {
        if self.daycare_level_menu.active() {
            self.script_field_engine_fault(
                Some(caller),
                "Day-Care level menu already active".into(),
            );
            return;
        }
        let Some(slots) = self
            .daycare_four_island
            .as_ref()
            .zip(self.daycare2.as_ref())
        else {
            self.script_field_engine_fault(
                Some(caller),
                "Day-Care level menu requires two boarded mons".into(),
            );
            return;
        };
        if self
            .native_field_tasks
            .pool
            .slots
            .iter()
            .filter(|t| !t.active)
            .count()
            < 2
        {
            self.script_field_engine_fault(
                Some(caller),
                "Day-Care menu task pool exhausted".into(),
            );
            return;
        }
        let text = match text_window([slots.0, slots.1], &self.pokedex) {
            Ok(text) => text,
            Err(error) => {
                self.script_field_engine_fault(Some(caller), error);
                return;
            }
        };
        // LoadStdWindowFrameGfx uses the saved user frame, palette14. The
        // window's indexed text uses palette15; snapshot both at creation.
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(152, 56),
            Rgba::new(0, 0, 0, 0),
        );
        let previous = crate::battle::user_frame_type();
        crate::battle::set_user_frame_type(self.frame_type);
        crate::battle::draw_user_window(&mut fb, 8, 8, 136, 40);
        crate::battle::set_user_frame_type(previous);
        let frame = (0..56)
            .flat_map(|y| (0..152).map(move |x| (x, y)))
            .map(|(x, y)| fb.get_pixel(x, y).unwrap())
            .collect::<Vec<_>>()
            .into();
        let list_task = self
            .native_field_tasks
            .pool
            .create(Function::ListMenuDummy, 0);
        self.daycare_level_menu.cpu = Some(Window { text, frame });
        self.daycare_level_menu.pending = true;
        let handler_task = self
            .native_field_tasks
            .pool
            .create(Function::HandleDaycareLevelMenuInput, 3);
        self.native_field_tasks.pool.slots[handler_task as usize].data[0] = i16::from(list_task);
        self.daycare_level_menu.session = Some(Session {
            caller,
            list_task,
            handler_task,
            position: BagPosition::default(),
        });
    }

    pub(super) fn run_daycare_level_menu_task(&mut self, id: u8) {
        // RunTasks sees the key channels sampled before field CB1 masking.
        let input = self.native_field_message_keys();
        let new = u16::from(input.is_just_pressed(GbButton::A))
            | (u16::from(input.is_just_pressed(GbButton::B)) << 1);
        let repeated = self.native_field_message_repeated_keys();
        let menu = &mut self.daycare_level_menu;
        let Some(session) = &mut menu.session else {
            return;
        };
        if session.handler_task != id {
            return;
        }
        let previous = session.position.row;
        let (choice, moved) = session.position.process(new, repeated, 3, 3, false);
        if moved {
            let window = menu.cpu.as_mut().expect("live Day-Care menu window");
            // ListMenuErasePrintedCursor uses FONT_NORMAL_COPY_2's 8x14 cell.
            window.text.fill_rect(0, i32::from(previous) * 14, 8, 14, 1);
            print(
                &mut window.text,
                0,
                i32::from(session.position.row) * 14,
                &[0xef, 255],
            )
            .expect("original cursor glyph");
            menu.pending = true;
            self.sfx.play(firered_data::sfx::SE_SELECT);
        }
        if choice == -1 {
            return;
        }
        let session = menu.session.take().unwrap();
        self.vars
            .set("VAR_RESULT", if choice == -2 { 2 } else { choice as u16 });
        self.native_field_tasks.pool.destroy(session.list_task);
        menu.record("destroy_list");
        menu.cpu.as_mut().unwrap().text.fill(0);
        menu.pending = true;
        menu.record("clear_window");
        menu.cpu = None;
        menu.record("remove_window");
        self.native_field_tasks.pool.destroy(id);
        menu.record("destroy_handler");
        menu.record("enable");
        match session.caller {
            ScriptEngine::Native => self.native_script_enable(),
            ScriptEngine::Legacy => {
                self.script_lock = true;
                if let Some(run) = &mut self.script_run {
                    if run.engine == ScriptEngine::Legacy
                        && run.wait == ScriptWait::DaycareLevelMenu
                    {
                        run.wait = ScriptWait::None;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
