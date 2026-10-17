//! The Game Corner slot machine (`src/slot_machine.c`): the reel strips, the
//! payout table, the match check and the "biased stop" the ROM uses to steer a
//! spin, all as pure functions (the `summary::flip_phase` /
//! `berry_pouch::wobble_angle` style), plus the machine's own state machine.
//!
//! Entry: the map's signs `CeladonCity_GameCorner_EventScript_SlotMachineN`
//! (data/maps/CeladonCity_GameCorner/scripts.inc:233-387) ask
//! "A slot machine! Want to play?" and, on YES, run
//! `specialvar VAR_RESULT, GetRandomSlotMachineId` + `playslotmachine VAR_RESULT`
//! (scripts.inc:243-261) — the machine id is a *random* one, the sign's own
//! `setvar VAR_0x8004, N` is never read.
//!
//! Every rule below cites the decomp line it comes from; the ROM's own quirks
//! (the "check reel 0's column" bug in `TwoReelBiasCheck`/`OneReelBiasCheck`,
//! the missing `break` in `case 2` there) are reproduced rather than fixed,
//! and are called out where they bite.
//!
//! The independent callback/task controller is in `slot_machine_runtime`;
//! the source artwork, palettes and scanline effects are drawn by
//! `slot_machine_render`. Game owns field reconstruction and script resumption.

use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::{GbButton, InputState};

#[cfg(test)]
#[path = "../../../../assets/recreation-input-platform/app-tests/slot_machine.rs"]
mod input_platform_slot_machine_tests;
use firered_data::{sfx, EncounterRng};

use crate::battle;
use crate::sfx::SfxBus;

pub const NUM_REELS: usize = 3;
/// `REEL_LENGTH` (src/slot_machine.c:17).
pub const REEL_LENGTH: usize = 21;
/// `NUM_MATCH_LINES` (src/slot_machine.c:24): 3 horizontal, 2 diagonal.
pub const NUM_MATCH_LINES: usize = 5;

// `enum { ICON_… }` (src/slot_machine.c:51-59). Psyduck is Slowpoke in LG,
// Magnemite is Voltorb and Shellder is Staryu — FireRed's names are used here.
pub const ICON_7: u8 = 0;
pub const ICON_ROCKET: u8 = 1;
pub const ICON_PIKACHU: u8 = 2;
pub const ICON_PSYDUCK: u8 = 3;
pub const ICON_CHERRIES: u8 = 4;
pub const ICON_MAGNEMITE: u8 = 5;
pub const ICON_SHELLDER: u8 = 6;

// `enum { PAYOUT_… }` (src/slot_machine.c:61-70) — also the icon-attribute
// ids `TestReelIconAttribute` reads.
pub const PAYOUT_NONE: u8 = 0;
pub const PAYOUT_CHERRIES2: u8 = 1;
pub const PAYOUT_CHERRIES3: u8 = 2;
pub const PAYOUT_MAGSHELL: u8 = 3;
pub const PAYOUT_PIKAPSY: u8 = 4;
pub const PAYOUT_ROCKET: u8 = 5;
pub const PAYOUT_7: u8 = 6;
pub const NUM_PAYOUT_TYPES: usize = 7;

/// `sReelIconAnimByReelAndPos` (src/slot_machine.c:318-386): the three reel
/// strips, 21 icons each, in strip order.
pub const REEL_ICONS: [[u8; REEL_LENGTH]; NUM_REELS] = [
    [
        ICON_7,
        ICON_PSYDUCK,
        ICON_CHERRIES,
        ICON_ROCKET,
        ICON_PIKACHU,
        ICON_SHELLDER,
        ICON_PIKACHU,
        ICON_MAGNEMITE,
        ICON_7,
        ICON_SHELLDER,
        ICON_PSYDUCK,
        ICON_ROCKET,
        ICON_CHERRIES,
        ICON_PIKACHU,
        ICON_SHELLDER,
        ICON_7,
        ICON_MAGNEMITE,
        ICON_PIKACHU,
        ICON_ROCKET,
        ICON_SHELLDER,
        ICON_PIKACHU,
    ],
    [
        ICON_7,
        ICON_MAGNEMITE,
        ICON_CHERRIES,
        ICON_PSYDUCK,
        ICON_ROCKET,
        ICON_MAGNEMITE,
        ICON_CHERRIES,
        ICON_PSYDUCK,
        ICON_PIKACHU,
        ICON_MAGNEMITE,
        ICON_CHERRIES,
        ICON_PSYDUCK,
        ICON_7,
        ICON_MAGNEMITE,
        ICON_CHERRIES,
        ICON_ROCKET,
        ICON_PSYDUCK,
        ICON_SHELLDER,
        ICON_MAGNEMITE,
        ICON_PSYDUCK,
        ICON_CHERRIES,
    ],
    [
        ICON_7,
        ICON_PSYDUCK,
        ICON_SHELLDER,
        ICON_MAGNEMITE,
        ICON_PIKACHU,
        ICON_PSYDUCK,
        ICON_SHELLDER,
        ICON_MAGNEMITE,
        ICON_PIKACHU,
        ICON_PSYDUCK,
        ICON_MAGNEMITE,
        ICON_SHELLDER,
        ICON_PIKACHU,
        ICON_PSYDUCK,
        ICON_MAGNEMITE,
        ICON_SHELLDER,
        ICON_PIKACHU,
        ICON_PSYDUCK,
        ICON_MAGNEMITE,
        ICON_SHELLDER,
        ICON_ROCKET,
    ],
];

/// `sPayoutTable` (src/slot_machine.c:388-396): what each match class pays,
/// in coins. Indexed by the `PAYOUT_*` rank.
pub const PAYOUT_TABLE: [u16; NUM_PAYOUT_TYPES] = [0, 2, 6, 8, 15, 100, 300];

/// `sRowAttributes[NUM_MATCH_LINES][4]` (src/slot_machine.c:253-259): per
/// match line, `(col1, col2, col3, minBet)`.
///
/// The columns index the visible-icon array as `reel * 3 + row` — the same
/// layout `CalcPayout` builds (src/slot_machine.c:1727-1741) — so
/// `{0, 3, 6}` is the top row and `{0, 4, 8}` the top-left/bottom-right
/// diagonal. The last entry is `ROWATTR_MINBET`: the wager a line needs
/// before it can pay at all.
pub const ROW_ATTRIBUTES: [[u8; 4]; NUM_MATCH_LINES] = [
    [0, 4, 8, 3], // tl-br
    [0, 3, 6, 2], // top row
    [1, 4, 7, 1], // middle row
    [2, 5, 8, 2], // bottom row
    [2, 4, 6, 3], // bl-tr
];

/// `sSecondReelBiasCheckIndices` (src/slot_machine.c:223-243): the icon pairs
/// `TwoReelBiasCheck` looks for when the second reel stops.
const SECOND_REEL_BIAS_CHECK_INDICES: [[usize; 2]; 15] = [
    [0x00, 0x03],
    [0x00, 0x06],
    [0x03, 0x06],
    [0x01, 0x04],
    [0x01, 0x07],
    [0x04, 0x07],
    [0x02, 0x05],
    [0x02, 0x08],
    [0x05, 0x08],
    [0x00, 0x04],
    [0x00, 0x08],
    [0x04, 0x08],
    [0x02, 0x04],
    [0x02, 0x06],
    [0x04, 0x06],
];

/// `sThirdReelBiasCheckIndices` (src/slot_machine.c:245-251): the five match
/// lines again, as `(col, col, col)`.
const THIRD_REEL_BIAS_CHECK_INDICES: [[usize; 3]; NUM_MATCH_LINES] = [
    [0x00, 0x03, 0x06], // top row
    [0x01, 0x04, 0x07], // middle row
    [0x02, 0x05, 0x08], // bottom row
    [0x00, 0x04, 0x08], // tl-br
    [0x02, 0x04, 0x06], // bl-tr
];

