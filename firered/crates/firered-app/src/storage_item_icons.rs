//! MOVE ITEMS' three original item sprites and BG0 description slide.
//!
//! Payload writes, task/DMA waits, cursor animation and OBJ ordering belong to
//! the storage owner. This module follows `pokemon_storage_system_misc.c`'s
//! sprite services/callbacks; `animate` is called after the task callback.

use dotzuki_engine::render::{FrameBuffer, Rgba};

#[path = "../../../../assets/recreation-storage-items/effects/graphics/data.rs"]
mod data;
const TILES: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-items/effects/graphics/assets/item_tiles.bin"
);
const PALETTES: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-items/effects/graphics/assets/item_palettes.bin"
);
const DESCRIPTIONS: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-items/effects/graphics/assets/item_descriptions.bin"
);
// gItems points TM/HM rows at gMoveDescription_*; the unused wider item
// description strings remain in the original ROM and in the sealed old asset.
const TM_DESCRIPTIONS: &[u8] = include_bytes!("../../../assets/teachy_tv_native/tm_descriptions.bin");
const TM_DESCRIPTION_INDEX: &[u8] = include_bytes!("../../../assets/teachy_tv_native/tm_descriptions.index.bin");
const FONT: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-items/effects/graphics/assets/latin_normal.row2bpp"
);
const WIDTHS: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-items/effects/graphics/assets/latin_normal_widths.bin"
);
const INFO_TILES: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-items/effects/graphics/assets/item_info_frame.4bpp"
);
const INFO_PALETTE: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-items/effects/graphics/assets/item_info_frame.gbapal"
);
const MOVE_ITEMS_PALETTE: &[u8] = include_bytes!("../../../../assets/recreation-storage-items/effects/graphics/assets/scrolling_bg_move_items.gbapal");

