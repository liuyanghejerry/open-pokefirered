//! Experience for single battles and field menus.

use super::*;

/// `B_EXPBAR_NUM_TILES * 8` (src/battle_interface.c:1851-1852): the exp strip
/// is eight 8-px tiles wide.
pub const EXP_BAR_PIXELS: i32 = 64;

/// `Task_GiveExpWithExpBar`'s hold (src/battle_controller_player.c:1094-1097):
/// the bar sits still for `tExpTask_frames < 13` — the beat `SE_EXP` plays
/// over — before the first `MoveBattleBar`.
pub const EXP_BAR_HOLD: u32 = 13;

/// The level-up's own flash — the ROM's `B_ANIM_LVL_UP`
/// (`Special_LevelUp`, data/battle_anim_scripts.s:11034-11041), which is
/// `AnimTask_LoadHealthboxPalsForLevelUp` +
/// `AnimTask_FlashHealthboxOnLevelUp` (src/battle_anim_special.c:530-608):
/// one colour of the healthbox sprite's palette — entry 6, the box's frame —
/// is blended toward `RGB(20, 27, 31)` in the ROM's 5-bit space, stepped by
/// 2 every frame up to 16 and back down, then the palettes are freed and the
/// healthbox redrawn with the new level.
///
/// Measured off the ROM's own frames (Oak's lab: the bar's crawl lands at
/// 27479) — the blend's own frames are 27484..27499, and the redraw lands 23
/// frames after the landing:
///
/// ```text
///   L+0..L+4   no colour yet (the animation's own setup: SE_EXP_MAX, the
///              healthbox palettes, the flash task)
///   L+5..L+12  coefficient 2, 4, 6, 8, 10, 12, 14, 16   (the peak)
///   L+13..L+20 14, 12, 10, 8, 6, 4, 2, 0
///   L+21..L+22 nothing
///   L+23       the redrawn healthbox (`Task_UpdateLvlInHealthbox`) — the
///              level's number and the reset bar
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelFlash {
    /// Frames since the pass's bar landed.
    pub t: u32,
}

impl LevelFlash {
    /// The ROM redraws the healthbox on this frame after the landing
    /// (`Task_UpdateLvlInHealthbox` — the flash's task is gone by then).
    pub const END: u32 = 23;
    /// The colour the flash blends toward: `RGB(20, 27, 31)` in the ROM's
    /// 5-bit channels.
    pub const TARGET: [u8; 3] = [20, 27, 31];

    pub fn start() -> Self {
        Self { t: 0 }
    }

    /// `AnimTask_FlashHealthboxOnLevelUp_Step`'s `data[2]`: the blend
    /// coefficient, `0` while nothing is drawn.
    pub fn coeff(&self) -> u8 {
        match self.t {
            5..=12 => ((self.t - 4) * 2) as u8,
            13..=20 => ((20 - self.t) * 2) as u8,
            _ => 0,
        }
    }

    pub fn tick(&mut self) {
        self.t += 1;
    }

    /// The redraw's frame has come: the flash is over.
    pub fn done(&self) -> bool {
        self.t >= Self::END
    }
}

/// `BlendPalette`'s own arithmetic (src/palette.c): every 5-bit channel
/// moves `coeff/16` of the way to the target, truncated. `from` is the port's
/// 8-bit art colour, `to5` the ROM's own 5-bit channel value
/// (`LevelFlash::TARGET`).
pub fn blend5(from: u8, to5: u8, coeff: u8) -> u8 {
    let (f, t) = ((from >> 3) as i32, to5 as i32);
    let v = f + ((t - f) * coeff as i32) / 16;
    // Back to 8-bit the way the port's own art carries its channels
    // (`v * 255 / 31`), which is what the ROM's frames read back as.
    (v.clamp(0, 31) * 255 / 31) as u8
}

/// The healthbox palette entry the flash moves: `LoadHealthboxPalsForLevelUp`
/// allocates the healthbox's own palette and `AnimTask_FlashHealthboxOnLevelUp`
/// blends `OBJ_PLTT_ID(paletteNum) + 6` — entry 6, which in the port's baked
/// healthbox art is this colour (5-bit 10/13/12).
pub const LEVEL_FLASH_BASE: [u8; 3] = [82, 106, 98];

