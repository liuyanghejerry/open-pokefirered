//! The normal storage task owner. Mon contents have one owner, including while
//! the hand is carrying them; physical cells never depend on Vec indices.
use crate::game::FireRedGame;
use crate::mon_markings::MarkMenu;
use crate::storage_action_menu::{Action, ActionPopup};
use crate::storage_box_chooser::{BoxChooser, Selection};
use crate::storage_box_scroll::BoxScroll;
use crate::storage_cursor::{Area, Context, Cursor, Intent};
use crate::storage_group_move::{GroupInput, GroupMove};
use crate::storage_release::{known_move_flags, ReleaseAffine, ReleaseCheck, ReleaseOrigin};
use crate::storage_item_tasks::{ItemTask, ItemTaskKind};
use crate::storage_item_icons::{ItemIcons, ItemInfoSlide};
use crate::storage_scroll_render::{StoragePaletteView, StorageScrollGraphics};
use crate::storage_wallpaper_menu::WallpaperMenu;
use dotzuki_renderer::input::{GbButton, InputState};

#[cfg(test)]
#[path = "tests/storage_core_input_platform_storage_core_tests.rs"]
mod input_platform_storage_core_tests;
use dotzuki_renderer::{FrameBuffer, Rgba};
use firered_data::save::PcBox;
use firered_data::{Mon, Pokedex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    Main,
    Movement,
    Group(u8),
    Selected(u8),
    Mark(u8),
    Carry(Action, u8),
    Compact(u8),
    ShowParty(u8),
    HideParty(u8),
    Withdraw(u8, u8),
    Deposit(u8),
    Error(u8),
    Exit(bool, u8),
    Release(u8),
    Scroll(i8, u8),
    BoxMenu(u8),
    Wallpaper,
    Jump(u8),
    Summary(u8),
    Name(u8),
    Item(ItemTaskKind, u8),
    ItemScroll(i8, u8, u8),
    ItemScrollShown,
    ItemBagChange,
    ItemReopen(u8, u8),
    ItemReshow(u8),
    ItemNameFade(u8),
    ItemNameChange,
    ScreenChange(roundtrip::Screen),
    ScreenReturn,
    Reopen(u8, u8),
    Reshow(u8),
}

/// Icon identity follows the original Sprite pointers, which exchange one
/// callback before SetShiftedMonData exchanges their unique Mon owners.
pub(crate) struct IconView<'a> {
    pub mon: &'a Mon,
    pub center: (i32, i32),
    pub priority: u8,
    pub subpriority: u8,
}

pub(crate) struct ShiftIcons<'a> {
    pub area: Area,
    pub slot: u8,
    pub placed: IconView<'a>,
    pub held: IconView<'a>,
}

#[derive(Clone, Copy, Debug)]
struct ShiftMotion {
    area: Area,
    slot: u8,
    timer: u8,
    original_held_center: (i32, i32),
    original_target_center: (i32, i32),
    original_held_priority: u8,
    target_priority: u8,
    target_subpriority: u8,
}

/// The animation refers to a frozen physical owner. Its presentation never
/// becomes another actionable Mon: the live owner is purged only in state 3.
struct ReleaseSession {
    origin: ReleaseOrigin,
    affine: ReleaseAffine,
}

#[cfg(test)]
#[path = "storage_chooser_flow_tests.rs"]
mod chooser_flow_tests;
#[cfg(test)]
#[path = "storage_deposit_display_tests.rs"]
mod deposit_display_tests;
#[cfg(test)]
#[path = "storage_group_move_flow_tests.rs"]
mod group_move_flow_tests;
#[cfg(test)]
#[path = "storage_group_move_render_tests.rs"]
mod group_move_render_tests;
#[cfg(test)]
#[path = "storage_motion_tests.rs"]
mod motion_tests;
#[cfg(test)]
#[path = "storage_release_flow_tests.rs"]
mod release_flow_tests;

#[path = "storage_item_flow.rs"]
mod item_flow;
#[path = "storage_roundtrip.rs"]
mod roundtrip;
use crate::naming_screen;
#[cfg(test)]
#[path = "storage_item_flow_tests.rs"]
mod item_flow_tests;
#[cfg(test)]
#[path = "tests/storage_core_roundtrip_tests.rs"]
mod roundtrip_tests;

#[cfg(test)]
#[path = "tests/storage_core_original_storage_release_controller_tests.rs"]
mod original_storage_release_controller_tests;
#[cfg(test)]
#[path = "storage_scroll_flow_tests.rs"]
mod scroll_flow_tests;

#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> FireRedGame {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        game.party = vec![mon(0x91), mon(0x62), mon(0x34)];
        game.pc_boxes[0].insert_slot(2, mon(0xe5)).unwrap();
        game.pc_boxes[0].insert_slot(11, mon(0xd9)).unwrap();
        game.pc_boxes[0].insert_slot(29, mon(0xc3)).unwrap();
        game
    }
    fn mon(markings: u8) -> Mon {
        let mut m = Mon::new(Pokedex::shared(), "HORSEA", 20, &["BUBBLE", "SMOKESCREEN"]);
        m.markings = markings;
        m.pokerus = 0x70;
        m.ot_id = 0x12345678;
        m.nickname = format!("MON{markings}");
        m
    }
    fn key(raw: u8) -> InputState {
        crate::mon_markings::test_support::input(raw.into())
    }
    fn tick(r: &mut StorageRuntime, g: &mut FireRedGame, raw: u8) -> bool {
        r.tick(&key(raw), raw.into(), g)
    }
    fn open_mark(r: &mut StorageRuntime, g: &mut FireRedGame) {
        assert!(!tick(r, g, 1));
        assert_eq!(r.task, Task::Selected(0));
        tick(r, g, 0);
        assert_eq!(r.task, Task::Selected(1));
        tick(r, g, 0);
        assert_eq!(r.task, Task::Selected(2));
        while r.popup.as_ref().unwrap().rows()[r.popup.as_ref().unwrap().cursor()] != Action::Mark {
            tick(r, g, 128);
        }
        tick(r, g, 1);
        assert_eq!(r.task, Task::Mark(0));
        assert!(r.marks.is_none());
        // This callback creates the eight objects, and ignores held A.
        tick(r, g, 1);
        assert_eq!(r.task, Task::Mark(1));
        assert_eq!(r.marks.as_ref().unwrap().cursor(), 0);
    }
    #[test]
    fn actual_popup_mark_task_cancel_preserves_all_owners_and_nonmark_fields() {
        for (option, area, slot, holding) in [
            (0, Area::Box, 11, false),
            (1, Area::Party, 1, false),
            (2, Area::Box, 29, true),
            (2, Area::Party, 2, true),
        ] {
            let mut g = game();
            let mut r = StorageRuntime::new(option, g.party.len());
            r.cursor.restore_position(area, slot, holding);
            if holding {
                r.held = Some(mon(0xfa));
            }
            let party = serde_json::to_value(&g.party).unwrap();
            let boxes = serde_json::to_value(&g.pc_boxes).unwrap();
            let held = serde_json::to_value(&r.held).unwrap();
            open_mark(&mut r, &mut g);
            tick(&mut r, &mut g, 1);
            assert_ne!(
                r.marks.as_ref().unwrap().draft_raw(),
                r.marks.as_ref().unwrap().original_raw() & 15
            );
            tick(&mut r, &mut g, 2);
            assert_eq!(r.task, Task::Main);
            assert!(r.marks.is_none());
            assert!(r.popup.is_none());
            assert!(r.message.is_empty());
            assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
            assert_eq!(serde_json::to_value(&g.pc_boxes).unwrap(), boxes);
            assert_eq!(serde_json::to_value(&r.held).unwrap(), held);
        }
    }
    #[test]
    fn ok_changes_only_owner_raw_byte_and_clears_high_bits_through_sparse_save_reload() {
        let mut g = game();
        let mut r = StorageRuntime::new(0, 3);
        r.cursor.restore_position(Area::Box, 11, false);
        let before = serde_json::to_value(&g.pc_boxes).unwrap();
        open_mark(&mut r, &mut g);
        tick(&mut r, &mut g, 1);
        for _ in 0..4 {
            tick(&mut r, &mut g, 128);
        }
        tick(&mut r, &mut g, 1);
        let mut expected = before;
        expected[0]["mons"][1]["markings"] = serde_json::json!(8);
        assert_eq!(serde_json::to_value(&g.pc_boxes).unwrap(), expected);
        let save = g.to_save();
        let reloaded = firered_data::SaveState::from_json(&save.to_json()).unwrap();
        assert_eq!(reloaded.pc_boxes[0].get_slot(11).unwrap().markings, 8);
        assert!(reloaded.pc_boxes[0].get_slot(3).is_none());
        assert_eq!(reloaded.pc_boxes[0].get_slot(29).unwrap().markings, 0xc3);
    }
    #[test]
    fn original_grab_and_place_callback_boundaries_keep_a_single_unique_payload() {
        let mut g = game();
        let mut r = StorageRuntime::new(2, 3);
        r.cursor.restore_position(Area::Box, 11, false);
        r.task = Task::Carry(Action::Move, 0);
        for frame in 0..=20 {
            tick(&mut r, &mut g, 0);
            assert_eq!(r.held.is_some(), frame >= 10, "grab frame{frame}");
            assert_eq!(g.pc_boxes[0].get_slot(11).is_none(), frame >= 10);
            assert_eq!(r.task == Task::Main, frame == 20);
        }
        assert_eq!(r.held.as_ref().unwrap().markings, 0xd9);
        assert!(g.pc_boxes[0].get_slot(12).is_none());
        r.cursor.restore_position(Area::Box, 12, true);
        r.task = Task::Carry(Action::Place, 0);
        for frame in 0..=19 {
            tick(&mut r, &mut g, 0);
            assert_eq!(r.held.is_none(), frame >= 9, "place frame{frame}");
            assert_eq!(g.pc_boxes[0].get_slot(12).is_some(), frame >= 9);
            assert_eq!(r.task == Task::Main, frame == 19);
        }
        assert_eq!(g.pc_boxes[0].get_slot(12).unwrap().markings, 0xd9);
        assert_eq!(g.pc_boxes[0].get_slot(29).unwrap().markings, 0xc3);
    }
    #[test]
    fn held_mark_commits_to_held_then_shift_retains_both_raw_mark_bytes() {
        let mut g = game();
        let mut r = StorageRuntime::new(2, 3);
        r.held = Some(mon(0xfa));
        r.cursor.restore_position(Area::Box, 11, true);
        open_mark(&mut r, &mut g);
        for _ in 0..4 {
            tick(&mut r, &mut g, 128);
        }
        tick(&mut r, &mut g, 1);
        assert_eq!(r.held.as_ref().unwrap().markings, 10);
        assert_eq!(g.pc_boxes[0].get_slot(11).unwrap().markings, 0xd9);
        r.task = Task::Carry(Action::Shift, 0);
        for frame in 0..=19 {
            tick(&mut r, &mut g, 0);
            assert_eq!(
                g.pc_boxes[0].get_slot(11).unwrap().markings,
                if frame >= 18 { 10 } else { 0xd9 }
            );
            assert_eq!(
                r.held.as_ref().unwrap().markings,
                if frame >= 18 { 0xd9 } else { 10 }
            );
        }
    }
    #[test]
    fn party_physical_gap_survives_grab_until_original_compaction_task() {
        let mut g = game();
        let mut r = StorageRuntime::new(2, 3);
        r.party_steps = 20;
        r.cursor.restore_position(Area::Party, 1, false);
        r.task = Task::Carry(Action::Move, 0);
        for frame in 0..=20 {
            tick(&mut r, &mut g, 0);
            if frame >= 10 {
                assert!(r.party_mon(&g.party, 1).is_none());
                assert_eq!(r.party_mon(&g.party, 2).unwrap().markings, 0x34);
            }
        }
        assert_eq!(r.task, Task::Compact(0));
        tick(&mut r, &mut g, 0);
        assert_eq!(r.party_mon(&g.party, 1).unwrap().markings, 0x34);
    }
    #[test]
    fn last_living_party_guard_uses_raw_egg_and_hp_instead_of_vec_length() {
        let mut g = game();
        let mut r = StorageRuntime::new(1, 3);
        g.party[1].hp = 0;
        g.party[2].is_egg = true;
        assert!(r.last_party(&g.party));
        r.action(Action::Store, &mut g);
        assert_eq!(r.task, Task::Error(0));
        assert_eq!(g.party.len(), 3);
        r.held = Some(mon(0xa5));
        r.held.as_mut().unwrap().is_bad_egg = true;
        assert!(!r.can_shift(&g.party));
        r.held.as_mut().unwrap().is_bad_egg = false;
        assert!(r.can_shift(&g.party));
    }
    #[test]
    fn held_exit_is_rejected_and_b_and_close_have_opposite_yes_no_meanings() {
        for close in [false, true] {
            for answer in [0u8, 1, 2] {
                let mut g = game();
                let mut r = StorageRuntime::new(2, 3);
                r.task = Task::Exit(close, 0);
                tick(&mut r, &mut g, 1);
                assert_eq!(r.task, Task::Exit(close, 2));
                assert_eq!(r.choice, 1, "ShowYesNoWindow(0) retains source NO cursor");
                r.choice = usize::from(answer == 1);
                tick(&mut r, &mut g, if answer == 2 { 2 } else { 1 });
                let should_leave = if close { answer == 0 } else { answer != 0 };
                assert_eq!(r.task == Task::Exit(close, 3), should_leave);
                assert_eq!(tick(&mut r, &mut g, 0), should_leave);
            }
        }
        let mut g = game();
        let mut r = StorageRuntime::new(2, 3);
        r.held = Some(mon(0xde));
        r.task = Task::Exit(false, 0);
        tick(&mut r, &mut g, 0);
        assert_eq!(r.task, Task::Exit(false, 1));
        tick(&mut r, &mut g, 64);
        assert_eq!(r.task, Task::Main);
        assert_eq!(r.held.as_ref().unwrap().markings, 0xde);
    }
    #[test]
    fn original_c_withdraw_trace_matches_hand_panel_cursor_and_ownership_each_callback() {
        let mut g = game();
        let mut r = StorageRuntime::new(0, 3);
        r.cursor.restore_position(Area::Box, 11, false);
        r.task = Task::Withdraw(0, 0);
        let (headers, rows) =
            crate::mon_markings::test_support::csv("oracle/control/movement-trace.csv");
        let n = |row: &Vec<String>, name: &str| {
            crate::mon_markings::test_support::n(&headers, row, name)
        };
        let mut compared = 0;
        for row in &rows {
            if row[0] != "withdraw" {
                continue;
            }
            tick(&mut r, &mut g, n(row, "new_keys") as u8);
            assert_eq!(r.held.is_some(), n(row, "hand") != 0, "{row:?}");
            assert_eq!(
                r.hand_y2,
                i16::try_from(n(row, "cursor_y2")).unwrap(),
                "{row:?}"
            );
            assert_eq!(r.cursor.area() as i64, n(row, "area"), "{row:?}");
            assert_eq!(i64::from(r.cursor.slot()), n(row, "pos"), "{row:?}");
            assert_eq!(
                i64::from(r.cursor.steps()),
                n(row, "cursor_steps"),
                "{row:?}"
            );
            assert_eq!(
                i64::from(r.cursor.animation()),
                n(row, "cursor_anim"),
                "{row:?}"
            );
            compared += 1;
        }
        assert_eq!(compared, 110);
        assert_eq!(r.task, Task::Main);
        assert!(g.pc_boxes[0].get_slot(11).is_none());
        assert_eq!(g.party.last().unwrap().markings, 0xd9);
    }
}

