//! The in-game wireless exchange from DoTradeAnim_Wireless. The clerk's script
//! remains stopped until the scene has swapped the selected slot and faded out.
use super::field_party_return::FieldReturn;
use super::*;
use firered_data::sfx as songs;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub(super) enum Phase {
    Slide = 1,
    SendMessage = 10,
    Farewell,
    Recall,
    Depart,
    BeginSendFade,
    WaitSendFade = 20,
    LoadConsole,
    WaitConsoleFade,
    ZoomOut,
    SendFlashDelay = 124,
    SendFlash,
    SendSignal,
    PanAway = 26,
    CreateLeaving,
    TravelOut,
    Offscreen = 200,
    FadeToCrossing = 29,
    WaitCrossingFade,
    EnterCrossing,
    WaitCrossingIn,
    CrossingApproach,
    White1,
    White2,
    White3,
    CreatePictures,
    MovePictures,
    CrossingExit,
    LoadArrival,
    FadeArrival,
    WaitArrivalFade,
    TravelIn,
    PanBack = 144,
    RemoveGlow,
    ReceiveSignal,
    ArrivalDelay = 46,
    CenterConsole,
    CreateReceiveFlash,
    ReceiveFlash = 50,
    ZoomIn,
    FadeToPartner,
    WaitPartnerFade = 60,
    LoadPartner,
    WaitPartnerIn,
    DropBall,
    FadeBall,
    Bounce,
    Release,
    ReceivedMessage,
    DelayCry = 167,
    WaitCry = 267,
    TakeCare = 68,
    AfterMessage,
    CheckRibbons,
    Confirmation,
    Commit,
    EndFade,
    WaitEndFade,
}

#[derive(Clone, Copy)]
pub(super) struct Moment {
    pub phase: Phase,
    pub age: u16,
}

pub(crate) struct TradeScene {
    pub(super) id: u16,
    pub(super) slot: usize,
    pub(super) frame: u32,
    pub(super) now: Moment,
    pub(super) video: Moment,
    pub(super) outgoing: String,
    pub(super) trainer: String,
    pub(super) incoming: String,
    pub(super) incoming_species: String,
    pub(super) incoming_personality: u32,
    cached_music: Option<u16>,
}

impl TradeScene {
    pub(super) fn new(game: &FireRedGame, id: u16, slot: usize) -> Self {
        let now = Moment {
            phase: Phase::Slide,
            age: 0,
        };
        let (incoming_species, incoming_personality) = game
            .trade_mon
            .as_ref()
            .map(|p| (p.mon.species.clone(), p.mon.personality))
            .or_else(|| {
                firered_data::ingame_trades::TradeDb::load()
                    .get(id)
                    .map(|t| (t.species.clone(), t.personality))
            })
            .unwrap_or_else(|| ("PIKACHU".into(), 0));
        Self {
            id,
            slot,
            frame: 0,
            now,
            video: now,
            outgoing: game
                .party
                .get(slot)
                .map(|m| m.display_name().to_owned())
                .unwrap_or_default(),
            trainer: game.script_strings[0].clone(),
            incoming: game.script_strings[2].clone(),
            incoming_species,
            incoming_personality,
            cached_music: game.sfx.current_bgm(),
        }
    }

