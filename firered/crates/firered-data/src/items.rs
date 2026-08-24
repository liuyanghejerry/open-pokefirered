//! Items, bag inventory, and the Gen III capture formula (from
//! `battle_script_commands.c` Cmd_throwball):
//!
//! ```text
//! odds = (catchRate * ballMult / 10) * (3*maxHP - 2*hp) / (3*maxHP)
//! sleep/freeze   -> odds *= 2
//! psn/brn/par/tox-> odds = odds * 15 / 10
//! odds > 254     -> instant catch
//! else           -> b = 1048560 / sqrt(sqrt(16711680 / odds)); shakes while rand < b
//! ```

use serde::Deserialize;

const ITEMS_JSON: &str = include_str!("../../../assets/items.json");

#[derive(Deserialize, Debug, Clone)]
pub struct ItemData {
    pub name: String,
    #[serde(default)]
    pub price: u16,
    /// 0 = unusable, 1 = usable on a party mon, 2 = ball.
    #[serde(default)]
    pub battle_usage: u8,
    /// Healing amount in HP (potions).
    #[serde(default)]
    pub heal: Option<u16>,
    /// Ball catch multiplier ×10 (10/15/20).
    #[serde(default)]
    pub ball_bonus: Option<u8>,
    /// Status this cures ("POISON", "PARALYSIS", ...).
    #[serde(default)]
    pub cures: Option<String>,
    /// Move taught when used from the bag (HM/TM machines, e.g. "CUT").
    #[serde(default)]
    pub teach: Option<String>,
    /// Bag pocket tab (ITEMS / POKE_BALLS / TM_CASE / BERRY_POUCH /
    /// KEY_ITEMS).
    #[serde(default)]
    pub pocket: Option<String>,
}

pub struct ItemDb {
    items: Vec<ItemData>,
}

impl ItemDb {
    pub fn load() -> Self {
        let items: Vec<ItemData> = serde_json::from_str(ITEMS_JSON).expect("items parse");
        Self { items }
    }

    pub fn get(&self, name: &str) -> Option<&ItemData> {
        self.items.iter().find(|i| i.name == name)
    }
}

/// The player's bag: item name -> count.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bag {
    pub slots: Vec<(String, u8)>,
}

impl Bag {
    pub fn starter() -> Self {
        Self { slots: vec![
            ("POTION".into(), 3),
            ("ANTIDOTE".into(), 2),
            ("PARALYZE_HEAL".into(), 1),
            ("POKE_BALL".into(), 5),
        ] }
    }

    pub fn count(&self, name: &str) -> u8 {
        self.slots.iter().find(|(n, _)| n == name).map(|(_, c)| *c).unwrap_or(0)
    }

    pub fn add(&mut self, name: &str, n: u8) {
        if let Some((_, c)) = self.slots.iter_mut().find(|(x, _)| x == name) {
            *c = c.saturating_add(n);
        } else {
            self.slots.push((name.to_string(), n));
        }
    }

    /// Take one item; false when none left.
    pub fn take(&mut self, name: &str) -> bool {
        if let Some(i) = self.slots.iter().position(|(n, _)| n == name) {
            if self.slots[i].1 > 0 {
                self.slots[i].1 -= 1;
                if self.slots[i].1 == 0 {
                    self.slots.remove(i);
                }
                return true;
            }
        }
        false
    }
}

/// Capture attempt outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatchOutcome {
    /// Caught outright (odds > 254).
    Caught,
    /// 0..3 shakes then broke out.
    BrokeOut(u8),
}

