//! The party screen (src/party_menu.c, PARTY_LAYOUT_SINGLE): the ROM's own
//! background sheet and tilemap, then the six slot boxes — each blitted from
//! its `sSlotTilemap_*` and carrying the mon's icon, nickname, level and HP.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::party_menu as pm;
use firered_data::pokedex::Mon;
use firered_data::IconDb;

pub(crate) mod sprites;
pub(crate) mod input;
pub(crate) mod video;
pub(crate) mod battle_summary;

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;
const TILE: i32 = 8;
/// A mon icon is a 32x32 sprite: its coordinate is the centre, so the art
/// starts half a sprite earlier (`sCenterToCornerVecTable`).
const ICON_HALF: i32 = 16;
/// The selected icon's bounce: `SpriteCB_BouncePartyMonIcon` holds one pose
/// for [`BOUNCE_HOLD`] frames and the other for the rest of
/// [`BOUNCE_CYCLE`] (`UpdateMonIconFrame`'s counter plus the loop's JUMP —
/// measured off the ROM's frames, docs/regression-m848).
const BOUNCE_CYCLE: u32 = 15;
const BOUNCE_HOLD: u32 = 7;

/// One party screen's own data: the party as the screen needs it (the app's
/// `Mon` carries everything), the cursor and the box states.
pub struct PartyScreen<'a> {
    /// The party in *screen* order (a battle's screen puts the two actives in
    /// the first two slots — the ROM reorders the party the same way).
    pub party: &'a [&'a Mon],
    /// `gPartyMenu.slotId`: the box the cursor sits on, or `None` when the
    /// cursor is on the CANCEL button (`SLOT_CANCEL`).
    pub slot_id: Option<usize>,
    /// Slots the battle already has out: their box takes the "picked for
    /// action" bank (`sPartyBoxSelectedForActionPalIds*`).
    pub on_field: &'a [usize],
    /// Compatibility clock for callers without a live icon owner. Native
    /// party callbacks pass a published `sprites::Snapshot` instead.
    pub age: u32,
    /// Message printed in the bottom window (`PARTY_MSG_CHOOSE_MON`'s
    /// "Choose a POKéMON." until a refusal replaces it).
    pub message: &'a str,
    /// The action window a selected mon opens (`DisplaySelectionWindow` with
    /// `SetPartyMonFieldSelectionActions`' rows, docs/regression-m452).
    pub action_menu: Option<ActionMenu<'a>>,
    /// The move chooser the bag's PP items open on a selected mon
    /// (`ShowMoveSelectWindow`, party_menu.c:4548-4571): the mon's four move
    /// names in their own window, "Restore which move?" in the message band.
    pub move_window: Option<MoveWindow<'a>>,
    /// The field-move description band (`ToggleFieldMoveDescriptionWindow`,
    /// src/party_menu.c:2620-2646): while the *action window's* cursor sits on
    /// a field-move row, the page shows that move's own line in
    /// `sFieldMoveDescriptionWindowTemplate`'s window — (0, 13) 18x3, the
    /// 144x24 help band at the page's left edge. It goes away the moment the
    /// cursor leaves the field-move rows (or a row is chosen).
    pub field_move_desc: Option<&'a str>,
}

/// The party screen's move list: `sMoveSelectWindowTemplate`'s window with
/// one row per move slot, and the page's own line swapped for
/// `PARTY_MSG_RESTORE_WHICH_MOVE` / `PARTY_MSG_BOOST_PP_WHICH_MOVE`.
#[derive(Clone, Copy)]
pub struct MoveWindow<'a> {
    /// The four move names, empty slots included (they print nothing and the
    /// cursor walks over them: `moveCount` in `ShowMoveSelectWindow`).
    pub moves: &'a [&'a str],
    pub cursor: usize,
}

/// The party screen's action window: one row per action, a ▶ on `cursor`, and
/// the window's own "Do what with this POKéMON?" line replacing the page's
/// message.
#[derive(Clone, Copy)]
pub struct ActionMenu<'a> {
    pub items: &'a [&'a str],
    pub cursor: usize,
    /// The window's own place and size, when it is not the action window's
    /// `SetWindowTemplateFields(2, 19, 19 - actions * 2, 10, actions * 2, …)`:
    /// the mail's own `sMailReadTakeWindowTemplate` (19, 13) 10x6 is fixed
    /// whatever its three rows (`DisplaySelectionWindow(SELECTWINDOW_MAIL)`).
    pub rect: Option<(i32, i32, i32, i32)>,
    /// The page's own line while this window is up (`PARTY_MSG_DO_WHAT_WITH_
    /// MAIL` for the mail's: "Do what with the MAIL?").
    pub message: Option<&'a str>,
}

impl<'a> ActionMenu<'a> {
    /// The `SetPartyMonSelectionActions` window (SUMMARY / ITEM / …).
    pub fn rows(items: &'a [&'a str], cursor: usize) -> Self {
        Self { items, cursor, rect: None, message: None }
    }
}

impl PartyScreen<'_> {
    /// The palette bank state of one box. The cursor's own box wins: the ROM
    /// animates the slot it sits on, whatever else the box would show.
    fn state_of(&self, slot: usize) -> pm::BoxState {
        if self.slot_id == Some(slot) && self.party.get(slot).is_some() {
            return pm::BoxState::CurrentSelection;
        }
        match self.party.get(slot).copied() {
            None => pm::BoxState::Empty,
            Some(mon) if mon.hp == 0 => pm::BoxState::Fainted,
            Some(_) if self.on_field.contains(&slot) => pm::BoxState::SelectedForAction,
            Some(_) => pm::BoxState::Normal,
        }
    }
}

fn put(fb: &mut FrameBuffer, x: i32, y: i32, c: [u8; 3]) {
    if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
        fb.set_pixel(x as u32, y as u32, Rgba::new(c[0], c[1], c[2], 255));
    }
}

/// The windows clip what is printed into them (`PutWindowTilemap`'s rect);
/// sprites (the mon icons) are a separate layer and are not clipped.
#[derive(Clone, Copy)]
struct Clip(i32, i32, i32, i32);

impl Clip {
    fn has(self, x: i32, y: i32) -> bool {
        (self.0..self.2).contains(&x) && (self.1..self.3).contains(&y)
    }
}

/// FONT_SMALL text clipped to a window rect (the party boxes clip their
/// nicknames and numbers at the box edge).
fn text_small_clipped(
    fb: &mut FrameBuffer,
    clip: Clip,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
) {
    use firered_data::{SmallFont, SMALL_GLYPH_H, SMALL_GLYPH_W};
    let mut pen_x = x;
    for ch in s.chars() {
        let Some(code) = SmallFont::code_char(ch) else {
            pen_x += 6;
            continue;
        };
        for gy in 0..SMALL_GLYPH_H {
            for gx in 0..SMALL_GLYPH_W {
                let c = match SmallFont::shade(code, gx, gy) {
                    1 => ink,
                    2 => shadow,
                    _ => continue,
                };
                let (px, py) = (pen_x + gx as i32, y + gy as i32);
                if clip.has(px, py) {
                    fb.set_pixel(px as u32, py as u32, c);
                }
            }
        }
        pen_x += SmallFont::width(code) as i32;
    }
}