pub(crate) const IN_BOX: u8 = 0;
const BG3_INDEXED: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-items/effects/graphics/assets/scrolling_bg.indexed32"
);
pub(crate) const IN_PARTY: u8 = 1;
pub(crate) const IN_HAND: u8 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CursorPose {
    pub x: i16,
    pub y: i16,
    pub y2: i16,
    pub priority: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Callback {
    Dummy,
    WaitAnim,
    ToHand,
    SetPosToCursor,
    ToMon,
    SwapToHand,
    SwapToMon,
    HideParty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Affine {
    pub anim: u8,
    pub command: u8,
    pub delay: u8,
    pub scale_x: i16,
    pub scale_y: i16,
    pub pa: i16,
    pub pd: i16,
    pub beginning: bool,
    pub ended: bool,
    pub paused: bool,
}

// (x/y scale, duration); all seven original programs have zero rotation.
const ANIMS: [&[(i16, u8)]; 7] = [
    &[(128, 0)],
    &[(88, 0), (5, 8)],
    &[(128, 0), (-5, 8)],
    &[(128, 0), (10, 12), (256, 0)],
    &[(256, 0), (-10, 12), (128, 0)],
    &[(256, 0), (-5, 16)],
    &[(256, 0)],
];

impl Affine {
    fn new() -> Self {
        Self {
            anim: 0,
            command: 0,
            delay: 0,
            scale_x: 256,
            scale_y: 256,
            pa: 256,
            pd: 256,
            beginning: true,
            ended: false,
            paused: false,
        }
    }
    fn start(&mut self, anim: u8) {
        self.anim = anim;
        self.command = 0;
        self.delay = 0;
        self.scale_x = 256;
        self.scale_y = 256;
        self.beginning = true;
        self.ended = false;
        // StartSpriteAffineAnim does not clear affineAnimPaused or write OAM.
    }
    fn update_matrix(&mut self) {
        self.pa = if self.scale_x == 0 {
            0
        } else {
            (65536 / i32::from(self.scale_x)) as i16
        };
        self.pd = if self.scale_y == 0 {
            0
        } else {
            (65536 / i32::from(self.scale_y)) as i16
        };
    }
    fn frame(&mut self, scale: i16, duration: u8) {
        if duration == 0 {
            self.scale_x = scale;
            self.scale_y = scale;
        } else {
            self.scale_x = self.scale_x.wrapping_add(scale);
            self.scale_y = self.scale_y.wrapping_add(scale);
        }
        self.delay = duration.saturating_sub(1);
        self.update_matrix();
    }
    fn animate(&mut self) {
        let program = ANIMS[self.anim as usize];
        if self.beginning {
            self.command = 0;
            self.delay = 0;
            self.beginning = false;
            self.ended = false;
            let (scale, duration) = program[0];
            self.frame(scale, duration);
        } else if self.delay != 0 {
            if !self.paused {
                self.delay -= 1;
                let (delta, _) = program[self.command as usize];
                self.scale_x = self.scale_x.wrapping_add(delta);
                self.scale_y = self.scale_y.wrapping_add(delta);
                self.update_matrix();
            }
        } else if !self.paused {
            let next = self.command as usize + 1;
            if next == program.len() {
                // Original END increments then decrements the index, so it
                // can execute repeatedly without consuming another command.
                self.ended = true;
                self.update_matrix();
            } else {
                self.command += 1;
                let (scale, duration) = program[next];
                self.frame(scale, duration);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ItemIcon {
    pub active: bool,
    pub invisible: bool,
    pub area: u8,
    pub slot: u8,
    pub item_id: u16,
    pub x: i16,
    pub y: i16,
    pub x2: i16,
    pub y2: i16,
    pub priority: u8,
    pub subpriority: u8,
    pub callback: Callback,
    pub data: [i16; 8],
    pub affine: Affine,
}

impl ItemIcon {
    fn new() -> Self {
        Self {
            active: false,
            invisible: true,
            area: 0,
            slot: 0,
            item_id: 0,
            x: 0,
            y: 0,
            x2: 0,
            y2: 0,
            priority: 1,
            subpriority: 11,
            callback: Callback::Dummy,
            data: [0; 8],
            affine: Affine::new(),
        }
    }
    fn set_position(&mut self, area: u8, slot: u8) {
        match area {
            IN_BOX => {
                self.x = 112 + 24 * i16::from(slot % 6);
                self.y = 56 + 24 * i16::from(slot / 6);
                self.priority = 2;
            }
            IN_PARTY => {
                if slot == 0 {
                    self.x = 116;
                    self.y = 76;
                } else {
                    self.x = 164;
                    self.y = 24 * (i16::from(slot) - 1) + 28;
                }
                self.priority = 1;
            }
            _ => {}
        }
        self.area = area;
        self.slot = slot;
    }
    fn set_active(&mut self, active: bool) {
        self.active = active;
        self.invisible = !active;
    }
    fn set_callback(&mut self, callback: Callback, area: u8, slot: u8, id: usize) {
        self.callback = callback;
        match callback {
            Callback::WaitAnim => self.data[0] = id as i16,
            Callback::ToHand => self.data[0] = 0,
            Callback::ToMon | Callback::SwapToHand | Callback::SwapToMon => {
                self.data[0] = 0;
                self.data[6] = i16::from(area);
                self.data[7] = i16::from(slot);
            }
            _ => {}
        }
    }
    fn callback_pass(&mut self, cursor: CursorPose) {
        match self.callback {
            Callback::Dummy => {}
            Callback::WaitAnim => {
                if self.affine.ended {
                    self.set_active(false);
                    self.callback = Callback::Dummy;
                }
            }
            Callback::SetPosToCursor => {
                self.x = cursor.x.wrapping_add(4);
                self.y = cursor.y.wrapping_add(cursor.y2).wrapping_add(8);
                self.priority = cursor.priority;
            }
            Callback::HideParty => {
                self.y = self.y.wrapping_sub(8);
                if i32::from(self.y) + i32::from(self.y2) < -16 {
                    self.callback = Callback::Dummy;
                    self.set_active(false);
                }
            }
            moving => {
                if self.data[0] == 0 {
                    self.data[1] = self.x.wrapping_shl(4);
                    self.data[2] = self.y.wrapping_shl(4);
                    self.data[3] = 10;
                    self.data[4] = 21;
                    self.data[5] = 0;
                    self.data[0] += 1;
                    // Original switch case0 falls through case1 this pass.
                }
                let to_hand = matches!(moving, Callback::ToHand | Callback::SwapToHand);
                let direction = if to_hand { -1 } else { 1 };
                self.data[1] = self.data[1].wrapping_add(direction * self.data[3]);
                self.data[2] = self.data[2].wrapping_add(direction * self.data[4]);
                self.x = self.data[1] >> 4;
                self.y = self.data[2] >> 4;
                if matches!(moving, Callback::SwapToHand | Callback::SwapToMon) {
                    let sine = data::SWAP_SINE[self.data[5] as usize];
                    self.x2 = if to_hand { sine } else { -sine };
                }
                self.data[5] += 1;
                if self.data[5] > 11 {
                    if moving != Callback::ToHand {
                        self.set_position(self.data[6] as u8, self.data[7] as u8);
                    }
                    if matches!(moving, Callback::SwapToHand | Callback::SwapToMon) {
                        self.x2 = 0;
                    }
                    self.callback = if to_hand {
                        Callback::SetPosToCursor
                    } else {
                        Callback::Dummy
                    };
                }
            }
        }
    }
    /// Caller places this OBJ in the existing priority/subpriority order.
    /// Normal32bbox and top-left-padded24art match LoadItemIconGfx.
    pub fn draw(&self, fb: &mut FrameBuffer) {
        if self.invisible {
            return;
        }
        let center = (
            i32::from(self.x) + i32::from(self.x2),
            i32::from(self.y) + i32::from(self.y2),
        );
        for dy in -16..16 {
            for dx in -16..16 {
                if let Some(color) = self.sample(dx, dy) {
                    put(fb, center.0 + dx, center.1 + dy, color);
                }
            }
        }
    }
    /// Source texel for an offset in the normal32x32 destination bounding box.
    /// The compositor may blend/fade/sort this texel with other BG/OBJ layers.
    pub fn sample(&self, dx: i32, dy: i32) -> Option<Rgba> {
        if self.invisible || !(-16..16).contains(&dx) || !(-16..16).contains(&dy) {
            return None;
        }
        let sx = (i32::from(self.affine.pa) * dx + 4096) >> 8;
        let sy = (i32::from(self.affine.pd) * dy + 4096) >> 8;
        icon_pixel(self.item_id, sx, sy)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ItemIcons {
    enabled: bool,
    icons: [ItemIcon; 3],
    moving_item_id: u16,
}

impl ItemIcons {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            icons: [ItemIcon::new(); 3],
            moving_item_id: 0,
        }
    }
    pub fn icons(&self) -> &[ItemIcon; 3] {
        &self.icons
    }
    pub fn moving_item(&self) -> u16 {
        self.moving_item_id
    }
    fn index_at(&self, area: u8, slot: u8) -> Option<usize> {
        self.icons
            .iter()
            .position(|i| i.active && i.area == area && i.slot == slot)
    }
    fn free_index(&mut self) -> Option<usize> {
        let id = self.icons.iter().position(|i| !i.active)?;
        self.icons[id].active = true;
        Some(id)
    }
    pub fn try_load_at(&mut self, area: u8, slot: u8, item: u16, has_species: bool) {
        if !self.enabled
            || self.index_at(area, slot).is_some()
            || !matches!(area, IN_BOX | IN_PARTY)
            || !has_species
            || item == 0
        {
            return;
        }
        if let Some(id) = self.free_index() {
            let icon = &mut self.icons[id];
            icon.set_position(area, slot);
            icon.item_id = item;
            icon.affine.start(1);
            icon.set_active(true);
        }
    }
    pub fn try_hide_at(&mut self, area: u8, slot: u8) {
        if !self.enabled {
            return;
        }
        if let Some(id) = self.index_at(area, slot) {
            let icon = &mut self.icons[id];
            icon.affine.start(2);
            icon.set_callback(Callback::WaitAnim, area, slot, id);
        }
    }
    pub fn from_mon_to_moving(&mut self, area: u8, slot: u8, display_item: u16) {
        if !self.enabled {
            return;
        }
        if let Some(id) = self.index_at(area, slot) {
            let icon = &mut self.icons[id];
            icon.affine.start(3);
            icon.set_callback(Callback::ToHand, area, slot, id);
            icon.set_position(IN_HAND, 0);
        }
        self.moving_item_id = display_item;
    }
    pub fn init_in_cursor(&mut self, item: u16) {
        if let Some(id) = self.free_index() {
            let icon = &mut self.icons[id];
            icon.item_id = item;
            icon.affine.start(6);
            icon.set_callback(Callback::ToHand, 0, 0, id);
            icon.set_position(IN_HAND, 0);
            icon.set_active(true);
        }
        self.moving_item_id = item;
    }
    pub fn switch_mons_with_moving(&mut self, area: u8, slot: u8, old_mon_item: u16) {
        if !self.enabled {
            return;
        }
        if let Some(id) = self.index_at(area, slot) {
            let icon = &mut self.icons[id];
            icon.affine.start(3);
            icon.set_callback(Callback::SwapToHand, IN_HAND, 0, id);
        }
        self.moving_item_id = old_mon_item;
        if let Some(id) = self.index_at(IN_HAND, 0) {
            let icon = &mut self.icons[id];
            icon.affine.start(4);
            icon.set_callback(Callback::SwapToMon, area, slot, id);
        }
    }
    pub fn give_moving_to_mon(&mut self, area: u8, slot: u8) {
        if !self.enabled {
            return;
        }
        if let Some(id) = self.index_at(IN_HAND, 0) {
            let icon = &mut self.icons[id];
            icon.affine.start(4);
            icon.set_callback(Callback::ToMon, area, slot, id);
        }
    }
    pub fn take_mons(&mut self, area: u8, slot: u8) {
        self.try_hide_at(area, slot);
    }
    pub fn move_from_cursor_to_bag(&mut self) {
        if !self.enabled {
            return;
        }
        if let Some(id) = self.index_at(IN_HAND, 0) {
            let icon = &mut self.icons[id];
            icon.affine.start(5);
            icon.set_callback(Callback::WaitAnim, IN_HAND, 0, id);
        }
    }
    pub fn move_with_party_menu(&mut self) {
        if !self.enabled {
            return;
        }
        for icon in &mut self.icons {
            if icon.active && icon.area == IN_PARTY {
                icon.callback = Callback::HideParty;
            }
        }
    }
    pub fn animation_active(&self) -> bool {
        self.icons.iter().any(|i| {
            i.active
                && ((!i.affine.ended && i.affine.beginning)
                    || !matches!(i.callback, Callback::Dummy | Callback::SetPosToCursor))
        })
    }
    pub fn is_active_item_moving(&self) -> bool {
        self.enabled && self.icons.iter().any(|i| i.active && i.area == IN_HAND)
    }
    pub fn animate(&mut self, cursor: CursorPose, affine_disabled: bool) {
        if !self.enabled {
            return;
        }
        // Created sprite slots remain inUse even when active=false/invisible.
        for icon in &mut self.icons {
            icon.callback_pass(cursor);
            if !affine_disabled {
                icon.affine.animate();
            }
        }
    }
}

pub(crate) fn icon_palette_word(item: u16, index: usize) -> u16 {
    let (_, offset) = data::ICON_INDEX[if item > 375 { 0 } else { item as usize }];
    let at = offset + (index & 15) * 2;
    u16::from_le_bytes([PALETTES[at], PALETTES[at + 1]])
}
/// The original BG3 bank3 words (InitPalettesAndSprites, MOVE ITEMS only).
pub(crate) fn move_items_palette_word(index: usize) -> u16 {
    let at = (index & 15) * 2;
    u16::from_le_bytes([MOVE_ITEMS_PALETTE[at], MOVE_ITEMS_PALETTE[at + 1]])
}
pub(crate) fn icon_pixel(item: u16, x: i32, y: i32) -> Option<Rgba> {
    // The zero-filled fourth tile column/row never contribute visible texels.
    if !(0..24).contains(&x) || !(0..24).contains(&y) {
        return None;
    }
    let (offset, _) = data::ICON_INDEX[if item > 375 { 0 } else { item as usize }];
    let (x, y) = (x as usize, y as usize);
    let at = offset + ((y / 8) * 3 + x / 8) * 32 + y % 8 * 4 + x % 8 / 2;
    let index = (TILES[at] >> (4 * (x % 2))) & 15;
    (index != 0).then(|| rgb5(icon_palette_word(item, index as usize)))
}
pub(crate) fn item_description(item: u16) -> &'static [u8] {
    if (289..=346).contains(&item) {
        let row=usize::from(item-289)*4;
        let offset=usize::from(u16::from_le_bytes([TM_DESCRIPTION_INDEX[row],TM_DESCRIPTION_INDEX[row+1]]));
        let len=usize::from(u16::from_le_bytes([TM_DESCRIPTION_INDEX[row+2],TM_DESCRIPTION_INDEX[row+3]]));
        return &TM_DESCRIPTIONS[offset..offset+len];
    }
    let (offset, len) = data::DESCRIPTIONS[if item >= 375 { 0 } else { item as usize }];
    &DESCRIPTIONS[offset..offset + len]
}
/// Exact indexed32px period verified against every cell of the original
/// 256px BG3 tilemap. Host supplies callback scroll coordinates unchanged.
pub(crate) fn move_items_bg3_index(x: i32, y: i32) -> u8 {
    BG3_INDEXED[y.rem_euclid(32) as usize * 32 + x.rem_euclid(32) as usize]
}
pub(crate) fn move_items_bg3_pixel(x: i32, y: i32) -> Rgba {
    rgb5(move_items_palette_word(move_items_bg3_index(x, y) as usize))
}
fn rgb5(word: u16) -> Rgba {
    Rgba::rgb(
        ((word & 31) * 255 / 31) as u8,
        (((word >> 5) & 31) * 255 / 31) as u8,
        (((word >> 10) & 31) * 255 / 31) as u8,
    )
}
fn put(fb: &mut FrameBuffer, x: i32, y: i32, color: Rgba) {
    if x >= 0 && y >= 0 && x < fb.width as i32 && y < fb.height as i32 {
        fb.set_pixel(x as u32, y as u32, color);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ItemInfoSlide {
    offset: u8,
    cleared: bool,
}
/// Arguments to the source BG tilemap service. palette17 is retained as its
/// original special sentinel; the host must not normalize it to palette1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BgOp {
    pub tile: u16,
    pub x: u8,
    pub y: u8,
    pub width: u8,
    pub height: u8,
    pub palette: u8,
    /// 0 = FillBgTilemapBufferRect; 25 = source column sequence stride.
    pub increment: u16,
}
impl ItemInfoSlide {
    pub fn new() -> Self {
        Self {
            offset: 25,
            cleared: false,
        }
    }
    pub fn offset(&self) -> u8 {
        self.offset
    }
    pub fn slide_in(&mut self) -> bool {
        if self.offset == 0 {
            return false;
        }
        self.offset -= 1;
        self.cleared = false;
        self.offset != 0
    }
    pub fn slide_out(&mut self) -> bool {
        if self.offset == 25 {
            return false;
        }
        self.offset += 1;
        self.cleared = self.offset == 25;
        self.offset != 25
    }
    pub fn draw(&self, fb: &mut FrameBuffer, item: u16) {
        if !self.cleared {
            draw_item_info(fb, item, self.offset);
        }
    }
    pub fn init_ops(&self) -> Vec<BgOp> {
        info_frame_ops(0)
    }
    pub fn slide_in_with_ops(&mut self, base_tile: u16) -> (bool, Vec<BgOp>) {
        if self.offset == 0 {
            return (false, Vec::new());
        }
        let busy = self.slide_in();
        let mut ops = self.column_ops(base_tile);
        ops.extend(info_frame_ops(25 - self.offset));
        (busy, ops)
    }
    pub fn slide_out_with_ops(&mut self, base_tile: u16) -> (bool, Vec<BgOp>) {
        if self.offset == 25 {
            return (false, Vec::new());
        }
        let old_offset = self.offset;
        let busy = self.slide_out();
        let mut ops = Vec::new();
        if old_offset == 0 {
            ops.push(info_clear(25));
        }
        ops.extend(self.column_ops(base_tile));
        ops.extend(info_frame_ops(25 - self.offset));
        ops.push(info_clear(25 - self.offset));
        (busy, ops)
    }
    fn column_ops(&self, base_tile: u16) -> Vec<BgOp> {
        (0..25 - self.offset)
            .map(|x| BgOp {
                tile: base_tile.wrapping_add(0x14 + u16::from(self.offset) + u16::from(x)),
                x,
                y: 12,
                width: 1,
                height: 8,
                palette: 15,
                increment: 25,
            })
            .collect()
    }
}
fn info_clear(x: u8) -> BgOp {
    BgOp {
        tile: 0,
        x,
        y: 11,
        width: 1,
        height: 10,
        palette: 17,
        increment: 0,
    }
}
fn info_frame_ops(x: u8) -> Vec<BgOp> {
    let mut ops = Vec::new();
    if x != 0 {
        ops.push(BgOp {
            tile: 0x1a4,
            x: 0,
            y: 11,
            width: x,
            height: 1,
            palette: 15,
            increment: 0,
        });
        ops.push(BgOp {
            tile: 0x9a4,
            x: 0,
            y: 20,
            width: x,
            height: 1,
            palette: 15,
            increment: 0,
        });
    }
    ops.push(BgOp {
        tile: 0x1a5,
        x,
        y: 12,
        width: 1,
        height: 8,
        palette: 15,
        increment: 0,
    });
    ops.push(BgOp {
        tile: 0x1a6,
        x,
        y: 11,
        width: 1,
        height: 1,
        palette: 15,
        increment: 0,
    });
    ops.push(BgOp {
        tile: 0x1a7,
        x,
        y: 20,
        width: 1,
        height: 1,
        palette: 15,
        increment: 0,
    });
    ops
}

/// The visible nonzero BG0 texels only. The owner keeps original BG0/OBJ
/// ordering and clears the vacated tile columns as the source service does.
/// Description text is rendered once to its original200x64 window then the
/// slide samples the source's tile-column sequence (rightmost columns first).
pub(crate) fn draw_item_info(fb: &mut FrameBuffer, item: u16, offset: u8) {
    let offset = offset.min(25) as usize;
    let mut window = [1u8; 200 * 64];
    let text = item_description(item);
    let (mut x, mut y, mut at) = (2usize, 0usize, 0usize);
    while at < text.len() {
        let code = text[at];
        at += 1;
        if code == 255 {
            break;
        }
        if code == 254 {
            x = 2;
            y += 14;
            continue;
        }
        // Original descriptions use only NEWLINE and EXTRA_SYMBOL controls.
        let glyph = if code == 249 {
            let g = 256 + text[at] as usize;
            at += 1;
            g
        } else {
            code as usize
        };
        let width = WIDTHS[glyph] as usize;
        for gy in 0..14 {
            for gx in 0..width {
                if x + gx < 200 && y + gy < 64 {
                    let byte = FONT[glyph * 64 + gy * 4 + gx / 4];
                    let index = byte >> (6 - 2 * (gx % 4)) & 3;
                    // Text printer writes lookup entries even for glyph BG.
                    window[(y + gy) * 200 + x + gx] = match index {
                        0 => 1,
                        1 => 2,
                        2 => 3,
                        _ => 1,
                    };
                }
            }
        }
        x += width;
    }
    let pos = 25 - offset;
    for py in 0..64 {
        for px in 0..pos * 8 {
            let index = window[py * 200 + offset * 8 + px] as usize;
            let color = rgb5(u16::from_le_bytes([
                INFO_PALETTE[index * 2],
                INFO_PALETTE[index * 2 + 1],
            ]));
            put(fb, px as i32, 96 + py as i32, color);
        }
    }
    for column in 0..pos {
        draw_info_tile(fb, 0, (column * 8) as i32, 88, false);
    }
    for row in 0..8 {
        draw_info_tile(fb, 1, (pos * 8) as i32, 96 + row * 8, false);
    }
    draw_info_tile(fb, 2, (pos * 8) as i32, 88, false);
    // Bottom border y160 is outside the native framebuffer; source still
    // writes tiles0(top h+v flip),3(bottom right) at tilemap row20.
}
fn draw_info_tile(fb: &mut FrameBuffer, tile: usize, x: i32, y: i32, flip: bool) {
    for py in 0..8 {
        for px in 0..8 {
            let sy = if flip { 7 - py } else { py };
            let byte = INFO_TILES[tile * 32 + sy * 4 + px / 2];
            let index = (byte >> (4 * (px % 2)) & 15) as usize;
            if index != 0 {
                put(
                    fb,
                    x + px as i32,
                    y + py as i32,
                    rgb5(u16::from_le_bytes([
                        INFO_PALETTE[index * 2],
                        INFO_PALETTE[index * 2 + 1],
                    ])),
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-items/effects/graphics/tests.rs"]
mod tests;
