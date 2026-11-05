use super::*;

impl FireRedGame {
    /// Dispatch `special` after the shared script admission and native handlers.
    pub(super) fn execute_special_command(&mut self, run: &mut ScriptRun, arguments: &[&str]) -> ScriptFlow {
        let arg = |i: usize| arguments.get(i).copied().unwrap_or("");
        match arg(0) {
            "EggHatch" => self.start_egg_hatch(usize::from(self.vars.get("VAR_0x8004"))),
            "ScriptHatchMon" => self.commit_hatched_mon(usize::from(self.vars.get("VAR_0x8004"))),
            "UpdateTrainerCardPhotoIcons" => {
                self.update_trainer_card_photo_icons();
                self.trainer_card_photo = Some(self.party.iter().take(6)
                    .map(|m|(m.species.clone(),m.personality,m.is_egg)).collect());
            },
            "SetIcefallCaveCrackedIceMetatiles" => {
                for (i, &(x, y)) in ICEFALL_ICE_COORDS.iter().enumerate() {
                    if self.flags.get(&(i + 1).to_string()) == Some(true) {
                        let old = self.map.block_at(x, y);
                        self.map.set_block(x, y, (old & 0xF000) | 0x35A);
                    }
                }
            }
            // The specials the extractor counts as implemented.
            "Script_FacePlayer" => {
                let direction = match self.vars.get("VAR_FACING") {
                    1 => Some(Direction::Down), 2 => Some(Direction::Up),
                    3 => Some(Direction::Left), 4 => Some(Direction::Right), _ => None,
                };
                if let Some(direction) = direction { self.face_selected_object(opposite(direction)); }
            }
            "Script_ClearHeldMovement" => self.clear_selected_held_movement(),
            "ResetContextNpcTextColor" => {
                self.selected_object_slot = 0;
                self.set_var("VAR_TEXT_COLOR", 255);
            }
            "QuestLog_CutRecording" => self.cut_quest_log_recording(),
            "GetQuestLogState" => self.vars.set("VAR_RESULT", self.quest_log_state() as u16),
            "SampleResortGorgeousMonAndReward" => self.sample_selphy_request(),
            // `QuestLog_StartRecordingInputsAfterDeferredEvent`
            // (src/quest_log.c:732-742): arms the input recorder once the
            // link club's deferred event has run — the row that follows
            // `CableClub_EventScript_ExitMinigameRoom`
            // (data/scripts/cable_club.inc:113-124) and the Joyful Game
            // Corner's own OnFrame table. The deferred link-event owner
            // is still pending; this cannot fabricate or arm such a scene.
            "QuestLog_StartRecordingInputsAfterDeferredEvent" => {}
            // ── M710: the field-poison chain (`EventScript_FieldPoison`,
            // data/scripts/white_out.inc:34-70) ──
            "TryFieldPoisonWhiteOut" => {
                self.native_field_tasks.pool.create(
                    crate::field_tasks::Function::FieldPoisonWhiteOut, 80);
            }
            "OverworldWhiteOutGetMoneyLoss" => {
                // `OverworldWhiteOutGetMoneyLoss` (src/overworld.c:271-276)
                // puts `ComputeWhiteOutMoneyLoss()` in `gStringVar1`,
                // which the whiteout texts read as `{STR_VAR_1}`.
                self.script_strings[0] = self.whiteout_money_loss().to_string();
            }
            "SetCB2WhiteOut" => {
                // `SetCB2WhiteOut` (src/field_specials.c): the field
                // switches to `CB2_WhiteOut`. The tick above completes it
                // once this run steps out.
                self.pending_cb2_whiteout = true;
            }
            // ── M718: the lab's POKéDEX chain `special`s ──
            "SetUnlockedPokedexFlags" => {
                // `SetUnlockedPokedexFlags` (src/save_location.c:98-103)
                // sets three GCN-link flags — the port has no GCN link, so
                // there is nothing to unlock.
            }
            // ── M1074: the post-game Network Machine's own two ──
            "SetPostgameFlags" => {
                // `SetPostgameFlags` (src/save_location.c:105-112) stamps
                // `specialSaveWarpFlags |= CHAMPION_SAVEWARP` and four
                // `gcnLinkFlags` bits.  Both fields are link-session
                // bookkeeping: the save-warp bit is read only by the Union
                // Room's cross-version trade gate
                // (`IsTryingToTradeAcrossVersionTooSoon`,
                // src/union_room.c:1507) and the GCN bits only by the
                // GameCube link — the port models neither, so there is
                // nothing here to stamp (the same shape as
                // `SetUnlockedPokedexFlags` above).  The scene's own
                // field-level marks are the `setflag`s around this call.
            }
            "InitRoamer" => {
                // `InitRoamer` (src/roamer.c:53-79): the beast the Network
                // Machine's Sapphire scene unleashes — species from the
                // starter, level 50, random IVs, one random location set.
                self.init_roamer();
            }
            "BackupHelpContext" => self.help.backup_context(),
            "RestoreHelpContext" => self.help.restore_context(),
            "Script_SetHelpContext" => {
                // Original special assigns the raw u16 directly, without
                // the battle protection of the public SetHelpContext.
                self.help.set_context_dont_check_battle(self.vars.get("VAR_0x8004"));
            }
            "SetHelpContextForMap" => self.set_help_context_for_map(),
            "EnableNationalPokedex" => {
                // `EnableNationalPokedex` (src/event_data.c:99-104): the
                // magic word in `SaveBlock2`'s pokedex block, the *var* it
                // is mirrored in (`VAR_NATIONAL_DEX = 0x6258`) and the flag
                // — `IsNationalPokedexEnabled` (:106-113) reads all three,
                // so setting the flag alone leaves the port's own
                // `IsNationalPokedexEnabled` (below) answering FALSE on a
                // save whose scene has just run (M1081: Oak's upgrade).
                self.national_dex_magic = 0xB9;
                self.vars.set("VAR_NATIONAL_DEX", 0x6258);
                self.set_flag("FLAG_SYS_NATIONAL_DEX");
            }
            "DisableNationalPokedex" => {
                self.national_dex_magic = 0;
                self.vars.set("VAR_NATIONAL_DEX", 0);
                self.clear_flag("FLAG_SYS_NATIONAL_DEX");
                self.story_flags.retain(|f| f != "sys_national_dex");
            }
            "GetProfOaksRatingMessage" => {
                // `GetProfOaksRatingMessage` (src/prof_pc.c:106-110): the
                // rating box for the count the script put in VAR_0x8004;
                // `VAR_RESULT` says whether the dex counts as complete
                // (the script picks its fanfare from it).
                let count = self.vars.get("VAR_0x8004");
                let mew_caught = self.dex_caught.iter().any(|s| s == "MEW");
                let (label, complete) =
                    firered_data::pokedex::oaks_rating(count, mew_caught);
                self.vars.set("VAR_RESULT", u16::from(complete));
                if let Some(raw) = firered_data::text_lines::line(label) {
                    let text = self.expand_text(raw);
                    self.dialogue = Some(Dialogue::new(&text));
                    // The script's own `waitmessage` is a no-op in the port
                    // (msgbox does its own waiting) — this box holds the
                    // run the way `msgbox` does.
                    run.wait = ScriptWait::Box;
                    return ScriptFlow::Wait;
                }
            }
            "Script_FadeOutMapMusic" => {
                // `Script_FadeOutMapMusic` (src/field_screen_effect.c:
                // 214-227): `Overworld_FadeOutMapMusic` then the script
                // waits for the music to stop (`BGMusicStopped`).
                self.sfx.fade_out_map_music(4);
                run.wait = ScriptWait::MapMusic;
                return ScriptFlow::Wait;
            }
            "ShowEasyChatScreen" => {
            if self.vars.get("VAR_0x8004") == 14 {
                self.open_questionnaire_chat();
                run.wait = ScriptWait::EasyChat;
                return ScriptFlow::Wait;
            }
            // `ShowEasyChatScreen` (src/easy_chat_2.c:256): `VAR_0x8004`
            // picks which word array the screen edits. The profile is the
            // one the field scripts reach (`EASY_CHAT_TYPE_PROFILE`, 0) —
            // the battle-start/won/lost phrases and the questionnaire are
            // the other callers. The screen owns the field until the
            // player saves or backs out, and hands the answer back through
            // `gSpecialVar_Result` (`WasEasyChatSaved`).
            if self.vars.get("VAR_0x8004") == 0 {
                let seen: Vec<String> = self.dex_seen.clone();
                let clear = self.story_flags.iter().any(|f| f == "game_clear");
                let national = self.national_dex_enabled();
                let words = self.easy_chat_profile.clone();
                let hints=self.easy_chat_profile_native_hints.map(|saved|std::array::from_fn(|i|saved.get(i).copied().flatten()));
                let chat = crate::easy_chat::EasyChat::new(&seen, clear, national)
                    .with_words_and_native_hints(&words,hints.as_ref())
                    .with_count(self.profile_count)
                    .with_frame_type(self.frame_type);
                self.profile_chat = Some(chat);
                run.wait = ScriptWait::EasyChat;
                return ScriptFlow::Wait;
            }
        }
        "ShowEasyChatMessage" => {
            // `ShowEasyChatMessage` (src/easy_chat.c:276): lays the *saved*
            // words of `VAR_0x8004`'s own type out as a message —
            // `ConvertEasyChatWordsToString` (:188) puts one screen row
            // after another, a space between the words of a row. The
            // profile is two columns by two rows (the same template row the
            // picker uses), so its four words read back as two lines.
            if self.vars.get("VAR_0x8004") == 0 {
                let words = self.easy_chat_profile.clone();
                let text = easy_chat_message(&words, PROFILE_COLUMNS, PROFILE_ROWS);
                if !text.is_empty() {
                    self.dialogue = Some(Dialogue::new(&text));
                }
            }
        }
            // script_pokemon_util.c:HealPlayerParty restores HP, status and
            // PP only. Center entry scripts own setrespawn; Silph's nap and
            // other out-of-center heals must retain that destination.
            "HealPlayerParty" => self.heal_party(),
            // M579: the whole Trainer Tower is this one special. VAR_0x8004
            // picks the function out of `sTrainerTowerFunctions`
            // (src/trainer_tower.c:328-349); the `ttower_*` macros the map
            // scripts call are their `setvar` plus this call
            // (`asm/macros/trainer_tower.inc`).
            "CallTrainerTowerFunc" => {
                return self.call_trainer_tower_func(run);
            }
            // `src/cereader_tool.c:93-116`: the e-Reader trainer-tower set.
            // The port has no e-Reader, so the scan finds no set and the
            // built-in `gTrainerTowerFloors` table stands in — the answer
            // the callers branch on is FALSE.
            "ReadTrainerTowerAndValidate" => self.vars.set("VAR_RESULT", 0),
            // `SetHiddenItemFlag` (src/field_specials.c:158-161):
            // `FlagSet(gSpecialVar_0x8004)` — the pickup scripts leave the
            // hidden item's own flag id there. The port's flags are keyed
            // by both name and number, so the id lands directly.
            "SetHiddenItemFlag" => {
                let id = self.vars.get("VAR_0x8004");
                self.flags.set_num(id);
            }
            // SetSeenMon (field_specials.c:1537): native SPECIES operand
            // -> SpeciesToNationalPokedexNum -> the seen flag. The host
            // stores flags by canonical name, preserving that conversion.
            "SetSeenMon" => {
                let species = self.vars.get("VAR_0x8004");
                if let Some(name) = self.pokedex.native_species_name(species)
                    .filter(|name| species != 0 && self.pokedex.species(name).is_some())
                {
                    let name = name.to_string();
                    self.dex_see(&name);
                }
            }
            // `ShakeScreen` (:461-477): VAR_0x8004 is the vertical pan,
            // VAR_0x8005 the horizontal one, VAR_0x8006 the number of
            // shakes, VAR_0x8007 how many frames each lasts. The special
            // creates Task_ShakeScreen and returns inline: a following
            // delay runs concurrently. An explicit waitstate can wait
            // for Task_EndScreenShake's ScriptContext_Enable callback.
            "ShakeScreen" => {
                let vy = self.vars.get("VAR_0x8004") as i32;
                let vx = self.vars.get("VAR_0x8005") as i32;
                let iterations = self.vars.get("VAR_0x8006") as u32;
                let duration = self.vars.get("VAR_0x8007").max(1) as u32;
                if iterations > 0 {
                    self.camera_shake = Some(ScreenShake::new(vy, vx, iterations, duration));
                    self.sfx.play(firered_data::sfx::SE_M_STRENGTH);
                }
            }
            // `DoSSAnneDepartureCutscene` (src/ss_anne.c:82-158): the task
            // that slides the hull out of the harbour; the script's
            // `waitstate` is held until its 40-frame tail is spent.
            "DoSSAnneDepartureCutscene" => {
                self.start_ss_anne_departure();
                run.wait = ScriptWait::SsAnne;
                return ScriptFlow::Wait;
            }
            // `SetVermilionTrashCans` (:552-605): roll this visit's two
            // hidden switches — SWITCH1 in VAR_0x8004, its neighbour
            // SWITCH2 in VAR_0x8005 — and hand the same pair to the
            // port's own puzzle state (`vermilion_switches`, the
            // hand-written branch the gym's cans still read).
            "SetVermilionTrashCans" => {
                let (a, b) = roll_vermilion_switches(&mut self.rng);
                self.vars.set("VAR_0x8004", a as u16);
                self.vars.set("VAR_0x8005", b as u16);
                self.vermilion_switches = (a, b);
            }
            // `GetRandomSlotMachineId` (:387-391): one of
            // `sSlotMachineIndices` (22 rows), the id `playslotmachine`
            // takes.
            "GetRandomSlotMachineId" => {
                let idx = crate::slot_machine::roll_machine_idx(&mut self.rng);
                self.vars.set("VAR_RESULT", idx as u16);
            }
            // `GetElevatorFloor` (:836-874): `VAR_ELEVATOR_FLOOR` from
            // where the car is headed. The ROM only spells out Silph
            // 1F-3F (4/5/6) and defaults to 4 = "1F"; the port reads the
            // same map off its own `dynamic_warp_dest`.
            "GetElevatorFloor" => {
                // `GetElevatorFloor` (src/field_specials.c:836-927): the
                // floor index of the map the dynamic warp names, against
                // `sFloorNamePointers`' own order (B4F, B3F, B2F, B1F,
                // 1F..11F, Rooftop — :737-754). The default is 4 (1F)
                // and the Trainer Tower's nine floors all answer 15.
                let floor = match self.dynamic_warp_target().as_ref().map(|(m, _, _, _)| m.as_str()) {
                    Some("SilphCo_1F") => 4,
                    Some("SilphCo_2F") => 5,
                    Some("SilphCo_3F") => 6,
                    Some("SilphCo_4F") => 7,
                    Some("SilphCo_5F") => 8,
                    Some("SilphCo_6F") => 9,
                    Some("SilphCo_7F") => 10,
                    Some("SilphCo_8F") => 11,
                    Some("SilphCo_9F") => 12,
                    Some("SilphCo_10F") => 13,
                    Some("SilphCo_11F") => 14,
                    Some("RocketHideout_B1F") => 3,
                    Some("RocketHideout_B2F") => 2,
                    Some("RocketHideout_B4F") => 0,
                    Some("CeladonCity_DepartmentStore_1F") => 4,
                    Some("CeladonCity_DepartmentStore_2F") => 5,
                    Some("CeladonCity_DepartmentStore_3F") => 6,
                    Some("CeladonCity_DepartmentStore_4F") => 7,
                    Some("CeladonCity_DepartmentStore_5F") => 8,
                    Some("TrainerTower_1F")
                    | Some("TrainerTower_2F")
                    | Some("TrainerTower_3F")
                    | Some("TrainerTower_4F")
                    | Some("TrainerTower_5F")
                    | Some("TrainerTower_6F")
                    | Some("TrainerTower_7F")
                    | Some("TrainerTower_8F")
                    | Some("TrainerTower_Roof") => 15,
                    Some("TrainerTower_Lobby") => 3,
                    _ => 4,
                };
                self.vars.set("VAR_ELEVATOR_FLOOR", floor);
            }
            // `DrawElevatorCurrentFloorWindow` (:1094-1111): the "now on
            // N F" window, the name picked by `VAR_0x8005`.
            "DrawElevatorCurrentFloorWindow" => {
                let floor = self.vars.get("VAR_0x8005") as usize;
                self.elevator_floor_window = Some(floor as u16);
            }
            // `CloseElevatorCurrentFloorWindow` (:1113-1117).
            "CloseElevatorCurrentFloorWindow" => self.elevator_floor_window = None,
            "OpenMuseumFossilPic" => { self.open_museum_fossil_picture(); }
            "CloseMuseumFossilPic" => { self.hide_field_picture(field_picture_game::Kind::Fossil); }
            // `InitElevatorFloorSelectMenuPos` (:931-1040): the row the
            // floor list opens on, from the destination map.
            "InitElevatorFloorSelectMenuPos" => {
                let cursor = self.init_elevator_floor_select_menu_pos();
                self.vars.set("VAR_RESULT", cursor);
            }
            // `AnimateElevator` (:1049-1091): the shake for the floors
            // between VAR_0x8005 and VAR_0x8006 (capped at 8), the car's
            // own SE and the arrival chime.
            "AnimateElevator" => {
                let from = self.vars.get("VAR_0x8005");
                let to = self.vars.get("VAR_0x8006");
                let travelled = from.abs_diff(to).min(8) as usize;
                self.sfx.play(firered_data::sfx::SE_ELEVATOR);
                let iterations = ELEVATOR_SHAKE_DURATION[travelled];
                self.camera_shake = Some(ScreenShake::new(1, 0, iterations, 3));
                run.wait = ScriptWait::Shake;
                return ScriptFlow::Wait;
            }
            // `BrailleCursorToggle` (:2478-2492): the blinking cursor
            // sprite over the braille box (VAR_0x8004 + 27, VAR_0x8005;
            // VAR_0x8006 0 = create, 1 = delete) — `CreateTextCursorSprite`'s
            // own OBJ, the one M853 landed for the guide and Pikachu pages
            // (`draw_text_cursor`). The port's box has no cursor sprite, and
            // the flags have nothing else to drive — a no-op with its reason
            // on the line (M580).
            "BrailleCursorToggle" => {}
            "SetUsedPkmnCenterQuestLogEvent" => self.record_quest_log_event(
                firered_data::quest_log::USED_CENTER_EVENT,&[]),
            // ── M1079: the link club's own save ask ──
            // The Joyful Game Corner's attendant hands a four-badge player
            // to the wireless minigames
            // (`TwoIsland_JoyfulGameCorner_EventScript_LostellesDaddy`'s
            // `VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER == 4` branch →
            // `JoyfulGameCorner_EventScript_MinigameAttendant`), and that
            // tree is the only thing in the corpus that needs the five
            // value-answering specials below (they live in
            // `value_special`, so `specialvar` reaches them too).
            //
            // `Field_AskSaveTheGame` (src/start_menu.c:620-627): the same
            // save dialog the START menu's SAVE row runs, started from a
            // script — `EventScript_AskSaveGame` (`special` + `waitstate`,
            // data/scripts/std_msgbox.inc:57-60) is what the link club's
            // scenes call before a link-up. The ROM stops the script
            // context (`CreateTask(task50_save_game)`) and re-enables it
            // when the dialog is done, with the answer in
            // `gSpecialVar_Result`; the port opens the dialog and parks the
            // run on the box until it closes (the `SaveFieldAsk` pair
            // above writes VAR_RESULT).
            "Field_AskSaveTheGame" => {
                self.save_dialog = Some(SaveDialog {
                    stage: SaveStage::Ask,
                    script_result: true,
                    timer: 0,
                    failed: false,
                });
                self.pending_choice = Some(ChoiceAction::SaveFieldAsk);
                self.native_enable_text_speedup(); // PrintSaveTextWithFollowupFunc
                self.dialogue = Some(Dialogue::with_choice(
                    "Would you like to save the game?",
                    &["YES", "NO"],
                ));
                run.wait = ScriptWait::Box;
                return ScriptFlow::Wait;
            }
            // `famechecker PERSON, INDEX` (asm/macros/event.inc:1824-1829)
            // Granting a flavor also updates the original pick state and VAR8005.
            "SetFlavorTextFlagFromSpecialVars" => {
                self.grant_fame_flavor(self.vars.get("VAR_0x8004") as usize,
                    self.vars.get("VAR_0x8005"));
            }
            // ── M576: the special whitelist's first batch ──
            // `src/script.c:245-248`: this box must be read — the
            // walk-away rule below is off for it.
            "DisableMsgBoxWalkaway" => self.msgbox_walkaway_disabled = true,
            // `src/script.c:260-264`: a reading's own box is cancelable,
            // but only after the 6-frame inhibit (`gWalkAwayFromSign
            // InhibitTimer`) — the step that opened it must not close it.
            "SetWalkingIntoSignVars" => {
                self.walkaway_inhibit = 6;
                self.msgbox_cancelable = true;
            }
            // `BufferMonNickname` (src/field_specials.c:1671-1675):
            // `gPlayerParty[VAR_0x8004]`'s own name into `gStringVar1` —
            // the nickname, or the species name when it has none.
            "BufferMonNickname" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                self.script_strings[0] = self
                    .party
                    .get(slot)
                    .map(|m| m.display_name().to_string())
                    .unwrap_or_default();
            }
            // `BufferBigGuyOrBigGirlString` (src/field_specials.c:137-143):
            // `gStringVar1` gets "Big guy" for a male player, "Big girl"
            // for a female one (`gText_BigGuy`/`gText_BigGirl`,
            // src/strings.c:553-554). Two Lostelles call it — the Berry
            // Forest rescue and Three Island's house 1 — right before a
            // box that reads `{STR_VAR_1}`.
            "BufferBigGuyOrBigGirlString" => {
                self.script_strings[0] = if self.player_female {
                    "Big girl".to_string()
                } else {
                    "Big guy".to_string()
                };
            }
            // `DaisyMassageServices` (src/field_specials.c:2075-2079): the
            // massage's friendship gain plus the cooldown reset.
            "DaisyMassageServices" => self.daisy_massage_services(),
            // `special ListMenu` (src/field_specials.c:1164-1255): the
            // list `VAR_0x8004` names goes up and the script's
            // `waitstate` holds until it answers (`VAR_RESULT` = the row,
            // `0x7F` on B). An id the port does not carry builds no list,
            // like the ROM's `default:` case.
            "ListMenu" => {
                let id = self.vars.get("VAR_0x8004");
                // Silph initializes data[7..8] from the elevator globals;
                // other fresh lists start at zero. Return resumes BADGES.
                self.list_menu_saved = None;
                self.script_list_arrows = None;
                if firered_data::list_menu::rows(id).is_some() {
                    self.script_list_arrows = Some(ScriptListArrows::new());
                    let (top,row) = if id==firered_data::list_menu::LISTMENU_SILPHCO_FLOORS {
                        self.elevator_list_position
                    } else { (0,0) };
                    self.script_overlay = Some(ScriptOverlay::ListMenu { cursor: top+row, top });
                } else {
                    self.vars.set("VAR_RESULT", firered_data::list_menu::ANSWER_CANCEL);
                }
            }
            // `DisplayBerryPowderVendorMenu` (src/berry_powder.c:113-126):
            // the vendor's own 8x3-tile window at (1, 1) showing the
            // player's powder — the exchange list then opens beside it.
            "DisplayBerryPowderVendorMenu" => self.powder_window = true,
            // `RemoveBerryPowderVendorMenu` (:128-134): it comes down with
            // the conversation's end.
            "RemoveBerryPowderVendorMenu" => self.powder_window = false,
            // `PrintPlayerBerryPowderAmount` (:108-111): the window's
            // amount is redrawn after a trade. The port draws it per
            // frame, so there is nothing to print — the state it reads is
            // `berry_powder`.
            "PrintPlayerBerryPowderAmount" => {}
            // `Script_TakeBerryPowder` (:77-88): pay the price in
            // `VAR_0x8004`; FALSE when the powder is short.
            "Script_TakeBerryPowder" => {
                let cost = self.vars.get("VAR_0x8004") as u32;
                let taken = self.berry_powder >= cost;
                if taken {
                    self.berry_powder -= cost;
                }
                self.vars.set("VAR_RESULT", u16::from(taken));
            }
            // `special ReturnToListMenu` (:1469-1478): the script came
            // back for another description — the same list, the cursor
            // where it was left.
            "ReturnToListMenu" => {
                if let Some((cursor, top)) = self.list_menu_saved {
                    self.script_list_arrows = Some(ScriptListArrows::new());
                    self.script_overlay = Some(ScriptOverlay::ListMenu { cursor, top });
                }
            }
            // party_menu_specials.c: the field task fades out before the
            // CHOOSE_AND_CLOSE picker; cancellation writes SLOT_CANCEL (7).
            "ChoosePartyMon" => {
                self.begin_native_script_party_choose(false, run.engine);
            }
            // `ChooseSendDaycareMon` (src/daycare.c:1556-1560 →
            // `ChooseMonForDaycare`): the day care's own "which one?"
            // page — the same machinery, and the chosen slot is what
            // `PutMonInRoute5Daycare` reads out of VAR_0x8004 (M768).
            "ChooseSendDaycareMon" => {
                self.begin_native_daycare_choose();
            }
            // `ShowDaycareLevelMenu` (src/daycare.c:1531-1549, M769): the
            // 17x5 window at (12, 1) listing the boarded pair (nickname +
            // the level their steps would buy) and EXIT; the answer rides
            // VAR_RESULT and the script's `waitstate` picks it up.
            "ShowDaycareLevelMenu" => {
                self.show_daycare_level_menu(run.engine);
            }
            // `SelectMoveDeleterMove` (src/party_menu_specials.c:44-49,
            // M771): `ShowSelectMovePokemonSummaryScreen` in
            // `PSS_MODE_FORGET_MOVE` — the summary's move page. The picked
            // slot lands in `gSpecialVar_0x8005` (`MAX_MON_MOVES` when
            // backing out). This script has **no** `waitstate` behind the
            // special — the ROM's `ShowSelectMovePokemonSummaryScreen`
            // installs the next main callback. The following fadescreen
            // still runs now; its palette predicate is polled on field return.
            "SelectMoveDeleterMove" => {
                self.begin_move_deleter(run.engine);
            }
            // `src/party_menu.c:5793-5812` with `VAR_0x8005` = the tutor
            // id: the same page tells the chosen mon the move.
            "ShowDiploma" => {
                self.diploma_shown = true;
                self.diploma = Some(DiplomaScreen::new(self.has_all_mons(), self.player_name.clone()));
            }
            "ChooseMonForMoveRelearner" => {
                self.begin_native_script_party_choose(true, run.engine);
            }
            "TeachMoveRelearnerMove" => {
                self.begin_move_relearner(run.engine);
            }
            "ChooseMonForMoveTutor" => {
                let tutor = self.vars.get("VAR_0x8005") as u8;
                self.begin_native_field_tutor(tutor);
                self.script_overlay = Some(ScriptOverlay::PartyPick);
                // The script may have faded the field before the party callback.
                // The menu/field handoff must restore its palette even when
                // the lead learns immediately and no selection page remains.
                if self.fade_level>0.0 {self.start_screen_fade("FADE_FROM_BLACK",0);}
            }
            "ChooseHalfPartyForBattle" => self.begin_native_party_choose(),
            // `src/trade_scene.c:2522-2525`: build the partner's mon from
            // the trade table (the level follows the mon you offer).
            "CreateInGameTradePokemon" => {
                let id = self.vars.get("VAR_0x8004");
                let slot = self.vars.get("VAR_0x8005") as usize;
                self.create_in_game_trade_mon(id, slot);
            }
            // `src/trade_scene.c:2774-2790`: the trade animation, then
            // the party swap (`CB2_InGameTrade`'s own end). The caption
            // buffers come from `TradeBufferOTnameAndNicknames`
            // (:1230-1253): `STR_VAR_1` the partner's OT, `STR_VAR_2` the
            // mon being sent, `STR_VAR_3` the one being received.
            "DoInGameTradeScene" => {
                let id = self.vars.get("VAR_0x8004");
                let slot = self.vars.get("VAR_0x8005") as usize;
                if let Some(trade) = firered_data::ingame_trades::TradeDb::load().get(id) {
                    let offered = self
                        .party
                        .get(slot)
                        .map(|m| m.display_name().to_string())
                        .unwrap_or_default();
                    self.script_strings[0] = trade.ot_name.clone();
                    self.script_strings[1] = offered;
                    self.script_strings[2] = trade.nickname.clone();
                }
                self.help.disable();
                self.script_overlay = Some(ScriptOverlay::Trade { id, slot, frame: 0 });
            }
            // `src/script_menu.c:1234-1288`: the destination list.
            "DrawStudioFerryDestinationMenu" => { self.script_overlay=Some(ScriptOverlay::StudioFerry{cursor:0,top:0}); }
            "DrawSeagallopDestinationMenu" => {
                let page = self.vars.get("VAR_0x8005") as u8;
                self.vars.set("VAR_RESULT", firered_data::multichoice::SCR_MENU_UNSET);
                self.script_overlay = Some(ScriptOverlay::Seagallop { page, cursor: 0 });
            }
            // `src/seagallop.c:174-177`: the crossing, `sSeag`'s warp at
            // its end.
            "DoSeagallopFerryScene" => {
                let origin=self.vars.get("VAR_0x8004");let destination=self.vars.get("VAR_0x8006");
                if firered_data::seagallop::dock(destination).is_none()
                    || ((origin>=11||destination>=11||firered_data::seagallop::has_authored_route(origin,destination))&&!self.ferry_route_available(origin,destination)) {
                    // Stale/dynamic authored destinations cannot resurrect a retired trip.
                    self.vars.set("VAR_RESULT",127);
                } else {
                    self.help.disable();
                    self.screen_fade = None;
                    self.fade_color = (0.0, 0.0, 0.0);
                    self.fade_level = 1.0;
                    self.field_fade_in = None;
                    self.script_overlay = Some(ScriptOverlay::Ferry { frame: 0 });
                }
            }
            // ── M577: the second special batch ──
            // Field specials install the naming callback; waitstate belongs
            // to the original caller, and nickname writes happen after exit.
            "ChangePokemonNickname" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                self.begin_field_naming(NameTarget::Party(slot), run.engine);
            }
            // `src/field_specials.c:1626-1649`: the same screen for the
            // boxed mon at `(VAR_MON_BOX_ID, VAR_MON_BOX_POS)`.
            "ChangeBoxPokemonNickname" => {
                let box_id = self.vars.get("VAR_MON_BOX_ID") as usize;
                let pos = self.vars.get("VAR_MON_BOX_POS") as usize;
                self.begin_field_naming(NameTarget::Boxed(box_id, pos), run.engine);
            }
            // `DrawWholeMapView` (`src/field_camera.c:93-97`): refill the
            // camera's BG buffers from the map grid — the ROM needs it
            // after a `setmetatile` so the changed blocks show. The port
            // draws the whole visible grid from the metatile data every
            // frame, so the effect is already there and this is a no-op
            // (the same reason a `setmetatile` needs no redraw here).
            "DrawWholeMapView" => {}
            "ShowBattleRecords" if self.vars.get("VAR_0x8004") != 0 => {
                let mut records = [firered_data::trainer_tower::MAX_TIME; 4];
                for (mode, frames) in &self.tower_records {
                    if *mode < records.len() { records[*mode] = *frames; }
                }
                self.screen_fade = None;
                self.field_fade_in = None;
                self.fade_color = (0.0,0.0,0.0);
                self.fade_level = 0.0;
                self.script_overlay = Some(ScriptOverlay::TowerRecords(
                    crate::trainer_tower_records::Screen::new(records)));
            }
            // `Script_IsFanClubMemberFanOfPlayer` (trainer_fan_club.c:
            // 213-221): the member's bit in the fan-club flags.
                            // `Script_BufferFanClubTrainerName` (trainer_fan_club.c:
            // 240-270): the fan's own name into `STR_VAR_1`. The ROM
            // reads the link-battle records first; the port has no link
            // play, so that buffer is always empty and the NPC names win
            // — the rival for most members, LT. SURGE and KOGA for the two
            // the records name (`BufferFanClubTrainerName`, :272-310).
            "Script_BufferFanClubTrainerName" => {
                const FANCLUB_MEMBER5: u16 = 4;
                const FANCLUB_MEMBER7: u16 = 6;
                let name = match self.vars.get("VAR_0x8004") {
                    FANCLUB_MEMBER5 => "LT. SURGE".to_string(),
                    FANCLUB_MEMBER7 => "KOGA".to_string(),
                    _ => self.rival_name.clone(),
                };
                self.script_strings[0] = name;
            }
            // `ShouldShowBoxWasFullMessage` (field_specials.c:1985-1995):
            // TRUE only once — and only when the mon did not land in the
            // box the player is looking at.
                            // `GetPCBoxToSendMon` (field_specials.c:1980-1983): the box
            // `SendMonToPC` last put a mon in (`sPCBoxToSendMon`, kept in
            // `VAR_PC_BOX_TO_SEND_MON` here).
                            // `StartLegendaryBattle` (src/battle_setup.c:349-373): the
            // scripted wild battle with native legendary setup: prepared
            // event mon, Blur, the species theme, AI flags and counters.
            "StartLegendaryBattle" => {
                if !self.start_scripted_legendary_battle() {
                    return ScriptFlow::Done;
                }
                run.wait = ScriptWait::Battle(String::new());
                return ScriptFlow::Wait;
            }
            "StartMarowakBattle" => {
                let Some((species, level)) = self.scripted_wild.clone() else {return ScriptFlow::Done;};
                if self.bag.count("SILPH_SCOPE")>0 {
                    // StartMarowakBattle creates the unveiled mother with
                    // fixed IV31, female gender and Serious nature.
                    let personality = loop {
                        let low=self.rng.next(0x1_0000);
                        let personality=low|(self.rng.next(0x1_0000)<<16);
                        if personality%25==12 && firered_data::pokedex::gender_of("MAROWAK",personality)==firered_data::pokedex::Gender::Female {break personality;}
                    };
                    let growth=self.pokedex.growth();
                    let moves=growth.initial_moveset_at_level("MAROWAK",30);
                    let mut mon=Mon::new_with_ivs(&self.pokedex,"MAROWAK",30,&moves,[31;6]);
                    mon.apply_personality(personality,&self.pokedex);self.stamp_mon_origin(&mut mon);
                    mon.shiny=mon.shiny_value()<8;
                    self.prepared_enemy_mon=Some(mon);
                }
                self.pending_marowak=true;
                self.legendary_battle=false;
                self.queue_field_wild_battle((species,level), true);
                run.wait=ScriptWait::Battle(String::new());
                return ScriptFlow::Wait;
            }
            "LoopWingFlapSound" => self.loop_wing_flap_sound(),
            "CreateEnemyEventMon" => self.create_enemy_event_mon(),
            "DoDeoxysTriangleInteraction" => self.deoxys_triangle_interaction(),
            "SetDeoxysTrianglePalette" => {} // draw_npc reads the saved stage's palette.
            // `GetPokedexCount` (src/prof_pc.c:23-35): seen into
            // `VAR_0x8005`, caught into `VAR_0x8006`, and the return value
            // is the national-dex answer. `VAR_0x8004` picks the Kanto
            // (1-151) or the national (1-386) count.
                            // `CountPartyNonEggMons` (src/pokemon_storage_system_menu.c:
            // 141-153).
                            // `DoesPlayerPartyContainSpecies` (src/field_specials.c:
            // 1767-1777): `VAR_0x8004` is a species id; eggs count too.
                            // `CalculatePlayerPartyCount` (src/pokemon.c:3743-3752).
                            // `IsNationalPokedexEnabled` (src/event_data.c:107-115): the
            // "upgraded" magic pair plus the flag.
                            // ── M578: the third special batch ──
            // `CloseLink` (src/link.c:419-...): tears the link connection
            // down. This port has no link play at all (no cable/wireless
            // transport), so the connection state it closes does not
            // exist here — the scripts' own follow-up (warping the link
            // room's attendant away) runs on.
            "CloseLink" => {}
            "HelpSystem_Enable" => self.enable_help_for_current_playback(),
            "HelpSystem_Disable" => self.help.disable(),
            // `src/fame_checker.c:1232-1246`: the page's pick state
            // (silhouette / coloured). The port has no Fame Checker
            // *screen*; the state is recorded for its own sake and the
            // notes say so.
            "UpdatePickStateFromSpecialVar8005" => {
                self.update_fame_pick_state();
            }
            // ── M767: the bicycle ──
            // `ForcePlayerOntoBike` (src/field_specials.c:99-105): the
            // Cycling Road's gates (Route16/Route18 `OnWarp`) put the
            // player onto the bike and force the song over, whether or not
            // they came in riding. The ROM only swaps the avatar when the
            // player is on foot; the port's `bike_riding` is that state.
            "ForcePlayerToStartSurfing" => {
                // The map's OnWarp requests the surf avatar without the
                // party-menu ShowMon/mount sequence. Its player is already
                // at the scripted current landing, not on a shore tile.
                self.force_surf_avatar();
            }
            "SeafoamIslandsB4F_CurrentDumpsPlayerOnLand" => {
                // Normal field play calls the same northward stop-surf
                // task as a shore exit. Quest Log playback remains outside
                // the current runtime (as with goto_if_questlog).
                self.create_stop_surf(Direction::Up);
            }
            "ForcePlayerOntoBike" => {
                if !self.bike_riding {
                    self.bike_riding = true;
                }
                self.saved_bgm = Some(firered_data::sfx::MUS_CYCLING);
                self.sfx.bgm(firered_data::sfx::MUS_CYCLING);
            }
            // ── M587: the fourth special batch ──
            // `StartOldManTutorialBattle` (src/battle_setup.c:301-308):
            // `CreateMaleMon(&gEnemyParty[0], SPECIES_WEEDLE, 5)` plus
            // `gBattleTypeFlags = BATTLE_TYPE_OLD_MAN_TUTORIAL` and a
            // slice transition. The port's wild-battle path builds the
            // male mon; the type flag selects the independent old-man
            // action/bag controller and guaranteed tutorial catch, and
            // the `waitstate` after the special picks the script back up
            // when the battle resolves.
            "StartOldManTutorialBattle" => {
                self.prepared_enemy_mon = Some(self.create_old_man_tutorial_mon());
                self.pending_encounter = Some(("WEEDLE".to_string(), 5));
                self.tutorial_battle = true;
                run.wait = ScriptWait::Battle(String::new());
                return ScriptFlow::Wait;
            }
            // `DoPokemonLeagueLightingEffect` (src/field_specials.c:
            // 2133-2158): the five Elite Four rooms and the champion's
            // room call it from `OnResume`, and the task walks that
            // room's own palette cycle. The port has no BG palette slot
            // to load (`LoadPalette(…, BG_PLT_ID(7), …)` /
            // `ApplyGlobalTintToPaletteSlot`), so it keeps the task's
            // *state* — which room's tables, which step, how many frames
            // left — and that is a named approximation.
            "DoPokemonLeagueLightingEffect" => {
                self.start_league_lighting();
            }
            // `RockSmashWildEncounter` (src/wild_encounter.c:446-462,
            // M773): the boulder's own roll. No smash table on the map, a
            // failed rate test, or a level the REPEL holds back each
            // answer FALSE and the script just releases the field; a pass
            // starts the battle and answers TRUE, which is what the
            // script's `waitstate` waits on. `TryGenerateWildMon(…,
            // WILD_AREA_ROCKS, WILD_CHECK_REPEL)` is the plain encounter
            // path's own order (rate → slot → level → repel), and the
            // roamer is *not* consulted (only `DoWildEncounter` does).
            "RockSmashWildEncounter" => {
                self.vars.set("VAR_RESULT", 0);
                if self.prepare_rock_smash_encounter() {
                    self.vars.set("VAR_RESULT", 1);
                    run.wait = ScriptWait::Battle(String::new());
                    return ScriptFlow::Wait;
                }
            }
            // `EnterColosseumPlayerSpot` (src/cable_club.c:964-972): seats
            // the player on the Colosseum's own spot and hands the frame
            // to the cable-club battle setup (`CreateTask_EnterCableClubSeat`
            // → `Task_StartWiredCableClubBattle`, which stops the script
            // context). This port has no link play at all — no cable or
            // wireless transport to seat a partner from — so, like
            // `CloseLink` (M578), there is nothing for it to open: the
            // scripts that call it run on and the world is untouched.
            "EnterColosseumPlayerSpot" => {}
            // The PC's screen (`special AnimatePcTurnOn` /
            // `AnimatePcTurnOff`, src/field_specials.c:212-330): the tile
            // the player faces takes the PC's own metatile — the player's
            // own machine for `gSpecialVar_0x8004` 1/2, the plain one for
            // 0 (include/constants/metatile_labels.h:5-6,74-75).
            "AnimatePcTurnOn" => self.start_pc_turn_on(),
            "AnimatePcTurnOff" => self.animate_pc_turn_off(),
            // `BedroomPC` / `PlayerPC` (src/player_pc.c:151-170): the item
            // storage screen (`CreatePCMenu`), which the script waits on
            // (`waitstate`).
            // `ShowBerryCrushRankings` (src/berry_crush.c:3189-3199): the
            // pressing-speed table the Cerulean house shows — a 24x13
            // window with the four saved records, A or B closes it
            // (`Task_ShowBerryCrushRankings` :3095-3190, M764).
            "ShowBerryCrushRankings" => {
                self.berry_rankings = true;
                run.wait = ScriptWait::Overlay;
                return ScriptFlow::Wait;
            }
            "BedroomPC" | "PlayerPC" => {
                self.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
                run.wait = ScriptWait::Overlay;
                return ScriptFlow::Wait;
            }
            // `SpawnCameraObject` / `RemoveCameraObject`
            // (src/field_specials.c:318-332): the scene's camera object —
            // `SpawnSpecialObjectEventParameterized(OBJ_EVENT_GFX_YOUNGSTER,
            // 8, LOCALID_CAMERA, …)` with `invisible = TRUE`, then
            // `CameraObjectSetFollowedObjectId` — becomes what the field
            // camera follows, so `applymovement LOCALID_CAMERA, …` pans the
            // view; `RemoveCameraObject` hands it back to the player and
            // deletes the object (M757).
            "SpawnCameraObject" => self.spawn_camera_object(),
            "RemoveCameraObject" => self.remove_camera_object(),
            // Original DoCredits switches the main callback; its following
            // waitstate remains stopped through the credits and SoftReset.
            "DoCredits" => self.start_credits_roll(),
            // `AnimateTeleporterHousing` / `AnimateTeleporterCable`
            // (src/special_field_anim.c:223-345): the Sea Cottage's two
            // teleporters, redrawn tile by tile with
            // `MapGridSetMetatileIdAt` — the housing alternates its light
            // and door every 16 frames for 13 states, the cable walks a
            // ball four tiles left (M757).
            "AnimateTeleporterHousing" => self.start_teleporter_anim(false),
            "AnimateTeleporterCable" => self.start_teleporter_anim(true),
            // ── M1054: the Safari Zone's own exit ── `ExitSafariMode`
            // (src/safari_zone.c:34-39) ends the visit: the
            // `FLAG_SYS_SAFARI_MODE` flag, the 30-ball count and the
            // 600-step counter all go back to zero. Two scripts run it,
            // and the port runs both from data now — the entrance house's
            // OnFrame rows after their own boxes
            // (`FuchsiaCity_SafariZone_Entrance/scripts.inc:6-52`) and
            // `SafariZone_EventScript_Exit`, which is what the step
            // counter's `TimesUp` line goes through
            // (data/scripts/safari_zone.inc:7-12, :24-29).
            "SavePlayerParty" => self.save_player_party_to_bank(),
            "LoadPlayerParty" => self.load_player_party_from_bank(),
            "ReducePlayerPartyToThree" => {
                if let Err(error) = self.reduce_player_party_to_three() {
                    self.note_script_gap(&error);
                    return ScriptFlow::Done;
                }
            }
            "EnterSafariMode" => self.enter_safari_mode(),
            "ExitSafariMode" => self.exit_safari(),
            // The names that only answer a value (M576): `special X` runs
            // them too. The ROM's own function is what stores the answer,
            // and the ones whose C code assigns `gSpecialVar_Result`
            // (`IsMonOTIDNotPlayers`, `IsSelectedMonEgg`,
            // `GetNumMovesSelectedMonHas`, …) have to write it on a plain
            // `special` as well — the table behind
            // `special_writes_result` is that very assignment list,
            // scanned out of the decomp (M771/M772). The rest either
            // answer through `specialvar VAR, X` or fill strings and other
            // vars (`BufferMonNickname`, the day care's `GetDaycareCost`)
            // and must *not* touch VAR_RESULT.
            name => {
                let value = match self.value_special(name) {
                    Some(v) => v,
                    None => return ScriptFlow::Done,
                };
                if firered_data::object_scripts::special_writes_result(name) {
                    self.vars.set("VAR_RESULT", value);
                }
            }
        }
        ScriptFlow::Continue
    }

    /// `specialvar` writes the function result to the caller's target variable.
    pub(super) fn execute_special_var_command(&mut self, run: &mut ScriptRun, arguments: &[&str]) -> ScriptFlow {
        let arg = |i: usize| arguments.get(i).copied().unwrap_or("");
        // `specialvar VAR, X` stores the special's return value in
        // **VAR** (`ScrCmd_specialvar`, src/scrcmd.c) — the harbor
        // scripts write `VAR_0x8006` this way (M576); older ones use
        // `VAR_RESULT`, which is what most of them still read.
        let target = arg(0);
        let value = match arg(1) {
            "OpenMuseumFossilPic" => u16::from(self.open_museum_fossil_picture()),
            "CloseMuseumFossilPic" => u16::from(self.hide_field_picture(field_picture_game::Kind::Fossil)),
            "StickerManGetBragFlags" => self.sticker_man_brag_flags(),
            // `BufferTMHMMoveName` (src/field_specials.c:2056-2066): a
            // TM/HM's own move goes into the first string var
            // (`gStringVar1` = `{STR_VAR_1}`) and the answer is TRUE;
            // anything else is FALSE and the buffer is left alone.
            // `Std_FindItem`'s pickup row is what reads it (M745):
            // "found a TM09! It contains …".
            "BufferTMHMMoveName" => {
                let teach = firered_data::ItemDb::shared()
                    .iter()
                    .nth(self.vars.get("VAR_0x8004") as usize)
                    .and_then(|d| d.teach.clone());
                match teach {
                    Some(mv) => {
                        // `gStringVar1` is the move's *name* — the
                        // pickup line is "found a TM09! It contains
                        // SCRATCH." (M858: this used to put the move's
                        // *description* there).
                        self.script_strings[0] =
                            crate::battle::move_label(&mv).to_string();
                        1
                    }
                    None => 0,
                }
            }
            // vs_seeker.c:1013-1020: the VS SEEKER marked the trainer,
            // or its rematch was already fought.
            // `Script_HasEnoughBerryPowder` (src/berry_powder.c:
            // 40-46): is the powder at least `VAR_0x8004`?
            "Script_HasEnoughBerryPowder" => {
                u16::from(self.berry_powder >= self.vars.get("VAR_0x8004") as u32)
            }
            // `WonderNews_GetRewardInfo` (`src/wonder_news.c:68-100`):
            // the berry reward the saved Wonder News entitles the
            // player to. The port has no Mystery Gift and no saved
            // Wonder News, which is exactly the ROM's own first
            // guard (`!IsMysteryGiftEnabled()`, :73-74) — the answer
            // is `NEWS_REWARD_NONE` and the man says so (M725).
            "WonderNews_GetRewardInfo" => 0,
            // `GetStarterSpecies` (`src/field_specials.c:1532-1535` →
            // `GetStarterSpeciesById` :1525-1530): the species
            // `VAR_STARTER_MON` names (0 Bulbasaur / 1 Squirtle /
            // 2 Charmander, include/constants/vars.h:98; anything else
            // is index 0, the ROM's own clamp).  The champion room's
            // scene is the one caller —
            // `PokemonLeague_ChampionsRoom_OnFrame`'s
            // `specialvar VAR_RESULT, GetStarterSpecies` +
            // `bufferspeciesname STR_VAR_1, VAR_RESULT` for OAK's own
            // congratulations line — and without it the whole label is
            // held out of the runnable set (M1067): the entry platform
            // is collision=1, so the scene is also what walks the
            // player off it. The answer is the native SPECIES_* id,
            // shared with bufferspeciesname and token_value.
            "GetStarterSpecies" => {
                self.pokedex.native_species_id(self.initial_partner_species()).unwrap_or(0)
            }
            // `GetPartyMonSpecies` (src/field_specials.c:524-527):
            // the species of `gPlayerParty[VAR_0x8004]`. An egg
            // answers the `SPECIES_EGG` sentinel — the same id
            // `token_value` gives the scripts' own compares, so
            // `goto_if_eq VAR_RESULT, SPECIES_EGG` holds for an egg and
            // never for a real mon (M722).
            "GetPartyMonSpecies" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                self.party
                    .get(slot)
                    .map(|m| self.pokedex.native_species_id(m.species_or_egg()).unwrap_or(0))
                    .unwrap_or(0)
            }
            // `GetLeadMonFriendship` (src/field_specials.c:163-178):
            // the *tier* (0-6) of the first non-egg party member's
            // friendship — Daisy's own switch reads exactly that
            // ladder (PalletTown_RivalsHouse/scripts.inc:78-96).
            "PlayerPartyContainsSpeciesWithPlayerID" => {
                let wanted = self.species_token("VAR_0x8004");
                u16::from(self.party.iter().any(|m|
                    m.species_or_egg() == wanted && m.ot_id == self.trainer_id))
            }
            "GetLeadMonFriendship" => {
                let friendship = self
                    .party
                    .iter()
                    .find(|m| !m.is_egg)
                    .map(|m| m.friendship)
                    .unwrap_or(0);
                match friendship {
                    255 => 6,
                    200..=254 => 5,
                    150..=199 => 4,
                    100..=149 => 3,
                    50..=99 => 2,
                    1..=49 => 1,
                    _ => 0,
                }
            }
            "ShouldTryRematchBattle" => {
                let base = run.last_trainer.clone().unwrap_or_default();
                let table = firered_data::rematches::NativeRematches::shared();
                let ready = self.trainer_rematches.get(self.rematch_local_id(run.owner)) != 0;
                let fought = self.defeated_trainers.iter().any(|id| id == &base);
                u16::from(table.row(&base).is_some() && (ready || fought))
            }
            // `GetRandomSlotMachineId` (field_specials.c:387-391):
            // `playslotmachine`'s argument, rolled per read (M580).
            "GetRandomSlotMachineId" => {
                crate::slot_machine::roll_machine_idx(&mut self.rng) as u16
            }
            // `InitElevatorFloorSelectMenuPos` (:931-1040): the row
            // the elevator's floor list opens on (M580).
            "InitElevatorFloorSelectMenuPos" => self.init_elevator_floor_select_menu_pos(),
            name => match self.value_special(name) {
                Some(v) => v,
                None => return ScriptFlow::Done,
            },
        };
        self.vars.set(target, value);
        ScriptFlow::Continue
    }
}
