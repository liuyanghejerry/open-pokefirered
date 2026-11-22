//! Concrete software services for the original Party/Bag/Pouch parent.
//! Loaders copy the existing native assets into owned staging/video buffers.
//! Outstanding uploads and temp decompression buffers complete at real host
//! VBlank, not an elapsed loader timer. Source control lives in party_bag_parent.
use super::{FireRedGame, GbButton, InputState, PouchMenu};
use crate::battle::{MenuAction, MenuState, PartyPick};
use crate::fade::{FadeColor, PaletteFade};
use crate::mail_message::{MailMessage, Sound};
use crate::party_bag_parent::{
    Action, BagLocation, Callback, Context, Effect, GiveOrigin, Owner, Query, Screen, Services,
    Task,
};
use crate::storage_item_bag::{
    pocket_direction, BagMessage, BagPosition, BagRow, BagScreen, BagView,
};
use crate::storage_item_bag_render::{self as render, BagNativeText, BagSprites};
use dotzuki_engine::render::{FrameBuffer, Rgba};

macro_rules! art {
    ($n:literal) => {
        include_bytes!(concat!(
            "../../../../assets/recreation-storage-items/effects/baggraphics/assets/",
            $n
        )) as &[u8]
    };
}
// Original strings.c gText_TheStrVar1CantBeHeldHere differs from Bag's
// gText_ItemCantBeHeld only by replacing the final period/EOS with newline
// here./EOS. Native charmap bytes, independently matched in the supplied ROM
// (the fixed common prefix and the existing native item-name expansion remain).
fn pouch_item_cant_be_held_text(item: u16) -> Vec<u8> {
    let mut text = render::item_cant_be_held_text(item);
    debug_assert!(text.ends_with(&[0xad, 0xff]));
    text.truncate(text.len() - 2);
    text.extend_from_slice(&[0xfe, 0xdc, 0xd9, 0xe6, 0xd9, 0xad, 0xff]);
    text
}

#[derive(Clone, Copy, Debug)]
enum Destination {
    Tiles,
    Map,
    Palette,
    Objects,
}
struct Upload {
    to: Destination,
    key: usize,
    bytes: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
struct PocketSwitch {
    direction: i8,
    counter: i16,
    state: u8,
}

/// Owned pixels' source data at the scheduled BG copy boundary. The actual
/// global DMA3 service publishes this after the scene's OAM/palette VBlank.
/// Animation clocks and palette banks are independent of this BG payload.
#[derive(Clone, PartialEq, Eq)]
struct BagProjection {
    screen: BagScreen,
    rows: Vec<BagRow>,
    row: u16,
    scroll: u16,
    max_showed: u16,
    selected: u16,
    pocket: u8,
    visual_pocket: u8,
    revealed_rows: Option<u8>,
    selected_cursor: bool,
    message: Option<BagMessage>,
    scroll_arrows: bool,
    switch_arrows: bool,
}
impl BagProjection {
    fn view(
        &self,
        female: bool,
        frame: u32,
        fade: Option<PaletteFade>,
        win0_v: u16,
    ) -> BagView<'_> {
        BagView {
            screen: self.screen,
            rows: &self.rows,
            cursor: self.row,
            items_above: self.scroll,
            max_showed: self.max_showed,
            selected_item: self.selected,
            female,
            frame,
            pocket: self.pocket,
            visual_pocket: self.visual_pocket,
            pocket_switch_revealed_rows: self.revealed_rows,
            selected_cursor: self.selected_cursor,
            message: self.message,
            message_chars: self.message.map(|_| 0),
            win0_v: if self.screen == BagScreen::Main {
                win0_v
            } else {
                0
            },
            fade_bg: fade.as_ref().map_or(0, PaletteFade::bg_coeff),
            fade_obj: fade.as_ref().map_or(0, PaletteFade::obj_coeff),
            wobble_remaining: 0,
            scroll_arrows: self.scroll_arrows,
            switch_arrows: self.switch_arrows,
        }
    }
    fn debug(&self) -> serde_json::Value {
        serde_json::json!({"pocket":self.pocket,"visual_pocket":self.visual_pocket,
            "rows":self.rows.iter().map(|r|[r.item_id,r.quantity]).collect::<Vec<_>>(),
            "message_visible":self.message.is_some(),
            "row":self.row,"scroll":self.scroll,"selected_item":self.selected,
            "revealed_rows":self.revealed_rows,"windows_visible":self.revealed_rows.is_none(),
            "selected_cursor":self.selected_cursor,"scroll_arrows":self.scroll_arrows,
            "switch_arrows":self.switch_arrows})
    }
}

pub(super) struct Resources {
    pub context: Context,
    pub bag_pocket: u8,
    pub bag_row: [u16; 3],
    pub bag_scroll: [u16; 3],
    pub previous_item: Option<String>,
    pub pending_action: Option<Action>,
    pub returned: bool,
    pub return_requested: bool,
    pub initialized: bool,
    pub std_message_visible: bool,
    pub screen: Screen,
    pub visible_fade: Option<PaletteFade>,
    pub tm_requested: Option<Callback>,
    pub tm_vblank_retained: bool,
    pub error: Option<String>,
    fade: Option<PaletteFade>,
    cpu_black: bool,
    transfer_disabled: bool,
    uploads: Vec<Upload>,
    temp_tiles: Option<Vec<u8>>,
    tiles: Vec<(usize, Vec<u8>)>,
    tilemap: Vec<(usize, Vec<u8>)>,
    palette: Vec<(usize, Vec<u8>)>,
    objects: Vec<(usize, Vec<u8>)>,
    allocations: [Vec<u8>; 7],
    windows: Vec<Vec<u8>>,
    rows: Vec<BagRow>,
    visual_pocket: u8,
    pocket_switch: Option<PocketSwitch>,
    pocket_switch_mode: u8,
    bag_cursor_selected: bool,
    queued_bag: Option<BagProjection>,
    published_bag: Option<BagProjection>,
    field_message_list: Option<BagProjection>,
    bag_queue_generation: u64,
    bag_published_generation: u64,
    sprites: Option<BagSprites>,
    queued_sprites: Option<BagSprites>,
    visible_sprites: Option<BagSprites>,
    printer: Option<MailMessage>,
    printer_advanced_in_task: bool,
    scroll_arrows: bool,
    switch_arrows: bool,
    win0_v: u16,
    visible_win0_v: u16,
    frame: u32,
    dma_completed: u64,
    vblanks: u64,
    sprite_builds: u64,
    sprite_loads: u64,
    palette_transfers: u64,
    help_screen: Screen,
    party_animation_already_advanced: bool,
}
impl Resources {
    pub(super) fn new(screen: Screen, context: Context) -> Self {
        Self {
            context,
            bag_pocket: context.bag.pocket,
            bag_row: context.bag.cursor,
            bag_scroll: context.bag.scroll,
            previous_item: None,
            pending_action: None,
            returned: false,
            return_requested: false,
            initialized: true,
            std_message_visible: true,
            screen,
            visible_fade: None,
            tm_requested: None,
            tm_vblank_retained: false,
            error: None,
            fade: None,
            cpu_black: false,
            transfer_disabled: false,
            uploads: Vec::new(),
            temp_tiles: None,
            tiles: Vec::new(),
            tilemap: Vec::new(),
            palette: Vec::new(),
            objects: Vec::new(),
            allocations: std::array::from_fn(|_| Vec::new()),
            windows: Vec::new(),
            rows: Vec::new(),
            visual_pocket: context.bag.pocket,
            pocket_switch: None,
            pocket_switch_mode: 0,
            bag_cursor_selected: context.selected_item != 0,
            queued_bag: None,
            published_bag: None,
            field_message_list: None,
            bag_queue_generation: 0,
            bag_published_generation: 0,
            sprites: None,
            queued_sprites: None,
            visible_sprites: None,
            printer: None,
            printer_advanced_in_task: false,
            scroll_arrows: true,
            switch_arrows: true,
            win0_v: 0,
            visible_win0_v: 0,
            frame: 0,
            dma_completed: 0,
            vblanks: 0,
            sprite_builds: 0,
            sprite_loads: 0,
            palette_transfers: 0,
            help_screen: screen,
            party_animation_already_advanced: false,
        }
    }
    /// The parent is attached after an already interactive legacy screen's
    /// GIVE selection. Adopt that real data without rerunning an initializer;
    /// later callback-driven Init screens still remain hidden until complete.
    pub(super) fn adopt_existing_screen(&mut self, game: &FireRedGame) {
        // The originating StartMenu callback has already animated Party.
        // The adopted callback still runs the rest of its native tail once.
        self.party_animation_already_advanced = self.screen == Screen::Party;
        if !matches!(self.screen, Screen::Bag | Screen::BerryPouch) {
            return;
        }
        let pouch = self.screen == Screen::BerryPouch;
        let pocket = if pouch {
            "BERRY_POUCH"
        } else {
            ["ITEMS", "KEY_ITEMS", "POKE_BALLS"][usize::from(self.bag_pocket.min(2))]
        };
        self.rows = game
            .bag
            .slots
            .iter()
            .filter_map(|(n, q)| {
                (*q != 0
                    && game
                        .items
                        .get(n)
                        .is_some_and(|d| d.pocket.as_deref() == Some(pocket)))
                .then(|| BagRow {
                    item_id: game.items.index_of(n).unwrap_or(0) as u16,
                    quantity: *q,
                })
            })
            .collect();
        if pouch {
            if let Some(p) = &game.pouch {
                self.context.pouch.row = p.row;
                self.context.pouch.scroll = p.scroll;
                self.frame = p.frame;
            }
        }
        self.win0_v = 0; // [top=0,end=0] masks nothing;160 would mask the whole Bag.
        let sprites = BagSprites::new(&self.view(game.player_female));
        self.visible_sprites = Some(sprites.clone());
        self.sprites = Some(sprites);
        self.published_bag = Some(self.projection());
    }
    pub(super) fn select_shop_item(&mut self, item: u16) {
        self.context.selected_item = item;
        self.bag_cursor_selected = true;
        self.scroll_arrows = false;
        self.switch_arrows = false;
        if let Some(sprites) = &mut self.sprites { sprites.scroll_arrows_removed(); }
    }
    pub(super) fn adopt_pouch_sprites(&mut self, sprites: &BagSprites) {
        debug_assert_eq!(self.screen, Screen::BerryPouch);
        self.sprites=Some(sprites.clone());
        self.visible_sprites=Some(sprites.clone());
        self.queued_sprites=None;
    }

