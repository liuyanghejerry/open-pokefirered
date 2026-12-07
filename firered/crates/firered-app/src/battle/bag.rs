//! Bag for single battles and field menus.

use super::*;

/// The bag page's chrome, list and description — the ROM's own screen. The
/// field bag and the battle bag are the *same* menu: `InitBagWindows` swaps its
/// window set only for the ITEMPC location (`if (gBagMenuState.location != 3)`,
/// bag.c:199-203), and the battle location only changes which rows the A menu
/// offers (`OpenContextMenu`, item_menu.c:1344-1358). Drawing it once keeps the
/// two identical, which is what the ROM does.
pub(crate) fn bag_list_first(cursor:usize,rows:usize)->usize {cursor.saturating_sub(rows.saturating_sub(1))}

pub(crate) fn draw_authored_bag(fb:&mut FrameBuffer,bag:&firered_data::Bag,items:&firered_data::ItemDb,pocket:usize,cursor:usize,s:&crate::studio_ui::BagStyle) {
    let rect=|fb:&mut FrameBuffer,x:i32,y:i32,w:i32,h:i32,c:Rgba| {
        for py in y.max(0)..(y+h).min(160) {for px in x.max(0)..(x+w).min(240) {fb.set_pixel(px as u32,py as u32,c);}}
    };
    fb.clear(s.color("background"));
    let bp=&s.positions["bag"];let pixels=firered_data::battle_bg::bag_male();
    for y in 0..64 {for x in 0..64 {let i=(y*64+x)*4;if pixels[i+3]!=0{fb.set_pixel((bp.x+x as i32) as u32,(bp.y+y as i32) as u32,Rgba::rgb(pixels[i],pixels[i+1],pixels[i+2]));}}}
    let p=&s.positions["list"];let h=s.rows as i32*s.row_height+8;
    rect(fb,p.x,p.y,s.list_width,h,s.color("border"));rect(fb,p.x+2,p.y+2,s.list_width-4,h-4,s.color("panel"));
    rect(fb,0,112,240,48,s.color("description"));
    let title=&s.positions["title"];
    let key=StartMenu::POCKETS[pocket];let text=s.pockets.get(key).map(String::as_str).unwrap_or(key);
    draw_text_shadow_ls(fb,title.x,title.y,text,s.color("description_ink"),s.color("shadow"),0);
    let list=StartMenu::pocket_items(bag,items,pocket);let cursor=cursor.min(list.len());let first=bag_list_first(cursor,s.rows);
    // Keep counts separate even for long user-authored names.
    let fit=|text:&str,width:i32|->String {
        let mut out=String::new();let mut used=0;
        for c in text.chars(){let w=firered_data::font::LatinFont::code_char(c).map(firered_data::font::LatinFont::width).unwrap_or(8) as i32;if used+w>width{break;}out.push(c);used+=w;}out
    };
    for i in first..(first+s.rows).min(list.len()+1) {
        let y=p.y+4+(i-first) as i32*s.row_height;
        let name=list.get(i).map(|(n,_)|items.display_name(n)).unwrap_or_else(||s.cancel_label.clone());
        draw_text_shadow_ls(fb,p.x+12,y,&fit(&name,s.list_width-48),s.color("ink"),s.color("shadow"),0);
        if let Some((_,n))=list.get(i){draw_text_small(fb,p.x+s.list_width-32,y,&format!("x{n}"),s.color("ink"),s.color("shadow"));}
    }
    draw_field_menu_cursor(fb,p.x+4,p.y+6+(cursor-first) as i32*s.row_height,s.color("ink"),s.color("shadow"));
    let desc=list.get(cursor).and_then(|(n,_)|items.description(n)).unwrap_or(&s.close_description);
    let d=&s.positions["description"];
    for (i,line) in desc.split('\n').take(3).enumerate(){draw_text_shadow_ls(fb,d.x,d.y+i as i32*14,&fit(line,240-d.x),s.color("description_ink"),s.color("shadow"),0);}
    let icon=list.get(cursor).and_then(|(n,_)|items.icon(n)).or_else(||items.cancel_icon());
    if let Some(icon)=icon{let pos=&s.positions["icon"];draw_item_icon(fb,&icon,pos.x,pos.y);}
}

pub(crate) fn draw_bag_page(
    fb: &mut FrameBuffer,
    bag: &firered_data::Bag,
    items: &firered_data::ItemDb,
    pocket: usize,
    cursor: usize,
    female: bool,
) {
    draw_bag_page_at(fb, bag, items, pocket, cursor, female,
        cursor.saturating_sub(StartMenu::BAG_ROWS - 1));
}

