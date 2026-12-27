//! Battle screen art: the background, the opponent trainer's portrait and the
//! interface chrome (src/battle_bg.c, src/battle_setup.c, src/battle_interface.c).
//!
//! Backgrounds are composed at convert time (tools/firered-asset-converter/
//! convert.py) from the decomp's `graphics/battle_terrain/<dir>/` — a 32x32
//! tilemap, an 8x8-tile sheet and three 16-colour palette banks — into the
//! 240x160 screen BG3 shows with the scroll registers at 0,0. Which of the
//! `BATTLE_TERRAIN_*` constants a battle uses is decided on the way in
//! (`BattleSetup_GetTerrainId` from the map type + the tile underfoot, then
//! `GetBattleTerrainOverride` for trainer-class and map-scene overrides).

use crate::battle_gen::{BattleTerrainImage, TrainerPicImage};


/// `BATTLE_TERRAIN_*` (include/constants/battle.h:287), in table order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BattleTerrain {
    Grass,
    LongGrass,
    Sand,
    Underwater,
    Water,
    Pond,
    Mountain,
    Cave,
    Building,
    Plain,
    Link,
    Gym,
    Leader,
    Indoor2,
    Indoor1,
    Lorelei,
    Bruno,
    Agatha,
    Lance,
    Champion,
}

impl BattleTerrain {
    /// Zero-heap ROM-backed `PackedRgba` descriptor (`(name, width, height, packed)`).
    pub fn packed_image(self) -> Option<(&'static str, usize, usize, crate::PackedRgba)> {
        let name = self.asset_name();
        crate::packed_rgba::BATTLE_TERRAIN_PACKED
            .iter()
            .copied()
            .find(|&(n, ..)| n == name)
    }

    pub const ALL: [BattleTerrain; 20] = [
        BattleTerrain::Grass,
        BattleTerrain::LongGrass,
        BattleTerrain::Sand,
        BattleTerrain::Underwater,
        BattleTerrain::Water,
        BattleTerrain::Pond,
        BattleTerrain::Mountain,
        BattleTerrain::Cave,
        BattleTerrain::Building,
        BattleTerrain::Plain,
        BattleTerrain::Link,
        BattleTerrain::Gym,
        BattleTerrain::Leader,
        BattleTerrain::Indoor2,
        BattleTerrain::Indoor1,
        BattleTerrain::Lorelei,
        BattleTerrain::Bruno,
        BattleTerrain::Agatha,
        BattleTerrain::Lance,
        BattleTerrain::Champion,
    ];

    /// Asset name (the constant lowercased), matching
    /// `assets/battle_terrain/<name>.bin`.
    pub fn asset_name(self) -> &'static str {
        match self {
            BattleTerrain::Grass => "grass",
            BattleTerrain::LongGrass => "long_grass",
            BattleTerrain::Sand => "sand",
            BattleTerrain::Underwater => "underwater",
            BattleTerrain::Water => "water",
            BattleTerrain::Pond => "pond",
            BattleTerrain::Mountain => "mountain",
            BattleTerrain::Cave => "cave",
            BattleTerrain::Building => "building",
            BattleTerrain::Plain => "plain",
            BattleTerrain::Link => "link",
            BattleTerrain::Gym => "gym",
            BattleTerrain::Leader => "leader",
            BattleTerrain::Indoor2 => "indoor_2",
            BattleTerrain::Indoor1 => "indoor_1",
            BattleTerrain::Lorelei => "lorelei",
            BattleTerrain::Bruno => "bruno",
            BattleTerrain::Agatha => "agatha",
            BattleTerrain::Lance => "lance",
            BattleTerrain::Champion => "champion",
        }
    }

    /// The 240x160 RGBA screen for this terrain.
    pub fn image(self) -> Option<&'static BattleTerrainImage> {
        battle_terrain_image(self.asset_name())
    }

    /// The `BATTLE_TERRAIN_*` numeric id (the value the engine stores in
    /// `Battle::terrain` / the decomp's `gBattleTerrain`).
    pub fn id(self) -> u8 {
        BattleTerrain::ALL.iter().position(|t| *t == self).unwrap() as u8
    }

    /// From a `BATTLE_TERRAIN_*` id; out-of-range ids fall back to PLAIN
    /// (battle_bg.c LoadBattleTerrainGfx does the same).
    pub fn from_id(id: u8) -> BattleTerrain {
        BattleTerrain::ALL.get(id as usize).copied().unwrap_or(BattleTerrain::Plain)
    }
}

/// A composed battle background by asset name.
pub fn battle_terrain_image(name: &str) -> Option<&'static BattleTerrainImage> {
    if let Some(custom) = crate::studio_battle_art::image(name) {
        return Some(custom);
    }
    let idx = crate::packed_rgba::BATTLE_TERRAIN_PACKED
        .iter()
        .position(|(n, ..)| *n == name)?;
    let (n, width, height, ref packed) = crate::packed_rgba::BATTLE_TERRAIN_PACKED[idx];
    #[cfg(target_os = "none")]
    {
        // Never pin a `RING`-evictable slice inside `OnceLock` on GBA!
        struct SyncTerrain(core::cell::UnsafeCell<BattleTerrainImage>);
        unsafe impl Sync for SyncTerrain {}
        static SLOT: SyncTerrain = SyncTerrain(core::cell::UnsafeCell::new(BattleTerrainImage {
            name: "",
            width: 0,
            height: 0,
            pixels: &[],
        }));
        let pixels = packed.as_static_slice();
        unsafe {
            let p = &mut *SLOT.0.get();
            *p = BattleTerrainImage {
                name: n,
                width,
                height,
                pixels,
            };
            Some(p)
        }
    }
    #[cfg(not(target_os = "none"))]
    {
        static SLOTS: [std::sync::OnceLock<BattleTerrainImage>; 32] =
            [const { std::sync::OnceLock::new() }; 32];
        Some(SLOTS[idx].get_or_init(|| BattleTerrainImage {
            name: n,
            width,
            height,
            pixels: packed.as_static_slice(),
        }))
    }
}

/// The battle screen's width: the view inside a terrain asset.
pub const TERRAIN_VIEW_W: usize = 240;

/// The battle screen's height: the view inside a terrain asset. The vertical
/// margin (M1034) is the mirror of the horizontal one above.
pub const TERRAIN_VIEW_H: usize = 160;

/// BG3 wraps through the last tile of the map on an upward scroll.
/// The stock terrain assets retain its last four lines. The tile repeats
/// those lines in both halves, including during Barrage's eight-pixel shake.
pub fn terrain_row(height: usize, y: i32) -> usize {
    let margin = (height.saturating_sub(TERRAIN_VIEW_H) / 2) as i32;
    let row = y + margin;
    if margin == 4 && (-4..0).contains(&row) {
        return (row + 4) as usize;
    }
    row.clamp(0, height.saturating_sub(1) as i32) as usize
}

impl BattleTerrainImage {
    /// The asset's own left margin (M881): the battle *view* — the 240-px
    /// screen the ROM shows at `gBattle_BG3_X = 0` — starts here, and the
    /// pixels on either side are the map's real neighbouring columns, which a
    /// non-zero `gBattle_BG3_X` (Earthquake's shake, `AnimTask_HorizontalShake`)
    /// scrolls into view.
    ///
    /// `battle.rs`'s `blit_bg` takes the same `(width - 240) / 2`, so the two
    /// stay in step; a renderer that draws the asset from column 0 would shift
    /// the whole field by the margin.
    pub fn margin(&self) -> usize {
        self.width.saturating_sub(TERRAIN_VIEW_W) / 2
    }

    /// The asset's own *top* margin (M1034): the 160-px *view* — the rows the
    /// screen shows with `gBattle_BG3_Y = 0` — starts here, the mirror of
    /// [`BattleTerrainImage::margin`] above. The rows on either side are the
    /// map's real neighbouring rows, which a non-zero `gBattle_BG3_Y`
    /// (`AnimTask_ShakeBattleTerrain`, ROCK_TOMB/BLAST_BURN/HYPER_VOICE's
    /// vertical half) scrolls into view; the rows *above* the view are the
    /// map's own last rows, because the scroll wraps there.
    ///
    /// `battle.rs`'s `blit_bg` takes the same `(height - 160) / 2`, so the two
    /// stay in step; a renderer that draws the asset from row 0 would shift the
    /// whole field up by the margin.
    pub fn vmargin(&self) -> usize {
        self.height.saturating_sub(TERRAIN_VIEW_H) / 2
    }

    /// The RGBA of the *view-relative* pixel `(x, y)` — what the screen shows
    /// there at scroll 0, alpha included (index-0 pixels are transparent).
    pub fn view_pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let i = ((self.vmargin() + y).min(self.height.saturating_sub(1)) * self.width
            + (self.margin() + x).min(self.width.saturating_sub(1)))
            * 4;
        [
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        ]
    }
}

/// The evolution cutscene's own view of `BATTLE_TERRAIN_PLAIN` (M863): the
/// scene forces that terrain on itself and sets `gBattle_BG3_X = 256`
/// (src/evolution_scene.c:238, and `RestoreBgAfterAnim` never resets BG3), so
/// its page shows the map's *second* screen block — the half the battle view's
/// 240-px asset never reaches. Composed by scripts/verify_battle_art.py's
/// `compose(..., hofs=256)` and verified against the decomp byte for byte.
pub fn evolution_terrain_packed() -> crate::PackedRgba {
    crate::packed_rgba::EVOLUTION_TERRAIN_PACKED
}

pub fn evolution_terrain() -> &'static [u8] {
    crate::studio_screen_art::layer("evolution_bg").unwrap_or_else(|| crate::packed_rgba::EVOLUTION_TERRAIN_PACKED.as_static_slice())
}

