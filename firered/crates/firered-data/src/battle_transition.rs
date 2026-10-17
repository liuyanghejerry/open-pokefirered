//! The battle-opening transitions (M723): `GetBattleTransitionTypeByMap` and
//! the two selection tables that turn the map and the two sides' levels into
//! the transition the ROM plays, plus the slice body's own stepping rule.
//!
//! `CreateBattleStartTask(GetWildBattleTransition(), 0)`
//! (`src/battle_setup.c:254`) is the wild encounter's opening and the tables
//! pick the *body*:
//!
//! ```text
//! sBattleTransitionTable_Wild[TRANSITION_TYPE_NORMAL] = { SLICE,       WHITE_BARS_FADE }
//! sBattleTransitionTable_Wild[TRANSITION_TYPE_CAVE]   = { CLOCKWISE_WIPE, GRID_SQUARES }
//! sBattleTransitionTable_Wild[TRANSITION_TYPE_FLASH]  = { BLUR,        GRID_SQUARES }
//! sBattleTransitionTable_Wild[TRANSITION_TYPE_WATER]  = { WAVE,        RIPPLE }
//! sBattleTransitionTable_Trainer[NORMAL]              = { POKEBALLS_TRAIL, ANGLED_WIPES }
//! ```
//!
//! The first column plays when the enemy's level is below the player's
//! party's *sum* (`GetWildBattleTransition`, `:612-620` — a sum, not an
//! average), the second otherwise (`:87-101`).

/// The `B_TRANSITION_*` bodies of `include/constants/battle_transition.h`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transition {
    Slice,
    WhiteBarsFade,
    ClockwiseWipe,
    GridSquares,
    Wave,
    Ripple,
    Blur,
    PokeballsTrail,
    AngledWipes,
    Shuffle,
    BigPokeball,
    Swirl,
    /// The mugshot / League transitions (`B_TRANSITION_LORELEI` … `BLUE`):
    /// only those scenes name them.
    Mugshot,
}

impl Transition {
    /// The `gBattleTransitionTable` index (`0x0A` … `0x0F`).
    pub fn id(self) -> u8 {
        match self {
            Transition::Blur => 0x0A,
            Transition::Swirl => 0x0B,
            Transition::Shuffle => 0x0C,
            Transition::BigPokeball => 0x0D,
            Transition::PokeballsTrail => 0x0E,
            Transition::ClockwiseWipe => 0x0F,
            Transition::Ripple => 0x10,
            Transition::Wave => 0x11,
            Transition::Slice => 0x12,
            Transition::WhiteBarsFade => 0x13,
            Transition::GridSquares => 0x14,
            Transition::AngledWipes => 0x15,
            Transition::Mugshot => 0x16,
        }
    }
}

/// The `TRANSITION_TYPE_*` the map's own state answers with
/// (`GetBattleTransitionTypeByMap`, `src/battle_setup.c:517-540`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Normal,
    Cave,
    Flash,
    Water,
}

/// `GetBattleTransitionTypeByMap`: the flash level first (a darkened cave),
/// then surfable water, then the map's own type — `MAP_TYPE_UNDERGROUND` is
/// the cave class (forests, caves, the tunnels), `MAP_TYPE_UNDERWATER` the
/// water one; everything else is normal.
pub fn kind_for_map(map_type: &str, flash_level: u8, surfing: bool) -> Kind {
    if flash_level > 0 {
        return Kind::Flash;
    }
    if surfing {
        return Kind::Water;
    }
    match map_type {
        "MAP_TYPE_UNDERGROUND" => Kind::Cave,
        "MAP_TYPE_UNDERWATER" => Kind::Water,
        _ => Kind::Normal,
    }
}

/// `sBattleTransitionTable_Wild` (`src/battle_setup.c:87-93`).
pub fn wild_transition(kind: Kind, enemy_level: u8, player_party_level_sum: u32) -> Transition {
    let row = match kind {
        Kind::Normal => [Transition::Slice, Transition::WhiteBarsFade],
        Kind::Cave => [Transition::ClockwiseWipe, Transition::GridSquares],
        Kind::Flash => [Transition::Blur, Transition::GridSquares],
        Kind::Water => [Transition::Wave, Transition::Ripple],
    };
    // `if (enemyLevel < playerLevel) return row[0];` — the ROM compares the
    // enemy's level against the *sum* of the player's party levels
    // (`GetSumOfPlayerPartyLevel(1)`, :542-559).
    if (enemy_level as u32) < player_party_level_sum {
        row[0]
    } else {
        row[1]
    }
}

/// `sBattleTransitionTable_Trainer` (`src/battle_setup.c:95-101`).
pub fn trainer_transition(kind: Kind, enemy_level: u8, player_party_level_sum: u32) -> Transition {
    let row = match kind {
        Kind::Normal => [Transition::PokeballsTrail, Transition::AngledWipes],
        Kind::Cave => [Transition::Shuffle, Transition::BigPokeball],
        Kind::Flash => [Transition::Blur, Transition::GridSquares],
        Kind::Water => [Transition::Swirl, Transition::Ripple],
    };
    if (enemy_level as u32) < player_party_level_sum {
        row[0]
    } else {
        row[1]
    }
}

/// The `B_TRANSITION_SLICE` body's own clock (`Slice_Init` + `Slice_Main`,
/// `src/battle_transition.c:2298-2360`): `tEffectX` advances by `tSpeed >> 8`
/// every frame, `tSpeed` grows by `tAccel` (capped at `0xFFF`) and `tAccel`
/// doubles (capped at 128) — an accelerating push that ends at the screen's
/// width. `HBlankCB_Slice` scrolls the odd rows right and the even rows left
/// by exactly that much.
///
/// **What the screen shows is one frame behind `Slice_Main`** (M1012,
/// `docs/regression-m1012` §1.2): `Slice_Main` writes
/// `gScanlineEffectRegBuffers[0]`, and `VBlankCB_Slice`'s
/// `DmaCopy16(3, buffers[0], buffers[1], DISPLAY_HEIGHT * 4)` is what hands
/// those rows to the HBlank callback and to the `WIN0H` DMA — so the row a
/// Main computes is displayed on the frame *after* it, and `Slice_Init`'s own
/// direct writes (`buffers[1][i] = cameraX`, `buffers[1][i + DISPLAY_HEIGHT] =
/// DISPLAY_WIDTH`) are what its frame shows. `Slice_End` runs on the same
/// frame the 37th Main reaches `DISPLAY_WIDTH`, so the frame after it is the
/// last one: every window is empty and the screen is black.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SliceState {
    /// `tEffectX` as the *screen* shows it this frame.
    pub effect_x: i32,
    /// …and the frame before's, which is what screen row 0's `WIN0H` still
    /// holds (the HBlank DMA's last transfer was the row-159 window of that
    /// frame): `row0_window` reads it.
    prev_x: i32,
    /// `Slice_Main`'s own `tEffectX`: the frame being computed, one ahead of
    /// the screen.
    main_x: i32,
    speed: i32,
    accel: i32,
    /// 0 = the body's first frame (`Slice_Init` + `Slice_Main` #1), 1 = the
    /// Main loop, 3 = the End (the last Main's rows still up).
    state: u8,
    /// Frames the End's rows have been up for (the ROM spends two).
    end_frames: u8,
}

impl SliceState {
    /// `Slice_Init`: `tSpeed = 1 << 8`, `tAccel = 1`.
    pub fn new() -> Self {
        Self {
            effect_x: 0,
            prev_x: 0,
            main_x: 0,
            speed: 1 << 8,
            accel: 1,
            state: 0,
            end_frames: 0,
        }
    }

    /// One frame of the body, stepped once a frame from the frame
    /// `Transition_StartMain` creates the task on — the ROM's own order:
    ///
    /// * the creation frame: the task has priority 0 and `InsertTask` puts it
    ///   *ahead* of the running one, so `RunTasks` never reaches it;
    /// * the next frame: `Slice_Init` *and* `Slice_Main` #1 (the `while` loop
    ///   in `Task_Slice` runs both), which is the frame the Init's rows are on
    ///   screen — the field's own rows;
    /// * then one `Slice_Main` a frame, each displayed on the frame after it;
    /// * and the frame after Main #37 (`tEffectX >= DISPLAY_WIDTH`, the same
    ///   frame `Slice_End`'s `FadeScreenBlack` runs on) is the last: it shows
    ///   that Main's rows, all of its windows empty.
    ///
    /// `true` on that last frame.
    pub fn step(&mut self, screen_width: i32) -> bool {
        match self.state {
            // `Slice_Init` + `Slice_Main` #1, both on the body's first frame
            // (`Task_Slice`'s `while` loop runs the two back to back) — and
            // their rows are the first the window step sees: the ROM's own
            // first effect frame is the frame right after the hand-over
            // (docs/regression-m1012 §1.2, measured on the ROM's frames).
            0 => {
                self.state = 1;
                self.main(screen_width);
                self.effect_x = self.main_x;
                false
            }
            _ => {
                if self.state == 3 {
                    // The last Main's rows (every window empty = the all-black
                    // frame, plus `Slice_End`'s own fade) stay up for two
                    // frames before `Transition_WaitForMain` hands the frame to
                    // the battle.
                    self.end_frames += 1;
                    return self.end_frames > 1;
                }
                if self.main_x >= screen_width {
                    // The last Main's rows (every window empty = the all-black
                    // frame) stay up for two frames: `Slice_End`'s own frame
                    // and the hand-over frame the chain sees it gone on.
                    self.state = 3;
                    return false;
                }
                self.prev_x = self.effect_x;
                self.main(screen_width);
                self.effect_x = self.main_x;
                false
            }
        }
    }

    /// `Slice_Main`'s own body: `tEffectX += tSpeed >> 8` (capped at the
    /// screen's width), then the speed and its accel.
    fn main(&mut self, screen_width: i32) {
        self.main_x += self.speed >> 8;
        if self.main_x > screen_width {
            self.main_x = screen_width;
        }
        if self.speed <= 0xFFF {
            self.speed += self.accel;
        }
        if self.accel < 128 {
            self.accel <<= 1;
        }
    }

    /// Screen row 0's window: the HBlank DMA's last transfer of the frame
    /// before was that frame's row-159 window, `DISPLAY_WIDTH - tEffectX`.
    /// `winIn = WIN0_WIN0_ALL`, `winOut = 0`, so the row shows content inside
    /// `[0, row0_window)` and the backdrop outside it — measured at 0 px
    /// against the ROM over the body's 37 frames (M1012 §1.3).
    pub fn row0_window(&self, screen_width: i32) -> i32 {
        screen_width - self.prev_x
    }

    /// Screen row 0's `BG1/2/3HOFS`: the ROM's row 0 comes out as
    /// `DISPLAY_WIDTH - tEffectX` of the *current* frame (M1012 §1.3, an exact
    /// fit over the whole body; the mechanism is not identified — see §5).
    pub fn row0_scroll(&self, screen_width: i32) -> i32 {
        screen_width - self.effect_x
    }
}

const WIPE_WIDTH: i32 = 240;
const WIPE_HEIGHT: i32 = 160;
/// `gScanlineEffectRegBuffers`' own rows the wipe writes: the ROM's array is
/// `[2][0x3C0]`, and `ClockwiseWipe_Bottom`'s sweep reaches row 160.
const WIPE_ROWS: usize = 161;
/// The ROM's sweeps run at most a few hundred steps; this guard only keeps a
/// porting mistake from spinning the field loop forever.
const WIPE_SWEEP_LIMIT: usize = 0x1000;

