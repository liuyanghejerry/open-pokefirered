//! Non-link single battle opening. The director borrows the shared battle
//! resources and Game task pool; completion comes from the actual controllers.
use super::{
    battle_bridge::{NativeSendout, Stage as SendoutStage},
    Battle,
};
use crate::{battle_sendout as sendout, battle_text, field_tasks::FieldTasks, sfx::SfxBus};
use dotzuki_engine::render::FrameBuffer;
use firered_data::{Growth, Pokedex};

pub(super) struct Runtime {
    stage: Stage,
    initialization: sendout::Initialization,
    read_battler: u8,
    awaiting_data: bool,
    animation: u8,
    entry: u8,
    reveal: Option<super::ghost_intro::Script>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    InitVideo,
    StartBattle,
    Begin,
    GetMonData,
    PrepareSlide,
    DrawTrainers,
    DrawSummary,
    Challenge,
    WildText,
    GhostReveal,
    OpponentText,
    OpponentThrow,
    RecordSeen,
    PlayerText,
    PlayerThrow,
    Finish,
}

impl Battle {
    pub(super) fn single_opening_initializing(&self) -> bool {
        self.native_sendout
            .as_ref()
            .and_then(|n| n.opening.as_ref())
            .is_some_and(|o| matches!(o.stage, Stage::InitVideo | Stage::StartBattle))
    }

    pub(super) fn initialize_wild_held_item(&mut self, pokedex: &Pokedex, flags: u32) {
        let empty = [None, None];
        let items = pokedex.species(&self.enemy.species)
            .map(|species| &species.wild_held_items).unwrap_or(&empty);
        if let Some(slot) = firered_data::battle::wild_held_item::select_slot(
            flags, items[0] == items[1], || self.rng.next(0x1_0000) as u16,
        ) {
            self.enemy.held_item = items[slot].clone();
        }
    }

    /// Field admission configures the ordinary controller; Oak's lab keeps
    /// its distinct first-battle controller and lesson timeline.
    pub(crate) fn connect_native_trainer_opening(
        &mut self,
        animation: u8,
        entry: u8,
        flags: sendout::NativeFlags,
    ) -> bool {
        #[cfg(target_os = "none")]
        {
            let _ = (animation, entry, flags);
            return false;
        }
        #[cfg(not(target_os = "none"))]
        {
            if !self.is_trainer
                || self.has_first_battle_tutorial()
                || self.old_man
                || self.pokedude.is_some()
            {
                return false;
            }
            self.connect_native_opening(animation, entry, flags);
            true
        }
    }

    pub(crate) fn connect_native_wild_opening(
        &mut self,
        animation: u8,
        entry: u8,
        flags: sendout::NativeFlags,
    ) -> bool {
        #[cfg(target_os = "none")]
        {
            let _ = (animation, entry, flags);
            return false;
        }
        #[cfg(not(target_os = "none"))]
        {
            // The two teaching controllers have distinct battle openings.
            if self.is_trainer
                || self.old_man
                || self.pokedude.is_some()
                || flags.0 & (1 | 2 | 0x40 | 0x200 | 0x800 | 0x10000) != 0
            {
                return false;
            }
            self.native_sendout_enabled = true;
            self.connect_native_opening(animation, entry, flags);
            true
        }
    }

    fn connect_native_opening(&mut self, animation: u8, entry: u8, flags: sendout::NativeFlags) {
        assert!(self.native_sendout.is_none());
        // Encounter admission owns battle types; display/record IDs do not.
        assert!(!flags.double() && !flags.multi());
        let mut owner = sendout::Opening::new(
            flags,
            [0, 1, 2, 3],
            [
                self.origin.first().copied().unwrap_or(0) as u8,
                self.enemy_slot,
                0,
                0,
            ],
            u8::from(self.player_female),
        );
        owner.state.terrain = self.terrain;
        owner.state.icons = self.studio_icons.clone();
        owner.state.safari_balls = self.bag.count("SAFARI_BALL") as u8;
        if self.safari {
            owner.state.kinds[0] = sendout::Kind::Safari;
        }
        self.party_tray = None;
        self.tray_pending = None;
        self.message.clear();
        self.typing = false;
        self.native_sendout_flags = flags.0;
        self.native_sendout = Some(Box::new(NativeSendout {
            owner,
            stage: SendoutStage::Opening,
            opening: Some(Runtime {
                stage: Stage::InitVideo,
                initialization: Default::default(),
                read_battler: 0,
                awaiting_data: false,
                animation,
                entry,
                reveal: (flags.ghost() && !flags.ghost_without_scope()).then(Default::default),
            }),
            task_tail_pending: false,
            task_passes: 0,
            capture_request: None,
            capture_result_pending: false,
            safari_count_pending: false,
            general_request: None,
            stat_change_request: None,
            stat_change_active: false,
            host_connected: true,
        }));
    }