/// One small-font glyph by code, clipped to a slot (`{LV_2}`'s ligature — the
/// ROM prints `gText_Lv` before the level's digits, party_menu.c:2335).
fn glyph_small_clipped(
    fb: &mut FrameBuffer,
    clip: Clip,
    x: i32,
    y: i32,
    code: u16,
    ink: Rgba,
    shadow: Rgba,
) {
    use firered_data::{SmallFont, SMALL_GLYPH_H, SMALL_GLYPH_W};
    for gy in 0..SMALL_GLYPH_H {
        for gx in 0..SMALL_GLYPH_W {
            let c = match SmallFont::shade(code, gx, gy) {
                1 => ink,
                2 => shadow,
                _ => continue,
            };
            let (px, py) = (x + gx as i32, y + gy as i32);
            if clip.has(px, py) {
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }
}

/// The party background: the sheet's 32x32 u16 tilemap shown from its top-left
/// 30x20 tiles, each entry picking the bank the tile's nibbles read from.
fn draw_background(fb: &mut FrameBuffer, cancel_selected: bool, multiple: Option<u8>) {
    let map = pm::bg_map();
    let tiles = pm::bg_tiles();
    // Resolve palette/style lookups once per draw, not for every screen pixel.
    // Keep all 16 tilemap banks, including colour()'s native bank wrapping.
    let palette: [[u8; 3]; 256] =
        std::array::from_fn(|index| crate::studio_ui::party_colour(pm::colour(index)));
    for ty in 0..SCREEN_H / TILE {
        for tx in 0..SCREEN_W / TILE {
            let e = ((ty * 32 + tx) * 2) as usize;
            let mut entry = u16::from_le_bytes([map[e], map[e + 1]]);
            if (23..30).contains(&tx) {
                if let Some(cursor) = multiple {
                    let button = if (16..18).contains(&ty) { Some((pm::confirm_button_tiles(), 16, 6)) }
                        else if (18..20).contains(&ty) { Some((pm::cancel_button_tiles(), 18, 7)) } else { None };
                    if let Some((tiles, top, slot)) = button {
                        let offset = (((ty - top) * 7 + tx - 23) * 2) as usize;
                        entry = u16::from_le_bytes([tiles[offset], tiles[offset + 1]]) & 0x0FFF;
                        entry |= (if cursor == slot { 2 } else { 1 }) << 12;
                    }
                } else if (17..19).contains(&ty) {
                    entry = (entry & 0x0FFF) | (if cancel_selected { 2 } else { 1 }) << 12;
                }
            }
            let (idx, bank) = ((entry & 0x3FF) as usize, ((entry >> 12) & 0xF) as u8);
            for y in 0..TILE {
                for x in 0..TILE {
                    let gx = if entry & 0x400 != 0 { TILE - 1 - x } else { x };
                    let gy = if entry & 0x800 != 0 { TILE - 1 - y } else { y };
                    let nibble = tiles[idx * 64 + (gy * TILE + gx) as usize];
                    put(
                        fb,
                        tx * TILE + x,
                        ty * TILE + y,
                        palette[bank as usize * 16 + nibble as usize],
                    );
                }
            }
        }
    }
}

/// Blit a slot tilemap into its box, each tile nibble coloured from the bank
/// its box state puts it in (`LoadPartyBoxPalette`'s per-slot swaps).
fn blit_slot(
    fb: &mut FrameBuffer,
    kind: pm::SlotTilemap,
    ox: i32,
    oy: i32,
    state: pm::BoxState,
) {
    let (w, h) = kind.size();
    let map = kind.tiles();
    let tiles = pm::bg_tiles();
    let palette: [[u8; 3]; 16] = std::array::from_fn(|nibble| {
        crate::studio_ui::party_colour(pm::colour(
            state.bank_of(nibble as u8) as usize * 16 + nibble,
        ))
    });
    for ty in 0..h {
        for tx in 0..w {
            let idx = map[(ty * w + tx) as usize] as usize;
            for y in 0..TILE {
                for x in 0..TILE {
                    let nibble = tiles[idx * 64 + (y * TILE + x) as usize];
                    // A window tile's index 0 is transparent — the layer
                    // below (the party background) shows through.
                    if nibble == 0 {
                        continue;
                    }
                    put(
                        fb,
                        ox + tx * TILE + x,
                        oy + ty * TILE + y,
                        palette[nibble as usize],
                    );
                }
            }
        }
    }
}

/// Blit one frame of a sprite sheet (frames left to right, top to bottom)
/// with `(cx, cy)` as the frame's own centre — the ROM's sprites carry
/// centres (`sCenterToCornerVecTable`).
fn blit_frame(
    fb: &mut FrameBuffer,
    sheet: &[u8],
    frame_w: i32,
    frame_h: i32,
    frames_per_row: usize,
    frame: usize,
    cx: i32,
    cy: i32,
) {
    let (fx, fy) = (frame % frames_per_row, frame / frames_per_row);
    let row_w = frames_per_row as i32 * frame_w;
    for y in 0..frame_h {
        for x in 0..frame_w {
            let i = ((fy as i32 * frame_h + y) * row_w + fx as i32 * frame_w + x) as usize * 4;
            if i + 3 >= sheet.len() || sheet[i + 3] == 0 {
                continue;
            }
            put(
                fb,
                cx - frame_w / 2 + x,
                cy - frame_h / 2 + y,
                [sheet[i], sheet[i + 1], sheet[i + 2]],
            );
        }
    }
}

/// The ailment icon frame `UpdatePartyMonAilmentGfx` picks (`status - 1`):
/// poison, paralysis, sleep, freeze, burn (`sSpriteTemplate_StatusCondition`).
fn status_frame(status: &firered_data::battle::StatusCondition) -> Option<usize> {
    use firered_data::battle::StatusCondition as S;
    match status {
        S::Poison => Some(0),
        S::Paralysis => Some(1),
        S::Sleep(turns) if *turns > 0 => Some(2),
        S::Freeze => Some(3),
        S::Burn => Some(4),
        _ => None,
    }
}

/// GetMonAilment prioritizes zero HP over the saved primary status. PKRS
/// shares the no-icon/visible-level branch, including retained raw PKRS bytes.
fn party_status_frame(mon: &Mon) -> Option<usize> {
    if mon.hp == 0 { Some(6) }
    else { mon.status.as_ref().and_then(status_frame) }
}

fn blit_icon(fb: &mut FrameBuffer, art: &[u8], ox: i32, oy: i32) {
    for y in 0..firered_data::ICON_H as i32 {
        for x in 0..firered_data::ICON_W as i32 {
            let i = ((y * firered_data::ICON_W as i32 + x) * 4) as usize;
            if art[i + 3] == 0 {
                continue;
            }
            put(fb, ox + x, oy + y, [art[i], art[i + 1], art[i + 2]]);
        }
    }
}

/// Draw the whole screen for `layout`: background, the six boxes, the CANCEL
/// button, then the per-box content (the icons last, on the sprite layer).
pub fn draw_with_icons(icons:&IconDb,fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen){draw_layers_with_descriptions(icons,fb,layout,screen,None,true,None,None);}

/// Same as [`draw_with_icons`], shifting individual slot boxes and their sprites
/// horizontally during `Task_SlideSelectedSlotsOffscreen` / `Onscreen`.
pub fn draw_with_icons_and_offsets(
    icons: &IconDb,
    fb: &mut FrameBuffer,
    layout: pm::Layout,
    screen: &PartyScreen,
    slot_x_offsets: &[i32; 6],
) {
    draw_layers_with_sprites_and_offsets(
        icons, fb, layout, screen, None, true, None, None, None, slot_x_offsets,
    );
}

pub fn draw(fb: &mut FrameBuffer, layout: pm::Layout, screen: &PartyScreen) {draw_layers(fb,layout,screen,None);}

/// PARTY_MENU_TYPE_CHOOSE_MULTIPLE_MONS for Cable Club / the visiting trainer.
/// The caller owns input/tasks and returns; this view preserves native BG/OBJ
/// fade ownership and renders the selected order rather than ordinary HP.
pub(crate) fn draw_choose_multiple(
    fb: &mut FrameBuffer, party: &[&Mon], cursor: u8,
    order: firered_data::party_battle_selection::SelectedPartyOrder,
    age: u32, message: &str, actions: Option<ActionMenu<'_>>, std_message_visible: bool,
    fade: &crate::fade::PaletteFade,
) {
    assert!(party.len() <= 6 && cursor <= 7, "original physical party slots and buttons");
    let indices = order.native_indices();
    let labels: Vec<Vec<u8>> = party.iter().enumerate().map(|(slot, mon)| {
        let label = if !firered_data::party_battle_selection::SelectedPartyOrder::eligible(mon) {
            "NOT ABLE"
        } else if let Some(rank) = indices.iter().position(|&chosen| chosen as usize == slot + 1) {
            ["FIRST", "SECOND", "THIRD"][rank]
        } else { "ABLE" };
        firered_data::field_text_native::literal_buffer(label).expect("original party entry label")
    }).collect();
    let descriptions: Vec<_> = labels.iter().map(|bytes| Some(bytes.as_slice())).collect();
    let screen = PartyScreen {
        party, slot_id: (usize::from(cursor) < party.len()).then_some(usize::from(cursor)),
        on_field: &[], age, message, action_menu: actions, move_window: None, field_move_desc: None,
    };
    draw_palette_faded_with_icons_and_descriptions(IconDb::shared(),fb,pm::Layout::Single,
        &screen,fade,std_message_visible,&descriptions,Some(cursor));
}

#[cfg(test)]
mod choose_buttons_original_tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Case { multiple: u8, cursor: u8 }

    #[test]
    fn original_c_description_font_and_colors_match_all_five_entry_labels() {
        #[derive(serde::Deserialize)]
        struct Label { codes: Vec<u8> }
        let labels:Vec<Label>=serde_json::from_str(include_str!("../../../assets/party_choose_native/descriptions.json")).unwrap();
        let frames=include_bytes!("../../../assets/party_choose_native/descriptions.rgba");
        assert_eq!(labels.len(),5);
        for (index,label) in labels.into_iter().enumerate() {
            let mut bytes=label.codes;bytes.push(255);
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(17,33,51));
            draw_party_description(&mut fb,pm::Layout::Single,0,&bytes);
            let expected=&frames[index*64*16*4..(index+1)*64*16*4];
            let mut differences=0;
            for y in 0..16 {for x in 0..64 {
                let actual=((y+58)*240+x+20)*4;let offset=(y*64+x)*4;
                differences+=usize::from(fb.data[actual..actual+4]!=expected[offset..offset+4]);
            }}
            assert_eq!(differences,0,"original FONT_NORMAL_COPY_1 label {index}");
        }
    }

    #[test]
    fn original_c_bg_tilemap_palette_sprite_and_window_calls_match_all_five_button_states() {
        let cases: Vec<Case> = serde_json::from_str(include_str!("../../../assets/party_choose_native/cases.json")).unwrap();
        let backgrounds = include_bytes!("../../../assets/party_choose_native/backgrounds.rgba");
        let buttons = include_bytes!("../../../assets/party_choose_native/buttons.rgba");
        assert_eq!(cases.len(), 5);
        assert_eq!(pm::small_pokeball(), include_bytes!("../../../assets/party_choose_native/small_pokeball.rgba"));
        for (index, case) in cases.iter().enumerate() {
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
            let multiple = (case.multiple != 0).then_some(case.cursor);
            draw_background(&mut fb, case.cursor == 7, multiple);
            let expected = &backgrounds[index*240*160*4..(index+1)*240*160*4];
            let differences = fb.data.chunks_exact(4).zip(expected.chunks_exact(4)).filter(|(a,b)| a != b).count();
            assert_eq!(differences,0,"original BG1 edits state {index}");
            // Isolate button planes: empty party slots end above y128, and
            // the message frame ends left of x184.
            let screen = PartyScreen { party:&[], slot_id:(case.cursor<6).then_some(0), on_field:&[], age:0,
                message:"", action_menu:None, move_window:None, field_move_desc:None };
            draw_layers_with_descriptions(IconDb::shared(),&mut fb,pm::Layout::Single,&screen,None,false,None,multiple);
            let expected = &buttons[index*56*32*4..(index+1)*56*32*4];
            let mut differences = 0;
            for y in 0..32 { for x in 0..56 {
                let actual = ((y+128)*240+x+184)*4;
                let offset = (y*56+x)*4;
                differences += usize::from(fb.data[actual..actual+4] != expected[offset..offset+4]);
            }}
            assert_eq!(differences,0,"original BG1/OBJ/window composition state {index}");
        }
    }

    #[test]
    fn choose_multiple_view_renders_order_and_ineligible_members_with_original_buttons() {
        let dex = firered_data::Pokedex::load();
        let mut party = ["CHARMANDER","SQUIRTLE","BULBASAUR","PIKACHU","PIDGEY","MEOWTH"]
            .map(|species| Mon::new(&dex,species,50,&["TACKLE"]));
        party[4].is_egg=true;party[5].hp=0;
        let mut order = firered_data::party_battle_selection::SelectedPartyOrder::default();
        for slot in [2,0,3] {order.enter(&party,slot).unwrap();}
        let refs:Vec<_>=party.iter().collect();
        let fade=crate::fade::PaletteFade::begin(0,0,0,crate::fade::FadeColor::Black,false);
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        draw_choose_multiple(&mut fb,&refs,6,order,0,"Choose POKéMON and confirm.",None,true,&fade);
        // The same original C button region remains intact on the complete
        // populated screen, after description labels, icons and message.
        let expected=include_bytes!("../../../assets/party_choose_native/buttons.rgba");
        let expected=&expected[3*56*32*4..4*56*32*4];
        for y in 0..32 {for x in 0..56 {
            let actual=((y+128)*240+x+184)*4;let offset=(y*56+x)*4;
            assert_eq!(&fb.data[actual..actual+4],&expected[offset..offset+4],"full chooser button ({x},{y})");
        }}
        if let Some(path)=std::env::var_os("FIRERED_CHOOSE_RENDER_CAPTURE") {
            fb.save_png(std::path::Path::new(&path)).unwrap();
        }
    }
}

fn draw_layers(fb: &mut FrameBuffer, layout: pm::Layout, screen: &PartyScreen,objects:Option<&mut FrameBuffer>) {
    draw_layers_with_std_message(fb,layout,screen,objects,true);
}

fn draw_layers_with_std_message(fb: &mut FrameBuffer, layout: pm::Layout, screen: &PartyScreen,objects:Option<&mut FrameBuffer>,std_message_visible:bool) {
    draw_layers_with_descriptions(IconDb::shared(),fb,layout,screen,objects,std_message_visible,None,None);
}

fn draw_layers_with_descriptions(icons:&IconDb,fb: &mut FrameBuffer, layout: pm::Layout, screen: &PartyScreen,objects:Option<&mut FrameBuffer>,std_message_visible:bool,descriptions:Option<&[Option<&[u8]>]>,multiple:Option<u8>) {
    draw_layers_with_sprites(icons,fb,layout,screen,objects,std_message_visible,descriptions,multiple,None);
}

