//! Persistent save state: what a save file contains and how it round-trips.
//! File I/O lives in the app (the data crate stays I/O-free); this module only
//! defines the serialized shape and sanity checks.

use crate::items::Bag;
use crate::pokedex::Mon;
use serde::{Deserialize, Serialize};

fn trainer_card_record_is_zero(value: &u16) -> bool { *value == 0 }

/// HandleSetPokedexFlag stores the first seen / first caught personalities.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DexPersonalities {
    pub unown: u32,
    pub spinda: u32,
}

impl DexPersonalities {
    pub fn get(self, species: &str) -> u32 {
        match species { "UNOWN" => self.unown, "SPINDA" => self.spinda, _ => 0 }
    }
    pub fn set(&mut self, species: &str, personality: u32) {
        match species { "UNOWN" => self.unown = personality, "SPINDA" => self.spinda = personality, _ => {} }
    }
}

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
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PcBox {
    pub name: String,
    #[serde(default)]
    pub wallpaper: u8,
    pub mons: Vec<Mon>,
    /// Physical cells occupied by `mons`, in increasing order. A box has
    /// thirty fixed cells: removing cell 0 must not move cell 29 to cell 28.
    /// Missing maps in legacy saves mean the old packed cells 0..mons.len().
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slot_positions: Vec<u8>,
}

fn deserialize_pc_box_slots<'de, D>(deserializer: D) -> Result<Option<Vec<u8>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // Missing is legacy; a present null is malformed, not another spelling
    // of a missing map. Vec's deserializer also rejects non-byte cells.
    Vec::<u8>::deserialize(deserializer).map(Some)
}

impl<'de> Deserialize<'de> for PcBox {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct StoredBox {
            name: String,
            #[serde(default)]
            wallpaper: u8,
            mons: Vec<Mon>,
            #[serde(default, deserialize_with = "deserialize_pc_box_slots")]
            slot_positions: Option<Vec<u8>>,
        }

        let stored = StoredBox::deserialize(deserializer)?;
        if stored.mons.len() > PC_BOX_CAPACITY {
            return Err(serde::de::Error::custom("PC box contains more than 30 Pokemon"));
        }
        let positions = stored.slot_positions.unwrap_or_else(|| {
            (0..stored.mons.len()).map(|slot| slot as u8).collect()
        });
        if positions.len() != stored.mons.len() {
            return Err(serde::de::Error::custom("PC box slot map must match Pokemon count"));
        }
        let mut seen = [false; PC_BOX_CAPACITY];
        for &slot in &positions {
            let slot = usize::from(slot);
            if slot >= PC_BOX_CAPACITY {
                return Err(serde::de::Error::custom("PC box slot must be in 0..30"));
            }
            if seen[slot] {
                return Err(serde::de::Error::custom("PC box slots must be unique"));
            }
            seen[slot] = true;
        }
        // Sort the single Mon payload together with its cell. Never sort the
        // map alone, which would silently assign every mon to a different cell.
        let mut cells: Vec<_> = positions.into_iter().zip(stored.mons).collect();
        cells.sort_unstable_by_key(|(slot, _)| *slot);
        let (slot_positions, mons) = cells.into_iter().unzip();
        Ok(Self { name: stored.name, wallpaper: stored.wallpaper, mons, slot_positions })
    }
}

impl PcBox {
    /// Build the `box_id`-th default box.
    pub fn new_default(box_id: usize) -> Self {
        Self {
            name: format!("BOX{}", box_id + 1),
            wallpaper: (box_id % 4) as u8,
            mons: Vec::new(),
            slot_positions: Vec::new(),
        }
    }

    fn valid_slot_map(&self) -> bool {
        self.mons.len() <= PC_BOX_CAPACITY
            && (self.slot_positions.is_empty()
                || (self.slot_positions.len() == self.mons.len()
                    && self.slot_positions.iter().all(|&slot| usize::from(slot) < PC_BOX_CAPACITY)
                    && self.slot_positions.windows(2).all(|pair| pair[0] < pair[1])))
    }

    fn content_index(&self, slot: usize) -> Option<usize> {
        if slot >= PC_BOX_CAPACITY || !self.valid_slot_map() {
            return None;
        }
        if self.slot_positions.is_empty() {
            // Also permits old in-memory packed literals. The first mutation
            // materializes their map, exactly like deserializing an old save.
            (slot < self.mons.len()).then_some(slot)
        } else {
            self.slot_positions.binary_search(&(slot as u8)).ok()
        }
    }

    fn materialize_legacy_slots(&mut self) {
        if self.slot_positions.is_empty() {
            self.slot_positions = (0..self.mons.len()).map(|slot| slot as u8).collect();
        }
    }

    /// Read one physical box cell. Empty and out-of-range cells have no mon.
    pub fn get_slot(&self, slot: usize) -> Option<&Mon> {
        self.content_index(slot).and_then(|index| self.mons.get(index))
    }

    pub fn get_slot_mut(&mut self, slot: usize) -> Option<&mut Mon> {
        self.content_index(slot).and_then(|index| self.mons.get_mut(index))
    }

    /// Clear only this physical cell; all other mons retain their cell IDs.
    pub fn remove_slot(&mut self, slot: usize) -> Option<Mon> {
        let index = self.content_index(slot)?;
        self.materialize_legacy_slots();
        self.slot_positions.remove(index);
        Some(self.mons.remove(index))
    }

    /// Place a mon into a physical cell, returning its previous occupant for
    /// SHIFT. Invalid cells/maps return the supplied mon without any mutation.
    pub fn insert_slot(&mut self, slot: usize, mon: Mon) -> Result<Option<Mon>, Mon> {
        if slot >= PC_BOX_CAPACITY || !self.valid_slot_map() {
            return Err(mon);
        }
        self.materialize_legacy_slots();
        match self.slot_positions.binary_search(&(slot as u8)) {
            Ok(index) => Ok(Some(std::mem::replace(&mut self.mons[index], mon))),
            Err(index) => {
                self.slot_positions.insert(index, slot as u8);
                self.mons.insert(index, mon);
                Ok(None)
            }
        }
    }

    /// Original GetFirstFreeBoxSpot scans cells 0 through 29, including holes.
    pub fn first_free_slot(&self) -> Option<usize> {
        if !self.valid_slot_map() {
            return None;
        }
        (0..PC_BOX_CAPACITY).find(|&slot| self.get_slot(slot).is_none())
    }

    /// Existing mons and their physical cell IDs, in increasing cell order.
    pub fn occupied_slots(&self) -> impl Iterator<Item = (usize, &Mon)> {
        let valid = self.valid_slot_map();
        self.mons.iter().enumerate().filter_map(move |(index, mon)| {
            if !valid {
                None
            } else {
                let slot = self.slot_positions.get(index).map_or(index, |&slot| usize::from(slot));
                Some((slot, mon))
            }
        })
    }
}

