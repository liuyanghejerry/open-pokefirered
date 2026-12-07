//! Persistent `HallofFameTeam` data (hall_of_fame.c), independent of its UI.
//! Native names retain ten bytes. Capturing today's decoded JSON names uses
//! EOS padding; it cannot recover historical bytes after the visible EOS.

use crate::{Mon, Pokedex};
use serde::{Deserialize, Serialize};

pub const MAX_TEAMS: usize = 50;
pub const PARTY_SIZE: usize = 6;
pub const MON_BYTES: usize = 20;
pub const TEAM_BYTES: usize = PARTY_SIZE * MON_BYTES;
const EOS: u8 = 0xff;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HallOfFameMon {
    pub species: u16,
    pub ot_id: u32,
    pub personality: u32,
    pub level: u8,
    pub nickname: [u8; 10],
}

impl HallOfFameMon {
    // InitMonData explicitly clears empty slots; AllocZeroed supplies the
    // bytes beyond the first nickname EOS.
    pub const EMPTY: Self = Self {
        species: 0, ot_id: 0, personality: 0, level: 0,
        nickname: [EOS, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    };

    pub fn from_mon(mon: &Mon, dex: &Pokedex) -> Self {
        if mon.species.is_empty() || mon.species == "NONE" {
            return Self::EMPTY;
        }
        Self {
            species: dex.native_species_id(mon.species_or_egg()).unwrap_or(0) & 0x1ff,
            ot_id: mon.ot_id,
            personality: mon.personality,
            level: mon.level & 0x7f,
            nickname: encode_nickname(mon),
        }
    }

    pub fn is_empty(&self) -> bool { self.species == 0 }

    pub fn is_shiny(&self) -> bool {
        let value = self.ot_id ^ self.personality;
        ((value >> 16) ^ (value & 0xffff)) < 8
    }

    /// Use the existing native SPECIES table, not national dex numbering.
    pub fn species_name(&self, dex: &Pokedex) -> Option<String> {
        if self.species == 0 { return Some("NONE".into()); }
        if dex.native_species_id("EGG") == Some(self.species) { return Some("EGG".into()); }
        dex.species_names().into_iter()
            .find(|name| dex.native_species_id(name) == Some(self.species))
    }

    pub fn nickname_text(&self) -> String { decode_nickname(&self.nickname) }

    /// GBA little-endian twenty-byte record, including the two bitfields.
    pub fn to_native_bytes(&self) -> [u8; MON_BYTES] {
        let mut out = [0; MON_BYTES];
        out[..4].copy_from_slice(&self.ot_id.to_le_bytes());
        out[4..8].copy_from_slice(&self.personality.to_le_bytes());
        let species_level = (self.species & 0x1ff) | ((u16::from(self.level) & 0x7f) << 9);
        out[8..10].copy_from_slice(&species_level.to_le_bytes());
        out[10..].copy_from_slice(&self.nickname);
        out
    }

    pub fn from_native_bytes(bytes: [u8; MON_BYTES]) -> Self {
        let packed = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
        Self {
            species: packed & 0x1ff,
            level: (packed >> 9) as u8,
            ot_id: u32::from_le_bytes(bytes[..4].try_into().unwrap()),
            personality: u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            nickname: bytes[10..].try_into().unwrap(),
        }
    }
}

impl Default for HallOfFameMon {
    fn default() -> Self { Self::EMPTY }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HallOfFameTeam {
    pub mons: [HallOfFameMon; PARTY_SIZE],
}

impl HallOfFameTeam {
    pub fn from_party(party: &[Mon], dex: &Pokedex) -> Self {
        Self { mons: std::array::from_fn(|i|
            party.get(i).map(|mon| HallOfFameMon::from_mon(mon, dex)).unwrap_or_default()) }
    }

