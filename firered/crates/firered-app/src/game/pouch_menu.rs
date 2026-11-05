use super::*;

/// The BERRY POUCH screen's state (`InitBerryPouch`): the list's cursor, the
/// arrows' own sine clock and which of the screen's flows is up.
#[derive(Clone)]
pub(crate) struct PouchMenu {
    pub(crate) cursor: usize,
    pub(crate) row: u16,
    pub(crate) scroll: u16,
    pub(super) frame: u32,
    /// The item use's own line ("{MON}'s HP was restored."), up until the next
    /// press — the party menu's message box, which the use leaves behind before
    /// `CB2_ReturnToBerryPouchMenu` reopens the pouch.
    pub(super) notice: Option<String>,
    pub(super) stage: PouchStage,
    /// Source affine/callback and item/arrow state, transferred to native owners.
    pub(super) sprites: crate::storage_item_bag_render::BagSprites,
}

/// The flows the pouch's own task walks (`sBerryPouchContextMenuTasks` and the
/// toss chain behind it).
#[derive(Clone)]
pub(super) enum PouchStage {
    /// The list itself (`Task_BerryPouchMain`).
    List,
    /// The A menu (`CreateNormalContextMenu`): its own row.
    Menu { row: usize },
    /// `Task_Toss_SelectMultiple`: the berry's row and the amount picked so far.
    TossHowMany { row: usize, qty: u16 },
    /// `Task_AskTossMultiple`: the YES/NO behind it.
    TossConfirm { row: usize, qty: u16, yes: bool },
    /// `Task_TossYes` → `Task_WaitButtonThenTossBerries`: the "Threw away" line,
    /// one press away from the berries going.
    TossDone { row: usize, qty: u16 },
}

impl PouchMenu {
    /// The pocket's berries in the order the pouch lists them: the pocket was
    /// just sorted by `SortAndCountBerries`' own `SortAndCompactBagPocket`, so
    /// its slots already stand in item order.
    pub(super) fn rows(bag: &firered_data::Bag, items: &firered_data::ItemDb) -> Vec<(String, u16)> {
        bag.slots
            .iter()
            .filter(|(n, _)| {
                items.get(n).and_then(|d| d.pocket.clone()).as_deref() == Some("BERRY_POUCH")
            })
            .cloned()
            .collect()
    }

    /// Reopening the pouch (`InitBerryPouch(BERRYPOUCH_NA, NULL, 0xFF)`) keeps
    /// the row it was left on — `SanitizeListMenuSelectionParams` then pulls it
    /// back inside the list (`selectedRow = r2 - 1`), the CLOSE row included.
    pub(super) fn reopen(row: usize, bag: &firered_data::Bag, items: &firered_data::ItemDb) -> Self {
        let last = Self::rows(bag, items).len();
        let cursor = row.min(last);
        let mut row = cursor as u16;
        let mut scroll = 0;
        crate::party_bag_parent::sanitize_selection(&mut row, &mut scroll,
            (last + 1) as u16, (last + 1).min(7) as u16);
        crate::party_bag_parent::update_scroll_offset(&mut row, &mut scroll,
            (last + 1) as u16, (last + 1).min(7) as u16, 4);
        let sprites=crate::berry_pouch::new_sprites(&Self::rows(bag,items),cursor,scroll as usize);
        Self { cursor, row, scroll, frame: 0,
            notice: None, stage: PouchStage::List, sprites }
    }

    /// The same, with the item use's own line still up.
    pub(super) fn reopen_with_notice(
        row: usize,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
        notice: String,
    ) -> Self {
        Self { notice: Some(notice), ..Self::reopen(row, bag, items) }
    }

    /// The item message the screen is showing, if any (the tests read it).
    #[cfg(test)]
    pub(super) fn notice_text(&self) -> Option<String> {
        self.notice.clone()
    }