fn draw_layers_with_sprites(icons:&IconDb,fb: &mut FrameBuffer, layout: pm::Layout, screen: &PartyScreen,objects:Option<&mut FrameBuffer>,std_message_visible:bool,descriptions:Option<&[Option<&[u8]>]>,multiple:Option<u8>,native:Option<&sprites::PartySprites>) {
    draw_layers_with_sprites_and_offsets(icons, fb, layout, screen, objects, std_message_visible, descriptions, multiple, native, &[0; 6]);
}

fn draw_layers_with_sprites_and_offsets(icons:&IconDb,fb: &mut FrameBuffer, layout: pm::Layout, screen: &PartyScreen,mut objects:Option<&mut FrameBuffer>,std_message_visible:bool,descriptions:Option<&[Option<&[u8]>]>,multiple:Option<u8>,native:Option<&sprites::PartySprites>,slot_x_offsets:&[i32;6]) {
    // These are edits to BG1's tilemap/palette, not a layer hidden behind
    // its opaque base image (party_menu.c DrawCancelConfirmButtons).
    draw_background(fb, screen.slot_id.is_none(), multiple);
    let (ink, shadow) = pm::box_ink();
    let (ink,shadow)=(crate::studio_ui::party_colour(ink),crate::studio_ui::party_colour(shadow));
    let ink = Rgba::new(ink[0], ink[1], ink[2], 255);
    let shadow = Rgba::new(shadow[0], shadow[1], shadow[2], 255);
    // The mon icons are sprites: drawn last, on top of the windows.
    let mut sprite_layer: Vec<(&str, u32, i32, i32, usize)> = Vec::new();
    let mut background_after_objects=objects.as_ref().map(|_|FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(fb.width,fb.height),Rgba::new(0,0,0,0)));
    for slot in 0..6 {
        let (old_x,old_y)=layout.window_origin(slot);
        let (base_ox,oy)=crate::studio_ui::party_menu().map(|s|s.origin(layout,slot)).unwrap_or((old_x,old_y));
        let ox = base_ox + slot_x_offsets[slot];
        let state = screen.state_of(slot);
        let description = descriptions.and_then(|rows|rows.get(slot)).copied().flatten();
        let Some(&mon) = screen.party.get(slot) else {
            // An empty slot blits the wide "empty" tilemap into the box.
            let kind=if crate::studio_ui::party_menu().is_some()&&layout.is_left_column(slot){pm::SlotTilemap::MainNoHp}else{pm::SlotTilemap::WideEmpty};
            blit_slot(fb, kind, ox, oy, state);
            continue;
        };
        // DisplayPartyPokemonData branches on MON_DATA_IS_EGG. The no-HP
        // box removes the bar's template as well as its text/fill.
        let slot_tilemap = if mon.is_egg || description.is_some() {
            if layout.is_left_column(slot) { pm::SlotTilemap::MainNoHp }
            else { pm::SlotTilemap::WideNoHp }
        } else { layout.slot_tilemap(slot) };
        blit_slot(fb, slot_tilemap, ox, oy, state);
        let rects = layout.info_rects(slot);
        let mut coords = layout.sprite_coords(slot);
        for pair in coords.chunks_exact_mut(2){pair[0]+=ox-old_x;pair[1]+=oy-old_y;}
        // AnimateSelectedPartyIcon: an unselected slot's icon sits four
        // pixels in from its sprite coords (the left column's boxes ride
        // `y2 = -4`, the rows `x2 = -4`); the cursor's slot flips between the
        // icon's two poses and rides `y2 = -3` / `+1` with them
        // (`SpriteCB_BouncePartyMonIcon`).
        //
        // The cadence is `UpdateMonIconFrame`'s, not the anim's own 6 frames
        // (docs/regression-m848, measured off the ROM's frames): a pose is
        // *issued* when its delay counter runs out, the counter burns one
        // frame running 1 → 0, and the loop's `ANIMCMD_JUMP` costs another
        // frame with no pose — so the icon holds **7 frames at `-3`, then 8
        // at `+1`** (a 15-frame cycle), which is what the ROM's own frames
        // alternate with.
        let (ix, iy, frame) = if screen.slot_id == Some(slot) {
            let phase = if screen.age % BOUNCE_CYCLE < BOUNCE_HOLD { 0 } else { 1 };
            (
                coords[0],
                coords[1] + if phase == 0 { -3 } else { 1 },
                phase as usize,
            )
        } else if layout.is_left_column(slot) {
            (coords[0], coords[1] - 4, 0)
        } else {
            (coords[0] - 4, coords[1], 0)
        };
        // The icon getter is SPECIES_OR_EGG, separately from the raw egg
        // flag used by the window above (a bad-only mon also uses egg art).
        if native.is_none() {
            sprite_layer.push((mon.species_or_egg(), mon.personality, ix, iy, frame));
        // The marks are sprites too: the ball (open on the cursor's slot),
        // the held-item mark (frame 1 for mail) and the ailment icon.
        let ball = if screen.slot_id == Some(slot) { 1 } else { 0 };
        blit_frame_layer(
            fb,objects.as_deref_mut(),
            pm::pokeball(),
            pm::POKEBALL_W,
            pm::POKEBALL_H,
            1,
            ball,
            coords[6],
            coords[7],
        );
        if mon.held_item.is_some() {
            let mail = mon
                .held_item
                .as_deref()
                .is_some_and(|i| i.contains("MAIL"));
            blit_frame_layer(
                fb,objects.as_deref_mut(),
                pm::hold_icons(),
                pm::HOLD_ICON_W,
                pm::HOLD_ICON_H,
                1,
                if mail { 1 } else { 0 },
                coords[2],
                coords[3],
            );
        }
        if let Some(frame) = party_status_frame(mon) {
            blit_frame_layer(
                fb,objects.as_deref_mut(),
                pm::status_icons(),
                pm::STATUS_ICON_W,
                pm::STATUS_ICON_H,
                // Asset frames are packed consecutively, not in the
                // original PNG's eight-column row.
                1,
                frame,
                coords[4],
                coords[5],
            );
        }
        }
        draw_party_box_values_with_description_offset(fb,layout,slot,mon,description,slot_x_offsets[slot]);
        if let Some(bg)=background_after_objects.as_mut() {
            bg.clear(Rgba::new(0,0,0,0));draw_party_box_values_with_description_offset(bg,layout,slot,mon,description,slot_x_offsets[slot]);
            if let Some(objects)=objects.as_deref_mut() {clear_covered_objects(objects,bg);}
        }
    }
    for (species, personality, x, y, frame) in sprite_layer {
        if let Some(art) = icons.icon_frame_for(species, personality, frame, true) {
            // Sprites carry their *centre*; a 32x32 icon spans centre-16.
            blit_icon_layer(fb,objects.as_deref_mut(),art,x - ICON_HALF,y - ICON_HALF);
        }
    }
    if let Some(native) = native {
        // The original OAM sort puts held/status before mon icons and balls.
        // These pixels come from published OAM/OBJ VRAM, including CANCEL.
        native.draw(fb);
        if let Some(objects) = objects.as_deref_mut() { native.draw(objects); }
    }
    // The bottom window's own message (the ROM prints it at the window's
    // (2, 2) with the message-box palette).
    // The CANCEL button (`DrawCancelConfirmButtons` copies its 7x2 tilemap
    // onto BG1 at tiles (23, 18), the entries keeping their own bank) and its
    // "CANCEL" window, then the bottom window's message.
    // The CANCEL button's BG1 palette is swapped while the cursor sits on it
    // (`AnimatePartySlot`'s SLOT_CANCEL: SetBgTilemapPalette(..., 1 or 2)).
    // The CANCEL button's own ball sits at (198, 148) — open while the
    // cursor is on the button (`PartyMenuStartSpriteAnim(spriteId, animNum)`).
    if native.is_none() { if let Some(cursor) = multiple {
        for (slot, y) in [(6, 136), (7, 152)] {
            blit_frame_layer(fb, objects.as_deref_mut(), pm::small_pokeball(),
                16, 16, 1, usize::from(cursor == slot), 191, y);
        }
    } else {
        let (bx, by) = pm::CANCEL_BALL;
        blit_frame_layer(fb, objects.as_deref_mut(), pm::pokeball(), pm::POKEBALL_W,
            pm::POKEBALL_H, 1, if screen.slot_id.is_none() { 1 } else { 0 }, bx, by);
    } }
    draw_party_foreground_with_std_message(fb,layout,screen,std_message_visible,multiple);
    if let Some(objects)=objects {
        let mut foreground=background_after_objects.unwrap();foreground.clear(Rgba::new(0,0,0,0));
        draw_party_foreground_with_std_message(&mut foreground,layout,screen,std_message_visible,multiple);clear_covered_objects(objects,&foreground);
    }
}

fn clear_covered_objects(objects:&mut FrameBuffer,bg:&FrameBuffer) {
    for (obj,bg) in objects.data.chunks_exact_mut(4).zip(bg.data.chunks_exact(4)) {if bg[3]!=0 {obj[3]=0;}}
}
fn draw_party_box_values(fb:&mut FrameBuffer,layout:pm::Layout,slot:usize,mon:&Mon) {
    draw_party_box_values_with_description(fb,layout,slot,mon,None);
}
fn draw_party_box_values_with_description(fb:&mut FrameBuffer,layout:pm::Layout,slot:usize,mon:&Mon,description:Option<&[u8]>) {
    draw_party_box_values_with_description_offset(fb, layout, slot, mon, description, 0);
}
fn draw_party_box_values_with_description_offset(fb:&mut FrameBuffer,layout:pm::Layout,slot:usize,mon:&Mon,description:Option<&[u8]>,dx_px:i32) {
    let (base_ox,oy)=crate::studio_ui::party_menu().map(|s|s.origin(layout,slot)).unwrap_or_else(||layout.window_origin(slot));
    let ox = base_ox + dx_px;
    let (_,_,w,h)=layout.windows()[slot];
    let clip=Clip(ox.max(0),oy.max(0),(ox+w*TILE).min(SCREEN_W),(oy+h*TILE).min(SCREEN_H));
    let rects=layout.info_rects(slot);
    let (ink,shadow)=pm::box_ink();let (ink,shadow)=(crate::studio_ui::party_colour(ink),crate::studio_ui::party_colour(shadow));let ink=Rgba::new(ink[0],ink[1],ink[2],255);let shadow=Rgba::new(shadow[0],shadow[1],shadow[2],255);
        // Original ordinary egg row prints only the nickname; icon, ball,
        // held item and status remain independent sprite paths.
        if mon.is_egg {
            text_small_clipped(fb,clip,ox+rects[0].0,oy+rects[0].1,mon.display_name(),ink,shadow);
            if let Some(bytes)=description {draw_party_description(fb,layout,slot,bytes);}
            return;
        }
        // The gender symbol prints in its own two colours (`sGenderPalOffsets`
        // filled from the male/female id sets).
        if let Some(female) = mon.female {
            let (g_ink, g_shadow) = pm::gender_colours(female);
            text_small_clipped(
                fb,
                clip,
                ox + rects[2].0,
                oy + rects[2].1,
                if female { "♀" } else { "♂" },
                Rgba::new(g_ink[0], g_ink[1], g_ink[2], 255),
                Rgba::new(g_shadow[0], g_shadow[1], g_shadow[2], 255),
            );
        }
        text_small_clipped(
            fb,
            clip,
            ox + rects[0].0,
            oy + rects[0].1,
            mon.display_name(),
            ink,
            shadow,
        );
        // DisplayPartyPokemonLevelCheck prints LV only for NONE/PKRS;
        // a visible ailment/FNT OBJ occupies the same field.
        if party_status_frame(mon).is_none() {
        glyph_small_clipped(
            fb,
            clip,
            ox + rects[1].0,
            oy + rects[1].1,
            crate::battle::CHAR_LV_2,
            ink,
            shadow,
        );
        text_small_clipped(
            fb,
            clip,
            ox + rects[1].0 + 8,
            oy + rects[1].1,
            &mon.level.to_string(),
            ink,
            shadow,
        );
        }
        if let Some(bytes)=description {
            draw_party_description(fb,layout,slot,bytes);
            return;
        }
        // HP and max HP are the ROM's two right-aligned 3-digit fields, each
        // carrying its own slash — "  8/" at the HP rect and "/ 24" at the
        // max-HP rect, which overlap by the slash's width
        // (DisplayPartyPokemonHP / DisplayPartyPokemonMaxHP).
        text_small_clipped(
            fb,
            clip,
            ox + rects[3].0,
            oy + rects[3].1,
            &format!("{:>3}/", mon.hp.min(999)),
            ink,
            shadow,
        );
        text_small_clipped(
            fb,
            clip,
            ox + rects[4].0,
            oy + rects[4].1,
            &format!("/{:>3}", mon.max_hp.min(999)),
            ink,
            shadow,
        );
        // The 48-px, three-row HP bar (DisplayPartyPokemonHPBar): half of it
        // sits on the bar rect's first row, the other two rows below.
        let (bar_x, bar_y, bar_w, _) = rects[5];
        let width = bar_w.max(1) as u32;
        let frac = firered_data::battle::scaled_hp_fraction(mon.hp, mon.max_hp).min(width);
        let (fill_top, fill_low, empty_top, empty_low) =
            pm::hp_bar_colours(mon.hp, mon.max_hp.max(1));
        for dx in 0..width as i32 {
            let filled = (dx as u32) < frac;
            let (top, lo) = if filled {
                (fill_top, fill_low)
            } else {
                (empty_top, empty_low)
            };
            put(fb, ox + bar_x + dx, oy + bar_y, top);
            put(fb, ox + bar_x + dx, oy + bar_y + 1, lo);
            put(fb, ox + bar_x + dx, oy + bar_y + 2, lo);
        }
}

