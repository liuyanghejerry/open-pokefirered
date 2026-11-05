//! Non-link CB2_HandleStartBattle and BattleInitAllSprites. These callbacks
//! load and create the actual resources, then hand control to BattleMainCB1.
use super::{Controller, Host};

#[cfg(test)]
#[path = "initialization_tests.rs"]
mod tests;

#[derive(Default)]
pub struct Initialization {
    pub state: u8,
    pub sprites: u8,
    pub battler: u8,
}

impl Host<'_> {
    pub fn initialize_double_video(&mut self, entry: u8, frame: u8) {
        assert!(self.state.flags.double() && self.state.flags.trainer());
        self.initialize_trainer_video(entry, frame);
    }

    pub fn initialize_trainer_video(&mut self, entry: u8, frame: u8) {
        assert!(self.state.flags.trainer());
        self.initialize_video(entry, frame);
    }

    pub fn initialize_video(&mut self, entry: u8, frame: u8) {
        assert!(self.state.flags.0 & (2 | 0x40) == 0);
        assert!(self.tasks.pool.slots.iter().all(|t| !t.active));
        self.sprites.reset_cpu_sprite_data();
        self.state.backgrounds.clear_bg_vram();
        self.sprites.obj_vram.fill(0);
        self.state.backgrounds.allocate_window_buffers();
        self.state
            .backgrounds
            .load_battle_terrain(self.state.terrain, self.palettes)
            .expect("initial battle BG3");
        self.prepare_intro_background(entry, frame);
        // CB2_HandleStartBattle state0 shows the four backgrounds only after
        // the textbox's queued DMA copies have reached physical VRAM.
        self.state.backgrounds.dispcnt &= !0x0f00;
        for plane in &mut self.state.backgrounds.planes {
            plane.enabled = false;
        }
        self.state.controllers.fill(Controller::Dummy);
    }

    /// The loading CB2 runs tasks BEFORE sprites/OAM and does not run text or
    /// UpdatePaletteFade. Read the live next link after each task callback.
    pub fn initialization_frame(&mut self, init: &mut Initialization) -> bool {
        let mut id = self.tasks.pool.first_active();
        while id < crate::native_tasks::CAPACITY as u8 {
            let index = usize::from(id);
            if self.tasks.pool.slots[index].active {
                match self.tasks.pool.slots[index].function {
                    crate::field_tasks::Function::Battle(function) => {
                        self.task_callback(id, function)
                    }
                    crate::field_tasks::Function::Dummy => {}
                    _ => unreachable!("field task survived battle ResetTasks"),
                }
            }
            id = self.tasks.pool.slots[index].next;
        }
        self.cb2_sprites_and_oam();
        match init.state {
            0 => {
                if !self.state.backgrounds.dma_busy() {
                    for plane in &mut self.state.backgrounds.planes {
                        plane.show();
                    }
                    self.state.backgrounds.dispcnt |= 0x0f00;
                    self.state.backgrounds.interface_set_window_pals();
                    init.state = 1;
                }
            }
            1 => {
                self.state.flags.0 |= 4; // Non-link BATTLE_TYPE_IS_MASTER.
                init.state = 15;
            }
            15 => {
                // Positions/physical party IDs were selected by the shared
                // SetBattlePartyIds rules at encounter admission.
                self.state.controllers.fill(Controller::Initialize);
                init.state = 16;
                init.sprites = 0;
                init.battler = 0;
            }
            16 => return self.initialize_battle_sprites(init),
            _ => unreachable!("non-link battle initialization state"),
        }
        false
    }

    fn initialize_battle_sprites(&mut self, init: &mut Initialization) -> bool {
        match init.sprites {
            0 => {
                self.state.health.fill(super::Healthbox::default());
                self.state.animation = super::AnimationData::default();
                self.state.transform_species.fill(0);
                self.state.behind_substitute.fill(false);
                self.state.battler_invisible.fill(false);
                self.state.low_hp_song.fill(false);
                init.sprites = 1;
            }
            1 => {
                if self
                    .load_healthbox_graphics_step(init.battler)
                    .expect("healthbox graphics")
                {
                    init.battler = 0;
                    init.sprites = 2;
                } else {
                    init.battler += 1;
                }
            }
            2 => init.sprites = 3,
            3..=5 => {
                let b = init.battler;
                match init.sprites {
                    3 => self.create_healthbox_unpositioned(b),
                    4 => self.init_healthbox_coords(b),
                    5 => {
                        self.update_healthbox(b);
                        self.hide_healthbox(b);
                    }
                    _ => unreachable!(),
                }
                init.battler += 1;
                if init.battler == self.state.battler_count {
                    init.battler = 0;
                    init.sprites += 1;
                }
            }
            6 => {
                for b in 0..self.state.battler_count {
                    if self.side(b) != 0 {
                        self.create_enemy_shadow(b);
                    }
                }
                return true;
            }
            _ => unreachable!("BattleInitAllSprites state"),
        }
        false
    }

    pub fn command_get_mon_data(&mut self, b: u8) {
        self.state.exec_mask |= 1 << b;
        self.state.completed_mask &= !(1 << b);
        self.state.controllers[usize::from(b)] = Controller::GetMonData;
    }

    pub(super) fn get_mon_data_controller(&mut self, b: u8) {
        // REQUEST_ALL_BATTLE, selector0: one current physical party member.
        // Retain the response until DrawTrainers consumes it; later party
        // changes must not silently replace the already returned payload.
        self.state.mon_data[usize::from(b)] = Some(self.mon(self.party_mon(b)).clone());
        self.buffer_exec_completed(b);
    }
}
