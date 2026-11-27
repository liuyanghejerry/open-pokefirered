//! Pokémon Center escalator warp and metatile cycler (`src/field_effect.c`:
//! 1323-1587, `src/special_field_anim.c`:19-209).
//!
//! Hardware runs two coupled tasks:
//! - Priority-0 `Task_DrawEscalator`, cycling the 3×3 metatile neighborhood
//!   around the escalator warp tile across 7 section passes in RAM and calling
//!   `DrawWholeMapView()` on the 8th pass (`state == 0`) to commit each stage
//!   atomically to BG tilemaps.
//! - Priority-10 `Task_EscalatorWarpFieldEffect` (outgoing) and priority-0
//!   `Task_EscalatorWarpInFieldEffect` (incoming, ahead of `Task_DrawEscalator`
//!   in the task list so `IsEscalatorMoving()` observes the settled stage 2
//!   before the next draw pass sets `tDrawingEscalator = TRUE`).

use super::*;

const ESCALATOR_STAGES: usize = 3;
const LAST_ESCALATOR_STAGE: usize = ESCALATOR_STAGES - 1;
const MAPGRID_COLLISION_MASK: u16 = 0x0C00;

const BOTTOM_NEXT_RAIL: [u16; ESCALATOR_STAGES] = [0x308, 0x30A, 0x2D0];
const BOTTOM_RAIL: [u16; ESCALATOR_STAGES] = [0x309, 0x30B, 0x2D1];
const BOTTOM_NEXT: [u16; ESCALATOR_STAGES] = [0x310, 0x312, 0x2D8];
const BOTTOM: [u16; ESCALATOR_STAGES] = [0x311, 0x313, 0x2D9];
const TOP_NEXT: [u16; ESCALATOR_STAGES] = [0x2E3, 0x316, 0x314];
const TOP: [u16; ESCALATOR_STAGES] = [0x2E4, 0x317, 0x315];
const TOP_NEXT_RAIL: [u16; ESCALATOR_STAGES] = [0x2EB, 0x31E, 0x31C];

#[derive(Clone, Copy, Debug)]
pub(super) struct EscalatorDrawTask {
    state: u8,
    transition_stage: usize,
    going_up: bool,
    drawing: bool,
    player_x: i32,
    player_y: i32,
    /// `MapGridSetMetatileIdAt` writes `gBackupMapLayout` first; VRAM only
    /// updates when `DrawWholeMapView()` runs at `state == 0`.
    staged: [[u16; 3]; 3],
}

