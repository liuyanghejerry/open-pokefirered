//! Shared non-battle UI screens and menus (StartMenu, Options, Pokédex, Summary, Trainer Card).
//!
//! Extracted from `crate::battle` so field/menu flows own their UI state without
//! depending on active `Battle` runtime structures. `crate::battle` re-exports
//! the historical public paths for compatibility.

mod field_menu;
mod field_menu_input;
mod field_menu_render;
mod options;
mod pokedex_list;
mod pokedex_pages;
mod summary;
mod trainer_card;

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::pokedex::{Mon, Pokedex};
use firered_data::battle::StatusCondition;
use firered_data::LatinFont;

use crate::battle::{
    adjust_quantity, blit_rgba, draw_bag_message, draw_bag_option_window, draw_bag_page,
    draw_bag_page_at, draw_bag_selected_line, draw_cursor, draw_cursor_colored,
    draw_dex_registration_with_catalog, draw_glyph_run, draw_glyph_small, draw_hp_bar,
    draw_item_icon, draw_item_party_message, draw_list_cursor, draw_panel, draw_scroll_arrow,
    draw_small_glyph, draw_status_badge, draw_text, draw_text_filled, draw_text_lines,
    draw_text_shadow, draw_text_shadow_ls, draw_text_small, draw_text_small_min_ls,
    draw_type_chip_id, gender_ink, gender_symbol, latin_width, move_label, page_icon_coords,
    small_width_min_ls, BagMenu, DexInfo, DexRegistration, BAG_WINDOWS, BERRY_POUCH_ICON,
    CHAR_FEMALE, CHAR_LV_2, CHAR_MALE, ITEM_MENU_ICON,
};
use crate::battle::windows::{
    draw_field_menu_cursor, draw_field_window, draw_std_window, draw_user_window,
    set_user_frame_type, user_frame_type, MENU_INK_SHADOW, ROOT_INK,
};

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;

pub use field_menu::{MenuAction, MenuState, StartMenu};
pub(crate) use field_menu::{
    AfterFade, EntryPage, MenuEntry, PartyAction, PartyPick, BAG_LOAD_FRAMES, ITEM_ROWS,
    ITEM_WINDOW, MAIL_MSG, MAIL_ROWS, MAIL_WINDOW, OPTION_LOAD_FRAMES, PARTY_LOAD_FRAMES,
    POKEDEX_LOAD_FRAMES,
};
pub(crate) use options::{bldy2, option_step, OptionCloseStage, OPTION_BUTTON_MODE_LABELS};
pub(crate) use pokedex_list::{
    blit_dex_tile, blit_dex_tile_flip, dex_toc_icon, draw_dex_list_with_catalog,
    draw_dex_numerical_list, draw_dex_selection_icon, draw_pokedex_toc,
    draw_pokedex_toc_bg, draw_pokedex_toc_with_catalog, DEX_TOC_ROWS, DEX_TOC_ROWS_SHOWN,
    LIST_CANCEL, LIST_HEADER,
};
pub(crate) use pokedex_pages::{
    draw_dex_area_page, draw_dex_area_with_catalog, draw_dex_category_page,
    draw_dex_category_with_catalog, draw_dex_mon_page, draw_dex_mon_page_band,
    draw_dex_mon_page_with_catalog, marker_shape, DexAreaPage, DexCategoryPage, DexFlip,
};
pub(crate) use summary::{
    move_window_info, summary_ailment, summary_move_rows, summary_move_rows_with_catalog,
    FieldSummaryFlow, MovePurpose, MoveSelect, SummaryFlip,
};
pub(crate) use trainer_card::{
    draw_keypad_icon, draw_trainer_card, draw_trainer_card_back,
    draw_trainer_card_back_with_assets, draw_trainer_card_back_with_layout,
    draw_trainer_card_photo, draw_trainer_card_with_assets, draw_trainer_card_with_layout,
    trainer_card_tile_images,
};
