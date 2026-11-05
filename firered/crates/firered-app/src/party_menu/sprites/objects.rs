//! Party objects use the existing native sprite allocator, OBJ memory and OAM.
//! Icon callbacks own their frame requests; all other sprites use AnimateSprite.
use crate::battle_sendout::{ObjPalettes, ObjPool, ObjSlot};
use dotzuki_engine::render::FrameBuffer;
use firered_data::{
    party_menu::{objects as assets, Layout},
    sprite_anims::AnimCmd,
    IconDb, ItemDb, Mon,
};

pub(super) struct Objects {
    pub(super) pool: Box<ObjPool>,
    pub(super) palettes: ObjPalettes,
    ids: [[u8; 4]; 6], // icon, held item, ball, status, in actual creation order
    cancel: u8,
}

fn program(tile: u16, duration: u8) -> Vec<AnimCmd> {
    vec![AnimCmd::frame(tile as i16, duration), AnimCmd::End]
}

impl Objects {
    pub(super) fn new(layout: Layout, party: &[&Mon], icons: &IconDb, items: &ItemDb) -> Self {
        let mut pool = Box::<ObjPool>::default();
        // ShowPartyMenu loads these sheets before allocating any mon images.
        let starts = ["held", "ball", "small_ball", "status"]
            .map(|name| pool.load_sheet(assets::sheet(name).unwrap().tiles).unwrap());
        let mut palettes = ObjPalettes::default();
        for bank in 0..6 {
            palettes.load(256 + usize::from(bank) * 16, &assets::palette(bank));
        }
        let mut ids = [[64; 4]; 6];
        for (slot, &mon) in party.iter().take(6).enumerate() {
            let (old_x, old_y) = layout.window_origin(slot);
            let (x, y) = crate::studio_ui::party_menu()
                .map(|s| s.origin(layout, slot))
                .unwrap_or((old_x, old_y));
            let mut coords = layout.sprite_coords(slot);
            for pair in coords.chunks_exact_mut(2) {
                pair[0] += x - old_x;
                pair[1] += y - old_y;
            }
            let species = mon.species_or_egg();
            if !species.is_empty() && species != "NONE" {
                let (frames, palette) =
                    icon_graphics(icons, species, mon.personality, slot, &mut palettes);
                let mut sprite = ObjSlot::new(32, 32, coords[0] as i16, coords[1] as i16, 4);
                sprite.priority = 1;
                sprite.palette = palette;
                sprite.using_sheet = false;
                sprite.frame_bytes = 512;
                sprite.frames = frames;
                sprite.image_paused = true;
                ids[slot][0] = pool.create(sprite);
                assert_ne!(ids[slot][0], 64);
                pool.request_frame_copy(ids[slot][0], 0);
            }
            let species = mon.species_data();
            if species.is_empty() || species == "NONE" {
                continue;
            }
            let held = mon
                .held_item
                .as_deref()
                .filter(|&name| name != "NONE" && !name.is_empty());
            let mail = held
                .and_then(|name| items.index_of(name))
                .is_some_and(|id| {
                    u16::try_from(id).is_ok_and(firered_data::native_mail::item_is_mail)
                });
            ids[slot][1] = create(
                &mut pool,
                (8, 8),
                (coords[2], coords[3]),
                starts[0],
                0,
                0,
                1,
                u16::from(mail),
                1,
                held.is_none(),
            );
            ids[slot][2] = create(
                &mut pool,
                (32, 32),
                (coords[6], coords[7]),
                starts[1],
                1,
                8,
                1,
                0,
                0,
                false,
            );
            let status = super::super::party_status_frame(mon);
            ids[slot][3] = create(
                &mut pool,
                (32, 8),
                (coords[4], coords[5]),
                starts[3],
                2,
                0,
                1,
                status.unwrap_or(0) as u16 * 4,
                0,
                status.is_none(),
            );
        }
        let cancel = create(
            &mut pool,
            (32, 32),
            (198, 148),
            starts[1],
            1,
            8,
            2,
            0,
            0,
            false,
        );
        palettes.vblank_transfer();
        Self {
            pool,
            palettes,
            ids,
            cancel,
        }
    }

    pub(super) fn select(&mut self, slot: Option<usize>, selected: bool) {
        let id = slot.map_or(self.cancel, |slot| self.ids[slot][2]);
        if id != 64 {
            self.pool
                .slot_mut(id)
                .start_image(program(if selected { 16 } else { 0 }, 0));
        }
    }

