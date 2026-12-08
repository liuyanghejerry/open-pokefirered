//! Native GBA 128 KiB Flash SRAM (`.sav` / `.srm`) bidirectional serializer and
//! deserializer for Pokémon FireRed (BPRE v1.0, `pret/pokefirered`).
//!
//! Layout (`include/save.h`, `src/save.c`, `include/global.h`, `include/pokemon.h`,
//! `include/pokemon_storage_system.h`):
//! - 32 sectors × 4096 B = 131,072 B (`GBA_SAV_SIZE`)
//!   - Sectors `0..14`: Save Slot 0 (`14` logical sectors `id = 0..=13`, possibly rotated)
//!   - Sectors `14..28`: Save Slot 1 (`14` logical sectors `id = 0..=13`, possibly rotated)
//!   - Sectors `28..30`: Hall of Fame (`50 × 120 = 6000 B`, special footer at `0xFF4`)
//!   - Sectors `30..32`: Trainer Tower / e-Reader expansion (`0xFF` unprogrammed)
//! - Sector footer (`0xFF4..0x1000` for regular sectors `0..=13`):
//!   - `0xFF4`: `u16 id`
//!   - `0xFF6`: `u16 checksum` (`CalculateChecksum` over `SECTOR_PAYLOAD_SIZES[id]`)
//!   - `0xFF8`: `u32 signature = 0x08012025`
//!   - `0xFFC`: `u32 counter`

use crate::battle::StatusCondition;
use crate::daycare::{BreedingState, DaycareMail};
use crate::enigma_berry::{EnigmaBerry, ENIGMA_BERRY_BYTES};
use crate::ereader_trainer::EReaderTrainer;
use crate::escape_warp::EscapeWarp;
use crate::fame_checker_bank::Bank as FameCheckerBank;
use crate::flags::FlagSet;
use crate::game_stats::{self, GameStats};
use crate::growth::Growth;
use crate::hall_of_fame::{self, HallOfFameTeam};
use crate::heal_locations::LastHealWarp;
use crate::items::{
    Bag, BagHole, BagKind, ItemDb, BAG_BERRIES_COUNT, BAG_ITEMS_COUNT, BAG_KEYITEMS_COUNT,
    BAG_POKEBALLS_COUNT, BAG_TMHM_COUNT, PC_ITEMS_COUNT,
};
use crate::map_view::SavedMapView;
use crate::mystery_gift_native::{MysteryGiftSave876, MYSTERY_GIFT_BYTES};
use crate::native_mail::{NativeMail, NativeMailBank, MAIL_BYTES, MAIL_SLOTS, NO_MAIL};
use crate::object_templates::{ObjectTemplates, BLOCK_SIZE as OBJ_TEMPLATES_BYTES};
use crate::pokedex::{Mon, MonRibbons, Pokedex};
use crate::quest_log::SavedScenes;
use crate::ram_script_native::{RamScript1004, RAM_SCRIPT_BYTES};
use crate::rematches::TrainerRematches;
use crate::roamer::RoamerState;
use crate::rom_maps::{map_numeric_of, ROM_MAPS};
use crate::save::{
    default_union_room_registered_texts, DaycareSlot, DexPersonalities, GameCornerScores,
    LinkBattleRecord, PcBox, SaveState, FACING_DOWN, FACING_LEFT, FACING_RIGHT, FACING_UP,
    LINK_B_RECORDS_COUNT, PC_BOX_CAPACITY, TOTAL_PC_BOXES, UNION_EMOJI_CHAR_MAP,
};
use crate::trainer_tower::CHALLENGE_MODES;
use crate::vars::{Vars, VARS_COUNT, VARS_START};

pub const GBA_SAV_SIZE: usize = 131_072;
pub const SECTOR_SIZE: usize = 4096;
pub const SECTORS_PER_SLOT: usize = 14;
pub const SECTOR_SIGNATURE: u32 = 0x0801_2025;
pub const DEFAULT_ENCRYPTION_KEY: u32 = 0x598E_0EB1;

pub const SB2_SIZE: usize = 0x0F24;
pub const SB1_SIZE: usize = 0x3D68;
pub const PC_STORAGE_SIZE: usize = 0x83D0;
pub const SECTOR_CHUNK: usize = 0x0F80;

pub const SECTOR_PAYLOAD_SIZES: [usize; SECTORS_PER_SLOT] = [
    0x0F24, // 0: SaveBlock2
    0x0F80, // 1: SaveBlock1 + 0x0000
    0x0F80, // 2: SaveBlock1 + 0x0F80
    0x0F80, // 3: SaveBlock1 + 0x1F00
    0x0EE8, // 4: SaveBlock1 + 0x2E80
    0x0F80, // 5: PokemonStorage + 0x0000
    0x0F80, // 6: PokemonStorage + 0x0F80
    0x0F80, // 7: PokemonStorage + 0x1F00
    0x0F80, // 8: PokemonStorage + 0x2E80
    0x0F80, // 9: PokemonStorage + 0x3E00
    0x0F80, // 10: PokemonStorage + 0x4D80
    0x0F80, // 11: PokemonStorage + 0x5D00
    0x0F80, // 12: PokemonStorage + 0x6C80
    0x07D0, // 13: PokemonStorage + 0x7C00
];

/// `GetSubstruct` (`src/pokemon.c:2869-2893`): for `personality % 24`, gives the
/// 12-byte slot index `(0..4)` holding `(Growth, Attacks, EVs/Condition, Misc)`.
const SUBSTRUCT_ORDER: [[usize; 4]; 24] = [
    [0, 1, 2, 3],
    [0, 1, 3, 2],
    [0, 2, 1, 3],
    [0, 3, 1, 2],
    [0, 2, 3, 1],
    [0, 3, 2, 1],
    [1, 0, 2, 3],
    [1, 0, 3, 2],
    [2, 0, 1, 3],
    [3, 0, 1, 2],
    [2, 0, 3, 1],
    [3, 0, 2, 1],
    [1, 2, 0, 3],
    [1, 3, 0, 2],
    [2, 1, 0, 3],
    [3, 1, 0, 2],
    [2, 3, 0, 1],
    [3, 2, 0, 1],
    [1, 2, 3, 0],
    [1, 3, 2, 0],
    [2, 1, 3, 0],
    [3, 1, 2, 0],
    [2, 3, 1, 0],
    [3, 2, 1, 0],
];

const EOS: u8 = 0xFF;

/// `CalculateChecksum` (`src/save.c`): wrapping 32-bit word sum folded to 16 bits.
#[cfg_attr(target_os = "none", instruction_set(arm::a32))]
#[inline(never)]
unsafe fn sector_checksum_aligned_u32(ptr: *const u32, words: usize) -> u16 {
    let mut sum = 0u32;
    let mut i = 0usize;
    while i + 4 <= words {
        let w0 = unsafe { *ptr.add(i) };
        let w1 = unsafe { *ptr.add(i + 1) };
        let w2 = unsafe { *ptr.add(i + 2) };
        let w3 = unsafe { *ptr.add(i + 3) };
        sum = sum
            .wrapping_add(w0)
            .wrapping_add(w1)
            .wrapping_add(w2)
            .wrapping_add(w3);
        i += 4;
    }
    while i < words {
        sum = sum.wrapping_add(unsafe { *ptr.add(i) });
        i += 1;
    }
    ((sum >> 16).wrapping_add(sum & 0xFFFF)) as u16
}

pub fn sector_checksum(data: &[u8]) -> u16 {
    if (data.as_ptr() as usize & 3) == 0 {
        return unsafe { sector_checksum_aligned_u32(data.as_ptr() as *const u32, data.len() / 4) };
    }
    let mut sum = 0u32;
    for chunk in data.chunks_exact(4) {
        sum = sum.wrapping_add(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    ((sum >> 16).wrapping_add(sum & 0xFFFF)) as u16
}

fn read_u16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn read_i16(buf: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([buf[off], buf[off + 1]])
}

fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn write_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

fn write_i16(buf: &mut [u8], off: usize, v: i16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

fn write_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

#[inline]
fn encode_gen3_text_into(s: &str, max_chars: usize, out: &mut [u8], pad_byte: u8) {
    out.fill(pad_byte);
    let buf_len = out.len();
    let mut idx = 0usize;
    for ch in s.chars().take(max_chars) {
        if idx >= buf_len {
            break;
        }
        if let Some(code) = crate::font::LatinFont::code_char(ch).and_then(|c| u8::try_from(c).ok()) {
            out[idx] = code;
            idx += 1;
        } else if let Some(&(_, sub)) = UNION_EMOJI_CHAR_MAP.iter().find(|(c, _)| *c == ch) {
            if idx + 1 >= buf_len {
                break;
            }
            out[idx] = 0xF9;
            out[idx + 1] = sub;
            idx += 2;
        } else {
            out[idx] = 0xAC;
            idx += 1;
        }
    }
    if idx < buf_len {
        out[idx] = EOS;
    }
}

pub fn encode_gen3_text(s: &str, max_chars: usize, buf_len: usize, pad_byte: u8) -> Vec<u8> {
    let mut out = vec![pad_byte; buf_len];
    encode_gen3_text_into(s, max_chars, &mut out, pad_byte);
    out
}

pub fn decode_gen3_text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == EOS).unwrap_or(bytes.len());
    if end == 0 {
        return String::new();
    }
    let mut out = String::with_capacity(end);
    let mut japanese = false;
    let mut i = 0;
    while i < end {
        let b = bytes[i];
        if b == 0xF9 && i + 1 < bytes.len() {
            if let Some(&(ch, _)) = UNION_EMOJI_CHAR_MAP.iter().find(|(_, sub)| *sub == bytes[i + 1]) {
                out.push(ch);
            } else {
                out.push('?');
            }
            i += 2;
            continue;
        }
        if b == 0xFC && i + 1 < bytes.len() {
            match bytes[i + 1] {
                0x15 => japanese = true,
                0x16 => japanese = false,
                _ => {}
            }
            i += 2;
            continue;
        }
        out.push(hall_of_fame::decode_gen3_byte(b, japanese));
        i += 1;
    }
    out
}

fn is_newer_counter(c_a: u32, c_b: u32) -> bool {
    if c_a == u32::MAX && c_b == 0 {
        false
    } else if c_a == 0 && c_b == u32::MAX {
        true
    } else {
        c_a >= c_b
    }
}

#[derive(Clone)]
struct ParsedSlot<'a> {
    counter: u32,
    sectors: [&'a [u8]; SECTORS_PER_SLOT],
}

fn parse_save_slot(sav: &[u8], first_sector: usize) -> Option<ParsedSlot<'_>> {
    let mut found: [Option<&[u8]>; SECTORS_PER_SLOT] = [None; SECTORS_PER_SLOT];
    let mut slot_counter: Option<u32> = None;
    for phys in first_sector..first_sector + SECTORS_PER_SLOT {
        let sec = sav.get(phys * SECTOR_SIZE..(phys + 1) * SECTOR_SIZE)?;
        let id = usize::from(read_u16(sec, 0xFF4));
        let csum = read_u16(sec, 0xFF6);
        let sig = read_u32(sec, 0xFF8);
        let ctr = read_u32(sec, 0xFFC);
        if sig != SECTOR_SIGNATURE || id >= SECTORS_PER_SLOT || found[id].is_some() {
            return None;
        }
        let expected = sector_checksum(&sec[..SECTOR_PAYLOAD_SIZES[id]]);
        if csum != expected {
            return None;
        }
        if let Some(prev_ctr) = slot_counter {
            if prev_ctr != ctr {
                return None;
            }
        } else {
            slot_counter = Some(ctr);
        }
        found[id] = Some(sec);
    }
    let mut sectors = [&sav[..0]; SECTORS_PER_SLOT];
    for (i, entry) in found.into_iter().enumerate() {
        sectors[i] = entry?;
    }
    Some(ParsedSlot {
        counter: slot_counter?,
        sectors,
    })
}

/// Extract active `(counter, slot_index, sb2, sb1, pc_storage)` from a 128 KiB `.sav`.
pub fn extract_active_blocks(sav: &[u8]) -> Result<(u32, usize, Vec<u8>, Vec<u8>, Vec<u8>), String> {
    if sav.len() < 28 * SECTOR_SIZE {
        return Err(format!(
            "GBA .sav must be at least {} bytes (got {})",
            28 * SECTOR_SIZE,
            sav.len()
        ));
    }
    let s0 = parse_save_slot(sav, 0);
    let s1 = parse_save_slot(sav, SECTORS_PER_SLOT);
    let (slot_idx, chosen) = match (s0, s1) {
        (Some(a), Some(b)) => {
            if is_newer_counter(b.counter, a.counter) {
                (1, b)
            } else {
                (0, a)
            }
        }
        (Some(a), None) => (0, a),
        (None, Some(b)) => (1, b),
        (None, None) => {
            return Err("No valid BPRE save slot (signature 0x08012025 + sector checksums) found".into())
        }
    };
    let sb2 = chosen.sectors[0][..SB2_SIZE].to_vec();
    let mut sb1 = Vec::with_capacity(SB1_SIZE);
    for id in 1..=4 {
        sb1.extend_from_slice(&chosen.sectors[id][..SECTOR_PAYLOAD_SIZES[id]]);
    }
    let mut pc = Vec::with_capacity(PC_STORAGE_SIZE);
    for id in 5..=13 {
        pc.extend_from_slice(&chosen.sectors[id][..SECTOR_PAYLOAD_SIZES[id]]);
    }
    Ok((chosen.counter, slot_idx, sb2, sb1, pc))
}

fn encode_status_u32(status: Option<StatusCondition>) -> u32 {
    match status {
        None | Some(StatusCondition::None | StatusCondition::Confusion(_)) => 0,
        Some(StatusCondition::Sleep(t)) => u32::from(t.clamp(1, 7)),
        Some(StatusCondition::Poison) => 0x08,
        Some(StatusCondition::Burn) => 0x10,
        Some(StatusCondition::Freeze) => 0x20,
        Some(StatusCondition::Paralysis) => 0x40,
    }
}

fn decode_status_u32(bits: u32) -> Option<StatusCondition> {
    if (bits & 0x07) != 0 {
        Some(StatusCondition::Sleep((bits & 0x07) as u8))
    } else if (bits & 0x88) != 0 {
        Some(StatusCondition::Poison)
    } else if (bits & 0x10) != 0 {
        Some(StatusCondition::Burn)
    } else if (bits & 0x20) != 0 {
        Some(StatusCondition::Freeze)
    } else if (bits & 0x40) != 0 {
        Some(StatusCondition::Paralysis)
    } else {
        None
    }
}

/// Zero-allocation peek at `(active_counter, encryption_key)` from an existing `.sav` image.
fn peek_active_slot_meta(sav: &[u8]) -> Option<(u32, u32)> {
    if sav.len() < 28 * SECTOR_SIZE {
        return None;
    }
    let s0 = parse_save_slot(sav, 0);
    let s1 = parse_save_slot(sav, SECTORS_PER_SLOT);
    let chosen = match (s0, s1) {
        (Some(a), Some(b)) => {
            if is_newer_counter(b.counter, a.counter) {
                b
            } else {
                a
            }
        }
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => return None,
    };
    Some((chosen.counter, read_u32(chosen.sectors[0], 0xF20)))
}

#[inline]
fn level_from_exp(growth: &Growth, species: &str, exp: u32) -> u8 {
    growth.level_from_exp(species, exp)
}

