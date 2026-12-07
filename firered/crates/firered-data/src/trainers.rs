//! Trainer data for the gym slice: parsed roster from trainers.h/parties.h
//! (see assets/trainers.json) with the party per trainer.

use crate::pokedex::Mon;
use serde::Deserialize;

#[cfg(test)]
const TRAINERS_JSON: &str = include_str!("../../../assets/trainers.json");

include!(concat!(env!("OUT_DIR"), "/static_trainers.rs"));

/// CreateBoxMon's OT_ID_RANDOM_NO_SHINY branch. Personality and fixed IVs
/// already belong to the trainer template; Random32 chooses the OT and
/// retries until it cannot make this personality shiny.
pub fn assign_nonshiny_ot(mon: &mut Mon, rng: &mut crate::encounters::EncounterRng) {
    loop {
        let low=rng.next(65536);
        let ot=low | (rng.next(65536)<<16);
        let xor=ot ^ mon.personality;
        if ((xor>>16) ^ (xor&65535)) >= 8 {
            mon.ot_id=ot;
            mon.shiny=false;
            return;
        }
    }
}

#[cfg(test)]
mod ot_creation_tests {
    use super::*;
    #[test]
    fn nonshiny_ot_matches_full_original_create_mon_and_retries() {
        let dex=crate::pokedex::Pokedex::load();let mut tested=0;let mut double_retry=false;
        for line in include_str!("../../../docs/regression-trainer-ot-rom/trace.csv").lines().skip(1) {
            let r:Vec<u32>=line.split(',').map(|s|s.parse().unwrap()).collect();
            if r[2]!=2 {continue;}
            let mut mon=Mon::new(&dex,"RATTATA",5,&["TACKLE"]);
            mon.apply_personality(r[1],&dex);
            let mut rng=crate::encounters::EncounterRng::from_native_state(r[0]);
            assign_nonshiny_ot(&mut mon,&mut rng);
            assert_eq!((mon.ot_id,rng.state(),rng.calls()),(r[3],r[4],u64::from(r[5])),"seed={} pid={}",r[0],r[1]);
            assert!(!mon.shiny);double_retry|=r[5]>=6;tested+=1;
        }
        assert_eq!(tested,25);assert!(double_retry);
    }
}

/// One char of a name as the ROM's text engine stores it — the charmap byte
/// (`CreateNPCTrainerParty` hashes those, not the ASCII values).
fn ascii_code(b: u8) -> u8 {
    crate::font_gen::ascii_to_code(b).unwrap_or(0) as u8
}

