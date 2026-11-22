//! FireRed game entry point and shared module wiring.
//!
//! Reproduces `pokefirered`'s metatile compositing pipeline on the dotzuki
//! framebuffer. Each 16×16 metatile is two 2×2-tile layers; the player sprite
//! composites *between* them so it walks behind tree canopies and roof tops
//! (the `DrawMetatile` bottom/middle/top BG split, collapsed into three
//! framebuffer passes — see [`LayerType`]).

// `web_time` re-exports std's Instant on native and wraps
// `performance.now()` on wasm32, where std's time is unimplemented — the
// frame-delta clock below runs in both builds through this one type.
use web_time::Instant;

use crate::battle::Battle;
use crate::sprite_anim::SpriteAnim;
// `BlendPalette` 与 `BLDCNT_EFFECT_DARKEN` 那两个小工具住在 title.rs（M851 把
// 标题屏那几拍量出来的时候落的），主菜单与新游戏那 11 格都用同一套。
use crate::title::{blend_entry, darken, expand_5bit, RGB_BLACK};
use firered_data::text_codes::Control;
use firered_data::TextWindow;
use firered_data::{
    resolve_connection, EncounterRng, EncounterTables, GameMap, GameText, LayerType, LatinFont, SmallFont,
    MapEvents, MapRegistry, Mon, Page, Pokedex, SaveState, SpriteSheet, TileEntry, WarpEvent,
    GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH, METATILE, PLAYER_FRAME_H, PLAYER_FRAME_W,
};
use crate::double_battle::DoubleBattle;
use dotzuki_engine::camera::{Camera, Vec2};
use crate::field_actor::FireRedActor as OverworldActor;
use dotzuki_engine::overworld::actor::OverworldCollision;
use dotzuki_engine::overworld::player_movement::direction_delta;
use dotzuki_engine::overworld::types::Direction;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
#[path = "../../../../assets/recreation-storage-roundtrip/effects/naming/box_icon.rs"]
mod box_naming_icon;
#[cfg(test)]
#[path = "storage_scroll_render_tests.rs"]
mod storage_scroll_render_tests;
#[cfg(test)]
#[path = "storage_group_move_quest_tests.rs"]
mod storage_group_move_quest_tests;
#[cfg(test)]
#[path = "storage_group_move_compositor_tests.rs"]
mod storage_group_move_compositor_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-storage-roundtrip/tests/game-current-box-tests.rs"]
mod storage_current_box_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-storage-roundtrip/tests/game-field-return-tests.rs"]
mod field_return_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-storage-roundtrip/tests/naming-render-tests.rs"]
mod box_naming_render_tests;
#[cfg(test)]
#[path = "hall_of_fame_integration_tests.rs"]
mod hall_of_fame_integration_tests;
#[cfg(test)]
#[path = "hall_of_fame_pc_game_tests.rs"]
mod hall_of_fame_pc_game_tests;
#[path = "trainer_card_game.rs"]
mod trainer_card_game;
#[path = "photo_printer_game.rs"]
mod photo_printer_game;
#[path = "slot_machine_game.rs"]
mod slot_machine_game;
#[path = "pokedex_game.rs"]
mod pokedex_game;
#[path = "quest_log_game.rs"]
mod quest_log_game;
#[path = "teachy_game.rs"]
mod teachy_game;
#[path = "teachy_party.rs"]
mod teachy_party;
#[cfg(test)]
#[path = "native_mail_save_tests.rs"]
mod native_mail_save_tests;
#[path = "mail_game.rs"]
mod mail_game;
#[path = "mailbox_game.rs"]
mod mailbox_game;
#[path = "party_mail_game.rs"]
mod party_mail_game;
#[path="party_item_give.rs"]
mod party_item_give;
#[path = "party_bag_game.rs"]
mod party_bag_game;
#[path = "party_bag_resources.rs"]
mod party_bag_resources;
#[path = "party_bag_tm_game.rs"]
mod party_bag_tm_game;
#[path = "cape_brink.rs"]
mod cape_brink;
#[path = "cape_brink_game.rs"]
mod cape_brink_game;
#[path = "navel_rock_game.rs"]
mod navel_rock_game;
#[path = "field_party_return.rs"]
mod field_party_return;
#[path = "party_choose_game.rs"]
mod party_choose_game;
#[path = "field_tutor_game.rs"]
mod field_tutor_game;
#[path = "fame_checker_game.rs"]
mod fame_checker_game;
#[path = "field_callback_game.rs"]
mod field_callback_game;
#[path = "field_flash_game.rs"]
mod field_flash_game;
#[path = "field_fly_game.rs"]
mod field_fly_game;
#[path = "script_movement_game.rs"]
mod script_movement_game;
#[path = "native_script_game.rs"]
mod native_script_game;
#[path="native_script_entry_game.rs"]
mod native_script_entry_game;
#[path="mystery_gift_game.rs"]
mod mystery_gift_game;
use native_script_entry_game::ScriptEngine;
#[path = "field_message_game.rs"]
mod field_message_game;
#[path = "field_picture_game.rs"]
mod field_picture_game;
#[path = "legacy_field_message_game.rs"]
mod legacy_field_message_game;
#[path="trainer_common_game.rs"]
mod trainer_common_game;
#[path="badge_flags_game.rs"]
mod badge_flags_game;
#[path="trainer_approach_game.rs"]
mod trainer_approach_game;
#[cfg(test)]
#[path="game_legacy_native_printer_tests.rs"]
mod legacy_native_printer_tests;
#[path = "questionnaire_game.rs"]
mod questionnaire_game;
#[cfg(test)]
#[path = "mystery_gift_field_tests.rs"]
mod mystery_gift_field_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-cape-brink/tests/field_flow.rs"]
mod cape_brink_field_flow_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/game_party_bag_parent.rs"]
mod game_party_bag_parent_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/game_party_bag_tm.rs"]
mod game_party_bag_tm_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/game_party_mail_take.rs"]
mod party_mail_game_tests;
#[cfg(test)]
#[path="../../../../assets/recreation-mailbox/tests/game_party_item_give.rs"]
mod game_party_item_give_tests;
#[cfg(test)]
#[path="../../../../assets/recreation-mailbox/tests/game_mail_write_commit.rs"]
mod mail_write_commit_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/game_host_mailbox.rs"]
mod mailbox_game_tests;
#[path = "quest_log_field_input.rs"]
mod quest_log_field_input;
#[cfg(test)]
#[path="../../../../assets/recreation-teachy-tv/tests/printer.rs"]
mod teachy_printer_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-navel-rock/drafts/field-root-compile-fix-001/game_species_numbers_tests.rs"]
mod species_numbers_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-story-coverage/tests/hof_original_owner_tests.rs"]
mod hof_original_owner_tests;
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
use dotzuki_renderer::window::GameLoop;


