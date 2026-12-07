use super::{apply_transform, semi_target_move, Battle, BattlePhase};
use crate::battle_picture::{Snapshot, Transform};
use firered_data::{IconDb, Pokedex};
use std::sync::Arc;

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Runtime {
    pub pictures: [Option<Transform>; 2],
    pub active: Option<Flow>,
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    Data,
    Pause(u8),
    StartAnimation,
    Animation,
    Caption,
    Text(u8),
    End,
}

pub(super) struct Flow {
    player: bool,
    phase: Phase,
    caption: String,
    failed: bool,
}

impl Battle {
    #[cfg(test)]
    pub(crate) fn single_transform_projection(&self) -> serde_json::Value {
        serde_json::json!({
            "active":self.transform.active.as_ref().map(|f|format!("{:?}",f.phase)),
            "party_moves":self.party.iter().map(|m|&m.moves).collect::<Vec<_>>(),
            "pictures":self.transform.pictures.iter().map(|p|p.as_ref().map(|p|serde_json::json!({
                "applied":p.applied,"published":p.published,"before":p.before.species,"after":p.after.species
            }))).collect::<Vec<_>>()
        })
    }
    pub(super) fn copy_single_transform(
        &mut self,
        dex: &Pokedex,
        player: bool,
        live: bool,
    ) -> Option<String> {
        if (if player {
            self.enemy_transformed
        } else {
            self.player_transformed
        }) || semi_target_move(self, player).is_some()
        {
            self.native_single_move_flag(0x20);
            return None;
        }
        let id = usize::from(!player);
        let actor = if player { &self.player } else { &self.enemy };
        let target = if player { &self.enemy } else { &self.player };
        let target_name = firered_data::pokedex::species_display_name(&target.species).to_string();
        let form = self.single_form(id);
        let target_form = self.single_form(id ^ 1);
        let icons = self
            .studio_icons
            .as_deref()
            .unwrap_or_else(|| IconDb::shared());
        let before = if let Some(picture) = &self.transform.pictures[id] {
            let (visible, form) = picture.visible(form);
            let mut visible = visible.clone();
            visible.form = form;
            visible
        } else {
            let personality = if player {
                self.player_picture_personality
            } else {
                self.enemy_picture_personality
            }
            .unwrap_or(actor.personality);
            Snapshot::new(icons, &actor.species, personality, actor.shiny, form, false)
        };
        let after = Snapshot::new(
            icons,
            &target.species,
            target.personality,
            actor.shiny,
            target_form,
            true,
        );
        self.transform.pictures[id] = Some(Transform::new(before, after, !live));
        if !live {
            self.set_single_form(id, target_form);
        }
        if player {
            apply_transform(
                dex,
                &mut self.player,
                &mut self.player_stages,
                &self.enemy,
                &self.enemy_stages,
            );
            self.player_transformed = true;
            self.player_picture_personality = Some(self.enemy.personality);
            self.player_disabled = None;
            self.move_cursor = 0;
        } else {
            if self.enemy_transform_original.is_none() {
                self.enemy_transform_original = Some(Box::new(self.enemy.clone()));
            }
            apply_transform(
                dex,
                &mut self.enemy,
                &mut self.enemy_stages,
                &self.player,
                &self.player_stages,
            );
            self.enemy_transformed = true;
            self.enemy_picture_personality = Some(self.player.personality);
            self.enemy_disabled = None;
        }
        let name = if player {
            self.player.display_name().to_string()
        } else {
            self.foe_name()
        };
        Some(format!("{name} transformed into {target_name}!"))
    }

    pub(super) fn start_single_transform(&mut self, player: bool) {
        assert!(self.transform.active.is_none() && self.move_anim.is_none());
        self.strike = None;
        self.strike_result = None;
        self.learn_page = None;
        self.transform.active = Some(Flow {
            player,
            phase: Phase::Data,
            caption: String::new(),
            failed: false,
        });
    }

    pub(super) fn publish_single_transforms(&mut self) {
        for picture in self.transform.pictures.iter_mut().flatten() {
            picture.publish();
        }
    }

