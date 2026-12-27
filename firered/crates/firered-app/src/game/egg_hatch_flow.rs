//! EggHatch's field task, loader and ReturnToField callback ownership.
use super::{field_party_return::FieldReturn, EggHatchScene, FireRedGame};
use crate::fade::{FadeColor, PaletteFade};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;

pub(super) enum Flow {
    FieldFade {
        fade: PaletteFade,
        visible: (u8, u8),
    },
    Load(u8),
    Animation,
    Naming,
    NamingReturn,
    ReturnDispatch,
    Return(FieldReturn),
}

impl FireRedGame {
    pub(super) fn begin_egg_hatch_field_task(&mut self) -> Flow {
        self.script_lock = true;
        self.native_field_tasks
            .pool
            .create(crate::field_tasks::Function::EggHatch, 10);
        Flow::FieldFade {
            fade: PaletteFade::begin(0, 0, 16, FadeColor::Black, false),
            visible: (0, 0),
        }
    }

    pub(super) fn run_egg_hatch_field_task(&mut self, id: u8) {
        let ready = self.egg_hatch.as_ref().is_some_and(
            |scene| matches!(&scene.flow, Flow::FieldFade { fade, .. } if !fade.active()),
        );
        if ready {
            self.native_free_field_message_windows();
            self.egg_hatch.as_mut().unwrap().flow = Flow::Load(0);
            self.native_field_tasks.pool.destroy(id);
        }
    }

    pub(super) fn tick_egg_hatch_field_fade(&mut self) {
        if let Some(EggHatchScene {
            flow: Flow::FieldFade { fade, .. },
            ..
        }) = self.egg_hatch.as_deref_mut()
        {
            fade.tick();
        }
    }

    pub(super) fn egg_hatch_owns_callback(&self) -> bool {
        self.egg_hatch
            .as_ref()
            .is_some_and(|scene| !matches!(scene.flow, Flow::FieldFade { .. }))
    }

    pub(super) fn egg_hatch_vblank(&mut self) {
        let Some(mut scene) = self.egg_hatch.take() else {
            return;
        };
        match &mut scene.flow {
            Flow::FieldFade { fade, visible } => *visible = (fade.bg_coeff(), fade.obj_coeff()),
            Flow::Return(returning) => returning.vblank(self),
            Flow::Animation => scene.publish_hatch_video(),
            _ => {}
        }
        self.egg_hatch = Some(scene);
    }

    pub(super) fn tick_egg_hatch_owner(&mut self, input: &InputState) {
        let Some(mut scene) = self.egg_hatch.take() else {
            return;
        };
        match &mut scene.flow {
            Flow::FieldFade { .. } => unreachable!("the field owns its task and palette tail"),
            Flow::Load(state) => {
                // CB2_EggHatch_0 runs one state per callback. Graphics use the
                // existing extracted scene assets; no field task runs here.
                match *state {
                    0 => {
                        self.vars
                            .set("VAR_0x8005", self.sfx.current_bgm().unwrap_or(0));
                        self.native_field_tasks.reset();
                        self.native_free_field_message_windows();
                        super::field_party_return::reset_field_palette_projection(self);
                    }
                    4 => self.commit_hatched_mon(scene.idx),
                    5 => scene.species = self.party[scene.idx].species.clone(),
                    8 => scene.flow = Flow::Animation,
                    _ => {}
                }
                if let Flow::Load(state) = &mut scene.flow {
                    *state += 1;
                }
            }
            Flow::Animation => {
                self.egg_hatch = Some(scene);
                self.tick_egg_hatch(input);
                return;
            }
            Flow::Naming => {
                // ClearOnChoose's window copy is visible at the first
                // loader callback, while the hatch backdrop is still shown.
                scene.video.choice = None;
                let naming = scene
                    .naming
                    .as_mut()
                    .expect("DoNamingScreen owns its callback");
                let result = naming.tick(input, &mut self.sfx);
                if let Some(name) = result.commit {
                    self.script_strings[2] = if name.is_empty() {
                        self.party[scene.idx].display_name().to_owned()
                    } else {
                        name
                    };
                }
                if result.returned {
                    scene.flow = Flow::NamingReturn;
                }
            }
            Flow::NamingReturn => {
                // MainState_Exit only schedules this callback. Commit after
                // naming has faded and freed its windows, never on the OK key.
                let naming = scene
                    .naming
                    .take()
                    .expect("EggHatchSetMonNickname destination");
                self.party[scene.idx].nickname = naming.destination().to_owned();
                self.begin_egg_hatch_return(&mut scene);
            }
            Flow::ReturnDispatch => scene.flow = Flow::Return(FieldReturn::new()),
            Flow::Return(returning) => {
                if returning.step(self) {
                    return;
                }
            }
        }
        self.egg_hatch = Some(scene);
    }

