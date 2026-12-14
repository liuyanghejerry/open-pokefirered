use super::*;
use crate::navigation::Intent;

impl FireRedGame {
    pub(super) fn navigation_available(&self) -> bool {
        cfg!(feature="click-navigation")
            && self.save_dialog.is_none()
            && self.dialogue.is_none()
            && self.shop.is_none()
            && self.poke_heal.is_none()
            && self.pc_menu.is_none()
            && self.menu.is_none()
            && self.warp_anim.is_none()
            && self.script_run.is_none()
            && !self.field_controls_locked()
            && self.movements.is_empty()
            && self.battle.is_none()
            && self.double_battle.is_none()
            && self.intro.is_none()
            && self.new_game.is_none()
            && self.credits.is_none()
            && self.diploma.is_none()
            && self.multichoice.is_none()
            && self.notice.is_none()
            && self.name_entry.is_none()
            && self.sight_anim.is_none()
            && self.encounter_intro.is_none()
            && self.trainer_intro.is_none()
            && self.script_overlay.is_none()
            && self.evolution_scene.is_none()
            && self.egg_hatch.is_none()
            && self.slots.is_none()
            && self.fishing.is_none()
            && self.easy_chat.is_none()
            && self.profile_chat.is_none()
            && self.mail_view.is_none()
            && self.pouch.is_none()
            && self.elevator_menu.is_none()
            && !self.berry_rankings
            && self.whiteout_text.is_none()
            && self.whiteout_blackout.is_none()
            && self.current_push.is_none()
            && self.stop_surf.is_none()
            && !self.link.owns_callback()
    }

