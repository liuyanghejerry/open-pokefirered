//! Wireless Communication Status Screen (`src/wireless_communication_status_screen.c`)
//! and Union Room Multi-Player Real-Time Chat (`src/union_room_chat.c`,
//! `src/union_room_chat_display.c`).

use crate::link_session::PeerRecord;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::font::LatinFont;
use firered_data::save::UNION_EMOJI_CHAR_MAP;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const MESSAGE_BUFFER_NCHAR: usize = 15;
pub const REGISTER_MAX_NCHAR: usize = 10;

pub const KB_PAGE_UPPER: [&str; 10] = [
    "ABCDE",
    "FGHIJ",
    "KLMNO",
    "PQRST",
    "UVWXY",
    "Z    ",
    "01234",
    "56789",
    ".,!? ",
    "-/&… ",
];

pub const KB_PAGE_LOWER: [&str; 10] = [
    "abcde",
    "fghij",
    "klmno",
    "pqrst",
    "uvwxy",
    "z    ",
    "01234",
    "56789",
    ".,!? ",
    "-/&… ",
];

pub const KB_PAGE_SYMBOLS: [&str; 10] = [
    "😏😊😠😮😡",
    "☺😈😐😫😱",
    "♣♦💧⚡◓",
    "♂♀｟｠~",
    "◐◑⚙◉💢",
    "@☸😛´`",
    "🤜🤛△⊂≫",
    "●▲■♥☽",
    "♪＋－＝|",
    "‾_;: ",
];

pub const KB_SWAP_OPTIONS: [&str; 5] = ["UPPER", "lower", "SYMBOLS", "REGISTER", "EXIT"];

/// `WirelessCommunicationStatusScreen` (`src/wireless_communication_status_screen.c`).
#[derive(Debug, Clone, Default)]
pub struct WirelessStatusScreen {
    pub trading: u32,
    pub battling: u32,
    pub union_room: u32,
    pub communicating: u32,
    pub pal_counter: u8,
    pub pal_phase: u8,
}

impl WirelessStatusScreen {
    pub fn tally_peers(&mut self, peers: &[PeerRecord]) {
        let mut trading = 0u32;
        let mut battling = 0u32;
        let mut union_room = 0u32;
        let mut extra_minigames = 0u32;

        for p in peers {
            if !p.wireless || p.canceled || p.exit_room {
                continue;
            }
            let is_trade = p.wireless_group == 3 || p.map == "TradeCenter";
            let is_battle = matches!(p.wireless_group, 0 | 1 | 2)
                || matches!(p.map.as_str(), "BattleColosseum_2P" | "BattleColosseum_4P");
            let is_minigame = matches!(p.wireless_group, 4 | 5 | 6);
            if p.union_room {
                union_room += 1;
            } else if is_trade {
                trading += 1;
            } else if is_battle {
                battling += 1;
            } else if is_minigame {
                extra_minigames += 1;
            }
        }

        self.trading = trading;
        self.battling = battling;
        self.union_room = union_room;
        self.communicating = trading + battling + union_room + extra_minigames;
    }

    /// `CyclePalette` (`src/wireless_communication_status_screen.c:251-262`):
    /// advances `pal_phase` (`0..14`) every 6 frames (`++counter > 5`).
    pub fn tick_palette(&mut self) {
        self.pal_counter += 1;
        if self.pal_counter > 5 {
            self.pal_phase = (self.pal_phase + 1) % 14;
            self.pal_counter = 0;
        }
    }

