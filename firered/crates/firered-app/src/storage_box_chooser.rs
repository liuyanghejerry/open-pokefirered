//! Original ChooseBoxMenu's seven OBJ lifetime, input and arrow clocks.
//!
//! The task owner constructs this in Task_DepositMenu/Task_JumpBox state0,
//! processes input only in state1, and calls animate after RunTasks on every
//! CB2_PokeStorage callback. Creation and input do not themselves animate.
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::save::PcBox;

const TOTAL_BOXES: u8 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Selection {
    None,
    Cancelled,
    Chosen(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ChooseTick {
    pub selection: Selection,
    pub select_sounds: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SpriteView {
    pub x: i16,
    pub y: i16,
    pub x2: i16,
    pub y2: i16,
    pub width: u8,
    pub height: u8,
    pub priority: u8,
    pub subpriority: u8,
    pub anim: u8,
    pub corner_x: i8,
    pub corner_y: i8,
}

pub(crate) struct BoxChooser {
    selected_box: u8,
    open: bool,
    age: u32,
    arrow_timer: u8,
    arrow_step: u8,
}

impl BoxChooser {
    /// ChooseBoxMenu_CreateSprites initializes all sprite data and x2 to zero.
    /// The CB2 caller still owes the newly created OBJs their first AnimateSprites.
    pub(crate) fn new(box_id: u8) -> Self {
        assert!(
            box_id < TOTAL_BOXES,
            "original ChooseBox requires a physical box id"
        );
        Self {
            selected_box: box_id,
            open: true,
            age: 0,
            arrow_timer: 0,
            arrow_step: 0,
        }
    }

    pub(crate) fn selected_box(&self) -> u8 {
        self.selected_box
    }
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }
    pub(crate) fn arrow_offsets(&self) -> [i16; 2] {
        [-i16::from(self.arrow_step), i16::from(self.arrow_step)]
    }

    pub(crate) fn input(&mut self, input: &InputState) -> ChooseTick {
        let keys = GbButton::ALL
            .into_iter()
            .filter(|key| input.is_just_pressed(*key))
            .fold(0u16, |bits, key| bits | u16::from(key.bit_mask()));
        self.input_raw(keys)
    }

    /// HandleBoxChooseSelectionInput reads JOY_NEW, with B ahead of A and
    /// LEFT ahead of RIGHT. Selection returns leave destruction to the task:
    /// a failed deposit keeps all seven sprites and the existing arrow clock.
    fn input_raw(&mut self, keys: u16) -> ChooseTick {
        use Selection::*;
        if !self.open {
            return ChooseTick {
                selection: None,
                select_sounds: 0,
            };
        }
        let (selection, select_sounds) = if keys & 2 != 0 {
            (Cancelled, 1)
        } else if keys & 1 != 0 {
            (Chosen(self.selected_box), 1)
        } else if keys & 32 != 0 {
            self.selected_box = if self.selected_box == 0 {
                TOTAL_BOXES - 1
            } else {
                self.selected_box - 1
            };
            (None, 1)
        } else if keys & 16 != 0 {
            self.selected_box += 1;
            if self.selected_box >= TOTAL_BOXES {
                self.selected_box = 0;
            }
            (None, 1)
        } else {
            (None, 0)
        };
        ChooseTick {
            selection,
            select_sounds,
        }
    }

    /// SpriteCB_ChooseBoxArrow: increment data[1], every fourth callback move
    /// x2 outward once, and after the sixth outward step reset both data[2]
    /// and x2. This clock belongs to these OBJs, independently of the hand.
    pub(crate) fn animate(&mut self) {
        if !self.open {
            return;
        }
        self.age = self.age.wrapping_add(1);
        self.arrow_timer += 1;
        if self.arrow_timer > 3 {
            self.arrow_timer = 0;
            self.arrow_step += 1;
            if self.arrow_step > 5 {
                self.arrow_step = 0;
            }
        }
    }

    pub(crate) fn destroy(&mut self) {
        self.open = false;
    }

    /// Original creation order: center, TL/BL/TR/BR corners, left/right
    /// arrows. Bottom corners retain the -16 center vector calculated when
    /// CreateSprite used the 8x32 template, then switch OAM to 8x16.
    pub(crate) fn sprites(&self) -> Option<[SpriteView; 7]> {
        if !self.open {
            return None;
        }
        let sprite = |x, y, x2, width, height, subpriority, anim, corner_x, corner_y| SpriteView {
            x,
            y,
            x2,
            y2: 0,
            width,
            height,
            priority: 0,
            subpriority,
            anim,
            corner_x,
            corner_y,
        };
        let [left, right] = self.arrow_offsets();
        Some([
            sprite(160, 96, 0, 64, 64, 0, 0, -32, -32),
            sprite(124, 80, 0, 8, 32, 3, 0, -4, -16),
            sprite(124, 112, 0, 8, 16, 3, 1, -4, -16),
            sprite(196, 80, 0, 8, 32, 3, 2, -4, -16),
            sprite(196, 112, 0, 8, 16, 3, 3, -4, -16),
            sprite(124, 88, left, 8, 16, 3, 0, -4, -8),
            sprite(196, 88, right, 8, 16, 3, 1, -4, -8),
        ])
    }

    pub(crate) fn draw(&self, fb: &mut FrameBuffer, boxes: &[PcBox]) {
        if !self.open {
            return;
        }
        let Some(selected) = boxes.get(usize::from(self.selected_box)) else {
            return;
        };
        // The existing original-C-verified artwork renderer accepts an
        // arrow-phase encoding (frame/4%6). Supply this chooser's exact x2
        // phase; using a hand/scene frame would inherit an unrelated clock.
        crate::storage_action_menu::draw_choose_box(
            fb,
            &selected.name,
            selected.mons.len(),
            u32::from(self.arrow_step) * 4,
        );
    }

    pub(crate) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"open":self.open,"selected_box":self.selected_box,"age":self.age,
            "arrow_timer":self.arrow_timer,"arrow_step":self.arrow_step,"arrow_offsets":self.arrow_offsets(),
            "sprites":self.sprites().map(|sprites| sprites.map(|sprite| serde_json::json!({
                "x":sprite.x,"y":sprite.y,"x2":sprite.x2,"y2":sprite.y2,"width":sprite.width,"height":sprite.height,
                "priority":sprite.priority,"subpriority":sprite.subpriority,"anim":sprite.anim,
                "corner_x":sprite.corner_x,"corner_y":sprite.corner_y})))})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn rows(name: &str) -> Vec<HashMap<String, String>> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-motion/oracle/choose")
            .join(name);
        let csv = std::fs::read_to_string(path).unwrap();
        let mut lines = csv.lines();
        let headers: Vec<_> = lines.next().unwrap().split(',').collect();
        lines
            .map(|line| {
                headers
                    .iter()
                    .zip(line.split(','))
                    .map(|(key, value)| ((*key).into(), value.into()))
                    .collect()
            })
            .collect()
    }
    fn n(row: &HashMap<String, String>, key: &str) -> i64 {
        row[key].parse().unwrap()
    }

    #[test]
    fn all_original_c_new_key_combinations_match_choose_priority_wrap_and_sound() {
        let matrix = rows("input.csv");
        assert_eq!(matrix.len(), 14 * 1024);
        for row in matrix {
            let mut chooser = BoxChooser::new(n(&row, "box") as u8);
            let result = chooser.input_raw(n(&row, "new") as u16);
            let code = match result.selection {
                Selection::None => 200,
                Selection::Cancelled => 201,
                Selection::Chosen(id) => i64::from(id),
            };
            assert_eq!(code, n(&row, "result"), "{row:?}");
            assert_eq!(
                i64::from(chooser.selected_box()),
                n(&row, "after_box"),
                "{row:?}"
            );
            assert_eq!(
                i64::from(result.select_sounds),
                n(&row, "se_count"),
                "{row:?}"
            );
            assert_eq!(chooser.age, 0, "input cannot spend AnimateSprites");
        }
    }

    #[test]
    fn original_c_cb2_creation_arrow_counters_and_all_seven_sprite_vectors_match() {
        let matrix = rows("arrows.csv");
        assert_eq!(matrix.len(), 14 * 97 * 7);
        let mut chooser = BoxChooser::new(0);
        let (mut previous_box, mut previous_frame) = (0, 0);
        for row in matrix {
            let box_id = n(&row, "box") as u8;
            let frame = n(&row, "frame") as u32;
            if box_id != previous_box {
                chooser = BoxChooser::new(box_id);
                previous_frame = 0;
                previous_box = box_id;
            }
            while previous_frame < frame {
                chooser.animate();
                previous_frame += 1;
            }
            let sprite = chooser.sprites().unwrap()[n(&row, "sprite") as usize];
            for (key, value) in [
                ("x", i64::from(sprite.x)),
                ("y", i64::from(sprite.y)),
                ("x2", i64::from(sprite.x2)),
                ("y2", i64::from(sprite.y2)),
                ("priority", i64::from(sprite.priority)),
                ("subpriority", i64::from(sprite.subpriority)),
                ("anim", i64::from(sprite.anim)),
                ("corner_x", i64::from(sprite.corner_x)),
                ("corner_y", i64::from(sprite.corner_y)),
                (
                    "physical_x",
                    i64::from(sprite.x + sprite.x2 + i16::from(sprite.corner_x)),
                ),
                (
                    "physical_y",
                    i64::from(sprite.y + sprite.y2 + i16::from(sprite.corner_y)),
                ),
            ] {
                assert_eq!(value, n(&row, key), "{key}: {row:?}");
            }
            let dimensions = match (n(&row, "shape"), n(&row, "size")) {
                (0, 3) => (64, 64),
                (2, 1) => (8, 32),
                (2, 0) => (8, 16),
                other => panic!("unexpected original chooser OAM dimensions: {other:?}"),
            };
            assert_eq!((sprite.width, sprite.height), dimensions, "{row:?}");
            assert_eq!(n(&row, "alive"), 1);
            if n(&row, "sprite") >= 5 {
                assert_eq!(i64::from(chooser.arrow_timer), n(&row, "timer"), "{row:?}");
                assert_eq!(i64::from(chooser.arrow_step), n(&row, "step"), "{row:?}");
            }
            assert_eq!(chooser.age, frame);
        }
    }

    #[test]
    fn original_c_destroy_wait_recreate_resets_only_the_new_chooser_clock() {
        let matrix = rows("lifetime.csv");
        let mut chooser = BoxChooser::new(5);
        for row in matrix {
            match row["event"].as_str() {
                "animate" => chooser.animate(),
                "destroy" => chooser.destroy(),
                "recreate" => chooser = BoxChooser::new(n(&row, "box") as u8),
                "initial" => {}
                _ => panic!("unexpected source event: {row:?}"),
            }
            assert_eq!(chooser.is_open(), n(&row, "alive") != 0, "{row:?}");
            assert_eq!(i64::from(chooser.selected_box()), n(&row, "box"), "{row:?}");
            if chooser.is_open() {
                assert_eq!(i64::from(chooser.arrow_timer), n(&row, "timer"), "{row:?}");
                assert_eq!(i64::from(chooser.arrow_step), n(&row, "step"), "{row:?}");
                assert_eq!(
                    i64::from(chooser.arrow_offsets()[0]),
                    n(&row, "left_x2"),
                    "{row:?}"
                );
                assert_eq!(
                    i64::from(chooser.arrow_offsets()[1]),
                    n(&row, "right_x2"),
                    "{row:?}"
                );
            } else {
                assert!(chooser.sprites().is_none());
                assert_eq!(
                    chooser.input_raw(3),
                    ChooseTick {
                        selection: Selection::None,
                        select_sounds: 0
                    }
                );
            }
        }
    }
}