/// How fast the evolution scene's closing page types: one glyph every four
/// frames, the speed the ROM's own printer runs at on the live scene (57
/// characters over 224 frames, docs/regression-m863). It is
/// `gText_CongratsPkmnEvolved`'s own rate, and the same as the battle
/// message box's (`TYPED_FRAMES_PER_CHAR` in battle.rs).
const CONGRATS_FRAMES_PER_CHAR: u32 = 4;

mod evolution_scene;
pub use evolution_scene::*;

mod fishing;

mod npc_state;
use npc_state::*;

mod pc_menu;
mod pc_field;
pub(crate) use pc_menu::*;
mod pc_menu_input;
mod pc_menu_render;
mod pc_storage_render;
use pc_storage_render::*;

/// The original credits callback owns its maps, text windows and OBJ tasks.
use crate::credits_roll::CreditsRoll as CreditsScreen;

#[path="credits_timeline.rs"]
mod credits_timeline;

mod intro_scene;
pub(crate) use intro_scene::*;

mod name_entry;
pub(crate) use name_entry::*;

mod shop_menu;
mod shop_field;
mod easy_chat_field;
mod shop_inventory;
mod shop_sell;
mod shop_buy;
mod shop_buy_list;
mod shop_buy_viewport;
mod shop_video;
mod bag_navigation;
mod shop_sell_windows;
pub(crate) use shop_menu::*;

