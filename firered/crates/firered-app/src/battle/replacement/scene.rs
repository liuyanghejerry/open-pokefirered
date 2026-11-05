//! Adopt the current scene without replaying an opening. Existing Reshow
//! allocations remain live; refresh only their current pictures and health.
use super::{sendout, Battle, FieldTasks, Pokedex, SfxBus};
use firered_data::sprite_anims::AnimCmd;

impl Battle {
    pub(super) fn prepare_single_replacement_scene(
        &mut self,
        dex: &Pokedex,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        seen: &[String],
        caught: &[String],
    ) {
        let fresh = self.native_sendout.is_none();
        self.prepare_single_reshow_scene();
        let growth = dex.growth();
        let pictures: [_; 2] = std::array::from_fn(|id| {
            self.native_single_picture(id as u8)
                .expect("single switch picture")
        });
        let mut health = [
            {
                let mut mon = self.party[0].clone();
                mon.hp = self.player.hp;
                mon.status = Some(self.player_status);
                mon
            },
            self.enemy_party_mon(),
        ];
        for (id, mon) in health.iter_mut().enumerate() {
            if let Some(status) = self.single_status_icon(id == 0).or_else(|| self.single_held_icon(id == 0)) {
                mon.status = (!status.is_none()).then_some(status);
            }
        }
        if fresh {
            let battlers: [_; 2] = std::array::from_fn(|id| sendout::BattlerHandoff {
                health: health[id].clone(),
                picture: pictures[id].0.clone(),
                substitute: pictures[id].2,
                transformed: pictures[id].3,
                sprite_present: health[id].hp != 0 && !self.single_absent[id],
                visible: health[id].hp != 0
                    && !self
                        .native_sendout
                        .as_ref()
                        .unwrap()
                        .owner
                        .state
                        .battler_invisible[id],
                healthbox_visible: health[id].hp != 0,
                hp_numbers: false,
            });
            self.sendout_host(tasks, sfx, &growth, seen, caught)
                .unwrap()
                .seed_replacement(&battlers);
        }
        for (id, (graphics, palette, sub, transformed, species, hp)) in
            pictures.into_iter().enumerate()
        {
            let b = id as u8;
            let scene = &mut self.native_sendout.as_mut().unwrap().owner;
            scene.state.forms[id] = graphics.form;
            scene
                .reshow_load_picture(b, graphics, palette, sub, transformed)
                .expect("current switch graphics");
            let (x, mut y) = self
                .sendout_host(tasks, sfx, &growth, seen, caught)
                .unwrap()
                .reshow_battler_coords(b, sub);
            let scene = &mut self.native_sendout.as_mut().unwrap().owner;
            if b == 1 && scene.state.flags.ghost_without_scope() {
                y = 40;
            }
            if hp == 0 || self.single_absent[id] {
                if let Some(sprite) = scene.live_battler_sprite(b) {
                    scene.sprites.free_matrix(sprite);
                    scene.sprites.destroy(sprite);
                }
                scene.state.mon_sprites[id] = 64;
                scene.state.battler_invisible[id] = true;
            } else if let Some(sprite) = scene.live_battler_sprite(b) {
                let invisible = scene.state.battler_invisible[id];
                let s = scene.sprites.slot_mut(sprite);
                s.x = x;
                s.y = y;
                s.x2 = if self.single_replacement.forced_offscreen == Some(id) {
                    if id == 0 { -256 } else { 256 }
                } else { 0 };
                s.y2 = 0;
                s.data[2] = species as i16;
                s.invisible = invisible;
                s.start_image(vec![
                    AnimCmd::frame(i16::from(scene.state.forms[id]), 1),
                    AnimCmd::End,
                ]);
            } else {
                scene
                    .reshow_create_battler(b, species, hp, x, y)
                    .expect("current switch sprite");
            }
            let mut host = self
                .sendout_host(tasks, sfx, &growth, seen, caught)
                .unwrap();
            host.update_healthbox_from(b, &health[id]);
            if hp == 0 {
                host.hide_healthbox(b);
            } else {
                host.show_healthbox(b);
            }
        }
        self.native_sendout
            .as_mut()
            .unwrap()
            .owner
            .state
            .low_hp_song[0] = self.low_hp_song;
    }
}
