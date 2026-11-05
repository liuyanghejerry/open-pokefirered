use super::*;

/// What a live YES/NO row will act on when answered (the decomp keeps the
/// answer in VAR_RESULT and branches per script; this is the same idea with
/// one variant per conversation).
pub(super) enum ChoiceAction {
    /// Cinnabar Gym quiz door `n` (EventScript_QuizN).
    /// The WARDEN asks about his teeth (EventScript_Warden).
    WardenTeeth,
    /// BILL asks to be helped out of the teleporter (EventScript_Bill).
    BillHelp,
    /// The player answers "use the POKé FLUTE?" at a sleeping SNORLAX
    /// (Route12/Route16 EventScript_Snorlax).
    Snorlax,
    /// Fuchsia's MOVE DELETER asks whether to make a POKéMON forget a move
    /// (`FuchsiaCity_House3_EventScript_MoveDeleter`).
    MoveDeleter,
    /// …and its "that move should be forgotten?" confirmation.
    MoveDeleterConfirm,
    /// Lavender's NAME RATER asks whether to rate the party's nicknames
    /// (`LavenderTown_House2_EventScript_NameRater`).
    NameRater,
    /// …and its "would you like me to give it a nicer name?" ask for party
    /// member `usize`.
    NameRaterRename(usize),
    /// Two Island's MOVE MANIAC asks whether to teach a move
    /// (`TwoIsland_House_EventScript_MoveManiac`).
    MoveManiac,
    /// …and its "which MUSHROOM are you going to give me?" multichoice.
    MoveManiacPay,
    /// The Game Corner prize counter's "So, you want the …?" yes/no.
    PrizeConfirm,
    /// The Game Corner slot machine's "A slot machine! Want to play?" — YES
    /// rolls the machine id and opens the screen (M525).
    PlaySlots,
    /// The MOVE MANIAC's "Teach {MOVE}?" (`gText_TeachMoveQues`).
    ManiacTeach,
    /// …its "…can't learn more than four moves. Delete an older move to make
    /// room?" (`gText_MonIsTryingToLearnMove`).
    ManiacDelete,
    /// …and its "Stop learning {MOVE}?" (`gText_StopLearningMove`).
    ManiacStop,
    /// Mt. Moon's fossil pair: `true` when the DOME FOSSIL was asked about
    /// (`MtMoon_B2F_EventScript_DomeFossil` / `…HelixFossil`).
    MtMoonFossil(bool),
    /// Oak's AIDE offering the reward at [`FireRedGame::OAKS_AIDES`] index `n`
    /// (`Route10_PokemonCenter_1F_EventScript_Aide` and its three siblings).
    OaksAide(usize),
    /// The Pewter Museum ticket counter
    /// (`PewterCity_Museum_1F_EventScript_EntranceTrigger`).
    MuseumTicket,
    /// A `msgbox …, MSGBOX_YESNO` inside a running object script (M565): the
    /// answer lands in `VAR_RESULT` (`TRUE`/`FALSE`) and the script branches on
    /// it with its own `goto_if_eq`.
    Script,
    /// The Safari Zone counter's "play for ¥500?"
    /// (`FuchsiaCity_SafariZone_Entrance_EventScript_AskEnterSafariZone`).
    SafariEntry,
    /// The Pokémon Fan Club chairman's "did you come visit to hear about my
    /// POKéMON?" — YES runs his story and the BIKE VOUCHER comes out of it
    /// (`VermilionCity_PokemonFanClub_EventScript_Chairman`).
    FanClubChairman,
    /// The Pewter Museum's greeter asks whether the player has seen it
    /// (`PewterCity/scripts.inc:63-100`): YES is his fossils line, NO has him
    /// walk the player over (the port keeps the two lines, not the walk).
    MuseumGuide,
    /// The Cerulean berry-powder man asks whether the player cares about
    /// The S.S. ANNE room 6 lady offers a short rest
    /// (`SSAnne_1F_Room6_EventScript_Woman`): YES heals the party, NO reaches
    /// her gender-picked refusal.
    SsnRestAsk,
    /// The rooftop's thirsty girl asks for a drink
    /// (`CeladonCity_DepartmentStore_Roof_EventScript_ThirstyGirl`): YES opens
    /// her "give her which drink?" list, NO is the script's silent
    /// `…_DontGiveDrink`.
    ThirstyGirlAsk,
    /// A plain `MSGBOX_YESNO` NPC whose two replies live in
    /// `firered_data::story_text` (`is_question` scripts): the answer lands in
    /// `VAR_RESULT`, which is what those rows are keyed on.
    StoryQuestion(String),
    /// The save dialog's "Would you like to save the game?"
    /// (`SaveDialogCB_AskSaveHandleInput`, src/start_menu.c:726).
    SaveConfirm,
    /// …and its "There is already a saved file. Is it okay to overwrite it?"
    /// (`SaveDialogCB_AskOverwriteOrReplacePreviousFileHandleInput`, :767).
    SaveOverwrite,
    /// The same two questions asked by a **script**
    /// (`special Field_AskSaveTheGame`, src/start_menu.c:620-627, reached
    /// through `EventScript_AskSaveGame`): the answer lands in `VAR_RESULT`
    /// (TRUE when the game was saved, FALSE when the player backed out,
    /// `task50_save_game`'s own cases at :651-669) and the run waits the whole
    /// dialog out (M1079).
    SaveFieldAsk,
    /// …and its overwrite half for the scripted path.
    SaveFieldOverwrite,
    /// The field party page's TELEPORT row: the ROM asks first
    /// (`gText_ReturnToHealingSpot` — "Want to return to the healing spot used
    /// last in {PLACE}?"), then `FldEff_UseTeleport` warps (`Overworld_
    /// ResetStateAfterTeleport` + the heal location). The payload is the place
    /// the question named.
    FieldMoveTeleport(String, i32, i32),
    /// …and DIG's own ask (`gText_EscapeFromHereAndReturnTo`: "Want to escape
    /// from here and return to {PLACE}?"), whose warp is the escape point
    /// (`Overworld_ResetStateAfterDigEscRope`).
    FieldMoveDig(String, i32, i32),
}

