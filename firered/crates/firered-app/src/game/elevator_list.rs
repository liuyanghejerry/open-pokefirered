//! Original elevator list scroll/row globals, set by InitElevatorFloorSelectMenuPos.
use super::*;
impl FireRedGame {
    pub(super) fn init_elevator_floor_select_menu_pos(&mut self) -> u16 {
        let destination = self.dynamic_warp_target();
        let map = destination.as_ref().map(|(map,_,_,_)| map.as_str()).unwrap_or("");
        let row = elevator_cursor_for(map);
        let scroll = match map {
            "SilphCo_6F"=>1,"SilphCo_5F"=>2,"SilphCo_4F"=>3,
            "SilphCo_3F"=>4,"SilphCo_2F"|"SilphCo_1F"=>5,_=>0,
        };
        self.elevator_list_position = (scroll,usize::from(row));
        if let Some(menu)=&mut self.elevator_menu { menu.set_cursor(usize::from(row)); }
        row
    }
}

/// `sFloorNamePointers` (src/field_specials.c:737-754): the names the
/// elevator's current-floor window prints, by `VAR_ELEVATOR_FLOOR`.
pub(super) const ELEVATOR_FLOOR_NAMES: [&str; 16] = [
    "B4F", "B3F", "B2F", "B1F", "1F", "2F", "3F", "4F", "5F", "6F", "7F", "8F",
    "9F", "10F", "11F", "ROOFTOP",
];

/// `InitElevatorFloorSelectMenuPos`'s cursor row (`sElevatorCursorPos`) per
/// destination map (src/field_specials.c:931-1040).
pub(super) fn elevator_cursor_for(map: &str) -> u16 {
    match map {
        "SilphCo_11F" => 0,
        "SilphCo_10F" => 1,
        "SilphCo_9F" => 2,
        "SilphCo_8F" => 3,
        "SilphCo_7F" => 4,
        "SilphCo_6F" => 4,
        "SilphCo_5F" => 4,
        "SilphCo_4F" => 4,
        "SilphCo_3F" => 4,
        "SilphCo_2F" => 4,
        "SilphCo_1F" => 5,
        "RocketHideout_B1F" => 0,
        "RocketHideout_B2F" => 1,
        "RocketHideout_B4F" => 2,
        // The department store's list is 5F, 4F, 3F, 2F, 1F, EXIT (:1000-1022).
        "CeladonCity_DepartmentStore_5F" => 0,
        "CeladonCity_DepartmentStore_4F" => 1,
        "CeladonCity_DepartmentStore_3F" => 2,
        "CeladonCity_DepartmentStore_2F" => 3,
        "CeladonCity_DepartmentStore_1F" => 4,
        // The tower's list is ROOFTOP, B1F, EXIT (:1027-1046): its nine
        // floors open on TOP (row 0), the lobby on B1F (row 1).
        "TrainerTower_Lobby" => 1,
        _ => 0,
    }
}

pub(crate) struct ElevatorMenu {
    pub(super) floors: Vec<(String, String, i32, i32)>,
    pub(super) cursor: usize,
}

impl ElevatorMenu {
    pub(super) fn new(map: &str) -> Option<Self> {
        // map -> (label, dest map, pad x, pad y) list, per the decomp
        // GetElevatorFloor groups (Silph 1F..11F, Hideout B1F/C..B4F,
        // Dept Store 1F..5F, Tower 1F..8F+Roof/Lobby).
        let floors: Vec<(String, String, i32, i32)> = match map {
            "CeladonCity_DepartmentStore_Elevator" => vec![
                ("1F".into(), "CeladonCity_DepartmentStore_1F".into(), 6, 1),
                ("2F".into(), "CeladonCity_DepartmentStore_2F".into(), 6, 1),
                ("3F".into(), "CeladonCity_DepartmentStore_3F".into(), 6, 1),
                ("4F".into(), "CeladonCity_DepartmentStore_4F".into(), 6, 1),
                ("5F".into(), "CeladonCity_DepartmentStore_5F".into(), 6, 1),
            ],
            "SilphCo_Elevator" => vec![
                ("1F".into(), "SilphCo_1F".into(), 22, 3),
                ("2F".into(), "SilphCo_2F".into(), 22, 3),
                ("3F".into(), "SilphCo_3F".into(), 22, 3),
                ("4F".into(), "SilphCo_4F".into(), 22, 3),
                ("5F".into(), "SilphCo_5F".into(), 22, 3),
                ("6F".into(), "SilphCo_6F".into(), 20, 3),
                ("7F".into(), "SilphCo_7F".into(), 23, 3),
                ("8F".into(), "SilphCo_8F".into(), 22, 3),
                ("9F".into(), "SilphCo_9F".into(), 24, 3),
                ("10F".into(), "SilphCo_10F".into(), 13, 3),
                ("11F".into(), "SilphCo_11F".into(), 13, 3),
            ],
            "RocketHideout_Elevator" => vec![
                ("B1F".into(), "RocketHideout_B1F".into(), 23, 25),
                ("B2F".into(), "RocketHideout_B2F".into(), 28, 16),
                ("B3F".into(), "RocketHideout_B3F".into(), 26, 1),
                ("B4F".into(), "RocketHideout_B4F".into(), 20, 23),
            ],
            _ => return None,
        };
        Some(Self { cursor: floors.len().saturating_sub(1), floors })
    }

    /// `InitElevatorFloorSelectMenuPos` (src/field_specials.c:931-1040): the
    /// row the list opens on.
    pub(super) fn set_cursor(&mut self, row: usize) {
        self.cursor = row.min(self.floors.len().saturating_sub(1));
    }

    /// Returns the chosen destination (map, pad x, pad y); empty-string map =
    /// cancel; None = still open.
    pub(super) fn update(
        &mut self,
        input: &InputState,
        sfx: &mut crate::sfx::SfxBus,
    ) -> Option<(String, i32, i32)> {
        let n = self.floors.len();
        // The floor list is one of the ROM's `Menu_ProcessInput` lists: a real
        // move, A and B all play SE_SELECT (src/menu.c:343-372).
        if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
            self.cursor -= 1;
            sfx.play(firered_data::sfx::SE_SELECT);
        }
        if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < n {
            self.cursor += 1;
            sfx.play(firered_data::sfx::SE_SELECT);
        }
        if input.is_just_pressed(GbButton::B) {
            sfx.play(firered_data::sfx::SE_SELECT);
            return Some((String::new(), 0, 0)); // cancel
        }
        if input.is_just_pressed(GbButton::A) {
            sfx.play(firered_data::sfx::SE_SELECT);
            let (_, dest, px, py) = self.floors[self.cursor].clone();
            return Some((dest, px, py));
        }
        None
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        crate::battle::draw_panel(fb, 4, 8, 208, 144, Rgba::rgb(0xF8, 0xF8, 0xF8), Rgba::rgb(0x40, 0x40, 0x40));
        crate::battle::draw_text(fb, 16, 16, "ELEVATOR", Rgba::rgb(0x58, 0x58, 0x58));
        for (i, (label, _, _, _)) in self.floors.iter().enumerate() {
            let y = 40 + i as i32 * 20;
            if i == self.cursor {
                crate::battle::draw_cursor(fb, 10, y);
            }
            crate::battle::draw_text(fb, 20, y, label, Rgba::rgb(0x58, 0x58, 0x58));
        }
        crate::battle::draw_text(fb, 16, 146, "A:go  B:back", Rgba::rgb(0x58, 0x58, 0x58));
    }
}