    pub fn to_native_bytes(&self) -> [u8; TEAM_BYTES] {
        let mut out = [0; TEAM_BYTES];
        for (i, mon) in self.mons.iter().enumerate() {
            out[i * MON_BYTES..(i + 1) * MON_BYTES].copy_from_slice(&mon.to_native_bytes());
        }
        out
    }

    pub fn from_native_bytes(bytes: [u8; TEAM_BYTES]) -> Self {
        Self { mons: std::array::from_fn(|i|
            HallOfFameMon::from_native_bytes(bytes[i * MON_BYTES..(i + 1) * MON_BYTES].try_into().unwrap())) }
    }
}

impl Default for HallOfFameTeam {
    fn default() -> Self { Self { mons: [HallOfFameMon::EMPTY; PARTY_SIZE] } }
}

/// Append once at InitTeamSaveData, not once per write/retry callback. Legacy
/// identities are unknown (`None`); loading never fabricates them or truncates
/// an old unbounded history. An actual new induction applies the native cap.
pub fn append_record(
    legacy: &mut Vec<Vec<(String, u8)>>,
    records: &mut Vec<Option<HallOfFameTeam>>,
    team: HallOfFameTeam,
) {
    records.truncate(legacy.len());
    records.resize(legacy.len(), None);
    let dex = Pokedex::shared();
    legacy.push(team.mons.iter().filter(|mon| !mon.is_empty())
        .map(|mon| (mon.species_name(dex).unwrap_or_else(|| "NONE".into()), mon.level)).collect());
    records.push(Some(team));
    let old = legacy.len().saturating_sub(MAX_TEAMS);
    if old != 0 {
        legacy.drain(..old);
        records.drain(..old);
    }
}

#[cfg(not(target_os = "none"))]
pub(crate) fn gen3_decode_luts() -> &'static ([char; 256], [char; 256]) {
    static LUTS: std::sync::OnceLock<([char; 256], [char; 256])> = std::sync::OnceLock::new();
    LUTS.get_or_init(|| {
        let mut eng = ['?'; 256];
        let mut jpn = ['?'; 256];
        for b in 0u8..=255 {
            let matching = |ch: char| crate::font::LatinFont::code_char(ch) == Some(u16::from(b));
            if let Some(ch) = (' '..='~').find(|&ch| matching(ch)).or_else(|| {
                crate::font_gen::CHAR_TO_CODE
                    .iter()
                    .find(|(ch, code)| *code == u16::from(b) && !('\u{3040}'..='\u{30ff}').contains(ch))
                    .map(|(ch, _)| *ch)
            }) {
                eng[b as usize] = ch;
            }
            if let Some(ch) = crate::font_gen::CHAR_TO_CODE
                .iter()
                .find(|(ch, code)| *code == u16::from(b) && ('\u{3040}'..='\u{30ff}').contains(ch))
                .map(|(ch, _)| *ch)
            {
                jpn[b as usize] = ch;
            }
        }
        (eng, jpn)
    })
}

#[cfg(target_os = "none")]
fn decode_gen3_byte_rom(b: u8, japanese: bool) -> char {
    if japanese {
        crate::font_gen::CHAR_TO_CODE
            .iter()
            .find(|(ch, code)| *code == u16::from(b) && ('\u{3040}'..='\u{30ff}').contains(ch))
            .map(|(ch, _)| *ch)
            .unwrap_or('?')
    } else {
        let matching = |ch: char| crate::font::LatinFont::code_char(ch) == Some(u16::from(b));
        (' '..='~')
            .find(|&ch| matching(ch))
            .or_else(|| {
                crate::font_gen::CHAR_TO_CODE
                    .iter()
                    .find(|(ch, code)| *code == u16::from(b) && !('\u{3040}'..='\u{30ff}').contains(ch))
                    .map(|(ch, _)| *ch)
            })
            .unwrap_or('?')
    }
}

#[inline]
pub(crate) fn decode_gen3_byte(b: u8, japanese: bool) -> char {
    #[cfg(not(target_os = "none"))]
    {
        let (eng, jpn) = gen3_decode_luts();
        if japanese { jpn[b as usize] } else { eng[b as usize] }
    }
    #[cfg(target_os = "none")]
    {
        decode_gen3_byte_rom(b, japanese)
    }
}

/// Get(Box)MonData(NICKNAME): bad/normal egg text precedes language handling;
/// a Japanese normal name has JPN, at most six glyphs, then ENG controls.
pub fn encode_nickname(mon: &Mon) -> [u8; 10] {
    let mut out = [EOS; 10];
    let japanese = !mon.is_egg && !mon.is_bad_egg && mon.language == 1;
    let mut n = 0usize;
    let mut push = |b: u8| {
        if n < 10 {
            out[n] = b;
            n += 1;
        }
    };
    if japanese {
        push(0xfc);
        push(0x15);
    }
    let limit = if japanese { 6 } else { 10 };
    for ch in mon.display_name().chars().take(limit) {
        // English naming-flow output uses the existing source charmap. An
        // unsupported imported Unicode glyph is represented by its '?' glyph.
        push(
            crate::font::LatinFont::code_char(ch)
                .and_then(|code| u8::try_from(code).ok())
                .unwrap_or(0xac),
        );
    }
    if japanese {
        push(0xfc);
        push(0x16);
    }
    out
}

fn decode_nickname_chars(bytes: &[u8; 10]) -> ([char; 10], usize) {
    #[cfg(not(target_os = "none"))]
    let (eng, jpn) = gen3_decode_luts();
    let mut out = ['\0'; 10];
    let mut len = 0usize;
    let mut japanese = false;
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == EOS {
            break;
        }
        if byte == 0xfc && i + 1 < bytes.len() {
            match bytes[i + 1] {
                0x15 => japanese = true,
                0x16 => japanese = false,
                _ => {}
            }
            i += 2;
            continue;
        }
        #[cfg(not(target_os = "none"))]
        {
            out[len] = if japanese {
                jpn[byte as usize]
            } else {
                eng[byte as usize]
            };
        }
        #[cfg(target_os = "none")]
        {
            out[len] = decode_gen3_byte_rom(byte, japanese);
        }
        len += 1;
        i += 1;
    }
    (out, len)
}

