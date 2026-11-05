//! Wild-battle state machine + FRLG-style battle UI.
//!
//! Turn flow (following the decomp's battle_main/battle_util): the player
//! picks FIGHT → a move (4 slots + PP, empty slots disabled) or RUN; mobility
//! checks run first (sleep/freeze/paralysis), then strikes resolve in speed
//! order (paralysis quarters speed); damage comes from
//! [`firered_data::battle::calc_damage_ctx`] with stat stages; move effects
//! (stat down / status inflict) apply after damage; poison/burn tick at end
//! of turn. The battle ends on a faint or a successful run.
//!
//! This file is the compatibility facade. State and behavior live in the
//! feature modules below; see `docs/battle-modules.md` for ownership and tests.


// Feature implementations; public paths remain available through this facade.
mod ai_actions;
mod ai_moves;
mod ai_viability;
mod animation;
mod animation_render;
mod audio;
mod bag;
mod capture;
mod combat_math;
mod debug;
mod drawing;
mod end_turn;
#[path = "battle/yawn.rs"]
mod yawn;
mod entry_abilities;
mod experience;
mod field_menu;
mod field_menu_input;
mod field_menu_render;
mod future_attack;
mod healthbox;
mod hit_controller;
mod hit_effects;
mod items;
mod messages;
mod mobility;
mod move_effects;
mod multi_hit;
mod move_selection;
mod options;
mod outcome;
mod party;
mod baton_pass;
mod forced_switch;
mod native_party;
mod opening;
mod ghost_intro;
#[cfg(test)]
#[path = "battle/tests/ghost_turn.rs"]
mod ghost_turn_tests;
mod replacement;
mod pokedex_list;
mod pokedex_pages;
mod pokedex_registration;
mod render;
mod script_steps;
mod sendout;
mod setup;
mod state;
mod status_effect;
mod strike;
mod summary;
mod switching;
mod trainer_card;
mod trainer_items;
mod turn;
mod run;
mod tutorial;
mod update;
mod weather;
mod transform;
mod windows;