/// Zero-heap `PackedRgba` descriptor for a non-custom trainer battle portrait (`64×64`).
pub fn trainer_pic_packed(name: &str) -> Option<&'static crate::packed_rgba::PackedRgba> {
    if crate::studio_graphics::trainer_pic(name).is_some()
        || crate::studio_species_art::trainer_pic(name).is_some()
    {
        return None;
    }
    let idx = crate::packed_rgba::TRAINER_PIC_PACKED
        .iter()
        .position(|(n, ..)| *n == name)?;
    Some(&crate::packed_rgba::TRAINER_PIC_PACKED[idx].3)
}

/// A trainer battle portrait by `TRAINER_PIC_*` name.
pub fn trainer_pic(name: &str) -> Option<&'static TrainerPicImage> {
    if let Some(image)=crate::studio_graphics::trainer_pic(name) {return Some(image)}
    if let Some(custom)=crate::studio_species_art::trainer_pic(name) {return Some(custom)}
    let idx = crate::packed_rgba::TRAINER_PIC_PACKED
        .iter()
        .position(|(n, ..)| *n == name)?;
    let (n, width, height, ref packed) = crate::packed_rgba::TRAINER_PIC_PACKED[idx];
    #[cfg(target_os = "none")]
    {
        // Never pin a `RING`-evictable slice inside `OnceLock` on GBA!
        struct SyncPic(core::cell::UnsafeCell<TrainerPicImage>);
        unsafe impl Sync for SyncPic {}
        static SLOT: SyncPic = SyncPic(core::cell::UnsafeCell::new(TrainerPicImage {
            name: "",
            width: 0,
            height: 0,
            pixels: &[],
        }));
        let pixels = packed.as_static_slice();
        unsafe {
            let p = &mut *SLOT.0.get();
            *p = TrainerPicImage {
                name: n,
                width,
                height,
                pixels,
            };
            Some(p)
        }
    }
    #[cfg(not(target_os = "none"))]
    {
        static SLOTS: [std::sync::OnceLock<TrainerPicImage>; 160] =
            [const { std::sync::OnceLock::new() }; 160];
        Some(SLOTS[idx].get_or_init(|| TrainerPicImage {
            name: n,
            width,
            height,
            pixels: packed.as_static_slice(),
        }))
    }
}

// ── battler sprite placement ──

/// One species' `MonCoords` (src/data/pokemon_graphics/*_pic_coordinates.h)
/// plus its enemy-side elevation: the drawn size in pixels and the y-offset
/// that drops the art onto the battler's ground line
/// (`GetBattlerSpriteFinal_Y`).
#[derive(serde::Deserialize, Debug, Clone, Copy, Default)]
pub struct MonCoords {
    pub front_w: u16,
    pub front_h: u16,
    pub front_y: u16,
    pub back_w: u16,
    pub back_h: u16,
    pub back_y: u16,
}

include!(concat!(env!("OUT_DIR"), "/static_battle_bg.rs"));

/// `sBattlerCoords[IS_DOUBLE_BATTLE()][position]` (battle_anim_mons.c:31):
/// the sprite CENTRE each battler's picture is drawn at, in a single battle.
/// B_POSITION_PLAYER_LEFT = (72, 80), B_POSITION_OPPONENT_LEFT = (176, 40).
pub const PLAYER_LEFT_CENTER: (i32, i32) = (72, 80);
pub const OPPONENT_LEFT_CENTER: (i32, i32) = (176, 40);

/// The mon art is a 64x64 canvas centred on the battler coordinate.
pub const MON_CANVAS: i32 = 64;

/// The enemy shadow sprite (`gSpriteTemplate_EnemyShadow`, 32x8) is created at
/// (COORD_X, COORD_Y + 29) — a centre — and only shown for species with a
/// non-zero `gEnemyMonElevation` (battle_gfx_sfx_util.c:897).
pub const ENEMY_SHADOW_CENTER_Y_OFFSET: i32 = 29;
pub const ENEMY_SHADOW_W: i32 = 32;
pub const ENEMY_SHADOW_H: i32 = 8;

/// A species' battle picture metrics; unknown names fall back to a 64x64
/// picture with no offset.
pub fn mon_coords(species: &str) -> (MonCoords, u8) {
    let species = crate::studio_species::graphics_source(species);
    let cmp_upper = |entry_key: &str| -> core::cmp::Ordering {
        entry_key
            .bytes()
            .cmp(species.bytes().map(|b| b.to_ascii_uppercase()))
    };
    if let Ok(idx) = STATIC_MON_COORDS.binary_search_by(|&(k, _, _)| cmp_upper(k)) {
        let (_, coords, elev) = STATIC_MON_COORDS[idx];
        return (coords, elev);
    }
    (
        MonCoords {
            front_w: 64,
            front_h: 64,
            front_y: 0,
            back_w: 64,
            back_h: 64,
            back_y: 0,
        },
        0,
    )
}

/// The double battle's `sBattlerCoords[TRUE]` slots, by battler position:
/// player left, opponent left, player right, opponent right
/// (battle_anim_mons.c:39-44). Same use as the single-battle pair above.
pub const PLAYER_LEFT_CENTER_DOUBLES: (i32, i32) = (32, 80);
pub const OPPONENT_LEFT_CENTER_DOUBLES: (i32, i32) = (200, 40);
pub const PLAYER_RIGHT_CENTER_DOUBLES: (i32, i32) = (90, 88);
pub const OPPONENT_RIGHT_CENTER_DOUBLES: (i32, i32) = (152, 32);

/// The player's back picture's top-left corner in a double battle; `right`
/// picks the second slot.
pub fn player_pic_origin_doubles(species: &str, right: bool) -> (i32, i32) {
    let (c, _) = mon_coords(species);
    let center = if right {
        PLAYER_RIGHT_CENTER_DOUBLES
    } else {
        PLAYER_LEFT_CENTER_DOUBLES
    };
    (
        center.0 - MON_CANVAS / 2,
        center.1 + c.back_y as i32 - MON_CANVAS / 2 + 1,
    )
}

/// The enemy front picture's top-left corner in a double battle.
pub fn enemy_pic_origin_doubles(species: &str, right: bool) -> (i32, i32) {
    let (c, elevation) = mon_coords(species);
    let center = if right {
        OPPONENT_RIGHT_CENTER_DOUBLES
    } else {
        OPPONENT_LEFT_CENTER_DOUBLES
    };
    (
        center.0 - MON_CANVAS / 2,
        center.1 + c.front_y as i32 - elevation as i32 - MON_CANVAS / 2,
    )
}

/// `GetBattlerSpriteFinal_Y` for the enemy side: the battler's y plus the
/// picture offset minus the elevation (floaters hover).
pub fn enemy_pic_center_y(species: &str) -> i32 {
    let (c, elevation) = mon_coords(species);
    OPPONENT_LEFT_CENTER.1 + c.front_y as i32 - elevation as i32
}

/// The enemy front picture's top-left corner (the 64x64 art canvas).
pub fn enemy_pic_origin(species: &str) -> (i32, i32) {
    (
        OPPONENT_LEFT_CENTER.0 - MON_CANVAS / 2,
        enemy_pic_center_y(species) - MON_CANVAS / 2,
    )
}

/// The player's back picture's top-left corner.
///
/// The ROM centres the sprite on `sBattlerCoords[...].y + y_offset` and puts
/// the 64x64 canvas' corner at `centre - 32` (sCenterToCornerVecTable), which
/// is where the sprite sits while `y2 = 0` — the state it is created in and the
/// one `EndBounceEffect` pins it back to. This port draws at `origin + (y2-1)`
/// (battle.rs `bounce_off`: the ROM's `y2 = Sin(index, 1) + 1` less its own
/// one), so the origin here is the art's *rest* place — the `y2 = 1` frame,
/// one pixel below that corner. Measured off the ROM's move-list frames
/// (docs/regression-m418): its mon rests on row 78 (y2 = 1) and drops to 77
/// when the bounce's `y2 = 0` — the phase our action-menu scene happened to
/// sample before, which is how the off-by-one stayed hidden.
pub fn player_pic_origin(species: &str) -> (i32, i32) {
    let (c, _) = mon_coords(species);
    (
        PLAYER_LEFT_CENTER.0 - MON_CANVAS / 2,
        PLAYER_LEFT_CENTER.1 + c.back_y as i32 - MON_CANVAS / 2 + 1,
    )
}

// ── shiny sprites (graphics/pokemon/<species>/shiny.pal) ──

fn find_shiny_row(species: &str) -> Option<(&'static str, &'static [([u8; 3], [u8; 3])])> {
    let cmp_lower = |entry_key: &str| -> core::cmp::Ordering {
        entry_key
            .bytes()
            .cmp(species.bytes().map(|b| b.to_ascii_lowercase()))
    };
    let idx = STATIC_SHINY_MAP
        .binary_search_by(|&(k, _)| cmp_lower(k))
        .ok()?;
    Some(STATIC_SHINY_MAP[idx])
}

/// The species directory a Pokedex name maps to (the sprite index keys) or
/// `None` when that species has no shiny palette (egg, ghost).
pub fn shiny_species_dir(species: &str) -> Option<&'static str> {
    find_shiny_row(species).map(|(dir, _)| dir)
}

/// Zero-heap per-colour shiny remap (`normal.pal` -> `shiny.pal`), returning `rgb` unchanged if unmapped.
#[inline]
pub fn remap_shiny_rgb(species: &str, rgb: [u8; 3]) -> [u8; 3] {
    if let Some((_, map)) = find_shiny_row(species) {
        for &(from, to) in map {
            if rgb == from {
                return to;
            }
        }
    }
    rgb
}

/// Recolour an RGBA battle sprite through the species' shiny palette: the
/// original art is 4bpp indices baked with the normal palette, so each pixel
/// colour maps back through `normal.pal` -> `shiny.pal` (both from the
/// decomp's `graphics/pokemon/<species>/`). Alpha is preserved.
pub fn tint_shiny(species: &str, rgba: &[u8]) -> Option<Vec<u8>> {
    let (_, map) = find_shiny_row(species)?;
    if map.is_empty() {
        return None;
    }
    let mut out = rgba.to_vec();
    for px in out.chunks_exact_mut(4) {
        if px[3] == 0 {
            continue;
        }
        for &(from, to) in map {
            if px[0] == from[0] && px[1] == from[1] && px[2] == from[2] {
                px[0] = to[0];
                px[1] = to[1];
                px[2] = to[2];
                break;
            }
        }
    }
    Some(out)
}