fn encode_box_mon(
    mon: &Mon,
    dex: &Pokedex,
    items: &ItemDb,
    default_ot_name: &str,
    default_ot_id: u32,
    default_ot_female: bool,
) -> [u8; 80] {
    let mut raw = [0u8; 80];
    if mon.species.is_empty() || mon.species == "NONE" {
        return raw;
    }
    let pid = mon.personality;
    let ot_id = if mon.ot_id == 0 && !mon.traded && mon.ot_name.is_empty() {
        default_ot_id
    } else {
        mon.ot_id
    };
    write_u32(&mut raw, 0x00, pid);
    write_u32(&mut raw, 0x04, ot_id);

    let nick_bytes = hall_of_fame::encode_nickname(mon);
    raw[0x08..0x12].copy_from_slice(&nick_bytes);
    raw[0x12] = if mon.language == 0 { 2 } else { mon.language };
    let mut flags = 0x02u8; // hasSpecies
    if mon.is_bad_egg {
        flags |= 0x01;
    }
    if mon.is_egg {
        flags |= 0x04;
    }
    raw[0x13] = flags;

    let ot_str = if mon.ot_name.is_empty() {
        if default_ot_name.is_empty() {
            "RED"
        } else {
            default_ot_name
        }
    } else {
        mon.ot_name.as_str()
    };
    encode_gen3_text_into(ot_str, 7, &mut raw[0x14..0x1B], 0);
    raw[0x1B] = mon.markings;

    // Build the 4 unencrypted 12-byte substructs: Growth(0), Attacks(1), EVs(2), Misc(3).
    let mut g = [0u8; 12];
    let species_id = dex.native_species_id(mon.species_data()).unwrap_or(1);
    let held_id = mon
        .held_item
        .as_deref()
        .and_then(|n| items.index_of(n))
        .unwrap_or(0) as u16;
    let pp_bonuses = (mon.pp_ups[0] & 3)
        | ((mon.pp_ups[1] & 3) << 2)
        | ((mon.pp_ups[2] & 3) << 4)
        | ((mon.pp_ups[3] & 3) << 6);
    let friendship_byte = if mon.is_egg {
        mon.egg_steps.min(255) as u8
    } else {
        mon.friendship
    };
    write_u16(&mut g, 0, species_id);
    write_u16(&mut g, 2, held_id);
    write_u32(&mut g, 4, mon.exp);
    g[8] = pp_bonuses;
    g[9] = friendship_byte;

    let mut a = [0u8; 12];
    for slot in 0..4 {
        if let Some((mv_name, pp)) = mon.moves.get(slot) {
            let mv_id = dex
                .move_table_position(mv_name)
                .map(|i| (i + 1) as u16)
                .unwrap_or(0);
            write_u16(&mut a, slot * 2, mv_id);
            a[8 + slot] = *pp;
        }
    }

    let mut e = [0u8; 12];
    // Gen 3 EV storage order: HP, Atk, Def, Speed, SpAtk, SpDef (matches Mon.evs!).
    e[0..6].copy_from_slice(&mon.evs);
    e[6] = mon.cool;
    e[7] = mon.beauty;
    e[8] = mon.cute;
    e[9] = mon.smart;
    e[10] = mon.tough;
    e[11] = mon.sheen;

    let mut m = [0u8; 12];
    m[0] = mon.pokerus;
    m[1] = mon.met_location.unwrap_or(0);
    let ball_id = if mon.pokeball != 0 {
        mon.pokeball & 0x0F
    } else {
        items
            .index_of(&mon.capture_ball)
            .filter(|&id| (1..=12).contains(&id))
            .unwrap_or(4) as u8
    };
    let ot_fem = mon.ot_female.unwrap_or(default_ot_female);
    let origins: u16 = u16::from(mon.met_level & 0x7F)
        | (u16::from(mon.met_game & 0x0F) << 7)
        | (u16::from(ball_id & 0x0F) << 11)
        | (u16::from(ot_fem) << 15);
    write_u16(&mut m, 2, origins);

    // Determine altAbility bit (bit 31 of ivEggAbility).
    let alt_ability = if let (Some(sp_data), Some(abil)) = (dex.species(mon.species_data()), mon.ability.as_deref()) {
        if sp_data.abilities.get(1).map(String::as_str) == Some(abil)
            && sp_data.abilities.first().map(String::as_str) != Some(abil)
        {
            true
        } else if sp_data.abilities.first().map(String::as_str) == Some(abil)
            && sp_data.abilities.get(1).map(String::as_str) != Some(abil)
        {
            false
        } else {
            (pid & 1) != 0
        }
    } else {
        (pid & 1) != 0
    };
    let iv_word: u32 = u32::from(mon.ivs[0] & 0x1F)
        | (u32::from(mon.ivs[1] & 0x1F) << 5)
        | (u32::from(mon.ivs[2] & 0x1F) << 10)
        | (u32::from(mon.ivs[3] & 0x1F) << 15)
        | (u32::from(mon.ivs[4] & 0x1F) << 20)
        | (u32::from(mon.ivs[5] & 0x1F) << 25)
        | (u32::from(mon.is_egg) << 30)
        | (u32::from(alt_ability) << 31);
    write_u32(&mut m, 4, iv_word);
    let ribbons_word = mon
        .ribbons
        .to_substruct3_bits(mon.champion_ribbon, mon.modern_fateful_encounter);
    write_u32(&mut m, 8, ribbons_word);

    let unencrypted = [g, a, e, m];
    let mut shuffled = [0u8; 48];
    let order = SUBSTRUCT_ORDER[(pid % 24) as usize];
    for (sub_type, &slot_pos) in order.iter().enumerate() {
        shuffled[slot_pos * 12..(slot_pos + 1) * 12].copy_from_slice(&unencrypted[sub_type]);
    }
    let mut csum = 0u16;
    for half in shuffled.chunks_exact(2) {
        csum = csum.wrapping_add(u16::from_le_bytes([half[0], half[1]]));
    }
    write_u16(&mut raw, 0x1C, csum);

    let key = pid ^ ot_id;
    for (idx, chunk) in shuffled.chunks_exact(4).enumerate() {
        let enc = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) ^ key;
        write_u32(&mut raw, 0x20 + idx * 4, enc);
    }
    raw
}

fn encode_party_mon(
    mon: &Mon,
    dex: &Pokedex,
    items: &ItemDb,
    default_ot_name: &str,
    default_ot_id: u32,
    default_ot_female: bool,
) -> [u8; 100] {
    let mut raw = [0u8; 100];
    let box_bytes = encode_box_mon(
        mon,
        dex,
        items,
        default_ot_name,
        default_ot_id,
        default_ot_female,
    );
    raw[..80].copy_from_slice(&box_bytes);
    if box_bytes[0x13] == 0 {
        raw[0x55] = NO_MAIL;
        return raw;
    }
    write_u32(&mut raw, 0x50, encode_status_u32(mon.status));
    raw[0x54] = mon.level;
    raw[0x55] = mon.mail_id.unwrap_or(NO_MAIL);
    write_u16(&mut raw, 0x56, mon.hp);
    write_u16(&mut raw, 0x58, mon.max_hp);
    write_u16(&mut raw, 0x5A, mon.attack);
    write_u16(&mut raw, 0x5C, mon.defense);
    write_u16(&mut raw, 0x5E, mon.speed);
    write_u16(&mut raw, 0x60, mon.sp_atk);
    write_u16(&mut raw, 0x62, mon.sp_def);
    raw
}

fn decode_box_or_party_mon(
    raw: &[u8],
    dex: &Pokedex,
    items: &ItemDb,
    growth: &Growth,
    player_name: &str,
    player_tid: u32,
) -> Option<Mon> {
    if raw.len() < 80 {
        return None;
    }
    let flags = raw[0x13];
    if (flags & 0x02) == 0 && raw[..0x20].iter().all(|&b| b == 0) {
        return None;
    }
    let pid = read_u32(raw, 0x00);
    let ot_id = read_u32(raw, 0x04);
    let stored_csum = read_u16(raw, 0x1C);
    let key = pid ^ ot_id;

    let mut decrypted = [0u8; 48];
    for idx in 0..12 {
        let word = read_u32(raw, 0x20 + idx * 4) ^ key;
        write_u32(&mut decrypted, idx * 4, word);
    }
    let mut calc_csum = 0u16;
    for half in decrypted.chunks_exact(2) {
        calc_csum = calc_csum.wrapping_add(u16::from_le_bytes([half[0], half[1]]));
    }

    let order = SUBSTRUCT_ORDER[(pid % 24) as usize];
    let g = &decrypted[order[0] * 12..(order[0] + 1) * 12];
    let a = &decrypted[order[1] * 12..(order[1] + 1) * 12];
    let e = &decrypted[order[2] * 12..(order[2] + 1) * 12];
    let m = &decrypted[order[3] * 12..(order[3] + 1) * 12];

    let species_id = read_u16(g, 0);
    if species_id == 0 {
        return None;
    }
    let species_name = dex.native_species_name(species_id)?;
    let held_id = usize::from(read_u16(g, 2));
    let held_item = if held_id == 0 {
        None
    } else {
        items.by_index(held_id).map(|d| d.name.clone())
    };
    let exp = read_u32(g, 4);
    let pp_bonuses = g[8];
    let friendship_or_cycles = g[9];

    let mut moves = Vec::with_capacity(4);
    for slot in 0..4 {
        let mv_id = usize::from(read_u16(a, slot * 2));
        if mv_id != 0 {
            if let Some(mv_data) = dex.move_by_id(mv_id as u32) {
                moves.push((mv_data.name.clone(), a[8 + slot]));
            }
        }
    }
    if moves.is_empty() {
        moves.push(("TACKLE".into(), 35));
    }

    let mut evs = [0u8; 6];
    evs.copy_from_slice(&e[0..6]);

    let pokerus = m[0];
    let met_location = m[1];
    let origins = read_u16(m, 2);
    let met_level = (origins & 0x7F) as u8;
    let met_game = ((origins >> 7) & 0x0F) as u8;
    let pokeball = (((origins >> 11) & 0x0F) as u8).max(1);
    let ot_female = (origins & 0x8000) != 0;

    let iv_word = read_u32(m, 4);
    let ivs = [
        (iv_word & 0x1F) as u8,
        ((iv_word >> 5) & 0x1F) as u8,
        ((iv_word >> 10) & 0x1F) as u8,
        ((iv_word >> 15) & 0x1F) as u8,
        ((iv_word >> 20) & 0x1F) as u8,
        ((iv_word >> 25) & 0x1F) as u8,
    ];
    let is_egg = (flags & 0x04) != 0 || ((iv_word >> 30) & 1) != 0;
    let is_bad_egg = (flags & 0x01) != 0 || stored_csum != calc_csum;
    let alt_ability = ((iv_word >> 31) & 1) != 0;
    let (ribbons, champion_ribbon, modern_fateful_encounter) =
        MonRibbons::from_substruct3_bits(read_u32(m, 8));

    let level = if raw.len() >= 100 && raw[0x54] != 0 {
        raw[0x54]
    } else {
        level_from_exp(growth, species_name, exp)
    };
    let capture_ball = items
        .by_index(usize::from(pokeball))
        .map(|d| d.name.clone())
        .unwrap_or_else(|| "POKE_BALL".to_string());

    let mut mon = Mon::new_blank_for_sav_decode(
        dex,
        species_name,
        level,
        moves,
        ivs,
        evs,
        pid,
        alt_ability,
        capture_ball,
    );
    mon.exp = exp;
    mon.cool = e[6];
    mon.beauty = e[7];
    mon.cute = e[8];
    mon.smart = e[9];
    mon.tough = e[10];
    mon.sheen = e[11];
    mon.pp_ups = [
        pp_bonuses & 3,
        (pp_bonuses >> 2) & 3,
        (pp_bonuses >> 4) & 3,
        (pp_bonuses >> 6) & 3,
    ];
    mon.ot_id = ot_id;
    mon.ot_name = decode_gen3_text(&raw[0x14..0x1B]);
    mon.ot_female = Some(ot_female);
    mon.traded = !player_name.is_empty() && (mon.ot_id != player_tid || mon.ot_name != player_name);
    let shiny_val = ((ot_id >> 16) ^ (ot_id & 0xFFFF) ^ (pid >> 16) ^ (pid & 0xFFFF)) as u16;
    mon.shiny = shiny_val < 8;
    mon.held_item = held_item;
    mon.pokeball = pokeball;
    mon.markings = raw[0x1B];
    mon.language = raw[0x12];
    mon.pokerus = pokerus;
    mon.met_location = Some(met_location);
    mon.met_level = met_level;
    mon.met_game = met_game;
    mon.ribbons = ribbons;
    mon.champion_ribbon = champion_ribbon;
    mon.modern_fateful_encounter = modern_fateful_encounter;
    mon.is_egg = is_egg;
    mon.is_bad_egg = is_bad_egg;
    if is_egg {
        mon.egg_steps = u16::from(friendship_or_cycles);
    } else {
        mon.friendship = friendship_or_cycles;
    }

    if !is_egg && !is_bad_egg {
        let nick_arr: [u8; 10] = raw[0x08..0x12].try_into().unwrap();
        let default_label = dex.species_label(species_name);
        if let Some(custom_nick) =
            hall_of_fame::decode_custom_nickname(&nick_arr, species_name, default_label)
        {
            mon.nickname = custom_nick;
        }
    }

    if raw.len() >= 100 {
        mon.status = decode_status_u32(read_u32(raw, 0x50));
        mon.level = raw[0x54];
        mon.mail_id = Some(raw[0x55]);
        mon.hp = read_u16(raw, 0x56);
        mon.max_hp = read_u16(raw, 0x58);
        mon.attack = read_u16(raw, 0x5A);
        mon.defense = read_u16(raw, 0x5C);
        mon.speed = read_u16(raw, 0x5E);
        mon.sp_atk = read_u16(raw, 0x60);
        mon.sp_def = read_u16(raw, 0x62);
    } else {
        growth.recalc_stats(&mut mon, dex);
        mon.hp = mon.max_hp;
    }
    Some(mon)
}

fn encode_daycare_mon_record(
    slot: Option<&DaycareSlot>,
    dex: &Pokedex,
    items: &ItemDb,
    player_name: &str,
    player_tid: u32,
    player_female: bool,
) -> [u8; 140] {
    let mut out = [0u8; 140];
    // Empty MailStruct matches NativeMail::cleared() in retail ClearDaycareMonMail.
    let cleared_mail = NativeMail::cleared();
    out[80..80 + MAIL_BYTES].copy_from_slice(&cleared_mail.0);
    let Some(dc) = slot else {
        return out;
    };
    let box_mon = encode_box_mon(&dc.mon, dex, items, player_name, player_tid, player_female);
    out[..80].copy_from_slice(&box_mon);
    if let Some(ref mail) = dc.mail {
        out[80..80 + MAIL_BYTES].copy_from_slice(&mail.message.0);
        out[116..124].copy_from_slice(&mail.ot_name);
        out[124..135].copy_from_slice(&mail.mon_name);
        out[135] = mail.languages;
    }
    write_u32(&mut out, 136, dc.steps);
    out
}

fn decode_daycare_mon_record(
    raw: &[u8],
    dex: &Pokedex,
    items: &ItemDb,
    growth: &Growth,
    player_name: &str,
    player_tid: u32,
) -> Option<DaycareSlot> {
    if raw.len() < 140 {
        return None;
    }
    let mon = decode_box_or_party_mon(&raw[..80], dex, items, growth, player_name, player_tid)?;
    let steps = read_u32(raw, 136);
    let msg_bytes: [u8; MAIL_BYTES] = raw[80..80 + MAIL_BYTES].try_into().unwrap();
    let msg = NativeMail(msg_bytes);
    let mail = if msg.item() != 0 {
        Some(DaycareMail {
            message: msg,
            ot_name: raw[116..124].try_into().unwrap(),
            mon_name: raw[124..135].try_into().unwrap(),
            languages: raw[135],
        })
    } else {
        None
    };
    Some(DaycareSlot { mon, steps, mail })
}

fn write_player_object_event(sb1: &mut [u8], s: &SaveState, map_num_u16: u16) {
    // Initialize all 16 ObjectEvent slots (`0x06A0..0x08E0`) to retail `ClearObjectEvent`
    // state so `ContinueGame -> LoadMapFromSave -> TrySpawnObjectEvents(0, 0)` spawns
    // map NPCs cleanly from `objectEventTemplates` without phantom zero-slot collisions.
    for slot in 0..16 {
        let base = 0x06A0 + slot * 36;
        sb1[base..base + 36].fill(0);
        sb1[base + 0x08] = 0xFF; // localId = OBJ_EVENT_ID_PLAYER / cleared
        sb1[base + 0x09] = 0xFF; // mapNum
        sb1[base + 0x0A] = 0xFF; // mapGroup
        sb1[base + 0x1C] = 0xFF; // warpArrowSpriteId = SPRITE_NONE
    }
    let base = 0x06A0;
    // Active player avatar record (`gObjectEvents[0]`):
    // active(1) | heldMovementActive(0x40) | heldMovementFinished(0x80) | isPlayer(0x8000)
    write_u32(&mut sb1[base..base + 36], 0x00, 0x0000_80C1);
    sb1[base + 0x05] = if s.player_female { 7 } else { 0 }; // OBJ_EVENT_GFX_GREEN_NORMAL=7 / RED_NORMAL=0
    sb1[base + 0x06] = 0x0B; // MOVEMENT_TYPE_PLAYER
    sb1[base + 0x08] = 0xFF; // OBJ_EVENT_ID_PLAYER
    sb1[base + 0x09] = (map_num_u16 & 0xFF) as u8;
    sb1[base + 0x0A] = (map_num_u16 >> 8) as u8;
    sb1[base + 0x0B] = 0x33; // elevation 3 / prev 3
    let vx = (s.x + 7) as i16;
    let vy = (s.y + 7) as i16;
    write_i16(&mut sb1[base..base + 36], 0x0C, vx);
    write_i16(&mut sb1[base..base + 36], 0x0E, vy);
    write_i16(&mut sb1[base..base + 36], 0x10, vx);
    write_i16(&mut sb1[base..base + 36], 0x12, vy);
    write_i16(&mut sb1[base..base + 36], 0x14, vx);
    write_i16(&mut sb1[base..base + 36], 0x16, vy);
    let dir = match s.facing {
        FACING_UP => 2u8,
        FACING_LEFT => 3u8,
        FACING_RIGHT => 4u8,
        _ => 1u8,
    };
    sb1[base + 0x18] = (dir & 0x0F) | (dir << 4);
    sb1[base + 0x1B] = 0x3D;
    sb1[base + 0x20] = 1;
    sb1[base + 0x22] = 1;
}

/// Scratch slice size (`32 KiB`) allowing zero-heap Flash `.sav` read/write streaming.
pub const SAV_STREAM_SCRATCH_BYTES: usize = 32_768;

/// Serialize `SaveState` into raw `(sb2, sb1)` buffers (`0x0F24 + 0x3D68` bytes) with `encryption_key`.
pub fn serialize_sb2_sb1(s: &SaveState, encryption_key: u32) -> (Vec<u8>, Vec<u8>) {
    let mut sb2 = vec![0u8; SB2_SIZE];
    let mut sb1 = vec![0u8; SB1_SIZE];
    serialize_sb2_sb1_into(s, encryption_key, &mut sb2, &mut sb1);
    (sb2, sb1)
}