pub(crate) fn draw_bag_page_at(
    fb: &mut FrameBuffer,
    bag: &firered_data::Bag,
    items: &firered_data::ItemDb,
    pocket: usize,
    cursor: usize,
    female: bool,
    first: usize,
) {
    if let Some(style)=crate::studio_ui::bag_menu(){draw_authored_bag(fb,bag,items,pocket,cursor,style);return;}
    // The ROM's own BG1 frame (pocket tabs, list window, bottom bar) — see
    // extract_bag_screen.
    #[cfg(target_os = "none")]
    {
        let bg = firered_data::battle_bg::bag_bg_packed(female);
        for py in 0..SCREEN_H as usize {
            for px in 0..SCREEN_W as usize {
                let c_px = bg.rgba_at(py * SCREEN_W as usize + px);
                if c_px[3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    px as u32,
                    py as u32,
                    Rgba::new(c_px[0], c_px[1], c_px[2], 255),
                );
            }
        }
    }
    #[cfg(not(target_os = "none"))]
    {
        let bg = if female {firered_data::battle_bg::bag_bg_female()} else {firered_data::battle_bg::bag_bg()};
        for py in 0..SCREEN_H as usize {
            for px in 0..SCREEN_W as usize {
                let i = (py * SCREEN_W as usize + px) * 4;
                if bg[i + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    px as u32,
                    py as u32,
                    Rgba::new(bg[i], bg[i + 1], bg[i + 2], 255),
                );
            }
        }
    }
    // The backpack sprite: the ROM draws frame 2 of bag_male at (8, 36)
    // (matched against its frame at a 1.000 ratio).
    #[cfg(target_os = "none")]
    {
        let sprite = firered_data::battle_bg::bag_sprite_packed(female);
        for y in 0..64usize {
            for x in 0..64usize {
                let c_px = sprite.rgba_at(y * 64 + x);
                if c_px[3] == 0 {
                    continue;
                }
                let (px, py) = (8 + x as i32, 36 + y as i32);
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    fb.set_pixel(
                        px as u32,
                        py as u32,
                        Rgba::new(c_px[0], c_px[1], c_px[2], 255),
                    );
                }
            }
        }
    }
    #[cfg(not(target_os = "none"))]
    {
        let sprite = if female {firered_data::battle_bg::bag_female()} else {firered_data::battle_bg::bag_male()};
        for y in 0..64usize {
            for x in 0..64usize {
                let i = (y * 64 + x) * 4;
                if sprite[i + 3] == 0 {
                    continue;
                }
                let (px, py) = (8 + x as i32, 36 + y as i32);
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    fb.set_pixel(
                        px as u32,
                        py as u32,
                        Rgba::new(sprite[i], sprite[i + 1], sprite[i + 2], 255),
                    );
                }
            }
        }
    }
    // Text layout measured off the ROM frame (docs/regression-m397):
    // the pocket name sits in the tab (FONT_SMALL, white on the 636363
    // shadow), the rows use FONT_NORMAL in 636363 with the field menus'
    // D6D6CE shadow, and the bottom bar prints CLOSE BAG in the small font.
    let white = Rgba::new(255, 255, 255, 255);
    let dark = Rgba::new(99, 99, 99, 255);
    let row_ink = dark;
    let row_shadow = Rgba::new(214, 214, 206, 255);
    draw_text_shadow_ls(
        fb,
        29,
        9,
        StartMenu::POCKETS[pocket],
        white,
        dark,
        0,
    );
    let list = StartMenu::pocket_items(bag, items, pocket);
    // The last row is always CANCEL (PrintItemDescriptionOnMessage
    // Window prints gText_CloseBag for the past-the-end index).
    let rows = list.len() + 1;
    let first=bag_list_first(cursor.min(list.len()),StartMenu::BAG_ROWS);
    for i in first..rows.min(first+StartMenu::BAG_ROWS) {
        let cy = 10 + (i-first) as i32 * 16;
        let label = list
            .get(i)
            .map(|(name, _)| items.display_name(name))
            .unwrap_or_else(|| "CANCEL".to_string());
        // Reserve the quantity column even for authored names. The window
        // starts at x=88; its local 0x6e column is screen x=198.
        let mut shown=label.clone();
        if latin_width(&shown)>96 {
            while !shown.is_empty() && latin_width(&shown)+latin_width("...")>96 {shown.pop();}
            shown.push_str("...");
        }
        draw_text_shadow_ls(fb, 97, cy, &shown, row_ink, row_shadow, 0);
        // BagListMenuItemPrintFunc: FONT_SMALL at window-local0x6e.
        // Key/important items have no quantity; CANCEL has no list entry.
        if let Some((name, count)) = list.get(i) {
            if crate::bag_quantity::visible(
                StartMenu::POCKETS[pocket] == "KEY_ITEMS",
                items.get(name).map(|item| item.importance),
            ) {
                draw_text_small(fb, crate::bag_quantity::X, cy,
                    &crate::bag_quantity::text(*count), row_ink, row_shadow);
            }
        }
    }
    // The row cursor is the field menus' ▶ (measured off the ROM
    // frame at x 90, one row above its label).
    draw_field_menu_cursor(fb, 90, 12 + cursor.saturating_sub(first) as i32 * 16, row_ink, row_shadow);
    // The bottom message window (window 1: 25x6 tiles at (5,14),
    // its text at (0,3)) prints the cursor item's own description
    // — `PrintItemDescriptionOnMessageWindow` — and `gText_
    // CloseBag` on the past-the-end CANCEL row. Three lines at
    // the window's own 14-px advance.
    let desc = list
        .get(cursor)
        .and_then(|(name, _)| items.description(name))
        .unwrap_or("CLOSE BAG");
    for (i, line) in desc.split('\n').take(3).enumerate() {
        draw_text_shadow_ls(fb, 40, 115 + i as i32 * 14, line, white, dark, 0);
    }
    // The cursor item's own icon (`CreateItemMenuIcon`): a 32x32
    // OAM sprite whose centre rides x2 = 24, y2 = 140, with the
    // 24x24 picture in its top-left — screen (8, 124). The
    // past-the-end CANCEL row shows `sItemIconTable[ITEMS_COUNT]`,
    // the ROM's return-to-field arrow.
    let icon = list
        .get(cursor)
        .and_then(|(name, _)| items.icon(name))
        .or_else(|| items.cancel_icon());
    if let Some(icon) = icon {
        draw_item_icon(fb, &icon, ITEM_MENU_ICON.0, ITEM_MENU_ICON.1);
    }
    // The pocket scroll arrow to the right of the bag (orange
    // triangle + dark outline, plus the window's edge column at
    // x 80..81), encoded off the ROM frame like the badge.
    const ARROW: [&str; 20] = [
        "..........33..",
        "..........33..",
        "..........33..",
        ".22.......33..",
        "2112......33..",
        "21112.....33..",
        ".21112....33..",
        ".211112...33..",
        "..211112..33..",
        "..2111112.33..",
        "..2111112.33..",
        "..211112..33..",
        ".211112...33..",
        ".21112....33..",
        "21112.....33..",
        "2112......33..",
        ".22.......33..",
        "..........33..",
        "..........33..",
        "..........33..",
    ];
    for (dy, row) in ARROW.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            let c = match ch {
                b'1' => Rgba::new(255, 82, 0, 255),
                b'2' => Rgba::new(132, 33, 0, 255),
                b'3' => Rgba::new(107, 107, 107, 255),
                _ => continue,
            };
            let (px, py) = (70 + dx as i32, 62 + dy as i32);
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }
}