    /// Framebuffer coordinates, resolved immediately against the drawn camera.
    /// A request made during a step replaces its destination after that step.
    pub fn click_to_move(&mut self, x: f32, y: f32) -> bool {
        if !cfg!(feature="click-navigation") {self.cancel_navigation();return false;}
        if !self.navigation_available()
            || !x.is_finite()
            || !y.is_finite()
            || !(0.0..SCREEN_W as f32).contains(&x)
            || !(0.0..SCREEN_H as f32).contains(&y)
        {
            return false;
        }
        let (sx, sy) = self.field_shake.pan();
        let cam_rx = firered_data::platform::round_f32_i32(self.camera.position.x) as f32;
        let cam_ry = firered_data::platform::round_f32_i32(self.camera.position.y) as f32;
        let mut target = (
            firered_data::platform::floor_f32_i32((x + cam_rx + sx as f32) / MT as f32),
            firered_data::platform::floor_f32_i32((y + cam_ry + sy as f32) / MT as f32),
        );
        let wx = x + cam_rx + sx as f32;
        let wy = y + cam_ry + sy as f32;
        // NPC sprites extend above their occupied tile. Match their drawn
        // pixels so clicking a head selects the speaker, not the ground behind.
        let npc_hit = self.npcs.iter().enumerate().rev().find_map(|(i, npc)| {
            if npc.hidden {
                return None;
            }
            let (_, sheet) = self
                .sprites
                .iter()
                .find(|(name, _)| *name == npc.sprite_name)?;
            let (frame, flip) = self.npc_sheet_frame(npc, sheet);
            if frame == usize::MAX {
                return None;
            }
            let (fw, fh) = sheet.frame_size();
            let fx = firered_data::platform::floor_f32_i32(wx) - firered_data::platform::round_f32_i32(npc.px);
            let fy = firered_data::platform::floor_f32_i32(wy) - firered_data::platform::round_f32_i32(npc.py + npc.jump_z as f32) + sheet.lift();
            if fx < 0 || fy < 0 || fx >= fw as i32 || fy >= fh as i32 {
                return None;
            }
            let fx = if flip {
                fw - 1 - fx as usize
            } else {
                fx as usize
            };
            (sheet.pixel(frame, fx, fy as usize).a != 0).then_some(i)
        });
        let intent = if let Some(i) = npc_hit.or_else(|| {
            self.npcs
                .iter()
                .position(|n| !n.hidden && n.tile() == target)
        }) {
            target = self.npcs[i].tile();
            Intent::Npc(i)
        } else {
            // The upper half of a two-tile door is also a door hit.
            let below = (target.0, target.1 + 1);
            if self.events.warp_at(below.0, below.1).is_some()
                && matches!(
                    self.map.behavior_at(below.0, below.1),
                    MB_WARP_DOOR | MB_CAVE_DOOR
                )
                && self.map.is_blocked(target.0, target.1)
            {
                target = below;
            }
            // Wide exit carpets may register neighboring floor cells as aliases
            // of their directional center. Clicking any alias uses that center.
            if let Some(warp) = self.events.warp_at(target.0, target.1) {
                if self.map.behavior_at(target.0, target.1) == 0
                    && !self.map.is_blocked(target.0, target.1)
                {
                    if let Some(center) = self.events.warps.iter().find(|other| {
                        other.dest_map_name == warp.dest_map_name
                            && other.dest_warp_id == warp.dest_warp_id
                            && other.x.abs_diff(target.0) + other.y.abs_diff(target.1) == 1
                            && arrow_warp_direction(self.map.behavior_at(other.x, other.y))
                                .is_some()
                    }) {
                        target = (center.x, center.y);
                    }
                }
            }
            let behavior = self.map.behavior_at(target.0, target.1);
            if let Some(dir) = arrow_warp_direction(behavior)
                .filter(|_| self.events.warp_at(target.0, target.1).is_some())
            {
                Intent::StepWarp(dir)
            } else if self.events.warp_at(target.0, target.1).is_some()
                && (self.map.is_blocked(target.0, target.1)
                    || matches!(
                        behavior,
                        MB_WARP_DOOR
                            | MB_CAVE_DOOR
                            | MB_UP_ESCALATOR
                            | MB_DOWN_ESCALATOR
                            | MB_UP_RIGHT_STAIR_WARP
                            | MB_DOWN_RIGHT_STAIR_WARP
                            | MB_UP_LEFT_STAIR_WARP
                            | MB_DOWN_LEFT_STAIR_WARP
                    ))
            {
                Intent::Enter
            } else if self.events.bg_at(target.0, target.1).is_some()
                || firered_data::metatile_texts::for_behavior(behavior, true).is_some()
                || matches!(behavior, MB_CABLE_CLUB_WIRELESS_MONITOR | MB_BATTLE_RECORDS)
            {
                Intent::Interact
            } else {
                Intent::Walk
            }
        };
        if !self.navigation_in_bounds(target) {
            return false;
        }
        self.cancel_navigation();
        self.navigation.target = Some(target);
        self.navigation.intent = intent;
        true
    }

    pub fn cancel_navigation(&mut self) {
        self.navigation = Default::default();
    }

    pub fn navigation_target(&self) -> Option<(i32, i32)> {
        if !cfg!(feature="click-navigation") {return None;}
        self.navigation.target
    }

    /// Only return an approach that the existing interaction handler can use.
    fn navigation_facing(&self, from: (i32, i32), target: (i32, i32)) -> Option<Direction> {
        let delta = (target.0 - from.0, target.1 - from.1);
        let across_counter = matches!(self.navigation.intent, Intent::Npc(_))
            && matches!(delta, (0, -2) | (0, 2) | (-2, 0) | (2, 0))
            && self
                .map
                .behavior_at(from.0 + delta.0 / 2, from.1 + delta.1 / 2)
                == MB_COUNTER
            && !self
                .npcs
                .iter()
                .any(|n| !n.hidden && n.tile() == (from.0 + delta.0 / 2, from.1 + delta.1 / 2));
        let delta = if across_counter {
            (delta.0 / 2, delta.1 / 2)
        } else {
            delta
        };
        let dir = match delta {
            (0, -1) => Direction::Up,
            (0, 1) => Direction::Down,
            (-1, 0) => Direction::Left,
            (1, 0) => Direction::Right,
            _ => return None,
        };
        let behavior = self.map.behavior_at(target.0, target.1);
        let allowed = match self.navigation.intent {
            Intent::Enter => match behavior {
                MB_WARP_DOOR | MB_CAVE_DOOR => dir == Direction::Up,
                MB_UP_RIGHT_STAIR_WARP | MB_DOWN_RIGHT_STAIR_WARP => dir == Direction::Right,
                MB_UP_LEFT_STAIR_WARP | MB_DOWN_LEFT_STAIR_WARP => dir == Direction::Left,
                _ => true,
            },
            Intent::Interact => {
                if matches!(behavior, MB_CABLE_CLUB_WIRELESS_MONITOR | MB_BATTLE_RECORDS) {
                    dir == Direction::Up
                } else {
                    firered_data::metatile_texts::for_behavior(behavior, true)
                        .is_none_or(|row| !row.north_only || dir == Direction::Up)
                }
            }
            _ => true,
        };
        allowed.then_some(dir)
    }