// ── battle screen chrome (graphics/battle_interface/) ──

/// BG0's message-box frame: 240x160 RGBA, transparent outside the box
/// (`gBattleInterface_Textbox_Gfx` + `.bin` tilemap, loaded at BG_PLT_ID(0)).
/// The START menu's help-bar descriptions (`sStartMenuDescPointers` in
/// `sStartMenuOrder`'s order), from assets/menu_descs.json
/// (`extract_menu_descs`): the bar under the menu shows the highlighted row's
/// line, `\n` splitting the two lines (help_message.c).
pub fn menu_descs() -> &'static [String] {
    use std::sync::OnceLock;
    static DESCS: OnceLock<Vec<String>> = OnceLock::new();
    DESCS.get_or_init(|| STATIC_MENU_DESCS.iter().map(|s| (*s).to_string()).collect())
}

/// The bag screen's background (240x160 RGBA, `graphics/item_menu`'s BG1):
/// the pocket tabs, the list window's frame and the bottom bar come from the
/// ROM's own tilemap (see `extract_bag_screen`).
/// The backpack artwork for the ITEMS pocket (64x64 RGBA, `bag_male.png`'s
/// frame 2 + `bag.pal`).
pub fn bag_male() -> &'static [u8] {
    crate::studio_screen_art::layer("bag_sprite").unwrap_or_else(|| crate::packed_rgba::BAG_MALE_PACKED.as_static_slice())
}

pub fn bag_female() -> &'static [u8] {
    crate::packed_rgba::BAG_FEMALE_PACKED.as_static_slice()
}
pub fn bag_sprite_packed(female: bool) -> crate::PackedRgba {
    if female {
        crate::packed_rgba::BAG_FEMALE_PACKED
    } else {
        crate::packed_rgba::BAG_MALE_PACKED
    }
}

pub fn bag_bg_packed(female: bool) -> crate::PackedRgba {
    if female {
        crate::packed_rgba::BAG_BG_FEMALE_PACKED
    } else {
        crate::packed_rgba::BAG_BG_PACKED
    }
}

pub fn item_pc_bg_packed() -> crate::PackedRgba {
    crate::packed_rgba::ITEM_PC_BG_PACKED
}

pub fn textbox_frame_packed() -> crate::PackedRgba {
    crate::packed_rgba::TEXTBOX_FRAME_PACKED
}

pub fn bag_bg_female() -> &'static [u8] {
    crate::packed_rgba::BAG_BG_FEMALE_PACKED.as_static_slice()
}

pub fn bag_bg() -> &'static [u8] {
    crate::studio_screen_art::layer("bag_bg").unwrap_or_else(|| crate::packed_rgba::BAG_BG_PACKED.as_static_slice())
}

pub fn item_pc_bg() -> &'static [u8] {
    crate::studio_screen_art::layer("item_pc_bg").unwrap_or_else(|| crate::packed_rgba::ITEM_PC_BG_PACKED.as_static_slice())
}

pub fn pokemon_storage_screen() -> &'static [u8] {
    crate::packed_rgba::POKEMON_STORAGE_SCREEN_PACKED.as_static_slice()
}

/// Editable static storage plane, with waveform poses kept as sprites.
/// The legacy `pokemon_storage_screen` remains the native composed reference.
pub fn pokemon_storage_background() -> &'static [u8] {
    crate::studio_screen_art::layer("storage_bg").unwrap_or_else(|| crate::packed_rgba::POKEMON_STORAGE_SCREEN_BASE_PACKED.as_static_slice())
}

/// The storage screen's drifting plane (BG3, `scrolling_bg`): the 32x32-pixel
/// patch the ROM's tilemap repeats.  `CB2_PokeStorage` calls
/// `ScrollBackground()` every frame — `ChangeBgX(3, 128, 1)` and
/// `ChangeBgY(3, 128, 2)`, half a pixel each, so the 16-colour BG shows a whole
/// pixel of drift every second frame, +x and -y — and the port tiles this patch
/// at that offset (see `PcMenu`'s storage page).
pub fn pokemon_storage_scroll_pattern() -> &'static [u8] {
    crate::studio_screen_art::layer("storage_pattern").unwrap_or(crate::battle_gen::POKEMON_STORAGE_SCROLL_PATTERN)
}

/// The PKMN DATA panel's **display-mon half** (M888): `pkmn_data.bin`'s rows
/// 0-1 — the same 8x2 text tiles the backdrop carries, written with palette
/// bank 0 (`interface.pal`) instead of bank 2 — a 64x16 RGBA block to blit at
/// tile (1,0) over the backdrop's 「no display mon」 half
/// (`TilemapUtil_SetRect(…, 0, 0, 8, 2)` while a mon is displayed,
/// pokemon_storage_system_tasks.c:2319-2333).
pub fn pokemon_storage_display_panel() -> &'static [u8] {
    crate::studio_screen_art::layer("storage_panel").unwrap_or(crate::battle_gen::POKEMON_STORAGE_DISPLAY_PANEL)
}

/// The seven 16x8 waveform frames (`waveform.png`, tiles 0..13, `misc2.pal`),
/// in anim order: 0 the left 「off」 pose and 4 the right one (the pair the
/// backdrop carries) are what the no-display state shows
/// (`StartSpriteAnim(sprite, i * 2)`), while a displayed mon runs
/// `sAnim_Waveform_{Left,Right}On` — 2, 4, 6 and 10, 4, 12, eight frames a
/// step, looping (`UpdateWaveformAnimation`, pokemon_storage_system_tasks.c:
/// 2319-2333 and :356-380).
pub fn pokemon_storage_waveform(frame: usize) -> &'static [u8] {
    let blob = crate::studio_ui_art::sheet("storage_waveform").unwrap_or(crate::battle_gen::POKEMON_STORAGE_WAVEFORM);
    let frame = frame.min(6);
    &blob[frame * 16 * 8 * 4..(frame + 1) * 16 * 8 * 4]
}

/// The marking combo's own image for a marking nibble (M888): 16 pre-composed
/// 32x8 images, one per combination of the four marks
/// (`graphics/misc/mon_markings.png` + `mon_markings.gbapal`, the palette
/// `PALTAG_MARKING_COMBO` resolves to; `UpdateMonMarkingTiles` copies image
/// `markings` into the sprite's tiles, mon_markings.c:601-604).  The storage
/// screen draws it centered at (40, 150) (`CreateMarkingComboSprite`,
/// pokemon_storage_system_tasks.c:2185).
pub fn mon_markings(markings: u8) -> &'static [u8] {
    let blob = crate::studio_ui_art::sheet("storage_markings").unwrap_or(crate::battle_gen::MON_MARKINGS);
    let image = (markings & 0xF) as usize;
    &blob[image * 32 * 8 * 4..(image + 1) * 32 * 8 * 4]
}

/// One 32x32 frame of the storage screen's hand cursor (`cursor.png` +
/// `misc2.pal` = `PALTAG_MISC_2`): 0 and 1 are the two poses
/// `sAnim_Cursor_Bouncing` alternates (30 frames each) while the hand sits
/// still, 2 the open hand and 3 the fist the grab/place paths use.
pub fn pokemon_storage_cursor(frame: usize) -> &'static [u8] {
    let blob = crate::studio_ui_art::sheet("storage_cursor").unwrap_or(crate::battle_gen::POKEMON_STORAGE_CURSOR);
    let frame = frame.min(3);
    &blob[frame * 32 * 32 * 4..(frame + 1) * 32 * 32 * 4]
}

/// The cursor's 16x16 drop shadow (`cursor_shadow.png`), drawn at
/// `(cursor.x, cursor.y + 20)` (`SpriteCB_CursorShadow`,
/// pokemon_storage_system_data.c:1855-1858).
pub fn pokemon_storage_cursor_shadow() -> &'static [u8] {
    crate::studio_ui_art::sheet("storage_shadow").unwrap_or(crate::battle_gen::POKEMON_STORAGE_CURSOR_SHADOW)
}

/// One of the list menus' four 16x16 scroll-arrow frames (`red_arrow_other.png`
/// + `red_arrow.pal`), in the anim order the ROM's
/// `sSpriteAnimTable_ScrollArrowIndicator` uses: 0 the right-pointing triangle
/// (`SCROLL_ARROW_LEFT`), 1 its mirror (`SCROLL_ARROW_RIGHT`), 2 the barbed up
/// arrow (`SCROLL_ARROW_UP`), 3 its mirror (`SCROLL_ARROW_DOWN`).
/// One of the item menus' two swap-line cells (`bag_swap.png`): 0 the left
/// cap (`ANIM_SWAP_LINE_START`, drawn h-flipped for the right end) and 1 the
/// plain middle segment (`ANIM_SWAP_LINE_MID`), each 16x16 RGBA.
pub fn bag_swap(cell: usize) -> &'static [u8] {
    let cell = cell.min(1);
    &crate::studio_ui_art::sheet("bag_swap").unwrap_or(crate::battle_gen::BAG_SWAP)[cell * 16 * 16 * 4..(cell + 1) * 16 * 16 * 4]
}

/// The list menus' red-arrow cursor (`red_arrow.png` + `red_arrow.pal`, one
/// 16x16 RGBA frame): the `LISTFIELD_CURSORKIND` 1 cursor the item PC's move
/// mode draws on its row (`ListMenuAddRedArrowCursorObject`).
pub fn red_arrow() -> &'static [u8] {
    crate::studio_ui_art::sheet("red_arrow").unwrap_or(crate::battle_gen::RED_ARROW)
}