/// The bag's A menu (`OpenContextMenu`): the option window at
/// `sWindowTemplates[10 + n - 1]` (the bag's own user frame).
pub(crate) fn draw_bag_option_window(
    fb: &mut FrameBuffer,
    rows: &[&str],
    cursor: usize,
) {
    let row_ink = Rgba::new(99, 99, 99, 255);
    let row_shadow = Rgba::new(214, 214, 206, 255);
    let n = rows.len().max(1);
    let (x, y, w, h) = BAG_WINDOWS[n - 1];
    draw_user_window(fb, x, y, w, h);
    for (i, label) in rows.iter().enumerate() {
        let label=crate::studio_ui::bag_menu().and_then(|s|s.actions.get(*label)).map(String::as_str).unwrap_or(label);
        let row = y + 2 + i as i32 * 16;
        draw_text_shadow_ls(fb, x + 8, row, label, row_ink, row_shadow, 0);
        if i == cursor {
            draw_text_shadow_ls(fb, x, row, "▶", row_ink, row_shadow, 0);
        }
    }
}

/// The bag's "«item» is selected." line: window 6's std frame with the item's
/// display name over two lines (the ROM's `PrintItemNameOnMessageWindow`).
pub(crate) fn draw_bag_selected_line(fb: &mut FrameBuffer, name: &str) {
    let row_ink = Rgba::new(99, 99, 99, 255);
    let row_shadow = Rgba::new(214, 214, 206, 255);
    let (x6, y6, w6, h6) = BAG_WINDOWS[4];
    draw_std_window(fb, x6 - 6, y6 - 6, x6 + w6 + 5, y6 + h6 + 5);
    draw_text_shadow_ls(fb, x6, y6 + 2, name, row_ink, row_shadow, 1);
    draw_text_shadow_ls(fb, x6, y6 + 18, "is selected.", row_ink, row_shadow, 1);
}