/// `WIN_RANGE` / `WIN_RANGE2` (`include/gba/io_reg.h:582`).
fn win_range(start: i32, end: i32) -> u16 {
    (((start << 8) | (end & 0xFF)) & 0xFFFF) as u16
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WipeState {
    Init,
    TopRight,
    Right,
    Bottom,
    Left,
    TopLeft,
    End,
}

/// `B_TRANSITION_CLOCKWISE_WIPE` (M727): `Task_ClockwiseWipe`'s own clock, its
/// scanline window buffers, and the black span they paint.
///
/// `ClockwiseWipe_Init` seeds the horizontal window off-screen; each of
/// `TopRight` / `Right` / `Bottom` / `Left` / `TopLeft` then runs one full
/// `InitBlackWipe` + `UpdateBlackWipe` sweep per frame, writing the swept
/// scanline's window into `gScanlineEffectRegBuffers[0]` while
/// `tWipeEndX` / `tWipeEndY` step outward, so the sweep's end turns clockwise
/// around the screen. The VBlank handler copies that buffer to `[1]` and
/// HBlank-DMAs it into `REG_WIN0H`, one value per scanline; the transition
/// keeps every layer hidden inside the window (`winIn = 0`,
/// `winOut = WINOUT_WIN01_ALL`), so the window's own pixels read as the black
/// backdrop — the field is wiped black from the centre outward.
///
/// `WIN_RANGE(X1, X2)` decodes as GBATEK's window: it covers `[X1, X2)` (`X2`
/// is "rightmost coordinate of window, plus 1"), `X1 > X2` is
/// hardware-repaired to `X2 = 240` (the right edge), and the all-zero pair
/// shows nothing. `ClockwiseWipe_Left` / `_TopLeft` write those inverted pairs
/// on purpose once the sweep reaches the last quadrant — which is why the
/// ROM's own comment there says that stretch "will not be displayed": the
/// black region grows through the first three quadrants, then holds until
/// `ClockwiseWipe_End`'s `FadeScreenBlack` drops the screen to black for the
/// battle.
/// `InitBlackWipe` / `UpdateBlackWipe` (`src/battle_transition.c:2952-3040`):
/// the cursor the clockwise wipe and the angled wipes both sweep with — a line
/// from `(curr_x, curr_y)` to `(end_x, end_y)` whose two axes step in the
/// ratio of their distances (`tWipeTemp` carries the fraction).
#[derive(Clone, Copy)]
struct BlackWipeCursor {
    /// `tWipeCurrX` / `tWipeCurrY`.
    curr_x: i32,
    curr_y: i32,
    /// `tWipeEndX` / `tWipeEndY`.
    end_x: i32,
    end_y: i32,
    /// `tWipeXMove` / `tWipeYMove` / `tWipeXDist` / `tWipeYDist` / `tWipeTemp`.
    x_move: i32,
    y_move: i32,
    x_dist: i32,
    y_dist: i32,
    temp: i32,
}

impl BlackWipeCursor {
    fn new(end_x: i32) -> Self {
        Self {
            curr_x: 0,
            curr_y: 0,
            end_x,
            end_y: 0,
            x_move: 0,
            y_move: 0,
            x_dist: 0,
            y_dist: 0,
            temp: 0,
        }
    }

    /// `InitBlackWipe`: aim the cursor at `(end_x, end_y)` and set up the
    /// fractional stepping.
    fn init(&mut self, start_x: i32, start_y: i32, end_x: i32, end_y: i32, step: i32) {
        self.curr_x = start_x;
        self.curr_y = start_y;
        self.end_x = end_x;
        self.end_y = end_y;
        self.x_move = step;
        self.y_move = step;
        self.x_dist = end_x - start_x;
        if self.x_dist < 0 {
            self.x_dist = -self.x_dist;
            self.x_move = -step;
        }
        self.y_dist = end_y - start_y;
        if self.y_dist < 0 {
            self.y_dist = -self.y_dist;
            self.y_move = -step;
        }
        self.temp = 0;
    }

    /// `UpdateBlackWipe`: one cursor step, `true` once both axes reached
    /// their end (the axes' fractional `tWipeTemp` carry keeps the cursor on
    /// the line between the two ends).
    fn update(&mut self, x_exact: bool, y_exact: bool) -> bool {
        if self.x_dist > self.y_dist {
            self.curr_x += self.x_move;
            self.temp += self.y_dist;
            if self.temp > self.x_dist {
                self.curr_y += self.y_move;
                self.temp -= self.x_dist;
            }
        } else {
            self.curr_y += self.y_move;
            self.temp += self.x_dist;
            if self.temp > self.y_dist {
                self.curr_x += self.x_move;
                self.temp -= self.y_dist;
            }
        }
        let mut finished = 0;
        if (self.x_move > 0 && self.curr_x >= self.end_x)
            || (self.x_move < 0 && self.curr_x <= self.end_x)
        {
            finished += 1;
            if x_exact {
                self.curr_x = self.end_x;
            }
        }
        if (self.y_move > 0 && self.curr_y >= self.end_y)
            || (self.y_move < 0 && self.curr_y <= self.end_y)
        {
            finished += 1;
            if y_exact {
                self.curr_y = self.end_y;
            }
        }
        finished == 2
    }
}

pub struct ClockwiseWipeState {
    /// `gScanlineEffectRegBuffers[0]`: the windows this frame's sweep painted.
    work: [u16; WIPE_ROWS],
    /// `gScanlineEffectRegBuffers[1]`: the VBlank copy the scanlines read.
    scan: [u16; WIPE_ROWS],
    state: WipeState,
    /// `tWipeCurrX` … `tWipeTemp`: this state's own black-wipe cursor.
    cursor: BlackWipeCursor,
    fade_black: bool,
}

impl ClockwiseWipeState {
    pub fn new() -> Self {
        Self {
            work: [0; WIPE_ROWS],
            scan: [win_range(WIPE_WIDTH + 3, WIPE_WIDTH + 4); WIPE_ROWS],
            state: WipeState::Init,
            cursor: BlackWipeCursor::new(
                // `ClockwiseWipe_Init`'s `tWipeEndX = DISPLAY_WIDTH / 2`.
                WIPE_WIDTH / 2,
            ),
            fade_black: false,
        }
    }

    /// One frame of `Task_ClockwiseWipe`; `true` on the frame
    /// `ClockwiseWipe_End` runs (`FadeScreenBlack` and the battle behind it).
    pub fn step(&mut self) -> bool {
        let done = match self.state {
            // `while (sClockwiseWipe_Funcs[tState](&task))`: `Init` returns
            // TRUE, so the first frame falls straight into `TopRight`.
            WipeState::Init => {
                self.state = WipeState::TopRight;
                self.top_right();
                false
            }
            WipeState::TopRight => {
                self.top_right();
                false
            }
            WipeState::Right => {
                self.right();
                false
            }
            WipeState::Bottom => {
                self.bottom();
                false
            }
            WipeState::Left => {
                self.left();
                false
            }
            WipeState::TopLeft => {
                self.top_left();
                false
            }
            WipeState::End => {
                self.fade_black = true;
                true
            }
        };
        if !done {
            // `VBlankCB_ClockwiseWipe`'s `DmaCopy16(… buffers[0] → buffers[1])`:
            // the scanlines read the copy.
            self.scan.copy_from_slice(&self.work);
        }
        done
    }

    /// `sClockwiseWipe_Funcs`' index, for the debug protocol.
    pub fn phase(&self) -> u8 {
        match self.state {
            WipeState::Init => 0,
            WipeState::TopRight => 1,
            WipeState::Right => 2,
            WipeState::Bottom => 3,
            WipeState::Left => 4,
            WipeState::TopLeft => 5,
            WipeState::End => 6,
        }
    }

    /// The black span `[x1, x2)` on scanline `y`: the window's own pixels,
    /// which the transition shows as the backdrop. `None` when the scanline
    /// holds no window at all.
    ///
    /// The same one-row lag `AngledWipesState::visible` carries: the buffer row
    /// `y` is DMA'd into `REG_WIN0H` in the HBlank *after* scanline `y` was
    /// drawn (`VBlankCB_ClockwiseWipe`, `src/battle_transition.c:1399-1400`),
    /// so screen row `y` shows buffer row `y - 1`, and row 0 shows buffer row 0
    /// — this body's VBlank callback prefetches it by hand
    /// (`SetGpuReg(REG_OFFSET_WIN0H, gScanlineEffectRegBuffers[1][0])`), which
    /// is what the ROM's own comment on the same DMA setup spells out
    /// (`ScanlineEffect_SetParams`, `src/scanline_effect.c:50-67`: "the first
    /// DMA transfer occurs in HBlank *after* the first scanline is drawn").
    /// Measured on the ROM's own frames (M1008): predicting every row's black
    /// span from buffer row `y - 1` leaves 246 mismatched pixels over 24 frames
    /// (0.027 %), from row `y` 2576 (0.280 %), from row `y + 1` 6767.
    pub fn black_span(&self, y: usize) -> Option<(i32, i32)> {
        window_span(*self.scan.get(y.saturating_sub(1))?)
    }

    /// `do { …write… } while (!UpdateBlackWipe(…))` — the form `TopRight`,
    /// `Bottom` and `TopLeft` use: the write comes first, the step last.
    fn sweep_write_first(&mut self, mut write: impl FnMut(&mut Self)) {
        let mut guard = 0;
        loop {
            write(self);
            guard += 1;
            if self.cursor.update(true, true) || guard >= WIPE_SWEEP_LIMIT {
                break;
            }
        }
    }

    /// `while (TRUE) { …write…; if (finished) break; finished = Update(…); }`
    /// — the form `Right` and `Left` use: they write once more after the step
    /// that finished the sweep.
    fn sweep_update_last(&mut self, mut write: impl FnMut(&mut Self)) {
        let mut finished = false;
        let mut guard = 0;
        loop {
            write(self);
            if finished || guard >= WIPE_SWEEP_LIMIT {
                break;
            }
            guard += 1;
            finished = self.cursor.update(true, true);
        }
    }

    fn write_row(&mut self, start: i32, end: i32) {
        let y = self.cursor.curr_y as usize;
        self.work[y] = win_range(start, end);
    }

    /// `ClockwiseWipe_TopRight`: sweep from the centre to `(tWipeEndX, 0)`,
    /// black from the centre line rightward to the cursor.
    fn top_right(&mut self) {
        self.cursor.init(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, self.cursor.end_x, 0, 1);
        self.sweep_write_first(|s| s.write_row(WIPE_WIDTH / 2, s.cursor.curr_x + 1));
        self.cursor.end_x += 32;
        if self.cursor.end_x >= WIPE_WIDTH {
            self.cursor.end_y = 0;
            self.state = WipeState::Right;
        }
    }

    /// `ClockwiseWipe_Right`: sweep from the centre to `(240, tWipeEndY)`;
    /// while the target is above the middle the black runs from the centre to
    /// the cursor, past it from the cursor to the right edge.
    fn right(&mut self) {
        self.cursor.init(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, WIPE_WIDTH, self.cursor.end_y, 1);
        let mut start = 0;
        let mut end = 0;
        self.sweep_update_last(|s| {
            start = WIPE_WIDTH / 2;
            end = s.cursor.curr_x + 1;
            if s.cursor.end_y >= WIPE_HEIGHT / 2 {
                start = s.cursor.curr_x;
                end = WIPE_WIDTH;
            }
            s.write_row(start, end);
        });
        self.cursor.end_y += 16;
        if self.cursor.end_y >= WIPE_HEIGHT {
            self.cursor.end_x = WIPE_WIDTH;
            self.state = WipeState::Bottom;
        } else {
            // The rows below the sweep take the last window too.
            while self.cursor.curr_y < self.cursor.end_y {
                self.cursor.curr_y += 1;
                self.write_row(start, end);
            }
        }
    }

    /// `ClockwiseWipe_Bottom`: sweep from the centre to `(tWipeEndX, 160)`,
    /// black from the cursor to the right edge.
    fn bottom(&mut self) {
        self.cursor.init(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, self.cursor.end_x, WIPE_HEIGHT, 1);
        self.sweep_write_first(|s| s.write_row(s.cursor.curr_x, WIPE_WIDTH));
        self.cursor.end_x -= 32;
        if self.cursor.end_x <= 0 {
            self.cursor.end_y = WIPE_HEIGHT;
            self.state = WipeState::Left;
        }
    }

    /// `ClockwiseWipe_Left`: sweep from the centre to `(0, tWipeEndY)`, black
    /// from the cursor to the right edge. Once the target is in the top half
    /// the pair goes inverted (`start = 120, end = cursor`), which the
    /// hardware repairs to "the right half" — the ROM's own not-displayed
    /// stretch.
    fn left(&mut self) {
        self.cursor.init(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, 0, self.cursor.end_y, 1);
        let mut start = 0;
        let mut end = 0;
        self.sweep_update_last(|s| {
            end = (s.work[s.cursor.curr_y as usize] & 0xFF) as i32;
            start = s.cursor.curr_x;
            if s.cursor.end_y <= WIPE_HEIGHT / 2 {
                start = WIPE_WIDTH / 2;
                end = s.cursor.curr_x;
            }
            s.write_row(start, end);
        });
        self.cursor.end_y -= 16;
        if self.cursor.end_y <= 0 {
            self.cursor.end_x = 0;
            self.state = WipeState::TopLeft;
        } else {
            // The rows above the sweep take the last window too.
            while self.cursor.curr_y > self.cursor.end_y {
                self.cursor.curr_y -= 1;
                self.write_row(start, end);
            }
        }
    }

    /// `ClockwiseWipe_TopLeft`: sweep from the centre to `(tWipeEndX, 0)`;
    /// while the cursor is left of the centre the pair is inverted (the right
    /// half), and once it crosses, the whole row.
    fn top_left(&mut self) {
        self.cursor.init(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, self.cursor.end_x, 0, 1);
        self.sweep_write_first(|s| {
            let mut start = WIPE_WIDTH / 2;
            let mut end = s.cursor.curr_x;
            if s.cursor.curr_x >= WIPE_WIDTH / 2 {
                start = 0;
                end = WIPE_WIDTH;
            }
            s.write_row(start, end);
        });
        self.cursor.end_x += 32;
        if self.cursor.curr_x > WIPE_WIDTH / 2 {
            self.state = WipeState::End;
        }
    }

    /// `FadeScreenBlack` has run: `winOut`/the backdrop are black for the
    /// battle behind the fade.
    pub fn faded_black(&self) -> bool {
        self.fade_black
    }
}

/// Decode one `WIN_RANGE(X1, X2)` pair into the pixels it covers, `[x1, x2)`,
/// as GBATEK reads the register: `X2` is "rightmost coordinate of window,
/// plus 1", "Garbage values of X2>240 or X1>X2 are interpreted as X2=240", and
/// the all-zero pair shows nothing.
fn window_span(value: u16) -> Option<(i32, i32)> {
    let x1 = (value >> 8) as i32;
    let mut x2 = (value & 0xFF) as i32;
    if x1 > x2 {
        x2 = WIPE_WIDTH;
    }
    if x1 >= WIPE_WIDTH || x2 <= x1 {
        return None;
    }
    Some((x1, x2.min(WIPE_WIDTH)))
}

/// `Task_AngledWipes`' own length: seven sweeps of a 160-to-240-step line at
/// `AngledWipes_DoWipe`'s sixteen cursor steps a frame, plus the one-frame
/// pause `AngledWipes_StartNext` leaves between them.
pub const ANGLED_WIPE_FRAMES: usize = 76;

/// `NUM_ANGLED_WIPES` (`src/battle_transition.c:439`): seven sweeps.
pub const ANGLED_WIPES: usize = 7;

/// `sAngledWipes_MoveData` (`:441-451`): each sweep's own line
/// `(start_x, start_y, end_x, end_y)` and its direction — 0 closes every
/// scanline's window from the left, 1 from the right.
const ANGLED_WIPE_DATA: [(i32, i32, i32, i32, i32); ANGLED_WIPES] = [
    (56, 0, 0, 160, 0),
    (104, 160, 240, 88, 1),
    (240, 72, 56, 0, 1),
    (0, 32, 144, 160, 0),
    (144, 160, 184, 0, 1),
    (56, 0, 168, 160, 0),
    (168, 160, 48, 0, 1),
];

/// `sAngledWipes_EndDelays` (`:453`): the pause after each sweep (the last
/// entry is never read — the seventh sweep ends the transition).
const ANGLED_WIPE_DELAYS: [i32; ANGLED_WIPES] = [1, 1, 1, 1, 1, 1, 0];

/// `B_TRANSITION_ANGLED_WIPES` (`Task_AngledWipes`, `:2639-2745`): seven
/// diagonal sweeps, each one *narrowing* every scanline's own window from its
/// side (`AngledWipes_DoWipe`: `left = max(left, tWipeCurrX)` when moving down,
/// `right = min(right, tWipeCurrX)` moving up) — the field is what is left
/// inside the windows and everything outside them reads as the backdrop, so
/// the screen is wiped away in angled slivers.
pub struct AngledWipesState {
    /// `gScanlineEffectRegBuffers[1]`: the rows' *visible* windows — the
    /// opposite of the clockwise wipe's, since `AngledWipes_Init` sets
    /// `winIn = WININ_WIN0_ALL` and `winOut = 0`.
    windows: [u16; WIPE_ROWS],
    cursor: BlackWipeCursor,
    /// `tWipeId`: which of the seven sweeps is up.
    wipe_id: usize,
    /// `tDir`.
    dir: i32,
    /// `tDelay`: the pause between sweeps.
    delay: i32,
    /// `sAngledWipes_Funcs`' index.
    state: u8,
}

impl AngledWipesState {
    pub fn new() -> Self {
        Self {
            windows: [win_range(0, WIPE_WIDTH); WIPE_ROWS],
            cursor: BlackWipeCursor::new(0),
            wipe_id: 0,
            dir: 0,
            delay: 0,
            state: 0,
        }
    }

    /// One frame of `Task_AngledWipes`; `true` on the frame `AngledWipes_TryEnd`
    /// runs out of sweeps and `FadeScreenBlack`s the screen.
    pub fn step(&mut self) -> bool {
        loop {
            match self.state {
                // `AngledWipes_Init` returns TRUE, so the frame falls through.
                0 => {
                    self.windows = [win_range(0, WIPE_WIDTH); WIPE_ROWS];
                    self.state = 1;
                }
                // `AngledWipes_SetWipeData`.
                1 => {
                    let d = ANGLED_WIPE_DATA[self.wipe_id];
                    self.cursor.init(d.0, d.1, d.2, d.3, 1);
                    self.dir = d.4;
                    self.state = 2;
                }
                // `AngledWipes_DoWipe`: sixteen cursor steps a frame.
                2 => {
                    self.do_wipe();
                    return false;
                }
                // `AngledWipes_TryEnd`.
                3 => {
                    if self.wipe_id + 1 < ANGLED_WIPES {
                        self.wipe_id += 1;
                        self.delay = ANGLED_WIPE_DELAYS[self.wipe_id - 1];
                        self.state = 4;
                    } else {
                        return true;
                    }
                }
                // `AngledWipes_StartNext`.
                _ => {
                    self.delay -= 1;
                    if self.delay == 0 {
                        self.state = 1;
                    } else {
                        return false;
                    }
                }
            }
        }
    }

    /// `AngledWipes_DoWipe`'s own loop: at most sixteen steps, each writing
    /// the cursor's row before the step that may finish the sweep.
    fn do_wipe(&mut self) {
        let mut finished = false;
        for _ in 0..16 {
            let row = self.cursor.curr_y as usize;
            let mut left = (self.windows[row] >> 8) as i32;
            let mut right = (self.windows[row] & 0xFF) as i32;
            if self.dir == 0 {
                // Moving down: the row's window closes from the left.
                if left < self.cursor.curr_x {
                    left = self.cursor.curr_x;
                }
                if left > right {
                    left = right;
                }
            } else {
                // Moving up: from the right.
                if right > self.cursor.curr_x {
                    right = self.cursor.curr_x;
                }
                if right <= left {
                    right = left;
                }
            }
            self.windows[row] = win_range(left, right);
            if finished {
                self.state = 3;
                break;
            }
            finished = self.cursor.update(true, true);
        }
    }

    /// `sAngledWipes_Funcs`' index, for the debug protocol.
    pub fn phase(&self) -> u8 {
        self.state
    }

    /// Which sweep is up (`tWipeId`).
    pub fn wipe(&self) -> usize {
        self.wipe_id
    }

    /// The visible span `[x1, x2)` on scanline `y` — the port blackens the
    /// pixels outside it. `None` when the row's window is empty.
    ///
    /// `VBlankCB_AngledWipes` DMAs the buffer to `REG_WIN0H` during the HBlank
    /// of the scanline whose index it carries, i.e. *after* that line has been
    /// drawn — so buffer row `y` masks screen row `y + 1` and the screen's
    /// first row keeps the buffer's own first value (the same one-row lag
    /// `WhiteBarsFadeState::lighten` was measured with, docs/regression-m1006
    /// §2.3). Measured off the ROM's own frames here: the wipe's closing edge
    /// moves one pixel every three rows, and the pre-M1007 port — reading row
    /// `y` for row `y` — ran that edge one row's worth of x ahead on every
    /// row, which is the one-pixel-every-three-rows residue the trainer scene's
    /// body frames showed (docs/regression-m1007 §2.2).
    pub fn visible(&self, y: usize) -> Option<(i32, i32)> {
        window_span(*self.windows.get(y.saturating_sub(1))?)
    }
}

/// `Task_WhiteBarsFade`'s own length: the `Init` and `StartBars` frames, the
/// `wait` phase (the slowest bar is the delay-15 one, and a bar needs 22 frames
/// of `sFade += 192` to reach `16 << 8`), the `BlendToBlack` switch and the
/// eleven `End` frames of `counter += 480` before `bldY` passes 16.
pub const WHITE_BARS_FADE_FRAMES: usize = 51;

/// `NUM_WHITE_BARS` / `WHITE_BAR_HEIGHT` / `sWhiteBarsFade_StartDelays` /
/// `FADE_TARGET` (`src/battle_transition.c:419-422`, `:2400`).
pub const WHITE_BARS: usize = 6;
const WHITE_BAR_HEIGHT: i32 = 1 + WIPE_HEIGHT / WHITE_BARS as i32;
const WHITE_BAR_DELAYS: [i32; WHITE_BARS] = [0, 9, 15, 6, 12, 3];
const WHITE_BAR_FADE_TARGET: u16 = 16 << 8;

/// One of the six bars `WhiteBarsFade_StartBars` lays over the screen
/// (`SpriteCB_WhiteBarFade`, `src/battle_transition.c:2540-2580`).
#[derive(Clone, Copy)]
struct WhiteBar {
    /// `sprite->y`: the bar's own first scanline.
    y: i32,
    /// `sprite->x`: 240 down to 0, twenty-four a frame.
    x: i32,
    /// `sprite->sFade`: the brightness the bar hands its rows.
    fade: u16,
    delay: i32,
    /// `sIsMainSprite`: the last bar, which keeps the VBlank copy alive and
    /// waits for the others before it goes.
    main: bool,
    finished: bool,
    active: bool,
}

/// `B_TRANSITION_WHITE_BARS_FADE` (`Task_WhiteBarsFade`, `:2415-2475`) — the
/// wild NORMAL row's *second* body, the one a wild mon at or above the lead's
/// level gets. Six 27-pixel bars sweep leftward across the screen; each lights
/// its own rows toward white (`BLDCNT_EFFECT_LIGHTEN` with the per-scanline
/// `BLDY` the HBlank callback feeds), staggered by their own delays; when the
/// last bar is gone the whole palette is blended to white and then darkened to
/// black for the battle.
pub struct WhiteBarsFadeState {
    bars: [WhiteBar; WHITE_BARS],
    /// `gScanlineEffectRegBuffers[1][i]`: this row's `BLDY` (0..=16).
    bldy: [u8; WIPE_ROWS],
    /// `sTransitionData->counter`: the bars destroyed, then the darkening
    /// ramp's own accumulator.
    counter: u32,
    /// `sTransitionData->bldY` under `BLDCNT_EFFECT_DARKEN`, 0..=16.
    darken: u8,
    /// `sWhiteBarsFade_Funcs`' index.
    state: u8,
}

impl WhiteBarsFadeState {
    pub fn new() -> Self {
        Self {
            bars: [WhiteBar {
                y: 0,
                x: 0,
                fade: 0,
                delay: 0,
                main: false,
                finished: false,
                active: false,
            }; WHITE_BARS],
            bldy: [0; WIPE_ROWS],
            counter: 0,
            darken: 0,
            state: 0,
        }
    }

    /// One frame of `Task_WhiteBarsFade`; `true` on the frame
    /// `WhiteBarsFade_End` reaches `FadeScreenBlack`.
    ///
    /// The ROM's own order inside a frame is `OverworldBasic`'s: the task first
    /// (`RunTasks`), the bars' sprite callbacks after it (`AnimateSprites`), and
    /// only then the VBlank that latches the palette and the `BLDY` registers —
    /// so what a frame *shows* is the state its predecessor's callbacks left.
    /// One `step` here is therefore the ROM's frame-worth of work: the state's
    /// own function, then one callback per bar. `WhiteBarsFade_StartBars`
    /// creates the sprites before `AnimateSprites` runs, so the bars take their
    /// first step on that same frame, and `WhiteBarsFade_WaitBars` reads
    /// `counter` before the current frame's callbacks can raise it.
    pub fn step(&mut self) -> bool {
        match self.state {
            // `WhiteBarsFade_Init`: `BLDCNT_EFFECT_LIGHTEN`, `BLDY = 0`.
            0 => {
                self.bldy = [0; WIPE_ROWS];
                self.state = 1;
                false
            }
            // `WhiteBarsFade_StartBars`.
            1 => {
                for (i, bar) in self.bars.iter_mut().enumerate() {
                    bar.y = i as i32 * WHITE_BAR_HEIGHT;
                    bar.x = WIPE_WIDTH;
                    bar.fade = 0;
                    bar.delay = WHITE_BAR_DELAYS[i];
                    bar.main = i + 1 == WHITE_BARS;
                    bar.finished = false;
                    bar.active = true;
                }
                self.state = 2;
                self.tick_bars();
                false
            }
            // `WhiteBarsFade_WaitBars`.
            2 => {
                if self.counter >= WHITE_BARS as u32 {
                    // `BlendPalettes(PALETTES_ALL, 16, RGB_WHITE)`.
                    self.state = 3;
                    return false;
                }
                self.tick_bars();
                false
            }
            // `WhiteBarsFade_BlendToBlack`: the lighten gives way to a darken.
            3 => {
                self.counter = 0;
                self.darken = 0;
                self.state = 4;
                false
            }
            // `WhiteBarsFade_End`: `bldY` climbs 480/256 a frame until it is
            // past 16, then `FadeScreenBlack`.
            _ => {
                self.counter += 480;
                self.darken = (self.counter >> 8) as u8;
                self.darken > 16
            }
        }
    }

    /// One `AnimateSprites` pass: every live bar's callback
    /// (`SpriteCB_WhiteBarFade`).
    fn tick_bars(&mut self) {
        for i in 0..WHITE_BARS {
            let (bar, counter) = (&mut self.bars[i], &mut self.counter);
            let bldy = &mut self.bldy;
            step_white_bar(bar, bldy, counter);
        }
    }

    /// `sWhiteBarsFade_Funcs`' index, for the debug protocol.
    pub fn phase(&self) -> u8 {
        self.state
    }

    /// The row's own lightening, 0..=16 (`BLDY` under `BLDCNT_EFFECT_LIGHTEN`)
    /// — full white once the bars are gone and the palette blend has run.
    ///
    /// `HBlankCB_WhiteBarsFade` writes `REG_BLDY` *at* the scanline it is called
    /// on, i.e. after that line has already been drawn, so the row a bar's
    /// value reaches is the **next** one: the buffer's rows `[y, y + 27)` light
    /// the screen's rows `[y + 1, y + 28)`, and the screen's first row carries
    /// the buffer's own first value (VCOUNT's HBlank sequence has no line −1 to
    /// leave it the other one). Measured off the ROM's own frames: the six
    /// onsets sit on screen rows 0..27 / 28..54 / 55..81 / 82..108 / 109..135 /
    /// 136..159 with the bars' delays 0/9/15/6/12/3 (docs/regression-m1006 §2).
    pub fn lighten(&self, y: usize) -> u8 {
        if self.state >= 3 {
            return 16;
        }
        let row = y.saturating_sub(1);
        self.bldy.get(row).copied().unwrap_or(0).min(16)
    }

    /// The screen-wide darkening of `WhiteBarsFade_End`, 0..=16.
    pub fn darkness(&self) -> u8 {
        self.darken.min(16)
    }
}

/// `SpriteCB_WhiteBarFade`: one bar's own frame.
fn step_white_bar(bar: &mut WhiteBar, bldy: &mut [u8; WIPE_ROWS], counter: &mut u32) {
    if !bar.active {
        return;
    }
    if bar.delay > 0 {
        bar.delay -= 1;
        return;
    }
    // The bar hands its own rows its brightness (the ROM also narrows their
    // window to hide BG0 inside it — the port has no separate layer for that).
    let width = if bar.main { WHITE_BAR_HEIGHT - 2 } else { WHITE_BAR_HEIGHT };
    for i in 0..width as usize {
        let row = bar.y as usize + i;
        if row < WIPE_ROWS {
            bldy[row] = (bar.fade >> 8) as u8;
        }
    }
    if bar.x == 0 && bar.fade == WHITE_BAR_FADE_TARGET {
        bar.finished = true;
    }
    bar.x -= 24;
    bar.fade += 192;
    if bar.x < 0 {
        bar.x = 0;
    }
    if bar.fade > WHITE_BAR_FADE_TARGET {
        bar.fade = WHITE_BAR_FADE_TARGET;
    }
    if bar.finished && (!bar.main || *counter > 4) {
        *counter += 1;
        bar.active = false;
    }
}

/// The grid square's own art (`graphics/battle_transitions/grid_square.png`):
/// fifteen 8x8 stages of the square shrinking away, RGBA as
/// `gen_battle_transitions.py` writes them (index 0 transparent, the square in
/// the Poké Ball palette's index 15).
pub const GRID_SQUARE: &[u8] =
    include_bytes!("../../../assets/battle_transitions/grid_square.bin");
pub const GRID_SQUARE_TILE: usize = 8 * 8 * 4;
/// The stage `GridSquares_Main` stops swapping art at (`tShrinkStage > 13`).
pub const GRID_SQUARE_STAGES: usize = 15;

/// `Task_GridSquares`' own length: `Init`, the fourteen art swaps (three frames
/// apart) and `GridSquares_End`'s sixteen-frame wait.
pub const GRID_SQUARES_FRAMES: usize = 56;

/// `B_TRANSITION_GRID_SQUARES` (`GridSquares_Init/Main/End`, `src/
/// battle_transition.c:2590-2630`) — the CAVE and FLASH rows' *second* body,
/// the one a wild mon at or above the lead's level gets in a cave. BG0's whole
/// tilemap is one tile (palette 15, the Poké Ball palette's black) and every
/// three frames that tile's art is swapped for the next stage of the shrinking
/// square; the field shows through its transparent parts until
/// `GridSquares_End` fades the screen black.
pub struct GridSquaresState {
    /// `tShrinkStage`: which stage the tile holds.
    stage: usize,
    delay: i32,
    /// `sGridSquares_Funcs`' index.
    state: u8,
}

impl GridSquaresState {
    pub fn new() -> Self {
        Self { stage: 0, delay: 0, state: 0 }
    }

    /// One frame of `Task_GridSquares`; `true` on the frame `GridSquares_End`
    /// reaches `FadeScreenBlack`.
    pub fn step(&mut self) -> bool {
        match self.state {
            // `GridSquares_Init`: the tilemap becomes one tile of stage 0.
            0 => {
                self.stage = 0;
                self.state = 1;
                false
            }
            // `GridSquares_Main`: every third frame the tile takes the next
            // stage, and past stage thirteen the end waits sixteen frames.
            1 => {
                if self.delay == 0 {
                    self.delay = 3;
                    self.stage += 1;
                    if self.stage > GRID_SQUARE_STAGES - 2 {
                        self.state = 2;
                        self.delay = 16;
                    }
                }
                self.delay -= 1;
                false
            }
            // `GridSquares_End`.
            _ => {
                self.delay -= 1;
                self.delay == 0
            }
        }
    }

    /// `sGridSquares_Funcs`' index, for the debug protocol.
    pub fn phase(&self) -> u8 {
        self.state
    }

    /// `tShrinkStage`.
    pub fn stage(&self) -> usize {
        self.stage
    }

    /// The 8x8 RGBA tile the whole screen is made of, this frame's stage.
    pub fn tile(&self) -> &'static [u8] {
        let at = self.stage.min(GRID_SQUARE_STAGES - 1) * GRID_SQUARE_TILE;
        &GRID_SQUARE[at..at + GRID_SQUARE_TILE]
    }
}