pub fn scroll_arrow(anim: usize) -> &'static [u8] {
    let anim = anim.min(3);
    &crate::studio_ui_art::sheet("scroll_arrow").unwrap_or(crate::battle_gen::SCROLL_ARROWS)[anim * 16 * 16 * 4..(anim + 1) * 16 * 16 * 4]
}

pub fn textbox_frame() -> &'static [u8] {
    crate::studio_screen_art::layer("battle_textbox").unwrap_or_else(|| crate::packed_rgba::TEXTBOX_FRAME_PACKED.as_static_slice())
}

/// The enemy mon's ground shadow (32x8 RGBA, `enemy_mon_shadow.png`).
pub fn enemy_mon_shadow() -> &'static [u8] {
    crate::studio_ui_art::sheet("enemy_mon_shadow").unwrap_or(crate::battle_gen::ENEMY_MON_SHADOW)
}

/// One healthbox element strip (HP bars in nine fill levels, EXP bar, status
/// badges) as 8x8 RGBA tiles, `src/battle_interface.c`'s `gBattleInterface_Gfx`.
pub struct BattleIfaceElement {
    pub name: &'static str,
    /// 8x8 RGBA tiles in the strip.
    pub pixels: &'static [u8],
}

impl BattleIfaceElement {
    /// Tile `k` (8x8 RGBA).
    pub fn tile(&self, k: usize) -> &[u8] {
        &self.pixels[k * 256..(k + 1) * 256]
    }

    pub fn tiles(&self) -> usize {
        self.pixels.len() / 256
    }
}

/// A named element strip by the converter's name (`hp_bar_green`, `status_psn`,
/// ...).
pub fn element(name: &str) -> Option<BattleIfaceElement> {
    let e = crate::battle_gen::BATTLE_IFACE_ELEMENTS.iter().find(|e| e.name == name)?;
    Some(BattleIfaceElement {
        name: e.name,
        pixels: crate::studio_ui_art::sheet(name).unwrap_or(&crate::battle_gen::BATTLE_IFACE_ELEMENTS_BIN
            [e.offset..e.offset + e.tiles * 256]),
    })
}

/// The opponent's single-battle healthbox art (128x32 RGBA,
/// `healthbox_singles_opponent.png` drawn with `healthbox.pal`).
pub fn healthbox_opponent() -> &'static [u8] {
    crate::studio_ui_art::sheet("healthbox_opponent").unwrap_or(crate::battle_gen::HEALTHBOX_OPPONENT)
}

/// The player's single-battle healthbox art (128x64 RGBA,
/// `healthbox_singles_player.png`: the name/level box plus the HP-number strip
/// and the EXP bar row).
pub fn healthbox_player() -> &'static [u8] {
    crate::studio_ui_art::sheet("healthbox_player").unwrap_or(crate::battle_gen::HEALTHBOX_PLAYER)
}

/// A double battle's boxes: both sides use a 128x32 sheet made of two 64x32 sprites
/// (healthbox_doubles_{player,opponent}.png).
pub fn healthbox_doubles_player() -> &'static [u8] {
    crate::studio_ui_art::sheet("healthbox_doubles_player").unwrap_or(crate::battle_gen::HEALTHBOX_DOUBLES_PLAYER)
}

pub fn healthbox_doubles_opponent() -> &'static [u8] {
    crate::studio_ui_art::sheet("healthbox_doubles_opponent").unwrap_or(crate::battle_gen::HEALTHBOX_DOUBLES_OPPONENT)
}

/// Where `InitBattlerHealthboxCoords` (battle_interface.c:726) puts each box:
/// the sprite's centre, so with the 64x32 corner vector (-32, -16) the art's
/// top-left is the centre less (32, 16). Single battles: opponent (44,30),
/// player (158,88). Double battles: player left (159,75), player right
/// (171,100), opponent left (44,19), opponent right (32,44).
pub const HEALTHBOX_CENTERS_SINGLES: [(i32, i32); 2] = [(158, 88), (44, 30)];
pub const HEALTHBOX_CENTERS_DOUBLES: [(i32, i32); 4] =
    [(159, 75), (44, 19), (171, 100), (32, 44)];

/// The top-left corner of a healthbox at a centre (the 64x32 art).
pub fn healthbox_origin(center: (i32, i32)) -> (i32, i32) {
    (center.0 - 32, center.1 - 16)
}

pub const HEALTHBOX_W: usize = 128;
pub const HEALTHBOX_OPPONENT_H: usize = 32;
pub const HEALTHBOX_PLAYER_H: usize = 64;
pub const HEALTHBOX_DOUBLES_H: usize = 32;

/// Where a trainer portrait sits (every `gTrainerFrontPicCoords` entry is a
/// 64x64 pic — size 8): `OpponentHandleDrawTrainerPic` centres it at
/// (176, (8 - size) * 4 + 40) = (176, 40), so with the 64x64 centre-to-corner
/// vector the art's top-left is (144, 8) — which the ROM's own intro frame
/// confirms pixel-for-pixel (docs/regression-m413).
pub const TRAINER_PIC_X: i32 = 144;
pub const TRAINER_PIC_Y: i32 = 8;

/// One 64x64 frame of a player's battle back *sheet* (`gTrainerBackPicTable`:
/// five stacked frames — the idle plus the throw animation, `sAnimCmd_Red_1` =
/// `FRAME(1, 20) FRAME(2, 6) FRAME(3, 6) FRAME(4, 24) FRAME(0, 1)`), picked by
/// the save's gender like `PlayerHandleDrawTrainerPic`.
pub fn trainer_back_pic_frame(name: &str, frame: usize) -> Option<&'static [u8]> {
    let sheet = match name {
        "red" => crate::studio_ui_art::sheet("battle_back_red").unwrap_or(crate::battle_gen::TRAINER_BACK_PIC_RED),
        "leaf" => crate::studio_ui_art::sheet("battle_back_leaf").unwrap_or(crate::battle_gen::TRAINER_BACK_PIC_LEAF),
        "old_man" => include_bytes!("../../../assets/trainer_back_pics/old_man_back_pic.bin"),
        "pokedude" => {
            static ART:std::sync::LazyLock<Vec<u8>>=std::sync::LazyLock::new(|| {
                let tiles=include_bytes!("../../../assets/teachy_tv_native/pokedude_back.4bpp");
                let pal=include_bytes!("../../../assets/teachy_tv_native/pokedude_back.gbapal");
                let mut rgba=vec![0;4*64*64*4];
                for frame in 0..4 {for y in 0..64 {for x in 0..64 {
                    let offset=frame*2048+((y/8)*8+x/8)*32+(y%8)*4+(x%8)/2;
                    let index=usize::from((tiles[offset]>>((x%2)*4))&15);
                    if index==0 {continue;}
                    let color=u16::from_le_bytes([pal[index*2],pal[index*2+1]]);
                    let at=((frame*64+y)*64+x)*4;
                    for channel in 0..3 {let c=((color>>(channel*5))&31) as u8;rgba[at+channel]=(c<<3)|(c>>2);}
                    rgba[at+3]=255;
                }}}
                rgba
            });
            &ART
        },
        _ => return None,
    };
    sheet.get(frame * 64 * 64 * 4..(frame + 1) * 64 * 64 * 4)
}

/// The sheet's idle frame (frame 0) — what the battle shows on the player's
/// side until the send-out replaces it with the mon; a Safari Zone battle never
/// sends a mon, so it stays.
pub fn trainer_back_pic(name: &str) -> Option<&'static [u8]> {
    trainer_back_pic_frame(name, 0)
}

/// The throw animation's own schedule (`sAnimCmd_*_1`): each step is
/// `(frame, how many frames it holds)`.
pub const TRAINER_BACK_THROW_ANIM: [(usize, u32); 5] =
    [(1, 20), (2, 6), (3, 6), (4, 24), (0, 1)];

/// Which sheet frame the throw animation is showing `t` frames after
/// `StartSpriteAnim(sprite, 1)` (`PlayerHandleIntroTrainerBallThrow`). Past the
/// animation's end the picture stays on the idle frame.
pub fn trainer_back_throw_frame(t: u32) -> usize {
    let mut left = t;
    for (frame, hold) in TRAINER_BACK_THROW_ANIM {
        if left < hold {
            return frame;
        }
        left -= hold;
    }
    0
}

/// Where the player's back picture sits in a single battle: the sprite centre
/// (80, 80) (`PlayerHandleDrawTrainerPic`, `(8 - size) * 4 + 80` with size 8)
/// minus the 64x64 centre-to-corner vector — the ROM's own intro frame has the
/// art's first pixel exactly at (48, 48) (docs/regression-m412).
pub const TRAINER_BACK_PIC_X: i32 = 48;
pub const TRAINER_BACK_PIC_Y: i32 = 48;

/// The Safari Zone's player-side healthbox art (128x64 RGBA,
/// `healthbox_safari.png` with `healthbox.pal`): `CreateSafariPlayerHealthboxSprites`
/// builds it from two 64x64 sprites at the player's healthbox centre, so the
/// art's top-left is (126, 56). Its two runtime texts are drawn by the port.
pub fn healthbox_safari() -> &'static [u8] {
    crate::studio_ui_art::sheet("healthbox_safari").unwrap_or(crate::battle_gen::HEALTHBOX_SAFARI)
}

/// The party-summary tray art (128x8 RGBA, `party_summary_bar.png` drawn with
/// `healthbox.pal`) — `gBattleInterface_PartySummaryBar_Gfx`. The player's
/// tray shows it as-is; the opponent's is h-flipped (`CreatePartyStatusSummarySprites`
/// sets `oam.matrixNum = ST_OAM_HFLIP`).
pub fn party_summary_bar() -> &'static [u8] {
    crate::studio_ui_art::sheet("party_summary_bar").unwrap_or(crate::battle_gen::PARTY_SUMMARY_BAR)
}

pub const PARTY_SUMMARY_BAR_W: usize = 128;
pub const PARTY_SUMMARY_BAR_H: usize = 8;

