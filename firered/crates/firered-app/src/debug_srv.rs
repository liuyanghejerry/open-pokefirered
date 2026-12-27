//! TCP debug server (M356) — the live counterpart of the scripted replay
//! protocol in [`crate::debug_proto`].
//!
//! Modeled on open-pokered's harness: a JSON-line TCP server drives the
//! running game closed-loop, so an external Python driver can branch on
//! observed state (BFS navigation, dialogue text capture, save/reload
//! cycles) instead of replaying a fixed input script. The wire format and
//! the generic command set come from `dotzuki_app::debug_server`
//! (`CoreDebugCommand`); this module adds the game-side commands and the
//! synchronous stepping primitives (`wait_until`, `skip_dialogue`) that
//! collapse the driver's poll loops into single round trips.
//!
//! Headless mode is command-driven only: no frame advances without a
//! driver command (`step_frames` / `wait_until` / `skip_dialogue`), so a
//! scenario's RNG and animation timeline are fully determined by the
//! command sequence — idle TCP time cannot drift the game state.

use crate::game::FireRedGame;
use dotzuki_app::debug_server::{CoreDebugCommand, DebugResponse, DebugServer};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::{GbButton, InputState};

#[cfg(test)]
#[path = "tests/debug_srv_input_platform_debug_srv_tests.rs"]
mod input_platform_debug_srv_tests;
use dotzuki_renderer::window::GameLoop;
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};
use serde::Deserialize;
use serde_json::json;

