use super::*;

/// POKéMON MART entry and transaction menus.
/// Prices come from the imported item table (decomp items.json); stock from
/// the map script's `pokemart` label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShopPhase { Entry, EntryFade, BuyInit, SellInit, List, BuyExitFade, ReturnMessage }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SellText { Quantity, Confirm, Receipt, Reject }

pub(crate) struct ShopMenu {
    pub(super) phase: ShopPhase,
    pub(super) caller: Option<ScriptEngine>,
    pub(super) field_task: Option<u8>,
    pub(super) video: shop_video::ShopVideo,
    pub(super) entry_cursor: usize,
    pub(super) return_message_started: bool,
    pub(super) returning: Option<Box<field_party_return::FieldReturn>>,
    pub(super) return_callback_pending: bool,
    pub(super) inventory: Option<Box<shop_inventory::ShopInventory>>,
    pub(super) sell_printer: Option<crate::mail_message::MailMessage>,
    pub(super) sell_text: Option<SellText>,
    pub(super) sell_windows: shop_sell_windows::SellWindows,
    pub(super) sell_money_open: bool,
    pub(super) buy_printer: Option<crate::mail_message::MailMessage>,
    pub(super) buy_text: Option<shop_buy::BuyText>,
    pub(super) buy_charge: Option<u32>,
    pub(super) buy_windows: shop_sell_windows::SellWindows,
    pub(super) mart_font: u8,
    pub(super) stock: Vec<String>,
    pub(super) history: firered_data::quest_log::shop::History,
    pub(super) map_section: Option<u8>,
    pub(super) cursor: usize,
    pub(super) scroll_top: usize,
    pub(super) buy_list: shop_buy_list::BuyList,
    pub(super) buy_viewport: Option<Box<shop_buy_viewport::BuyViewport>>,
    pub(super) message: String,
    pub(super) items: firered_data::ItemDb,
    /// SELL owns the native Bag/Pouch/TM callbacks; purchases keep the stock list.
    pub(super) sell: bool,
    /// `MART_TYPE_TMHM` (`GetMartTypeFromItemList`: every stock item sits in
    /// the TM CASE): the buy menu then uses `sShopBuyMenuWindowTemplatesTM` —
    /// five rows, a numbered move-name box instead of the item icon and the
    /// description in its own window.
    pub(super) tm_mart: bool,
    /// The buy/sell quantity dialogue with its confirm step
    /// (`Task_BuyHowManyDialogueInit` / `Task_SellMenu`): the item, how many,
    /// the stack size and whether the "Okay?" prompt is up.
    pub(super) prompt: Option<ShopPrompt>,
    /// A receipt ("Here you are!") is up and swallows the buttons until
    /// A/B takes the clerk back to the list
    /// (`Task_ReturnToItemListAfterItemPurchase`).
    pub(super) await_ack: bool,
    /// Frames since the menu opened — the scroll arrows' sine clock
    /// (`SpriteCallback_ScrollIndicatorArrow`).
    pub(super) frame: u32,
}

/// One mart quantity dialogue.
pub(super) struct ShopPrompt {
    pub(super) item: String,
    pub(super) qty: u16,
    pub(super) max: u16,
    /// The item's unit price.
    pub(super) price: u32,
    /// SELL side (the price is the half-value payout).
    pub(super) sell: bool,
    /// The "…Okay?" confirm step is up (YES/NO).
    pub(super) confirm: bool,
    pub(super) yes: bool,
    /// Frames since the amount dialogue opened (`BuyQuantityAddScrollIndicatorArrows`
    /// makes its own arrow pair, so its sine starts over).
    pub(super) frame: u32,
}

impl ShopMenu {
    #[cfg(test)]
    pub fn debug_stock(&self) -> &[String] {
        &self.stock
    }

    #[cfg(test)]
    pub fn debug_cursor(&self) -> usize {
        self.cursor
    }

    /// The list's visible window: the top row, how many rows fit and the
    /// bottom row's scroll offset (`BuyMenuAddScrollIndicatorArrows`'
    /// `(itemCount - itemsShowed) + 1`).
    pub(super) fn scroll_window(&self, list_len: usize) -> (usize, usize, usize) {
        // `BuyMenuBuildListMenuTemplate`'s v: five rows for a TM/HM mart, six
        // otherwise.
        let shop_rows = crate::studio_ui::shop_rows(self.tm_mart);
        let start = self.scroll_top;
        let items_showed = (list_len + 1).min(shop_rows);
        // `(itemCount - itemsShowed) + 1` in the ROM's signed arithmetic: a
        // list that already fits gets 0 (both arrows hidden).
        let fully_down = (list_len as i32 - items_showed as i32 + 1).max(0) as usize;
        (start, items_showed, fully_down)
    }

