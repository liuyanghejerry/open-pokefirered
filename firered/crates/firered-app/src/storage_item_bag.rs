//! PCBOX's own three-pocket Bag, TMCASE_GIVE_PC and
//! BERRYPOUCH_FROMPOKEMONSTORAGEPC callers. Payload is handed back only after
//! the original exit fade; the storage owner performs GiveChosenBagItem.
use crate::fade::{FadeColor, PaletteFade};
use crate::sfx::{SfxBus, SfxRequest};
use crate::storage_item_bag_render::{self, BagSprites};
use dotzuki_engine::render::FrameBuffer;
use firered_data::{Bag, ItemDb};

#[path = "teachy_bag.rs"]
pub(crate) mod teachy;

const A: u16 = 1;
const B: u16 = 2;
const RIGHT: u16 = 16;
const LEFT: u16 = 32;
const UP: u16 = 64;
const DOWN: u16 = 128;
const R: u16 = 256;
const L: u16 = 512;
const POCKETS: [&str; 3] = ["ITEMS", "KEY_ITEMS", "POKE_BALLS"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BagScreen {
    Main,
    TmCase,
    BerryPouch,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BagRow {
    pub item_id: u16,
    pub quantity: u16,
}

/// Decoded quantity pairs for the source's fixed physical pockets. The Rust
/// save format omits trailing NONE slots; the caller pads them before these
/// services, and retains the source's order in its persistent Bag.
pub(crate) fn sort_physical(slots: &mut [BagRow], operation: u8) -> bool {
    for i in 0..slots.len() {
        for j in i + 1..slots.len() {
            if slots[i].quantity == 0
                || (operation != 0 && slots[j].quantity != 0 && slots[i].item_id > slots[j].item_id)
            {
                slots.swap(i, j);
            }
        }
    }
    if operation != 2 {
        return true;
    }
    for i in 0..slots.len() {
        if slots[i].item_id == 0 && slots[i].quantity == 0 {
            return true;
        }
        // Source intentionally tests >=HM01, rather than the IS_HM upper
        // bound used by the selection rejection callback.
        if slots[i].item_id >= 339 && slots[i].quantity != 0 {
            let j = (i + 1..slots.len())
                .find(|&j| slots[j].item_id == 0 && slots[j].quantity == 0)
                .unwrap_or(slots.len());
            let mut ordered = vec![
                BagRow {
                    item_id: 0,
                    quantity: 0
                };
                slots.len()
            ];
            ordered[..j - i].copy_from_slice(&slots[i..j]);
            ordered[j - i..j].copy_from_slice(&slots[..i]);
            slots.copy_from_slice(&ordered);
            return true;
        }
    }
    // Full TM pockets with no HM and no empty slot make original C compute
    // a negative copy length. No source-parity claim applies to that undefined
    // seed; valid unique58-item TM pockets necessarily include HMs.
    false
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BagMessage {
    MailCantWrite,
    ItemCantBeHeld { item_id: u16 },
}

/// `cursor` is ListMenu.itemsAbove (visible row); `items_above` is
/// ListMenu.cursorPos (scroll offset). These names follow the view contract.
pub struct BagView<'a> {
    pub screen: BagScreen,
    pub rows: &'a [BagRow],
    pub cursor: u16,
    pub items_above: u16,
    pub max_showed: u16,
    pub selected_item: u16,
    pub female: bool,
    pub frame: u32,
    pub pocket: u8,
    pub visual_pocket: u8,
    pub pocket_switch_revealed_rows: Option<u8>,
    pub selected_cursor: bool,
    pub message: Option<BagMessage>,
    pub message_chars: Option<usize>,
    pub win0_v: u16,
    pub fade_bg: u8,
    pub fade_obj: u8,
    pub wobble_remaining: u32,
    pub scroll_arrows: bool,
    pub switch_arrows: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BagPosition {
    pub scroll: u16,
    pub row: u16,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BagMemory {
    pub pocket: u8,
    pub bag_open: bool,
    pub main: [BagPosition; 3],
    pub tm: BagPosition,
    pub berry: BagPosition,
}

impl BagPosition {
    fn clamp(&mut self, total: u16, max: u16) {
        if self.scroll != 0 && self.scroll + max > total {
            self.scroll = total - max;
        }
        if self.scroll + self.row >= total {
            self.row = if total < 2 { 0 } else { total - 1 };
        }
    }
    /// Original ListMenu_ProcessInput / ListMenuChangeSelection, no headers,
    /// no scrollMultiple. Result includes Bag/Berry's positive CANCEL row;
    /// TM's CANCEL list entry is -2.
    pub(crate) fn process(&mut self, new: u16, repeated: u16, total: u16, max: u16, tm: bool) -> (i32, bool) {
        if new & A != 0 {
            let index = self.scroll + self.row;
            return (
                if tm && index == total - 1 {
                    -2
                } else {
                    i32::from(index)
                },
                false,
            );
        }
        if new & B != 0 {
            return (-2, false);
        }
        let before = *self;
        if repeated & UP != 0 {
            let edge = if max == 1 {
                0
            } else {
                max - max.div_ceil(2) - 1
            };
            if self.scroll == 0 {
                if self.row != 0 {
                    self.row -= 1;
                }
            } else if self.row > edge {
                self.row -= 1;
            } else {
                self.scroll -= 1;
                self.row = edge;
            }
        } else if repeated & DOWN != 0 {
            let edge = if max == 1 { 0 } else { max.div_ceil(2) };
            if self.scroll == total - max {
                if self.row < max - 1 {
                    self.row += 1;
                }
            } else if self.row < edge {
                self.row += 1;
            } else {
                self.scroll += 1;
                self.row = edge;
            }
        }
        (-1, *self != before)
    }
}

/// Source GetLRKeysPressed has L priority before R. A blocked LEFT also
/// suppresses RIGHT from the same physical callback.
pub(crate) fn pocket_direction(mode: u8, pocket: u8, switch_mode: u8, new: u16) -> i8 {
    if switch_mode != 0 {
        return 0;
    }
    let lr = if mode == 1 {
        if new & L != 0 {
            -1
        } else if new & R != 0 {
            1
        } else {
            0
        }
    } else {
        0
    };
    if new & LEFT != 0 || lr == -1 {
        return if pocket == 0 { 0 } else { -1 };
    }
    if new & RIGHT != 0 || lr == 1 {
        return if pocket >= 2 { 0 } else { 1 };
    }
    0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Destination {
    Storage,
    Parent,
    Tm,
    Berry,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Admissibility {
    Give,
    Mail,
    Important,
    Tm,
    Berry,
}
fn tm_can_be_held(item: u16) -> bool {
    !(339..=346).contains(&item)
}

fn admissibility(item: u16, pocket: u8) -> Admissibility {
    let id = if item >= 375 { 0 } else { item };
    if (121..=132).contains(&id) {
        Admissibility::Mail
    } else if id == 364 {
        Admissibility::Tm
    } else if id == 365 {
        Admissibility::Berry
    } else if pocket != 1 && IMPORTANCE[id as usize] == 0 {
        Admissibility::Give
    } else {
        Admissibility::Important
    }
}

// Source-bound ItemId_GetImportance data, src/data/items.json in the BPRE
// reference. Index is the original numeric item ID; out-of-range sanitizes0.
const IMPORTANCE: [u8; 375] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 2, 1, 1, 1, 1, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 2, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    Initialize,
    Main,
    Context,
    Printing,
    WaitA,
    StartFade,
    WaitFade,
    PocketSwitch,
    Done,
}

/// Only these two error strings are printed here. RenderFont repeats
/// CHAR_NEWLINE in the same call; source speed-1 and sticky NEW/HELD A/B
/// acceleration are preserved, including EOS's final delay.
#[derive(Clone, Debug)]
struct MessagePrinter {
    text: Vec<char>,
    at: usize,
    visible: usize,
    speed: u8,
    delay: u8,
    sped: bool,
    active: bool,
}
fn text_speed_setting(setting: u8) -> (u8, u8) {
    let after = if setting > 2 { 1 } else { setting };
    (after, [8, 4, 1][usize::from(after)])
}
impl MessagePrinter {
    fn new(text: String, setting: u8) -> Self {
        Self {
            text: text.chars().collect(),
            at: 0,
            visible: 0,
            speed: text_speed_setting(setting).1 - 1,
            delay: 0,
            sped: false,
            active: true,
        }
    }
    fn tick(&mut self, new: u16, held: u16) {
        if !self.active {
            return;
        }
        loop {
            if held & (A | B) != 0 && self.sped {
                self.delay = 0;
            }
            if self.delay != 0 && self.speed != 0 {
                self.delay -= 1;
                if new & (A | B) != 0 {
                    self.sped = true;
                    self.delay = 0;
                }
                return;
            }
            self.delay = self.speed;
            let Some(&ch) = self.text.get(self.at) else {
                self.at += 1; // RenderText consumes EOS before RENDER_FINISH.
                self.active = false;
                return;
            };
            self.at += 1;
            if ch == '\n' {
                continue;
            }
            self.visible += 1;
            return;
        }
    }
}

pub struct PcItemBag {
    female: bool,
    memory: BagMemory,
    screen: BagScreen,
    task: Task,
    rows: Vec<BagRow>,
    main_rows: [Vec<BagRow>; 3],
    item_names: Vec<String>,
    position: BagPosition,
    max_showed: u16,
    button_mode: u8,
    text_speed: u8,
    held_keys: u16,
    frame: u32,
    selected_item: u16,
    destination: Destination,
    selected_cursor: bool,
    message: Option<BagMessage>,
    printer: Option<MessagePrinter>,
    fade: Option<PaletteFade>,
    win0_v: u16,
    win_animation: Option<(i16, i16)>,
    switch_direction: i8,
    switch_counter: i16,
    switch_state: u8,
    visual_pocket: u8,
    scroll_arrows: bool,
    switch_arrows: bool,
    sprites: Option<Box<BagSprites>>,
    /// Non-link PC callers normally leave this false. It carries the real
    /// guard explicitly for integration and source-service conformance.
    link_busy: bool,
    help_context: u8,
}

impl PcItemBag {
    pub fn new(female: bool) -> Self {
        Self::new_with_memory(female, BagMemory::default())
    }
    pub fn new_with_memory(female: bool, mut memory: BagMemory) -> Self {
        // GoToBagMenu(... OPEN_BAG_ITEMS ...) sets the pocket to ITEMS for a
        // fresh storage caller, while keeping each pocket's global position.
        memory.pocket = 0;
        Self {
            female,
            memory,
            screen: BagScreen::Main,
            task: Task::Initialize,
            rows: Vec::new(),
            main_rows: std::array::from_fn(|_| Vec::new()),
            item_names: Vec::new(),
            position: BagPosition::default(),
            max_showed: 1,
            button_mode: 0,
            text_speed: 1,
            held_keys: 0,
            frame: 0,
            selected_item: 0,
            destination: Destination::Storage,
            selected_cursor: false,
            message: None,
            printer: None,
            fade: None,
            win0_v: 160,
            win_animation: None,
            switch_direction: 0,
            switch_counter: 0,
            switch_state: 0,
            visual_pocket: 0,
            scroll_arrows: true,
            switch_arrows: true,
            sprites: None,
            link_busy: false,
            help_context: 28,
        }
    }
    pub fn memory(&self) -> BagMemory {
        self.memory.clone()
    }
    pub fn set_button_mode(&mut self, mode: u8) {
        self.button_mode = mode;
    }
    pub fn set_text_speed(&mut self, speed: u8) {
        self.text_speed = text_speed_setting(speed).0;
    }
    pub fn set_held_keys(&mut self, held: u16) {
        self.held_keys = held;
    }
    pub fn set_link_busy(&mut self, busy: bool) {
        self.link_busy = busy;
    }
    pub fn help_context(&self) -> u8 {
        self.help_context
    }
    fn fade_busy(&self) -> bool {
        self.fade.as_ref().is_some_and(PaletteFade::active)
    }
    fn selected(&self) -> u16 {
        self.rows
            .get(usize::from(self.position.scroll + self.position.row))
            .map_or(375, |r| r.item_id)
    }
    fn store_position(&mut self) {
        match self.screen {
            BagScreen::Main => self.memory.main[self.memory.pocket as usize] = self.position,
            BagScreen::TmCase => self.memory.tm = self.position,
            BagScreen::BerryPouch => self.memory.berry = self.position,
        }
    }
    fn rebuild(&mut self, bag: &mut Bag, items: &ItemDb) {
        let pocket = match self.screen {
            BagScreen::Main => POCKETS[self.memory.pocket as usize],
            BagScreen::TmCase => "TM_CASE",
            BagScreen::BerryPouch => "BERRY_POUCH",
        };
        let positions: Vec<usize> = bag
            .slots
            .iter()
            .enumerate()
            .filter(|(_, (n, _))| items.get(n).and_then(|d| d.pocket.as_deref()) == Some(pocket))
            .map(|(i, _)| i)
            .collect();
        let capacity = match self.screen {
            BagScreen::Main => [42, 30, 13][self.memory.pocket as usize],
            BagScreen::TmCase => 58,
            BagScreen::BerryPouch => 43,
        };
        let mut pool: Vec<(BagRow, (String, u16))> = positions
            .iter()
            .map(|&i| {
                let pair = bag.slots[i].clone();
                (
                    BagRow {
                        item_id: items.index_of(&pair.0).unwrap_or(0) as u16,
                        quantity: pair.1,
                    },
                    pair,
                )
            })
            .collect();
        let mut physical: Vec<BagRow> = pool.iter().map(|(r, _)| *r).collect();
        physical.resize(
            capacity.max(physical.len()),
            BagRow {
                item_id: 0,
                quantity: 0,
            },
        );
        sort_physical(
            &mut physical,
            match self.screen {
                BagScreen::Main => 0,
                BagScreen::TmCase => 2,
                BagScreen::BerryPouch => 1,
            },
        );
        // Counting checks ITEM_NONE; compaction checks decoded quantity0.
        // Keeping both distinctions matters for controlled zero-quantity seeds.
        self.rows = physical
            .iter()
            .copied()
            .take_while(|r| r.item_id != 0)
            .collect();
        let reordered: Vec<(String, u16)> = physical
            .iter()
            .filter(|r| r.item_id != 0)
            .filter_map(|r| {
                let index = pool.iter().position(|(original, _)| original == r)?;
                Some(pool.remove(index).1)
            })
            .collect();
        for (i, value) in positions.iter().copied().zip(reordered.iter().cloned()) {
            bag.slots[i] = value;
        }
        // HM-first's source scratch-copy clears any unreferenced tail slots.
        // Other pockets and their relative payload stay in place.
        for &i in positions.iter().skip(reordered.len()).rev() {
            bag.slots.remove(i);
        }
        bag.clear_pocket_holes(pocket);
        if self.screen == BagScreen::Main {
            self.main_rows[self.memory.pocket as usize] = self.rows.clone();
        }
        self.item_names = items.iter().map(|i| i.display.clone()).collect();
        self.max_showed = (self.rows.len() as u16 + 1).min(match self.screen {
            BagScreen::Main => 6,
            BagScreen::TmCase => 5,
            BagScreen::BerryPouch => 7,
        });
        self.position = match self.screen {
            BagScreen::Main => self.memory.main[self.memory.pocket as usize],
            BagScreen::TmCase => self.memory.tm,
            BagScreen::BerryPouch => self.memory.berry,
        };
        let total = self.rows.len() as u16 + 1;
        self.position.clamp(total, self.max_showed);
        let threshold = match self.screen {
            BagScreen::Main => 3,
            BagScreen::TmCase => 3,
            BagScreen::BerryPouch => 4,
        };
        if self.position.row > threshold {
            let mut i = 0;
            while i <= self.position.row - threshold
                && self.position.scroll + self.max_showed != total
            {
                self.position.row -= 1;
                self.position.scroll += 1;
                i += 1;
            }
        }
        self.store_position();
    }
    pub fn view(&self) -> BagView<'_> {
        BagView {
            screen: self.screen,
            rows: &self.rows,
            cursor: self.position.row,
            items_above: self.position.scroll,
            max_showed: self.max_showed,
            selected_item: self.selected(),
            female: self.female,
            frame: self.frame,
            pocket: self.memory.pocket,
            visual_pocket: self.visual_pocket,
            pocket_switch_revealed_rows: (self.task == Task::PocketSwitch)
                .then_some(self.switch_counter.min(12) as u8),
            selected_cursor: self.selected_cursor,
            message: self.message,
            message_chars: self.printer.as_ref().map(|p| p.visible),
            win0_v: self.win0_v,
            fade_bg: self.fade.as_ref().map_or(0, PaletteFade::bg_coeff),
            fade_obj: self.fade.as_ref().map_or(0, PaletteFade::obj_coeff),
            wobble_remaining: 0,
            scroll_arrows: self.scroll_arrows,
            switch_arrows: self.switch_arrows,
        }
    }
    fn load_main_pocket(&mut self) {
        self.rows = self.main_rows[self.memory.pocket as usize].clone();
        self.max_showed = (self.rows.len() as u16 + 1).min(6);
        self.position = self.memory.main[self.memory.pocket as usize];
    }
    fn initialize(&mut self, bag: &mut Bag, items: &ItemDb) {
        if self.screen == BagScreen::Main {
            // LoadBagMenuGraphics case10 runs all three original main-pocket
            // compactions, cursor clamps and visual offset updates. Cached
            // lists let SwitchPockets perform only ListMenuInit afterwards.
            let selected_pocket = self.memory.pocket;
            for pocket in 0..3 {
                self.memory.pocket = pocket;
                self.rebuild(bag, items);
            }
            self.memory.pocket = selected_pocket;
            self.load_main_pocket();
        } else {
            self.rebuild(bag, items);
        }
        self.sprites = Some(Box::new(BagSprites::new(&self.view())));
        self.scroll_arrows = true;
        self.switch_arrows = self.screen == BagScreen::Main;
        self.selected_cursor = false;
        self.message = None;
        self.printer = None;
        let delay = if self.screen == BagScreen::BerryPouch {
            -2
        } else {
            0
        };
        self.fade = Some(PaletteFade::begin(delay, 16, 0, FadeColor::Black, false));
        if self.screen == BagScreen::Main {
            // LoadBagMenuGraphics case19 changes context only after the
            // blocking loader has completed the screen services.
            self.help_context = 9;
            self.visual_pocket = self.memory.pocket;
            if self.memory.bag_open {
                self.win0_v = 0;
                self.win_animation = None;
            } else {
                self.win0_v = 160;
                self.win_animation = Some((192, -16));
                self.memory.bag_open = true;
            }
        } else {
            self.win0_v = 0;
            self.win_animation = None;
        }
        self.task = Task::Main;
    }
    fn begin_close_window(&mut self) {
        self.win_animation = Some((-16, 16));
        self.memory.bag_open = false;
    }
    fn begin_fade(&mut self) {
        self.fade = Some(PaletteFade::begin(-2, 0, 16, FadeColor::Black, false));
        self.task = Task::WaitFade;
    }
    fn print_error(&mut self, message: BagMessage) {
        let text = match message {
            BagMessage::MailCantWrite => "You can't write\nMAIL here.".into(),
            BagMessage::ItemCantBeHeld { item_id } => format!(
                "The {} can't be held.",
                self.item_names
                    .get(item_id as usize)
                    .map_or("????????", String::as_str)
            ),
        };
        self.message = Some(message);
        self.printer = Some(MessagePrinter::new(text, self.text_speed));
        self.task = Task::Printing;
    }
    fn acknowledge(&mut self, new: u16, bag: &mut Bag, items: &ItemDb, sfx: &mut SfxBus) {
        if new & A == 0 {
            return;
        }
        sfx.request(SfxRequest::se(5));
        self.message = None;
        self.printer = None;
        self.selected_cursor = false;
        if self.screen == BagScreen::Main {
            self.rebuild(bag, items);
        }
        // TM's CloseMessageAndReturnToList only recreates its existing list;
        // no sort, count, compaction or Bag-hole clearing happens on error ACK.
        self.scroll_arrows = true;
        self.switch_arrows = self.screen == BagScreen::Main;
        let selected = self.selected();
        if let Some(s) = self.sprites.as_mut() {
            s.item_initialized(selected);
            s.scroll_arrows_created();
        }
        self.task = Task::Main;
    }
    fn switch_pocket(&mut self, direction: i8) {
        self.switch_direction = direction;
        self.switch_counter = 0;
        self.switch_state = 0;
        self.visual_pocket = (self.memory.pocket as i8 + direction) as u8;
        self.scroll_arrows = false;
        self.switch_arrows = false;
        if let Some(s) = self.sprites.as_mut() {
            s.pocket_changed(self.visual_pocket);
        }
        self.task = Task::PocketSwitch;
    }
    /// Run the caller task once, then the callback's sprite and palette
    /// services once. Root freezes the whole method while HELP owns callback2.
    pub fn tick(
        &mut self,
        new: u16,
        repeated: u16,
        bag: &mut Bag,
        items: &ItemDb,
        sfx: &mut SfxBus,
    ) -> Option<u16> {
        if self.task == Task::Initialize {
            self.initialize(bag, items);
            self.frame = self.frame.wrapping_add(1);
            return None; // blocking loader does not run the newly installed callback2
        }
        let mut outcome = None;
        match self.task {
            Task::Initialize => self.initialize(bag, items),
            Task::Main => {
                if !self.fade_busy()
                    && !self.link_busy
                    && (self.screen != BagScreen::Main || self.win_animation.is_none())
                {
                    let dir = if self.screen == BagScreen::Main {
                        pocket_direction(self.button_mode, self.memory.pocket, 0, new)
                    } else {
                        0
                    };
                    if dir != 0 {
                        sfx.request(SfxRequest::se(246));
                        self.switch_pocket(dir);
                    } else {
                        let (input, changed) = self.position.process(
                            new,
                            repeated,
                            self.rows.len() as u16 + 1,
                            self.max_showed,
                            self.screen == BagScreen::TmCase,
                        );
                        self.store_position();
                        if changed {
                            sfx.request(SfxRequest::se(if self.screen == BagScreen::TmCase {
                                5
                            } else {
                                245
                            }));
                            let id = self.selected();
                            if let Some(s) = self.sprites.as_mut() {
                                s.item_changed(id);
                            }
                        }
                        if input != -1 {
                            sfx.request(SfxRequest::se(5));
                            if input == -2 || input == self.rows.len() as i32 {
                                self.selected_item = 0;
                                self.destination = if self.screen == BagScreen::Main {
                                    Destination::Storage
                                } else {
                                    Destination::Parent
                                };
                                if self.screen == BagScreen::Main {
                                    self.begin_close_window();
                                    self.task = Task::StartFade;
                                } else {
                                    self.begin_fade();
                                }
                            } else {
                                self.selected_item = self.rows[input as usize].item_id;
                                self.selected_cursor = true;
                                self.scroll_arrows = false;
                                self.switch_arrows = false;
                                if let Some(s) = self.sprites.as_mut() {
                                    s.scroll_arrows_removed();
                                }
                                self.task = Task::Context;
                            }
                        }
                    }
                }
            }
            Task::Context => match self.screen {
                BagScreen::Main => match admissibility(self.selected_item, self.memory.pocket) {
                    Admissibility::Mail => self.print_error(BagMessage::MailCantWrite),
                    Admissibility::Important => self.print_error(BagMessage::ItemCantBeHeld {
                        item_id: self.selected_item,
                    }),
                    Admissibility::Tm => {
                        self.destination = Destination::Tm;
                        self.begin_fade();
                    }
                    Admissibility::Berry => {
                        self.destination = Destination::Berry;
                        self.begin_fade();
                    }
                    Admissibility::Give => {
                        self.destination = Destination::Storage;
                        self.begin_close_window();
                        self.task = Task::StartFade;
                    }
                },
                BagScreen::TmCase => {
                    if !tm_can_be_held(self.selected_item) {
                        self.print_error(BagMessage::ItemCantBeHeld {
                            item_id: self.selected_item,
                        });
                    } else {
                        self.destination = Destination::Storage;
                        self.begin_fade();
                    }
                }
                BagScreen::BerryPouch => {
                    self.destination = Destination::Storage;
                    self.task = Task::StartFade;
                }
            },
            Task::Printing => {
                if let Some(p) = self.printer.as_mut() {
                    p.tick(new, self.held_keys);
                }
                if self.printer.as_ref().is_some_and(|p| !p.active) {
                    self.task = Task::WaitA;
                    self.acknowledge(new, bag, items, sfx);
                }
            }
            Task::WaitA => self.acknowledge(new, bag, items, sfx),
            Task::StartFade => self.begin_fade(),
            Task::WaitFade => {
                if !self.fade_busy()
                    && (self.screen != BagScreen::Main || self.win_animation.is_none())
                {
                    self.store_position();
                    match self.destination {
                        Destination::Storage => {
                            outcome = Some(self.selected_item);
                            self.task = Task::Done;
                        }
                        Destination::Parent => {
                            self.screen = BagScreen::Main;
                            self.task = Task::Initialize;
                        }
                        Destination::Tm => {
                            self.screen = BagScreen::TmCase;
                            self.task = Task::Initialize;
                        }
                        Destination::Berry => {
                            self.screen = BagScreen::BerryPouch;
                            self.task = Task::Initialize;
                        }
                    }
                }
            }
            Task::PocketSwitch => {
                let target = (self.memory.pocket as i8 + self.switch_direction) as u8;
                let direction = pocket_direction(self.button_mode, target, 0, new);
                if direction != 0 {
                    sfx.request(SfxRequest::se(246));
                    self.memory.pocket = target;
                    self.switch_pocket(direction);
                } else if self.switch_state == 0 {
                    self.switch_counter += 1;
                    if self.switch_counter == 12 {
                        self.switch_counter = i16::MAX;
                        self.switch_state = 1;
                    }
                } else {
                    self.memory.pocket = target;
                    self.load_main_pocket();
                    self.scroll_arrows = true;
                    self.switch_arrows = true;
                    let id = self.selected();
                    if let Some(s) = self.sprites.as_mut() {
                        s.item_initialized(id);
                        s.scroll_arrows_created();
                    }
                    self.task = Task::Main;
                }
            }
            Task::Done => {}
        }
        self.finish_callback_services();
        outcome
    }
    // The TV tasks replace only the input task, keeping the same native
    // pocket-switch, sprite, WIN0 and palette services.
    fn finish_callback_services(&mut self) {
        if let Some((mut edge, delta)) = self.win_animation {
            edge += delta;
            self.win0_v = edge.min(160) as u16;
            self.win_animation = if (delta == 16 && edge == 160) || (delta == -16 && edge == 0) {
                None
            } else {
                Some((edge, delta))
            };
        }
        if let Some(s) = self.sprites.as_mut() {
            s.animate();
        }
        if let Some(f) = self.fade.as_mut() {
            f.tick();
        }
        self.frame = self.frame.wrapping_add(1);
    }
    pub fn draw(&self, fb: &mut FrameBuffer, _bag: &Bag, items: &ItemDb) {
        // A cross-screen callback handoff leaves the outgoing rows/sprites
        // alive until the blocking loader installs the incoming resources.
        // They cannot be interpreted as the incoming screen's item formats.
        // Keep the cleared display through that one callback boundary.
        if self.task == Task::Initialize {
            return;
        }
        if let Some(s) = self.sprites.as_ref() {
            storage_item_bag_render::draw(fb, &self.view(), s, items);
        }
    }
    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"screen":format!("{:?}",self.screen),"task":format!("{:?}",self.task),
            "help_context":self.help_context,"pocket":self.memory.pocket,"visual_pocket":self.visual_pocket,"scroll":self.position.scroll,"row":self.position.row,
            "selected_item":self.selected_item,"displayed_item":self.selected(),"selected_cursor":self.selected_cursor,
            "message":format!("{:?}",self.message),"message_chars":self.printer.as_ref().map(|p|p.visible),
            "fade_active":self.fade_busy(),"win0_v":self.win0_v,"win0_active":self.win_animation.is_some(),
            "switch_counter":self.switch_counter,"switch_state":self.switch_state,"switch_direction":self.switch_direction})
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-items/integration/bag-tests.rs"]
mod storage_items_bag_tests;