fn draw_party_description(fb:&mut FrameBuffer,layout:pm::Layout,slot:usize,bytes:&[u8]) {
    // sPartyBoxInfoRects description rects: left(12,34,64,16),
    // right(77,4,64,16). The source uses FONT_NORMAL_COPY_1 with the
    // transparent/light-gray/dark-gray color triple, not FONT_SMALL.
    let (ox,oy)=crate::studio_ui::party_menu().map(|s|s.origin(layout,slot)).unwrap_or_else(||layout.window_origin(slot));
    let (x,y)=if layout.is_left_column(slot) {(12,34)} else {(77,4)};
    let mut window=firered_data::TextWindow::new(64,16,0);
    crate::mail_read_render::print(&mut window,bytes,0,0,[0,3,2])
        .expect("original native Party description label");
    for gy in 0..16 {for gx in 0..64 {
        let color=window.at(gx,gy);
        if color!=0 {put(fb,ox+x+gx as i32,oy+y+gy as i32,
            pm::colour(usize::from(pm::BOX_BANK)*16+usize::from(color)));}
    }}
}

fn draw_party_foreground(fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen) {
    draw_party_foreground_with_std_message(fb,layout,screen,true,None);
}

fn draw_party_foreground_with_std_message(fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen,std_message_visible:bool,multiple:Option<u8>) {
    let (ink,shadow)=pm::box_ink();let (ink,shadow)=(crate::studio_ui::party_colour(ink),crate::studio_ui::party_colour(shadow));let ink=Rgba::new(ink[0],ink[1],ink[2],255);let shadow=Rgba::new(shadow[0],shadow[1],shadow[2],255);
    let labels: &[(i32, i32, &str)] = if multiple.is_some() {
        &[(128, 0, "OK"), (144, 0, "CANCEL")]
    } else { &[(136, 3, "CANCEL")] };
    for &(y, offset, label) in labels {
        text_small_clipped(fb, Clip(192, y, 240, y + 16),
            192 + offset + (48 - text_width(label)) / 2, y + 1, label, ink, shadow);
    }
    draw_party_prompt(fb, layout, screen, std_message_visible);
}

// The native video owner already owns the CANCEL window in BG0. The prompt
// and action/refusal printers remain with the current foreground owner.
fn draw_party_prompt(fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen,std_message_visible:bool) {
    // The message window: the party menu's own (sDefaultPartyMsgWindow
    // Template: bg 2, tiles (1, 17), 21x2) with the standard frame drawn
    // around its content area — measured off the ROM's own field party frame
    // (docs/regression-m446): the frame's outer bounds are (2, 130)..(181,
    // 157), two dark rows, one light row and the white field. The line prints
    // with FONT_NORMAL at the window's (0, 2) in the field menus' grey ink.
    let _ = layout;
    // A selected mon swaps the page's message window for the action window's
    // own ("Do what with this POKéMON?", `sDoWhatWithMonMsgWindowTemplate`: a
    // 16-tile window at the same (1, 17)) and opens the action list beside it.
    // The bag's PP items put the mon's move list up instead (`ShowMoveSelect
    // Window`, party_menu.c:4548-4571): the message band carries "Restore
    // which move?" and the moves sit in `sMoveSelectWindowTemplate`'s window.
    if let Some(moves) = screen.move_window.as_ref() {
        draw_message_window(fb, 2, 130, 141, 157);
        crate::battle::draw_text_shadow_ls(
            fb,
            8,
            138,
            screen.message,
            crate::battle::ROOT_INK,
            crate::battle::MENU_INK_SHADOW,
            0,
        );
        draw_move_window(fb, moves);
        return;
    }
    match screen.action_menu.as_ref() {
        Some(menu) => {
            draw_message_window(fb, 2, 130, 141, 157);
            crate::battle::draw_text_shadow_ls(
                fb,
                8,
                138,
                menu.message.unwrap_or(pm::DO_WHAT_WITH_MON),
                crate::battle::ROOT_INK,
                crate::battle::MENU_INK_SHADOW,
                0,
            );
            if !menu.items.is_empty() {draw_action_window(fb, menu);}
            // The field-move band sits under the page's boxes and above the
            // message window while the cursor is on a field-move row
            // (`ToggleFieldMoveDescriptionWindow`).
            if let Some(desc) = screen.field_move_desc {
                draw_field_move_desc(fb, desc);
            }
        }
        None => {
            // DisplayPartyMenuStdMessage(PARTY_MSG_NONE) removes this window
            // entirely. Action/move windows above retain their own messages.
            if !std_message_visible {return;}
            draw_message_window(fb, 2, 130, 181, 157);
            // The window prints with FONT_NORMAL at its (0, 2); a script's
            // own line break starts the second line 14 px down (the font's
            // own line advance — `AddTextPrinterParameterized` keeps
            // FONT_NORMAL's lineSpacing 0).
            for (i, line) in screen.message.split('\n').take(2).enumerate() {
                crate::battle::draw_text_shadow_ls(
                    fb,
                    8,
                    138 + i as i32 * 14,
                    line,
                    crate::battle::ROOT_INK,
                    crate::battle::MENU_INK_SHADOW,
                    0,
                );
            }
        }
    }

}

/// The action window (`DisplaySelectionWindow`, src/party_menu.c:2531): the
/// selected mon's rows in a std-framed window, the ▶ at the window's (1, 4)
/// and the labels at its (8, 2), sixteen pixels a row (measured off the
/// ROM's own frame, docs/regression-m452). Its frame wears the
/// 0x4F/13 palette the ROM draws it with — a purple-grey box with a lilac
/// inner line, a highlight along the top/left and a shadow along the
/// bottom/right (measured off the ROM's own frame, docs/regression-m452).
///
/// A **field move's row prints in its own colours** — `DisplaySelectionWindow`
/// picks `sFontColorTable[4]` (TEXT_COLOR_BLUE over LIGHT_BLUE) for
/// `action >= CURSOR_OPTION_FIELD_MOVES` and `[3]` (DARK_GRAY over LIGHT_GRAY)
/// for everything else (:2558-2563, `sFontColorTable` in src/data/
/// party_menu.h:114-122). The frame comparison found this in M848: the port
/// drew every row grey.
fn draw_action_window(fb: &mut FrameBuffer, menu: &ActionMenu) {
    let (cx, cy, cw, ch) = menu
        .rect
        .unwrap_or_else(|| pm::action_window_rect(menu.items.len()));
    crate::battle::draw_user_window(fb, cx, cy, cw, ch);
    let pal = firered_data::text_codes::WINDOW_PALETTE;
    let blue = Rgba::new(pal[8][0], pal[8][1], pal[8][2], 255); // TEXT_COLOR_BLUE
    let light_blue = Rgba::new(pal[9][0], pal[9][1], pal[9][2], 255); // LIGHT_BLUE
    for (i, label) in menu.items.iter().enumerate() {
        let row = cy + i as i32 * 16;
        let (ink, shadow) = if pm::field_move_index(label).is_some() {
            (blue, light_blue)
        } else {
            (crate::battle::ROOT_INK, crate::battle::MENU_INK_SHADOW)
        };
        crate::battle::draw_text_shadow_ls(fb, cx + 8, row + 2, label, ink, shadow, 0);
        if i == menu.cursor {
            crate::battle::draw_field_menu_cursor(
                fb,
                cx + 1,
                row + 4,
                crate::battle::ROOT_INK,
                crate::battle::MENU_INK_SHADOW,
            );
        }
    }
}

/// The move chooser's window (`ShowMoveSelectWindow`, party_menu.c:4548-4571):
/// `sMoveSelectWindowTemplate`'s frame at (144, 88)-(232, 152), one 16-px row
/// per move slot — an empty slot prints nothing and the ▶ walks past it — and
/// the row cursor in the field menus' ▶ at the window's left edge.
fn draw_move_window(fb: &mut FrameBuffer, moves: &MoveWindow) {
    let (cx, cy, cw, ch) = pm::MOVE_SELECT_WINDOW;
    crate::battle::draw_user_window(fb, cx, cy, cw, ch);
    for (i, name) in moves.moves.iter().enumerate() {
        let row = cy + i as i32 * 16;
        // The window prints the ROM's own move names (`gMoveNames`); the
        // engine hands it identifiers (`USE_SUNNY_DAY` → "SUNNY DAY").
        crate::battle::draw_text_shadow_ls(
            fb,
            cx + 8,
            row + 2,
            crate::battle::move_label(name),
            crate::battle::ROOT_INK,
            crate::battle::MENU_INK_SHADOW,
            0,
        );
        if i == moves.cursor {
            crate::battle::draw_field_menu_cursor(
                fb,
                cx + 1,
                row + 4,
                crate::battle::ROOT_INK,
                crate::battle::MENU_INK_SHADOW,
            );
        }
    }
}

