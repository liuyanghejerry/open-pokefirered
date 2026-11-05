//! party_menu.c's icon callbacks and pokemon_icon.c's private animation
//! interpreter. These animations are paused in sprite.c: UpdateMonIconFrame
//! owns their counter, including the separate JUMP callback. Cursor changes
//! change callbacks/offsets, never the image command or its remaining delay.
use firered_data::{
    battle::{hp_bar_level, HpBarLevel},
    party_menu::Layout,
    Mon,
};

mod objects;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct IconView {
    pub species: std::sync::Arc<str>,
    pub personality: u32,
    pub x2: i16,
    pub y2: i16,
    pub frame: u8,
}

pub(crate) type Snapshot = [Option<IconView>; 6];

#[derive(Clone, Debug)]
struct Icon {
    x: i16,
    view: IconView,
    selected: bool,
    animation: u8,
    command: u8,
    delay: u8,
    copy: Option<u8>,
}

impl Icon {
    fn new(x: i16, mon: &Mon, selected: bool) -> Self {
        let mut icon = Self {
            x,
            view: IconView {
                species: mon.species_or_egg().into(),
                personality: mon.personality,
                x2: 0,
                y2: 0,
                frame: 0,
            },
            selected: false,
            animation: 0,
            command: 0,
            delay: 0,
            copy: None,
        };
        // CreateMonIcon requests frame zero immediately, then UpdateHPBar
        // resets the animation fields without cancelling that copy request.
        icon.update_frame();
        icon.animation = match hp_bar_level(mon.hp, mon.max_hp) {
            HpBarLevel::Full => 0,
            HpBarLevel::Green => 1,
            HpBarLevel::Yellow => 2,
            HpBarLevel::Red => 3,
            HpBarLevel::Empty => 4,
        };
        icon.command = 0;
        icon.delay = 0;
        icon.select(selected);
        icon
    }

    fn select(&mut self, selected: bool) {
        self.selected = selected;
        (self.view.x2, self.view.y2) = if selected {
            (0, 0)
        } else if self.x == 16 {
            (0, -4)
        } else {
            (-4, 0)
        };
    }

    /// Returns the command index AFTER a new frame is copied, or zero for
    /// a delay/JUMP. The still animation has two frame-zero commands; its
    /// selected icon continues bouncing even though its image never changes.
    fn update_frame(&mut self) -> u8 {
        if self.delay != 0 {
            self.delay -= 1;
        } else if self.command == 2 {
            self.command = 0;
        } else {
            self.view.frame = if self.animation == 4 { 0 } else { self.command };
            self.copy = Some(self.view.frame);
            self.delay = [6, 8, 14, 22, 29][usize::from(self.animation)];
            self.command += 1;
            return self.command;
        }
        0
    }

    fn callback(&mut self) {
        let command = self.update_frame();
        if self.selected && command != 0 {
            self.view.y2 = if command & 1 != 0 { -3 } else { 1 };
        }
    }
}

/// Owned by an actual party-menu visit, rebuilt on returning from SUMMARY.
/// The common OBJ pool owns graphics and publication. Icon snapshots retain
/// callback metadata for diagnostics; drawing uses the pool's actual OAM/VRAM.
pub(crate) struct PartySprites {
    icons: [Option<Icon>; 6],
    selected: Option<usize>,
    built: Snapshot,
    images: [u8; 6],
    pending_images: [Option<u8>; 6],
    published: Snapshot,
    objects: objects::Objects,
}

impl PartySprites {
    pub(crate) fn new(layout: Layout, party: &[&Mon], selected: Option<usize>) -> Self {
        Self::with_catalog(
            layout,
            party,
            selected,
            firered_data::IconDb::shared(),
            firered_data::ItemDb::shared(),
        )
    }

