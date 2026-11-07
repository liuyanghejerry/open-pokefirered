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
use firered_data::native_easy_chat as native;

pub(super) fn encode_legacy(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for c in text.chars() {
        let code = firered_data::LatinFont::code_char(c).unwrap_or(0xac);
        if code >= 256 {
            bytes.extend([0xf9, code as u8]);
        } else {
            bytes.push(code as u8);
        }
    }
    bytes.push(255);
    bytes
}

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

/// ECInterfaceCmd_22 consumes explicit service completion states. In particular
/// a frame resize short-circuits the icon query, and DMA is queried only in2.
trait ModeServices {
    fn destroy_cursor(&mut self);
    fn hide_arrows(&mut self);
    fn shrink_icons(&mut self);
    fn start_frame(&mut self, animation: u8);
    fn frame_busy(&mut self) -> bool;
    fn icons_busy(&mut self) -> bool;
    fn print_menu(&mut self);
    fn dma_busy(&mut self) -> bool;
    fn show_icons(&mut self);
    fn update_arrows(&mut self);
    fn create_cursor(&mut self);
}
struct ModeCommand {
    state: u8,
}
fn run_mode_task(command: &mut Option<ModeCommand>, services: &mut impl ModeServices) -> bool {
    if let Some(active) = command.as_mut() {
        if !active.run(services) {
            *command = None;
        }
        // Even the command's final callback belongs to Task state2.
        true
    } else {
        false
    }
}
impl ModeCommand {
    fn run(&mut self, services: &mut impl ModeServices) -> bool {
        match self.state {
            0 => {
                services.destroy_cursor();
                services.hide_arrows();
                services.shrink_icons();
                services.start_frame(5);
                self.state = 1;
            }
            1 => {
                if !services.frame_busy() && !services.icons_busy() {
                    services.print_menu();
                    self.state = 2;
                }
            }
            2 => {
                if !services.dma_busy() {
                    services.start_frame(6);
                    services.show_icons();
                    self.state = 3;
                }
            }
            3 => {
                if !services.frame_busy() && !services.icons_busy() {
                    services.update_arrows();
                    services.create_cursor();
                    self.state = 4;
                    return false;
                }
            }
            _ => return false,
        }
        true
    }
}

/// The actual frame-index stepper and native sprite animation clock supply the
/// command's leaves. There is no guessed duration for the mode transition.
struct ModeGraphics {
    display_alpha: bool,
    desired_alpha: bool,
    frame_index: u8,
    frame_target: u8,
    frame_delta: i8,
    icons: firered_data::object_animation::ObjectAnimation,
    cursor_visible: bool,
    arrows_visible: bool,
    copy_pending: bool,
}
impl ModeGraphics {
    fn new() -> Self {
        let mut value = Self {
            display_alpha: false,
            desired_alpha: false,
            frame_index: 18,
            frame_target: 18,
            frame_delta: 0,
            icons: Default::default(),
            cursor_visible: true,
            arrows_visible: true,
            copy_pending: false,
        };
        value.settle(false);
        value
    }
    fn settle(&mut self, alpha: bool) {
        self.display_alpha = alpha;
        self.desired_alpha = alpha;
        self.frame_index = 18;
        self.frame_target = 18;
        self.icons.number = if alpha { 2 } else { 1 };
        self.icons.image = if alpha { 0 } else { 0x20 };
        self.icons.ended = true;
        self.icons.beginning = false;
        self.cursor_visible = true;
        self.arrows_visible = true;
    }
    fn animate(&mut self) {
        // sAnims_ModeWindow: FRAME(tile,4), FRAME(tile,4), END. The existing
        // ObjectAnimation primitive has independent original sprite.c replay.
        let program: &[[i16; 2]] = match self.icons.number {
            1 => &[[0x40, 4], [0x20, 4], [-1, 0]],
            2 => &[[0x40, 4], [0x00, 4], [-1, 0]],
            4 => &[[0x40, 4], [-1, 0]],
            _ => &[[0x60, 0], [-1, 0]],
        };
        self.icons
            .advance(program, false)
            .expect("native Easy Chat icon animation");
    }
}
impl ModeServices for ModeGraphics {
    fn destroy_cursor(&mut self) {
        self.cursor_visible = false;
    }
    fn hide_arrows(&mut self) {
        self.arrows_visible = false;
    }
    fn shrink_icons(&mut self) {
        self.icons.start(4);
    }
    fn start_frame(&mut self, animation: u8) {
        (self.frame_index, self.frame_target) = match animation {
            5 => (18, 22),
            6 => (22, 18),
            _ => unreachable!(),
        };
        self.frame_delta = if self.frame_index < self.frame_target {
            1
        } else {
            -1
        };
    }
    fn frame_busy(&mut self) -> bool {
        if self.frame_index == self.frame_target {
            return false;
        }
        self.frame_index = (i16::from(self.frame_index) + i16::from(self.frame_delta)) as u8;
        self.copy_pending = true;
        self.frame_index != self.frame_target
    }
    fn icons_busy(&mut self) -> bool {
        !self.icons.ended
    }
    fn print_menu(&mut self) {
        self.display_alpha = self.desired_alpha;
        self.copy_pending = true;
    }
    fn dma_busy(&mut self) -> bool {
        self.copy_pending
    }
    fn show_icons(&mut self) {
        self.icons.start(if self.desired_alpha { 2 } else { 1 });
    }
    fn update_arrows(&mut self) {
        self.arrows_visible = true;
    }
    fn create_cursor(&mut self) {
        self.cursor_visible = true;
    }
}