/// The healthbox sprite palette (`healthbox.pal`) as RGBA: the battle panels'
/// cream fill and dark-green border come from here.
pub fn healthbox_color(index: usize) -> [u8; 3] {
    let p = crate::studio_ui_tiles::palette("battle_healthbox_colors").unwrap_or(crate::battle_gen::HEALTHBOX_PALETTE);
    [p[index * 4], p[index * 4 + 1], p[index * 4 + 2]]
}

/// `POKéMON` healthbox palette slots (`healthbox.pal`).
pub const HEALTHBOX_FILL: usize = 2;
pub const HEALTHBOX_BORDER: usize = 6;
/// Healthbox text colours (`AddTextPrinterAndCreateWindowOnHealthbox`'s
/// `color[3] = {2, 1, 3}`: fill 2, ink 1, shadow 3).
pub const HEALTHBOX_INK: usize = 1;
/// The gender symbols' ink slots (♂ cyan-blue 11, ♀ pink 10 —
/// `TEXT_DYNAMIC_COLOR_1/2` in UpdateNickInHealthbox).
pub const GENDER_MALE_SLOT: usize = 11;
pub const GENDER_FEMALE_SLOT: usize = 10;
pub const HEALTHBOX_INK_SHADOW: usize = 3;
/// Battle message colours (`sBattleTextColors[B_WIN_MSG]` with the textbox
/// palette: fill 15, ink 1, shadow 6).
pub const TEXTBOX_INK: usize = 1;
pub const TEXTBOX_INK_SHADOW: usize = 6;

/// A `textbox1.pal` + `textbox2.pal` colour (BG_PLT_ID(0) of the message box).
pub fn textbox_color(index: usize) -> [u8; 3] {
    let p = crate::studio_ui_tiles::palette("battle_message_colors").unwrap_or(crate::battle_gen::TEXTBOX_PALETTE);
    [p[index * 4], p[index * 4 + 1], p[index * 4 + 2]]
}

/// The status badge for a condition, front-battler art (`TRAINER`-side icons
/// are separate copies of the same art in the ROM sheet).
pub fn status_badge(condition: &crate::battle::StatusCondition) -> Option<BattleIfaceElement> {
    use crate::battle::StatusCondition as S;
    let name = match condition {
        S::Poison => "status_psn",
        S::Paralysis => "status_par",
        S::Sleep(_) => "status_slp",
        S::Freeze => "status_frz",
        S::Burn => "status_brn",
        _ => return None,
    };
    element(name)
}

// ── terrain selection ──

/// `MB_*` metatile behaviors the terrain choice looks at
/// (include/constants/metatile_behaviors.h).
pub mod behavior {
    pub const TALL_GRASS: u16 = 0x02;
    pub const CYCLING_ROAD_PULL_DOWN_GRASS: u16 = 0xD1;
    pub const INDOOR_ENCOUNTER: u16 = 0x0B;
    pub const MOUNTAIN_TOP: u16 = 0x0C;
    pub const POND_WATER: u16 = 0x10;
    pub const FAST_WATER: u16 = 0x11;
    pub const DEEP_WATER: u16 = 0x12;
    pub const WATERFALL: u16 = 0x13;
    pub const OCEAN_WATER: u16 = 0x15;
    pub const SHALLOW_WATER: u16 = 0x17;
    pub const UNUSED_WATER: u16 = 0x1A;
    pub const CYCLING_ROAD_WATER: u16 = 0x1B;
    pub const SAND: u16 = 0x21;
    pub const EASTWARD_CURRENT: u16 = 0x50;
    pub const WESTWARD_CURRENT: u16 = 0x51;
    pub const NORTHWARD_CURRENT: u16 = 0x52;
    pub const SOUTHWARD_CURRENT: u16 = 0x53;
}

/// `MetatileBehavior_IsTallGrass` (metatile_behavior.c:212).
fn is_tall_grass(b: u16) -> bool {
    b == behavior::TALL_GRASS || b == behavior::CYCLING_ROAD_PULL_DOWN_GRASS
}

/// FRLG left `MetatileBehavior_IsLongGrass` stubbed out to FALSE.
fn is_long_grass(_b: u16) -> bool {
    false
}

/// `MetatileBehavior_IsSandOrShallowFlowingWater` (metatile_behavior.c:189).
fn is_sand(b: u16) -> bool {
    b == behavior::SAND || b == behavior::SHALLOW_WATER
}

/// `MetatileBehavior_IsIndoorEncounter` (metatile_behavior.c:1085).
fn is_indoor_encounter(b: u16) -> bool {
    b == behavior::INDOOR_ENCOUNTER
}

/// `MetatileBehavior_IsMountain` (metatile_behavior.c:1095).
fn is_mountain(b: u16) -> bool {
    b == behavior::MOUNTAIN_TOP
}

/// `MetatileBehavior_IsDeepWaterTerrain` (metatile_behavior.c:1105).
fn is_deep_water(b: u16) -> bool {
    (behavior::FAST_WATER..=behavior::DEEP_WATER).contains(&b) || b == behavior::OCEAN_WATER
}

/// `MetatileBehavior_IsSurfable` (sBehaviorSurfable, metatile_behavior.c:5).
pub fn is_surfable(b: u16) -> bool {
    matches!(
        b,
        behavior::POND_WATER
            | behavior::FAST_WATER
            | behavior::DEEP_WATER
            | behavior::WATERFALL
            | behavior::OCEAN_WATER
            | behavior::UNUSED_WATER
            | behavior::CYCLING_ROAD_WATER
            | behavior::EASTWARD_CURRENT
            | behavior::WESTWARD_CURRENT
            | behavior::NORTHWARD_CURRENT
            | behavior::SOUTHWARD_CURRENT
    )
}

/// `MetatileBehavior_IsBridge` (`src/metatile_behavior.c:302-308`):
/// `MB_POND_WATER_BRIDGE`..=`MB_OCEAN_WATER_BRIDGE` (`0x70..=0x73`) and `0x7A..=0x7C`.
pub fn is_bridge(b: u16) -> bool {
    (0x70..=0x73).contains(&b) || (0x7A..=0x7C).contains(&b)
}

/// Everything `BattleSetup_GetTerrainId` + `GetBattleTerrainOverride` read
/// from the game state.
pub struct TerrainContext<'a> {
    /// `MAP_TYPE_*` of the map the battle started on.
    pub map_type: &'a str,
    /// `MAP_BATTLE_SCENE_*` of that map (defaults to NORMAL).
    pub battle_scene: &'a str,
    /// The `MB_*` behavior of the tile the player stands on.
    pub tile_behavior: u16,
    /// The opponent's `TRAINER_CLASS_*` (trainer battles only).
    pub trainer_class: Option<&'a str>,
}

/// `BattleSetup_GetTerrainId` (battle_setup.c:466): the terrain implied by
/// where the player is standing.
pub fn terrain_by_location(ctx: &TerrainContext) -> BattleTerrain {
    let b = ctx.tile_behavior;
    if is_tall_grass(b) {
        return BattleTerrain::Grass;
    }
    if is_long_grass(b) {
        return BattleTerrain::LongGrass;
    }
    if is_sand(b) {
        return BattleTerrain::Sand;
    }
    match ctx.map_type {
        "MAP_TYPE_TOWN" | "MAP_TYPE_CITY" | "MAP_TYPE_ROUTE" => {}
        "MAP_TYPE_UNDERGROUND" => {
            if is_indoor_encounter(b) {
                return BattleTerrain::Building;
            }
            if is_surfable(b) {
                return BattleTerrain::Pond;
            }
            return BattleTerrain::Cave;
        }
        "MAP_TYPE_INDOOR" | "MAP_TYPE_SECRET_BASE" => return BattleTerrain::Building,
        "MAP_TYPE_UNDERWATER" => return BattleTerrain::Underwater,
        "MAP_TYPE_OCEAN_ROUTE" => {
            if is_surfable(b) {
                return BattleTerrain::Water;
            }
            return BattleTerrain::Plain;
        }
        _ => {}
    }
    if is_deep_water(b) {
        return BattleTerrain::Water;
    }
    if is_surfable(b) {
        return BattleTerrain::Pond;
    }
    if is_mountain(b) {
        return BattleTerrain::Mountain;
    }
    // The two PLAYER_AVATAR_FLAG_SURFING bridge checks
    // (MetatileBehavior_GetBridgeType / IsBridge) are stubs returning FALSE
    // in FRLG, so they fall straight through.
    BattleTerrain::Plain
}

/// `sMapBattleSceneMapping` (battle_bg.c:605).
fn terrain_by_map_scene(scene: &str) -> BattleTerrain {
    match scene {
        "MAP_BATTLE_SCENE_GYM" => BattleTerrain::Gym,
        "MAP_BATTLE_SCENE_INDOOR_1" => BattleTerrain::Indoor1,
        "MAP_BATTLE_SCENE_INDOOR_2" => BattleTerrain::Indoor2,
        "MAP_BATTLE_SCENE_LORELEI" => BattleTerrain::Lorelei,
        "MAP_BATTLE_SCENE_BRUNO" => BattleTerrain::Bruno,
        "MAP_BATTLE_SCENE_AGATHA" => BattleTerrain::Agatha,
        "MAP_BATTLE_SCENE_LANCE" => BattleTerrain::Lance,
        "MAP_BATTLE_SCENE_LINK" => BattleTerrain::Link,
        _ => BattleTerrain::Plain,
    }
}

/// `GetBattleTerrainOverride` (battle_bg.c:26): the terrain the screen
/// actually loads — trainer class and map scene can override the location.
pub fn terrain_for(ctx: &TerrainContext) -> BattleTerrain {
    if let Some(class) = ctx.trainer_class {
        if class == "TRAINER_CLASS_LEADER" {
            return BattleTerrain::Leader;
        }
        if class == "TRAINER_CLASS_CHAMPION" {
            return BattleTerrain::Champion;
        }
    }
    match ctx.battle_scene {
        "" | "MAP_BATTLE_SCENE_NORMAL" => terrain_by_location(ctx),
        scene => terrain_by_map_scene(scene),
    }
}