    pub(super) fn navigation_button(&mut self) -> Option<GbButton> {
        if !cfg!(feature="click-navigation") {self.cancel_navigation();return None;}
        if self.actor.is_moving() || self.ledge_hop.is_some() {
            return None;
        }
        let mut target = self.navigation.target?;
        if let Intent::Npc(i) = self.navigation.intent {
            let Some(npc) = self.npcs.get(i).filter(|n| !n.hidden) else {
                self.cancel_navigation();
                return None;
            };
            target = npc.tile();
            self.navigation.target = Some(target);
            if npc.walking_to.is_some() {
                return None;
            }
        }
        let walk = matches!(self.navigation.intent, Intent::Walk | Intent::StepWarp(_));
        let result = if walk {
            crate::navigation::first_direction(self.actor.tile(), target, |from, dir| {
                self.navigation_transition(from, dir, target)
            })
        } else {
            crate::navigation::first_direction_matching(
                self.actor.tile(),
                |from| self.navigation_facing(from, target).is_some(),
                |from, dir| self.navigation_transition(from, dir, target),
            )
        };
        let dir = match result {
            Ok(Some(dir)) => dir,
            Ok(None) if matches!(self.navigation.intent, Intent::Walk) => {
                self.navigation.target = None;
                return None;
            }
            Ok(None) => {
                if self.turn_beat > 0 || self.player_in_place.is_some() {
                    return None;
                }
                let dir = match self.navigation.intent {
                    Intent::StepWarp(dir) => dir,
                    _ => self.navigation_facing(self.actor.tile(), target)?,
                };
                self.actor.set_facing(dir);
                if matches!(self.navigation.intent, Intent::Interact | Intent::Npc(_)) {
                    self.cancel_navigation();
                    return Some(GbButton::A);
                }
                self.navigation.attempts += 1;
                if self.navigation.attempts > 32 {
                    self.cancel_navigation();
                    self.navigation.failure = Some((target, 45));
                    return None;
                }
                dir
            }
            Err(()) => {
                self.cancel_navigation();
                self.navigation.failure = Some((target, 45));
                return None;
            }
        };
        Some(match dir {
            Direction::Up => GbButton::Up,
            Direction::Down => GbButton::Down,
            Direction::Left => GbButton::Left,
            Direction::Right => GbButton::Right,
        })
    }

    fn navigation_in_bounds(&self, (x, y): (i32, i32)) -> bool {
        x >= 0 && y >= 0 && x < self.map.map_width() as i32 && y < self.map.map_height() as i32
    }

    pub(super) fn navigation_transition(
        &self,
        from: (i32, i32),
        dir: Direction,
        goal: (i32, i32),
    ) -> Option<(i32, i32)> {
        // Do not use a doorway/stair warp as an intermediate route tile.
        if self.events.warps.iter().any(|w| (w.x, w.y) == from) && from != self.actor.tile() {
            return None;
        }
        let (dx, dy) = direction_delta(dir);
        let to = (from.0 + dx as i32, from.1 + dy as i32);
        if !self.navigation_in_bounds(to) {
            return None;
        }
        let collide = Collide {
            registry: &self.registry,
            map: &self.map,
            events: &self.events,
            npcs: &self.npcs,
            elevation:self.player_elevation.as_ref().map(|e|e.current),
            objects:Some(self.object_collision_samples()),
            from,
        };
        if !self.bike_riding {
            if let Some(land) = self.ledge_hop_landing(from, dir) {
                return Some(land);
            }
        }
        if collide.is_blocked(to.0, to.1) {
            return None;
        }
        if to != goal && self.events.warps.iter().any(|w| (w.x, w.y) == to) {
            return None;
        }
        Some(to)
    }