    /// Loading callbacks own these frames. Do not also execute ordinary
    /// BattleMainCB2 text, palette and task tails during initialization.
    pub(crate) fn native_single_opening_startup(
        &mut self,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        pokedex: &Pokedex,
        seen: &[String],
        caught: &[String],
    ) -> bool {
        let Some(o) = self
            .native_sendout
            .as_ref()
            .and_then(|n| n.opening.as_ref())
        else {
            return false;
        };
        let growth = pokedex.growth();
        match o.stage {
            Stage::InitVideo => {
                let entry = o.entry;
                tasks.reset(); // CB2_InitBattleInternal, once at the admission boundary.
                self.sendout_host(tasks, sfx, &growth, seen, caught)
                    .unwrap()
                    .initialize_video(entry, super::user_frame_type());
                // CB2_InitBattleInternal: after video setup, before the
                // startup/data controllers read the enemy. Never roll at
                // field generation or again while the opening is waiting.
                self.initialize_wild_held_item(pokedex, self.native_sendout_flags);
                self.native_sendout
                    .as_mut()
                    .unwrap()
                    .opening
                    .as_mut()
                    .unwrap()
                    .stage = Stage::StartBattle;
            }
            Stage::StartBattle => {
                let mut init = std::mem::take(
                    &mut self
                        .native_sendout
                        .as_mut()
                        .unwrap()
                        .opening
                        .as_mut()
                        .unwrap()
                        .initialization,
                );
                let done = self
                    .sendout_host(tasks, sfx, &growth, seen, caught)
                    .unwrap()
                    .initialization_frame(&mut init);
                let o = self
                    .native_sendout
                    .as_mut()
                    .unwrap()
                    .opening
                    .as_mut()
                    .unwrap();
                o.initialization = init;
                if done {
                    o.stage = Stage::Begin;
                }
            }
            _ => return false,
        }
        true
    }

    fn opening_print(&mut self, page: battle_text::trainer_intro::Page) -> u8 {
        let text = battle_text::trainer_intro::single(
            page,
            &self.trainer_name,
            self.player.display_name(),
            self.enemy.display_name(),
        );
        self.opening_print_text(text)
    }

    fn opening_print_text(&mut self, text: battle_text::double_intro::Text) -> u8 {
        self.message = text.display.split('\n').map(str::to_owned).collect();
        self.install_native_raw(text.id, text.raw);
        self.typing = true;
        let state = &mut self.native_sendout.as_mut().unwrap().owner.state;
        state.exec_mask |= 1 << text.battler;
        state.completed_mask &= !(1 << text.battler);
        state.controllers[usize::from(text.battler)] = sendout::Controller::WaitTextPrinter;
        text.battler
    }