    pub(super) fn hold_shop_selection(&mut self) {
        self.bag_cursor_selected = true;
        self.scroll_arrows = false;
        self.switch_arrows = false;
        if let Some(sprites) = &mut self.sprites { sprites.scroll_arrows_removed(); }
    }
    pub(super) fn restore_shop_navigation(&mut self) {
        self.context.selected_item = 0;
        self.bag_cursor_selected = false;
    }

    pub(super) fn fade_active(&self) -> bool {
        self.fade.as_ref().is_some_and(PaletteFade::active)
    }
    /// DisplayPartyPokemonDescriptionData blits the native no-HP template.
    /// Tutor supplies its own encoded text and task; allocation/DMA remain
    /// the same real resource service as ordinary Party box rendering.
    pub(super) fn queue_party_description_box(&mut self, slot: u8) {
        use firered_data::party_menu::SlotTilemap;
        let map=if slot==0 {SlotTilemap::MainNoHp} else {SlotTilemap::WideNoHp};
        self.queue(Destination::Map,map.tiles(),false);
    }
    pub(super) fn ready(&self, owner: &Owner) -> bool {
        self.initialized
            && self.error.is_none()
            && !self.fade_active()
            && self.uploads.is_empty()
            && self.temp_tiles.is_none()
            && self.pocket_switch.is_none()
            && self.queued_bag.is_none()
            && (!matches!(self.screen, Screen::Bag | Screen::BerryPouch)
                || self.published_bag.is_some())
            && owner.win0.is_none()
            && matches!(
                owner.callback,
                Callback::RunParty | Callback::RunBag | Callback::RunPouch
            )
            && matches!(
                owner.task,
                Task::BagInput | Task::PouchInput | Task::ChooseMon | Task::SelectionInput
            )
    }
    fn fault(&mut self, message: impl Into<String>) {
        if self.error.is_none() {
            self.error = Some(message.into());
        }
    }
    fn zeroed(size: usize) -> Option<Vec<u8>> {
        let mut b = Vec::new();
        b.try_reserve_exact(size).ok()?;
        b.resize(size, 0);
        Some(b)
    }
    fn allocate(&mut self, which: usize, size: usize) -> i32 {
        match Self::zeroed(size) {
            Some(b) => {
                self.allocations[which] = b;
                1
            }
            None => 0,
        }
    }
    fn queue(&mut self, to: Destination, source: &[u8], temporary: bool) {
        let Some(mut bytes) = Self::zeroed(source.len()) else {
            self.fault("native screen asset staging allocation failed");
            return;
        };
        bytes.copy_from_slice(source);
        if temporary {
            let Some(mut scratch) = Self::zeroed(source.len()) else {
                self.fault("native temp tile buffer allocation failed");
                return;
            };
            scratch.copy_from_slice(source);
            self.temp_tiles = Some(scratch);
        }
        if self.uploads.try_reserve(1).is_err() {
            self.fault("native DMA request allocation failed");
            return;
        }
        self.uploads.push(Upload {
            to,
            key: source.as_ptr() as usize,
            bytes,
        });
    }
    /// IRQ progress is independent of whether the loader installed its final
    /// screen VBlank callback. Actual owned copies release actual temp storage.
    pub(super) fn vblank_dma(&mut self) {
        self.vblanks += 1;
        // SetGpuReg buffers ordinary menu writes. The global VBlank service
        // copies GPU registers before processing DMA3, independently of BG
        // requests. Forced-blank initializer PPU cycles are outside this host.
        self.visible_win0_v = self.win0_v;
        for upload in std::mem::take(&mut self.uploads) {
            let target = match upload.to {
                Destination::Tiles => &mut self.tiles,
                Destination::Map => &mut self.tilemap,
                Destination::Palette => &mut self.palette,
                Destination::Objects => &mut self.objects,
            };
            if let Some((_, bytes)) = target.iter_mut().find(|(key, _)| *key == upload.key) {
                *bytes = upload.bytes;
            } else if target.try_reserve(1).is_ok() {
                target.push((upload.key, upload.bytes));
            } else {
                self.fault("native published asset table allocation failed");
            }
            self.dma_completed += 1;
        }
        self.temp_tiles = None;
        if let Some(bag) = self.queued_bag.take() {
            self.published_bag = Some(bag);
            self.bag_published_generation = self.bag_queue_generation;
            self.dma_completed += 1;
        }
    }
    pub(super) fn apply_visible_fade(&self, fb: &mut FrameBuffer) {
        if !self.initialized {
            fb.clear(Rgba::BLACK);
            return;
        }
        if let Some(fade) = &self.visible_fade {
            for p in fb.data.chunks_exact_mut(4) {
                let color = crate::fade::blend_rgb(
                    Rgba::new(p[0], p[1], p[2], p[3]),
                    fade.color(),
                    fade.bg_coeff(),
                );
                p[..3].copy_from_slice(&[color.r, color.g, color.b]);
            }
        }
    }
    fn view(&self, female: bool) -> BagView<'_> {
        let pouch = self.screen == Screen::BerryPouch;
        let (row, scroll) = if pouch {
            (self.context.pouch.row, self.context.pouch.scroll)
        } else {
            let p = usize::from(self.bag_pocket.min(2));
            (self.bag_row[p], self.bag_scroll[p])
        };
        let selected = self
            .rows
            .get(usize::from(row) + usize::from(scroll))
            .map_or(375, |r| r.item_id);
        BagView {
            screen: if pouch {
                BagScreen::BerryPouch
            } else {
                BagScreen::Main
            },
            rows: &self.rows,
            cursor: row,
            items_above: scroll,
            max_showed: (self.rows.len() as u16 + 1).min(if pouch { 7 } else { 6 }),
            selected_item: selected,
            female,
            frame: self.frame,
            pocket: self.bag_pocket,
            visual_pocket: self.visual_pocket,
            pocket_switch_revealed_rows: self
                .pocket_switch
                .map(|switch| switch.counter.min(12) as u8),
            selected_cursor: self.printer.is_some()
                || if pouch {
                    self.context.selected_item != 0
                        || (self.context.bag.location == BagLocation::Shop && self.bag_cursor_selected)
                } else {
                    self.bag_cursor_selected
                },
            message: self.printer.as_ref().map(|_| BagMessage::ItemCantBeHeld {
                item_id: self.context.selected_item,
            }),
            message_chars: self.printer.as_ref().map(|_| 0),
            win0_v: if pouch { 0 } else { self.win0_v },
            fade_bg: self.visible_fade.as_ref().map_or(0, PaletteFade::bg_coeff),
            fade_obj: self.visible_fade.as_ref().map_or(0, PaletteFade::obj_coeff),
            wobble_remaining: 0,
            scroll_arrows: self.scroll_arrows,
            switch_arrows: self.switch_arrows,
        }
    }
    fn projection(&self) -> BagProjection {
        let view = self.view(false);
        BagProjection {
            screen: view.screen,
            rows: view.rows.to_vec(),
            row: view.cursor,
            scroll: view.items_above,
            max_showed: view.max_showed,
            selected: view.selected_item,
            pocket: view.pocket,
            visual_pocket: view.visual_pocket,
            revealed_rows: view.pocket_switch_revealed_rows,
            selected_cursor: view.selected_cursor,
            message: view.message,
            scroll_arrows: view.scroll_arrows,
            switch_arrows: view.switch_arrows,
        }
    }
    fn schedule_bag_copy(&mut self) {
        if !matches!(self.screen, Screen::Bag | Screen::BerryPouch) || !self.initialized {
            return;
        }
        // RemoveUsedItem changes inventory/count metadata, but the original
        // ListMenu tilemap is rebuilt only by its message's return callback.
        let mut projection = self.projection();
        if let Some(list) = &self.field_message_list {
            projection.rows = list.rows.clone();
            projection.row = list.row;
            projection.scroll = list.scroll;
            projection.max_showed = list.max_showed;
            projection.selected = list.selected;
        }
        // Idle callbacks must not manufacture pending DMA that prevents the
        // caller from releasing an already initialized return screen.
        if self.queued_bag.as_ref().or(self.published_bag.as_ref()) != Some(&projection) {
            self.queued_bag = Some(projection);
            self.bag_queue_generation += 1;
        }
    }
    /// Uses the already established native asset renderer, including distinct
    /// BG/OBJ banks, true list positions, native item labels and quantity rules.
    pub(super) fn draw_bag_or_pouch(&self, game: &FireRedGame, fb: &mut FrameBuffer) -> bool {
        if !matches!(self.screen, Screen::Bag | Screen::BerryPouch) {
            return false;
        }
        if !self.initialized {
            fb.clear(Rgba::BLACK);
            return true;
        }
        let Some(published) = &self.published_bag else {
            fb.clear(Rgba::BLACK);
            return true;
        };
        let view = published.view(
            game.player_female,
            self.frame,
            self.visible_fade,
            self.visible_win0_v,
        );
        let fallback;
        let sprites = if let Some(s) = &self.visible_sprites {
            s
        } else {
            fallback = BagSprites::new(&view);
            &fallback
        };
        if self.context.bag.location==BagLocation::Field {
            let registered=game.registered_item.as_deref().and_then(|name|game.items.index_of(name)).unwrap_or(0)as u16;
            render::draw_registered(fb,&view,sprites,registered);
        }else{render::draw(fb,&view,sprites,&game.items);}
        self.draw_message(fb);
        true
    }
    pub(super) fn draw_message(&self, fb: &mut FrameBuffer) {
        if let Some(pixels) = self.printer.as_ref().and_then(MailMessage::visible) {
            render::draw_message_pixels(
                fb,
                pixels,
                self.visible_fade.as_ref().map_or(0, PaletteFade::bg_coeff),
            );
        }
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"screen":format!("{:?}",self.screen),"initialized":self.initialized,
            "std_message_visible":self.std_message_visible,
            "visual_pocket":self.visual_pocket,
            "pocket_switch":self.pocket_switch.map(|switch|serde_json::json!({
                "direction":switch.direction,"counter":switch.counter,"state":switch.state,
                "target":(self.bag_pocket as i8+switch.direction)as u8})),
            "pocket_switch_mode":self.pocket_switch_mode,
            "queued_bag":self.queued_bag.as_ref().map(BagProjection::debug),
            "published_bag":self.published_bag.as_ref().map(BagProjection::debug),
            "bag_queue_generation":self.bag_queue_generation,
            "bag_published_generation":self.bag_published_generation,
            "win0_v":self.win0_v,"visible_win0_v":self.visible_win0_v,
            "bag_pocket":self.bag_pocket,"bag_row":self.bag_row,"bag_scroll":self.bag_scroll,
            "pouch_row":self.context.pouch.row,"pouch_scroll":self.context.pouch.scroll,
            "pending_action":self.pending_action.map(|a|format!("{:?}",a)),"return_requested":self.return_requested,
            "returned":self.returned,"error":self.error,"dma_pending":self.uploads.len(),
            "temp_bytes":self.temp_tiles.as_ref().map_or(0,Vec::len),"dma_completed":self.dma_completed,
            "published_resource_bytes":[self.tiles.iter().map(|(_,b)|b.len()).sum::<usize>(),self.tilemap.iter().map(|(_,b)|b.len()).sum::<usize>(),self.palette.iter().map(|(_,b)|b.len()).sum::<usize>(),self.objects.iter().map(|(_,b)|b.len()).sum::<usize>()],
            "allocation_bytes":self.allocations.iter().map(Vec::len).collect::<Vec<_>>(),"windows":self.windows.len(),
            "vblanks":self.vblanks,"sprite_builds":self.sprite_builds,"sprite_loads":self.sprite_loads,
            "palette_transfers":self.palette_transfers,"palette_transfer_disabled":self.transfer_disabled,
            "fade":{"active":self.fade_active(),"finishing":self.fade.as_ref().is_some_and(PaletteFade::finishing),
                "cpu_bg":self.fade.as_ref().map_or(u8::from(self.cpu_black)*16,PaletteFade::bg_coeff),
                "cpu_obj":self.fade.as_ref().map_or(u8::from(self.cpu_black)*16,PaletteFade::obj_coeff),
                "visible_bg":self.visible_fade.as_ref().map_or(0,PaletteFade::bg_coeff),
                "visible_obj":self.visible_fade.as_ref().map_or(0,PaletteFade::obj_coeff)},
            "printer":self.printer.as_ref().map(MailMessage::debug_snapshot),"tm_requested":self.tm_requested.map(|c|format!("{:?}",c)),"tm_vblank_retained":self.tm_vblank_retained})
    }
}

