//! Original MultiMove functions and resident tiled 8-bit BG0 window.
//! Mon values have exactly one actionable owner: box before Grab0, this
//! payload until Place0, and target box afterward. Persistent pixels retain
//! original overlap/clear order independently of that ownership transfer.
use crate::storage_cursor::Cursor;
use dotzuki_renderer::{FrameBuffer, Rgba};
use firered_data::{save::PcBox, IconDb, Mon};
use std::{collections::HashMap, sync::OnceLock};

#[cfg(test)]
#[path = "storage_group_move_component_tests.rs"]
mod component_tests;

const ICON_PALETTES: [&[u8]; 3] = [
    include_bytes!(
        "../../../../assets/recreation-storage-group-move/render-oracle/art/icon_palette_0.gbapal"
    ),
    include_bytes!(
        "../../../../assets/recreation-storage-group-move/render-oracle/art/icon_palette_1.gbapal"
    ),
    include_bytes!(
        "../../../../assets/recreation-storage-group-move/render-oracle/art/icon_palette_2.gbapal"
    ),
];
const STANDARD_PALETTE_3: &[u8] = include_bytes!(
    "../../../../assets/recreation-storage-group-move/render-oracle/art/standard_palette_3.gbapal"
);
const PALETTE_INDICES: &str = include_str!(
    "../../../../assets/recreation-storage-group-move/render-oracle/art/icon-palette-indices.json"
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroupInput {
    None,
    ChangeSelection,
    Single,
    Grab,
    Move,
    Place,
    Unable,
    Scroll(i8),
}

pub(crate) struct GroupMove {
    func: u8,
    state: u8,
    mode: u8,
    is_moved: bool,
    source_box: u8,
    from_column: u8,
    from_row: u8,
    to_column: u8,
    to_row: u8,
    cursor_column: u8,
    cursor_row: u8,
    min_column: u8,
    min_row: u8,
    columns: u8,
    rows: u8,
    bg0_x: u32,
    bg0_y: u32,
    bg_x: u16,
    bg_y: u16,
    bg_steps: u16,
    bg0_visible: bool,
    bg0_8bpp: bool,
    pixels: Vec<u8>,
    copied_pixels: Vec<u8>,
    tilemap: Vec<u16>,
    copied_tilemap: Vec<u16>,
    pending_pixels: bool,
    pending_map: bool,
    payload: Vec<Option<Mon>>,
    owns_payload: bool,
    occupied_payload: Vec<bool>,
    delayed_box: Option<usize>,
    delayed_mask: u32,
    normal_palette_restored: bool,
}

fn palette_word(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}
fn rgb5(value: u16) -> [u8; 3] {
    [
        ((value & 31) * 255 / 31) as u8,
        (((value >> 5) & 31) * 255 / 31) as u8,
        (((value >> 10) & 31) * 255 / 31) as u8,
    ]
}
fn pixel_index(x: usize, y: usize) -> usize {
    ((y / 8) * 20 + x / 8) * 64 + (y % 8) * 8 + x % 8
}
fn palette_index(mon: &Mon) -> usize {
    if mon.is_egg || mon.is_bad_egg {
        return 0;
    }
    static INDICES: OnceLock<HashMap<String, u8>> = OnceLock::new();
    usize::from(
        *INDICES
            .get_or_init(|| serde_json::from_str(PALETTE_INDICES).unwrap())
            .get(&mon.species)
            .unwrap_or(&0),
    )
}

impl GroupMove {
    pub(crate) fn new() -> Self {
        Self {
            func: 0,
            state: 0,
            mode: 0,
            is_moved: false,
            source_box: 0,
            from_column: 0,
            from_row: 0,
            to_column: 0,
            to_row: 0,
            cursor_column: 0,
            cursor_row: 0,
            min_column: 0,
            min_row: 0,
            columns: 0,
            rows: 0,
            bg0_x: 0,
            bg0_y: 0,
            bg_x: 0,
            bg_y: 0,
            bg_steps: 0,
            bg0_visible: true,
            bg0_8bpp: false,
            pixels: vec![0; 160 * 144],
            copied_pixels: vec![0; 160 * 144],
            tilemap: vec![0; 32 * 32],
            copied_tilemap: vec![0; 32 * 32],
            pending_pixels: false,
            pending_map: false,
            payload: Vec::new(),
            owns_payload: false,
            occupied_payload: Vec::new(),
            delayed_box: None,
            delayed_mask: 0,
            normal_palette_restored: true,
        }
    }
    pub(crate) fn begin_selection(&mut self) {
        self.mode = 1;
        self.set_function(0);
    }
    pub(crate) fn set_function(&mut self, id: u8) {
        self.func = id;
        self.state = 0;
    }
    pub(crate) fn function(&self) -> u8 {
        self.func
    }
    pub(crate) fn mode(&self) -> u8 {
        self.mode
    }
    pub(crate) fn is_mon_being_moved(&self) -> bool {
        self.is_moved
    }
    pub(crate) fn source_box(&self) -> u8 {
        self.source_box
    }
    pub(crate) fn owns_payload(&self) -> bool {
        self.owns_payload
    }
    pub(crate) fn payload(&self) -> &[Option<Mon>] {
        &self.payload
    }
    pub(crate) fn origin_position(&self) -> u8 {
        self.from_row * 6 + self.from_column
    }
    pub(crate) fn window_pixels(&self) -> &[u8] {
        &self.pixels
    }
    pub(crate) fn copied_window_pixels(&self) -> &[u8] {
        &self.copied_pixels
    }
    pub(crate) fn window_tilemap(&self) -> &[u16] {
        &self.tilemap
    }
    pub(crate) fn copied_window_tilemap(&self) -> &[u16] {
        &self.copied_tilemap
    }
    /// The device service owns copy readiness independently of the source
    /// IsDma3ManagerBusy wait. Live predecoded storage commits at this tail.
    /// The frozen C oracle also copies immediately, including its DMA3 wait
    /// diagnostic; its delayed readiness is not delayed VRAM arbitration.
    pub(crate) fn end_callback(&mut self, copy_ready: bool) {
        if copy_ready {
            if self.pending_pixels {
                self.copied_pixels.copy_from_slice(&self.pixels);
                self.pending_pixels = false;
            }
            if self.pending_map {
                self.copied_tilemap.copy_from_slice(&self.tilemap);
                self.pending_map = false;
            }
        }
    }
    pub(crate) fn suppress_box_icon(&self, boxid: usize, slot: usize) -> bool {
        self.delayed_box == Some(boxid) && slot < 30 && self.delayed_mask & (1 << slot) != 0
    }

    /// Complete source SelectingMultiple/MovingMultiple key priority. Source
    /// new/repeat/held channels are supplied by the shared ReadKeys owner.
    pub(crate) fn input_raw(
        &mut self,
        new: u16,
        repeated: u16,
        held: u16,
        lr_mode: bool,
        cursor: &mut Cursor,
        current_box: usize,
        display_has_species: bool,
        boxes: &[PcBox],
    ) -> GroupInput {
        const A: u16 = 1;
        const B: u16 = 2;
        const UP: u16 = 64;
        const DOWN: u16 = 128;
        const LEFT: u16 = 32;
        const RIGHT: u16 = 16;
        const L: u16 = 512;
        const R: u16 = 256;
        if self.mode == 1 {
            if held & A != 0 {
                let slot = cursor.slot();
                let destination = if repeated & UP != 0 {
                    if slot >= 6 {
                        Some(slot - 6)
                    } else {
                        None
                    }
                } else if repeated & DOWN != 0 {
                    if slot + 6 < 30 {
                        Some(slot + 6)
                    } else {
                        None
                    }
                } else if repeated & LEFT != 0 {
                    if slot % 6 != 0 {
                        Some(slot - 1)
                    } else {
                        None
                    }
                } else if repeated & RIGHT != 0 {
                    if (slot + 1) % 6 != 0 {
                        Some(slot + 1)
                    } else {
                        None
                    }
                } else {
                    return GroupInput::None;
                };
                if let Some(slot) = destination {
                    cursor.start_group_cell(slot);
                    GroupInput::ChangeSelection
                } else {
                    GroupInput::Unable
                }
            } else if self.origin_position() == cursor.slot() {
                self.mode = 0;
                cursor.set_group_mode(0);
                cursor.set_shadow_hidden(false);
                GroupInput::Single
            } else {
                self.is_moved = display_has_species;
                self.mode = 2;
                self.source_box = current_box as u8;
                cursor.set_group_mode(2);
                GroupInput::Grab
            }
        } else if self.mode == 2 {
            let direction = if repeated & UP != 0 {
                Some(0)
            } else if repeated & DOWN != 0 {
                Some(1)
            } else if repeated & LEFT != 0 {
                Some(2)
            } else if repeated & RIGHT != 0 {
                Some(3)
            } else {
                None
            };
            if let Some(direction) = direction {
                if self.try_move(direction) {
                    let slot = cursor.slot();
                    let destination = match direction {
                        // Original SetCursorPosition takes u8 after integer
                        // promotion. Its independent matrix can seed cursor
                        // and rectangle inconsistently; preserve conversion
                        // modulo256 rather than panic or clamp that context.
                        0 => slot.wrapping_sub(6),
                        1 => slot.wrapping_add(6),
                        2 => slot.wrapping_sub(1),
                        _ => slot.wrapping_add(1),
                    };
                    cursor.start_group_cell(destination);
                    GroupInput::Move
                } else {
                    match direction {
                        2 => GroupInput::Scroll(-1),
                        3 => GroupInput::Scroll(1),
                        _ => GroupInput::Unable,
                    }
                }
            } else if new & A != 0 {
                if self.can_place(current_box, boxes) {
                    self.is_moved = false;
                    self.mode = 0;
                    cursor.set_group_mode(0);
                    GroupInput::Place
                } else {
                    GroupInput::Unable
                }
            } else if new & B != 0 {
                GroupInput::Unable
            } else if lr_mode && held & L != 0 {
                GroupInput::Scroll(-1)
            } else if lr_mode && held & R != 0 {
                GroupInput::Scroll(1)
            } else {
                GroupInput::None
            }
        } else {
            GroupInput::None
        }
    }
    fn try_move(&mut self, direction: u8) -> bool {
        match direction {
            0 => {
                if self.min_row == 0 {
                    return false;
                }
                self.min_row -= 1;
                self.init_bg(0, 1024, 6);
            }
            1 => {
                if self.min_row + self.rows >= 5 {
                    return false;
                }
                self.min_row += 1;
                self.init_bg(0, (-1024i16) as u16, 6);
            }
            2 => {
                if self.min_column == 0 {
                    return false;
                }
                self.min_column -= 1;
                self.init_bg(1024, 0, 6);
            }
            3 => {
                if self.min_column + self.columns > 5 {
                    return false;
                }
                self.min_column += 1;
                self.init_bg((-1024i16) as u16, 0, 6);
            }
            _ => {}
        }
        true
    }
    fn init_bg(&mut self, x: u16, y: u16, steps: u16) {
        self.bg_x = x;
        self.bg_y = y;
        self.bg_steps = steps;
    }
    fn update_bg(&mut self) -> u16 {
        if self.bg_steps != 0 {
            // Source InitBg arguments are u16, while ChangeBgX/Y own plain
            // u32. Negative motion therefore adds64512 before hardwarewrap.
            self.bg0_x = self.bg0_x.wrapping_add(u32::from(self.bg_x));
            self.bg0_y = self.bg0_y.wrapping_add(u32::from(self.bg_y));
            self.bg_steps -= 1;
        }
        self.bg_steps
    }
    fn hand_down(y: &mut i16) -> bool {
        if *y == 8 {
            false
        } else {
            *y += 1;
            true
        }
    }
    fn hand_up(y: &mut i16) -> bool {
        if *y == 0 {
            false
        } else {
            *y -= 1;
            true
        }
    }

    pub(crate) fn run_function(
        &mut self,
        cursor: &mut Cursor,
        hand_y2: &mut i16,
        current_box: usize,
        boxes: &mut [PcBox],
        dma_busy: bool,
    ) -> bool {
        match self.func {
            0 => match self.state {
                0 => {
                    self.bg0_visible = false;
                    self.normal_palette_restored = false;
                    self.state += 1;
                }
                1 => {
                    self.from_column = cursor.slot() % 6;
                    self.from_row = cursor.slot() / 6;
                    self.to_column = self.from_column;
                    self.to_row = self.from_row;
                    self.bg0_x = (-1024i32) as u32;
                    self.bg0_y = (-1024i32) as u32;
                    self.pixels.fill(0);
                    self.set_icon(self.from_column, self.from_row, current_box, boxes);
                    self.tilemap.fill(0);
                    for row in 0..18usize {
                        for column in 0..20usize {
                            self.tilemap[(row + 3) * 32 + column + 10] =
                                0x900a + (row * 20 + column) as u16;
                        }
                    }
                    self.pending_pixels = true;
                    self.pending_map = true;
                    self.bg0_8bpp = true;
                    cursor.set_animation(2);
                    self.state += 1;
                }
                2 => {
                    if !dma_busy {
                        self.bg0_visible = true;
                        return false;
                    }
                }
                _ => {}
            },
            1 => match self.state {
                0 => {
                    self.bg0_visible = false;
                    self.state += 1;
                }
                1 => {
                    self.reset_bg();
                    cursor.set_animation(0);
                    self.state += 1;
                }
                2 => {
                    if !dma_busy {
                        cursor.finish_group_priority();
                        self.normal_palette_restored = true;
                        self.bg0_visible = true;
                        return false;
                    }
                }
                _ => {}
            },
            2 => match self.state {
                0 => {
                    if !cursor.tick_movement() {
                        self.cursor_column = cursor.slot() % 6;
                        self.cursor_row = cursor.slot() / 6;
                        self.update_selected_icons(current_box, boxes);
                        self.to_column = self.cursor_column;
                        self.to_row = self.cursor_row;
                        self.pending_pixels = true;
                        self.state += 1;
                    }
                }
                1 => return dma_busy,
                _ => {}
            },
            3 => match self.state {
                0 => {
                    self.grab(current_box, boxes);
                    self.state += 1;
                }
                1 => {
                    if !Self::hand_down(hand_y2) {
                        cursor.set_animation(3);
                        self.init_bg(0, 256, 8);
                        self.state += 1;
                    }
                }
                2 => {
                    let bg = self.update_bg();
                    let hand = Self::hand_up(hand_y2);
                    if bg == 0 && !hand {
                        return false;
                    }
                }
                _ => {}
            },
            4 => {
                let moving_cursor = cursor.tick_movement();
                let moving_bg = self.update_bg();
                return moving_cursor || moving_bg != 0;
            }
            5 => match self.state {
                0 => {
                    self.place(current_box, boxes);
                    self.init_bg(0, (-256i16) as u16, 8);
                    self.state += 1;
                }
                1 => {
                    // Deliberate C && short circuit: BG lowering does not run
                    // during the eight hand-down callbacks.
                    if !Self::hand_down(hand_y2) && self.update_bg() == 0 {
                        self.delayed_mask = 0;
                        self.delayed_box = None;
                        cursor.set_animation(2);
                        self.bg0_visible = false;
                        self.state += 1;
                    }
                }
                2 => {
                    if !Self::hand_up(hand_y2) {
                        cursor.set_animation(0);
                        self.reset_bg();
                        self.state += 1;
                    }
                }
                3 => {
                    if !dma_busy {
                        self.normal_palette_restored = true;
                        cursor.finish_group_priority();
                        self.bg0_visible = true;
                        return false;
                    }
                }
                _ => {}
            },
            _ => return false,
        }
        true
    }
    fn reset_bg(&mut self) {
        self.bg0_x = 0;
        self.bg0_y = 0;
        self.bg0_8bpp = false;
        self.tilemap.fill(0);
        self.pending_map = true;
    }
    fn grab(&mut self, current_box: usize, boxes: &mut [PcBox]) {
        self.min_column = self.from_column.min(self.to_column);
        self.min_row = self.from_row.min(self.to_row);
        self.columns = self.from_column.abs_diff(self.to_column) + 1;
        self.rows = self.from_row.abs_diff(self.to_row) + 1;
        self.payload.clear();
        self.occupied_payload.clear();
        for row in self.min_row..self.min_row + self.rows {
            for column in self.min_column..self.min_column + self.columns {
                let mon = boxes[current_box].remove_slot(usize::from(row * 6 + column));
                self.occupied_payload.push(mon.is_some());
                self.payload.push(mon);
            }
        }
        self.owns_payload = true;
    }
    fn can_place(&self, current_box: usize, boxes: &[PcBox]) -> bool {
        let mut index = 0;
        for row in self.min_row..self.min_row + self.rows {
            for column in self.min_column..self.min_column + self.columns {
                if self.occupied_payload.get(index) == Some(&true)
                    && boxes[current_box]
                        .get_slot(usize::from(row * 6 + column))
                        .is_some()
                {
                    return false;
                }
                index += 1;
            }
        }
        true
    }
    fn place(&mut self, current_box: usize, boxes: &mut [PcBox]) {
        self.delayed_box = Some(current_box);
        self.delayed_mask = 0;
        let mut index = 0;
        for row in self.min_row..self.min_row + self.rows {
            for column in self.min_column..self.min_column + self.columns {
                let slot = usize::from(row * 6 + column);
                if let Some(mon) = self.payload[index].take() {
                    boxes[current_box]
                        .insert_slot(slot, mon)
                        .expect("source CanPlaceSelection checked occupied target");
                    self.delayed_mask |= 1 << slot;
                }
                index += 1;
            }
        }
        self.owns_payload = false;
    }
    fn update_selected_icons(&mut self, current_box: usize, boxes: &[PcBox]) {
        let column_change = i16::from(self.from_column.abs_diff(self.cursor_column))
            - i16::from(self.from_column.abs_diff(self.to_column));
        let row_change = i16::from(self.from_row.abs_diff(self.cursor_row))
            - i16::from(self.from_row.abs_diff(self.to_row));
        if column_change > 0 {
            self.column(
                self.cursor_column,
                self.from_row,
                self.to_row,
                false,
                current_box,
                boxes,
            );
        }
        if column_change < 0 {
            self.column(
                self.to_column,
                self.from_row,
                self.to_row,
                true,
                current_box,
                boxes,
            );
            self.column(
                self.cursor_column,
                self.from_row,
                self.to_row,
                false,
                current_box,
                boxes,
            );
        }
        if row_change > 0 {
            self.row(
                self.cursor_row,
                self.from_column,
                self.to_column,
                false,
                current_box,
                boxes,
            );
        }
        if row_change < 0 {
            self.row(
                self.to_row,
                self.from_column,
                self.to_column,
                true,
                current_box,
                boxes,
            );
            self.row(
                self.cursor_row,
                self.from_column,
                self.to_column,
                false,
                current_box,
                boxes,
            );
        }
    }
    fn column(
        &mut self,
        column: u8,
        from: u8,
        to: u8,
        clear: bool,
        current_box: usize,
        boxes: &[PcBox],
    ) {
        for row in from.min(to)..=from.max(to) {
            if clear {
                self.clear_icon(column, row, current_box, boxes);
            } else {
                self.set_icon(column, row, current_box, boxes);
            }
        }
    }
    fn row(&mut self, row: u8, from: u8, to: u8, clear: bool, current_box: usize, boxes: &[PcBox]) {
        for column in from.min(to)..=from.max(to) {
            if clear {
                self.clear_icon(column, row, current_box, boxes);
            } else {
                self.set_icon(column, row, current_box, boxes);
            }
        }
    }
    fn set_icon(&mut self, column: u8, row: u8, current_box: usize, boxes: &[PcBox]) {
        let Some(mon) = boxes[current_box].get_slot(usize::from(row * 6 + column)) else {
            return;
        };
        let image = if mon.is_egg || mon.is_bad_egg {
            IconDb::egg_icon()
        } else {
            IconDb::shared().icon_for(&mon.species, mon.personality)
        };
        let Some(image) = image else {
            return;
        };
        let palette = palette_index(mon);
        assert!(palette < 3);
        let colors: Vec<_> = (0..16)
            .map(|index| rgb5(palette_word(ICON_PALETTES[palette], index)))
            .collect();
        for y in 0..32usize {
            for x in 0..32usize {
                let at = (y * 32 + x) * 4;
                if image[at + 3] == 0 {
                    continue;
                }
                let rgb = [image[at], image[at + 1], image[at + 2]];
                let index = colors
                    .iter()
                    .position(|color| *color == rgb)
                    .expect("source firstframe RGB must match actual original palette exactly");
                assert_ne!(index, 0, "source transparent index is skipped");
                self.pixels[pixel_index(usize::from(column) * 24 + x, usize::from(row) * 24 + y)] =
                    (palette as u8 + 8) * 16 + index as u8;
            }
        }
    }
    fn clear_icon(&mut self, column: u8, row: u8, current_box: usize, boxes: &[PcBox]) {
        if boxes[current_box]
            .get_slot(usize::from(row * 6 + column))
            .is_none()
        {
            return;
        }
        for y in 0..32usize {
            for x in 0..32usize {
                self.pixels[pixel_index(usize::from(column) * 24 + x, usize::from(row) * 24 + y)] =
                    0;
            }
        }
    }
    pub(crate) fn draw_bg0(&self, fb: &mut FrameBuffer) {
        if !self.bg0_visible || !self.bg0_8bpp {
            return;
        }
        let hofs = (self.bg0_x >> 8) as usize & 255;
        let vofs = (self.bg0_y >> 8) as usize & 255;
        for y in 0..160usize {
            for x in 0..240usize {
                let wx = (x + hofs) & 255;
                let wy = (y + vofs) & 255;
                let entry = self.copied_tilemap[(wy / 8) * 32 + wx / 8];
                let tile = usize::from(entry & 0x3ff);
                // The original window's LoadBgTiles address is baseBlock10
                // times64, not the four-bit times32 offset. Unallocated
                // zero tiles are transparent in this isolated group plane.
                if !(10..370).contains(&tile) {
                    continue;
                }
                let tx = if entry & 0x400 != 0 {
                    7 - wx % 8
                } else {
                    wx % 8
                };
                let ty = if entry & 0x800 != 0 {
                    7 - wy % 8
                } else {
                    wy % 8
                };
                let index = self.copied_pixels[(tile - 10) * 64 + ty * 8 + tx];
                if index == 0 {
                    continue;
                }
                let palette = usize::from(index / 16) - 8;
                assert!(palette < 3);
                let word = palette_word(ICON_PALETTES[palette], usize::from(index % 16));
                let mut blended = 0u16;
                for shift in [0, 5, 10] {
                    let c = (word >> shift) & 31;
                    blended |= (c + ((31 - c) * 8 >> 4)) << shift;
                }
                let rgb = rgb5(blended);
                fb.set_pixel(x as u32, y as u32, Rgba::rgb(rgb[0], rgb[1], rgb[2]));
            }
        }
    }
    pub(crate) fn debug(&self) -> serde_json::Value {
        let owned = self
            .payload
            .iter()
            .enumerate()
            .fold(0u32, |mask, (i, mon)| {
                if self.owns_payload && mon.is_some() {
                    mask | (1 << i)
                } else {
                    mask
                }
            });
        serde_json::json!({"mode":self.mode,"is_mon_being_moved":self.is_moved,"source_box":self.source_box,
            "function":self.func,"state":self.state,"from":[self.from_column,self.from_row],"to":[self.to_column,self.to_row],
            "min":[self.min_column,self.min_row],"size":[self.columns,self.rows],"bg0_x":self.bg0_x,"bg0_y":self.bg0_y,
            "bg_x":self.bg_x,"bg_y":self.bg_y,"bg_steps":self.bg_steps,"bg0_visible":self.bg0_visible,"bg0_8bpp":self.bg0_8bpp,
            "owns_payload":self.owns_payload,"owned_mask":owned,"delayed_box":self.delayed_box,"delayed_icon_mask":self.delayed_mask,
            "pending_pixels":self.pending_pixels,"pending_map":self.pending_map,
            "standard_palette13_restored":self.normal_palette_restored,
            "standard_palette13_rgb555":(0..16).map(|i|palette_word(STANDARD_PALETTE_3,i)).collect::<Vec<_>>()})
    }
}