/// The bag's message window (window 5): `DisplayItemMessageInBag` opens it at
/// `sWindowTemplates[5]` — tiles (17, 9), 12x4, i.e. screen (136, 72)-(232,
/// 104) — draws the 0x06D/13 frame and prints the line there
/// (item_menu.c:1018-1025, bag.c:76-81).
pub(crate) fn draw_bag_message(fb: &mut FrameBuffer, text: &str) {
    let row_ink = Rgba::new(99, 99, 99, 255);
    let row_shadow = Rgba::new(214, 214, 206, 255);
    let (x, y, w, h) = (17 * 8, 9 * 8, 12 * 8, 4 * 8);
    draw_std_window(fb, x - 6, y - 6, x + w + 5, y + h + 5);
    for (i, line) in text.split('\n').take(2).enumerate() {
        draw_text_shadow_ls(fb, x, y + 2 + i as i32 * 16, line, row_ink, row_shadow, 1);
    }
}

/// The item party screen's own result line: window 6's standard frame with
/// the line's two rows (`PartyMenuPrintText`, party_menu.c:2570-2576; the box
/// geometry is measured off the ROM's own frame, docs/regression-m869).
pub(crate) fn draw_item_party_message(fb: &mut FrameBuffer, line: &str) {
    // The frame's own rings, measured off the ROM's frame: a dark ring, then
    // the highlight (top/left) or the shadow (bottom/right), two more dark
    // rings, a light ring, then the white field; the four corner pixels are
    // the party screen showing through.
    const DARK: [u8; 3] = [41, 49, 49];
    const HILITE: [u8; 3] = [140, 140, 206];
    const SHADOW: [u8; 3] = [74, 74, 107];
    const RING2: [u8; 3] = [115, 107, 132];
    const RING4: [u8; 3] = [222, 214, 222];
    const CORNER_BLEND: [u8; 3] = [173, 189, 173];
    let (x0, y0, x1, y1) = (1, 113, 238, 158);
    for y in y0..=y1 {
        for x in x0..=x1 {
            if (x == x0 || x == x1) && (y == y0 || y == y1) {
                continue;
            }
            let d = (x - x0).min(x1 - x).min(y - y0).min(y1 - y);
            // The four corners' own art (the std frame's rounded corner): the
            // ring's diagonal pixel is the shadow, the fourth ring's is the
            // inner ring, and the two pixels beside it are a blend of the ring
            // and the field (measured off the ROM's frame — the port's other
            // window art is calibrated the same way, docs/regression-m869).
            let (dx, dy) = ((x - x0).min(x1 - x), (y - y0).min(y1 - y));
            let top = y - y0 <= y1 - y;
            let c = match (dx, dy, d, top) {
                (1, 1, 1, true) => SHADOW,
                // The bottom corners keep their dark pixel (the art's own
                // asymmetry: the top ones turn the shadow's dial, the bottom
                // ones stay dark and put the inner ring one pixel up).
                (1, 1, 1, false) => DARK,
                // The two diagonal corners carry the inner ring one pixel up
                // (the top-right and the bottom-left — the art is not
                // symmetric there).
                (1, 2, 1, false) if x - x0 == 1 => RING2,
                (1, 2, 1, true) if x1 - x == 1 => RING2,
                (4, 4, 4, _) => RING2,
                (5, 4, 4, _) | (4, 5, 4, _) => CORNER_BLEND,
                _ => match d {
                0 => DARK,
                1 => {
                    // The ring's far side is the highlight, its near side the
                    // shadow (measured: (140,140,206) along the top/left,
                    // (74,74,107) along the bottom/right).
                    if x == x0 + 1 || y == y0 + 1 {
                        HILITE
                    } else {
                        SHADOW
                    }
                }
                2 | 3 => RING2,
                4 => RING4,
                _ => [255, 255, 255],
            },
            };
            if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
                fb.set_pixel(x as u32, y as u32, Rgba::new(c[0], c[1], c[2], 255));
            }
        }
    }
    // `TEXT_COLOR_DARK_GRAY` ink with the light-grey outline and the
    // printer's own (8, 124) window offset (`AddTextPrinterParameterized2`
    // with window 6; measured off the ROM's frame).
    let ink = Rgba::new(99, 99, 99, 255);
    let shadow = Rgba::new(214, 214, 206, 255);
    // The printer's own metrics here: the ink lands three rows below the
    // window-relative y, and this window's line pitch is 14 (`PartyMenuPrint
    // Text`'s `AddTextPrinterParameterized2` leaves the default spacing,
    // party_menu.c:2570-2576; measured off the ROM's frame — the battle box's
    // own printer uses 16).
    for (i, row) in line.split('\n').take(2).enumerate() {
        draw_text_shadow_ls(fb, 8, 121 + i as i32 * 15, row, ink, shadow, 0);
    }
}

