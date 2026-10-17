//! Independent map trial with its own review location, separate from the
//! FireRed save slot and SAVE menu.
use crate::game::FireRedGame;
use dotzuki_engine::overworld::types::Direction;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::font::{LatinFont, GLYPH_H, GLYPH_W};

const DESTINATIONS: &[(&str, i32, i32, &str)] = &[
    ("Johto_NewBarkTown", 8, 10, "NEW BARK TOWN"),
    ("Johto_Route29", 54, 9, "ROUTE 29"),
    ("Johto_CherrygroveCity", 34, 9, "CHERRYGROVE CITY"),
    ("Johto_Route30", 9, 50, "ROUTE 30"),
    ("Johto_Route31", 27, 12, "ROUTE 31"),
    ("Johto_VioletCity", 25, 20, "VIOLET CITY"),
    ("Johto_SproutTower_1F", 9, 14, "SPROUT TOWER"),
    ("Johto_AzaleaTown", 19, 10, "AZALEA TOWN"),
];

pub struct JohtoDemo {
    pub game: FireRedGame,
    menu: bool,
    cursor: usize,
    night: bool,
}

impl JohtoDemo {
    /// Save only a settled overworld location; a refresh during a doorway or
    /// a step resumes from the last completed position, not mid-animation.
    pub fn review_checkpoint(&self) -> Option<String> {
        if !self.game.exploration_menu_available() {
            return None;
        }
        let ((x, y), direction) = self.game.review_pose();
        let facing = match direction {
            Direction::Up => "up",
            Direction::Down => "down",
            Direction::Left => "left",
            Direction::Right => "right",
        };
        Some(
            serde_json::json!({"version":1,"map":self.game.current_map_name(),
                              "x":x,"y":y,"facing":facing,"night":self.night})
            .to_string(),
        )
    }

    /// Map edits may cover an old checkpoint. Prefer the same tile, then the
    /// closest safe floor, avoiding NPCs and automatic doorway/stair warps.
    pub fn restore_review_checkpoint(&mut self, json: &str) -> bool {
        let restore = || -> Option<_> {
            let value: serde_json::Value = serde_json::from_str(json).ok()?;
            if value.get("version")?.as_u64()? != 1 {
                return None;
            }
            let stored_name = value.get("map")?.as_str()?;
            let name = firered_data::maps::canonical_map_name(stored_name);
            // Authored Johto maps may be registered outside the original
            // generated list. GameMap::load below is the source of truth.
            if !name.starts_with("Johto_") {
                return None;
            }
            let x = i32::try_from(value.get("x")?.as_i64()?).ok()?;
            let y = i32::try_from(value.get("y")?.as_i64()?).ok()?;
            let (x,y) = firered_data::maps::retired_maps().get(stored_name).map(|p| (p.x,p.y)).unwrap_or((x,y));
            let facing = match value.get("facing")?.as_str()? {
                "up" => Direction::Up,
                "down" => Direction::Down,
                "left" => Direction::Left,
                "right" => Direction::Right,
                _ => return None,
            };
            let night = value.get("night")?.as_bool()?;
            let map = firered_data::maps::GameMap::load(name)?;
            let events = firered_data::events::MapEvents::parse(map.events_json()).ok()?;
            let position = (0..map.map_height() as i32)
                .flat_map(|ty| (0..map.map_width() as i32).map(move |tx| (tx, ty)))
                .filter(|&(tx, ty)| {
                    !map.is_blocked(tx, ty)
                        && !events.objects.iter().any(|p| p.x == tx && p.y == ty)
                        && !events.warps.iter().any(|p| p.x == tx && p.y == ty)
                })
                .min_by_key(|&(tx, ty)| {
                    i64::from(tx).abs_diff(i64::from(x)) + i64::from(ty).abs_diff(i64::from(y))
                })?;
            Some((name.to_string(), position, facing, night))
        };
        let Some((name, (x, y), facing, night)) = restore() else {
            return false;
        };
        self.game.enter_review_map(&name, x, y, facing);
        self.night = night;
        self.menu = false;
        true
    }

    pub fn new() -> Result<Self, String> {
        let mut game = FireRedGame::new(DESTINATIONS[0].0)?;
        game.enter_map(DESTINATIONS[0].0, DESTINATIONS[0].1, DESTINATIONS[0].2);
        game.running_shoes = true;
        game.player_name = "VISITOR".into();
        let mut mon = firered_data::Mon::new(
            &firered_data::Pokedex::load(),
            "CYNDAQUIL",
            5,
            &["TACKLE", "LEER"],
        );
        // Start a little tired so the center's real healing can be tried.
        mon.hp = mon.max_hp.saturating_sub(5).max(1);
        game.party.push(mon);
        game.bag.add("POTION", 3);
        game.apply_start_point("johto");
        Ok(Self {
            game,
            menu: false,
            cursor: 0,
            night: false,
        })
    }