/// `sReelBiasChances[][NUM_PAYOUT_TYPES]` (src/slot_machine.c:261-316): per
/// machine, the `Random() / 4` thresholds that pick the spin's payout bias,
/// plus (in the `PAYOUT_7` slot) the "jackpot cooldown" roll's threshold.
pub const REEL_BIAS_CHANCES: [[u16; NUM_PAYOUT_TYPES]; 6] = [
    [0x1fa1, 0x2eab, 0x3630, 0x39f3, 0x3bd4, 0x3bfc, 0x0049],
    [0x1f97, 0x2ea2, 0x3627, 0x39e9, 0x3bca, 0x3bf8, 0x0049],
    [0x1f91, 0x2e9b, 0x3620, 0x39e3, 0x3bc4, 0x3bf4, 0x0049],
    [0x1f87, 0x2e92, 0x3617, 0x39d9, 0x3bba, 0x3bef, 0x0050],
    [0x1f7f, 0x2e89, 0x360e, 0x39d1, 0x3bb2, 0x3bea, 0x0050],
    [0x1fc9, 0x2efc, 0x3696, 0x3a63, 0x3c49, 0x3c8b, 0x0073],
];

/// `sSlotMachineIndices` (src/field_specials.c:362-384): 22 entries of which
/// machine id a visit gets — machine 0 half the time, 5 once in 22.
pub const SLOT_MACHINE_INDICES: [u8; 22] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 5,
];

/// `Random()` (src/random.c:11-15): the ROM's own LCG, `gRngValue >> 16`.
pub fn random(rng: &mut EncounterRng) -> u16 {
    rng.next(0x1_0000) as u16
}

/// `GetRandomSlotMachineId` (src/field_specials.c:387-391).
pub fn roll_machine_idx(rng: &mut EncounterRng) -> u8 {
    SLOT_MACHINE_INDICES[rng.next(SLOT_MACHINE_INDICES.len() as u32) as usize]
}

/// `TestReelIconAttribute` (src/slot_machine.c:1638-1658): does `icon` carry
/// the payout class `attr`? Note `PAYOUT_NONE` is the *"not cherries"*
/// attribute — `icon ^ 4 ? TRUE : FALSE` — which is what the stop search
/// looks for when the machine is not aiming at anything.
pub fn test_reel_icon_attribute(attr: u8, icon: u8) -> bool {
    match attr {
        PAYOUT_NONE => icon != ICON_CHERRIES,
        PAYOUT_CHERRIES2 | PAYOUT_CHERRIES3 => icon == ICON_CHERRIES,
        PAYOUT_MAGSHELL => icon == ICON_MAGNEMITE || icon == ICON_SHELLDER,
        PAYOUT_PIKAPSY => icon == ICON_PIKACHU || icon == ICON_PSYDUCK,
        PAYOUT_ROCKET => icon == ICON_ROCKET,
        PAYOUT_7 => icon == ICON_7,
        _ => false,
    }
}

/// `ReelIconToPayoutRank` (src/slot_machine.c:1660-1678): the payout a
/// three-of-a-kind of `icon` scores. Cherries fall in `default`, and the two
/// "either of the pair" classes collapse to their own rank.
pub fn reel_icon_to_payout_rank(icon: u8) -> u8 {
    match icon {
        ICON_MAGNEMITE | ICON_SHELLDER => PAYOUT_MAGSHELL,
        ICON_PIKACHU | ICON_PSYDUCK => PAYOUT_PIKAPSY,
        ICON_ROCKET => PAYOUT_ROCKET,
        ICON_7 => PAYOUT_7,
        _ => PAYOUT_CHERRIES2,
    }
}

/// The icon at one position of a reel, wrapping like every `reelPos++ / if
/// (>= REEL_LENGTH) 0` in the ROM.
fn icon_at(reel: usize, pos: i32) -> u8 {
    REEL_ICONS[reel][pos.rem_euclid(REEL_LENGTH as i32) as usize]
}

/// The 9 icons the player sees, laid out `reel * 3 + row` — the top row of a
/// reel is `reelPositions[reel] + 1`, and the ROM's `+ 1` wraps (visibleIcons
/// loop, src/slot_machine.c:1727-1741).
pub fn visible_icons(reel_positions: [i16; NUM_REELS]) -> [u8; 9] {
    let mut icons = [0u8; 9];
    for reel in 0..NUM_REELS {
        for row in 0..3i32 {
            icons[reel * 3 + row as usize] = icon_at(reel, reel_positions[reel] as i32 + 1 + row);
        }
    }
    icons
}

/// What one spin paid: `CalcPayout`'s two outputs (src/slot_machine.c:1712-1764).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Evaluation {
    /// `sSlotMachineState->slotRewardClass`: the best match any paying line
    /// scored — it picks the fanfare (:1177-1180) and the jackpot stat.
    pub best_match: u8,
    /// `sSlotMachineState->payout`, in coins.
    pub payout: u16,
    /// `sSlotMachineState->winFlags[NUM_MATCH_LINES]` — the lines the flash
    /// task lights up (src/slot_machine.c:2390-2394).
    pub win_lines: [bool; NUM_MATCH_LINES],
}

/// `CalcPayout` (src/slot_machine.c:1712-1764), with the visible rows passed
/// in as [`visible_icons`] builds them and `bet` as the wager that was in
/// place *before* the payout zeroes it (:1033-1034).
///
/// A line pays when the wager reaches its `ROWATTR_MINBET` (:1745). Its match
/// class is: the first column being a cherry (`PAYOUT_CHERRIES2`), upgraded to
/// `PAYOUT_CHERRIES3` when the second column is one too (:1748-1749); or a
/// three-of-a-kind of any icon, scored by [`reel_icon_to_payout_rank`]
/// (:1750-1751). Every paying line adds its table value (:1757).
pub fn calc_payout(bet: u8, icons: &[u8; 9]) -> Evaluation {
    let mut ev = Evaluation::default();
    for line in 0..NUM_MATCH_LINES {
        let [col1, col2, col3, min_bet] = ROW_ATTRIBUTES[line];
        let (c1, c2, c3) = (
            icons[col1 as usize],
            icons[col2 as usize],
            icons[col3 as usize],
        );
        if bet < min_bet {
            continue;
        }
        let cur_match = if test_reel_icon_attribute(PAYOUT_CHERRIES2, c1) {
            if test_reel_icon_attribute(PAYOUT_CHERRIES3, c2) {
                PAYOUT_CHERRIES3
            } else {
                PAYOUT_CHERRIES2
            }
        } else if c1 == c2 && c1 == c3 {
            reel_icon_to_payout_rank(c1)
        } else {
            PAYOUT_NONE
        };
        if cur_match != PAYOUT_NONE {
            ev.win_lines[line] = true;
            ev.payout += PAYOUT_TABLE[cur_match as usize];
        }
        if cur_match > ev.best_match {
            ev.best_match = cur_match;
        }
    }
    ev
}

/// A reel's own spin state: `reelPositions` / `reelSubpixel` /
/// `reelIsSpinning` / `destReelPos` (struct `SlotMachineState`,
/// src/slot_machine.c:98-117). `destReelPos` starts at `REEL_LENGTH` — the
/// "no destination" sentinel `InitSlotMachineState` writes (:893).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reel {
    pub pos: i16,
    pub subpixel: i16,
    pub spinning: bool,
    pub dest: i16,
}

impl Default for Reel {
    fn default() -> Self {
        Self {
            pos: 0,
            subpixel: 0,
            spinning: false,
            dest: REEL_LENGTH as i16,
        }
    }
}

/// How many frames the strip takes to advance one icon: `reelSubpixel` runs
/// 0,1,2 and the position drops on the third (src/slot_machine.c:1286-1293).
pub const REEL_SUBPIXEL_STEPS: i16 = 3;

impl Reel {
    /// `Task_SpinReels`' own body for one reel (src/slot_machine.c:1280-1300):
    /// while spinning, advance a sub-step; once the icon lands on
    /// `destReelPos`, clear the destination and stop.
    ///
    /// Returns whether the reel is still turning after this frame.
    pub fn step(&mut self) -> bool {
        if !self.spinning && self.subpixel == 0 {
            return false;
        }
        if self.subpixel != 0 || self.pos != self.dest {
            self.subpixel += 1;
            if self.subpixel >= REEL_SUBPIXEL_STEPS {
                self.subpixel = 0;
                self.pos -= 1;
                if self.pos < 0 {
                    self.pos = REEL_LENGTH as i16 - 1;
                }
            }
            if self.pos != self.dest {
                return true;
            }
        }
        self.dest = REEL_LENGTH as i16;
        self.spinning = false;
        false
    }

