//! Non-link trainer-double opening: actual text/OBJ/controller completion.
//! Background slide, text, trainers and release callbacks share the same owner.
use super::{DPhase, DoubleBattle};
use crate::{
    battle_sendout as sendout,
    battle_text::{self, double_intro::Page},
    field_tasks::FieldTasks,
    mail_message::Sound,
    sfx::SfxBus,
};
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::InputState;
use firered_data::Growth;

#[derive(Default)]
pub(super) struct Runtime {
    connected: bool,
    pub(super) complete: bool,
    active: Option<Session>,
    seen: Vec<(String, u32)>,
    terrain: Option<(u8, u8)>,
}
struct Session {
    owner: sendout::Opening,
    stage: Stage,
    init: sendout::Initialization,
    read_battler: u8,
    awaiting_data: bool,
    text: Option<battle_text::Message>,
    display: String,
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
    OpponentText,
    OpponentThrow,
    RecordSeen,
    PlayerText,
    PlayerThrow,
    Finish,
}

impl DoubleBattle {
    pub(crate) fn configure_opening_terrain(&mut self, animation: u8, entry: u8) {
        self.opening.terrain = Some((animation, entry));
    }

    fn connect_native_opening(&mut self) {
        if self.opening.connected {
            return;
        }
        self.opening.connected = true;
        if !matches!(self.phase, DPhase::Intro) {
            return;
        }
        let flags = 9 | if self
            .trainer_id
            .as_deref()
            .is_some_and(|id| id.starts_with("TOWER_"))
        {
            1 << 19
        } else {
            0
        };
        let mut owner = sendout::Opening::new(
            sendout::NativeFlags(flags),
            [0, 1, 2, 3],
            [
                self.slot_party_index[0] as u8,
                self.enemy_party_slots[0],
                self.slot_party_index[1] as u8,
                self.enemy_party_slots[1],
            ],
            u8::from(self.player_female),
        );
        owner.state.terrain = self.terrain;
        owner.state.icons = self.studio_icons.clone();
        self.party_tray = None;
        self.sendout = [None, None];
        self.pending_second_cry = [None, None];
        self.opening.active = Some(Session {
            owner,
            stage: Stage::InitVideo,
            init: Default::default(),
            read_battler: 0,
            awaiting_data: false,
            text: None,
            display: String::new(),
        });
    }

