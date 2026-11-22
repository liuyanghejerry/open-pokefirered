//! Double-battle controller (decomp battle_main.c BATTLE_TYPE_DOUBLE /
//! `trainerbattle_double`): two actives per side, turn order by move
//! priority then speed (GetWhoStrikesFirst, battle_main.c:3400), target
//! selection (HandleAction_UseMove's branch order + GetMoveTarget),
//! FOLLOW_ME / LIGHTNING_ROD redirection, and the doubles face semantics
//! of the spread classes — MOVE_TARGET_BOTH (SURF, BLIZZARD, ...) hits
//! both foes at `/2` while both are up (pokemon.c:2553/2604), while
//! MOVE_TARGET_FOES_AND_ALLY (EARTHQUAKE) sweeps every other battler at
//! full power in battler-id order. HELPING_HAND multiplies the ally's
//! damage ×15/10 for the turn (battle_script_commands.c:1219).
//!
//! This file is the compatibility facade. State, turn execution, effects,
//! switching and presentation live in feature modules. See
//! `docs/battle-modules.md` for ownership and regression-test locations.


// Feature implementations; public paths remain available through this facade.
mod accuracy;
mod ai;
mod animation_control;
mod audio;
mod battler;
mod debug;
mod effects;
mod end_turn;
mod entry_abilities;
mod execution;
mod experience;
mod faint;
mod focus_punch;
mod forced_switch;
mod hit_controller;
mod hit_effects;
mod items;
mod messages;
mod mobility;
mod mirror_move;
mod outcome;
mod opening;
mod render;
mod required_party;
mod replacement;
mod selection;
mod sendout;
mod setup;
mod state;
mod strike;
mod switching;
mod targeting;
mod trainer_items;
mod turn;
mod update;
mod weather;
mod transform;

use audio::{
    should_play_normal, cry_id,
};
use battler::{
    side_index, battler_index, battler_at, is_physical_type, status_verb, stage_of, stat_label,
};
pub use battler::{
    Side, DoubleBattler,
};
use effects::parse_stat_effects;
use messages::battle_message_lines;
use render::{
    draw_double_hp_numbers, blit_mon, blit_mon_emerging, blit_mon_blend, mon_shift, box_status,
    blit_sprite,
};
use selection::BENCH_CANCEL;
use sendout::{
    SECOND_CRY_FRAMES, SendOutPath, RELEASE2_DELAY,
};
pub(crate) use sendout::{
    BOX_ENTRY_FRAMES, INTRO_PAGE_FRAMES,
};
use state::{
    RequiredSummaryFlow, StrikeResult, Action, MovePresentation, AnimationCheckpoint,
    DoubleMoveAnimation, DoubleFutureShot, InitialEntryEvent, InitialEntryPagePhase,
    InitialEntryPage, MoveSelectionPage, FocusSetupPhase, FocusSetupPage, MatchedDoubleStrike,
    PreparedDoubleStrike, PostHpKind, PostHpPlan, StatusVisual, StatusVisualCapture,
    SynchronizeRequest, CommittedDoubleStrike, ImmunityKind, ImmunityCure, StatBoostAction,
    UtilityMove, UtilityMoveKind, DoubleStrikePhase, LiveDoubleStrike, TurnContinuation, LearnEvent,
};
pub use state::{
    DPhase, DoubleBattle,
};
use targeting::TARGET_IDENTITIES;

use crate::battle::BattleOutcome;
use firered_data::abilities;
use firered_data::authored_abilities::Trigger as AbilityTrigger;
#[cfg(test)]
use firered_data::battle::calc_damage_ctx;
use firered_data::battle::{
    accuracy_eff, crit_rolls, crit_stage, move_effect, move_high_crit,
    move_hits, secondary_triggers, MoveEffect, StatKind, StatStages, StatusCondition,
};
use firered_data::encounters::EncounterRng;
use firered_data::pokedex::{Mon, Pokedex, MoveData};
use firered_data::TypeChart;

mod use_move;
mod script_state;
mod action_finished;
mod entry_effects;
mod held_items;
mod opponent_switch;
mod present;
#[cfg(test)]
mod present_tests;
#[cfg(test)]
mod present_text_tests;
#[cfg(test)]
mod action_finished_tests;
#[cfg(test)]
mod opponent_switch_tests;

