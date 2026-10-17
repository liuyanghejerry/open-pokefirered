//! The EASY CHAT word-selection screen (src/easy_chat_2.c / _3.c): the path a
//! MAIL is written on. `DoEasyChatScreen(EASY_CHAT_TYPE_MAIL, mail.words, cb)`
//! is called from the party page's GIVE (`Task_WriteMailToGiveMonAfterText` →
//! `CB2_WriteMailToGiveMon`, src/party_menu.c:3539) and from the bag's give
//! (`CB2_WriteMailToGiveMonFromBag`, :5518).
//!
//! The MAIL template (src/easy_chat_2.c:351) is 2 columns by 5 rows — nine
//! words, the tenth slot is skipped (`GetEasyChatScreenFrameId() == 2 &&
//! column == 1 && row == 4`, `HandleJoypad_SelectField`). The screen is BG3
//! chrome (`gEasyChatWindow_Gfx` + `_Tilemap`) carrying two windows: the
//! phrase frame (3, 0) 24x10 tiles = (24, 0) 192x80 in palette 11, whose fill
//! is that palette's index 1 (white), and the footer (4, 11) 24x2 = (32, 88)
//! 192x16 printing "DEL. ALL / CANCEL / OK" at `{CLEAR_TO 0x57}` / `0xA4`.
//! BG1 rings the frame with `sTextInputFrame_Gfx` in the orange palette
//! (`DrawECFrameInTilemapBuffer`'s frameId-2 branch: tile 0x05 at
//! `left - 1`, 0x00 across, 0x07 at `left + width`, for every row); BG2 holds
//! the group and word lists (`PrintECGroupsMenu`: `x * 84 + 10`, y from 96,
//! 16 px rows; `PrintECWordsMenu` → `PrintECRowsWin2`: `(x * 13 + 3) * 8`,
//! same rows), BG0 the instruction box (4, 15) 22x4 = (32, 120) 176x32.
//!
//! Keys, per `EasyChatScreen_HandleJoypad`: on the fields A opens the group
//! list, B asks to stop, START confirms, the D-pad walks the 2x5 grid and one
//! row past it lands on the footer; the footer's A is DEL. ALL / CANCEL / OK
//! (its three columns); the group list's A opens a group, B backs out; the
//! word list's A places the word into the current field and hands the screen
//! back to the fields, B goes back to the group list. The YES/NO menus are
//! `Menu_ProcessInputNoWrapClearOnChoose`: YES on CANCEL ends with
//! `gSpecialVar_Result = 0`, YES on the confirm ends with
//! `gSpecialVar_Result = HasECMessageChanged()` — writing the message the
//! mail already carried counts as *not* written.

use crate::battle;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::easy_chat as ec;

/// The phrase frame's own rect (`sPhraseFrameDimensions[2]`), in tiles.
pub const FRAME_LEFT: i32 = 3;
pub const FRAME_TOP: i32 = 0;
pub const FRAME_WIDTH: i32 = 24;
pub const FRAME_HEIGHT: i32 = 10;
/// The footer window (4, 11) 24x2.
pub const FOOTER_RECT: (i32, i32, i32, i32) = (32, 88, 192, 16);
/// The instruction / confirm box (4, 15) 22x4.
pub const MESSAGE_RECT: (i32, i32, i32, i32) = (32, 120, 176, 32);
/// The YES/NO window (`sEasyChatYesNoWindowTemplate`: (22, 9) 5x4).
pub const YESNO_RECT: (i32, i32, i32, i32) = (176, 72, 40, 32);
/// The list box a menu's frame settles on (`RedrawFrameByRect(1, 10, 23, 10)`):
/// (8, 80) 184x80.
pub const LIST_BOX: (i32, i32, i32, i32) = (8, 80, 184, 80);
/// The rows both menus show at once (`ShouldDrawECDownArrow`: `rowsAbove + 4`).
pub const MENU_ROWS: usize = 4;
/// `gText_DelAllCancelOk`'s own tabs, window-relative.
pub const FOOTER_TABS: [i32; 3] = [0, 0x57, 0xA4];
/// The two words a row holds, and the rows the mail's nine words take. The
/// profile's template is the same two columns over two rows (M742) — its own
/// grid is `menu_rows()`, derived from the screen's field count.
pub const COLUMNS: i32 = 2;
pub const ROWS: i32 = 5;

/// What the bottom box prints (`PrintECInterfaceTextById`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    Instructions,
    Confirm,
    Cancel,
    DeleteAll,
}

impl Message {
    /// The two lines, from the MAIL template and
    /// `GetEasyChatConfirmCancelText` / `GetEasyChatConfirmDeletionText`.
    pub fn lines(self) -> [&'static str; 2] {
        match self {
            Message::Instructions => ["Combine nine words or phrases", "and make a message."],
            Message::Confirm => ["The MAIL message", "is as shown. Okay?"],
            Message::Cancel => ["Stop giving the POKéMON MAIL?", ""],
            Message::DeleteAll => [
                "All the text being edited will",
                "be deleted. Is that okay?",
            ],
        }
    }
}

/// `sEasyChatScreen->state`: which part of the screen owns the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Field,
    Footer,
    Group,
    Word,
}

/// The three YES/NO questions (`state` 4 cancel, 5 delete-all, 6 confirm).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    Cancel,
    DeleteAll,
    Confirm,
}

