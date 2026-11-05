//! Resource handoff from the live field to native replacement callbacks.
//! All battlers share the same OBJ ordering, including unchanged partners.
//! These are entry pixels/data, never a timer or a simulated callback result.
use super::{assets, ball, Host, PictureRequest, SpriteFunction};
use ball::Services;

pub struct BattlerHandoff {
    pub health: firered_data::Mon,
    pub picture: PictureRequest,
    pub substitute: bool,
    pub transformed: bool,
    /// A completed faint freed its OBJ. Invisible live mons (Roar or a
    /// semi-invulnerable move) still own theirs until the return command.
    pub sprite_present: bool,
    pub visible: bool,
    pub healthbox_visible: bool,
    pub hp_numbers: bool,
}

impl Host<'_> {
    /// LoadBattleMonGfxAndAnimate(FALSE) keeps the real picture identity and
    /// invisibility; only the image bank, palette, Y and image program change.
    pub(crate) fn replace_battler_with_substitute(&mut self, b: u8) {
        let mut picture = assets::indexed_picture(if self.side(b) == 0 {
            include_bytes!("../../../../assets/battle_substitute/back.rgba")
        } else {
            include_bytes!("../../../../assets/battle_substitute/front.rgba")
        });
        picture.frames = vec![picture.frames[0].clone(); 4];
        self.sprites.image_banks[usize::from(b)] = picture.frames;
        self.palettes.load(256 + usize::from(b) * 16, &picture.palette);
        let y = self.coord(b, ball::Coord::Y) + if self.side(b) == 0 { 17 } else { 16 };
        let id = self.state.mon_sprites[usize::from(b)];
        self.sprites.slot_mut(id).y = y;
        self.start_image_anim(id, self.state.forms[usize::from(b)]);
    }

    pub(super) fn seed_double_interface(&mut self) {
        assert!(self.state.flags.double() && !self.state.flags.multi());
        self.seed_replacement_interface();
    }

    fn seed_replacement_interface(&mut self) {
        assert!(
            self.tasks.pool.slots.iter().all(|t| !t.active),
            "battle resource handoff must not discard live tasks"
        );
        self.palettes.load(0, &assets::palette("interface/textbox"));
        self.state
            .backgrounds
            .load_battle_terrain(self.state.terrain, self.palettes)
            .expect("battle terrain handoff");
        for (plane, bg) in [(0, 1), (1, 2), (2, 0), (3, 3)] {
            self.state.backgrounds.planes[plane].enabled =
                self.state.backgrounds.dispcnt & (0x100 << bg) != 0;
        }
        // A completed-resource handoff has the same original allocation
        // order as the live loader: healthboxes, then their healthbars.
        let mut step = 0;
        while !self.load_healthbox_graphics_step(step).expect("battle healthbox handoff") {
            step += 1;
        }
    }

    pub fn seed_double_replacement(&mut self, battlers: [BattlerHandoff; 4]) {
        assert!(self.state.flags.double() && !self.state.flags.multi());
        self.seed_replacement(&battlers);
    }

    /// Adopt the current field at a legacy-renderer handoff. Commands after
    /// this point use these actual allocations, never a replayed opening.
    pub fn seed_replacement(&mut self, battlers: &[BattlerHandoff]) {
        assert!(!self.state.flags.multi());
        assert_eq!(battlers.len(), usize::from(self.state.battler_count));
        self.seed_replacement_interface();
        for (b, data) in battlers.iter().enumerate() {
            let b = b as u8;
            self.state.hp_numbers_no_bars[usize::from(b)] = data.hp_numbers;
            self.create_healthbox(b);
            self.update_healthbox_from(b, &data.health);
            if data.healthbox_visible {
                self.show_healthbox(b);
            }
        }
        for b in (1..self.state.battler_count).step_by(2) {
            self.create_enemy_shadow(b);
        }
        for (i, data) in battlers.iter().enumerate() {
            let b = i as u8;
            if !data.sprite_present {
                self.state.mon_sprites[i] = 64;
                self.state.battler_invisible[i] = true;
                continue;
            }
            let picture = if data.substitute {
                let mut picture = assets::indexed_picture(if b & 1 == 0 {
                    include_bytes!("../../../../assets/battle_substitute/back.rgba")
                } else {
                    include_bytes!("../../../../assets/battle_substitute/front.rgba")
                });
                // BattleLoadSubstituteOrMonSpriteGfx copies the doll into
                // all four image slots, including a weather form's slot.
                picture.frames = vec![picture.frames[0].clone(); 4];
                picture
            } else {
                assets::mon_with_icons(
                    &data.picture,
                    self.state
                        .icons
                        .as_deref()
                        .unwrap_or_else(|| firered_data::IconDb::shared()),
                )
            };
            self.sprites.image_banks[i] = picture.frames;
            self.palettes.load(256 + i * 16, &picture.palette);
            self.state.behind_substitute[i] = data.substitute;
            self.state.forms[i] = data.picture.form;
            self.state.transform_species[i] = if data.transformed {
                data.picture.species
            } else {
                0
            };
            self.state.pictures[i] = Some(data.picture.clone());
            let x = self.coord(b, ball::Coord::X2);
            let y = if data.substitute {
                self.coord(b, ball::Coord::Y) + if b & 1 == 0 { 17 } else { 16 }
            } else {
                self.coord(b, ball::Coord::DefaultY)
            };
            let id = Services::create_mon_sprite(self, b, 0, x, y);
            self.state.mon_sprites[i] = id;
            Services::start_image_anim(self, id, self.state.forms[i]);
            let sprite = self.sprites.slot_mut(id);
            sprite.data[0] = i16::from(b);
            sprite.data[2] = self.state.pictures[i].as_ref().unwrap().species as i16;
            sprite.palette = b;
            sprite.callback = SpriteFunction::IdleMon;
            sprite.invisible = !data.visible;
            self.state.battler_invisible[i] = !data.visible;
            self.set_shadow(b);
        }
    }
}