    /// Which flow is up (the tests read it; the drawing code takes the pieces
    /// it needs).
    #[cfg(test)]
    pub(super) fn stage_name(&self) -> &'static str {
        match self.stage {
            PouchStage::List => "list",
            PouchStage::Menu { .. } => "menu",
            PouchStage::TossHowMany { .. } => "toss-how-many",
            PouchStage::TossConfirm { .. } => "toss-confirm",
            PouchStage::TossDone { .. } => "toss-done",
        }
    }

    /// Returns false when the player puts the pouch away (B or the CLOSE row).
    pub(super) fn update(&mut self, input: &InputState, game: &mut FireRedGame) -> bool {
        let previous=std::mem::discriminant(&self.stage);
        let was_list=matches!(self.stage,PouchStage::List);
        let cursor=self.cursor;
        let keep=self.update_input(input,game);
        self.frame=if previous==std::mem::discriminant(&self.stage) {self.frame.wrapping_add(1)} else {0};
        let rows=Self::rows(&game.bag,&game.items);
        let item=rows.get(self.cursor).and_then(|(n,_)|game.items.index_of(n)).map_or(375,|n|n as u16);
        self.sprites.refresh_pouch(item,was_list&&cursor!=self.cursor,matches!(self.stage,PouchStage::List));
        self.sprites.animate();
        keep
    }

    fn update_input(&mut self, input: &InputState, game: &mut FireRedGame) -> bool {
        let rows = Self::rows(&game.bag, &game.items);
        let close = rows.len();
        // The use's own line waits for a press, like the party menu's message
        // box did (`DisplayPartyMenuMessage(…, TRUE)` + A).
        if self.notice.is_some() {
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                self.notice = None;
            }
            return true;
        }
        // The menu, the toss screens and the yes/no each own the input while
        // they are up (`Task_NormalContextMenu_HandleInput` and friends swap
        // the task's own function).
        let handled: Option<bool> = match self.stage {
            PouchStage::List => None,
            PouchStage::Menu { row } => {
                let moved = input.is_just_pressed(GbButton::Up) && row > 0
                    || input.is_just_pressed(GbButton::Down)
                        && row + 1 < crate::berry_pouch::MENU_ROWS.len();
                let row = if input.is_just_pressed(GbButton::Up) && row > 0 {
                    row - 1
                } else if input.is_just_pressed(GbButton::Down)
                    && row + 1 < crate::berry_pouch::MENU_ROWS.len()
                {
                    row + 1
                } else {
                    row
                };
                if moved {
                    // `Menu_ProcessInputNoWrapAround`'s SE on a real move.
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                self.stage = PouchStage::Menu { row };
                if input.is_just_pressed(GbButton::B) {
                    // `Menu_ProcessInputNoWrapAround`'s -1: the EXIT row's own
                    // task, which puts the list back.
                    self.stage = PouchStage::List;
                    Some(true)
                } else if input.is_just_pressed(GbButton::A) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    Some(self.menu_action(row, &rows, game, input))
                } else {
                    Some(true)
                }
            }
            PouchStage::TossHowMany { row, qty } => {
                let count = rows.get(row).map(|(_, c)| *c).unwrap_or(1).max(1);
                let mut qty = qty;
                for (dir, button) in [
                    (Direction::Up, GbButton::Up),
                    (Direction::Down, GbButton::Down),
                    (Direction::Right, GbButton::Right),
                    (Direction::Left, GbButton::Left),
                ] {
                    if input.is_just_pressed(button) {
                        qty = crate::battle::adjust_quantity(qty, count, dir);
                    }
                }
                if input.is_just_pressed(GbButton::B) {
                    // `Task_Toss_SelectMultiple`'s B: back to the list.
                    self.stage = PouchStage::List;
                } else if input.is_just_pressed(GbButton::A) {
                    self.stage = PouchStage::TossConfirm { row, qty, yes: true };
                } else {
                    self.stage = PouchStage::TossHowMany { row, qty };
                }
                Some(true)
            }
            PouchStage::TossConfirm { row, qty, yes } => {
                let yes = if input.is_just_pressed(GbButton::Up)
                    || input.is_just_pressed(GbButton::Down)
                    || input.is_just_pressed(GbButton::Left)
                    || input.is_just_pressed(GbButton::Right)
                {
                    !yes
                } else {
                    yes
                };
                if input.is_just_pressed(GbButton::B) {
                    // NO: `Task_TossNo` puts the list back.
                    self.stage = PouchStage::List;
                } else if input.is_just_pressed(GbButton::A) {
                    self.stage = if yes {
                        // `Task_TossYes` → the "Threw away" line, which the
                        // next press replaces with the berries going.
                        PouchStage::TossDone { row, qty }
                    } else {
                        PouchStage::List
                    };
                } else {
                    self.stage = PouchStage::TossConfirm { row, qty, yes };
                }
                Some(true)
            }
            PouchStage::TossDone { row, qty } => {
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    // `Task_WaitButtonThenTossBerries`: the berries go, the list
                    // is sorted again and the cursor sanitized.
                    if let Some((name, _)) = rows.get(row) {
                        for _ in 0..qty {
                            game.bag.take(name);
                        }
                    }
                    game.bag.sort_pocket(&game.items, "BERRY_POUCH");
                    let last = Self::rows(&game.bag, &game.items).len();
                    crate::party_bag_parent::sanitize_selection(&mut self.row, &mut self.scroll,
                        (last + 1) as u16, (last + 1).min(7) as u16);
                    crate::party_bag_parent::update_scroll_offset(&mut self.row, &mut self.scroll,
                        (last + 1) as u16, (last + 1).min(7) as u16, 4);
                    self.cursor = usize::from(self.row + self.scroll);
                    self.stage = PouchStage::List;
                }
                Some(true)
            }
        };
        if let Some(keep) = handled {
            return keep;
        }
        // The list itself (`Task_BerryPouchMain`).
        let mut position = crate::storage_item_bag::BagPosition {
            row: self.row, scroll: self.scroll,
        };
        let (selection, changed) = position.process(input.pressed_mask(),
            crate::game::repeated_keys(), (close + 1) as u16,
            (close + 1).min(7) as u16, false);
        self.row = position.row;
        self.scroll = position.scroll;
        self.cursor = usize::from(position.row + position.scroll);
        if changed {
            game.sfx.play(firered_data::sfx::SE_BAG_CURSOR);
        }
        if selection == -2 {
            // Task_BerryPouchMain's LIST_CANCEL (-2): "the pouch is put away".
            game.sfx.play(firered_data::sfx::SE_SELECT);
            return false;
        }
        if selection >= 0 {
            if self.cursor == close {
                // The CLOSE row (`Task_BerryPouch_Exit`).
                game.sfx.play(firered_data::sfx::SE_SELECT);
                return false;
            }
            // A on a berry opens the A menu (`Task_BerryPouchMain`'s default
            // branch → the context menu task).
            game.sfx.play(firered_data::sfx::SE_SELECT);
            self.stage = PouchStage::Menu { row: 0 };
        }
        true
    }

    /// One A on the menu's `row` (`sContextMenuActions` through
    /// `sOptions_UseGiveTossExit`). Returns true while the pouch stays up.
    pub(super) fn menu_action(
        &mut self,
        row: usize,
        rows: &[(String, u16)],
        game: &mut FireRedGame,
        input: &InputState,
    ) -> bool {
        let Some((name, count)) = rows.get(self.cursor).cloned() else {
            self.stage = PouchStage::List;
            return true;
        };
        match crate::berry_pouch::MENU_ROWS.get(row).copied().unwrap_or("EXIT") {
            "USE" => {
                self.stage = PouchStage::List;
                game.begin_native_pouch_use(name, self, input);
                true
            }
            "GIVE" => {
                // `Task_BerryPouch_Give`: no party, an item message; otherwise
                // the party page in give mode (`CB2_ChooseMonToGiveItem`).
                self.stage = PouchStage::List;
                game.begin_native_pouch_give(name, self, input);
                true
            }
            "TOSS" => {
                // `Task_BerryPouch_Toss`: a single berry goes straight to the
                // question, a stack opens the quantity picker.
                self.stage = if count > 1 {
                    PouchStage::TossHowMany { row: self.cursor, qty: 1 }
                } else {
                    PouchStage::TossConfirm { row: self.cursor, qty: 1, yes: true }
                };
                true
            }
            // EXIT (and anything the tables don't name): `Task_BerryPouch_Exit`.
            _ => {
                self.stage = PouchStage::List;
                true
            }
        }
    }

    /// The line the current stage's own message window prints, if any
    /// (`sTextColors[1]`'s `BerryPouchPrint` calls).
    pub(super) fn message(&self) -> Option<crate::berry_pouch::PouchMessage> {
        use crate::berry_pouch::{PouchMessage, PouchPiece};
        let label = || PouchPiece::Label;
        let (window, lines) = match self.stage {
            // `CreateNormalContextMenu`'s "{row} is\nselected." (window 6).
            PouchStage::Menu { .. } => (
                6,
                [
                    vec![label(), PouchMessage::text(" is")],
                    vec![PouchMessage::text("selected.")],
                ],
            ),
            // `InitTossQuantitySelectUI`: "Toss out how many\n{row}(s)?" (8).
            PouchStage::TossHowMany { .. } => (
                8,
                [
                    vec![PouchMessage::text("Toss out how many")],
                    vec![label(), PouchMessage::text("(s)?")],
                ],
            ),
            // `Task_AskTossMultiple`: "Throw away {N} of\nthis item?" (7) —
            // this one names the amount, not the row.
            PouchStage::TossConfirm { qty, .. } => (
                7,
                [
                    vec![PouchMessage::text(&format!("Throw away {} of", qty))],
                    vec![PouchMessage::text("this item?")],
                ],
            ),
            // `Task_TossYes`: "Threw away {N}\n{row}(s)." (9).
            PouchStage::TossDone { qty, .. } => (
                9,
                [
                    vec![PouchMessage::text(&format!("Threw away {}", qty))],
                    vec![label(), PouchMessage::text("(s).")],
                ],
            ),
            PouchStage::List => return None,
        };
        Some(PouchMessage { window, lines })
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer, game: &FireRedGame) {
        let rows = Self::rows(&game.bag, &game.items);
        crate::berry_pouch::draw_owned(
            fb,
            &crate::berry_pouch::PouchScreen {
                rows: &rows,
                cursor: self.cursor,
                description: "",
                menu: match self.stage {
                    PouchStage::Menu { row } => Some(row),
                    _ => None,
                },
                message: self.message(),
                quantity: match self.stage {
                    PouchStage::TossHowMany { qty, .. } => Some(qty),
                    _ => None,
                },
                yes_no: match self.stage {
                    PouchStage::TossConfirm { yes, .. } => Some(yes),
                    _ => None,
                },
            },
            &self.sprites,
            usize::from(self.scroll),
            game.player_female,
            game.frame_type,
            self.frame,
        );
        // The use's own line rides the field's notice banner (the ROM prints it
        // in the party menu's message box just before handing the screen back).
        if let Some(note) = &self.notice {
            let panel = Rgba::rgb(0x28, 0x28, 0x38);
            for y in 0..14 {
                for x in 0..SCREEN_W {
                    fb.set_pixel(x as u32, y as u32, panel);
                }
            }
            crate::battle::draw_text(fb, 6, 1, note, Rgba::rgb(0xF8, 0xF8, 0xF8));
        }
    }
}