    #[cfg(test)]
    /// The list's scroll window as (top row, rows shown, last offset).
    pub fn debug_scroll(&self, list_len: usize) -> (usize, usize, usize) {
        self.scroll_window(list_len)
    }

    #[cfg(test)]
    /// The live amount dialogue as (item, how many, ceiling, sell side).
    pub fn debug_prompt(&self) -> Option<(String, u16, u16, bool)> {
        self.prompt
            .as_ref()
            .map(|p| (p.item.clone(), p.qty, p.max, p.sell))
    }
}

impl ShopMenu {
    pub(super) fn new(stock: Vec<String>, map: &str, mart_font: u8) -> Self {
        let items = firered_data::ItemDb::load();
        let tm_mart = stock.iter().any(|n| {
            items.get(n).and_then(|d| d.pocket.clone()).as_deref() == Some("TM_CASE")
        });
        Self {
            phase: ShopPhase::Entry,
            caller: None,
            field_task: None,
            video: Default::default(),
            entry_cursor: 0,
            return_message_started: false,
            returning: None,
            return_callback_pending: false,
            inventory: None,
            sell_printer: None,
            sell_text: None,
            sell_windows: Default::default(),
            sell_money_open: false,
            buy_printer: None,
            buy_text: None,
            buy_charge: None,
            buy_windows: Default::default(),
            mart_font,
            stock,
            history: Default::default(),
            map_section: firered_data::quest_log::native_map_section(map).and_then(|id| u8::try_from(id).ok()),
            cursor: 0,
            scroll_top: 0,
            buy_list: Default::default(),
            buy_viewport: None,
            // No greeting: the ROM's buy menu opens straight onto the first
            // item's description (`BuyMenuPrintItemDescriptionAndShowItemIcon`
            // runs as the list is built), and the message window belongs to the
            // flow's own lines only.
            message: String::new(),
            prompt: None,
            await_ack: false,
            frame: 0,
            items,
            sell: false,
            tm_mart,
        }
    }

