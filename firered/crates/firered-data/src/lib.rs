//! Shared FireRed models, deterministic rules, and extracted game resources.
//!
//! Owns models such as `Mon` and `SaveState`, content tables, original-game
//! data interpreters, and reusable rule calculations. Resource and drawing
//! primitives use dotzuki types; application scene scheduling and platform
//! lifecycle belong to firered-app and its hosts, never back in this crate.
//! See `firered/docs/ARCHITECTURE.md` in the repository for module boundaries.

#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", feature(prelude_import))]
#![cfg_attr(target_os = "none", feature(optimize_attribute))]
#![cfg_attr(target_os = "none", allow(internal_features))]

extern crate alloc;

pub mod platform;

#[cfg(target_os = "none")]
#[prelude_import]
#[allow(unused_imports)]
use platform::alloc_prelude::*;

pub mod map_music;
pub mod packed_rgba;
pub use packed_rgba::PackedRgba;
pub mod static_catalogs;
pub mod bgm_scanlines;
pub mod abilities;
pub mod castform;
pub mod studio_abilities;
pub mod studio_preview_resources;
mod studio_ow;
mod studio_species_art;
mod studio_item_art;
mod studio_battle_art;
mod studio_player_art;
pub mod studio_window_art;
pub mod authored_moves;
pub mod battle;
pub mod opponent_switch;
pub mod capture_native;
pub mod battle_seen;
pub mod battle_bg;
pub mod berry_pouch;
pub mod battle_balls;
pub mod battle_gen;
pub mod battle_transition;
pub mod boot;
pub mod trig;
pub mod cries;
pub mod m4a;
pub mod credits;
pub use credits::credits_image;
pub mod daycare;
pub mod deoxys;
pub mod obedience;
pub mod emotes;
pub mod field_art;
pub mod field_animation;
pub mod dex_area;
pub mod pokedex_orders;
pub mod pokedex_screen;
pub mod pokedex_area;
pub mod quest_log;
pub mod object_templates;
pub mod object_events;
pub mod object_visibility;
pub mod object_ground;
pub mod field_objects;
pub mod field_camera;
pub mod jump_landing;
pub mod field_shadows;
pub mod map_view;
pub mod map_layouts;
pub mod quest_log_objects;
pub mod object_graphics;
pub mod object_animation;
pub mod object_pictures;
pub mod object_palettes;
pub mod object_subsprites;
pub mod trainer_tower_graphics;
pub mod trainer_tower_layouts;
pub mod encounters;
pub mod fan_club;
pub mod easy_chat;
pub mod enigma_berry;
pub mod ereader_trainer;
pub mod battle_tower_pokemon;
pub mod battle_tower_mon;
pub mod party_battle_selection;
pub mod new_game;
pub mod events;
pub mod fame_checker;
pub mod fame_checker_bank;
pub mod fame_checker_ui;
pub mod font;
pub mod text_codes;
pub mod text_window_gen;
pub mod text_window_native;
pub mod script_menu_gen;
pub mod growth;
pub mod hatch;
pub mod hidden_items;
pub mod intro_gen;
/// The naming screen's backdrops (M617).
pub mod naming_gen;
pub mod items;
pub mod learn_move;
pub mod list_menu;
pub mod local_ids;
pub mod mail;
pub mod native_mail;
pub mod mystery_gift_native;
pub mod ram_script_native;
pub mod native_easy_chat;
pub mod movement;
pub mod maps;
pub mod field_tileset_palettes;
pub mod metatile_texts;
pub mod move_anims;
pub mod move_anim_gfx;
pub mod palettes;
pub mod party_menu;
pub mod pokedex;
pub mod pokedex_entries;
pub mod footprints;
pub mod studio_pixel_art;
pub mod icons;
pub mod prizes;
pub mod region_map;
pub mod map_preview;
pub mod rematches;
pub mod roamer;
pub mod rom_maps;
pub mod save;
pub mod gba_sav;
pub mod sfx;
pub mod size_record;
pub mod silph_doors;
/// The ROM's `AnimCmd` sprite-animation tables (`sprite_anims`), stepped by
/// firered-app's `sprite_anim` — first used by the Pikachu intro page (M604).
pub mod sprite_anims;
/// The decomp's `FLAG_*` table and the flag store (M567).
pub mod flags;
pub mod heal_locations;
pub mod hall_of_fame;
#[cfg(test)]
mod hof_pc_original_record_tests {
    include!("tests/hof_native_original_tests.rs");
}
/// The decomp's `GAME_STAT_*` counters (M574).
pub mod game_stats;
/// The decomp's `multichoice` lists (M575).
pub mod multichoice;
/// The decomp's in-game trades (M576).
pub mod ingame_trades;
/// The decomp's move-tutor moves and learnsets (M576).
pub mod tutor_learnsets;
/// The Seagallop crossing's art (M576).
pub mod seagallop;
/// The decomp's `STDSTRING_*` script strings (M574) — the `gText_*` literals
/// that live in C source rather than the text corpus.
pub mod std_strings;
/// The decomp's compiled object scripts (M565).
pub mod object_scripts;
pub mod story_text;
/// The decomp's whole text corpus (M565).
pub mod text_lines;
pub mod dex_categories_gen;
pub mod field_effects_gen;
pub mod ss_anne_gen;
pub mod dex_area_gen;
pub mod pokedex_orders_gen;
pub mod pokedex_gen;
pub mod trainer_card_gen;
pub mod summary;
pub mod summary_egg;
pub mod tileset_anims;
pub mod vars;
pub mod trainers;
pub mod wallpapers;
pub mod trainer_tower;
pub mod unown;