/// The field-move description band (`ToggleFieldMoveDescriptionWindow`): the
/// help band's art in `sFieldMoveDescriptionWindowTemplate`'s 18x3 window at
/// (0, 13) — measured off the ROM's own frame (docs/regression-m848): two
/// dark rows, one light row, the fill, then a shade and two dark rows, with
/// the text at the window's (3, 6) in the ROM's white-over-grey.
fn draw_field_move_desc(fb: &mut FrameBuffer, text: &str) {
    let (x0, y0, w, h) = pm::DESC_WINDOW;
    let dark = Rgba::new(0, 82, 115, 255);
    let light = Rgba::new(16, 173, 222, 255);
    let fill = Rgba::new(0, 123, 198, 255);
    let shade = Rgba::new(0, 115, 140, 255);
    let mut rows: Vec<(i32, Rgba)> = vec![(0, dark), (1, dark), (2, light)];
    rows.extend((3..h - 3).map(|y| (y, fill)));
    rows.push((h - 3, shade));
    rows.push((h - 2, dark));
    rows.push((h - 1, dark));
    for y in 0..h {
        let colour = rows
            .iter()
            .find(|(dy, _)| *dy == y)
            .map(|(_, c)| *c)
            .unwrap_or(fill);
        for x in 0..w {
            if (0..SCREEN_W).contains(&(x0 + x)) && (0..SCREEN_H).contains(&(y0 + y)) {
                fb.set_pixel((x0 + x) as u32, (y0 + y) as u32, colour);
            }
        }
    }
    let (tx, ty) = pm::DESC_TEXT;
    crate::battle::draw_text_shadow_ls(
        fb,
        x0 + tx,
        y0 + ty,
        text,
        Rgba::new(255, 255, 255, 255),
        Rgba::new(99, 99, 99, 255),
        0,
    );
}

/// The party message window's standard frame (`DrawStdFrameWithCustomTile
/// AndPalette`: two dark rows, one light row, then the white field, with the
/// corners cut — measured off the ROM's own frame, docs/regression-m461).
pub(crate) fn draw_message_window(fb: &mut FrameBuffer, x0: i32, y0: i32, x1: i32, y1: i32) {
    crate::battle::draw_std_window(fb, x0, y0, x1, y1);
}