    pub(super) fn stage(&self) -> &'static str {
        match self.now.phase {
            Phase::Confirmation => "Confirmation",
            Phase::Commit => "Commit",
            Phase::EndFade | Phase::WaitEndFade => "ReturnToField",
            _ => "Animation",
        }
    }

    // Age is relative to the callback that installed each state. A fresh
    // command, a sprite completion poll and its successor use separate CB2s.
    fn advance_after(&mut self, frames: u16, next: Phase) {
        if self.now.age >= frames {
            self.now = Moment {
                phase: next,
                age: 0,
            };
        }
    }

    fn sound(game: &mut FireRedGame, name: &str) {
        if let Some(id) = songs::id_of(name) {
            game.sfx.play(id);
        }
    }

    fn cry(game: &mut FireRedGame, mon: Option<(String, bool)>) {
        if let Some((species, false)) = mon {
            game.sfx
                .script_cry(&species, firered_data::cries::CryMode::Normal);
        }
    }

    pub(super) fn tick(&mut self, game: &mut FireRedGame, input: &InputState) -> bool {
        use Phase::*;
        self.video = self.now;
        self.frame = self.frame.saturating_add(1);
        self.now.age = self.now.age.saturating_add(1);
        let age = self.now.age;
        // The wireless halo owns its repeating sound until DestroySprite,
        // including callbacks during both palette fades.
        let halo_age = match self.now.phase {
            TravelOut => Some(age),
            Offscreen => Some(50 + age),
            FadeToCrossing => Some(95 + age),
            WaitCrossingFade => Some(96 + age),
            FadeArrival => Some(age),
            WaitArrivalFade => Some(1 + age),
            TravelIn => Some(19 + age),
            PanBack => Some(40 + age),
            _ => None,
        };
        if halo_age.is_some_and(|n| n % 10 == 9) {
            Self::sound(game, "SE_M_SWAGGER2");
        }
        if matches!(self.now.phase, SendFlash | ReceiveFlash) && age % 15 == 14 {
            Self::sound(game, "SE_M_MINIMIZE");
        }
        match self.now.phase {
            Slide => self.advance_after(61, SendMessage),
            SendMessage => {
                if age == 2 {
                    let mon = game
                        .party
                        .get(self.slot)
                        .map(|m| (m.species.clone(), m.is_egg));
                    Self::cry(game, mon);
                }
                self.advance_after(2, Farewell);
            }
            Farewell => {
                // The initial synchronous two-line printer can cross a second
                // VBlank before returning to the 80-callback farewell timer.
                let glyphs = self.outgoing.chars().count() + self.trainer.chars().count();
                self.advance_after(80 + u16::from(glyphs >= 14), Recall);
            }
            Recall => {
                if age == 21 {
                    game.sfx.play(songs::SE_BALL_OPEN);
                }
                if age == 32 {
                    game.sfx.play(songs::SE_BALL_TRADE);
                }
                self.advance_after(66, Depart);
            }
            Depart => {
                match age {
                    22 => {
                        game.sfx.play(songs::SE_BALL_BOUNCE_1);
                    }
                    43 => Self::sound(game, "SE_M_MEGA_KICK"),
                    _ => {}
                }
                self.advance_after(86, BeginSendFade);
            }
            BeginSendFade => self.advance_after(1, WaitSendFade),
            WaitSendFade => self.advance_after(22, LoadConsole),
            LoadConsole => self.advance_after(1, WaitConsoleFade),
            WaitConsoleFade => self.advance_after(18, ZoomOut),
            ZoomOut => self.advance_after(16, SendFlashDelay),
            SendFlashDelay => self.advance_after(21, SendFlash),
            SendFlash => {
                if age == 43 {
                    Self::sound(game, "SE_M_HEAL_BELL");
                }
                self.advance_after(43, SendSignal);
            }
            SendSignal => {
                if Self::signal_frame(age) == (0, true) {
                    Self::sound(game, "SE_M_HEAL_BELL");
                }
                self.advance_after(101, PanAway);
            }
            PanAway => self.advance_after(32, CreateLeaving),
            CreateLeaving => self.advance_after(1, TravelOut),
            TravelOut | Offscreen => {
                if self.now.phase == TravelOut {
                    self.advance_after(50, Offscreen);
                } else {
                    self.advance_after(45, FadeToCrossing);
                }
            }
            FadeToCrossing => self.advance_after(1, WaitCrossingFade),
            WaitCrossingFade => self.advance_after(18, EnterCrossing),
            EnterCrossing => self.advance_after(1, WaitCrossingIn),
            WaitCrossingIn => {
                if age == 18 {
                    game.sfx.play(songs::SE_WARP_OUT);
                }
                self.advance_after(18, CrossingApproach);
            }
            CrossingApproach => self.advance_after(12, White1),
            White1 => self.advance_after(1, White2),
            White2 => self.advance_after(1, White3),
            White3 => self.advance_after(1, CreatePictures),
            CreatePictures => self.advance_after(1, MovePictures),
            MovePictures => {
                if age == 50 {
                    game.sfx.play(songs::SE_WARP_IN);
                }
                self.advance_after(71, CrossingExit);
            }
            CrossingExit => self.advance_after(44, LoadArrival),
            LoadArrival => self.advance_after(18, FadeArrival),
            FadeArrival => self.advance_after(1, WaitArrivalFade),
            WaitArrivalFade => self.advance_after(18, TravelIn),
            TravelIn => self.advance_after(21, PanBack),
            PanBack => {
                if age >= 10 && Self::signal_frame(age - 10) == (0, true) {
                    Self::sound(game, "SE_M_HEAL_BELL");
                }
                self.advance_after(51, RemoveGlow);
            }
            RemoveGlow => self.advance_after(1, ReceiveSignal),
            ReceiveSignal => {
                if Self::signal_frame(age + 42) == (0, true) {
                    Self::sound(game, "SE_M_HEAL_BELL");
                }
                self.advance_after(59, ArrivalDelay);
            }
            ArrivalDelay => self.advance_after(10, CenterConsole),
            CenterConsole => self.advance_after(33, CreateReceiveFlash),
            CreateReceiveFlash => self.advance_after(1, ReceiveFlash),
            ReceiveFlash => {
                if age == 127 {
                    Self::sound(game, "SE_M_SAND_ATTACK");
                }
                self.advance_after(127, ZoomIn);
            }
            ZoomIn => self.advance_after(19, FadeToPartner),
            FadeToPartner => self.advance_after(1, WaitPartnerFade),
            WaitPartnerFade => self.advance_after(22, LoadPartner),
            LoadPartner => self.advance_after(1, WaitPartnerIn),
            WaitPartnerIn => self.advance_after(22, DropBall),
            DropBall => self.advance_after(1, FadeBall),
            FadeBall => self.advance_after(1, Bounce),
            Bounce => {
                match age {
                    19 => {
                        game.sfx.play(songs::SE_BALL_BOUNCE_1);
                    }
                    64 => Self::sound(game, "SE_BALL_BOUNCE_2"),
                    90 => Self::sound(game, "SE_BALL_BOUNCE_3"),
                    105 => Self::sound(game, "SE_BALL_BOUNCE_4"),
                    _ => {}
                }
                self.advance_after(106, Release);
            }
            Release => self.advance_after(1, ReceivedMessage),
            ReceivedMessage => self.advance_after(2, DelayCry),
            DelayCry => {
                if age == 19 {
                    game.sfx.play(songs::SE_BALL_OPEN);
                }
                if age == 61 {
                    let mon = game
                        .trade_mon
                        .as_ref()
                        .map(|p| (p.mon.species.clone(), p.mon.is_egg));
                    Self::cry(game, mon);
                }
                self.advance_after(61, WaitCry);
            }
            WaitCry => {
                if game.sfx.script_cry_finished() {
                    self.advance_after(1, TakeCare);
                }
            }
            TakeCare => {
                if age == 10 {
                    game.sfx.fanfare(songs::MUS_EVOLVED);
                }
                self.advance_after(250, AfterMessage);
            }
            AfterMessage => self.advance_after(61, CheckRibbons),
            CheckRibbons => self.advance_after(1, Confirmation),
            Confirmation => {
                if self.id == u16::MAX || input.is_just_pressed(GbButton::A) {
                    self.advance_after(1, Commit);
                }
            }
            Commit => {
                if game.finish_in_game_trade(self.id, self.slot) {
                    self.advance_after(1, EndFade);
                }
            }
            EndFade => self.advance_after(1, WaitEndFade),
            WaitEndFade if age >= 22 => {
                if let Some(id) = self.cached_music {
                    game.sfx.play_new_map_music(id);
                }
                let received = &game.party[self.slot];
                game.script_strings[0] = received.display_name().to_owned();
                game.script_strings[1] =
                    firered_data::pokedex::species_display_name(&received.species).to_owned();
                game.enable_help_for_current_playback();
                if self.id == u16::MAX {
                    game.script_overlay = None;
                    game.finish_link_trade_scene(self.slot);
                } else {
                    game.script_overlay = Some(ScriptOverlay::TradeReturn(Return::default()));
                }
                return true;
            }
            WaitEndFade => {}
        }
        false
    }

    pub(super) fn signal_frame(age: u16) -> (usize, bool) {
        let mut index = age;
        for pair in firered_data::ingame_trades::graphics::Art::SignalSteps
            .bytes()
            .chunks_exact(2)
        {
            if pair[1] == 0xff {
                break;
            }
            let duration = u16::from(pair[1]) + 1;
            if index < duration {
                return (usize::from(pair[0]), index == 0);
            }
            index -= duration;
        }
        (16, false)
    }
}