/// Serialize `SaveState` into caller-provided `sb2` (`>= SB2_SIZE`) and `sb1` (`>= SB1_SIZE`) slices (`0 B` heap).
pub fn serialize_sb2_sb1_into(
    s: &SaveState,
    encryption_key: u32,
    mut sb2: &mut [u8],
    mut sb1: &mut [u8],
) {
    let dex = Pokedex::shared();
    let items = ItemDb::shared();
    let key16 = (encryption_key & 0xFFFF) as u16;

    // ── 1. SaveBlock2 (`0x0F24`) ────────────────────────────────────────────
    sb2 = &mut sb2[..SB2_SIZE];
    sb1 = &mut sb1[..SB1_SIZE];
    sb2.fill(0);
    sb1.fill(0);
    encode_gen3_text_into(&s.player_name, 7, &mut sb2[0x000..0x008], 0);
    sb2[0x008] = u8::from(s.player_female);
    sb2[0x009] = if s.continue_game_warp_status { 0x80 } else { 0 };
    write_u32(&mut sb2, 0x00A, s.trainer_id);

    let vblanks = (s.play_frames % 60) as u8;
    let total_secs = s.play_frames / 60;
    let secs = (total_secs % 60) as u8;
    let total_mins = total_secs / 60;
    let mins = (total_mins % 60) as u8;
    let hours = (total_mins / 60).min(999) as u16;
    write_u16(&mut sb2, 0x00E, hours);
    sb2[0x010] = mins;
    sb2[0x011] = secs;
    sb2[0x012] = vblanks;
    sb2[0x013] = s.button_mode;
    let opts: u16 = u16::from(s.text_speed & 0x07)
        | (u16::from(s.frame_type & 0x1F) << 3)
        | (u16::from(s.sound_stereo) << 8)
        | (u16::from(s.battle_style_set) << 9)
        | (u16::from(!s.battle_anim) << 10);
    write_u16(&mut sb2, 0x014, opts);

    // Pokedex (`0x018..0x090`):
    sb2[0x018 + 0x02] = 0xDA;
    sb2[0x018 + 0x03] = s.national_dex_magic.unwrap_or(0);
    write_u32(&mut sb2, 0x018 + 0x04, s.dex_personalities.unown);
    write_u32(&mut sb2, 0x018 + 0x08, s.dex_personalities.spinda);
    let mut owned_bits = [0u8; 52];
    let mut seen_bits = [0u8; 52];
    for sp in &s.dex_caught {
        if let Some(no) = dex.national_no(sp).filter(|&n| (1..=386).contains(&n)) {
            let idx = (no - 1) as usize;
            owned_bits[idx / 8] |= 1 << (idx % 8);
            seen_bits[idx / 8] |= 1 << (idx % 8);
        }
    }
    for sp in &s.dex_seen {
        if let Some(no) = dex.national_no(sp).filter(|&n| (1..=386).contains(&n)) {
            let idx = (no - 1) as usize;
            seen_bits[idx / 8] |= 1 << (idx % 8);
        }
    }
    sb2[0x028..0x05C].copy_from_slice(&owned_bits);
    sb2[0x05C..0x090].copy_from_slice(&seen_bits);
    sb2[0x0AC] = 1; // unkFlag1

    if let Some(ref ert) = s.ereader_trainer {
        sb2[0x4A0..0x55C].copy_from_slice(ert.as_bytes());
    }
    if let Some(ref mv) = s.map_view {
        sb2[0x898..0xA98].copy_from_slice(&mv.bytes());
    }
    // `SaveBlock2.linkBattleRecords` (`0xA98..0xAF0`: 5 × 16 B records + 5 B languages):
    // Empty slots MUST write `name[0] = 0xFF` (`EOS`, rest `0x00`), NOT `0x00` (`CHAR_SPACE`)!
    for i in 0..LINK_B_RECORDS_COUNT {
        let off = 0xA98 + i * 16;
        if let Some(rec) = s
            .link_battle_records
            .get(i)
            .filter(|r| !r.is_empty() && !r.name.is_empty())
        {
            encode_gen3_text_into(&rec.name, 7, &mut sb2[off..off + 8], 0);
            write_u16(&mut sb2, off + 8, rec.trainer_id);
            write_u16(&mut sb2, off + 10, rec.wins.min(9999));
            write_u16(&mut sb2, off + 12, rec.losses.min(9999));
            write_u16(&mut sb2, off + 14, rec.draws.min(9999));
            sb2[0xAE8 + i] = if rec.language == 0 { 2 } else { rec.language };
        } else {
            sb2[off..off + 16].fill(0);
            sb2[off] = EOS;
            sb2[0xAE8 + i] = 0;
        }
    }
    for (i, &spd) in s.berry_pressing_speeds.iter().enumerate() {
        write_u16(&mut sb2, 0xAF0 + i * 2, spd);
    }
    write_u32(&mut sb2, 0xAF8, s.berry_powder ^ encryption_key);
    write_u16(&mut sb2, 0xB00, s.pokemon_jump_best);
    write_u16(&mut sb2, 0xB04, s.game_corner_scores.excellents_in_row);
    write_u32(&mut sb2, 0xB0C, s.game_corner_scores.jump_score);
    write_u32(&mut sb2, 0xB10, s.game_corner_scores.picking_score);
    write_u16(&mut sb2, 0xB14, s.berry_picking_best);
    write_u16(&mut sb2, 0xB16, s.game_corner_scores.berries_in_row);
    write_u32(&mut sb2, 0xF20, encryption_key);

    // ── 2. SaveBlock1 (`0x3D68`) ────────────────────────────────────────────
    write_i16(&mut sb1, 0x0000, s.x as i16);
    write_i16(&mut sb1, 0x0002, s.y as i16);
    let map_num_u16 = map_numeric_of(&s.map).unwrap_or(0x0300);
    sb1[0x0004] = (map_num_u16 >> 8) as u8;
    sb1[0x0005] = (map_num_u16 & 0xFF) as u8;
    sb1[0x0006] = s.location_warp_id.unwrap_or(-1) as u8;
    sb1[0x0007] = 0;
    write_i16(&mut sb1, 0x0008, s.x as i16);
    write_i16(&mut sb1, 0x000A, s.y as i16);

    if let Some(cw) = s.continue_game_warp {
        sb1[0x000C..0x0014].copy_from_slice(&cw.0);
    }
    if let Some((ref dmap, dx, dy)) = s.dynamic_warp_origin {
        let dm = map_numeric_of(dmap).unwrap_or(0xFFFF);
        sb1[0x0014] = (dm >> 8) as u8;
        sb1[0x0015] = (dm & 0xFF) as u8;
        sb1[0x0016] = s.dynamic_warp_origin_id.unwrap_or(-1) as u8;
        write_i16(&mut sb1, 0x0018, dx as i16);
        write_i16(&mut sb1, 0x001A, dy as i16);
    } else {
        sb1[0x0014..0x001C].copy_from_slice(&LastHealWarp::DUMMY.0);
    }
    let last_heal_warp = s
        .last_heal_warp
        .unwrap_or_else(|| LastHealWarp::from_legacy(s.last_heal.as_ref()));
    sb1[0x001C..0x0024].copy_from_slice(&last_heal_warp.0);
    let escape_warp = s
        .escape_warp_data
        .unwrap_or_else(|| EscapeWarp::from_legacy(s.escape_warp.as_ref()));
    sb1[0x0024..0x002C].copy_from_slice(&escape_warp.0);
    write_u16(&mut sb1, 0x002C, s.saved_bgm.unwrap_or(0));
    sb1[0x002E] = s.saved_weather.unwrap_or(0);
    sb1[0x0030] = s.flash_level.unwrap_or(0);
    let layout_id = s
        .map_layout_id
        .or_else(|| crate::map_layouts::default_id(&s.map))
        .unwrap_or(1);
    write_u16(&mut sb1, 0x0032, layout_id);

    let party_count = s.party.len().min(6);
    write_u32(&mut sb1, 0x0034, party_count as u32);
    for (i, mon) in s.party.iter().take(6).enumerate() {
        let bytes = encode_party_mon(
            mon,
            dex,
            items,
            &s.player_name,
            s.trainer_id,
            s.player_female,
        );
        sb1[0x0038 + i * 100..0x0038 + (i + 1) * 100].copy_from_slice(&bytes);
    }

    write_u32(&mut sb1, 0x0290, s.money ^ encryption_key);
    write_u16(&mut sb1, 0x0294, (s.coins.min(9999) as u16) ^ key16);
    let reg_id = s
        .registered_item
        .as_deref()
        .and_then(|n| items.index_of(n))
        .unwrap_or(0) as u16;
    write_u16(&mut sb1, 0x0296, reg_id);

    // PC Items (`0x0298..0x0310`, 30 slots, unencrypted!).
    for (i, (item_name, qty)) in s.pc_items.slots.iter().take(PC_ITEMS_COUNT).enumerate() {
        let id = items.index_of(item_name).unwrap_or(0) as u16;
        write_u16(&mut sb1, 0x0298 + i * 4, id);
        write_u16(&mut sb1, 0x0298 + i * 4 + 2, *qty);
    }

    // 5 Field Bag pockets (`0x0310..0x05F8`, all quantities XORed with `key16`!).
    let pockets: [(&str, usize, usize); 5] = [
        ("ITEMS", 0x0310, BAG_ITEMS_COUNT),
        ("KEY_ITEMS", 0x03B8, BAG_KEYITEMS_COUNT),
        ("POKE_BALLS", 0x0430, BAG_POKEBALLS_COUNT),
        ("TM_CASE", 0x0464, BAG_TMHM_COUNT),
        ("BERRY_POUCH", 0x054C, BAG_BERRIES_COUNT),
    ];
    for (pocket_name, base_off, capacity) in pockets {
        let mut cells = [(0u16, 0u16); 64];
        let mut hole_set = [false; 64];
        for h in &s.bag.physical_holes {
            if h.pocket == pocket_name && h.index < capacity {
                hole_set[h.index] = true;
            }
        }
        let mut cursor = 0usize;
        for (iname, qty) in &s.bag.slots {
            if *qty == 0 {
                continue;
            }
            let p_of = items
                .get(iname)
                .and_then(|d| d.pocket.as_deref())
                .unwrap_or("ITEMS");
            if p_of != pocket_name {
                continue;
            }
            while cursor < capacity && hole_set[cursor] {
                cursor += 1;
            }
            if cursor >= capacity {
                break;
            }
            let item_id = items.index_of(iname).unwrap_or(0) as u16;
            cells[cursor] = (item_id, *qty);
            cursor += 1;
        }
        for (slot_i, &(item_id, qty)) in cells[..capacity].iter().enumerate() {
            write_u16(&mut sb1, base_off + slot_i * 4, item_id);
            write_u16(&mut sb1, base_off + slot_i * 4 + 2, qty ^ key16);
        }
    }

    sb1[0x05F8..0x062C].copy_from_slice(&seen_bits);
    let vs_word = (s.vs_seeker_steps.min(255) as u16) | (u16::from(s.vs_seeker_ready_steps) << 8);
    write_u16(&mut sb1, 0x0638, vs_word);
    sb1[0x063A..0x069E].copy_from_slice(s.trainer_rematches.bytes());

    write_player_object_event(&mut sb1, s, map_num_u16);
    if let Some(ref ot) = s.object_templates {
        sb1[0x08E0..0x08E0 + OBJ_TEMPLATES_BYTES].copy_from_slice(&ot.bytes());
    } else {
        let mut ot = ObjectTemplates::default();
        ot.load_header(&s.map);
        ot.refresh_header_scripts(&s.map);
        sb1[0x08E0..0x08E0 + OBJ_TEMPLATES_BYTES].copy_from_slice(&ot.bytes());
    }

    // Flags (`0x0EE0..0x1000`, 288 B):
    let mut flag_set = FlagSet::new();
    if let Some(snap) = &s.native_flags_snapshot {
        flag_set.restore_native_snapshot(snap);
    }
    for name in &s.flags {
        flag_set.set(name);
    }
    for tr in &s.defeated_trainers {
        let f = if tr.starts_with("TRAINER_") || tr.starts_with("FLAG_DEFEATED_") {
            tr.replacen("TRAINER_", "FLAG_DEFEATED_", 1)
        } else {
            format!("FLAG_DEFEATED_{tr}")
        };
        flag_set.set(&f);
    }
    if s.got_bike {
        flag_set.set("FLAG_GOT_BICYCLE");
    }
    if s.running_shoes {
        flag_set.set("FLAG_SYS_B_DASH");
    }
    if s.start_menu_opened {
        flag_set.set("FLAG_OPENED_START_MENU");
    }
    if s.flash_active {
        flag_set.set("FLAG_SYS_FLASH_ACTIVE");
    }
    if s.safari_active {
        flag_set.set("FLAG_SYS_SAFARI_MODE");
    }
    if !s.party.is_empty() {
        flag_set.set("FLAG_SYS_POKEMON_GET");
    }
    sb1[0x0EE0..0x1000].copy_from_slice(&flag_set.native_snapshot());

    // Vars (`0x1000..0x1200`, 256 × u16):
    let vars_tbl = Vars::shared();
    for (vname, val) in &s.vars {
        if let Some(id) = vars_tbl.num(vname) {
            if (VARS_START..VARS_START + VARS_COUNT as u16).contains(&id) {
                let idx = (id - VARS_START) as usize;
                write_u16(&mut sb1, 0x1000 + idx * 2, *val);
            }
        }
    }
    if s.repel_steps > 0 {
        if let Some(id) = vars_tbl.num("VAR_REPEL_STEP_COUNT") {
            let idx = (id - VARS_START) as usize;
            write_u16(&mut sb1, 0x1000 + idx * 2, s.repel_steps.min(u16::MAX as u32) as u16);
        }
    }

    // GameStats (`0x1200..0x1300`, 64 × u32 encrypted with `encryption_key`):
    let mut stats = GameStats::from_saved_pairs(&s.game_stats);
    if s.total_steps > stats.get("GAME_STAT_STEPS") {
        stats.set("GAME_STAT_STEPS", s.total_steps);
    }
    if s.ledges_hopped > stats.get("GAME_STAT_JUMPED_DOWN_LEDGES") {
        stats.set("GAME_STAT_JUMPED_DOWN_LEDGES", s.ledges_hopped);
    }
    for idx in 0..64 {
        let val = game_stats::names()
            .get(idx)
            .map(|n| stats.get(n))
            .unwrap_or(0);
        write_u32(&mut sb1, 0x1200 + idx * 4, val ^ encryption_key);
    }

    if let Some(ref ql) = s.quest_log {
        ql.write_into(&mut sb1[0x1300..0x2CA0]);
    }
    if let Some(hints) = s.easy_chat_profile_native_hints {
        for (i, h) in hints.into_iter().enumerate() {
            write_u16(&mut sb1, 0x2CA0 + i * 2, h.unwrap_or(0xFFFF));
        }
    } else {
        for i in 0..4 {
            write_u16(&mut sb1, 0x2CA0 + i * 2, 0xFFFF);
        }
    }

    // Mail (`0x2CD0..0x2F10`, 16 × 36 B: 34 B NativeMail + 2 B alignment pad):
    let mail_bank = s
        .native_mail
        .clone()
        .unwrap_or_else(NativeMailBank::cleared);
    for (i, rec) in mail_bank.0.iter().enumerate() {
        let off = 0x2CD0 + i * 36;
        sb1[off..off + MAIL_BYTES].copy_from_slice(&rec.0);
    }

    // Four Island Daycare (`0x2F80..0x309C`) + Route 5 Daycare (`0x3C98..0x3D24`):
    let fi0 = encode_daycare_mon_record(
        s.daycare_four_island.as_ref(),
        dex,
        items,
        &s.player_name,
        s.trainer_id,
        s.player_female,
    );
    let fi1 = encode_daycare_mon_record(
        s.daycare2.as_ref(),
        dex,
        items,
        &s.player_name,
        s.trainer_id,
        s.player_female,
    );
    sb1[0x2F80..0x2F80 + 140].copy_from_slice(&fi0);
    sb1[0x2F80 + 140..0x2F80 + 280].copy_from_slice(&fi1);
    write_u16(&mut sb1, 0x3098, s.daycare_breeding.offspring_personality);
    sb1[0x309A] = s.daycare_breeding.step_counter;

    let r5 = encode_daycare_mon_record(
        s.daycare.as_ref(),
        dex,
        items,
        &s.player_name,
        s.trainer_id,
        s.player_female,
    );
    sb1[0x3C98..0x3C98 + 140].copy_from_slice(&r5);

    // Roamer (`0x30D0..0x30EC`, 28 B):
    if let Some(ref rm) = s.roamer {
        let iv_word: u32 = u32::from(rm.ivs[0] & 0x1F)
            | (u32::from(rm.ivs[1] & 0x1F) << 5)
            | (u32::from(rm.ivs[2] & 0x1F) << 10)
            | (u32::from(rm.ivs[3] & 0x1F) << 15)
            | (u32::from(rm.ivs[4] & 0x1F) << 20)
            | (u32::from(rm.ivs[5] & 0x1F) << 25);
        write_u32(&mut sb1, 0x30D0, iv_word);
        write_u32(&mut sb1, 0x30D4, rm.personality.unwrap_or(0));
        write_u16(
            &mut sb1,
            0x30D8,
            dex.native_species_id(&rm.species).unwrap_or(0),
        );
        write_u16(&mut sb1, 0x30DA, rm.hp);
        sb1[0x30DC] = rm.level;
        sb1[0x30DD] = encode_status_u32(rm.status) as u8;
        sb1[0x30E3] = u8::from(rm.active);
    }

    if let Some(ref eb) = s.enigma_berry {
        sb1[0x30EC..0x30EC + ENIGMA_BERRY_BYTES].copy_from_slice(&eb.to_bytes());
    }
    if let Some(ref mg) = s.mystery_gift {
        sb1[0x3120..0x3120 + MYSTERY_GIFT_BYTES].copy_from_slice(&*mg.0);
    }
    if let Some(ref rs) = s.ram_script {
        sb1[0x361C..0x361C + RAM_SCRIPT_BYTES].copy_from_slice(&*rs.0);
    }

    sb1[0x3A18..0x3A4C].copy_from_slice(&seen_bits);
    encode_gen3_text_into(&s.rival_name, 7, &mut sb1[0x3A4C..0x3A54], 0);

    let fc_bank = s.fame_checker.clone().unwrap_or_default();
    for (i, &word) in fc_bank.0.iter().enumerate() {
        write_u16(&mut sb1, 0x3A54 + i * 4, word);
    }

    // `SaveBlock1.registeredTexts[10][21]` (`0x3AD4..0x3BA6`):
    static DEFAULT_REG_TEXTS: std::sync::OnceLock<[String; 10]> = std::sync::OnceLock::new();
    let reg_texts = s
        .union_room_registered_texts
        .as_ref()
        .unwrap_or_else(|| DEFAULT_REG_TEXTS.get_or_init(default_union_room_registered_texts));
    for (i, row) in reg_texts.iter().enumerate() {
        let off = 0x3AD4 + i * 21;
        encode_gen3_text_into(row, 10, &mut sb1[off..off + 21], 0);
    }

    // Trainer Tower (`0x3D34` challengeId + `0x3D38..0x3D68` 4 × 12 B records):
    if let Some(ref tc) = s.tower_challenge {
        sb1[0x3D34] = tc.mode.min(3) as u8;
    }
    for mode in 0..CHALLENGE_MODES {
        let base = 0x3D38 + mode * 12;
        let best = s
            .tower_records
            .iter()
            .find(|(m, _)| *m == mode)
            .map(|(_, t)| *t)
            .unwrap_or(crate::trainer_tower::MAX_TIME);
        let mut flags_byte = 0u8;
        if s.tower_prize_modes.contains(&mode) {
            flags_byte |= 0x02; // receivedPrize
        }
        if let Some(ref tc) = s.tower_challenge.as_ref().filter(|c| c.mode == mode) {
            sb1[base] = tc.floors_cleared;
            sb1[base + 1] = tc.floor;
            if tc.spoke_to_owner {
                flags_byte |= 0x01;
            }
            if tc.received_prize {
                flags_byte |= 0x02;
            }
            if tc.checked_final_time {
                flags_byte |= 0x04;
            }
            if tc.has_lost {
                flags_byte |= 0x10;
            }
            if tc.validated {
                flags_byte |= 0x20;
            }
        }
        write_u32(&mut sb1, base + 4, best ^ encryption_key);
        sb1[base + 8] = flags_byte;
        sb1[base + 9] = s.tower_unk9[mode];
    }
}

