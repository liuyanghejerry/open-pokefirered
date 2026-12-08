//! Opening sequence input, text and task progression.
use super::*;

impl IntroScene {
    /// Whether the screen the printer is on is the gender question: the page
    /// whose message is `gOakSpeech_Text_AskPlayerGender`. (`Task_OakSpeech_
    /// ShowGenderOptions` puts the BOY/GIRL window up as soon as that message
    /// is printed and hands the answer to `gSaveBlock2Ptr->playerGender`.)
    pub(in crate::game) fn gender_page(&self) -> bool {
        self.page == Self::gender_page_index()
    }

    /// Which screen the gender question is: the sixth message of the Oak
    /// speech (`gOakSpeech_Text_AskPlayerGender` — Welcome, ThisWorld,
    /// IsInhabited, IStudy, TellMeALittle, then the question), i.e. the third
    /// of the guide's and the Pikachu intro's screens on top.
    pub(in crate::game) fn gender_page_index() -> usize {
        Self::oak_speech_start() + 5
    }

    /// The gender question's own window (`sIntro_WindowTemplates
    /// [WIN_INTRO_BOYGIRL]` = (18, 9) 9x4, src/oak_speech.c:298) and its two
    /// options at pen (8, 1) and (8, 17) (`Task_OakSpeech_ShowGenderOptions`,
    /// :1071-1080) with the standard menu cursor on the current row.
    pub(in crate::game) fn begin_player_naming(&mut self, player_name: &mut String, rng: &mut EncounterRng) {
        // FireRed GetDefaultName: a single Random() % 19 draw is written to
        // SaveBlock2 before every PLAYER naming screen, including retries.
        *player_name = firered_data::startup::default_player_name(self.player_female, rng).into();
        self.name_entry = Some(NameEntry::new_player(self.player_female));
    }

    pub(in crate::game) fn draw_name_menu(&self, fb: &mut FrameBuffer, labels: &[&str], row: usize, width: i32, height: i32, cursor_y: i32) {
        // WIN_INTRO_YESNO / WIN_INTRO_NAMES: both start at tile (2, 2).
        crate::battle::draw_user_window(fb, 16, 16, width, height);
        for y in 0..height { for x in 0..width {
            fb.set_pixel((16 + x) as u32, (16 + y) as u32, Rgba::rgb(255, 255, 255));
        }}
        // YES/NO is one string: CHAR_NEWLINE uses FONT_NORMAL height 14.
        // Name choices use explicit 16px rows in PrintNameChoiceOptions.
        let row_height = if labels.len() == 2 { 14 } else { 16 };
        for (i, label) in labels.iter().enumerate() {
            crate::battle::draw_text_shadow_ls(fb, 24, 16 + cursor_y + i as i32 * row_height, label, text_window_ink(), text_window_shadow(), 0);
        }
        crate::battle::draw_text_shadow_ls(fb, 16, 16 + cursor_y + row as i32 * row_height, "▶", text_window_ink(), text_window_shadow(), 0);
    }

    pub(in crate::game) fn draw_gender_window(&self, fb: &mut FrameBuffer) {
        let (win_x, win_y) = (18i32 * 8, 9i32 * 8);
        // `DrawStdFrameWithCustomTileAndPalette(win, TRUE, …)` draws the
        // standard menu frame around it; `FillWindowPixelBuffer(win,
        // PIXEL_FILL(1))` fills it with palette 1 (white).
        crate::battle::draw_user_window(fb, win_x, win_y, 72, 32);
        for y in 0..32i32 {
            for x in 0..72i32 {
                fb.set_pixel((win_x + x) as u32, (win_y + y) as u32, Rgba::rgb(255, 255, 255));
            }
        }
        // `sOakSpeechResources->textColor = {1, 2, 3}`: white over palette 2
        // (dark grey) with a light-grey shadow.
        let ink = text_window_ink();
        let shadow = text_window_shadow();
        crate::battle::draw_text_shadow_ls(fb, win_x + 8, win_y + 1, "BOY", ink, shadow, 0);
        crate::battle::draw_text_shadow_ls(fb, win_x + 8, win_y + 17, "GIRL", ink, shadow, 0);
        // `Menu_InitCursor(win, FONT_NORMAL, 0, 1, maxLetterHeight + 2, 2, 0)`
        // (:1081) with `Menu_RedrawCursor` (:296-304): `FillWindowPixelRect`
        // then `AddTextPrinterParameterized(win, fontId, gText_SelectorArrow2,
        // left, optionHeight * pos + top, 0, 0)` — the cursor is the font's own
        // ▶ *glyph*, printed at the window's (0, 1) on 16-px rows in
        // `TextPrinter`'s default colours (`gFonts[FONT_NORMAL]`'s fg/shadow,
        // src/text_printer.c:62-64 — the same two greys the labels wear).
        let row = if self.player_female { 1 } else { 0 };
        // The glyph's 16x16 cell carries its body at (1, 2) and its shadow
        // along the same diagonal, so the pen lands the 1-2-3-4-5-4-3-2-1
        // triangle one pixel right of the window's edge and two rows down
        // (measured off the ROM's gender frame, M614) — with the five shadow
        // pixels that frame's body was missing on its upper-right edge.
        crate::battle::draw_text_shadow_ls(fb, win_x, win_y + 1 + row * 16, "▶", ink, shadow, 0);
    }

    pub(in crate::game) fn new() -> Self {
        Self {
            page: 0,
            revealed: 0,
            type_acc: 0,
            break_wait: 0,
            name_entry: None,
            naming_transition: None,
            timer_event: None,
            player_rival_transition: None,
            rival_player_transition: None,
            name_confirm_wait: 25,
            name_confirm_finish: None,
            name_confirm_open: false,
            printer_sped_up: false,
            sendoff_eos: None,
            sendoff_wait: 30,
            finale: None,
            gender_transition: None,
            player_intro_transition: None,
            gender_menu_open: false,
            gender_eos: None,
            name_confirm_cursor: 0,
            rival_choices: None,
            rival_repeat_question: false,
            rival_shift: 0,
            arrow_frames: 0,
            arrow_delay: 0,
            sub: 0,
            player_female: false,
            guide_flip: None,
            guide_frames: 0,
            cursor_frames: 0,
            guide_entry: 0,
            guide_entry_shown: 0,
            guide_entry_acc: 0,
            pika_frames: 0,
            pika_fade: 0,
            pika_fade_acc: 0,
            flip: None,
            pika_body: SpriteAnim::new(),
            pika_ears: SpriteAnim::new(),
            pika_eyes: SpriteAnim::new(),
            pika_fade_prev: 0,
            guide_entry_prev: 0,
            exit: None,
            guide_exit: None,
            oak_box: true,
            turn_pending: false,
            turn_wait: 0,
            nidoran: None,
            printer_finish: None,
            nidoran_stopped: None,
            nidoran_gate: None,
            cached_dialogue: std::cell::RefCell::new(None),
        }
    }

    pub(in crate::game) fn intro_parked_pages(
        pages: &[Page],
        revealed: usize,
        sub: usize,
        sub_len: usize,
    ) -> bool {
        if revealed < sub_len {
            return false;
        }
        pages.get(sub + 1).is_some()
            || pages.get(sub).map(|p| p.ends_with_prompt).unwrap_or(false)
            || (sub > 0 && pages.get(sub).map(|p| p.char_len()).unwrap_or(0) == 0)
    }

    /// Whether the intro's printer is parked at a `\p` with more text to come
    /// — the waiting cursor is up (`TextPrinterWaitWithDownArrow`), and the
    /// phase clock runs from that park (`TextPrinterInitDownArrowCounters`).
    /// The sub-pages are the dialogue's own `\p` splits; the park is exactly
    /// at a boundary short of the last one.
    pub(in crate::game) fn intro_parked(text: &str, revealed: usize, sub: usize, sub_len: usize) -> bool {
        let pages = Dialogue::new(text).pages;
        Self::intro_parked_pages(&pages, revealed, sub, sub_len)
    }

