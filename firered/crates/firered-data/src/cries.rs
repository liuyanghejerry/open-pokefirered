//! Pokémon cries (M529): the roster's DPCM samples plus the `PlayCryInternal`
//! mode table.
//!
//! A cry is one sample, not a sequence: `sound/cry_tables.inc` maps each
//! species to `Cry_<Species>` (`sound/direct_sound_samples/cries/*.bin`,
//! 8-bit mono 10512 Hz) and `PlayCryInternal` (src/sound.c:374-482) plays it
//! through m4a's cry player with the mode's pitch/length/release/chorus
//! settings. `cries_gen.rs` embeds the rendered roster (the species the
//! port's own data uses — see `assets/cries/index.json` for the count of the
//! full 388-sample table), and [`CryMode`] is the mode table itself, so a
//! call site says *what* the ROM says (`PlayCry_ByMode(species, pan, mode)`)
//! and the mixer applies the rest.

use crate::cries_gen::CRY_FILES;

/// One species' rendered cry: the sample as the ROM ships it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cry {
    pub species: &'static str,
    /// The sample's index in `gCryTable` — what `PlayCryInternal` ends up
    /// indexing after `species--` and `SpeciesToCryId` (src/sound.c:384-476,
    /// src/pokemon.c:5234).
    pub cry_id: u16,
    /// The sample rate the GBA plays cries at (10512 Hz).
    pub rate: u32,
    pub frames: u32,
    pub bytes: u32,
    pub wav: &'static [u8],
}

/// Borrowed playback data from either the compiled table or an owned draft.
/// `cache_key` identifies an owned buffer for its lifetime; native callers may
/// continue to cache by the compiled cry id.
#[derive(Debug,Clone,Copy)]
pub struct CryView<'a> {
    pub species:&'a str,
    pub cry_id:u16,
    pub rate:u32,
    pub frames:u32,
    pub wav:&'a [u8],
    pub cache_key:Option<&'a str>,
}
impl CryView<'_> {
    pub fn seconds(&self)->f32{self.frames as f32/self.rate as f32}
}

impl Cry {
    pub fn view(&self)->CryView<'_>{CryView{species:self.species,cry_id:self.cry_id,rate:self.rate,frames:self.frames,wav:self.wav,cache_key:None}}
    pub fn seconds(&self) -> f32 {
        self.frames as f32 / self.rate as f32
    }
}

/// Every rendered cry, in dex order.
pub fn cries() -> &'static [Cry] {
    // The generated table is the same shape as `Cry`, so it is re-exposed
    // directly (no copy, no parsing).
    unsafe { std::mem::transmute::<&'static [crate::cries_gen::CryFile], &'static [Cry]>(CRY_FILES) }
}

fn authored_cries()->&'static [Cry]{
    static CRIES:std::sync::OnceLock<Vec<Cry>>=std::sync::OnceLock::new();
    CRIES.get_or_init(||crate::sfx::authored_effects().iter().filter_map(|sound|{
        Some(Cry{species:sound.name.as_str(),cry_id:sound.id,rate:sound.rate,frames:sound.samples,bytes:sound.bytes,wav:crate::sfx::wav(&sound.label)?})
    }).collect())
}

/// One species' cry by name (the dex name, e.g. `"CHARMANDER"`).
pub fn cry(species: &str) -> Option<&'static Cry> {
    let species=crate::studio_species::cry_source(species);
    let species=crate::Pokedex::shared().species(species).and_then(|s|s.cry.as_deref()).unwrap_or(species);
    crate::studio_audio::cries().iter().chain(cries()).chain(authored_cries()).find(|c| c.species == species)
}

pub fn cry_of_id(id: u16) -> Option<&'static Cry> {
    crate::studio_audio::cries().iter().chain(cries()).chain(authored_cries()).find(|c| c.cry_id == id)
}

/// The species' name for a `gCryTable` index, for the event log's `name`
/// field.
pub fn species_of_id(id: u16) -> Option<&'static str> {
    cry_of_id(id).map(|c| c.species)
}

/// How many species the port renders, and how many the ROM's table holds.
pub fn roster_len() -> usize {
    cries().len()
}

// ── the PlayCryInternal mode table (src/sound.c:374-482) ───────────────