/// Populate `out` with the slice `pc_storage[range_start .. range_start + out.len()]`
/// of `PokemonStorage` (`0x83D0` bytes total) without allocating a 33.7 KiB buffer.
pub fn fill_pc_storage_range(s: &SaveState, range_start: usize, out: &mut [u8]) {
    out.fill(0);
    let range_end = (range_start + out.len()).min(PC_STORAGE_SIZE);
    if range_start >= range_end {
        return;
    }
    let write_overlap = |src_off: usize, bytes: &[u8], dst: &mut [u8]| {
        let src_end = src_off + bytes.len();
        let lo = src_off.max(range_start);
        let hi = src_end.min(range_end);
        if lo < hi {
            dst[lo - range_start..hi - range_start].copy_from_slice(&bytes[lo - src_off..hi - src_off]);
        }
    };
    if range_start == 0 {
        out[0] = s.pc_current_box.min((TOTAL_PC_BOXES - 1) as u8);
    }
    let dex = Pokedex::shared();
    let items = ItemDb::shared();
    const DEFAULT_BOX_NAMES: [&str; 14] = [
        "BOX1", "BOX2", "BOX3", "BOX4", "BOX5", "BOX6", "BOX7",
        "BOX8", "BOX9", "BOX10", "BOX11", "BOX12", "BOX13", "BOX14",
    ];
    for box_i in 0..TOTAL_PC_BOXES {
        if let Some(b_ref) = s.pc_boxes.get(box_i) {
            for (slot_i, mon) in b_ref.occupied_slots() {
                if slot_i < PC_BOX_CAPACITY {
                    let cell_off = 4 + (box_i * PC_BOX_CAPACITY + slot_i) * 80;
                    if cell_off + 80 > range_start && cell_off < range_end {
                        let bytes = encode_box_mon(
                            mon,
                            dex,
                            items,
                            &s.player_name,
                            s.trainer_id,
                            s.player_female,
                        );
                        write_overlap(cell_off, &bytes, out);
                    }
                }
            }
            let name_off = 0x8344 + box_i * 9;
            if name_off + 9 > range_start && name_off < range_end {
                let mut name_buf = [0u8; 9];
                encode_gen3_text_into(&b_ref.name, 8, &mut name_buf, 0);
                write_overlap(name_off, &name_buf, out);
            }
            let wp_off = 0x83C2 + box_i;
            write_overlap(wp_off, &[b_ref.wallpaper], out);
        } else {
            let name_off = 0x8344 + box_i * 9;
            if name_off + 9 > range_start && name_off < range_end {
                let mut name_buf = [0u8; 9];
                encode_gen3_text_into(DEFAULT_BOX_NAMES[box_i], 8, &mut name_buf, 0);
                write_overlap(name_off, &name_buf, out);
            }
            let wp_off = 0x83C2 + box_i;
            write_overlap(wp_off, &[(box_i % 4) as u8], out);
        }
    }
}

/// Serialize `SaveState` into raw `(sb2, sb1, pc)` buffers with the given `encryption_key`.
pub fn serialize_blocks(s: &SaveState, encryption_key: u32) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let (sb2, sb1) = serialize_sb2_sb1(s, encryption_key);
    let mut pc = vec![0u8; PC_STORAGE_SIZE];
    fill_pc_storage_range(s, 0, &mut pc);
    (sb2, sb1, pc)
}

/// Write `(sb2, sb1, pc)` and optional Hall of Fame records into a 128 KiB Flash image.
pub fn write_slot_into_image(
    sav: &mut [u8; GBA_SAV_SIZE],
    slot_idx: usize,
    counter: u32,
    rotation_shift: usize,
    sb2: &[u8],
    sb1: &[u8],
    pc: &[u8],
    s: &SaveState,
) {
    let base_sector = (slot_idx % 2) * SECTORS_PER_SLOT;
    for logical_id in 0..SECTORS_PER_SLOT {
        let phys = base_sector + ((logical_id + rotation_shift) % SECTORS_PER_SLOT);
        let sec = &mut sav[phys * SECTOR_SIZE..(phys + 1) * SECTOR_SIZE];
        sec.fill(0);
        let payload_len = SECTOR_PAYLOAD_SIZES[logical_id];
        match logical_id {
            0 => sec[..payload_len].copy_from_slice(&sb2[..payload_len]),
            1..=4 => {
                let off = (logical_id - 1) * SECTOR_CHUNK;
                sec[..payload_len].copy_from_slice(&sb1[off..off + payload_len]);
            }
            5..=13 => {
                let off = (logical_id - 5) * SECTOR_CHUNK;
                sec[..payload_len].copy_from_slice(&pc[off..off + payload_len]);
            }
            _ => unreachable!(),
        }
        let csum = sector_checksum(&sec[..payload_len]);
        write_u16(sec, 0xFF4, logical_id as u16);
        write_u16(sec, 0xFF6, csum);
        write_u32(sec, 0xFF8, SECTOR_SIGNATURE);
        write_u32(sec, 0xFFC, counter);
    }

    // Hall of Fame sectors `28..30` (`50 × 120 = 6000 B`):
    if !s.hall_of_fame.is_empty() || !s.hall_of_fame_records.is_empty() {
        let dex = Pokedex::shared();
        let mut hof_raw = vec![0u8; hall_of_fame::MAX_TEAMS * hall_of_fame::TEAM_BYTES];
        let total_teams = s
            .hall_of_fame
            .len()
            .max(s.hall_of_fame_records.len())
            .min(hall_of_fame::MAX_TEAMS);
        for t_i in 0..total_teams {
            let team = if let Some(Some(native_team)) = s.hall_of_fame_records.get(t_i) {
                *native_team
            } else if let Some(legacy_team) = s.hall_of_fame.get(t_i) {
                let mons: Vec<Mon> = legacy_team
                    .iter()
                    .take(6)
                    .map(|(sp, lv)| Mon::new(dex, sp, *lv, &["TACKLE"]))
                    .collect();
                HallOfFameTeam::from_party(&mons, dex)
            } else {
                HallOfFameTeam::default()
            };
            hof_raw[t_i * hall_of_fame::TEAM_BYTES..(t_i + 1) * hall_of_fame::TEAM_BYTES]
                .copy_from_slice(&team.to_native_bytes());
        }
        for (sec_offset, chunk_range) in [(28usize, 0..0x0F80), (29usize, 0x0F80..6000)] {
            let sec = &mut sav[sec_offset * SECTOR_SIZE..(sec_offset + 1) * SECTOR_SIZE];
            sec.fill(0);
            let slice = &hof_raw[chunk_range];
            sec[..slice.len()].copy_from_slice(slice);
            let hof_csum = sector_checksum(&sec[..0x0F80]);
            write_u16(sec, 0xFF4, hof_csum);
            write_u16(sec, 0xFF6, 0);
            write_u32(sec, 0xFF8, SECTOR_SIGNATURE);
            write_u32(sec, 0xFFC, 0);
        }
    }

    // E-Reader Trainer Tower special sectors `30..32` (`src/cereader_tool.c`, `src/save.c:833-880`):
    if sav.len() >= 32 * SECTOR_SIZE {
        use crate::trainer_tower::ereader::{SEC30_SIZE, SEC31_SIZE, SPECIAL_SECTOR_SENTINEL};
        if let Some(ref tt_set) = s.ereader_trainer_tower {
            let raw = tt_set.as_bytes();
            let sec30 = &mut sav[30 * SECTOR_SIZE..31 * SECTOR_SIZE];
            sec30.fill(0);
            write_u32(sec30, 0, SPECIAL_SECTOR_SENTINEL);
            sec30[4..4 + SEC30_SIZE].copy_from_slice(&raw[..SEC30_SIZE]);
            let sec31 = &mut sav[31 * SECTOR_SIZE..32 * SECTOR_SIZE];
            sec31.fill(0);
            write_u32(sec31, 0, SPECIAL_SECTOR_SENTINEL);
            sec31[4..4 + SEC31_SIZE].copy_from_slice(&raw[SEC30_SIZE..SEC30_SIZE + SEC31_SIZE]);
        } else {
            sav[30 * SECTOR_SIZE..32 * SECTOR_SIZE].fill(0xFF);
        }
    }
}

/// Serialize `SaveState` to a fresh 128 KiB `.sav` (`counter = 1` in Slot 1 `14..28`).
pub fn to_gba_sav_bytes(s: &SaveState) -> [u8; GBA_SAV_SIZE] {
    to_gba_sav_bytes_with_options(s, 1, DEFAULT_ENCRYPTION_KEY, 0)
}

pub fn to_gba_sav_bytes_with_options(
    s: &SaveState,
    counter: u32,
    encryption_key: u32,
    rotation_shift: usize,
) -> [u8; GBA_SAV_SIZE] {
    let mut sav = [0xFFu8; GBA_SAV_SIZE];
    let (sb2, sb1, pc) = serialize_blocks(s, encryption_key);
    let slot_idx = (counter as usize) % 2;
    write_slot_into_image(&mut sav, slot_idx, counter, rotation_shift, &sb2, &sb1, &pc, s);
    sav
}

/// Update an existing 128 KiB `.sav` image by advancing `counter + 1` into the alternating
/// slot while keeping the prior slot intact as backup (exact retail dual-slot wear-leveling).
pub fn write_gba_sav_slot(s: &SaveState, existing: Option<&[u8]>) -> [u8; GBA_SAV_SIZE] {
    let mut sav = [0xFFu8; GBA_SAV_SIZE];
    let mut next_counter = 1u32;
    let mut enc_key = DEFAULT_ENCRYPTION_KEY;
    if let Some(prev) = existing {
        let copy_len = prev.len().min(GBA_SAV_SIZE);
        sav[..copy_len].copy_from_slice(&prev[..copy_len]);
        if let Some((ctr, k)) = peek_active_slot_meta(prev) {
            next_counter = ctr.wrapping_add(1);
            if k != 0 {
                enc_key = k;
            }
        }
    }
    let slot_idx = (next_counter as usize) % 2;
    let (sb2, sb1, pc) = serialize_blocks(s, enc_key);
    write_slot_into_image(&mut sav, slot_idx, next_counter, 0, &sb2, &sb1, &pc, s);
    sav
}

/// Hardware or emulated 128 KiB GBA Flash SRAM interface (`32 × 4,096 B` sectors).
/// Allows bare-metal `firered-gba` to probe, read, and write full BPRE `.sav` images
/// in `< 20 KiB` peak transient RAM without allocating a 128 KiB image buffer.
pub trait FlashMedia {
    fn read_sector(&mut self, phys_sector: usize, out: &mut [u8; SECTOR_SIZE]);
    fn write_sector(&mut self, phys_sector: usize, data: &[u8; SECTOR_SIZE]) -> Result<(), &'static str>;
}

#[derive(Clone, Copy)]
struct FlashSlotMap {
    counter: u32,
    encryption_key: u32,
    logical_to_phys: [u8; SECTORS_PER_SLOT],
}

fn probe_flash_slot<M: FlashMedia>(
    media: &mut M,
    first_sector: usize,
    sec: &mut [u8; SECTOR_SIZE],
) -> Option<FlashSlotMap> {
    let mut found = [u8::MAX; SECTORS_PER_SLOT];
    let mut slot_counter: Option<u32> = None;
    let mut enc_key = DEFAULT_ENCRYPTION_KEY;
    for phys in first_sector..first_sector + SECTORS_PER_SLOT {
        media.read_sector(phys, sec);
        let id = usize::from(read_u16(sec, 0xFF4));
        let csum = read_u16(sec, 0xFF6);
        let sig = read_u32(sec, 0xFF8);
        let ctr = read_u32(sec, 0xFFC);
        if sig != SECTOR_SIGNATURE || id >= SECTORS_PER_SLOT || found[id] != u8::MAX {
            return None;
        }
        if csum != sector_checksum(&sec[..SECTOR_PAYLOAD_SIZES[id]]) {
            return None;
        }
        if let Some(prev) = slot_counter {
            if prev != ctr {
                return None;
            }
        } else {
            slot_counter = Some(ctr);
        }
        if id == 0 {
            enc_key = read_u32(sec, 0xF20);
        }
        found[id] = phys as u8;
    }
    if found.iter().any(|&p| p == u8::MAX) {
        return None;
    }
    Some(FlashSlotMap {
        counter: slot_counter?,
        encryption_key: enc_key,
        logical_to_phys: found,
    })
}

