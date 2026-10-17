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

/// One species' cry by name (the dex name, e.g. `"CHARMANDER"`).
pub fn cry(species: &str) -> Option<&'static Cry> {
    let species=crate::studio_species::cry_source(species);
    crate::studio_audio::cries().iter().chain(cries()).find(|c| c.species == species)
}

pub fn cry_of_id(id: u16) -> Option<&'static Cry> {
    crate::studio_audio::cries().iter().chain(cries()).find(|c| c.cry_id == id)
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
    /// `SetPokemonCryRelease`: the fade-out after `length`, in frames.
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

    /// `SetPokemonCryChorus`: the second voice's own detune, in semitones
    /// (the template's `tuneValue2 = tuneValue + chorus`, src/m4a.c:1745-1756).
    pub fn chorus_semitones(&self) -> f32 {
        self.chorus as f32 / 64.0
    }
}

/// `ShouldPlayNormalMonCry` (src/battle_gfx_sfx_util.c:1045-1061): a healthy
/// mon (`hp` above half its bar's yellow band and no status) cries in
/// `CRY_MODE_NORMAL`, anything else in `CRY_MODE_WEAK`.
pub fn should_play_normal(hp: u16, max_hp: u16, has_status: bool) -> bool {
    if has_status {
        return false;
    }
    // `GetHPBarLevel`'s yellow band: hp * 2 <= maxHp is yellow or red.
    max_hp > 0 && hp as u32 * 2 > max_hp as u32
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!((CryMode::EchoEnd.params().chorus_semitones() - 3.0).abs() < 1e-4);
    }

    #[test]
    fn a_hurt_or_statused_mon_cries_weak() {
        // ShouldPlayNormalMonCry: no status and above the bar's yellow band.
        assert!(should_play_normal(100, 100, false));
        assert!(should_play_normal(51, 100, false));
        assert!(!should_play_normal(50, 100, false), "half HP is yellow");
        assert!(!should_play_normal(10, 100, false));
        assert!(!should_play_normal(100, 100, true), "any status is weak");
        assert_eq!(mode_for(100, 100, false), CryMode::Normal);
        assert_eq!(mode_for(20, 100, false), CryMode::Weak);
        assert_eq!(mode_for(100, 100, true), CryMode::Weak);
    }
}