#[cfg(test)]
mod tests {
    /// M429: the doubles healthboxes extract to the same 64x32 two-sprite
    /// layout as the opponent's single-battle box (128x32 RGBA), with the
    /// runtime text slots blanked to the panel fill.
    #[test]
    fn doubles_healthboxes_compose() {
        for (name, art) in [
            ("player", healthbox_doubles_player()),
            ("opponent", healthbox_doubles_opponent()),
        ] {
            assert_eq!(art.len(), HEALTHBOX_W * HEALTHBOX_DOUBLES_H * 4, "{name}");
            let opaque = art.chunks(4).filter(|p| p[3] != 0).count();
            assert!(opaque > 500, "{name} box is mostly drawn ({opaque})");
            // The nickname window is the `width` tiles at tile 1 and the
            // level's at tile 32; TextIntoHealthboxObject paints only the
            // bottom three rows of the former and the whole of the latter, so
            // the sheet's scratch art ("Lv") cannot show through.
            let fill = healthbox_color(2);
            // The composed 128x32 sheet is two 64x32 sprites side by side,
            // each laid out eight tiles a row (the sprite-space tile order the
            // extractor re-wraps the sheet into).
            let px = |tile: usize, y: usize, x: usize| {
                let ox = (tile % 8) * 8 + (tile / 32) * 64 + x;
                let oy = ((tile % 32) / 8) * 8 + y;
                let o = (oy * HEALTHBOX_W + ox) * 4;
                [art[o], art[o + 1], art[o + 2]]
            };
            // The player's box keeps tile 1: that is its frame's left edge,
            // and the *player's* runtime windows sit one tile on (nickname at
            // tile 2, level at 33 — battle_interface.c:1536/:779), so tile 1
            // is real art for the player and scratch only for the foe.
            let first_scratch = if name.contains("player") { 2 } else { 1 };
            for tile in first_scratch..8usize {
                for y in 5..8 {
                    for x in 0..8 {
                        assert_eq!(px(tile, y, x), fill, "{name}: tile {tile} row {y}");
                    }
                }
            }
            for tile in 32..35usize {
                for y in 5..8 {
                    for x in 0..8 {
                        assert_eq!(px(tile, y, x), fill, "{name}: level tile {tile}");
                    }
                }
                // The level window's second half is written whole.
                for y in 0..8 {
                    for x in 0..8 {
                        assert_eq!(px(tile + 8, y, x), fill, "{name}: tile {}", tile + 8);
                    }
                }
            }
        }
    }

    /// M425: the move-animation effect backgrounds compose to 240x112 RGBA
    /// (the rows the message box does not cover) and every table id resolves.
    #[test]
    fn move_anim_backgrounds_compose() {
        let dark = move_anim_bg(1).expect("BG_DARK");
        assert_eq!((dark.width, dark.height), (240, 112));
        assert_eq!(dark.pixels.len(), 240 * 112 * 4);
        let opaque = dark.pixels.chunks(4).filter(|p| p[3] != 0).count();
        assert!(opaque > 5000, "the dark background is mostly opaque ({opaque})");
        let psychic = move_anim_bg(3).expect("BG_PSYCHIC");
        assert_ne!(psychic.pixels, dark.pixels, "different art per id");
        assert!(move_anim_bg(200).is_none(), "out-of-range ids resolve to nothing");
    }

    use super::*;

    fn ctx<'a>(map_type: &'a str, behavior: u16, scene: &'a str) -> TerrainContext<'a> {
        TerrainContext { map_type, battle_scene: scene, tile_behavior: behavior, trainer_class: None }
    }

    #[test]
    fn every_terrain_has_a_screen() {
        for t in BattleTerrain::ALL {
            let img = t.image().unwrap_or_else(|| panic!("{t:?} has no background"));
            // The asset is the 240x160 view plus a margin on either side (M881)
            // and above and below it (M1034): what the screen shows at scroll 0
            // is `view_pixel`.
            assert_eq!(img.margin(), 16, "{t:?}");
            assert_eq!(img.vmargin(), 4, "{t:?}");
            assert_eq!(
                (img.width, img.height),
                (240 + 2 * img.margin(), 160 + 2 * img.vmargin()),
                "{t:?}"
            );
            assert_eq!(img.pixels.len(), img.width * img.height * 4, "{t:?}");
        }
    }

    #[test]
    fn terrains_differ_from_each_other() {
        // 19 distinct screens: only gym and leader match, because their
        // palettes differ solely in the entry-animation bank (the terrain
        // tilemap never samples it).
        let mut screens: Vec<&[u8]> = BattleTerrain::ALL
            .iter()
            .map(|t| t.image().unwrap().pixels)
            .collect();
        screens.sort();
        screens.dedup();
        assert_eq!(screens.len(), 19, "expected 19 distinct battle screens");
        let gym = BattleTerrain::Gym.image().unwrap().pixels;
        let leader = BattleTerrain::Leader.image().unwrap().pixels;
        assert_eq!(gym, leader, "gym/leader differ only in the entry anim palette");
        for (a, b) in [
            (BattleTerrain::Grass, BattleTerrain::Plain),
            (BattleTerrain::Gym, BattleTerrain::Plain),
            (BattleTerrain::Indoor1, BattleTerrain::Indoor2),
            (BattleTerrain::Lorelei, BattleTerrain::Bruno),
            (BattleTerrain::Agatha, BattleTerrain::Lance),
            (BattleTerrain::Water, BattleTerrain::Pond),
        ] {
            assert_ne!(a.image().unwrap().pixels, b.image().unwrap().pixels, "{a:?} vs {b:?}");
        }
    }

    #[test]
    fn terrain_follows_the_tile_underfoot() {
        let route = "MAP_TYPE_ROUTE";
        assert_eq!(terrain_for(&ctx(route, behavior::TALL_GRASS, "MAP_BATTLE_SCENE_NORMAL")), BattleTerrain::Grass);
        assert_eq!(terrain_for(&ctx(route, behavior::SAND, "MAP_BATTLE_SCENE_NORMAL")), BattleTerrain::Sand);
        assert_eq!(terrain_for(&ctx(route, behavior::POND_WATER, "MAP_BATTLE_SCENE_NORMAL")), BattleTerrain::Pond);
        assert_eq!(terrain_for(&ctx(route, behavior::OCEAN_WATER, "MAP_BATTLE_SCENE_NORMAL")), BattleTerrain::Water);
        assert_eq!(terrain_for(&ctx(route, behavior::MOUNTAIN_TOP, "MAP_BATTLE_SCENE_NORMAL")), BattleTerrain::Mountain);
        assert_eq!(terrain_for(&ctx(route, behavior::SHALLOW_WATER, "MAP_BATTLE_SCENE_NORMAL")), BattleTerrain::Sand);
        assert_eq!(terrain_for(&ctx(route, 0x00, "MAP_BATTLE_SCENE_NORMAL")), BattleTerrain::Plain);
    }

