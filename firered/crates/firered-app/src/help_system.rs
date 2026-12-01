//! Original global HELP callback and its list controller.
//! ReadKeys, the main-loop music poll, and VBlank remain outside this callback.
use crate::help_content::{self as content, Context, MenuItem, ProgressFacts, Topic};
use crate::help_render::HelpRender;
use dotzuki_engine::render::FrameBuffer;

const A: u16 = 1;
const B: u16 = 2;
const RIGHT: u16 = 0x10;
const LEFT: u16 = 0x20;
const UP: u16 = 0x40;
const DOWN: u16 = 0x80;
const R: u16 = 0x100;
const SHOULDERS: u16 = 0x300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    StopSePlayer(u8),
    PlaySe(u16),
    BgmVolume(u16),
    SaveCallbacks,
    SaveMapTiles,
    SaveMapGpuRegs,
    SaveMapTextColors,
    LoadHelpGraphics,
    EnableHelpDisplay,
    RestoreMapTiles,
    FillPalettesWithHelpBackdrop,
    RestoreMapTextColors,
    RestoreGpuRegs,
    RestoreCallbacks,
    SetSeenIntroFlag,
}

pub(crate) struct Facts<'a> {
    pub button_mode: u8,
    pub remote_link_players: u8,
    pub suppress_volume_reduction: u8,
    pub save_status: u8,
    pub saved_seen_intro: bool,
    pub progress: &'a ProgressFacts,
}

/// All fields that persist between original HELP calls stay here, including
/// the deliberately retained level/topic and global input-delay byte.
pub(crate) struct HelpSystem {
    pub video_state: u8,
    pub in_help: u8,
    pub enabled: u8,
    pub r_toggle_disabled: u8,
    pub context: u16,
    pub context_backup: u16,
    pub seen_intro: u8,
    pub save_status: u8,
    pub level: u8,
    pub topic: u8,
    pub scroll_main: u8,
    pub scroll_sub: u8,
    pub menu_state: u8,
    pub items_above: u8,
    pub cursor_pos: u8,
    pub max_showed: u8,
    pub left: u8,
    pub top: u8,
    pub input_delay: u8,
    pub items: Vec<MenuItem>,
    pub renderer: HelpRender,
    saved_text_colors: [u8; 3],
    last_underlay: Option<FrameBuffer>,
}

impl Default for HelpSystem {
    fn default() -> Self {
        Self {
            video_state: 0, in_help: 0, enabled: 0, r_toggle_disabled: 0,
            context: 0, context_backup: 0, seen_intro: 0, save_status: 0,
            level: 0, topic: 0, scroll_main: 0, scroll_sub: 0, menu_state: 0,
            items_above: 0, cursor_pos: 0, max_showed: 0, left: 0, top: 0,
            input_delay: 0, items: Vec::new(), renderer: HelpRender::new(),
            saved_text_colors: [0; 3], last_underlay: None,
        }
    }
}

impl HelpSystem {
    pub(crate) fn set_context_dont_check_battle(&mut self, context: u16) {
        self.context = context;
    }

    pub(crate) fn set_context(&mut self, context: u8) {
        if (23..=26).contains(&self.context) && matches!(context, 5..=9) {
            return;
        }
        self.context = u16::from(context);
    }

    pub(crate) fn backup_context(&mut self) { self.context_backup = self.context; }
    pub(crate) fn restore_context(&mut self) { self.context = self.context_backup; }
    pub(crate) fn disable(&mut self) { self.enabled = 0; }
    pub(crate) fn enable(&mut self, quest_log_playback: bool) {
        if !quest_log_playback { self.enabled = 1; self.r_toggle_disabled = 0; }
    }