    pub(super) fn draw_navigation_marker(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32) {
        if !cfg!(feature="click-navigation") {return;}
        if !self.navigation_available() {
            return;
        }
        let marker = self
            .navigation
            .failure
            .map(|(tile, _)| (tile, Rgba::new(255, 80, 80, 255)))
            .or_else(|| {
                self.navigation
                    .target
                    .map(|tile| (tile, Rgba::new(255, 230, 100, 255)))
            });
        let Some(((x, y), color)) = marker else {
            return;
        };
        let (left, top) = (x * MT - cam_x, y * MT - cam_y);
        for a in 2..MT - 2 {
            for b in [2, MT - 3] {
                for (sx, sy) in [(left + a, top + b), (left + b, top + a)] {
                    if (0..SCREEN_W).contains(&sx) && (0..SCREEN_H).contains(&sy) {
                        fb.set_pixel(sx as u32, sy as u32, color);
                    }
                }
            }
        }
    }
}

#[cfg(all(test,feature="click-navigation"))]
mod tests {
    use super::*;

    fn game() -> FireRedGame {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        game.enter_map("PalletTown", 6, 8);
        game
    }

    fn click(game: &mut FireRedGame, (x, y): (i32, i32)) -> bool {
        game.click_to_move(
            (x * MT + MT / 2) as f32 - game.camera.position.x.round(),
            (y * MT + MT / 2) as f32 - game.camera.position.y.round(),
        )
    }

    #[test]
    fn navigation_walks_and_stops_at_the_clicked_tile() {
        let mut g = game();
        assert!(click(&mut g, (7, 8)));
        for _ in 0..80 {
            g.update(&InputState::new());
        }
        assert_eq!(g.actor.tile(), (7, 8));
        assert!(!g.actor.is_moving());
        assert_eq!(g.navigation_target(), None);
        assert!(g.navigation.failure.is_none());
    }

    #[test]
    fn navigation_rejects_invalid_coordinates_and_ui_ownership() {
        let mut g = game();
        for (x, y) in [
            (f32::NAN, 0.0),
            (0.0, f32::INFINITY),
            (-1.0, 0.0),
            (240.0, 0.0),
            (0.0, 160.0),
        ] {
            assert!(!g.click_to_move(x, y));
        }
        assert!(click(&mut g, (7, 8)));
        g.dialogue = Some(Dialogue::new("Hello"));
        g.update(&InputState::new());
        assert_eq!(g.navigation_target(), None);
        assert!(!click(&mut g, (7, 8)));
    }

    #[test]
    fn keyboard_and_map_changes_cancel_navigation() {
        let mut g = game();
        assert!(click(&mut g, (7, 8)));
        let mut input = InputState::new();
        input.press(GbButton::Right);
        g.update(&input);
        assert_eq!(g.navigation_target(), None);
        g.cancel_navigation();
        g.navigation.target = Some((7, 8));
        g.enter_map("PalletTown", 6, 8);
        assert_eq!(g.navigation_target(), None);
    }

    #[test]
    fn unreachable_tile_flashes_red_without_moving() {
        let mut g = game();
        // A visible wall is a request with failure feedback, not an ignored tap.
        let target = (0..g.map.map_height() as i32)
            .flat_map(|y| (0..g.map.map_width() as i32).map(move |x| (x, y)))
            .find(|&(x, y)| {
                g.map.is_blocked(x, y)
                    && (x, y) != (4, 7)
                    && (0.0..240.0).contains(&((x * MT + 8) as f32 - g.camera.position.x.round()))
                    && (0.0..160.0).contains(&((y * MT + 8) as f32 - g.camera.position.y.round()))
            })
            .unwrap();
        assert!(click(&mut g, target));
        g.update(&InputState::new());
        assert_eq!(g.actor.tile(), (6, 8));
        assert_eq!(g.navigation.failure, Some((target, 45)));
        for _ in 0..45 {
            g.update(&InputState::new());
        }
        assert!(g.navigation.failure.is_none());
    }

