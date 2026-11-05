//! Party action windows and the priority-1 Task_PrintAndWaitForText.
use super::Video;
use crate::{
    battle_sendout::backgrounds::Window,
    mail_message::{MailMessage, Sound},
};
use dotzuki_renderer::input::InputState;
use firered_data::{field_text_native as text, Mon};

// Reuse the original standard palettes already extracted and ROM-verified by
// the slot-machine converter; the tiles/user frames are shared text assets.
const HELP_PALETTE: &[u8] =
    include_bytes!("../../../../../assets/slot_machine_original/stdpal_2.gbapal");
const STD_PALETTE: &[u8] =
    include_bytes!("../../../../../assets/slot_machine_original/stdpal_3.gbapal");
const PROMPT: usize = 8;
const ACTIONS: usize = 9;

#[derive(Clone, Copy, Debug)]
enum Prompt {
    Choose,
    DoWhat,
}
#[derive(Clone, Copy, Debug)]
struct Actions {
    egg: bool,
    cursor: usize,
}

#[derive(Default)]
pub(super) struct Menus {
    prompt: Option<Prompt>,
    actions: Option<Actions>,
    pub(super) printer: Option<MailMessage>,
    // Summary's loading CB2 installs Task_TryCreateSelectionWindow. Its
    // first RunTasks is later, and does not wait for the entry fade to end.
    prepare_actions: Option<bool>,
}

#[derive(Clone, Copy)]
pub(crate) enum Refusal {
    NoEnergy,
    AlreadyInBattle,
    AlreadySelected,
    CantSwitch,
}

fn raw(label: &str) -> &'static [u8] {
    text::source(label).expect("original party menu source")
}

impl Video {
    pub(crate) fn use_shift_actions(&mut self) {
        self.shift_actions = true;
        if matches!(self.menus.prompt, Some(Prompt::Choose)) { self.show_prompt(Prompt::Choose); }
    }

    pub(super) fn load_menu_windows(&mut self, return_actions: Option<bool>) {
        let frame = usize::from(crate::battle::user_frame_type());
        self.backgrounds.queue_static_tiles(
            0x4f * 32,
            firered_data::text_window_native::user_frame(frame as u8),
        );
        self.backgrounds
            .queue_static_tiles(0x58 * 32, &firered_data::text_window_native::STANDARD_FRAME);
        let rgb555 = |colors: &[[u8; 3]; 16]| {
            colors.map(|[r, g, b]| {
                u16::from(r >> 3) | u16::from(g >> 3) << 5 | u16::from(b >> 3) << 10
            })
        };
        self.sprites.palettes().load(
            13 * 16,
            &rgb555(&firered_data::text_window_gen::USER_FRAME_PALETTES[frame]),
        );
        self.sprites
            .palettes()
            .load(14 * 16, &rgb555(&firered_data::text_codes::WINDOW_PALETTE));
        for (bank, bytes) in [(12, HELP_PALETTE), (15, STD_PALETTE)] {
            let colors: Vec<_> = bytes
                .chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .collect();
            self.sprites.palettes().load(bank * 16, &colors);
        }
        // Native AddWindow reuses these two IDs throughout this menu visit.
        self.backgrounds
            .windows
            .push(Window::new([2, 1, 17, 21, 2, 15, 0x24f]));
        self.backgrounds
            .windows
            .push(Window::new([2, 19, 13, 10, 6, 14, 0x2bf]));
        self.menus.prepare_actions = return_actions;
        self.show_prompt(if return_actions.is_some() {
            Prompt::DoWhat
        } else {
            Prompt::Choose
        });
    }

    fn remove_prompt(&mut self) {
        if self.menus.prompt.take().is_some() {
            self.backgrounds.clear_window_frame(PROMPT);
            self.backgrounds.queue_anim_map(2, 0x800);
        }
    }

    fn show_prompt(&mut self, prompt: Prompt) {
        self.remove_prompt();
        let (width, base, label) = match prompt {
            Prompt::Choose if self.shift_actions && self.choose_or_cancel => (21, 0x24f, "gText_ChoosePokemonCancel"),
            Prompt::Choose => (21, 0x24f, "gText_ChoosePokemon"),
            Prompt::DoWhat => (16, 0x279, "gText_DoWhatWithPokemon"),
        };
        self.backgrounds.windows[PROMPT] = Window::new([2, 1, 17, width, 2, 15, base]);
        self.backgrounds.draw_window_frame(PROMPT, 0x58, 15);
        self.backgrounds.windows[PROMPT].print(0, 2, raw(label), 2, [1, 2, 3]);
        self.backgrounds.queue_window_tiles(PROMPT);
        self.backgrounds.queue_anim_map(2, 0x800);
        self.menus.prompt = Some(prompt);
    }

    pub(crate) fn open_actions(&mut self, egg: bool) {
        // CreateSelectionWindow clears the wider old prompt BEFORE painting
        // the overlapping action frame, then creates the narrower prompt.
        self.remove_prompt();
        let rows: &[&str] = if egg {
            &["gText_Summary5", "gFameCheckerText_Cancel"]
        } else if self.shift_actions {
            &["gText_Shift", "gText_Summary5", "gFameCheckerText_Cancel"]
        } else {
            &["gText_SendOut", "gText_Summary5", "gFameCheckerText_Cancel"]
        };
        let height = rows.len() as u16 * 2;
        self.backgrounds.windows[ACTIONS] =
            Window::new([2, 19, 19 - height, 10, height, 14, 0x2bf]);
        self.backgrounds.draw_window_frame(ACTIONS, 0x4f, 13);
        for (row, label) in rows.iter().enumerate() {
            self.backgrounds.windows[ACTIONS].print(
                8,
                row as i32 * 16 + 2,
                raw(label),
                2,
                [1, 2, 3],
            );
        }
        self.menus.actions = Some(Actions { egg, cursor: 0 });
        self.move_action_cursor(0);
        self.show_prompt(Prompt::DoWhat);
    }