    pub(crate) fn with_catalog(
        layout: Layout,
        party: &[&Mon],
        selected: Option<usize>,
        icons: &firered_data::IconDb,
        items: &firered_data::ItemDb,
    ) -> Self {
        let mut objects = objects::Objects::new(layout, party, icons, items);
        objects.select(selected, true);
        Self {
            icons: std::array::from_fn(|slot| {
                party
                    .get(slot)
                    .filter(|mon| {
                        // CreatePartyMonIconSpriteParameterized does not create
                        // an OBJ for SPECIES_NONE; retain the physical hole.
                        let species = mon.species_or_egg();
                        !species.is_empty() && species != "NONE"
                    })
                    .map(|mon| Icon::new(objects.icon_x(slot), mon, selected == Some(slot)))
            }),
            selected,
            built: std::array::from_fn(|_| None),
            images: [0; 6],
            pending_images: [None; 6],
            published: std::array::from_fn(|_| None),
            objects,
        }
    }

    /// RunTasks has already consumed input; AnimateSprites then runs every
    /// live icon callback, including unselected and fainted members.
    pub(crate) fn animate_and_build(&mut self, selected: Option<usize>) {
        if selected != self.selected {
            self.objects.select(self.selected, false);
            self.objects.select(selected, true);
            for slot in [self.selected, selected].into_iter().flatten() {
                if let Some(icon) = self.icons.get_mut(slot).and_then(Option::as_mut) {
                    icon.select(selected == Some(slot));
                }
            }
            self.selected = selected;
        }
        // AnimateSprites walks actual allocated IDs, interleaving each icon
        // callback with held-item/ball/status animations in creation order.
        for id in 0..64 {
            if let Some(slot) = self.objects.icon_slot(id) {
                let icon = self.icons[slot].as_mut().expect("allocated party icon");
                icon.callback();
                let frame = icon.copy.take();
                if let Some(frame) = frame {
                    self.pending_images[slot] = Some(frame);
                }
                self.objects.icon(slot, frame, icon.view.x2, icon.view.y2);
                self.built[slot] = Some(icon.view.clone());
                // CreateMonIcon disables the ordinary image interpreter;
                // UpdateMonIconFrame above owns the entire animation state.
            } else {
                self.objects.animate_one(id);
            }
        }
        self.objects.build_oam();
    }

    pub(crate) fn vblank(&mut self) {
        self.objects.vblank();
        // LoadOam, then ProcessSpriteCopyRequests, just like VBlankCB_PartyMenu.
        self.published.clone_from(&self.built);
        for slot in 0..6 {
            if let Some(image) = self.pending_images[slot].take() {
                self.images[slot] = image;
            }
            if let Some(view) = &mut self.published[slot] {
                view.frame = self.images[slot];
            }
        }
    }

    pub(crate) fn snapshot(&self) -> &Snapshot {
        &self.published
    }

    pub(crate) fn draw(&self, fb: &mut dotzuki_engine::render::FrameBuffer) {
        self.objects.draw(fb);
    }

    pub(super) fn palettes(&mut self) -> &mut crate::battle_sendout::ObjPalettes {
        &mut self.objects.palettes
    }

    pub(super) fn draw_composited(
        &self,
        fb: &mut dotzuki_engine::render::FrameBuffer,
        bg: &crate::battle_sendout::backgrounds::Backgrounds,
        fade: Option<&crate::fade::PaletteFade>,
    ) {
        let mix = |color, obj| fade.map_or(color, |fade| crate::fade::blend_rgb(
            color, fade.color(), if obj { fade.obj_coeff() } else { fade.bg_coeff() },
        ));
        self.objects.pool.draw_composited_with_mix(fb, &self.objects.palettes, bg,
            |color| mix(color, false), |color| mix(color, true));
    }

    pub(super) fn bg_palette_debug(&self) -> serde_json::Value {
        serde_json::json!({
            "cpu": self.objects.palettes.faded[..256],
            "published": self.objects.palettes.published[..256],
        })
    }

    pub(crate) fn debug(&self) -> serde_json::Value {
        serde_json::json!({
            "selected": self.selected,
            "cpu": self.icons.iter().map(|icon| icon.as_ref().map(|i| [
                i.animation as i16, i.command as i16, i.delay as i16,
                i.view.frame as i16, i.view.x2, i.view.y2,
            ])).collect::<Vec<_>>(),
            "visible": self.published.iter().map(|v| v.as_ref().map(|v| [v.frame as i16, v.x2, v.y2])).collect::<Vec<_>>(),
            "objects": self.objects.debug(),
        })
    }
}

#[cfg(test)]
mod tests;