/// The "grew to level N" box — `Cmd_drawlvlupbox`'s states 3-10
/// (src/battle_script_commands.c:5695-5765). The mon that got the exp is in
/// battle, so the sliding banner is skipped (`IsMonGettingExpSentOut`,
/// :5667-5676) and what is left is:
///
/// * the user-frame window at `HandleBattleWindow(18, 7, 29, 19, WINDOW_BG1)`
///   — the frame ring at tiles (18,7)..(29,19) with the window's own field at
///   tiles (19,8)..(28,18) = screen (152, 64) 80x88 (`sStandardBattleWindow`
///   Templates[B_WIN_LEVEL_UP_BOX], src/battle_bg.c:251-259), drawn in the
///   *terrain* palette bank 1 for the frame and bank 5 for the text (the
///   four dynamic slots `LoadBattleMenuWindowGfx` writes,
///   src/battle_bg.c:692-700: 12/13 = RGB(9,9,9), 14 = RGB(31,31,31),
///   15 = RGB(26,25,25));
/// * page 1, the six stat rows as `before → after` deltas (`DrawLevelUpWindowPg1`,
///   src/pokemon_special_anim_scene.c:1495-1526): the name at x 0, the sign
///   at x 56, the number at x 68 (one digit) or 62 (two), each row 15 px
///   apart;
/// * page 2, the same rows with the new values (`DrawLevelUpWindowPg2`,
///   :1528-1560): the value right-aligned at x 74 / 68 / 62 by its width;
/// * a press flips the page (`SE_SELECT`), the next closes the box
///   (`Cmd_drawlvlupbox` states 6 and 8), and the script carries on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelUpBox {
    /// One row per stat in the box's own order — MAX. HP, ATTACK, DEFENSE,
    /// SP. ATK, SP. DEF, SPEED — carrying `after - before` and `after`
    /// (`GetMonLevelUpWindowStats`' stat order with the SP. ATK/SP. DEF/
    /// SPEED shuffle the draw functions do).
    pub rows: [(i16, u16); 6],
    /// 1 = the deltas, 2 = the new values.
    pub page: u8,
    /// Frames since the page came up (for tests and the port's own clock).
    pub t: u32,
}

impl LevelUpBox {
    pub fn new(rows: [(i16, u16); 6]) -> Self {
        Self { rows, page: 1, t: 0 }
    }
}

/// The window's field — `HandleBattleWindow(18, 7, 29, 19)` around it.
pub const LEVEL_BOX_X: i32 = 152;

pub const LEVEL_BOX_Y: i32 = 64;

pub const LEVEL_BOX_W: i32 = 80;

pub const LEVEL_BOX_H: i32 = 88;

/// The six rows' names, in the box's order. MAX. HP is the odd one: its
/// "MAX." prints in the *small* font and " HP" in FONT_NORMAL
/// (`gText_LevelUp_MaxHP` = `{FONT_SMALL}MAX.{FONT_NORMAL} HP`,
/// src/strings.c:914).
pub const LEVEL_BOX_ROWS: [&str; 6] = ["MAX.", "ATTACK", "DEFENSE", "SP. ATK", "SP. DEF", "SPEED"];

/// `GetMonLevelUpWindowStats`' own order (src/pokemon_special_anim.c:696-703):
/// max HP, attack, defense, **speed, sp. atk, sp. def** — the last three are
/// what the draw functions shuffle into the box's SP. ATK / SP. DEF / SPEED
/// rows.
pub fn level_box_stats(mon: &firered_data::Mon) -> [u16; 6] {
    [mon.max_hp, mon.attack, mon.defense, mon.speed, mon.sp_atk, mon.sp_def]
}

/// `DrawLevelUpWindowPg1`'s own shuffle (src/pokemon_special_anim_scene.c:
/// 1505-1512, page 2's `statsRearrange` at :1540-1547 the same): the box's
/// rows read MAX. HP, ATTACK, DEFENSE, SP. ATK, SP. DEF, SPEED, so stats 4
/// and 5 come before 3. Each row carries the delta and the new value.
pub fn level_box_rows(before: [u16; 6], after: [u16; 6]) -> [(i16, u16); 6] {
    let order = [0usize, 1, 2, 4, 5, 3];
    let mut rows = [(0i16, 0u16); 6];
    for (i, &s) in order.iter().enumerate() {
        rows[i] = (after[s] as i16 - before[s] as i16, after[s]);
    }
    rows
}

/// Numeric record committed by one EXP pass; moves stay live so prior
/// Summary choices cannot be overwritten by a precomputed award snapshot.
#[derive(Clone, Debug)]
pub struct ExpGrant {
    pub(super) party_slot: usize,
    pub(super) exp: u32,
    pub(super) level: u8,
    pub(super) stats: [u16; 6],
    pub(super) evs: [u8; 6],
    pub(super) friendship: u8,
}

