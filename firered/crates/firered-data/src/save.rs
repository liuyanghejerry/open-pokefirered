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
    /// Printed party snapshot: species, personality, egg status.
    #[serde(default)]
    pub trainer_card_photo: Option<Vec<(String, u32, bool)>>,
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
    #[serde(default)]
    pub last_heal_id: Option<String>,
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

/// Optional Studio species identities; older projects have no aliases field.
fn species_aliases() -> &'static std::collections::HashMap<String, String> {
    static ALIASES: std::sync::OnceLock<std::collections::HashMap<String, String>> = std::sync::OnceLock::new();
    ALIASES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Identities {
            #[serde(default)]
            aliases: std::collections::HashMap<String, String>,
        }
        serde_json::from_str::<Identities>(include_str!("../../../assets/editor/species.json"))
            .expect("embedded Studio species identities parse").aliases
    })
}

fn move_aliases() -> &'static std::collections::HashMap<String, String> {
    static ALIASES: std::sync::OnceLock<std::collections::HashMap<String, String>> = std::sync::OnceLock::new();
    ALIASES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Identities {
            #[serde(default)]
            aliases: std::collections::HashMap<String, String>,
        }
        serde_json::from_str::<Identities>(include_str!("../../../assets/move_anims.json"))
            .expect("embedded move identities parse").aliases
    })
}

fn ability_aliases() -> &'static std::collections::HashMap<String,String> {
    static ALIASES: std::sync::OnceLock<std::collections::HashMap<String,String>>=std::sync::OnceLock::new();
    ALIASES.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Document { #[serde(default)] aliases: std::collections::HashMap<String,String> }
        serde_json::from_str::<Document>(include_str!("../../../assets/editor/abilities.json")).expect("Studio ability aliases").aliases
    })
}

fn trainer_aliases() -> &'static std::collections::HashMap<String,String> {
    static ALIASES: std::sync::OnceLock<std::collections::HashMap<String,String>>=std::sync::OnceLock::new();
    ALIASES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Identities { #[serde(default)] aliases: std::collections::HashMap<String,String> }
        serde_json::from_str::<Identities>(include_str!("../../../assets/editor/trainers.json"))
            .expect("embedded trainer identities parse").aliases
    })
}

fn retired_trainers() -> &'static std::collections::HashSet<String> {
    static RETIRED: std::sync::OnceLock<std::collections::HashSet<String>>=std::sync::OnceLock::new();
    RETIRED.get_or_init(|| {
        #[derive(Deserialize)]
        struct Identities { #[serde(default)] retired: std::collections::HashMap<String,serde_json::Value> }
        serde_json::from_str::<Identities>(include_str!("../../../assets/editor/trainers.json"))
            .expect("embedded retired trainer identities parse").retired.into_keys().collect()
    })
}

fn item_aliases() -> &'static std::collections::HashMap<String, String> {
    static ALIASES: std::sync::OnceLock<std::collections::HashMap<String, String>> = std::sync::OnceLock::new();
    ALIASES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Identities {
            #[serde(default)]
            aliases: std::collections::HashMap<String, String>,
        }
        serde_json::from_str::<Identities>(include_str!("../../../assets/editor/items.json"))
            .expect("embedded item identities parse").aliases
    })
}

/// Explicit old-save policy for a deleted custom item. Numeric slots stay reserved.
#[derive(Debug, Clone, Deserialize)]
pub struct RetiredItem {
    pub index: usize,
    pub save_policy: String,
    pub capture_ball: String,
}