use ai_moves::{
    mirror_move_encouraged, encore_encouraged, ability_encouraged, ai_hold_effect,
    ai_hold_effect_stealable, ai_hold_effect_trick_encouraged, is_discouraged_effect,
};
pub use ai_moves::AiHoldEffect;
use animation_render::{
    draw_anim_sprite_blended_with_mix, blend_alpha, obj_affine_matrix, mon_affine_matrix,
    move_anim_tag_color,
};
pub use animation_render::draw_anim_sprite;
pub(crate) use animation_render::{
    draw_studio_particle, draw_anim_sprite_blended, expand5, MinimizeOccluder,
    draw_minimize_clones, draw_stat_change_mask, draw_role_play_silhouette, draw_mon_bg_copy,
};
use bag::{
    bag_list_first, draw_authored_bag, TossStep, BAG_MENU_ITEMS, BAG_MENU_BALLS, BAG_MENU_KEY,
    BAG_MENU_MAIL, BAG_WINDOWS,
};
pub use bag::{
    BattleBagAction, BattleBag, BagMenu,
};
pub(crate) use bag::{
    draw_bag_page, draw_bag_page_at, draw_bag_option_window, draw_bag_selected_line,
    draw_bag_message, draw_item_party_message, battle_bag_rows, draw_battle_bag,
    draw_battle_bag_with_catalog, ITEM_MENU_ICON, BERRY_POUCH_ICON, draw_item_icon,
    adjust_quantity,
};
use windows::BATTLE_YES_NO_CURSOR;
pub use capture::debug_ball_flow_meta;
pub(crate) use capture::{
    draw_battle_wait_arrow,
};
use combat_math::{
    grass_id, stage_of, stat_kind, is_physical, is_physical_type, invuln_active_for,
    semi_target_move, semi_invul_bonus, status_option, stat_label,
};
pub(crate) use combat_math::{
    is_sound_move, dynamic_move_view, held_type_boost, held_species_atk_mult,
    held_species_def_mult, ability_dmg_mult, badge_boosted, primary_status,
};
use drawing::{
    blend_pixel, latin_width, small_width_min_ls, draw_text_small_min_ls, draw_small_glyph,
    draw_type_chip_id, battle_gender,
};
pub(crate) use drawing::{
    mix_silhouette, blit_rgba, blit_rgba_faded, blit_rgba_tinted, draw_cursor,
    draw_cursor_colored, draw_list_cursor, draw_panel, draw_text, move_label, draw_glyph_small,
    draw_scroll_arrow, CHAR_MALE, CHAR_FEMALE, gender_ink, CHAR_LV_2, gender_symbol,
    draw_text_small, draw_text_shadow, draw_text_shadow_ls, draw_text_filled, draw_text_lines,
    draw_glyph_run,
};
use experience::{
    q_seed, filled_pixels,
};
pub use experience::{
    EXP_BAR_PIXELS, EXP_BAR_HOLD, LevelFlash, blend5, LEVEL_FLASH_BASE, LevelUpBox, LEVEL_BOX_X,
    LEVEL_BOX_Y, LEVEL_BOX_W, LEVEL_BOX_H, LEVEL_BOX_ROWS, level_box_stats, level_box_rows,
    ExpGrant, ExpPass, ExpBar, exp_bar_rest_pixels,
};
pub(crate) use experience::draw_level_up_box;
use field_menu::{
    ITEM_WINDOW, MAIL_MSG, PARTY_LOAD_FRAMES, BAG_LOAD_FRAMES, OPTION_LOAD_FRAMES,
    POKEDEX_LOAD_FRAMES,
};
pub use field_menu::{
    MenuState, MenuAction, StartMenu,
};
pub(crate) use field_menu::{
    PartyAction, MAIL_ROWS, ITEM_ROWS, MAIL_WINDOW, AfterFade, PartyPick, EntryPage, MenuEntry,
};
pub(crate) use future_attack::{
    future_attack_label, future_attack_damage,
};
use healthbox::{
    OPPONENT_BOX, PLAYER_BOX, box_off_dx, draw_cursor_runs, flash_px,
};
pub(crate) use healthbox::{
    bounce_index, draw_hp_bar, draw_hp_bar_with_pixels, blit_element,
    healthbox_has_major_status, draw_healthbar_label, blit_element_faded, draw_exp_bar,
    draw_status_badge, draw_status_badge_faded,
};
use hit_effects::{
    stat_drop_guard, secondary_fires, bounce_paralysis, flinch_chance, fake_out_flinch,
    apply_flinch, kings_rock_flinch, target_faint_before_contact, recoil_before_target_faint,
    drain_before_target_faint, shell_bell_after_hit, rough_skin_after_hit,
    contact_status_after_hit,
};
pub(crate) use hit_effects::{
    transform_move_pp, apply_transform,
};
use move_effects::dispatch_effect;
pub use move_effects::{
    magnitude_power, magnitude_number,
};
pub(crate) use move_selection::{
    sync_battle_pp, sync_battle_pp_for_moves,
};
use options::{
    bldy2, option_step, OPTION_BUTTON_MODE_LABELS, OptionCloseStage,
};
use pokedex_list::{
    dex_toc_icon, draw_dex_selection_icon, blit_dex_tile, blit_dex_tile_flip,
};
pub(crate) use pokedex_list::{
    LIST_HEADER, LIST_CANCEL, DEX_TOC_ROWS, DEX_TOC_ROWS_SHOWN, draw_pokedex_toc_bg,
    draw_pokedex_toc, draw_pokedex_toc_with_catalog, draw_dex_numerical_list,
    draw_dex_list_with_catalog,
};
use pokedex_pages::{
    marker_shape, draw_dex_mon_page_band,
};
pub(crate) use pokedex_pages::{
    DexFlip, DexCategoryPage, draw_dex_category_page, draw_dex_category_with_catalog,
    DexAreaPage, draw_dex_area_page, draw_dex_area_with_catalog, draw_dex_mon_page,
    draw_dex_mon_page_with_catalog,
};
use pokedex_registration::{
    draw_dex_page_zoom, blend_toward_white, blend_toward_black, draw_dex_registration,
    draw_dex_registration_with_catalog,
};
pub use pokedex_registration::{
    DexInfo, draw_dex_info_overlay, draw_dex_info_overlay_with_catalog,
};
pub(crate) use pokedex_registration::{
    page_icon_coords, DexRegistration, blend_frame,
};
use sendout::{
    tray_ball, INTRO_LEAD_FRAMES, TRAY_FADE_FRAMES, SEND_OUT_TRAINER_OUT, SEND_OUT_TRAINER_WALK,
    SEND_OUT_BALL_FROM, sendout_ball_dest, draw_rolling_ball, SEND_OUT_THROW_SE, BURST_UP,
    BURST_HOLD, BURST_DOWN, burst_fade, burst_pixel, SEND_OUT_BOX_IN, SEND_OUT_DISPLAY_HOLD,
    sendout_sprite_clock, SEND_OUT_DARK_START, SEND_OUT_DARK_STEP, SEND_OUT_DARK_STEPS,
    SEND_OUT_DARK_OBJ_LAG, SEND_OUT_BOX_CLEAR, SEND_OUT_DARK_ROWS, VOICEOVER_LINES,
    voiceover_revealed, dark_stage_keep, darken_pixel, darken_play_area,
    FOE_BOX_IN, ball_throw_pose, SEND_OUT_EMERGE_LEAD, tray_ball_x2, tray_ball_exit_x2,
    tray_bar_x2, tray_ball_delay, tray_ball_exit_delay,
};
pub use sendout::{
    TrayBall, PartyTray,
};
pub(crate) use sendout::{
    tray_balls, SEND_OUT_BALL_START, SEND_OUT_BALL_END, SEND_OUT_BALL_SPEED, SEND_OUT_RELEASE,
    SEND_OUT_BALL_OPEN, SEND_OUT_FLASH, SEND_OUT_FLASH_LEN, SEND_OUT_MATERIALIZE,
    SEND_OUT_MATERIALIZE_LEN, intro_box_cleared, SEND_OUT_LEN, SEND_OUT_LEAD, FOE_BALL_APPEAR,
    FOE_BALL_OPEN, FOE_BALL_GONE, FOE_FLASH, FOE_FLASH_LEN, FOE_MATERIALIZE, sendout_emergence,
    ball_throw_pos, sendout_emerge_scale, blit_affine_mon, blit_affine_mon_alpha,
    blit_affine_mon_matrix, blit_affine_mon_matrix_alpha, SEND_OUT_PINK, draw_party_tray,
};
use state::{
    MAGNITUDE_PAUSE_FRAMES, MAGNITUDE_WAIT_FRAMES, B_WAIT_TIME_LONG, PendingMagnitude,
    PendingAnim, SingleSubstituteCost, SubstituteRefusal, SingleMoveController,
    SingleDestinyBond, SingleResidual, SingleShedSkin, SingleEndTurnHeal, SingleFutureAttack,
    FutureAccuracyGate, SingleFaint, StrikeBeat, terrain_column, EnemyChoice, FutureShot,
    SingleMoveSelectionPage,
};
pub use state::{
    BattlePhase, PendingBall, BattleOutcome, DynPower, Step, SinglePreparedDamage, Battle,
};
pub(crate) use state::DexFlagRequest;
use strike::{
    HitSeries, finish_explosion, strike_inner, strike_selected_inner, strike_action_sequence,
    apply_single_damage_tail, apply_single_riders, commit_single_data_only,
};
use summary::{
    summary_move_rows, summary_move_rows_with_catalog,
};
pub(crate) use summary::{
    summary_ailment, move_window_info, MoveSelect, MovePurpose, SummaryFlip, FieldSummaryFlow,
};
use trainer_card::{
    draw_keypad_icon, trainer_card_tile_images,
};
pub(crate) use trainer_card::{
    draw_trainer_card_photo, draw_trainer_card_back, draw_trainer_card_back_with_assets,
    draw_trainer_card_back_with_layout, draw_trainer_card, draw_trainer_card_with_assets,
    draw_trainer_card_with_layout,
};
use trainer_items::ai_item_type;
pub use trainer_items::{
    ai_cure_flags, ai_cure_flags_for, ai_battler_cure_flags, ai_battler_cure_flags_for,
    ai_x_stat_flags, ai_x_stat_flags_for, ai_cure_message_line, ai_item_type_of,
    ai_item_type_for, MAX_TRAINER_ITEMS, TrainerItems, AiItemType, AiItemContext,
    should_use_item, should_use_item_for, apply_ai_medicine, apply_ai_medicine_with_catalog,
    ai_item_effect_page, mon_has_se_move, stats_raised, best_switch_in,
};
use tutorial::{
    OAK_PAGE_DARK_START, OAK_PAGE_DARK_STEP, OAK_PAGE_DARK_STEPS, OAK_PAGE_SWAP,
    OAK_PAGE_UNDARK_START, OAK_PAGE_END, OakPage, OakPageKind,
};
pub(crate) use tutorial::{
    OAK_PAGE_PEN, OAK_PAGE_LINE_ADVANCE,
};
pub(crate) use weather::{
    weather_continues_line, weather_ended_line,
};
use windows::{
    MENU_FRAME_TOPLEFT, MENU_FRAME_BOTTOMRIGHT, WINB_K, WINB_X, WINB_A, WINB_L, WINB_G, WINB_S,
    WINB_TL, WINB_TR, WINB_BL, WINB_BR, winb_colour, FIELD_TL, FIELD_TR, FIELD_BL, FIELD_BR,
    draw_battle_menu_window_at, blit_user_frame_tile,
};
pub(crate) use windows::{
    draw_battle_yes_no_choice,
    draw_yes_no_at, MENU_RECT, MENU_INK, ROOT_INK, MENU_INK_SHADOW, MENU_FILL,
    draw_battle_list_window, draw_field_window, draw_battle_actions, draw_battle_menu_window,
    draw_move_list, draw_menu_cursor, draw_menu_cursor_coloured, draw_std_window,
    draw_user_window, set_user_frame_type, user_frame_type, draw_field_menu_cursor,
};