/// `Task_Wave`'s own length: `tX` climbs eight a frame from zero to the
/// screen's width, and the sine's own amplitude (forty) can hold the last rows
/// back a few frames.
pub const WAVE_FRAMES: usize = 35;

/// `Task_Ripple`'s own length: `Ripple_Main`'s forty-one frames before the
/// fade, then the palette fade's own steps (`BeginNormalPaletteFade(…, -8, 0,
/// 16, RGB_BLACK)`: `deltaY` ten, so two steps and the four-frame tail).
pub const RIPPLE_FRAMES: usize = 45;

/// `BeginNormalPaletteFade`'s own clock (`src/palette.c:151-175`, `:393-470`):
/// `deltaY` starts at two and a *negative* delay folds its own speed in
/// (`deltaY += -delay`, the delay then zero), a positive one waits that many
/// frames between steps, and once `y` reaches the target the fade runs another
/// four frames before it goes inactive.
#[derive(Clone, Copy)]
struct PaletteFade {
    y: u8,
    target: u8,
    delta: u8,
    delay: u8,
    delay_counter: u8,
    finishing: u8,
    active: bool,
}

impl PaletteFade {
    fn begin(delay: i32) -> Self {
        let mut delta = 2i32;
        let mut wait = 0u8;
        if delay < 0 {
            delta += -delay;
        } else {
            wait = delay as u8;
        }
        Self {
            y: 0,
            target: 16,
            delta: delta as u8,
            delay: wait,
            delay_counter: wait,
            finishing: 0,
            active: true,
        }
    }