    pub(super) fn icon_x(&self, slot: usize) -> i16 {
        self.pool.slot(self.ids[slot][0]).x
    }

    pub(super) fn icon(&mut self, slot: usize, frame: Option<u8>, x2: i16, y2: i16) {
        let id = self.ids[slot][0];
        if id == 64 {
            return;
        }
        let sprite = self.pool.slot_mut(id);
        sprite.x2 = x2;
        sprite.y2 = y2;
        if let Some(frame) = frame {
            self.pool.request_frame_copy(id, usize::from(frame));
        }
    }

    pub(super) fn icon_slot(&self, id: u8) -> Option<usize> {
        self.ids.iter().position(|row| row[0] == id)
    }

    pub(super) fn animate_one(&mut self, id: u8) {
        self.pool.animate_one(id);
    }

    pub(super) fn build_oam(&mut self) {
        self.pool.build_oam_buffer();
    }

    pub(super) fn vblank(&mut self) {
        self.pool.vblank();
        self.palettes.vblank_transfer();
    }
    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        self.pool.draw(fb, &self.palettes);
    }

    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({
            "ids": self.ids, "cancel": self.cancel,
            "cpu": self.pool.slots.iter().take(64).filter(|s|s.in_use).map(|s|
                [s.x, s.y, s.width as i16, s.height as i16, s.tile_num as i16,
                 s.palette as i16, s.priority as i16, s.subpriority as i16, i16::from(s.invisible)]
            ).collect::<Vec<_>>(),
            "oam": self.pool.published_oam.iter().map(|o|
                [i32::from(o.sprite), i32::from(o.x), i32::from(o.y), i32::from(o.tile), i32::from(o.palette), i32::from(o.priority)]
            ).collect::<Vec<_>>()
        })
    }
}

fn create(
    pool: &mut ObjPool,
    (width, height): (u8, u8),
    (x, y): (i32, i32),
    start: u16,
    palette: u8,
    subpriority: u8,
    priority: u8,
    image: u16,
    duration: u8,
    invisible: bool,
) -> u8 {
    let mut sprite = ObjSlot::new(width, height, x as i16, y as i16, subpriority);
    sprite.priority = priority;
    sprite.palette = palette;
    sprite.sheet_start = start;
    sprite.tile_num = start;
    sprite.image_program = program(image, duration);
    sprite.invisible = invisible;
    let id = pool.create(sprite);
    assert_ne!(id, 64, "party sprite allocation");
    id
}

fn icon_graphics(
    icons: &IconDb,
    species: &str,
    pid: u32,
    slot: usize,
    palettes: &mut ObjPalettes,
) -> (Vec<Vec<u8>>, u8) {
    if (0..2).all(|frame| icons.icon_override_frame(species, frame).is_none()) {
        if let Some(image) = assets::icon(icons.graphics_source(species), pid, true) {
            return (
                image.tiles.chunks_exact(512).map(<[u8]>::to_vec).collect(),
                image.palette,
            );
        }
    }
    // Studio overrides use the same native memory. Slots 6..8 remain reserved
    // by LoadMonIconPalettes; an authored member uses its own bank at 9..14.
    let bank = 9 + slot as u8;
    let mut palette = vec![0u16];
    let frames = (0..2)
        .map(|frame| {
            let mut tiles = vec![0u8; 512];
            if let Some(rgba) = icons.icon_frame_for(species, pid, frame, true) {
                assert_eq!(rgba.len(), 32 * 32 * 4);
                for (pixel, color) in rgba.chunks_exact(4).enumerate() {
                    if color[3] == 0 {
                        continue;
                    }
                    let word = u16::from(color[0] >> 3)
                        | u16::from(color[1] >> 3) << 5
                        | u16::from(color[2] >> 3) << 10;
                    let index = palette[1..]
                        .iter()
                        .position(|&p| p == word)
                        .map(|i| i + 1)
                        .unwrap_or_else(|| {
                            assert!(palette.len() < 16, "authored icon palette");
                            palette.push(word);
                            palette.len() - 1
                        });
                    let (x, y) = (pixel % 32, pixel / 32);
                    tiles[(y / 8 * 4 + x / 8) * 32 + y % 8 * 4 + x % 8 / 2] |=
                        (index as u8) << (x % 2 * 4);
                }
            }
            tiles
        })
        .collect();
    palette.resize(16, 0);
    palettes.load(256 + usize::from(bank) * 16, &palette);
    (frames, bank)
}