    pub(crate) fn move_action_cursor(&mut self, cursor: usize) {
        let action = self
            .menus
            .actions
            .as_mut()
            .expect("native party action window");
        assert!(cursor < if action.egg { 2 } else { 3 });
        let window = &mut self.backgrounds.windows[ACTIONS];
        window.fill_rect(0, action.cursor as i32 * 16 + 2, 8, 14, 1);
        window.print(0, cursor as i32 * 16 + 2, &[0xef, 255], 2, [1, 2, 3]);
        action.cursor = cursor;
        self.backgrounds.queue_window_tiles(ACTIONS);
    }

    /// CursorCB_SendMon removes only the action list before starting its
    /// fade. The DoWhat prompt remains; SUMMARY retains both windows.
    pub(crate) fn remove_actions(&mut self) {
        if self.menus.actions.take().is_some() {
            self.backgrounds.clear_window_frame(ACTIONS);
            self.backgrounds.queue_anim_map(2, 0x800);
        }
    }

    pub(crate) fn cancel_actions(&mut self) {
        self.remove_actions();
        self.remove_prompt();
        self.show_prompt(Prompt::Choose);
    }

    pub(crate) fn refuse(&mut self, mon: &Mon, reason: Refusal, speed: u8) {
        let label = match reason {
            Refusal::NoEnergy => "gText_PkmnHasNoEnergy",
            Refusal::AlreadyInBattle => "gText_PkmnAlreadyInBattle",
            Refusal::AlreadySelected => "gText_PkmnAlreadySelected",
            Refusal::CantSwitch => "gText_PkmnCantSwitchOut",
        };
        let mut name = firered_data::hall_of_fame::encode_nickname(mon).to_vec();
        name.push(255);
        let ctx = text::Context {
            player: vec![255],
            rival: vec![255],
            strings: [name, vec![255], vec![255]],
            female: false,
        };
        let bytes = text::expand(raw(label), &ctx).expect("original party refusal expansion");
        self.refuse_raw(bytes, speed);
    }

    pub(crate) fn refuse_raw(&mut self, bytes: Vec<u8>, speed: u8) {
        self.remove_actions();
        self.remove_prompt();
        self.backgrounds.draw_window_frame(6, 0x4f, 13);
        let mut printer = MailMessage::party(bytes, speed).expect("original party refusal printer");
        if let Some(old) = &self.menus.printer {
            printer.reuse_window(old).unwrap();
        }
        self.backgrounds.windows[6].sync_printer(printer.cpu_window());
        self.menus.printer = Some(printer);
        // Removal of the old windows already scheduled the BG2 map copy.
    }

    pub(crate) fn refusal_finished(&self) -> bool {
        self.menus
            .printer
            .as_ref()
            .is_some_and(|printer| !printer.active())
    }

    pub(crate) fn return_after_refusal(&mut self) {
        assert!(self.refusal_finished());
        self.backgrounds.clear_window_frame(6);
        self.menus.printer = None;
        self.show_prompt(Prompt::Choose);
    }

    /// Main party input/task runs first. A newly created priority-1 text
    /// task runs later in that same frame; its EOS is observed by main only
    /// next frame. KEEP_OPEN is TRUE for both send-out refusals.
    pub(crate) fn run_text_tasks(&mut self, input: &InputState, se_playing: bool) -> Vec<Sound> {
        if let Some(egg) = self.menus.prepare_actions.take() {
            self.open_actions(egg);
        }
        let Some(printer) = self
            .menus
            .printer
            .as_mut()
            .filter(|printer| printer.active())
        else {
            return Vec::new();
        };
        let copies = printer.copy_count();
        printer
            .run(input, se_playing)
            .expect("native party text callback");
        self.backgrounds.windows[6].sync_printer(printer.cpu_window());
        if printer.copy_count() != copies {
            self.backgrounds.queue_window_tiles(6);
        }
        printer.take_sounds()
    }

    pub(super) fn menu_debug(&self) -> serde_json::Value {
        let hash = |bytes: &[u8]| {
            bytes.iter().fold(2166136261u32, |h, &b| {
                (h ^ u32::from(b)).wrapping_mul(16777619)
            })
        };
        serde_json::json!({
            "prompt": self.menus.prompt.map(|p|format!("{p:?}")),
            "shift": self.shift_actions,
            "action": self.menus.actions.map(|a|[usize::from(a.egg), a.cursor]),
            "prepare_actions": self.menus.prepare_actions,
            "printer": self.menus.printer.as_ref().map(MailMessage::debug_snapshot),
            "map": [hash(&self.backgrounds.planes[2].cpu_map.iter().flat_map(|w|w.to_le_bytes()).collect::<Vec<_>>()),
                hash(&self.backgrounds.vram[0xe000..0xf000])],
            "message_pixels": [hash(&self.backgrounds.windows[6].pixels), hash(&self.backgrounds.vram[0x1df*32..0x24f*32])],
        })
    }
}