    /// One frame of `UpdatePaletteFade`; `true` while the fade is running.
    fn step(&mut self) -> bool {
        if !self.active {
            return false;
        }
        if self.finishing > 0 {
            self.finishing += 1;
            if self.finishing >= 4 {
                self.active = false;
            }
            return self.active;
        }
        if self.delay_counter > 0 {
            self.delay_counter -= 1;
            return true;
        }
        self.delay_counter = self.delay;
        self.y = (self.y + self.delta).min(self.target);
        if self.y == self.target {
            self.finishing = 1;
        }
        true
    }

    fn level(&self) -> u8 {
        self.y
    }
}

/// `Task_Shuffle`'s own length: the palette fade's own steps
/// (`BeginNormalPaletteFade(…, 4, 0, 16, …)`: `deltaY` two every four frames).
pub const SHUFFLE_FRAMES: usize = 43;
/// `Task_Swirl`'s own length — the same fade.
pub const SWIRL_FRAMES: usize = 43;

/// `B_TRANSITION_SHUFFLE` (`Shuffle_Init/End`, `src/battle_transition.c:
/// 1560-1600`) — the trainer CAVE row's *first* body. Every scanline is
/// scrolled vertically by a fast sine (`Sin(sinVal / 256, amplitude)` with
/// `sinVal` stepping 4224 a row, and the amplitude growing 384 a frame) while
/// the palette fades to black (`BeginNormalPaletteFade(PALETTES_ALL, 4, 0, 16,
/// RGB_BLACK)`), which is what ends it.
pub struct ShuffleState {
    /// The rows' own vertical offsets.
    offsets: [i16; WIPE_ROWS],
    sin_val: u16,
    amplitude: u16,
    fade: PaletteFade,
}

impl ShuffleState {
    pub fn new() -> Self {
        Self {
            offsets: [0; WIPE_ROWS],
            sin_val: 0,
            amplitude: 0,
            fade: PaletteFade::begin(4),
        }
    }

    /// One frame of `Task_Shuffle`; `true` when the palette fade is over.
    pub fn step(&mut self) -> bool {
        let amplitude = (self.amplitude >> 8) as i32;
        let mut sin_val = self.sin_val;
        self.sin_val = self.sin_val.wrapping_add(4224);
        self.amplitude = self.amplitude.wrapping_add(384);
        for i in 0..WIPE_HEIGHT as usize {
            let index = (sin_val / 256) as u8;
            self.offsets[i] = crate::trig::sin_scaled(index, amplitude) as i16;
            sin_val = sin_val.wrapping_add(4224);
        }
        !self.fade.step()
    }

    /// The vertical offset scanline `y` is drawn with.
    ///
    /// `HBlankCB_Shuffle` writes `BG1VOFS`… from
    /// `gScanlineEffectRegBuffers[1][REG_VCOUNT]` in each scanline's HBlank
    /// (`src/battle_transition.c:874-881`), i.e. *after* that line was drawn
    /// (`src/scanline_effect.c:50-53`), so screen row `y ≥ 1` is drawn with
    /// buffer row `y - 1` — the same account `WhiteBarsFadeState`'s HBlank-fed
    /// `BLDY` was measured with (docs/regression-m1006 §2.3). Measured on the
    /// ROM's own frames (M1008) by predicting the whole frame from the field
    /// and the buffer (mean squared residual over 39 frames): 33.5 from row
    /// `y - 1`, 840.6 from row `y`, 1066.2 from row `y + 1`.
    ///
    /// Row 0 is not this callback's at all: it has no `VCOUNT == 227` preload
    /// (unlike `HBlankCB_WhiteBarsFade`, `:2517-2523`), so the register still
    /// holds the *field's* own buffered scroll value when the line starts.
    /// Measured (frames 111..150): row 0's content is the unscrolled field row
    /// (residual 4.0, against 1050 for this body's own row 0), so the port
    /// leaves row 0 alone.
    pub fn offset(&self, y: usize) -> i32 {
        if y == 0 {
            return 0;
        }
        self.offsets.get(y - 1).copied().unwrap_or(0) as i32
    }

    /// The palette fade's progress, 0..=16.
    pub fn fade(&self) -> u8 {
        self.fade.level()
    }
}

impl Default for ShuffleState {
    fn default() -> Self {
        Self::new()
    }
}

/// `B_TRANSITION_SWIRL` (`Swirl_Init/End`, `src/battle_transition.c:1600-1640`)
/// — the trainer WATER row's *first* body, the `Init`/`SetSinWave` pair the
/// port's own tables point at. Every scanline is scrolled *horizontally* by a
/// sine whose index advances four a frame and whose amplitude grows eight,
/// over `SetSinWave(buffer, cameraX, sinIndex, 2, amplitude, 160)` (the index
/// steps two a row), while the same palette fade runs.
pub struct SwirlState {
    /// The rows' own horizontal offsets (`cameraX + Sin(…)`; the port's field
    /// draw already carries the camera).
    offsets: [i16; WIPE_ROWS],
    sin_index: u8,
    amplitude: u8,
    fade: PaletteFade,
}

impl SwirlState {
    pub fn new() -> Self {
        Self {
            offsets: [0; WIPE_ROWS],
            sin_index: 0,
            amplitude: 0,
            fade: PaletteFade::begin(4),
        }
    }

    /// One frame of `Task_Swirl`; `true` when the palette fade is over.
    pub fn step(&mut self) -> bool {
        self.sin_index = self.sin_index.wrapping_add(4);
        self.amplitude = self.amplitude.saturating_add(8);
        let mut index = self.sin_index;
        for i in 0..WIPE_HEIGHT as usize {
            self.offsets[i] =
                crate::trig::sin_scaled(index, self.amplitude as i32) as i16;
            index = index.wrapping_add(2);
        }
        !self.fade.step()
    }

    /// The horizontal offset scanline `y` is drawn with.
    ///
    /// `HBlankCB_Swirl` writes `BG1HOFS`… from
    /// `gScanlineEffectRegBuffers[1][REG_VCOUNT]` in each scanline's HBlank
    /// (`src/battle_transition.c:810-817`), i.e. *after* that line was drawn,
    /// so screen row `y ≥ 1` is drawn with buffer row `y - 1` — the same
    /// one-row account the HBlank-fed `BLDY` of docs/regression-m1006 §2.3 and
    /// the DMA'd `REG_WIN0H` of docs/regression-m1007 §2.2 carry. Measured on
    /// the ROM's own frames (M1008), predicting each row's own shift from the
    /// buffer and the field with the map's 256-pixel wrap (mean squared
    /// residual over 40 frames): 31.9 from row `y - 1`, 649.5 from row `y`,
    /// 760.6 from row `y + 1`.
    ///
    /// Row 0 keeps the *field's* own `BG1HOFS`: the callback has no
    /// `VCOUNT == 227` preload, so the register still holds the field's
    /// buffered scroll value when the line starts (measured: row 0 is the
    /// unscrolled field row, residual 1.9 against 1051 for this body's own row
    /// 0, frames 111..150), so the port leaves row 0 alone.
    pub fn offset(&self, y: usize) -> i32 {
        if y == 0 {
            return 0;
        }
        self.offsets.get(y - 1).copied().unwrap_or(0) as i32
    }

    /// The palette fade's progress, 0..=16.
    pub fn fade(&self) -> u8 {
        self.fade.level()
    }
}

impl Default for SwirlState {
    fn default() -> Self {
        Self::new()
    }
}

/// `Task_Blur`'s own length: `Init`'s own frame, the fifteen mosaic steps three
/// frames apart, and the palette fade `Blur_End` waits for.
pub const BLUR_FRAMES: usize = 44;

/// `Task_BigPokeball`'s own length: the ball's alpha climbing sixteen frames,
/// the field's falling over thirty-two, the shimmer settling twice and the
/// circle closing from 160 to nothing.
pub const BIG_POKEBALL_FRAMES: usize = 72;

/// `B_TRANSITION_BIG_POKEBALL`'s own art: 44 8x8 RGBA tiles
/// (`graphics/battle_transitions/big_pokeball.png`, 32x88, through the Poké
/// Ball palette `BigPokeball_Init` loads) and the ROM's own 30x20 tilemap
/// (`big_pokeball_tilemap.bin`, copied as-is) that lays them over the screen.
pub const BIG_POKEBALL_TILES: &[u8] =
    include_bytes!("../../../assets/battle_transitions/big_pokeball.bin");
pub const BIG_POKEBALL_TILE: usize = 8 * 8 * 4;
pub const BIG_POKEBALL_TILEMAP: &[u8] =
    include_bytes!("../../../assets/battle_transitions/big_pokeball_tilemap.bin");
pub const BIG_POKEBALL_COLS: usize = 30;
pub const BIG_POKEBALL_ROWS: usize = 20;

/// The tile `BigPokeball_SetGfx` puts in one of the screen's own cells (the
/// low ten bits of the ROM's entry; the palette bits are always bank 15).
pub fn big_pokeball_cell(col: usize, row: usize) -> usize {
    if col >= BIG_POKEBALL_COLS || row >= BIG_POKEBALL_ROWS {
        return 0;
    }
    let at = (row * BIG_POKEBALL_COLS + col) * 2;
    let value = u16::from_le_bytes([BIG_POKEBALL_TILEMAP[at], BIG_POKEBALL_TILEMAP[at + 1]]);
    (value & 0x3FF) as usize
}

/// The RGBA pixels of one of the ball's tiles (index 0 transparent).
pub fn big_pokeball_tile(index: usize) -> &'static [u8] {
    let at = index * BIG_POKEBALL_TILE;
    &BIG_POKEBALL_TILES[at..at + BIG_POKEBALL_TILE]
}

/// `B_TRANSITION_BIG_POKEBALL` (`Task_BigPokeball`, `src/battle_transition.c:
/// 905-1000`) — the trainer CAVE row's *second* body. `BigPokeball_Init` lays
/// the ball's tiles into BG0 and its `SetGfx` fills the screen with the ROM's
/// own tilemap; the ball then cross-fades in over the field
/// (`bldCnt = TGT1_BG0 | BLEND | TGT2_ALL`, `BLDALPHA_BLEND(blend2, blend1)`),
/// its rows shimmer horizontally (`SetSinWave(…, 132, amplitude, 160)` into
/// `REG_BG0HOFS`) until the amplitude settles, and `PatternWeave_CircularMask`
/// finally shrinks the visible circle away before `FadeScreenBlack`.
pub struct BigPokeballState {
    /// `tBlendTarget2` / `tBlendTarget1`: the ball's own coefficient and the
    /// field's (0..=16).
    blend2: i32,
    blend1: i32,
    blend_delay: i32,
    /// `tSinIndex` / `tAmplitude`: the shimmer's own phase and amplitude (the
    /// sine takes `tAmplitude >> 8`).
    sin_index: u16,
    amplitude: i32,
    /// `tRadius` / `tRadiusDelta`: the closing circle.
    radius: i32,
    radius_delta: i32,
    /// `gScanlineEffectRegBuffers[0]`'s own rows during
    /// `PatternWeave_CircularMask`: `SetCircularMask` writes one `WIN_RANGE`
    /// pair per scanline (the circle's chords, the rows outside it a pair with
    /// `X1 == X2`, i.e. none) and `VBlankCB_CircularMask` HBlank-DMAs it into
    /// `REG_WIN0H`.
    mask: [u16; WIPE_ROWS],
    /// Row 0's own register content — the previous frame's buffer row 159
    /// (`VBlankCB_CircularMask` prefetches nothing, so screen row 0 keeps what
    /// the last HBlank of the previous frame left in `REG_WIN0H`), or, on the
    /// frame the circle starts, the field's own window (the whole scanline).
    mask_carry: u16,
    /// Whether the circle has written the buffer at least once (its first
    /// frame's row 0 still holds the *field's* window, not the buffer's).
    mask_started: bool,
    /// `sBigPokeball_Funcs`' index.
    state: u8,
}