    #[test]
    fn navigation_click_npc_head_walks_to_speaker_and_talks() {
        let mut g = FireRedGame::new("PalletTown_PlayersHouse_1F").unwrap();
        g.enter_map("PalletTown_PlayersHouse_1F", 6, 5);
        let i = g.npcs.iter().position(|n| n.tile() == (8, 4)).unwrap();
        let npc = &g.npcs[i];
        let (_, sheet) = g
            .sprites
            .iter()
            .find(|(name, _)| *name == npc.sprite_name)
            .unwrap();
        let (frame, _) = g.npc_sheet_frame(npc, sheet);
        let (fw, _) = sheet.frame_size();
        let (fx, fy) = (0..sheet.lift() as usize)
            .flat_map(|fy| (0..fw).map(move |fx| (fx, fy)))
            .find(|&(fx, fy)| sheet.pixel(frame, fx, fy).a != 0)
            .unwrap();
        let x = npc.px + fx as f32 - g.camera.position.x.round();
        let y = npc.py + fy as f32 - sheet.lift() as f32 - g.camera.position.y.round();
        assert!(g.click_to_move(x, y));
        assert!(matches!(g.navigation.intent, Intent::Npc(n) if n == i));
        for _ in 0..240 {
            g.update(&InputState::new());
            if g.dialogue.is_some() || g.script_run.is_some() {
                break;
            }
        }
        assert!(
            g.dialogue.is_some() || g.script_run.is_some(),
            "clicking the head must open the NPC's existing dialogue"
        );
        assert_eq!(
            g.actor.tile().0.abs_diff(8) + g.actor.tile().1.abs_diff(4),
            1
        );
        assert_eq!(g.navigation_target(), None);
    }

    #[test]
    fn navigation_click_sign_walks_to_approach_and_reads() {
        let mut g = game();
        assert!(click(&mut g, (4, 7)));
        for _ in 0..160 {
            g.update(&InputState::new());
            if g.dialogue.is_some() || g.script_run.is_some() {
                break;
            }
        }
        assert_eq!(g.actor.tile(), (4, 8));
        assert_eq!(g.actor.facing(), Direction::Up);
        assert!(g.dialogue.is_some() || g.script_run.is_some());
        assert_eq!(g.navigation_target(), None);
    }

    #[test]
    fn navigation_click_door_and_lintel_runs_entry_animation() {
        for tile in [(6, 7), (6, 6)] {
            let mut g = game();
            assert!(click(&mut g, tile));
            assert!(matches!(g.navigation.intent, Intent::Enter));
            let mut animated = false;
            for _ in 0..360 {
                g.update(&InputState::new());
                animated |= g.warp_anim.is_some();
                if g.current_map_name() != "PalletTown" {
                    break;
                }
            }
            assert!(animated, "door clicks must use the existing animation");
            assert_eq!(g.current_map_name(), "PalletTown_PlayersHouse_1F");
            assert_eq!(g.navigation_target(), None);
        }
    }

    #[test]
    fn navigation_click_clerk_talks_across_counter() {
        let mut g = FireRedGame::new("PewterCity_Mart").unwrap();
        g.enter_map("PewterCity_Mart", 2, 5);
        assert!(click(&mut g, (2, 3)));
        for _ in 0..160 {
            g.update(&InputState::new());
            if g.shop.is_some() || g.dialogue.is_some() || g.script_run.is_some() {
                break;
            }
        }
        assert_eq!(g.actor.tile(), (2, 5));
        assert!(g.shop.is_some() || g.dialogue.is_some() || g.script_run.is_some());
        assert_eq!(g.navigation_target(), None);
    }