use crate::faint_visual::FaintVisual;

use crate::hp_bar::HpBar as DoubleHpBar;

#[cfg(test)]
#[path = "double_battle/tests/core.rs"]
mod tests;


// ── menu / rendering (PcMenu-style: the game layer forwards input) ────────

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;

/// Complete an EXP interruption before inspecting the remainder of a turn.
/// These fixtures have no full-set lesson; a new ask must not be hidden.
#[cfg(test)]
fn finish_exp_interruption(b:&mut DoubleBattle) {
    for _ in 0..2000 {
        if b.pending_turn.is_none() {return;}
        assert!(b.move_learn.is_none(),"fixture needs an explicit lesson choice");
        b.page();
    }
    panic!("EXP interruption failed to return to its saved action");
}

/// Preserve the actual consumed transcript as an EXP callback returns.
/// A required replacement now runs at its original per-action TryFinish,
/// so its pages can precede (and be consumed before) the remaining actors.
#[cfg(test)]
fn finish_exp_interruption_transcript(b:&mut DoubleBattle)->Vec<String> {
    let mut transcript=Vec::new();
    for _ in 0..4000 {
        if b.pending_turn.is_none() {
            transcript.extend(b.messages.iter().cloned());return transcript;
        }
        assert!(b.move_learn.is_none(),"fixture needs an explicit lesson choice");
        let first=b.messages.first().cloned();let pages=b.presented_pages;
        b.page();
        if b.presented_pages>pages {transcript.extend(first);}
    }
    panic!("EXP interruption failed to return to its saved action");
}

/// Test helper: page the send-out through (A skips a line) and let the four
/// boxes slide in, so a fresh battle sits on its action menu — what every
/// UI test wants and what the ROM reaches after its own intro.
#[cfg(test)]
fn settle_intro(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) {
    for _ in 0..3000 {
        if matches!(b.phase,DPhase::Choose {..}) && b.entry_done() {return;}
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);
        b.update_ui(dex,chart,&input);
    }
    panic!("send-out and initial ability scripts did not reach action selection");
}

#[cfg(test)]
#[path = "double_battle/tests/spread_damage.rs"]
mod tests320;


#[cfg(test)]
#[path = "double_battle/tests/presentation.rs"]
mod tests325;


/// Test helper (all test modules): the engine applies the decomp's 85..=100%
/// damage spread, so exact pre-spread expectations need a band.
#[cfg(test)]
fn assert_within_spread(got: u32, expected: u32, what: &str) {
    assert!(
        got + 1 >= expected * 85 / 100 && got <= expected + 1,
        "{what}: got {got}, expected ~{expected} (85-100% spread)"
    );
}

#[cfg(test)]
#[path = "double_battle/tests/stat_changes.rs"]
mod tests327;


#[cfg(test)]
#[path = "double_battle/tests/sound_and_status.rs"]
mod tests328;


#[cfg(test)]
#[path = "double_battle/tests/charge.rs"]
mod tests329;


#[cfg(test)]
#[path = "double_battle/tests/two_turn_moves.rs"]
mod tests330;


#[cfg(test)]
#[path = "double_battle/tests/move_locks.rs"]
mod tests343;


#[cfg(test)]
#[path = "double_battle/tests/imprison.rs"]
mod tests344;


#[cfg(test)]
#[path = "double_battle/tests/rollout.rs"]
mod tests331;


#[cfg(test)]
#[path = "double_battle/tests/bide.rs"]
mod tests333;



#[cfg(test)]
#[path = "double_battle/tests/copy_moves.rs"]
mod tests354;


/// M1077 — the second batch of held items, doubles side: BERRY_JUICE's
/// `HOLD_EFFECT_RESTORE_HP` param 20 (battle_util.c:2562-2572), SEA_INCENSE's
/// `HOLD_EFFECT_WATER_POWER` param 5 (pokemon.c:1461-1480 + :2450-2461) and
/// AMULET_COIN's `HOLD_EFFECT_DOUBLE_PRIZE`
/// (`gBattleStruct->moneyMultiplier`, battle_util.c:2535-2537).
#[cfg(test)]
#[path = "double_battle/tests/held_berries.rs"]
mod tests1077;