pub use items::{try_capture, try_capture_with_rng, Bag, CatchOutcome, ItemData, ItemDb};
pub use save::{BoulderMove, DaycareSlot};
pub use battle::{
    calc_damage, calc_damage_ctx, damage_spread, move_effect, move_hits, residual_damage,
    roll_sleep_duration, run_check, secondary_triggers, sleep_tick, try_run, status_immune,
    wonder_guard_blocks,
    BadgeBoosts,
    BlockReason, MoveEffect,
    RunCheck, RunState,
    StatKind, StatStages, StatusCondition, TypeChart,
};
pub use battle_bg::{terrain_for, BattleTerrain, TerrainContext};
pub use encounters::{EncounterRng, EncounterTables, LandMons, WildMon};
pub use events::{
    resolve_connection, ConnectDir, Connection, MapEvents, ObjectEvent, WarpEvent,
};
pub use font::{GameText, LatinFont, Page, SmallFont, TextWindow, LV_GLYPH, NO_GLYPH, PP_GLYPH, SMALL_GLYPH_H, SMALL_GLYPH_W};
pub use text_codes::{
    npc_text_color, CodeInfo, Control, SpeakerColor, Status, CODE_TABLE,
};
pub use growth::{roll_ivs, stat_hp_iv, stat_other_iv, EvolutionEntry, Growth};
pub use growth::stat_hp;
pub use pokedex::{gender_of, gender_ratio, Gender, Mon, MoveData, Pokedex, SpeciesData};
pub use prizes::{PrizeEntry, PrizeMon, PrizeTables};
pub use pokedex_entries::{DexEntries, DexEntryText};
pub use footprints::{Footprints, FOOTPRINT_BYTES, FOOTPRINT_H, FOOTPRINT_W};
pub use icons::{IconDb, ICON_BYTES, ICON_H, ICON_W};
pub use items::ItemIcon;
pub use save::{FACING_DOWN, FACING_LEFT, FACING_RIGHT, FACING_UP, SaveState};
pub use trainers::{TrainerData, TrainerDb, TrainerMon};
pub use maps::{
    GameMap, MapRegistry, Metatile, SpriteSheet, TileEntry, LayerType, METATILE,
    NUM_METATILES_IN_PRIMARY, NUM_PALETTES, NUM_TILES_IN_PRIMARY, PLAYER_FRAME_H,
    PLAYER_FRAME_W, PLAYER_FRAMES, TILE,
};

#[cfg(feature = "pcm-assets")]
mod cries_gen;
#[cfg(not(feature = "pcm-assets"))]
mod cries_gen {
    include!(concat!(env!("OUT_DIR"), "/static_cries_meta.rs"));
}
#[cfg(all(feature = "pcm-assets", not(all(feature = "split-bgm", target_arch = "wasm32"))))]
mod music_gen;
#[cfg(feature = "split-bgm")]
pub mod split_music;
#[cfg(feature = "pcm-assets")]
mod sfx_gen;
#[cfg(not(target_os = "none"))]
mod maps_gen;
#[cfg(target_os = "none")]
mod maps_gen {
    include!(concat!(env!("OUT_DIR"), "/static_gba_maps_gen.rs"));
}
mod font_gen;
#[cfg(test)]
mod sprites_gen;
pub mod studio_graphics;
pub mod studio_species;
mod doors_gen;
pub use maps_gen::MAP_ASSETS;
pub use doors_gen::DoorAnim;
pub use maps::{door_anim, door_sound_effect};

use dotzuki_engine::palette::PaletteTrait;

pub use dotzuki_renderer::palette::GbaColor;
pub type GbaPalette = dotzuki_renderer::palette::Palette<GbaColor>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FireRedPaletteId {
    /// Overworld - grassy routes and fields
    Overworld = 0,
    /// Town - Viridian/Pewter-like towns
    Town = 1,
    /// Forest - darker, lush green tones (Viridian Forest)
    Forest = 2,
    /// Cave - dark, rocky tones (Mt. Moon)
    Cave = 3,
    /// Water - ocean and river routes
    Water = 4,
    /// Building interior - warm indoor tones
    Indoor = 5,
    /// Title screen - FireRed's fiery red/orange theme
    TitleScreen = 6,
    /// Battle background - default battle scene
    Battle = 7,
    /// UI - menu and dialog colors
    UI = 8,
    /// Player sprite palette
    Player = 9,
    /// NPC sprite palette
    NPC = 10,
}