/// `CRY_MODE_*` (include/constants/sound.h:15-30).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryMode {
    Normal,
    Doubles,
    Encounter,
    HighPitch,
    /// `CRY_MODE_ECHO_START` — the sample plays **reversed**
    /// (`reverse = TRUE` in `PlayCryInternal`).
    EchoStart,
    Faint,
    EchoEnd,
    Roar1,
    Roar2,
    /// `CRY_MODE_GROWL_1` — reversed like `EchoStart`.
    Growl1,
    Growl2,
    Weak,
    WeakDoubles,
}

impl CryMode {
    /// include/constants/sound.h; the native API takes an 8-bit mode.
    pub fn from_id(id: u8) -> Self {
        match id {
            0 => Self::Normal,
            1 => Self::Doubles,
            2 => Self::Encounter,
            3 => Self::HighPitch,
            4 => Self::EchoStart,
            5 => Self::Faint,
            6 => Self::EchoEnd,
            7 => Self::Roar1,
            8 => Self::Roar2,
            9 => Self::Growl1,
            10 => Self::Growl2,
            11 => Self::Weak,
            12 => Self::WeakDoubles,
            _ => Self::Normal,
        }
    }
    pub fn id(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Doubles => 1,
            Self::Encounter => 2,
            Self::HighPitch => 3,
            Self::EchoStart => 4,
            Self::Faint => 5,
            Self::EchoEnd => 6,
            Self::Roar1 => 7,
            Self::Roar2 => 8,
            Self::Growl1 => 9,
            Self::Growl2 => 10,
            Self::Weak => 11,
            Self::WeakDoubles => 12,
        }
    }
    pub fn from_script_constant(token: &str) -> Option<Self> {
        match token {
            "CRY_MODE_NORMAL" => Some(Self::Normal),
            "CRY_MODE_DOUBLES" => Some(Self::Doubles),
            "CRY_MODE_ENCOUNTER" => Some(Self::Encounter),
            "CRY_MODE_HIGH_PITCH" => Some(Self::HighPitch),
            "CRY_MODE_ECHO_START" => Some(Self::EchoStart),
            "CRY_MODE_FAINT" => Some(Self::Faint),
            "CRY_MODE_ECHO_END" => Some(Self::EchoEnd),
            "CRY_MODE_ROAR_1" => Some(Self::Roar1),
            "CRY_MODE_ROAR_2" => Some(Self::Roar2),
            "CRY_MODE_GROWL_1" => Some(Self::Growl1),
            "CRY_MODE_GROWL_2" => Some(Self::Growl2),
            "CRY_MODE_WEAK" => Some(Self::Weak),
            "CRY_MODE_WEAK_DOUBLES" => Some(Self::WeakDoubles),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            CryMode::Normal => "normal",
            CryMode::Doubles => "doubles",
            CryMode::Encounter => "encounter",
            CryMode::HighPitch => "high-pitch",
            CryMode::EchoStart => "echo-start",
            CryMode::Faint => "faint",
            CryMode::EchoEnd => "echo-end",
            CryMode::Roar1 => "roar-1",
            CryMode::Roar2 => "roar-2",
            CryMode::Growl1 => "growl-1",
            CryMode::Growl2 => "growl-2",
            CryMode::Weak => "weak",
            CryMode::WeakDoubles => "weak-doubles",
        }
    }

    /// `PlayCryInternal`'s parameter block: the defaults are overwritten per
    /// mode (length 140 frames, no reverse, release 0, pitch 15360,
    /// chorus 0; `volume` is the caller's — `CRY_VOLUME` (120) for
    /// `PlayCry_Normal`, src/sound.c:319-332).
    pub fn params(self) -> CryParams {
        let mut p = CryParams {
            length: 140,
            release: 0,
            pitch: 15360,
            volume: CRY_VOLUME,
            chorus: 0,
            reverse: false,
        };
        match self {
            CryMode::Normal => {}
            CryMode::Doubles => {
                p.length = 20;
                p.release = 225;
            }
            CryMode::Encounter => {
                p.release = 225;
                p.pitch = 15600;
                p.chorus = 20;
                p.volume = 90;
            }
            CryMode::HighPitch => {
                p.length = 50;
                p.release = 200;
                p.pitch = 15800;
                p.chorus = 20;
                p.volume = 90;
            }
            CryMode::EchoStart => {
                p.length = 25;
                p.reverse = true;
                p.release = 100;
                p.pitch = 15600;
                p.chorus = 192;
                p.volume = 90;
            }
            CryMode::Faint => {
                p.release = 200;
                p.pitch = 14440;
            }
            CryMode::EchoEnd => {
                p.release = 220;
                p.pitch = 15555;
                p.chorus = 192;
                p.volume = 90;
            }
            CryMode::Roar1 => {
                p.length = 10;
                p.release = 100;
                p.pitch = 14848;
            }
            CryMode::Roar2 => {
                p.length = 60;
                p.release = 225;
                p.pitch = 15616;
            }
            CryMode::Growl1 => {
                p.length = 15;
                p.reverse = true;
                p.release = 125;
                p.pitch = 15200;
            }
            CryMode::Growl2 => {
                p.length = 100;
                p.release = 225;
                p.pitch = 15200;
            }
            CryMode::WeakDoubles => {
                p.length = 20;
                p.release = 225;
                p.pitch = 15000;
            }
            CryMode::Weak => {
                p.pitch = 15000;
            }
        }
        p
    }
}