/// The screen's own state, one frame at a time.
pub struct EasyChat {
    /// `ecWordBuffer[9]`: each field's word as (group index, word index).
    pub(crate) fields: [Option<(usize, usize)>; 9],
    /// The words the mail arrived with (`words[]`), for `HasECMessageChanged`.
    initial: [Option<(usize, usize)>; 9],
    pub(crate) stage: Stage,
    state_backup: Stage,
    /// `PopulateECGroups`: indices into the word DB.
    pub(crate) groups: Vec<usize>,
    /// The seen species names — `EasyChat_GetNumWordsInGroup` lists only those
    /// for EC_GROUP_POKEMON.
    seen: Vec<String>,
    pub(crate) main_col: i32,
    pub(crate) main_row: i32,
    pub(crate) group_col: i32,
    pub(crate) group_row: i32,
    pub(crate) group_rows_above: usize,
    pub(crate) word_col: i32,
    pub(crate) word_row: i32,
    pub(crate) word_rows_above: usize,
    /// The opened group's own word list (`GetUnlockedECWords`).
    pub(crate) words: Vec<String>,
    /// The open group's DB index, for `PlaceSelectedWord`.
    open_group: Option<usize>,
    /// The YES/NO: which question and whether the cursor is on YES.
    pub(crate) yes_no: Option<(Dialog, bool)>,
    /// How many fields this screen writes — the ROM's `EC_WORDS_COUNT`
    /// (`numColumns * numRows` of the screen's own template row,
    /// src/easy_chat_2.c:429): the mail's 2 × 5, the trainer-card profile's
    /// 2 × 2 (`TRAINER_CARD_PROFILE_LENGTH`).
    pub(crate) count: usize,
    /// `gSpecialVar_Result`.
    pub(crate) wrote: bool,
    /// The screen is finished and the caller takes over.
    pub(crate) done: bool,
}

impl EasyChat {
    /// `EasyChat_AllocateResources` + `PopulateECGroups` (src/easy_chat.c:483):
    /// POKéMON once anything has been seen, TRAINER..ADJECTIVES always, EVENTS
    /// / MOVE 1 / MOVE 2 after the league, POKéMON2 with the National Dex.
    pub fn new(seen: &[String], game_clear: bool, national_dex: bool) -> Self {
        let db = ec::WordDb::shared();
        let groups = db.groups().iter().enumerate().filter(|(_,g)| g.visible(!seen.is_empty(),game_clear,national_dex)).map(|(i,_)|i).collect();
        Self {
            count: 9,
            fields: [None; 9],
            initial: [None; 9],
            stage: Stage::Field,
            state_backup: Stage::Field,
            groups,
            seen: seen.to_vec(),
            main_col: 0,
            main_row: 0,
            group_col: 0,
            group_row: 0,
            group_rows_above: 0,
            word_col: 0,
            word_row: 0,
            word_rows_above: 0,
            words: Vec::new(),
            open_group: None,
            yes_no: None,
            wrote: false,
            done: false,
        }
    }

    /// `InitEasyChat`: the mail's existing words load into the buffer. The
    /// port keeps fields as (group, word) pairs, so each word is looked up.
    pub fn with_words(mut self, words: &[String]) -> Self {
        for (i, w) in words.iter().take(9).enumerate() {
            if let Some((gi, wi)) = self.find_word(w) {
                self.fields[i] = Some((gi, wi));
                self.initial[i] = Some((gi, wi));
            }
        }
        self
    }

    /// The screen's own field count (M742): the mail writes nine, the
    /// trainer-card profile four (`EASY_CHAT_TYPE_PROFILE`'s template row).
    pub fn with_count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    fn find_word(&self, word: &str) -> Option<(usize, usize)> {
        ec::WordDb::shared().find_word(word)
    }

    /// The main grid's row count for this screen's field count — the ROM's
    /// template `numRows`: 5 for the mail, 2 for the profile.
    fn menu_rows(&self) -> i32 {
        (self.count as i32 + COLUMNS - 1) / COLUMNS
    }

    /// The field's own word, if it has one.
    pub fn field_text(&self, index: usize) -> Option<&str> {
        let (gi, wi) = self.fields.get(index).copied().flatten()?;
        ec::WordDb::shared().groups().get(gi)?.words.get(wi).map(|s| s.as_str())
    }

    /// `GetSelectedFieldIndex`: the field the main cursor sits on.
    fn field_index(&self) -> usize {
        (self.main_row * COLUMNS + self.main_col).max(0) as usize
    }

    /// `GetSelectedGroupIndex`, or None for the rows under the box
    /// (`selectGroupCursorX == -1`).
    fn group_index(&self) -> Option<usize> {
        if self.group_col < 0 {
            return None;
        }
        self.groups
            .get((self.group_row as usize) * 2 + self.group_col as usize)
            .copied()
    }

    /// The words a field would offer, with the species groups capped at what
    /// has been seen (`EasyChat_GetNumWordsInGroup`).
    fn group_words(&self, gi: usize) -> Vec<String> {
        let group = &ec::WordDb::shared().groups()[gi];
        group.words.iter().enumerate().filter(|(i,w)| {
            !group.hidden_words.contains(i) && (!(group.id=="POKEMON"||group.id=="POKEMON2") || self.seen.contains(group.native_words.get(*i).unwrap_or(w)))
        }).map(|(_,w)|w.clone()).collect()
    }

    /// The words as the screen stores them (`CommitECWords`): one entry per
    /// field, empty where the field has none.
    pub fn committed(&self) -> Vec<String> {
        (0..self.count)
            .map(|i| self.field_text(i).unwrap_or("").to_string())
            .collect()
    }

    /// `HasECMessageChanged`.
    fn message_changed(&self) -> bool {
        self.fields != self.initial
    }

    /// `SetEasyChatWordToField`.
    fn set_field(&mut self, word: Option<(usize, usize)>) {
        let index = self.field_index();
        if index < 9 {
            self.fields[index] = word;
        }
    }