/// Symbolic template mutations used by the current field runtime. Continue
/// retains these; ordinary map entry discards them. This is not the complete
/// native 64-slot ObjectTemplates save-block representation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectTemplateWrite {
    Position(i32, i32),
    Movement(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveState {
    /// Asset map name (registry key).
    pub map: String,
    /// Native SaveBlock1.location.warpId; absent legacy saves have no identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location_warp_id: Option<i8>,
    /// Player metatile position.
    pub x: i32,
    pub y: i32,
    /// 0=down 1=up 2=left 3=right.
    pub facing: u8,
    pub party: Vec<Mon>,
    /// Original sixteen 34-byte Mail records. Missing legacy identity stays
    /// unknown; loading must not construct sender metadata from inline words
    /// or the current player. Explicit records retain all empty/stale bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_mail: Option<crate::native_mail::NativeMailBank>,
    pub bag: Bag,
    /// SaveBlock1.registeredItem: field SELECT must survive ordinary SAVE and
    /// Continue. The item's stable asset key follows the bag's representation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registered_item: Option<String>,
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
    /// `gSaveBlock2Ptr->berryPick.berriesPicked`, the best Dodrio picking
    /// result. This is independent of Berry Crush powder and points.
    #[serde(default, skip_serializing_if = "trainer_card_record_is_zero")]
    pub berry_picking_best: u16,
    /// `gSaveBlock2Ptr->pokeJump.jumpsInRow`, the best Pokémon Jump chain.
    /// Both minigame bests >=200 award the fourth FireRed card star.
    #[serde(default, skip_serializing_if = "trainer_card_record_is_zero")]
    pub pokemon_jump_best: u16,
    /// Player name (empty = unset; UI falls back to RED).
    #[serde(default)]
    pub player_name: String,
    /// `gSaveBlock1Ptr->easyChatProfile` (M742): the four Easy Chat words the
    /// Pewter Center's "Mystery Event Club" woman records — the profile
    /// template's `numColumns * numRows` (`TRAINER_CARD_PROFILE_LENGTH`).
    #[serde(default)]
    pub easy_chat_profile: Vec<String>,
    /// Native identity is independent of the legacy display strings. Missing
    /// or per-slot unknown hints never infer an ID from duplicate spellings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub easy_chat_profile_native_hints: Option<[Option<u16>; 4]>,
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
    #[serde(default, deserialize_with = "deserialize_hall_of_fame_component")]
    pub hall_of_fame: Vec<Vec<(String, u8)>>,
    /// Full native identities aligned with the legacy history. None means an
    /// old species/level-only team whose missing identity is not fabricated.
    #[serde(default, deserialize_with = "deserialize_hall_of_fame_component", skip_serializing_if = "Vec::is_empty")]
    pub hall_of_fame_records: Vec<Option<crate::hall_of_fame::HallOfFameTeam>>,
    /// Pokédex: species seen / caught (by id).
    #[serde(default)]
    pub dex_seen: Vec<String>,
    #[serde(default)]
    pub dex_caught: Vec<String>,
    #[serde(default)]
    pub dex_personalities: DexPersonalities,
    /// SaveBlock2.pokedex.nationalMagic is independent of the flag and var.
    /// None identifies older host saves which did not store this byte; an
    /// explicit zero must survive saving, including a partial upgrade state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub national_dex_magic: Option<u8>,
    /// One-time story flags ("master_ball", "lapras_given", ...).
    #[serde(default)]
    pub story_flags: Vec<String>,
    /// `gSaveBlock2Ptr->gameStats` (M574): `(GAME_STAT_* name, count)` for the
    /// counters that are not zero — `incrementgamestat`'s table.
    #[serde(default)]
    pub game_stats: Vec<(String, u32)>,
    /// The decomp flag layer (`gSaveBlock1Ptr->flags`, M567): the `FLAG_*`
    /// names that are set, sorted. Stored as names rather than numbers so a
    /// save survives a flag-table reshuffle. TEMP flags are part of this
    /// save block too; ordinary transitions clear them separately.
    #[serde(default)]
    pub flags: Vec<String>,
    /// Script variables (`gSaveBlock1Ptr->vars`, `src/event_data.c:201`): the
    /// all save-block vars, including VAR_TEMP_0..F. The gSpecialVars EWRAM
    /// scratch is excluded; ordinary map transitions clear TEMP separately.
    #[serde(default)]
    pub vars: Vec<(String, u16)>,
    /// This host originally stored Selphy's request as a compact imported-table
    /// index. New saves mark native Hoenn IDs; only that one variable migrates.
    /// External JSON using native 277..=386 must explicitly set this marker.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub selphy_request_is_native: bool,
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
    /// Raw SaveBlock2.optionsButtonMode: HELP = 0, LR = 1, L=A = 2.
    /// New/legacy saves default to HELP (Sav2_ClearSetDefault). Invalid bytes
    /// survive loading; OPTION sanitizes its local copy and commits on close.
    #[serde(default)]
    pub button_mode: u8,
    /// OPTION window frame type (0 = TYPE 1 … 9 = TYPE 10; the save block's
    /// `optionsWindowFrameType`, which every user-framed window draws with).
    #[serde(default)]
    pub frame_type: u8,
    /// Dynamic warp origin (elevator return point; decomp dynamicWarp).
    #[serde(default)]
    pub dynamic_warp_origin: Option<(String, i32, i32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamic_warp_origin_id: Option<i8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamic_warp_dest: Option<(String,i32,i32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamic_warp_dest_id: Option<i8>,
    /// Pushed Strength boulders: original tile -> new position.
    #[serde(default)]
    pub boulder_moves: Vec<BoulderMove>,
    /// Current map template mutations (map, symbolic local ID, mutation).
    /// Older saves lack this state and fall back to header templates.
    #[serde(default)]
    pub object_template_writes: Vec<(String, String, ObjectTemplateWrite)>,
    /// Full native 64-slot template bank, including trailing slots and unions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_templates: Option<crate::object_templates::ObjectTemplates>,
    /// SaveBlock1.savedMusic (0x002C): nonzero savebgm override. Continue
    /// retains it; ordinary map entry calls Overworld_ClearSavedMusic.
    #[serde(default)]
    pub saved_bgm: Option<u16>,
    /// SaveBlock1.weather, restored by ResumePausedWeather on Continue.
    /// Legacy JSON without it falls back to the saved map header.
    #[serde(default)]
    pub saved_weather: Option<u8>,
    /// SaveBlock2.mapView: 256 native words, 210 used by the saved viewport.
    #[serde(default)]
    pub map_view: Option<crate::map_view::SavedMapView>,
    /// SaveBlock1.mapLayoutId (0x0032), one-based gMapLayouts index.
    /// Absent in legacy port JSON snapshots.
    #[serde(default)]
    pub map_layout_id: Option<u16>,
    /// Active NPC instances represented by the current runtime, including
    /// connected-map objects. None is a legacy snapshot; Some([]) means no
    /// active NPCs. Not the native fixed 16-slot ObjectEvents block.
    #[serde(default)]
    pub field_objects: Option<Vec<crate::field_objects::FieldObjectSnapshot>>,
    /// Player visibility and the active camera event, separate from NPC
    /// headers. Continue retains the event but restores camera tracking to player.
    #[serde(default)]
    pub auxiliary_objects: Option<crate::field_objects::AuxiliaryObjectSnapshot>,
    /// ObjectEvent byte 0x22 in physical slot order, including retired slots.
    /// This component does not represent the complete native ObjectEvent array.
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub object_copyable_movements: Option<[u8;16]>,
    /// Quest Log's selected ObjectEvent components, in physical slot order.
    /// An unknown legacy/unsupported slot stays None; it is not fabricated
    /// from the active NPC list. This is not the full 0x24-byte native array.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest_log_object_components: Option<[Option<crate::quest_log_objects::ObjectState>;16]>,
    /// Persistent ObjectEvent animation/affine pause backups, including retired
    /// physical slots. Frozen/live Sprite state is a separate field lifecycle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_animation_pause_backups: Option<[crate::object_events::AnimationPause;16]>,
    /// Native persistent disableJumpLandingGroundEffect bits for all physical slots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_jump_landing_disabled: Option<[bool;16]>,
    /// ObjectEvent offScreen bit, retained independently of recreated Sprite
    /// visibility and including inactive physical slots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_offscreen: Option<[bool;16]>,
    /// Native invisible flags, including retained inactive physical slots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_invisible: Option<[bool;16]>,
    /// Native ground gates, covering states and cached behavior bytes in all
    /// physical slots. This is a component, not the full raw ObjectEvent block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_ground: Option<[crate::object_ground::GroundState;16]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_animation_control: Option<[crate::object_animation_control::AnimationControl;16]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_coordinates: Option<[crate::object_coordinates::ObjectCoordinates;16]>,
    /// Sorted native Quest Log scenes; absent in saves predating runtime
    /// ownership. Scene recording/playback pointers remain transient.
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub quest_log: Option<crate::quest_log::SavedScenes>,
    /// Legacy: cut trees / smashed rocks used to be listed here by tile key.
    /// Since M567 they are the map template's own `FLAG_TEMP_1x`, which an
    /// ordinary transition clears (Continue retains them), so these are read to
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
    /// `PokemonStorage.currentBox`: the box currently browsed in the PC.
    /// Delivery targets are separately stored in VAR_PC_BOX_TO_SEND_MON.
    /// Saves predating this component opened BOX1 on Continue.
    #[serde(default, deserialize_with = "deserialize_pc_current_box")]
    pub pc_current_box: u8,
    #[serde(default = "default_empty_bag")]
    pub pc_items: Bag,
    /// Last heal point (map, x, y) — recorded at the nurse / Mom heal; the
    /// whiteout respawn target (sHealLocations semantics, heal_location.c).
    #[serde(default)]
    pub last_heal: Option<(String, i32, i32)>,
    /// Original eight-byte outdoor warp. Absent only in legacy saves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_heal_warp: Option<crate::heal_locations::LastHealWarp>,
    /// Independent SaveBlock1.continueGameWarp, not the last heal location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continue_game_warp: Option<crate::heal_locations::LastHealWarp>,
    /// SaveBlock2 CONTINUE_GAME_WARP: consumed in memory by Continue. Clearing
    /// it does not delete the warp or implicitly rewrite the persistent slot.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub continue_game_warp_status: bool,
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
    /// Native readiness indexed by local ID; old saves have no ready trainers.
    #[serde(default)]
    pub trainer_rematches: crate::rematches::TrainerRematches,
    /// trainerRematchStepCounter high byte, advanced while CHARGING is set.
    #[serde(default)]
    pub vs_seeker_ready_steps: u8,
    /// Legacy victory statistics; these do not choose native party tiers.
    #[serde(default)]
    pub rematch_wins: Vec<(String, u32)>,
    /// Escape warp (gSaveBlock1Ptr->escapeWarp): the outdoor tile recorded
    /// when entering an indoor map — DIG / ESCAPE ROPE return here.
    /// (map, x, y).
    #[serde(default)]
    pub escape_warp: Option<(String, i32, i32)>,
    /// Original escape destination bytes. Absent only for legacy migration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escape_warp_data: Option<crate::escape_warp::EscapeWarp>,
    /// Trainer Tower best clear time (frames) per challenge mode.
    #[serde(default)]
    pub tower_records: Vec<(usize, u32)>,
    /// Native receivedPrize flags, one persistent receipt per challenge type.
    #[serde(default)]
    pub tower_prize_modes: Vec<usize>,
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

/// Decode only VAR_RESORT_GORGEOUS_REQUESTED_MON from a host save.
/// Unmarked 252..=386 belongs to the old compact imported vector (+25 native
/// slots). Unmarked 387..=411 cannot be an old compact index and is already
/// native. 0/FFFF are original inactive/expired sentinels. The caller must
/// persist the native marker after normalization; applying this repeatedly
/// with `marked=false` is not an idempotent operation on the decoded value.
/// None rejects invalid native/old-Unown requests without inspecting or
/// changing any other script variable. Hand-authored unmarked native Hoenn
/// IDs 277..=386 are ambiguous and follow the documented old-save convention.
pub fn selphy_request_native(value: u16, marked: bool) -> Option<u16> {
    match value {
        0..=251 | 0xffff => Some(value),
        252..=386 if !marked => Some(value + 25),
        277..=411 => Some(value),
        _ => None,
    }
}

impl SaveState {
    /// Migrate only the missing component of the old JSON schema. Explicit
    /// bytes, including zero and invalid values, remain authoritative.
    pub fn effective_national_dex_magic(&self) -> u8 {
        self.national_dex_magic.unwrap_or_else(|| {
            let flag = crate::flags::FlagSet::from_names(&self.flags).get("FLAG_SYS_NATIONAL_DEX") == Some(true)
                || self.story_flags.iter().any(|f| matches!(f.as_str(),
                    "FLAG_SYS_NATIONAL_DEX" | "hidden:FLAG_SYS_NATIONAL_DEX" | "sys_national_dex"));
            let vars = crate::vars::VarStore::from_saved_pairs(&self.vars);
            if flag && vars.get("VAR_NATIONAL_DEX") == 0x6258 { 0xB9 } else { 0 }
        })
    }

    pub fn national_dex_enabled(&self) -> bool {
        let vars = crate::vars::VarStore::from_saved_pairs(&self.vars);
        crate::pokedex_screen::NationalDexState {
            magic: self.effective_national_dex_magic(),
            var: vars.get("VAR_NATIONAL_DEX"),
            flag: crate::flags::FlagSet::from_names(&self.flags).get("FLAG_SYS_NATIONAL_DEX") == Some(true)
                || self.story_flags.iter().any(|f| matches!(f.as_str(),
                    "FLAG_SYS_NATIONAL_DEX" | "hidden:FLAG_SYS_NATIONAL_DEX" | "sys_national_dex")),
        }.enabled()
    }

    /// JSON round-trip: serialize then deserialize must be lossless.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("save serializes")
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}

// Native HOF sectors are independent of the normal Continue save. A malformed
// HOF JSON component must not invalidate the rest of this host save either.
// The viewer validates the original persisted JSON separately; this fallback
// only supplies normal gameplay with an empty in-memory component. It does not
// repair or write the persisted bank, and all other SaveState fields stay strict.
fn deserialize_hall_of_fame_component<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

// SetCurrentBox accepts only native box IDs. Reject invalid external JSON
// instead of letting an out-of-range saved index reach the storage renderer.
// This is the port's typed-save boundary, not arbitrary damaged SRAM support.
fn deserialize_pc_current_box<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let box_id = u8::deserialize(deserializer)?;
    if usize::from(box_id) < TOTAL_PC_BOXES {
        Ok(box_id)
    } else {
        Err(serde::de::Error::custom("PC current box must be between 0 and 13"))
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-roundtrip/tests/data-current-box-tests.rs"]
mod current_box_save_tests;

#[cfg(test)]
mod tests {
    mod trainer_card_records {
        use super::*;
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/recreation-trainer-card/tests/data_save_tests.rs"));
    }
    mod hof_pc_compatibility {
        use super::*;
        include!("save_hof_pc_tests.rs");
    }

    #[test]
    fn button_mode_round_trips_raw_bytes_and_legacy_defaults_to_help() {
        let mut state = sample_state();
        let original = serde_json::to_value(&state).unwrap();
        for mode in [0, 1, 2, 3, 255] {
            state.button_mode = mode;
            let loaded = SaveState::from_json(&state.to_json()).unwrap();
            assert_eq!(loaded, state, "mode {mode} must preserve the complete save");
            assert_eq!(serde_json::to_value(&loaded).unwrap()["button_mode"], mode);
        }
        let mut legacy = original.clone();
        legacy.as_object_mut().unwrap().remove("button_mode");
        let migrated = SaveState::from_json(&legacy.to_string()).unwrap();
        assert_eq!(migrated.button_mode, 0, "Sav2_ClearSetDefault: HELP");
        assert_eq!(serde_json::to_value(migrated).unwrap(), original,
            "adding the option must preserve every previous save field");
        for invalid in [serde_json::json!(-1), serde_json::json!(256),
            serde_json::json!(true), serde_json::json!(null)] {
            legacy["button_mode"] = invalid;
            assert!(SaveState::from_json(&legacy.to_string()).is_err());
        }
    }

    #[test]
    fn invisible_bank_requires_sixteen_bools_and_preserves_visible_override() {
        let mut state=sample_state();
        state.object_invisible=Some(std::array::from_fn(|i|i%2==0));
        assert_eq!(SaveState::from_json(&state.to_json()).unwrap().object_invisible,state.object_invisible);
        state.object_invisible=Some([false;16]);
        assert!(state.to_json().contains("object_invisible"));
        let mut value:serde_json::Value=serde_json::from_str(&state.to_json()).unwrap();
        value.as_object_mut().unwrap().remove("object_invisible");
        assert!(SaveState::from_json(&value.to_string()).unwrap().object_invisible.is_none());
        for invalid in [serde_json::json!(vec![false;15]),serde_json::json!(vec![0;16])] {
            value["object_invisible"]=invalid;
            assert!(SaveState::from_json(&value.to_string()).is_err());
        }
    }
    #[test]
    fn last_heal_warp_requires_exact_eight_bytes_and_keeps_padding() {
        let mut value=serde_json::to_value(sample_state()).unwrap();
        value["last_heal_warp"]=serde_json::json!([3,3,255,173,0,128,255,127]);
        let save=SaveState::from_json(&value.to_string()).unwrap();
        assert_eq!(save.last_heal_warp.unwrap().0,[3,3,255,173,0,128,255,127]);
        assert_eq!(serde_json::to_value(&save).unwrap()["last_heal_warp"],value["last_heal_warp"]);
        for invalid in [serde_json::json!(vec![0;7]),serde_json::json!(vec![0;9]),
            serde_json::json!([3,3,255,256,0,0,0,0]),serde_json::json!([3,3,255,-1,0,0,0,0]),
            serde_json::json!([3,3,255,true,0,0,0,0])] {
            value["last_heal_warp"]=invalid;
            assert!(SaveState::from_json(&value.to_string()).is_err());
        }
        value.as_object_mut().unwrap().remove("last_heal_warp");
        assert!(SaveState::from_json(&value.to_string()).unwrap().last_heal_warp.is_none());
    }

    #[test]
    fn escape_warp_data_keeps_raw_bytes_and_rejects_invalid_widths() {
        let mut value=serde_json::to_value(sample_state()).unwrap();
        value["escape_warp_data"]=serde_json::json!([3,22,0,173,0,128,255,127]);
        let save=SaveState::from_json(&value.to_string()).unwrap();
        assert_eq!(save.escape_warp_data.unwrap().0,[3,22,0,173,0,128,255,127]);
        assert_eq!(serde_json::to_value(&save).unwrap()["escape_warp_data"],value["escape_warp_data"]);
        for invalid in [serde_json::json!(vec![0;7]),serde_json::json!(vec![0;9]),
            serde_json::json!([3,22,255,256,0,0,0,0]),serde_json::json!([3,22,255,-1,0,0,0,0]),
            serde_json::json!([3,22,255,true,0,0,0,0])] {
            value["escape_warp_data"]=invalid;
            assert!(SaveState::from_json(&value.to_string()).is_err());
        }
        value.as_object_mut().unwrap().remove("escape_warp_data");
        assert!(SaveState::from_json(&value.to_string()).unwrap().escape_warp_data.is_none());
    }
    use super::*;
    use crate::pokedex::Pokedex;

    fn box_test_mon(dex: &Pokedex, species: &str, marks: u8, pokerus: u8) -> Mon {
        let mut mon = Mon::new(dex, species, 9, &["TACKLE"]);
        mon.markings = marks;
        mon.pokerus = pokerus;
        mon.pp_ups = [1, 2, 3, 0];
        mon.evs = [7, 11, 13, 17, 19, 23];
        mon
    }

    #[test]
    fn pc_box_sparse_removal_preserves_other_physical_cells_and_payloads() {
        // Native ZeroBoxMonAt clears an exact array cell; unlike Vec::remove,
        // it never shifts the mons in later cells into the hole.
        let dex = Pokedex::load();
        let first = box_test_mon(&dex, "RATTATA", 0xa5, 0x20);
        let middle = box_test_mon(&dex, "PIDGEY", 0x72, 0x31);
        let last = box_test_mon(&dex, "CHARMANDER", 0xf3, 0x10);
        let mut storage = PcBox::new_default(3);
        assert_eq!(storage.first_free_slot(), Some(0));
        assert!(storage.insert_slot(29, last.clone()).unwrap().is_none());
        assert!(storage.insert_slot(0, first.clone()).unwrap().is_none());
        assert!(storage.insert_slot(13, middle.clone()).unwrap().is_none());
        assert_eq!(storage.slot_positions, [0, 13, 29]);
        assert_eq!(storage.mons, [first.clone(), middle.clone(), last.clone()]);
        assert_eq!(storage.occupied_slots().map(|(slot, _)| slot).collect::<Vec<_>>(), [0, 13, 29]);
        assert_eq!(storage.remove_slot(0), Some(first));
        assert!(storage.get_slot(0).is_none());
        assert_eq!(storage.get_slot(13), Some(&middle));
        assert_eq!(storage.get_slot(29), Some(&last));
        assert_eq!(storage.slot_positions, [13, 29]);
        assert_eq!(storage.first_free_slot(), Some(0));
        let before = storage.clone();
        assert!(storage.remove_slot(12).is_none());
        assert!(storage.remove_slot(30).is_none());
        assert!(storage.remove_slot(usize::MAX).is_none());
        assert_eq!(storage, before);
        storage.get_slot_mut(29).unwrap().markings = 0xb7;
        assert_eq!(storage.get_slot(13), Some(&middle));
        assert_eq!(storage.get_slot(29).unwrap().pokerus, 0x10);
    }

    #[test]
    fn pc_box_carry_shift_place_preserves_full_mons_across_boxes() {
        // SetMovedMonData clears the source, SetShiftedMonData exchanges the
        // carried full Mon with the destination, and PLACE fills an exact hole.
        let dex = Pokedex::load();
        let grabbed = box_test_mon(&dex, "CHARMANDER", 0xa5, 0x20);
        let displaced = box_test_mon(&dex, "PIDGEY", 0x72, 0x31);
        let bystander = box_test_mon(&dex, "RATTATA", 0xf8, 0x10);
        let mut source = PcBox::new_default(0);
        let mut target = PcBox::new_default(1);
        source.insert_slot(17, grabbed.clone()).unwrap();
        source.insert_slot(29, bystander.clone()).unwrap();
        target.insert_slot(4, displaced.clone()).unwrap();
        let mut carried = source.remove_slot(17).unwrap();
        assert_eq!(carried, grabbed);
        assert!(source.get_slot(17).is_none());
        // This models an actual confirmed mark of the carried owner, while
        // another mon occupies the cursor cell. No other raw field changes.
        carried.markings = 0x0b;
        let edited = carried.clone();
        carried = target.insert_slot(4, carried).unwrap().unwrap();
        assert_eq!(carried, displaced);
        assert_eq!(target.get_slot(4), Some(&edited));
        assert!(source.insert_slot(17, carried).unwrap().is_none());
        assert_eq!(source.get_slot(17), Some(&displaced));
        assert_eq!(source.get_slot(29), Some(&bystander));
        assert_eq!(source.slot_positions, [17, 29]);
        assert_eq!(target.slot_positions, [4]);
        for storage in [source, target] {
            let encoded = serde_json::to_string(&storage).unwrap();
            assert_eq!(serde_json::from_str::<PcBox>(&encoded).unwrap(), storage);
        }
    }

    #[test]
    fn pc_box_legacy_json_migrates_packed_cells_and_sorts_explicit_pairs() {
        let dex = Pokedex::load();
        let first = box_test_mon(&dex, "RATTATA", 0xa5, 0x20);
        let last = box_test_mon(&dex, "PIDGEY", 0x72, 0x31);
        let old = serde_json::json!({"name":"OLD BOX", "mons":[first.clone(), last.clone()]});
        let migrated: PcBox = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(migrated.slot_positions, [0, 1]);
        assert_eq!(migrated.wallpaper, 0);
        assert_eq!(migrated.get_slot(0), Some(&first));
        assert_eq!(migrated.get_slot(1), Some(&last));
        assert_eq!(serde_json::to_value(&migrated).unwrap()["slot_positions"], serde_json::json!([0, 1]));
        let mut sparse = old;
        sparse["slot_positions"] = serde_json::json!([29, 4]);
        sparse["wallpaper"] = serde_json::json!(12);
        let sorted: PcBox = serde_json::from_value(sparse).unwrap();
        assert_eq!(sorted.slot_positions, [4, 29]);
        assert_eq!(sorted.mons, [last.clone(), first.clone()]);
        assert_eq!(sorted.get_slot(29), Some(&first));
        assert_eq!(sorted.get_slot(4), Some(&last));
        assert_eq!(sorted.wallpaper, 12);
        let empty = PcBox::new_default(0);
        assert!(serde_json::to_value(&empty).unwrap().get("slot_positions").is_none());
        assert_eq!(serde_json::from_str::<PcBox>(&serde_json::to_string(&empty).unwrap()).unwrap(), empty);
    }

    #[test]
    fn pc_box_json_rejects_wrong_length_duplicate_out_of_range_and_nonbyte_maps() {
        let dex = Pokedex::load();
        let mon = box_test_mon(&dex, "RATTATA", 0xa5, 0x31);
        let mut raw = serde_json::json!({"name":"BOX1", "mons":[mon.clone(), mon.clone()]});
        for slots in [
            serde_json::json!(null), serde_json::json!([]), serde_json::json!([0]),
            serde_json::json!([0, 1, 2]), serde_json::json!([4, 4]),
            serde_json::json!([0, 30]), serde_json::json!([0, 255]),
            serde_json::json!([0, 256]), serde_json::json!([0, -1]),
            serde_json::json!([0, true]), serde_json::json!([0, 1.5]),
            serde_json::json!("0,1"),
        ] {
            raw["slot_positions"] = slots;
            assert!(serde_json::from_value::<PcBox>(raw.clone()).is_err(), "accepted invalid map: {}", raw["slot_positions"]);
        }
        let crowded = serde_json::json!({"name":"BOX1", "mons":vec![mon.clone();31]});
        assert!(serde_json::from_value::<PcBox>(crowded).is_err());
        let empty_with_cell = serde_json::json!({"name":"BOX1", "mons":[], "slot_positions":[0]});
        assert!(serde_json::from_value::<PcBox>(empty_with_cell).is_err());
        // SaveState must run the same validation rather than silently packing
        // malformed boxes as part of an otherwise valid complete save.
        let mut save = serde_json::to_value(sample_state()).unwrap();
        raw["slot_positions"] = serde_json::json!([29, 29]);
        save["pc_boxes"] = serde_json::json!([raw]);
        assert!(SaveState::from_json(&save.to_string()).is_err());
    }

    #[test]
    fn pc_box_first_free_scans_all_thirty_cells_and_invalid_insertion_is_atomic() {
        let dex = Pokedex::load();
        let mon = box_test_mon(&dex, "RATTATA", 0xa5, 0x31);
        let mut storage = PcBox::new_default(0);
        for slot in (0..PC_BOX_CAPACITY).rev() {
            assert!(storage.insert_slot(slot, mon.clone()).unwrap().is_none());
        }
        assert_eq!(storage.mons.len(), PC_BOX_CAPACITY);
        assert_eq!(storage.first_free_slot(), None);
        let before = storage.clone();
        for slot in [30, 255, usize::MAX] {
            assert_eq!(storage.insert_slot(slot, mon.clone()), Err(mon.clone()));
            assert_eq!(storage, before);
        }
        storage.remove_slot(23).unwrap();
        storage.remove_slot(7).unwrap();
        assert_eq!(storage.first_free_slot(), Some(7));
        assert_eq!(storage.get_slot(29), Some(&mon));
        storage.insert_slot(storage.first_free_slot().unwrap(), mon.clone()).unwrap();
        assert_eq!(storage.first_free_slot(), Some(23));
        storage.insert_slot(23, mon).unwrap();
        assert_eq!(storage.first_free_slot(), None);
    }

    #[test]
    fn pc_box_old_in_memory_literal_materializes_before_removal_without_repacking() {
        let dex = Pokedex::load();
        let mon = box_test_mon(&dex, "RATTATA", 0xa5, 0x31);
        let mut storage = PcBox {
            name: "OLD".into(), wallpaper: 0, mons: vec![mon.clone();3], slot_positions: Vec::new(),
        };
        assert_eq!(storage.occupied_slots().map(|(slot, _)| slot).collect::<Vec<_>>(), [0, 1, 2]);
        storage.remove_slot(1).unwrap();
        assert_eq!(storage.slot_positions, [0, 2]);
        assert!(storage.get_slot(1).is_none());
        assert_eq!(storage.get_slot(2), Some(&mon));
        // An accidentally unsynchronized direct mons.push on an explicit map
        // must not be accepted as a request to repack existing physical cells.
        storage.mons.push(mon.clone());
        let broken = storage.clone();
        assert_eq!(storage.insert_slot(7, mon.clone()), Err(mon));
        assert!(storage.remove_slot(0).is_none());
        assert!(storage.first_free_slot().is_none());
        assert_eq!(storage, broken);
    }

    #[test]
    fn pause_backup_component_keeps_all_slots_and_rejects_nonboolean_bits() {
        use crate::object_events::AnimationPause;
        let mut save=sample_state();
        let values=std::array::from_fn(|i|AnimationPause {anim:i&1!=0,affine:i&2!=0});
        save.object_animation_pause_backups=Some(values);
        assert_eq!(SaveState::from_json(&save.to_json()).unwrap().object_animation_pause_backups,Some(values));
        let mut raw=serde_json::to_value(&save).unwrap();
        raw.as_object_mut().unwrap().remove("object_animation_pause_backups");
        assert_eq!(SaveState::from_json(&raw.to_string()).unwrap().object_animation_pause_backups,None);
        raw["object_animation_pause_backups"]=serde_json::json!([{"anim":false,"affine":false}]);
        assert!(SaveState::from_json(&raw.to_string()).is_err());
        raw["object_animation_pause_backups"]=serde_json::json!(vec![serde_json::json!({"anim":2,"affine":false});16]);
        assert!(SaveState::from_json(&raw.to_string()).is_err());
    }

    #[test]
    fn copyable_movement_component_retains_retired_slots_and_rejects_wrong_width() {
        let mut save=sample_state();
        let values=std::array::from_fn(|i|(i*17) as u8);save.object_copyable_movements=Some(values);
        assert_eq!(SaveState::from_json(&save.to_json()).unwrap().object_copyable_movements,Some(values));
        let mut raw=serde_json::to_value(&save).unwrap();raw.as_object_mut().unwrap().remove("object_copyable_movements");
        assert_eq!(SaveState::from_json(&raw.to_string()).unwrap().object_copyable_movements,None);
        raw["object_copyable_movements"]=serde_json::json!([1,2]);assert!(SaveState::from_json(&raw.to_string()).is_err());
        raw["object_copyable_movements"]=serde_json::json!(vec![256;16]);assert!(SaveState::from_json(&raw.to_string()).is_err());
    }

    #[test]
    fn profile_native_hints_keep_duplicate_empty_literal_none_invalid_and_unknown_identity() {
        let mut state=sample_state();
        state.easy_chat_profile=vec!["PSYCHIC".into(),"PSYCHIC".into(),"".into(),"OLD UNKNOWN".into(),"legacy tail".into()];
        for hints in [[Some(0x040e),Some(0x245e),Some(0xffff),None],
                      [Some(0x142f),Some(0xfffe),Some(0xffff),Some(0)]] {
            state.easy_chat_profile_native_hints=Some(hints);
            let back=SaveState::from_json(&state.to_json()).unwrap();
            assert_eq!(back.easy_chat_profile_native_hints,Some(hints));
            assert_eq!(back.easy_chat_profile,state.easy_chat_profile);
        }
    }
    #[test]
    fn profile_native_hints_absent_legacy_stays_unknown_without_name_lookup() {
        let mut state=sample_state();
        state.easy_chat_profile=vec!["PSYCHIC".into(),"NONE".into(),"".into(),"UNKNOWN".into(),"tail".into()];
        state.easy_chat_profile_native_hints=None;
        let json=state.to_json();
        assert!(!serde_json::from_str::<serde_json::Value>(&json).unwrap().as_object().unwrap().contains_key("easy_chat_profile_native_hints"));
        let back=SaveState::from_json(&json).unwrap();
        assert_eq!(back.easy_chat_profile_native_hints,None);
        assert_eq!(back.easy_chat_profile,state.easy_chat_profile);
    }
    #[test]
    fn profile_native_hints_reject_wrong_slot_count_instead_of_truncating() {
        let state=sample_state();
        let mut value=serde_json::from_str::<serde_json::Value>(&state.to_json()).unwrap();
        for hints in [serde_json::json!([1,2,3]),serde_json::json!([1,2,3,4,5])] {
            value["easy_chat_profile_native_hints"]=hints;
            assert!(SaveState::from_json(&value.to_string()).is_err());
        }
    }

    fn sample_state() -> SaveState {
        let d = Pokedex::load();
        let mut party = vec![Mon::new(&d, "CHARMANDER", 7, &["SCRATCH", "GROWL", "EMBER"])];
        party[0].status = Some(crate::battle::StatusCondition::Sleep(3));
        party[0].exp = 130;
        let mut bag = Bag::starter();
        bag.take("POKE_BALL");
        bag.add("GREAT_BALL", 2);
        SaveState {
            native_mail: None,
            berry_powder: 0,
            registered_item: None,
            berry_pressing_speeds: [0; 4],
            berry_picking_best: 0,
            pokemon_jump_best: 0,
            ledges_hopped: 3,
            map: "Route1".into(),
            location_warp_id: None,
            x: 12,
            y: 6,
            facing: FACING_RIGHT,
            party,
            vars: Vec::new(),
            selphy_request_is_native: false,
            start_menu_opened: false,
            bag,
            defeated_trainers: vec!["BUG_CATCHER_SAMMY".into()],
            picked_items: vec!["MtMoon_1F_EventScript_ItemParalyzeHeal".into()],
            money: 3000,
            player_name: "RED".into(),
            player_female: false,
            rival_name: "BLUE".into(),
            easy_chat_profile: vec!["MYSTERY".into(), "EVENT".into(), "IS".into(), "EXCITING".into()],
            easy_chat_profile_native_hints: None,
            trainer_id: 0x1234_5678,
            got_bike: false,
            safari_active: false,
            safari_steps: 0,
            coins: 200,
            daycare: None,
            daycare2: None,
            daycare_egg: None,
            hall_of_fame: Vec::new(),
            hall_of_fame_records: Vec::new(),
            dex_seen: Vec::new(),
            dex_caught: Vec::new(),
            dex_personalities: DexPersonalities::default(),
            national_dex_magic: None,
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
            button_mode: 0,
            // OPTION's window frame (M638): TYPE 1, the default the save block
            // carries until the player picks another.
            frame_type: 0,
            dynamic_warp_origin: None,
            dynamic_warp_origin_id: None, dynamic_warp_dest: None, dynamic_warp_dest_id: None,
            object_template_writes: Vec::new(),
            object_templates: None,
            saved_bgm: None,
            saved_weather: None,
            map_view: None,
            map_layout_id: None,
            field_objects: None,
            quest_log: None,
            auxiliary_objects: None,
            object_copyable_movements: None,
            quest_log_object_components: None,
            object_animation_pause_backups: None,
            object_jump_landing_disabled: None,
            object_offscreen: None,
            object_invisible: None,
            object_ground: None,
            object_animation_control: None,
            object_coordinates: None,
            boulder_moves: vec![BoulderMove {
                map: "SeafoamIslands_B4F".into(),
                x: 8,
                y: 18,
                nx: 8,
                ny: 12,
            }],
            pc_mons: Vec::new(),
            pc_current_box: 0,
            pc_boxes: vec![PcBox {
                name: "BOX1".into(),
                wallpaper: 0,
                mons: vec![Mon::new(&d, "RATTATA", 9, &["TACKLE"])],
                slot_positions: vec![0],
            }],
            pc_items: Bag::default(),
            last_heal: Some(("PalletTown_PlayersHouse_1F".into(), 4, 6)),
            last_heal_warp: Some(Default::default()),
            continue_game_warp: None,
            continue_game_warp_status: false,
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
            trainer_rematches: crate::rematches::TrainerRematches::default(),
            vs_seeker_ready_steps: 0,
            rematch_wins: vec![("YOUNGSTER_BEN".into(), 1)],
            escape_warp: Some(("Route4".into(), 12, 7)),
            escape_warp_data: None,
            tower_records: vec![(0, 4512)],
            tower_prize_modes: vec![0],
        }
    }

    #[test]
    fn saved_map_view_round_trips_and_old_saves_have_no_view() {
        let mut s = sample_state();
        let mut view = crate::map_view::SavedMapView::default();
        view.capture((4, 5), |x, y| (x as u16).wrapping_add(y as u16));
        s.map_view = Some(view);
        s.map_layout_id = Some(383);
        assert_eq!(SaveState::from_json(&s.to_json()).unwrap(), s);
        let mut json: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
        json.as_object_mut().unwrap().remove("map_view");
        json.as_object_mut().unwrap().remove("map_layout_id");
        let old = SaveState::from_json(&json.to_string()).unwrap();
        assert_eq!(old.map_view, None);
        assert_eq!(old.map_layout_id, None);
    }

    #[test]
    fn field_object_snapshots_round_trip_and_legacy_is_distinct_from_empty() {
        use crate::field_objects::FieldObjectSnapshot;
        let mut saved = sample_state();
        saved.field_objects = Some(vec![FieldObjectSnapshot {
            object_slot: Some(1),
            map: "PalletTown".into(), local_id: 1, sprite_name: "woman_1".into(), graphics_id: None, elevation: None,
            movement_type: "MOVEMENT_TYPE_FACE_LEFT".into(), initial: (-4, 41), current: (13, 41),
            range: (5, 2), facing: 2, facing_locked: false, inanimate: Some(false), original_direction: 1, invisible: true, sprite_invisible: Some(true),
            trainer_type: "TRAINER_TYPE_NORMAL".into(), trainer_range: 7,
            direction_sequence_index: 2,
        }]);
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(), saved);
        saved.field_objects.as_mut().unwrap()[0].graphics_id = Some(241);
        saved.field_objects.as_mut().unwrap()[0].elevation = Some(
            crate::field_objects::FieldElevationSnapshot {
                current: 0, previous: 4, previous_coords: (-5, 41), fixed_priority: true, behaviors: None,
            });
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(), saved);
        let mut old_json: serde_json::Value = serde_json::from_str(&saved.to_json()).unwrap();
        old_json["field_objects"][0].as_object_mut().unwrap().remove("graphics_id");
        old_json["field_objects"][0].as_object_mut().unwrap().remove("elevation");
        let old = SaveState::from_json(&old_json.to_string()).unwrap();
        assert_eq!(old.field_objects.as_ref().unwrap()[0].graphics_id, None);
        assert_eq!(old.field_objects.as_ref().unwrap()[0].elevation, None);
        assert_eq!(old.field_objects.as_ref().unwrap()[0].sprite_name, "woman_1");
        saved.field_objects = Some(Vec::new());
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap().field_objects, Some(Vec::new()));
        let mut legacy: serde_json::Value = serde_json::from_str(&saved.to_json()).unwrap();
        legacy.as_object_mut().unwrap().remove("field_objects");
        assert_eq!(SaveState::from_json(&legacy.to_string()).unwrap().field_objects, None);
    }

    #[test]
    fn template_mutations_round_trip_and_legacy_saves_default_empty() {
        let mut saved = sample_state();
        saved.saved_bgm = Some(0x123);
        saved.object_template_writes = vec![
            ("PalletTown".into(), "LOCALID_PALLET_SIGN_LADY".into(), ObjectTemplateWrite::Position(-1, 8)),
            ("PalletTown".into(), "LOCALID_PALLET_SIGN_LADY".into(), ObjectTemplateWrite::Movement("MOVEMENT_TYPE_FACE_RIGHT".into())),
        ];
        assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(), saved);
        let mut legacy: serde_json::Value = serde_json::from_str(&saved.to_json()).unwrap();
        legacy.as_object_mut().unwrap().remove("object_template_writes");
        legacy.as_object_mut().unwrap().remove("saved_bgm");
        let old = SaveState::from_json(&legacy.to_string()).unwrap();
        assert!(old.object_template_writes.is_empty());
        assert_eq!(old.saved_bgm, None);
    }

    #[test]
    fn warp_identity_metadata_round_trips_and_legacy_is_unknown() {
        let mut saved=sample_state();
        saved.location_warp_id=Some(5);saved.dynamic_warp_origin_id=Some(2);
        saved.dynamic_warp_dest=Some(("CeladonCity_DepartmentStore_4F".into(),6,1));
        saved.dynamic_warp_dest_id=Some(-1);
        let parsed=SaveState::from_json(&saved.to_json()).unwrap();assert_eq!(parsed,saved);
        let mut old:serde_json::Value=serde_json::from_str(&saved.to_json()).unwrap();
        for key in ["location_warp_id","dynamic_warp_origin_id","dynamic_warp_dest","dynamic_warp_dest_id"] {
            old.as_object_mut().unwrap().remove(key);
        }
        let parsed=SaveState::from_json(&old.to_string()).unwrap();
        assert_eq!(parsed.location_warp_id,None);assert_eq!(parsed.dynamic_warp_origin_id,None);
        assert_eq!(parsed.dynamic_warp_dest,None);assert_eq!(parsed.dynamic_warp_dest_id,None);
        old["location_warp_id"]=serde_json::json!(128);
        assert!(SaveState::from_json(&old.to_string()).is_err(),"location identity is a native signed byte");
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

    #[test]
    fn tower_prize_receipts_persist_and_legacy_saves_default_empty() {
        let mut s = sample_state();
        s.tower_prize_modes = vec![0, 2];
        let back = SaveState::from_json(&s.to_json()).unwrap();
        assert_eq!(back.tower_prize_modes, vec![0, 2]);
        assert_eq!(back.tower_records, s.tower_records);
        let mut legacy: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
        legacy.as_object_mut().unwrap().remove("tower_prize_modes");
        let back = SaveState::from_json(&legacy.to_string()).unwrap();
        assert!(back.tower_prize_modes.is_empty());
        assert_eq!(back.tower_records, s.tower_records);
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
    fn jump_landing_disable_bank_preserves_all_slots_and_rejects_invalid_arrays() {
        let mut state = sample_state();
        let flags = std::array::from_fn(|slot| slot % 3 == 0);
        state.object_jump_landing_disabled = Some(flags);
        assert_eq!(SaveState::from_json(&state.to_json()).unwrap().object_jump_landing_disabled, Some(flags));
        let mut json: serde_json::Value = serde_json::from_str(&state.to_json()).unwrap();
        json.as_object_mut().unwrap().remove("object_jump_landing_disabled");
        assert_eq!(SaveState::from_json(&json.to_string()).unwrap().object_jump_landing_disabled, None);
        for invalid in [serde_json::json!([]), serde_json::json!([true]),
                        serde_json::Value::Array(vec![serde_json::json!(true); 17]),
                        serde_json::Value::Array(vec![serde_json::json!(1); 16])] {
            json["object_jump_landing_disabled"] = invalid;
            assert!(SaveState::from_json(&json.to_string()).is_err());
        }
    }

    #[test]
    fn visibility_bank_has_strict_sixteen_bool_shape_and_legacy_absence() {
        let mut state=sample_state();let flags=std::array::from_fn(|i|i%2==0);
        state.object_offscreen=Some(flags);
        assert_eq!(SaveState::from_json(&state.to_json()).unwrap().object_offscreen,Some(flags));
        let mut json:serde_json::Value=serde_json::from_str(&state.to_json()).unwrap();
        json.as_object_mut().unwrap().remove("object_offscreen");
        assert_eq!(SaveState::from_json(&json.to_string()).unwrap().object_offscreen,None);
        for invalid in [serde_json::json!([]),serde_json::json!([true]),
            serde_json::Value::Array(vec![serde_json::json!(false);17]),
            serde_json::Value::Array(vec![serde_json::json!(1);16])] {
            json["object_offscreen"]=invalid;assert!(SaveState::from_json(&json.to_string()).is_err());
        }
    }

    #[test]
    fn coordinate_bank_is_strict_sixteen_signed_halfword_triples() {
        let mut s=sample_state();s.object_coordinates=Some(std::array::from_fn(|i|crate::object_coordinates::ObjectCoordinates {initial:(i16::MIN,i16::MAX),current:(i as i16,-7),previous:(-123,456)}));
        let json=s.to_json();assert_eq!(SaveState::from_json(&json).unwrap().object_coordinates,s.object_coordinates);
        let mut v:serde_json::Value=serde_json::from_str(&json).unwrap();v.as_object_mut().unwrap().remove("object_coordinates");assert!(SaveState::from_json(&v.to_string()).unwrap().object_coordinates.is_none());
        v=serde_json::from_str(&json).unwrap();v["object_coordinates"][0]["current"][0]=serde_json::json!(32768);assert!(SaveState::from_json(&v.to_string()).is_err());
        v=serde_json::from_str(&json).unwrap();v["object_coordinates"].as_array_mut().unwrap().pop();assert!(SaveState::from_json(&v.to_string()).is_err());
        v=serde_json::from_str(&json).unwrap();v["object_coordinates"][0]["previous"]=serde_json::json!([1,2,3]);assert!(SaveState::from_json(&v.to_string()).is_err());
    }

    #[test]
    fn animation_control_bank_is_strict_sixteen_bool_records() {
        let mut state=sample_state();state.object_animation_control=Some(std::array::from_fn(|i|crate::object_animation_control::AnimationControl {disable:i&1!=0,enable:i&2!=0}));
        let json=state.to_json();assert_eq!(SaveState::from_json(&json).unwrap().object_animation_control,state.object_animation_control);
        let mut value:serde_json::Value=serde_json::from_str(&json).unwrap();value.as_object_mut().unwrap().remove("object_animation_control");assert!(SaveState::from_json(&value.to_string()).unwrap().object_animation_control.is_none());
        value=serde_json::from_str(&json).unwrap();value["object_animation_control"][0]["enable"]=serde_json::json!(1);assert!(SaveState::from_json(&value.to_string()).is_err());
        value=serde_json::from_str(&json).unwrap();value["object_animation_control"].as_array_mut().unwrap().pop();assert!(SaveState::from_json(&value.to_string()).is_err());
    }

    #[test]
    fn ground_bank_is_strict_sixteen_native_bool_and_byte_records() {
        let mut state=sample_state();
        state.object_ground=Some(std::array::from_fn(|i|crate::object_ground::GroundState {
            on_stop:i%2==0,current_behavior:i as u8,previous_behavior:255-i as u8,..Default::default()}));
        let json=state.to_json();let back=SaveState::from_json(&json).unwrap();assert_eq!(back.object_ground,state.object_ground);
        let mut value:serde_json::Value=serde_json::from_str(&json).unwrap();
        value.as_object_mut().unwrap().remove("object_ground");assert_eq!(SaveState::from_json(&value.to_string()).unwrap().object_ground,None);
        value=serde_json::from_str(&json).unwrap();value["object_ground"][0]["current_behavior"]=serde_json::json!(256);
        assert!(SaveState::from_json(&value.to_string()).is_err());
        value=serde_json::from_str(&json).unwrap();value["object_ground"][0]["on_stop"]=serde_json::json!(1);
        assert!(SaveState::from_json(&value.to_string()).is_err());
        value=serde_json::from_str(&json).unwrap();value["object_ground"].as_array_mut().unwrap().pop();
        assert!(SaveState::from_json(&value.to_string()).is_err());
    }

    #[test]
    fn hall_of_fame_legacy_save_keeps_unknown_history_without_truncating_on_load() {
        let mut state = sample_state();
        state.hall_of_fame = (0..61).map(|i| vec![("CHARMANDER".into(), i)]).collect();
        let value = serde_json::to_value(&state).unwrap();
        for field in ["hall_of_fame_records", "continue_game_warp", "continue_game_warp_status"] {
            assert!(value.get(field).is_none(), "default component {field} stays absent");
        }
        let loaded = SaveState::from_json(&value.to_string()).unwrap();
        assert_eq!(loaded.hall_of_fame, state.hall_of_fame);
        assert!(loaded.hall_of_fame_records.is_empty());
        assert_eq!(loaded.continue_game_warp, None);
        assert!(!loaded.continue_game_warp_status);
    }

    #[test]
    fn hall_of_fame_complete_identity_and_independent_continue_warp_roundtrip() {
        use crate::hall_of_fame::{append_record, HallOfFameTeam};
        use crate::heal_locations::LastHealWarp;
        let mut state = sample_state();
        state.party[0].nickname = "FLAMEé".into();
        state.party[0].ot_id = 0x1234_5678;
        state.party[0].personality = 0x8765_4321;
        let team = HallOfFameTeam::from_party(&state.party, &Pokedex::load());
        append_record(&mut state.hall_of_fame, &mut state.hall_of_fame_records, team);
        state.continue_game_warp = Some(LastHealWarp([3, 0, 255, 173, 0, 128, 255, 127]));
        state.continue_game_warp_status = true;
        let loaded = SaveState::from_json(&state.to_json()).unwrap();
        assert_eq!(loaded, state);
        assert_ne!(loaded.continue_game_warp, loaded.last_heal_warp);
        let mut value = serde_json::to_value(&state).unwrap();
        value["continue_game_warp_status"] = serde_json::json!(1);
        assert!(SaveState::from_json(&value.to_string()).is_err());
        value = serde_json::to_value(&state).unwrap();
        value["continue_game_warp"] = serde_json::json!([3,0,255]);
        assert!(SaveState::from_json(&value.to_string()).is_err());
        value = serde_json::to_value(&state).unwrap();
        value["hall_of_fame_records"][0]["mons"][0]["nickname"] = serde_json::json!([187,255]);
        let mut unavailable = state.clone();
        unavailable.hall_of_fame_records.clear();
        assert_eq!(SaveState::from_json(&value.to_string()).unwrap(), unavailable);
        value = serde_json::to_value(&state).unwrap();
        value["hall_of_fame_records"][0]["mons"].as_array_mut().unwrap().pop();
        assert_eq!(SaveState::from_json(&value.to_string()).unwrap(), unavailable);
    }

    #[test]
    fn corrupt_json_is_rejected() {
        assert!(SaveState::from_json("{ nope").is_err());
        assert!(SaveState::from_json("{}").is_err());
    }

    include!("../../../../assets/recreation-slot-machine/effects/species-numbers/tests/save_compat_tests.rs");
    include!("save_native_mail_tests.rs");
}