    /// Returns false when the player leaves (B).
    pub(super) fn update(&mut self, input: &InputState, game: &mut FireRedGame) -> bool {
        self.frame = self.frame.wrapping_add(1);
        if self.video.loading_frame() {
            return true;
        }
        match self.phase {
            ShopPhase::Entry => {
                // Menu_ProcessInputNoWrapAround: NEW keys, A > B > UP > DOWN.
                // Holding a direction does not repeat; horizontal keys do nothing.
                if input.is_just_pressed(GbButton::A) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    if self.entry_cursor == 2 { self.record_session_exit(game); return false; }
                    self.sell = self.entry_cursor == 1;
                    // Task_HandleShopMenuBuy/Sell runs inside RunTasks; the
                    // same field callback still ends with UpdatePaletteFade.
                    self.video.begin(0,16);
                    self.phase = ShopPhase::EntryFade;
                } else if input.is_just_pressed(GbButton::B) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    self.record_session_exit(game);
                    return false;
                } else if input.is_just_pressed(GbButton::Up) {
                    if self.entry_cursor > 0 {
                        self.entry_cursor -= 1;
                        game.sfx.play(firered_data::sfx::SE_SELECT);
                    }
                } else if input.is_just_pressed(GbButton::Down) && self.entry_cursor < 2 {
                    self.entry_cursor += 1;
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                return true;
            }
            ShopPhase::EntryFade => {
                // Task_GoToBuyOrSellMenu observes the OLD active flag. It
                // installs CB2; the new loader starts on the next callback.
                if !self.video.active() {
                    self.phase=if self.sell {ShopPhase::SellInit}else{ShopPhase::BuyInit};
                    self.video.init_state=0;
                }
                return true;
            }
            ShopPhase::SellInit => {
                // CB2_GoToSellMenu -> GoToBagMenu; native Bag owns all later
                // loading/fade/exit callbacks, including its own exit fade.
                self.inventory=Some(Box::new(shop_inventory::ShopInventory::new(game)));
                self.phase=ShopPhase::List;
                return true;
            }
            ShopPhase::BuyInit => {
                match self.video.init_state {
                    0 => {
                        // CB2_InitBuyMenu: null VBlank, ResetPaletteFade,
                        // ResetTasks and allocate the native frame buffers.
                        self.video.fade=None;
                        game.native_field_tasks.reset();
                        game.reset_field_sprites();
                        self.buy_list=Default::default();
                        self.buy_windows=Default::default();
                        self.buy_list.prepare(self.tm_mart);
                        // BG setup and frame decompression cross the first
                        // VBlank with both display callbacks disabled.
                        self.video.load_vblanks = 1;
                    }
                    // FreeTempTileDataBuffersIfPossible completes. The shop
                    // viewport, text, and object graphics are built with the
                    // display still black until VBlankCB_BuyMenu publishes them.
                    1 => self.video.load_vblanks = self.buy_graphics_vblanks(),
                    _ => {
                        self.cursor=0;self.scroll_top=0;self.message.clear();
                        match shop_buy_viewport::BuyViewport::new(game) {
                            Ok(view)=>self.buy_viewport=Some(Box::new(view)),
                            Err(error)=>{game.note_script_gap(&error);self.return_to_entry();return true;}
                        }
                        self.queue_buy_windows(game);
                        self.video.begin(16,0);
                        self.phase=ShopPhase::List;
                        // InitBuyMenu does NOT run CB2_BuyMenu recursively.
                        return true;
                    }
                }
                self.video.init_state+=1;
                return true;
            }
            ShopPhase::BuyExitFade => {
                if !self.video.active() {
                    self.return_to_entry();
                    return true;
                }
                self.animate_buy_view(game);
                self.queue_buy_windows(game);
                self.video.tick();
                return true;
            }
            ShopPhase::ReturnMessage => {
                // CB2_ReturnToField only installs CB2_ReturnToFieldLocal.
                if self.return_callback_pending {self.return_callback_pending=false;return true;}
                if let Some(mut returning)=self.returning.take() {
                    let state = returning.state;
                    if !returning.step_shop(game,|game|self.start_return_message(game)) {
                        // ReturnToFieldLocal's ResumeMap and field tileset
                        // loading span four and five retail VBlanks.
                        if returning.state != state {
                            self.video.load_vblanks = super::field_party_return::FieldReturn::loader_hold(state, game.map.name());
                        }
                        self.returning=Some(returning);
                    }
                    return true;
                }
                if !self.return_message_started {
                    self.start_return_message(game);
                    return true;
                }
                unreachable!("shop return printer belongs to the shared field task");
            }
            ShopPhase::List => {}
        }
        if self.sell {
            let keep = self.update_sell(input, game);
            self.queue_sell_windows(game.money);
            return keep;
        }
        // Task_BuyMenu gates input on the old palette state; AnimateSprites
        // and UpdatePaletteFade still run during the fade's finishing tail.
        let keep = if self.video.selection_vblanks > 0 {
            self.video.selection_vblanks -= 1;
            if self.video.selection_vblanks > 0 {
                if self.video.selection_vblanks == 1 && self.video.selection_bg_before_oam {
                    self.queue_buy_background();
                }
                return true;
            }
            true
        } else if self.video.active() {
            true
        } else {
            let old_cursor = self.cursor;
            let old_top = self.scroll_top;
            let keep = self.update_buy(input, game);
            if self.cursor != old_cursor {
                let scrolled = self.scroll_top != old_top;
                self.video.selection_vblanks = self.buy_description_vblanks(scrolled);
                self.video.selection_bg_before_oam = !scrolled && self.video.selection_vblanks >= 5;
                return keep;
            }
            if self.video.selection_vblanks > 0 {
                self.queue_buy_windows(game);
                return keep;
            }
            keep
        };
        self.animate_buy_view(game);
        self.queue_buy_windows(game);
        self.video.tick();
        keep
    }

    fn animate_buy_view(&mut self,game:&mut FireRedGame) {
        if let Some(view)=&mut self.buy_viewport {
            if let Err(error)=view.update() {game.note_script_gap(&error);}
        }
    }
    pub(super) fn exit_buy(&mut self) {
        self.video.begin(0,16);
        self.phase=ShopPhase::BuyExitFade;
    }
    pub(super) fn buy_ready(&self)->bool {
        self.phase==ShopPhase::List&&!self.sell&&!self.video.active()&&self.video.selection_vblanks==0
    }

    pub(super) fn record_transaction(&mut self, kind: firered_data::quest_log::shop::Kind, item: &str, quantity: u16) {
        if let (Some(id),Some(data)) = (self.items.index_of(item),self.items.get(item)) {
            self.history.record(kind,id as u16,quantity,data.price);
        }
    }
    fn record_session_exit(&mut self, game: &mut FireRedGame) {
        let history = std::mem::take(&mut self.history);
        if let Some(section) = self.map_section {
            for (id,payload) in history.events(section) { game.record_quest_log_event(id,&payload); }
        } else if history.entries().iter().any(|e|e.kind!=0) {
            game.note_script_gap("shop_quest_log_unknown_map_section");
        }
    }

    /// DisplayItemMessageOnField: window0 belongs to the existing native
    /// field resource owner, not a detached Dialogue or menu window2.
    fn start_return_message(&mut self, game:&mut FireRedGame) {
        let ctx=firered_data::field_text_native::Context {player:vec![255],rival:vec![255],female:game.player_female,
            strings:[vec![255],vec![255],vec![255]]};
        let raw=firered_data::field_text_native::line("gText_AnythingElseICanHelp",&ctx).expect("original shop return string");
        game.native_item_message_load_std_frame();
        game.native_item_message_draw_and_print(raw,self.mart_font).expect("native shop field return message");
        game.native_item_message_copy_window().expect("native shop window0 COPYWIN_FULL");
        self.return_message_started=true;
        self.field_task=Some(game.native_field_tasks.pool.create(crate::field_tasks::Function::ShopReturnMessage,8));
    }

    pub(super) fn return_to_entry(&mut self) {
        self.buy_viewport = None;
        self.buy_list = Default::default();
        self.buy_windows = Default::default();
        self.buy_printer = None;
        self.buy_text = None;
        self.buy_charge = None;
        self.inventory = None;
        self.sell_printer = None;
        self.sell_text = None;
        self.phase = ShopPhase::ReturnMessage;
        self.message.clear();
        self.prompt = None;
        self.await_ack = false;
        self.return_message_started = false;
        self.returning=Some(Box::new(field_party_return::FieldReturn::new()));
        self.return_callback_pending=true;
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer, game: &FireRedGame) {
        if !matches!(self.phase,ShopPhase::List|ShopPhase::BuyExitFade) {
            if matches!(self.phase,ShopPhase::BuyInit|ShopPhase::SellInit) {fb.clear(Rgba::BLACK);}
            if matches!(self.phase,ShopPhase::Entry|ShopPhase::EntryFade) {
                use crate::script_menu_render::{draw_vertical_with_pitch, Row};
                let rows = ["BUY", "SELL", "SEE YA!"].map(|label|
                    Row { label, small_label: false, clear_to: 0, tail: "" });
                // sShopMenuWindowTemplate: tile(2,1), 12x6, pitch16.
                draw_vertical_with_pitch(fb, 16, 8, 96, 48, &rows, self.entry_cursor, 16);
            }
            return;
        }
        if self.sell {
            if let Some(inventory) = &self.inventory { inventory.draw(game, fb); }
            self.draw_sell(fb);
            return;
        }
        let (bg,obj)=self.video.visible;
        if let Some(view)=&self.buy_viewport {view.draw_faded(fb,(bg,obj));}
        shop_video::draw_layer(fb,bg,|fb|self.buy_list.draw_bg(fb,self));
        shop_video::draw_layer(fb,bg,|fb|self.buy_windows.draw_bg(fb));
        shop_video::draw_layer(fb,obj,|fb|self.buy_list.draw_obj(fb,self));
        shop_video::draw_layer(fb,obj,|fb|self.buy_windows.draw_obj(fb));
    }
}