/// M515 — doubles fidelity pass: the MOVE_TARGET_* damage/target rules
/// (pokemon.c:2552-2554/2603-2605, battle_script_commands.c:8532-8542,
/// 6307-6330), FOLLOW_ME and LIGHTNING_ROD redirection
/// (battle_main.c:4026-4115), MOVE_TARGET_RANDOM's coin roll and
/// TEETER_DANCE's all-battler loop.
#[cfg(test)]
#[path = "double_battle/tests/strike_modifiers.rs"]
mod tests515;


/// M516 — the doubles status-move batch: PROTECT/DETECT/ENDURE, the two
/// screens (with their double-battle grade), SAFEGUARD, MIST, HEAL_BELL /
/// AROMATHERAPY, SUBSTITUTE and the effect-driven status family
/// (WILL_O_WISP / SING / GLARE / …), plus the effect-id self boosts and
/// HAZE. Each test fails against the pre-M516 build, where all of these
/// were no-ops in doubles.
#[cfg(test)]
#[path = "double_battle/tests/contact_and_weather.rs"]
mod tests516;


/// M526 — the doubles move-end hook (ABILITYEFFECT_MOVE_END_OTHER) and the
/// status moves that needed it (ROAR / ATTRACT landings, SPIKES, screens'
/// cousins, …). Every test fails against the pre-M526 build.
#[cfg(test)]
#[path = "double_battle/tests/contact_abilities.rs"]
mod tests526;


/// M526 — the status-move batch that hangs off the new move-end hook:
/// MUD/WATER SPORT, SPIKES, ROAR/WHIRLWIND (+INGRAIN as its landing spot),
/// LEECH_SEED, WISH, YAWN and the MOONLIGHT/SYNTHESIS family.
#[cfg(test)]
#[path = "double_battle/tests/target_and_status_effects.rs"]
mod tests526b;


/// M526 — the tail of the status list: PSYCH_UP, FLATTER, MEMENTO,
/// FORESIGHT/ODOR_SLEUTH, ROLE_PLAY, SPITE, TELEPORT.
#[cfg(test)]
#[path = "double_battle/tests/psych_up.rs"]
mod tests526c;


/// M527 — the hook's other half (SYNCHRONIZE / TRUANT / SHED_SKIN) and the
/// two hit-time held items (KING'S ROCK, SHELL BELL).
#[cfg(test)]
#[path = "double_battle/tests/party_status.rs"]
mod tests527;


/// M527 — FORESIGHT's type half and TOXIC's growing counter.
#[cfg(test)]
#[path = "double_battle/tests/forced_switch.rs"]
mod tests527b;


/// M527 — the tail of the status list: NIGHTMARE / CURSE / GRUDGE /
/// DESTINY_BOND, the locks (LOCK_ON, MEAN_LOOK), the swap pair (TRICK,
/// BATON_PASS), the self-cost moves (BELLY_DRUM, PAIN_SPLIT), STOCKPILE's
/// family and the echo moves (CONVERSION, MIRROR_MOVE).
#[cfg(test)]
#[path = "double_battle/tests/delayed_effects.rs"]
mod tests527c;


/// M527 — the last handful: PERISH_SONG, REFRESH, TICKLE, SKILL_SWAP,
/// RECYCLE.
#[cfg(test)]
#[path = "double_battle/tests/baton_pass.rs"]
mod tests527d;


/// M535: the doubles screen's layout — the four healthboxes' own slots, both
/// sides' party trays and the four battlers' anchors, each pinned against the
/// ROM's own coordinates (see docs/regression-m535/notes.md for the table and
/// the line numbers). The tests render real frames: they assert on the pixels
/// the screen puts down, so an implementation that stops drawing an element —
/// or moves it back to the single battle's slots — fails.
#[cfg(test)]
#[path = "double_battle/tests/intro_and_sendout.rs"]
mod tests535;



#[cfg(test)]
#[path = "double_battle/tests/sendout_rendering.rs"]
mod tests537;


#[cfg(test)]
#[path = "double_battle/tests/partner_layout.rs"]
mod tests540;


#[cfg(test)]
#[path = "double_battle/tests/switch_trays.rs"]
mod tests543;


#[cfg(test)]
#[path = "double_battle/tests/healthbox_animation.rs"]
mod tests544;