/// FONT_SMALL text width (the printers centre the CANCEL label in its box).
fn text_width(s: &str) -> i32 {
    s.chars()
        .map(|ch| {
            firered_data::SmallFont::code_char(ch)
                .map(|code| firered_data::SmallFont::width(code) as i32)
                .unwrap_or(6)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn party() -> Vec<Mon> {
        let dex = firered_data::Pokedex::load();
        let mut a = Mon::new(&dex, "CHARMANDER", 12, &["SCRATCH", "GROWL"]);
        a.hp = 20;
        let mut b = Mon::new(&dex, "PIDGEY", 8, &["TACKLE"]);
        b.hp = b.max_hp / 4;
        vec![a, b]
    }

    fn frame() -> FrameBuffer {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::BLACK)
    }

    /// The screen's own view of a party (screen order = party order here).
    fn screen<'a>(party: &'a [&'a Mon], slot_id: Option<usize>) -> PartyScreen<'a> {
        PartyScreen {
            age: 0,
            party,
            slot_id,
            on_field: &[],
            message: "Choose a POKéMON.",
            action_menu: None,
                    move_window: None,
        
        field_move_desc: None,
    }
    }

    /// M858: the move chooser's window (`ShowMoveSelectWindow`) prints the
    /// ROM's own move names (`gMoveNames`), not the engine's identifiers — the
    /// font has no `_` glyph, so `TAIL_WHIP` would come out `TAILWHIP`.  The
    /// window's own band is the test: the identifier and the printed name must
    /// render to the same pixels, and two different names must not.
    #[test]
    fn the_move_window_prints_the_roms_move_names() {
        fn window_frame(name: &str) -> FrameBuffer {
            let party = party();
            let refs: Vec<&Mon> = party.iter().collect();
            let moves: Vec<&str> = vec![name];
            let mut screen = screen(&refs, Some(0));
            screen.move_window = Some(MoveWindow {
                moves: &moves,
                cursor: 0,
            });
            let mut fb = frame();
            draw(&mut fb, pm::Layout::Single, &screen);
            fb
        }
        fn window_diff(a: &FrameBuffer, b: &FrameBuffer) -> usize {
            let (cx, cy, cw, ch) = pm::MOVE_SELECT_WINDOW;
            let mut n = 0;
            for y in cy..cy + ch {
                for x in cx..cx + cw {
                    let o = (y * SCREEN_W as i32 + x) as usize * 4;
                    if a.data[o..o + 4] != b.data[o..o + 4] {
                        n += 1;
                    }
                }
            }
            n
        }
        for (identifier, printed) in [
            ("TAIL_WHIP", "TAIL WHIP"),
            ("CONVERSION_2", "CONVERSION 2"),
            ("DOUBLE_EDGE", "DOUBLE-EDGE"),
            ("WILL_O_WISP", "WILL-O-WISP"),
        ] {
            assert_eq!(
                window_diff(&window_frame(identifier), &window_frame(printed)),
                0,
                "{identifier} prints as {printed}"
            );
        }
        assert!(
            window_diff(&window_frame("TAIL_WHIP"), &window_frame("TAILXWHIP")) > 0,
            "different names still differ"
        );
    }

    fn px(fb: &FrameBuffer, x: i32, y: i32) -> [u8; 3] {
        let o = (y * SCREEN_W as i32 + x) as usize * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    }

    /// M438: the screen draws the ROM's background sheet and the six boxes:
    /// the current mon's 10x7 box on the left, five 18x3 rows on the right,
    /// each blitted from its slot tilemap with the box bank's colours.
    #[test]
    fn the_screen_draws_the_background_and_the_boxes() {
        let party = party();
        let mut fb = frame();
        let refs: Vec<&Mon> = party.iter().collect();
        let screen = screen(&refs, Some(0));
        draw(&mut fb, pm::Layout::Single, &screen);
        // The background shows through outside the boxes: compare a field
        // pixel with the sheet's own colour for that tile.
        let map = pm::bg_map();
        let entry = u16::from_le_bytes([map[0], map[1]]);
        let idx = (entry & 0x3FF) as usize;
        let nibble = pm::bg_tiles()[idx * 64] as usize;
        assert_eq!(
            px(&fb, 2, 2),
            pm::colour((((entry >> 12) & 0xF) as usize) * 16 + nibble),
            "the background's first tile"
        );
        // The left box is the current mon's: its frame's white (bank 3 slot 3)
        // fills a good part of its 80x56 rect.
        let white = pm::colour(pm::BOX_BANK as usize * 16 + 3);
        let box_white = (24..80)
            .flat_map(|y| (8..88).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == white)
            .count();
        assert!(box_white > 100, "the left box's frame ({box_white} px)");
        // The first list row starts at (96,8) with the same frame colour.
        let row_white = (8..32)
            .flat_map(|y| (96..240).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == white)
            .count();
        assert!(row_white > 50, "the first row's frame ({row_white} px)");
        // Only two mons: slots 2..5 blit the empty tilemap and must not carry
        // the icon of a mon.
        let empty_white = (56..80)
            .flat_map(|y| (96..240).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == white)
            .count();
        assert_eq!(empty_white, 0, "the third row is an empty slot");
    }

    /// M438: each box carries its mon — icon, nickname, level, HP numbers and
    /// the 48-px HG bar in the state's colour.
    #[test]
    fn the_boxes_carry_their_mons() {
        let party = party();
        let mut fb = frame();
        let refs: Vec<&Mon> = party.iter().collect();
        let screen = screen(&refs, Some(0));
        draw(&mut fb, pm::Layout::Single, &screen);
        let (ink, shadow) = pm::box_ink();
        let ink = ink;
        // The current mon's icon sits at (16,40), the row's at (104,18):
        // count the icon's opaque pixels there.
        let icon_px = |x0: i32, y0: i32| {
            (0..32)
                .flat_map(|y| (0..32).map(move |x| (x0 + x, y0 + y)))
                .filter(|(x, y)| {
                    let c = px(&fb, *x, *y);
                    c != pm::colour(0) && c != [0, 0, 0]
                })
                .count()
        };
        assert!(icon_px(16, 40) > 200, "the current mon's icon");
        assert!(icon_px(104, 18) > 200, "the first row's icon");
        // The white ink draws the nickname and level (FONT_SMALL glyphs).
        let ink_px = |x0: i32, y0: i32, w: i32, h: i32| {
            (y0..y0 + h)
                .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
                .filter(|(x, y)| px(&fb, *x, *y) == ink)
                .count()
        };
        assert!(ink_px(32, 35, 48, 14) > 20, "the nickname");
        assert!(ink_px(40, 44, 48, 10) > 20, "the level");
        let _ = shadow;
        // The HP bar: (24,35) in the left box is the green fill's top row —
        // probed past the mon's icon, which as a sprite covers the bar's head
        // (the icon sits at (16,40)..(48,72) over the bar's row at y 59).
        let (fill_lo, _, empty_top, _) = pm::hp_bar_colours(party[0].hp, party[0].max_hp);
        assert_eq!(px(&fb, 8 + 24 + 20, 24 + 35), fill_lo, "the bar's filled part");
        assert_eq!(px(&fb, 8 + 24 + 47, 24 + 35), empty_top, "the bar's last pixel");
        // The quarter-health second mon takes the red bar.
        let (red, _, _, _) = pm::hp_bar_colours(party[1].hp, party[1].max_hp);
        assert_eq!(px(&fb, 96 + 88, 8 + 10), red, "the row's red bar");
    }

    /// M441: each box also carries its marks — the ball (open on the cursor's
    /// slot), the held-item icon, the ailment icon — plus the gender symbol,
    /// and the CANCEL button's palette swaps while the cursor is on it.
    #[test]
    fn the_boxes_carry_their_marks() {
        let dex = firered_data::Pokedex::load();
        let mut a = Mon::new(&dex, "CHARMANDER", 12, &["SCRATCH"]);
        a.status = Some(firered_data::battle::StatusCondition::Poison);
        a.held_item = Some("ORAN_BERRY".into());
        a.female = Some(false);
        let mut b = Mon::new(&dex, "PIDGEY", 8, &["TACKLE"]);
        b.female = Some(true);
        let party = vec![a, b];
        let refs: Vec<&Mon> = party.iter().collect();
        let mut fb = frame();
        let screen = PartyScreen {
            age: 0,
            party: &refs,
            slot_id: Some(0),
            on_field: &[],
            message: "Choose a POKéMON.",
            action_menu: None,
                    move_window: None,
        
        field_move_desc: None,
    };
        draw(&mut fb, pm::Layout::Single, &screen);
        // The ball mark: slot 0's is the *open* frame (the cursor is on it,
        // `PartyMenuStartSpriteAnim(spriteId, animNum)`), the row's the closed
        // one — the two frames differ in their pixels.
        let ball = pm::pokeball();
        let open = &ball[32 * 32 * 4..];
        let closed = &ball[..32 * 32 * 4];
        let ball_px = |art: &[u8], cx: i32, cy: i32| {
            let (ox, oy) = (cx - pm::POKEBALL_W / 2, cy - pm::POKEBALL_H / 2);
            (0..pm::POKEBALL_H)
                .flat_map(|y| (0..pm::POKEBALL_W).map(move |x| (x, y)))
                .filter(|(x, y)| {
                    let i = ((y * pm::POKEBALL_W + x) * 4) as usize;
                    art[i + 3] != 0 && px(&fb, ox + x, oy + y) == [art[i], art[i + 1], art[i + 2]]
                })
                .count()
        };
        let coords0 = pm::SPRITE_COORDS[0];
        let coords1 = pm::SPRITE_COORDS[1];
        assert!(
            ball_px(open, coords0[6], coords0[7]) > 100,
            "the cursor's ball is open"
        );
        assert!(
            ball_px(closed, coords1[6], coords1[7]) > 100,
            "the bench ball is closed"
        );
        // The ailment icon (poison = frame 0) draws at the status coords.
        let icons = pm::status_icons();
        let poison = &icons[..(pm::STATUS_ICON_W * pm::STATUS_ICON_H * 4) as usize];
        let (sx, sy) = (coords0[4], coords0[5]);
        let (iox, ioy) = (sx - pm::STATUS_ICON_W / 2, sy - pm::STATUS_ICON_H / 2);
        let status_px = (0..pm::STATUS_ICON_H)
            .flat_map(|y| (0..pm::STATUS_ICON_W).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let i = ((y * pm::STATUS_ICON_W + x) * 4) as usize;
                poison[i + 3] != 0
                    && px(&fb, iox + x, ioy + y) == [poison[i], poison[i + 1], poison[i + 2]]
            })
            .count();
        let opaque = poison.chunks_exact(4).filter(|p| p[3] != 0).count();
        assert_eq!(status_px, opaque, "every poison icon pixel must use the sequential native frame");
        // The gender symbol prints in the gender rect with its own colour.
        let (g_ink, _) = pm::gender_colours(false);
        let (gx, gy) = (
            8 + pm::INFO_LEFT[2].0,
            24 + pm::INFO_LEFT[2].1,
        );
        let male_px = (gy..gy + 8)
            .flat_map(|y| (gx..gx + 8).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == g_ink)
            .count();
        assert!(male_px > 5, "the male symbol drew ({male_px} px)");
        // The CANCEL button's tiles read bank 1 while the cursor is on a slot
        // and swap to bank 2 once it moves onto the button
        // (`SetBgTilemapPalette`). The page's own BG0 covers the button's
        // edges — only the part its tilemap leaves open shows — so the probe
        // is "which pixels of the visible button change between the two
        // cursor states" (docs/regression-m462).
        let mut fb2 = frame();
        let screen2 = PartyScreen {
            age: 0,
            party: &refs,
            slot_id: None,
            on_field: &[],
            message: "Choose a POKéMON.",
            action_menu: None,
                    move_window: None,
        
        field_move_desc: None,
    };
        draw(&mut fb2, pm::Layout::Single, &screen2);
        let changed = (136..152)
            .flat_map(|y| (184..240).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) != px(&fb2, *x, *y))
            .count();
        assert!(
            changed > 20,
            "the cursor on the button re-colours its visible art ({changed} px)"
        );
    }

    /// M439: the double layout stacks the two actives' boxes on the left and
    /// keeps four rows on the right; the cursor's box takes the ROM's
    /// "current selection" banks (7 for slots 4/5/6, 6 for 1/7/8), an on-field
    /// mon's box the "selected for action" bank (6), and the CANCEL button's
    /// art is pasted at (184, 144).
    #[test]
    fn the_double_layout_marks_the_cursor_slot() {
        let party = party();
        let mut fb = frame();
        let refs: Vec<&Mon> = party.iter().collect();
        let screen = PartyScreen {
            age: 0,
            party: &refs,
            slot_id: Some(0),
            on_field: &[0, 1],
            message: "Choose a POKéMON.",
            action_menu: None,
                    move_window: None,
        
        field_move_desc: None,
    };
        draw(&mut fb, pm::Layout::Double, &screen);
        // The swapped slots carry nibbles 4/5/6 (bank A) and 1/7/8 (bank B);
        // nibble 5 is the box art's most common one.
        let normal = pm::colour(pm::BOX_BANK as usize * 16 + 5);
        let sel = pm::colour(7 * 16 + 5);
        let action = pm::colour(6 * 16 + 5);
        assert_ne!(sel, normal, "the selection bank differs");
        let in_box = |c: [u8; 3], x0: i32, y0: i32| {
            (y0..y0 + 56)
                .flat_map(|y| (x0..x0 + 80).map(move |x| (x, y)))
                .filter(|(x, y)| px(&fb, *x, *y) == c)
                .count()
        };
        let cursor_px = in_box(sel, 8, 8);
        assert!(
            cursor_px > 500,
            "the cursor's box uses the selection bank ({cursor_px} px)"
        );
        let action_px = in_box(action, 8, 64);
        assert!(
            action_px > 500,
            "the second active's box uses the action bank ({action_px} px)"
        );
        // A bench row keeps the default bank (an empty slot blits the empty
        // tilemap, still bank 3).
        // An empty bench slot blits `slot_wide_empty`, whose tiles carry
        // nibbles 0/1/11/12 — nibble 1 stays bank 3's dark (74,74,98).
        let row_dark = pm::colour(pm::BOX_BANK as usize * 16 + 1);
        let row_px = (8..32)
            .flat_map(|y| (96..240).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == row_dark)
            .count();
        assert!(row_px > 200, "a bench row keeps bank 3 ({row_px} px)");
        // The CANCEL button's art (bank 1's colours) pasted at (184, 144).
        let btn = pm::colour(16 + 1);
        let btn_px = (144..160)
            .flat_map(|y| (184..240).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == btn)
            .count();
        assert!(btn_px > 20, "the cancel button's art ({btn_px} px)");
    }

    /// M448: the selected slot's icon bounces — the icon's two poses
    /// alternate on a 12-frame cycle (`sMonIconAnim_Fast`: six frames each)
    /// and ride `y2 = -3` / `+1` with them (`SpriteCB_BouncePartyMonIcon`).
    #[test]
    fn the_selected_icon_bounces() {
        let party = party();
        let refs: Vec<&Mon> = party.iter().collect();
        let shot = |age: u32| {
            let mut fb = frame();
            let screen = PartyScreen {
                party: &refs,
                slot_id: Some(0),
                on_field: &[],
                age,
                message: "Choose a POKéMON.",
                action_menu: None,
                    move_window: None,
            
            field_move_desc: None,
        };
            draw(&mut fb, pm::Layout::Single, &screen);
            fb
        };
        // The cadence is `UpdateMonIconFrame`'s, measured off the ROM's own
        // frames in M848: a pose holds BOUNCE_HOLD frames and the other the
        // rest of BOUNCE_CYCLE (7 then 8 — the anim's 6-frame delay plus the
        // counter's own frame and the loop's JUMP), so the cycle is 15.
        assert_eq!((BOUNCE_HOLD, BOUNCE_CYCLE), (7, 15));
        let (a, b, c) = (shot(0), shot(BOUNCE_HOLD), shot(BOUNCE_CYCLE));
        let diff = |x: &FrameBuffer, y: &FrameBuffer| {
            x.data.iter().zip(&y.data).filter(|(p, q)| p != q).count()
        };
        assert!(diff(&a, &b) > 100, "the two phases differ ({} px)", diff(&a, &b));
        assert_eq!(
            diff(&a, &c),
            0,
            "the cycle repeats after {} frames",
            BOUNCE_CYCLE
        );
        // …and the pose flips exactly at that boundary: the frame before it
        // still matches the first phase.
        assert_eq!(diff(&a, &shot(BOUNCE_HOLD - 1)), 0, "the hold is seven frames");
    }

    /// Capture the party screen to a PNG (inspection aid). Run with:
    ///   cargo test -p firered-app -- --ignored capture_party_screen
    /// (writes tmp/party-menu/ in the checkout).
    #[test]
    #[ignore]
    fn capture_party_screen() {
        let dir = crate::regression_scratch_dir().join("party-menu");
        std::fs::create_dir_all(&dir).unwrap();
        let mut party = party();
        let dex = firered_data::Pokedex::load();
        // The marks: a poison badge, a held berry, both genders.
        party[0].status = Some(firered_data::battle::StatusCondition::Poison);
        party[0].held_item = Some("ORAN_BERRY".into());
        party[0].female = Some(false);
        party[1].female = Some(true);
        party[1].status = Some(firered_data::battle::StatusCondition::Paralysis);
        for (i, name) in ["RATTATA", "PIKACHU", "ODDISH", "EEVEE"].iter().enumerate() {
            let mut m = Mon::new(&dex, name, 20, &["TACKLE"]);
            m.hp = m.max_hp;
            if i == 1 {
                m.status = Some(firered_data::battle::StatusCondition::Sleep(3));
            }
            if i == 3 {
                m.held_item = Some("POTION".into());
                m.hp = 0;
            }
            party.push(m);
        }
        let refs: Vec<&Mon> = party.iter().collect();
        // The single layout (a single battle's switch picker): six rows.
        let mut fb = frame();
        let screen = screen(&refs, Some(0));
        draw(&mut fb, pm::Layout::Single, &screen);
        fb.save_png(&dir.join("party_single.png")).unwrap();
        // The double layout (a double battle's picker): the two actives'
        // boxes stacked left, the bench rows right, the cursor on slot 0.
        let mut fb = frame();
        let screen = PartyScreen {
            age: 0,
            party: &refs,
            slot_id: Some(0),
            on_field: &[0, 1],
            message: "Choose a POKéMON.",
            action_menu: None,
                    move_window: None,
        
        field_move_desc: None,
    };
        draw(&mut fb, pm::Layout::Double, &screen);
        fb.save_png(&dir.join("party_double.png")).unwrap();
        // A refusal line in the message window.
        let mut fb = frame();
        let screen = PartyScreen {
            age: 0,
            party: &refs,
            slot_id: Some(2),
            on_field: &[0, 1],
            message: "PIKACHU has no energy\nleft to battle!",
            action_menu: None,
                    move_window: None,
        
        field_move_desc: None,
    };
        draw(&mut fb, pm::Layout::Double, &screen);
        fb.save_png(&dir.join("party_double_msg.png")).unwrap();
        // The cursor on the CANCEL button (its palette swaps).
        let mut fb = frame();
        let screen = PartyScreen {
            age: 0,
            party: &refs,
            slot_id: None,
            on_field: &[0, 1],
            message: "Choose a POKéMON.",
            action_menu: None,
                    move_window: None,
        
        field_move_desc: None,
    };
        draw(&mut fb, pm::Layout::Double, &screen);
        fb.save_png(&dir.join("party_cancel.png")).unwrap();
    }
}

fn blit_frame_layer(fb:&mut FrameBuffer,objects:Option<&mut FrameBuffer>,art:&[u8],w:i32,h:i32,columns:usize,frame:usize,cx:i32,cy:i32) {
    blit_frame(fb,art,w,h,columns,frame,cx,cy);
    if let Some(objects)=objects {blit_frame(objects,art,w,h,columns,frame,cx,cy);}
}
fn blit_icon_layer(fb:&mut FrameBuffer,objects:Option<&mut FrameBuffer>,art:&[u8],x:i32,y:i32) {
    blit_icon(fb,art,x,y);if let Some(objects)=objects {blit_icon(objects,art,x,y);}
}
/// The party's marks, icons and cancel ball use OBJ palettes; its boxes,
/// numbers and windows use BG. Preserve the alternating hardware passes.
pub(crate) fn draw_palette_faded(fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen,fade:&crate::fade::PaletteFade) {
    draw_palette_faded_with_std_message(fb,layout,screen,fade,true);
}