/// The small font's glyph codes for a string (the port's `SmallFont` has no
/// `expand_codes`; only {PKMN} needs the Latin font's ligature pass).
pub(super) fn small_codes(s: &str) -> Vec<u16> {
    s.chars()
        .filter_map(firered_data::font::SmallFont::code_char)
        .collect()
}

pub(super) fn prize_rows(kind: PrizeKind, rows:&[(String,u32)]) -> Vec<MultichoiceRow> {
    let mut out:Vec<_>=rows.iter().map(|(key,coins)|{
        let number=if *coins>=1000 {format!("{},{:03}",coins/1000,coins%1000)}else{coins.to_string()};
        let (clear_to,price)=match kind {
            PrizeKind::Mons=>(if *coins<1000 {0x55}else{0x4B},format!(" {number} COINS")),
            PrizeKind::Tms=>(0x48,format!("{number} COINS")),
            PrizeKind::Items=>(if *coins<1000 {0x5A}else{0x50},format!("{number} COINS")),
        };
        let label=match kind {PrizeKind::Items=>firered_data::ItemDb::shared().display_name(key),PrizeKind::Mons=>firered_data::pokedex::species_display_name(key).to_string(),_=>key.clone()};
        MultichoiceRow::new(&label,clear_to,&price)
    }).collect();
    out.push(MultichoiceRow::new("NO THANKS",0,""));out
}
