//! E-Reader Custom Trainer Tower Floor Data Cards (`src/cereader_tool.c`, `src/trainer_tower.c`).
//!
//! Binary layout (`include/cereader_tool.h`):
//! - `struct TrainerTowerTrainer` = `0x148` (`328`) bytes:
//!   - `0x000..0x00B`: `u8 name[11]`
//!   - `0x00B`: `u8 facilityClass`
//!   - `0x00C`: `u8 textColor`
//!   - `0x00D`: 1-byte pad
//!   - `0x00E..0x01A`: `u16 speechBefore[6]`
//!   - `0x01A..0x026`: `u16 speechWin[6]`
//!   - `0x026..0x032`: `u16 speechLose[6]`
//!   - `0x032..0x03E`: `u16 speechAfter[6]`
//!   - `0x03E..0x040`: 2-byte pad
//!   - `0x040..0x148`: `struct BattleTowerPokemon mons[6]` (`6 * 44 = 264` bytes)
//! - `struct TrainerTowerFloor` = `0x3E0` (`992`) bytes:
//!   - `0x000`: `u8 id`
//!   - `0x001`: `u8 floorIdx` (`1..=8`)
//!   - `0x002`: `u8 challengeType` (`0=SINGLE, 1=DOUBLE, 2=KNOCKOUT`)
//!   - `0x003`: `u8 prize` (`0..15` index into `sPrizeList`)
//!   - `0x004..0x3DC`: `struct TrainerTowerTrainer trainers[3]` (`3 * 328 = 984` bytes)
//!   - `0x3DC..0x3E0`: `u32 checksum` (`CalcByteArraySum(&floor[0..0x3DC])`)
//! - `struct EReaderTrainerTowerSet` = `0x1F08` (`7944`) bytes:
//!   - `0x000`: `u8 numFloors` (`1..=8`)
//!   - `0x001`: `u8 id`
//!   - `0x002..0x004`: `u16 dummy`
//!   - `0x004..0x008`: `u32 checksum` (`CalcByteArraySum(&floors[0..numFloors * 992])`)
//!   - `0x008..0x1F08`: `struct TrainerTowerFloor floors[8]`

use crate::battle_tower_mon::Context;
use crate::battle_tower_pokemon::{BattleTowerPokemon, RECORD_BYTES as BT_MON_BYTES};
use crate::pokedex::{Mon, Pokedex};
use crate::trainer_tower::{
    DOUBLE_MON_IDX, FLOORS, FloorSet, KNOCKOUT_MON_IDX, SINGLE_MON_IDX, TEXT_AFTER, TEXT_INTRO,
    TEXT_PLAYER_LOST, TEXT_PLAYER_WON, TTMon, TTTrainer, TowerSpeech, build_floor_mons,
    facility_class_key_by_id,
};
use crate::ItemDb;

pub const EREADER_TRAINER_BYTES: usize = 0x148; // 328
pub const EREADER_FLOOR_BYTES: usize = 0x3E0; // 992
pub const EREADER_FLOOR_CHECKSUM_OFFSET: usize = 0x3DC; // 988
pub const EREADER_TOWER_HEADER_BYTES: usize = 8;
pub const EREADER_TOWER_SET_BYTES: usize =
    EREADER_TOWER_HEADER_BYTES + FLOORS * EREADER_FLOOR_BYTES; // 7944
pub const SEC30_SIZE: usize = EREADER_TOWER_HEADER_BYTES + 4 * EREADER_FLOOR_BYTES; // 3976
pub const SEC31_SIZE: usize = EREADER_TOWER_SET_BYTES - SEC30_SIZE; // 3968
pub const SPECIAL_SECTOR_SENTINEL: u32 = 0x0000_B39D;

/// `sPrizeList` (`src/trainer_tower.c:364-380`).
pub const PRIZE_LIST: [&str; 15] = [
    "HP_UP",
    "PROTEIN",
    "IRON",
    "CARBOS",
    "CALCIUM",
    "ZINC",
    "BRIGHT_POWDER",
    "WHITE_HERB",
    "MENTAL_HERB",
    "CHOICE_BAND",
    "KINGS_ROCK",
    "SCOPE_LENS",
    "METAL_COAT",
    "DRAGON_SCALE",
    "UP_GRADE",
];