    /// `PlaceSelectedWord`: the word list's A drops the word into the field
    /// and hands the screen back (`state = 0`).
    fn place_selected_word(&mut self) {
        let index = self.word_row as usize * 2 + self.word_col as usize;
        let pair = self
            .open_group
            .zip(self.words.get(index).cloned())
            .and_then(|(gi, w)| {
                ec::WordDb::shared().groups()[gi]
                    .words
                    .iter()
                    .position(|x| *x == w)
                    .map(|wi| (gi, wi))
            });
        if pair.is_some() {
            self.set_field(pair);
        }
        self.stage = Stage::Field;
    }

    /// `UpdateSelectGroupCursorPos_*`: the group cursor, the list box scrolling
    /// by whole rows and the three rows under the box (mode / delete / back).
    fn move_group_cursor(&mut self, dx: i32, dy: i32) {
        let rows = (self.groups.len() - 1) / 2 + 1;
        if self.group_col < 0 {
            let row = self.group_row + dy;
            if dy != 0 && (0..3).contains(&row) {
                self.group_row = row;
            }
            if dx > 0 {
                self.group_col = 0;
                self.group_row = 0;
            }
            return;
        }
        if dy != 0 {
            let row = self.group_row + dy;
            if row < 0 {
                if self.group_rows_above > 0 {
                    self.group_rows_above -= 1;
                    self.group_row = 0;
                } else {
                    self.group_col = -1;
                    self.group_row = 0;
                }
            } else if row as usize >= rows {
                self.group_row = (rows - 1) as i32;
            } else if row > self.group_row
                && (self.group_row as usize - self.group_rows_above) >= MENU_ROWS - 1
                && self.group_rows_above + MENU_ROWS < rows
            {
                self.group_rows_above += 1;
                self.group_row = row;
            } else if row < self.group_row && self.group_row as usize == self.group_rows_above {
                self.group_rows_above = self.group_rows_above.saturating_sub(1);
                self.group_row = row;
            } else {
                self.group_row = row;
            }
            if (self.group_row as usize) * 2 + self.group_col.max(0) as usize >= self.groups.len() {
                self.group_col = 0;
            }
            return;
        }
        let col = self.group_col + dx;
        if col < 0 {
            self.group_col = 1;
        } else if col > 1 {
            self.group_col = 0;
        } else {
            let index = self.group_row as usize * 2 + col as usize;
            if index < self.groups.len() {
                self.group_col = col;
            }
        }
    }

    /// `SelectWordCursorAction`: four rows at a time, 13-tile columns.
    fn move_word_cursor(&mut self, dx: i32, dy: i32) {
        let rows = (self.words.len().max(1) - 1) / 2 + 1;
        if dy != 0 {
            let row = self.word_row + dy;
            if row < 0 {
                if self.word_rows_above > 0 {
                    self.word_rows_above -= 1;
                }
                self.word_row = 0;
            } else if row as usize >= rows {
                self.word_row = (rows - 1) as i32;
            } else if row > self.word_row
                && (self.word_row as usize - self.word_rows_above) >= MENU_ROWS - 1
                && self.word_rows_above + MENU_ROWS < rows
            {
                self.word_rows_above += 1;
                self.word_row = row;
            } else if row < self.word_row && self.word_row as usize == self.word_rows_above {
                self.word_rows_above = self.word_rows_above.saturating_sub(1);
                self.word_row = row;
            } else {
                self.word_row = row;
            }
            if (self.word_row as usize) * 2 + self.word_col as usize >= self.words.len() {
                self.word_col = 0;
            }
            return;
        }
        let col = if self.word_col + dx < 0 {
            1
        } else if self.word_col + dx > 1 {
            0
        } else {
            self.word_col + dx
        };
        let index = self.word_row as usize * 2 + col as usize;
        if index < self.words.len() {
            self.word_col = col;
        }
    }