    pub fn click_to_move(&mut self, x: f32, y: f32) -> bool {
        !self.menu && self.game.click_to_move(x, y)
    }

    pub fn cancel_navigation(&mut self) { self.game.cancel_navigation(); }

    pub fn update(&mut self, input: &InputState) {
        if input.any_held() { self.cancel_navigation(); }
        if self.menu {
            let count = DESTINATIONS.len() + 2;
            if input.is_just_pressed(GbButton::Up) {
                self.cursor = (self.cursor + count - 1) % count;
            }
            if input.is_just_pressed(GbButton::Down) {
                self.cursor = (self.cursor + 1) % count;
            }
            if input.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::Start) {
                self.menu = false;
            } else if input.is_just_pressed(GbButton::A) {
                match self.cursor {
                    i if (1..=DESTINATIONS.len()).contains(&i) => {
                        let (name, x, y, _) = DESTINATIONS[i - 1];
                        self.game.enter_map(name, x, y);
                        self.menu = false;
                    }
                    i if i == count - 1 => self.night = !self.night,
                    _ => self.menu = false,
                }
            }
            return;
        }
        if input.is_just_pressed(GbButton::Start) && self.game.exploration_menu_available() {
            self.menu = true;
            self.cursor = 0;
            return;
        }
        if input.is_just_pressed(GbButton::Select) {
            self.night = !self.night;
        }
        let mut field_input = input.clone();
        field_input.release(GbButton::Start);
        field_input.release(GbButton::Select);
        self.game.update(&field_input);
    }

    pub fn draw(&mut self, fb: &mut FrameBuffer) {
        self.game.draw(fb);
        if self.night
            && firered_data::maps::GameMap::map_type(self.game.current_map_name())
                != "MAP_TYPE_INDOOR"
        {
            for y in 0..160 {
                for x in 0..240 {
                    if let Some(c) = fb.get_pixel(x, y) {
                        fb.set_pixel(
                            x,
                            y,
                            Rgba::new(
                                (u16::from(c.r) * 3 / 5) as u8,
                                (u16::from(c.g) * 2 / 3) as u8,
                                (u16::from(c.b) * 4 / 5 + 15).min(255) as u8,
                                255,
                            ),
                        );
                    }
                }
            }
        }
        if self.menu {
            fb.fill_rect(43, 4, 193, 152, Rgba::new(45, 73, 69, 255));
            fb.fill_rect(46, 7, 187, 146, Rgba::new(246, 246, 218, 255));
            text(fb, 54, 9, "JOHTO MAP TRIAL");
            let count = DESTINATIONS.len() + 2;
            text(fb, 202, 9, &format!("{}/{}", self.cursor + 1, count));
            let first = self.cursor.saturating_sub(5).min(count.saturating_sub(6));
            for i in first..(first + 6).min(count) {
                let label = if i == 0 {
                    "RESUME"
                } else if i <= DESTINATIONS.len() {
                    DESTINATIONS[i - 1].3
                } else if self.night {
                    "TIME: NIGHT"
                } else {
                    "TIME: DAY"
                };
                let y = 31 + (i - first) as u32 * 17;
                if i == self.cursor {
                    text(fb, 53, y, ">");
                }
                text(fb, 65, y, label);
            }
            text(fb, 54, 138, "A: GO    B: CLOSE");
        }
    }
}