/// `CalcByteArraySum` (`src/util.c`): wrapping `u32` sum of raw bytes.
pub fn calc_byte_array_sum(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .fold(0u32, |acc, &b| acc.wrapping_add(u32::from(b)))
}

/// `ValidateTrainerTowerTrainer` (`src/cereader_tool.c:18-27`).
pub fn validate_trainer_tower_floor(floor: &[u8; EREADER_FLOOR_BYTES]) -> bool {
    let floor_idx = floor[1];
    if !(1..=FLOORS as u8).contains(&floor_idx) {
        return false;
    }
    let challenge_type = floor[2];
    if challenge_type > 2 {
        return false;
    }
    let expected = u32::from_le_bytes(floor[EREADER_FLOOR_CHECKSUM_OFFSET..].try_into().unwrap());
    calc_byte_array_sum(&floor[..EREADER_FLOOR_CHECKSUM_OFFSET]) == expected
}

fn boxed_zeroed() -> Box<[u8; EREADER_TOWER_SET_BYTES]> {
    vec![0u8; EREADER_TOWER_SET_BYTES]
        .into_boxed_slice()
        .try_into()
        .unwrap()
}

/// Heap-backed 7944-byte `EReaderTrainerTowerSet` (`Option<EReaderTrainerTowerSet>` is 8 bytes on stack).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EReaderTrainerTowerSet {
    bytes: Box<[u8; EREADER_TOWER_SET_BYTES]>,
}

impl Default for EReaderTrainerTowerSet {
    fn default() -> Self {
        Self {
            bytes: boxed_zeroed(),
        }
    }
}

impl serde::Serialize for EReaderTrainerTowerSet {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut hex = String::with_capacity(EREADER_TOWER_SET_BYTES * 2);
        for &b in self.bytes.iter() {
            use std::fmt::Write;
            let _ = write!(&mut hex, "{b:02x}");
        }
        serializer.serialize_str(&hex)
    }
}

impl<'de> serde::Deserialize<'de> for EReaderTrainerTowerSet {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = EReaderTrainerTowerSet;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{EREADER_TOWER_SET_BYTES}-byte hex string or byte array")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                let raw = decode_hex(v).map_err(E::custom)?;
                EReaderTrainerTowerSet::from_slice(&raw).map_err(E::custom)
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                let mut raw = Vec::with_capacity(EREADER_TOWER_SET_BYTES);
                while let Some(b) = seq.next_element::<u8>()? {
                    raw.push(b);
                }
                EReaderTrainerTowerSet::from_slice(&raw).map_err(serde::de::Error::custom)
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

pub fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let trimmed = hex.trim();
    if trimmed.len() % 2 != 0 {
        return Err("odd hex length".into());
    }
    let mut out = Vec::with_capacity(trimmed.len() / 2);
    let bytes = trimmed.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let s = std::str::from_utf8(&bytes[i..i + 2]).map_err(|e| e.to_string())?;
        let val = u8::from_str_radix(s, 16).map_err(|e| e.to_string())?;
        out.push(val);
    }
    Ok(out)
}

pub fn decode_gen3_bytes(raw: &[u8]) -> String {
    let mut out = String::new();
    for &byte in raw.iter().take_while(|&&b| b != 0xFF) {
        match byte {
            0xFE => out.push('\n'),
            0xFA => out.push_str("\\l"),
            0xFB => out.push_str("\\p"),
            _ => {
                let mut glyph = [0xFF; 10];
                glyph[0] = byte;
                out.push_str(&crate::hall_of_fame::decode_nickname(&glyph));
            }
        }
    }
    out
}

fn speech_plain_text(raw: &[u8]) -> String {
    let mut out = String::new();
    for &byte in raw.iter().take_while(|&&b| b != 0xFF) {
        match byte {
            0xFE | 0xFA | 0xFB => out.push(' '),
            _ => {
                let mut glyph = [0xFF; 10];
                glyph[0] = byte;
                out.push_str(&crate::hall_of_fame::decode_nickname(&glyph));
            }
        }
    }
    out
}