    /// AddHatchedMonToParty runs at loader state 4 and for ScriptHatchMon.
    /// Rebuild through CreateMon, then restore only the fields the original
    /// copies. No early mutation or Pokédex entry occurs at the ready step.
    pub(super) fn commit_hatched_mon(&mut self, index: usize) {
        let Some(egg) = self.party.get(index) else {
            return;
        };
        let Some(mut mon) = firered_data::daycare::hatch_mon(egg, &self.pokedex, &mut self.rng)
        else {
            return;
        };
        self.stamp_mon_origin(&mut mon);
        // CreatedHatchedMon preserves the egg's origin game after CreateMon.
        mon.met_game = egg.met_game;
        mon.met_level = 0;
        mon.shiny = mon.shiny_value() < 8;
        self.script_strings[0] = mon.display_name().to_string();
        let (species, personality) = (mon.species.clone(), mon.personality);
        self.party[index] = mon;
        self.dex_catch_with_personality(&species, personality);
    }

    pub(super) fn begin_egg_hatch_return(&mut self, scene: &mut EggHatchScene) {
        self.enable_help_for_current_playback();
        scene.flow = Flow::ReturnDispatch;
    }

    pub(super) fn draw_egg_hatch_owner(&mut self, fb: &mut FrameBuffer) -> bool {
        let Some(scene) = self.egg_hatch.take() else {
            return false;
        };
        match &scene.flow {
            Flow::FieldFade { visible, .. } => {
                self.draw(fb);
                super::field_tutor_game::blend_field(fb, *visible);
            }
            Flow::Return(returning) => {
                self.draw(fb);
                super::field_tutor_game::blend_field(fb, returning.visible);
            }
            Flow::Load(_) | Flow::NamingReturn | Flow::ReturnDispatch => fb.clear(Rgba::BLACK),
            Flow::Animation => self.draw_egg_hatch(fb, &scene),
            Flow::Naming => {
                if let Some(naming) = &scene.naming {
                    if naming.shows_previous_screen() {
                        self.draw_egg_hatch(fb, &scene);
                    } else {
                        naming.draw(fb);
                    }
                }
            }
        }
        self.egg_hatch = Some(scene);
        true
    }
}

impl EggHatchScene {
    pub(super) fn begin_palette(&mut self, delay: i32, from: u8, to: u8, color: FadeColor) {
        let obj_first = self.palette.as_ref().is_some_and(|p| !p.next_is_bg());
        self.palette = Some(PaletteFade::begin(delay, from, to, color, obj_first));
    }

    fn publish_hatch_video(&mut self) {
        self.video.ready = self.phase != 0;
        self.video.egg = self.egg_visible.then(|| self.egg.clone());
        // SortSprites is stable across callbacks: in the shards' common
        // priority/subpriority group, larger signed OAM Y comes first. Free
        // slots stay in the order left by previous sorts, behind live ones.
        self.video.shard_order.sort_by_key(|slot| {
            self.shards
                .iter()
                .find(|shard| shard.slot == *slot)
                .map_or((1, 0), |shard| {
                    let y = (56 + shard.py / 256) as u8 as i16;
                    (0, -if y >= 160 { y - 256 } else { y })
                })
        });
        self.video.shards.clear();
        for slot in self.video.shard_order {
            if let Some(shard) = self.shards.iter().find(|shard| shard.slot == slot) {
                self.video.shards.push(shard.clone());
            }
        }
        self.video.mon = self.mon_visible.then(|| {
            let scale = if self.mon_t == 0 {
                256
            } else {
                40 + 18 * (self.mon_t - 1).min(12) as i32
            };
            (self.mon_y + self.mon_y2, scale)
        });
        self.video.choice = (self.phase == 10).then_some(self.choice_cursor);
        if let Some(palette) = &self.palette {
            self.video.palette = (palette.bg_coeff(), palette.obj_coeff(), palette.color());
        }
        if let Some(message) = &mut self.message {
            message.vblank();
        }
    }
}