/// The battle bag's A-menu rows (`OpenContextMenu`'s ITEMMENULOCATION_BATTLE
/// branch, item_menu.c:1344-1358): USE only for an item with a battle use
/// (`ItemId_GetBattleUsage`), CANCEL either way. The field's TOSS / GIVE /
/// REGISTER rows do not exist in battle — and the SELECT pocket re-arrange is
/// field-only too (`gBagMenuState.location == ITEMMENULOCATION_FIELD`,
/// item_menu.c:1059).
pub(crate) fn battle_bag_rows(
    items: &firered_data::ItemDb,
    name: &str,
) -> &'static [&'static str] {
    /// `sContextMenuItems_BattleUse` (item_menu.c:253-256).
    const BATTLE_USE: [&str; 2] = ["USE", "CANCEL"];
    /// `sContextMenuItems_Cancel` (item_menu.c:258-261).
    const CANCEL: [&str; 1] = ["CANCEL"];
    match items.get(name) {
        Some(d) if d.battle_usage != 0 => &BATTLE_USE,
        _ => &CANCEL,
    }
}

/// The battle bag's whole screen: the bag page, its A menu and the item-use
/// message window that `DisplayItemMessageInBag` opens while a result is up.
pub(crate) fn draw_battle_bag(
    fb: &mut FrameBuffer,
    bag: &firered_data::Bag,
    state: &BattleBag,
    female: bool,
) {
    draw_battle_bag_with_catalog(fb, bag, state, female, firered_data::ItemDb::shared());
}

pub(crate) fn draw_battle_bag_with_catalog(
    fb: &mut FrameBuffer, bag: &firered_data::Bag, state: &BattleBag,
    female: bool, items: &firered_data::ItemDb,
) {
    draw_bag_page(fb, bag, items, state.pocket, state.cursor, female);
    if let Some((rows, cursor)) = &state.menu {
        if state.msg.is_none() {
            // `Task_ItemMenuAction_BattleUse` hides the option window and the
            // "«item» is selected." line before the item's own function prints
            // (item_menu.c:1686-1697).
            draw_bag_option_window(fb, rows, *cursor);
            let name = state
                .cursor_item(bag, items)
                .map(|n| items.display_name(&n))
                .unwrap_or_default();
            draw_bag_selected_line(fb, &name);
        }
    }
    if let Some(msg) = &state.msg {
        draw_bag_message(fb, msg);
    }
}

/// What one frame of the battle bag produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BattleBagAction {
    /// Nothing this frame.
    None,
    /// B on the list (or A on the CANCEL row): leave the bag.
    Close,
    /// USE picked: the caller runs the item's battle function
    /// (`Task_ItemMenuAction_BattleUse` → `ItemId_GetBattleFunc`,
    /// item_menu.c:1686-1697).
    Use(String),
}

/// The battle bag's own state: the pocket tab, the list cursor and the A menu.
/// The screen around it is [`draw_bag_page`] (the field's own), so the state is
/// all the battle needs to carry.
pub struct BattleBag {
    pub pocket: usize,
    pub cursor: usize,
    /// The open A menu: its rows and cursor (`OpenContextMenu`).
    pub menu: Option<(Vec<&'static str>, usize)>,
    /// The item-use result, printed in window 5 while it is up
    /// (`DisplayItemMessageInBag`). Cleared by the next input.
    pub msg: Option<String>,
}

impl BattleBag {
    pub fn new() -> Self {
        Self {
            pocket: 0,
            cursor: 0,
            menu: None,
            msg: None,
        }
    }