/// `CRY_VOLUME` (include/constants/sound.h:41).
pub const CRY_VOLUME: u8 = 120;

/// One `PlayCryInternal` call's playback parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CryParams {
    /// How many frames the note is held (`SetPokemonCryLength`) — the cry is
    /// cut there if the sample is longer.
    pub length: u16,
    /// `SetPokemonCryRelease`: 8-bit envelope multiplier per game frame
    /// after `length` (volume * release >> 8); larger values decay slower.
    pub release: u8,
    /// The `SetPokemonCryPitch` value (15360 = the sample's own pitch).
    pub pitch: i16,
    pub volume: u8,
    /// `SetPokemonCryChorus`: a second, detuned copy of the sample.
    pub chorus: u8,
    /// The sample plays backwards (`CRY_MODE_ECHO_START`, `…_GROWL_1`).
    pub reverse: bool,
}

impl CryParams {
    /// Native MidiKeyToFreq integer interpolation, including tune borrowing.
    /// SoundMain consumes this frequency using its Q23 sample increment.
    pub fn native_frequency(&self, rate: u32) -> u32 {
        self.native_frequency_with_chorus(rate, 0)
    }

    /// The second track wraps its tune before MidiKeyToFreq, rather than
    /// multiplying the primary frequency by an equal-tempered detune.
    pub fn native_chorus_frequency(&self, rate: u32) -> u32 {
        self.native_frequency_with_chorus(rate, self.chorus)
    }

    fn native_frequency_with_chorus(&self, rate: u32, chorus: u8) -> u32 {
        const FREQ: [u64; 12] = [2147483648,2275179671,2410468894,2553802834,
            2705659852,2866546760,3037000500,3217589947,3408917802,
            3611622603,3826380858,4053909305];
        let pitch = i32::from(self.pitch) + 128;
        let key = (pitch >> 8) & 127;
        let tune = (((pitch >> 1) & 127) + i32::from(chorus)) & 127;
        let fixed = key * 256 + (tune - 64) * 4;
        let key = fixed.div_euclid(256) as usize;
        let fine = fixed.rem_euclid(256) as u64;
        let coefficient = |key: usize| FREQ[key % 12] >> (14 - key / 12);
        let base = coefficient(key);
        let interpolated = base + ((coefficient(key + 1) - base) * fine >> 8);
        ((u64::from(rate) * 1024 * interpolated) >> 32) as u32
    }

    /// Frame the primary channel unlinks, relative to a field-script play.
    /// BPRE uses 224 samples/VBlank and divFreq=627. SoundMain prefetches
    /// one sample; the following invocation cleans up an exhausted channel.
    /// FINE also unlinks at held-note end even when a release tail survives.
    /// Retail ROM probes cover all 13 modes and the static encounter roster.
    pub fn primary_link_frames(&self, cry: &Cry) -> u32 {
        self.primary_link_view_frames(cry.view())
    }