#[cfg(test)]
#[path = "double_battle/tests/bag.rs"]
mod tests545;


#[cfg(test)]
#[path = "double_battle/tests/experience.rs"]
mod tests546;


#[cfg(test)]
#[path = "double_battle/tests/held_and_trainer_items.rs"]
mod tests557;


#[cfg(test)]
#[path = "double_battle/tests/experience_order.rs"]
mod tests558;


/// M569 — the doubles' end-turn order, the same two ROM tables the singles
/// engine now runs (battle_util.c:451-463 / :722-741). The doubles resolves
/// four actions a turn, so the strike order is visible here in a way the
/// singles can only show with two.
#[cfg(test)]
#[path = "double_battle/tests/secondary_effects.rs"]
mod tests569;


/// M570 — the "call another move" family in the doubles engine:
/// METRONOME / MIMIC / SKETCH / SLEEP_TALK / ASSIST. Each one hands the called
/// move back to the normal pipeline (`execute_action_inner`), so the effects
/// ride the same branches every other move does.
#[cfg(test)]
#[path = "double_battle/tests/called_moves.rs"]
mod tests570;


/// M581 — the doubles half of the end-turn work: the ITEMS1 / ITEMS2 split
/// and ENDTURN_ORDER's fresh tie coin.
#[cfg(test)]
#[path = "double_battle/tests/end_turn_status.rs"]
mod tests581;


/// M1076 — the doubles completion pass: the six item arms the singles engine
/// already had (FOCUS_BAND, QUICK_CLAW, CHOICE_BAND's lock, LEPPA, the sleep
/// berries' NIGHTMARE clear, WEATHER_BALL) plus the first batch of held items
/// the port never modelled (WHITE_HERB, MENTAL_HERB, the flavor berries, the
/// pinch stat berries, LANSAT, STARF).
#[cfg(test)]
#[path = "double_battle/tests/held_medicine.rs"]
mod tests1076;


#[cfg(test)]
#[path = "double_battle/tests/switch_ability_tests.rs"]
mod switch_ability_tests;


#[cfg(test)]
#[path = "double_battle/tests/obedience_tests.rs"]
mod obedience_tests;


#[cfg(test)]
#[path = "double_battle/tests/replacement_flow.rs"]
mod tests_deferred_double_faints;


#[cfg(test)]
#[path = "double_battle/tests/tests_native_double_order.rs"]
mod tests_native_double_order;


#[cfg(test)]
#[path = "double_battle/tests/tests_double_medicine_confusion.rs"]
mod tests_double_medicine_confusion;


#[cfg(test)]
#[path = "double_battle/tests/initial_entry_order_tests.rs"]
mod initial_entry_order_tests;


#[cfg(test)]
#[path = "double_battle/tests/status_hp_label_tests.rs"]
mod status_hp_label_tests;


#[cfg(test)]
#[path = "double_battle/tests/double_hp_text_tests.rs"]
mod double_hp_text_tests;


#[cfg(test)]
#[path = "double_battle/tests/double_hp_numeric_live_tests.rs"]
mod double_hp_numeric_live_tests;


#[cfg(test)]
#[path = "double_battle/tests/held_alias_runtime_tests.rs"]
mod held_alias_runtime_tests;


#[cfg(test)]
#[path = "double_battle/snatch_tests.rs"]
mod snatch_native_tests;

#[cfg(test)]
#[path = "double_battle/magic_coat_target_tests.rs"]
mod magic_coat_target_native_tests;

#[cfg(test)]
#[path = "double_battle/magic_coat_spread_tests.rs"]
mod magic_coat_spread_native_tests;

#[cfg(test)]
#[path = "double_battle/interception_setup_tests.rs"]
mod interception_setup_native_tests;

#[cfg(test)]
#[path = "double_battle/encore_execution_tests.rs"]
mod encore_execution_native_tests;

#[cfg(test)]
#[path = "double_battle/native_action_followups_tests.rs"]
mod native_action_followups_tests;

#[cfg(test)]
#[path = "double_battle/animation_damage_tests.rs"]
mod animation_damage_tests;

#[cfg(test)]
#[path = "double_battle/tests/owned_trigger_runtime_tests.rs"]
mod owned_trigger_runtime_tests;
