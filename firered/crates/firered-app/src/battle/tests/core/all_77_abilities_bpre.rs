//! Exhaustive BPRE v1.0 verification across all 77 Gen 3 abilities (`1..=77`)
//! and 386 species ability slots, plus targeted regression checks for ability
//! timing/immunity edge cases fixed against `pret/pokefirered`.

use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn raw_pokedex_json() -> serde_json::Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/pokedex.json"
    ))
    .expect("read assets/pokedex.json");
    serde_json::from_str(&text).expect("parse assets/pokedex.json")
}

fn raw_ability_text_json() -> serde_json::Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/summary/ability_text.json"
    ))
    .expect("read assets/summary/ability_text.json");
    serde_json::from_str(&text).expect("parse ability_text.json")
}

#[test]
fn all_77_abilities_and_386_species_slots_match_bpre_invariants() {
    let raw = raw_pokedex_json();
    let ab_json = raw_ability_text_json();
    let ab_map = ab_json.as_object().expect("ability_text map");
    assert_eq!(ab_map.len(), 78, "NONE + 77 Gen 3 abilities (1..=77)");

    let d = dex();
    let species = raw["species"].as_array().expect("species array");
    let mut active_species_count = 0usize;
    let mut ability_bearers: BTreeMap<String, usize> = BTreeMap::new();
    let mut all_assigned = BTreeSet::new();

    for sp_row in species {
        let name = sp_row["name"].as_str().unwrap_or("");
        let base_hp = sp_row["base_hp"].as_u64().unwrap_or(0);
        if name == "NONE" || base_hp == 0 || name.starts_with("OLD_UNOWN") {
            continue;
        }
        active_species_count += 1;
        let slots = sp_row["abilities"].as_array().expect("species abilities");
        assert_eq!(slots.len(), 2, "{name} must have 2 ability slots");
        let a0 = slots[0].as_str().unwrap();
        let a1 = slots[1].as_str().unwrap();
        assert_ne!(a0, "NONE", "{name} primary ability cannot be NONE");
        *ability_bearers.entry(a0.to_string()).or_default() += 1;
        all_assigned.insert(a0.to_string());
        if a1 != "NONE" {
            *ability_bearers.entry(a1.to_string()).or_default() += 1;
            all_assigned.insert(a1.to_string());
        }

        // Verify personality bit-0 parity selects slot 0 vs slot 1 (or falls back to slot 0).
        let mut m_even = Mon::new(&d, name, 20, &["TACKLE"]);
        m_even.apply_personality(0x1234_5670, &d);
        assert_eq!(m_even.ability.as_deref(), Some(a0), "{name} even personality -> slot 0");

        let mut m_odd = Mon::new(&d, name, 20, &["TACKLE"]);
        m_odd.apply_personality(0x1234_5671, &d);
        let expected_odd = if a1 != "NONE" { a1 } else { a0 };
        assert_eq!(
            m_odd.ability.as_deref(),
            Some(expected_odd),
            "{name} odd personality -> slot 1 or fallback slot 0"
        );
    }

    assert_eq!(active_species_count, 386, "all 386 Gen 1-3 species accounted for");
    // CACOPHONY (#76) is the sole unused ability in BPRE v1.0; all other 76 are borne by >=1 species.
    assert_eq!(ability_bearers.get("CACOPHONY").copied().unwrap_or(0), 0);
    assert_eq!(
        all_assigned.len(),
        76,
        "all 76 used Gen 3 abilities assigned across the 386 species"
    );
}

#[test]
fn volt_absorb_water_absorb_and_flash_fire_bpre_edge_cases() {
    let d = dex();
    let c = chart();

    // 1. VOLT_ABSORB heals 1/4 max HP, syncs player party[0].hp, AND emits heal message to steps.
    let party = vec![Mon::new(&d, "JOLTEON", 40, &["SPLASH"])];
    let mut b = Battle::new(&d, party, "PIKACHU", 40, 5);
    b.player.ability = Some("VOLT_ABSORB".into());
    b.player.max_hp = 120;
    b.player.hp = 60;
    b.party[0].max_hp = 120;
    b.party[0].hp = 60;
    b.enemy.moves = vec![("THUNDERBOLT".into(), 15)];
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.player.hp, 90, "VOLT_ABSORB healed 1/4 of 120 = 30 HP");
    assert_eq!(b.party[0].hp, 90, "party[0].hp synced on player absorb heal");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("restored 30 HP"))),
        "absorb heal message must be pushed to steps, not discarded"
    );

    // 2. Full-HP VOLT_ABSORB prints "made THUNDERBOLT useless!" without overhealing.
    b.player.hp = 120;
    b.party[0].hp = 120;
    let steps_full = b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.player.hp, 120);
    assert!(
        steps_full
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("made THUNDERBOLT useless"))),
        "full-HP VOLT_ABSORB message missing"
    );

    // 3. THUNDER_WAVE (power 0) is NOT absorbed by VOLT_ABSORB in BPRE v1.0 — paralyzes LANTURN!
    let party = vec![Mon::new(&d, "PIKACHU", 40, &["THUNDER_WAVE"])];
    let mut b = Battle::new(&d, party, "LANTURN", 40, 3);
    b.enemy.ability = Some("VOLT_ABSORB".into());
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.player.speed = 300;
    b.plan_turn(&d, &c, "THUNDER_WAVE");
    assert_eq!(
        b.enemy_status,
        StatusCondition::Paralysis,
        "Gen 3 VOLT_ABSORB only absorbs damaging Electric moves, not THUNDER_WAVE"
    );

    // 4. Frozen FLASH_FIRE defender does NOT absorb Fire moves (thaws/takes hit instead).
    let party = vec![Mon::new(&d, "CHARIZARD", 50, &["FLAMETHROWER"])];
    let mut b = Battle::new(&d, party, "ARCANINE", 40, 7);
    b.enemy.ability = Some("FLASH_FIRE".into());
    b.enemy_status = StatusCondition::Freeze;
    b.enemy.hp = 200;
    b.enemy.max_hp = 200;
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.player.speed = 300;
    b.plan_turn(&d, &c, "FLAMETHROWER");
    assert!(
        !b.enemy_flash_fire,
        "frozen FLASH_FIRE bearer cannot activate FLASH_FIRE"
    );
    assert!(b.enemy.hp < 200, "frozen FLASH_FIRE bearer takes Fire damage");
}

#[test]
fn speed_boost_skips_mid_turn_switch_in_first_turn_2() {
    let d = dex();
    let c = chart();

    // Lead NINJASK gets +1 Speed at end of Turn 1 (first_turn: 2 -> 1 in clear_turn_flags).
    let party = vec![Mon::new(&d, "NINJASK", 40, &["SPLASH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 30, 5);
    b.player.ability = Some("SPEED_BOOST".into());
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.player_stages.speed, 1, "lead NINJASK gets +1 Speed on Turn 1");

    // Mid-turn switch-in (player_first_turn == 2 at ent_speed_boost) does NOT boost!
    b.player_stages.speed = 0;
    b.player_first_turn = 2;
    let mut steps = Vec::new();
    b.ent_speed_boost(true, &mut steps);
    assert_eq!(
        b.player_stages.speed, 0,
        "mid-turn switch-in (isFirstTurn == 2) skips SPEED_BOOST"
    );
}