    pub fn debug_state(&self) -> Value {
        json!({
            "kind": "wireless_status",
            "trading": self.trading,
            "battling": self.battling,
            "union_room": self.union_room,
            "communicating": self.communicating,
            "pal_phase": self.pal_phase,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatEvent {
    pub seq: u64,
    pub room_id: u32,
    pub slot: u8,
    pub name: String,
    /// `"join"`, `"chat"`, `"leave"`, `"disband"`
    pub kind: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChatHubState {
    pub next_seq: u64,
    pub active_room_id: u32,
    pub leader_slot: u8,
    pub leader_name: String,
    pub disbanded: bool,
    pub members: Vec<u8>,
    pub events: Vec<ChatEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatUiStage {
    Typing,
    SwapMenu { cursor: usize },
    InputTextNotice,
    RegisterWhere { row: u8 },
    AskQuit { cursor: u8 },
    ConfirmLeaderLeave { cursor: u8 },
    ExitingNotice { text: String, timer: u16 },
    SavePrompt { cursor: u8 },
}

#[derive(Debug, Clone)]
pub struct UnionRoomChatScreen {
    pub room_id: u32,
    pub is_leader: bool,
    pub leader_slot: u8,
    pub leader_name: String,
    pub active_members: Vec<u8>,
    pub had_remote_member: bool,
    pub page: u8,
    pub row: u8,
    pub col: u8,
    pub buffer: String,
    pub registered_texts: [String; 10],
    pub changed_registered: bool,
    pub messages: Vec<String>,
    pub last_seen_seq: u64,
    pub stage: ChatUiStage,
}

/// `ToggleCaseOfLastCharacterInChatMessageBuffer` (`src/union_room_chat.c:132-277, 1142-1155`).
pub fn toggle_case_char(ch: char) -> char {
    if ch.is_ascii_uppercase() {
        ch.to_ascii_lowercase()
    } else if ch.is_ascii_lowercase() {
        ch.to_ascii_uppercase()
    } else {
        match ch {
            'À' => 'à', 'Á' => 'á', 'Â' => 'â', 'Ä' => 'ä', 'Ç' => 'ç',
            'È' => 'è', 'É' => 'é', 'Ê' => 'ê', 'Ë' => 'ë',
            'Ì' => 'ì', 'Í' => 'í', 'Î' => 'î', 'Ï' => 'ï',
            'Ò' => 'ò', 'Ó' => 'ó', 'Ô' => 'ô', 'Ö' => 'ö', 'Œ' => 'œ',
            'Ù' => 'ù', 'Ú' => 'ú', 'Û' => 'û', 'Ü' => 'ü', 'Ñ' => 'ñ',
            'à' => 'À', 'á' => 'Á', 'â' => 'Â', 'ä' => 'Ä', 'ç' => 'Ç',
            'è' => 'È', 'é' => 'É', 'ê' => 'Ê', 'ë' => 'Ë',
            'ì' => 'Ì', 'í' => 'Í', 'î' => 'Î', 'ï' => 'Ï',
            'ò' => 'Ò', 'ó' => 'Ó', 'ô' => 'Ô', 'ö' => 'Ö', 'œ' => 'Œ',
            'ù' => 'Ù', 'ú' => 'Ú', 'û' => 'Û', 'ü' => 'Ü', 'ñ' => 'Ñ',
            other => other,
        }
    }
}

impl UnionRoomChatScreen {
    pub fn new(
        room_id: u32,
        is_leader: bool,
        leader_slot: u8,
        leader_name: String,
        registered_texts: [String; 10],
    ) -> Self {
        Self {
            room_id,
            is_leader,
            leader_slot,
            leader_name,
            active_members: Vec::new(),
            had_remote_member: !is_leader,
            page: 0,
            row: 0,
            col: 0,
            buffer: String::new(),
            registered_texts,
            changed_registered: false,
            messages: Vec::new(),
            last_seen_seq: 0,
            stage: ChatUiStage::Typing,
        }
    }

    pub fn current_key_char(&self) -> Option<char> {
        let r = usize::from(self.row.min(9));
        let c = usize::from(self.col.min(4));
        match self.page {
            0 => KB_PAGE_UPPER[r].chars().nth(c),
            1 => KB_PAGE_LOWER[r].chars().nth(c),
            2 => KB_PAGE_SYMBOLS[r].chars().nth(c),
            _ => None,
        }
    }

    /// `AppendCharacterToChatMessageBuffer` (`src/union_room_chat.c:1078-1129`).
    pub fn append_selected(&mut self) {
        if self.page < 3 {
            if self.buffer.chars().count() < MESSAGE_BUFFER_NCHAR {
                if let Some(ch) = self.current_key_char() {
                    self.buffer.push(ch);
                }
            }
        } else {
            let r = usize::from(self.row.min(9));
            let preset = format!("{} ", self.registered_texts[r]);
            for ch in preset.chars() {
                if self.buffer.chars().count() >= MESSAGE_BUFFER_NCHAR {
                    break;
                }
                self.buffer.push(ch);
            }
        }
    }

    pub fn backspace(&mut self) -> bool {
        self.buffer.pop().is_some()
    }

    pub fn toggle_last_char_case(&mut self) -> bool {
        let Some(last) = self.buffer.pop() else {
            return false;
        };
        let toggled = toggle_case_char(last);
        self.buffer.push(toggled);
        toggled != last
    }

    /// `RegisterTextAtRow` (`src/union_room_chat.c:1165-1173`, `1218-1240`):
    /// overwrites `registered_texts[row]` with the last `<= 10` characters of `buffer`.
    pub fn register_buffer_at_row(&mut self, row: u8) {
        let r = usize::from(row.min(9));
        let total = self.buffer.chars().count();
        let skip = total.saturating_sub(REGISTER_MAX_NCHAR);
        let tail: String = self.buffer.chars().skip(skip).collect();
        self.registered_texts[r] = tail;
        self.changed_registered = true;
    }

    pub fn debug_state(&self) -> Value {
        let (stage_name, prompt_cursor, prompt_text) = match &self.stage {
            ChatUiStage::Typing => ("Typing", None, None),
            ChatUiStage::SwapMenu { cursor } => ("SwapMenu", Some(*cursor as u8), None),
            ChatUiStage::InputTextNotice => ("InputTextNotice", None, Some("Input text.".to_string())),
            ChatUiStage::RegisterWhere { row } => (
                "RegisterWhere",
                Some(*row),
                Some("Register text where?".to_string()),
            ),
            ChatUiStage::AskQuit { cursor } => (
                "AskQuit",
                Some(*cursor),
                Some("Quit chatting?".to_string()),
            ),
            ChatUiStage::ConfirmLeaderLeave { cursor } => (
                "ConfirmLeaderLeave",
                Some(*cursor),
                Some("If the LEADER leaves, the chat\nwill end. Is that okay?".to_string()),
            ),
            ChatUiStage::ExitingNotice { text, .. } => ("ExitingNotice", None, Some(text.clone())),
            ChatUiStage::SavePrompt { cursor } => (
                "SavePrompt",
                Some(*cursor),
                Some(
                    "The registered text has been changed.\nIs it okay to save the game?"
                        .to_string(),
                ),
            ),
        };
        json!({
            "kind": "union_room_chat",
            "room_id": self.room_id,
            "is_leader": self.is_leader,
            "leader_slot": self.leader_slot,
            "leader_name": self.leader_name,
            "active_members": self.active_members,
            "page": self.page,
            "page_name": KB_SWAP_OPTIONS[usize::from(self.page.min(3))],
            "row": self.row,
            "col": self.col,
            "buffer": self.buffer,
            "buffer_len": self.buffer.chars().count(),
            "registered_texts": self.registered_texts,
            "changed_registered": self.changed_registered,
            "messages": self.messages,
            "stage": stage_name,
            "prompt_cursor": prompt_cursor,
            "prompt_text": prompt_text,
        })
    }
}

/// Expand `text` into glyph codes including `0x100 + sub` for `EMOJI_*` characters!
fn chat_glyph_codes(text: &str) -> Vec<u16> {
    let mut out = Vec::with_capacity(text.len());
    for ch in text.chars() {
        if let Some(code) = LatinFont::code_char(ch) {
            out.push(code);
        } else if let Some(&(_, sub)) = UNION_EMOJI_CHAR_MAP.iter().find(|(c, _)| *c == ch) {
            out.push(0x100 + u16::from(sub));
        } else {
            out.push(0xAC);
        }
    }
    out
}

fn draw_chat_text(fb: &mut FrameBuffer, x: i32, y: i32, text: &str, ink: Rgba, shadow: Rgba) {
    let codes = chat_glyph_codes(text);
    crate::battle::draw_glyph_run(fb, x, y, &codes, ink, shadow, 0, None);
}

pub fn draw_wireless_status_screen(w: &WirelessStatusScreen, fb: &mut FrameBuffer) {
    let bg = Rgba::rgb(224, 240, 255);
    let panel = Rgba::rgb(248, 250, 255);
    let border = Rgba::rgb(40, 72, 128);
    let title_ink = Rgba::rgb(24, 64, 152);
    let ink = Rgba::rgb(48, 48, 56);
    let total_ink = Rgba::rgb(200, 64, 32);
    let shadow = Rgba::rgb(208, 208, 216);
    fb.clear(bg);

    // Header window (`Wireless Communication Status`)
    crate::battle::draw_panel(fb, 16, 4, 208, 22, panel, border);
    crate::battle::draw_text_shadow_ls(
        fb,
        34,
        7,
        "Wireless Communication Status",
        title_ink,
        shadow,
        0,
    );

    // 4 labeled rows (`People trading:`, `People battling:`, `People in the UNION ROOM:`, `People communicating:`)
    crate::battle::draw_panel(fb, 16, 30, 208, 108, panel, border);
    let rows = [
        ("People trading:", w.trading, ink),
        ("People battling:", w.battling, ink),
        ("People in the UNION ROOM:", w.union_room, ink),
        ("People communicating:", w.communicating, total_ink),
    ];
    for (i, (label, count, color)) in rows.iter().enumerate() {
        let y = 36 + (i as i32) * 25;
        crate::battle::draw_text_shadow_ls(fb, 24, y, label, *color, shadow, 0);
        let cnt_str = format!("{:>2}", (*count).min(99));
        crate::battle::draw_text_shadow_ls(fb, 200, y, &cnt_str, *color, shadow, 0);
    }

    // 14-phase animated blue wave bar (`sPalettes[2..16]` wave cycle at bottom of screen)
    const WAVE_SHADES: [(u8, u8, u8); 14] = [
        (32, 96, 216),
        (48, 112, 228),
        (64, 132, 240),
        (88, 156, 248),
        (120, 180, 255),
        (152, 204, 255),
        (184, 224, 255),
        (208, 236, 255),
        (184, 224, 255),
        (152, 204, 255),
        (120, 180, 255),
        (88, 156, 248),
        (64, 132, 240),
        (48, 112, 228),
    ];
    for y in 142..158u32 {
        for x in 8..232u32 {
            let band = ((x as usize / 16) + (y as usize / 4) + usize::from(w.pal_phase)) % 14;
            let (r, g, b) = WAVE_SHADES[band];
            fb.set_pixel(x, y, Rgba::rgb(r, g, b));
        }
    }
}

pub fn draw_union_room_chat_screen(c: &UnionRoomChatScreen, fb: &mut FrameBuffer) {
    let bg = Rgba::rgb(208, 232, 248);
    let kb_panel = Rgba::rgb(240, 248, 255);
    let chat_panel = Rgba::rgb(252, 252, 248);
    let border = Rgba::rgb(48, 64, 96);
    let ink = Rgba::rgb(40, 40, 48);
    let shadow = Rgba::rgb(208, 208, 216);
    let accent = Rgba::rgb(24, 96, 192);
    fb.clear(bg);

    // Left panel: Keyboard (`0..74` px)
    crate::battle::draw_panel(fb, 2, 2, 74, 156, kb_panel, border);
    draw_chat_text(
        fb,
        8,
        4,
        KB_SWAP_OPTIONS[usize::from(c.page.min(3))],
        accent,
        shadow,
    );
    if c.page < 3 {
        let table = match c.page {
            0 => &KB_PAGE_UPPER,
            1 => &KB_PAGE_LOWER,
            _ => &KB_PAGE_SYMBOLS,
        };
        for (r, row_str) in table.iter().enumerate() {
            let y = 18 + (r as i32) * 13;
            for (col_idx, ch) in row_str.chars().enumerate() {
                let x = 8 + (col_idx as i32) * 13;
                if usize::from(c.row) == r && usize::from(c.col) == col_idx {
                    crate::battle::draw_panel(
                        fb,
                        x - 2,
                        y,
                        12,
                        13,
                        Rgba::rgb(255, 232, 160),
                        Rgba::rgb(216, 128, 32),
                    );
                }
                let mut tmp = [0u8; 4];
                draw_chat_text(fb, x, y - 1, ch.encode_utf8(&mut tmp), ink, shadow);
            }
        }
    } else {
        for (r, preset) in c.registered_texts.iter().enumerate() {
            let y = 18 + (r as i32) * 13;
            let active_row = match c.stage {
                ChatUiStage::RegisterWhere { row } => usize::from(row) == r,
                _ => usize::from(c.row) == r,
            };
            if active_row {
                crate::battle::draw_panel(
                    fb,
                    5,
                    y,
                    68,
                    13,
                    Rgba::rgb(255, 232, 160),
                    Rgba::rgb(216, 128, 32),
                );
            }
            draw_chat_text(fb, 7, y - 1, preset, ink, shadow);
        }
    }

    // Right top panel: Scrolling chat log (`78..238`, `2..126`)
    crate::battle::draw_panel(fb, 78, 2, 160, 124, chat_panel, border);
    let visible = c.messages.len().saturating_sub(8);
    for (idx, line) in c.messages[visible..].iter().enumerate() {
        let y = 6 + (idx as i32) * 14;
        draw_chat_text(fb, 84, y, &line.replace('\n', " "), ink, shadow);
    }

    // Right bottom panel: 15-char message entry buffer (`78..238`, `128..158`)
    crate::battle::draw_panel(fb, 78, 128, 160, 30, chat_panel, border);
    draw_chat_text(fb, 84, 134, &format!("> {}_", c.buffer), ink, shadow);

    // Modal overlays (Swap Menu / Prompts)
    match &c.stage {
        ChatUiStage::Typing => {}
        ChatUiStage::SwapMenu { cursor } => {
            crate::battle::draw_panel(fb, 8, 18, 68, 78, chat_panel, border);
            for (i, opt) in KB_SWAP_OPTIONS.iter().enumerate() {
                let y = 22 + (i as i32) * 14;
                if *cursor == i {
                    crate::battle::draw_cursor(fb, 11, y);
                }
                draw_chat_text(fb, 20, y, opt, ink, shadow);
            }
        }
        ChatUiStage::InputTextNotice => {
            crate::battle::draw_panel(fb, 82, 92, 152, 32, chat_panel, border);
            draw_chat_text(fb, 90, 100, "Input text.", ink, shadow);
        }
        ChatUiStage::RegisterWhere { .. } => {
            crate::battle::draw_panel(fb, 82, 92, 152, 32, chat_panel, border);
            draw_chat_text(fb, 88, 100, "Register text where?", ink, shadow);
        }
        ChatUiStage::AskQuit { cursor } => {
            crate::battle::draw_panel(fb, 82, 82, 152, 42, chat_panel, border);
            draw_chat_text(fb, 88, 86, "Quit chatting?", ink, shadow);
            let yn = if *cursor == 0 {
                "> YES    NO"
            } else {
                "  YES  > NO"
            };
            draw_chat_text(fb, 96, 104, yn, ink, shadow);
        }
        ChatUiStage::ConfirmLeaderLeave { cursor } => {
            crate::battle::draw_panel(fb, 80, 70, 156, 56, chat_panel, border);
            draw_chat_text(fb, 85, 74, "If the LEADER leaves, the chat", ink, shadow);
            draw_chat_text(fb, 85, 88, "will end. Is that okay?", ink, shadow);
            let yn = if *cursor == 0 {
                "> YES    NO"
            } else {
                "  YES  > NO"
            };
            draw_chat_text(fb, 96, 106, yn, ink, shadow);
        }
        ChatUiStage::ExitingNotice { text, .. } => {
            crate::battle::draw_panel(fb, 80, 80, 156, 44, chat_panel, border);
            for (i, line) in text.split('\n').enumerate() {
                draw_chat_text(fb, 86, 86 + (i as i32) * 14, line, ink, shadow);
            }
        }
        ChatUiStage::SavePrompt { cursor } => {
            crate::battle::draw_panel(fb, 76, 70, 162, 56, chat_panel, border);
            draw_chat_text(fb, 79, 74, "The registered text has been changed.", ink, shadow);
            draw_chat_text(fb, 82, 88, "Is it okay to save the game?", ink, shadow);
            let yn = if *cursor == 0 {
                "> YES    NO"
            } else {
                "  YES  > NO"
            };
            draw_chat_text(fb, 96, 106, yn, ink, shadow);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;
    use firered_data::save::default_union_room_registered_texts;

    #[test]
    fn wireless_status_tally_and_six_frame_palette_wave_match_bpre() {
        let mut ws = WirelessStatusScreen::default();
        let mut peers = Vec::new();
        // Trade peers (2)
        for slot in [0u8, 1] {
            let mut p = PeerRecord::default();
            p.slot = slot;
            p.wireless = true;
            p.wireless_group = 3;
            peers.push(p);
        }
        // Battle peers (2)
        for slot in [2u8, 3] {
            let mut p = PeerRecord::default();
            p.slot = slot;
            p.wireless = true;
            p.map = "BattleColosseum_2P".into();
            peers.push(p);
        }
        // Union Room peers (3)
        for slot in [4u8, 5, 6] {
            let mut p = PeerRecord::default();
            p.slot = slot;
            p.wireless = true;
            p.union_room = true;
            peers.push(p);
        }
        // Extra wireless minigame peers across higher slots 7..9 (Jump=4, Crush=5, Pick=6)
        for (slot, grp) in [(7u8, 4u16), (8, 5), (9, 6)] {
            let mut p = PeerRecord::default();
            p.slot = slot;
            p.wireless = true;
            p.wireless_group = grp;
            peers.push(p);
        }
        // Canceled / non-wireless peers must NOT be counted!
        let mut canceled = PeerRecord::default();
        canceled.slot = 10;
        canceled.wireless = true;
        canceled.union_room = true;
        canceled.canceled = true;
        peers.push(canceled);

        ws.tally_peers(&peers);
        assert_eq!((ws.trading, ws.battling, ws.union_room, ws.communicating), (2, 2, 3, 10));

        let mut fb0 = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        draw_wireless_status_screen(&ws, &mut fb0);
        for _ in 0..5 {
            ws.tick_palette();
            assert_eq!(ws.pal_phase, 0, "ticks 1..5 stay on phase 0");
        }
        ws.tick_palette();
        assert_eq!(ws.pal_phase, 1, "6th tick (++counter > 5) advances pal_phase");
        let mut fb1 = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        draw_wireless_status_screen(&ws, &mut fb1);
        assert_ne!(fb0.data, fb1.data, "wave bar pixels animate on pal_phase change");
    }

    #[test]
    fn union_room_chat_pages_case_toggle_register_tail_and_15_char_clamp_match_bpre() {
        let mut chat = UnionRoomChatScreen::new(
            1,
            true,
            0,
            "RED".into(),
            default_union_room_registered_texts(),
        );
        // Page 0 (`UPPER`) (0,0) = 'A'
        chat.append_selected();
        assert_eq!(chat.buffer, "A");
        assert!(chat.toggle_last_char_case());
        assert_eq!(chat.buffer, "a");
        assert!(chat.toggle_last_char_case());
        assert_eq!(chat.buffer, "A");

        // Page 2 (`SYMBOLS`) (0,0) = '😏'
        chat.page = 2;
        chat.row = 0;
        chat.col = 0;
        chat.append_selected();
        assert_eq!(chat.buffer, "A😏");
        assert!(!chat.toggle_last_char_case(), "emoji does not toggle case");

        // Register last <=10 chars into row 3 and verify 15-char clamp on REGISTER append!
        chat.buffer = "ABCDEFGHIJKLMNO".into(); // 15 chars
        assert_eq!(chat.buffer.chars().count(), 15);
        chat.page = 0;
        chat.append_selected(); // clamped at 15!
        assert_eq!(chat.buffer.chars().count(), 15);

        chat.register_buffer_at_row(3);
        assert_eq!(chat.registered_texts[3], "FGHIJKLMNO", "tail 10 chars registered");
        assert!(chat.changed_registered);

        chat.buffer = "1234567890".into(); // 10 chars
        chat.page = 3;
        chat.row = 3;
        chat.append_selected(); // appends "FGHIJKLMNO " clamped to 15 total!
        assert_eq!(chat.buffer, "1234567890FGHIJ");

        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        draw_union_room_chat_screen(&chat, &mut fb);
    }
}