    /// `GetNextReelPosition` (src/slot_machine.c:1333-1343): where the strip
    /// will be once the sub-pixel offset lands — one icon on when it is
    /// mid-icon.
    pub fn next_position(&self) -> i16 {
        if self.subpixel != 0 {
            if self.pos == 0 {
                REEL_LENGTH as i16 - 1
            } else {
                self.pos - 1
            }
        } else {
            self.pos
        }
    }
}

/// The bias the stop search aims at, and the cooldown that keeps 7s rare —
/// `machineBias` / `biasCooldown` (src/slot_machine.c:98-117).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Bias {
    pub machine_bias: u8,
    pub cooldown: u16,
}

/// `CalcSlotBias` (src/slot_machine.c:1680-1705), called once per spin
/// (:1009).
///
/// `Random() / 4` (a 14-bit value) is compared against the machine's
/// thresholds; falling off the end of the table leaves `i` at
/// `NUM_PAYOUT_TYPES - 1`, i.e. the machine is biased at the 7s. A bias below
/// `PAYOUT_ROCKET` then walks the cooldown: an unarmed cooldown rolls the
/// `PAYOUT_7` threshold (73/16384) and arms for 5 or 60 spins, and while armed
/// each "no bonus" roll re-arms it 70% of the time
/// (`(int)(0.7 * 0x3FFF)` = 11468, :1699).
pub fn calc_slot_bias(machine_idx: usize, bias: &Bias, rng: &mut EncounterRng) -> Bias {
    let chances = &REEL_BIAS_CHANCES[if machine_idx < REEL_BIAS_CHANCES.len() {
        machine_idx
    } else {
        0
    }];
    let rval = random(rng) / 4;
    let mut i = 0u8;
    while (i as usize) < NUM_PAYOUT_TYPES - 1 {
        if rval < chances[i as usize] {
            break;
        }
        i += 1;
    }
    let mut out = *bias;
    if out.machine_bias < PAYOUT_ROCKET {
        if out.cooldown == 0 && (random(rng) & 0x3FFF) < chances[PAYOUT_7 as usize] {
            out.cooldown = if random(rng) & 1 != 0 { 5 } else { 60 };
        }
        if out.cooldown != 0 {
            if i == 0 && (random(rng) & 0x3FFF) < 11_468 {
                out.cooldown = if random(rng) & 1 != 0 { 5 } else { 60 };
            }
            out.cooldown -= 1;
        }
        out.machine_bias = i;
    }
    out
}

/// `TwoReelBiasCheck` (src/slot_machine.c:1495-1566): with two reels set, does
/// stopping the third on the candidate rows give the biased class?
///
/// Faithful quirk: the `case 0` / `case 1` arms scan `icons[0..3]`, which is
/// **reel 0's** column no matter which reel stopped first (:1520, :1542) —
/// the ROM's own slip, kept here.
fn two_reel_bias_check(
    first_id: usize,
    first_pos: i32,
    second_id: usize,
    second_pos: i32,
    icon: u8,
) -> bool {
    // `u8 icons[9] = {}` filled with 7s first (:1498-1501): the unfilled reel
    // reads as the 7 icon.
    let mut icons = [7u8; 9];
    let (mut p0, mut p1) = (first_pos, second_pos);
    for i in 0..3usize {
        icons[3 * first_id + i] = icon_at(first_id, p0);
        icons[3 * second_id + i] = icon_at(second_id, p1);
        p0 += 1;
        p1 += 1;
    }

    match icon {
        PAYOUT_NONE => {
            for i in 0..3usize {
                if test_reel_icon_attribute(PAYOUT_CHERRIES2, icons[i]) {
                    return false;
                }
            }
            SECOND_REEL_BIAS_CHECK_INDICES
                .iter()
                .any(|pair| icons[pair[0] as usize] == icons[pair[1] as usize])
        }
        PAYOUT_CHERRIES2 => {
            if first_id == 0 || second_id == 0 {
                if first_id == 1 || second_id == 1 {
                    for i in (0..15).step_by(3) {
                        let pair = SECOND_REEL_BIAS_CHECK_INDICES[i];
                        if icons[pair[0] as usize] == icons[pair[1] as usize] {
                            return false;
                        }
                    }
                }
                for i in 0..3usize {
                    if test_reel_icon_attribute(icon, icons[i]) {
                        return true;
                    }
                }
                false
            } else {
                true
            }
        }
        PAYOUT_CHERRIES3 => {
            if first_id == 2 || second_id == 2 {
                for i in 0..9usize {
                    if test_reel_icon_attribute(icon, icons[i]) {
                        return true;
                    }
                }
                // `return FALSE; // wrong level` (:1557) — the ROM returns
                // here, so this arm never falls through.
                return false;
            }
            // No `return` for the other reel ids: the ROM falls out of the
            // switch into the shared loop below (:1560-1565).
            pair_matches(icons, icon)
        }
        _ => pair_matches(icons, icon),
    }
}

/// The shared tail of `TwoReelBiasCheck` (:1523-1527, :1560-1565): a pair of
/// visible icons that match *and* carry the biased attribute.
fn pair_matches(icons: [u8; 9], icon: u8) -> bool {
    SECOND_REEL_BIAS_CHECK_INDICES.iter().any(|pair| {
        let a = icons[pair[0] as usize];
        a == icons[pair[1] as usize] && test_reel_icon_attribute(icon, a)
    })
}

/// `OneReelBiasCheck` (src/slot_machine.c:1568-1636): with two reels already
/// settled, does stopping the last one at `reel_pos + 1` (+ the row) make the
/// biased class?
///
/// The same `icons[0..3]` = reel 0 quirk as `TwoReelBiasCheck` (`:1601`,
/// `:1618`), and `PAYOUT_CHERRIES2` is compared with the *cherries* attribute
/// — `biasIcon` is passed straight to `TestReelIconAttribute` (:1613, :1618).
fn one_reel_bias_check(
    stop_order: [usize; 2],
    settled: [i16; NUM_REELS],
    reel_id: usize,
    reel_pos: i32,
    bias_icon: u8,
) -> bool {
    let first_id = stop_order[0];
    let second_id = stop_order[1];
    let mut first_pos = settled[first_id] as i32 + 1;
    let mut second_pos = settled[second_id] as i32 + 1;
    let mut pos = reel_pos + 1;
    let mut icons = [0u8; 9];
    for i in 0..3usize {
        icons[first_id * 3 + i] = icon_at(first_id, first_pos);
        icons[second_id * 3 + i] = icon_at(second_id, second_pos);
        icons[reel_id * 3 + i] = icon_at(reel_id, pos);
        first_pos += 1;
        second_pos += 1;
        pos += 1;
    }

    match bias_icon {
        PAYOUT_NONE => {
            for i in 0..3usize {
                if test_reel_icon_attribute(PAYOUT_CHERRIES2, icons[i]) {
                    return false;
                }
            }
            !THIRD_REEL_BIAS_CHECK_INDICES.iter().any(|line| {
                icons[line[0] as usize] == icons[line[1] as usize]
                    && icons[line[0] as usize] == icons[line[2] as usize]
            })
        }
        PAYOUT_CHERRIES2 => {
            for line in THIRD_REEL_BIAS_CHECK_INDICES.iter() {
                let a = icons[line[0] as usize];
                if a == icons[line[1] as usize] && test_reel_icon_attribute(bias_icon, a) {
                    return false;
                }
            }
            for i in 0..3usize {
                if test_reel_icon_attribute(bias_icon, icons[i]) {
                    return true;
                }
            }
            false
        }
        PAYOUT_CHERRIES3 => THIRD_REEL_BIAS_CHECK_INDICES.iter().any(|line| {
            let a = icons[line[0] as usize];
            a == icons[line[1] as usize] && test_reel_icon_attribute(bias_icon, a)
        }),
        _ => THIRD_REEL_BIAS_CHECK_INDICES.iter().any(|line| {
            let a = icons[line[0] as usize];
            a == icons[line[1] as usize]
                && a == icons[line[2] as usize]
                && test_reel_icon_attribute(bias_icon, a)
        }),
    }
}