    #[test]
    fn terrain_follows_the_map_type() {
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_UNDERGROUND", 0x00, "MAP_BATTLE_SCENE_NORMAL")),
            BattleTerrain::Cave
        );
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_UNDERGROUND", behavior::INDOOR_ENCOUNTER, "MAP_BATTLE_SCENE_NORMAL")),
            BattleTerrain::Building
        );
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_UNDERGROUND", behavior::POND_WATER, "MAP_BATTLE_SCENE_NORMAL")),
            BattleTerrain::Pond
        );
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_INDOOR", 0x00, "MAP_BATTLE_SCENE_NORMAL")),
            BattleTerrain::Building
        );
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_UNDERWATER", behavior::DEEP_WATER, "MAP_BATTLE_SCENE_NORMAL")),
            BattleTerrain::Underwater
        );
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_OCEAN_ROUTE", 0x00, "MAP_BATTLE_SCENE_NORMAL")),
            BattleTerrain::Plain
        );
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_OCEAN_ROUTE", behavior::OCEAN_WATER, "MAP_BATTLE_SCENE_NORMAL")),
            BattleTerrain::Water
        );
    }

    #[test]
    fn map_scene_and_class_override() {
        // A gym's normal-tile trainer battle shows the gym palette.
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_INDOOR", 0x00, "MAP_BATTLE_SCENE_GYM")),
            BattleTerrain::Gym
        );
        // Pokemon Tower / Tanoby (INDOOR_1) and the mansion (INDOOR_2).
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_INDOOR", 0x00, "MAP_BATTLE_SCENE_INDOOR_1")),
            BattleTerrain::Indoor1
        );
        assert_eq!(
            terrain_for(&ctx("MAP_TYPE_INDOOR", 0x00, "MAP_BATTLE_SCENE_INDOOR_2")),
            BattleTerrain::Indoor2
        );
        // The league rooms.
        for (scene, want) in [
            ("MAP_BATTLE_SCENE_LORELEI", BattleTerrain::Lorelei),
            ("MAP_BATTLE_SCENE_BRUNO", BattleTerrain::Bruno),
            ("MAP_BATTLE_SCENE_AGATHA", BattleTerrain::Agatha),
            ("MAP_BATTLE_SCENE_LANCE", BattleTerrain::Lance),
        ] {
            assert_eq!(terrain_for(&ctx("MAP_TYPE_INDOOR", 0x00, scene)), want);
        }
        // A LEADER outranks the map scene, CHAMPION follows (battle_bg.c:32).
        let mut c = ctx("MAP_TYPE_INDOOR", 0x00, "MAP_BATTLE_SCENE_GYM");
        c.trainer_class = Some("TRAINER_CLASS_LEADER");
        assert_eq!(terrain_for(&c), BattleTerrain::Leader);
        let mut c = ctx("MAP_TYPE_INDOOR", 0x00, "MAP_BATTLE_SCENE_NORMAL");
        c.trainer_class = Some("TRAINER_CLASS_CHAMPION");
        assert_eq!(terrain_for(&c), BattleTerrain::Champion);
        // A plain trainer class leaves the location rule alone.
        let mut c = ctx("MAP_TYPE_ROUTE", behavior::TALL_GRASS, "MAP_BATTLE_SCENE_NORMAL");
        c.trainer_class = Some("TRAINER_CLASS_YOUNGSTER");
        assert_eq!(terrain_for(&c), BattleTerrain::Grass);
    }

    /// M380: the message-box frame is BG0's textbox graphic — transparent
    /// outside the box, the textbox palette's teal (index 15) inside it.
    #[test]
    fn textbox_frame_is_the_rom_message_box() {
        let frame = textbox_frame();
        assert_eq!(frame.len(), 240 * 160 * 4);
        let px = |x: usize, y: usize| {
            let i = (y * 240 + x) * 4;
            [frame[i], frame[i + 1], frame[i + 2], frame[i + 3]]
        };
        assert_eq!(px(120, 10)[3], 0, "the sky above the box is transparent");
        let fill = textbox_color(15);
        assert_eq!(&px(120, 140)[..3], &fill[..], "box interior is palette 15");
        // The gold border sits on the frame's top edge.
        let gold = textbox_color(14);
        let edge = (0..240)
            .map(|x| px(x, 116))
            .find(|p| p[3] != 0 && p[..3] == gold[..])
            .expect("gold border row");
        assert_eq!(edge[3], 255);
    }

    /// M380: the healthbox element strips — bars carry nine fill levels, the
    /// status badges one art per condition.
    #[test]
    fn healthbox_elements_are_the_rom_strips() {
        let bar = element("hp_bar_green").expect("green bar");
        assert_eq!(bar.tiles(), 9, "nine fill levels");
        // Tile k is the bar with k pixels filled: count the columns carrying
        // the fill colour (taken from the fully filled tile's left edge).
        let full = bar.tile(8);
        let mid = (3 * 8) * 4; // middle row, left edge
        let fill_color = [full[mid], full[mid + 1], full[mid + 2]];
        let filled = |k: usize| {
            let t = bar.tile(k);
            (0..8)
                .filter(|x| {
                    let i = (3 * 8 + x) * 4;
                    t[i + 3] != 0 && t[i..i + 3] == fill_color
                })
                .count()
        };
        assert_eq!(filled(0), 0, "level 0 is empty");
        assert_eq!(filled(8), 8, "level 8 is full");
        assert!(filled(4) > 0 && filled(4) < 8, "level 4 is half filled");
        for name in ["hp_bar_yellow", "hp_bar_red", "exp_bar"] {
            assert_eq!(element(name).expect(name).tiles(), 9, "{name}");
        }
        for (name, status) in [
            ("status_psn", crate::battle::StatusCondition::Poison),
            ("status_par", crate::battle::StatusCondition::Paralysis),
            ("status_slp", crate::battle::StatusCondition::Sleep(3)),
            ("status_frz", crate::battle::StatusCondition::Freeze),
            ("status_brn", crate::battle::StatusCondition::Burn),
        ] {
            let badge = status_badge(&status).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(badge.name, name);
            assert_eq!(badge.tiles(), 3, "{name} is 24x8");
            let opaque = badge.pixels.chunks_exact(4).filter(|p| p[3] != 0).count();
            assert!(opaque > 40, "{name} has art ({opaque} px)");
        }
        assert!(status_badge(&crate::battle::StatusCondition::None).is_none());
        assert!(status_badge(&crate::battle::StatusCondition::Confusion(2)).is_none());
    }

    /// M381: the battler sprite placement comes from the ROM's tables —
    /// the battler coordinate (sBattlerCoords), each species' MonCoords
    /// y-offset and its enemy elevation.
    #[test]
    fn mon_placement_follows_the_rom_tables() {
        // Bulbasaur: 40x40 front, y_offset 16, no elevation -> centre (176, 56).
        let (c, elev) = mon_coords("BULBASAUR");
        assert_eq!((c.front_w, c.front_h, c.front_y, elev), (40, 40, 16, 0));
        assert_eq!(enemy_pic_center_y("BULBASAUR"), 56);
        assert_eq!(enemy_pic_origin("BULBASAUR"), (144, 24));
        // Geodude floats (elevation 16), so its centre rises accordingly.
        let (_, elev) = mon_coords("GEODUDE");
        assert_eq!(elev, 16);
        assert_eq!(enemy_pic_center_y("GEODUDE"), 40 + 18 - 16);
        // Pidgeot: 64x64, y_offset 1, elevation 4.
        assert_eq!(enemy_pic_center_y("PIDGEOT"), 37);
        // The player's back picture uses gMonBackPicCoords (no elevation).
        let (bc, _) = mon_coords("CHARMANDER");
        assert_eq!((bc.back_w, bc.back_h, bc.back_y), (48, 48, 10));
        assert_eq!(player_pic_origin("CHARMANDER"), (40, 80 + 10 - 32 + 1));
        // Unknown species fall back to a plain 64x64 picture on the line.
        assert_eq!(enemy_pic_center_y("NOT_A_SPECIES"), 40);
    }

    /// M381: shiny sprites come from the per-species normal->shiny colour map
    /// (graphics/pokemon/<species>/{normal,shiny}.pal).
    #[test]
    fn shiny_unown_palette_covers_all_front_and_back_forms() {
        let icons = crate::icons::IconDb::shared();
        assert_eq!(shiny_species_dir("UNOWN"), Some("unown"));
        for letter in 0..28u32 {
            let personality = (letter & 3) | ((letter & 12) << 6) | ((letter & 48) << 12);
            assert_eq!(crate::unown::unown_letter(personality), letter as u8);
            for art in [icons.front_for("UNOWN", personality), icons.back_for("UNOWN", personality).map(std::borrow::Cow::Borrowed)] {
                let normal = art.expect("all Unown forms have battle art");
                let shiny = tint_shiny("UNOWN", &normal).expect("shared shiny palette");
                assert!(normal.chunks_exact(4).zip(shiny.chunks_exact(4)).any(|(n, s)| n != s),
                    "letter {letter} recolours");
                assert!(normal.chunks_exact(4).zip(shiny.chunks_exact(4)).all(|(n, s)| n[3] == s[3]));
            }
        }
    }

    #[test]
    fn shiny_recolour_uses_the_species_palette() {
        let base = crate::battle_bg::battle_terrain_image("grass").unwrap().pixels;
        // Charmander's shiny family shifts its reds to a paler tone; the map
        // must recolour at least one of the colours present in the sprite.
        assert_eq!(shiny_species_dir("CHARMANDER"), Some("charmander"));
        assert_eq!(shiny_species_dir("charmander"), Some("charmander"));
        assert!(shiny_species_dir("NOT_A_SPECIES").is_none());
        // A synthetic pixel in the normal palette gets the shiny colour.
        let idx = STATIC_SHINY_MAP
            .binary_search_by_key(&"charmander", |&(k, _)| k)
            .unwrap();
        let (from, to) = STATIC_SHINY_MAP[idx].1[0];
        let mut px = vec![from[0], from[1], from[2], 255];
        let tinted = tint_shiny("CHARMANDER", &px).expect("charmander shiny map");
        assert_eq!(&tinted[..3], &to[..]);
        assert_eq!(tinted[3], 255, "alpha preserved");
        // Transparent pixels stay transparent, unknown colours stay put.
        px = vec![0, 0, 0, 0];
        assert_eq!(tint_shiny("CHARMANDER", &px).unwrap(), px);
        let odd = vec![1, 2, 3, 255];
        assert_eq!(tint_shiny("CHARMANDER", &odd).unwrap(), odd);
        let _ = base;
    }

    #[test]
    fn healthbox_palette_and_shadow() {
        assert_eq!(healthbox_color(HEALTHBOX_FILL), [255, 255, 222]);
        assert_eq!(healthbox_color(HEALTHBOX_BORDER), [82, 106, 98]);
        assert_eq!(healthbox_color(HEALTHBOX_INK), [65, 65, 65]);
        assert_eq!(healthbox_color(HEALTHBOX_INK_SHADOW), [222, 213, 180]);
        assert_eq!(textbox_color(TEXTBOX_INK), [255, 255, 255]);
        assert_eq!(textbox_color(TEXTBOX_INK_SHADOW), [106, 90, 115]);
        let shadow = enemy_mon_shadow();
        assert_eq!(shadow.len(), 32 * 8 * 4);
        let opaque = shadow.chunks_exact(4).filter(|p| p[3] != 0).count();
        assert!(opaque > 100, "shadow has art ({opaque} px)");
    }

    #[test]
    fn trainer_portraits_are_64x64_and_opaque_somewhere() {
        let mut checked = 0;
        for p in crate::battle_gen::TRAINER_PIC_IMAGES {
            assert_eq!((p.width, p.height), (64, 64), "{}", p.name);
            assert_eq!(p.pixels.len(), 64 * 64 * 4, "{}", p.name);
            let opaque = p.pixels.chunks_exact(4).filter(|px| px[3] != 0).count();
            assert!(opaque > 200, "{} is (nearly) empty: {opaque} px", p.name);
            checked += 1;
        }
        assert!(checked > 100, "expected the full portrait table, got {checked}");
    }
}

// ── move-animation effect backgrounds (gBattleAnimBackgroundTable) ──

include!(concat!(env!("OUT_DIR"), "/static_move_anim_bgs.rs"));