    /// One frame of the screen. Returns false once it is finished.
    pub fn update(&mut self, input: &InputState) -> bool {
        use GbButton::*;
        if let Some((dialog, yes)) = self.yes_no {
            // `Menu_ProcessInputNoWrapClearOnChoose`: any direction flips.
            let yes = if input.is_just_pressed(Up)
                || input.is_just_pressed(Down)
                || input.is_just_pressed(Left)
                || input.is_just_pressed(Right)
            {
                !yes
            } else {
                yes
            };
            if input.is_just_pressed(B) {
                // MENU_B_PRESSED: the same as NO.
                self.yes_no = None;
                self.stage = self.state_backup;
                return true;
            }
            if input.is_just_pressed(A) {
                if !yes {
                    self.yes_no = None;
                    self.stage = match dialog {
                        Dialog::DeleteAll => Stage::Footer,
                        _ => self.state_backup,
                    };
                    return true;
                }
                match dialog {
                    Dialog::Cancel => {
                        self.wrote = false;
                        self.done = false;
                        return false;
                    }
                    Dialog::Confirm => {
                        self.wrote = self.message_changed();
                        self.done = false;
                        return false;
                    }
                    Dialog::DeleteAll => {
                        // `DeleteAllECFields` then back to the footer: it
                        // empties the fields the screen shows, and leaves the
                        // `words` they were loaded from alone — which is what
                        // makes `HasECMessageChanged` true afterwards.
                        self.fields = [None; 9];
                        self.yes_no = None;
                        self.stage = Stage::Footer;
                        return true;
                    }
                }
            }
            self.yes_no = Some((dialog, yes));
            return true;
        }
        match self.stage {
            Stage::Field => {
                if input.is_just_pressed(A) {
                    self.stage = Stage::Group;
                    self.group_col = 0;
                    self.group_row = 0;
                    self.group_rows_above = 0;
                    return true;
                }
                if input.is_just_pressed(B) {
                    self.state_backup = Stage::Field;
                    self.yes_no = Some((Dialog::Cancel, true));
                    return true;
                }
                if input.is_just_pressed(Start) {
                    self.state_backup = Stage::Field;
                    self.yes_no = Some((Dialog::Confirm, true));
                    return true;
                }
                let mut moved = false;
                if input.is_just_pressed(Up) {
                    self.main_row -= 1;
                    moved = true;
                } else if input.is_just_pressed(Down) {
                    self.main_row += 1;
                    moved = true;
                } else if input.is_just_pressed(Left) {
                    self.main_col -= 1;
                    moved = true;
                } else if input.is_just_pressed(Right) {
                    self.main_col += 1;
                    moved = true;
                }
                if !moved {
                    return true;
                }
                let rows = self.menu_rows();
                if self.main_row < 0 {
                    self.main_row = rows;
                }
                if self.main_row > rows {
                    self.main_row = 0;
                }
                if self.main_row == rows {
                    self.main_col = self.main_col.clamp(0, 2);
                    self.stage = Stage::Footer;
                    return true;
                }
                if self.main_col < 0 {
                    self.main_col = COLUMNS - 1;
                }
                if self.main_col >= COLUMNS {
                    self.main_col = 0;
                }
                // The MAIL's tenth slot is not a field.
                if self.main_col == 1 && self.main_row == 4 {
                    self.main_col = 0;
                }
                true
            }
            Stage::Footer => {
                if input.is_just_pressed(A) {
                    self.state_backup = Stage::Footer;
                    let dialog = match self.main_col {
                        0 => Dialog::DeleteAll,
                        1 => Dialog::Cancel,
                        _ => Dialog::Confirm,
                    };
                    self.yes_no = Some((dialog, true));
                    return true;
                }
                if input.is_just_pressed(B) {
                    self.state_backup = Stage::Footer;
                    self.yes_no = Some((Dialog::Cancel, true));
                    return true;
                }
                if input.is_just_pressed(Start) {
                    self.state_backup = Stage::Footer;
                    self.yes_no = Some((Dialog::Confirm, true));
                    return true;
                }
                if input.is_just_pressed(Down) {
                    self.main_row = 0;
                    self.stage = Stage::Field;
                    return true;
                }
                if input.is_just_pressed(Up) {
                    self.main_row = self.menu_rows() - 1;
                    self.main_col = self.main_col.clamp(0, COLUMNS - 1);
                    if self.main_col == 1 && self.main_row == 4 {
                        self.main_col = 0;
                    }
                    self.stage = Stage::Field;
                    return true;
                }
                if input.is_just_pressed(Left) {
                    self.main_col = if self.main_col < 1 { 2 } else { self.main_col - 1 };
                } else if input.is_just_pressed(Right) {
                    self.main_col = if self.main_col > 1 { 0 } else { self.main_col + 1 };
                }
                true
            }
            Stage::Group => {
                if input.is_just_pressed(B) {
                    self.stage = Stage::Field;
                    return true;
                }
                if input.is_just_pressed(A) {
                    if self.group_col < 0 {
                        // The rows under the box: mode / delete / back.
                        match self.group_row {
                            // `ToggleGroupAlphaMode`: the A-Z keyboard is not
                            // built (docs/regression-m508).
                            0 => {}
                            // `DeleteSelectedWord`.
                            1 => self.set_field(None),
                            _ => self.stage = Stage::Field,
                        }
                        return true;
                    }
                    if let Some(gi) = self.group_index() {
                        self.words = self.group_words(gi);
                        self.open_group = Some(gi);
                    }
                    if self.words.is_empty() {
                        return true;
                    }
                    self.stage = Stage::Word;
                    self.word_col = 0;
                    self.word_row = 0;
                    self.word_rows_above = 0;
                    return true;
                }
                if input.is_just_pressed(Up) {
                    self.move_group_cursor(0, -1);
                } else if input.is_just_pressed(Down) {
                    self.move_group_cursor(0, 1);
                } else if input.is_just_pressed(Left) {
                    self.move_group_cursor(-1, 0);
                } else if input.is_just_pressed(Right) {
                    self.move_group_cursor(1, 0);
                }
                true
            }
            Stage::Word => {
                if input.is_just_pressed(B) {
                    self.stage = Stage::Group;
                    return true;
                }
                if input.is_just_pressed(A) {
                    self.place_selected_word();
                    return true;
                }
                if input.is_just_pressed(Up) {
                    self.move_word_cursor(0, -1);
                } else if input.is_just_pressed(Down) {
                    self.move_word_cursor(0, 1);
                } else if input.is_just_pressed(Left) {
                    self.move_word_cursor(-1, 0);
                } else if input.is_just_pressed(Right) {
                    self.move_word_cursor(1, 0);
                }
                true
            }
        }
    }

    /// The group the cursor is on (`GetSelectedGroupByIndex`), for a harness
    /// that has to find a known group; None on the rows under the box.
    pub fn group_id(&self) -> Option<&str> {
        let gi = self.group_index()?;
        Some(ec::WordDb::shared().groups()[gi].id.as_str())
    }

    /// The word the word list's cursor is on (`GetDisplayedWordByIndex`).
    pub fn selected_word(&self) -> Option<&str> {
        self.words
            .get(self.word_row as usize * 2 + self.word_col as usize)
            .map(|w| w.as_str())
    }

    /// The line the bottom box prints (`PrintECInterfaceTextById`), which the
    /// YES/NO questions take over.
    pub(crate) fn message(&self) -> Message {
        match self.yes_no.map(|(d, _)| d) {
            Some(Dialog::Cancel) => Message::Cancel,
            Some(Dialog::Confirm) => Message::Confirm,
            Some(Dialog::DeleteAll) => Message::DeleteAll,
            None => Message::Instructions,
        }
    }
}

