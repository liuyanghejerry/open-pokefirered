//! Battle resources outlive the command when a required party menu owns CB2.
use super::*;
impl Runtime {
    pub(super) fn scene(&self) -> Option<&Scene> {
        self.active
            .as_ref()
            .map(|r| &r.scene)
            .or(self.menu_scene.as_ref())
            .or(self.idle_scene.as_ref())
    }
    pub(super) fn scene_mut(&mut self) -> Option<&mut Scene> {
        self.active
            .as_mut()
            .map(|r| &mut r.scene)
            .or(self.menu_scene.as_mut())
            .or(self.idle_scene.as_mut())
    }
}
impl DoubleBattle {
    pub(in crate::double_battle) fn retain_opening_resources(&mut self, owner: sendout::Opening) {
        assert!(self.replacement.scene().is_none());
        self.replacement.idle_scene = Some(Scene { owner, seed: None, task_pending: false });
    }
    pub(super) fn create_replacement_scene(&self, hide_outgoing: Option<usize>) -> Scene {
        let indexes = [
            self.slot_party_index[0] as u8,
            self.enemy_party_slots[0],
            self.slot_party_index[1] as u8,
            self.enemy_party_slots[1],
        ];
        let mut owner = sendout::Opening::new(
            sendout::NativeFlags(
                9 | if self
                    .trainer_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("TOWER_"))
                {
                    1 << 19
                } else {
                    0
                },
            ),
            [0, 1, 2, 3],
            indexes,
            u8::from(self.player_female),
        );
        owner.state.terrain = self.terrain;
        owner.state.icons = self.studio_icons.clone();
        owner.state.low_hp_song = [self.low_hp_song[0], false, self.low_hp_song[1], false];
        let seed = std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            let b = self.battler(side, slot);
            sendout::BattlerHandoff {
                health: b.outgoing_party_mon(),
                picture: sendout::PictureRequest {
                    species: owner.state.species_id(&b.mon.species),
                    species_name: b.mon.species.clone(),
                    kind: sendout::PictureKind::RealMon,
                    ot_id: b.mon.ot_id,
                    personality: b.picture_personality(),
                    form: b.castform_form as u8,
                    side: u8::from(side == Side::Enemy),
                },
                substitute: b.sub_hp > 0,
                transformed: b.transformed,
                sprite_present: b.alive() && !self.native_absent[id] && !self.faint_hidden[id],
                visible: b.alive()
                    && !self.native_absent[id]
                    && b.semi_move().is_none()
                    && hide_outgoing != Some(id),
                healthbox_visible: b.alive() && !self.faint_hidden[id] && !self.native_absent[id],
                hp_numbers: side == Side::Player && self.hp_numbers_no_bars[slot],
            }
        });
        Scene {
            owner,
            seed: Some(seed),
            task_pending: false,
        }
    }
}