#[cfg_attr(target_os = "none", instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[inline(never)]
fn decode_shared_bg4_tilemap(map_off: usize, cols: usize, x: usize, y: usize) -> (u8, u8) {
    let entry_off = map_off + (((y >> 3) * cols + (x >> 3)) << 1);
    let entry = u16::from_le_bytes([MOVE_ANIM_BG_MAPS[entry_off], MOVE_ANIM_BG_MAPS[entry_off + 1]]);
    let tid = (entry & 0x0FFF) as usize;
    let px = (x & 7) ^ if (entry & 0x1000) != 0 { 7 } else { 0 };
    let py = (y & 7) ^ if (entry & 0x2000) != 0 { 7 } else { 0 };
    let packed = MOVE_ANIM_BG_TILES[(tid << 5) + (py << 2) + (px >> 1)];
    let idx = (packed >> ((px & 1) << 2)) & 0x0F;
    let bank = (entry >> 14) as u8;
    (idx, bank)
}

/// One effect background: 240x112 RGBA — BG3 shown through the field's own
/// scroll, i.e. the rows the message box does not cover (the sources are
/// `graphics/battle_anims/backgrounds/*`, composed by
/// `extract_move_anim_bgs`).
pub struct MoveAnimBg {
    pub pixels: &'static [u8],
    pub width: usize,
    pub height: usize,
    /// Native tilemap bank, verified when composing the indexed source.
    pub palette_bank: u8,
    /// Optional raw-index override slice (used by synthetic tests); empty when tilemap-backed.
    pub indices: &'static [u8],
    idx_map_off: u32,
    scr_map_off: u32,
    has_native_screen: bool,
    pub palette: [u16; 16],
}

impl MoveAnimBg {
    #[inline]
    pub fn has_screen(&self) -> bool {
        self.has_native_screen
    }

    #[inline]
    pub fn screen_len(&self) -> usize {
        if self.has_native_screen { 65536 } else { 0 }
    }

    #[inline]
    pub fn screen_pixel(&self, sx: usize, sy: usize) -> u8 {
        let (idx, bank) = decode_shared_bg4_tilemap(self.scr_map_off as usize, 32, sx & 255, sy & 255);
        (bank << 4) | idx
    }

    #[inline]
    pub fn index_at(&self, x: usize, y: usize) -> u8 {
        if !self.indices.is_empty() {
            return self.indices[y * self.width + x];
        }
        decode_shared_bg4_tilemap(self.idx_map_off as usize, 30, x, y).0
    }
}

/// Fast zero-decode existence check for `gBattleAnimBackgroundTable[id]`.
#[inline]
pub fn has_move_anim_bg(id: u8) -> bool {
    STATIC_MOVE_ANIM_BGS.iter().any(|e| e.id == id)
}

/// Fast zero-decode palette lookup for `gBattleAnimBackgroundTable[id]`.
#[inline]
pub fn move_anim_bg_palette(id: u8) -> Option<[u16; 16]> {
    STATIC_MOVE_ANIM_BGS.iter().find(|e| e.id == id).map(|e| e.palette)
}

/// The background `gBattleAnimBackgroundTable[id]` (LoadMoveBg, src/battle_anim.c:1102).
pub fn move_anim_bg(id: u8) -> Option<MoveAnimBg> {
    let e = STATIC_MOVE_ANIM_BGS.iter().find(|e| e.id == id)?;
    let native_px = crate::packed_rgba::MOVE_ANIM_BG_PACKED
        .iter()
        .find(|(bg_id, _)| *bg_id == id)?
        .1
        .as_static_slice();
    Some(MoveAnimBg {
        pixels: crate::studio_screen_art::layer(&format!("move_bg_{id}")).unwrap_or(native_px),
        width: 240,
        height: 112,
        palette_bank: e.palette_bank,
        indices: &[],
        idx_map_off: e.idx_map_off,
        scr_map_off: e.scr_map_off,
        has_native_screen: e.has_screen,
        palette: e.palette,
    })
}

/// Native 4bpp BG tiles, 32×32 screen entries and RGB555 palette, in load order.
const METAL_SHINE: &[u8; 4128] = include_bytes!("../../../assets/metal_shine.bin");
const CURE_BUBBLES: &[u8; 2592] = include_bytes!("../../../assets/cure_bubbles.bin");
pub const BATTLE_TEXTBOX_TILES: &[u8; 0x2000] = include_bytes!("../../../assets/battle_move_end_native/textbox.4bpp");
const ATTRACT_BG: &[u8] = include_bytes!("../../../assets/attract_bg.bin");
pub const SCARY_FACE_TILES: &[u8] = include_bytes!("../../../assets/battle_anim_native/scary_face.4bpp");
pub const SCARY_FACE_MAP: &[u8] = include_bytes!("../../../assets/battle_anim_native/scary_face.bin");
pub const SCARY_FACE_PAL: &[u8] = include_bytes!("../../../assets/battle_anim_native/scary_face.gbapal");

pub fn scary_face_color(x: i32, y: i32) -> Option<u16> {
    bg4_color(SCARY_FACE_PAL, bg4_index(SCARY_FACE_TILES, SCARY_FACE_MAP,
        (x & 255) as usize, (y & 255) as usize))
}

pub fn metal_shine_color(x: i32, y: i32) -> Option<u16> {
    picture_window_color(METAL_SHINE, x, y)
}

pub fn cure_bubbles_color(x: i32, y: i32) -> Option<u16> {
    picture_window_color(CURE_BUBBLES, x, y)
}

/// During ResetBattleAnimBg the character base switches back to block
/// zero one upload before the old BG1 map is cleared. That block holds
/// the battle textbox tiles. The screen entries and palette are unchanged.
pub fn cure_bubbles_reset_color(x: i32, y: i32) -> Option<u16> {
    let (screen, palette) = CURE_BUBBLES[512..].split_at(2048);
    bg4_color(palette, bg4_index(BATTLE_TEXTBOX_TILES, screen, (x & 255) as usize, (y & 255) as usize))
}

pub fn morning_sun_color(x: i32, y: i32) -> Option<u16> {
    const BEAM: &[u8; 2720] = include_bytes!("../../../assets/morning_sun.bin");
    picture_window_color(BEAM, x, y)
}

pub fn sandstorm_color(x: i32, y: i32) -> Option<u16> {
    const SANDSTORM: &[u8; 4128] = include_bytes!("../../../assets/sandstorm.bin");
    picture_window_color(SANDSTORM, x, y)
}

pub fn attract_bg_color(x: i32, y: i32) -> Option<u16> {
    picture_window_color(ATTRACT_BG, x, y)
}

/// Regular 4bpp BGs store each 256×256 screen block contiguously.
fn bg4_index(tiles: &[u8], screen: &[u8], x: usize, y: usize) -> u8 {
    let entry = (x / 256) * 2048 + 2 * ((y / 8) * 32 + (x & 255) / 8);
    let tile = u16::from_le_bytes([screen[entry], screen[entry + 1]]);
    let px = (x & 7) ^ if tile & 0x400 != 0 { 7 } else { 0 };
    let py = (y & 7) ^ if tile & 0x800 != 0 { 7 } else { 0 };
    let packed = tiles[usize::from(tile & 0x3ff) * 32 + py * 4 + px / 2];
    (packed >> (4 * (px & 1))) & 15
}

fn bg4_color(palette: &[u8], index: u8) -> Option<u16> {
    let offset = 2 * usize::from(index);
    (index != 0).then(|| u16::from_le_bytes([palette[offset], palette[offset + 1]]))
}

fn picture_window_color(data: &[u8], x: i32, y: i32) -> Option<u16> {
    let (tiles, rest) = data.split_at(data.len() - 2048 - 32);
    let (screen, palette) = rest.split_at(2048);
    bg4_color(palette, bg4_index(tiles, screen, (x & 255) as usize, (y & 255) as usize))
}

/// BG1 for AnimTask_CreateSurfWave. The two sides load separate 512×256 maps.
/// The task rotates only palette entries 1 through 7, every four callbacks.
pub fn surf_wave_color(opponent: bool, muddy: bool, rotations: u8, x: i32, y: i32) -> Option<u16> {
    const GFX: &[u8; 16448] = include_bytes!("../../../assets/surf_wave.bin");
    let (tiles, rest) = GFX.split_at(8192);
    let (screens, palettes) = rest.split_at(8192);
    let screen = &screens[usize::from(opponent) * 4096..];
    let mut index = bg4_index(tiles, screen, (x & 511) as usize, (y & 255) as usize);
    if (1..=7).contains(&index) { index = 1 + (index - 1 + 7 - rotations % 7) % 7; }
    bg4_color(&palettes[usize::from(muddy) * 32..], index)
}

const STAT_MASK_PALETTES: [[u16; 16]; 8] = [
    [0, 32767, 26619, 21495, 16371, 12142, 7945, 3748, 576, 0, 0, 0, 0, 0, 0, 0],
    [0, 32767, 24575, 16383, 8191, 5887, 4639, 2335, 1087, 0, 0, 0, 0, 0, 0, 0],
    [0, 32767, 31613, 31483, 31353, 31224, 31224, 26996, 22768, 18541, 0, 0, 0, 0, 0, 0],
    [0, 32767, 32759, 32751, 32743, 30503, 29287, 27047, 25832, 0, 0, 0, 0, 0, 0, 0],
    [0, 32767, 29596, 26425, 24278, 21140, 18993, 15822, 13708, 0, 0, 0, 0, 0, 0, 0],
    [0, 32767, 29657, 27603, 25549, 23495, 19268, 16066, 12864, 0, 0, 0, 0, 0, 0, 0],
    [0, 1087, 2335, 4639, 5887, 8191, 16383, 24575, 32767, 0, 0, 0, 0, 0, 0, 0],
    [0, 576, 3748, 7945, 12142, 16371, 21495, 26619, 32767, 0, 0, 0, 0, 0, 0, 0],
];
pub fn stat_change_mask_index(down:bool,x:usize,y:usize)->u8 {
    decode_shared_bg4_tilemap(STAT_MASK_MAP_OFF + usize::from(down) * 2048, 32, x & 255, y & 255).0
}
pub fn stat_change_mask_palette(stat:u8)->[u16;16] {
    STAT_MASK_PALETTES[match stat {0=>1,1=>0,2=>2,3=>3,4=>5,5=>6,6=>7,_=>4}]
}
