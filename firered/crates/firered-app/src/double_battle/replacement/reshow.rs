//! Bind the shared 21-state Reshow owner to the double battle's four actors.
use super::*;
use crate::{
    battle_reshow::{ReshowServices, VBlank, Video},
    field_tasks::FieldTasks,
    sfx::SfxBus,
};
use firered_data::Growth;

impl DoubleBattle {
    pub(crate) fn begin_learning_summary_fade(&mut self) {
        self.replacement
            .scene_mut()
            .expect("live learning retains battle resources")
            .owner
            .palettes
            .begin_normal(u32::MAX, 0, 0, 16, crate::fade::FadeColor::Black);
    }

    pub(crate) fn learning_summary_palette_active(&self) -> bool {
        self.replacement
            .scene()
            .is_some_and(|s| s.owner.palettes.active())
    }

    pub(crate) fn learning_summary_published_fade(&self) -> Option<crate::fade::PaletteFade> {
        self.replacement
            .scene()
            .and_then(|s| s.owner.palettes.published_normal)
    }

    pub(crate) fn learning_reshow_begin(
        &mut self,
        owner: &mut crate::battle_reshow::Reshow,
        video: &mut Video,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) -> Result<(), String> {
        let indexes = [
            self.slot_party_index[0] as u8,
            self.enemy_party_slots[0],
            self.slot_party_index[1] as u8,
            self.enemy_party_slots[1],
        ];
        let invisible = std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            self.native_absent[id] || self.battler(side, slot).semi_move().is_some()
        });
        let scene = self
            .replacement
            .scene_mut()
            .expect("Summary retained double resources");
        assert!(
            scene.seed.is_none(),
            "Summary cannot return into an uninitialized battle"
        );
        scene.owner.state.party_indexes = indexes;
        scene.owner.state.battler_invisible = invisible;
        // Summary's Destroy callback has completed its own full black fade.
        scene.owner.palettes.published.fill(0);
        owner.begin(&mut Resources {
            battle: self,
            tasks,
            sfx,
            growth,
            seen,
            caught,
            video,
        })
    }

    pub(crate) fn learning_reshow_callback(
        &mut self,
        owner: &mut crate::battle_reshow::Reshow,
        video: &mut Video,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) -> Result<bool, String> {
        owner.callback(&mut Resources {
            battle: self,
            tasks,
            sfx,
            growth,
            seen,
            caught,
            video,
        })
    }

    pub(crate) fn learning_reshow_global_dma(&mut self) {
        if let Some(scene) = self.replacement.scene_mut() {
            scene.owner.state.backgrounds.global_dma_tail();
        }
    }

    pub(crate) fn learning_reshow_draw(&self, fb: &mut dotzuki_engine::render::FrameBuffer) {
        fb.clear(dotzuki_engine::render::Rgba::BLACK);
        self.replacement
            .scene()
            .expect("visible double Reshow resources")
            .owner
            .draw_objects(fb);
    }

    #[cfg(test)]
    pub(crate) fn learning_reshow_probe(&self) -> serde_json::Value {
        let s = &self
            .replacement
            .scene()
            .expect("retained double resources")
            .owner;
        serde_json::json!({"fade_active":s.palettes.active(),
            "hardware":s.palettes.hardware.as_ref().map(|h|(h.active,h.y,h.target,h.finishing)),
            "bldcnt":s.state.backgrounds.bldcnt,"bldy":s.state.backgrounds.bldy,
            "object_vram":s.sprites.obj_vram.to_vec(),"bg_vram":s.state.backgrounds.vram.to_vec(),
            "published_palette":s.palettes.published.to_vec(),"party_indexes":s.state.party_indexes,
            "numeric_hp":s.state.hp_numbers_no_bars,
            "mon_sprites":s.state.mon_sprites,"windows":s.state.backgrounds.windows.len(),
            "sprites":s.sprites.slots.iter().filter(|s|s.in_use).count(),
            "matrices":s.sprites.matrix_used.iter().filter(|&&v|v).count()})
    }
}

pub(super) struct Resources<'a> {
    pub battle: &'a mut DoubleBattle,
    pub tasks: &'a mut FieldTasks,
    pub sfx: &'a mut SfxBus,
    pub growth: &'a Growth,
    pub seen: &'a [String],
    pub caught: &'a [String],
    pub video: &'a mut Video,
}