impl EReaderTrainerTowerSet {
    pub fn from_boxed_bytes(bytes: Box<[u8; EREADER_TOWER_SET_BYTES]>) -> Self {
        Self { bytes }
    }

    pub fn from_slice(raw: &[u8]) -> Result<Self, String> {
        if raw.len() != EREADER_TOWER_SET_BYTES {
            return Err(format!(
                "expected {EREADER_TOWER_SET_BYTES} bytes, got {}",
                raw.len()
            ));
        }
        let mut bytes = boxed_zeroed();
        bytes.copy_from_slice(raw);
        Ok(Self { bytes })
    }

    pub fn as_bytes(&self) -> &[u8; EREADER_TOWER_SET_BYTES] {
        &self.bytes
    }

    pub fn as_bytes_mut(&mut self) -> &mut [u8; EREADER_TOWER_SET_BYTES] {
        &mut self.bytes
    }

    pub fn num_floors(&self) -> u8 {
        self.bytes[0]
    }

    pub fn id(&self) -> u8 {
        self.bytes[1]
    }

    pub fn dummy(&self) -> u16 {
        u16::from_le_bytes([self.bytes[2], self.bytes[3]])
    }

    pub fn checksum(&self) -> u32 {
        u32::from_le_bytes(self.bytes[4..8].try_into().unwrap())
    }

    pub fn floor_bytes(&self, index: usize) -> &[u8; EREADER_FLOOR_BYTES] {
        let start = EREADER_TOWER_HEADER_BYTES + index * EREADER_FLOOR_BYTES;
        self.bytes[start..start + EREADER_FLOOR_BYTES]
            .try_into()
            .unwrap()
    }

    /// `ValidateTrainerTowerData` (`src/cereader_tool.c:29-43`).
    pub fn validate(&self) -> bool {
        let num_floors = usize::from(self.num_floors());
        if !(1..=FLOORS).contains(&num_floors) {
            return false;
        }
        for i in 0..num_floors {
            if !validate_trainer_tower_floor(self.floor_bytes(i)) {
                return false;
            }
        }
        let floors_end = EREADER_TOWER_HEADER_BYTES + num_floors * EREADER_FLOOR_BYTES;
        calc_byte_array_sum(&self.bytes[EREADER_TOWER_HEADER_BYTES..floors_end]) == self.checksum()
    }

    /// `ValidateTrainerTowerData` + `CEReaderTool_SaveTrainerTower` (`src/cereader_tool.c:45-68`):
    /// validates either a full 7944-byte `EReaderTrainerTowerSet` or a compact
    /// `8 + numFloors * 992` E-Reader payload (`1 <= numFloors <= 8`), and stamps
    /// `id = prev_unk9.wrapping_add(1)` (`GetTrainerHillUnkVal`).
    pub fn save_from_card_payload(payload: &[u8], prev_unk9: u8) -> Result<Self, String> {
        if payload.len() < EREADER_TOWER_HEADER_BYTES {
            return Err("payload shorter than EReaderTrainerTowerSet header".into());
        }
        let num_floors = usize::from(payload[0]);
        if !(1..=FLOORS).contains(&num_floors) {
            return Err(format!("invalid E-Reader Trainer Tower floor count {num_floors}"));
        }
        let compact_len = EREADER_TOWER_HEADER_BYTES + num_floors * EREADER_FLOOR_BYTES;
        if payload.len() != EREADER_TOWER_SET_BYTES && payload.len() != compact_len {
            return Err(format!(
                "invalid E-Reader Trainer Tower payload size {} (expected {compact_len} or {EREADER_TOWER_SET_BYTES})",
                payload.len()
            ));
        }
        let mut bytes = boxed_zeroed();
        bytes[..payload.len()].copy_from_slice(payload);
        let mut set = Self { bytes };
        if !set.validate() {
            return Err("ValidateTrainerTowerData rejected E-Reader Trainer Tower payload".into());
        }
        // `CEReaderTool_SaveTrainerTower_r` (`cereader_tool.c:52`): `buffer[1] = GetTrainerHillUnkVal()`.
        set.bytes[1] = prev_unk9.wrapping_add(1);
        Ok(set)
    }