pub(crate) struct StorageRuntime {
    option: u8,
    cursor: Cursor,
    task: Task,
    popup: Option<ActionPopup>,
    marks: Option<MarkMenu>,
    held: Option<Mon>,
    party_positions: Vec<u8>,
    party_compaction: Option<(Vec<u8>, u8)>,
    party_colors: u8,
    party_steps: u8,
    saved_box_slot: u8,
    message: String,
    choice: usize,
    deposit_box: usize,
    chooser: Option<BoxChooser>,
    box_scroll: Option<BoxScroll>,
    graphics: Option<Box<StorageScrollGraphics>>,
    wallpaper: Option<WallpaperMenu>,
    group: Option<Box<GroupMove>>,
    // TrySetDisplayMonData retains a presentation even after its source cells
    // are removed. This snapshot is never an actionable Mon or save owner.
    group_display: Option<Option<Box<Mon>>>,
    // ResetForPokeStorage seeds BG first. Wallpaper's explicit fade owner
    // preserves the global toggle between completed changes.
    palette_obj_first: bool,
    // PrintDisplayMonInfo and its front sprite retain their old presentation
    // until ResetSelectionAfterDeposit. This read-only snapshot never owns
    // an actionable party/box/held slot and is never written back or saved.
    deposit_display: Option<Box<Mon>>,
    hand_y2: i16,
    hand_age: u32,
    hand_started: bool,
    previous_animation: u8,
    held_priority: u8,
    shift_motion: Option<ShiftMotion>,
    display_mosaic: u8,
    quick: bool,
    release_name: String,
    release_check: Box<ReleaseCheck>,
    release: Option<Box<ReleaseSession>>,
    // InitCanReleaseMonVars retains its scratch copy after the task exits.
    // A box conversion is scratch-only and must not heal the live owner.
    release_snapshot: Option<Box<Mon>>,
    // Cached display data stays unchanged while party icons compact. This is
    // presentation only, like deposit_display, and is never saved or purged.
    release_display: Option<Option<Box<Mon>>>,
    release_last_affine: Option<serde_json::Value>,
    // The PC Summary adapter owns its dataset and returns its physical cell.
    summary: Option<Box<crate::storage_summary::PcSummary>>,
    owner_name: String,
    owner_id: u32,
    naming: Option<Box<naming_screen::NamingScreen>>,
    // sLastUsedBox survives all screen callbacks but starts on fresh entry.
    entry_box: Option<u8>,
    roundtrip_slot: Option<u8>,
    items: Option<Box<ItemIcons>>,
    item_display: Option<Option<Box<Mon>>>,
    item_info: Option<ItemInfoSlide>,
    item_info_id: u16,
    item_fade: Option<crate::fade::PaletteFade>,
    item_bag: Option<Box<crate::storage_item_bag::PcItemBag>>,
    // Module-static sMovingItemId survives FreePokeStorageData. Retain only
    // an active IN_HAND sprite; an old movingItemId is not an owner.
    item_saved_hand: u16,
    item_chosen_bag: u16,
    grab_source: Option<(Area, u8)>,
}

impl StorageRuntime {
    pub(crate) fn naming_owns_callback(&self) -> bool { self.naming.is_some() }

    pub(crate) fn naming_callback_in_progress(&self) -> bool {
        self.naming.as_ref().is_some_and(|naming| naming.callback_in_progress())
    }