#[derive(Deserialize, Debug, Clone)]
pub struct TrainerMon {
    pub level: u8,
    pub species: String,
    #[serde(default)]
    pub moves: Vec<String>,
    #[serde(default)]
    pub iv: u8,
    #[serde(default)]
    pub held_item: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct TrainerData {
    /// Retired Studio records retain their source slot and identity.
    #[serde(default)]
    pub studio_retired: bool,
    pub id: String,
    pub name: String,
    pub class: String,
    /// `gTrainerClassNames[.trainerClass]` (src/data/text/trainer_class_names.h):
    /// the string the battle text prints before the trainer's name
    /// (battle_message.c:2048). The `{PKMN}` charmap token (charmap.txt:51) is
    /// the font's `PK`+`MN` ligature pair; it is left literal here and expanded
    /// at use time.
    #[serde(default)]
    pub class_display: String,
    /// `TRAINER_PIC_*` battle portrait (decomp `.trainerPic`); the image
    /// itself lives in `crate::battle_bg::trainer_pic`.
    #[serde(default)]
    pub pic: Option<String>,
    /// Prize multiplier by class (`gTrainerMoneyTable`). The battle applies
    /// 4 * lastMonLevel * money_mult, the latched item bonus and (for doubles) 2.
    #[serde(default)]
    pub money_mult: u8,
    pub party: Vec<TrainerMon>,
    /// AI script flags (include/constants/battle_ai.h): bit0 CHECK_BAD_MOVE,
    /// bit1 CHECK_VIABILITY, bit2 TRY_TO_FAINT. trainers.h sets `.aiFlags` on
    /// every row: 657 rows plain CHECK_BAD_MOVE (1), 85 rows CHECK_BAD_MOVE |
    /// CHECK_VIABILITY | TRY_TO_FAINT (7). A row that lost the key would
    /// default to 0 and silently disable the whole AI.
    #[serde(default)]
    pub ai_flags: u8,
    /// Items the trainer may use mid-battle (decomp .items, max 4):
    /// potions heal the active mon below 1/4 HP, FULL_HEAL cures status
    /// (battle_ai_switch_items.c ShouldUseItem).
    #[serde(default)]
    pub items: Vec<String>,
    /// Double battle (decomp .doubleBattle, read at battle_main.c:1556):
    /// both sides field two actives. 33 rows carry the flag — the FRLG
    /// couples/twins plus RSE leftover rows (INTERVIEWER,
    /// LEADER_TATE_LIZA) that sit unreferenced in the table.
    #[serde(default)]
    pub double_battle: bool,
    /// `encounterMusic_gender & F_TRAINER_FEMALE` (include/constants/
    /// trainers.h:442): `CreateNPCTrainerParty` gives a female trainer's mons
    /// the 0x78 personality lean (battle_main.c:1556-1566).
    #[serde(default)]
    pub female: bool,
}

impl StaticTrainerMon {
    fn to_owned(self) -> TrainerMon {
        TrainerMon {
            level: self.level,
            species: self.species.to_string(),
            moves: self.moves.iter().map(|s| (*s).to_string()).collect(),
            iv: self.iv,
            held_item: self.held_item.map(str::to_string),
        }
    }
}

impl StaticTrainer {
    fn into_owned(self) -> TrainerData {
        TrainerData {
            studio_retired: self.studio_retired,
            id: self.id.to_string(),
            name: self.name.to_string(),
            class: self.class.to_string(),
            class_display: self.class_display.to_string(),
            pic: self.pic.map(str::to_string),
            money_mult: self.money_mult,
            party: self
                .party
                .iter()
                .copied()
                .map(StaticTrainerMon::to_owned)
                .collect(),
            ai_flags: self.ai_flags,
            items: self.items.iter().map(|s| (*s).to_string()).collect(),
            double_battle: self.double_battle,
            female: self.female,
        }
    }
}

#[derive(Clone)]
struct CustomTrainerDb {
    trainers: std::sync::Arc<Vec<TrainerData>>,
    by_id: std::sync::Arc<std::collections::HashMap<String, usize>>,
}

#[derive(Clone, Default)]
pub struct TrainerDb {
    custom: Option<CustomTrainerDb>,
}

impl TrainerDb {
    #[inline]
    fn lazy_static_trainer(idx: usize) -> Option<&'static TrainerData> {
        static CACHE: crate::static_catalogs::LazyIdxCache<TrainerData> =
            crate::static_catalogs::LazyIdxCache::new();
        let row = STATIC_TRAINERS.get(idx)?;
        Some(CACHE.get_or_init(idx, || row.into_owned()))
    }

    fn build_index(trainers: &[TrainerData]) -> std::sync::Arc<std::collections::HashMap<String, usize>> {
        let mut by_id = std::collections::HashMap::with_capacity(trainers.len());
        for (i, t) in trainers.iter().enumerate() {
            by_id.entry(t.id.clone()).or_insert(i);
        }
        std::sync::Arc::new(by_id)
    }