    /// The same native channel endpoint for an instance-owned cry sample.
    pub fn primary_link_view_frames(&self, cry: CryView<'_>) -> u32 {
        let step = u64::from(self.native_frequency(cry.rate)) * 627 * 224;
        let samples = u64::from(cry.frames.saturating_sub(1)) * (1 << 23);
        let natural = samples.div_ceil(step) as u32;
        natural.min(u32::from(self.length)) + 1
    }

    /// The pitch as semitones away from the sample's own pitch.
    ///
    /// `SetPokemonCryPitch` (src/m4a.c:1711-1718) splits `val + 0x80` into a
    /// tie key (bits 8+, one semitone each) and a tune (`m4a`'s 0..127
    /// `C_V`-centred scale, 1/64 semitone per unit) — so the default 15360
    /// lands on key 60 / tune 64 (no shift) and e.g. `CRY_MODE_FAINT`'s
    /// 14440 on key 56 / tune 116 (−4 + 52/64 = −3.1875 semitones).
    pub fn pitch_semitones(&self) -> f32 {
        let b = (self.pitch as i32) + 0x80;
        let key = (b >> 8) & 0x7F;
        let tune = (b >> 1) & 0x7F;
        (key - 60) as f32 + (tune - 64) as f32 / 64.0
    }

    /// Modeled primary-channel duration in 60Hz frames. Sample pitch and
    /// SoundMain's integer release envelope can each end the channel first.
    pub fn primary_game_frames(&self, cry: &Cry) -> u32 {
        let sample_frames = (u64::from(cry.frames) * 60)
            .div_ceil(u64::from(self.native_frequency(cry.rate))) as u32;
        let mut volume = 255u16;
        let mut release_ticks = 0u32;
        while volume > 0 {
            volume = volume * u16::from(self.release) >> 8;
            release_ticks += 1;
        }
        sample_frames.min(u32::from(self.length) + release_ticks - 1)
    }

    /// `SetPokemonCryChorus`: the second voice's own detune, in semitones
    /// (the template's `tuneValue2 = (tuneValue + chorus) & 0x7F`,
    /// src/m4a.c:1745-1756). The wrap applies to the actual pitch's tune.
    pub fn chorus_semitones(&self) -> f32 {
        let tune = ((i32::from(self.pitch) + 0x80) >> 1) & 0x7F;
        let second = (tune + i32::from(self.chorus)) & 0x7F;
        (second - tune) as f32 / 64.0
    }
}

/// `ShouldPlayNormalMonCry` (src/battle_gfx_sfx_util.c:1045-1061): a healthy
/// mon (`hp` above half its bar's yellow band and no status) cries in
/// `CRY_MODE_NORMAL`, anything else in `CRY_MODE_WEAK`.
pub fn should_play_normal(hp: u16, max_hp: u16, has_status: bool) -> bool {
    if has_status {
        return false;
    }
    // GetHPBarLevel quantizes the fraction to48 pixels: values24 and below
    // are yellow/red. FULL is checked before scaling in the original.
    hp == max_hp || (max_hp != 0 && u32::from(hp) * 48 / u32::from(max_hp) > 24)
}

/// The mode a mon's own cry uses (the two places the ROM asks:
/// `Task_PlayCryWhenReleasedFromBall`, src/pokeball.c:696-702, and the
/// summary page's cry button, src/pokemon_summary_screen.c:5183-5188).
pub fn mode_for(hp: u16, max_hp: u16, has_status: bool) -> CryMode {
    if should_play_normal(hp, max_hp, has_status) {
        CryMode::Normal
    } else {
        CryMode::Weak
    }
}

/// Only the original STATUS1 bits affect the cry. Legacy Confusion is
/// volatile STATUS2, and a zero sleep counter carries no STATUS1 sleep bits.
pub fn has_major_status(status: crate::battle::StatusCondition) -> bool {
    use crate::battle::StatusCondition::*;
    !matches!(status, None | Confusion(_) | Sleep(0))
}

pub fn mode_for_mon(mon: &crate::Mon) -> CryMode {
    mode_for(mon.hp, mon.max_hp, mon.status.is_some_and(has_major_status))
}

