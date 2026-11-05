//! script_menu.c picture tasks, loaded resources and field publication.
//! Task state belongs to the shared priority list; sprites use the field's
//! shared 64 slots. Drawing only reads the last published buffers. The field
//! renderer still projects windows/OBJ from host buffers, not raw ARM VRAM.

use super::*;
use crate::field_tasks::Function;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Mon,
    Fossil,
}

impl Kind {
    fn function(self) -> Function {
        match self {
            Self::Mon => Function::ScriptShowMonPic,
            Self::Fossil => Function::WaitMuseumFossilPic,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Mon => 0,
            Self::Fossil => 1,
        }
    }
}

#[derive(Clone)]
struct Sprite {
    id: u8,
    center: (i32, i32),
    pixels: Arc<[u8]>,
}

#[derive(Clone)]
struct Window {
    description: (String, i32, i32),
    origin: (i32, i32),
    pixels: Arc<[Rgba]>,
}

#[derive(Default)]
struct Picture {
    sprite: Option<Sprite>,
    window: Option<Window>,
    // BuildOamBuffer and ScheduleBgCopyTilemapToVram are separate sources.
    // Some(None) queues removal while None means no new publication.
    oam_pending: Option<Option<Sprite>>,
    map_pending: Option<Option<Window>>,
    visible_sprite: Option<Sprite>,
    visible_window: Option<Window>,
}

#[derive(Default)]
pub(super) struct FieldPictures {
    pictures: [Picture; 2],
    #[cfg(test)]
    events: Vec<&'static str>,
}

impl FieldPictures {
    #[cfg(test)]
    pub(super) fn mon(&self) -> Option<&(String, i32, i32)> {
        self.pictures[0].window.as_ref().map(|w| &w.description)
    }

    #[cfg(test)]
    pub(super) fn visible_mon(&self) -> Option<&(String, i32, i32)> {
        self.pictures[0].visible_sprite.as_ref()?;
        self.pictures[0]
            .visible_window
            .as_ref()
            .map(|w| &w.description)
    }

    #[cfg(test)]
    pub(super) fn fossil(&self) -> Option<(&str, i32, i32)> {
        self.pictures[1]
            .window
            .as_ref()
            .map(|w| (w.description.0.as_str(), w.description.1, w.description.2))
    }

    pub(super) fn build_oam(&mut self) {
        for pic in &mut self.pictures {
            pic.oam_pending = Some(pic.sprite.clone());
        }
    }

    pub(super) fn vblank(&mut self) {
        for pic in &mut self.pictures {
            if let Some(oam) = pic.oam_pending.take() {
                pic.visible_sprite = oam;
            }
            if let Some(map) = pic.map_pending.take() {
                pic.visible_window = map;
            }
        }
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        // BG windows first, then priority0 OBJ. Lower sprite IDs win ties.
        for pic in &self.pictures {
            if let Some(window) = &pic.visible_window {
                for (i, color) in window.pixels.iter().enumerate() {
                    let x = window.origin.0 + (i % 80) as i32;
                    let y = window.origin.1 + (i / 80) as i32;
                    if color.a != 0 && (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
                        fb.set_pixel(x as u32, y as u32, *color);
                    }
                }
            }
        }
        let mut sprites = self.pictures.each_ref().map(|p| p.visible_sprite.as_ref());
        if sprites[0].zip(sprites[1]).is_some_and(|(a, b)| a.id < b.id) {
            sprites.swap(0, 1);
        }
        for sprite in sprites.into_iter().flatten() {
            blit_hatch_mon(fb, &sprite.pixels, sprite.center.0, sprite.center.1, 256);
        }
    }
}

impl FireRedGame {
    pub(super) fn field_picture_task(&self, kind: Kind) -> Option<u8> {
        self.native_field_tasks
            .pool
            .slots
            .iter()
            .position(|t| t.active && t.function == kind.function())
            .map(|i| i as u8)
    }