    pub(super) fn native_single_opening_main(
        &mut self,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) -> bool {
        let native = self.native_sendout.as_ref().unwrap();
        let opening = native.opening.as_ref().unwrap();
        let stage = opening.stage;
        let mut issued = 0;
        if native.owner.state.exec_mask == 0
            || (stage == Stage::GetMonData && !opening.awaiting_data)
        {
            let next = match stage {
                Stage::InitVideo | Stage::StartBattle => unreachable!("loading CB2 owns startup"),
                Stage::Begin => Stage::GetMonData,
                Stage::GetMonData => {
                    let o = self
                        .native_sendout
                        .as_mut()
                        .unwrap()
                        .opening
                        .as_mut()
                        .unwrap();
                    if o.awaiting_data {
                        o.read_battler += 1;
                        o.awaiting_data = false;
                        if o.read_battler == 2 {
                            Stage::PrepareSlide
                        } else {
                            Stage::GetMonData
                        }
                    } else {
                        let b = o.read_battler;
                        o.awaiting_data = true;
                        self.sendout_host(tasks, sfx, growth, seen, caught)
                            .unwrap()
                            .command_get_mon_data(b);
                        Stage::GetMonData
                    }
                }
                Stage::PrepareSlide => {
                    let terrain = opening.animation;
                    self.sendout_host(tasks, sfx, growth, seen, caught)
                        .unwrap()
                        .command_intro_slide(terrain);
                    Stage::DrawTrainers
                }
                Stage::DrawTrainers => {
                    let state = &mut self.native_sendout.as_mut().unwrap().owner.state;
                    let player = state.mon_data[0]
                        .take()
                        .expect("player GetMonData acknowledgement");
                    // Safari's BattlePokemon is unused; retain the field party
                    // rather than install its dummy response as a real battler.
                    if !self.safari {
                        self.player = player;
                    }
                    self.enemy = state.mon_data[1]
                        .take()
                        .expect("opponent GetMonData acknowledgement");
                    self.player_status = super::primary_status(self.player.status);
                    self.enemy_status = super::primary_status(self.enemy.status);
                    self.record_single_switch_hp();
                    let picture = self.trainer_pic.clone();
                    let mut host = self.sendout_host(tasks, sfx, growth, seen, caught).unwrap();
                    // The original checks the entry exec flags before emitting
                    // either draw command; only the active opponent is seen.
                    host.initial_draw_seen(1, 0);
                    host.command_draw_trainer(0, None);
                    if host.state.flags.trainer() {
                        host.command_draw_trainer(1, picture.as_deref());
                    } else {
                        host.command_load_wild_mon(1);
                    }
                    issued |= 3;
                    Stage::DrawSummary
                }
                Stage::DrawSummary => {
                    let mut host = self.sendout_host(tasks, sfx, growth, seen, caught).unwrap();
                    if host.state.flags.trainer() {
                        for b in [0, 1] {
                            host.command_draw_party_summary(b, 0x80);
                            issued |= 1 << b;
                        }
                        Stage::Challenge
                    } else {
                        Stage::WildText
                    }
                }
                Stage::WildText => {
                    let concealed = native.owner.state.flags.ghost_without_scope();
                    let reveal = opening.reveal.is_some();
                    issued |= 1
                        << self.opening_print_text(if concealed {
                            battle_text::wild_intro::concealed_ghost()
                        } else if reveal {
                            battle_text::wild_intro::ghost_page(
                                battle_text::wild_intro::GhostPage::Appeared,
                            )
                        } else {
                            battle_text::wild_intro::text(self.enemy.display_name())
                        });
                    if reveal {
                        Stage::GhostReveal
                    } else {
                        Stage::PlayerText
                    }
                }
                Stage::GhostReveal => {
                    use super::ghost_intro::Command;
                    let command = self
                        .native_sendout
                        .as_mut()
                        .unwrap()
                        .opening
                        .as_mut()
                        .unwrap()
                        .reveal
                        .as_mut()
                        .unwrap()
                        .step();
                    match command {
                        Command::Print(page) => {
                            issued |= 1
                                << self
                                    .opening_print_text(battle_text::wild_intro::ghost_page(page));
                            Stage::GhostReveal
                        }
                        Command::PlayAnimation => {
                            // B_ANIM_SILPH_SCOPED is an explicit exception to
                            // HITMARKER_NO_ANIMATIONS, so always issue it.
                            self.sendout_host(tasks, sfx, growth, seen, caught)
                                .unwrap()
                                .command_ghost_unveil(1);
                            issued |= 2;
                            Stage::GhostReveal
                        }
                        Command::Continue => Stage::GhostReveal,
                        Command::End => Stage::PlayerText,
                    }
                }
                Stage::Challenge => {
                    issued |= 1 << self.opening_print(battle_text::trainer_intro::Page::Challenge);
                    Stage::OpponentText
                }
                Stage::OpponentText => {
                    issued |= 1 << self.opening_print(battle_text::trainer_intro::Page::Opponent);
                    Stage::OpponentThrow
                }
                Stage::OpponentThrow | Stage::PlayerThrow => {
                    let (b, kind) = if stage == Stage::OpponentThrow {
                        (1, sendout::Kind::Opponent)
                    } else {
                        (
                            0,
                            if self.safari {
                                sendout::Kind::Safari
                            } else {
                                sendout::Kind::Player
                            },
                        )
                    };
                    let mut host = self.sendout_host(tasks, sfx, growth, seen, caught).unwrap();
                    host.state.exec_mask |= 1 << b;
                    host.state.completed_mask &= !(1 << b);
                    host.command_intro_throw(b, kind);
                    issued |= 1 << b;
                    if stage == Stage::OpponentThrow {
                        Stage::RecordSeen
                    } else {
                        Stage::Finish
                    }
                }
                Stage::RecordSeen => {
                    self.sendout_host(tasks, sfx, growth, seen, caught)
                        .unwrap()
                        .initial_draw_seen(1, 0);
                    Stage::PlayerText
                }
                Stage::PlayerText => {
                    if !self.safari {
                        issued |= 1 << self.opening_print(battle_text::trainer_intro::Page::Player);
                    }
                    Stage::PlayerThrow
                }
                Stage::Finish => {
                    assert!(
                        tasks.pool.slots.iter().all(|t| !t.active),
                        "opening controllers release their tasks"
                    );
                    let native = self.native_sendout.as_mut().unwrap();
                    self.low_hp_song = native.owner.state.low_hp_song[0];
                    native.opening = None;
                    native.stage = SendoutStage::Done;
                    self.clear_native_text();
                    self.bounce_t = Some(0);
                    // Keep the existing first-turn weather/ability owner.
                    self.open_action_menu_or_abilities();
                    return true;
                }
            };
            self.native_sendout
                .as_mut()
                .unwrap()
                .opening
                .as_mut()
                .unwrap()
                .stage = next;
        }
        // A command's installed wait controller starts on the next CB1.
        // GetMonData's command handler itself runs in this same pass.
        for b in 0..2 {
            if issued & (1 << b) != 0 {
                continue;
            }
            let state = &mut self.native_sendout.as_mut().unwrap().owner.state;
            if state.controllers[b as usize] == sendout::Controller::WaitTextPrinter {
                let text = self.native_text.as_mut().expect("opening printer");
                text.controller();
                if text.complete() {
                    state.exec_mask &= !(1 << b);
                    state.completed_mask |= 1 << b;
                    state.controllers[b as usize] = sendout::Controller::RunCommand;
                }
            } else {
                self.sendout_host(tasks, sfx, growth, seen, caught)
                    .unwrap()
                    .run_controller(b);
            }
        }
        true
    }