    /// The active callback can be naming or Summary rather than storage.
    pub(crate) fn help_owner_context(&self) -> Option<u8> {
        if let Some(bag) = &self.item_bag {
            Some(bag.help_context())
        } else if let Some(naming) = &self.naming {
            naming.help_context()
        } else {
            self.summary.as_ref().map(|summary| summary.help_context())
        }
    }
    #[cfg(test)]
    pub(crate) fn fixture_cursor(&mut self, area: Area, slot: u8) {
        self.cursor
            .restore_position(area, slot, self.held.is_some());
    }
    #[cfg(test)]
    pub(crate) fn fixture_hand_age(&self) -> u32 {
        self.hand_age
    }
    #[cfg(test)]
    pub(crate) fn fixture_jump(&mut self, target: u8) {
        self.deposit_box = usize::from(target);
        self.task = Task::Jump(2);
    }
    #[cfg(test)]
    pub(crate) fn fixture_stop_box_arrows(&mut self) {
        self.animate_box_arrows(false);
    }
    pub fn new(option: u8, party_count: usize) -> Self {
        Self {
            option,
            cursor: Cursor::new(option),
            task: Task::Main,
            popup: None,
            marks: None,
            held: None,
            party_positions: (0..party_count.min(6) as u8).collect(),
            party_compaction: None,
            party_colors: (1u8 << party_count.min(6)) - 1,
            party_steps: if option == 1 { 20 } else { 0 },
            saved_box_slot: 0,
            message: String::new(),
            choice: 0,
            deposit_box: 0,
            chooser: None,
            box_scroll: None,
            graphics: None,
            wallpaper: None,
            group: None,
            group_display: None,
            palette_obj_first: false,
            deposit_display: None,
            hand_y2: 0,
            hand_age: 0,
            hand_started: false,
            previous_animation: 0,
            held_priority: 2,
            shift_motion: None,
            display_mosaic: 0,
            quick: false,
            release_name: String::new(),
            release_check: Box::new(ReleaseCheck {
                origin: ReleaseOrigin::Box(0, 0),
                is_surf: false,
                is_dive: false,
                state: 0,
                box_id: 0,
                pos: 0,
                resolved: false,
                status: 0,
            }),
            release: None,
            release_snapshot: None,
            release_display: None,
            release_last_affine: None,
            summary: None,
            owner_name: String::new(),
            owner_id: 0,
            naming: None,
            entry_box: None,
            roundtrip_slot: None,
            items: (option == 3).then(|| Box::new(ItemIcons::new(true))),
            item_display: None,
            item_info: None,
            item_info_id: 0,
            item_fade: None,
            item_bag: None,
            item_saved_hand: 0,
            item_chosen_bag: 0,
            grab_source: None,
        }
    }
    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }
    pub(crate) fn initialize_box_graphics(&mut self, boxidx: usize, boxes: &[PcBox]) {
        self.entry_box.get_or_insert(boxidx as u8);
        let mut graphics = StorageScrollGraphics::new(boxidx as u8, boxes);
        graphics.set_move_items(self.option == 3);
        if self.cursor.area() == Area::Title {
            graphics.animate_arrows(true);
        }
        self.graphics = Some(Box::new(graphics));
        self.palette_obj_first = false;
    }
    pub(crate) fn graphics(&self) -> Option<&StorageScrollGraphics> {
        self.graphics.as_deref()
    }
    pub(crate) fn group(&self) -> Option<&GroupMove> {
        self.group.as_deref()
    }
    fn group_is_moving_mon(&self) -> bool {
        self.group.as_ref().is_some_and(|g| g.is_mon_being_moved())
    }
    fn refresh_group_display(&mut self, game: &FireRedGame) {
        self.group_display = Some(
            self.selected(&game.party, &game.pc_boxes, game.pc_box_cursor)
                .cloned()
                .map(Box::new),
        );
    }
    fn animate_box_arrows(&mut self, animate: bool) {
        if let Some(graphics) = &mut self.graphics {
            graphics.animate_arrows(animate);
        }
    }
    fn begin_box_scroll(&mut self, from: u8, to: u8) {
        let mut control = BoxScroll::new(from, to);
        if let Some(graphics) = &self.graphics {
            control.set_bg2_x(graphics.bg2_x());
        }
        self.box_scroll = Some(control);
    }
    /// Source task phase, before the callback's AnimateSprites pass.
    fn scroll_callback(&mut self, boxes: &[PcBox]) -> Option<u8> {
        let control = self.box_scroll.as_mut().expect("scroll task owns control");
        let graphics = self
            .graphics
            .as_mut()
            .expect("storage graphics initialized");
        let icons_busy = control.state() == 2 && graphics.update_icons();
        let busy = control.tick_with_readiness(false, icons_busy);
        let actions = control.actions();
        if actions.load_wallpaper {
            graphics.load_wallpaper(control.target_box(), control.direction(), boxes);
        }
        if actions.start_icons_title_arrows {
            graphics.start_scroll(control.target_box(), control.direction(), boxes);
        }
        graphics.set_bg2_x(control.bg2_x());
        if actions.cycle_title_stop_arrows {
            graphics.finish_scroll();
        }
        if busy {
            None
        } else {
            graphics.end_scroll_display();
            Some(control.target_box())
        }
    }
    pub fn party_steps(&self) -> u8 {
        self.party_steps
    }
    pub fn held(&self) -> Option<&Mon> {
        self.held.as_ref()
    }
    pub fn hand_y2(&self) -> i16 {
        self.hand_y2
    }
    pub fn held_icon_center(&self) -> (i32, i32) {
        let (x, y) = self.cursor.coords();
        (i32::from(x), i32::from(y) + i32::from(self.hand_y2) + 4)
    }
    pub fn shift_icons<'a>(
        &'a self,
        party: &'a [Mon],
        boxes: &'a [PcBox],
        boxidx: usize,
    ) -> Option<ShiftIcons<'a>> {
        let motion = self.shift_motion?;
        let original_held = self.held.as_ref()?;
        let original_target = self.selected(party, boxes, boxidx)?;
        // ShiftMons uses signed C division, not Sin's arithmetic shift.
        let dx = i32::from(firered_data::trig::sine_table()[usize::from(motion.timer) * 8]) / 16;
        let dy = i32::from(motion.timer.div_ceil(2));
        let held_center = (
            motion.original_held_center.0 - dx,
            motion.original_held_center.1 + dy,
        );
        let target_center = (
            motion.original_target_center.0 + dx,
            motion.original_target_center.1 - dy,
        );
        let cursor_priority = if motion.area == Area::Box { 2 } else { 1 };
        let (held_priority, held_subpriority, target_priority, target_subpriority) =
            if motion.timer >= 8 {
                (
                    motion.target_priority,
                    motion.target_subpriority,
                    cursor_priority,
                    7,
                )
            } else {
                (
                    motion.original_held_priority,
                    7,
                    motion.target_priority,
                    motion.target_subpriority,
                )
            };
        let (placed, held) = if motion.timer == 16 {
            // The same CB2's AnimateSprites invokes SpriteCB_HeldMon on the
            // newly moving Sprite, while its Mon data still belongs to the cell.
            (
                IconView {
                    mon: original_held,
                    center: held_center,
                    priority: held_priority,
                    subpriority: held_subpriority,
                },
                IconView {
                    mon: original_target,
                    center: self.held_icon_center(),
                    priority: target_priority,
                    subpriority: target_subpriority,
                },
            )
        } else {
            (
                IconView {
                    mon: original_target,
                    center: target_center,
                    priority: target_priority,
                    subpriority: target_subpriority,
                },
                IconView {
                    mon: original_held,
                    center: held_center,
                    priority: held_priority,
                    subpriority: held_subpriority,
                },
            )
        };
        Some(ShiftIcons {
            area: motion.area,
            slot: motion.slot,
            placed,
            held,
        })
    }
    fn begin_shift_motion(&mut self) {
        let area = self.cursor.area();
        let slot = self.cursor.slot();
        let target_center = if area == Area::Box {
            (
                100 + 24 * i32::from(slot % 6),
                44 + 24 * i32::from(slot / 6),
            )
        } else {
            self.party_icon_center(usize::from(slot))
        };
        self.shift_motion = Some(ShiftMotion {
            area,
            slot,
            timer: 0,
            original_held_center: self.held_icon_center(),
            original_target_center: target_center,
            original_held_priority: self.held_priority,
            target_priority: if area == Area::Box { 2 } else { 1 },
            target_subpriority: if area == Area::Box { 19 - slot % 6 } else { 12 },
        });
    }
    /// CB2_PokeStorage still calls AnimateSprites during the CRT loader,
    /// while Task_InitPokeStorage keeps normal menu input suspended.
    pub fn animate_loading(&mut self) {
        self.advance_hand_clock();
        if let Some(chooser) = &mut self.chooser {
            chooser.animate();
        }
        self.animate_items();
    }
    pub fn held_priority(&self) -> u8 {
        self.held_priority
    }
    pub fn held_subpriority(&self) -> u8 {
        7
    }
    pub fn quick_mode(&self) -> bool {
        self.quick
    }
    pub fn display_mosaic(&self) -> u8 {
        self.display_mosaic
    }
    pub fn hand_frame(&self) -> usize {
        match self.cursor.animation() {
            0 => ((self.hand_age / 30) % 2) as usize,
            1 => 0,
            2 => 2,
            _ => 3,
        }
    }
    fn advance_hand_clock(&mut self) {
        // BeginAnim displays command0 on its first AnimateSprites callback;
        // only subsequent callbacks consume its 30-frame duration. Restarts
        // at the task tail already display their first command on that CB.
        if self.hand_started {
            self.hand_age = self.hand_age.wrapping_add(1);
        } else {
            self.hand_started = true;
            self.hand_age = 0;
        }
    }
    pub fn party_mon<'a>(&self, party: &'a [Mon], slot: usize) -> Option<&'a Mon> {
        self.party_positions
            .iter()
            .position(|&p| usize::from(p) == slot)
            .and_then(|i| party.get(i))
    }
    pub fn party_occupancy(&self, party: &[Mon]) -> u8 {
        let _ = party;
        self.party_colors
    }
    pub fn party_icon_center(&self, slot: usize) -> (i32, i32) {
        let point = |slot: u8| {
            if slot == 0 {
                (104, 64)
            } else {
                (152, 16 + 24 * (i32::from(slot) - 1))
            }
        };
        let target = point(slot as u8);
        if let Some((old, age)) = &self.party_compaction {
            if let Some(&old_slot) = old.get(slot) {
                let from = point(old_slot);
                let step = i32::from((*age).min(8));
                return (
                    (from.0 * 8 + (target.0 - from.0) * step) / 8,
                    (from.1 * 8 + (target.1 - from.1) * step) / 8,
                );
            }
        }
        target
    }
    fn selected<'a>(&self, party: &'a [Mon], boxes: &'a [PcBox], boxidx: usize) -> Option<&'a Mon> {
        match self.cursor.area() {
            Area::Box => boxes.get(boxidx)?.get_slot(self.cursor.slot() as usize),
            Area::Party => self.party_mon(party, self.cursor.slot() as usize),
            _ => None,
        }
    }
    pub fn display_mon<'a>(
        &'a self,
        party: &'a [Mon],
        boxes: &'a [PcBox],
        boxidx: usize,
    ) -> Option<&'a Mon> {
        if let Some(display) = &self.item_display {
            return display.as_deref();
        }
        if let Some(display) = &self.release_display {
            return display.as_deref();
        }
        if let Some(display) = &self.deposit_display {
            return Some(display.as_ref());
        }
        if let Some(display) = &self.group_display {
            return display.as_deref();
        }
        self.held
            .as_ref()
            .or_else(|| self.selected(party, boxes, boxidx))
    }
    fn set_marks(&mut self, game: &mut FireRedGame, raw: u8) {
        if let Some(m) = self.held.as_mut() {
            m.markings = raw;
            return;
        }
        match self.cursor.area() {
            Area::Party => {
                if let Some(i) = self
                    .party_positions
                    .iter()
                    .position(|&s| s == self.cursor.slot())
                {
                    game.party[i].markings = raw;
                }
            }
            Area::Box => {
                if let Some(m) =
                    game.pc_boxes[game.pc_box_cursor].get_slot_mut(self.cursor.slot() as usize)
                {
                    m.markings = raw;
                }
            }
            _ => {}
        }
    }
    fn remove_selected(&mut self, game: &mut FireRedGame) -> Option<Mon> {
        match self.cursor.area() {
            Area::Party => {
                let i = self
                    .party_positions
                    .iter()
                    .position(|&s| s == self.cursor.slot())?;
                self.party_positions.remove(i);
                Some(game.party.remove(i))
            }
            Area::Box => game.pc_boxes[game.pc_box_cursor].remove_slot(self.cursor.slot() as usize),
            _ => None,
        }
    }
    fn put_selected(&mut self, game: &mut FireRedGame, mut mon: Mon) -> Result<Option<Mon>, Mon> {
        match self.cursor.area() {
            Area::Party => {
                if let Some(i) = self
                    .party_positions
                    .iter()
                    .position(|&s| s == self.cursor.slot())
                {
                    Ok(Some(std::mem::replace(&mut game.party[i], mon)))
                } else if self.cursor.slot() < 6 && game.party.len() < 6 {
                    let i = self
                        .party_positions
                        .partition_point(|&p| p < self.cursor.slot());
                    self.party_positions.insert(i, self.cursor.slot());
                    game.party.insert(i, mon);
                    Ok(None)
                } else {
                    Err(mon)
                }
            }
            Area::Box => {
                Self::restore_pp(&mut mon);
                game.pc_boxes[game.pc_box_cursor].insert_slot(self.cursor.slot() as usize, mon)
            }
            _ => Err(mon),
        }
    }
    fn restore_pp(mon: &mut Mon) {
        for (i, (name, pp)) in mon.moves.iter_mut().enumerate().take(4) {
            *pp = crate::bag_use::max_pp_with_bonus(
                Pokedex::shared().move_(name).map_or(0, |m| m.pp),
                mon.pp_ups[i],
            );
        }
    }
    fn box_to_mon(mon: &mut Mon) {
        *mon = crate::storage_summary::boxed_to_mon(mon);
    }
    fn update_party_colors(&mut self) {
        self.party_colors = self
            .party_positions
            .iter()
            .fold(0, |bits, &slot| bits | (1 << slot));
    }
    fn compact(&mut self, party: &[Mon]) {
        let old = self.party_positions.clone();
        self.party_positions = (0..party.len() as u8).collect();
        self.party_compaction = if self.party_steps != 0 && old != self.party_positions {
            Some((old, 0))
        } else {
            None
        };
        if self.party_steps == 0 {
            self.update_party_colors();
        }
    }
    fn clear(&mut self) {
        self.popup = None;
        self.marks = None;
        self.message.clear();
    }
    fn close_chooser(&mut self) {
        if let Some(mut chooser) = self.chooser.take() {
            chooser.destroy();
        }
    }
    fn main(&mut self) {
        self.clear();
        self.deposit_display = None;
        self.release_display = None;
        if let Some(release) = self.release.take() {
            self.release_last_affine = Some(serde_json::json!({
                "origin": release.origin.debug(), "affine": release.affine.debug(),
            }));
        }
        self.task = Task::Main;
        if self.option != 3 { self.item_fade = None; }
    }
    fn acknowledge(input: &InputState) -> bool {
        input.pressed_mask() & 0xf3 != 0
    }
    fn sound(game: &mut FireRedGame, n: u8) {
        for _ in 0..n {
            game.sfx.play(firered_data::sfx::SE_SELECT);
        }
    }
    fn other_alive(&self, party: &[Mon]) -> usize {
        self.party_positions
            .iter()
            .zip(party)
            .filter(|(slot, m)| {
                **slot != self.cursor.slot()
                    && m.species != "NONE"
                    && !m.species.is_empty()
                    && !m.is_egg
                    && m.hp != 0
            })
            .count()
    }
    fn last_party(&self, party: &[Mon]) -> bool {
        self.cursor.area() == Area::Party && self.held.is_none() && self.other_alive(party) == 0
    }
    fn can_shift(&self, party: &[Mon]) -> bool {
        self.held.as_ref().is_some_and(|m| {
            self.cursor.area() != Area::Party
                || self.other_alive(party) != 0
                || (!m.summary_is_egg() && m.hp != 0)
        })
    }
    fn action(&mut self, action: Action, game: &mut FireRedGame) {
        if self.option == 3 {
            self.item_action(action, game);
            return;
        }
        if matches!(action, Action::Move | Action::Store | Action::Release)
            && self.last_party(&game.party)
            || action == Action::Shift && !self.can_shift(&game.party)
        {
            self.task = Task::Error(0);
            return;
        }
        let display = self.display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor);
        if action == Action::Release && display.is_some_and(Mon::summary_is_egg) {
            self.task = Task::Error(1);
            return;
        }
        if (matches!(action, Action::Store | Action::Release)
            || (matches!(action, Action::Place | Action::Shift) && self.cursor.area() == Area::Box))
            && display.is_some_and(|m| {
                m.held_item
                    .as_deref()
                    .and_then(|name| firered_data::ItemDb::shared().get(name))
                    .is_some_and(|item| item.item_type.as_deref() == Some("MAIL"))
            })
        {
            self.task = Task::Error(2);
            return;
        }
        if action == Action::Cancel {
            self.main();
            return;
        }
        Self::sound(game, 1);
        match action {
            Action::Mark => self.task = Task::Mark(0),
            Action::Move | Action::Place | Action::Shift => {
                self.clear();
                self.task = Task::Carry(action, 0);
            }
            Action::Withdraw => {
                self.clear();
                self.task = Task::Withdraw(0, 0);
            }
            Action::Store => {
                self.clear();
                self.task = Task::Deposit(0);
            }
            Action::Summary => self.task = Task::Summary(0),
            Action::Release => self.task = Task::Release(0),
            Action::Cancel => {}
            Action::TakeItem | Action::GiveItem | Action::GiveFromBag | Action::SwitchItem
            | Action::ItemToBag | Action::ItemInfo => {}
        }
    }
    /// One complete original task callback. Returns true only when the PC's
    /// CRT turn-off task should take ownership on the following callback.
    pub fn tick(&mut self, input: &InputState, repeated: u16, game: &mut FireRedGame) -> bool {
        if self.item_bag.is_some() {
            self.tick_item_bag(input, repeated, game);
            return false;
        }
        if self.naming.is_some() {
            self.tick_pc_naming(input, game);
            return false;
        }
        if self.summary.is_some() {
            self.tick_pc_summary(input, game);
            return false;
        }
        if matches!(self.task, Task::Reopen(..) | Task::Reshow(..) | Task::ScreenReturn) {
            self.tick_roundtrip_return(game);
            return false;
        }
        if matches!(self.task, Task::ItemReopen(..) | Task::ItemReshow(..)) {
            self.tick_item_reopen(game);
            return false;
        }
        if self.graphics.is_none() {
            self.initialize_box_graphics(game.pc_box_cursor, &game.pc_boxes);
        }
        if self.items.is_some() && self.item_display.is_none() { self.initialize_items(game); }
        if let Some(items) = &self.items {
            self.cursor.set_item_animation_active(items.animation_active());
        }
        self.advance_hand_clock();
        let mut exit = false;
        match self.task {
            Task::Main if self.group.as_ref().is_some_and(|g| g.mode() != 0) => {
                let display_has_species = self
                    .display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
                    .is_some();
                let intent = self.group.as_mut().unwrap().input_raw(
                    input.pressed_mask(),
                    repeated,
                    input.raw_current(),
                    game.button_mode == 1,
                    &mut self.cursor,
                    game.pc_box_cursor,
                    display_has_species,
                    &game.pc_boxes,
                );
                match intent {
                    GroupInput::None => {}
                    GroupInput::Unable => {
                        game.sfx.play(firered_data::sfx::SE_FAILURE);
                    }
                    GroupInput::Scroll(dir) => {
                        Self::sound(game, 1);
                        let target = (game.pc_box_cursor as isize + isize::from(dir))
                            .rem_euclid(game.pc_boxes.len() as isize)
                            as u8;
                        self.begin_box_scroll(game.pc_box_cursor as u8, target);
                        self.task = Task::Scroll(dir, 0);
                    }
                    GroupInput::Single => {
                        self.group_display = None;
                        self.group.as_mut().unwrap().set_function(1);
                        self.task = Task::Group(8);
                    }
                    GroupInput::ChangeSelection | GroupInput::Move => {
                        Self::sound(game, 1);
                        self.group.as_mut().unwrap().set_function(
                            if matches!(intent, GroupInput::ChangeSelection) {
                                2
                            } else {
                                4
                            },
                        );
                        self.task = Task::Group(9);
                    }
                    GroupInput::Grab => {
                        self.group.as_mut().unwrap().set_function(3);
                        self.task = Task::Group(7);
                    }
                    GroupInput::Place => {
                        Self::sound(game, 1);
                        game.record_pc_group_move(
                            self.group.as_ref().unwrap().source_box(),
                            game.pc_box_cursor as u8,
                        );
                        self.group.as_mut().unwrap().set_function(5);
                        self.task = Task::Group(7);
                    }
                }
            }
            Task::Main if self.option == 3 => self.item_main(input, repeated, game),
            Task::Main => {
                let popup = ActionPopup::new(
                    self.option,
                    self.cursor.area() as u8,
                    self.held.is_some(),
                    self.selected(&game.party, &game.pc_boxes, game.pc_box_cursor)
                        .is_some(),
                );
                let first = popup
                    .as_ref()
                    .and_then(|p| p.rows().first())
                    .map(|r| *r as u8);
                let intent = self.cursor.input(
                    input,
                    repeated,
                    Context {
                        held: self.held.is_some(),
                        quick: self.quick,
                        first_menu_text: first,
                        lr_mode: game.button_mode == 1,
                        ..Context::default()
                    },
                );
                match intent {
                    Intent::Move => {
                        if self.cursor.area() == Area::Title {
                            self.animate_box_arrows(false);
                        }
                        Self::sound(game, 1);
                        self.task = Task::Movement;
                    }
                    Intent::Select => self.task = Task::Selected(0),
                    Intent::ShowParty => {
                        if self.option == 0 {
                            self.message = "Which one will you take?".into();
                            self.task = Task::Error(5);
                        } else {
                            self.saved_box_slot = self.cursor.slot();
                            self.task = Task::ShowParty(0);
                        }
                    }
                    Intent::HideParty => self.task = Task::HideParty(0),
                    Intent::B => self.task = Task::Exit(false, 0),
                    Intent::CloseBox => self.task = Task::Exit(true, 0),
                    Intent::ScrollLeft | Intent::ScrollRight => {
                        let dir = if intent == Intent::ScrollLeft { -1 } else { 1 };
                        Self::sound(game, 1);
                        let target = (game.pc_box_cursor as isize + dir as isize)
                            .rem_euclid(game.pc_boxes.len() as isize)
                            as u8;
                        self.begin_box_scroll(game.pc_box_cursor as u8, target);
                        self.task = Task::Scroll(dir, 0);
                    }
                    Intent::ToggleQuick => self.quick = !self.quick,
                    Intent::BoxMenu => {
                        self.animate_box_arrows(false);
                        self.choice = 0;
                        self.task = Task::BoxMenu(0);
                    }
                    Intent::QuickAction(a) => {
                        if let Some(a) = [
                            Action::Cancel,
                            Action::Store,
                            Action::Withdraw,
                            Action::Move,
                            Action::Shift,
                            Action::Place,
                        ]
                        .get(a as usize)
                        {
                            self.action(*a, game);
                        }
                    }
                    Intent::MultiMoveStart => {
                        Self::sound(game, 1);
                        self.refresh_group_display(game);
                        let group = self.group.get_or_insert_with(|| Box::new(GroupMove::new()));
                        group.begin_selection();
                        self.cursor.set_group_mode(1);
                        self.task = Task::Group(7);
                    }
                    Intent::None => {}
                }
            }
            Task::Movement => {
                let was = self.cursor.steps();
                if !self.cursor.tick_movement() {
                    if self.cursor.area() == Area::Title {
                        self.animate_box_arrows(true);
                    }
                    if self.held.is_none()
                        && self
                            .display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
                            .is_some()
                    {
                        self.display_mosaic = 10;
                    }
                    self.task = Task::Main;
                }
                if was == 1 {
                    self.group_display = None;
                    if self.option == 3 { self.refresh_item_display(game); }
                }
                if self.held.is_some() && was == 1 {
                    match self.cursor.area() {
                        Area::Box => self.held_priority = 2,
                        Area::Party | Area::Buttons => self.held_priority = 1,
                        // DoCursorNewPosUpdate only restarts scroll arrows
                        // on the title; it leaves the held OBJ priority intact.
                        Area::Title => {}
                    }
                }
            }
            Task::Group(state) => {
                let was = self.cursor.steps();
                let busy = self.group.as_mut().unwrap().run_function(
                    &mut self.cursor,
                    &mut self.hand_y2,
                    game.pc_box_cursor,
                    &mut game.pc_boxes,
                    false,
                );
                if was == 1 && !self.group_is_moving_mon() {
                    self.refresh_group_display(game);
                }
                if !busy {
                    if state == 8 {
                        self.group_display = None;
                        self.task = Task::Carry(Action::Move, 0);
                    } else {
                        if state == 9 && !self.group_is_moving_mon() {
                            self.display_mosaic = 10;
                        }
                        if self.group.as_ref().unwrap().function() == 5 {
                            self.group_display = None;
                        }
                        self.task = Task::Main;
                    }
                }
            }
            Task::Selected(state) => match state {
                0 => {
                    if self.display_mosaic == 0 {
                        Self::sound(game, 1);
                        self.message = format!(
                            "{} is selected.",
                            self.display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
                                .map_or("", Mon::display_name)
                        );
                        if self.option == 3 {
                            self.message = self.item_selection_message();
                            self.popup = self.item_popup(game);
                        } else {
                            self.popup = ActionPopup::new(
                                self.option,
                                self.cursor.area() as u8,
                                self.held.is_some(),
                                self.selected(&game.party, &game.pc_boxes, game.pc_box_cursor)
                                    .is_some(),
                            );
                        }
                        self.task = Task::Selected(1);
                    }
                }
                1 => self.task = Task::Selected(2),
                _ => {
                    if let Some(popup) = &mut self.popup {
                        let tick = popup.update(input);
                        Self::sound(game, tick.select_sounds);
                        if let Some(a) = tick.answer {
                            self.action(a, game);
                        } else if tick.cancelled {
                            self.main();
                        }
                    }
                }
            },
            Task::Mark(0) => {
                self.popup = None;
                self.message = "Mark your POKéMON.".into();
                let raw = self
                    .display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
                    .map_or(0, |m| m.markings);
                self.marks = Some(MarkMenu::new(raw));
                self.task = Task::Mark(1);
            }
            Task::Mark(_) => {
                if let Some(menu) = &mut self.marks {
                    let tick = menu.update(input);
                    Self::sound(game, tick.select_sounds);
                    if !tick.still_open {
                        self.set_marks(game, tick.result_raw);
                        self.main();
                    }
                }
            }
            Task::Error(kind) => {
                if kind < 5 {
                    game.sfx.play(firered_data::sfx::SE_FAILURE);
                    self.popup = None;
                    self.message = match kind {
                        0 => "That's your last POKéMON!",
                        1 => "You can't release an EGG.",
                        2 => "Please remove the MAIL.",
                        3 => "You're holding a POKéMON!",
                        _ => "Your party's full!",
                    }
                    .into();
                    self.task = Task::Error(6);
                } else if Self::acknowledge(input) {
                    self.main();
                }
            }
            Task::Carry(a, n) => {
                if n == 0 {
                    self.task = Task::Carry(a, 1);
                } else if a == Action::Shift {
                    if n == 1 {
                        self.cursor.set_animation(2);
                        self.begin_shift_motion();
                    } else if n <= 17 {
                        if let Some(motion) = &mut self.shift_motion {
                            motion.timer += 1;
                            if motion.timer == 16 {
                                self.held_priority = if motion.area == Area::Box { 2 } else { 1 };
                            }
                        }
                    }
                    if n == 18 {
                        if let Some(mon) = self.held.take() {
                            let dst_area = self.cursor.area();
                            let dst_box = game.pc_box_cursor as u8;
                            let mon_sp = game.native_species_id(mon.species_or_egg());
                            match self.put_selected(game, mon) {
                                Ok(Some(mut old)) => {
                                    let old_sp = game.native_species_id(old.species_or_egg());
                                    if let Some((src_area, src_box)) = self.grab_source {
                                        match (src_area, dst_area) {
                                            (Area::Box, Area::Box) => {
                                                let [a0, a1] = mon_sp.to_le_bytes();
                                                let [b0, b1] = old_sp.to_le_bytes();
                                                if src_box != dst_box {
                                                    game.record_quest_log_event(20, &[a0, a1, b0, b1, src_box, dst_box]);
                                                } else {
                                                    game.record_quest_log_event(21, &[a0, a1, b0, b1, dst_box, 0]);
                                                }
                                            }
                                            (Area::Party, Area::Box) => {
                                                let [p0, p1] = mon_sp.to_le_bytes();
                                                let [b0, b1] = old_sp.to_le_bytes();
                                                game.record_quest_log_event(22, &[p0, p1, b0, b1, dst_box, 0]);
                                            }
                                            (Area::Box, Area::Party) => {
                                                let [p0, p1] = old_sp.to_le_bytes();
                                                let [b0, b1] = mon_sp.to_le_bytes();
                                                game.record_quest_log_event(22, &[p0, p1, b0, b1, src_box, 0]);
                                            }
                                            _ => {}
                                        }
                                    }
                                    self.grab_source = Some((dst_area, dst_box));
                                    if dst_area == Area::Box {
                                        Self::box_to_mon(&mut old);
                                    }
                                    self.held = Some(old);
                                }
                                Ok(None) => {
                                    self.grab_source = None;
                                }
                                Err(mon) => self.held = Some(mon),
                            }
                        }
                        self.shift_motion = None;
                        self.cursor.set_animation(3);
                    }
                    if n >= 19 {
                        self.display_mosaic = 10;
                        self.task = Task::Main;
                    } else {
                        self.task = Task::Carry(a, n + 1);
                    }
                } else {
                    let commit = if a == Action::Move { 10 } else { 9 };
                    let end = if a == Action::Move { 20 } else { 19 };
                    if a == Action::Move && n == 1 {
                        self.cursor.set_animation(2);
                    }
                    if a == Action::Place && n == 18 {
                        self.cursor.set_animation(0);
                    }
                    self.hand_y2 = if a == Action::Move {
                        if n < commit {
                            n.saturating_sub(1).min(8) as i16
                        } else {
                            18u8.saturating_sub(n).min(8) as i16
                        }
                    } else if n < commit {
                        n.min(8) as i16
                    } else {
                        17u8.saturating_sub(n).min(8) as i16
                    };
                    if n == commit {
                        if a == Action::Move {
                            let boxed = self.cursor.area() == Area::Box;
                            self.held_priority = if boxed { 2 } else { 1 };
                            self.held = self.remove_selected(game);
                            if self.held.is_some() {
                                self.grab_source = Some((self.cursor.area(), game.pc_box_cursor as u8));
                            }
                            if boxed {
                                if let Some(mon) = &mut self.held {
                                    Self::box_to_mon(mon);
                                }
                            }
                            self.cursor.set_animation(3);
                        } else if let Some(mon) = self.held.take() {
                            let dst_area = self.cursor.area();
                            let dst_box = game.pc_box_cursor as u8;
                            let sp = game.native_species_id(mon.species_or_egg());
                            match self.put_selected(game, mon) {
                                Ok(displaced) => {
                                    if displaced.is_none() {
                                        if let Some((src_area, src_box)) = self.grab_source.take() {
                                            let [s0, s1] = sp.to_le_bytes();
                                            match (src_area, dst_area) {
                                                (Area::Box, Area::Box) if src_box != dst_box => {
                                                    game.record_quest_log_event(23, &[s0, s1, src_box, dst_box]);
                                                }
                                                (Area::Box, Area::Box) => {
                                                    game.record_quest_log_event(24, &[s0, s1, dst_box, 0]);
                                                }
                                                (Area::Box, Area::Party) => {
                                                    game.record_quest_log_event(25, &[s0, s1, src_box, 0]);
                                                }
                                                (Area::Party, Area::Box) => {
                                                    game.record_quest_log_event(26, &[s0, s1, dst_box, 0]);
                                                }
                                                _ => {}
                                            }
                                        }
                                    }
                                    self.held = displaced;
                                }
                                Err(mon) => self.held = Some(mon),
                            }
                            self.cursor.set_animation(2);
                        }
                        self.cursor.set_held(self.held.is_some());
                    }
                    if n >= end {
                        self.hand_y2 = 0;
                        if a == Action::Place {
                            self.cursor.set_animation(0);
                        }
                        self.task = if self.cursor.area() == Area::Party {
                            Task::Compact(0)
                        } else {
                            Task::Main
                        };
                    } else {
                        self.task = Task::Carry(a, n + 1);
                    }
                }
            }
            Task::Compact(n) => {
                if n == 0 {
                    self.compact(&game.party);
                    self.task = Task::Compact(1);
                } else if self.party_compaction.is_none() {
                    self.update_party_colors();
                    self.task = Task::Main;
                }
            }
            Task::ShowParty(n) => {
                if n == 0 {
                    self.party_steps = 0;
                    self.update_party_colors();
                    self.task = Task::ShowParty(1);
                } else if n <= 20 {
                    self.party_steps = n;
                    if n == 20 {
                        self.cursor
                            .start_party(self.held.is_some(), game.party.len());
                        self.move_item_cursor(game);
                    }
                    self.task = Task::ShowParty(n + 1);
                } else if n == 21 {
                    let was = self.cursor.steps();
                    if !self.cursor.tick_movement() {
                        self.task = Task::ShowParty(22);
                    }
                    if self.held.is_some() && was == 1 {
                        self.held_priority = 1;
                    }
                    if self.option == 3 && was == 1 { self.refresh_item_display(game); }
                } else {
                    self.task = Task::Main;
                }
            }
            Task::HideParty(n) => {
                if n == 0 {
                    Self::sound(game, 1);
                    if let Some(items) = &mut self.items { items.move_with_party_menu(); }
                    self.task = Task::HideParty(1);
                } else if n <= 20 {
                    self.party_steps = 20 - n;
                    if n == 20 {
                        self.compact(&game.party);
                        self.cursor.set_held(self.held.is_some());
                        self.cursor.start_box(self.saved_box_slot);
                        self.move_item_cursor(game);
                    }
                    self.task = Task::HideParty(n + 1);
                } else {
                    let was = self.cursor.steps();
                    if !self.cursor.tick_movement() {
                        self.task = Task::Main;
                    }
                    if self.held.is_some() && was == 1 {
                        self.held_priority = 2;
                    }
                    if self.option == 3 && was == 1 { self.refresh_item_display(game); }
                }
            }
            Task::Withdraw(phase, n) => match phase {
                0 => {
                    if game.party.len() >= 6 {
                        self.message = "Your party's full!".into();
                        self.task = Task::Error(6);
                    } else {
                        self.saved_box_slot = self.cursor.slot();
                        self.task = Task::Withdraw(1, 0);
                    }
                }
                1 => {
                    if n == 0 && self.held.is_some() {
                        self.task = Task::Withdraw(2, 0);
                    } else if n == 9 {
                        self.held = self.remove_selected(game);
                        if self.held.is_some() {
                            self.grab_source = Some((Area::Box, game.pc_box_cursor as u8));
                        }
                        if let Some(m) = &mut self.held {
                            Self::box_to_mon(m);
                        }
                        self.cursor.set_held(true);
                        self.cursor.set_animation(3);
                        self.hand_y2 = 8;
                        self.task = Task::Withdraw(1, n + 1);
                    } else if n >= 19 {
                        self.task = Task::Withdraw(2, 0);
                    } else {
                        if n == 0 {
                            self.cursor.set_animation(2);
                        }
                        self.hand_y2 = if n < 9 {
                            n.min(8) as i16
                        } else {
                            17u8.saturating_sub(n).min(8) as i16
                        };
                        self.task = Task::Withdraw(1, n + 1);
                    }
                }
                2 => {
                    self.hand_y2 = 0;
                    self.held_priority = 1;
                    self.update_party_colors();
                    self.party_steps = n + 1;
                    if n == 19 {
                        self.cursor.start_party(true, game.party.len());
                        self.task = Task::Withdraw(3, 0);
                    } else {
                        self.task = Task::Withdraw(2, n + 1);
                    }
                }
                3 => {
                    if n == 0 {
                        if !self.cursor.tick_movement() {
                            self.task = Task::Withdraw(3, 1);
                        }
                    } else {
                        self.task = Task::Withdraw(4, 0);
                    }
                }
                4 => {
                    if n == 8 {
                        if let Some(mon) = self.held.take() {
                            let sp = game.native_species_id(mon.species_or_egg());
                            match self.put_selected(game, mon) {
                                Ok(old) => {
                                    let src_box = self.grab_source.take().map_or(game.pc_box_cursor as u8, |(_, b)| b);
                                    let [s0, s1] = sp.to_le_bytes();
                                    game.record_quest_log_event(25, &[s0, s1, src_box, 0]);
                                    self.held = old;
                                }
                                Err(mon) => self.held = Some(mon),
                            }
                        }
                        self.cursor.set_held(self.held.is_some());
                        self.cursor.set_animation(2);
                    }
                    self.hand_y2 = if n < 8 {
                        (n + 1) as i16
                    } else {
                        16u8.saturating_sub(n).min(8) as i16
                    };
                    if n == 17 {
                        self.cursor.set_animation(0);
                    }
                    if n >= 18 {
                        self.hand_y2 = 0;
                        self.update_party_colors();
                        self.task = Task::Withdraw(5, 0);
                    } else {
                        self.task = Task::Withdraw(4, n + 1);
                    }
                }
                5 => self.task = Task::HideParty(0),
                _ => {}
            },
            Task::Deposit(phase) => match phase {
                0 => {
                    self.popup = None;
                    self.deposit_display = self
                        .display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
                        .cloned()
                        .map(Box::new);
                    self.message = "Deposit in which BOX?".into();
                    self.deposit_box = usize::from(game.pc_deposit_box);
                    self.chooser = Some(BoxChooser::new(game.pc_deposit_box));
                    self.task = Task::Deposit(1);
                }
                1 => {
                    if let Some(chooser) = &mut self.chooser {
                        let tick = chooser.input(input);
                        self.deposit_box = usize::from(chooser.selected_box());
                        Self::sound(game, tick.select_sounds);
                        match tick.selection {
                            Selection::None => {}
                            Selection::Cancelled => {
                                self.close_chooser();
                                self.main();
                            }
                            Selection::Chosen(box_id) => {
                                if let Some(slot) = game
                                    .pc_boxes
                                    .get(usize::from(box_id))
                                    .and_then(PcBox::first_free_slot)
                                {
                                    let from_held = self.held.is_some();
                                    let mon =
                                        self.held.take().or_else(|| self.remove_selected(game));
                                    if let Some(mut mon) = mon {
                                        let sp = game.native_species_id(mon.species_or_egg());
                                        let src = if from_held {
                                            self.grab_source.take().unwrap_or((Area::Party, 0))
                                        } else {
                                            (self.cursor.area(), game.pc_box_cursor as u8)
                                        };
                                        Self::restore_pp(&mut mon);
                                        match game.pc_boxes[usize::from(box_id)].insert_slot(slot, mon) {
                                            Ok(_) => {
                                                let [s0, s1] = sp.to_le_bytes();
                                                match src {
                                                    (Area::Box, src_box) if src_box != box_id => {
                                                        game.record_quest_log_event(23, &[s0, s1, src_box, box_id]);
                                                    }
                                                    (Area::Box, _) => {
                                                        game.record_quest_log_event(24, &[s0, s1, box_id, 0]);
                                                    }
                                                    _ => {
                                                        game.record_quest_log_event(26, &[s0, s1, box_id, 0]);
                                                    }
                                                }
                                            }
                                            Err(mon) => self.held = Some(mon),
                                        }
                                    }
                                    game.pc_deposit_box = box_id;
                                    self.cursor.set_held(self.held.is_some());
                                    self.cursor.set_animation(1);
                                    self.close_chooser();
                                    self.clear();
                                    self.task = Task::Deposit(2);
                                } else {
                                    self.message = "The BOX is full.".into();
                                    self.task = Task::Deposit(4);
                                }
                            }
                        }
                    }
                }
                2 => {
                    self.compact(&game.party);
                    self.task = Task::Deposit(3);
                }
                3 => {
                    if self.party_compaction.is_none() {
                        self.update_party_colors();
                        self.cursor.set_animation(0);
                        self.display_mosaic = 10;
                        self.main();
                    }
                }
                _ => {
                    if Self::acknowledge(input) {
                        self.message = "Deposit in which BOX?".into();
                        self.task = Task::Deposit(1);
                    }
                }
            },
            Task::Exit(close, state) => match state {
                0 => {
                    if self.held.is_some() {
                        game.sfx.play(firered_data::sfx::SE_FAILURE);
                        self.message = "You're holding a POKéMON!".into();
                        self.task = Task::Exit(close, 1);
                    } else if self.items.as_ref().is_some_and(|i| i.is_active_item_moving()) {
                        self.task = Task::Item(ItemTaskKind::CloseHolding, 0);
                    } else {
                        Self::sound(game, 1);
                        self.message = if close {
                            "Exit from the BOX."
                        } else {
                            "Continue BOX operations?"
                        }
                        .into();
                        // ShowYesNoWindow creates cursor1 then applies a
                        // relative delta0: the original default is NO.
                        self.choice = 1;
                        self.task = Task::Exit(close, 2);
                    }
                }
                1 => {
                    if Self::acknowledge(input) {
                        self.main();
                    }
                }
                2 => {
                    if let Some(answer) = self.yes_no(input, game) {
                        let leave = if close {
                            answer == Some(0)
                        } else {
                            answer != Some(0)
                        };
                        self.clear();
                        if leave {
                            game.sfx.play(firered_data::sfx::SE_PC_OFF);
                            self.task = Task::Exit(close, 3);
                        } else {
                            self.task = Task::Main;
                        }
                    }
                }
                _ => {
                    exit = true;
                }
            },
            Task::Scroll(dir, n) => {
                if let Some(target) = self.scroll_callback(&game.pc_boxes) {
                    game.pc_box_cursor = usize::from(target);
                    self.box_scroll = None;
                    if self.held.is_none()
                        && !self.group_is_moving_mon()
                        && self.cursor.area() != Area::Party
                    {
                        if self.group.as_ref().is_some_and(|g| g.mode() != 0) {
                            self.refresh_group_display(game);
                        }
                        self.display_mosaic = 10;
                    }
                    if self.option == 3 {
                        self.refresh_item_display(game);
                        if self.cursor.area() == Area::Box {
                            self.load_item_at(self.cursor.area(), self.cursor.slot(), game);
                        }
                        self.task = Task::ItemScrollShown;
                    } else { self.task = Task::Main; }
                } else {
                    self.task = Task::Scroll(dir, n + 1);
                }
            }
            Task::BoxMenu(state) => {
                if state == 0 {
                    self.message = "What do you want to do?".into();
                    self.task = Task::BoxMenu(1);
                } else {
                    // IsMenuLoading is an original FALSE stub. State1 falls
                    // through to HandleMenuInput in this same task callback.
                    self.task = Task::BoxMenu(2);
                    if input.is_just_pressed(GbButton::A) {
                        match self.choice {
                            0 => {
                                Self::sound(game, 1);
                                self.clear();
                                self.task = Task::Jump(0);
                            }
                            2 => {
                                Self::sound(game, 1);
                                self.task = if self.option == 3 { Task::ItemNameFade(0) } else { Task::Name(0) };
                            }
                            1 => {
                                Self::sound(game, 1);
                                self.clear();
                                self.task = Task::Wallpaper;
                            }
                            _ => {
                                self.animate_box_arrows(true);
                                self.main();
                            }
                        }
                    } else {
                        let cancelled = input.is_just_pressed(GbButton::B);
                        if cancelled {
                            Self::sound(game, 1);
                        }
                        if input.is_just_pressed(GbButton::Up) {
                            Self::sound(game, 1);
                            self.choice = (self.choice + 3) % 4;
                        } else if input.is_just_pressed(GbButton::Down) {
                            Self::sound(game, 1);
                            self.choice = (self.choice + 1) % 4;
                        }
                        if cancelled {
                            self.animate_box_arrows(true);
                            self.main();
                        }
                    }
                }
            }
            Task::Wallpaper => {
                if self.wallpaper.is_none() {
                    let mask = self.graphics.as_ref().unwrap().wallpaper_pal_bits();
                    self.wallpaper = Some(WallpaperMenu::new(mask, self.palette_obj_first));
                }
                let menu = self.wallpaper.as_mut().unwrap();
                let tick = menu.tick(input, false);
                Self::sound(game, tick.select_sounds);
                self.message = menu.message().into();
                if let Some(wallpaper) = tick.commit {
                    game.pc_boxes[game.pc_box_cursor].wallpaper = wallpaper;
                }
                let graphics = self.graphics.as_mut().unwrap();
                if tick.load_gfx {
                    graphics.load_wallpaper(game.pc_box_cursor as u8, 0, &game.pc_boxes);
                }
                if tick.cycle_title_color {
                    graphics.cycle_title_color(game.pc_box_cursor as u8, &game.pc_boxes);
                }
                if let Some(palette) = menu.palette_view() {
                    graphics.set_palette_view(StoragePaletteView {
                        mask: palette.mask,
                        target_rgb555: palette.target_rgb555,
                        bg_coeff: palette.bg_coeff,
                        obj_coeff: palette.obj_coeff,
                    });
                }
                if tick.resume_arrows {
                    graphics.animate_arrows(true);
                }
                if tick.done {
                    self.palette_obj_first = !menu.next_is_bg();
                    self.wallpaper = None;
                    self.main();
                }
            }
            Task::Jump(state) => match state {
                0 => {
                    self.deposit_box = game.pc_box_cursor;
                    self.message = "Jump to which BOX?".into();
                    self.chooser = Some(BoxChooser::new(game.pc_box_cursor as u8));
                    self.task = Task::Jump(1);
                }
                1 => {
                    if let Some(chooser) = &mut self.chooser {
                        let tick = chooser.input(input);
                        self.deposit_box = usize::from(chooser.selected_box());
                        Self::sound(game, tick.select_sounds);
                        match tick.selection {
                            Selection::None => {}
                            Selection::Cancelled => {
                                self.close_chooser();
                                self.animate_box_arrows(true);
                                self.main();
                            }
                            Selection::Chosen(box_id) => {
                                self.close_chooser();
                                self.clear();
                                if usize::from(box_id) == game.pc_box_cursor {
                                    self.animate_box_arrows(true);
                                    self.task = Task::Main;
                                } else {
                                    self.task = Task::Jump(2);
                                }
                            }
                        }
                    }
                }
                2 => {
                    self.begin_box_scroll(game.pc_box_cursor as u8, self.deposit_box as u8);
                    self.task = Task::Jump(3);
                }
                _ => {
                    if let Some(target) = self.scroll_callback(&game.pc_boxes) {
                        game.pc_box_cursor = usize::from(target);
                        self.box_scroll = None;
                        self.main();
                    }
                }
            },
            Task::Release(state) => self.release_tick(state, input, game),
            Task::Item(kind, state) => self.item_tick(kind, state, input, game),
            Task::ItemScroll(dir, target, state) => {
                if !self.items.as_ref().unwrap().animation_active() {
                    self.begin_box_scroll(game.pc_box_cursor as u8, target);
                    self.task = Task::Scroll(dir, state);
                }
            }
            Task::ItemScrollShown => {
                if !self.items.as_ref().unwrap().animation_active() { self.task = Task::Main; }
            }
            Task::ItemBagChange => self.item_bag_change(game),
            Task::ItemReopen(..) | Task::ItemReshow(..) => unreachable!(),
            Task::ItemNameFade(state) => self.roundtrip_fade(roundtrip::Screen::Naming, state, game),
            Task::ItemNameChange => self.change_pc_screen(roundtrip::Screen::Naming, game),
            Task::Summary(state) => self.roundtrip_fade(roundtrip::Screen::Summary, state, game),
            Task::Name(state) => self.roundtrip_fade(roundtrip::Screen::Naming, state, game),
            Task::ScreenChange(screen) => self.change_pc_screen(screen, game),
            Task::ScreenReturn | Task::Reopen(..) | Task::Reshow(..) => unreachable!(),
        }
        if self.cursor.animation() != self.previous_animation {
            self.previous_animation = self.cursor.animation();
            self.hand_age = 0;
        }
        self.display_mosaic = self.display_mosaic.saturating_sub(1);
        if let Some(chooser) = &mut self.chooser {
            chooser.animate();
        }
        if self.summary.is_none() && self.naming.is_none() {
            if let Some(graphics) = &mut self.graphics {
                graphics.animate();
            }
        }
        if let Some(wallpaper) = &mut self.wallpaper {
            wallpaper.end_callback();
        }
        if let Some(group) = &mut self.group {
            // The predecoded framebuffer backend completes requested copies
            // before this callback is displayed, independently of task waits.
            group.end_callback(true);
        }
        if let Some((_, age)) = &mut self.party_compaction {
            if *age >= 8 {
                self.party_compaction = None;
            } else {
                *age += 1;
            }
        }
        // AnimateSprites follows RunTasks. The task always observes the
        // preceding sprite pass, including the hide/end busy boundary.
        if let Some(release) = &mut self.release {
            release.affine.animate();
        }
        if self.item_bag.is_none() && self.naming.is_none() && self.summary.is_none() {
            self.animate_items();
        }
        exit
    }
    fn yes_no(&mut self, input: &InputState, game: &mut FireRedGame) -> Option<Option<usize>> {
        if input.is_just_pressed(GbButton::A) {
            Self::sound(game, 1);
            return Some(Some(self.choice));
        }
        if input.is_just_pressed(GbButton::B) {
            return Some(None);
        }
        if input.is_just_pressed(GbButton::Up) {
            if self.choice > 0 {
                self.choice = 0;
                Self::sound(game, 1);
            }
        } else if input.is_just_pressed(GbButton::Down) {
            if self.choice == 0 {
                self.choice = 1;
                Self::sound(game, 1);
            }
        }
        None
    }
    fn release_tick(&mut self, state: u8, input: &InputState, game: &mut FireRedGame) {
        if state == 0 {
            self.popup = None;
            self.message = "Release this POKéMON?".into();
            self.choice = 1;
            self.task = Task::Release(1);
        }
        if state <= 1 {
            if let Some(answer) = self.yes_no(input, game) {
                if answer != Some(0) {
                    self.main();
                } else {
                    self.initialize_release(game);
                    self.message.clear();
                    self.task = Task::Release(2);
                }
            }
            return;
        }
        match state {
            2 => {
                self.run_release_check(game);
                let busy = self.release.as_mut().is_some_and(|r| r.affine.try_hide());
                if !busy {
                    self.cursor.set_animation(0);
                    // The original finishes the scanner in this callback,
                    // after hiding; it does not add more task frames.
                    loop {
                        match self.run_release_check(game) {
                            crate::storage_release::ALLOWED => {
                                self.task = Task::Release(3);
                                break;
                            }
                            crate::storage_release::NOT_ALLOWED => {
                                self.task = Task::Release(8);
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }
            3 => {
                self.purge_release_owner(game);
                // RefreshDisplayMonData observes the post-purge selection,
                // before any party compaction starts.
                self.release_display = Some(
                    self.held
                        .as_ref()
                        .or_else(|| self.selected(&game.party, &game.pc_boxes, game.pc_box_cursor))
                        .cloned()
                        .map(Box::new),
                );
                self.message = format!("{} was released.", self.release_name);
                self.task = Task::Release(4);
            }
            4 => {
                if Self::acknowledge(input) {
                    self.message = format!("Bye-bye, {}!", self.release_name);
                    self.task = Task::Release(5);
                }
            }
            5 => {
                if Self::acknowledge(input) {
                    self.message.clear();
                    if self.party_steps != 0 {
                        self.compact(&game.party);
                        self.task = Task::Release(6);
                    } else {
                        self.task = Task::Release(7);
                    }
                }
            }
            6 => {
                if self.party_compaction.is_none() {
                    self.release_display = None;
                    if self
                        .display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
                        .is_some()
                    {
                        self.display_mosaic = 10;
                    }
                    self.update_party_colors();
                    self.task = Task::Release(7);
                }
            }
            7 => self.main(),
            8 => {
                self.message = format!("{} was released.", self.release_name);
                self.task = Task::Release(9);
            }
            9 => {
                if Self::acknowledge(input) {
                    self.message = "‥ ‥ ‥ ‥ ‥!".into();
                    self.task = Task::Release(10);
                }
            }
            10 => {
                if Self::acknowledge(input) {
                    self.message.clear();
                    if let Some(release) = &mut self.release {
                        release.affine.come_back();
                    }
                    self.task = Task::Release(11);
                }
            }
            11 => {
                let busy = self
                    .release
                    .as_mut()
                    .is_some_and(|r| r.affine.reset_pointer());
                if !busy {
                    if self.held.is_some() {
                        self.cursor.set_animation(3);
                    }
                    // MSG_CAME_BACK uses current display nickname, while the
                    // released/bye messages use the frozen release name.
                    self.message = format!(
                        "{} came back!",
                        self.display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
                            .map_or("", Mon::display_name)
                    );
                    self.task = Task::Release(12);
                }
            }
            12 => {
                if Self::acknowledge(input) {
                    self.message = "Was it worried about you?".into();
                    self.task = Task::Release(13);
                }
            }
            13 => {
                if Self::acknowledge(input) {
                    self.main();
                }
            }
            _ => {}
        }
    }

    fn initialize_release(&mut self, game: &FireRedGame) {
        let origin = if self.held.is_some() {
            ReleaseOrigin::Held
        } else if self.cursor.area() == Area::Party {
            ReleaseOrigin::Party(self.cursor.slot())
        } else {
            ReleaseOrigin::Box(game.pc_box_cursor as u8, self.cursor.slot())
        };
        let target = self
            .held
            .as_ref()
            .or_else(|| self.selected(&game.party, &game.pc_boxes, game.pc_box_cursor));
        self.release_name = self
            .display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
            .map_or("", Mon::display_name)
            .to_owned();
        self.release_snapshot = target.map(|mon| {
            Box::new(match origin {
                ReleaseOrigin::Box(_, _) => crate::storage_summary::boxed_to_mon(mon),
                _ => mon.clone(),
            })
        });
        let required = self.release_snapshot.as_deref().map_or(0, known_move_flags);
        self.release_check.initialize(required, origin);
        self.release = Some(Box::new(ReleaseSession {
            origin,
            affine: ReleaseAffine::new(target.is_some()),
        }));
    }

    fn run_release_check(&mut self, game: &FireRedGame) -> i8 {
        let mut party_flags = [0; 6];
        for (&slot, mon) in self.party_positions.iter().zip(&game.party) {
            if let Some(flags) = party_flags.get_mut(usize::from(slot)) {
                *flags = known_move_flags(mon);
            }
        }
        self.release_check.run(party_flags, |box_id, slot| {
            game.pc_boxes
                .get(usize::from(box_id))
                .and_then(|b| b.get_slot(usize::from(slot)))
                .map_or(0, known_move_flags)
        })
    }

    fn purge_release_owner(&mut self, game: &mut FireRedGame) {
        let Some(release) = &mut self.release else {
            return;
        };
        release.affine.destroy();
        match release.origin {
            ReleaseOrigin::Held => {
                self.held = None;
                self.cursor.set_held(false);
            }
            ReleaseOrigin::Party(slot) => {
                if let Some(index) = self.party_positions.iter().position(|&s| s == slot) {
                    self.party_positions.remove(index);
                    game.party.remove(index);
                }
            }
            ReleaseOrigin::Box(box_id, slot) => {
                if let Some(b) = game.pc_boxes.get_mut(usize::from(box_id)) {
                    b.remove_slot(usize::from(slot));
                }
            }
        }
    }

    /// Only the frozen live icon gets the release matrix. Destroy retains
    /// the outer source pointer but no longer affects a replacement icon.
    pub(crate) fn release_affine(&self, origin: ReleaseOrigin) -> Option<(i16, i16, bool)> {
        let release = self.release.as_ref()?;
        let (pa, pd, invisible, pointer_set) = release.affine.view();
        (release.origin == origin && release.affine.sprite_present() && pointer_set)
            .then_some((pa, pd, invisible))
    }
    pub fn draw_overlays(
        &self,
        fb: &mut FrameBuffer,
        frame_type: u8,
        boxes: &[PcBox],
        _boxidx: usize,
    ) {
        if !self.message.is_empty() {
            crate::storage_action_menu::draw_storage_message(fb, &self.message);
        }
        if let Some(popup) = &self.popup {
            popup.draw(fb, frame_type);
        }
        if let Some(marks) = &self.marks {
            marks.draw(fb, frame_type);
        }
        if let Some(chooser) = &self.chooser {
            chooser.draw(fb, boxes);
        }
        if let Some(wallpaper) = &self.wallpaper {
            wallpaper.draw(fb, frame_type);
        }
        if let Some(info) = &self.item_info { info.draw(fb, self.item_info_id); }
        if matches!(self.task, Task::Exit(_, 2) | Task::Release(1) | Task::Item(ItemTaskKind::CloseHolding, 1)) {
            crate::storage_action_menu::draw_storage_yes_no(fb, self.choice as u8, frame_type);
        }
        if matches!(self.task, Task::BoxMenu(1 | 2)) {
            crate::storage_wallpaper_menu::draw_menu(
                fb,
                frame_type,
                &["JUMP", "WALLPAPER", "NAME", "CANCEL"],
                self.choice,
            );
        }
    }
    pub fn draw_summary(&self, fb: &mut FrameBuffer) -> bool {
        if let Some(entry) = &self.naming {
            entry.draw(fb);
            return true;
        }
        if let Some(summary) = &self.summary {
            summary.draw(fb, &self.owner_name, self.owner_id);
            return true;
        }
        false
    }
    pub fn draw_transition(&self, _fb: &mut FrameBuffer) {}
    pub fn debug(&self) -> serde_json::Value {
        let mut result = serde_json::json!({"task":format!("{:?}",self.task),"area":self.cursor.area() as u8,"slot":self.cursor.slot(),
            "steps":self.cursor.steps(),"coords":self.cursor.coords(),"yflip":self.cursor.yflip(),"pose":self.cursor.animation(),
            "party_steps":self.party_steps,"party_positions":self.party_positions,"held":self.held,"hand_y2":self.hand_y2,
            "message":self.message,"choice":self.choice,"deposit_box":self.deposit_box,"quick":self.quick,
            "popup":self.popup.as_ref().map(ActionPopup::debug),"mark":self.marks.as_ref().map(MarkMenu::debug),
            "summary":self.summary.as_ref().map(|s|s.debug())});
        result["release_check"] = self.release_check.debug();
        result["release_name"] = serde_json::json!(self.release_name);
        result["release_snapshot"] = serde_json::json!(self.release_snapshot);
        result["release_display"] = serde_json::json!(self.release_display);
        result["release_last_affine"] = serde_json::json!(self.release_last_affine);
        if let Some(release) = &self.release {
            result["release"] = serde_json::json!({
                "origin": release.origin.debug(), "affine": release.affine.debug(),
            });
        }
        if let Some(chooser) = &self.chooser {
            result["chooser"] = chooser.debug();
        }
        if let Some(naming) = &self.naming { result["naming"] = naming.debug(); }
        if let Some(scroll) = &self.box_scroll {
            result["box_scroll"] = scroll.debug();
        }
        if let Some(wallpaper) = &self.wallpaper {
            result["wallpaper_menu"] = wallpaper.debug();
        }
        if let Some(group) = &self.group {
            result["group_move"] = group.debug();
            result["group_move"]["payload"] = serde_json::json!(group.payload());
            result["group_display"] = serde_json::json!(self.group_display);
        }
        if let Some(graphics) = &self.graphics {
            if graphics.bg2_x() != 0 || self.box_scroll.is_some() || self.wallpaper.is_some() {
                result["scroll_graphics"] = graphics.debug();
            }
        }
        if let Some(motion) = self.shift_motion {
            result["shift_motion"] = serde_json::json!({"area":motion.area as u8,"slot":motion.slot,"timer":motion.timer,
                "original_held_center":motion.original_held_center,"original_target_center":motion.original_target_center,
                "original_held_priority":motion.original_held_priority,"target_priority":motion.target_priority,"target_subpriority":motion.target_subpriority});
        }
        if let Some(items) = &self.items {
            let views = items.icons().iter().map(|i| serde_json::json!({
                "active":i.active,"invisible":i.invisible,"area":i.area,"slot":i.slot,"item":i.item_id,
                "coords":[i.x,i.y,i.x2,i.y2],"priority":i.priority,"subpriority":i.subpriority,
                "callback":format!("{:?}",i.callback),"affine":format!("{:?}",i.affine),
            })).collect::<Vec<_>>();
            result["move_items"] = serde_json::json!({"icons":views,"display":self.item_display,
                "active_moving":items.is_active_item_moving(),"moving_id":items.moving_item(),
                "info_id":self.item_info_id,"info_offset":self.item_info.as_ref().map(ItemInfoSlide::offset),
                "fade":self.item_fade.as_ref().map(|f| serde_json::json!({"bg":f.bg_coeff(),"obj":f.obj_coeff(),"active":f.active()}))});
        }
        result["item_bag"] = self.item_bag.as_ref().map(|bag| bag.debug()).unwrap_or(serde_json::Value::Null);
        result["item_saved_hand"] = serde_json::json!(self.item_saved_hand);
        result["item_chosen_bag"] = serde_json::json!(self.item_chosen_bag);
        result
    }
}
