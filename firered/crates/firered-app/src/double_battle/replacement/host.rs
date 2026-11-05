//! Bind native replacement callbacks to Game's resources and live party rows.
use super::*;
use crate::{field_tasks::FieldTasks, sfx::SfxBus};
use firered_data::Growth;

impl DoubleBattle {
    /// Returns true at the battle-entry ResetTasks boundary, exactly once.
    pub(crate) fn connect_native_replacements(&mut self) -> bool {
        let first = !self.replacement.connected;
        self.replacement.connected = true;
        first
    }

    pub(super) fn replacement_host<'a>(
        &'a mut self,
        tasks: &'a mut FieldTasks,
        sfx: &'a mut SfxBus,
        growth: &'a Growth,
        seen: &'a [String],
        caught: &'a [String],
    ) -> Option<sendout::Host<'a>> {
        let r = self.replacement.scene_mut()?;
        let mut player: Vec<_> = self.player_party.iter().collect();
        for slot in 0..2 {
            player[self.slot_party_index[slot]] = &self.player[slot].mon;
        }
        let mut enemy = vec![&self.enemy[0].mon; self.enemy.len() + self.enemy_bench.len()];
        for slot in 0..2 {
            enemy[usize::from(self.enemy_party_slots[slot])] = &self.enemy[slot].mon;
        }
        for (&id, mon) in self.enemy_bench_slots.iter().zip(&self.enemy_bench) {
            enemy[usize::from(id)] = mon;
        }
        Some(sendout::Host {
            state: &mut r.owner.state,
            sprites: &mut r.owner.sprites,
            palettes: &mut r.owner.palettes,
            tasks,
            sfx,
            mons: sendout::LiveParty { player, enemy },
            growth,
            dex_seen: seen,
            dex_caught: caught,
        })
    }

    /// CB1: commands emitted by the script run before the ascending controller
    /// pass. A newly installed callback is not invoked twice in this pass.
    pub(crate) fn native_replacement_controllers(
        &mut self,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) {
        let Some(r) = self.replacement.scene_mut() else {
            return;
        };
        let seed = r.seed.take();
        if let Some(seed) = seed {
            self.replacement_host(tasks, sfx, growth, seen, caught)
                .unwrap()
                .seed_double_replacement(seed);
        }
        // The ordinary faint controller's visual owner has completed. Retire
        // the same retained OBJ allocation before later EXP/party callbacks.
        let fainted = self.faint_hidden;
        if fainted.iter().any(|&hidden| hidden) {
            let mut host = self.replacement_host(tasks, sfx, growth, seen, caught).unwrap();
            for (id, hidden) in fainted.into_iter().enumerate() {
                if !hidden { continue; }
                let sprite = host.state.mon_sprites[id];
                if sprite < 64 && host.sprites.slot(sprite).in_use
                    && host.sprites.slot(sprite).image_bank == Some(id as u8) {
                    host.sprites.free_matrix(sprite);
                    host.sprites.destroy(sprite);
                }
                // A native faint can already have freed this slot. Do not
                // retire a party-summary sprite that reused its numeric ID.
                host.state.mon_sprites[id] = 64;
                host.hide_healthbox(id as u8);
            }
        }
        let substitutes = std::mem::take(&mut self.replacement.dirty_substitutes);
        for id in 0..4 {
            if substitutes & (1 << id) == 0 { continue; }
            let (side, slot) = battler_at(id);
            let substitute = self.battler(side, slot).sub_hp > 0;
            let mut host = self.replacement_host(tasks, sfx, growth, seen, caught).unwrap();
            host.state.behind_substitute[id] = substitute;
            let sprite = host.state.mon_sprites[id];
            if sprite < 64 && host.sprites.slot(sprite).in_use
                && host.sprites.slot(sprite).image_bank == Some(id as u8) {
                if substitute {
                    host.replace_battler_with_substitute(id as u8);
                } else {
                    let picture = host.state.pictures[id].clone().expect("retained real picture");
                    host.replace_battler_picture(id as u8, picture);
                }
            }
        }
        let changed = std::mem::take(&mut self.replacement.dirty_pictures);
        for id in 0..4 {
            if changed & (1 << id) == 0 {continue;}
            let (side, slot) = battler_at(id);
            let mon = self.battler(side, slot);
            let form = mon.castform_form as u8;
            let request = sendout::PictureRequest {
                species: self.replacement.scene().unwrap().owner.state.pictures[id]
                    .as_ref().expect("retained picture").species,
                species_name: mon.mon.species.clone(), kind: sendout::PictureKind::RealMon,
                ot_id: mon.mon.ot_id, personality: mon.picture_personality(),
                form, side: u8::from(side == Side::Enemy),
            };
            let mut host = self.replacement_host(tasks, sfx, growth, seen, caught).unwrap();
            if host.state.behind_substitute[id] {
                // Forecast's high-bit command keeps the doll's four images,
                // while a later SubstituteToMon reads the new real form.
                host.state.forms[id] = form;
                host.state.pictures[id] = Some(request);
            } else {
                host.replace_battler_picture(id as u8, request);
            }
        }
        let dirty = std::mem::take(&mut self.replacement.dirty_health);
        if dirty != 0 {
            let mons: [Option<Mon>; 4] = std::array::from_fn(|id| {
                let (side, slot) = battler_at(id);
                (dirty & (1 << id) != 0).then(|| self.battler(side, slot).outgoing_party_mon())
            });
            let mut host = self
                .replacement_host(tasks, sfx, growth, seen, caught)
                .unwrap();
            for (b, mon) in mons.iter().enumerate() {
                if let Some(mon) = mon {
                    host.update_healthbox_from(b as u8, mon);
                }
            }
        }
        let child_bars: [Option<_>; 4] = std::array::from_fn(|id| {
            self.live_held_hp_bar(id).map(|bar| (id as u8, bar.pixels(), bar.shown, bar.max))
        });
        if child_bars.iter().any(Option::is_some) {
            let mut host = self.replacement_host(tasks, sfx, growth, seen, caught).unwrap();
            for (id, pixels, shown, max) in child_bars.into_iter().flatten() {
                host.update_child_health_bar(id, pixels, shown, max);
            }
        }
        let Some(r) = self.replacement.active.as_mut() else { return; };
        let selected = r.selected;
        let id = battler_index(selected.side, selected.slot) as u8;
        let command = r.command.take();
        if let Some(command) = command {
            match command {
                Command::Status => {
                    // REQUEST_STATUS_BATTLE copies the cured status into the
                    // permanent row, before GetMonData changes its party ID.
                    if selected.side == Side::Player {
                        self.player_party[self.slot_party_index[selected.slot]].status =
                            self.player[selected.slot].mon.status;
                    }
                    self.ack_replacement_data(id);
                }
                Command::GetData => {
                    let mon = match selected.side {
                        Side::Player => &self.player_party[selected.reserve],
                        Side::Enemy => &self.enemy_bench[selected.reserve],
                    };
                    self.replacement.active.as_mut().unwrap().packet = Some(mon.clone());
                    self.ack_replacement_data(id);
                }
                Command::Return => self
                    .replacement_host(tasks, sfx, growth, seen, caught)
                    .unwrap()
                    .command_return_to_ball_immediate(id),
                Command::Recall => self
                    .replacement_host(tasks, sfx, growth, seen, caught)
                    .unwrap()
                    .command_return_to_ball(id),
                Command::DrawSummary => self
                    .replacement_host(tasks, sfx, growth, seen, caught)
                    .unwrap()
                    .command_draw_party_summary(id, 1),
                Command::HideSummary => self
                    .replacement_host(tasks, sfx, growth, seen, caught)
                    .unwrap()
                    .command_hide_party_summary(id),
                Command::SwitchIn => {
                    if selected.side == Side::Enemy {
                        self.enemy_switch_pending[selected.slot] = 6;
                    } else {
                        self.cursor = 0;
                    }
                    let index = self.replacement.active.as_ref().unwrap().party_index;
                    let substitute = self.battler(selected.side, selected.slot).sub_hp > 0;
                    let r = self.replacement.active.as_mut().unwrap();
                    let keep = r.reason == Reason::BatonPass;
                    r.scene.owner.state.behind_substitute[usize::from(id)] = substitute;
                    self.replacement_host(tasks, sfx, growth, seen, caught)
                        .unwrap()
                        .command_switch_in(id, index, keep);
                }
                Command::HealthBar(damage) => self
                    .replacement_host(tasks, sfx, growth, seen, caught)
                    .unwrap()
                    .command_health_bar(id, damage),
                Command::Hp => {
                    self.present_commit_party_hp(selected.side, selected.slot);
                    self.ack_replacement_data(id);
                }
                Command::FaintCry => self
                    .replacement_host(tasks, sfx, growth, seen, caught)
                    .unwrap()
                    .command_faint_cry(id),
                Command::Faint => self
                    .replacement_host(tasks, sfx, growth, seen, caught)
                    .unwrap()
                    .command_faint(id),
                Command::Visible(target, visible) => {
                    let owner = &mut self.replacement.active.as_mut().unwrap().scene.owner;
                    // A completed faint has already freed its OBJ. This
                    // controller never allocates or resurrects that sprite,
                    // nor changes a party bar reusing its released slot.
                    if let Some(sprite) = owner.live_battler_sprite(target) {
                        owner.sprites.slot_mut(sprite).invisible = !visible;
                    }
                    self.ack_replacement_data(target);
                }
            }
        } else {
            self.replacement_host(tasks, sfx, growth, seen, caught)
                .unwrap()
                .run_controllers();
        }
        let songs = self
            .replacement
            .active
            .as_ref()
            .unwrap()
            .scene.owner
            .state
            .low_hp_song;
        self.low_hp_song = [songs[0], songs[2]];
    }

    fn ack_replacement_data(&mut self, id: u8) {
        let state = &mut self.replacement.active.as_mut().unwrap().scene.owner.state;
        state.exec_mask &= !(1 << id);
        state.completed_mask |= 1 << id;
        state.controllers[usize::from(id)] = sendout::Controller::RunCommand;
    }

    pub(crate) fn native_replacement_sprite_tail(
        &mut self,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) {
        if let Some(mut h) = self.replacement_host(tasks, sfx, growth, seen, caught) {
            h.cb2_sprites_and_oam();
        }
    }
    pub(crate) fn native_replacement_palette_tail(&mut self) {
        if let Some(r) = self.replacement.scene_mut() {
            r.owner.palettes.update();
        }
    }
    pub(crate) fn native_replacement_task(
        &mut self,
        id: u8,
        function: sendout::TaskFunction,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) {
        self.replacement_host(tasks, sfx, growth, seen, caught)
            .expect("double replacement task owner")
            .task_callback(id, function);
    }
    pub(crate) fn native_replacement_task_tail(&mut self, tasks: &FieldTasks) {
        if let Some(r) = self.replacement.scene_mut() {
            r.task_pending =
                tasks.pool.slots.iter().any(|t| {
                    t.active && matches!(t.function, crate::field_tasks::Function::Battle(_))
                });
        }
    }
    pub(crate) fn has_native_replacement(&self) -> bool {
        self.replacement.scene().is_some()
    }
    pub(crate) fn native_replacement_vblank(&mut self) {
        self.required_party_vblank();
        let allowed = self.required_party_battle_vblank();
        if let Some(r) = self.replacement.scene_mut() {
            if allowed { r.owner.vblank(); }
            else { r.owner.state.backgrounds.global_dma_tail(); }
        }
    }
    pub(crate) fn take_replacement_seen(&mut self) -> Vec<(String, u32)> {
        std::mem::take(&mut self.replacement.seen)
    }
    pub(in crate::double_battle) fn draw_native_replacement(
        &self,
        fb: &mut dotzuki_engine::render::FrameBuffer,
    ) -> bool {
        // Retaining physical resources does not make the old action renderer
        // consume stale sprites while its own hit/faint movie is active.
        if self.replacement.active.is_none() && self.replacement.menu_scene.is_none() { return false; }
        // Entry/item/weather movies still use MoveAnim's drawing owner.
        // Keep the native resources for their parent return, but allow the
        // active child to draw its real animation instead of hiding it.
        if self.live_entry_animation().or_else(|| self.live_held_animation())
            .or_else(|| self.live_weather_animation()).or_else(|| self.live_transform_animation()).is_some() {
            return false;
        }
        let Some(r) = self
            .replacement
            .scene()
            .filter(|r| !r.owner.sprites.published_oam.is_empty())
        else {
            return false;
        };
        r.owner.draw_objects(fb);
        true
    }
}
