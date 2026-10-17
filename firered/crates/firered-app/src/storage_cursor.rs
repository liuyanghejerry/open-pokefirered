//! FireRed storage cursor input and its fixed-point, delayed cell commit.
//! `PcMenu` owns tasks, sound, item sprites, party-panel motion and mon actions;
//! this module only ports pokemon_storage_system_data.c's cursor component.
use dotzuki_renderer::input::InputState;

#[cfg(test)]
#[path = "../../../../assets/recreation-input-platform/app-tests/storage_cursor.rs"]
mod input_platform_storage_cursor_tests;

const A: u16 = 1;
const B: u16 = 2;
const SELECT: u16 = 4;
const START: u16 = 8;
const RIGHT: u16 = 16;
const LEFT: u16 = 32;
const UP: u16 = 64;
const DOWN: u16 = 128;
const R: u16 = 256;
const L: u16 = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Area {
    Box = 0,
    Party = 1,
    Title = 2,
    Buttons = 3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Context {
    pub held: bool,
    pub quick: bool,
    pub item_moving: bool,
    /// SetSelectionMenuTexts eligibility and its first original MENU_TEXT ID.
    /// None means A cannot open a popup or perform its quick first action.
    pub first_menu_text: Option<u8>,
    pub lr_mode: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Intent {
    #[default]
    None,
    Move,
    Select,
    ShowParty,
    HideParty,
    BoxMenu,
    CloseBox,
    B,
    ScrollLeft,
    ScrollRight,
    ToggleQuick,
    /// An original MENU_TEXT ID; the caller runs its original action task.
    QuickAction(u8),
    /// The original quick box MOVE starts a group selection, not a single grab.
    /// Keeping this separate avoids silently changing the unported group route.
    MultiMoveStart,
}

impl Intent {
    pub fn source_id(self) -> u8 {
        match self {
            Self::None | Self::ToggleQuick => 0,
            Self::Move => 1,
            Self::CloseBox => 4,
            Self::ShowParty => 5,
            Self::HideParty => 6,
            Self::BoxMenu => 7,
            Self::Select => 8,
            Self::ScrollRight => 9,
            Self::ScrollLeft => 10,
            Self::B => 19,
            Self::MultiMoveStart => 20,
            Self::QuickAction(text) => match text {
                1 => 11,
                2 => 12,
                3 => 13,
                4 => 14,
                5 => 15,
                12 => 16,
                13 => 17,
                15 => 18,
                _ => 0,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cursor {
    option: u8,
    area: Area,
    slot: u8,
    new_area: Area,
    new_slot: u8,
    x: i16,
    y: i16,
    target_x: i16,
    target_y: i16,
    fixed_x: i32,
    fixed_y: i32,
    speed_x: i32,
    speed_y: i32,
    steps: u16,
    vertical_wrap: i8,
    horizontal_wrap: i8,
    flip_timer: u8,
    yflip: bool,
    prev_party_slot: u8,
    priority: u8,
    shadow_hidden: bool,
    shadow_priority: u8,
    shadow_subpriority: u8,
    animation: u8,
    held: bool,
    /// Original inBoxMovingMode; multiple groups do not use the single-Mon owner.
    group_mode: u8,
    /// UpdateCursorPos also waits for item-icon animation after steps reaches
    /// zero. Its actual sprite controller is outside this cursor component.
    item_animation_active: bool,
    item_moving: bool,
}

impl Cursor {
    pub fn new(option: u8) -> Self {
        let area = if option == 1 { Area::Party } else { Area::Box };
        Self::restored(option, area, 0, false)
    }

    fn restored(option: u8, area: Area, slot: u8, held: bool) -> Self {
        let (x, y) = Self::position_coords(area, slot, held);
        Self {
            option,
            area,
            slot,
            new_area: Area::Box,
            new_slot: 0,
            x,
            y,
            target_x: 0,
            target_y: 0,
            fixed_x: 0,
            fixed_y: 0,
            speed_x: 0,
            speed_y: 0,
            steps: 0,
            vertical_wrap: 0,
            horizontal_wrap: 0,
            flip_timer: 0,
            yflip: false,
            prev_party_slot: 1,
            priority: 1,
            shadow_hidden: area != Area::Box,
            shadow_priority: if area == Area::Box { 2 } else { 1 },
            shadow_subpriority: if area == Area::Party { 13 } else { 21 },
            animation: if held { 3 } else { 0 },
            held,
            group_mode: 0,
            item_animation_active: false,
            item_moving: false,
        }
    }

    /// Recreate a cursor at a retained original cell on Summary/naming return.
    /// This does not replace the movement route for ordinary navigation.
    pub fn restore_position(&mut self, area: Area, slot: u8, held: bool) {
        *self = Self::restored(self.option, area, slot, held);
    }

    /// CreateCursorSprites recreates the hidden non-party shadow with OBJ
    /// priority2 as well; ordinary movement keeps its own existing sprite.
    pub(crate) fn restore_on_reopen(&mut self, area: Area, slot: u8, held: bool) {
        self.restore_position(area, slot, held);
        self.shadow_priority = if area == Area::Party { 1 } else { 2 };
    }

    pub fn position_coords(area: Area, slot: u8, held: bool) -> (i16, i16) {
        match area {
            Area::Box => (
                100 + i16::from(slot % 6) * 24,
                32 + i16::from(slot / 6) * 24,
            ),
            Area::Party if slot == 0 => (104, 52),
            Area::Party if slot == 6 => (152, 132),
            Area::Party => (152, i16::from(slot - 1) * 24 + 4),
            Area::Title => (162, 12),
            Area::Buttons => (120 + i16::from(slot) * 88, if held { 8 } else { 14 }),
        }
    }

    pub fn area(&self) -> Area {
        self.area
    }
    pub fn slot(&self) -> u8 {
        self.slot
    }
    pub fn coords(&self) -> (i16, i16) {
        (self.x, self.y)
    }
    pub fn yflip(&self) -> bool {
        self.yflip
    }
    pub fn steps(&self) -> u16 {
        self.steps
    }
    pub fn target(&self) -> (Area, u8) {
        (self.new_area, self.new_slot)
    }
    pub fn priority(&self) -> u8 {
        self.priority
    }
    pub fn shadow_hidden(&self) -> bool {
        self.shadow_hidden
    }
    pub fn shadow_priority(&self) -> u8 {
        self.shadow_priority
    }
    pub fn shadow_subpriority(&self) -> u8 {
        self.shadow_subpriority
    }
    pub fn animation(&self) -> u8 {
        self.animation
    }
    pub fn set_animation(&mut self, animation: u8) {
        self.animation = animation;
    }
    /// Carry actions can change ownership between TaskMain input callbacks.
    /// Keep this bit synchronized before an action starts cursor movement.
    pub fn set_held(&mut self, held: bool) {
        self.held = held;
    }
    pub(crate) fn set_group_mode(&mut self, mode: u8) {
        self.group_mode = mode;
    }
    pub(crate) fn start_group_cell(&mut self, slot: u8) {
        self.vertical_wrap = 0;
        self.horizontal_wrap = 0;
        self.flip_timer = 0;
        self.set_position(Area::Box, slot);
    }
    pub(crate) fn set_shadow_hidden(&mut self, hidden: bool) {
        self.shadow_hidden = hidden;
    }
    /// SetCursorPriorityTo1 does not also recreate the shadow.
    pub(crate) fn finish_group_priority(&mut self) {
        self.priority = 1;
    }
    pub fn set_item_animation_active(&mut self, active: bool) {
        self.item_animation_active = active;
    }

    /// GBA ReadKeys' repeat mask is caller-owned; no second repeat clock here.
    /// All ten key bits use the original GBA layout; the processed NEW channel
    /// is explicit because L=A may add A even while physical A remains held.
    pub fn input(&mut self, input: &InputState, repeated: u16, context: Context) -> Intent {
        self.input_raw(
            input.pressed_mask(),
            repeated,
            input.raw_current(),
            context,
        )
    }

    pub fn input_raw(
        &mut self,
        new: u16,
        repeated: u16,
        held_keys: u16,
        context: Context,
    ) -> Intent {
        self.held = context.held;
        self.item_moving = context.item_moving;
        self.vertical_wrap = 0;
        self.horizontal_wrap = 0;
        self.flip_timer = 0;
        let mut area = self.area;
        let mut slot = self.slot;
        let mut intent = Intent::None;
        match self.area {
            Area::Box => {
                if repeated & UP != 0 {
                    intent = Intent::Move;
                    if self.slot >= 6 {
                        slot -= 6;
                    } else {
                        area = Area::Title;
                        slot = 0;
                    }
                } else if repeated & DOWN != 0 {
                    intent = Intent::Move;
                    slot += 6;
                    if slot >= 30 {
                        area = Area::Buttons;
                        slot = (slot - 30) / 3;
                        self.vertical_wrap = 1;
                        self.flip_timer = 1;
                    }
                } else if repeated & LEFT != 0 {
                    intent = Intent::Move;
                    if self.slot % 6 != 0 {
                        slot -= 1;
                    } else {
                        self.horizontal_wrap = -1;
                        slot += 5;
                    }
                } else if repeated & RIGHT != 0 {
                    intent = Intent::Move;
                    if (self.slot + 1) % 6 != 0 {
                        slot += 1;
                    } else {
                        self.horizontal_wrap = 1;
                        slot -= 5;
                    }
                } else if new & START != 0 {
                    intent = Intent::Move;
                    area = Area::Title;
                    slot = 0;
                } else {
                    if new & A != 0 {
                        if let Some(text) = context.first_menu_text {
                            if !context.quick {
                                return Intent::Select;
                            }
                            if self.option == 2 && !context.held {
                                return Intent::MultiMoveStart;
                            }
                            if let Some(action) = Self::quick_action(text) {
                                return action;
                            }
                        }
                    }
                    if new & B != 0 {
                        return Intent::B;
                    }
                    if context.lr_mode {
                        if held_keys & L != 0 {
                            return Intent::ScrollLeft;
                        }
                        if held_keys & R != 0 {
                            return Intent::ScrollRight;
                        }
                    }
                    if new & SELECT != 0 {
                        return Intent::ToggleQuick;
                    }
                }
            }
            Area::Party => {
                if repeated & UP != 0 {
                    slot = if slot == 0 { 6 } else { slot - 1 };
                    intent = Intent::Move;
                } else if repeated & DOWN != 0 {
                    slot = if slot == 6 { 0 } else { slot + 1 };
                    intent = Intent::Move;
                } else if repeated & LEFT != 0 && self.slot != 0 {
                    self.prev_party_slot = self.slot;
                    slot = 0;
                    intent = Intent::Move;
                } else if repeated & RIGHT != 0 {
                    if self.slot == 0 {
                        slot = self.prev_party_slot;
                        intent = Intent::Move;
                    } else {
                        return Intent::HideParty;
                    }
                } else {
                    let mut goto_box = false;
                    if new & A != 0 {
                        if self.slot == 6 {
                            if self.option == 1 {
                                return Intent::CloseBox;
                            }
                            goto_box = true;
                        } else if let Some(text) = context.first_menu_text {
                            if !context.quick {
                                return Intent::Select;
                            }
                            if let Some(action) = Self::quick_action(text) {
                                return action;
                            }
                        }
                    }
                    if new & B != 0 {
                        if self.option == 1 {
                            return Intent::B;
                        }
                        goto_box = true;
                    }
                    if goto_box {
                        return Intent::HideParty;
                    }
                    if new & SELECT != 0 {
                        return Intent::ToggleQuick;
                    }
                }
            }
            Area::Title => {
                if repeated & UP != 0 {
                    intent = Intent::Move;
                    area = Area::Buttons;
                    slot = 0;
                    self.flip_timer = 1;
                } else if repeated & DOWN != 0 {
                    intent = Intent::Move;
                    area = Area::Box;
                    slot = 2;
                } else {
                    if held_keys & LEFT != 0 {
                        return Intent::ScrollLeft;
                    }
                    if held_keys & RIGHT != 0 {
                        return Intent::ScrollRight;
                    }
                    if context.lr_mode {
                        if held_keys & L != 0 {
                            return Intent::ScrollLeft;
                        }
                        if held_keys & R != 0 {
                            return Intent::ScrollRight;
                        }
                    }
                    if new & A != 0 {
                        return Intent::BoxMenu;
                    }
                    if new & B != 0 {
                        return Intent::B;
                    }
                    if new & SELECT != 0 {
                        return Intent::ToggleQuick;
                    }
                }
            }
            Area::Buttons => {
                if repeated & UP != 0 {
                    intent = Intent::Move;
                    area = Area::Box;
                    slot = if self.slot == 0 { 24 } else { 29 };
                    self.vertical_wrap = -1;
                    self.flip_timer = 1;
                } else if repeated & (DOWN | START) != 0 {
                    intent = Intent::Move;
                    area = Area::Title;
                    slot = 0;
                    self.flip_timer = 1;
                } else if repeated & LEFT != 0 {
                    intent = Intent::Move;
                    slot = if slot == 0 { 1 } else { slot - 1 };
                } else if repeated & RIGHT != 0 {
                    intent = Intent::Move;
                    slot = if slot == 1 { 0 } else { slot + 1 };
                } else {
                    if new & A != 0 {
                        return if slot == 0 {
                            Intent::ShowParty
                        } else {
                            Intent::CloseBox
                        };
                    }
                    if new & B != 0 {
                        return Intent::B;
                    }
                    if new & SELECT != 0 {
                        return Intent::ToggleQuick;
                    }
                }
            }
        }
        if intent == Intent::Move {
            self.set_position(area, slot);
        }
        intent
    }

    fn quick_action(text: u8) -> Option<Intent> {
        matches!(text, 1 | 2 | 3 | 4 | 5 | 12 | 13 | 15).then_some(Intent::QuickAction(text))
    }

    fn set_position(&mut self, area: Area, slot: u8) {
        let (target_x, target_y) = Self::position_coords(area, slot, self.held);
        self.new_area = area;
        self.new_slot = slot;
        self.target_x = target_x;
        self.target_y = target_y;
        self.steps = if self.vertical_wrap != 0 || self.horizontal_wrap != 0 {
            12
        } else {
            6
        };
        if self.flip_timer != 0 {
            self.flip_timer = (self.steps / 2) as u8;
        }
        let x_distance =
            i32::from(target_x) - i32::from(self.x) + i32::from(self.horizontal_wrap) * 192;
        let y_distance =
            i32::from(target_y) - i32::from(self.y) + i32::from(self.vertical_wrap) * 192;
        self.speed_x = (x_distance * 256) / i32::from(self.steps);
        self.speed_y = (y_distance * 256) / i32::from(self.steps);
        self.fixed_x = i32::from(self.x) * 256;
        self.fixed_y = i32::from(self.y) * 256;
        if if self.option == 3 {
            !self.item_moving
        } else {
            self.group_mode == 0 && !self.held
        } {
            self.animation = 1;
        }
        if area == Area::Party && self.area != Area::Party {
            self.prev_party_slot = 1;
            self.shadow_hidden = true;
        }
        match area {
            Area::Party | Area::Title | Area::Buttons => {
                self.priority = 1;
                self.shadow_hidden = true;
                self.shadow_priority = 1;
            }
            Area::Box => {
                if self.group_mode != 0 {
                    self.priority = 0;
                    self.shadow_hidden = true;
                } else {
                    self.priority = 2;
                }
            }
        }
    }

    /// Called after the original party-panel loader completes its twenty steps.
    pub fn start_party(&mut self, held: bool, party_count: usize) {
        self.held = held;
        let slot = if held { party_count.min(5) as u8 } else { 0 };
        if self.yflip {
            self.flip_timer = 1;
        }
        self.set_position(Area::Party, slot);
    }

    /// SetCursorBoxPosition: the hiding party controller owns the saved slot.
    pub fn start_box(&mut self, slot: u8) {
        self.set_position(Area::Box, slot);
    }

    /// Original UpdateCursorPos returns TRUE even on the callback that commits
    /// the new cell. Only the subsequent callback returns FALSE to TaskMain.
    pub fn tick_movement(&mut self) -> bool {
        if self.steps == 0 {
            return self.option == 3 && self.item_animation_active;
        }
        self.steps -= 1;
        if self.steps != 0 {
            self.fixed_x = self.fixed_x.wrapping_add(self.speed_x);
            self.fixed_y = self.fixed_y.wrapping_add(self.speed_y);
            self.x = (self.fixed_x >> 8) as i16;
            self.y = (self.fixed_y >> 8) as i16;
            if self.x > 256 {
                self.x = self.x - 256 + 64;
            }
            if self.x < 64 {
                self.x = 256 - (64 - self.x);
            }
            if self.y > 176 {
                self.y = self.y - 176 - 16;
            }
            if self.y < -16 {
                self.y = 176 - (-16 - self.y);
            }
            if self.flip_timer != 0 {
                self.flip_timer -= 1;
                if self.flip_timer == 0 {
                    self.yflip = !self.yflip;
                }
            }
        } else {
            self.x = self.target_x;
            self.y = self.target_y;
            self.area = self.new_area;
            self.slot = self.new_slot;
            if if self.option == 3 {
                !self.item_moving
            } else {
                self.group_mode == 0 && !self.held
            } {
                self.animation = 1;
            }
            match self.area {
                Area::Buttons => {}
                Area::Title => {}
                Area::Party => {
                    self.shadow_subpriority = 13;
                }
                Area::Box => {
                    if self.group_mode == 0 {
                        self.priority = 1;
                        self.shadow_priority = 2;
                        self.shadow_subpriority = 21;
                        self.shadow_hidden = false;
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROFILES: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-storage-markings/oracle/control/cursor-profiles.csv"
    ));
    const MOTION: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-storage-markings/oracle/control/movement-trace.csv"
    ));

    fn area(raw: i32) -> Area {
        match raw {
            0 => Area::Box,
            1 => Area::Party,
            2 => Area::Title,
            3 => Area::Buttons,
            _ => panic!("invalid source area"),
        }
    }

    fn first_menu_text(option: u8, hand: bool, species: bool) -> Option<u8> {
        match option {
            0 if species => Some(2),
            1 if species => Some(1),
            2 if hand => Some(if species { 4 } else { 5 }),
            2 if species => Some(3),
            _ => None,
        }
    }

    fn host_cursor(option: u8, area: Area, slot: u8, hand: bool) -> Cursor {
        let mut cursor = Cursor::restored(option, area, slot, hand);
        // The independent original-C movement_reset fixture sets a physical
        // sprite's vFlip on Buttons and leaves its invisible flag/anim zero.
        // These are declared host initial conditions, not CreateCursorSprites.
        cursor.yflip = area == Area::Buttons;
        cursor.shadow_hidden = false;
        cursor.animation = 0;
        cursor
    }

    #[test]
    fn original_c_cursor_profiles_match_independent_new_repeat_held_channels() {
        assert!(PROFILES.starts_with(
            "option,area,pos,hand,quick,lr,prev_party,species,joy_new,joy_rept,joy_held,"
        ));
        let mut count = 0;
        for (line_no, line) in PROFILES.lines().enumerate().skip(1) {
            let row: Vec<i32> = line
                .split(',')
                .take(31)
                .map(|n| n.parse().unwrap())
                .collect();
            assert_eq!(row.len(), 31);
            let hand = row[3] != 0;
            let quick = row[4] != 0;
            let mut cursor = host_cursor(row[0] as u8, area(row[1]), row[2] as u8, hand);
            cursor.prev_party_slot = row[6] as u8;
            let context = Context {
                held: hand,
                quick,
                first_menu_text: first_menu_text(row[0] as u8, hand, row[7] != 0),
                lr_mode: row[5] != 0,
                ..Context::default()
            };
            let intent = cursor.input_raw(row[8] as u16, row[9] as u16, row[10] as u16, context);
            let after_quick = if intent == Intent::ToggleQuick {
                !quick
            } else {
                quick
            };
            let actual = [
                i32::from(intent.source_id()),
                cursor.area as i32,
                i32::from(cursor.slot),
                cursor.new_area as i32,
                i32::from(cursor.new_slot),
                i32::from(cursor.x),
                i32::from(cursor.y),
                i32::from(cursor.target_x),
                i32::from(cursor.target_y),
                cursor.speed_x,
                cursor.speed_y,
                i32::from(cursor.steps),
                i32::from(cursor.vertical_wrap),
                i32::from(cursor.horizontal_wrap),
                i32::from(cursor.flip_timer),
                i32::from(cursor.prev_party_slot),
                i32::from(after_quick),
                i32::from(cursor.priority),
                i32::from(cursor.shadow_hidden),
            ];
            assert_eq!(
                &actual[..],
                &row[11..30],
                "original C profile line {}: {}",
                line_no + 1,
                line
            );
            count += 1;
        }
        assert_eq!(count, 176_640);
    }

    #[test]
    fn original_c_cb2_motion_matches_every_wrap_flip_and_delayed_commit_callback() {
        assert!(MOTION.starts_with(
            "test,frame,new_keys,repeat_keys,before_task,before_state,after_task,after_state,"
        ));
        let mut current_name = "";
        let mut cursor = Cursor::new(2);
        let mut active = false;
        let mut frames = 0;
        let mut cases = 0;
        for (line_no, line) in MOTION.lines().enumerate().skip(1) {
            let row: Vec<&str> = line.split(',').collect();
            if !row[0].starts_with("cursor-") {
                continue;
            }
            let value = |index: usize| row[index].parse::<i32>().unwrap();
            if row[0] != current_name {
                current_name = row[0];
                let tags: Vec<&str> = current_name.split('-').collect();
                let initial_area = area(tags[1][1..].parse().unwrap());
                let initial_slot = tags[2][1..].parse::<u8>().unwrap();
                let hand = tags[3] == "h1";
                cursor = host_cursor(2, initial_area, initial_slot, hand);
                let present = match initial_area {
                    Area::Box => matches!(initial_slot, 2 | 11 | 29),
                    Area::Party => initial_slot < 3,
                    _ => false,
                };
                let context = Context {
                    held: hand,
                    first_menu_text: first_menu_text(2, hand, present),
                    ..Context::default()
                };
                let intent =
                    cursor.input_raw(value(2) as u16, value(3) as u16, value(2) as u16, context);
                active = intent == Intent::Move;
                if active {
                    cases += 1;
                }
            } else if active && row[4] == "main" && value(5) == 1 {
                let running = cursor.tick_movement();
                assert_eq!(running, value(7) == 1, "motion callback return {}", line);
            } else {
                active = false;
            }
            if !active {
                continue;
            }
            let actual = [
                cursor.area as i32,
                i32::from(cursor.slot),
                cursor.new_area as i32,
                i32::from(cursor.new_slot),
                i32::from(cursor.x),
                i32::from(cursor.y),
                0,
                i32::from(cursor.yflip),
                i32::from(cursor.animation),
                i32::from(cursor.steps),
            ];
            let expected: Vec<i32> = (8..18).map(value).collect();
            assert_eq!(
                &actual[..],
                &expected[..],
                "original C motion line {}: {}",
                line_no + 1,
                line
            );
            frames += 1;
        }
        // 40 positions * 2 carrying states * 4 directions = 320 source cases.
        // Twelve party-right intents hide the panel, two party-slot0 left
        // presses do nothing, and four title-left/right intents scroll boxes.
        assert_eq!(cases, 302);
        assert_eq!(frames, 2_632);
    }

    #[test]
    fn initial_source_options_and_physical_party_coordinates_are_not_mixed_grid() {
        for option in [0, 2, 3] {
            let cursor = Cursor::new(option);
            assert_eq!(
                (cursor.area(), cursor.slot(), cursor.coords()),
                (Area::Box, 0, (100, 32))
            );
            assert_eq!((cursor.priority(), cursor.shadow_hidden()), (1, false));
            assert_eq!(
                (cursor.shadow_priority(), cursor.shadow_subpriority()),
                (2, 21)
            );
        }
        let cursor = Cursor::new(1);
        assert_eq!((cursor.area(), cursor.coords()), (Area::Party, (104, 52)));
        assert_eq!(
            (cursor.shadow_hidden(), cursor.shadow_subpriority()),
            (true, 13)
        );
        let expected = [
            (104, 52),
            (152, 4),
            (152, 28),
            (152, 52),
            (152, 76),
            (152, 100),
            (152, 132),
        ];
        for (slot, coords) in expected.into_iter().enumerate() {
            assert_eq!(
                Cursor::position_coords(Area::Party, slot as u8, false),
                coords
            );
        }
        assert_eq!(Cursor::position_coords(Area::Buttons, 1, false), (208, 14));
        assert_eq!(Cursor::position_coords(Area::Buttons, 1, true), (208, 8));
    }

    #[test]
    fn quick_box_move_emits_original_group_entry_and_never_single_grab() {
        let mut cursor = Cursor::new(2);
        let context = Context {
            quick: true,
            first_menu_text: Some(3),
            ..Context::default()
        };
        assert_eq!(cursor.input_raw(A, 0, A, context), Intent::MultiMoveStart);
        assert_eq!(cursor.steps(), 0);
        let context = Context {
            held: true,
            first_menu_text: Some(5),
            ..context
        };
        assert_eq!(cursor.input_raw(A, 0, A, context), Intent::QuickAction(5));
        cursor.restore_position(Area::Party, 1, false);
        assert_eq!(
            cursor.input_raw(
                A,
                0,
                A,
                Context {
                    held: false,
                    first_menu_text: Some(3),
                    ..context
                }
            ),
            Intent::QuickAction(3)
        );
    }

    #[test]
    fn item_animation_wait_and_fist_pose_are_owned_by_the_item_caller() {
        let mut cursor = Cursor::new(3);
        cursor.set_animation(3);
        assert_eq!(
            cursor.input_raw(
                0,
                RIGHT,
                RIGHT,
                Context {
                    item_moving: true,
                    ..Context::default()
                }
            ),
            Intent::Move
        );
        assert_eq!(cursor.animation(), 3);
        for _ in 0..6 {
            assert!(cursor.tick_movement());
        }
        assert_eq!(cursor.animation(), 3);
        cursor.set_item_animation_active(true);
        assert!(cursor.tick_movement());
        cursor.set_item_animation_active(false);
        assert!(!cursor.tick_movement());
    }
}