    /// The pocket's rows, items only (the trailing CANCEL row is
    /// `rows().len()`).
    pub fn rows<'a>(
        &self,
        bag: &'a firered_data::Bag,
        items: &firered_data::ItemDb,
    ) -> Vec<&'a (String, u16)> {
        StartMenu::pocket_items(bag, items, self.pocket)
    }

    /// The item the list cursor sits on, if any.
    pub fn cursor_item(
        &self,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
    ) -> Option<String> {
        self.rows(bag, items)
            .get(self.cursor)
            .map(|(n, _)| n.clone())
    }

    /// One frame of input over the bag page (`Task_BagMenu_HandleInput`'s
    /// cursor/pocket walk plus `Task_FieldItemContextMenuHandleInput`'s own).
    pub fn update(
        &mut self,
        input: &InputState,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
    ) -> BattleBagAction {
        if let Some((rows, cursor)) = &mut self.menu {
            // The A menu is up: it owns the d-pad and A.
            if input.is_just_pressed(GbButton::Up) && *cursor > 0 {
                *cursor -= 1;
            }
            if input.is_just_pressed(GbButton::Down) && *cursor + 1 < rows.len() {
                *cursor += 1;
            }
            if input.is_just_pressed(GbButton::B) {
                self.menu = None;
                return BattleBagAction::None;
            }
            if input.is_just_pressed(GbButton::A) {
                let row = rows.get(*cursor).copied().unwrap_or("CANCEL");
                self.menu = None;
                if row == "USE" {
                    if let Some(name) = self.cursor_item(bag, items) {
                        return BattleBagAction::Use(name);
                    }
                }
                return BattleBagAction::None;
            }
            return BattleBagAction::None;
        }
        if input.is_just_pressed(GbButton::Left) || input.is_just_pressed(GbButton::Right) {
            let d = if input.is_just_pressed(GbButton::Right) { 1 } else { 4 };
            self.pocket = (self.pocket + d) % StartMenu::POCKETS.len();
            self.cursor = 0;
            self.msg = None;
        }
        let len = self.rows(bag, items).len();
        if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
            self.cursor -= 1;
            self.msg = None;
        }
        if input.is_just_pressed(GbButton::Down) && self.cursor < len {
            self.cursor += 1;
            self.msg = None;
        }
        if input.is_just_pressed(GbButton::A) {
            if self.cursor >= len {
                // A on the CANCEL row leaves the bag (LIST_CANCEL).
                return BattleBagAction::Close;
            }
            if let Some(name) = self.cursor_item(bag, items) {
                self.menu = Some((battle_bag_rows(items, &name).to_vec(), 0));
            }
        }
        if input.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::Start) {
            return BattleBagAction::Close;
        }
        BattleBagAction::None
    }
}

/// `CreateItemMenuIcon`'s slot: the icon is a 32x32 OAM sprite created at
/// (0, 0) whose centre then rides `x2 = 24, y2 = 140` (item_menu_icons.c:396) —
/// minus the 32x32 cell's centre-to-corner vector (-16, -16)
/// (sprite.c:141) — so the 24x24 picture's own top-left lands at screen
/// (8, 124). Every list that shows an item icon (bag, mart, item PC) uses this
/// slot.
pub(crate) const ITEM_MENU_ICON: (i32, i32) = (8, 124);

/// …and the Berry Pouch's variant, whose `y2` is 147 instead of 140
/// (`CreateBerryPouchItemIcon`) — screen (8, 131).
pub(crate) const BERRY_POUCH_ICON: (i32, i32) = (8, 131);

/// Blit one item picture (24x24 4bpp, palette index 0 transparent) with its
/// top-left at `(x, y)`.
pub(crate) fn draw_item_icon(
    fb: &mut FrameBuffer,
    icon: &firered_data::ItemIcon,
    x: i32,
    y: i32,
) {
    for gy in 0..24usize {
        for gx in 0..24usize {
            if let Some(px) = icon.pixel(gx, gy) {
                fb.set_pixel((x + gx as i32) as u32, (y + gy as i32) as u32, Rgba::new(px[0], px[1], px[2], 255));
            }
        }
    }
}

/// The bag page's own A menu (`OpenContextMenu`, src/item_menu.c) and the toss
/// chain behind it.
pub struct BagMenu {
    /// `sContextMenuItems_Field` and friends: the rows this pocket's item gets.
    pub(crate) rows: &'static [&'static str],
    pub(crate) cursor: usize,
    /// `Task_TossItem_SelectMultiple` and the screens behind it.
    pub(crate) toss: Option<TossStep>,
}

/// The toss chain's own steps (they print into the bag's message window, so
/// they live in the menu's state rather than the field's).
pub(crate) enum TossStep {
    /// The amount picker (`AdjustQuantityAccordingToDPadInput`).
    HowMany { qty: u16 },
    /// `Task_TossItem_Confirm`: the YES/NO.
    Confirm { qty: u16, yes: bool },
    /// `Task_TossItem_Yes`: the "Threw away …" line, one press from the toss.
    Done { qty: u16 },
}

