//! Shared FireRed runtime and screens for the native CLI, web and mobile hosts.
//!
//! Hosts drive the same `FireRedGame` and title/boot flow. Gameplay belongs to
//! feature owners; `game`, `battle` and `double_battle` retain compatibility
//! facades. Platform wiring stays in host entry points or existing adapters
//! such as `storage` and feature-gated audio/debug services.
//! See `firered/docs/ARCHITECTURE.md` in the repository for module boundaries.

// `debug_state`'s snapshot is one deeply nested `json!` literal; the default
// macro recursion limit (128) is one field short of what the protocol carries.
#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", feature(prelude_import))]
#![cfg_attr(target_os = "none", feature(optimize_attribute))]
#![cfg_attr(target_os = "none", allow(internal_features))]
#![recursion_limit = "256"]

#[cfg(target_os = "none")]
extern crate alloc;

#[cfg(target_os = "none")]
#[prelude_import]
#[allow(unused_imports)]
use firered_data::platform::alloc_prelude::*;

#[cfg(test)]
fn regression_scratch_dir() -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tmp");
    std::fs::create_dir_all(&dir).expect("create repository regression directory");
    dir
}

pub mod bag_use;
mod bag_quantity;
mod party_bag_parent;
mod party_bag_tm;
mod poke_flute;
mod sweet_scent;
pub mod ball_anim;
pub mod battle;
mod conversion2;
mod battle_text;
mod live_battle_learn;
mod battle_picture;
mod hp_bar;
mod faint_visual;
mod field_actor;
mod single_effect_meta;
pub mod berry_pouch;
pub mod boot;
pub mod clear_save_screen;
pub mod link_session;
pub mod union_room_chat;
pub mod debug_proto;
#[cfg(feature = "debug-server")]
pub mod debug_srv;
pub mod double_battle;
pub mod deoxys_puzzle;
pub mod easy_chat;
pub mod evolution;
pub mod fade;
pub mod field_weather;
mod field_tasks;
mod field_flash;
mod field_move_show_mon;
mod fame_checker_tasks;
mod fame_checker_video;
mod fame_checker_scene;
mod native_tasks;
mod battle_sendout;
mod battle_reshow;
pub mod game;
#[cfg(feature = "johto")]
pub mod johto;
pub mod hall_of_fame;
mod hall_of_fame_pc;
mod hall_of_fame_pc_render;
mod hall_of_fame_pc_bank;
mod trainer_card;
mod trainer_card_data;
mod trainer_card_render;
mod photo_flash;
mod money_box;
mod coins_box;
mod script_strings;
mod script_yes_no;
mod script_menu_render;
mod credits_end;
mod credits_roll;
mod credits_roll_map;
mod credits_roll_visuals;
mod navigation;
mod naming_screen;
pub mod learn_move;
pub mod mail_view;
mod mail_read;
mod mail_read_render;
mod mailbox;
mod mailbox_render;
mod mail_message;
mod native_field_text;
mod native_menu_text;
mod native_palette;
mod fly_map;
mod field_fly;
mod mailbox_party_input;
mod party_choose_input;
mod party_mail_take;
mod party_mail_give_text;
mod map_preview;
pub mod main_menu;
pub mod mystery_gift_menu;
pub mod move_anim;
pub mod party_menu;
pub mod quest_log;
mod teachy_tv;
mod teachy_tv_render;
mod teachy_battle;
mod teachy_demo;
mod teachy_transition;
mod teachy_camera;
mod quest_log_playback;
mod quest_log_avatar;
mod quest_log_playback_render;
pub mod sfx;
pub mod pokedex_screen;
mod pokedex_registration_gate;
mod pokedex_screen_render;
pub mod save_card;
pub mod slot_machine;
mod slot_machine_render;
pub mod sprite_anim;
pub mod storage;
pub mod gba_ppu;
pub mod summary;
pub mod ui;
pub mod title;
pub mod trainer_tower_records;
#[cfg(any(feature = "audio-mixer", test))]
pub mod audio;

#[cfg(all(target_arch = "wasm32", feature = "web-audio"))]
pub mod web_audio;

mod studio_ui;

pub mod studio_animation_preview;
mod summary_transition;
pub mod summary_move_details;
mod summary_selection;

#[cfg(test)]
mod summary_move_details_tests;

#[cfg(test)]
mod summary_indicators_oracle_tests;

mod mon_markings;
mod storage_action_menu;
mod storage_box_chooser;
mod storage_box_scroll;
mod storage_scroll_render;
mod storage_wallpaper_menu;
mod storage_group_move;
mod input_keys;
mod help_content;
mod help_render;
mod help_system;
mod storage_cursor;
mod storage_core;
mod storage_summary;
mod storage_release;
mod storage_release_render;
mod storage_item_tasks;
mod storage_item_icons;
mod storage_item_bag;
mod storage_item_bag_render;
mod storage_item_palette;
// desktop_shell.rs is retained as optional source; the dotzuki host remains active.
