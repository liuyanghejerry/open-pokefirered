//! Local FireRed Trainer Card generation (`src/trainer_card.c:793..949`).
//! The START-menu card uses `TrainerCard_GenerateCardForLinkPlayer` too:
//! its FRLG override, rather than the unused RSE achievement rules, is
//! authoritative. No field in this projection mutates the save.

/// `SpeciesToNationalPokedexNum`'s original 411-entry mapping, also used
/// by the PC Hall of Fame. The importer orders Hoenn differently, so its
/// table position is not a national number (notably Deoxys is No.386).
pub(crate) fn native_to_national(species: u16) -> Option<u16> {
    let national = firered_data::pokedex::species_numbers::native_to_national(species)?;
    (1..=386).contains(&national).then_some(national)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlayTime {
    pub hours: u16,
    pub minutes: u16,
}

impl PlayTime {
    /// The same capped 60-callback clock as `play_time.c`.
    pub fn from_frames(frames: u64) -> Self {
        let frames = frames.min(1_000 * 3_600 * 60 - 1);
        Self {
            hours: (frames / (3_600 * 60)) as u16,
            minutes: ((frames / (60 * 60)) % 60) as u16,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct HofDebut {
    pub hours: u16,
    pub minutes: u16,
    pub seconds: u16,
}

impl HofDebut {
    pub fn is_nonzero(self) -> bool {
        self.hours != 0 || self.minutes != 0 || self.seconds != 0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CardStats {
    pub entered_hof: u32,
    pub first_hof_play_time: u32,
    pub link_battle_wins: u32,
    pub link_battle_losses: u32,
    pub pokemon_trades: u32,
    pub berry_crush_points: u32,
    pub union_room_battles: u32,
}

/// Values read by the owner from its existing SaveBlock-equivalent banks.
/// `caught_national[0]` means national No.1; names/native species IDs must
/// be converted by the owner through the Pokédex's real national mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CardInput {
    pub player_name: String,
    pub female: bool,
    pub trainer_id: u32,
    pub money: u32,
    pub play_time: PlayTime,
    pub has_pokedex: bool,
    pub national_dex_enabled: bool,
    pub caught_national: [bool; 386],
    pub badges: [bool; 8],
    pub stats: CardStats,
    pub easy_chat_profile: [String; 4],
    pub stickers: [u16; 3],
    pub mon_icon_tint: u16,
    /// VAR_TRAINER_CARD_MON_ICON_1..6 values, including Unown's 30000+form
    /// mail encoding, not the current party or national Pokédex numbers.
    pub mon_species: [u16; 6],
    pub berries_picked: u16,
    pub jumps_in_row: u16,
}

impl Default for CardInput {
    fn default() -> Self {
        Self {
            player_name: String::new(),
            female: false,
            trainer_id: 0,
            money: 0,
            play_time: PlayTime::default(),
            has_pokedex: false,
            national_dex_enabled: false,
            caught_national: [false; 386],
            badges: [false; 8],
            stats: CardStats::default(),
            easy_chat_profile: std::array::from_fn(|_| String::new()),
            stickers: [0; 3],
            mon_icon_tint: 0,
            mon_species: [0; 6],
            berries_picked: 0,
            jumps_in_row: 0,
        }
    }
}

/// An immutable generated FRLG card, with the original integer widths and
/// caps. Local display uses the live play clock separately, and does not
/// print the generated Easy Chat profile (`isLink == FALSE`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CardData {
    pub player_name: String,
    pub female: bool,
    pub stars: u8,
    pub trainer_id: u16,
    pub money: u32,
    pub has_pokedex: bool,
    pub caught_mons: u16,
    pub play_time: PlayTime,
    pub hof_debut: HofDebut,
    pub badges: [bool; 8],
    pub link_battle_wins: u16,
    pub link_battle_losses: u16,
    pub pokemon_trades: u16,
    pub berry_crush_points: u32,
    pub union_room_num: u32,
    pub berries_picked: u32,
    pub jumps_in_row: u32,
    pub caught_all_kanto: bool,
    pub has_all_mons: bool,
    pub should_draw_stickers: bool,
    pub stickers: [u8; 3],
    pub mon_icon_tint: u8,
    /// Generated link identity; the local card portrait still uses the
    /// player's FRLG front sprite, not this facility class.
    pub facility_class: u8,
    pub mon_species: [u16; 6],
    pub easy_chat_profile: [String; 4],
    pub stamps: Vec<(u16, u16)>,
    pub max_stamps: u8,
}

impl CardData {
    pub fn generate(input: CardInput) -> Self {
        let time = if input.stats.entered_hof == 0 {
            0
        } else {
            input.stats.first_hof_play_time
        };
        let hof_debut = if time >> 16 > 999 {
            HofDebut {
                hours: 999,
                minutes: 59,
                seconds: 59,
            }
        } else {
            HofDebut {
                hours: (time >> 16) as u16,
                minutes: ((time >> 8) & 255) as u16,
                seconds: (time & 255) as u16,
            }
        };
        let caught_all_kanto = input.caught_national[..150].iter().all(|&caught| caught);
        // HasAllMons: Mew, Lugia/Ho-Oh/Celebi, Jirachi/Deoxys are excluded.
        let has_all_mons = caught_all_kanto
            && input.caught_national[151..248].iter().all(|&caught| caught)
            && input.caught_national[251..384].iter().all(|&caught| caught);
        let stars = u8::from(hof_debut.is_nonzero())
            + u8::from(caught_all_kanto)
            + u8::from(has_all_mons)
            + u8::from(input.berries_picked >= 200 && input.jumps_in_row >= 200);
        let caught_limit = if input.national_dex_enabled { 386 } else { 151 };
        Self {
            player_name: input.player_name,
            female: input.female,
            stars,
            trainer_id: input.trainer_id as u16,
            money: input.money,
            has_pokedex: input.has_pokedex,
            caught_mons: input.caught_national[..caught_limit]
                .iter()
                .filter(|&&b| b)
                .count() as u16,
            play_time: input.play_time,
            hof_debut,
            badges: input.badges,
            link_battle_wins: input.stats.link_battle_wins.min(9_999) as u16,
            link_battle_losses: input.stats.link_battle_losses.min(9_999) as u16,
            pokemon_trades: input.stats.pokemon_trades.min(65_535) as u16,
            berry_crush_points: input.stats.berry_crush_points.min(65_535),
            union_room_num: input.stats.union_room_battles.min(65_535),
            berries_picked: input.berries_picked.into(),
            jumps_in_row: input.jumps_in_row.into(),
            caught_all_kanto,
            has_all_mons,
            should_draw_stickers: true,
            stickers: input.stickers.map(|value| value as u8),
            mon_icon_tint: input.mon_icon_tint as u8,
            facility_class: [
                [116, 111, 92, 88, 106, 89, 109, 108],
                [117, 125, 93, 90, 22, 48, 65, 104],
            ][input.female as usize][(input.trainer_id as u16 % 8) as usize],
            mon_species: input.mon_species.map(mail_species_to_icon_species),
            easy_chat_profile: input.easy_chat_profile,
            stamps: Vec::new(),
            max_stamps: 0,
        }
    }

    pub fn with_stamps(mut self, stamps: Vec<(u16, u16)>, max_stamps: u8) -> Self {
        self.stamps = stamps
            .into_iter()
            .take(firered_data::mystery_gift_native::MAX_STAMP_CARD_STAMPS)
            .map(|(sp, tid)| (mail_species_to_icon_species(sp), tid))
            .collect();
        self.max_stamps =
            max_stamps.min(firered_data::mystery_gift_native::MAX_STAMP_CARD_STAMPS as u8);
        self
    }

    pub fn has_hof_result(&self) -> bool {
        self.hof_debut.is_nonzero()
    }
    pub fn has_link_results(&self) -> bool {
        self.link_battle_wins != 0 || self.link_battle_losses != 0
    }
    pub fn has_trades(&self) -> bool {
        self.pokemon_trades != 0
    }
}

/// `MailSpeciesToIconSpecies` (`pokemon_icon.c:1088`). A raw 201 value
/// leaves a C local uninitialized; legitimate Unown values are 30000..30027.
/// Retain a raw legacy 201 safely as A, without reproducing undefined memory.
pub(crate) fn mail_species_to_icon_species(species: u16) -> u16 {
    match species {
        30_000 => 201,
        30_001..=30_027 => 412 + species - 30_000,
        0..=412 => species,
        _ => 0,
    }
}

#[cfg(test)]
#[path = "tests/trainer_card_data_original_data_tests.rs"]
mod original_data_tests;