    /// RunHelpSystemCallback returns the resulting state. State 8 restores
    /// callbacks and permits those very callbacks to run in this same call.
    pub(crate) fn callback(&mut self, new: u16, repeated: u16, facts: &Facts<'_>) -> Vec<Effect> {
        let mut effects = Vec::new();
        match self.video_state {
            0 => {
                self.in_help = 0;
                if facts.button_mode != 0 || (new & R != 0 && self.r_toggle_disabled == 1) {
                    return effects;
                }
                if new & SHOULDERS != 0 {
                    if facts.remote_link_players == 1 || self.enabled == 0 {
                        effects.push(Effect::PlaySe(252));
                        return effects;
                    }
                    // Context35 and non-original IDs have no defined source
                    // builder. Reject them defensively, without inventing a
                    // successful source list for the unused zero-mask entry.
                    if Context::from_raw(self.context).is_none_or(|c| content::main_items(c).is_empty()) {
                        effects.push(Effect::PlaySe(252));
                        return effects;
                    }
                    effects.extend([Effect::StopSePlayer(1), Effect::StopSePlayer(2), Effect::PlaySe(250)]);
                    if facts.suppress_volume_reduction == 0 { effects.push(Effect::BgmVolume(128)); }
                    effects.push(Effect::SaveCallbacks);
                    self.in_help = 1;
                    self.video_state = 1;
                }
            }
            1 => {
                self.saved_text_colors = self.renderer.text_colors();
                effects.extend([Effect::SaveMapTiles, Effect::SaveMapGpuRegs, Effect::SaveMapTextColors]);
                self.video_state = 2;
            }
            2 => {
                self.renderer.load_bg_assets();
                effects.push(Effect::LoadHelpGraphics);
                self.video_state = 3;
            }
            3 => {
                self.renderer.buffer_fill_map_with_tile1ff();
                self.renderer.fill_panel3();
                self.renderer.fill_panel2();
                self.renderer.print_top_left(common("gString_Help"));
                self.renderer.show_word_help(true);
                let welcome = self.seen_intro != 1
                    && !(!matches!(facts.save_status, 0 | 2) && facts.saved_seen_intro);
                if welcome {
                    self.seen_intro = 1;
                    effects.push(Effect::SetSeenIntroFlag);
                    self.print_welcome();
                } else {
                    self.welcome_end();
                }
                self.renderer.show_header_footer_lines_lighter(true);
                self.renderer.show_vertical_black_bars(true);
                self.renderer.commit();
                self.video_state = 4;
            }
            4 => {
                effects.push(Effect::EnableHelpDisplay);
                self.video_state = 5;
            }
            5 => {
                if !self.menu_callback(new, repeated, facts.progress, &mut effects) {
                    effects.push(Effect::PlaySe(251));
                    self.video_state = 6;
                }
            }
            6 => {
                effects.extend([Effect::RestoreMapTiles, Effect::FillPalettesWithHelpBackdrop]);
                self.video_state = 7;
            }
            7 => {
                if facts.suppress_volume_reduction == 0 { effects.push(Effect::BgmVolume(256)); }
                let [fg, bg, shadow] = self.saved_text_colors;
                self.renderer.generate_font_half_row_lookup_table(fg, bg, shadow);
                effects.extend([Effect::RestoreMapTextColors, Effect::RestoreGpuRegs]);
                self.video_state = 8;
            }
            8 => {
                effects.push(Effect::RestoreCallbacks);
                self.in_help = 0;
                self.video_state = 0;
            }
            _ => {}
        }
        effects
    }

    fn print_welcome(&mut self) {
        self.print_controls("gText_HelpSystemControls_A_Next");
        self.renderer.fill_panel1();
        self.renderer.print_text_at(common("Help_Text_Greetings"), 0, 0);
        self.renderer.show_main(true);
        self.renderer.show_controls(true);
        self.menu_state = 9;
    }

    fn welcome_end(&mut self) {
        self.level = 0;
        self.scroll_main = 0;
        self.items_above = 0;
        self.cursor_pos = 0;
        self.build_main();
        self.menu_state = 0;
    }

    fn print_controls(&mut self, symbol: &str) {
        self.renderer.fill_panel2();
        self.renderer.print_right_control(common(symbol));
    }

    fn init_list_controller(&mut self, above: u8, cursor: u8) {
        self.items_above = above;
        self.cursor_pos = cursor;
        self.menu_state = 0;
        self.max_showed = self.max_showed.min(self.items.len() as u8);
        self.renderer.show_main(false);
        self.renderer.fill_panel1();
        self.print_list();
        self.place_cursor();
    }

    fn build_main(&mut self) {
        let context = Context::from_raw(self.context).expect("defined HELP context");
        self.items = content::main_items(context);
        self.max_showed = self.items.len() as u8;
        self.left = 0;
        self.top = 4;
        self.print_controls("gText_HelpSystemControls_PickOkEnd");
        self.init_list_controller(0, self.scroll_main);
        self.print_topic_mouseover();
        self.renderer.show_main(true);
        self.renderer.show_controls(true);
    }