pub(super) struct Adapter<'a> {
    pub game: &'a mut FireRedGame,
    pub res: &'a mut Resources,
    pub input: &'a InputState,
}
impl Adapter<'_> {
    fn standard_party_message(&mut self, message: u8) {
        self.res.std_message_visible = message != 127;
        let usable = self
            .game
            .party
            .iter()
            .filter(|m| m.hp > 0 || m.is_egg)
            .count();
        if let Some(menu) = &mut self.game.menu {
            menu.message = match message {
                0 if self.res.context.party.menu_type == 4 => "Choose POKéMON and confirm.".into(),
                0 => firered_data::party_menu::choose_mon_message(usable, false).into(),
                6 => "Give to which POKéMON?".into(),
                15 => "Choose a POKéMON.".into(),
                22 => "Do what with this POKéMON?".into(),
                _ => String::new(),
            };
        }
    }
    fn name(&self, item: u16) -> Option<String> {
        self.game
            .items
            .iter()
            .nth(usize::from(item))
            .map(|i| i.name.clone())
    }
    fn item_id(&self, name: &str) -> u16 {
        self.game.items.index_of(name).unwrap_or(0) as u16
    }
    fn held(&self, slot: u8) -> u16 {
        self.game
            .party
            .get(usize::from(slot))
            .and_then(|m| m.held_item.as_deref())
            .map_or(0, |n| self.item_id(n))
    }
    fn list(&self, pouch: bool, pocket: u8) -> Vec<BagRow> {
        self.game
            .bag
            .slots
            .iter()
            .filter_map(|(name, count)| {
                if *count == 0 {
                    return None;
                }
                let item = self.game.items.get(name)?;
                let wanted = if pouch {
                    "BERRY_POUCH"
                } else {
                    ["ITEMS", "KEY_ITEMS", "POKE_BALLS"][usize::from(pocket.min(2))]
                };
                (item.pocket.as_deref() == Some(wanted)).then(|| BagRow {
                    item_id: self.item_id(name),
                    quantity: *count,
                })
            })
            .collect()
    }
    fn rebuild(&mut self) {
        self.res.rows = self.list(self.res.screen == Screen::BerryPouch, self.res.bag_pocket);
    }
    fn project(&mut self) {
        let screen = self.res.screen;
        if let Some(m) = &mut self.game.menu {
            m.adopt_give_parent_screen(if screen == Screen::Party {
                MenuState::Party
            } else {
                MenuState::Bag
            });
            m.party_cursor = usize::from(self.res.context.party.slot);
            if screen == Screen::Bag {
                let p = usize::from(self.res.bag_pocket.min(2));
                m.bag_pocket = [0, 4, 1][p];
                m.cursor = usize::from(self.res.bag_row[p] + self.res.bag_scroll[p]);
            }
        }
        if screen == Screen::BerryPouch && self.res.context.bag.location != BagLocation::Shop {
            if self.game.pouch.is_none() {
                self.game.pouch = Some(PouchMenu::reopen(0, &self.game.bag, &self.game.items));
            }
            if let Some(p) = &mut self.game.pouch {
                p.row = self.res.context.pouch.row;
                p.scroll = self.res.context.pouch.scroll;
                p.cursor = usize::from(p.row + p.scroll);
            }
        } else {
            self.game.pouch = None;
        }
    }
    fn print(&mut self, text: Vec<u8>) {
        self.game.native_enable_text_speedup(); // DisplayMessageAndContinueTask
        match MailMessage::new(text, 2, self.game.text_speed) {
            Ok(p) => self.res.printer = Some(p),
            Err(e) => self.res.fault(format!("native Bag/Pouch printer: {e:?}")),
        }
    }
    pub(super) fn pouch_use_message(&mut self, text: Vec<u8>, font: u8) {
        self.game.native_enable_text_speedup();
        match MailMessage::npc_menu(text, font, self.game.text_speed) {
            Ok(printer) => self.res.printer = Some(printer),
            Err(e) => self.res.fault(format!("Berry Pouch USE message: {e:?}")),
        }
        self.res.scroll_arrows = false;
    }
    pub(super) fn finish_pouch_use_message(&mut self, wait_a: bool) -> bool {
        if !self.res.printer.as_ref().is_some_and(|p|!p.active())
            || (wait_a && !self.input.is_just_pressed(GbButton::A)) { return false; }
        if wait_a { self.game.sfx.play(firered_data::sfx::SE_SELECT); }
        self.res.printer = None;
        self.game.bag.sort_pocket(&self.game.items, "BERRY_POUCH");
        self.rebuild();
        let total = self.res.rows.len() as u16 + 1;
        crate::party_bag_parent::sanitize_selection(&mut self.res.context.pouch.row,
            &mut self.res.context.pouch.scroll, total, total.min(7));
        self.res.scroll_arrows = true;
        self.project();
        true
    }
    fn printer_step(&mut self) {
        if let Some(p) = &mut self.res.printer {
            if p.active() {
                if let Err(e) = p.run(self.input, self.game.sfx.se_playing_after(0)) {
                    self.res.error = Some(format!("native Bag/Pouch text: {e:?}"));
                }
            }
            for s in p.take_sounds() {
                match s {
                    Sound::Se(id) => {
                        self.game.sfx.play(id);
                    }
                    Sound::Bgm(id) => {
                        self.game.sfx.bgm(id);
                    }
                    Sound::PauseMusic => {
                        self.game.sfx.pause_bgm();
                    }
                    Sound::ResumeMusic => {
                        self.game.sfx.resume_bgm();
                    }
                }
            }
        }
    }
    fn ready_message(&mut self, pouch: bool) -> Action {
        if self.res.printer.as_ref().is_some_and(|p| !p.active())
            && self.input.is_just_pressed(GbButton::A)
        {
            self.game.sfx.play(firered_data::sfx::SE_SELECT);
            self.res.printer = None;
            self.res.scroll_arrows = true;
            if !pouch {
                self.res.bag_cursor_selected = false;
            }
            return if pouch {
                Action::ReturnPouchInput
            } else {
                Action::ReturnBagInput
            };
        }
        Action::None
    }
    fn picker(&mut self) -> Action {
        let ctx = self.res.context;
        if !ctx.origin.is_some_and(GiveOrigin::uses_new_party_picker) {
            // Party-selected GIVE returns to ordinary ChooseMon. It must not
            // leave a new Bag GIVE target attached when ownership is released.
            if let Some(menu) = &mut self.game.menu {
                menu.party_pick = None;
            }
            let _ = self.game.update_native_parent_menu(self.input);
            return Action::None;
        }
        let name = self
            .name(ctx.selected_item)
            .unwrap_or_else(|| "NONE".into());
        let physical = self
            .game
            .bag
            .slots
            .iter()
            .position(|(n, _)| *n == name)
            .unwrap_or(0);
        if let Some(m) = &mut self.game.menu {
            m.party_pick = Some(match ctx.origin {
                Some(GiveOrigin::NormalPouch { .. }) => {
                    PartyPick::BerryGive(name, usize::from(ctx.pouch.scroll + ctx.pouch.row))
                }
                _ => PartyPick::BagGive(name, physical),
            });
        }
        match self.game.update_native_parent_menu(self.input) {
            Some(MenuAction::PartyPickChosen(_, slot)) if slot == usize::MAX => Action::CancelParty,
            Some(MenuAction::PartyPickChosen(_, slot)) => {
                self.res.context.party.slot = slot as u8;
                Action::SelectMon(slot as u8)
            }
            _ => Action::None,
        }
    }
    fn begin_child(&mut self) -> Action {
        let ctx = self.res.context;
        let Some(origin) = ctx.origin else {
            self.res.fault("GIVE child has no native origin");
            return Action::ChildReturnChoose;
        };
        let Some(name) = self.name(ctx.selected_item) else {
            self.res.fault("GIVE selected item id is unknown");
            return Action::ChildReturnChoose;
        };
        let Some(slot) = self.game.bag.slots.iter().position(|(n, _)| *n == name) else {
            self.res.fault("GIVE selected physical item is absent");
            return Action::ChildReturnChoose;
        };
        let mon = usize::from(ctx.party.slot);
        self.res.previous_item = self.game.party.get(mon).and_then(|m| m.held_item.clone());
        self.game.native_party_give_origin = Some(origin);
        self.game.begin_native_party_item_give(
            mon,
            slot,
            origin.uses_new_party_picker(),
            self.input,
        );
        self.game.run_native_parent_item_child(self.input, true)
    }
    fn bag_input(&mut self) -> Action {
        let new = self.input.pressed_mask();
        let repeated = super::repeated_keys();
        let old = self.res.bag_pocket;
        let direction =
            pocket_direction(self.game.button_mode, old, self.res.pocket_switch_mode, new);
        if direction != 0 {
            self.game.sfx.play(firered_data::sfx::SE_BAG_POCKET);
            self.start_pocket_switch(direction, false);
            return Action::BeginBagPocketSwitch;
        }
        let p = usize::from(old.min(2));
        let mut pos = BagPosition {
            scroll: self.res.bag_scroll[p],
            row: self.res.bag_row[p],
        };
        let total = self.res.rows.len() as u16 + 1;
        let (answer, moved) = pos.process(new, repeated, total, total.min(6), false);
        self.res.bag_scroll[p] = pos.scroll;
        self.res.bag_row[p] = pos.row;
        self.project();
        if moved {
            self.game.sfx.play(firered_data::sfx::SE_BAG_CURSOR);
            let id = self
                .res
                .rows
                .get(usize::from(pos.scroll + pos.row))
                .map_or(375, |r| r.item_id);
            if let Some(s) = &mut self.res.sprites {
                s.item_changed(id);
            }
        }
        match answer {
            i if i >= 0 => {
                if let Some(row) = self.res.rows.get(i as usize) {
                    self.res.bag_cursor_selected = true;
                    Action::SelectBagItem(row.item_id)
                } else {
                    Action::CancelBag
                }
            }
            -2 => Action::CancelBag,
            _ => Action::None,
        }
    }
    fn start_pocket_switch(&mut self, direction: i8, chained: bool) {
        self.res.pocket_switch = Some(PocketSwitch {
            direction,
            counter: 0,
            state: 0,
        });
        self.res.visual_pocket = (self.res.bag_pocket as i8 + direction) as u8;
        if !chained {
            // The actual list is unavailable until ListMenuInit in state1.
            // Keep its old owned rows only as outgoing BG data while windows
            // are cleared; no ListMenu input runs in this task.
            self.res.scroll_arrows = false;
            self.res.switch_arrows = false;
        }
        if let Some(sprites) = &mut self.res.sprites {
            sprites.pocket_changed(self.res.visual_pocket);
        }
    }
    fn pocket_switch(&mut self) -> Action {
        let Some(mut switch) = self.res.pocket_switch else {
            self.res
                .fault("native pocket-switch task has no switch data");
            return Action::CompleteBagPocketSwitch;
        };
        let target = (self.res.bag_pocket as i8 + switch.direction) as u8;
        if self.query(Query::MenuHelpersIsLinkActive) == 0 && self.query(Query::BagIsTutorial) == 0
        {
            let direction = pocket_direction(
                self.game.button_mode,
                target,
                self.res.pocket_switch_mode,
                self.input.pressed_mask(),
            );
            if direction != 0 {
                self.game.sfx.play(firered_data::sfx::SE_BAG_POCKET);
                // Original chain commits the previous target before resetting
                // state/counter with SwitchPockets(TRUE). No second list/icon
                // destruction or input callback runs here.
                self.res.bag_pocket = target;
                self.start_pocket_switch(direction, true);
                self.project();
                return Action::None;
            }
        }
        if switch.state == 0 {
            if switch.counter != i16::MAX {
                switch.counter += 1;
                if switch.counter == 12 {
                    switch.counter = i16::MAX;
                }
            }
            if switch.counter == i16::MAX {
                switch.state += 1;
            }
            self.res.pocket_switch = Some(switch);
            return Action::None;
        }
        // The thirteenth callback commits the real pocket, then ListMenuInit's
        // onInit service creates the selected icon and description without a
        // cursor-change shake/sound. The next BagInput callback reads input.
        self.res.bag_pocket = target;
        self.res.visual_pocket = target;
        self.rebuild();
        let p = usize::from(target.min(2));
        let selected = self
            .res
            .rows
            .get(usize::from(self.res.bag_row[p] + self.res.bag_scroll[p]))
            .map_or(375, |row| row.item_id);
        self.res.bag_cursor_selected = false;
        self.res.scroll_arrows = true;
        self.res.switch_arrows = self.res.pocket_switch_mode != 1;
        if let Some(sprites) = &mut self.res.sprites {
            sprites.item_initialized(selected);
            sprites.scroll_arrows_created();
        }
        self.res.pocket_switch = None;
        self.project();
        Action::CompleteBagPocketSwitch
    }
    fn pouch_input(&mut self) -> Action {
        let mut pos = BagPosition {
            scroll: self.res.context.pouch.scroll,
            row: self.res.context.pouch.row,
        };
        let total = self.res.rows.len() as u16 + 1;
        let (answer, moved) = pos.process(
            self.input.pressed_mask(),
            super::repeated_keys(),
            total,
            total.min(7),
            false,
        );
        self.res.context.pouch.scroll = pos.scroll;
        self.res.context.pouch.row = pos.row;
        self.project();
        if moved {
            self.game.sfx.play(firered_data::sfx::SE_BAG_CURSOR);
            let id = self
                .res
                .rows
                .get(usize::from(pos.scroll + pos.row))
                .map_or(0, |r| r.item_id);
            if let Some(s) = &mut self.res.sprites {
                s.item_changed(id);
            }
        }
        match answer {
            i if i >= 0 => self
                .res
                .rows
                .get(i as usize)
                .map_or(Action::CancelPouch, |r| Action::SelectPouchItem(r.item_id)),
            -2 => Action::CancelPouch,
            _ => Action::None,
        }
    }
    fn windows(&mut self, screen: Screen) {
        self.res.windows.clear();
        let sizes: &[(usize, usize)] = match screen {
            Screen::Party => &[
                (96, 56),
                (136, 24),
                (136, 24),
                (136, 24),
                (136, 24),
                (136, 24),
                (224, 32),
            ],
            Screen::Bag => &[(72, 16), (144, 96), (128, 32), (208, 32)],
            Screen::BerryPouch => &[(72, 16), (144, 112), (128, 32), (208, 32)],
        };
        for &(w, h) in sizes {
            match Resources::zeroed(w * h) {
                Some(b) => self.res.windows.push(b),
                None => self.res.fault("native window pixel allocation failed"),
            }
        }
    }
}
impl Services for Adapter<'_> {
    fn query(&mut self, q: Query) -> i32 {
        use Query::*;
        match q {
            MenuHelpersShouldWaitForLinkRecv
            | MenuHelpersIsLinkActive
            | IsActiveOverworldLinkBusy => 0,
            AllocPartyInternal => self.res.allocate(0, 0x100),
            AllocPartyBg => self.res.allocate(1, 0x4000),
            AllocBagDisplay => self.res.allocate(2, 0x100),
            AllocBagBg => self.res.allocate(3, 0x4000),
            AllocBagListBuffers => self.res.allocate(4, (42 + 30 + 13 + 3) * 24),
            AllocPouchResources => self.res.allocate(5, 0x4000),
            AllocPouchListBuffers => self.res.allocate(6, 44 * 24),
            IsDma3ManagerBusyWithBgCopy => {
                i32::from(!self.res.uploads.is_empty() || self.res.queued_bag.is_some())
            }
            FreeTempTileDataBuffersIfPossible => i32::from(self.res.temp_tiles.is_some()),
            PaletteFadeActive => i32::from(self.res.fade_active()),
            PartySlotHasSpecies(s) => i32::from(self.game.party.get(usize::from(s)).is_some()),
            HeldItem(s) => i32::from(self.held(s)),
            ItemIsMail(i) => i32::from(firered_data::native_mail::item_is_mail(i)),
            ItemImportance(i) => self
                .game
                .items
                .iter()
                .nth(usize::from(i))
                .map_or(1, |d| i32::from(d.importance)),
            ItemPocket(i) => self.game.items.iter().nth(usize::from(i)).map_or(0, |d| {
                match d.pocket.as_deref() {
                    Some("ITEMS") => 1,
                    Some("KEY_ITEMS") => 2,
                    Some("POKE_BALLS") => 3,
                    Some("TM_CASE") => 4,
                    Some("BERRY_POUCH") => 5,
                    _ => 0,
                }
            }),
            IsWritingMailAllowed(i) => i32::from(
                !(self.game.map.name() == "UnionRoom"
                    && firered_data::native_mail::item_is_mail(i)),
            ),
            IsHoldingItemAllowed(i) => i32::from(
                !(self.name(i).as_deref() == Some("ENIGMA_BERRY")
                    && matches!(self.game.map.name(), "TradeCenter" | "UnionRoom")),
            ),
            PartyCount => self.game.party.len() as i32,
            BagIsTutorial => i32::from(matches!(
                self.res.context.bag.location,
                BagLocation::OldMan | BagLocation::Other(7..=10)
            )),
            PlayerGender => i32::from(self.game.player_female),
            PouchItemCount => self.list(true, 0).len() as i32,
            BagItemCount(p) => self.list(false, p).len() as i32,
            BagListRow(p) => i32::from(self.res.bag_row[usize::from(p.min(2))]),
            BagListScroll(p) => i32::from(self.res.bag_scroll[usize::from(p.min(2))]),
            PouchListRow => i32::from(
                self.game
                    .pouch
                    .as_ref()
                    .map_or(self.res.context.pouch.row, |p| p.row),
            ),
            PouchListScroll => i32::from(
                self.game
                    .pouch
                    .as_ref()
                    .map_or(self.res.context.pouch.scroll, |p| p.scroll),
            ),
        }
    }
    fn effect(&mut self, e: Effect) {
        use Effect::*;
        match e {
            SetMainCallback(c) => match c {
                Callback::InitParty => {
                    self.res.screen = Screen::Party;
                    self.res.initialized = false;
                    self.game.pouch = None;
                }
                Callback::InitBag => {
                    self.res.screen = Screen::Bag;
                    self.res.initialized = false;
                }
                Callback::InitPouch => {
                    self.res.screen = Screen::BerryPouch;
                    self.res.initialized = false;
                }
                Callback::RunParty => {
                    self.res.screen = Screen::Party;
                    self.res.initialized = true;
                    self.project();
                }
                Callback::RunBag => {
                    self.res.screen = Screen::Bag;
                    self.res.initialized = true;
                    self.project();
                    self.res.schedule_bag_copy();
                }
                Callback::RunPouch => {
                    self.res.screen = Screen::BerryPouch;
                    self.res.initialized = true;
                    self.project();
                    self.res.schedule_bag_copy();
                }
                Callback::ReturnToBag | Callback::ReturnToBerryPouch => {
                    self.res.return_requested = true
                }
                _ => {}
            },
            SetVBlankCallback(_) => {} // Core owns the actual callback pointer; Root dispatches it.
            NullVideoCallbacks => {
                self.res.initialized = false;
                self.res.tm_vblank_retained = false;
            }
            ResetVramOamAndBgCntRegs => {
                self.res.tiles.clear();
                self.res.tilemap.clear();
                self.res.objects.clear();
                self.res.visible_sprites = None;
                self.res.win0_v = 0;
            }
            ClearScheduledBgCopies => {
                self.res.uploads.clear();
                self.res.temp_tiles = None;
                self.res.queued_bag = None;
            }
            ScanlineEffectStop => self.res.win0_v = 0,
            ResetPaletteFade => {
                self.res.fade = None;
                self.res.cpu_black = false;
            }
            SetPaletteTransferDisabled(v) => self.res.transfer_disabled = v,
            ResetSpriteData => {
                self.res.sprites = None;
                self.res.queued_sprites = None;
            }
            FreeAllSpritePalettes => self.res.palette.clear(),
            ResetTasks => self.res.printer = None,
            SetPartyMonsAllowedInMinigame => {} // No minigame callback exists in this route.
            ResetPartyMenu => {
                if let Some(m) = &mut self.game.menu {
                    m.adopt_give_parent_screen(MenuState::Party);
                }
            }
            ResetPartyInternal => {
                // sPartyMenuItemId remains persistent; the standard window does not.
                self.res.std_message_visible = false;
            }
            SetTextAutoScroll(enabled) => self.game.native_set_text_auto_scroll(enabled),
            CalculatePartyCount => {}  // Queries read the real party vector, not a cached count.
            PartyMallocDecompressBg => self.res.queue(
                Destination::Tiles,
                firered_data::party_menu::bg_tiles(),
                true,
            ),
            PartyLoadBgTiles => {} // Same owned upload created above; no second fake DMA.
            PartyDecompressTilemap => {
                self.res
                    .queue(Destination::Map, firered_data::party_menu::bg_map(), false)
            }
            PartyLoadPalette | PartyCopyPaletteBuffer | PartyPaletteBufferCopy(_) => {
                self.res.queue(
                    Destination::Palette,
                    firered_data::party_menu::bg_pal(),
                    false,
                )
            }
            InitPartyWindows(_) => self.windows(Screen::Party),
            InitPartyBoxes(_) => {}
            LoadHeldItemIcons => self.res.queue(
                Destination::Objects,
                firered_data::party_menu::hold_icons(),
                false,
            ),
            LoadPartyPokeballGfx => self.res.queue(
                Destination::Objects,
                firered_data::party_menu::pokeball(),
                false,
            ),
            LoadPartyAilmentGfx => self.res.queue(
                Destination::Objects,
                firered_data::party_menu::status_icons(),
                false,
            ),
            LoadMonIconPalettes => {
                let _ = firered_data::icons::IconDb::shared();
            }
            CreatePartyMonSprites(slot) => {
                if let Some(mon) = self.game.party.get(usize::from(slot)) {
                    if let Some(icon) =
                        firered_data::icons::IconDb::shared().icon_frame(mon.species_or_egg(), 0)
                    {
                        self.res.queue(Destination::Objects, icon, false);
                    }
                }
            }
            RenderPartyBox(slot) => {
                use firered_data::party_menu::SlotTilemap;
                let map = match self.game.party.get(usize::from(slot)) {
                    Some(_) if self.res.context.party.menu_type == 4 && slot == 0 => SlotTilemap::MainNoHp,
                    Some(_) if self.res.context.party.menu_type == 4 => SlotTilemap::WideNoHp,
                    Some(mon) if slot == 0 && mon.is_egg => SlotTilemap::MainNoHp,
                    Some(_) if slot == 0 => SlotTilemap::Main,
                    Some(mon) if mon.is_egg => SlotTilemap::WideNoHp,
                    Some(_) => SlotTilemap::Wide,
                    None => SlotTilemap::WideEmpty,
                };
                self.res.queue(Destination::Map, map.tiles(), false);
            }
            CreateCancelConfirmSprites if self.res.context.party.menu_type == 4 => self.res.queue(
                Destination::Objects, firered_data::party_menu::small_pokeball(), false),
            CreateCancelConfirmSprites => self.res.queue(
                Destination::Objects,
                firered_data::party_menu::pokeball(),
                false,
            ),
            CreateCancelConfirmWindows(true) => {
                self.res.queue(Destination::Map,firered_data::party_menu::confirm_button_tiles(),false);
                self.res.queue(Destination::Map,firered_data::party_menu::cancel_button_tiles(),false);
            }
            CreateCancelConfirmWindows(false) => self.res.queue(
                Destination::Map,
                firered_data::party_menu::cancel_button_tiles(),
                false,
            ),
            SetHelpContext(screen) => {
                self.res.help_screen = screen;
                self.game
                    .help
                    .set_context(if screen == Screen::Party { 5 } else { 9 });
            }
            CreateTask(Task::ChooseMon) => {
                self.project();
                if let Some(m) = &mut self.game.menu {
                    m.reset_give_picker_cursor();
                }
            }
            CreateTask(_) | ChangeTask(_) | DestroyTask(_) => {} // Typed task pointer is owned by the source core.
            DisplayPartyMessage(message) => {
                self.standard_party_message(message);
            }
            BlendAllBlack => self.res.cpu_black = true,
            BeginPaletteFade { delay, start, end } => {
                let obj_first = self.res.fade.as_ref().is_some_and(|f| !f.next_is_bg());
                self.res.fade = Some(PaletteFade::begin(
                    i32::from(delay),
                    start,
                    end,
                    FadeColor::Black,
                    obj_first,
                ));
                self.res.cpu_black = false;
            }
            FreePartyPointers => {
                self.res.allocations[0] = Vec::new();
                self.res.allocations[1] = Vec::new();
                self.res.windows.clear();
                self.game.native_party_item_give = None;
            }
            UpdatePartyToFieldOrder => {} // Single FIELD layout has no battle-party permutation.
            PlaySelect => {
                self.game.sfx.play(firered_data::sfx::SE_SELECT);
            }
            NullBagBufferPointers => {
                self.res.allocations[3] = Vec::new();
                self.res.allocations[4] = Vec::new();
            }
            ResetBagDisplay => {
                self.res.printer = None;
                self.res.scroll_arrows = true;
                self.res.switch_arrows = true;
                self.res.pocket_switch = None;
                self.res.pocket_switch_mode = 0;
                self.res.visual_pocket = self.res.bag_pocket;
                self.res.bag_cursor_selected = false;
                self.res.queued_bag = None;
                self.res.published_bag = None;
            }
            ResetItemMenuIconState => self.res.sprites = None,
            ResetTempTileDataBuffers => self.res.temp_tiles = None,
            DecompressBgTiles(Screen::Bag) => {
                self.res
                    .queue(Destination::Tiles, art!("gBagBg_Gfx.4bpp"), true)
            }
            DecompressBgTiles(Screen::BerryPouch) => {
                self.res
                    .queue(Destination::Tiles, art!("gBerryPouchBgGfx.4bpp"), true)
            }
            DecompressBgTiles(Screen::Party) => self.res.queue(
                Destination::Tiles,
                firered_data::party_menu::bg_tiles(),
                true,
            ),
            DecompressBgTilemap(Screen::Bag) => {
                self.res
                    .queue(Destination::Map, art!("gBagBg_Tilemap.bin"), false)
            }
            DecompressBgTilemap(Screen::BerryPouch) => {
                self.res
                    .queue(Destination::Map, art!("gBerryPouchBg1Tilemap.bin"), false)
            }
            DecompressBgTilemap(Screen::Party) => {
                self.res
                    .queue(Destination::Map, firered_data::party_menu::bg_map(), false)
            }
            BagDecompressPcTilemap => {
                self.res
                    .queue(Destination::Map, art!("gBagBg_Tilemap.bin"), false)
            }
            LoadBgPalette(Screen::Bag) => {
                self.res
                    .queue(Destination::Palette, art!("gBagBgPalette.gbapal"), false)
            }
            LoadBgPalette(Screen::BerryPouch) => self.res.queue(
                Destination::Palette,
                art!("gBerryPouchBgPals.gbapal"),
                false,
            ),
            LoadBgPalette(Screen::Party) => self.res.queue(
                Destination::Palette,
                firered_data::party_menu::bg_pal(),
                false,
            ),
            LoadFemaleBgPalette(Screen::Bag) => self.res.queue(
                Destination::Palette,
                art!("gBagBgPalette_FemaleOverride.gbapal"),
                false,
            ),
            LoadFemaleBgPalette(Screen::BerryPouch) => self.res.queue(
                Destination::Palette,
                art!("gBerryPouchBgPal0FemaleOverride.gbapal"),
                false,
            ),
            LoadFemaleBgPalette(Screen::Party) => {}
            LoadBagSpriteSheet { female } => self.res.queue(
                Destination::Objects,
                if female {
                    art!("gBagFemale_Gfx.4bpp")
                } else {
                    art!("gBagMale_Gfx.4bpp")
                },
                false,
            ),
            LoadBagSpritePalette => {
                self.res
                    .queue(Destination::Palette, art!("gBag_Pal.gbapal"), false)
            }
            LoadBagSwapSpriteSheet => self.res.queue(
                Destination::Objects,
                art!("gMenuInfoElements_Gfx.4bpp"),
                false,
            ),
            LoadBagSwapSpritePalette => self.res.queue(
                Destination::Palette,
                art!("gMenuInfoElements2_Pal.gbapal"),
                false,
            ),
            InitBagWindows => self.windows(Screen::Bag),
            CalculateAllBagListSizes => {
                for pocket in ["ITEMS", "KEY_ITEMS", "POKE_BALLS"] {
                    self.game.bag.clear_pocket_holes(pocket);
                }
            }
            CalculateInitialBagCursor | UpdateBagScrollPositions => {} // Core sanitizes each real queried list.
            BuildBagList(p) => {
                self.res.screen = Screen::Bag;
                self.res.bag_pocket = p;
                self.res.visual_pocket = p;
                self.rebuild();
            }
            PrintBagPocketName | BagDrawDepositItemTextBox => {} // Native BagView renderer owns these existing window pixels.
            InitBagList {
                pocket,
                cursor,
                scroll,
            } => {
                let p = usize::from(pocket.min(2));
                self.res.bag_pocket = pocket;
                self.res.bag_row[p] = cursor;
                self.res.bag_scroll[p] = scroll;
                self.res.bag_cursor_selected = false;
                self.project();
            }
            CreateBagSprite(_) | CreatePouchSprite => {
                let view = self.res.view(self.game.player_female);
                self.res.sprites = Some(BagSprites::new(&view));
            }
            CreateBagPocketScrollArrows | CreatePouchScrollArrows => {
                self.res.scroll_arrows = true;
                if let Some(s) = &mut self.res.sprites {
                    s.scroll_arrows_created();
                }
            }
            CreateBagPocketSwitchArrows => self.res.switch_arrows = true,
            CreateBagSwapLine => {} // No swap line is visible until SELECT starts a separate non-GIVE flow.
            SetBackdropBlack => {}
            SetWinIn(_) | SetWinOut(_) | SetWin0H(_) => {} // Native renderer has exact full-width clipping below.
            SetWin0V(v) => self.res.win0_v = v,
            CreateWin0Task { .. } | DestroyWin0Task => {} // Source core owns WIN0 stepping, not a timer here.
            SaveBagListPosition | SaveSelectedBagPosition | SavePouchListPosition => {} // Query reads actual row/scroll fields; Root persists context.
            DestroyBagList | DestroyPouchList => self.res.rows.clear(),
            DestroyBagScrollArrows | RemoveBagInputArrows | DestroyPouchScrollArrows => {
                self.res.scroll_arrows = false;
                if let Some(s) = &mut self.res.sprites {
                    s.scroll_arrows_removed();
                }
            }
            DestroyBagResources => {
                self.res.allocations[2] = Vec::new();
                self.res.allocations[3] = Vec::new();
                self.res.allocations[4] = Vec::new();
                self.res.windows.clear();
            }
            HideBagGiveWindows | RestoreBagWindowTilemaps => {
                self.res.screen = Screen::Bag;
                self.rebuild();
            }
            PrintBagCantWriteMail => {
                self.print(render::bag_native_text(BagNativeText::CantWriteMail).to_vec())
            }
            PrintBagItemCantBeHeld => self.print(render::item_cant_be_held_text(
                self.res.context.selected_item,
            )),
            PrintPouchItemCantBeHeld => {
                self.print(pouch_item_cant_be_held_text(self.res.context.selected_item))
            }
            PrintBagNoPokemon | PrintPouchNoPokemon => {
                self.print(render::bag_native_text(BagNativeText::NoPokemon).to_vec())
            }
            ResetPouchResources => {
                self.res.printer = None;
                self.res.scroll_arrows = true;
                self.res.screen = Screen::BerryPouch;
                self.res.pocket_switch = None;
                self.res.queued_bag = None;
                self.res.published_bag = None;
            }
            InitPouchBgs => self.res.screen = Screen::BerryPouch,
            LoadPouchSpriteSheet => self.res.queue(
                Destination::Objects,
                art!("gBerryPouchSpriteTiles.4bpp"),
                false,
            ),
            LoadPouchSpritePalette => self.res.queue(
                Destination::Palette,
                art!("gBerryPouchSpritePalette.gbapal"),
                false,
            ),
            InitPouchWindows => self.windows(Screen::BerryPouch),
            SortAndCountBerries => self.game.bag.sort_pocket(&self.game.items, "BERRY_POUCH"),
            SanitizePouchSelection | UpdatePouchScrollOffset => {} // Verbatim core sanitizer runs immediately after these native effects.
            BuildPouchList => {
                self.res.screen = Screen::BerryPouch;
                self.rebuild();
            }
            PrintPouchHeader => {}
            InitPouchList { scroll, row } => {
                self.res.context.pouch.scroll = scroll;
                self.res.context.pouch.row = row;
                self.project();
            }
            DestroyPouchResources => {
                self.res.allocations[5] = Vec::new();
                self.res.allocations[6] = Vec::new();
                self.res.windows.clear();
                self.game.pouch = None;
            }
            HidePouchGiveWindows | RestorePouchWindowTilemaps => {
                self.res.screen = Screen::BerryPouch;
                self.rebuild();
            }
            RemoveOneSelectedPaper => {
                if let Some(name) = self.name(self.res.context.selected_item) {
                    if !self.game.bag.take(&name) {
                        self.res
                            .fault("selected paper disappeared before native callback");
                    }
                }
            }
            GiveSelectedMailToMon(slot) => {
                if let Some(name) = self.name(self.res.context.selected_item) {
                    if !self.game.allocate_reserved_native_mail(
                        usize::from(slot),
                        &name,
                        self.res.previous_item.clone(),
                    ) {
                        self.res.fault("native selected Mail allocation failed");
                    }
                }
            }
            EnterWriteMail { from_picker } => {
                if let Some(name) = self.name(self.res.context.selected_item) {
                    self.game.open_mail_write(
                        usize::from(self.res.context.party.slot),
                        &name,
                        from_picker,
                    );
                }
            }
            RunReadyTask(_) | RunTasks => {} // Source core calls the typed ready-task service separately.
            AnimateSprites => {
                if !std::mem::take(&mut self.res.printer_advanced_in_task) { self.printer_step(); }
                self.res.frame = self.res.frame.wrapping_add(1);
                if let Some(s) = &mut self.res.sprites {
                    s.animate();
                }
                if self.res.screen == Screen::Party {
                    if !std::mem::take(&mut self.res.party_animation_already_advanced) {
                        if let Some(m) = &mut self.game.menu {
                            m.animate_mailbox_party();
                        }
                    }
                }
            }
            BuildOamBuffer => {
                self.res.queued_sprites = self.res.sprites.clone();
                self.res.sprite_builds += 1;
            }
            DoScheduledBgCopies => self.res.schedule_bag_copy(),
            UpdatePaletteFade => {
                if let Some(f) = &mut self.res.fade {
                    f.tick();
                }
            }
            LoadOam => {
                if let Some(s) = self.res.queued_sprites.take() {
                    if self.res.screen==Screen::BerryPouch {
                        if let Some(pouch)=&mut self.game.pouch {pouch.sprites=s.clone();}
                    }
                    self.res.visible_sprites = Some(s);
                }
                self.res.sprite_loads += 1;
            }
            ProcessSpriteCopyRequests => {
                if let Some(p) = &mut self.res.printer {
                    p.vblank();
                }
            }
            TransferPlttBuffer => {
                if !self.res.transfer_disabled {
                    self.res.visible_fade = if self.res.cpu_black {
                        Some(PaletteFade::begin(0, 16, 16, FadeColor::Black, false))
                    } else {
                        self.res.fade
                    };
                    self.res.palette_transfers += 1;
                }
            }
            EnterTmCaseGive => {
                self.res.tm_requested = Some(Callback::GoToTmCaseGive);
                self.res.tm_vblank_retained = true;
            }
            ReturnToTmCase => {
                self.res.tm_requested = Some(Callback::ReturnToTmCase);
                self.res.tm_vblank_retained = true;
            }
            CallHost(_) => self.res.returned = true,
        }
    }
    fn run_ready_task(&mut self, task: Task) -> Action {
        if let Some(action) = self.res.pending_action.take() {
            return action;
        }
        match task {
            Task::TryCreateSelectionWindow => {
                if let Some(m) = &mut self.game.menu {
                    m.adopt_give_parent_screen(MenuState::MonMenu);
                    m.party_cursor = usize::from(self.res.context.party.slot);
                    m.sub_cursor = 0;
                }
                Action::SelectionWindowReady
            }
            Task::SelectionInput => {
                let _ = self.game.update_native_parent_menu(self.input);
                Action::None
            }
            Task::ChooseMon => self.picker(),
            Task::GiveHoldItem | Task::SwitchHoldItemsPrompt | Task::GiveItemToSelectedMon => {
                self.begin_child()
            }
            Task::ItemChild => {
                let action = self.game.run_native_parent_item_child(self.input, false);
                if action == Action::ChildReturnChoose {
                    // Task_ReturnToChooseMonAfterText performs this inside the child.
                    self.standard_party_message(0);
                }
                action
            }
            Task::WrittenMailReceipt => {
                if let (Some(origin), Some(name)) = (
                    self.res.context.origin,
                    self.name(self.res.context.selected_item),
                ) {
                    self.game.begin_native_parent_mail_receipt(
                        usize::from(self.res.context.party.slot),
                        name,
                        self.res.previous_item.clone(),
                        origin,
                        self.input,
                    );
                }
                Action::ChildContinue
            }
            Task::BagInput => {
                if self.res.rows.is_empty() {
                    self.rebuild();
                }
                self.bag_input()
            }
            Task::BagPocketSwitch => self.pocket_switch(),
            Task::PouchInput => {
                if self.res.rows.is_empty() {
                    self.rebuild();
                }
                self.pouch_input()
            }
            Task::BagWaitMessage => self.ready_message(false),
            Task::PouchWaitMessage => self.ready_message(true),
            _ => Action::None,
        }
    }
    fn should_yield_init(&mut self) -> bool {
        // LoadCompressedPalette and LoadCompressedSpritePalette write the palette
        // buffer synchronously. Only graphics transfers stall DoLoadBagGraphics.
        self.res.temp_tiles.is_some() || self.res.uploads.iter().any(|upload|
            self.res.screen != Screen::Bag || !matches!(upload.to, Destination::Palette))
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/party_bag_pocket_switch_original.rs"]
mod pocket_switch_original_tests;

impl Resources {
    pub(super) fn publish_win0_during_vblank(&mut self, value: u16) {
        self.win0_v = value;
        self.visible_win0_v = value;
    }
    pub(super) fn field_rows(&self)->&[BagRow]{&self.rows}
    pub(super) fn field_projection(&mut self){self.schedule_bag_copy();}
    pub(super) fn field_moving(&mut self){self.scroll_arrows=true;self.switch_arrows=false;self.schedule_bag_copy();}
    pub(super) fn draw_field_overlay(&self,game:&FireRedGame,fb:&mut FrameBuffer,ui:&render::field_context::View){
        if let Some(p)=&self.published_bag{let view=p.view(game.player_female,self.frame,self.visible_fade,self.visible_win0_v);
            render::field_context::draw(fb,ui,&view,game.frame_type,view.fade_bg);}
    }
}
impl Adapter<'_>{
    pub(super) fn field_recount(&mut self){
        self.res.field_message_list=Some(self.res.projection());
        self.rebuild();
    }
    pub(super) fn field_clamp_after_use(&mut self){
        let p=self.res.bag_pocket as usize;let total=self.res.rows.len()as u16+1;
        crate::party_bag_parent::sanitize_selection(&mut self.res.bag_row[p],&mut self.res.bag_scroll[p],total,total.min(6));
        self.project();
    }
    pub(super) fn field_native_message(&mut self,text:Vec<u8>){ self.print(text);self.res.schedule_bag_copy(); }
    pub(super) fn field_callback_message(&mut self, text: Vec<u8>, font: u8) {
        self.game.native_enable_text_speedup();
        match MailMessage::npc_menu(text,font,self.game.text_speed) {
            Ok(printer)=>self.res.printer=Some(printer),
            Err(e)=>self.res.fault(format!("native field Bag callback message: {e:?}")),
        }
        if let Some(printer)=&mut self.res.printer {
            printer.inherited_flags(self.game.native_text_flags(),self.game.quest_log_state()==2);
        }
        self.res.schedule_bag_copy();
    }
    pub(super) fn field_callback_printer(&mut self, printing: bool) -> bool {
        // Task_ContinueTaskAfterMessagePrints runs the printer before its
        // continuation. Fanfare callbacks do not run it at all.
        self.res.printer_advanced_in_task = true;
        if printing { self.printer_step(); }
        self.res.printer.as_ref().is_some_and(|p| p.active())
    }
    pub(super) fn field_callback_return(&mut self) {
        self.res.printer = None;
        self.field_refresh();
    }
    pub(super) fn field_refresh(&mut self){
        self.res.field_message_list=None;
        self.rebuild();let p=self.res.bag_pocket as usize;let total=self.res.rows.len()as u16+1;let max=total.min(6);
        crate::party_bag_parent::sanitize_selection(&mut self.res.bag_row[p],&mut self.res.bag_scroll[p],total,max);
        self.res.bag_cursor_selected=false;self.res.scroll_arrows=true;self.res.switch_arrows=true;
        let index=self.res.bag_row[p]+self.res.bag_scroll[p];let id=self.res.rows.get(index as usize).map_or(375,|r|r.item_id);
        if let Some(s)=&mut self.res.sprites{s.item_initialized(id);s.scroll_arrows_created();}
        self.project();self.res.schedule_bag_copy();
    }
    pub(super) fn field_move_item(&mut self,from:u16,to:u16){
        let pocket=["ITEMS","KEY_ITEMS","POKE_BALLS"][self.res.bag_pocket.min(2)as usize];
        let positions:Vec<_>=self.game.bag.slots.iter().enumerate().filter(|(_, (name,q))|*q>0&&self.game.items.get(name).and_then(|i|i.pocket.as_deref())==Some(pocket)).map(|(i,_)|i).collect();
        let mut values:Vec<_>=positions.iter().map(|i|self.game.bag.slots[*i].clone()).collect();
        if usize::from(from)>=values.len(){return;}let row=values.remove(from as usize);let index=usize::from(to).saturating_sub(usize::from(from<to)).min(values.len());values.insert(index,row);
        for (index,value) in positions.into_iter().zip(values){self.game.bag.slots[index]=value;}
        self.rebuild();
    }
}

impl Adapter<'_>{
    pub(super) fn field_message(&mut self,text:&str){
        let raw=text.chars().map(|c|if c=='\n'{254}else{firered_data::LatinFont::code_char(c).unwrap_or(0xac)as u8}).chain([255]).collect();
        self.print(raw);
    }
}