/// Which counter of the Game Corner prize room a clerk runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PrizeKind {
    Mons,
    Tms,
    Items,
}

/// One row of a vertical `multichoice`: its label, the font that label prints
/// in (the coin counter's rows open with `{FONT_SMALL}`) and the `{CLEAR_TO}`
/// column plus `{FONT_SMALL}` tail the ROM's own string carries — e.g.
/// `gText_Abra_180Coins` = "ABRA{CLEAR_TO 0x55}{FONT_SMALL} 180 COINS".
pub(super) struct MultichoiceRow {
    pub(super) label: String,
    pub(super) small_label: bool,
    /// `{CLEAR_TO x}`, window-relative.
    pub(super) clear_to: i32,
    pub(super) tail: String,
}

impl MultichoiceRow {
    pub(super) fn new(label: &str, clear_to: i32, tail: &str) -> Self {
        Self {
            label: label.to_string(),
            small_label: false,
            clear_to,
            tail: tail.to_string(),
        }
    }

    /// The decomp's own row string, escapes and all — the script `multichoice`
    /// lists carry them verbatim ("ABRA{CLEAR_TO 0x55}{FONT_SMALL} 180 COINS",
    /// and the coin counter's "{FONT_SMALL} 50 COINS{CLEAR_TO 0x45}¥1,000").
    pub(super) fn from_text(text: &str) -> Self {
        let mut small_label = false;
        let mut rest = text;
        loop {
            if let Some(r) = rest.strip_prefix("{FONT_SMALL}") {
                small_label = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("{FONT_NORMAL}") {
                small_label = false;
                rest = r;
            } else {
                break;
            }
        }
        match rest.find("{CLEAR_TO ") {
            Some(at) => {
                let label = rest[..at].to_string();
                let after = &rest[at + "{CLEAR_TO ".len()..];
                let (value, after) = after.split_once('}').unwrap_or((after, ""));
                let clear_to = i32::from_str_radix(value.trim_start_matches("0x"), 16).unwrap_or(0);
                let tail = after.strip_prefix("{FONT_SMALL}").unwrap_or(after).to_string();
                Self { label, small_label, clear_to, tail }
            }
            None => Self { label: rest.to_string(), small_label, clear_to: 0, tail: String::new() },
        }
    }

    /// The row's printed width: the label (its `{CLEAR_TO}` column only ever
    /// pushes the pen *forward*) plus the tail.
    pub(super) fn width(&self) -> i32 {
        let mut w = 0;
        if self.small_label {
            for code in small_codes(&self.label) {
                w += firered_data::font::SmallFont::width(code) as i32;
            }
        } else {
            for code in firered_data::font::LatinFont::expand_codes(&self.label) {
                w += firered_data::font::LatinFont::width(code) as i32;
            }
        }
        let mut tail = 0;
        for code in small_codes(&self.tail) {
            tail += firered_data::font::SmallFont::width(code) as i32;
        }
        w.max(self.clear_to) + tail
    }
}

/// A vertical `multichoice` (`DrawVerticalMultichoiceMenu` +
/// `MultichoiceList_PrintItems(..., letterSpacing 0, lineSpacing 2)`): the
/// window is sized from the widest row, the rows sit at its (8, 2) on 14-px
/// steps and the ▶ rides the window's own x 0 (`Menu_InitCursor`'s left 0).
pub(super) struct MultichoiceMenu {
    /// `multichoice left, top, …` — the window's tile position.
    pub(super) left: i32,
    pub(super) top: i32,
    pub(super) rows: Vec<MultichoiceRow>,
    pub(super) cursor: usize,
    /// `multichoicegrid`'s items per row (`0` for the plain vertical list).
    pub(super) per_row: usize,
    /// A special may supply a fixed width in tiles and a row pitch in pixels.
    fixed_vertical: Option<(i32, i32)>,
}

impl MultichoiceMenu {
    pub(super) fn new(left: i32, top: i32, rows: Vec<MultichoiceRow>) -> Self {
        Self { left, top, rows, cursor: 0, per_row: 0, fixed_vertical: None }
    }