/// The native parent distinguishes no standard message window (NONE127) from
/// a visible window containing an empty string. Other callers keep the normal
/// API above, and selected action/move windows always own their own bands.
pub(crate) fn draw_palette_faded_with_std_message(fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen,fade:&crate::fade::PaletteFade,std_message_visible:bool) {
    draw_palette_faded_with_descriptions(fb,layout,screen,fade,std_message_visible,&[]);
}

/// DisplayPartyPokemonDescriptionData replaces the ordinary HP fields with
/// original encoded labels. Existing draw APIs keep their ordinary behavior.
pub(crate) fn draw_palette_faded_with_icons(icons:&IconDb,fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen,fade:&crate::fade::PaletteFade) {
    draw_palette_faded_with_icons_and_descriptions(icons,fb,layout,screen,fade,true,&[],None);
}
pub(crate) fn draw_palette_faded_with_descriptions(fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen,fade:&crate::fade::PaletteFade,std_message_visible:bool,descriptions:&[Option<&[u8]>]) {
    draw_palette_faded_with_icons_and_descriptions(IconDb::shared(),fb,layout,screen,fade,std_message_visible,descriptions,None);
}
fn draw_palette_faded_with_icons_and_descriptions(icons:&IconDb,fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen,fade:&crate::fade::PaletteFade,std_message_visible:bool,descriptions:&[Option<&[u8]>],multiple:Option<u8>) {
    #[cfg(target_os = "none")]
    {
        draw_layers_with_descriptions(icons, fb, layout, screen, None, std_message_visible, Some(descriptions), multiple);
        let coeff = fade.bg_coeff();
        if coeff != 0 {
            for pixel in fb.data.chunks_exact_mut(4) {
                let color = crate::fade::blend_rgb(Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]), fade.color(), coeff);
                pixel[0] = color.r; pixel[1] = color.g; pixel[2] = color.b;
            }
        }
        return;
    }
    #[cfg(not(target_os = "none"))]
    {
    let mut objects=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(fb.width,fb.height),Rgba::new(0,0,0,0));
    draw_layers_with_descriptions(icons,fb,layout,screen,Some(&mut objects),std_message_visible,Some(descriptions),multiple);
    apply_palette_fade(fb,&objects,fade);
    }
}

/// A real menu callback supplies the entire published party OBJ owner.
/// The background/window compositor remains shared with other party callers.
pub(crate) fn draw_with_sprites(icons:&IconDb,fb:&mut FrameBuffer,layout:pm::Layout,screen:&PartyScreen,fade:Option<&crate::fade::PaletteFade>,snapshot:&sprites::PartySprites) {
    #[cfg(target_os = "none")]
    {
        draw_layers_with_sprites(icons, fb, layout, screen, None, true, None, None, Some(snapshot));
        if let Some(fade) = fade {
            let coeff = fade.bg_coeff();
            if coeff != 0 {
                for pixel in fb.data.chunks_exact_mut(4) {
                    let color = crate::fade::blend_rgb(Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]), fade.color(), coeff);
                    pixel[0] = color.r; pixel[1] = color.g; pixel[2] = color.b;
                }
            }
        }
        return;
    }
    #[cfg(not(target_os = "none"))]
    if let Some(fade) = fade {
        let mut objects=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(fb.width,fb.height),Rgba::new(0,0,0,0));
        draw_layers_with_sprites(icons,fb,layout,screen,Some(&mut objects),true,None,None,Some(snapshot));
        apply_palette_fade(fb,&objects,fade);
    } else {
        draw_layers_with_sprites(icons,fb,layout,screen,None,true,None,None,Some(snapshot));
    }
}

fn apply_palette_fade(fb:&mut FrameBuffer,objects:&FrameBuffer,fade:&crate::fade::PaletteFade) {
    for (pixel,obj) in fb.data.chunks_exact_mut(4).zip(objects.data.chunks_exact(4)) {
        let coeff=if obj[3]!=0 {fade.obj_coeff()} else {fade.bg_coeff()};
        let color=crate::fade::blend_rgb(Rgba::new(pixel[0],pixel[1],pixel[2],pixel[3]),fade.color(),coeff);
        pixel[0]=color.r;pixel[1]=color.g;pixel[2]=color.b;
    }
}

#[cfg(test)]
mod fade_layer_tests {
    use super::*;
    #[test]
    fn party_palette_fade_keeps_mon_icon_on_obj_and_box_on_bg_pass() {
        let dex=firered_data::pokedex::Pokedex::load();let mon=firered_data::Mon::new(&dex,"RATTATA",20,&["TACKLE"]);let party=[&mon];
        let screen=PartyScreen {party:&party,slot_id:Some(0),on_field:&[0],age:0,message:"Choose a POKéMON.",action_menu:None,move_window:None,field_move_desc:None};
        let config=dotzuki_engine::render_config::RenderConfig::new(240,160);let mut base=FrameBuffer::new(config.clone(),Rgba::BLACK);draw(&mut base,pm::Layout::Double,&screen);
        let mut fade=crate::fade::PaletteFade::begin(-2,0,16,crate::fade::FadeColor::Black,false);fade.tick();fade.tick();assert_eq!((fade.bg_coeff(),fade.obj_coeff()),(4,0));
        let mut out=FrameBuffer::new(config,Rgba::BLACK);draw_palette_faded(&mut out,pm::Layout::Double,&screen,&fade);
        let coords=pm::Layout::Double.sprite_coords(0);let art=IconDb::shared().icon_frame("RATTATA",0).unwrap();
        let (x,y)=(0..1024).find_map(|i|{let x=coords[0]-16+(i%32) as i32;let y=coords[1]-19+(i/32) as i32;(x>=0 && y>=0 && art[i*4+3]!=0 && art[i*4..i*4+3]!=[0,0,0]).then_some((x as usize,y as usize))}).unwrap();
        let i=(y*240+x)*4;assert_eq!(&out.data[i..i+4],&base.data[i..i+4],"OBJ icon stays unblended while BG moved to4");
        let i=(60*240+40)*4;let color=Rgba::new(base.data[i],base.data[i+1],base.data[i+2],255);let expected=crate::fade::blend_rgb(color,crate::fade::FadeColor::Black,4);
        assert_ne!(expected,color);assert_eq!(&out.data[i..i+3],&[expected.r,expected.g,expected.b]);
    }
}

#[cfg(test)]
mod fade_overlap_tests {
    use super::*;
    use firered_data::battle::StatusCondition;
    #[test]
    fn party_fade_foreground_window_owns_pixels_covering_status_sprites() {
        let dex=firered_data::pokedex::Pokedex::load();let mut mon=firered_data::Mon::new(&dex,"RATTATA",20,&["TACKLE"]);mon.status=Some(StatusCondition::Poison);
        let mons=vec![mon;6];let refs:Vec<_>=mons.iter().collect();let rows=["SEND OUT","SUMMARY","CANCEL"];
        let screen=PartyScreen {party:&refs,slot_id:Some(0),on_field:&[0,1],age:0,message:"",action_menu:Some(ActionMenu::rows(&rows,0)),move_window:None,field_move_desc:None};
        let config=dotzuki_engine::render_config::RenderConfig::new(240,160);let mut raw_status=FrameBuffer::new(config.clone(),Rgba::new(0,0,0,0));
        for slot in 0..6 {let coords=pm::Layout::Double.sprite_coords(slot);blit_frame(&mut raw_status,pm::status_icons(),pm::STATUS_ICON_W,pm::STATUS_ICON_H,1,status_frame(&StatusCondition::Poison).unwrap(),coords[4],coords[5]);}
        let mut foreground=FrameBuffer::new(config.clone(),Rgba::new(0,0,0,0));draw_party_foreground(&mut foreground,pm::Layout::Double,&screen);
        let index=(0..240*160).find(|&i| {let a=&raw_status.data[i*4..i*4+4];let b=&foreground.data[i*4..i*4+4];a[3]!=0 && b[3]!=0 && b[..3]!=[0,0,0]}).expect("actual popup covers a nonblack status pixel");
        let mut owners=FrameBuffer::new(config.clone(),Rgba::new(0,0,0,0));let mut base=FrameBuffer::new(config.clone(),Rgba::BLACK);draw_layers(&mut base,pm::Layout::Double,&screen,Some(&mut owners));assert_eq!(owners.data[index*4+3],0,"opaque popup owns the pixel over the status OBJ");
        for color in [crate::fade::FadeColor::Black,crate::fade::FadeColor::White] {
            let mut fade=crate::fade::PaletteFade::begin(-2,0,16,color,false);fade.tick();fade.tick();assert_eq!((fade.bg_coeff(),fade.obj_coeff()),(4,0));
            let mut out=FrameBuffer::new(config.clone(),Rgba::BLACK);draw_palette_faded(&mut out,pm::Layout::Double,&screen,&fade);
            let i=index*4;let bg=Rgba::new(foreground.data[i],foreground.data[i+1],foreground.data[i+2],255);let expected=crate::fade::blend_rgb(bg,color,4);
            assert_eq!(&out.data[i..i+3],&[expected.r,expected.g,expected.b],"foreground uses BG blend, not the hidden status OBJ");
        }
    }
}