    #[inline]
    pub(in crate::game) fn page_text_static(idx: usize) -> Option<&'static str> {
        INTRO_PAGES.iter().copied().filter(|t| !t.is_empty()).nth(idx)
    }

    pub(in crate::game) fn format_current_text(&self, player_name: &str, rival_name: &str) -> String {
        let n = Self::page_texts_len();
        if self.page < n {
            return Self::page_text_static(self.page).unwrap_or("").to_string();
        }
        match self.page {
            p if p == n => "Right…\\nSo your name is {P}.$".replace("{P}", player_name),
            p if p == n + 1 && self.rival_repeat_question => {
                "Your rival's name, what was it now?$".into()
            }
            p if p == n + 1 => {
                "This is my grandson.\\pHe's been your rival since you both\\nwere babies.\\p…Erm, what was his name now?$"
                    .into()
            }
            p if p == n + 2 => format!("…Er, was it {rival_name}?$"),
            p if p == n + 3 => format!("That's right! I remember now!\\nHis name is {rival_name}!\\p$"),
            _ => format!(
                "{player_name}!\\pYour very own POKéMON legend is\\nabout to unfold!\\pA world of dreams and adventures\\nwith POKéMON awaits! Let's go!$"
            ),
        }
    }

    pub(in crate::game) fn with_current_dialogue<R>(
        &self,
        player_name: &str,
        rival_name: &str,
        f: impl FnOnce(&str, &[Page]) -> R,
    ) -> R {
        let mut guard = self.cached_dialogue.borrow_mut();
        let hit = guard.as_ref().is_some_and(|(p, pn, rn, rep, _, _)| {
            *p == self.page
                && pn == player_name
                && rn == rival_name
                && *rep == self.rival_repeat_question
        });
        if !hit {
            let text = self.format_current_text(player_name, rival_name);
            let pages = Dialogue::new(&text).pages;
            *guard = Some((
                self.page,
                player_name.to_string(),
                rival_name.to_string(),
                self.rival_repeat_question,
                text,
                pages,
            ));
        }
        let (_, _, _, _, text, pages) = guard.as_ref().unwrap();
        f(text.as_str(), pages.as_slice())
    }

    /// The screens in play order: the guide's 3, the Pikachu intro's 3, then the
    /// Oak speech's own pages.
    pub(in crate::game) fn page_texts() -> Vec<String> {
        INTRO_PAGES.iter().filter(|t| !t.is_empty()).map(|t| t.to_string()).collect()
    }

    #[inline]
    pub(in crate::game) fn page_texts_len() -> usize {
        INTRO_PAGES.iter().filter(|t| !t.is_empty()).count()
    }

    /// The page the Oak speech begins on: the controls guide's own screens
    /// (`\f`-split) plus the Pikachu intro's three. Those pages print on the
    /// *standard* text box — `WIN_INTRO_TEXTBOX` is window 0, the field's own
    /// 26x4 window (`InitStandardTextBoxWindows`, src/oak_speech.c:754; the
    /// 28x15 template of the same name belongs to the Pikachu intro, :960) —
    /// so the port draws them with the field's box and pen. The guide and the
    /// Pikachu pages have windows of their own ((0,7)/(6,3)/(6,15)… and
    /// (1,4) 28x15) and stay on the placeholder until their art lands.
    pub(in crate::game) fn oak_speech_start() -> usize {
        GUIDE_PAGES + 3
    }

    /// Total *characters* on the current page (newline escapes excluded from
    /// the reveal count the same way `Dialogue` does). Characters, not bytes:
    /// the printer reveals one glyph a frame, and these pages carry `é`/`…`
    /// (a byte count runs the reveal past the text's end, which then hides the
    /// parked page's waiting cursor — docs/regression-m599).
    pub(in crate::game) fn page_len(text: &str) -> usize {
        GameText::new(text)
            .pages()
            .iter()
            .flatten()
            .map(|l| l.chars().count())
            .sum()
    }

    /// The reveal a *fresh* printer starts on: the first glyph is printed on
    /// the frame the printer is created. `AddTextPrinter` starts its
    /// `delayCounter` at 0 (src/text_printer.c:68-78) and `RenderText` prints
    /// as soon as the counter reads 0 (src/text.c:639-656), so the printer's
    /// first run — which `CB2_NewGameScene` makes the same frame as the tasks
    /// that created it (`RunTasks(); RunTextPrinters();`, src/oak_speech.c:
    /// 677-683) — puts a glyph on that frame. `OakSpeechPrintMessage` draws the
    /// box, creates the printer and copies the window in that one frame too
    /// (src/oak_speech.c:1124-1136), so the box and the message's first glyph
    /// reach the screen *together* — measured frame by frame on the Oak
    /// speech's first message in docs/regression-m900. The port used to start
    /// at 0 and wait a whole `per` (the same bug M895 fixed on the field box,
    /// which spends a frame on the box's own draw and so lands its first glyph
    /// one frame later).
    ///
    /// A `\p` park that resumes is *not* a fresh print: there the counter is
    /// already armed (see the press branch in [`Self::update`]).
    pub(in crate::game) fn fresh_print_reveal() -> usize {
        1
    }

    /// One frame of the intro's printer — the shared `RenderText` beat the
    /// field box and the battle box already use ([`text_speed_per_char`] /
    /// [`line_break_frames`]): a glyph every `per` frames, and `per - 1` extra
    /// at a `\n`. `pages` is the current message's `\p` split; the reveal runs
    /// inside the sub-page `self.sub` picks.
    ///
    /// The intro's own printer is `Task_OakSpeech_*` → `OakSpeechPrintMessage`
    /// → `AddTextPrinterParameterized2(…, sOakSpeechResources->textSpeed, …)`,
    /// and that text speed is `GetTextSpeedSetting()` read once when the speech
    /// is set up (src/oak_speech.c:761) — i.e. the same OPTIONS setting the
    /// field box's `Dialogue` reads, so the same yardstick: the port's
    /// `Game::text_speed` via [`text_speed_per_char`]. The controls guide and
    /// the Pikachu pages pass `speed = 0` and print whole (`instant` at their
    /// call sites), so this beat only runs on the Oak speech's pages.
    pub(in crate::game) fn tick_printer(&mut self, pages: &[Page], per: u32) {
        let sub = self.sub.min(pages.len().saturating_sub(1));
        let Some(page) = pages.get(sub) else { return };
        if self.revealed >= page.char_len() {
            return;
        }
        // The `\n` the printer is standing on owns these frames — no glyph
        // moves on them (M898's beat, measured on the field box in M899 and on
        // this very page in M900).
        if self.break_wait > 0 {
            self.break_wait -= 1;
            return;
        }
        self.type_acc += 1;
        if self.type_acc >= per.max(1) {
            self.type_acc = 0;
            self.revealed += 1;
            self.break_wait +=
                page.newline_breaks_after(self.revealed) * line_break_frames(per);
        }
    }

    /// Advance one frame: typewriter, A to page/finish, nesting the naming
    /// screens between the speech's player-name and rival-name prompts.
    /// Returns the finished player/rival names when the scene completes.
    pub(in crate::game) fn update(
        &mut self,
        input: &InputState,
        text_speed: u8,
        sfx: &mut crate::sfx::SfxBus,
        player_name: &mut String,
        rival_name: &mut String,
        rng: &mut EncounterRng,
    ) -> Option<(String, String, bool)> {
        // `sOakSpeechResources->textSpeed` (src/oak_speech.c:761): the Oak
        // speech's pages print at the OPTIONS TEXT SPEED, and the guide's and
        // the Pikachu section's at `speed = 0`.
        let held_ab = input.is_held(GbButton::A) || input.is_held(GbButton::B);
        let per = if held_ab && self.printer_sped_up { 1 } else { text_speed_per_char(text_speed) };
        if let Some(transition) = self.naming_transition.take() {
            self.naming_transition = match transition {
                IntroNamingTransition::ReturnPending { left } => {
                    let entry = self.name_entry.as_mut().expect("return owns keyboard");
                    if left == 1 { entry.try_start_button_flash(BUTTON_COUNT, false, true); }
                    entry.tick_locked();
                    if left > 0 { Some(IntroNamingTransition::ReturnPending { left: left - 1 }) }
                    else { Some(IntroNamingTransition::ReturnOut { fade: NameEntry::begin_palette_fade(0, 16) }) }
                }
                IntroNamingTransition::ReturnOut { mut fade } => {
                    self.name_entry.as_mut().expect("return fade owns keyboard").tick_locked();
                    if fade.active() {
                        fade.tick(); Some(IntroNamingTransition::ReturnOut { fade })
                    } else {
                        if self.name_entry.as_ref().is_some_and(|e| !e.is_rival()) {
                            self.timer_event=Some(IntroTimerEvent::EndPlayerNaming);
                        }
                        self.name_entry = None;
                        Some(IntroNamingTransition::ReturnLoad { left: 8 })
                    }
                }
                IntroNamingTransition::ReturnLoad { left } if left > 0 =>
                    Some(IntroNamingTransition::ReturnLoad { left: left - 1 }),
                IntroNamingTransition::ReturnLoad { .. } =>
                    Some(IntroNamingTransition::ReturnIn { fade: NameEntry::begin_palette_fade(16, 0) }),
                IntroNamingTransition::ReturnIn { mut fade } => {
                    if fade.active() { fade.tick(); Some(IntroNamingTransition::ReturnIn { fade }) }
                    else {
                        // ConfirmName prints only after the palette finishing tail.
                        self.oak_box = true;
                        self.revealed = Self::fresh_print_reveal();
                        self.type_acc = 0; self.break_wait = 0;
                        None
                    }
                }
                IntroNamingTransition::Pending { rival, left } if left > 0 =>
                    Some(IntroNamingTransition::Pending { rival, left: left - 1 }),
                IntroNamingTransition::Pending { rival, .. } => Some(IntroNamingTransition::Out {
                    rival, fade: NameEntry::begin_palette_fade(0, 16),
                }),
                IntroNamingTransition::Out { rival, mut fade } => {
                    if fade.active() {
                        fade.tick();
                        Some(IntroNamingTransition::Out { rival, fade })
                    } else {
                        // DoNamingScreen draws its default only after fade.active
                        // clears, before installing CB2_LoadNamingScreen.
                        if rival {
                            *rival_name = "GREEN".into();
                            self.name_entry = Some(NameEntry::new(true));
                            self.rival_choices = None;
                        } else {
                            self.begin_player_naming(player_name, rng);
                            self.timer_event=Some(IntroTimerEvent::StartPlayerNaming);
                        }
                        Some(IntroNamingTransition::Load { left: if rival { 17 } else { 16 } })
                    }
                }
                IntroNamingTransition::Load { left } if left > 0 =>
                    Some(IntroNamingTransition::Load { left: left - 1 }),
                IntroNamingTransition::Load { .. } => {
                    let entry = self.name_entry.as_mut().expect("loader created naming entry");
                    entry.tick_locked();
                    entry.cursor_color = 0; entry.cursor_color_incr = 2; entry.cursor_color_delay = 1;
                    Some(IntroNamingTransition::In { fade: NameEntry::begin_palette_fade(16, 0) })
                }
                IntroNamingTransition::In { mut fade } => {
                    let entry = self.name_entry.as_mut().expect("fade owns naming entry");
                    entry.tick_locked();
                    if fade.active() {
                        entry.cursor_color = 0; entry.cursor_color_incr = 2; entry.cursor_color_delay = 1;
                        fade.tick();
                        Some(IntroNamingTransition::In { fade })
                    } else { None }
                }
            };
            return None;
        }
        if let Some(finale) = self.finale.as_mut() {
            if finale.tick(sfx) {
                return Some((player_name.clone(), rival_name.clone(), self.player_female));
            }
            return None;
        }
        if let Some(frame) = self.rival_player_transition.as_mut() {
            *frame += 1;
            self.oak_box = false;
            if *frame >= 114 {
                self.rival_player_transition = None;
                self.rival_shift = 0;
                self.print_oak_message(Self::page_texts_len() + 4);
            }
            return None;
        }
        if let Some(frame) = self.player_rival_transition.as_mut() {
            *frame += 1;
            self.name_confirm_open = false;
            self.oak_box = false;
            if *frame >= 116 {
                self.player_rival_transition = None;
                self.print_oak_message(Self::page_texts_len() + 1);
            }
            return None;
        }
        if let Some(frame) = self.player_intro_transition.as_mut() {
            *frame += 1;
            // ClearGenderWindows, LoadPlayerPic, eight alpha steps at
            // delay+1=3, fade completion, then the parent's 32 callbacks.
            if *frame >= 60 {
                self.player_intro_transition = None;
                self.gender_menu_open = false;
                self.print_oak_message(Self::gender_page_index() + 1);
            }
            return None;
        }
        if let Some(frame) = self.gender_transition.as_mut() {
            *frame += 1;
            // 16 alpha steps at delay+1=3 callbacks, completion callback,
            // then the parent's 48-callback wait before printing the question.
            if *frame >= 97 {
                self.gender_transition = None;
                self.print_oak_message(Self::gender_page_index());
            }
            return None;
        }
        // 精灵那一半的调色板拿的是**上一帧**背景的系数（`objPaletteToggle`，
        // 见字段注释）：这两位在改动之前先留一份底。
        self.pika_fade_prev = self.pika_fade;
        self.guide_entry_prev = self.guide_entry_shown;
        // 入场淡入（`Task_NewGameScene` case 10 的 `BeginNormalPaletteFade(…,
        // 0, 16, 0, RGB_BLACK)`，src/oak_speech.c:783）：系数每两帧降 2，
        // 16 = 整屏黑。屏幕上看到的是慢一帧的那一份（ROM 的调色板写在下一帧的
        // VBlank 才搬进 PAL RAM）。
        self.guide_entry_shown = self.guide_entry;
        if self.guide_entry > 0 {
            self.guide_entry_acc += 1;
            if self.guide_entry_acc >= 2 {
                self.guide_entry_acc = 0;
                self.guide_entry = self.guide_entry.saturating_sub(2);
            }
        }
        let n = Self::page_texts_len();
        let pika_first = Self::oak_speech_start() - 3;
        // A guide page turn owns the clock until the screen is back: the ROM's
        // `Task_ControlsGuide_HandleInput` only looks at the keys once
        // `gPaletteFade.active` is down, and both the blend out and the blend
        // back in run through `ChangePage`/`LoadPage` — so no input is seen for
        // the whole chain (docs/regression-m903).
        let mut cursor_ticked = false;
        if let Some(mut f) = self.guide_flip {
            self.guide_frames += 1;
            let mine = f.tick();
            // 光标自己的钟（[`Self::cursor_frames`]）：翻页的 `[BAR, LOAD]` 那
            // 9 帧真机主循环停着（`Task_ControlsGuide_LoadPage` 那一趟跑了 9 帧，
            // 量法见 `docs/regression-m904/probes/cursor_clock.py`），它的
            // `sDelay` 一步没走 —— 这一格里它也不走。两处是同一笔：那条淡回也
            // 是这 9 帧过完才起步的（[`GuideFlip::LOAD`] 就是它的起点）。
            if f.frame < GuideFlip::BAR || f.frame > GuideFlip::LOAD {
                self.cursor_frames += 1;
            }
            cursor_ticked = true;
            if f.frame >= GuideFlip::LOAD && self.page != f.to_page {
                // `Task_ControlsGuide_LoadPage` 那一帧：新的一页整页上屏
                // （`speed = 0`；那一帧屏幕整个还在底色里，看不见），底下那条
                // 淡回也在这里起。
                self.page = f.to_page;
            }
            if mine {
                self.guide_flip = Some(f);
                return None;
            }
            // 交棒那一帧：链已经走完（输入下一帧就看得到按键），页面留在新的一页上。
            self.guide_flip = None;
        }
        // The guide's cursor blinks on its own clock, from the page-1 load.
        if self.page < GUIDE_PAGES {
            self.guide_frames += 1;
            if !cursor_ticked {
                self.cursor_frames += 1;
            }
        }
        // The entry fade steps 2 every 4 frames until it reaches black-free,
        // no matter what else the scene is doing. （「操作说明 → 皮卡丘第 1 页」
        // 那条链跑的时候，这一遍对画面没有影响：链在淡到黑那一段每一帧都把
        // `pika_fade` 写成它自己那份（在后面，覆盖这一遍），黑屏那一段写 16，
        // 载入之后 `pika_fade` 是 0 —— 判别性探针 H 组量到它改不改都 0 px。）
        if self.pika_fade > 0 {
            self.pika_fade_acc += 1;
            if self.pika_fade_acc >= 4 {
                self.pika_fade_acc = 0;
                self.pika_fade -= 2;
            }
        }
        // A flip owns the clock until it lands: the ROM's page task only
        // re-enters HANDLE_INPUT once `tBlendTarget` is back at 16, so nothing
        // else moves — no typewriter, no page turn — for those 26 frames.
        if let Some(mut f) = self.flip {
            self.pika_body.tick(firered_data::sprite_anims::PIKACHU_BODY_ANIM);
            self.pika_ears.tick(firered_data::sprite_anims::PIKACHU_EARS_ANIM);
            self.pika_eyes.tick(firered_data::sprite_anims::PIKACHU_EYES_ANIM);
            self.pika_frames += 1;
            // 光标自己的钟（[`Self::cursor_frames`]）在皮卡丘那三页上每帧一格
            // —— 这一页自己的翻页也一样（真机那条链没有停主循环）。
            self.cursor_frames += 1;
            f.frame += 1;
            if f.frame == Flip::PRINT {
                // The print frame (`Task_PikachuIntro_HandleInput`'s
                // `tBlendTarget <= 0`): the page turns, the window clears and
                // the bar and the printer start again. The Pikachu pages print
                // with `speed = 0` (`AddTextPrinterParameterized4(…, 0, …)`,
                // src/oak_speech.c:1026): the whole message lands in that one
                // frame, so the fade-in shows the new text, not a typewriter.
                self.page = f.to_page;
                self.sub = 0;
                self.type_acc = 0;
                self.break_wait = 0;
                // 只有皮卡丘那三页会起 `Flip`（第 3 页按下 A 是离场链
                // [`PikaExit`]，M901），而它们整页同帧上屏（`speed = 0`）——
                // 所以落点永远是全页，没有打字机跟在后面。
                self.revealed = self.with_current_dialogue(player_name, rival_name, |t, _| {
                    Self::page_len(t)
                });
            }
            self.flip = if f.frame >= Flip::IN_END { None } else { Some(f) };
            return None;
        }
        // The Pikachu pieces' `AnimateSprites` pass (src/sprite.c:890): one
        // step a frame for as long as the sprites live — the page-1 load
        // makes them (src/oak_speech.c:971) and `Task_PikachuIntro_Clear`
        // destroys them, so the clock spans all three Pikachu pages.
        if (Self::oak_speech_start() - 3..Self::oak_speech_start()).contains(&self.page) {
            // 载入那一帧（链在手上）不在这里起那条淡入：链自己拿着（三块精灵与
            // 光标的 OBJ 那半慢一帧，得分别混）。
            if self.pika_frames == 0 && self.guide_exit.is_none() {
                // Entering the section: `LoadPage1`'s
                // `BeginNormalPaletteFade(PALETTES_ALL, 2, 16, 0, 0)` starts
                // the screen black and brings it up over 32 frames.
                self.pika_fade = 16;
                self.pika_fade_acc = 0;
            }
            self.pika_frames += 1;
            self.cursor_frames += 1;
            self.pika_body.tick(firered_data::sprite_anims::PIKACHU_BODY_ANIM);
            self.pika_ears.tick(firered_data::sprite_anims::PIKACHU_EARS_ANIM);
            self.pika_eyes.tick(firered_data::sprite_anims::PIKACHU_EYES_ANIM);
        }
        // 「操作说明第 3 页按下 A → 皮卡丘第 1 页」那条链（M902）自己拿着钟，到
        // 那条淡入走完为止。它排在皮卡丘那三页的精灵钟**后面**：载入那一帧页面
        // 才摆过去、`pika_frames` 归零，精灵钟与三块精灵的动画从下一帧起走 ——
        // 真机的 `CreateTextCursorSprite`/`CreatePikachuOrPlatformSprites` 与那条
        // 淡入都在载入那一帧，`AnimateSprites` 那一趟的计数与端口这里对齐到同一
        // 格（量的过程见 docs/regression-m902/notes.md §1.4：那颗光标与精灵的
        // 拐点都要晚一帧才对）。
        if let Some(mut ex) = self.guide_exit.take() {
            let alive = ex.tick();
            if !ex.loaded {
                // 淡到黑那一段（还有黑屏那 32 帧的 16）：整屏那一遍读
                // `pika_fade`，精灵那半读它的上一帧（`pika_fade_prev`，OBJ 慢
                // 一帧那条）。载入之后那条淡入由 `fade()` 那对系数走
                // （`draw_intro_pikachu` / 那颗光标），不再经过 `pika_fade`。
                self.pika_fade =
                    if ex.cleared { 16 } else { ex.out.as_ref().map(|f| f.bg_coeff()).unwrap_or(0) };
            }
            if ex.loaded && self.page != pika_first {
                // `Task_PikachuIntro_LoadPage1`'s own `PlayBGM(MUS_NEW_GAME_INTRO)`
                // on the load frame.
                sfx.bgm(firered_data::sfx::MUS_NEW_GAME_INTRO);
                // `Task_PikachuIntro_LoadPage1`：整页同帧上屏（`speed = 0`），
                // 那条淡入随载入起（链自己拿着）。
                self.page = pika_first;
                self.sub = 0;
                self.type_acc = 0;
                self.break_wait = 0;
                self.pika_frames = 0;
                // `Task_PikachuIntro_LoadPage1` 里 `CreateTextCursorSprite` 也在
                // 那一格 —— 光标自己的钟从这里重新起（`sDelay` 装回 8）。
                self.cursor_frames = 0;
                self.pika_fade = 0;
                self.pika_fade_acc = 0;
                self.revealed = self.with_current_dialogue(player_name, rival_name, |t, _| {
                    Self::page_len(t)
                });
            }
            if alive {
                self.guide_exit = Some(ex);
                return None;
            }
        }
        // 离场链（M901）自己拿着钟，到 Oak 演讲第一条消息落地为止 —— 这一段
        // 原作不看输入（`Task_PikachuIntro_Exit` 的 `default` 与 `Clear`、
        // `Task_OakSpeech_*` 都不读 `JOY_NEW`），所以它排在页面/打印机那些路
        // 之前，走完就交棒给页面 6 的打印机。
        if let Some(mut ex) = self.exit.take() {
            let was_loaded = ex.loaded;
            let alive = ex.tick();
            // The exit case's own frame (`PIKACHU_INTRO_EXIT`:
            // `DestroyTextCursorSprite` + `PlayBGM(MUS_NEW_GAME_EXIT)`,
            // src/oak_speech.c:1051-1056) and `Task_OakSpeech_Init`'s load
            // frame (`PlayBGM(MUS_ROUTE24)`, :1109) — the two beats the chain's
            // own frame numbers carry (docs/regression-m901 §1.3).
            if ex.frame == 1 {
                sfx.bgm(firered_data::sfx::MUS_NEW_GAME_EXIT);
            }
            if !was_loaded && ex.loaded {
                sfx.bgm(firered_data::sfx::MUS_ROUTE24);
            }
            if alive {
                // `Task_OakSpeech_Init` 那一帧：页面 6（Oak 那一屏）从这一刻
                // 起就是画的东西，但盒子还没打印 —— 那要等 `WelcomeToTheWorld`
                // 的 80 帧走完（`oak_box`）。
                if ex.loaded && self.page != Self::oak_speech_start() {
                    self.page = Self::oak_speech_start();
                    self.sub = 0;
                    self.revealed = 0;
                    self.type_acc = 0;
                    self.break_wait = 0;
                    self.oak_box = false;
                }
                self.exit = Some(ex);
                return None;
            }
            // `OakSpeechPrintMessage`：`DrawDialogueFrame` + 建打印机 +
            // `CopyWindowToVram` 都在这一帧，而打印机的第一趟就在建它的那一帧
            // （`AddTextPrinter` 的计数器从 0 起，M900 量的），所以盒子与第一个
            // 字同帧上屏。
            self.oak_box = true;
            self.revealed = Self::fresh_print_reveal();
            self.type_acc = 0;
            self.break_wait = 0;
            self.sub = 0;
            // 打印那一帧就是 `OakSpeechPrintMessage` 的那一趟 —— 打印机的第一趟
            // 已经印在 `fresh_print_reveal` 里了，这一帧不能再 tick 一次
            // （ROM 的 `RunTextPrinters` 一帧只跑一趟），否则后面每个字都早一帧。
            return None;
        }
        // M910：NidoranF 那一段（[`Nidoran`]）自己拿着钟 —— 它从「This world…」
        // 那台打印机停下来的下一帧起，一帧一格到「But first, tell me a little
        // about yourself.」落屏。这一段里页面 7/8/9 的下一页都由它摆（原作那几条
        // `Task_OakSpeech_*` 都是「打印机一停就打印」），端口不再自己翻页。
        if self.tick_nidoran(sfx) {
            return None;
        }
        // A `\p` turn the player has asked for owns the clock until the new
        // paragraph's window reaches the screen (the field box's own chain,
        // `Dialogue::turn_pending`, M897; the intro's frames measured in
        // docs/regression-m908): the parked page's pixels stay up for `per + 1`
        // frames — the press frame and `per` more, nothing is copied — then
        // the cleared window is what shows, and the paragraph's **first** glyph
        // lands `per` frames after that.
        if self.turn_pending {
            self.turn_wait += 1;
            if self.turn_wait > per {
                // The welcome's trailing \p$ clears the printer's RAM
                // window, but EOS does not copy it to VRAM. Keep the last
                // visible paragraph until the next task prints This world.
                if self.page == Self::oak_speech_start() || self.page == Self::this_world_page() + 3 || self.page == Self::gender_page_index() + 1 || self.page == n + 3 {
                    let empty_tail = self.with_current_dialogue(player_name, rival_name, |_, pages| {
                        self.sub + 2 == pages.len() && pages.last().unwrap().char_len() == 0
                    });
                    if empty_tail {
                        self.turn_pending = false;
                        self.printer_finish = Some(0);
                        return None;
                    }
                }
                self.sub += 1;
                // The clear and the new paragraph's **first** glyph reach the
                // screen together (the field box's `finish_turn`, M897): the
                // `RENDER_STATE_CLEAR` fill has no copy of its own, so it
                // lands with the glyph whose own copy follows it.
                self.revealed = 1;
                self.type_acc = 0;
                self.break_wait = 0;
                self.turn_pending = false;
                // M910：这一帧就是「打印机停下来了」那一格（原作的
                // `IsTextPrinterActive` 与尾部那个 `$` 的读是同一格）——
                // 页面之间的交棒就在这一帧判，判完这一帧仍旧不 tick 打印机
                // （`revealed = 1` 那一格是不许再走一趟的，M908）。
                self.advance_oak_chain(per);
                return None;
            }
            return None;
        }
        // M910：页面之间的交棒排在这里 —— 它要看**这一帧**的 `\p` turn 落没落地
        // （原作的 `!IsTextPrinterActive` 就是那一格）。
        if self.advance_oak_chain(per) {
            return None;
        }
        // Naming overlays take priority while open.
        if let Some(mut entry) = self.name_entry.take() {
            if entry.update_with_sound(input,sfx).is_some() {
                let final_name = entry.confirmed_name(if entry.is_rival() { rival_name } else { player_name });
                self.oak_box = false;
                self.naming_transition = Some(IntroNamingTransition::ReturnPending { left: 2 });
                self.name_confirm_wait = 25;
                self.name_confirm_finish = None;
                self.name_confirm_open = false;
                self.printer_sped_up = false;
                self.name_confirm_cursor = 0;
                self.sub = 0;
                if entry.is_rival() {
                    // Rival confirmed: continue at the "was it R?" page.
                    *rival_name = final_name;
                    self.page = n + 2;
                    self.revealed = Self::fresh_print_reveal();
                    self.type_acc = 0;
                    self.break_wait = 0;
                } else {
                    // Player confirmed: the grandson pages lead the rival
                    // naming screen (page n+1's advance opens it).
                    *player_name = final_name;
                    self.page = n;
                    self.revealed = Self::fresh_print_reveal();
                    self.type_acc = 0;
                    self.break_wait = 0;
                }
                self.name_entry = Some(entry);
                return None;
            }
            self.name_entry = Some(entry);
            return None;
        }
        // The message is read one `\p` paragraph at a time: `sub` picks the
        // paragraph, `revealed` counts within it.
        let (pages_len, clamped_sub, sub_len) =
            self.with_current_dialogue(player_name, rival_name, |_, pages| {
                let s = self.sub.min(pages.len().saturating_sub(1));
                let sl = pages.get(s).map(|p| p.char_len()).unwrap_or(0);
                (pages.len(), s, sl)
            });
        self.sub = clamped_sub;
        let instant = self.page < Self::oak_speech_start();
        if instant {
            self.revealed = sub_len;
        }
        let parked = self.with_current_dialogue(player_name, rival_name, |_, pages| {
            Self::intro_parked_pages(pages, self.revealed, self.sub, sub_len)
        });
        if parked {
            self.arrow_frames += 1;
        } else {
            self.arrow_frames = 0;
        }
        if self.revealed < sub_len {
            if self.page >= Self::oak_speech_start() {
                let held = input.is_held(GbButton::A) || input.is_held(GbButton::B);
                let accelerated = held && self.printer_sped_up;
                if !accelerated
                    && (input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B))
                    && (self.break_wait > 0 || self.type_acc + 1 < per)
                {
                    self.printer_sped_up = true;
                    self.type_acc = per - 1;
                    self.break_wait = 0;
                    return None;
                }
                if accelerated {
                    self.break_wait = 0;
                }
                let printer_per = if accelerated { 1 } else { per };
                self.arrow_delay = printer_per + 1;
                let pages = self.with_current_dialogue(player_name, rival_name, |_, p| p.to_vec());
                self.tick_printer(&pages, printer_per);
                return None;
            }
            let pages = self.with_current_dialogue(player_name, rival_name, |_, p| p.to_vec());
            self.tick_printer(&pages, per);
            return None;
        }
        // Original confirmation waits 25 callbacks after the printer stops,
        // then handles YES/NO without wrapping (B means NO).
        if self.page == n || self.page == n + 2 {
            if !self.name_confirm_open {
                // The final visible glyph is not the printer's end: reading
                // CHAR_EOS still owes its RenderText delay. Then ConfirmName
                // spends 25 timer callbacks and a separate menu creation
                // callback; HandleConfirmNameInput begins on the next one.
                let held = input.is_held(GbButton::A) || input.is_held(GbButton::B);
                let new_ab = input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B);
                let accelerated = held && self.printer_sped_up;
                match self.name_confirm_finish {
                    None => {
                        if accelerated { self.name_confirm_finish = Some(0); }
                        else if new_ab && per > 1 {
                            self.printer_sped_up = true;
                            self.name_confirm_finish = Some(1);
                        } else { self.name_confirm_finish = Some(per - 1); }
                        return None;
                    }
                    Some(left) if left > 0 => {
                        if accelerated { self.name_confirm_finish = Some(0); }
                        else if new_ab {
                            self.printer_sped_up = true;
                            self.name_confirm_finish = Some(1);
                        } else { self.name_confirm_finish = Some(left - 1); }
                        return None;
                    }
                    _ => {}
                }
                if self.name_confirm_wait > 0 {
                    self.name_confirm_wait -= 1;
                    return None;
                }
                self.name_confirm_open = true;
                return None;
            }
            if input.is_just_pressed(GbButton::Up) && self.name_confirm_cursor != 0 {
                sfx.play(firered_data::sfx::SE_SELECT);
                self.name_confirm_cursor = 0;
            }
            if input.is_just_pressed(GbButton::Down) && self.name_confirm_cursor != 1 {
                sfx.play(firered_data::sfx::SE_SELECT);
                self.name_confirm_cursor = 1;
            }
            let cancel = input.is_just_pressed(GbButton::B);
            if cancel || input.is_just_pressed(GbButton::A) {
                sfx.play(firered_data::sfx::SE_SELECT);
                if cancel || self.name_confirm_cursor == 1 {
                    if self.page == n {
                        self.name_confirm_open = false;
                        self.naming_transition = Some(IntroNamingTransition::Pending { rival: false, left: 1 });
                        return None; // NO keeps the completed confirmation text during the fade.
                    } else {
                        // `Task_OakSpeech_RepeatAskRivalName` (`src/oak_speech.c:1401-1409`):
                        // `OakSpeechPrintMessage(gOakSpeech_Text_YourRivalsNameWhatWasIt, 0)`
                        // prints at speed 0 (instantaneous) alongside the 5-option menu.
                        self.page = n + 1;
                        self.rival_repeat_question = true;
                        self.rival_choices = Some(0);
                        self.sub = 0;
                        self.revealed = usize::MAX;
                        self.type_acc = 0;
                        self.break_wait = 0;
                        return None;
                    }
                } else {
                    if self.page == n {
                        // HandleConfirmNameInput clears the window, fades the
                        // shifted player out, waits tTimer=40, then loads the rival.
                        self.player_rival_transition = Some(0);
                        return None;
                    }
                    self.page += 1;
                }
                self.sub = 0;
                self.revealed = Self::fresh_print_reveal();
                self.type_acc = 0;
                self.break_wait = 0;
            }
            return None;
        }
        if let Some(mut row) = self.rival_choices {
            if input.is_just_pressed(GbButton::Up) {
                sfx.play(firered_data::sfx::SE_SELECT);
                row = (row + 4) % 5;
            }
            if input.is_just_pressed(GbButton::Down) {
                sfx.play(firered_data::sfx::SE_SELECT);
                row = (row + 1) % 5;
            }
            self.rival_choices = Some(row);
            if input.is_just_pressed(GbButton::A) {
                sfx.play(firered_data::sfx::SE_SELECT);
                if row == 0 {
                    // The choices remain in VRAM until DoNamingScreen clears them.
                    self.naming_transition = Some(IntroNamingTransition::Pending { rival: true, left: 0 });
                } else {
                    self.rival_choices = None;
                    *rival_name = ["GREEN", "GARY", "KAZ", "TORU"][row - 1].into();
                    self.page = n + 2;
                    self.name_confirm_wait = 25;
                self.name_confirm_finish = None;
                self.name_confirm_open = false;
                self.printer_sped_up = false;
                    self.name_confirm_cursor = 0;
                    self.sub = 0;
                    self.revealed = Self::fresh_print_reveal();
                    self.type_acc = 0;
                    self.break_wait = 0;
                }
            }
            return None; // B does nothing in the five-row original menu.
        }
        if self.page == n + 1 && self.sub + 1 == pages_len {
            if self.rival_shift < 60 {
                self.rival_shift += 2;
                return None;
            }
            self.rival_choices = Some(0);
            return None;
        }
        if self.page == n + 4 && self.sub + 1 == pages_len {
            // LetsGo ends in EOS, not a wait-for-button control. Read EOS,
            // let FadeOutBGM spend its 30 callbacks, then the next task
            // starts the concurrent exit animation. A/B cannot skip it.
            match self.sendoff_eos {
                None => {
                    self.sendoff_eos = Some(if held_ab && self.printer_sped_up { 0 }
                        else if (input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B)) && per > 1 {
                            self.printer_sped_up = true; 1
                        } else { per - 1 });
                }
                Some(left) if left > 0 => {
                    if held_ab && self.printer_sped_up { self.sendoff_eos = Some(0); }
                    else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                        self.printer_sped_up = true; self.sendoff_eos = Some(0);
                    } else { self.sendoff_eos = Some(left - 1); }
                },
                Some(_) if self.sendoff_wait > 0 && self.sendoff_wait != u8::MAX => self.sendoff_wait -= 1,
                Some(_) if self.sendoff_wait == 0 => {
                    sfx.fade_music(4, false);
                    self.sendoff_wait = u8::MAX;
                }
                Some(_) => self.finale = Some(OakFinale::new()),
            }
            return None;
        }
        // The gender question is a menu, not a page: UP/DOWN move the choice,
        // A answers it (`Task_OakSpeech_HandleGenderInput` → `playerGender`)
        // and B does nothing at all (:1090-1100).
        if self.gender_page() && self.revealed >= sub_len {
            if !self.gender_menu_open {
                let new_ab = input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B);
                match self.gender_eos {
                    None if new_ab && per > 1 => { self.printer_sped_up = true; self.gender_eos = Some(1); }
                    None => self.gender_eos = Some(per - 1),
                    Some(left) if left > 0 && new_ab => { self.printer_sped_up = true; self.gender_eos = Some(0); }
                    Some(left) if left > 0 => self.gender_eos = Some(left - 1),
                    Some(_) => self.gender_menu_open = true,
                }
                return None;
            }
            if input.is_just_pressed(GbButton::Up) && self.player_female {
                sfx.play(firered_data::sfx::SE_SELECT);
                self.player_female = false;
            }
            if input.is_just_pressed(GbButton::Down) && !self.player_female {
                sfx.play(firered_data::sfx::SE_SELECT);
                self.player_female = true;
            }
            if input.is_just_pressed(GbButton::A) {
                sfx.play(firered_data::sfx::SE_SELECT);
                // HandleGenderInput only selects the next task; menu clear,
                // picture load, alpha fade and the name prompt follow later.
                self.player_intro_transition = Some(0);
            }
            return None;
        }
        if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
            // Parked at a `\p` with more text to come: the press moves the
            // printer on to the next paragraph (`TextPrinterWaitWithDownArrow`
            // → `RENDER_STATE_HANDLE_CHAR`) and the box keeps its place. The
            // paragraph's own first glyph waits `per - 1` frames: the `\p` was
            // read with `delayCounter` freshly re-armed at `textSpeed`
            // (src/text.c:652-657) and the counter is *not* restarted when the
            // park ends — `RENDER_STATE_CLEAR` only fills the window and
            // returns to HANDLE_CHAR (src/text.c:863-871) — so the beat this
            // paragraph resumes on is `per`, not a fresh print's zero (the
            // field box's page turn measures the same thing, docs/regression
            // -m897). `revealed = 0` keeps that: `tick_printer` needs `per`
            // frames for the next glyph.
            if self.sub + 1 < pages_len {
                // The press asks for the turn; it reaches the screen `per + 1`
                // frames later (the field box's own chain, M897): the parked
                // page's pixels stay up meanwhile — nothing is copied — and
                // the new paragraph's first glyph is what lifts the cleared
                // window into VRAM.
                self.turn_pending = true;
                self.turn_wait = 0;
                return None;
            }
            // M910：页面 6（尾部那一次）与 7/8/9 的**下一页**由原作那几条
            // `Task_OakSpeech_*` 自己摆（「打印机一停就打印」，见
            // [`Self::advance_oak_chain`]），这里不再自己翻页 —— 停在尾部按下
            // A 只把打印机放掉（上面那条 `turn_pending` 就是），不翻页。
            if (Self::this_world_page()..=Self::this_world_page() + 2).contains(&self.page)
                && self.printer_idle()
            {
                return None;
            }
            // Inside the Pikachu section the turn is a BLDALPHA cross-fade
            // (A forward, B back): the page index only moves at its print
            // frame, and the flip owns the next 26 frames. The *old* page's
            // text stays up while it fades out — the print frame clears it.
            let back = input.is_just_pressed(GbButton::B) && !input.is_just_pressed(GbButton::A);
            if self.page < GUIDE_PAGES {
                // The guide's own turn: A forward (on page 3 it leaves the
                // section, which the plain path below handles), B back — and B
                // does nothing on page 1 (`Task_ControlsGuide_HandleInput`).
                let to_page = if back { self.page.checked_sub(1) } else { Some(self.page + 1) };
                if let Some(to_page) = to_page.filter(|p| *p < GUIDE_PAGES) {
                    // `Task_ControlsGuide_HandleInput`: the turn's own
                    // `PlaySE(SE_SELECT)` on the press frame.
                    sfx.play(firered_data::sfx::SE_SELECT);
                    self.guide_flip = Some(GuideFlip::new(to_page));
                    return None;
                }
                if back {
                    return None; // B on page 1
                }
                // 第 3 页按下 A = 离开操作说明：这里**不起任何混合**
                // （`Task_ControlsGuide_HandleInput` 那条 only 给第 1、2 页的
                // 翻页用），走的是 [`GuideExit`] 那条链 —— 它的那条淡到黑从
                // 下一帧（`Task_ControlsGuide_ChangePage`）才开始。
                sfx.play(firered_data::sfx::SE_SELECT);
                self.guide_exit = Some(GuideExit::new());
                return None;
            }
            if (pika_first..Self::oak_speech_start()).contains(&self.page) {
                let to_page = if back { self.page.saturating_sub(1) } else { self.page + 1 };
                // 第 3 页按下 A = 离场（`PIKACHU_INTRO_HANDLE_INPUT` 把
                // `currentPage` 加到 `NUM_PIKACHU_INTRO_PAGES`）：这条不是翻页，
                // 没有 BLDALPHA 那串，走的是 [`PikaExit`] 那条 289 帧的链。
                if !back && to_page >= Self::oak_speech_start() {
                    // `Task_PikachuIntro_HandleInput`: `PlaySE(SE_SELECT)` on
                    // the press frame (the exit case's own
                    // `PlayBGM(MUS_NEW_GAME_EXIT)` waits for the next one).
                    sfx.play(firered_data::sfx::SE_SELECT);
                    self.exit = Some(PikaExit::new());
                    self.oak_box = false;
                    return None;
                }
                if to_page >= pika_first {
                    sfx.play(firered_data::sfx::SE_SELECT);
                    self.flip = Some(Flip { frame: 0, to_page });
                    return None;
                }
                // `Task_PikachuIntro_HandleInput` (`src/oak_speech.c:1000-1006`):
                // pressing B on `PIKACHU_INTRO_PAGE_1` hits `break;` with no
                // sound and no page change.
                return None;
            }
            self.revealed = Self::fresh_print_reveal();
            self.type_acc = 0;
            self.break_wait = 0;
            self.sub = 0;
            self.printer_sped_up = false;
            self.page += 1;
            // Naming screens hook in: after "What is it?" (last scripted
            // page) the player names; after the grandson re-ask page the
            // rival names (decomp Task_OakSpeech_DoNamingScreen points).
            if self.page == n && player_name.is_empty() {
                self.begin_player_naming(player_name, rng);
            } else if self.page > n + 4 {
                return Some((player_name.clone(), rival_name.clone(), self.player_female));
            }
        }
        None
    }

    /// M910：那条链（[`Nidoran`]）一帧一趟 —— **排在页面机前面**，因为链自己的
    /// 帧号一格都不能停（原作那几条 `Task_OakSpeech_*` 每帧都跑，`tTimer` 就是它
    /// 自己的钟）。返回 `true` = 这一帧的打印已经做完了（调用方直接 `return None`）。
    ///
    /// 它管两件事：
    ///
    /// * **第 32 帧**（`tTimer == 32`）打印「…is inhabited far and wide by
    ///   creatures called POKéMON.」并 `PlayCry_Normal(INTRO_SPECIES, 0)`；
    /// * **收回那一段走完**打印「But first, tell me a little about yourself.」。
    ///
    /// 页面之间的交棒（`Task_OakSpeech_ThisWorld` / `…IStudyPokemon` /
    /// `…ReturnNidoranFToPokeBall`）都在 [`Self::advance_oak_chain`] 里：那几处要
    /// 看**这一帧的** `\p` turn 落没落地，得排在 turn 那一段之后。
    pub(in crate::game) fn tick_nidoran(&mut self, sfx: &mut crate::sfx::SfxBus) -> bool {
        if self.nidoran.is_none() {
            return false;
        }
        let (frame, event) = {
            let mut n = self.nidoran.take().expect("checked above");
            let ev = n.tick();
            let frame = n.frame;
            self.nidoran = Some(n);
            (frame, ev)
        };
        if event == NidoranEvent::Study {
            // `Task_OakSpeech_IsInhabitedFarAndWide` 的那道门开着（`tTimer >= 96`）。
            self.nidoran_gate.get_or_insert(frame);
        }
        // `IsCryFinished()` 也在这道门上（`tTimer` 那 96 帧里叫声早完了 ——
        // NidoranF 的叫声 0.454 秒，27 帧）。
        if self.nidoran_gate.is_none()
            && self.nidoran.as_ref().map(|n| n.study).unwrap_or(false)
            && sfx.cry_busy_until().is_none()
        {
            self.nidoran_gate = Some(frame);
        }
        // The ball's own open cue: `SpriteCB_PokeballReleaseMon`'s `sDelay == 0`
        // frame calls `AnimateBallOpenParticlesForPokeball` in the *same* frame
        // as `StartSpriteAnim(sprite, 1)` (src/pokeball.c:1052-1075), and that
        // function ends with a plain `PlaySE(SE_BALL_OPEN)`
        // (src/battle_anim_special.c:1438) — a `PlaySE` is synchronous, so the
        // cue lands on the open frame itself ([`Nidoran::OPEN`]), not on the
        // particle task's own first frame a frame later.
        if self.nidoran.as_ref().is_some_and(|n| frame == Nidoran::OPEN) {
            sfx.play(firered_data::sfx::SE_BALL_OPEN);
        }
        if event == NidoranEvent::PrintInhabited {
            // `OakSpeechPrintMessage(gOakSpeech_Text_IsInhabitedFarAndWide, …)`
            // + `PlayCry_Normal(INTRO_SPECIES, 0)` —— 同一帧。
            self.print_oak_message(Self::this_world_page() + 1);
            sfx.cry("NIDORAN_F", firered_data::cries::CryMode::Normal, 0);
            return true;
        }
        if event == NidoranEvent::PrintTellMe {
            // `Task_TellMeALittleAboutYourself` 的尾巴：
            // `OakSpeechPrintMessage(gOakSpeech_Text_TellMeALittleAboutYourself, …)`。
            self.print_oak_message(Self::this_world_page() + 3);
            return true;
        }
        false
    }

    /// M910：那条链的**页面交棒** —— 原作里全是「打印机一停就动手」：
    ///
    /// | 那一趟 | 打印机停在哪 | 干什么 |
    /// |---|---|---|
    /// | `Task_OakSpeech_ThisWorld` | 页面 6 尾部那次 `\p` 被按下之后 | 打印「This world…」（页面 7）|
    /// | `Task_OakSpeech_ReleaseNidoranFFromPokeBall` | 页面 7 的 `$` 那个读 | 链的第 0 帧（球现身）|
    /// | `Task_OakSpeech_IStudyPokemon` | 页面 8 尾部那次 + `tTimer >= 96` 那道门 | 打印「I study POKéMON as a profession.」（页面 9）|
    /// | `Task_OakSpeech_ReturnNidoranFToPokeBall` | 页面 9 尾部那次 | 开始收回（球 + 精灵）|
    ///
    /// 这几趟都在**打印机停下来的下一帧**动手（那一趟先看 `IsTextPrinterActive`，
    /// 打印在下一趟 —— `Task_ThisWorld` 那条链的实测读数见 docs/regression-m910 §1）。
    /// 返回 `true` = 这一帧已经打印了（调用方 `return None`）。
    pub(in crate::game) fn advance_oak_chain(&mut self, per: u32) -> bool {
        let page7 = Self::this_world_page();
        if self.page == Self::page_texts_len() + 3 && self.printer_finish == Some(0) {
            // FadeOutRivalPic runs only after RememberRivalsName's trailing
            // prompt releases the printer; no second button press is needed.
            self.printer_finish = None;
            self.rival_player_transition = Some(0);
            return true;
        }
        if self.page == page7 + 3 && self.printer_finish == Some(0) {
            self.printer_finish = None;
            self.oak_box = false;
            self.gender_transition = Some(0);
            return true;
        }
        if self.page == Self::gender_page_index() + 1 && self.printer_finish == Some(0) {
            self.printer_finish = None;
            self.naming_transition = Some(IntroNamingTransition::Out {
                rival: false, fade: NameEntry::begin_palette_fade(0, 16),
            });
            return true;
        }
        // Welcome ends in \p$: after the final paragraph's fresh A/B
        // releases that printer, Task_OakSpeech_ThisWorld starts the next
        // message without another button press.
        if self.page == Self::oak_speech_start() && self.printer_finish == Some(0) {
            // RunTasks sees the printer stopped on the callback after EOS.
            self.printer_finish = None;
            self.print_oak_message(page7);
            return true;
        }
        if self.nidoran.is_none() {
            // ── 页面 7（"This world…$"）：最后一个字之后 `per` 帧那个 `$` 读走完，
            // 下一帧就是链的第 0 帧（`Task_OakSpeech_ReleaseNidoranFFromPokeBall`：
            // 球建在 (100, 66)、`delay = 32`，精灵的 x/y 摆到球上、`invisible`，
            // `tTimer = 0`）。
            //
            if self.page != page7 || !self.printer_idle() {
                return false;
            }
            return match self.printer_finish {
                None => {
                    self.printer_finish = Some(per);
                    false
                }
                Some(0) => {
                    self.printer_finish = None;
                    self.nidoran = Some(Nidoran::new());
                    true
                }
                Some(n) => {
                    self.printer_finish = Some(n - 1);
                    false
                }
            };
        }
        let frame = self.nidoran.as_ref().map(|n| n.frame).unwrap_or(0);
        // 「打印机停下来了」那一帧：页面 8/9 都是 `\p$` 那句 —— turn 落在空尾巴上
        // 的那一帧就是它（原作的 `!IsTextPrinterActive`）。
        if self.nidoran_stopped.is_none()
            && (page7 + 1..=page7 + 2).contains(&self.page)
            && self.printer_idle()
        {
            self.nidoran_stopped = Some(frame);
        }
        // `Task_OakSpeech_IStudyPokemon`：打印机与那道门都过了之后**下一帧**打印
        // 「I study POKéMON as a profession.」（页面 9）。
        if self.page == page7 + 1 {
            if let (Some(stop), Some(gate)) = (self.nidoran_stopped, self.nidoran_gate) {
                if frame > stop.max(gate) {
                    self.print_oak_message(page7 + 2);
                    self.nidoran_stopped = None;
                    return true;
                }
            }
        }
        // `Task_OakSpeech_ReturnNidoranFToPokeBall`：页面 9 的打印机一停就开始收
        // （`ClearDialogWindowAndFrame` + `CreateTradePokeballSprite`）。
        if self.page == page7 + 2
            && self.nidoran_stopped.is_some()
            && self.nidoran.as_ref().map(|n| n.recall.is_none()).unwrap_or(false)
        {
            if frame > self.nidoran_stopped.unwrap_or(frame) {
                if let Some(n) = self.nidoran.as_mut() {
                    n.start_recall();
                }
                self.nidoran_stopped = None;
                return true;
            }
        }
        false
    }

    /// 当前这一页那台打印机停下来没有（`IsTextPrinterActive`）：页面的最后一个
    /// 字印完、尾部那个 `\p$` 也被按下走完（`sub` 落在那个空尾巴上）之后。
    pub(in crate::game) fn printer_idle(&self) -> bool {
        let Some(pages) = Self::page_dialogue(self.page) else { return false };
        let last = pages.len().saturating_sub(1);
        self.sub >= last
            && self.revealed >= pages.get(last).map(|p| p.char_len()).unwrap_or(0)
    }

    /// 脚本页的 `\p` 分段（页面 6..12 都是脚本里那几条静态消息；再往后的动态页
    /// 要名字，不在这里用）。
    pub(in crate::game) fn page_dialogue(page: usize) -> Option<Vec<Page>> {
        Self::page_text_static(page).map(|t| Dialogue::new(t).pages)
    }

    /// 「This world…$」那一页（`gOakSpeech_Text_ThisWorld`，M910 那条链的入口）。
    pub(in crate::game) fn this_world_page() -> usize {
        Self::oak_speech_start() + 1
    }

    /// `OakSpeechPrintMessage(str, speed)`（src/oak_speech.c:1124-1136）：画框、
    /// 建打印机、`CopyWindowToVram` 都在这一帧，而打印机的第一趟也在这一帧
    /// （`AddTextPrinter` 的计数器从 0 起），所以盒子与第一个字同帧上屏。
    pub(in crate::game) fn print_oak_message(&mut self, page: usize) {
        self.page = page;
        self.sub = 0;
        self.revealed = Self::fresh_print_reveal();
        self.type_acc = 0;
        self.break_wait = 0;
        self.printer_sped_up = false;
        self.oak_box = true;
    }

    /// The text for the current page: the scripted pages, then the four
    /// dynamic ones (grandson ask / re-ask / confirm / Let's go).
    pub(in crate::game) fn current_text(&self, texts: &[String], player_name: &str, rival_name: &str) -> Option<String> {
        let n = texts.len();
        Some(match self.page {
            p if p < n => texts[p].clone(),
            // The ROM's own dynamic pages (`gOakSpeech_Text_WhatWasHisName`,
            // `…ConfirmRivalName`, `…RememberRivalsName`, `…LetsGo`) — the
            // placeholders fill from the naming screens.
            p if p == n => "Right…\\nSo your name is {P}.$".replace("{P}", player_name),
            p if p == n + 1 && self.rival_repeat_question => "Your rival's name, what was it now?$".into(),
            p if p == n + 1 => "This is my grandson.\\pHe's been your rival since you both\\nwere babies.\\p…Erm, what was his name now?$".into(),
            p if p == n + 2 => format!("…Er, was it {rival_name}?$"),
            p if p == n + 3 => format!("That's right! I remember now!\\nHis name is {rival_name}!\\p$"),
            _ => format!("{player_name}!\\pYour very own POKéMON legend is\\nabout to unfold!\\pA world of dreams and adventures\\nwith POKéMON awaits! Let's go!$"),
        })
    }

    /// The page's own text cursor, when it has one: `CreateTextCursorSprite`'s
    /// OBJ — the guide's at (225,145) (`(0, 230, 149, 0, 0)`,
    /// src/oak_speech.c:779) and the Pikachu pages' at (221,141)
    /// (`(0, 226, 145, 0, 0)`, :968) — with its `y2` off **its own** clock
    /// ([`Self::cursor_frames`], not `guide_frames`/`pika_frames`). The Oak
    /// speech's pages (`CreateTextCursorSprite` is not called for them) have
    /// none, and the braille panel's sprite is not drawn yet (M853's gap).
    ///
    /// 离场链从第 2 帧起没有光标：`PIKACHU_INTRO_EXIT`（第 1 帧）里
    /// `DestroyTextCursorSprite` 销毁了它，但那一帧的 OAM 还是旧的 —— 真机上它
    /// 到第 2 帧才从画面上消失（docs/regression-m901 §1）。
    pub(in crate::game) fn text_cursor(&self) -> Option<(i32, i32, i32)> {
        // 端口这台钟比真机早一格（见 [`TEXT_CURSOR_PORT_LEAD`]）。
        let age = self.cursor_frames.saturating_sub(TEXT_CURSOR_PORT_LEAD);
        if self.page < GUIDE_PAGES {
            // `Task_ControlsGuide_Clear`（[`GuideExit::CLEAR`]）把光标销毁了，
            // 但那一帧的 OAM 还是旧的 —— 下一帧才从画面上消失（黑屏里看不见）。
            if self
                .guide_exit
                .as_ref()
                .map(|e| e.frame > GuideExit::CURSOR_LAST)
                .unwrap_or(false)
            {
                return None;
            }
            Some((225, 145, text_cursor_y2(age)))
        } else if (Self::oak_speech_start() - 3..Self::oak_speech_start()).contains(&self.page) {
            if self
                .exit
                .as_ref()
                .map(|e| e.frame > PikaExit::CURSOR_LAST)
                .unwrap_or(false)
            {
                return None;
            }
            Some((221, 141, text_cursor_y2(age)))
        } else {
            None
        }
    }

    /// 操作说明那条链现在那对 `(BG, OBJ)` 系数（画**皮卡丘那一屏**用：三块精灵
    /// 与文字光标是 OBJ，得比背景慢一帧）；链没在手上或是淡到黑那一段时是
    /// `None`（那一段整屏由 `pika_fade` 那一遍混）。
    pub(in crate::game) fn guide_exit_fade(&self) -> Option<(u8, u8)> {
        self.guide_exit.as_ref().and_then(|e| e.fade())
    }

    /// 操作说明那一屏自己的翻页链（[`GuideFlip`]）手上那对 `(BG, OBJ)` 系数；
    /// 不在链上时 `None`。真机那一趟的底色是**文本框底色**（不是黑，见
    /// [`GuideFlip::BLEND5`]），而且顶条（BG 调色板 13）不在那条链选的调色板里
    /// —— 所以画面上它由 `draw` 自己那一遍混，不走 `pika_fade`。
    pub(in crate::game) fn guide_flip_fade(&self) -> Option<(u8, u8)> {
        self.guide_flip.as_ref().map(|f| f.coeffs())
    }

    /// 离场链自己那两个系数 `(BG, OBJ)`，给画那一屏用的
    /// （[`crate::fade::PaletteFade`] 的 `bg_coeff` / `obj_coeff`：一帧只混一半，
    /// OBJ 那一半比 BG 慢一帧 —— M862/M901）。
    ///
    /// 没有链时是 `(0, 0)`（不混）。链在淡到黑那一段就是 `out`；`Task_PikachuIntro_Clear`
    /// 之后（黑屏那 80 帧）是 `(16, 16)` —— ROM 的 `gPlttBufferFaded` 停在全黑，
    /// 那两趟 fade 都不在了；Oak 那一屏载入之后（第 146 帧起）是 `fade_in`。
    pub(in crate::game) fn exit_fade(&self) -> (u8, u8) {
        // 操作说明那条链载入皮卡丘第 1 页之后也是它：`draw_intro_pikachu` 拿这对
        // 系数去混（底图按 BG、三块精灵按 OBJ）。
        if let Some((bg, obj)) = self.guide_exit_fade() {
            return (bg, obj);
        }
        // M910：NidoranF 那一段的白闪（`LaunchBallFadeMonTask`）也是整屏的一对
        // 系数 —— 底图/立绘/盒子按 BG，平台/精灵/球/粒子按 OBJ。
        if let Some((bg, obj)) = self.nidoran.as_ref().map(|n| n.fade()).filter(|f| *f != (0, 0)) {
            return (bg, obj);
        }
        let Some(ex) = self.exit.as_ref() else { return (0, 0) };
        if ex.loaded {
            return ex
                .fade_in
                .as_ref()
                .map(|f| (f.bg_coeff(), f.obj_coeff()))
                .unwrap_or((16, 16));
        }
        if ex.cleared {
            return (16, 16);
        }
        ex.out
            .as_ref()
            .map(|f| (f.bg_coeff(), f.obj_coeff()))
            .unwrap_or((0, 0))
    }

}
