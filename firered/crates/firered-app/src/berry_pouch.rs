//! Field Berry Pouch presentation uses the same original indexed renderer as
//! native Party/Bag returns. Sprite (40,76) is its center, not its top-left.
use crate::storage_item_bag::{BagRow, BagScreen, BagView};
use crate::storage_item_bag_render::{self as render, BagSprites};
use dotzuki_engine::render::FrameBuffer;

/// What the screen shows: the pocket's berries in its own order, the cursor and
/// the selected row's description — plus the A menu (`CreateNormalContextMenu`)
/// and the toss flow's own windows, when they are up.
pub struct PouchScreen<'a> {
    /// (item name, quantity) of every berry the pouch holds.
    pub rows: &'a [(String, u16)],
    pub cursor: usize,
    /// The selected berry's description, or the CLOSE row's own line.
    pub description: &'a str,
    /// The A menu's own row (window 13, `sOptions_UseGiveTossExit`), when it is
    /// up.
    pub menu: Option<usize>,
    /// The line one of the flow's message windows prints, when one is up.
    pub message: Option<PouchMessage>,
    /// The toss flow's own `×NNN` strip (window 0), when it is up.
    pub quantity: Option<u16>,
    /// The toss flow's YES/NO window (window 3) and its cursor.
    pub yes_no: Option<bool>,
}

/// One piece of a message window's line.
pub enum PouchPiece {
    /// Plain text in the normal font.
    Text(String),
    /// The row's own label: the small font's "No.NN" and the name — the ROM
    /// copies the *list row* itself into `{STR_VAR_1}`
    /// (`CopySelectedListMenuItemName`), control codes and all.
    Label,
}

/// A message window's own two lines, in pen order.
pub struct PouchMessage {
    /// The `sWindowTemplates_Variable` index (6..9 — all std-framed).
    pub window: usize,
    pub lines: [Vec<PouchPiece>; 2],
}

impl PouchMessage {
    /// A plain line of text.
    pub fn text(s: &str) -> PouchPiece {
        PouchPiece::Text(s.to_string())
    }
}


pub(crate) const MENU_ROWS: [&str; 4] = ["USE", "GIVE", "TOSS", "EXIT"];

pub(crate) fn native_rows(rows: &[(String,u16)]) -> Vec<BagRow> {
    let items=firered_data::ItemDb::shared();
    rows.iter().map(|(name,quantity)|BagRow {
        item_id:items.index_of(name).unwrap_or(0) as u16,quantity:*quantity,
    }).collect()
}

pub(crate) fn view(rows: &[BagRow], cursor: usize, scroll: usize, female: bool, selected: bool) -> BagView<'_> {
    BagView {screen:BagScreen::BerryPouch,rows,cursor:cursor.saturating_sub(scroll) as u16,
        items_above:scroll as u16,max_showed:(rows.len()+1).min(7) as u16,
        selected_item:rows.get(cursor).map_or(375,|r|r.item_id),female,frame:0,
        pocket:0,visual_pocket:0,pocket_switch_revealed_rows:None,selected_cursor:selected,
        message:None,message_chars:None,win0_v:0,fade_bg:0,fade_obj:0,wobble_remaining:0,
        scroll_arrows:!selected,switch_arrows:false}
}

pub(crate) fn new_sprites(rows: &[(String,u16)], cursor: usize, scroll: usize) -> BagSprites {
    BagSprites::new(&view(&native_rows(rows),cursor,scroll,false,false))
}

pub(crate) fn draw_owned(fb: &mut FrameBuffer, screen: &PouchScreen<'_>, sprites: &BagSprites,
    scroll: usize, female: bool, frame_type: u8, age: u32) {
    let rows=native_rows(screen.rows);
    let selected=screen.menu.is_some()||screen.message.is_some()||screen.quantity.is_some()||screen.yes_no.is_some();
    let v=view(&rows,screen.cursor,scroll,female,selected);
    render::draw(fb,&v,sprites,firered_data::ItemDb::shared());
    if !screen.description.is_empty() {render::pouch_context::preview_description(fb,&v,screen.description);}
    render::pouch_context::draw(fb,screen,v.selected_item,frame_type,age);
}

/// Static Studio preview. The game owns and advances BagSprites directly.
/// `wobble` selects an elapsed cursor-move frame; 12 or later is settled.
pub fn draw(fb: &mut FrameBuffer, screen: &PouchScreen<'_>, frame: u32, wobble: u32) {
    let scroll=screen.cursor.saturating_sub((screen.rows.len()+1).min(7)-1);
    let mut sprites=new_sprites(screen.rows,screen.cursor,scroll);
    let rows=native_rows(screen.rows);
    let item=rows.get(screen.cursor).map_or(375,|r|r.item_id);
    for _ in 0..2 {sprites.animate();}
    if wobble<12 {sprites.item_changed(item);for _ in 0..=wobble {sprites.animate();}}
    else {for _ in 0..frame%32 {sprites.animate();}}
    draw_owned(fb,screen,&sprites,scroll,false,crate::battle::user_frame_type(),frame);
}

#[cfg(test)]
#[path="berry_pouch_render_tests.rs"]
mod tests;