fn pick_active_flash_slot<M: FlashMedia>(
    media: &mut M,
    sec: &mut [u8; SECTOR_SIZE],
) -> Option<FlashSlotMap> {
    let s0 = probe_flash_slot(media, 0, sec);
    let s1 = probe_flash_slot(media, SECTORS_PER_SLOT, sec);
    match (s0, s1) {
        (Some(a), Some(b)) => {
            if is_newer_counter(b.counter, a.counter) {
                Some(b)
            } else {
                Some(a)
            }
        }
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// Fast 4 KiB-scratch check whether `media` contains at least one valid BPRE save slot.
pub fn has_valid_gba_sav<M: FlashMedia>(media: &mut M) -> bool {
    let mut sec = Box::new([0u8; SECTOR_SIZE]);
    pick_active_flash_slot(media, &mut sec).is_some()
}

pub fn has_valid_gba_sav_with_scratch<M: FlashMedia>(media: &mut M, scratch: &mut [u8]) -> bool {
    let sec: &mut [u8; SECTOR_SIZE] = (&mut scratch[..SECTOR_SIZE]).try_into().unwrap();
    pick_active_flash_slot(media, sec).is_some()
}

/// Wipe all 32 Flash sectors to `0xFF` (`ClearSaveData`).
pub fn clear_gba_sav_streaming<M: FlashMedia>(media: &mut M) -> Result<(), String> {
    let mut scratch = vec![0u8; SECTOR_SIZE];
    clear_gba_sav_streaming_with_scratch(media, &mut scratch)
}

pub fn clear_gba_sav_streaming_with_scratch<M: FlashMedia>(
    media: &mut M,
    scratch: &mut [u8],
) -> Result<(), String> {
    let blank: &mut [u8; SECTOR_SIZE] = (&mut scratch[..SECTOR_SIZE]).try_into().unwrap();
    blank.fill(0xFF);
    for phys in 0..32 {
        media.write_sector(phys, blank).map_err(String::from)?;
    }
    Ok(())
}

fn write_hof_sectors_streaming<M: FlashMedia>(
    media: &mut M,
    s: &SaveState,
    sec: &mut [u8; SECTOR_SIZE],
    hof_raw: &mut [u8],
) -> Result<(), String> {
    if s.hall_of_fame.is_empty() && s.hall_of_fame_records.is_empty() {
        return Ok(());
    }
    let dex = Pokedex::shared();
    let total_teams = s
        .hall_of_fame
        .len()
        .max(s.hall_of_fame_records.len())
        .min(hall_of_fame::MAX_TEAMS);
    let hof_len = hall_of_fame::MAX_TEAMS * hall_of_fame::TEAM_BYTES;
    let hof_raw = &mut hof_raw[..hof_len];
    hof_raw.fill(0);
    for t_i in 0..total_teams {
        let team = if let Some(Some(native_team)) = s.hall_of_fame_records.get(t_i) {
            *native_team
        } else if let Some(legacy_team) = s.hall_of_fame.get(t_i) {
            let mons: Vec<Mon> = legacy_team
                .iter()
                .take(6)
                .map(|(sp, lv)| Mon::new(dex, sp, *lv, &["TACKLE"]))
                .collect();
            HallOfFameTeam::from_party(&mons, dex)
        } else {
            HallOfFameTeam::default()
        };
        hof_raw[t_i * hall_of_fame::TEAM_BYTES..(t_i + 1) * hall_of_fame::TEAM_BYTES]
            .copy_from_slice(&team.to_native_bytes());
    }
    for (sec_offset, chunk_range) in [(28usize, 0..0x0F80), (29usize, 0x0F80..6000)] {
        sec.fill(0);
        let slice = &hof_raw[chunk_range];
        sec[..slice.len()].copy_from_slice(slice);
        let hof_csum = sector_checksum(&sec[..0x0F80]);
        write_u16(sec, 0xFF4, hof_csum);
        write_u16(sec, 0xFF6, 0);
        write_u32(sec, 0xFF8, SECTOR_SIGNATURE);
        write_u32(sec, 0xFFC, 0);
        media.write_sector(sec_offset, sec).map_err(String::from)?;
    }
    Ok(())
}

/// Write `SaveState` to 128 KiB Flash using `< 20 KiB` peak RAM (streaming 4 KiB sectors).
pub fn write_gba_sav_streaming<M: FlashMedia>(
    media: &mut M,
    s: &SaveState,
    include_hof: bool,
    overwrite_different_file: bool,
) -> Result<(), String> {
    let mut scratch = vec![0u8; SAV_STREAM_SCRATCH_BYTES];
    write_gba_sav_streaming_with_scratch(media, s, include_hof, overwrite_different_file, &mut scratch)
}

/// Zero-heap variant of [`write_gba_sav_streaming`] using caller-supplied `scratch` (`>= SAV_STREAM_SCRATCH_BYTES`).
pub fn write_gba_sav_streaming_with_scratch<M: FlashMedia>(
    media: &mut M,
    s: &SaveState,
    include_hof: bool,
    overwrite_different_file: bool,
    scratch: &mut [u8],
) -> Result<(), String> {
    let (sec_slice, rest) = scratch.split_at_mut(SECTOR_SIZE);
    let sec: &mut [u8; SECTOR_SIZE] = sec_slice.try_into().unwrap();
    let mut next_counter = 1u32;
    let mut enc_key = DEFAULT_ENCRYPTION_KEY;
    if let Some(prev) = pick_active_flash_slot(media, sec) {
        next_counter = prev.counter.wrapping_add(1);
        if prev.encryption_key != 0 {
            enc_key = prev.encryption_key;
        }
    }
    if overwrite_different_file && !include_hof {
        sec.fill(0xFF);
        media.write_sector(28, sec).map_err(String::from)?;
        media.write_sector(29, sec).map_err(String::from)?;
    }
    let slot_idx = (next_counter as usize) % 2;
    let base_sector = slot_idx * SECTORS_PER_SLOT;
    {
        let (sb2, sb1_rest) = rest.split_at_mut(SB2_SIZE);
        let sb1 = &mut sb1_rest[..SB1_SIZE];
        serialize_sb2_sb1_into(s, enc_key, sb2, sb1);
        for logical_id in 0..=4 {
            let phys = base_sector + logical_id;
            sec.fill(0);
            let payload_len = SECTOR_PAYLOAD_SIZES[logical_id];
            if logical_id == 0 {
                sec[..payload_len].copy_from_slice(&sb2[..payload_len]);
            } else {
                let off = (logical_id - 1) * SECTOR_CHUNK;
                sec[..payload_len].copy_from_slice(&sb1[off..off + payload_len]);
            }
            let csum = sector_checksum(&sec[..payload_len]);
            write_u16(sec, 0xFF4, logical_id as u16);
            write_u16(sec, 0xFF6, csum);
            write_u32(sec, 0xFF8, SECTOR_SIGNATURE);
            write_u32(sec, 0xFFC, next_counter);
            media.write_sector(phys, sec).map_err(String::from)?;
        }
    }

    for logical_id in 5..=13 {
        let phys = base_sector + logical_id;
        sec.fill(0);
        let payload_len = SECTOR_PAYLOAD_SIZES[logical_id];
        let off = (logical_id - 5) * SECTOR_CHUNK;
        fill_pc_storage_range(s, off, &mut sec[..payload_len]);
        let csum = sector_checksum(&sec[..payload_len]);
        write_u16(sec, 0xFF4, logical_id as u16);
        write_u16(sec, 0xFF6, csum);
        write_u32(sec, 0xFF8, SECTOR_SIGNATURE);
        write_u32(sec, 0xFFC, next_counter);
        media.write_sector(phys, sec).map_err(String::from)?;
    }

    if include_hof {
        write_hof_sectors_streaming(media, s, sec, rest)?;
    }

    if let Some(ref tt_set) = s.ereader_trainer_tower {
        use crate::trainer_tower::ereader::{SEC30_SIZE, SEC31_SIZE, SPECIAL_SECTOR_SENTINEL};
        let raw = tt_set.as_bytes();
        sec.fill(0);
        write_u32(sec, 0, SPECIAL_SECTOR_SENTINEL);
        sec[4..4 + SEC30_SIZE].copy_from_slice(&raw[..SEC30_SIZE]);
        media.write_sector(30, sec).map_err(String::from)?;
        sec.fill(0);
        write_u32(sec, 0, SPECIAL_SECTOR_SENTINEL);
        sec[4..4 + SEC31_SIZE].copy_from_slice(&raw[SEC30_SIZE..SEC30_SIZE + SEC31_SIZE]);
        media.write_sector(31, sec).map_err(String::from)?;
    }
    Ok(())
}

fn read_hof_sectors<M: FlashMedia>(
    media: &mut M,
    sec: &mut [u8; SECTOR_SIZE],
) -> Option<(Vec<Vec<(String, u8)>>, Vec<Option<HallOfFameTeam>>)> {
    let dex = Pokedex::shared();
    media.read_sector(28, sec);
    if read_u32(sec, 0xFF8) != SECTOR_SIGNATURE
        || read_u16(sec, 0xFF4) != sector_checksum(&sec[..0x0F80])
    {
        return None;
    }
    let mut hof_raw = Vec::with_capacity(6000);
    hof_raw.extend_from_slice(&sec[..0x0F80]);
    media.read_sector(29, sec);
    if read_u32(sec, 0xFF8) != SECTOR_SIGNATURE
        || read_u16(sec, 0xFF4) != sector_checksum(&sec[..0x0F80])
    {
        return None;
    }
    hof_raw.extend_from_slice(&sec[..2032]);
    let mut hall_of_fame = Vec::new();
    let mut hall_of_fame_records = Vec::new();
    for chunk in hof_raw.chunks_exact(hall_of_fame::TEAM_BYTES) {
        let arr: [u8; hall_of_fame::TEAM_BYTES] = chunk.try_into().unwrap();
        let team = HallOfFameTeam::from_native_bytes(arr);
        if team.mons.iter().any(|m| !m.is_empty()) {
            let legacy_row: Vec<(String, u8)> = team
                .mons
                .iter()
                .filter(|m| !m.is_empty())
                .map(|m| {
                    (
                        m.species_name(dex).unwrap_or_else(|| "NONE".into()),
                        m.level,
                    )
                })
                .collect();
            hall_of_fame.push(legacy_row);
            hall_of_fame_records.push(Some(team));
        }
    }
    Some((hall_of_fame, hall_of_fame_records))
}

#[inline(never)]
pub fn alloc_empty_save_state_shell() -> Box<SaveState> {
    let layout = core::alloc::Layout::new::<SaveState>();
    let p = unsafe { alloc::alloc::alloc(layout) as *mut SaveState };
    if p.is_null() {
        alloc::alloc::handle_alloc_error(layout);
    }
    macro_rules! init {
        ($field:ident, $val:expr) => {
            unsafe { core::ptr::addr_of_mut!((*p).$field).write($val) }
        };
    }
    init!(ereader_trainer, None);
    init!(ereader_trainer_tower, None);
    init!(tower_unk9, [0; 4]);
    init!(enigma_berry, None);
    init!(map, String::new());
    init!(location_warp_id, None);
    init!(x, 0);
    init!(y, 0);
    init!(facing, FACING_DOWN);
    init!(party, Vec::new());
    init!(native_mail, None);
    init!(fame_checker, None);
    init!(mystery_gift, None);
    init!(ram_script, None);
    init!(bag, Bag::starter());
    init!(registered_item, None);
    init!(defeated_trainers, Vec::new());
    init!(badge_flags_independent, true);
    init!(two_island_customers_scripted, true);
    init!(picked_items, Vec::new());
    init!(ledges_hopped, 0);
    init!(money, 0);
    init!(berry_powder, 0);
    init!(berry_pressing_speeds, [0; 4]);
    init!(berry_picking_best, 0);
    init!(pokemon_jump_best, 0);
    init!(game_corner_scores, crate::save::GameCornerScores::default());
    init!(player_name, String::new());
    init!(easy_chat_profile, Vec::new());
    init!(easy_chat_profile_native_hints, None);
    init!(player_female, false);
    init!(rival_name, String::new());
    init!(trainer_id, 0);
    init!(got_bike, false);
    init!(safari_active, false);
    init!(safari_steps, 0);
    init!(coins, 0);
    init!(daycare, None);
    init!(daycare_four_island, None);
    init!(daycare2, None);
    init!(daycare_egg, None);
    init!(daycare_breeding, crate::daycare::BreedingState::default());
    init!(hall_of_fame, Vec::new());
    init!(trainer_card_photo, None);
    init!(hall_of_fame_records, Vec::new());
    init!(dex_seen, Vec::new());
    init!(dex_caught, Vec::new());
    init!(dex_personalities, crate::save::DexPersonalities::default());
    init!(national_dex_magic, None);
    init!(story_flags, Vec::new());
    init!(game_stats, Vec::new());
    init!(flags, Vec::new());
    init!(vars, Vec::new());
    init!(selphy_request_is_native, true);
    init!(repel_steps, 0);
    init!(running_shoes, false);
    init!(start_menu_opened, false);
    init!(flash_active, false);
    init!(flash_level, None);
    init!(text_speed, 1);
    init!(battle_anim, true);
    init!(battle_style_set, false);
    init!(sound_stereo, false);
    init!(button_mode, 0);
    init!(frame_type, 0);
    init!(dynamic_warp_origin, None);
    init!(dynamic_warp_origin_id, None);
    init!(dynamic_warp_dest, None);
    init!(dynamic_warp_dest_id, None);
    init!(boulder_moves, Vec::new());
    init!(object_template_writes, Vec::new());
    init!(object_templates, None);
    init!(saved_bgm, None);
    init!(saved_weather, None);
    init!(map_view, None);
    init!(map_layout_id, None);
    init!(field_objects, None);
    init!(auxiliary_objects, None);
    init!(object_copyable_movements, None);
    init!(quest_log_object_components, None);
    init!(object_animation_pause_backups, None);
    init!(object_jump_landing_disabled, None);
    init!(object_offscreen, None);
    init!(object_invisible, None);
    init!(object_ground, None);
    init!(object_animation_control, None);
    init!(object_coordinates, None);
    init!(quest_log, None);
    init!(smashed_rocks, Vec::new());
    init!(cut_trees, Vec::new());
    init!(pc_mons, Vec::new());
    init!(pc_boxes, Vec::new());
    init!(pc_current_box, 0);
    init!(pc_items, Bag::pc());
    init!(last_heal, None);
    init!(last_heal_id, None);
    init!(last_heal_warp, None);
    init!(continue_game_warp, None);
    init!(continue_game_warp_status, false);
    init!(total_steps, 0);
    init!(play_frames, 0);
    init!(roamer, None);
    init!(vs_seeker_steps, 0);
    init!(trainer_rematches, crate::rematches::TrainerRematches::default());
    init!(vs_seeker_ready_steps, 0);
    init!(rematch_wins, Vec::new());
    init!(escape_warp, None);
    init!(escape_warp_data, None);
    init!(tower_records, Vec::new());
    init!(tower_prize_modes, Vec::new());
    init!(tower_challenge, None);
    init!(link_battle_records, Vec::new());
    init!(union_room_registered_texts, None);
    init!(native_flags_snapshot, None);
    // Zero-stack compile-time exhaustiveness guard:
    fn _assert_exhaustive(s: &SaveState) {
        let SaveState {
            ereader_trainer: _,
            ereader_trainer_tower: _,
            tower_unk9: _,
            enigma_berry: _,
            map: _,
            location_warp_id: _,
            x: _,
            y: _,
            facing: _,
            party: _,
            native_mail: _,
            fame_checker: _,
            mystery_gift: _,
            ram_script: _,
            bag: _,
            registered_item: _,
            defeated_trainers: _,
            badge_flags_independent: _,
            two_island_customers_scripted: _,
            picked_items: _,
            ledges_hopped: _,
            money: _,
            berry_powder: _,
            berry_pressing_speeds: _,
            berry_picking_best: _,
            pokemon_jump_best: _,
            game_corner_scores: _,
            player_name: _,
            easy_chat_profile: _,
            easy_chat_profile_native_hints: _,
            player_female: _,
            rival_name: _,
            trainer_id: _,
            got_bike: _,
            safari_active: _,
            safari_steps: _,
            coins: _,
            daycare: _,
            daycare_four_island: _,
            daycare2: _,
            daycare_egg: _,
            daycare_breeding: _,
            hall_of_fame: _,
            trainer_card_photo: _,
            hall_of_fame_records: _,
            dex_seen: _,
            dex_caught: _,
            dex_personalities: _,
            national_dex_magic: _,
            story_flags: _,
            game_stats: _,
            flags: _,
            vars: _,
            selphy_request_is_native: _,
            repel_steps: _,
            running_shoes: _,
            start_menu_opened: _,
            flash_active: _,
            flash_level: _,
            text_speed: _,
            battle_anim: _,
            battle_style_set: _,
            sound_stereo: _,
            button_mode: _,
            frame_type: _,
            dynamic_warp_origin: _,
            dynamic_warp_origin_id: _,
            dynamic_warp_dest: _,
            dynamic_warp_dest_id: _,
            boulder_moves: _,
            object_template_writes: _,
            object_templates: _,
            saved_bgm: _,
            saved_weather: _,
            map_view: _,
            map_layout_id: _,
            field_objects: _,
            auxiliary_objects: _,
            object_copyable_movements: _,
            quest_log_object_components: _,
            object_animation_pause_backups: _,
            object_jump_landing_disabled: _,
            object_offscreen: _,
            object_invisible: _,
            object_ground: _,
            object_animation_control: _,
            object_coordinates: _,
            quest_log: _,
            smashed_rocks: _,
            cut_trees: _,
            pc_mons: _,
            pc_boxes: _,
            pc_current_box: _,
            pc_items: _,
            last_heal: _,
            last_heal_id: _,
            last_heal_warp: _,
            continue_game_warp: _,
            continue_game_warp_status: _,
            total_steps: _,
            play_frames: _,
            roamer: _,
            vs_seeker_steps: _,
            trainer_rematches: _,
            vs_seeker_ready_steps: _,
            rematch_wins: _,
            escape_warp: _,
            escape_warp_data: _,
            tower_records: _,
            tower_prize_modes: _,
            tower_challenge: _,
            link_battle_records: _,
            union_room_registered_texts: _,
            native_flags_snapshot: _,
        } = s;
    }
    unsafe { Box::from_raw(p) }
}

/// Read ONLY the Hall of Fame sectors (`28..30`) from 128 KiB Flash (`< 10 KiB` peak RAM).
pub fn read_gba_sav_hof_streaming<M: FlashMedia>(media: &mut M) -> Result<SaveState, String> {
    let mut scratch = vec![0u8; SAV_STREAM_SCRATCH_BYTES];
    read_gba_sav_hof_streaming_with_scratch(media, &mut scratch)
}

pub fn read_gba_sav_hof_streaming_with_scratch<M: FlashMedia>(
    media: &mut M,
    scratch: &mut [u8],
) -> Result<SaveState, String> {
    let sec: &mut [u8; SECTOR_SIZE] = (&mut scratch[..SECTOR_SIZE]).try_into().unwrap();
    let (hof, hof_records) = read_hof_sectors(media, sec)
        .ok_or_else(|| String::from("Hall of Fame save is absent"))?;
    let mut state = alloc_empty_save_state_shell();
    state.hall_of_fame = hof;
    state.hall_of_fame_records = hof_records;
    Ok(*state)
}

/// Stream-decode a full `SaveState` from 128 KiB Flash in `< 20 KiB` peak transient RAM
/// (never allocating `sb2 + sb1` at the same time as `PokemonStorage` or a 128 KiB buffer).
pub fn read_gba_sav_streaming<M: FlashMedia>(media: &mut M) -> Option<Result<SaveState, String>> {
    let mut scratch = vec![0u8; SAV_STREAM_SCRATCH_BYTES];
    read_gba_sav_streaming_with_scratch(media, &mut scratch)
}

pub fn read_gba_sav_streaming_with_scratch<M: FlashMedia>(
    media: &mut M,
    scratch: &mut [u8],
) -> Option<Result<SaveState, String>> {
    read_gba_sav_streaming_boxed_with_scratch(media, scratch).map(|r| r.map(|b| *b))
}

#[inline(never)]
pub fn read_gba_sav_streaming_boxed_with_scratch<M: FlashMedia>(
    media: &mut M,
    scratch: &mut [u8],
) -> Option<Result<Box<SaveState>, String>> {
    let (sec_slice, rest) = scratch.split_at_mut(SECTOR_SIZE);
    let mut sec: &mut [u8; SECTOR_SIZE] = sec_slice.try_into().unwrap();
    let Some(slot) = pick_active_flash_slot(media, &mut sec) else {
        // Check if any sector in 0..28 has non-0xFF/non-0x00 data (corrupted vs empty):
        for phys in 0..28 {
            media.read_sector(phys, &mut sec);
            if sec.iter().any(|&b| b != 0xFF && b != 0x00) {
                return Some(Err("Corrupted BPRE Flash save sectors".into()));
            }
        }
        return None;
    };

    // 1. Read SB2 + SB1 (`19.2 KiB` total) into caller scratch (`0 B` heap!).
    let mut state = {
        let (sb2, sb1_rest) = rest.split_at_mut(SB2_SIZE);
        let sb1 = &mut sb1_rest[..SB1_SIZE];
        media.read_sector(usize::from(slot.logical_to_phys[0]), &mut sec);
        sb2.copy_from_slice(&sec[..SB2_SIZE]);
        let mut off = 0usize;
        for id in 1..=4 {
            media.read_sector(usize::from(slot.logical_to_phys[id]), &mut sec);
            let n = SECTOR_PAYLOAD_SIZES[id];
            sb1[off..off + n].copy_from_slice(&sec[..n]);
            off += n;
        }
        match decode_blocks_without_pc(sb2, sb1) {
            Ok(st) => st,
            Err(e) => return Some(Err(e)),
        }
    };

    // 2. Stream sectors `5..=13` (`PokemonStorage`, `0x83D0` bytes) with a tiny 160-byte carry buffer!
    let dex = Pokedex::shared();
    let items = ItemDb::shared();
    let growth_arc = Growth::shared();
    let growth = growth_arc.as_ref();
    let mut pc_current_box = 0u8;
    let mut box_mons: [Vec<Mon>; TOTAL_PC_BOXES] = core::array::from_fn(|_| Vec::new());
    let mut box_pos: [Vec<u8>; TOTAL_PC_BOXES] = core::array::from_fn(|_| Vec::new());
    let mut tail_meta = [0u8; 0x83D0 - 0x8344]; // 140 bytes (`names` + `wallpapers`)
    let mut stream_pos = 0usize;
    let mut carry = [0u8; 80];
    let mut carry_len = 0usize;
    let mut next_mon_idx = 0usize;

    for id in 5..=13 {
        media.read_sector(usize::from(slot.logical_to_phys[id]), &mut sec);
        let payload = &sec[..SECTOR_PAYLOAD_SIZES[id]];
        if id == 5 && !payload.is_empty() {
            pc_current_box = payload[0].min((TOTAL_PC_BOXES - 1) as u8);
        }
        // Copy overlap with `0x8344..0x83D0` (`tail_meta`):
        let chunk_start = stream_pos;
        let chunk_end = stream_pos + payload.len();
        let meta_lo = chunk_start.max(0x8344);
        let meta_hi = chunk_end.min(0x83D0);
        if meta_lo < meta_hi {
            tail_meta[meta_lo - 0x8344..meta_hi - 0x8344]
                .copy_from_slice(&payload[meta_lo - chunk_start..meta_hi - chunk_start]);
        }
        // Stream 420 × 80-byte BoxPokemon records in `0x0004 .. 0x8344`:
        let mon_lo = chunk_start.max(4);
        let mon_hi = chunk_end.min(0x8344);
        if mon_lo < mon_hi {
            let mut slice = &payload[mon_lo - chunk_start..mon_hi - chunk_start];
            if carry_len > 0 {
                let need = 80 - carry_len;
                let take = need.min(slice.len());
                carry[carry_len..carry_len + take].copy_from_slice(&slice[..take]);
                carry_len += take;
                slice = &slice[take..];
                if carry_len == 80 {
                    if let Some(mon) = decode_box_or_party_mon(
                        &carry,
                        dex,
                        items,
                        growth,
                        &state.player_name,
                        state.trainer_id,
                    ) {
                        let box_i = next_mon_idx / PC_BOX_CAPACITY;
                        let slot_i = next_mon_idx % PC_BOX_CAPACITY;
                        box_mons[box_i].push(mon);
                        box_pos[box_i].push(slot_i as u8);
                    }
                    next_mon_idx += 1;
                    carry_len = 0;
                }
            }
            while slice.len() >= 80 && next_mon_idx < TOTAL_PC_BOXES * PC_BOX_CAPACITY {
                let rec = &slice[..80];
                slice = &slice[80..];
                if let Some(mon) = decode_box_or_party_mon(
                    rec,
                    dex,
                    items,
                    growth,
                    &state.player_name,
                    state.trainer_id,
                ) {
                    let box_i = next_mon_idx / PC_BOX_CAPACITY;
                    let slot_i = next_mon_idx % PC_BOX_CAPACITY;
                    box_mons[box_i].push(mon);
                    box_pos[box_i].push(slot_i as u8);
                }
                next_mon_idx += 1;
            }
            if !slice.is_empty() {
                carry[..slice.len()].copy_from_slice(slice);
                carry_len = slice.len();
            }
        }
        stream_pos = chunk_end;
    }

    let mut pc_boxes = Vec::with_capacity(TOTAL_PC_BOXES);
    for (box_i, (mons, slot_positions)) in box_mons.into_iter().zip(box_pos).enumerate() {
        let raw_name = decode_gen3_text(&tail_meta[box_i * 9..(box_i + 1) * 9]);
        let name = if raw_name.is_empty() {
            format!("BOX{}", box_i + 1)
        } else {
            raw_name
        };
        let wallpaper = tail_meta[(0x83C2 - 0x8344) + box_i];
        pc_boxes.push(PcBox {
            name,
            wallpaper,
            mons,
            slot_positions,
        });
    }
    state.pc_current_box = pc_current_box;
    state.pc_boxes = pc_boxes;

    if let Some((hof, hof_records)) = read_hof_sectors(media, &mut sec) {
        state.hall_of_fame = hof;
        state.hall_of_fame_records = hof_records;
    }

    // Sectors 30..32 (`EReaderTrainerTowerSet`):
    {
        use crate::trainer_tower::{
            EReaderTrainerTowerSet,
            ereader::{EREADER_TOWER_SET_BYTES, SEC30_SIZE, SEC31_SIZE, SPECIAL_SECTOR_SENTINEL},
        };
        media.read_sector(30, &mut sec);
        if read_u32(&*sec, 0) == SPECIAL_SECTOR_SENTINEL {
            let mut raw = Vec::with_capacity(EREADER_TOWER_SET_BYTES);
            raw.extend_from_slice(&sec[4..4 + SEC30_SIZE]);
            media.read_sector(31, &mut sec);
            if read_u32(&*sec, 0) == SPECIAL_SECTOR_SENTINEL {
                raw.extend_from_slice(&sec[4..4 + SEC31_SIZE]);
                state.ereader_trainer_tower = EReaderTrainerTowerSet::from_slice(&raw).ok();
            }
        }
    }

    Some(Ok(state))
}

#[inline(never)]
fn fill_decoded_heavy_fields(st: &mut SaveState, sb2: &[u8], sb1: &[u8]) {
    #[inline(never)]
    fn fill_map_view(st: &mut SaveState, sb2: &[u8]) {
        if sb2[0x898..0xA98].iter().any(|&b| b != 0) {
            st.map_view = SavedMapView::from_bytes(&sb2[0x898..0xA98]);
        }
    }
    #[inline(never)]
    fn fill_obj_templates(st: &mut SaveState, sb1: &[u8]) {
        let ot_slice = &sb1[0x08E0..0x08E0 + OBJ_TEMPLATES_BYTES];
        if ot_slice.iter().any(|&b| b != 0) {
            st.object_templates = ObjectTemplates::from_bytes(ot_slice).ok();
        }
    }
    #[inline(never)]
    fn fill_quest_log(st: &mut SaveState, sb1: &[u8]) {
        let ql_slice = &sb1[0x1300..0x2CA0];
        if ql_slice.iter().any(|&b| b != 0) {
            st.quest_log = SavedScenes::from_bytes(ql_slice).ok();
        }
    }
    #[inline(never)]
    fn fill_mystery_gift(st: &mut SaveState, sb1: &[u8]) {
        let slice = &sb1[0x3120..0x3120 + MYSTERY_GIFT_BYTES];
        if slice.iter().any(|&b| b != 0) {
            let mut bank = MysteryGiftSave876::cleared();
            bank.0.copy_from_slice(slice);
            st.mystery_gift = Some(bank);
        }
    }
    #[inline(never)]
    fn fill_ram_script(st: &mut SaveState, sb1: &[u8]) {
        let slice = &sb1[0x361C..0x361C + RAM_SCRIPT_BYTES];
        if slice.iter().any(|&b| b != 0) {
            let mut bank = RamScript1004::cleared();
            bank.0.copy_from_slice(slice);
            st.ram_script = Some(bank);
        }
    }
    fill_map_view(st, sb2);
    fill_obj_templates(st, sb1);
    fill_quest_log(st, sb1);
    fill_mystery_gift(st, sb1);
    fill_ram_script(st, sb1);
}

#[inline(never)]
fn decode_blocks_without_pc(sb2: &[u8], sb1: &[u8]) -> Result<Box<SaveState>, String> {
    let dex = Pokedex::shared();
    let items = ItemDb::shared();
    let growth_arc = Growth::shared();
    let growth = growth_arc.as_ref();

    let encryption_key = read_u32(&sb2, 0xF20);
    let key16 = (encryption_key & 0xFFFF) as u16;

    let player_name = decode_gen3_text(&sb2[0x000..0x008]);
    let player_female = sb2[0x008] != 0;
    let continue_game_warp_status = (sb2[0x009] & 0x80) != 0;
    let trainer_id = read_u32(&sb2, 0x00A);

    let hours = u64::from(read_u16(&sb2, 0x00E));
    let mins = u64::from(sb2[0x010]);
    let secs = u64::from(sb2[0x011]);
    let vblanks = u64::from(sb2[0x012]);
    let play_frames = ((hours * 60 + mins) * 60 + secs) * 60 + vblanks;

    let button_mode = sb2[0x013];
    let opts = read_u16(&sb2, 0x014);
    let text_speed = (opts & 0x07) as u8;
    let frame_type = ((opts >> 3) & 0x1F) as u8;
    let sound_stereo = (opts & (1 << 8)) != 0;
    let battle_style_set = (opts & (1 << 9)) != 0;
    let battle_anim = (opts & (1 << 10)) == 0;

    let national_dex_magic = Some(sb2[0x018 + 0x03]);
    let dex_personalities = DexPersonalities {
        unown: read_u32(&sb2, 0x018 + 0x04),
        spinda: read_u32(&sb2, 0x018 + 0x08),
    };
    let caught_cap: usize = sb2[0x028..0x05C].iter().map(|b| b.count_ones() as usize).sum();
    let seen_cap: usize = sb2[0x05C..0x090].iter().map(|b| b.count_ones() as usize).sum();
    let mut dex_caught = Vec::with_capacity(caught_cap);
    let mut dex_seen = Vec::with_capacity(seen_cap.max(caught_cap));
    for no in 1..=386u16 {
        let idx = (no - 1) as usize;
        let owned = (sb2[0x028 + idx / 8] & (1 << (idx % 8))) != 0;
        let seen = (sb2[0x05C + idx / 8] & (1 << (idx % 8))) != 0;
        if !owned && !seen {
            continue;
        }
        if let Some(sp_name) = dex.national_species_name(no) {
            if owned {
                dex_caught.push(sp_name.to_string());
            }
            dex_seen.push(sp_name.to_string());
        }
    }

    let ereader_slice: [u8; 188] = sb2[0x4A0..0x55C].try_into().unwrap();
    let ereader_trainer = if ereader_slice.iter().any(|&b| b != 0) {
        Some(EReaderTrainer::from_bytes(ereader_slice))
    } else {
        None
    };
    let mut link_battle_records = Vec::new();
    for i in 0..LINK_B_RECORDS_COUNT {
        let off = 0xA98 + i * 16;
        if sb2[off] != EOS {
            let wins = read_u16(&sb2, off + 10);
            let losses = read_u16(&sb2, off + 12);
            let draws = read_u16(&sb2, off + 14);
            if u32::from(wins) + u32::from(losses) + u32::from(draws) > 0 {
                let name = decode_gen3_text(&sb2[off..off + 8]);
                if !name.is_empty() {
                    link_battle_records.push(LinkBattleRecord {
                        name,
                        trainer_id: read_u16(&sb2, off + 8),
                        wins,
                        losses,
                        draws,
                        language: sb2[0xAE8 + i],
                    });
                }
            }
        }
    }
    let berry_pressing_speeds = [
        read_u16(&sb2, 0xAF0),
        read_u16(&sb2, 0xAF2),
        read_u16(&sb2, 0xAF4),
        read_u16(&sb2, 0xAF6),
    ];
    let berry_powder = read_u32(&sb2, 0xAF8) ^ encryption_key;
    let pokemon_jump_best = read_u16(&sb2, 0xB00);
    let berry_picking_best = read_u16(&sb2, 0xB14);
    let game_corner_scores = GameCornerScores {
        excellents_in_row: read_u16(&sb2, 0xB04),
        jump_score: read_u32(&sb2, 0xB0C),
        picking_score: read_u32(&sb2, 0xB10),
        berries_in_row: read_u16(&sb2, 0xB16),
    };

    // ── SaveBlock1 decode ───────────────────────────────────────────────────
    let x = i32::from(read_i16(&sb1, 0x0000));
    let y = i32::from(read_i16(&sb1, 0x0002));
    let map_numeric = (u16::from(sb1[0x0004]) << 8) | u16::from(sb1[0x0005]);
    let map = ROM_MAPS
        .iter()
        .find(|(_, _, id)| *id == map_numeric)
        .map(|(name, _, _)| (*name).to_string())
        .unwrap_or_else(|| "PalletTown".to_string());
    let location_warp_id = Some(sb1[0x0006] as i8);

    // Facing from saved player ObjectEvent[0] (`0x06A0 + 0x18` low nibble: 1=Down,2=Up,3=Left,4=Right).
    let facing = match sb1[0x06A0 + 0x18] & 0x0F {
        2 => FACING_UP,
        3 => FACING_LEFT,
        4 => FACING_RIGHT,
        _ => FACING_DOWN,
    };

    let cw_bytes: [u8; 8] = sb1[0x000C..0x0014].try_into().unwrap();
    let continue_game_warp = if cw_bytes.iter().any(|&b| b != 0) {
        Some(LastHealWarp(cw_bytes))
    } else {
        None
    };

    let dw_bytes: [u8; 8] = sb1[0x0014..0x001C].try_into().unwrap();
    let dw_warp = LastHealWarp(dw_bytes);
    let (dynamic_warp_origin, dynamic_warp_origin_id) = if let Some(dmap) = dw_warp.map() {
        let (dx, dy) = dw_warp.coords();
        (Some((dmap.to_string(), i32::from(dx), i32::from(dy))), Some(dw_warp.warp_id()))
    } else {
        (None, None)
    };

    let lhw = LastHealWarp(sb1[0x001C..0x0024].try_into().unwrap());
    let last_heal = lhw.map().map(|m| {
        let (hx, hy) = lhw.coords();
        (m.to_string(), i32::from(hx), i32::from(hy))
    });
    let last_heal_warp = Some(lhw);

    let ew = EscapeWarp(sb1[0x0024..0x002C].try_into().unwrap());
    let escape_warp = ew.map().map(|m| {
        let (ex, ey) = ew.coords();
        (m.to_string(), i32::from(ex), i32::from(ey))
    });
    let escape_warp_data = Some(ew);

    let saved_bgm_raw = read_u16(&sb1, 0x002C);
    let saved_bgm = (saved_bgm_raw != 0).then_some(saved_bgm_raw);
    let saved_weather = Some(sb1[0x002E]);
    let flash_level = Some(sb1[0x0030]);
    let layout_raw = read_u16(&sb1, 0x0032);
    let map_layout_id = (layout_raw != 0).then_some(layout_raw);

    let party_count = (read_u32(&sb1, 0x0034) as usize).min(6);
    let mut party = Vec::with_capacity(party_count);
    for i in 0..party_count {
        let slice = &sb1[0x0038 + i * 100..0x0038 + (i + 1) * 100];
        if let Some(mon) =
            decode_box_or_party_mon(slice, dex, items, growth, &player_name, trainer_id)
        {
            party.push(mon);
        }
    }

    let money = read_u32(&sb1, 0x0290) ^ encryption_key;
    let coins = u32::from(read_u16(&sb1, 0x0294) ^ key16);
    let reg_id = usize::from(read_u16(&sb1, 0x0296));
    let registered_item = if reg_id == 0 {
        None
    } else {
        items.by_index(reg_id).map(|d| d.name.clone())
    };

    let mut pc_items = Bag::pc();
    for i in 0..PC_ITEMS_COUNT {
        let id = usize::from(read_u16(&sb1, 0x0298 + i * 4));
        let qty = read_u16(&sb1, 0x0298 + i * 4 + 2);
        if id != 0 && qty != 0 {
            if let Some(d) = items.by_index(id) {
                pc_items.slots.push((d.name.clone(), qty));
            }
        }
    }

    let mut bag = Bag {
        slots: Vec::new(),
        kind: BagKind::Field,
        physical_holes: Vec::new(),
    };
    let pockets: [(&str, usize, usize); 5] = [
        ("ITEMS", 0x0310, BAG_ITEMS_COUNT),
        ("KEY_ITEMS", 0x03B8, BAG_KEYITEMS_COUNT),
        ("POKE_BALLS", 0x0430, BAG_POKEBALLS_COUNT),
        ("TM_CASE", 0x0464, BAG_TMHM_COUNT),
        ("BERRY_POUCH", 0x054C, BAG_BERRIES_COUNT),
    ];
    for (pocket_name, base_off, capacity) in pockets {
        let mut decoded_cells: [Option<(&str, u16)>; 64] = [None; 64];
        let mut last_occupied: Option<usize> = None;
        for slot_i in 0..capacity {
            let id = usize::from(read_u16(&sb1, base_off + slot_i * 4));
            let qty = read_u16(&sb1, base_off + slot_i * 4 + 2) ^ key16;
            if id != 0 && qty != 0 {
                if let Some(d) = items.by_index(id) {
                    decoded_cells[slot_i] = Some((d.name.as_str(), qty));
                    last_occupied = Some(slot_i);
                }
            }
        }
        if let Some(last_idx) = last_occupied {
            for (idx, cell) in decoded_cells[..=last_idx].iter().enumerate() {
                if let Some((iname, qty)) = cell {
                    bag.slots.push(((*iname).to_string(), *qty));
                } else {
                    bag.physical_holes.push(BagHole {
                        pocket: pocket_name.to_string(),
                        index: idx,
                    });
                }
            }
        }
    }

    let vs_word = read_u16(&sb1, 0x0638);
    let vs_seeker_steps = u32::from(vs_word & 0xFF);
    let vs_seeker_ready_steps = (vs_word >> 8) as u8;
    let rem_bytes: [u8; 100] = sb1[0x063A..0x069E].try_into().unwrap();
    let trainer_rematches = TrainerRematches::from_bytes(rem_bytes);

    let flag_snap: [u8; 288] = sb1[0x0EE0..0x1000].try_into().unwrap();
    let mut flag_set = FlagSet::new();
    flag_set.restore_native_snapshot(&flag_snap);
    #[cfg(not(target_os = "none"))]
    let (flags, native_flags_snapshot) = (flag_set.saved_names(), None);
    #[cfg(target_os = "none")]
    let (flags, native_flags_snapshot) = (Vec::new(), Some(Box::new(flag_snap)));
    let got_bike = flag_set.get("FLAG_GOT_BICYCLE") == Some(true);
    let running_shoes = flag_set.get("FLAG_SYS_B_DASH") == Some(true);
    let start_menu_opened = flag_set.get("FLAG_OPENED_START_MENU") == Some(true);
    let flash_active = flag_set.get("FLAG_SYS_FLASH_ACTIVE") == Some(true);
    let safari_active = flag_set.get("FLAG_SYS_SAFARI_MODE") == Some(true);
    let mut defeated_trainers: Vec<String> = Vec::new();
    let flags_tbl = crate::flags::Flags::shared();
    for (byte_i, &b) in flag_snap.iter().enumerate() {
        if b == 0 {
            continue;
        }
        for sub in 0..8u16 {
            if (b & (1 << sub)) != 0 {
                let bit = (byte_i as u16) * 8 + sub;
                if let Some(fname) = flags_tbl.name_by_num(bit) {
                    if let Some(rest) = fname.strip_prefix("FLAG_DEFEATED_") {
                        defeated_trainers.push(format!("TRAINER_{rest}"));
                    }
                }
            }
        }
    }

    let vars_tbl = Vars::shared();
    let mut vars = Vec::new();
    let mut repel_steps = 0u32;
    for idx in 0..VARS_COUNT {
        let val = read_u16(&sb1, 0x1000 + idx * 2);
        if val != 0 {
            let id = VARS_START + idx as u16;
            let name = vars_tbl
                .name(id)
                .map(str::to_string)
                .unwrap_or_else(|| format!("VAR_0x{id:04X}"));
            if name == "VAR_REPEL_STEP_COUNT" {
                repel_steps = u32::from(val);
            }
            vars.push((name, val));
        }
    }

    let mut stats = GameStats::new();
    for (idx, &sname) in game_stats::names().iter().enumerate() {
        let val = read_u32(&sb1, 0x1200 + idx * 4) ^ encryption_key;
        if val != 0 {
            stats.set(sname, val);
        }
    }
    let total_steps = stats.get("GAME_STAT_STEPS");
    let ledges_hopped = stats.get("GAME_STAT_JUMPED_DOWN_LEDGES");
    let game_stats_pairs = stats.saved_pairs();

    let ec_words = [
        read_u16(&sb1, 0x2CA0),
        read_u16(&sb1, 0x2CA2),
        read_u16(&sb1, 0x2CA4),
        read_u16(&sb1, 0x2CA6),
    ];
    let easy_chat_profile_native_hints = if ec_words.iter().any(|&w| w != 0 && w != 0xFFFF) {
        Some(ec_words.map(|w| (w != 0 && w != 0xFFFF).then_some(w)))
    } else {
        None
    };

    let mut mail_records = [NativeMail::cleared(); MAIL_SLOTS];
    let mut any_mail_data = false;
    for (i, slot) in mail_records.iter_mut().enumerate() {
        let off = 0x2CD0 + i * 36;
        slot.0.copy_from_slice(&sb1[off..off + MAIL_BYTES]);
        if *slot != NativeMail::cleared() && slot.0.iter().any(|&b| b != 0) {
            any_mail_data = true;
        }
    }
    let native_mail = any_mail_data.then_some(NativeMailBank(mail_records));

    let daycare_four_island = decode_daycare_mon_record(
        &sb1[0x2F80..0x2F80 + 140],
        dex,
        items,
        growth,
        &player_name,
        trainer_id,
    );
    let daycare2 = decode_daycare_mon_record(
        &sb1[0x2F80 + 140..0x2F80 + 280],
        dex,
        items,
        growth,
        &player_name,
        trainer_id,
    );
    let daycare_breeding = BreedingState {
        offspring_personality: read_u16(&sb1, 0x3098),
        step_counter: sb1[0x309A],
    };
    let daycare = decode_daycare_mon_record(
        &sb1[0x3C98..0x3C98 + 140],
        dex,
        items,
        growth,
        &player_name,
        trainer_id,
    );

    let roamer_sp_id = read_u16(&sb1, 0x30D8);
    let roamer = if roamer_sp_id != 0 {
        dex.native_species_name(roamer_sp_id).map(|sp| {
            let iv_w = read_u32(&sb1, 0x30D0);
            RoamerState {
                species: sp.to_string(),
                level: sb1[0x30DC],
                ivs: [
                    (iv_w & 0x1F) as u8,
                    ((iv_w >> 5) & 0x1F) as u8,
                    ((iv_w >> 10) & 0x1F) as u8,
                    ((iv_w >> 15) & 0x1F) as u8,
                    ((iv_w >> 20) & 0x1F) as u8,
                    ((iv_w >> 25) & 0x1F) as u8,
                ],
                hp: read_u16(&sb1, 0x30DA),
                personality: Some(read_u32(&sb1, 0x30D4)),
                status: decode_status_u32(u32::from(sb1[0x30DD])),
                active: sb1[0x30E3] != 0,
                location: "Route1".into(),
                history: Default::default(),
            }
        })
    } else {
        None
    };

    let eb_bytes: [u8; ENIGMA_BERRY_BYTES] = sb1[0x30EC..0x30EC + ENIGMA_BERRY_BYTES]
        .try_into()
        .unwrap();
    let enigma_berry = eb_bytes
        .iter()
        .any(|&b| b != 0)
        .then(|| EnigmaBerry::from_bytes(&eb_bytes));

    let rival_name = decode_gen3_text(&sb1[0x3A4C..0x3A54]);
    let mut fc_words = [0u16; 16];
    for (i, w) in fc_words.iter_mut().enumerate() {
        *w = read_u16(&sb1, 0x3A54 + i * 4);
    }
    let fame_checker = fc_words
        .iter()
        .any(|&w| w != 0)
        .then_some(FameCheckerBank(fc_words));

    let union_room_registered_texts = if sb1[0x3AD4..0x3BA6]
        .iter()
        .any(|&b| b != 0 && b != EOS)
    {
        let decoded: [String; 10] = std::array::from_fn(|i| {
            let off = 0x3AD4 + i * 21;
            decode_gen3_text(&sb1[off..off + 21])
        });
        static DEFAULT_REG_DECODED: std::sync::OnceLock<[String; 10]> = std::sync::OnceLock::new();
        if &decoded == DEFAULT_REG_DECODED.get_or_init(default_union_room_registered_texts) {
            None
        } else {
            Some(decoded)
        }
    } else {
        None
    };

    let mut tower_records = Vec::new();
    let mut tower_prize_modes = Vec::new();
    let mut tower_unk9 = [0u8; 4];
    for mode in 0..CHALLENGE_MODES {
        let base = 0x3D38 + mode * 12;
        let best = read_u32(&sb1, base + 4) ^ encryption_key;
        if best != 0 && best < crate::trainer_tower::MAX_TIME {
            tower_records.push((mode, best));
        }
        let fbyte = sb1[base + 8];
        if (fbyte & 0x02) != 0 {
            tower_prize_modes.push(mode);
        }
        tower_unk9[mode] = sb1[base + 9];
    }

    let mut st = alloc_empty_save_state_shell();
    fill_decoded_heavy_fields(&mut st, sb2, sb1);
    st.ereader_trainer = ereader_trainer;
    st.tower_unk9 = tower_unk9;
    st.enigma_berry = enigma_berry;
    st.map = map;
    st.location_warp_id = location_warp_id;
    st.x = x;
    st.y = y;
    st.facing = facing;
    st.party = party;
    st.native_mail = native_mail;
    st.fame_checker = fame_checker;
    st.bag = bag;
    st.registered_item = registered_item;
    st.defeated_trainers = defeated_trainers;
    st.badge_flags_independent = true;
    st.two_island_customers_scripted = true;
    st.ledges_hopped = ledges_hopped;
    st.money = money;
    st.berry_powder = berry_powder;
    st.berry_pressing_speeds = berry_pressing_speeds;
    st.berry_picking_best = berry_picking_best;
    st.pokemon_jump_best = pokemon_jump_best;
    st.game_corner_scores = game_corner_scores;
    st.player_name = player_name;
    st.easy_chat_profile_native_hints = easy_chat_profile_native_hints;
    st.player_female = player_female;
    st.rival_name = rival_name;
    st.trainer_id = trainer_id;
    st.got_bike = got_bike;
    st.safari_active = safari_active;
    st.coins = coins;
    st.daycare = daycare;
    st.daycare_four_island = daycare_four_island;
    st.daycare2 = daycare2;
    st.daycare_breeding = daycare_breeding;
    st.dex_seen = dex_seen;
    st.dex_caught = dex_caught;
    st.dex_personalities = dex_personalities;
    st.national_dex_magic = national_dex_magic;
    st.game_stats = game_stats_pairs;
    st.flags = flags;
    st.vars = vars;
    st.selphy_request_is_native = true;
    st.repel_steps = repel_steps;
    st.running_shoes = running_shoes;
    st.start_menu_opened = start_menu_opened;
    st.flash_active = flash_active;
    st.flash_level = flash_level;
    st.text_speed = text_speed;
    st.battle_anim = battle_anim;
    st.battle_style_set = battle_style_set;
    st.sound_stereo = sound_stereo;
    st.button_mode = button_mode;
    st.frame_type = frame_type;
    st.dynamic_warp_origin = dynamic_warp_origin;
    st.dynamic_warp_origin_id = dynamic_warp_origin_id;
    st.saved_bgm = saved_bgm;
    st.saved_weather = saved_weather;
    st.map_layout_id = map_layout_id;
    st.pc_items = pc_items;
    st.last_heal = last_heal;
    st.last_heal_warp = last_heal_warp;
    st.continue_game_warp = continue_game_warp;
    st.continue_game_warp_status = continue_game_warp_status;
    st.total_steps = total_steps;
    st.play_frames = play_frames;
    st.roamer = roamer;
    st.vs_seeker_steps = vs_seeker_steps;
    st.trainer_rematches = trainer_rematches;
    st.vs_seeker_ready_steps = vs_seeker_ready_steps;
    st.escape_warp = escape_warp;
    st.escape_warp_data = escape_warp_data;
    st.tower_records = tower_records;
    st.tower_prize_modes = tower_prize_modes;
    st.link_battle_records = link_battle_records;
    st.union_room_registered_texts = union_room_registered_texts;
    st.native_flags_snapshot = native_flags_snapshot;
    Ok(st)
}

/// Deserialize a 128 KiB GBA `.sav` image into `SaveState`.
pub fn from_gba_sav_bytes(sav: &[u8]) -> Result<SaveState, String> {
    let (_counter, _slot_idx, sb2, sb1, pc) = extract_active_blocks(sav)?;
    let mut state = decode_blocks_without_pc(&sb2, &sb1)?;
    let dex = Pokedex::shared();
    let items = ItemDb::shared();
    let growth_arc = Growth::shared();
    let growth = growth_arc.as_ref();

    // ── PokemonStorage decode ───────────────────────────────────────────────
    let pc_current_box = pc[0].min((TOTAL_PC_BOXES - 1) as u8);
    let mut pc_boxes = Vec::with_capacity(TOTAL_PC_BOXES);
    for box_i in 0..TOTAL_PC_BOXES {
        let raw_name = decode_gen3_text(&pc[0x8344 + box_i * 9..0x8344 + (box_i + 1) * 9]);
        let name = if raw_name.is_empty() {
            format!("BOX{}", box_i + 1)
        } else {
            raw_name
        };
        let wallpaper = pc[0x83C2 + box_i];
        let approx_occ = (0..PC_BOX_CAPACITY)
            .filter(|&slot_i| {
                let cell_off = 4 + (box_i * PC_BOX_CAPACITY + slot_i) * 80;
                (pc[cell_off + 0x13] & 0x02) != 0 || pc[cell_off..cell_off + 8].iter().any(|&b| b != 0)
            })
            .count();
        let mut mons = Vec::with_capacity(approx_occ);
        let mut slot_positions = Vec::with_capacity(approx_occ);
        for slot_i in 0..PC_BOX_CAPACITY {
            let cell_off = 4 + (box_i * PC_BOX_CAPACITY + slot_i) * 80;
            if let Some(mon) = decode_box_or_party_mon(
                &pc[cell_off..cell_off + 80],
                dex,
                items,
                growth,
                &state.player_name,
                state.trainer_id,
            ) {
                mons.push(mon);
                slot_positions.push(slot_i as u8);
            }
        }
        pc_boxes.push(PcBox {
            name,
            wallpaper,
            mons,
            slot_positions,
        });
    }
    state.pc_current_box = pc_current_box;
    state.pc_boxes = pc_boxes;

    // ── Hall of Fame sectors `28..30` decode ────────────────────────────────
    if sav.len() >= 30 * SECTOR_SIZE {
        let sec28 = &sav[28 * SECTOR_SIZE..29 * SECTOR_SIZE];
        let sec29 = &sav[29 * SECTOR_SIZE..30 * SECTOR_SIZE];
        let sig28 = read_u32(sec28, 0xFF8);
        let sig29 = read_u32(sec29, 0xFF8);
        if sig28 == SECTOR_SIGNATURE
            && sig29 == SECTOR_SIGNATURE
            && read_u16(sec28, 0xFF4) == sector_checksum(&sec28[..0x0F80])
            && read_u16(sec29, 0xFF4) == sector_checksum(&sec29[..0x0F80])
        {
            let mut hof_raw = Vec::with_capacity(6000);
            hof_raw.extend_from_slice(&sec28[..0x0F80]);
            hof_raw.extend_from_slice(&sec29[..2032]);
            for chunk in hof_raw.chunks_exact(hall_of_fame::TEAM_BYTES) {
                let arr: [u8; hall_of_fame::TEAM_BYTES] = chunk.try_into().unwrap();
                let team = HallOfFameTeam::from_native_bytes(arr);
                if team.mons.iter().any(|m| !m.is_empty()) {
                    let legacy_row: Vec<(String, u8)> = team
                        .mons
                        .iter()
                        .filter(|m| !m.is_empty())
                        .map(|m| {
                            (
                                m.species_name(dex).unwrap_or_else(|| "NONE".into()),
                                m.level,
                            )
                        })
                        .collect();
                    state.hall_of_fame.push(legacy_row);
                    state.hall_of_fame_records.push(Some(team));
                }
            }
        }
    }

    if sav.len() >= 32 * SECTOR_SIZE {
        use crate::trainer_tower::{
            EReaderTrainerTowerSet,
            ereader::{EREADER_TOWER_SET_BYTES, SEC30_SIZE, SEC31_SIZE, SPECIAL_SECTOR_SENTINEL},
        };
        let sec30 = &sav[30 * SECTOR_SIZE..31 * SECTOR_SIZE];
        let sec31 = &sav[31 * SECTOR_SIZE..32 * SECTOR_SIZE];
        if read_u32(sec30, 0) == SPECIAL_SECTOR_SENTINEL
            && read_u32(sec31, 0) == SPECIAL_SECTOR_SENTINEL
        {
            let mut raw = Vec::with_capacity(EREADER_TOWER_SET_BYTES);
            raw.extend_from_slice(&sec30[4..4 + SEC30_SIZE]);
            raw.extend_from_slice(&sec31[4..4 + SEC31_SIZE]);
            state.ereader_trainer_tower = EReaderTrainerTowerSet::from_slice(&raw).ok();
        }
    }

    Ok(*state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_retail_squirrels_sav_and_roundtrips_cleanly() {
        let retail = include_bytes!("../../../assets/1636 - Pokemon Fire Red (U)(Squirrels).sav");
        assert_eq!(retail.len(), GBA_SAV_SIZE);
        let parsed = from_gba_sav_bytes(retail).expect("retail .sav must parse");
        assert_eq!(parsed.map, "PalletTown");
        assert_eq!((parsed.x, parsed.y), (6, 8));
        assert!(!parsed.player_name.is_empty());

        let exported = to_gba_sav_bytes(&parsed);
        let reparsed = from_gba_sav_bytes(&exported).expect("re-exported .sav must parse");
        assert_eq!(reparsed.map, parsed.map);
        assert_eq!((reparsed.x, reparsed.y), (parsed.x, parsed.y));
        assert_eq!(reparsed.player_name, parsed.player_name);
        assert_eq!(reparsed.rival_name, parsed.rival_name);
        assert_eq!(reparsed.trainer_id, parsed.trainer_id);
        assert_eq!(reparsed.money, parsed.money);
    }

    #[test]
    fn dual_slot_counter_rotation_and_corrupted_active_slot_fallback() {
        let retail = include_bytes!("../../../assets/1636 - Pokemon Fire Red (U)(Squirrels).sav");
        let mut s1 = from_gba_sav_bytes(retail).unwrap();
        s1.money = 11_111;
        s1.x = 7;

        // Slot 1 with counter=5 and rotated sector ring shift=9
        let mut img = to_gba_sav_bytes_with_options(&s1, 5, 0x1234_5678, 9);
        assert_eq!(from_gba_sav_bytes(&img).unwrap().money, 11_111);

        // Advance save into alternating Slot 0 (`counter=6`) via `write_gba_sav_slot`
        let mut s2 = s1.clone();
        s2.money = 99_999;
        s2.x = 12;
        img = write_gba_sav_slot(&s2, Some(&img));
        let loaded_latest = from_gba_sav_bytes(&img).unwrap();
        assert_eq!(loaded_latest.money, 99_999);
        assert_eq!(loaded_latest.x, 12);

        // Corrupt one byte in Slot 0's sector 2 -> reader automatically falls back to Slot 1 (`counter=5`)!
        img[2 * SECTOR_SIZE + 16] ^= 0x5A;
        let fallback = from_gba_sav_bytes(&img).unwrap();
        assert_eq!(fallback.money, 11_111);
        assert_eq!(fallback.x, 7);
    }

    #[test]
    fn rich_party_hoenn_pc_boxes_bag_dex_hof_daycare_roamer_roundtrip() {
        let dex = Pokedex::shared();
        let retail = include_bytes!("../../../assets/1636 - Pokemon Fire Red (U)(Squirrels).sav");
        let mut s = from_gba_sav_bytes(retail).unwrap();
        s.player_name = "LEAF".into();
        s.player_female = true;
        s.rival_name = "GARY".into();
        s.trainer_id = 0xCAFE_1234;
        s.money = 765_432;
        s.coins = 4321;
        s.berry_powder = 54_321;
        s.national_dex_magic = Some(0xB9);
        s.dex_personalities = DexPersonalities {
            unown: 0x1122_3344,
            spinda: 0x99AA_BBCC,
        };
        s.dex_caught = vec!["CHARIZARD".into(), "METAGROSS".into(), "SPINDA".into()];
        s.dex_seen = vec![
            "CHARIZARD".into(),
            "METAGROSS".into(),
            "SPINDA".into(),
            "MEWTWO".into(),
        ];

        // Party with Hoenn species (METAGROSS, native ID != national!), nicknames, ribbons, Egg, Fateful Deoxys:
        let mut meta = Mon::new_with_ivs(
            dex,
            "METAGROSS",
            70,
            &["METEOR_MASH", "EARTHQUAKE", "PSYCHIC", "AGILITY"],
            [31, 31, 30, 29, 28, 27],
        );
        meta.nickname = "TITAN".into();
        meta.ot_id = s.trainer_id;
        meta.ot_name = "LEAF".into();
        meta.ot_female = Some(true);
        meta.personality = 0x8765_4321;
        meta.nature = (meta.personality % 25) as u8;
        meta.evs = [252, 252, 6, 0, 0, 0];
        meta.pp_ups = [3, 2, 1, 0];
        meta.held_item = Some("LEFTOVERS".into());
        meta.pokeball = 1; // MASTER_BALL
        meta.pokerus = 0x24;
        meta.champion_ribbon = true;
        meta.ribbons.effort_ribbon = true;
        meta.ribbons.cool_ribbon = 4;
        meta.status = Some(StatusCondition::Paralysis);
        Growth::shared().recalc_stats(&mut meta, dex);
        meta.hp = meta.max_hp - 17;

        let mut egg = Mon::new_with_ivs(dex, "TOGEPI", 5, &["GROWL", "CHARM"], [20; 6]);
        egg.is_egg = true;
        egg.egg_steps = 12;

        let mut deoxys = Mon::new_with_ivs(dex, "DEOXYS", 30, &["PSYCHO_BOOST"], [31; 6]);
        deoxys.modern_fateful_encounter = true;
        deoxys.met_location = Some(200);
        deoxys.met_level = 30;

        s.party = vec![meta, egg, deoxys];

        // Sparse PC box slots across Box 1 and Box 14:
        s.pc_current_box = 13;
        s.pc_boxes = (0..TOTAL_PC_BOXES).map(PcBox::new_default).collect();
        s.pc_boxes[13].name = "LEGENDS".into();
        s.pc_boxes[13].wallpaper = 3;
        let ray = Mon::new_with_ivs(dex, "RAYQUAZA", 70, &["OUTRAGE", "EXTREME_SPEED"], [31; 6]);
        let _ = s.pc_boxes[13].insert_slot(5, ray);
        let mew = Mon::new_with_ivs(dex, "MEW", 30, &["PSYCHIC", "TRANSFORM"], [30; 6]);
        let _ = s.pc_boxes[13].insert_slot(28, mew);

        // Bag across all 5 pockets + PC items + Registered item:
        s.bag = Bag::default();
        s.bag.add("MAX_POTION", 15);
        s.bag.add("BICYCLE", 1);
        s.bag.add("ULTRA_BALL", 42);
        s.bag.add("TM26", 3);
        s.bag.add("LUM_BERRY", 19);
        s.registered_item = Some("BICYCLE".into());
        s.pc_items = Bag::pc();
        s.pc_items.slots.push(("RARE_CANDY".into(), 50));

        // Hall of Fame + Daycare + Roamer + Tower:
        let hof_team = HallOfFameTeam::from_party(&s.party, dex);
        s.hall_of_fame = vec![vec![("METAGROSS".into(), 70)]];
        s.hall_of_fame_records = vec![Some(hof_team)];
        s.daycare = Some(DaycareSlot {
            mon: Mon::new(dex, "PIKACHU", 25, &["THUNDERBOLT"]),
            steps: 1234,
            mail: None,
        });
        s.daycare_breeding = BreedingState {
            offspring_personality: 0xBEEF,
            step_counter: 177,
        };
        s.roamer = Some(RoamerState {
            species: "SUICUNE".into(),
            level: 50,
            ivs: [1, 2, 3, 4, 5, 6],
            hp: 142,
            personality: Some(0xDEAD_BEEF),
            status: Some(StatusCondition::Sleep(3)),
            active: true,
            location: "Route1".into(),
            history: Default::default(),
        });
        s.tower_records = vec![(0, 12_345), (1, 23_456)];
        s.tower_prize_modes = vec![0, 2];

        let raw = to_gba_sav_bytes_with_options(&s, 3, 0xA5A5_5A5A, 4);
        let back = from_gba_sav_bytes(&raw).expect("roundtrip parse");

        assert_eq!(back.player_name, "LEAF");
        assert!(back.player_female);
        assert_eq!(back.rival_name, "GARY");
        assert_eq!(back.trainer_id, 0xCAFE_1234);
        assert_eq!(back.money, 765_432);
        assert_eq!(back.coins, 4321);
        assert_eq!(back.berry_powder, 54_321);
        assert_eq!(back.national_dex_magic, Some(0xB9));
        assert_eq!(back.dex_personalities, s.dex_personalities);
        assert!(back.dex_caught.contains(&"METAGROSS".to_string()));
        assert!(back.dex_seen.contains(&"MEWTWO".to_string()));

        assert_eq!(back.party.len(), 3);
        let m0 = &back.party[0];
        assert_eq!(m0.species, "METAGROSS");
        assert_eq!(m0.nickname, "TITAN");
        assert_eq!(m0.evs, [252, 252, 6, 0, 0, 0]);
        assert_eq!(m0.pp_ups, [3, 2, 1, 0]);
        assert_eq!(m0.held_item.as_deref(), Some("LEFTOVERS"));
        assert_eq!(m0.pokeball, 1);
        assert_eq!(m0.pokerus, 0x24);
        assert!(m0.champion_ribbon && m0.ribbons.effort_ribbon && m0.ribbons.cool_ribbon == 4);
        assert_eq!(m0.status, Some(StatusCondition::Paralysis));
        assert_eq!(m0.hp, s.party[0].hp);

        assert!(back.party[1].is_egg && back.party[1].species == "TOGEPI" && back.party[1].egg_steps == 12);
        assert!(back.party[2].modern_fateful_encounter && back.party[2].species == "DEOXYS");

        assert_eq!(back.pc_current_box, 13);
        assert_eq!(back.pc_boxes[13].name, "LEGENDS");
        assert_eq!(back.pc_boxes[13].wallpaper, 3);
        assert_eq!(back.pc_boxes[13].get_slot(5).unwrap().species, "RAYQUAZA");
        assert!(back.pc_boxes[13].get_slot(6).is_none());
        assert_eq!(back.pc_boxes[13].get_slot(28).unwrap().species, "MEW");

        assert_eq!(back.bag.count("MAX_POTION"), 15);
        assert_eq!(back.bag.count("BICYCLE"), 1);
        assert_eq!(back.bag.count("ULTRA_BALL"), 42);
        assert_eq!(back.bag.count("TM26"), 3);
        assert_eq!(back.bag.count("LUM_BERRY"), 19);
        assert_eq!(back.registered_item.as_deref(), Some("BICYCLE"));
        assert_eq!(back.pc_items.count("RARE_CANDY"), 50);

        assert_eq!(back.hall_of_fame_records.len(), 1);
        assert_eq!(back.daycare.as_ref().unwrap().mon.species, "PIKACHU");
        assert_eq!(back.daycare.as_ref().unwrap().steps, 1234);
        assert_eq!(back.daycare_breeding.offspring_personality, 0xBEEF);
        assert_eq!(back.roamer.as_ref().unwrap().species, "SUICUNE");
        assert_eq!(back.roamer.as_ref().unwrap().hp, 142);
        assert_eq!(back.tower_records, vec![(0, 12_345), (1, 23_456)]);
        assert_eq!(back.tower_prize_modes, vec![0, 2]);
    }

    #[test]
    fn gba_sav_link_battle_records_eos_and_registered_texts_roundtrip_match_bpre() {
        use crate::save::{default_union_room_registered_texts, LinkBattleRecord};
        let retail = include_bytes!("../../../assets/1636 - Pokemon Fire Red (U)(Squirrels).sav");
        let mut s = from_gba_sav_bytes(retail).unwrap();
        s.link_battle_records.clear();
        s.union_room_registered_texts = None;

        // 1. Empty `link_battle_records` MUST write `0xFF` (`EOS`) at `sb2[0xA98 + i * 16]`,
        //    NOT `0x00` (`CHAR_SPACE`)!
        let raw_empty = to_gba_sav_bytes(&s);
        let (_, _, sb2_empty, _, _) = extract_active_blocks(&raw_empty).unwrap();
        for i in 0..5 {
            let off = 0xA98 + i * 16;
            assert_eq!(sb2_empty[off], 0xFF, "slot {i} byte 0 must be EOS (0xFF)");
            assert_eq!(&sb2_empty[off + 1..off + 16], &[0u8; 15]);
        }
        let back_empty = from_gba_sav_bytes(&raw_empty).unwrap();
        assert!(back_empty.link_battle_records.is_empty());

        // 2. Populated 5-slot `link_battle_records` + custom `registeredTexts` with emojis round-trip!
        s.link_battle_records = vec![
            LinkBattleRecord { name: "BLUE".into(), trainer_id: 0x1234, wins: 120, losses: 5, draws: 2, language: 2 },
            LinkBattleRecord { name: "MISTY".into(), trainer_id: 0x5678, wins: 40, losses: 10, draws: 0, language: 2 },
            LinkBattleRecord { name: "BROCK".into(), trainer_id: 0x9ABC, wins: 15, losses: 3, draws: 1, language: 1 },
        ];
        let mut reg = default_union_room_registered_texts();
        reg[0] = "GG! 😊⚡".into();
        reg[9] = "BYE! ♥♪".into();
        s.union_room_registered_texts = Some(reg.clone());

        let raw_pop = to_gba_sav_bytes(&s);
        let (_, _, sb2_pop, _, _) = extract_active_blocks(&raw_pop).unwrap();
        assert_ne!(sb2_pop[0xA98], 0xFF);
        assert_eq!(sb2_pop[0xA98 + 3 * 16], 0xFF, "slot 3 remains EOS");
        assert_eq!(sb2_pop[0xA98 + 4 * 16], 0xFF, "slot 4 remains EOS");
        assert_eq!(sb2_pop[0xAE8 + 2], 1, "language preserved in sb2[0xAE8 + i]");

        let back_pop = from_gba_sav_bytes(&raw_pop).unwrap();
        assert_eq!(back_pop.link_battle_records, s.link_battle_records);
        assert_eq!(back_pop.union_room_registered_texts, Some(reg));
    }

    #[test]
    fn flash_media_streaming_matches_full_image_roundtrip_and_dual_slot_alternation() {
        struct MemFlash(Box<[u8; GBA_SAV_SIZE]>);
        impl FlashMedia for MemFlash {
            fn read_sector(&mut self, phys: usize, out: &mut [u8; SECTOR_SIZE]) {
                out.copy_from_slice(&self.0[phys * SECTOR_SIZE..(phys + 1) * SECTOR_SIZE]);
            }
            fn write_sector(&mut self, phys: usize, data: &[u8; SECTOR_SIZE]) -> Result<(), &'static str> {
                self.0[phys * SECTOR_SIZE..(phys + 1) * SECTOR_SIZE].copy_from_slice(data);
                Ok(())
            }
        }

        let mut flash = MemFlash(Box::new([0xFFu8; GBA_SAV_SIZE]));
        assert!(!has_valid_gba_sav(&mut flash));
        assert!(read_gba_sav_streaming(&mut flash).is_none());

        let retail = include_bytes!("../../../assets/1636 - Pokemon Fire Red (U)(Squirrels).sav");
        flash.0.copy_from_slice(retail);
        assert!(has_valid_gba_sav(&mut flash));
        let mut s = read_gba_sav_streaming(&mut flash).unwrap().unwrap();
        let expected = from_gba_sav_bytes(retail).unwrap();
        assert_eq!(s.to_json(), expected.to_json());

        // Populate PC boxes across sector boundaries + Hall of Fame, then stream-write twice!
        let dex = Pokedex::shared();
        s.pc_boxes[0].insert_slot(29, Mon::new(dex, "CHARIZARD", 55, &["FLAMETHROWER"])).unwrap();
        s.pc_boxes[1].insert_slot(18, Mon::new(dex, "BLASTOISE", 52, &["SURF"])).unwrap();
        s.pc_boxes[13].insert_slot(29, Mon::new(dex, "VENUSAUR", 50, &["SOLAR_BEAM"])).unwrap();
        let hof_team = HallOfFameTeam::from_party(&[Mon::new(dex, "PIKACHU", 60, &["THUNDERBOLT"])], dex);
        s.hall_of_fame_records = vec![Some(hof_team)];

        let mut fresh_flash = MemFlash(Box::new([0xFFu8; GBA_SAV_SIZE]));
        write_gba_sav_streaming(&mut fresh_flash, &s, true, false).unwrap();
        let full_expected = to_gba_sav_bytes(&s);
        assert_eq!(&fresh_flash.0[..], &full_expected[..]);

        let hof_only = read_gba_sav_hof_streaming(&mut fresh_flash).unwrap();
        assert_eq!(hof_only.hall_of_fame_records, vec![Some(hof_team)]);

        s.x = 12;
        s.y = 14;
        write_gba_sav_streaming(&mut fresh_flash, &s, false, false).unwrap();
        let reloaded = read_gba_sav_streaming(&mut fresh_flash).unwrap().unwrap();
        assert_eq!((reloaded.x, reloaded.y), (12, 14));
        assert_eq!(reloaded.pc_boxes[1].get_slot(18).unwrap().species, "BLASTOISE");
        assert_eq!(reloaded.hall_of_fame_records, vec![Some(hof_team)]);

        clear_gba_sav_streaming(&mut fresh_flash).unwrap();
        assert!(!has_valid_gba_sav(&mut fresh_flash));
    }
}