    fn build_submenu(&mut self, progress: &ProgressFacts) {
        self.renderer.main_brightness(false);
        self.renderer.show_header_line_darker_footer_style(false);
        self.renderer.show_header_footer_lines_lighter(true);
        let context = Context::from_raw(self.context).expect("defined HELP context");
        let topic = Topic::from_raw(self.topic).expect("selected HELP topic");
        self.items = content::submenu_items(context, topic, progress);
        self.max_showed = 7;
        self.left = 0;
        self.top = 21;
        self.print_controls("gText_HelpSystemControls_PickOkCancel");
        self.init_list_controller(self.items_above, self.cursor_pos);
        self.renderer.print_text_at(content::topic_label(topic).encoded, 0, 0);
        self.renderer.show_main(true);
        self.renderer.show_controls(true);
    }

    fn print_list(&mut self) {
        let labels: Vec<_> = self.items.iter().map(|item| item.text.encoded).collect();
        self.renderer.print_list_menu_items(&labels, usize::from(self.items_above),
            usize::from(self.max_showed), self.left, self.top);
    }

    fn place_cursor(&mut self) {
        self.renderer.place_list_menu_cursor(self.left, self.top, self.cursor_pos,
            common("gText_SelectorArrow2"));
    }

    fn print_topic_mouseover(&mut self) {
        let index = self.items[usize::from(self.items_above) + usize::from(self.cursor_pos)].index;
        let topic = Topic::from_raw(if index == -2 { 5 } else { index as u8 }).expect("main HELP topic");
        self.renderer.print_tooltip(content::topic_description(topic).encoded);
        self.renderer.show_tooltip(true);
    }

    fn update_arrows(&mut self) {
        let total = self.items.len() as u8;
        if total > 7 {
            self.renderer.show_arrows(0, false);
            if self.items_above == 0 {
                self.renderer.show_arrows(1, true);
            } else if self.items_above == total - 7 {
                self.renderer.show_arrows(0, true);
            } else {
                self.renderer.show_arrows(0, true);
                self.renderer.show_arrows(1, true);
            }
        }
    }

    /// TryMoveCursor1 returns bit1 for cursor changes, bit2 for scroll changes.
    fn try_move_cursor_one(&mut self, down: bool) -> u8 {
        let shown = self.max_showed;
        if !down {
            let middle = if shown == 1 { 0 } else { shown - (shown / 2 + (shown & 1)) - 1 };
            if self.items_above == 0 {
                if self.cursor_pos == 0 { return 0; }
                self.cursor_pos -= 1;
                return 1;
            }
            if self.cursor_pos > middle { self.cursor_pos -= 1; 1 }
            else { self.items_above -= 1; 2 }
        } else {
            let middle = if shown == 1 { 0 } else { shown / 2 + (shown & 1) };
            if self.items_above == self.items.len() as u8 - shown {
                if self.cursor_pos >= shown - 1 { return 0; }
                self.cursor_pos += 1;
                return 1;
            }
            if self.cursor_pos < middle { self.cursor_pos += 1; 1 }
            else { self.items_above += 1; 2 }
        }
    }

    /// False means something moved (the source caller then plays SELECT).
    fn move_cursor(&mut self, by: u8, down: bool) -> bool {
        let old_cursor = self.cursor_pos;
        let mut flags = 0;
        for _ in 0..by { flags |= self.try_move_cursor_one(down); }
        match flags {
            0 => return true,
            1 => {
                self.renderer.remove_selection_cursor_at(self.left, self.top, old_cursor);
                self.place_cursor();
            }
            _ if self.level == 1 => {
                self.input_delay = 2;
                self.renderer.fill_panel1();
                self.print_list();
                self.place_cursor();
                let topic = Topic::from_raw(self.topic).expect("HELP topic");
                self.renderer.print_text_at(content::topic_label(topic).encoded, 0, 0);
                self.update_arrows();
            }
            _ => {
                self.renderer.show_main(false);
                self.renderer.fill_panel1();
                self.print_list();
                self.place_cursor();
                self.renderer.show_main(true);
            }
        }
        self.renderer.commit();
        false
    }

    fn menu_input(&mut self, new: u16, repeated: u16, effects: &mut Vec<Effect>) -> i32 {
        if self.input_delay != 0 { self.input_delay -= 1; return -1; }
        if new & A != 0 {
            effects.push(Effect::PlaySe(5));
            return self.items[usize::from(self.items_above) + usize::from(self.cursor_pos)].index;
        }
        if new & B != 0 { effects.push(Effect::PlaySe(5)); return -2; }
        if new & SHOULDERS != 0 { return -6; }
        for (mask, by, down, result) in [(UP, 1, false, -4), (DOWN, 1, true, -5),
            (LEFT, 7, false, -4), (RIGHT, 7, true, -5)] {
            if repeated & mask != 0 {
                if !self.move_cursor(by, down) { effects.push(Effect::PlaySe(5)); }
                return result;
            }
        }
        -1
    }