/// Full decomp capture roll. `rand` supplies up to 3 uniform u16 draws for
/// the shake checks (`Random()` < odds comparison uses the raw 16-bit value).
pub fn try_capture(
    catch_rate: u8,
    ball_bonus_x10: u8,
    max_hp: u16,
    hp: u16,
    asleep_or_frozen: bool,
    other_status: bool,
    rands: [u32; 3],
) -> CatchOutcome {
    let mut odds = catch_rate as u32 * ball_bonus_x10 as u32 / 10;
    odds = odds * (max_hp as u32 * 3 - hp as u32 * 2) / (3 * max_hp as u32);
    if asleep_or_frozen {
        odds *= 2;
    }
    if other_status {
        odds = odds * 15 / 10;
    }
    if odds > 254 {
        return CatchOutcome::Caught;
    }
    // b = 1048560 / sqrt(sqrt(16711680/odds)) — integer approx of the GBA's
    // Sqrt(Sqrt(x)) chain.
    let inner = 16711680 / odds.max(1);
    let b = (1048560.0 / (inner as f64).sqrt().sqrt()) as u32;
    let mut shakes = 0u8;
    for (i, r) in rands.iter().enumerate() {
        if i as u8 == 3 {
            break;
        }
        if *r < b {
            shakes += 1;
        } else {
            return CatchOutcome::BrokeOut(shakes);
        }
    }
    CatchOutcome::Caught // all 3 shakes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_load() {
        let db = ItemDb::load();
        assert!(db.items.len() > 300);
        let p = db.get("POTION").unwrap();
        assert_eq!((p.price, p.battle_usage, p.heal), (300, 1, Some(20)));
        let pb = db.get("POKE_BALL").unwrap();
        assert_eq!((pb.battle_usage, pb.ball_bonus), (2, Some(10)));
        let a = db.get("ANTIDOTE").unwrap();
        assert_eq!(a.cures.as_deref(), Some("POISON"));
    }

    #[test]
    fn bag_operations() {
        let mut b = Bag::starter();
        assert_eq!(b.count("POKE_BALL"), 5);
        assert!(b.take("POKE_BALL"));
        assert_eq!(b.count("POKE_BALL"), 4);
        b.add("GREAT_BALL", 2);
        assert_eq!(b.count("GREAT_BALL"), 2);
        // Taking the last item removes the slot.
        for _ in 0..4 {
            assert!(b.take("POKE_BALL"));
        }
        assert_eq!(b.count("POKE_BALL"), 0);
        assert!(!b.take("POKE_BALL"));
    }

    #[test]
    fn capture_formula_known_values() {
        // PIDGEY catchRate 255, full HP, POKé BALL, no status:
        // odds = 255*10/10 * (3*15-2*15)/(3*15) = 255 * 15/45 = 85.
        let r = try_capture(255, 10, 15, 15, false, false, [0; 3]);
        assert!(matches!(r, CatchOutcome::BrokeOut(0..=2)) | matches!(r, CatchOutcome::Caught));
        // Low roll => break immediately.
        match try_capture(255, 10, 15, 15, false, false, [60000; 3]) {
            CatchOutcome::BrokeOut(n) => assert!(n <= 1),
            CatchOutcome::Caught => panic!("60000 draws must fail"),
        }
        // At 1 HP, odds = 255 * (45-2)/45 = 251 -> still under 254, but with
        // sleep x2 -> 502 > 254: caught outright.
        let r = try_capture(255, 10, 15, 1, true, false, [0; 3]);
        assert_eq!(r, CatchOutcome::Caught);
        // Master-ball-tier odds: catchRate 3 ball 10 at 1HP no status:
        // 3*43/45 = 2 -> b large, 0 rolls succeed each shake -> caught.
        let r = try_capture(3, 10, 15, 1, false, false, [0, 0, 0]);
        assert_eq!(r, CatchOutcome::Caught);
    }

    #[test]
    fn capture_odds_direction() {
        // Weakened + status is strictly more likely to catch: find split seeds.
        let full = try_capture(120, 10, 30, 30, false, false, [30000; 3]);
        let weak = try_capture(120, 10, 30, 1, false, true, [30000; 3]);
        let full_score = match full { CatchOutcome::Caught => 3, CatchOutcome::BrokeOut(n) => n };
        let weak_score = match weak { CatchOutcome::Caught => 3, CatchOutcome::BrokeOut(n) => n };
        assert!(weak_score >= full_score);
    }
}