/// FireRed-side debug commands — the game's extension of the generic JRPG
/// set ([`CoreDebugCommand`]).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum GameDebugCommand {
    /// Configure bounded history of the real object-script executor.
    ScriptTrace { enabled: bool, #[serde(default)] watch: Vec<String> },
    GetScriptTrace,
    ScriptBreakpoints { points: Vec<(String, String, usize)> },
    ScriptControl { action: String },
    /// Queue all these buttons for one callback, then one release callback.
    /// Unlike press_sequence, these inputs occur simultaneously.
    PressFrame { buttons: Vec<String> },
    /// Deliver this complete held-button set to exactly one production
    /// callback, without an implicit release. Empty buttons releases all.
    /// Previous input comes from the last actual ReadKeys callback. Pending
    /// legacy taps/releases must finish before this command can be used.
    InputFrame { buttons: Vec<String> },
    /// Step frames until a named condition holds (checked after every
    /// frame), or `max_frames` elapse. One round trip replaces the
    /// driver's poll-every-N-frames loop; queued press inputs are
    /// consumed one per stepped frame.
    ///
    /// Conditions: `control_ready`, `dialogue_open`, `dialogue_closed`,
    /// `battle`, `not_battle`, `intro_done`, `shop_open`, `menu_open`,
    /// `pc_open`, `warp_idle`, plus `screen=<mode>` (compared against the
    /// debug-state `mode` label).
    WaitUntil { condition: String, max_frames: u32 },
    /// Advance the active dialogue box to completion with alternating
    /// release/press A frames (edge-triggered, like a player tapping A
    /// through every page). No-op when no dialogue is showing; queued
    /// press inputs are dropped first.
    SkipDialogue,
    /// Render the current screen to a PNG without advancing the game.
    CaptureFrame { path: String },
    /// Per-tile walkability grid of the current map (BFS navigation
    /// source; see `FireRedGame::debug_map_snapshot`).
    GetMap,
    /// Native copyable-movement component for all sixteen physical slots.
    GetCopyableMovements,
    /// Actual sprite pauses and retained native ObjectEvent pause backups.
    GetObjectAnimationPauses,
    /// Persistent landing switches and live impact sprites (read only).
    GetJumpLandingState,
    /// Offscreen owner bits and live sprite clipping component (read only).
    GetObjectVisibility,
    /// Owned native ground flags and cached behaviors (read only).
    GetObjectGround,
    /// Read selected Quest Log components for all 16 physical slots.
    /// Unknown legacy slots are returned as null, never inferred from NPCs.
    GetQuestLogObjects,
    GetObjectAnimationControl,
    GetObjectCoordinates,
    /// Add a party member (last four level-up moves at `level` when
    /// `moves` is omitted). `ivs` (all six, or omitted for zeros) pins the
    /// mon's IVs — and, through `Mon::personality_from`, its nature, ability
    /// slot and gender; the frame oracle uses that to make our side's
    /// observable state match the ROM savestate's.
    GivePokemon {
        species: String,
        level: u8,
        #[serde(default)]
        moves: Option<Vec<String>>,
        #[serde(default)]
        ivs: Option<Vec<u8>>,
        #[serde(default)]
        ot_name: Option<String>,
        #[serde(default)]
        ot_female: Option<bool>,
        #[serde(default)]
        met_place: Option<String>,
        #[serde(default)]
        met_location: Option<u8>,
        #[serde(default)]
        met_level: Option<u8>,
        #[serde(default)]
        met_game: Option<u8>,
        #[serde(default)]
        ot_id: Option<u32>,
        #[serde(default)]
        personality: Option<u32>,
        #[serde(default)]
        pokeball: Option<u8>,
        #[serde(default)]
        markings: Option<u8>,
        #[serde(default)]
        champion_ribbon: Option<bool>,
        #[serde(default)]
        ribbons: Option<firered_data::pokedex::MonRibbons>,
        #[serde(default)]
        modern_fateful_encounter: Option<bool>,
        /// The mon's experience (BufferMonSkills' "EXP. POINTS"): defaults to
        /// the level's own band start.
        #[serde(default)]
        exp: Option<u32>,
        /// M868: hand the mon out hurt (the item scene's fixture — the lab
        /// battle never hurts CHARMANDER, so a healing item would have
        /// nothing to heal). `None` = full HP.
        #[serde(default)]
        hp: Option<u16>,
        #[serde(default)]
        status: Option<firered_data::battle::StatusCondition>,
        #[serde(default)]
        friendship: Option<u8>,
        #[serde(default)]
        held_item: Option<String>,
        /// Mint an unhatched EGG (`MON_DATA_IS_EGG`) instead of a live mon:
        /// the summary shows its own page and it hatches after
        /// `MON_DATA_EGG_CYCLE_COUNTER` steps. `cycles_left` seeds that
        /// counter (the species' eggCycles by default).
        #[serde(default)]
        egg: Option<bool>,
        #[serde(default)]
        egg_cycles_left: Option<u16>,
    },
    /// Put a freshly minted mon into a storage box slot (the storage
    /// screen's own fixture, M887 — see `FireRedGame::debug_box_mon`).  It
    /// mints the mon with `give_pokemon`'s rules and moves it out of the
    /// party, so the party is left as it was.
    BoxMon {
        #[serde(default, rename = "box")]
        box_id: Option<usize>,
        #[serde(default)]
        pos: Option<usize>,
        species: String,
        level: u8,
    },
    /// Full-restore every party member (Poké Center semantics).
    HealParty,
    /// Empty the party (the visual oracle's scene isolation: a scene that
    /// hands out mons must not leak them into the next one).
    ResetParty,
    /// Drop the credits roll (a champion win starts it — SetWarpsToRollCredits
    /// — and the scenario harness needs to stand in the Hall of Fame room
    /// instead of watching the roll).
    SkipCredits,
    /// Start the new-game intro cut-scene (controls guide → Pikachu pages
    /// → Oak speech → naming) from the fresh overworld.
    #[serde(rename = "newgame")]
    NewGame,
    /// Overwrite the wallet (scenario setup only).
    /// Pin a script variable (a documented fixture, the same way `warp` /
    /// `give_item` / `set_money` are): the map scripts that branch on
    /// `VAR_MAP_SCENE_*` can be put in the state a case means to exercise —
    /// e.g. the Viridian Mart's parcel scene (M717).
    SetVar { name: String, value: u16 },
    SetMoney { amount: u32 },
    /// Overwrite the Game Corner coin balance (the prize counters' own setup).
    SetCoins { amount: u32 },
    /// Overwrite the Pokédex's seen/caught lists (scenario setup only): the
    /// dex screens' fixtures — the port-side twin of the ROM driver's
    /// `set_dex`, which writes the flag and the four seen/caught bit arrays.
    SetDex {
        seen: Vec<String>,
        caught: Vec<String>,
    },
    /// Overwrite the TRAINER CARD's own numbers (scenario setup only): the id
    /// the card prints as `IDNo.` and the play clock it prints as `TIME`
    /// (`play_frames` is the port's free-running frame counter). The card
    /// scene's ROM savestate carries 11291 and 0:01, and a driver aligning
    /// the two frames has to stand in for them.
    SetTrainerCard { trainer_id: u32, play_frames: u64 },
    /// Overwrite the player's or the rival's name (scenario setup only). The
    /// rival's name is not just cosmetics: the battle greeting prints it in
    /// place of the roster's `.trainerName` for the rival classes
    /// (battle_message.c:2074), so a driver aligning our frame with a ROM
    /// savestate has to set the same name that savestate carries.
    SetName { who: String, value: String },
    /// Mark a trainer as already beaten (scenario setup only): the endgame
    /// gates read `defeated_trainers`, so a driver needs a way to stand in
    /// for the seven badges the Viridian Gym door asks for.
    DefeatTrainer { trainer_id: String },
    /// Tick the Day-Care step counter `count` times without walking
    /// (harness only): an egg's 255-step cadence takes minutes of tile
    /// stepping otherwise, and the egg-hatch cutscene needs to be reachable
    /// from a scripted run (docs/regression-m477).
    DaycareStep { count: u32 },
    /// Pin `gDynamicBasePower` for the battle's next strike (M892's scene
    /// fixture).  The ROM picks MAGNITUDE's bucket from its own RNG stream —
    /// `Cmd_magnitudedamagecalculation`'s `Random() % 100` — which the port's
    /// independent stream cannot be made to follow, so a driver that wants to
    /// compare the two frames asks the battle for the same bucket the ROM's
    /// drive rolled.  The value is taken (and cleared) by the first strike
    /// whose move has a dynamic power; 0 leaves the roll alone.
    #[serde(rename = "force_move_power")]
    ForceMovePower { power: u16 },
    /// Configure battle-side move-animation sweep fixtures (enemy reserve mon
    /// for Whirlwind/Roar, enemy Special move for Mirror Coat, or the pinned
    /// Route 1 wild foe for Teleport).
    SetBattleFixture {
        #[serde(default)]
        enemy_reserve: bool,
        #[serde(default)]
        enemy_move: Option<String>,
        #[serde(default)]
        wild_route1: bool,
        #[serde(default)]
        ghost_user: bool,
    },
    /// Configure local Cable Link / GBA Wireless Adapter hub directory and slot.
    ConfigureLink {
        #[serde(default)]
        hub_dir: Option<String>,
        #[serde(default)]
        wireless_adapter: bool,
        #[serde(default)]
        player_slot: Option<u8>,
        #[serde(default)]
        game_version: Option<u8>,
    },
    /// Pin the overworld/encounter LCG state without advancing any frame clock.
    SetRng { seed: u32 },
    /// Scan/validate an E-Reader Trainer Tower floor set (`CEReaderTool_SaveTrainerTower`
    /// + `ValidateTrainerTowerData`), load raw bytes directly (`raw_unvalidated`), or clear.
    #[serde(rename = "load_ereader_tower")]
    LoadEReaderTower {
        #[serde(default)]
        hex: Option<String>,
        #[serde(default)]
        bytes: Option<Vec<u8>>,
        #[serde(default)]
        raw_unvalidated: bool,
        #[serde(default)]
        clear: bool,
    },
}

/// Commands accepted on the wire: the engine core set first, then the
/// game extension (untagged so the format stays `{"cmd": ...}` either way).
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum DebugCommand {
    Core(CoreDebugCommand),
    Game(GameDebugCommand),
}