/// One pass of the exp bar's crawl, exactly as `battleBars[battlerId]`'s exp
/// half holds it (src/battle_interface.c:581-588): `SetBattleBarStruct`'s
/// three values plus the level the healthbox prints while the pass runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpPass {
    /// `battleBars[].oldValue`: the exp already banked inside `level`.
    pub old: u32,
    /// `−battleBars[].receivedValue`: the exp this pass hands over (a
    /// positive value fills the bar to the right).
    pub gained: u32,
    /// `battleBars[].maxValue`: the whole level's length in exp.
    pub max: u32,
    /// The level in the healthbox — the ROM redraws the level together with
    /// the bar (`Task_UpdateLvlInHealthbox`), so the pass owns it.
    pub level: u8,
    /// The pass runs into the level's own end (`currExp + gainedExp >=
    /// expOnNextLvl`): its landing is what launches `BattleScript_LevelUp` —
    /// the healthbox flash first, then the redrawn box and the line.
    pub levels_up: bool,
    /// The HP and max HP the healthbox prints while the pass runs. The ROM's
    /// box follows the record, which `Task_GiveExpWithExpBar` only brings up
    /// to date on the pass's landing frame (`SetMonData` + `CalculateMonStats`
    /// at the −1), so a levelling pass shows the *old* numbers all the way
    /// through the crawl and the flash and the new ones from the redraw on.
    pub hp: (u16, u16),
}

/// One pass of the exp bar's crawl: the two player-controller tasks that
/// drive `battleBars[battlerId]` (`Task_PrepareToGiveExpWithExpBar` /
/// `Task_GiveExpWithExpBar`, src/battle_controller_player.c:1073-1131).
///
/// `MoveBattleBar` turns the pass into an increment —
/// `increment = gained / (pixels the pass has to cover)`, so about one pixel
/// per frame — and `CalcNewBarValue` walks `currValue` by it every frame until
/// it reaches the pass's end, where the next call answers −1 (the task's own
/// stop signal, and the frame the script's controller hands the battler back).
/// A level shorter than the strip (`maxValue < 64`) takes the ROM's fractional
/// branch instead, with `currValue` in Q_24_8.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpBar {
    pub(super) pass: ExpPass,
    /// `battleBars[].currValue` — exp, Q_24_8 while `max < 64`.
    pub(super) curr: i64,
    /// `MoveBattleBar`'s own increment: exp points per frame.
    pub(super) increment: i64,
    /// `tExpTask_frames`.
    pub(super) frames: u32,
    /// `MoveBattleBar` has run at least once: the strip is the bar's own now.
    /// Until then the healthbox still shows what it was showing when the pass
    /// was banked — `SetBattleBarStruct` alone does not draw.
    pub(super) stepped: bool,
    /// A gain banks its first pass before its own beat arrives (the record is
    /// already settled, M824): the strip shows that pass from then on, and
    /// nothing crawls until the beat replaces this with a ticking bar.
    pub(super) armed: bool,
    /// `CalcNewBarValue` answered −1: the pass is over and the strip sits at
    /// what it drew last.
    pub done: bool,
}

impl ExpBar {
    /// The gain's first pass, put up the moment the exp is banked
    /// (`Cmd_getexp` case 2/3): the ROM's healthbox still shows the *pre-gain*
    /// strip while the faint's own lines are up, so the bar holds that pass's
    /// start — level included — until its beat arrives.
    pub fn bank(pass: ExpPass) -> Self {
        let mut bar = Self::start(pass);
        bar.armed = true;
        bar.done = true;
        bar
    }

    /// Whether this bar is waiting for its own beat (`bank`).
    pub fn armed(&self) -> bool {
        self.armed
    }