/// PokeSum_TryPlayMonCry: the egg getter suppresses all cry modes. A raw
/// bad-egg marker has the same effect as the original checksum getter.
pub fn summary_mode(mon: &crate::Mon) -> Option<CryMode> {
    if mon.is_egg || mon.is_bad_egg { None } else { Some(mode_for_mon(mon)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normal_cry_decision_matches_original_integer_hp_bar_and_status_mask() {
        let mut count = 0;
        for line in include_str!("../tests/fixtures/cry_normal_original.csv").lines().skip(1) {
            let v: Vec<u32> = line.split(',').map(|s| s.parse().unwrap()).collect();
            assert_eq!(should_play_normal(v[0] as u16, v[1] as u16, v[2] & 0xfff != 0), v[5] != 0, "{line}");
            count += 1;
        }
        assert_eq!(count, 14210);
    }

    #[test]
    fn summary_cry_silences_eggs_and_uses_only_major_status() {
        use crate::battle::StatusCondition::*;
        let mut mon = crate::Mon::new(&crate::Pokedex::load(), "CHARIZARD", 63, &[]);
        mon.max_hp = 180;
        for (hp, status, expected) in [(92, Some(None), CryMode::Weak), (93, Option::None, CryMode::Weak), (94, Some(None), CryMode::Normal), (180, Some(Poison), CryMode::Weak), (180, Some(Confusion(3)), CryMode::Normal), (180, Some(Sleep(0)), CryMode::Normal)] {
            mon.hp = hp; mon.status = status;
            assert_eq!(summary_mode(&mon), Some(expected));
        }
        mon.is_egg = true; assert_eq!(summary_mode(&mon), Option::None);
        mon.is_egg = false; mon.is_bad_egg = true;
        assert_eq!(summary_mode(&mon), Option::None);
    }

    #[test]
    fn both_track_frequencies_match_retail_rom_all_modes() {
        let observed=[(10512,0),(10512,0),(11058,11261),(11426,11633),
            (11058,11716),(8746,0),(10834,11478),(9365,0),(11137,0),
            (10364,0),(10364,0),(9469,0),(9469,0)];
        for (mode,(primary,chorus)) in observed.into_iter().enumerate() {
            let params=CryMode::from_id(mode as u8).params();
            assert_eq!(params.native_frequency(10512),primary,"mode {mode}");
            if chorus != 0 {assert_eq!(params.native_chorus_frequency(10512),chorus,"mode {mode} chorus");}
        }
    }

    #[test]
    fn primary_link_timing_matches_37_retail_rom_probes() {
        // Observed Task_DuckBGMForPokemonCry removal frames, not calculated
        // audible duration. IsCryFinished succeeds one field poll later.
        for (species, observed) in [
            ("BULBASAUR", [48,21,46,44,26,57,47,11,45,16,49,53,21]),
            ("CHARIZARD", [56,21,53,51,26,67,54,11,53,16,56,62,21]),
        ] {
            for (mode, frames) in observed.into_iter().enumerate() {
                assert_eq!(CryMode::from_id(mode as u8).params()
                    .primary_link_frames(cry(species).unwrap()), frames,
                    "{species} mode {mode}");
            }
        }
        for (species, frames) in [("DEOXYS",57),("MEWTWO",83),("MOLTRES",65),
            ("LUGIA",103),("ELECTRODE",69),("ZAPDOS",43),("SNORLAX",15),
            ("ARTICUNO",65),("HYPNO",79),("LAPRAS",41),("HO_OH",62)] {
            assert_eq!(CryMode::Encounter.params()
                .primary_link_frames(cry(species).unwrap()), frames, "{species}");
        }
        assert_eq!(CryMode::Normal.params().native_frequency(10512),10512);
        assert_eq!(CryMode::Encounter.params().native_frequency(10512),11058);
        assert_eq!(CryMode::Faint.params().native_frequency(10512),8746);
    }

    #[test]
    fn the_roster_is_rendered_and_the_full_table_is_not() {
        // M554 rendered the whole national dex (386 species); M573 added the
        // table's own two leftovers, so the bank is the ROM's 388 samples
        // complete: `gCryTable`'s 265th and 268th are `Cry_Unused265/268`,
        // which no species reaches (the OLD_UNOWN block maps to UNOWN's cry).
        let n = roster_len();
        assert_eq!(n, 388, "the whole gCryTable");
        let idx: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/cries/index.json")).unwrap();
        assert_eq!(idx["roster"], n as u64);
        assert_eq!(idx["total_species"], 388);
        assert_eq!(idx["cries"].as_array().unwrap().len(), n);
        for c in cries() {
            // Dex names are upper-case (PORYGON2 keeps its digit).
            assert!(c
                .species
                .chars()
                .all(|ch| ch.is_ascii_uppercase() || ch == '_' || ch.is_ascii_digit()));
            assert!(c.cry_id < 388, "{} cry id", c.species);
            assert!(cry(&c.species).is_some());
            assert_eq!(cry_of_id(c.cry_id).unwrap().species, c.species);
            assert_eq!(species_of_id(c.cry_id), Some(c.species));
        }
        assert!(cry("MISSINGNO").is_none());
        assert!(cry_of_id(500).is_none());
        // The two unreachable entries: their cry ids resolve, their
        // "species" names are the synthetic placeholders, and they are the
        // only ones flagged that way.
        let extras: Vec<&str> = cries()
            .iter()
            .filter(|c| c.species.starts_with("UNUSED_"))
            .map(|c| c.species)
            .collect();
        assert_eq!(extras, vec!["UNUSED_265", "UNUSED_268"], "the two leftovers");
        assert_eq!(cry_of_id(265).unwrap().species, "UNUSED_265");
        assert_eq!(cry_of_id(268).unwrap().species, "UNUSED_268");
        let idx: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/cries/index.json")).unwrap();
        let flagged: Vec<&str> = idx["cries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["unreachable"].as_bool() == Some(true))
            .map(|c| c["species"].as_str().unwrap())
            .collect();
        assert_eq!(flagged, vec!["UNUSED_265", "UNUSED_268"], "the index flags them");
        // The cry ids are the ROM's own `gCryTable` indices (what
        // `PlayCryInternal` indexes after its `species--`):
        // `SpeciesToCryId` is the identity below the OLD_UNOWN block, the
        // block itself shares UNOWN's cry, and the Hoenn species come from
        // include/constants/hoenn_cries.h.
        assert_eq!(cry("BULBASAUR").unwrap().cry_id, 0);
        assert_eq!(cry("UNOWN").unwrap().cry_id, 200);
        assert_eq!(cry("CELEBI").unwrap().cry_id, 250);
        assert_eq!(cry("TREECKO").unwrap().cry_id, 273, "CRY_TREECKO");
        assert_eq!(cry("KECLEON").unwrap().cry_id, 251, "CRY_KECLEON");
        assert_eq!(cry("CHIMECHO").unwrap().cry_id, 387, "the last Hoenn cry");
        assert_eq!(cry_of_id(273).unwrap().species, "TREECKO");
    }

    #[test]
    fn all_native_script_mode_constants_and_ids_are_resolved() {
        let expected=[("CRY_MODE_NORMAL",CryMode::Normal),("CRY_MODE_DOUBLES",CryMode::Doubles),
            ("CRY_MODE_ENCOUNTER",CryMode::Encounter),("CRY_MODE_HIGH_PITCH",CryMode::HighPitch),
            ("CRY_MODE_ECHO_START",CryMode::EchoStart),("CRY_MODE_FAINT",CryMode::Faint),
            ("CRY_MODE_ECHO_END",CryMode::EchoEnd),("CRY_MODE_ROAR_1",CryMode::Roar1),
            ("CRY_MODE_ROAR_2",CryMode::Roar2),("CRY_MODE_GROWL_1",CryMode::Growl1),
            ("CRY_MODE_GROWL_2",CryMode::Growl2),("CRY_MODE_WEAK",CryMode::Weak),
            ("CRY_MODE_WEAK_DOUBLES",CryMode::WeakDoubles)];
        for (id,(token,mode)) in expected.into_iter().enumerate() {
            assert_eq!(CryMode::from_id(id as u8),mode);
            assert_eq!(CryMode::from_script_constant(token),Some(mode));
            assert_eq!(mode.id(),id as u8);
        }
        assert_eq!(CryMode::from_script_constant("VAR_0x8005"),None);
        assert_eq!(CryMode::from_id(255),CryMode::Normal);
    }
    #[test]
    fn every_cry_is_a_real_sample_of_the_right_shape() {
        for c in cries() {
            assert_eq!(c.bytes as usize, c.wav.len(), "{}: index bytes", c.species);
            let w = crate::sfx::parse_wav(c.wav).unwrap_or_else(|| panic!("{} parses", c.species));
            assert_eq!(w.channels, 1, "{} mono", c.species);
            assert_eq!(w.bits, 8, "{} 8-bit", c.species);
            assert_eq!(w.sample_rate, c.rate, "{} rate", c.species);
            assert_eq!(w.samples, c.frames, "{}: frames", c.species);
            // A cry is a third of a second to two and a bit seconds long.
            assert!(
                (0.15..2.5).contains(&c.seconds()),
                "{}: {} s",
                c.species,
                c.seconds()
            );
            // …and it is not silence: 8-bit mono, so the payload is the
            // unsigned samples (128 = zero).
            let peak = w
                .pcm
                .iter()
                .map(|b| (*b as i32 - 128).unsigned_abs())
                .max()
                .unwrap_or(0);
            assert!(peak > 8, "{}: peak {peak}", c.species);
            let loud = w.pcm.iter().filter(|b| (**b as i32 - 128).abs() > 4).count();
            assert!(loud * 4 > w.pcm.len(), "{}: mostly silent", c.species);
        }
    }

    #[test]
    fn the_mode_table_matches_play_cry_internal() {
        // src/sound.c:384-460, cross-checked value by value.
        let n = CryMode::Normal.params();
        assert_eq!((n.length, n.release, n.pitch, n.volume, n.chorus, n.reverse),
                   (140, 0, 15360, CRY_VOLUME, 0, false));
        assert_eq!(n.pitch_semitones(), 0.0, "15360 is the sample's own pitch");

        let f = CryMode::Faint.params();
        assert_eq!((f.length, f.release, f.pitch), (140, 200, 14440));
        assert!((f.pitch_semitones() + 3.1875).abs() < 1e-4, "{}", f.pitch_semitones());

        let h = CryMode::HighPitch.params();
        assert_eq!((h.length, h.release, h.pitch, h.chorus, h.volume), (50, 200, 15800, 20, 90));
        assert!((h.pitch_semitones() - 1.4375).abs() < 1e-4, "{}", h.pitch_semitones());

        let d = CryMode::Doubles.params();
        assert_eq!((d.length, d.release), (20, 225));
        let e = CryMode::EchoStart.params();
        assert!(e.reverse && e.chorus == 192, "echo-start reverses");
        assert_eq!(CryMode::Growl1.params().reverse, true);
        assert_eq!(CryMode::Encounter.params().volume, 90);
        assert_eq!(CryMode::Weak.params().pitch, 15000);
        assert_eq!(CryMode::WeakDoubles.params().length, 20);
        assert_eq!(CryMode::Roar1.params().length, 10);
        assert_eq!(CryMode::EchoEnd.params().chorus, 192);
        assert!((CryMode::EchoEnd.params().chorus_semitones() - 1.0).abs() < 1e-4);
        assert_eq!(CryMode::EchoStart.params().chorus_semitones(), 1.0);
        let mut wrapped = CryMode::Normal.params(); wrapped.chorus = 192;
        assert_eq!(wrapped.chorus_semitones(), -1.0);
        assert_eq!(CryMode::Encounter.params().chorus_semitones(), 20.0 / 64.0);
    }

    #[test]
    fn a_hurt_or_statused_mon_cries_weak() {
        // ShouldPlayNormalMonCry: no status and above the bar's yellow band.
        assert!(should_play_normal(100, 100, false));
        assert!(!should_play_normal(51, 100, false));
        assert!(!should_play_normal(52, 100, false));
        assert!(should_play_normal(53, 100, false));
        assert!(!should_play_normal(50, 100, false), "half HP is yellow");
        assert!(!should_play_normal(10, 100, false));
        assert!(!should_play_normal(100, 100, true), "any status is weak");
        assert_eq!(mode_for(100, 100, false), CryMode::Normal);
        assert_eq!(mode_for(20, 100, false), CryMode::Weak);
        assert_eq!(mode_for(100, 100, true), CryMode::Weak);
    }
}