/// What a stop press decided: `destReelPos` and, for the second reel,
/// `reel2BiasInPlay` (src/slot_machine.c:1439-1448).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StopDecision {
    pub dest: i16,
    pub bias_in_play: bool,
}

/// `StopReel1` (src/slot_machine.c:1345-1408) — the first stop press.
///
/// The reels stop on the icon the bias asks for: the candidate offsets are
/// 0..4 icons past (or at) the next position, and the machine picks one at
/// random among the valid ones. With `machineBias == 0` on reel 0 the search
/// skips any spot with a cherry *in view* (:1357-1368); with any other bias it
/// scans one icon forward and four back (:1373-1393). With no valid candidate
/// the destination is a flat `Random() % 5` (:1395-1398).
pub fn stop_reel1(
    reel: usize,
    reels: &[Reel; NUM_REELS],
    bias: u8,
    rng: &mut EncounterRng,
) -> StopDecision {
    let next_pos = reels[reel].next_position() as i32;
    let mut pos_to_sample: Vec<i32> = Vec::new();

    if bias == PAYOUT_NONE && reel == 0 {
        // Every candidate window of three rows is cherry-free (:1357-1368).
        // The ROM indexes `sReelIconAnimByReelAndPos[reel][destPos]` with a
        // `destPos` that can go negative here (there is no wrap-up guard);
        // retail BPRE reads three bytes immediately before the strip table.
        // ROM 0x08464923..25 is [60,115,0], independently extracted/verified
        // with the original assets. Never emulate C UB using a host pointer.
        for i in 0..5i32 {
            let mut dest = next_pos - i + 1;
            let mut j = 0;
            while j < 3 {
                if dest >= REEL_LENGTH as i32 {
                    dest = 0;
                }
                let icon = if dest < 0 {
                    [60u8, 115, 0][(dest + 3) as usize]
                } else {
                    icon_at(reel, dest)
                };
                if test_reel_icon_attribute(PAYOUT_CHERRIES2, icon) {
                    break;
                }
                j += 1;
                dest += 1;
            }
            if j == 3 {
                pos_to_sample.push(i);
            }
        }
    } else if bias != PAYOUT_CHERRIES2 || reel == 0 {
        // One icon forward (:1373-1383)…
        let mut dest = next_pos + 1;
        for _ in 0..3 {
            if dest >= REEL_LENGTH as i32 {
                dest = 0;
            }
            if test_reel_icon_attribute(bias, icon_at(reel, dest)) {
                pos_to_sample.push(0);
                break;
            }
            dest += 1;
        }
        // …then four back, offsets 1..=4 (:1384-1393).
        let mut dest = next_pos;
        for i in 0..4i32 {
            if dest < 0 {
                dest = REEL_LENGTH as i32 - 1;
            }
            if test_reel_icon_attribute(bias, icon_at(reel, dest)) {
                pos_to_sample.push(i + 1);
            }
            dest -= 1;
        }
    }

    let offset = if pos_to_sample.is_empty() {
        (random(rng) % 5) as i32
    } else {
        pos_to_sample[random(rng) as usize % pos_to_sample.len()]
    };
    let dest = (next_pos - offset).rem_euclid(REEL_LENGTH as i32);
    StopDecision {
        dest: dest as i16,
        bias_in_play: false,
    }
}

/// `StopReel2` (src/slot_machine.c:1410-1455) — the second stop press.
///
/// Candidates are the five offsets that [`two_reel_bias_check`] accepts; the
/// ROM takes the *first* one (no RNG at all, :1448). With none valid, the reel
/// lands 5 icons on for a rocket/7 bias and on the next icon otherwise
/// (:1437-1444), and `reel2BiasInPlay` records which of the two happened.
pub fn stop_reel2(
    reel: usize,
    reels: &[Reel; NUM_REELS],
    stop_order: [usize; 2],
    bias: u8,
) -> StopDecision {
    let first_id = stop_order[0];
    let first_pos = {
        let p = reels[first_id].pos as i32 + 1;
        if p >= REEL_LENGTH as i32 {
            0
        } else {
            p
        }
    };
    let next_pos = reels[reel].next_position() as i32;
    let mut pos = next_pos + 1;
    if pos >= REEL_LENGTH as i32 {
        pos = 0;
    }
    let mut possible: Vec<i32> = Vec::new();
    for i in 0..5i32 {
        if two_reel_bias_check(first_id, first_pos, reel, pos, bias) {
            possible.push(i);
        }
        pos -= 1;
        if pos < 0 {
            pos = REEL_LENGTH as i32 - 1;
        }
    }
    let (offset, bias_in_play) = if possible.is_empty() {
        let fallback = if bias == PAYOUT_ROCKET || bias == PAYOUT_7 {
            4
        } else {
            0
        };
        (fallback, false)
    } else {
        (possible[0], true)
    };
    let dest = (next_pos - offset).rem_euclid(REEL_LENGTH as i32);
    StopDecision {
        dest: dest as i16,
        bias_in_play,
    }
}

/// `StopReel3` (src/slot_machine.c:1457-1493) — the last stop press. Same
/// first-valid-candidate rule as reel 2, but through
/// [`one_reel_bias_check`], and no `reelStopOrder[2]` write (:1457-1492).
pub fn stop_reel3(
    reel: usize,
    reels: &[Reel; NUM_REELS],
    stop_order: [usize; 2],
    bias: u8,
) -> StopDecision {
    let settled = [reels[0].pos, reels[1].pos, reels[2].pos];
    let next_pos = reels[reel].next_position() as i32;
    let mut test_pos = next_pos;
    let mut possible: Vec<i32> = Vec::new();
    for i in 0..5i32 {
        if one_reel_bias_check(stop_order, settled, reel, test_pos, bias) {
            possible.push(i);
        }
        test_pos -= 1;
        if test_pos < 0 {
            test_pos = REEL_LENGTH as i32 - 1;
        }
    }
    let offset = if possible.is_empty() {
        if bias == PAYOUT_ROCKET || bias == PAYOUT_7 {
            4
        } else {
            0
        }
    } else {
        possible[0]
    };
    let dest = (next_pos - offset).rem_euclid(REEL_LENGTH as i32);
    StopDecision {
        dest: dest as i16,
        bias_in_play: false,
    }
}

/// The stop press for whichever reel is turning: dispatch on how many reels
/// have already stopped (`StopCurrentReel`, src/slot_machine.c:1312-1326).
pub fn stop_reel(
    reel: usize,
    reels: &[Reel; NUM_REELS],
    stop_order: &[usize],
    bias: u8,
    rng: &mut EncounterRng,
) -> StopDecision {
    match stop_order.len() {
        0 => stop_reel1(reel, reels, bias, rng),
        1 => stop_reel2(reel, reels, [stop_order[0], reel], bias),
        _ => stop_reel3(reel, reels, [stop_order[0], stop_order[1]], bias),
    }
}

// ── the machine's own flow ─────────────────────────────────────────────

/// `MAX_COINS` (include/constants/coins.h:4): the coin case tops out at
/// 9,999 and `AddCoins` (src/coins.c:21-34) refuses at the cap.
pub const MAX_COINS: u32 = 9999;

/// `MainTask_DarnNoPayout`'s hold: `data[1] > 60` before the screen goes back
/// (src/slot_machine.c:1153-1161).
pub const LOSE_HOLD_FRAMES: u32 = 60;
/// `MainTask_WinHandlePayout`'s own counter: `data[1]` starts at 8 (:1183) and
/// gains one a frame until it passes 120 (:1188) — 113 frames of dance before
/// the first coin.
pub const WIN_DANCE_START: u16 = 8;
pub const WIN_DANCE_END: u16 = 120;
/// The frames between two coins of the payout drip, and the same while A is
/// held (:1216-1218).
pub const PAYOUT_FRAMES: u16 = 8;
pub const PAYOUT_FRAMES_HELD_A: u16 = 2;
/// How long a reel button stays drawn pressed (`SlotsTask_PressReelButton`
/// re-arms the tile copy each time it is set, src/slot_machine.c:2237-2252).
pub const BUTTON_PRESS_FRAMES: u32 = 8;