    /// `Task_PrepareToGiveExpWithExpBar` + `MoveBattleBar`'s exp branch
    /// (src/battle_controller_player.c:1073-1090,
    /// src/battle_interface.c:1857-1876): `SetBattleBarStruct(max, old,
    /// -gained)` and the increment the task then walks the bar by.
    pub fn start(pass: ExpPass) -> Self {
        let max = pass.max.max(1);
        let old = pass.old.min(max);
        let target = old.saturating_add(pass.gained).min(max);
        // `GetReceivedValueInPixels` (:2135-2152): the pass's span in pixels.
        let px = |v: u32| (v as i64 * EXP_BAR_PIXELS as i64) / max as i64;
        let mut spent = (px(old) - px(target)).abs();
        if spent == 0 {
            spent = 1;
        }
        // `increment = abs(receivedValue / increment)` — truncating division
        // like the ROM's `s32 / u16`.
        let increment = (pass.gained as i64 / spent).abs();
        // `CalcNewBarValue`'s `currValue == -32768` seeding (:1962-1968): the
        // bar starts where the record is.
        let curr = q_seed(max, old);
        // …and its very first call already answers −1 when the pass has
        // nowhere to go, which is the redraw `Task_UpdateLvlInHealthbox` runs
        // after a level-up (`SetBattleBarStruct(max, 0, 0)`, drawn once and
        // done) just as much as a bar that is somehow already full.
        let done = if max < EXP_BAR_PIXELS as u32 {
            target as i64 == (curr >> 8) && (curr & 0xFF) == 0
        } else {
            target as i64 == curr
        };
        Self {
            pass,
            curr,
            increment,
            frames: 0,
            stepped: false,
            armed: false,
            done,
        }
    }

    /// The level the healthbox prints while this bar is up.
    pub fn level(&self) -> u8 {
        self.pass.level
    }

    /// Whether this pass runs into the level's own end — its landing is what
    /// launches the level-up (`LevelFlash`, `BattleScript_LevelUp`).
    pub fn levels_up(&self) -> bool {
        self.pass.levels_up
    }

    /// The HP and max HP the healthbox prints while this pass is up.
    pub fn hp(&self) -> (u16, u16) {
        self.pass.hp
    }

    /// The max HP the HP bar's fill is measured against.
    pub fn max_hp(&self) -> u16 {
        self.pass.hp.1
    }

    /// The pass's end (`newValue = oldValue - receivedValue`, clamped) — the
    /// value the bar crawls to.
    pub fn target(&self) -> u32 {
        self.pass.old.saturating_add(self.pass.gained).min(self.pass.max)
    }

    /// One frame of `Task_GiveExpWithExpBar` (:1092-1131): hold 13 frames,
    /// then `MoveBattleBar` once per frame.
    pub fn tick(&mut self) {
        if self.done {
            return;
        }
        if self.frames < EXP_BAR_HOLD {
            self.frames += 1;
            return;
        }
        self.stepped = true;
        if self.step() == -1 {
            self.done = true;
        }
    }

    /// `CalcNewBarValue` (src/battle_interface.c:1960-2032) — the exp bar
    /// always fills to the right (`receivedValue < 0`), so only that half of
    /// each branch is reachable. Returns the ROM's own value: −1 once the bar
    /// has reached the pass's end, otherwise the value it just moved to.
    pub(super) fn step(&mut self) -> i64 {
        let target = self.target() as i64;
        if self.pass.max < EXP_BAR_PIXELS as u32 {
            if target == (self.curr >> 8) && (self.curr & 0xFF) == 0 {
                return -1;
            }
            // `incrementInQ = Q_24_8(maxValue) / totalPixels`.
            let increment_in_q = ((self.pass.max as i64) << 8) / EXP_BAR_PIXELS as i64;
            self.curr += increment_in_q;
            let mut ret = self.curr >> 8;
            if ret >= target {
                self.curr = target << 8;
                ret = target;
            }
            ret
        } else {
            if target == self.curr {
                return -1;
            }
            self.curr += self.increment;
            if self.curr > target {
                self.curr = target;
            }
            self.curr
        }
    }

    /// `CalcBarFilledPixels` (:2034-2078) plus `MoveBattleBarGraphically`'s
    /// MAX_LEVEL rule (:1930-1938): how many of the strip's 64 pixels the bar
    /// lights right now. Before the task's first `MoveBattleBar` the strip is
    /// still the one the healthbox was drawn with, so the value it is heading
    /// for must not colour it yet (the "at least one pixel" floor belongs to
    /// the move, not to the banked pass).
    pub fn filled_pixels(&self) -> i32 {
        let target = if self.stepped { self.target() } else { self.pass.old };
        filled_pixels(
            self.pass.max,
            self.curr,
            target,
            self.pass.level >= 100,
        )
    }
}

/// `CalcNewBarValue`'s `currValue == -32768` seeding (:1962-1968): the bar's
/// value lives in Q_24_8 while the level is shorter than the strip and in
/// plain exp otherwise.
pub(super) fn q_seed(max: u32, value: u32) -> i64 {
    if max < EXP_BAR_PIXELS as u32 {
        (value as i64) << 8
    } else {
        value as i64
    }
}

