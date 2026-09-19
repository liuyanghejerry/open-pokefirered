//! Persistent save state: what a save file contains and how it round-trips.
//! File I/O lives in the app (the data crate stays I/O-free); this module only
//! defines the serialized shape and sanity checks.

use crate::items::Bag;
use crate::pokedex::Mon;
use serde::{Deserialize, Serialize};

/// Facing directions in the same order the actor uses.
pub const FACING_DOWN: u8 = 0;
pub const FACING_UP: u8 = 1;
pub const FACING_LEFT: u8 = 2;
pub const FACING_RIGHT: u8 = 3;

/// Box count and capacity (pokemon_storage_system.h TOTAL_BOXES_COUNT /
/// IN_BOX_COUNT: 5 rows × 6 columns).
pub const TOTAL_PC_BOXES: usize = 14;
pub const PC_BOX_CAPACITY: usize = 30;

/// One storage box: the default names are "BOX1".."BOX14"
/// (InitPokemonStorage: gText_Box + boxId + 1) and the wallpaper cycles
/// `boxId % (MAX_DEFAULT_WALLPAPER + 1)` = `boxId % 4`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PcBox {
    pub name: String,
    #[serde(default)]
    pub wallpaper: u8,
    pub mons: Vec<Mon>,
}

impl PcBox {
    /// Build the `box_id`-th default box.
    pub fn new_default(box_id: usize) -> Self {
        Self {
            name: format!("BOX{}", box_id + 1),
            wallpaper: (box_id % 4) as u8,
            mons: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveState {
    /// Asset map name (registry key).
    pub map: String,
    /// Player metatile position.
    pub x: i32,
    pub y: i32,
    /// 0=down 1=up 2=left 3=right.
    pub facing: u8,
    pub party: Vec<Mon>,
    pub bag: Bag,
    /// Trainer ids defeated so far (map trainers don't rematch).
    #[serde(default)]
    pub defeated_trainers: Vec<String>,
    /// Object scripts of ground items already picked up (item balls, fossils).
    #[serde(default)]
    pub picked_items: Vec<String>,
    /// `GAME_STAT_JUMPED_DOWN_LEDGES` (include/constants/game_stat.h:47, id
    /// 43): every ledge hop the player has committed (M563).
    #[serde(default)]
    pub ledges_hopped: u32,
    /// Money (₽). New game starts with 3,000 (FRLG default).
    #[serde(default = "default_money")]
    pub money: u32,
    /// `gSaveBlock2Ptr->berryCrush.berryPowderAmount` (`GetBerryPowder`,
    /// src/berry_powder.c:90-93): the BERRY CRUSH powder the vendor exchanges.
    /// The ROM keeps it encrypted against the Berry Crush checksum; the port
    /// stores the plain amount (nothing here can raise it — Berry Crush is a
    /// wireless game, M726). Old saves load as 0.
    #[serde(default)]
    pub berry_powder: u32,
    /// `gSaveBlock2Ptr->berryCrush.pressingSpeeds[4]` (include/berry_crush.h):
    /// the four pressing-speed records the Cerulean house's rankings screen
    /// prints (`ShowBerryCrushRankings`, src/berry_crush.c:3095-3190) — the
    /// high byte is the press count, the low byte a timing bitmask. Only
    /// Berry Crush (wireless, M726) ever writes them, so a solo save keeps
    /// zeros and the screen shows an unbroken table (M764).
    #[serde(default)]
    pub berry_pressing_speeds: [u16; 4],
    /// Player name (empty = unset; UI falls back to RED).
    #[serde(default)]
    pub player_name: String,
    /// `gSaveBlock1Ptr->easyChatProfile` (M742): the four Easy Chat words the
    /// Pewter Center's "Mystery Event Club" woman records — the profile
    /// template's `numColumns * numRows` (`TRAINER_CARD_PROFILE_LENGTH`).
    #[serde(default)]
    pub easy_chat_profile: Vec<String>,
    /// Player gender (decomp `gSaveBlock2Ptr->playerGender`, `sGenderPals`'
    /// own selector): false = male. The port has no gender question yet, so
    /// old saves and new games load as male.
    #[serde(default)]
    pub player_female: bool,
    /// Rival name (empty = unset; UI falls back to BLUE).
    #[serde(default)]
    pub rival_name: String,
    /// Player trainer id (decomp gSaveBlock2Ptr->playerTrainerId, four
    /// random bytes rolled at new game): pairs with a mon's personality
    /// word in the shiny check (OT_ID_PLAYER_ID). Old saves load as 0.
    #[serde(default)]
    pub trainer_id: u32,
    /// Bicycle received (decomp FLAG_GOT_BICYCLE; B toggles riding).
    #[serde(default)]
    pub got_bike: bool,
    /// Safari Zone visit in progress (paid, steps remaining).
    #[serde(default)]
    pub safari_active: bool,
    #[serde(default)]
    pub safari_steps: u32,
    /// Game Corner coins.
    #[serde(default)]
    pub coins: u32,
    /// Route 5 Day-Care slot (deposited mon + accumulated steps).
    #[serde(default)]
    pub daycare: Option<DaycareSlot>,
    /// Second Day-Care slot (Four Island breeding; DAYCARE_MON_COUNT 2).
    #[serde(default)]
    pub daycare2: Option<DaycareSlot>,
    /// The egg the counter is holding (`daycare->offspringPersonality`):
    /// `GiveEggFromDaycare` hands it over, `RejectEggFromDayCare` drops it
    /// (M769).
    #[serde(default)]
    pub daycare_egg: Option<crate::pokedex::Mon>,
    /// Hall of Fame records: (species, level) snapshots per champion run.
    #[serde(default)]
    pub hall_of_fame: Vec<Vec<(String, u8)>>,
    /// Pokédex: species seen / caught (by id).
    #[serde(default)]
    pub dex_seen: Vec<String>,
    #[serde(default)]
    pub dex_caught: Vec<String>,
    /// One-time story flags ("master_ball", "lapras_given", ...).
    #[serde(default)]
    pub story_flags: Vec<String>,
    /// `gSaveBlock2Ptr->gameStats` (M574): `(GAME_STAT_* name, count)` for the
    /// counters that are not zero — `incrementgamestat`'s table.
    #[serde(default)]
    pub game_stats: Vec<(String, u32)>,
    /// The decomp flag layer (`gSaveBlock1Ptr->flags`, M567): the `FLAG_*`
    /// names that are set, sorted. Stored as names rather than numbers so a
    /// save survives a flag-table reshuffle; the temp block never gets here
    /// (every map load clears it, `ClearTempFieldEventData`).
    #[serde(default)]
    pub flags: Vec<String>,
    /// Script variables (`gSaveBlock1Ptr->vars`, `src/event_data.c:201`): the
    /// save-block half only — the `VAR_TEMP_*` block and the `gSpecialVars`
    /// scratch are deliberate non-save state (see `crate::vars`).
    #[serde(default)]
    pub vars: Vec<(String, u16)>,
    /// Repel steps remaining (decomp VAR_REPEL_STEP_COUNT; 0 = inactive).
    #[serde(default)]
    pub repel_steps: u32,
    /// RUNNING SHOES received (decomp FLAG_SYS_B_DASH): hold B to run.
    #[serde(default)]
    pub running_shoes: bool,
    /// FLAG_OPENED_START_MENU (0x2BE): the PalletTown sign lady's scene waits
    /// on this one.
    #[serde(default)]
    pub start_menu_opened: bool,
    /// FLASH lit the current cave chain (decomp FLAG_SYS_FLASH_ACTIVE):
    /// requires_flash maps render dark until set; cleared on arriving
    /// outdoors / teleport / dig / whiteout (overworld.c clears).
    #[serde(default)]
    pub flash_active: bool,
    /// OPTION text speed: 0 SLOW / 1 MID / 2 FAST (chars per tick).
    #[serde(default = "default_text_speed")]
    pub text_speed: u8,
    /// OPTION battle animation on/off (off doubles the hit/dash anim tick).
    #[serde(default = "default_battle_anim")]
    pub battle_anim: bool,
    /// OPTION window frame type (0 = TYPE 1 … 9 = TYPE 10; the save block's
    /// `optionsWindowFrameType`, which every user-framed window draws with).
    #[serde(default)]
    pub frame_type: u8,
    /// Dynamic warp origin (elevator return point; decomp dynamicWarp).
    #[serde(default)]
    pub dynamic_warp_origin: Option<(String, i32, i32)>,
    /// Pushed Strength boulders: original tile -> new position.
    #[serde(default)]
    pub boulder_moves: Vec<BoulderMove>,
    /// Legacy: cut trees / smashed rocks used to be listed here by tile key.
    /// Since M567 they are the map template's own `FLAG_TEMP_1x`, which every
    /// map load clears — the ROM's own rule — so these two are read only to
    /// keep old saves loading.
    #[serde(default)]
    pub smashed_rocks: Vec<String>,
    #[serde(default)]
    pub cut_trees: Vec<String>,
    /// Pokémon Center PC: boxed monsters and deposited items. `pc_mons`
    /// is the legacy flat box — kept as a migration input (old saves box
    /// 0); new saves store everything in `pc_boxes`.
    #[serde(default)]
    pub pc_mons: Vec<Mon>,
    /// The 14-box storage system (decomp struct PokemonStorage:
    /// TOTAL_BOXES_COUNT 14 × IN_BOX_COUNT 30, per-box 8-char name and
    /// wallpaper index).
    #[serde(default)]
    pub pc_boxes: Vec<PcBox>,
    #[serde(default = "default_empty_bag")]
    pub pc_items: Bag,
    /// Last heal point (map, x, y) — recorded at the nurse / Mom heal; the
    /// whiteout respawn target (sHealLocations semantics, heal_location.c).
    #[serde(default)]
    pub last_heal: Option<(String, i32, i32)>,
    /// Lifetime step counter — drives the 1500-step renewable hidden-item
    /// sampling (renewable_hidden_items.c).
    #[serde(default)]
    pub total_steps: u32,
    /// Lifetime frame counter — `gSaveBlock2Ptr->playTimeHours` in the ROM is
    /// the hour hand of the same clock (play_time.c); the fan club's
    /// `TryLoseFansFromPlayTime` reads it.
    #[serde(default)]
    pub play_frames: u64,
    /// The roaming legendary beast (gSaveBlock1Ptr->roamer), active only
    /// after the post-game Network Machine scene.
    #[serde(default)]
    pub roamer: Option<crate::roamer::RoamerState>,
    /// VS SEEKER charge steps 0..=100 (gSaveBlock1Ptr->
    /// trainerRematchStepCounter low byte; grows while the item is held).
    #[serde(default)]
    pub vs_seeker_steps: u32,
    /// Rematches won per base trainer id (rematch stage tracking).
    #[serde(default)]
    pub rematch_wins: Vec<(String, u32)>,
    /// Escape warp (gSaveBlock1Ptr->escapeWarp): the outdoor tile recorded
    /// when entering an indoor map — DIG / ESCAPE ROPE return here.
    /// (map, x, y).
    #[serde(default)]
    pub escape_warp: Option<(String, i32, i32)>,
    /// Trainer Tower best clear time (seconds) per challenge mode.
    #[serde(default)]
    pub tower_records: Vec<(usize, u32)>,
}

fn default_empty_bag() -> Bag {
    Bag::default()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoulderMove {
    pub map: String,
    pub x: i32,
    pub y: i32,
    pub nx: i32,
    pub ny: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DaycareSlot {
    pub mon: Mon,
    pub steps: u32,
}

fn default_money() -> u32 {
    3000
}

fn default_text_speed() -> u8 {
    1
}

fn default_battle_anim() -> bool {
    true
}

impl SaveState {
    /// JSON round-trip: serialize then deserialize must be lossless.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("save serializes")
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pokedex::Pokedex;

    fn sample_state() -> SaveState {
        let d = Pokedex::load();
        let mut party = vec![Mon::new(&d, "CHARMANDER", 7, &["SCRATCH", "GROWL", "EMBER"])];
        party[0].status = Some(crate::battle::StatusCondition::Sleep(3));
        party[0].exp = 130;
        let mut bag = Bag::starter();
        bag.take("POKE_BALL");
        bag.add("GREAT_BALL", 2);
        SaveState {
            berry_powder: 0,
            berry_pressing_speeds: [0; 4],
            ledges_hopped: 3,
            map: "Route1".into(),
            x: 12,
            y: 6,
            facing: FACING_RIGHT,
            party,
            vars: Vec::new(),
            start_menu_opened: false,
            bag,
            defeated_trainers: vec!["BUG_CATCHER_SAMMY".into()],
            picked_items: vec!["MtMoon_1F_EventScript_ItemParalyzeHeal".into()],
            money: 3000,
            player_name: "RED".into(),
            player_female: false,
            rival_name: "BLUE".into(),
            easy_chat_profile: vec!["MYSTERY".into(), "EVENT".into(), "IS".into(), "EXCITING".into()],
            trainer_id: 0x1234_5678,
            got_bike: false,
            safari_active: false,
            safari_steps: 0,
            coins: 200,
            daycare: None,
            daycare2: None,
            daycare_egg: None,
            hall_of_fame: Vec::new(),
            dex_seen: Vec::new(),
            dex_caught: Vec::new(),
            story_flags: vec!["master_ball".into()],
            flags: vec!["FLAG_HIDE_MEWTWO".into()],
            game_stats: vec![("GAME_STAT_USED_CUT".into(), 2)],
            cut_trees: vec![],
            smashed_rocks: vec![],
            repel_steps: 0,
            running_shoes: false,
            flash_active: true,
            text_speed: 1,
            battle_anim: true,
            // OPTION's window frame (M638): TYPE 1, the default the save block
            // carries until the player picks another.
            frame_type: 0,
            dynamic_warp_origin: None,
            boulder_moves: vec![BoulderMove {
                map: "SeafoamIslands_B4F".into(),
                x: 8,
                y: 18,
                nx: 8,
                ny: 12,
            }],
            pc_mons: Vec::new(),
            pc_boxes: vec![PcBox {
                name: "BOX1".into(),
                wallpaper: 0,
                mons: vec![Mon::new(&d, "RATTATA", 9, &["TACKLE"])],
            }],
            pc_items: Bag::default(),
            last_heal: Some(("PalletTown_PlayersHouse_1F".into(), 4, 6)),
            total_steps: 77,
            play_frames: 0,
            roamer: Some(crate::roamer::RoamerState {
                species: "RAIKOU".into(),
                level: crate::roamer::ROAMER_LEVEL,
                ivs: [3, 3, 3, 3, 3, 3],
                hp: 100,
                personality: Some(0xDEAD_BEEF),
                status: None,
                active: true,
                location: "Route10".into(),
                history: ["Route1".into(), String::new(), String::new()],
            }),
            vs_seeker_steps: 42,
            rematch_wins: vec![("YOUNGSTER_BEN".into(), 1)],
            escape_warp: Some(("Route4".into(), 12, 7)),
            tower_records: vec![(0, 4512)],
        }
    }

    #[test]
    fn save_round_trips_losslessly() {
        let s = sample_state();
        let json = s.to_json();
        let back = SaveState::from_json(&json).expect("parse");
        assert_eq!(s, back, "round-trip must be lossless");
        assert_eq!(back.bag.count("POKE_BALL"), 4);
        assert_eq!(back.party[0].moves.len(), 3);
        assert_eq!(back.party[0].status, Some(crate::battle::StatusCondition::Sleep(3)));
        assert_eq!(back.defeated_trainers, vec!["BUG_CATCHER_SAMMY"]);
        assert_eq!(back.picked_items.len(), 1);
        assert_eq!(back.money, 3000);
    }

    /// Shiny flag round-trips with the party, and old saves without the
    /// field deserialize as non-shiny (compat).
    #[test]
    fn shiny_flag_round_trips_and_defaults_false() {
        let mut s = sample_state();
        s.party[0].shiny = true;
        let back = SaveState::from_json(&s.to_json()).expect("parse");
        assert!(back.party[0].shiny, "shiny survives save round-trip");
        // Stripping the field from the JSON must load as false (old saves).
        // Stripping the field from the JSON must load as false (old saves).
        let json = s.to_json().replace("],\n      \"shiny\": true", "]");
        let legacy = SaveState::from_json(&json).expect("old save parses");
        assert!(!legacy.party[0].shiny, "old save defaults to non-shiny");
    }

    #[test]
    fn corrupt_json_is_rejected() {
        assert!(SaveState::from_json("{ nope").is_err());
        assert!(SaveState::from_json("{}").is_err());
    }
}