use firered_data::abilities;
use firered_data::battle::{
    accuracy_eff, calc_damage_ctx, calc_damage_ctx_with_power, crit_rolls, crit_stage, hidden_power, move_effect,
    move_hits, move_high_crit, residual_damage, roll_sleep_duration, run_check,
    secondary_triggers, MoveEffect, RunCheck, RunState, StatKind, StatStages,
    StatusCondition, TypeChart,
};
use firered_data::pokedex::{Mon, Pokedex};
use firered_data::authored_abilities::Trigger as AbilityTrigger;
use firered_data::LatinFont;
use dotzuki_engine::overworld::types::Direction;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};

use crate::move_anim::AnimBand;
#[path="battle_sendout_bridge.rs"]
mod battle_bridge;
#[path="battle_reshow_bridge.rs"]
mod reshow_bridge;

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;

/// Battle RNG — same LCG as encounters.
pub use firered_data::EncounterRng;

pub use firered_data::trig::{cos_scaled, sin_scaled};

/// `gBattleStruct->AI_itemFlags` (battle_ai_switch_items.c:599-654) — which
/// status/stat the chosen item is about; `HandleAction_UseItem`
/// (battle_main.c:4178-4214) turns the lowest set bit into the message.
pub mod ai_item_flags {
    pub const CONFUSION: u8 = 0x1;
    pub const PARALYSIS: u8 = 0x2;
    pub const FREEZE: u8 = 0x4;
    pub const BURN: u8 = 0x8;
    pub const POISON: u8 = 0x10;
    pub const SLEEP: u8 = 0x20;
    pub const X_ATTACK: u8 = 0x1;
    pub const X_DEFEND: u8 = 0x2;
    pub const X_SPEED: u8 = 0x4;
    pub const X_SPATK: u8 = 0x8;
    pub const X_ACCURACY: u8 = 0x20;
    pub const DIRE_HIT: u8 = 0x80;
}