    /// `ScriptMenu_MultichoiceGrid`'s window (src/script_menu.c:915-942): the
    /// items sit in `per_row` columns, so the window is that many cells wide.
    pub(super) fn new_grid(left: i32, top: i32, rows: Vec<MultichoiceRow>, per_row: usize) -> Self {
        Self { left, top, rows, cursor: 0, per_row, fixed_vertical: None }
    }

    /// A grid cell's width in pixels: `GetMenuWidthFromList(list, count) + 1`
    /// tiles, where the helper is the widest item's tile width
    /// (src/script_menu.c:680-693) — the ROM's `width * 8` pitch.
    pub(super) fn cell_width(&self) -> i32 {
        let px = self.rows.iter().map(MultichoiceRow::width).max().unwrap_or(0);
        ((px + 7) / 8 + 1) * 8
    }

    /// `GetMCWindowHeight(count)`: 2 rows 4 tiles, 3 rows 6, … 8 rows 14.
    pub(super) fn height(&self) -> i32 {
        match self.rows.len() {
            0 => 1,
            1 => 2,
            2 => 4,
            3 => 6,
            4 => 7,
            5 => 9,
            6 => 11,
            7 => 13,
            8 => 14,
            // Eight visible rows plus bottom padding for scrolling custom menus.
            _ => 15,
        }
    }