// ── drawing ─────────────────────────────────────────────────────────────

fn put(fb: &mut FrameBuffer, x: i32, y: i32, c: Rgba) {
    if (0..ec::SCREEN_W as i32).contains(&x) && (0..ec::SCREEN_H as i32).contains(&y) {
        fb.set_pixel(x as u32, y as u32, c);
    }
}

fn rgb(c: [u8; 3]) -> Rgba {
    Rgba::rgb(c[0], c[1], c[2])
}

/// `GetStringWidth(FONT_NORMAL_COPY_1, s, 0)`.
fn text_width(s: &str) -> i32 {
    firered_data::font::LatinFont::expand_codes(s)
        .iter()
        .map(|c| firered_data::font::LatinFont::width(*c) as i32)
        .sum()
}

fn fill(fb: &mut FrameBuffer, rect: (i32, i32, i32, i32), c: Rgba) {
    for y in rect.1..rect.1 + rect.3 {
        for x in rect.0..rect.0 + rect.2 {
            put(fb, x, y, c);
        }
    }
}

/// One 8x8 cell of an art sheet, skipping palette index 0 (transparent).
fn blit_cell(fb: &mut FrameBuffer, sheet: &[u8], sheet_w: usize, tile: usize, dst: (i32, i32)) {
    let tw = sheet_w / 8;
    let (sx, sy) = (tile % tw, tile / tw);
    for y in 0..8 {
        for x in 0..8 {
            let o = ((sy * 8 + y) * sheet_w + sx * 8 + x) * 4;
            if sheet[o + 3] == 0 {
                continue;
            }
            put(fb, dst.0 + x as i32, dst.1 + y as i32,
                Rgba::rgb(sheet[o], sheet[o + 1], sheet[o + 2]));
        }
    }
}

/// A sprite sheet's cell, skipping index 0.
fn blit(fb: &mut FrameBuffer, sheet: &[u8], sheet_w: usize, w: usize, h: usize,
        src: (usize, usize), dst: (i32, i32)) {
    for y in 0..h {
        for x in 0..w {
            let o = ((src.1 + y) * sheet_w + src.0 + x) * 4;
            if sheet[o + 3] == 0 {
                continue;
            }
            put(fb, dst.0 + x as i32, dst.1 + y as i32,
                Rgba::rgb(sheet[o], sheet[o + 1], sheet[o + 2]));
        }
    }
}

// PrintECFields / ECInterfaceCmd_02 advance by glyph widths plus CLEAR 17 pixels.
fn field_x(chat: &EasyChat, col: i32, row: i32) -> i32 {
    let mut x=FRAME_LEFT*8+17;
    for c in 0..col {
        let width=match chat.field_text((row*COLUMNS+c) as usize) {
            Some(text)=>text_width(text),
            None=>7*firered_data::LatinFont::width(0x09) as i32,
        };
        x+=width+17;
    }
    x
}

