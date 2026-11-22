//! Trainer prizes, Pay Day and Pickup in the local victory scripts.

use crate::{EncounterRng, Mon, Pokedex};

#[derive(Default, Debug)]
pub struct BattleMoney {
    scattered: u16,
    credit: u32,
    trainer_paid: bool,
}

// Older callers use this owner only for the Pay Day command.
pub use BattleMoney as PayDay;

impl BattleMoney {
    /// Cmd_getmoneyreward precedes the prize printer; givepaydaymoney runs
    /// after it. A caller may drain the wallet credit after either command.
    pub fn award_trainer_prize(&mut self, prize: u32) -> bool {
        if self.trainer_paid || prize == 0 { return false; }
        self.trainer_paid = true;
        self.credit = self.credit.saturating_add(prize);
        true
    }

    pub fn scatter(&mut self, attacker_level: u8) {
        self.scattered = self.scattered.saturating_add(u16::from(attacker_level) * 5);
    }

    /// givepaydaymoney credits the full product. Its text buffer holds a halfword.
    pub fn give(&mut self, multiplier: u32) -> Option<u16> {
        let scattered = std::mem::take(&mut self.scattered);
        if scattered == 0 {
            return None;
        }
        let amount = u32::from(scattered) * multiplier;
        self.credit = self.credit.saturating_add(amount);
        Some(amount as u16)
    }

    pub fn apply_credit(&mut self, wallet: &mut u32) {
        let credit = self.take_credit();
        if credit != 0 { *wallet = wallet.saturating_add(credit).min(999_999); }
    }

    pub fn take_credit(&mut self) -> u32 {
        std::mem::take(&mut self.credit)
    }
}

fn pickup_drop(roll: u32) -> &'static str {
    match roll {
        0..=14 => "ORAN_BERRY",
        15..=24 => "CHERI_BERRY",
        25..=34 => "CHESTO_BERRY",
        35..=44 => "PECHA_BERRY",
        45..=54 => "RAWST_BERRY",
        55..=64 => "ASPEAR_BERRY",
        65..=74 => "PERSIM_BERRY",
        75..=79 => "TM10",
        80..=84 => "PP_UP",
        85..=89 => "RARE_CANDY",
        90..=94 => "NUGGET",
        95 => "SPELON_BERRY",
        96 => "PAMTRE_BERRY",
        97 => "WATMEL_BERRY",
        98 => "DURIN_BERRY",
        _ => "BELUE_BERRY",
    }
}

/// Called in original party order, using the persistent mon (including fainted
/// members). Only an eligible member draws, then a successful roll draws again.
pub fn pickup(mon: &Mon, held: Option<&str>, rng: &mut EncounterRng) -> Option<&'static str> {
    if !matches!(held, None | Some("NONE")) || matches!(mon.species_or_egg(), "" | "NONE" | "EGG") {
        return None;
    }
    let ability = mon.ability.as_deref().or_else(|| {
        Pokedex::shared()
            .species(&mon.species)?
            .abilities
            .first()
            .map(String::as_str)
    });
    if ability == Some("PICKUP") && rng.next(10) == 0 {
        Some(pickup_drop(rng.next(100)))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pickup_uses_all_sixteen_firered_drops_and_only_eligible_slots_draw() {
        let chances = [
            ("ORAN_BERRY", 15),
            ("CHERI_BERRY", 10),
            ("CHESTO_BERRY", 10),
            ("PECHA_BERRY", 10),
            ("RAWST_BERRY", 10),
            ("ASPEAR_BERRY", 10),
            ("PERSIM_BERRY", 10),
            ("TM10", 5),
            ("PP_UP", 5),
            ("RARE_CANDY", 5),
            ("NUGGET", 5),
            ("SPELON_BERRY", 1),
            ("PAMTRE_BERRY", 1),
            ("WATMEL_BERRY", 1),
            ("DURIN_BERRY", 1),
            ("BELUE_BERRY", 1),
        ];
        let expected: Vec<_> = chances
            .into_iter()
            .flat_map(|(name, n)| std::iter::repeat(name).take(n))
            .collect();
        assert_eq!((0..100).map(pickup_drop).collect::<Vec<_>>(), expected);

        let dex = Pokedex::shared();
        let mut mon = Mon::new(dex, "MEOWTH", 3, &["SCRATCH"]);
        let mut rng = EncounterRng::from_native_state(85);
        for (egg, bad_egg, ability, held) in [
            (true, false, "PICKUP", None),
            (false, true, "PICKUP", None),
            (false, false, "PICKUP", Some("ORAN_BERRY")),
            (false, false, "LIMBER", None),
        ] {
            mon.is_egg = egg;
            mon.is_bad_egg = bad_egg;
            mon.ability = Some(ability.into());
            assert_eq!(pickup(&mon, held, &mut rng), None);
        }
        assert_eq!(rng.calls(), 0);
        mon.ability = None; // legacy party row: MEOWTH's first ability
        mon.hp = 0;
        assert_eq!(pickup(&mon, None, &mut rng), Some("SPELON_BERRY"));
        assert_eq!(pickup(&mon, None, &mut rng), Some("ORAN_BERRY"));
        assert_eq!(rng.calls(), 4);
    }

    #[test]
    fn pay_day_saturates_then_credits_the_full_product_once() {
        let mut coins = PayDay::default();
        assert_eq!(coins.give(2), None);
        for _ in 0..140 {
            coins.scatter(100);
        }
        assert_eq!(coins.give(2), Some(65_534));
        assert_eq!(coins.give(2), None);
        assert_eq!(coins.take_credit(), 131_070);
        assert_eq!(coins.take_credit(), 0);
    }

    #[test]
    fn trainer_prize_and_pay_day_survive_a_single_wallet_update() {
        let mut money = BattleMoney::default();
        assert!(money.award_trainer_prize(240));
        assert!(!money.award_trainer_prize(240));
        money.scatter(20);
        assert_eq!(money.give(2), Some(200));
        let mut wallet = 1000;
        money.apply_credit(&mut wallet);
        assert_eq!(wallet, 1440);
        money.apply_credit(&mut wallet);
        assert_eq!(wallet, 1440);
    }

    #[test]
    fn pickup_items_and_rng_match_original_c_for_all_65536_initial_seeds() {
        let meowth = Mon::new(Pokedex::shared(), "MEOWTH", 8, &["SCRATCH"]);
        let mut party = vec![meowth; 6];
        party[1].held_item = Some("NUGGET".into());
        party[2].is_egg = true;
        party[3] = Mon::new(Pokedex::shared(), "RATTATA", 9, &["TACKLE"]);
        party[3].ability = Some("GUTS".into());
        party[4].hp = 0;
        party[5].species = "NONE".into();
        let items = crate::ItemDb::load();
        let mut hash = 0xcbf29ce484222325u64;
        let mut append = |bytes: &[u8]| {
            for &byte in bytes {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        };
        let mut drops = 0;
        for seed in 0..=u16::MAX {
            let mut rng = EncounterRng::from_native_state(u32::from(seed));
            for mon in &party {
                let held = mon.held_item.as_deref();
                let found = pickup(mon, held, &mut rng);
                drops += usize::from(found.is_some());
                let id = found
                    .or(held)
                    .map_or(0, |item| items.index_of(item).unwrap() as u16);
                append(&id.to_le_bytes());
            }
            append(&rng.state().to_le_bytes());
            append(&[rng.calls() as u8]);
        }
        // Cmd_pickup + Random from pret/pokefirered 037335f, in slot order.
        assert_eq!((drops, hash), (13_250, 0xffd7_df5b_528c_6833));
    }
}
