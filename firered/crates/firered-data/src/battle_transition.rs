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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SliceState {
    pub effect_x: i32,
    pub speed: i32,
    pub accel: i32,
}

impl SliceState {
    /// `Slice_Init`: `tSpeed = 1 << 8`, `tAccel = 1`.
    pub fn new() -> Self {
        Self { effect_x: 0, speed: 1 << 8, accel: 1 }
    }

    /// One frame of `Slice_Main`; `true` once the push reached the screen.
    pub fn step(&mut self, screen_width: i32) -> bool {
        self.effect_x += self.speed >> 8;
        if self.effect_x > screen_width {
            self.effect_x = screen_width;
        }
        if self.speed <= 0xFFF {
            self.speed += self.accel;
        }
        if self.accel < 128 {
            self.accel <<= 1;
        }
        self.effect_x >= screen_width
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
pub struct ClockwiseWipeState {
    /// `gScanlineEffectRegBuffers[0]`: the windows this frame's sweep painted.
    work: [u16; WIPE_ROWS],
    /// `gScanlineEffectRegBuffers[1]`: the VBlank copy the scanlines read.
    scan: [u16; WIPE_ROWS],
    state: WipeState,
    /// `tWipeCurrX` / `tWipeCurrY`: the sweep's own cursor.
    curr_x: i32,
    curr_y: i32,
    /// `tWipeEndX` / `tWipeEndY`: where this frame's sweep ends.
    end_x: i32,
    end_y: i32,
    /// `tWipeXMove` / `tWipeYMove` / `tWipeXDist` / `tWipeYDist` / `tWipeTemp`.
    x_move: i32,
    y_move: i32,
    x_dist: i32,
    y_dist: i32,
    temp: i32,
    fade_black: bool,
}

impl ClockwiseWipeState {
    pub fn new() -> Self {
        Self {
            work: [0; WIPE_ROWS],
            scan: [win_range(WIPE_WIDTH + 3, WIPE_WIDTH + 4); WIPE_ROWS],
            state: WipeState::Init,
            curr_x: 0,
            curr_y: 0,
            // `ClockwiseWipe_Init`'s `tWipeEndX = DISPLAY_WIDTH / 2`.
            end_x: WIPE_WIDTH / 2,
            end_y: 0,
            x_move: 0,
            y_move: 0,
            x_dist: 0,
            y_dist: 0,
            temp: 0,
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
    pub fn black_span(&self, y: usize) -> Option<(i32, i32)> {
        let value = *self.scan.get(y)?;
        let x1 = (value >> 8) as i32;
        let mut x2 = (value & 0xFF) as i32;
        // GBATEK: "Garbage values of X2>240 or X1>X2 are interpreted as
        // X2=240" — an inverted pair blackens from X1 to the right edge.
        if x1 > x2 {
            x2 = WIPE_WIDTH;
        }
        if x1 >= WIPE_WIDTH || x2 <= x1 {
            return None;
        }
        Some((x1, x2.min(WIPE_WIDTH)))
    }

    /// `InitBlackWipe`: aim the cursor at `(end_x, end_y)` and set up the
    /// fractional stepping.
    fn init_black_wipe(&mut self, start_x: i32, start_y: i32, end_x: i32, end_y: i32, step: i32) {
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
    fn update_black_wipe(&mut self, x_exact: bool, y_exact: bool) -> bool {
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

    /// `do { …write… } while (!UpdateBlackWipe(…))` — the form `TopRight`,
    /// `Bottom` and `TopLeft` use: the write comes first, the step last.
    fn sweep_write_first(&mut self, mut write: impl FnMut(&mut Self)) {
        let mut guard = 0;
        loop {
            write(self);
            guard += 1;
            if self.update_black_wipe(true, true) || guard >= WIPE_SWEEP_LIMIT {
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
            finished = self.update_black_wipe(true, true);
        }
    }

    fn write_row(&mut self, start: i32, end: i32) {
        let y = self.curr_y as usize;
        self.work[y] = win_range(start, end);
    }

    /// `ClockwiseWipe_TopRight`: sweep from the centre to `(tWipeEndX, 0)`,
    /// black from the centre line rightward to the cursor.
    fn top_right(&mut self) {
        self.init_black_wipe(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, self.end_x, 0, 1);
        self.sweep_write_first(|s| s.write_row(WIPE_WIDTH / 2, s.curr_x + 1));
        self.end_x += 32;
        if self.end_x >= WIPE_WIDTH {
            self.end_y = 0;
            self.state = WipeState::Right;
        }
    }

    /// `ClockwiseWipe_Right`: sweep from the centre to `(240, tWipeEndY)`;
    /// while the target is above the middle the black runs from the centre to
    /// the cursor, past it from the cursor to the right edge.
    fn right(&mut self) {
        self.init_black_wipe(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, WIPE_WIDTH, self.end_y, 1);
        let mut start = 0;
        let mut end = 0;
        self.sweep_update_last(|s| {
            start = WIPE_WIDTH / 2;
            end = s.curr_x + 1;
            if s.end_y >= WIPE_HEIGHT / 2 {
                start = s.curr_x;
                end = WIPE_WIDTH;
            }
            s.write_row(start, end);
        });
        self.end_y += 16;
        if self.end_y >= WIPE_HEIGHT {
            self.end_x = WIPE_WIDTH;
            self.state = WipeState::Bottom;
        } else {
            // The rows below the sweep take the last window too.
            while self.curr_y < self.end_y {
                self.curr_y += 1;
                self.write_row(start, end);
            }
        }
    }

    /// `ClockwiseWipe_Bottom`: sweep from the centre to `(tWipeEndX, 160)`,
    /// black from the cursor to the right edge.
    fn bottom(&mut self) {
        self.init_black_wipe(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, self.end_x, WIPE_HEIGHT, 1);
        self.sweep_write_first(|s| s.write_row(s.curr_x, WIPE_WIDTH));
        self.end_x -= 32;
        if self.end_x <= 0 {
            self.end_y = WIPE_HEIGHT;
            self.state = WipeState::Left;
        }
    }

    /// `ClockwiseWipe_Left`: sweep from the centre to `(0, tWipeEndY)`, black
    /// from the cursor to the right edge. Once the target is in the top half
    /// the pair goes inverted (`start = 120, end = cursor`), which the
    /// hardware repairs to "the right half" — the ROM's own not-displayed
    /// stretch.
    fn left(&mut self) {
        self.init_black_wipe(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, 0, self.end_y, 1);
        let mut start = 0;
        let mut end = 0;
        self.sweep_update_last(|s| {
            end = (s.work[s.curr_y as usize] & 0xFF) as i32;
            start = s.curr_x;
            if s.end_y <= WIPE_HEIGHT / 2 {
                start = WIPE_WIDTH / 2;
                end = s.curr_x;
            }
            s.write_row(start, end);
        });
        self.end_y -= 16;
        if self.end_y <= 0 {
            self.end_x = 0;
            self.state = WipeState::TopLeft;
        } else {
            // The rows above the sweep take the last window too.
            while self.curr_y > self.end_y {
                self.curr_y -= 1;
                self.write_row(start, end);
            }
        }
    }

    /// `ClockwiseWipe_TopLeft`: sweep from the centre to `(tWipeEndX, 0)`;
    /// while the cursor is left of the centre the pair is inverted (the right
    /// half), and once it crosses, the whole row.
    fn top_left(&mut self) {
        self.init_black_wipe(WIPE_WIDTH / 2, WIPE_HEIGHT / 2, self.end_x, 0, 1);
        self.sweep_write_first(|s| {
            let mut start = WIPE_WIDTH / 2;
            let mut end = s.curr_x;
            if s.curr_x >= WIPE_WIDTH / 2 {
                start = 0;
                end = WIPE_WIDTH;
            }
            s.write_row(start, end);
        });
        self.end_x += 32;
        if self.curr_x > WIPE_WIDTH / 2 {
            self.state = WipeState::End;
        }
    }

    /// `FadeScreenBlack` has run: `winOut`/the backdrop are black for the
    /// battle behind the fade.
    pub fn faded_black(&self) -> bool {
        self.fade_black
    }
}

impl Default for ClockwiseWipeState {
    fn default() -> Self {
        Self::new()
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
        assert_eq!((s.effect_x, s.speed, s.accel), (0, 256, 1));
        // `tSpeed` starts at 1 px a frame and climbs before it widens: the
        // first frames are 1 px each, then 2, then 4 …
        for expected in [1, 2, 3, 4, 5] {
            assert!(!s.step(240));
            assert_eq!(s.effect_x, expected);
        }
        // speed 256 +1 +2 +4 +8 +16 = 287 after five frames, the accel
        // doubling behind it (1 → 32).
        assert_eq!(s.speed, 287, "tSpeed grew by the accel each frame");
        assert_eq!(s.accel, 32, "and the accel doubled");
        let mut frames = 3;
        while !s.step(240) {
            frames += 1;
            assert!(frames < 200, "the push never reached the screen");
        }
        assert_eq!(s.effect_x, 240);
        // …and it stays capped afterwards.
        s.step(240);
        assert_eq!(s.effect_x, 240);
    }

    #[test]
    fn the_wipe_windows_decode_per_gbatek() {
        // `WIN0H`'s pair as the hardware reads it: `X2` is the rightmost
        // coordinate *plus one*, and the "garbage" pairs the ROM's own comment
        // calls out are repaired to the right edge.
        let mut w = ClockwiseWipeState::new();
        assert_eq!(w.black_span(0), None, "the init seed is off-screen");
        w.scan[10] = win_range(120, 121);
        assert_eq!(w.black_span(10), Some((120, 121)), "X2 is exclusive");
        w.scan[11] = win_range(0, 0);
        assert_eq!(w.black_span(11), None, "the all-zero pair shows nothing");
        w.scan[12] = win_range(120, 100);
        assert_eq!(w.black_span(12), Some((120, 240)), "X1 > X2 → X2 = 240");
        w.scan[13] = win_range(0, 240);
        assert_eq!(w.black_span(13), Some((0, 240)), "a whole scanline");
        w.scan[14] = win_range(240, 241);
        assert_eq!(w.black_span(14), None, "the left edge is off-screen");
        assert_eq!(w.black_span(200), None, "past the buffer's own rows");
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
        // touched hold the all-zero pair, which shows nothing.
        assert_eq!(
            first,
            Some((None, Some((120, 121)), None)),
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
}
