//! Independent map trial: the shared FireRed overworld with a session-only
//! exploration menu. It never reads a save or opens FireRed's SAVE menu.
use crate::game::FireRedGame;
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
        Ok(Self {
            game,
            menu: false,
            cursor: 0,
            night: false,
        })
    }

    pub fn update(&mut self, input: &InputState) {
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