impl BigPokeballState {
    pub fn new() -> Self {
        Self {
            blend2: 0,
            blend1: 16,
            blend_delay: 0,
            sin_index: 0,
            amplitude: 0,
            radius: 0,
            radius_delta: 0,
            mask: [0; WIPE_ROWS],
            mask_carry: win_range(0, WIPE_WIDTH),
            mask_started: false,
            state: 0,
        }
    }

    /// One frame of `Task_BigPokeball`; `true` on the frame
    /// `PatternWeave_CircularMask` closes the circle and `FadeScreenBlack`s.
    pub fn step(&mut self) -> bool {
        match self.state {
            // `InitPatternWeaveTransition`: the ball starts invisible
            // (`BLDALPHA_BLEND(0, 16)`) with its amplitude at 0x4000.
            0 => {
                self.blend1 = 16;
                self.blend2 = 0;
                self.blend_delay = 0;
                self.sin_index = 0;
                self.amplitude = 0x4000;
                self.state = 1;
                false
            }
            // `BigPokeball_SetGfx` returns TRUE, so the same frame falls into
            // `PatternWeave_Blend1`.
            1 => {
                self.state = 2;
                let _ = self.blend1();
                false
            }
            // `PatternWeave_Blend1`: the ball's coefficient climbs one a frame
            // (the ROM's own note calls its delay logic broken: it always
            // steps), and past fifteen the next phase takes over.
            2 => {
                self.blend1();
                false
            }
            // `PatternWeave_Blend2`: the field's own coefficient steps down
            // every other frame, and the shimmer keeps settling.
            3 => {
                if self.blend_delay == 0 || {
                    self.blend_delay -= 1;
                    self.blend_delay == 0
                } {
                    self.blend1 -= 1;
                    self.blend_delay = 2;
                }
                if self.amplitude > 0 {
                    self.sin_index = self.sin_index.wrapping_add(12);
                    self.amplitude -= 384;
                } else {
                    self.amplitude = 0;
                }
                if self.blend1 == 0 {
                    self.state = 4;
                }
                false
            }
            // `PatternWeave_FinishAppear`: the shimmer runs itself out, then
            // the circle starts whole.
            4 => {
                if self.amplitude > 0 {
                    self.sin_index = self.sin_index.wrapping_add(12);
                    self.amplitude -= 384;
                } else {
                    self.amplitude = 0;
                }
                if self.amplitude <= 0 {
                    self.state = 5;
                    self.radius = WIPE_HEIGHT;
                    self.radius_delta = 1 << 8;
                    // The circle's first frame: `REG_WIN0H` still holds the
                    // field's own window (this body only starts DMA-ing the
                    // buffer into it here), which the ROM's own frames show as
                    // the whole scanline being visible.
                    self.mask_carry = win_range(0, WIPE_WIDTH);
                }
                false
            }
            // `PatternWeave_CircularMask`.
            _ => {
                // Row 0 of the frame being stepped keeps what the register
                // held when it started: the last HBlank of the previous frame
                // wrote buffer row `DISPLAY_HEIGHT - 1` (the transfer for a
                // line lands one row after it), or, on the circle's first
                // frame, the field's own window.
                if self.mask_started {
                    self.mask_carry = self.mask[WIPE_HEIGHT as usize - 1];
                }
                self.mask_started = true;
                if self.radius_delta < (8 << 8) {
                    self.radius_delta += 1 << 8;
                }
                if self.radius != 0 {
                    self.radius -= self.radius_delta >> 8;
                    if self.radius < 0 {
                        self.radius = 0;
                    }
                }
                self.set_circular_mask();
                self.radius == 0
            }
        }
    }

    /// `SetCircularMask` (`src/battle_transition.c:2888-2930`): every row
    /// outside the circle takes a pair with `X1 == X2` (a window that shows
    /// nothing, so the whole row reads as the backdrop) and the circle's own
    /// sixty-four chords are written in, the rows between them keeping the
    /// previous chord's pair — the staircase the ROM's own frames show.
    fn set_circular_mask(&mut self) {
        const CX: i32 = WIPE_WIDTH / 2;
        const CY: i32 = WIPE_HEIGHT / 2;
        // `memset(buffer, 10, DISPLAY_HEIGHT * sizeof(u16))`: the rows the
        // circle does not reach show no window at all.
        for row in self.mask[..WIPE_HEIGHT as usize].iter_mut() {
            *row = 0x0A0A;
        }
        // 64 iterations because we only want to cover [0, π/2) discretely.
        for i in 0..64u8 {
            let sin = crate::trig::sin_scaled(i, self.radius);
            let cos = crate::trig::cos_scaled(i, self.radius);
            // The loop variable does not stand for the rotation angle but for
            // the angle between (centre, point on circle) and the vertical.
            let left_x = (CX - sin).max(0);
            let right_x = (CX + sin).min(WIPE_WIDTH);
            let mut top = (CY - cos).max(0) as usize;
            let mut bottom = (CY + cos).min(WIPE_HEIGHT - 1) as usize;
            let win = ((left_x << 8) | right_x) as u16;
            self.mask[top] = win;
            self.mask[bottom] = win;
            let next_cos = crate::trig::cos_scaled(i + 1, self.radius);
            let next_top = (CY - next_cos).max(0) as usize;
            let next_bottom = (CY + next_cos).min(WIPE_HEIGHT - 1) as usize;
            while top > next_top {
                top -= 1;
                self.mask[top] = win;
            }
            while top < next_top {
                top += 1;
                self.mask[top] = win;
            }
            while bottom > next_bottom {
                bottom -= 1;
                self.mask[bottom] = win;
            }
            while bottom < next_bottom {
                bottom += 1;
                self.mask[bottom] = win;
            }
        }
    }

    /// `PatternWeave_Blend1`'s own step, shared with the frame `SetGfx` runs on.
    fn blend1(&mut self) {
        if self.blend_delay == 0 || {
            self.blend_delay -= 1;
            self.blend_delay == 0
        } {
            self.blend2 += 1;
            self.blend_delay = 1;
        }
        if self.blend2 > 15 {
            self.state = 3;
        }
        self.sin_index = self.sin_index.wrapping_add(12);
        self.amplitude -= 384;
    }

    /// `sBigPokeball_Funcs`' index, for the debug protocol.
    pub fn phase(&self) -> u8 {
        self.state
    }

    /// The alpha blend the port applies: `(the ball's coefficient, the
    /// field's)`, both 0..=16.
    pub fn alpha(&self) -> (i32, i32) {
        (self.blend2.clamp(0, 16), self.blend1.clamp(0, 16))
    }

    /// The shimmer: `(tSinIndex, amplitude >> 8)` — scanline `y`'s horizontal
    /// offset is `Sin(sin_index + (y - 1) * 132, amplitude)` (`y != 0`; see
    /// [`BigPokeballState::weave_shift`]).
    pub fn weave(&self) -> (u16, i32) {
        (self.sin_index, (self.amplitude >> 8).max(0))
    }

    /// The horizontal offset scanline `y` is drawn with.
    ///
    /// `VBlankCB_PatternWeave` HBlank-DMAs the buffer into `REG_BG0HOFS`
    /// (`src/battle_transition.c:1071-1075`), so screen row `y ≥ 1` takes
    /// buffer row `y - 1` — the same one-row account the `REG_WIN0H` DMA
    /// bodies carry. Measured on the ROM's own frames (M1008) against the
    /// ROM's ball art: the ball's own silhouette edge comes back at 3.9 px mean
    /// error from `y - 1` and 36.4 px from `y` (9240 row-edges, frames
    /// 112..152). Row 0 is invisible for this body — the art's first six rows
    /// are fully transparent — so it keeps the untouched row-0 formula.
    pub fn weave_shift(&self, y: usize) -> i32 {
        let (sin_index, amplitude) = self.weave();
        let row = if y == 0 { 0 } else { y - 1 };
        let index = sin_index.wrapping_add((row as u16).wrapping_mul(132));
        crate::trig::sin_scaled((index & 0xFF) as u8, amplitude)
    }

    /// The closing circle's own radius (160 = the whole screen, 0 = gone).
    pub fn radius(&self) -> i32 {
        self.radius
    }

    /// Whether `REG_WIN0H` is carrying the circle at all. Before
    /// `PatternWeave_CircularMask` the DMA targets `REG_BG0HOFS` and the
    /// window register keeps the *field's* own pair (the whole scanline): the
    /// ROM's own frames show the field through the whole shimmer (M1008's
    /// playback: every frame of frames 112..152 has a mean luminance of
    /// 160..185, and the ball's silhouette is measurable in them), so the
    /// port must not black anything out before the circle starts.
    pub fn masking(&self) -> bool {
        self.state >= 5
    }

    /// The visible span `[x1, x2)` on scanline `y` during the circle, `None`
    /// when the row's pair shows nothing (the whole row is the backdrop) —
    /// which is also what every row before the circle reports.
    ///
    /// Screen row `y ≥ 1` reads buffer row `y - 1`, and row 0 the previous
    /// frame's row 159 ([`BigPokeballState::mask_carry`]). Measured on the
    /// ROM's own frames (M1008) by fitting every row's chord edges over
    /// frames 163..171: 0.00 px mean error from `y - 1`, 0.52 px from `y`,
    /// 1.03 px from `y + 1` (2802 edges), and row 0's own edges track the
    /// *previous* frame's row `159` on all ten frames of the mask phase.
    pub fn circle_visible(&self, y: usize) -> Option<(i32, i32)> {
        if y == 0 {
            return window_span(self.mask_carry);
        }
        window_span(*self.mask.get(y - 1)?)
    }
}

impl Default for BigPokeballState {
    fn default() -> Self {
        Self::new()
    }
}

/// `B_TRANSITION_BLUR` (`Blur_Init/Main/End`, `src/battle_transition.c:1300-1330`)
/// — the `FLASH` row's *first* body on both sides, and the one a darkened cave
/// takes when the wild mon is below the lead's level. `Blur_Init` turns the BG
/// mosaic bits on and `Blur_Main` grows `REG_MOSAIC`'s block size one step
/// every three frames (its own `(c & 0xF) | ((c & 0xF) << 4)`), starting the
/// palette fade at step ten and ending once that fade is over.
pub struct BlurState {
    /// `tCounter`: the mosaic's own step, one every three frames.
    counter: u8,
    delay: i32,
    fade: Option<PaletteFade>,
    /// `sBlur_Funcs`' index.
    state: u8,
}

impl BlurState {
    pub fn new() -> Self {
        Self { counter: 0, delay: 0, fade: None, state: 0 }
    }

    /// One frame of `Task_Blur`; `true` once the palette fade is over.
    pub fn step(&mut self) -> bool {
        if self.state == 0 {
            // `Blur_Init` returns TRUE, so the frame falls straight into Main.
            self.state = 1;
        }
        if self.state == 1 {
            if self.delay != 0 {
                self.delay -= 1;
            } else {
                self.delay = 2;
                self.counter = self.counter.wrapping_add(1);
                if self.counter == 10 {
                    // `BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, RGB_BLACK)`.
                    self.fade = Some(PaletteFade::begin(-1));
                }
                if self.counter > 14 {
                    self.state = 2;
                }
            }
            match &mut self.fade {
                Some(fade) => {
                    fade.step();
                }
                None => {}
            }
            return false;
        }
        match &mut self.fade {
            Some(fade) => !fade.step(),
            None => true,
        }
    }

    /// `REG_MOSAIC`'s own block size (`(counter & 0xF) + ((counter & 0xF) << 4)`),
    /// or zero while the effect has not stepped yet.
    pub fn mosaic(&self) -> i32 {
        (self.counter & 0xF) as i32
    }

    /// The palette fade's progress, 0..=16.
    pub fn fade(&self) -> u8 {
        self.fade.map_or(0, |f| f.level())
    }

    /// `sBlur_Funcs`' index, for the debug protocol.
    pub fn phase(&self) -> u8 {
        self.state
    }
}

impl Default for BlurState {
    fn default() -> Self {
        Self::new()
    }
}

/// `B_TRANSITION_WAVE` (`Wave_Init/Main/End`, `src/battle_transition.c:
/// 1440-1490`) — the WATER row's *first* body, and the one the port's own
/// selection already picks for most surfing encounters. Every scanline's own
/// window sweeps right along a sine wave of amplitude 40
/// (`WIN_RANGE(tX + Sin(…), DISPLAY_WIDTH + 1)`); the window is what *shows*
/// (`winIn = WININ_WIN0_ALL`, `winOut = 0`), so the field is eaten away from
/// the left by a wave-shaped edge and everything behind it reads as the
/// backdrop.
pub struct WaveState {
    /// The rows' visible windows (`gScanlineEffectRegBuffers[1]`).
    windows: [u16; WIPE_ROWS],
    /// The row-0 register's own carry-over: `VBlankCB_Wave` has *no*
    /// `SetGpuReg(REG_OFFSET_WIN0H, …)` prefetch (unlike `VBlankCB_AngleWipes`
    /// / `VBlankCB_ClockwiseWipe`), so screen row 0 keeps whatever the last
    /// HBlank of the previous frame left in the register — the previous frame's
    /// buffer row 159 (M1008's row-0 table: wave's row 0 tracks the *previous*
    /// frame's `b1[159]` window, not this frame's, on every frame measured).
    carry: u16,
    /// `tX`: the wave's own left edge, eight pixels a frame.
    t_x: i32,
    /// `tSinIndex`, sixteen a frame with each row four further on.
    sin_index: u8,
}

impl WaveState {
    pub fn new() -> Self {
        // `Wave_Init`'s copy: `DISPLAY_WIDTH + 2` a row, which the hardware
        // repairs to the whole scanline.
        Self {
            windows: [win_range(0, WIPE_WIDTH + 2); WIPE_ROWS],
            carry: win_range(0, WIPE_WIDTH + 2),
            t_x: 0,
            sin_index: 0,
        }
    }

    /// One frame of `Task_Wave`; `true` on the frame `Wave_End` reaches
    /// `FadeScreenBlack` — every row's edge has passed the right side.
    pub fn step(&mut self) -> bool {
        // The register's own carry before this frame's buffer replaces it.
        self.carry = self.windows[WIPE_HEIGHT as usize - 1];
        let mut sin = self.sin_index;
        self.sin_index = self.sin_index.wrapping_add(16);
        self.t_x += 8;
        let mut finished = true;
        for i in 0..WIPE_HEIGHT as usize {
            let x = (self.t_x + crate::trig::sin_scaled(sin, 40)).clamp(0, WIPE_WIDTH);
            self.windows[i] = win_range(x, WIPE_WIDTH + 1);
            if x < WIPE_WIDTH {
                finished = false;
            }
            sin = sin.wrapping_add(4);
        }
        finished
    }