    pub(crate) fn take_single_opening_seen(&mut self) -> Vec<(String, u32)> {
        self.native_sendout
            .as_mut()
            .filter(|n| n.opening.is_some())
            .map_or_else(Vec::new, |n| {
                n.owner
                    .state
                    .pending_seen
                    .drain(..)
                    .map(|(_, species, pid)| (species, pid))
                    .collect()
            })
    }

    pub(super) fn draw_native_single_opening(&self, fb: &mut FrameBuffer) -> bool {
        let Some(native) = self.native_sendout.as_ref().filter(|n| n.opening.is_some()) else {
            return false;
        };
        native.owner.draw_objects(fb);
        if let Some(text) = &self.native_text {
            text.draw(fb, |c| c);
        }
        true
    }

    pub(crate) fn trainer_opening_debug(&self) -> Option<serde_json::Value> {
        self.is_trainer
            .then(|| self.single_opening_debug())
            .flatten()
    }

    pub(super) fn ghost_intro_script(&self) -> Option<[u16; 2]> {
        self.native_sendout
            .as_ref()?
            .opening
            .as_ref()?
            .reveal
            .as_ref()
            .map(|s| s.observation())
    }

    pub(crate) fn single_opening_debug(&self) -> Option<serde_json::Value> {
        let n = self.native_sendout.as_ref()?;
        let o = n.opening.as_ref()?;
        Some(serde_json::json!({"stage":format!("{:?}",o.stage),
            "ghost_script":o.reveal.as_ref().map(|r|r.observation()),
            "initialization":[o.initialization.state,o.initialization.sprites,o.initialization.battler],
            "read_battler":o.read_battler,"awaiting_data":o.awaiting_data,
            "background":n.owner.intro_background_debug(),"party_summary":n.owner.party_summary_debug(),
            "mon_count":n.owner.sprites.slots.iter().filter(|s|s.in_use&&s.image_bank.is_some()).count(),
            "mon_hidden":(0..2).map(|b|n.owner.live_battler_sprite(b).is_none_or(|id|n.owner.sprites.slot(id).invisible)).collect::<Vec<_>>(),
            "native":self.native_sendout_debug(),"text":self.native_text_debug()}))
    }
}