thread_local! {
    pub(super) static DIALOGUE_POINTER_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub(super) fn next_ui_pointer_id() -> u64 {
    DIALOGUE_POINTER_ID.with(|id| {
        let next = id.get().wrapping_add(1);
        id.set(next);
        next
    })
}

/// Typewriter dialogue: pages of lines from a [`GameText`], one char shown per
/// tick, A/button advances (finish page, then next page). A page may carry the
/// decomp's `\l` (`CHAR_PROMPT_SCROLL`, 0xFA): the printer parks on the down
/// arrow, then scrolls the window's contents up one line before printing on
/// (src/text.c:800-801, 872-899 — docs/regression-m550).
#[derive(Clone)]
pub(crate) struct Dialogue {
    pub(super) pointer_id: u64,
    pub(super) pages: Vec<Page>,
    pub(super) page: usize,
    /// Total chars revealed on the current page (across its lines).
    pub(super) revealed: usize,
    /// Page length in chars (newline excluded).
    pub(super) page_len: usize,
    /// Frames since the last revealed character (text-speed accumulator).
    pub(super) frame_acc: u32,
    /// Frames the printer still owes the `\n` it just crossed
    /// (`line_break_frames` — `CHAR_NEWLINE` re-arms the counter and
    /// `RenderFont`'s re-entry spends a turn of it, so the break's own
    /// `per - 1` frames pass before the next glyph). The break is the *only*
    /// line boundary that charges them: a `\l` parks the printer on the
    /// waiting cursor instead (see [`Dialogue::turn_pending`] and the scroll
    /// states), and a `\p` goes through the turn's own chain. Measured off the
    /// ROM at MID on the TV box's own `\n` ("There's a movie on TV.\nFour boys
    /// are walking on railroad"): the second line's first glyph lands seven
    /// frames — `2 * per - 1` — after the first line's last, not four:
    /// docs/regression-m899.
    pub(super) break_wait: u32,
    /// Frames since the box opened — the box's **own draw clock**
    /// (`Task_DrawFieldMessageBox`, src/field_message_box.c:38-46). The task
    /// created by `ShowFieldMessage` puts the box up over two frames (case 0
    /// `LoadStdWindowFrameGfx`, case 1 `DrawDialogueFrame`) and only runs the
    /// printer from case 2, and the window's tilemap/art only reaches VRAM at
    /// the end of the drawing frame — so nothing is on screen, and no glyph
    /// has printed, until `FIELD_BOX_DRAW_FRAMES` frames have gone by. The
    /// port used to put the box up on the frame the dialogue was created
    /// (the press frame itself) and start printing the frame after, four
    /// frames ahead of the ROM: docs/regression-m896.
    pub(super) box_age: u8,
    /// The printer has not had its first run yet. The ROM's field box draws
    /// its frame before the printer is ever called
    /// (`Task_DrawFieldMessageBox` ends `DrawDialogueFrame` on its first
    /// frame and only reaches `RunTextPrinters_CheckPrinter0Active` on the
    /// next, src/field_message_box.c:38-46), so the frame a box opens on
    /// shows no glyph and the printer's first run — the port's first tick —
    /// prints one: `AddTextPrinter` starts `delayCounter` at 0
    /// (src/text_printer.c:78-81) and `RenderText` re-arms it at `textSpeed`
    /// = `sTextSpeedFrameDelays` - 1, which is why the glyphs after the first
    /// come every `per` frames and not one short (src/text.c:642-656). The
    /// port used to wait a whole `per` after the box appeared before its
    /// first glyph — seven frames behind the ROM's at SLOW. Measured off the
    /// ROM's own pixels at all three speeds: docs/regression-m895.
    pub(super) printer_started: bool,
    /// A page turn the player asked for is waiting out the ROM's own chain
    /// (`RENDER_STATE_CLEAR`'s release, src/text.c:863-871). The turn's
    /// visible effect is the window's `FillWindowPixelBuffer` — which that
    /// branch writes into the window's *buffer* and never copies: `RenderText`
    /// returns `RENDER_UPDATE` there and only `RENDER_PRINT` runs the
    /// `CopyWindowToVram` (src/text_printer.c:108-127), so the old page's
    /// pixels stay on screen through the release frame and the `textSpeed - 1`
    /// countdown frames, and the copy of the new page's first glyph is what
    /// puts the cleared window *and* that glyph up together. Measured off the
    /// ROM frame by frame at MID: the parked page is still up on the press
    /// frame and the four frames after it, and the empty box plus the new
    /// page's first glyph appear on the fifth — docs/regression-m897.
    pub(super) turn_pending: bool,
    /// The printer frames the pending turn has spent waiting for that first
    /// glyph (see [`Dialogue::turn_pending`]).
    pub(super) turn_wait: u8,
    /// How many of this page's `\l` scrolls have run — also the page line now
    /// sitting in the box's first row.
    pub(super) scrolls_done: usize,
    /// Pixels a running scroll has already lifted the content by.
    pub(super) scroll_px: i32,
    /// A `\l` scroll animation is in flight (RENDER_STATE_SCROLL).
    pub(super) scroll_running: bool,
    /// The frame the player pressed on to start a `\l` scroll
    /// (`RENDER_STATE_SCROLL_START`, src/text.c:872-879): the line's height
    /// (`maxLetterHeight + lineSpacing`) is installed as the scroll's distance
    /// and the waiting cursor is cleared — but only into the window's
    /// *buffer*: the copy that lifts that erase onto the screen is the next
    /// frame's, and the first `ScrollWindow` step is the next frame's too
    /// (`RENDER_STATE_SCROLL` only moves the window from there). The port
    /// draws the moment the state changes, so this flag is the frame whose
    /// screen is still the parked box — down arrow up, window unmoved.
    /// Measured off the ROM frame by frame at MID: the press frame's screen is
    /// the parked box, the erase is on the next frame and the first step on
    /// the one after that (docs/regression-m905; m897's §1.4 read the same
    /// one-frame lead off the pre-m905 port).
    pub(super) scroll_start: bool,
    /// Frames the printer still owes after the scroll's last step before the
    /// counter under it resumes. Two of the ROM's frames: the one whose screen
    /// carries the last step (its `RENDER_STATE_SCROLL` frame, whose copy
    /// lands a frame late — where the port's own drawing is immediate, so the
    /// frame the scroll settles on is one of them) and the
    /// `RENDER_STATE_SCROLL` re-entry with `scrollDistance == 0`, which only
    /// moves the state machine back to the glyphs and produces no copy of its
    /// own (src/text.c:896-898). Measured: the first glyph after the scroll
    /// lands `per + 1` frames after the window settles — the press frame + 14
    /// at MID, + 25 at SLOW and + 7 at FAST (docs/regression-m905).
    pub(super) scroll_settle: u8,
    /// MSGBOX_YESNO choices for the last page (decomp gText_YesNo "YES\nNO"
    /// in the 6x4-tile window at tilemap (21,9)). None = plain message box.
    pub(super) choice: Option<Vec<String>>,
    /// Script MSGBOX_YESNO waits for its printer before creating task 80.
    /// A real Legacy message command owns this field window until an
    /// explicit closemessage/release; inactive printer input cannot close it.
    pub(super) script_message: bool,
    pub(super) script_question: bool,
    pub(super) script_yes_no: Option<crate::script_yes_no::ScriptYesNo>,
    /// Highlighted choice row.
    pub(super) cursor: usize,
    /// `{PAUSE n}` frames the printer still owes (src/text.c:708-712, :906-911).
    pub(super) pause: u8,
    /// `{PAUSE_UNTIL_PRESS}` parked the printer: `RENDER_STATE_WAIT` holds it
    /// until A/B turns up (`TextPrinterWait`, :569-585, :859-862).
    pub(super) wait_press: bool,
    /// `{WAIT_SE}` frames the printer still owes the running sound effect
    /// (`RENDER_STATE_WAIT_SE`, :718-720, :902-905 — the game fills it from the
    /// SE's own length in `gSongTable`).
    pub(super) se_wait: u32,
    /// How many of the page's control codes have run.
    pub(super) controls_done: usize,
    /// SE/BGM codes the printer reached; the game's sound bus fires them.
    pub(super) audio: Vec<Control>,
    /// `braillemessage`'s own box (M580): the slab's text in FONT_BRAILLE.
    pub(super) braille: bool,
    /// Frames the printer has been parked on a press-wait — the waiting
    /// cursor's own clock (`downArrowDelay` / `downArrowYPosIdx`,
    /// src/text.c:456-518: a phase every `CURSOR_DELAY` = 8 frames).
    pub(super) wait_frames: u32,
    /// Tests only: hide the waiting cursor, whose animation would otherwise
    /// put a phase-dependent triangle into every box-pixel comparison.
    pub(super) cursor_hidden: bool,
}

/// The `FONT_SMALL` id in the charmap (`FONT_SMALL = FC 06 00`): the one
/// `{FONT …}` id whose glyphs really differ (8x16 cells). Everything else in
/// the family (`FONT_NORMAL_COPY_1` = 1, `FONT_NORMAL` = 2,
/// `FONT_NORMAL_COPY_2` = 3, `FONT_MALE` = 4, `FONT_FEMALE` = 5) is the same
/// Latin art (M551).
pub(super) const FONT_SMALL: u8 = 0;

/// One text line's worth of pixels — the `\l` scroll's distance
/// (`maxLetterHeight + lineSpacing`, src/text.c:876) and the box's row pitch.
/// 15 px for FONT_NORMAL, measured off the field dialogue oracle: the ROM's
/// two rows start at pen y = 1 and 16 inside the window, and its `\l` scroll
/// lifts the window by exactly that. (The decomp's font table says
/// `maxLetterHeight = 14, lineSpacing = 0`; the ROM's own pixels say 15.)
pub(super) const FIELD_LINE_PX: i32 = 15;

/// How many frames the field box takes to reach the screen — the box's own
/// draw clock ([`Dialogue::box_age`]). `Task_DrawFieldMessageBox` draws the
/// frame on its second frame (case 0 loads the window's gfx, case 1 runs
/// `DrawDialogueFrame`), the window's tilemap lands in VRAM at the end of
/// that frame, and the script that reaches `msgbox` spends two frames of its
/// own before the task is even created — together **four** frames from the
/// press to the box's first pixels. Measured frame by frame off the ROM
/// (screenshots + an EWRAM/VRAM dump per frame, docs/regression-m896): the
/// press frame, the window's tilemap buffer written on +3, the box's pixels
/// on +4, the first glyph's pixels on +5.
pub(crate) const FIELD_BOX_DRAW_FRAMES: u8 = 4;

/// Legacy party-demonstration printer used by TeachyParty. Captured-mon
/// naming uses the shared native MailMessage printer in NamingScreen.
#[derive(Clone, Debug)]
pub(super) struct NamingPcPrinter {
    pub(super) active: bool,
    pub(super) delay: usize,
    pub(super) sped_up: bool,
    pub(super) line: usize,
    pub(super) column: usize,
    pub(super) waiting_page: bool,
    pub(super) pending_page: bool,
}

impl NamingPcPrinter {
    pub(super) fn new() -> Self {
        Self {active:true,delay:0,sped_up:false,line:0,column:0,waiting_page:false,pending_page:false}
    }

    /// True only for TextPrinterWaitWithDownArrow's prompt-release press.
    pub(super) fn tick(&mut self,d:&mut Dialogue,per:usize,input:&InputState)->bool {
        if !self.active {return false;}
        let new_ab=input.is_just_pressed(GbButton::A)||input.is_just_pressed(GbButton::B);
        let held_ab=input.is_held(GbButton::A)||input.is_held(GbButton::B);
        if self.waiting_page {
            d.cursor_hidden=false;
            d.wait_frames+=1;
            if new_ab {
                self.waiting_page=false;
                self.pending_page=true;
                self.line=0; self.column=0;
                d.turn_pending=true;
                // CLEAR has no VRAM copy. Keep the old arrow and its
                // current animation phase until the new glyph is copied.
                return true;
            }
            return false;
        }
        if !self.pending_page {d.cursor_hidden=true;}
        // RenderFont repeats RenderText in the same callback for CHAR_NEWLINE.
        // Recheck the newly armed delay and held keys on every iteration.
        loop {
            if held_ab && self.sped_up {self.delay=0;}
            if self.delay>0 && per>1 {
                self.delay-=1;
                if new_ab {self.sped_up=true;self.delay=0;}
                return false;
            }
            self.delay=per.saturating_sub(1);
            let page=d.page+usize::from(self.pending_page);
            let lines=&d.pages[page].lines;
            let len=lines[self.line].chars().count();
            if self.column<len {
                self.column+=1;
                if self.pending_page {
                    // CLEAR changes only the buffer; the first glyph's copy
                    // replaces the visible page and its reveal together.
                    d.finish_turn();
                    self.pending_page=false;
                    d.cursor_hidden=true;
                    d.wait_frames=0;
                } else {d.revealed+=1;}
                d.printer_started=true;
                return false;
            }
            if self.line+1<lines.len() {
                self.line+=1;self.column=0;
                continue; // CHAR_NEWLINE -> RENDER_REPEAT
            }
            if d.pages[page].ends_with_prompt {
                self.waiting_page=true;
                // CHAR_PROMPT_CLEAR initializes arrow counters; its first
                // visible arrow is drawn on the following WAIT callback.
                d.wait_frames=0;
            } else {
                self.active=false; // EOS -> RENDER_FINISH
            }
            return false;
        }
    }
}

impl Dialogue {
    pub(super) fn new(text: &str) -> Self {
        let pages = GameText::new(text).pages();
        let page_len = pages.first().map(|p| p.char_len()).unwrap_or(0);
        Self {
            pointer_id: next_ui_pointer_id(),
            pages,
            page: 0,
            revealed: 0,
            page_len,
            frame_acc: 0,
            break_wait: 0,
            box_age: 0,
            printer_started: false,
            turn_pending: false,
            turn_wait: 0,
            scrolls_done: 0,
            scroll_px: 0,
            scroll_running: false,
            scroll_start: false,
            scroll_settle: 0,
            choice: None,
            script_message: false,
            script_question: false,
            script_yes_no: None,
            cursor: 0,
            pause: 0,
            wait_press: false,
            se_wait: 0,
            controls_done: 0,
            audio: Vec::new(),
            braille: false,
            wait_frames: 0,
            cursor_hidden: false,
        }
    }

    /// The braille command prints the full page with FONT_BRAILLE at speed 0.
    pub(super) fn braille(text: &str) -> Self {
        let mut d = Self::new(&firered_data::font::BrailleFont::expand(text));
        d.braille = true;
        d.box_age = FIELD_BOX_DRAW_FRAMES;
        d.printer_started = true;
        d.revealed = d.page_len;
        d
    }

    /// Run every control the reveal has reached: colours and the window wipe
    /// land on the printer, the sound codes go to the game's bus.
    pub(super) fn apply_controls(&mut self) {
        loop {
            let (at, control) = match self.pages[self.page].events.get(self.controls_done) {
                Some(&event) => event,
                None => return,
            };
            if at > self.revealed {
                return;
            }
            self.controls_done += 1;
            match control {
                // The colours are replayed per glyph at draw time
                // ([`Self::colors_at`]), so the printer only tracks what the
                // *rendering* has to act on.
                Control::Color(_) | Control::Highlight(_) | Control::Shadow(_)
                | Control::ColorHighlightShadow(..) => {}
                // `{FILL_WINDOW}` and the other geometry codes are applied to
                // the window's pixel buffer while it is painted
                // ([`Self::draw_dialogue`]), so the printer only records that
                // they ran.
                Control::FillWindow => {}
                Control::Pause(n) => self.pause = self.pause.max(n),
                Control::PauseUntilPress => self.wait_press = true,
                // The glyph sets this port can switch between are the same art
                // (docs/regression-m551), and the rest has no window buffer to
                // act on: parsed, carried, and deliberately inert.
                Control::Font(_)
                | Control::ResetFont
                | Control::Palette(_)
                | Control::MinLetterSpacing(_)
                | Control::Escape(_)
                | Control::ShiftRight(_)
                | Control::ShiftDown(_)
                | Control::Skip(_)
                | Control::Clear(_)
                | Control::ClearTo(_)
                | Control::Jpn
                | Control::Eng => {}
                Control::PlayBgm(_)
                | Control::PlaySe(_)
                | Control::PauseMusic
                | Control::ResumeMusic
                | Control::WaitSe => {
                    self.audio.push(control);
                }
            }
        }
    }

    /// The sound codes the printer has reached since the last call.
    pub(super) fn take_audio(&mut self) -> Vec<Control> {
        std::mem::take(&mut self.audio)
    }

    /// `(body, shadow)` in force after every control up to glyph `at`, opening
    /// from `base` — the speaker's colour and the box's own shadow. The ROM
    /// paints each glyph as it prints, so a `{COLOR …}` halfway along a line
    /// only recolours what follows it (src/text.c:675-698).
    pub(super) fn colors_at(&self, base: (u8, u8), at: usize) -> (u8, u8) {
        let (mut ink, mut shadow) = base;
        for (offset, control) in &self.pages[self.page].events {
            if *offset > at {
                break;
            }
            match control {
                Control::Color(c) => ink = *c,
                Control::Shadow(s) => shadow = *s,
                Control::ColorHighlightShadow(c, _, s) => {
                    ink = *c;
                    shadow = *s;
                }
                _ => {}
            }
        }
        (ink, shadow)
    }

    /// A YES/NO question (decomp `msgbox …, MSGBOX_YESNO`): the last page
    /// carries the option row, the cursor starts on the first entry.
    pub(super) fn with_choice(text: &str, choices: &[&str]) -> Self {
        let mut d = Self::new(text);
        d.choice = Some(choices.iter().map(|c| c.to_string()).collect());
        d
    }

    /// Whether the answer row is live (choice questions and last page fully
    /// revealed) — input routes to the cursor instead of page-advance.
    pub(super) fn awaiting_choice(&self) -> bool {
        if self.script_question {
            return self.script_yes_no.as_ref().is_some_and(|task| task.input_ready());
        }
        self.choice.is_some() && self.page + 1 == self.pages.len() && self.finished_page()
    }

    pub(super) fn choice_window_visible(&self) -> bool {
        if self.script_question {
            return self.script_yes_no.as_ref().is_some_and(|task| task.visible());
        }
        self.awaiting_choice()
    }

    /// A completed script printer leaves a display, not a modal field owner.
    /// Box drawing and a live priority80 question still have their callbacks;
    /// field input otherwise follows the real ScriptContext control lock.
    pub(super) fn inactive_script_message(&self) -> bool {
        self.script_message && self.box_landed() && self.printer_done()
            && !self.script_yes_no.as_ref().is_some_and(|task| task.visible())
    }

    pub(super) fn with_script_choice(text: &str) -> Self {
        let mut dialogue = Self::with_choice(text, &["YES", "NO"]);
        dialogue.script_question = true;
        dialogue
    }

    /// Dialogue with {PLAYER}/{RIVAL} placeholder substitution (decomp
    /// StringExpandPlaceholders — the base GameText strips them, but these
    /// names are known here).
    pub(super) fn with_names(text: &str, player: &str, rival: &str) -> Self {
        Self::new(&text.replace("{PLAYER}", player).replace("{RIVAL}", rival))
    }

    /// Full text of all pages (joined) — for tests.
    #[cfg(test)]
    pub(super) fn text(&self) -> String {
        self.pages.iter().flatten().cloned().collect::<Vec<_>>().join(" ")
    }

    pub(super) fn current(&self) -> &Page {
        &self.pages[self.page]
    }

    pub(super) fn finished_page(&self) -> bool {
        self.revealed >= self.page_len
    }

    /// `RunTextPrinters_CheckPrinter0Active() == FALSE` (src/text.c:906-911):
    /// the printer has nothing left anywhere in the message — the **last** page
    /// is fully revealed and the printer is not parked on a `{PAUSE…}`, a `\l`
    /// scroll or a page break. This is what flips the field message box's own
    /// flag to HIDDEN (src/field_message_box.c:46-53), i.e. what `waitmessage`
    /// waits on (M743).
    pub(super) fn printer_done(&self) -> bool {
        self.page + 1 >= self.pages.len()
            && self.finished_page()
            && self.pause == 0
            && self.se_wait == 0
            && !self.scroll_running
            && self.scroll_wait().is_none()
            && !self.wait_press
    }

    /// The `\l` the printer is parked on (its line is fully printed, the
    /// scroll has not run): the down arrow shows and the next press scrolls.
    pub(super) fn scroll_wait(&self) -> Option<usize> {
        self.pages[self.page].scroll_pending(self.scrolls_done, self.revealed)
    }

    /// The page line sitting in the box's first row right now.
    pub(super) fn top_line(&self) -> usize {
        self.pages[self.page].top_line(self.scrolls_done)
    }

    /// Whether the printer is waiting for a button press — a fully printed
    /// page *or* a parked `\l`. Both draw the down arrow
    /// (`TextPrinterWait` / `TextPrinterWaitWithDownArrow`, src/text.c:550-581);
    /// during the scroll itself the arrow is already gone (`TextPrinterClear
    /// DownArrow`, :875) and input is ignored.
    pub(super) fn waiting_press(&self) -> bool {
        !self.scroll_running && (self.finished_page() || self.scroll_wait().is_some())
    }

    /// Whether the *printer* is parked in a wait state that draws the down
    /// arrow (`TextPrinterDrawDownArrow`, src/text.c:471): a `\l` scroll
    /// prompt, or a `\p` page break with more text to come. The end of the
    /// message is **not** one — the printer goes inactive there and the box is
    /// held by the script's own `waitbuttonpress` — which is why a finished
    /// sign shows no cursor (measured off the field oracle: the TV's `\l` park
    /// shows it, the house sign's finished page does not, docs/regression-m594).
    pub(super) fn printer_waits_with_arrow(&self) -> bool {
        !self.scroll_running
            && (self.scroll_wait().is_some()
                || (self.finished_page()
                    && (self.page + 1 < self.pages.len()
                        || self.current().ends_with_prompt)))
    }

    /// One frame of a running `\l` scroll — RENDER_STATE_SCROLL moves the
    /// window `sWindowVerticalScrollSpeeds[textSpeed]` = 1/2/4 px per frame
    /// (src/text.c:36-40, 885-894) *every* frame, input or not, until the
    /// line's height is covered. Returns true while it is still moving.
    ///
    /// The two frames either side of that are frames of the chain too (and
    /// the port draws on all of them, where the ROM copies a frame late):
    /// the press frame installs the distance and clears the arrow into the
    /// window's buffer without moving anything ([`Dialogue::scroll_start`]),
    /// and the frame the distance runs out still owes the scroll's own last
    /// frames below the counter ([`Dialogue::scroll_settle`]). The ROM's
    /// last step is clamped to what is left of the line
    /// (`scrollDistance < speed`); the port settles instead, which draws the
    /// same screen — the window at the line's exact height.
    pub(super) fn tick_scroll(&mut self, speed: i32) -> bool {self.tick_scroll_height(speed,FIELD_LINE_PX)}

    pub(super) fn tick_scroll_height(&mut self, speed:i32,line_px:i32)->bool {
        if self.scroll_start {
            // `TextPrinterClearDownArrow` fills the arrow's cell in the
            // window's *buffer* and the copy that lifts it onto the screen is
            // the next frame's — the same frame the first step's copy lands
            // on (src/text.c:873-879).
            self.scroll_start = false;
            self.scroll_running = true;
            return true;
        }
        if !self.scroll_running {
            return false;
        }
        self.scroll_px += speed.max(1);
        if self.scroll_px >= line_px {
            self.scroll_px = 0;
            self.scroll_running = false;
            self.scrolls_done += 1;
            self.scroll_settle = 2;
            return false;
        }
        true
    }

    /// One frame of the box's own draw clock. Returns `true` once the box has
    /// reached the screen — the field's printer only runs from there on, and
    /// the frame the box lands on still shows no glyph (the ROM's case 2, the
    /// printer's first run, is the *next* frame after the one that drew it).
    pub(super) fn tick_box(&mut self) -> bool {
        if self.box_age < FIELD_BOX_DRAW_FRAMES {
            self.box_age += 1;
            return false;
        }
        true
    }

    /// Whether the box has reached the screen yet (`Task_DrawFieldMessageBox`
    /// has done its two frames and the window's copy has landed). The field's
    /// own draw waits for this; the box's *state* (`mode == dialog`) does not
    /// — a `msgbox` owns the field from the frame its script reaches it,
    /// exactly like the ROM's `sMessageBoxType` flipping to NORMAL before the
    /// box's pixels are there.
    pub(super) fn box_landed(&self) -> bool {
        self.box_age >= FIELD_BOX_DRAW_FRAMES
    }

    /// Whether a page turn is waiting out the ROM's own chain (see
    /// [`Dialogue::turn_pending`]): the box still shows the old page.
    pub(super) fn turning_page(&self) -> bool {
        self.turn_pending
    }

    /// The page turn the player asked for reaches the screen: the new page
    /// starts on the glyph whose `RENDER_PRINT` is the copy that lifts the
    /// cleared window into VRAM (see [`Dialogue::turn_pending`]), so the page
    /// and its first glyph change together. The counters reset the way
    /// `AddTextPrinter`'s first run resets them — the glyph after this one
    /// comes `per` frames on, like every other glyph of the page.
    pub(super) fn finish_turn(&mut self) {
        self.turn_pending = false;
        self.turn_wait = 0;
        self.page += 1;
        self.page_len = self.pages[self.page].char_len();
        self.revealed = self.page_len.min(1);
        self.frame_acc = 0;
        self.break_wait = 0;
        self.scrolls_done = 0;
        self.scroll_px = 0;
        self.scroll_running = false;
        self.scroll_start = false;
        self.scroll_settle = 0;
        self.controls_done = 0;
        self.apply_controls();
    }

    /// Advance the typewriter one frame. `frames_per_char` is the decomp's
    /// sTextSpeedFrameDelays (SLOW 8 / MID 4 / FAST 1 frames per character —
    /// M267 alignment; the game ticked 1-3 *chars per frame* before).
    pub(super) fn tick(&mut self, frames_per_char: usize) -> bool {
        if self.turn_pending {
            // The pending turn's own chain (see the field's docs): the release
            // frame and `textSpeed - 1` countdown frames pass with the old
            // page's pixels still up — nothing is copied, so the waiting
            // cursor's clock is frozen too (`TextPrinterDrawDownArrow` is not
            // reached: the printer is in `RENDER_STATE_HANDLE_CHAR`) — and the
            // glyph after them is the new page's first.
            self.turn_wait += 1;
            if self.turn_wait as usize > frames_per_char.max(1) {
                self.finish_turn();
            }
            return true;
        }
        // The waiting cursor's clock: `TextPrinterInitDownArrowCounters`
        // (src/text.c:456-469) resets it whenever the printer leaves the wait,
        // and the phase steps every 8 frames.
        if self.printer_waits_with_arrow() {
            self.wait_frames += 1;
        } else {
            self.wait_frames = 0;
        }
        if self.pause > 0 {
            // RENDER_STATE_PAUSE: `{PAUSE n}` counts down and the printer does
            // nothing else (src/text.c:708-712, :906-911).
            self.pause -= 1;
            return false;
        }
        if self.se_wait > 0 {
            // RENDER_STATE_WAIT_SE: the printer waits the sound out
            // (src/text.c:718-720, :902-905).
            self.se_wait -= 1;
            return false;
        }
        if self.scroll_running || self.scroll_wait().is_some() || self.wait_press {
            // RENDER_STATE_SCROLL(_START) / RENDER_STATE_WAIT: the printer is
            // not on a glyph — the scroll runs, or it waits for the player's
            // press (src/text.c:859-862, :872-899).
            return false;
        }
        if self.scroll_settle > 0 {
            // …and the scroll's own tail frames (see
            // [`Dialogue::scroll_settle`]): the window is where it belongs,
            // the counter under it has not started again yet. No glyph moves
            // on these.
            self.scroll_settle -= 1;
            return true;
        }
        if !self.finished_page() {
            let per = frames_per_char.max(1) as u32;
            if !self.printer_started {
                // The printer's first run. It comes the frame *after* the one
                // the box landed on (`tick_box` hands over the moment the
                // box's own draw clock is spent, and that frame belongs to the
                // box), and `RenderText` prints straight away on it: the
                // counter it re-arms stands at `textSpeed` = per - 1, so the
                // next glyph is `per` frames on (src/text.c:642-656). The
                // first glyph therefore lands one frame after the box
                // appeared, the beat docs/regression-m895 measured off the
                // ROM at all three speeds; the box appearing four frames
                // after the press is m896's.
                self.printer_started = true;
                self.frame_acc = per - 1;
            }
            // The `\n` the printer is standing on: it owns these frames, no
            // glyph moves on them (`RENDER_REPEAT`'s re-entry is the printer's
            // own turn being spent, src/text.c:663-666 — m898's beat, measured
            // on this box in docs/regression-m899).
            if self.break_wait > 0 {
                self.break_wait -= 1;
                return true;
            }
            self.frame_acc += 1;
            if self.frame_acc >= per {
                self.frame_acc = 0;
                self.revealed += 1;
                // The glyph just printed was the last one before a `\n` (and
                // only a `\n`: `Page::newline_breaks_after` keeps the `\l`'s
                // own boundary out), so the break's frames are owed before the
                // next one lands.
                self.break_wait += self.current().newline_breaks_after(self.revealed)
                    * line_break_frames(per);
                self.apply_controls();
            }
            true
        } else {
            false
        }
    }

    /// A press: starts a parked `\l` scroll, prints the rest of the current
    /// segment (up to the next `\l`), or turns the page. Returns false when
    /// the box closes.
    pub(super) fn advance(&mut self) -> bool {
        // The press that ends a pending turn is the *printer's* press (the
        // ROM's pad reads land in `RENDER_STATE_HANDLE_CHAR` from then on, and
        // its script only looks at the pad after `waitmessage`): it lands the
        // turn and types the page out below, and must not also turn another
        // page or close the box.
        let printer_press = self.turn_pending;
        if printer_press {
            // A press while the turn's own chain runs cuts that chain short:
            // `canABSpeedUpPrint` + a fresh press zeroes the printer's
            // `delayCounter` (src/text.c:639-649), so the turn lands now and
            // the branch below types the new page out at once — a press
            // mid-page and a press here do the same thing.
            self.finish_turn();
        } else if self.scroll_running {
            // The running scroll owns the printer and reads no input
            // (src/text.c:881-899): the press does nothing at all.
            return true;
        } else if self.wait_press {
            // `TextPrinterWait` returned: the printer goes back to the glyphs
            // (src/text.c:859-862).
            self.wait_press = false;
            return true;
        } else if self.scroll_wait().is_some() {
            // `TextPrinterWaitWithDownArrow` returned true: the arrow is
            // dropped and the window scrolls one line (src/text.c:873-879).
            // The press frame itself moves nothing — the clear is a *buffer*
            // write and the first step is the next frame's
            // ([`Dialogue::scroll_start`]).
            self.scroll_start = true;
            self.scroll_px = 0;
            return true;
        }
        if !self.finished_page() {
            // A press prints the rest of this segment at once
            // (`canABSpeedUpPrint`); the next `\l` still waits for its own
            // press, exactly like the ROM's `RENDER_STATE_SCROLL_START`.
            let page = &self.pages[self.page];
            self.revealed = page
                .scrolls
                .get(self.scrolls_done)
                .map(|k| page.chars_before(k + 1))
                .unwrap_or(self.page_len);
            // The press zeroes the printer's counter (src/text.c:639-649), so
            // a break it lands inside of owes nothing — the segment is out and
            // the next glyph's beat restarts from here.
            self.break_wait = 0;
            self.apply_controls();
            return true;
        }
        if printer_press {
            // …and a one-glyph page is finished the moment its glyph lands
            // (`finish_turn` above): the press is still spent, so the box
            // stays open and the next press does the page (or the close).
            true
        } else if self.page + 1 < self.pages.len() {
            // The ROM's `\p` release asks for the next page and *fills* the
            // window's buffer — but that fill has no copy of its own, so the
            // turn only reaches the screen with the new page's first glyph
            // (see [`Dialogue::turn_pending`]).
            self.turn_pending = true;
            self.turn_wait = 0;
            true
        } else {
            false
        }
    }
}

/// `(idle_frame, walk_frame_a, walk_frame_b, hflip)` in the red_normal sheet for a
/// facing. Standard object-event layout: 0=south,1=north,2=west still; 3/4 south
/// walk, 5/6 north walk, 7/8 west walk. East reuses the west frames mirrored.
pub(super) fn facing_frames(d: Direction) -> (usize, usize, usize, bool) {
    match d {
        Direction::Down => (0, 3, 4, false),
        Direction::Up => (1, 5, 6, false),
        Direction::Left => (2, 7, 8, false),
        Direction::Right => (2, 7, 8, true),
    }
}

/// The pose a `walk_in_place_*` beat draws: `InitMoveInPlace`
/// (src/event_object_movement.c:6133-6140) unpauses the walk anim for the
/// beat's own frames, so the step sprite holds while the beat still owes at
/// least half of them — the still after. That half is exactly what the ROM
/// draws: the normal 16-frame beat is the anim's first half `[leg ×8][still
/// ×8]` (`sAnim_Go*`, src/data/object_events/object_event_anims.h:177-183),
/// the fast and faster families halve both the beat (8/4) and their `FRAME`
/// delays (4/2), and the slow family's 32-frame beat plays the *normal* anim
/// with its delay counter's decrement cancelled on odd frames
/// (`MovementAction_WalkInPlaceSlow_Step1`, :6153-6158 — `ContinueAnim`
/// counts down, src/sprite.c:944-960), halving the anim's own speed into
/// `[leg ×16][still ×16]`.
pub(super) fn in_place_pose(left: u32, total: u32, step: usize, idle: usize) -> usize {
    if left * 2 >= total {
        step
    } else {
        idle
    }
}