/// `CalcBarFilledPixels` (:2034-2078): `currValue * totalPixels / maxValue`
/// in the ROM's own integer arithmetic (Q_24_8 first while the level is
/// shorter than the strip), with its floor — a bar that is heading somewhere
/// but has not covered a whole pixel yet still lights the strip's first one
/// (`if (numPixelsToFill == 0 && newValue > 0) filledPixels[0] = 1`).
/// `curr` is the seeded bar value (`q_seed`), `target` the value it is
/// heading for.
///
/// `MoveBattleBarGraphically` then blanks the whole strip at MAX_LEVEL
/// (`if (level == MAX_LEVEL) filledPixels[i] = 0`), which the `max_level`
/// flag carries.
pub(super) fn filled_pixels(max: u32, curr: i64, target: u32, max_level: bool) -> i32 {
    if max_level {
        return 0;
    }
    let max = max.max(1) as i64;
    let left = if max < EXP_BAR_PIXELS as i64 {
        (curr * EXP_BAR_PIXELS as i64 / max) >> 8
    } else {
        curr * EXP_BAR_PIXELS as i64 / max
    };
    if left == 0 && target > 0 {
        return 1;
    }
    left.clamp(0, EXP_BAR_PIXELS as i64) as i32
}

/// The strip the healthbox shows when no gain is playing out:
/// `UpdateHealthboxAttribute`'s HEALTHBOX_EXP_BAR block
/// (src/battle_interface.c:1801-1812) banks `SetBattleBarStruct(maxExpBarValue,
/// exp - currLevelExp, 0)` and `MoveBattleBar` answers −1 on its first call,
/// leaving the record's own fill in the strip.
pub fn exp_bar_rest_pixels(
    growth: &firered_data::Growth,
    species: &str,
    level: u8,
    exp: u32,
) -> i32 {
    if level >= 100 {
        return 0;
    }
    let base = growth.exp_for_level(species, level);
    let next = growth.exp_for_level(species, level + 1);
    let max = next.saturating_sub(base);
    let old = exp.saturating_sub(base);
    filled_pixels(max, q_seed(max, old), old, false)
}

/// `drawlvlupbox`'s box (`Cmd_drawlvlupbox` states 3-8,
/// src/battle_script_commands.c:5695-5760): the user window at tiles
/// (18,7)..(29,19) — its field at (19,8) 10x11 = screen (152, 64) 80x88 — and
/// the six stat rows inside it.
///
/// The rows are `DrawLevelUpWindowPg1/Pg2`
/// (src/pokemon_special_anim_scene.c:1495-1560): each row is 15 px below the
/// last, the name at the field's left edge, and the number right of it —
/// page 1 carries the delta (`+`/`-` at x 56, the number at x 68 for one
/// digit and 62 for two), page 2 the new value right-aligned by its own width
/// (x 74 / 68 / 62). The colours are the four dynamic slots
/// `LoadBattleMenuWindowGfx` fills (src/battle_bg.c:696-700): the ink is
/// `RGB(9,9,9)`, the shadow `RGB(26,26,25)`, on the window's own white field.
pub(crate) fn draw_level_up_box(fb: &mut FrameBuffer, up_box: LevelUpBox) {
    draw_user_window(fb, LEVEL_BOX_X, LEVEL_BOX_Y, LEVEL_BOX_W, LEVEL_BOX_H);
    let ink = Rgba::rgb(74, 74, 74);
    let shadow = Rgba::rgb(214, 214, 206);
    for i in 0..up_box.rows.len() {
        let row_y = LEVEL_BOX_Y + i as i32 * 15;
        let name = LEVEL_BOX_ROWS[i];
        if i == 0 {
            // `{FONT_SMALL}MAX.{FONT_NORMAL} HP` (src/strings.c:914).
            draw_text_small(fb, LEVEL_BOX_X, row_y, name, ink, shadow);
            let w = firered_data::SmallFont::text_width(name);
            draw_text_shadow_ls(fb, LEVEL_BOX_X + w, row_y, " HP", ink, shadow, 0);
            continue;
        }
        draw_text_shadow_ls(fb, LEVEL_BOX_X, row_y, name, ink, shadow, 0);
    }
    for (i, &(delta, value)) in up_box.rows.iter().enumerate() {
        let row_y = LEVEL_BOX_Y + i as i32 * 15;
        if up_box.page == 1 {
            let sign = if delta >= 0 { "+" } else { "-" };
            draw_text_small(fb, LEVEL_BOX_X + 56, row_y, sign, ink, shadow);
            // `textbuf[0] = CHAR_SPACE;` then the digits at `textbuf + 1`,
            // printed from x 68 (one digit) or 62 (two) — so the numbers line
            // up on their right edge (`DrawLevelUpWindowPg1`, :1519-1524).
            let mag = delta.unsigned_abs();
            let text = format!(" {mag}");
            let x = if mag < 10 { 68 } else { 62 };
            draw_text_shadow_ls(fb, LEVEL_BOX_X + x, row_y, &text, ink, shadow, 0);
        } else {
            let digits = if value >= 100 {
                3
            } else if value >= 10 {
                2
            } else {
                1
            };
            let x = 6 * (4 - digits as i32);
            draw_text_shadow_ls(fb, LEVEL_BOX_X + 56 + x, row_y, &value.to_string(), ink, shadow, 0);
        }
    }
}