/// `RemoveCoins` (src/coins.c:36-44).
pub fn remove_coins(coins: &mut u32, n: u32) -> bool {
    if *coins >= n {
        *coins -= n;
        true
    } else {
        false
    }
}

/// `AddCoins` (src/coins.c:21-34): refuse at the cap, clamp past it.
pub fn add_coins(coins: &mut u32, n: u32) -> bool {
    if *coins >= MAX_COINS {
        return false;
    }
    *coins = (*coins + n).min(MAX_COINS);
    true
}

/// The clefairy's own anim (`SetClefairySpriteAnim`, src/slot_machine.c:1932
/// and the setup-task table at :719-736).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clefairy {
    /// `sAnimTable_Clefairy[0]` — idle.
    Neutral,
    /// Reels start (`SLOTTASK_CLEFAIRY_BOUNCE`, :1012).
    Bounce,
    /// A win (`SLOTTASK_ANIM_WIN`, :1182).
    Dance,
    /// No payout at all (`SLOTTASK_ANIM_LOSE`, :1149).
    Fainted,
}

/// Which `MainTask_…` loop the machine is in (src/slot_machine.c:946-1266).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlotsStage {
    Initializing,
    Exiting,
    Done,
    /// `MainTask_SlotsGameLoop` (:946-1006): wager or leave.
    Betting,
    /// …(:1015-1048): the strips turn and A stops the current reel.
    Spinning,
    /// `MainTask_DarnNoPayout` (:1142-1168).
    NoPayout,
    /// `MainTask_WinHandlePayout` (:1170-1246).
    WinPayout,
    /// `MainTask_ConfirmExitGame` (:1102-1140) — `gString_QuitPlaying`.
    AskQuit,
    /// `MainTask_NoCoinsGameOver` (:1053-1072) — `gString_OutOfCoins`.
    OutOfCoins,
    /// `MainTask_ShowHelp` (:1074-1100): the COMBOS window.
    Help,
}

/// What the machine needs from the field: the coin ledger, the RNG and the
/// sound bus (the ROM's `GetCoins`/`AddCoins`, `Random()` and `PlaySE`).
pub struct SlotsHost<'a> {
    pub coins: &'a mut u32,
    pub rng: &'a mut EncounterRng,
    pub sfx: &'a mut SfxBus,
}

#[path = "slot_machine_runtime.rs"]
pub(crate) mod runtime;
pub(crate) use runtime::{ReelIconVisual, SlotMessage, SlotsVisual};
pub use runtime::{SlotMachine, SlotsEffects};