    /// The visible span `[x1, x2)` on scanline `y`; the port blackens the
    /// pixels left of it.
    ///
    /// `VBlankCB_Wave` HBlank-DMAs the buffer into `REG_WIN0H`
    /// (`src/battle_transition.c:1553-1556`), so — as in
    /// `AngledWipesState::visible` — screen row `y` reads buffer row `y - 1`
    /// (the transfer for a row lands in the HBlank *after* it was drawn,
    /// `src/scanline_effect.c:50-67`). Row 0 is the one row that keeps the
    /// register's previous content instead: see [`WaveState::carry`].
    /// Measured on the ROM's own frames (M1008): 1625 mismatched pixels over
    /// 29 frames (0.146 %) from `y - 1`, 12230 (1.098 %) from `y`.
    pub fn visible(&self, y: usize) -> Option<(i32, i32)> {
        if y == 0 {
            return window_span(self.carry);
        }
        window_span(*self.windows.get(y - 1)?)
    }
}

impl Default for WaveState {
    fn default() -> Self {
        Self::new()
    }
}

/// `B_TRANSITION_RIPPLE` (`Ripple_Init/Main/End`, `src/battle_transition.c:
/// 1400-1440`) — the WATER row's *second* body. `HBlankCB_Ripple` scrolls every
/// scanline *vertically* (`BG1VOFS`… per row) by a sine whose amplitude grows
/// a pixel and a half a frame; forty-one frames in, the whole palette fades to
/// black (`BeginNormalPaletteFade(PALETTES_ALL, -8, 0, 16, RGB_BLACK)`) and the
/// transition ends with it.
pub struct RippleState {
    /// The rows' own vertical offsets — the ROM adds `cameraY`, which the
    /// port's field draw already accounts for, so only the wave is left.
    offsets: [i16; WIPE_ROWS],
    /// `tSinVal` / `tAmplitude` (the amplitude in pixels is `>> 8`).
    sin_val: u16,
    amplitude: u16,
    timer: u32,
    /// The palette fade `Ripple_Main` starts on frame 41.
    fade: Option<PaletteFade>,
}

impl RippleState {
    pub fn new() -> Self {
        Self {
            offsets: [0; WIPE_ROWS],
            sin_val: 0,
            amplitude: 0,
            timer: 0,
            fade: None,
        }
    }

    /// One frame of `Task_Ripple`; `true` when the palette fade has run out
    /// (the ROM destroys the task then).
    pub fn step(&mut self) -> bool {
        let amplitude = (self.amplitude >> 8) as i32;
        let mut sin_val = self.sin_val;
        self.sin_val = self.sin_val.wrapping_add(0x400);
        if self.amplitude <= 0x1FFF {
            self.amplitude += 384;
        }
        for i in 0..WIPE_HEIGHT as usize {
            let index = ((sin_val >> 8) & 0xFF) as u8;
            self.offsets[i] = crate::trig::sin_scaled(index, amplitude) as i16;
            sin_val = sin_val.wrapping_add(384);
        }
        self.timer += 1;
        if self.timer == 41 {
            // `BeginNormalPaletteFade(PALETTES_ALL, -8, 0, 16, RGB_BLACK)`.
            self.fade = Some(PaletteFade::begin(-8));
        }
        match &mut self.fade {
            Some(fade) => !fade.step(),
            None => false,
        }
    }

    /// The vertical offset scanline `y` is drawn with.
    ///
    /// `HBlankCB_Ripple` writes `BG1VOFS`… from
    /// `gScanlineEffectRegBuffers[1][REG_VCOUNT]` in each scanline's HBlank
    /// (`src/battle_transition.c:1468-1475`), i.e. *after* that line was drawn
    /// (`src/scanline_effect.c:50-53`), so screen row `y ≥ 1` is drawn with
    /// buffer row `y - 1`. Measured on the ROM's own frames (M1008), predicting
    /// the whole frame from the field and the buffer (mean squared residual
    /// over 35 frames): 78.8 from row `y - 1`, 716.0 from row `y`, 1090.7 from
    /// row `y + 1`. Rows 1, 2, 7, 20, 40, 120, 158 and 159 come back at 0.0-0.4
    /// with `y - 1` and at 145-1198 with `y`.
    ///
    /// Row 0 keeps the *field's* own `BG1VOFS`: this callback has no
    /// `VCOUNT == 227` preload (unlike `HBlankCB_WhiteBarsFade`), so the
    /// register still holds the field's buffered scroll value when the line
    /// starts. Measured (frames 111..145): row 0 is the unscrolled field row
    /// (residual 0.33 against 2094 for this body's own row 0), and it is
    /// byte-identical on all 32 frames of the body — so the port leaves row 0
    /// alone.
    pub fn offset(&self, y: usize) -> i32 {
        if y == 0 {
            return 0;
        }
        self.offsets.get(y - 1).copied().unwrap_or(0) as i32
    }

    /// The palette fade's progress, 0..=16.
    pub fn fade(&self) -> u8 {
        self.fade.map_or(0, |f| f.level())
    }

    /// `sRipple_Funcs`' index, for the debug protocol.
    pub fn phase(&self) -> u8 {
        if self.fade.is_some() {
            2
        } else if self.timer > 0 {
            1
        } else {
            0
        }
    }
}

impl Default for RippleState {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for GridSquaresState {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for WhiteBarsFadeState {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for AngledWipesState {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for ClockwiseWipeState {
    fn default() -> Self {
        Self::new()
    }
}

/// The sliding Poké Ball's own art (`graphics/battle_transitions/
/// sliding_pokeball.png`, 32x32 RGBA as `gen_battle_transitions.py` writes it:
/// index 0 transparent, the rest through the picture's own palette).
pub const SLIDING_POKEBALL: &[u8] =
    include_bytes!("../../../assets/battle_transitions/sliding_pokeball.bin");
pub const SLIDING_POKEBALL_SIZE: i32 = 32;

/// `NUM_POKEBALL_TRAILS` (`src/battle_transition.c:292`).
pub const POKEBALL_TRAILS: usize = 5;
/// `sPokeballsTrail_StartXCoords` / `_Delays` / `_Speeds` (`:293-295`).
const TRAIL_START_X: [i32; 2] = [-16, 256];
const TRAIL_DELAYS: [i32; POKEBALL_TRAILS] = [0, 16, 32, 8, 24];
const TRAIL_SPEEDS: [i32; 2] = [8, -8];
/// The ROM's screen width, for the band/tile arithmetic.
const TRAIL_WIDTH: i32 = 240;

/// One of the five balls `PokeballsTrail_Main` sends across the field
/// (`SpriteCB_FldEffPokeballTrail`, src/battle_transition.c:1163-1195).
#[derive(Clone, Copy)]
pub struct TrailBall {
    /// The sprite's own centre (`CreateSpriteAtEnd(template, x, y, 0)`: a
    /// 32x32 OAM centres on that point).
    pub x: i32,
    pub y: i32,
    /// The rolling spin in 1/65536 turns (`sSpriteAffineAnim_Pokeball1/2`:
    /// `AFFINEANIMCMD_FRAME(0, 0, ∓4, 1)` a frame, and the ROM's own
    /// `ApplyAffineAnimFrame` shifts the command by 8, `src/sprite.c:1298`).
    pub rot: u32,
    /// The black bar this ball has left on its own band, in screen x — the
    /// `SET_TILE` writes follow the ball's tile column as it enters each one.
    pub black: Option<(i32, i32)>,
    /// `false` once the ball left the screen (`FieldEffectStop`).
    pub active: bool,
    /// 0 starts at the left edge and moves right, 1 the other way
    /// (`gFieldEffectArguments[2]`, also the affine anim's index).
    pub side: u8,
    delay: i32,
    /// `sPrevX`: the tile column whose bar is already written.
    prev_col: i32,
}

impl TrailBall {
    /// The four-tile-high band this ball owns: the ball's own 32-pixel row
    /// (`posY - 2 … posY + 1` around its centre).
    pub fn band(&self) -> (i32, i32) {
        (self.y - 16, self.y + 16)
    }

    /// One frame of the sprite callback.
    fn step(&mut self) {
        if !self.active {
            return;
        }
        if self.delay > 0 {
            self.delay -= 1;
            return;
        }
        if (0..=TRAIL_WIDTH).contains(&self.x) {
            let col = self.x >> 3;
            if col != self.prev_col {
                self.prev_col = col;
                // `SET_TILE(ptr, posY - 2, posX, 1)` twice over: the ball's
                // band reads black from its entry edge to this column.
                let (x0, x1) = if self.side == 0 {
                    (0, (col + 1) * 8)
                } else {
                    (col * 8, TRAIL_WIDTH)
                };
                self.black = Some((x0.clamp(0, TRAIL_WIDTH), x1.clamp(0, TRAIL_WIDTH)));
            }
        }
        let spin = if self.side == 0 { -4i32 } else { 4 };
        self.rot = self.rot.wrapping_add((spin << 8) as u32);
        self.x += TRAIL_SPEEDS[self.side as usize];
        if self.x < -15 || self.x > TRAIL_WIDTH + 15 {
            self.active = false;
        }
    }
}

/// `B_TRANSITION_POKEBALLS_TRAIL`'s own clock (M729): `PokeballsTrail_Init`
/// clears the transition's own layer, `PokeballsTrail_Main` starts the five
/// balls — alternating sides, one per 32-pixel band, their own delays — and
/// `PokeballsTrail_End` waits for the last of them to leave the screen before
/// `FadeScreenBlack`.
pub struct PokeballsTrailState {
    balls: [TrailBall; POKEBALL_TRAILS],
    /// `PokeballsTrail_Main`'s own `Random() & 1`.
    first_side: u8,
    /// 1 is `Init`, 2 `Main`; the callbacks run from 3 on.
    body_frame: u32,
}

impl PokeballsTrailState {
    /// `first_side` is `PokeballsTrail_Main`'s own `Random() & 1`: the side
    /// the first ball starts from, flipped for each ball after it.
    pub fn new(first_side: u8) -> Self {
        Self {
            balls: [TrailBall {
                x: 0,
                y: 0,
                rot: 0,
                black: None,
                active: false,
                side: 0,
                delay: 0,
                prev_col: -1,
            }; POKEBALL_TRAILS],
            first_side,
            body_frame: 0,
        }
    }

    /// Live field task: Random is consumed only by Main, after Init.
    pub fn step_shared(&mut self, rng: &mut crate::encounters::EncounterRng) -> bool {
        if self.body_frame == 1 {
            self.first_side = rng.next(65536) as u8 & 1;
        }
        self.step()
    }

    /// One frame of `Task_PokeballsTrail`; `true` once every ball is gone —
    /// `PokeballsTrail_End`'s own `!FieldEffectActiveListContains` check.
    pub fn step(&mut self) -> bool {
        self.body_frame += 1;
        match self.body_frame {
            // `PokeballsTrail_Init` (the transition's own layer is cleared).
            1 => return false,
            // `PokeballsTrail_Main` starts the five balls.
            2 => {
                let mut side = self.first_side;
                for (i, ball) in self.balls.iter_mut().enumerate() {
                    ball.x = TRAIL_START_X[side as usize];
                    ball.y = i as i32 * 32 + 16;
                    ball.delay = TRAIL_DELAYS[i];
                    ball.side = side;
                    ball.prev_col = -1;
                    ball.active = true;
                    // `StartSpriteAffineAnim(sprite, gFieldEffectArguments[2])`.
                    ball.rot = 0;
                    side ^= 1;
                }
                return false;
            }
            _ => {}
        }
        for ball in &mut self.balls {
            ball.step();
        }
        // `PokeballsTrail_End`'s own `!FieldEffectActiveListContains` check.
        self.balls.iter().all(|b| !b.active)
    }