impl Battle {

    pub fn move_learning_mon(&self)->Option<(usize,Mon)> {
        let (who,_)=self.move_learn.as_ref()?;
        let slot=self.origin.iter().position(|idx|idx==who)?;
        let mut mon=self.party.get(slot)?.clone();
        if slot==0 {
            mon.hp=self.player.hp;mon.status=Some(self.player_status);
            if !self.player_moves_are_transformed() {sync_battle_pp(&mut mon,&self.player.moves);}
        }
        Some((*who,mon))
    }

    /// Commit the Summary choice without resuming the suspended script.
    /// Temporary battle moves cannot overwrite the permanent party record.
    pub(crate) fn commit_live_move_learning(&mut self, choice: Option<usize>, dex: &Pokedex) -> Option<Option<String>> {
        let (who, name) = self.move_learn.clone()?;
        let slot = self.origin.iter().position(|idx| *idx == who)?;
        let Some(index) = choice else { return Some(None); };
        let old = self.party[slot].moves.get(index)?.0.clone();
        if crate::bag_use::is_hm_move_name(&old) { return None; }
        let pp = dex.move_(&name).map(|m| m.pp).unwrap_or(0);
        self.party[slot].moves[index] = (name.clone(), pp);
        self.party[slot].pp_ups[index] = 0;
        if !self.party[slot].known_moves.contains(&old) { self.party[slot].known_moves.push(old.clone()); }
        if slot == 0 && !self.player_moves_are_transformed()
            && self.player.moves.get(index).is_some_and(|m| m.0 == old) {
            self.player.moves[index] = (name, pp);
            self.player.pp_ups[index] = 0;
        }
        Some(Some(old))
    }

    /// VARIOUS_UPDATE_CHOICE_MOVE_ON_LVL_UP follows the learned printer and
    /// waitmessage, not the Summary write. A transformed moveset stays live.
    pub(crate) fn update_learning_choice_lock(&mut self) {
        let Some((who, _)) = self.move_learn.as_ref() else { return; };
        if self.origin.first() == Some(who)
            && self.player_choiced.as_ref().is_some_and(|name|
                !self.player.moves.iter().any(|m| &m.0 == name)) {
            self.player_choiced = None;
        }
    }

    pub(crate) fn resume_live_move_learning(&mut self) {
        self.move_learn.take().expect("completed live lesson");
        self.script_pos += 1;
        self.phase = BattlePhase::Resolving { t: 0 };
        self.apply_step_text();
    }

    /// Existing synchronous callers retain their queued presentation. Game
    /// uses the same commit above, then the live original result commands.
    pub fn finish_move_learning(&mut self, choice: Option<usize>, dex: &Pokedex) -> bool {
        let Some((who, name)) = self.move_learn.clone() else { return false; };
        let Some(old) = self.commit_live_move_learning(choice, dex) else { return false; };
        let slot = self.origin.iter().position(|idx| *idx == who).unwrap();
        let label = move_label(&name);
        let mon = self.party[slot].display_name().to_string();
        if let Some(old) = old {
            self.script.splice(self.script_pos+1..self.script_pos+1, [
                Step::LearnMoveText { text: "{PAUSE 32}1, {PAUSE 15}2, and{PAUSE 15}… {PAUSE 15}… {PAUSE 15}… {PAUSE 15}{PLAY_SE}{SE_BALL_BOUNCE_1}Poof!".into(), learned: false },
                Step::LearnMoveText { text: format!("{mon} forgot\\n{}.", move_label(&old)), learned: false },
                Step::LearnMoveText { text: "And…".into(), learned: false },
                Step::LearnMoveText { text: format!("{mon} learned\\n{label}!{{WAIT_SE}}"), learned: true },
            ]);
        } else {
            self.script.insert(self.script_pos+1, Step::LearnMoveText { text: format!("{mon} did not learn\\n{label}."), learned: false });
        }
        self.resume_live_move_learning();
        true
    }