mod mail_view;
pub(crate) use mail_view::*;

mod pouch_menu;
pub(crate) use pouch_menu::*;

mod exchange_menu;
pub(crate) use exchange_menu::*;

mod object_state;
pub(crate) use object_state::*;

mod dialogue;
pub(crate) use dialogue::*;

#[cfg(test)]
#[path = "game/battle_printer_latch_tests.rs"]
mod battle_printer_latch_tests;

#[cfg(test)]
#[path = "game/battle_weather_tests.rs"]
mod battle_weather_tests;
#[cfg(test)]
#[path = "game/battle_tutorial_tests.rs"]
mod battle_tutorial_tests;
#[cfg(test)]
#[path = "game/battle_opening_tests.rs"]
mod battle_opening_tests;
#[cfg(test)]
#[path = "game/wild_opening_tests.rs"]
mod wild_opening_tests;
#[cfg(test)]
#[path = "game/ghost_opening_tests.rs"]
mod ghost_opening_tests;
#[cfg(test)]
#[path = "game/single_party_tests.rs"]
mod single_party_tests;
#[cfg(test)]
#[path = "game/battle_transform_tests.rs"]
mod battle_transform_tests;

#[cfg(test)]
#[path = "johto_tests.rs"]
mod johto_mvp_tests;

#[path = "help_game.rs"]
mod help_game;

mod initialization;
mod debug_state;
mod save_state;
mod field_events;
mod itemfinder;
mod poke_flute;
mod rematches;
mod vs_seeker;
mod whiteout;
mod field_moves;
mod party_items;
mod party_battle;
mod ereader_battle;
mod game_corner_records;
mod bag_items;
mod script_list_arrows;
mod script_list_menu;
mod elevator_list;
mod evolution;
mod script_overlays;
mod trade_scene;
mod trade_render;
use trade_scene::TradeScene;
mod surf;
mod legacy_interactions;
mod script_admission;
mod script_input;
mod script_commands;
mod script_special_dispatch;
mod map_music;
mod gift_mons;
mod script_state;
mod field_effects;
mod coord_events;
mod field_objects;
mod cutscenes;
mod hall_of_fame;
mod npc_services;
mod script_specials;
#[cfg(test)]
#[path = "ereader_guest_tests.rs"]
mod ereader_guest_tests;
mod move_relearner;
mod move_deleter;
mod legacy_quests;
mod daycare_level_menu;
mod daycare_service;
mod daycare_breeding;
mod dex;
mod save_dialog;
mod trainer_battles;
mod ground_effects;
mod ground_sprites;
mod battle_learning;
mod story_data;
mod map_entry;
mod wild_battles;
mod battle_stats;
mod field_poison;
mod warps;
mod encounters;
mod tileset_animation;
mod npc_movement;
mod player_movement;
mod field_render;
mod field_sprite_priority;
mod field_sprite_render;
mod field_text_render;

