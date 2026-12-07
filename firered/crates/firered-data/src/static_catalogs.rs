//! Precompiled static `.rodata` asset catalogs for battle sendout, Pokédex native graphics,
//! and trainer encounter music, avoiding runtime JSON parsing and `BTreeMap` EWRAM allocations.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticChunk {
    pub offset: usize,
    pub bytes: usize,
    pub width: usize,
    pub height: usize,
}

include!(concat!(env!("OUT_DIR"), "/static_catalogs.rs"));

#[inline]
fn find_chunk(table: &'static [(&'static str, StaticChunk)], key: &str) -> Option<StaticChunk> {
    table
        .binary_search_by_key(&key, |&(k, _)| k)
        .ok()
        .map(|i| table[i].1)
}

#[inline]
pub fn sendout_chunk(key: &str) -> Option<StaticChunk> {
    find_chunk(STATIC_SENDOUT_CATALOG, key)
}

#[inline]
pub fn pokedex_front_chunk(key: &str) -> Option<StaticChunk> {
    find_chunk(STATIC_DEX_FRONT_CATALOG, key)
}

#[inline]
pub fn pokedex_mon_pal_chunk(shiny: bool, key: &str) -> Option<StaticChunk> {
    if shiny {
        find_chunk(STATIC_DEX_SHINY_PAL_CATALOG, key)
    } else {
        find_chunk(STATIC_DEX_MON_PAL_CATALOG, key)
    }
}

#[inline]
pub fn pokedex_ui_tile_chunk(key: &str) -> Option<StaticChunk> {
    find_chunk(STATIC_DEX_UI_TILES_CATALOG, key)
}

#[inline]
pub fn pokedex_ui_pal_chunk(key: &str) -> Option<StaticChunk> {
    find_chunk(STATIC_DEX_UI_PALS_CATALOG, key)
}

#[inline]
pub fn trainer_encounter_music(trainer: &str) -> Option<&'static str> {
    STATIC_TRAINER_ENCOUNTER_MUSIC
        .binary_search_by_key(&trainer, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_TRAINER_ENCOUNTER_MUSIC[i].1)
}

#[inline]
pub fn sendout_trainer(name: &str) -> Option<(u16, &'static str, u8)> {
    STATIC_SENDOUT_TRAINERS
        .binary_search_by_key(&name, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_SENDOUT_TRAINERS[i].1)
}

#[inline]
pub fn script_map_number(constant: &str) -> Option<(u16, u16)> {
    STATIC_SCRIPT_MAP_NUMBERS
        .binary_search_by_key(&constant, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_SCRIPT_MAP_NUMBERS[i].1)
}

#[inline]
pub fn obj_graphics_number(name: &str) -> Option<u16> {
    STATIC_OBJ_GFX_NUMBERS
        .binary_search_by_key(&name, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_OBJ_GFX_NUMBERS[i].1)
}

#[inline]
pub fn obj_graphics_name_by_num(num: u16) -> Option<&'static str> {
    STATIC_OBJ_GFX_NAMES_BY_NUM
        .binary_search_by_key(&num, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_OBJ_GFX_NAMES_BY_NUM[i].1)
}

#[inline]
pub fn obj_graphics_size(name: &str) -> Option<(usize, usize)> {
    STATIC_OBJ_GFX_SIZES
        .binary_search_by_key(&name, |&(k, _)| k)
        .ok()
        .map(|i| {
            let (w, h) = STATIC_OBJ_GFX_SIZES[i].1;
            (usize::from(w), usize::from(h))
        })
}

#[inline]
pub fn ql_map_section(mapsec: &str) -> Option<u16> {
    STATIC_QL_MAP_SECTIONS
        .binary_search_by_key(&mapsec, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_QL_MAP_SECTIONS[i].1)
}

#[inline]
pub fn single_effect_flags(effect: &str) -> (bool, bool, bool) {
    STATIC_SINGLE_EFFECT_META
        .binary_search_by_key(&effect, |&(k, _)| k)
        .ok()
        .map(|i| {
            let bits = STATIC_SINGLE_EFFECT_META[i].1;
            (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0)
        })
        .unwrap_or((false, false, false))
}

#[inline]
pub fn npc_text_color_code(graphics_id: &str) -> u8 {
    STATIC_NPC_TEXT_COLORS
        .binary_search_by_key(&graphics_id, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_NPC_TEXT_COLORS[i].1)
        .unwrap_or(0)
}

#[inline]
pub fn game_stat_id(name: &str) -> Option<usize> {
    STATIC_GAME_STAT_IDS
        .binary_search_by_key(&name, |&(k, _)| k)
        .ok()
        .map(|i| usize::from(STATIC_GAME_STAT_IDS[i].1))
}

#[inline]
pub fn std_string_id(name: &str) -> Option<usize> {
    STATIC_STD_STRING_IDS
        .binary_search_by_key(&name, |&(k, _)| k)
        .ok()
        .map(|i| usize::from(STATIC_STD_STRING_IDS[i].1))
}

#[inline]
pub fn multichoice_id(name: &str) -> Option<usize> {
    STATIC_MULTICHOICE_IDS
        .binary_search_by_key(&name, |&(k, _)| k)
        .ok()
        .map(|i| usize::from(STATIC_MULTICHOICE_IDS[i].1))
}

#[inline]
pub fn summary_move_text(name: &str) -> Option<&'static str> {
    STATIC_SUMMARY_MOVE_TEXT
        .binary_search_by_key(&name, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_SUMMARY_MOVE_TEXT[i].1)
}

#[inline]
pub fn summary_ability_text(name: &str) -> Option<&'static str> {
    STATIC_SUMMARY_ABILITY_TEXT
        .binary_search_by_key(&name, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_SUMMARY_ABILITY_TEXT[i].1)
}

#[inline]
pub fn npc_text_color_count() -> usize {
    STATIC_NPC_TEXT_COLORS.len()
}

/// Zero-initial-heap sparse lazy cache for static indexed records (`0 B` heap until accessed,
/// avoiding multi-KiB preallocated `[OnceLock<Box<T>>; N]` arrays on 256 KiB GBA EWRAM).
pub struct LazyIdxCache<T> {
    entries: std::sync::Mutex<Vec<(u16, Box<T>)>>,
}

impl<T> LazyIdxCache<T> {
    pub const fn new() -> Self {
        Self {
            entries: std::sync::Mutex::new(Vec::new()),
        }
    }

    pub fn get_or_init(&'static self, idx: usize, init: impl FnOnce() -> T) -> &'static T {
        let key = idx as u16;
        {
            let guard = self.entries.lock().unwrap();
            if let Ok(pos) = guard.binary_search_by_key(&key, |&(k, _)| k) {
                let ptr: *const T = &*guard[pos].1;
                // Safety: `Box<T>` allocations in `entries` are append-only and never dropped
                // or mutated, so their heap address remains valid for `'static`.
                return unsafe { &*ptr };
            }
        }
        let boxed = Box::new(init());
        let mut guard = self.entries.lock().unwrap();
        match guard.binary_search_by_key(&key, |&(k, _)| k) {
            Ok(pos) => {
                let ptr: *const T = &*guard[pos].1;
                unsafe { &*ptr }
            }
            Err(pos) => {
                guard.insert(pos, (key, boxed));
                let ptr: *const T = &*guard[pos].1;
                unsafe { &*ptr }
            }
        }
    }
}