    /// The content rect: `(width_px + 9) / 8 + 1` tiles wide. The script's
    /// left coordinate is clamped before CreateWindowFromRect adds one tile.
    pub(super) fn window(&self) -> (i32, i32, i32, i32) {
        if let Some((width, pitch)) = self.fixed_vertical {
            return ((self.left + 1) * 8, (self.top + 1) * 8, width * 8, self.rows.len() as i32 * pitch);
        }
        if self.per_row > 1 {
            // `CreateWindowFromRect(left, top, width * columnCount,
            // rowCount * 2)` with `rowCount = count / columnCount`.
            let cols = self.per_row as i32;
            let rows = (self.rows.len() as i32 + cols - 1) / cols;
            return (self.left * 8, self.top * 8, self.cell_width() * cols, rows * 2 * 8);
        }
        let width_px = self.rows.iter().map(MultichoiceRow::width).max().unwrap_or(0);
        let width = (width_px + 9) / 8 + 1;
        let mut left = self.left;
        if left + width > 28 {
            left = 28 - width;
        }
        ((left + 1) * 8, (self.top + 1) * 8, width * 8, self.height() * 8)
    }

    /// `MultichoiceGrid_MoveCursorIfValid` (src/menu.c:688-704): left/right
    /// inside the row and up/down inside the column, both **clamped** — the
    /// grid never wraps (unlike the list's `Task_MultichoiceMenu_HandleInput`).
    pub(super) fn move_grid(&mut self, dx: i32, dy: i32) {
        let cols = self.per_row as i32;
        let count = self.rows.len() as i32;
        if cols <= 0 || count == 0 {
            return;
        }
        let rows = (count + cols - 1) / cols;
        let mut pos = self.cursor as i32;
        let col = pos % cols;
        let row = pos / cols;
        if dx != 0 && col + dx >= 0 && col + dx < cols {
            pos += dx;
        }
        if dy != 0 && row + dy >= 0 && row + dy < rows {
            pos += cols * dy;
        }
        if (0..count).contains(&pos) {
            self.cursor = pos as usize;
        }
    }

    pub(super) fn up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub(super) fn down(&mut self) {
        if self.cursor + 1 < self.rows.len() {
            self.cursor += 1;
        }
    }