    /// ScriptMenu_ShowPokemonPic is silent. ScrCmd_showmonpic owns the cry
    /// even when this service returns FALSE for an already open picture.
    pub(super) fn show_field_mon_picture(&mut self, species: String, x: u8, y: u8) -> bool {
        if self.quest_log_avoid_display() {
            return true;
        }
        if self.field_picture_task(Kind::Mon).is_some() {
            return false;
        }
        // CreateMonSprite_PicBox uses otId=0, personality=0x8000, front=TRUE.
        let Some(pixels) = self
            .pokedex
            .preview_icons_ref()
            .unwrap_or(&self.icons)
            .front_for(&species, 0x8000)
            .map(|p| Arc::from(p.as_ref()))
        else {
            self.script_field_runtime_fault(format!("missing picture sprite for {species}"));
            return false;
        };
        self.create_field_picture(Kind::Mon, species, u16::from(x), u16::from(y), pixels)
    }

    pub(super) fn open_museum_fossil_picture(&mut self) -> bool {
        if self.quest_log_avoid_display() {
            return true;
        }
        if self.field_picture_task(Kind::Fossil).is_some() {
            return false;
        }
        let species = self.species_token("VAR_0x8004");
        let (tiles, palette) = match species.as_str() {
            "AERODACTYL" => (firered_data::script_menu_gen::AERODACTYL_FOSSIL_TILES, 0),
            "KABUTOPS" => (firered_data::script_menu_gen::KABUTOPS_FOSSIL_TILES, 1),
            _ => return false,
        };
        let palette = &firered_data::script_menu_gen::FOSSIL_PALETTES[palette];
        // Imported fossils are linear nibble images (high nibble first).
        let mut pixels = Vec::with_capacity(64 * 64 * 4);
        for &byte in tiles {
            for color in [byte >> 4, byte & 15] {
                pixels.extend_from_slice(&palette[usize::from(color)]);
                pixels.push(if color == 0 { 0 } else { 255 });
            }
        }
        self.create_field_picture(
            Kind::Fossil,
            species,
            self.vars.get("VAR_0x8005"),
            self.vars.get("VAR_0x8006"),
            pixels.into(),
        )
    }

