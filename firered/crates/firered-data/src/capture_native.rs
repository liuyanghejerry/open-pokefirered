//! Cmd_handleballthrow's command-boundary calculation and write requests.
//!
//! This is not the ball controller, Special animation or result script VM.
//! Callers publish the returned packet and apply the physical party write.
use crate::encounters::EncounterRng;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Results {
    pub attempts: [u8; 11],
    pub used_master: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub item: u16,
    pub flags: u32,
    pub exec: u32,
    pub attacker: u8,
    pub party_index: usize,
    pub party_count: usize,
    pub catch_rate: u8,
    pub safari_factor: u8,
    pub level: u8,
    pub types: [u8; 2],
    pub map_type: u8,
    pub caught: bool,
    pub turn: u8,
    pub max_hp: u16,
    pub hp: u16,
    pub status: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script { Ghost, Trainer, Tutorial, Success, Shake }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emission {
    pub active: u8,
    pub target: u8,
    pub exec: u32,
    pub packet: [u8; 2],
    pub script: Script,
    /// None leaves MULTISTRING_CHOOSER unchanged (special branches).
    pub chooser: Option<u8>,
    /// SetMonData on this physical enemy party row, before animation.
    pub caught_ball: Option<(usize, u16)>,
    pub catch_rate: Option<u8>,
    pub multiplier: Option<u8>,
    pub odds: Option<u32>,
    pub threshold: Option<u32>,
}

pub fn ball_multiplier(item: u16, level: u8, types: [u8; 2], map_type: u8,
                       caught: bool, turn: u8) -> u8 {
    match item {
        // The Master Ball really reads the zero byte preceding the table in
        // BPRE rev0. It still performs the first zero-threshold shake draw.
        1 => 0,
        2 => 20,
        3 | 5 => 15,
        4 | 11 | 12 => 10,
        6 => if types.iter().any(|t| matches!(t, 6 | 11)) { 30 } else { 10 },
        7 => if map_type == 5 { 35 } else { 10 },
        8 => if level < 40 { (40 - level).max(10) } else { 10 },
        9 => if caught { 30 } else { 10 },
        10 => turn.wrapping_add(10).min(40),
        _ => panic!("unadmitted native ball item {item}"),
    }
}

fn divide(n: u32, d: u32) -> u32 {
    // BPRE's unsigned division leaf returns zero for divisor zero.
    if d == 0 { 0 } else { n / d }
}
fn sqrt(n: u32) -> u32 {
    let (mut lo, mut hi) = (0u32, 65536u32);
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if u64::from(mid) * u64::from(mid) <= u64::from(n) { lo = mid; }
        else { hi = mid; }
    }
    lo
}

pub fn execute(i: Input, results: &mut Results, rng: &mut EncounterRng) -> Option<Emission> {
    // The global barrier precedes even attacker/target assignment and RNG.
    if i.exec != 0 { return None; }
    assert_eq!(i.flags & 2, 0, "link capture command is outside this admission");
    assert!((1..=12).contains(&i.item) && i.attacker < 4 && i.party_index < 6);
    let mut out = Emission {
        active: i.attacker, target: i.attacker ^ 1,
        exec: 1 << i.attacker, packet: [13, 0], script: Script::Shake,
        chooser: None, caught_ball: None, catch_rate: None, multiplier: None,
        odds: None, threshold: None,
    };
    // Exact original precedence. These branches do not count attempts,
    // assign caught metadata/chooser or call Random.
    if i.flags & 0x8000 != 0 {
        out.packet[1] = 6; out.script = Script::Ghost;
    } else if i.flags & 8 != 0 {
        out.packet[1] = 5; out.script = Script::Trainer;
    } else if i.flags & (0x10000 | 0x200) != 0 {
        out.packet[1] = 4; out.script = Script::Tutorial;
    } else {
        // catchRate is u8: truncation, including admitted diagnostic factors
        // above the naturally reachable Safari range, is not a clamp.
        let rate = if i.item == 5 { (u32::from(i.safari_factor) * 1275 / 100) as u8 }
                   else { i.catch_rate };
        let multiplier = ball_multiplier(i.item, i.level, i.types, i.map_type, i.caught, i.turn);
        let hp_factor = (u32::from(i.max_hp) * 3).wrapping_sub(u32::from(i.hp) * 2);
        let mut odds = divide((u32::from(rate) * u32::from(multiplier) / 10)
            .wrapping_mul(hp_factor), 3 * u32::from(i.max_hp));
        if i.status & (7 | 0x20) != 0 { odds = odds.wrapping_mul(2); }
        if i.status & (8 | 0x10 | 0x40 | 0x80) != 0 { odds = odds.wrapping_mul(15) / 10; }
        if i.item != 5 {
            if i.item == 1 { results.used_master = true; }
            else { results.attempts[usize::from(i.item - 2)] =
                results.attempts[usize::from(i.item - 2)].saturating_add(1); }
        }
        out.catch_rate = Some(rate); out.multiplier = Some(multiplier); out.odds = Some(odds);
        let shakes = if odds > 254 { 4 } else {
            let threshold = divide(1048560, sqrt(sqrt(divide(16711680, odds))));
            out.threshold = Some(threshold);
            let mut n = 0;
            while n < 4 && rng.next(65536) < threshold { n += 1; }
            if i.item == 1 { 4 } else { n }
        };
        out.packet[1] = shakes;
        if shakes == 4 {
            out.script = Script::Success;
            out.caught_ball = Some((i.party_index, i.item));
            out.chooser = Some(if i.party_count == 6 { 0 } else { 1 });
        } else { out.chooser = Some(shakes); }
    }
    Some(out)
}

#[cfg(test)]
#[path = "capture_native_tests.rs"]
mod tests;
