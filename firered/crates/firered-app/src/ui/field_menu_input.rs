//! Field menu input for single battles and field menus.

use super::*;

impl StartMenu {

    #[inline(never)]
    pub(crate) fn update_menu_input_with_catalog(
        &mut self, dex: &Pokedex, dex_entries: &firered_data::DexEntries,
        input: &InputState,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
        dex_seen: &[String],
        dex_caught: &[String],
        dex_got: bool,
        party_len: usize,
        party_held: &[bool],
        party: &[&firered_data::pokedex::Mon],
        registered: Option<&str>,
        can_ride: bool,
        sfx: &mut crate::sfx::SfxBus,
    ) -> bool {
        match self.state {
            MenuState::Root => {
                let style=crate::studio_ui::start_menu();
                let count=style.map_or_else(|| self.root_items().len(),|s|s.entries().count());
                let visible_rows=style.map_or(Self::ROOT_ROWS,|s|s.rows);
                self.cursor=self.cursor.min(count.saturating_sub(1));
                // `StartCB_HandleInput`: every cursor move and the A press
                // that opens a page play SE_SELECT (src/start_menu.c:410-432).
                // Menu_MoveCursor wraps in both directions (menu.c:306).
                let rows = count.max(1);
                if input.is_just_pressed(GbButton::Up) {
                    self.cursor = if style.is_some() { self.cursor.saturating_sub(1) } else { (self.cursor + rows - 1) % rows };
                    sfx.play(firered_data::sfx::SE_SELECT);
                }
                if input.is_just_pressed(GbButton::Down) {
                    self.cursor = if style.is_some() { (self.cursor + 1).min(rows - 1) } else { (self.cursor + 1) % rows };
                    sfx.play(firered_data::sfx::SE_SELECT);
                }
                // The full native list fits inside its window.
                let cur = self.cursor as usize;
                if cur < self.root_first {
                    self.root_first = cur;
                } else if cur >= self.root_first + visible_rows {
                    self.root_first = cur + 1 - visible_rows;
                }
                if input.is_just_pressed(GbButton::A) {
                    sfx.play(firered_data::sfx::SE_SELECT);
                    self.authored_root_cursor = self.cursor;
                    let action = style.and_then(|style| style.entries().nth(self.cursor)).map(|entry| entry.action_index()).unwrap_or_else(|| self.root_action_index());
                    match action {
                        0 => {
                            if dex_got {
                                // `CB2_OpenPokedexFromStartMenu`: same
                                // fade-out as the rest, then its own load and
                                // a no-op fade (M655).
                                // StartMenuPokedexSanityCheck uses the
                                // National seen count even before upgrading.
                                let flags = firered_data::pokedex_screen::DexFlags::from_names(dex_seen, dex_caught);
                                if flags.count(386, false) != 0 {
                                    self.pokedex_requested = true;
                                }
                            } else {
                                self.message = "No POKéDEX yet!".into();
                            }
                        }
                        1 => {
                            // Leaving the field fades the screen to black
                            // first (`StartMenu_FadeScreenIfLeavingOverworld`
                            // → `FadeScreen(FADE_TO_BLACK, 0)`,
                            // src/start_menu.c:444-455); the party page's own
                            // load and fade-in follow (M650).
                            self.fade = crate::game::PaletteFade::begin(0, 16);
                            self.fade_closing = false;
                            self.menu_entry = Some(MenuEntry::FadeOut(EntryPage::Party));
                            self.party_cursor = 0;
                            self.party_layout_cursor = crate::mailbox_party_input::Cursor::new();
                        }
                        2 => {
                            // The same fade-out gates the bag row
                            // (src/start_menu.c:449-455 leaves out only SAVE,
                            // EXIT and the safari retire): the bag's own
                            // loaders hold the black and
                            // `ShowBagOrBeginWin0OpenTask` fades the page up
                            // from it (src/item_menu.c:915-939, M651).
                            self.cursor = 0;
                            self.fade = crate::game::PaletteFade::begin(0, 16);
                            self.fade_closing = false;
                            self.menu_entry = Some(MenuEntry::FadeOut(EntryPage::Bag));
                        }
                        3 => {
                            // StartMenuPlayerCallback keeps the field callback
                            // until its palette fade is inactive, then installs
                            // CB2_InitTrainerCard. Game owns that handoff.
                            self.trainer_card_requested = true;
                        }
                        4 => {
                            self.pending = Some(MenuAction::Save);
                            return false;
                        }
                        7 => {
                            self.pending = Some(MenuAction::SafariRetire);
                            return false;
                        }
                        5 => {
                            // OPTION: the fade-out, its 34-frame load, then
                            // the screen's own fade-in (src/option_menu.c:369;
                            // docs/regression-m655).
                            self.cursor = 0;
                            self.opt_cursor = 0;
                            self.option_close = None;
                            self.fade = crate::game::PaletteFade::begin(0, 16);
                            self.fade_closing = false;
                            self.menu_entry =
                                Some(MenuEntry::FadeOut(EntryPage::Option));
                        }
                        // EXIT: the ROM has no LOAD entry (a loaded state is a
                        // harness affordance, not a start-menu row).
                        _ => return false,
                    }
                }
                if input.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::Start) {
                    return false;
                }
            }
            // Game's independent card callback owns input and returning to START.
            MenuState::Player => {}
            MenuState::Option => {
                self.update_option(input);
            }
            MenuState::Dex => {
                // The table of contents is the dex's entry (M658); only its
                // NUMERICAL MODE row has a page behind it in the port so far,
                // so A elsewhere does nothing (§ the notes' leftovers).
                if !self.dex_list {
                    // The list's own navigation: Up/Down walk the items and
                    // skip the headings (`ListMenu` never lands on a
                    // LIST_HEADER row), and CLOSE POKéDEX is LIST_CANCEL.
                    let step = |cursor: usize, back: bool| -> usize {
                        let mut i = cursor;
                        loop {
                            if back {
                                if i == 0 {
                                    return cursor;
                                }
                                i -= 1;
                            } else {
                                if i + 1 >= DEX_TOC_ROWS.len() {
                                    return cursor;
                                }
                                i += 1;
                            }
                            if DEX_TOC_ROWS[i].1 != LIST_HEADER {
                                return i;
                            }
                        }
                    };
                    if input.is_just_pressed(GbButton::Up) {
                        let next = step(self.cursor, true);
                        if next != self.cursor {
                            self.cursor = next;
                        }
                    }
                    if crate::game::joy_rept(GbButton::Down) {
                        let next = step(self.cursor, false);
                        if next != self.cursor {
                            self.cursor = next;
                        }
                    }
                    let item_id = DEX_TOC_ROWS
                        .get(self.cursor)
                        .map(|(_, id)| *id)
                        .unwrap_or(LIST_HEADER);
                    // The six rows with a list behind them: NUMERICAL MODE
                    // (9) and the four characteristic modes (10-13), each
                    // with its own order (`DexScreen_InitListMenuForOrdered
                    // List`, src/pokedex_screen.c:1401).
                    let order = match item_id {
                        9 => Some(firered_data::pokedex_orders::DexOrder::Numerical),
                        10 => Some(firered_data::pokedex_orders::DexOrder::AToZ),
                        11 => Some(firered_data::pokedex_orders::DexOrder::Type),
                        12 => Some(firered_data::pokedex_orders::DexOrder::Lightest),
                        13 => Some(firered_data::pokedex_orders::DexOrder::Smallest),
                        _ => None,
                    };
                    if input.is_just_pressed(GbButton::A) {
                        if let Some(order) = order {
                            self.dex_order = order;
                            self.dex_list = true;
                            self.cursor = 0;
                        } else if (0..9).contains(&item_id) {
                            // The nine habitat rows open their own page
                            // (`Task_DexScreen_CategorySubmenu`).
                            self.dex_category = item_id as usize;
                            self.dex_page = dex.habitats().unlocked_pages(self.dex_category,|sp|dex_seen.iter().any(|s|s==sp)).first().copied().unwrap_or(0);
                            self.dex_slot = 0;
                            self.state = MenuState::DexCategory;
                        }
                    }
                    if input.is_just_pressed(GbButton::A) && item_id == LIST_CANCEL {
                        self.return_to_root("POKéDEX");
                    }
                    if input.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::Start) {
                        self.return_to_root("POKéDEX");
                    }
                    return true;
                }
                if input.is_just_pressed(GbButton::B) {
                    self.dex_list = false;
                    self.cursor = 0;
                    return true;
                }
                // The list's own rows, by the open mode: NUMERICAL MODE's
                // whole Kanto dex (seen or not), or the four characteristic
                // orders' seen/caught picks (`DexOrder::species`).
                let rows = self.dex_order.species_with_catalog(dex_seen, dex_caught, dex, dex_entries);
                let n = rows.len();
                if n == 0 {
                    if input.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::Start) {
                        self.return_to_root("POKéDEX");
                    }
                } else {
                    if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
                        self.cursor -= 1;
                    }
                    if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < n {
                        self.cursor += 1;
                    }
                    let listed = rows.get(self.cursor).cloned().unwrap_or_default();
                    if input.is_just_pressed(GbButton::A)
                        && dex_seen.iter().any(|s| *s == listed)
                    {
                        self.detail_species = Some(listed.clone());
                        self.state = MenuState::DexDetail;
                    }
                    if input.is_just_pressed(GbButton::B)
                        || input.is_just_pressed(GbButton::Start)
                    {
                        self.return_to_root("POKéDEX");
                    }
                }
            }
            MenuState::DexDetail => {
                // The mon page's own controls (`Task_DexScreen_ShowMonPage`
                // state 5): UP/DOWN seek the previous/next *seen* species —
                // `DexScreen_TryScrollMonsVertical` walks the ordered list and
                // stops only on a species whose seen bit is set — B goes back
                // to the list, START plays the cry again
                // (`DexScreen_InputHandler_StartToCry`) and A opens the
                // habitat page (M669; the port has nothing behind it yet).
                let rows = self.dex_order.species_with_catalog(dex_seen, dex_caught, dex, dex_entries);
                let seen_at = |row: usize| -> bool {
                    rows.get(row)
                        .map(|sp| dex_seen.iter().any(|s| s == sp))
                        .unwrap_or(false)
                };
                let step = |row: usize, up: bool| -> usize {
                    let mut i = row;
                    loop {
                        if up {
                            if i == 0 {
                                return row;
                            }
                            i -= 1;
                        } else {
                            if i + 1 >= rows.len() {
                                return row;
                            }
                            i += 1;
                        }
                        if seen_at(i) {
                            return i;
                        }
                    }
                };
                let mut moved = false;
                if input.is_just_pressed(GbButton::Up) {
                    let next = step(self.cursor, true);
                    if next != self.cursor {
                        self.cursor = next;
                        moved = true;
                    }
                }
                if crate::game::joy_rept(GbButton::Down) {
                    let next = step(self.cursor, false);
                    if next != self.cursor {
                        self.cursor = next;
                        moved = true;
                    }
                }
                if moved {
                    self.detail_species = rows.get(self.cursor).cloned();
                }
                if input.is_just_pressed(GbButton::A) {
                    self.state = MenuState::DexArea;
                }
                if input.is_just_pressed(GbButton::B) {
                    self.state = MenuState::Dex;
                }
                if input.is_just_pressed(GbButton::Start) {
                    // `DexScreen_InputHandler_StartToCry`: START replays the
                    // species' own cry.
                    if let Some(sp) = self.detail_species.as_deref() {
                        sfx.cry(sp, firered_data::cries::CryMode::Normal, 0);
                    }
                }
            }
            MenuState::DexCategory if self.dex_registration.is_some() => {
                // The registration screen's own clock (`Task_DexScreen_
                // RegisterMonToPokedex`). Its beats run themselves: every
                // button is swallowed until the mon page is up (`case 11` is
                // the task's only input state), and then A or B — nothing else
                // — closes the whole screen (`case 2`'s `DoClosePokedex`), so
                // B does *not* back out to the table of contents here.
                let reg = self.dex_registration.as_mut().expect("just checked");
                reg.t = reg.t.saturating_add(1);
                let ready = reg.ready();
                let cry_at = reg.t == DexRegistration::CRY_AT;
                let species = reg.species.clone();
                if ready
                    && (input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B))
                {
                    self.dex_registration = None;
                    return false;
                }
                if cry_at {
                    // `case 10`'s tail, on the frame the box is cleared:
                    // `PlayCry_NormalNoDucking(dexSpecies, 0, CRY_VOLUME_RS,
                    // CRY_PRIORITY_NORMAL)`.
                    sfx.cry(&species, firered_data::cries::CryMode::Normal, 0);
                }
            }
            MenuState::DexCategory => {
                // `Task_DexScreen_CategorySubmenu`'s own keys: LEFT/RIGHT walk
                // the page's slots and, at either end, flip to the previous or
                // next *unlocked* page; A opens the slot's mon page (seen
                // species only); B backs out to the table of contents.
                let slots = dex.habitats().slots(
                    self.dex_category,
                    self.dex_page,
                    dex_seen,
                    dex_caught,
                );
                let n = slots.len();
                let pages = dex.habitats().unlocked_pages(
                    self.dex_category,
                    |sp| dex_seen.iter().any(|s| s == sp),
                );
                let mut flip: Option<bool> = None;
                if input.is_just_pressed(GbButton::Left) {
                    if self.dex_slot != 0 {
                        self.dex_slot -= 1;
                        sfx.play(firered_data::sfx::SE_SELECT);
                    } else {
                        flip = Some(true);
                    }
                }
                if input.is_just_pressed(GbButton::Right) {
                    if self.dex_slot + 1 < n {
                        self.dex_slot += 1;
                        sfx.play(firered_data::sfx::SE_SELECT);
                    } else {
                        flip = Some(false);
                    }
                }
                // (The ROM's L/R shoulder flips go through
                // `DexScreen_InputHandler_GetShoulderInput`; the port's input
                // model carries the GBA's eight buttons only, so they are not
                // wired here.)
                let mut flip_started = false;
                if let Some(back) = flip {
                    if let Some(at) = pages.iter().position(|p| *p == self.dex_page) {
                        let next = if back {
                            at.checked_sub(1)
                        } else {
                            Some(at + 1).filter(|i| *i < pages.len())
                        };
                        if let Some(next) = next {
                            // M672: the flip runs as its own animation; the
                            // page index moves now (the left flip's columns
                            // carry the new page, the right one's the old —
                            // `DexFlip::old` keeps that straight).
                            self.dex_flip = Some(DexFlip {
                                left: back,
                                phase: 0,
                                mask: Some(if back { 0 } else { 9 }),
                                fade: 0,
                                old: self.dex_page,
                                hold: 0,
                                tick: 0,
                            });
                            self.dex_page = pages[next];
                            self.dex_slot = 0;
                            flip_started = true;
                            sfx.play(firered_data::sfx::SE_SELECT);
                        }
                    }
                }
                // The press frame starts the flip; its own timers begin the
                // frame after (the ROM's task enters the flip from its next
                // state).
                if flip_started {
                    return true;
                }
                if let Some(mut f) = self.dex_flip {
                    match (f.left, f.phase, f.mask) {
                        // Left: the sixteen-frame fade-out (`case 2`).
                        (true, 0, _) => {
                            f.fade += 1;
                            if f.fade >= 16 {
                                f.phase = 1;
                                f.mask = Some(0);
                            }
                        }
                        // Right: `case 6/7`, the columns over the page being
                        // left — rows 9 down to 1, then the ROM's own
                        // `effect(data[0])` frame (data[0] is 7 there) with
                        // the fade jumping straight to 16.
                        (false, 0, Some(row)) => {
                            if row > 2 {
                                f.mask = Some(row - 1);
                            } else {
                                // `case 7`'s else: the glitch row, the fade
                                // straight to its target and `case 8`'s
                                // frozen draw.
                                f.mask = Some(7);
                                f.fade = 16;
                                // The reference trace holds the target from
                                // the jump's own frame to the ramp's first
                                // one: sixteen frames.
                                f.hold = 16;
                                f.phase = 2;
                            }
                        }
                        // Left: `case 5`'s own reveal, rows 0 up to 9 (the
                        // fade was reset at `case 4`).
                        (true, 1, Some(row)) => {
                            if row == 9 {
                                self.dex_flip = None;
                                return true;
                            }
                            f.mask = Some(row + 1);
                        }
                        // Right: `case 9`'s fade back in over the new page
                        // (`case 8` drew it under the frozen fade).
                        (false, 2, _) => {
                            f.mask = None;
                            if f.hold > 0 {
                                f.hold -= 1;
                            } else {
                                // The reference frames' ramp: two frames a
                                // step, 16 -> 0 in eight of them.
                                f.tick ^= 1;
                                if f.tick == 1 {
                                    f.fade = f.fade.saturating_sub(2);
                                    if f.fade == 0 {
                                        self.dex_flip = None;
                                        return true;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                    self.dex_flip = Some(f);
                    return true;
                }
                if input.is_just_pressed(GbButton::A) {
                    if let Some((species, _)) = slots.get(self.dex_slot) {
                        if dex_seen.iter().any(|s| s == species) {
                            self.detail_species = Some(species.clone());
                            self.state = MenuState::DexDetail;
                        }
                    }
                }
                if input.is_just_pressed(GbButton::B) {
                    // Back to the table of contents, its ▶ on the habitat row
                    // the page was opened from (`DEX_TOC_ROWS`' habitat block
                    // starts at index 3).
                    self.state = MenuState::Dex;
                    self.cursor = 3 + self.dex_category;
                }
                if input.is_just_pressed(GbButton::Start) {
                    if let Some((species, _)) = slots.get(self.dex_slot) {
                        sfx.cry(species, firered_data::cries::CryMode::Normal, 0);
                    }
                }
            }
            MenuState::DexArea => {
                // `gText_CancelPreviousData`: both A and B hand back to the
                // mon page (`Task_DexScreen_ShowMonPage`'s state 9), and
                // START is the same cry replay.
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    self.state = MenuState::DexDetail;
                }
                if input.is_just_pressed(GbButton::Start) {
                    if let Some(sp) = self.detail_species.as_deref() {
                        sfx.cry(sp, firered_data::cries::CryMode::Normal, 0);
                    }
                }
            }

            MenuState::Bag if self.bag_menu.is_some() => {
                // The A menu (`OpenContextMenu`) owns the input while it is up:
                // its own rows, then the toss chain behind TOSS.
                let list = Self::pocket_items(bag, items, self.bag_pocket);
                let slot = Self::real_slot_index(
                    bag,
                    items,
                    self.bag_pocket,
                    self.cursor.min(list.len().saturating_sub(1)),
                );
                let count = bag.slots.get(slot).map(|(_, c)| *c).unwrap_or(0);
                let mut menu = self.bag_menu.take().unwrap();
                let (keep, request) = menu.update(input, count, slot, sfx);
                self.bag_menu = if keep { Some(menu) } else { None };
                if request.is_some() {
                    self.request = request;
                }
                return true;
            }
            MenuState::Bag => {
                // The screen's own fade owns the first and last frames
                // (`BeginNormalPaletteFade(PALETTES_ALL, 0/-2, 16/0, …)`).
                self.fade.tick();
                if self.fade_closing {
                    if !self.fade.active {
                        self.fade_closing = false;
                        self.return_to_root("BAG");
                    }
                    return true;
                }
                if self.fade.active {
                    return true;
                }
                // L/R flips the pocket tab (decomp bag cursor at
                // gSaveBlock1Ptr->bagPocket); the in-list cursor resets.
                if input.is_just_pressed(GbButton::Left) || input.is_just_pressed(GbButton::Right) {
                    let d = if input.is_just_pressed(GbButton::Right) { 1 } else { 4 };
                    self.bag_pocket = (self.bag_pocket + d) % Self::POCKETS.len();
                    self.cursor = 0;
                    self.bag_first = 0;
                    // `GetLRKeysPressed`: the pocket flip's own cue
                    // (src/item_menu.c:1130-1143, SE_BAG_POCKET).
                    sfx.play(firered_data::sfx::SE_BAG_POCKET);
                }
                let list = Self::pocket_items(bag, items, self.bag_pocket);
                // The rows walk on `ListMenu_ProcessInput`'s `JOY_REPT`
                // (src/menu.c:410-421), so a held D-pad scrolls the pocket.
                if list.is_empty() {
                    self.message = "No items here...".into();
                } else if crate::game::joy_rept(GbButton::Up) && self.cursor > 0 {
                    self.cursor -= 1;
                    // `BagListMenuMoveCursorFunc` (src/item_menu.c:678-683):
                    // the list's own cue is SE_BAG_CURSOR, not SE_SELECT.
                    sfx.play(firered_data::sfx::SE_BAG_CURSOR);
                } else if crate::game::joy_rept(GbButton::Down) && self.cursor < list.len() {
                    // The list carries the pocket's items and the past-the-end
                    // CANCEL row (`INDEX_CANCEL`), so the cursor goes one row
                    // further than the items do.
                    self.cursor += 1;
                    sfx.play(firered_data::sfx::SE_BAG_CURSOR);
                }
                if input.is_just_pressed(GbButton::A) {
                    // ListMenu's A: SE_SELECT on the CANCEL row
                    // (src/item_menu.c:1074-1080) and on an item, where it
                    // opens the A menu (`OpenContextMenu`,
                    // src/item_menu.c:1082-1086) whose USE runs the item's own
                    // use.
                    sfx.play(firered_data::sfx::SE_SELECT);
                    // A on the CANCEL row leaves the bag (the ROM's
                    // INDEX_CANCEL branch).
                    if self.cursor >= list.len() {
                        // A on CANCEL and B share the native close callback
                        // (item_menu.c:1074-1090), including the closing fade.
                        self.fade = crate::game::PaletteFade::begin_with_delay(0, 16, -2);
                        self.fade_closing = true;
                        return true;
                    }
                    let real =
                        Self::real_slot_index(bag, items, self.bag_pocket, self.cursor);
                    let is_registered = matches!(
                        bag.slots.get(real),
                        Some((n, _)) if Some(n.as_str()) == registered
                    );
                    let item_name = bag
                        .slots
                        .get(real)
                        .map(|(n, _)| n.clone())
                        .unwrap_or_default();
                    self.bag_menu = Some(BagMenu {
                        rows: BagMenu::rows_for(
                            self.bag_pocket,
                            is_registered,
                            &item_name,
                            can_ride,
                        ),
                        cursor: 0,
                        toss: None,
                    });
                }
                if self.cursor < self.bag_first {
                    self.bag_first = self.cursor;
                } else if self.cursor >= self.bag_first + Self::BAG_ROWS {
                    self.bag_first = self.cursor + 1 - Self::BAG_ROWS;
                }
                if input.is_just_pressed(GbButton::B)
                    || input.is_just_pressed(GbButton::Start)
                {
                    // `LIST_CANCEL` (src/item_menu.c:1074-1080), then
                    // `FadeOutOfBagMenu`: `(PALETTES_ALL, -2, 0, 16,
                    // RGB_BLACK)` (:510) — twice the speed of the fade in.
                    sfx.play(firered_data::sfx::SE_SELECT);
                    self.fade = crate::game::PaletteFade::begin_with_delay(0, 16, -2);
                    self.fade_closing = true;
                }
            }
            MenuState::Party => {
                // `ExitPartyMenu`'s own fade (`BeginNormalPaletteFade(
                // PALETTES_ALL, -2, 0, 16, RGB_BLACK)`, src/party_menu.c:611)
                // owns the last frames: the page stays up, dimming, and only
                // hands back to the START menu once it lands. The *entry* fade
                // (`ShowPartyMenu`, :597) waits for that screen's own
                // frame-by-frame load to be modelled (docs/regression-m643).
                self.fade.tick();
                if self.fade_closing {
                    if !self.fade.active {
                        self.fade_closing = false;
                        match self.after_fade.take() {
                            Some(AfterFade::MailboxReturn) => {
                                self.pending = Some(MenuAction::MailboxReturn);
                                return false;
                            }
                            // `CursorCB_FieldMove`'s FLY arm hands over after
                            // the fade: `Task_ClosePartyMenuAndSetCB2` →
                            // `CB2_OpenFlyMap` (src/party_menu.c:3969-3972,
                            // :1088-1106).
                            Some(AfterFade::FlyMap(current)) => {
                                self.open_fly_map_from_party(current)
                            }
                            // SURF / WATERFALL: the page folds away and the
                            // field's own effect takes the frame
                            // (`gPartyMenu.exitCallback = CB2_ReturnToField` —
                            // the effect's `FieldEffectStart` runs on the
                            // field, with the page gone).
                            Some(AfterFade::Surf) => {
                                self.pending = Some(MenuAction::SurfEffect);
                                return false;
                            }
                            Some(AfterFade::DottedHoleCut) => {
                                self.pending = Some(MenuAction::DottedHoleCutEffect);
                                return false;
                            }
                            Some(AfterFade::CutGrass) => {
                                self.pending = Some(MenuAction::CutGrassEffect);
                                return false;
                            }
                            Some(AfterFade::Waterfall) => {
                                self.pending = Some(MenuAction::WaterfallEffect);
                                return false;
                            }
                            None => {
                                self.return_to_root("POKéMON");
                            },
                        }
                    }
                    return true;
                }
                // A refusal the field-move row printed waits for A or B, and
                // either of them hands the page its own "Choose a POKéMON."
                // line back (`Task_CancelAfterAorBPress` → `CursorCB_Cancel1`
                // → `Task_DisplayChooseMonMessageAndReturnToCursor`,
                // src/party_menu.c:3985-3989 / :1240-1246). The action window
                // is already gone by then: `CursorCB_FieldMove` removes both
                // its windows before it prints.
                if self.party_msg_ack {
                    if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                        self.party_msg_ack = false;
                        self.message.clear();
                    }
                    return true;
                }
                // GIVE_ITEM and GIVE_MAILBOX_MAIL share the original Single
                // cursor, Egg check and selectable CANCEL slot. Other script
                // pickers retain their own input contract.
                if let Some(kind @ (PartyPick::MailboxGive(_)
                    | PartyPick::BagGive(..) | PartyPick::BerryGive(..))) = self.party_pick.clone() {
                    use crate::mailbox_party_input::{Action, lr_from_repeat};
                    self.party_layout_cursor.slot = self.party_cursor as u8;
                    let repeated = crate::game::repeated_keys();
                    let egg = party.get(self.party_cursor).is_some_and(|mon| mon.is_egg);
                    if let Ok(outcome) = self.party_layout_cursor.step(
                        party_len as u8, input.pressed_mask(), repeated,
                        lr_from_repeat(self.button_mode, repeated), egg,
                    ) {
                        self.party_cursor = usize::from(self.party_layout_cursor.slot);
                        if let Some(sound) = outcome.sound { sfx.play(sound); }
                        match outcome.action {
                            Action::Choose(slot) => {
                                self.party_pick = None;
                                self.request = Some(MenuAction::PartyPickChosen(kind, slot as usize));
                            }
                            Action::Cancel => {
                                self.party_pick = None;
                                self.request = Some(MenuAction::PartyPickChosen(kind, usize::MAX));
                            }
                            Action::Move { .. } | Action::Ignored => {}
                        }
                    }
                    return true;
                }
                // A script's "which POKéMON?" step (`ChoosePartyMon`): A
                // hands the cursor's mon to the script, B backs out. The
                // purpose stays put until the answer does (`PartyPick` is no
                // longer Copy, so it is cloned rather than taken).
                if let Some(kind) = self.party_pick.clone() {
                    if input.is_just_pressed(GbButton::B)
                        || input.is_just_pressed(GbButton::Start)
                    {
                        self.party_pick = None;
                        self.request = Some(MenuAction::PartyPickChosen(kind, usize::MAX));
                        return true;
                    }
                    let last = party_len.saturating_sub(1);
                    if input.is_just_pressed(GbButton::Up) && self.party_cursor > 0 {
                        self.party_cursor -= 1;
                    }
                    if input.is_just_pressed(GbButton::Down) && self.party_cursor < last {
                        self.party_cursor += 1;
                    }
                    if input.is_just_pressed(GbButton::A) {
                        self.party_pick = None;
                        self.request =
                            Some(MenuAction::PartyPickChosen(kind, self.party_cursor));
                    }
                    return true;
                }
                // A bag item is waiting for a target: A uses it on the
                // cursor mon, B cancels back to the bag.
                if let Some(slot) = self.target_bag_slot {
                    if input.is_just_pressed(GbButton::B)
                        || input.is_just_pressed(GbButton::Start)
                    {
                        self.target_bag_slot = None;
                        self.state = MenuState::Bag;
                        return true;
                    }
                    let last = party_len.saturating_sub(1);
                    if input.is_just_pressed(GbButton::Up) && self.party_cursor > 0 {
                        self.party_cursor -= 1;
                    }
                    if input.is_just_pressed(GbButton::Down) && self.party_cursor < last {
                        self.party_cursor += 1;
                    }
                    if input.is_just_pressed(GbButton::A) {
                        self.request = Some(MenuAction::BagUseOn(slot, self.party_cursor));
                        self.target_bag_slot = None;
                    }
                    return true;
                }
                // Ordinary field Party uses the same original Single-layout
                // routing as GIVE, with Egg selection allowed. START is ignored;
                // A on physical slot7 is Cancel. Keep sprite selection unchanged
                // while B closes from a mon: HandleChooseMonCancel does not call
                // AnimatePartySlot before the close fade.
                use crate::mailbox_party_input::{Action, lr_from_repeat};
                if let Some(slide) = self.party_slide.as_mut() {
                    if !slide.tick() {
                        self.party_slide = None;
                    }
                    return true;
                }
                if party_len == 0 {
                    if input.is_just_pressed(GbButton::B) { self.close_party(); }
                    return true;
                }
                let old_slot = self.party_cursor;
                self.party_layout_cursor.slot = old_slot as u8;
                let repeated = crate::game::repeated_keys();
                if let Ok(outcome) = self.party_layout_cursor.step(
                    party_len as u8, input.pressed_mask(), repeated,
                    lr_from_repeat(self.button_mode, repeated), false,
                ) {
                    if let Some(sound) = outcome.sound { sfx.play(sound); }
                    match outcome.action {
                        Action::Move { to, .. } => self.party_cursor = usize::from(to),
                        Action::Cancel => {
                            if let Some(from) = self.party_grab.take() {
                                self.party_cursor = from;
                                self.party_layout_cursor.slot = from as u8;
                            } else { self.close_party(); }
                        }
                        Action::Choose(slot) => {
                            self.party_cursor = usize::from(slot);
                            match self.party_grab {
                                None => { self.sub_cursor = 0; self.state = MenuState::MonMenu; }
                                Some(from) => {
                                    let to = self.party_cursor;
                                    self.party_grab = None;
                                    if from != to {
                                        if let (Some(&pf), Some(&pt)) = (party.get(from), party.get(to)) {
                                            self.party_slide = Some(super::field_menu::PartySlide::new(from, to, pf.clone(), pt.clone()));
                                        }
                                        self.request = Some(MenuAction::PartyMove(from, to));
                                        self.party_cursor = from;
                                        self.party_layout_cursor.slot = from as u8;
                                        self.message.clear();
                                        return true;
                                    }
                                }
                            }
                        }
                        Action::Ignored => {}
                    }
                }
            }
            MenuState::MonMenu => {
                // The window's own rows (rebuilt each frame, like the ROM's
                // SetPartyMonSelectionActions).
                let rows = self.field_party_actions(party);
                let last = rows.len().saturating_sub(1);
                // Menu_ProcessInput{NoWrapAround,}_other tests A before B,
                // then requires the d-pad mask to be exactly UP or DOWN.
                // Small static menus clamp; longer field menus wrap.
                let confirm = input.is_just_pressed(GbButton::A);
                if !confirm && input.is_just_pressed(GbButton::B) {
                    self.state = MenuState::Party;
                    // Task_HandleSelectionMenuInput calls PlaySE before
                    // dispatching CANCEL; CursorCB_Cancel1 calls it again.
                    sfx.play(firered_data::sfx::SE_SELECT);
                    sfx.play(firered_data::sfx::SE_SELECT);
                    return true;
                }
                if !confirm {
                    let directions = [GbButton::Up, GbButton::Down, GbButton::Left, GbButton::Right]
                        .into_iter().filter(|&key| input.is_just_pressed(key)).collect::<Vec<_>>();
                    let old = self.sub_cursor;
                    match directions.as_slice() {
                        [GbButton::Up] if old > 0 => self.sub_cursor -= 1,
                        [GbButton::Down] if old < last => self.sub_cursor += 1,
                        [GbButton::Up] if rows.len() > 3 => self.sub_cursor = last,
                        [GbButton::Down] if rows.len() > 3 => self.sub_cursor = 0,
                        _ => {},
                    }
                    if self.sub_cursor != old { sfx.play(firered_data::sfx::SE_SELECT); }
                }
                if confirm {
                    // Every `CursorCB_*` in src/party_menu.c starts with
                    // PlaySE(SE_SELECT) (e.g. CursorCB_Summary, line 3097).
                    sfx.play(firered_data::sfx::SE_SELECT);
                    match rows.get(self.sub_cursor).map(|(_, kind)| *kind) {
                        Some(PartyAction::Summary) => {
                            // CursorCB_Summary -> Task_ClosePartyMenu. Begin
                            // updates BG inline; CB2_UpdatePartyMenu then OBJ.
                            let mut fade = crate::fade::PaletteFade::begin(
                                -2, 0, 16, crate::fade::FadeColor::Black, false);
                            fade.tick();
                            self.summary_palette_fade = Some(fade);
                            self.field_summary_flow = Some(FieldSummaryFlow::PartyOut);
                        }
                        Some(PartyAction::FieldMove) => {
                            // `CursorCB_FieldMove` (src/party_menu.c:3905): the
                            // row's own move name and the member whose page it
                            // came from go to the field, which owns the badge
                            // gate and the move's own setup. A refusal comes
                            // back as this window's message; a move that runs
                            // closes the page.
                            let name = rows
                                .get(self.sub_cursor)
                                .map(|(label, _)| label.clone())
                                .unwrap_or_default();
                            self.request = Some(MenuAction::FieldMove(name, self.party_cursor));
                        }
                        Some(PartyAction::Switch) => {
                            // SWITCH: resume the grab/reorder flow.
                            self.state = MenuState::Party;
                            self.party_grab = Some(self.party_cursor);
                        }
                        Some(PartyAction::Mail) => {
                            // MAIL: the mail's own window (READ / TAKE /
                            // CANCEL) opens beside the page (`CursorCB_Mail`).
                            self.state = MenuState::MailMenu { row: 0 };
                        }
                        Some(PartyAction::Item) => {
                            self.state = MenuState::ItemMenu { row: 0 };
                        }
                        _ => self.state = MenuState::Party,
                    }
                }
            }
            MenuState::TownMap => {
                if let Some(map) = self.native_fly_map.as_mut() {
                    match map.tick(input, sfx) {
                        Some(crate::fly_map::Exit::Fly(id)) => {
                            self.request = Some(MenuAction::FlyTo(id));
                        }
                        Some(crate::fly_map::Exit::Field) => return false,
                        Some(crate::fly_map::Exit::Bag) => {
                            self.native_fly_map = None;
                            self.state = MenuState::Bag;
                        }
                        Some(crate::fly_map::Exit::Party) => {
                            self.native_fly_map = None;
                            self.fly_map_from_party = false;
                            self.state = MenuState::Party;
                            self.message.clear();
                            self.fade = crate::game::PaletteFade::begin(16, 0);
                            self.fade_closing = false;
                        }
                        None => (),
                    }
                    return true;
                }
                // The map's own fade-in from black (`Task_FlyMap`'s first
                // states, src/region_map.c:3879-3905).
                self.fade.tick();
                let fly_list: Vec<&'static str> =
                    self.fly_destinations().iter().map(|s| s.id).collect();
                self.fly_cursor = self.fly_cursor.min(fly_list.len().saturating_sub(1));
                if input.is_just_pressed(GbButton::B)
                    || input.is_just_pressed(GbButton::Start)
                {
                    // `FreeFlyMap` without a destination: `CB2_OpenFlyMap`'s
                    // own way back is the party page it was opened from
                    // (`CB2_ReturnToPartyMenuFromFlyMap` re-inits it with the
                    // cursor kept and `PARTY_MSG_CHOOSE_MON`); the TOWN MAP
                    // item's page goes back to the START menu it came from.
                    self.state = if std::mem::take(&mut self.fly_map_from_party) {
                        MenuState::Party
                    } else {
                        MenuState::Root
                    };
                    return true;
                }
                if !self.fly_map_from_party { return true; }
                if input.is_just_pressed(GbButton::Up) && self.fly_cursor > 0 {
                    self.fly_cursor -= 1;
                }
                if input.is_just_pressed(GbButton::Down) && self.fly_cursor + 1 < fly_list.len()
                {
                    self.fly_cursor += 1;
                }
                if input.is_just_pressed(GbButton::A) {
                    if let Some(&id) = fly_list.get(self.fly_cursor) {
                        self.request = Some(MenuAction::FlyTo(id));
                    }
                }
            }
            MenuState::MoveChoice => {
                if !self.move_choice_list.is_empty() {
                    let result = crate::learn_move::list::input(
                        &mut self.move_choice_position,
                        self.move_choice_list.len(),
                        input.pressed_mask(),
                        crate::game::repeated_keys(),
                    );
                    self.sub_cursor = usize::from(
                        self.move_choice_position.scroll + self.move_choice_position.row,
                    );
                    if result.moved || result.choice.is_some() {
                        sfx.play(firered_data::sfx::SE_SELECT);
                    }
                    if let Some(choice) = result.choice {
                        self.request = match choice {
                            crate::learn_move::list::Choice::Move(row) => self.move_choice_mon
                                .map(|mon| MenuAction::MoveChosen(mon, row)),
                            crate::learn_move::list::Choice::GiveUp => {
                                // The caller retains its cursor even when B
                                // asks the same question as the CANCEL row.
                                self.move_choice_mon.map(|mon| {
                                    MenuAction::MoveChosen(mon, self.move_choice_list.len())
                                })
                            }
                        };
                    }
                    return true;
                }
                // Move chooser (FieldUseFunc_Ether / GetMoveSlotToReplace):
                // pick a slot of the targeted member; B cancels back to the
                // bag without consuming anything.
                if input.is_just_pressed(GbButton::B)
                    || input.is_just_pressed(GbButton::Start)
                {
                    // The flow that opened the chooser decides where backing
                    // out lands (the bag for an Ether, the party page for
                    // the MOVE MANIAC).
                    self.request = Some(MenuAction::MoveChoiceCancelled);
                    return true;
                }
                // The item chooser walks four slots; finish_move_choice
                // guards empty picks. party_len is not the moveset length.
                let _ = party_len;
                let rows = 4;
                if input.is_just_pressed(GbButton::Up) && self.sub_cursor > 0 {
                    self.sub_cursor -= 1;
                }
                if input.is_just_pressed(GbButton::Down) && self.sub_cursor + 1 < rows {
                    self.sub_cursor += 1;
                }
                if input.is_just_pressed(GbButton::A) {
                    // Keep move_ctx alive: the game side reads it to route
                    // the confirmed slot (it clears the ctx after use).
                    let target = self
                        .move_ctx
                        .as_ref()
                        .map(|(_, mon)| *mon);
                    if let Some(mon) = target {
                        self.request = Some(MenuAction::MoveChosen(mon, self.sub_cursor));
                    }
                }
            }
            MenuState::Fame => {
                if input.is_just_pressed(GbButton::B)
                    || input.is_just_pressed(GbButton::Start)
                {
                    self.state = MenuState::Root;
                    self.fame_page = 0;
                    return true;
                }
                if input.is_just_pressed(GbButton::Up) && self.fame_cursor > 0 {
                    self.fame_cursor -= 1;
                }
                if input.is_just_pressed(GbButton::Down) && self.fame_cursor + 1 < 16 {
                    self.fame_cursor += 1;
                }
            }
            MenuState::Summary => {
                if self.move_select.is_some() || self.summary_selection_return.is_some() {
                    self.update_summary_selection_with_catalog(dex, input, party, sfx);
                } else { self.update_normal_summary_with_catalog(dex, input, party, sfx); }
            }
            MenuState::ItemMenu { row } | MenuState::MailMenu { row } => {
                let mail=matches!(self.state,MenuState::MailMenu { .. });
                // Native three-row selection uses A, B, then exact repeated
                // DPAD masks. Diagonals never move; endpoints do not wrap.
                if input.is_just_pressed(GbButton::A) {
                    match row {
                        0 => {
                            if mail { sfx.play(firered_data::sfx::SE_SELECT);self.request=Some(MenuAction::ReadMail(self.party_cursor)); }
                            else {self.request=Some(MenuAction::PartyOpenBag(self.party_cursor));}
                        }
                        1 => {self.request=Some(MenuAction::PartyTakeItem(self.party_cursor));}
                        _ => {sfx.play(firered_data::sfx::SE_SELECT);self.state=MenuState::MonMenu;}
                    }
                } else if input.is_just_pressed(GbButton::B) {
                    // Parent selection task and CursorCB_Cancel2 each PlaySE.
                    sfx.play(firered_data::sfx::SE_SELECT);
                    sfx.play(firered_data::sfx::SE_SELECT);
                    self.state=MenuState::MonMenu;
                } else {
                    let dpad=crate::game::repeated_keys() & 0xf0;
                    let next=if dpad==GbButton::Up.bit_mask() {row.saturating_sub(1)}
                        else if dpad==GbButton::Down.bit_mask(){(row+1).min(2)}else{row};
                    if next!=row {sfx.play(firered_data::sfx::SE_SELECT);}
                    self.state=if mail {MenuState::MailMenu {row:next}}else{MenuState::ItemMenu {row:next}};
                }
            }
            MenuState::PartyItem => {
                let list = Self::pocket_items(bag, items, 0);
                if input.is_just_pressed(GbButton::B) {
                    self.state = MenuState::MonMenu;
                }
                if input.is_just_pressed(GbButton::Up) && self.sub_cursor > 0 {
                    self.sub_cursor -= 1;
                }
                if input.is_just_pressed(GbButton::Down) && self.sub_cursor + 1 < list.len() {
                    self.sub_cursor += 1;
                }
                if input.is_just_pressed(GbButton::A) && self.sub_cursor < list.len() {
                    sfx.play(firered_data::sfx::SE_SELECT);
                    let real =
                        Self::real_slot_index(bag, items, 0, self.sub_cursor);
                    self.request =
                        Some(MenuAction::PartyGiveItem(self.party_cursor, real));
                    self.state = MenuState::Party;
                }
            }
        }
        true
    }
}