pub fn decode_nickname(bytes: &[u8; 10]) -> String {
    let (chars, len) = decode_nickname_chars(bytes);
    let mut out = String::with_capacity(len);
    for &ch in &chars[..len] {
        out.push(ch);
    }
    out
}

/// Zero-allocation check for un-nicknamed Pokémon: allocates `String` only when
/// the decoded nickname differs from both `default_label` and `species_name`.
pub(crate) fn decode_custom_nickname(
    bytes: &[u8; 10],
    species_name: &str,
    default_label: &str,
) -> Option<String> {
    let (chars, len) = decode_nickname_chars(bytes);
    let slice = &chars[..len];
    let eq_str = |s: &str| {
        let mut it = s.chars();
        for &c in slice {
            if it.next() != Some(c) {
                return false;
            }
        }
        it.next().is_none()
    };
    if eq_str(default_label) || eq_str(species_name) {
        return None;
    }
    let mut out = String::with_capacity(len);
    for &ch in slice {
        out.push(ch);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hall_of_fame_capture_keeps_full_identity_egg_getters_and_native_ids() {
        let dex = Pokedex::load();
        let mut mon = Mon::new(&dex, "SPINDA", 77, &["TACKLE"]);
        mon.ot_id = 0x1234_5678; mon.personality = 0x89ab_cdef;
        mon.nickname = "SPOTé♀".into();
        let mut egg = mon.clone(); egg.is_egg = true;
        let mut bad = mon.clone(); bad.is_bad_egg = true;
        let before = [mon.clone(), egg.clone(), bad.clone()];
        let team = HallOfFameTeam::from_party(&before, &dex);
        assert_eq!(team.mons[0].species, dex.native_species_id("SPINDA").unwrap());
        assert_ne!(team.mons[0].species, dex.national_no("SPINDA").unwrap());
        assert_eq!((team.mons[0].ot_id, team.mons[0].personality, team.mons[0].level),
            (mon.ot_id, mon.personality, 77));
        assert_eq!(team.mons[0].nickname_text(), "SPOTé♀");
        for i in [1, 2] { assert_eq!(team.mons[i].species, 412); }
        assert_eq!(team.mons[1].nickname_text(), "EGG");
        assert_eq!(team.mons[2].nickname_text(), "Bad EGG");
        assert_eq!(team.mons[3], HallOfFameMon::EMPTY);
        assert_eq!(before, [mon, egg, bad]);
    }

    #[test]
    fn hall_of_fame_nickname_limits_and_japanese_control_bytes_match_getter_shape() {
        let dex = Pokedex::load();
        let mut mon = Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH"]);
        mon.nickname = "ABCDEFGHIJK".into();
        assert_eq!(decode_nickname(&encode_nickname(&mon)), "ABCDEFGHIJ");
        mon.nickname = "タマゴタマゴタ".into(); mon.language = 1;
        let bytes = encode_nickname(&mon);
        assert_eq!(&bytes[..2], &[0xfc, 0x15]);
        assert_eq!(&bytes[8..], &[0xfc, 0x16]);
        assert_eq!(decode_nickname(&bytes), "タマゴタマゴ");
        mon.is_egg = true;
        assert_eq!(decode_nickname(&encode_nickname(&mon)), "EGG");
    }

    #[test]
    fn hall_of_fame_native_twenty_byte_record_preserves_all_bitfields_and_name_bytes() {
        for species in 0..512 {
            for level in [0, 1, 100, 127] {
                let mon = HallOfFameMon { species, level, ot_id: 0x7856_3412,
                    personality: 0xf0de_bc9a, nickname: [0, 255, 1, 2, 3, 4, 5, 6, 7, 254] };
                let bytes = mon.to_native_bytes();
                assert_eq!(&bytes[..8], &[0x12,0x34,0x56,0x78,0x9a,0xbc,0xde,0xf0]);
                assert_eq!(u16::from_le_bytes([bytes[8],bytes[9]]), species | (u16::from(level) << 9));
                assert_eq!(HallOfFameMon::from_native_bytes(bytes), mon);
                let team = HallOfFameTeam { mons: [mon; 6] };
                assert_eq!(HallOfFameTeam::from_native_bytes(team.to_native_bytes()), team);
            }
        }
    }

    #[test]
    fn hall_of_fame_history_rolls_both_owners_at_fifty_and_retains_unknown_legacy_slots() {
        let dex = Pokedex::load();
        let mut legacy = (0..73).map(|i| vec![(format!("OLD{i}"), i as u8)]).collect::<Vec<_>>();
        let mut records = Vec::new();
        let mut mon = Mon::new(&dex, "CHARMANDER", 55, &["SCRATCH"]);
        for i in 0..55u32 {
            mon.personality = i;
            append_record(&mut legacy, &mut records, HallOfFameTeam::from_party(&[mon.clone()], &dex));
            assert_eq!(legacy.len(), 50); assert_eq!(records.len(), 50);
            if i == 0 {
                assert_eq!(legacy[0][0].0, "OLD24");
                assert!(records[..49].iter().all(Option::is_none));
            }
        }
        assert_eq!(records[0].unwrap().mons[0].personality, 5);
        assert_eq!(records[49].unwrap().mons[0].personality, 54);
        assert_eq!(legacy[49], vec![("CHARMANDER".into(), 55)]);
    }

    #[test]
    fn hall_of_fame_shiny_uses_record_owner_and_personality_words() {
        let mut mon = HallOfFameMon::EMPTY; mon.ot_id = 0x1234_5678;
        for shiny in 0..16 {
            mon.personality = mon.ot_id ^ shiny;
            assert_eq!(mon.is_shiny(), shiny < 8);
        }
    }
}