/// `sContextMenuItems_Field[0]` — the ITEMS pocket's own four rows.
pub(crate) const BAG_MENU_ITEMS: [&str; 4] = ["USE", "GIVE", "TOSS", "CANCEL"];

/// `sContextMenuItems_Field[2]` — the POKé BALLS pocket's three.
pub(crate) const BAG_MENU_BALLS: [&str; 3] = ["GIVE", "TOSS", "CANCEL"];

/// The KEY ITEMS pocket's own (`OPEN_BAG_KEYITEMS`): row 0 opens or uses, row 1
/// is REGISTER (or DESELECT on the registered item).
pub(crate) const BAG_MENU_KEY: [&str; 3] = ["USE", "REGISTER", "CANCEL"];

/// Mail's own first row (`sContextMenuItems_CheckGiveTossCancel`): CHECK reads
/// the letter, and the ROM routes it through the same task as USE.
pub(crate) const BAG_MENU_MAIL: [&str; 4] = ["CHECK", "GIVE", "TOSS", "CANCEL"];

/// `sWindowTemplates` (src/bag.c — the table the pouch shares): the menu windows
/// at 10..13 by item count and the "…is selected." line at 6.
pub(crate) const BAG_WINDOWS: [(i32, i32, i32, i32); 5] = [
    (176, 136, 56, 16),
    (176, 120, 56, 32),
    (176, 104, 56, 48),
    (176, 88, 56, 64),
    (48, 120, 112, 32),
];

/// `AdjustQuantityAccordingToDPadInput` (src/menu_helpers.c:169): up +1
/// (wrapping to 1 past the cap), down -1 (wrapping to the cap at 0), right +10
/// and left -10 clamped into [1, max].
pub(crate) fn adjust_quantity(qty: u16, max: u16, dir: Direction) -> u16 {
    match dir {
        Direction::Up => {
            let v = qty + 1;
            if v > max { 1 } else { v }
        }
        Direction::Down => {
            if qty <= 1 { max } else { qty - 1 }
        }
        Direction::Right => (qty + 10).min(max),
        Direction::Left => qty.saturating_sub(10).max(1),
    }
}