fn sine(index: u8) -> i32 {
    battle::sin_scaled(index, 256)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded(seed: u32) -> EncounterRng {
        EncounterRng::new(seed)
    }

    /// A whole visit to one machine, driven a frame at a time — the port's
    /// `CB2_RunSlotMachine` loop.
    struct Harness {
        machine: SlotMachine,
        coins: u32,
        rng: EncounterRng,
        bus: SfxBus,
        input: InputState,
        /// Frames the visit has run (the tests' own clock).
        frames: u32,
        /// The buttons the last raw frame held.
        held: Vec<GbButton>,
        /// The ids the bus has recorded, oldest first.
        sounds: Vec<u16>,
    }

    impl Harness {
        fn new(seed: u32, machine_idx: u8, coins: u32) -> Self {
            Self {
                machine: SlotMachine::new(machine_idx),
                coins,
                rng: seeded(seed),
                bus: SfxBus::new(),
                input: InputState::new(),
                frames: 0,
                held: Vec::new(),
                sounds: Vec::new(),
            }
        }

        /// One frame with `held` down. Returns false once the machine lets go
        /// of the screen.
        fn frame(&mut self, held: &[GbButton]) -> bool {
            // A button that was down last frame gets a release frame first, so
            // that this press registers as a fresh one (the ROM's JOY_NEW).
            if held.iter().any(|b| self.held.contains(b)) {
                self.pump(&[]);
            }
            self.pump(held)
        }

        /// One raw frame: the input mask is rebuilt from `held` after
        /// `begin_frame` has moved this frame's mask into its previous slot.
        fn pump(&mut self, held: &[GbButton]) -> bool {
            self.input.begin_frame();
            for b in GbButton::ALL {
                self.input.release(b);
            }
            for b in held {
                self.input.press(*b);
            }
            self.held = held.to_vec();
            self.frames += 1;
            // The field's own clock is what the bus stamps its events with
            // (`game.update`'s `sfx.frame_tick()`).
            self.bus.frame_tick();
            let keep = {
                let mut host = SlotsHost {
                    coins: &mut self.coins,
                    rng: &mut self.rng,
                    sfx: &mut self.bus,
                };
                self.machine.update(&self.input, &mut host)
            };
            for ev in self.bus.fired_on(self.bus.frame()) {
                self.sounds.push(ev.id);
            }
            keep
        }

        /// One frame with nothing held.
        fn idle(&mut self) -> bool {
            self.frame(&[])
        }

        fn idle_for(&mut self, frames: u32) {
            for _ in 0..frames {
                self.idle();
            }
        }

        /// Frames until the machine is back in the wager phase (or the visit
        /// ends); panics if it never gets there.
        fn settle(&mut self, budget: u32) {
            for _ in 0..budget {
                if self.machine.stage() == SlotsStage::Betting
                    || self.machine.stage() == SlotsStage::OutOfCoins
                {
                    return;
                }
                self.idle();
            }
            panic!("the spin never settled (stage {:?})", self.machine.stage());
        }

        fn positions(&self) -> [i16; NUM_REELS] {
            [
                self.machine.reels[0].pos,
                self.machine.reels[1].pos,
                self.machine.reels[2].pos,
            ]
        }
    }

    /// The end of seed `0x5EED`'s three-reel stop order (0, 1, 2 pressed on
    /// the 20th, 40th and 60th frame of the spin): the strips rest at
    /// 11 / 7 / 0 and pay 4 coins. That window is CHERRIES-PIKACHU-SHELLDER on
    /// reel 0 and shows a cherry at the head of two lines (the tl-br diagonal
    /// and the top row), each worth the 2-coin cherry pair — the 4 comes from
    /// `sPayoutTable` twice, not from any one line.
    ///
    /// Golden on purpose: any change to the bias roll, the stop search or the
    /// payout table moves these numbers.
    const GOLDEN_5EED: ([i16; NUM_REELS], u16) = ([11, 7, 0], 4);

    /// The reels at rest on the given positions: the visible rows are then
    /// `pos+1`, `pos+2`, `pos+3`.
    fn resting(positions: [i16; NUM_REELS]) -> [Reel; NUM_REELS] {
        let mut reels = [Reel::default(); NUM_REELS];
        for i in 0..NUM_REELS {
            reels[i].pos = positions[i];
        }
        reels
    }

    #[test]
    fn the_reel_strips_match_the_roms_table() {
        // src/slot_machine.c:318-386, spot-checked against the initializer.
        assert_eq!(REEL_ICONS[0][0], ICON_7);
        assert_eq!(REEL_ICONS[1][1], ICON_MAGNEMITE);
        assert_eq!(REEL_ICONS[2][20], ICON_ROCKET);
        // The symbol distribution per strip — the reason the machine is not
        // fair: reel 2 carries no cherries at all, so a cherry pair can only
        // ever come from reels 0 and 1, and PIKACHU is heavy on reel 0.
        let want = [
            [3usize, 3, 5, 2, 2, 2, 4], // reel 0
            [2, 2, 1, 5, 5, 5, 1],      // reel 1
            [1, 1, 4, 5, 0, 5, 5],      // reel 2
        ];
        for (reel, strip) in REEL_ICONS.iter().enumerate() {
            let mut counts = [0usize; 7];
            for &icon in strip.iter() {
                counts[icon as usize] += 1;
            }
            assert_eq!(strip.len(), REEL_LENGTH);
            assert_eq!(counts, want[reel], "reel {reel}'s symbol distribution");
            assert_eq!(counts.iter().sum::<usize>(), REEL_LENGTH);
        }
    }

    #[test]
    fn the_payout_table_and_line_bets_match_the_rom() {
        // sPayoutTable (src/slot_machine.c:388-396).
        assert_eq!(PAYOUT_TABLE, [0, 2, 6, 8, 15, 100, 300]);
        // sRowAttributes' ROWATTR_MINBET column (:253-259): 1 buys the middle
        // row, 2 adds the top and bottom rows, 3 the diagonals.
        assert_eq!(ROW_ATTRIBUTES.map(|r| r[3]), [3, 2, 1, 2, 3]);
        // …and the columns are the match lines the flash task lights.
        assert_eq!(ROW_ATTRIBUTES[0], [0, 4, 8, 3]);
        assert_eq!(ROW_ATTRIBUTES[2], [1, 4, 7, 1]);
    }

    #[test]
    fn the_resting_reels_at_zero_show_the_strips_second_through_fourth_icons() {
        // `visible_icons` reads reelPos+1..+3, so all three reels at 0 show
        // strip 1, 2, 3 (src/slot_machine.c:1727-1741).
        let icons = visible_icons([0, 0, 0]);
        assert_eq!(
            icons,
            [
                ICON_PSYDUCK,
                ICON_CHERRIES,
                ICON_ROCKET,
                ICON_MAGNEMITE,
                ICON_CHERRIES,
                ICON_PSYDUCK,
                ICON_PSYDUCK,
                ICON_SHELLDER,
                ICON_MAGNEMITE,
            ]
        );
        // The middle row is (1, 4, 7) — CHERRIES, CHERRIES, PSYDUCK — which
        // the ROM pays as a cherry pair worth 6 (see the cherry test below).
        let ev = calc_payout(1, &icons);
        assert_eq!(ev.best_match, PAYOUT_CHERRIES3);
        assert_eq!(ev.payout, 6);
        assert_eq!(ev.win_lines, [false, false, true, false, false]);
        // With no wager nothing pays at all (:1745).
        assert_eq!(calc_payout(0, &icons).payout, 0);
    }

    #[test]
    fn the_wager_gates_which_lines_pay() {
        // One line per class: the top row is a 7 triple (min bet 2), the
        // middle row a rocket triple (min bet 1), the bottom row a Shellder
        // triple (min bet 2). The diagonals mix icons and never pay.
        let mut icons = [ICON_PIKACHU; 9];
        for i in [0, 3, 6] {
            icons[i] = ICON_7;
        }
        for i in [1, 4, 7] {
            icons[i] = ICON_ROCKET;
        }
        for i in [2, 5, 8] {
            icons[i] = ICON_SHELLDER;
        }
        // Bet 1 buys the middle row only (:1745's ROWATTR_MINBET).
        let one = calc_payout(1, &icons);
        assert_eq!(one.payout, PAYOUT_TABLE[PAYOUT_ROCKET as usize]);
        assert_eq!(one.best_match, PAYOUT_ROCKET);
        assert_eq!(one.win_lines, [false, false, true, false, false]);
        // Bet 2 adds the top and bottom rows.
        let two = calc_payout(2, &icons);
        assert_eq!(
            two.payout,
            PAYOUT_TABLE[PAYOUT_ROCKET as usize]
                + PAYOUT_TABLE[PAYOUT_7 as usize]
                + PAYOUT_TABLE[PAYOUT_MAGSHELL as usize]
        );
        assert_eq!(two.best_match, PAYOUT_7, "the 7 triple is the best match");
        assert_eq!(two.win_lines, [false, true, true, true, false]);
        // Bet 3 adds both diagonals, which do not line up here.
        let three = calc_payout(3, &icons);
        assert_eq!(three.payout, two.payout);
        assert_eq!(three.win_lines, two.win_lines);
    }

    #[test]
    fn a_three_of_a_kind_pays_its_table_value() {
        let mut icons = [0u8; 9];
        // top row (0,3,6) = 7s, middle (1,4,7) = rocket, bottom (2,5,8) = 7s
        icons[0] = ICON_7;
        icons[3] = ICON_7;
        icons[6] = ICON_7;
        icons[1] = ICON_ROCKET;
        icons[4] = ICON_ROCKET;
        icons[7] = ICON_ROCKET;
        icons[2] = ICON_7;
        icons[5] = ICON_7;
        icons[8] = ICON_7;
        // Bet 2 buys the top, middle and bottom rows: 300 + 100 + 300.
        let ev = calc_payout(2, &icons);
        assert_eq!(ev.payout, 700);
        assert_eq!(ev.best_match, PAYOUT_7);
        assert_eq!(ev.win_lines, [false, true, true, true, false]);
        // Bet 3 adds the diagonals (0,4,8) and (2,4,6), both 7-ROCKET-7: no.
        let ev3 = calc_payout(3, &icons);
        assert_eq!(ev3.payout, 700, "the diagonals mix 7 and ROCKET");
        // Bet 1 sees the middle row only: three rockets, 100.
        let ev1 = calc_payout(1, &icons);
        assert_eq!(ev1.payout, 100);
        assert_eq!(ev1.best_match, PAYOUT_ROCKET);
    }

    #[test]
    fn cherries_pay_on_the_first_two_columns_only() {
        // `CalcPayout`'s cherry arm (:1748-1749): col1 cherry + col2 cherry
        // scores `PAYOUT_CHERRIES3` (6 coins), a lone col1 cherry scores
        // `PAYOUT_CHERRIES2` (2). Both arms of `TestReelIconAttribute` are
        // "is cherries" (:1644-1646), so the *third* column never matters —
        // the ROM's own quirk, kept.
        //
        // The middle row of `sRowAttributes` is (1, 4, 7).
        let mut icons = [ICON_PIKACHU; 9];
        icons[1] = ICON_CHERRIES;
        let ev = calc_payout(1, &icons);
        assert_eq!(ev.best_match, PAYOUT_CHERRIES2);
        assert_eq!(ev.payout, 2, "one cherry on the line pays 2");
        icons[4] = ICON_CHERRIES;
        icons[7] = ICON_PIKACHU;
        let ev = calc_payout(1, &icons);
        assert_eq!(ev.best_match, PAYOUT_CHERRIES3);
        assert_eq!(ev.payout, 6, "a second cherry upgrades the pay to 6");
        icons[7] = ICON_CHERRIES;
        assert_eq!(
            calc_payout(1, &icons).payout,
            6,
            "the third column is not what upgrades it"
        );
        // A cherry that is not on the line's first column pays nothing — the
        // pikachu rows do (15 each), so only the middle row is silent.
        icons[1] = ICON_PIKACHU;
        icons[4] = ICON_CHERRIES;
        icons[7] = ICON_CHERRIES;
        let ev = calc_payout(3, &icons);
        assert_eq!(ev.payout, 30, "the top and bottom PIKACHU rows");
        assert!(!ev.win_lines[2], "the middle row did not pay");
        // With the bet cut to 1 those rows are out of reach (:1745).
        assert_eq!(calc_payout(1, &icons).payout, 0);
    }

    #[test]
    fn the_visible_rows_are_the_next_three_icons_on_each_strip() {
        // CalcPayout reads reelPos+1..+3 (:1727-1741), wrapping at 21.
        let icons = visible_icons([20, 20, 20]);
        // reel 0 strip 0,1,2 = 7, PSYDUCK, CHERRIES
        assert_eq!(icons[0..3], [ICON_7, ICON_PSYDUCK, ICON_CHERRIES]);
        // reel 1 strip 0,1,2 = 7, MAGNEMITE, CHERRIES
        assert_eq!(icons[3..6], [ICON_7, ICON_MAGNEMITE, ICON_CHERRIES]);
        // reel 2 strip 0,1,2 = 7, PSYDUCK, SHELLDER
        assert_eq!(icons[6..9], [ICON_7, ICON_PSYDUCK, ICON_SHELLDER]);
    }

    #[test]
    fn the_icon_attribute_table_matches_testreeliconattribute() {
        // PAYOUT_NONE is "not cherries" (:1642-1643).
        assert!(test_reel_icon_attribute(PAYOUT_NONE, ICON_7));
        assert!(!test_reel_icon_attribute(PAYOUT_NONE, ICON_CHERRIES));
        assert!(test_reel_icon_attribute(PAYOUT_CHERRIES2, ICON_CHERRIES));
        assert!(test_reel_icon_attribute(PAYOUT_CHERRIES3, ICON_CHERRIES));
        assert!(test_reel_icon_attribute(PAYOUT_MAGSHELL, ICON_MAGNEMITE));
        assert!(test_reel_icon_attribute(PAYOUT_MAGSHELL, ICON_SHELLDER));
        assert!(!test_reel_icon_attribute(PAYOUT_MAGSHELL, ICON_PIKACHU));
        assert!(test_reel_icon_attribute(PAYOUT_PIKAPSY, ICON_PSYDUCK));
        assert!(test_reel_icon_attribute(PAYOUT_ROCKET, ICON_ROCKET));
        assert!(test_reel_icon_attribute(PAYOUT_7, ICON_7));
        assert!(
            !test_reel_icon_attribute(7, ICON_7),
            "past the table: false"
        );
        // ReelIconToPayoutRank (:1660-1678): cherries are the default arm.
        assert_eq!(reel_icon_to_payout_rank(ICON_CHERRIES), PAYOUT_CHERRIES2);
        assert_eq!(reel_icon_to_payout_rank(ICON_MAGNEMITE), PAYOUT_MAGSHELL);
        assert_eq!(reel_icon_to_payout_rank(ICON_PIKACHU), PAYOUT_PIKAPSY);
        assert_eq!(reel_icon_to_payout_rank(ICON_7), PAYOUT_7);
    }

    #[test]
    fn a_reel_advances_one_icon_every_three_frames() {
        // Task_SpinReels (:1280-1300): subpixel 0,1,2 then the position drops.
        // A spinning reel with no destination (`destReelPos` = REEL_LENGTH)
        // never stops — the `pos != dest` test keeps it turning.
        let mut reel = Reel {
            pos: 5,
            subpixel: 0,
            spinning: true,
            dest: REEL_LENGTH as i16,
        };
        for _ in 0..7 {
            assert!(reel.step(), "the strip keeps rolling");
        }
        // Two icons away: 3 frames an icon, and the landing frame reports the
        // reel as stopped.
        let mut reel = Reel {
            pos: 5,
            subpixel: 0,
            spinning: true,
            dest: 3,
        };
        let mut frames = 0;
        while reel.step() {
            frames += 1;
            assert!(frames < 10);
        }
        assert_eq!(frames, 5, "two icons take six frames, five of them moving");
        assert_eq!(reel.pos, 3);
        assert_eq!(reel.subpixel, 0, "the strip rests on an icon boundary");
        assert_eq!(reel.dest, REEL_LENGTH as i16, "the destination is cleared");
    }

    #[test]
    fn a_stopped_reel_keeps_turning_until_its_destination_lands() {
        let mut reel = Reel {
            pos: 10,
            subpixel: 0,
            spinning: true,
            dest: 7,
        };
        let mut frames = 0;
        while reel.step() {
            frames += 1;
            assert!(frames < 30);
        }
        assert_eq!(reel.pos, 7, "it lands exactly on destReelPos");
        assert!(!reel.spinning);
        // A resting reel does not move at all (:1282 `if (spinning || sub)`).
        assert!(!reel.step());
        assert_eq!(reel.pos, 7);
    }

    #[test]
    fn next_reel_position_accounts_for_a_mid_icon_stop() {
        // GetNextReelPosition (:1333-1343).
        let reel = Reel {
            pos: 3,
            subpixel: 0,
            spinning: true,
            dest: 21,
        };
        assert_eq!(reel.next_position(), 3);
        let reel = Reel {
            pos: 3,
            subpixel: 1,
            spinning: true,
            dest: 21,
        };
        assert_eq!(reel.next_position(), 2);
        let reel = Reel {
            pos: 0,
            subpixel: 2,
            spinning: true,
            dest: 21,
        };
        assert_eq!(reel.next_position(), 20, "wraps at the top of the strip");
    }

    #[test]
    fn the_first_stop_lands_within_five_icons_of_the_next_one() {
        // StopReel1 only ever samples offsets 0..=4 (:1395-1405), whichever
        // branch the bias takes.
        for bias in 0..NUM_PAYOUT_TYPES as u8 {
            for reel in 0..NUM_REELS {
                let mut rng = seeded(0x1234 + (bias as u32) * 7 + reel as u32);
                let reels = resting([3, 9, 14]);
                let next = reels[reel].next_position() as i32;
                for _ in 0..40 {
                    let d = stop_reel1(reel, &reels, bias, &mut rng);
                    let travelled = (next - d.dest as i32).rem_euclid(REEL_LENGTH as i32);
                    assert!(
                        (0..=4).contains(&travelled),
                        "bias {bias} reel {reel} travelled {travelled}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_reel_zero_stop_with_no_bias_never_shows_a_cherry_in_the_window() {
        // StopReel1's `machineBias == 0 && whichReel == 0` arm (:1353-1369):
        // every candidate window of three rows is cherry-free.
        let mut rng = seeded(0x5157);
        let reels = resting([0, 0, 0]);
        for _ in 0..200 {
            let d = stop_reel1(0, &reels, PAYOUT_NONE, &mut rng);
            let top = d.dest as i32 + 1;
            for row in 0..3 {
                assert_ne!(
                    icon_at(0, top + row),
                    ICON_CHERRIES,
                    "the no-bonus bias keeps cherries out of reel 0's window"
                );
            }
        }
    }

    #[test]
    fn the_bias_shifts_the_first_stop_towards_its_icon() {
        // With the machine biased at the 7s (StopReel1's forward/backward scan,
        // :1373-1393) reel 1 (which has 7s at strip 0, 12) lands a 7 in the
        // window far more often than chance.
        let mut rng = seeded(0x600D);
        let reels = resting([0, 0, 0]);
        let mut with_seven = 0;
        let trials = 200;
        for _ in 0..trials {
            let d = stop_reel1(1, &reels, PAYOUT_7, &mut rng);
            let top = d.dest as i32 + 1;
            if (0..3).any(|row| icon_at(1, top + row) == ICON_7) {
                with_seven += 1;
            }
        }
        // 7s sit at 2 of 21 strip positions; three rows of 21 give a ~26%
        // chance, and the biased scan (one forward, four back) is far better.
        assert!(
            with_seven > trials / 2,
            "the 7 bias only landed {with_seven}/{trials} sevens"
        );
    }

    #[test]
    fn the_second_and_third_stops_take_the_first_valid_candidate() {
        // StopReel2 / StopReel3 have no RNG at all: with the same inputs they
        // must decide the same destination every time (:1426-1449, :1468-1488).
        let reels = resting([4, 9, 15]);
        for bias in 0..NUM_PAYOUT_TYPES as u8 {
            let d2 = stop_reel2(2, &reels, [0, 1], bias);
            let d2b = stop_reel2(2, &reels, [0, 1], bias);
            assert_eq!(d2, d2b);
            let d3 = stop_reel3(2, &reels, [0, 1], bias);
            let d3b = stop_reel3(2, &reels, [0, 1], bias);
            assert_eq!(d3, d3b);
        }
    }

    #[test]
    fn the_second_and_third_stops_also_land_within_five_icons() {
        let reels = resting([4, 9, 15]);
        for bias in 0..NUM_PAYOUT_TYPES as u8 {
            let next = reels[2].next_position() as i32;
            for (dest, _) in [
                (stop_reel2(2, &reels, [0, 1], bias).dest, 0),
                (stop_reel3(2, &reels, [0, 1], bias).dest, 0),
            ] {
                let travelled = (next - dest as i32).rem_euclid(REEL_LENGTH as i32);
                assert!((0..=4).contains(&travelled), "bias {bias}: {travelled}");
            }
        }
    }

    #[test]
    fn the_second_stop_checks_what_the_first_one_left_showing() {
        // `TwoReelBiasCheck` compares the two reels' visible rows (:1503-1513),
        // so the same press decides differently depending on where the first
        // reel settled — the settled position is an input, not decoration.
        let mut dests = std::collections::BTreeSet::new();
        for first in 0..REEL_LENGTH as i16 {
            let reels = resting([first, 9, 15]);
            // Reel 0 stopped first, reel 2 is being stopped now.
            dests.insert(stop_reel2(2, &reels, [0, 2], PAYOUT_MAGSHELL).dest);
        }
        assert!(
            dests.len() > 1,
            "the first reel's stop must steer the second"
        );
    }

    #[test]
    fn the_third_stop_reads_the_settled_reels() {
        // `OneReelBiasCheck` copies the two settled reels' rows by
        // `reelStopOrder[0]` / `[1]` (:1586-1587), so where they landed is what
        // the third stop is picked against.
        let mut dests = std::collections::BTreeSet::new();
        for pos0 in 0..REEL_LENGTH as i16 {
            for pos1 in 0..REEL_LENGTH as i16 {
                let reels = resting([pos0, pos1, 15]);
                dests.insert(stop_reel3(2, &reels, [0, 1], PAYOUT_MAGSHELL).dest);
            }
        }
        assert!(dests.len() > 1, "the settled reels steer the last stop");
        // …and the *stopping* reel's own candidate position matters too.
        let mut reel_dests = std::collections::BTreeSet::new();
        for pos in 0..REEL_LENGTH as i16 {
            let reels = resting([4, 9, pos]);
            reel_dests.insert(stop_reel3(2, &reels, [0, 1], PAYOUT_ROCKET).dest);
        }
        assert!(reel_dests.len() > 1, "the strip's phase matters as well");
    }

    #[test]
    fn a_finished_spin_is_scored_by_calc_payout() {
        // End to end: the strips rest so that each reel's middle row (its
        // position + 2) is a rocket — reel 0 strip 11, reel 1 strip 15, reel 2
        // strip 20 — and `calc_payout` scores what the player sees.
        let reels = resting([9, 13, 18]);
        let icons = visible_icons([reels[0].pos, reels[1].pos, reels[2].pos]);
        assert_eq!(
            icons,
            [
                ICON_PSYDUCK,
                ICON_ROCKET,
                ICON_CHERRIES,
                ICON_CHERRIES,
                ICON_ROCKET,
                ICON_PSYDUCK,
                ICON_SHELLDER,
                ICON_ROCKET,
                ICON_7,
            ]
        );
        // The rocket row pays 100; the bottom row (CHERRIES, PSYDUCK, 7) and
        // the bl-tr diagonal (CHERRIES, ROCKET, SHELLDER) each start with a
        // cherry and pay the 2-coin pair, which is why the total is 104.
        let ev = calc_payout(3, &icons);
        assert_eq!(ev.best_match, PAYOUT_ROCKET);
        assert_eq!(ev.payout, 100 + 2 + 2);
        assert_eq!(ev.win_lines, [false, false, true, true, true]);
    }

    #[test]
    fn the_machine_id_roll_follows_the_roms_weighting() {
        // GetRandomSlotMachineId (src/field_specials.c:387-391): 22 entries,
        // 0 eleven times, 5 once.
        let mut rng = seeded(0x5EED);
        let mut counts = [0usize; 6];
        for _ in 0..22_000 {
            counts[roll_machine_idx(&mut rng) as usize] += 1;
        }
        assert!(counts[0] > counts[1], "machine 0 is the common one");
        assert!(counts[5] > 0 && counts[5] < counts[4]);
        assert_eq!(counts.iter().sum::<usize>(), 22_000);
    }

    #[test]
    fn the_bias_roll_picks_a_class_from_the_machines_table() {
        // CalcSlotBias (:1680-1705): rval = Random()/4 in 0..=16383 against
        // the machine's thresholds; falling off the table's end leaves the
        // class at `NUM_PAYOUT_TYPES - 1`, the 7s. The block only runs while
        // the bias is below the rockets, so each sample starts there.
        let mut rng = seeded(0x7777);
        let mut seen = [0usize; NUM_PAYOUT_TYPES];
        for _ in 0..8000 {
            let start = Bias {
                machine_bias: PAYOUT_NONE,
                cooldown: 0,
            };
            let out = calc_slot_bias(0, &start, &mut rng);
            seen[out.machine_bias as usize] += 1;
        }
        assert!(seen[PAYOUT_NONE as usize] > 0);
        assert!(seen[PAYOUT_7 as usize] > 0, "the table's tail is the 7s");
        assert!(seen[PAYOUT_MAGSHELL as usize] > 0);
        // Machine 5's thresholds are the loosest (0x1fc9 vs 0x1fa1): over the
        // same seed it must bias "nothing" no more often than machine 0.
        let mut rng0 = seeded(0x99);
        let mut rng5 = seeded(0x99);
        let mut none0 = 0;
        let mut none5 = 0;
        for _ in 0..2000 {
            let start = Bias {
                machine_bias: PAYOUT_NONE,
                cooldown: 0,
            };
            if calc_slot_bias(0, &start, &mut rng0).machine_bias == PAYOUT_NONE {
                none0 += 1;
            }
            if calc_slot_bias(5, &start, &mut rng5).machine_bias == PAYOUT_NONE {
                none5 += 1;
            }
        }
        assert!(none5 <= none0, "machine 5 misses less often than machine 0");
    }

    #[test]
    fn the_seven_cooldown_re_arms_on_a_no_bonus_spin() {
        // An armed `biasCooldown` with a "nothing" class: the ROM rolls 70%
        // (`(int)(0.7 * 0x3FFF)`, :1699) to re-arm for 5 or 60 spins before
        // ticking down. The cooldown never gates the class itself — it only
        // book-keeps how long the machine stays "hot".
        let mut rng = seeded(0x2B1A5);
        let (mut rearmed, mut ticked, mut sevens) = (0, 0, 0);
        let trials = 8000;
        for _ in 0..trials {
            let bias = Bias {
                machine_bias: PAYOUT_NONE,
                cooldown: 1,
            };
            let out = calc_slot_bias(0, &bias, &mut rng);
            if out.cooldown > 0 {
                rearmed += 1;
            } else {
                ticked += 1;
            }
            if out.machine_bias == PAYOUT_7 {
                sevens += 1;
            }
        }
        // A no-bonus roll is ~49% of spins (0x1fa1/0x4000) and 70% of those
        // re-arm, so the cooldown outlives a spin about a third of the time.
        assert!(rearmed > 0 && ticked > 0);
        let rate = rearmed as f64 / trials as f64;
        assert!((0.25..0.45).contains(&rate), "re-arm rate {rate}");
        // ~6% of the table's tail is the 7 class (16384 - 0x3bfc).
        let seven_rate = sevens as f64 / trials as f64;
        assert!(
            (0.03..0.09).contains(&seven_rate),
            "7 bias rate {seven_rate}"
        );
        // The whole block only runs below the rocket bias: a machine already
        // biased at the rockets keeps its bias *and* its cooldown (:1690).
        let bias = Bias {
            machine_bias: PAYOUT_ROCKET,
            cooldown: 7,
        };
        let out = calc_slot_bias(0, &bias, &mut rng);
        assert_eq!(out.cooldown, 7);
        assert_eq!(out.machine_bias, PAYOUT_ROCKET, "the bias stays put");
    }

    #[test]
    fn the_bias_table_has_one_row_per_machine_index() {
        assert_eq!(REEL_BIAS_CHANCES.len(), 6);
        assert_eq!(SLOT_MACHINE_INDICES.iter().copied().max(), Some(5));
        for row in REEL_BIAS_CHANCES.iter() {
            // The classes ascend: each threshold is past the one before.
            for i in 1..NUM_PAYOUT_TYPES - 1 {
                assert!(row[i] > row[i - 1], "{row:?}");
            }
            assert!(
                row[PAYOUT_7 as usize] < 0x100,
                "the 7 slot is the cooldown roll"
            );
        }
    }
}