fn text(fb: &mut FrameBuffer, mut x: u32, y: u32, value: &str) {
    for code in LatinFont::expand_codes(value) {
        for gy in 0..GLYPH_H {
            for gx in 0..GLYPH_W {
                let shade = LatinFont::shade(code, gx, gy);
                if shade == 1 || shade == 2 {
                    let c = if shade == 1 {
                        Rgba::new(44, 63, 61, 255)
                    } else {
                        Rgba::new(199, 210, 185, 255)
                    };
                    fb.set_pixel(x + gx as u32, y + gy as u32, c);
                }
            }
        }
        x += LatinFont::width(code) as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settle(demo: &mut JohtoDemo) {
        for _ in 0..80 {
            demo.update(&InputState::new());
        }
    }

    #[test]
    fn johto_review_checkpoint_restores_outdoor_and_indoor_position_and_time() {
        let before = crate::storage::read_save();
        for (name, x, y) in [
            ("Johto_AzaleaTown", 19, 10),
            ("Johto_Azalea_SlowpokeWell_B1F", 15, 14),
            ("Johto_SproutTower_3F", 10, 3),
        ] {
            let mut demo = JohtoDemo::new().unwrap();
            demo.game.enter_review_map(name, x, y, Direction::Left);
            demo.night = true;
            settle(&mut demo);
            let saved = demo.review_checkpoint().unwrap();
            let mut refreshed = JohtoDemo::new().unwrap();
            assert!(refreshed.restore_review_checkpoint(&saved));
            settle(&mut refreshed);
            assert_eq!(refreshed.game.current_map_name(), name);
            assert_eq!(refreshed.game.review_pose(), ((x, y), Direction::Left));
            assert!(refreshed.night);
            assert_eq!(refreshed.review_checkpoint().unwrap(), saved);
        }
        assert_eq!(crate::storage::read_save(), before);
    }

    #[test]
    fn johto_review_checkpoint_recovers_changed_layout_and_ignores_bad_data() {
        let mut demo = JohtoDemo::new().unwrap();
        for (x, y) in [(9, 3), (31, 7), (-100, 999)] {
            let saved = serde_json::json!({"version":1,"map":"Johto_AzaleaTown",
                "x":x,"y":y,"facing":"up","night":false})
            .to_string();
            assert!(demo.restore_review_checkpoint(&saved));
            settle(&mut demo);
            let ((tx, ty), _) = demo.game.review_pose();
            let map = firered_data::maps::GameMap::load("Johto_AzaleaTown").unwrap();
            let events = firered_data::events::MapEvents::parse(map.events_json()).unwrap();
            assert!(!map.is_blocked(tx, ty));
            assert!(!events.objects.iter().any(|p| p.x == tx && p.y == ty));
            assert!(!events.warps.iter().any(|p| p.x == tx && p.y == ty));
        }
        let before = demo.review_checkpoint().unwrap();
        for saved in [
            "broken",
            "{}",
            r#"{"version":2}"#,
            r#"{"version":1,"map":"PalletTown","x":1,"y":1,"facing":"up","night":false}"#,
        ] {
            assert!(!demo.restore_review_checkpoint(saved));
            assert_eq!(demo.review_checkpoint().unwrap(), before);
        }
    }

    #[test]
    fn johto_review_checkpoint_waits_for_completed_steps() {
        let mut demo = JohtoDemo::new().unwrap();
        demo.game
            .enter_review_map("Johto_AzaleaTown", 19, 10, Direction::Right);
        settle(&mut demo);
        let before = demo.review_checkpoint().unwrap();
        let mut input = InputState::new();
        input.press(GbButton::Right);
        let mut saw_step = false;
        for _ in 0..20 {
            demo.update(&input);
            input.begin_frame();
            saw_step |= demo.review_checkpoint().is_none();
        }
        assert!(saw_step);
        settle(&mut demo);
        let after = demo.review_checkpoint().unwrap();
        assert_ne!(before, after);
        let mut refreshed = JohtoDemo::new().unwrap();
        assert!(refreshed.restore_review_checkpoint(&after));
        settle(&mut refreshed);
        assert_eq!(refreshed.game.review_pose(), demo.game.review_pose());
    }

    fn press(demo: &mut JohtoDemo, button: GbButton) {
        let mut input = InputState::new();
        input.press(button);
        demo.update(&input);
        demo.update(&InputState::new());
    }

    #[test]
    fn trial_menu_uses_its_own_progress_and_can_switch_maps() {
        let before = crate::storage::read_save();
        let mut demo = JohtoDemo::new().unwrap();
        assert_eq!(demo.game.current_map_name(), "Johto_NewBarkTown");
        assert_eq!(demo.game.party[0].species, "CYNDAQUIL");
        for _ in 0..60 {
            demo.update(&InputState::new());
        }
        press(&mut demo, GbButton::Start);
        assert!(demo.menu);
        assert!(demo.game.menu.is_none());
        for _ in 0..3 {
            press(&mut demo, GbButton::Down);
        }
        press(&mut demo, GbButton::A);
        assert_eq!(demo.game.current_map_name(), "Johto_CherrygroveCity");
        assert!(!demo.menu);
        assert_eq!(crate::storage::read_save(), before);
    }

    #[test]
    fn johto_review_menu_reaches_every_destination_and_time_after_scrolling() {
        let mut demo = JohtoDemo::new().unwrap();
        let before = crate::storage::read_save();
        for (i, &(name, x, y, _)) in DESTINATIONS.iter().enumerate() {
            for _ in 0..80 {
                demo.update(&InputState::new());
            }
            press(&mut demo, GbButton::Start);
            assert!(demo.menu);
            for _ in 0..=i {
                press(&mut demo, GbButton::Down);
            }
            let mut frame = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            demo.draw(&mut frame);
            press(&mut demo, GbButton::A);
            assert_eq!(demo.game.current_map_name(), name);
            let map = firered_data::maps::GameMap::load(name).unwrap();
            assert!(!map.is_blocked(x, y));
        }
        for _ in 0..80 {
            demo.update(&InputState::new());
        }
        press(&mut demo, GbButton::Start);
        press(&mut demo, GbButton::Up); // Wrap straight to TIME.
        press(&mut demo, GbButton::A);
        assert!(demo.night);
        press(&mut demo, GbButton::B);
        assert!(!demo.menu);
        assert_eq!(crate::storage::read_save(), before);
    }
}
