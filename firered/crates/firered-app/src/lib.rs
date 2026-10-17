//! firered-app's library face: the game itself plus its screens, exposed so
//! the native CLI (`main.rs`) and the web build (`firered-web`) drive the
//! identical `FireRedGame` + `TitleScreen` flow. All platform-specific
//! wiring (window loop, PNG/trace harness, TCP debug server) stays in the
//! bin or behind features; on wasm32 the `window`/`debug_srv`/`audio`
//! pieces drop out per the same gating dotzuki-app uses.

// `debug_state`'s snapshot is one deeply nested `json!` literal; the default
// macro recursion limit (128) is one field short of what the protocol carries.
#![recursion_limit = "256"]

pub mod bag_use;
pub mod ball_anim;
pub mod battle;
pub mod berry_pouch;
pub mod boot;
pub mod debug_proto;
#[cfg(feature = "debug-server")]
pub mod debug_srv;
pub mod double_battle;
pub mod easy_chat;
pub mod evolution;
pub mod fade;
pub mod game;
pub mod johto;
mod navigation;
pub mod learn_move;
pub mod mail_view;
pub mod main_menu;
pub mod move_anim;
pub mod party_menu;
pub mod sfx;
pub mod save_card;
pub mod slot_machine;
pub mod sprite_anim;
pub mod storage;
pub mod summary;
pub mod title;
#[cfg(any(feature = "audio", feature = "web-audio"))]
pub mod audio;

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub mod desktop_shell;