    fn menu_callback(&mut self, new: u16, repeated: u16, progress: &ProgressFacts,
        effects: &mut Vec<Effect>) -> bool {
        match self.menu_state {
            8 => self.print_welcome(),
            9 => {
                if new & A != 0 { effects.push(Effect::PlaySe(5)); self.menu_state = 10; }
            }
            10 => self.welcome_end(),
            0 => match self.menu_input(new, repeated, effects) {
                -6 | -2 => return false,
                -5 | -4 => self.print_topic_mouseover(),
                -3 | -1 => {},
                index => { self.topic = index as u8; self.menu_state = 1; }
            },
            1 => {
                self.level = 1;
                self.scroll_main = self.cursor_pos;
                self.items_above = 0;
                self.cursor_pos = 0;
                self.build_submenu(progress);
                self.update_arrows();
                self.input_delay = 2;
                self.menu_state = 3;
            }
            2 => {
                self.renderer.show_arrows(0, false);
                self.renderer.show_arrows(1, false);
                self.level = 0;
                self.build_main();
                self.menu_state = 0;
            }
            3 => match self.menu_input(new, repeated, effects) {
                -6 => return false,
                -2 => self.menu_state = 2,
                -5..=-1 => {},
                index => { self.scroll_sub = index as u8; self.menu_state = 4; }
            },
            4 => {
                self.level = 2;
                self.renderer.show_main(false);
                self.renderer.fill_panel1();
                self.print_controls("gText_HelpSystemControls_AorBtoCancel");
                self.renderer.main_brightness(true);
                self.renderer.show_header_footer_lines_darker(true);
                let topic = Topic::from_raw(self.topic).expect("selected HELP topic");
                let item = content::item(topic, self.scroll_sub).expect("selected HELP item");
                self.renderer.print_question_and_answer_pair(item.label.encoded, item.body.encoded);
                self.renderer.show_main(true);
                self.renderer.show_controls(true);
                self.menu_state = 6;
            }
            5 => {
                self.level = 1;
                self.build_submenu(progress);
                self.update_arrows();
                self.input_delay = 2;
                self.menu_state = 3;
            }
            6 => {
                if new & (A | B) != 0 { effects.push(Effect::PlaySe(5)); self.menu_state = 5; }
                else if new & SHOULDERS != 0 { return false; }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn record_underlay(&mut self, frame: &FrameBuffer) {
        if self.video_state != 0 { return; }
        if let Some(old) = &mut self.last_underlay {
            if old.width() == frame.width() && old.height() == frame.height() {
                copy_frame(frame, old);
                return;
            }
        }
        self.last_underlay = Some(frame.clone());
    }

    /// Source display gate, using the resulting state after this callback.
    /// Closed states 2..4,7..8 use PLTT[0]=HELP palette15 (blue), not black.
    pub(crate) fn draw_if_owned(&self, frame: &mut FrameBuffer) -> bool {
        match self.video_state {
            0 => return false,
            1 => { if let Some(old) = &self.last_underlay { copy_frame(old, frame); } },
            5 | 6 => self.renderer.draw_exact(frame),
            _ => frame.clear(HelpRender::blank_color()),
        }
        true
    }

    pub(crate) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({"video_state":self.video_state,"in_help":self.in_help,
            "enabled":self.enabled,"r_toggle_disabled":self.r_toggle_disabled,
            "context":self.context,"backup_context":self.context_backup,"seen_intro":self.seen_intro,
            "save_status":self.save_status,"level":self.level,"topic":self.topic,
            "scroll_main":self.scroll_main,"scroll_sub":self.scroll_sub,"menu_state":self.menu_state,
            "items_above":self.items_above,"cursor_pos":self.cursor_pos,"max_showed":self.max_showed,
            "left":self.left,"top":self.top,"input_delay":self.input_delay,
            "items":self.items.iter().map(|item|item.index).collect::<Vec<_>>(),
            "commits":self.renderer.commit_count()})
    }
}

fn common(symbol: &str) -> &'static [u8] {
    content::common_text(symbol).expect("original embedded HELP string").encoded
}

fn copy_frame(from: &FrameBuffer, to: &mut FrameBuffer) {
    assert_eq!((from.width(), from.height()), (to.width(), to.height()));
    for y in 0..from.height() {
        to.row_slice_mut(y).expect("frame row").copy_from_slice(from.row_slice(y).expect("frame row"));
    }
    to.mark_all_dirty();
}

#[cfg(test)]
#[path = "tests/help_system_original_c_conformance_tests.rs"]
mod original_c_conformance_tests;