impl BagMenu {
    /// What this pocket's item gets on A (`OpenContextMenu`'s own switch).
    pub(crate) fn rows_for(
        pocket: usize,
        registered: bool,
        name: &str,
        can_ride: bool,
    ) -> &'static [&'static str] {
        // The port's own tab order (`StartMenu::POCKETS`): 0 ITEMS, 1 POKé
        // BALLS, 2 TM CASE, 3 BERRY POUCH, 4 KEY ITEMS — the last three are the
        // ROM's KEY ITEMS pocket, so they get its table (row 0 opens or uses).
        match pocket {
            1 => &BAG_MENU_BALLS,
            2 | 3 | 4 => {
                if registered {
                    &["USE", "DESELECT", "CANCEL"]
                } else if name == "BICYCLE" && can_ride {
                    &["WALK", "REGISTER", "CANCEL"]
                } else if name == "TM_CASE" || name == "BERRY_POUCH" {
                    &["OPEN", "REGISTER", "CANCEL"]
                } else {
                    &BAG_MENU_KEY
                }
            }
            // Mail gets CHECK (`ItemIsMail`).
            _ if name.ends_with("_MAIL") => &BAG_MENU_MAIL,
            _ => &BAG_MENU_ITEMS,
        }
    }

    /// One frame of the menu and the toss chain. Returns (keep it up, the one
    /// request the frame produced).
    pub(crate) fn update(
        &mut self,
        input: &InputState,
        count: u16,
        slot: usize,
        sfx: &mut crate::sfx::SfxBus,
    ) -> (bool, Option<MenuAction>) {
        if let Some(step) = self.toss.as_mut() {
            return match step {
                TossStep::HowMany { qty } => {
                    let mut q = *qty;
                    for (dir, button) in [
                        (Direction::Up, GbButton::Up),
                        (Direction::Down, GbButton::Down),
                        (Direction::Right, GbButton::Right),
                        (Direction::Left, GbButton::Left),
                    ] {
                        if input.is_just_pressed(button) {
                            q = adjust_quantity(q, count.max(1), dir);
                        }
                    }
                    if input.is_just_pressed(GbButton::B) {
                        self.toss = None;
                    } else if input.is_just_pressed(GbButton::A) {
                        self.toss = Some(TossStep::Confirm { qty: q, yes: true });
                    } else {
                        self.toss = Some(TossStep::HowMany { qty: q });
                    }
                    (true, None)
                }
                TossStep::Confirm { qty, yes } => {
                    let yes = if input.is_just_pressed(GbButton::Up)
                        || input.is_just_pressed(GbButton::Down)
                        || input.is_just_pressed(GbButton::Left)
                        || input.is_just_pressed(GbButton::Right)
                    {
                        !*yes
                    } else {
                        *yes
                    };
                    if input.is_just_pressed(GbButton::B) {
                        self.toss = None;
                    } else if input.is_just_pressed(GbButton::A) {
                        self.toss = if yes {
                            Some(TossStep::Done { qty: *qty })
                        } else {
                            None
                        };
                    } else {
                        self.toss = Some(TossStep::Confirm { qty: *qty, yes });
                    }
                    (true, None)
                }
                TossStep::Done { qty } => {
                    if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                        // `Task_WaitAB_RedrawAndReturnToBag`: the item goes and
                        // the menu closes.
                        let qty = *qty;
                        self.toss = None;
                        return (false, Some(MenuAction::BagToss(slot, qty)));
                    }
                    (true, None)
                }
            };
        }
        // The option list itself (`Menu_ProcessInputNoWrapAround`, src/menu.c:
        // 376-393: SE_SELECT on a real move, on A and on B).
        if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
            self.cursor -= 1;
            sfx.play(firered_data::sfx::SE_SELECT);
        }
        if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < self.rows.len() {
            self.cursor += 1;
            sfx.play(firered_data::sfx::SE_SELECT);
        }
        if input.is_just_pressed(GbButton::B) {
            sfx.play(firered_data::sfx::SE_SELECT);
            return (false, None);
        }
        if !input.is_just_pressed(GbButton::A) {
            return (true, None);
        }
        sfx.play(firered_data::sfx::SE_SELECT);
        match self.rows[self.cursor] {
            // USE and the rows the ROM routes through the same task: OPEN (the
            // TM case / BERRY POUCH), CHECK (mail) and WALK (the bicycle).
            "USE" | "OPEN" | "CHECK" | "WALK" => {
                // The caller's own use (the party chooser for mon-targeted
                // items, the field use otherwise): hand it the slot.
                (false, Some(MenuAction::BagUse(slot)))
            }
            "GIVE" => {
                // The party page's give (`CB2_ChooseMonToGiveItem`).
                (false, Some(MenuAction::BagGive(slot)))
            }
            "TOSS" if count > 1 => {
                self.toss = Some(TossStep::HowMany { qty: 1 });
                (true, None)
            }
            "TOSS" => {
                self.toss = Some(TossStep::Confirm { qty: 1, yes: true });
                (true, None)
            }
            "REGISTER" => (false, Some(MenuAction::BagRegister(slot, false))),
            "DESELECT" => (false, Some(MenuAction::BagRegister(slot, true))),
            // CANCEL.
            _ => (false, None),
        }
    }

    /// The cursor row's own label (the tests read it).
    #[cfg(test)]
    pub(crate) fn rows_name(&self) -> &'static str {
        self.rows[self.cursor]
    }

    /// The message line the toss chain is showing, if any.
    pub(crate) fn message(&self, name: &str) -> Option<String> {
        match self.toss {
            Some(TossStep::HowMany { .. }) => Some(format!("Toss out how many\n{}?", name)),
            Some(TossStep::Confirm { qty, .. }) => {
                Some(format!("Throw away {} of\nthis item?", qty))
            }
            Some(TossStep::Done { qty }) => Some(format!("Threw away {}\n{}(s).", qty, name)),
            None => None,
        }
    }

    /// The own `×NNN` strip while the amount is being picked (`Task_TossItem_
    /// SelectMultiple`'s window 0 at the bag's (24,15) 5x4).
    pub(crate) fn quantity(&self) -> Option<u16> {
        match self.toss {
            Some(TossStep::HowMany { qty }) => Some(qty),
            _ => None,
        }
    }

    /// The YES/NO window's own cursor, while it is up.
    pub(crate) fn yes_no(&self) -> Option<bool> {
        match self.toss {
            Some(TossStep::Confirm { yes, .. }) => Some(yes),
            _ => None,
        }
    }

    /// A test's eye on the flow (`menu` / `toss-how-many` / `toss-confirm` /
    /// `toss-done`).
    #[cfg(test)]
    pub(crate) fn stage_name(&self) -> &'static str {
        match self.toss {
            Some(TossStep::HowMany { .. }) => "toss-how-many",
            Some(TossStep::Confirm { .. }) => "toss-confirm",
            Some(TossStep::Done { .. }) => "toss-done",
            None => "menu",
        }
    }
}