impl PaletteTrait for FireRedPaletteId {}

impl FireRedPaletteId {
    /// Total number of palette IDs.
    pub const COUNT: usize = 11;

    /// Convert from a u8 value, returning None if out of range.
    pub fn from_u8(val: u8) -> Option<Self> {
        use FireRedPaletteId::*;
        match val {
            0 => Some(Overworld),
            1 => Some(Town),
            2 => Some(Forest),
            3 => Some(Cave),
            4 => Some(Water),
            5 => Some(Indoor),
            6 => Some(TitleScreen),
            7 => Some(Battle),
            8 => Some(UI),
            9 => Some(Player),
            10 => Some(NPC),
            _ => None,
        }
    }

    /// Convert to u8.
    pub fn as_u8(self) -> u8 {
        self as u8
    }

    /// Get the display name for this palette.
    pub fn name(&self) -> &'static str {
        use FireRedPaletteId::*;
        match self {
            Overworld => "Overworld",
            Town => "Town",
            Forest => "Forest",
            Cave => "Cave",
            Water => "Water",
            Indoor => "Indoor",
            TitleScreen => "Title Screen",
            Battle => "Battle",
            UI => "UI",
            Player => "Player",
            NPC => "NPC",
        }
    }
}

// ============================================================================
// Color constants for UI elements
// ============================================================================

/// FireRed UI colors — used for menus, dialogs, text boxes.
pub mod ui_colors {
    use dotzuki_engine::render::Rgba;

    pub const TEXT_WHITE: Rgba = Rgba::rgb(0xF8, 0xF8, 0xF8);
    pub const TEXT_LIGHT: Rgba = Rgba::rgb(0xC0, 0xC8, 0xD0);
    pub const TEXT_DARK: Rgba = Rgba::rgb(0x50, 0x50, 0x60);
    pub const TEXT_BLACK: Rgba = Rgba::rgb(0x10, 0x10, 0x18);

    pub const DIALOG_BG: Rgba = Rgba::rgb(0x38, 0x40, 0x50);
    pub const DIALOG_BORDER: Rgba = Rgba::rgb(0x60, 0x68, 0x78);
    pub const DIALOG_SHADOW: Rgba = Rgba::rgb(0x18, 0x20, 0x28);

    pub const MENU_BG: Rgba = Rgba::rgb(0x40, 0x48, 0x58);
    pub const MENU_HIGHLIGHT: Rgba = Rgba::rgb(0xE0, 0x68, 0x30);
    pub const MENU_SELECTED: Rgba = Rgba::rgb(0xF8, 0x88, 0x48);

    pub const HP_GREEN: Rgba = Rgba::rgb(0x30, 0xD8, 0x30);
    pub const HP_YELLOW: Rgba = Rgba::rgb(0xF8, 0xC0, 0x30);
    pub const HP_RED: Rgba = Rgba::rgb(0xF8, 0x30, 0x30);
    pub const HP_BG: Rgba = Rgba::rgb(0x38, 0x60, 0x30);

    pub const EXP_BLUE: Rgba = Rgba::rgb(0x40, 0x80, 0xF8);
    pub const EXP_BG: Rgba = Rgba::rgb(0x20, 0x40, 0x80);
}

// ============================================================================
// Render configuration
// ============================================================================

/// GBA screen dimensions for FireRed rendering.
pub const GBA_SCREEN_WIDTH: u32 = 240;
pub const GBA_SCREEN_HEIGHT: u32 = 160;
pub const GBA_TILE_SIZE: u32 = 8;
pub const GBA_SCREEN_TILES_X: u32 = GBA_SCREEN_WIDTH / GBA_TILE_SIZE; // 30
pub const GBA_SCREEN_TILES_Y: u32 = GBA_SCREEN_HEIGHT / GBA_TILE_SIZE; // 20

pub mod studio_items;

pub mod start_points;

pub mod studio_audio;

pub mod studio_states;

pub mod dex_habitats;
pub mod trainer_idle;

pub mod object_animation_control;

pub mod object_coordinates;

pub mod teleport_phase;
pub mod rope_motion;
pub mod rope_spin;
pub mod escape_warp;
pub mod fall_phase;

pub mod startup;

#[cfg(test)]
mod egg_getter_tests;

pub mod mon_markings;

pub mod movement_native;
pub mod field_text_native;

#[cfg(test)]
#[path = "tests/data_raw_slow_run_entry_original.rs"]
mod data_raw_slow_run_entry_original_001;
pub mod authored_abilities;

pub mod studio_title_art;
pub mod studio_screen_art;

pub mod studio_intro_art;

mod studio_ui_art;

mod studio_ui_tiles;
pub mod trainer_card;