    pub fn balls(&self) -> &[TrailBall; POKEBALL_TRAILS] {
        &self.balls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_state_picks_the_kind() {
        assert_eq!(kind_for_map("MAP_TYPE_TOWN", 0, false), Kind::Normal);
        assert_eq!(kind_for_map("MAP_TYPE_ROUTE", 0, false), Kind::Normal);
        assert_eq!(kind_for_map("MAP_TYPE_UNDERGROUND", 0, false), Kind::Cave);
        assert_eq!(kind_for_map("MAP_TYPE_UNDERWATER", 0, false), Kind::Water);
        // The flash level wins over everything, water next.
        assert_eq!(kind_for_map("MAP_TYPE_UNDERGROUND", 3, false), Kind::Flash);
        assert_eq!(kind_for_map("MAP_TYPE_TOWN", 0, true), Kind::Water);
        assert_eq!(kind_for_map("MAP_TYPE_TOWN", 3, true), Kind::Flash);
    }

    #[test]
    fn the_level_rule_picks_the_first_or_second_body() {
        // The early game: a Route 1 PIDGEY (L3) against a lone L5 starter —
        // 3 < 5, so the wild NORMAL row's first body, the SLICE.
        assert_eq!(wild_transition(Kind::Normal, 3, 5), Transition::Slice);
        // The same PIDGEY against a full party (5 + 5 = 10) is still first.
        assert_eq!(wild_transition(Kind::Normal, 3, 10), Transition::Slice);
        // A L40 wild mon against a lone L30 (sum 30) takes the second body.
        assert_eq!(
            wild_transition(Kind::Normal, 40, 30),
            Transition::WhiteBarsFade
        );
        assert_eq!(trainer_transition(Kind::Normal, 5, 5), Transition::AngledWipes);
        assert_eq!(
            trainer_transition(Kind::Normal, 4, 5),
            Transition::PokeballsTrail
        );
        assert_eq!(trainer_transition(Kind::Cave, 3, 20), Transition::Shuffle);
        assert_eq!(trainer_transition(Kind::Water, 3, 20), Transition::Swirl);
    }

    #[test]
    fn the_slice_push_accelerates_and_ends_at_the_width() {
        let mut s = SliceState::new();
        // The body's first frame is `Slice_Init` + `Slice_Main` #1 together —
        // `Task_Slice`'s `while` loop runs both — and Main #1's rows are what
        // the window step shows first (the ROM's own first effect frame,
        // docs/regression-m1012 §1.2).
        assert!(!s.step(240));
        assert_eq!(s.effect_x, 1, "Main #1's rows are the body's first frame");
        let mut shown = vec![s.effect_x];
        let mut frames = 1;
        let mut done = false;
        while !done {
            done = s.step(240);
            frames += 1;
            if !done {
                shown.push(s.effect_x);
            }
            assert!(frames < 200, "the push never reached the screen");
        }
        // `tSpeed` starts at 1 px a frame and climbs before it widens: the
        // first frames are 1 px each, then 2, then 4 …
        assert_eq!(
            &shown[..8],
            &[1, 2, 3, 4, 5, 6, 7, 8],
            "the first eight displayed `tEffectX` values"
        );
        // The last Main's rows (every window empty = the all-black frame) stay
        // up for the End's own frame and the hand-over frame before the chain
        // builds the battle.
        assert_eq!(*shown.last().unwrap(), 240, "the push ends at the width");
        assert_eq!(
            &shown[shown.len() - 3..],
            &[240, 240, 240],
            "…and the last Main's rows stay up for the End's two frames"
        );
        assert_eq!(shown.len(), 39, "37 Mains + the End's two frames");
        assert_eq!(frames, 40, "…and the hand-over frame after them");
        assert!(done, "the last frame is the End's");
    }

    /// M1012: the two registers screen row 0 is left with. Its window is the
    /// HBlank DMA's last transfer — the row-159 window of the frame before,
    /// which is `DISPLAY_WIDTH - tEffectX` — and its scroll comes out as the
    /// *current* frame's `DISPLAY_WIDTH - tEffectX` (the measurement is in
    /// `docs/regression-m1012` §1.3; the numbers below are the ROM's own
    /// buffer contents at `tEffectX` = 0, 1, 2).
    #[test]
    fn the_slice_row0_reads_the_previous_frame_window_and_the_current_scroll() {
        let mut s = SliceState::new();
        // The body's first frame is `tEffectX` 1 (Main #1's rows): its window
        // is still the Init's full-screen 240 (the DMA's last transfer was the
        // frame before's) and its scroll is the current 239.
        s.step(240);
        assert_eq!((s.row0_window(240), s.row0_scroll(240)), (240, 239));
        s.step(240); // Main #2 → 2
        assert_eq!((s.row0_window(240), s.row0_scroll(240)), (239, 238));
        s.step(240); // Main #3 → 3
        assert_eq!((s.row0_window(240), s.row0_scroll(240)), (238, 237));
    }

    #[test]
    fn the_wipe_windows_decode_per_gbatek() {
        // `WIN0H`'s pair as the hardware reads it: `X2` is the rightmost
        // coordinate *plus one*, and the "garbage" pairs the ROM's own comment
        // calls out are repaired to the right edge — and, since M1008, the
        // *one-row lag* the HBlank DMA carries: screen row `y` reads buffer
        // row `y - 1` (row 0 the buffer's own row 0, which
        // `VBlankCB_ClockwiseWipe` prefetches by hand).
        let mut w = ClockwiseWipeState::new();
        assert_eq!(w.black_span(0), None, "the init seed is off-screen");
        w.scan[10] = win_range(120, 121);
        assert_eq!(w.black_span(11), Some((120, 121)), "X2 is exclusive");
        assert_eq!(w.black_span(10), None, "…one row above the buffer's own row");
        w.scan[11] = win_range(0, 0);
        assert_eq!(w.black_span(12), None, "the all-zero pair shows nothing");
        w.scan[12] = win_range(120, 100);
        assert_eq!(w.black_span(13), Some((120, 240)), "X1 > X2 → X2 = 240");
        w.scan[13] = win_range(0, 240);
        assert_eq!(w.black_span(14), Some((0, 240)), "a whole scanline");
        w.scan[14] = win_range(240, 241);
        assert_eq!(w.black_span(15), None, "the left edge is off-screen");
        assert_eq!(w.black_span(200), None, "past the buffer's own rows");
        // The register's own row 0 is the prefetched buffer row 0.
        let mut w = ClockwiseWipeState::new();
        w.scan[0] = win_range(7, 9);
        assert_eq!(w.black_span(0), Some((7, 9)), "row 0 is the prefetch");
    }

    #[test]
    fn the_clockwise_wipe_turns_and_ends_black() {
        let black_px = |w: &ClockwiseWipeState| -> i32 {
            (0..WIPE_HEIGHT).map(|y| w.black_span(y as usize).map_or(0, |(a, b)| b - a)).sum()
        };
        let mut w = ClockwiseWipeState::new();
        let mut coverage = Vec::new();
        let mut phases = Vec::new();
        let mut frames = 0;
        let mut first = None;
        loop {
            frames += 1;
            let done = w.step();
            if frames == 1 {
                first = Some((w.black_span(0), w.black_span(80), w.black_span(81)));
            }
            coverage.push(black_px(&w));
            phases.push(w.phase());
            if done {
                break;
            }
            assert!(frames < 64, "the wipe never ended");
        }
        assert_eq!(frames, 38, "37 sweeps and then ClockwiseWipe_End");
        // The first sweep runs up from the centre: a one-pixel column at the
        // middle line, rows 1..=80 (the loop's own `while (!Update(…))` lands
        // on row 0 and stops before writing it); the rows the sweep never
        // touched hold the all-zero pair, which shows nothing. The screen's
        // rows are the buffer's own one row down (M1008's row account), so the
        // middle line's column shows up on screen row 81 and rows 1..=81 are
        // the ones carrying it.
        assert_eq!(
            first,
            Some((None, Some((120, 121)), Some((120, 121)))),
            "the first sweep's own pixels"
        );
        assert_eq!(coverage[0], 80, "one pixel on each of the sweep's rows");
        // Each state's own sweep count: four to the top right (`tWipeEndX`
        // 120→248), ten down the right (`tWipeEndY` 0→160), eight across the
        // bottom (240→-16), ten up the left (160→0) and five back over the
        // top (0→160) — the frame that runs a state's last sweep already
        // counts as the next state, so the phases read 3/10/8/10/5 plus the
        // End frame.
        let mut counts = [0usize; 7];
        for &p in &phases {
            counts[p as usize] += 1;
        }
        assert_eq!(counts, [0, 3, 10, 8, 10, 5, 2]);
        // The black grows through the first three quadrants — every frame
        // until the third quadrant's last one adds some.
        for pair in coverage[..27].windows(2).skip(8) {
            assert!(pair[1] >= pair[0] - 120, "the wedge only grows: {pair:?}");
        }
        assert!(coverage[3] > coverage[0] && coverage[10] > coverage[3]);
        assert!(coverage[20] > coverage[10] && coverage[26] > coverage[20]);
        // The fourth quadrant's sweeps write the inverted pair the hardware
        // repairs to the right half, so the wipe holds there — the ROM's own
        // "the animation after the rotation angle reaches 1.5π will not be
        // displayed" — then the last TopLeft sweep blacks the whole screen.
        for (i, &c) in coverage[27..36].iter().enumerate() {
            assert!(c > 28000 && c < 30000, "frame {} holds: {c}", i + 28);
        }
        assert_eq!(coverage[36], 240 * 160, "the last sweep blacks the screen");
        for y in 0..WIPE_HEIGHT {
            assert_eq!(w.black_span(y as usize), Some((0, 240)), "row {y}");
        }
        assert!(w.faded_black(), "ClockwiseWipe_End's FadeScreenBlack");
    }

    #[test]
    fn the_wave_eats_the_field_from_the_left() {
        let mut w = WaveState::new();
        assert_eq!(w.visible(0), Some((0, 240)), "every row starts whole");
        assert_eq!(w.visible(80), Some((0, 240)), "…the first row with the rest");
        let mut steps = 0;
        let mut mid = None;
        loop {
            steps += 1;
            let done = w.step();
            // The edge's own `tX` grows eight a frame while the sine swings
            // around it, so a row can step back — but the rows keep their own
            // phase (row 24 and the row half a wave on differ) and every row
            // is gone by the end. The screen's rows are the buffer's own one
            // row down (M1008), so the two rows compared here are the
            // buffer's rows 23 and 157.
            if steps == 6 {
                mid = Some((w.visible(24).unwrap().0, w.visible(158).unwrap().0));
            }
            if done {
                break;
            }
            assert!(steps < 200, "the wave never finished");
        }
        let (a, b) = mid.expect("the sweep ran");
        assert!(a > 0 && b > 0, "the edge moved in: {a} {b}");
        assert_ne!(a, b, "…and the rows carry the sine's own shape");
        assert_eq!(steps, WAVE_FRAMES);
        for y in 0..WIPE_HEIGHT {
            assert_eq!(w.visible(y as usize), None, "row {y} is gone");
        }
    }

    #[test]
    fn the_per_row_bodies_read_the_row_above_the_one_they_write() {
        // The row account M1008 measured on the ROM's own frames: a per-row
        // register write lands in the HBlank *after* its scanline is drawn
        // (`src/scanline_effect.c:50-67`), so screen row `y` reads buffer row
        // `y - 1` — and row 0, which has no `y - 1`, reads whatever the body
        // leaves there: the buffer's own row 0 where the VBlank callback
        // prefetches it (the two `WIN0H` wipes), the register's carry-over
        // where it does not (the wave, the ball's circle), and the *field's*
        // own scroll value for the HBlank scroll bodies, whose row 0 is not
        // part of the effect at all.

        // The wave: row 24 is buffer row 23, row 0 the previous frame's 159.
        let mut w = WaveState::new();
        w.step();
        let (buf0, buf23, buf159) = (w.windows[0], w.windows[23], w.windows[159]);
        assert_eq!(w.visible(24), window_span(buf23), "row 24 is buffer row 23");
        assert_ne!(
            w.visible(24),
            window_span(w.windows[24]),
            "…not its own buffer row"
        );
        let carry = w.visible(0);
        w.step();
        assert_eq!(
            w.visible(0),
            window_span(buf159),
            "row 0 is the previous frame's last row"
        );
        assert_ne!(w.visible(0), carry, "…which does move on");
        let _ = buf0;

        // The ball's circle: the same lag, with its own row-0 carry.
        let mut b = BigPokeballState::new();
        // …and its shimmer, which reads the buffer's row above it too (mid-
        // shimmer, while the amplitude is still wide).
        for _ in 0..10 {
            b.step();
        }
        let (sin_index, amplitude) = b.weave();
        assert!(amplitude > 0, "the shimmer still has an amplitude");
        let at = |row: u16| {
            crate::trig::sin_scaled(
                (sin_index.wrapping_add(row.wrapping_mul(132)) & 0xFF) as u8,
                amplitude,
            )
        };
        assert_eq!(b.weave_shift(24), at(23), "row 24 shimmers with buffer row 23");
        assert_ne!(b.weave_shift(24), at(24), "…not with its own row");
        assert_eq!(
            b.weave_shift(0),
            at(0),
            "row 0 keeps its own formula (the ball's art is transparent there)"
        );
        while b.radius() == 0 {
            b.step();
        }
        b.step();
        assert_eq!(
            b.circle_visible(24),
            window_span(b.mask[23]),
            "row 24 is buffer row 23"
        );
        assert_eq!(
            b.circle_visible(0),
            Some((0, 240)),
            "the circle's first frame keeps the field's own window on row 0"
        );
        let first_row_159 = b.mask[WIPE_HEIGHT as usize - 1];
        assert!(
            window_span(first_row_159).is_some(),
            "the circle's own bottom row is a real window"
        );
        b.step();
        assert_eq!(
            b.circle_visible(0),
            window_span(first_row_159),
            "…and every frame after it the previous frame's last row"
        );

        // The three HBlank scroll bodies: row 1 is buffer row 0, row 0 is not
        // the effect's (the field's own register value survives there).
        let mut sh = ShuffleState::new();
        for _ in 0..8 {
            sh.step();
        }
        assert_ne!(sh.offsets[0], 0, "the buffer's own row 0 has moved by now");
        assert_eq!(sh.offset(1), sh.offsets[0] as i32, "row 1 is buffer row 0");
        assert_eq!(sh.offset(0), 0, "row 0 is left to the field's own scroll");
        let mut sw = SwirlState::new();
        for _ in 0..8 {
            sw.step();
        }
        assert_ne!(sw.offsets[0], 0, "the buffer's own row 0 has moved by now");
        assert_eq!(sw.offset(1), sw.offsets[0] as i32, "row 1 is buffer row 0");
        assert_eq!(sw.offset(0), 0, "row 0 is left to the field's own scroll");
        let mut r = RippleState::new();
        for _ in 0..8 {
            r.step();
        }
        assert_ne!(r.offsets[0], 0, "the buffer's own row 0 has moved by now");
        assert_eq!(r.offset(1), r.offsets[0] as i32, "row 1 is buffer row 0");
        assert_eq!(r.offset(0), 0, "row 0 is left to the field's own scroll");
    }

    #[test]
    fn the_big_pokeball_cross_fades_weaves_and_closes_its_circle() {
        // The ball's own layer: the ROM's tilemap over the extracted tiles.
        let covered = (0..BIG_POKEBALL_ROWS)
            .flat_map(|row| (0..BIG_POKEBALL_COLS).map(move |col| (col, row)))
            .filter(|&(col, row)| big_pokeball_cell(col, row) != 0)
            .count();
        assert_eq!(covered, 224, "the ball covers its own cells");
        assert_eq!(big_pokeball_tile(0).len(), BIG_POKEBALL_TILE);

        let mut b = BigPokeballState::new();
        assert!(!b.step(), "InitPatternWeaveTransition");
        assert_eq!(b.alpha(), (0, 16), "the ball starts invisible");
        let mut steps = 1;
        let mut ball_alpha = b.alpha().0;
        loop {
            steps += 1;
            let done = b.step();
            // The ball's own coefficient only ever climbs, the field's only
            // falls, and by the end the circle has closed.
            let (ball, field) = b.alpha();
            assert!(ball >= ball_alpha, "the ball's alpha went backwards");
            ball_alpha = ball;
            assert!(field <= 16);
            if done {
                break;
            }
            assert!(steps < 400, "the ball never closed");
        }
        assert_eq!(steps, BIG_POKEBALL_FRAMES);
        assert_eq!(b.alpha(), (16, 0), "the ball has the screen to itself");
        assert_eq!(b.weave().1, 0, "the shimmer has settled");
        assert_eq!(b.radius(), 0, "the circle is gone");
    }

    #[test]
    fn the_blur_grows_its_mosaic_and_fades() {
        let mut b = BlurState::new();
        // `Blur_Init` + `Main`'s first step: the mosaic is one block.
        assert!(!b.step());
        assert_eq!(b.mosaic(), 1);
        assert_eq!(b.phase(), 1);
        // A step every three frames, so the size climbs one at a time.
        let mut sizes = vec![b.mosaic()];
        let mut steps = 1;
        loop {
            steps += 1;
            let done = b.step();
            sizes.push(b.mosaic());
            if done {
                break;
            }
            assert!(steps < 200, "the blur never ended");
        }
        assert_eq!(steps, BLUR_FRAMES);
        assert_eq!(*sizes.iter().max().unwrap(), 15, "the block tops out at fifteen");
        assert_eq!(sizes.windows(2).filter(|w| w[1] != w[0]).count(), 14, "one step at a time");
        assert_eq!(b.fade(), 16, "the palette fade ran out");
    }

    #[test]
    fn the_shuffle_and_swirl_scroll_their_rows_until_the_fade_ends() {
        // SHUFFLE: a fast vertical sine over the whole screen, ended by the
        // palette fade (`BeginNormalPaletteFade(…, 4, 0, 16, RGB_BLACK)`).
        let mut sh = ShuffleState::new();
        let mut steps = 0;
        let mut offsets = Vec::new();
        loop {
            steps += 1;
            if sh.step() {
                break;
            }
            offsets.push((0..WIPE_HEIGHT as usize).map(|y| sh.offset(y)).collect::<Vec<i32>>());
            assert!(steps < 200, "the shuffle never ended");
        }
        assert_eq!(steps, SHUFFLE_FRAMES);
        let late = offsets.last().unwrap();
        assert!(late.iter().any(|&o| o != 0), "the rows are offset");
        assert!(late[0] != late[8], "…and a wave's width apart differs");
        assert_eq!(sh.fade(), 16, "the fade ran out");

        // SWIRL: the same shape horizontally, with the amplitude climbing.
        let mut sw = SwirlState::new();
        let mut steps = 0;
        let mut peak = 0i32;
        loop {
            steps += 1;
            if sw.step() {
                break;
            }
            peak = peak.max((0..WIPE_HEIGHT as usize).map(|y| sw.offset(y).abs()).max().unwrap());
            assert!(steps < 200, "the swirl never ended");
        }
        assert_eq!(steps, SWIRL_FRAMES);
        assert!(peak >= 8 * 8, "the amplitude grew: {peak}");
        assert_eq!(sw.fade(), 16, "the fade ran out");
    }

    #[test]
    fn the_ripple_scrolls_the_rows_and_fades() {
        let mut r = RippleState::new();
        assert!(!r.step(), "the first frame is still amplitude zero");
        assert_eq!(r.offset(0), 0, "no wave yet");
        for _ in 0..8 {
            assert!(!r.step());
        }
        // The sine's own shape: rows a quarter wave apart differ, and the
        // amplitude is growing (a pixel and a half a frame).
        let rows: Vec<i32> = (0..WIPE_HEIGHT as usize).map(|y| r.offset(y)).collect();
        assert!(rows.iter().any(|&o| o != 0), "the rows are offset: {rows:?}");
        assert!(rows[0] != rows[16], "…and not all by the same amount");
        let mut steps = 9;
        loop {
            steps += 1;
            if r.step() {
                break;
            }
            assert!(steps < 200, "the ripple never ended");
        }
        assert_eq!(steps, RIPPLE_FRAMES);
        assert_eq!(r.fade(), 16, "the palette fade ran out");
    }

    #[test]
    fn the_grid_squares_shrink_their_tile_and_end() {
        let mut g = GridSquaresState::new();
        assert!(!g.step(), "Init");
        assert_eq!(g.stage(), 0, "the whole-screen tile starts full");
        assert_eq!(g.tile()[3], 255, "and the square is opaque");
        // Every third frame takes the next stage, so the tile's own pixel
        // count only falls.
        let covered = |g: &GridSquaresState| -> usize {
            g.tile().chunks_exact(4).filter(|p| p[3] > 0).count()
        };
        // `Init` has already run once above, so the count starts at one.
        let mut steps = 1;
        let mut prev = covered(&g);
        let mut stages = vec![g.stage()];
        loop {
            steps += 1;
            let done = g.step();
            let now = covered(&g);
            assert!(now <= prev, "stage {} grew: {prev} -> {now}", g.stage());
            prev = now;
            stages.push(g.stage());
            if done {
                break;
            }
            assert!(steps < 200, "the squares never finished");
        }
        assert_eq!(steps, GRID_SQUARES_FRAMES);
        assert_eq!(stages[0], 0);
        assert_eq!(*stages.iter().max().unwrap(), GRID_SQUARE_STAGES - 1, "the last stage");
        assert_eq!(covered(&g), 0, "the square has shrunk away");
    }

    #[test]
    fn the_white_bars_lighten_their_rows_and_fade_out() {
        let mut w = WhiteBarsFadeState::new();
        assert!(!w.step(), "Init");
        assert!(!w.step(), "StartBars");
        assert_eq!(w.lighten(0), 0, "no bar has written yet");
        // The bars hand their rows their own brightness as they sweep. The
        // first bar's delay is 0 and its fade ramps 192/256 a frame, so the
        // earliest writes still read zero; the staggered bars start later
        // (the delay-15 one owns rows 54..81).
        assert!(!w.step());
        assert_eq!(w.lighten(0), 0, "the first write is the ramp's own zero");
        assert_eq!(w.lighten(60), 0, "a later bar's delay has not run out");
        assert!(!w.step());
        assert!(!w.step());
        assert!(w.lighten(0) > 0, "the first bar's rows climb: {}", w.lighten(0));
        assert_eq!(w.lighten(60), 0, "the delay-15 bar is still waiting");
        // The whole body's own clock, on a fresh instance.
        let mut steps = 0;
        let mut w = WhiteBarsFadeState::new();
        let mut peak = 0u8;
        loop {
            steps += 1;
            let done = w.step();
            peak = peak.max(w.lighten(0));
            if done {
                break;
            }
            assert!(steps < 200, "the bars never finished");
        }
        assert_eq!(steps, WHITE_BARS_FADE_FRAMES);
        assert_eq!(peak, 16, "the rows reach the full white");
        assert_eq!(w.darkness(), 16, "and then the screen is dark");
    }

    /// M1006: the bars' own clock is the ROM's `OverworldBasic` order (
    /// `RunTasks` then `AnimateSprites`), and it is what the pixels showed:
    /// the six bars take their first step on the `StartBars` frame itself, and
    /// `WaitBars` reads `counter` *before* the frame's callbacks can raise it.
    ///
    /// The frames below are the measured ones (docs/regression-m1006 §2.2):
    /// the delay-15 bar's first write lands on the 17th step, the counter
    /// reaches six on the 39th, and the palette-wide white only shows on the
    /// 40th — one frame after, because the counter it read was the previous
    /// frame's callbacks'.
    #[test]
    fn the_white_bars_clock_is_the_roms_task_then_callbacks_order() {
        let mut w = WhiteBarsFadeState::new();
        let mut first_lit = None;
        let mut white_at = None;
        for step in 1..=WHITE_BARS_FADE_FRAMES {
            w.step();
            if first_lit.is_none() && w.lighten(60) > 0 {
                first_lit = Some(step);
            }
            if white_at.is_none() && w.lighten(0) == 16 && w.phase() >= 3 {
                white_at = Some(step);
            }
        }
        // The delay-15 bar (rows 54..81, the one `lighten(60)` reads) writes its
        // first non-zero brightness on the 19th step (delay 15 + the two writes
        // the ramp spends at zero); the white lands on the 40th.
        assert_eq!(first_lit, Some(19), "the slowest bar's first lit row");
        assert_eq!(white_at, Some(40), "the palette-wide white");
    }

    /// M1006: the screen row a bar's `BLDY` reaches is the **next** one —
    /// `HBlankCB_WhiteBarsFade` writes `REG_BLDY` at the scanline it is called
    /// on, after that line has been drawn. The ROM's own frames put the six
    /// onsets on screen rows 0..27 / 28..54 / 55..81 / 82..108 / 109..135 /
    /// 136..159 with the delays 0/9/15/6/12/3 (docs/regression-m1006 §2.3).
    #[test]
    fn the_bars_light_the_row_after_the_one_they_write() {
        let mut w = WhiteBarsFadeState::new();
        for _ in 0..24 {
            w.step();
        }
        // The buffer's rows 0..26 are bar 0's (delay 0) and rows 27..53 bar 1's
        // (delay 9): the *screen's* row 27 carries the buffer's row 26 (bar 0,
        // fully lit by now) and row 28 the buffer's row 27 (bar 1's own, later
        // ramp) — with no shift row 27 would already be bar 1's.
        assert_eq!(w.lighten(1), 16, "bar 0 is fully lit: {}", w.lighten(1));
        assert_eq!(w.lighten(27), 16, "screen row 27 is still bar 0's last row");
        assert_eq!(w.lighten(28), 9, "row 28 is bar 1's own (delay-9) ramp");
    }


    #[test]
    fn the_angled_wipes_narrow_every_row_and_end() {
        let visible_px = |w: &AngledWipesState| -> i32 {
            (0..WIPE_HEIGHT).map(|y| w.visible(y as usize).map_or(0, |(a, b)| b - a)).sum()
        };
        let mut w = AngledWipesState::new();
        assert_eq!(visible_px(&w), 240 * 160, "every row starts fully visible");
        let mut frames = 0;
        let mut prev = visible_px(&w);
        loop {
            frames += 1;
            let done = w.step();
            let now = visible_px(&w);
            assert!(now <= prev, "frame {frames} grew the window: {prev} -> {now}");
            prev = now;
            assert_eq!(w.wipe() < ANGLED_WIPES, true, "sweep index");
            if done {
                break;
            }
            assert!(frames < 400, "the wipes never ended");
        }
        assert_eq!(prev, 0, "nothing is left visible");
        assert_eq!(frames, ANGLED_WIPE_FRAMES);
    }

    #[test]
    fn the_pokeball_trail_wipes_its_bands_and_ends() {
        let mut t = PokeballsTrailState::new(0);
        assert!(!t.step(), "PokeballsTrail_Init");
        assert!(!t.step(), "PokeballsTrail_Main");
        // The five balls own one 32-pixel band each, alternating sides from
        // the first ball's own `Random() & 1`.
        for (i, b) in t.balls().iter().enumerate() {
            assert_eq!(b.band(), (i as i32 * 32, i as i32 * 32 + 32), "band {i}");
            assert_eq!(b.side, (i % 2) as u8, "side {i}");
            assert!(b.active, "ball {i} starts out");
        }
        assert_eq!(t.balls()[0].x, -16, "the left edge, off-screen");
        assert_eq!(t.balls()[1].x, 256, "and the right edge");
        assert_eq!(t.balls()[0].black, None, "nothing written yet");
        // The last ball to leave is the third one (its own delay is the
        // longest, 32 frames), then its 272-pixel crossing at 8 px a frame
        // (34 frames): `PokeballsTrail_End` sees it gone on that same frame.
        let mut frames = 2;
        loop {
            frames += 1;
            if t.step() {
                break;
            }
            assert!(frames < 200, "the trail never ended");
        }
        assert_eq!(frames, 2 + 32 + 34);
        // The first ball has crossed its whole band: side 0 writes the columns
        // it enters, so its band reads black from the left edge to the column
        // it last wrote — the right-most tile column of the screen is never
        // written (the ROM's own `x <= DISPLAY_WIDTH` check).
        assert_eq!(t.balls()[0].black, Some((0, 240)));
        // `sSpriteAffineAnim_Pokeball1` turns the left-to-right ball the
        // other way (`AFFINEANIMCMD_FRAME(0, 0, -4, 1)`).
        assert_eq!(t.balls()[0].rot, ((4 << 8) * 34i32).wrapping_neg() as u32);
        assert!(t.balls().iter().all(|b| !b.active), "every ball left");
    }

    #[test]
    fn the_trail_balls_blacken_their_bands_as_they_enter() {
        // Ball 0 has no delay of its own: `Init`, `Main`, then a move a frame.
        // It enters the screen at x = 0 on its second move and only the
        // columns it is actually on start blackening (`if (sprite->x >= 0 …)`).
        let mut t = PokeballsTrailState::new(0);
        for _ in 0..5 {
            t.step();
        }
        assert_eq!(t.balls()[0].x, 8, "one tile column in");
        assert_eq!(t.balls()[0].black, Some((0, 8)), "the first column");
        for _ in 0..3 {
            t.step();
        }
        assert_eq!(t.balls()[0].x, 32);
        assert_eq!(t.balls()[0].black, Some((0, 32)), "four columns in");
        // Side 1 writes the other way: its band blackens from the column it
        // reaches to the right edge (the ROM's own `END X = DISPLAY_WIDTH`).
        let mut t = PokeballsTrailState::new(1);
        for _ in 0..8 {
            t.step();
        }
        assert_eq!(t.balls()[0].side, 1);
        // The ball writes the column it is on and then moves, so it leads its
        // own bar by one tile.
        assert_eq!(t.balls()[0].x, 208, "six tile columns in");
        assert_eq!(t.balls()[0].black, Some((216, 240)));
    }
}

#[cfg(test)]
mod trail_random_rom_tests {
    use super::*;
    #[test]
    fn shared_trail_draws_only_in_main_and_matches_original_spawn_records() {
        let lines: Vec<_> = include_str!("../../../docs/regression-trail-random-rom/trace.csv").lines().skip(1).collect();
        assert_eq!(lines.len(),1300);
        for chunk in lines.chunks_exact(5) {
            let rows: Vec<Vec<i64>> = chunk.iter().map(|l|l.split(',').map(|s|s.parse().unwrap()).collect()).collect();
            let mut rng=crate::encounters::EncounterRng::from_native_state(rows[0][0] as u32);
            let mut trail=PokeballsTrailState::new(0);
            assert!(!trail.step_shared(&mut rng));
            assert_eq!((rng.state(),rng.calls()),(rows[0][0] as u32,0),"Init has no draw");
            assert!(!trail.step_shared(&mut rng));
            assert_eq!((rng.state(),rng.calls()),(rows[0][1] as u32,1));
            for (ball,row) in trail.balls().iter().zip(&rows) {
                assert_eq!((ball.x,ball.y,ball.side,ball.delay),(row[4] as i32,row[5] as i32,row[6] as u8,row[7] as i32));
            }
            for _ in 0..100 {trail.step_shared(&mut rng);}
            assert_eq!((rng.state(),rng.calls()),(rows[0][1] as u32,1),"End/crossing never repeat selection");
        }
    }
}