    pub(super) fn commit_single_transform_graphics(&mut self) {
        if !self
            .move_anim
            .as_ref()
            .is_some_and(|a| a.transform_graphics_applied())
        {
            return;
        }
        let Some(flow) = &self.transform.active else {
            return;
        };
        let id = usize::from(!flow.player);
        let picture = self.transform.pictures[id]
            .as_mut()
            .expect("copied Transform data");
        if picture.applied {
            return;
        }
        picture.applied = true;
        let species = picture.after.species.clone();
        let form = picture.after.form;
        self.set_single_form(id, form);
        self.move_anim.as_mut().unwrap().species[id] = species;
    }

    pub(super) fn single_animation_species(&self, id: usize) -> String {
        if let Some(picture) = &self.transform.pictures[id] {
            return picture.visible(self.single_form(id)).0.species.clone();
        }
        if id == 0 {
            self.player.species.clone()
        } else {
            self.enemy.species.clone()
        }
    }

    pub(super) fn single_transform_art(&self, player: bool) -> Option<Arc<[u8]>> {
        let id = usize::from(!player);
        let picture = self.transform.pictures[id].as_ref()?;
        let (snapshot, form) = picture.visible(self.single_picture_form(id));
        snapshot.pixels(form, player).cloned()
    }

    pub(super) fn single_transform_origin(&self, player: bool) -> Option<(i32, i32)> {
        let id = usize::from(!player);
        let (snapshot, form) = self.transform.pictures[id]
            .as_ref()?
            .visible(self.single_picture_form(id));
        Some(snapshot.origin(if player { (72, 80) } else { (176, 40) }, form, player))
    }

    pub(super) fn tick_single_transform(&mut self, dex: &Pokedex) -> bool {
        let Some(mut flow) = self.transform.active.take() else {
            return false;
        };
        match flow.phase {
            Phase::Data => {
                flow.caption = self
                    .copy_single_transform(dex, flow.player, true)
                    .unwrap_or_else(|| {
                        flow.failed = true;
                        "But it failed!".into()
                    });
                flow.phase = if flow.failed {
                    Phase::Pause(32)
                } else {
                    Phase::StartAnimation
                };
            }
            Phase::Pause(n) => {
                flow.phase = if n > 1 {
                    Phase::Pause(n - 1)
                } else {
                    Phase::Caption
                }
            }
            Phase::StartAnimation => {
                // TRANSFORM and SUBSTITUTE bypass HITMARKER_NO_ANIMATIONS.
                assert!(self.start_move_anim("TRANSFORM", flow.player, None));
                let id = usize::from(!flow.player);
                let form = self.transform.pictures[id].as_ref().unwrap().after.form;
                if let Some(anim) = &mut self.move_anim {
                    anim.bind_battle_animation_arg(form as u16);
                }
                if let Some(anim) = self
                    .single_move_controller
                    .as_mut()
                    .and_then(|c| c.main.as_mut())
                {
                    anim.bind_battle_animation_arg(form as u16);
                }
                flow.phase = Phase::Animation;
            }
            Phase::Animation => {
                if self.move_anim.is_none() && self.single_move_controller.is_none() {
                    flow.phase = Phase::Caption;
                }
            }
            Phase::Caption => {
                self.put_native_message(
                    if flow.failed { 229 } else { 125 },
                    flow.caption.clone(),
                    &[],
                );
                flow.phase = Phase::Text(64);
            }
            Phase::Text(n) => {
                if self.native_text.as_ref().is_some_and(|t| t.complete()) {
                    flow.phase = if n > 1 {
                        Phase::Text(n - 1)
                    } else {
                        Phase::End
                    };
                }
            }
            Phase::End => {
                self.script_pos += 1;
                if self.script_pos >= self.script.len() {
                    self.prompt();
                    self.phase = BattlePhase::Menu;
                } else {
                    self.phase = BattlePhase::Resolving { t: 0 };
                    self.apply_step_text();
                }
                return true;
            }
        }
        self.transform.active = Some(flow);
        true
    }
}