#[derive(Default)]
pub(crate) struct Return {
    local: Option<FieldReturn>,
    hold: u8,
}

enum EntryStage {
    FieldFade {
        fade: crate::fade::PaletteFade,
        visible: (u8, u8),
    },
    Load {
        state: u8,
        hold: u8,
    },
    Start,
}

pub(crate) struct Entry {
    id: u16,
    slot: usize,
    stage: EntryStage,
}

impl Entry {
    fn new(id: u16, slot: usize) -> Self {
        Self {
            id,
            slot,
            stage: EntryStage::FieldFade {
                fade: crate::fade::PaletteFade::begin(
                    0,
                    0,
                    16,
                    crate::fade::FadeColor::Black,
                    false,
                ),
                visible: (0, 0),
            },
        }
    }

    pub(super) fn debug(&self) -> serde_json::Value {
        match &self.stage {
            EntryStage::FieldFade { fade, visible } => serde_json::json!({
                "stage": "FieldFade",
                "active": fade.active(),
                "visible": visible,
            }),
            EntryStage::Load { state, hold } => serde_json::json!({
                "stage": "Load",
                "state": state,
                "hold": hold,
            }),
            EntryStage::Start => serde_json::json!({ "stage": "Start" }),
        }
    }
}

impl Return {
    pub(super) fn local_state(&self) -> Option<u8> {
        self.local.as_ref().map(|loader| loader.state)
    }
}