impl FireRedGame {
    /// Read-only transport diagnostics. Keep the base game snapshot schema
    /// stable while exposing the actual SourceKeys channels to debug clients.
    fn debug_input_platform_state(&self) -> serde_json::Value {
        let mut state = self.debug_server_state();
        let keys = crate::game::input_keys_snapshot();
        state["button_mode"] = json!(self.button_mode);
        state["help"] = self.help.debug_state();
        state["play_frames"] = json!(self.play_frames);
        let owner = self.debug_help_owner();
        state["help_seen_intro_flag"] = owner["seen_intro_flag"].clone();
        state["help_owner_key"] = owner["key"].clone();
        state["help_save_owner"] = owner;
        state["help_audio"] = json!({
            "bgm_volume": self.sfx.bgm_volume(),
            "tasks_suspended": self.sfx.tasks_suspended(),
            "volume_reduction_disabled": self.sfx.help_volume_reduction_disabled(),
        });
        state["input_keys"] = json!({
            "held_raw": keys.held_raw, "new_raw": keys.new_raw,
            "held": keys.held, "new_keys": keys.new_keys,
            "repeated": keys.repeated, "counter": keys.counter,
            "start_delay": keys.start_delay, "continue_delay": keys.continue_delay,
            "watched_mask": keys.watched_mask, "watched_pressed": keys.watched_pressed,
        });
        state["option_menu"] = json!(self.menu.as_ref()
            .filter(|menu| menu.state == crate::battle::MenuState::Option)
            .map(|menu| json!({
                "row": menu.option_row(), "button_mode": menu.button_mode,
                "close_state": menu.option_close_state(),
            })));
        state["link"] = self.link.debug_state();
        state["ereader_tower"] = json!(self
            .ereader_trainer_tower
            .as_ref()
            .map(|ert| {
                let valid = ert.validate();
                json!({
                    "present": true,
                    "valid": valid,
                    "active_num_floors": if valid { usize::from(ert.num_floors()) } else { 8 },
                    "raw_num_floors": ert.num_floors(),
                    "id": ert.id(),
                    "prize": ert.prize_item(),
                    "tower_unk9": self.tower_unk9,
                })
            })
            .unwrap_or_else(|| {
                json!({
                    "present": false,
                    "valid": false,
                    "active_num_floors": 8,
                    "raw_num_floors": 0,
                    "id": 0,
                    "prize": serde_json::Value::Null,
                    "tower_unk9": self.tower_unk9,
                })
            }));
        state["game_version"] = json!(self.link.game_version);
        state["can_link_with_rs"] = json!(self.flags.get("FLAG_SYS_CAN_LINK_WITH_RS") == Some(true));
        state["happiness_step_counter"] = json!(self.vars.get("VAR_HAPPINESS_STEP_COUNTER"));
        state["renewable_item_steps"] = json!(self.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER"));
        state["party_detail"] = json!(self.party.iter().map(|m| {
            let nature_name = firered_data::growth::NATURE_NAMES[(m.nature as usize) % 25];
            json!({
                "sp": m.species,
                "lv": m.level,
                "hp": m.hp,
                "max_hp": m.max_hp,
                "atk": m.attack,
                "def": m.defense,
                "spe": m.speed,
                "spa": m.sp_atk,
                "spd": m.sp_def,
                "personality": m.personality,
                "nature": m.nature,
                "nature_name": nature_name,
                "ability": m.ability,
                "female": m.female,
                "ivs": m.ivs,
                "evs": m.evs,
                "friendship": m.friendship,
                "pokeball": m.pokeball,
                "markings": m.markings,
                "champion_ribbon": m.champion_ribbon,
                "ribbons": m.ribbons,
                "modern_fateful_encounter": m.modern_fateful_encounter,
                "met_game": m.met_game,
                "met_location": m.met_location,
                "met_place": m.met_place,
                "met_level": m.met_level,
                "ot_name": m.ot_name,
                "ot_id": m.ot_id,
                "ot_female": m.ot_female,
                "traded": m.traded,
                "is_egg": m.is_egg,
            })
        }).collect::<Vec<_>>());
        state["summary_memo"] = json!(self.menu.as_ref().and_then(|menu| {
            if menu.state != crate::battle::MenuState::Summary {
                return None;
            }
            let mon = self.party.get(menu.party_cursor)?;
            let page_text = menu.summary_text(Some(mon), &self.player_name, self.trainer_id);
            let memo = page_text.trainer_memo?;
            let text = memo.plain_text(&page_text.nature);
            Some(json!({
                "kind": format!("{:?}", memo.kind),
                "level": memo.level,
                "place": memo.place,
                "nature": page_text.nature,
                "text": text,
            }))
        }));
        if let Some(d) = &self.double_battle {
            state["dbattle_speeds"] = json!([
                d.eff_speed(crate::double_battle::Side::Player, 0),
                d.eff_speed(crate::double_battle::Side::Player, 1),
                d.eff_speed(crate::double_battle::Side::Enemy, 0),
                d.eff_speed(crate::double_battle::Side::Enemy, 1),
            ]);
        }
        state
    }

    /// Consume the debug input queue for one stepped frame. Buttons
    /// alternate with release frames: press, release, press, release —
    /// so each queued button group presents its own rising edge (edge-triggered
    /// menus and the name-entry keyboard don't read a doubled press as a
    /// hold).
    fn debug_frame_input(&mut self) -> InputState {
        let mut input = InputState::new();
        input.begin_frame();
        self.debug_harness.last_input = 0;
        if self.debug_harness.pressing {
            // release frame first; the queued button waits one frame
            self.debug_harness.pressing = false;
            return input;
        }
        if !self.debug_harness.inputs.is_empty() {
            for b in self.debug_harness.inputs.remove(0) {
                input.press(b);
                self.debug_harness.last_input |= b.bit_mask();
            }
            self.debug_harness.pressing = true;
        }
        input
    }

    /// Advance exactly `n` frames, consuming queued press inputs; a
    /// pending release frame is flushed at the end.
    fn debug_step(&mut self, n: u32) {
        for _ in 0..n {
            let input = self.debug_frame_input();
            self.update(&input);
        }
        while self.debug_harness.pressing {
            let input = self.debug_frame_input();
            self.update(&input);
        }
    }

    /// Whether `condition` is a known `wait_until` predicate (unknown
    /// names are rejected up front so a typo can't silently burn the
    /// whole frame budget).
    fn debug_condition_known(condition: &str) -> bool {
        matches!(
            condition,
            "control_ready"
                | "script_idle"
                | "dialogue_open"
                | "dialogue_closed"
                | "battle"
                | "not_battle"
                | "intro_done"
                | "shop_open"
                | "menu_open"
                | "pc_open"
                | "whiteout_done"
                | "warp_idle"
        ) || condition.starts_with("screen=")
    }

    fn debug_condition_met(&self, condition: &str) -> bool {
        let state = self.debug_state();
        let mode = state["mode"].as_str().unwrap_or("");
        match condition {
            "control_ready" | "warp_idle" => mode == "overworld",
            // The field's own scripts (`lock`/`lockall` and the map's OnFrame
            // scenes): a driver that wants the world to itself waits here.
            "script_idle" => mode == "overworld" && !state["script"].as_bool().unwrap_or(false),
            "dialogue_open" => mode == "dialog",
            "dialogue_closed" => mode != "dialog",
            "battle" => mode == "battle" || mode == "dbattle",
            "not_battle" => !matches!(mode, "battle" | "dbattle" | "encounter" | "sight" | "trainer_intro"),
            "intro_done" => !matches!(mode, "intro" | "name"),
            "shop_open" => mode == "shop",
            "menu_open" => mode == "menu",
            "pc_open" => mode == "pc",
            // The whiteout wake-up message (M705): `Task_RushInjuredPokemonTo-
            // Center` holds the field until the text is through, so a driver
            // that was walking when the party wiped waits here.
            "whiteout_done" => state.get("whiteout").is_none() || state["whiteout"].is_null(),
            other => other.strip_prefix("screen=") == Some(mode),
        }
    }

    /// Handle one parsed debug command against the live game.
    pub fn handle_debug_command(&mut self, cmd: DebugCommand) -> DebugResponse {
        match cmd {
            DebugCommand::Game(GameDebugCommand::ScriptTrace { enabled, watch }) => {
                self.configure_script_trace(enabled, watch);
                DebugResponse::ok_with_data(self.script_trace_snapshot())
            }
            DebugCommand::Game(GameDebugCommand::GetScriptTrace) =>
                DebugResponse::ok_with_data(self.script_trace_snapshot()),
            DebugCommand::Game(GameDebugCommand::ScriptBreakpoints { points }) => {
                match self.configure_script_breakpoints(points) {
                    Ok(()) => DebugResponse::ok_with_data(self.script_trace_snapshot()),
                    Err(e) => DebugResponse::err(e),
                }
            }
            DebugCommand::Game(GameDebugCommand::ScriptControl { action }) => {
                match self.control_script_debugger(&action) {
                    Ok(()) => DebugResponse::ok_with_data(self.script_trace_snapshot()),
                    Err(e) => DebugResponse::err(e),
                }
            }
            DebugCommand::Core(CoreDebugCommand::GetState) => {
                DebugResponse::ok_with_data(self.debug_input_platform_state())
            }
            DebugCommand::Core(CoreDebugCommand::GetPosition) => {
                DebugResponse::ok_with_data(self.debug_position())
            }
            DebugCommand::Core(CoreDebugCommand::GetBag) => DebugResponse::ok_with_data(json!(
                self.bag
                    .slots
                    .iter()
                    .map(|(n, c)| json!({ "item": n, "qty": c }))
                    .collect::<Vec<_>>()
            )),
            DebugCommand::Core(CoreDebugCommand::GetFlags) => DebugResponse::ok_with_data(json!({
                "flags": self.story_flags,
                "picked": self.picked_items,
                "defeated_trainers": self.defeated_trainers,
            })),
            DebugCommand::Core(CoreDebugCommand::GetNpcs) => {
                DebugResponse::ok_with_data(self.debug_npc_snapshot())
            }
            DebugCommand::Game(GameDebugCommand::GetCopyableMovements) => {
                DebugResponse::ok_with_data(self.debug_copyable_movements())
            }
            DebugCommand::Game(GameDebugCommand::GetObjectAnimationPauses) => {
                DebugResponse::ok_with_data(self.debug_object_animation_pauses())
            }
            DebugCommand::Game(GameDebugCommand::GetJumpLandingState) => {
                DebugResponse::ok_with_data(self.debug_jump_landing_state())
            }
            DebugCommand::Game(GameDebugCommand::GetObjectVisibility) => {
                DebugResponse::ok_with_data(self.debug_object_visibility())
            }
            DebugCommand::Game(GameDebugCommand::GetObjectGround) => {
                DebugResponse::ok_with_data(self.debug_object_ground())
            }
            DebugCommand::Game(GameDebugCommand::GetQuestLogObjects) => {
                DebugResponse::ok_with_data(self.debug_quest_log_objects())
            }
            DebugCommand::Game(GameDebugCommand::GetObjectAnimationControl) => {
                DebugResponse::ok_with_data(self.debug_object_animation_control())
            }
            DebugCommand::Game(GameDebugCommand::GetObjectCoordinates) => {
                DebugResponse::ok_with_data(self.debug_object_coordinates())
            }
            DebugCommand::Game(GameDebugCommand::GetMap) => {
                DebugResponse::ok_with_data(self.debug_map_snapshot())
            }
            DebugCommand::Core(CoreDebugCommand::Warp { map, x, y }) => {
                match self.debug_warp_to(&map, x as i32, y as i32) {
                    Ok(()) => DebugResponse::ok_with_data(self.debug_input_platform_state()),
                    Err(e) => DebugResponse::err(e),
                }
            }
            DebugCommand::Core(CoreDebugCommand::Press { button }) => {
                match parse_button(&button) {
                    Some(b) => {
                        self.debug_harness.inputs.push(vec![b]);
                        DebugResponse::ok()
                    }
                    None => DebugResponse::err(format!("unknown button '{button}'")),
                }
            }
            DebugCommand::Core(CoreDebugCommand::PressSequence { buttons }) => {
                let mut parsed = Vec::with_capacity(buttons.len());
                for b in &buttons {
                    match parse_button(b) {
                        Some(b) => parsed.push(vec![b]),
                        None => return DebugResponse::err(format!("unknown button '{b}'")),
                    }
                }
                self.debug_harness.inputs.extend(parsed);
                DebugResponse::ok()
            }
            DebugCommand::Game(GameDebugCommand::PressFrame { buttons }) => {
                if buttons.is_empty() {
                    return DebugResponse::err("press_frame requires at least one button".to_string());
                }
                let mut parsed = Vec::with_capacity(buttons.len());
                for button in buttons {
                    match parse_button(&button) {
                        Some(b) => parsed.push(b),
                        None => return DebugResponse::err(format!("unknown button '{button}'")),
                    }
                }
                self.debug_harness.inputs.push(parsed);
                DebugResponse::ok()
            }
            DebugCommand::Game(GameDebugCommand::InputFrame { buttons }) => {
                let mut current = 0u16;
                for button in buttons {
                    match parse_button(&button) {
                        Some(b) => current |= b.bit_mask(),
                        None => return DebugResponse::err(format!("unknown button '{button}'")),
                    }
                }
                if !self.debug_harness.inputs.is_empty() || self.debug_harness.pressing {
                    return DebugResponse::err(
                        "input_frame requires completed queued taps and their release callbacks"
                            .to_string(),
                    );
                }
                let previous = crate::game::current_raw_keys();
                let mut input = InputState::new();
                input.set_from_bitmask(previous);
                input.begin_frame();
                input.set_from_bitmask(current);
                self.debug_harness.last_input = current;
                self.update(&input);
                DebugResponse::ok_with_data(json!({
                    "stepped": 1,
                    "input": {
                        "previous": previous,
                        "current": current,
                        "new": current & !previous,
                        "released": previous & !current,
                    },
                    "state": self.debug_input_platform_state(),
                }))
            }
            DebugCommand::Core(CoreDebugCommand::StepFrames { count }) => {
                self.debug_step(count);
                DebugResponse::ok_with_data(json!({
                    "stepped": count,
                    "state": self.debug_input_platform_state(),
                }))
            }
            // Command-driven headless mode: there is no real-time loop,
            // so RunFrames steps synchronously like StepFrames.
            DebugCommand::Core(CoreDebugCommand::RunFrames { count }) => {
                self.debug_step(count);
                DebugResponse::ok()
            }
            DebugCommand::Core(CoreDebugCommand::Save) => match self.debug_harness.save_path.clone() {
                Some(path) => match self.save_to_file(&path) {
                    Ok(()) => DebugResponse::ok_with_data(json!({ "saved": path })),
                    Err(e) => DebugResponse::err(format!("save failed: {e}")),
                },
                None => DebugResponse::err("no --save path configured".to_string()),
            },
            DebugCommand::Core(CoreDebugCommand::SetFlag { name, value }) => {
                // The flag layer's own pair (M567), so a `FLAG_*` name lands in
                // the numeric store the object-visibility rule reads.
                self.set_flag_value(&name, value);
                DebugResponse::ok()
            }
            DebugCommand::Core(CoreDebugCommand::GiveItem { item, qty }) => {
                let qty = qty.clamp(0, u8::MAX as u32) as u8;
                if qty == 0 {
                    return DebugResponse::err("qty must be positive".to_string());
                }
                self.bag.add(&item, qty as u16);
                DebugResponse::ok_with_data(json!({ "bag": self.bag.slots }))
            }
            DebugCommand::Game(GameDebugCommand::WaitUntil { condition, max_frames }) => {
                if !Self::debug_condition_known(&condition) {
                    return DebugResponse::err(format!(
                        "unknown condition '{condition}' (see wait_until docs in debug_srv.rs)"
                    ));
                }
                let mut stepped: u32 = 0;
                while stepped < max_frames && !self.debug_condition_met(&condition) {
                    let input = self.debug_frame_input();
                    self.update(&input);
                    stepped += 1;
                }
                let reached = self.debug_condition_met(&condition);
                DebugResponse::ok_with_data(json!({
                    "condition": condition,
                    "reached": reached,
                    "stepped": stepped,
                    "state": self.debug_input_platform_state(),
                }))
            }
            DebugCommand::Game(GameDebugCommand::SkipDialogue) => {
                // Alternating release/press frames: the dialogue advance is
                // edge-triggered (a_just_pressed), so consecutive press
                // frames would read as a hold and never turn the page.
                self.debug_harness.inputs.clear();
                self.debug_harness.pressing = false;
                let mut stepped: u32 = 0;
                const MAX_SKIP_FRAMES: u32 = 1800;
                let mut release = true;
                while self.debug_dialogue_open() && stepped < MAX_SKIP_FRAMES {
                    let mut input = InputState::new();
                    input.begin_frame();
                    if !release {
                        input.press(GbButton::A);
                    }
                    self.update(&input);
                    stepped += 1;
                    release = !release;
                }
                DebugResponse::ok_with_data(json!({
                    "stepped": stepped,
                    "dialogue_closed": !self.debug_dialogue_open(),
                    "state": self.debug_input_platform_state(),
                }))
            }
            DebugCommand::Game(GameDebugCommand::CaptureFrame { path }) => {
                let mut fb = FrameBuffer::new(
                    RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
                    Rgba::BLACK,
                );
                self.draw(&mut fb);
                match fb.save_png(std::path::Path::new(&path)) {
                    Ok(()) => DebugResponse::ok_with_data(json!({ "path": path })),
                    Err(e) => DebugResponse::err(format!("capture failed: {e}")),
                }
            }
            DebugCommand::Game(GameDebugCommand::GivePokemon {
                species,
                level,
                moves,
                ivs,
                ot_name,
                ot_female,
                met_place,
                met_location,
                met_level,
                met_game,
                ot_id,
                personality,
                pokeball,
                markings,
                champion_ribbon,
                ribbons,
                modern_fateful_encounter,
                exp,
                egg,
                egg_cycles_left,
                hp,
                status,
                friendship,
                held_item,
            }) => {
                let meta = firered_data::pokedex::MonMeta {
                    ot_name,
                    ot_female,
                    met_place,
                    met_location,
                    met_level,
                    met_game,
                    ot_id,
                    personality,
                    pokeball,
                    markings,
                    champion_ribbon,
                    ribbons,
                    modern_fateful_encounter,
                    exp,
                    egg: egg.unwrap_or(false),
                    egg_cycles_left,
                    hp,
                    status,
                    friendship,
                    held_item,
                };
                match self.debug_give_pokemon(&species, level, moves, ivs, meta) {
                    Ok(()) => DebugResponse::ok_with_data(self.debug_input_platform_state()),
                    Err(e) => DebugResponse::err(e),
                }
            }
            DebugCommand::Game(GameDebugCommand::BoxMon {
                box_id,
                pos,
                species,
                level,
            }) => {
                match self.debug_box_mon(
                    box_id.unwrap_or(0),
                    pos.unwrap_or(0),
                    &species,
                    level,
                ) {
                    Ok(()) => DebugResponse::ok_with_data(self.debug_input_platform_state()),
                    Err(e) => DebugResponse::err(e),
                }
            }
            DebugCommand::Game(GameDebugCommand::HealParty) => {
                self.debug_heal_party();
                DebugResponse::ok()
            }
            DebugCommand::Game(GameDebugCommand::ResetParty) => {
                self.debug_reset_party();
                DebugResponse::ok_with_data(self.debug_input_platform_state())
            }
            DebugCommand::Game(GameDebugCommand::SkipCredits) => {
                self.credits = None;
                self.diploma = None;
                DebugResponse::ok()
            }
            DebugCommand::Game(GameDebugCommand::NewGame) => {
                self.start_intro();
                DebugResponse::ok_with_data(self.debug_state())
            }
            DebugCommand::Game(GameDebugCommand::SetVar { name, value }) => {
                self.vars.set(&name, value);
                DebugResponse::ok()
            }
            DebugCommand::Game(GameDebugCommand::SetMoney { amount }) => {
                self.money = amount;
                DebugResponse::ok()
            }
            DebugCommand::Game(GameDebugCommand::SetCoins { amount }) => {
                self.coins = amount;
                DebugResponse::ok()
            }
            DebugCommand::Game(GameDebugCommand::SetDex { seen, caught }) => {
                let data = serde_json::json!({ "seen": seen.len(), "caught": caught.len() });
                self.dex_seen = seen;
                self.dex_caught = caught;
                DebugResponse::ok_with_data(data)
            }
            DebugCommand::Game(GameDebugCommand::SetTrainerCard {
                trainer_id,
                play_frames,
            }) => {
                self.trainer_id = trainer_id;
                self.play_frames = play_frames;
                DebugResponse::ok_with_data(self.debug_input_platform_state())
            }
            DebugCommand::Game(GameDebugCommand::SetRng { seed }) => {
                self.debug_set_rng(seed);
                DebugResponse::ok_with_data(self.debug_input_platform_state())
            }
            DebugCommand::Game(GameDebugCommand::ForceMovePower { power }) => {
                if let Some(b) = self.battle.as_mut() {
                    b.forced_move_power = if power == 0 { None } else { Some(power) };
                }
                DebugResponse::ok_with_data(self.debug_input_platform_state())
            }
            DebugCommand::Game(GameDebugCommand::SetBattleFixture {
                enemy_reserve,
                enemy_move,
                wild_route1,
                ghost_user,
            }) => {
                if let Some(b) = self.battle.as_mut() {
                    b.debug_set_fixture(
                        enemy_reserve,
                        enemy_move.as_deref(),
                        wild_route1,
                        ghost_user,
                    );
                }
                DebugResponse::ok_with_data(self.debug_input_platform_state())
            }
            DebugCommand::Game(GameDebugCommand::ConfigureLink {
                hub_dir,
                wireless_adapter,
                player_slot,
                game_version,
            }) => {
                self.configure_link(hub_dir, wireless_adapter, player_slot);
                if let Some(ver) = game_version {
                    if (1..=5).contains(&ver) {
                        self.link.game_version = ver;
                    }
                }
                DebugResponse::ok_with_data(self.debug_input_platform_state())
            }
            DebugCommand::Game(GameDebugCommand::SetName { who, value }) => match who.as_str() {
                "player" => {
                    self.player_name = value;
                    DebugResponse::ok_with_data(self.debug_input_platform_state())
                }
                "rival" => {
                    self.rival_name = value;
                    DebugResponse::ok_with_data(self.debug_input_platform_state())
                }
                other => DebugResponse::err(format!("unknown name '{other}' (player|rival)")),
            },
            DebugCommand::Game(GameDebugCommand::DefeatTrainer { trainer_id }) => {
                match self.debug_defeat_trainer(&trainer_id) {
                    Ok(()) => DebugResponse::ok_with_data(self.debug_input_platform_state()),
                    Err(e) => DebugResponse::err(e),
                }
            }
            DebugCommand::Game(GameDebugCommand::DaycareStep { count }) => {
                for _ in 0..count {
                    self.daycare_step_tick();
                }
                DebugResponse::ok_with_data(self.debug_input_platform_state())
            }
            DebugCommand::Game(GameDebugCommand::LoadEReaderTower {
                hex,
                bytes,
                raw_unvalidated,
                clear,
            }) => {
                use firered_data::trainer_tower::{
                    EReaderTrainerTowerSet,
                    ereader::decode_hex,
                };
                if clear {
                    self.ereader_trainer_tower = None;
                    for m in 0..firered_data::trainer_tower::CHALLENGE_MODES {
                        self.sync_tower_record_tag(m);
                    }
                    let mut out = self.debug_input_platform_state();
                    out["ereader_scan"] = json!({ "accepted": true, "cleared": true });
                    return DebugResponse::ok_with_data(out);
                }
                let payload = if let Some(raw) = bytes {
                    Ok(raw)
                } else if let Some(h) = hex {
                    decode_hex(&h)
                } else {
                    Err("load_ereader_tower requires hex, bytes, or clear=true".into())
                };
                match payload {
                    Err(err) => {
                        let mut out = self.debug_input_platform_state();
                        out["ereader_scan"] = json!({ "accepted": false, "error": err });
                        DebugResponse::ok_with_data(out)
                    }
                    Ok(raw) if raw_unvalidated => match EReaderTrainerTowerSet::from_slice(&raw) {
                        Ok(set) => {
                            let valid = set.validate();
                            self.ereader_trainer_tower = Some(Box::new(set));
                            let mut out = self.debug_input_platform_state();
                            out["ereader_scan"] =
                                json!({ "accepted": valid, "raw_loaded": true });
                            DebugResponse::ok_with_data(out)
                        }
                        Err(err) => {
                            let mut out = self.debug_input_platform_state();
                            out["ereader_scan"] = json!({ "accepted": false, "error": err });
                            DebugResponse::ok_with_data(out)
                        }
                    },
                    Ok(raw) => {
                        match EReaderTrainerTowerSet::save_from_card_payload(
                            &raw,
                            self.tower_unk9[0],
                        ) {
                            Ok(set) => {
                                self.ereader_trainer_tower = Some(Box::new(set));
                                for m in 0..firered_data::trainer_tower::CHALLENGE_MODES {
                                    self.sync_tower_record_tag(m);
                                }
                                let mut out = self.debug_input_platform_state();
                                out["ereader_scan"] = json!({ "accepted": true });
                                DebugResponse::ok_with_data(out)
                            }
                            Err(err) => {
                                let mut out = self.debug_input_platform_state();
                                out["ereader_scan"] =
                                    json!({ "accepted": false, "error": err });
                                DebugResponse::ok_with_data(out)
                            }
                        }
                    }
                }
            }
        }
    }
}

fn parse_button(name: &str) -> Option<GbButton> {
    Some(match name.to_ascii_lowercase().as_str() {
        "a" => GbButton::A,
        "b" => GbButton::B,
        "start" => GbButton::Start,
        "select" => GbButton::Select,
        "up" => GbButton::Up,
        "down" => GbButton::Down,
        "left" => GbButton::Left,
        "right" => GbButton::Right,
        "l" => GbButton::L,
        "r" => GbButton::R,
        _ => return None,
    })
}

/// Run the command-driven headless debug loop: poll commands, handle them
/// synchronously, respond, sleep. No frame advances without a driver
/// command — see the module docs.
pub fn run_headless_debug(
    mut game: FireRedGame,
    port: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    let (server, handle) = DebugServer::<DebugCommand>::new(port)?;
    std::thread::spawn(move || server.run());
    eprintln!("headless debug server listening on port {port}");
    loop {
        let commands = handle.poll_commands();
        if commands.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            continue;
        }
        for cmd in commands {
            let response = game.handle_debug_command(cmd);
            handle.send_response(response);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wire-compat guard: every game command parses through the untagged
    /// wrapper exactly as the Python driver sends it.
    #[test]
    fn wire_json_parses_game_commands() {
        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"script_breakpoints","points":[["Entry","Label",2]]}"#).unwrap();
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::ScriptBreakpoints { points }) if points == vec![("Entry".into(), "Label".into(), 2)]));
        let cmd: DebugCommand = serde_json::from_str(r#"{"cmd":"script_control","action":"step"}"#).unwrap();
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::ScriptControl { action }) if action == "step"));

        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"script_trace","enabled":true,"watch":["VAR_RESULT"]}"#).unwrap();
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::ScriptTrace { enabled: true, watch }) if watch == vec!["VAR_RESULT"]));
        let cmd: DebugCommand = serde_json::from_str(r#"{"cmd":"get_script_trace"}"#).unwrap();
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::GetScriptTrace)));

        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"press_frame","buttons":["b","up"]}"#,
        ).unwrap();
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::PressFrame { buttons })
            if buttons == ["b", "up"]));
        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"input_frame","buttons":[]}"#,
        ).unwrap();
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::InputFrame { buttons })
            if buttons.is_empty()));
        let cmd: DebugCommand = serde_json::from_str(r#"{"cmd":"set_money","amount":5}"#)
            .expect("set_money (struct variant) parses");
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::SetMoney { amount: 5 })));
        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"set_trainer_card","trainer_id":11291,"play_frames":3600}"#,
        )
        .expect("set_trainer_card (struct variant) parses");
        assert!(matches!(
            cmd,
            DebugCommand::Game(GameDebugCommand::SetTrainerCard {
                trainer_id: 11291,
                play_frames: 3600
            })
        ));
        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"set_dex","seen":["PIDGEY"],"caught":["PIDGEY"]}"#,
        )
        .expect("set_dex parses");
        assert!(matches!(
            cmd,
            DebugCommand::Game(GameDebugCommand::SetDex { seen, caught })
                if seen == ["PIDGEY"] && caught == ["PIDGEY"]
        ));
        let cmd: DebugCommand = serde_json::from_str(r#"{"cmd":"newgame"}"#)
            .expect("newgame parses");
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::NewGame)));
        let cmd: DebugCommand = serde_json::from_str(r#"{"cmd":"heal_party"}"#)
            .expect("heal_party parses");
        assert!(matches!(cmd, DebugCommand::Game(GameDebugCommand::HealParty)));
        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"wait_until","condition":"control_ready","max_frames":600}"#,
        )
        .unwrap();
        assert!(matches!(
            cmd,
            DebugCommand::Game(GameDebugCommand::WaitUntil { max_frames: 600, .. })
        ));
        let cmd: DebugCommand =
            serde_json::from_str(r#"{"cmd":"give_pokemon","species":"PIDGEY","level":5}"#)
                .unwrap();
        assert!(matches!(
            cmd,
            DebugCommand::Game(GameDebugCommand::GivePokemon { level: 5, .. })
        ));
        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"give_pokemon","species":"TOGEPI","level":5,"egg":true,"egg_cycles_left":3}"#,
        )
        .unwrap();
        assert!(matches!(
            cmd,
            DebugCommand::Game(GameDebugCommand::GivePokemon {
                egg: Some(true),
                egg_cycles_left: Some(3),
                ..
            })
        ));
        let cmd: DebugCommand =
            serde_json::from_str(r#"{"cmd":"daycare_step","count":255}"#).unwrap();
        assert!(matches!(
            cmd,
            DebugCommand::Game(GameDebugCommand::DaycareStep { count: 255 })
        ));
        let cmd: DebugCommand = serde_json::from_str(
            r#"{"cmd":"set_battle_fixture","enemy_reserve":true,"enemy_move":"PURSUIT"}"#,
        )
        .unwrap();
        assert!(matches!(
            cmd,
            DebugCommand::Game(GameDebugCommand::SetBattleFixture {
                enemy_reserve: true,
                enemy_move: Some(mv),
                wild_route1: false,
                ghost_user: false,
            }) if mv == "PURSUIT"
        ));
        let cmd: DebugCommand =
            serde_json::from_str(r#"{"cmd":"step_frames","count":40}"#).unwrap();
        assert!(matches!(
            cmd,
            DebugCommand::Core(CoreDebugCommand::StepFrames { count: 40 })
        ));
        let cmd: DebugCommand = serde_json::from_str(r#"{"cmd":"warp","map":"PalletTown","x":3,"y":4}"#)
            .unwrap();
        assert!(matches!(
            cmd,
            DebugCommand::Core(CoreDebugCommand::Warp { x: 3, y: 4, .. })
        ));
        assert!(serde_json::from_str::<DebugCommand>(r#"{"cmd":"fly_to_moon"}"#).is_err());
    }

    #[test]
    fn a_queued_frame_delivers_both_keys_then_releases_before_a_sequence() {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        let command = |wire: &str| serde_json::from_str::<DebugCommand>(wire).unwrap();
        let _ = game.handle_debug_command(command(r#"{"cmd":"press_frame","buttons":["b","up"]}"#));
        let _ = game.handle_debug_command(command(r#"{"cmd":"press_sequence","buttons":["a","down"]}"#));
        let simultaneous = game.debug_frame_input();
        assert!(simultaneous.is_just_pressed(GbButton::B));
        assert!(simultaneous.is_just_pressed(GbButton::Up));
        assert!(!simultaneous.is_held(GbButton::A));
        assert_eq!(game.debug_harness.last_input, GbButton::B.bit_mask() | GbButton::Up.bit_mask());
        for button in [GbButton::A, GbButton::Down] {
            let release = game.debug_frame_input();
            assert_eq!(game.debug_harness.last_input, 0);
            for b in [GbButton::B, GbButton::Up, GbButton::A, GbButton::Down] {
                assert!(!release.is_held(b));
            }
            let press = game.debug_frame_input();
            assert!(press.is_just_pressed(button));
            assert_eq!(game.debug_harness.last_input, button.bit_mask());
        }
        let _ = game.debug_frame_input();
        assert_eq!(game.debug_harness.last_input, 0);
        assert!(game.debug_harness.inputs.is_empty());
    }

    #[test]
    fn invalid_simultaneous_keys_do_not_partially_queue_a_frame() {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        for wire in [r#"{"cmd":"press_frame","buttons":["b","invalid"]}"#,
                     r#"{"cmd":"press_frame","buttons":[]}"#] {
            let command = serde_json::from_str::<DebugCommand>(wire).unwrap();
            let _ = game.handle_debug_command(command);
            assert!(game.debug_harness.inputs.is_empty());
            assert_eq!(game.debug_harness.last_input, 0);
        }
    }

    fn protocol_game() -> FireRedGame {
        crate::game::init_keys();
        let mut game = FireRedGame::new("Route1").unwrap();
        for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
            game.story_flags.push(flag.into());
        }
        game.teleport(12, 6);
        game
    }

    fn input_frame(game: &mut FireRedGame, buttons: &[&str]) -> serde_json::Value {
        let command = serde_json::from_value::<DebugCommand>(json!({
            "cmd": "input_frame", "buttons": buttons,
        })).unwrap();
        let calls = game.debug_server_state()["rng_calls"].as_u64().unwrap();
        let frame = game.sfx.frame();
        let menu_owned_frame = game.menu.is_some();
        let response = game.handle_debug_command(command);
        assert!(response.ok, "{:?}", response.error);
        let result = response.data.unwrap();
        assert_eq!(result["stepped"], 1);
        assert_eq!(game.sfx.frame(), frame + 1, "one actual sound/game callback");
        let after_calls = game.debug_server_state()["rng_calls"].as_u64().unwrap();
        // The live overworld also draws RNG for NPC callbacks. Its total
        // Random() count is not a frame counter; the exact game/SFX clock
        // above still rejects an implicit second release callback.
        assert!(after_calls >= calls + 1, "the actual callback advances VBlank RNG");
        if menu_owned_frame {
            assert_eq!(after_calls, calls + 1,
                "START's frame owner suspends field RNG callbacks");
        }
        assert_eq!(result["state"]["debug_last_input"], result["input"]["current"]);
        result
    }

    #[test]
    fn raw_input_callbacks_preserve_actual_menu_edges_across_hold_and_release() {
        let mut game = protocol_game();
        // A real caller other than the debug queue opens START. The raw
        // command must inherit that callback, rather than debug_last_input.
        let mut direct = InputState::new();
        direct.press(GbButton::Start);
        game.update(&direct);
        assert!(game.menu.is_some(), "START opened the production menu");
        assert_eq!(game.debug_harness.last_input, 0);
        let held = input_frame(&mut game, &["start"]);
        assert_eq!(held["input"], json!({
            "previous": 8, "current": 8, "new": 0, "released": 0,
        }));
        for _ in 0..100 {
            if !game.menu.as_ref().unwrap().root_locked() { break; }
            let held = input_frame(&mut game, &["start"]);
            assert_eq!(held["input"]["new"], 0);
        }
        assert!(!game.menu.as_ref().unwrap().root_locked());
        assert_eq!(game.menu.as_ref().unwrap().cursor, 0);

        let released = input_frame(&mut game, &[]);
        assert_eq!(released["input"]["released"], 8);
        let down = input_frame(&mut game, &["down"]);
        assert_eq!(down["input"]["new"], 128);
        assert_eq!(game.menu.as_ref().unwrap().cursor, 1);
        let sounds = game.sfx.total();
        for _ in 0..3 {
            let held = input_frame(&mut game, &["down"]);
            assert_eq!(held["input"]["new"], 0);
            assert_eq!(game.menu.as_ref().unwrap().cursor, 1,
                "a held direction cannot produce repeated new menu edges");
            assert_eq!(game.sfx.total(), sounds);
        }
        let released = input_frame(&mut game, &[]);
        assert_eq!(released["input"]["released"], 128);
        input_frame(&mut game, &["down", "down"]);
        assert_eq!(game.menu.as_ref().unwrap().cursor, 2,
            "an explicit release permits a fresh menu move; duplicates coalesce");
    }

    #[test]
    fn rejected_raw_input_preserves_pending_taps_actual_callback_and_held_keys() {
        let mut game = protocol_game();
        input_frame(&mut game, &["a"]);
        let before = game.debug_server_state();
        let response = game.handle_debug_command(serde_json::from_str::<DebugCommand>(
            r#"{"cmd":"input_frame","buttons":["down","invalid"]}"#,
        ).unwrap());
        assert!(!response.ok);
        assert_eq!(game.debug_server_state(), before);
        assert_eq!(crate::game::current_raw_keys(), 1);
        input_frame(&mut game, &[]);

        let response = game.handle_debug_command(serde_json::from_str::<DebugCommand>(
            r#"{"cmd":"press_frame","buttons":["b","up"]}"#,
        ).unwrap());
        assert!(response.ok);
        let queued = game.debug_harness.inputs.clone();
        let before = game.debug_server_state();
        let response = game.handle_debug_command(serde_json::from_str::<DebugCommand>(
            r#"{"cmd":"input_frame","buttons":[]}"#,
        ).unwrap());
        assert!(!response.ok, "raw input cannot discard a queued tap");
        assert_eq!(game.debug_harness.inputs, queued);
        assert_eq!(game.debug_server_state(), before);
        assert!(!game.debug_harness.pressing);

        let wait = || serde_json::from_str::<DebugCommand>(
            r#"{"cmd":"wait_until","condition":"screen=qa-never","max_frames":1}"#,
        ).unwrap();
        let response = game.handle_debug_command(wait());
        assert!(response.ok);
        assert_eq!(response.data.unwrap()["stepped"], 1);
        assert_eq!(game.debug_harness.last_input, 66);
        assert!(game.debug_harness.pressing);
        let before = game.debug_server_state();
        let response = game.handle_debug_command(serde_json::from_str::<DebugCommand>(
            r#"{"cmd":"input_frame","buttons":["a"]}"#,
        ).unwrap());
        assert!(!response.ok, "raw input cannot skip a queued tap's release");
        assert_eq!(game.debug_server_state(), before);
        assert_eq!(crate::game::current_raw_keys(), 66);
        assert!(game.debug_harness.inputs.is_empty() && game.debug_harness.pressing);

        let response = game.handle_debug_command(wait());
        assert!(response.ok);
        assert_eq!(game.debug_harness.last_input, 0);
        assert!(!game.debug_harness.pressing);
        let next = input_frame(&mut game, &["a"]);
        assert_eq!(next["input"]["previous"], 0);
        assert_eq!(next["input"]["new"], 1);
    }
}