fn retired_items() -> &'static std::collections::HashMap<String, RetiredItem> {
    static ITEMS: std::sync::OnceLock<std::collections::HashMap<String, RetiredItem>> = std::sync::OnceLock::new();
    ITEMS.get_or_init(|| {
        #[derive(Deserialize)]
        struct Identities {
            #[serde(default)]
            retired: std::collections::HashMap<String, RetiredItem>,
        }
        serde_json::from_str::<Identities>(include_str!("../../../assets/editor/items.json"))
            .expect("embedded retired item policies parse").retired
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct RetiredMove {
    pub index: usize,
    pub save_policy: String,
}

fn retired_moves() -> &'static std::collections::HashMap<String, RetiredMove> {
    static MOVES: std::sync::OnceLock<std::collections::HashMap<String, RetiredMove>> = std::sync::OnceLock::new();
    MOVES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Identities {
            #[serde(default)]
            retired: std::collections::HashMap<String, RetiredMove>,
        }
        serde_json::from_str::<Identities>(include_str!("../../../assets/move_anims.json"))
            .expect("embedded retired move policies parse").retired
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct RetiredSpecies {
    pub index: usize,
    pub replacement: String,
    pub growth_rate: String,
}

fn retired_species() -> &'static std::collections::HashMap<String, RetiredSpecies> {
    static SPECIES: std::sync::OnceLock<std::collections::HashMap<String, RetiredSpecies>> = std::sync::OnceLock::new();
    SPECIES.get_or_init(|| {
        #[derive(Deserialize)]
        struct Identities {
            #[serde(default)]
            retired: std::collections::HashMap<String, RetiredSpecies>,
        }
        serde_json::from_str::<Identities>(include_str!("../../../assets/editor/species.json"))
            .expect("embedded retired species policies parse").retired
    })
}

impl SaveState {
    /// Preserve trainer victory and rematch progress across identity changes.
    pub fn migrate_retired_trainers(&mut self, retired: &std::collections::HashSet<String>) {
        self.defeated_trainers.retain(|name| !retired.contains(name));
        self.rematch_wins.retain(|(name,_)| !retired.contains(name));
    }

    pub fn migrate_trainer_names(&mut self, aliases: &std::collections::HashMap<String,String>) {
        if aliases.is_empty() { return; }
        let rename=|name: &mut String| { if let Some(new)=aliases.get(name) { *name=new.clone(); } };
        let mut seen=std::collections::HashSet::new();
        for name in &mut self.defeated_trainers { rename(name); }
        self.defeated_trainers.retain(|name| seen.insert(name.clone()));
        // Multiple historic names may converge. Keep the highest completed stage,
        // rather than summing it and inventing wins during a repeated migration.
        let mut rematches: Vec<(String,u32)>=Vec::new();
        for (mut name,wins) in self.rematch_wins.drain(..) {
            rename(&mut name);
            if let Some((_,previous))=rematches.iter_mut().find(|(id,_)| id==&name) { *previous=(*previous).max(wins); }
            else { rematches.push((name,wins)); }
        }
        self.rematch_wins=rematches;
    }

    pub fn migrate_map_names(&mut self, aliases: &std::collections::HashMap<String, String>) {
        let rename = |name: &mut String| { if let Some(new) = aliases.get(name) { *name = new.clone(); } };
        rename(&mut self.map);
        for point in [&mut self.last_heal, &mut self.dynamic_warp_origin, &mut self.escape_warp].into_iter().flatten() {
            rename(&mut point.0);
        }
        for moved in &mut self.boulder_moves { rename(&mut moved.map); }
        if let Some(roamer) = &mut self.roamer {
            rename(&mut roamer.location);
            for name in &mut roamer.history { rename(name); }
        }
    }

    pub fn migrate_retired_maps(&mut self, retired: &std::collections::HashMap<String, crate::maps::RetiredMap>) {
        if let Some(point) = retired.get(&self.map) {
            self.map = point.map.clone(); self.x = point.x; self.y = point.y;
        }
        let relocate = |position: &mut Option<(String,i32,i32)>| -> bool {
            if let Some((name,x,y)) = position {
                if let Some(point) = retired.get(name) {
                    *name=point.map.clone(); *x=point.x; *y=point.y; return true;
                }
            }
            false
        };
        if relocate(&mut self.last_heal) { self.last_heal_id=None; }
        relocate(&mut self.dynamic_warp_origin);
        relocate(&mut self.escape_warp);
        // A stone belonging to a removed map is not a stone on the fallback map.
        self.boulder_moves.retain(|stone| !retired.contains_key(&stone.map));
    }

    /// Rename typed species references without rebuilding individual monsters.
    /// Aliases are flattened by the content transaction before publication.
    pub fn migrate_species_names(&mut self, aliases: &std::collections::HashMap<String, String>) {
        let rename = |name: &mut String| {
            if let Some(new) = aliases.get(name) { *name = new.clone(); }
        };
        self.visit_mons_mut(|mon| rename(&mut mon.species));
        for team in &mut self.hall_of_fame {
            for (species, _) in team { rename(species); }
        }
        if let Some(photo)=&mut self.trainer_card_photo {for (species,_,_) in photo {rename(species);}}
        for records in [&mut self.dex_seen, &mut self.dex_caught] {
            for species in records.iter_mut() { rename(species); }
            let mut seen = std::collections::HashSet::new();
            records.retain(|species| seen.insert(species.clone()));
        }
        if let Some(roamer) = &mut self.roamer { rename(&mut roamer.species); }
    }

    fn visit_mons_mut(&mut self, mut visit: impl FnMut(&mut Mon)) {
        for mon in &mut self.party { visit(mon); }
        for mon in &mut self.pc_mons { visit(mon); }
        for storage in &mut self.pc_boxes {
            for mon in &mut storage.mons { visit(mon); }
        }
        for slot in [&mut self.daycare, &mut self.daycare2].into_iter().flatten() {
            visit(&mut slot.mon);
        }
        if let Some(egg) = &mut self.daycare_egg { visit(egg); }
    }

    /// Keep move-slot order, PP and PP bonuses; only identities change.
    pub fn migrate_move_names(&mut self, aliases: &std::collections::HashMap<String, String>) {
        self.visit_mons_mut(|mon| {
            for (name, _) in &mut mon.moves {
                if let Some(new) = aliases.get(name) { *name = new.clone(); }
            }
            for name in &mut mon.known_moves {
                if let Some(new) = aliases.get(name) { *name = new.clone(); }
            }
            let mut seen = std::collections::HashSet::new();
            mon.known_moves.retain(|name| seen.insert(name.clone()));
        });
    }

    /// Stable identities change without rebuilding inventory or individual monsters.
    pub fn migrate_ability_names(&mut self, aliases: &std::collections::HashMap<String,String>) {
        self.visit_mons_mut(|mon| {
            if let Some(ability)=&mut mon.ability {
                if let Some(new)=aliases.get(ability) {*ability=new.clone();}
            }
        });
    }

    pub fn migrate_item_names(&mut self, aliases: &std::collections::HashMap<String, String>) {
        let rename = |name: &mut String| {
            if let Some(new) = aliases.get(name) { *name = new.clone(); }
        };
        for bag in [&mut self.bag, &mut self.pc_items] {
            for (name, _) in &mut bag.slots { rename(name); }
        }
        self.visit_mons_mut(|mon| {
            if let Some(item) = &mut mon.held_item { rename(item); }
            rename(&mut mon.capture_ball);
        });
    }

    /// Apply only an explicit discard policy; unrelated progress and individuals remain.
    pub fn migrate_retired_items(&mut self, retired: &std::collections::HashMap<String, RetiredItem>) {
        let discard=|name: &str|retired.get(name).is_some_and(|p|p.save_policy=="discard");
        for bag in [&mut self.bag,&mut self.pc_items] {
            bag.slots.retain(|(name,_)|!discard(name));
        }
        self.visit_mons_mut(|mon| {
            if mon.held_item.as_deref().is_some_and(discard) { mon.held_item=None; }
            if let Some(policy)=retired.get(&mon.capture_ball).filter(|p|p.save_policy=="discard") {
                mon.capture_ball=policy.capture_ball.clone();
            }
        });
    }

    /// Forget only selected moves and move each PP bonus with its surviving slot.
    pub fn migrate_retired_moves(&mut self, retired: &std::collections::HashMap<String, RetiredMove>) {
        let forget=|name: &str|retired.get(name).is_some_and(|p|p.save_policy=="forget");
        self.visit_mons_mut(|mon| {
            // No affected slot means preserve even unused PP-bonus bytes as-is.
            if mon.moves.iter().any(|(name,_)|forget(name)) {
                let old_pp=mon.pp_ups;
                let mut bonuses=[0;4];let mut position=0;let mut output=0;
                mon.moves.retain(|(name,_)| {
                    let keep=!forget(name);
                    if keep { if output<4 { bonuses[output]=old_pp.get(position).copied().unwrap_or(0); } output+=1; }
                    position+=1;keep
                });
                mon.pp_ups=bonuses;
            }
            mon.known_moves.retain(|name|!forget(name));
        });
    }

    /// Replace a retired species without replacing any saved individual.
    pub fn migrate_retired_species(&mut self, retired: &std::collections::HashMap<String, RetiredSpecies>, dex: &crate::Pokedex) {
        if retired.is_empty() { return; }
        let growth=crate::Growth::load();
        self.visit_mons_mut(|mon| {
            let Some(policy)=retired.get(&mon.species) else { return; };
            let target=dex.species(&policy.replacement).expect("validated replacement species");
            let old_hp=mon.hp;let old_max=mon.max_hp;let nature=mon.nature;
            let old_floor=crate::Growth::exp_for_growth(&policy.growth_rate,mon.level);
            let new_floor=growth.exp_for_level(&policy.replacement,mon.level);
            let progress=if mon.level>=100 {0} else {
                let old_span=crate::Growth::exp_for_growth(&policy.growth_rate,mon.level+1).saturating_sub(old_floor).max(1);
                let new_span=growth.exp_for_level(&policy.replacement,mon.level+1).saturating_sub(new_floor);
                ((mon.exp.saturating_sub(old_floor).min(old_span-1) as u64 * new_span as u64)/old_span as u64) as u32
            };
            mon.species=policy.replacement.clone();mon.exp=new_floor+progress;
            mon.type_ids=target.types.iter().filter_map(|t|dex.type_id(t)).collect();
            // Reuse the species ability/gender rules while retaining the saved nature.
            mon.apply_personality(mon.personality,dex);mon.nature=nature;growth.recalc_stats(mon,dex);
            mon.hp=if old_hp==0 {0} else {((old_hp as u64 * mon.max_hp as u64)/old_max.max(1) as u64).max(1).min(mon.max_hp as u64) as u16};
        });
        let rename=|name: &mut String| {if let Some(policy)=retired.get(name){*name=policy.replacement.clone();}};
        for team in &mut self.hall_of_fame {for (name,_) in team {rename(name);}}
        if let Some(photo)=&mut self.trainer_card_photo {for (species,_,_) in photo {rename(species);}}
        for records in [&mut self.dex_seen,&mut self.dex_caught] {
            for name in records.iter_mut(){rename(name);}
            let mut seen=std::collections::HashSet::new();records.retain(|name|seen.insert(name.clone()));
        }
        if let Some(roamer)=&mut self.roamer {
            if let Some(policy)=retired.get(&roamer.species) {
                roamer.species=policy.replacement.clone();
                let mon=Mon::new_with_ivs(dex,&roamer.species,roamer.level,&[],roamer.ivs);
                roamer.hp=roamer.hp.min(mon.max_hp);
            }
        }
    }

    pub fn migrated_content(&self) -> std::borrow::Cow<'_, Self> {
        let maps = crate::maps::map_aliases();
        let species = species_aliases();
        let moves = move_aliases();
        let items = item_aliases();
        let abilities = ability_aliases();
        let trainers = trainer_aliases();
        let removed_trainers = retired_trainers();
        let retired = retired_items();
        let forgotten = retired_moves();
        let replaced = retired_species();
        if removed_trainers.is_empty() && trainers.is_empty() && maps.is_empty() && species.is_empty() && moves.is_empty() && items.is_empty() && abilities.is_empty() && retired.is_empty() && forgotten.is_empty() && replaced.is_empty() { return std::borrow::Cow::Borrowed(self); }
        let mut result = self.clone();
        result.migrate_retired_maps(crate::maps::retired_maps());
        result.migrate_map_names(maps);
        result.migrate_species_names(species);
        result.migrate_retired_species(replaced,crate::Pokedex::shared());
        result.migrate_move_names(moves);
        result.migrate_retired_moves(forgotten);
        result.migrate_item_names(items);
        result.migrate_ability_names(abilities);
        result.migrate_trainer_names(trainers);
        result.migrate_retired_trainers(removed_trainers);
        result.migrate_retired_items(retired);
        std::borrow::Cow::Owned(result)
    }

    pub fn migrated_maps(&self) -> std::borrow::Cow<'_, Self> {
        self.migrated_content()
    }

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
            trainer_card_photo: None,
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
            last_heal_id: None,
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
    fn trainer_retirement_forgets_only_selected_progress() {
        let mut saved=sample_state();saved.defeated_trainers.push("STUDIO_REMOVED".into());
        saved.rematch_wins.push(("STUDIO_REMOVED".into(),5));
        let expected=sample_state();let retired=["STUDIO_REMOVED".into()].into_iter().collect();
        saved.migrate_retired_trainers(&retired);assert_eq!(saved,expected);
        let mut loaded=SaveState::from_json(&saved.to_json()).unwrap();loaded.migrate_retired_trainers(&retired);assert_eq!(loaded,expected);
    }

    #[test]
    fn trainer_identity_migration_keeps_wins_and_other_progress() {
        let mut saved=sample_state();
        saved.defeated_trainers=vec!["STUDIO_FORMER".into(),"BUG_CATCHER_SAMMY".into(),"STUDIO_CURRENT".into()];
        saved.rematch_wins=vec![("STUDIO_FORMER".into(),3),("YOUNGSTER_BEN".into(),1),("STUDIO_CURRENT".into(),2)];
        saved.player_name="STUDIO_FORMER".into();
        let mut expected=saved.clone();
        expected.defeated_trainers=vec!["STUDIO_CURRENT".into(),"BUG_CATCHER_SAMMY".into()];
        expected.rematch_wins=vec![("STUDIO_CURRENT".into(),3),("YOUNGSTER_BEN".into(),1)];
        let aliases=[("STUDIO_FORMER".into(),"STUDIO_CURRENT".into())].into_iter().collect();
        saved.migrate_trainer_names(&aliases);assert_eq!(saved,expected);
        let mut loaded=SaveState::from_json(&saved.to_json()).unwrap();
        loaded.migrate_trainer_names(&aliases);assert_eq!(loaded,expected);
    }

    #[test]
    fn ability_identity_migration_preserves_all_individual_fields() {
        let mut saved=sample_state();
        let mut mon=saved.party[0].clone();mon.ability=Some("STUDIO_OLD".into());
        saved.party=vec![mon.clone()];saved.pc_mons=vec![mon.clone()];
        saved.pc_boxes[0].mons=vec![mon.clone()];
        saved.daycare=Some(DaycareSlot{mon:mon.clone(),steps:123});
        saved.daycare2=Some(DaycareSlot{mon:mon.clone(),steps:456});saved.daycare_egg=Some(mon.clone());
        let mut expected=saved.clone();expected.visit_mons_mut(|m|m.ability=Some("STUDIO_NEW".into()));
        let aliases=std::collections::HashMap::from([("STUDIO_OLD".into(),"STUDIO_NEW".into())]);
        saved.migrate_ability_names(&aliases);
        assert_eq!(saved.to_json(),expected.to_json());
        let mut restored=SaveState::from_json(&saved.to_json()).unwrap();restored.migrate_ability_names(&aliases);
        assert_eq!(restored.to_json(),expected.to_json());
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
    fn retired_moves_keep_pp_bonuses_with_remaining_slots_and_all_storage() {
        let old="STUDIO_FORGET_SAVE_FIXTURE";let mut saved=sample_state();
        let mon=&mut saved.party[0];mon.moves=vec![(old.into(),3),("TACKLE".into(),7),(old.into(),9),("GROWL".into(),0)];
        mon.pp_ups=[3,2,1,3];mon.known_moves=vec![old.into(),"TACKLE".into(),"GROWL".into()];mon.nickname=old.into();
        let individual=mon.clone();saved.pc_mons=vec![individual.clone()];
        saved.pc_boxes=vec![PcBox{name:old.into(),wallpaper:2,mons:vec![individual.clone()]}];
        saved.daycare=Some(DaycareSlot{mon:individual.clone(),steps:34});
        saved.daycare2=Some(DaycareSlot{mon:individual.clone(),steps:56});saved.daycare_egg=Some(individual);
        let mut expected=saved.clone();expected.visit_mons_mut(|m|{m.moves=vec![("TACKLE".into(),7),("GROWL".into(),0)];m.pp_ups=[2,3,0,0];m.known_moves=vec!["TACKLE".into(),"GROWL".into()];});
        let policies=[(old.into(),RetiredMove{index:999,save_policy:"forget".into()})].into_iter().collect();
        saved.migrate_retired_moves(&policies);assert_eq!(saved,expected);
        saved.migrate_retired_moves(&policies);assert_eq!(saved,expected);
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(),saved);
        let mut empty=sample_state();empty.party[0].moves=vec![(old.into(),9)];empty.party[0].pp_ups=[3,0,0,0];
        empty.migrate_retired_moves(&policies);assert!(empty.party[0].moves.is_empty());assert_eq!(empty.party[0].pp_ups,[0;4]);
        let untouched=sample_state();let mut unchanged=untouched.clone();unchanged.migrate_retired_moves(&policies);assert_eq!(unchanged,untouched);
    }

    #[test]
    fn retired_items_discard_only_selected_inventory_and_preserve_individuals() {
        let mut saved=sample_state();let old="STUDIO_RETIRED";
        saved.bag.slots=vec![("POTION".into(),7),(old.into(),999)];
        saved.pc_items=Bag::pc();saved.pc_items.slots=vec![(old.into(),42),("ANTIDOTE".into(),3)];
        let mon=&mut saved.party[0];mon.held_item=Some(old.into());mon.capture_ball=old.into();mon.nickname=old.into();
        let individual=mon.clone();saved.pc_mons=vec![individual.clone()];
        saved.pc_boxes=vec![PcBox{name:old.into(),wallpaper:2,mons:vec![individual.clone()]}];
        saved.daycare=Some(DaycareSlot{mon:individual.clone(),steps:34});
        saved.daycare2=Some(DaycareSlot{mon:individual.clone(),steps:56});saved.daycare_egg=Some(individual);
        saved.picked_items.push(old.into());
        let mut expected=saved.clone();expected.bag.slots.pop();expected.pc_items.slots.remove(0);
        expected.visit_mons_mut(|m|{m.held_item=None;m.capture_ball="GREAT_BALL".into();});
        let policies=[(old.into(),RetiredItem{index:999,save_policy:"discard".into(),capture_ball:"GREAT_BALL".into()})].into_iter().collect();
        saved.migrate_retired_items(&policies);assert_eq!(saved,expected);
        saved.migrate_retired_items(&policies);assert_eq!(saved,expected);
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(),saved);
        let mut renamed=sample_state();renamed.bag.slots=vec![("STUDIO_PREVIOUS".into(),12)];
        renamed.migrate_item_names(&[("STUDIO_PREVIOUS".into(),old.into())].into_iter().collect());
        renamed.migrate_retired_items(&policies);assert!(renamed.bag.slots.is_empty());
    }

    #[test]
    fn item_rename_preserves_inventory_counts_and_all_mon_storage() {
        let mut saved=sample_state();let old="STUDIO_OLD_ITEM";let new="STUDIO_NEW_ITEM";
        saved.bag.slots=vec![(old.into(),999),("POTION".into(),7)];
        saved.pc_items=Bag::pc();saved.pc_items.slots=vec![("POTION".into(),3),(old.into(),42)];
        let mon=&mut saved.party[0];mon.held_item=Some(old.into());mon.capture_ball=old.into();mon.nickname=old.into();
        let before_mon=mon.clone();saved.pc_mons=vec![before_mon.clone()];
        saved.pc_boxes=vec![PcBox{name:old.into(),wallpaper:2,mons:vec![before_mon.clone()]}];
        saved.daycare=Some(DaycareSlot{mon:before_mon.clone(),steps:34});
        saved.daycare2=Some(DaycareSlot{mon:before_mon.clone(),steps:56});
        saved.daycare_egg=Some(before_mon.clone());saved.picked_items.push(old.into());
        let mut expected=saved.clone();expected.bag.slots[0].0=new.into();expected.pc_items.slots[1].0=new.into();
        expected.visit_mons_mut(|m|{m.held_item=Some(new.into());m.capture_ball=new.into();});
        let aliases=[(old.into(),new.into())].into_iter().collect();
        saved.migrate_item_names(&aliases);assert_eq!(saved,expected);
        saved.migrate_item_names(&aliases);assert_eq!(saved,expected);
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(),saved);
    }

    #[test]
    fn move_rename_preserves_slots_pp_and_every_stored_individual() {
        let mut saved=sample_state();let old="STUDIO_OLD_MOVE";let new="STUDIO_NEW_MOVE";
        let mon=&mut saved.party[0];mon.moves=vec![(old.into(),0),("GROWL".into(),7),(old.into(),12)];
        mon.pp_ups=[3,1,2,0];mon.known_moves=vec![old.into(),new.into(),"GROWL".into()];
        mon.nickname=old.into();let before_mon=mon.clone();
        saved.pc_mons=vec![before_mon.clone()];
        saved.pc_boxes=vec![PcBox{name:old.into(),wallpaper:2,mons:vec![before_mon.clone()]}];
        saved.daycare=Some(DaycareSlot{mon:before_mon.clone(),steps:34});
        saved.daycare2=Some(DaycareSlot{mon:before_mon.clone(),steps:56});
        saved.daycare_egg=Some(before_mon.clone());
        let aliases=[(old.into(),new.into())].into_iter().collect();
        let mut expected=before_mon;
        expected.moves[0].0=new.into();expected.moves[2].0=new.into();
        expected.known_moves=vec![new.into(),"GROWL".into()];
        let mut wanted=saved.clone();wanted.visit_mons_mut(|mon|*mon=expected.clone());
        saved.migrate_move_names(&aliases);assert_eq!(saved,wanted);
        saved.migrate_move_names(&aliases);assert_eq!(saved,wanted);
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(),saved);
    }

    #[test]
    fn retired_species_preserve_individuals_across_all_storage() {
        let dex=Pokedex::load();let growth=crate::Growth::load();
        let mut saved=sample_state();let old="STUDIO_RETIRED_SPECIES";
        let mut individual=Mon::new_with_ivs(&dex,"CHARMANDER",30,&["SCRATCH","GROWL"],[1,2,3,4,5,6]);
        individual.species=old.into();individual.nickname=old.into();individual.ot_name=old.into();
        individual.evs=[20,40,60,80,100,120];individual.nature=3;individual.personality=0x12345678;
        individual.held_item=Some("ORAN_BERRY".into());individual.pp_ups=[1,2,0,0];
        individual.hp=individual.max_hp/2;individual.status=Some(crate::battle::StatusCondition::Sleep(2));
        // FAST curve at level 30: 21600; next-level span 2232; exactly halfway.
        individual.exp=22716;
        saved.party=vec![individual.clone()];saved.pc_mons=vec![individual.clone()];
        saved.pc_boxes[0].mons=vec![individual.clone()];
        saved.daycare=Some(DaycareSlot{mon:individual.clone(),steps:123});
        saved.daycare2=Some(DaycareSlot{mon:individual.clone(),steps:456});
        let mut egg=individual.clone();egg.is_egg=true;egg.egg_steps=17;
        saved.daycare_egg=Some(egg);
        saved.dex_seen=vec![old.into(),"PIKACHU".into(),"BULBASAUR".into()];
        saved.dex_caught=vec!["BULBASAUR".into(),old.into()];
        saved.hall_of_fame=vec![vec![(old.into(),30)]];
        saved.trainer_card_photo=Some(vec![(old.into(),123,true)]);
        saved.roamer.as_mut().unwrap().species=old.into();
        let before=saved.clone();
        let retired=[(old.into(),RetiredSpecies{index:999,replacement:"BULBASAUR".into(),growth_rate:"GROWTH_FAST".into()})].into_iter().collect();
        saved.migrate_retired_species(&retired,&dex);
        let target=dex.species("BULBASAUR").unwrap();
        for mon in [&saved.party[0],&saved.pc_mons[0],&saved.pc_boxes[0].mons[0],
            &saved.daycare.as_ref().unwrap().mon,&saved.daycare2.as_ref().unwrap().mon,saved.daycare_egg.as_ref().unwrap()] {
            assert_eq!(mon.species,"BULBASAUR");assert_eq!(mon.level,30);
            // MEDIUM_SLOW level 30 is 21760, next span 2535; fractional EXP floors.
            assert_eq!(mon.exp,23027);
            assert_eq!(mon.type_ids,target.types.iter().filter_map(|t|dex.type_id(t)).collect::<Vec<_>>());
            let mut expected=individual.clone();expected.species="BULBASAUR".into();
            expected.type_ids=mon.type_ids.clone();expected.exp=23027;
            expected.apply_personality(individual.personality,&dex);expected.nature=individual.nature;
            growth.recalc_stats(&mut expected,&dex);
            expected.hp=((individual.hp as u64*expected.max_hp as u64)/individual.max_hp as u64).max(1) as u16;
            expected.is_egg=mon.is_egg;expected.egg_steps=mon.egg_steps;
            assert_eq!(mon,&expected,"all other individual fields must survive");
        }
        assert!(saved.daycare_egg.as_ref().unwrap().is_egg);assert_eq!(saved.daycare_egg.as_ref().unwrap().egg_steps,17);
        assert_eq!(saved.daycare.as_ref().unwrap().steps,123);assert_eq!(saved.daycare2.as_ref().unwrap().steps,456);
        assert_eq!(saved.dex_seen,vec!["BULBASAUR","PIKACHU"]);assert_eq!(saved.dex_caught,vec!["BULBASAUR"]);
        assert_eq!(saved.hall_of_fame,vec![vec![("BULBASAUR".into(),30)]]);
        assert_eq!(saved.trainer_card_photo,Some(vec![("BULBASAUR".into(),123,true)]));
        let mut expected_roamer=before.roamer.clone();let r=expected_roamer.as_mut().unwrap();
        r.species="BULBASAUR".into();r.hp=r.hp.min(Mon::new_with_ivs(&dex,"BULBASAUR",r.level,&[],r.ivs).max_hp);
        assert_eq!(saved.roamer,expected_roamer);assert_eq!(saved.bag,before.bag);assert_eq!(saved.flags,before.flags);
        let once=saved.clone();saved.migrate_retired_species(&retired,&dex);assert_eq!(saved,once);
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(),saved);
        for (hp,level,target) in [(0,30,"BULBASAUR"),(1,30,"SHEDINJA"),(2,100,"BULBASAUR")] {
            let mut boundary=before.clone();boundary.party[0].hp=hp;boundary.party[0].level=level;
            boundary.party[0].exp=u32::MAX;
            let rules=[(old.into(),RetiredSpecies{index:999,replacement:target.into(),growth_rate:"GROWTH_FAST".into()})].into_iter().collect();
            boundary.migrate_retired_species(&rules,&dex);let mon=&boundary.party[0];
            assert_eq!(mon.hp==0,hp==0);assert!(mon.hp<=mon.max_hp);
            if target=="SHEDINJA" {assert_eq!(mon.hp,1);}
            if level==100 {assert_eq!(mon.exp,growth.exp_for_level(target,100));}
            else {assert!(mon.exp<growth.exp_for_level(target,level+1));}
        }
    }

    #[test]
    fn species_rename_migrates_all_storage_without_changing_individuals_or_prose() {
        let mut saved = sample_state();
        let old = "STUDIO_OLD_SPECIES";
        let new = "STUDIO_NEW_SPECIES";
        let mon = &mut saved.party[0];
        mon.species = old.into(); mon.nickname = old.into(); mon.ot_name = old.into();
        mon.is_egg = true; mon.egg_steps = 17; mon.ivs = [1, 2, 3, 4, 5, 6];
        let before_mon = mon.clone();
        saved.pc_mons = vec![before_mon.clone()];
        saved.pc_boxes = vec![PcBox { name: old.into(), wallpaper: 3, mons: vec![before_mon.clone()] }];
        saved.daycare = Some(DaycareSlot { mon: before_mon.clone(), steps: 123 });
        saved.daycare2 = Some(DaycareSlot { mon: before_mon.clone(), steps: 456 });
        saved.daycare_egg = Some(before_mon.clone());
        saved.hall_of_fame = vec![vec![(old.into(), 70), ("PIKACHU".into(), 50)]];
        saved.trainer_card_photo=Some(vec![(old.into(),456,false)]);
        saved.dex_seen = vec![old.into(), "PIKACHU".into(), new.into()];
        saved.dex_caught = vec![new.into(), old.into()];
        saved.roamer.as_mut().unwrap().species = old.into();
        saved.story_flags.push(old.into()); saved.map = old.into();
        let before = saved.clone();
        let aliases = [(old.into(), new.into())].into_iter().collect();
        saved.migrate_species_names(&aliases);
        let mut expected_mon = before_mon; expected_mon.species = new.into();
        for mon in [&saved.party[0], &saved.pc_mons[0], &saved.pc_boxes[0].mons[0],
            &saved.daycare.as_ref().unwrap().mon, &saved.daycare2.as_ref().unwrap().mon,
            saved.daycare_egg.as_ref().unwrap()] { assert_eq!(mon, &expected_mon); }
        assert_eq!(saved.daycare.as_ref().unwrap().steps, 123);
        assert_eq!(saved.daycare2.as_ref().unwrap().steps, 456);
        assert_eq!(saved.pc_boxes[0].name, old);
        assert_eq!(saved.hall_of_fame, vec![vec![(new.into(), 70), ("PIKACHU".into(), 50)]]);
        assert_eq!(saved.trainer_card_photo,Some(vec![(new.into(),456,false)]));
        assert_eq!(saved.dex_seen, vec![new, "PIKACHU"]);
        assert_eq!(saved.dex_caught, vec![new]);
        let mut expected_roamer = before.roamer.clone();
        expected_roamer.as_mut().unwrap().species = new.into();
        assert_eq!(saved.roamer, expected_roamer);
        assert_eq!(saved.story_flags, before.story_flags); assert_eq!(saved.map, before.map);
        assert_eq!(saved.bag, before.bag); assert_eq!(saved.vars, before.vars);
        let migrated = saved.clone(); saved.migrate_species_names(&aliases);
        assert_eq!(saved, migrated);
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(), saved);
        // Unconfigured projects keep the original save borrowed and unchanged.
        if species_aliases().is_empty() && crate::maps::map_aliases().is_empty() && move_aliases().is_empty() {
            assert!(matches!(before.migrated_content(), std::borrow::Cow::Borrowed(_)));
        }
    }

    #[test]
    fn map_rename_migrates_all_typed_save_positions_only_once() {
        let mut saved = sample_state();
        saved.map = "Studio_Old".into();
        saved.last_heal = Some(("Studio_Old".into(), 2, 3));
        saved.dynamic_warp_origin = Some(("Studio_Old".into(), 4, 5));
        saved.escape_warp = Some(("Studio_Old".into(), 6, 7));
        saved.boulder_moves[0].map = "Studio_Old".into();
        saved.roamer.as_mut().unwrap().location = "Studio_Old".into();
        saved.roamer.as_mut().unwrap().history[1] = "Studio_Old".into();
        saved.picked_items.push("Studio_Old".into());
        let aliases = [("Studio_Old".into(), "Studio_New".into())].into_iter().collect();
        let before = saved.clone();
        saved.migrate_map_names(&aliases);
        assert_eq!(saved.map, "Studio_New");
        assert_eq!(saved.last_heal.as_ref().unwrap(), &("Studio_New".into(),2,3));
        assert_eq!(saved.dynamic_warp_origin.as_ref().unwrap().0,"Studio_New");
        assert_eq!(saved.escape_warp.as_ref().unwrap().0,"Studio_New");
        assert_eq!(saved.boulder_moves[0].map,"Studio_New");
        assert_eq!(saved.roamer.as_ref().unwrap().location,"Studio_New");
        assert_eq!(saved.roamer.as_ref().unwrap().history[1],"Studio_New");
        assert_eq!(saved.picked_items,before.picked_items);
        assert_eq!(saved.party,before.party);
        let once=saved.clone();saved.migrate_map_names(&aliases);assert_eq!(saved,once);
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(),saved);
    }

    #[test]
    fn removed_maps_relocate_returns_and_discard_only_their_stones() {
        let mut saved=sample_state();
        saved.map="Studio_Removed".into();saved.x=200;saved.y=200;
        saved.last_heal=Some(("Studio_Removed".into(),100,100));saved.last_heal_id=Some("OLD_HEAL".into());
        saved.dynamic_warp_origin=Some(("Studio_Removed".into(),99,99));
        saved.escape_warp=Some(("Studio_Removed".into(),88,88));
        saved.boulder_moves.push(BoulderMove{map:"Studio_Removed".into(),x:1,y:1,nx:2,ny:2});
        let before=saved.clone();
        let retired=[("Studio_Removed".into(),crate::maps::RetiredMap{map:"Studio_Safe".into(),x:3,y:4})].into_iter().collect();
        saved.migrate_retired_maps(&retired);
        assert_eq!((&*saved.map,saved.x,saved.y),("Studio_Safe",3,4));
        for point in [&saved.last_heal,&saved.dynamic_warp_origin,&saved.escape_warp] {assert_eq!(point.as_ref().unwrap(),&("Studio_Safe".into(),3,4));}
        assert_eq!(saved.last_heal_id,None);assert_eq!(saved.boulder_moves.len(),1);
        assert_eq!(saved.boulder_moves[0],before.boulder_moves[0]);
        assert_eq!(saved.party,before.party);assert_eq!(saved.flags,before.flags);
        let once=saved.clone();saved.migrate_retired_maps(&retired);assert_eq!(saved,once);
    }

    #[test]
    fn corrupt_json_is_rejected() {
        assert!(SaveState::from_json("{ nope").is_err());
        assert!(SaveState::from_json("{}").is_err());
    }
}