impl FireRedGame {
    pub(super) fn begin_in_game_trade(&mut self, id: u16, slot: usize) {
        self.script_lock = true;
        self.help.disable();
        self.native_field_tasks
            .pool
            .create(crate::field_tasks::Function::InGameTrade, 10);
        self.script_overlay = Some(ScriptOverlay::TradeEntry(Entry::new(id, slot)));
    }

    pub(super) fn run_in_game_trade_field_task(&mut self, id: u8) {
        let ready = matches!(
            &self.script_overlay,
            Some(ScriptOverlay::TradeEntry(Entry {
                stage: EntryStage::FieldFade { fade, .. },
                ..
            })) if !fade.active()
        );
        if ready {
            self.native_free_field_message_windows();
            if let Some(ScriptOverlay::TradeEntry(entry)) = &mut self.script_overlay {
                entry.stage = EntryStage::Load { state: 0, hold: 0 };
            }
            self.native_field_tasks.pool.destroy(id);
        }
    }

    pub(super) fn tick_trade_entry_field_fade(&mut self) {
        if let Some(ScriptOverlay::TradeEntry(Entry {
            stage: EntryStage::FieldFade { fade, .. },
            ..
        })) = &mut self.script_overlay
        {
            fade.tick();
        }
    }

    pub(super) fn trade_entry_field_coeffs(&self) -> Option<(u8, u8)> {
        if let Some(ScriptOverlay::TradeEntry(Entry {
            stage: EntryStage::FieldFade { visible, .. },
            ..
        })) = &self.script_overlay
        {
            Some(*visible)
        } else {
            None
        }
    }

    pub(super) fn trade_entry_owns_callback(&self) -> bool {
        matches!(
            &self.script_overlay,
            Some(ScriptOverlay::TradeEntry(Entry {
                stage: EntryStage::Load { .. } | EntryStage::Start,
                ..
            }))
        )
    }