impl Resources<'_> {
    fn scene(&mut self) -> &mut sendout::Opening {
        &mut self
            .battle
            .replacement
            .scene_mut()
            .expect("retained double resources")
            .owner
    }
    fn host(&mut self) -> sendout::Host<'_> {
        self.battle
            .replacement_host(self.tasks, self.sfx, self.growth, self.seen, self.caught)
            .expect("double Reshow live party host")
    }
    fn picture(
        &mut self,
        id: u8,
    ) -> (
        sendout::PictureRequest,
        sendout::PictureRequest,
        bool,
        bool,
        u16,
        u16,
    ) {
        let (side, slot) = battler_at(usize::from(id));
        let actor = self.battle.battler(side, slot);
        let party = actor.outgoing_party_mon();
        let name = actor.mon.species.clone();
        let pid = actor.picture_personality();
        let form = actor.castform_form as u8;
        let substitute = actor.sub_hp > 0;
        let transformed = actor.transformed;
        let scene = self.scene();
        let image = sendout::PictureRequest {
            species: scene.state.species_id(&name),
            species_name: name,
            kind: sendout::PictureKind::RealMon,
            ot_id: party.ot_id,
            personality: pid,
            form,
            side: id & 1,
        };
        let mut palette = image.clone();
        palette.personality = party.personality;
        (
            image,
            palette,
            substitute,
            transformed,
            scene.state.species_id(party.species_data()),
            party.hp,
        )
    }
}

impl ReshowServices for Resources<'_> {
    type Error = String;
    fn begin_reshow(&mut self) -> Result<(), String> {
        let scene = self.scene();
        assert!(scene.state.flags.double() && !scene.state.flags.multi());
        scene.palettes.transfer_disabled = true;
        scene.state.backgrounds.mosaic = 0;
        self.video.hblank = false;
        self.video.help_context = "HELPCONTEXT_TRAINER_BATTLE_DOUBLE";
        Ok(())
    }
    fn reset_sprite_data(&mut self) -> Result<(), String> {
        self.scene().reshow_reset_sprite_data();
        // The port represents an already freed actor by dummy64. Reshow's
        // HP=0 branch must not leave an old ID pointing at a new healthbox.
        self.scene().state.mon_sprites.fill(64);
        Ok(())
    }
    fn init_bgs_windows_and_reset_fade(&mut self) -> Result<(), String> {
        self.video.vblank = VBlank::None;
        if let Some(page) = &mut self.battle.live_strike {
            page.printer = BattleLearnPage::new_script_wait(
                "",
                0,
                crate::game::text_speed_per_char(self.battle.text_speed) as usize,
            );
        }
        let scene = self.scene();
        scene.state.backgrounds.reshow_init_bgs_windows();
        scene.palettes.reset_control();
        Ok(())
    }
    fn clear_vram(&mut self) -> Result<(), String> {
        self.scene().reshow_clear_vram();
        Ok(())
    }
    fn load_textbox_background(&mut self) -> Result<(), String> {
        let frame = crate::battle::user_frame_type();
        let scene = self.scene();
        scene
            .state
            .backgrounds
            .adopt_post_intro_bg0(frame, &mut scene.palettes)?;
        scene
            .state
            .backgrounds
            .load_battle_terrain(scene.state.terrain, &mut scene.palettes)
    }
    fn free_all_sprite_palettes_and_reserve4(&mut self) -> Result<(), String> {
        self.scene().reshow_free_palette_tags();
        Ok(())
    }
    fn clear_healthbox_animation_data(&mut self) -> Result<(), String> {
        self.scene().reshow_clear_health_animation_data();
        Ok(())
    }
    fn load_all_healthbox_gfx(&mut self, state: u8) -> Result<bool, String> {
        self.host().load_healthbox_graphics_step(state)
    }
    fn load_battler_gfx(&mut self, id: u8) -> Result<bool, String> {
        let (image, palette, sub, transformed, _, _) = self.picture(id);
        self.scene().state.forms[usize::from(id)] = image.form;
        self.scene()
            .reshow_load_picture(id, image, palette, sub, transformed)?;
        Ok(true)
    }
    fn create_battler(&mut self, id: u8) -> Result<(), String> {
        let (_, _, sub, _, species, hp) = self.picture(id);
        let (x, y) = self.host().reshow_battler_coords(id, sub);
        self.scene().reshow_create_battler(id, species, hp, x, y)
    }
    fn create_healthbox(&mut self, id: u8) -> Result<(), String> {
        let (side, slot) = battler_at(usize::from(id));
        let mon = self.battle.battler(side, slot).outgoing_party_mon();
        self.host().reshow_create_healthbox_from(id, &mon)
    }
    fn shadows_action_cursor_wireless(&mut self) -> Result<(), String> {
        self.host().reshow_shadows()?;
        // Required selection is reached during resolution; the pre-existing
        // command cursor is FIGHT. Party cursor is a different global owner.
        self.scene().state.backgrounds.reshow_action_cursor(0);
        Ok(())
    }
    fn restore_display_and_battle_callback(&mut self) -> Result<(), String> {
        self.video.vblank = VBlank::Battle;
        let scene = self.scene();
        let bg = &mut scene.state.backgrounds;
        bg.bldcnt = 0;
        bg.bldalpha = 0;
        bg.bldy = 0;
        bg.winin = 0x3f;
        bg.winout = 0x3f;
        bg.window_registers = [0; 4];
        bg.dispcnt |= 0x40 | 0x1000 | 0x2000 | 0x8000;
        scene.palettes.begin_hardware(0xff, 0, 16, 0, 1);
        scene.palettes.transfer_disabled = false;
        bg.interface_set_window_pals();
        Ok(())
    }
}