/// The screen: chrome, windows, frame, menus and the bottom box.
pub fn draw(fb: &mut FrameBuffer, chat: &EasyChat) {
    let db = ec::WordDb::shared();
    let ink = rgb(ec::TEXT_PAL[2]);
    let shadow = rgb(ec::TEXT_PAL[3]);
    let white = rgb(ec::TEXT_PAL[1]);
    let menu_open = matches!(chat.stage, Stage::Group | Stage::Word);
    // BG3: the chrome (`gEasyChatWindow_Gfx` through `_Tilemap`).
    let chrome = ec::window();
    for y in 0..ec::SCREEN_H {
        for x in 0..ec::SCREEN_W {
            let o = (y * ec::SCREEN_W + x) * 4;
            put(fb, x as i32, y as i32, Rgba::rgb(chrome[o], chrome[o + 1], chrome[o + 2]));
        }
    }
    if !menu_open {
        // The phrase frame window: a white field the words print on.
        let rect = (FRAME_LEFT * 8, FRAME_TOP * 8, FRAME_WIDTH * 8, FRAME_HEIGHT * 8);
        fill(fb, rect, white);
        for row in 0..chat.menu_rows() {
            for col in 0..COLUMNS {
                let index = (row * COLUMNS + col) as usize;
                if index >= 9 {
                    break;
                }
                let word = chat.field_text(index);
                // PrintECFields starts each row with a 17-pixel clear, then
                // appends each word and another 17-pixel clear.
                let x = field_x(chat,col,row);
                let y = rect.1 + row * 16;
                match word {
                    Some(word) => {
                        battle::draw_text_shadow_ls(fb, x, y, word, ink, shadow, 0);
                    }
                    // An empty field is seven CHAR_UNDERSCORE glyphs (code
                    // 0x09, include/characters.h:209 — not an ASCII entry, so
                    // the run is drawn by code) in TEXT_COLOR_RED.
                    None => {
                        let red = rgb(ec::TEXT_PAL[ec::TEXT_COLOR_RED]);
                        battle::draw_glyph_run(fb, x, y, &[0x09; 7], red, shadow, 0, None);
                    }
                }
            }
        }
        // ECInterfaceCmd_02 puts the 8x8 cursor centre four pixels before
        // the word, with a 16-pixel row pitch.
        if chat.stage == Stage::Field {
            let (cx, cy) = (field_x(chat,chat.main_col,chat.main_row)-4, (FRAME_TOP + 1 + chat.main_row*2) * 8 + 1);
            blit(fb, ec::cursor_triangle(), 8, 8, 8, (0, 0), (cx-4, cy-4));
        }
        // The footer window (4, 11) with "DEL. ALL / CANCEL / OK".
        fill(fb, FOOTER_RECT, white);
        for (i, label) in ["DEL. ALL", "CANCEL", "OK"].iter().enumerate() {
            let colour = if chat.stage == Stage::Footer && chat.main_col == i as i32 {
                rgb(ec::TEXT_PAL[ec::TEXT_COLOR_RED])
            } else {
                ink
            };
            battle::draw_text_shadow_ls(fb, FOOTER_RECT.0 + FOOTER_TABS[i], FOOTER_RECT.1 + 2,
                                        label, colour, shadow, 0);
        }
    }
    // BG1: the frame's ring — around the fields, or (with a menu up,
    // `RedrawFrameByRect(1, 10, 23, 10)`) around the list box.
    let (left, top, right, bottom) = if menu_open {
        (1, 10, 23, 10)
    } else {
        (FRAME_LEFT, FRAME_TOP, FRAME_LEFT + FRAME_WIDTH, FRAME_TOP + FRAME_HEIGHT)
    };
    for y in top..bottom {
        blit_cell(fb, ec::frame(), ec::FRAME_W, 5, ((left - 1) * 8, y * 8));
        for x in left..right {
            blit_cell(fb, ec::frame(), ec::FRAME_W, 0, (x * 8, y * 8));
        }
        blit_cell(fb, ec::frame(), ec::FRAME_W, 7, (right * 8, y * 8));
    }
    // BG2: the menus. The window's own fill is palette 11's white; the group
    // names sit at `x * 84 + 10` and the words at `(x * 13 + 3) * 8` of a
    // window at (1, 0), both from y 96 with 16-px rows.
    if menu_open {
        fill(fb, LIST_BOX, white);
        match chat.stage {
            Stage::Word => draw_rows(fb, &chat.words.iter().map(|w| w.as_str()).collect::<Vec<_>>(),
                                     chat.word_col, chat.word_row, chat.word_rows_above,
                                     13 * 8, ink, shadow),
            _ => {
                let names: Vec<&str> =
                    chat.groups.iter().map(|gi| db.groups()[*gi].name.as_str()).collect();
                draw_rows(fb, &names, chat.group_col, chat.group_row,
                          chat.group_rows_above, 84, ink, shadow);
                // The three "outside the box" entries (`selectGroupCursorX ==
                // -1`: the mode toggle, the delete row and BACK) ride the mode
                // window sprite at (208, 80) in the ROM; the port prints them
                // as its own column there (docs/regression-m508's gaps).
                for (i, label) in ["GRP", "DEL", "BACK"].iter().enumerate() {
                    let y = 84 + i as i32 * 16;
                    let selected = chat.group_col < 0 && chat.group_row == i as i32;
                    let colour = if selected {
                        rgb(ec::TEXT_PAL[ec::TEXT_COLOR_RED])
                    } else {
                        ink
                    };
                    battle::draw_text_shadow_ls(fb, 200, y, label, colour, shadow, 0);
                }
            }
        }
    }
    // BG0: the instructions / confirm box — hidden while a menu is up
    // (`HideBg(0)`, `ECInterfaceCmd_09`, and every question this screen asks
    // comes from the field or footer screen anyway) — then the YES/NO.
    if !menu_open {
        let message = chat.message();
        battle::draw_user_window(fb, MESSAGE_RECT.0, MESSAGE_RECT.1,
                                 MESSAGE_RECT.2 - 15, MESSAGE_RECT.3 - 15);
        for (i, line) in message.lines().iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            battle::draw_text_shadow_ls(fb, MESSAGE_RECT.0, MESSAGE_RECT.1 + 2 + i as i32 * 16,
                                        line, ink, shadow, 0);
        }
    }
    if let Some((_, yes)) = chat.yes_no {
        battle::draw_user_window(fb, YESNO_RECT.0, YESNO_RECT.1, YESNO_RECT.2 - 15, YESNO_RECT.3 - 15);
        for (i, label) in ["YES", "NO"].iter().enumerate() {
            battle::draw_text_shadow_ls(fb, YESNO_RECT.0 + 12, YESNO_RECT.1 + 2 + i as i32 * 16,
                                        label, ink, shadow, 0);
        }
        let row = YESNO_RECT.1 + 2 + if yes { 0 } else { 16 };
        battle::draw_text_shadow_ls(fb, YESNO_RECT.0 + 1, row, "▶", ink, shadow, 0);
    }
}