impl Default for FireRedGame {
    fn default() -> Self {
        Self::new("PalletTown").expect("PalletTown map embedded")
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-navel-rock/drafts/species-display-names-game-next-002/game_names_original_002.rs"]
mod original_species_display_names_game_001;

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/drafts/field-message-native-game-next-002/game_script_movement_original_002.rs"]
mod game_script_movement_original_002;
#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/drafts/field-message-native-game-next-002/game_field_message_original_002.rs"]
mod game_field_message_original_002;
#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/drafts/field-root-course-fix-001/game_native_field_admission_002.rs"]
mod game_native_field_admission_002;

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/drafts/field-task-bridge-correction-next-001/game_typed_bridge_original_001.rs"]
mod game_typed_bridge_original_001;

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/drafts/field-input-lock-boundary-next-001/game_field_input_lock_original_001.rs"]
mod game_field_input_lock_original_001;

#[cfg(test)]
#[path = "game/tests.rs"]
mod tests;

#[cfg(test)]
pub(crate) use tests::pc_naming_loading_game;

mod frame_callback;
mod naming_frame;
mod field_naming;
mod caught_naming;
mod field_interaction;
mod signpost;
mod script_multichoice;
mod cable_club;
mod frame_update;
mod start_menu_frame;
mod battle_frame;
mod double_battle_frame;
mod field_movement_frame;
mod frame_render;

// Native-only: dotzuki_renderer::window does not exist on wasm32 — the web
// crate forwards its own dotzuki_web::GameLoop to the inherent pub
// update/draw above.
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
impl GameLoop for FireRedGame {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        FireRedGame::update(self, input)
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        FireRedGame::draw(self, fb)
    }
}

// Preserve the public app path; the serializable type lives with SaveState.
pub use firered_data::save::ObjectTemplateWrite;

#[path = "studio_scene_preview.rs"]
pub mod studio_scene_preview;
mod battle_controller;
#[cfg(test)]
#[path = "game/obedience_context_tests.rs"]
mod obedience_context_tests;

#[cfg(test)]
#[path = "game/battle_message_scroll_tests.rs"]
mod battle_message_scroll_tests;

#[cfg(test)]
#[path = "game/battle_plain_scroll_tests.rs"]
mod battle_plain_scroll_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-navel-rock/tests/game_capture_text_original_001.rs"]
mod native_capture_text_original;

#[cfg(test)]
#[path = "../../../../assets/recreation-navel-rock/tests/game_capture_pc_original_002.rs"]
mod capture_pc_original;

#[cfg(test)]
#[path = "game_capture_admission_tests.rs"]
mod capture_admission_tests;

#[cfg(test)]
#[path = "game_safari_selection_tests.rs"]
mod safari_selection_game_tests;

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/drafts/raw-slow-run-entry-next-001/game_avatar_action_leaves_original_002.rs"]
mod game_avatar_action_leaves_original_001;

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/drafts/raw-slow-run-entry-next-001/game_raw_slow_run_entry_original_001.rs"]
mod game_raw_slow_run_entry_original_001;

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/tests/return_sprite_held_reset_002.rs"]
mod return_sprite_held_reset_001;

#[path="battle_reshow_game.rs"]
mod battle_reshow_game;
#[cfg(test)]
#[path="game/native_reshow_tests.rs"]
mod native_reshow_tests;

#[path = "game_navigation.rs"]
mod game_navigation;

#[path = "game_touch_ui.rs"]
mod game_touch_ui;

#[cfg(test)]
#[path="double_present_game_tests.rs"]
mod double_present_game_tests;

#[cfg(test)]
#[path = "game/studio_fly_list_regression.rs"]
mod studio_fly_list_regression;

#[cfg(test)]
#[path="game_quest_log_msgbox_tests.rs"]
mod quest_log_msgbox_tests;

// Shared models and helpers retain their existing game:: paths.
mod world_geometry;
use world_geometry::*;
use ground_effects::*;
pub use field_effects::*;
pub use surf::*;
mod field_text;
pub(crate) use field_text::*;
pub(crate) mod map_banner;
use map_banner::*;
mod battle_transitions;
pub use battle_transitions::*;
use story_data::*;
mod egg_hatch_flow;
mod egg_hatch_render;
use egg_hatch_render::*;
mod palette_fade;
pub use palette_fade::*;
pub use fishing::*;
mod healing_scene;
pub use healing_scene::*;
mod ss_anne_scene;
pub use ss_anne_scene::*;
mod diploma;
pub(crate) use diploma::DiplomaScreen;
mod deoxys_triangle;
mod ending_screens;
pub(crate) use ending_screens::*;
mod screen_effects;
mod field_shake;
pub use screen_effects::*;
pub(crate) use elevator_list::*;
pub(crate) use save_dialog::*;
pub(crate) use script_overlays::*;
mod menu_drawing;
use menu_drawing::*;
pub(crate) use cutscenes::*;
mod collision;
use collision::*;
pub(crate) use battle_learning::*;
use player_movement::*;
mod state;
pub use state::*;
mod input_dispatch;
pub(crate) use input_dispatch::*;
pub(crate) use warps::*;
use map_entry::*;
pub use script_state::*;
use trainer_battles::*;

#[cfg(test)]
mod lorelei_dolls_tests;

#[cfg(test)]
mod fan_club_map_tests;

#[cfg(test)]
mod battle_stats_tests;