    /// `Cmd_getexp` (src/battle_script_commands.c:3113-3230) at the faint: the
    /// exp lands *inside* the battle, on the party record
    /// (`gPlayerParty[i]`, the same object the overworld owns), one recipient
    /// at a time, each with the ROM's own line. A level-up refreshes the
    /// battle mon's copy from the party record the way case 4's block does
    /// (`gBattleMons[0]`, :3319-3337: level, HP, max HP and the five stats) so
    /// the rest of the fight sees the new numbers.
    ///
    /// This plans the numeric passes without updating the party. A pass
    /// commits on its landing (bench passes commit without a bar), then its
    /// level-up box and live move checks run before the next pass. Evolution
    /// eligibility is banked at that commit, for the field's won-battle gate.
    pub(super) fn grant_faint_exp(&mut self, dex: &Pokedex) -> Vec<Step> {
        let mut steps = Vec::new();
        if !self.grants_exp {return steps;}
        let Some((species, level, _)) = self.fainted_enemies.last().cloned() else {return steps;};
        let Some(sp) = dex.species(&species) else {return steps;};
        let growth = dex.growth();
        self.planned_exp_records.resize(self.party.len(),None);
        let mut planned:Vec<_>=self.party.iter().enumerate().map(|(slot,mon)|
            self.planned_exp_records[slot].as_ref().unwrap_or(mon).clone()).collect();
        if let Some(active)=planned.first_mut() {
            active.hp=self.player.hp;
            active.held_item=self.single_party_item(0);
        }
        if self.pokedude.is_none() {
            if let Some((tid, pname)) = &self.obedience.identity {
                for m in &mut planned {
                    if !m.ot_name.is_empty() {
                        m.traded = m.ot_id != *tid || !pname.starts_with(&m.ot_name);
                    }
                }
            }
        }
        let sent: Vec<_> = (0..self.party.len()).filter(|s|self.sent_in[*s]).collect();
        let awards = firered_data::battle::exp_awards(&planned,
            growth.exp_gain(sp.exp_yield, level), &sent, self.is_trainer);
        if !self.is_trainer && self.party.iter().enumerate().any(|(i,m)|
            m.level<100 && (self.sent_in.get(i).copied().unwrap_or(false)
                || m.held_behavior()==Some("EXP_SHARE"))) {
            steps.push(Step::WildVictoryMusic);
        }
        for award in awards {
            let slot = award.slot;
            let first_award=self.planned_exp_records[slot].is_none();
            let mut scratch = planned[slot].clone();
            if slot == 0 {
                scratch.hp = self.player.hp;
                scratch.status = Some(self.player_status);
            }
            let macho = scratch.held_behavior()==Some("MACHO_BRACE");
            firered_data::growth::gain_evs_with_pokerus(&mut scratch.evs, &sp.ev_yield, macho, scratch.pokerus);
            let name = scratch.display_name().to_string();
            let word = if award.boosted {"gained a boosted"} else {"gained"};
            let mut line = Some(format!("{name} {word}\n{} EXP. Points!",award.gained));
            let mut remaining = award.gained;
            let mut beats = Vec::new();
            while remaining>0 && scratch.level<100 {
                let base = growth.exp_for_level(&scratch.species,scratch.level);
                let next = growth.exp_for_level(&scratch.species,scratch.level+1);
                let chunk = remaining.min(next.saturating_sub(scratch.exp));
                if next<=base || chunk==0 {break;}
                let pass = ExpPass {
                    old:scratch.exp.saturating_sub(base), gained:chunk, max:next-base,
                    level:scratch.level, levels_up:chunk==next.saturating_sub(scratch.exp),
                    hp:(scratch.hp,scratch.max_hp),
                };
                let before = level_box_stats(&scratch);
                // Only numeric results are planned here. Actual moves are
                // checked at each LearnMoveAsk after the preceding choice.
                growth.grant_exp(&mut scratch,chunk,dex);
                let grant = ExpGrant {party_slot:slot,exp:scratch.exp,level:scratch.level,
                    stats:level_box_stats(&scratch),evs:scratch.evs,friendship:scratch.friendship};
                if slot==0 && first_award && beats.is_empty() {self.exp_bar=Some(ExpBar::bank(pass));}
                beats.push(Step::ExpBar {text:line.take(),pass:(slot==0).then_some(pass),
                    level_up:false,grant:Some(grant)});
                remaining-=chunk;
                if !pass.levels_up {break;}
                let level = scratch.level;
                beats.push(Step::ExpBar {
                    text:Some(format!("{name} grew to\nLV. {level}!")),
                    pass:(slot==0).then_some(ExpPass {old:0,gained:0,
                        max:growth.exp_for_level(&scratch.species,level+1)
                            .saturating_sub(growth.exp_for_level(&scratch.species,level)),
                        level,levels_up:false,hp:(scratch.hp,scratch.max_hp)}),
                    level_up:true,grant:None,
                });
                beats.push(Step::LevelUpBox {rows:level_box_rows(before,level_box_stats(&scratch))});
                for name in growth.moves_at_exact_level(&scratch.species,level) {
                    beats.push(Step::LearnMoveAsk {party_slot:slot,name});
                }
            }
            if let Some(text)=line {beats.push(Step::ShowText(text));}
            self.planned_exp_records[slot]=Some(scratch);
            steps.extend(beats);
        }
        steps
    }