/// The two-column rows both menus print, with the red box on the cursor.
fn draw_rows(fb: &mut FrameBuffer, items: &[&str], col: i32, row: i32, above: usize,
             col_pitch: i32, ink: Rgba, shadow: Rgba) {
    for i in 0..MENU_ROWS {
        for c in 0..2 {
            let index = (above + i) * 2 + c;
            let Some(text) = items.get(index) else {
                continue;
            };
            let x = 8 + c as i32 * col_pitch + 10;
            let y = 96 + i as i32 * 16;
            if c as i32 == col && (above + i) as i32 == row {
                // `sRectangleCursor_Gfx`: the red box rings the entry.
                let red = rgb(ec::TEXT_PAL[ec::TEXT_COLOR_RED]);
                let w = text_width(text) + 8;
                for x2 in x - 4..x - 4 + w {
                    put(fb, x2, y - 3, red);
                    put(fb, x2, y + 13, red);
                }
                for y2 in y - 3..y + 14 {
                    put(fb, x - 4, y2, red);
                    put(fb, x - 5 + w, y2, red);
                }
            }
            battle::draw_text_shadow_ls(fb, x, y, text, ink, shadow, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn frame() -> FrameBuffer {
        FrameBuffer::new(RenderConfig::new(240, 160), Rgba::rgb(0, 0, 0))
    }

    fn at(fb: &FrameBuffer, x: i32, y: i32) -> [u8; 3] {
        let i = (y as usize * 240 + x as usize) * 4;
        [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
    }

    /// One frame with `b` freshly pressed.
    fn press(chat: &mut EasyChat, b: GbButton) {
        let mut input = InputState::new();
        input.begin_frame();
        input.press(b);
        chat.update(&input);
    }

    fn idle(chat: &mut EasyChat) {
        let mut input = InputState::new();
        input.begin_frame();
        chat.update(&input);
    }

    /// A player with a dex: EC_GROUP_POKEMON lists the *seen* species, and the
    /// group's own table is the RSE list — ABRA is in it, CHARMANDER is not
    /// (the National Dex's POKéMON2 is where the Kanto species live).
    fn seen() -> Vec<String> {
        vec!["ABRA".to_string(), "CHARMANDER".to_string()]
    }

    fn new_chat() -> EasyChat {
        EasyChat::new(&seen(), false, false)
    }

    /// The MAIL template: nine words in a 2x5 grid, its tenth slot skipped,
    /// and the group list `PopulateECGroups` builds without the league or the
    /// National Dex (POKéMON + TRAINER..ADJECTIVES = 17 groups).
    #[test]
    fn the_mail_template_is_two_by_five_with_nine_fields() {
        let chat = new_chat();
        assert_eq!(chat.groups.len(), 17, "POKéMON + TRAINER..ADJECTIVES");
        assert_eq!(ec::WordDb::shared().groups()[chat.groups[0]].id, "POKEMON");
        assert_eq!(ec::WordDb::shared().groups()[chat.groups[1]].id, "TRAINER");
        // With the league cleared and the National Dex, EVENTS / MOVE 1 /
        // MOVE 2 / POKéMON2 join (src/easy_chat.c:483).
        let full = EasyChat::new(&[], true, true);
        assert_eq!(full.groups.len(), 20, "no POKéMON group without a dex entry");
        assert_eq!(ec::WordDb::shared().groups()[*full.groups.last().unwrap()].id, "POKEMON2");
        // No dex entry: no POKéMON group.
        assert_eq!(EasyChat::new(&[], false, false).groups[0], 1);
        // The cursor walks the nine fields and skips the tenth slot.
        let mut chat = new_chat();
        press(&mut chat, GbButton::Down);
        press(&mut chat, GbButton::Down);
        press(&mut chat, GbButton::Down);
        press(&mut chat, GbButton::Down);
        assert_eq!((chat.main_row, chat.main_col), (4, 0));
        press(&mut chat, GbButton::Right);
        assert_eq!((chat.main_row, chat.main_col), (4, 0), "the tenth slot is skipped");
        // …and one row further is the footer (`state` 1).
        press(&mut chat, GbButton::Down);
        assert_eq!(chat.stage, Stage::Footer);
        press(&mut chat, GbButton::Up);
        assert_eq!(chat.stage, Stage::Field);
        assert_eq!(chat.main_row, 4);
    }

    /// The word flow: A on a field opens the group list, A on a group its word
    /// list, A on a word drops it into the field and hands the screen back
    /// (`PlaceSelectedWord`), and DEL. ALL empties every field.
    #[test]
    fn words_are_picked_through_the_group_and_word_lists() {
        let mut chat = new_chat();
        press(&mut chat, GbButton::A);
        assert_eq!(chat.stage, Stage::Group);
        // The cursor starts on the first group (POKéMON for a dexed player).
        assert_eq!(chat.group_index(), Some(chat.groups[0]));
        // Down walks the list rows; the mail's own first group is POKéMON, so
        // step down to GREETINGS (index 4 in the ROM's order).
        let greetings = ec::WordDb::shared()
            .groups()
            .iter()
            .position(|g| g.id == "GREETINGS")
            .unwrap();
        let row = chat.groups.iter().position(|g| *g == greetings).unwrap() as i32 / 2;
        for _ in 0..row {
            press(&mut chat, GbButton::Down);
        }
        assert_eq!(chat.group_index(), Some(greetings));
        press(&mut chat, GbButton::A);
        assert_eq!(chat.stage, Stage::Word);
        // The displayed list is the ROM's own order (`GetUnlockedWordsInECGroup`
        // hands out `EC_WORD(group, alphabeticalOrder)`), i.e. alphabetical.
        assert_eq!(chat.words[0], "APOLOGIZE");
        press(&mut chat, GbButton::A);
        assert_eq!(chat.stage, Stage::Field, "placing hands the screen back");
        assert_eq!(chat.field_text(0), Some("APOLOGIZE"));
        // The next field takes its own word — and opening the group list
        // resets its cursor to the first group (`HandleJoypad_SelectField`
        // zeroes selectGroup* on the way in), so POKéMON's only seen word
        // lands there.
        press(&mut chat, GbButton::Down);
        press(&mut chat, GbButton::A);
        press(&mut chat, GbButton::A);
        assert_eq!(chat.words, vec!["ABRA".to_string()], "POKéMON lists the seen ones");
        press(&mut chat, GbButton::A);
        assert_eq!(chat.field_text(2), Some("ABRA"), "the word lands where the cursor is");
        assert_eq!(chat.field_text(0), Some("APOLOGIZE"));
        // B backs out of the lists without changing anything.
        press(&mut chat, GbButton::A);
        assert_eq!(chat.stage, Stage::Group);
        press(&mut chat, GbButton::B);
        assert_eq!(chat.stage, Stage::Field);
        // The footer (row 5) keeps the field's own column — here column 0, so
        // DEL. ALL — and asks its question before emptying anything.
        for _ in 0..4 {
            press(&mut chat, GbButton::Down);
        }
        assert_eq!(chat.stage, Stage::Footer);
        assert_eq!(chat.main_col, 0, "the column carried over from the field");
        assert_eq!(chat.message(), Message::Instructions);
        press(&mut chat, GbButton::A);
        assert_eq!(chat.message(), Message::DeleteAll);
        assert!(chat.yes_no.is_some());
        press(&mut chat, GbButton::A);
        assert_eq!(chat.message(), Message::Instructions);
        assert_eq!(chat.field_text(0), None);
        assert_eq!(chat.field_text(2), None);
    }

    /// The confirm: START asks "The MAIL message / is as shown. Okay?", YES on
    /// a *changed* message ends with `gSpecialVar_Result` true and the words
    /// committed, while an unchanged message ends as not written
    /// (`HasECMessageChanged`) — and the cancel question ends it as a cancel.
    #[test]
    fn the_confirm_reports_whether_the_message_changed() {
        let mut chat = new_chat();
        // Nothing changed: YES on the confirm is `gSpecialVar_Result = FALSE`.
        press(&mut chat, GbButton::Start);
        assert_eq!(chat.message(), Message::Confirm);
        assert_eq!(chat.message().lines(), ["The MAIL message", "is as shown. Okay?"]);
        let keep = chat.update(&press_state(GbButton::A));
        assert!(!keep && !chat.wrote, "an unchanged message is not a write");
        // A picked word changes it.
        let mut chat = new_chat();
        press(&mut chat, GbButton::A);
        press(&mut chat, GbButton::A); // the first group
        let word = chat.words[0].clone();
        press(&mut chat, GbButton::A); // place it
        assert_eq!(chat.field_text(0), Some(word.as_str()));
        press(&mut chat, GbButton::Start);
        let keep = chat.update(&press_state(GbButton::A));
        assert!(!keep && chat.wrote, "a changed message is written");
        assert_eq!(chat.committed()[0], word);
        // NO backs out of the question and START again still works.
        let mut chat = new_chat();
        press(&mut chat, GbButton::Start);
        press(&mut chat, GbButton::Down); // the cursor moves to NO
        press(&mut chat, GbButton::A);
        assert!(chat.yes_no.is_none());
        assert_eq!(chat.stage, Stage::Field);
        // B asks the mail-specific cancel question ("Stop giving the POKéMON
        // MAIL?") and YES ends the screen with `gSpecialVar_Result = 0`.
        press(&mut chat, GbButton::B);
        assert_eq!(chat.message(), Message::Cancel);
        assert_eq!(chat.message().lines()[0], "Stop giving the POKéMON MAIL?");
        let keep = chat.update(&press_state(GbButton::A));
        assert!(!keep && !chat.wrote);
    }

    fn press_state(b: GbButton) -> InputState {
        let mut input = InputState::new();
        input.begin_frame();
        input.press(b);
        input
    }

    /// The screen itself: the chrome's own pixels, the white field box, the
    /// footer's three labels, the frame's orange ring and the instruction box.
    #[test]
    fn the_screen_draws_its_windows_and_the_frame() {
        let mut chat = new_chat();
        press(&mut chat, GbButton::A);  // the group list
        press(&mut chat, GbButton::A);  // its first group (POKéMON)
        assert_eq!(chat.stage, Stage::Word);
        press(&mut chat, GbButton::A);  // place its first word ("ABRA")
        let mut fb = frame();
        draw(&mut fb, &chat);
        // The field window (24, 0) 192x80 is palette 11's white; the chrome
        // outside it is the pale grid (`window.png`'s own colours).
        assert_eq!(at(&fb, 190, 40), [255, 255, 255], "the field box beyond the word slots");
        assert_ne!(at(&fb, 120, 100), [255, 255, 255], "the chrome below it");
        // The frame's ring: the left edge tile at x = (left - 1) * 8 = 16 is
        // the orange frame art, the middle tile (index 0) is transparent.
        let ring = at(&fb, 17, 4);
        assert!(ring[0] > 200 && ring[1] > 90 && ring[1] < 200, "the orange frame: {ring:?}");
        assert_eq!(at(&fb, 190, 4), [255, 255, 255], "the frame stays clear after both underscore fields");
        // The footer (32, 88) 192x16 with its three labels at the ROM's tabs.
        assert_eq!(at(&fb, 40, 92), [255, 255, 255], "the footer window");
        // The instruction box (4, 15) 22x4 = (32, 120): the user frame's own
        // outline at its outer corner.
        assert_eq!(at(&fb, 25, 120), [41, 49, 49], "the message box's frame");
        // A menu takes the list box: the group list's rows print in it.
        let mut chat = new_chat();
        press(&mut chat, GbButton::A);
        let mut fb = frame();
        draw(&mut fb, &chat);
        assert_eq!(at(&fb, 100, 100), [255, 255, 255], "the list box");
        // …and the instruction box is hidden while a menu is up (`HideBg(0)`):
        // its frame's own right-hand stretch (32, 120) 176x32 would reach
        // x 215, past the list box, so the chrome shows there instead.
        let hidden = at(&fb, 200, 124);
        assert_ne!(hidden, [41, 49, 49], "the instruction box is hidden");
        assert_ne!(hidden, [140, 140, 206], "…no frame either");
        let ink_rows = (96..150)
            .flat_map(|y| (16..120).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let p = at(&fb, *x, *y);
                p == [98, 98, 98]
            })
            .count();
        assert!(ink_rows > 60, "the group names print ({ink_rows} ink px)");
        let _ = idle(&mut chat);
    }
}