    pub fn shared() -> &'static TrainerDb {
        static SHARED: TrainerDb = TrainerDb { custom: None };
        &SHARED
    }

    pub fn load() -> Self {
        Self { custom: None }
    }

    pub fn len(&self) -> usize {
        self.custom
            .as_ref()
            .map_or(STATIC_TRAINERS_COUNT, |c| c.trainers.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn by_index(&self, idx: usize) -> Option<&TrainerData> {
        if let Some(c) = &self.custom {
            return c.trainers.get(idx);
        }
        Self::lazy_static_trainer(idx)
    }

    pub fn iter(&self) -> impl Iterator<Item = &TrainerData> {
        let n = self.len();
        (0..n).filter_map(move |i| self.by_index(i))
    }

    #[cfg(test)]
    fn trainers_mut(&mut self) -> &mut Vec<TrainerData> {
        let custom = self.custom.get_or_insert_with(|| {
            let trainers: Vec<TrainerData> =
                STATIC_TRAINERS.iter().copied().map(StaticTrainer::into_owned).collect();
            let by_id = Self::build_index(&trainers);
            CustomTrainerDb {
                trainers: std::sync::Arc::new(trainers),
                by_id,
            }
        });
        std::sync::Arc::make_mut(&mut custom.trainers)
    }

    /// Instance-local content overrides; no shared/static roster is mutated.
    pub fn with_overrides(records: impl IntoIterator<Item=TrainerData>) -> Self {
        let mut trainers: Vec<TrainerData> =
            STATIC_TRAINERS.iter().copied().map(StaticTrainer::into_owned).collect();
        for record in records {
            if let Some(slot) = trainers.iter_mut().find(|t| t.id == record.id) {
                *slot = record;
            } else {
                trainers.push(record);
            }
        }
        let by_id = Self::build_index(&trainers);
        Self {
            custom: Some(CustomTrainerDb {
                trainers: std::sync::Arc::new(trainers),
                by_id,
            }),
        }
    }

    pub fn get(&self, id: &str) -> Option<&TrainerData> {
        if let Some(c) = &self.custom {
            let &idx = c.by_id.get(id)?;
            let hit = c.trainers.get(idx)?;
            return (!hit.studio_retired).then_some(hit);
        }
        let pos = STATIC_TRAINERS_BY_ID
            .binary_search_by_key(&id, |&(k, _)| k)
            .ok()?;
        let idx = usize::from(STATIC_TRAINERS_BY_ID[pos].1);
        if STATIC_TRAINERS[idx].studio_retired {
            return None;
        }
        Self::lazy_static_trainer(idx)
    }

    pub fn native_id_of(&self, id: &str) -> Option<u16> {
        if let Some(c) = &self.custom {
            if let Some(&idx) = c.by_id.get(id) {
                if !c.trainers[idx].studio_retired {
                    return Some((idx + 1) as u16);
                }
            }
            return c
                .trainers
                .iter()
                .position(|t| !t.studio_retired && (t.id == id || t.name == id))
                .map(|i| (i + 1) as u16);
        }
        if let Ok(pos) = STATIC_TRAINERS_BY_ID.binary_search_by_key(&id, |&(k, _)| k) {
            let idx = usize::from(STATIC_TRAINERS_BY_ID[pos].1);
            if !STATIC_TRAINERS[idx].studio_retired {
                return Some((idx + 1) as u16);
            }
        }
        STATIC_TRAINERS
            .iter()
            .position(|t| !t.studio_retired && (t.id == id || t.name == id))
            .map(|i| (i + 1) as u16)
    }

    /// Lead mons for a trainer (the battle runs the party one at a time),
    /// seeded exactly like `CreateNPCTrainerParty` (battle_main.c:1539-1610):
    /// every IV is `partyData.iv * MAX_PER_STAT_IVS / 255` and the personality
    /// word is `0x88` (male trainer) / `0x78` (F_TRAINER_FEMALE) / `0x80`
    /// (double battle) plus `nameHash << 8`, where `nameHash` accumulates the
    /// trainer name's and the already-seeded species' charmap bytes.
    ///
    /// The moveset follows the same switch: the rows whose `.moves` is empty
    /// are `TrainerMonNoItemDefaultMoves` / `TrainerMonItemDefaultMoves` (the
    /// ROM's `case 0` / `F_TRAINER_PARTY_HELD_ITEM`, which call `CreateMon`
    /// alone), so their mons keep what `GiveBoxMonInitialMoveset`
    /// (src/pokemon.c:2265-2286) put in the slots — the level-up rows at or
    /// below the mon's level, in order, each skipped if already known and the
    /// first slot dropped once four are held (`GiveMoveToBoxMon`, :2213).
    /// `Growth::initial_moveset_at_level` is that walk. The rows that *do* list moves
    /// are the CUSTOM_MOVESET structs, whose `.moves` the ROM writes over the
    /// slots. Reading an empty `.moves` literally instead (as this used to)
    /// left 1341 of the table's 1754 party slots with no moves at all, so
    /// those trainers could only ever fall back to STRUGGLE
    /// (docs/regression-m1009 §5.1).
    pub fn build_party(&self, dex: &crate::pokedex::Pokedex, id: &str) -> Vec<Mon> {
        let growth = dex.growth();
        self.get(id)
            .map(|t| {
                let lean: u32 = if t.double_battle {
                    0x80
                } else if t.female {
                    0x78
                } else {
                    0x88
                };
                let trainer_hash: u32 = t
                    .name
                    .bytes()
                    .map(|b| ascii_code(b) as u32)
                    .fold(0u32, |a, b| a.wrapping_add(b));
                let mut name_hash: u32 = 0;
                t.party
                    .iter()
                    .map(|m| {
                        name_hash = name_hash.wrapping_add(trainer_hash);
                        for b in m.species.bytes() {
                            name_hash = name_hash.wrapping_add(ascii_code(b) as u32);
                        }
                        let iv = (m.iv as u32 * 31 / 255) as u8;
                        // `GiveBoxMonInitialMoveset` walks the learnset in
                        // order, skips a move the mon already knows and drops
                        // the first slot once four are held — the same rule
                        // `start_wild_battle` runs for wild mons.
                        let moves: Vec<&str> = if m.moves.is_empty() {
                            growth.initial_moveset_at_level(&m.species, m.level)
                        } else {
                            m.moves.iter().map(String::as_str).collect()
                        };
                        let mut mon = Mon::new_with_ivs(dex, &m.species, m.level, &moves, [iv; 6]);
                        mon.apply_personality(
                            lean.wrapping_add(name_hash.wrapping_shl(8)),
                            dex,
                        );
                        mon.held_item=m.held_item.clone().filter(|name|name!="NONE");
                        mon
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Whether the battle text prints the *save's* rival name in place of the
/// row's `.trainerName` — battle_message.c:2074 expands
/// `GetExpandedPlaceholder(PLACEHOLDER_ID_RIVAL)` for the two rival classes
/// and the champion, so the Oak's-lab greeting follows the name the player
/// typed (the table's own name still seeds the party's personality hash).
pub fn class_uses_rival_name(class: &str) -> bool {
    matches!(
        class,
        "TRAINER_CLASS_RIVAL_EARLY" | "TRAINER_CLASS_RIVAL_LATE" | "TRAINER_CLASS_CHAMPION"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pokedex::Pokedex;
    #[test]
    fn party_held_items_follow_roster_and_owned_rules() {
        let mut dex=crate::pokedex::Pokedex::load();
        dex.set_preview_held_items(r#"{"STUDIO_ROSTER_TEST_CHARM":{"display":"CHARM","consume":false,"rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":10}]}}"#).unwrap();
        let native=TrainerDb::load();let mut trainer=native.get("YOUNGSTER_BEN").unwrap().clone();
        trainer.party[0].held_item=Some("STUDIO_ROSTER_TEST_CHARM".into());
        let id=trainer.id.clone();let db=TrainerDb::with_overrides([trainer]);
        let party=db.build_party(&dex,&id);
        assert_eq!(party[0].held_item.as_deref(),Some("STUDIO_ROSTER_TEST_CHARM"));
        assert!(party[0].preview_held_items.contains_key("STUDIO_ROSTER_TEST_CHARM"));
        assert!(native.build_party(&dex,&id)[0].held_item.is_none());
        let omitted:TrainerMon=serde_json::from_str(r#"{"species":"PIDGEY","level":5}"#).unwrap();
        assert!(omitted.held_item.is_none());
        let null:TrainerMon=serde_json::from_str(r#"{"species":"PIDGEY","level":5,"held_item":null}"#).unwrap();
        assert!(null.held_item.is_none());
    }

    #[test]
    fn retired_trainer_keeps_slot_and_cannot_build_party() {
        let mut db = TrainerDb::load();
        let index = db.iter().position(|t| t.id == "LEADER_BROCK").unwrap();
        let next = db.by_index(index + 1).unwrap().clone();
        let count = db.len();
        let dex = Pokedex::load();
        let before = db.build_party(&dex, &next.id);
        assert!(!before.is_empty());
        // Exercise the JSON default/retirement flag as the Studio writer emits it.
        let mut row: serde_json::Value = serde_json::from_str::<serde_json::Value>(TRAINERS_JSON).unwrap()[index].clone();
        row["studio_retired"] = true.into();
        db.trainers_mut()[index] = serde_json::from_value(row).unwrap();
        assert_eq!(db.len(), count);
        assert_eq!(db.by_index(index).unwrap().id, "LEADER_BROCK");
        assert!(db.get("LEADER_BROCK").is_none());
        assert!(db.build_party(&dex, "LEADER_BROCK").is_empty());
        assert_eq!(db.by_index(index + 1).unwrap().id, next.id);
        let after = db.build_party(&dex, &next.id);
        assert_eq!(format!("{before:?}"), format!("{after:?}"));
    }
    #[test]
    fn roster_loads_with_brock() {
        let db = TrainerDb::load();
        assert!(db.len() > 700);
        let t = db.get("LEADER_BROCK").expect("Brock present");
        assert_eq!(t.name, "BROCK");
        assert_eq!(t.party.len(), 2);
        assert_eq!(t.party[0].species, "GEODUDE");
        assert_eq!(t.party[0].level, 12);
        assert_eq!(t.party[1].species, "ONIX");
        assert_eq!(t.party[1].level, 14);
        assert!(t.party[1].moves.contains(&"ROCK_TOMB".to_string()));
    }

    #[test]
    fn builds_party_mons() {
        let db = TrainerDb::load();
        let d = Pokedex::load();
        let party = db.build_party(&d, "LEADER_BROCK");
        assert_eq!(party.len(), 2);
        assert_eq!(party[0].species, "GEODUDE");
        assert_eq!(party[0].level, 12);
        assert_eq!(party[1].species, "ONIX");
        assert!(party[1].moves.iter().any(|(n, _)| n == "ROCK_TOMB"));
    }

    /// `CreateNPCTrainerParty`'s default-moveset rows (battle_main.c:1577-1610
    /// `case 0` / `F_TRAINER_PARTY_HELD_ITEM`) call `CreateMon` and leave the
    /// move slots alone, so those mons fight with `GiveBoxMonInitialMoveset`'s
    /// learnset (src/pokemon.c:2265-2286): the rows at or below the level, in
    /// order, skipping a move the mon already knows and dropping the first slot
    /// once four are held. Every `moves: []` row in the roster is one of those
    /// two structs, and they are 1341 of the table's 1754 party slots: before
    /// M1010 they knew *no* moves and the battle fell back to STRUGGLE
    /// (docs/regression-m1009 §5.1). M1011 replaced the raw learnset tail this
    /// test used to assert with the real skip-known rule
    /// (`Growth::initial_moveset_at_level`), because the tail invents duplicate
    /// slots the ROM never had — 83 of the 1341 rows (docs/regression-m1011
    /// §1, measured against the ROM's own parties).
    #[test]
    fn default_moveset_rows_take_give_box_mon_initial_moveset() {
        let db = TrainerDb::load();
        let d = Pokedex::load();
        let growth = crate::growth::Growth::load();
        // The Oak's-lab rival's SQUIRTLE L5 — the measurement m1009 took in the
        // first battle's turn (TAIL WHIP) and M1011 read straight out of the
        // ROM's gEnemyParty: two moves, PP 35/30 (TACKLE/TAIL_WHIP).
        let rival = db.build_party(&d, "RIVAL_OAKS_LAB_SQUIRTLE");
        let names: Vec<&str> = rival[0].moves.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["TACKLE", "TAIL_WHIP"]);
        assert_eq!(
            rival[0].moves.iter().map(|(_, pp)| *pp).collect::<Vec<u8>>(),
            [35, 30],
            "the ROM's own gBattleMoves PP"
        );
        // BUG CATCHER DOUG's party, also read out of the ROM (his Viridian
        // Forest battle): WEEDLE L7 knows POISON_STING/STRING_SHOT and the
        // KAKUNA L7 behind it knows a *single* HARDEN — its table lists HARDEN
        // at level 1 and again at 7, and the ROM skips the second.
        let doug = db.build_party(&d, "BUG_CATCHER_DOUG");
        let doug_moves: Vec<Vec<&str>> = doug
            .iter()
            .map(|m| m.moves.iter().map(|(n, _)| n.as_str()).collect())
            .collect();
        assert_eq!(
            doug_moves,
            [
                vec!["POISON_STING", "STRING_SHOT"],
                vec!["HARDEN"],
                vec!["POISON_STING", "STRING_SHOT"],
            ]
        );
        assert_eq!(doug[1].moves[0].1, 30, "HARDEN's PP, from the ROM");
        // A row that lists moves is a CUSTOM_MOVESET struct: its own four win
        // over the learnset (Brock's ONIX L14 would otherwise be
        // TACKLE/SCREECH/BIND/ROCK_THROW).
        let brock = db.build_party(&d, "LEADER_BROCK");
        let onix: Vec<&str> = brock[1].moves.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(onix, ["TACKLE", "BIND", "ROCK_TOMB"]);
        // The roster's own rows: every default-moveset slot resolves to a
        // non-empty set (1341 of 1754 party slots — the share m1009 counted),
        // and a spread of those slots, one by one through `build_party`, holds
        // exactly what the helper derives. The sample keeps the test cheap:
        // `Mon::new_with_ivs` parses the growth table per mon, so building all
        // 742 parties would cost ~17 s.
        let mut defaults = 0;
        let mut sampled = 0;
        let mut differs_from_raw_tail = 0;
        for (ti, t) in db.iter().enumerate() {
            for (mi, row) in t.party.iter().enumerate() {
                if !row.moves.is_empty() {
                    continue;
                }
                defaults += 1;
                let want = growth.initial_moveset_at_level(&row.species, row.level);
                assert!(!want.is_empty(), "{} {} L{}", t.id, row.species, row.level);
                let tail: Vec<&str> = growth
                    .moves_at_level(&row.species, row.level)
                    .iter()
                    .rev()
                    .take(4)
                    .rev()
                    .copied()
                    .collect();
                if want != tail {
                    differs_from_raw_tail += 1;
                }
                if (ti * 7 + mi) % 37 == 0 {
                    sampled += 1;
                    let party = db.build_party(&d, &t.id);
                    let mon = &party[mi];
                    let names: Vec<&str> = mon.moves.iter().map(|(n, _)| n.as_str()).collect();
                    assert_eq!(names, want, "{} {} L{}", t.id, row.species, row.level);
                }
            }
        }
        assert_eq!(defaults, 1341, "party slots with an empty .moves");
        assert_eq!(
            differs_from_raw_tail, 83,
            "the rows the raw learnset tail got wrong (docs/regression-m1011 §5)"
        );
        assert!(sampled > 40, "the sample covers the roster: {sampled}");
    }

    /// `CreateNPCTrainerParty` seeds the personality deterministically:
    /// 0x88 (male trainer) + (nameHash << 8), nameHash = the trainer name's
    /// plus the species name's charmap bytes. For the Oak's-lab rival that is
    /// 0x88 + ((TERRY 1016 + SQUIRTLE 1609) << 8) = 0xA4188, whose low byte
    /// 0x88 is above SQUIRTLE's 31 gender ratio — the healthbox prints ♂.
    #[test]
    fn npc_party_personality_follows_create_npc_trainer_party() {
        let db = TrainerDb::load();
        let d = Pokedex::load();
        let party = db.build_party(&d, "RIVAL_OAKS_LAB_SQUIRTLE");
        assert_eq!(party.len(), 1);
        assert_eq!(party[0].personality, 0xA4188);
        assert_eq!(party[0].gender(), crate::pokedex::Gender::Male);
        // The IV field is scaled (partyData.iv * MAX_PER_STAT_IVS / 255):
        // this row's .iv is 0, Brock's have 0 too, the RS-leftover dummies 100.
        assert_eq!(party[0].ivs, [0; 6]);
        let dummies = db.build_party(&d, "DUMMY_1");
        if let Some(m) = dummies.first() {
            assert_eq!(m.ivs[0], 12); // 100 * 31 / 255
        }
    }

    /// trainers.h sets `.aiFlags` on every row — 657 plain CHECK_BAD_MOVE (1),
    /// 85 CHECK_BAD_MOVE | CHECK_VIABILITY | TRY_TO_FAINT (7). Rows that lost
    /// the key would default to 0, which switches the AI off entirely; the
    /// distribution is the cheap guard that catches it (scripts/
    /// verify_trainers_data.py does the field-by-field check).
    #[test]
    fn ai_flags_match_decomp() {
        let db = TrainerDb::load();
        let plain = db.iter().filter(|t| t.ai_flags == 1).count();
        let strong = db.iter().filter(|t| t.ai_flags == 7).count();
        assert_eq!(plain, 657, "plain CHECK_BAD_MOVE rows in trainers.h");
        assert_eq!(strong, 85, "three-flag rows in trainers.h");
        assert_eq!(
            plain + strong,
            db.len(),
            "every roster row carries an explicit ai_flags"
        );
        for (id, flags) in [
            ("LEADER_BROCK", 7),
            ("LEADER_MISTY", 7),
            ("ELITE_FOUR_LORELEI", 7),
            ("RIVAL_OAKS_LAB_CHARMANDER", 7),
            ("YOUNGSTER_BEN", 1),
            ("RS_COOLTRAINER_M", 7),
        ] {
            let t = db.get(id).unwrap_or_else(|| panic!("{id} present"));
            assert_eq!(t.ai_flags, flags, "{id} ai_flags");
        }
    }

    /// Every roster row carries a party, placeholders included: the RS
    /// leftovers reuse trainer_parties.h's DUMMY_TRAINER_* macros (EKANS Lv5
    /// / EKANS iv 100 / STARMIE Lv38), which an earlier extractor could not
    /// expand — those 108 rows shipped as `party: []`.
    #[test]
    fn leftover_placeholder_parties_are_filled() {
        let db = TrainerDb::load();
        let empty: Vec<&str> = db
            .iter()
            .filter(|t| t.party.is_empty())
            .map(|t| t.id.as_str())
            .collect();
        assert!(empty.is_empty(), "rows without a party: {empty:?}");
        let ekans = db
            .iter()
            .filter(|t| t.party.iter().all(|m| m.species == "EKANS"))
            .count();
        let starmie = db
            .iter()
            .filter(|t| t.party.iter().all(|m| m.species == "STARMIE"))
            .count();
        assert_eq!(ekans, 102, "DUMMY_TRAINER_MON / _MON_IV rows");
        assert_eq!(starmie, 6, "DUMMY_TRAINER_STARMIE rows");
        let aqua = db.get("AQUA_LEADER").expect("RS leftover row");
        assert_eq!(aqua.party.len(), 1);
        assert_eq!(aqua.party[0].species, "EKANS");
        assert_eq!(aqua.party[0].level, 5);
    }

    /// .doubleBattle (battle_main.c:1556): exactly the 33 decomp rows —
    /// the FRLG couples/twins and the RSE leftovers — carry the flag.
    #[test]
    fn double_battle_flags_match_decomp() {
        let db = TrainerDb::load();
        let flagged: Vec<&str> = db
            .iter()
            .filter(|t| t.double_battle)
            .map(|t| t.id.as_str())
            .collect();
        assert_eq!(flagged.len(), 33, "33 doubleBattle rows in trainers.h");
        for expected in [
            "TWINS_ELI_ANNE",
            "SIS_AND_BRO_LIA_LUC",
            "YOUNG_COUPLE_GIA_JES",
            "COOL_COUPLE_LEX_NYA",
            "CRUSH_KIN_RON_MYA",
            "OLD_COUPLE",
            "LEADER_TATE_LIZA",
        ] {
            assert!(flagged.contains(&expected), "{expected} must be double");
        }
        assert!(!db.get("LEADER_BROCK").unwrap().double_battle);
        // Singles unchanged: every other row defaults false (serde too).
        let raw: serde_json::Value =
            serde_json::from_str(crate::trainers::TRAINERS_JSON).unwrap();
        let no_flag = raw
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t.get("double_battle").is_none())
            .count();
        assert_eq!(no_flag, 0, "every row carries an explicit flag");
    }
    /// `gTrainerClassNames` (src/data/text/trainer_class_names.h) reaches the
    /// roster as `class_display`; the battle text prints it before the name, so
    /// the rows whose constant differs from the ROM's string matter most
    /// (both rival classes are plain "RIVAL", the SWIMMERs carry the ♀/♂
    /// glyph, the `{PKMN}` rows a ligature token).
    #[test]
    fn class_display_matches_decomp() {
        let db = TrainerDb::load();
        let show = |id: &str| db.get(id).unwrap().class_display.clone();
        assert_eq!(show("RIVAL_OAKS_LAB_SQUIRTLE"), "RIVAL");
        assert_eq!(show("RIVAL_SS_ANNE_SQUIRTLE"), "RIVAL");
        assert_eq!(show("CHAMPION_FIRST_SQUIRTLE"), "CHAMPION");
        assert_eq!(show("LEADER_BROCK"), "LEADER");
        assert_eq!(show("SWIMMER_MALE_LUIS"), "SWIMMER♂");
        assert_eq!(show("SWIMMER_FEMALE_TIFFANY"), "SWIMMER♀");
        assert_eq!(show("WALLY"), "{PKMN} TRAINER");
        assert_eq!(show("BUG_CATCHER_RICK"), "BUG CATCHER");
        assert_eq!(show("POKEMANIAC_MARK"), "POKéMANIAC");
        assert!(
            db.iter().all(|t| !t.class_display.is_empty()),
            "every row resolves its class string"
        );
        // Only the three rival-flagged classes take the save's rival name.
        assert!(class_uses_rival_name("TRAINER_CLASS_RIVAL_EARLY"));
        assert!(class_uses_rival_name("TRAINER_CLASS_RIVAL_LATE"));
        assert!(class_uses_rival_name("TRAINER_CLASS_CHAMPION"));
        assert!(!class_uses_rival_name("TRAINER_CLASS_LEADER"));
        assert!(!class_uses_rival_name("TRAINER_CLASS_YOUNGSTER"));
    }
}

#[cfg(test)] mod studio_held_items {
 use super::*;
 #[test]fn legacy_members_default_empty_and_factory_equips_and_clears_held_item(){
  let legacy:TrainerMon=serde_json::from_str(r#"{"species":"RATTATA","level":5,"iv":0,"moves":[]}"#).unwrap();assert!(legacy.held_item.is_none());
  let d=crate::Pokedex::load();let mut trainer=TrainerDb::load().get("MAGMA_GRUNT_M").unwrap().clone();trainer.id="HELD_ITEM_TEST".into();trainer.party[0].held_item=Some("FOCUS_BAND".into());let mut db=TrainerDb::with_overrides([trainer]);let idx=db.custom.as_ref().unwrap().by_id["HELD_ITEM_TEST"];let p=db.build_party(&d,"HELD_ITEM_TEST");assert_eq!(p[0].held_item.as_deref(),Some("FOCUS_BAND"));let identity=(p[0].species.clone(),p[0].level,p[0].moves.clone());
  for empty in [None,Some("NONE".into())]{db.trainers_mut()[idx].party[0].held_item=empty;let p=db.build_party(&d,"HELD_ITEM_TEST");assert!(p[0].held_item.is_none());assert_eq!((p[0].species.clone(),p[0].level,p[0].moves.clone()),identity);}
 }
}