    fn create_field_picture(
        &mut self,
        kind: Kind,
        species: String,
        x: u16,
        y: u16,
        pixels: Arc<[u8]>,
    ) -> bool {
        // Native callers assume allocation succeeds; do not corrupt another
        // live task or sprite on an exhausted pool in the host implementation.
        if self.native_field_tasks.pool.slots.iter().all(|t| t.active) {
            self.script_field_runtime_fault("picture task pool exhausted".into());
            return false;
        }
        let Some(id) = self.allocate_field_sprite(FieldSpriteOwner::Picture(kind), false) else {
            self.script_field_runtime_fault("picture sprite pool exhausted".into());
            return false;
        };
        #[cfg(test)]
        self.field_pictures.events.push("S+");
        let task = self.native_field_tasks.pool.create(kind.function(), 80);
        #[cfg(test)]
        self.field_pictures.events.push("T+");
        let data = &mut self.native_field_tasks.pool.slots[usize::from(task)].data;
        if kind == Kind::Mon {
            data[1] = self.pokedex.native_species_id(&species).unwrap_or(0) as i16;
        }
        data[2] = i16::from(id);
        // Window identity is its owned buffer, not a second global native
        // window registry. Other field menus still use the host projection.
        let mut frame = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(80, 80),
            Rgba::new(0, 0, 0, 0),
        );
        let saved_frame = crate::battle::user_frame_type();
        crate::battle::set_user_frame_type(self.frame_type);
        crate::battle::draw_user_window(&mut frame, 8, 8, 64, 64);
        crate::battle::set_user_frame_type(saved_frame);
        let window = Window {
            description: (species, i32::from(x), i32::from(y)),
            origin: (
                i32::from((x as u8).wrapping_add(1)) * 8 - 8,
                i32::from((y as u8).wrapping_add(1)) * 8 - 8,
            ),
            pixels: (0..80)
                .flat_map(|y| (0..80).map(move |x| (x, y)))
                .map(|(x, y)| frame.get_pixel(x, y).unwrap())
                .collect::<Vec<_>>()
                .into(),
        };
        let pic = &mut self.field_pictures.pictures[kind.index()];
        pic.sprite = Some(Sprite {
            id,
            pixels,
            center: (
                i32::from(x.wrapping_mul(8).wrapping_add(40) as i16),
                i32::from(y.wrapping_mul(8).wrapping_add(40) as i16),
            ),
        });
        pic.window = Some(window.clone());
        pic.map_pending = Some(Some(window));
        #[cfg(test)]
        self.field_pictures.events.push("W+");
        true
    }

    /// HidePokemonPic/CloseMuseumFossilPic increment, rather than assign,
    /// tState. An early or repeated hide retains the source's behavior.
    pub(super) fn hide_field_picture(&mut self, kind: Kind) -> bool {
        let Some(id) = self.field_picture_task(kind) else {
            return false;
        };
        let state = &mut self.native_field_tasks.pool.slots[usize::from(id)].data[0];
        *state = state.wrapping_add(1);
        true
    }

    pub(super) fn run_field_picture_task(&mut self, id: u8, kind: Kind) {
        match self.native_field_tasks.pool.slots[usize::from(id)].data[0] {
            0 => self.native_field_tasks.pool.slots[usize::from(id)].data[0] = 1,
            2 => {
                self.free_field_picture_sprite(kind);
                self.native_field_tasks.pool.slots[usize::from(id)].data[0] = 3;
            }
            3 => {
                self.remove_field_picture_window(kind);
                self.native_field_tasks.pool.destroy(id);
                #[cfg(test)]
                self.field_pictures.events.push("T-");
            }
            _ => {}
        }
    }

    fn free_field_picture_sprite(&mut self, kind: Kind) {
        if let Some(sprite) = self.field_pictures.pictures[kind.index()].sprite.take() {
            let slot = &mut self.field_sprite_slots[usize::from(sprite.id)];
            if *slot == Some(FieldSpriteOwner::Picture(kind)) {
                *slot = None;
            }
            #[cfg(test)]
            self.field_pictures.events.push("S-");
        }
    }

    fn remove_field_picture_window(&mut self, kind: Kind) {
        let pic = &mut self.field_pictures.pictures[kind.index()];
        pic.window = None;
        pic.map_pending = Some(None);
        #[cfg(test)]
        self.field_pictures.events.push("W-");
    }

    /// PicboxCancel only owns the normal mon task; a museum fossil is a
    /// distinct task and is not cancelled by this special.
    pub(super) fn cancel_field_mon_picture(&mut self) {
        let Some(id) = self.field_picture_task(Kind::Mon) else {
            return;
        };
        let state = self.native_field_tasks.pool.slots[usize::from(id)].data[0];
        if (0..=2).contains(&state) {
            self.free_field_picture_sprite(Kind::Mon);
        }
        if (0..=3).contains(&state) {
            self.remove_field_picture_window(Kind::Mon);
            self.native_field_tasks.pool.destroy(id);
            #[cfg(test)]
            self.field_pictures.events.push("T-");
        }
    }

    pub(super) fn abort_field_picture_display(&mut self) {
        for kind in [Kind::Mon, Kind::Fossil] {
            if self
                .field_picture_task(kind)
                .is_some_and(|id| self.native_field_tasks.pool.slots[usize::from(id)].data[0] < 2)
            {
                self.free_field_picture_sprite(kind);
            }
        }
    }

    pub(super) fn reset_field_picture_windows(&mut self) {
        self.reset_field_picture_sprites();
        self.field_pictures = FieldPictures::default();
    }

    pub(super) fn reset_field_picture_sprites(&mut self) {
        for kind in [Kind::Mon, Kind::Fossil] {
            self.free_field_picture_sprite(kind);
        }
    }
}

#[cfg(test)]
#[path = "field_picture_tests.rs"]
mod tests;