    pub(super) fn commit_exp_grant(&mut self, grant: ExpGrant) {
        let slot=grant.party_slot;
        let before=level_box_stats(&self.party[slot]);
        let old_level=self.party[slot].level;
        let mon=&mut self.party[slot];
        if slot==0 {mon.hp=self.player.hp;mon.status=Some(self.player_status);}
        mon.exp=grant.exp;mon.level=grant.level;mon.evs=grant.evs;mon.friendship=grant.friendship;
        let [max_hp,attack,defense,speed,sp_atk,sp_def]=grant.stats;
        if grant.level>old_level && mon.hp>0 {mon.hp=mon.hp.saturating_add(max_hp.saturating_sub(before[0])).min(max_hp);}
        mon.max_hp=max_hp;mon.attack=attack;mon.defense=defense;
        mon.speed=speed;mon.sp_atk=sp_atk;mon.sp_def=sp_def;
        if slot==0 {self.player.exp=mon.exp;}
        if slot==0 && self.player.hp>0 && grant.level>old_level {
            self.player.level=mon.level;
            // The debug weaken tool explicitly boosts the active copy. Keep
            // that tool's overrides; ordinary play refreshes all native stats.
            if self.weaken_to.is_none() {
                self.player.hp=mon.hp;self.player.max_hp=max_hp;
                self.player.attack=attack;self.player.defense=defense;self.player.speed=speed;
                self.player.sp_atk=sp_atk;self.player.sp_def=sp_def;
            } else {
                self.player.hp=self.player.hp.saturating_add(max_hp.saturating_sub(before[0])).min(self.player.max_hp);
                mon.hp=self.player.hp;
            }
        }
        if self.planned_exp_records.get(slot).and_then(Option::as_ref).is_some_and(|planned|planned.exp==grant.exp) {
            self.planned_exp_records[slot]=None;
        }
        if grant.level>old_level {
            let who=self.origin.get(slot).copied().unwrap_or(slot);
            let growth=firered_data::Growth::load();
            if let Some(to)=growth.evolve_normal_target(mon) {
                if !self.exp_evolutions.iter().any(|(idx,_,_)|*idx==who) {
                    self.exp_evolutions.push((who,mon.species.clone(),to));
                }
            }
        }
    }

    pub(super) fn tick_exp_bar(&mut self) {
        // Cmd_getexp waits for its gain-string controller before preparing
        // the bar task. Tiny awards must not finish while text is printing.
        if matches!(self.script.get(self.script_pos),Some(Step::ExpBar {text:Some(_),pass:Some(p),level_up:false,..}) if p.gained>0) && !self.message_typed() {return;}
        let Some(bar)=&mut self.exp_bar else {return;};
        if self.exp_sound_pending && !bar.armed() {
            self.exp_sound_pending=false;
            self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_EXP));
        }
        let was_done=bar.done;
        bar.tick();
        let landed=!was_done && bar.done;
        let levels_up=bar.levels_up();
        if landed {
            if let Some(grant)=self.pending_exp_grant.take() {self.commit_exp_grant(grant);}
            if levels_up {
                self.level_flash=Some(LevelFlash::start());
                self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_EXP_MAX));
            }
        }
    }

    /// One frame of the level-up's flash (`LevelFlash`).
    pub(super) fn tick_level_flash(&mut self) {
        if let Some(flash) = &mut self.level_flash {
            flash.tick();
            if flash.done() {
                self.level_flash = None;
            }
        }
        if let Some(up_box) = &mut self.level_box {
            up_box.t = up_box.t.saturating_add(1);
        }
    }
}