    /// One row's label (and its `{CLEAR_TO}` tail) at `label_x` / `y` — the
    /// list and the grid print the same way (`MultichoiceList_PrintItems` /
    /// `MultichoiceGrid_PrintItems`, src/menu.c:463-470 / :580-593).
    pub(super) fn draw_label(fb: &mut FrameBuffer, row: &MultichoiceRow, label_x: i32, y: i32) {
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        let label_w: i32 = if row.small_label {
            crate::battle::draw_text_small(fb, label_x, y, &row.label, ink, ink);
            small_codes(&row.label)
                .iter()
                .map(|c| firered_data::font::SmallFont::width(*c) as i32)
                .sum()
        } else {
            crate::battle::draw_text_shadow_ls(fb, label_x, y, &row.label, ink, ink, 0);
            firered_data::font::LatinFont::expand_codes(&row.label)
                .iter()
                .map(|c| firered_data::font::LatinFont::width(*c) as i32)
                .sum()
        };
        if !row.tail.is_empty() {
            // `EXT_CTRL_CODE_CLEAR_TO` is the pen's own x 8 plus the
            // escape's byte, and it only moves the pen forward.
            let tail_x = label_x + label_w.max(row.clear_to);
            crate::battle::draw_text_small(fb, tail_x, y, &row.tail, ink, ink);
        }
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        if self.per_row <= 1 {
            let (wx, wy, ww, wh) = self.window();
            let rows: Vec<_> = self.rows.iter().map(|row| crate::script_menu_render::Row {
                label: &row.label, small_label: row.small_label,
                clear_to: row.clear_to, tail: &row.tail,
            }).collect();
            if rows.len()>8 {
                let first=self.cursor.saturating_sub(7).min(rows.len()-8);
                crate::script_menu_render::draw_vertical(fb,wx,wy.clamp(8,32),ww,wh,&rows[first..first+8],self.cursor-first);
            } else {
                crate::script_menu_render::draw_vertical_with_pitch(fb, wx, wy, ww, wh, &rows,
                    self.cursor, self.fixed_vertical.map_or(14, |(_, pitch)| pitch));
            }
            return;
        }
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let (wx, wy, ww, wh) = self.window();
        crate::battle::draw_panel(fb, wx, wy, ww, wh, panel, border);
        if self.per_row > 1 {
            // `MultichoiceGrid_PrintItems` lays the items out at the cell pitch
            // (`itemWidth * j + width`, `itemHeight * i` with `itemHeight` 16
            // and a small vertical centring), and the cursor sits at
            // `(pos % cols) * itemWidth` / `(pos / cols) * itemHeight + 1`.
            let cols = self.per_row as i32;
            let cell = self.cell_width();
            for (i, row) in self.rows.iter().enumerate() {
                let cx = wx + (i as i32 % cols) * cell;
                let cy = wy + (i as i32 / cols) * 16;
                if i == self.cursor {
                    crate::battle::draw_cursor(fb, cx, cy + 1);
                }
                Self::draw_label(fb, row, cx + 8, cy + 2);
            }
            return;
        }
    }
}

/// The script's own `multichoice` (M575): the port's window above, driven by
/// `ScrCmd_multichoice`'s arguments. `Task_MultichoiceMenu_HandleInput`
/// (src/script_menu.c:781-810) adds the three things the hand-written counters
/// do by hand: the `ignoreBPress` flag, the `count > 3` cursor wrap, and the
/// `SCR_MENU_CANCEL` answer a B press hands back.
pub(crate) struct ScriptMultichoice {
    /// The original dynamic destination list uses the same input task.
    pub(super) seagallop_page: Option<u8>,
    /// Semantic identity supplied by the nurse's script, never inferred from text.
    pub(super) nurse_heal_id: Option<u64>,
    pub(super) pointer_answer: Option<u16>,
    pub(super) menu: MultichoiceMenu,
    /// `ignoreBPress`'s low bit: B is swallowed instead of cancelling.
    pub(super) ignore_b: bool,
    /// `count > 3` wraps the cursor at either end.
    pub(super) wrap: bool,
    pub(super) select_sounds: u8,
}

impl ScriptMultichoice {
    /// The window `multichoice left, top, MULTICHOICE_X, …` builds.
    pub(crate) fn new(items: &[String], left: i32, top: i32, ignore_b: bool) -> Self {
        let rows = items.iter().map(|t| MultichoiceRow::from_text(t)).collect();
        Self { menu: MultichoiceMenu::new(left, top, rows), ignore_b, wrap: items.len() > 3, select_sounds: 0, nurse_heal_id:None, pointer_answer:None, seagallop_page:None }
    }

    pub(super) fn new_seagallop(items: &[String], page: u8) -> Self {
        let mut menu = Self::new(items, 17, if page == 1 { 2 } else { 0 }, false);
        menu.menu.fixed_vertical = Some((11, 16));
        menu.seagallop_page = Some(page);
        menu
    }

    pub(super) fn new_pc(items: &[String], width: i32) -> Self {
        let mut menu = Self::new(items, 0, 0, false);
        menu.menu.fixed_vertical = Some((width, 16));
        menu
    }

    /// `multichoicegrid left, top, MULTICHOICE_X, per_row, ignoreB`
    /// (`ScrCmd_multichoicegrid`, src/scrcmd.c:1475-1490 →
    /// `ScriptMenu_MultichoiceGrid`): the same menu laid out in a grid. Its
    /// cursor clamps instead of wrapping, so `wrap` stays off.
    pub(crate) fn new_grid(
        items: &[String],
        left: i32,
        top: i32,
        ignore_b: bool,
        per_row: usize,
    ) -> Self {
        let rows = items.iter().map(|t| MultichoiceRow::from_text(t)).collect();
        Self {
            menu: MultichoiceMenu::new_grid(left, top, rows, per_row),
            ignore_b,
            wrap: false,
            select_sounds: 0,
            nurse_heal_id: None, pointer_answer: None,
            seagallop_page: None,
        }
    }

    /// `multichoicedefault`'s own extra: the cursor opens on `row`
    /// (`ScriptMenu_MultichoiceWithDefault` → `DrawVerticalMultichoiceMenu`'s
    /// `initPos`, src/script_menu.c:704-711 + :713-760).
    pub(crate) fn set_cursor(&mut self, row: u8) {
        self.menu.cursor = (row as usize).min(self.menu.rows.len().saturating_sub(1));
    }