/// Explicit original template identity; the Game currently enters Mail/Profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    Profile,
    BattleStart,
    BattleWon,
    BattleLost,
    Mail,
    MailNoConfirm,
    BardSong,
    Interview,
    TrendyPhrase,
    Questionnaire,
}
impl Template {
    pub fn native_type(self) -> u8 {
        self.info().0
    }
    pub(super) fn info(self) -> (u8, u8, u8, u8) {
        // (native type, template index, rows, frame ID), numColumns is two.
        match self {
            Self::Profile => (0, 0, 2, 0),
            Self::BattleStart => (1, 1, 3, 1),
            Self::BattleWon => (2, 2, 3, 1),
            Self::BattleLost => (3, 3, 3, 1),
            Self::Mail => (4, 4, 5, 2),
            Self::MailNoConfirm => (5, 5, 2, 0),
            Self::BardSong => (6, 6, 3, 1),
            Self::Interview => (7, 7, 3, 1),
            Self::TrendyPhrase => (9, 8, 1, 3),
            Self::Questionnaire => (14, 9, 2, 0),
        }
    }
    pub(super) fn frame(self) -> (i32, i32, i32, i32) {
        match self.info().3 {
            0 => (3, 4, 24, 4),
            1 => (1, 4, 27, 4),
            2 => (3, 0, 24, 10),
            3 => (6, 6, 18, 4),
            _ => unreachable!(),
        }
    }
    pub fn from_native_type(kind: u8) -> Option<Self> {
        match kind {
            0 => Some(Self::Profile),
            1 => Some(Self::BattleStart),
            2 => Some(Self::BattleWon),
            3 => Some(Self::BattleLost),
            4 => Some(Self::Mail),
            5 => Some(Self::MailNoConfirm),
            6 => Some(Self::BardSong),
            7 => Some(Self::Interview),
            9 => Some(Self::TrendyPhrase),
            14 => Some(Self::Questionnaire),
            _ => None,
        }
    }
    pub(super) fn texts(self) -> [Option<&'static [u8]>; 5] {
        match self {
            Self::Profile => [
                Some(native_text("gText_Profile")),
                Some(native_text("gText_CombineFourWordsOrPhrases")),
                Some(native_text("gText_AndMakeYourProfile")),
                Some(native_text("gText_YourProfile")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
            Self::BattleStart => [
                Some(native_text("gText_AtTheBattlesStart")),
                Some(native_text("gText_MakeMessageSixPhrases")),
                Some(native_text("gText_MaxTwoTwelveLetterPhrases")),
                Some(native_text("gText_YourFeelingAtTheBattlesStart")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
            Self::BattleWon => [
                Some(native_text("gText_UponWinningABattle")),
                Some(native_text("gText_MakeMessageSixPhrases")),
                Some(native_text("gText_MaxTwoTwelveLetterPhrases")),
                Some(native_text("gText_WhatYouSayIfYouWin")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
            Self::BattleLost => [
                Some(native_text("gText_UponLosingABattle")),
                Some(native_text("gText_MakeMessageSixPhrases")),
                Some(native_text("gText_MaxTwoTwelveLetterPhrases")),
                Some(native_text("gText_WhatYouSayIfYouLose")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
            Self::Mail => [
                None,
                Some(native_text("gText_CombineNineWordsOrPhrases")),
                Some(native_text("gText_AndMakeAMessage")),
                Some(native_text("gText_TheMailMessage")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
            Self::MailNoConfirm => [
                None,
                Some(native_text("gText_CombineNineWordsOrPhrases")),
                Some(native_text("gText_AndMakeAMessage")),
                None,
                None,
            ],
            Self::BardSong => [
                Some(native_text("gText_TheBardsSong")),
                Some(native_text("gText_ChangeJustOneWordOrPhrase")),
                Some(native_text("gText_AndImproveTheBardsSong")),
                Some(native_text("gText_TheNewSong")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
            Self::Interview => [
                Some(native_text("gText_Interview")),
                Some(native_text("gText_FindWordsThatDescribeYour")),
                Some(native_text("gText_FeelingsRightNow")),
                Some(native_text("gText_TheAnswer")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
            Self::TrendyPhrase => [
                Some(native_text("gText_WhatsHipAndHappening")),
                Some(native_text("gText_CombineTwoWordsOrPhrases")),
                Some(native_text("gText_AndMakeATrendySaying")),
                Some(native_text("gText_TheTrendySaying")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
            Self::Questionnaire => [
                Some(native_text("gText_Questionnaire")),
                Some(native_text("gText_CombineFourWordsOrPhrases")),
                Some(native_text("gText_AndFillOutTheQuestionnaire")),
                Some(native_text("gText_TheAnswer")),
                Some(native_text("gText_IsAsShownOkay")),
            ],
        }
    }
}
#[path = "easy_chat_text.rs"]
mod text;
pub(super) use text::native_text;
#[path = "easy_chat_graphics.rs"]
mod graphics;
#[path = "easy_chat_owner.rs"]
mod owner;

/// The screen's own state, one frame at a time.
pub struct EasyChat {
    /// `ecWordBuffer[9]`: exact native IDs, including invalid imported IDs.
    pub(crate) fields: [u16; 9],
    /// The words the mail arrived with (`words[]`), for `HasECMessageChanged`.
    initial: [u16; 9],
    committed_fields: [u16; 9],
    copied_words: bool,
    committed_legacy_words: [Option<String>; 9],
    template: Template,
    frame_type: u8,
    sounds: Vec<u16>,
    yesno_redraw: bool,
    yesno_destroy: bool,
    yesno_apress_muted: bool,
    exiting_dialog: Option<Dialog>,
    native_owner: Option<owner::Owner>,
    native_graphics: Option<Box<graphics::Graphics>>,
    owner_error: Option<owner::Error>,
    owner_effects: Vec<owner::Effect>,
    legacy_words: [Option<String>; 9],
    initial_legacy_words: [Option<String>; 9],
    legacy_overflow: Vec<String>,
    legacy_input_len: usize,
    pub(crate) stage: Stage,
    state_backup: Stage,
    /// `PopulateECGroups`: indices into the word DB.
    pub(crate) groups: Vec<usize>,
    /// Native species numbers bridged from the owner's seen names. Only
    /// native21 is fully seen-filtered; native0 tests Deoxys alone.
    seen: Vec<u16>,
    pub(crate) main_col: i32,
    pub(crate) main_row: i32,
    pub(crate) group_col: i32,
    pub(crate) group_row: i32,
    pub(crate) group_rows_above: usize,
    pub(crate) word_col: i32,
    pub(crate) word_row: i32,
    pub(crate) word_rows_above: usize,
    /// ToggleGroupAlphaMode retains its choice when returning to the fields.
    pub(crate) alpha_mode: bool,
    mode_command: Option<ModeCommand>,
    mode_graphics: ModeGraphics,
    repeat_held: u16,
    repeat_counter: u16,
    /// The opened group's own word list (`GetUnlockedECWords`).
    pub(crate) words: Vec<String>,
    word_ids: Vec<u16>,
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
    /// Native21 POKéMON once anything has been seen, TRAINER..ADJECTIVES
    /// always, EVENTS/MOVE1/MOVE2 after the league, native0 POKéMON2 with
    /// the National Dex.
    pub fn new(seen: &[String], game_clear: bool, national_dex: bool) -> Self {
        let db = ec::WordDb::shared();
        let groups = db.display_groups(!seen.is_empty(), game_clear, national_dex);
        let seen_ids = seen.iter().filter_map(|name| db.species_id(name)).collect();
        Self {
            count: 9,
            fields: [native::UNDEFINED; 9],
            initial: [native::UNDEFINED; 9],
            committed_fields: [native::UNDEFINED; 9],
            copied_words: false,
            committed_legacy_words: std::array::from_fn(|_| None),
            template: Template::Mail,
            frame_type: 0,
            sounds: Vec::new(),
            yesno_redraw: false,
            yesno_destroy: false,
            yesno_apress_muted: false,
            exiting_dialog: None,
            native_owner: None,
            native_graphics: Some(Box::new(graphics::Graphics::new())),
            owner_error: None,
            owner_effects: Vec::new(),
            legacy_words: std::array::from_fn(|_| None),
            initial_legacy_words: std::array::from_fn(|_| None),
            legacy_overflow: Vec::new(),
            legacy_input_len: 0,
            stage: Stage::Field,
            state_backup: Stage::Field,
            groups,
            seen: seen_ids,
            main_col: 0,
            main_row: 0,
            group_col: 0,
            group_row: 0,
            group_rows_above: 0,
            word_col: 0,
            word_row: 0,
            word_rows_above: 0,
            alpha_mode: false,
            mode_command: None,
            mode_graphics: ModeGraphics::new(),
            repeat_held: 0,
            repeat_counter: 40,
            words: Vec::new(),
            word_ids: Vec::new(),
            open_group: None,
            yes_no: None,
            wrote: false,
            done: false,
        }
    }

    /// Native InitEasyChat: retain every raw ID without lookup or unlock
    /// filtering. FFFF is empty; a disabled or invalid ID still has identity.
    pub fn with_native_words(mut self, words: &[u16; 9]) -> Self {
        self.fields = *words;
        self.initial = *words;
        self.committed_fields = *words;
        self.committed_legacy_words = std::array::from_fn(|_| None);
        self.legacy_words = std::array::from_fn(|_| None);
        self.initial_legacy_words = std::array::from_fn(|_| None);
        self.legacy_overflow.clear();
        self.legacy_input_len = 0;
        self
    }

    /// Legacy text has no native identity. Retain exact nonempty strings as
    /// unresolved, even when a spelling has a known or duplicate dictionary
    /// entry. Empty legacy positions correspond to FFFF, never literal NONE.
    pub fn with_words(self, words: &[String]) -> Self {
        self.with_words_and_native_hints(words, None)
    }

    /// A hint is actual stored identity, never inferred from its spelling.
    /// None + nonempty legacy text remains unresolved in that exact position.
    /// Some(FFFF), invalid IDs and duplicate-spelling IDs remain distinguishable.
    pub fn with_words_and_native_hints(
        mut self,
        words: &[String],
        hints: Option<&[Option<u16>; 9]>,
    ) -> Self {
        self.fields =
            std::array::from_fn(|i| hints.and_then(|h| h[i]).unwrap_or(native::UNDEFINED));
        self.initial = self.fields;
        self.legacy_words = std::array::from_fn(|i| {
            if hints.and_then(|h| h[i]).is_some() {
                None
            } else {
                words.get(i).filter(|w| !w.is_empty()).cloned()
            }
        });
        self.initial_legacy_words = self.legacy_words.clone();
        self.committed_fields = self.fields;
        self.committed_legacy_words = self.legacy_words.clone();
        self.legacy_overflow = words.get(9..).unwrap_or(&[]).to_vec();
        self.legacy_input_len = words.len();
        self
    }

    pub fn edited_native_hints(&self) -> [Option<u16>; 9] {
        std::array::from_fn(|i| {
            if self.legacy_words[i].is_some() {
                None
            } else {
                Some(self.fields[i])
            }
        })
    }
    pub fn committed_native_hints(&self) -> [Option<u16>; 9] {
        std::array::from_fn(|i| {
            if self.committed_legacy_words[i].is_some() {
                None
            } else {
                Some(self.committed_fields[i])
            }
        })
    }

    /// Mail has nine fields; the separate profile template has four.
    pub fn with_count(mut self, count: usize) -> Self {
        assert!(
            matches!(count, 4 | 9),
            "use explicit with_template for other native layouts"
        );
        self.count = count;
        self.template = if count == 4 {
            Template::Profile
        } else {
            Template::Mail
        };
        self
    }
    pub fn with_template(mut self, template: Template) -> Self {
        self.template = template;
        self.count = (usize::from(template.info().2) * 2).min(9);
        self
    }
    /// Original caller identity, independent of the shared field-screen slot.
    pub fn native_type(&self) -> u8 { self.template.native_type() }
    pub fn with_frame_type(mut self, frame_type: u8) -> Self {
        self.frame_type = frame_type;
        self
    }
    pub fn take_sounds(&mut self) -> Vec<u16> {
        std::mem::take(&mut self.sounds)
    }
    pub fn edited_native_words(&self) -> [u16; 9] {
        self.fields
    }
    pub fn committed_native_words(&self) -> [u16; 9] {
        self.committed_fields
    }
    /// Set at the original Confirm handler's external-word copy, including an
    /// unchanged confirmation. Initial entry, editing and Cancel never set it.
    pub fn has_copied_words(&self) -> bool {
        self.copied_words
    }

    /// A caller must retain this sidecar or explicitly resolve it before
    /// replacing a legacy mail with a native record. No ID is guessed here.
    pub fn unresolved_legacy_words(&self) -> Vec<(usize, &str)> {
        self.legacy_words
            .iter()
            .enumerate()
            .filter_map(|(i, word)| word.as_deref().map(|word| (i, word)))
            .chain(
                self.legacy_overflow
                    .iter()
                    .enumerate()
                    .map(|(i, word)| (i + 9, word.as_str())),
            )
            .collect()
    }
    pub fn has_unresolved_legacy_words(&self) -> bool {
        self.legacy_words.iter().any(Option::is_some) || !self.legacy_overflow.is_empty()
    }

    /// The main grid's row count for this screen's field count — the ROM's
    /// template `numRows`: 5 for the mail, 2 for the profile.
    fn menu_rows(&self) -> i32 {
        i32::from(self.template.info().2)
    }

    /// The field's own word, if it has one.
    pub fn field_text(&self, index: usize) -> Option<&str> {
        if let Some(legacy) = self.legacy_words.get(index)?.as_deref() {
            return Some(legacy);
        }
        let id = *self.fields.get(index)?;
        if id == native::UNDEFINED {
            None
        } else {
            Some(ec::WordDb::shared().word(id).unwrap_or("???"))
        }
    }

    /// Rendering compatibility never assigns a word identity to old text.
    /// Unsupported legacy characters use the font's '?' only on screen; the
    /// exact original Unicode payload remains in its untouched sidecar.
    pub(super) fn encoded_field(&self, index: usize) -> Option<Vec<u8>> {
        if let Some(word) = self.legacy_words.get(index)?.as_ref() {
            Some(encode_legacy(word))
        } else {
            let id = *self.fields.get(index)?;
            (id != native::UNDEFINED).then(|| native::copy_word(id).to_vec())
        }
    }
    pub(super) fn encoded_field_row(&self, row: usize) -> Vec<u8> {
        let mut bytes = vec![0xfc, 0x11, 17];
        for column in 0..2 {
            let index = row * 2 + column;
            if index >= self.count {
                break;
            }
            if let Some(word) = self.encoded_field(index) {
                bytes.extend_from_slice(&word[..word.len() - 1]);
            } else {
                bytes.extend([0xfc, 1, 4]);
                for _ in 0..7 {
                    bytes.extend([0xf9, 9]);
                }
                bytes.extend([0xfc, 1, 2]);
            }
            bytes.extend([0xfc, 0x11, 17]);
        }
        bytes.push(255);
        bytes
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
            .get((self.group_row as usize + self.group_rows_above) * 2 + self.group_col as usize)
            .copied()
    }

    /// Exact native group selection list, preserving IDs and source ordering.
    fn group_words(&self, gi: usize) -> Vec<u16> {
        ec::WordDb::shared().unlocked_words(gi, |species| self.seen.contains(&species))
    }

    /// Compatibility text view for the old profile/legacy caller. Untouched
    /// unresolved strings and excess entries are preserved, not reconstructed.
    /// Native Mail owners must use committed_native_words and retain any sidecar.
    pub fn edited(&self) -> Vec<String> {
        self.text_payload(&self.fields, &self.legacy_words)
    }
    pub fn committed(&self) -> Vec<String> {
        self.text_payload(&self.committed_fields, &self.committed_legacy_words)
    }
    fn text_payload(&self, words: &[u16; 9], legacy: &[Option<String>; 9]) -> Vec<String> {
        (0..self.count.max(self.legacy_input_len))
            .map(|i| {
                if i >= 9 {
                    self.legacy_overflow[i - 9].clone()
                } else if let Some(word) = &legacy[i] {
                    word.clone()
                } else if words[i] == native::UNDEFINED {
                    String::new()
                } else {
                    ec::WordDb::shared()
                        .word(words[i])
                        .unwrap_or("???")
                        .to_owned()
                }
            })
            .collect()
    }
    fn message_changed(&self) -> bool {
        self.fields[..self.count] != self.initial[..self.count]
            || self.legacy_words[..self.count] != self.initial_legacy_words[..self.count]
    }
    fn commit_words(&mut self) {
        self.copied_words = true;
        self.committed_fields[..self.count].copy_from_slice(&self.fields[..self.count]);
        self.committed_legacy_words[..self.count]
            .clone_from_slice(&self.legacy_words[..self.count]);
    }
    fn confirm_dialog(&mut self) -> u16 {
        let empty = (0..self.count)
            .all(|i| self.fields[i] == native::UNDEFINED && self.legacy_words[i].is_none());
        self.open_dialog(if empty {
            Dialog::Cancel
        } else {
            Dialog::Confirm
        })
    }
    fn open_dialog(&mut self, dialog: Dialog) -> u16 {
        self.state_backup = self.stage;
        self.yes_no = Some((dialog, dialog == Dialog::Confirm));
        match dialog {
            Dialog::DeleteAll => 4,
            Dialog::Cancel => 5,
            Dialog::Confirm => 6,
        }
    }

    fn set_field(&mut self, word: u16) {
        let index = self.field_index();
        if index < self.count {
            self.fields[index] = word;
            self.legacy_words[index] = None; // Explicit player replacement/deletion only.
        }
    }

    fn place_selected_word(&mut self) {
        let index = (self.word_row as usize + self.word_rows_above) * 2 + self.word_col as usize;
        if let Some(id) = self.word_ids.get(index).copied() {
            self.set_field(id);
        }
        self.stage = Stage::Field;
    }

    fn group_cursor_too_far_right(&self) -> bool {
        if self.alpha_mode {
            self.group_col > ec::alphabet_keyboard().max_column_by_row[self.group_row as usize]
        } else {
            2 * (self.group_row as usize + self.group_rows_above) + self.group_col as usize
                >= self.groups.len()
        }
    }
    fn clamp_group_column(&mut self) {
        while self.group_col > 0 && self.group_cursor_too_far_right() {
            self.group_col -= 1;
        }
    }
    fn group_blue_box(&mut self) {
        self.group_col = -1;
        if self.group_row != 0 {
            self.group_row -= 1;
        }
    }
    fn selected_letter(&self) -> usize {
        ec::alphabet_keyboard().layout[self.group_row as usize][self.group_col as usize] as usize
    }
    fn toggle_group_alpha(&mut self) -> u16 {
        self.group_col = 0;
        self.group_row = 0;
        self.group_rows_above = 0;
        self.alpha_mode = !self.alpha_mode;
        22
    }
    fn open_selected_group(&mut self) -> u16 {
        self.word_ids = if self.alpha_mode {
            ec::WordDb::shared().alphabetical_words(
                self.selected_letter(),
                &self.groups,
                |species| self.seen.contains(&species),
            )
        } else if let Some(group) = self.group_index() {
            self.group_words(group)
        } else {
            Vec::new()
        };
        self.words = self
            .word_ids
            .iter()
            .map(|&id| {
                ec::WordDb::shared()
                    .word(id)
                    .expect("native selection ID")
                    .to_owned()
            })
            .collect();
        self.open_group = if self.alpha_mode {
            None
        } else {
            self.group_index()
        };
        if self.word_ids.is_empty() {
            return 0;
        }
        self.stage = Stage::Word;
        self.word_col = 0;
        self.word_row = 0;
        self.word_rows_above = 0;
        11
    }

    /// SelectGroupCursorAction. Y is the local visible row, independent of
    /// rowsAbove; the blue controls are reached at either horizontal edge.
    fn move_group_cursor(&mut self, action: u16) -> u16 {
        if self.group_col == -1 {
            match action {
                2 => self.group_row = (self.group_row + 2) % 3,
                3 => self.group_row = (self.group_row + 1) % 3,
                1 => {
                    self.group_row += 1;
                    self.group_col = if self.alpha_mode {
                        ec::alphabet_keyboard().max_column_by_row[self.group_row as usize]
                    } else {
                        1
                    };
                    self.clamp_group_column();
                }
                0 => {
                    self.group_col = 0;
                    self.group_row += 1;
                }
                _ => return 0,
            }
            return 14;
        }
        if self.alpha_mode {
            match action {
                2 => {
                    self.group_row = (self.group_row + 3) % 4;
                    self.clamp_group_column();
                }
                3 => {
                    self.group_row = (self.group_row + 1) % 4;
                    self.clamp_group_column();
                }
                0 => {
                    self.group_col += 1;
                    if self.group_cursor_too_far_right() {
                        self.group_blue_box();
                    }
                }
                1 => {
                    self.group_col -= 1;
                    if self.group_col < 0 {
                        self.group_blue_box();
                    }
                }
                _ => return 0,
            }
            return 14;
        }
        match action {
            2 => {
                if self.group_row + self.group_rows_above as i32 != 0 {
                    if self.group_row != 0 {
                        self.group_row -= 1;
                        return 14;
                    }
                    self.group_rows_above -= 1;
                    return 16;
                }
            }
            3 => {
                if self.group_row as usize + self.group_rows_above
                    < self.groups.len().div_ceil(2) - 1
                {
                    let result = if self.group_row < 3 {
                        self.group_row += 1;
                        14
                    } else {
                        self.group_rows_above += 1;
                        15
                    };
                    self.clamp_group_column();
                    return result;
                }
            }
            1 => {
                if self.group_col != 0 {
                    self.group_col -= 1;
                } else {
                    self.group_blue_box();
                }
                return 14;
            }
            0 => {
                if self.group_col < 1 {
                    self.group_col += 1;
                    if self.group_cursor_too_far_right() {
                        self.group_blue_box();
                    }
                } else {
                    self.group_blue_box();
                }
                return 14;
            }
            _ => {}
        }
        0
    }

    fn clamp_word_column(&mut self) {
        let index = (self.word_row as usize + self.word_rows_above) * 2 + self.word_col as usize;
        if index >= self.word_ids.len() && self.word_col > 0 {
            self.word_col -= 1;
        }
    }
    /// SelectWordCursorAction, including START/SELECT four-row paging.
    fn move_word_cursor(&mut self, action: u16) -> u16 {
        let last = self.word_ids.len().saturating_sub(1) / 2;
        match action {
            2 => {
                if self.word_row as usize + self.word_rows_above > 0 {
                    let result = if self.word_row > 0 {
                        self.word_row -= 1;
                        17
                    } else {
                        self.word_rows_above -= 1;
                        18
                    };
                    self.clamp_word_column();
                    return result;
                }
            }
            3 => {
                if self.word_row as usize + self.word_rows_above < last {
                    let result = if self.word_row < 3 {
                        self.word_row += 1;
                        17
                    } else {
                        self.word_rows_above += 1;
                        19
                    };
                    self.clamp_word_column();
                    return result;
                }
            }
            1 => {
                self.word_col = 1 - self.word_col;
                self.clamp_word_column();
                return 17;
            }
            0 => {
                self.word_col = 1 - self.word_col;
                if (self.word_row as usize + self.word_rows_above) * 2 + self.word_col as usize
                    >= self.word_ids.len()
                {
                    self.word_col = 0;
                }
                return 17;
            }
            4 => {
                if self.word_rows_above != 0 {
                    self.word_rows_above = self.word_rows_above.saturating_sub(4);
                    return 20;
                }
            }
            5 => {
                if last >= 4 && self.word_rows_above <= last - 4 {
                    self.word_rows_above = (self.word_rows_above + 4).min(last - 3);
                    self.clamp_word_column();
                    return 21;
                }
            }
            _ => {}
        }
        0
    }
    /// Original JOY_NEW priority is separate from JOY_REPT; held buttons must
    /// not confirm, cancel, toggle mode or turn a page.
    fn handle_group_keys(&mut self, new: u16, repeat: u16) -> u16 {
        if new & 2 != 0 {
            self.stage = Stage::Field;
            return 10;
        }
        if new & 1 != 0 {
            if self.group_col != -1 {
                return self.open_selected_group();
            }
            return match self.group_row {
                0 => self.toggle_group_alpha(),
                1 => {
                    self.set_field(native::UNDEFINED);
                    1
                }
                _ => {
                    self.stage = Stage::Field;
                    10
                }
            };
        }
        if new & 4 != 0 {
            return self.toggle_group_alpha();
        }
        for (key, action) in [(64, 2), (128, 3), (32, 1), (16, 0)] {
            if repeat & key != 0 {
                return self.move_group_cursor(action);
            }
        }
        0
    }
    fn handle_word_keys(&mut self, new: u16, repeat: u16) -> u16 {
        if new & 2 != 0 {
            self.stage = Stage::Group;
            return 13;
        }
        if new & 1 != 0 {
            self.place_selected_word();
            return 12;
        }
        if new & 8 != 0 {
            return self.move_word_cursor(4);
        }
        if new & 4 != 0 {
            return self.move_word_cursor(5);
        }
        for (key, action) in [(64, 2), (128, 3), (32, 1), (16, 0)] {
            if repeat & key != 0 {
                return self.move_word_cursor(action);
            }
        }
        0
    }
    fn read_keys(&mut self, input: &InputState) -> (u16, u16) {
        let held = input.raw_current();
        let new = input.pressed_mask();
        let mut repeat = new;
        if held != 0 && held == self.repeat_held {
            self.repeat_counter = self.repeat_counter.wrapping_sub(1);
            if self.repeat_counter == 0 {
                repeat = held;
                self.repeat_counter = 5;
            }
        } else {
            self.repeat_counter = 40;
        }
        self.repeat_held = held;
        (new, repeat)
    }

    /// Compatibility full-frame driver. Game calls the separate main_callback
    /// and real outer vblank instead; drawing never publishes pending work.
    pub fn update(&mut self, input: &InputState) -> bool {
        self.vblank();
        self.main_callback(input)
    }
    /// Standalone compatibility adapter with its own cold-boot 40/5 repeat
    /// counter. The Game must use main_callback_with_repeated_keys so global
    /// naming/PC delay changes, held-key history and L=A behavior survive.
    pub fn main_callback(&mut self, input: &InputState) -> bool {
        if self.done {
            return false;
        }
        let (_, repeat) = self.read_keys(input);
        self.main_callback_with_repeated_keys(input, repeat)
    }
    /// One native CB2 using the outer ReadKeys result: NEW is remapped in
    /// input, while newAndRepeatedKeys is the original physical channel.
    /// This entry neither runs ReadKeys again nor resets its global counter.
    pub fn main_callback_with_repeated_keys(
        &mut self,
        input: &InputState,
        new_and_repeated_keys: u16,
    ) -> bool {
        if self.done {
            return false;
        }
        self.run_native_owner(input.pressed_mask(), new_and_repeated_keys, true,
            |owner, services| owner.tick(services))
    }

    /// DoEasyChatScreen installs the task immediately; its caller still owns
    /// the current CB2. The field's RunTasks must execute Init before a new
    /// Easy Chat CB2 can start.
    pub(crate) fn enter_native_task(&mut self) {
        self.run_native_owner(0, 0, true, |owner, services| {
            owner.enter(services);
            Ok(true)
        });
    }

    pub(crate) fn initializing(&self) -> bool {
        self.native_owner.as_ref().is_some_and(|o|
            o.task == owner::Task::Init && !o.has_returned())
    }

    pub(crate) fn initialization_started(&self) -> bool {
        self.native_owner.as_ref().is_some_and(|o| o.state != 0 || o.task != owner::Task::Init)
    }

    /// Only the live shared task invokes this entry. An initializer waiting
    /// on DMA remains inside this same task/CB2, with no sprite/palette tail.
    pub(crate) fn run_native_task(&mut self, new: u16, repeat: u16) -> bool {
        let continuing = self.initializing() && self.initialization_started();
        self.run_native_owner(new, repeat, !continuing, |owner, services| {
            owner.task_callback(services)?;
            Ok(!owner.has_returned())
        })
    }

    /// The active CB2 owns this tail, including after the task hands the next
    /// callback back to its caller. Never run it while Init is still spinning.
    pub(crate) fn finish_native_callback(&mut self) {
        use owner::{Effect, Services};
        self.run_native_owner(0, 0, false, |owner, services| {
            services.effect(Effect::AnimateSprites);
            services.effect(Effect::BuildOamBuffer);
            services.effect(Effect::UpdatePaletteFade);
            Ok(!owner.has_returned())
        });
    }

    fn run_native_owner(
        &mut self,
        new: u16,
        repeat: u16,
        clear_effects: bool,
        callback: impl FnOnce(&mut owner::Owner, &mut NativeServices<'_>) -> Result<bool, owner::Error>,
    ) -> bool {
        let mut owner = self
            .native_owner
            .take()
            .unwrap_or_else(|| owner::Owner::new(self.template.native_type()));
        let mut graphics = self
            .native_graphics
            .take()
            .expect("Easy Chat graphics owner");
        if clear_effects { self.owner_effects.clear(); }
        let result = {
            let mut services = NativeServices {
                chat: self,
                graphics: &mut graphics,
                new,
                repeat,
                waiting_dma: false,
            };
            callback(&mut owner, &mut services)
        };
        match result {
            Ok(keep) => self.done = !keep,
            Err(error) => {
                self.owner_error = Some(error);
                self.done = true;
            }
        }
        // Compatibility diagnostics mirror the actual command, never drive it.
        self.mode_command =
            (owner.task == owner::Task::Run && owner.state == 2 && owner.command.id == 22)
                .then_some(ModeCommand {
                    state: owner.command.state,
                });
        self.mode_graphics.frame_index = graphics.frame_index;
        self.mode_graphics.cursor_visible = graphics
            .sprites
            .iter()
            .flatten()
            .any(|s| s.role == graphics::Role::RectLeft);
        if let Some(sprite) = graphics
            .sprites
            .iter()
            .flatten()
            .find(|s| s.role == graphics::Role::Mode)
        {
            self.mode_graphics.icons = sprite.anim.clone();
        }
        self.native_owner = Some(owner);
        self.native_graphics = Some(graphics);
        !self.done
    }
    pub fn vblank(&mut self) {
        let Some(mut graphics) = self.native_graphics.take() else {
            return;
        };
        if let Some(owner) = self.native_owner.take() {
            {
                let mut services = NativeServices {
                    chat: self,
                    graphics: &mut graphics,
                    new: 0,
                    repeat: 0,
                    waiting_dma: false,
                };
                owner.vblank(&mut services);
            }
            self.native_owner = Some(owner);
        }
        graphics.outer_vblank();
        self.native_graphics = Some(graphics);
    }
    pub fn ready_for_input(&self) -> bool {
        self.native_owner
            .as_ref()
            .is_some_and(|o| o.task == owner::Task::Run && o.state == 1 && !o.has_returned())
    }
    pub fn returned(&self) -> bool {
        self.done
    }
    pub fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({"template":self.template.native_type(),"editor_state":self.native_state(),"stage":format!("{:?}",self.stage),"fields":self.fields,"committed":self.committed_fields,
            "groups":self.groups,"word_ids":self.word_ids,
            "main":[self.main_col,self.main_row],"group":[self.group_col,self.group_row,self.group_rows_above as i32],"word":[self.word_col,self.word_row,self.word_rows_above as i32],
            "ready_for_input":self.ready_for_input(),"returned":self.returned(),"wrote":self.wrote,"yes_no":self.yes_no.map(|(d,yes)|serde_json::json!({"dialog":format!("{d:?}"),"yes":yes})),
            "owner":self.native_owner.as_ref().map(|o|serde_json::json!({"task":format!("{:?}",o.task),"state":o.state,"command":o.command.id,"command_state":o.command.state,"vblank_enabled":o.vblank_enabled})),
            "graphics":self.native_graphics.as_ref().map(|g|g.debug()),"error":self.owner_error.map(|e|format!("{e:?}")),"effects":self.owner_effects.iter().map(|e|format!("{e:?}")).collect::<Vec<_>>()})
    }

    /// Native EasyChatScreen_HandleJoypad. This is the production input leaf
    /// called by the owner; group/word priorities retain their separate native
    /// NEW and REPT channels. No service completion is synthesized here.
    pub(super) fn native_action(&mut self, new: u16, repeat: u16) -> u16 {
        if let Some((dialog, mut yes)) = self.yes_no {
            let choice = if new & 1 != 0 {
                if !self.yesno_apress_muted {
                    self.sounds.push(5);
                }
                Some(yes)
            } else if new & 2 != 0 {
                Some(false)
            } else {
                if new & 64 != 0 {
                    if !yes {
                        self.sounds.push(5);
                    }
                    yes = true;
                    self.yesno_redraw = true;
                } else if new & 128 != 0 {
                    if yes {
                        self.sounds.push(5);
                    }
                    yes = false;
                    self.yesno_redraw = true;
                }
                None
            };
            if let Some(yes) = choice {
                self.yes_no = None;
                self.yesno_destroy = true;
                if !yes {
                    self.stage = if dialog == Dialog::DeleteAll {
                        Stage::Footer
                    } else {
                        self.state_backup
                    };
                    return 7;
                }
                return match dialog {
                    Dialog::Cancel => {
                        self.wrote = false;
                        self.exiting_dialog = Some(dialog);
                        23
                    }
                    Dialog::Confirm => {
                        self.wrote = self.message_changed();
                        self.commit_words();
                        self.exiting_dialog = Some(dialog);
                        23
                    }
                    Dialog::DeleteAll => {
                        for i in 0..self.count {
                            self.fields[i] = native::UNDEFINED;
                            self.legacy_words[i] = None;
                        }
                        self.stage = Stage::Footer;
                        8
                    }
                };
            }
            self.yes_no = Some((dialog, yes));
            return 0;
        }
        match self.stage {
            Stage::Field => {
                if new & 1 != 0 {
                    self.stage = Stage::Group;
                    self.group_col = 0;
                    self.group_row = 0;
                    self.group_rows_above = 0;
                    return 9;
                }
                if new & 2 != 0 {
                    return self.open_dialog(Dialog::Cancel);
                }
                if new & 8 != 0 {
                    return self.confirm_dialog();
                }
                if new & 64 != 0 {
                    self.main_row -= 1;
                } else if new & 32 != 0 {
                    self.main_col -= 1;
                } else if new & 128 != 0 {
                    self.main_row += 1;
                } else if new & 16 != 0 {
                    self.main_col += 1;
                } else {
                    return 0;
                }
                let rows = self.menu_rows();
                if self.main_row < 0 {
                    self.main_row = rows;
                }
                if self.main_row > rows {
                    self.main_row = 0;
                }
                if self.main_row == rows {
                    self.main_col = self.main_col.min(2);
                    self.stage = Stage::Footer;
                    return 3;
                }
                if self.main_col < 0 {
                    self.main_col = 1;
                }
                if self.main_col >= 2 {
                    self.main_col = 0;
                }
                if self.template == Template::Mail && self.main_col == 1 && self.main_row == 4 {
                    self.main_col = 0;
                }
                2
            }
            Stage::Footer => {
                if new & 1 != 0 {
                    return match self.main_col {
                        0 => self.open_dialog(Dialog::DeleteAll),
                        1 => self.open_dialog(Dialog::Cancel),
                        _ => self.confirm_dialog(),
                    };
                }
                if new & 2 != 0 {
                    return self.open_dialog(Dialog::Cancel);
                }
                if new & 8 != 0 {
                    return self.confirm_dialog();
                }
                if new & 64 != 0 {
                    self.main_row -= 1;
                } else if new & 32 != 0 {
                    self.main_col -= 1;
                } else if new & 128 != 0 {
                    self.main_row = 0;
                } else if new & 16 != 0 {
                    self.main_col += 1;
                } else {
                    return 0;
                }
                if self.main_row == self.menu_rows() {
                    if self.main_col < 0 {
                        self.main_col = 2;
                    }
                    if self.main_col >= 3 {
                        self.main_col = 0;
                    }
                    return 3;
                }
                self.main_col = self.main_col.min(1);
                if self.template == Template::Mail && self.main_col == 1 && self.main_row == 4 {
                    self.main_col = 0;
                }
                self.stage = Stage::Field;
                2
            }
            Stage::Group => self.handle_group_keys(new, repeat),
            Stage::Word => self.handle_word_keys(new, repeat),
        }
    }

    /// The group the cursor is on (`GetSelectedGroupByIndex`), for a harness
    /// that has to find a known group; None on the rows under the box.
    pub fn group_id(&self) -> Option<&str> {
        if self.alpha_mode {
            return None;
        }
        let gi = self.group_index()?;
        Some(ec::WordDb::shared().groups()[gi].id.as_str())
    }

    /// The word the word list's cursor is on (`GetDisplayedWordByIndex`).
    pub fn selected_word(&self) -> Option<&str> {
        self.words
            .get((self.word_row as usize + self.word_rows_above) * 2 + self.word_col as usize)
            .map(|w| w.as_str())
    }

    pub fn selected_native_word(&self) -> Option<u16> {
        self.word_ids
            .get((self.word_row as usize + self.word_rows_above) * 2 + self.word_col as usize)
            .copied()
    }

    pub(super) fn native_state(&self) -> u8 {
        if let Some(dialog) = self.yes_no.map(|x| x.0).or(self.exiting_dialog) {
            match dialog {
                Dialog::Cancel => 4,
                Dialog::DeleteAll => 5,
                Dialog::Confirm => 6,
            }
        } else {
            match self.stage {
                Stage::Field => 0,
                Stage::Footer => 1,
                Stage::Group => 2,
                Stage::Word => 3,
            }
        }
    }
    pub(super) fn interface_text(&self, id: u8) -> [Option<&'static [u8]>; 2] {
        let t = self.template.texts();
        match id {
            0 => [t[1], t[2]],
            1 => [
                Some(native_text("gText_AllTextBeingEditedWill")),
                Some(native_text("gText_BeDeletedThatOkay")),
            ],
            2 => [
                Some(native_text(if self.template == Template::Mail {
                    "gText_StopGivingPkmnMail"
                } else {
                    "gText_QuitEditing"
                })),
                None,
            ],
            3 => [t[3], t[4]],
            _ => [None, None],
        }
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

struct NativeServices<'a> {
    chat: &'a mut EasyChat,
    graphics: &'a mut graphics::Graphics,
    new: u16,
    repeat: u16,
    waiting_dma: bool,
}
impl owner::Services for NativeServices<'_> {
    fn effect(&mut self, e: owner::Effect) {
        self.chat.owner_effects.push(e);
        if let owner::Effect::PlaySE(id) = e {
            self.chat.sounds.push(id);
        }
        if let owner::Effect::CreateYesNoMenuWithInitialCursorPos(_) = e {
            self.chat.yesno_apress_muted = false;
        }
        self.graphics.effect(e, self.chat);
    }
    fn query(&mut self, q: owner::Query) -> i32 {
        let value = self.graphics.query(q, self.chat);
        if q == owner::Query::IsDma3ManagerBusyWithBgCopy {
            self.waiting_dma = value != 0;
        }
        value
    }
    fn handle_joypad(&mut self) -> u16 {
        let action = self.chat.native_action(self.new, self.repeat);
        if std::mem::take(&mut self.chat.yesno_destroy) {
            self.graphics.destroy_yesno();
        }
        if std::mem::take(&mut self.chat.yesno_redraw) {
            if let Some((_, yes)) = self.chat.yes_no {
                self.graphics.redraw_yesno(yes);
            }
        }
        action
    }
    // GBA IRQs may run while the original nonlink init spins on DMA. This
    // cooperative host yields ONLY at that real pending service so its outer
    // interrupt can publish work; it never clears busy by elapsed callbacks.
    fn should_yield_init(&mut self) -> bool {
        self.waiting_dma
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
            put(
                fb,
                dst.0 + x as i32,
                dst.1 + y as i32,
                Rgba::rgb(sheet[o], sheet[o + 1], sheet[o + 2]),
            );
        }
    }
}

/// A sprite sheet's cell, skipping index 0.
fn blit(
    fb: &mut FrameBuffer,
    sheet: &[u8],
    sheet_w: usize,
    w: usize,
    h: usize,
    src: (usize, usize),
    dst: (i32, i32),
) {
    for y in 0..h {
        for x in 0..w {
            let o = ((src.1 + y) * sheet_w + src.0 + x) * 4;
            if sheet[o + 3] == 0 {
                continue;
            }
            put(
                fb,
                dst.0 + x as i32,
                dst.1 + y as i32,
                Rgba::rgb(sheet[o], sheet[o + 1], sheet[o + 2]),
            );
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
    if let Some(graphics) = &chat.native_graphics {
        graphics.draw(fb);
    }
}
#[allow(dead_code)]
fn draw_legacy(fb: &mut FrameBuffer, chat: &EasyChat) {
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
            put(
                fb,
                x as i32,
                y as i32,
                Rgba::rgb(chrome[o], chrome[o + 1], chrome[o + 2]),
            );
        }
    }
    if !menu_open {
        // The phrase frame window: a white field the words print on.
        let rect = (
            FRAME_LEFT * 8,
            FRAME_TOP * 8,
            FRAME_WIDTH * 8,
            FRAME_HEIGHT * 8,
        );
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
            battle::draw_text_shadow_ls(
                fb,
                FOOTER_RECT.0 + FOOTER_TABS[i],
                FOOTER_RECT.1 + 2,
                label,
                colour,
                shadow,
                0,
            );
        }
    }
    // BG1: the frame's ring — around the fields, or (with a menu up,
    // `RedrawFrameByRect(1, 10, 23, 10)`) around the list box.
    let (left, top, right, bottom) = if menu_open {
        (0, 0, 0, 0) // Native list frame is drawn after its clipped BG2 below.
    } else {
        (
            FRAME_LEFT,
            FRAME_TOP,
            FRAME_LEFT + FRAME_WIDTH,
            FRAME_TOP + FRAME_HEIGHT,
        )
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
        let word_menu = chat.stage == Stage::Word;
        let index = if word_menu {
            18
        } else {
            chat.mode_graphics.frame_index
        };
        let top = 10 + i32::from(index.saturating_sub(18));
        let height = 10 - 2 * i32::from(index.saturating_sub(18));
        let left = if word_menu { 0 } else { 1 };
        let width = if word_menu { 30 } else { 23 };
        let clip = (
            (left + 1) * 8,
            (top + 1) * 8,
            (width - 2) * 8,
            (height - 2) * 8,
        );
        fill(fb, clip, white);
        // WIN0 clips BG2 to the current frame interior. Draw into a temporary
        // surface, then composite only that native register rectangle.
        let mut text = fb.clone();
        if word_menu {
            draw_rows(
                &mut text,
                &chat.words.iter().map(String::as_str).collect::<Vec<_>>(),
                chat.word_col,
                chat.word_row,
                chat.word_rows_above,
                13 * 8,
                ink,
                shadow,
            );
        } else if chat.mode_graphics.display_alpha {
            draw_alphabet_keyboard(&mut text);
        } else {
            let names: Vec<&str> = chat
                .groups
                .iter()
                .map(|&gi| db.groups()[gi].name.as_str())
                .collect();
            draw_rows(
                &mut text,
                &names,
                -1,
                0,
                chat.group_rows_above,
                84,
                ink,
                shadow,
            );
        }
        for y in clip.1..clip.1 + clip.3 {
            for x in clip.0..clip.0 + clip.2 {
                let at = ((y * 240 + x) * 4) as usize;
                fb.data[at..at + 4].copy_from_slice(&text.data[at..at + 4]);
            }
        }
        draw_list_frame(fb, left, top, width, height);
        if !word_menu {
            // Original 64x32 mode and 64x64 help sprites, centered at208,80/128.
            blit(
                fb,
                ec::mode_window(),
                64,
                64,
                32,
                (0, usize::from(chat.mode_graphics.icons.image / 32) * 32),
                (176, 64),
            );
            blit(fb, ec::button_window(), 64, 64, 64, (0, 0), (176, 96));
            if chat.mode_graphics.cursor_visible {
                let (x, y, anim) = if chat.alpha_mode {
                    alpha_cursor_geometry(chat.group_col, chat.group_row)
                } else if chat.group_col == -1 {
                    (216, 112 + chat.group_row * 16, 1)
                } else {
                    (58 + chat.group_col * 84, 96 + chat.group_row * 16, 0)
                };
                draw_rectangle_cursor(fb, x, y, anim);
            }
        }
    }
    // BG0: the instructions / confirm box — hidden while a menu is up
    // (`HideBg(0)`, `ECInterfaceCmd_09`, and every question this screen asks
    // comes from the field or footer screen anyway) — then the YES/NO.
    if !menu_open {
        let message = chat.message();
        battle::draw_user_window(
            fb,
            MESSAGE_RECT.0,
            MESSAGE_RECT.1,
            MESSAGE_RECT.2 - 15,
            MESSAGE_RECT.3 - 15,
        );
        for (i, line) in message.lines().iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            battle::draw_text_shadow_ls(
                fb,
                MESSAGE_RECT.0,
                MESSAGE_RECT.1 + 2 + i as i32 * 16,
                line,
                ink,
                shadow,
                0,
            );
        }
    }
    if let Some((_, yes)) = chat.yes_no {
        battle::draw_user_window(
            fb,
            YESNO_RECT.0,
            YESNO_RECT.1,
            YESNO_RECT.2 - 15,
            YESNO_RECT.3 - 15,
        );
        for (i, label) in ["YES", "NO"].iter().enumerate() {
            battle::draw_text_shadow_ls(
                fb,
                YESNO_RECT.0 + 12,
                YESNO_RECT.1 + 2 + i as i32 * 16,
                label,
                ink,
                shadow,
                0,
            );
        }
        let row = YESNO_RECT.1 + 2 + if yes { 0 } else { 16 };
        battle::draw_text_shadow_ls(fb, YESNO_RECT.0 + 1, row, "▶", ink, shadow, 0);
    }
}

/// The two-column rows both menus print, with the red box on the cursor.
fn draw_rows(
    fb: &mut FrameBuffer,
    items: &[&str],
    col: i32,
    row: i32,
    above: usize,
    col_pitch: i32,
    ink: Rgba,
    shadow: Rgba,
) {
    for i in 0..MENU_ROWS {
        for c in 0..2 {
            let index = (above + i) * 2 + c;
            let Some(text) = items.get(index) else {
                continue;
            };
            let x = 8 + c as i32 * col_pitch + if col_pitch == 104 { 24 } else { 10 };
            let y = 90 + i as i32 * 16;
            if c as i32 == col && i as i32 == row {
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

fn alpha_cursor_geometry(col: i32, row: i32) -> (i32, i32, u8) {
    if col == -1 {
        return (216, row * 16 + 112, 1);
    }
    let key = ec::alphabet_keyboard();
    if col == 6 && row == 0 {
        (key.others_cursor_x, key.cursor_y_base, 2)
    } else {
        (
            key.normal_cursor_x_base + key.cursor_column_offsets[col as usize],
            key.cursor_y_base + row * key.row_height,
            3,
        )
    }
}

fn draw_alphabet_keyboard(fb: &mut FrameBuffer) {
    static TEXT: std::sync::OnceLock<firered_data::TextWindow> = std::sync::OnceLock::new();
    let text = TEXT.get_or_init(|| {
        let mut text = firered_data::TextWindow::new(224, 256, 1);
        for (row, bytes) in ec::alphabet_keyboard().encoded_rows.iter().enumerate() {
            // EC_AddTextPrinterParameterized adds2 for Copy1. InitBg2Scroll
            // scrolls the window by8 pixels; BG2 is at screen x8.
            crate::mail_read_render::print(&mut text, bytes, 10, (98 + row * 16) as u8, [1, 2, 3])
                .expect("native keyboard text");
        }
        text
    });
    for y in 88..152 {
        for x in 16..184 {
            let color = text.at((x - 8) as usize, (y + 8) as usize) as usize;
            put(fb, x, y, rgb(ec::TEXT_PAL[color]));
        }
    }
}
fn draw_list_frame(fb: &mut FrameBuffer, left: i32, top: i32, width: i32, height: i32) {
    for y in 0..height {
        for x in 0..width {
            let tile = match (y, x) {
                (0, 0) => 1,
                (0, x) if x == width - 1 => 3,
                (0, _) => 2,
                (y, 0) if y == height - 1 => 9,
                (y, x) if y == height - 1 && x == width - 1 => 11,
                (y, _) if y == height - 1 => 10,
                (_, 0) => 5,
                (_, x) if x == width - 1 => 7,
                _ => 0,
            };
            blit_cell(
                fb,
                ec::frame(),
                ec::FRAME_W,
                tile,
                ((left + x) * 8, (top + y) * 8),
            );
        }
    }
}
fn draw_rectangle_cursor(fb: &mut FrameBuffer, x: i32, y: i32, animation: u8) {
    // Native OAM center64x32, x2=-32/+32; right sprite hFlip=true.
    let sheet = ec::cursor_rectangle();
    for right in [false, true] {
        for gy in 0..32 {
            for gx in 0..64 {
                let sx = if right { 63 - gx } else { gx };
                let at = (((usize::from(animation) * 32 + gy) * 64 + sx) * 4) as usize;
                if sheet[at + 3] != 0 {
                    put(
                        fb,
                        x - if right { 0 } else { 64 } + gx as i32,
                        y - 16 + gy as i32,
                        Rgba::rgb(sheet[at], sheet[at + 1], sheet[at + 2]),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    include!("../../../../assets/recreation-mailbox/tests/easy-chat-alpha-owner.rs");
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn frame() -> FrameBuffer {
        FrameBuffer::new(RenderConfig::new(240, 160), Rgba::rgb(0, 0, 0))
    }

    fn at(fb: &FrameBuffer, x: i32, y: i32) -> [u8; 3] {
        let i = (y as usize * 240 + x as usize) * 4;
        [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
    }

    /// Exercise actual init/services and each command's final busy callback.
    fn settle(chat: &mut EasyChat) {
        for _ in 0..1024 {
            if chat.ready_for_input() || chat.returned() {
                return;
            }
            chat.update(&InputState::new());
        }
        panic!("native Easy Chat service bound: {}", chat.debug_snapshot());
    }
    fn press(chat: &mut EasyChat, b: GbButton) {
        settle(chat);
        chat.update(&press_state(b));
        if !chat.mode_command.as_ref().is_some_and(|c| c.state != 4) {
            settle(chat);
            chat.vblank();
        }
    }
    fn idle(chat: &mut EasyChat) {
        chat.update(&InputState::new());
    }

    /// Native21 POKEMON is the Kanto/Johto list filtered by seen flags; both
    /// ABRA and CHARMANDER are selectable. Native0 is the Hoenn list.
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
        assert_eq!(
            full.groups.len(),
            20,
            "no POKéMON group without a dex entry"
        );
        assert_eq!(
            ec::WordDb::shared().groups()[*full.groups.last().unwrap()].id,
            "POKEMON_2"
        );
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
        assert_eq!(
            (chat.main_row, chat.main_col),
            (4, 0),
            "the tenth slot is skipped"
        );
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
        // resets its cursor to the first native21 group; its seen words
        // retain the original list order.
        press(&mut chat, GbButton::Down);
        press(&mut chat, GbButton::A);
        press(&mut chat, GbButton::A);
        assert_eq!(
            chat.words,
            vec!["ABRA".to_string(), "CHARMANDER".to_string()],
            "native21 lists seen Kanto/Johto species"
        );
        press(&mut chat, GbButton::A);
        assert_eq!(
            chat.field_text(2),
            Some("ABRA"),
            "the word lands where the cursor is"
        );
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
        assert_eq!(chat.yes_no, Some((Dialog::DeleteAll, false)));
        press(&mut chat, GbButton::Up);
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
        let mut original = [native::UNDEFINED; 9];
        original[0] = 533;
        let mut chat = new_chat().with_native_words(&original);
        // Nonempty unchanged confirmation copies words but reports false.
        press(&mut chat, GbButton::Start);
        assert_eq!(chat.message(), Message::Confirm);
        assert_eq!(
            chat.message().lines(),
            ["The MAIL message", "is as shown. Okay?"]
        );
        press(&mut chat, GbButton::A);
        assert!(
            chat.returned() && !chat.wrote,
            "unchanged commit returns after real fade"
        );
        // A picked word changes it.
        let mut chat = new_chat();
        press(&mut chat, GbButton::A);
        press(&mut chat, GbButton::A); // the first group
        let word = chat.words[0].clone();
        press(&mut chat, GbButton::A); // place it
        assert_eq!(chat.field_text(0), Some(word.as_str()));
        press(&mut chat, GbButton::Start);
        press(&mut chat, GbButton::A);
        assert!(
            chat.returned() && chat.wrote,
            "a changed message is written after real fade"
        );
        assert_eq!(chat.committed()[0], word);
        // NO backs out of the question and START again still works.
        let mut chat = new_chat().with_native_words(&original);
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
        assert_eq!(chat.yes_no, Some((Dialog::Cancel, false)));
        press(&mut chat, GbButton::Up);
        press(&mut chat, GbButton::A);
        assert!(chat.returned() && !chat.wrote);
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
        press(&mut chat, GbButton::A); // the group list
        press(&mut chat, GbButton::A); // its first group (POKéMON)
        assert_eq!(chat.stage, Stage::Word);
        press(&mut chat, GbButton::A); // place its first word ("ABRA")
        let mut fb = frame();
        draw(&mut fb, &chat);
        // The field window (24, 0) 192x80 is palette 11's white; the chrome
        // outside it is the pale grid (`window.png`'s own colours).
        assert_eq!(at(&fb, 190, 40), [255, 255, 255], "the field box beyond the word slots");
        assert_ne!(at(&fb, 120, 100), [255, 255, 255], "the chrome below it");
        // The frame's ring: the left edge tile at x = (left - 1) * 8 = 16 is
        // the orange frame art, the middle tile (index 0) is transparent.
        let ring = at(&fb, 17, 4);
        assert!(
            ring[0] > 200 && ring[1] > 90 && ring[1] < 200,
            "the orange frame: {ring:?}"
        );
        assert_eq!(
            at(&fb, 100, 4),
            [255, 255, 255],
            "the frame's middle is clear"
        );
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
                p == [99, 99, 99]
            })
            .count();
        assert!(ink_rows > 60, "the group names print ({ink_rows} ink px)");
        let _ = idle(&mut chat);
    }
    fn pick_native_through_physical_menus(chat: &mut EasyChat, id: u16) {
        press(chat, GbButton::A);
        assert_eq!(chat.stage, Stage::Group);
        let position = chat
            .groups
            .iter()
            .position(|&group| group == usize::from(id >> 9))
            .expect("group unlocked for test");
        for _ in 0..position / 2 {
            press(chat, GbButton::Down);
        }
        if position % 2 != 0 {
            press(chat, GbButton::Right);
        }
        press(chat, GbButton::A);
        assert_eq!(chat.stage, Stage::Word);
        let position = chat
            .word_ids
            .iter()
            .position(|&word| word == id)
            .expect("word unlocked for test");
        for _ in 0..position / 2 {
            press(chat, GbButton::Down);
        }
        if position % 2 != 0 {
            press(chat, GbButton::Right);
        }
        assert_eq!(chat.selected_native_word(), Some(id));
        press(chat, GbButton::A);
        assert_eq!(chat.stage, Stage::Field);
    }

    #[test]
    fn native_word_identity_keeps_invalid_disabled_duplicate_none_and_undefined_ids() {
        // IDs from the original Easy Chat constants/reference.525 is a
        // disabled TRAINER entry;0x040e/0x245e spell the same PSYCHIC.
        let original = [
            native::UNDEFINED,
            native::NONE,
            0xfffe,
            0x040e,
            0x245e,
            525,
            0,
            1,
            0xffff,
        ];
        let mut chat = EasyChat::new(&[], false, false).with_native_words(&original);
        assert_eq!(chat.committed_native_words(), original);
        assert_eq!(chat.field_text(0), None);
        assert_eq!(chat.field_text(1), Some("NONE"));
        assert_eq!(chat.field_text(2), Some("???"));
        assert_eq!(chat.field_text(3), chat.field_text(4));
        assert!(chat.field_text(5).is_some());
        assert!(!chat.has_unresolved_legacy_words());
        press(&mut chat, GbButton::Start);
        press(&mut chat, GbButton::A);
        assert!(chat.returned());
        assert!(!chat.wrote);
        assert_eq!(chat.committed_native_words(), original);
    }

    #[test]
    fn native_duplicate_spelling_is_selected_with_its_group_identity_and_nine_positions() {
        let mut chat = EasyChat::new(&[], true, false);
        pick_native_through_physical_menus(&mut chat, 0x040e);
        press(&mut chat, GbButton::Right);
        pick_native_through_physical_menus(&mut chat, 0x245e);
        assert_eq!(chat.field_text(0), Some("PSYCHIC"));
        assert_eq!(chat.field_text(1), Some("PSYCHIC"));
        let words = chat.edited_native_words();
        assert_eq!(&words[..2], &[0x040e, 0x245e]);
        assert_eq!(&words[2..], &[native::UNDEFINED; 7]);
        // Move physically to the ninth field. Choosing literal NONE keeps
        // all preceding empty positions; it is not treated as FFFF.
        for _ in 0..4 {
            press(&mut chat, GbButton::Down);
        }
        assert_eq!(chat.field_index(), 8);
        pick_native_through_physical_menus(&mut chat, native::NONE);
        assert_eq!(
            chat.edited_native_words(),
            [
                0x040e,
                0x245e,
                native::UNDEFINED,
                native::UNDEFINED,
                native::UNDEFINED,
                native::UNDEFINED,
                native::UNDEFINED,
                native::UNDEFINED,
                native::NONE
            ]
        );
    }

    #[test]
    fn legacy_spelling_remains_explicitly_unresolved_until_player_replaces_that_slot() {
        let legacy: Vec<String> = [
            "PSYCHIC",
            "",
            "exact unknown Ω",
            "THANKS",
            "",
            "NONE",
            "",
            "",
            "",
            "overflow",
            "",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        let mut chat = EasyChat::new(&[], true, false).with_words(&legacy);
        assert!(chat.has_unresolved_legacy_words());
        assert_eq!(chat.committed(), legacy);
        assert_eq!(chat.committed_native_words(), [native::UNDEFINED; 9]);
        assert_eq!(
            chat.unresolved_legacy_words(),
            vec![
                (0, "PSYCHIC"),
                (2, "exact unknown Ω"),
                (3, "THANKS"),
                (5, "NONE"),
                (9, "overflow"),
                (10, "")
            ]
        );
        pick_native_through_physical_menus(&mut chat, 0x040e);
        assert_eq!(chat.edited_native_words()[0], 0x040e);
        assert!(!chat
            .unresolved_legacy_words()
            .iter()
            .any(|&(slot, _)| slot == 0));
        assert!(chat.has_unresolved_legacy_words());
        assert_eq!(chat.committed(), legacy); // Same spelling now has explicit identity only in slot0.
        assert!(chat.message_changed());
    }

    #[test]
    fn writer_native_groups_and_lists_replay_original_c44_display_and8_population_rows() {
        let db = ec::WordDb::shared();
        let all_seen: Vec<String> = db
            .groups()
            .iter()
            .flat_map(|group| group.species_keys.iter().flatten().cloned())
            .collect();
        let expected = include_str!(
            "../../../../assets/recreation-mailbox/oracle/easy-chat-original-001/run-1.jsonl"
        );
        let mut counts = [0, 0];
        for line in expected.lines() {
            let row: serde_json::Value = serde_json::from_str(line).unwrap();
            match row["group"].as_str().unwrap() {
                "display" => {
                    let group = row["native_group"].as_u64().unwrap() as usize;
                    let seen = row["seen_leaf"].as_u64().unwrap() != 0;
                    let chat = EasyChat::new(if seen { &all_seen } else { &[] }, false, false);
                    let ids: Vec<u16> = serde_json::from_value(row["ids"].clone()).unwrap();
                    assert_eq!(
                        chat.group_words(group),
                        ids,
                        "native group{group} seen{seen}"
                    );
                    counts[0] += 1;
                }
                "population" => {
                    let flag = |name: &str| row[name].as_u64().unwrap() != 0;
                    let chat = EasyChat::new(
                        if flag("seen_leaf") { &all_seen } else { &[] },
                        flag("game_clear_leaf"),
                        flag("national_leaf"),
                    );
                    let groups: Vec<usize> = serde_json::from_value(row["ids"].clone()).unwrap();
                    assert_eq!(chat.groups, groups);
                    counts[1] += 1;
                }
                _ => {}
            }
        }
        assert_eq!(counts, [44, 8]);
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/easy_chat_owner_original.rs"]
mod owner_original_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/easy_chat_runtime.rs"]
mod runtime_tests;