    pub(super) fn tick_trade_entry(&mut self) {
        let Some(ScriptOverlay::TradeEntry(mut entry)) = self.script_overlay.take() else {
            return;
        };
        if !self.help_outer_sound_frame_started {
            self.sfx.begin_frame();
        }
        self.help_outer_sound_frame_started = false;
        match &mut entry.stage {
            EntryStage::FieldFade { .. } => unreachable!("field owns Task_InGameTrade"),
            EntryStage::Load { state, hold } => {
                if *hold > 0 {
                    *hold -= 1;
                    self.sfx.finish_interrupted_callback_frame();
                    self.script_overlay = Some(ScriptOverlay::TradeEntry(entry));
                    return;
                }
                match *state {
                    0 => {
                        self.native_field_tasks.reset();
                        super::field_party_return::reset_field_palette_projection(self);
                        *state = 5;
                        *hold = 2;
                    }
                    5..=10 => *state += 1,
                    11 => {
                        if let Some(trade) = firered_data::ingame_trades::TradeDb::load().get(entry.id)
                        {
                            let offered = self
                                .party
                                .get(entry.slot)
                                .map(|m| m.display_name().to_string())
                                .unwrap_or_default();
                            self.script_strings[0] = trade.ot_name.clone();
                            self.script_strings[1] = offered;
                            self.script_strings[2] = trade.nickname.clone();
                        }
                        *state = 12;
                    }
                    _ => entry.stage = EntryStage::Start,
                }
                self.tick_play_time();
                self.sfx.finish_frame();
                self.script_overlay = Some(ScriptOverlay::TradeEntry(entry));
            }
            EntryStage::Start => {
                let scene = TradeScene::new(self, entry.id, entry.slot);
                self.sfx.play_new_map_music(firered_data::sfx::MUS_EVOLUTION);
                self.script_overlay = Some(ScriptOverlay::Trade(scene));
                self.tick_play_time();
                self.sfx.finish_frame();
            }
        }
    }

    pub(super) fn trade_return_vblank(&mut self) {
        match &mut self.script_overlay {
            Some(ScriptOverlay::TradeEntry(Entry {
                stage: EntryStage::FieldFade { fade, visible },
                ..
            })) => {
                *visible = (fade.bg_coeff(), fade.obj_coeff());
                return;
            }
            Some(ScriptOverlay::TradeReturn(_)) => {}
            _ => return,
        }
        if let Some(ScriptOverlay::TradeReturn(mut returning)) = self.script_overlay.take() {
            if let Some(loader) = &mut returning.local {
                loader.vblank(self);
            }
            self.script_overlay = Some(ScriptOverlay::TradeReturn(returning));
        }
    }

    pub(super) fn tick_trade_return(&mut self) {
        let Some(ScriptOverlay::TradeReturn(mut returning)) = self.script_overlay.take() else {
            unreachable!()
        };
        if !self.help_outer_sound_frame_started {
            self.sfx.begin_frame();
        }
        self.help_outer_sound_frame_started = false;
        if returning.hold > 0 {
            returning.hold -= 1;
            self.sfx.finish_interrupted_callback_frame();
        } else {
            if let Some(loader) = &mut returning.local {
                let previous = loader.state;
                if loader.step(self) {
                    self.tick_play_time();
                    self.sfx.finish_frame();
                    return;
                }
                if previous != loader.state {
                    returning.hold = FieldReturn::loader_hold(previous, self.map.name());
                }
            } else {
                returning.local = Some(FieldReturn::new());
            }
            self.tick_play_time();
            self.sfx.finish_frame();
        }
        self.script_overlay = Some(ScriptOverlay::TradeReturn(returning));
    }

    pub(super) fn draw_trade_return(&mut self, fb: &mut FrameBuffer) -> bool {
        if self.trade_entry_owns_callback() {
            fb.clear(Rgba::BLACK);
            return true;
        }
        if !matches!(self.script_overlay, Some(ScriptOverlay::TradeReturn(_))) {
            return false;
        }
        let Some(ScriptOverlay::TradeReturn(returning)) = self.script_overlay.take() else {
            unreachable!()
        };
        if let Some(loader) = returning.local.as_ref().filter(|loader| loader.state >= 5) {
            self.draw_restored_field(fb, loader.visible);
        } else {
            fb.clear(Rgba::BLACK);
        }
        self.script_overlay = Some(ScriptOverlay::TradeReturn(returning));
        true
    }
}