    #[cfg(test)]
    pub(crate) fn window(&self) -> (i32, i32, i32, i32) {
        self.menu.window()
    }

    #[cfg(test)]
    pub(crate) fn rows(&self) -> Vec<&str> {
        self.menu.rows.iter().map(|r| r.label.as_str()).collect()
    }

    /// The `{CLEAR_TO}`/`{FONT_SMALL}` tail of each row — the price column the
    /// bike shop and the vending machines print to the right of their label.
    #[cfg(test)]
    pub(crate) fn row_tails(&self) -> Vec<&str> {
        self.menu.rows.iter().map(|r| r.tail.as_str()).collect()
    }

    #[cfg(test)]
    pub(crate) fn cursor(&self) -> usize {
        self.menu.cursor
    }

    /// Debug-server: the window's row count and cursor — what a harness needs
    /// to answer the menu (`debug_server_state`'s `mchoice`, M588).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn row_count(&self) -> usize {
        self.menu.rows.len()
    }

    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn row_cursor(&self) -> usize {
        self.menu.cursor
    }

    /// Debug-server: the rows' own labels (`MultichoiceRow::label`, the
    /// strings `assets/multichoice.json` carries). A harness that has to tell
    /// *which* list a script opened — the island harbours' Tri Pass menu swaps
    /// `MULTICHOICE_ISLAND_23` for `MULTICHOICE_SEAGALLOP_V23` when
    /// `VAR_MAP_SCENE_CINNABAR_ISLAND` reads 4 (`data/scripts/seagallop.inc:
    /// 3-13`), the two lists' only difference being the VERMILION row — needs
    /// the text, not the count (M1080).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn row_labels(&self) -> Vec<&str> {
        self.menu
            .rows
            .iter()
            .map(|r| {
                // The window draws `label` in two columns (the `{CLEAR_TO}`
                // half is the tail); the label alone is what the row *is*.
                r.label.trim_end().trim_start()
            })
            .collect()
    }

    /// One frame of input: `None` while the window stays up, `Some(answer)`
    /// once it closes — the row index, or `SCR_MENU_CANCEL` when B backed out.
    pub(crate) fn update(&mut self, pressed: &[GbButton]) -> Option<u16> {
        if cfg!(feature="click-navigation") {
            if let Some(answer)=self.pointer_answer.take() {return Some(answer);}
        } else {self.pointer_answer=None;}
        let has = |b: GbButton| pressed.contains(&b);
        if has(GbButton::A) {
            self.select_sounds = self.select_sounds.saturating_add(1);
            return Some(self.menu.cursor as u16);
        }
        if has(GbButton::B) {
            if self.ignore_b {
                return None; // swallowed: keep waiting
            }
            self.select_sounds = self.select_sounds.saturating_add(1);
            return Some(firered_data::multichoice::SCR_MENU_CANCEL);
        }
        if self.nurse_heal_id.is_some() && cfg!(feature="click-navigation")
            && (has(GbButton::Left)||has(GbButton::Right)) {
            self.menu.cursor=1-self.menu.cursor.min(1);self.select_sounds=self.select_sounds.saturating_add(1);return None;
        }
        if self.menu.per_row > 1 {
            // `Menu_ProcessInputGridLayout` (src/menu.c:753-791): the four
            // directions walk the grid, clamped at its edges.
            if has(GbButton::Down) {
                self.menu.move_grid(0, 1);
            } else if has(GbButton::Up) {
                self.menu.move_grid(0, -1);
            } else if has(GbButton::Right) {
                self.menu.move_grid(1, 0);
            } else if has(GbButton::Left) {
                self.menu.move_grid(-1, 0);
            }
            return None;
        }
        let last = self.menu.rows.len().saturating_sub(1);
        let previous = self.menu.cursor;
        if has(GbButton::Up) {
            self.menu.cursor = if self.menu.cursor == 0 && self.wrap { last } else { self.menu.cursor.saturating_sub(1) };
        } else if has(GbButton::Down) {
            self.menu.cursor = if self.menu.cursor >= last && self.wrap { 0 } else { (self.menu.cursor + 1).min(last) };
        }
        if (has(GbButton::Up) || has(GbButton::Down)) && (self.wrap || self.menu.cursor != previous) {
            self.select_sounds = self.select_sounds.saturating_add(1);
        }
        None
    }

    pub(crate) fn take_select_sounds(&mut self) -> u8 { std::mem::take(&mut self.select_sounds) }

    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        self.menu.draw(fb);
    }
}