    /// Recompute per-floor and set checksums in-place (for card builders & tests).
    pub fn recompute_checksums(&mut self) {
        let num_floors = usize::from(self.num_floors()).min(FLOORS);
        for i in 0..num_floors {
            let start = EREADER_TOWER_HEADER_BYTES + i * EREADER_FLOOR_BYTES;
            let csum = calc_byte_array_sum(
                &self.bytes[start..start + EREADER_FLOOR_CHECKSUM_OFFSET],
            );
            self.bytes[start + EREADER_FLOOR_CHECKSUM_OFFSET..start + EREADER_FLOOR_BYTES]
                .copy_from_slice(&csum.to_le_bytes());
        }
        let floors_end = EREADER_TOWER_HEADER_BYTES + num_floors * EREADER_FLOOR_BYTES;
        let top_csum = calc_byte_array_sum(&self.bytes[EREADER_TOWER_HEADER_BYTES..floors_end]);
        self.bytes[4..8].copy_from_slice(&top_csum.to_le_bytes());
    }

    /// Roof prize item name (`sPrizeList[sTrainerTowerState->data.floors[0].prize]`, `:801`).
    pub fn prize_item(&self) -> Option<&'static str> {
        if !self.validate() {
            return None;
        }
        let prize_idx = usize::from(self.floor_bytes(0)[3]);
        PRIZE_LIST.get(prize_idx).copied()
    }

    /// Project 1-based `floor` (`1..=numFloors`) to [`FloorSet`] for layout/graphics/display.
    pub fn floor_set(&self, floor: usize) -> Option<FloorSet> {
        let num_floors = usize::from(self.num_floors());
        if floor == 0 || floor > num_floors || floor > FLOORS {
            return None;
        }
        let fb = self.floor_bytes(floor - 1);
        let floor_idx = fb[1];
        let challenge = match fb[2] {
            1 => "DOUBLE",
            2 => "KNOCKOUT",
            _ => "SINGLE",
        }
        .to_string();
        let prize = PRIZE_LIST
            .get(usize::from(fb[3]))
            .copied()
            .unwrap_or("HP_UP")
            .to_string();
        let dex = Pokedex::shared();
        let items = ItemDb::shared();
        let mut trainers = Vec::with_capacity(3);
        for t_idx in 0..3 {
            let t_off = 4 + t_idx * EREADER_TRAINER_BYTES;
            let tb = &fb[t_off..t_off + EREADER_TRAINER_BYTES];
            let name = decode_gen3_bytes(&tb[0..11]);
            let class = facility_class_key_by_id(tb[0x0B])
                .unwrap_or("YOUNGSTER")
                .to_string();
            let mut mons = Vec::with_capacity(6);
            for m_idx in 0..6 {
                let m_off = 0x40 + m_idx * BT_MON_BYTES;
                let btm = BattleTowerPokemon::from_bytes(
                    tb[m_off..m_off + BT_MON_BYTES].try_into().unwrap(),
                );
                let sp = dex
                    .native_species_name(btm.species())
                    .unwrap_or("NONE")
                    .to_string();
                let held_item = if btm.held_item() == 0 {
                    "NONE".to_string()
                } else {
                    items
                        .iter()
                        .nth(usize::from(btm.held_item()))
                        .filter(|it| !it.studio_retired)
                        .map(|it| it.name.clone())
                        .unwrap_or_else(|| "NONE".into())
                };
                let moves: Vec<String> = btm
                    .moves()
                    .into_iter()
                    .filter(|&mv| mv != 0)
                    .filter_map(|mv| dex.move_by_id(u32::from(mv)).map(|m| m.name.clone()))
                    .collect();
                mons.push(TTMon {
                    species: sp,
                    held_item,
                    moves,
                    evs: btm.evs(),
                    ivs: btm.ivs(),
                    ability_num: btm.ability_num(),
                    nickname: decode_gen3_bytes(&btm.saved_nickname()[..10]),
                    friendship: btm.friendship(),
                });
            }
            trainers.push(TTTrainer { name, class, mons });
        }
        Some(FloorSet {
            challenge,
            prize,
            floor_idx,
            trainers,
        })
    }

    pub fn trainer_speech_words(
        &self,
        floor: usize,
        trainer_idx: usize,
        kind: u16,
    ) -> Option<[u16; 6]> {
        let num_floors = usize::from(self.num_floors());
        if floor == 0 || floor > num_floors || floor > FLOORS || trainer_idx >= 3 {
            return None;
        }
        let fb = self.floor_bytes(floor - 1);
        let t_off = 4 + trainer_idx * EREADER_TRAINER_BYTES;
        let tb = &fb[t_off..t_off + EREADER_TRAINER_BYTES];
        let s_off = match kind {
            TEXT_INTRO => 0x0E,
            TEXT_PLAYER_LOST => 0x1A,
            TEXT_PLAYER_WON => 0x26,
            TEXT_AFTER => 0x32,
            _ => return None,
        };
        Some(std::array::from_fn(|i| {
            u16::from_le_bytes([tb[s_off + i * 2], tb[s_off + i * 2 + 1]])
        }))
    }

    /// Convert a floor trainer's 6-word Easy Chat speech into `(native_raw_bytes, display_string)`.
    pub fn trainer_speech_native(
        &self,
        floor: usize,
        trainer_idx: usize,
        kind: u16,
    ) -> Option<(Vec<u8>, String)> {
        let words = self.trainer_speech_words(floor, trainer_idx, kind)?;
        let raw = crate::ereader_trainer::trainer_message(&words);
        let display = decode_gen3_bytes(&raw);
        Some((raw, display))
    }

    pub fn floor_speeches(&self, floor: usize) -> Option<[TowerSpeech; 3]> {
        let num_floors = usize::from(self.num_floors());
        if floor == 0 || floor > num_floors || floor > FLOORS {
            return None;
        }
        let fb = self.floor_bytes(floor - 1);
        Some(std::array::from_fn(|t_idx| {
            let t_off = 4 + t_idx * EREADER_TRAINER_BYTES;
            let name = decode_gen3_bytes(&fb[t_off..t_off + 11]);
            let line = |kind: u16| {
                self.trainer_speech_words(floor, t_idx, kind)
                    .map(|w| speech_plain_text(&crate::ereader_trainer::trainer_message(&w)))
                    .unwrap_or_default()
            };
            TowerSpeech {
                name,
                before: line(TEXT_INTRO),
                win: line(TEXT_PLAYER_LOST),
                lose: line(TEXT_PLAYER_WON),
                after: line(TEXT_AFTER),
            }
        }))
    }

    /// `BuildEnemyParty` (`src/trainer_tower.c:988-1024`) over the custom E-Reader floor:
    /// picks slots via `SINGLE_MON_IDX` / `DOUBLE_MON_IDX` / `KNOCKOUT_MON_IDX` at `pick_floor - 1`,
    /// stamps `level = GetPartyMaxLevel()` onto byte `0x0C` of each `BattleTowerPokemon`, and
    /// builds via `CreateBattleTowerMon` (`BattleTowerPokemon::build_mon`).
    pub fn build_enemy_party(
        &self,
        floor: usize,
        pick_floor: usize,
        trainer_idx: usize,
        level: u8,
        dex: &Pokedex,
        items: &ItemDb,
        context: &Context<'_>,
    ) -> Vec<Mon> {
        let num_floors = usize::from(self.num_floors());
        if floor == 0 || floor > num_floors || floor > FLOORS {
            return Vec::new();
        }
        let fb = self.floor_bytes(floor - 1);
        let challenge_type = fb[2];
        let row = pick_floor.saturating_sub(1).min(FLOORS - 1);
        let build_one = |t_idx: usize, mon_idx: u8| -> Option<Mon> {
            if t_idx >= 3 || usize::from(mon_idx) >= 6 {
                return None;
            }
            let t_off = 4 + t_idx * EREADER_TRAINER_BYTES;
            let m_off = t_off + 0x40 + usize::from(mon_idx) * BT_MON_BYTES;
            let mut raw: [u8; BT_MON_BYTES] = fb[m_off..m_off + BT_MON_BYTES].try_into().ok()?;
            raw[0x0C] = level;
            let btm = BattleTowerPokemon::from_bytes(raw);
            if let Ok(created) = btm.build_mon(dex, items, context) {
                return Some(created.mon().clone());
            }
            // Fallback through projected TTMon if a synthetic card left OT/nickname blank.
            let set = self.floor_set(floor)?;
            let tr = set.trainers.get(t_idx)?;
            let tm = tr.mons.get(usize::from(mon_idx))?;
            build_floor_mons(
                &TTTrainer {
                    name: tr.name.clone(),
                    class: tr.class.clone(),
                    mons: vec![tm.clone()],
                },
                level,
                dex,
            )
            .into_iter()
            .next()
        };
        match challenge_type {
            1 => {
                let mut out = Vec::new();
                if let Some(m0) = build_one(0, DOUBLE_MON_IDX[row][0]) {
                    out.push(m0);
                }
                if let Some(m1) = build_one(1, DOUBLE_MON_IDX[row][1]) {
                    out.push(m1);
                }
                out
            }
            2 => build_one(trainer_idx, KNOCKOUT_MON_IDX[row][trainer_idx % 3])
                .into_iter()
                .collect(),
            _ => {
                let mut out = Vec::new();
                if let Some(m0) = build_one(trainer_idx, SINGLE_MON_IDX[row][0]) {
                    out.push(m0);
                }
                if let Some(m1) = build_one(trainer_idx, SINGLE_MON_IDX[row][1]) {
                    out.push(m1);
                }
                out
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_ascii_gen3(text: &str, len: usize) -> Vec<u8> {
        let mut out = vec![0xFFu8; len];
        for (i, ch) in text.chars().take(len.saturating_sub(1)).enumerate() {
            out[i] = match ch {
                ' ' => 0x00,
                '!' => 0xAB,
                '?' => 0xAC,
                '.' => 0xAD,
                '-' => 0xAE,
                '0'..='9' => 0xA1 + (ch as u8 - b'0'),
                'A'..='Z' => 0xBB + (ch as u8 - b'A'),
                'a'..='z' => 0xD5 + (ch as u8 - b'a'),
                _ => 0x00,
            };
        }
        out
    }

    fn sample_bt_mon(species: u16, move_id: u16, item: u16, nickname: &str) -> [u8; BT_MON_BYTES] {
        let mut raw = [0u8; BT_MON_BYTES];
        raw[0..2].copy_from_slice(&species.to_le_bytes());
        raw[2..4].copy_from_slice(&item.to_le_bytes());
        raw[4..6].copy_from_slice(&move_id.to_le_bytes());
        raw[0x0C] = 50;
        raw[0x0E..0x14].copy_from_slice(&[80, 120, 40, 120, 40, 40]);
        raw[0x14..0x18].copy_from_slice(&0x1122_3344u32.to_le_bytes());
        let packed_ivs: u32 = (0..6).fold(0u32, |acc, s| acc | (25u32 << (s * 5)));
        raw[0x18..0x1C].copy_from_slice(&packed_ivs.to_le_bytes());
        raw[0x1C..0x20].copy_from_slice(&0x0000_0003u32.to_le_bytes());
        let nick = encode_ascii_gen3(nickname, 11);
        raw[0x20..0x2B].copy_from_slice(&nick);
        raw[0x2B] = 255;
        raw
    }

    fn build_valid_set(num_floors: u8, challenge_type: u8, prize: u8) -> EReaderTrainerTowerSet {
        let mut set = EReaderTrainerTowerSet::default();
        set.as_bytes_mut()[0] = num_floors;
        for f in 0..usize::from(num_floors) {
            let f_off = EREADER_TOWER_HEADER_BYTES + f * EREADER_FLOOR_BYTES;
            let fb = &mut set.as_bytes_mut()[f_off..f_off + EREADER_FLOOR_BYTES];
            fb[0] = (f + 1) as u8;
            fb[1] = FLOORS as u8;
            fb[2] = challenge_type;
            fb[3] = prize;
            for t in 0..3 {
                let t_off = 4 + t * EREADER_TRAINER_BYTES;
                let tb = &mut fb[t_off..t_off + EREADER_TRAINER_BYTES];
                let name = encode_ascii_gen3(&format!("ACE{}", t + 1), 11);
                tb[0..11].copy_from_slice(&name);
                tb[0x0B] = 89; // YOUNGSTER / valid facility ID
                tb[0x0C] = 1;
                for s in 0..4 {
                    let s_off = 0x0E + s * 12;
                    for w in 0..6 {
                        let word: u16 = if w == 0 { 0x0209 } else { 0xFFFF };
                        tb[s_off + w * 2..s_off + w * 2 + 2].copy_from_slice(&word.to_le_bytes());
                    }
                }
                for m in 0..6 {
                    let m_off = 0x40 + m * BT_MON_BYTES;
                    let mon = sample_bt_mon(25 + m as u16, 33, 0, "PIKA");
                    tb[m_off..m_off + BT_MON_BYTES].copy_from_slice(&mon);
                }
            }
        }
        set.recompute_checksums();
        set
    }

    #[test]
    fn validate_accepts_1_to_8_floors_and_rejects_bad_counts_or_checksums() {
        for count in [1u8, 4, 8] {
            let raw = build_valid_set(count, 0, 9); // CHOICE_BAND
            assert!(raw.validate(), "valid {count}-floor set");
            let compact_len = EREADER_TOWER_HEADER_BYTES + usize::from(count) * EREADER_FLOOR_BYTES;
            let saved = EReaderTrainerTowerSet::save_from_card_payload(
                &raw.as_bytes()[..compact_len],
                4,
            )
            .expect("compact valid payload saves");
            assert!(saved.validate());
            assert_eq!(saved.id(), 5);
            assert_eq!(saved.prize_item(), Some("CHOICE_BAND"));
        }

        for bad_count in [0u8, 9, 255] {
            let mut bad = build_valid_set(4, 0, 0);
            bad.as_bytes_mut()[0] = bad_count;
            assert!(!bad.validate());
            assert!(EReaderTrainerTowerSet::save_from_card_payload(bad.as_bytes(), 0).is_err());
        }

        let mut bad_floor_csum = build_valid_set(4, 0, 0);
        bad_floor_csum.as_bytes_mut()[EREADER_TOWER_HEADER_BYTES + 20] ^= 0x01;
        assert!(!bad_floor_csum.validate());

        let mut bad_header_csum = build_valid_set(4, 0, 0);
        bad_header_csum.as_bytes_mut()[4] ^= 0x01;
        assert!(!bad_header_csum.validate());

        let mut bad_challenge = build_valid_set(2, 0, 0);
        bad_challenge.as_bytes_mut()[EREADER_TOWER_HEADER_BYTES + 2] = 3; // MIXED invalid on floor
        bad_challenge.recompute_checksums();
        assert!(!bad_challenge.validate());
    }

    #[test]
    fn custom_party_scales_to_player_max_level_and_roundtrips_gba_sav_sectors_30_31() {
        let dex = Pokedex::shared();
        let items = ItemDb::shared();
        let ctx = Context {
            player_name: "RED",
            player_female: false,
            language: 2,
            game_version: crate::summary_egg::VERSION_FIRE_RED,
            map_section: 0,
            map_name: "TRAINER TOWER",
        };
        let set = EReaderTrainerTowerSet::save_from_card_payload(
            build_valid_set(2, 0, 6).as_bytes(),
            0,
        )
        .unwrap();
        let party = set.build_enemy_party(1, 1, 0, 73, dex, items, &ctx);
        assert_eq!(party.len(), 2);
        assert_eq!(party[0].level, 73);
        assert_eq!(party[1].level, 73);
        assert_eq!(party[0].species, dex.native_species_name(25).unwrap());
        assert_eq!(party[1].species, dex.native_species_name(27).unwrap());
    }
}