    #[test]
    fn navigation_click_exit_mat_exits_from_spawn_and_side_approaches() {
        for (start, target) in [
            ((4, 8), (4, 8)),
            ((5, 8), (4, 8)),
            ((4, 7), (4, 8)),
            ((4, 6), (5, 8)),
        ] {
            let mut g = FireRedGame::new("PalletTown_PlayersHouse_1F").unwrap();
            g.enter_map("PalletTown_PlayersHouse_1F", start.0, start.1);
            g.actor.set_facing(Direction::Up);
            assert!(click(&mut g, target));
            assert!(
                matches!(
                    g.navigation.intent,
                    Intent::StepWarp(Direction::Down) | Intent::Enter
                ),
                "start={start:?}, target={target:?}, behavior={:#x}, resolved={:?}",
                g.map.behavior_at(target.0, target.1),
                g.navigation.target
            );
            let mut animated = false;
            for _ in 0..240 {
                g.update(&InputState::new());
                animated |= g.warp_anim.is_some();
                if g.current_map_name() != "PalletTown_PlayersHouse_1F" {
                    break;
                }
            }
            assert!(animated);
            assert_eq!(g.current_map_name(), "PalletTown");
            assert_eq!(g.navigation_target(), None);
        }
    }
}

#[cfg(all(test,not(feature="click-navigation")))]
mod traditional_control_tests {
    use super::*;

    fn game()->FireRedGame {
        let mut game=FireRedGame::new("PalletTown").unwrap();
        game.enter_map("PalletTown",6,8);
        game
    }

    #[test]
    fn default_build_rejects_map_npc_and_stale_navigation_requests() {
        let mut g=game();let start=g.actor.tile();
        g.enable_touch_ui(true);
        assert!(!g.pointer_controls_enabled());
        assert!(g.touch_ui_snapshot().is_null());
        assert!(!g.click_to_move(120.0,80.0));
        if let Some(npc)=g.npcs.iter().find(|n|n.active&&!n.hidden) {
            let x=npc.px-g.camera.position.x.round()+8.0;
            let y=npc.py-g.camera.position.y.round()+8.0;
            assert!(!g.click_to_move(x,y));
            g.pointer_down(1,x,y);assert!(!g.pointer_up(1,x,y));
        }
        g.navigation.target=Some((9,10));
        g.navigation.intent=crate::navigation::Intent::Npc(0);
        assert_eq!(g.navigation_button(),None);
        assert_eq!(g.navigation.target,None);
        for _ in 0..80 {g.update(&InputState::new());}
        assert_eq!(g.actor.tile(),start);
        assert!(g.script_run.is_none()&&g.dialogue.is_none());
    }

    #[test]
    fn default_build_ignores_dialogue_taps_and_preserves_real_a_b() {
        for button in [GbButton::A,GbButton::B] {
            let mut g=game();g.enable_touch_ui(true);g.text_speed=0;
            g.dialogue=Some(Dialogue::new("Traditional controls."));
            for _ in 0..200 {g.update(&InputState::new());}
            let before=g.dialogue.as_ref().unwrap().revealed;
            g.record_dialogue_pointer_frame();
            g.pointer_down(5,120.0,140.0);
            assert!(!g.pointer_up(5,120.0,140.0));
            assert!(!g.take_dialogue_pointer_a());
            assert!(!g.touch_ui_action(0,"heal"));
            assert!(!g.touch_ui_action(0,"save"));
            g.update(&InputState::new());
            assert_eq!(g.dialogue.as_ref().unwrap().revealed,before);
            let mut key=InputState::new();key.press(button);g.update(&key);
            assert!(g.dialogue.is_none(),"physical {button:?} advances the completed dialogue");
        }
    }

    #[test]
    fn default_build_keeps_directional_movement_and_omits_navigation_markers() {
        let mut g=game();let start=g.actor.tile();
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        let before=fb.data.clone();g.navigation.target=Some((9,10));
        g.draw_navigation_marker(&mut fb,0,0);assert_eq!(fb.data,before);
        g.cancel_navigation();
        let mut right=InputState::new();right.press(GbButton::Right);
        for _ in 0..40 {g.update(&right);right.begin_frame();}
        assert!(g.actor.tile().0>start.0,"physical Right moves the player");
        assert!(g.navigation_target().is_none());
    }
}