#[cfg(test)]
#[path = "battle/snatch_pressure_tests.rs"]
mod snatch_pressure_native_tests;

#[cfg(test)]
#[path = "battle/magic_coat_pressure_tests.rs"]
mod magic_coat_pressure_native_tests;

#[cfg(test)]
#[path = "battle/interception_moveend_tests.rs"]
mod interception_moveend_native_tests;

#[cfg(test)]
#[path = "battle/encore_execution_tests.rs"]
mod encore_execution_native_tests;

#[cfg(test)]
#[path = "battle/healing_prefix_tests.rs"]
mod healing_prefix_native_tests;

#[cfg(test)]
#[path = "battle/move_heal_tests.rs"]
mod move_heal_live_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-pokedex-native/tests/registration_battle_002.rs"]
mod pokedex_registration_gate_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-pokedex-native/tests/capture_flag_timing_003.rs"]
mod pokedex_capture_flag_timing_tests;

/// The player's own window frame (frame type 1, `gUserFrames[0]`): the
/// purple-grey box the ROM draws around the party page's action window and
/// every other user-framed window — a dark outline, a highlight along the
/// top/left and a shadow along the bottom/right, two dark rings, one light
/// ring, then the white field (measured pixel by pixel off the ROM's own
/// frames, docs/regression-m452/462/463). `(cx, cy, cw, ch)` is the window's
/// *content* rect; the frame wraps it (its field runs two pixels past it on
/// every side).
/// `gSaveBlock2Ptr->optionsWindowFrameType` — the save block's own global,
/// which every window drawer reads through `GetUserWindowGraphics`
/// (src/text_window_graphics.c:55). It lives here for the same reason it
/// lives in the save block in the ROM: the drawers that need it (the YES/NO
/// box, the bag's A menu, the party and mail screens) have no game handle of
/// their own, and the OPTION screen's FRAME row re-draws every one of them
/// the moment it changes (src/option_menu.c:379). The ROM has exactly one save
/// block, and this port's game loop is single-threaded, so the mirror is
/// **thread-local** — the same reasoning as `gMain`'s own key state in game.rs:
/// the game never reads it across threads, and a test's frames can no longer
/// disturb another test's (an `AtomicU8` shared by every parallel test made
/// `option_frame_row_switches_the_user_window_art` flaky: any other test's
/// `load_save` resets the type to its save's own value mid-test).
thread_local! {
    static USER_FRAME_TYPE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
#[path = "battle/tests/button_mode_option_tests.rs"]
mod button_mode_option_tests;


#[cfg(test)]
#[path = "field_summary_flow_tests.rs"]
mod field_summary_flow_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-roundtrip/tests/battle-integration-tests.rs"]
mod storage_roundtrip_integration_tests;

#[cfg(test)]
#[path = "egg_view_tests.rs"]
mod egg_view_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-memento/drafts/root-action-context-tests-002/tests.rs"]
mod memento_pre_faint_original_004;

#[cfg(test)]
#[path = "battle/tests/core.rs"]
mod tests;


/// M569 — the end-of-turn order, pinned against the ROM's two tables
/// (battle_util.c:451-463 field pass, :722-741 battler chain). Every test
/// here reads the *sequence* of steps, which is the whole point of the
/// exercise: the old port ran its blocks in an order of its own.
#[cfg(test)]
#[path = "battle/tests/residual_status.rs"]
mod tests569;


/// M569 — the three small errata: HIDDEN_POWER's IVs, SPIKES' floaters and
/// WONDER_GUARD's `&& power` gate.
#[cfg(test)]
#[path = "battle/tests/damage_and_spikes.rs"]
mod tests569errata;


/// M570 — the "call another move" family: METRONOME, MIMIC, SKETCH,
/// SLEEP_TALK and ASSIST, all on the shared forbidden tables
/// (`sMovesForbiddenToCopy`, src/battle_script_commands.c:707-729).
#[cfg(test)]
#[path = "battle/tests/copy_moves.rs"]
mod tests570;


/// M581 — the ENDTURN slots that used to be comment-only: LOCK_ON / CHARGE
/// run on the clock, DISABLE / ENCORE announce their expiry, TAUNT stays
/// silent.
#[cfg(test)]
#[path = "battle/tests/end_turn_abilities.rs"]
mod tests581;


/// M1076 — the held-item first batch, singles side: WHITE_HERB, MENTAL_HERB,
/// the five flavor berries, the five pinch stat berries, LANSAT and STARF
/// (`ItemBattleEffects`'s `ITEMEFFECT_NORMAL` arms, src/battle_util.c:
/// 2609-2624 / 2819-2827 / 2454-2469 / 2655-2718).
#[cfg(test)]
#[path = "battle/tests/held_medicine.rs"]
mod tests1076;


#[cfg(test)]
#[path = "battle/tests/switch_ability_tests.rs"]
mod switch_ability_tests;


#[cfg(test)]
#[path = "battle/tests/obedience_tests.rs"]
mod obedience_tests;


#[cfg(test)]
#[path = "battle/tests/single_rollout_rules.rs"]
mod single_rollout_rules;


#[cfg(test)]
fn advance_wild_turn_choice_rng(rng: &mut EncounterRng, occupied_slots: &[usize]) {
    rng.next(65536); // BattleBeginFirstTurn / BattleTurnPassed gRandomTurnNumber.
    advance_wild_opponent_choice_rng(rng, occupied_slots);
}

#[cfg(test)]
fn advance_wild_opponent_choice_rng(rng: &mut EncounterRng, occupied_slots: &[usize]) {
    // OpponentHandleChooseMove: reject MOVE_NONE, with no scoring draws.
    loop {
        if occupied_slots.contains(&(rng.next(4) as usize)) { return; }
    }
}

#[cfg(test)]
#[path = "battle/tests/single_super_fang_rules.rs"]
mod single_super_fang_rules;


#[cfg(test)]
#[path = "battle/tests/tests_item_turn_pipeline.rs"]
mod tests_item_turn_pipeline;


#[cfg(test)]
#[path = "battle/tests/tests_residual_replacements.rs"]
mod tests_residual_replacements;


#[cfg(test)]
#[path = "battle/tests/tests_single_sketch_rules.rs"]
mod tests_single_sketch_rules;


#[cfg(test)]
#[path = "battle/tests/tests_single_rampage_native_effects.rs"]
mod tests_single_rampage_native_effects;


#[cfg(test)]
#[path = "battle/tests/tests_single_independent_confusion.rs"]
mod tests_single_independent_confusion;


#[cfg(test)]
#[path = "battle/tests/tests_single_flutes.rs"]
mod tests_single_flutes;


#[cfg(test)]
#[path = "battle/tests/role_play_silhouette_renderer_tests.rs"]
mod role_play_silhouette_renderer_tests;


#[cfg(test)]
#[path = "battle/tests/stat_change_mask_renderer_tests.rs"]
mod stat_change_mask_renderer_tests;


#[cfg(test)]
#[path = "battle/tests/single_minimize_rules.rs"]
mod single_minimize_rules;




#[cfg(test)]
#[path = "battle/tests/single_live_action_tests.rs"]
mod single_live_action_tests;


#[cfg(test)]
fn single_test_tick_until(b:&mut Battle,d:&Pokedex,c:&TypeChart,ready:impl Fn(&Battle)->bool) {
    let mut input=InputState::new();
    for frame in 0..8000 {
        if ready(b) {return;}
        input.begin_frame();if frame%2==0 {input.press(GbButton::A);}else{input.release(GbButton::A);}
        b.update(d,c,&input);
    }
    assert!(ready(b),"single controller did not reach condition: {} / {:?}",b.debug_phase(),b.message);
}

#[cfg(test)]
#[path = "battle/tests/single_datahp_tests.rs"]
mod single_datahp_tests;


#[cfg(test)]
#[path = "battle/tests/single_datahp_focus_band_tests.rs"]
mod single_datahp_focus_band_tests;


#[cfg(test)]
#[path = "battle/tests/old_man_tutorial_tests.rs"]
mod old_man_tutorial_tests;


#[cfg(test)]
#[path = "battle/tests/single_post_barrier_tests.rs"]
mod single_post_barrier_tests;


#[cfg(test)]
#[path = "battle/tests/single_move_end_prefix_tests.rs"]
mod single_move_end_prefix_tests;


#[cfg(test)]
#[path = "battle/tests/single_tryfaint_tests.rs"]
mod single_tryfaint_tests;


#[cfg(test)]
#[path = "battle/tests/single_exp_caption_tests.rs"]
mod single_exp_caption_tests;


#[cfg(test)]
#[path = "battle/tests/player_gender_render_tests.rs"]
mod player_gender_render_tests;


#[cfg(test)]
#[path = "battle/tests/single_faint_clear_tests.rs"]
mod single_faint_clear_tests;


#[cfg(test)]
#[path = "battle/tests/single_destiny_bond_tests.rs"]
mod single_destiny_bond_tests;


#[cfg(test)]
#[path = "battle/tests/single_substitute_visual_tests.rs"]
mod single_substitute_visual_tests;


#[cfg(test)]
#[path = "battle/tests/substitute_move_controller_tests.rs"]
mod substitute_move_controller_tests;


#[cfg(test)]
#[path = "battle/tests/substitute_move_faint_boundary_tests.rs"]
mod substitute_move_faint_boundary_tests;


#[cfg(test)]
#[path = "battle/tests/substitute_cost_tests.rs"]
mod substitute_cost_tests;


#[cfg(test)]
#[path = "battle/tests/substitute_cost_creation_boundary_tests.rs"]
mod substitute_cost_creation_boundary_tests;

#[cfg(test)]
#[path = "battle/tests/status_residual_original_tests.rs"]
mod status_residual_original_tests;


#[cfg(test)]
#[path = "battle/tests/live_status_residual_tests.rs"]
mod live_status_residual_tests;


#[cfg(test)]
#[path = "battle/tests/live_endturn_traversal_tests.rs"]
mod live_endturn_traversal_tests;


#[cfg(test)]
#[path = "battle/tests/live_endturn_silent_slot_tests.rs"]
mod live_endturn_silent_slot_tests;


#[cfg(test)]
#[path = "battle/tests/shed_skin_original_tests.rs"]
mod shed_skin_original_tests;


#[cfg(test)]
#[path = "battle/tests/endturn_heal_controller_tests.rs"]
mod endturn_heal_controller_tests;


#[cfg(test)]
#[path = "battle/tests/single_wish_tests.rs"]
mod single_wish_tests;


#[cfg(test)]
#[path = "battle/tests/volatile_residual_controller_tests.rs"]
mod volatile_residual_controller_tests;


#[cfg(test)]
#[path = "battle/tests/volatile_residual_table_tests.rs"]
mod volatile_residual_table_tests;


#[cfg(test)]
#[path = "battle/tests/live_wrap_residual_tests.rs"]
mod live_wrap_residual_tests;


#[cfg(test)]
#[path = "battle/tests/wrap_table_original_tests.rs"]
mod wrap_table_original_tests;


#[cfg(test)]
#[path = "battle/tests/future_endturn_order_tests.rs"]
mod future_endturn_order_tests;


#[cfg(test)]
#[path = "battle/tests/future_damage_original_tests.rs"]
mod future_damage_original_tests;


#[cfg(test)]
#[path = "battle/tests/future_controller_tests.rs"]
mod future_controller_tests;


#[cfg(test)]
#[path = "battle/tests/future_accuracy_original_tests.rs"]
mod future_accuracy_original_tests;


#[cfg(test)]
#[path = "battle/tests/future_bucket_original_tests.rs"]
mod future_bucket_original_tests;


#[cfg(test)]
#[path = "battle/tests/future_healthbox_hit_tests.rs"]
mod future_healthbox_hit_tests;


#[cfg(test)]
#[path = "battle/tests/status_hp_label_tests.rs"]
mod status_hp_label_tests;


#[cfg(test)]
#[path="../../../../assets/recreation-teachy-tv/tests/battle-integration.rs"]
mod teachy_pokedude_battle_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-navel-rock/tests/capture_tail_window_original_001.rs"]
mod capture_tail_window_original;

#[cfg(test)]
#[path = "../../../../assets/recreation-perish-song/drafts/next-002/tests.rs"]
mod perish_original_tests;

#[path="battle_pp.rs"]
mod native_pp;
#[path="battle_status_pp.rs"]
mod status_pp;
#[cfg(test)]
#[path="../../../../assets/recreation-battle-pp/drafts/shared-status-pp-next-002/status_original_tests.rs"]
mod early_status_pp_original;

#[path="battle_action.rs"]
mod native_action;

#[path = "battle/move_heal.rs"]
mod move_heal;
#[cfg(test)]
#[path="../../../../assets/recreation-battle-pp/drafts/sleep-talk-dispatch-next-002/actual_tests.rs"]
mod called_action_original_tests;

#[cfg(test)]
#[path="../../../../assets/recreation-battle-pp/drafts/called-action-followups-next-001/actual_tests.rs"]
mod called_action_followup_tests;

#[cfg(test)]
#[path="../../../../assets/recreation-battle-pp/drafts/disobedient-action-next-002/actual_tests.rs"]
mod disobedient_action_original_tests;


#[cfg(test)]
#[path = "battle/tests/independent_future_attack_tests.rs"]
mod independent_future_attack_tests;


#[cfg(test)]
#[path = "battle/tests/held_alias_runtime_tests.rs"]
mod held_alias_runtime_tests;


#[cfg(test)]
#[path = "battle/tests/owned_trigger_runtime_tests.rs"]
mod owned_trigger_runtime_tests;


#[path="battle/present.rs"]
mod present;
#[path="battle/trainer_ball.rs"]
mod trainer_ball;
#[path="battle/capture_command.rs"]
mod capture_command;
#[path="battle/capture_prefix.rs"]
mod capture_prefix;
#[cfg(test)]
#[path="battle/capture_command_tests.rs"]
mod capture_command_tests;
#[path="battle/safari_selection.rs"]
mod safari_selection;
#[path="battle/move_end.rs"]
mod move_end;
#[path="battle/action_finished.rs"]
mod action_finished;
pub(crate) mod turn_actions;
#[path="battle/opponent_switch.rs"]
pub(crate) mod opponent_switch;
#[path="battle/single_flow.rs"]
mod single_flow;
#[cfg(test)]
#[path="battle/present_tests.rs"]
mod present_native_tests;

#[path="battle/present_damage.rs"]
pub(crate) mod present_damage;

#[cfg(test)]
#[path = "battle/revive_target_tests.rs"]
mod revive_target_tests;