#[cfg(test)]
mod egg_view_tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;
    use firered_data::battle::StatusCondition;

    fn frame(alpha: u8) -> FrameBuffer {
        FrameBuffer::new(RenderConfig::new(240, 160), Rgba::new(0, 0, 0, alpha))
    }

    fn mon() -> Mon {
        let mut mon = Mon::new(&firered_data::Pokedex::load(), "HORSEA", 5, &["BUBBLE", "SURF"]);
        mon.hp = 18;
        mon.max_hp = 18;
        mon.nickname = "MY HORSEA".into();
        mon.female = Some(false);
        mon
    }

    fn status(case: usize, raw: &str) -> Option<StatusCondition> {
        match case {
            10 => Some(StatusCondition::None),
            11 => Some(StatusCondition::Sleep(0)),
            12 => Some(StatusCondition::Confusion(3)),
            _ => match raw {
                "8" => Some(StatusCondition::Poison),
                "2" => Some(StatusCondition::Sleep(2)),
                "16" => Some(StatusCondition::Burn),
                "32" => Some(StatusCondition::Freeze),
                "64" => Some(StatusCondition::Paralysis),
                _ => None,
            },
        }
    }

    fn screen<'a>(party: &'a [&'a Mon], slot: usize, age: u32) -> PartyScreen<'a> {
        PartyScreen {party, slot_id: Some(slot), on_field: &[], age, message: "Choose a POKéMON.",
            action_menu: None, move_window: None, field_move_desc: None}
    }

    /// CSV originates from complete original DisplayPartyPokemonData and box
    /// selectors on host C, with explicit getter/text/sprite call spies.
    #[test]
    fn raw_egg_party_window_matches_original_nickname_only_branch_and_bad_only_keeps_values() {
        let mut rows = 0;
        for line in include_str!("../tests/fixtures/party_egg_view_original.csv").lines().skip(1) {
            let c: Vec<_> = line.split(',').collect();
            let slot: usize = c[1].parse().unwrap();
            let mut mon = mon();
            mon.is_egg = c[2] == "1";
            mon.is_bad_egg = c[3] == "1";
            mon.hp = c[4].parse().unwrap();
            mon.status = status(c[0].parse().unwrap(), c[5]);
            let mut actual = frame(0);
            draw_party_box_values(&mut actual, pm::Layout::Single, slot, &mon);
            let mut name_only = frame(0);
            let (ox, oy) = pm::Layout::Single.window_origin(slot);
            let (_, _, w, h) = pm::Layout::Single.windows()[slot];
            let rect = pm::Layout::Single.info_rects(slot)[0];
            let (ink, shadow) = pm::box_ink();
            text_small_clipped(&mut name_only, Clip(ox, oy, ox + w * TILE, oy + h * TILE),
                ox + rect.0, oy + rect.1, c[8], Rgba::new(ink[0], ink[1], ink[2], 255),
                Rgba::new(shadow[0], shadow[1], shadow[2], 255));
            assert_eq!(c[9], "1", "original prints nickname once");
            if mon.is_egg {
                assert!(c[10..15].iter().all(|&n| n == "0"), "{line}");
                assert_eq!(actual.data, name_only.data, "egg prints no LV/gender/HP fields: {line}");
            } else {
                assert_ne!(actual.data, name_only.data, "raw non-egg keeps values, including bad-only: {line}");
            }
            rows += 1;
        }
        assert_eq!(rows, 34);
    }

    #[test]
    fn common_ailment_frame_and_level_gate_match_original_c_with_fnt_before_poison() {
        for line in include_str!("../tests/fixtures/party_egg_view_original.csv").lines().skip(1) {
            let c: Vec<_> = line.split(',').collect();
            let slot: usize = c[1].parse().unwrap();
            let mut mon = mon(); mon.hp = c[4].parse().unwrap();
            mon.is_egg = c[2] == "1"; mon.is_bad_egg = c[3] == "1";
            mon.status = status(c[0].parse().unwrap(), c[5]);
            let expected_frame: usize = c[17].parse().unwrap();
            let expected = (expected_frame != 255).then_some(expected_frame);
            assert_eq!(party_status_frame(&mon), expected, "{line}");
            assert_eq!(party_status_frame(&mon).is_none(), c[16] == "1", "{line}");
            // PKRS is represented only in the C fixture: Mon has no PKRS
            // field. The original PKRS path keeps LV and hides its OBJ.
            if c[20] == "1" {assert_eq!((c[10], c[16]), ("1", "1"));}
            let layout = pm::Layout::Single;
            let (ox, oy) = layout.window_origin(slot); let (_, _, w, h) = layout.windows()[slot];
            let rect = layout.info_rects(slot)[1]; let clip = Clip(ox, oy, ox + w * TILE, oy + h * TILE);
            let (ink, shadow) = pm::box_ink(); let ink = Rgba::new(ink[0], ink[1], ink[2], 255);
            let shadow = Rgba::new(shadow[0], shadow[1], shadow[2], 255);
            let mut lv = frame(0); glyph_small_clipped(&mut lv, clip, ox + rect.0, oy + rect.1, crate::battle::CHAR_LV_2, ink, shadow);
            text_small_clipped(&mut lv, clip, ox + rect.0 + 8, oy + rect.1, "5", ink, shadow);
            let mut nickname = frame(0); let name = layout.info_rects(slot)[0];
            text_small_clipped(&mut nickname, clip, ox + name.0, oy + name.1, c[8], ink, shadow);
            let i = (0..240 * 160).find(|&i| lv.data[i * 4 + 3] != 0 && nickname.data[i * 4 + 3] == 0).expect("LV has a pixel outside nickname");
            let mut actual = frame(0); draw_party_box_values(&mut actual, layout, slot, &mon);
            if c[10] == "1" {assert_eq!(&actual.data[i * 4..i * 4 + 4], &lv.data[i * 4..i * 4 + 4], "level shown: {line}");}
            else {assert_eq!(actual.data[i * 4 + 3], 0, "level hidden: {line}");}
        }
    }

    #[test]
    fn egg_uses_no_hp_box_in_both_columns_and_hides_underlying_stats() {
        for layout in [pm::Layout::Single, pm::Layout::Double] {
            for slot in [0, 4] {
                let mut egg = mon(); egg.is_egg = true;
                let mut party = vec![mon(); slot + 1]; party[slot] = egg.clone();
                let refs: Vec<_> = party.iter().collect();
                let s = screen(&refs, slot, 0);
                let mut actual = frame(255); let mut objects = frame(0);
                draw_layers(&mut actual, layout, &s, Some(&mut objects));
                let (ox, oy) = layout.window_origin(slot);
                let mut no_hp = frame(0); let mut with_hp = frame(0); let mut text = frame(0);
                let map = if layout.is_left_column(slot) {pm::SlotTilemap::MainNoHp} else {pm::SlotTilemap::WideNoHp};
                blit_slot(&mut no_hp, map, ox, oy, pm::BoxState::CurrentSelection);
                blit_slot(&mut with_hp, layout.slot_tilemap(slot), ox, oy, pm::BoxState::CurrentSelection);
                draw_party_box_values(&mut text, layout, slot, &egg);
                let indices: Vec<_> = (0..240 * 160).filter(|&i| no_hp.data[i * 4 + 3] != 0
                    && no_hp.data[i * 4..i * 4 + 4] != with_hp.data[i * 4..i * 4 + 4]
                    && objects.data[i * 4 + 3] == 0 && text.data[i * 4 + 3] == 0).collect();
                assert!(!indices.is_empty(), "original no-HP material differs visibly from HP box");
                for i in indices {assert_eq!(&actual.data[i * 4..i * 4 + 4], &no_hp.data[i * 4..i * 4 + 4]);}
                // Distinct legal underlying stats/gender stay invisible in an
                // ordinary egg row. The raw mon remains intact for hatching.
                party[slot].level = 99; party[slot].hp = 1; party[slot].max_hp = 999; party[slot].female = Some(true);
                let refs: Vec<_> = party.iter().collect(); let mut hidden = frame(255);
                draw(&mut hidden, layout, &screen(&refs, slot, 0));
                assert_eq!(actual.data, hidden.data, "egg window does not reveal hatchling stats");
            }
        }
    }

    #[test]
    fn egg_icon_keeps_original_two_poses_on_obj_bank_while_name_box_use_bg() {
        let mut egg = mon(); egg.is_egg = true;
        let party = [&egg];
        let original = include_bytes!("../../firered-data/tests/fixtures/egg_icon_original_rgba.bin");
        for (age, pose, dy) in [(0, 0, -3), (BOUNCE_HOLD, 1, 1)] {
            let s = screen(&party, 0, age);
            let mut actual = frame(255); draw(&mut actual, pm::Layout::Single, &s);
            let art = &original[pose * 4096..(pose + 1) * 4096];
            let coords = pm::Layout::Single.sprite_coords(0);
            let j = (0..1024).find(|&j| art[j * 4 + 3] != 0 && art[j * 4..j * 4 + 3] != [0, 0, 0]).unwrap();
            let x = coords[0] - 16 + (j % 32) as i32; let y = coords[1] - 16 + dy + (j / 32) as i32;
            let i = (y * 240 + x) as usize * 4;
            assert_eq!(&actual.data[i..i + 4], &art[j * 4..j * 4 + 4], "original egg pose is selected");
            let mut fade = crate::fade::PaletteFade::begin(-2, 0, 16, crate::fade::FadeColor::Black, false);
            fade.tick(); fade.tick(); assert_eq!((fade.bg_coeff(), fade.obj_coeff()), (4, 0));
            let mut faded = frame(255); draw_palette_faded(&mut faded, pm::Layout::Single, &s, &fade);
            assert_eq!(&faded.data[i..i + 4], &actual.data[i..i + 4], "egg remains on OBJ bank");
            let mut name = frame(0); draw_party_box_values(&mut name, pm::Layout::Single, 0, &egg);
            let j = (0..240 * 160).find(|&j| name.data[j * 4 + 3] != 0 && name.data[j * 4..j * 4 + 3] != [0, 0, 0]).unwrap();
            let k = j * 4; let expected = crate::fade::blend_rgb(Rgba::new(actual.data[k], actual.data[k + 1], actual.data[k + 2], 255), crate::fade::FadeColor::Black, 4);
            assert_eq!(&faded.data[k..k + 3], &[expected.r, expected.g, expected.b], "name is BG, not egg OBJ");
        }
    }

    #[test]
    fn egg_preserves_common_status_and_held_item_sprite_paths() {
        let mut egg = mon(); egg.is_egg = true;
        let party = [&egg]; let s = screen(&party, 0, 0);
        let mut plain = frame(255); draw(&mut plain, pm::Layout::Single, &s);
        egg.status = Some(StatusCondition::Poison);
        let party = [&egg]; let mut poison = frame(255); draw(&mut poison, pm::Layout::Single, &screen(&party, 0, 0));
        assert_ne!(plain.data, poison.data, "original GetMonAilment does not filter eggs");
        egg.status = None; egg.held_item = Some("POTION".into());
        let party = [&egg]; let mut held = frame(255); draw(&mut held, pm::Layout::Single, &screen(&party, 0, 0));
        assert_ne!(plain.data, held.data, "held mark is separate from field ITEM action eligibility");
    }

    /// Original status PNG is 256x8, but the converter packs individual
    /// 32x8 frames contiguously. Compare every opaque pixel of the native
    /// animation frame (FNT = anim6 / tile24), not just a changed screenshot.
    #[test]
    fn common_status_sprite_matches_original_packed_rows_with_faint_frame_six() {
        let original = include_bytes!("../tests/fixtures/party_status_original_rgba.bin");
        assert_eq!(original.len(), 8 * 32 * 8 * 4);
        for raw_egg in [false, true] {
            for (hp, status, pose) in [
                (18, StatusCondition::Poison, 0),
                (18, StatusCondition::Paralysis, 1),
                (18, StatusCondition::Sleep(2), 2),
                (18, StatusCondition::Freeze, 3),
                (18, StatusCondition::Burn, 4),
                (0, StatusCondition::Poison, 6),
            ] {
                let mut mon = mon(); mon.is_egg = raw_egg; mon.hp = hp; mon.status = Some(status);
                let party = [&mon]; let mut actual = frame(255);
                draw(&mut actual, pm::Layout::Single, &screen(&party, 0, 0));
                let coords = pm::Layout::Single.sprite_coords(0);
                let art = &original[pose * 1024..(pose + 1) * 1024];
                let mut compared = 0;
                for j in 0..32 * 8 {
                    if art[j * 4 + 3] == 0 {continue;}
                    let x = coords[4] - 16 + (j % 32) as i32;
                    let y = coords[5] - 4 + (j / 32) as i32;
                    let i = (y * 240 + x) as usize * 4;
                    assert_eq!(&actual.data[i..i + 4], &art[j * 4..j * 4 + 4],
                        "{status:?}, HP{hp}, egg{raw_egg}, animation{pose}, pixel{j}");
                    compared += 1;
                }
                assert!(compared > 20);
            }
        }
    }
}