impl EscalatorDrawTask {
    pub(super) fn start(map: &mut GameMap, player_x: i32, player_y: i32, going_up: bool) -> Self {
        let mut staged = [[0u16; 3]; 3];
        let (w, h) = (map.map_width() as i32, map.map_height() as i32);
        for (i, row) in staged.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                let (x, y) = (player_x - 1 + j as i32, player_y - 1 + i as i32);
                if x >= 0 && y >= 0 && x < w && y < h {
                    *cell = map.block_at(x, y);
                }
            }
        }
        let mut task = Self {
            state: 0,
            transition_stage: 0,
            going_up,
            drawing: false,
            player_x,
            player_y,
            staged,
        };
        // `CreateEscalatorTask` invokes `Task_DrawEscalator` once immediately.
        task.tick(map);
        task
    }

    fn set_section(&mut self, map: &GameMap, ids: &[u16; ESCALATOR_STAGES], mask: u16) {
        let (w, h) = (map.map_width() as i32, map.map_height() as i32);
        let stage = self.transition_stage;
        for i in 0..3usize {
            for j in 0..3usize {
                let (x, y) = (self.player_x - 1 + j as i32, self.player_y - 1 + i as i32);
                if x < 0 || y < 0 || x >= w || y >= h {
                    continue;
                }
                let block = self.staged[i][j];
                let id = block & 0x03FF;
                if !self.going_up {
                    if ids[stage] == id {
                        let next = if stage != LAST_ESCALATOR_STAGE {
                            ids[stage + 1]
                        } else {
                            ids[0]
                        };
                        self.staged[i][j] = (block & 0xF000) | mask | next;
                    }
                } else if ids[LAST_ESCALATOR_STAGE - stage] == id {
                    let next = if stage != LAST_ESCALATOR_STAGE {
                        ids[1 - stage]
                    } else {
                        ids[LAST_ESCALATOR_STAGE]
                    };
                    self.staged[i][j] = (block & 0xF000) | mask | next;
                }
            }
        }
    }

    pub(super) fn tick(&mut self, map: &mut GameMap) {
        self.drawing = true;
        match self.state {
            0 => self.set_section(map, &BOTTOM_NEXT_RAIL, 0),
            1 => self.set_section(map, &BOTTOM_RAIL, 0),
            2 => self.set_section(map, &BOTTOM_NEXT, MAPGRID_COLLISION_MASK),
            3 => self.set_section(map, &BOTTOM, 0),
            4 => self.set_section(map, &TOP_NEXT, MAPGRID_COLLISION_MASK),
            5 => self.set_section(map, &TOP, 0),
            6 => self.set_section(map, &TOP_NEXT_RAIL, 0),
            _ => {}
        }
        self.state = (self.state + 1) & 7;
        if self.state == 0 {
            let (w, h) = (map.map_width() as i32, map.map_height() as i32);
            for (i, row) in self.staged.iter().enumerate() {
                for (j, &block) in row.iter().enumerate() {
                    let (x, y) = (self.player_x - 1 + j as i32, self.player_y - 1 + i as i32);
                    if x >= 0 && y >= 0 && x < w && y < h {
                        map.set_block(x, y, block);
                    }
                }
            }
            self.transition_stage = (self.transition_stage + 1) % ESCALATOR_STAGES;
            self.drawing = false;
        }
    }

    /// `IsEscalatorMoving` (`src/special_field_anim.c:197-209`).
    pub(super) fn is_moving(&self) -> bool {
        if !self.drawing {
            self.transition_stage != LAST_ESCALATOR_STAGE
        } else {
            true
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EscalatorPhase {
    OutWaitHeld,
    OutSlideBeforeFade,
    OutSlideAndFade,
    OutLoadMap(u8),
    InInit,
    InSlide,
    InWaitStop,
    InWaitFace,
}

#[derive(Clone, Debug)]
pub(super) struct EscalatorWarpTask {
    phase: EscalatorPhase,
    /// Outgoing: `true` for 1F `MB_UP_ESCALATOR`, `false` for 2F `MB_DOWN_ESCALATOR`.
    /// Incoming: `true` when arriving on 2F `MB_DOWN_ESCALATOR`, `false` on 1F.
    going_up: bool,
    step: i16,
    sub: i16,
    draw: Option<EscalatorDrawTask>,
    fade: Option<crate::fade::PaletteFade>,
}

impl EscalatorWarpTask {
    fn started(going_up: bool, draw: EscalatorDrawTask) -> Self {
        Self {
            phase: EscalatorPhase::OutWaitHeld,
            going_up,
            step: 0,
            sub: 0,
            draw: Some(draw),
            fade: None,
        }
    }
}

/// Hardware `Escalator_AnimatePlayerGoingDown` (`(0x84, 0x94)`, negative Y =
/// up-left, used when `data[1] == 1` on `MB_UP_ESCALATOR` and on 1F arrival)
/// vs `Escalator_AnimatePlayerGoingUp` (`(0x7c, 0x76)`, positive Y = down-left,
/// used when `data[1] == 0` on `MB_DOWN_ESCALATOR` and on 2F arrival).
pub(crate) fn escalator_step_offset(step: i16, upper_left_angles: bool) -> (i16, i16) {
    let (x_angle, y_angle) = if upper_left_angles {
        (0x84u8, 0x94u8)
    } else {
        (0x7cu8, 0x76u8)
    };
    (
        crate::battle::sin_scaled(x_angle.wrapping_add(64), i32::from(step)) as i16,
        crate::battle::sin_scaled(y_angle, i32::from(step)) as i16,
    )
}

/// Outgoing offset at `frame` (`up = true` on 1F `MB_UP_ESCALATOR` rides
/// up-left via `(0x84, 0x94)`; `up = false` on 2F `MB_DOWN_ESCALATOR` rides
/// down-left via `(0x7c, 0x76)`).
pub(crate) fn escalator_offset(frame: u32, up: bool) -> (i16, i16) {
    let n = (frame / 2).min(4) as i16;
    escalator_step_offset(n, up)
}

/// Incoming offset on 1F (`MB_UP_ESCALATOR`, angles `(0x84, 0x94)`).
pub(crate) fn escalator_arrival_offset(frame: u32) -> (i16, i16) {
    escalator_arrival_offset_for(frame, false)
}

/// Incoming offset for `down_escalator` (`true` on 2F `MB_DOWN_ESCALATOR` uses
/// `(0x7c, 0x76)`; `false` on 1F `MB_UP_ESCALATOR` uses `(0x84, 0x94)`).
pub(crate) fn escalator_arrival_offset_for(frame: u32, down_escalator: bool) -> (i16, i16) {
    let n = 16 - (frame / 2).min(16) as i16;
    escalator_step_offset(n, !down_escalator)
}

impl FireRedGame {
    pub(super) fn escalator_loading(&self) -> bool {
        matches!(
            &self.warp_anim,
            Some(WarpAnim {
                kind: WarpKind::Escalator { task },
                ..
            }) if matches!(task.phase, EscalatorPhase::OutLoadMap(_))
        )
    }

    pub(super) fn escalator_field_fade(&self) -> Option<(crate::fade::FadeColor, u8, u8)> {
        let Some(WarpAnim {
            kind: WarpKind::Escalator { task },
            weather_fade: None,
            ..
        }) = &self.warp_anim
        else {
            return None;
        };
        let fade = task.fade.as_ref()?;
        Some((fade.color(), fade.bg_coeff(), fade.obj_coeff()))
    }

    fn quest_log_on_escalator_warp(&mut self, incoming: bool) {
        if let Some(q) = &mut self.quest_log_playback {
            q.set_escalator_pause(!incoming);
        } else if let Some(actions) = self
            .quest_log_recording
            .as_mut()
            .and_then(|r| r.actions_mut())
        {
            if incoming {
                actions.escalator_in();
            } else {
                actions.escalator_out();
            }
        }
    }

    /// `DoEscalatorWarp` (`src/field_fadetransition.c:591-595`) + first pass of
    /// `Task_EscalatorWarpFieldEffect` (`EscalatorWarpEffect_1`,
    /// `src/field_effect.c:1338-1346`).
    pub(super) fn start_escalator_warp(&mut self, warp: &WarpEvent, up: bool) {
        let Some(dest) = self.resolve_warp_dest(warp) else {
            return;
        };
        let padding = self.warp_destination.0[3];
        self.warp_destination =
            Self::native_warp_data(&dest.0, dest.1, dest.2, warp.dest_warp_id as u8 as i8);
        self.warp_destination.0[3] = padding;
        self.freeze_rope_field();
        self.camera_locked = true;
        self.camera_object = None;
        let (px, py) = self.actor.tile();
        let draw = EscalatorDrawTask::start(&mut self.map, px, py, up);
        self.quest_log_on_escalator_warp(false);
        self.warp_anim = Some(WarpAnim {
            kind: WarpKind::Escalator {
                task: EscalatorWarpTask::started(up, draw),
            },
            stage: 0,
            frame: 0,
            door: (px, py),
            dest,
            dest_warp_id: warp.dest_warp_id as u8 as i8,
            offset: (0, 0),
            forest: None,
            weather_fade: None,
        });
    }

    pub(super) fn advance_warp_escalator(&mut self, w: &mut WarpAnim, mut task: EscalatorWarpTask) {
        use firered_data::movement::{Dir, Instruction};
        match task.phase {
            EscalatorPhase::OutWaitHeld
            | EscalatorPhase::OutSlideBeforeFade
            | EscalatorPhase::OutSlideAndFade => {
                // Priority-0 `Task_DrawEscalator` runs ahead of priority-10
                // `Task_EscalatorWarpFieldEffect`.
                if let Some(d) = &mut task.draw {
                    d.tick(&mut self.map);
                }
                match task.phase {
                    EscalatorPhase::OutWaitHeld => {
                        if self.turn_beat == 0
                            && self.held_state(ObjectSlotOwner::Player)
                                != Some(HeldMovement::Running)
                        {
                            self.clear_finished_held_owner(ObjectSlotOwner::Player);
                            let dir = match self.actor.facing() {
                                Direction::Down => Dir::Down,
                                Direction::Up => Dir::Up,
                                Direction::Left => Dir::Left,
                                Direction::Right => Dir::Right,
                            };
                            self.start_player_held_movement(Instruction::Face(dir));
                            task.step = 0;
                            task.sub = 0;
                            task.phase = EscalatorPhase::OutSlideBeforeFade;
                            self.sfx.play(firered_data::sfx::SE_ESCALATOR);
                        }
                    }
                    EscalatorPhase::OutSlideBeforeFade => {
                        let want = escalator_step_offset(task.step, task.going_up);
                        self.actor.nudge(
                            (want.0 - w.offset.0) as f32,
                            (want.1 - w.offset.1) as f32,
                        );
                        w.offset = want;
                        task.sub += 1;
                        if task.sub & 1 != 0 {
                            task.step += 1;
                        }
                        if task.step > 3 {
                            self.rope_fade_old_music();
                            let color = self.set_warp_fade_out_color(&w.dest.0);
                            task.fade =
                                Some(crate::fade::PaletteFade::begin(0, 0, 16, color, false));
                            self.screen_fade = None;
                            task.phase = EscalatorPhase::OutSlideAndFade;
                            w.stage = 1;
                            w.frame = 0;
                        }
                    }
                    EscalatorPhase::OutSlideAndFade => {
                        let want = escalator_step_offset(task.step, task.going_up);
                        self.actor.nudge(
                            (want.0 - w.offset.0) as f32,
                            (want.1 - w.offset.1) as f32,
                        );
                        w.offset = want;
                        task.sub += 1;
                        if task.sub & 1 != 0 {
                            task.step += 1;
                        }
                        if task.fade.as_ref().is_some_and(|f| !f.active())
                            && self.sfx.map_music_stopped()
                        {
                            // `WarpIntoMap` -> `CB2_LoadMap` (1) -> `CB2_DoChangeMap` (1)
                            // -> `CB2_LoadMap2` (10) holds 12 black VBlanks before
                            // `CB2_Overworld` runs `Task_EscalatorWarpInFieldEffect`.
                            task.draw = None;
                            task.fade = None;
                            self.fade_level = 0.0;
                            task.phase = EscalatorPhase::OutLoadMap(10);
                            w.kind = WarpKind::Escalator { task };
                            return;
                        }
                    }
                    _ => unreachable!(),
                }
                if let Some(fade) = task.fade.as_mut() {
                    fade.tick();
                    self.fade_level = 0.0;
                }
                w.kind = WarpKind::Escalator { task };
            }
            EscalatorPhase::OutLoadMap(rem) => {
                if rem > 0 {
                    task.phase = EscalatorPhase::OutLoadMap(rem - 1);
                    w.kind = WarpKind::Escalator { task };
                    return;
                }
                let (map, x, y) = w.dest.clone();
                self.enter_map_at_warp(&map, x, y, w.dest_warp_id);
                w.offset = (0, 0);
                // `FieldCB_EscalatorWarpIn` runs inside `CB2_LoadMap2` while
                // `gPaletteFade.bufferTransferDisabled` is still TRUE, so the
                // first palette step runs on the next `CB2_Overworld` callback.
                w.weather_fade = crate::fade::WeatherFadeIn::for_weather(
                    crate::field_weather::weather_name(self.field_weather),
                );
                task.fade = w.weather_fade.is_none().then(|| {
                    crate::fade::PaletteFade::begin_native_unstepped(
                        0,
                        16,
                        0,
                        crate::fade::FadeColor::Black,
                        false,
                    )
                });
                self.screen_fade = None;
                self.fade_color = (0.0, 0.0, 0.0);
                self.fade_level = if w.weather_fade.is_some() { 1.0 } else { 0.0 };
                self.freeze_rope_field();
                task.phase = EscalatorPhase::InInit;
                w.stage = 2;
                w.frame = 0;
                w.kind = WarpKind::Escalator { task };
            }
            EscalatorPhase::InInit
            | EscalatorPhase::InSlide
            | EscalatorPhase::InWaitStop
            | EscalatorPhase::InWaitFace => {
                // `Task_EscalatorWarpInFieldEffect` (priority 0, created first)
                // runs its `while` loop ahead of `Task_DrawEscalator`.
                loop {
                    let cont = match task.phase {
                        EscalatorPhase::InInit => {
                            self.center_camera();
                            self.camera.update(0.0);
                            self.camera_locked = true;
                            self.camera_object = None;
                            self.set_player_facing(Direction::Right);
                            self.clear_finished_held_owner(ObjectSlotOwner::Player);
                            self.start_player_held_movement(Instruction::Face(Dir::Right));
                            let (px, py) = self.actor.tile();
                            let down_esc = self.map.behavior_at(px, py) == MB_DOWN_ESCALATOR;
                            task.going_up = down_esc;
                            task.step = 16;
                            task.sub = 0;
                            task.draw =
                                Some(EscalatorDrawTask::start(&mut self.map, px, py, down_esc));
                            // `EscalatorWarpInEffect_1` returns TRUE, so `_2`/`_4`
                            // applies the initial amplitude-16 offset immediately.
                            let want = escalator_step_offset(task.step, !task.going_up);
                            self.actor.nudge(
                                (want.0 - w.offset.0) as f32,
                                (want.1 - w.offset.1) as f32,
                            );
                            w.offset = want;
                            task.phase = EscalatorPhase::InSlide;
                            false
                        }
                        EscalatorPhase::InSlide => {
                            let want = escalator_step_offset(task.step, !task.going_up);
                            self.actor.nudge(
                                (want.0 - w.offset.0) as f32,
                                (want.1 - w.offset.1) as f32,
                            );
                            w.offset = want;
                            task.sub += 1;
                            if task.sub & 1 != 0 {
                                task.step -= 1;
                            }
                            if task.step == 0 {
                                self.actor
                                    .nudge(-(w.offset.0 as f32), -(w.offset.1 as f32));
                                w.offset = (0, 0);
                                task.phase = EscalatorPhase::InWaitStop;
                            }
                            false
                        }
                        EscalatorPhase::InWaitStop => {
                            if task.draw.as_ref().is_some_and(EscalatorDrawTask::is_moving) {
                                false
                            } else {
                                task.draw = None;
                                task.phase = EscalatorPhase::InWaitFace;
                                true
                            }
                        }
                        EscalatorPhase::InWaitFace => {
                            if self.held_state(ObjectSlotOwner::Player)
                                != Some(HeldMovement::Running)
                            {
                                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                                self.camera_locked = false;
                                self.camera_object = None;
                                self.center_camera();
                                self.camera.update(0.0);
                                self.unfreeze_npcs();
                                self.script_lock = false;
                                self.script_lock_all = false;
                                self.script_lock_owner = None;
                                self.start_warp_exit_walk(Direction::Right);
                                self.quest_log_on_escalator_warp(true);
                                self.fade_level = 0.0;
                                w.stage = 5;
                                return;
                            }
                            false
                        }
                        _ => unreachable!(),
                    };
                    if !cont {
                        break;
                    }
                }
                if let Some(d) = &mut task.draw {
                    d.tick(&mut self.map);
                }
                if let Some(weather) = w.weather_fade.as_mut() {
                    self.fade_level = weather.tick() as f32 / 16.0;
                } else if let Some(fade) = task.fade.as_mut() {
                    fade.tick();
                    self.fade_level = 0.0;
                    if !fade.active() {
                        task.fade = None;
                    }
                }
                w.kind = WarpKind::Escalator { task };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render::{FrameBuffer, Rgba};
    use dotzuki_engine::render_config::RenderConfig;

    #[test]
    fn escalator_warp_holds_load_map_black_vblanks_and_separates_bg_obj_fade_banks() {
        let mut g = FireRedGame::new("CeladonCity_PokemonCenter_1F").unwrap();
        g.enter_map("CeladonCity_PokemonCenter_1F", 2, 6);
        g.actor.place(2, 6, Direction::Left);
        g.player_elevation =
            Some(firered_data::field_objects::FieldElevationSnapshot::from_template(4, (2, 6)));
        for _ in 0..20 {
            g.update(&InputState::new());
        }
        for _ in 0..20 {
            let mut left = InputState::new();
            left.begin_frame();
            left.press(GbButton::Left);
            g.update(&left);
            if g.warp_anim.is_some() {
                break;
            }
        }
        assert!(matches!(
            g.warp_anim.as_ref().map(|w| &w.kind),
            Some(WarpKind::Escalator { .. })
        ));
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        let mut black_frames = 0usize;
        let mut saw_bank_split = false;
        for _ in 0..140 {
            g.update(&InputState::new());
            if let Some(fade) = g.escalator_field_fade() {
                if fade.1 != fade.2 {
                    saw_bank_split = true;
                }
            }
            g.draw(&mut fb);
            if fb.data.chunks_exact(4).all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0) {
                black_frames += 1;
            }
            if g.warp_anim.is_none() && g.exploration_menu_available() {
                break;
            }
        }
        assert_eq!(g.map.name(), "CeladonCity_PokemonCenter_2F");
        assert_eq!(
            black_frames, 20,
            "8 fade-end/init black VBlanks + 12 CB2_LoadMap black VBlanks"
        );
        assert!(saw_bank_split, "escalator fade separates BG and OBJ banks");
    }

    #[test]
    fn start_menu_party_roundtrip_and_naming_return_fade_banks_match_hardware() {
        let mut g = FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
        g.enter_map("ViridianCity_PokemonCenter_1F", 7, 4);
        g.party = vec![firered_data::pokedex::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            5,
            &["SCRATCH"],
        )];
        g.set_flag("FLAG_SYS_POKEMON_GET");
        for _ in 0..20 {
            g.update(&InputState::new());
        }
        let mut start = InputState::new();
        start.begin_frame();
        start.press(GbButton::Start);
        g.update(&start);
        for _ in 0..10 {
            g.update(&InputState::new());
        }
        assert_eq!(
            g.menu.as_ref().map(|m| m.state),
            Some(crate::battle::MenuState::Root)
        );
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        g.update(&a);
        assert_eq!(
            g.menu.as_ref().and_then(|m| m.menu_entry),
            Some(crate::battle::MenuEntry::FadeOut(
                crate::battle::EntryPage::Party
            ))
        );
        let mut entry_black = 0usize;
        for _ in 0..60 {
            if let Some(m) = g.menu.as_ref() {
                if m.fade_y() == 16 {
                    entry_black += 1;
                }
                if m.state == crate::battle::MenuState::Party && m.menu_entry.is_none() {
                    break;
                }
            }
            g.update(&InputState::new());
        }
        assert!(
            (28..=31).contains(&entry_black),
            "M650 Party load holds black for 28..=31 frames: {entry_black}"
        );

        // FieldNaming Return walks ReturnToFieldLocal 0..4 and uses banked BG/OBJ fade.
        g.menu = None;
        g.begin_field_naming(NameTarget::Party(0), ScriptEngine::Native);
        for _ in 0..40 {
            g.update(&InputState::new());
        }
        let mut start_ok = InputState::new();
        start_ok.begin_frame();
        start_ok.press(GbButton::Start);
        g.update(&start_ok);
        let mut a_ok = InputState::new();
        a_ok.begin_frame();
        a_ok.press(GbButton::A);
        g.update(&a_ok);
        let mut stages = Vec::new();
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        for _ in 0..80 {
            if let Some(n) = g.field_naming.as_ref() {
                let d = n.debug();
                if let Some(s) = d["field_return"]["stage"].as_u64() {
                    stages.push(s);
                }
            }
            g.draw(&mut fb);
            g.update(&InputState::new());
            if g.field_naming.is_none() {
                break;
            }
        }
        assert_eq!(&stages[..5], &[0, 1, 2, 3, 4]);
    }
}
