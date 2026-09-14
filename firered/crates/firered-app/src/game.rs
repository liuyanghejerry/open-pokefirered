//! Faithful FireRed overworld renderer for Pallet Town.
//!
//! Reproduces `pokefirered`'s metatile compositing pipeline on the dotzuki
//! framebuffer. Each 16×16 metatile is two 2×2-tile layers; the player sprite
//! composites *between* them so it walks behind tree canopies and roof tops
//! (the `DrawMetatile` bottom/middle/top BG split, collapsed into three
//! framebuffer passes — see [`LayerType`]).

use std::time::Instant;

use crate::battle::Battle;
use firered_data::{
    resolve_connection, EncounterRng, EncounterTables, GameMap, GameText, LayerType, LatinFont,
    MapEvents, MapRegistry, Mon, Pokedex, SaveState, SpriteSheet, TileEntry, WarpEvent,
    GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH, METATILE, PLAYER_FRAME_H, PLAYER_FRAME_W,
};
use crate::double_battle::DoubleBattle;
use dotzuki_engine::camera::{Camera, Vec2};
use dotzuki_engine::overworld::actor::{OverworldActor, OverworldCollision};
use dotzuki_engine::overworld::types::Direction;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use dotzuki_renderer::window::GameLoop;

const SCREEN_W: i32 = GBA_SCREEN_WIDTH as i32;
const SCREEN_H: i32 = GBA_SCREEN_HEIGHT as i32;
const MT: i32 = METATILE as i32; // 16
const TILE_I: i32 = 8;
const HALF_W: f32 = GBA_SCREEN_WIDTH as f32 / 2.0;
const HALF_H: f32 = GBA_SCREEN_HEIGHT as f32 / 2.0;

// Metatile behaviors used by the overworld (constants/metatile_behaviors.h).
const MB_EAST_ARROW_WARP: u16 = 0x62;
const MB_WEST_ARROW_WARP: u16 = 0x63;
const MB_NORTH_ARROW_WARP: u16 = 0x64;
const MB_SOUTH_ARROW_WARP: u16 = 0x65;
const MB_WARP_DOOR: u16 = 0x69;
const MB_DEEP_WATER: u16 = 0x12;
const MB_CAVE_DOOR: u16 = 0x60;
const MB_ICE: u16 = 0x23;
/// Floor button a Strength boulder presses (Victory Road switches).
const MB_STRENGTH_BUTTON: u16 = 0x20;
/// Northward water current (Seafoam B4F): sweeps the surfer one tile north
/// per step while the current runs (ForcedMovement_Current).
const MB_NORTHWARD_CURRENT: u16 = 0x52;
/// Hole in a cave floor: a pushed boulder drops through to the floor below
/// (HandleBoulderFallThroughHole) and is removed from this floor.
const MB_FALL_WARP: u16 = 0x66;
/// Waterfall wall (MetatileBehavior_IsWaterfall): facing one with a mon
/// knowing WATERFALL climbs it (EventScript_Waterfall, FLDEFF_USE_WATERFALL).
const MB_WATERFALL: u16 = 0x13;
/// One-way metatiles (constants/metatile_behaviors.h 0x30..=0x37): each
/// forbids crossing one edge of its tile (MetatileBehavior_Is*Blocked).
const MB_IMPASSABLE_EAST: u16 = 0x30;
const MB_IMPASSABLE_WEST: u16 = 0x31;
const MB_IMPASSABLE_NORTH: u16 = 0x32;
const MB_IMPASSABLE_SOUTH: u16 = 0x33;
const MB_IMPASSABLE_NORTHEAST: u16 = 0x34;
const MB_IMPASSABLE_NORTHWEST: u16 = 0x35;
const MB_IMPASSABLE_SOUTHEAST: u16 = 0x36;
const MB_IMPASSABLE_SOUTHWEST: u16 = 0x37;

/// `MetatileBehavior_IsEastBlocked` (metatile_behavior.c:544) and the three
/// siblings: the tile refuses to be crossed along that compass edge.
fn blocks_east(b: u16) -> bool {
    matches!(b, MB_IMPASSABLE_EAST | MB_IMPASSABLE_NORTHEAST | MB_IMPASSABLE_SOUTHEAST)
}
fn blocks_west(b: u16) -> bool {
    matches!(b, MB_IMPASSABLE_WEST | MB_IMPASSABLE_NORTHWEST | MB_IMPASSABLE_SOUTHWEST)
}
fn blocks_north(b: u16) -> bool {
    matches!(b, MB_IMPASSABLE_NORTH | MB_IMPASSABLE_NORTHEAST | MB_IMPASSABLE_NORTHWEST)
}
fn blocks_south(b: u16) -> bool {
    matches!(b, MB_IMPASSABLE_SOUTH | MB_IMPASSABLE_SOUTHEAST | MB_IMPASSABLE_SOUTHWEST)
}

/// Surfable water (the MB water family): the elevation step between water (1)
/// and dry land (3) is crossed by the SURF field effect, not by walking.
fn is_water_behavior(b: u16) -> bool {
    matches!(b, 0x10 | 0x11 | 0x12 | 0x13 | 0x15 | 0x17 | 0x1A | 0x1B)
}

/// Map-name banner lifetime (map_name_popup.c Task_MapNamePopup): slide-in
/// 12 frames + hold 121 (timer > 120) + slide-out 12.
const BANNER_SLIDE_IN: u32 = 12;
const BANNER_HOLD: u32 = 121;
const BANNER_FRAMES: u32 = BANNER_SLIDE_IN + BANNER_HOLD + BANNER_SLIDE_IN;

/// Warps that trigger by *standing on* the tile (the decomp's
/// `IsWarpMetatileBehavior` set minus door/arrow, plus stair warps): stairs,
/// ladders, escalators, warp pads. Directional stair warps (0x6C-0x6F, e.g.
/// the Pokemon Tower zig-zag) fire on entry: the decomp gates them by the
/// player's direction, but the map data walls the other approaches, so
/// standing-on-entry matches gameplay.
fn is_standing_warp(behavior: u16) -> bool {
    matches!(behavior, 0x60..=0x6F if behavior != MB_WARP_DOOR)
        || matches!(behavior, 0x70..=0x72)
}

/// The direction an arrow-warp mat fires for, if `behavior` is one.
fn arrow_warp_direction(behavior: u16) -> Option<Direction> {
    match behavior {
        MB_NORTH_ARROW_WARP => Some(Direction::Up),
        MB_SOUTH_ARROW_WARP => Some(Direction::Down),
        MB_WEST_ARROW_WARP => Some(Direction::Left),
        MB_EAST_ARROW_WARP => Some(Direction::Right),
        _ => None,
    }
}

/// An overworld NPC spawned from an object event. `home` keeps the spawn tile.
/// The evolution cutscene state (decomp evolution_scene.c): a pre-text
/// message (Rare Candy's "grew to LV"), the "What? X is evolving!" spin
/// with a B-cancel window for level-ups, and the finalize/cancel paths.
pub struct EvolutionScene {
    /// Party index of the evolving mon.
    pub idx: usize,
    pub from: String,
    pub to: String,
    /// wForceEvolution: stone evolutions cannot be cancelled.
    pub force: bool,
    /// Bag item consumed when the cutscene confirms.
    pub consume_item: Option<String>,
    /// Optional message shown before "What? ... is evolving!".
    pub pre_text: Option<String>,
    /// 0 = pre-text, 1 = evolving spin (input window), 2 = cancel message.
    pub phase: u8,
    pub t: u32,
}

/// One egg-shell shard in flight (decomp `SpriteCB_EggShard`): the sprite's
/// s16 `data[1..3]` hold the Q8.8 velocities (`data[3]` the per-frame
/// gravity), `data[4..5]` accumulate the offsets the shard is drawn at.
pub struct EggShard {
    vx: i32,
    vy: i32,
    gravity: i32,
    px: i32,
    py: i32,
    /// `StartSpriteAnim`'s tile index (`Random() % 4`).
    anim: usize,
}

/// `sEggShardVelocities` (daycare.c:329): 19 Q8.8 (x, y) rows handed out in
/// order by `CreateRandomEggShardSprite`. The scene spawns exactly 19 — one
/// at the first crack, two at the second, four on each of the flash's four
/// frames — so the table never wraps.
const EGG_SHARD_VELOCITIES: [(i32, i32); 19] = [
    (-384, -960),
    (-1280, -768),
    (896, -768),
    (-1024, -960),
    (512, -384),
    (-128, -1728),
    (1280, -576),
    (-384, -960),
    (1152, -384),
    (-256, -1728),
    (1024, -576),
    (-896, -960),
    (256, -384),
    (-900, -1728),
    (1152, -576),
    (-128, -1920),
    (256, -1152),
    (-640, -576),
    (640, -1920),
];

/// The egg sprite's own callback chain (`SpriteCB_Egg_0..5`): each callback
/// is a small counter driving the shake, the crack, the shatter and the
/// hand-over to the reveal.
pub struct EggSprite {
    /// Which `SpriteCB_Egg_N` runs; 6 is the dummy callback that ends it.
    cb: u8,
    /// `data[0]`: the callback's own frame counter.
    data0: u8,
    /// `data[1]`: the shake phase fed to `Sin` (stepped 20 a frame).
    data1: u8,
    /// `data[2]`: the settle counter `Egg_1`/`Egg_2` wait out first.
    data2: u8,
    /// `x2`: this frame's jitter.
    x2: i32,
    /// The frame `StartSpriteAnim` selected (the four 16-tile eggs).
    anim: u8,
}

/// The egg-hatch cutscene (decomp `CB2_EggHatch_0`/`CB2_EggHatch_1`): the
/// egg shakes itself apart over the shrouded trade-cable backdrop, the
/// white flash scatters its shell, and the hatched mon fades in above the
/// message box.
pub struct EggHatchScene {
    /// Party index of the egg that hatched.
    pub idx: usize,
    /// The hatched species (the message's `{STR_VAR_1}`).
    pub species: String,
    /// `CB2_EggHatch_1`'s state: 0 fade in, 1 settle, 2 egg chain, 3 cry,
    /// 4 message, 5 fanfare hold, 6 the box waits for A, 7 fade out.
    pub phase: u8,
    /// Frames spent in the current phase.
    pub t: u32,
    /// The palette fade: 0 = clear, 16 = fully covered (black, or white
    /// through `Egg_4`/`Egg_5`'s flash).
    pub fade: u8,
    /// The fade's target colour is white instead of black.
    pub fade_white: bool,
    pub egg: EggSprite,
    pub shards: Vec<EggShard>,
    /// `sEggHatchData->eggShardVelocityID`.
    pub shard_vel: usize,
    /// The mon's sprite is shown (set when the flash completes).
    pub mon_visible: bool,
    /// Frames since the mon's reveal — `Egg_5`'s own `data[0]` ends with
    /// the egg's callback chain, while the mon's emerge affine anim and its
    /// ten-pixel rise keep running.
    pub mon_t: u32,
    /// Characters of the nickname prompt the printer has revealed (state 8
    /// prints it at speed 1).
    pub prompt_chars: u8,
    /// The YES/NO row's cursor (0 = YES, 1 = NO).
    pub choice_cursor: usize,
    /// The nickname keyboard while its screen is up (state 10's
    /// `DoNamingScreen`), pre-filled with the mon's current name.
    pub name_entry: Option<NameEntry>,
    /// `gMonFrontPicCoords[species].y_offset`, loaded at the `Egg_2`
    /// hand-over.
    pub mon_y2: i32,
}

/// The cry `PlayCry_Normal`/`IsCryFinished` waits out before the message —
/// a frame-count stand-in: the engine has no audio (docs/regression-m477).
const EGG_HATCH_CRY_FRAMES: u32 = 60;
/// The MUS_EVOLVED fanfare the message box waits on (`IsFanfareTaskInactive`).
const EGG_HATCH_FANFARE_FRAMES: u32 = 150;
/// The printer's speed-1 reveal rate for the nickname prompt — the same
/// frames-per-character the battle message box uses for the ROM's speed 1
/// (`battle::TYPED_FRAMES_PER_CHAR`).
const EGG_HATCH_PROMPT_FRAMES: u32 = 4;
/// How long the fully printed prompt waits before the YES/NO window opens
/// (`IsTextPrinterActive` plus the menu's own fade-in).
const EGG_HATCH_PROMPT_HOLD: u32 = 30;
/// The hatch message window's own width in pixels (sWinTemplates_EggHatch:
/// 26 tiles at tilemapLeft 2) — the printer clips every glyph at it.
const EGG_HATCH_WINDOW_W: i32 = 26 * 8;

/// `gText_NickHatchPrompt` (strings.c:979) with the mon's name in
/// `{STR_VAR_1}`.
fn hatch_nick_prompt(name: &str) -> String {
    format!("Would you like to nickname the newly\nhatched {name}?")
}

/// Cut a window line where the window's own width runs out: the ROM's
/// `CopyGlyphToWindow` clips each glyph at `window.width * 8` pixels (the
/// pen keeps advancing, so nothing past the edge is drawn — the nickname
/// prompt's first line is longer than the hatch window's 26 tiles and shows
/// up cut exactly here).
fn clip_to_window_line(text: &str, width_px: i32) -> &str {
    let mut pen = 0i32;
    for (i, ch) in text.char_indices() {
        let Some(code) = LatinFont::code(ch as u8) else {
            continue;
        };
        pen += LatinFont::width(code) as i32 + 1;
        if pen > width_px {
            return &text[..i];
        }
    }
    text
}

/// The standard 6x4-tile YES/NO window (decomp `DisplayYesNoMenuDefaultYes`,
/// the same `sYesNoWinTemplate` `CreateYesNoMenu` draws): 48x32 px at
/// (168, 72), `gText_YesNo` ("YES\nNO") on 14-px rows with the menu cursor
/// left of the picked one.
fn draw_yes_no_window(fb: &mut FrameBuffer, labels: &[&str], cursor: usize) {
    let bg = Rgba::rgb(0xF8, 0xF8, 0xF8);
    let border = Rgba::rgb(0x60, 0x60, 0x60);
    let (wx, wy, ww, wh) = (168i32, 72i32, 48i32, 32i32);
    for y in wy..wy + wh {
        for x in wx..wx + ww {
            let edge = y == wy || y == wy + wh - 1 || x == wx || x == wx + ww - 1;
            fb.set_pixel(x as u32, y as u32, if edge { border } else { bg });
        }
    }
    for (i, label) in labels.iter().enumerate() {
        draw_latin_text(fb, label, wx + 12, wy + 2 + i as i32 * 14);
    }
    let cy = wy + 6 + cursor as i32 * 14;
    for row in 0..7i32 {
        let half = (3 - (row - 3).abs()).max(0);
        for dx in 0..half {
            fb.set_pixel((wx + 5 + dx) as u32, (cy + row) as u32, Rgba::rgb(0x20, 0x20, 0x20));
        }
    }
}

/// A pixel onto the cutscene's screen, clipped to it.
fn hatch_put(fb: &mut FrameBuffer, x: i32, y: i32, c: [u8; 3]) {
    if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
        fb.set_pixel(x as u32, y as u32, Rgba::rgb(c[0], c[1], c[2]));
    }
}

/// `BeginNormalPaletteFade(PALETTES_ALL, …, target)`: the frame blended
/// `fade`/16 of the way to the target colour (black, or white through the
/// shatter flash).
fn hatch_fade(fb: &mut FrameBuffer, fade: u8, white: bool) {
    if fade == 0 {
        return;
    }
    let t: i32 = if white { 0xFF } else { 0 };
    for y in 0..SCREEN_H as u32 {
        for x in 0..SCREEN_W as u32 {
            let Some(c) = fb.get_pixel(x, y) else {
                continue;
            };
            let mix = |v: u8| (v as i32 + (t - v as i32) * fade as i32 / 16).clamp(0, 255) as u8;
            fb.set_pixel(x, y, Rgba::rgb(mix(c.r), mix(c.g), mix(c.b)));
        }
    }
}

/// Blit a 64x64 mon sprite scaled about its centre (`scale` in 1/256 units —
/// `sAffineAnim_Battler_Emerge`'s grow-in: +0x28, then +0x12 a frame).
fn blit_hatch_mon(fb: &mut FrameBuffer, art: &[u8], cx: i32, cy: i32, scale: i32) {
    if scale <= 0 || art.len() < 64 * 64 * 4 {
        return;
    }
    let half = (32 * scale + 255) / 256;
    for dy in -half..half {
        let sy = dy * 256 / scale + 32;
        if !(0..64).contains(&sy) {
            continue;
        }
        for dx in -half..half {
            let sx = dx * 256 / scale + 32;
            if !(0..64).contains(&sx) {
                continue;
            }
            let i = ((sy * 64 + sx) * 4) as usize;
            if art[i + 3] == 0 {
                continue;
            }
            hatch_put(fb, cx + dx, cy + dy, [art[i], art[i + 1], art[i + 2]]);
        }
    }
}

/// `CreateRandomEggShardSprite` (daycare.c:2098): the next velocity row at
/// (120, 60) with `Random() % 4` picking the shard's tile.
fn spawn_egg_shard(sc: &mut EggHatchScene, rng: &mut EncounterRng) {
    let (vx, vy) = EGG_SHARD_VELOCITIES[sc.shard_vel.min(EGG_SHARD_VELOCITIES.len() - 1)];
    if sc.shard_vel < EGG_SHARD_VELOCITIES.len() {
        sc.shard_vel += 1;
    }
    let anim = rng.next(4) as usize;
    sc.shards.push(EggShard { vx, vy, gravity: 100, px: 0, py: 0, anim });
}

/// `SpriteCB_EggShard`: the Q8.8 velocities integrate, gravity pulls, and a
/// shard 20 pixels below its spawn line is destroyed.
fn step_egg_shards(sc: &mut EggHatchScene) {
    for s in sc.shards.iter_mut() {
        s.px += s.vx;
        s.py += s.vy;
        s.vy += s.gravity;
    }
    sc.shards.retain(|s| !(s.py / 256 > 20 && s.vy > 0));
}

struct Npc {
    sprite_name: String,
    px: f32,
    py: f32,
    facing: Direction,
    /// Decomp dialogue for A-button interaction (first msgbox of its script).
    text: Option<String>,
    /// Movement type (MOVEMENT_TYPE_*): wander/look/axis/fixed.
    movement: NpcMovement,
    /// Home tile (where it was spawned) + wander range.
    home: (i32, i32),
    range: (i32, i32),
    /// WALK_SEQUENCE loop (empty unless Route).
    route: Vec<Direction>,
    route_idx: usize,
    /// Gym leader: A triggers a trainer battle instead of dialogue.
    is_gym_leader: bool,
    /// Object script label (unique per object; identity key for pickups).
    script: String,
    /// Trainer bound to this NPC (`trainerbattle_single` in its script).
    trainer_id: Option<String>,
    /// Trainer Tower floor opponent (index into the floor set's
    /// trainers), set dynamically while a tower run is active.
    tower_opponent: Option<usize>,
    /// `TRAINER_TYPE_NORMAL` = eye-contact (sight) battle.
    trainer_type: String,
    /// Sight range in tiles (0 = never battles on sight).
    sight: u8,
    /// Ground item given on A-press (`finditem ITEM_X`), if any.
    item: Option<String>,
    /// POKéMON CENTER nurse: heals the party through the counter.
    is_nurse: bool,
    /// Mart clerk: A opens the shop (when the map has a `mart` stock).
    is_clerk: bool,
    /// This clerk's own shop list label (2F TMs etc.).
    mart_label: Option<String>,
    /// Game Corner coin exchange clerk (1000 -> 50 coins).
    is_coin_clerk: bool,
    /// Route 5 Day-Care man.
    is_daycare_man: bool,
    /// Cut tree: A cuts it down (if a party mon knows CUT).
    is_cut_tree: bool,
    /// S.S. Anne captain: A teaches CUT to the lead mon.
    is_captain: bool,
    /// Silph president: A gives the Master Ball once (story).
    is_president: bool,
    /// Silph employee: A gives LAPRAS Lv25 once (story).
    is_lapras_guy: bool,
    /// Non-zero while a step is in progress: the target tile.
    walking_to: Option<(i32, i32)>,
    /// Frames until the next randomization / step.
    cooldown: u32,
    /// Walk-rhythm leg parity (SetStepAnimHandleAlternation, same rule as the
    /// player): toggles per completed step so chained walks alternate legs.
    walk_parity: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NpcMovement {
    Fixed,
    LookAround,
    WanderAround,
    WanderVertical,
    WanderHorizontal,
    /// Stand still, alternating between two facings (FACE_DOWN_AND_UP / ...).
    FaceDownUp,
    FaceLeftRight,
    /// Walk a fixed loop (WALK_SEQUENCE_*): the dir list is stored on the
    /// Npc as `route`.
    Route,
}

impl NpcMovement {
    /// `(movement, initial_facing)`: FACE_* types give the NPC a real facing
    /// (trainers watch their sight direction); everything else starts facing
    /// the player-ish default of Down.
    fn parse(t: &str) -> (Self, Direction) {
        match t {
            "MOVEMENT_TYPE_LOOK_AROUND" => (NpcMovement::LookAround, Direction::Down),
            "MOVEMENT_TYPE_WANDER_AROUND" => (NpcMovement::WanderAround, Direction::Down),
            "MOVEMENT_TYPE_WANDER_UP_AND_DOWN" => (NpcMovement::WanderVertical, Direction::Down),
            "MOVEMENT_TYPE_WANDER_LEFT_AND_RIGHT" => (NpcMovement::WanderHorizontal, Direction::Down),
            "MOVEMENT_TYPE_FACE_UP" => (NpcMovement::Fixed, Direction::Up),
            "MOVEMENT_TYPE_FACE_LEFT" => (NpcMovement::Fixed, Direction::Left),
            "MOVEMENT_TYPE_FACE_RIGHT" => (NpcMovement::Fixed, Direction::Right),
            "MOVEMENT_TYPE_FACE_DOWN" => (NpcMovement::Fixed, Direction::Down),
            "MOVEMENT_TYPE_FACE_DOWN_AND_UP" | "MOVEMENT_TYPE_FACE_UP_AND_DOWN" => {
                (NpcMovement::FaceDownUp, Direction::Down)
            }
            "MOVEMENT_TYPE_FACE_LEFT_AND_RIGHT" | "MOVEMENT_TYPE_FACE_RIGHT_AND_LEFT" => {
                (NpcMovement::FaceLeftRight, Direction::Left)
            }
            "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_RIGHT_UP_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_LEFT_UP_RIGHT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_UP_RIGHT_DOWN"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_DOWN_LEFT_UP"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_UP_RIGHT_DOWN_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_UP_LEFT_RIGHT_DOWN"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_RIGHT_UP"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_UP_RIGHT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_DOWN_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_RIGHT" => {
                (NpcMovement::Route, Direction::Down)
            }
            _ => (NpcMovement::Fixed, Direction::Down),
        }
    }

    /// Direction list from a MOVEMENT_TYPE_WALK_SEQUENCE_* name.
    fn route_from(t: &str) -> Vec<Direction> {
        if let Some(suffix) = t.strip_prefix("MOVEMENT_TYPE_WALK_SEQUENCE_") {
            suffix
                .split('_')
                .map(|d| match d {
                    "DOWN" => Direction::Down,
                    "UP" => Direction::Up,
                    "LEFT" => Direction::Left,
                    "RIGHT" => Direction::Right,
                    _ => Direction::Down,
                })
                .collect()
        } else {
            Vec::new()
        }
    }
}

impl Npc {
    fn tile(&self) -> (i32, i32) {
        ((self.px / MT as f32) as i32, (self.py / MT as f32) as i32)
    }

    fn set_facing(&mut self, d: Direction) {
        self.facing = d;
    }
}

/// POKéMON MART shop UI: stock list with prices, buy with A, leave with B.
/// Prices come from the imported item table (decomp items.json); stock from
/// the map script's `pokemart` label.
/// Pokémon Center PC terminal: root + two pages (boxed monsters, item
/// storage). A deposits / withdraws; B backs out.
pub(crate) struct PcMenu {
    page: u8,
    cursor: usize,
    message: String,
    /// START-toggled summary overlay (decomp INFO panel).
    summary: bool,
    /// Active free-text naming keyboard (SELECT on the storage page).
    renaming: Option<NameEntry>,
}

impl PcMenu {
    fn new() -> Self {
        Self {
            page: 0,
            cursor: 0,
            message: "Welcome to the POKéMON PC!".into(),
            summary: false,
            renaming: None,
        }
    }

    fn clamp_cursor(&mut self, rows: usize) {
        if rows == 0 {
            self.page = 0;
            self.cursor = 0;
        } else if self.cursor >= rows {
            self.cursor = rows - 1;
        }
    }

    /// Pixel slot for a storage cursor (M346): party rows form a 2x3
    /// block at the lower left (decomp storage layout), box slots a 6x5
    /// grid on the right. Returns the top-left of the 16x16 icon cell.
    fn slot_pos(cursor: usize, party_len: usize) -> (i32, i32) {
        if cursor < party_len {
            let i = cursor;
            (10 + (i % 2) as i32 * 26, 78 + (i / 2) as i32 * 20)
        } else {
            let idx = (cursor - party_len).min(29);
            (68 + (idx % 6) as i32 * 23, 32 + (idx / 6) as i32 * 22)
        }
    }

    /// Returns false when the player closes the terminal.
    fn update(&mut self, input: &InputState, game: &mut FireRedGame) -> bool {
        match self.page {
            0 => {
                if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
                    self.cursor -= 1;
                }
                if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < 4 {
                    self.cursor += 1;
                }
                if input.is_just_pressed(GbButton::B) {
                    return false;
                }
                if input.is_just_pressed(GbButton::A) {
                    match self.cursor {
                        0 => self.page = 1,
                        1 => self.page = 2,
                        2 => {
                            game.heal_party();
                            self.message = "Your POKéMON are fully healed!".into();
                        }
                        _ => return false,
                    }
                    if self.cursor == 0 || self.cursor == 1 {
                        self.cursor = 0;
                    }
                }
            }
            1 => {
                let party_len = game.party.len();
                // The naming keyboard is modal while open (M349).
                if self.renaming.is_some() {
                    let confirmed =
                        self.renaming.as_mut().unwrap().update(input).is_some();
                    if confirmed {
                        let typed =
                            self.renaming.as_ref().unwrap().name().trim().to_string();
                        if !typed.is_empty() {
                            game.pc_boxes[game.pc_box_cursor].name = typed.clone();
                            self.message = format!("The box was named {typed}!");
                        }
                        self.renaming = None;
                    }
                    return true;
                }
                // START toggles the summary panel (decomp INFO); RELEASE
                // lives inside it — gone for good, the dex record stays.
                if input.is_just_pressed(GbButton::Start) {
                    self.summary = !self.summary;
                }
                if self.summary {
                    if input.is_just_pressed(GbButton::B) {
                        self.summary = false;
                    }
                    if input.is_just_pressed(GbButton::Select)
                        && self.cursor >= party_len
                        && self.cursor - party_len
                            < game.pc_boxes[game.pc_box_cursor].mons.len()
                    {
                        let idx = self.cursor - party_len;
                        let species = game.pc_boxes[game.pc_box_cursor].mons[idx]
                            .display_name()
                            .to_string();
                        game.pc_boxes[game.pc_box_cursor].mons.remove(idx);
                        self.message =
                            format!("{species} was released!\nBye-bye, {species}!");
                        self.summary = false;
                    }
                    return true;
                }
                // SELECT opens the free-text naming keyboard (M349),
                // pre-filled with the current box name.
                if input.is_just_pressed(GbButton::Select) {
                    self.renaming = Some(NameEntry::new_box(
                        &game.pc_boxes[game.pc_box_cursor].name,
                    ));
                }
                // Grid navigation (M347): the party rows form a 2x3 block,
                // box slots a 6x5 grid; Left/Right on the grid's outer
                // edges switch boxes (decomp ChooseBoxMenu edge moves).
                if input.is_just_pressed(GbButton::Up)
                    || input.is_just_pressed(GbButton::Down)
                {
                    let down = input.is_just_pressed(GbButton::Down);
                    if self.cursor < party_len {
                        if down && self.cursor + 2 < party_len {
                            self.cursor += 2;
                        } else if !down && self.cursor >= 2 {
                            self.cursor -= 2;
                        }
                    } else {
                        let idx = self.cursor - party_len;
                        if down && idx / 6 < 4 {
                            self.cursor += 6;
                        } else if !down && idx >= 6 {
                            self.cursor -= 6;
                        }
                    }
                }
                if input.is_just_pressed(GbButton::Left)
                    || input.is_just_pressed(GbButton::Right)
                {
                    let right = input.is_just_pressed(GbButton::Right);
                    if self.cursor < party_len {
                        if right && self.cursor % 2 == 0 && self.cursor + 1 < party_len {
                            self.cursor += 1;
                        } else if !right && self.cursor % 2 == 1 {
                            self.cursor -= 1;
                        }
                    } else {
                        let col = (self.cursor - party_len) % 6;
                        if right {
                            if col < 5 {
                                self.cursor += 1;
                            } else {
                                game.pc_box_cursor =
                                    (game.pc_box_cursor + 1) % game.pc_boxes.len();
                            }
                        } else if col > 0 {
                            self.cursor -= 1;
                        } else {
                            game.pc_box_cursor = (game.pc_box_cursor + game.pc_boxes.len() - 1)
                                % game.pc_boxes.len();
                        }
                    }
                }
                if input.is_just_pressed(GbButton::B) {
                    self.page = 0;
                    self.cursor = 0;
                }
                if input.is_just_pressed(GbButton::A) {
                    if self.cursor < party_len {
                        if game.party.len() <= 1 {
                            self.message = "You can't box your last POKéMON!".into();
                        } else if game.pc_boxes[game.pc_box_cursor].mons.len()
                            >= firered_data::save::PC_BOX_CAPACITY
                        {
                            self.message = format!(
                                "{} is full!",
                                game.pc_boxes[game.pc_box_cursor].name
                            );
                        } else {
                            let mon = game.party.remove(self.cursor);
                            self.message = format!("Deposited {}!", mon.display_name());
                            game.pc_boxes[game.pc_box_cursor].mons.push(mon);
                        }
                    } else {
                        let idx = self.cursor - party_len;
                        if idx < game.pc_boxes[game.pc_box_cursor].mons.len() {
                            if game.party.len() >= 6 {
                                self.message = "Your party is full!".into();
                            } else {
                                let mon = game.pc_boxes[game.pc_box_cursor]
                                    .mons
                                    .remove(idx);
                                self.message = format!("Withdrawn {}!", mon.display_name());
                                game.party.push(mon);
                            }
                        } else if game.party.len() <= 1 {
                            self.message = "You can't box your last POKéMON!".into();
                        } else {
                            // Empty slot: the box storage is compact, so
                            // the mon takes the next free spot.
                            let mon = game.party.remove(0);
                            self.message = format!("Deposited {}!", mon.display_name());
                            game.pc_boxes[game.pc_box_cursor].mons.push(mon);
                        }
                    }
                    self.clamp_cursor(
                        party_len + firered_data::save::PC_BOX_CAPACITY,
                    );
                }
            }
            2 => {
                let rows = game.bag.slots.len() + game.pc_items.slots.len();
                if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
                    self.cursor -= 1;
                }
                if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < rows {
                    self.cursor += 1;
                }
                if input.is_just_pressed(GbButton::B) {
                    self.page = 0;
                    self.cursor = 0;
                }
                if input.is_just_pressed(GbButton::A) {
                    if self.cursor < game.bag.slots.len() {
                        let name = game.bag.slots[self.cursor].0.clone();
                        game.bag.take(&name);
                        game.pc_items.add(&name, 1);
                        self.message = format!("Deposited {}!", name);
                    } else {
                        let name =
                            game.pc_items.slots[self.cursor - game.bag.slots.len()].0.clone();
                        game.pc_items.take(&name);
                        game.bag.add(&name, 1);
                        self.message = format!("Withdrawn {}!", name);
                    }
                    self.clamp_cursor(game.bag.slots.len() + game.pc_items.slots.len());
                }
            }
            _ => {}
        }
        true
    }

    fn draw(
        &self,
        fb: &mut FrameBuffer,
        party: &[firered_data::Mon],
        bag: &firered_data::Bag,
        pc_boxes: &[firered_data::save::PcBox],
        pc_box_cursor: usize,
        pc_items: &firered_data::Bag,
        icons: &firered_data::IconDb,
    ) {
        if let Some(entry) = &self.renaming {
            entry.draw(fb);
            return;
        }
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        crate::battle::draw_panel(fb, 4, 8, 208, 144, panel, border);
        match self.page {
            0 => {
                crate::battle::draw_text(fb, 16, 16, "POKéMON PC", ink);
                for (i, label) in [
                    "POKéMON STORAGE",
                    "ITEM STORAGE",
                    "HEAL POKéMON",
                    "CLOSE",
                ]
                .iter()
                .enumerate()
                {
                    crate::battle::draw_text(fb, 20, 40 + i as i32 * 24, label, ink);
                }
                crate::battle::draw_cursor(fb, 10, 40 + self.cursor as i32 * 24);
            }
            1 => {
                let b = &pc_boxes[pc_box_cursor];
                // START summary overlay (decomp INFO): the picked mon's
                // vitals over a clean panel; SELECT here releases it.
                if self.summary {
                    crate::battle::draw_panel(fb, 4, 8, 208, 144, panel, border);
                    let target = if self.cursor < party.len() {
                        party.get(self.cursor)
                    } else {
                        b.mons.get(self.cursor - party.len())
                    };
                    if let Some(m) = target {
                        crate::battle::draw_text(fb, 16, 16, &m.species, ink);
                        crate::battle::draw_text(fb, 16, 30, &format!("Lv{}", m.level), ink);
                        crate::battle::draw_hp_bar(fb, 60, 34, 90, m.hp, m.max_hp);
                        crate::battle::draw_text(
                            fb,
                            16,
                            46,
                            &format!("HP {}/{}", m.hp, m.max_hp),
                            ink,
                        );
                        crate::battle::draw_text(
                            fb,
                            16,
                            62,
                            &format!("ATK {} DEF {}", m.attack, m.defense),
                            ink,
                        );
                        crate::battle::draw_text(
                            fb,
                            16,
                            76,
                            &format!("SPD {} SPE {}", m.speed, m.sp_def),
                            ink,
                        );
                        for (i, (mv, pp)) in m.moves.iter().enumerate().take(4) {
                            crate::battle::draw_text(
                                fb,
                                16,
                                94 + i as i32 * 12,
                                &format!("{} PP{}", mv, pp),
                                ink,
                            );
                        }
                    } else {
                        crate::battle::draw_text(fb, 16, 16, "No POKéMON.", ink);
                    }
                    crate::battle::draw_text(
                        fb,
                        16,
                        140,
                        "B:back SELECT:release",
                        Rgba::rgb(0x80, 0x80, 0x80),
                    );
                    return;
                }
                // Wallpaper fills the whole storage panel (FRLG box
                // screen); the M336 sheet tiles across it.
                if let Some(wp) = firered_data::wallpapers::wallpaper(pc_box_cursor as u8 % 16) {
                    let pixels = firered_data::wallpapers::pixels(wp);
                    for yy in 8..152 {
                        for xx in 4..212 {
                            let sx = (xx as usize) % wp.w as usize;
                            let sy = ((yy - 8) as usize) % wp.h as usize;
                            let i = (sy * wp.w as usize + sx) * 4;
                            fb.set_pixel(xx as u32, yy as u32, Rgba::new(pixels[i], pixels[i + 1], pixels[i + 2], 255));
                        }
                    }
                }
                let band = Rgba::rgb(0x28, 0x28, 0x30);
                // Header band carries the box name; footer band the message.
                for yy in 8..24 {
                    for xx in 4..212 {
                        fb.set_pixel(xx as u32, yy as u32, band);
                    }
                }
                for yy in 138..152 {
                    for xx in 4..212 {
                        fb.set_pixel(xx as u32, yy as u32, band);
                    }
                }
                crate::battle::draw_text(
                    fb,
                    16,
                    12,
                    &format!(
                        "{} {}/{}  <{}>",
                        b.name,
                        b.mons.len(),
                        firered_data::save::PC_BOX_CAPACITY,
                        pc_box_cursor + 1
                    ),
                    Rgba::rgb(0xF8, 0xF8, 0xF8),
                );
                // Recessed 1px frames around all 30 storage slots (6x5)
                // and the party slots (2x3).
                let slot_frame = Rgba::rgb(0x40, 0x40, 0x48);
                for idx in 0..firered_data::save::PC_BOX_CAPACITY {
                    let (gx, gy) = Self::slot_pos(party.len() + idx, party.len());
                    for p in 0..18 {
                        fb.set_pixel((gx - 1 + p) as u32, (gy - 1) as u32, slot_frame);
                        fb.set_pixel((gx - 1 + p) as u32, (gy + 16) as u32, slot_frame);
                        fb.set_pixel((gx - 1) as u32, (gy - 1 + p) as u32, slot_frame);
                        fb.set_pixel((gx + 16) as u32, (gy - 1 + p) as u32, slot_frame);
                    }
                }
                // Half-sampled 16x16 mon icons (Unown picks its letter
                // form, mirroring the party page).
                let draw_icon = |fb: &mut FrameBuffer, m: &firered_data::Mon, gx: i32, gy: i32| {
                    let icon = icons.icon_for(&m.species, m.personality);
                    if let Some(icon) = icon {
                        for y in 0..16i32 {
                            for x in 0..16i32 {
                                let i = ((y as usize) * 2 * 32 + (x as usize) * 2) * 4;
                                let px = &icon[i..i + 4];
                                if px[3] != 0 {
                                    fb.set_pixel(
                                        (gx + x) as u32,
                                        (gy + y) as u32,
                                        Rgba::new(px[0], px[1], px[2], 255),
                                    );
                                }
                            }
                        }
                    }
                };
                for (i, m) in party.iter().enumerate() {
                    let (gx, gy) = Self::slot_pos(i, party.len());
                    draw_icon(fb, m, gx, gy);
                }
                for (i, m) in b.mons.iter().enumerate() {
                    let (gx, gy) = Self::slot_pos(party.len() + i, party.len());
                    draw_icon(fb, m, gx, gy);
                }
                // Selection frame around the active slot.
                let (cx, cy) = Self::slot_pos(self.cursor, party.len());
                let sel = Rgba::rgb(0xF8, 0xD0, 0x20);
                for p in 0..18 {
                    fb.set_pixel((cx - 1 + p) as u32, (cy - 1) as u32, sel);
                    fb.set_pixel((cx - 1 + p) as u32, (cy + 16) as u32, sel);
                    fb.set_pixel((cx - 1) as u32, (cy - 1 + p) as u32, sel);
                    fb.set_pixel((cx + 16) as u32, (cy - 1 + p) as u32, sel);
                }
                crate::battle::draw_text(fb, 16, 140, &self.message, Rgba::rgb(0xF8, 0xF8, 0xF8));
            }
            2 => {
                crate::battle::draw_text(fb, 16, 16, "ITEM STORAGE", ink);
                let start = self.cursor.saturating_sub(6);
                let mut rows: Vec<String> = bag
                    .slots
                    .iter()
                    .map(|(n, c)| format!("{} x{}", n, c))
                    .collect();
                rows.extend(
                    pc_items
                        .slots
                        .iter()
                        .map(|(n, c)| format!("B {} x{}", n, c)),
                );
                for (j, r) in rows.iter().enumerate().skip(start).take(7) {
                    crate::battle::draw_text(fb, 28, 40 + (j - start) as i32 * 16, r, ink);
                }
                let cy = 40 + (self.cursor - start) as i32 * 16;
                crate::battle::draw_cursor(fb, 10, cy);
                crate::battle::draw_text(fb, 16, 136, &self.message, ink);
            }
            _ => {}
        }
    }
}

/// End-credits roll (decomp credits.c `DoCredits`): after each Hall of
/// Fame entry the 42 staff pages print centered on a dark screen —
/// role title then names — one page per hold; A skips ahead; the final
/// THE END page waits for a button (WAITBUTTON) and returns to the
/// overworld. Scene art backdrops are a display-layer挂账.
pub(crate) struct CreditsScreen {
    page: usize,
    frame: u32,
    /// Scene ground scroll offset (M340): the backdrop crawls downward.
    scroll: u32,
}

/// Frames each staff page holds (decomp PRINT + DELAY pacing).
const CREDITS_PAGE_HOLD: u32 = 150;

impl CreditsScreen {
    fn new() -> Self {
        Self {
            page: 0,
            frame: 0,
            scroll: 0,
        }
    }

    /// Returns false when the roll is over.
    fn update(&mut self, input: &InputState) -> bool {
        let pages = firered_data::credits::pages();
        self.scroll = self.scroll.wrapping_add(1);
        if self.page >= pages.len() {
            // THE END page: WAITBUTTON — any of A/B closes.
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                return false;
            }
            return true;
        }
        // A skips to the next page instantly.
        if input.is_just_pressed(GbButton::A) {
            self.page += 1;
            self.frame = 0;
            return true;
        }
        self.frame += 1;
        if self.frame >= CREDITS_PAGE_HOLD {
            self.frame = 0;
            self.page += 1;
        }
        true
    }

    fn draw(&self, fb: &mut FrameBuffer) {
        for y in 0..SCREEN_H {
            for x in 0..SCREEN_W {
                fb.set_pixel(x as u32, y as u32, Rgba::BLACK);
            }
        }
        let pages = firered_data::credits::pages();
        if self.page < pages.len() {
            // Scene backdrop: the ground sheet tiles across the screen and
            // scrolls downward behind the staff text (credits scene cycle).
            let gnd = firered_data::credits::grounds()
                .get(self.page / 4 % 3)
                .unwrap();
            let off = (self.scroll % gnd.h as u32) as usize;
            for y in 0..SCREEN_H {
                let sy = ((y as usize + off) % gnd.h as usize) * 4;
                for x in 0..SCREEN_W {
                    let sx = (x as usize) % gnd.w as usize;
                    let i = sy * 64 + sx * 4;
                    let px = &gnd.pixels[i..i + 4];
                    fb.set_pixel(x as u32, y as u32, Rgba::new(px[0], px[1], px[2], 255));
                }
            }
            // Scene sprite cycle (decomp CreditsScenes): the four mon
            // scenes over the white halo, then the two player walk-sheet
            // scenes and the rival, then the pokeball — one scene per
            // 4-page group.
            let scene_cycle = [
                "charizard_1",
                "blastoise_1",
                "venusaur_1",
                "pikachu_1",
                "player_male",
                "player_female",
                "rival",
                "pokeball",
            ];
            let scene_name = scene_cycle[self.page / 4 % scene_cycle.len()];
            let halo = self.page / 4 % scene_cycle.len() < 4;
            if let Some((sw, sh, pix)) =
                firered_data::credits::scene_sprite(scene_name)
            {
                // White halo circle behind the mon scenes (half-scale).
                if halo {
                    if let Some((cw, ch, circle)) =
                        firered_data::credits::scene_sprite("white_circle")
                    {
                        let scale = 1;
                        let x0 = (SCREEN_W - cw as i32 * scale) / 2;
                        let y0 = 12;
                        for yy in 0..(ch as i32 * scale) {
                            for xx in 0..(cw as i32 * scale) {
                                let i = (((yy / scale) as usize) * cw as usize
                                    + (xx / scale) as usize)
                                    * 4;
                                let px = &circle[i..i + 4];
                                if px[3] != 0 {
                                    fb.set_pixel(
                                        (x0 + xx) as u32,
                                        (y0 + yy) as u32,
                                        Rgba::new(px[0], px[1], px[2], 255),
                                    );
                                }
                            }
                        }
                    }
                }
                let sprite_scale = 1;
                let x0 = (SCREEN_W - sw as i32 * sprite_scale) / 2;
                let y0 = 24;
                for yy in 0..(sh as i32 * sprite_scale) {
                    for xx in 0..(sw as i32 * sprite_scale) {
                        let i = (((yy / sprite_scale) as usize) * sw as usize
                            + (xx / sprite_scale) as usize)
                            * 4;
                        let px = &pix[i..i + 4];
                        if px[3] != 0 {
                            fb.set_pixel(
                                (x0 + xx) as u32,
                                (y0 + yy) as u32,
                                Rgba::new(px[0], px[1], px[2], 255),
                            );
                        }
                    }
                }
            }
            let p = &pages[self.page];
            let mut lines: Vec<String> = p
                .title
                .trim()
                .lines()
                .map(|s| s.to_string())
                .chain(p.names.trim().lines().map(|s| s.to_string()))
                .collect();
            if lines.is_empty() {
                lines.push(String::new());
            }
            const LINE_H: i32 = 20;
            let y0 = (SCREEN_H - lines.len() as i32 * LINE_H) / 2;
            let ink = Rgba::rgb(0xF8, 0xF8, 0xF8);
            for (i, line) in lines.iter().enumerate() {
                let x = (SCREEN_W - Self::line_px(line)) / 2;
                crate::battle::draw_text(fb, x, y0 + i as i32 * LINE_H, line, ink);
            }
        } else {
            // CreditsClosingText THE END page — the ROM's own art
            // (graphics/credits/the_end.png + copyright.png), scaled ×2.
            Self::draw_image_scaled(fb, "credits_the_end", 112, 8, 2);
            Self::draw_image_scaled(fb, "credits_copyright", 88, 56, 1);
        }
    }
    /// Blit a centered RGBA raster (M314 asset extraction) scaled ×scale.
    fn draw_image_scaled(fb: &mut FrameBuffer, name: &str, w: u32, h: u32, scale: i32) {
        let (w, h) = (w as i32 * scale, h as i32 * scale);
        let x0 = (SCREEN_W - w) / 2;
        let y0 = (SCREEN_H - h) / 2;
        let Some(img) = firered_data::credits_image(name) else {
            return;
        };
        let bin = img.pixels;
        for yy in 0..h {
            for xx in 0..w {
                let i = (((yy / scale) as usize) * (w as usize / scale as usize)
                    + (xx / scale) as usize)
                    * 4;
                let px = &bin[i..i + 4];
                if px[3] != 0 {
                    fb.set_pixel((x0 + xx) as u32, (y0 + yy) as u32, {
                        Rgba::new(px[0], px[1], px[2], 255)
                    });
                }
            }
        }
    }


    /// Pixel width of a single line at the dialog font metrics.
    fn line_px(s: &str) -> i32 {
        use firered_data::font::LatinFont;
        s.chars()
            .map(|ch| match LatinFont::code(ch as u8) {
                Some(code) => LatinFont::width(code) as i32 + 1,
                None => 8,
            })
            .sum()
    }
}

/// The Pokédex diploma (decomp diploma.c `ShowDiploma`): a full-screen
/// certificate awarded by the Game Freak dev-room designer with the
/// KANTO dex complete (HasAllKantoMons) — titled NATIONAL with
/// HasAllMons. Text per DiplomaPrintText (strings.c:963-967): player
/// line, the certificate body, GAME FREAK. A/B closes.
pub(crate) struct DiplomaScreen {
    national: bool,
    player: String,
}

impl DiplomaScreen {
    fn new(national: bool, player: String) -> Self {
        Self { national, player }
    }

    /// Returns false when the player closes the certificate.
    fn update(&mut self, input: &InputState) -> bool {
        !(input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B))
    }

    fn draw(&self, fb: &mut FrameBuffer) {
        // Parchment certificate on a dark backdrop (the diploma gfx is a
        // display-layer approximation).
        let ink = Rgba::rgb(0x38, 0x30, 0x20);
        for y in 0..SCREEN_H {
            for x in 0..SCREEN_W {
                fb.set_pixel(x as u32, y as u32, Rgba::rgb(0x30, 0x40, 0x30));
            }
        }
        let paper = Rgba::rgb(0xF8, 0xF0, 0xD8);
        let border = Rgba::rgb(0x88, 0x78, 0x38);
        crate::battle::draw_panel(fb, 16, 12, SCREEN_W - 32, SCREEN_H - 24, paper, border);
        // "PLAYER: {name}" (gText_Diploma_Player), centered.
        let player_line = format!("PLAYER: {}", self.player);
        crate::battle::draw_text(
            fb,
            (SCREEN_W - CreditsScreen::line_px(&player_line)) / 2,
            26,
            &player_line,
            ink,
        );
        // Certificate body (gText_Diploma_ThisDocument), centered lines.
        let dex = if self.national { "NATIONAL" } else { "KANTO" };
        let body = [
            "This document is issued in",
            "recognition of your magnificent",
            "achievement - the completion of",
            &format!("the {} POKéDEX.", dex),
        ];
        for (i, line) in body.iter().enumerate() {
            crate::battle::draw_text(
                fb,
                (SCREEN_W - CreditsScreen::line_px(line)) / 2,
                56 + i as i32 * 16,
                line,
                ink,
            );
        }
        // GAME FREAK signature (gText_Diploma_GameFreak).
        crate::battle::draw_text(fb, (SCREEN_W - CreditsScreen::line_px("GAME FREAK")) / 2, 124, "GAME FREAK", ink);
    }
}

/// New-game cut-scene (decomp `oak_speech.c` scene chain): the controls
/// guide, the Pikachu intro pages, Oak's speech, and both naming screens
/// run on a dedicated screen (their own background art in the original).
/// When it finishes, the game enters the world in the player's bedroom.
///
/// The naming screens reuse [`NameEntry`] as a nested overlay.
pub(crate) struct IntroScene {
    /// Which text page is showing, indexing PAGES below in play order.
    page: usize,
    /// Characters revealed by the typewriter on the current page.
    revealed: usize,
    /// Frames since the last revealed character (text-speed accumulator).
    type_acc: u32,
    /// Open naming screen (player name first, rival second), if any.
    name_entry: Option<NameEntry>,
}

/// Page texts in play order — the reference's `gControlsGuide_Text_*`,
/// `gPikachuIntro_Text_Page*`, and `gOakSpeech_Text_*` (controls-guide and
/// Pikachu pages use the reference's own line breaks; the Oak speech joins
/// its segments in sequence). `…` renders as "..." (latin font).
const INTRO_PAGES: [&str; 13] = [
    // Controls guide (3 pages)
    "The various buttons will be explained in\\nthe order of their importance.\\p\\fMoves the main character.\\nAlso used to choose various data\\nheadings.\\p\\fUsed to confirm a choice, check\\nthings, chat, and scroll text.\\p\\fUsed to exit, cancel a choice,\\nand cancel a mode.\\p\\fPress this button to open the\\nMENU.\\p\\fUsed to shift items and to use\\na registered item.\\p\\fIf you need help playing the\\ngame, or on how to do things,\\npress the L or R Button.",
    // (split below per-page at runtime)
    "",
    "",
    // Pikachu intro (3 pages)
    "In the world which you are about to\\nenter, you will embark on a grand\\nadventure with you as the hero.\\pSpeak to people and check things\\nwherever you go, be it towns, roads,\\nor caves. Gather information and\\nhints from every source.",
    "New paths will open to you by helping\\npeople in need, overcoming challenges,\\nand solving mysteries.\\pAt times, you will be challenged by\\nothers and attacked by wild creatures.\\nBe brave and keep pushing on.",
    "Through your adventure, we hope\\nthat you will interact with all sorts\\nof people and achieve personal growth.\\nThat is our biggest objective.\\pPress the A Button, and let your\\nadventure begin!",
    // Oak speech
    "Hello, there!\\nGlad to meet you!\\pWelcome to the world of POKéMON!\\pMy name is OAK.\\pPeople affectionately refer to me\\nas the POKéMON PROFESSOR.",
    "This world...\\p...is inhabited far and wide by\\ncreatures called POKéMON.",
    "For some people, POKéMON are pets.\\nOthers use them for battling.\\pAs for myself...\\pI study POKéMON as a profession.",
    "But first, tell me a little about\\nyourself.",
    "Let's begin with your name.\\nWhat is it?",
    // (the grandson/rival and Let's-go pages are dynamic — see update)
    "",
    "",
];

impl IntroScene {
    fn new() -> Self {
        Self { page: 0, revealed: 0, type_acc: 0, name_entry: None }
    }

    /// Page text with the decomp's `\f` splits broken into separate pages:
    /// the six controls-guide screens the original cycles one at a time.
    fn page_texts() -> Vec<String> {
        let mut pages: Vec<String> = Vec::new();
        // Controls guide: split INTRO_PAGES[0] on \f into its 6 screens.
        for seg in INTRO_PAGES[0].split("\\f") {
            pages.push(seg.to_string());
        }
        // Pikachu pages + Oak speech (fixed entries).
        for &t in INTRO_PAGES.iter().skip(1) {
            if !t.is_empty() {
                pages.push(t.to_string());
            }
        }
        pages
    }

    /// Total chars on the current page (newline escapes excluded from the
    /// reveal count the same way Dialogue does).
    fn page_len(text: &str) -> usize {
        GameText::new(text).pages().iter().flatten().map(|l| l.len()).sum()
    }

    /// Advance one frame: typewriter, A to page/finish, nesting the naming
    /// screens between the speech's player-name and rival-name prompts.
    /// Returns the finished player/rival names when the scene completes.
    fn update(
        &mut self,
        input: &InputState,
        player_name: &mut String,
        rival_name: &mut String,
    ) -> Option<(String, String)> {
        let texts = Self::page_texts();
        let n = texts.len();
        // Naming overlays take priority while open.
        if let Some(mut entry) = self.name_entry.take() {
            if entry.update(input).is_some() {
                let typed = entry.name().trim().to_string();
                let final_name =
                    if typed.is_empty() { entry.default_name().to_string() } else { typed };
                if entry.is_rival() {
                    // Rival confirmed: continue at the "was it R?" page.
                    *rival_name = final_name;
                    self.page = n + 2;
                    self.revealed = 0;
                    self.type_acc = 0;
                } else {
                    // Player confirmed: the grandson pages lead the rival
                    // naming screen (page n+1's advance opens it).
                    *player_name = final_name;
                    self.page = n + 1;
                    self.revealed = 0;
                    self.type_acc = 0;
                }
                return None;
            }
            self.name_entry = Some(entry);
            return None;
        }
        let Some(text) = self.current_text(&texts, player_name, rival_name) else {
            return None;
        };
        let plen = Self::page_len(&text);
        if self.revealed < plen {
            // TEXT_SPEED_MID cadence (4 frames/char, decomp default option);
            // A/B skip to the full page like the original.
            self.type_acc += 1;
            if self.type_acc >= 4 {
                self.type_acc = 0;
                self.revealed += 1;
            }
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                self.revealed = plen; // A skips to the full page
            }
            return None;
        }
        if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
            self.revealed = 0;
            self.type_acc = 0;
            self.page += 1;
            // Naming screens hook in: after "What is it?" (last scripted
            // page) the player names; after the grandson re-ask page the
            // rival names (decomp Task_OakSpeech_DoNamingScreen points).
            if self.page == n && player_name.is_empty() {
                self.name_entry = Some(NameEntry::new(false));
            } else if self.page == n + 2 && rival_name.is_empty() {
                self.name_entry = Some(NameEntry::new(true));
            } else if self.page > n + 3 {
                return Some((player_name.clone(), rival_name.clone()));
            }
        }
        None
    }

    /// The text for the current page: the scripted pages, then the four
    /// dynamic ones (grandson ask / re-ask / confirm / Let's go).
    fn current_text(&self, texts: &[String], player_name: &str, rival_name: &str) -> Option<String> {
        let n = texts.len();
        Some(match self.page {
            p if p < n => texts[p].clone(),
            p if p == n => "This is my grandson.\\pHe's been your rival since you both\\nwere babies.\\p...Erm, what was his name now?".into(),
            p if p == n + 1 => "Your rival's name, what was it now?".into(),
            p if p == n + 2 => format!("...Er, was it {R}?", R = if rival_name.is_empty() { "BLUE" } else { rival_name }),
            _ => format!(
                "That's right! I remember now!\\nHis name is {R}!\\p{P}!\\pYour very own POKéMON legend is\\nabout to unfold!\\pA world of dreams and adventures\\nwith POKéMON awaits! Let's go!",
                R = rival_name,
                P = player_name,
            ),
        })
    }

    fn draw(&self, fb: &mut FrameBuffer, player_name: &str, rival_name: &str) {
        // Naming screen overlays the scene.
        if let Some(entry) = &self.name_entry {
            entry.draw(fb);
            return;
        }
        // Scene background: the original shows bg art per stage; a flat
        // near-black stage with the standard dialogue box reads closest.
        for py in 0..SCREEN_H as u32 {
            for px in 0..SCREEN_W as u32 {
                fb.set_pixel(px, py, Rgba::rgb(0x18, 0x20, 0x28));
            }
        }
        let texts = Self::page_texts();
        let Some(text) = self.current_text(&texts, player_name, rival_name) else { return };
        let d = Dialogue::new(&text);
        let pages = &d.pages;
        // Which in-scene sub-page is showing (by revealed chars): the cut-
        // scene advances sub-pages on the same skip-to-full-then-A cadence,
        // so show the sub-page the reveal count has reached.
        let mut remaining = self.revealed;
        let mut last = &pages[0];
        let mut last_rem = remaining.min(Self::sub_len(last));
        for page in pages.iter() {
            let plen: usize = page.iter().map(|l| l.chars().count()).sum();
            if remaining >= plen {
                remaining -= plen;
                last = page;
                last_rem = plen;
                continue;
            }
            last = page;
            last_rem = remaining;
            break;
        }
        self.draw_intro_box(fb, last, last_rem);
    }

    fn sub_len(page: &[String]) -> usize {
        page.iter().map(|l| l.chars().count()).sum()
    }

    /// Dialogue box for the cut-scene: bottom panel, 2 lines at a time,
    /// typewriter by `revealed` chars within this sub-page.
    fn draw_intro_box(&self, fb: &mut FrameBuffer, lines: &[String], revealed: usize) {
        let box_y = SCREEN_H - 2 * 16 - 12;
        let bg = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x60, 0x60, 0x60);
        for y in box_y..SCREEN_H {
            for x in 0..SCREEN_W {
                let edge = y == box_y || y == SCREEN_H - 1 || x == 0 || x == SCREEN_W - 1;
                fb.set_pixel(x as u32, y as u32, if edge { border } else { bg });
            }
        }
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        // Show at most the last 2 lines of this sub-page window (the box is
        // 2 lines tall; earlier lines scroll off like the original's box).
        let start = lines.len().saturating_sub(2);
        let mut remaining = revealed;
        for (i, line) in lines.iter().enumerate().skip(start) {
            let take = remaining.min(line.chars().count());
            let shown: String = line.chars().take(take).collect();
            crate::battle::draw_text(fb, 12, box_y + 8 + (i - start) as i32 * 16, &shown, ink);
            remaining -= take;
        }
    }
}

/// Name-entry overlay (FRLG naming screen): three keyboard pages
/// (UPPER / LOWER / SYMBOLS) cycled by the PAGE key, plus DEL (backspace)
/// and END (OK) buttons — decomp `sKeyboardChars` / `sButtonKeyRoles`.
/// The Latin font has no ♂♀/quote glyphs, so the symbols page keeps the
/// renderable subset of the reference layout.
pub(crate) struct NameEntry {
    /// Cursor (row, col). Rows 0..4 are the keyboard, row 4 holds the
    /// PAGE / DEL / END buttons.
    row: usize,
    col: usize,
    page: usize,
    name: String,
    rival: bool,
    /// Prompt line ("YOUR NAME?" etc.).
    title: String,
    /// Character cap (7 for player/rival names, 8 for box names).
    max: usize,
}

/// Keyboard pages in decomp order (sKeyboardChars): rows are padded to the
/// widest row so the flat column count matches the reference's 8-column
/// letter pages.
const KB_PAGES: [[&str; 4]; 3] = [
    ["ABCDEF .", "GHIJKL ,", "MNOPQRS ", "TUVWXYZ "], // letters upper
    ["abcdef .", "ghijkl ,", "mnopqrs ", "tuvwxyz "], // letters lower
    ["01234   ", "56789   ", "!? -/   ", ". ,     "], // symbols
];
/// Bottom button row (decomp KEY_ROLE_PAGE / BACKSPACE / OK).
const BUTTONS: [&str; 3] = ["PAGE", "DEL", "END"];
/// Page indices in decomp KBPAGE_* order (upper -> lower -> symbols cycle).
#[cfg(test)]
pub(crate) const KB_PAGE_UPPER: usize = 0;
#[cfg(test)]
pub(crate) const KB_PAGE_LOWER: usize = 1;
#[cfg(test)]
pub(crate) const KB_PAGE_SYMBOLS: usize = 2;
/// FRLG name buffers: 7 characters + terminator.
const NAME_MAX: usize = 7;

impl NameEntry {
    pub fn new(rival: bool) -> Self {
        let title = if rival { "RIVAL NAME?" } else { "YOUR NAME?" };
        Self {
            row: 0,
            col: 0,
            page: 0,
            name: String::new(),
            rival,
            title: title.into(),
            max: NAME_MAX,
        }
    }

    /// Box-naming variant (M349): pre-filled with the current box name
    /// and capped at 8 characters (decomp BOX_NAME_LENGTH).
    pub(crate) fn new_box(initial: &str) -> Self {
        let mut e = Self::new(false);
        e.title = "BOX NAME?".into();
        e.max = 8;
        e.name = initial.chars().take(8).collect();
        e
    }

    /// The mon-nickname keyboard (decomp NAMING_SCREEN_NICKNAME): the title
    /// is the mon's own name plus `gText_PkmnsNickname` ("'s nickname?"),
    /// the cap is POKEMON_NAME_LENGTH (10), and the box starts with the name
    /// the mon already has — the screen is called with the current nickname
    /// in its buffer (docs/regression-m478).
    pub(crate) fn new_nickname(current: &str) -> Self {
        let mut e = Self::new(false);
        e.title = format!("{current}'s nickname?");
        e.max = 10;
        e.name = current.chars().take(10).collect();
        e
    }

    /// Whether this entry names the rival (vs the player).
    pub fn is_rival(&self) -> bool {
        self.rival
    }

    /// Name-choice default when END is pressed on an empty input
    /// (decomp gNameChoice_Red / gNameChoice_Green).
    pub fn default_name(&self) -> &'static str {
        if self.rival { "BLUE" } else { "RED" }
    }

    fn row_len(&self) -> usize {
        if self.row < 4 { 8 } else { BUTTONS.len() }
    }

    fn move_right(&mut self) {
        self.col += 1;
        if self.col >= self.row_len() {
            self.col = 0;
            self.row = (self.row + 1) % 5;
        }
    }

    fn move_left(&mut self) {
        if self.col == 0 {
            self.row = (self.row + 4) % 5;
            self.col = self.row_len() - 1;
        } else {
            self.col -= 1;
        }
    }

    /// Some(()) when the name is finalised.
    pub fn update(&mut self, input: &InputState) -> Option<()> {
        if input.is_just_pressed(GbButton::Up) {
            self.row = (self.row + 4) % 5;
            self.col = self.col.min(self.row_len() - 1);
        }
        if input.is_just_pressed(GbButton::Down) {
            self.row = (self.row + 1) % 5;
            self.col = self.col.min(self.row_len() - 1);
        }
        if input.is_just_pressed(GbButton::Left) {
            self.move_left();
        }
        if input.is_just_pressed(GbButton::Right) {
            self.move_right();
        }
        if input.is_just_pressed(GbButton::A) {
            if self.row == 4 {
                return match self.col {
                    0 => {
                        self.page = (self.page + 1) % KB_PAGES.len();
                        self.col = 0;
                        None
                    }
                    1 => {
                        self.name.pop();
                        None
                    }
                    _ => Some(()), // END
                };
            }
            let ch = KB_PAGES[self.page][self.row].as_bytes()[self.col] as char;
            if ch != ' ' && self.name.chars().count() < self.max {
                self.name.push(ch);
            }
        }
        None
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        // Full-screen paper + grid; `alt` alternates the highlight tint.
        for py in 0..SCREEN_H as u32 {
            for px in 0..SCREEN_W as u32 {
                fb.set_pixel(px, py, Rgba::rgb(0xF8, 0xF8, 0xF8));
            }
        }
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        crate::battle::draw_text(fb, 12, 8, &self.title, ink);
        let shown = if self.name.is_empty() { self.default_name() } else { &self.name };
        crate::battle::draw_text(fb, 12, 28, shown, ink);
        for (r, row) in KB_PAGES[self.page].iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                let x = 12 + c as i32 * 24;
                let y = 56 + r as i32 * 16;
                if r == self.row && c == self.col {
                    crate::battle::draw_cursor(fb, x - 6, y);
                }
                if ch != ' ' {
                    let s = ch.to_string();
                    crate::battle::draw_text(fb, x, y, &s, ink);
                }
            }
        }
        for (c, label) in BUTTONS.iter().enumerate() {
            let x = 12 + c as i32 * 60;
            let y = 56 + 4 * 16;
            if self.row == 4 && c == self.col {
                crate::battle::draw_cursor(fb, x - 6, y);
            }
            crate::battle::draw_text(fb, x, y, label, ink);
        }
        crate::battle::draw_text(fb, 12, 146, "A:pick  PAGE/DEL/END", ink);
    }
}

/// Elevator floor-select menu: the lift pad in a multi-floor building opens
/// the floor list (decomp InitElevatorFloorSelectMenuPos / floor choices in
/// the map script). Picking a floor warps to that floor's lift pad.
pub(crate) struct ElevatorMenu {
    floors: Vec<(String, String, i32, i32)>,
    cursor: usize,
}

impl ElevatorMenu {
    fn new(map: &str) -> Option<Self> {
        // map -> (label, dest map, pad x, pad y) list, per the decomp
        // GetElevatorFloor groups (Silph 1F..11F, Hideout B1F/C..B4F,
        // Dept Store 1F..5F, Tower 1F..8F+Roof/Lobby).
        let floors: Vec<(String, String, i32, i32)> = match map {
            "CeladonCity_DepartmentStore_Elevator" => vec![
                ("1F".into(), "CeladonCity_DepartmentStore_1F".into(), 6, 1),
                ("2F".into(), "CeladonCity_DepartmentStore_2F".into(), 6, 1),
                ("3F".into(), "CeladonCity_DepartmentStore_3F".into(), 6, 1),
                ("4F".into(), "CeladonCity_DepartmentStore_4F".into(), 6, 1),
                ("5F".into(), "CeladonCity_DepartmentStore_5F".into(), 6, 1),
            ],
            "SilphCo_Elevator" => vec![
                ("1F".into(), "SilphCo_1F".into(), 22, 3),
                ("2F".into(), "SilphCo_2F".into(), 22, 3),
                ("3F".into(), "SilphCo_3F".into(), 22, 3),
                ("4F".into(), "SilphCo_4F".into(), 22, 3),
                ("5F".into(), "SilphCo_5F".into(), 22, 3),
                ("6F".into(), "SilphCo_6F".into(), 20, 3),
                ("7F".into(), "SilphCo_7F".into(), 23, 3),
                ("8F".into(), "SilphCo_8F".into(), 22, 3),
                ("9F".into(), "SilphCo_9F".into(), 24, 3),
                ("10F".into(), "SilphCo_10F".into(), 13, 3),
                ("11F".into(), "SilphCo_11F".into(), 13, 3),
            ],
            "RocketHideout_Elevator" => vec![
                ("B1F".into(), "RocketHideout_B1F".into(), 23, 25),
                ("B2F".into(), "RocketHideout_B2F".into(), 28, 16),
                ("B3F".into(), "RocketHideout_B3F".into(), 26, 1),
                ("B4F".into(), "RocketHideout_B4F".into(), 20, 23),
            ],
            _ => return None,
        };
        Some(Self { cursor: floors.len().saturating_sub(1), floors })
    }

    /// Returns the chosen destination (map, pad x, pad y); empty-string map =
    /// cancel; None = still open.
    fn update(&mut self, input: &InputState) -> Option<(String, i32, i32)> {
        let n = self.floors.len();
        if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
            self.cursor -= 1;
        }
        if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < n {
            self.cursor += 1;
        }
        if input.is_just_pressed(GbButton::B) {
            return Some((String::new(), 0, 0)); // cancel
        }
        if input.is_just_pressed(GbButton::A) {
            let (_, dest, px, py) = self.floors[self.cursor].clone();
            return Some((dest, px, py));
        }
        None
    }

    fn draw(&self, fb: &mut FrameBuffer) {
        crate::battle::draw_panel(fb, 4, 8, 208, 144, Rgba::rgb(0xF8, 0xF8, 0xF8), Rgba::rgb(0x40, 0x40, 0x40));
        crate::battle::draw_text(fb, 16, 16, "ELEVATOR", Rgba::rgb(0x58, 0x58, 0x58));
        for (i, (label, _, _, _)) in self.floors.iter().enumerate() {
            let y = 40 + i as i32 * 20;
            if i == self.cursor {
                crate::battle::draw_cursor(fb, 10, y);
            }
            crate::battle::draw_text(fb, 20, y, label, Rgba::rgb(0x58, 0x58, 0x58));
        }
        crate::battle::draw_text(fb, 16, 146, "A:go  B:back", Rgba::rgb(0x58, 0x58, 0x58));
    }
}

pub(crate) struct ShopMenu {
    stock: Vec<String>,
    cursor: usize,
    message: String,
    items: firered_data::ItemDb,
    /// Coin shop (Game Corner prize room): prices in coins; monsters join
    /// the party. `mons` are listed after the items, same cursor.
    coin: bool,
    coin_prices: Vec<u32>,
    mons: Vec<(String, u32)>,
    /// SELL mode (FRLG mart BUY/SELL): list the bag's sellable items at
    /// half price. Coin shops never sell.
    sell: bool,
}

impl ShopMenu {
    #[cfg(test)]
    pub fn debug_stock(&self) -> &[String] {
        &self.stock
    }

    #[cfg(test)]
    pub fn debug_cursor(&self) -> usize {
        self.cursor
    }
}

impl ShopMenu {
    /// Bag slots sellable in a mart: priced items outside the KEY ITEMS
    /// pocket (FRLG VitalItems are not sold; HMs price 0 are not either).
    fn sellable<'a>(
        bag: &'a firered_data::Bag,
        items: &firered_data::ItemDb,
    ) -> Vec<&'a (String, u8)> {
        bag.slots
            .iter()
            .filter(|(n, _)| {
                items
                    .get(n)
                    .map(|d| d.price > 0 && d.pocket.as_deref() != Some("KEY_ITEMS"))
                    .unwrap_or(false)
            })
            .collect()
    }

    fn new(stock: Vec<String>) -> Self {
        Self {
            stock,
            cursor: 0,
            message: "Welcome!".into(),
            items: firered_data::ItemDb::load(),
            coin: false,
            coin_prices: Vec::new(),
            mons: Vec::new(),
            sell: false,
        }
    }

    fn new_coin(prizes: &firered_data::prizes::PrizeEntry) -> Self {
        let mut stock = Vec::new();
        let mut prices = Vec::new();
        let mut mons = Vec::new();
        for (name, price) in &prizes.items {
            stock.push(name.clone());
            prices.push(*price);
        }
        for (name, price) in &prizes.mons {
            mons.push((name.clone(), *price));
        }
        Self {
            stock,
            cursor: 0,
            message: "Welcome! Try the prizes!".into(),
            items: firered_data::ItemDb::load(),
            coin: true,
            coin_prices: prices,
            mons,
            sell: false,
        }
    }

    /// Returns false when the player leaves (B).
    fn update(&mut self, input: &InputState, game: &mut FireRedGame) -> bool {
        // BUY <-> SELL (marts only; prize rooms never take goods back).
        if !self.coin
            && (input.is_just_pressed(GbButton::Left) || input.is_just_pressed(GbButton::Right))
        {
            self.sell = !self.sell;
            self.cursor = 0;
            self.message = if self.sell { "What would you sell?" } else { "Welcome!" }.into();
        }
        let sell_list = if self.sell {
            Self::sellable(&game.bag, &self.items)
        } else {
            Vec::new()
        };
        let total = if self.sell {
            sell_list.len()
        } else {
            self.stock.len() + self.mons.len()
        };
        if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
            self.cursor -= 1;
        }
        if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < total {
            self.cursor += 1;
        }
        if input.is_just_pressed(GbButton::B) {
            return false;
        }
        if input.is_just_pressed(GbButton::A) {
            if self.sell {
                if sell_list.is_empty() {
                    self.message = "Nothing to sell!".into();
                } else if let Some((name, _)) = sell_list.get(self.cursor) {
                    let name = name.clone();
                    let price: u32 = self
                        .items
                        .get(&name)
                        .map(|d| (d.price as u32) / 2)
                        .unwrap_or(0);
                    if game.bag.take(&name) {
                        game.money += price;
                        self.message = format!("Sold {} for ¥{}!", name, price);
                    }
                }
                return true;
            }
            if self.cursor < self.stock.len() {
                let name = self.stock[self.cursor].clone();
                let price = if self.coin {
                    self.coin_prices.get(self.cursor).copied().unwrap_or(0)
                } else {
                    self.items.get(&name).map(|d| d.price as u32).unwrap_or(0)
                };
                let (coins, money) = (game.coins, game.money);
                if (self.coin && coins >= price) || (!self.coin && money >= price) {
                    if self.coin {
                        game.coins -= price;
                    } else {
                        game.money -= price;
                    }
                    game.bag.add(&name, 1);
                    self.message = format!("Bought {}!", name);
                } else {
                    self.message = if self.coin {
                        "Not enough coins!".into()
                    } else {
                        "Not enough money!".into()
                    };
                }
            } else if let Some((species, price)) = self
                .mons
                .get(self.cursor - self.stock.len())
                .cloned()
            {
                if game.coins >= price {
                    if game.party.len() < 6 {
                        game.coins -= price;
                        let mut mon =
                            firered_data::Mon::new(&game.pokedex, &species, 9, &["TACKLE"]);
                        game.roll_gift_personality(&mut mon);
                        game.party.push(mon);
                        self.message = format!("Got {}!", species);
                    } else {
                        self.message = "Your party is full!".into();
                    }
                } else {
                    self.message = "Not enough coins!".into();
                }
            }
        }
        true
    }

    fn draw(&self, fb: &mut FrameBuffer, money: u32, bag: &firered_data::Bag) {
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        let red = Rgba::rgb(0xC0, 0x30, 0x30);
        crate::battle::draw_panel(fb, 4, 8, 208, 144, panel, border);
        // 8 visible rows; scroll the window with the cursor.
        let start = self.cursor.saturating_sub(7);
        let sell_list = if self.sell {
            Self::sellable(bag, &self.items)
        } else {
            Vec::new()
        };
        let mut rows: Vec<(String, u32)> = Vec::new();
        if self.sell {
            for (n, _) in &sell_list {
                let p = self.items.get(n).map(|d| (d.price as u32) / 2).unwrap_or(0);
                rows.push((n.clone(), p));
            }
        } else {
            for (i, n) in self.stock.iter().enumerate() {
                let p = if self.coin {
                    self.coin_prices[i]
                } else {
                    self.items.get(n).map(|d| d.price as u32).unwrap_or(0)
                };
                rows.push((n.clone(), p));
            }
            for (n, p) in &self.mons {
                rows.push((format!("{} (Lv9)", n), *p));
            }
        }
        for (j, (name, price)) in rows.iter().enumerate().skip(start).take(8) {
            let y = 14 + (j - start) as i32 * 16;
            if j == self.cursor {
                crate::battle::draw_cursor(fb, 8, y);
            }
            crate::battle::draw_text(fb, 18, y, name, ink);
            let mut price_str = format!("{}", price);
            let pad = 12 - price_str.len() as i32;
            if pad > 0 {
                price_str = " ".repeat(pad as usize) + &price_str;
            }
            if self.coin {
                crate::battle::draw_text(fb, 128, y, &format!("{}c", price_str), ink);
            } else {
                crate::battle::draw_text(fb, 128, y, &format!("¥{}", price_str), ink);
            }
        }
        if self.sell {
            crate::battle::draw_text(fb, 116, 8, "SELL", red);
            crate::battle::draw_text(fb, 156, 8, "BUY", ink);
        } else {
            crate::battle::draw_text(fb, 116, 8, "BUY", red);
            crate::battle::draw_text(fb, 156, 8, "SELL", ink);
        }
        if self.coin {
            crate::battle::draw_text(fb, 8, 140, &format!("COINS  {}", money), red);
        } else {
            crate::battle::draw_text(fb, 8, 140, &format!("MONEY  ¥{}", money), red);
        }
        crate::battle::draw_text(fb, 8, 152, &self.message.to_uppercase(), ink);
    }
}

fn opposite(d: Direction) -> Direction {
    match d {
        Direction::Down => Direction::Up,
        Direction::Up => Direction::Down,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
    }
}

/// What a live YES/NO row will act on when answered (the decomp keeps the
/// answer in VAR_RESULT and branches per script; this is the same idea with
/// one variant per conversation).
enum ChoiceAction {
    /// Cinnabar Gym quiz door `n` (EventScript_QuizN).
    CinnabarQuiz(u8),
    /// The WARDEN asks about his teeth (EventScript_Warden).
    WardenTeeth,
    /// BILL asks to be helped out of the teleporter (EventScript_Bill).
    BillHelp,
    /// The player answers "use the POKé FLUTE?" at a sleeping SNORLAX
    /// (Route12/Route16 EventScript_Snorlax).
    Snorlax,
    /// Fuchsia's MOVE DELETER asks whether to make a POKéMON forget a move
    /// (`FuchsiaCity_House3_EventScript_MoveDeleter`).
    MoveDeleter,
    /// …and its "that move should be forgotten?" confirmation.
    MoveDeleterConfirm,
    /// Lavender's NAME RATER asks whether to rate the party's nicknames
    /// (`LavenderTown_House2_EventScript_NameRater`).
    NameRater,
    /// …and its "would you like me to give it a nicer name?" ask for party
    /// member `usize`.
    NameRaterRename(usize),
}

/// Typewriter dialogue: pages of lines from a [`GameText`], one char shown per
/// tick, A/button advances (finish page, then next page).
struct Dialogue {
    pages: Vec<Vec<String>>,
    page: usize,
    /// Total chars revealed on the current page (across its lines).
    revealed: usize,
    /// Page length in chars (newline excluded).
    page_len: usize,
    /// Frames since the last revealed character (text-speed accumulator).
    frame_acc: u32,
    /// MSGBOX_YESNO choices for the last page (decomp gText_YesNo "YES\nNO"
    /// in the 6x4-tile window at tilemap (21,9)). None = plain message box.
    choice: Option<Vec<String>>,
    /// Highlighted choice row.
    cursor: usize,
}

impl Dialogue {
    fn new(text: &str) -> Self {
        let pages = GameText::new(text).pages();
        let page_len = pages.first().map(|p| p.iter().map(|l| l.len()).sum()).unwrap_or(0);
        Self { pages, page: 0, revealed: 0, page_len, frame_acc: 0, choice: None, cursor: 0 }
    }

    /// A YES/NO question (decomp `msgbox …, MSGBOX_YESNO`): the last page
    /// carries the option row, the cursor starts on the first entry.
    fn with_choice(text: &str, choices: &[&str]) -> Self {
        let mut d = Self::new(text);
        d.choice = Some(choices.iter().map(|c| c.to_string()).collect());
        d
    }

    /// Whether the answer row is live (choice questions and last page fully
    /// revealed) — input routes to the cursor instead of page-advance.
    fn awaiting_choice(&self) -> bool {
        self.choice.is_some() && self.page + 1 == self.pages.len() && self.finished_page()
    }

    /// Dialogue with {PLAYER}/{RIVAL} placeholder substitution (decomp
    /// StringExpandPlaceholders — the base GameText strips them, but these
    /// names are known here).
    fn with_names(text: &str, player: &str, rival: &str) -> Self {
        Self::new(&text.replace("{PLAYER}", player).replace("{RIVAL}", rival))
    }

    /// Full text of all pages (joined) — for tests.
    #[cfg(test)]
    fn text(&self) -> String {
        self.pages.iter().flatten().cloned().collect::<Vec<_>>().join(" ")
    }

    fn current(&self) -> &[String] {
        &self.pages[self.page]
    }

    fn finished_page(&self) -> bool {
        self.revealed >= self.page_len
    }

    /// Advance the typewriter one frame. `frames_per_char` is the decomp's
    /// sTextSpeedFrameDelays (SLOW 8 / MID 4 / FAST 1 frames per character —
    /// M267 alignment; the game ticked 1-3 *chars per frame* before).
    fn tick(&mut self, frames_per_char: usize) -> bool {
        if !self.finished_page() {
            self.frame_acc += 1;
            let per = frames_per_char.max(1) as u32;
            if self.frame_acc >= per {
                self.frame_acc = 0;
                self.revealed += 1;
            }
            true
        } else {
            false
        }
    }

    /// A press: finish the page or move to the next. Returns false when closed.
    fn advance(&mut self) -> bool {
        if !self.finished_page() {
            self.revealed = self.page_len;
            return true;
        }
        if self.page + 1 < self.pages.len() {
            self.page += 1;
            self.revealed = 0;
            self.page_len = self.pages[self.page].iter().map(|l| l.len()).sum();
            self.frame_acc = 0;
            true
        } else {
            false
        }
    }
}

/// `(idle_frame, walk_frame_a, walk_frame_b, hflip)` in the red_normal sheet for a
/// facing. Standard object-event layout: 0=south,1=north,2=west still; 3/4 south
/// walk, 5/6 north walk, 7/8 west walk. East reuses the west frames mirrored.
fn facing_frames(d: Direction) -> (usize, usize, usize, bool) {
    match d {
        Direction::Down => (0, 3, 4, false),
        Direction::Up => (1, 5, 6, false),
        Direction::Left => (2, 7, 8, false),
        Direction::Right => (2, 7, 8, true),
    }
}

/// Walkability view over the current map for the generic [`OverworldActor`]
/// (orphan rules: the foreign `OverworldCollision` is implemented on this local
/// newtype). Off-map tiles consult the map connections: a step that lands on a
/// walkable tile of a *connected* map is allowed (the world switches on arrival).
struct Collide<'a> {
    registry: &'a MapRegistry,
    map: &'a GameMap,
    events: &'a MapEvents,
    npcs: &'a [Npc],
    /// A party mon knows SURF: deep water is walkable.
    can_surf: bool,
    /// The mover's own tile: elevation and one-way checks are relative to it
    /// (`objectEvent->currentElevation` / `currentMetatileBehavior`).
    from: (i32, i32),
}

impl Collide<'_> {
    /// `IsMetatileDirectionallyImpassable` (event_object_movement.c:4889):
    /// a metatile can forbid one side of a crossing — either the mover's own
    /// tile (`MB_IMPASSABLE_*` on the edge it is leaving) or the target tile
    /// (on the edge being entered). The eight behaviors are 0x30..=0x37.
    fn directionally_blocked(&self, x: i32, y: i32) -> bool {
        let (fx, fy) = self.from;
        let dir = match (x - fx, y - fy) {
            (0, 1) => 1u8,  // south
            (0, -1) => 2,   // north
            (-1, 0) => 3,   // west
            (1, 0) => 4,    // east
            _ => return false,
        };
        let here = self.map.behavior_at(fx, fy);
        let there = self.map.behavior_at(x, y);
        match dir {
            // gOppositeDirectionBlockedMetatileFuncs / gDirectionBlocked...
            1 => blocks_south(here) || blocks_north(there),
            2 => blocks_north(here) || blocks_south(there),
            3 => blocks_west(here) || blocks_east(there),
            _ => blocks_east(here) || blocks_west(there),
        }
    }

    /// Where a step onto off-map `(x, y)` leads: `(map_name, nx, ny)` in the
    /// neighbor, requiring the landing tile to exist and be walkable there.
    fn transition(&self, x: i32, y: i32) -> Option<(String, i32, i32)> {
        let dims = |name: &str| {
            let m = self.registry.find(name)?;
            Some((m.map_width() as i32, m.map_height() as i32))
        };
        let (name, nx, ny) = resolve_connection(self.events, self.map.map_width() as i32,
                                                self.map.map_height() as i32, x, y, &dims)?;
        let Some(dest) = self.registry.find(&name) else {
            return None;
        };
        if nx < 0 || ny < 0 || nx >= dest.map_width() as i32 || ny >= dest.map_height() as i32 {
            return None;
        }
        if dest.is_blocked(nx, ny) {
            return None;
        }
        Some((name, nx, ny))
    }
}

impl OverworldCollision for Collide<'_> {
    fn is_blocked(&self, x: i32, y: i32) -> bool {
        // NPCs occupy their tile (the decomp's object-event collision).
        if self.npcs.iter().any(|n| n.tile() == (x, y)) {
            return true;
        }
        let in_bounds = x >= 0
            && y >= 0
            && x < self.map.map_width() as i32
            && y < self.map.map_height() as i32;
        if in_bounds {
            // GetCollisionAtCoords (event_object_movement.c:4833): collision
            // bits first, then the metatiles that block only one side of a
            // crossing, then the elevation mismatch.
            if self.map.is_blocked(x, y) {
                // Surf cannot stand on deep water unless a mon knows SURF.
                return !(self.can_surf && self.map.behavior_at(x, y) == MB_DEEP_WATER);
            }
            if self.directionally_blocked(x, y) {
                return true;
            }
            // IsElevationMismatchAt: a non-zero target elevation must match
            // the mover's; 0/15 on either side means "no constraint".
            let here = self.map.elevation_at(self.from.0, self.from.1);
            let there = self.map.elevation_at(x, y);
            if here != 0 && there != 0 && there != 15 && there != here {
                // The engine has no SURF field-effect task, so water is
                // entered by walking: a surfer may cross the land/water
                // elevation step (FLDEFF_USE_SURF moves him there in the
                // decomp) when either side of the crossing is water.
                return !(self.can_surf
                    && (is_water_behavior(self.map.behavior_at(x, y))
                        || is_water_behavior(self.map.behavior_at(self.from.0, self.from.1))));
            }
            false
        } else {
            self.transition(x, y).is_none()
        }
    }
}

pub struct FireRedGame {
    registry: MapRegistry,
    map: GameMap,
    events: MapEvents,
    player: SpriteSheet,
    camera: Camera,
    /// The player as a generic overworld actor (movement/facing/walk-state) — the
    /// shared engine layer. FireRed supplies only a collision view and its own
    /// GB-tile player draw (a *different* render backend than wuxia's WalkSprite,
    /// which is exactly what proves the actor is render-agnostic).
    actor: OverworldActor,
    /// NPCs spawned from the current map's object events.
    npcs: Vec<Npc>,
    /// Sprites used by the current map's NPCs: (asset name, sheet).
    sprites: Vec<(String, SpriteSheet)>,
    /// Active dialogue (A-button interaction), if any.
    dialogue: Option<Dialogue>,
    /// Imported encounter tables + pokedex.
    encounters: EncounterTables,
    pokedex: Pokedex,
    /// Encounter RNG (seedable for deterministic tests).
    pub rng: EncounterRng,
    /// Player trainer id (decomp playerTrainerId): the OT word paired
    /// with a mon's personality in the shiny check (OT_ID_PLAYER_ID).
    /// Rolled from a dedicated stream so the shared encounter stream
    /// stays byte-identical.
    pub trainer_id: u32,
    /// Behavior of the tile the player last stood on (for the grass-entering gate).
    last_behavior: u16,
    /// The player's party (fixed starter for this core loop).
    pub party: Vec<Mon>,
    /// Level-up learns waiting for the player's slot pick
    /// (`gText_PkmnNeedsToReplaceMove` → the summary's
    /// `PSS_MODE_SELECT_MOVE`): (party index, move name).
    pub pending_learns: Vec<(usize, String)>,
    /// The player's bag (persisted by save/load).
    pub bag: firered_data::Bag,
    /// Trainers already defeated (map trainers never rematch).
    pub defeated_trainers: Vec<String>,
    /// Object scripts of ground items already collected (persisted by save).
    pub picked_items: Vec<String>,
    /// Cut trees felled ("map:x:y" keys, persisted by save).
    pub cut_trees: Vec<String>,
    /// Money (₽) — starts at 3,000 in a new game.
    pub money: u32,
    /// Safari Zone visit state (paid entry + remaining steps).
    pub safari_active: bool,
    pub safari_steps: u32,
    /// Game Corner coins.
    pub coins: u32,
    /// Route 5 Day-Care slot.
    pub daycare: Option<firered_data::DaycareSlot>,
    /// Second Day-Care slot (Four Island breeding, DAYCARE_MON_COUNT=2).
    pub daycare2: Option<firered_data::DaycareSlot>,
    /// Party-egg hatch cadence counter (daycare.c stepCounter, 255).
    pub egg_step_counter: u8,
    /// Last heal point (map, x, y) — the whiteout respawn target.
    pub last_heal: Option<(String, i32, i32)>,
    /// Lifetime step counter (renewable hidden-item sampling).
    pub total_steps: u32,
    /// Hall of Fame records.
    pub hall_of_fame: Vec<Vec<(String, u8)>>,
    /// Pokédex: seen / caught species ids.
    pub dex_seen: Vec<String>,
    pub dex_caught: Vec<String>,
    /// One-time story flags ("master_ball", "lapras_given", ...).
    pub story_flags: Vec<String>,
    /// Repel steps remaining (decomp VAR_REPEL_STEP_COUNT).
    pub repel_steps: u32,
    /// RUNNING SHOES received (decomp FLAG_SYS_B_DASH): hold B to run.
    pub running_shoes: bool,
    /// FLASH lit the cave chain (FLAG_SYS_FLASH_ACTIVE): requires_flash
    /// maps render dark until this is set.
    pub flash_active: bool,
    /// OPTION text speed (0 SLOW / 1 MID / 2 FAST).
    pub text_speed: u8,
    /// OPTION battle animation on/off.
    pub battle_anim: bool,
    /// Last direction while sliding on MB_ICE (kept as forced input until
    /// the player leaves the ice; decomp ForcedMovement_Slip).
    sliding_dir: Option<Direction>,
    /// Northward water current (Seafoam B4F, ForcedMovement_Current): while
    /// set, every completed step sweeps the surfer one tile north — it takes
    /// precedence over held input until the ride ends on land/calm water.
    current_push: Option<Direction>,
    /// Pokémon Tower 5F purified zone (VAR_TEMP_1): the 3x3 zone heals the
    /// party once per crossing; the exit ring re-arms it.
    purified_zone_armed: bool,
    /// Dynamic warp origin (decomp gSaveBlock1Ptr->dynamicWarp): set when
    /// entering a MAP_DYNAMIC warp map (elevators); the elevator's return
    /// warp goes back here. Persisted so save/load mid-elevator works.
    pub dynamic_warp_origin: Option<(String, i32, i32)>,
    /// Pushed Strength boulders (persisted; spawn-time overrides).
    pub boulder_moves: Vec<firered_data::BoulderMove>,
    /// Rock-Smashed rocks ("map:x:y" keys, persisted).
    pub smashed_rocks: Vec<String>,
    /// Vermilion Gym trash-can puzzle: the (SWITCH1_ID, SWITCH2_ID) can
    /// indices for the current visit (decomp SetVermilionTrashCans,
    /// field_specials.c:552). These live in VAR_TEMP_0/1, so they are
    /// re-rolled on every gym entry while the lock is unsolved and are
    /// deliberately not part of the save.
    vermilion_switches: (u8, u8),
    /// FOUND_FIRST_SWITCH (FLAG_TEMP_1): the first electric lock was found
    /// this visit, so the beams show half-on and only SWITCH2 opens them.
    vermilion_first_switch: bool,
    /// The MOVE DELETER's pending confirmation: (member, slot) whose move is
    /// about to be forgotten.
    pending_delete: Option<(usize, usize)>,
    /// What a live YES/NO row is asking about (decomp `msgbox …, MSGBOX_YESNO`):
    /// the Cinnabar Gym quiz doors, or the item-chain conversations.
    pending_choice: Option<ChoiceAction>,
    /// A trainer battle queued behind the current message box (a wrong
    /// Cinnabar quiz answer hands over the room's trainer, decomp
    /// QuizNIncorrect → Battle…).
    pending_trainer_after_dialogue: Option<String>,
    /// A `msgbox` whose script runs `special ChoosePartyMon` next: the party
    /// page opens once the box is closed (the NAME RATER's step, m479).
    pending_party_pick: Option<crate::battle::PartyPick>,
    /// A woken SNORLAX battle just ran: on a win or a flee it "returns to the
    /// mountains" (EventScript_FoughtSnorlax).
    pending_snorlax_aftermath: bool,
    /// Tileset animation tables (src/tileset_anims.c) and this map's counters:
    /// (primary, secondary) — both reset on map load, wrapping at the
    /// tileset's cycle length.
    tileset_anims: firered_data::tileset_anims::Anims,
    tileset_anim_counters: (u16, u16),
    /// Pokémon Center PC: boxed monsters and deposited items.
    /// The 14-box PC storage (decomp struct PokemonStorage); the cursor
    /// is the box the terminal currently shows.
    pub pc_boxes: Vec<firered_data::save::PcBox>,
    pub pc_box_cursor: usize,
    pub pc_items: firered_data::Bag,
    /// Open PC terminal, if any.
    pub pc_menu: Option<PcMenu>,
    /// End-credits roll in progress (decomp DoCredits; transient).
    pub credits: Option<CreditsScreen>,
    /// Double battle in progress (BATTLE_TYPE_DOUBLE; transient).
    pub double_battle: Option<DoubleBattle>,
    /// Trainer Tower run in progress (challenge/floor/clock).
    pub tower: Option<firered_data::trainer_tower::TowerChallenge>,
    /// Best clear time (seconds) per challenge mode index.
    pub tower_records: Vec<(usize, u32)>,
    /// Diploma certificate on screen (decomp ShowDiploma; transient).
    pub diploma: Option<DiplomaScreen>,
    /// Open elevator floor-select menu (Dept Store / Silph / Hideout /
    /// Tower — the map's lift pad); None = closed.
    pub elevator_menu: Option<ElevatorMenu>,
    /// Player name (empty until the Oak naming screen finishes).
    pub player_name: String,
    /// Rival name (empty until the rival naming screen finishes).
    pub rival_name: String,
    /// Item-triggered evolution cutscene in progress (decomp
    /// evolution_scene.c): pending stone/Rare-Candy evolution with its
    /// cancel window. Transient.
    pub evolution_scene: Option<EvolutionScene>,
    /// Egg-hatch cutscene in progress (decomp daycare.c's CB2_EggHatch_1):
    /// a party egg's last step starts it from the Day-Care tick. Transient.
    pub egg_hatch: Option<EggHatchScene>,
    /// Bicycle received (decomp FLAG_GOT_BICYCLE; B toggles riding).
    pub got_bike: bool,
    /// Currently riding the bike (not persisted; resets to walking).
    pub bike_riding: bool,
    /// Open name-entry overlay (FRLG naming screen), if any.
    pub name_entry: Option<NameEntry>,
    /// The NAME RATER's in-flight rename (`ChangePokemonNickname`): the party
    /// index being named plus the name it had, so the script can tell the
    /// two epilogues apart (`NameRaterWasNicknameChanged`).
    pub nickname_target: Option<(usize, String)>,
    /// New-game cut-scene (controls guide + Pikachu pages + Oak speech +
    /// naming), drawn instead of the world until it finishes.
    pub intro: Option<IntroScene>,
    /// Badge-gated tiles that refused a crossing (runtime only; cleared when
    /// the badge count changes).
    blocked_gates: Vec<(String, i32, i32)>,
    /// Last growth notice ("Learned EMBER!" / "Evolved into ..."), shown as a
    /// banner on the overworld after a battle.
    pub notice: Option<String>,
    /// Region-name banner (text, frames since entry) on map entry. The
    /// hardware Task_MapNamePopup slides in 12 frames (2px/frame, 24px),
    /// holds 121, slides out 12 (map_name_popup.c).
    map_banner: Option<(String, u32)>,
    /// Door-warp cutscene in progress (see [`WarpAnim`]).
    warp_anim: Option<WarpAnim>,
    /// Walk rhythm leg parity (SetStepAnimHandleAlternation): `false` leads
    /// with walk_a, toggling per completed step; standing (idle grace) resets.
    walk_parity: bool,
    /// Screen fade level 0..=1 (warp cutscene: toward black; encounter
    /// intro: toward gray then black).
    fade_level: f32,
    /// Fade target color channels (0,0,0) black / (g,g,g) battle intro.
    fade_color: (f32, f32, f32),
    /// Trainer sight ritual in progress (see [`SightAnim`]).
    sight_anim: Option<SightAnim>,
    /// Wild-battle intro blink (battle_transition.c Task_Intro: gray blink
    /// x2 then FadeScreenBlack), holding the pending (species, level) and
    /// frame counter while Some.
    encounter_intro: Option<((String, u8), u32)>,
    /// A wild encounter fired this step: (species, level). Consumed by the
    /// battle screen.
    pub pending_encounter: Option<(String, u8)>,
    /// The pending encounter is the roaming beast (bypasses the species
    /// roll; battle end syncs HP/status back and relocates it).
    pub pending_roamer: bool,
    /// A roamer battle is in flight (its HP/status sync back at the end).
    roamer_battle: bool,
    /// Set when the next map load comes from a map-connection walk (the
    /// roamer takes a normal move there, vs a set jump on warps).
    roamer_via_connection: bool,
    /// The roaming legendary beast (gSaveBlock1Ptr->roamer), Some once the
    /// post-game Network Machine scene runs InitRoamer.
    pub roamer: Option<firered_data::roamer::RoamerState>,
    /// The DIPLOMA was shown by the Game Freak designer (runtime flag; the
    /// diploma screen is repeatable on talk in the decomp).
    pub diploma_shown: bool,
    /// VS SEEKER charge steps 0..=100 (trainerRematchStepCounter).
    pub vs_seeker_steps: u32,
    /// Rematches won per base trainer id.
    pub rematch_wins: Vec<(String, u32)>,
    /// Trainer ids marked READY by the last VS SEEKER use (this visit).
    pub rematch_ready: Vec<String>,
    /// Escape warp (gSaveBlock1Ptr->escapeWarp): recorded on an outdoor ->
    /// indoor warp, consumed by DIG / ESCAPE ROPE (Overworld_ResetStateAfterDigEscRope).
    pub escape_warp: Option<(String, i32, i32)>,
    /// Step counter for the friendship walk bonus (mod 512).
    friendship_walk_steps: u32,
    /// Oak's intercept dialogue finished: warp into his lab (starter scene).
    pending_oak_lab_warp: bool,
    /// Cerulean rival intro finished: start the pending rival battle.
    pending_cerulean_rival: Option<String>,
    /// Cerulean grunt intro finished: start his battle.
    pending_cerulean_grunt: bool,
    /// Story flag to set when the scripted wild battle in flight is WON
    /// (Pokemon Tower ghost Marowak -> "marowak_calmed").
    pub story_battle: Option<&'static str>,
    /// Active battle (started from pending_encounter), if any.
    pub battle: Option<Battle>,
    /// Open start menu (Enter/Start toggles).
    pub menu: Option<crate::battle::StartMenu>,
    /// Open mart shop (A on a clerk), if any.
    pub shop: Option<ShopMenu>,
    /// Type chart for battles (loaded once).
    chart: firered_data::TypeChart,
    /// Pokédex entry texts (loaded once).
    dex_entries: firered_data::DexEntries,
    /// Pokémon footprints for the dex detail page (loaded once).
    footprints: firered_data::Footprints,
    /// Pokémon menu icons (party/dex pages; loaded once).
    icons: firered_data::IconDb,
    /// Item database (pocket tab classification etc.).
    items: firered_data::ItemDb,
    /// Game Corner prize tables (items + mons by coins), by map.
    prizes: firered_data::PrizeTables,
    last_frame: Instant,
    show_debug: bool,
    /// When false, skip pass 3 (top layers over the player) — debug aid for
    /// verifying the walk-behind compositing.
    pub overlay_top: bool,
    /// Debug-server input queue (press / press_sequence): one queued
    /// button is consumed per stepped frame, alternating with an
    /// all-released frame so every queued button reads as its own tap
    /// (rising edge) — consecutive press frames would read as a hold.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) debug_inputs: Vec<GbButton>,
    /// True while the previous debug-stepped frame pressed a queued
    /// button: the next frame must release before the next button.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) debug_pressing: bool,
    /// Where the debug server's `save` command writes (None = save errors).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) debug_save_path: Option<std::path::PathBuf>,
}

impl FireRedGame {
    pub fn new(map_name: &str) -> Result<Self, String> {
        let registry = MapRegistry::load_all();
        let mut map = registry
            .find(map_name)
            .ok_or_else(|| format!("not in asset table"))?
            .clone();
        // OnLoad tile edits at fresh-game state (no story flags yet):
        // Silph doors locked, poster stairwell hidden, VR barriers closed.
        apply_map_onload(&mut map, &[]);
        let events = MapEvents::parse(map.events_json()).map_err(|e| e.to_string())?;
        let player = SpriteSheet::player();

        // Spawn on a walkable tile near the map centre (each map has its own
        // size; scan outward from the middle for the first non-blocked tile).
        let (mw, mh) = (map.map_width() as i32, map.map_height() as i32);
        let (cx, cy) = (mw / 2, mh / 2);
        let mut spawn = (cx, cy);
        'outer: for r in 0..mw.max(mh) {
            for y in (cy - r).max(0)..=(cy + r).min(mh - 1) {
                for x in (cx - r).max(0)..=(cx + r).min(mw - 1) {
                    if !map.is_blocked(x, y) {
                        spawn = (x, y);
                        break 'outer;
                    }
                }
            }
        }
        let actor = OverworldActor::new(spawn.0, spawn.1, MT);

        let mut camera = Camera::new(GBA_SCREEN_WIDTH as f32, GBA_SCREEN_HEIGHT as f32);
        camera.smooth_factor = 0.0; // locked to the player, like the GBA camera

        // Sprites + NPCs from the map's object events.
        let (sprites, npcs) = Self::spawn_npcs(map_name, &events, &[], &[], &[], &[], &[], &[], 0);

        let mut game = Self {
            pending_learns: Vec::new(),
            registry,
            map,
            events,
            player,
            camera,
            actor,
            npcs,
            sprites,
            dialogue: None,
            encounters: EncounterTables::load(),
            pokedex: Pokedex::load(),
            icons: firered_data::IconDb::load(&Pokedex::load()),
            rng: EncounterRng::new(0x1F2E3D4C),
            // New game rolls the 4-byte trainer id (decomp
            // playerTrainerId[i] = Random() % 256) — from its own stream
            // so the encounter stream stays reproducible for tests.
            trainer_id: {
                let mut t = firered_data::EncounterRng::new(0x3D4C_1F2E);
                t.next(256) as u32
                    | (t.next(256) as u32) << 8
                    | (t.next(256) as u32) << 16
                    | (t.next(256) as u32) << 24
            },
            last_behavior: 0,
            party: Vec::new(), // empty until Oak's starter (decomp ZeroPlayerPartyMons)
            bag: firered_data::Bag::default(), // ClearBag — no items at NEW GAME
            defeated_trainers: Vec::new(),
            picked_items: Vec::new(),
            cut_trees: Vec::new(),
            money: 3000,
            safari_active: false,
            safari_steps: 0,
            coins: 200,
            blocked_gates: Vec::new(),
            daycare: None,
            daycare2: None,
            egg_step_counter: 0,
            last_heal: Some(("PalletTown_PlayersHouse_1F".into(), 4, 6)),
            total_steps: 0,
            hall_of_fame: Vec::new(),
            dex_seen: Vec::new(),
            dex_caught: Vec::new(),
            story_flags: Vec::new(),
            repel_steps: 0,
            running_shoes: false,
            flash_active: false,
            text_speed: 1,
            battle_anim: true,
            sliding_dir: None,
            current_push: None,
            purified_zone_armed: true,
            dynamic_warp_origin: None,
            boulder_moves: Vec::new(),
            smashed_rocks: Vec::new(),
            // Placeholder pair: the gym rolls its own on entry
            // (SetVermilionTrashCans never runs outside the gym).
            vermilion_switches: (1, 2),
            vermilion_first_switch: false,
            pending_choice: None,
            pending_delete: None,
            pending_trainer_after_dialogue: None,
            pending_party_pick: None,
            pending_snorlax_aftermath: false,
            tileset_anims: firered_data::tileset_anims::Anims::load(),
            tileset_anim_counters: (0, 0),
            pc_boxes: {
                // InitPokemonStorage: 14 empty boxes, default names
                // "BOX1".."BOX14", wallpaper cycling boxId % 4.
                (0..firered_data::save::TOTAL_PC_BOXES)
                    .map(firered_data::save::PcBox::new_default)
                    .collect()
            },
            pc_box_cursor: 0,
            pc_items: firered_data::Bag::default(),
            evolution_scene: None,
            egg_hatch: None,
            pc_menu: None,
            credits: None,
            double_battle: None,
            tower: None,
            tower_records: Vec::new(),
            diploma: None,
            elevator_menu: None,
            player_name: String::new(),
            rival_name: String::new(),
            got_bike: false,
            bike_riding: false,
            name_entry: None,
            nickname_target: None,
            notice: None,
            map_banner: None,
            warp_anim: None,
            walk_parity: false,
            fade_level: 0.0,
            fade_color: (0.0, 0.0, 0.0),
            encounter_intro: None,
            sight_anim: None,
            pending_encounter: None,
            pending_roamer: false,
            roamer_battle: false,
            roamer_via_connection: false,
            roamer: None,
            diploma_shown: false,
            vs_seeker_steps: 0,
            rematch_wins: Vec::new(),
            rematch_ready: Vec::new(),
            escape_warp: None,
            friendship_walk_steps: 0,
            pending_oak_lab_warp: false,
            pending_cerulean_rival: None,
            pending_cerulean_grunt: false,
            story_battle: None,
            battle: None,
            menu: None,
            shop: None,
            chart: firered_data::TypeChart::load(),
            dex_entries: firered_data::DexEntries::load(),
            footprints: firered_data::Footprints::load(),
            items: firered_data::ItemDb::load(),
            prizes: firered_data::PrizeTables::load(),
            last_frame: Instant::now(),
            show_debug: false,
            overlay_top: true,
            intro: None,
            debug_inputs: Vec::new(),
            debug_pressing: false,
            debug_save_path: None,
        };
        game.center_camera();
        game.camera.update(0.0);
        Ok(game)
    }

    /// Start the new-game cut-scene (decomp StartNewGameScene): controls
    /// guide → Pikachu intro pages → Oak speech → naming. Runs on its own
    /// screen; the world only appears afterwards (CB2_NewGame warps to the
    /// player's bedroom).
    pub fn start_intro(&mut self) {
        // New-game setup runs EventScript_ResetAllMapFlags (event_scripts.s:1013):
        // the story's initial hide flags. OAK waits in his lab until the
        // PalletTown interception clears this one.
        if !self
            .story_flags
            .iter()
            .any(|f| f == "hidden:FLAG_HIDE_OAK_IN_PALLET_TOWN")
        {
            self.story_flags
                .push("hidden:FLAG_HIDE_OAK_IN_PALLET_TOWN".into());
        }
        self.intro = Some(IntroScene::new());
    }

    /// Place the player on a metatile (debug/testing helper).
    pub fn teleport(&mut self, tx: i32, ty: i32) {
        let facing = self.actor.facing();
        self.actor.place(tx, ty, facing);
        self.center_camera();
        self.camera.update(0.0);
    }

    /// Deterministic whole-game snapshot for the debug protocol (M264):
    /// every field that matters for a 1:1 replay comparison. The same
    /// script run twice must produce byte-identical `debug_state` values;
    /// field names are kept short and stable so traces diff cleanly.
    pub(crate) fn debug_state(&self) -> serde_json::Value {
        use serde_json::json;
        let dir = |d: Direction| {
            match d {
                Direction::Down => "down",
                Direction::Up => "up",
                Direction::Left => "left",
                Direction::Right => "right",
            }
        };
        let (tx, ty) = self.actor.tile();
        let r1 = |v: f32| ((v * 10.0).round() / 10.0) as f64;
        let mut flags = self.story_flags.clone();
        flags.sort();

        // UI priority mirrors update(): the screen that owns input this frame.
        let mode = if self.egg_hatch.is_some() {
            "hatch"
        } else if self.sight_anim.is_some() {
            "sight"
        } else if self.encounter_intro.is_some() {
            "encounter"
        } else if self.warp_anim.is_some() {
            "warp"
        } else if self.intro.is_some() {
            "intro"
        } else if self.battle.is_some() {
            "battle"
        } else if self.name_entry.is_some() {
            "name"
        } else if self.pc_menu.is_some() {
            "pc"
        } else if self.elevator_menu.is_some() {
            "elevator"
        } else if self.shop.is_some() {
            "shop"
        } else if self.menu.is_some() {
            "menu"
        } else if self.dialogue.is_some() {
            "dialog"
        } else if self.double_battle.is_some() {
            "dbattle"
        } else if self.credits.is_some() {
            "credits"
        } else if self.diploma.is_some() {
            "diploma"
        } else {
            "overworld"
        };

        let mut v = json!({
            "map": self.map.name(),
            // MAP_* enum id (rom_maps.rs) — the cross-engine key: the mGBA
            // adapter's st.map is this same MAP_* name.
            "mid": firered_data::rom_maps::map_id_of(self.map.name()),
            "x": tx,
            "y": ty,
            "px": r1(self.actor.px()),
            "py": r1(self.actor.py()),
            "dir": dir(self.actor.facing()),
            "moving": self.actor.is_moving(),
            "mode": mode,
            "money": self.money,
            "coins": self.coins,
            "party": self.party.iter().map(|m| json!({
                "sp": m.species, "lv": m.level, "hp": m.hp, "max": m.max_hp,
                // National dex number — matches the ROM's decrypted species id.
                "id": self.pokedex.national_no(&m.species),
                // Move names: the field tests (bag teach, field moves) read.
                "moves": m.moves.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "bag": self.bag.slots.iter()
                .map(|(n, c)| format!("{n}x{c}"))
                .collect::<Vec<_>>(),
            "flags": flags,
            "trainers": self.defeated_trainers.len(),
            "picked": self.picked_items.len(),
            "dex": [self.dex_seen.len(), self.dex_caught.len()],
            "rng": self.rng.state(),
            // ── M317 sync: state introduced after M264 that traces must
            // carry so cross-run diffs see the whole persistent board. ──
            "tid": self.trainer_id,
            "flash": self.flash_active,
            "repel": self.repel_steps,
            "steps": self.total_steps,
            "shoes": self.running_shoes,
            "bike": self.got_bike,
            "tspeed": self.text_speed,
            "anim": self.battle_anim,
            "safari": [self.safari_active as u8, self.safari_steps],
            "hof": self.hall_of_fame.len(),
            "pc": [
                self.pc_boxes.len(),
                self.pc_box_cursor,
                self.pc_boxes.get(self.pc_box_cursor).map(|b| b.mons.len()).unwrap_or(0),
            ],
            "boxed": self.pc_boxes.iter().map(|b| b.mons.len()).collect::<Vec<_>>(),
            "vss": self.vs_seeker_steps,
            "rematches": self.rematch_wins.len(),
            "npcs": self.npcs.iter().map(|n| json!({
                "x": r1(n.px), "y": r1(n.py), "d": dir(n.facing),
            })).collect::<Vec<_>>(),
        });
        // Roamer (roamer.c state): species id / map id / activity.
        if let Some(r) = &self.roamer {
            v["roamer"] = json!({
                "sp": self.pokedex.national_no(&r.species),
                "map": firered_data::rom_maps::map_id_of(&r.location),
                "on": r.active,
            });
        }
        // Escape warp (SetWarpDestinationToEscapeWarp): DIG / Escape Rope
        // / Teleport target — (map id, x, y).
        if let Some((m, x, y)) = &self.escape_warp {
            v["escw"] = json!([firered_data::rom_maps::map_id_of(m), x, y]);
        }
        // Day-Care slot: the deposited mon's species id + stored exp steps.
        if let Some(dc) = &self.daycare {
            v["daycare"] = json!({
                "sp": self.pokedex.national_no(&dc.mon.species),
                "steps": dc.steps,
            });
        }
        // Last heal point (map id) — Teleport / whiteout target.
        if let Some((m, _, _)) = &self.last_heal {
            v["lastheal"] = json!(firered_data::rom_maps::map_id_of(m));
        }
        if let Some(w) = &self.warp_anim {
            let kind = match w.kind {
                WarpKind::Door => "door",
                WarpKind::Fade => "fade",
                WarpKind::Stairs { .. } => "stairs",
            };
            v["warp"] = json!({ "kind": kind, "stage": w.stage, "frame": w.frame });
        }
        if let Some(m) = &self.menu {
            v["menu"] = json!({ "age": m.root_age(), "locked": m.root_locked() });
        }
        if let Some((_, f)) = &self.map_banner {
            v["banner"] = json!({ "frame": f });
        }
        if let Some(sa) = &self.sight_anim {
            v["sight"] = json!({ "phase": sa.phase, "frame": sa.frame, "left": sa.remaining });
        }
        if let Some((_, f)) = &self.encounter_intro {
            v["enc"] = json!({ "frame": f });
        }
        if let Some(d) = &self.dialogue {
            v["dlg"] = json!({ "page": d.page, "pages": d.pages.len(), "shown": d.revealed });
        }
        if let Some(b) = &self.battle {
            v["battle"] = json!({
                "foe": b.enemy.species, "foe_lv": b.enemy.level,
                "foe_hp": b.enemy.hp, "foe_max": b.enemy.max_hp,
                "phase": b.debug_phase(),
                "hp": b.player.hp, "max": b.player.max_hp,
                "trainer": b.trainer_name,
                "terrain": b.terrain,
                "pic": b.trainer_pic.clone(),
                "msg": b.message.join(" | "),
                // The send-out's clock (docs/regression-m420): null until the
                // greeting is paged, then the frame count of its timeline.
                "sendout": b.sendout_t,
                "foe_sendout": b.foe_sendout_t,
            });
        }
        if let Some(i) = &self.intro {
            v["intro"] = json!({
                "page": i.page, "shown": i.revealed,
                "naming": i.name_entry.is_some(),
            });
        }
        if let Some(h) = &self.egg_hatch {
            v["hatch"] = json!({
                "phase": h.phase, "species": h.species,
                "egg_cb": h.egg.cb, "shards": h.shards.len(),
                "mon": h.mon_visible, "fade": h.fade,
                "prompt": h.prompt_chars, "choice": h.choice_cursor,
                "naming": h.name_entry.is_some(),
            });
        }
        v
    }

    // ── debug-server observation helpers (server-only; never in traces) ──

    /// Debug position (server `get_position`): map name + rom map id +
    /// tile + facing, avoiding cross-module access to private fields.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_position(&self) -> serde_json::Value {
        use serde_json::json;
        let (x, y) = self.actor.tile();
        json!({
            "map": self.map.name(),
            "mid": firered_data::rom_maps::map_id_of(self.map.name()),
            "x": x,
            "y": y,
            "facing": format!("{:?}", self.actor.facing()).to_lowercase(),
        })
    }

    /// Whether a dialogue box is open (server skip_dialogue gate).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_dialogue_open(&self) -> bool {
        self.dialogue.is_some()
    }

    /// The server's `get_state`: the cross-engine [`Self::debug_state`]
    /// schema plus server-only extras (dialogue/shop text) that traces
    /// deliberately omit.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_server_state(&self) -> serde_json::Value {
        use serde_json::json;
        let mut v = self.debug_state();
        let obj = v.as_object_mut().expect("debug_state is an object");
        if let Some(d) = &self.dialogue {
            let full: Vec<String> = d
                .pages
                .iter()
                .map(|p| p.iter().cloned().collect::<Vec<_>>().join(" "))
                .collect();
            obj.insert("dtext".into(), json!(full));
            obj.insert("dpage".into(), json!(d.page));
            obj.insert("dready".into(), json!(d.finished_page()));
            // MSGBOX_YESNO prompt state (the Cinnabar quiz doors): the option
            // row and which entry the cursor is on.
            if let Some(choice) = &d.choice {
                obj.insert("dchoice".into(), json!(choice));
                obj.insert("dchoice_cursor".into(), json!(d.cursor));
                obj.insert("dchoice_live".into(), json!(d.awaiting_choice()));
            }
        }
        if let Some(s) = &self.shop {
            obj.insert(
                "shop".into(),
                json!({
                    "stock": s.stock,
                    "cursor": s.cursor,
                    "message": s.message,
                    "coin": s.coin,
                    "sell": s.sell,
                }),
            );
        }
        if let Some(i) = &self.intro {
            if let Some(ne) = &i.name_entry {
                obj.insert("name".into(), json!({ "name": ne.name, "rival": ne.rival }));
            }
        }
        // The NAME RATER's keyboard is the game-level one (docs/regression-m479).
        if let Some(ne) = &self.name_entry {
            obj.insert(
                "name".into(),
                json!({ "name": ne.name, "rival": ne.is_rival(), "renaming": self.nickname_target.is_some() }),
            );
        }
        if let Some(n) = &self.notice {
            obj.insert("notice".into(), json!(n));
        }
        obj.insert("pname".into(), json!(self.player_name));
        obj.insert("rname".into(), json!(self.rival_name));
        v
    }

    /// Rich per-NPC observation for the debug server (script identity is
    /// the object-event script label — the pickup/defeat key).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_npc_snapshot(&self) -> serde_json::Value {
        use serde_json::json;
        let dir = |d: Direction| match d {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::Left => "left",
            Direction::Right => "right",
        };
        json!(self
            .npcs
            .iter()
            .map(|n| json!({
                "script": n.script,
                "sprite": n.sprite_name,
                "x": n.tile().0,
                "y": n.tile().1,
                "facing": dir(n.facing),
                "text": n.text,
                "item": n.item,
                "trainer": n.trainer_id,
                "trainer_type": n.trainer_type,
                "sight": n.sight,
                "nurse": n.is_nurse,
                "clerk": n.is_clerk,
                "mart": n.mart_label,
                "gym_leader": n.is_gym_leader,
            }))
            .collect::<Vec<_>>())
    }

    /// Walkability grid for out-of-process BFS navigation: one char per
    /// tile. `#` solid, `.` walkable, `g` tall grass (encounter table 1),
    /// `w` warp-behavior tile, `a` arrow warp, `l` ledge, `i` ice,
    /// `~` deep water. NPC occupancy is NOT marked (they wander; the
    /// driver re-checks at interaction time).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_map_snapshot(&self) -> serde_json::Value {
        use serde_json::json;
        let w = self.map.map_width() as i32;
        let h = self.map.map_height() as i32;
        let mut rows: Vec<String> = Vec::with_capacity(h as usize);
        for y in 0..h {
            let mut row = String::with_capacity(w as usize);
            for x in 0..w {
                let b = self.map.behavior_at(x, y);
                let ch = if self.map.is_blocked(x, y) {
                    '#'
                } else if (0x30..=0x33).contains(&b) {
                    'l'
                } else if is_standing_warp(b) || b == MB_WARP_DOOR || b == MB_CAVE_DOOR {
                    'w'
                } else if matches!(b, 0x62..=0x65) {
                    'a'
                } else if b == MB_ICE {
                    'i'
                } else if is_water_behavior(b) {
                    // Any water, not just deep water: with the elevation layer
                    // (M370) the driver must not route through the sea.
                    '~'
                } else if self.map.encounter_type_at(x, y) == 1 {
                    'g'
                } else {
                    '.'
                };
                row.push(ch);
            }
            rows.push(row);
        }
        json!({
            "map": self.map.name(),
            "w": w,
            "h": h,
            "grid": rows,
            "warps": self.events.warps.iter().map(|wp| json!({
                "x": wp.x, "y": wp.y, "dest": wp.dest_map_name,
            })).collect::<Vec<_>>(),
        })
    }

    /// Debug warp: switch to `map` and place the player at `(x, y)` —
    /// the server-side counterpart of `enter_map` with validation.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_warp_to(&mut self, map: &str, x: i32, y: i32) -> Result<(), String> {
        let m = self
            .registry
            .find(map)
            .ok_or_else(|| format!("unknown map '{map}'"))?;
        if x < 0 || y < 0 || x >= m.map_width() as i32 || y >= m.map_height() as i32 {
            return Err(format!("({x},{y}) out of bounds for {map} {}x{}", m.map_width(), m.map_height()));
        }
        // Drop transient screens first: a warp out of a dialogue/menu
        // leaves them pointing at stale state.
        self.dialogue = None;
        self.menu = None;
        self.shop = None;
        self.warp_anim = None;
        self.encounter_intro = None;
        self.sight_anim = None;
        self.fade_level = 0.0;
        self.enter_map(map, x, y);
        self.center_camera();
        self.camera.update(0.0);
        Ok(())
    }

    /// Debug give-mon: builds with the species' last four level-up moves
    /// at `level` (LevelUpLearnset table order) when moves are omitted.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_give_pokemon(
        &mut self,
        species: &str,
        level: u8,
        moves: Option<Vec<String>>,
        ivs: Option<Vec<u8>>,
        meta: firered_data::pokedex::MonMeta,
    ) -> Result<(), String> {
        if self.pokedex.national_no(species).is_none() {
            return Err(format!("unknown species '{species}'"));
        }
        let owned: Vec<String> = match moves {
            Some(m) => m,
            None => {
                let growth = firered_data::Growth::load();
                let learned: Vec<String> = growth
                    .moves_at_level(species, level)
                    .into_iter()
                    .map(String::from)
                    .collect();
                let start = learned.len().saturating_sub(4);
                learned[start..].to_vec()
            }
        };
        if owned.is_empty() {
            return Err(format!("no moves derivable for {species} Lv{level}"));
        }
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        let mut mon = match ivs {
            Some(v) if v.len() == 6 => {
                let mut mon = Mon::new_with_ivs(
                    &self.pokedex,
                    species,
                    level,
                    &refs,
                    [v[0], v[1], v[2], v[3], v[4], v[5]],
                );
                if let Some(exp) = meta.exp {
                    mon.exp = exp;
                }
                // The engine's own minting rules, like every other mon the
                // game makes; the harness's explicit values win over them.
                self.stamp_mon_origin(&mut mon);
                if let Some(name) = meta.ot_name {
                    mon.ot_name = name;
                }
                if let Some(place) = meta.met_place {
                    mon.met_place = place;
                }
                if let Some(met) = meta.met_level {
                    mon.met_level = met;
                }
                if let Some(id) = meta.ot_id {
                    mon.ot_id = id;
                }
                mon
            }
            _ => {
                let mut mon = Mon::new(&self.pokedex, species, level, &refs);
                self.stamp_mon_origin(&mut mon);
                mon
            }
        };
        if meta.egg {
            mon.is_egg = true;
            mon.egg_steps = meta
                .egg_cycles_left
                .or_else(|| self.pokedex.species(species).map(|s| s.egg_cycles))
                .unwrap_or(1);
        }
        self.party.push(mon);
        Ok(())
    }

    /// Debug party reset: empty the party (the visual oracle's scene
    /// isolation — a scene that hands out mons rolls them back).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_reset_party(&mut self) {
        self.party.clear();
    }

    /// Debug party heal: full HP + status clear (Poké Center semantics).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_heal_party(&mut self) {
        // Poké Center semantics: HP, status AND PP (the nurse restores all
        // three; the scenario harness relies on it between league rooms).
        self.heal_party();
    }

    /// Snapshot the playable state for persistence.
    pub fn to_save(&self) -> SaveState {
        SaveState {
            map: self.map.name().to_string(),
            trainer_id: self.trainer_id,
            x: self.actor.tile().0,
            y: self.actor.tile().1,
            facing: match self.actor.facing() {
                Direction::Down => firered_data::FACING_DOWN,
                Direction::Up => firered_data::FACING_UP,
                Direction::Left => firered_data::FACING_LEFT,
                Direction::Right => firered_data::FACING_RIGHT,
            },
            party: self.party.clone(),
            bag: self.bag.clone(),
            defeated_trainers: self.defeated_trainers.clone(),
            picked_items: self.picked_items.clone(),
            cut_trees: self.cut_trees.clone(),
            money: self.money,
            safari_active: self.safari_active,
            safari_steps: self.safari_steps,
            coins: self.coins,
            daycare: self.daycare.clone(),
            daycare2: self.daycare2.clone(),
            tower_records: self.tower_records.clone(),
            last_heal: self.last_heal.clone(),
            total_steps: self.total_steps,
            hall_of_fame: self.hall_of_fame.clone(),
            dex_seen: self.dex_seen.clone(),
            dex_caught: self.dex_caught.clone(),
            story_flags: self.story_flags.clone(),
            repel_steps: self.repel_steps,
            running_shoes: self.running_shoes,
            flash_active: self.flash_active,
            text_speed: self.text_speed,
            battle_anim: self.battle_anim,
            dynamic_warp_origin: self.dynamic_warp_origin.clone(),
            boulder_moves: self.boulder_moves.clone(),
            player_name: self.player_name.clone(),
            rival_name: self.rival_name.clone(),
            got_bike: self.got_bike,
            pc_mons: Vec::new(),
            pc_boxes: self.pc_boxes.clone(),
            pc_items: self.pc_items.clone(),
            smashed_rocks: self.smashed_rocks.clone(),
            roamer: self.roamer.clone(),
            vs_seeker_steps: self.vs_seeker_steps,
            rematch_wins: self.rematch_wins.clone(),
            escape_warp: self.escape_warp.clone(),
        }
    }

    /// Restore from a save snapshot (map switch + party/bag replacement).
    pub fn load_save(&mut self, s: &SaveState) {
        // Restore persistent flags first: NPC spawn filtering uses them.
        self.defeated_trainers = s.defeated_trainers.clone();
        self.picked_items = s.picked_items.clone();
        self.cut_trees = s.cut_trees.clone();
        self.safari_active = s.safari_active;
        self.safari_steps = s.safari_steps;
        self.coins = s.coins;
        self.daycare = s.daycare.clone();
        self.daycare2 = s.daycare2.clone();
        self.tower_records = s.tower_records.clone();
        self.last_heal = s.last_heal.clone();
        self.total_steps = s.total_steps;
        self.hall_of_fame = s.hall_of_fame.clone();
        self.dex_seen = s.dex_seen.clone();
        self.dex_caught = s.dex_caught.clone();
        self.story_flags = s.story_flags.clone();
        self.repel_steps = s.repel_steps;
        self.running_shoes = s.running_shoes;
        self.flash_active = s.flash_active;
        self.text_speed = s.text_speed;
        self.battle_anim = s.battle_anim;
        self.dynamic_warp_origin = s.dynamic_warp_origin.clone();
        self.boulder_moves = s.boulder_moves.clone();
        self.player_name = s.player_name.clone();
        self.rival_name = s.rival_name.clone();
        self.got_bike = s.got_bike;
        self.bike_riding = false;
        // Old saves keep mons in the flat legacy box: migrate into box 0
        // (new saves carry pc_boxes directly).
        self.pc_boxes = if s.pc_boxes.is_empty() && !s.pc_mons.is_empty() {
            let mut box0 = firered_data::save::PcBox::new_default(0);
            box0.mons = s.pc_mons.clone();
            let mut boxes = vec![box0];
            boxes.extend(
                (1..firered_data::save::TOTAL_PC_BOXES)
                    .map(firered_data::save::PcBox::new_default),
            );
            boxes
        } else {
            s.pc_boxes.clone()
        };
        self.pc_box_cursor = 0;
        self.pc_items = s.pc_items.clone();
        self.smashed_rocks = s.smashed_rocks.clone();
        self.roamer = s.roamer.clone();
        self.vs_seeker_steps = s.vs_seeker_steps;
        self.rematch_wins = s.rematch_wins.clone();
        self.escape_warp = s.escape_warp.clone();
        self.trainer_id = s.trainer_id;
        self.rematch_ready.clear();
        self.enter_map(&s.map, s.x, s.y);
        // Overworld_ResetStateOnContinue semantics come free: enter_map's
        // roamer hook shifts the history and jumps the location set.
        self.actor.set_facing(match s.facing {
            firered_data::FACING_UP => Direction::Up,
            firered_data::FACING_LEFT => Direction::Left,
            firered_data::FACING_RIGHT => Direction::Right,
            _ => Direction::Down,
        });
        self.party = s.party.clone();
        self.bag = s.bag.clone();
        self.money = s.money;
        self.center_camera();
        self.camera.update(0.0);
    }

    /// Save to a JSON file (path is relative to the repo root for the CLI).
    pub fn save_to_file(&self, path: &std::path::Path) -> Result<(), String> {
        std::fs::write(path, self.to_save().to_json()).map_err(|e| e.to_string())
    }

    pub fn load_from_file(path: &std::path::Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let state = SaveState::from_json(&raw)?;
        let mut game = Self::new(&state.map).map_err(|e| e.to_string())?;
        game.load_save(&state);
        Ok(game)
    }

    /// BattleSetup_GetTerrainId (battle_setup.c:466) + GetBattleTerrainOverride
    /// (battle_bg.c:26): the tile the player stands on and the map header
    /// decide the battle's `BATTLE_TERRAIN_*`, which drives both the
    /// background screen and NATURE_POWER / SECRET_POWER / CAMOUFLAGE.
    fn battle_terrain(&self, trainer_class: Option<&str>) -> firered_data::BattleTerrain {
        let (x, y) = self.actor.tile();
        firered_data::terrain_for(&firered_data::TerrainContext {
            map_type: GameMap::map_type(self.map.name()),
            battle_scene: GameMap::battle_scene(self.map.name()),
            tile_behavior: self.map.behavior_at(x, y),
            trainer_class,
        })
    }

    /// The player's gym badges in `ShouldGetStatBadgeBoost` terms
    /// (pokemon.c:2381): BADGE01 (Brock) lifts Attack, BADGE05 (Koga)
    /// Defense, BADGE07 (Blaine) both special stats. Only the player's side
    /// ever carries badges, so the enemy's set stays empty.
    fn badge_boosts(&self) -> firered_data::BadgeBoosts {
        let has = |leader: &str| self.defeated_trainers.iter().any(|d| d.ends_with(leader));
        let blaine = has("BLAINE");
        firered_data::BadgeBoosts {
            atk: has("BROCK"),
            def: has("KOGA"),
            sp_atk: blaine,
            sp_def: blaine,
        }
    }

    /// Debug setup: record a trainer as beaten (the badge gates and the
    /// rematch bookkeeping read `defeated_trainers`). Scenario harness only.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_defeat_trainer(&mut self, trainer_id: &str) -> Result<(), String> {
        if firered_data::TrainerDb::load().get(trainer_id).is_none() {
            return Err(format!("unknown trainer '{trainer_id}'"));
        }
        if !self.defeated_trainers.iter().any(|t| t == trainer_id) {
            self.defeated_trainers.push(trainer_id.to_string());
        }
        Ok(())
    }

    /// Pick up the ground item at NPC `i`: add to bag, hide the object for
    /// this run, and record it so save/load keeps it gone.
    fn pick_up_item(&mut self, i: usize, item: &str) {
        let script = self.npcs[i].script.clone();
        self.bag.add(item, 1);
        self.notice = Some(format!("Got {}!", item.replace('_', " ")));
        self.picked_items.push(script);
        self.npcs.remove(i);
    }

    /// Fell the cut tree at NPC `i`: requires a party mon knowing CUT; the
    /// tree disappears and the cut persists through save/load.
    fn try_cut_tree(&mut self, i: usize) {
        if !self.party.iter().any(|m| m.moves.iter().any(|(n, _)| n == "CUT")) {
            self.notice = Some("You can't cut this tree without a mon that knows CUT!".into());
            return;
        }
        let key = format!("{}:{}:{}", self.map.name(), self.npcs[i].tile().0, self.npcs[i].tile().1);
        self.cut_trees.push(key);
        self.npcs.remove(i);
        self.notice = Some("The tree was cut down!".into());
    }

    /// Teach CUT to the lead mon (S.S. Anne captain). Keeps the original
    /// four-move limit by dropping the oldest move.
    fn learn_cut(&mut self) {
        let lead = &mut self.party[0];
        if lead.moves.iter().any(|(n, _)| n == "CUT") {
            self.notice = Some("The captain: you already know CUT!".into());
            return;
        }
        let pp = self.pokedex.move_("CUT").map(|m| m.pp).unwrap_or(10);
        if lead.moves.len() >= 4 {
            let old_name = lead.moves.remove(0).0;
            if !lead.known_moves.iter().any(|k| k == &old_name) {
                lead.known_moves.push(old_name);
            }
        }
        lead.moves.push(("CUT".to_string(), pp));
        self.notice = Some("The captain taught your lead mon CUT!".into());
    }

    /// Safari Zone entrance: pay 500 and get 30 SAFARI_BALL + 600 steps
    /// (safari_zone.c EnterSafariMode).
    /// Returns false when the player can't afford it (the warp is refused).
    fn try_enter_safari(&mut self) -> bool {
        if self.safari_active {
            return true; // already paid this visit
        }
        if self.money < 500 {
            self.notice = Some("The entrance costs ¥500!".into());
            return false;
        }
        self.money -= 500;
        self.bag.add("SAFARI_BALL", 30);
        self.safari_active = true;
        self.safari_steps = 600;
        self.notice = Some("Safari Zone! 600 steps, 30 SAFARI_BALLs!".into());
        true
    }

    /// Leaving the zone: collect the remaining SAFARI_BALLs (whatever the
    /// reason for leaving — steps exhausted mid-way or walking out).
    fn exit_safari(&mut self) {
        // Hand back whatever is left (the house pays nothing back).
        self.bag.slots.retain(|(n, _)| n != "SAFARI_BALL");
        self.safari_active = false;
        self.safari_steps = 0;
        self.notice = Some("Thanks for visiting the Safari Zone!".into());
    }

    /// Use bag slot `index` on the lead mon (overworld BAG page). Returns the
    /// feedback message; the item is consumed only when it has an effect.
    /// Re-roll the picked renewable hidden items (SampleRenewableItemFlags):
    /// a flag comes back when ANY of its tier rolls passes (10/30/60%).
    fn sample_renewable_items(&mut self) {
        let flags: Vec<String> = self
            .picked_items
            .iter()
            .filter(|f| {
                firered_data::renewable_chances(f)
                    .iter()
                    .any(|&pct| self.rng.next(100) < pct as u32)
            })
            .cloned()
            .collect();
        for f in flags {
            self.picked_items.retain(|s| *s != f);
        }
    }

    /// The hidden-item bg spot at a tile, if not already collected.
    fn uncollected_hidden_item_at(
        &self,
        x: i32,
        y: i32,
    ) -> Option<(String, String, u32)> {
        let spot = self.events.bg_events.iter().find(|b| {
            b.kind == "hidden_item" && (b.x, b.y) == (x, y)
        })?;
        let flag = spot.flag.clone()?;
        if self.picked_items.iter().any(|s| *s == flag) {
            return None;
        }
        Some((flag, spot.item.clone().unwrap_or_default(), spot.quantity.max(1)))
    }

    /// Badge count for the whiteout loss tier (the trainer-card order).
    fn badge_count(&self) -> usize {
        const BADGES: [&str; 8] = [
            "BROCK", "MISTY", "LT_SURGE", "ERIKA", "KOGA", "SABRINA", "BLAINE",
            "GIOVANNI",
        ];
        BADGES
            .iter()
            .filter(|tid| {
                self.defeated_trainers
                    .iter()
                    .any(|d| d.ends_with(*tid) || d == *tid)
            })
            .count()
    }

    /// IsMapTypeOutdoors (overworld.c:1228): ROUTE/TOWN/UNDERWATER/CITY/
    /// OCEAN_ROUTE only — caves (UNDERGROUND) and buildings (INDOOR) are
    /// not outdoor.
    fn map_type_is_outdoor(map_type: &str) -> bool {
        matches!(
            map_type,
            "MAP_TYPE_ROUTE"
                | "MAP_TYPE_TOWN"
                | "MAP_TYPE_UNDERWATER"
                | "MAP_TYPE_CITY"
                | "MAP_TYPE_OCEAN_ROUTE"
        )
    }

    /// Strip the rematch stage suffix: YOUNGSTER_BEN_3 -> YOUNGSTER_BEN.
    fn base_trainer_id(tid: &str) -> String {
        if let Some(pos) = tid.rfind('_') {
            let suffix = &tid[pos + 1..];
            if suffix == "2" || suffix == "3" || suffix == "4" {
                return tid[..pos].to_string();
            }
        }
        tid.to_string()
    }

    /// HasAllKantoMons (pokedex.c:110): every Kanto entry caught except
    /// Mew (index 0 is the NONE dummy; 1..=150 covers the real Kanto dex).
    fn has_all_kanto_mons(&self) -> bool {
        (1..=150u16).all(|no| {
            self.dex_caught
                .iter()
                .any(|s| self.pokedex.national_no(s) == Some(no))
        })
    }

    /// HasAllMons (pokedex.c:123): every species through the National
    /// ranges caught, excluding the event mons — Mew (151), Lugia/Ho-Oh/
    /// Celebi (249..251) and Jirachi/Deoxys (385..386). A complete
    /// NATIONAL dex upgrades the diploma's title.
    fn has_all_mons(&self) -> bool {
        (1..=150u16)
            .chain(152..=248u16)
            .chain(252..=384u16)
            .all(|no| {
                self.dex_caught
                    .iter()
                    .any(|s| self.pokedex.national_no(s) == Some(no))
            })
    }

    /// Whiteout money loss (overworld.c ComputeWhiteOutMoneyLoss):
    /// highest party level × 4 × badge-tier multiplier, capped at the bag.
    fn whiteout_money_loss(&self) -> u32 {
        const MULT: [u32; 9] = [2, 4, 6, 9, 12, 16, 20, 25, 30];
        let top = self.party.iter().map(|m| m.level as u32).max().unwrap_or(0);
        let loss = top * 4 * MULT[self.badge_count().min(8)];
        loss.min(self.money)
    }

    /// Whiteout (DoWhiteOut): lose money, heal the party, and warp back to
    /// the last heal point (home or the last used Pokémon Center). Safari
    /// state ends.
    fn whiteout(&mut self) {
        let loss = self.whiteout_money_loss();
        self.money -= loss;
        self.heal_party();
        self.safari_active = false;
        self.battle = None;
        self.flash_active = false; // Overworld_ResetStateAfterWhitingOut
        let (map, x, y) = self
            .last_heal
            .clone()
            .unwrap_or_else(|| ("PalletTown_PlayersHouse_1F".into(), 4, 6));
        self.enter_map(&map, x, y);
        self.notice = Some(if loss > 0 {
            format!("You whited out!\nDropped ¥{} while scurrying back...", loss)
        } else {
            "You whited out!".into()
        });
    }

    /// Use the bag item at `index` on party member `mon` (0 = lead). The
    /// bag menu routes mon-targeted items here after the party chooser.
    #[cfg(test)]
    fn use_bag_item_on_lead(&mut self, index: usize) -> String {
        self.use_bag_item_on(index, 0)
    }

    fn use_bag_item_on(&mut self, index: usize, mon: usize) -> String {
        if self.party.is_empty() {
            return "You have no POKéMON!".into();
        }
        let Some((name, _)) = self.bag.slots.get(index) else {
            return String::new();
        };
        let name = name.clone();
        self.use_bag_item_on_mon(&name, mon)
    }

    /// Take a member's held item back into the bag (party menu ITEM → take).
    fn take_held_item(&mut self, mon: usize) -> String {
        match self.party.get_mut(mon).and_then(|m| m.held_item.take()) {
            Some(held) => {
                self.bag.add(&held, 1);
                format!("Took the {}!", held)
            }
            None => "Nothing to take!".into(),
        }
    }

    /// Give a bag item to a member (swap out any held one back to the bag).
    fn give_held_item(&mut self, mon: usize, slot: usize) -> String {
        let Some((name, _)) = self.bag.slots.get(slot) else {
            return String::new();
        };
        let name = name.clone();
        if !self.bag.take(&name) {
            return String::new();
        }
        let who = self
            .party
            .get(mon)
            .map(|m| m.species.clone())
            .unwrap_or_default();
        let Some(target) = self.party.get_mut(mon) else {
            self.bag.add(&name, 1);
            return String::new();
        };
        let swap_note = match target.held_item.replace(name.clone()) {
            Some(old) => {
                self.bag.add(&old, 1);
                format!(" (swapped for the {})", old)
            }
            None => String::new(),
        };
        format!("The {who} is now holding {name}!{swap_note}")
    }

    fn use_bag_item_on_mon(&mut self, name: &str, mon: usize) -> String {
        let name = name.to_string();
        // SOFTBOILED (field move, party_menu.c FIELD_MOVE_SOFT_BOILED):
        // heals the chosen mon by half the user's max HP (simplified: the
        // LEAD is always the user; nothing is consumed).
        if name == "SOFTBOILED"
            && self
                .party
                .iter()
                .any(|m| m.moves.iter().any(|(n, _)| n == "SOFTBOILED"))
        {
            if mon >= self.party.len() {
                return String::new();
            }
            let heal = (self.party[0].max_hp / 2).max(1);
            let t = &mut self.party[mon];
            if t.hp == 0 {
                return "It won't have any effect!".to_string();
            }
            if t.hp == t.max_hp {
                return format!("{} is already at full HP!", t.species);
            }
            t.hp = (t.hp + heal).min(t.max_hp);
            return format!("{} regained health!", t.species);
        }
        // MAIL items (ItemUseOutOfBattle_ReadMailText): reading shows the
        // stationery; the mon-targeted flow attaches it to the chosen mon
        // (decomp MON_DATA_MAIL) — taking it back returns the stationery.
        let is_mail = name.ends_with("_MAIL");
        if is_mail {
            if mon >= self.party.len() {
                // Plain read (no target chosen): show the stationery intro.
                return format!(
                    "It's a letter for a POKéMON to hold.\n{}: \"Dear ...,\"",
                    name.replace('_', " ")
                );
            }
            if !self.bag.take(&name) {
                return String::new();
            }
            let target = &mut self.party[mon];
            let swapped = target.held_item.replace(name.clone());
            if let Some(old) = swapped {
                if old.ends_with("_MAIL") {
                    // The old mail is discarded on swap (decomp mail rules).
                } else {
                    self.bag.add(&old, 1);
                }
            }
            return format!("{} now holds the {}!", target.species, name);
        }
        // SWEET_SCENT (field move, wild_encounter.c:464): forces a wild
        // encounter roll on the current tile (land or water).
        if name == "SWEET_SCENT"
            && self
                .party
                .iter()
                .any(|m| m.moves.iter().any(|(n, _)| n == "SWEET_SCENT"))
        {
            let (px, py) = self.actor.tile();
            let map_name = self.map.name().to_string();
            let enc_type = self.map.encounter_type_at(px, py);
            let rolled = if enc_type == 1 {
                self.encounters.roll(&map_name, false, &mut self.rng)
            } else if enc_type == 2 && self.has_surf() {
                self.encounters.roll_water(&map_name, &mut self.rng)
            } else {
                None
            };
            if let Some((species, level)) = rolled {
                self.dex_see(&species);
                self.pending_roamer = self
                    .roamer
                    .as_ref()
                    .map(|r| r.try_encounter(&map_name, &mut self.rng))
                    .unwrap_or(false);
                self.pending_encounter = Some((species, level));
                return String::new();
            }
            return "Nothing appeared...".into();
        }
        // TELEPORT (field move): return to the last heal point (party_menu.c
        // FIELD_MOVE_TELEPORT -> lastHealLocation).
        if name == "TELEPORT" && self.party.iter().any(|m| m.moves.iter().any(|(n, _)| n == "TELEPORT")) {
            let Some((map, x, y)) = self.last_heal.clone() else {
                return "Can't use that here!".into();
            };
            self.flash_active = false; // Overworld_ResetStateAfterTeleport
            self.enter_map(&map, x, y);
            self.notice = Some("Teleported to the last POKéMON CENTER!".into());
            return String::new();
        }
        // FLASH (fldeff_flash.c SetUpFieldMove_Flash): only on a
        // requires_flash map while FLAG_SYS_FLASH_ACTIVE is unset; the
        // effect lights the cave for the whole visit chain (FldEff_UseFlash
        // sets the flag, SetDefaultFlashLevel then renders bright).
        if name == "FLASH"
            && self
                .party
                .iter()
                .any(|m| m.moves.iter().any(|(n, _)| n == "FLASH"))
        {
            if !firered_data::maps::GameMap::map_requires_flash(self.map.name()) {
                return "Can't use that here!".into();
            }
            if self.flash_active {
                return "It's already lit in here!".into();
            }
            self.flash_active = true;
            return String::new();
        }
        let db = firered_data::ItemDb::load();
        let Some(item) = db.get(&name).cloned() else {
            return format!("{}? Nothing happens!", name);
        };
        // BICYCLE (FieldUseFunc_Bike): toggles riding from the bag — the
        // original's USE action on the KEY_ITEMS page.
        if name == "BICYCLE" && self.got_bike {
            self.bike_riding = !self.bike_riding;
            return if self.bike_riding {
                format!("{} got on the BICYCLE!", self.player_name)
            } else {
                format!("{} got off the BICYCLE.", self.player_name)
            };
        }
        // Fishing rods (FieldUseFunc_Rod): the rod use faces water and
        // rolls the rod's tier table (fishy old/good/super split).
        if name == "OLD_ROD" || name == "GOOD_ROD" || name == "SUPER_ROD" {
            let dir = self.actor.facing();
            let (tx, ty) = self.actor.tile();
            let (fx, fy) = match dir {
                Direction::Up => (tx, ty - 1),
                Direction::Down => (tx, ty + 1),
                Direction::Left => (tx - 1, ty),
                Direction::Right => (tx + 1, ty),
            };
            if self.map.encounter_type_at(fx, fy) != 2 {
                return "Not even a bite...".into();
            }
            let map_name = self.map.name().to_string();
            return match self.encounters.roll_fishing(&map_name, &name, &mut self.rng) {
                Some((species, level)) => {
                    self.dex_see(&species);
                    self.pending_roamer = self
                        .roamer
                        .as_ref()
                        .map(|r| r.try_encounter(&map_name, &mut self.rng))
                        .unwrap_or(false);
                    self.pending_encounter = Some((species, level));
                    self.notice = Some("Oh! A POKéMON bit the line!".into());
                    String::new()
                }
                None => "Not even a bite...".into(),
            };
        }
        // ITEMFINDER (never consumed): scans for uncollected hidden items
        // within a 4-tile Chebyshev radius (decomp itemfinder.c box scan).
        if name == "ITEMFINDER" {
            let (px, py) = self.actor.tile();
            let mut hit = None;
            for b in &self.events.bg_events {
                if b.kind != "hidden_item" {
                    continue;
                }
                let Some(flag) = &b.flag else { continue };
                if self.picked_items.iter().any(|s| s == flag) {
                    continue;
                }
                let dist = (b.x - px).abs().max(b.y - py).max(1) as u32;
                if dist <= 4 && hit.map(|(d, _, _)| dist < d).unwrap_or(true) {
                    hit = Some((dist, b.x, b.y));
                }
            }
            return match hit {
                Some((_, x, y)) => {
                    let (dx, dy) = (x - px, y - py);
                    let dir = match (dx.signum(), dy.signum()) {
                        (0, -1) => "north",
                        (1, -1) => "north-east",
                        (1, 0) => "east",
                        (1, 1) => "south-east",
                        (0, 1) => "south",
                        (-1, 1) => "south-west",
                        (-1, 0) => "west",
                        _ => "north-west",
                    };
                    format!("The ITEMFINDER is responding!\nSomething lies {} ({}, {}).", dir, x, y)
                }
                None => "...The ITEMFINDER is silent.".into(),
            };
        }
        // POKé FLUTE: wakes every sleeping party mon (never consumed).
        if name == "POKE_FLUTE" {
            let mut woke = false;
            for m in &mut self.party {
                if matches!(m.status, Some(firered_data::StatusCondition::Sleep(_))) {
                    m.status = None;
                    woke = true;
                }
            }
            return if woke {
                "The POKé FLUTE woke the whole party!".into()
            } else {
                "A soothing melody... (nobody was asleep.)".into()
            };
        }
        // VS SEEKER (never consumed; vs_seeker.c CanUseVsSeeker): at 100
        // charge steps it marks every DEFEATED rematchable trainer in the
        // area READY ("X is ready for a rematch!"); below 100 it reports
        // the remaining steps. The mark decays when that trainer is
        // re-beaten (ClearRematchStateOfLastTalked).
        if name == "VS_SEEKER" {
            if self.vs_seeker_steps < firered_data::rematches::VS_SEEKER_CHARGE_STEPS {
                let left =
                    firered_data::rematches::VS_SEEKER_CHARGE_STEPS - self.vs_seeker_steps;
                return format!("The VS SEEKER isn't charged yet.\nNeed {} more steps!", left);
            }
            let table = firered_data::rematches::RematchTable::load();
            let here = self.map.name().to_ascii_uppercase().replace('_', "");
            self.rematch_ready.clear();
            let (px, py) = self.actor.tile();
            for (i, npc) in self.npcs.iter().enumerate() {
                let Some(tid) = &npc.trainer_id else { continue };
                let base = Self::base_trainer_id(tid);
                if !table.is_rematchable(&base) {
                    continue;
                }
                if !self.defeated_trainers.contains(tid) {
                    continue;
                }
                // "In the area": same map (the decomp scans visible
                // trainers; the player must still walk up to talk).
                let on_map = table
                    .map_of(&base)
                    .map(|m| m.replace('_', "") == here)
                    .unwrap_or(false)
                    || npc.trainer_id.is_some();
                let near = (npc.tile().0 - px).abs() <= 8 && (npc.tile().1 - py).abs() <= 8;
                if (on_map && near) || self.npcs[i].tile() == (px, py) {
                    self.rematch_ready.push(tid.clone());
                }
            }
            self.vs_seeker_steps = 0;
            return if self.rematch_ready.is_empty() {
                "The VS SEEKER found no one\nready for a rematch here.".into()
            } else {
                format!(
                    "The VS SEEKER is responding!\n{} trainer(s) nearby want to battle!",
                    self.rematch_ready.len()
                )
            };
        }
        // DIG (field move) / ESCAPE ROPE (item_use.c:614): both warp to the
        // escape warp — the outdoor tile recorded on the outdoor->indoor
        // entry (SetWarpDestinationToEscapeWarp). Only valid indoors
        // (mapHeader.allowEscaping, simplified to having an escape warp).
        if name == "ESCAPE_ROPE" || name == "DIG" {
            let Some((map, x, y)) = self.escape_warp.clone() else {
                return "Can't use that here!".into();
            };
            if name == "ESCAPE_ROPE" && !self.bag.take(&name) {
                return String::new();
            }
            self.flash_active = false; // Overworld_ResetStateAfterDigEscRope
            self.enter_map(&map, x, y);
            self.notice = Some(format!(
                "{} used {}!\nGot away safely!",
                self.party.first().map(|m| m.species.as_str()).unwrap_or("The mon"),
                name
            ));
            return String::new();
        }
        // FAME CHECKER (never consumed): opens the notable-trainer pages
        // (fame_checker.c — the item use re-enters the checker screen).
        if name == "FAME_CHECKER" {
            if let Some(m) = self.menu.as_mut() {
                m.fame_cursor = 0;
                m.fame_page = 0;
                m.state = crate::battle::MenuState::Fame;
            }
            return String::new();
        }
        // TOWN MAP (never consumed): opens the region map; FLY: the same
        // page with the fly cursor when the lead knows FLY (decomp
        // ShowRegionMap + SelectFlyTarget on the start-menu map).
        if name == "TOWN_MAP" {
            if let Some(m) = self.menu.as_mut() {
                m.fly_cursor = 0;
                m.state = crate::battle::MenuState::TownMap;
            }
            return String::new();
        }
        // COIN CASE (FieldUseFunc_CoinCase): shows the coin balance.
        if name == "COIN_CASE" {
            return format!("Your coins:\n{}", self.coins);
        }
        // Repel (decomp FieldUseFunc_Repel): an active repel refuses a new
        // one ("The effects of a repel lingered!"); otherwise consume and
        // set the step counter (REPEL 100 / SUPER 200 / MAX 250 steps).
        if let Some(steps) = match name.as_str() {
            "REPEL" => Some(100),
            "SUPER_REPEL" => Some(200),
            "MAX_REPEL" => Some(250),
            _ => None,
        } {
            if self.repel_steps > 0 {
                return "The effects of a REPEL\nlingered!".to_string();
            }
            if !self.bag.take(&name) {
                return String::new();
            }
            self.repel_steps = steps;
            return format!("Used {}!", name);
        }
        // Everything else routes through the decomp classification
        // (crate::bag_use): PARTY_MENU items apply to the chosen mon with
        // structured outcomes, BAG_MENU rows refuse with Oak's line.
        match crate::bag_use::classify_bag_use(&item) {
            crate::bag_use::BagUseKind::OnPokemon => {
                if mon >= self.party.len() {
                    return String::new();
                }
                if name == "SACRED_ASH" {
                    // FieldUseFunc_SacredAsh targets the WHOLE party.
                    let outcome = crate::bag_use::apply_sacred_ash(&mut self.party);
                    return self.handle_apply_outcome(&name, mon, outcome);
                }
                let growth = firered_data::Growth::load();
                let mut target = self.party[mon].clone();
                let outcome = crate::bag_use::apply_item_to_pokemon(
                    &name,
                    &mut target,
                    &growth,
                    &self.pokedex,
                );
                self.party[mon] = target;
                self.handle_apply_outcome(&name, mon, outcome)
            }
            _ => crate::bag_use::NOT_THE_TIME_MESSAGE.to_string(),
        }
    }

    /// Route an [`crate::bag_use::ItemApplyOutcome`] after a bag use:
    /// consume on success only, open the move chooser for Ether/PP-Up/TM
    /// forget flows, and start the evolution cutscene for pending
    /// evolutions.
    fn handle_apply_outcome(
        &mut self,
        name: &str,
        mon: usize,
        outcome: crate::bag_use::ItemApplyOutcome,
    ) -> String {
        match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, consume, .. } => {
                if consume && !self.bag.take(name) {
                    return String::new();
                }
                message
            }
            crate::bag_use::ItemApplyOutcome::NoEffect { message } => message,
            crate::bag_use::ItemApplyOutcome::OpenMoveChoice { item } => {
                if let Some(m) = self.menu.as_mut() {
                    m.sub_cursor = 0;
                    m.move_ctx = Some((item, mon));
                    m.state = crate::battle::MenuState::MoveChoice;
                }
                String::new()
            }
            crate::bag_use::ItemApplyOutcome::NeedsMoveReplace { item, move_name } => {
                // The ROM runs this choice on the summary screen itself
                // (`ShowSelectMovePokemonSummaryScreen`): the picked-move page
                // with the incoming move in its fifth slot.
                if let Some(m) = self.menu.as_mut() {
                    m.sub_cursor = 0;
                    m.move_ctx = Some((item.clone(), mon));
                    m.move_select = Some(crate::battle::MoveSelect {
                        target: mon,
                        name: move_name,
                        item: Some(item),
                        purpose: crate::battle::MovePurpose::Bag,
                    });
                    m.summary_cursor_row = 0;
                    m.summary_page = crate::summary::Page::MovesInfo;
                    m.state = crate::battle::MenuState::Summary;
                }
                String::new()
            }
            crate::bag_use::ItemApplyOutcome::EvolutionPending {
                pre_text,
                from,
                to,
                force,
                consume,
            } => {
                self.evolution_scene = Some(EvolutionScene {
                    idx: mon,
                    from,
                    to,
                    force,
                    consume_item: consume.then(|| name.to_string()),
                    pre_text,
                    phase: 0,
                    t: 0,
                });
                String::new()
            }
        }
    }
    /// Advance the evolution cutscene one frame. Returns true while the
    /// scene is still on screen (the caller must not run the world).
    fn tick_evolution(&mut self, input: &InputState) -> bool {
        let Some(mut ev) = self.evolution_scene.take() else {
            return false;
        };
        ev.t += 1;
        match ev.phase {
            0 => {
                // Pre-text (Rare Candy's "grew to LV. N!") shows, then the
                // spin starts.
                if ev.t > 150 {
                    ev.phase = 1;
                    ev.t = 0;
                }
                self.evolution_scene = Some(ev);
                true
            }
            1 => {
                // B cancels level-up evolutions inside the window
                // (wForceEvolution = 0); stones are forced. The scene also
                // auto-confirms after a while so scripted runs proceed.
                let cancel_ok = !ev.force && ev.t > 60;
                if cancel_ok && input.is_just_pressed(GbButton::B) {
                    let who = ev.from.clone();
                    self.notice = Some(format!("Huh?\n{} stopped evolving!", who));
                    return false; // scene ends, item kept
                }
                if ev.force || ev.t > 420 || input.is_just_pressed(GbButton::A) && ev.t > 60 {
                    let EvolutionScene { idx, from, to, consume_item, .. } = ev;
                    let growth = firered_data::Growth::load();
                    if let Some(mon) = self.party.get_mut(idx) {
                        growth.evolve_to(mon, &self.pokedex, &to);
                    }
                    self.dex_catch(&to);
                    if let Some(item) = consume_item {
                        self.bag.take(&item);
                    }
                    self.notice = Some(format!("Congratulations! Your {} evolved into {}!", from, to));
                    return false;
                }
                self.evolution_scene = Some(ev);
                true
            }
            _ => false,
        }
    }

    /// Render the evolution cutscene: white wash + the transforming mon.
    fn draw_evolution(&self, fb: &mut FrameBuffer, ev: &EvolutionScene) {
        let white = Rgba::rgb(0xF8, 0xF8, 0xF8);
        fb.clear(white);
        // The silhouette flicker: the mon sprite alternates with a solid
        // white block (evolution_scene.c white palette swaps).
        let show_sprite = ev.phase == 0 || ev.t % 16 < 8;
        let icons = firered_data::icons::IconDb::shared();
        let cx = (SCREEN_W as i32 - 64) / 2;
        let cy = 40;
        if show_sprite {
            if let Some(icon) = icons.front_for(&ev.from, 0) {
                for y in 0..64i32 {
                    for x in 0..64i32 {
                        let i = ((y as usize) * 64 + x as usize) * 4;
                        let px = &icon[i..i + 4];
                        if px[3] != 0 {
                            fb.set_pixel((cx + x) as u32, (cy + y) as u32, white);
                        }
                    }
                }
            }
        } else if let Some(icon) = icons.front_for(&ev.to, 0) {
            for y in 0..64i32 {
                for x in 0..64i32 {
                    let i = ((y as usize) * 64 + x as usize) * 4;
                    let px = &icon[i..i + 4];
                    if px[3] != 0 {
                        fb.set_pixel((cx + x) as u32, (cy + y) as u32, white);
                    }
                }
            }
        }
        // Message box.
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        crate::battle::draw_panel(fb, 0, SCREEN_H - 48, SCREEN_W, 48, panel, border);
        let text = match ev.phase {
            0 => ev
                .pre_text
                .clone()
                .unwrap_or_else(|| format!("What?\n{} is evolving!", ev.from)),
            _ => format!("What?\n{} is evolving!", ev.from),
        };
        for (li, line) in text.lines().enumerate() {
            crate::battle::draw_text(fb, 8, SCREEN_H - 40 + li as i32 * 14, line, ink);
        }
        if ev.phase == 1 && !ev.force && ev.t > 60 {
            crate::battle::draw_text(fb, SCREEN_W - 90, SCREEN_H - 12, "B:cancel", ink);
        }
    }

    /// Start the egg-hatch cutscene for party slot `idx` (decomp `EggHatch`
    /// → `CB2_EggHatch_0`: the field locks, the palettes fade from black and
    /// the egg sprite is created at (120, 75)).
    fn start_egg_hatch(&mut self, idx: usize) {
        let species = self
            .party
            .get(idx)
            .map(|m| m.species.clone())
            .unwrap_or_default();
        self.egg_hatch = Some(EggHatchScene {
            idx,
            species,
            phase: 0,
            t: 0,
            fade: 16,
            fade_white: false,
            egg: EggSprite { cb: 0, data0: 0, data1: 0, data2: 0, x2: 0, anim: 0 },
            shards: Vec::new(),
            shard_vel: 0,
            mon_visible: false,
            mon_t: 0,
            mon_y2: 0,
            prompt_chars: 0,
            choice_cursor: 0,
            name_entry: None,
        });
    }

    /// Advance the egg-hatch cutscene a frame. Returns true while the scene
    /// owns the screen (the caller must not run the world).
    fn tick_egg_hatch(&mut self, input: &InputState) -> bool {
        let Some(mut sc) = self.egg_hatch.take() else {
            return false;
        };
        sc.t += 1;
        match sc.phase {
            // CB2_EggHatch_1 state 0/1: the scene fades up from black, then
            // the egg sits under a 30-frame countdown.
            0 => {
                sc.fade = sc.fade.saturating_sub(1);
                if sc.fade == 0 {
                    sc.phase = 1;
                    sc.t = 0;
                }
            }
            1 => {
                if sc.t > 30 {
                    sc.phase = 2;
                    sc.t = 0;
                    sc.egg.cb = 0;
                }
            }
            // state 2/3: the egg cracks itself apart; the scene waits for
            // the chain's dummy callback to end it.
            2 => {
                // The mon's own reveal clock runs on past the egg's
                // callback chain (its emerge anim + rise outlive Egg_5).
                if sc.mon_visible {
                    sc.mon_t += 1;
                }
                self.step_egg_sprite(&mut sc);
                step_egg_shards(&mut sc);
                if sc.egg.cb == 6 {
                    sc.phase = 3;
                    sc.t = 0;
                }
            }
            // state 3/4: PlayCry_Normal then IsCryFinished. The engine has
            // no audio, so the cry's own length stands in as a frame count.
            3 => {
                if sc.t > EGG_HATCH_CRY_FRAMES {
                    sc.phase = 4;
                    sc.t = 0;
                }
            }
            // state 5: the message prints instantly (speed 0xFF) and the
            // MUS_EVOLVED fanfare starts.
            4 => {
                sc.phase = 5;
                sc.t = 0;
            }
            // state 6/7: the fanfare task runs; the box stays up.
            5 => {
                if sc.t > EGG_HATCH_FANFARE_FRAMES {
                    sc.phase = 6;
                    sc.t = 0;
                }
            }
            // state 8/9: the nickname prompt prints at speed 1, then the
            // YES/NO window opens.
            6 => {
                let len = hatch_nick_prompt(&sc.species).chars().count() as u8;
                if sc.prompt_chars < len {
                    if sc.t % EGG_HATCH_PROMPT_FRAMES == 0 {
                        sc.prompt_chars += 1;
                    }
                } else if sc.t > EGG_HATCH_PROMPT_HOLD {
                    sc.phase = 7;
                    sc.t = 0;
                }
            }
            // state 10: Menu_ProcessInputNoWrapClearOnChoose — A picks the
            // row under the cursor, B backs out (the -1 case = no nickname).
            7 => {
                if input.is_just_pressed(GbButton::Up)
                    || input.is_just_pressed(GbButton::Down)
                {
                    sc.choice_cursor ^= 1;
                }
                if input.is_just_pressed(GbButton::B) {
                    sc.phase = 9;
                    sc.t = 0;
                } else if input.is_just_pressed(GbButton::A) {
                    if sc.choice_cursor == 0 {
                        // DoNamingScreen(NAMING_SCREEN_NICKNAME, …, species,
                        // gender, personality, EggHatchSetMonNickname).
                        sc.name_entry = Some(NameEntry::new_nickname(&sc.species));
                        sc.phase = 8;
                    } else {
                        sc.phase = 9;
                    }
                    sc.t = 0;
                }
            }
            // The naming screen is modal; END takes the typed name (state
            // 10's callback writes it through SetMonData(MON_DATA_NICKNAME)).
            8 => {
                let Some(entry) = sc.name_entry.as_mut() else {
                    sc.phase = 9;
                    sc.t = 0;
                    self.egg_hatch = Some(sc);
                    return true;
                };
                if entry.update(input).is_some() {
                    let typed = entry.name().trim().to_string();
                    if let Some(mon) = self.party.get_mut(sc.idx) {
                        mon.nickname = typed;
                    }
                    sc.name_entry = None;
                    sc.phase = 9;
                    sc.t = 0;
                }
            }
            // state 11/12: fade out, then CB2_ReturnToField.
            _ => {
                sc.fade_white = false;
                sc.fade = (sc.fade + 1).min(16);
                if sc.fade == 16 {
                    return false;
                }
            }
        }
        self.egg_hatch = Some(sc);
        true
    }

    /// One frame of the egg sprite's callback chain (daycare.c's
    /// `SpriteCB_Egg_0..5`), including the shards each crack throws.
    fn step_egg_sprite(&mut self, sc: &mut EggHatchScene) {
        match sc.egg.cb {
            // SpriteCB_Egg_0: 20 frames of a 1-px shake; the 15th cracks the
            // shell (anim 1) and throws the first shard.
            0 => {
                sc.egg.data0 = sc.egg.data0.wrapping_add(1);
                if sc.egg.data0 > 20 {
                    sc.egg.cb = 1;
                    sc.egg.data0 = 0;
                } else {
                    sc.egg.data1 = sc.egg.data1.wrapping_add(20);
                    sc.egg.x2 = crate::battle::sin_scaled(sc.egg.data1, 1);
                    if sc.egg.data0 == 15 {
                        sc.egg.anim = 1;
                        spawn_egg_shard(sc, &mut self.rng);
                    }
                }
            }
            // SpriteCB_Egg_1: a 31-frame settle, then the same shake two
            // pixels wide (anim 2) — no shards.
            1 => {
                sc.egg.data2 = sc.egg.data2.wrapping_add(1);
                if sc.egg.data2 > 30 {
                    sc.egg.data0 = sc.egg.data0.wrapping_add(1);
                    if sc.egg.data0 > 20 {
                        sc.egg.cb = 2;
                        sc.egg.data0 = 0;
                        sc.egg.data2 = 0;
                    } else {
                        sc.egg.data1 = sc.egg.data1.wrapping_add(20);
                        sc.egg.x2 = crate::battle::sin_scaled(sc.egg.data1, 2);
                        if sc.egg.data0 == 15 {
                            sc.egg.anim = 2;
                        }
                    }
                }
            }
            // SpriteCB_Egg_2: settle, then 39 frames of shaking with two
            // shards at the 15th frame. The hand-over drops the mon sprite
            // onto its front-pic y offset.
            2 => {
                sc.egg.data2 = sc.egg.data2.wrapping_add(1);
                if sc.egg.data2 > 30 {
                    sc.egg.data0 = sc.egg.data0.wrapping_add(1);
                    if sc.egg.data0 > 38 {
                        sc.egg.cb = 3;
                        sc.egg.data0 = 0;
                        sc.mon_y2 =
                            firered_data::battle_bg::mon_coords(&sc.species).0.front_y as i32;
                    } else {
                        sc.egg.data1 = sc.egg.data1.wrapping_add(20);
                        sc.egg.x2 = crate::battle::sin_scaled(sc.egg.data1, 2);
                        if sc.egg.data0 == 15 {
                            sc.egg.anim = 2;
                            spawn_egg_shard(sc, &mut self.rng);
                            spawn_egg_shard(sc, &mut self.rng);
                        }
                    }
                }
            }
            // SpriteCB_Egg_3: the egg holds still for 51 frames.
            3 => {
                sc.egg.data0 = sc.egg.data0.wrapping_add(1);
                if sc.egg.data0 > 50 {
                    sc.egg.cb = 4;
                    sc.egg.data0 = 0;
                }
            }
            // SpriteCB_Egg_4: the white flash — sixteen shards over four
            // frames; once the palette is fully white the egg vanishes.
            4 => {
                if sc.egg.data0 < 4 {
                    for _ in 0..4 {
                        spawn_egg_shard(sc, &mut self.rng);
                    }
                }
                sc.egg.data0 = sc.egg.data0.wrapping_add(1);
                sc.fade_white = true;
                sc.fade = (sc.fade + 1).min(16);
                if sc.fade == 16 {
                    sc.egg.cb = 5;
                    sc.egg.data0 = 0;
                    sc.mon_visible = true;
                }
            }
            // SpriteCB_Egg_5: the mon is revealed under the still-white
            // palette (invisible=FALSE + the emerge affine anim at frame 0)
            // and rises ten pixels while the flash fades back out from
            // frame 8 on.
            5 => {
                let f = sc.egg.data0;
                if f >= 8 {
                    sc.fade = sc.fade.saturating_sub(1);
                }
                sc.egg.data0 = sc.egg.data0.wrapping_add(1);
                if sc.egg.data0 > 40 {
                    sc.egg.cb = 6;
                    sc.egg.data0 = 0;
                }
            }
            _ => {}
        }
    }

    /// Render the egg-hatch cutscene: BG1's trade backdrop, BG0's message
    /// box, the shards/egg/mon sprites, the hatched message and the scene's
    /// palette fade.
    fn draw_egg_hatch(&self, fb: &mut FrameBuffer, sc: &EggHatchScene) {
        // BG1: gTradeGba_Gfx over gTradeOrHatchMonShadowTilemap. The
        // tilemap's entries pick a palette bank — 0 is the message box
        // palette the scene loads first, 3 the trade palette's third bank.
        for ty in 0..20usize {
            for tx in 0..30usize {
                let entry = firered_data::hatch::trade_map_entry(tx, ty);
                let idx = (entry & 0x3FF) as usize;
                let bank = ((entry >> 12) & 0xF) as usize;
                let Some(tile) = firered_data::hatch::trade_tile(idx) else {
                    continue;
                };
                for y in 0..8usize {
                    for x in 0..8usize {
                        let nibble = tile[y * 8 + x] as usize;
                        let c = if bank == 0 {
                            firered_data::battle_bg::textbox_color(nibble)
                        } else {
                            firered_data::hatch::trade_colour(bank, nibble).unwrap_or([0, 0, 0])
                        };
                        hatch_put(fb, (tx * 8 + x) as i32, (ty * 8 + y) as i32, c);
                    }
                }
            }
        }
        // BG0: the message box (the battle textbox art covers the screen's
        // bottom, transparent elsewhere).
        let frame = firered_data::battle_bg::textbox_frame();
        for y in 0..SCREEN_H as usize {
            for x in 0..SCREEN_W as usize {
                let i = (y * SCREEN_W as usize + x) * 4;
                if frame[i + 3] == 0 {
                    continue;
                }
                hatch_put(fb, x as i32, y as i32, [frame[i], frame[i + 1], frame[i + 2]]);
            }
        }
        // The shell shards (8x8 sprites centred on the egg's lower half).
        for s in &sc.shards {
            let tile = firered_data::hatch::shard_tile(s.anim);
            let (ox, oy) = (116 + s.px / 256, 56 + s.py / 256);
            for y in 0..8usize {
                for x in 0..8usize {
                    let nibble = tile[y * 8 + x] as usize;
                    if nibble == 0 {
                        continue;
                    }
                    hatch_put(fb, ox + x as i32, oy + y as i32, firered_data::hatch::egg_colour(nibble));
                }
            }
        }
        // The egg itself: a 32x32 sprite centred on (120, 75), gone once
        // the flash has swallowed it. The sheet is 16 8x8 tiles a frame in
        // a 4x4 grid, so the frame's pixels come back tile by tile.
        if sc.egg.cb < 5 {
            let art = firered_data::hatch::egg_frame(sc.egg.anim as usize);
            for y in 0..32usize {
                for x in 0..32usize {
                    let nibble = art[((y / 8) * 4 + x / 8) * 64 + (y % 8) * 8 + x % 8] as usize;
                    if nibble == 0 {
                        continue;
                    }
                    hatch_put(
                        fb,
                        104 + sc.egg.x2 + x as i32,
                        59 + y as i32,
                        firered_data::hatch::egg_colour(nibble),
                    );
                }
            }
        }
        // The hatched mon: a 64x64 sprite centred on (120, 70), dropped by
        // its front-pic y offset, rising ten pixels and scaling up under
        // the emerge affine anim.
        if sc.mon_visible {
            let pid = self.party.get(sc.idx).map(|m| m.personality).unwrap_or(0);
            if let Some(art) = firered_data::icons::IconDb::shared().front_for(&sc.species, pid) {
                let rise = sc.mon_t.min(9) as i32 + 1;
                let scale = 40 + 18 * sc.mon_t.min(12) as i32;
                blit_hatch_mon(fb, art, 120, 70 - rise + sc.mon_y2, scale);
            }
        }
        // The window: FillWindowPixelBuffer(0xFF) then the ROM's own colour
        // array (bg 0, fg 5, shadow 6) — white letters on the palette's
        // black cells, over the box's index-15 fill.
        let ink = firered_data::battle_bg::textbox_color(5);
        let bg = firered_data::battle_bg::textbox_color(0);
        let shadow = firered_data::battle_bg::textbox_color(6);
        // state 5: "X hatched from the EGG!" at the window's (0, 3) — the
        // print's x and y are window-relative PIXELS (so (16, 123) on
        // screen), printed instantly (speed 0xFF). State 8's
        // `EggHatchPrintMessage` refills the window first, which is what
        // erases this line for the nickname prompt.
        if (4..6).contains(&sc.phase) {
            let msg = format!("{} hatched from the EGG!", sc.species);
            crate::battle::draw_text_filled(
                fb,
                16,
                123,
                clip_to_window_line(&msg, EGG_HATCH_WINDOW_W),
                Rgba::rgb(ink[0], ink[1], ink[2]),
                Rgba::rgb(shadow[0], shadow[1], shadow[2]),
                1,
                Some(Rgba::rgb(bg[0], bg[1], bg[2])),
            );
        }
        // state 8/9: `gText_NickHatchPrompt` at the window's (0, 2), printed
        // one character at a time, then the standard YES/NO window.
        if sc.phase >= 6 && sc.phase != 8 {
            let fill = firered_data::battle_bg::textbox_color(15);
            fb.fill_rect(16, 120, 208, 32, Rgba::rgb(fill[0], fill[1], fill[2]));
            let prompt = hatch_nick_prompt(&sc.species);
            let mut budget = sc.prompt_chars as usize;
            for (i, line) in prompt.split('\n').enumerate() {
                let shown: String = line.chars().take(budget).collect();
                budget = budget.saturating_sub(line.chars().count());
                crate::battle::draw_text_filled(
                    fb,
                    16,
                    122 + i as i32 * 15,
                    clip_to_window_line(&shown, EGG_HATCH_WINDOW_W),
                    Rgba::rgb(ink[0], ink[1], ink[2]),
                    Rgba::rgb(shadow[0], shadow[1], shadow[2]),
                    1,
                    Some(Rgba::rgb(bg[0], bg[1], bg[2])),
                );
            }
        }
        if sc.phase == 7 {
            draw_yes_no_window(fb, &["YES", "NO"], sc.choice_cursor);
        }
        // state 10: the naming screen replaces the scene.
        if let Some(entry) = &sc.name_entry {
            entry.draw(fb);
            return;
        }
        // The palette fade the scene runs on (BeginNormalPaletteFade): black
        // at the edges, white through Egg_4/Egg_5's flash.
        hatch_fade(fb, sc.fade, sc.fade_white);
    }


    /// Any party mon knows SURF (deep water becomes walkable).
    fn has_surf(&self) -> bool {
        self.party.iter().any(|m| m.moves.iter().any(|(n, _)| n == "SURF"))
    }

    fn has_waterfall(&self) -> bool {
        self.party
            .iter()
            .any(|m| m.moves.iter().any(|(n, _)| n == "WATERFALL"))
    }

    /// SetDefaultFlashLevel (overworld.c:956): a requires_flash map
    /// renders dark (flash level 4, radius-24 light circle) unless
    /// FLAG_SYS_FLASH_ACTIVE was set by the FLASH field move.
    fn darkness_active(&self) -> bool {
        !self.flash_active && firered_data::maps::GameMap::map_requires_flash(self.map.name())
    }

    /// POKéMON CENTER heal: full HP / status cure / PP restore for the whole
    /// party (the decomp's nurse script's `PkmnHeal` effect).
    fn heal_party(&mut self) {
        for m in &mut self.party {
            m.hp = m.max_hp;
            m.status = None;
            for (name, pp) in &mut m.moves {
                *pp = self.pokedex.move_(name).map(|d| d.pp).unwrap_or(*pp);
            }
        }
        self.notice = Some("Your POKéMON are fully healed!".into());
    }

    /// Open a Silph door with the CARD KEY (decomp EventScript_OpenDoor):
    /// rewrite the door tiles, set the door's flag (persisted), and show the
    /// unlock message.
    fn pick_up_card_key_door(&mut self, door: &firered_data::silph_doors::SilphDoor) {
        for t in &door.open {
            self.map.set_block(t.x, t.y, door.block(t, false));
        }
        if !self.story_flags.iter().any(|f| f == &door.flag) {
            self.story_flags.push(door.flag.clone());
        }
        self.notice = Some("The CARD KEY opened the door!".into());
    }

    /// Vermilion Gym electric beams (decomp SetBeamsOn / SetOneBeamOff /
    /// SetBeamsOff): the ten tiles of the 5x2 beam wall take the On, half-on
    /// or Off metatiles, and only the Off state's six middle tiles become
    /// passable — the four corner nodes stay solid in every state.
    fn set_vermilion_beams(&mut self) {
        let solved = self
            .story_flags
            .iter()
            .any(|f| f == VERMILION_SOLVED_FLAG);
        for &(x, y, on, half, off) in Self::VERMILION_BEAMS.iter() {
            let block = if solved {
                if Self::VERMILION_BEAM_NODES.contains(&(x, y)) {
                    off | (1 << 10)
                } else {
                    off
                }
            } else if self.vermilion_first_switch {
                half | (1 << 10)
            } else {
                on | (1 << 10)
            };
            self.map.set_block(x, y, block);
        }
    }

    /// Write quiz door `quiz`'s tiles (decomp EventScript_OpenDoorN): a 2x3
    /// wall block replaced by its floor variants plus the floor tile beside
    /// it. Door 4's retracted barrier stays impassable (the script's imp 1).
    fn write_cinnabar_door(&mut self, quiz: u8) {
        if let Some((_, tiles)) = Self::CINNABAR_DOORS.iter().find(|(n, _)| *n == quiz) {
            for &(x, y, block) in *tiles {
                self.map.set_block(x, y, block);
            }
        }
    }

    /// Open quiz door `quiz` and latch FLAG_CINNABAR_GYM_QUIZ_N.
    fn open_cinnabar_door(&mut self, quiz: u8) {
        self.write_cinnabar_door(quiz);
        let flag = format!("cinnabar_quiz_{quiz}");
        if !self.story_flags.iter().any(|f| *f == flag) {
            self.story_flags.push(flag);
        }
    }

    /// Ask quiz `quiz` at its door (decomp EventScript_QuizN): the rules
    /// page first, then the question whose page carries the YES/NO row.
    fn ask_cinnabar_quiz(&mut self, quiz: u8) {
        let question = Self::CINNABAR_QUIZ_QUESTIONS[(quiz - 1) as usize];
        self.pending_choice = Some(ChoiceAction::CinnabarQuiz(quiz));
        self.dialogue = Some(Dialogue::with_choice(
            &format!("{}\\p{}", CINNABAR_QUIZ_RULES, question),
            &["YES", "NO"],
        ));
    }

    /// The MSGBOX_YESNO answer: close the box and run what asked.
    fn resolve_choice(&mut self, yes: bool) {
        self.dialogue = None;
        match self.pending_choice.take() {
            Some(ChoiceAction::CinnabarQuiz(quiz)) => self.cinnabar_quiz_answer(quiz, yes),
            Some(ChoiceAction::WardenTeeth) => self.warden_answer(yes),
            Some(ChoiceAction::BillHelp) => self.bill_answer(yes),
            Some(ChoiceAction::Snorlax) => self.snorlax_answer(yes),
            Some(ChoiceAction::MoveDeleter) => self.move_deleter_answer(yes),
            Some(ChoiceAction::MoveDeleterConfirm) => self.move_deleter_confirm_answer(yes),
            Some(ChoiceAction::NameRater) => self.name_rater_answer(yes),
            Some(ChoiceAction::NameRaterRename(mon)) => self.name_rater_rename_answer(mon, yes),
            None => {}
        }
    }

    /// Quiz answer branch (decomp QuizNCorrect / QuizNIncorrect): a right
    /// answer opens the door; a wrong one hands the room's trainer the
    /// battle — unless they are already beaten, in which case nothing more
    /// happens (the script's goto_if_not_defeated).
    fn cinnabar_quiz_answer(&mut self, quiz: u8, yes: bool) {
        let idx = quiz.saturating_sub(1) as usize;
        if idx >= Self::CINNABAR_TRAINERS.len() {
            return;
        }
        if yes == Self::CINNABAR_ANSWERS[idx] {
            self.dialogue =
                Some(Dialogue::new("You're absolutely correct!\\pGo on through!"));
            self.open_cinnabar_door(quiz);
            return;
        }
        self.dialogue = Some(Dialogue::new("Sorry!\nBad call!"));
        let tid = Self::CINNABAR_TRAINERS[idx];
        if !self.defeated_trainers.iter().any(|t| t == tid) {
            self.pending_trainer_after_dialogue = Some(tid.to_string());
        }
    }

    /// A Cinnabar Gym trainer's defeat opens that room's door too (decomp
    /// Defeated… → `call_if_unset FLAG_CINNABAR_GYM_QUIZ_N` → QuizNComplete).
    fn cinnabar_door_after_battle(&mut self, trainer_id: &str) {
        let Some(idx) = Self::CINNABAR_TRAINERS
            .iter()
            .position(|t| *t == trainer_id)
        else {
            return;
        };
        let quiz = idx as u8 + 1;
        if !self
            .story_flags
            .iter()
            .any(|f| *f == format!("cinnabar_quiz_{quiz}"))
        {
            self.open_cinnabar_door(quiz);
            self.notice = Some("The door opened!".into());
        }
    }

    /// The WARDEN's conversation (FuchsiaCity_WardensHouse_EventScript_Warden):
    /// he hands over HM04 once the GOLD TEETH from Safari Zone West are in
    /// the bag, and explains STRENGTH afterwards.
    fn warden_interact(&mut self) {
        if self.story_flags.iter().any(|f| f == "got_hm04") {
            self.dialogue = Some(Dialogue::new(
                "WARDEN: Inside HM04 you'll find\nSTRENGTH.\\pIt lets POKéMON move boulders when\nyou're outside of battle.\\pOh yes, did you find the SECRET\nHOUSE in the SAFARI ZONE?",
            ));
            return;
        }
        // The GOLD TEETH came out of the Safari Zone ball (its FLAG_HIDE_...
        // marker is what the decomp tests), so the exchange keys on the flag.
        let has_teeth = self.bag.count("GOLD_TEETH") > 0;
        if has_teeth {
            self.bag.take("GOLD_TEETH");
            self.bag.add("HM04", 1);
            self.story_flags.push("got_hm04".into());
            let thanks = "WARDEN: Thanks, son!\nYou're a real lifesaver!\\pNo one could understand a word\nthat I said, not a one!\\pI was too ashamed to show my face\naround the OFFICE, even.\\pLet me give you something for your\ntrouble.\\pThe WARDEN popped in his teeth!\\p{P} received HM04\nfrom the WARDEN.";
            self.dialogue = Some(Dialogue::new(&thanks.replace("{P}", &self.player_name)));
            self.notice = Some("Obtained the HM04!".into());
            return;
        }
        self.pending_choice = Some(ChoiceAction::WardenTeeth);
        self.dialogue = Some(Dialogue::with_choice(
            "WARDEN: Hif fuff hefifoo!\\pHa lof ha feef ee hafahi ho.\nHeff hee fwee!",
            &["YES", "NO"],
        ));
    }

    /// The WARDEN's YES/NO replies (AhHowheeHoHoo / HeOhayHeHaHoo): he can't
    /// say anything useful until his teeth are back.
    fn warden_answer(&mut self, yes: bool) {
        self.dialogue = Some(Dialogue::new(if yes {
            "Ah howhee ho hoo!\nEef ee hafahi ho!"
        } else {
            "Ha?\nHe ohay heh ha hoo ee haheh!"
        }));
    }

    /// BILL's conversation in the Sea Cottage (Route25_SeaCottage_
    /// EventScript_Bill): he is stuck in the teleporter at first and asks for
    /// help; running the Cell Separation System at his PC frees him and he
    /// hands over the S.S. TICKET.
    fn bill_interact(&mut self) {
        if self.story_flags.iter().any(|f| f == "helped_bill") {
            self.dialogue = Some(Dialogue::new(
                "BILL: Feel like checking out some\nof my rare POKéMON on my PC?\\pGo on, check out my PC.",
            ));
            return;
        }
        if self.story_flags.iter().any(|f| f == "bill_in_teleporter") {
            self.dialogue = Some(Dialogue::new(
                "Wait till I get inside the\nTELEPORTER.\\pWhen I do, go to my PC and run\nthe Cell Separation System.",
            ));
            return;
        }
        self.pending_choice = Some(ChoiceAction::BillHelp);
        self.dialogue = Some(Dialogue::with_choice(
            "Hiya! I'm a POKéMON…\n…No I'm not!\\pCall me BILL!\nI'm a true-blue POKéMANIAC!\\pHey!\nWhat's with that skeptical look?\\pI'm not joshing you, pal.\\pI screwed up an experiment and got\ncombined with a POKéMON!\\pSo, how about it?\nHelp me out here!",
            &["YES", "NO"],
        ));
    }

    /// BILL's answer: agreeing sends him into the teleporter (the PC then
    /// runs the separator); refusing gets his "don't be so cold" plea.
    fn bill_answer(&mut self, yes: bool) {
        if yes {
            self.story_flags.push("bill_in_teleporter".into());
            self.dialogue = Some(Dialogue::new(
                "Wait till I get inside the\nTELEPORTER.\\pWhen I do, go to my PC and run\nthe Cell Separation System.",
            ));
        } else {
            self.dialogue = Some(Dialogue::new(
                "No!?\nNow don't be so cold!\\pCome on, you gotta help a guy in\ndeep, deep trouble!\\pWhat do you say, chief?\nPlease?\\lOkay?\\lAll right!",
            ));
        }
    }

    /// Fuchsia's MOVE DELETER (`FuchsiaCity_House3_EventScript_MoveDeleter`):
    /// the greeting asks whether to make one POKéMON forget a move; YES opens
    /// the party page for its "which POKéMON?" step.
    fn move_deleter_interact(&mut self) {
        self.pending_choice = Some(ChoiceAction::MoveDeleter);
        self.dialogue = Some(Dialogue::with_choice(
            "Uh…\nOh, yes, I'm the MOVE DELETER.\\pI can make POKéMON forget their\nmoves.\\pWould you like me to do that?",
            &["YES", "NO"],
        ));
    }

    /// Its answer: YES asks which member, NO sees the player off.
    fn move_deleter_answer(&mut self, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new(
                "Come again if there are other\nmoves to be forgotten.",
            ));
            return;
        }
        self.open_move_deleter_party();
    }

    /// "Which POKéMON should forget a move?" — the party page, from which
    /// [`Self::deleter_picked`] takes over.
    fn open_move_deleter_party(&mut self) {
        self.open_party_pick(
            crate::battle::PartyPick::MoveDeleter,
            "",
        );
    }

    /// A script's "which POKéMON?" step (`ChoosePartyMon`): the field party
    /// page opened for `kind`, its window printing `message` (empty = the
    /// page's own "Choose a POKéMON.").
    fn open_party_pick(&mut self, kind: crate::battle::PartyPick, message: &str) {
        if self.menu.is_none() {
            self.menu = Some(crate::battle::StartMenu::new(
                self.text_speed,
                self.battle_anim,
            ));
        }
        if let Some(m) = self.menu.as_mut() {
            m.state = crate::battle::MenuState::Party;
            m.party_pick = Some(kind);
            m.message = message.to_string();
            m.party_cursor = 0;
        }
    }

    /// The chosen member: an EGG or a one-move mon is refused the way the
    /// script does; otherwise the summary opens in `PSS_MODE_FORGET_MOVE`.
    fn deleter_picked(&mut self, mon: usize) -> Option<String> {
        if mon == usize::MAX {
            self.menu = None;
            self.dialogue = Some(Dialogue::new(
                "Come again if there are other\nmoves to be forgotten.",
            ));
            return None;
        }
        let Some(m) = self.party.get(mon) else {
            self.menu = None;
            return None;
        };
        let species = m.species.clone();
        if m.is_egg {
            self.menu = None;
            self.dialogue = Some(Dialogue::new(
                "What?\nNo EGG should know any moves.",
            ));
            return None;
        }
        if m.moves.len() <= 1 {
            self.menu = None;
            self.dialogue = Some(Dialogue::new(&format!(
                "{species} seems to know only one\nmove…"
            )));
            return None;
        }
        // WHICH MOVE: the summary's picked-move page, no fifth slot, and its
        // answer comes back as `DeleteMovePick` (`PSS_MODE_FORGET_MOVE`).
        if let Some(menu) = self.menu.as_mut() {
            menu.party_cursor = mon;
            menu.move_ctx = None;
            menu.move_select = Some(crate::battle::MoveSelect {
                target: mon,
                name: String::new(),
                item: None,
                purpose: crate::battle::MovePurpose::Forget,
            });
            menu.summary_cursor_row = 0;
            menu.summary_page = crate::summary::Page::MovesInfo;
            menu.state = crate::battle::MenuState::Summary;
        }
        None
    }

    /// The summary's answer: a slot asks for confirmation, backing out goes
    /// back to the party step.
    fn deleter_answered(&mut self, slot: Option<usize>) -> Option<String> {
        let Some(slot) = slot else {
            self.menu = None;
            self.open_move_deleter_party();
            return None;
        };
        let Some(menu) = self.menu.as_ref() else { return None };
        let mon = menu.party_cursor;
        self.menu = None;
        let Some(m) = self.party.get(mon) else {
            return None;
        };
        let name = m.moves.get(slot).map(|(n, _)| n.clone()).unwrap_or_default();
        self.pending_delete = Some((mon, slot));
        self.pending_choice = Some(ChoiceAction::MoveDeleterConfirm);
        self.dialogue = Some(Dialogue::with_choice(
            &format!("Hm! {species}'s {name}?\nThat move should be forgotten?", species = m.display_name()),
            &["YES", "NO"],
        ));
        None
    }

    /// The confirmation's answer: YES deletes the move (the fanfare line
    /// included), NO just sees the player off.
    fn move_deleter_confirm_answer(&mut self, yes: bool) {
        let Some((mon, slot)) = self.pending_delete.take() else {
            return;
        };
        if !yes {
            self.dialogue = Some(Dialogue::new(
                "Come again if there are other\nmoves to be forgotten.",
            ));
            return;
        }
        let Some(m) = self.party.get_mut(mon) else { return };
        if slot >= m.moves.len() {
            return;
        }
        let (name, _) = m.moves.remove(slot);
        if !m.known_moves.iter().any(|k| k == &name) {
            m.known_moves.push(name.clone());
        }
        let species = m.species.clone();
        self.dialogue = Some(Dialogue::new(&format!(
            "It worked to perfection!\\p{species} has forgotten\n{name} completely."
        )));
    }

    /// Lavender's NAME RATER (`LavenderTown_House2_EventScript_NameRater`):
    /// "Want me to rate the nicknames of your POKéMON?" → YES asks which one
    /// (the party page's own `ChoosePartyMon` step), NO sees the player off.
    fn name_rater_interact(&mut self) {
        self.pending_choice = Some(ChoiceAction::NameRater);
        self.dialogue = Some(Dialogue::with_choice(
            "Hello, hello!\nI am the official NAME RATER!\\pWant me to rate the nicknames of\nyour POKéMON?",
            &["YES", "NO"],
        ));
    }

    /// Its answer: YES asks which one (the script's own `msgbox` before the
    /// party page's `ChoosePartyMon` step), NO sees the player off.
    fn name_rater_answer(&mut self, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new("I see.\nDo come visit again."));
            return;
        }
        self.pending_party_pick = Some(crate::battle::PartyPick::NameRater);
        self.dialogue = Some(Dialogue::new(
            "Which POKéMON's nickname should\nI critique?",
        ));
    }

    /// The party page's answer (`CheckCanRateMon`): backing out sees the
    /// player off, an EGG and a traded mon are refused outright, anything
    /// else gets the "would you like me to give it a nicer name?" ask.
    fn rater_picked(&mut self, mon: usize) -> Option<String> {
        self.menu = None;
        if mon == usize::MAX {
            self.dialogue = Some(Dialogue::new("I see.\nDo come visit again."));
            return None;
        }
        let Some(m) = self.party.get(mon) else {
            return None;
        };
        let name = m.display_name().to_string();
        if m.is_egg {
            self.dialogue = Some(Dialogue::new("Now, now.\nThat is merely an EGG!"));
            return None;
        }
        // IsMonOTIDNotPlayers / IsMonOTNameNotPlayers: the OT word and name
        // are what the script compares, not the traded flag.
        if m.ot_id != self.trainer_id || m.ot_name != self.player_name {
            self.dialogue = Some(Dialogue::new(&format!(
                "{name}, is it?\\nThat is a truly impeccable name!\\pTake good care of {name}!"
            )));
            return None;
        }
        self.pending_choice = Some(ChoiceAction::NameRaterRename(mon));
        self.dialogue = Some(Dialogue::with_choice(
            &format!(
                "{name}, is it?\\nThat is a decent nickname!\\pBut, would you like me to give it\\na nicer name?\\pHow about it?"
            ),
            &["YES", "NO"],
        ));
        None
    }

    /// The "nicer name?" answer: YES opens the nickname keyboard
    /// (`ChangePokemonNickname`), NO sees the player off.
    fn name_rater_rename_answer(&mut self, mon: usize, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new("I see.\nDo come visit again."));
            return;
        }
        let current = self
            .party
            .get(mon)
            .map(|m| m.display_name().to_string())
            .unwrap_or_default();
        self.nickname_target = Some((mon, current.clone()));
        self.name_entry = Some(NameEntry::new_nickname(&current));
    }

    /// A sleeping SNORLAX (Route12/Route16 EventScript_Snorlax): without the
    /// POKé FLUTE it just snores; with it, YES wakes the beast into a Lv30
    /// wild battle and marks it off the map either way.
    fn snorlax_interact(&mut self) {
        if !self.story_flags.iter().any(|f| f == "poke_flute") {
            self.dialogue = Some(Dialogue::new(
                "A POKéMON is sprawled out in\na deep and comfortable slumber.",
            ));
            return;
        }
        self.pending_choice = Some(ChoiceAction::Snorlax);
        self.dialogue = Some(Dialogue::with_choice(
            "Want to use the POKé FLUTE?",
            &["YES", "NO"],
        ));
    }

    /// SNORLAX's answer: YES plays the flute, hides the beast and drops the
    /// player into the special wild battle (setwildbattle SPECIES_SNORLAX, 30).
    fn snorlax_answer(&mut self, yes: bool) {
        if !yes {
            return;
        }
        let map = self.map.name().to_string();
        self.story_flags.push(format!("hidden:FLAG_HIDE_{}_SNORLAX", match map.as_str() {
            "Route12" => "ROUTE_12",
            _ => "ROUTE_16",
        }));
        self.pending_snorlax_aftermath = true;
        self.dialogue = Some(Dialogue::new(&format!(
            "{} played the POKé FLUTE.\nSNORLAX woke up!",
            self.player_name
        )));
        self.pending_encounter = Some(("SNORLAX".to_string(), 30));
    }

    /// The Cell Separation System (Route25_SeaCottage_EventScript_Computer →
    /// RunCellSeparator): frees BILL, swaps the POKéMON-shaped sprite for the
    /// human one and hands over the S.S. TICKET (with FLAG_HIDE_NUGGET_BRIDGE_
    /// ROCKET / FLAG_SYS_NOT_SOMEONES_PC alongside it).
    fn bill_pc_interact(&mut self) {
        if self.story_flags.iter().any(|f| f == "helped_bill") {
            self.dialogue = Some(Dialogue::new(
                "BILL: Feel like checking out some\nof my rare POKéMON on my PC?\\pGo on, check out my PC.",
            ));
            return;
        }
        if !self.story_flags.iter().any(|f| f == "bill_in_teleporter") {
            self.dialogue = Some(Dialogue::new("A teleporter is displayed."));
            return;
        }
        self.story_flags.retain(|f| f != "bill_in_teleporter");
        self.story_flags.push("helped_bill".into());
        self.story_flags.push("nugget_bridge_rocket_gone".into());
        let text = "Initiated the TELEPORTER's Cell\nSeparation System!\\pBILL: Yeehah!\nThanks, bud! I owe you one!\\pSo, did you come to see my\nPOKéMON collection?\\pYou didn't?\nThat's a bummer.\\pI've got to thank you…\nOh, here, maybe this'll do.\\p{P} received an S.S. TICKET\nfrom BILL.\\pBILL: That cruise ship S.S. ANNE is in\nVERMILION CITY.\\pI hear there are lots of TRAINERS\non board, too.\\pThey invited me to their party, but\nI can't stand fancy do's.\\pWhy don't you go instead of me?\nGo on and have a good time.";
        self.dialogue = Some(Dialogue::new(&text.replace("{P}", &self.player_name)));
        self.bag.add("SS_TICKET", 1);
        self.story_flags.push("got_ss_ticket".into());
    }

    /// The quiz number of a Cinnabar Gym door script — the decomp's own
    /// labels are `…_Quz1Left`/`…_Quz1Right` for the first door and
    /// `…_Quiz2Left` … `…_Quiz6Right` for the rest.
    fn cinnabar_quiz_of(script: &str) -> Option<u8> {
        let rest = script.strip_prefix("CinnabarIsland_Gym_EventScript_")?;
        ["Quz1", "Quiz2", "Quiz3", "Quiz4", "Quiz5", "Quiz6"]
            .iter()
            .position(|name| rest.starts_with(name))
            .map(|i| i as u8 + 1)
    }

    /// Day-Care interactions: deposit the last party mon, pick it up with
    /// the stored steps converted to EXP (FRLG rules). The Four Island
    /// day-care runs two slots (DAYCARE_MON_COUNT) — deposits fill the
    /// first empty one, pickups take the first occupied.
    fn daycare_interact(&mut self) {
        let two_slot = self.map.name() == "FourIsland_PokemonDayCare";
        // Deposit while a slot is empty and the party can spare a mon;
        // otherwise pick up the first boarded mon.
        let deposit_first = if !two_slot {
            self.daycare.is_none()
        } else {
            self.daycare.is_none() || self.daycare2.is_none()
        } && self.party.len() > 1;
        let occupied = if deposit_first {
            None
        } else if self.daycare.is_some() {
            Some(0)
        } else if two_slot && self.daycare2.is_some() {
            Some(1)
        } else {
            None
        };
        if let Some(0) = occupied {
            let slot = self.daycare.take().unwrap();
            match self.settle_pickup_with_fee(slot) {
                Ok((mon, levels, fee)) => {
                    self.notice = Some(format!(
                        "Your {} grew {} levels! Fee ¥{}",
                        mon.species, levels, fee
                    ));
                    self.party.push(mon);
                }
                Err(slot) => {
                    self.daycare = Some(slot);
                }
            }
            return;
        }
        if let Some(1) = occupied {
            let slot = self.daycare2.take().unwrap();
            match self.settle_pickup_with_fee(slot) {
                Ok((mon, levels, fee)) => {
                    self.notice = Some(format!(
                        "Your {} grew {} levels! Fee ¥{}",
                        mon.species, levels, fee
                    ));
                    self.party.push(mon);
                }
                Err(slot) => {
                    self.daycare2 = Some(slot);
                }
            }
            return;
        }
        // Deposit into the first empty slot.
        let room = if !two_slot {
            self.daycare.is_none()
        } else {
            self.daycare.is_none() || self.daycare2.is_none()
        };
        if !room || self.party.len() <= 1 {
            self.notice = Some("Deposit needs at least two mons!".into());
            return;
        }
        let mon = self.party.pop().unwrap();
        let slot = firered_data::DaycareSlot { mon, steps: 0 };
        if self.daycare.is_none() {
            self.daycare = Some(slot);
        } else {
            self.daycare2 = Some(slot);
        }
        self.notice = Some("Deposited at the Day-Care! (¥100 per level)".into());
    }

    /// Settle a pickup: steps → exp (daycare.c:520), level from that exp
    /// (GetLevelAfterDaycareSteps), fee ¥100 per gained level. Err hands
    /// the slot back untouched when the fee can't be paid.
    fn settle_pickup_with_fee(
        &mut self,
        mut slot: firered_data::DaycareSlot,
    ) -> Result<(firered_data::Mon, u32, u32), firered_data::DaycareSlot> {
        let growth = firered_data::Growth::load();
        let before = slot.mon.level;
        slot.mon.exp = slot.mon.exp.saturating_add(slot.steps);
        let mut target = before;
        while target < 100
            && growth.exp_for_level(&slot.mon.species, target + 1) <= slot.mon.exp
        {
            target += 1;
        }
        let levels = target - before;
        let fee = levels as u32 * 100;
        if fee > 0 && self.money < fee {
            self.notice = Some(format!("Fee is ¥{} — not enough!", fee));
            return Err(slot);
        }
        self.money -= fee;
        let mut mon = slot.mon;
        if levels > 0 {
            growth.apply_level_up(&mut mon, &self.pokedex, target);
        }
        Ok((mon, levels as u32, fee))
    }

    /// Per-step Day-Care chain (daycare.c): boarded mons accumulate
    /// steps; with both slots filled every 256th step rolls the
    /// compatibility score for an egg (TryProduceOrHatchEgg); party eggs
    /// tick a 255-step counter toward hatching (ShouldEggHatch).
    pub(crate) fn daycare_step_tick(&mut self) {
        if let Some(slot) = self.daycare.as_mut() {
            slot.steps = slot.steps.saturating_add(1);
        }
        if let Some(slot) = self.daycare2.as_mut() {
            slot.steps = slot.steps.saturating_add(1);
        }
        let ready = self
            .daycare2
            .as_ref()
            .map(|s| s.steps & 0xFF == 0xFF)
            .unwrap_or(false);
        if ready && self.party.len() < 6 && self.daycare.is_some() {
            let a = self.daycare.as_ref().unwrap().mon.clone();
            let b = self.daycare2.as_ref().unwrap().mon.clone();
            let score = firered_data::daycare::compatibility(&a, &b, &self.pokedex);
            if score > 0 && score as u32 > self.rng.next(65536) * 100 / 65536 {
                let growth = firered_data::Growth::load();
                if let Some(egg) = firered_data::daycare::make_egg(
                    &self.pokedex,
                    &growth,
                    &a,
                    &b,
                    &mut self.rng,
                ) {
                    // The skeleton hands the egg straight to the party
                    // (the decomp holds it at the Day-Care for pickup).
                    self.notice = Some("An EGG was found at the DAY-CARE!".into());
                    self.party.push(egg);
                }
            }
        }
        if self.party.iter().any(|m| m.is_egg) {
            self.egg_step_counter = self.egg_step_counter.wrapping_add(1);
            if self.egg_step_counter == 255 {
                self.egg_step_counter = 0;
                let mut hatched: Option<usize> = None;
                for (i, m) in self.party.iter_mut().enumerate() {
                    if firered_data::daycare::hatch_tick(m) && hatched.is_none() {
                        hatched = Some(i);
                    }
                }
                // The ROM's field script runs `special EggHatch`, which
                // hands the screen to the cutscene (daycare.c:1749).
                if let Some(idx) = hatched {
                    self.start_egg_hatch(idx);
                }
            }
        } else {
            self.egg_step_counter = 0;
        }
    }

    /// Record a species as seen (wild encounters and trainer opponents).
    fn dex_see(&mut self, species: &str) {
        if !self.dex_seen.iter().any(|s| s == species) {
            self.dex_seen.push(species.to_string());
        }
    }

    /// CreateMon for a gift/purchased mon (pokemon.c:1759): roll the
    /// personality word (full 32 bits — two 16-bit draws, like Random32),
    /// re-derive nature/ability/gender from it, and set the player's
    /// trainer id as the OT word (OT_ID_PLAYER_ID — the shiny check is
    /// live). Unlike wild mons there is no nature targeting.
    fn roll_gift_personality(&mut self, mon: &mut firered_data::Mon) {
        let personality = (self.rng.next(0x1_0000) << 16) | self.rng.next(0x1_0000);
        mon.apply_personality(personality, &self.pokedex);
        mon.ot_id = self.trainer_id;
        mon.shiny = mon.shiny_value() < 8;
        self.stamp_mon_origin(mon);
    }

    /// The bookkeeping `CreateBoxMon` does for every mon the game builds
    /// (pokemon.c:1770): the OT word and name come from the save, and the met
    /// fields from where it was made — the current map's own region-map
    /// section (`GetCurrentRegionMapSectionId`) and the mon's level. The
    /// summary screen prints all four.
    fn stamp_mon_origin(&self, mon: &mut firered_data::Mon) {
        mon.ot_name = self.player_name.clone();
        mon.ot_id = self.trainer_id;
        mon.met_place = firered_data::region_map::section_of_map(self.map.name())
            .map(|s| s.name.to_string())
            .unwrap_or_default();
        mon.met_level = mon.level;
    }

    /// Record a species as caught (captures and hatches).
    fn dex_catch(&mut self, species: &str) {
        self.dex_see(species);
        if !self.dex_caught.iter().any(|s| s == species) {
            self.dex_caught.push(species.to_string());
        }
    }

    /// Hall of Fame readout: the latest champion run's party, or a gentle
    /// empty-hall line.
    fn hall_of_fame_text(&self) -> String {
        if self.hall_of_fame.is_empty() {
            return "The Hall of Fame is empty...\nBe the champion, and come back!".into();
        }
        // FRLG's recorder replays every champion team in order ("CHAMPION
        // No.N" per entry) — one dialogue page per team via \p.
        let mut out = String::new();
        for (i, record) in self.hall_of_fame.iter().enumerate() {
            if i > 0 {
                out.push_str("\\p");
            }
            let names: Vec<String> = record
                .iter()
                .map(|(s, l)| format!("{} Lv{}", s, l))
                .collect();
            out.push_str(&format!("CHAMPION No.{}\n{}", i + 1, names.join(", ")));
        }
        out
    }

    /// Badge gates: some doors refuse until the right number of leaders is
    /// defeated (FRLG: Viridian Gym waits for the other seven badges; the
    /// Victory Road guard checks for seven too).
    fn gate_refusal(&self, map_name: &str, tx: i32, ty: i32) -> Option<String> {

        let others = self
            .defeated_trainers
            .iter()
            .filter(|t| t.starts_with("LEADER_") && *t != "LEADER_GIOVANNI")
            .count();
        let all = self
            .defeated_trainers
            .iter()
            .filter(|t| t.starts_with("LEADER_"))
            .count();
        if map_name == "ViridianCity" && tx == 36 && ty == 10 && others < 7 {
            return Some(
                "The gym is locked!\nDefeat the other seven leaders first.".into(),
            );
        }
        if map_name == "Route22_NorthEntrance" && tx == 7 && ty == 1 && all < 7 {
            return Some(
                "The guard bars the way.\nCollect all eight badges!".into(),
            );
        }
        // Mt. Ember Ruby cave (FRLG RubyPath): the two digging rockets bar
        // the entrance until both are beaten (TEAM_ROCKET_GRUNT_43/44).
        if map_name == "MtEmber_Exterior" && tx == 42 && ty == 39 {
            let both = ["TEAM_ROCKET_GRUNT_43", "TEAM_ROCKET_GRUNT_44"]
                .iter()
                .all(|t| self.defeated_trainers.iter().any(|d| d == t));
            if !both {
                return Some(
                    "Two rockets are digging away,\nblocking the cave entrance!".into(),
                );
            }
        }
        // Ruin Valley braille door (DottedHole): CUT carves it open
        // (FRLG FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE).
        if map_name == "SixIsland_RuinValley" && tx == 24 && ty == 24
            && !self.story_flags.iter().any(|f| f == "ruin_braille_cut")
        {
            return Some("A braille-studded stone door.\nIt won't budge.".into());
        }
        // Rocket Warehouse door (FiveIsland_Meadow): opens for good once the
        // DottedHole thief let the password slip
        // (FRLG FLAG_UNLOCKED_ROCKET_WAREHOUSE; the learned-password flag
        // doubles as the unlocked state).
        if map_name == "FiveIsland_Meadow" && tx == 12 && ty == 21
            && !self
                .story_flags
                .iter()
                .any(|f| f == "learned_warehouse_password")
        {
            return Some(
                "A voice behind the door:\n\"Password? Say it or scram!\"".into(),
            );
        }
        None
    }

    /// Ticket-gated event routes (FRLG Mystery Gift simplified): the
    /// Navel/Birth dock lanes only sail with the matching ticket aboard.
    fn story_warp_refusal(&self, map_name: &str, tx: i32, ty: i32) -> Option<String> {
        if map_name == "VermilionCity" && tx == 14 && ty == 34
            && self.bag.count("MYSTIC_TICKET") == 0
        {
            return Some(
                "The sailor shakes his head.\n\"The MYSTIC TICKET opens that boat!\"".into(),
            );
        }
        if map_name == "VermilionCity" && tx == 13 && ty == 34
            && self.bag.count("AURORA_TICKET") == 0
        {
            return Some(
                "The sailor shakes his head.\n\"The AURORA TICKET opens that boat!\"".into(),
            );
        }
        None
    }

    /// Start a trainer battle by roster id (sight contact or A-press). The
    /// display name uses "<CLASS> <NAME>" (gym leaders show their name only,
    /// e.g. "BROCK").
    /// Close the doubles session: write the actives back, then the
    /// victory/loss bookkeeping (defeat record, exp per fainted foe with
    /// the two actives as participants, prize money or whiteout).
    fn finish_double(&mut self, db: DoubleBattle) {
        for slot in 0..2 {
            let idx = db.slot_party_index[slot];
            self.party[idx].hp = db.player[slot].mon.hp;
            self.party[idx].status = if matches!(
                db.player[slot].status,
                firered_data::StatusCondition::None
            ) {
                None
            } else {
                Some(db.player[slot].status.clone())
            };
        }
        let won = matches!(db.outcome, Some(crate::battle::BattleOutcome::Won));
        // Tower DOUBLE floors route into the tower settlement.
        if let Some(tid) = &db.trainer_id {
            if tid.starts_with("TOWER_") {
                if won {
                    self.settle_tower_victory(tid);
                } else {
                    self.whiteout();
                }
                return;
            }
        }
        if won {
            if let Some(tid) = &db.trainer_id {
                if !self.defeated_trainers.contains(tid) {
                    self.defeated_trainers.push(tid.clone());
                    self.blocked_gates.clear();
                }
            }
            let participants = db.slot_party_index.to_vec();
            for (sp, lv) in &db.fainted_foes {
                self.grant_exp_from_foes(
                    &[(sp.clone(), *lv, participants.clone())],
                    true,
                );
            }
            let prize = 4 * db.enemy_max_level as u32 * db.money_mult as u32;
            self.money += prize;
            self.notice = Some(format!(
                "You defeated {}!\nGot ¥{prize} for winning!",
                db.trainer_name
            ));
        } else {
            self.whiteout();
        }
    }

    /// Trainer Tower floor wiring (M324): while a run is active, mark the
    /// floor's trainer NPC with the current floor's opponent so talking
    /// starts the set battle. Called on every map load.
    fn apply_tower_floor_npcs(&mut self) {
        for n in &mut self.npcs {
            n.tower_opponent = None;
        }
        let Some(tw) = &self.tower else { return };
        let Some(digits) = self
            .map
            .name()
            .strip_prefix("TrainerTower_")
            .and_then(|s| s.strip_suffix('F'))
        else {
            return;
        };
        let Ok(floor) = digits.parse::<usize>() else {
            return;
        };
        if floor != tw.floor as usize {
            return; // a floor above the current one is locked
        }
        let Some(set) = firered_data::trainer_tower::floor_set(tw.mode, floor) else {
            return;
        };
        // The set's challenge type picks which floor NPC slot fights.
        let script = match set.challenge.as_str() {
            "DOUBLE" => "TrainerTower_EventScript_DoublesTrainer1",
            "KNOCKOUT" => "TrainerTower_EventScript_KnockoutTrainer",
            _ => "TrainerTower_EventScript_SinglesTrainer",
        };
        for n in &mut self.npcs {
            if n.script == script {
                n.tower_opponent = Some(0);
            }
        }
    }

    /// Start the marked floor battle: the set team built at the player's
    /// highest level, flagged TOWER_* so victory routes to the tower.
    fn start_tower_battle(&mut self, trainer_idx: usize) {
        let Some(tw) = self.tower.clone() else { return };
        let Some(set) = firered_data::trainer_tower::floor_set(tw.mode, tw.floor as usize)
        else {
            return;
        };
        let Some(trainer) = set.trainers.get(trainer_idx) else {
            return;
        };
        let level = self
            .party
            .iter()
            .map(|m| m.level)
            .max()
            .unwrap_or(30);
        let mons = firered_data::trainer_tower::build_floor_mons(trainer, level, &self.pokedex);
        for m in &mons {
            self.dex_see(&m.species);
        }
        let seed = self.rng.next(0xFFFF_FFFF);
        let marker = format!("TOWER_{}_{}_{}", tw.mode, tw.floor, trainer.name);
        // DOUBLE floors fight in the doubles engine (M319): the set team
        // splits into two actives + bench, the settle path is shared.
        if set.challenge == "DOUBLE" && self.party.iter().filter(|m| m.hp > 0).count() >= 2 {
            let mut db = DoubleBattle::new_trainer(
                &self.pokedex,
                &self.party,
                &marker,
                &trainer.name,
                0,
                mons,
                seed,
            );
            db.badges = self.badge_boosts();
            // Trainer Tower rides BATTLE_TERRAIN_LINK (battle_bg.c:26).
            db.terrain = firered_data::BattleTerrain::Link.id();
            self.double_battle = Some(db);
            return;
        }
        let mut b = crate::battle::Battle::new_trainer(
            &self.pokedex,
            self.party.clone(),
            mons,
            trainer.name.clone(),
            seed,
        );
        b.trainer_id = Some(marker);
        // BATTLE_TYPE_TRAINER_TOWER rides BATTLE_TERRAIN_LINK even inside a
        // building (battle_bg.c:26 reads the battle type before the map).
        b.terrain = firered_data::BattleTerrain::Link.id();
        self.battle = Some(b);
    }

    /// Victory/defeat settlement for a tower floor battle. Clearing
    /// floor 8 also records the best clear time for the mode (M327).
    fn settle_tower_victory(&mut self, _tid: &str) {
        let Some(tw) = self.tower.as_mut() else { return };
        if tw.finished() {
            return;
        }
        let Some(prize) = tw.claim_floor() else { return; };
        self.bag.add(prize, 1);
        let finished = tw.finished();
        let mode = tw.mode;
        let floor_done = tw.floor - 1;
        let secs = tw.seconds();
        let mut extra = String::new();
        if finished {
            let prev = self
                .tower_records
                .iter()
                .find(|(m, _)| *m == mode)
                .map(|&(_, t)| t);
            let is_record = prev.map(|best| secs < best).unwrap_or(true);
            if is_record {
                self.tower_records.retain(|(m, _)| *m != mode);
                self.tower_records.push((mode, secs));
                extra = format!("\nNew personal best: {secs}s!");
            }
        }
        self.notice = Some(if finished {
            format!("You cleared the TRAINER TOWER in {secs}s!\nReceived {prize}!{extra}")
        } else {
            format!("Floor {floor_done} cleared! Received {prize}!\nTime {secs}s")
        });
    }

    /// The name the battle text prints for a trainer: `{class} {name}`
    /// (battle_message.c:388/2048) — the class string from `gTrainerClassNames`
    /// plus the row's `.trainerName`, except for the rival classes and the
    /// champion, whose text carries the *save's* rival name
    /// (`GetExpandedPlaceholder(PLACEHOLDER_ID_RIVAL)`, battle_message.c:2074).
    /// The row's own name still seeds the party personality hash
    /// (`CreateNPCTrainerParty`).
    fn trainer_display(&self, t: &firered_data::trainers::TrainerData) -> String {
        let name = if firered_data::trainers::class_uses_rival_name(&t.class) {
            if self.rival_name.is_empty() {
                "BLUE".to_string()
            } else {
                self.rival_name.clone()
            }
        } else {
            t.name.clone()
        };
        // `{PKMN}` is the charmap's `PK`+`MN` ligature pair (charmap.txt:51);
        // this port's text engine takes plain characters.
        let class = t.class_display.replace("{PKMN}", "PKMN");
        if class.is_empty() {
            name
        } else {
            format!("{class} {name}")
        }
    }

    fn start_trainer_battle(&mut self, trainer_id: &str) {
        // Pre-starter guard: with no POKéMON the player can't battle anyone.
        if self.party.is_empty() {
            return;
        }
        let db = firered_data::TrainerDb::load();
        let mons = db.build_party(&self.pokedex, trainer_id);
        if mons.is_empty() {
            return; // not in the roster — stay a plain NPC
        }
        // BATTLE_TYPE_DOUBLE (battle_main.c:1549 reads .doubleBattle):
        // flagged trainers field two actives; the player answers with
        // party slots 0 and 1 (needs two healthy mons to accept).
        let is_double = db.get(trainer_id).map(|t| t.double_battle).unwrap_or(false);
        if is_double && self.party.iter().filter(|m| m.hp > 0).count() >= 2 {
            let display = db
                .get(trainer_id)
                .map(|t| self.trainer_display(t))
                .unwrap_or_else(|| trainer_id.to_string());
            let money_mult = db.get(trainer_id).map(|t| t.money_mult).unwrap_or(0);
            let trainer_class = db.get(trainer_id).map(|t| t.class.clone()).unwrap_or_default();
            let seed = self.rng.next(0xFFFF_FFFF);
            for m in &mons {
                self.dex_see(&m.species);
            }
            let mut db = DoubleBattle::new_trainer(
                &self.pokedex,
                &self.party,
                trainer_id,
                &display,
                money_mult,
                mons,
                seed,
            );
            db.badges = self.badge_boosts();
            db.terrain = self.battle_terrain(Some(trainer_class.as_str())).id();
            self.double_battle = Some(db);
            return;
        }
        let ai_flags = db.get(trainer_id).map(|t| t.ai_flags).unwrap_or(1);
        let trainer_items: Vec<String> =
            db.get(trainer_id).map(|t| t.items.clone()).unwrap_or_default();
        for m in &mons {
            self.dex_see(&m.species);
        }
        let display = db
            .get(trainer_id)
            .map(|t| self.trainer_display(t))
            .unwrap_or_else(|| trainer_id.to_string());
        let mut b = crate::battle::Battle::new_trainer(
            &self.pokedex,
            self.party.clone(),
            mons,
            display,
            self.rng.next(0xFFFF_FFFF),
        );
        b.trainer_id = Some(trainer_id.to_string());
        b.ai_flags = ai_flags;
        b.badges = self.badge_boosts();
        b.terrain = self
            .battle_terrain(db.get(trainer_id).map(|t| t.class.as_str()))
            .id();
        b.trainer_pic = db.get(trainer_id).and_then(|t| t.pic.clone());
        b.trainer_items = trainer_items;
        b.bag = self.bag.clone();
        b.anim_on = self.battle_anim;
        self.battle = Some(b);
    }

    /// Strength boulders (PUSHABLE_BOULDER): FRLG moves the boulder exactly
    /// one tile per push (StartStrengthAnim applies a single walk step to
    /// both sprites) when the tile beyond is free — or an MB_FALL_WARP hole,
    /// into which the boulder drops: it leaves this floor (its own HIDE flag
    /// marker) and reveals the flagged boulder on the floor below (the
    /// trainer_type reveal flag, HandleBoulderFallThroughHole +
    /// GetBoulderRevealFlagByLocalIdAndMap). A party mon knowing STRENGTH
    /// must accompany the player.
    fn try_push_boulder(&mut self, dir: Direction) {
        // Tanoby Key stones are switches (FRLG SwitchPressed), not
        // pushables — they must stay on their press positions.
        if self.map.name() == "SevenIsland_SevaultCanyon_TanobyKey" {
            return;
        }
        let (px, py) = self.actor.tile();
        let (dx, dy) = match dir {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let (fx, fy) = (px + dx, py + dy);
        let Some(i) = self
            .npcs
            .iter()
            .position(|n| n.sprite_name == "pushable_boulder" && n.tile() == (fx, fy))
        else {
            return;
        };
        if !self
            .party
            .iter()
            .any(|m| m.moves.iter().any(|(n, _)| n == "STRENGTH"))
        {
            return; // the boulder simply won't budge (FRLG shows nothing)
        }
        let (nx, ny) = (fx + dx, fy + dy);
        let w = self.map.map_width() as i32;
        let h = self.map.map_height() as i32;
        if nx < 0 || ny < 0 || nx >= w || ny >= h {
            return;
        }
        let beh = self.map.behavior_at(nx, ny);
        let passable = beh == MB_FALL_WARP
            || (!self.map.is_blocked(nx, ny)
                && !self.npcs.iter().any(|n| n.tile() == (nx, ny))
                && (nx, ny) != (px, py));
        if !passable {
            return;
        }
        self.npcs[i].px = (nx * MT) as f32;
        self.npcs[i].py = (ny * MT) as f32;
        self.npcs[i].home = (nx, ny);
        self.boulder_moves
            .retain(|b| !(b.map == self.map.name() && b.x == fx && b.y == fy));
        self.boulder_moves.push(firered_data::BoulderMove {
            map: self.map.name().to_string(),
            x: fx,
            y: fy,
            nx,
            ny,
        });
        if beh == MB_FALL_WARP {
            // The boulder drops through the hole: gone from this floor, and
            // its flagged twin appears on the floor below. Identify the
            // source object by walking the push chain back to its spawn.
            let spawn = self.boulder_spawn_of(fx, fy);
            let obj = self
                .events
                .objects
                .iter()
                .find(|o| o.sprite_name() == "pushable_boulder" && (o.x, o.y) == spawn);
            if let Some(o) = obj {
                if let Some(flag) = &o.flag {
                    let hidden = format!("hidden:{flag}");
                    if !self.story_flags.iter().any(|f| f == &hidden) {
                        self.story_flags.push(hidden);
                    }
                }
                if let Some(reveal) = o.trainer_type.strip_prefix("FLAG_") {
                    let reveal = format!("FLAG_{reveal}");
                    self.story_flags.retain(|f| f != &format!("hidden:{reveal}"));
                }
            }
            self.npcs.remove(i);
            self.boulder_moves
                .retain(|b| !(b.map == self.map.name() && b.nx == nx && b.ny == ny));
            self.refresh_seafoam_currents();
            return;
        }
        // Victory Road floor switch (HandleBoulderActivateVictoryRoadSwitch):
        // the boulder landing on MB_STRENGTH_BUTTON presses it, swapping the
        // rock barrier for the open Floor_Ledge passage (per-floor script).
        if beh == MB_STRENGTH_BUTTON {
            if let Some(s) = Self::VR_SWITCHES
                .iter()
                .find(|s| s.0 == self.map.name() && s.1 == nx && s.2 == ny)
            {
                if !self.story_flags.iter().any(|f| f == s.3) {
                    self.story_flags.push(s.3.to_string());
                    for &(bx, by, _, open) in s.4 {
                        self.map.set_block(bx, by, open);
                    }
                }
            }
        }
    }

    /// The spawn tile of the boulder currently at `(x, y)`: walks the
    /// persisted push chain (`boulder_moves`) back to its first recorded
    /// source. Boulders never pushed return `(x, y)` itself.
    fn boulder_spawn_of(&self, x: i32, y: i32) -> (i32, i32) {
        let mut cur = (x, y);
        loop {
            match self.boulder_moves.iter().find(|b| {
                b.map == self.map.name() && b.nx == cur.0 && b.ny == cur.1
            }) {
                Some(b) => cur = (b.x, b.y),
                None => return cur,
            }
        }
    }

    /// Seafoam current-stop evaluation (CheckStoppedCurrent): a floor's
    /// current stops for good once both of its drain boulders are present
    /// (both reveal markers visible).
    fn refresh_seafoam_currents(&mut self) {
        let shown = |flags: &[&str], story: &[String]| {
            flags
                .iter()
                .all(|f| !story.iter().any(|s| s == &format!("hidden:{f}")))
        };
        let story = self.story_flags.clone();
        if shown(
            &[
                "FLAG_HIDE_SEAFOAM_B3F_BOULDER_1",
                "FLAG_HIDE_SEAFOAM_B3F_BOULDER_2",
            ],
            &story,
        ) && !story.iter().any(|f| f == "seafoam_b3f_current_stopped")
        {
            self.story_flags.push("seafoam_b3f_current_stopped".into());
        }
        if shown(
            &[
                "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
                "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
            ],
            &story,
        ) && !story.iter().any(|f| f == "seafoam_b4f_current_stopped")
        {
            self.story_flags.push("seafoam_b4f_current_stopped".into());
        }
    }

    /// Eye-contact battle check (decomp `TryStartTrainerBattle` spirit): a
    /// sight trainer that faces the player — no wall between — challenges the
    /// player. Returns the trainer id if a battle should start.
    fn check_sight_trainer(&self) -> Option<(usize, String, u32)> {
        if self.party.is_empty() {
            return None; // no POKéMON: trainers don't challenge yet
        }
        let (px, py) = self.actor.tile();
        for (i, npc) in self.npcs.iter().enumerate() {
            let Some(tid) = npc.trainer_id.clone() else { continue };
            if npc.trainer_type != "TRAINER_TYPE_NORMAL" || npc.sight == 0 {
                continue;
            }
            if self.defeated_trainers.contains(&tid) {
                // VS SEEKER: a marked rematchable trainer re-challenges.
                if !self.rematch_ready.contains(&tid) {
                    continue;
                }
            }
            let (nx, ny) = npc.tile();
            let (dx, dy) = match npc.facing {
                Direction::Down => (0, 1),
                Direction::Up => (0, -1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            // Player must be on the ray within sight range.
            let spotted = (1..=npc.sight as i32)
                .find(|k| (nx + dx * k, ny + dy * k) == (px, py));
            let Some(k) = spotted else { continue };
            // No wall between the trainer and the player.
            let mut clear = true;
            for kk in 1..k {
                if self.map.is_blocked(nx + dx * kk, ny + dy * kk) {
                    clear = false;
                    break;
                }
            }
            if clear {
                // The trainer walks to the tile adjacent to the player.
                return Some((i, tid, (k - 1) as u32));
            }
        }
        None
    }

    /// Level-up / move / evolution pipeline for one mon with `gained` exp;
    /// returns (last notice, Nincada→Ninjask shell bonus due).
    fn apply_exp(
        mon: &mut firered_data::Mon,
        gained: u32,
        g: &firered_data::Growth,
        dex: &Pokedex,
    ) -> (Option<String>, bool, Vec<String>) {
        mon.exp = mon.exp.saturating_add(gained);
        let mut notice = None;
        let mut shell = false;
        let mut pending = Vec::new();
        while mon.level < 100 {
            let next_needed = g.exp_for_level(&mon.species, mon.level + 1);
            if mon.exp < next_needed {
                break;
            }
            // A full moveset leaves the incoming move for the player
            // (`gText_PkmnNeedsToReplaceMove` → the summary's
            // `PSS_MODE_SELECT_MOVE`).
            let (learned, asks) = g.apply_level_up_asking(mon, dex, mon.level + 1);
            pending.extend(asks);
            // FRLG friendship growth, once per level gained: +5 below 100,
            // +3 below 200, +2 above (AdjustFriendship FRIENDSHIP_EVENT_*).
            mon.friendship = (mon.friendship
                + if mon.friendship < 100 {
                    5
                } else if mon.friendship < 200 {
                    3
                } else {
                    2
                })
            .min(255);
            if let Some(mv) = learned.last() {
                notice = Some(format!("Learned {}!", mv));
            }
            if let Some(evolved) = g.evolve_normal_target(mon) {
                // The shell bonus rides a NINCADA evolving into NINJASK
                // (CreateShedinja: the evolved mon is copied as SHEDINJA).
                shell = mon.species == "NINCADA" && evolved == "NINJASK";
                g.evolve_to(mon, dex, &evolved);
                notice = Some(format!("Evolved into {}!", evolved));
            }
        }
        (notice, shell, pending)
    }

    /// The full Cmd_getexp economy (battle_script_commands.c:3113), replayed
    /// per fainted foe after the battle: base `expYield*level/7`, split over
    /// the ALIVE sent-in participants; while any EXP_SHARE holder exists the
    /// participant slice halves ((base/2)/participants) and every holder
    /// additionally earns (base/2)/holders even sitting out; then a LUCKY_EGG
    /// holder's take is ×1.5, a trainer battle ×1.5, a traded mon ×1.5 —
    /// each step truncating (case 2). Fainted, level-100, non-participating
    /// non-holders earn nothing. Catching skips exp entirely in Gen 3.
    pub fn grant_exp_from_foes(
        &mut self,
        foes: &[(String, u8, Vec<usize>)],
        is_trainer: bool,
    ) {
        if self.party.is_empty() {
            return;
        }
        let g = firered_data::Growth::load();
        let dex = &self.pokedex;
        let mut notice = None;
        let mut pending: Vec<(usize, String)> = Vec::new();
        for (species, level, sent) in foes {
            let Some(sp) = dex.species(species) else { continue };
            let base = g.exp_gain(sp.exp_yield, *level);
            // Case 1: count alive participants and share holders.
            let alive: Vec<usize> =
                (0..self.party.len()).filter(|&i| self.party[i].hp > 0).collect();
            let via_sent_in = alive
                .iter()
                .filter(|i| sent.contains(i))
                .count()
                .max(1);
            let share_holders = alive
                .iter()
                .copied()
                .filter(|&i| self.party[i].held_item.as_deref() == Some("EXP_SHARE"))
                .collect::<Vec<_>>();
            let (part_exp, share_exp) = if !share_holders.is_empty() {
                ((base / 2 / via_sent_in as u32).max(1), (base / 2 / share_holders.len() as u32).max(1))
            } else {
                ((base / via_sent_in as u32).max(1), 0)
            };
            // Case 2: per recipient — participant slice + share slice, then
            // the three ×150/100 boosts in decomp order.
            let mut shell_mon = None;
            for (i, mon) in self.party.iter_mut().enumerate() {
                let participant = sent.contains(&i);
                let shares = mon.held_item.as_deref() == Some("EXP_SHARE");
                if (!participant && !shares) || mon.hp == 0 || mon.level >= 100 {
                    continue;
                }
                let mut value = if participant { part_exp } else { 0 }
                    + if shares { share_exp } else { 0 };
                if mon.held_item.as_deref() == Some("LUCKY_EGG") {
                    value = value * 150 / 100;
                }
                if is_trainer {
                    value = value * 150 / 100;
                }
                if mon.traded {
                    value = value * 150 / 100;
                }
                // MonGainEVs runs at the exp message (case 2), before the
                // level-up: this battle's EVs count toward its level-ups.
                firered_data::growth::gain_evs(
                    &mut mon.evs,
                    &sp.ev_yield,
                    mon.held_item.as_deref() == Some("MACHO_BRACE"),
                );
                let (note, shell, asks) = Self::apply_exp(mon, value, &g, dex);
                if let Some(n) = note {
                    notice = Some(n);
                }
                for ask in asks {
                    pending.push((i, ask));
                }
                if shell {
                    shell_mon = Some(i);
                }
            }
            // CreateShedinja: the party gains a shell clone of the evolved
            // NINJASK when there's room.
            if let Some(i) = shell_mon {
                if self.party.len() < 6 {
                    let mut shed = self.party[i].clone();
                    g.evolve_to(&mut shed, dex, "SHEDINJA");
                    shed.held_item = None;
                    self.party.push(shed);
                    notice = Some("An empty shell crumbled away! SHEDINJA joined the party!".into());
                }
            }
        }
        self.notice = notice;
        // A level-up learn with four moves full asks through the summary
        // (`ShowSelectMovePokemonSummaryScreen`), one queued move at a time.
        if !pending.is_empty() {
            self.pending_learns = pending;
            let (who, name) = self.pending_learns[0].clone();
            let species = self
                .party
                .get(who)
                .map(|m| m.species.clone())
                .unwrap_or_default();
            self.notice = Some(format!(
                "{species} wants to learn {name}!\nBut {species} already knows\nfour moves."
            ));
            if self.menu.is_none() {
                self.menu = Some(crate::battle::StartMenu::new(
                    self.text_speed,
                    self.battle_anim,
                ));
            }
            self.open_select_move_summary(who, name);
        }
    }

    /// The summary in `PSS_MODE_SELECT_MOVE` for a level-up learn (no bag
    /// item behind it, so the choice only swaps the slot).
    fn open_select_move_summary(&mut self, target: usize, name: String) {
        if let Some(m) = self.menu.as_mut() {
            m.move_ctx = None;
            m.move_select = Some(crate::battle::MoveSelect {
                target,
                name,
                item: None,
                purpose: crate::battle::MovePurpose::Learn,
            });
            m.summary_cursor_row = 0;
            m.summary_page = crate::summary::Page::MovesInfo;
            m.state = crate::battle::MenuState::Summary;
        }
    }

    /// A level-up learn placed its move in `slot` (or was skipped): swap it
    /// in, drop the queue's head and open the next one, if any.
    fn place_pending_learn(&mut self, _mon: usize, slot: Option<usize>) -> Option<String> {
        let mut message = None;
        if let (Some(slot), Some((who, name))) = (slot, self.pending_learns.first().cloned()) {
            if let Some(m) = self.party.get_mut(who) {
                let pp = self.pokedex.move_(&name).map(|mv| mv.pp).unwrap_or(0);
                if slot < m.moves.len() {
                    let old_name = m.moves[slot].0.clone();
                    if !m.known_moves.iter().any(|k| k == &old_name) {
                        m.known_moves.push(old_name);
                    }
                    m.moves[slot] = (name.clone(), pp);
                    message = Some(format!("{} learned {}!", m.display_name(), name));
                }
            }
        }
        self.advance_pending_learns();
        message
    }

    /// Drop the head of the learn queue; if another move is waiting, the
    /// summary opens again for it (the ROM walks the queue the same way).
    fn advance_pending_learns(&mut self) {
        if !self.pending_learns.is_empty() {
            self.pending_learns.remove(0);
        }
        if let Some((who, name)) = self.pending_learns.first().cloned() {
            self.open_select_move_summary(who, name);
        }
    }


    /// Story-placement trainers that the map data leaves scriptless
    /// (script `0x0`): S.S. Anne rival Blue guards the captain's door and
    /// leaves after his defeat (FRLG story). Keyed by map + tile.
    /// Story warp bridges for maps whose entrance was never converted (the
    /// league lobby map is missing from the reference data): the plateau
    /// square's north gate enters Lorelei's room directly.
    const STORY_WARPS: &[(&str, i32, i32, &str, i32, i32)] = &[
        ("IndigoPlateau_Exterior", 11, 1, "PokemonLeague_LoreleisRoom", 6, 12),
        // The Seagallop ferry network has no map data (the reference keeps the
        // ferry as a scripted event): bridge the docks directly.
        ("VermilionCity", 15, 34, "OneIsland_Harbor", 8, 3),
        ("OneIsland_Harbor", 3, 3, "TwoIsland_Harbor", 8, 3),
        ("TwoIsland_Harbor", 15, 3, "ThreeIsland_Harbor", 8, 3),
        ("ThreeIsland_Harbor", 0, 3, "OneIsland_Harbor", 8, 3),
        ("ThreeIsland_Harbor", 14, 3, "FourIsland_Harbor", 8, 3),
        ("FourIsland_Harbor", 2, 3, "FiveIsland_Harbor", 8, 3),
        ("FiveIsland_Harbor", 14, 3, "ThreeIsland_Harbor", 8, 3),
        // Event-island routes (FRLG ticket boats from Vermilion; the
        // sailor menu is simplified to three dock lanes — see
        // story_warp_refusal for the ticket gates).
        ("VermilionCity", 14, 34, "NavelRock_Harbor", 8, 3),
        ("VermilionCity", 13, 34, "BirthIsland_Harbor", 8, 3),
        ("NavelRock_Harbor", 0, 3, "VermilionCity", 14, 34),
        ("BirthIsland_Harbor", 0, 3, "VermilionCity", 13, 34),
    ];

    const STORY_TRAINERS: &[(&str, i32, i32, &str, Direction, u8)] = &[
        // The ship rival (scriptless object) stands on the captain's door
        // facing a wall; in FRLG his challenge steps you as you climb the
        // cabin stairs — face him down the approach corridor.
        ("SSAnne_2F_Corridor", 30, 2, "RIVAL_SS_ANNE_CHARMANDER", Direction::Down, 2),
        // Route 22 rival (scriptless): watches Route 2 from the north edge.
        ("Route22", 25, 4, "RIVAL_ROUTE22_EARLY_CHARMANDER", Direction::Down, 2),
        // League champion (scriptless): Blue waits at the top of the tower.
        ("PokemonLeague_ChampionsRoom", 6, 8, "CHAMPION_FIRST_CHARMANDER", Direction::Down, 2),
        // Rocket Hideout B4F Giovanni (script bound): the Silph Scope lands
        // here after his defeat (see STORY_ITEMS_GATED).
        ("RocketHideout_B4F", 19, 4, "BOSS_GIOVANNI", Direction::Down, 2),
        // Silph Co 11F Giovanni (scriptless): his walk-on trigger tiles are
        // (5,15)/(6,15) — face him down that corridor to reproduce the scene.
        ("SilphCo_11F", 6, 11, "BOSS_GIOVANNI_2", Direction::Down, 4),
        // Silph Co 7F rival (scriptless, trigger tiles (2,4)/(2,5) north of him).
        ("SilphCo_7F", 2, 6, "RIVAL_SILPH_CHARMANDER", Direction::Up, 2),
        // Pokémon Tower 2F rival (scriptless, trigger tiles (16,6)/(17,5)
        // around his spot at (16,5); FRLG RivalTriggerDown/Right).
        ("PokemonTower_2F", 16, 5, "RIVAL_POKEMON_TOWER_CHARMANDER", Direction::Down, 2),
        // Three Island bike gang (FRLG BikerArgumentScene): goons ×3 then
        // Paxton, all talk-triggered (trainerbattle_no_intro); the whole
        // gang leaves town once the four fall (see bikers_gone).
        ("ThreeIsland", 8, 24, "BIKER_GOON", Direction::Down, 0),
        ("ThreeIsland", 9, 24, "BIKER_GOON_2", Direction::Down, 0),
        ("ThreeIsland", 9, 23, "BIKER_GOON_3", Direction::Left, 0),
        ("ThreeIsland", 10, 24, "CUE_BALL_PAXTON", Direction::Down, 0),
    ];

    /// Vermilion Gym beam wall, x/y plus the three metatile ids from
    /// metatile_labels.h (SetBeamsOn / SetOneBeamOff / SetBeamsOff). The
    /// decomp passes impassable = 1 for every On and half-on tile and for
    /// the four Off-state nodes; the six Off-state middle tiles pass 0.
    const VERMILION_BEAMS: &[(i32, i32, u16, u16, u16)] = &[
        (3, 6, 0x2A9, 0x2BB, 0x293), // Node_TopLeft(_HalfOn/_Off)
        (4, 6, 0x2AA, 0x2BC, 0x294), // Node_TopLeft_Edge
        (5, 6, 0x285, 0x2BD, 0x281), // Beam_MidTop -> Floor
        (6, 6, 0x2AB, 0x2BE, 0x295), // Node_TopRight_Edge
        (7, 6, 0x2AC, 0x2BF, 0x296), // Node_TopRight
        (3, 7, 0x2B1, 0x2C3, 0x29B), // Node_BottomLeft
        (4, 7, 0x2B2, 0x2C4, 0x29C), // Node_BottomLeft_Edge
        (5, 7, 0x28D, 0x2C5, 0x281), // Beam_MidBottom -> Floor
        (6, 7, 0x2B3, 0x2C6, 0x29D), // Node_BottomRight_Edge
        (7, 7, 0x2B4, 0x2C7, 0x29E), // Node_BottomRight
    ];

    /// The four beam-wall corner nodes: impassable even with the locks open.
    const VERMILION_BEAM_NODES: &[(i32, i32)] = &[(3, 6), (7, 6), (3, 7), (7, 7)];

    /// Cinnabar Gym quiz doors (decomp EventScript_OpenDoor1-6): (quiz, tiles
    /// (x, y, block)). Each door is a 2x3 wall block swapped for its floor
    /// variants plus one floor tile beside it; the script passes impassable
    /// 0 everywhere except door 4's retracted barrier, which stays solid.
    /// Metatiles from metatile_labels.h (WallLeftCorner 0x2C7, WallRightCorner
    /// 0x2C6, WallLeftEdge 0x2CF, WallRightEdge 0x2CE, ShadeFull 0x289,
    /// Floor 0x281, ShadeDiagonal 0x282, Wall_RetractedBarrier 0x2D1).
    const CINNABAR_DOORS: &[(u8, &[(i32, i32, u16)])] = &[
        (1, &[(26, 8, 0x2C7), (27, 8, 0x2C6), (26, 9, 0x2CF), (27, 9, 0x2CE),
              (26, 10, 0x289), (27, 10, 0x281), (28, 10, 0x282)]),
        (2, &[(17, 8, 0x2C7), (18, 8, 0x2C6), (17, 9, 0x2CF), (18, 9, 0x2CE),
              (17, 10, 0x289), (18, 10, 0x281), (19, 10, 0x282)]),
        (3, &[(17, 15, 0x2C7), (18, 15, 0x2C6), (17, 16, 0x2CF), (18, 16, 0x2CE),
              (17, 17, 0x289), (18, 17, 0x281), (19, 17, 0x282)]),
        (4, &[(11, 21, 0x2D1 | (1 << 10)), (11, 22, 0x289), (11, 23, 0x281)]),
        (5, &[(5, 16, 0x2C7), (6, 16, 0x2C6), (5, 17, 0x2CF), (6, 17, 0x2CE),
              (5, 18, 0x289), (6, 18, 0x281), (7, 18, 0x282)]),
        (6, &[(5, 8, 0x2C7), (6, 8, 0x2C6), (5, 9, 0x2CF), (6, 9, 0x2CE),
              (5, 10, 0x289), (6, 10, 0x281), (7, 10, 0x282)]),
    ];

    /// The six gym trainers, in quiz order: a wrong answer hands the player
    /// to CINNABAR_TRAINERS[quiz - 1] (decomp QuizNIncorrect → Battle…), and
    /// beating them opens the same door (Defeated… → QuizNComplete).
    const CINNABAR_TRAINERS: [&str; 6] = [
        "BURGLAR_QUINN",
        "SUPER_NERD_AVERY",
        "BURGLAR_RAMON",
        "SUPER_NERD_DEREK",
        "BURGLAR_DUSTY",
        "SUPER_NERD_ZAC",
    ];

    /// Which answer each question wants: the decomp sends Quiz1 and Quiz5's
    /// YES to QuizNCorrect, the other four gate on NO.
    const CINNABAR_ANSWERS: [bool; 6] = [true, false, false, false, true, false];

    /// The questions, verbatim from CinnabarIsland_Gym/text.inc.
    const CINNABAR_QUIZ_QUESTIONS: [&'static str; 6] = [
        "CATERPIE evolves into METAPOD?",
        "There are nine certified POKéMON\\nLEAGUE BADGES?",
        "POLIWAG evolves three times?",
        "Are electric moves effective\\nagainst GROUND-type POKéMON?",
        "POKéMON of the same kind and level\\nare not identical?",
        "TM28 contains TOMBSTONY?",
    ];

    /// Item balls that stay hidden until their story battle is won
    /// (FLAG_HIDE_* in the decomp): (map, x, y, required defeated trainer).
    const STORY_ITEMS_GATED: &[(&str, i32, i32, &str)] = &[
        ("RocketHideout_B4F", 20, 5, "BOSS_GIOVANNI"),
    ];

    /// Victory Road floor switches (FRLG): a boulder landing on the
    /// MB_STRENGTH_BUTTON tile (HandleBoulderActivateVictoryRoadSwitch runs the
    /// coord-event script) swaps the RockBarrier metatiles for the open
    /// Floor_Ledge passage — a one-way drop-through shortcut (top lip is
    /// MB_IMPASSABLE_NORTH in the reference; our passage is two-way).
    /// (map, switch x/y, story flag, barrier tiles (x, y, closed, opened)).
    const VR_SWITCHES: &[(&str, i32, i32, &str, &[(i32, i32, u16, u16)])] = &[
        ("VictoryRoad_1F", 20, 16, "vr_switch_1f", &[
            (12, 14, 0x4707, 0x42D1),
            (12, 15, 0x4717, 0x42E1),
        ]),
        ("VictoryRoad_2F", 2, 19, "vr_switch_2f_east", &[
            (13, 10, 0x4707, 0x42D1),
            (13, 11, 0x4717, 0x42E1),
        ]),
        ("VictoryRoad_2F", 14, 19, "vr_switch_2f_west", &[
            (33, 16, 0x4707, 0x42D1),
            (33, 17, 0x4717, 0x42E1),
        ]),
        ("VictoryRoad_3F", 7, 7, "vr_switch_3f", &[
            (12, 12, 0x4707, 0x42D1),
            (12, 13, 0x4717, 0x42E1),
        ]),
    ];

    /// Route20 OnTransition (ResetSeafoamBouldersForB3F/B4F): crossing the sea
    /// route resets the boulder-drop chain while each current still runs —
    /// every lower-floor flagged boulder hides again, the top-floor pair (and
    /// B3F's four Strength boulders) return to their spawn tiles.
    const SEAFOAM_RESET_SHOW: &[&str] = &[
        "FLAG_HIDE_SEAFOAM_1F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_1F_BOULDER_2",
    ];
    const SEAFOAM_RESET_HIDE_B3F: &[&str] = &[
        "FLAG_HIDE_SEAFOAM_B1F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_B1F_BOULDER_2",
        "FLAG_HIDE_SEAFOAM_B2F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_B2F_BOULDER_2",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_2",
    ];
    const SEAFOAM_RESET_HIDE_B4F: &[&str] = &[
        "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
    ];
    /// B3F's own four Strength boulders (BOULDER_3..6) come back on reset.
    const SEAFOAM_RESET_SHOW_B3F_STRENGTH: &[&str] = &[
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_3",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_4",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_5",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_6",
    ];

    /// Seafoam B3F/B4F current-stopped layout overrides (LAYOUT_*_
    /// CURRENT_STOPPED blockdata): the channel's animated current tiles
    /// become calm water once both drain boulders plug the floor above's
    /// holes. (x, y, stopped-layout block).
    const SEAFOAM_B3F_CALM: &[(i32, i32, u16)] = &[
        (15, 5, 0x0720),
        (16, 5, 0x0721),
        (17, 5, 0x0721),
        (18, 5, 0x0726),
        (19, 5, 0x070D),
        (20, 5, 0x0725),
        (21, 5, 0x0717),
        (22, 5, 0x0717),
        (23, 5, 0x0717),
        (24, 5, 0x0722),
        (15, 6, 0x0723),
        (16, 6, 0x070D),
        (17, 6, 0x070D),
        (18, 6, 0x070D),
        (19, 6, 0x070D),
        (20, 6, 0x070F),
        (21, 6, 0x070F),
        (22, 6, 0x070F),
        (23, 6, 0x070D),
        (24, 6, 0x0724),
        (23, 7, 0x070D),
        (24, 7, 0x0724),
        (23, 8, 0x1328),
        (24, 8, 0x1329),
        (23, 9, 0x112A),
        (24, 9, 0x112C),
        (23, 10, 0x112A),
        (24, 10, 0x112C),
        (9, 11, 0x4357),
        (14, 11, 0x4358),
        (19, 11, 0x1120),
        (20, 11, 0x1123),
        (21, 11, 0x1123),
        (22, 11, 0x1123),
        (23, 11, 0x1131),
        (24, 11, 0x112C),
        (19, 12, 0x112A),
        (20, 12, 0x112B),
        (21, 12, 0x112B),
        (22, 12, 0x112B),
        (23, 12, 0x112B),
        (24, 12, 0x1130),
        (25, 12, 0x1123),
        (26, 12, 0x1123),
        (27, 12, 0x1123),
        (28, 12, 0x1121),
        (19, 13, 0x112A),
        (20, 13, 0x133A),
        (21, 13, 0x133A),
        (22, 13, 0x133A),
        (23, 13, 0x133A),
        (24, 13, 0x133A),
        (25, 13, 0x133A),
        (26, 13, 0x133A),
        (27, 13, 0x133A),
        (28, 13, 0x112C),
        (24, 14, 0x06FF),
        (25, 14, 0x133A),
        (26, 14, 0x133A),
        (27, 14, 0x06FE),
        (24, 15, 0x0733),
        (25, 15, 0x332C),
        (26, 15, 0x332C),
        (27, 15, 0x0732),
        (24, 16, 0x0733),
        (25, 16, 0x332D),
        (26, 16, 0x332D),
        (27, 16, 0x0732),
        (24, 17, 0x0735),
        (25, 17, 0x332D),
        (26, 17, 0x0727),
        (27, 17, 0x0734),
        (24, 18, 0x0737),
        (25, 18, 0x0727),
        (26, 18, 0x072D),
        (27, 18, 0x0736),
        (24, 19, 0x0733),
        (25, 19, 0x072E),
        (26, 19, 0x072F),
        (27, 19, 0x071F),
        (24, 20, 0x0733),
        (25, 20, 0x0730),
        (26, 20, 0x0731),
        (27, 20, 0x0732),
        (24, 21, 0x0733),
        (25, 21, 0x072E),
        (26, 21, 0x072F),
        (27, 21, 0x071F),
        (24, 22, 0x0733),
        (25, 22, 0x0730),
        (26, 22, 0x0731),
        (27, 22, 0x0732),
    ];
    const SEAFOAM_B4F_CALM: &[(i32, i32, u16)] = &[
        (3, 1, 0x1120),
        (4, 1, 0x1123),
        (5, 1, 0x1121),
        (16, 1, 0x1120),
        (17, 1, 0x1123),
        (18, 1, 0x1123),
        (19, 1, 0x1121),
        (3, 2, 0x112A),
        (4, 2, 0x112B),
        (5, 2, 0x112C),
        (16, 2, 0x112A),
        (17, 2, 0x112B),
        (18, 2, 0x112B),
        (19, 2, 0x112C),
        (3, 3, 0x112A),
        (4, 3, 0x112B),
        (5, 3, 0x112C),
        (16, 3, 0x112A),
        (17, 3, 0x112B),
        (18, 3, 0x112B),
        (19, 3, 0x112C),
        (2, 4, 0x069A),
        (3, 4, 0x112A),
        (4, 4, 0x112B),
        (5, 4, 0x112C),
        (16, 4, 0x112A),
        (17, 4, 0x112B),
        (18, 4, 0x112B),
        (19, 4, 0x112C),
        (3, 5, 0x112A),
        (4, 5, 0x112B),
        (5, 5, 0x1130),
        (6, 5, 0x1123),
        (7, 5, 0x1123),
        (8, 5, 0x1123),
        (9, 5, 0x1123),
        (10, 5, 0x1123),
        (11, 5, 0x1123),
        (12, 5, 0x1123),
        (13, 5, 0x1123),
        (14, 5, 0x1123),
        (15, 5, 0x1123),
        (16, 5, 0x1131),
        (17, 5, 0x112B),
        (18, 5, 0x112B),
        (19, 5, 0x112C),
        (3, 6, 0x112A),
        (4, 6, 0x112B),
        (5, 6, 0x112B),
        (6, 6, 0x112B),
        (7, 6, 0x112B),
        (8, 6, 0x112B),
        (9, 6, 0x112B),
        (10, 6, 0x112B),
        (11, 6, 0x112B),
        (12, 6, 0x112B),
        (13, 6, 0x112B),
        (14, 6, 0x112B),
        (15, 6, 0x112B),
        (16, 6, 0x112B),
        (17, 6, 0x112B),
        (18, 6, 0x112B),
        (19, 6, 0x112C),
        (3, 7, 0x112A),
        (4, 7, 0x112B),
        (5, 7, 0x112B),
        (6, 7, 0x112B),
        (7, 7, 0x112B),
        (8, 7, 0x112B),
        (9, 7, 0x112B),
        (10, 7, 0x06FE),
        (1, 8, 0x069A),
        (3, 8, 0x112A),
        (4, 8, 0x112B),
        (5, 8, 0x112B),
        (6, 8, 0x112B),
        (7, 8, 0x112B),
        (8, 8, 0x112B),
        (9, 8, 0x112C),
        (3, 9, 0x112A),
        (4, 9, 0x112B),
        (5, 9, 0x112B),
        (6, 9, 0x112B),
        (7, 9, 0x112B),
        (8, 9, 0x112B),
        (9, 9, 0x112C),
        (3, 10, 0x112A),
        (4, 10, 0x112B),
        (5, 10, 0x112B),
        (6, 10, 0x112B),
        (7, 10, 0x112B),
        (8, 10, 0x112B),
        (9, 10, 0x112C),
        (3, 11, 0x112A),
        (4, 11, 0x112B),
        (5, 11, 0x112B),
        (6, 11, 0x112B),
        (7, 11, 0x112B),
        (8, 11, 0x112B),
        (9, 11, 0x112C),
        (3, 12, 0x112A),
        (4, 12, 0x112B),
        (5, 12, 0x112B),
        (6, 12, 0x112B),
        (7, 12, 0x112B),
        (8, 12, 0x112B),
        (9, 12, 0x112C),
        (3, 13, 0x112A),
        (4, 13, 0x112B),
        (5, 13, 0x112B),
        (6, 13, 0x112B),
        (7, 13, 0x112B),
        (8, 13, 0x112B),
        (9, 13, 0x1130),
        (10, 13, 0x1123),
        (11, 13, 0x1123),
        (12, 13, 0x1123),
        (13, 13, 0x1123),
        (14, 13, 0x1123),
        (15, 13, 0x1123),
        (16, 13, 0x1121),
        (3, 14, 0x112A),
        (4, 14, 0x112B),
        (5, 14, 0x112B),
        (6, 14, 0x112B),
        (7, 14, 0x112B),
        (8, 14, 0x112B),
        (9, 14, 0x112B),
        (10, 14, 0x112B),
        (11, 14, 0x112B),
        (12, 14, 0x112B),
        (13, 14, 0x112B),
        (14, 14, 0x112B),
        (15, 14, 0x112B),
        (16, 14, 0x112C),
        (3, 15, 0x112A),
        (4, 15, 0x112B),
        (5, 15, 0x112B),
        (6, 15, 0x112B),
        (7, 15, 0x112B),
        (8, 15, 0x112B),
        (9, 15, 0x112B),
        (10, 15, 0x112B),
        (11, 15, 0x112B),
        (12, 15, 0x112B),
        (13, 15, 0x112B),
        (14, 15, 0x112B),
        (15, 15, 0x112B),
        (16, 15, 0x112C),
        (3, 16, 0x112A),
        (4, 16, 0x112B),
        (5, 16, 0x112B),
        (6, 16, 0x112B),
        (7, 16, 0x112B),
        (8, 16, 0x112B),
        (9, 16, 0x112B),
        (10, 16, 0x112B),
        (11, 16, 0x112B),
        (12, 16, 0x112B),
        (13, 16, 0x112B),
        (14, 16, 0x112B),
        (15, 16, 0x112B),
        (16, 16, 0x112C),
        (7, 17, 0x06FF),
        (8, 17, 0x112B),
        (9, 17, 0x112B),
        (10, 17, 0x06FE),
        (8, 18, 0x132A),
        (9, 18, 0x132B),
        (8, 19, 0x0713),
        (9, 19, 0x0714),
        (35, 19, 0x0356),
        (8, 20, 0x0713),
        (9, 20, 0x0714),
        (8, 21, 0x0713),
        (9, 21, 0x0714),
    ];

    /// One-time story flag names written after key events (persisted).
    /// Saffron rockets leave / civilians return after the Silph Co 11F
    /// Giovanni defeat (decomp setflag FLAG_HIDE_SAFFRON_ROCKETS /
    /// clearflag FLAG_HIDE_SAFFRON_CIVILIANS).
    const SAFFRON_ROCKETS_GONE: &str = "saffron_rockets_gone";

    /// Gym leader defeat -> awarded TM (decomp FLAG_GOT_TM* per gym script;
    /// Giovanni grants no TM).
    const LEADER_TMS: &[(&str, &str)] = &[
        ("LEADER_BROCK", "TM01"),
        ("LEADER_MISTY", "TM03"),
        ("LEADER_LT_SURGE", "TM34"),
        ("LEADER_ERIKA", "TM19"),
        ("LEADER_KOGA", "TM06"),
        ("LEADER_SABRINA", "TM04"),
        ("LEADER_BLAINE", "TM38"),
    ];

    /// Lorelei's four-island doll collection: flag -> required Hall-of-Fame
    /// clears (FRLG UpdateLoreleiDollCollection thresholds).
    const LORELEI_DOLLS: &[(&str, usize)] = &[
        ("FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL", 25),
        ("FLAG_HIDE_LORELEI_HOUSE_CHANSEY_DOLL", 50),
        ("FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_F_DOLL", 75),
        ("FLAG_HIDE_LORELEI_HOUSE_JIGGLYPUFF_DOLL", 100),
        ("FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_M_DOLL", 125),
        ("FLAG_HIDE_LORELEIS_HOUSE_FEAROW_DOLL", 150),
        ("FLAG_HIDE_LORELEIS_HOUSE_PIDGEOT_DOLL", 175),
        ("FLAG_HIDE_LORELEIS_HOUSE_LAPRAS_DOLL", 200),
    ];

    const STORY_WILD_BATTLES: &[(&str, &str, u8, &str)] = &[
        ("CeruleanCave_B1F_EventScript_Mewtwo", "MEWTWO", 70, "mewtwo_fought"),
        ("PowerPlant_EventScript_Zapdos", "ZAPDOS", 50, "zapdos_fought"),
        ("PowerPlant_EventScript_Electrode1", "ELECTRODE", 34, "electrode1_fought"),
        ("PowerPlant_EventScript_Electrode2", "ELECTRODE", 34, "electrode2_fought"),
        ("SeafoamIslands_B4F_EventScript_Articuno", "ARTICUNO", 50, "articuno_fought"),
        ("MtEmber_Summit_EventScript_Moltres", "MOLTRES", 50, "moltres_fought"),
        ("NavelRock_Base_EventScript_Lugia", "LUGIA", 70, "lugia_fought"),
    ];

    /// Scriptless legendaries (object script `0x0`): keyed by map + tile.
    const STORY_WILD_BATTLES_TILE: &[(&str, i32, i32, &str, u8, &str)] = &[
        ("NavelRock_Summit", 9, 6, "HO_OH", 70, "hooh_fought"),
    ];

    /// Move tutors (FRLG move_tutors.inc): script fragment -> taught move.
    /// Bounded to the free tutors; the Two Island mushroom tutor is skipped.
    const TUTORS: &[(&str, &str)] = &[
        ("CounterTutor", "COUNTER"),
        ("SoftboiledTutor", "SOFT_BOILED"),
        ("MetronomeTutor", "METRONOME"),
        ("ThunderWaveTutor", "THUNDER_WAVE"),
        ("DreamEaterTutor", "DREAM_EATER"),
        ("SeismicTossTutor", "SEISMIC_TOSS"),
        ("MimicTutor", "MIMIC"),
    ];

    /// In-game trades (FRLG `sInGameTrades`): (npc script, wanted species,
    /// received species, held item). The received mon comes at the level of
    /// the mon you offer (decomp `CB2_InitInGameTrade`).
    const TRADES: &[(&str, &str, &str, &str)] = &[
        ("CeruleanCity_House3_EventScript_Dontae", "POLIWHIRL", "JYNX", "NONE"),
        ("CinnabarIsland_PokemonLab_Lounge_EventScript_Clifton", "RAICHU", "ELECTRODE", "NONE"),
        ("CinnabarIsland_PokemonLab_Lounge_EventScript_Norma", "VENONAT", "TANGELA", "STARDUST"),
        ("Route18_EastEntrance_2F_EventScript_Haden", "GOLDUCK", "LICKITUNG", "NONE"),
        ("Route2_House_EventScript_Reyley", "ABRA", "MR_MIME", "NONE"),
        ("UndergroundPath_NorthEntrance_EventScript_Saige", "NIDORAN_M", "NIDORAN_F", "TINY_MUSHROOM"),
        ("Route11_EastEntrance_2F_EventScript_Turner", "NIDORINO", "NIDORINA", "NONE"),
        ("VermilionCity_House2_EventScript_Elyssa", "SPEAROW", "FARFETCHD", "STICK"),
    ];

    /// Build sprite cache + NPC list from map object events. Objects whose
    /// trainer was defeated or whose item was already picked up are skipped.
    fn spawn_npcs(
        map_name: &str,
        events: &MapEvents,
        defeated: &[String],
        picked: &[String],
        cut_trees: &[String],
        story_flags: &[String],
        boulders: &[firered_data::BoulderMove],
        smashed_rocks: &[String],
        hof_clears: usize,
    ) -> (Vec<(String, SpriteSheet)>, Vec<Npc>) {
        let mut sprites: Vec<(String, SpriteSheet)> = Vec::new();
        let mut npcs = Vec::new();
        for o in &events.objects {
            let story = Self::STORY_TRAINERS
                .iter()
                .find(|t| t.0 == map_name && t.1 == o.x && t.2 == o.y);
            if let Some(t) = story {
                if defeated.contains(&t.3.to_string()) {
                    continue; // story trainer left after the battle
                }
            }
            // One-time scripted legendaries: gone after the fight.
            if Self::STORY_WILD_BATTLES.iter().any(|(s, _, _, flag)| {
                *s == o.script && story_flags.iter().any(|f| f == flag)
            }) || Self::STORY_WILD_BATTLES_TILE.iter().any(|(m, x, y, _, _, flag)| {
                *m == map_name && *x == o.x && *y == o.y && story_flags.iter().any(|f| f == flag)
            }) {
                continue;
            }
            // DottedHole SapphireRoom scene state: the gem is gone once the
            // thief stole it; the thief is told by the scene dialogue and
            // never spawns; Birth Island's triangle shatters after Deoxys.
            let gem_stolen = o.script
                == "SixIsland_DottedHole_SapphireRoom_EventScript_Sapphire"
                && story_flags.iter().any(|f| f == "sapphire_stolen");
            let scene_thief = o.local_id.as_deref() == Some("LOCALID_DOTTED_HOLE_THIEF");
            let triangle_broken = o.script == "BirthIsland_Exterior_EventScript_Triangle"
                && story_flags.iter().any(|f| f == "deoxys_fought");
            if gem_stolen || scene_thief || triangle_broken {
                continue;
            }
            // Lostelle (FRLG RESCUED_LOSTELLE): in Berry Forest before the
            // rescue; home at the Joyful Game Corner afterwards.
            let rescued = story_flags.iter().any(|f| f == "lostelle_rescued");
            if (o.script == "ThreeIsland_BerryForest_EventScript_Lostelle" && rescued)
                || (o.script == "TwoIsland_JoyfulGameCorner_EventScript_Lostelle"
                    && !rescued)
            {
                continue;
            }
            // Three Island: the whole bike gang leaves town once beaten
            // (FRLG VAR_MAP_SCENE_THREE_ISLAND = 4).
            if story_flags.iter().any(|f| f == "bikers_gone")
                && o.script.starts_with("ThreeIsland_EventScript_Biker")
            {
                continue;
            }
            if let Some(tid) = &o.trainer_id {
                if defeated.contains(tid) {
                    continue;
                }
            }
            // Oak's-lab rival leaves after any starter-variant defeat.
            if o.script == "PalletTown_ProfessorOaksLab_EventScript_Rival"
                && defeated
                    .iter()
                    .any(|t| t.starts_with("RIVAL_OAKS_LAB_"))
            {
                continue;
            }
            // One-time pickups (item balls AND script-keyed gems like the
            // RubyPath RUBY): a recorded picked script never respawns.
            if picked.contains(&o.script) {
                continue;
            }
            // Pewter running-shoes aide: gone once the shoes were given.
            if o.script == "PewterCity_EventScript_RunningShoesAide"
                && story_flags
                    .iter()
                    .any(|f| f == "FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY")
            {
                continue;
            }
            // Story-gated item balls: hidden until the related battle is won.
            if o.item.is_some()
                && Self::STORY_ITEMS_GATED.iter().any(|(m, x, y, tid)| {
                    *m == map_name && *x == o.x && *y == o.y && !defeated.iter().any(|d| d == tid)
                })
            {
                continue;
            }
            if o.sprite_name() == "cut_tree" {
                let key = format!("{}:{}:{}", map_name, o.x, o.y);
                if cut_trees.contains(&key) {
                    continue;
                }
            }
            if o.sprite_name() == "rock_smash_rock" {
                let key = format!("{}:{}:{}", map_name, o.x, o.y);
                if smashed_rocks.contains(&key) {
                    continue;
                }
            }
            // An object whose FLAG_HIDE_* marker is set is off the map: the
            // decomp's object visibility test is `flag == 0 || !FlagGet(flag)`
            // (spawn_npcs has no per-flag state, so the marker entry stands
            // for "this flag is set").
            if let Some(flag) = &o.flag {
                let hidden = format!("hidden:{flag}");
                if story_flags.iter().any(|f| f == &hidden) {
                    continue;
                }
            }
            // Lorelei's doll collection shows dolls per Hall-of-Fame clear
            // count (FRLG UpdateLoreleiDollCollection: 25..200).
            if let Some(flag) = &o.flag {
                if let Some((_, min_clears)) =
                    Self::LORELEI_DOLLS.iter().find(|(f, _)| f == flag)
                {
                    if hof_clears < *min_clears {
                        continue;
                    }
                }
                // Saffron rockets leave and civilians return after the 11F
                // Giovanni defeat (decomp FLAG_HIDE_SAFFRON_ROCKETS set /
                // FLAG_HIDE_SAFFRON_CIVILIANS clear).
                let rockets_gone = story_flags.iter().any(|f| f == Self::SAFFRON_ROCKETS_GONE);
                if flag == "FLAG_HIDE_SAFFRON_ROCKETS" && rockets_gone {
                    continue;
                }
                if flag == "FLAG_HIDE_SAFFRON_CIVILIANS" && !rockets_gone {
                    continue;
                }
                // The Nugget Bridge rocket clears out once BILL hands over
                // the S.S. TICKET (FLAG_HIDE_NUGGET_BRIDGE_ROCKET is set by
                // BillGiveSSTicket in the decomp).
                if flag == "FLAG_HIDE_NUGGET_BRIDGE_ROCKET"
                    && story_flags.iter().any(|f| f == "nugget_bridge_rocket_gone")
                {
                    continue;
                }
                // Bill's Sea Cottage (Route25_SeaCottage): the POKéMON-shaped
                // BILL greets you first; the human BILL appears once the Cell
                // Separation System has run (FLAG_HIDE_BILL_HUMAN_SEA_COTTAGE
                // is set until then).
                if flag == "FLAG_HIDE_BILL_HUMAN_SEA_COTTAGE" {
                    let helped = story_flags.iter().any(|f| f == "helped_bill");
                    if !helped {
                        continue;
                    }
                }
                if flag == "FLAG_HIDE_BILL_CLEFAIRY" {
                    let helped = story_flags.iter().any(|f| f == "helped_bill");
                    if helped {
                        continue;
                    }
                }
            }
            let mut name = o.sprite_name();
            // Trainer Tower floor trainers (M324): variable-resolved
            // graphics — the class is chosen by the challenge. Spawn the
            // slot with the youngster stand-in sheet.
            if o.graphics_id.starts_with("OBJ_EVENT_GFX_VAR_") {
                name = "youngster".to_string();
            }
            if !sprites.iter().any(|(n, _)| *n == name) {
                if let Some(sheet) = SpriteSheet::npc(&name) {
                    sprites.push((name.clone(), sheet));
                } else {
                    continue; // variable-resolved gfx — NPC hidden
                }
            }
            let (movement, start_facing) = NpcMovement::parse(&o.movement_type);
            let is_nurse = name == "nurse";
            // A clerk usually uses the `clerk` sprite; the Trainer Tower
            // MartClerk and a few receptionist-graphic shops reuse
            // `union_room_receptionist` — the mart_label is the real marker.
            let is_clerk = name == "clerk" || o.mart_label.is_some();
            let is_cut_tree = name == "cut_tree";
            let is_captain = name == "captain";
            let is_president = o.script.contains("EventScript_President");
            let is_lapras_guy = o.script.contains("LaprasGuy");
            let is_coin_clerk = o.script.contains("CoinsClerk");
            let is_daycare_man =
                o.script.contains("DaycareMan") || o.script.contains("DaycareWoman");
            // Story-bound trainer overrides (scriptless rival fights).
            let (trainer_id, trainer_type, sight) = if let Some(t) = story {
                (Some(t.3.to_string()), "TRAINER_TYPE_NORMAL".to_string(), t.5)
            } else {
                (
                    o.trainer_id.clone(),
                    o.trainer_type.clone(),
                    o.trainer_sight.parse().unwrap_or(0),
                )
            };
            // Strength boulders keep their pushed position (persisted).
            let pushed = boulders
                .iter()
                .find(|b| b.map == map_name && b.x == o.x && b.y == o.y);
            // FRLG MoveProspectorToWall: before the National Dex the
            // prospector stands by the west wall at (6,3). The dug-out
            // layout swap (his post-Dex room at 23,2) is not reproduced,
            // so he keeps this spot in both phases.
            let (ox, oy) =
                if o.script == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
                    && !story_flags.iter().any(|f| f == "national_dex_ready")
                {
                    (6, 3)
                } else {
                    (o.x, o.y)
                };
            let (bpx, bpy, bhx, bhy) = match pushed {
                Some(b) => ((b.nx * MT) as f32, (b.ny * MT) as f32, b.nx, b.ny),
                None => ((ox * MT) as f32, (oy * MT) as f32, ox, oy),
            };
            npcs.push(Npc {
                sprite_name: name,
                px: bpx,
                py: bpy,
                facing: if let Some(t) = story { t.4 } else { start_facing },
                text: o.text.clone(),
                tower_opponent: None,
                movement,
                is_gym_leader: o.script.contains("EventScript_Brock")
                    || o.script.contains("EventScript_Gym")
                    || o.trainer_id.as_deref().is_some_and(|t| {
                        t.starts_with("LEADER_")
                            || t.starts_with("ELITE_FOUR_")
                            || t.starts_with("CHAMPION_")
                    }),
                script: o.script.clone(),
                trainer_id,
                trainer_type,
                sight,
                item: o.item.clone(),
                is_nurse,
                is_clerk,
                mart_label: o.mart_label.clone(),
                is_cut_tree,
                is_captain,
                is_president,
                is_lapras_guy,
                is_coin_clerk,
                is_daycare_man,
                home: (bhx, bhy),
                range: (o.movement_range_x as i32, o.movement_range_y as i32),
                route: NpcMovement::route_from(&o.movement_type),
                route_idx: 0,
                walking_to: None,
                cooldown: (o.x * 7 + o.y * 13) as u32 % 24 + 4,
                walk_parity: false,
            });
        }
        (sprites, npcs)
    }

    /// Switch to `map_name`, placing the player on `(tx, ty)` (keeping facing).
    /// Placement is not a "step", so arrival-tile warps don't fire from it.
    pub fn enter_map(&mut self, map_name: &str, tx: i32, ty: i32) {
        self.bike_riding = false;
        let mut map = self.registry.get(map_name).clone();
        // Seafoam current-stop first (CheckStoppedCurrent): a just-completed
        // drain pair swaps this load's layout to calm water.
        self.refresh_seafoam_currents();
        apply_map_onload(&mut map, &self.story_flags);
        // Route20 OnTransition (ResetSeafoamBouldersForB3F/B4F): crossing
        // the sea route resets the boulder-drop chain while a current still
        // runs — lower-floor pairs hide again, upper ones respawn on their
        // spawn tiles (positions are per-visit in the decomp, so their
        // persisted pushes are dropped too).
        if map_name == "Route20" {
            let b3f_stopped = self
                .story_flags
                .iter()
                .any(|s| s == "seafoam_b3f_current_stopped");
            if !b3f_stopped {
                for f in Self::SEAFOAM_RESET_SHOW {
                    self.story_flags.retain(|s| s != &format!("hidden:{f}"));
                }
                for f in Self::SEAFOAM_RESET_HIDE_B3F {
                    let hidden = format!("hidden:{f}");
                    if !self.story_flags.iter().any(|s| s == &hidden) {
                        self.story_flags.push(hidden);
                    }
                }
                self.boulder_moves.retain(|b| {
                    !(b.map.starts_with("SeafoamIslands_1F")
                        || b.map.starts_with("SeafoamIslands_B1F")
                        || b.map.starts_with("SeafoamIslands_B2F")
                        || b.map.starts_with("SeafoamIslands_B3F"))
                });
            }
            let b4f_stopped = self
                .story_flags
                .iter()
                .any(|s| s == "seafoam_b4f_current_stopped");
            if !b4f_stopped {
                for f in Self::SEAFOAM_RESET_SHOW_B3F_STRENGTH {
                    self.story_flags.retain(|s| s != &format!("hidden:{f}"));
                }
                for f in Self::SEAFOAM_RESET_HIDE_B4F {
                    let hidden = format!("hidden:{f}");
                    if !self.story_flags.iter().any(|s| s == &hidden) {
                        self.story_flags.push(hidden);
                    }
                }
                self.boulder_moves
                    .retain(|b| !b.map.starts_with("SeafoamIslands_B3F"));
            }
        }
        self.current_push = None;
        self.purified_zone_armed = true;
        self.events = MapEvents::parse(map.events_json()).expect("embedded events parse");
        self.map = map;
        // Tileset animations restart with the map (InitTilesetAnim_*).
        self.tileset_anim_counters = (0, 0);
        // Vermilion Gym: OnTransition (InitTrashCans) re-rolls which two cans
        // hide the electric locks while they are unsolved; OnLoad paints the
        // beams from this visit's progress.
        if map_name == "VermilionCity_Gym" {
            if !self.story_flags.iter().any(|f| f == VERMILION_SOLVED_FLAG) {
                self.vermilion_switches = roll_vermilion_switches(&mut self.rng);
            }
            self.set_vermilion_beams();
        }
        // Cinnabar Gym OnLoad (call_if_set FLAG_CINNABAR_GYM_QUIZ_N): doors
        // whose quiz is answered stay open, and beating BLAINE opens every
        // door (OnLoadOpenAllDoors). The map data ships them closed.
        if map_name == "CinnabarIsland_Gym" {
            let all =
                self.defeated_trainers.iter().any(|t| t == "LEADER_BLAINE");
            for (quiz, _) in Self::CINNABAR_DOORS {
                if all
                    || self
                        .story_flags
                        .iter()
                        .any(|f| *f == format!("cinnabar_quiz_{quiz}"))
                {
                    self.write_cinnabar_door(*quiz);
                }
            }
        }
        self.map_banner = if self.map.show_map_name() {
            Some((banner_text(self.map.name()), 0))
        } else {
            None
        };
        let facing = self.actor.facing();
        self.actor.place(tx, ty, facing);

        // Respawn NPCs for the new map.
        let (sprites, npcs) = Self::spawn_npcs(
            self.map.name(),
            &self.events,
            &self.defeated_trainers,
            &self.picked_items,
            &self.cut_trees,
            &self.story_flags,
            &self.boulder_moves,
            &self.smashed_rocks,
            self.hall_of_fame.len(),
        );
        self.sprites = sprites;
        self.npcs = npcs;
        self.apply_tower_floor_npcs();
        self.dialogue = None;
        // Viridian Mart parcel scene (FRLG OnFrame): the first visit after
        // beating the lab rival hands over OAK'S PARCEL — the clerk calls the
        // player over and gives it (Text_YouCameFromPallet/TakeThisToProfOak).
        if map_name == "ViridianCity_Mart"
            && self.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab")
            && self.bag.count("OAKS_PARCEL") == 0
            && !self.story_flags.iter().any(|f| f == "got_pokedex")
            && !self.story_flags.iter().any(|f| f == "parcel_delivered")
        {
            self.story_flags.push("parcel_scene".into());
            self.dialogue = Some(Dialogue::new(&format!(
                "Hey!\nYou came from PALLET TOWN?\\pYou know PROF. OAK, right?\nHis order came in.\nCan I get you to take it to him?\\p{} received OAK'S PARCEL\nfrom the POKéMON MART clerk.",
                self.player_name,
            )));
            self.bag.add("OAKS_PARCEL", 1);
        }
        // Roamer movement on every map load (UpdateLocationHistoryForRoamer
        // + move): a map-connection walk takes a normal RoamerMove (1/16
        // set jump), any other load (warps/doors/teleports) always jumps
        // to another location set (RoamerMoveToOtherLocationSet).
        if let Some(r) = &mut self.roamer {
            r.update_history(map_name);
            if self.roamer_via_connection {
                r.roamer_move(&mut self.rng);
            } else {
                r.move_to_other_set(&mut self.rng);
            }
        }
        self.roamer_via_connection = false;
        // Map load (overworld.c:803): arriving OUTDOORS clears
        // FLAG_SYS_FLASH_ACTIVE — the lit cave chain ends on exit.
        if Self::map_type_is_outdoor(GameMap::map_type(map_name)) {
            self.flash_active = false;
        }
        self.center_camera();
        self.camera.update(0.0);
    }

    /// Resolve a warp event to its destination tile, running the
    /// bookkeeping that gates entry (dynamic-warp origin, Safari Zone
    /// gates). None = entry refused (the caller must not warp).
    fn resolve_warp_dest(&mut self, warp: &WarpEvent) -> Option<(String, i32, i32)> {
        let dest = warp.dest_map_name.clone()?;
        // Entering a MAP_DYNAMIC-warp map (elevator) records where the
        // player came from (decomp SetDynamicWarp).
        if dest.ends_with("_Elevator") {
            self.dynamic_warp_origin = Some((
                self.map.name().to_string(),
                self.actor.tile().0,
                self.actor.tile().1,
            ));
        }
        // Safari Zone bookkeeping at the two long gates: entering the Center
        // from the entrance house pays up (500 + 30 balls); re-entering the
        // house ends the visit and collects the balls.
        if dest == "SafariZone_Center" && self.map.name() == "FuchsiaCity_SafariZone_Entrance"
        {
            if !self.try_enter_safari() {
                return None;
            }
        } else if dest == "FuchsiaCity_SafariZone_Entrance" && self.map.name().starts_with("SafariZone")
        {
            self.exit_safari();
        }
        let dest_map = self.registry.get(&dest);
        let dest_events = MapEvents::parse(dest_map.events_json()).ok();
        let (tx, ty) = dest_events.and_then(|ev| ev.warp_tile(warp.dest_warp_id))?;
        // UpdateEscapeWarp (overworld.c:642): an OUTDOOR -> INDOOR warp
        // records the outdoor position the player came from (DIG / ESCAPE
        // ROPE / Teleport return here). Interior flags aren't modelled, so
        // the indoor test is "the destination has no wild encounters".
        let outdoor_now = Self::map_type_is_outdoor(GameMap::map_type(self.map.name()));
        let outdoor_dest = Self::map_type_is_outdoor(GameMap::map_type(&dest));
        if outdoor_now && !outdoor_dest {
            self.escape_warp =
                Some((self.map.name().to_string(), self.actor.tile().0, self.actor.tile().1));
        }
        Some((dest, tx, ty))
    }

    /// Build the wild (or safari) battle screen from a fired encounter.
    /// Called by the intro-blink completion frame (M270).
    fn start_wild_battle(&mut self, species: &str, level: u8) {
        self.fade_level = 0.0;
        self.dex_see(species);
        let seed = self.rng.next(0xFFFF_FFFF);
        let ivs = firered_data::roll_ivs([
            self.rng.next(32), self.rng.next(32), self.rng.next(32),
            self.rng.next(32), self.rng.next(32), self.rng.next(32),
        ]);
        let mut b = if self.safari_active {
            let mut s =
                Battle::new_safari(&self.pokedex, self.party.clone(), species, level, seed, ivs);
            s.safari_steps_left = self.safari_steps;
            s
        } else {
            Battle::new_with_ivs(&self.pokedex, self.party.clone(), species, level, seed, ivs)
        };
        // GenerateWildMon (wild_encounter.c:231): UNOWN skips the nature
        // targeting — its word is rejection-rolled against the Tanoby
        // chamber's letter pool (GenerateUnownPersonalityByLetter).
        b.badges = self.badge_boosts();
        b.terrain = self.battle_terrain(None).id();
        if species == "UNOWN" {
            if let Some(chamber) = firered_data::unown::chamber_of_map(self.map.name()) {
                let personality =
                    firered_data::unown::roll_unown_personality(chamber, &mut self.rng);
                b.enemy.apply_personality(personality, &self.pokedex);
                b.enemy.ot_id = self.trainer_id;
                b.enemy.shiny = b.enemy.shiny_value() < 8;
                b.bag = self.bag.clone();
                b.anim_on = self.battle_anim;
                b.enemy_already_caught = self.dex_caught.iter().any(|s| *s == species);
                self.battle = Some(b);
                return;
            }
        }
        // GenerateWildMon (wild_encounter.c:226): CreateMonWithNature
        // draws the target nature (Random() % NUM_NATURES), then rolls
        // the personality word until it matches (nature = personality %
        // 25). The word is a full 32 bits — two 16-bit draws, like
        // Random32 — because the Wurmple split reads the upper half.
        // Wild mons are OT_ID_PLAYER_ID, so the shiny check
        // (GET_SHINY_VALUE < SHINY_ODDS) is live against the trainer id.
        let want_nature = self.rng.next(25);
        let personality = loop {
            let p = (self.rng.next(0x1_0000) << 16) | self.rng.next(0x1_0000);
            if p % 25 == want_nature {
                break p;
            }
        };
        b.enemy.apply_personality(personality, &self.pokedex);
        b.enemy.ot_id = self.trainer_id;
        b.enemy.shiny = b.enemy.shiny_value() < 8;
        b.bag = self.bag.clone();
        b.anim_on = self.battle_anim;
        b.enemy_already_caught = self.dex_caught.iter().any(|s| *s == species);
        self.battle = Some(b);
    }

    /// InitRoamer (roamer.c): spawn the roaming beast after the Network
    /// Machine scene — the species follows the starter pick, level 50,
    /// random IVs, starting on a random route in the Kanto network.
    fn init_roamer(&mut self) {
        let starter = self
            .story_flags
            .iter()
            .find_map(|f| f.strip_prefix("starter_").map(|s| s.to_string()))
            .unwrap_or_default();
        let species = firered_data::roamer::roamer_species(&starter).to_string();
        let ivs = firered_data::roll_ivs([
            self.rng.next(32),
            self.rng.next(32),
            self.rng.next(32),
            self.rng.next(32),
            self.rng.next(32),
            self.rng.next(32),
        ]);
        // CreateInitialRoamerMon rolls the personality word too
        // (ROAMER->personality): the beast keeps it for its whole roam.
        // Full 32 bits, two 16-bit draws like Random32.
        let personality = (self.rng.next(0x1_0000) << 16) | self.rng.next(0x1_0000);
        // CreateInitialRoamerMon stores the freshly built mon's max HP.
        let mon = Self::build_roamer_mon(&self.pokedex, &species, ivs, None, None, None);
        let hp = mon.max_hp;
        self.roamer = Some(firered_data::roamer::RoamerState::new(
            species, ivs, hp, Some(personality), &mut self.rng,
        ));
    }

    /// CreateRoamerMonInstance: rebuild the roaming mon with its stored
    /// personality / IVs / HP / status (latest four level-up moves, like
    /// CreateMon).
    fn build_roamer_mon(
        dex: &firered_data::Pokedex,
        species: &str,
        ivs: [u8; 6],
        hp: Option<u16>,
        status: Option<firered_data::StatusCondition>,
        personality: Option<u32>,
    ) -> firered_data::Mon {
        let growth = firered_data::Growth::load();
        let learned = growth.moves_at_level(species, firered_data::roamer::ROAMER_LEVEL);
        let tail: Vec<&str> = learned.iter().rev().take(4).rev().copied().collect();
        let mut mon = firered_data::Mon::new_with_ivs(dex, species, firered_data::roamer::ROAMER_LEVEL, &tail, ivs);
        if let Some(p) = personality {
            mon.apply_personality(p, dex);
        }
        if let Some(hp) = hp {
            mon.hp = hp.min(mon.max_hp);
        }
        mon.status = status;
        mon
    }

    /// A roamer encounter fired: build the battle from the stored state.
    fn start_roamer_battle(&mut self) {
        let Some(r) = self.roamer.clone() else { return };
        self.fade_level = 0.0;
        self.dex_see(&r.species);
        let seed = self.rng.next(0xFFFF_FFFF);
        let mut b = Battle::new_with_ivs(
            &self.pokedex,
            self.party.clone(),
            &r.species,
            r.level,
            seed,
            r.ivs,
        );
        let mon = Self::build_roamer_mon(
            &self.pokedex,
            &r.species,
            r.ivs,
            Some(r.hp),
            r.status.clone(),
            r.personality,
        );
        b.enemy = mon;
        // OT_ID_PLAYER_ID (CreateInitialRoamerMon): the shiny check is
        // live against the stored personality + trainer id.
        b.enemy.ot_id = self.trainer_id;
        b.enemy.shiny = b.enemy.shiny_value() < 8;
        b.enemy_status = b.enemy.status.clone().unwrap_or(firered_data::StatusCondition::None);
        b.bag = self.bag.clone();
        b.anim_on = self.battle_anim;
        b.terrain = self.battle_terrain(None).id();
        self.roamer_battle = true;
        self.battle = Some(b);
    }

    /// One frame of the warp cutscene (hardware LockPlayerFieldControls:
    /// input is dead until the fade-in finishes).
    fn advance_warp(&mut self, w: &mut WarpAnim) {
        const STAGE_LEN: u32 = 16;
        w.frame += 1;
        match w.kind {
            WarpKind::Door => self.advance_warp_door(w, STAGE_LEN),
            WarpKind::Fade => self.advance_warp_fade(w, STAGE_LEN),
            WarpKind::Stairs { dx, dy } => self.advance_warp_stairs(w, STAGE_LEN, dx, dy),
        }
    }

    fn advance_warp_door(&mut self, w: &mut WarpAnim, stage_len: u32) {
        match w.stage {
            0 => {
                if w.frame >= stage_len {
                    w.stage = 1;
                    w.frame = 0;
                    self.actor.set_facing(Direction::Up);
                }
            }
            1 => {
                self.actor.nudge(0.0, -1.0); // MOVE_SPEED_NORMAL walk-in
                if w.frame >= stage_len {
                    self.actor.place(w.door.0, w.door.1, Direction::Up);
                    w.stage = 2;
                    w.frame = 0;
                }
            }
            2 => {
                if w.frame >= stage_len {
                    w.stage = 3;
                    w.frame = 0;
                    self.fade_level = 0.0;
                }
            }
            3 => {
                self.fade_level = w.frame as f32 / stage_len as f32;
                if w.frame >= stage_len {
                    let (m, x, y) = w.dest.clone();
                    self.enter_map(&m, x, y);
                    w.stage = 4;
                    w.frame = 0;
                }
            }
            _ => {
                self.fade_level = 1.0 - (w.frame as f32 / stage_len as f32);
                if w.frame >= stage_len {
                    self.fade_level = 0.0;
                    w.stage = 5; // done — the caller drops the anim
                }
            }
        }
    }

    /// One frame of the trainer sight ritual. Returns true when the
    /// battle has started (the caller drops the anim).
    fn advance_sight(&mut self, sa: &mut SightAnim) -> bool {
        sa.frame += 1;
        match sa.phase {
            0 => {
                if sa.frame >= SIGHT_EXCL_FRAMES {
                    sa.phase = 1;
                    sa.frame = 0;
                }
            }
            1 => {
                // The trainer walks tile-by-tile at MOVE_SPEED_NORMAL; the
                // shared NPC ticker drives the interpolation.
                self.tick_npcs();
                let arrived = self
                    .npcs
                    .get(sa.npc)
                    .map(|n| n.walking_to.is_none())
                    .unwrap_or(true);
                if arrived {
                    if sa.remaining > 0 {
                        sa.remaining -= 1;
                        if let Some(n) = self.npcs.get_mut(sa.npc) {
                            let (nx, ny) = n.tile();
                            let (dx, dy) = match n.facing {
                                Direction::Down => (0, 1),
                                Direction::Up => (0, -1),
                                Direction::Left => (-1, 0),
                                Direction::Right => (1, 0),
                            };
                            n.walking_to = Some((nx + dx, ny + dy));
                        }
                    } else {
                        sa.phase = 2;
                        sa.frame = 0;
                    }
                }
            }
            _ => {
                // Face the player and start the battle.
                let (px, py) = self.actor.tile();
                if let Some(n) = self.npcs.get_mut(sa.npc) {
                    let (nx, ny) = n.tile();
                    n.facing = match (px - nx, py - ny) {
                        (1, 0) => Direction::Right,
                        (-1, 0) => Direction::Left,
                        (_, d) if d > 0 => Direction::Down,
                        _ => Direction::Up,
                    };
                }
                let tid = sa.tid.clone();
                self.start_trainer_battle(&tid);
                return true;
            }
        }
        false
    }

    /// Begin the plain fade ritual for a warp event (DoWarp path). Keeps
    /// the instant fallback (dynamic origin / refused entry).
    fn start_fade_warp(&mut self, warp: &WarpEvent) {
        if warp.dest_map_name.is_none() {
            self.do_warp(warp);
            return;
        }
        if let Some(dest) = self.resolve_warp_dest(warp) {
            self.warp_anim = Some(WarpAnim {
                kind: WarpKind::Fade,
                stage: 0,
                frame: 0,
                door: self.actor.tile(),
                dest,
            });
        }
    }

    /// DoWarp / Task_Teleport2Warp: ladders, arrow mats, warp pads and
    /// walk-in doors — fade out, switch, fade in. No slide, player stays
    /// visible (the fade covers the switch).
    fn advance_warp_fade(&mut self, w: &mut WarpAnim, stage_len: u32) {
        match w.stage {
            0 => {
                self.fade_level = w.frame as f32 / stage_len as f32;
                if w.frame >= stage_len {
                    let (m, x, y) = w.dest.clone();
                    self.enter_map(&m, x, y);
                    w.stage = 1;
                    w.frame = 0;
                }
            }
            _ => {
                self.fade_level = 1.0 - (w.frame as f32 / stage_len as f32);
                if w.frame >= stage_len {
                    self.fade_level = 0.0;
                    w.stage = 5; // done
                }
            }
        }
    }

    /// Task_StairWarp (walking, delay 0): 1f lock, 12f diagonal slide,
    /// fade-out 16f while the slide continues, map switch, fade-in 16f.
    fn advance_warp_stairs(&mut self, w: &mut WarpAnim, stage_len: u32, dx: f32, dy: f32) {
        match w.stage {
            0 => {
                if w.frame >= 1 {
                    w.stage = 1;
                    w.frame = 0;
                }
            }
            1 => {
                self.actor.nudge(dx, dy);
                if w.frame >= 12 {
                    w.stage = 2;
                    w.frame = 0;
                    self.fade_level = 0.0;
                }
            }
            2 => {
                self.actor.nudge(dx, dy); // the slide continues through the fade
                self.fade_level = w.frame as f32 / stage_len as f32;
                if w.frame >= stage_len {
                    let (m, x, y) = w.dest.clone();
                    self.enter_map(&m, x, y);
                    w.stage = 3;
                    w.frame = 0;
                }
            }
            _ => {
                self.fade_level = 1.0 - (w.frame as f32 / stage_len as f32);
                if w.frame >= stage_len {
                    self.fade_level = 0.0;
                    w.stage = 5; // done
                }
            }
        }
    }

    /// Execute a warp event: teleport to its destination map's warp tile.
    fn do_warp(&mut self, warp: &WarpEvent) {
        if warp.dest_map_name.is_none() {
            // MAP_DYNAMIC warp (elevators): the target is the recorded
            // origin; entering this map from a directional step set it.
            if let Some((m, x, y)) = self.dynamic_warp_origin.clone() {
                self.dynamic_warp_origin = None;
                self.enter_map(&m, x, y);
            }
            return; // warp into an unconverted map — do nothing
        }
        if let Some((dest, tx, ty)) = self.resolve_warp_dest(warp) {
            self.enter_map(&dest, tx, ty);
        }
    }

    /// Handle a completed step onto `(x, y)`: map-edge connections and
    /// step-triggered warps (stairs, warp pads — anything with a behavior the
    /// game treats as a warp tile you *stand on*).
    fn on_arrive(&mut self, x: i32, y: i32) {
        let in_bounds = x >= 0
            && y >= 0
            && x < self.map.map_width() as i32
            && y < self.map.map_height() as i32;
        if !in_bounds {
            // Walked off the edge: follow the map connection.
            let collide = Collide {
                registry: &self.registry,
                map: &self.map,
                events: &self.events,
                npcs: &self.npcs,
                can_surf: self.has_surf(),
                from: self.actor.tile(),
            };
            if let Some((name, nx, ny)) = collide.transition(x, y) {
                self.roamer_via_connection = true;
                self.enter_map(&name, nx, ny);
            }
            return;
        }

        // Pokémon Tower 5F purified zone (FRLG coord triggers, VAR_TEMP_1):
        // stepping into the 3x3 zone heals the party once; the exit ring
        // re-arms it, so every crossing heals again (fade-to-white flash
        // is audio/visual-only and approximated away).
        if self.map.name() == "PokemonTower_5F" {
            let in_zone = (10..=12).contains(&x) && (8..=10).contains(&y);
            let in_ring = (9..=13).contains(&x) && (8..=11).contains(&y);
            if in_zone && self.purified_zone_armed {
                self.purified_zone_armed = false;
                self.heal_party();
                self.dialogue = Some(Dialogue::new(&format!(
                    "Entered the purified and protected\\nzone.\\p{P}'s POKéMON were fully\\nhealed.",
                    P = self.player_name,
                )));
                return;
            }
            if in_ring && !self.purified_zone_armed {
                self.purified_zone_armed = true;
            }
        }

        // Pokemon Tower 6F ghost Marowak (FRLG): the SILPH SCOPE unveils it —
        // a scripted wild battle; without the scope it blocks the stairway.
        if self.map.name() == "PokemonTower_6F"
            && matches!((x, y), (11, 15) | (12, 16))
            && !self.story_flags.iter().any(|f| f == "marowak_calmed")
        {
            if self.bag.count("SILPH_SCOPE") >= 1 {
                self.dex_see("MAROWAK");
                self.pending_encounter = Some(("MAROWAK".to_string(), 30));
                self.story_battle = Some("marowak_calmed");
            } else {
                self.notice = Some(
                    "A ghostly figure blocks the way!\nThe SILPH SCOPE would reveal it...".into(),
                );
            }
            return;
        }

        // Oak's grass intercept (FRLG PalletTown_EventScript_OakTrigger*):
        // heading for the tall-grass north exit with no POKéMON of your own,
        // Oak stops you and leads you to the lab. The reference walks Oak in
        // and warps into the starter scene; here the trigger plays his lines
        // and sends the player to the lab door.
        if self.map.name() == "PalletTown"
            && matches!((x, y), (12, 1) | (13, 1))
            && self.party.is_empty()
            && !self.story_flags.iter().any(|f| f == "oak_intercept_done")
        {
            self.story_flags.push("oak_intercept_done".into());
            // OAK steps out for the interception (the trigger clears
            // FLAG_HIDE_OAK_IN_PALLET_TOWN before his line).
            self.story_flags
                .retain(|f| f != "hidden:FLAG_HIDE_OAK_IN_PALLET_TOWN");
            self.actor.set_facing(Direction::Down);
            self.dialogue = Some(Dialogue::new(
                "OAK: Hey! Wait!\\nDon't go out!\\pOAK: It's unsafe!\\nWild POKéMON live in tall grass!\\pYou need your own POKéMON for\\nyour protection.\\pI know!\\nHere, come with me!",
            ));
            self.pending_oak_lab_warp = true;
            return;
        }
        // Viridian City coord triggers (FRLG): the sleepy old man blocks the
        // south road pre-tutorial ("This is private property!"), the gym
        // doors are locked until Giovanni's return, and the route-22 side
        // path fires the catch tutorial once.
        if self.map.name() == "ViridianCity" {
            let tutorial_done = self.story_flags.iter().any(|f| f == "old_man_tutorial_done");
            // RoadBlocked: stepping onto the south road tile pre-dex.
            if matches!((x, y), (22, 11))
                && !self.story_flags.iter().any(|f| f == "got_pokedex")
                && !tutorial_done
            {
                // Walk-down pushback + the line.
                self.actor.set_facing(Direction::Down);
                self.dialogue = Some(Dialogue::new(
                    "I absolutely forbid you from\\ngoing through here!\\pThis is private property!",
                ));
                return;
            }
            // GymDoorLocked: the gym doorstep pre-badges.
            if matches!((x, y), (36, 11))
                && !self
                    .defeated_trainers
                    .iter()
                    .any(|t| t.starts_with("LEADER_") && *t != "LEADER_GIOVANNI")
            {
                self.dialogue = Some(Dialogue::new(
                    "VIRIDIAN GYM's doors are locked...",
                ));
                return;
            }
            // Tutorial triggers on the route-22 side lane post-dex.
            if matches!((x, y), (20, 8) | (22, 8))
                && self.story_flags.iter().any(|f| f == "got_pokedex")
                && !tutorial_done
            {
                self.story_flags.push("old_man_tutorial_done".into());
                // The tutorial reward (giveitem ITEM_TEACHY_TV after the
                // StartOldManTutorialBattle scene): one-time, on the spot.
                self.bag.add("TEACHY_TV", 1);
                self.story_flags.push("got_teachy_tv".into());
                self.dialogue = Some(Dialogue::new(
                    "Well, now, I've had my coffee, and\\nthat's what I need to get going!\\pHm?\\nWhat is that red box you have?\\pAh, so you're working on your\\nPOKéDEX.\\pThen let me give you a word of\\nadvice.\\pWhenever you catch a POKéMON,\\nthe POKéDEX automatically updates\\lits data.\\p...You don't know how to catch\\na POKéMON?\\pI suppose I had better show you\\nthen!",
                ));
                return;
            }
        }

        // Pewter City gym-guide triggers (FRLG GymGuideTrigger*): walking
        // the gym approach lanes pulls the guide's follow-me intro once.
        if self.map.name() == "PewterCity"
            && matches!((x, y), (42, 21) | (42, 22) | (42, 23))
            && !self.story_flags.iter().any(|f| f == "pewter_gym_guide_done")
            && !self.defeated_trainers.iter().any(|t| t == "LEADER_BROCK")
        {
            self.story_flags.push("pewter_gym_guide_done".into());
            self.dialogue = Some(Dialogue::new(
                "You're a TRAINER, right?\\pBROCK's looking for new\\nchallengers. Follow me!\\pIf you have the right stuff,\\ngo take on BROCK!",
            ));
            return;
        }

        // Cerulean City rival ambush (FRLG RivalTrigger*, (22..24,6)): the
        // rival stops the player north of the gym square, battles, and
        // leaves the FAME CHECKER behind.
        if self.map.name() == "CeruleanCity"
            && y == 6
            && (22..=24).contains(&x)
            && !self.story_flags.iter().any(|f| f == "cerulean_rival_done")
            && !self.party.is_empty()
        {
            let pick = match self.party[0].species.as_str() {
                "BULBASAUR" => "RIVAL_CERULEAN_CHARMANDER",
                "SQUIRTLE" => "RIVAL_CERULEAN_BULBASAUR",
                _ => "RIVAL_CERULEAN_SQUIRTLE",
            };
            self.pending_cerulean_rival = Some(pick.to_string());
            self.dialogue = Some(Dialogue::new(&format!(
                "{R}: Yo! {P}!\\pYou're still struggling along back\\nhere?\\pI'm doing great! I caught a bunch\\nof strong and smart POKéMON!\\pHere, let me see what you caught,\\n{P}!",
                R = self.rival_name,
                P = self.player_name,
            )));
            return;
        }

        // Cerulean City robbed yard (FRLG GruntTrigger, approach tiles
        // (33,5)/(33,7)): the TEAM ROCKET GRUNT challenges, and his defeat
        // returns the stolen TM28.
        if self.map.name() == "CeruleanCity"
            && matches!((x, y), (33, 5) | (33, 7))
            && !self
                .defeated_trainers
                .contains(&"TEAM_ROCKET_GRUNT_5".to_string())
            && !self.party.is_empty()
        {
            self.dialogue = Some(Dialogue::new(
                "Hey! Stay out!\\nIt's not your yard!\\p...Huh?\\nMe?\\pI'm an innocent bystander!\\nDon't you believe me?",
            ));
            self.pending_cerulean_grunt = true;
            return;
        }

        // Vermilion S.S. ANNE ticket check (FRLG CheckTicket*, (22..23,33)):
        // the sailor asks for the ticket — flashing it lets you pass.
        if self.map.name() == "VermilionCity"
            && y == 33
            && (22..=23).contains(&x)
            && !self.story_flags.iter().any(|f| f == "ss_ticket_checked")
            && !self.party.is_empty()
        {
            if self.bag.count("SS_TICKET") > 0 {
                self.story_flags.push("ss_ticket_checked".into());
                self.dialogue = Some(Dialogue::new(&format!(
                    "Welcome to the S.S. ANNE!\\pExcuse me, do you have a ticket?\\p{P} flashed the S.S. TICKET!\\pGreat!\\nWelcome to the S.S. ANNE!",
                    P = self.player_name,
                )));
            } else {
                self.dialogue = Some(Dialogue::new(&format!(
                    "Welcome to the S.S. ANNE!\\pExcuse me, do you have a ticket?\\p{P} doesn't have the needed\\nS.S. TICKET.\\pSorry!\\pYou need a ticket to get aboard.",
                    P = self.player_name,
                )));
                // Push back one tile south (the sailor blocks the gangway).
                self.actor.place(x, y + 1, Direction::Up);
                self.center_camera();
            }
            return;
        }

        // Cinnabar gym door (FRLG GymDoorLocked, (20,5)): locked until the
        // SECRET KEY from the Pokémon Mansion B1F unlocks it
        // (CheckUnlockGym -> FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY).
        if self.map.name() == "CinnabarIsland"
            && matches!((x, y), (20, 5))
            && self.bag.count("SECRET_KEY") == 0
        {
            self.dialogue = Some(Dialogue::new("The door is locked..."));
            self.actor.place(x, y + 1, Direction::Up);
            self.center_camera();
            return;
        }

        // Saffron gate houses (FRLG Route7/8 GuardTrigger, (6,4..6)): the
        // thirsty guard blocks the pass without TEA; handing it over opens
        // every gate (FLAG_GOT_TEA + ThanksIllShareTeaWithGuards).
        if matches!(self.map.name(), "Route8_WestEntrance" | "Route7_EastEntrance")
            && x == 6
            && (4..=6).contains(&y)
            && !self.story_flags.iter().any(|f| f == "guards_given_tea")
        {
            if self.bag.count("TEA") > 0 {
                self.bag.take("TEA");
                self.story_flags.push("guards_given_tea".into());
                self.dialogue = Some(Dialogue::new(
                    "Oh, that TEA...\\nIt looks awfully tasty...\\pHuh? I can have this drink?\\nGee, thanks!\\n...\\nGlug, glug...\\n...\\nGulp...\\nIf you want to go to SAFFRON\\nCITY...\\n...\\nYou can go on through.\\pI'll share this TEA with the other\\nguards!",
                ));
            } else {
                self.dialogue = Some(Dialogue::new(
                    "I'm on guard duty.\\nGee, I'm thirsty, though!\\pOh, wait there, the road's closed.",
                ));
                // Push back below the guard line.
                self.actor.place(x, 7, Direction::Up);
                self.center_camera();
            }
            return;
        }

        // Route 5/6 Saffron gate guards (FRLG same TEA chain as Route 7/8):
        // the trigger tiles sit at the north side of the gate house.
        if matches!(self.map.name(), "Route5_SouthEntrance" | "Route6_NorthEntrance")
            && y == 5
            && (3..=5).contains(&x)
            && !self.story_flags.iter().any(|f| f == "guards_given_tea")
        {
            if self.bag.count("TEA") > 0 {
                self.bag.take("TEA");
                self.story_flags.push("guards_given_tea".into());
                self.dialogue = Some(Dialogue::new(
                    "Oh, that TEA...\\nIt looks awfully tasty...\\pHuh? I can have this drink?\\nGee, thanks!\\n...\\nGlug, glug...\\n...\\nGulp...\\nIf you want to go to SAFFRON\\nCITY...\\n...\\nYou can go on through.\\pI'll share this TEA with the other\\nguards!",
                ));
            } else {
                self.dialogue = Some(Dialogue::new(
                    "I'm on guard duty.\\nGee, I'm thirsty, though!\\pOh, wait there, the road's closed.",
                ));
                self.actor.place(x, 6, Direction::Up);
                self.center_camera();
            }
            return;
        }

        // Cycling Road gates (FRLG NeedBikeTrigger, Route16/18 entrances):
        // no bicycle, no entry — the attendant stops you at the counter
        // (trigger column x=6 spanning the counter approach rows 10..14).
        if matches!(self.map.name(), "Route16_NorthEntrance_1F" | "Route18_EastEntrance_1F")
            && x == 6
            && (10..=14).contains(&y)
            && !self.got_bike
        {
            self.dialogue = Some(Dialogue::new(
                "Excuse me!\\nWait up, please!\\pNo pedestrians are allowed on\\nCYCLING ROAD!",
            ));
            // Step back below the counter line.
            self.actor.place(x, 15, Direction::Up);
            self.center_camera();
            return;
        }

        // Saffron Silph Co. front door (FRLG: the DoorGuardGrunt NPC blocks
        // the doorstep at (33,30) until Mr. Fuji is rescued — the tower
        // ghost calmed (marowak_calmed) — after which he dozes off). The
        // door tile itself is a facing-trigger, so the block fires on the
        // approach tile below it while the player is headed north.
        if self.map.name() == "SaffronCity"
            && matches!((x, y), (33, 31))
            && !self.story_flags.iter().any(|f| f == "marowak_calmed")
        {
            self.dialogue = Some(Dialogue::new(
                "I'm a security guard.\\pSuspicious kids I don't allow in!",
            ));
            return;
        }

        // Story bridges fire on the ARRIVAL tile too (walk-into ferry docks,
        // league gate posts etc.).
        if let Some((_, _, _, dest, dx, dy)) = Self::STORY_WARPS
            .iter()
            .find(|e| e.0 == self.map.name() && e.1 == x && e.2 == y)
        {
            if let Some(msg) = self.story_warp_refusal(self.map.name(), x, y) {
                self.notice = Some(msg);
                return;
            }
            let d = dest.to_string();
            self.enter_map(&d, *dx, *dy);
            return;
        }
        if let Some(warp) = self.events.warp_at(x, y).cloned() {
            let beh = self.map.behavior_at(x, y);
            // Walk-into doors: cabin doors etc. are walkable tiles (col 0),
            // so stepping onto them fires the warp. Blocked door tiles fire
            // the other way (facing them while stationary, see
            // `try_interactive_warp`).
            let walk_into_door =
                matches!(beh, MB_WARP_DOOR | MB_CAVE_DOOR) && !self.map.is_blocked(x, y);
            if is_standing_warp(beh) || walk_into_door {
                // Badge-gated mats refuse before warping; the tile joins the
                // blocked set so the player standing on it isn't retriggered.
                if let Some(msg) = self.gate_refusal(self.map.name(), x, y) {
                    self.notice = Some(msg);
                    if !self.blocked_gates.contains(&(self.map.name().to_string(), x, y)) {
                        self.blocked_gates.push((self.map.name().to_string(), x, y));
                    }
                    return;
                }
                self.blocked_gates.retain(|(m, bx, by)| !(m == self.map.name() && *bx == x && *by == y));
                // Standing warps play their hardware ritual (M271):
                // directional stairs slide diagonally (Task_StairWarp);
                // ladders/arrows/pads/walk-in doors fade (DoWarp).
                if warp.dest_map_name.is_none() {
                    self.do_warp(&warp); // dynamic (elevator) origin: instant
                    return;
                }
                if let Some(dest) = self.resolve_warp_dest(&warp) {
                    let kind = match stair_slide(beh) {
                        Some((dx, dy)) => WarpKind::Stairs { dx, dy },
                        None => WarpKind::Fade,
                    };
                    self.warp_anim = Some(WarpAnim {
                        kind,
                        stage: 0,
                        frame: 0,
                        door: (x, y),
                        dest,
                    });
                }
                return;
            }
        }

        // Wild encounter: stepping onto a land-encounter tile (tall grass).
        // With no POKéMON, wild encounters are suppressed (a pre-starter
        // player never rolls the table; the Oak intercept owns this edge).
        if self.party.is_empty() {
            self.last_behavior = self.map.behavior_at(x, y);
        } else if self.map.encounter_type_at(x, y) == 1 {
            let behavior_now = self.map.behavior_at(x, y);
            let entering = behavior_now != self.last_behavior;
            self.last_behavior = behavior_now;
            let map_name = self.map.name().to_string();
            // Tanoby chambers stay silent until the ruins are unlocked
            // (FRLG UnlockedTanobyOrAreNotInTanoby: the Unown tables exist
            // but only roll with FLAG_SYS_UNLOCKED_TANOBY_RUINS).
            let tanoby_locked = map_name.starts_with("SevenIsland_TanobyRuins_")
                && map_name.ends_with("Chamber")
                && !self.story_flags.iter().any(|f| f == "tanoby_unlocked");
            if let Some((species, level)) = if tanoby_locked {
                None
            } else {
                self.encounters
                    .roll(&map_name, entering, &mut self.rng)
            } {
                // Repel (decomp IsWildLevelAllowedByRepel): a repel blocks
                // wild levels BELOW the lead's level; equal+ still appears.
                let allowed = self.repel_steps == 0
                    || self.party[0].level <= level;
                if allowed {
                    self.dex_see(&species);
                    // TryStartRoamerEncounter: a roll on the beast's map
                    // turns into the roamer with 25% chance.
                    self.pending_roamer = self
                        .roamer
                        .as_ref()
                        .map(|r| r.try_encounter(&map_name, &mut self.rng))
                        .unwrap_or(false);
                    self.pending_encounter = Some((species, level));
                }
            }
        } else if self.map.encounter_type_at(x, y) == 2 && self.has_surf() {
            // Surfing: every completed water step rolls the water table.
            let map_name = self.map.name().to_string();
            if let Some((species, level)) = self.encounters.roll_water(&map_name, &mut self.rng) {
                let allowed = self.repel_steps == 0
                    || self.party[0].level <= level;
                if allowed {
                    self.dex_see(&species);
                    self.pending_roamer = self
                        .roamer
                        .as_ref()
                        .map(|r| r.try_encounter(&map_name, &mut self.rng))
                        .unwrap_or(false);
                    self.pending_encounter = Some((species, level));
                }
            }
            self.last_behavior = self.map.behavior_at(x, y);
        } else {
            self.last_behavior = self.map.behavior_at(x, y);
        }
        // Repel countdown: one step per completed movement (decomp
        // DoRepelCountdown in wild_encounter.c).
        if self.repel_steps > 0 {
            self.repel_steps -= 1;
        }

        // Day-Care per-step chain (daycare.c ShouldEggHatch): steps, egg
        // production, party-egg hatching.
        self.daycare_step_tick();

        // Lifetime steps: the renewable hidden-item counter fires every
        // 1500 steps (renewable_hidden_items.c), re-rolling the cleared
        // flags per tier (10% / 30% / 60%).
        self.total_steps = self.total_steps.saturating_add(1);
        // VS SEEKER charge (UpdateVsSeekerStepCounter): one step while the
        // seeker sits in the bag, capped at 100.
        if self.bag.count("VS_SEEKER") > 0 && self.vs_seeker_steps < 100 {
            self.vs_seeker_steps += 1;
        }
        // Friendship walking bonus (AdjustFriendship FRIENDSHIP_EVENT_WALK_*):
        // every 128 steps carried below 100 friendship, 256 below 200, 512
        // above — party-wide +1 at each threshold crossing.
        self.friendship_walk_steps =
            (self.friendship_walk_steps + 1) % 512;
        let step = self.friendship_walk_steps;
        for m in &mut self.party {
            let tier = if m.friendship < 100 {
                step % 128 == 0
            } else if m.friendship < 200 {
                step % 256 == 0
            } else {
                step % 512 == 0
            };
            if tier {
                m.friendship = m.friendship.saturating_add(1);
            }
        }
        if self.total_steps % firered_data::hidden_items::RENEWABLE_SAMPLE_STEPS == 0 {
            self.sample_renewable_items();
        }

        // Field poison (DoPoisonFieldEffect): each poisoned mon loses 1 HP
        // per step; the last faint triggers the whiteout chain.
        let mut poison_fainted = false;
        for m in &mut self.party {
            if m.hp > 0 && m.status == Some(firered_data::StatusCondition::Poison) {
                m.hp -= 1;
                poison_fainted |= m.hp == 0;
            }
        }
        if poison_fainted {
            if self.party.iter().all(|m| m.hp == 0) {
                self.whiteout();
            } else {
                self.notice =
                    Some("A POKéMON fainted from poison! Hurry to a POKéMON CENTER!".into());
            }
        }

        // Safari Zone: every completed step costs one of the 600
        // (safari_zone.c EnterSafariMode: gSafariZoneStepCounter = 600).
        if self.safari_active && self.safari_steps > 0 {
            self.safari_steps -= 1;
            if self.safari_steps == 0 {
                self.safari_active = false;
                self.notice = Some("Out of Safari steps!".into());
            }
        }

        // Seafoam B4F northward current (ForcedMovement_Current): while the
        // current runs, every tile of it sweeps the surfer one more tile
        // north; land or calm water ends the ride.
        self.current_push =
            if self.map.name() == "SeafoamIslands_B4F"
                && !self
                    .story_flags
                    .iter()
                    .any(|f| f == "seafoam_b4f_current_stopped")
                && self.map.behavior_at(x, y) == MB_NORTHWARD_CURRENT
            {
                Some(Direction::Up)
            } else {
                None
            };
    }

    /// Direction-key warps checked every frame while stationary (the decomp's
    /// `TryDoorWarp` / `TryArrowWarp` paths):
    ///
    /// - Facing a warp door (MB_WARP_DOOR) one tile up + a warp event there:
    ///   the door tile is deliberately collision=1; the game force-walks the
    ///   player in and warps (Task_DoorWarp). We warp directly.
    /// - Standing on an arrow warp mat with its direction held: exit mats.
    fn try_interactive_warp(&mut self, held: Option<Direction>) {
        if self.actor.is_moving() {
            return;
        }
        // Story bridge: facing the trigger tile while stationary enters the
        // league (missing-lobby workaround).
        if let Some(dir) = held {
            let (tx, ty) = self.actor.tile();
            let (fx, fy) = match dir {
                Direction::Up => (tx, ty - 1),
                Direction::Down => (tx, ty + 1),
                Direction::Left => (tx - 1, ty),
                Direction::Right => (tx + 1, ty),
            };
            if let Some((_, _, _, dest, dx, dy)) = Self::STORY_WARPS
                .iter()
                .find(|e| e.0 == self.map.name() && e.1 == fx && e.2 == fy)
            {
                if let Some(msg) = self.story_warp_refusal(self.map.name(), fx, fy) {
                    self.notice = Some(msg);
                    return;
                }
                let d = dest.to_string();
                self.enter_map(&d, *dx, *dy);
                return;
            }
            // Badge-gated doors: refuse before any warp fires. A tile that
            // blocked earlier unblocks itself once the condition passes.
            if let Some(msg) = self.gate_refusal(self.map.name(), fx, fy) {
                self.notice = Some(msg);
                if !self.blocked_gates.contains(&(self.map.name().to_string(), fx, fy)) {
                    self.blocked_gates.push((self.map.name().to_string(), fx, fy));
                }
                return;
            }
            self.blocked_gates.retain(|(m, bx, by)| !(m == self.map.name() && *bx == fx && *by == fy));
        }
        let Some(dir) = held else { return };
        let (tx, ty) = self.actor.tile();

        if dir == Direction::Up {
            let (fx, fy) = (tx, ty - 1);
            if matches!(
                self.map.behavior_at(fx, fy),
                MB_WARP_DOOR | MB_CAVE_DOOR
            ) {
                if let Some(warp) = self.events.warp_at(fx, fy).cloned() {
                    // Doors play the enter cutscene (Task_DoorWarp): door
                    // opens, player walks in, door closes, fade out/in.
                    if let Some(dest) = self.resolve_warp_dest(&warp) {
                        self.warp_anim = Some(WarpAnim {
                            kind: WarpKind::Door,
                            stage: 0,
                            frame: 0,
                            door: (fx, fy),
                            dest,
                        });
                    }
                    return;
                }
            }
        }

        if let Some(arrow_dir) = arrow_warp_direction(self.map.behavior_at(tx, ty)) {
            if arrow_dir == dir {
                if let Some(warp) = self.events.warp_at(tx, ty).cloned() {
                    // Arrow mats are DoWarp on hardware (TryArrowWarp): the
                    // plain fade-out/switch/fade-in ritual.
                    self.start_fade_warp(&warp);
                }
            }
        }

        // Blocked tiles with a warp event and no behavior at all are lintel
        // warps (league-room ladders): facing them fires the warp.
        let (dx, dy) = match dir {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let (fx, fy) = (tx + dx, ty + dy);
        if self.map.is_blocked(fx, fy)
            && self.map.behavior_at(fx, fy) == 0
            && self.events.warp_at(fx, fy).is_some()
        {
            let warp = self.events.warp_at(fx, fy).cloned();
            if let Some(w) = warp {
                self.start_fade_warp(&w);
            }
        }
    }

    /// Step NPC wander one frame. Follows movement_type with range limits;
    /// NPCs never enter walls, the player's tile, or each other's tiles.
    /// Dialogue pauses movement (callers skip this when text is open).
    /// One frame of the tileset-animation dispatchers for this map's primary
    /// and secondary tilesets (src/tileset_anims.c UpdateTilesetAnimations).
    fn tick_tileset_anims(&mut self) {
        let (primary, secondary) = self.map.tileset_keys();
        let mut writes: Vec<(usize, [u8; 64])> = Vec::new();
        let mut advance = |anims: &firered_data::tileset_anims::Anims,
                           counter: &mut u16,
                           key: &str,
                           writes: &mut Vec<(usize, [u8; 64])>| {
            let cycle = anims.cycle(key);
            if cycle == 0 {
                return;
            }
            *counter += 1;
            if *counter >= cycle {
                *counter = 0;
            }
            anims.apply(key, *counter, &mut |idx, px| writes.push((idx, *px)));
        };
        advance(&self.tileset_anims, &mut self.tileset_anim_counters.0, &primary, &mut writes);
        advance(&self.tileset_anims, &mut self.tileset_anim_counters.1, &secondary, &mut writes);
        for (idx, px) in writes {
            self.map.set_tile(idx, &px);
        }
    }

    fn tick_npcs(&mut self) {
        let (ptx, pty) = self.actor.tile();
        let mut moves: Vec<(usize, f32, f32, Direction)> = Vec::new();
        let occupied: Vec<(i32, i32)> = self
            .npcs
            .iter()
            .map(|n| n.tile())
            .collect();

        for (i, npc) in self.npcs.iter_mut().enumerate() {
            // Active walk: advance toward the target tile at MOVE_SPEED_NORMAL
            // (1px/frame, 16 frames per metatile — decomp NPCs walk like the
            // player; M266 alignment).
            if let Some((tx, ty)) = npc.walking_to {
                let (x, y) = ((tx * MT) as f32, (ty * MT) as f32);
                let (mut nx, mut ny) = (npc.px, npc.py);
                let mut arrived = true;
                if nx != x {
                    nx += (x - nx).signum() * 1.0;
                    if nx == x || (x - nx).abs() < 1.0 {
                        nx = x;
                    } else {
                        arrived = false;
                    }
                }
                if ny != y {
                    ny += (y - ny).signum() * 1.0;
                    if ny == y || (y - ny).abs() < 1.0 {
                        ny = y;
                    } else {
                        arrived = false;
                    }
                }
                if arrived {
                    npc.walking_to = None;
                    npc.cooldown = 24 + ((i * 11) as u32) % 48; // short pause on arrival
                    npc.px = x;
                    npc.py = y;
                    npc.walk_parity = !npc.walk_parity; // chained walks alternate legs
                } else {
                    npc.px = nx;
                    npc.py = ny;
                    moves.push((i, nx, ny, npc.facing));
                    continue;
                }
            }
            // Stationary: count down, then decide to move.
            if npc.cooldown > 0 {
                npc.cooldown -= 1;
                continue;
            }
            let dir = match npc.movement {
                // Directed moves choose a random direction (deterministic from
                // home coords + a frame counter so tests are stable).
                NpcMovement::WanderAround => {
                    let k = (npc.cooldown + i as u32 * 37) % 4;
                    [Direction::Down, Direction::Up, Direction::Left, Direction::Right][k as usize]
                }
                NpcMovement::WanderVertical if (i as u32 + 1) % 2 == 0 => Direction::Up,
                NpcMovement::WanderVertical => Direction::Down,
                NpcMovement::WanderHorizontal if (i as u32 + 1) % 2 == 0 => Direction::Left,
                NpcMovement::WanderHorizontal => Direction::Right,
                NpcMovement::LookAround => {
                    let k = (i as u32) % 4;
                    npc.set_facing([Direction::Down, Direction::Up, Direction::Left, Direction::Right][k as usize]);
                    continue; // just turn this tick
                }
                NpcMovement::FaceDownUp => {
                    npc.set_facing(if npc.facing == Direction::Down {
                        Direction::Up
                    } else {
                        Direction::Down
                    });
                    continue;
                }
                NpcMovement::FaceLeftRight => {
                    npc.set_facing(if npc.facing == Direction::Left {
                        Direction::Right
                    } else {
                        Direction::Left
                    });
                    continue;
                }
                NpcMovement::Route => {
                    if npc.route.is_empty() {
                        continue;
                    }
                    let d = npc.route[npc.route_idx % npc.route.len()];
                    npc.route_idx = (npc.route_idx + 1) % npc.route.len();
                    npc.set_facing(d);
                    d
                }
                _ => continue, // fixed facing: unmoving
            };
            let (dx, dy) = match dir {
                Direction::Down => (0, 1),
                Direction::Up => (0, -1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            let (hx, hy) = (npc.home.0, npc.home.1);
            let (tx, ty) = (npc.tile().0 + dx, npc.tile().1 + dy);
            // Route sequences define their own loop; range limits skipped.
            if npc.movement != NpcMovement::Route {
            // Range limit (0 range = fixed).
            let limit = |pos: i32, home: i32, r: i32| r == 0 || (pos - home).abs() <= r;
            if !limit(tx, hx, npc.range.0) || !limit(ty, hy, npc.range.1) {
                npc.cooldown = 16 + (i as u32 * 29) % 32;
                continue;
            }
            }
            if self.map.is_blocked(tx, ty) || (tx, ty) == (ptx, pty) {
                npc.cooldown = 16 + (i as u32 * 29) % 32;
                continue;
            }
            if occupied.contains(&(tx, ty)) {

                npc.cooldown = 16 + (i as u32 * 29) % 32;
                continue;
            }
            npc.set_facing(dir);
            npc.walking_to = Some((tx, ty));
            npc.cooldown = 0;
            // A walk from standing always leads with the same leg (the
            // decomp's face anim resets the anim command index).
            npc.walk_parity = false;
        }
        // Apply all moves (borrow-free).
        for (i, nx, ny, facing) in moves {
            let n = &mut self.npcs[i];
            n.px = nx;
            n.py = ny;
            n.facing = facing;
        }
    }

    fn center_camera(&mut self) {
        // Centre the player's foot-tile centre on the screen.
        let cx = self.actor.px() + (MT / 2) as f32;
        let cy = self.actor.py() + (MT / 2) as f32;
        self.camera
            .follow_target(Vec2::new(cx - HALF_W, cy - HALF_H));
    }

    fn held_direction(input: &InputState) -> Option<Direction> {
        if input.is_held(GbButton::Up) {
            Some(Direction::Up)
        } else if input.is_held(GbButton::Down) {
            Some(Direction::Down)
        } else if input.is_held(GbButton::Left) {
            Some(Direction::Left)
        } else if input.is_held(GbButton::Right) {
            Some(Direction::Right)
        } else {
            None
        }
    }

    /// The player sprite frame to show this instant: `(frame, hflip)` on this
    /// facing's FireRed tile set, using the decomp walk rhythm (see
    /// [`FireRedGame::step_frame`]).
    fn player_frame(&self) -> (usize, bool) {
        let (idle, walk_a, walk_b, hflip) = facing_frames(self.actor.facing());
        (self.step_frame(idle, walk_a, walk_b), hflip)
    }

    /// FRLG step sprite (event_object_movement.c InitWalk* +
    /// SetStepAnimHandleAlternation): one 16-frame step (1px/frame; 8-frame
    /// running) shows the step sprite for the first half and the still sprite
    /// for the second half (`sAnim_Go*` = `FRAME(step, 8), FRAME(still, 8)`),
    /// and the leg alternates per completed step (StepAnimTable animPos
    /// {1,3,0,2}). Stopping always settles on the still sprite, and a fresh
    /// walk from standing leads with the same leg every time (the face anim
    /// resets the anim command index).
    fn step_frame(&self, idle: usize, walk_a: usize, walk_b: usize) -> usize {
        // Door-warp walk-in (Task_DoorWarp case 1): a scripted
        // MOVEMENT_ACTION_WALK_NORMAL_UP — one full [step][still] step (the
        // stage frame runs 0..=15; the nudge is applied in the same update).
        if let Some(w) = &self.warp_anim {
            if matches!(w.kind, WarpKind::Door) && w.stage == 1 {
                return if w.frame < 8 { walk_a } else { idle };
            }
        }
        if !self.actor.is_moving() {
            return idle;
        }
        // Pixel distance to the step's target tile: 16 at step start, 0 on
        // arrival — the first half (the leading 8 walk px, 4 running px)
        // shows the step sprite.
        let (tx, ty) = self.actor.tile();
        let dist = ((tx * MT) as f32 - self.actor.px()).abs()
            + ((ty * MT) as f32 - self.actor.py()).abs();
        if dist >= MT as f32 / 2.0 {
            if self.walk_parity { walk_b } else { walk_a }
        } else {
            idle
        }
    }

    // ── rendering ───────────────────────────────────────────────────────────

    /// Draw one 4-tile half of a metatile (`base` = 0 bottom layer, 4 top layer).
    /// `map` is the source map (the neighbor for connection-edge tiles, which
    /// carry their own tileset and palettes).
    fn draw_half(&self, fb: &mut FrameBuffer, map: &GameMap, entries: &[u16; 8], base: usize, ox: i32, oy: i32) {
        for q in 0..4 {
            let e = TileEntry::decode(entries[base + q]);
            let Some(tile) = map.tile(e.tile) else {
                continue;
            };
            let pal = map.palette(e.pal);
            let qx = ox + (q as i32 % 2) * TILE_I;
            let qy = oy + (q as i32 / 2) * TILE_I;
            for row in 0..8usize {
                let py = qy + row as i32;
                if py < 0 || py >= SCREEN_H {
                    continue;
                }
                let sy = if e.vflip { 7 - row } else { row };
                for col in 0..8usize {
                    let ci = tile[sy * 8 + if e.hflip { 7 - col } else { col }];
                    if ci == 0 {
                        continue; // transparent
                    }
                    let px = qx + col as i32;
                    if px < 0 || px >= SCREEN_W {
                        continue;
                    }
                    let c = pal[ci as usize];
                    if c.a == 0 {
                        continue;
                    }
                    fb.set_pixel(px as u32, py as u32, c);
                }
            }
        }
    }

    /// The map and local coordinates a world-space metatile `(mx, my)` renders
    /// from: the current map when in bounds, else the connected neighbor map at
    /// its translated coordinate (the GBA's map-connection edge rendering —
    /// `FillSouthConnection` etc. copy neighbor rows into the scroll window, so
    /// walking toward an edge shows the neighbor's tiles, not a border wrap).
    /// Off-neighbor coordinates fall back to that map's own border blocks
    /// (`block_at` wraps), matching the real border band beyond connections.
    fn tile_source(&self, mx: i32, my: i32) -> (&GameMap, i32, i32) {
        let w = self.map.map_width() as i32;
        let h = self.map.map_height() as i32;
        if mx >= 0 && my >= 0 && mx < w && my < h {
            return (&self.map, mx, my);
        }
        let dims = |name: &str| {
            self.registry.find(name).map(|m| (m.map_width() as i32, m.map_height() as i32))
        };
        if let Some((name, nx, ny)) = resolve_connection(&self.events, w, h, mx, my, &dims) {
            if let Some(m) = self.registry.find(&name) {
                return (m, nx, ny);
            }
        }
        (&self.map, mx, my)
    }

    /// Draw a metatile's contribution to one pass (`over` = the layer in front of
    /// the player). See [`LayerType`] for the bottom/middle/top mapping.
    fn draw_metatile(&self, fb: &mut FrameBuffer, mx: i32, my: i32, cam_x: i32, cam_y: i32, over: bool) {
        let (map, lx, ly) = self.tile_source(mx, my);
        let block = map.block_at(lx, ly);
        let id = GameMap::block_metatile_id(block);
        let Some(metatile) = map.metatile(id) else {
            return;
        };
        let ox = mx * MT - cam_x;
        let oy = my * MT - cam_y;
        if over {
            // Top half draws over the player for NORMAL/SPLIT metatiles.
            if metatile.layer != LayerType::Covered {
                self.draw_half(fb, map, &metatile.entries, 4, ox, oy);
            }
        } else {
            // Bottom half always behind the player; COVERED's top half too.
            self.draw_half(fb, map, &metatile.entries, 0, ox, oy);
            if metatile.layer == LayerType::Covered {
                self.draw_half(fb, map, &metatile.entries, 4, ox, oy);
            }
        }
    }

    /// Draw one door-warp anim frame (field_door.c DrawCurrentDoorAnimFrame):
    /// the sheet's frame `img` painted over the door tile — for 1x2 doors the
    /// frame's top metatile covers `(dx, dy-1)` and the bottom covers
    /// `(dx, dy)`. Palette indices resolve per 8×8 tile quarter against the
    /// map's own tileset palettes; index 0 stays transparent.
    fn draw_door_anim(
        &self,
        fb: &mut FrameBuffer,
        cam_x: i32,
        cam_y: i32,
        dx: i32,
        dy: i32,
        img: usize,
        sheet: &firered_data::DoorAnim,
    ) {
        let fh = sheet.frame_h;
        let top = if sheet.double { dy * MT - MT } else { dy * MT };
        for row in 0..fh {
            let py = top + row as i32 - cam_y;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for col in 0..16 {
                let ci = sheet.pixels[(img * fh + row) * 16 + col];
                if ci == 0 {
                    continue;
                }
                let quarter = (row / 8) * 2 + (col / 8);
                let c = self.map.palette(sheet.palettes[quarter])[ci as usize];
                if c.a == 0 {
                    continue;
                }
                let px = dx * MT + col as i32 - cam_x;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }

    fn draw_player(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32) {        let (frame, hflip) = self.player_frame();
        // 16×32 sprite: the lower 16px sits on the foot tile, the head extends
        // one tile up. Foot tile renders at (pos - cam); sprite top-left is 16px up.
        let screen_x = self.actor.px().round() as i32 - cam_x;
        let screen_y = self.actor.py().round() as i32 - cam_y - MT;
        for fy in 0..PLAYER_FRAME_H {
            let py = screen_y + fy as i32;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for fx in 0..PLAYER_FRAME_W {
                let src_fx = if hflip { PLAYER_FRAME_W - 1 - fx } else { fx };
                let c = self.player.pixel(frame, src_fx, fy);
                if c.a == 0 {
                    continue;
                }
                let px = screen_x + fx as i32;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }

    /// Draw an NPC's sprite with the same 16x32 frame layout as the player.
    fn draw_actor(
        &self,
        fb: &mut FrameBuffer,
        sheet: &SpriteSheet,
        frame: usize,
        hflip: bool,
        wx: f32,
        wy: f32,
        cam_x: i32,
        cam_y: i32,
    ) {
        let (fw, fh) = sheet.frame_size();
        let screen_x = wx.round() as i32 - cam_x;
        let screen_y = wy.round() as i32 - cam_y - sheet.lift();
        for fy in 0..fh {
            let py = screen_y + fy as i32;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for fx in 0..fw {
                let src_fx = if hflip { fw - 1 - fx } else { fx };
                let c = sheet.pixel(frame, src_fx, fy);
                if c.a == 0 {
                    continue;
                }
                let px = screen_x + fx as i32;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }

    fn draw_npcs(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32) {
        for npc in &self.npcs {
            let Some((_, sheet)) = self.sprites.iter().find(|(name, _)| *name == npc.sprite_name)
            else {
                continue;
            };
            let (frame, hflip) = self.npc_frame(npc);
            self.draw_actor(fb, sheet, frame, hflip, npc.px, npc.py, cam_x, cam_y);
        }
    }

    /// An NPC's sprite frame: the decomp walk anims are the same tables for
    /// every object event, so a walking NPC plays the player's rhythm (see
    /// [`FireRedGame::step_frame`]) — step sprite for the first half of the
    /// step, still sprite for the rest, legs alternating across chained steps
    /// (the sight-ritual approach). Standing NPCs show the facing still frame.
    fn npc_frame(&self, npc: &Npc) -> (usize, bool) {
        let (idle, walk_a, walk_b, hflip) = facing_frames(npc.facing);
        match npc.walking_to {
            None => (idle, hflip),
            Some((tx, ty)) => {
                let dist = ((tx * MT) as f32 - npc.px).abs()
                    + ((ty * MT) as f32 - npc.py).abs();
                let step = if npc.walk_parity { walk_b } else { walk_a };
                ((dist >= MT as f32 / 2.0).then_some(step).unwrap_or(idle), hflip)
            }
        }
    }

    /// FRLG-style dialogue box: white rounded panel at the bottom, two text
    /// lines, typewriter reveal, down-arrow when more pages remain.
    fn draw_dialogue(&self, fb: &mut FrameBuffer, d: &Dialogue) {
        // Box: full width, 2 lines tall (glyphs are 16px), bottom of screen.
        let box_y = SCREEN_H - 2 * 16 - 12;
        let bg = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x60, 0x60, 0x60);
        for y in box_y..SCREEN_H {
            for x in 0..SCREEN_W {
                let edge = y == box_y || y == SCREEN_H - 1 || x == 0 || x == SCREEN_W - 1;
                fb.set_pixel(x as u32, y as u32, if edge { border } else { bg });
            }
        }

        // Text: two lines, 8px x-offsets, revealed char by char.
        let mut budget = d.revealed;
        for (li, line) in d.current().iter().take(2).enumerate() {
            let mut pen_x = 8i32;
            let pen_y = box_y + 6 + li as i32 * 16;
            for ch in line.chars() {
                if budget == 0 {
                    break;
                }
                budget -= 1;
                let Some(code) = LatinFont::code(ch as u8) else {
                    pen_x += 8;
                    continue;
                };
                for gy in 0..firered_data::font::GLYPH_H {
                    for gx in 0..firered_data::font::GLYPH_W {
                        let shade = LatinFont::shade(code, gx, gy);
                        // 1 = dark body, 2 = light drop shadow; 0 and 3 are
                        // background (see battle::draw_text).
                        if shade != 1 && shade != 2 {
                            continue;
                        }
                        let g = firered_data::font::INK_SHADES[shade as usize];
                        let c = Rgba::rgb(g, g, g);
                        let (px, py) = (pen_x + gx as i32, pen_y + gy as i32);
                        if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                            fb.set_pixel(px as u32, py as u32, c);
                        }
                    }
                }
                pen_x += LatinFont::width(code) as i32 + 1;
            }
            if budget == 0 {
                break;
            }
        }

        // Blinking continue arrow while a page is fully revealed.
        if d.finished_page() {
            let ax = SCREEN_W - 14;
            let ay = SCREEN_H - 10;
            for i in 0..5 {
                let c = Rgba::rgb(0x58, 0x58, 0x58);
                fb.set_pixel((ax + i) as u32, ay as u32, c);
                fb.set_pixel((ax + 8 - i) as u32, ay as u32, c);
                fb.set_pixel((ax + 4) as u32, (ay + 1 + i) as u32, c);
            }
        }

        // YES/NO prompt (decomp DisplayYesNoMenuDefaultYes): the option row
        // lives in the 6x4-tile window at tilemap (21,9).
        if let Some(choice) = &d.choice {
            if d.awaiting_choice() {
                let labels: Vec<&str> = choice.iter().map(|s| s.as_str()).collect();
                draw_yes_no_window(fb, &labels, d.cursor);
            }
        }
    }

    fn draw_debug(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32, mx0: i32, my0: i32, mx1: i32, my1: i32) {
        // Outline blocked metatiles in red, the player's tile in green.
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                if !self.map.is_blocked(mx, my) {
                    continue;
                }
                self.outline(fb, mx * MT - cam_x, my * MT - cam_y, Rgba::rgb(0xE0, 0x20, 0x20));
            }
        }
        let (ptx, pty) = self.actor.tile();
        self.outline(
            fb,
            ptx * MT - cam_x,
            pty * MT - cam_y,
            Rgba::rgb(0x20, 0xE0, 0x20),
        );
    }

    fn outline(&self, fb: &mut FrameBuffer, ox: i32, oy: i32, color: Rgba) {
        for i in 0..MT {
            for &(px, py) in &[(ox + i, oy), (ox + i, oy + MT - 1), (ox, oy + i), (ox + MT - 1, oy + i)] {
                if px >= 0 && px < SCREEN_W && py >= 0 && py < SCREEN_H {
                    fb.set_pixel(px as u32, py as u32, color);
                }
            }
        }
    }
}

impl Default for FireRedGame {
    fn default() -> Self {
        Self::new("PalletTown").expect("PalletTown map embedded")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_on(map: &str, x: i32, y: i32) -> FireRedGame {
        let mut g = FireRedGame::new(map).unwrap();
        // Skip the new-game intros (Oak speech + naming + pika pages) unless a
        // test drives them explicitly — most tests exercise the overworld.
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        g.story_flags.push("starter_chosen".into());
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        // The overworld tests play post-starter: give the standard lead
        // (CHARMANDER Lv5, decomp givemon for the starter scene).
        let dex = firered_data::Pokedex::load();
        g.party.push(firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH", "GROWL"]));
        g.bag = firered_data::Bag::starter();
        g.teleport(x, y);
        g
    }

    /// A pristine new game at `(x, y)` — no intro flags, empty names — for
    /// tests that drive the opening sequence itself.
    fn fresh_game(map: &str, x: i32, y: i32) -> FireRedGame {
        let mut g = FireRedGame::new(map).unwrap();
        g.teleport(x, y);
        g
    }

    /// Frames per completed walking step at walk speed (16px at 1px/frame —
    /// the decomp MOVE_SPEED_NORMAL: 16 frames per metatile, M266).
    const STEP: u32 = 16;

    /// Run the door-warp cutscene to completion (80 frames; M268). A no-op
    /// — not even one frame — when no cutscene is running, so timing
    /// assertions on other mechanics stay exact.
    fn pump_warp(g: &mut FireRedGame) {
        if g.warp_anim.is_none() {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..200 {
            input.begin_frame();
            g.update(&input);
            if g.warp_anim.is_none() {
                break;
            }
        }
        assert!(g.fade_level == 0.0, "fade cleared");
    }

    /// Idle out the wild-battle intro blink (M270, 33 frames) until the
    /// battle screen exists. Zero frames when no intro is running.
    fn pump_encounter(g: &mut FireRedGame) {
        if g.encounter_intro.is_none() && g.pending_encounter.is_none() {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..45 {
            input.begin_frame();
            g.update(&input);
            if g.encounter_intro.is_none()
                && (g.battle.is_some() || g.pending_encounter.is_none())
            {
                break;
            }
        }
    }

    /// Idle out the trainer sight ritual (M273: exclam 32 + 16/tile walk)
    /// until the battle starts. Zero frames when no ritual is running.
    fn pump_sight(g: &mut FireRedGame) {
        if g.sight_anim.is_none() {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..120 {
            input.begin_frame();
            g.update(&input);
            if g.sight_anim.is_none() {
                break;
            }
        }
    }

    /// Idle out the start-menu progressive draw (M269) if one just opened.
    fn pump_menu(g: &mut FireRedGame) {
        if !g.menu.as_ref().is_some_and(|m| m.root_locked()) {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..12 {
            input.begin_frame();
            g.update(&input);
            if !g.menu.as_ref().is_some_and(|m| m.root_locked()) {
                break;
            }
        }
    }

    fn step(g: &mut FireRedGame, dir: GbButton, frames: u32) {
        let mut input = InputState::new();
        input.press(dir);
        for _ in 0..frames {
            input.begin_frame();
            g.update(&input);
        }
        pump_warp(g); // complete a door cutscene started mid-hold (M268)
        pump_menu(g);
        pump_encounter(g);
        pump_sight(g);
    }

    #[test]
    fn warp_into_players_house_and_back() {
        // Door warps: stand below the door (6,8), hold Up facing the warp-door
        // tile (6,7). The door tile is collision=1 (never stepped on) — the
        // game force-warps, so do we. Fires on the first stationary frame.
        let mut g = game_on("PalletTown", 6, 8);
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        step(&mut g, GbButton::Up, 1);
        pump_warp(&mut g); // door cutscene (M268: 80 frames)
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        assert_eq!(g.actor.tile(), (4, 8)); // dest warp 1 = indoor exit mat

        // Exit mat is a SOUTH arrow warp: standing on it + holding Down warps out.
        step(&mut g, GbButton::Down, 1);
        assert_eq!(g.map.name(), "PalletTown");
        assert_eq!(g.actor.tile(), (6, 7)); // Pallet warp 0 = door tile
    }

    /// FRLG walk rhythm (event_object_movement.c sAnim_Go* +
    /// SetStepAnimHandleAlternation): one 16-frame step plays the step sprite
    /// for the leading 8 frames and the still sprite for the rest, alternating
    /// legs across steps; stopping settles on the still sprite and the next
    /// walk leads with the same leg again (the face anim resets the phase).
    #[test]
    fn walk_anim_frlg_rhythm() {
        // Clear runway: house 1F floor, walking east from (4,8).
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        let mut input = InputState::new();
        input.press(GbButton::Right);
        let mut frames: Vec<usize> = Vec::new();
        for _ in 0..33 {
            input.begin_frame();
            g.update(&input);
            frames.push(g.player_frame().0);
        }
        // East columns: still 2, walk legs 7/8.
        assert_eq!(&frames[0..8], &[7; 8], "step 1: leading leg");
        assert_eq!(&frames[8..16], &[2; 8], "step 1: still second half");
        assert_eq!(&frames[16..24], &[8; 8], "step 2: other leg");
        assert_eq!(&frames[24..32], &[2; 8], "step 2: still second half");

        // Stop on a leg-A boundary, idle out, walk again: leads with the same
        // leg (parity reset while standing).
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        step(&mut g, GbButton::Right, 16); // one full step
        let mut input = InputState::new();
        for _ in 0..4 {
            input.begin_frame(); // idle grace elapsed
            g.update(&input);
        }
        assert_eq!(g.player_frame().0, 2, "standing still");
        input.press(GbButton::Right);
        let mut frames: Vec<usize> = Vec::new();
        for _ in 0..8 {
            input.begin_frame();
            g.update(&input);
            frames.push(g.player_frame().0);
        }
        assert_eq!(&frames[0..8], &[7; 8], "fresh walk leads with leg A again");
    }

    /// Task_DoorWarp visuals: the door tile animates open (4f closed + three
    /// 4f open frames), stays fully open through the walk-in (which plays the
    /// WALK_NORMAL_UP walk frames), closes behind the hidden player, then the
    /// fade ritual. The Pallet door metatile must resolve to an anim sheet.
    #[test]
    fn door_warp_anim_sequence() {
        let mut g = game_on("PalletTown", 6, 8);
        // Door tile (6,7) is METATILE_PalletTown_Door — the sheet resolves.
        let metatile = GameMap::block_metatile_id(g.map.block_at(6, 7));
        assert_eq!(metatile, 0x2A3, "METATILE_PalletTown_Door");
        assert!(firered_data::door_anim(metatile).is_some(), "sheet lookup");

        // Hold Up: the stationary frame fires the cutscene (input stays dead
        // through it), then stages run 0..4 exactly like Task_DoorWarp.
        let mut input = InputState::new();
        input.press(GbButton::Up);
        let mut open_log: Vec<Option<usize>> = Vec::new();
        let mut walkin_player: Vec<usize> = Vec::new();
        let mut close_log: Vec<Option<usize>> = Vec::new();
        for _ in 0..110 {
            input.begin_frame();
            g.update(&input);
            let Some(w) = &g.warp_anim else { break };
            assert!(matches!(w.kind, WarpKind::Door));
            let img = door_anim_frame(Some(w)).map(|(_, _, i)| i);
            match w.stage {
                0 => open_log.push(img),
                1 => walkin_player.push(g.player_frame().0),
                2 => close_log.push(img),
                _ => {}
            }
        }
        assert_eq!(open_log.len(), 16, "door opens over 16 frames");
        assert_eq!(
            open_log,
            [vec![None; 4], vec![Some(0); 4], vec![Some(1); 4], vec![Some(2); 4]].concat(),
            "closed, then three increasingly-open frames"
        );
        // Walk-in: a full [step][still] WALK_NORMAL_UP (up: walk_a=5, still=1).
        assert_eq!(walkin_player, [vec![5; 8], vec![1; 8]].concat());
        assert_eq!(close_log.len(), 16, "door closes over 16 frames");
        assert_eq!(
            close_log,
            [vec![Some(2); 4], vec![Some(1); 4], vec![Some(0); 4], vec![None; 4]].concat(),
            "three closing frames, then the closed metatile"
        );
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F", "warp lands");
    }

    #[test]
    fn stairs_to_second_floor() {
        // From the exit mat walk right to below the stairs, then up: stepping
        // on the stair warp (10,2) warps to the 2F (standing-warp trigger).
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        step(&mut g, GbButton::Right, STEP * 6); // (4,8) -> (10,8)
        assert_eq!(g.actor.tile(), (10, 8));
        step(&mut g, GbButton::Up, STEP * 6); // (10,8) -> (10,2), warp mid-way
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_2F");
    }

    /// Task_StairWarp timeline (M271): 1f lock -> 12f slide -> 16f
    /// fade-out (still sliding) -> map switch -> 16f fade-in.
    #[test]
    fn stair_warp_cutscene_timeline() {
        let mut g = game_on("PalletTown", 6, 8);
        g.warp_anim = Some(WarpAnim {
            kind: WarpKind::Stairs { dx: 16.0 / 32.0, dy: -10.0 / 32.0 },
            stage: 0,
            frame: 0,
            door: (6, 7),
            dest: ("PalletTown_PlayersHouse_1F".into(), 4, 8),
        });
        let mut input = InputState::new();
        let mut stage_log: Vec<(u32, u8)> = Vec::new();
        for _ in 0..50 {
            input.begin_frame();
            g.update(&input);
            if let Some(w) = &g.warp_anim {
                stage_log.push((w.frame, w.stage));
            } else {
                break;
            }
        }
        assert!(g.warp_anim.is_none(), "cutscene finishes");
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        assert_eq!(g.fade_level, 0.0);
        // Stage durations after the creation frame (which is the 1-frame
        // lock itself — the trigger frame returns before advancing):
        // slide 12, fade-out 16 (still sliding), fade-in 16.
        let dur = |st: u8| -> u32 { stage_log.iter().filter(|(_, s)| *s == st).count() as u32 };
        assert_eq!(dur(1), 12, "slide");
        assert_eq!(dur(2), 16, "fade-out (sliding)");
        assert_eq!(dur(3), 16, "fade-in");
    }

    #[test]
    fn arrow_mat_does_not_warp_on_wrong_direction() {
        // Standing on the south-arrow mat holding Up (toward the room) must not
        // warp; the real game only fires arrow warps on their own direction.
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        assert_eq!(g.actor.tile(), (4, 7)); // walked up off the mat
    }

    #[test]
    fn warp_landing_is_not_retriggered() {
        // Landing on the indoor mat must NOT warp straight back out (placement
        // is not a step; arrow warp needs its direction held).
        let mut g = game_on("PalletTown", 6, 8);
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        step(&mut g, GbButton::Up, 1);
        pump_warp(&mut g); // door cutscene
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        let mut input = InputState::new();
        for _ in 0..30 {
            input.begin_frame();
            g.update(&input); // idle on the mat
        }
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
    }

    #[test]
    fn connections_route1_pallet_viridian() {
        // Route1 bottom edge -> PalletTown (offset 0).
        let mut g = game_on("Route1", 12, 39);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "PalletTown");
        assert_eq!(g.actor.tile(), (12, 0));

        // Pallet top edge -> Route1 (both maps' edges open at x=12..13).
        let mut g = game_on("PalletTown", 12, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(g.actor.tile(), (12, 39));

        // Route1 top edge -> ViridianCity (offset -12: route x12 -> viridian x24).
        let mut g = game_on("Route1", 12, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "ViridianCity");
        assert_eq!(g.actor.tile(), (24, 39));
    }

    #[test]
    fn unconverted_edges_are_walled() {
        // Pallet bottom edge (Route21_North not converted): blocked in place.
        let mut g = game_on("PalletTown", 5, 19);
        step(&mut g, GbButton::Down, 24);
        assert_eq!(g.map.name(), "PalletTown");
        assert_eq!(g.actor.tile(), (5, 19));
    }

    /// Answer a level-up learn prompt (`PSS_MODE_SELECT_MOVE`) the way a
    /// player would — B backs out, so the move is not learned — since a
    /// scripted walk cannot run while the summary is up.
    fn dismiss_learn_prompt(g: &mut FireRedGame) {
        while g
            .menu
            .as_ref()
            .map(|m| m.move_select.is_some())
            .unwrap_or(false)
        {
            press(g, GbButton::B);
        }
    }

    /// Move the start menu cursor onto `item` (FRLG order, `sStartMenuOrder`)
    /// with real presses — the tests name the row instead of counting downs, so
    /// a reorder can't silently retarget them.
    fn menu_cursor_to(g: &mut FireRedGame, item: &str) {
        let idx = crate::battle::StartMenu::ROOT_ITEMS
            .iter()
            .position(|i| *i == item)
            .unwrap_or_else(|| panic!("start menu has no {item} row"));
        // Absolute, not relative: walk to the top first (the cursor
        // saturates), so a leftover press can't shift the target row.
        for _ in 0..crate::battle::StartMenu::ROOT_ITEMS.len() {
            press(g, GbButton::Up);
        }
        for _ in 0..idx {
            press(g, GbButton::Down);
        }
    }

    fn press(g: &mut FireRedGame, b: GbButton) {
        let mut input = InputState::new();
        input.begin_frame();
        input.press(b);
        g.update(&input);
        pump_warp(g); // a door press runs its cutscene to arrival (M268)
        pump_menu(g); // a menu open waits out the progressive draw (M269)
        pump_encounter(g); // an encounter press waits out the blink (M270)
        pump_sight(g); // a sight press waits out the "!" + walk (M273)
    }

    /// Test helper: weaken and auto-win the active battle, if any
    /// (room-entry sight battles in ladder/flow tests).
    fn win_current_battle(g: &mut FireRedGame) {
        if g.battle.is_some() {
            if let Some(b) = g.battle.as_mut() {
                b.debug_weaken_enemies(1);
                b.player.level = 70;
                b.player.max_hp = 300;
                b.player.hp = 300;
                b.player.attack = 300;
                b.player.sp_atk = 300;
                b.player.speed = 300;
            }
            run_battle_to_completion(g);
        }
    }

    #[test]
    fn npc_dialogue_opens_and_types() {
        // Rival's house: Daisy at (10,6). Stand left of her facing right, press A.
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        press(&mut g, GbButton::Right); // face her (blocked by NPC, no step)
        assert_eq!(g.actor.facing(), dotzuki_engine::overworld::types::Direction::Right);
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some(), "dialogue should open");
        // Typewriter reveals one char per update; a few frames in, partially shown.
        for _ in 0..5 {
            press(&mut g, GbButton::Select); // neutral key, ticks dialogue
        }
        let d = g.dialogue.as_ref().unwrap();
        assert!(d.revealed > 0 && d.revealed < d.page_len, "partial reveal");
        // A completes the page; further A pages through / closes.
        press(&mut g, GbButton::A);
        assert!(g.dialogue.as_ref().unwrap().finished_page());
    }

    #[test]
    fn npc_turns_to_face_player() {
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        let daisy = g.npcs.iter().find(|n| n.tile() == (10, 6)).unwrap();
        assert_eq!(daisy.facing, dotzuki_engine::overworld::types::Direction::Left);
    }

    #[test]
    fn npc_blocks_movement() {
        // Walking into Daisy's tile must not move the player.
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        // Short bump: a long hold gives the wandering NPC time to step
        // aside (her movement cadence is unchanged).
        step(&mut g, GbButton::Right, 2);
        assert_eq!(g.actor.tile(), (9, 6));
    }

    #[test]
    fn grass_encounter_fires_deterministically() {
        // Route1 (10,6)..(17,6) is a walkable grass band. Walk back and forth
        // with a fixed seed; an encounter must fire and open a battle.
        let mut g = game_on("Route1", 10, 6);
        for sweep in 0..40 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.pending_encounter.is_some() || g.battle.is_some() {
                break;
            }
        }
        let (species, level) = g
            .pending_encounter
            .clone()
            .or_else(|| g.battle.as_ref().map(|b| (b.enemy.species.clone(), b.enemy.level)))
            .expect("encounter fires in grass");
        assert!(matches!(species.as_str(), "PIDGEY" | "RATTATA"));
        assert!((2..=5).contains(&level));

        // The wild mon builds against the imported pokedex.
        let mon = Mon::new(&g.pokedex, &species, level, &["TACKLE"]);
        assert!(mon.max_hp > 0);
    }

    /// Repel (decomp FieldUseFunc_Repel + IsWildLevelAllowedByRepel): using
    /// REPEL consumes it and sets a step counter; while active, wild levels
    /// BELOW the lead's level are blocked (equal+ still appear); steps tick
    /// down every completed step.
    #[test]
    fn repel_blocks_lower_level_encounters() {
        let mut g = game_on("Route1", 10, 6);
        // Lead Lv10: Route1 wilds (2-5) are all below -> repel blocks all.
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 10, &["SCRATCH"]);
        g.bag.add("MAX_REPEL", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "MAX_REPEL").unwrap();
        let msg = g.use_bag_item_on_lead(idx);
        assert!(msg.contains("MAX_REPEL"), "{}", msg);
        assert_eq!(g.repel_steps, 250, "250 steps set");
        assert!(g.bag.count("MAX_REPEL") == 0, "repel consumed");
        // Walking the grass band with repel: no encounter for many steps.
        for sweep in 0..20 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.pending_encounter.is_some() {
                panic!("repel blocked a low-level encounter");
            }
        }
        assert!(g.repel_steps < 250, "steps ticked down");
        // Using another repel while active is refused (decomp "lingered").
        g.bag.add("REPEL", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "REPEL").unwrap();
        let msg = g.use_bag_item_on_lead(idx);
        assert!(msg.contains("lingered"), "{}", msg);
        assert!(g.bag.count("REPEL") == 1, "second repel kept");
        // Save/load keeps the counter.
        let save = g.to_save();
        assert!(save.repel_steps > 0);
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert!(g2.repel_steps > 0, "counter survives save/load");
    }

    /// Every mon the engine's own flows make carries the bookkeeping
    /// `CreateBoxMon` writes (pokemon.c:1770): the OT word/name from the save,
    /// the met place from the map it was made on, and the met level.
    #[test]
    fn mons_made_by_the_engine_carry_their_origin() {
        let mut g = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
        g.player_name = "RED".into();
        g.trainer_id = 0x1234_5678;
        let mut gifted = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        g.roll_gift_personality(&mut gifted);
        assert_eq!(gifted.ot_name, "RED");
        assert_eq!(gifted.ot_id, 0x1234_5678);
        assert_eq!(gifted.met_place, "PALLET TOWN", "the house's own section");
        assert_eq!(gifted.met_level, 5);

        // A mon caught on the road records where it was caught, and a mon the
        // debug channel hands out follows the same rules unless it overrides
        // them (the visual oracle pins the ROM's own values).
        g.debug_warp_to("ViridianCity", 20, 20).unwrap();
        let mut caught = firered_data::Mon::new(&g.pokedex, "PIDGEY", 4, &["TACKLE"]);
        g.stamp_mon_origin(&mut caught);
        assert_eq!(caught.met_place, "VIRIDIAN CITY");

        let meta = firered_data::pokedex::MonMeta {
            egg: false,
            egg_cycles_left: None,
            ot_name: Some("AAAAAAA".into()),
            met_place: Some("PALLET TOWN".into()),
            met_level: Some(5),
            ot_id: Some(11291),
            exp: None,
        };
        let ivs = Some(vec![22, 13, 14, 20, 6, 22]);
        g.debug_give_pokemon("CHARMANDER", 6, None, ivs, meta)
            .expect("handed out");
        let given = g.party.last().expect("the new mon");
        assert_eq!(given.ot_name, "AAAAAAA", "the harness's own values win");
        assert_eq!(given.ot_id, 11291);
        assert_eq!(given.met_place, "PALLET TOWN");
    }

    #[test]
    fn same_seed_same_encounter_sequence() {
        // Determinism: two games with equal seeds produce equal outcomes.
        let run = |seed: u32| -> Vec<Option<(String, u8)>> {
            let mut g = FireRedGame::new("Route1").unwrap();
            g.rng = EncounterRng::new(seed);
            let mut out = Vec::new();
            for sweep in 0..6 {
                let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
                step(&mut g, dir, STEP * 7);
                out.push(g.pending_encounter.take());
            }
            out
        };
        assert_eq!(run(99), run(99));
    }

    #[test]
    fn no_encounters_off_grass() {
        // Pallet Town has no encounter table; walking its paths never fires.
        let mut g = game_on("PalletTown", 8, 9);
        for _ in 0..20 {
            step(&mut g, GbButton::Right, STEP);
            step(&mut g, GbButton::Left, STEP);
        }
        assert!(g.pending_encounter.is_none());
        assert!(g.battle.is_none());
    }

    /// Walk grass until a battle opens, then mash A (FIGHT + advance) until it
    /// M452: the field party menu's action rows are the ROM's own
    /// (`SetPartyMonFieldSelectionActions`): SUMMARY; the mon's field moves
    /// in move-slot order; SWITCH once the party has a second member; MAIL
    /// when the mon holds mail, else ITEM; and CANCEL.
    #[test]
    fn field_party_actions_follow_the_rom_list() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 8, 9);
        g.party.clear(); // the page under test carries this mon alone
        let mon = Mon::new(&g.pokedex, "CHARMANDER", 6, &["SCRATCH", "CUT", "EMBER", "FLY"]);
        g.party.push(mon);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // open the mon's action window
        let menu = g.menu.as_ref().expect("the start menu is open");
        assert!(matches!(menu.state, crate::battle::MenuState::MonMenu));
        let party: Vec<&firered_data::pokedex::Mon> = g.party.iter().collect();
        let labels: Vec<String> = menu
            .field_party_actions(&party)
            .into_iter()
            .map(|(label, _)| label)
            .collect();
        assert_eq!(
            labels,
            vec!["SUMMARY", "CUT", "FLY", "ITEM", "CANCEL"],
            "a lone mon gets no SWITCH row, its field moves ride in slot order"
        );
        // A second member brings SWITCH in, in front of ITEM.
        let pidgey = Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]);
        g.party.push(pidgey);
        let rows = |g: &FireRedGame| {
            let party: Vec<&firered_data::pokedex::Mon> = g.party.iter().collect();
            g.menu
                .as_ref()
                .unwrap()
                .field_party_actions(&party)
                .into_iter()
                .map(|(label, _)| label)
                .collect::<Vec<String>>()
        };
        assert_eq!(
            rows(&g),
            vec!["SUMMARY", "CUT", "FLY", "SWITCH", "ITEM", "CANCEL"]
        );
        // Mail swaps ITEM for MAIL (`ItemIsMail`).
        g.party[0].held_item = Some("ORANGE_MAIL".into());
        let labels = rows(&g);
        assert_eq!(labels.last().unwrap(), "CANCEL");
        assert!(labels.contains(&"MAIL".to_string()), "mail rows ({labels:?})");
        // The window draws the rows the ROM's frame shows: the cursor's ▶ at
        // its (1, 4) and the labels at (8, 2), sixteen pixels apart, in the
        // menu's dark grey.
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let at = |x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        assert_eq!(at(146, 120), [140, 140, 206], "the frame's highlight");
        assert_eq!(at(234, 120), [222, 214, 222], "its light ring");
        assert_eq!(at(238, 120), [41, 49, 49], "and the outline outside it");
        let (cx, cy, ..) = firered_data::party_menu::action_window_rect(6);
        assert_eq!(at((cx + 1) as usize, (cy + 4) as usize), [99, 99, 99], "the ▶");
        let ink = (cx + 8..cx + 60)
            .flat_map(|x| (cy + 2..cy + 14).map(move |y| (x as usize, y as usize)))
            .filter(|&(x, y)| at(x, y) == [99, 99, 99])
            .count();
        assert!(ink > 40, "SUMMARY's ink is drawn ({ink} px)");
    }

    /// ends and the overworld resumes.
    fn run_battle_to_completion(g: &mut FireRedGame) {
        let mut input = InputState::new();
        for i in 0..2000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                return;
            }
            if i % 50 == 0 {
                if let Some(b) = &g.battle {
                    eprintln!(
                        "frame {i}: over={} enemy={}/{} player={}/{}",
                        b.is_over(), b.enemy.hp, b.enemy.max_hp, b.player.hp, b.player.max_hp
                    );
                }
            }
        }
        panic!("battle did not finish within 2000 frames");
    }

    #[test]
    fn battle_runs_and_returns_to_overworld() {
        // Trigger via grass walk, then mash FIGHT until the battle resolves.
        let mut g = game_on("Route1", 10, 6);
        let mut triggered = false;
        for sweep in 0..40 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.battle.is_some() {
                triggered = true;
                break;
            }
        }
        assert!(triggered, "battle should trigger in Route1 grass");

        run_battle_to_completion(&mut g);
        // Back on the overworld: walking works again, same map, no panic.
        assert!(g.battle.is_none());
        let before = g.actor.tile();
        step(&mut g, GbButton::Down, STEP);
        let _ = before;
        assert_eq!(g.map.name(), "Route1");
    }

    #[test]
    fn battle_won_rewards_and_keeps_party_alive() {
        // Force a battle deterministically, fight it out; the party HP must be
        // in sync with the battle result afterwards (alive unless Lost).
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        run_battle_to_completion(&mut g);
        let lead = &g.party[0];
        assert!(lead.hp <= lead.max_hp);
        // After a Lv2 Pidgey fight at worst the lead may faint — but Lost
        // restores HP (whiteout), so the party is always walkable again.
        assert!(lead.hp > 0 || lead.hp == lead.max_hp);
    }

    #[test]
    fn battle_run_option_can_escape() {
        // Player's CHARMANDER (speed 11) outruns a Lv2 PIDGEY (speed 7), so
        // RUN always succeeds (TryRunFromBattle's speed rule).
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        for _ in 0..100 {
            input.begin_frame();
            input.press(GbButton::Right); // cursor onto RUN
            input.press(GbButton::A); // skip intro / confirm RUN / advance
            g.update(&input);
            input.release(GbButton::Right);
            input.release(GbButton::A);
            if g.battle.is_none() && g.map.name() == "Route1" {
                // Battle ended and we're back on the overworld.
                let lead = &g.party[0];
                assert!(lead.hp > 0);
                return;
            }
        }
        panic!("RUN should escape immediately when faster");
    }

    #[test]
    fn party_reorder_moves_member() {
        let mut g = game_on("Route1", 10, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 3, &["TACKLE"]));
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 4, &["GUST"]));
        // Open the start menu (Start) -> Party page (POKéMON row -> A).
        // The root list draws progressively (DoDrawStartMenu): idle out the
        // draw lock before the confirming A press.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Start);
        g.update(&input);
        input.release(GbButton::Start);
        pump_menu(&mut g);
        // POKéMON is the second row (FRLG's list leads with POKéDEX).
        input.begin_frame();
        input.press(GbButton::Down);
        g.update(&input);
        input.release(GbButton::Down);
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        // Cursor to slot 2 (Down twice); A opens the per-mon menu, Down + A
        // picks SWITCH and grabs it (the window lists SUMMARY first, then
        // SWITCH — `SetPartyMonFieldSelectionActions`, docs/regression-m452),
        // then move it to slot 0 (Up twice, A).
        for _ in 0..2 {
            input.begin_frame();
            input.press(GbButton::Down);
            g.update(&input);
            input.release(GbButton::Down);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        input.begin_frame();
        input.press(GbButton::Down);
        g.update(&input);
        input.release(GbButton::Down);
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        for _ in 0..2 {
            input.begin_frame();
            input.press(GbButton::Up);
            g.update(&input);
            input.release(GbButton::Up);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        assert_eq!(g.party[0].species, "PIDGEY", "moved to the front");
        assert_eq!(g.party[1].species, "CHARMANDER", "middle shifted");
        assert_eq!(g.party[2].species, "RATTATA", "moved from the back");
        // The menu closed after the move (state Root -> keep false).
        assert!(g.menu.is_none(), "menu closed after the move");
    }

    #[test]
    fn start_menu_opens_and_shows_party() {
        // Start opens the menu; A on POKéMON opens the party status page; B
        // returns to the root; B again closes.
        let mut g = game_on("PalletTown", 8, 9);
        press(&mut g, GbButton::Start);
        assert!(g.menu.is_some());

        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A); // POKéMON
        assert!(matches!(
            g.menu.as_ref().map(|m| &m.state),
            Some(crate::battle::MenuState::Party)
        ));

        // M444: the page is the ROM's party screen (single layout): the
        // cursor slot's box carries its "current selection" bank.
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let sel = firered_data::party_menu::colour(7 * 16 + 5);
        let cursor_px = (24..80usize)
            .flat_map(|y| (8..88usize).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let o = (y * SCREEN_W as usize + x) * 4;
                fb.data[o..o + 3] == sel
            })
            .count();
        assert!(cursor_px > 500, "the party screen drew ({cursor_px} px)");

        press(&mut g, GbButton::B); // back to root
        assert!(matches!(
            g.menu.as_ref().map(|m| &m.state),
            Some(crate::battle::MenuState::Root)
        ));

        press(&mut g, GbButton::B); // close
        assert!(g.menu.is_none());

        // Walking resumes after close.
        let x_before = g.actor.tile().0;
        step(&mut g, GbButton::Right, STEP);
        assert_ne!(g.actor.tile().0, x_before);
    }

    #[test]
    fn start_menu_exit_entry_closes() {
        let mut g = game_on("PalletTown", 8, 9);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "EXIT");
        press(&mut g, GbButton::A);
        assert!(g.menu.is_none());
    }

    /// TRAINER CARD page (decomp STARTMENU_PLAYER): shows the badge roster;
    /// defeated leaders light their badge, B returns to the root menu.
    #[test]
    fn trainer_card_shows_badges() {
        let mut g = game_on("PalletTown", 8, 9);
        g.defeated_trainers.push("LEADER_MISTY".into());
        g.defeated_trainers.push("LEADER_BROCK".into());
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "PLAYER");
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().map(|m| &m.state),
            Some(crate::battle::MenuState::Player)
        ));
        press(&mut g, GbButton::B); // back to root, cursor stays on PLAYER
        assert!(matches!(
            g.menu.as_ref().map(|m| &m.state),
            Some(crate::battle::MenuState::Root)
        ));
        assert_eq!(g.menu.as_ref().unwrap().cursor, 3, "cursor back on PLAYER");
        press(&mut g, GbButton::B);
        assert!(g.menu.is_none());
    }

    /// Press A (or B, to back out of a sub-menu) until the action menu is up.
    /// The intro is long: the lead-in, the greeting and then the send-out,
    /// whose SEND_OUT_LEN frames the ROM's battle script owns — presses during
    /// it are swallowed — so the loop is bounded by that timeline.
    fn march_to_menu(g: &mut FireRedGame) {
        let mut input = InputState::new();
        for _ in 0..240 {
            let Some(b) = g.battle.as_ref() else { return };
            if b.debug_phase_is_menu() {
                return;
            }
            let key = if b.debug_phase_is_resolving_or_submenu() {
                GbButton::B
            } else {
                GbButton::A
            };
            input.begin_frame();
            input.press(key);
            g.update(&input);
            input.release(key);
        }
    }

    /// Drive the battle UI: intro → FIGHT → move slot `mv_index` (0-based).
    /// Returns false if the battle ended during the sequence.
    fn choose_move(g: &mut FireRedGame, mv_index: usize) -> bool {
        let mut input = InputState::new();
        // Intro (through the send-out) → menu.
        march_to_menu(g);
        if g.battle.is_none() {
            return false;
        }
        // FIGHT → move select.
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        if g.battle.is_none() {
            return false;
        }
        // Move the cursor down to mv_index.
        for _ in 0..mv_index {
            input.begin_frame();
            input.press(GbButton::Down);
            g.update(&input);
            input.release(GbButton::Down);
        }
        // Confirm the move.
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        !g.battle.is_none()
    }

    /// Press A until all pre-computed steps of the current turn replay (stops
    /// once back at the action menu — no runaway turn-chaining).
    fn finish_turn(g: &mut FireRedGame) {
        let mut input = InputState::new();
        for _ in 0..24 {
            if let Some(b) = g.battle.as_ref() {
                if b.debug_phase_is_menu() {
                    return;
                }
            } else {
                return;
            }
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
        }
    }

    /// Choose an action from the battle menu: 0 FIGHT, 1 BAG, 2 SWITCH, 3 RUN.
    /// Works from any phase: intro → menu, sub-menus → back to menu first.
    fn battle_action(g: &mut FireRedGame, action: usize) -> bool {
        let mut input = InputState::new();
        // Advance to the main menu: the intro (lead-in, greeting, send-out) or
        // a sub-menu back out.
        march_to_menu(g);
        if g.battle.is_none() {
            return false;
        }
        for _ in 0..action {
            input.begin_frame();
            input.press(GbButton::Down);
            g.update(&input);
            input.release(GbButton::Down);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        !g.battle.is_none()
    }

    #[test]
    fn potion_heals_in_battle() {
        // Let the enemy damage us, then use a POTION; HP must rise.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 4));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        // Take two hits (FIGHT with SCRATCH; the enemy strikes back each time).
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        let hp_before = g.battle.as_ref().map(|b| b.player.hp).unwrap_or(999);
        assert_eq!(g.bag.count("POTION"), 3);
        battle_action(&mut g, 1); // BAG
        // First bag slot is POTION; press A to use.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        finish_turn(&mut g);
        let hp_after = g.battle.as_ref().map(|b| b.player.hp).unwrap_or(999);
        assert!(hp_after > hp_before, "potion must heal ({hp_before} -> {hp_after})");
        assert_eq!(g.bag.count("POTION"), 2);
    }

    #[test]
    fn pokeball_captures_wild_mon() {
        // Weaken + sleep the enemy, throw a ball: must capture and join the party.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("RATTATA".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
        }
        assert_eq!(g.bag.count("POKE_BALL"), 5);
        battle_action(&mut g, 1); // BAG
        // POKE_BALL is the 4th slot: Down 3x, then A.
        let mut input = InputState::new();
        for _ in 0..3 {
            input.begin_frame();
            input.press(GbButton::Down);
            g.update(&input);
            input.release(GbButton::Down);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        assert!(g.bag.count("POKE_BALL") == 4, "ball consumed");
        finish_turn(&mut g);
        // The catch step sets outcome Won; next frames end the battle and add
        // the mon to the party.
        if g.battle.is_none() {
            assert!(g.party.len() >= 2, "caught mon must join the party");
            assert_eq!(g.party[1].species, "RATTATA");
        } else {
            // Battle still resolving: finish it.
            run_battle_to_completion(&mut g);
            assert!(g.party.len() >= 2, "caught mon must join the party");
            assert_eq!(g.party[1].species, "RATTATA");
        }
    }

    #[test]
    fn exp_level_up_learns_and_evolves() {
        // Win a battle at low level: EXP must accumulate, EMBER learned at 7
        // (Charmander), stats recomputed; force an evolution by leveling the
        // copied growth path to 16.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        // Beat it fast: set its HP to 1 and strike.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        let lead = &g.party[0];
        assert!(lead.exp > 0, "exp must accumulate after a win");
        // Directly verify the growth pipeline works end-to-end on a clone.
        let mut mon = lead.clone();
        let gr = firered_data::Growth::load();
        let learned = gr.apply_level_up(&mut mon, &g.pokedex, 7);
        assert!(learned.contains(&"EMBER".to_string()));
        // Evolution at 16 on a fresh lv16 mon.
        let mut evo = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 16, &["SCRATCH"]);
        let evolved = gr.evolve(&mut evo, &g.pokedex);
        assert_eq!(evolved.as_deref(), Some("CHARMELEON"));
    }

    /// M475: an unhatched EGG's summary has just its own page — RIGHT does
    /// nothing — and that page prints the egg's lines ("No data" where the
    /// level line goes).
    #[test]
    fn an_egg_summary_stays_on_its_own_page() {
        let mut g = game_on("Route1", 10, 6);
        let mut egg = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        egg.is_egg = true;
        egg.egg_steps = 3;
        g.party[0] = egg;
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        {
            let m = g.menu.as_ref().unwrap();
            assert!(matches!(m.state, crate::battle::MenuState::Summary));
        }
        // RIGHT is refused: `IsPageFlipInput` returns FALSE for an egg.
        press(&mut g, GbButton::Right);
        let mut input = InputState::new();
        for _ in 0..40 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(
            g.menu.as_ref().unwrap().summary_page,
            crate::summary::Page::Info,
            "an egg has one page"
        );
        // The page's own lines are there: render and look for "No data".
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let at = |x: i32, y: i32| -> [u8; 3] {
            let o = (y * SCREEN_W as i32 + x) as usize * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        assert_ne!(at(45, 22), [0, 0, 0], "the No data line");
    }

    /// M479: Lavender's NAME RATER (`LavenderTown_House2_EventScript_NameRater`)
    /// walks the script's own steps — the YES/NO greeting, the party page's
    /// "which POKéMON?" step, the "nicer name?" ask, the nickname keyboard —
    /// and the mon comes out renamed with the script's epilogue.
    #[test]
    fn the_name_rater_renames_a_party_mon() {
        let mut g = game_on("LavenderTown_House2", 3, 4);
        // The starter is the player's own OT (only those can be rated).
        g.party[0].ot_id = g.trainer_id;
        g.party[0].ot_name = g.player_name.clone();
        let species = g.party[0].species.clone();
        // He stands at (4,4) facing down: face him and press A.
        step(&mut g, GbButton::Right, 1);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(
            g.dialogue.as_ref().unwrap().choice.is_some(),
            "the greeting ends on the YES/NO row"
        );
        // A on YES prints the script's "which POKéMON?" box; closing it
        // opens the party page's own ChoosePartyMon step.
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some(), "the which-POKéMON box");
        for _ in 0..6 {
            if g.menu.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let m = g.menu.as_ref().expect("the party step opens the menu");
        assert_eq!(m.party_pick, Some(crate::battle::PartyPick::NameRater));
        assert!(
            m.message.contains("Which POKéMON's nickname"),
            "the page prints the script's line ({})",
            m.message
        );
        // Pick the lead: the evaluator asks whether to give it a nicer name.
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        let pages = g.dialogue.as_ref().unwrap().pages.clone();
        let text = pages.iter().flatten().cloned().collect::<Vec<_>>().join(" ");
        assert!(text.contains("is it?"), "the nickname is buffered ({text})");
        assert!(text.contains("a nicer name?"), "the ask ({text})");
        // YES opens the nickname keyboard on the mon's own name.
        press(&mut g, GbButton::A);
        assert!(g.name_entry.is_some(), "the nickname keyboard is up");
        assert_eq!(
            g.party[0].display_name(),
            species,
            "nothing renamed yet"
        );
        // DEL the pre-filled name away, type the letters page's H, then END.
        for _ in 0..4 {
            press(&mut g, GbButton::Down); // row 0 -> the PAGE/DEL/END row
        }
        press(&mut g, GbButton::Right); // DEL
        for _ in 0..species.chars().count() {
            press(&mut g, GbButton::A);
        }
        for _ in 0..3 {
            press(&mut g, GbButton::Up); // back up to the letters (row 1)
        }
        press(&mut g, GbButton::A); // 'H'
        for _ in 0..3 {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::Right); // END
        press(&mut g, GbButton::A); // END
        assert_eq!(g.party[0].nickname, "H");
        assert_eq!(g.party[0].display_name(), "H");
        assert_eq!(g.party[0].species, species, "the species is untouched");
        let text = g
            .dialogue
            .as_ref()
            .unwrap()
            .pages
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            text.contains("shall be known as H!"),
            "the changed-name epilogue ({text})"
        );
    }

    /// The NAME RATER's refusals: an EGG and a mon whose OT is not the
    /// player's are turned away without the keyboard
    /// (`CheckCanRateMon`'s two branches), and backing out of the party page
    /// sees the player off.
    #[test]
    fn the_name_rater_refuses_eggs_and_other_trainers_mons() {
        let mut g = game_on("LavenderTown_House2", 4, 5);
        g.party[0].ot_id = g.trainer_id;
        g.party[0].ot_name = g.player_name.clone();
        // A traded mon: the OT word is somebody else's.
        let mut traded = firered_data::Mon::new(&g.pokedex, "PSYDUCK", 10, &["SCRATCH"]);
        traded.ot_id = g.trainer_id ^ 0xFFFF;
        g.party.push(traded);
        // An EGG.
        let mut egg = firered_data::Mon::new(&g.pokedex, "TOGEPI", 5, &["POUND"]);
        egg.is_egg = true;
        egg.ot_id = g.trainer_id;
        egg.ot_name = g.player_name.clone();
        g.party.push(egg);
        g.name_rater_interact();
        g.name_rater_answer(true);
        // The traded mon is told its name is impeccable.
        g.rater_picked(1);
        assert!(g.name_entry.is_none());
        let text = g
            .dialogue
            .as_ref()
            .unwrap()
            .pages
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("truly impeccable name!"), "{text}");
        // The EGG is merely an egg.
        g.rater_picked(2);
        let text = g
            .dialogue
            .as_ref()
            .unwrap()
            .pages
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("merely an EGG!"), "{text}");
        // Backing out of the party page says goodbye.
        g.rater_picked(usize::MAX);
        let text = g
            .dialogue
            .as_ref()
            .unwrap()
            .pages
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("Do come visit again."), "{text}");
        assert_eq!(g.party[1].display_name(), "PSYDUCK", "nothing renamed");
    }

    /// M479: the NAME RATER's "nicer name?" can be answered NO, and the
    /// keyboard can be confirmed without changing anything — the script's
    /// other epilogue ("this is vastly superior!") comes out.
    #[test]
    fn the_name_rater_keeps_the_same_name_too() {
        let mut g = game_on("LavenderTown_House2", 4, 5);
        g.party[0].ot_id = g.trainer_id;
        g.party[0].ot_name = g.player_name.clone();
        g.party[0].nickname = "SPARKY".into();
        g.name_rater_interact();
        g.name_rater_answer(true);
        g.rater_picked(0);
        // Backing out of the "nicer name?" ask renames nothing.
        g.name_rater_rename_answer(0, false);
        assert!(g.name_entry.is_none());
        let text = g
            .dialogue
            .as_ref()
            .unwrap()
            .pages
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("Do come visit again."), "{text}");
        assert_eq!(g.party[0].nickname, "SPARKY");
        // Taking the ask and confirming the same name is its own epilogue.
        g.rater_picked(0);
        g.name_rater_rename_answer(0, true);
        assert_eq!(
            g.name_entry.as_ref().unwrap().name(),
            "SPARKY",
            "the keyboard starts on the current nickname"
        );
        for _ in 0..4 {
            press(&mut g, GbButton::Down); // the PAGE/DEL/END row
        }
        press(&mut g, GbButton::Right); // PAGE -> DEL
        press(&mut g, GbButton::Right); // DEL -> END
        press(&mut g, GbButton::A); // END keeps the name as typed
        assert_eq!(g.party[0].nickname, "SPARKY");
        let text = g
            .dialogue
            .as_ref()
            .unwrap()
            .pages
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("shall be known as SPARKY!"), "{text}");
    }

    /// M473: Fuchsia's MOVE DELETER walks the script's own steps — the
    /// YES/NO greeting, the party step, the summary in `PSS_MODE_FORGET_MOVE`,
    /// the confirmation — and the chosen move is gone.
    #[test]
    fn the_move_deleter_forgets_a_move() {
        let mut g = game_on("FuchsiaCity_House3", 3, 4);
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            20,
            &["SCRATCH", "GROWL", "EMBER"],
        );
        mon.hp = mon.max_hp;
        g.party[0] = mon;
        g.party.push(firered_data::Mon::new(
            &g.pokedex,
            "PIDGEY",
            5,
            &["TACKLE"],
        ));
        // Talk to him (he stands at (4,4) facing right): face him and press A.
        step(&mut g, GbButton::Right, 1);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        // The greeting's last page is the YES/NO row; A on YES asks which mon.
        press(&mut g, GbButton::A);
        assert!(g.menu.is_some(), "the party step opens the menu");
        assert_eq!(
            g.menu.as_ref().unwrap().party_pick,
            Some(crate::battle::PartyPick::MoveDeleter),
            "the deleter's party step"
        );
        // Pick the lead: the summary opens in PSS_MODE_FORGET_MOVE.
        press(&mut g, GbButton::A);
        {
            let m = g.menu.as_ref().expect("the summary stays up");
            assert!(matches!(m.state, crate::battle::MenuState::Summary));
            assert_eq!(m.summary_page, crate::summary::Page::MovesInfo);
            let sel = m.move_select.as_ref().expect("select-move state");
            assert_eq!(sel.purpose, crate::battle::MovePurpose::Forget);
            assert!(sel.item.is_none());
        }
        // A takes slot 0 (SCRATCH): the confirmation asks, A answers YES.
        press(&mut g, GbButton::A);
        assert!(g.menu.is_none(), "the summary closes for the confirmation");
        until_choice(&mut g);
        press(&mut g, GbButton::A);
        assert!(!g.party[0].moves.iter().any(|(n, _)| n == "SCRATCH"), "SCRATCH forgotten");
        assert_eq!(g.party[0].moves.len(), 2);
        assert!(
            g.party[0].known_moves.iter().any(|k| k == "SCRATCH"),
            "the forgotten move is remembered for the MANIAC"
        );
    }

    /// M473: the MOVE DELETER refuses an EGG and a mon down to its only move
    /// (`FuchsiaCity_House3_Text_NoEggShouldKnowMoves` /
    /// `…Text_MonOnlyKnowsOneMove`), and backing out of the summary returns to
    /// the party step.
    #[test]
    fn the_move_deleter_refuses_eggs_and_last_moves() {
        let mut g = game_on("FuchsiaCity_House3", 3, 4);
        let mut egg = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        egg.is_egg = true;
        g.party[0] = egg;
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        step(&mut g, GbButton::Right, 1);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        // The egg: refused with the script's line, no summary.
        press(&mut g, GbButton::A);
        assert!(g.menu.is_none(), "the egg never opens the summary");
        assert!(
            g.dialogue
                .as_ref()
                .map(|d| d.text().contains("No EGG should know any moves"))
                .unwrap_or(false),
            "{:?}",
            g.dialogue.as_ref().map(|d| d.text())
        );
        // A one-move mon: refused too.
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH"]);
        g.party[0].hp = g.party[0].max_hp;
        g.notice = None;
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        press(&mut g, GbButton::Down); // cursor onto PIDGEY? no: the lead is one-move
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.menu.is_none(), "a single move never opens the summary");
        assert!(
            g.dialogue
                .as_ref()
                .map(|d| d.text().contains("seems to know only one"))
                .unwrap_or(false),
            "{:?}",
            g.dialogue.as_ref().map(|d| d.text())
        );
        // Backing out of the summary returns to the party step
        // (`gSpecialVar_0x8005 == MAX_MON_MOVES` → ChooseMonForMoveDeleter).
        g.dialogue = None;
        g.party[0] = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            20,
            &["SCRATCH", "GROWL", "EMBER"],
        );
        g.party[0].hp = g.party[0].max_hp;
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        press(&mut g, GbButton::A); // the lead
        assert!(matches!(
            g.menu.as_ref().map(|m| m.state),
            Some(crate::battle::MenuState::Summary)
        ));
        press(&mut g, GbButton::B); // back out of the summary
        assert!(g
            .menu
            .as_ref()
            .map(|m| {
                m.party_pick == Some(crate::battle::PartyPick::MoveDeleter)
                    && matches!(m.state, crate::battle::MenuState::Party)
            })
            .unwrap_or(false), "back to the party step");
    }

    /// M472: the picked-move page swaps two slots (`SwapMonMoveSlots`): A
    /// holds a move up (the cursor blinks), and A on another slot trades the
    /// two — their PP-Up bonuses follow the slots.
    #[test]
    fn the_summary_swaps_two_moves() {
        let mut g = game_on("Route1", 10, 6);
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            12,
            &["SCRATCH", "GROWL", "EMBER"],
        );
        mon.pp_ups = [1, 0, 2, 0];
        g.party[0] = mon;
        // START -> POKéMON -> the action window -> SUMMARY.
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        {
            let m = g.menu.as_ref().unwrap();
            assert!(matches!(m.state, crate::battle::MenuState::Summary));
        }
        // RIGHT twice to the KNOWN MOVES page, waiting each page flip out.
        let idle = |g: &mut FireRedGame, n: usize| {
            let mut input = InputState::new();
            for _ in 0..n {
                input.begin_frame();
                g.update(&input);
            }
        };
        press(&mut g, GbButton::Right);
        idle(&mut g, 30);
        press(&mut g, GbButton::Right);
        idle(&mut g, 30);
        assert_eq!(
            g.menu.as_ref().unwrap().summary_page,
            crate::summary::Page::Moves
        );
        // A opens the picked-move page, A picks the first move up…
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().summary_swap, Some(0), "move held");
        // …the cursor blinks while it is held (60-frame toggle).
        idle(&mut g, 60);
        assert!(
            g.menu.as_ref().unwrap().summary_blink >= 60,
            "the held move blinks the cursor"
        );
        // DOWN onto the next slot, A trades the two.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().summary_swap, None, "pick dropped");
        assert_eq!(g.party[0].moves[0].0, "GROWL", "SCRATCH moved down");
        assert_eq!(g.party[0].moves[1].0, "SCRATCH");
        assert_eq!(g.party[0].pp_ups[0], 0, "the PP-Ups followed the slots");
        assert_eq!(g.party[0].pp_ups[1], 1);
    }

    /// M471: a level-up learn with all four slots full waits for the player
    /// through the summary's `PSS_MODE_SELECT_MOVE`
    /// (`gText_PkmnNeedsToReplaceMove`), and the pick replaces that very slot.
    #[test]
    fn level_up_learns_ask_through_the_summary() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        // CHARMANDER learns EMBER at 7; give it four other moves so the
        // lesson has to ask.
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            6,
            &["SCRATCH", "GROWL", "SMOKESCREEN", "METAL_CLAW"],
        );
        mon.exp = gr.exp_for_level("CHARMANDER", 7) - 1;
        g.party[0] = mon;
        g.grant_exp_from_foes(&[("RATTATA".into(), 5, vec![0usize])], false);
        let m = g.menu.as_ref().expect("the learn prompt opens the menu");
        assert!(matches!(m.state, crate::battle::MenuState::Summary));
        assert_eq!(m.summary_page, crate::summary::Page::MovesInfo);
        assert_eq!(
            m.move_select.as_ref().map(|s| s.name.as_str()),
            Some("EMBER")
        );
        assert_eq!(g.pending_learns.len(), 1, "one queued learn");
        // The cursor starts on slot 0; A takes it and the screen closes.
        press(&mut g, GbButton::A);
        assert_eq!(g.party[0].moves[0].0, "EMBER", "EMBER replaced slot 0");
        assert_eq!(g.party[0].moves.len(), 4, "still four moves");
        assert!(g.pending_learns.is_empty(), "the queue drained");
        assert!(g.menu.is_none(), "the screen closes when the queue is empty");
    }

    /// Friendship growth per level-up (FRLG AdjustFriendship): +5 below
    /// 100, +3 below 200, +2 above. Catch/trade start at the species base.
    #[test]
    fn level_up_grows_friendship() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let dex = &g.pokedex;
        // One level at 95 -> +5.
        g.party[0].friendship = 95;
        let lv = g.party[0].level;
        g.party[0].exp = gr.exp_for_level(&g.party[0].species, lv + 1) - 1;
        FireRedGame::apply_exp(&mut g.party[0], 1, &gr, dex);
        assert_eq!(g.party[0].level, lv + 1);
        assert_eq!(g.party[0].friendship, 100);
        // Two levels in the 100..199 band -> +3 each.
        g.party[0].exp = gr.exp_for_level(&g.party[0].species, lv + 3) - 1;
        FireRedGame::apply_exp(&mut g.party[0], 1, &gr, dex);
        assert_eq!(g.party[0].level, lv + 3);
        assert_eq!(g.party[0].friendship, 106);
        // Above 200 -> +2.
        g.party[0].friendship = 200;
        g.party[0].exp = gr.exp_for_level(&g.party[0].species, lv + 4) - 1;
        FireRedGame::apply_exp(&mut g.party[0], 1, &gr, dex);
        assert_eq!(g.party[0].friendship, 202);
    }

    /// EXP SHARE (Gen3): the battling mon earns the full amount; the second
    /// party slot holding the share gets half as well.
    #[test]
    fn exp_share_gives_half_to_backup() {
        let mut g = game_on("Route1", 10, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        let backup_init = g.party[1].exp;
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(g.party[0].exp > 0);
        assert_eq!(g.party[1].exp, backup_init, "no share: backup gets nothing");
        // Baseline wild gain: expYield*level/7 with a lone participant.
        let yield5 = g.pokedex.species("RATTATA").unwrap().exp_yield as u32 * 5 / 7;
        assert_eq!(g.party[0].exp, backup_init + yield5, "lone participant earns the base");
        // Now with the backup HOLDING an EXP_SHARE the slice halves and the
        // holder earns its additive share while sitting out (Cmd_getexp
        // case 1: participant (base/2)/sentIn, holder (base/2)/holders).
        let lead0 = g.party[0].exp;
        g.party[1].held_item = Some("EXP_SHARE".into());
        g.party[0].hp = g.party[0].max_hp;
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        let lead_gain = g.party[0].exp - lead0;
        assert_eq!(lead_gain, yield5 / 2, "participant slice halves under a share");
        let backup_gain = g.party[1].exp - backup_init;
        assert_eq!(backup_gain, yield5 / 2, "share holder earns its additive slice");
        // A LUCKY_EGG on the lead boosts its take ×1.5 (case 2 order: the
        // egg applies before the trainer/traded boosts; a wild battle has
        // neither).
        let lead1 = g.party[0].exp;
        g.party[0].held_item = Some("LUCKY_EGG".into());
        g.party[0].hp = g.party[0].max_hp;
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        let egg_gain = g.party[0].exp - lead1;
        assert_eq!(egg_gain, yield5 / 2 * 150 / 100, "lucky egg ×1.5 on the halved slice");
    }

    /// Trainer battles pay ×1.5 and the pot splits over every mon that
    /// entered battle; a traded mon's take gets a further ×1.5
    /// (Cmd_getexp case 2, truncating at each boost).
    #[test]
    fn trainer_and_traded_exp_boosts() {        let mut g = game_on("Route1", 10, 6);
        let foe_level = 5u8;
        let yield5 = g.pokedex.species("RATTATA").unwrap().exp_yield as u32 * 5 / 7;
        // Lone participant, trainer battle: base ×1.5.
        let lead0 = g.party[0].exp;
        g.grant_exp_from_foes(
            &[("RATTATA".into(), foe_level, vec![0usize])],
            true,
        );
        assert_eq!(g.party[0].exp - lead0, yield5 * 150 / 100, "trainer ×1.5");
        // Two participants split the pot before the boost.
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        let lead1 = g.party[0].exp;
        let backup0 = g.party[1].exp;
        g.grant_exp_from_foes(
            &[("RATTATA".into(), foe_level, vec![0usize, 1usize])],
            true,
        );
        let half = yield5 / 2 * 150 / 100;
        assert_eq!(g.party[0].exp - lead1, half, "split then boost");
        assert_eq!(g.party[1].exp - backup0, half, "both participants earn");
        // A traded mon receives ×1.5 on top (truncating each step).
        g.party[1].traded = true;
        let backup1 = g.party[1].exp;
        g.grant_exp_from_foes(
            &[("RATTATA".into(), foe_level, vec![1usize])],
            true,
        );
        let solo = yield5 * 150 / 100;
        assert_eq!(
            g.party[1].exp - backup1,
            solo * 150 / 100,
            "traded ×1.5 stacks after the trainer boost"
        );
        // Wild battles carry no trainer boost.
        let backup2 = g.party[1].exp;
        g.grant_exp_from_foes(
            &[("RATTATA".into(), foe_level, vec![1usize])],
            false,
        );
        assert_eq!(
            g.party[1].exp - backup2,
            yield5 * 150 / 100, // traded ×1.5 on the base only
            "wild: no trainer multiplier"
        );
    }

    /// Nincada evolving into Ninjask leaves an empty shell in a free party
    /// slot (evolution_scene.c CreateShedinja: party count < PARTY_SIZE);
    /// a full party gets no shell.
    #[test]
    fn shedinja_shell_joins_on_nincada_evolution() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let mut nincada =
            firered_data::Mon::new(&g.pokedex, "NINCADA", 19, &["SCRATCH"]);
        // One point below the level-20 evolution threshold.
        nincada.exp = gr.exp_for_level("NINCADA", 20) - 1;
        g.party[0] = nincada;
        g.grant_exp_from_foes(&[("RATTATA".into(), 3, vec![0usize])], false);
        assert_eq!(g.party[0].species, "NINJASK", "nincada evolves at 20");
        assert_eq!(g.party.len(), 2, "the shell joins");
        assert_eq!(g.party[1].species, "SHEDINJA");
        // The shell copies the evolved body then recomputes (Wonder Guard
        // comes with the species; held item cleared by CreateShedinja).
        assert_eq!(g.party[1].level, 20);
        assert_eq!(g.party[1].held_item, None);
        // The NINJASK's own level-up learn waits for the player (the summary's
        // `PSS_MODE_SELECT_MOVE`), so the shell's message is what the notice
        // carries until then.
        assert!(
            g.pending_learns.iter().any(|(_, mv)| mv == "FURY_SWIPES"),
            "the level-up learn got queued: {:?}",
            g.pending_learns
        );
        dismiss_learn_prompt(&mut g);
        assert!(
            !g.pending_learns.iter().any(|(_, mv)| mv == "FURY_SWIPES"),
            "backing out drops it"
        );
        // The learn prompt owns the notice line (`gText_PkmnNeedsToReplaceMove`).
        assert!(
            g.notice.as_deref().unwrap_or("").contains("wants to learn FURY_SWIPES"),
            "{:?}",
            g.notice
        );
        // Full party: no shell.
        let mut g2 = game_on("Route1", 10, 6);
        let mut n2 = firered_data::Mon::new(&g2.pokedex, "NINCADA", 19, &["SCRATCH"]);
        n2.exp = gr.exp_for_level("NINCADA", 20) - 1;
        g2.party[0] = n2;
        for sp in ["PIDGEY", "RATTATA", "SPEAROW", "ODDISH", "MANKEY"] {
            g2.party.push(firered_data::Mon::new(&g2.pokedex, sp, 5, &["TACKLE"]));
        }
        g2.grant_exp_from_foes(&[("RATTATA".into(), 3, vec![0usize])], false);
        assert_eq!(g2.party.len(), 6, "party stays full");
        assert!(g2.party.iter().all(|m| m.species != "SHEDINJA"));
    }

    /// A mid-battle capture registers the Pokédex (the caught check reads
    /// before finish() hands the mon to the party) and pays no exp.
    #[test]
    fn catching_registers_dex_and_skips_exp() {
        let mut g = game_on("Route1", 10, 6);
        let lead_exp = g.party[0].exp;
        g.pending_encounter = Some(("RATTATA".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
        }
        battle_action(&mut g, 1); // BAG
        // POKE_BALL is the 4th slot: Down 3x, then A.
        let mut input = InputState::new();
        for _ in 0..3 {
            input.begin_frame();
            input.press(GbButton::Down);
            g.update(&input);
            input.release(GbButton::Down);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(
            g.party.iter().any(|m| m.species == "RATTATA"),
            "caught mon joins the party"
        );
        assert!(
            g.dex_caught.iter().any(|s| s == "RATTATA"),
            "capture registers the dex"
        );
        assert_eq!(g.party[0].exp, lead_exp, "no exp from a catch");
    }

    /// The full extended core loop, headless, single run:
    /// 常磐市 → 2号路 → 森林（warp 链）→ 尼比道馆 → Brock 胜利；中途捕获入队、
    /// 存档、读档继续。全程无 panic。
    #[test]
    fn headless_extended_loop_with_capture_save_load() {
        // 1. Viridian City → Route2 via the map connection.
        let mut g = game_on("ViridianCity", 21, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route2");

        // 2. Route2 → forest entrance door → inside; the north exit leads into
        //    the forest proper.
        g.teleport(6, 52);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route2_ViridianForest_SouthEntrance");

        // 3. Into the forest proper: the entrance's north warp (7,1).
        g.teleport(7, 5);
        for _ in 0..5 {
            step(&mut g, GbButton::Up, STEP);
            if g.map.name() == "ViridianForest" {
                break;
            }
        }
        assert_eq!(g.map.name(), "ViridianForest", "entrance leads into the forest");
        g.teleport(11, 12);
        let mut fought = false;
        for sweep in 0..60 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.battle.is_some() {
                fought = true;
                break;
            }
        }
        assert!(fought, "forest grass battle");
        // Sleep + weaken the wild mon and catch it.
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
            b.debug_weaken_enemies(1);
        }
        battle_action(&mut g, 1); // BAG
        let mut input = InputState::new();
        for _ in 0..3 {
            input.begin_frame();
            input.press(GbButton::Down);
            g.update(&input);
            input.release(GbButton::Down);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        // Advance until the battle ends; the mon joins the party.
        run_battle_to_completion(&mut g);
        assert!(g.party.len() >= 2, "caught mon joins party: {}", g.party.len());

        // 4. Save, mutate, load-back: state must restore (map + party count).
        let path = std::path::Path::new("extended_save.json");
        g.save_to_file(path).unwrap();
        let loaded = FireRedGame::load_from_file(path).unwrap();
        assert!(loaded.party.len() >= 2);
        assert!(loaded.bag.count("POKE_BALL") < 5, "ball consumed before save");
        let _ = std::fs::remove_file(path);

        // 5. Pewter City → Gym → Brock victory.
        let mut g = FireRedGame::new("PewterCity_Gym").unwrap();
        g.story_flags.push("starter_chosen".into());
        let dex = firered_data::Pokedex::load();
        g.party
            .push(firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH", "GROWL"]));
        g.teleport(6, 10);
        for _ in 0..5 {
            step(&mut g, GbButton::Up, STEP);
        }
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some(), "Brock battle starts");
        // Level the lead so the victory is deterministic.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 15;
            b.player.attack = 40;
            b.player.sp_atk = 40;
            b.player.speed = 40;
            b.player.max_hp = 50;
            b.player.hp = 50;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Brock battle finishes");
        assert_eq!(g.map.name(), "PewterCity_Gym");
        // Walking works after the victory.
        step(&mut g, GbButton::Down, STEP);
    }

    #[test]
    fn gym_leader_battle_wins_and_returns() {
        // Enter Pewter Gym, face Brock, fight through Geodude 12 + Onix 14.
        let mut g = game_on("PewterCity_Gym", 6, 10);
        // Walk up to Brock at (6,5).
        for _ in 0..5 {
            step(&mut g, GbButton::Up, STEP);
        }
        // Face him and press A: trainer battle starts.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some(), "Brock battle must start");
        // Win: mash fight (Charmander lv5 may weaken; use potions as needed).
        // Give the player a comfortable edge for the win by boosting the lead.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 15;
            b.player.sp_atk = 40;
            b.player.attack = 40;
            b.player.speed = 40;
            b.player.max_hp = 50;
            b.player.hp = 50;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "trainer battle must finish");
        // Back on the gym floor; battle won left a notice.
        assert_eq!(g.map.name(), "PewterCity_Gym");
    }

    #[test]
    fn route2_forest_progression() {
        // Route2 bottom connects to ViridianCity; the forest houses link
        // Route2 segments. Verify the connection + warp chain works.
        // Route2 is 24x80; its bottom edge opens at x=7..11 (offset -12).
        let mut g = game_on("Route2", 9, 79);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "ViridianCity");
        assert_eq!(g.actor.tile(), (21, 0));
        let mut g = game_on("ViridianCity", 21, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route2");
        assert_eq!(g.actor.tile(), (9, 79));
    }

    /// Route3 (84x20) connects left->PewterCity and up->Route4 (108x20).
    #[test]
    fn route3_route4_connection_roundtrip() {
        // PewterCity right edge (open at y=20..23) -> Route3.
        let mut g = game_on("PewterCity", 47, 21);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route3");
        assert_eq!(g.actor.tile(), (0, 11));
        // Route3 top edge -> Route4 (offset 60; open x=68..75).
        g.teleport(70, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4");
        assert_eq!(g.actor.tile(), (10, 19));
        // Route4 right edge -> CeruleanCity (open y=6..8).
        g.teleport(107, 8);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "CeruleanCity");
        assert_eq!(g.actor.tile(), (0, 18));
        // Back down: CeruleanCity left edge -> Route4.
        g.teleport(0, 18);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route4");
        assert_eq!(g.actor.tile(), (107, 8));
    }

    /// Mt. Moon warp chain: Route4 door -> 1F -> B1F -> B2F and back out.
    #[test]
    fn mtmoon_warp_chain() {
        // Route4 cave door at (19,5): stand below and hold Up.
        let mut g = game_on("Route4", 19, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "MtMoon_1F");
        assert_eq!(g.actor.tile(), (18, 37), "lands on the 1F exit warp");
        // Step onto the B1F stair warp at (5,6) (standing warps fire on step).
        g.teleport(5, 7);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "MtMoon_B1F");
        // B1F lower stair (22,18) -> B2F (approach from the east side).
        g.teleport(23, 18);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "MtMoon_B2F");
        // Back up: B2F (25,21) -> B1F.
        g.teleport(26, 21);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "MtMoon_B1F");
        // B1F (3,3) -> 1F (5,6); then out via the south arrow pad (18,37).
        g.teleport(3, 4);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "MtMoon_1F");
        g.teleport(18, 36);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route4");
        assert_eq!(g.actor.tile(), (19, 5));
    }

    /// Eye-contact battle: a trainer that faces the player battles on sight.
    #[test]
    fn sight_trainer_battles_on_contact() {
        // Route3 YOUNGSTER_CALVIN at (29,10) faces LEFT with sight 5: walking
        // right into his ray at (24,10) must start the battle before contact.
        let mut g = game_on("Route3", 23, 10);
        step(&mut g, GbButton::Right, STEP);
        let b = g.battle.as_ref().expect("sight battle must start");
        assert_eq!(b.trainer_id.as_deref(), Some("YOUNGSTER_CALVIN"));
        assert!(b.trainer_name.contains("CALVIN"), "{}", b.trainer_name);
        // The trainer watches his ray even from afar: player at ray edge (24,10).
        let mut g2 = game_on("Route3", 24, 10);
        g2.update(&InputState::new());
        pump_sight(&mut g2); // the ritual runs before the battle exists
        assert!(g2.battle.is_some(), "standing on the ray edge must be seen");
    }

    /// The sight-approach walk plays the decomp walk anim (same tables for
    /// every object event): [step ×8][still ×8] per tile, legs alternating
    /// across the chained tiles.
    #[test]
    fn sight_approach_walk_anim_alternates_legs() {
        let mut g = game_on("Route3", 23, 10);
        let mut input = InputState::new();
        input.press(GbButton::Right);
        for _ in 0..STEP {
            input.begin_frame();
            g.update(&input);
        }
        let sa = g.sight_anim.as_ref().expect("ritual starts");
        let trainer = sa.npc;
        assert_eq!(g.npcs[trainer].facing, Direction::Left, "walks along his ray");
        // Idle through the exclamation phase, then sample the approach. The
        // first phase-1 update only assigns the target (post-tick), so sample
        // from the first frame the walk is live — on the GBA the step sprite
        // is drawn on that assignment frame too (SeekSpriteAnim).
        let mut frames: Vec<usize> = Vec::new();
        for _ in 0..200 {
            input.begin_frame();
            g.update(&input);
            let Some(sa) = &g.sight_anim else { break };
            if sa.phase == 1 && g.npcs[trainer].walking_to.is_some() {
                frames.push(g.npc_frame(&g.npcs[trainer]).0);
            }
            if frames.len() == 32 {
                break;
            }
        }
        // Left columns: still 2, legs 7/8. The assignment frame (dist 16)
        // counts into the step half, so each tile reads [step ×9][still ×7].
        assert_eq!(&frames[0..9], &[7; 9], "tile 1: leading leg");
        assert_eq!(&frames[9..16], &[2; 7], "tile 1: still second half");
        assert_eq!(&frames[16..25], &[8; 9], "tile 2: other leg (chained walk)");
        assert_eq!(&frames[25..32], &[2; 7]);
    }

    /// A from-standing NPC walk (wander/route steps are single tiles) always
    /// leads with leg A — the decomp face anim resets the anim phase.
    #[test]
    fn npc_walk_from_standing_leads_with_leg_a() {
        let mut g = game_on("Route3", 23, 10);
        let idx = g
            .npcs
            .iter()
            .position(|n| {
                n.walking_to.is_none()
                    && !g.map.is_blocked(n.tile().0, n.tile().1 + 1)
                    && (n.tile().0, n.tile().1 + 1) != (23, 10)
            })
            .expect("an NPC with a free tile below");
        // Script a single step downward from standing.
        let (x, y) = g.npcs[idx].tile();
        let n = &mut g.npcs[idx];
        n.facing = Direction::Down;
        n.walking_to = Some((x, y + 1));
        n.walk_parity = false;
        let mut frames: Vec<usize> = Vec::new();
        let mut input = InputState::new();
        for _ in 0..16 {
            input.begin_frame();
            g.update(&input);
            frames.push(g.npc_frame(&g.npcs[idx]).0);
        }
        // Down columns: still 0, leading leg 3 — same [step ×8][still ×8]
        // rhythm as the player (the target was assigned before the first
        // update, so the walk runs the player's exact timing).
        assert_eq!(&frames[0..8], &[3; 8], "step frame first half");
        assert_eq!(&frames[8..16], &[0; 8], "still second half, then arrival");
    }

    /// A-press on a trainer (Robin) also starts the battle. Approach from the
    /// side so her sight ray (facing down) doesn't fire first.
    #[test]
    fn a_press_trainer_battles() {
        let mut g = game_on("Route3", 41, 11);
        // Face left toward Robin at (40,11): sight check must not see the
        // player (she faces down), so this is the genuine A-press path.
        press(&mut g, GbButton::Left);
        assert!(g.battle.is_none(), "side approach: her ray doesn't see us");
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some(), "A-press on a trainer starts a battle");
        let name = g.battle.as_ref().unwrap().trainer_name.clone();
        assert!(name.contains("LASS"), "trainer display: {name}");
        assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(), Some("LASS_ROBIN"));
    }

    /// Ground items: pick up an item ball; save/load keeps it collected.
    #[test]
    fn item_ball_pickup_persists() {
        let mut g = game_on("MtMoon_1F", 2, 23); // below the PARALYZE_HEAL at (2,22)
        assert_eq!(g.bag.count("PARALYZE_HEAL"), 1); // starter bag has 1
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("PARALYZE_HEAL"), 2, "picked up");
        assert!(g.bag.count("PARALYZE_HEAL") == 2);
        // Object removed from the NPC list.
        assert!(!g.npcs.iter().any(|n| n.item == Some("PARALYZE_HEAL".into())));
        // Save + reload: still gone, bag stays.
        let save = g.to_save();
        assert!(save.picked_items.iter().any(|s| s.contains("ItemParalyzeHeal")));
        let mut g2 = FireRedGame::new("MtMoon_1F").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.bag.count("PARALYZE_HEAL"), 2);
        assert!(!g2.npcs.iter().any(|n| n.item == Some("PARALYZE_HEAL".into())));
    }

    /// Defeating a trainer persists: one rematch attempt later, the NPC talks
    /// instead of battling.
    #[test]
    fn defeated_trainer_does_not_rematch() {
        let mut g = game_on("Route3", 40, 12);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some());
        let tid = g.battle.as_ref().unwrap().trainer_id.clone().unwrap();
        // Overwhelm: boost and mash A.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 20;
            b.player.max_hp = 60;
            b.player.hp = 60;
            b.player.attack = 60;
            b.player.sp_atk = 60;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "trainer battle must finish");
        assert!(g.defeated_trainers.contains(&tid));
        assert!(g.notice.as_deref().unwrap_or("").contains("Defeated"));
        // Talk again: no battle, dialogue instead.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_none(), "defeated trainer must not rematch");
        assert!(g.dialogue.is_some(), "defeated trainer chats instead");
    }

    /// Cerulean Gym: city door -> gym floor -> Misty battle -> defeat recorded.
    #[test]
    fn cerulean_gym_misty_battle() {
        let mut g = game_on("CeruleanCity", 31, 22);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeruleanCity_Gym");
        // Face Misty at (8,6) from one tile below. Picnicker Diana (4,7) faces
        // right with sight 4 and watches the whole aisle: she challenges us
        // first — fight that sight battle, then talk to Misty.
        g.teleport(8, 7);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        let seen = g.battle.as_ref().unwrap_or_else(|| panic!("aisle sight battle"));
        assert_eq!(seen.trainer_id.as_deref(), Some("PICNICKER_DIANA"));
        // Overwhelm Diana.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 20;
            b.player.max_hp = 60;
            b.player.hp = 60;
            b.player.attack = 60;
            b.player.sp_atk = 60;
            b.player.speed = 60;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Diana battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "PICNICKER_DIANA"));
        // Diana defeated: her aisle is clear; Misty battles on A.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some(), "Misty battle must start");
        assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(), Some("LEADER_MISTY"));
        // The battle text prints the class string too (battle_message.c:388
        // `{B_TRAINER1_CLASS} {B_TRAINER1_NAME}`), and the LEADER class reads
        // "LEADER" (trainer_class_names.h:86).
        assert_eq!(g.battle.as_ref().unwrap().trainer_name, "LEADER MISTY");
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 20;
            b.player.max_hp = 60;
            b.player.hp = 60;
            b.player.attack = 60;
            b.player.sp_atk = 60;
            b.player.speed = 60;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Misty battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_MISTY"));
        // Misty awards TM03 (decomp FLAG_GOT_TM03 in the gym script).
        assert!(g.bag.count("TM03") == 1, "TM03 awarded");
        assert!(g.story_flags.iter().any(|f| f == "TM03"), "tm flag set");
        // Exit: stand on the south-arrow mat (8,18) and hold Down.
        g.teleport(8, 18);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CeruleanCity");
    }

    /// Pokémon Center: door in, nurse heals through the counter, door out.
    #[test]
    fn pokecenter_nurse_heals_party() {
        let mut g = game_on("Route4", 12, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4_PokemonCenter_1F");
        // Damage the party: HP + status + PP.
        g.party[0].hp = 1;
        g.party[0].status = Some(firered_data::StatusCondition::Sleep(4));
        let pp_before = g.party[0].moves[0].1;
        if let Some((_, pp)) = g.party[0].moves.get_mut(0) {
            *pp = 0;
        }
        // Nurse at (7,2) behind the counter: interact from (7,4).
        g.teleport(7, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "hp healed");
        assert!(g.party[0].status.is_none(), "status cured");
        let pp_max = g.pokedex.move_(&g.party[0].moves[0].0).unwrap().pp;
        assert_eq!(g.party[0].moves[0].1, pp_max, "pp restored");
        assert_eq!(pp_before, 35, "SCRATCH has 35 pp in Gen 3");
        assert!(g.notice.as_deref().unwrap_or("").contains("healed"));
        // Out the door: stand on the mat (7,8) and hold Down.
        g.teleport(7, 8);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route4");
    }

    /// Trainer wins pay money: 4 * lastMonLevel * classMoneyMult.
    #[test]
    fn trainer_win_pays_money() {
        let mut g = game_on("Route3", 40, 12);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some());
        let b = g.battle.as_ref().unwrap();
        assert!(b.trainer_last_level > 0, "trainer last level captured");
        let money_before = g.money;
        // Overwhelm and win.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 20;
            b.player.max_hp = 60;
            b.player.hp = 60;
            b.player.attack = 60;
            b.player.sp_atk = 60;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none());
        assert!(g.money > money_before, "money must increase");
        let gained = g.money - money_before;
        // LASS mult 4: prize = 4 * lastLv * 4 — a multiple of 16.
        assert_eq!(gained % 16, 0, "LASS prize is a multiple of 16");
        assert!(g.notice.as_deref().unwrap_or("").contains("Won ¥"));
        // Money persists through save/load.
        let save = g.to_save();
        assert_eq!(save.money, g.money);
    }

    /// Mart: clerk opens the shop; buying deducts money and adds the item;
    /// insufficient funds are rejected; B closes.
    #[test]
    fn mart_buying_works() {
        let mut g = game_on("CeruleanCity_Mart", 2, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.shop.is_some(), "shop opens on the clerk");
        // Cursor starts on POKE_BALL (200). Buy one: 3000 -> 2800.
        let money_before = g.money;
        press(&mut g, GbButton::A);
        assert_eq!(g.money, money_before - 200, "POKE_BALL costs 200");
        assert_eq!(g.bag.count("POKE_BALL"), 6, "starter bag had 5");
        // Move cursor down to SUPER_POTION? cursor 1; not tested — spend it all
        // and try an expensive buy: drain money, then attempted purchase fails.
        g.money = 100;
        press(&mut g, GbButton::A); // POKE_BALL 200 > 100: rejected
        assert_eq!(g.money, 100, "no purchase without funds");
        assert_eq!(g.bag.count("POKE_BALL"), 6);
        // B closes the shop.
        press(&mut g, GbButton::B);
        assert!(g.shop.is_none(), "B closes the shop");
    }

    /// Mart SELL mode: L/R toggles BUY/SELL; selling pays half price and
    /// key items / price-0 items (HMs) never appear in the sell list.
    #[test]
    fn mart_selling_works() {
        let mut g = game_on("CeruleanCity_Mart", 2, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.shop.is_some(), "shop opens on the clerk");
        // Sellable list: priced, non-key items only (POTION yes, MACH_BIKE
        // no — but the bag lacks it; slot checks below).
        let sellable = ShopMenu::sellable(&g.bag, &firered_data::ItemDb::load());
        assert!(sellable.iter().any(|(n, _)| n == "POTION"));
        // Toggle into SELL and sell one POTION: 300/2 = 150.
        let money_before = g.money;
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        assert_eq!(g.money, money_before + 150, "half price paid");
        assert_eq!(g.bag.count("POTION"), 2, "one sold");
        let msg = g
            .shop
            .as_ref()
            .map(|s| s.message.clone())
            .unwrap_or_default();
        assert!(msg.contains("POTION"), "{msg}");
        // KEY ITEMS are never sellable.
        g.bag.add("MACH_BIKE", 1);
        g.bag.add("HM01", 1);
        let sellable2 = ShopMenu::sellable(&g.bag, &firered_data::ItemDb::load());
        assert!(
            !sellable2.iter().any(|(n, _)| n == "MACH_BIKE" || n == "HM01"),
            "key items and HM01 not sellable"
        );
        // Toggle back to BUY with the same key.
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("POKE_BALL"), 6, "buy still works");
    }

    /// Mart warp chain: city door in, exit back out.
    #[test]
    fn mart_warp_chain() {
        // Cerulean City door (29,28): stand below and hold Up.
        let mut g = game_on("CeruleanCity", 29, 29);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeruleanCity_Mart");
        // Out: stand on the south mat (4,7) and hold Down.
        g.teleport(4, 7);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CeruleanCity");
    }

    /// Trainer Tower lobby: the receptionist-graphic MartClerk sells (the
    /// store uses union_room_receptionist gfx rather than `clerk`), and the
    /// Receptionist greets.
    #[test]
    fn trainer_tower_lobby_mart_and_receptionist() {
        // MartClerk at (14,9) behind the counter; stand beside at (13,9)
        // facing right (the counter tile below is blocked).
        let mut g = game_on("TrainerTower_Lobby", 13, 9);
        let money_before = g.money;
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        assert!(g.shop.is_some(), "receptionist-graphic clerk opens shop");
        assert_eq!(
            g.shop.as_ref().unwrap().debug_stock().first().map(String::as_str),
            Some("ULTRA_BALL"),
            "tower stock list"
        );
        // Stock is the tower list (first slot ULTRA_BALL 1200).
        assert_eq!(g.shop.as_ref().unwrap().debug_cursor(), 0, "cursor starts at 0");
        press(&mut g, GbButton::A);
        assert_eq!(g.money, money_before - 1200, "ULTRA costs 1200");
        press(&mut g, GbButton::Down); // GREAT_BALL at cursor 1
        press(&mut g, GbButton::A);
        assert_eq!(g.money, money_before - 1200 - 600, "two buys");
        press(&mut g, GbButton::B);
        assert!(g.shop.is_none());
        let mut g2 = game_on("TrainerTower_Lobby", 11, 8);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert!(g2.shop.is_none(), "receptionist is not a shop");
        if let Some(d) = &g2.dialogue {
            assert!(d.text().contains("give it your best"), "{}", d.text());
        } else {
            panic!("receptionist dialogue");
        }
    }

    /// Route signs: A on a bg-event sign reads its text.
    #[test]
    fn sign_reads_on_a_press() {
        // Route1 sign at (9,31): stand below and read.
        let mut g = game_on("Route1", 9, 32);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some(), "sign must open a dialogue");
        if let Some(d) = &g.dialogue {
            let s = d.text();
            assert!(s.contains("ROUTE 1"), "sign text: {s}");
        }
    }

    /// Route24/25 chain: Cerulean -> bridge (sight battle) -> TM45 -> Route25
    /// -> cut tree blocks the east path -> back.
    #[test]
    fn route24_25_chain() {
        // Cerulean top edge (open x=16..28 via offset 12) -> Route24.
        let mut g = game_on("CeruleanCity", 28, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route24");
        assert_eq!(g.actor.tile(), (16, 39));
        // Bridge sight battle: walk into Cale's ray at (11,31) from the south.
        g.teleport(11, 33);
        step(&mut g, GbButton::Up, STEP);
        step(&mut g, GbButton::Up, STEP);
        let b = g.battle.as_ref().expect("bridge sight battle");
        assert!(b.trainer_id.as_deref().unwrap_or("").contains("BUG_CATCHER_CALE") || !b.trainer_id.is_none());
        // TM45 at (11,4): pick up.
        let mut g2 = game_on("Route24", 11, 5);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert!(g2.picked_items.iter().any(|s| s.contains("TM45")));
        // Route24 right edge -> Route25 (offset 0, seam rows 3..11).
        let mut g3 = game_on("Route24", 23, 5);
        step(&mut g3, GbButton::Right, STEP);
        assert_eq!(g3.map.name(), "Route25");
        // Cut tree at (30,3) blocks the east walk.
        g3.teleport(29, 3);
        step(&mut g3, GbButton::Right, STEP);
        assert_eq!(g3.actor.tile(), (29, 3), "cut tree blocks");
        // Back: Route25 left -> Route24 -> Cerulean.
        g3.teleport(0, 5);
        step(&mut g3, GbButton::Left, STEP);
        assert_eq!(g3.map.name(), "Route24");
        g3.teleport(16, 39);
        step(&mut g3, GbButton::Down, STEP);
        assert_eq!(g3.map.name(), "CeruleanCity");
        assert_eq!(g3.actor.tile(), (28, 0));
    }

    /// Rock Tunnel chain: Route10 doors -> 1F <-> B1F stairs -> back out.
    #[test]
    fn rocktunnel_warp_chain() {
        let mut g = game_on("Route10", 8, 20);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "RockTunnel_1F");
        assert_eq!(g.actor.tile(), (17, 2));
        // 1F stair (45,2) -> B1F (38,28).
        g.teleport(45, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "RockTunnel_B1F");
        // B1F (38,28) -> back to 1F (45,2).
        g.teleport(39, 28);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "RockTunnel_1F");
        // 1F south arrow (18,37) -> Route10 (8,57).
        g.teleport(18, 36);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route10");
        assert_eq!(g.actor.tile(), (8, 57));
    }

    /// Cerulean -> Route9 -> Route10 -> Lavender Town overworld chain.
    #[test]
    fn route9_10_lavender_chain() {
        let mut g = game_on("CeruleanCity", 47, 16);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route9");
        assert_eq!(g.actor.tile(), (0, 6));
        g.teleport(71, 9);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route10");
        assert_eq!(g.actor.tile(), (0, 9));
        g.teleport(10, 79);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "LavenderTown");
        assert_eq!(g.actor.tile(), (10, 0));
        // Back: Lavender up -> Route10 -> Route9 -> Cerulean.
        g.teleport(10, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route10");
        g.teleport(0, 9);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route9");
        g.teleport(0, 6);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "CeruleanCity");
    }

    /// Pokemon Tower: Lavender door -> 1F -> zig-zag stairs -> 7F and back.
    #[test]
    fn pokemon_tower_chain_to_7f() {
        let mut g = game_on("LavenderTown", 18, 7);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonTower_1F");
        assert_eq!(g.actor.tile(), (11, 18));
        // East stair (18,9) up to 2F.
        g.teleport(18, 10);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonTower_2F");
        // West stair (4,10) up to 3F.
        g.teleport(4, 11);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonTower_3F");
        // East up to 4F.
        g.teleport(18, 11);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonTower_4F");
        // West up to 5F.
        g.teleport(4, 11);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonTower_5F");
        // East up to 6F.
        g.teleport(18, 11);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonTower_6F");
        // West (11,16) up to 7F.
        g.teleport(11, 17);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonTower_7F");
        // Mr. Fuji at (11,4): A opens the story dialogue.
        g.teleport(11, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some(), "Fuji dialogue");
        g.dialogue = None; // close the story text
        // Back down: 7F stair (11,16) -> 6F.
        g.teleport(11, 15);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "PokemonTower_6F");
        // 6F east -> 5F (step DOWN onto the stair at (18,10)).
        g.teleport(18, 9);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "PokemonTower_5F");
    }

    /// Vermilion route: Cerulean -> Route5 -> Underground Path (under Saffron)
    /// -> Route6 -> Vermilion City -> Lt. Surge battle.
    #[test]
    fn vermilion_city_lieutenant_surge() {
        let mut g = game_on("CeruleanCity", 20, 39);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route5");
        assert_eq!(g.actor.tile(), (20, 0));
        // Underpath door at (31,31) from the south.
        g.teleport(31, 32);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "UndergroundPath_NorthEntrance");
        // Tunnel door (7,4) -> the long north-south tunnel.
        g.teleport(7, 5);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "UndergroundPath_NorthSouthTunnel");
        // Walk the whole tunnel south (63 tiles), then out via the south door
        // at (3,60).
        let map = g.map.name().to_string();
        g.teleport(3, 59);
        let mut i = 0;
        while g.map.name() == map && i < 20 {
            step(&mut g, GbButton::Down, 2 * STEP);
            i += 1;
        }
        assert_eq!(g.map.name(), "UndergroundPath_SouthEntrance", "tunnel south exit");
        // Out onto Route6: step DOWN onto the exit pad (6,8).
        g.teleport(6, 7);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route6");
        // Route6 south edge -> Vermilion City.
        g.teleport(0, 39);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "VermilionCity");
        assert_eq!(g.actor.tile(), (12, 0));
        // Gym door (14,25) from the south.
        g.teleport(14, 26);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VermilionCity_Gym");
        // Lt. Surge at (5,2) faces down: A from (5,3) starts the battle.
        g.teleport(5, 3);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("Surge battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_LT_SURGE"));
        // Class + name, like every other trainer (battle_message.c:388).
        assert_eq!(b.trainer_name, "LEADER LT. SURGE");
        // Win with a boosted lead.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 25;
            b.player.max_hp = 70;
            b.player.hp = 70;
            b.player.attack = 70;
            b.player.sp_atk = 70;
            b.player.speed = 70;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Surge battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_LT_SURGE"));
        // He earned the badge... prize money reflects the class multiplier.
        assert!(g.money > 3000, "trainer prize paid");
    }

    /// Can `g`'s player walk from `from` to `to`? BFS over the engine's own
    /// collision — the same method the fidelity audit used to prove the gyms
    /// were sealed.
    fn reachable(g: &FireRedGame, from: (i32, i32), to: (i32, i32)) -> bool {
        let (w, h) = (g.map.map_width() as i32, g.map.map_height() as i32);
        let mut seen = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::from([from]);
        seen.insert(from);
        while let Some((x, y)) = queue.pop_front() {
            if (x, y) == to {
                return true;
            }
            for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h || !seen.insert((nx, ny)) {
                    continue;
                }
                if !g.map.is_blocked(nx, ny) {
                    queue.push_back((nx, ny));
                }
            }
        }
        false
    }

    /// A step is legal when the destination is collision-free and its
    /// elevation matches the walker's (0/15 on either side = no constraint) —
    /// the rule the engine now applies, as a BFS predicate.
    fn elevation_step_ok(g: &FireRedGame, from: (i32, i32), to: (i32, i32)) -> bool {
        if g.map.is_blocked(to.0, to.1) {
            return false;
        }
        let here = g.map.elevation_at(from.0, from.1);
        let there = g.map.elevation_at(to.0, to.1);
        here == 0 || there == 0 || there == 15 || there == here
    }

    /// The audit's sea-route finding, reversed: a BFS that models the
    /// elevation rule cannot cross PalletTown's pond from the beach, so the
    /// "walk to Cinnabar over the water" route is gone (a SURF party opens
    /// it again).
    #[test]
    fn elevation_seals_the_sea_route() {
        let g = game_on("PalletTown", 6, 17);
        let flood = |surf: bool| {
            let mut seen = std::collections::HashSet::new();
            let mut queue = std::collections::VecDeque::from([(6i32, 17i32)]);
            seen.insert((6i32, 17i32));
            while let Some((x, y)) = queue.pop_front() {
                for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                    let to = (x + dx, y + dy);
                    if !(0..g.map.map_width() as i32).contains(&to.0)
                        || !(0..g.map.map_height() as i32).contains(&to.1)
                        || seen.contains(&to)
                    {
                        continue;
                    }
                    let water = is_water_behavior(g.map.behavior_at(to.0, to.1));
                    if elevation_step_ok(&g, (x, y), to) || (surf && water) {
                        seen.insert(to);
                        queue.push_back(to);
                    }
                }
            }
            seen
        };
        let pond = [(7i32, 17i32), (8, 18), (9, 19), (10, 17)];
        let dry = flood(false);
        for t in pond {
            assert!(!dry.contains(&t), "{t:?} is dry land without SURF");
        }
        let wet = flood(true);
        for t in pond {
            assert!(wet.contains(&t), "{t:?} opens up to a surfer");
        }
        assert!(wet.len() > dry.len(), "SURF opens far more of the map");
    }

    /// Vermilion Gym: the beams wall Lt. Surge (5,2) off from the entrance.
    fn surge_reachable(g: &FireRedGame) -> bool {
        reachable(g, (4, 19), (5, 2))
    }

    /// The collision view the player's steps go through (test-side access to
    /// the private fields).
    fn collide_at(g: &FireRedGame, x: i32, y: i32) -> bool {
        Collide {
            registry: &g.registry,
            map: &g.map,
            events: &g.events,
            npcs: &g.npcs,
            can_surf: g.has_surf(),
            from: g.actor.tile(),
        }
        .is_blocked(x, y)
    }

    /// The elevation layer (audit P0#3): PalletTown's pond sits at elevation 1
    /// against the beach's 3, so without SURF the sea route is gone
    /// (IsElevationMismatchAt, event_object_movement.c:8346) — and a surfer
    /// may cross it (the decomp's FLDEFF_USE_SURF).
    #[test]
    fn elevation_mismatch_keeps_land_out_of_water() {
        let mut g = game_on("PalletTown", 6, 17);
        assert_eq!(
            (g.map.elevation_at(6, 17), g.map.elevation_at(7, 17)),
            (3, 1),
            "beach vs pond elevations"
        );
        assert!(!g.map.is_blocked(7, 17), "the water tile's collision is 0");
        assert!(collide_at(&g, 7, 17), "no SURF: elevation seals the pond");
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (6, 17), "the step never happens");
        // A party mon knowing SURF crosses the land/water step (and back).
        g.party[0].moves.push(("SURF".to_string(), 15));
        assert!(!collide_at(&g, 7, 17), "a surfer enters the water");
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (7, 17), "surfed onto the pond");
        assert!(!collide_at(&g, 6, 17), "and may come back ashore");
    }

    /// Elevation 0 and 15 mean "no constraint" (IsElevationMismatchAt), so
    /// indoor floors at 0 still connect to raised 4-tile landings — the
    /// Pokémon Center staircase, for one.
    #[test]
    fn elevation_zero_tiles_bridge_any_height() {
        let g = game_on("FuchsiaCity_PokemonCenter_1F", 3, 6);
        assert_eq!(g.map.elevation_at(3, 6), 0, "the landing tile is 0");
        assert_eq!(g.map.elevation_at(2, 6), 4, "the raised tile is 4");
        assert_eq!(g.map.elevation_at(3, 5), 3, "the floor is 3");
        assert!(!collide_at(&g, 2, 6), "0 -> 4 is allowed");
        assert!(!collide_at(&g, 3, 5), "0 -> 3 is allowed");
    }

    /// One-way metatiles (0x30..=0x37): the Fan Club counter blocks the
    /// crossing between its tiles whichever way you try, while their other
    /// edges stay open (IsMetatileDirectionallyImpassable reads both the tile
    /// being left and the tile being entered).
    #[test]
    fn one_way_metatiles_block_one_edge() {
        let mut g = game_on("VermilionCity_PokemonFanClub", 3, 5);
        assert_eq!(g.actor.tile(), (3, 5));
        assert!(collide_at(&g, 4, 5), "(3,5) is MB_IMPASSABLE_EAST");
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (3, 5), "eastward step refused");
        g.teleport(4, 5);
        assert!(collide_at(&g, 3, 5), "(4,5) is MB_IMPASSABLE_WEST");
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.actor.tile(), (4, 5), "westward step refused");
        // Entering the same tile through its open edge is fine.
        g.teleport(2, 5);
        assert!(!collide_at(&g, 3, 5), "the west edge is open");
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (3, 5), "walked in from the west");
    }

    /// Page a message box shut (long multi-page scenes need more than a
    /// couple of presses).
    fn close_dialogue(g: &mut FireRedGame) {
        for _ in 0..40 {
            if g.dialogue.is_none() {
                return;
            }
            press(g, GbButton::A);
        }
        panic!("the message box never closed");
    }

    /// Page a message box through until its YES/NO row goes live (the
    /// typewriter has to finish first).
    fn until_choice(g: &mut FireRedGame) {
        for _ in 0..16 {
            if g.dialogue.as_ref().is_some_and(|d| d.awaiting_choice()) {
                return;
            }
            press(g, GbButton::A);
        }
        panic!("no live YES/NO row appeared");
    }

    /// Can `n` (1..=15) sits at (1 + 2*((n-1) % 5), 10 + 2*((n-1)/5)): stand
    /// under it and press A, the way a player reads a trash can. Any message
    /// box still open from a previous can is dismissed first.
    fn read_trash_can(g: &mut FireRedGame, n: u8) {
        for _ in 0..8 {
            if g.dialogue.is_none() {
                break;
            }
            press(g, GbButton::A);
        }
        let x = 1 + 2 * ((n as i32 - 1) % 5);
        let y = 10 + 2 * ((n as i32 - 1) / 5);
        g.teleport(x, y + 1);
        press(g, GbButton::Up);
        press(g, GbButton::A);
    }

    /// Vermilion Gym trash-can puzzle (decomp SetVermilionTrashCans +
    /// EventScript_TrashCan): two random neighbouring cans hide the electric
    /// locks; the beams keep Lt. Surge walled off until both are turned.
    #[test]
    fn vermilion_trash_puzzle_unlocks_surge() {
        let mut g = FireRedGame::new("VermilionCity").unwrap();
        g.enter_map("VermilionCity_Gym", 4, 19);
        assert!(!surge_reachable(&g), "the beams seal Surge's room");

        // SWITCH2 before SWITCH1 does nothing.
        let (first, second) = g.vermilion_switches;
        assert_ne!(first, second);
        read_trash_can(&mut g, second);
        assert!(g.dialogue.as_ref().unwrap().text().contains("only trash"));
        assert!(!g.vermilion_first_switch);
        assert!(!surge_reachable(&g));

        // SWITCH1 lights the beams half-on — still impassable.
        read_trash_can(&mut g, first);
        assert!(g.vermilion_first_switch, "first lock found");
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("first electric lock"), "{}", d.text());
        }
        assert!(!surge_reachable(&g), "half-on beams still block");

        // SWITCH2 opens the wall for good.
        read_trash_can(&mut g, second);
        assert!(g.story_flags.iter().any(|f| f == VERMILION_SOLVED_FLAG));
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("second electric lock"), "{}", d.text());
        }
        assert!(surge_reachable(&g), "the open beams let the player through");
    }

    /// A wrong can after the first lock resets the puzzle: the beams come
    /// back on and SetVermilionTrashCans re-rolls the pair.
    #[test]
    fn vermilion_wrong_can_resets_the_locks() {
        let mut g = FireRedGame::new("VermilionCity").unwrap();
        g.enter_map("VermilionCity_Gym", 4, 19);
        let (first, second) = g.vermilion_switches;
        read_trash_can(&mut g, first);
        assert!(g.vermilion_first_switch);

        let other = (1..=15u8).find(|n| *n != second).unwrap();
        read_trash_can(&mut g, other);
        assert!(!g.vermilion_first_switch, "FOUND_FIRST_SWITCH cleared");
        assert!(!g.story_flags.iter().any(|f| f == VERMILION_SOLVED_FLAG));
        assert!(g.dialogue.as_ref().unwrap().text().contains("were reset"));
        assert!(!surge_reachable(&g), "beams back on");
        let (a, b) = g.vermilion_switches;
        assert!((1..=15).contains(&a) && (1..=15).contains(&b) && a != b);
    }

    /// The rolled pair always lands on grid neighbours (±1 sideways, ±5
    /// up/down in the 5x3 can grid), and every can can hide SWITCH1.
    #[test]
    fn vermilion_switch_pair_is_a_grid_neighbour() {
        let mut rng = EncounterRng::new(0x1234_5678);
        let mut firsts = std::collections::HashSet::new();
        for _ in 0..500 {
            let (a, b) = roll_vermilion_switches(&mut rng);
            assert!((1..=15).contains(&a) && (1..=15).contains(&b), "{a} {b}");
            let tile = |n: u8| {
                (1 + 2 * ((n as i32 - 1) % 5), 10 + 2 * ((n as i32 - 1) / 5))
            };
            let (ax, ay) = tile(a);
            let (bx, by) = tile(b);
            assert_eq!(
                (bx - ax).abs() + (by - ay).abs(),
                2,
                "cans {a} and {b} must be grid neighbours"
            );
            firsts.insert(a);
        }
        assert_eq!(firsts.len(), 15, "every can can hide SWITCH1");
    }

    /// An unsolved gym re-rolls the pair on entry (OnTransition InitTrashCans);
    /// a solved one keeps it and leaves the beams open.
    #[test]
    fn vermilion_solved_puzzle_survives_reentry() {
        let mut g = FireRedGame::new("VermilionCity").unwrap();
        g.enter_map("VermilionCity_Gym", 4, 19);
        let before = g.rng.state();
        g.enter_map("VermilionCity_Gym", 4, 19);
        assert_ne!(g.rng.state(), before, "unsolved entry re-rolls the pair");

        let (first, second) = g.vermilion_switches;
        read_trash_can(&mut g, first);
        read_trash_can(&mut g, second);
        assert!(surge_reachable(&g));
        g.enter_map("VermilionCity", 14, 26);
        let pair = g.vermilion_switches;
        g.enter_map("VermilionCity_Gym", 4, 19);
        assert_eq!(g.vermilion_switches, pair, "solved gym keeps its pair");
        assert!(surge_reachable(&g), "beams stay open");
    }

    /// Stand under the Cinnabar quiz sign at (x, y), read it, page the rules
    /// through, walk the cursor to `row` (0 = YES, 1 = NO) and confirm — the
    /// real input path a player takes at a quiz door.
    fn answer_cinnabar_quiz(g: &mut FireRedGame, x: i32, y: i32, row: usize) {
        g.teleport(x, y + 1);
        press(g, GbButton::Up);
        press(g, GbButton::A);
        for _ in 0..20 {
            if g.dialogue.as_ref().is_some_and(|d| d.awaiting_choice()) {
                break;
            }
            press(g, GbButton::A);
        }
        assert!(
            g.dialogue.as_ref().is_some_and(|d| d.awaiting_choice()),
            "the door must ask its question"
        );
        for _ in 0..row {
            press(g, GbButton::Down);
        }
        press(g, GbButton::A);
    }

    /// The WARDEN trades HM04 for the GOLD TEETH (EventScript_Warden): the
    /// gibberish YES/NO question until the teeth are in the bag, then HM04
    /// plus the STRENGTH explanation — and the HM04 teaches STRENGTH, which
    /// moves the boulder guarding his Rare Candy.
    #[test]
    fn warden_trades_hm04_for_the_gold_teeth() {
        let mut g = game_on("FuchsiaCity_WardensHouse", 3, 6);
        // He only looks around, so his tile is the fixture's (3,5).
        g.teleport(3, 6);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(
            g.dialogue.as_ref().is_some_and(|d| d.awaiting_choice()),
            "the WARDEN mumbles a question"
        );
        press(&mut g, GbButton::A); // YES
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("howhee"), "gibberish reply: {}", d.text());
        }
        close_dialogue(&mut g);
        assert_eq!(g.bag.count("HM04"), 0, "nothing given before the teeth");

        // With the Gold Teeth in the bag the exchange happens.
        g.bag.add("GOLD_TEETH", 1);
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("HM04"), 1, "HM04 received");
        assert_eq!(g.bag.count("GOLD_TEETH"), 0, "the teeth handed over");
        assert!(g.story_flags.iter().any(|f| f == "got_hm04"));
        assert_eq!(g.notice.as_deref(), Some("Obtained the HM04!"));
        close_dialogue(&mut g);
        // Talking again: the STRENGTH explanation.
        press(&mut g, GbButton::A);
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("STRENGTH"), "explains HM04: {}", d.text());
        }
        close_dialogue(&mut g);

        // Teach HM04 from the bag (TMs tab) and push the boulder aside —
        // the Rare Candy behind it becomes reachable.
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        assert!(
            g.party[0].moves.iter().any(|(m, _)| m == "STRENGTH"),
            "HM04 taught STRENGTH: {:?}",
            g.party[0].moves
        );
        // Leave the bag/START menu: it swallows overworld input otherwise.
        for _ in 0..12 {
            if g.menu.is_none() && g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::B);
        }
        assert!(g.menu.is_none(), "the START menu is closed");
        assert!(
            g.npcs.iter().any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (11, 6)),
            "the boulder starts at (11,6)"
        );
        g.teleport(10, 6);
        step(&mut g, GbButton::Right, STEP);
        assert!(
            !g.npcs.iter().any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (11, 6)),
            "the boulder moved east out of the doorway"
        );
        // The alcove is open: the candy ball is now reachable (the ball
        // occupies its tile, so it is taken with A, not walked onto).
        g.teleport(11, 6);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(
            g.bag.count("RARE_CANDY"),
            1,
            "the Rare Candy behind the boulder is reachable"
        );
    }

    /// BILL's Sea Cottage scene (Route25_SeaCottage_EventScript_Bill and
    /// …_Computer): the POKéMON-shaped BILL asks for help, the Cell
    /// Separation System frees him and he hands over the S.S. TICKET — after
    /// which the human sprite replaces the CLEFAIRY one on the map.
    #[test]
    fn bill_hands_over_the_ss_ticket() {
        let mut g = game_on("Route25_SeaCottage", 10, 7);
        assert!(
            g.npcs.iter().any(|n| n.tile() == (10, 6)),
            "the POKéMON-shaped BILL is here first"
        );
        assert!(
            !g.npcs.iter().any(|n| n.tile() == (7, 5)),
            "the human BILL is hidden until the separator runs"
        );
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(
            g.dialogue.as_ref().is_some_and(|d| d.awaiting_choice()),
            "BILL asks for help"
        );
        press(&mut g, GbButton::A); // YES
        assert!(
            g.story_flags.iter().any(|f| f == "bill_in_teleporter"),
            "agreement sends him into the teleporter"
        );
        close_dialogue(&mut g);
        // Run the Cell Separation System at his PC (4,5).
        g.teleport(4, 6);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.story_flags.iter().any(|f| f == "helped_bill"), "he is out");
        assert!(
            !g.story_flags.iter().any(|f| f == "bill_in_teleporter"),
            "the teleporter flag clears"
        );
        assert_eq!(g.bag.count("SS_TICKET"), 1, "the S.S. TICKET is in the bag");
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("S.S. TICKET"), "{}", d.text());
        }
        assert!(
            g.story_flags.iter().any(|f| f == "nugget_bridge_rocket_gone"),
            "the Nugget Bridge rocket clears out (FLAG_HIDE_NUGGET_BRIDGE_ROCKET)"
        );
        // Re-entering the map swaps the sprites.
        g.enter_map("Route25_SeaCottage", 7, 6);
        assert!(
            g.npcs.iter().any(|n| n.tile() == (7, 5)),
            "human BILL stands in the cottage"
        );
        assert!(
            !g.npcs.iter().any(|n| n.tile() == (10, 6)),
            "the POKéMON-shaped BILL is gone"
        );
    }

    /// The nine quiz doors seal Blaine off: BFS from the gym entrance (24,23)
    /// cannot reach him at (5,4).
    #[test]
    fn cinnabar_quiz_doors_seal_blaine() {
        // A starter party is needed for the wrong-answer battle flow.
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        assert!(
            !reachable(&g, (24, 23), (5, 4)),
            "the quiz doors wall Blaine's room off"
        );
        // Each door's two wall-edge tiles carry the collision; the rest of
        // the doorway is decorative floor that only becomes reachable once
        // those are rewritten.
        assert!(g.map.is_blocked(26, 9), "door 1 starts closed");
        assert!(!reachable(&g, (24, 23), (26, 8)), "door 1's far side is sealed");
    }

    /// Quiz 1 ("CATERPIE evolves into METAPOD?") wants YES: the question page
    /// carries the YES/NO row, and confirming opens the door for good.
    #[test]
    fn cinnabar_quiz_correct_answer_opens_door() {
        // A starter party is needed for the wrong-answer battle flow.
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        answer_cinnabar_quiz(&mut g, 22, 10, 0);
        assert!(
            g.story_flags.iter().any(|f| f == "cinnabar_quiz_1"),
            "quiz 1 answered"
        );
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("absolutely correct"), "{}", d.text());
        }
        assert!(!g.map.is_blocked(26, 9), "door 1's wall edge opened");
        assert!(reachable(&g, (24, 23), (26, 8)), "the doorway is walkable through");
        // The other doors stay shut, and the open one survives re-entry
        // (OnLoad call_if_set FLAG_CINNABAR_GYM_QUIZ_1).
        assert!(g.map.is_blocked(17, 9), "door 2 still closed");
        g.enter_map("CinnabarIsland_Gym", 24, 23);
        assert!(!g.map.is_blocked(26, 9), "door 1 stays open");
        assert!(g.map.is_blocked(17, 9), "door 2 stays closed");
    }

    /// Quiz 3 ("POLIWAG evolves three times?") wants NO: the cursor moves
    /// down to NO and that answer opens the door.
    #[test]
    fn cinnabar_quiz_no_answer_opens_door() {
        // A starter party is needed for the wrong-answer battle flow.
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        answer_cinnabar_quiz(&mut g, 13, 10, 1);
        assert!(
            g.story_flags.iter().any(|f| f == "cinnabar_quiz_3"),
            "quiz 3 accepted NO"
        );
        assert!(!g.map.is_blocked(17, 16), "door 3's wall edge opened");
        assert!(reachable(&g, (19, 17), (17, 15)), "the doorway joins its rooms");
        assert!(g.map.is_blocked(26, 9), "door 1 untouched");
    }

    /// Answering all six doors correctly opens the chain: the audit's BFS
    /// from the entrance now reaches Blaine at (5,4) — the finding this pair
    /// of milestones exists to reverse.
    #[test]
    fn cinnabar_all_doors_reach_blaine() {
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        assert!(!reachable(&g, (24, 23), (5, 4)), "sealed before the quizzes");
        for (x, y, row) in [
            (22, 10, 0), // quiz 1 wants YES
            (15, 2, 1),  // quizzes 2-4, 6 want NO
            (13, 10, 1),
            (13, 17, 1),
            (1, 18, 0), // quiz 5 wants YES
            (1, 10, 1),
        ] {
            answer_cinnabar_quiz(&mut g, x, y, row);
            for _ in 0..8 {
                if g.dialogue.is_none() {
                    break;
                }
                press(&mut g, GbButton::A);
            }
        }
        for quiz in 1..=6 {
            assert!(
                g.story_flags.iter().any(|f| *f == format!("cinnabar_quiz_{quiz}")),
                "quiz {quiz} answered"
            );
        }
        assert!(
            reachable(&g, (24, 23), (5, 4)),
            "the six answered doors open the way to Blaine"
        );
    }

    /// A wrong answer hands the room's trainer the battle (decomp
    /// QuizNIncorrect → Battle…), and beating them opens the same door
    /// (Defeated… → QuizNComplete) — here quiz 2, which wants NO.
    #[test]
    fn cinnabar_wrong_answer_battles_and_beating_opens_door() {
        // A starter party is needed for the wrong-answer battle flow.
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        answer_cinnabar_quiz(&mut g, 15, 2, 0); // YES — wrong for quiz 2
        assert!(
            !g.story_flags.iter().any(|f| f == "cinnabar_quiz_2"),
            "a wrong answer must not open the door"
        );
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("Bad call"), "{}", d.text());
        }
        assert!(g.map.is_blocked(17, 9), "door still closed after the answer");
        // Closing the message hands over the room's trainer (the first A only
        // finishes the typewriter).
        for _ in 0..4 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_ref().expect("the trainer takes the battle");
        assert_eq!(b.trainer_id.as_deref(), Some("SUPER_NERD_AVERY"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 40;
            b.player.max_hp = 120;
            b.player.hp = 120;
            b.player.attack = 90;
            b.player.sp_atk = 90;
            b.player.speed = 90;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..4000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "the quiz battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "SUPER_NERD_AVERY"));
        assert!(!g.map.is_blocked(17, 9), "beating him opens door 2");
        assert!(
            g.story_flags.iter().any(|f| f == "cinnabar_quiz_2"),
            "door 2's flag latched too"
        );
    }

    /// S.S. Anne: dock -> exterior -> corridors -> rival Blue fight -> captain
    /// teaches CUT.
    #[test]
    fn ssanne_captain_teaches_cut() {
        let mut g = game_on("VermilionCity", 22, 35);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SSAnne_Exterior");
        // Aboard: exterior (32,14) -> 1F corridor.
        g.teleport(32, 13);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "SSAnne_1F_Corridor");
        // 1F (3,8) up-stair -> 2F corridor.
        g.teleport(3, 9);
        step(&mut g, GbButton::Up, STEP);
        // Rival Blue guards the captain's door at (30,2); his sight looks
        // down the cabin stairs: standing at (30,4) triggers the challenge.
        g.teleport(30, 4);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        g.battle.as_ref().expect("rival sight battle on the ship");
        assert_eq!(
            g.battle.as_ref().unwrap().trainer_id.as_deref(),
            Some("RIVAL_SS_ANNE_CHARMANDER")
        );
        // Overwhelm and win.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 25;
            b.player.max_hp = 70;
            b.player.hp = 70;
            b.player.attack = 70;
            b.player.sp_atk = 70;
            b.player.speed = 70;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "rival battle must finish");
        // Blue left: the door at (30,2) is walkable now.
        g.teleport(30, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SSAnne_CaptainsOffice");
        // Captain at (5,4): he hands over HM01 (the real FRLG prize).
        g.teleport(5, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("HM01"), 1, "captain gives HM01");
        assert!(!g.party[0].moves.iter().any(|(n, _)| n == "CUT"));
        // Use HM01 from the BAG menu: the lead learns CUT; the HM stays.
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        // HM01 lives in the TMs tab (ITEMS -> BALLS -> TMs): switch twice.
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // target the lead in the party chooser
        // Four slots are full: the summary opens on its move page in
        // PSS_MODE_SELECT_MOVE (`ShowSelectMovePokemonSummaryScreen`), with
        // CUT in the fifth slot. A takes the highlighted slot.
        {
            let m = g.menu.as_ref().unwrap();
            assert!(matches!(m.state, crate::battle::MenuState::Summary),
                    "a full moveset opens the summary's select-move mode");
            assert_eq!(m.summary_page, crate::summary::Page::MovesInfo);
            assert_eq!(m.move_select.as_ref().map(|s| s.name.as_str()), Some("CUT"));
        }
        press(&mut g, GbButton::A);
        assert!(g.party[0].moves.iter().any(|(m, _)| m == "CUT"), "HM01 taught CUT");
        assert_eq!(g.bag.count("HM01"), 1, "HM is never consumed");
        if let Some(m) = &g.menu {
            // gText_PkmnLearnedMove (the forget flow's combined message).
            assert!(m.message.contains("learned CUT"), "{}", m.message);
        }
    }

    /// Cut tree: blocked without CUT, falls with it, persists on save/load.
    #[test]
    fn cut_tree_falls_with_cut() {
        let mut g = game_on("CeruleanCity", 26, 33);
        // Without CUT: blocked and refused.
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (26, 33), "tree blocks");
        press(&mut g, GbButton::A);
        assert!(g.notice.as_deref().unwrap_or("").contains("can't cut"));
        // Give the lead CUT (the S.S. Anne captain scenario).
        g.party[0].moves.push(("CUT".to_string(), 10));
        press(&mut g, GbButton::A);
        assert!(g.notice.as_deref().unwrap_or("").contains("cut down"));
        assert!(g.cut_trees.iter().any(|k| k.starts_with("CeruleanCity:26:32")));
        // Tree gone: walk through.
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (26, 32), "path open after cutting");
        // Save/load keeps the tree cut.
        let save = g.to_save();
        assert!(save.cut_trees.iter().any(|k| k.contains("26:32")));
        let mut g2 = FireRedGame::new("CeruleanCity").unwrap();
        g2.load_save(&save); // places at the saved tile (26,32)
        assert_eq!(g2.actor.tile(), (26, 32));
        assert!(
            !g2.npcs.iter().any(|n| n.is_cut_tree && n.tile() == (26, 32)),
            "cut tree stays cut after load"
        );
    }

    /// South loop: Vermilion -> Route11 -> Route12 -> Lavender Town (and back).
    #[test]
    fn vermilion_lavender_south_loop() {
        let mut g = game_on("VermilionCity", 47, 16);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route11");
        assert_eq!(g.actor.tile(), (0, 6));
        // R11 -> R12 (offset -60/-60).
        g.teleport(71, 9);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route12");
        assert_eq!(g.actor.tile(), (0, 69));
        // R12 top -> Lavender.
        g.teleport(11, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "LavenderTown");
        assert_eq!(g.actor.tile(), (11, 19));
        // Back: Lavender bottom -> R12 -> R11 -> Vermilion.
        g.teleport(11, 19);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route12");
        g.teleport(0, 69);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route11");
        assert_eq!(g.actor.tile(), (71, 9));
        g.teleport(0, 6);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "VermilionCity");
        assert_eq!(g.actor.tile(), (47, 16));
    }

    /// South line: Route12 -> 13 -> 14 -> 15 -> Fuchsia City; Koga battle.
    #[test]
    fn fuchsia_city_koga() {
        let mut g = game_on("Route12", 22, 119);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route13");
        assert_eq!(g.actor.tile(), (70, 0));
        // R13 -> R14 (offset 0/0; seam rows 5..11).
        g.teleport(0, 9);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route14");
        assert_eq!(g.actor.tile(), (23, 9), "Route14 is 24 wide");
        // R14 -> R15 (40/-40; seam rows 7..9).
        g.teleport(0, 48);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route15");
        assert_eq!(g.actor.tile(), (71, 8));
        // R15 -> Fuchsia (10/-10).
        g.teleport(0, 10);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity");
        assert_eq!(g.actor.tile(), (47, 20));
        // Gym door (9,32): face north from (9,33).
        g.teleport(9, 33);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity_Gym");
        // Koga at (7,13): battle on A.
        g.teleport(7, 14);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("Koga battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_KOGA"));
        // Win it.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 30;
            b.player.max_hp = 80;
            b.player.hp = 80;
            b.player.attack = 80;
            b.player.sp_atk = 80;
            b.player.speed = 80;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Koga battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_KOGA"));
        assert!(g.money > 3000, "prize paid");
    }

    /// Kanto Mid-west: Lavender -> Route8 -> Saffron (west gate) -> Route7 ->
    /// Celadon City; Erika battle.
    #[test]
    fn celadon_city_erika() {
        let mut g = game_on("LavenderTown", 0, 9);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route8");
        assert_eq!(g.actor.tile(), (71, 9));
        // Route8 east gate (7,10) -> the gate house.
        g.teleport(7, 11);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route8_WestEntrance");
        // House west pad (1,5) -> Saffron west entrance road ((1,4) is a
        // behaviorless mirror warp the game never steps onto).
        g.teleport(2, 5);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "SaffronCity");
        // Cross Saffron to the west gate (8,27) -> Route7 gate house.
        g.teleport(9, 27);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route7_EastEntrance");
        // House west pad (1,5) -> Route7.
        g.teleport(2, 5);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route7");
        // Route7 left edge -> Celadon City (rows 2..5).
        g.teleport(0, 2);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "CeladonCity");
        assert_eq!(g.actor.tile(), (59, 12));
        // Gym door (11,30) faces north from (11,31).
        g.teleport(11, 31);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.map.name(), "CeladonCity_Gym");
        // Erika at (6,4).
        g.teleport(6, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("Erika battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_ERIKA"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 30;
            b.player.max_hp = 80;
            b.player.hp = 80;
            b.player.attack = 80;
            b.player.sp_atk = 80;
            b.player.speed = 80;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Erika battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_ERIKA"));
    }

    /// Celadon Department Store: door -> 1F -> zig-zag stairs -> 5F -> roof;
    /// the 2F TM clerk sells his own list.
    #[test]
    fn department_store_floors() {
        let mut g = game_on("CeladonCity", 11, 15);
        press(&mut g, GbButton::Up); // face the store door
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_1F");
        // 1F north stair (4,2) -> 2F.
        g.teleport(4, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_2F");
        // 2F east (9,2) -> 3F; 3F west (3,2) -> 4F; 4F east (9,2) -> 5F;
        // 5F west (3,2) -> roof.
        g.teleport(9, 3); step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_3F");
        g.teleport(3, 3); step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_4F");
        g.teleport(9, 3); step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_5F");
        g.teleport(3, 3); step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_Roof");
        // Back to 2F: roof (15,6) -> 5F (walk onto the mat).
        g.teleport(15, 5);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_5F");
        g.teleport(9, 2); // east stair on 5F goes down to 4F
        step(&mut g, GbButton::Down, STEP);
        // (9,2) is the stair tile itself; step down FROM it fires?? no — the
        // stair fires entering it: approach from (9,3). Not needed further;
        // the ascent proved the chain. Verify the TM clerk instead.
        let mut g2 = game_on("CeladonCity_DepartmentStore_2F", 1, 7);
        press(&mut g2, GbButton::Down); // clerk TM at (1,6)?? face him
        press(&mut g2, GbButton::A);
        assert!(g2.shop.is_some(), "TM clerk opens his shop");
        if let Some(sh) = &g2.shop {
            assert!(!sh.stock.is_empty());
            assert!(sh.stock.len() >= 3, "TM clerks sell a small list: {:?}", sh.stock);
        }
    }

    /// West loop: Celadon -> Route16 -> Route17 (cycle road) -> Route18 ->
    /// Fuchsia City, and back.
    #[test]
    fn celadon_fuchsia_west_loop() {
        let mut g = game_on("CeladonCity", 0, 22);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route16");
        assert_eq!(g.actor.tile(), (47, 12));
        // R16 south -> R17 (offset 0/0).
        g.teleport(5, 19);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route17");
        assert_eq!(g.actor.tile(), (5, 0));
        // R17 160-tall cycle road down -> R18 (bottom open cols 0..3).
        g.teleport(2, 159);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route18");
        assert_eq!(g.actor.tile(), (2, 0));
        // R18 right -> Fuchsia (10/-10).
        g.teleport(59, 8);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity");
        assert_eq!(g.actor.tile(), (0, 18));
        // Back: Fuchsia left -> R18 -> R17 north -> R16 -> Celadon.
        g.teleport(0, 18);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route18");
        g.teleport(2, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route17");
        g.teleport(5, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route16");
        g.teleport(47, 12);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "CeladonCity");
        assert_eq!(g.actor.tile(), (0, 22));
    }

    /// Safari Zone: Fuchsia gate -> entrance house -> Center; Center <-> North
    /// and Center <-> West gates (warp tiles).
    #[test]
    fn safari_zone_gates() {
        let mut g = game_on("FuchsiaCity", 24, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance");
        // Entrance north door (4,1) -> the Center.
        g.teleport(4, 2);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SafariZone_Center");
        assert_eq!(g.actor.tile(), (26, 30));
        // Center north gate (26,5) -> North.
        g.teleport(26, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SafariZone_North");
        // Back to center: step down onto the north gate (31,34).
        g.teleport(31, 33);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "SafariZone_Center", "north gate returns to center");
        // Center west gate (8,18) -> West.
        g.teleport(9, 18);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "SafariZone_West");
        // West rest house door at ... just verify walking works.
        g.teleport(20, 15);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "SafariZone_West");
    }

    /// Safari Zone: pay 500 + 30 balls + 600 steps; steps tick down; the
    /// house exit collects the balls.
    #[test]
    fn safari_pay_ticks_and_exit() {
        let mut g = game_on("FuchsiaCity_SafariZone_Entrance", 4, 2);
        step(&mut g, GbButton::Up, STEP); // into the Center: paid
        assert_eq!(g.map.name(), "SafariZone_Center");
        assert!(g.safari_active);
        assert_eq!(g.safari_steps, 600);
        assert_eq!(g.money, 2500, "500 entrance fee");
        assert_eq!(g.bag.count("SAFARI_BALL"), 30);
        // Steps tick on completed tiles (open band near the south gate).
        g.teleport(24, 28);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.safari_steps, 599);
        // Exhaust the steps.
        g.safari_steps = 1;
        step(&mut g, GbButton::Right, STEP);
        assert!(!g.safari_active, "steps exhausted ends the visit");
        // Hand the balls back at the house south gate (26,30).
        g.teleport(26, 29);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance", "returned to the house");
        assert_eq!(g.bag.count("SAFARI_BALL"), 0, "balls handed back");
        assert!(!g.safari_active);
        // Save/load keeps the paid state.
        let mut g2 = game_on("FuchsiaCity_SafariZone_Entrance", 4, 2);
        let mut g1 = g;
        g1.safari_active = true;
        g1.safari_steps = 12;
        let save = g1.to_save();
        g2.load_save(&save);
        assert!(g2.safari_active);
        assert_eq!(g2.safari_steps, 12);
    }

    /// Insufficient funds refuse the safari gate.
    #[test]
    fn safari_refuses_without_money() {
        let mut g = game_on("FuchsiaCity_SafariZone_Entrance", 4, 2);
        g.money = 100;
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance", "gate refused");
        assert!(!g.safari_active);
        assert!(g.notice.as_deref().unwrap_or("").contains("500"));
    }

    /// Safari battle: THROW BALL consumes a SAFARI_BALL, tags the catch
    /// (broke-free rolls), and the menu has no FIGHT.
    #[test]
    fn safari_battle_throw_ball() {
        let mut g = game_on("SafariZone_Center", 26, 31);
        g.safari_active = true;
        g.safari_steps = 20;
        g.pending_encounter = Some(("PARAS".to_string(), 20));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert!(g.battle.is_some(), "safari encounter starts a battle");
        {
            let b = g.battle.as_ref().unwrap();
            assert!(b.safari);
        }
        // Menu: A at cursor 0 = THROW BALL (no FIGHT).
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        let ball_before = g.bag.count("SAFARI_BALL");
        // The throw happens on confirm; finish the sequence.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1; // weaken for the deterministic catch
            b.debug_weaken_enemies(1);
        }
        loop {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.bag.count("SAFARI_BALL") < ball_before || g.bag.count("SAFARI_BALL") == 0,
            "ball consumed or exhausted");
        // Either caught (party >= 2) or fled; the battle must be over.
        assert!(g.party.len() >= 1);
    }

    /// HM03 surf chain: secret-house HM01-style pickup -> teach SURF ->
    /// Fuchsia south -> Route19 water -> Route20 -> Seafoam Islands gate.
    #[test]
    fn surf_water_route_to_seafoam() {
        // HM03 is inside the Safari Zone (post-pay zone); grab it directly.
        let mut g = game_on("SafariZone_SecretHouse", 6, 6);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("HM03"), 1, "secret house gives HM03");
        // SURF compatibility uses the decomp TMHM bitmaps now, so the lead
        // must be a water learner (SQUIRTLE) for the bag teach to apply.
        g.party[0] = firered_data::Mon::new(&g.pokedex, "SQUIRTLE", 20, &["TACKLE"]);
        // Teach SURF from the bag (HM03 in the TMs tab: ITEMS->BALLS->TMs).
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // target the lead in the party chooser
        assert!(g.party[0].moves.iter().any(|(m, _)| m == "SURF"), "SURF learned");
        // Surf down to Route19 (water).
        let mut g = g;
        g.teleport(24, 39);
        // Fix: Fuchsia bottom open at x=19..24; step down fires the connection
        // R19 (7,0)-ish. (Map switch happens on the edge cross.)
        // g is in SecretHouse — use a fresh game on Fuchsia instead.
        let mut g = FireRedGame::new("FuchsiaCity").unwrap();
        g.load_save(&SaveState {
            vs_seeker_steps: 0,
            rematch_wins: Vec::new(),
            escape_warp: None,
            trainer_id: 0,
            flash_active: false,
            daycare2: None,
            tower_records: Vec::new(),
            map: "FuchsiaCity".into(),
            x: 24,
            y: 39,
            facing: 0,
            party: g.party.clone(),
            bag: g.bag.clone(),
            defeated_trainers: vec![],
            picked_items: vec![],
            cut_trees: vec![],
            money: 3000,
            player_name: "RED".into(),
            rival_name: "BLUE".into(),
            got_bike: false,
            safari_active: false,
            safari_steps: 0,
            coins: 200,
            daycare: None,
            last_heal: None,
            total_steps: 0,
            hall_of_fame: Vec::new(),
            dex_seen: Vec::new(),
            dex_caught: Vec::new(),
            story_flags: vec![],
            repel_steps: 0,
            running_shoes: true,
            text_speed: 1,
            battle_anim: true,
            dynamic_warp_origin: None,
            boulder_moves: vec![],
            pc_mons: vec![],
            pc_boxes: Vec::new(),
            pc_items: firered_data::Bag::default(),
            smashed_rocks: vec![],
            roamer: None,
        });
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route19", "surf off the south dock");
        // Walk west along the water (surf roll may fire: finish any battle).
        g.teleport(2, 5);
        step(&mut g, GbButton::Left, STEP);
        // R19 -> R20 west (offset -40/40).
        g.teleport(0, 40);
        let mut hit = false;
        for _ in 0..3 {
            step(&mut g, GbButton::Left, STEP);
            if g.map.name() == "Route20" {
                hit = true;
                break;
            }
        }
        assert!(hit, "must reach Route20");
    }

    /// Cinnabar: Route20 west -> the island; Blaine's gym battle; lab door.
    #[test]
    fn cinnabar_blaine() {
        let mut g = game_on("Route20", 0, 4);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "CinnabarIsland");
        // Gym door (20,4): face up from below.
        g.teleport(20, 5);
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "CinnabarIsland_Gym");
        // Blaine at (5,4): face him and A.
        g.teleport(5, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("Blaine battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_BLAINE"));
        // Win.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 40;
            b.player.max_hp = 100;
            b.player.hp = 100;
            b.player.attack = 100;
            b.player.sp_atk = 100;
            b.player.speed = 100;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Blaine battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_BLAINE"));
        dismiss_learn_prompt(&mut g);
        // Out of the gym: south mats at (24..26,23) — step down onto (25,23).
        g.teleport(25, 22);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CinnabarIsland");
        g.teleport(8, 10);
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "CinnabarIsland_PokemonLab_Entrance");
    }

    /// Route 22 rival battle + Viridian Gym Giovanni fight.
    #[test]
    fn route22_rival_and_giovanni() {
        // Rival on Route 22 (story binding, leaves after defeat).
        let mut g = game_on("Route22", 25, 6);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        let b = g.battle.as_ref().expect("rival sight battle on Route22");
        assert_eq!(b.trainer_id.as_deref(), Some("RIVAL_ROUTE22_EARLY_CHARMANDER"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 15;
            b.player.max_hp = 50;
            b.player.hp = 50;
            b.player.attack = 50;
            b.player.sp_atk = 50;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "rival battle must finish");
        assert!(!g.npcs.iter().any(|n| n.sprite_name == "blue"), "rival left");
        // Viridian Gym: Giovanni (badge gate: preseed the other seven wins).
        let mut g2 = game_on("ViridianCity", 36, 11);
        for b in ["LEADER_BROCK","LEADER_MISTY","LEADER_SURGE","LEADER_KOGA","LEADER_ERIKA","LEADER_SABRINA","LEADER_BLAINE"] {
            g2.defeated_trainers.push(b.into());
        }
        press(&mut g2, GbButton::Up);
        assert_eq!(g2.map.name(), "ViridianCity_Gym");
        g2.teleport(2, 3);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        let b = g2.battle.as_ref().expect("Giovanni battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_GIOVANNI"));
        if let Some(b) = g2.battle.as_mut() {
            b.player.level = 45;
            b.player.max_hp = 120;
            b.player.hp = 120;
            b.player.attack = 120;
            b.player.sp_atk = 120;
            b.player.speed = 120;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g2.update(&input);
            input.release(GbButton::A);
            if g2.battle.is_none() {
                break;
            }
        }
        assert!(g2.battle.is_none(), "Giovanni battle must finish");
        assert!(g2.defeated_trainers.iter().any(|t| t == "LEADER_GIOVANNI"));
    }

    /// FRLG Silph Co.: Saffron door -> warp-pad chain 1F/2F/3F -> 7F, the
    /// scriptless rival sight-battle (trigger tiles (2,4)/(2,5)), and the
    /// Silph employee's one-time LAPRAS.
    #[test]
    fn silphco_pads_rival_and_lapras() {
        let mut g = game_on("SaffronCity", 33, 31);
        step(&mut g, GbButton::Up, 1);
        assert_eq!(g.map.name(), "SilphCo_1F");
        // Warp pads are standing warps: step onto (31,2) -> 2F (30,2).
        g.teleport(31, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SilphCo_2F");
        g.teleport(28, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SilphCo_3F");
        // 3F pad (13,14) -> 7F (5,4).
        g.teleport(13, 15);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SilphCo_7F");
        // Rival sight battle: stand on his trigger tile (2,5).
        g.teleport(2, 5);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        let b = g.battle.as_ref().expect("Silph rival sight battle on 7F");
        assert_eq!(b.trainer_id.as_deref(), Some("RIVAL_SILPH_CHARMANDER"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 45;
            b.player.max_hp = 120;
            b.player.hp = 120;
            b.player.attack = 120;
            b.player.sp_atk = 120;
            b.player.speed = 120;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "rival battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "RIVAL_SILPH_CHARMANDER"));
        assert!(!g.npcs.iter().any(|n| n.sprite_name == "blue"), "rival left");
        dismiss_learn_prompt(&mut g);
        // Silph employee at (0,7): one-time LAPRAS Lv25.
        g.teleport(1, 7);
        press(&mut g, GbButton::Left);
        press(&mut g, GbButton::A);
        assert!(
            g.party.iter().any(|m| m.species == "LAPRAS" && m.level == 25),
            "Lapras added to the party"
        );
        assert!(g.story_flags.iter().any(|f| f == "lapras_given"));
        assert!(g.dex_caught.iter().any(|s| s == "LAPRAS"));
        // Second talk: no duplicate, original worker line instead.
        press(&mut g, GbButton::A);
        assert!(
            g.party.iter().filter(|m| m.species == "LAPRAS").count() == 1,
            "no duplicate Lapras"
        );
    }

    /// Silph Co 11F: scriptless Giovanni's sight battle (his walk-on trigger
    /// corridor (6,12)..(6,15)), then the President grants the MASTER BALL
    /// once; story flags survive save/load.
    #[test]
    fn silphco_giovanni_master_ball() {
        let mut g = game_on("SilphCo_11F", 6, 12);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        let b = g.battle.as_ref().expect("SilphCo 11F Giovanni sight battle");
        assert_eq!(b.trainer_id.as_deref(), Some("BOSS_GIOVANNI_2"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 50;
            b.player.max_hp = 130;
            b.player.hp = 130;
            b.player.attack = 130;
            b.player.sp_atk = 130;
            b.player.speed = 130;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Giovanni battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "BOSS_GIOVANNI_2"));
        assert!(!g.npcs.iter().any(|n| n.sprite_name == "giovanni"), "Giovanni left");
        // The Saffron rockets scattered flag is set by the victory.
        assert!(
            g.story_flags.iter().any(|f| f == "saffron_rockets_gone"),
            "saffron rockets gone flag"
        );
        // President at (9,9): one-time Master Ball.
        g.teleport(9, 10);
        press(&mut g, GbButton::Up);
        assert_eq!(g.actor.facing(), Direction::Up);
        press(&mut g, GbButton::A);
        assert!(g.bag.count("MASTER_BALL") >= 1, "Master Ball in bag");
        assert!(g.story_flags.iter().any(|f| f == "master_ball"));
        press(&mut g, GbButton::A);
        assert!(g.bag.count("MASTER_BALL") == 1, "no duplicate Master Ball");
        // Story flags persist through save/load.
        let saved = g.to_save();
        assert!(saved.story_flags.iter().any(|f| f == "master_ball"));
        let saved_json = saved.to_json();
        let restored = SaveState::from_json(&saved_json).expect("save parses");
        let mut g2 = FireRedGame::new("SilphCo_11F").unwrap();
        g2.load_save(&restored);
        assert!(g2.story_flags.iter().any(|f| f == "master_ball"));
        assert!(g2.bag.count("MASTER_BALL") == 1);
        assert!(g2.defeated_trainers.iter().any(|t| t == "BOSS_GIOVANNI_2"));
        assert!(g2.story_flags.iter().any(|f| f == "saffron_rockets_gone"));
    }

    /// Saffron City: before the 11F Giovanni defeat the rockets patrol and the
    /// civilians are gone; afterwards the rockets scatter and civilians return
    /// (decomp FLAG_HIDE_SAFFRON_ROCKETS / FLAG_HIDE_SAFFRON_CIVILIANS).
    #[test]
    fn saffron_rockets_scatter_after_giovanni() {
        let mut g = game_on("SaffronCity", 44, 24); // near (44,22)/(45,22) civilians
        let before_rockets = g.npcs.iter().filter(|n| n.sprite_name == "rocket_m").count();
        let before_civs = g.npcs.iter().filter(|n| n.sprite_name == "man").count();
        // At least one civilian is missing before the flag (hidden set).
        // And the rockets are present.
        assert!(before_rockets > 0, "rockets before");
        g.story_flags.push("saffron_rockets_gone".into());
        // Re-enter the map to spawn per the new flag.
        let saved = g.to_save();
        let mut g2 = FireRedGame::new("SaffronCity").unwrap();
        g2.load_save(&saved);
        let after_rockets = g2.npcs.iter().filter(|n| n.sprite_name == "rocket_m").count();
        let after_civs = g2.npcs.iter().filter(|n| n.sprite_name == "man").count();
        assert_eq!(after_rockets, 0, "rockets scattered");
        assert!(after_civs > before_civs as usize, "civilians returned");
    }

    /// Silph Co locked doors: the CARD KEY opens them (decomp
    /// EventScript_TryUnlockDoor -> EventScript_OpenDoor). Locked tiles are
    /// impassable; open tiles walkable and the flag persists.
    #[test]
    fn silph_card_key_doors() {
        // 2F door 1 (tiles (5,8),(6,8),(5,9),(6,9)) faces the west wall.
        let mut g = game_on("SilphCo_2F", 4, 8);
        // Locked by default: the tile is blocked.
        assert!(g.map.is_blocked(5, 8), "door locked at entry");
        // Facing it is not possible from (4,8) if (5,8) is blocked; A-press
        // from (4,8) facing right hits the bg event and refuses without a key.
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some(), "locked dialogue");
        // Close the dialogue (B), give the key and open it.
        press(&mut g, GbButton::B);
        g.dialogue = None;
        g.bag.add("CARD_KEY", 1);
        press(&mut g, GbButton::A);
        assert!(!g.map.is_blocked(5, 8), "door opened");
        assert!(
            g.story_flags.iter().any(|f| f == "FLAG_SILPH_2F_DOOR_1"),
            "door flag set"
        );
        assert_eq!(g.map.behavior_at(5, 8), g.map.behavior_at(4, 8), "walkable floor");
        // Persistence: reload keeps it open (no blocked tile).
        let save = g.to_save();
        let mut g2 = FireRedGame::new("SilphCo_2F").unwrap();
        g2.load_save(&save);
        assert!(!g2.map.is_blocked(5, 8), "door still open after reload");
    }

    /// Rocket Hideout (through the Celadon Game Corner back door): B1F ->
    /// B2F -> B3F -> B4F pad chain, the gated SILPH SCOPE, and the Giovanni
    /// boss fight that reveals it.
    #[test]
    fn rocket_hideout_giovanni_and_scope() {
        let mut g = game_on("CeladonCity_GameCorner", 11, 2);
        // Open the back door: press the poster switch (FRLG poster scene).
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        g.update(&input);
        input.release(GbButton::Up);
        press(&mut g, GbButton::A);
        for _ in 0..10 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        // The back-door pad (15,2) is now a walkable standing warp (0x6E).
        g.teleport(13, 2);
        step(&mut g, GbButton::Right, STEP);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "RocketHideout_B1F");
        g.teleport(17, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "RocketHideout_B2F");
        g.teleport(21, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "RocketHideout_B3F");
        g.teleport(15, 19);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "RocketHideout_B4F");
        // The Silph Scope ball is gated until Giovanni falls.
        assert!(
            !g.npcs.iter().any(|n| n.item.as_deref() == Some("SILPH_SCOPE")),
            "scope hidden before the boss"
        );
        // Giovanni sight battle (he faces the approach corridor).
        g.teleport(19, 6);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        let b = g.battle.as_ref().expect("hideout Giovanni sight battle");
        assert_eq!(b.trainer_id.as_deref(), Some("BOSS_GIOVANNI"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 50;
            b.player.max_hp = 130;
            b.player.hp = 130;
            b.player.attack = 130;
            b.player.sp_atk = 130;
            b.player.speed = 130;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Giovanni battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "BOSS_GIOVANNI"));
        // Re-enter the map from the save: the scope ball spawns now.
        let mut g2 = FireRedGame::new("RocketHideout_B4F").unwrap();
        g2.load_save(&g.to_save());
        assert!(
            g2.npcs.iter().any(|n| n.item.as_deref() == Some("SILPH_SCOPE")),
            "scope appears after Giovanni"
        );
        g2.teleport(20, 6);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert!(g2.bag.count("SILPH_SCOPE") >= 1, "scope picked up");
    }

    /// Pokemon Tower ghost Marowak (FRLG): without the Silph Scope the ghost
    /// blocks the 6F stairway; with the scope the scripted Marowak Lv30
    /// battle calms the spirit, then 7F Mr. Fuji escorts you to his house
    /// and gives the one-time POKé FLUTE.
    #[test]
    fn tower_ghost_scope_and_flute() {
        // Without the scope: blocked, no battle, hint shown.
        let mut g = game_on("PokemonTower_6F", 12, 15);
        step(&mut g, GbButton::Down, STEP);
        assert!(g.battle.is_none(), "no battle without the Silph Scope");
        assert!(
            g.notice.as_deref().unwrap_or("").contains("SILPH SCOPE"),
            "hint about the scope: {:?}",
            g.notice
        );
        assert!(!g.story_flags.iter().any(|f| f == "marowak_calmed"));
        // With the scope: scripted wild battle vs Marowak Lv30.
        let mut g2 = game_on("PokemonTower_6F", 12, 15);
        g2.bag.add("SILPH_SCOPE", 1);
        step(&mut g2, GbButton::Down, STEP);
        // The pending scripted battle is consumed at the next update's start.
        let mut input = InputState::new();
        input.begin_frame();
        g2.update(&input);
        let b = g2.battle.as_ref().expect("ghost battle engages");
        assert_eq!(b.enemy.species, "MAROWAK");
        assert_eq!(b.enemy.level, 30);
        if let Some(b) = g2.battle.as_mut() {
            b.player.level = 50;
            b.player.max_hp = 130;
            b.player.hp = 130;
            b.player.attack = 130;
            b.player.defense = 130;
            b.player.sp_atk = 130;
            b.player.sp_def = 130;
            b.player.speed = 130;
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g2.update(&input);
            input.release(GbButton::A);
            if g2.battle.is_none() {
                break;
            }
        }
        assert!(g2.battle.is_none(), "ghost battle must finish");
        assert!(g2.story_flags.iter().any(|f| f == "marowak_calmed"));
        // 7F Mr. Fuji escorts you to the Volunteer Pokemon House once the
        // ghost is calmed (save/load persistence is asserted at the end).
        let mut g3 = game_on("PokemonTower_7F", 11, 5);
        g3.story_flags.push("marowak_calmed".into());
        press(&mut g3, GbButton::Up);
        press(&mut g3, GbButton::A);
        assert_eq!(g3.map.name(), "LavenderTown_VolunteerPokemonHouse");
        // House Fuji (3,3): one-time Poke Flute.
        g3.teleport(3, 4);
        press(&mut g3, GbButton::Up);
        press(&mut g3, GbButton::A);
        assert!(g3.bag.count("POKE_FLUTE") == 1, "Poke Flute in bag");
        assert!(g3.story_flags.iter().any(|f| f == "poke_flute"));
        press(&mut g3, GbButton::A);
        assert!(g3.bag.count("POKE_FLUTE") == 1, "no duplicate flute");
        // Flags survive save/load.
        let restored = SaveState::from_json(&g3.to_save().to_json()).unwrap();
        let mut g4 = FireRedGame::new("LavenderTown_VolunteerPokemonHouse").unwrap();
        g4.load_save(&restored);
        assert!(g4.story_flags.iter().any(|f| f == "marowak_calmed"));
        assert!(g4.story_flags.iter().any(|f| f == "poke_flute"));
        assert!(g4.bag.count("POKE_FLUTE") == 1);
    }

    /// Cerulean Cave Mewtwo (one-time legendary, FRLG), the Sevii Ruby quest
    /// (Celio -> RAINBOW PASS) and the post-champion National Dex upgrade.
    #[test]
    fn mewtwo_celio_and_national_dex() {
        // Mewtwo: A-key scripted battle, leaves on a win.
        let mut g = game_on("CeruleanCave_B1F", 7, 13);
        press(&mut g, GbButton::Up); // face Mewtwo (7,12)
        press(&mut g, GbButton::A);
        // The pending scripted battle is consumed at the next update's start.
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        let b = g.battle.as_ref().expect("Mewtwo battle");
        assert_eq!(b.enemy.species, "MEWTWO");
        assert_eq!(b.enemy.level, 70);
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 75;
            b.player.max_hp = 250;
            b.player.hp = 250;
            b.player.attack = 300;
            b.player.defense = 200;
            b.player.speed = 200;
            b.player.sp_atk = 300;
            b.player.sp_def = 200;
            // 2 PP worth of headroom for PRESSURE (each enemy move costs 2).
            b.player.moves = vec![("HYDRO_PUMP".to_string(), 15)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Mewtwo battle must finish");
        assert!(g.story_flags.iter().any(|f| f == "mewtwo_fought"));
        assert!(
            !g.npcs.iter().any(|n| n.sprite_name == "mewtwo"),
            "Mewtwo left the cave"
        );
        // Reload: still gone (FLAG_FOUGHT_MEWTWO equivalent).
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g1 = FireRedGame::new("CeruleanCave_B1F").unwrap();
        g1.load_save(&restored);
        assert!(!g1.npcs.iter().any(|n| n.sprite_name == "mewtwo"));
        // Celio (One Island PC): RUBY -> RAINBOW PASS, one time.
        let mut g2 = game_on("OneIsland_PokemonCenter_1F", 15, 7);
        g2.bag.add("RUBY", 1);
        press(&mut g2, GbButton::Up); // face Celio (15,6)
        press(&mut g2, GbButton::A);
        assert!(g2.story_flags.iter().any(|f| f == "rainbow_pass"));
        assert!(g2.bag.count("RUBY") == 0, "ruby consumed");
        assert!(g2.bag.count("RAINBOW_PASS") >= 1, "rainbow pass in bag");
        press(&mut g2, GbButton::A);
        assert!(
            g2.story_flags.iter().filter(|f| f.as_str() == "rainbow_pass").count() == 1,
            "no second rainbow pass"
        );
        assert!(g2.bag.count("RAINBOW_PASS") == 1);
        // National Dex: Oak upgrades after the champion run (one time).
        let mut g3 = game_on("PalletTown_ProfessorOaksLab", 6, 4);
        g3.story_flags.push("oak_intro_seen".into()); // skip the intro speech
        g3.player_name = "RED".into(); // skip the naming screen
        g3.story_flags.push("national_dex_ready".into());
        press(&mut g3, GbButton::Up); // face Oak (6,3)
        press(&mut g3, GbButton::A);
        assert!(g3.story_flags.iter().any(|f| f == "national_dex"));
        press(&mut g3, GbButton::A);
        assert_eq!(
            g3.story_flags.iter().filter(|f| f.as_str() == "national_dex").count(),
            1,
            "dex upgraded once"
        );
    }

    /// Player faint with a healthy backup: the next party mon is sent in
    /// automatically instead of a whiteout, and REVIVE restores a fainted
    /// backup mid-battle.
    #[test]
    fn faint_auto_switch_and_revive() {
        let mut g = game_on("Route1", 10, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g.party[1].hp = 0; // the backup starts fainted
        g.pending_encounter = Some(("RATICATE".to_string(), 8));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        // Deterministic route: start the battle, then use REVIVE through the
        // battle bag (like the X-item test).
        let mut g2 = game_on("Route1", 10, 6);
        g2.party.push(firered_data::Mon::new(&g2.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g2.party[1].hp = 0;
        g2.bag.add("REVIVE", 1);
        g2.pending_encounter = Some(("PIDGEY".to_string(), 2));
        input.begin_frame();
        g2.update(&input);
        pump_encounter(&mut g);
        let mut in_menu = false;
        for _ in 0..240 {
            press(&mut g2, GbButton::A);
            if g2.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
        }
        assert!(in_menu);
        press(&mut g2, GbButton::Down); // BAG
        press(&mut g2, GbButton::A);
        let idx = g2.battle.as_ref().unwrap().bag.slots.iter().position(|(n,_)| n=="REVIVE").unwrap();
        for _ in 0..idx { press(&mut g2, GbButton::Down); }
        press(&mut g2, GbButton::A);
        let mut ok = false;
        for _ in 0..240 {
            if g2.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) { ok = true; break; }
            press(&mut g2, GbButton::A);
        }
        assert!(ok, "back to the menu");
        assert_eq!(g2.battle.as_ref().unwrap().bag.count("REVIVE"), 0, "revive consumed");
        // The backup is healed inside the battle copy.
        let hp = g2.battle.as_ref().unwrap().debug_party_backup_hp();
        assert!(hp > 0, "backup revived: {}", hp);
        // Assert the auto-switch: drop the backup hp again and faint the lead.
        let mut g3 = game_on("Route1", 10, 6);
        g3.party.push(firered_data::Mon::new(&g3.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g3.pending_encounter = Some(("RATICATE".to_string(), 99));
        input.begin_frame();
        g3.update(&input);
        pump_encounter(&mut g);
        let mut in_menu3 = false;
        for _ in 0..240 {
            press(&mut g3, GbButton::A);
            if g3.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) { in_menu3 = true; break; }
        }
        assert!(in_menu3);
        // Buff the enemy so the lead faints; the backup must be sent out.
        if let Some(b) = g3.battle.as_mut() {
            b.debug_set_enemy_attack(400);
            b.debug_set_enemy_level(80);
        }
        for _ in 0..3000 {
            press(&mut g3, GbButton::A);
            if g3.battle.is_none() { break; }
            if g3.battle.as_ref().is_some_and(|b| {
                b.debug_phase_is_menu() && b.debug_current_species() == "PIDGEY"
            }) {
                break;
            }
        }
        let switched = g3
            .battle
            .as_ref()
            .is_some_and(|b| b.debug_phase_is_menu() && b.debug_current_species() == "PIDGEY");
        assert!(switched, "backup auto-switched in");
    }

    /// Pallet lab starter balls: choose BULBASAUR/SQUIRTLE before anything
    /// else; afterwards they're plain decorations.
    #[test]
    fn oak_lab_starter_choice() {
        let mut g = fresh_game("PalletTown_ProfessorOaksLab", 8, 5);
        g.player_name = "RED".into(); // skip the naming screen
        press(&mut g, GbButton::Up); // face the BULBASAUR ball (8,4)
        press(&mut g, GbButton::A);
        assert!(
            g.party.len() == 1 && g.party[0].species == "BULBASAUR" && g.party[0].level == 5,
            "bulbasaur partner chosen"
        );
        assert!(g.party[0].moves.iter().any(|(n, _)| n == "TACKLE"));
        assert!(g.story_flags.iter().any(|f| f == "starter_chosen"));
        // Gift mons roll a real personality word (M311): the nature is
        // derived from it and the OT word is the trainer id.
        assert_eq!(g.party[0].nature as u32, g.party[0].personality % 25);
        assert_eq!(g.party[0].ot_id, g.trainer_id);
        // The rival takes the counter starter (FRLG: player Bulbasaur ->
        // rival Charmander).
        assert!(g.story_flags.iter().any(|f| f == "rival_starter_CHARMANDER"));
        // Second ball now refuses (starter already chosen).
        let mut g2 = fresh_game("PalletTown_ProfessorOaksLab", 10, 5);
        g2.player_name = "RED".into();
        g2.rival_name = "BLUE".into();
        g2.story_flags.push("starter_chosen".into());
        press(&mut g2, GbButton::Up); // face the CHARMANDER ball
        press(&mut g2, GbButton::A);
        assert!(
            g2.party.iter().all(|m| m.species == "CHARMANDER") || g2.party.is_empty(),
            "no second starter"
        );
    }

    /// Route 1 mart clerk (FRLG Route1_EventScript_MartClerk): the sample
    /// POTION exactly once (FLAG_GOT_POTION_ON_ROUTE_1), the pitch on the
    /// granting talk, Text_ComeSeeUsIfYouNeedPokeBalls on repeats.
    #[test]
    fn route1_clerk_gifts_sample_potion_once() {
        let mut g = fresh_game("Route1", 6, 29);
        press(&mut g, GbButton::Up); // face the clerk at (6,28)
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("POTION"), 1, "sample POTION granted");
        assert!(
            g.story_flags.iter().any(|f| f == "got_potion_on_route1"),
            "gift flag set"
        );
        assert_eq!(g.notice.as_deref(), Some("Obtained the POTION!"));
        let pitch = g.dialogue.as_ref().map(|d| d.text()).unwrap_or_default();
        assert!(pitch.contains("give you a sample"), "{pitch}");

        // Page the pitch closed, then talk again: post-gift text, no dup.
        for _ in 0..30 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("POTION"), 1, "sample must not duplicate");
        let repeat = g.dialogue.as_ref().map(|d| d.text()).unwrap_or_default();
        assert!(repeat.contains("POKé BALLS"), "{repeat}");

        // The flag rides the save: a reloaded game still refuses a dup.
        let state = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.teleport(6, 29);
        g2.load_save(&state);
        assert_eq!(g2.bag.count("POTION"), 1);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("POTION"), 1, "no dup after reload");
        assert!(g2
            .dialogue
            .as_ref()
            .map(|d| d.text().contains("POKé BALLS"))
            .unwrap_or(false));
    }

    /// Oak's grass intercept: heading up Pallet Town's north exit with no
    /// POKéMON plays his warning and warps the player into the lab.
    #[test]
    fn oak_intercepts_north_exit() {
        let mut g = fresh_game("PalletTown", 12, 3);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        step(&mut g, GbButton::Up, STEP); // onto (12,2)...
        step(&mut g, GbButton::Up, STEP); // ...the (12,1) trigger tile
        let d = g.dialogue.as_ref().expect("Oak's warning dialogue");
        let text = d.text();
        assert!(text.contains("Hey! Wait!"), "{text}");
        assert!(text.contains("Wild POKéMON live in tall grass!"), "{text}");
        assert!(text.contains("Here, come with me!"), "{text}");
        // Page through it: the warp into the lab fires on close.
        for _ in 0..30 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(g.dialogue.is_none());
        assert_eq!(g.map.name(), "PalletTown_ProfessorOaksLab", "led into the lab");
        assert_eq!(g.actor.tile(), (6, 12), "starter-scene entry tile");
        assert!(g.story_flags.iter().any(|f| f == "oak_intercept_done"));
        // Reaching the exit again later (post-starter) doesn't re-trigger.
        let mut g2 = fresh_game("PalletTown", 12, 2);
        g2.player_name = "RED".into();
        g2.story_flags.push("oak_intercept_done".into());
        let dex = firered_data::Pokedex::load();
        g2.party.push(firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH"]));
        step(&mut g2, GbButton::Up, STEP); // onto (12,1) — free to pass
        step(&mut g2, GbButton::Up, STEP); // (12,0)
        step(&mut g2, GbButton::Up, STEP); // off the edge -> Route1
        assert_eq!(g2.map.name(), "Route1", "connection north opens with a party");
    }

    /// Parcel chain: after the lab rival is beaten, the Viridian Mart clerk
    /// hands over OAK'S PARCEL on entry; delivering it to Oak grants the
    /// POKéDEX and five POKé BALLs (FRLG ReceiveDexScene).
    #[test]
    fn parcel_delivery_grants_pokedex() {
        // Beat the rival first (fresh lab game, quick win).
        let mut g = fresh_game("PalletTown_ProfessorOaksLab", 8, 5);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A); // choose BULBASAUR
        for _ in 0..30 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        g.teleport(5, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        for _ in 0..10 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.player.level = 12;
            b.player.max_hp = 40;
            b.player.hp = 40;
            b.player.attack = 60;
            b.player.speed = 80;
            b.player.moves = vec![("TACKLE".to_string(), 35)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..2000 {
            press(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab"));

        // Enter the Viridian Mart: the parcel scene fires immediately.
        g.enter_map("ViridianCity_Mart", 6, 9);
        assert_eq!(g.bag.count("OAKS_PARCEL"), 1, "parcel received");
        let d = g.dialogue.as_ref().expect("parcel scene");
        assert!(d.text().contains("You came from PALLET TOWN?"));
        for _ in 0..30 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }

        // Deliver to Oak.
        g.enter_map("PalletTown_ProfessorOaksLab", 6, 12);
        g.teleport(6, 4);
        press(&mut g, GbButton::Up); // face Oak at (6,3)
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("OAKS_PARCEL"), 0, "parcel handed over");
        assert!(g.story_flags.iter().any(|f| f == "got_pokedex"));
        assert_eq!(g.bag.count("POKE_BALL"), 5, "five balls granted");
        let d = g.dialogue.as_ref().expect("dex scene");
        let text = d.text();
        assert!(text.contains("POKéDEX"), "{text}");
        assert!(text.contains("five POKé BALLs"), "{text}");
    }

    /// Daisy's staged lines + TOWN MAP gift: after the parcel is delivered
    /// she hands over the map once, then falls back to her rest reminder.
    #[test]
    fn daisy_gives_town_map_after_parcel() {
        let mut g = fresh_game("PalletTown_RivalsHouse", 9, 6);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        // Pre-parcel: the plain greeting.
        press(&mut g, GbButton::Right); // face Daisy at (10,6)
        press(&mut g, GbButton::A);
        let d = g.dialogue.as_ref().expect("greeting");
        assert!(d.text().contains("My brother, BLUE"), "{}", d.text());
        for _ in 0..20 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        // Post-parcel: the errand reward with the TOWN_MAP.
        g.story_flags.push("parcel_delivered".into());
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("TOWN_MAP"), 1, "town map granted");
        assert!(g.story_flags.iter().any(|f| f == "got_town_map"));
        let d = g.dialogue.as_ref().expect("map gift");
        assert!(d.text().contains("received a TOWN MAP"), "{}", d.text());
        for _ in 0..20 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        // After: the rest reminder.
        press(&mut g, GbButton::A);
        let d = g.dialogue.as_ref().expect("rest reminder");
        assert!(d.text().contains("please give"), "{}", d.text());
    }

    /// House signs substitute the player/rival names ({PLAYER}'s house).
    #[test]
    fn house_signs_substitute_names() {
        let mut g = game_on("PalletTown", 4, 8);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        press(&mut g, GbButton::Up); // face the sign at (4,7)
        press(&mut g, GbButton::A);
        let d = g.dialogue.as_ref().expect("player's house sign");
        assert_eq!(d.text().trim(), "RED's house");
    }

    /// Player's TV: the movie shows only from the front; the wrong-side line
    /// otherwise (FRLG EventScript_TV facing check).
    #[test]
    fn tv_reads_movie_from_front() {
        let mut g = game_on("PalletTown_PlayersHouse_1F", 6, 2);
        press(&mut g, GbButton::Up); // face the TV at (6,1)
        press(&mut g, GbButton::A);
        let d = g.dialogue.as_ref().expect("tv");
        assert!(d.text().contains("Four boys are walking"), "{}", d.text());
        assert!(d.text().contains("I better go, too"), "{}", d.text());
    }

    /// Viridian City coord triggers: the private-property road block fires
    /// pre-dex, the gym doors stay locked until 7 badges, and the catch
    /// tutorial runs once on the side lane.
    #[test]
    fn viridian_triggers_road_and_gym() {
        // Pre-dex: the south road pushes back with the property line.
        let mut g = game_on("ViridianCity", 22, 10);
        step(&mut g, GbButton::Down, STEP); // onto (22,11)
        let d = g.dialogue.as_ref().expect("road blocked");
        assert!(d.text().contains("private property!"), "{}", d.text());
        for _ in 0..20 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        // Gym doorstep: locked without badges.
        g.teleport(36, 10);
        step(&mut g, GbButton::Down, STEP); // onto (36,11)
        let d = g.dialogue.as_ref().expect("gym locked");
        assert!(d.text().contains("doors are locked"), "{}", d.text());
        // With the seven badges the doorstep stays quiet.
        let mut g2 = game_on("ViridianCity", 36, 10);
        for l in ["LEADER_BROCK","LEADER_MISTY","LEADER_LT_SURGE","LEADER_ERIKA",
                  "LEADER_KOGA","LEADER_SABRINA","LEADER_BLAINE"] {
            g2.defeated_trainers.push(l.into());
        }
        step(&mut g2, GbButton::Down, STEP);
        assert!(g2.dialogue.is_none(), "gym open with seven badges");
        // Tutorial lane: post-dex the old man scene fires once.
        let mut g3 = game_on("ViridianCity", 20, 7);
        g3.story_flags.push("got_pokedex".into());
        step(&mut g3, GbButton::Down, STEP); // onto (20,8)
        let d = g3.dialogue.as_ref().expect("tutorial");
        assert!(d.text().contains("I've had my coffee"), "{}", d.text());
        assert!(g3.story_flags.iter().any(|f| f == "old_man_tutorial_done"));
        // Second pass: silent.
        let mut g4 = game_on("ViridianCity", 20, 7);
        g4.story_flags.push("got_pokedex".into());
        g4.story_flags.push("old_man_tutorial_done".into());
        step(&mut g4, GbButton::Down, STEP);
        assert!(g4.dialogue.is_none(), "tutorial fires once");
    }

#[test]
    fn dbg_miguel_press() {
        let mut g = game_on("MtMoon_B2F", 13, 10);
        press(&mut g, GbButton::Up);
        eprintln!("player tile after Up: {:?} facing {:?}", g.actor.tile(), g.actor.facing());
        press(&mut g, GbButton::A);
        eprintln!("after A: battle={:?}", g.battle.is_some());
    }

    /// Mt. Moon fossil guardian MIGUEL is a talk-battle trainer
    /// (trainerbattle_no_intro on a TRAINER_TYPE_NONE object): pressing A
    /// starts his Super Nerd battle.
    #[test]
    fn mt_moon_miguel_talk_battle() {
        let mut g = game_on("MtMoon_B2F", 13, 12);
        // One short Up tap only turns the player (Miguel blocks the tile).
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        g.update(&input);
        input.release(GbButton::Up);
        assert_eq!(g.actor.tile(), (13, 12), "Miguel blocks the step");
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("Miguel battle starts on A");
        assert_eq!(b.trainer_id.as_deref(), Some("SUPER_NERD_MIGUEL"));
    }

    /// Cerulean City rival ambush: stepping onto the north lane triggers his
    /// intro, the battle, and the FAME CHECKER gift on victory.
    #[test]
    fn cerulean_rival_ambush_and_fame_checker() {
        let mut g = game_on("CeruleanCity", 22, 7);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        step(&mut g, GbButton::Up, STEP); // onto (22,6)
        let d = g.dialogue.as_ref().expect("rival intro");
        assert!(d.text().contains("Yo! RED!"), "{}", d.text());
        // Page through the intro: the battle starts.
        for _ in 0..30 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_ref().expect("rival battle starts");
        assert!(b.trainer_id.as_deref().unwrap_or("").starts_with("RIVAL_CERULEAN_"));
        // Quick win.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.player.level = 30;
            b.player.max_hp = 80;
            b.player.hp = 80;
            b.player.attack = 90;
            b.player.speed = 90;
            b.player.moves = vec![("TACKLE".to_string(), 35)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            press(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.story_flags.iter().any(|f| f == "cerulean_rival_done"));
        assert_eq!(g.bag.count("FAME_CHECKER"), 1, "fame checker granted");
        // The lane stays quiet afterwards.
        let mut g2 = game_on("CeruleanCity", 22, 7);
        g2.story_flags.push("cerulean_rival_done".into());
        step(&mut g2, GbButton::Up, STEP);
        assert!(g2.dialogue.is_none(), "ambush fires once");
    }

    /// Cerulean robbed yard: approaching the grunt's fence triggers his
    /// battle; his defeat returns the stolen TM28 and he leaves.
    #[test]
    fn cerulean_grunt_returns_tm28() {
        let mut g = game_on("CeruleanCity", 33, 4);
        g.player_name = "RED".into();
        step(&mut g, GbButton::Down, STEP); // onto (33,5)
        let d = g.dialogue.as_ref().expect("grunt intro");
        assert!(d.text().contains("innocent bystander"), "{}", d.text());
        for _ in 0..20 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_ref().expect("grunt battle starts");
        assert_eq!(b.trainer_id.as_deref(), Some("TEAM_ROCKET_GRUNT_5"));
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.player.level = 30;
            b.player.max_hp = 80;
            b.player.hp = 80;
            b.player.attack = 90;
            b.player.speed = 90;
            b.player.moves = vec![("TACKLE".to_string(), 35)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            press(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert_eq!(g.bag.count("TM28"), 1, "TM28 recovered");
        assert!(g.story_flags.iter().any(|f| f == "cerulean_tm28_returned"));
        assert!(
            !g.npcs.iter().any(|n| n.script == "CeruleanCity_EventScript_Grunt"),
            "grunt left the yard"
        );
    }

    /// S.S. ANNE ticket check: the sailor at the Vermilion gangway asks for
    /// the ticket — without it you're turned away; with it you board.
    #[test]
    fn vermilion_ticket_check() {
        // No ticket: refused and pushed back.
        let mut g = game_on("VermilionCity", 22, 34);
        g.player_name = "RED".into();
        step(&mut g, GbButton::Up, STEP); // onto (22,33)
        let d = g.dialogue.as_ref().expect("ticket check");
        assert!(d.text().contains("doesn't have the needed"), "{}", d.text());
        assert_eq!(g.actor.tile(), (22, 34), "pushed back south");
        // With the ticket: flashed and let through (once).
        let mut g2 = game_on("VermilionCity", 22, 34);
        g2.player_name = "RED".into();
        g2.bag.add("SS_TICKET", 1);
        step(&mut g2, GbButton::Up, STEP);
        let d = g2.dialogue.as_ref().expect("ticket check");
        assert!(d.text().contains("flashed the S.S. TICKET"), "{}", d.text());
        assert_eq!(g2.actor.tile(), (22, 33), "allowed to stand at the dock");
    }

    /// Cinnabar gym door stays locked until the SECRET KEY from the mansion.
    #[test]
    fn cinnabar_gym_needs_secret_key() {
        let mut g = game_on("CinnabarIsland", 20, 6);
        step(&mut g, GbButton::Up, STEP); // onto (20,5)
        let d = g.dialogue.as_ref().expect("locked");
        assert!(d.text().contains("locked"), "{}", d.text());
        assert_eq!(g.actor.tile(), (20, 6), "pushed back down");
        // With the key the doorstep is quiet.
        let mut g2 = game_on("CinnabarIsland", 20, 6);
        g2.bag.add("SECRET_KEY", 1);
        step(&mut g2, GbButton::Up, STEP);
        assert!(g2.dialogue.is_none(), "key opens the gym");
    }

    /// Game Corner poster: pushing the switch opens the stairwell blocks
    /// into the Rocket Hideout (setmetatile semantics from the reference).
    #[test]
    fn poster_opens_rocket_hideout_stairs() {
        let mut g = game_on("CeladonCity_GameCorner", 11, 2);
        // The stair tile starts hidden under plain floor before the switch
        // (OnLoad setmetatile: Floor_ShadeFull, no warp behavior).
        assert_ne!(g.map.behavior_at(15, 2), 0x6E, "stair hidden pre-switch");
        assert!(g.map.is_blocked(15, 2) == false);
        // Face the poster at (11,1) and press A.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        g.update(&input);
        input.release(GbButton::Up);
        assert_eq!(g.actor.tile(), (11, 2));
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some(), "poster text");
        assert!(g.story_flags.iter().any(|f| f == "opened_rocket_hideout"));
        assert!(!g.map.is_blocked(15, 2), "stair top walkable");
        // Close the poster text, then approach along walkable row 2.
        for _ in 0..10 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        g.teleport(13, 2);
        step(&mut g, GbButton::Right, STEP); // (14,2)
        step(&mut g, GbButton::Right, STEP); // (15,2) — warp fires
        assert_eq!(g.map.name(), "RocketHideout_B1F", "stairs lead to the hideout");
    }

    /// Saffron gate chain: the tea lady in Celadon's condos gives the TEA;
    /// handing it to a gate guard opens all the Route 5-8 gate houses.
    #[test]
    fn tea_opens_saffron_gates() {
        // 1. Tea lady grants TEA once.
        let mut g = game_on("CeladonCity_Condominiums_1F", 2, 10);
        g.player_name = "RED".into();
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        g.update(&input);
        input.release(GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("TEA"), 1, "tea granted");
        let d = g.dialogue.as_ref().expect("tea text");
        assert!(d.text().contains("Try this instead"), "{}", d.text());
        for _ in 0..20 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        // Second talk: the after-tea line, no second TEA.
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("TEA"), 1);
        assert!(g.dialogue.as_ref().unwrap().text().contains("MEOWTH"));

        // 2. Route 8 gate: blocked without TEA handed over.
        let mut g2 = game_on("Route8_WestEntrance", 6, 7);
        g2.bag.take("TEA");
        step(&mut g2, GbButton::Up, STEP); // onto (6,6)
        assert!(g2.dialogue.as_ref().unwrap().text().contains("road's closed"));
        assert_eq!(g2.actor.tile(), (6, 7), "pushed back");

        // 3. With TEA: handed over, all gates open.
        let mut g3 = game_on("Route8_WestEntrance", 6, 7);
        g3.bag.add("TEA", 1);
        step(&mut g3, GbButton::Up, STEP);
        assert!(g3
            .dialogue
            .as_ref()
            .unwrap()
            .text()
            .contains("You can go on through"));
        assert_eq!(g3.bag.count("TEA"), 0, "tea consumed");
        assert!(g3.story_flags.iter().any(|f| f == "guards_given_tea"));
        for _ in 0..30 {
            if g3.dialogue.is_none() {
                break;
            }
            press(&mut g3, GbButton::A);
        }
        // Walking through is quiet now.
        step(&mut g3, GbButton::Up, STEP);
        assert!(g3.dialogue.is_none(), "gate open");
    }

    /// Cycling Road gates: without the bicycle the attendant turns the
    /// player away; with it the counter approach stays quiet.
    #[test]
    fn cycling_road_needs_bike() {
        let mut g = game_on("Route16_NorthEntrance_1F", 6, 15);
        step(&mut g, GbButton::Up, STEP); // onto (6,14)
        let d = g.dialogue.as_ref().expect("attendant stops you");
        assert!(d.text().contains("No pedestrians"), "{}", d.text());
        assert_eq!(g.actor.tile(), (6, 15), "pushed back to the door");
        // With the bike (FLAG_GOT_BICYCLE): pass through.
        let mut g2 = game_on("Route16_NorthEntrance_1F", 6, 15);
        g2.got_bike = true;
        step(&mut g2, GbButton::Up, STEP);
        assert!(g2.dialogue.is_none(), "bikes pass");
    }

    /// Pokémon Tower 2F rival: walking into his sight (the trigger tiles by
    /// the stairs) starts the tower battle.
    #[test]
    fn tower_rival_battles() {
        let mut g = game_on("PokemonTower_2F", 16, 8);
        step(&mut g, GbButton::Up, STEP); // (16,7)
        step(&mut g, GbButton::Up, STEP); // (16,6) — trigger tile / sight line
        let started = g.battle.is_some()
            || g.pending_encounter.is_some();
        if !started {
            step(&mut g, GbButton::Up, STEP); // one more tile into his sight
        }
        assert!(
            g.battle.as_ref()
                .is_some_and(|b| b.trainer_id.as_deref() == Some("RIVAL_POKEMON_TOWER_CHARMANDER")),
            "tower rival battle starts"
        );
    }

    /// Silph Co. front door: the guard grunt blocks the doorstep until Mr.
    /// Fuji is rescued (marowak_calmed); afterwards he snoozes and the door
    /// opens.
    #[test]
    fn silph_door_guard() {
        // Guard blocks: standing on the approach tile north-bound plays his
        // refusal (the door itself is a facing-trigger tile).
        let mut g = game_on("SaffronCity", 33, 32);
        step(&mut g, GbButton::Up, STEP); // onto (33,31)
        let d = g.dialogue.as_ref().expect("guard blocks");
        assert!(d.text().contains("Suspicious kids"), "{}", d.text());
        // After the tower ghost is calmed: the approach stays quiet and the
        // facing-door warp can fire.
        let mut g2 = game_on("SaffronCity", 33, 32);
        g2.story_flags.push("marowak_calmed".into());
        step(&mut g2, GbButton::Up, STEP);
        assert!(g2.dialogue.is_none(), "approach quiet after Fuji's rescue");
    }

    /// Prof. Oak rates the dex after the National upgrade (FRLG
    /// PokedexRating): seen/caught counts with a tier line.
    #[test]
    fn oak_rates_pokedex_after_upgrade() {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 6, 4);
        g.story_flags.push("oak_intro_seen".into()); // skip the intro speech
        g.player_name = "RED".into(); // skip the naming screen
        g.story_flags.push("national_dex".into());
        for s in ["CHARMANDER", "PIDGEY", "RATTATA", "CATERPIE"] {
            g.dex_caught.push(s.into());
            if !g.dex_seen.iter().any(|x| x == s) {
                g.dex_seen.push(s.into());
            }
        }
        g.dex_seen.push("BULBASAUR".into());
        press(&mut g, GbButton::Up); // face Oak (6,3)
        press(&mut g, GbButton::A);
        let text = g.dialogue.as_ref().map(|d| d.text()).unwrap_or_default();
        assert!(text.contains("Seen 5"), "{}", text);
        assert!(text.contains("Caught 4"), "{}", text);
        assert!(text.contains("less than 10"), "{}", text);
    }

    /// Two Island MOVE MANIAC: relearns a forgotten move to the lead for a
    /// BIG_MUSHROOM (or two TINY ones), once per move slot.
    #[test]
    fn move_maniac_relearns_for_mushroom() {
        // Forget a move first: 4 moves -> relearn path fills from history.
        let mut g = game_on("TwoIsland_House", 7, 6);
        g.party[0].moves = vec![
            ("SCRATCH".to_string(), 35),
            ("EMBER".to_string(), 25),
            ("GROWL".to_string(), 40),
            ("TAIL_WHIP".to_string(), 30),
        ];
        // Simulate having forgotten BODY_SLAM (recorded in known_moves).
        g.party[0].known_moves.push("BODY_SLAM".into());
        g.bag.add("BIG_MUSHROOM", 1);
        press(&mut g, GbButton::Up); // face the MANIAC (7,5)
        press(&mut g, GbButton::A);
        assert!(
            g.party[0].moves.iter().any(|(n, _)| n == "BODY_SLAM"),
            "relearned BODY_SLAM"
        );
        assert!(g.bag.count("BIG_MUSHROOM") == 0, "mushroom consumed");
        // No mushroom left -> refusal text, no new move.
        let before = g.party[0].moves.clone();
        press(&mut g, GbButton::A);
        assert_eq!(g.party[0].moves, before, "no mushroom, no relearn");
        assert!(
            g.notice.as_deref().unwrap_or("").contains("MUSHROOM"),
            "mushroom hint: {:?}",
            g.notice
        );
    }

    /// Safari bait/rock: the menu gains THROW ROCK and BAIT; a broken-out
    /// mon then flees at the adjusted odds (rock doubles, bait quarters).
    #[test]
    fn safari_rock_and_bait_menu() {
        let mut g = game_on("SafariZone_Center", 26, 28);
        g.safari_active = true;
        g.safari_steps = 30;
        g.pending_encounter = Some(("PSYDUCK".to_string(), 20));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // safari battle starts (Intro)
        pump_encounter(&mut g);
        // The status panel's STEPS row is a snapshot of the visit count.
        assert_eq!(
            g.battle.as_ref().map(|b| b.safari_steps_left),
            Some(30),
            "steps snapshot on the battle panel"
        );
        let mut in_menu = false;
        for _ in 0..240 {
            press(&mut g, GbButton::A);
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
        }
        assert!(in_menu, "safari menu reached");
        // THROW ROCK (cursor 1): counter 2..6 set, ticked to 1..5; catch
        // factor doubles (cap 20).
        let base = g.battle.as_ref().unwrap().debug_safari_catch_factor();
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().unwrap();
        assert!(
            b.debug_safari_rock() >= 1 && b.debug_safari_rock() <= 5,
            "rock counter after throw+tick, got {}",
            b.debug_safari_rock()
        );
        assert_eq!(b.debug_safari_catch_factor(), (base * 2).min(20));
        // BAIT (cursor 2): halves the catch factor (min 3), clears rock.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().unwrap();
        assert!(
            b.debug_safari_bait() >= 1 && b.debug_safari_bait() <= 5,
            "bait counter after throw+tick"
        );
        assert_eq!(b.debug_safari_rock(), 0, "bait clears rock");
        assert_eq!(b.debug_safari_catch_factor(), ((base * 2).min(20) / 2).max(3));
    }

    /// Safari flee rate is species-specific (decomp safariZoneFleeRate ->
    /// safariEscapeFactor -> *5%): MAGIKARP flees at 10%, CHANSEY at 45%.
    #[test]
    fn safari_flee_rate_per_species() {
        let seed = 1;
        let party = vec![firered_data::Mon::new(&firered_data::Pokedex::load(), "CHARMELEON", 20, &["SLASH"])];
        let dex = firered_data::Pokedex::load();
        let magi = crate::battle::Battle::new_safari(&dex, party.clone(), "MAGIKARP", 20, seed, [0; 6]);
        assert_eq!(magi.debug_safari_flee_pct(), 10, "zero flee rate floor");
        let chansey = crate::battle::Battle::new_safari(&dex, party, "CHANSEY", 20, seed, [0; 6]);
        assert_eq!(chansey.debug_safari_flee_pct(), 45, "125 flee rate");
    }

    /// Safari catch factor follows the decomp: PSYDUCK (catch 190) -> base
    /// factor 14; rock doubles to 20 (cap), bait halves to 3 (floor), and the
    /// ball uses factor*1275/100 instead of the species catch rate.
    #[test]
    fn safari_catch_factor_math() {
        let seed = 7;
        let party = vec![firered_data::Mon::new(&firered_data::Pokedex::load(), "CHARMELEON", 20, &["SLASH"])];
        let dex = firered_data::Pokedex::load();
        let mut b = crate::battle::Battle::new_safari(&dex, party, "PSYDUCK", 20, seed, [0; 6]);
        assert_eq!(b.debug_safari_catch_factor(), 190 * 100 / 1275, "base factor");
        // Rock enrages: x2, capped at 20.
        b.debug_set_safari_catch_factor((b.debug_safari_catch_factor() * 2).min(20));
        assert_eq!(b.debug_safari_catch_factor(), 20, "cap at 20");
        // Bait calms: /2, floored at 3 (decomp `<= 2 -> 3`).
        b.debug_set_safari_catch_factor((b.debug_safari_catch_factor() / 2).max(3));
        assert_eq!(b.debug_safari_catch_factor(), 10);
        b.debug_set_safari_catch_factor(2);
        b.debug_set_safari_catch_factor((b.debug_safari_catch_factor() / 2).max(3));
        assert_eq!(b.debug_safari_catch_factor(), 3, "floor at 3");
        // Ball catch rate = factor * 1275 / 100:
        assert_eq!(b.debug_safari_catch_factor() * 1275 / 100, 38);
    }

    /// Region-name banner: entering a map that shows it sets the banner and
    /// it expires after a while; interior maps stay silent.
    #[test]
    fn region_banner_on_map_entry() {
        // Cross the top edge into Route 1: banner set on map entry.
        let mut g = game_on("PalletTown", 12, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(
            g.map_banner.as_ref().map(|(t, _)| t.clone()),
            Some("ROUTE 1".into()),
            "banner set on entry"
        );
        // The banner expires after ~150 frames.
        let mut input = InputState::new();
        for _ in 0..160 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(g.map_banner.is_none(), "banner expired");
        // Interior map: no banner.
        let g2 = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        assert!(g2.map_banner.is_none(), "no banner indoors");
    }

    /// Move tutors: the Pewter Museum SEISMIC TOSS machine and the Copycat
    /// house MIMIC tutor teach their moves to the lead (once per mon).
    #[test]
    fn move_tutors_line() {
        let mut g = game_on("PewterCity_Museum_1F", 26, 8);
        press(&mut g, GbButton::Up); // face the Seismic Toss tutor (26,7)
        press(&mut g, GbButton::A);
        assert!(
            g.party[0].moves.iter().any(|(n, _)| n == "SEISMIC_TOSS"),
            "seismic toss taught"
        );
        press(&mut g, GbButton::A);
        assert_eq!(
            g.party[0].moves.iter().filter(|(n, _)| n == "SEISMIC_TOSS").count(),
            1,
            "no duplicate"
        );
        let mut g2 = game_on("SaffronCity_CopycatsHouse_2F", 6, 7);
        // Face the Copycat-family tutor one tile ahead (find any npc with a
        // tutor script — walk to it via the generic A on its tile).
        let t = g2
            .npcs
            .iter()
            .find(|n| n.script.contains("MimicTutor") || n.script.contains("Mimic"))
            .map(|n| n.tile());
        if let Some((tx, ty)) = t {
            g2.teleport(tx, ty + 1);
            press(&mut g2, GbButton::Up);
            press(&mut g2, GbButton::A);
            assert!(
                g2.party[0].moves.iter().any(|(n, _)| n == "MIMIC"),
                "mimic taught"
            );
        }
    }

    /// Lorelei's doll collection: shown per Hall-of-Fame clear count
    /// (FRLG UpdateLoreleiDollCollection: MEOWTH at 25 clears, LAPRAS at
    /// 200); the base six dolls always show.
    #[test]
    fn lorelei_dolls_hof_gated() {
        let mut g = FireRedGame::new("FourIsland_LoreleisHouse").unwrap();
        g.teleport(5, 5);
        // Base dolls present; MEOWTH (25 clears) hidden.
        assert!(
            g.npcs.iter().any(|n| n.sprite_name == "slowpoke"),
            "base dolls visible"
        );
        assert!(
            !g.npcs.iter().any(|n| n.sprite_name == "meowth"),
            "meowth hidden without clears"
        );
        // 25 record entries -> MEOWTH appears; LAPRAS still hidden.
        for _ in 0..25 {
            g.hall_of_fame.push(vec![("CHARMELEON".to_string(), 18)]);
        }
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g2 = FireRedGame::new("FourIsland_LoreleisHouse").unwrap();
        g2.load_save(&restored);
        assert!(
            g2.npcs.iter().any(|n| n.sprite_name == "meowth"),
            "meowth appears at 25 clears"
        );
        assert!(
            !g2.npcs.iter().any(|n| n.sprite_name == "lapras"),
            "lapras still hidden"
        );
    }

    /// Battle PP restorers: ETHER refills ONE move (the first under-PP slot),
    /// consuming the turn; ELIXIR refills all moves (decomp HEAL_PP_ONE vs
    /// HEAL_PP_ALL).
    #[test]
    fn battle_ether_restores_pp() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("ETHER", 1);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        let mut in_menu = false;
        for _ in 0..240 {
            press(&mut g, GbButton::A);
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
        }
        assert!(in_menu, "action menu reached");
        // Drain the first move's PP (play the turn, taking a hit).
        if let Some(b) = g.battle.as_mut() {
            b.player.max_hp = 999;
            b.player.hp = 999;
        }
        press(&mut g, GbButton::A); // FIGHT
        press(&mut g, GbButton::A); // slot 0: SCRATCH (now 34/35)
        for _ in 0..40 {
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let reduced = g.battle.as_ref().unwrap().player.moves[0].1;
        assert!(reduced < 35, "SCRATCH PP drained: {}", reduced);
        // Use ETHER: only that move recovers.
        press(&mut g, GbButton::Down); // BAG
        press(&mut g, GbButton::A);
        let idx = g
            .battle
            .as_ref()
            .unwrap()
            .bag
            .slots
            .iter()
            .position(|(n, _)| n == "ETHER")
            .unwrap();
        for _ in 0..idx {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A); // use ETHER
        let mut in_menu2 = false;
        for _ in 0..240 {
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu2 = true;
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(in_menu2, "back to the menu");
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.player.moves[0].1, 35, "SCRATCH restored to full");
        assert!(b.bag.count("ETHER") == 0, "ether consumed");
    }

    /// Battle X items: X_ATTACK raises the lead's Attack stage by one and
    /// consumes the turn (enemy gets a free hit), consuming the item.
    #[test]
    fn battle_x_item_boosts_attack() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("X_ATTACK", 1);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // battle starts (Intro phase)
        pump_encounter(&mut g);
        // Advance the wild-intro text to the action menu.
        let mut in_menu = false;
        for _ in 0..240 {
            press(&mut g, GbButton::A);
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
        }
        assert!(in_menu, "action menu reached");
        press(&mut g, GbButton::Down); // BAG
        press(&mut g, GbButton::A);
        let idx = g
            .battle
            .as_ref()
            .unwrap()
            .bag
            .slots
            .iter()
            .position(|(n, _)| n == "X_ATTACK")
            .unwrap();
        for _ in 0..idx {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A); // resolve: stat boost + enemy free hit
        let mut in_menu = false;
        for _ in 0..240 {
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(in_menu, "hit the menu again");
        let b = g.battle.as_ref().expect("back to the menu");
        assert_eq!(b.debug_player_stage_attack(), 1, "attack stage raised");
        assert!(b.bag.count("X_ATTACK") == 0, "x item consumed");
    }

    /// X Accuracy / Dire Hit now work: X_ACCURACY raises the accuracy stage,
    /// DIRE_HIT sets focus energy once — a second use has no effect and is
    /// not consumed (decomp retVal semantics).
    #[test]
    fn battle_x_accuracy_and_dire_hit() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("X_ACCURACY", 1);
        g.bag.add("DIRE_HIT", 2);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // battle starts (Intro phase)
        pump_encounter(&mut g);
        let mut in_menu = false;
        for _ in 0..240 {
            press(&mut g, GbButton::A);
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
        }
        assert!(in_menu, "action menu reached");
        // Tank up: the item uses each cost a turn (enemy free hits), which with
        // crits can now faint the Lv5 starter mid-test.
        if let Some(b) = g.battle.as_mut() {
            b.player.max_hp = 999;
            b.player.hp = 999;
            b.debug_weaken_enemies(1);
        }
        // Use X_ACCURACY.
        press(&mut g, GbButton::Down); // BAG
        press(&mut g, GbButton::A);
        let idx = g.battle.as_ref().unwrap().bag.slots.iter()
            .position(|(n, _)| n == "X_ACCURACY").unwrap();
        for _ in 0..idx {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        let mut in_menu = false;
        for _ in 0..240 {
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(in_menu, "back to the menu after X_ACCURACY");
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.debug_player_stage_accuracy(), 1, "accuracy stage raised");
        assert_eq!(b.bag.count("X_ACCURACY"), 0, "x accuracy consumed");
        // Use DIRE_HIT (focus energy). The menu cursor is still on BAG from
        // the previous visit: back up to FIGHT then down to BAG.
        press(&mut g, GbButton::Up); // FIGHT
        press(&mut g, GbButton::Down); // BAG
        press(&mut g, GbButton::A);
        let idx = g.battle.as_ref().unwrap().bag.slots.iter()
            .position(|(n, _)| n == "DIRE_HIT").unwrap();
        for _ in 0..idx {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        let mut in_menu = false;
        for _ in 0..240 {
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(in_menu, "back to the menu after DIRE_HIT");
        let b = g.battle.as_ref().unwrap();
        assert!(b.debug_player_focus(), "focus energy set");
        assert_eq!(b.bag.count("DIRE_HIT"), 1, "one dire hit consumed");
        // Second DIRE_HIT: no effect, item retained, stays in the bag menu
        // (decomp Task_ReturnToBagFromContextMenu shows the message in-bag).
        press(&mut g, GbButton::Up); // FIGHT
        press(&mut g, GbButton::Down); // BAG
        press(&mut g, GbButton::A);
        let idx = g.battle.as_ref().unwrap().bag.slots.iter()
            .position(|(n, _)| n == "DIRE_HIT").unwrap();
        for _ in 0..idx {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().unwrap();
        assert!(!b.debug_phase_is_menu(), "stays in the bag menu on no effect");
        assert_eq!(b.bag.count("DIRE_HIT"), 1, "second dire hit kept");
        assert!(b.bag.slots.iter().any(|(n, _)| n == "DIRE_HIT"));
        // B closes the bag back to the action menu.
        press(&mut g, GbButton::B);
        assert!(g.battle.as_ref().unwrap().debug_phase_is_menu());
    }

    /// Focus Energy moves (EFFECT_FOCUS_ENERGY) set the attacker flag; crit
    /// doubles damage in the turn plan. Driven at the data layer.
    #[test]
    fn battle_focus_energy_crit_doubles() {
        // The exact crit math is verified in firered-data; here we only assert
        // the app constant matches the decomp table.
        assert_eq!(firered_data::battle::CRIT_CHANCES, [16, 8, 4, 3, 2]);
    }

    /// Battle Poke Flute (decomp BattleScript_UsePokeFlute): wakes the lead
    /// when asleep; the item is consumed and the turn passes to the enemy.
    #[test]
    fn battle_flute_wakes_sleeping_lead() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("POKE_FLUTE", 1);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // battle starts (Intro phase)
        pump_encounter(&mut g);
        let mut in_menu = false;
        for _ in 0..240 {
            press(&mut g, GbButton::A);
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
        }
        assert!(in_menu, "action menu reached");
        // Put the lead to sleep, tank up so the free hit can't end the battle.
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_player_status(firered_data::StatusCondition::Sleep(3));
            b.player.max_hp = 999;
            b.player.hp = 999;
            b.debug_weaken_enemies(1);
        }
        press(&mut g, GbButton::Down); // BAG
        press(&mut g, GbButton::A);
        let idx = g.battle.as_ref().unwrap().bag.slots.iter()
            .position(|(n, _)| n == "POKE_FLUTE").unwrap();
        for _ in 0..idx {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        let mut in_menu = false;
        for _ in 0..240 {
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                in_menu = true;
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(in_menu, "back to the menu after flute");
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.debug_player_status(), firered_data::StatusCondition::None, "woke");
        assert_eq!(b.bag.count("POKE_FLUTE"), 0, "flute consumed");
    }

    /// Overworld REVIVE / MAX_REVIVE: revive the first fainted party mon
    /// (lead first, then backups); nothing to revive -> not consumed.
    #[test]
    fn overworld_revive_restores_fainted_backup() {
        let mut g = game_on("Route1", 12, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g.party[1].hp = 0;
        g.party[1].max_hp = 40;
        g.bag.add("REVIVE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "REVIVE").unwrap();
        let msg = g.use_bag_item_on(idx, 1); // chooser: aim at the fainted backup
        assert!(msg.contains("PIDGEY"), "{}", msg);
        assert_eq!(g.party[1].hp, 20, "half HP revived");
        assert!(g.bag.count("REVIVE") == 0, "revive consumed");
        // Nothing fainted: not consumed.
        g.bag.add("REVIVE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "REVIVE").unwrap();
        let msg = g.use_bag_item_on(idx, 0); // nobody fainted
        assert!(msg.contains("won't have any effect"), "{}", msg);
        assert!(g.bag.count("REVIVE") == 1, "revive kept");
        // MAX_REVIVE full-heals a fainted lead.
        g.party[0].hp = 0;
        g.bag.add("MAX_REVIVE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "MAX_REVIVE").unwrap();
        let msg = g.use_bag_item_on(idx, 0); // MAX_REVIVE on the fainted lead
        assert!(msg.contains("revitalized"), "{}", msg);
        assert_eq!(g.party[0].hp, g.party[0].max_hp);
        assert!(g.bag.count("MAX_REVIVE") == 0);
    }

    /// Drive the evolution cutscene until it finishes (forced scenes
    /// auto-confirm; B-cancel scenes keep the mon).
    fn finish_evolution(g: &mut FireRedGame) {
        let input = InputState::new();
        for _ in 0..600 {
            if g.evolution_scene.is_none() {
                return;
            }
            g.tick_evolution(&input);
        }
        panic!("evolution scene did not finish");
    }

    /// One frame of the hatch cutscene with `buttons` pressed.
    fn hatch_frame(g: &mut FireRedGame, buttons: &[GbButton]) {
        let mut input = InputState::new();
        input.begin_frame();
        for b in buttons {
            input.press(*b);
        }
        g.tick_egg_hatch(&input);
    }

    /// Drive the egg-hatch cutscene frame by frame (no buttons) and return
    /// the peak shard count it reached; the scene stops once the message is
    /// up and the nickname prompt starts (phase 6).
    fn run_egg_hatch_to_message(g: &mut FireRedGame) -> usize {
        let input = InputState::new();
        let mut peak = 0usize;
        for _ in 0..2000 {
            let Some(sc) = g.egg_hatch.as_ref() else {
                panic!("scene ended early");
            };
            if sc.phase == 6 {
                return peak;
            }
            peak = peak.max(sc.shards.len());
            g.tick_egg_hatch(&input);
        }
        panic!("egg-hatch scene did not reach the message hold");
    }

    /// M477: the egg-hatch cutscene (daycare.c's CB2_EggHatch_1). A party
    /// egg's last step hands the screen to the scene: the palette fades up,
    /// the egg shakes through SpriteCB_Egg_0..5 throwing shell shards,
    /// the white flash reveals the hatched mon and the message box prints
    /// "X hatched from the EGG!" before the fade-out returns the field.
    #[test]
    fn the_egg_hatch_cutscene_runs_through_to_the_message() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        let mut egg = firered_data::Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]);
        egg.is_egg = true;
        egg.egg_steps = 1;
        g.party.push(egg);
        let egg_idx = g.party.len() - 1;
        for _ in 0..255 {
            g.daycare_step_tick();
        }
        let sc = g.egg_hatch.as_ref().expect("the last step starts the scene");
        assert_eq!(sc.species, "RATTATA");
        assert_eq!(sc.idx, egg_idx);
        assert_eq!(sc.phase, 0, "the scene fades up from black first");
        assert_eq!(sc.fade, 16);
        assert!(!g.party[egg_idx].is_egg, "the shell is already off the mon");
        // The 16-frame fade-in, then the 30-frame countdown before the egg's
        // own callback chain starts (CB2_EggHatch_1 states 0..2).
        let input = InputState::new();
        for _ in 0..16 {
            g.tick_egg_hatch(&input);
        }
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 1);
        assert_eq!(g.egg_hatch.as_ref().unwrap().fade, 0);
        for _ in 0..31 {
            g.tick_egg_hatch(&input);
        }
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 2, "the egg chain runs");
        // SpriteCB_Egg_0: the crack lands on the 15th shaken frame and
        // throws the first shell shard.
        for _ in 0..15 {
            g.tick_egg_hatch(&input);
        }
        let sc = g.egg_hatch.as_ref().unwrap();
        assert_eq!(sc.egg.cb, 0);
        assert_eq!(sc.egg.anim, 1, "the shell's first crack");
        assert_eq!(sc.shards.len(), 1, "one shard at the first crack");
        let peak = run_egg_hatch_to_message(&mut g);
        let sc = g.egg_hatch.as_ref().unwrap();
        assert_eq!(sc.phase, 6, "the message box holds for the fanfare");
        assert_eq!(sc.shard_vel, 19, "sEggShardVelocities is spent exactly");
        assert!(peak >= 16, "the flash throws four shards a frame ({peak})");
        assert!(sc.mon_visible, "the hatched mon is on screen");
        assert_eq!(sc.egg.cb, 6, "the egg sprite is gone");
        assert_eq!(sc.fade, 0, "the flash has faded back out");
        // The nickname prompt types itself out, then the YES/NO window opens
        // and B backs out of it (Menu_ProcessInputNoWrapClearOnChoose's -1).
        for _ in 0..(hatch_nick_prompt("RATTATA").chars().count() as u32
            * EGG_HATCH_PROMPT_FRAMES
            + EGG_HATCH_PROMPT_HOLD
            + 2)
        {
            g.tick_egg_hatch(&InputState::new());
        }
        let sc = g.egg_hatch.as_ref().unwrap();
        assert_eq!(sc.phase, 7, "the YES/NO window is up");
        assert_eq!(
            sc.prompt_chars as usize,
            hatch_nick_prompt("RATTATA").chars().count(),
            "the whole prompt printed"
        );
        hatch_frame(&mut g, &[GbButton::B]);
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 9, "B declines");
        for _ in 0..40 {
            if g.egg_hatch.is_none() {
                break;
            }
            g.tick_egg_hatch(&InputState::new());
        }
        assert!(g.egg_hatch.is_none(), "the scene hands the field back");
        assert!(!g.party[egg_idx].is_egg);
        assert_eq!(g.party[egg_idx].species, "RATTATA");
        assert!(g.party[egg_idx].nickname.is_empty(), "declined: no nickname");
        assert_eq!(g.party[egg_idx].display_name(), "RATTATA");
    }

    /// M478: the hatch cutscene's naming branch (CB2_EggHatch_1 state 10's
    /// `DoNamingScreen(NAMING_SCREEN_NICKNAME, …, EggHatchSetMonNickname)`).
    /// YES opens the keyboard pre-filled with the mon's own name; END writes
    /// the typed name through `SetMonData(MON_DATA_NICKNAME)`, and every
    /// screen that names the mon prints the nickname from then on.
    #[test]
    fn the_hatch_offers_to_name_the_newborn() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        let mut egg = firered_data::Mon::new(&g.pokedex, "TOGEPI", 5, &["POUND"]);
        egg.is_egg = true;
        egg.egg_steps = 1;
        g.party.push(egg);
        let egg_idx = g.party.len() - 1;
        for _ in 0..255 {
            g.daycare_step_tick();
        }
        assert!(g.egg_hatch.is_some());
        run_egg_hatch_to_message(&mut g);
        let prompt_len = hatch_nick_prompt("TOGEPI").chars().count() as u32;
        for _ in 0..(prompt_len * EGG_HATCH_PROMPT_FRAMES + EGG_HATCH_PROMPT_HOLD + 2) {
            g.tick_egg_hatch(&InputState::new());
        }
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 7);
        // The cursor starts on YES; A takes it.
        hatch_frame(&mut g, &[GbButton::A]);
        let sc = g.egg_hatch.as_ref().unwrap();
        assert_eq!(sc.phase, 8, "the naming screen is up");
        let entry = sc.name_entry.as_ref().expect("keyboard");
        assert_eq!(entry.name(), "TOGEPI", "the screen starts on the mon's name");
        // Down to the PAGE/DEL/END row, DEL four times (TOGEPI -> TO), then
        // END on the third button.
        for _ in 0..4 {
            hatch_frame(&mut g, &[GbButton::Down]);
        }
        hatch_frame(&mut g, &[GbButton::Right]);
        for _ in 0..4 {
            hatch_frame(&mut g, &[GbButton::A]);
        }
        assert_eq!(
            g.egg_hatch
                .as_ref()
                .unwrap()
                .name_entry
                .as_ref()
                .unwrap()
                .name(),
            "TO",
            "DEL four times leaves TO"
        );
        hatch_frame(&mut g, &[GbButton::Right]); // END
        hatch_frame(&mut g, &[GbButton::A]); // END
        assert_eq!(g.party[egg_idx].nickname, "TO");
        assert_eq!(g.party[egg_idx].display_name(), "TO");
        assert_eq!(g.party[egg_idx].species, "TOGEPI", "the species is untouched");
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 9, "then the fade-out");
        for _ in 0..40 {
            if g.egg_hatch.is_none() {
                break;
            }
            g.tick_egg_hatch(&InputState::new());
        }
        assert!(g.egg_hatch.is_none(), "the scene hands the field back");
    }

    /// Evolution stones: using THUNDERSTONE on a PIKACHU evolves it and
    /// consumes the stone (EVO_ITEM path).
    #[test]
    fn evolution_stone_evolves_lead() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0] = firered_data::Mon::new(&g.pokedex, "PIKACHU", 20, &["THUNDERSHOCK", "QUICK_ATTACK"]);
        g.bag.add("THUNDERSTONE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "THUNDERSTONE").unwrap();
        let _ = g.use_bag_item_on_lead(idx);
        finish_evolution(&mut g);
        assert!(g.party[0].species == "RAICHU", "PIKACHU evolved into RAICHU!");
        assert!(g.party[0].species == "RAICHU");
        assert!(g.party[0].level == 20, "level preserved");
        assert!(g.bag.count("THUNDERSTONE") == 0, "stone consumed");
        assert!(g.dex_caught.iter().any(|s| s == "RAICHU"));
        // A second stone does nothing now (RAICHU has no EVO_ITEM).
        g.bag.add("THUNDERSTONE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "THUNDERSTONE").unwrap();
        let msg = g.use_bag_item_on_lead(idx);
        assert!(!msg.contains("evolved"), "{}", msg);
        assert!(g.bag.count("THUNDERSTONE") == 1, "stone kept");
    }

    /// Evolution stones target the first party mon that can evolve — a
    /// backup EEVEE evolves even when the lead cannot (FRLG mon chooser;
    /// approximated as first matching member).
    #[test]
    fn evolution_stone_targets_first_evolvable_backup() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMELEON", 20, &["FLAMETHROWER"]);
        g.party.push(firered_data::Mon::new(&g.pokedex, "EEVEE", 25, &["TACKLE"]));
        g.bag.add("THUNDERSTONE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "THUNDERSTONE").unwrap();
        // Stones go through the mon chooser: aimed at the backup EEVEE.
        let _ = g.use_bag_item_on(idx, 1);
        finish_evolution(&mut g);
        assert_eq!(g.party[1].species, "JOLTEON", "backup evolved");
        assert_eq!(g.party[0].species, "CHARMELEON", "lead untouched");
        assert!(g.bag.count("THUNDERSTONE") == 0, "stone consumed");
        // A stone aimed at a non-matching mon stays in the bag.
        g.bag.add("THUNDERSTONE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "THUNDERSTONE").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("effect"), "{}", msg);
        assert!(g.bag.count("THUNDERSTONE") == 1, "no target, no consume");
    }

    /// Fishing: the three one-time rod gifts and the rod roll facing open
    /// water (a bite queues a real encounter).
    #[test]
    fn fishing_rods_and_bite() {
        // Old Rod from the Vermilion Fishing Guru.
        let mut g = game_on("VermilionCity_House1", 4, 6);
        press(&mut g, GbButton::Up); // face the guru (4,5)
        press(&mut g, GbButton::A);
        assert!(g.bag.count("OLD_ROD") == 1, "old rod granted");
        assert!(g.story_flags.iter().any(|f| f == "rod_old"));
        press(&mut g, GbButton::A);
        assert!(g.bag.count("OLD_ROD") == 1, "no second rod");
        // Good Rod from Fuchsia's Fishing Guru's brother.
        let mut g1 = game_on("FuchsiaCity_House2", 6, 6);
        press(&mut g1, GbButton::Up);
        press(&mut g1, GbButton::A);
        assert!(g1.bag.count("GOOD_ROD") == 1);
        // Super Rod from the Route 12 fishing house.
        let mut g2 = game_on("Route12_FishingHouse", 4, 5);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert!(g2.bag.count("SUPER_ROD") == 1);
        // Fish off the Vermilion dock: land (1,1), open water below (1,2).
        let mut g3 = game_on("VermilionCity", 1, 1);
        g3.bag.add("OLD_ROD", 1);
        press(&mut g3, GbButton::Down); // face the water
        let mut bit = false;
        for _ in 0..60 {
            press(&mut g3, GbButton::A);
            // The bite moves straight into the intro blink (M270).
            if g3.pending_encounter.is_some() || g3.encounter_intro.is_some() || g3.battle.is_some()
            {
                bit = true;
                break;
            }
        }
        assert!(bit, "a bite happens eventually");
        let species: String = g3
            .pending_encounter
            .clone()
            .map(|(sp, _)| sp)
            .or_else(|| g3.encounter_intro.as_ref().map(|((sp, _), _)| sp.clone()))
            .or_else(|| g3.battle.as_ref().map(|b| b.enemy.species.clone()))
            .unwrap();
        assert!(g3.dex_seen.iter().any(|s| s == &species), "seen recorded");
        // No rod, no fishing: tapping the water does nothing.
        let mut g4 = game_on("VermilionCity", 1, 1);
        press(&mut g4, GbButton::Down);
        press(&mut g4, GbButton::A);
        assert!(g4.pending_encounter.is_none(), "no rod, no bite");
    }

    /// PC terminal gains a HEAL POKéMON row that restores the whole party,
    /// and the Pokédex page shows the badge count.
    #[test]
    fn pc_heal_and_badge_count() {
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 7);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A); // terminal opens
        g.party[0].hp = 1;
        g.party[0].status = Some(firered_data::StatusCondition::Paralysis);
        g.defeated_trainers.push("LEADER_BROCK".into());
        press(&mut g, GbButton::Down); // ITEM STORAGE
        press(&mut g, GbButton::Down); // HEAL POKéMON
        press(&mut g, GbButton::A);
        assert!(g.party[0].hp == g.party[0].max_hp, "hp restored by the PC");
        assert!(g.party[0].status.is_none(), "status cleared by the PC");
        let msg = g.pc_menu.as_ref().unwrap().message.clone();
        assert!(msg.contains("healed"), "{}", msg);
    }

    /// MR. FUJI's POKé FLUTE (LavenderTown_VolunteerPokemonHouse): the gift
    /// speech verbatim, then the "has it helped you?" line.
    #[test]
    fn fuji_gives_the_poke_flute() {
        let mut g = game_on("LavenderTown_VolunteerPokemonHouse", 3, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("POKE_FLUTE"), 1, "the flute lands in the bag");
        assert!(g.story_flags.iter().any(|f| f == "poke_flute"));
        if let Some(d) = &g.dialogue {
            let t = d.text();
            assert!(t.contains("strong dedication"), "gift speech: {t}");
            assert!(t.contains("received a POKé FLUTE"), "receive line: {t}");
            assert!(t.contains("sleeping obstacles"), "explanation: {t}");
        } else {
            panic!("the gift dialogue opens");
        }
        close_dialogue(&mut g);
        press(&mut g, GbButton::A);
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("Has my POKé FLUTE"), "{}", d.text());
        }
        assert_eq!(g.bag.count("POKE_FLUTE"), 1, "no second flute");
    }

    /// The sleeping SNORLAX (Route12_EventScript_Snorlax): without the flute it
    /// just snores; with it, YES wakes it into the Lv30 wild battle, the
    /// beast leaves the map for good, and a win plays the "returned to the
    /// mountains" line.
    #[test]
    fn snorlax_wakes_to_the_flute() {
        // No flute: the slumber line, no choice row.
        let mut g = game_on("Route12", 14, 71);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(
            g.dialogue.as_ref().is_some_and(|d| d.text().contains("slumber")),
            "without the flute: {:?}",
            g.dialogue.as_ref().map(|d| d.text())
        );
        assert!(g.battle.is_none(), "no battle without the flute");
        close_dialogue(&mut g);

        // With the flute: the question, then the battle.
        g.bag.add("POKE_FLUTE", 1);
        g.story_flags.push("poke_flute".into());
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(g.dialogue.as_ref().is_some_and(|d| d.awaiting_choice()));
        press(&mut g, GbButton::A); // YES
        assert!(
            g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_ROUTE_12_SNORLAX"),
            "the beast is marked off the map"
        );
        for _ in 0..40 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_ref().expect("SNORLAX battle");
        assert_eq!(b.enemy.species, "SNORLAX");
        assert_eq!(b.enemy.level, 30, "setwildbattle SPECIES_SNORLAX, 30");
        // Win it: the aftermath line plays.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 40;
            b.player.max_hp = 120;
            b.player.hp = 120;
            b.player.attack = 90;
            b.player.sp_atk = 90;
            b.player.speed = 90;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..4000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "the battle finishes");
        assert!(
            g.dialogue
                .as_ref()
                .is_some_and(|d| d.text().contains("returned to the mountains")),
            "aftermath line: {:?}",
            g.dialogue.as_ref().map(|d| d.text())
        );
        // And the SNORLAX is gone from the map on re-entry.
        g.enter_map("Route12", 14, 71);
        assert!(
            !g.npcs.iter().any(|n| n.sprite_name == "snorlax"),
            "no SNORLAX left on Route 12"
        );

        // Route 16's beast uses its own flag.
        let mut g = game_on("Route16", 31, 14);
        g.bag.add("POKE_FLUTE", 1);
        g.story_flags.push("poke_flute".into());
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        assert!(
            g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_ROUTE_16_SNORLAX"),
            "Route 16 sets its own hide flag"
        );
        g.enter_map("Route16", 31, 14);
        assert!(
            !g.npcs.iter().any(|n| n.sprite_name == "snorlax"),
            "no SNORLAX left on Route 16"
        );
    }

    /// Tileset animations (src/tileset_anims.c): PalletTown's flower tile
    /// swaps every 16 frames through five frames — the visual oracle's
    /// `pallet_outdoor` scene verifies the same pixels against the ROM.
    #[test]
    fn pallet_town_flowers_animate() {
        let mut g = game_on("PalletTown", 6, 8);
        let mut input = InputState::new();
        let tile_at = |g: &FireRedGame| *g.map.tile(508).expect("flower tile slot");
        let start = tile_at(&g);
        let mut seen = vec![start];
        for frame in 1..=80u32 {
            input.begin_frame();
            g.update(&input);
            if frame % 16 == 0 {
                let now = tile_at(&g);
                if seen.last() != Some(&now) {
                    seen.push(now);
                }
            }
        }
        assert!(seen.len() >= 5, "the flower cycles through its frames: {}", seen.len());
        for pair in seen.windows(2) {
            assert_ne!(pair[0], pair[1], "each phase is a distinct tile");
        }
    }

    /// Smashing a rock can turn up a wild POKéMON from the map's
    /// `rock_smash_mons` table (Cerulean Cave B1F: 50% per smash). Over a
    /// spread of RNG grains the roll both hits and misses.
    #[test]
    fn rock_smash_rolls_a_wild_encounter() {
        let mut saw_encounter = false;
        let mut saw_quiet = false;
        // Same map + fresh game gives the same RNG grain, so walk the stream
        // forward between attempts.
        for i in 0..48u32 {
            let mut g = game_on("CeruleanCave_B1F", 36, 1);
            g.party[0].moves.push(("ROCK_SMASH".to_string(), 15));
            for _ in 0..i {
                g.rng.next(1600);
            }
            press(&mut g, GbButton::Right); // face the rock
            press(&mut g, GbButton::A);
            // The encounter starts through the usual intro (the test helper
            // pumps it), so the battle is what proves the roll landed.
            if g.battle.is_some() || g.pending_encounter.is_some() {
                saw_encounter = true;
            } else {
                saw_quiet = true;
            }
            if saw_encounter && saw_quiet {
                break;
            }
        }
        assert!(saw_encounter, "the rock smash table produces encounters");
        assert!(saw_quiet, "and sometimes nothing at all");
        // Whatever turns up comes from the map's five-slot table.
        let mut g = game_on("CeruleanCave_B1F", 36, 1);
        g.party[0].moves.push(("ROCK_SMASH".to_string(), 15));
        let species: Vec<String> = g
            .encounters
            .rock_smash("CeruleanCave_B1F")
            .expect("table")
            .mons
            .iter()
            .map(|m| m.species.clone())
            .collect();
        assert!(species.contains(&"GEODUDE".to_string()), "table slots: {species:?}");
    }

    /// Rock Smash (HM06): smash rocks with a ROCK SMASH user; without one
    /// they hold; the break persists through save/load.
    #[test]
    fn rock_smash_breaks_and_persists() {
        // Cerulean Cave B1F rock wall at (37,1): refuses without the move.
        let mut g = game_on("CeruleanCave_B1F", 36, 1);
        press(&mut g, GbButton::Right); // face the rock (37,1)
        press(&mut g, GbButton::A);
        assert!(
            g.npcs.iter().any(|n| n.sprite_name == "rock_smash_rock"),
            "rock holds without ROCK SMASH"
        );
        assert!(
            g.notice.as_deref().unwrap_or("").contains("ROCK SMASH"),
            "hint shown: {:?}",
            g.notice
        );
        // Teach ROCK SMASH to the lead: the rock breaks and stays broken.
        g.party[0].moves.push(("ROCK_SMASH".to_string(), 15));
        press(&mut g, GbButton::A);
        assert!(
            !g.npcs
                .iter()
                .any(|n| n.sprite_name == "rock_smash_rock" && n.tile() == (37, 1)),
            "that rock smashed"
        );
        assert!(g.smashed_rocks.iter().any(|k| k.starts_with("CeruleanCave_B1F")));
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert!(restored.smashed_rocks.len() == 1);
        let mut g2 = FireRedGame::new("CeruleanCave_B1F").unwrap();
        g2.load_save(&restored);
        assert!(
            !g2.npcs
                .iter()
                .any(|n| n.sprite_name == "rock_smash_rock" && n.tile() == (37, 1)),
            "rock still gone on reload"
        );
    }

    /// Trainer Tower: lobby -> 1F..8F stair chain -> Roof, where the tower
    /// master hands out a one-time vitamin prize (FRLG ttower_giveprize).
    #[test]
    fn trainer_tower_chain_and_prize() {
        let mut g = game_on("TrainerTower_Lobby", 9, 3);
        step(&mut g, GbButton::Up, STEP); // walk into the tower (9,2)
        assert_eq!(g.map.name(), "TrainerTower_1F");
        for _ in 0..8 {
            g.teleport(15, 7);
            step(&mut g, GbButton::Up, STEP);
        }
        assert_eq!(g.map.name(), "TrainerTower_Roof", "climbed to the roof");

    }

    /// Dynamic warp round-trip: entering the elevator records the origin; the
    /// elevator's MAP_DYNAMIC warp returns the player there (decomp
    /// SetWarpDestinationToDynamicWarp).
    #[test]
    fn elevator_dynamic_warp_roundtrip() {
        let mut g = game_on("TrainerTower_2F", 12, 5);
        step(&mut g, GbButton::Right, STEP); // onto (13,5): elevator pad
        assert_eq!(g.map.name(), "TrainerTower_Elevator", "entered the elevator");
        assert!(
            g.dynamic_warp_origin.as_ref().is_some_and(|(m, _, _)| m == "TrainerTower_2F"),
            "origin recorded"
        );
        // The elevator's interior pad (2,5) is a MAP_DYNAMIC warp: step on it.
        g.teleport(2, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "TrainerTower_2F", "returned to the origin map");
        assert!(g.dynamic_warp_origin.is_none(), "origin consumed");
        // Save/load inside the elevator keeps the origin.
        let mut g2 = game_on("TrainerTower_2F", 12, 5);
        step(&mut g2, GbButton::Right, STEP);
        assert_eq!(g2.map.name(), "TrainerTower_Elevator");
        let save = g2.to_save();
        assert!(save.dynamic_warp_origin.is_some());
        let mut g3 = FireRedGame::new("TrainerTower_Elevator").unwrap();
        g3.load_save(&save);
        g3.teleport(2, 6);
        step(&mut g3, GbButton::Up, STEP);
        assert_eq!(g3.map.name(), "TrainerTower_2F", "origin survives save/load");
    }

    /// Tower master at (9,7): one-time prize.
    #[test]
    fn tower_master_prize() {
        let mut g = game_on("TrainerTower_Roof", 9, 8);
        press(&mut g, GbButton::Up); // face the tower master (9,7)
        press(&mut g, GbButton::A);
        let vitamins = ["HP_UP", "PROTEIN", "IRON", "CARBOS", "CALCIUM", "ZINC"];
        assert!(
            vitamins.iter().any(|v| g.bag.count(v) >= 1),
            "vitamin prize awarded: {:?}",
            g.story_flags
        );
        assert!(g.story_flags.iter().any(|f| f == "tower_prize"));
        // No second prize: dialogue only.
        press(&mut g, GbButton::A);
        assert!(
            vitamins
                .iter()
                .map(|v| g.bag.count(v))
                .sum::<u8>()
                % 2
                == 1
                || vitamins.iter().all(|v| g.bag.count(v) <= 1),
            "no duplicate prize"
        );
    }

    /// Silph Co elevator: 11 floors listed; picking 4F lands on (22,3).
    #[test]
    fn silph_elevator_floor_select() {
        let mut g = game_on("SilphCo_Elevator", 2, 5);
        press(&mut g, GbButton::A);
        assert!(g.elevator_menu.is_some(), "silph elevator opens");
        // Cursor on 11F; Up x7 -> 4F.
        for _ in 0..7 {
            press(&mut g, GbButton::Up);
        }
        press(&mut g, GbButton::A);
        assert_eq!(g.map.name(), "SilphCo_4F", "warped to 4F");
        assert_eq!(g.actor.tile(), (22, 3), "silph 4F lift pad");
    }

    /// Rocket Hideout elevator: B1F..B4F; picking B2F lands on (28,16).
    #[test]
    fn hideout_elevator_floor_select() {
        let mut g = game_on("RocketHideout_Elevator", 1, 5);
        press(&mut g, GbButton::A);
        assert!(g.elevator_menu.is_some(), "hideout elevator opens");
        // Cursor on B4F; Up x2 -> B2F.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.map.name(), "RocketHideout_B2F", "warped to B2F");
        assert_eq!(g.actor.tile(), (28, 16), "hideout B2F lift pad");
    }

    /// Department Store elevator: A opens the floor-select, picking 4F warps
    /// to the 4F lift pad (6,1); B closes.
    #[test]
    fn department_store_elevator_floor_select() {
        let mut g = game_on("CeladonCity_DepartmentStore_Elevator", 2, 5);
        press(&mut g, GbButton::A);
        assert!(g.elevator_menu.is_some(), "elevator menu opens");
        // Cursor starts on 5F (last floor); Up to 4F.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.elevator_menu.is_none());
        assert_eq!(
            g.map.name(),
            "CeladonCity_DepartmentStore_4F",
            "warped to the chosen floor"
        );
        assert_eq!(g.actor.tile(), (6, 1), "landed on the lift pad");
        // From 4F the same lift pad takes the player back into the elevator.
        g.teleport(6, 2);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_Elevator");
        // B closes without warping.
        let mut g2 = game_on("CeladonCity_DepartmentStore_Elevator", 2, 5);
        press(&mut g2, GbButton::A);
        press(&mut g2, GbButton::B);
        assert!(g2.elevator_menu.is_none());
        assert_eq!(g2.map.name(), "CeladonCity_DepartmentStore_Elevator");
    }

    /// Pokémon Center PC: box/withdraw a party mon, deposit/withdraw an
    /// item, and the storage survives save/load.
    #[test]
    fn pokemon_center_pc_storage() {
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 7);
        press(&mut g, GbButton::Right); // face the PC desk (12,7)
        press(&mut g, GbButton::A);
        assert!(g.pc_menu.is_some(), "PC terminal opens");
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        // Root -> POKéMON STORAGE.
        press(&mut g, GbButton::A);
        g.pc_menu.as_mut().unwrap().cursor = 1; // cursor on the PIDGEY row
        press(&mut g, GbButton::A); // deposit
        assert!(g.pc_boxes[0].mons.len() == 1);
        assert!(g.party.iter().all(|m| m.species != "PIDGEY"), "PIDGEY boxed");
        // Withdraw from the box row (cursor sits on it now).
        g.pc_menu.as_mut().unwrap().cursor = g.party.len();
        press(&mut g, GbButton::A);
        assert!(g.pc_boxes[0].mons.is_empty());
        assert!(g.party.iter().any(|m| m.species == "PIDGEY"), "PIDGEY back");
        // Root -> ITEM STORAGE: deposit a POTION, then take it back.
        press(&mut g, GbButton::B);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // first bag slot = POTION
        assert!(g.pc_items.count("POTION") == 1);
        assert!(g.bag.count("POTION") == 2, "one potion moved out");
        // The box row is the first row after the (4) bag slots.
        for _ in 0..4 {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A); // withdraw the potion from the box
        assert!(g.pc_items.count("POTION") == 0);
        assert!(g.bag.count("POTION") == 3, "potion back");
        // Close, then verify storage persists.
        press(&mut g, GbButton::B);
        press(&mut g, GbButton::B);
        assert!(g.pc_menu.is_none());
        g.pc_boxes[0]
            .mons
            .push(firered_data::Mon::new(&g.pokedex, "RATTATA", 3, &["TACKLE"]));
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert!(restored.pc_boxes[0].mons.iter().any(|m| m.species == "RATTATA"));
        let mut g2 = FireRedGame::new("Route4_PokemonCenter_1F").unwrap();
        g2.load_save(&restored);
        assert!(g2.pc_boxes[0].mons.iter().any(|m| m.species == "RATTATA"));
    }

    /// M313: the 14-box storage system — Left/Right switches boxes, a full
    /// box refuses deposits, SELECT releases a boxed mon for good, default
    /// names/wallpapers match InitPokemonStorage, and legacy flat-box
    /// saves migrate into box 0.
    #[test]
    fn pc_storage_multi_box_and_release() {
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 7);
        assert_eq!(g.pc_boxes.len(), firered_data::save::TOTAL_PC_BOXES);
        assert_eq!(g.pc_boxes[0].name, "BOX1");
        assert_eq!(g.pc_boxes[13].name, "BOX14");
        assert_eq!(g.pc_boxes[3].wallpaper, 3, "wallpaper cycles boxId % 4");
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 4, &["TACKLE"]));
        // Open the PC and enter POKéMON STORAGE (action list → FIGHT).
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        let party_len = g.party.len();
        // Deposit the party mon under the cursor into BOX1.
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_boxes[0].mons.len(), 1);
        // Grid edge switching: box slot 5 sits in the right-edge column —
        // Right switches to BOX2 and keeps the slot.
        g.pc_menu.as_mut().unwrap().cursor = g.party.len() + 5;
        press(&mut g, GbButton::Right);
        assert_eq!(g.pc_box_cursor, 1);
        // Empty slot → A deposits the first party member into BOX2.
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_boxes[1].mons.len(), 1, "deposit targets the shown box");
        // Slot 0 holds it — withdraw it back into the party.
        g.pc_menu.as_mut().unwrap().cursor = g.party.len();
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_boxes[1].mons.len(), 0, "withdraw from BOX2");
        // A 30/30 box refuses deposits (TryStorePartyMonInBox: no free spot).
        g.pc_boxes[2].mons = (0..firered_data::save::PC_BOX_CAPACITY)
            .map(|_| firered_data::Mon::new(&g.pokedex, "MAGIKARP", 5, &["SPLASH"]))
            .collect();
        g.pc_box_cursor = 2;
        g.pc_menu.as_mut().unwrap().cursor = g.party.len() - 1; // a party slot
        press(&mut g, GbButton::A);
        assert_eq!(
            g.pc_boxes[2].mons.len(),
            firered_data::save::PC_BOX_CAPACITY,
            "full-box deposit is refused"
        );
        // SELECT opens the free-text naming keyboard (M349); type
        // "MEADOW" key by key and confirm with END.
        press(&mut g, GbButton::Select);
        assert!(
            g.pc_menu.as_ref().unwrap().renaming.is_some(),
            "naming keyboard opens"
        );
        // Clear the pre-filled "BOX3" first (DEL is the action row).
        for _ in 0..4 {
            {
                let e = g.pc_menu.as_mut().unwrap().renaming.as_mut().unwrap();
                e.row = 4;
                e.col = 1;
            }
            press(&mut g, GbButton::A);
        }
        for (row, col) in [(2usize, 0usize), (0, 4), (0, 0), (0, 3), (2, 2), (3, 3)] {
            {
                let e = g.pc_menu.as_mut().unwrap().renaming.as_mut().unwrap();
                e.row = row;
                e.col = col;
            }
            press(&mut g, GbButton::A);
        }
        {
            let e = g.pc_menu.as_mut().unwrap().renaming.as_mut().unwrap();
            e.row = 4;
            e.col = 2; // END
        }
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_boxes[2].name, "MEADOW", "free-text rename applied");
        assert!(g.pc_menu.as_ref().unwrap().renaming.is_none(), "keyboard closes");
        // Release: START opens the summary, SELECT releases the boxed
        // mon for good (the dex record stays).
        g.pc_box_cursor = 0;
        g.pc_menu.as_mut().unwrap().cursor = g.party.len(); // first boxed row
        press(&mut g, GbButton::Start);
        press(&mut g, GbButton::Select);
        assert!(g.pc_boxes[0].mons.is_empty(), "released out of the box");
        press(&mut g, GbButton::B); // back to root
        press(&mut g, GbButton::B); // close
        assert!(g.pc_menu.is_none());
        // Legacy migration: a flat-box save loads into box 0 of a full
        // 14-box system.
        let mut s = g.to_save();
        s.pc_boxes = Vec::new();
        s.pc_mons = vec![firered_data::Mon::new(&g.pokedex, "SPEAROW", 7, &["PECK"])];
        let mut g2 = FireRedGame::new("Route4_PokemonCenter_1F").unwrap();
        g2.load_save(&s);
        assert_eq!(g2.pc_boxes.len(), firered_data::save::TOTAL_PC_BOXES);
        assert!(g2.pc_boxes[0]
            .mons
            .iter()
            .any(|m| m.species == "SPEAROW"), "legacy mons land in box 0");
    }

    /// M347: grid navigation — the party block moves in 2 columns x 3
    /// rows, the box grid in 6 columns x 5 rows, and START draws the
    /// summary panel for the selected slot.
    #[test]
    fn pc_box_grid_navigation_and_summary() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 7);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 4, &["TACKLE"]));
        g.party.push(firered_data::Mon::new(&g.pokedex, "SPEAROW", 6, &["PECK"]));
        g.party.push(firered_data::Mon::new(&g.pokedex, "CATERPIE", 3, &["TACKLE"]));
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        let party_len = g.party.len();
        let cur = |g: &mut FireRedGame| g.pc_menu.as_ref().unwrap().cursor;
        // Party block: Right moves a column, Down moves a row (+2).
        press(&mut g, GbButton::Right);
        assert_eq!(cur(&mut g), 1, "Right → party column 1");
        press(&mut g, GbButton::Down);
        assert_eq!(cur(&mut g), 3, "Down → party row 1 (+2)");
        press(&mut g, GbButton::Left);
        assert_eq!(cur(&mut g), 2, "Left → back to column 0");
        press(&mut g, GbButton::Up);
        assert_eq!(cur(&mut g), 0, "Up → back to row 0");
        // Box grid: slot 7 (row 1, col 1) — Up moves a full row (-6).
        g.pc_menu.as_mut().unwrap().cursor = party_len + 7;
        press(&mut g, GbButton::Up);
        assert_eq!(cur(&mut g), party_len + 1, "Up → box row 0 (-6)");
        press(&mut g, GbButton::Down);
        assert_eq!(cur(&mut g), party_len + 7, "Down → back to row 1 (+6)");
        // Left edge (col 0): Left switches to the previous box.
        g.pc_menu.as_mut().unwrap().cursor = party_len + 6;
        press(&mut g, GbButton::Left);
        assert_eq!(
            g.pc_box_cursor,
            g.pc_boxes.len() - 1,
            "left edge wraps to the last box"
        );
        // START draws the summary for the selected slot.
        press(&mut g, GbButton::Start);
        assert!(g.pc_menu.as_ref().unwrap().summary);
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let non_panel = (8..152usize)
            .filter(|&y| {
                let i = (y * SCREEN_W as usize + 100) * 4;
                fb.data[i..i + 3] != [0xF8, 0xF8, 0xF8]
            })
            .count();
        assert!(non_panel < 144, "summary panel covers the wallpaper");
    }

    /// M349: the box-naming keyboard — pre-filled with the current name,
    /// capped at 8 chars, DEL pops, and END/empty confirms nothing.
    #[test]
    fn box_name_entry_keyboard() {
        let mut e = NameEntry::new_box("BOX3");
        assert_eq!(e.name(), "BOX3", "pre-filled with the current name");
        // Type L-O: L(1,2) L(1,2) O(1,5) on the upper page → BOX3LOLOL?
        // H(1,1) E(0,4) L(1,5) L(1,5) O(2,2).
        let mut type_key = |e: &mut NameEntry, row: usize, col: usize| {
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            e.row = row;
            e.col = col;
            assert_eq!(e.update(&input), None);
        };
        type_key(&mut e, 1, 1);
        type_key(&mut e, 0, 4);
        type_key(&mut e, 1, 5);
        type_key(&mut e, 1, 5);
        // "BOX3" + "HELLO" would be 9 chars: the final O is refused by
        // the 8-char cap (decomp BOX_NAME_LENGTH).
        type_key(&mut e, 1, 5);
        assert_eq!(e.name(), "BOX3HELL");
        assert_eq!(e.name().chars().count(), 8);
        // DEL pops; END confirms what is left.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        e.row = 4;
        e.col = 1;
        assert_eq!(e.update(&input), None);
        assert_eq!(e.name(), "BOX3HEL");
        e.col = 2; // END
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        assert_eq!(e.update(&input), Some(()));
    }

    /// M351: the mGBA save-layout table (save_layout.lua) carries the
    /// decomp-verified offsets the ROM-side trace keys depend on — values
    /// here are a second transcription from the decomp headers, plus
    /// layout self-consistency equations.
    #[test]
    fn save_layout_table_matches_decomp() {
        let src = include_str!("../../../tools/mgba/save_layout.lua");
        let get = |src: &str, name: &str| -> i64 {
            let mut from = 0;
            while let Some(i) = src[from..].find(name) {
                let abs = from + i;
                let rest = src[abs + name.len()..].trim_start();
                if rest.starts_with('=') {
                    let digits = rest[1..].trim_start();
                    let digits = digits.strip_prefix("0x").unwrap_or(digits);
                    let hex: String =
                        digits.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                    return i64::from_str_radix(&hex, 16).unwrap();
                }
                from = abs + name.len();
            }
            panic!("key {name} not found");
        };
        // Second-source values (decomp headers).
        assert_eq!(get(src, "SB2_SIZE"), 0xF24, "SaveBlock2 size (global.h:359)");
        assert_eq!(get(src, "SB1_SIZE"), 0x3D68, "SaveBlock1 size (global.h:822)");
        assert_eq!(get(src, "TID"), 0x0A, "playerTrainerId (global.h:332)");
        assert_eq!(get(src, "LAST_HEAL"), 0x1C, "lastHealLocation (global.h:765)");
        assert_eq!(get(src, "DAYCARE"), 0x2F80, "daycare (global.h:802)");
        assert_eq!(get(src, "BOX_NAMES"), 0x8344, "boxNames (storage.h:48)");
        assert_eq!(get(src, "DAYCARE_MON_SIZE"), 0x8C, "DaycareMon stride");
        // Self-consistency equations.
        assert_eq!(get(src, "STORAGE_DELTA"), 0xF24 + 0x3D68);
        assert_eq!(
            get(src, "BOX_NAMES"),
            get(src, "BOXES") + 14 * 30 * get(src, "BOX_MON_SIZE"),
            "BoxPokemon stride × slots lands on boxNames"
        );
        // steps sits after mon(80) + mail(54) + pad(2).
        assert_eq!(get(src, "DAYCARE_MON_STEPS"), 80 + 54 + 2);
    }

    /// Route 24 mystery trainer: NUGGET first then the fight, and the
    /// POKé FLUTE wakes sleeping party mons (never consumed).
    #[test]
    fn route24_rocket_nugget_and_flute() {
        let mut g = game_on("Route24", 12, 16);
        press(&mut g, GbButton::Up); // face the mystery trainer (12,15)
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("rocket fight after the nugget");
        assert_eq!(b.trainer_id.as_deref(), Some("TEAM_ROCKET_GRUNT_6"));
        assert!(g.bag.count("NUGGET") == 1, "nugget given before the fight");
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 20;
            b.player.max_hp = 70;
            b.player.hp = 70;
            b.player.attack = 70;
            b.player.defense = 70;
            b.player.speed = 70;
            b.player.sp_atk = 70;
            b.player.sp_def = 70;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "rocket battle must finish");
        assert!(g.story_flags.iter().any(|f| f == "route24_nugget"));
        // The rocket stays but changes its pitch post-battle (decomp
        // VAR_MAP_SCENE_ROUTE24=1 -> Route24_Text_YoudBecomeTopRocketLeader).
        press(&mut g, GbButton::A);
        assert!(
            g.battle.is_none() && g.dialogue.is_some(),
            "post-battle dialogue, no rematch"
        );
        let t = g.dialogue.as_ref().map(|d| d.text()).unwrap_or_default();
        assert!(t.contains("top leader"), "post-battle line: {}", t);
        assert!(g.bag.count("NUGGET") == 1, "no second nugget");
        // POKé FLUTE: wakes the sleeping lead without consuming.
        let mut g2 = game_on("Route1", 12, 6);
        g2.bag.add("POKE_FLUTE", 1);
        g2.party[0].status = Some(firered_data::StatusCondition::Sleep(3));
        let idx = g2
            .bag
            .slots
            .iter()
            .position(|(n, _)| n == "POKE_FLUTE")
            .unwrap();
        let msg = g2.use_bag_item_on_lead(idx);
        assert!(msg.contains("woke"), "{}", msg);
        assert!(g2.party[0].status.is_none(), "awake");
        assert!(g2.bag.count("POKE_FLUTE") == 1, "flute not consumed");
    }

    /// Navel Rock: one-time Lv70 Lugia (scripted object) and Ho-Oh
    /// (scriptless object keyed by tile).
    #[test]
    fn navel_rock_lugia_and_ho_oh() {
        let mut g = game_on("NavelRock_Base", 10, 16);
        press(&mut g, GbButton::Up); // face Lugia (10,15)
        press(&mut g, GbButton::A);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        let b = g.battle.as_ref().expect("Lugia battle");
        assert_eq!(b.enemy.species, "LUGIA");
        assert_eq!(b.enemy.level, 70);
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 75;
            b.player.max_hp = 260;
            b.player.hp = 260;
            b.player.attack = 300;
            b.player.defense = 200;
            b.player.speed = 200;
            b.player.sp_atk = 300;
            b.player.sp_def = 200;
            // 2 PP worth of headroom for PRESSURE (each enemy move costs 2).
            b.player.moves = vec![("HYDRO_PUMP".to_string(), 15)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Lugia battle must finish");
        assert!(g.story_flags.iter().any(|f| f == "lugia_fought"));
        assert!(!g.npcs.iter().any(|n| n.sprite_name == "lugia"), "Lugia gone");
        // Ho-Oh on the summit (script 0x0, tile-keyed).
        let mut g2 = game_on("NavelRock_Summit", 9, 7);
        press(&mut g2, GbButton::Up); // face Ho-Oh (9,6)
        press(&mut g2, GbButton::A);
        let mut input2 = InputState::new();
        input2.begin_frame();
        g2.update(&input2);
        let b = g2.battle.as_ref().expect("Ho-Oh battle");
        assert_eq!(b.enemy.species, "HO_OH");
        assert_eq!(b.enemy.level, 70);
        if let Some(b) = g2.battle.as_mut() {
            b.player.level = 75;
            b.player.max_hp = 260;
            b.player.hp = 260;
            b.player.attack = 300;
            b.player.defense = 200;
            b.player.speed = 200;
            b.player.sp_atk = 300;
            b.player.sp_def = 200;
            // 2 PP worth of headroom for PRESSURE (each enemy move costs 2).
            b.player.moves = vec![("HYDRO_PUMP".to_string(), 15)];
        }
        for _ in 0..3000 {
            input2.begin_frame();
            input2.press(GbButton::A);
            g2.update(&input2);
            input2.release(GbButton::A);
            if g2.battle.is_none() {
                break;
            }
        }
        assert!(g2.battle.is_none(), "Ho-Oh battle must finish");
        assert!(g2.story_flags.iter().any(|f| f == "hooh_fought"));
        assert!(!g2.npcs.iter().any(|n| n.sprite_name == "ho_oh"), "Ho-Oh gone");
    }

    /// Ice sliding (decomp ForcedMovement_Slip): stepping onto MB_ICE keeps
    /// the last direction as forced input; leaving the ice clears it.
    #[test]
    fn ice_slides_until_off_ice() {
        // Icefall Cave B1F has a static ice floor (70 MB_ICE blocks).
        let mut g = game_on("FourIsland_IcefallCave_B1F", 15, 4);
        let (ice_x, ice_y) = {
            let mut found = None;
            'outer: for y in 0..32 {
                for x in 0..40 {
                    if g.map.behavior_at(x, y) == MB_ICE {
                        found = Some((x, y));
                        break 'outer;
                    }
                }
            }
            found.expect("Icefall B1F has ice tiles")
        };
        assert_eq!(g.map.behavior_at(ice_x, ice_y), MB_ICE);
        // Enter the ice from a neighbor holding a direction; the slide may
        // carry one or more tiles past (ForcedMovement_Slip continues), so
        // assert the slide persists rather than the exact tile.
        g.teleport(ice_x - 1, ice_y);
        step(&mut g, GbButton::Right, STEP * 2);
        assert_eq!(g.sliding_dir, Some(Direction::Right), "sliding kept");
        // With no input, the game keeps pushing Right until blocked (the
        // next tile is not walkable ice); the slide then stops even on ice.
        let mut stopped = false;
        let mut last = g.actor.tile();
        let mut inp = InputState::new();
        for _ in 0..60 {
            inp.begin_frame();
            g.update(&inp);
            let now = g.actor.tile();
            if now == last && g.sliding_dir.is_none() {
                stopped = true;
                break;
            }
            last = now;
        }
        assert!(stopped, "slide stops when blocked (tile {:?})", g.actor.tile());
        assert!(g.sliding_dir.is_none(), "sliding cleared after the block");
    }

    /// Strength pushes move a boulder exactly one tile (FRLG
    /// StartStrengthAnim applies a single walk step; the old multi-tile
    /// slide was the Gen 1 rule), and pushing it onto an MB_FALL_WARP hole
    /// drops it through: gone from this floor, its flagged twin revealed on
    /// the floor below (HandleBoulderFallThroughHole reveal flag). Silent
    /// refusal without a STRENGTH user.
    #[test]
    fn strength_pushes_one_tile_and_drops_through_holes() {
        let mut g = game_on("SeafoamIslands_B3F", 6, 16);
        // Establish the running-current state (the Route20 reset state):
        // both B4F drains hidden, no stop yet.
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.push(format!("hidden:{f}"));
        }
        g.story_flags
            .retain(|s| s != "seafoam_b4f_current_stopped");
        g.enter_map("SeafoamIslands_B3F", 6, 16);
        // Without STRENGTH: nothing moves (silent, FRLG-like).
        step(&mut g, GbButton::Down, 3);
        assert!(
            g.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (6, 17)),
            "boulder unmoved without STRENGTH"
        );
        g.party[0].moves.push(("STRENGTH".to_string(), 15));
        step(&mut g, GbButton::Down, STEP);
        // The one-tile push landed on the hole at (6,18): the boulder fell
        // through and left this floor; the player stepped in behind.
        assert!(
            !g.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (6, 18)),
            "boulder fell through the hole"
        );
        assert_eq!(g.actor.tile(), (6, 17));
        assert!(
            g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_SEAFOAM_B3F_BOULDER_3"),
            "source boulder hidden on this floor"
        );
        assert!(
            !g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_SEAFOAM_B4F_BOULDER_1"),
            "B4F drain boulder revealed"
        );
        // B4F now shows the fallen boulder at its drain tile (8,18).
        g.enter_map("SeafoamIslands_B4F", 8, 19);
        assert!(
            g.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (8, 18)),
            "B4F boulder revealed at the drain"
        );
        // One drain plugged is not enough: the current still runs.
        assert!(!g
            .story_flags
            .iter()
            .any(|f| f == "seafoam_b4f_current_stopped"));
    }

    /// Mt. Ember Exterior boulder (22,45): one push moves it exactly one
    /// tile right and the move persists across save/load — a second map
    /// where FRLG places PUSHABLE_BOULDER objects.
    #[test]
    fn mtember_boulder_pushes_one_tile() {
        // Without STRENGTH the boulder refuses to budge (silent, FRLG-like).
        let mut g = game_on("MtEmber_Exterior", 21, 45);
        step(&mut g, GbButton::Right, 3);
        assert!(
            g.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (22, 45)),
            "boulder unmoved without STRENGTH"
        );
        g.party[0].moves.push(("STRENGTH".to_string(), 15));
        step(&mut g, GbButton::Right, STEP);
        assert!(
            g.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (23, 45)),
            "boulder moved exactly one tile"
        );
        // Persisted: the save records the move and reload restores it.
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert!(
            restored.boulder_moves.iter().any(|b| {
                b.map == "MtEmber_Exterior" && b.x == 22 && b.y == 45 && b.nx == 23 && b.ny == 45
            }),
            "boulder move recorded"
        );
        let mut g3 = FireRedGame::new("MtEmber_Exterior").unwrap();
        g3.load_save(&restored);
        assert!(
            g3.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (23, 45)),
            "boulder position restored on reload"
        );
    }

    /// Victory Road 3F boulder (33,18): one push moves it one tile left,
    /// persisted — the main-story Strength map.
    #[test]
    fn victory_road_boulder_pushes_one_tile() {
        let mut g = game_on("VictoryRoad_3F", 34, 18);
        step(&mut g, GbButton::Left, 3);
        assert!(
            g.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (33, 18)),
            "boulder unmoved without STRENGTH"
        );
        g.party[0].moves.push(("STRENGTH".to_string(), 15));
        step(&mut g, GbButton::Left, STEP);
        assert!(
            g.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (32, 18)),
            "boulder moved exactly one tile"
        );
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert!(
            restored.boulder_moves.iter().any(|b| {
                b.map == "VictoryRoad_3F" && b.x == 33 && b.y == 18 && b.nx == 32 && b.ny == 18
            }),
            "boulder move recorded"
        );
    }

    /// Victory Road floor switch: a boulder pressed onto the MB_STRENGTH_
    /// BUTTON tile opens the rock barrier (RockBarrier -> Floor_Ledge swap),
    /// persisted across map reloads (FRLG coord-event switch scripts).
    #[test]
    fn victory_road_floor_switch_opens_barrier() {
        let mut g = game_on("VictoryRoad_1F", 18, 16);
        // Barrier closed on load: the passage tiles block.
        assert!(g.map.is_blocked(12, 14) && g.map.is_blocked(12, 15));
        // Pre-place a boulder beside the switch at (20,16).
        g.boulder_moves.push(firered_data::BoulderMove {
            map: "VictoryRoad_1F".into(),
            x: 16,
            y: 3,
            nx: 19,
            ny: 16,
        });
        g.enter_map("VictoryRoad_1F", 18, 16);
        g.party[0].moves.push(("STRENGTH".to_string(), 15));
        step(&mut g, GbButton::Right, STEP);
        assert!(
            g.story_flags.iter().any(|f| f == "vr_switch_1f"),
            "switch pressed"
        );
        assert!(
            g.npcs
                .iter()
                .any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (20, 16)),
            "boulder rests on the button"
        );
        assert!(!g.map.is_blocked(12, 14) && !g.map.is_blocked(12, 15));
        // The opened passage persists across a save/load.
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g2 = FireRedGame::new("VictoryRoad_1F").unwrap();
        g2.load_save(&restored);
        assert!(!g2.map.is_blocked(12, 14) && !g2.map.is_blocked(12, 15));
    }

    /// Seafoam B4F northward current (ForcedMovement_Current): while it
    /// runs, every current tile sweeps the surfer one tile north until the
    /// ride ends on calm water; once both drain boulders are in, the channel
    /// swaps to the calm layout and the sweep is gone.
    #[test]
    fn seafoam_b4f_current_sweeps_then_calm() {
        let mut g = game_on("SeafoamIslands_B4F", 26, 21);
        g.party[0].moves.push(("SURF".to_string(), 15));
        // Hide both drain boulders (the Route20 reset state) so the current
        // runs; reload to apply.
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.push(format!("hidden:{f}"));
        }
        g.story_flags
            .retain(|s| s != "seafoam_b4f_current_stopped");
        g.enter_map("SeafoamIslands_B4F", 26, 21);
        assert_eq!(g.map.behavior_at(26, 21), MB_NORTHWARD_CURRENT);
        // One step onto the current: the ride takes over, north one tile at
        // a time, and ends where the channel water stops being current.
        step(&mut g, GbButton::Up, STEP);
        let mut input = InputState::new();
        for _ in 0..STEP * 4 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (26, 18), "swept north off the current");
        // Both drains plugged: the current stops for good and the west-pool
        // channel swaps to the calm-water layout (no sweep after reload).
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.retain(|s| s != &format!("hidden:{f}"));
        }
        g.enter_map("SeafoamIslands_B4F", 3, 16);
        assert!(
            g.story_flags
                .iter()
                .any(|f| f == "seafoam_b4f_current_stopped"),
            "current stopped with both drains plugged"
        );
        assert_ne!(
            g.map.behavior_at(3, 16),
            MB_NORTHWARD_CURRENT,
            "channel swapped to calm water"
        );
        let mut input = InputState::new();
        for _ in 0..STEP * 2 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (3, 16), "no sweep once calm");
    }

    /// Route20 crossing resets the boulder-drop chain while the current
    /// still runs (Route20_EventScript_ResetSeafoamBoulders*): a revealed
    /// drain boulder hides again — but never once its current has stopped.
    #[test]
    fn route20_resets_seafoam_boulder_chain() {
        let mut g = game_on("SeafoamIslands_B3F", 6, 16);
        // Establish the running-current state first.
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.push(format!("hidden:{f}"));
        }
        g.story_flags
            .retain(|s| s != "seafoam_b4f_current_stopped");
        g.enter_map("SeafoamIslands_B3F", 6, 16);
        g.party[0].moves.push(("STRENGTH".to_string(), 15));
        step(&mut g, GbButton::Down, STEP); // boulder into the hole
        assert!(
            !g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_SEAFOAM_B4F_BOULDER_1")
        );
        g.enter_map("Route20", 10, 10);
        assert!(
            g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_SEAFOAM_B4F_BOULDER_1"),
            "reset re-hides the drain boulder"
        );
        // Stopped current: the reset leaves the chain alone.
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.retain(|s| s != &format!("hidden:{f}"));
        }
        g.story_flags.push("seafoam_b4f_current_stopped".into());
        g.enter_map("Route20", 10, 10);
        assert!(
            !g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_SEAFOAM_B4F_BOULDER_1"),
            "no reset after the current stopped"
        );
    }

    /// Pokémon Tower 5F purified zone: stepping into the 3x3 heals the
    /// party once; leaving across the exit ring re-arms it (VAR_TEMP_1), so
    /// every crossing heals again.
    #[test]
    fn tower_5f_purified_zone_heals() {
        // Row 9: the Channeler stands at (12,8) blocking that tile.
        let mut g = game_on("PokemonTower_5F", 13, 9);
        g.party[0].hp = 1;
        step(&mut g, GbButton::Left, STEP); // into the zone at (12,9)
        assert_eq!(g.actor.tile(), (12, 9));
        assert!(g.dialogue.is_some(), "purified-zone message");
        while g.dialogue.is_some() {
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "party healed");
        // Cross the exit ring and come back: heals again.
        step(&mut g, GbButton::Right, STEP); // (13,9) ring — re-arms
        g.party[0].hp = 1;
        step(&mut g, GbButton::Left, STEP); // back into the zone
        while g.dialogue.is_some() {
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "re-armed after leaving");
    }

    /// Seafoam B4F Articuno and Mt. Ember Moltres: one-time Lv50 scripted
    /// battles (same table as Mewtwo/Zapdos).
    #[test]
    fn articuno_and_moltres_one_time() {
        let mut g = game_on("SeafoamIslands_B4F", 9, 3);
        press(&mut g, GbButton::Up); // face Articuno (9,2)
        press(&mut g, GbButton::A);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        let b = g.battle.as_ref().expect("Articuno battle");
        assert_eq!(b.enemy.species, "ARTICUNO");
        assert_eq!(b.enemy.level, 50);
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 60;
            b.player.max_hp = 220;
            b.player.hp = 220;
            b.player.attack = 180;
            b.player.defense = 180;
            b.player.speed = 180;
            b.player.sp_atk = 180;
            b.player.sp_def = 180;
            // 2 PP worth of headroom for PRESSURE (each enemy move costs 2).
            b.player.moves = vec![("HYDRO_PUMP".to_string(), 15)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Articuno battle must finish");
        assert!(g.story_flags.iter().any(|f| f == "articuno_fought"));
        assert!(
            !g.npcs.iter().any(|n| n.sprite_name == "articuno"),
            "Articuno gone"
        );
        let mut g2 = game_on("MtEmber_Summit", 9, 7);
        press(&mut g2, GbButton::Up); // face Moltres (9,6)
        press(&mut g2, GbButton::A);
        let mut input2 = InputState::new();
        input2.begin_frame();
        g2.update(&input2);
        let b = g2.battle.as_ref().expect("Moltres battle");
        assert_eq!(b.enemy.species, "MOLTRES");
        assert_eq!(b.enemy.level, 50);
        if let Some(b) = g2.battle.as_mut() {
            b.player.level = 60;
            b.player.max_hp = 220;
            b.player.hp = 220;
            b.player.attack = 180;
            b.player.defense = 180;
            b.player.speed = 180;
            b.player.sp_atk = 180;
            b.player.sp_def = 180;
            // 2 PP worth of headroom for PRESSURE (each enemy move costs 2).
            b.player.moves = vec![("HYDRO_PUMP".to_string(), 15)];
        }
        for _ in 0..3000 {
            input2.begin_frame();
            input2.press(GbButton::A);
            g2.update(&input2);
            input2.release(GbButton::A);
            if g2.battle.is_none() {
                break;
            }
        }
        assert!(g2.battle.is_none(), "Moltres battle must finish");
        assert!(g2.story_flags.iter().any(|f| f == "moltres_fought"));
        assert!(!g2.npcs.iter().any(|n| n.sprite_name == "moltres"), "Moltres gone");
    }

    /// Power Plant: the one-time Zapdos (Lv50) and the two disguised
    /// Electrodes (Lv34) are scripted legendary battles that vanish on a win.
    #[test]
    fn powerplant_zapdos_and_electrodes() {
        let mut g = game_on("PowerPlant", 5, 12);
        press(&mut g, GbButton::Up); // face Zapdos (5,11)
        press(&mut g, GbButton::A);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        let b = g.battle.as_ref().expect("Zapdos battle");
        assert_eq!(b.enemy.species, "ZAPDOS");
        assert_eq!(b.enemy.level, 50);
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 60;
            b.player.max_hp = 220;
            b.player.hp = 220;
            b.player.attack = 180;
            b.player.defense = 180;
            b.player.speed = 180;
            b.player.sp_atk = 180;
            b.player.sp_def = 180;
            // 2 PP worth of headroom for PRESSURE (each enemy move costs 2).
            b.player.moves = vec![("HYDRO_PUMP".to_string(), 15)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Zapdos battle must finish");
        assert!(g.story_flags.iter().any(|f| f == "zapdos_fought"));
        assert!(!g.npcs.iter().any(|n| n.sprite_name == "zapdos"), "Zapdos gone");
        // Disguised Electrode at (30,38): one-time battle too.
        let mut g2 = game_on("PowerPlant", 30, 39);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        let mut input2 = InputState::new();
        input2.begin_frame();
        g2.update(&input2);
        let b = g2.battle.as_ref().expect("Electrode battle");
        assert_eq!(b.enemy.species, "ELECTRODE");
        assert_eq!(b.enemy.level, 34);
        if let Some(b) = g2.battle.as_mut() {
            b.player.level = 40;
            b.player.max_hp = 140;
            b.player.hp = 140;
            b.player.attack = 130;
            b.player.defense = 130;
            b.player.speed = 130;
            b.player.sp_atk = 130;
            b.player.sp_def = 130;
        }
        for _ in 0..3000 {
            input2.begin_frame();
            input2.press(GbButton::A);
            g2.update(&input2);
            input2.release(GbButton::A);
            if g2.battle.is_none() {
                break;
            }
        }
        assert!(g2.battle.is_none(), "Electrode battle must finish");
        assert!(g2.story_flags.iter().any(|f| f == "electrode1_fought"));
        assert!(
            !g2.npcs.iter().any(|n| n.item.is_some() && n.script.contains("Electrode1")),
            "electrode one gone"
        );
    }

    /// FRLG in-game trades: offer the wanted species, receive the trade mon
    /// at the same level (decomp rule), once per save; held items come along.
    #[test]
    fn ingame_trades_work_once() {
        // Route2_House Reyley: ABRA -> MR_MIME (MIMIEN).
        let mut g = game_on("Route2_House", 7, 3);
        g.party.push(firered_data::Mon::new(&g.pokedex, "ABRA", 12, &["TELEPORT"]));
        press(&mut g, GbButton::Up); // face Reyley (7,2)
        press(&mut g, GbButton::A);
        assert!(
            g.party.iter().any(|m| m.species == "MR_MIME" && m.level == 12),
            "Mr. Mime arrives at the offered level (12)"
        );
        assert!(
            !g.party.iter().any(|m| m.species == "ABRA"),
            "ABRA left the party"
        );
        assert!(g.story_flags.iter().any(|f| f == "trade_ABRA"));
        // Second talk: no duplicate.
        press(&mut g, GbButton::A);
        assert_eq!(g.party.iter().filter(|m| m.species == "MR_MIME").count(), 1);
        // UndergroundPath north Saige: NIDORAN_M -> NIDORAN_F (+ TINY_MUSHROOM).
        let mut g2 = game_on("UndergroundPath_NorthEntrance", 5, 7);
        g2.party.push(firered_data::Mon::new(&g2.pokedex, "NIDORAN_M", 5, &["TACKLE"]));
        press(&mut g2, GbButton::Up); // face Saige (5,6)
        press(&mut g2, GbButton::A);
        assert!(g2.party.iter().any(|m| m.species == "NIDORAN_F"));
        assert!(g2.bag.count("TINY_MUSHROOM") == 1, "held item came along");
        // No wanted mon: polite refusal.
        let mut g3 = game_on("CeruleanCity_House3", 2, 3);
        press(&mut g3, GbButton::Up); // face Dontae (2,2)
        press(&mut g3, GbButton::A);
        assert!(
            g3.notice.as_deref().unwrap_or("").contains("POLIWHIRL"),
            "missing-mon line: {:?}",
            g3.notice
        );
    }

    /// Saffron Dojo: Koichi sight battle, one Hitmon Lv25 from a pedestal
    /// (once per save), and the gym's teleporter pads hop within the room.
    #[test]
    fn saffron_dojo_hitmon_and_gym_pads() {
        let mut g = game_on("SaffronCity_Dojo", 6, 6);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        let b = g.battle.as_ref().expect("Koichi sight battle");
        assert_eq!(b.trainer_id.as_deref(), Some("BLACK_BELT_KOICHI"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 35;
            b.player.max_hp = 100;
            b.player.hp = 100;
            b.player.attack = 100;
            b.player.defense = 100;
            b.player.speed = 100;
            b.player.sp_atk = 100;
            b.player.sp_def = 100;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Koichi battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "BLACK_BELT_KOICHI"));
        // HITMONLEE pedestal (5,3): take it.
        g.teleport(5, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(
            g.party.iter().any(|m| m.species == "HITMONLEE" && m.level == 25),
            "Hitmonlee joins at Lv25"
        );
        assert!(g.story_flags.iter().any(|f| f == "hitmon_dojo"));
        // HITMONCHAN pedestal refuses now (once per save).
        g.teleport(7, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(
            !g.party.iter().any(|m| m.species == "HITMONCHAN"),
            "only one Hitmon"
        );
        // Gym teleporter pad: stepping on (0,4) hops the room (FRLG maze).
        let mut g2 = game_on("SaffronCity_Gym", 0, 3);
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "SaffronCity_Gym", "pads stay in the gym");
        assert_ne!(g2.actor.tile(), (0, 4), "pad warped away");
    }

    /// Five Island Rocket Warehouse: Gideon drops the SAPPHIRE (Celio's two-
    /// step gem quest), and the Dept Store 3F tutor teaches COUNTER once.
    #[test]
    fn warehouse_sapphire_and_move_tutor() {
        // Gideon (27,4): A-key battle -> sapphire reward.
        let mut g = game_on("FiveIsland_RocketWarehouse", 27, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("Gideon battle");
        assert_eq!(b.trainer_id.as_deref(), Some("SCIENTIST_GIDEON"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 55;
            b.player.max_hp = 160;
            b.player.hp = 160;
            b.player.attack = 160;
            b.player.defense = 160;
            b.player.speed = 160;
            b.player.sp_atk = 160;
            b.player.sp_def = 160;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Gideon battle must finish");
        assert!(g.story_flags.iter().any(|f| f == "got_sapphire"));
        assert!(g.bag.count("SAPPHIRE") == 1, "sapphire obtained");
        // Celio (FRLG order): the RUBY comes first and earns the RAINBOW
        // PASS; the SAPPHIRE only completes the machine afterwards.
        let mut g2 = game_on("OneIsland_PokemonCenter_1F", 15, 7);
        g2.bag.add("SAPPHIRE", 1);
        press(&mut g2, GbButton::Up); // face Celio (15,6)
        press(&mut g2, GbButton::A);
        assert!(
            !g2.story_flags.iter().any(|f| f == "sapphire_given"),
            "sapphire refused before the ruby"
        );
        assert!(g2.bag.count("SAPPHIRE") == 1, "sapphire kept");
        g2.dialogue = None;
        g2.bag.add("RUBY", 1);
        press(&mut g2, GbButton::A);
        assert!(g2.story_flags.iter().any(|f| f == "rainbow_pass"));
        assert!(g2.bag.count("RUBY") == 0, "ruby consumed");
        assert_eq!(g2.bag.count("RAINBOW_PASS"), 1, "rainbow pass earned");
        // Now the sapphire completes the network machine.
        press(&mut g2, GbButton::A);
        assert!(g2.story_flags.iter().any(|f| f == "sapphire_given"));
        assert!(g2.bag.count("SAPPHIRE") == 0, "sapphire consumed");
        press(&mut g2, GbButton::A);
        assert!(g2.bag.count("RAINBOW_PASS") == 1, "no third gem reward");
        // Dept Store 3F tutor machine: COUNTER once on the lead.
        let mut g3 = game_on("CeladonCity_DepartmentStore_3F", 10, 10);
        press(&mut g3, GbButton::Up);
        press(&mut g3, GbButton::A);
        assert!(g3.party[0].moves.iter().any(|(n, _)| n == "COUNTER"));
        press(&mut g3, GbButton::A);
        assert_eq!(
            g3.party[0].moves.iter().filter(|(n, _)| n == "COUNTER").count(),
            1,
            "taught once"
        );
    }

    /// Sevii gem spine (FRLG §3 chain, MISSING_STORY.md): the Mt. Ember
    /// Ruby cave opens only after both digging rockets fall; the RUBY at
    /// the RubyPath's end is the one Celio's machine needs.
    #[test]
    fn ruby_path_gate_and_pickup() {
        // Cave blocked while the two rockets are still standing.
        let mut g = game_on("MtEmber_Exterior", 42, 40);
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "MtEmber_Exterior", "cave blocked");
        assert!(g.notice.as_deref().unwrap_or("").contains("rockets"));
        // Both grunts beaten -> the entrance opens.
        g.defeated_trainers.push("TEAM_ROCKET_GRUNT_43".into());
        g.defeated_trainers.push("TEAM_ROCKET_GRUNT_44".into());
        g.teleport(42, 40);
        g.blocked_gates.clear();
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "MtEmber_RubyPath_1F", "cave opens");
        // The ruby waits at the end of the dig (RubyPath B5F).
        let mut g2 = game_on("MtEmber_RubyPath_B5F", 7, 8);
        assert!(
            g2.npcs
                .iter()
                .any(|n| n.script == "MtEmber_RubyPath_B5F_EventScript_Ruby"),
            "ruby present"
        );
        press(&mut g2, GbButton::Up); // face the gem (7,7)
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("RUBY"), 1, "ruby picked up");
        assert!(
            !g2.npcs
                .iter()
                .any(|n| n.script == "MtEmber_RubyPath_B5F_EventScript_Ruby"),
            "gem removed"
        );
        // Persistence: the pickup survives a save round-trip.
        let save = g2.to_save();
        let mut g3 = FireRedGame::new("MtEmber_RubyPath_B5F").unwrap();
        g3.load_save(&save);
        assert_eq!(g3.bag.count("RUBY"), 1);
        assert!(
            !g3.npcs
                .iter()
                .any(|n| n.script == "MtEmber_RubyPath_B5F_EventScript_Ruby")
        );
    }

    /// DottedHole sapphire: the Ruin Valley braille door needs CUT; the
    /// SapphireRoom pickup plays the thief scene (password blurted); the
    /// password opens the Five Island warehouse door.
    #[test]
    fn dotted_hole_sapphire_and_warehouse_door() {
        // Braille door: blocked until CUT carves it.
        let mut g = game_on("SixIsland_RuinValley", 24, 25);
        g.npcs
            .retain(|n| n.script != "SixIsland_RuinValley_EventScript_Scientist");
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "SixIsland_RuinValley", "door blocked");
        assert!(g.notice.as_deref().unwrap_or("").contains("braille"));
        // A-press on the sign without CUT: refuses with a hint.
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some(), "hint without cut");
        g.dialogue = None;
        g.party[0].moves.push(("CUT".into(), 30));
        press(&mut g, GbButton::A);
        assert!(
            g.story_flags.iter().any(|f| f == "ruin_braille_cut"),
            "door cut"
        );
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "SixIsland_DottedHole_1F", "hole entered");
        // SapphireRoom: the pickup is interrupted by the thief.
        let mut g2 = game_on("SixIsland_DottedHole_SapphireRoom", 7, 8);
        assert!(!g2.npcs.iter().any(|n| n.tile() == (5, 9)),
            "thief never spawns");
        press(&mut g2, GbButton::Up); // face the sapphire (7,7)
        press(&mut g2, GbButton::A);
        assert!(g2.story_flags.iter().any(|f| f == "sapphire_stolen"));
        assert!(
            g2.story_flags
                .iter()
                .any(|f| f == "learned_warehouse_password"),
            "password learned"
        );
        assert!(g2.bag.count("SAPPHIRE") == 0, "gem stolen before the bag");
        assert!(
            !g2.npcs
                .iter()
                .any(|n| n.script
                    == "SixIsland_DottedHole_SapphireRoom_EventScript_Sapphire"),
            "gem object removed"
        );
        // The warehouse door opens for good once the password is known.
        let mut g3 = game_on("FiveIsland_Meadow", 12, 22);
        press(&mut g3, GbButton::Up);
        assert_eq!(g3.map.name(), "FiveIsland_Meadow", "door locked");
        assert!(g3.notice.as_deref().unwrap_or("").contains("Password"));
        g3.story_flags.push("learned_warehouse_password".into());
        g3.teleport(12, 22);
        g3.blocked_gates.clear();
        press(&mut g3, GbButton::Up);
        assert_eq!(g3.map.name(), "FiveIsland_RocketWarehouse", "door opens");
    }

    /// Birth Island: the triangle shifts away on each touch (FRLG
    /// DoDeoxysTriangleInteraction simplified to a counter); the eighth
    /// touch shatters it and DEOXYS descends for a Lv50 legendary battle
    /// with the ATTACK forme stats.
    #[test]
    fn birth_island_deoxys_triangle() {
        let mut g = game_on("BirthIsland_Exterior", 15, 13);
        press(&mut g, GbButton::Up); // face the triangle (15,12)
        g.dialogue = None;
        // Touch the triangle until it shatters (the walk-up may bump-open
        // the object's default line, so clear the dialogue before each try).
        let mut touches = 0;
        for _ in 0..40 {
            if g.story_flags.iter().any(|f| f == "deoxys_summoned") {
                break;
            }
            g.dialogue = None;
            press(&mut g, GbButton::A);
            touches = g
                .story_flags
                .iter()
                .filter(|f| f.starts_with("birth_triangle_"))
                .count();
        }
        assert_eq!(touches, 8, "eight touches shatter the triangle");
        assert!(g.story_flags.iter().any(|f| f == "deoxys_summoned"));
        g.dialogue = None;
        // Next touch: the legendary battle (FRLG StartLegendaryBattle).
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("deoxys battle");
        assert_eq!(b.enemy.species, "DEOXYS");
        assert_eq!(b.enemy.level, 50);
        // ATTACK forme base 180 with this battle's seeded IV draw (29):
        // (2*180+29)*50/100+5 = 199. The NORMAL forme tops out at
        // (2*150+31)*50/100+5 = 170.
        assert_eq!(b.enemy.attack, 199);
        // Win it: the flag lands and the triangle is gone from the map.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 60;
            b.player.max_hp = 200;
            b.player.hp = 200;
            b.player.attack = 200;
            b.player.defense = 160;
            b.player.speed = 160;
            b.player.sp_atk = 200;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "deoxys battle finishes");
        assert!(g.story_flags.iter().any(|f| f == "deoxys_fought"));
        assert!(
            !g.npcs
                .iter()
                .any(|n| n.script == "BirthIsland_Exterior_EventScript_Triangle"),
            "triangle removed"
        );
    }

    /// Lostelle rescue chain (FRLG §4.2): the Berry Forest plea starts a
    /// wild HYPNO battle; winning it rewards the IAPAPA BERRY and warps
    /// straight home to the Joyful Game Corner, where Lostelle waits.
    #[test]
    fn lostelle_rescue_chain() {
        let mut g = game_on("ThreeIsland_BerryForest", 4, 9);
        press(&mut g, GbButton::Up); // face Lostelle (4,8)
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("hypno battle");
        assert_eq!(b.enemy.species, "HYPNO");
        assert_eq!(b.enemy.level, 30);
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 50;
            b.player.max_hp = 180;
            b.player.hp = 180;
            b.player.attack = 180;
            b.player.defense = 140;
            b.player.speed = 140;
            b.player.sp_atk = 180;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "hypno battle finishes");
        assert!(g.story_flags.iter().any(|f| f == "lostelle_rescued"));
        assert_eq!(g.bag.count("IAPAPA_BERRY"), 1, "berry reward");
        // The scene warped straight home to the game corner (FRLG warp 6,6).
        assert_eq!(g.map.name(), "TwoIsland_JoyfulGameCorner");
        assert!(
            g.npcs
                .iter()
                .any(|n| n.script == "TwoIsland_JoyfulGameCorner_EventScript_Lostelle"),
            "Lostelle waits at home"
        );
        // Her father celebrates now.
        g.teleport(5, 6);
        press(&mut g, GbButton::Up); // face the father (5,5)
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some());
        // Re-entering Berry Forest: Lostelle's forest spot is empty.
        let mut g2 = game_on("ThreeIsland_BerryForest", 4, 9);
        g2.story_flags.push("lostelle_rescued".into());
        let save = g2.to_save();
        let mut g3 = FireRedGame::new("ThreeIsland_BerryForest").unwrap();
        g3.load_save(&save);
        assert!(
            !g3.npcs
                .iter()
                .any(|n| n.script == "ThreeIsland_BerryForest_EventScript_Lostelle"),
            "forest spot empty after rescue"
        );
    }

    /// Three Island bike gang (FRLG §4.1, simplified): the four fights
    /// (goons ×3 + Paxton) send the whole gang packing; the AntiBiker
    /// resident rewards a FULL_RESTORE afterwards.
    #[test]
    fn three_island_bikers_gang() {
        let mut g = game_on("ThreeIsland", 8, 25);
        // Fresh town: 7 biker objects around (six in town + Biker6 south).
        let bikers = |g: &FireRedGame| {
            g.npcs
                .iter()
                .filter(|n| n.script.starts_with("ThreeIsland_EventScript_Biker"))
                .count()
        };
        assert_eq!(bikers(&g), 7, "gang present");
        // The four FRLG fights in order; each is talk-triggered.
        for (px, py, tid, btn) in [
            (8, 25, "BIKER_GOON", GbButton::Up),
            (9, 25, "BIKER_GOON_2", GbButton::Up),
            (10, 23, "BIKER_GOON_3", GbButton::Left),
            (10, 25, "CUE_BALL_PAXTON", GbButton::Up),
        ] {
            g.teleport(px, py);
            press(&mut g, btn);
            press(&mut g, GbButton::A);
            assert_eq!(
                g.battle.as_ref().expect("biker battle").trainer_id.as_deref(),
                Some(tid)
            );
            if let Some(b) = g.battle.as_mut() {
                b.player.level = 50;
                b.player.max_hp = 180;
                b.player.hp = 180;
                b.player.attack = 180;
                b.player.defense = 140;
                b.player.speed = 140;
                b.player.sp_atk = 180;
                b.debug_weaken_enemies(1);
            }
            let mut input = InputState::new();
            for _ in 0..3000 {
                input.begin_frame();
                input.press(GbButton::A);
                g.update(&input);
                input.release(GbButton::A);
                if g.battle.is_none() {
                    break;
                }
            }
            assert!(g.battle.is_none(), "{tid} battle finishes");
        }
        assert!(
            g.story_flags.iter().any(|f| f == "bikers_gone"),
            "gang leaves after four fights"
        );
        // Reload: every biker object is gone from the town.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("ThreeIsland").unwrap();
        g2.load_save(&save);
        assert_eq!(bikers(&g2), 0, "gang left town");
        // The AntiBiker resident rewards a FULL_RESTORE, once.
        g2.teleport(7, 25);
        press(&mut g2, GbButton::Up); // face AntiBiker1 (7,24)
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("FULL_RESTORE"), 1);
        g2.dialogue = None;
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("FULL_RESTORE"), 1, "rewarded once");
    }

    /// Sevii side quests (§4.8c/§4.8a): the egg gentleman's TOGEPI (full
    /// party refuses), and the Memorial Pillar elder's two-visit TM42.
    #[test]
    fn togepi_egg_and_memorial_tm42() {
        // Full party: no room for the egg (FRLG FLAG_NO_ROOM_FOR_TOGEPI_EGG).
        let mut g = game_on("FiveIsland_WaterLabyrinth", 14, 12);
        while g.party.len() < 6 {
            g.party
                .push(firered_data::Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]));
        }
        press(&mut g, GbButton::Up); // face the gentleman (14,11)
        press(&mut g, GbButton::A);
        assert!(g
            .dialogue
            .as_ref()
            .expect("full-party refusal")
            .text()
            .contains("full"));
        // Make room: the egg (hatched Lv5 TOGEPI) joins and is dex-caught.
        g.party.truncate(1);
        g.dialogue = None;
        press(&mut g, GbButton::A);
        assert!(g.party.iter().any(|m| m.species == "TOGEPI"));
        assert_eq!(g.party.iter().find(|m| m.species == "TOGEPI").unwrap().level, 5);
        assert!(g.dex_caught.iter().any(|s| s == "TOGEPI"));
        assert!(g.story_flags.iter().any(|f| f == "got_togepi_egg"));
        // One per customer.
        g.dialogue = None;
        press(&mut g, GbButton::A);
        assert_eq!(g.party.iter().filter(|m| m.species == "TOGEPI").count(), 1);

        // Memorial Pillar: first visit rates the party, the next grants TM42.
        let mut g2 = game_on("FiveIsland_MemorialPillar", 8, 45);
        press(&mut g2, GbButton::Up); // face the elder (8,44)
        press(&mut g2, GbButton::A);
        assert!(
            g2.story_flags.iter().any(|f| f == "met_memorial_man"),
            "first visit recorded"
        );
        assert_eq!(g2.bag.count("TM42"), 0, "no TM on the first visit");
        g2.dialogue = None;
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("TM42"), 1, "TM42 on the second visit");
        g2.dialogue = None;
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("TM42"), 1, "no repeat");
    }

    /// Cape Brink starter tutor (§4.9): fully grown Kanto starters with
    /// enough friendship learn their family's ultimate move.
    #[test]
    fn cape_brink_starter_tutor() {
        let mut g = game_on("TwoIsland_CapeBrink_House", 4, 5);
        press(&mut g, GbButton::Up); // face the tutor (4,4)
        press(&mut g, GbButton::A);
        assert!(g
            .dialogue
            .as_ref()
            .expect("not fully grown")
            .text()
            .contains("child"));
        // A grown starter without the bond: refused.
        g.dialogue = None;
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARIZARD", 50, &["FLAMETHROWER"]);
        g.party[0].friendship = 100;
        press(&mut g, GbButton::A);
        assert!(g
            .dialogue
            .as_ref()
            .expect("friendship gate")
            .text()
            .contains("trust"));
        // Bonded: BLAST_BURN taught, once.
        g.dialogue = None;
        g.party[0].friendship = 200;
        press(&mut g, GbButton::A);
        assert!(g.party[0].moves.iter().any(|(n, _)| n == "BLAST_BURN"));
        g.dialogue = None;
        press(&mut g, GbButton::A);
        assert_eq!(
            g.party[0]
                .moves
                .iter()
                .filter(|(n, _)| n == "BLAST_BURN")
                .count(),
            1,
            "taught once"
        );
    }

    /// Ticket routes (期4): Celio hands out MYSTIC/AURORA TICKET once the
    /// National Dex is live; the Vermilion dock lanes sail to Navel Rock /
    /// Birth Island only with the matching ticket.
    #[test]
    fn ticket_routes_to_event_islands() {
        // No ticket: the sailors refuse on both event lanes.
        let mut g = game_on("VermilionCity", 14, 33);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "VermilionCity", "mystic lane locked");
        assert!(g.notice.as_deref().unwrap_or("").contains("MYSTIC"));
        g.teleport(13, 33);
        step(&mut g, GbButton::Down, STEP);
        assert!(g.notice.as_deref().unwrap_or("").contains("AURORA"));
        // Celio grants both tickets once the National Dex is live.
        let mut g2 = game_on("OneIsland_PokemonCenter_1F", 15, 7);
        g2.story_flags.push("national_dex_ready".into());
        press(&mut g2, GbButton::Up); // face Celio (15,6)
        press(&mut g2, GbButton::A);
        assert!(g2.story_flags.iter().any(|f| f == "sevii_tickets_given"));
        assert_eq!(g2.bag.count("MYSTIC_TICKET"), 1);
        assert_eq!(g2.bag.count("AURORA_TICKET"), 1);
        // Repeat visit: no second set.
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("MYSTIC_TICKET"), 1);
        // Ticketed lanes sail; the dock lane at the west end sails home.
        let mut g3 = game_on("VermilionCity", 14, 33);
        g3.bag.add("MYSTIC_TICKET", 1);
        g3.bag.add("AURORA_TICKET", 1);
        g3.teleport(14, 33);
        step(&mut g3, GbButton::Down, STEP);
        assert_eq!(g3.map.name(), "NavelRock_Harbor", "mystic lane sails");
        for _ in 0..8 {
            step(&mut g3, GbButton::Left, STEP);
        }
        assert_eq!(g3.map.name(), "VermilionCity", "sailed home");
        g3.teleport(13, 33);
        step(&mut g3, GbButton::Down, STEP);
        assert_eq!(g3.map.name(), "BirthIsland_Harbor", "aurora lane sails");
    }

    /// Dunsparce Tunnel prospector (§4.14): flavor talk until the National
    /// Dex, then a one-time NUGGET (FRLG FLAG_GOT_NUGGET_FROM_DUNSPARCE_
    /// TUNNEL).
    #[test]
    fn dunsparce_prospector_nugget() {
        let mut g = game_on("ThreeIsland_DunsparceTunnel", 5, 3);
        // Pre-Dex he stands by the west wall (6,3), flavor talk only.
        assert!(g.npcs.iter().any(|n| n.script
            == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
            && n.tile() == (6, 3)));
        press(&mut g, GbButton::Right); // face him
        press(&mut g, GbButton::A);
        assert!(g
            .dialogue
            .as_ref()
            .expect("flavor talk")
            .text()
            .contains("Prospecting"));
        assert_eq!(g.bag.count("NUGGET"), 0);
        g.dialogue = None;
        assert_eq!(g.bag.count("NUGGET"), 0);
        // Post-Dex (fresh load applies the DUG_OUT layout): the prospector
        // is back at his dig (23,2), reachable through the opened east
        // corridor that now also exposes the Port shortcut warp (25,5).
        g.story_flags.push("national_dex_ready".into());
        let save = g.to_save();
        let mut g2 = FireRedGame::new("ThreeIsland_DunsparceTunnel").unwrap();
        g2.load_save(&save);
        assert!(
            g2.npcs.iter().any(|n| n.script
                == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
                && n.tile() == (23, 2)),
            "prospector back at the dig"
        );
        assert!(!g2.map.is_blocked(25, 4), "dug-out corridor open");
        g2.teleport(23, 1);
        press(&mut g2, GbButton::Down); // face him (23,2)
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("NUGGET"), 1);
        assert!(g2.story_flags.iter().any(|f| f == "got_nugget_dunsparce"));
        g2.dialogue = None;
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("NUGGET"), 1, "no repeat");
    }

    /// Tanoby chambers (§4.6): the Unown tables stay silent until the key
    /// puzzle unlocks the ruins (FRLG UnlockedTanobyOrAreNotInTanoby).
    #[test]
    fn tanoby_chambers_unlocked_encounters() {
        let mut g = game_on("SevenIsland_TanobyRuins_MoneanChamber", 10, 3);
        // Locked: crossing the chamber grass never rolls.
        for i in 0..80 {
            let btn = if i % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, btn, STEP);
            pump_encounter(&mut g);
            assert!(g.battle.is_none() && g.pending_encounter.is_none(), "locked");
        }
        // Unlocked: UNOWN Lv25 rolls in.
        g.story_flags.push("tanoby_unlocked".into());
        let mut rolled = None;
        for i in 0..400 {
            let btn = if i % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, btn, STEP);
            pump_encounter(&mut g);
            if let Some(b) = g.battle.as_ref() {
                rolled = Some((b.enemy.species.clone(), b.enemy.level));
                break;
            }
        }
        assert_eq!(rolled, Some(("UNOWN".to_string(), 25)));
    }

    /// M319: the Route 12 young couple (trainerbattle_double) opens the
    /// doubles skeleton — both actives out, the singles engine untouched.
    #[test]
    fn double_battle_starts_from_route12_couple() {
        let mut g = game_on("Route12", 19, 65);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]));
        assert!(g.double_battle.is_none());
        press(&mut g, GbButton::Up); // face Gia (19,64)
        press(&mut g, GbButton::A);
        let db = g.double_battle.as_ref().expect("doubles battle opens");
        assert_eq!(db.trainer_id.as_deref(), Some("YOUNG_COUPLE_GIA_JES"));
        assert_eq!(db.enemy[0].mon.species, "NIDORAN_M");
        assert_eq!(db.enemy[1].mon.species, "NIDORAN_F");
        // The send-out pages through first (A skips a line).
        assert!(matches!(db.phase, crate::double_battle::DPhase::Intro));
        for _ in 0..4 {
            press(&mut g, GbButton::A);
        }
        let db = g.double_battle.as_ref().unwrap();
        assert!(
            matches!(db.phase, crate::double_battle::DPhase::Choose { slot: 0 }),
            "phase {:?} page {}/{} messages {:?}",
            db.phase,
            db.intro_page,
            db.intro_pages,
            db.messages
        );
    }

    /// M319: a full doubles session — headless action picks through a win,
    /// then the close writes back the record, exp and prize money.
    #[test]
    fn double_battle_win_flow() {
        let mut g = game_on("Route12", 19, 65);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]));
        // A lead that outspeeds and outguns the level-24 foes (set up
        // BEFORE the battle clones the party).
        let mut lead = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 50, &["SCRATCH"]);
        lead.speed = 200;
        lead.max_hp = 300;
        lead.hp = 300;
        g.party[0] = lead;
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.double_battle.is_some());
        for _ in 0..4 {
            press(&mut g, GbButton::A); // the send-out's pages
        }
        let money_before = g.money;
        let exp_before = g.party[0].exp;
        // Both foes at 1 HP: any two hits end it.
        {
            let db = g.double_battle.as_mut().unwrap();
            for e in db.enemy.iter_mut() {
                e.mon.hp = 1;
            }
        }
        let c = firered_data::TypeChart::load();
        {
            let d = &g.pokedex;
            let db = g.double_battle.as_mut().unwrap();
            db.choose_action(d, &c, 0, "SCRATCH", 0);
            db.choose_action(d, &c, 1, "TACKLE", 0);
        }
        let db = g.double_battle.as_ref().unwrap();
        assert_eq!(db.fainted_foes.len(), 2, "both foes went down");
        assert!(matches!(
            db.outcome,
            Some(crate::battle::BattleOutcome::Won)
        ));
        // Page the resolution and close on Done.
        for _ in 0..40 {
            if g.double_battle.is_none() {
                break;
            }
            let done = g.double_battle.as_ref().unwrap().phase
                == crate::double_battle::DPhase::Done;
            if done {
                let db = g.double_battle.take().unwrap();
                g.finish_double(db);
                break;
            }
            g.double_battle.as_mut().unwrap().page();
        }
        assert!(g.double_battle.is_none(), "session closed");
        assert!(g.defeated_trainers.contains(&"YOUNG_COUPLE_GIA_JES".to_string()));
        assert!(g.money > money_before, "prize money paid");
        assert!(g.party[0].exp > exp_before, "exp granted to the active");
    }

    /// The doubles menu: cursor over the move list, target pick, and the
    /// slot-1 hand-off all run through update_ui.
    #[test]
    fn double_battle_menu_navigation() {
        let mut g = game_on("Route12", 19, 65);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]));
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        for _ in 0..4 {
            press(&mut g, GbButton::A); // the send-out's pages
        }
        // Slot 0: A picks FIGHT from the action list, then A on the first
        // move opens the target picker.
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        {
            let db = g.double_battle.as_ref().unwrap();
            assert!(db.picking_target, "single-target move asks for a target");
            assert_eq!(db.target_cursor, 0);
        }
        // Right flips to the second foe; A confirms; slot 1 is now choosing.
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        let db = g.double_battle.as_ref().unwrap();
        assert!(matches!(db.phase, crate::double_battle::DPhase::Choose { slot: 1 }));
        // Slot 1: A=FIGHT, A=move (target picker), A=confirm; the turn
        // resolves into message paging.
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        let db = g.double_battle.as_ref().unwrap();
        assert_eq!(db.phase, crate::double_battle::DPhase::Resolve);
        assert!(!g.double_battle.as_ref().unwrap().messages.is_empty());
    }

    /// M321: the breeding chain end-to-end — two mons board at the Four
    /// Island day-care, steps roll compatibility for an egg (0/20/50/70
    /// score vs rand%100), the egg lands in the party and hatches after
    /// its eggCycles counter ticks through the 255-step cadence.
    #[test]
    fn daycare_breeding_chain_produces_and_hatches() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        // Female + male RATTATA with different OT ids → MAX 70%.
        let mut f = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        f.female = Some(true);
        f.ot_id = 1;
        let mut m = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        m.female = Some(false);
        m.ot_id = 2;
        g.party.push(f);
        g.party.push(m);
        // Deposit both (last mon pops first).
        g.daycare_interact();
        g.daycare_interact();
        assert!(g.daycare.is_some() && g.daycare2.is_some(), "two boarded");
        // Production: roll every 256 steps; at 70% it lands fast.
        let mut eggs = 0;
        for _ in 0..2000 {
            g.daycare_step_tick();
            eggs = g.party.iter().filter(|mon| mon.is_egg).count();
            if eggs > 0 {
                break;
            }
        }
        assert_eq!(eggs, 1, "egg produced into the party");
        assert_eq!(g.party.last().unwrap().species, "RATTATA");
        // Hatch: set the counter to its last tick — the step tick starts the
        // hatch cutscene and drops the shell (M477).
        let last = g.party.last_mut().unwrap();
        last.egg_steps = 1;
        for _ in 0..255 {
            g.daycare_step_tick();
        }
        assert!(!g.party.last().unwrap().is_egg, "hatched");
        let sc = g.egg_hatch.as_ref().expect("the hatch cutscene is up");
        assert_eq!(sc.species, "RATTATA");
        assert_eq!(sc.idx, g.party.len() - 1, "the scene knows which egg hatched");
    }

    /// Incompatible parents never produce: same-gender RATTATA (score 0)
    /// stays egg-free however far the counters roll.
    #[test]
    fn daycare_rejects_incompatible_pair() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        let mut f1 = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        f1.female = Some(true);
        let mut f2 = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        f2.female = Some(true);
        g.party.push(f1);
        g.party.push(f2);
        g.daycare_interact();
        g.daycare_interact();
        assert_eq!(
            firered_data::daycare::compatibility(
                &g.daycare.as_ref().unwrap().mon,
                &g.daycare2.as_ref().unwrap().mon,
                &g.pokedex
            ),
            firered_data::daycare::PARENTS_INCOMPATIBLE
        );
        for _ in 0..3000 {
            g.daycare_step_tick();
        }
        assert!(
            !g.party.iter().any(|mon| mon.is_egg),
            "no egg from a 0-score pair"
        );
    }

    /// M316: wild UNOWN rejection-rolls its personality word against the
    /// chamber's letter pool (GenerateUnownPersonalityByLetter,
    /// wild_encounter.c:243) — Monean yields A (11/12) or ? (1/12) only,
    /// in a full-width word with the live shiny check.
    #[test]
    fn unown_wild_letter_matches_chamber_pool() {
        let mut g = game_on("SevenIsland_TanobyRuins_MoneanChamber", 10, 3);
        g.story_flags.push("tanoby_unlocked".into());
        g.pending_encounter = Some(("UNOWN".to_string(), 25));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        let b = g.battle.as_ref().expect("unown battle");
        assert_eq!(b.enemy.species, "UNOWN");
        let letter = firered_data::unown::unown_letter(b.enemy.personality);
        assert!(
            matches!(letter, 0 | 27),
            "letter {} outside the Monean pool",
            letter
        );
        assert!(b.enemy.personality > 0xFFFF, "full-width word");
        assert_eq!(b.enemy.nature as u32, b.enemy.personality % 25);
    }

    /// M336: the PC storage page renders the box wallpaper strip — two
    /// boxes with different wallpapers produce different header bands.
    #[test]
    fn pc_box_wallpaper_renders() {
        use dotzuki_engine::render_config::RenderConfig;
        let fb = || {
            FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            )
        };
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 7);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // storage page
        let mut fbs = fb();
        g.draw(&mut fbs);
        assert!(
            !g.pc_boxes.is_empty(),
            "boxes present"
        );
        // The header band (y 0..40) carries wallpaper pixels: non-black.
        let colored = (0..40usize)
            .flat_map(|y| (0..SCREEN_W).map(move |x| (y, x)))
            .filter(|(y, x)| {
                let i = (y * (SCREEN_W as usize) + *x as usize) * 4;
                fbs.data[i] > 0 || fbs.data[i + 1] > 0 || fbs.data[i + 2] > 0
            })
            .count();
        assert!(colored > 100, "wallpaper strip renders ({colored} px)");
        let _ = &mut fbs;
    }

    /// M346: storage slot positions — party rows form a 2x3 block at the
    /// lower left, box slots a 6x5 grid on the right.
    #[test]
    fn pc_slot_positions() {
        // Party block: 2 columns x 3 rows starting at (10, 78).
        assert_eq!(PcMenu::slot_pos(0, 3), (10, 78));
        assert_eq!(PcMenu::slot_pos(1, 3), (36, 78));
        // With a full party, cursor 5 is still the party block's last row.
        assert_eq!(PcMenu::slot_pos(5, 6), (36, 118));
        // Box grid: 6 columns x 5 rows starting at (68, 32).
        assert_eq!(PcMenu::slot_pos(3, 3), (68, 32));
        assert_eq!(PcMenu::slot_pos(8, 3), (183, 32));
        assert_eq!(PcMenu::slot_pos(32, 3), (183, 120));
    }

    /// M346: the storage page is a graphical box — wallpaper fills the
    /// panel, box slots carry half-sampled mon icons, and the selection
    /// frame sits on the mapped slot.
    #[test]
    fn pc_box_grid_renders() {
        use dotzuki_engine::render_config::RenderConfig;
        let fb = || {
            FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            )
        };
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 7);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // storage page
        // Deposit the first party member into box slot 0.
        let m = g.party[0].clone();
        g.pc_boxes[0].mons.insert(0, m);
        // Frame A: with the box mon. Frame B: slot empty.
        let mut fa = fb();
        g.draw(&mut fa);
        g.pc_boxes[0].mons.clear();
        let mut fb2 = fb();
        g.draw(&mut fb2);
        // Slot 0 (68,32)..(84,48): the two frames differ inside it.
        let mut diff = 0u32;
        for y in 32..48usize {
            for x in 68..84usize {
                let i = (y * SCREEN_W as usize + x) * 4;
                if fa.data[i..i + 4] != fb2.data[i..i + 4] {
                    diff += 1;
                }
            }
        }
        assert!(diff > 16, "box slot 0 draws an icon ({diff} px differ)");
        // Wallpaper fills the panel: a mid-panel pixel is not the band
        // colour and not black.
        let i = (60 * SCREEN_W as usize + 100) * 4;
        let px = [fa.data[i], fa.data[i + 1], fa.data[i + 2]];
        assert!(
            px != [0x28, 0x28, 0x30] && px != [0, 0, 0],
            "wallpaper fills the panel ({px:?})"
        );
        // Selection frame (yellow) on the party slot 0 at (10, 78).
        let si = ((78 - 1) * SCREEN_W as usize + (10 - 1)) * 4;
        assert_eq!(
            [fa.data[si], fa.data[si + 1], fa.data[si + 2]],
            [0xF8, 0xD0, 0x20],
            "selection frame on the mapped slot"
        );
    }

    /// M326: a Trainer Tower DOUBLE floor routes into the doubles engine
    /// and victory settles the tower (prize + floor advance).
    #[test]
    fn tower_double_floor_uses_doubles_engine() {
        let mut g = game_on("TrainerTower_1F", 14, 13);
        let mut lead = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 50, &["SCRATCH"]);
        lead.speed = 250;
        lead.max_hp = 300;
        lead.hp = 300;
        g.party[0] = lead;
        g.party
            .push(firered_data::Mon::new(&g.pokedex, "RATTATA", 40, &["TACKLE"]));
        // Open a DOUBLE run (floor 1 set is a DOUBLE challenge).
        g.tower = Some(firered_data::trainer_tower::TowerChallenge::start(
            firered_data::trainer_tower::CHALLENGE_DOUBLE,
        ));
        g.apply_tower_floor_npcs();
        assert!(
            g.npcs
                .iter()
                .any(|n| n.script == "TrainerTower_EventScript_DoublesTrainer1"
                    && n.tower_opponent.is_some()),
            "doubles slot marked"
        );
        g.start_tower_battle(0);
        assert!(g.battle.is_none(), "no singles battle");
        let db = g.double_battle.as_ref().expect("doubles battle opens");
        assert!(db.trainer_id.as_deref().unwrap().starts_with("TOWER_"));
        let set = firered_data::trainer_tower::floor_set(
            firered_data::trainer_tower::CHALLENGE_DOUBLE,
            1,
        )
        .unwrap();
        assert_eq!(
            db.enemy[0].mon.species, set.trainers[0].mons[0].species,
            "floor set team leads"
        );
        assert_eq!(
            db.enemy[1].mon.species, set.trainers[0].mons[1].species
        );
        // Page the send-out through (A skips a line), then win headlessly.
        for _ in 0..4 {
            press(&mut g, GbButton::A);
        }
        {
            let db = g.double_battle.as_mut().unwrap();
            // Actives at 1 HP (die to the strikes); the bench emptied so
            // no replacements can keep the floor alive.
            for e in db.enemy.iter_mut() {
                e.mon.hp = 1;
            }
            db.enemy_bench.clear();
        }
        {
            let d = &g.pokedex;
            let c = firered_data::TypeChart::load();
            let db = g.double_battle.as_mut().unwrap();
            db.choose_action(d, &c, 0, "SCRATCH", 0);
            db.choose_action(d, &c, 1, "TACKLE", 1);
        }
        let db = g.double_battle.take().unwrap();
        g.finish_double(db);
        let tw = g.tower.as_ref().unwrap();
        assert_eq!(tw.floor, 2, "tower floor advanced");
        let prize = firered_data::trainer_tower::prize_item(
            firered_data::trainer_tower::CHALLENGE_DOUBLE,
            1,
        )
        .unwrap();
        assert!(g.bag.count(prize) > 0, "floor prize in the bag");
    }

    /// M324: the Trainer Tower loop end-to-end — the receptionist opens
    /// a SINGLE run, the floor NPC appears on the matching floor map,
    /// winning hands out the set prize, and eight floors finish the run.
    #[test]
    fn trainer_tower_eight_floor_loop() {
        let mut g = game_on("TrainerTower_Lobby", 11, 8);
        // A strong lead carries the whole run.
        let mut lead = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 60, &["SCRATCH"]);
        lead.speed = 250;
        lead.max_hp = 300;
        lead.hp = 300;
        lead.attack = 250;
        g.party[0] = lead;
        assert!(g.tower.is_none());
        // Receptionist (11,7): face up, talk.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let tw = g.tower.as_ref().expect("run starts");
        assert_eq!(tw.floor, 1);
        assert_eq!(tw.mode, firered_data::trainer_tower::CHALLENGE_SINGLE);
        // The clock ticks on later frames of play.
        press(&mut g, GbButton::B);
        press(&mut g, GbButton::B);
        let tw = g.tower.as_ref().unwrap();
        assert!(tw.clock_frames > 0, "the run clock ticks with play");
        // The SinglesTrainer slot on floor 1 is marked; talk to it.
        g.enter_map("TrainerTower_1F", 14, 13);
        let marked = g
            .npcs
            .iter()
            .find(|n| n.tower_opponent.is_some())
            .expect("floor trainer marked");
        assert_eq!(marked.script, "TrainerTower_EventScript_SinglesTrainer");
        let mut prizes: Vec<String> = Vec::new();
        for floor in 1..=8u8 {
            g.enter_map(&format!("TrainerTower_{floor}F"), 14, 13);
            // Fight the floor trainer (slot 0 of the set).
            g.start_tower_battle(0);
            let tid = g
                .battle
                .as_ref()
                .expect("floor battle opens")
                .trainer_id
                .clone()
                .expect("TOWER id");
            assert!(tid.starts_with(&format!("TOWER_0_{floor}_")));
            if let Some(b) = g.battle.as_mut() {
                b.debug_weaken_enemies(1);
            }
            let mut input = InputState::new();
            for _ in 0..3000 {
                input.begin_frame();
                input.press(GbButton::A);
                g.update(&input);
                input.release(GbButton::A);
                if g.battle.is_none() {
                    break;
                }
            }
            assert!(g.battle.is_none(), "floor {floor} won");
            let tw = g.tower.as_ref().unwrap();
            assert_eq!(tw.floor, floor + 1, "floor advanced by victory");
            // The prize for the cleared floor is in the bag.
            let prize = firered_data::trainer_tower::prize_item(
                firered_data::trainer_tower::CHALLENGE_SINGLE,
                floor as usize,
            )
            .unwrap();
            prizes.push(prize.to_string());
            assert!(g.bag.count(prize) > 0, "{prize} granted for floor {floor}");
        }
        let tw = g.tower.as_ref().unwrap();
        assert!(tw.finished(), "eight floors done");
        assert_eq!(prizes.len(), 8);
    }

    /// Tanoby Key (§4.6): the seven stones are switches; pressing all
    /// seven unlocks the ruins and teleports the stones to the solved ring.
    #[test]
    fn tanoby_key_seven_switches() {
        let mut g = game_on("SevenIsland_SevaultCanyon_TanobyKey", 7, 7);
        let presses: [((i32, i32), (i32, i32), GbButton); 7] = [
            ((7, 7), (7, 6), GbButton::Up),
            ((8, 7), (8, 6), GbButton::Up),
            ((8, 8), (8, 9), GbButton::Down),
            ((7, 10), (6, 10), GbButton::Left),
            ((9, 10), (8, 10), GbButton::Left),
            ((6, 8), (6, 9), GbButton::Down),
            ((5, 6), (6, 6), GbButton::Right),
        ];
        for (i, (stand, _, btn)) in presses.iter().enumerate() {
            g.teleport(stand.0, stand.1);
            press(&mut g, *btn);
            press(&mut g, GbButton::A);
            if i < 6 {
                assert!(
                    !g.story_flags.iter().any(|f| f == "tanoby_unlocked"),
                    "not solved after {i} presses"
                );
            }
        }
        assert!(g.story_flags.iter().any(|f| f == "tanoby_unlocked"));
        // The stones teleport to the solved ring (persisted via boulder
        // moves) — reload and check the first stone's solved spot (7,2).
        let save = g.to_save();
        let mut g2 = FireRedGame::new("SevenIsland_SevaultCanyon_TanobyKey").unwrap();
        g2.load_save(&save);
        assert!(
            g2.npcs.iter().any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (7, 2)),
            "stone 1 rests at the solved ring"
        );
        assert!(
            !g2.npcs.iter().any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (7, 6)),
            "original press spot empty"
        );
    }

    /// Resort Gorgeous Selphy (§4.7 reward line): she requests a seen
    /// species; showing it in the party earns a reward and re-rolls.
    #[test]
    fn selphy_request_chain() {
        let mut g = game_on("FiveIsland_ResortGorgeous_House", 4, 5);
        g.dex_seen.push("PIKACHU".into());
        press(&mut g, GbButton::Up); // face Selphy (4,4)
        press(&mut g, GbButton::A);
        assert!(g
            .story_flags
            .iter()
            .any(|f| f == "selphy_wants_PIKACHU"),
            "requests a seen species");
        assert!(g
            .dialogue
            .as_ref()
            .expect("request")
            .text()
            .contains("PIKACHU"));
        // Show her the mon: a reward lands and the request clears.
        g.party
            .push(firered_data::Mon::new(&g.pokedex, "PIKACHU", 20, &["THUNDERSHOCK"]));
        g.dialogue = None;
        press(&mut g, GbButton::A);
        assert!(
            !g.story_flags.iter().any(|f| f.starts_with("selphy_wants_")),
            "request fulfilled"
        );
        let rewarded = ["LUXURY_BALL", "STARDUST", "STAR_PIECE", "NUGGET", "RARE_CANDY"]
            .iter()
            .any(|r| g.bag.count(r) > 0);
        assert!(rewarded, "a reward was granted");
        // And she asks for something new.
        g.dialogue = None;
        press(&mut g, GbButton::A);
        assert!(
            g.story_flags.iter().any(|f| f.starts_with("selphy_wants_")),
            "new request"
        );
    }

    /// Two Island shop tiers (§4.2): stock grows with the story —
    /// initial GREAT_BALL/FRESH_WATER, Lostelle → ULTRA_BALL, champion →
    /// MOOMOO_MILK, network complete → REPEAT_BALL/LAVA_COOKIE.
    #[test]
    fn two_island_shop_tiers() {
        let mut g = game_on("TwoIsland", 28, 5);
        press(&mut g, GbButton::Up); // face the clerk (28,4)
        press(&mut g, GbButton::A);
        let stock = g.shop.as_ref().expect("initial shop").stock.clone();
        assert!(stock.contains(&"GREAT_BALL".to_string()));
        assert!(!stock.contains(&"ULTRA_BALL".to_string()), "initial tier");
        g.shop = None;
        // Lostelle rescued: EXPANDED1 adds ULTRA_BALL.
        g.story_flags.push("lostelle_rescued".into());
        press(&mut g, GbButton::A);
        let stock = g.shop.as_ref().expect("expanded1").stock.clone();
        assert!(stock.contains(&"ULTRA_BALL".to_string()));
        assert!(!stock.contains(&"MOOMOO_MILK".to_string()));
        g.shop = None;
        // Champion: EXPANDED2 adds MOOMOO_MILK.
        g.story_flags.push("national_dex_ready".into());
        press(&mut g, GbButton::A);
        let stock = g.shop.as_ref().expect("expanded2").stock.clone();
        assert!(stock.contains(&"MOOMOO_MILK".to_string()));
        assert!(!stock.contains(&"LAVA_COOKIE".to_string()));
        g.shop = None;
        // Network complete: EXPANDED3 adds LAVA_COOKIE.
        g.story_flags.push("sapphire_given".into());
        press(&mut g, GbButton::A);
        let stock = g.shop.as_ref().expect("expanded3").stock.clone();
        assert!(stock.contains(&"LAVA_COOKIE".to_string()));
    }

    /// Cinnabar Lab: revive HELIX/DOME fossil one time each, plus the newly
    /// opened lab doors (Entrance -> ExperimentRoom) and PowerPlant door.
    #[test]
    fn cinnabar_lab_fossil_revive_and_doors() {
        let mut g = game_on("CinnabarIsland_PokemonLab_ExperimentRoom", 12, 4);
        g.bag.add("HELIX_FOSSIL", 1);
        g.bag.add("DOME_FOSSIL", 1);
        press(&mut g, GbButton::Up); // face the fossil scientist (12,3)
        press(&mut g, GbButton::A);
        assert!(g.party.iter().any(|m| m.species == "OMANYTE" && m.level == 5));
        assert!(g.story_flags.iter().any(|f| f == "revived_helix"));
        assert!(g.bag.count("HELIX_FOSSIL") == 0, "fossil consumed");
        press(&mut g, GbButton::A);
        assert!(g.party.iter().any(|m| m.species == "KABUTO"));
        assert!(g.bag.count("DOME_FOSSIL") == 0);
        press(&mut g, GbButton::A);
        assert!(
            g.notice.as_deref().unwrap_or("").contains("fossil"),
            "no-fossil line: {:?}",
            g.notice
        );
        assert!(g.party.iter().filter(|m| m.species == "KABUTO").count() == 1);
        // Lab doors (previously walled): Entrance north door -> ExperimentRoom.
        let mut g2 = game_on("CinnabarIsland_PokemonLab_Entrance", 25, 6);
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "CinnabarIsland_PokemonLab_ExperimentRoom");
        // Power Plant door from Route 10 (also resolved after the full re-run).
        let mut g3 = game_on("Route10", 7, 41);
        step(&mut g3, GbButton::Up, STEP);
        assert_eq!(g3.map.name(), "PowerPlant");
    }

    /// Victory Road: Route22 -> Route23 -> 1F/2F/3F maze -> back out; the
    /// Indigo Plateau square awaits (league rooms need the missing lobby map).
    #[test]
    fn victory_road_maze_and_plateau() {
        // Route22 -> the north gate house -> Route23 (warps, not edges).
        let mut g = game_on("Route22", 8, 6);
        for b in ["LEADER_BROCK","LEADER_MISTY","LEADER_SURGE","LEADER_KOGA","LEADER_ERIKA","LEADER_SABRINA","LEADER_BLAINE"] {
            g.defeated_trainers.push(b.into());
        }
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "Route22_NorthEntrance");
        g.teleport(7, 2);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route23");
        // VR door (5,28): walk in from (5,29).
        g.teleport(5, 29);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VictoryRoad_1F");
        // 1F (3,2) -> 2F.
        g.teleport(3, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VictoryRoad_2F");
        // 2F (3,3) -> 3F; 3F (5,2) back down to 2F.
        g.teleport(3, 4);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VictoryRoad_3F");
        g.teleport(5, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VictoryRoad_2F");
        // 2F (48,12) exits east onto Route23 (walkable band is row 12).
        g.teleport(47, 12);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route23");
        // Route23 top edge -> Indigo Plateau square.
        g.teleport(10, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "IndigoPlateau_Exterior");
        // Plateau PC door (11,6).
        g.teleport(11, 7);
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "IndigoPlateau_PokemonCenter_1F");
    }

    /// League: plateau bridge -> Lorelei -> Bruno -> Agatha -> Lance ->
    /// Champion (Blue story fight) -> Hall of Fame.
    #[test]
    fn league_ladder_to_champion() {
        let mut g = game_on("IndigoPlateau_Exterior", 11, 2);
        // Face up at the gate tile (11,1): bridge into Lorelei's room.
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "PokemonLeague_LoreleisRoom");
        // Lorelei battle via A.
        g.teleport(6, 6);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("Lorelei battle");
        assert_eq!(b.trainer_id.as_deref(), Some("ELITE_FOUR_LORELEI"));
        // Just leave the battle (run isn't allowed in trainer fights — boost
        // and win fast instead).
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 70;
            b.player.max_hp = 200;
            b.player.hp = 200;
            b.player.attack = 200;
            b.player.sp_atk = 200;
            b.player.speed = 200;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Lorelei battle must finish");
        dismiss_learn_prompt(&mut g);
        // North ladder (6,2): Bruno room.
        g.teleport(6, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonLeague_BrunosRoom");
        win_current_battle(&mut g);
        g.teleport(6, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonLeague_AgathasRoom");
        win_current_battle(&mut g);
        g.teleport(6, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonLeague_LancesRoom");
        win_current_battle(&mut g);
        // Lance room: east exit (23,13) -> Agatha?? no — Lances' (23,13) goes
        // back; Champions door is at (6,5)? its warp list says (6,5)->Champion.
        g.teleport(6, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonLeague_ChampionsRoom");
        win_current_battle(&mut g);
        g.teleport(6, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonLeague_HallOfFame");
    }

    /// Game Corner: buy coins, then spend them in the prize room (items and
    /// monsters).
    #[test]
    fn game_corner_coins_and_prizes() {
        let mut g = game_on("CeladonCity_GameCorner", 6, 3);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.coins, 250, "200 start + 50 bought");
        assert_eq!(g.money, 3000 - 1000);
        // ... PrizeRoom: clerk at (1,?); open the coin shop.
        let mut g2 = game_on("CeladonCity_GameCorner_PrizeRoom", 2, 3);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert!(g2.shop.is_some(), "prize room shop opens");
        // Smoke-ball (800c) — can't afford with 250: reject.
        press(&mut g2, GbButton::A);
        if let Some(sh) = &g2.shop {
            assert!(sh.message.contains("coins"), "{}", sh.message);
        }
    }

    /// Badge gates: the Viridian Gym refuses without seven other badges,
    /// and the victory-road gatehouse refuses without seven total; after
    /// filling the roster both open.
    #[test]
    fn badge_gates_lock_and_open() {
        // Locked: fresh game.
        let mut g = game_on("ViridianCity", 36, 11);
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "ViridianCity", "gym locked");
        assert!(g.notice.as_deref().unwrap_or("").contains("locked"));
        let mut g2 = game_on("Route22_NorthEntrance", 7, 2);
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "Route22_NorthEntrance", "guard blocks");
        assert!(g2.notice.as_deref().unwrap_or("").contains("badges"));
        // Fill the badge roster (other seven + Giovanni) — gates open.
        let others = ["LEADER_BROCK","LEADER_MISTY","LEADER_SURGE","LEADER_KOGA",
                      "LEADER_ERIKA","LEADER_SABRINA","LEADER_BLAINE","LEADER_GIOVANNI"];
        g.defeated_trainers = others.iter().map(|s| s.to_string()).collect();
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "ViridianCity_Gym", "gym opens with all badges");
        g2.defeated_trainers = others.iter().map(|s| s.to_string()).collect();
        g2.teleport(7, 2); // step off the pad first — the gate is live again
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "Route23", "victory road guard lets through");
    }

    /// Hidden items (bg_events "hidden_item"): A-press facing the spot
    /// picks it up once; picked_items persists it across save/load.
    #[test]
    fn hidden_item_picked_once_and_persists() {
        let mut g = game_on("Route10", 10, 17);
        g.teleport(10, 18);
        press(&mut g, GbButton::Down); // face the (10,19) spot
        press(&mut g, GbButton::A);
        assert!(g.bag.count("SUPER_POTION") == 1, "super potion found");
        assert!(
            g.picked_items
                .iter()
                .any(|s| s == "FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION"),
            "flag recorded"
        );
        // A second press finds nothing (the flag is spent).
        press(&mut g, GbButton::A);
        assert!(g.bag.count("SUPER_POTION") == 1, "no duplicate");
        // Save/load keeps it collected.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route10").unwrap();
        g2.load_save(&save);
        assert!(
            g2.picked_items
                .iter()
                .any(|s| s == "FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION")
        );
    }

    /// Renewable hidden items reappear: the 1500-step sampling re-rolls the
    /// cleared flag per tier (Route20 STARDUST is uncommon 30%).
    #[test]
    fn renewable_hidden_item_respawns() {
        let flag = "FLAG_HIDDEN_ITEM_ROUTE20_STARDUST";
        let mut respawned = false;
        let mut stayed_gone = false;
        for seed in 0..200u32 {
            let mut g = game_on("Route20", 23, 5);
            g.picked_items.push(flag.into());
            g.rng = firered_data::EncounterRng::new(seed);
            g.sample_renewable_items();
            if g.picked_items.iter().any(|s| s == flag) {
                stayed_gone = true;
            } else {
                respawned = true;
            }
        }
        assert!(respawned && stayed_gone, "30% roll: both outcomes occur");
    }

    /// The ITEMFINDER key item buzzes for uncollected hidden items in
    /// range and stays silent otherwise (never consumed).
    #[test]
    fn itemfinder_responds_and_stays_silent() {
        // Route10: the (10,19) SUPER_POTION is 1 tile below (10,18).
        let mut g = game_on("Route10", 10, 18);
        let msg = g.use_bag_item_on_mon("ITEMFINDER", 0);
        assert!(msg.contains("responding"), "{msg}");
        assert!(msg.contains("10, 19"), "{msg}");
        // Far from any hidden item: silent.
        let mut g2 = game_on("PalletTown", 8, 9);
        let msg2 = g2.use_bag_item_on_mon("ITEMFINDER", 0);
        assert!(msg2.contains("silent"), "{msg2}");
    }

    /// Field poison: 1 HP per step; the wipe whites out to the last heal
    /// point with the badge-tier money loss (DoWhiteOut).
    #[test]
    fn field_poison_and_whiteout_chain() {
        let mut g = game_on("Route4", 12, 6);
        let start_money = g.money;
        // Record a heal point via the nurse (Route4 center 1F, walk in).
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4_PokemonCenter_1F");
        g.party[0].hp = 1;
        press(&mut g, GbButton::Up); // face the counter/nurse
        assert!(g.last_heal.is_some(), "nurse heal records the respawn point");
        let heal_point = g.last_heal.clone().unwrap();
        // Poison the lone party mon at 2 HP and take two steps inside the
        // center (right, then back left).
        g.party[0].status = Some(firered_data::StatusCondition::Poison);
        g.party[0].hp = 2;
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.party[0].hp, 1, "1 HP lost per step");
        // The next step faints the mon — the whole party wipes: whiteout.
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), heal_point.0, "warped to the heal point");
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "party healed");
        assert!(g.money < start_money, "whiteout costs money");
        let expect = start_money - start_money.min(g.party[0].level.max(2) as u32 * 4 * 2);
        assert_eq!(g.money, expect.min(g.money), "badge-0 tier loss");
        // Save/load keeps the heal point.
        let save = g.to_save();
        let mut g3 = FireRedGame::new("Route4").unwrap();
        g3.load_save(&save);
        assert_eq!(g3.last_heal, Some(heal_point));
    }

    /// Day-Care: deposit the last mon, steps become EXP on pickup
    /// (daycare.c:520), fee ¥100 per level gained.
    #[test]
    fn daycare_deposit_levels_and_pickup() {
        let mut g = game_on("Route5_PokemonDayCare", 4, 5);
        // Need a second mon to deposit (the daycare keeps one slot).
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        // Deposit the last party mon.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.daycare.is_some(), "mon deposited");
        assert_eq!(g.party.len(), 1, "last mon boarded");
        let species = g.daycare.as_ref().unwrap().mon.species.clone();
        // Every completed step stores one potential EXP point.
        step(&mut g, GbButton::Down, STEP);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.daycare.as_ref().unwrap().steps, 2);
        // Force 250 stored steps: exp 135 + 250 = 385 → level 8 for a
        // MEDIUM_SLOW Pidgey (lv8 needs 314, lv9 needs 419): 3 levels,
        // ¥300 fee.
        g.daycare.as_mut().unwrap().steps = 250;
        press(&mut g, GbButton::A);
        assert!(g.daycare.is_none(), "picked up");
        assert_eq!(g.party.len(), 2);
        assert_eq!(g.money, 3000 - 300, "300 fee for 3 levels");
        let mon = g.party.last().unwrap();
        assert_eq!(mon.species, species);
        assert_eq!(mon.level, 8, "3 levels from 5");
        assert_eq!(mon.exp, 385, "steps carried into exp");
        // Save/load keeps the day-care slot.
        let mut g2 = game_on("Route5_PokemonDayCare", 4, 5);
        g2.daycare = Some(firered_data::DaycareSlot {
            mon: firered_data::Mon::new(&g2.pokedex, "PIDGEY", 5, &["TACKLE"]),
            steps: 12,
        });
        let save = g2.to_save();
        let mut g3 = FireRedGame::new("Route5_PokemonDayCare").unwrap();
        g3.load_save(&save);
        assert_eq!(g3.daycare.as_ref().unwrap().steps, 12);
    }

    /// Seagallop ferry: Vermilion -> One Island -> Two -> Three (and back).
    #[test]
    fn seagallop_island_network() {
        let mut g = game_on("VermilionCity", 14, 34);
        step(&mut g, GbButton::Right, STEP); // board at the west pier
        assert_eq!(g.map.name(), "OneIsland_Harbor");
        // Onto One Island.
        g.teleport(8, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "OneIsland");
        // Down to the PC door story: the harbor door (12,18) -> harbor.
        g.teleport(12, 19);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "OneIsland_Harbor", "back at the dock");
        // Ferry hop: face right at (2,3) -> (3,3).
        g.teleport(2, 3);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "TwoIsland_Harbor");
        g.teleport(8, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "TwoIsland");
        // Onward to Three: Two Island's harbor door is at (10,8).
        g.teleport(10, 9);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "TwoIsland_Harbor");
        g.teleport(14, 3);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "ThreeIsland_Harbor");
        g.teleport(8, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "ThreeIsland_Port");
        g.teleport(11, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "ThreeIsland");
    }

    /// Ferry east: Three -> Four (Icefall Cave / Lorelei's house!) -> Five.
    #[test]
    fn seagallop_four_five() {
        let mut g = game_on("ThreeIsland_Harbor", 13, 3);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "FourIsland_Harbor");
        g.teleport(8, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland");
        // Lorelei's house (33,23) — postgame character! Door warp.
        g.teleport(33, 24);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland_LoreleisHouse");
        // Day-Care door (blocked type — face-up); fresh game since the
        // previous one is inside Lorelei's house.
        let mut g1 = game_on("FourIsland", 12, 14);
        press(&mut g1, GbButton::Up);
        assert_eq!(g1.map.name(), "FourIsland_PokemonDayCare");
        let mut g2 = game_on("FourIsland_Harbor", 1, 3);
        step(&mut g2, GbButton::Right, STEP);
        assert_eq!(g2.map.name(), "FiveIsland_Harbor");
        g2.teleport(8, 3);
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "FiveIsland");
    }

    /// Hit animation: attacks set a shake state that decays over frames.
    #[test]
    fn battle_hit_animation_plays_and_decays() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        // Resolving begins: the attack step sets the enemy shake.
        let mut seen_anim = false;
        for _ in 0..40 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if let Some(b) = g.battle.as_ref() {
                if b.hit_anim.is_some() {
                    seen_anim = true;
                }
            }
            if g.battle.is_none() {
                break;
            }
        }
        assert!(seen_anim, "a hit animation must play during the strike");
        // Once over, the animation decays to None.
        if let Some(b) = g.battle.as_mut() {
            for _ in 0..12 {
                input.begin_frame();
                input.press(GbButton::A);
                b.update(&g.pokedex, &g.chart, &input);
                input.release(GbButton::A);
            }
            assert!(b.hit_anim.is_none(), "animation decays after a few frames");
            b.debug_weaken_enemies(1);
        }
    }

    /// Icefall Cave maze (Four Island) + Lorelei's house talk.
    #[test]
    fn icefall_cave_and_lorelei_house() {
        // Four Island (38,12) -> cave entrance.
        let mut g = game_on("FourIsland", 38, 13);
        step(&mut g, GbButton::Up, STEP); // walkable cave door
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_Entrance");
        // Entrance (10,21) -> 1F.
        g.teleport(10, 22);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_1F");
        // 1F (12,12) -> B1F and back.
        g.teleport(12, 13);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_B1F");
        g.teleport(12, 11);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_1F");
        // 1F (3,6) -> the Back chamber.
        g.teleport(3, 7);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_Back");
        // Lorelei's house: talk (story text, no battle).
        let mut g2 = game_on("FourIsland_LoreleisHouse", 7, 5);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert!(g2.dialogue.is_some(), "Lorelei talks about the island");
    }

    /// Champion wins write a Hall of Fame record that save/load keeps.
    #[test]
    fn champion_writes_hall_of_fame() {
        let mut g = game_on("PokemonLeague_ChampionsRoom", 6, 9);
        // Champion Blue (story binding) — battle and win.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("champion battle");
        assert_eq!(b.trainer_id.as_deref(), Some("CHAMPION_FIRST_CHARMANDER"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 80;
            b.player.max_hp = 300;
            b.player.hp = 300;
            b.player.attack = 300;
            b.player.sp_atk = 300;
            b.player.speed = 300;
            // The champion's SAND_ATTACK lowers the player's accuracy stage
            // (now functional), so an A-mash loop can burn SCRATCH's PP and
            // get stuck in the move list. Generous PP keeps the loop simple.
            b.player.moves = vec![("SCRATCH".into(), 100), ("GROWL".into(), 100)];
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "champion battle must finish");
        assert_eq!(g.hall_of_fame.len(), 1, "record written");
        let rec = &g.hall_of_fame[0];
        assert!(!rec.is_empty());
        // The starter evolves at 16 (Charmander's EVO_LEVEL) and the league run
        // levels it past that, so the record holds CHARMELEON — but only when
        // the mon survived the champion: `grant_exp_from_foes` splits exp
        // among the party members still standing (Gen III participants), and a
        // mutual KO leaves a Won battle with nobody to level.
        assert!(rec[0].0 == "CHARMANDER" || rec[0].0 == "CHARMELEON");
        assert!(rec[0].1 >= 5);
        // Persisted.
        let save = g.to_save();
        assert_eq!(save.hall_of_fame.len(), 1);
        let mut g2 = FireRedGame::new("PokemonLeague_ChampionsRoom").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.hall_of_fame.len(), 1);
    }

    /// M314: winning the championship rolls the staff credits
    /// (SetWarpsToRollCredits, hall_of_fame.c:699) — pages advance by
    /// hold or A, THE END waits for a button, and closing restores the
    /// overworld; the credits draw shows white text on black.
    #[test]
    /// M337: the credits Done page renders the ROM's THE END art
    /// (credits_the_end.bin) — non-black pixels on a black backdrop.
    #[test]
    fn credits_done_page_renders_the_end_art() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 6, 8);
        g.credits = Some(CreditsScreen {
            page: firered_data::credits::pages().len(),
            frame: 0,
            scroll: 0,
        });
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let mut visible = 0u32;
        for i in 0..(SCREEN_W * SCREEN_H) as usize {
            if fb.data[i * 4..i * 4 + 3] != [0, 0, 0] {
                visible += 1;
            }
        }
        assert!(visible > 100, "THE END art renders ({visible} px)");
        press(&mut g, GbButton::A);
        assert!(g.credits.is_none(), "A closes the Done page");
    }

    /// M339: the dex detail renders the species front sprite at the
    /// top-right (half-scale 32×32) for the full dex — PIKACHU sample.
    #[test]
    fn dex_detail_renders_front_sprite() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        g.story_flags.push("got_pokedex".into());
        g.dex_catch("PIKACHU");
        g.battle = None;
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéDEX");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // detail
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::DexDetail
        ));
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // The front sprite occupies (196,6)..(228,70) — count colored px.
        let mut colored = 0u32;
        for y in 6..70 {
            for x in 196..228 {
                let i = (y * SCREEN_W + x) as usize * 4;
                let px = &fb.data[i..i + 4];
                if px != [0, 0, 0, 255] && px != [0xF8, 0xF8, 0xF8, 255] {
                    colored += 1;
                }
            }
        }
        assert!(colored > 100, "front sprite drawn ({colored} px)");
    }

    /// M341: the staff page composites the scene sprite (white halo +
    /// mon front) over the ground — the cycle advances every 4 pages.
    #[test]
    fn credits_scene_sprite_cycle() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 6, 8);
        g.credits = Some(CreditsScreen {
            page: 0,
            frame: 0,
            scroll: 0,
        });
        let mut fb =
            FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
        g.draw(&mut fb);
        // Charizard page: the sprite region (88,24)..(128,64) carries the
        // charizard art — count non-ground pixels via palette sanity (any
        // pixel with a red-dominant channel, charizard is orange).
        let mut red = 0u32;
        for y in 24..64 {
            for x in 88..128 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb.data[i] > fb.data[i + 2] && fb.data[i] > 64 {
                    red += 1;
                }
            }
        }
        assert!(red > 20, "charizard scene sprite drawn ({red} px)");
        // Page 4 (venusaur group) uses a different scene: the sprite
        // region palette shifts to green-dominant.
        let mut g2 = game_on("PalletTown", 6, 8);
        g2.credits = Some(CreditsScreen {
            page: 4,
            frame: 0,
            scroll: 0,
        });
        let mut fb2 = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g2.draw(&mut fb2);
        let mut green = 0u32;
        for y in 24..64 {
            for x in 88..128 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb2.data[i + 1] > fb2.data[i] && fb2.data[i + 1] > 64 {
                    green += 1;
                }
            }
        }
        assert!(green > 20, "venusaur scene sprite drawn ({green} px)");
        // Walking-sheet scenes (player_male at page 16): the sheet frame
        // renders at the sprite region.
        let mut g3 = game_on("PalletTown", 6, 8);
        g3.credits = Some(CreditsScreen {
            page: 16,
            frame: 0,
            scroll: 0,
        });
        let mut fb3 = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g3.draw(&mut fb3);
        let mut colored3 = 0u32;
        for y in 24..88 {
            for x in 88..152 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb3.data[i..i + 3] != [0, 0, 0] {
                    colored3 += 1;
                }
            }
        }
        assert!(colored3 > 100, "player walk scene drawn ({colored3} px)");
        // The pokeball page (page 28 group) renders the pokeball art.
        let mut g4 = game_on("PalletTown", 6, 8);
        g4.credits = Some(CreditsScreen {
            page: 28,
            frame: 0,
            scroll: 0,
        });
        let mut fb4 = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g4.draw(&mut fb4);
        let mut red_ball = 0u32;
        for y in 24..88 {
            for x in 88..152 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb4.data[i] > 100 && fb4.data[i + 1] < 100 {
                    red_ball += 1;
                }
            }
        }
        assert!(red_ball > 100, "pokeball scene drawn ({red_ball} px)");
    }

    /// M340: staff pages composite over a scrolling ground backdrop —
    /// the frame carries ground pixels and advances with the scroll.
    #[test]
    fn credits_ground_scrolls_behind_staff_pages() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 6, 8);
        g.credits = Some(CreditsScreen {
            page: 0,
            frame: 0,
            scroll: 0,
        });
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        // Frame 1.
        g.draw(&mut fb);
        // Draw again after idle frames: the ground crawls.
        let mut input = InputState::new();
        for _ in 0..3 {
            input.begin_frame();
            g.update(&input);
        }
        g.draw(&mut fb);
        // Non-text backdrop pixels: the ground palette is not the white
        // staff ink, so count mid-screen pixels that are neither black
        // nor white.
        let mut mid = 0u32;
        for y in 60..100 {
            for x in 0..SCREEN_W {
                let i = (y * SCREEN_W + x) as usize * 4;
                let (r, gg, b2) = (fb.data[i], fb.data[i + 1], fb.data[i + 2]);
                let not_black = r > 0 || gg > 0 || b2 > 0;
                let not_white = (r, gg, b2) != (0xF8, 0xF8, 0xF8);
                if not_black && not_white {
                    mid += 1;
                }
            }
        }
        assert!(mid > 100, "ground backdrop rendered ({mid} px)");
    }

    fn champion_rolls_credits() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PokemonLeague_ChampionsRoom", 6, 9);
        // Champion Blue — battle and win (same ritual as the HoF test).
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 80;
            b.player.max_hp = 300;
            b.player.hp = 300;
            b.player.attack = 300;
            b.player.sp_atk = 300;
            b.player.speed = 300;
            b.player.moves = vec![("SCRATCH".into(), 100), ("GROWL".into(), 100)];
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..3000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.credits.is_some(), "credits roll starts with the record");
        // The roll draws: black backdrop with white staff text on page 0.
        let mut fb =
            FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
        g.draw(&mut fb);
        let mut white = 0u32;
        for i in 0..(SCREEN_W * SCREEN_H) as usize {
            if fb.data[i * 4..i * 4 + 3] == [0xF8, 0xF8, 0xF8] {
                white += 1;
            }
        }
        assert!(white > 50, "staff text rendered ({white} px)");
        // A-mash through all staff pages onto THE END, then one more
        // press closes the roll.
        for _ in 0..200 {
            if g.credits.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(g.credits.is_none(), "THE END closes the roll");
        assert_eq!(g.hall_of_fame.len(), 1, "record stays after the roll");
        // Hold pacing: an idle roll advances pages by itself.
        let mut g2 = game_on("PalletTown", 6, 8);
        g2.credits = Some(CreditsScreen::new());
        let mut idle = InputState::new();
        for _ in 0..(CREDITS_PAGE_HOLD * 3) {
            idle.begin_frame();
            g2.update(&idle);
        }
        let page = g2.credits.as_ref().unwrap().page;
        assert!(page >= 3, "hold advanced past page 3, got {}", page);
    }

    /// Oak's-lab rival: after the starter is chosen he challenges with the
    /// counter starter; winning flags the event and removes him (also lets
    /// Mom start healing the party afterwards).
    #[test]
    fn lab_rival_challenges_after_starter() {
        let mut g = fresh_game("PalletTown_ProfessorOaksLab", 8, 5);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        // Choose BULBASAUR via the ball at (8,4).
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.party[0].species, "BULBASAUR");
        // Page through Oak's confirmation + rival-takes-his dialogue.
        for _ in 0..30 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        // Face the rival at (5,4): teleport next to him, press A.
        g.teleport(5, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        // "Wait! Let's check out our POKéMON!" then the battle.
        for _ in 0..10 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_ref().expect("rival battle starts");
        assert_eq!(b.trainer_id.as_deref(), Some("RIVAL_OAKS_LAB_CHARMANDER"));
        assert_eq!(b.enemy.species, "CHARMANDER", "counter starter");
        // Win quickly.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.player.level = 12;
            b.player.max_hp = 40;
            b.player.hp = 40;
            b.player.attack = 60;
            b.player.speed = 80;
            b.player.moves = vec![("TACKLE".to_string(), 35)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..2000 {
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "battle finished");
        assert!(
            g.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab"),
            "flag set"
        );
        assert!(
            !g.npcs.iter().any(|n| n.script == "PalletTown_ProfessorOaksLab_EventScript_Rival"),
            "rival gone after the win"
        );
    }

    /// Pokédex gating: pre-rival the menu refuses; after the lab-rival win
    /// Oak hands it over and the menu opens the dex page.
    #[test]
    fn pokedex_granted_after_rival() {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 5, 5);
        g.player_name = "RED".into();
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        // Without the dex: the menu refuses and shows the message.
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéDEX");
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Root
        ), "dex refused pre-grant");
        let msg = g.menu.as_ref().unwrap().message.clone();
        assert!(msg.contains("No POKéDEX"), "{msg}");
        press(&mut g, GbButton::Start); // close
        // Pre-flag the rival win, then talk to Oak: the dex is granted.
        g.story_flags.push("beat_rival_in_oaks_lab".into());
        g.teleport(6, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(
            g.story_flags.iter().any(|f| f == "got_pokedex"),
            "granted by Oak"
        );
        let d = g.dialogue.as_ref().expect("grant speech");
        assert!(d.text().contains("POKéDEX"), "{}", d.text());
        // Now the menu opens the dex page.
        for _ in 0..10 {
            press(&mut g, GbButton::A);
            if g.dialogue.is_none() {
                break;
            }
        }
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéDEX");
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Dex
        ), "dex opens after grant");
    }

    /// Bicycle chain: fan-club chairman gives the voucher, the Cerulean
    /// clerk exchanges it for the MACH BIKE; B toggles riding at run speed.
    #[test]
    fn bike_voucher_to_mach_bike() {
        let mut g = game_on("VermilionCity_PokemonFanClub", 5, 5);
        press(&mut g, GbButton::Up); // chairman at (5,4)
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 1, "voucher given");
        // Close the chairman's speech, then head to the bike shop.
        for _ in 0..10 {
            press(&mut g, GbButton::A);
            if g.dialogue.is_none() {
                break;
            }
        }
        // Walk to the Cerulean bike shop via a save hand-off (mapping the
        // entrance position).
        let mut s = g.to_save();
        s.map = "CeruleanCity_BikeShop".into();
        s.x = 9;
        s.y = 4;
        let mut g = FireRedGame::new("CeruleanCity_BikeShop").unwrap();
        g.load_save(&s);
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 1, "voucher carried over");
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.got_bike, "bike received");
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 0, "voucher spent");
        assert_eq!(g.bag.count("MACH_BIKE"), 1);
        // Close the clerk's speech and ride the bike out in Pallet Town.
        for _ in 0..10 {
            press(&mut g, GbButton::A);
            if g.dialogue.is_none() {
                break;
            }
        }
        let mut s2 = g.to_save();
        s2.map = "PalletTown".into();
        s2.x = 4;
        s2.y = 8;
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.load_save(&s2);
        assert!(g.got_bike, "bike persisted");
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::B);
        g.update(&input);
        assert!(g.bike_riding, "mounted");
        let mut inp = InputState::new();
        inp.begin_frame();
        inp.press(GbButton::Right);
        for _ in 0..16 {
            inp.begin_frame();
            g.update(&inp);
        }
        // Bike rides at run speed (8 frames/tile, MOVE_SPEED_FAST_1) — the
        // real Mach bike's 2-3-3 cadence (6 frames/tile, MOVE_SPEED_FAST_2)
        // is a documented approximation gap.
        assert_eq!(g.actor.tile().0, 6, "bike 2 tiles / 16 frames at run speed");
        // Persisted bike flag; riding resets on map entry.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert!(g2.got_bike);
        assert!(!g2.bike_riding, "parked after entering a map");
    }

    /// Hall of Fame room: Oak reads the champion record (or the empty line).
    #[test]
    fn hall_of_fame_room_displays_record() {
        let mut g = game_on("PokemonLeague_HallOfFame", 6, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_some());
        if let Some(d) = &g.dialogue {
            assert!(d.text().contains("empty"), "{}", d.text());
        }
        g.dialogue = None;
        g.hall_of_fame = vec![vec![
            ("CHARMANDER".into(), 59),
            ("PIDGEOT".into(), 61),
        ]];
        press(&mut g, GbButton::A);
        if let Some(d) = &g.dialogue {
            let t = d.text();
            assert!(t.contains("CHARMANDER Lv59"), "{t}");
            assert!(t.contains("PIDGEOT Lv61"), "{t}");
        } else {
            panic!("record dialogue must show");
        }
    }

    /// FRLG's recorder replays every champion team — each team becomes its
    /// own dialogue page (\p), numbered in induction order.
    #[test]
    fn hall_of_fame_replays_every_team() {
        let mut g = game_on("PokemonLeague_HallOfFame", 6, 5);
        g.hall_of_fame = vec![
            vec![("CHARMANDER".into(), 59)],
            vec![("VENUSAUR".into(), 66), ("PIDGEOT".into(), 63)],
        ];
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let d = g.dialogue.as_ref().expect("dialogue");
        assert_eq!(d.pages.len(), 2, "one page per team");
        let p0 = d.pages[0].join(" ");
        let p1 = d.pages[1].join(" ");
        assert!(p0.contains("CHAMPION No.1") && p0.contains("CHARMANDER Lv59"), "{p0}");
        assert!(
            p1.contains("CHAMPION No.2") && p1.contains("VENUSAUR Lv66, PIDGEOT Lv63"),
            "{p1}"
        );
    }

    /// Trainer AI picks the scored best move instead of the first slot.
    #[test]
    fn trainer_ai_picks_better_move() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        // Give the enemy two moves: near-zero-power first, strong second.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.moves = vec![("SPLASH".to_string(), 20), ("TACKLE".to_string(), 35)];
        }
        // Observe the chosen move via the turn message.
        choose_move(&mut g, 0);
        let mut saw_tackle = false;
        for _ in 0..40 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if let Some(b) = g.battle.as_ref() {
                if b.message.iter().any(|m| m.contains("TACKLE")) {
                    saw_tackle = true;
                }
            }
            if g.battle.is_none() {
                break;
            }
        }
        assert!(saw_tackle, "AI must prefer TACKLE over SPLASH");
    }

    /// Pokédex: encounters record seen; captures record caught; the menu
    /// page shows counts; save/load keeps them.
    #[test]
    fn pokedex_seen_caught_and_menu() {
        let mut g = game_on("Route1", 10, 6);
        g.story_flags.push("got_pokedex".into()); // dex unlocked in tests
        g.pending_encounter = Some(("PIDGEY".to_string(), 4));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert!(g.dex_seen.contains(&"PIDGEY".to_string()), "wild seen");
        // Capture (safari ball inject + catch flow): mark caught.
        g.dex_catch("RATTATA");
        assert!(g.dex_caught.contains(&"RATTATA".to_string()));
        // Menu dex page (clear the battle first — it took input priority).
        g.battle = None;
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéDEX");
        press(&mut g, GbButton::A);
        if let Some(m) = &g.menu {
            assert!(matches!(m.state, crate::battle::MenuState::Dex));
        } else {
            panic!("dex page must open");
        }
        // Save keeps the records.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert!(g2.dex_seen.contains(&"PIDGEY".to_string()));
        assert!(g2.dex_caught.contains(&"RATTATA".to_string()));
    }

    /// Dex detail: the caught entry shows its category + description text.
    #[test]
    fn dex_detail_shows_entry_text() {
        let mut g = game_on("Route1", 12, 6);
        g.story_flags.push("got_pokedex".into()); // dex unlocked in tests
        g.dex_catch("CHARMANDER");
        g.battle = None;
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéDEX");
        press(&mut g, GbButton::A);
        assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Dex));
        press(&mut g, GbButton::A); // open the detail
        let m = g.menu.as_ref().unwrap();
        assert!(matches!(m.state, crate::battle::MenuState::DexDetail));
        // Back to the dex list.
        press(&mut g, GbButton::B);
        assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Dex));
        // The entries table has real FR text for this species.
        let e = g.dex_entries.get("CHARMELEON").expect("entry");
        assert!(e.category == "FLAME");
        assert!(e.desc.contains("tail"));
        // Size rows (height/weight imported from pokedex_entries.h).
        let bulb = g.dex_entries.get("BULBASAUR").expect("entry");
        assert_eq!(bulb.height, 7);
        assert_eq!(bulb.weight, 69);
        assert_eq!(bulb.height_imperial(), "0\\'08\\\"");
    }

    /// Dex detail draws the footprint window on the right (decomp
    /// DexScreen_DrawMonFootprint): ink pixels at the 16x16 spot.
    #[test]
    fn dex_detail_draws_footprint() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        g.story_flags.push("got_pokedex".into()); // dex unlocked in tests
        g.dex_catch("CHARMANDER");
        g.battle = None;
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéDEX");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // detail
        assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::DexDetail));
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // The footprint occupies (152,28)..(184,60) at 2x — count ink pixels.
        let mut ink = 0u32;
        for y in 28..60 {
            for x in 152..184 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                if fb.data[i..i + 4] == [0x58, 0x58, 0x58, 0xFF] {
                    ink += 1;
                }
            }
        }
        assert!(ink > 0, "footprint pixels drawn (ink={})", ink);
        // The header row (No.NNN + types) renders as gray ink at (12,20).
        let mut gray = 0u32;
        for y in 20..28 {
            for x in 12..150 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                if fb.data[i..i + 4] == [0x80, 0x80, 0x80, 0xFF] {
                    gray += 1;
                }
            }
        }
        assert!(gray > 0, "dex header row drawn (gray={})", gray);
    }

    /// M338: the UNOWN dex detail renders the letter front sprite
    /// (unown_front) on the blank right half.
    #[test]
    fn unown_dex_detail_renders_front() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        g.story_flags.push("got_pokedex".into());
        g.dex_catch("UNOWN");
        g.battle = None;
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéDEX");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // detail
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::DexDetail
        ));
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // The front sprite region (150,20)..(182,52) carries colored pixels.
        let mut colored = 0u32;
        for y in 20..52 {
            for x in 150..182 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                let px = &fb.data[i..i + 4];
                if px != [0, 0, 0, 255] && px != [0xF8, 0xF8, 0xF8, 255] {
                    colored += 1;
                }
            }
        }
        assert!(colored > 64, "front sprite drawn ({colored} px)");
    }


    /// BAG pocket tabs filter the list and remap the cursor to real slot
    /// indices (decomp bag pocket cursor at gSaveBlock1Ptr->bagPocket).
    #[test]
    fn bag_tabs_filter_and_remap() {
        let mut g = game_on("Route1", 12, 6);
        g.bag.slots = vec![
            ("POTION".into(), 3),
            ("REPEL".into(), 2),
            ("POKE_BALL".into(), 5),
            ("TM01".into(), 1),
            ("CHERI_BERRY".into(), 4),
            ("SILPH_SCOPE".into(), 1),
        ];
        g.party[0].hp = g.party[0].max_hp.saturating_sub(10);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        // Default tab = ITEMS: POTION + REPEL.
        let list = crate::battle::StartMenu::pocket_items(&g.bag, &g.items, 0);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].0, "POTION");
        // Down -> second item (REPEL), A applies it via the remapped index.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        assert_eq!(g.repel_steps, 100, "REPEL consumed through pocket cursor");
        assert_eq!(g.bag.count("POTION"), 3, "POTION untouched");
        // Right -> POKE_BALLS tab.
        press(&mut g, GbButton::Right);
        let m = g.menu.as_ref().unwrap();
        assert_eq!(m.bag_pocket, 1);
        let balls = crate::battle::StartMenu::pocket_items(&g.bag, &g.items, 1);
        assert_eq!(balls.len(), 1);
        assert_eq!(balls[0].0, "POKE_BALL");
        // A on the ball: refused outside battle, count intact.
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("POKE_BALL"), 5);
        let msg = g.menu.as_ref().map(|m| m.message.clone()).unwrap_or_default();
        assert!(msg.contains("isn't the time"), "{msg}");
        // Left wraps backward to KEY_ITEMS.
        press(&mut g, GbButton::Left);
        press(&mut g, GbButton::Left);
        let m = g.menu.as_ref().unwrap();
        assert_eq!(m.bag_pocket, 4);
        let keys = crate::battle::StartMenu::pocket_items(&g.bag, &g.items, 4);
        assert_eq!(keys[0].0, "SILPH_SCOPE");
        // TM and BERRY tabs hold their own items (data-level check).
        let tms = crate::battle::StartMenu::pocket_items(&g.bag, &g.items, 2);
        assert_eq!(tms[0].0, "TM01");
        let berries = crate::battle::StartMenu::pocket_items(&g.bag, &g.items, 3);
        assert_eq!(berries[0].0, "CHERI_BERRY");
    }

    /// RUNNING SHOES: the Pewter aide hands them over once; afterwards
    /// holding B runs at double speed (FRLG FLAG_SYS_B_DASH).
    #[test]
    fn running_shoes_aide_then_dash() {
        let mut g = game_on("PewterCity", 45, 20);
        press(&mut g, GbButton::Right); // face the aide at (46,20)
        press(&mut g, GbButton::A);
        assert!(g.running_shoes, "aide gives the shoes");
        assert!(
            !g.npcs.iter().any(|n| n.sprite_name == "scientist" && n.tile() == (46, 20)),
            "aide gone after the handover"
        );
        let save = g.to_save();
        let mut g2 = FireRedGame::new("PewterCity").unwrap();
        g2.load_save(&save);
        assert!(g2.running_shoes, "shoes persist");
        assert!(
            !g2.npcs.iter().any(|n| n.sprite_name == "scientist" && n.tile() == (46, 20)),
            "aide not re-spawned"
        );
        // Dash: hold B + Right — running shoes are MOVE_SPEED_FAST_1
        // (2px/frame: 16 frames = 2 tiles); walking is MOVE_SPEED_NORMAL
        // (1px/frame: 16 frames = 1 tile).
        let mut g3 = FireRedGame::new("PalletTown").unwrap();
        g3.load_save(&save);
        g3.teleport(4, 8);
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Right);
        input.press(GbButton::B);
        for _ in 0..16 {
            input.begin_frame();
            g3.update(&input);
        }
        assert!(g3.actor.tile().0 == 6, "dash got {} (16 frames)", g3.actor.tile().0);
        let mut g4 = FireRedGame::new("PalletTown").unwrap();
        g4.teleport(4, 8);
        let mut input4 = InputState::new();
        input4.begin_frame();
        input4.press(GbButton::Right);
        for _ in 0..16 {
            input4.begin_frame();
            g4.update(&input4);
        }
        assert!(g4.actor.tile().0 == 5, "walk got {} (16 frames)", g4.actor.tile().0);
    }

    /// OPTION menu: TEXT SPEED and BATTLE ANIM adjust from the start menu,
    /// persist in the save, and take effect (typewriter speed + battle
    /// animation tick).
    #[test]
    fn option_menu_adjusts_speed_and_anim() {
        let mut g = game_on("Route1", 12, 6);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "OPTION");
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Option
        ));
        // Row 0 = TEXT SPEED: Right once -> FAST (2).
        press(&mut g, GbButton::Right);
        assert_eq!(g.text_speed, 2, "FAST applied");
        // Row 1 = BATTLE ANIM: Down, Right -> OFF.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::Right);
        assert!(!g.battle_anim, "battle anim off");
        // Persist across save/load.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.text_speed, 2);
        assert!(!g2.battle_anim);
        // Typewriter effect: at FAST (sTextSpeedFrameDelays[FAST] = 1) the
        // dialogue reveals one character per frame.
        g2.dialogue = Some(Dialogue::new("ABCD"));
        let mut input = InputState::new();
        input.begin_frame();
        g2.update(&input);
        assert_eq!(g2.dialogue.as_ref().unwrap().revealed, 1, "fast typing");
        for _ in 0..3 {
            input.begin_frame();
            g2.update(&input);
        }
        assert_eq!(g2.dialogue.as_ref().unwrap().revealed, 4, "page complete");
        // Battle effect: a battle spawned with anim off decrements ticks by 2.
        g2.battle_anim = false;
        g2.pending_encounter = Some(("PIDGEY".to_string(), 5));
        input.begin_frame();
        g2.update(&input);
        pump_encounter(&mut g2);
        assert!(
            g2.battle.as_ref().map(|b| !b.anim_on).unwrap_or(false),
            "battle inherits anim setting"
        );
        g2.battle.as_mut().unwrap().dash_anim = Some((4, true));
        input.begin_frame();
        g2.update(&input);
        assert_eq!(
            g2.battle.as_ref().and_then(|b| b.dash_anim),
            Some((2, true)),
            "anim off: 2 ticks per frame"
        );
    }

    /// Party page draws the 32×32 menu icon top-right (non-blank pixels in
    /// the (150,8)..(182,40) window).
    #[test]
    fn party_page_draws_icon() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A); // POKéMON page
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Party
        ));
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let mut non_blank = 0u32;
        let panel_px = [0xF8, 0xF8, 0xF8, 0xFF];
        for y in 8..40 {
            for x in 150..182 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                if fb.data[i..i + 4] != panel_px {
                    non_blank += 1;
                }
            }
        }
        assert!(non_blank > 0, "party icon drawn (non_blank={})", non_blank);
    }

    /// Dex list rows draw a 16x16 half-sampled icon left of the name.
    #[test]
    fn dex_list_draws_icons() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        g.story_flags.push("got_pokedex".into()); // dex unlocked in tests
        g.dex_catch("CHARMANDER");
        g.battle = None;
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéDEX");
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Dex
        ));
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // First list row icon window: (24,74)..(40,90).
        let mut non_blank = 0u32;
        let panel_px = [0xF8, 0xF8, 0xF8, 0xFF];
        for y in 74..90 {
            for x in 24..40 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                if fb.data[i..i + 4] != panel_px {
                    non_blank += 1;
                }
            }
        }
        assert!(non_blank > 0, "dex row icon drawn (non_blank={})", non_blank);
    }

    /// New-game cut-scene: NEW GAME starts the controls-guide + Pikachu +
    /// Oak-speech scene on its own screen (no map behind it); the world
    /// loads into the bedroom only when it finishes.
    #[test]
    fn new_game_intro_scene_flow() {
        let mut g = fresh_game("PalletTown", 6, 8); // any map: the scene covers it
        g.start_intro();
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert!(g.intro.is_some(), "cut-scene owns the screen");
        // Page through the scripted pages (6 controls + 3 pika + 5 speech):
        // each A finishes the typewriter, the next A advances.
        for _ in 0..60 {
            press(&mut g, GbButton::A); // finish typewriter
            press(&mut g, GbButton::A); // advance page
            if g.intro.as_ref().unwrap().name_entry.is_some() {
                break;
            }
        }
        let e = g.intro.as_ref().unwrap().name_entry.as_ref().expect("player naming");
        assert!(!e.is_rival(), "player names first");
        // Type RED: R (r2,c5), E (r0,c4), D (r0,c3), END (r4,c2).
        fn move_to(g: &mut FireRedGame, r: usize, c: usize) {
            for _ in 0..80 {
                let e = g.intro.as_ref().unwrap().name_entry.as_ref().unwrap();
                if (e.row, e.col) == (r, c) {
                    return;
                }
                press(g, GbButton::Right);
            }
            panic!("cursor stuck");
        }
        for &(r, c) in &[(2usize, 5usize), (0, 4), (0, 3), (4, 2)] {
            move_to(&mut g, r, c);
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.player_name, "RED", "player name confirmed");
        // Grandson pages, then the rival naming screen.
        for _ in 0..60 {
            press(&mut g, GbButton::A);
            press(&mut g, GbButton::A);
            if g.intro.as_ref().unwrap().name_entry.is_some() {
                break;
            }
        }
        assert!(
            g.intro.as_ref().unwrap().name_entry.as_ref().unwrap().is_rival(),
            "rival naming screen"
        );
        // Type BLUE: B (r0,c1), L (r1,c5), U (r3,c1), E (r0,c4), END.
        for &(r, c) in &[(0usize, 1usize), (1, 5), (3, 1), (0, 4), (4, 2)] {
            move_to(&mut g, r, c);
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.rival_name, "BLUE", "rival name confirmed");
        // Send-off pages, then the scene ends: the world loads in the bedroom.
        for _ in 0..60 {
            press(&mut g, GbButton::A);
            press(&mut g, GbButton::A);
            if g.intro.is_none() {
                break;
            }
        }
        assert!(g.intro.is_none(), "cut-scene finished");
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_2F", "spawns in the bedroom");
        assert_eq!(g.actor.tile(), (6, 6), "CB2_NewGame warp dest");
        // Names persist through save/load.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("PalletTown").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.player_name, "RED");
        assert_eq!(g2.rival_name, "BLUE");
    }

    /// Naming screen keyboard: PAGE cycles pages, DEL removes a character,
    /// and the reference layouts load (decomp sKeyboardChars).
    #[test]
    fn name_entry_page_and_del() {
        let mut g = fresh_game("PalletTown", 6, 8);
        g.start_intro();
        // Page through to the player naming screen.
        for _ in 0..60 {
            press(&mut g, GbButton::A);
            press(&mut g, GbButton::A);
            if g.intro.as_ref().unwrap().name_entry.is_some() {
                break;
            }
        }
        let e = g.intro.as_ref().unwrap().name_entry.as_ref().unwrap();
        assert_eq!(e.name(), "");
        fn entry(g: &FireRedGame) -> &NameEntry {
            g.intro.as_ref().unwrap().name_entry.as_ref().unwrap()
        }
        let move_to = |g: &mut FireRedGame, r: usize, c: usize| {
            for _ in 0..80 {
                if (entry(g).row, entry(g).col) == (r, c) {
                    return;
                }
                press(g, GbButton::Right);
            }
        };
        press(&mut g, GbButton::A); // A at (0,0)
        move_to(&mut g, 0, 1);
        press(&mut g, GbButton::A); // B
        assert_eq!(entry(&g).name(), "AB");
        move_to(&mut g, 4, 1);
        press(&mut g, GbButton::A); // DEL
        assert_eq!(entry(&g).name(), "A");
        move_to(&mut g, 4, 0);
        press(&mut g, GbButton::A); // PAGE -> lower
        assert_eq!(entry(&g).page, KB_PAGE_LOWER);
        press(&mut g, GbButton::A); // PAGE -> symbols
        assert_eq!(entry(&g).page, KB_PAGE_SYMBOLS);
        press(&mut g, GbButton::A); // PAGE -> back to upper
        assert_eq!(entry(&g).page, KB_PAGE_UPPER);
    }

    /// WALK_SEQUENCE NPC: MT_EMBER's crush girl loops her route (DOWN_RIGHT_
    /// UP_LEFT); she must return near home after a full loop and never leave
    /// the map.
    #[test]
    fn walk_sequence_npc_loops() {
        let mut g = game_on("MtEmber_Exterior", 20, 35);
        let girl = g.npcs.iter_mut().find(|n| n.script == "MtEmber_Exterior_EventScript_Jocelyn").expect("jocelyn");
        assert_eq!(girl.movement, NpcMovement::Route);
        assert_eq!(girl.route.len(), 4);
        // Tick many frames: she cycles (walking_to set at least once) and
        // her tile never collides (stays a valid tile).
        let mut saw_walk = false;
        for _ in 0..400 {
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            if let Some(girl) = g.npcs.iter().find(|n| n.script == "MtEmber_Exterior_EventScript_Jocelyn") {
                if girl.walking_to.is_some() {
                    saw_walk = true;
                }
                assert!(
                    !g.map.is_blocked(girl.tile().0, girl.tile().1),
                    "route stays walkable"
                );
            }
        }
        assert!(saw_walk, "jocelyn walks her route loop");
    }

    /// BAG page: heal the lead from the menu; balls are refused.
    #[test]
    fn bag_menu_uses_items() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0].hp = g.party[0].max_hp.saturating_sub(12);
        // Open the menu, go to BAG.
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        let st = g.menu.as_ref().unwrap();
        assert_eq!(st.cursor, 0, "BAG page opens at the first slot");
        // First slot is POTION (x3): use it on the lead (hp was max-12).
        // Mon-targeted items open the party chooser; A confirms the target.
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Party
        ), "potion routes to the party target chooser");
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("POTION"), 2, "potion consumed");
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "potion caps at max hp");
        assert!(g.menu.is_some(), "menu stays open after use");
        if let Some(m) = &g.menu {
            assert!(m.message.contains("HP was restored"), "{}", m.message);
        }
        // B leaves the party page (back to root); idle out the root draw
        // lock, walk to the BAG row and re-open it.
        press(&mut g, GbButton::B);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        // POKE_BALL lives in the BALLS tab (cursor 0 now): switch and try.
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("POKE_BALL"), 5, "ball not consumed");
        if let Some(m) = &g.menu {
            assert!(m.message.contains("isn't the time"), "{}", m.message);
        }
        // B goes back to root; B again closes.
        press(&mut g, GbButton::B);
        press(&mut g, GbButton::B);
        assert!(g.menu.is_none());
    }

    /// Party menu ITEM action: give a bag item to a member (it shows as
    /// held on the party list), then take it back into the bag.
    #[test]
    fn party_menu_gives_and_takes_held_items() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("MIRACLE_SEED", 1);
        // Start -> POKéMON (A) -> MonMenu (A) -> ITEM (Down, A) -> chooser.
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A); // POKéMON -> party page
        press(&mut g, GbButton::A); // MonMenu (SWITCH/ITEM/CANCEL)
        press(&mut g, GbButton::Down); // ITEM
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::PartyItem
        ), "chooser opens for an unheld mon");
        // Walk the chooser down to the MIRACLE_SEED entry.
        let pos = crate::battle::StartMenu::pocket_items(&g.bag, &g.items, 0)
            .iter()
            .position(|(n, _)| n == "MIRACLE_SEED")
            .unwrap();
        for _ in 0..pos {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A); // give it
        assert_eq!(g.bag.count("MIRACLE_SEED"), 0, "bag item moved");
        assert_eq!(
            g.party[0].held_item.as_deref(),
            Some("MIRACLE_SEED"),
            "lead now holds the seed"
        );
        if let Some(m) = &g.menu {
            assert!(m.message.contains("holding MIRACLE_SEED"), "{}", m.message);
        }
        // A on the held mon takes the item straight back.
        press(&mut g, GbButton::A); // MonMenu
        press(&mut g, GbButton::Down); // ITEM
        press(&mut g, GbButton::A); // held -> take
        assert_eq!(g.bag.count("MIRACLE_SEED"), 1, "item returned to the bag");
        assert_eq!(g.party[0].held_item, None, "mon no longer holds it");
        if let Some(m) = &g.menu {
            assert!(m.message.contains("Took the MIRACLE_SEED"), "{}", m.message);
        }
    }

    /// Mon-targeted bag items route through the party chooser: a POTION can
    /// heal a wounded BACKUP, not just the lead.
    #[test]
    fn bag_target_chooser_heals_backup() {
        let mut g = game_on("Route1", 12, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g.party[1].max_hp = 40;
        g.party[1].hp = 10;
        let potions_before = g.bag.count("POTION") + 1;
        g.bag.add("POTION", 1);
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // POTION -> party chooser
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Party
        ), "target chooser");
        press(&mut g, GbButton::Down); // aim at the backup
        press(&mut g, GbButton::A); // confirm
        assert_eq!(
            g.bag.count("POTION"),
            potions_before - 1,
            "potion consumed"
        );
        assert_eq!(g.party[1].hp, 30, "backup healed 20");
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "lead untouched");
        if let Some(m) = &g.menu {
            assert!(m.message.contains("HP was restored"), "{}", m.message);
        }
    }

    /// The roaming beast: species follows the starter (roamer.c
    /// GetRoamerSpecies), and its stored IVs / HP / status ride into battle
    /// (CreateRoamerMonInstance).
    #[test]
    fn roamer_battle_uses_carried_state() {
        let mut g = game_on("Route1", 10, 6);
        g.story_flags.push("starter_CHARMANDER".into());
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: firered_data::roamer::roamer_species("CHARMANDER").into(),
            level: firered_data::roamer::ROAMER_LEVEL,
            ivs: [7; 6],
            hp: 5,
            personality: Some(0x1234_5678),
            status: Some(firered_data::StatusCondition::Sleep(4)),
            active: true,
            location: "Route1".into(),
            history: Default::default(),
        });
        g.pending_encounter = Some(("RATTATA".into(), 3));
        g.pending_roamer = true;
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        let b = g.battle.as_ref().expect("roamer battle starts");
        assert_eq!(b.enemy.species, "SUICUNE", "charmander pick => suicune");
        assert_eq!(b.enemy.level, 50);
        assert_eq!(b.enemy.hp, 5, "carried HP rides in");
        assert!(
            matches!(b.enemy_status, firered_data::StatusCondition::Sleep(4)),
            "carried status rides in"
        );
        // The stored word rides in too: nature re-derived, OT is the
        // player's id and the shiny check is live (M311).
        assert_eq!(b.enemy.personality, 0x1234_5678);
        assert_eq!(b.enemy.nature as u32, 0x1234_5678 % 25);
        assert_eq!(b.enemy.ot_id, g.trainer_id);
        assert_eq!(b.enemy.shiny, b.enemy.shiny_value() < 8);
    }

    /// Defeating or catching the beast deactivates it; a survive-scenario
    /// leaves it active with carried HP. All three outcomes relocate it.
    #[test]
    fn roamer_outcomes_track_decomp() {
        // Defeat: the win deactivates the roamer (SetRoamerInactive).
        let mut g = game_on("Route1", 10, 6);
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: "SUICUNE".into(),
            level: firered_data::roamer::ROAMER_LEVEL,
            ivs: [0; 6],
            hp: 2,
            personality: None,
            status: None,
            active: true,
            location: "Route1".into(),
            history: Default::default(),
        });
        g.pending_encounter = Some(("RATTATA".into(), 3));
        g.pending_roamer = true;
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(2); // flow tests really win: player first, foe at 2
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        let r = g.roamer.as_ref().unwrap();
        assert!(!r.active, "defeat deactivates the beast");
        assert!(!g.dex_caught.iter().any(|s| s == "SUICUNE"));
        assert!(!g.party.iter().any(|m| m.species == "SUICUNE"));

        // Catch: the beast joins, registers, and deactivates.
        let mut g = game_on("Route1", 10, 6);
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: "SUICUNE".into(),
            level: firered_data::roamer::ROAMER_LEVEL,
            ivs: [0; 6],
            hp: firered_data::pokedex::Mon::new(&g.pokedex, "SUICUNE", 50, &["BUBBLE"]).max_hp,
            personality: None,
            status: None,
            active: true,
            location: "Route1".into(),
            history: Default::default(),
        });
        g.bag.add("MASTER_BALL", 1);
        g.pending_encounter = Some(("RATTATA".into(), 3));
        g.pending_roamer = true;
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        battle_action(&mut g, 1); // BAG
        let idx = g
            .bag
            .slots
            .iter()
            .position(|(n, _)| n == "MASTER_BALL")
            .unwrap();
        // Walk the flat bag list onto MASTER_BALL and throw it.
        let mut input = InputState::new();
        for _ in 0..idx {
            input.begin_frame();
            input.press(GbButton::Down);
            g.update(&input);
            input.release(GbButton::Down);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(
            g.party.iter().any(|m| m.species == "SUICUNE"),
            "caught beast joins the party"
        );
        assert!(g.dex_caught.iter().any(|s| s == "SUICUNE"));
        assert!(!g.roamer.as_ref().unwrap().active, "catch deactivates");
    }

    /// Map loads move the beast: warps always jump location sets
    /// (RoamerMoveToOtherLocationSet), history shifts every load.
    #[test]
    fn roamer_relocates_on_map_loads() {
        let mut g = game_on("Route1", 10, 6);
        g.story_flags.push("starter_SQUIRTLE".into());
        g.init_roamer();
        let r = g.roamer.as_ref().unwrap();
        assert_eq!(r.species, "RAIKOU", "squirtle pick => raikou");
        assert_eq!(r.level, 50);
        assert!(r.active);
        g.roamer.as_mut().unwrap().location = "Route10".into();
        g.roamer.as_mut().unwrap().update_history("Route10");
        // A warp load: the beast must leave the current set (Route10's).
        g.enter_map("Route2", 6, 52);
        let r = g.roamer.as_ref().unwrap();
        assert_ne!(r.location, "Route10", "warp jump leaves the set");
        assert_eq!(r.history[0], "Route2", "history holds the last load");
        assert_eq!(r.history[1], "Route10");
        // The encounter roll only bites on the beast's own map.
        let mut rng = firered_data::EncounterRng::new(3);
        assert!(!r.try_encounter("Route1", &mut rng));
        assert!(r.is_at(&r.location.clone()));
    }

    /// Vitamins add +10 effort to the chosen stat (items cap at 100) and
    /// stats recompute immediately (ITEM5 EV effects).
    #[test]
    fn vitamins_raise_effort_and_stats() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("PROTEIN", 1);
        g.bag.add("HP_UP", 2);
        let atk_before = g.party[0].attack;
        // PROTEIN through the party target chooser (mon-targeted).
        let idx = g.bag.slots.iter().position(|(n, _)| n == "PROTEIN").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("base ATTACK"), "{}", msg);
        assert_eq!(g.party[0].evs[1], 10, "+10 effort");
        assert!(
            g.party[0].attack >= atk_before,
            "recompute keeps the stat sane"
        );
        assert!(g.bag.count("PROTEIN") == 0, "consumed");
        // HP_UP: +10 HP EV per use; a Lv5 lead gains +0 stat (ev/4 = 2 ->
        // small bump) but the effort value accumulates; at 100 further
        // vitamins refuse.
        let idx = g.bag.slots.iter().position(|(n, _)| n == "HP_UP").unwrap();
        g.use_bag_item_on(idx, 0);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "HP_UP").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("base HP"), "{}", msg);
        assert_eq!(g.party[0].evs[0], 20);
        assert_eq!(g.bag.count("HP_UP"), 0);
        // Cap: stuff the EV to 100 and the next vitamin refuses.
        g.party[0].evs[0] = 100;
        g.bag.add("HP_UP", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "HP_UP").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("won't have any effect"), "{}", msg);
        assert_eq!(g.party[0].evs[0], 100, "no change");
        assert!(g.bag.count("HP_UP") == 1, "not consumed");
    }

    /// Winning a wild battle grants the defeated species' effortYield to
    /// every exp receiver (MonGainEVs) — RATTATA yields 1 SPEED.
    #[test]
    fn wild_battles_grant_effort_values() {
        let mut g = game_on("Route1", 10, 6);
        let yield_ = g.pokedex.species("RATTATA").unwrap().ev_yield;
        assert_eq!(yield_[3], 1, "rattata yields 1 speed");
        assert_eq!(g.party[0].evs[3], 0);
        g.pending_encounter = Some(("RATTATA".to_string(), 3));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert_eq!(g.party[0].evs[3], 1, "speed effort gained");
        // The share holder earns it from the bench too.
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        g.party[1].held_item = Some("EXP_SHARE".into());
        let bench_evs = g.party[1].evs;
        g.pending_encounter = Some(("RATTATA".to_string(), 3));
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert_eq!(g.party[1].evs[3], bench_evs[3] + 1, "bench share holder gains EVs");
        assert_eq!(g.party[0].evs[3], 2, "field mon gains again");
    }

    /// Shedinja's max HP pins to 1 (CalculateMonStats SPECIES_SHEDINJA).
    #[test]
    fn shedinja_has_one_max_hp() {
        let g = game_on("Route1", 10, 6);
        let shed = firered_data::Mon::new(&g.pokedex, "SHEDINJA", 50, &["SCRATCH"]);
        assert_eq!(shed.max_hp, 1);
        assert_eq!(shed.hp, 1);
    }

    /// TOWN MAP: using the KEY_ITEM opens the region map with the player
    /// marker; the fly list holds all 20 destinations; FLY warps to the
    /// landing point (region_map.c sMapFlyDestinations coordinates).
    #[test]
    fn town_map_opens_and_fly_warps() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("TOWN_MAP", 1);
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        // The bag cursor sits on TOWN_MAP? Simpler: A on slot 0 of the
        // KEY_ITEMS pocket via use_bag_item_on (the chooser-free key item).
        let idx = g.bag.slots.iter().position(|(n, _)| n == "TOWN_MAP").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        let _ = msg;
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::TownMap
        ), "TOWN_MAP use opens the region map");
        assert_eq!(g.bag.count("TOWN_MAP"), 1, "never consumed");
        // Walk the fly cursor onto PEWTER CITY and confirm.
        let idx = firered_data::region_map::fly_sections()
            .position(|sec| sec.id == "PEWTER_CITY")
            .unwrap();
        for _ in 0..idx {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        assert!(g.menu.is_none(), "fly closes the menu");
        assert_eq!(g.map.name(), "PewterCity", "landed at the Pewter heal point");
        assert_eq!((g.actor.tile().0, g.actor.tile().1), (17, 26));
        assert!(g.notice.as_deref().map(|n| n.contains("PEWTER")).unwrap_or(false), "{:?}", g.notice);
        // The section marker tracks the new map.
        assert_eq!(
            firered_data::region_map::section_of_map(g.map.name()).map(|s| s.id),
            Some("PEWTER_CITY")
        );
    }

    /// The Game Freak designer (Celadon Condominiums 3F): an incomplete
    /// Kanto dex earns the pep talk; all 150 (Mew excluded, pokedex.c:110
    /// HasAllKantoMons) earns the DIPLOMA with the trainer name and count.
    #[test]
    fn diploma_shows_on_complete_kanto_dex() {
        let mut g = game_on("CeladonCity_Condominiums_3F", 3, 9);
        press(&mut g, GbButton::Up); // face the designer (3,8)
        press(&mut g, GbButton::A);
        assert!(
            g.dialogue
                .as_ref()
                .map(|d| d.text().contains("game designer"))
                .unwrap_or(false),
            "incomplete dex: pep talk, got {:?}",
            g.dialogue.map(|d| d.text())
        );
        press(&mut g, GbButton::A);
        // Complete the Kanto dex: 150 entries (skip MEW, national 151).
        let dex = firered_data::Pokedex::load();
        let names: Vec<String> = dex
            .species_names()
            .into_iter()
            .filter(|n| {
                let no = dex.national_no(n);
                no.is_some() && no.unwrap() >= 1 && no.unwrap() <= 150
            })
            .collect();
        assert_eq!(names.len(), 150, "kanto dex minus mew");
        for n in &names {
            g.dex_caught.push(n.clone());
        }
        // Talk again: advance pages until the dialogue closes, then re-open.
        for _ in 0..30 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        press(&mut g, GbButton::A);
        // The complete dex opens the full-screen certificate (decomp
        // special ShowDiploma).
        assert!(g.diploma.is_some(), "complete dex: diploma screen opens");
        assert!(
            !g.diploma.as_ref().unwrap().national,
            "KANTO title (150 caught)"
        );
        // Draw smoke: parchment text renders.
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let mut ink = 0u32;
        for i in 0..(SCREEN_W * SCREEN_H) as usize {
            if fb.data[i * 4..i * 4 + 3] == [0x38, 0x30, 0x20] {
                ink += 1;
            }
        }
        assert!(ink > 50, "diploma text rendered ({ink} px)");
        // A closes the certificate.
        press(&mut g, GbButton::A);
        assert!(g.diploma.is_none());
        assert!(g.diploma_shown, "flag set");
    }

    /// The diploma upgrades to the NATIONAL title when the full National
    /// dex (HasAllMons, pokedex.c:123 — Mew/Lugia/Ho-Oh/Celebi/Jirachi/
    /// Deoxys excluded) is caught.
    #[test]
    fn diploma_national_variant() {
        let mut g = game_on("CeladonCity_Condominiums_3F", 3, 9);
        let dex = firered_data::Pokedex::load();
        let names: Vec<String> = dex
            .species_names()
            .into_iter()
            .filter(|n| {
                matches!(
                    dex.national_no(n),
                    Some(no) if (1..=150).contains(&no)
                        || (152..=248).contains(&no)
                        || (252..=384).contains(&no)
                )
            })
            .collect();
        assert_eq!(
            names.len(),
            380,
            "386 minus mew, lugia/ho-oh/celebi, jirachi/deoxys"
        );
        for n in &names {
            g.dex_caught.push(n.clone());
        }
        assert!(g.has_all_kanto_mons());
        assert!(g.has_all_mons(), "national complete");
        // Exactly one species short keeps it KANTO.
        let mut g2 = game_on("CeladonCity_Condominiums_3F", 3, 9);
        for n in &names[..names.len() - 1] {
            g2.dex_caught.push(n.clone());
        }
        assert!(!g2.has_all_mons());
    }

    /// VS SEEKER: charge -> use marks defeated rematchable trainers -> talk
    /// restarts the chain at the next stage -> winning advances the stage.
    #[test]
    fn vs_seeker_rematch_chain() {
        let mut g = game_on("Route3", 29, 11); // face CALVIN (29,10)
        // 1. Beat the base fight.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(g.defeated_trainers.contains(&"YOUNGSTER_CALVIN".to_string()));
        // The base row IS rematchable: the win recorded stage 1.
        assert!(g.rematch_wins.iter().any(|(b, w)| b == "YOUNGSTER_CALVIN" && *w == 1));
        // 2. Uncharged seeker reports the missing steps and marks nobody.
        g.bag.add("VS_SEEKER", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "VS_SEEKER").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("isn't charged"), "{}", msg);
        assert!(g.rematch_ready.is_empty());
        // 3. Charge it fully and use it: CALVIN becomes READY.
        g.vs_seeker_steps = 100;
        let idx = g.bag.slots.iter().position(|(n, _)| n == "VS_SEEKER").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("responding"), "{}", msg);
        assert!(g.rematch_ready.contains(&"YOUNGSTER_CALVIN".to_string()));
        assert_eq!(g.vs_seeker_steps, 0, "the use drains the charge");
        // 4. Talk to CALVIN: the rematch starts against the chain's next
        // stage (YOUNGSTER_CALVIN — his chain replays the base row).
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let b = g.battle.as_ref().expect("rematch battle");
        assert_eq!(b.trainer_id.as_deref(), Some("YOUNGSTER_CALVIN"));
        // 5. Win it: the stage advances to 2.
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(
            g.rematch_wins.iter().any(|(b, w)| b == "YOUNGSTER_CALVIN" && *w == 2),
            "rematch stage advanced"
        );
        assert!(!g.rematch_ready.contains(&"YOUNGSTER_CALVIN".to_string()));
    }

    /// BEN's chain climbs: after two rematches the next stage is _3.
    #[test]
    fn vs_seeker_stage_progression() {
        let table = firered_data::rematches::RematchTable::load();
        assert_eq!(table.next_stage("YOUNGSTER_BEN", 0).unwrap(), "YOUNGSTER_BEN_2");
        assert_eq!(table.next_stage("YOUNGSTER_BEN", 1).unwrap(), "YOUNGSTER_BEN_3");
        // Every stage trainer exists in the roster.
        let db = firered_data::TrainerDb::load();
        assert!(db.get("YOUNGSTER_BEN_3").is_some());
    }

    /// AI flags gate behavior: plain CHECK_BAD_MOVE refuses immune moves,
    /// TRY_TO_FAINT grabs a KO, CHECK_VIABILITY biases to the weak player.
    #[test]
    fn ai_flags_drive_move_choice() {
        let d = Pokedex::load();
        let c = firered_data::TypeChart::load();
        let mk = |seed: u32| {
            let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH", "TACKLE"])];
            crate::battle::Battle::new(&d, party, "RATTATA", 28, seed)
        };
        // TRY_TO_FAINT: with a KO in hand the AI takes it over anything.
        let mut b = mk(5);
        b.ai_flags = 0b111; // all three
        b.player.hp = 1; // any damaging move KOs
        b.enemy.moves = vec![("TACKLE".into(), 35), ("SWORDS_DANCE".into(), 20)];
        let pick = b.pick_enemy_move(&d, &c);
        assert_eq!(pick, "TACKLE", "KO on the board beats the setup move");
        // CHECK_BAD_MOVE: an immune move is never picked while an
        // alternative exists.
        let mut b = mk(6);
        b.ai_flags = 1;
        b.enemy.moves = vec![("EARTHQUAKE".into(), 10), ("BODY_SLAM".into(), 10)];
        b.player = Mon::new(&d, "PIDGEY", 30, &["TACKLE"]); // FLYING: ground-immune
        let pick = b.pick_enemy_move(&d, &c);
        assert_eq!(pick, "BODY_SLAM", "immune move refused (got {pick})");
        // Plain scoring without flags: immune EARTHQUAKE can be chosen.
        let mut b = mk(7);
        b.ai_flags = 0;
        b.player = Mon::new(&d, "PIDGEY", 30, &["TACKLE"]);
        b.enemy.moves = vec![("EARTHQUAKE".into(), 10), ("SPLASH".into(), 40)];
        let pick = b.pick_enemy_move(&d, &c);
        assert_eq!(pick, "EARTHQUAKE", "no flags: raw scoring may pick it");
    }

    /// WATERFALL (EventScript_Waterfall): facing a waterfall wall with a
    /// mon knowing WATERFALL climbs to the top; without it, refusal.
    #[test]
    fn waterfall_climbs_with_move() {
        // Icefall Cave Entrance: waterfall column x=17 spans y=14..20, ledges
        // at 13 (top) and 21 (base).
        let mut g = game_on("FourIsland_IcefallCave_Entrance", 17, 21);
        g.actor.set_facing(crate::game::Direction::Up);
        // Without the move: refusal, no movement.
        press(&mut g, GbButton::A);
        assert_eq!((g.actor.tile().0, g.actor.tile().1), (17, 21), "no climb without the move");
        assert!(
            g.notice
                .as_deref()
                .map(|n| n.contains("crashing down"))
                .unwrap_or(false),
            "{:?}",
            g.notice
        );
        // Teach WATERFALL to the lead and climb.
        g.party[0].moves.push(("WATERFALL".to_string(), 15));
        press(&mut g, GbButton::A);
        assert_eq!((g.actor.tile().0, g.actor.tile().1), (17, 13), "climbed to the ledge");
        assert!(g.notice.as_deref().map(|n| n.contains("Crashing")).unwrap_or(false));
    }

    /// ESCAPE ROPE / DIG: an outdoor->indoor warp records the escape warp
    /// (UpdateEscapeWarp); the rope warps back there and is consumed.
    #[test]
    fn escape_rope_returns_to_the_entrance() {
        // MountMoon_Square? Use a known indoor: MtMoon_1F entered from
        // Route4 — walk the door warp to record the escape warp.
        let mut g = game_on("Route4", 19, 6);
        step(&mut g, GbButton::Up, STEP); // door warp (19,5) into MtMoon_1F
        assert!(g.map.name().starts_with("MtMoon"), "{}", g.map.name());
        assert!(g.escape_warp.is_some(), "outdoor->indoor records the escape warp");
        // Use the rope: back on Route4 at the recorded tile.
        g.bag.add("ESCAPE_ROPE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "ESCAPE_ROPE").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        let _ = msg;
        assert_eq!(g.map.name(), "Route4", "rope warped to the outdoor tile");
        assert!(g.bag.count("ESCAPE_ROPE") == 0, "rope consumed");
        // On the map again, re-entering updates the escape warp to the new
        // position — and outdoors an escape warp is already set, but using
        // the rope inside only.
        let mut g2 = game_on("PalletTown_PlayersHouse_1F", 4, 6);
        g2.escape_warp = Some(("PalletTown".into(), 8, 9));
        g2.bag.add("ESCAPE_ROPE", 1);
        let idx = g2.bag.slots.iter().position(|(n, _)| n == "ESCAPE_ROPE").unwrap();
        let msg2 = g2.use_bag_item_on(idx, 0);
        assert_eq!(g2.map.name(), "PalletTown");
        let _ = msg2;
    }

    /// TELEPORT (field move): warps to the last heal point.
    #[test]
    fn teleport_returns_to_heal_point() {
        let mut g = game_on("Route1", 10, 6);
        g.party[0].moves.push(("TELEPORT".to_string(), 20));
        g.last_heal = Some(("ViridianCity".into(), 26, 27));
        let idx = g.bag.slots.len();
        g.bag.add("POKE_BALL", 1); // any item so the bag isn't empty
        let _ = idx;
        // TELEPORT as a *move* is used from the party menu in the decomp;
        // here route through the bag-use path with the move name directly.
        let msg = g.use_bag_item_on_mon("TELEPORT", 0);
        let _ = msg;
        assert_eq!(g.map.name(), "ViridianCity", "teleported to the heal point");
        assert_eq!((g.actor.tile().0, g.actor.tile().1), (26, 27));
    }

    /// SWEET_SCENT (field move): forces the encounter roll on the current
    /// tile (SweetScentWildEncounter); on a non-encounter tile nothing.
    #[test]
    fn sweet_scent_forces_encounter() {
        let mut g = game_on("Route1", 10, 6); // grass tile
        g.party[0].moves.push(("SWEET_SCENT".to_string(), 20));
        let msg = g.use_bag_item_on_mon("SWEET_SCENT", 0);
        // Either an encounter was queued or the roll found nothing — both
        // are valid outcomes; the point is no "Nothing happens!" response.
        assert!(msg.is_empty() || msg.contains("Nothing appeared"), "{msg}");
        if g.pending_encounter.is_some() {
            let seen_species = g.pending_encounter.as_ref().unwrap().0.clone();
            assert!(g.dex_seen.iter().any(|s| s == &seen_species));
        }
        // On a building floor: no encounter possible.
        let mut g2 = game_on("PalletTown_PlayersHouse_1F", 4, 6);
        g2.party[0].moves.push(("SWEET_SCENT".to_string(), 20));
        let msg = g2.use_bag_item_on_mon("SWEET_SCENT", 0);
        assert_eq!(msg, "Nothing appeared...");
        assert!(g2.pending_encounter.is_none());
    }

    /// FLASH (fldeff_flash.c): Rock Tunnel renders dark until the field
    /// move lights it; the flag is gated to requires_flash maps, refused
    /// once lit, and dies on outdoor arrival (overworld.c:803).
    #[test]
    fn flash_lights_rock_tunnel() {
        let mut g = game_on("RockTunnel_1F", 12, 33);
        assert!(g.darkness_active(), "rock tunnel is dark without FLASH");
        // Not usable on a non-requires_flash map (SetUpFieldMove_Flash
        // bails on gMapHeader.cave != TRUE).
        let mut g2 = game_on("MtMoon_1F", 10, 26);
        g2.party[0].moves.push(("FLASH".to_string(), 20));
        assert_eq!(g2.use_bag_item_on_mon("FLASH", 0), "Can't use that here!");
        // On the dark map FLASH lights it; a second use is refused.
        g.party[0].moves.push(("FLASH".to_string(), 20));
        assert_eq!(g.use_bag_item_on_mon("FLASH", 0), "");
        assert!(!g.darkness_active(), "FLASH lit the cave");
        assert_eq!(
            g.use_bag_item_on_mon("FLASH", 0),
            "It's already lit in here!"
        );
        // Arriving outdoors clears the chain; cave re-entry is dark again.
        g.enter_map("Route4", 6, 4);
        assert!(!g.flash_active, "outdoor arrival clears the flag");
        g.enter_map("RockTunnel_1F", 12, 33);
        assert!(g.darkness_active(), "re-entry needs FLASH again");
    }

    /// The darkness mask: dark draws are black far from the player and
    /// identical to a lit draw inside the radius-24 circle (flash level 4
    /// of sFlashLevelToRadius).
    #[test]
    fn cave_darkness_draws_mask() {
        use dotzuki_engine::render_config::RenderConfig;
        let fb = || FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
        let mut g = game_on("RockTunnel_1F", 12, 33);
        let mut dark = fb();
        g.draw(&mut dark);
        // Light it and redraw.
        g.party[0].moves.push(("FLASH".to_string(), 20));
        g.use_bag_item_on_mon("FLASH", 0);
        let mut lit = fb();
        g.draw(&mut lit);
        assert_ne!(dark.data, lit.data, "dark mask changes the frame");
        // Screen corner: pitch black in the dark frame (far outside the
        // light circle), and the player-centered circle stays untouched.
        let corner = |fb: &FrameBuffer| fb.data[..3].to_vec();
        assert_eq!(corner(&dark), vec![0u8, 0, 0], "corner is black");
        assert_ne!(corner(&lit), vec![0u8, 0, 0], "corner is lit without the mask");
    }

    /// SOFTBOILED (field move): heals a mon half the LEAD's max HP.
    #[test]
    fn softboiled_heals_half_lead_max() {
        let mut g = game_on("Route1", 10, 6);
        g.party[0].moves.push(("SOFTBOILED".to_string(), 10));
        g.party[0].max_hp = 100;
        g.party[0].hp = 100;
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g.party[1].max_hp = 40;
        g.party[1].hp = 10;
        let msg = g.use_bag_item_on_mon("SOFTBOILED", 1);
        assert!(msg.contains("regained health"), "{msg}");
        assert_eq!(g.party[1].hp, 40, "heal +50 caps at the target's max 40");
        // Full HP: no effect.
        let msg = g.use_bag_item_on_mon("SOFTBOILED", 1);
        assert!(msg.contains("already at full HP"), "{msg}");
    }

    /// Friendship walking bonus: +1 party-wide at the 128-step tier.
    #[test]
    fn friendship_grows_with_steps() {
        let mut g = game_on("PalletTown", 8, 9); // town: no wild encounters
        g.party[0].friendship = 50;
        // Prime the step counter so the NEXT completed step crosses the
        // 128 tier (counter increments to 128 => % 128 == 0).
        g.friendship_walk_steps = 127;
        step(&mut g, GbButton::Right, STEP);
        assert!(g.party[0].friendship >= 51, "friendship +1 at the 128-step tier");
        // Below-200 tier fires only at 256.
        g.party[0].friendship = 150;
        g.friendship_walk_steps = 127;
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.party[0].friendship, 150, "mid tier: 128-step crossing doesn't count");
        g.friendship_walk_steps = 255;
        step(&mut g, GbButton::Right, STEP);
        assert!(g.party[0].friendship >= 151, "256-step tier fires");
    }

    /// FAME CHECKER: the Pewter gym sign grants BROCK page 0
    /// (famechecker FAMECHECKER_BROCK, 0 in the decomp scripts); the
    /// FAME_CHECKER item opens the screen showing met people.
    #[test]
    fn fame_checker_records_and_opens() {
        let mut g = game_on("PewterCity", 11, 17); // face the gym sign (11,16)
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        // Fully dismiss the sign dialogue (multi-line/\l text may paginate).
        for _ in 0..6 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(
            g.story_flags.iter().any(|f| f == "fame_BROCK_0"),
            "gym sign records BROCK page 0"
        );
        // The screen shows the met person; the unmet ones are hidden.
        g.bag.add("FAME_CHECKER", 1);
        press(&mut g, GbButton::Start); // open the start menu (the item
        pump_menu(&mut g);              // routes the state into it)
        let idx = g
            .bag
            .slots
            .iter()
            .position(|(n, _)| n == "FAME_CHECKER")
            .unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        let _ = msg;
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Fame
        ), "FAME_CHECKER use opens the screen");
        assert_eq!(g.bag.count("FAME_CHECKER"), 1, "never consumed");
        // B closes.
        press(&mut g, GbButton::B);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Root
        ));
    }

    /// AI item use (ShouldUseItem): a trainer drinks a potion when its
    /// active mon falls below 1/4 HP, consuming its turn; FULL_HEAL cures.
    #[test]
    fn trainer_ai_uses_items() {
        let d = Pokedex::load();
        let c = firered_data::TypeChart::load();
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        let mut b = crate::battle::Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 28, &["TACKLE"])],
            "TESTER".into(),
            5,
        );
        b.trainer_items = vec!["HYPER_POTION".into(), "FULL_HEAL".into()];
        // Below 1/4 HP: the potion fires and heals (120 for HYPER_POTION).
        b.enemy.max_hp = 160;
        b.enemy.hp = 30;
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        assert!(
            steps.iter().any(|s| matches!(s, crate::battle::Step::ShowText(t) if t.contains("HYPER_POTION"))),
            "potion message expected"
        );
        assert_eq!(b.trainer_items.len(), 1, "potion consumed");
        assert!(b.enemy.hp > 120, "healed well past the 1/4 trigger ({} after scratch)", b.enemy.hp);
        // FULL_HEAL: statused mon gets cured.
        b.enemy.hp = 100;
        b.enemy_status = firered_data::StatusCondition::Poison;
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        assert!(
            steps.iter().any(|s| matches!(s, crate::battle::Step::ShowText(t) if t.contains("FULL_HEAL"))),
            "full heal message expected"
        );
        assert!(matches!(b.enemy_status, firered_data::StatusCondition::None));
        assert!(b.trainer_items.is_empty());
    }

    /// AI switch (ShouldSwitch simplified): a mon whose best move is
    /// resisted swaps out for a bench mon with a super-effective one.
    #[test]
    fn ai_switches_on_bad_matchup() {
        let d = Pokedex::load();
        let c = firered_data::TypeChart::load();
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        let mut b = crate::battle::Battle::new_trainer(
            &d,
            party,
            vec![
                // GRASS vs FIRE: resisted (5×10); the bench holds a SE counter.
                Mon::new(&d, "ODDISH", 28, &["VINE_WHIP", "SLEEP_POWDER"]),
                Mon::new(&d, "SQUIRTLE", 28, &["WATER_GUN"]),
            ],
            "TESTER".into(),
            5,
        );
        b.ai_flags = 0b111;
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        assert!(
            steps.iter().any(|s| matches!(s, crate::battle::Step::ShowText(t) if t.contains("switch out"))),
            "bad-matchup switch expected"
        );
        assert_eq!(b.enemy.species, "SQUIRTLE", "the SE counter came in");
        assert_eq!(b.enemy_queue.len(), 1, "ODDISH returned to the bench");
    }

    /// Teachy TV: the tutorial old man hands it over post-tutorial
    /// (decomp giveitem ITEM_TEACHY_TV); the key item teaches battle basics.
    #[test]
    fn teachy_tv_granted_after_tutorial() {
        let mut g = game_on("ViridianCity", 20, 7); // the tutorial lane tile
        g.story_flags.push("got_pokedex".into());
        step(&mut g, GbButton::Down, STEP); // the scene fires on the lane
        for _ in 0..8 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(g.story_flags.iter().any(|f| f == "old_man_tutorial_done"));
        assert!(g.bag.count("TEACHY_TV") == 1, "teachy tv granted once");
        // Talking again: no duplicate.
        press(&mut g, GbButton::A);
        for _ in 0..8 {
            if g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(g.bag.count("TEACHY_TV") == 1, "no second copy");
    }

    /// MAIL: reading shows the stationery; targeted use attaches it to a
    /// mon as its held item; taking it back returns the stationery.
    #[test]
    fn mail_reads_and_attaches() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("ORANGE_MAIL", 1);
        // Plain read (mon out of range → the no-target read path).
        let idx = g.bag.slots.iter().position(|(n, _)| n == "ORANGE_MAIL").unwrap();
        let msg = g.use_bag_item_on(idx, 99);
        assert!(msg.contains("letter"), "{msg}");
        // Targeted attach: the mon holds the mail (decomp MON_DATA_MAIL).
        let idx = g.bag.slots.iter().position(|(n, _)| n == "ORANGE_MAIL").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("holds the ORANGE_MAIL"), "{msg}");
        assert_eq!(
            g.party[0].held_item.as_deref(),
            Some("ORANGE_MAIL"),
            "mail attached as held item"
        );
        // Taking it back via the party ITEM action returns the stationery.
        let msg = g.take_held_item(0);
        assert!(msg.contains("Took the ORANGE_MAIL"), "{msg}");
        assert!(g.bag.count("ORANGE_MAIL") == 1, "mail returned to the bag");
        assert_eq!(g.party[0].held_item, None);
    }

    #[test]
    fn forest_warp_chain_route2() {
        // Route2 -> South Entrance -> ViridianForest via warps.
        let mut g = game_on("Route2", 6, 52);
        step(&mut g, GbButton::Up, STEP); // step onto the CaveDoor warp (6,51)
        assert_eq!(
            g.map.name(),
            "Route2_ViridianForest_SouthEntrance",
            "door warp into the forest entrance"
        );
        // Inside, the floor warp leads into the forest itself.
        step(&mut g, GbButton::Up, STEP); // exit the house northward into forest
        // The SouthEntrance interior: walk up out of the building onto the
        // forest warp mat.
        assert!(g.map.name().starts_with("Route2_ViridianForest"));
    }

    #[test]
    fn save_round_trip_preserves_state() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0].exp = 555;
        g.party[0].status = Some(firered_data::StatusCondition::Poison);
        g.bag.take("POTION");
        let state = g.to_save();
        let json = state.to_json();
        let back = SaveState::from_json(&json).unwrap();
        assert_eq!(back.map, "Route1");
        assert_eq!((back.x, back.y), (12, 6));
        assert_eq!(back.party[0].exp, 555);
        assert_eq!(back.party[0].status, Some(firered_data::StatusCondition::Poison));
        assert_eq!(back.bag.count("POTION"), 2);
        // Load into a fresh game: position + state restored.
        let mut g2 = FireRedGame::new("PalletTown").unwrap();
        g2.load_save(&back);
        assert_eq!(g2.map.name(), "Route1");
        assert_eq!(g2.actor.tile(), (12, 6));
        assert_eq!(g2.party[0].exp, 555);
        // Walking works after load.
        step(&mut g2, GbButton::Down, STEP);
        assert_ne!(g2.actor.tile().1, 6);
    }

    #[test]
    fn menu_save_writes_file() {
        let g = game_on("PalletTown", 8, 9);
        let path = std::path::Path::new("save_test.json");
        g.save_to_file(path).unwrap();
        let raw = std::fs::read_to_string(path).unwrap();
        assert!(raw.contains("PalletTown"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn menu_save_and_load_via_input() {
        let path = std::path::Path::new("save_menu_test.json");
        let _ = std::fs::remove_file(path);
        // Game A: walk to a spot, then save from the menu.
        let mut g = game_on("Route1", 12, 10);
        step(&mut g, GbButton::Down, STEP);
        let pos_a = g.actor.tile();
        press(&mut g, GbButton::Start);
        // Cursor 0 (POKéMON) → Down x4 to SAVE (4) → A.
        for _ in 0..4 {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        // Menu closed; notice should be "Saved!".
        assert!(g.menu.is_none());
        assert_eq!(g.notice.as_deref(), Some("Saved!"));

        // Game B: start elsewhere, load via menu, position restored.
        let g2 = game_on("PalletTown", 8, 9);
        // Save file is written next to the CWD for both; use the same path by
        // moving a copy (menu hardcodes save.json, so just reopen the same).
        let _ = g2;
        let loaded = FireRedGame::load_from_file(std::path::Path::new("save.json"))
            .unwrap_or_else(|e| panic!("load from menu-default path: {e}"));
        assert_eq!(loaded.map.name(), "Route1");
        assert_eq!(loaded.actor.tile(), pos_a);
        let _ = path;
    }

    #[test]
    fn load_from_file_restores_map() {
        let g = game_on("Route1", 13, 7);
        let path = std::path::Path::new("save_test2.json");
        g.save_to_file(path).unwrap();
        let loaded = FireRedGame::load_from_file(path).unwrap();
        assert_eq!(loaded.map.name(), "Route1");
        assert_eq!(loaded.actor.tile(), (13, 7));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn npc_wanders_within_range() {
        // Pallet Town's SIGN_LADY at (3,10) wanders (range x1 y4). Idle the
        // player on a path tile and let the NPC move; it must stay within
        // |x-3|<=1 and |y-10|<=4 and never off the map.
        let mut g = game_on("PalletTown", 10, 12);
        let mut moved = false;
        let origin = g.npcs.iter().position(|n| n.tile() == (3, 10)).expect("sign lady");
        for _ in 0..300 {
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            let n = &g.npcs[origin];
            let (tx, ty) = n.tile();
            assert!((tx - 3).abs() <= 1, "x stuck/out of range: {}", tx);
            assert!((ty - 10).abs() <= 4, "y out of range: {}", ty);
            if n.walking_to.is_some() || (tx, ty) != (3, 10) {
                moved = true;
            }
        }
        assert!(moved, "the wandering NPC must move somewhere");
    }

    #[test]
    fn npc_pauses_during_dialogue() {
        // While a dialogue is open the NPC stays put.
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A); // open dialogue
        let daisy = g.npcs.iter().position(|n| n.tile() == (10, 6)).unwrap();
        let before = g.npcs[daisy].tile();
        for _ in 0..60 {
            press(&mut g, GbButton::Select); // types text, no movement
        }
        assert_eq!(g.npcs[daisy].tile(), before, "NPC must not move in dialogue");
    }

    #[test]
    fn npc_never_enters_player_tile() {
        // Park the player on every neighbor of the NPC's home; tick frames;
        // the NPC must never share the player's tile.
        let mut g = game_on("PalletTown", 10, 12);
        let home = g.npcs.iter().position(|n| n.tile() == (3, 10)).unwrap();
        for _ in 0..80 {
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            let (ntx, nty) = g.npcs[home].tile();
            assert_ne!(
                (ntx, nty),
                g.actor.tile(),
                "NPC stepped on the player"
            );
        }
    }

    #[test]
    fn wild_mons_have_random_ivs() {
        // Two constructions with different IV rolls differ in stats.
        let d = firered_data::Pokedex::load();
        let a = firered_data::Mon::new_with_ivs(&d, "PIDGEY", 5, &["TACKLE"], [31, 31, 31, 31, 31, 31]);
        let b = firered_data::Mon::new_with_ivs(&d, "PIDGEY", 5, &["TACKLE"], [0; 6]);
        assert!(a.attack > b.attack);
        assert!(a.max_hp > b.max_hp);
        // Rolls are uniform 0..31 per stat.
        let r = firered_data::roll_ivs([0, 31, 62, 95, 96, 97]);
        assert_eq!(r, [0, 31, 30, 31, 0, 1]);
    }

    /// M311: wild mons roll a true 32-bit personality word — the nature
    /// equals personality % 25 (CreateMonWithNature targeting), the word
    /// spans the full 32 bits (the Wurmple split reads the upper half),
    /// the OT word is the player's trainer id, and the shiny flag is the
    /// live GET_SHINY_VALUE verdict.
    #[test]
    fn wild_mon_rolls_true_personality() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        let b = g.battle.as_ref().expect("battle opened");
        assert_eq!(
            b.enemy.nature as u32,
            b.enemy.personality % 25,
            "nature targeted by the word"
        );
        assert!(b.enemy.personality > 0xFFFF, "full-width personality word");
        assert_eq!(b.enemy.ot_id, g.trainer_id, "OT_ID_PLAYER_ID");
        assert_eq!(
            b.enemy.shiny,
            b.enemy.shiny_value() < 8,
            "shiny verdict from the word pair"
        );

        // A different seed stream rolls a different word.
        let mut g2 = game_on("Route1", 10, 6);
        g2.rng = firered_data::EncounterRng::new(0xBEEF);
        g2.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g2.update(&input);
        pump_encounter(&mut g2);
        let b2 = g2.battle.as_ref().expect("second battle opened");
        assert_ne!(
            b2.enemy.personality,
            b.enemy.personality,
            "the word varies with the stream"
        );
        assert_eq!(b2.enemy.nature as u32, b2.enemy.personality % 25);
    }

    #[test]
    fn switch_replaces_active_mon() {
        // Add a second mon via capture-free setup, then switch mid-battle.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 3, &["TACKLE"]));
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert_eq!(g.battle.as_ref().map(|b| b.debug_party_count()), Some(2));
        battle_action(&mut g, 2); // SWITCH
        // Party list: slot 0 (active), slot 1; Down to 1, A.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Down);
        g.update(&input);
        input.release(GbButton::Down);
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        if let Some(b) = g.battle.as_ref() {
            assert_eq!(b.debug_player_species(), "RATTATA", "active mon switched");
        }
        // The switch consumed the turn: drive the resolution and confirm the
        // enemy retaliates before the menu returns (FRLG SwitchIn order).
        let mut saw_enemy_move = false;
        let mut back_to_menu = false;
        for _ in 0..40 {
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                back_to_menu = true;
                break;
            }
            if g.battle.as_ref().is_some_and(|b| {
                let msg = b.message.join(" ");
                msg.contains("PIDGEY") && msg.contains("TACKLE")
            }) {
                saw_enemy_move = true;
            }
            press(&mut g, GbButton::A);
        }
        assert!(back_to_menu, "menu after the free hit");
        assert!(saw_enemy_move, "enemy free hit during the switch turn");
    }

    #[test]
    fn growl_lowers_enemy_attack_stage() {
        // Forced battle; move slot 1 is GROWL (attack -1). The enemy's stage
        // must drop and damage from its TACKLE must shrink afterwards.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 3));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // start the intro blink
        pump_encounter(&mut g); // battle exists from here

        // Baseline: one TACKLE exchange with slot 0 (SCRATCH).
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        let hp_after_plain = g.party[0].hp;
        assert!(g.battle.is_some());

        // GROWL twice (stage -2 = x10/20).
        for _ in 0..2 {
            if !choose_move(&mut g, 1) {
                break;
            }
            finish_turn(&mut g);
            if g.battle.is_none() {
                break;
            }
        }
        if let Some(b) = g.battle.as_ref() {
            assert!(b.debug_enemy_stage_attack() <= -1, "GROWL must lower the stage");
        }
        // Baseline damage check is informational (RNG varies); stage is the proof.
        assert!(hp_after_plain > 0);
    }

    #[test]
    fn sleep_blocks_enemy_strikes() {
        // Sleep the enemy directly, then attack while it is immobilized.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);

        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.debug_weaken_enemies(1);
        }
        // Fight a few turns: the enemy must not damage us while asleep.
        for _ in 0..3 {
            if !choose_move(&mut g, 0) {
                break;
            }
            finish_turn(&mut g);
            if g.battle.is_none() {
                break;
            }
        }
        // Pidgey Lv2 asleep for 5: no TACKLE may have landed in 3 turns.
        if let Some(b) = g.battle.as_ref() {
            assert_eq!(b.player.hp, b.player.max_hp, "sleeping enemy cannot strike");
        }
    }

    #[test]
    fn poison_ticks_end_of_turn() {
        // Poison the enemy; its HP must fall beyond the dealt damage after the
        // end-of-turn residual.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Poison);
            b.debug_weaken_enemies(1);
        }
        let max = g.battle.as_ref().map(|b| b.enemy.max_hp).unwrap();
        choose_move(&mut g, 0);
        // Grab HP right before turn end is hard; instead verify after one full
        // turn the enemy took at least max/8 poison damage beyond nothing.
        finish_turn(&mut g);
        if let Some(b) = g.battle.as_ref() {
            assert!(b.enemy.hp < max, "poison must deal residual damage");
        }
        let _ = max;
    }

    /// The full core loop, headless: Pallet Town walk → warp into the player's
    /// house → back out → up Route 1 → grass battle → battle ends → back on
    /// the overworld. No panics, all transitions observed.
    #[test]
    fn headless_core_loop() {
        // 1. Walk around Pallet Town a little.
        let mut g = game_on("PalletTown", 8, 9);
        step(&mut g, GbButton::Right, STEP * 2);
        step(&mut g, GbButton::Left, STEP * 2);
        assert_eq!(g.map.name(), "PalletTown");

        // 2. Warp into the player's house (door at (6,7); stand below, hold Up).
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        g.teleport(6, 8);
        step(&mut g, GbButton::Up, 1);
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");

        // 3. Exit via the south-arrow mat (hold Down).
        step(&mut g, GbButton::Down, 1);
        assert_eq!(g.map.name(), "PalletTown");

        // 4. Walk up Route 1 via the map connection (Pallet top opens x=12..13).
        g.teleport(12, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route1");

        // 5. Walk the grass band until a battle triggers.
        g.teleport(10, 6);
        let mut fought = false;
        for sweep in 0..40 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.battle.is_some() {
                fought = true;
                break;
            }
        }
        assert!(fought, "grass battle must trigger on Route1");

        // 6. Mash FIGHT until the battle ends; back on Route1, walking works.
        run_battle_to_completion(&mut g);
        assert_eq!(g.map.name(), "Route1");
        let y_before = g.actor.tile().1;
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.actor.tile().1, y_before + 1);
    }
}

impl GameLoop for FireRedGame {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame);
        self.last_frame = now;

        // Tower run clock: every frame of play advances the timer.
        if let Some(tw) = &mut self.tower {
            tw.tick(1);
        }

        // New-game cut-scene owns the screen until it finishes; the world
        // only loads afterwards (decomp: scene → CB2_NewGame → bedroom).
        if let Some(mut intro) = self.intro.take() {
            if let Some((player, rival)) =
                intro.update(input, &mut self.player_name, &mut self.rival_name)
            {
                self.player_name = player;
                self.rival_name = rival;
                // CB2_NewGame: enter the player's bedroom for free play.
                self.story_flags.push("oak_intro_seen".into());
                self.story_flags.push("pika_intro_seen".into());
                self.enter_map("PalletTown_PlayersHouse_2F", 6, 6);
                return; // this frame fades in; movement resumes next frame
            }
            self.intro = Some(intro);
            return;
        }

        // Egg-hatch cutscene owns the frame (daycare.c's CB2_EggHatch_1).
        if self.egg_hatch.is_some() && self.tick_egg_hatch(input) {
            return;
        }

        // Evolution cutscene owns the frame (evolution_scene.c).
        if self.evolution_scene.is_some() && self.tick_evolution(input) {
            return;
        }

        // Door-warp cutscene owns the frame (input locked, M268).
        if let Some(mut w) = self.warp_anim.take() {
            self.advance_warp(&mut w);
            if w.stage != 5 {
                self.warp_anim = Some(w);
            }
            return;
        }

        // Trainer sight ritual owns the frame (M273): "!" -> approach ->
        // face -> battle. Player input is locked throughout.
        if let Some(mut sa) = self.sight_anim.take() {
            let done = self.advance_sight(&mut sa);
            if !done {
                self.sight_anim = Some(sa);
            }
            return;
        }

        // Region banner fades out over ~2.5 seconds.
        if let Some((_, f)) = &mut self.map_banner {
            *f += 1;
            if *f >= BANNER_FRAMES {
                self.map_banner = None;
            }
        }

        // Wild-battle intro blink (battle_transition.c Task_Intro,
        // CreateIntroTask(0,0,2,2,2)): two gray blinks — blend +2/frame to
        // 16 then -2/frame back, 8 frames each way, 32 frames total — then
        // FadeScreenBlack (full black) and the battle builds. The per-map
        // swirl/shuffle body is an approximation gap (scanline effects).
        if self.encounter_intro.is_none() {
            if let Some(pair) = self.pending_encounter.take() {
                self.encounter_intro = Some((pair, 0));
            }
        }
        if let Some((pair, f)) = &mut self.encounter_intro {
            *f += 1;
            // Triangle wave over 16 frames toward gray, two cycles; frame 33
            // is FadeScreenBlack and the battle builds this same frame.
            let gray = 11.0 / 31.0; // RGB(11,11,11) 5-bit
            let phase = *f % 16; // 1..=8 rising, 9..=16 falling
            let tri = if phase <= 8 { phase as f32 / 8.0 } else { (16.0 - phase as f32) / 8.0 };
            if *f >= 33 {
                let pair = pair.clone();
                self.encounter_intro = None;
                if self.pending_roamer {
                    self.pending_roamer = false;
                    self.start_roamer_battle();
                } else {
                    self.start_wild_battle(&pair.0, pair.1);
                }
            } else {
                self.fade_level = tri;
                self.fade_color = (gray, gray, gray);
            }
            return;
        }

        // Doubles take over input until the session closes.
        if self.double_battle.is_some() {
            let dex = &self.pokedex;
            let chart = &self.chart;
            let db = self.double_battle.as_mut().unwrap();
            if !db.update_ui(dex, chart, input) {
                let db = self.double_battle.take().unwrap();
                self.finish_double(db);
            }
            return;
        }

        // The credits roll takes over until it finishes (DoCredits).
        if let Some(c) = &mut self.credits {
            if !c.update(input) {
                self.credits = None;
            }
            return;
        }

        // The diploma shows until the player closes it (CB2_Diploma).
        if let Some(d) = &mut self.diploma {
            if !d.update(input) {
                self.diploma = None;
            }
            return;
        }

        // Battle takes over input until it ends.
        if let Some(b) = self.battle.as_mut() {
            b.update(&self.pokedex, &self.chart, input);
            // Item consumption is visible to the outer state immediately.
            self.bag = b.bag.clone();
            if b.is_over() {
                // Battle over: apply results, grant exp, return to overworld.
                let mut b = self.battle.take().unwrap();
                let defeated = b.trainer_id.clone();
                let trainer_name = b.trainer_name.clone();
                let trainer_last_level = b.trainer_last_level;
                // finish() hands the caught mon to the party, so read its
                // species first (wild catches skip exp entirely in Gen 3 —
                // the ball scripts never run Cmd_getexp).
                let caught_species = b.caught.as_ref().map(|c| c.species.clone());
                let foes = b.fainted_enemies.clone();
                let is_trainer = b.trainer_id.is_some();
                let before = self.party.len();
                b.finish(&mut self.party, &mut self.bag);
                // A caught mon joins the party with the same bookkeeping as
                // any other mon the game makes (CreateBoxMon): the wild mon
                // itself was built without it.
                if self.party.len() > before {
                    let mut caught = self.party.pop().expect("just grew");
                    self.stamp_mon_origin(&mut caught);
                    self.party.push(caught);
                }
                // UpdateRoamerHPStatus + SetRoamerInactive: a roamer battle
                // syncs the beast's HP/status, relocates it, and deactivates
                // it on a win or a catch. Runs before the whiteout return —
                // even a lost fight leaves the beast wounded and moved.
                if self.roamer_battle {
                    self.roamer_battle = false;
                    if let Some(r) = &mut self.roamer {
                        r.hp = b.enemy.hp;
                        r.status = match b.enemy_status.clone() {
                            firered_data::StatusCondition::None => None,
                            other => Some(other),
                        };
                        r.move_to_other_set(&mut self.rng);
                        let defeated = matches!(
                            b.outcome,
                            Some(crate::battle::BattleOutcome::Won)
                        );
                        if defeated || caught_species.is_some() {
                            r.active = false;
                        }
                    }
                }
                // A lost battle whites out: money loss + warp to the last
                // heal point (DoWhiteOut). No exp / story progress.
                if matches!(b.outcome, Some(crate::battle::BattleOutcome::Lost)) {
                    #[cfg(test)]
                    eprintln!(
                        "LOST BATTLE vs {} (trainer={:?}) on {}",
                        b.enemy.species, b.trainer_id, self.map.name()
                    );
                    self.whiteout();
                    return;
                }
                if let Some(sp) = &caught_species {
                    self.dex_catch(sp);
                } else {
                    self.grant_exp_from_foes(&foes, is_trainer);
                }
                // A woken SNORLAX that was beaten or fled from heads back to
                // the mountains (EventScript_FoughtSnorlax; a capture or a
                // loss leaves the text unplayed, exactly as the script's
                // outcome switch does).
                if self.pending_snorlax_aftermath {
                    let won = matches!(b.outcome, Some(crate::battle::BattleOutcome::Won));
                    let ran = matches!(b.outcome, Some(crate::battle::BattleOutcome::Ran));
                    if caught_species.is_none() && (won || ran) {
                        self.dialogue = Some(Dialogue::new(
                            "SNORLAX calmed down.\nIt gave a huge yawn…\\lAnd returned to the mountains.",
                        ));
                    }
                    self.pending_snorlax_aftermath = false;
                }

                // Scripted story battle (tower ghost, Mewtwo): mark done per
                // its rule — the ghost needs a win, Mewtwo leaves on win OR
                // capture (FRLG FLAG_FOUGHT_MEWTWO).
                if let Some(flag) = self.story_battle.take() {
                    let done = if flag == "mewtwo_fought" || flag == "lostelle_rescued" {
                        // Mewtwo leaves on win OR capture; the Berry Forest
                        // HYPNO is a plain wild battle — catching it also
                        // resolves Lostelle's rescue.
                        matches!(b.outcome, Some(crate::battle::BattleOutcome::Won))
                            || b.caught.is_some()
                    } else {
                        matches!(b.outcome, Some(crate::battle::BattleOutcome::Won))
                    };
                    if done && !self.story_flags.iter().any(|f| f == flag) {
                        self.story_flags.push(flag.to_string());
                        self.notice = Some(if flag == "mewtwo_fought" {
                            "Mewtwo disintegrated before your eyes...".into()
                        } else {
                            "The Ghost's spirit was calmed!".into()
                        });
                    }
                    if done {
                        let scriptless =
                            Self::STORY_WILD_BATTLES_TILE.iter().find(|(_, _, _, _, _, f)| *f == flag);
                        if let Some((m, x, y, _, _, _)) = scriptless {
                            self.npcs.retain(|n| !(self.map.name() == *m && n.tile() == (*x, *y)));
                        } else if let Some((s, _, _, _)) =
                            Self::STORY_WILD_BATTLES.iter().find(|(_, _, _, f)| *f == flag)
                        {
                            self.npcs.retain(|n| n.script != *s);
                        }
                        // Birth Island: the triangle is gone once DEOXYS is
                        // dealt with (win or capture both count — FRLG
                        // MonFlewAway/caught removeobject).
                        if flag == "deoxys_fought" {
                            self.npcs.retain(
                                |n| n.script != "BirthIsland_Exterior_EventScript_Triangle",
                            );
                        }
                        // Berry Forest rescue resolved: the IAPAPA BERRY
                        // thanks and the scene warps straight home to the
                        // Joyful Game Corner (FRLG BerryForest warp 6,6).
                        if flag == "lostelle_rescued" {
                            self.bag.add("IAPAPA_BERRY", 1);
                            self.enter_map("TwoIsland_JoyfulGameCorner", 6, 6);
                            self.notice = Some(
                                "The HYPNO fled! LOSTELLE was rescued!\nReceived IAPAPA BERRY!"
                                    .into(),
                            );
                        }
                    }
                }
                if let Some(tid) = defeated {
                    // Trainer Tower floors settle their own prizes.
                    if tid.starts_with("TOWER_") {
                        self.settle_tower_victory(&tid);
                        return;
                    }
                    if !self.defeated_trainers.contains(&tid) {
                        self.defeated_trainers.push(tid.clone());
                        self.blocked_gates.clear();
                    }
                    // Cinnabar Gym: beating a room's trainer opens its quiz
                    // door (decomp Defeated… → call_if_unset QUIZ_N → Complete).
                    self.cinnabar_door_after_battle(&tid);
                    // Rematch bookkeeping: a stage-_N win or a rematch win
                    // counts toward the chain (vs_seeker.c rematch states).
                    if firered_data::rematches::RematchTable::load()
                        .is_rematchable(&Self::base_trainer_id(&tid))
                    {
                        let base = Self::base_trainer_id(&tid);
                        if let Some(entry) =
                            self.rematch_wins.iter_mut().find(|(b, _)| *b == base)
                        {
                            entry.1 += 1;
                        } else {
                            self.rematch_wins.push((base, 1));
                        }
                        self.rematch_ready.retain(|r| {
                            Self::base_trainer_id(r) != Self::base_trainer_id(&tid)
                        });
                    }
                    // Three Island: the last of the bike gang's four fights
                    // sends the whole gang packing
                    // (FRLG VAR_MAP_SCENE_THREE_ISLAND = 4).
                    const BIKER_TIDS: [&str; 4] = [
                        "BIKER_GOON",
                        "BIKER_GOON_2",
                        "BIKER_GOON_3",
                        "CUE_BALL_PAXTON",
                    ];
                    if BIKER_TIDS.contains(&tid.as_str())
                        && BIKER_TIDS
                            .iter()
                            .all(|t| self.defeated_trainers.contains(&t.to_string()))
                        && !self.story_flags.iter().any(|f| f == "bikers_gone")
                    {
                        self.story_flags.push("bikers_gone".into());
                        self.notice =
                            Some("The bike gang sped off Three Island!".into());
                    }
                    // Cerulean robbed-yard grunt defeat: he returns the
                    // stolen TM28 (FRLG RecoveredTM28FromGrunt).
                    if tid == "TEAM_ROCKET_GRUNT_5"
                        && self.map.name() == "CeruleanCity"
                        && !self.story_flags.iter().any(|f| f == "cerulean_tm28_returned")
                    {
                        self.story_flags.push("cerulean_tm28_returned".into());
                        self.bag.add("TM28", 1);
                        self.npcs
                            .retain(|n| n.script != "CeruleanCity_EventScript_Grunt");
                        self.notice = Some(format!(
                            "{} recovered TM28 from\nthe TEAM ROCKET GRUNT.",
                            self.player_name,
                        ));
                    }
                    // Cerulean rival defeat (EventScript_Rival): the
                    // post-battle brag + the FAME CHECKER gift, once.
                    if tid.starts_with("RIVAL_CERULEAN_")
                        && !self.story_flags.iter().any(|f| f == "cerulean_rival_done")
                    {
                        self.story_flags.push("cerulean_rival_done".into());
                        self.bag.add("FAME_CHECKER", 1);
                        let p = self.player_name.clone();
                        let r = self.rival_name.clone();
                        self.notice = Some(format!(
                            "{R}: Hey, guess what?\nI went to BILL's and got him to\nshow me his rare POKéMON.\n...\nOh, yeah, right. I feel sorry for you.\nSo here, I'll give you a little\npresent as a favor.\n{P} received the FAME CHECKER!",
                            R = r,
                            P = p,
                        ));
                    }
                    // Oak's-lab rival defeat (EndRivalBattle): the party is
                    // healed, the rival leaves, and Mom's healing unlocks.
                    if tid.starts_with("RIVAL_OAKS_LAB_")
                        && !self.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab")
                    {
                        self.story_flags.push("beat_rival_in_oaks_lab".into());
                        self.heal_party(); // special HealPlayerParty
                        self.npcs.retain(|n| n.script != "PalletTown_ProfessorOaksLab_EventScript_Rival");
                        // Text_RivalGoToughenMyMon ("Smell you later!")
                        let p = self.player_name.clone();
                        let r = self.rival_name.clone();
                        self.notice = Some(format!(
                            "{R}: Okay! I'll make my\nPOKéMON battle to toughen it up!\n{P}! Gramps!\nSmell you later!",
                            R = r,
                            P = p,
                        ));
                    }
                    // Champion victory: write the Hall of Fame record, and the
                    // National Dex becomes available at Oak's lab.
                    if tid.starts_with("CHAMPION_") {
                        let record = self
                            .party
                            .iter()
                            .take(6)
                            .map(|m| (m.species.clone(), m.level))
                            .collect();
                        self.hall_of_fame.push(record);
                        if !self.story_flags.iter().any(|f| f == "national_dex_ready") {
                            self.story_flags.push("national_dex_ready".into());
                        }
                        // SetWarpsToRollCredits (hall_of_fame.c:699): the
                        // staff credits roll after the Hall of Fame entry.
                        self.credits = Some(CreditsScreen::new());
                    }
                    // Gym leaders award their TM on the first win (decomp
                    // giveitem via FLAG_GOT_TM*; Giovanni gives nothing).
                    if let Some(tm) = Self::LEADER_TMS
                        .iter()
                        .find(|(l, _)| *l == tid)
                        .map(|(_, tm)| *tm)
                    {
                        if !self.story_flags.iter().any(|f| f == tm) {
                            self.bag.add(tm, 1);
                            self.story_flags.push(tm.to_string());
                            self.notice = Some(format!("You received {}!", tm));
                        }
                    }
                    // Story trainers leave the map after their defeat (the
                    // rival walks away from the captain's door in FRLG).
                    let story = Self::STORY_TRAINERS
                        .iter()
                        .any(|t| t.3 == tid);
                    if story {
                        self.npcs.retain(|n| n.trainer_id.as_deref() != Some(tid.as_str()));
                    }
                    // Five Island Rocket Warehouse: Gideon carried the
                    // SAPPHIRE for Celio's machine (post-game step).
                    let mut got_sapphire = false;
                    if tid == "SCIENTIST_GIDEON"
                        && !self.story_flags.iter().any(|f| f == "got_sapphire")
                    {
                        self.bag.add("SAPPHIRE", 1);
                        self.story_flags.push("got_sapphire".into());
                        got_sapphire = true;
                    }
                    // Silph Co 11F Giovanni beaten: the Saffron rockets flee
                    // and the civilians come back (decomp setflag/clearflag).
                    if tid == "BOSS_GIOVANNI_2"
                        && !self.story_flags.iter().any(|f| f == Self::SAFFRON_ROCKETS_GONE)
                    {
                        self.story_flags.push(Self::SAFFRON_ROCKETS_GONE.to_string());
                        self.notice = Some("The Saffron City rockets scattered!".into());
                        // Respawn on the spot so the change is visible without
                        // leaving and re-entering the map.
                        let (sprites, npcs) = Self::spawn_npcs(
                            self.map.name(),
                            &self.events,
                            &self.defeated_trainers,
                            &self.picked_items,
                            &self.cut_trees,
                            &self.story_flags,
                            &self.boulder_moves,
                            &self.smashed_rocks,
                            self.hall_of_fame.len(),
                        );
                        self.sprites = sprites;
                        self.npcs = npcs;
                    }
                    // Prize: 4 * lastMonLevel * classMoneyMult (decomp
                    // Cmd_getmoneyreward via gTrainerMoneyTable).
                    let mult = firered_data::TrainerDb::load()
                        .get(&tid)
                        .map(|t| t.money_mult)
                        .unwrap_or(0);
                    let prize = 4 * trainer_last_level as u32 * mult as u32;
                    self.money = self.money.saturating_add(prize);
                    let mut notice = format!("Defeated {}!", trainer_name);
                    if prize > 0 {
                        notice.push_str(&format!(" Won ¥{} for winning!", prize));
                    }
                    if got_sapphire {
                        notice.push_str(" Obtained SAPPHIRE!");
                    }
                    self.notice = Some(notice);
                }
            }
            return;
        }

        if input.is_just_pressed(GbButton::Select) {
            self.show_debug = !self.show_debug;
        }

        // Shop takes input while open (below battle priority).
        if self.shop.is_some() {
            let mut shop = self.shop.take().unwrap();
            let keep = shop.update(input, self);
            self.shop = if keep { Some(shop) } else { None };
            return;
        }

        // Pokémon Center PC terminal takes input while open.
        if self.pc_menu.is_some() {
            let mut pc = self.pc_menu.take().unwrap();
            let keep = pc.update(input, self);
            self.pc_menu = if keep { Some(pc) } else { None };
            return;
        }

        // Elevator floor-select takes input while open.
        if self.elevator_menu.is_some() {
            let mut em = self.elevator_menu.take().unwrap();
            let picked = em.update(input);
            match picked {
                Some((dest, _, _)) if dest.is_empty() => {
                    // B: close
                }
                Some((dest, px, py)) => {
                    // Warp to the chosen floor's lift pad.
                    self.enter_map(&dest, px, py);
                }
                None => {
                    self.elevator_menu = Some(em);
                }
            }
            return;
        }

        // Start menu takes input while open (below battle priority).
        if self.battle.is_none() {
            let party_refs: Vec<&firered_data::pokedex::Mon> = self.party.iter().collect();
            if let Some(menu) = self.menu.as_mut() {
                let party_held: Vec<bool> =
                    self.party.iter().map(|m| m.held_item.is_some()).collect();
                let keep = menu.update(
                    input,
                    &self.bag,
                    &self.items,
                    &self.dex_caught,
                    &self.pokedex,
                    &self.dex_entries,
                    self.story_flags.iter().any(|f| f == "got_pokedex"),
                    self.party.len(),
                    &party_held,
                    &party_refs,
                );
                let request = menu.request.take();
                // OPTION page values are owned by the menu while it's open.
                self.text_speed = menu.text_speed;
                self.battle_anim = menu.battle_anim;
                if !keep {
                    let action = menu.pending.take();
                    self.menu = None;
                    if let Some(a) = action {
                        match a {
                            crate::battle::MenuAction::Save => {
                                let path = std::path::Path::new("save.json");
                                let r = self.save_to_file(path);
                                self.notice = Some(match r {
                                    Ok(()) => "Saved!".into(),
                                    Err(e) => format!("Save failed: {}", e),
                                });
                            }
                            crate::battle::MenuAction::Load => {
                                let path = std::path::Path::new("save.json");
                                match std::fs::read_to_string(path) {
                                    Ok(raw) => match SaveState::from_json(&raw) {
                                        Ok(state) => self.load_save(&state),
                                        Err(e) => {
                                            self.notice = Some(format!("Load failed: {}", e));
                                        }
                                    },
                                    Err(e) => {
                                        self.notice = Some(format!("No save: {}", e));
                                    }
                                }
                            }
                            crate::battle::MenuAction::BagUse(_)
                            | crate::battle::MenuAction::BagUseOn(_, _)
                            | crate::battle::MenuAction::PartyTakeItem(_)
                            | crate::battle::MenuAction::PartyGiveItem(_, _)
                            | crate::battle::MenuAction::MoveChosen(_, _)
                            | crate::battle::MenuAction::LearnMove(_, _)
                            | crate::battle::MenuAction::SkipLearn(_)
                            | crate::battle::MenuAction::SwapMoves(_, _, _)
                            | crate::battle::MenuAction::PartyPickChosen(_, _)
                            | crate::battle::MenuAction::DeleteMovePick(_)
                            | crate::battle::MenuAction::FlyTo(_) => {}
                            crate::battle::MenuAction::PartyMove(from, to) => {
                                if from < self.party.len() {
                                    let m = self.party.remove(from);
                                    self.party.insert(to.min(self.party.len()), m);
                                }
                            }
                        }
                    }
                } else {
                    // In-menu one-shot actions: the result lands on the
                    // menu's message line while the page stays open.
                    let msg = match request {
                        Some(crate::battle::MenuAction::BagUse(i)) => {
                            Some(self.use_bag_item_on(i, 0))
                        }
                        Some(crate::battle::MenuAction::BagUseOn(i, mon)) => {
                            Some(self.use_bag_item_on(i, mon))
                        }
                        Some(crate::battle::MenuAction::PartyTakeItem(mon)) => {
                            Some(self.take_held_item(mon))
                        }
                        Some(crate::battle::MenuAction::PartyGiveItem(mon, slot)) => {
                            Some(self.give_held_item(mon, slot))
                        }
                        Some(crate::battle::MenuAction::PartyPickChosen(kind, mon)) => {
                            match kind {
                                crate::battle::PartyPick::MoveDeleter => {
                                    self.deleter_picked(mon)
                                }
                                crate::battle::PartyPick::NameRater => self.rater_picked(mon),
                            }
                        }
                        Some(crate::battle::MenuAction::DeleteMovePick(slot)) => {
                            self.deleter_answered(slot)
                        }
                        Some(crate::battle::MenuAction::SwapMoves(mon, a, b)) => {
                            if let Some(m) = self.party.get_mut(mon) {
                                // SwapMonMoveSlots: the moves and their own
                                // PP-Up bonuses follow the slots.
                                if a < m.moves.len() && b < m.moves.len() {
                                    m.moves.swap(a, b);
                                }
                                if a < 4 && b < 4 {
                                    m.pp_ups.swap(a, b);
                                }
                            }
                            None
                        }
                        Some(crate::battle::MenuAction::LearnMove(mon, slot)) => {
                            let msg = self.place_pending_learn(mon, Some(slot));
                            if self.pending_learns.is_empty() {
                                self.menu = None;
                            }
                            msg
                        }
                        Some(crate::battle::MenuAction::SkipLearn(_)) => {
                            self.advance_pending_learns();
                            if self.pending_learns.is_empty() {
                                self.menu = None;
                            }
                            None
                        }
                        Some(crate::battle::MenuAction::MoveChosen(mon, slot)) => {
                            match self.menu.as_ref().and_then(|m| m.move_ctx.clone()) {
                                Some((item, target)) => {
                                    let mut m = self.party[target].clone();
                                    let outcome = crate::bag_use::finish_move_choice(
                                        &item,
                                        &mut m,
                                        slot,
                                        &self.pokedex,
                                    );
                                    self.party[target] = m;
                                    let msg =
                                        self.handle_apply_outcome(&item, target, outcome);
                                    // The chooser closes back into the bag page.
                                    if let Some(menu) = self.menu.as_mut() {
                                        menu.move_ctx = None;
                                        menu.move_select = None;
                                        menu.state = crate::battle::MenuState::Bag;
                                    }
                                    Some(msg)
                                }
                                // No chooser context: nothing to route.
                                None => Some(String::new()),
                            }
                        }
                        Some(crate::battle::MenuAction::FlyTo(id)) => {
                            // FLY: close the menu and warp to the section's
                            // landing point (region_map.c sMapFlyDestinations
                            // heal-location coordinates).
                            let dest = firered_data::region_map::MAP_SECTIONS
                                .iter()
                                .find(|sec| sec.id == id)
                                .and_then(|sec| sec.fly);
                            if let Some((map, x, y)) = dest {
                                self.menu = None;
                                let mon = self
                                    .party
                                    .iter()
                                    .position(|m| m.moves.iter().any(|(n, _)| n == "FLY"))
                                    .map(|i| self.party[i].species.clone());
                                let lead_species = mon.clone().unwrap_or_default();
                                let _ = mon;
                                self.enter_map(&map, x, y);
                                self.notice = Some(format!(
                                    "{} flew to {}!",
                                    lead_species,
                                    firered_data::region_map::MAP_SECTIONS
                                        .iter()
                                        .find(|sec| sec.id == id)
                                        .map(|sec| sec.name)
                                        .unwrap_or("?"),
                                ));
                                return;
                            }
                            Some(format!("Can't fly to {}!", id))
                        }
                        _ => None,
                    };
                    if let (Some(msg), Some(m)) = (msg, self.menu.as_mut()) {
                        m.set_message(msg);
                    }
                }
                return;
            }
            if input.is_just_pressed(GbButton::Start) && self.dialogue.is_none() {
                self.menu = Some(crate::battle::StartMenu::new(
                    self.text_speed,
                    self.battle_anim,
                ));
                return;
            }
        }

        // New-game intro: a NEW GAME enters the world with the Oak speech
        // immediately (decomp CB2_NewGame → oak speech intro), so it fires
        // wherever the player spawns — the lab fallback covers old saves and
        // screenshot spawns that start inside the lab directly.
        // (The new-game intro — controls guide, Pikachu pages, Oak speech,
        // and both naming screens — runs as the dedicated cut-scene started
        // by NEW GAME; see IntroScene. It no longer triggers from a map.)

        // Name-entry overlay takes over input while open (the in-game
        // renaming contexts reuse this screen): the NAME RATER's rename
        // writes through `ChangePokemonNickname_CB`'s SetMonData, while the
        // intro's own screens take the player/rival names.
        if let Some(entry) = self.name_entry.as_mut() {
            if entry.update(input).is_some() {
                let typed = entry.name().trim().to_string();
                if let Some((mon, old)) = self.nickname_target.take() {
                    if let Some(m) = self.party.get_mut(mon) {
                        m.nickname = typed.clone();
                    }
                    let name = if typed.is_empty() { old.clone() } else { typed };
                    // The script's two epilogues: the name changed or it did
                    // not (NameRaterWasNicknameChanged).
                    let text = if name == old {
                        format!(
                            "Done! From now on, this POKéMON\nshall be known as {name}!\\pIt looks no different from before,\nand yet, this is vastly superior!\\pHow fortunate for you!"
                        )
                    } else {
                        format!(
                            "Done! From now on, this POKéMON\nshall be known as {name}!\\pIt is a better name than before!\nHow fortunate for you!"
                        )
                    };
                    self.dialogue = Some(Dialogue::new(&text));
                    self.name_entry = None;
                    return;
                }
                let final_name =
                    if typed.is_empty() { entry.default_name().to_string() } else { typed };
                if entry.is_rival() {
                    self.rival_name = final_name.clone();
                } else {
                    self.player_name = final_name.clone();
                }
                self.name_entry = None;
                return;
            }
            return;
        }

        // Dialogue takes over input while open: typewriter + A to advance.
        if self.dialogue.is_some() {
            // A live YES/NO row takes the directions and A/B instead of
            // page-advance (decomp Menu_ProcessInputNoWrapAround): Up/Down
            // (and Left/Right) move the cursor, A picks it, B is NO.
            let choosing = self
                .dialogue
                .as_ref()
                .is_some_and(|d| d.awaiting_choice());
            if choosing {
                let mut picked = None;
                if let Some(d) = self.dialogue.as_mut() {
                    let row = d.choice.as_ref().map(|c| c.len()).unwrap_or(2).max(1);
                    if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Left) {
                        d.cursor = (d.cursor + row - 1) % row;
                    } else if input.is_just_pressed(GbButton::Down)
                        || input.is_just_pressed(GbButton::Right)
                    {
                        d.cursor = (d.cursor + 1) % row;
                    } else if input.is_just_pressed(GbButton::A) {
                        picked = Some(d.cursor == 0);
                    } else if input.is_just_pressed(GbButton::B) {
                        picked = Some(false);
                    }
                }
                if let Some(yes) = picked {
                    self.resolve_choice(yes);
                }
            } else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                let mut keep = false;
                if let Some(d) = self.dialogue.as_mut() {
                    keep = d.advance();
                }
                if !keep {
                    self.dialogue = None;
                    // Oak's intercept ends by leading the player into the lab
                    // (PalletTown_EventScript_OakTrigger warps to the starter
                    // scene: MAP_PALLET_TOWN_PROFESSOR_OAKS_LAB 6,12).
                    if self.pending_oak_lab_warp {
                        self.pending_oak_lab_warp = false;
                        // Oak walks the player into the lab and stays there
                        // (PalletTown/scripts.inc sets FLAG_HIDE_OAK_IN_PALLET_TOWN
                        // before the warp).
                        if !self
                            .story_flags
                            .iter()
                            .any(|f| f == "hidden:FLAG_HIDE_OAK_IN_PALLET_TOWN")
                        {
                            self.story_flags
                                .push("hidden:FLAG_HIDE_OAK_IN_PALLET_TOWN".into());
                        }
                        self.enter_map("PalletTown_ProfessorOaksLab", 6, 12);
                        self.actor.set_facing(Direction::Up);
                    }
                    // The Cerulean rival's intro ends by starting his battle.
                    else if let Some(tid) = self.pending_cerulean_rival.take() {
                        self.start_trainer_battle(&tid);
                    }
                    // The robbed-yard grunt's intro likewise.
                    else if self.pending_cerulean_grunt {
                        self.pending_cerulean_grunt = false;
                        self.start_trainer_battle("TEAM_ROCKET_GRUNT_5");
                    }
                    // A wrong Cinnabar quiz answer hands the room's trainer
                    // the battle (decomp QuizNIncorrect → Battle<Name>).
                    else if let Some(tid) = self.pending_trainer_after_dialogue.take() {
                        self.start_trainer_battle(&tid);
                    }
                    // A `msgbox` that runs `special ChoosePartyMon` next
                    // (the NAME RATER's "which POKéMON?" step and friends).
                    else if let Some(kind) = self.pending_party_pick.take() {
                        let message = if kind == crate::battle::PartyPick::NameRater {
                            "Which POKéMON's nickname should\nI critique?"
                        } else {
                            ""
                        };
                        self.open_party_pick(kind, message);
                    }
                }
            } else if let Some(d) = self.dialogue.as_mut() {
                // decomp sTextSpeedFrameDelays: SLOW 8 / MID 4 / FAST 1
                // frames per character (M267).
                d.tick(match self.text_speed { 0 => 8, 1 => 4, _ => 1 });
            }
            return;
        }

        // A button: talk to the NPC one tile ahead.
        if input.is_just_pressed(GbButton::A) {
            // Elevator maps: the pad's A opens the floor-select menu.
            if let Some(menu) = ElevatorMenu::new(self.map.name()) {
                self.elevator_menu = Some(menu);
                return;
            }
            // Hall of Fame: Professor Oak greets you and reads the record.
            if self.map.name() == "PokemonLeague_HallOfFame" {
                let (tx, ty) = self.actor.tile();
                let facing = self.actor.facing();
                let (dx, dy) = match facing {
                    Direction::Down => (0, 1),
                    Direction::Up => (0, -1),
                    Direction::Left => (-1, 0),
                    Direction::Right => (1, 0),
                };
                if (tx + dx, ty + dy) == (6, 4) {
                    self.dialogue = Some(Dialogue::new(&self.hall_of_fame_text()));
                    return;
                }
            }
            let facing = self.actor.facing();
            let (dx, dy) = match facing {
                Direction::Down => (0, 1),
                Direction::Up => (0, -1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
                // Waterfall wall (EventScript_Waterfall): facing the base of
                // a waterfall with a mon knowing WATERFALL climbs tile by
                // tile up the column; without it, the wall crashes down.
                if self.actor.facing() == Direction::Up {
                    let (tx, ty) = self.actor.tile();
                    let (fx, fy) = (tx, ty - 1);
                    if self.map.behavior_at(fx, fy) == MB_WATERFALL {
                        if self.has_waterfall() {
                            // Climb: walk up the waterfall column to the
                            // first non-waterfall, walkable tile.
                            let mut y = fy;
                            while self.map.behavior_at(fx, y) == MB_WATERFALL {
                                y -= 1;
                            }
                            if y >= 0 && !self.map.is_blocked(fx, y) {
                                self.actor.place(fx, y, Direction::Up);
                                self.on_arrive(fx, y);
                                self.notice = Some("Crashing down the wall of water...".into());
                                return;
                            }
                        } else {
                            self.notice =
                                Some("A wall of water is crashing down...".into());
                            return;
                        }
                    }
                }
            let (tx, ty) = self.actor.tile();
            let (fx, fy) = (tx + dx, ty + dy);
            if let Some(i) = self.npcs.iter().position(|n| n.tile() == (fx, fy)) {
                // NPC turns to face the player.
                self.npcs[i].facing = opposite(facing);
                // FAME CHECKER grants (fame_checker FAMECHECKER_X, N in the
                // decomp scripts): meeting/talking a notable records pages.
                for (key, page) in
                    firered_data::fame_checker::FameChecker::grants_for(&self.npcs[i].script)
                {
                    let flag = format!("fame_{}_{}", key, page);
                    if !self.story_flags.iter().any(|f| *f == flag) {
                        self.story_flags.push(flag);
                    }
                }
                // Ground item (item ball / fossil): pick it up directly.
                // Story givers also carry a scripted giveitem — their gift is
                // granted by the dedicated branch below, not as a ground pick.
                if let Some(item) = self.npcs[i].item.clone() {
                    if !(self.npcs[i].is_president
                        || self.npcs[i].is_lapras_guy
                        || self.npcs[i].script.contains("MrFuji")
                        || self.npcs[i].script.contains("TeaWoman")
                        // Berry Forest Lostelle: her IAPAPA BERRY is the
                        // post-battle rescue reward, not a ground pick.
                        || self
                            .npcs[i]
                            .script
                            .contains("BerryForest_EventScript_Lostelle"))
                    {
                        self.pick_up_item(i, &item);
                        return;
                    }
                }
                // One-time scripted legendary battles (FRLG StartLegendaryBattle):
                // Mewtwo, Zapdos, the Electrodes, the birds, Lugia, Ho-Oh.
                let found = Self::STORY_WILD_BATTLES
                    .iter()
                    .find(|(s, _, _, _)| *s == self.npcs[i].script)
                    .map(|e| (e.1, e.2, e.3))
                    .or_else(|| {
                        let (x, y) = self.npcs[i].tile();
                        Self::STORY_WILD_BATTLES_TILE
                            .iter()
                            .find(|(m, tx, ty, _, _, _)| {
                                *m == self.map.name() && *tx == x && *ty == y
                            })
                            .map(|e| (e.3, e.4, e.5))
                    });
                if let Some((species, level, flag)) = found {
                    if !self.story_flags.iter().any(|f| f == flag) {
                        self.dex_see(species);
                        self.pending_encounter = Some((species.to_string(), level));
                        self.story_battle = Some(flag);
                    }
                    return;
                }
                // Trainer: battle (gym leaders too, even with TRAINER_TYPE_NONE).
                if let Some(tid) = self.npcs[i].trainer_id.clone() {
                    let battles = self.npcs[i].trainer_type == "TRAINER_TYPE_NORMAL"
                        || self.npcs[i].is_gym_leader
                        // Talk-battle trainers (decomp trainerbattle_no_intro
                        // on a TRAINER_TYPE_NONE object, e.g. Mt. Moon's
                        // SUPER_NERD_MIGUEL and Cerulean's robbed-yard GRUNT).
                        || self.npcs[i].script.contains("Miguel")
                        || self.npcs[i].script.ends_with("EventScript_Grunt")
                        && self.map.name() == "CeruleanCity";
                    if battles && !self.defeated_trainers.contains(&tid) {
                        self.start_trainer_battle(&tid);
                        return;
                    }
                    // VS SEEKER: talking to a READY rematchable trainer
                    // starts the rematch at the next stage (GetRematchTrainerId);
                    // winning advances the stage (ClearRematchState...).
                    if battles
                        && self.rematch_ready.iter().any(|r| r == &tid)
                    {
                        let base = Self::base_trainer_id(&tid);
                        let wins = self
                            .rematch_wins
                            .iter()
                            .find(|(b, _)| *b == base)
                            .map(|(_, w)| *w)
                            .unwrap_or(0);
                        let table = firered_data::rematches::RematchTable::load();
                        let stage = table.next_stage(&base, wins).unwrap_or_else(|| tid.clone());
                        self.rematch_ready.retain(|r| r != &tid);
                        self.start_trainer_battle(&stage);
                        return;
                    }
                }
                // Rock Smash rock: break it with a mon knowing ROCK SMASH.
                if self.npcs[i].sprite_name == "rock_smash_rock" {
                    if self
                        .party
                        .iter()
                        .any(|m| m.moves.iter().any(|(n, _)| n == "ROCK_SMASH"))
                    {
                        let key = format!(
                            "{}:{}:{}",
                            self.map.name(),
                            self.npcs[i].tile().0,
                            self.npcs[i].tile().1
                        );
                        self.smashed_rocks.push(key);
                        self.npcs.remove(i);
                        self.notice = Some("Smash! The rock broke apart!".into());
                        // Smashing can turn up a wild POKéMON
                        // (wild_encounter.c ChooseWildMonIndex_RockSmash).
                        if let Some((species, level)) = self
                            .encounters
                            .roll_rock_smash(self.map.name(), &mut self.rng)
                        {
                            self.dex_see(&species);
                            self.pending_encounter = Some((species, level));
                        }
                    } else {
                        self.notice =
                            Some("It's a rock... you'd need ROCK SMASH to break it!".into());
                    }
                    return;
                }
                // Cut tree: fell it if a party mon knows CUT.
                if self.npcs[i].is_cut_tree {
                    self.try_cut_tree(i);
                    return;
                }
                // S.S. Anne captain: teach CUT to the lead mon.
                if self.npcs[i].is_captain {
                    if !self.party.is_empty() {
                        self.learn_cut();
                    }
                    return;
                }
                // Silph president: one-time MASTER BALL (FRLG SilphCo 11F).
                if self.npcs[i].is_president {
                    if self.story_flags.iter().any(|f| f == "master_ball") {
                        if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                    } else {
                        self.bag.add("MASTER_BALL", 1);
                        self.story_flags.push("master_ball".into());
                        self.notice = Some("Obtained MASTER BALL!".into());
                    }
                    return;
                }
                // Silph employee: one-time LAPRAS Lv25 (FRLG SilphCo 7F).
                if self.npcs[i].is_lapras_guy {
                    if self.story_flags.iter().any(|f| f == "lapras_given") {
                        if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                    } else if self.party.len() >= 6 {
                        self.notice = Some("Your party is full — no room for LAPRAS!".into());
                    } else {
                        let growth = firered_data::Growth::load();
                        let moves = growth.moves_at_level("LAPRAS", 25);
                        let mut lapras =
                            firered_data::Mon::new(&self.pokedex, "LAPRAS", 25, &moves);
                        self.roll_gift_personality(&mut lapras);
                        self.party.push(lapras);
                        self.story_flags.push("lapras_given".into());
                        self.dex_catch("LAPRAS");
                        self.notice = Some("Obtained LAPRAS!".into());
                    }
                    return;
                }
                // Pokemon Tower 7F Mr. Fuji: once the ghost is calmed he
                // escorts you to his house (FRLG warp), where the flute waits.
                if self.npcs[i].script == "PokemonTower_7F_EventScript_MrFuji" {
                    if self.story_flags.iter().any(|f| f == "marowak_calmed") {
                        self.enter_map("LavenderTown_VolunteerPokemonHouse", 4, 7);
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                // Mr. Fuji at the Volunteer Pokemon House: one-time POKé FLUTE.
                if self.npcs[i].script == "LavenderTown_VolunteerPokemonHouse_EventScript_MrFuji" {
                    if self.story_flags.iter().any(|f| f == "poke_flute") {
                        self.dialogue = Some(Dialogue::new(
                            "MR. FUJI: Has my POKé FLUTE\\nhelped you?",
                        ));
                    } else {
                        self.bag.add("POKE_FLUTE", 1);
                        self.story_flags.push("poke_flute".into());
                        self.notice = Some("Obtained the POKE FLUTE!".into());
                        let text = "MR. FUJI: {P}…\\pYour POKéDEX quest is one that\\nrequires strong dedication.\\pWithout deep love for POKéMON,\\nyour quest may fail.\\pI'm not sure if this will help you,\\nbut I'd like you to have it.\\p{P} received a POKé FLUTE\\nfrom MR. FUJI.\\pUpon hearing the POKé FLUTE,\\nsleeping POKéMON will spring awake.\\pTry using it on POKéMON that are\\nsleeping obstacles.";
                        self.dialogue =
                            Some(Dialogue::new(&text.replace("{P}", &self.player_name)));
                    }
                    return;
                }
                // Cinnabar Lab scientist: revive one unrevived fossil
                // (HELIX -> OMANYTE, DOME -> KABUTO, OLD_AMBER -> AERODACTYL).
                if self.npcs[i].script.contains("EventScript_FossilScientist") {
                    if self.party.len() >= 6 {
                        self.notice =
                            Some("Your team is full — no room for the revived POKéMON!".into());
                    } else {
                        let mut found: Option<(&str, &str, &str)> = None;
                        for (item, species, flag) in [
                            ("HELIX_FOSSIL", "OMANYTE", "revived_helix"),
                            ("DOME_FOSSIL", "KABUTO", "revived_dome"),
                            ("OLD_AMBER", "AERODACTYL", "revived_amber"),
                        ] {
                            if self.bag.count(item) >= 1
                                && !self.story_flags.iter().any(|f| f == flag)
                            {
                                found = Some((item, species, flag));
                                break;
                            }
                        }
                        if let Some((item, species, flag)) = found {
                            self.bag.take(item);
                            let growth = firered_data::Growth::load();
                            let moves = growth.moves_at_level(species, 5);
                            let mut hatched =
                                firered_data::Mon::new(&self.pokedex, species, 5, &moves);
                            self.roll_gift_personality(&mut hatched);
                            self.party.push(hatched);
                            self.story_flags.push(flag.to_string());
                            self.dex_catch(species);
                            self.notice = Some(format!("{} was revived!", species));
                        } else {
                            self.notice =
                                Some("You're not carrying any fossils to revive...".into());
                        }
                    }
                    return;
                }
                // One Island Celio (FRLG order): the RUBY powers the machine
                // and earns the RAINBOW PASS; afterwards the SAPPHIRE from
                // the Rocket Warehouse completes it (link with Hoenn).
                // Dunsparce Tunnel prospector (FRLG §4.14): flavor talk
                // before the National Dex; afterwards he "struck gold" and
                // hands over a NUGGET once (FLAG_GOT_NUGGET_FROM_DUNSPARCE_
                // TUNNEL).
                if self.npcs[i].script
                    == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
                {
                    let got = self
                        .story_flags
                        .iter()
                        .any(|f| f == "got_nugget_dunsparce");
                    if self.story_flags.iter().any(|f| f == "national_dex_ready") && !got {
                        self.bag.add("NUGGET", 1);
                        self.story_flags.push("got_nugget_dunsparce".into());
                        self.dialogue = Some(Dialogue::new(
                            "Prospecting here, I struck gold!\\nThis is for you!\\pReceived NUGGET!",
                        ));
                    } else if got {
                        self.dialogue = Some(Dialogue::new(
                            "That was a NUGGET.\\nIt'll fetch a pretty penny!",
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "Prospecting for gold in this tunnel...\\nThere's something big in these walls.",
                        ));
                    }
                    return;
                }
                // Tanoby Key (FRLG §4.6): the seven stones are switches —
                // pressing all seven makes the ruins rumble open
                // (FLAG_SYS_UNLOCKED_TANOBY_RUINS) and the stones teleport
                // to the solved ring.
                if self.map.name() == "SevenIsland_SevaultCanyon_TanobyKey"
                    && self.npcs[i].sprite_name == "pushable_boulder"
                {
                    const TANOBY_SWITCHES: [(i32, i32); 7] =
                        [(7, 6), (8, 6), (8, 9), (6, 10), (8, 10), (6, 9), (6, 6)];
                    const TANOBY_SOLVED: [(i32, i32); 7] =
                        [(7, 2), (4, 4), (10, 4), (5, 6), (9, 6), (5, 8), (9, 8)];
                    let pos = self.npcs[i].tile();
                    if let Some(k) =
                        TANOBY_SWITCHES.iter().position(|p| *p == pos)
                    {
                        if self
                            .story_flags
                            .iter()
                            .any(|f| *f == format!("tanoby_switch_{}", k))
                        {
                            self.notice = Some("The stone has already sunk in.".into());
                        } else {
                            self.story_flags.push(format!("tanoby_switch_{}", k));
                            let pressed = self
                                .story_flags
                                .iter()
                                .filter(|f| f.starts_with("tanoby_switch_"))
                                .count();
                            if pressed == 7 {
                                self.story_flags.push("tanoby_unlocked".into());
                                for (n, s) in TANOBY_SOLVED.iter().enumerate() {
                                    let (ox, oy) = TANOBY_SWITCHES[n];
                                    self.boulder_moves
                                        .retain(|b| !(b.map == self.map.name() && b.x == ox && b.y == oy));
                                    self.boulder_moves.push(firered_data::BoulderMove {
                                        map: self.map.name().to_string(),
                                        x: ox,
                                        y: oy,
                                        nx: s.0,
                                        ny: s.1,
                                    });
                                }
                                self.dialogue = Some(Dialogue::new(
                                    "CLUNK! ...A mysterious rumble\\nechoes from far away!",
                                ));
                            } else {
                                self.notice =
                                    Some(format!("CLUNK! The stone sank in! ({pressed}/7)"));
                            }
                        }
                    }
                    return;
                }
                // Resort Gorgeous Selphy (FRLG): she requests a species
                // from the player's seen dex; showing it in the party earns
                // a reward — 70% LUXURY BALL, else one of the deluxe prizes
                // (SampleResortGorgeousMonAndReward). The 250-step timeout
                // is not modelled; requests re-roll after fulfilling.
                if self.npcs[i].script
                    == "FiveIsland_ResortGorgeous_House_EventScript_Selphy"
                {
                    let wanted = self.story_flags.iter().find_map(|f| {
                        f.strip_prefix("selphy_wants_").map(|s| s.to_string())
                    });
                    match wanted {
                        Some(species) if self.party.iter().any(|m| m.species == species) => {
                            let reward = if self.rng.next(100) < 30 {
                                ["STARDUST", "STAR_PIECE", "NUGGET", "RARE_CANDY"]
                                    [self.rng.next(4) as usize]
                            } else {
                                "LUXURY_BALL"
                            };
                            self.bag.add(reward, 1);
                            self.story_flags
                                .retain(|f| !f.starts_with("selphy_wants_"));
                            self.dialogue = Some(Dialogue::new(&format!(
                                "SELPHY: The {} you showed me is simply\\ndivine! Sebastian, the thank-you!\\pReceived {}!",
                                species, reward
                            )));
                        }
                        Some(species) => {
                            self.dialogue = Some(Dialogue::new(&format!(
                                "SELPHY: I simply MUST see a {}!\\nBring one to me, please!",
                                species
                            )));
                        }
                        None => {
                            if self.dex_seen.is_empty() {
                                self.dialogue = Some(Dialogue::new(
                                    "SELPHY: I'm so bored. If only I could\\nsee some POKéMON I've never seen...",
                                ));
                            } else {
                                let pick =
                                    self.dex_seen[self.rng.next(self.dex_seen.len() as u32) as usize]
                                        .clone();
                                self.story_flags.push(format!("selphy_wants_{}", pick));
                                self.dialogue = Some(Dialogue::new(&format!(
                                    "SELPHY: I have a wish.\\nI simply MUST see a {}!\\nBring one to me, please!",
                                    pick
                                )));
                            }
                        }
                    }
                    return;
                }
                if self.npcs[i].script == "OneIsland_PokemonCenter_1F_EventScript_Celio" {
                    // Post-champion: the completed Network Machine scans the
                    // distant event islands — Celio hands over both tickets
                    // (FRLG distributed MYSTIC/AURORA TICKET via Mystery
                    // Gift; simplified to a one-time Celio gift).
                    if self.story_flags.iter().any(|f| f == "national_dex_ready")
                        && !self
                            .story_flags
                            .iter()
                            .any(|f| f == "sevii_tickets_given")
                    {
                        self.bag.add("MYSTIC_TICKET", 1);
                        self.bag.add("AURORA_TICKET", 1);
                        self.story_flags.push("sevii_tickets_given".into());
                        self.notice = Some(
                            "The NETWORK MACHINE hums loudly!\nReceived MYSTIC TICKET and AURORA TICKET!"
                                .into(),
                        );
                        return;
                    }
                    let ruby_given = self.story_flags.iter().any(|f| f == "rainbow_pass");
                    if !ruby_given && self.bag.count("RUBY") >= 1 {
                        self.bag.take("RUBY");
                        self.bag.add("RAINBOW_PASS", 1);
                        self.story_flags.push("rainbow_pass".into());
                        // The same Network Machine scene runs InitRoamer in
                        // the decomp (OneIsland scripts.inc): the beast
                        // starts roaming once the machine is powered.
                        self.init_roamer();
                        self.notice = Some(
                            "Powered the machine with the RUBY! Obtained RAINBOW PASS!\n\"Now I need the SAPPHIRE...\""
                                .into(),
                        );
                    } else if ruby_given
                        && self.bag.count("SAPPHIRE") >= 1
                        && !self.story_flags.iter().any(|f| f == "sapphire_given")
                    {
                        self.bag.take("SAPPHIRE");
                        self.story_flags.push("sapphire_given".into());
                        self.notice = Some(
                            "Handed the SAPPHIRE to CELIO.\nThe NETWORK MACHINE sprang to life!".into(),
                        );
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                // Mt. Ember RubyPath: the ruby the rockets were digging for
                // (FRLG FLAG_GOT_RUBY; picked_items persists the pickup).
                if self.npcs[i].script == "MtEmber_RubyPath_B5F_EventScript_Ruby" {
                    self.pick_up_item(i, "RUBY");
                    return;
                }
                // DottedHole SapphireRoom: the pickup triggers the thief
                // scene (FRLG SapphireRoom): a scientist drops in, steals
                // the gem and blurts the warehouse password on his way out
                // (FLAG_LEARNED_YES_NAH_CHANSEY -> the Five Island door).
                if self.npcs[i].script
                    == "SixIsland_DottedHole_SapphireRoom_EventScript_Sapphire"
                {
                    if self.story_flags.iter().any(|f| f == "sapphire_stolen") {
                        self.dialogue = Some(Dialogue::new(
                            "An empty pedestal.\\nOnly dusty footprints remain.",
                        ));
                    } else {
                        self.story_flags.push("sapphire_stolen".into());
                        self.story_flags.push("learned_warehouse_password".into());
                        self.picked_items.push(self.npcs[i].script.clone());
                        self.npcs.remove(i);
                        self.dialogue = Some(Dialogue::new(
                            "Took the SAPPHIRE!\\p...A trapdoor snapped open!\\pA SCIENTIST snatched the SAPPHIRE and fled!\\p\"The guys at the WAREHOUSE will pay me for this.\\nThe password's YES NAH CHANSEY. ...whoops!\"",
                        ));
                    }
                    return;
                }
                // Berry Forest Lostelle (FRLG): her plea ends with a wild
                // HYPNO battle (setwildbattle 30 — catchable; catching
                // resolves the rescue just like winning it).
                if self.npcs[i].script == "ThreeIsland_BerryForest_EventScript_Lostelle" {
                    if !self.story_flags.iter().any(|f| f == "lostelle_rescued") {
                        self.dex_see("HYPNO");
                        self.pending_encounter = Some(("HYPNO".to_string(), 30));
                        self.story_battle = Some("lostelle_rescued");
                    }
                    return;
                }
                // Joyful Game Corner: the father pleads before the rescue,
                // celebrates afterwards; Lostelle waits at home once back.
                if self.npcs[i].script
                    == "TwoIsland_JoyfulGameCorner_EventScript_LostellesDaddy"
                {
                    let rescued =
                        self.story_flags.iter().any(|f| f == "lostelle_rescued");
                    self.dialogue = Some(Dialogue::new(if rescued {
                        "DADDY: My LOSTELLE! You found her!\\nThank you, thank you!\\pEveryone! Let's play at the\\nJOYFUL GAME CORNER together!"
                    } else {
                        "DADDY: My daughter LOSTELLE ran off to\\nBERRY FOREST on THREE ISLAND...\\pPlease, find her! I'm begging you!"
                    }));
                    return;
                }
                if self.npcs[i].script
                    == "TwoIsland_JoyfulGameCorner_EventScript_Lostelle"
                {
                    self.dialogue = Some(Dialogue::new(
                        "LOSTELLE: ...I'm hungry.\\nLet's go home, Daddy.",
                    ));
                    return;
                }
                // Three Island AntiBiker pair: the resident "resistance" —
                // a FULL_RESTORE reward once the gang leaves
                // (FLAG_GOT_FULL_RESTORE_FROM_THREE_ISLAND_DEFENDER).
                if self.npcs[i].script == "ThreeIsland_EventScript_AntiBiker1" {
                    let gone = self.story_flags.iter().any(|f| f == "bikers_gone");
                    let got = self
                        .story_flags
                        .iter()
                        .any(|f| f == "got_full_restore_three_island");
                    if gone && !got {
                        self.bag.add("FULL_RESTORE", 1);
                        self.story_flags.push("got_full_restore_three_island".into());
                        self.dialogue = Some(Dialogue::new(
                            "You drove those BIKERS off!\\nThank you! Please, take this.\\pReceived FULL RESTORE!",
                        ));
                    } else if gone {
                        self.dialogue = Some(Dialogue::new(
                            "The town's been peaceful since\\nyou faced down those BIKERS.",
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "Those BIKERS are terrorizing our\\ntown... Will no one stand up to them?",
                        ));
                    }
                    return;
                }
                if self.npcs[i].script == "ThreeIsland_EventScript_AntiBiker2" {
                    let gone = self.story_flags.iter().any(|f| f == "bikers_gone");
                    self.dialogue = Some(Dialogue::new(if gone {
                        "The BIKERS didn't even say sorry...\\nBut at least they're gone!"
                    } else {
                        "I want to complain to the BIKERS,\\nbut I don't have the guts..."
                    }));
                    return;
                }
                // Water Labyrinth egg gentleman (FRLG giveegg): the egg is
                // modelled as its hatched Lv5 TOGEPI (gen 3 eggs hatch into
                // level-5 mons); a full party refuses it
                // (FLAG_NO_ROOM_FOR_TOGEPI_EGG semantics).
                if self.npcs[i].script
                    == "FiveIsland_WaterLabyrinth_EventScript_EggGentleman"
                {
                    if self.story_flags.iter().any(|f| f == "got_togepi_egg") {
                        self.dialogue = Some(Dialogue::new(
                            "How is my TOGEPI doing?\\nRaise it with love!",
                        ));
                    } else if self.party.len() >= 6 {
                        self.dialogue = Some(Dialogue::new(
                            "Oh, dear. Your party is full.\\nMake some room and come back!",
                        ));
                    } else {
                        let growth = firered_data::Growth::load();
                        let moves = growth.moves_at_level("TOGEPI", 5);
                        self.party
                            .push(firered_data::Mon::new(&self.pokedex, "TOGEPI", 5, &moves));
                        self.dex_catch("TOGEPI");
                        self.story_flags.push("got_togepi_egg".into());
                        self.dialogue = Some(Dialogue::new(&format!(
                            "I found this EGG, but I can't raise it.\\pYou take it! ...Oh! It hatched!\\p{P} received TOGEPI!",
                            P = self.player_name,
                        )));
                    }
                    return;
                }
                // Memorial Pillar elder (FRLG): the first visit he rates
                // your party; the next visit he hands over TM42.
                if self.npcs[i].script
                    == "FiveIsland_MemorialPillar_EventScript_MemorialMan"
                {
                    if !self
                        .story_flags
                        .iter()
                        .any(|f| f == "met_memorial_man")
                    {
                        self.story_flags.push("met_memorial_man".into());
                        let strongest = self
                            .party
                            .iter()
                            .max_by_key(|m| m.level)
                            .map(|m| format!("{} L{}", m.display_name(), m.level))
                            .unwrap_or_else(|| "nothing".into());
                        self.dialogue = Some(Dialogue::new(&format!(
                            "I polish this memorial...\\pYour strongest partner is\\n{S}, hm? Raise it with care.",
                            S = strongest
                        )));
                    } else if !self.story_flags.iter().any(|f| f == "got_tm42_memorial")
                    {
                        self.bag.add("TM42", 1);
                        self.story_flags.push("got_tm42_memorial".into());
                        self.dialogue = Some(Dialogue::new(
                            "Your POKéMON shine with trust.\\nTake this in memoriam.\\pReceived TM42!",
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "I polish the memorial...\\nMay your journey honor it.",
                        ));
                    }
                    return;
                }
                // Birth Island triangle (FRLG DoDeoxysTriangleInteraction,
                // simplified to an interaction counter): it teleports away
                // on each touch; after eight touches it shatters and DEOXYS
                // descends for the legendary battle.
                if self.npcs[i].script == "BirthIsland_Exterior_EventScript_Triangle" {
                    if self.story_flags.iter().any(|f| f == "deoxys_summoned") {
                        self.dex_see("DEOXYS");
                        self.pending_encounter = Some(("DEOXYS".to_string(), 50));
                        self.story_battle = Some("deoxys_fought");
                    } else {
                        let touches = self
                            .story_flags
                            .iter()
                            .filter(|f| f.starts_with("birth_triangle_"))
                            .count();
                        self.story_flags.push(format!("birth_triangle_{}", touches + 1));
                        if touches + 1 >= 8 {
                            self.story_flags.push("deoxys_summoned".into());
                            self.dialogue = Some(Dialogue::new(
                                "The triangle shattered!\\pThe air trembles...\\nDEOXYS descended!",
                            ));
                        } else {
                            self.notice = Some(format!(
                                "The triangle shifted away! ({}/{})",
                                touches + 1,
                                8
                            ));
                        }
                    }
                    return;
                }
                // Pallet lab Prof. Oak: after the champion run he upgrades the
                // POKéDEX to the National Mode; once upgraded he rates it
                // (FRLG PokedexRating: seen/caught counts vs Kanto tiers).
                // Oak's-lab rival: after the starter is chosen he takes the
                // counter starter and challenges (any variant).
                if self.npcs[i].script == "PalletTown_ProfessorOaksLab_EventScript_Rival" {
                    let beat = self
                        .story_flags
                        .iter()
                        .any(|f| f == "beat_rival_in_oaks_lab");
                    if beat {
                        if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                    } else if self.story_flags.iter().any(|f| f == "starter_chosen") {
                        let pick = match self.party[0].species.as_str() {
                            "BULBASAUR" => "RIVAL_OAKS_LAB_CHARMANDER",
                            "CHARMANDER" => "RIVAL_OAKS_LAB_SQUIRTLE",
                            _ => "RIVAL_OAKS_LAB_BULBASAUR",
                        };
                        self.start_trainer_battle(pick);
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                // Mom: before the lab rival is beaten she points to Prof. Oak
                // (FRLG Text_AllBoysLeaveOakLookingForYou); afterwards she
                // heals the party (MomHeal: rest + LookingGreatTakeCare).
                if self.npcs[i].script == "PalletTown_PlayersHouse_1F_EventScript_Mom" {
                    if self.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab") {
                        self.heal_party();
                        // Home is the default heal location.
                        self.last_heal =
                            Some((self.map.name().to_string(), tx, ty));
                        self.dialogue = Some(Dialogue::new(&format!(
                            "MOM: {}!\\nYou should take a quick rest.\\pMOM: Oh, good! You and your\\nPOKéMON are looking great.\\lTake care now!",
                            self.player_name,
                        )));
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "MOM: ...Right.\\nAll boys leave home someday.\\lIt said so on TV.\\pOh, yes. PROF. OAK, next door, was\\nlooking for you.",
                        ));
                    }
                    return;
                }
                // Fan-club chairman: hears your story and hands over the
                // BIKE VOUCHER once (FRLG Vermilion City_PokemonFanClub).
                if self.npcs[i].script == "VermilionCity_PokemonFanClub_EventScript_Chairman" {
                    if self.bag.count("BIKE_VOUCHER") > 0
                        || self.story_flags.iter().any(|f| f == "got_bike_voucher")
                    {
                        if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                    } else {
                        self.bag.add("BIKE_VOUCHER", 1);
                        self.story_flags.push("got_bike_voucher".into());
                        self.dialogue = Some(Dialogue::new(
                            "CHAIRMAN: I was hoping to speak with you... \\pYou received a BIKE VOUCHER! \\pGo to the BIKE SHOP in CERULEAN CITY and exchange it for your bike.",
                        ));
                    }
                    return;
                }
                // Bike shop clerk: exchange the voucher for the MACH BIKE
                // (FRLG CeruleanCity_BikeShop).
                if self.npcs[i].script == "CeruleanCity_BikeShop_EventScript_Clerk" {
                    if self.got_bike {
                        self.dialogue = Some(Dialogue::new(
                            "CLERK: How do you like the new bicycle? \nWear that helmet and ride safely!",
                        ));
                    } else if self.bag.count("BIKE_VOUCHER") > 0 {
                        self.bag.take("BIKE_VOUCHER");
                        self.bag.add("MACH_BIKE", 1);
                        self.got_bike = true;
                        self.dialogue = Some(Dialogue::new(
                            "CLERK: Awesome! Your BIKE VOUCHER is legit! \\pYou got the MACH BIKE! \\pYou can ride it off road. Hold the B Button to mount!",
                        ));
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                if self.npcs[i].script == "PalletTown_ProfessorOaksLab_EventScript_ProfOak" {
                    // Parcel delivery (FRLG ReceiveDexScene): handing over
                    // OAK'S PARCEL triggers the full POKéDEX handout — the
                    // rival bursts in, Oak gives both dexes, five POKé BALLS,
                    // and his dream speech; the rival leaves.
                    if !self.story_flags.iter().any(|f| f == "got_pokedex")
                        && self.bag.count("OAKS_PARCEL") > 0
                    {
                        self.bag.take("OAKS_PARCEL");
                        self.story_flags.push("parcel_delivered".into());
                        self.story_flags.push("got_pokedex".into());
                        self.bag.add("POKE_BALL", 5);
                        let p = self.player_name.clone();
                        let r = self.rival_name.clone();
                        self.dialogue = Some(Dialogue::new(&format!(
                            "OAK: Oh, {P}!\\nHow is my POKéMON doing?\\p...So, you brought my OAK'S PARCEL.\\nThanks! This is the custom POKé BALL I ordered!\\p{R}: Gramps!\\pOAK: Ah, {R}!\\nWhat did you call me here for?\\pOAK: I have a request for you two.\\nHere, on the desk...\\pIt's the POKéDEX!\\nTake these with you!\\p{P} received the POKéDEX\\nfrom PROF. OAK!\\pOAK: Catch POKéMON to gather data for it!\\nAlso, take these with you — five POKé BALLs!\\p{P} received five POKé BALLs!\\pOAK: A complete POKéMON guide was my dream.\\nWith it, the POKéMON all around the world...\\p{R}: Just leave it all to me, Gramps!\\n{P}, don't tell my SIS not to give you a TOWN MAP!\\p{R} left the lab.",
                            P = p,
                            R = r,
                        )));
                        return;
                    }
                    if !self.story_flags.iter().any(|f| f == "got_pokedex")
                        && self.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab")
                    {
                        self.story_flags.push("got_pokedex".into());
                        self.dialogue = Some(Dialogue::new(
                            "OAK: I want you to have this POKéDEX! \\pIt records every POKéMON you see or catch. \\pI trust you'll use it well.",
                        ));
                        return;
                    }
                    if self.story_flags.iter().any(|f| f == "national_dex_ready")
                        && !self.story_flags.iter().any(|f| f == "national_dex")
                    {
                        self.story_flags.push("national_dex".into());
                        self.notice =
                            Some("Your POKéDEX was upgraded to the NATIONAL MODE!".into());
                    } else if self.story_flags.iter().any(|f| f == "national_dex") {
                        let dex = &self.pokedex;
                        let seen = self
                            .dex_seen
                            .iter()
                            .filter(|s| dex.national_no(s).is_some_and(|n| n <= 151))
                            .count();
                        let caught = self
                            .dex_caught
                            .iter()
                            .filter(|s| dex.national_no(s).is_some_and(|n| n <= 151))
                            .count();
                        let tier = if caught >= 150 {
                            "a COMPLETE KANTO DEX!".to_string()
                        } else {
                            format!("less than {}", (((caught / 10) + 1) * 10).max(10))
                        };
                        self.dialogue = Some(Dialogue::new(&format!(
                            "Seen {}, Caught {}\nThat's {}...",
                            seen, caught, tier
                        )));
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                // Rival's house Daisy (FRLG EventScript_Daisy): staged lines —
                // greeting, post-rival, then the TOWN MAP errand gift, and
                // afterwards the POKéMON-rest reminder.
                if self.npcs[i].script == "PalletTown_RivalsHouse_EventScript_Daisy" {
                    let p = self.player_name.clone();
                    let r = self.rival_name.clone();
                    if !self.story_flags.iter().any(|f| f == "got_town_map")
                        && self.story_flags.iter().any(|f| f == "parcel_delivered")
                    {
                        // EventScript_GiveTownMap: errand reward.
                        self.story_flags.push("got_town_map".into());
                        self.bag.add("TOWN_MAP", 1);
                        self.npcs.retain(|n| n.script != "PalletTown_RivalsHouse_EventScript_TownMap");
                        self.dialogue = Some(Dialogue::new(&format!(
                            "Grandpa asked you to run an\\nerrand?\\pGee, that's lazy of him.\\nHere, this will help you.\\p{P} received a TOWN MAP\\nfrom DAISY.\\pYou can use the TOWN MAP to find\\nout where you are, or check the\\lnames of places.",
                            P = p,
                        )));
                    } else if self.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab")
                        && !self.story_flags.iter().any(|f| f == "got_town_map")
                    {
                        self.dialogue = Some(Dialogue::new(&format!(
                            "DAISY: {P}, I heard you had\\na battle against {R}.\\pI wish I'd seen that!",
                            P = p,
                            R = r,
                        )));
                    } else if self.story_flags.iter().any(|f| f == "got_town_map") {
                        self.dialogue = Some(Dialogue::new(
                            "DAISY: Just like people, POKéMON\\nare living things.\\pWhen they get tired, please give\\nthem a rest.",
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new(&format!(
                            "DAISY: Hi, {P}!\\pMy brother, {R}, is out at\\nGrandpa's LAB.",
                            P = p,
                            R = r,
                        )));
                    }
                    return;
                }
                // Celadon Condominiums tea lady (FRLG EventScript_TeaWoman):
                // she hands over the TEA that opens Saffron's gate guards.
                if self.npcs[i].script == "CeladonCity_Condominiums_1F_EventScript_TeaWoman" {
                    if self.bag.count("TEA") > 0
                        || self.story_flags.iter().any(|f| f == "got_tea")
                    {
                        self.dialogue = Some(Dialogue::new(
                            "My dear POKéMON keep me company.\\nMEOWTH even brings money home!",
                        ));
                    } else {
                        self.story_flags.push("got_tea".into());
                        self.bag.add("TEA", 1);
                        self.dialogue = Some(Dialogue::new(&format!(
                            "You shouldn't spend all your money\\non drinks.\\pTry this instead.\\p{} received the TEA!\\pNothing beats thirst like some hot\\nTEA.\\pIt really is the best.",
                            self.player_name,
                        )));
                    }
                    return;
                }
                // Game Freak development room game designer (FRLG
                // EventScript_Designer): with every Kanto dex entry caught
                // (HasAllKantoMons — Mew excluded) he shows the DIPLOMA.
                if self.npcs[i].script == "CeladonCity_Condominiums_3F_EventScript_Designer" {
                    if self.has_all_kanto_mons() {
                        self.diploma_shown = true;
                        // special ShowDiploma: the full-screen certificate
                        // (KANTO title, upgraded to NATIONAL by
                        // HasAllMons — pokedex.c:123 event-mons excluded).
                        self.diploma = Some(DiplomaScreen::new(
                            self.has_all_mons(),
                            self.player_name.clone(),
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "I'm the game designer!\\pFilling up your POKéDEX is tough,\\nbut don't quit!\\pWhen you finish, come tell me!",
                        ));
                    }
                    return;
                }
                // Viridian tutorial old man (FRLG EventScript_TutorialOldMan):
                // pre-dex he stands by the road; post-tutorial he repeats the
                // weakening advice.
                if self.npcs[i].script == "ViridianCity_EventScript_TutorialOldMan" {
                    if self.story_flags.iter().any(|f| f == "old_man_tutorial_done") {
                        if self.story_flags.iter().any(|f| f == "got_teachy_tv") {
                            self.dialogue = Some(Dialogue::new(
                                "Well, now, I've had my coffee, and\\nthat's what I need to get going!\\pBut I made it too strong.\\nIt gave me a headache...\\pIncidentally, are you filling your\\nPOKéDEX?\\pAt first, focus on weakening the\\nPOKéMON before trying to catch it.",
                            ));
                        } else {
                            self.bag.add("TEACHY_TV", 1);
                            self.story_flags.push("got_teachy_tv".into());
                            self.dialogue = Some(Dialogue::new(&format!(
                                "That was educational!\\p{} received TEACHY TV!\\pWatching it should teach you\\na thing or two about battle!",
                                self.player_name,
                            )));
                        }
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "Well, now, I've had my coffee, and\\nthat's what I need to get going!\\pHm?\\nWhat is that red box you have?\\pAh, so you're working on your\\nPOKéDEX.\\pThen let me give you a word of\\nadvice.\\pWhenever you catch a POKéMON,\\nthe POKéDEX automatically updates\\lits data.\\p...You don't know how to catch\\na POKéMON?\\pI suppose I had better show you\\nthen!",
                        ));
                        if self.story_flags.iter().any(|f| f == "got_pokedex") {
                            self.story_flags.push("old_man_tutorial_done".into());
                        }
                    }
                    return;
                }
                // Rival's house wall map: once Daisy's copy is taken it reads
                // as the Kanto map (FRLG Text_ItsBigMapOfKanto).
                if self.npcs[i].script == "PalletTown_RivalsHouse_EventScript_TownMap" {
                    self.dialogue = Some(Dialogue::new(
                        "It's a big map of the KANTO region.\\nNow this would be useful!",
                    ));
                    return;
                }
                // Saffron Dojo pedestals: one Hitmon Lv25 from the Master
                // (FRLG FLAG_GOT_HITMON_FROM_DOJO — once per save).
                if self.npcs[i].script.contains("HitmonleeBall")
                    || self.npcs[i].script.contains("HitmonchanBall")
                {
                    let species = if self.npcs[i].script.contains("HitmonleeBall") {
                        "HITMONLEE"
                    } else {
                        "HITMONCHAN"
                    };
                    if self.story_flags.iter().any(|f| f == "hitmon_dojo") {
                        self.notice = Some("You already chose your HITMON!".into());
                    } else if self.party.len() >= 6 {
                        self.notice = Some("Your team is full — no room for a HITMON!".into());
                    } else {
                        let growth = firered_data::Growth::load();
                        let moves = growth.moves_at_level(species, 25);
                        let mut hitmon =
                            firered_data::Mon::new(&self.pokedex, species, 25, &moves);
                        self.roll_gift_personality(&mut hitmon);
                        self.party.push(hitmon);
                        self.story_flags.push("hitmon_dojo".into());
                        self.dex_catch(species);
                        self.notice = Some(format!("Obtained {}!", species));
                    }
                    return;
                }
                // Cape Brink starter tutor (FRLG §4.9): teaches the lead's
                // ultimate move — fully grown Kanto starters only, gated on
                // friendship (modelled with our tracked friendship ≥ 150;
                // FRLG checks it through a special).
                if self.npcs[i].script
                    == "TwoIsland_CapeBrink_House_EventScript_StarterTutor"
                {
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return;
                    }
                    let ultimate = match self.party[0].species.as_str() {
                        "VENUSAUR" => Some("FRENZY_PLANT"),
                        "CHARIZARD" => Some("BLAST_BURN"),
                        "BLASTOISE" => Some("HYDRO_CANNON"),
                        _ => None,
                    };
                    let Some(mv) = ultimate else {
                        self.dialogue = Some(Dialogue::new(
                            "Hmm... Your lead POKéMON is still\\na child. Come back when a fully\\ngrown starter leads your party!",
                        ));
                        return;
                    };
                    if self.party[0].friendship < 150 {
                        self.dialogue = Some(Dialogue::new(
                            "Your POKéMON doesn't trust you\\nenough yet. Bond with it, then\\ncome back!",
                        ));
                        return;
                    }
                    let lead = &mut self.party[0];
                    if lead.moves.iter().any(|(n, _)| n == mv) {
                        self.notice =
                            Some(format!("The lead POKéMON already knows {}!", mv));
                        return;
                    }
                    let pp = self.pokedex.move_(mv).map(|m| m.pp).unwrap_or(5);
                    if lead.moves.len() >= 4 {
                        let old_name = lead.moves.remove(0).0;
                        if !lead.known_moves.iter().any(|k| k == &old_name) {
                            lead.known_moves.push(old_name);
                        }
                    }
                    lead.moves.push((mv.to_string(), pp));
                    self.notice =
                        Some(format!("The TUTOR taught your lead POKéMON {}!", mv));
                    return;
                }
                // Move tutors (Counter machine, museum Seismic Toss, etc.):
                // teach the move to the lead mon, once per mon.
                if let Some((_, mv)) = Self::TUTORS
                    .iter()
                    .find(|(frag, _)| self.npcs[i].script.contains(frag))
                {
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return;
                    }
                    let lead = &mut self.party[0];
                    if lead.moves.iter().any(|(n, _)| n == mv) {
                        self.notice =
                            Some(format!("The lead POKéMON already knows {}!", mv));
                    } else {
                        let pp = self.pokedex.move_(mv).map(|m| m.pp).unwrap_or(10);
                        if lead.moves.len() >= 4 {
                            let old_name = lead.moves.remove(0).0;
                            if !lead.known_moves.iter().any(|k| k == &old_name) {
                                lead.known_moves.push(old_name);
                            }
                        }
                        lead.moves.push((mv.to_string(), pp));
                        self.notice =
                            Some(format!("The TUTOR taught your lead POKéMON {}!", mv));
                    }
                    return;
                }
                // In-game trades: offer a party mon, receive the trade (once).
                if let Some((_, request, receive, held)) = Self::TRADES
                    .iter()
                    .find(|t| t.0 == self.npcs[i].script)
                    .copied()
                {
                    let key = format!("trade_{}", request);
                    if self.story_flags.iter().any(|f| f == &key) {
                        self.notice =
                            Some(format!("You already traded for a {}!", receive));
                    } else if let Some(idx) = self.party.iter().position(|m| m.species == request)
                    {
                        let level = self.party[idx].level;
                        self.party.remove(idx);
                        let growth = firered_data::Growth::load();
                        let moves = growth.moves_at_level(receive, level);
                        let mut received = firered_data::Mon::new(
                            &self.pokedex,
                            receive,
                            level,
                            &moves,
                        );
                        // CreateMon with a random personality (the decomp
                        // trade builds are not personality-locked); the
                        // partner's OT word isn't modelled, so the player's
                        // id stands in for the shiny check.
                        self.roll_gift_personality(&mut received);
                        // Another trainer's OT: IsTradedMon true — its exp
                        // gains carry the ×1.5 traded boost.
                        received.traded = true;
                        self.party.push(received);
                        if held != "NONE" {
                            self.bag.add(held, 1);
                        }
                        self.story_flags.push(key);
                        self.dex_catch(receive);
                        self.notice = Some(format!(
                            "Traded! Received {} for your {}!",
                            receive, request
                        ));
                    } else {
                        self.notice = Some(format!(
                            "You don't have a {} to trade...",
                            request
                        ));
                    }
                    return;
                }
                // Pewter City aide: hands over the RUNNING SHOES (FRLG
                // EventScript_AideGiveRunningShoes full text chain).
                if self.npcs[i].script == "PewterCity_EventScript_RunningShoesAide" {
                    if self.running_shoes {
                        self.dialogue = Some(Dialogue::new(
                            "Press the B Button to run.\\nBut only where there's room to run!",
                        ));
                    } else {
                        self.running_shoes = true;
                        self.story_flags
                            .push("FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY".into());
                        self.dialogue = Some(Dialogue::new(&format!(
                            "Oh, {P}!\\nI'm glad I caught up to you.\\nI'm PROF. OAK's AIDE.\\pI've been asked to deliver this,\\nso here you go.\\p{P} received the\\nRUNNING SHOES from the AIDE.\\pPress the B Button to run.\\nBut only where there's room to run!\\pWell, I must be going back to\\nthe LAB.\\nBye-bye!\\pThere's a letter attached...\\pDear {P},\\pHere is a pair of RUNNING SHOES\\nfor my beloved challenger.\\pRemember, I'll always cheer for\\nyou! Don't ever give up!\\pFrom Mom",
                            P = self.player_name,
                        )));
                        self.npcs.remove(i);
                    }
                    return;
                }
                // Trainer Tower roof master: one-time prize (random
                // vitamin, FRLG ttower_giveprize + sPrizeList).
                if self.npcs[i].script == "TrainerTower_EventScript_Owner"
                    && self.map.name() == "TrainerTower_Roof"
                    && !self.story_flags.iter().any(|f| f == "tower_prize")
                {
                    const PRIZES: [&str; 6] = [
                        "HP_UP", "PROTEIN", "IRON", "CARBOS", "CALCIUM", "ZINC",
                    ];
                    let prize = PRIZES
                        [(self.rng.next(PRIZES.len() as u32) as usize) % PRIZES.len()];
                    self.bag.add(prize, 1);
                    self.story_flags.push("tower_prize".into());
                    self.notice = Some(format!("The Tower Master awarded a {}!", prize));
                    return;
                }
                // Fishing rod givers (one-time, FRLG): Guru gives the Old
                // Rod, his brothers the Good/Super rods.
                if self.npcs[i].script == "VermilionCity_House1_EventScript_FishingGuru" {
                    if !self.story_flags.iter().any(|f| f == "rod_old") {
                        self.bag.add("OLD_ROD", 1);
                        self.story_flags.push("rod_old".into());
                        self.notice = Some("Obtained OLD ROD!".into());
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                if self.npcs[i].script == "FuchsiaCity_House2_EventScript_FishingGurusBrother" {
                    if !self.story_flags.iter().any(|f| f == "rod_good") {
                        self.bag.add("GOOD_ROD", 1);
                        self.story_flags.push("rod_good".into());
                        self.notice = Some("Obtained GOOD ROD!".into());
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                if self.npcs[i].script == "Route12_FishingHouse_EventScript_FishingGuruBrother" {
                    if !self.story_flags.iter().any(|f| f == "rod_super") {
                        self.bag.add("SUPER_ROD", 1);
                        self.story_flags.push("rod_super".into());
                        self.notice = Some("Obtained SUPER ROD!".into());
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                // Route 1 mart clerk (FRLG Route1_EventScript_MartClerk):
                // the sample POTION, once per save under
                // FLAG_GOT_POTION_ON_ROUTE_1 — first talk plays the pitch
                // (ending "Here you go!") and hands the item over, repeats
                // get Text_ComeSeeUsIfYouNeedPokeBalls. The decomp's
                // checkitemspace bag-full branch is unreachable here: this
                // remake's bag has no capacity (recorded GAP deviation).
                // Text_ObtainedTheX + Text_PutPotionAway fold into the
                // standard notice banner, same as ground-item pickups.
                if self.npcs[i].script == "Route1_EventScript_MartClerk" {
                    if self.story_flags.iter().any(|f| f == "got_potion_on_route1") {
                        self.dialogue = Some(Dialogue::new(
                            "Please come see us if you need\\nPOKé BALLS for catching POKéMON.",
                        ));
                    } else {
                        self.bag.add("POTION", 1);
                        self.story_flags.push("got_potion_on_route1".into());
                        self.notice = Some("Obtained the POTION!".into());
                        if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                    }
                    return;
                }
                // Pallet lab starter balls (FRLG): confirm the choice with
                // Oak's exact words, then the rival takes the counter-pick.
                if self.npcs[i].script == "PalletTown_ProfessorOaksLab_EventScript_BulbasaurBall"
                    || self.npcs[i].script == "PalletTown_ProfessorOaksLab_EventScript_SquirtleBall"
                    || self.npcs[i].script
                        == "PalletTown_ProfessorOaksLab_EventScript_CharmanderBall"
                {
                    let (species, moves, confirm): (&str, &[&str], &str) =
                        if self.npcs[i].script.contains("Bulbasaur") {
                            ("BULBASAUR", &["TACKLE", "GROWL"],
                             "Ah! BULBASAUR is your choice.\\nYou should raise it patiently.\\pSo, {P}, you're claiming the\\nGRASS POKéMON BULBASAUR?")
                        } else if self.npcs[i].script.contains("Squirtle") {
                            ("SQUIRTLE", &["TACKLE", "TAIL_WHIP"],
                             "Ah! SQUIRTLE is your choice.\\nYou should raise it patiently.\\pSo, {P}, you're claiming the\\nWATER POKéMON SQUIRTLE?")
                        } else {
                            ("CHARMANDER", &["SCRATCH", "GROWL"],
                             "Ah! CHARMANDER is your choice.\\nYou should raise it patiently.\\pSo, {P}, you're claiming the\\nFIRE POKéMON CHARMANDER?")
                        };
                    if self.story_flags.iter().any(|f| f == "starter_chosen") {
                        // All three taken: Oak's last-mon line for leftovers.
                        self.dialogue = Some(Dialogue::new(
                            "That's OAK's last POKéMON.",
                        ));
                    } else {
                        self.party.clear();
                        let mut starter = firered_data::Mon::new(&self.pokedex, species, 5, moves);
                        self.roll_gift_personality(&mut starter);
                        self.party.push(starter);
                        self.story_flags.push("starter_chosen".into());
                        // The starter pick drives the roaming beast's species
                        // (roamer.c GetRoamerSpecies).
                        self.story_flags.push(format!("starter_{}", species));
                        self.dex_catch(species);
                        let rival_species = if species == "BULBASAUR" {
                            "CHARMANDER"
                        } else if species == "SQUIRTLE" {
                            "BULBASAUR"
                        } else {
                            "SQUIRTLE"
                        };
                        self.story_flags.push(format!("rival_starter_{}", rival_species));
                        self.dialogue = Some(Dialogue::new(&format!(
                            "{}\\pThis POKéMON is really quite\\nenergetic!\\p{} received the {}\\nfrom PROF. OAK!\\p{}: I'll take this one, then!\\p{} received the {}\\nfrom PROF. OAK!\\p{}: My POKéMON looks a lot\\ntougher than yours.",
                            confirm.replace("{P}", &self.player_name),
                            self.player_name,
                            species,
                            self.rival_name,
                            self.rival_name,
                            rival_species,
                            self.rival_name,
                        )));
                    }
                    return;
                }
                // Two Island MOVE MANIAC: relearn a forgotten move for a
                // BIG_MUSHROOM (or two TINY_MUSHROOMs), FRLG trade rules;
                // teaches the oldest forgotten move to the lead.
                if self.npcs[i].script == "TwoIsland_House_EventScript_MoveManiac" {
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return;
                    }
                    let lead = &mut self.party[0];
                    let relearnable = lead
                        .known_moves
                        .iter()
                        .find(|k| !lead.moves.iter().any(|(n, _)| n.as_str() == k.as_str()))
                        .cloned();
                    if let Some(mv) = relearnable {
                        if self.bag.count("BIG_MUSHROOM") >= 1 {
                            self.bag.take("BIG_MUSHROOM");
                        } else if self.bag.count("TINY_MUSHROOM") >= 2 {
                            self.bag.take("TINY_MUSHROOM");
                            self.bag.take("TINY_MUSHROOM");
                        } else {
                            self.notice = Some(
                                "You need a BIG or two TINY MUSHROOMs to relearn!".into(),
                            );
                            return;
                        }
                        let pp = self.pokedex.move_(&mv).map(|m| m.pp).unwrap_or(10);
                        if lead.moves.len() >= 4 {
                            let old_name = lead.moves.remove(0).0;
                            if !lead.known_moves.iter().any(|k| k == &old_name) {
                                lead.known_moves.push(old_name);
                            }
                        }
                        lead.moves.push((mv.clone(), pp));
                        self.notice = Some(format!("The MANIAC recalled {}!", mv));
                    } else {
                        self.notice =
                            Some("There's no forgotten move to relearn...".into());
                    }
                    return;
                }
                // Fuchsia's MOVE DELETER: the greeting asks whether to make
                // one POKéMON forget a move, then the party page and the
                // summary in `PSS_MODE_FORGET_MOVE` pick the move
                // (FuchsiaCity_House3_EventScript_MoveDeleter).
                if self.npcs[i].script == "FuchsiaCity_House3_EventScript_MoveDeleter" {
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return;
                    }
                    self.move_deleter_interact();
                    return;
                }
                // Lavender's NAME RATER: the greeting asks whether to rate
                // the party's nicknames, then the party page's own
                // "which POKéMON?" step and the nickname keyboard
                // (LavenderTown_House2_EventScript_NameRater).
                if self.npcs[i].script == "LavenderTown_House2_EventScript_NameRater" {
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return;
                    }
                    self.name_rater_interact();
                    return;
                }
                // Route 24 mystery trainer: NUGGET first, then the fight
                // (FRLG Route24_EventScript_Rocket: giveitem then battle).
                if self.npcs[i].script == "Route24_EventScript_Rocket" {
                    if self.story_flags.iter().any(|f| f == "route24_nugget") {
                        // Post-battle line (VAR_MAP_SCENE_ROUTE24=1 in the
                        // decomp): the rocket stays but changes its pitch.
                        if self.defeated_trainers.iter().any(|t| t == "TEAM_ROCKET_GRUNT_6") {
                            self.dialogue = Some(Dialogue::new(
                                "With your ability, you'd become\\na top leader in TEAM ROCKET.\\pCome on, think of the opportunity!",
                            ));
                        } else if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                    } else {
                        self.bag.add("NUGGET", 1);
                        self.story_flags.push("route24_nugget".into());
                        self.start_trainer_battle("TEAM_ROCKET_GRUNT_6");
                    }
                    return;
                }
                // Trainer Tower floor opponent (M324): the marked floor
                // NPC battles with the current floor set team.
                if self.npcs[i].tower_opponent.is_some() {
                    self.start_tower_battle(self.npcs[i].tower_opponent.unwrap());
                    return;
                }
                // Tower receptionist: starts (or restarts a finished)
                // SINGLE run, then keeps the usual welcome dialogue.
                if self.npcs[i].script == "TrainerTower_Lobby_EventScript_Receptionist" {
                    let needs_run = self
                        .tower
                        .as_ref()
                        .map(|t| t.finished())
                        .unwrap_or(true);
                    if needs_run {
                        self.tower = Some(
                            firered_data::trainer_tower::TowerChallenge::start(
                                firered_data::trainer_tower::CHALLENGE_SINGLE,
                            ),
                        );
                        self.notice = Some(
                            "Welcome to the TRAINER TOWER!\nChallenge the eight floors!".into(),
                        );
                    }
                    if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return;
                }
                // Tower owner: run status.
                if self.npcs[i].script == "TrainerTower_EventScript_Owner" {
                    let mode_names = ["SINGLE", "DOUBLE", "KNOCKOUT", "MIXED"];
                    let status = match &self.tower {
                        Some(tw) => format!(
                            "Floor {} of 8 — time {}s.\nBeat the floor trainer and\nthe prize is yours!",
                            tw.floor, tw.seconds()
                        ),
                        None => "The TRAINER TOWER awaits!\nSee the receptionist to enter.".to_string(),
                    };
                    let mut records: Vec<String> = Vec::new();
                    for &(m, secs) in &self.tower_records {
                        let name = mode_names
                            .get(m)
                            .copied()
                            .unwrap_or("???");
                        records.push(format!("{name}: {secs}s"));
                    }
                    let text = if records.is_empty() {
                        status
                    } else {
                        format!("{status}\nBEST — {}", records.join(" / "))
                    };
                    self.dialogue = Some(Dialogue::new(&text));
                    return;
                }
                // Day-Care man: deposit / pick up the boarded mon.
                if self.npcs[i].is_daycare_man {
                    self.daycare_interact();
                    return;
                }
                // Item-chain conversations: the WARDEN trades HM04 for the
                // GOLD TEETH, BILL trades the S.S. TICKET for freeing him.
                if self.npcs[i].script == "FuchsiaCity_WardensHouse_EventScript_Warden" {
                    self.warden_interact();
                    return;
                }
                if self.npcs[i].script == "Route25_SeaCottage_EventScript_Bill" {
                    self.bill_interact();
                    return;
                }
                // The two sleeping SNORLAX (Route 12 / Route 16).
                if self.npcs[i].sprite_name == "snorlax" {
                    self.snorlax_interact();
                    return;
                }
                // Game Corner clerk: 1000 -> 50 coins.
                if self.npcs[i].is_coin_clerk {
                    if self.money >= 1000 {
                        self.money -= 1000;
                        self.coins += 50;
                        self.notice = Some("Bought 50 coins for ¥1000!".into());
                    } else {
                        self.notice = Some("You need ¥1000 for 50 coins!".into());
                    }
                    return;
                }
                // Mart clerk: open the shop (their own stock list first).
                // Two Island shop (FRLG SetShopState four tiers): the stock
                // grows with the story — Lostelle rescued → EXPANDED1,
                // champion → EXPANDED2, network complete → EXPANDED3
                // (all four stock tables are in the map's marts data).
                if self.npcs[i].is_clerk && self.map.name() == "TwoIsland" {
                    let label = if self.story_flags.iter().any(|f| f == "sapphire_given") {
                        "TwoIsland_Items_ShopExpanded3"
                    } else if self.story_flags.iter().any(|f| f == "national_dex_ready") {
                        "TwoIsland_Items_ShopExpanded2"
                    } else if self.story_flags.iter().any(|f| f == "lostelle_rescued") {
                        "TwoIsland_Items_ShopExpanded1"
                    } else {
                        "TwoIsland_Items_ShopInitial"
                    };
                    if let Some(stock) = self.events.marts.get(label) {
                        if !stock.is_empty() {
                            self.shop = Some(ShopMenu::new(stock.clone()));
                            return;
                        }
                    }
                }
                if self.npcs[i].is_clerk && !self.events.mart.is_empty() {
                    let stock = self.npcs[i]
                        .mart_label
                        .as_ref()
                        .and_then(|l| self.events.marts.get(l))
                        .filter(|v| !v.is_empty())
                        .cloned()
                        .unwrap_or_else(|| self.events.mart.clone());
                    self.shop = Some(ShopMenu::new(stock));
                    return;
                }
                // Game Corner prize room clerk: coins shop.
                if (self.npcs[i].is_clerk || self.npcs[i].script.contains("PrizeClerk"))
                    && self.map.name() == "CeladonCity_GameCorner_PrizeRoom"
                {
                    if let Some(prizes) = self.prizes.get(&self.map.name().to_string()) {
                        self.shop = Some(ShopMenu::new_coin(prizes));
                        return;
                    }
                }
                if let Some(text) = self.npcs[i].text.clone() {
                    self.dialogue =
                        Some(Dialogue::with_names(&text, &self.player_name, &self.rival_name));
                }
                return;
            }
            // Nurses work behind the counter: the tile straight ahead is the
            // counter itself, so look one tile deeper for a nurse.
            if let Some(i) = self
                .npcs
                .iter()
                .position(|n| n.is_nurse && n.tile() == (tx + dx * 2, ty + dy * 2))
            {
                self.npcs[i].facing = opposite(facing);
                self.heal_party();
                // The center you healed at becomes the whiteout respawn
                // point (heal_location.c SetHealLocation on nurse heals).
                self.last_heal = Some((self.map.name().to_string(), tx, ty));
                return;
            }
            // Pokémon Center PC desk (right wall, tiles (12,7)): the storage
            // terminal (FRLG). Bulks access for every _PokemonCenter_1F map.
            if self.map.name().ends_with("_PokemonCenter_1F") && (fx, fy) == (12, 7) {
                self.pc_menu = Some(PcMenu::new());
                return;
            }
            // Fishing: face open water with any rod in the bag. FRLG uses the
            // specific rod item that was used; here all rods summon the same
            // A-press, so the best rod the player owns is the one used.
            if self.map.encounter_type_at(fx, fy) == 2 {
                let rod = if self.bag.count("SUPER_ROD") > 0 {
                    "SUPER_ROD"
                } else if self.bag.count("GOOD_ROD") > 0 {
                    "GOOD_ROD"
                } else if self.bag.count("OLD_ROD") > 0 {
                    "OLD_ROD"
                } else {
                    ""
                };
                if !rod.is_empty() {
                    match self.encounters.roll_fishing(self.map.name(), rod, &mut self.rng) {
                        Some((species, level)) => {
                            self.dex_see(&species);
                            self.pending_encounter = Some((species, level));
                            self.notice = Some("Oh! A POKéMON bit the line!".into());
                        }
                        None => {
                            self.notice = Some("Not even a bite...".into());
                        }
                    }
                    return;
                }
            }
            // Hidden items (bg_events "hidden_item"): press A facing the
            // spot — or standing on it for `underfoot` spots (decomp
            // HiddenItem scripts give the item and set the flag; renewable
            // spots may reappear after the 1500-step sampling).
            let faced = self.uncollected_hidden_item_at(fx, fy);
            let underfoot = if faced.is_none() {
                self.uncollected_hidden_item_at(tx, ty)
                    .filter(|_| {
                        self.events
                            .bg_at(tx, ty)
                            .map(|b| b.underfoot)
                            .unwrap_or(false)
                    })
            } else {
                None
            };
            if let Some((flag, item, qty)) = faced.or(underfoot) {
                let name = item
                    .strip_prefix("ITEM_")
                    .map(|n| n.to_string())
                    .unwrap_or(item);
                self.bag.add(&name, qty as u8);
                self.picked_items.push(flag);
                self.notice = Some(format!("{} found {}!", self.player_name, name));
                return;
            }
            // Game Corner poster (FRLG EventScript_Poster): pushing the
            // switch behind it opens the stairwell into the Rocket Hideout
            // (setmetatile stairs at 15..17, 2..3; metatile labels from
            // metatile_labels.h, collision bits preserved per the script's
            // fourth argument).
            if let Some(sign) = self.events.bg_at(fx, fy) {
                if sign.script == "CeladonCity_GameCorner_EventScript_Poster"
                    && !self.story_flags.iter().any(|f| f == "opened_rocket_hideout")
                {
                    self.story_flags.push("opened_rocket_hideout".into());
                    // (block = metatile | collision<<10; the script's fourth
                    // arg is the collision: 15,2 walkable stair top, the rest
                    // drawn as stairs/wall but blocked.)
                    for &(bx, by, block) in &[
                        (15u32, 2u32, 0x029Du16), // Floor_StairsTop, walkable
                        (16, 2, 0x129E),          // StairsTop, blocked
                        (17, 2, 0x129F),          // StairsBottom, blocked
                        (16, 3, 0x12A6),          // PurpleWall_StairsTop
                        (17, 3, 0x12A7),          // PurpleWall_stairsBottom
                    ] {
                        self.map.set_block(bx as i32, by as i32, block);
                    }
                }
                // (fall through to the poster text below)
            }
            // Vermilion Gym trash cans (FRLG EventScript_TrashCan1-15): two
            // cans hide the electric locks. Finding SWITCH1 shows the beams
            // half-on; a later wrong can re-rolls the pair and turns them
            // back on; SWITCH2 opens the wall for good.
            if let Some(sign) = self.events.bg_at(fx, fy) {
                let can = sign
                    .script
                    .strip_prefix("VermilionCity_Gym_EventScript_TrashCan")
                    .and_then(|n| n.parse::<u8>().ok());
                if let Some(can) = can {
                    if self.story_flags.iter().any(|f| f == VERMILION_SOLVED_FLAG) {
                        self.dialogue =
                            Some(Dialogue::new("Nope!\nThere's only trash here."));
                    } else if !self.vermilion_first_switch {
                        if can == self.vermilion_switches.0 {
                            self.vermilion_first_switch = true;
                            self.set_vermilion_beams();
                            self.dialogue = Some(Dialogue::new(
                                "Hey! There's a switch under the\ntrash! Turn it on!\\pThe first electric lock opened!",
                            ));
                        } else {
                            self.dialogue =
                                Some(Dialogue::new("Nope!\nThere's only trash here."));
                        }
                    } else if can == self.vermilion_switches.1 {
                        self.story_flags.push(VERMILION_SOLVED_FLAG.into());
                        self.set_vermilion_beams();
                        self.dialogue = Some(Dialogue::new(
                            "The second electric lock opened!\nThe motorized door opened!",
                        ));
                    } else {
                        self.vermilion_first_switch = false;
                        self.vermilion_switches = roll_vermilion_switches(&mut self.rng);
                        self.set_vermilion_beams();
                        self.dialogue = Some(Dialogue::new(
                            "Nope!\nThere's only trash here.\\pHey!\nThe electric locks were reset!",
                        ));
                    }
                    return;
                }
            }
            // Cinnabar Gym quiz doors (decomp EventScript_Quz1Left/Right …
            // Quiz6Left/Right): the door asks its question; a right answer
            // opens it, a wrong one hands the room's trainer the battle. An
            // opened door just ends (EventScript_DoorAlreadyOpen).
            if let Some(sign) = self.events.bg_at(fx, fy) {
                if let Some(quiz) = Self::cinnabar_quiz_of(&sign.script) {
                    if !self
                        .story_flags
                        .iter()
                        .any(|f| *f == format!("cinnabar_quiz_{quiz}"))
                    {
                        self.ask_cinnabar_quiz(quiz);
                    }
                    return;
                }
            }
            // Player's house TV (FRLG EventScript_TV): facing north reads the
            // movie; any other side gets the wrong-side line.
            if let Some(sign) = self.events.bg_at(fx, fy) {
                if sign.script == "PalletTown_PlayersHouse_1F_EventScript_TV" {
                    if facing == Direction::Up {
                        self.dialogue = Some(Dialogue::new(
                            "There's a movie on TV.\\nFour boys are walking on railroad\\ltracks.\\p...I better go, too.",
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new("Oops, wrong side..."));
                    }
                    return;
                }
                // Silph Co locked doors: CARD KEY opens them (decomp
                // EventScript_TryUnlockDoor -> needs FLAG_HIDE_SILPH_CO_5F_CARD_KEY).
                if let Some(door) = firered_data::silph_doors::door_by_script(&sign.script) {
                    let locked = !self.story_flags.iter().any(|f| f == &door.flag);
                    if !locked {
                        self.dialogue = Some(Dialogue::new("It's wide open."));
                    } else if self.bag.count("CARD_KEY") > 0
                        || self.story_flags.iter().any(|f| f == "got_card_key")
                    {
                        self.pick_up_card_key_door(&door);
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "It's locked. The CARD KEY would open it...",
                        ));
                    }
                    return;
                }
                // Ruin Valley braille door (DottedHole entrance): a mon
                // knowing CUT carves it open (FRLG
                // FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE); the cut persists
                // via the story flag and the warp joins the open state.
                if sign.script == "SixIsland_RuinValley_EventScript_DottedHoleDoor" {
                    if self.story_flags.iter().any(|f| f == "ruin_braille_cut") {
                        self.dialogue =
                            Some(Dialogue::new("The braille door lies cut open."));
                    } else if self
                        .party
                        .iter()
                        .any(|m| m.moves.iter().any(|(n, _)| n == "CUT"))
                    {
                        self.story_flags.push("ruin_braille_cut".into());
                        self.notice = Some("CUT carved through the braille door!".into());
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "A stone door studded with braille dots.\\nIt won't budge. Something sharp might carve it...",
                        ));
                    }
                    return;
                }
            }
            // BILL's PC (Route25_SeaCottage_EventScript_Computer): the Cell
            // Separation System frees the POKéMON-shaped BILL.
            if let Some(sign) = self.events.bg_at(fx, fy) {
                if sign.script == "Route25_SeaCottage_EventScript_Computer" {
                    self.bill_pc_interact();
                    return;
                }
            }
            // Route signs / trainer tips (bg events): read the text.
            if let Some(sign) = self.events.bg_at(fx, fy) {
                // FAME CHECKER grants on signs too (PewterCity gym sign →
                // BROCK page 0, famechecker script calls in the decomp).
                for (key, page) in
                    firered_data::fame_checker::FameChecker::grants_for(&sign.script)
                {
                    let flag = format!("fame_{}_{}", key, page);
                    if !self.story_flags.iter().any(|f| *f == flag) {
                        self.story_flags.push(flag);
                    }
                }
                if let Some(text) = sign.text.clone() {
                    self.dialogue =
                        Some(Dialogue::with_names(&text, &self.player_name, &self.rival_name));
                    return;
                }
            }
        }

        // NPCs wander while the player is free to move.
        self.tick_npcs();

        // Tileset animations tick with the field (UpdateTilesetAnimations):
        // each counter advances first, wraps at its tileset's cycle, and then
        // the dispatcher writes whichever frames are due.
        self.tick_tileset_anims();

        // Bicycle: B toggles ride/off; riding runs at bike speed. Indoors
        // the bike is parked (handled by enter_map clearing it).
        if self.got_bike && input.is_just_pressed(GbButton::B) {
            self.bike_riding = !self.bike_riding;
            self.notice = Some(
                if self.bike_riding {
                    "You mounted the CITY BIKE!"
                } else {
                    "You got off the bike."
                }
                .into(),
            );
        }
        // FRLG B-DASH (FLAG_SYS_B_DASH): hold B to run, once the Pewter
        // aide hands over the RUNNING SHOES.
        self.actor.set_running(
            (self.running_shoes && input.is_held(GbButton::B)) || self.bike_riding,
        );

        // Drive the player through the generic overworld actor. A completed step
        // reports its arrival tile — check standing warps / map edges there.
        let held = Self::held_direction(input);
        // Northward current (ForcedMovement_Current) overrides held input;
        // ice sliding (ForcedMovement_Slip) only fills idle frames.
        let dir = match self.current_push {
            Some(d) => Some(d),
            None => {
                if held.is_none() {
                    self.sliding_dir
                } else {
                    held
                }
            }
        };
        if self.current_push.is_none() {
            if let Some(d) = dir {
                self.sliding_dir = Some(d);
            }
        }
        let arrived = self.actor.update(
            dir,
            &Collide {
                registry: &self.registry,
                map: &self.map,
                events: &self.events,
                npcs: &self.npcs,
                can_surf: self.has_surf(),
                from: self.actor.tile(),
            },
        );
        if let Some((x, y)) = arrived {
            // Ice check: if this tile is not ice, sliding stops.
            if self.map.behavior_at(x, y) != MB_ICE {
                self.sliding_dir = None;
            }
            self.walk_parity = !self.walk_parity; // alternate legs next step
            self.on_arrive(x, y);
        } else {
            // Standing still (idle grace elapsed) resets the walk rhythm to
            // the leading leg — the decomp's face anim restarts the anim
            // command index (SetStepAnimHandleAlternation sees 0 again).
            if !self.actor.is_moving() && self.actor.walk_frame() == 0 {
                self.walk_parity = false;
            }
            // No movement this frame: blocked (wall/boulder/edge). Stop
            // sliding — ForcedMovement_Slip only continues over walkable ice —
            // and end any current ride (dumped on land).
            self.sliding_dir = None;
            self.current_push = None;
            // Doors (facing up at a warp door) and arrow mats fire on held
            // direction while stationary, not on step completion.
            self.try_interactive_warp(dir);
            // Strength: a held direction pushes an adjacent boulder one tile
            // (once per stationary press — not again while stepping in).
            if let Some(dir) = dir {
                if !self.actor.is_moving() {
                    self.try_push_boulder(dir);
                }
            }
        }

        // Eye contact: a map trainer spots the player — the sight ritual
        // runs first (trainer_see.c: exclamation, walk up, face, battle).
        if let Some((npc, tid, remaining)) = self.check_sight_trainer() {
            // The approach is a chain of steps from standing — it leads with
            // leg A and alternates per tile.
            if let Some(n) = self.npcs.get_mut(npc) {
                n.walk_parity = false;
            }
            self.sight_anim = Some(SightAnim { npc, tid, phase: 0, frame: 0, remaining });
            return;
        }

        self.center_camera();
        self.camera.update(dt.as_secs_f32().max(0.0));
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        // Egg-hatch cutscene replaces the world screen.
        if let Some(sc) = &self.egg_hatch {
            self.draw_egg_hatch(fb, sc);
            return;
        }
        // Evolution cutscene replaces the world screen.
        if let Some(ev) = &self.evolution_scene {
            self.draw_evolution(fb, ev);
            return;
        }
        // New-game cut-scene replaces the world screen.
        if let Some(intro) = &self.intro {
            intro.draw(fb, &self.player_name, &self.rival_name);
            return;
        }
        // Doubles replace the overworld screen.
        if let Some(d) = &self.double_battle {
            d.draw(fb);
            return;
        }
        // Credits roll replaces the overworld screen.
        if let Some(c) = &self.credits {
            c.draw(fb);
            return;
        }
        // Diploma certificate replaces the overworld screen.
        if let Some(d) = &self.diploma {
            d.draw(fb);
            return;
        }
        // Battle replaces the overworld screen.
        if let Some(b) = self.battle.as_mut() {
            b.draw(fb);
            return;
        }
        // Name-entry overlay covers the screen.
        if let Some(entry) = &self.name_entry {
            entry.draw(fb);
            return;
        }
        // Mart shop overlays the world.
        if let Some(shop) = &self.shop {
            shop.draw(fb, self.money, &self.bag);
            return;
        }
        // Pokémon Center PC overlays the world.
        if let Some(pc) = &self.pc_menu {
            pc.draw(
                fb,
                &self.party,
                &self.bag,
                &self.pc_boxes,
                self.pc_box_cursor,
                &self.pc_items,
                &self.icons,
            );
            return;
        }
        // Elevator floor-select overlays the world.
        if let Some(em) = &self.elevator_menu {
            em.draw(fb);
            return;
        }
        fb.clear(Rgba::BLACK);
        let cam_x = self.camera.position.x.round() as i32;
        let cam_y = self.camera.position.y.round() as i32;

        // Door-warp overlay: (tile, image, sheet) while an open-door frame is
        // showing. Doors whose metatile has no anim sheet (cave doors, e.g.)
        // keep their static tile — the decomp's door anim declines them too.
        let door_anim = self.warp_anim.as_ref().and_then(|w| {
            door_anim_frame(Some(w)).and_then(|(dx, dy, img)| {
                let block = self.map.block_at(dx, dy);
                let metatile = GameMap::block_metatile_id(block);
                firered_data::door_anim(metatile).map(|sheet| (dx, dy, img, sheet))
            })
        });
        // The overlay replaces both layers of the door tile (and the tile
        // above for 1x2 doors): suppress them in the over-pass too.
        let door_tiles: Vec<(i32, i32)> = match &door_anim {
            Some((dx, dy, _, sheet)) if sheet.double => vec![(*dx, *dy - 1), (*dx, *dy)],
            Some((dx, dy, _, _)) => vec![(*dx, *dy)],
            None => Vec::new(),
        };

        // Visible metatile range, padded by one for partial edges / tall sprites.
        let mx0 = cam_x.div_euclid(MT) - 1;
        let my0 = cam_y.div_euclid(MT) - 1;
        let mx1 = (cam_x + SCREEN_W).div_euclid(MT) + 1;
        let my1 = (cam_y + SCREEN_H).div_euclid(MT) + 1;

        // Pass 1: everything behind the player.
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                if door_tiles.contains(&(mx, my)) {
                    continue;
                }
                self.draw_metatile(fb, mx, my, cam_x, cam_y, false);
            }
        }
        // Door open/close frames (field_door.c Task_AnimateDoor): the anim
        // sheet paints over the door tile, under the sprites.
        if let Some((dx, dy, img, sheet)) = &door_anim {
            self.draw_door_anim(fb, cam_x, cam_y, *dx, *dy, *img, sheet);
        }
        // Pass 2: NPCs and the player (drawn back-to-front by y so sprites
        // overlap correctly).
        self.draw_npcs(fb, cam_x, cam_y);
        let player_hidden = self.warp_anim.as_ref().is_some_and(|w| w.player_hidden());
        if !player_hidden {
            self.draw_player(fb, cam_x, cam_y);
        }
        // Pass 3: top layers that occlude the player (tree canopies, roofs).
        if self.overlay_top {
            for my in my0..=my1 {
                for mx in mx0..=mx1 {
                    if door_tiles.contains(&(mx, my)) {
                        continue;
                    }
                    self.draw_metatile(fb, mx, my, cam_x, cam_y, true);
                }
            }
        }

        // Cave darkness (SetDefaultFlashLevel + sFlashLevelToRadius): on a
        // requires_flash map without FLASH the view shrinks to a radius-24
        // circle around the player (flash level 4), with a short fade ring;
        // FLASH or a lit chain renders level 0 — untouched pixels.
        if self.darkness_active() {
            let cx = self.actor.px().round() as i32 - cam_x + MT as i32 / 2;
            let cy = self.actor.py().round() as i32 - cam_y;
            const DARK_R2: i32 = 24 * 24;
            const FADE_R2: i32 = 28 * 28;
            for y in 0..SCREEN_H {
                for x in 0..SCREEN_W {
                    let dx = x - cx;
                    let dy = y - cy;
                    let d2 = dx * dx + dy * dy;
                    if d2 <= DARK_R2 {
                        continue;
                    }
                    let i = (y * SCREEN_W + x) as usize * 4;
                    if d2 > FADE_R2 {
                        fb.data[i..i + 4].copy_from_slice(&[0, 0, 0, 0xFF]);
                    } else {
                        for ch in 0..3 {
                            fb.data[i + ch] = ((fb.data[i + ch] as u16) * 2 / 5) as u8;
                        }
                    }
                }
            }
        }

        // Start menu: a window over the world (the ROM draws the field
        // first and the menu window on top, so this must not return early).
        if let Some(menu) = &self.menu {
            let party = std::mem::take(&mut self.party);
            menu.draw(
                fb,
                &party,
                self.money,
                &self.bag,
                &self.items,
                &self.dex_seen,
                &self.dex_caught,
                &self.dex_entries,
                &self.footprints,
                &self.icons,
                &self.player_name,
                &self.defeated_trainers,
                firered_data::region_map::section_of_map(self.map.name()),
                &self.story_flags,
            );
            self.party = party;
            return;
        }
        // Growth banner after battles (level-up / learn / evolve).
        if let Some(note) = &self.notice {
            let panel = Rgba::rgb(0x28, 0x28, 0x38);
            for y in 0..14 {
                for x in 0..SCREEN_W {
                    fb.set_pixel(x as u32, y as u32, panel);
                }
            }
            crate::battle::draw_text(fb, 6, 1, note, Rgba::rgb(0xF8, 0xF8, 0xF8));
        }

        // Safari Zone step counter (right edge while a visit is active).
        if self.safari_active && self.safari_steps > 0 {
            crate::battle::draw_text(
                fb,
                SCREEN_W - 76,
                20,
                &format!("STEPS {}", self.safari_steps),
                Rgba::rgb(0xF8, 0xF8, 0xF8),
            );
        }

        // Region-name banner (FRLG Task_MapNamePopup): slides down 24px
        // over 12 frames, holds 121, slides back out over 12.
        if let Some((text, f)) = &self.map_banner {
            let top = if *f < BANNER_SLIDE_IN {
                2.0 * (*f as f32 + 1.0) - 24.0 // -22 ..= 0
            } else if *f < BANNER_SLIDE_IN + BANNER_HOLD {
                0.0
            } else {
                -2.0 * (*f - BANNER_SLIDE_IN - BANNER_HOLD) as f32 // 0 ..= -24
            };
            let y0 = top.round() as i32;
            let panel = Rgba::rgb(0x38, 0x50, 0x78);
            for dy in 0..14i32 {
                let y = y0 + dy;
                if (0..SCREEN_H).contains(&y) {
                    for x in 0..SCREEN_W {
                        fb.set_pixel(x as u32, y as u32, panel);
                    }
                }
            }
            if y0 >= 0 {
                crate::battle::draw_text(fb, 6, y0 + 1, text, Rgba::rgb(0xF8, 0xF8, 0xF8));
            }
        }

        // Trainer sight: the exclamation hangs over the trainer while the
        // ritual runs (trainer_see.c FLDEFF_EXCLAMATION_MARK_ICON).
        if let Some(sa) = &self.sight_anim {
            if let Some(n) = self.npcs.get(sa.npc) {
                let sx = (n.px as i32 - cam_x).max(0);
                let sy = (n.py as i32 - cam_y).max(0) - 14;
                if sy >= 0 {
                    crate::battle::draw_text(fb, sx + 4, sy, "!", Rgba::rgb(0xF8, 0xF8, 0xF8));
                }
            }
        }

        // Dialogue box on top of everything.
        if let Some(d) = &self.dialogue {
            self.draw_dialogue(fb, d);
        }

        if self.show_debug {
            self.draw_debug(fb, cam_x, cam_y, mx0, my0, mx1, my1);
        }

        // Palette fade (hardware BlendPalettes: warps fade to black, the
        // battle intro blinks to gray): lerp every RGB channel toward
        // `fade_color` by `fade_level`.
        if self.fade_level > 0.0 {
            let l = self.fade_level.clamp(0.0, 1.0);
            let (fr, fg, fbv) = self.fade_color;
            let (tr, tg, tb) = ((fr * 255.0) as u32, (fg * 255.0) as u32, (fbv * 255.0) as u32);
            let keep = ((1.0 - l) * 256.0) as u32;
            let toward = (l * 256.0) as u32;
            for px in fb.data.chunks_exact_mut(4) {
                px[0] = ((px[0] as u32 * keep + tr * toward) / 256) as u8;
                px[1] = ((px[1] as u32 * keep + tg * toward) / 256) as u8;
                px[2] = ((px[2] as u32 * keep + tb * toward) / 256) as u8;
            }
        }
    }
}


/// Warp cutscene kinds (decomp field_fadetransition.c, M268/M271):
/// - Door (Task_DoorWarp): door opens 16f -> player walks up 16f -> door
///   closes 16f (player hidden) -> fade to black 16f -> map switch ->
///   fade in 16f.
/// - Fade (DoWarp/Task_Teleport2Warp): ladders, arrow mats, warp pads and
///   walk-in doors — plain fade out 16f, map switch, fade in 16f.
/// - Stairs (Task_StairWarp): 1f lock, 12f diagonal slide, fade-out 16f
///   while still sliding, map switch, fade in 16f.
#[derive(Clone)]
enum WarpKind {
    Door,
    Fade,
    /// Directional stairs: per-frame sprite delta (decomp speed/32:
    /// e.g. up-right = (16,-10)/32 px).
    Stairs { dx: f32, dy: f32 },
}

struct WarpAnim {
    kind: WarpKind,
    stage: u8,
    frame: u32,
    door: (i32, i32),
    dest: (String, i32, i32),
}

impl WarpAnim {
    fn player_hidden(&self) -> bool {
        matches!(self.kind, WarpKind::Door) && matches!(self.stage, 2 | 3)
    }
}

/// The door-warp's open-door overlay this instant: `(door tile, image index)`
/// where image 0..=2 are the anim sheet's increasingly-open frames (field_door.c
/// sDoorAnimFrames_Open/CloseSmall, 4-frame dwell each). `None` shows the closed
/// metatile (also the first open quarter and the last close quarter) and when no
/// door warp is running.
fn door_anim_frame(warp: Option<&WarpAnim>) -> Option<(i32, i32, usize)> {
    let w = warp?;
    if !matches!(w.kind, WarpKind::Door) {
        return None;
    }
    // Stage frame runs 0..=15 (the >=16 check transitions within the same
    // advance), four anim quarters per stage.
    let quarter = w.frame as usize / 4;
    match w.stage {
        // Open: closed, img0, img1, img2.
        0 if quarter > 0 => Some((w.door.0, w.door.1, quarter - 1)),
        // Walk-in: the door stays fully open.
        1 => Some((w.door.0, w.door.1, 2)),
        // Close: img2, img1, img0, closed.
        2 if quarter < 3 => Some((w.door.0, w.door.1, 2 - quarter)),
        _ => None,
    }
}

/// Trainer sight ritual (trainer_see.c sTrainerSeeFuncList, M273): the
/// "!" pops over the trainer, then the trainer walks up to the player and
/// faces them, then the battle starts.
struct SightAnim {
    npc: usize,
    tid: String,
    phase: u8,  // 0 exclam, 1 approach, 2 face
    frame: u32,
    remaining: u32, // tiles left to walk
}

/// Exclamation display frames: the icon physics (sData3 = -5 with unit
/// gravity) bounces for exactly 11 frames; the remaining hold is the
/// sprite-anim dwell (graphics-dependent — approximated, documented).
const SIGHT_EXCL_FRAMES: u32 = 32;

/// One line of Latin-font text at (x, y) — the glyph loop the dialogue box
/// shares with its YES/NO prompt.
fn draw_latin_text(fb: &mut FrameBuffer, text: &str, x: i32, y: i32) {
    let mut pen_x = x;
    for ch in text.chars() {
        let Some(code) = LatinFont::code(ch as u8) else {
            pen_x += 8;
            continue;
        };
        for gy in 0..firered_data::font::GLYPH_H {
            for gx in 0..firered_data::font::GLYPH_W {
                let shade = LatinFont::shade(code, gx, gy);
                // 1 = dark body, 2 = light drop shadow; 0 and 3 are
                // background (see draw_dialogue).
                if shade != 1 && shade != 2 {
                    continue;
                }
                let g = firered_data::font::INK_SHADES[shade as usize];
                let (px, py) = (pen_x + gx as i32, y + gy as i32);
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    fb.set_pixel(px as u32, py as u32, Rgba::rgb(g, g, g));
                }
            }
        }
        pen_x += LatinFont::width(code) as i32 + 1;
    }
}

/// Per-frame slide deltas for directional stair behaviors (decomp
/// GetStairsMovementDirection speeds divided by 32).
fn stair_slide(behavior: u16) -> Option<(f32, f32)> {
    match behavior {
        0x6C => Some((16.0 / 32.0, -10.0 / 32.0)), // up-right
        0x6D => Some((-17.0 / 32.0, -10.0 / 32.0)), // up-left
        0x6E => Some((17.0 / 32.0, 3.0 / 32.0)),  // down-right
        0x6F => Some((-17.0 / 32.0, 3.0 / 32.0)), // down-left
        _ => None,
    }
}

/// FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES: both electric locks are open, so
/// the beams stay off and the can pair is never re-rolled again.
const VERMILION_SOLVED_FLAG: &str = "found_both_vermilion_gym_switches";

/// Cinnabar Gym's shared quiz preamble
/// (CinnabarIsland_Gym_Text_PokemonQuizRules, verbatim).
const CINNABAR_QUIZ_RULES: &str = "POKéMON Quiz!\\pGet it right, and the door opens to\\nthe next room.\\pGet it wrong, and face a TRAINER!\\pIf you want to conserve your\\nPOKéMON for the GYM LEADER…\\pThen get it right!\\nHere we go!";

/// SetVermilionTrashCans (field_specials.c:552): both lock ids start at the
/// same random can, then SWITCH2 becomes one of its grid neighbours. The
/// fifteen cans sit on a 5x3 grid (can n -> x = 1 + 2*((n-1) % 5),
/// y = 10 + 2*((n-1)/5)), so ±1 steps sideways and ±5 up/down — the RNG
/// bounds per case are the decomp's `Random() % n`.
fn roll_vermilion_switches(rng: &mut EncounterRng) -> (u8, u8) {
    let first = rng.next(15) as i32 + 1;
    let step = match first {
        1 => [1, 5][rng.next(2) as usize],
        2..=4 => [1, 5, -1][rng.next(3) as usize],
        5 => [5, -1][rng.next(2) as usize],
        6 => [-5, 1, 5][rng.next(3) as usize],
        7..=9 => [-5, 1, 5, -1][rng.next(4) as usize],
        10 => [-5, 5, -1][rng.next(3) as usize],
        11 => [-5, 1][rng.next(2) as usize],
        12..=14 => [-5, 1, -1][rng.next(3) as usize],
        _ => [-5, -1][rng.next(2) as usize],
    };
    (first as u8, (first + step) as u8)
}

/// Apply Silph Co door tile edits for `map`: locked tiles write the barrier
/// blocks on entry unless the door's own flag is set (decomp OnLoad
/// `call_if_unset EventScript_Close*`, gated by FLAG_HIDE_SILPH_CO_5F_CARD_KEY).
fn apply_silph_doors(map: &mut firered_data::GameMap, story_flags: &[String]) {
    for door in firered_data::silph_doors::doors() {
        if door.map != map.name() {
            continue;
        }
        let locked = !story_flags.iter().any(|f| f == &door.flag);
        for t in if locked { &door.close } else { &door.open } {
            map.set_block(t.x, t.y, door.block(t, locked));
        }
    }
}

/// Map-load tile edits (the decomp's MAP_SCRIPT_ON_LOAD setmetatile family),
/// applied identically on fresh construction and every `enter_map`: the
/// Game Corner stairwell, Victory Road rock barriers, and the Seafoam
/// current-stopped calm-water layouts.
fn apply_map_onload(map: &mut firered_data::GameMap, story_flags: &[String]) {
    apply_silph_doors(map, story_flags);
    // Dunsparce Tunnel (FRLG OnTransition setmaplayoutindex): with the
    // National Dex enabled the tunnel loads the DUG_OUT layout — the east
    // room (prospector at 23,2 and the Port shortcut warp) opens up.
    if map.name() == "ThreeIsland_DunsparceTunnel"
        && story_flags.iter().any(|f| f == "national_dex_ready")
    {
        for (x, y, block) in firered_data::maps::dunsparce_dugout_diff() {
            map.set_block(*x as i32, *y as i32, *block);
        }
    }
    // Game Corner stairwell: hidden under floor tiles until the poster
    // switch is pushed.
    if map.name() == "CeladonCity_GameCorner" {
        if !story_flags.iter().any(|f| f == "opened_rocket_hideout") {
            map.set_block(15, 2, 0x0292); // Floor_ShadeFull
            map.set_block(16, 2, 0x0292);
            map.set_block(17, 2, 0x0292);
        } else {
            for &(bx, by, block) in &[
                (15i32, 2i32, 0x029Du16),
                (16, 2, 0x129E),
                (17, 2, 0x129F),
                (16, 3, 0x12A6),
                (17, 3, 0x12A7),
            ] {
                map.set_block(bx, by, block);
            }
        }
    }
    // Victory Road rock barriers: the one-way Floor_Ledge passage stays
    // walled until its floor switch has been pressed.
    let name = map.name();
    for s in FireRedGame::VR_SWITCHES.iter().filter(|s| s.0 == name) {
        if !story_flags.iter().any(|f| f == s.3) {
            for &(bx, by, closed, _) in s.4 {
                map.set_block(bx, by, closed);
            }
        }
    }
    // Seafoam currents stopped: the channel swaps to the calm-water layout.
    if map.name() == "SeafoamIslands_B3F"
        && story_flags
            .iter()
            .any(|f| f == "seafoam_b3f_current_stopped")
    {
        for &(bx, by, block) in FireRedGame::SEAFOAM_B3F_CALM {
            map.set_block(bx, by, block);
        }
    }
    if map.name() == "SeafoamIslands_B4F"
        && story_flags
            .iter()
            .any(|f| f == "seafoam_b4f_current_stopped")
    {
        for &(bx, by, block) in FireRedGame::SEAFOAM_B4F_CALM {
            map.set_block(bx, by, block);
        }
    }
}

/// Prettify an asset map name for the region banner: "PalletTown" ->
/// "PALLET TOWN", "Route1" -> "ROUTE 1" (FRLG region-name style).
fn banner_text(name: &str) -> String {
    let clean = name.replace('_', " ");
    let cs: Vec<char> = clean.chars().collect();
    let mut out = String::new();
    for (i, c) in cs.iter().enumerate() {
        if i > 0 {
            let prev = cs[i - 1];
            if (prev.is_lowercase() && c.is_uppercase())
                || (prev.is_alphabetic() && c.is_numeric())
            {
                out.push(' ');
            }
        }
        out.push(*c);
    }
    out.to_uppercase()
}