    fn opening_host<'a>(
        &'a mut self,
        tasks: &'a mut FieldTasks,
        sfx: &'a mut SfxBus,
        growth: &'a Growth,
        seen: &'a [String],
        caught: &'a [String],
    ) -> sendout::Host<'a> {
        let session = self.opening.active.as_mut().expect("opening scene");
        let mut player: Vec<_> = self.player_party.iter().collect();
        for slot in 0..2 {
            player[self.slot_party_index[slot]] = &self.player[slot].mon;
        }
        let mut enemy = vec![&self.enemy[0].mon; 2 + self.enemy_bench.len()];
        for slot in 0..2 {
            enemy[usize::from(self.enemy_party_slots[slot])] = &self.enemy[slot].mon;
        }
        for (&index, mon) in self.enemy_bench_slots.iter().zip(&self.enemy_bench) {
            enemy[usize::from(index)] = mon;
        }
        sendout::Host {
            state: &mut session.owner.state,
            sprites: &mut session.owner.sprites,
            palettes: &mut session.owner.palettes,
            tasks,
            sfx,
            mons: sendout::LiveParty { player, enemy },
            growth,
            dex_seen: seen,
            dex_caught: caught,
        }
    }

    fn opening_text(&mut self, page: Page) -> u8 {
        let text = battle_text::double_intro::text(
            page,
            &self.trainer_name,
            [
                self.player[0].mon.display_name(),
                self.player[1].mon.display_name(),
            ],
            [
                self.enemy[0].mon.display_name(),
                self.enemy[1].mon.display_name(),
            ],
        );
        let session = self.opening.active.as_mut().unwrap();
        let mut message = battle_text::Message::from_raw(
            text.id,
            text.raw,
            battle_text::Policy {
                text_speed: self.text_speed,
                ..Default::default()
            },
        );
        if let Some(previous) = &session.text {
            message.reuse_window(previous);
        }
        session.text = Some(message);
        session.display = text.display;
        let b = text.battler;
        session.owner.state.exec_mask |= 1 << b;
        session.owner.state.completed_mask &= !(1 << b);
        session.owner.state.controllers[usize::from(b)] = sendout::Controller::WaitTextPrinter;
        b
    }

    fn opening_record_seen(&mut self) {
        for mon in &self.enemy {
            self.opening
                .seen
                .push((mon.mon.species.clone(), mon.mon.personality));
        }
    }

    /// CB2_InitBattleInternal/CB2_HandleStartBattle own these frames. In
    /// particular, the BattleMainCB2 palette/task tail must not run as well.
    pub(crate) fn native_opening_startup(
        &mut self,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) -> bool {
        self.connect_native_opening();
        let Some(stage) = self.opening.active.as_ref().map(|s| s.stage) else {
            return false;
        };
        match stage {
            Stage::InitVideo => {
                let fallback = if self.terrain < 10 { self.terrain } else { 8 };
                let (_, entry) = self.opening.terrain.unwrap_or((fallback, fallback));
                self.opening_host(tasks, sfx, growth, seen, caught)
                    .initialize_double_video(entry, crate::battle::user_frame_type());
                self.opening.active.as_mut().unwrap().stage = Stage::StartBattle;
            }
            Stage::StartBattle => {
                let mut init = std::mem::take(&mut self.opening.active.as_mut().unwrap().init);
                let done = self
                    .opening_host(tasks, sfx, growth, seen, caught)
                    .initialization_frame(&mut init);
                let session = self.opening.active.as_mut().unwrap();
                session.init = init;
                if done {
                    session.stage = Stage::Begin;
                }
            }
            _ => return false,
        }
        true
    }

    fn install_opening_mon_data(&mut self) {
        for id in 0..4 {
            let mon = self.opening.active.as_mut().unwrap().owner.state.mon_data[id]
                .take()
                .expect("DrawTrainers requires each GetMonData response");
            let target = if id & 1 == 0 {
                &mut self.player[id / 2]
            } else {
                &mut self.enemy[id / 2]
            };
            target.install_initial_mon_data(mon);
        }
    }

    /// BattleMainCB1: director first, then ascending controllers. An emitted
    /// command runs its handler once; its installed wait runs next frame.
    pub(crate) fn native_opening_main(
        &mut self,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) -> bool {
        self.connect_native_opening();
        let Some(session) = &self.opening.active else {
            return false;
        };
        let stage = session.stage;
        let mut issued = 0u32;
        if session.owner.state.exec_mask == 0
            || (stage == Stage::GetMonData && !session.awaiting_data)
        {
            let next = match stage {
                Stage::InitVideo | Stage::StartBattle => unreachable!("loading CB2 owns startup"),
                Stage::Begin => {
                    // Rule construction owns BattleStartClearSetData's empty
                    // battle banks; CB1 now starts the actual data requests.
                    Stage::GetMonData
                }
                Stage::GetMonData => {
                    let session = self.opening.active.as_mut().unwrap();
                    if session.awaiting_data {
                        session.read_battler += 1;
                        session.awaiting_data = false;
                        if session.read_battler == 4 {
                            Stage::PrepareSlide
                        } else {
                            Stage::GetMonData
                        }
                    } else {
                        let b = session.read_battler;
                        session.awaiting_data = true;
                        self.opening_host(tasks, sfx, growth, seen, caught)
                            .command_get_mon_data(b);
                        // Run this handler in the same CB1, then let the
                        // director observe its acknowledgement next frame.
                        Stage::GetMonData
                    }
                }
                Stage::PrepareSlide => {
                    let fallback = if self.terrain < 10 { self.terrain } else { 8 };
                    let (animation, _) = self.opening.terrain.unwrap_or((fallback, fallback));
                    self.opening_host(tasks, sfx, growth, seen, caught)
                        .command_intro_slide(animation);
                    Stage::DrawTrainers
                }
                Stage::DrawTrainers => {
                    self.install_opening_mon_data();
                    self.opening_record_seen();
                    let picture = self.trainer_pic.clone();
                    let mut h = self.opening_host(tasks, sfx, growth, seen, caught);
                    for b in [0, 1] {
                        h.command_draw_trainer(b, picture.as_deref());
                        issued |= 1 << b;
                    }
                    Stage::DrawSummary
                }
                Stage::DrawSummary => {
                    // The script emits foe then player, but the controller
                    // array executes player then foe. Allocation follows CB1.
                    let mut h = self.opening_host(tasks, sfx, growth, seen, caught);
                    for b in [0, 1] {
                        h.command_draw_party_summary(b, 0x80);
                        issued |= 1 << b;
                    }
                    Stage::Challenge
                }
                Stage::Challenge => {
                    issued |= 1 << self.opening_text(Page::Challenge);
                    Stage::OpponentText
                }
                Stage::OpponentText => {
                    issued |= 1 << self.opening_text(Page::Opponent);
                    Stage::OpponentThrow
                }
                Stage::OpponentThrow | Stage::PlayerThrow => {
                    let (b, kind) = if stage == Stage::OpponentThrow {
                        (1, sendout::Kind::Opponent)
                    } else {
                        (0, sendout::Kind::Player)
                    };
                    let mut h = self.opening_host(tasks, sfx, growth, seen, caught);
                    h.state.exec_mask |= 1 << b;
                    h.state.completed_mask &= !(1 << b);
                    h.command_intro_throw(b, kind);
                    issued |= 1 << b;
                    if stage == Stage::OpponentThrow {
                        Stage::RecordSeen
                    } else {
                        Stage::Finish
                    }
                }
                Stage::RecordSeen => {
                    self.opening_record_seen();
                    Stage::PlayerText
                }
                Stage::PlayerText => {
                    issued |= 1 << self.opening_text(Page::Player);
                    Stage::PlayerThrow
                }
                Stage::Finish => {
                    assert!(
                        tasks.pool.slots.iter().all(|t| !t.active),
                        "intro controllers must release their tasks before first-turn events"
                    );
                    let session = self.opening.active.take().unwrap();
                    self.low_hp_song = [
                        session.owner.state.low_hp_song[0],
                        session.owner.state.low_hp_song[2],
                    ];
                    self.intro_last = Some(session.display);
                    self.retain_opening_resources(session.owner);
                    self.messages
                        .drain(0..self.intro_pages.min(self.messages.len()));
                    self.opening.complete = true;
                    self.begin_initial_entry();
                    return true;
                }
            };
            self.opening.active.as_mut().unwrap().stage = next;
        }
        for b in 0..4 {
            if issued & (1 << b) != 0 {
                continue;
            }
            let session = self.opening.active.as_mut().unwrap();
            if session.owner.state.controllers[usize::from(b)]
                == sendout::Controller::WaitTextPrinter
            {
                let text = session.text.as_mut().expect("opening printer");
                text.controller();
                if text.complete() {
                    session.owner.state.exec_mask &= !(1 << b);
                    session.owner.state.completed_mask |= 1 << b;
                    session.owner.state.controllers[usize::from(b)] =
                        sendout::Controller::RunCommand;
                }
            } else {
                self.opening_host(tasks, sfx, growth, seen, caught)
                    .run_controller(b);
            }
        }
        true
    }

    pub(crate) fn has_native_opening(&self) -> bool {
        self.opening.active.is_some()
    }
    pub(super) fn native_opening_text(&self) -> Option<String> {
        self.opening.active.as_ref().map(|s| s.display.clone())
    }

    pub(crate) fn native_opening_sprite_tail(
        &mut self,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) {
        if self.has_native_opening() {
            self.opening_host(tasks, sfx, growth, seen, caught)
                .cb2_sprites_and_oam();
        }
    }
    pub(crate) fn native_opening_printer(
        &mut self,
        input: &InputState,
        se_playing: bool,
    ) -> Vec<Sound> {
        self.opening
            .active
            .as_mut()
            .and_then(|s| s.text.as_mut())
            .map_or_else(Vec::new, |text| text.printer(input, se_playing))
    }
    pub(crate) fn native_opening_palette_tail(&mut self) {
        if let Some(s) = &mut self.opening.active {
            s.owner.palettes.update();
        }
    }
    pub(crate) fn native_opening_task(
        &mut self,
        id: u8,
        function: sendout::TaskFunction,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        growth: &Growth,
        seen: &[String],
        caught: &[String],
    ) {
        self.opening_host(tasks, sfx, growth, seen, caught)
            .task_callback(id, function);
    }
    pub(crate) fn opening_initializing(&self) -> bool {
        (!self.opening.connected && matches!(self.phase, DPhase::Intro))
            || self
                .opening
                .active
                .as_ref()
                .is_some_and(|o| matches!(o.stage, Stage::InitVideo | Stage::StartBattle))
    }

    pub(crate) fn native_opening_vblank(&mut self) {
        if let Some(s) = &mut self.opening.active {
            s.owner.vblank();
            if let Some(text) = &mut s.text {
                text.vblank();
            }
        }
    }
    pub(crate) fn take_opening_seen(&mut self) -> Vec<(String, u32)> {
        std::mem::take(&mut self.opening.seen)
    }
    pub(super) fn draw_native_opening(&self, fb: &mut FrameBuffer) -> bool {
        let Some(s) = &self.opening.active else {
            return false;
        };
        s.owner.draw_objects(fb);
        if let Some(text) = &s.text {
            text.draw(fb, |c| c);
        }
        true
    }
    pub(crate) fn native_opening_debug(&self) -> Option<serde_json::Value> {
        self.opening.active.as_ref().map(|s|serde_json::json!({"stage":format!("{:?}",s.stage),"exec":s.owner.state.exec_mask,
            "initialization":[s.init.state,s.init.sprites,s.init.battler],
            "read_battler":s.read_battler,"awaiting_data":s.awaiting_data,
            "mon_data":s.owner.state.mon_data.iter().map(|p|p.as_ref().map(|m|serde_json::json!({"species":m.species,"hp":m.hp,"moves":m.moves,"pid":m.personality}))).collect::<Vec<_>>(),
            "healthboxes":s.owner.state.healthbox_sprites.iter().map(|&id|{let t=s.owner.sprites.slot(id);serde_json::json!({"id":id,"in_use":t.in_use,"x":t.x,"y":t.y,"tile":t.tile_num,"invisible":t.invisible})}).collect::<Vec<_>>(),
            "background":s.owner.intro_background_debug(),
            "party_indexes":s.owner.state.party_indexes,
            "controllers":s.owner.state.controllers.iter().map(|c|format!("{c:?}")).collect::<Vec<_>>(),
            "ball_active":s.owner.state.health.iter().map(|h|h.ball_active).collect::<Vec<_>>(),
            "mon_count":s.owner.sprites.slots.iter().filter(|s|s.in_use&&s.image_bank.is_some()).count(),
            "mon_hidden":(0..4).map(|b|s.owner.live_battler_sprite(b).is_none_or(|id|s.owner.sprites.slot(id).invisible)).collect::<Vec<_>>(),
            "party_summary":s.owner.party_summary_debug(),"text":s.text.as_ref().map(|t|t.projection()),"display":s.display,
            "trainers":s.owner.state.mon_sprites[..2].iter().map(|&id|{let t=s.owner.sprites.slot(id);serde_json::json!({"id":id,"in_use":t.in_use,"bank":t.image_bank,"x":t.x,"x2":t.x2,"palette":t.palette,"picture":t.affine_param})}).collect::<Vec<_>>()
        }))
    }
}
