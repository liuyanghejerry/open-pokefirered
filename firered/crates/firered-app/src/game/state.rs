use super::*;

pub struct FireRedGame {
    pub(crate) save_slot: crate::storage::SaveSlot,
    pub(crate) link: Box<crate::link_session::LinkSubsystem>,
    pub(super) touch_ui: Box<game_touch_ui::TouchUiState>,
    pub(super) navigation: Box<crate::navigation::Navigation>,
    pub(super) registry: MapRegistry,
    pub(super) map: GameMap,
    /// Native location.warpId, retained after walking away from the entrance.
    pub(super) location_warp_id: i8,
    pub(super) events: MapEvents,
    pub(super) player: SpriteSheet,
    pub(super) female_player: SpriteSheet,
    pub(super) camera: Camera,
    /// The player as a generic overworld actor (movement/facing/walk-state) — the
    /// shared engine layer. FireRed supplies only a collision view and its own
    /// GB-tile player draw (a *different* render backend than wuxia's WalkSprite,
    /// which is exactly what proves the actor is render-agnostic).
    pub(super) actor: OverworldActor,
    pub(super) player_facing_locked: bool,
    pub(super) player_inanimate: bool,
    pub(super) player_elevation: Option<firered_data::field_objects::FieldElevationSnapshot>,
    /// NPCs spawned from the current map's object events.
    pub(super) npcs: Vec<Npc>,
    /// Sprites used by the current map's NPCs: (asset name, sheet).
    pub(super) sprites: Vec<(String, SpriteSheet)>,
    /// Active dialogue (A-button interaction), if any.
    pub(super) dialogue: Option<Dialogue>,
    /// Imported encounter tables + pokedex.
    pub(super) encounters: EncounterTables,
    pub(super) pokedex: Pokedex,
    /// Encounter RNG (seedable for deterministic tests).
    pub rng: EncounterRng,
    pub(super) startup_timer: firered_data::startup::StartupTimer,
    pub(super) wild_encounter: firered_data::encounters::rate::WildEncounterState,
    pub(super) itemfinder: Option<itemfinder::Itemfinder>,
    pub(super) poke_flute: Option<poke_flute::Task>,
    pub(super) encounter_flute_message: Option<(u8, Dialogue)>,
    /// Player trainer id (decomp playerTrainerId): the OT word paired
    /// with a mon's personality in the shiny check (OT_ID_PLAYER_ID).
    /// Normal NEW GAME initializes this from shared Random and Timer1's
    /// saved lower half after Oak's departure.
    pub trainer_id: u32,
    /// gDifferentSaveFile: NewGameInitData sets this; Continue and the first
    /// save attempt clear it. Trainer IDs are not used to infer this flag.
    pub(super) different_save_file: bool,
    /// Behavior of the tile the player last stood on (for the grass-entering gate).
    pub(super) last_behavior: u16,
    /// The player's party (fixed starter for this core loop).
    pub party: Vec<Mon>,
    /// SaveBlock1.playerParty in RAM; separate from the live battle party.
    pub(super) saved_player_party: Vec<Mon>,
    /// gSelectedOrderFromParty is EWRAM and is not serialized.
    pub(super) selected_party_order: firered_data::party_battle_selection::SelectedPartyOrder,
    /// Level-up learns waiting for the player's slot pick
    /// (`gText_PkmnNeedsToReplaceMove` → the summary's
    /// `PSS_MODE_SELECT_MOVE`): (party index, move name).
    pub pending_learns: Vec<(usize, String)>,
    /// Legacy non-live/evolution lesson's HM refusal; live battles use Prompt.
    pub(super) battle_learn_hm_retry: bool,
    pub(super) battle_move_learning: bool,
    pub(super) native_battle_reshow: Option<Box<battle_reshow_game::Return>>,
    pub(super) native_battle_learn: Option<crate::live_battle_learn::Prompt>,
    /// The player's bag (persisted by save/load).
    pub bag: firered_data::Bag,
    /// Trainers already defeated (map trainers never rematch).
    pub defeated_trainers: Vec<String>,
    /// Object scripts of ground items already collected (persisted by save).
    pub picked_items: Vec<String>,
    /// Cut trees felled ("map:x:y" keys, persisted by save).
    /// Money (₽) — starts at 3,000 in a new game.
    pub money: u32,
    /// `gSaveBlock2Ptr->berryCrush.berryPowderAmount`: the BERRY CRUSH powder
    /// the vendor in Cerulean's house 5 exchanges (M726). Nothing in this
    /// port can raise it — Berry Crush is a wireless game — so it stays 0,
    /// which is what the vendor's own window shows.
    pub(super) berry_powder: u32,
    /// `gSaveBlock2Ptr->berryCrush.pressingSpeeds[4]` (M764): the four records
    /// the Cerulean house's rankings screen prints. Berry Crush is a wireless
    /// game (M726), so a solo save keeps zeros.
    pub(super) berry_speeds: [u16; 4],
    /// Persist the two wireless minigame best scores used by the local card.
    /// Their gameplay remains deferred; existing records must survive SAVE.
    pub(super) berry_picking_best: u16,
    pub(super) pokemon_jump_best: u16,
    pub(super) game_corner_scores: firered_data::save::GameCornerScores,
    pub(super) game_corner_window: game_corner_records::Window,
    /// `special ShowBerryCrushRankings`'s screen: up until A or B closes it.
    pub(super) berry_rankings: bool,
    /// `sBerryPowderVendorWindowId` (src/berry_powder.c:113-126): the
    /// vendor's 8x3-tile window at (1, 1) with the powder amount, up while
    /// his exchange list is.
    pub(super) powder_window: bool,
    /// Safari Zone visit state (paid entry + remaining steps).
    pub safari_active: bool,
    pub safari_steps: u32,
    // Task_WingFlapSound keeps elapsed/repeated counters; parameters remain
    // the live VAR_0x8004/8005 values, like the native field task.
    pub(super) wing_flaps: Vec<(u16,u16)>,
    /// Game Corner coins.
    pub coins: u32,
    /// Route 5 Day-Care slot.
    pub daycare: Option<firered_data::DaycareSlot>,
    /// Four Island's first slot is independent of Route 5.
    pub daycare_four_island: Option<firered_data::DaycareSlot>,
    /// Second Day-Care slot (Four Island breeding, DAYCARE_MON_COUNT=2).
    pub daycare2: Option<firered_data::DaycareSlot>,
    /// Legacy pre-generated pending egg; retained without rerolling old saves.
    pub daycare_egg: Option<firered_data::Mon>,
    pub daycare_breeding: firered_data::daycare::BreedingState,
    /// Last heal point (map, x, y) — the whiteout respawn target.
    pub last_heal: Option<(String, i32, i32)>,
    pub last_heal_id: Option<String>,
    pub last_heal_warp: firered_data::heal_locations::LastHealWarp,
    /// SaveBlock1.continueGameWarp and its independent one-use status.
    pub continue_game_warp: Option<firered_data::heal_locations::LastHealWarp>,
    pub continue_game_warp_status: bool,
    /// Lifetime steps; renewable items use their independent native save var.
    pub total_steps: u32,
    /// Lifetime frame counter — the ROM's play clock (play_time.c), read as
    /// whole hours by the fan club's decay (`TryLoseFansFromPlayTime`).
    pub play_frames: u64,
    /// Hall of Fame records.
    pub hall_of_fame: Vec<Vec<(String, u8)>>,
    pub trainer_card_photo: Option<Vec<(String, u32, bool)>>,
    pub hall_of_fame_records: Vec<Option<firered_data::hall_of_fame::HallOfFameTeam>>,
    /// Pokédex: seen / caught species ids.
    pub dex_seen: Vec<String>,
    pub dex_caught: Vec<String>,
    pub dex_personalities: firered_data::save::DexPersonalities,
    /// Independent SaveBlock2.pokedex.nationalMagic, not inferred from flags
    /// during live play. Legacy inference happens only in load_save.
    pub national_dex_magic: u8,
    /// One-time story flags ("master_ball", "lapras_given", ...). This is the
    /// port's *own* state table; every decomp `FLAG_*` name resolves through
    /// [`FireRedGame::flags`] first (M567).
    pub story_flags: Vec<String>,
    /// `gSaveBlock1Ptr->flags` (M567): the numeric flag store behind every
    /// `FLAG_*` name, including the object-visibility flags the map data
    /// carries. `story_flags` entries that spell a `FLAG_*` name (and the old
    /// `hidden:FLAG_*` markers) are folded in as the same state — see
    /// `has_flag`.
    pub flags: firered_data::flags::FlagSet,
    /// The `VAR_*` store (`setvar` / `compare` / `goto_if_eq` state — see
    /// `firered-data/src/vars.rs`): save-block vars (the whole
    /// `VAR_MAP_SCENE_*` family) persist across maps and saves, the temp block
    /// is saved for continue and wiped by map transitions (`ClearTempFieldEventData`,
    /// `src/event_data.c:49-56`).
    pub vars: firered_data::vars::VarStore,
    /// Repel steps remaining (decomp VAR_REPEL_STEP_COUNT).
    pub repel_steps: u32,
    /// RUNNING SHOES received (decomp FLAG_SYS_B_DASH): hold B to run.
    pub running_shoes: bool,
    /// FLAG_OPENED_START_MENU (0x2BE): set the first time the START menu
    /// opens. PalletTown's sign lady arms her scene off it
    /// (PalletTown/scripts.inc:16 `goto_if_unset FLAG_OPENED_START_MENU`).
    pub start_menu_opened: bool,
    /// FLAG_SYS_FLASH_ACTIVE, separate from the saved illumination level.
    pub flash_active: bool,
    pub(super) flash_screen: crate::field_flash::FlashScreen,
    pub(super) flash_menu: Option<field_flash_game::FlashMenu>,
    pub(super) flash_banner: Option<Box<crate::field_move_show_mon::ShowMon>>,
    pub(super) flash_player_pose: bool,
    pub(super) fly_flow: Option<field_fly_game::FlyFlow>,
    /// `PLAYER_AVATAR_FLAG_SURFING` (src/field_player_avatar.c): the player
    /// is on the water. The ROM raises it in `FldEff_UseSurf`/`StartSurfing`
    /// and drops it in `CreateStopSurfingTask` when the surfer steps back onto
    /// land; the port's water entry is its walk (M370), so the flag follows
    /// the tile the player arrives on. SURF's "You're already SURFING."
    /// (`PartyHasMonWithSurf` is FALSE while surfing) and WATERFALL's
    /// `IsPlayerSurfingNorth` both read it.
    pub surfing: bool,
    /// `FLDEFF_USE_SURF` in flight (M849): the toss, the show-mon beat and
    /// the jump onto the water, one `UseSurfEffect_*` step a frame.
    pub(super) surf_effect: Option<SurfFieldEffect>,
    /// The avatar is the surfer (`PLAYER_AVATAR_GFX_RIDE`): while it is up the
    /// player draws from `player_surf`'s riding pictures instead of the
    /// walking sheet.
    pub player_riding: bool,
    /// `FLDEFF_SURF_BLOB`'s sprite: the foam the surfer rides on, pinned to
    /// the tile the player is standing on once the effect is through.
    pub surf_blob: Option<SurfBlob>,
    /// `CreateStopSurfingTask`: the hop off the water, in flight.
    pub(super) stop_surf: Option<StopSurf>,
    /// `FLDEFF_USE_WATERFALL`'s own task, in flight.
    pub(super) waterfall: Option<WaterfallClimb>,
    /// OPTION text speed (0 SLOW / 1 MID / 2 FAST).
    pub text_speed: u8,
    /// The colour the open dialogue prints in — the speaker's own, from its
    /// sprite (`ContextNpcGetTextColor` -> `GetDialogBoxFontId`,
    /// menu_helpers.c:237-243, then `AddTextPrinterDiffStyle`'s palette table,
    /// new_menu_helpers.c:422-437). Signs and scripted scenes stay neutral.
    pub(super) speaker_color: firered_data::SpeakerColor,
    /// `VAR_TEXT_COLOR` (`gSpecialVar_TextColor`) as `textcolor` left it: the
    /// colour a script asked for, which `ContextNpcGetTextColor` returns
    /// *before* it looks at the speaker's sprite (field_specials.c:1548-1570).
    /// `None` is the ROM's `NPC_TEXT_COLOR_DEFAULT`.
    pub(super) text_color: Option<firered_data::SpeakerColor>,
    /// `sMsgIsSignpost` (src/script.c:39): the message box in front of the
    /// player is a *sign*'s, so `WindowFunc_DrawDialogueFrame` draws the grey
    /// plaque (`signpost` tiles in `SIGNPOST_PALETTE`) instead of the blue
    /// dialogue box. Set on every A press from the metatile the player faces
    /// (`MsgSetSignpost`, src/field_control_avatar.c:509) and cleared with the
    /// speaker colour (`ResetFacingNpcOrSignpostVars`, src/script.c:298).
    /// The script commands `signmsg` / `normalmsg` flip it live
    /// (`MsgSetSignpost`/`MsgSetNotSignpost`, :280-288).
    pub(super) msg_signpost: bool,
    /// `sMsgBoxIsCancelable` (`src/script.c:232-242`): the box may be
    /// dismissed by stepping away from it. `special SetWalkingIntoSignVars`
    /// arms it for a reading (`:260-264`), and `ScriptContext_SetupScript`
    /// clears it with every new script (`:347-351`).
    pub(super) msgbox_cancelable: bool,
    /// `gWalkAwayFromSignInhibitTimer`: frames left before the walk-away
    /// cancel arms — the ROM's 6 keep the step that opened the box from
    /// closing it in the same breath.
    pub(super) walkaway_inhibit: u8,
    /// `sMsgBoxWalkawayDisabled` (`special DisableMsgBoxWalkaway`, :245-248):
    /// this box must be read, no walking away.
    pub(super) msgbox_walkaway_disabled: bool,
    /// How long the last SE a text fired sounds, in frames (the `gSongTable`
    /// row's own length) — what the next `{WAIT_SE}` waits out.
    pub(super) last_se_frames: u32,
    /// OPTION battle animation on/off.
    pub battle_anim: bool,
    pub battle_style_set: bool,
    /// OPTION window frame type (0 = TYPE 1 … 9 = TYPE 10) — the save block's
    /// `optionsWindowFrameType`, mirrored into the window drawers'
    /// `USER_FRAME_TYPE` global (crate::battle::set_user_frame_type).
    pub frame_type: u8,
    /// Saved original option: HELP=0, LR=1, L=A=2.
    pub button_mode: u8,
    /// Global HELP owns callbacks without taking ownership of world data.
    pub(crate) help: Box<crate::help_system::HelpSystem>,
    pub(super) help_owner_key: Option<String>,
    pub(super) pending_help_effects: Vec<crate::help_system::Effect>,
    pub(super) help_outer_sound_frame_started: bool,
    /// Read-only save globals for the title owner; no field/map load occurs.
    pub(super) help_startup_save: Option<Box<crate::game::help_game::HelpStartupSave>>,
    pub(super) help_save_globals_loaded: bool,
    /// The tile's own forced movement (`ForcedMovement_*`): the direction it
    /// carries the player and the movement action's speed — a current sweeps
    /// north off Seafoam B4F's channel at MOVE_SPEED_FAST_2, a spin arrow at
    /// MOVE_SPEED_FAST_1, and MB_ICE (ForcedMovement_Slip →
    /// `PlayerWalkFast`) also at MOVE_SPEED_FAST_1. It takes precedence over
    /// held input until the ride ends on a tile of its own.
    pub(super) current_push: Option<(Direction, firered_data::movement::Speed)>,
    /// Cycling Road's downhill roll (`BikeInputHandler_Normal/Slope`,
    /// src/bike.c:56-147): standing the bike on a pull tile with no direction
    /// held (or Down) carries it south at MOVE_SPEED_FASTER. It is the bike
    /// handler's own decision, not a tile forced movement, so it rides the
    /// field's move and the pad stays live — a held direction climbs the slope
    /// instead, at the walking speed.
    pub(super) slope_roll: bool,
    /// The rider's own handler state (`gPlayerAvatar.acroBikeState`,
    /// src/bike.c:31-35): the SLOPE state is what makes the roll stick (the
    /// handler that reads no `B`) and the TURNING beat what a pad direction
    /// the bike does not face costs before the move.
    pub(super) bike_state: BikeState,
    /// The current push came from a spin arrow (`PlayerGoSpin`): the forced
    /// step runs at `MOVE_SPEED_FAST_1`, the running speed
    /// (src/event_object_movement.c:7746-7760, the speed table at :158-164).
    pub(super) spin_push: bool,
    /// Pokémon Tower 5F purified zone (VAR_TEMP_1): the 3x3 zone heals the
    /// party once per crossing; the exit ring re-arms it.
    /// Dynamic warp origin (decomp gSaveBlock1Ptr->dynamicWarp): set when
    /// entering a MAP_DYNAMIC warp map (elevators); the elevator's return
    /// warp goes back here. Persisted so save/load mid-elevator works.
    pub dynamic_warp_origin: Option<(String, i32, i32)>,
    pub(super) dynamic_warp_origin_id: Option<i8>,
    /// Pushed Strength boulders (persisted; spawn-time overrides).
    pub boulder_moves: Vec<firered_data::BoulderMove>,
    /// The new-species registration screen is up (`DexScreen_RegisterMonTo
    /// Pokedex`, M818): the field menu is showing its Pokédex page.
    pub(super) dex_entry_open: bool,
    /// …and the box that line named, so the placement lands in the same one
    /// (`SendMonToPC`'s search runs twice — once for the sentence, once here).
    pub(super) pending_catch_box: Option<usize>,
    /// The push in flight (M810): the boulder is mid-step, the landing has not
    /// happened yet. Transient like the ROM's task.
    pub(super) boulder_push: Option<BoulderPush>,
    /// Independent ground-impact dust sprites (`FLDEFF_DUST`, M810).
    pub(super) dust: Vec<DustPuff>,
    /// The tall grass rustles in flight (`FLDEFF_TALL_GRASS`, M995): one per
    /// object event that is stepping into (or has just landed on) a tall
    /// grass tile. The ROM keeps them in `gSprites` and stops each from its
    /// own callback; the port keeps the list and ticks it.
    pub(super) grass_rustles: Vec<GrassRustle>,
    pub(super) field_shadows: Vec<FieldShadow>,
    pub(super) ground_sprites: Box<ground_sprites::GroundSprites>,
    pub(super) object_has_shadow: [bool; 16],
    /// Logical current/previous coordinates of an active translating action.
    pub(super) object_movement_coords: [Option<((i32, i32), (i32, i32))>; 16],
    pub(super) field_shadow_callbacks: [bool; 64],
    pub(super) field_dust_callbacks: [bool; 64],
    pub(super) field_grass_callbacks: [bool; 64],
    pub(super) field_callback_cursor: Option<u8>,
    /// The player's walk-in-place while a boulder is pushed (M810): the
    /// direction it faces and the frames left.
    pub(super) player_in_place: Option<(Direction, u32)>,
    /// The field move's "show mon" beat in flight (M814).
    pub(super) show_mon: Option<ShowMonEffect>,
    pub(super) sweet_scent: Option<crate::sweet_scent::Effect>,
    pub(super) quest_log: Box<firered_data::quest_log::SceneBank>,
    pub(super) quest_log_recording: Option<crate::quest_log::RecordingScene>,
    pub(super) quest_log_event_policy: crate::quest_log::EventPolicy,
    pub(super) quest_log_arrival_pending: bool,
    pub(super) quest_log_playback: Option<Box<crate::quest_log_playback::QuestLogPlayback>>,
    pub(super) quest_log_field: quest_log_game::PlaybackField,
    pub(super) teachy_tv: Option<Box<teachy_game::TeachyOwner>>,
    /// Rock-Smashed rocks ("map:x:y" keys, persisted).
    /// Vermilion Gym trash-can puzzle: the (SWITCH1_ID, SWITCH2_ID) can
    /// indices for the current visit (decomp SetVermilionTrashCans,
    /// field_specials.c:552). These live in VAR_TEMP_0/1, so they are
    /// re-rolled on every gym entry while the lock is unsolved and are
    /// deliberately not part of the save.
    pub(super) vermilion_switches: (u8, u8),
    /// The MOVE DELETER's pending confirmation: (member, slot) whose move is
    /// about to be forgotten.
    pub(super) pending_delete: Option<(usize, usize)>,
    /// What a live YES/NO row is asking about (decomp `msgbox …, MSGBOX_YESNO`):
    /// the Cinnabar Gym quiz doors, or the item-chain conversations.
    pub(super) pending_choice: Option<ChoiceAction>,
    /// A trainer battle queued behind the current message box (a wrong
    /// Cinnabar quiz answer hands over the room's trainer, decomp
    /// QuizNIncorrect → Battle…).
    pub(super) pending_trainer_after_dialogue: Option<String>,
    /// The row and scroll a `ListMenu` answer left behind: the ROM keeps the
    /// suspended task's cursor and `ReturnToListMenu` resumes it
    /// (`src/field_specials.c:1469-1478`, M724).
    pub(super) script_list_menu: script_list_menu::Menu,
    pub(super) multichoice_special_wait: script_multichoice::SpecialWait,
    pub(super) elevator_list_position: (usize, usize), // original sElevatorScroll / sElevatorCursorPos
    /// A `msgbox` whose script runs `special ChoosePartyMon` next: the party
    /// page opens once the box is closed (the NAME RATER's step, m479).
    pub(super) pending_party_pick: Option<crate::battle::PartyPick>,
    /// The MOVE DELETER's chosen member, waiting for its "Which move should
    /// be forgotten?" box to close before the summary opens.
    pub(super) pending_deleter_move: Option<usize>,
    /// Compatibility state for handwritten MOVE MANIAC content. Original
    /// script specials own their state in native_move_relearner instead.
    pub(super) maniac_pick: Option<usize>,
    pub(super) maniac_list: Vec<String>,
    /// The move the handwritten MOVE MANIAC is about to teach,
    /// and the one it just taught (the payment follows the learn).
    pub(super) pending_maniac: Option<(usize, String)>,
    /// The maniac's "Which move should be forgotten?" line is up: its dismissal
    /// opens the summary's forget page (`MENU_STATE_PRINT_WHICH_MOVE_PROMPT`).
    pub(super) pending_maniac_summary: bool,
    pub(super) pending_wall_town_map: bool,
    pub(super) maniac_learned: Option<(usize, String)>,
    /// A woken SNORLAX battle just ran: on a win or a flee it "returns to the
    /// mountains" (EventScript_FoughtSnorlax).
    pub(super) pending_snorlax_aftermath: bool,
    /// Tileset animation tables (src/tileset_anims.c) and the phase of every
    /// tileset currently on screen. The ROM animates the *loaded* tileset in
    /// VRAM, which the current map and its connected neighbours all draw
    /// from; the port keeps a decoded copy of the tiles per map (the current
    /// map is itself a clone), so the phase is keyed by tileset and every
    /// visible copy is written each frame (M592: Pallet Town's southern water
    /// — Route 21's copy of the same tileset — sat still).
    pub(super) tileset_anims: firered_data::tileset_anims::Anims,
    pub(super) tileset_anim_counters: std::collections::HashMap<String, u16>,
    pub(super) return_field_tileset_copies: Vec<(String, usize, [u8; 64])>,
    /// Pokémon Center PC: boxed monsters and deposited items.
    /// The 14-box PC storage (decomp struct PokemonStorage); the cursor
    /// is the box the terminal currently shows.
    pub pc_boxes: Vec<firered_data::save::PcBox>,
    pub pc_box_cursor: usize,
    /// Original module-static sDepositBoxId: retained within a storage session
    /// and its Summary/name reopening, reset on fresh entry, never saved.
    pub(crate) pc_deposit_box: u8,
    /// Native Bag/TM/Pouch navigation shared by Shop, Party and Storage.
    /// Runtime-only globals, independent of saved item quantities.
    pub(crate) bag_menu_memory: crate::storage_item_bag::BagMemory,
    pub pc_items: firered_data::Bag,
    /// Open PC terminal, if any.
    pub pc_menu: Option<PcMenu>,
    pub(super) field_pc: pc_field::FieldPc,
    pub(super) native_mailbox: Option<Box<mailbox_game::MailboxHost>>,
    pub(super) native_mail_manager: crate::mailbox::controller::Manager,
    pub(super) native_party_mail_take: Option<Box<party_mail_game::PartyMailHost>>,
    pub(super) native_party_item_give: Option<Box<party_item_give::PartyItemGive>>,
    pub(super) native_party_bag_parent: Option<Box<party_bag_game::PartyBagHost>>,
    pub(super) native_field_tutor: Option<Box<field_tutor_game::FieldTutorHost>>,
    pub(super) native_party_choose: Option<Box<party_choose_game::PartyChooseHost>>,
    pub(super) native_move_relearner: Option<Box<move_relearner::native::Host>>,
    pub(super) native_move_deleter: Option<Box<move_deleter::MoveDeleter>>,
    pub(super) field_naming: Option<Box<field_naming::FieldNaming>>,
    pub(super) caught_naming: Option<Box<caught_naming::CaughtNaming>>,
    #[cfg(test)]
    pub(super) field_tutor_task_trace: Vec<serde_json::Value>,
    /// Parent callback/Party metadata snapshot. Navigation is read through
    /// native_bag_context(), whose authority is bag_menu_memory above.
    pub(super) native_party_bag_memory: crate::party_bag_parent::Context,
    pub(super) native_party_give_origin: Option<crate::party_bag_parent::GiveOrigin>,
    /// The Poké Center's healing animation, when it is running.
    pub poke_heal: Option<PokeHeal>,

    /// Departure caller ownership; original counters live in shared tasks.
    pub(super) ss_anne: SsAnneDeparture,
    pub(super) ss_anne_sprites: Vec<ss_anne_scene::DepartureSprite>,
    /// Open Game Corner prize counter, if any.
    pub prize_menu: Option<PrizeMenu>,
    /// Open Game Corner coin counter, if any (`…_EventScript_CoinsClerk`).
    pub coin_counter: Option<CoinCounter>,
    /// The rooftop vending machines (`…_EventScript_VendingMachine`).
    pub vending: Option<VendingMachine>,
    /// Running `applymovement`s (M560): several may be in flight at once —
    /// the ROM applies the guide's walk and the player's in the same instant
    /// and `waitmovement 0` waits for the last — and the field input is held
    /// off until every one of them has reached its `step_end`.
    pub movements: Vec<MovementTask>,
    pub(super) last_movement_local_id: u16,
    pub(super) object_slots: [Option<ObjectSlotOwner>; 16],
    pub(super) field_sprite_slots: [Option<FieldSpriteOwner>; 64],
    pub(super) object_sprite_ids: [Option<u8>; 16],
    /// Sprite-owned table number: creation starts at 0; only ground callbacks update it.
    pub(super) object_subsprite_tables: [u8;16],
    /// Separate Sprite bits: OFF=0, ON=1, IGNORE_PRIORITY=2.
    pub(super) object_subsprite_modes: [u8;16],
    pub(super) fixed_sprite_priorities: [Option<FixedObjectSpritePriority>;16],
    pub(super) object_priority_ground_pending: [bool;16],
    pub(super) camera_helper_sprite: Option<u8>,
    pub(super) camera_followed_sprite: Option<u8>,
    pub(super) teachy_camera: Box<crate::teachy_camera::TeachyCamera>,
    pub(super) warp_arrow_sprite: Option<u8>,
    pub(super) object_slot_generation: [u64; 16],
    pub(super) object_held: [Option<HeldMovement>; 16],
    pub(super) native_script: Box<native_script_game::NativeScript>,
    pub(super) native_field_message: Box<field_message_game::FieldMessageBox>,
    pub(super) legacy_field_text:legacy_field_message_game::LegacyFieldText,
    pub(super) native_movement_programs: Box<script_movement_game::Programs>,
    pub(super) native_held_actions: Box<[Option<script_movement_game::HeldAction>;16]>,
    pub(super) native_inactive_object_frozen: [bool;16],
    /// ObjectEvent.playerCopyableMovement, preserved even in retired slots.
    /// Independent of sprite animation number, picture and held action ID.
    pub(super) object_copyable_movements: [u8; 16],
    /// Retired physical slots retain Quest Log identity and persistent flags.
    /// None means unavailable exact state, including legacy Continue slots.
    pub(super) quest_log_object_components: Box<[Option<firered_data::quest_log_objects::ObjectState>;16]>,
    /// ObjectEvent pause backups survive unfreeze and inactive slot retirement.
    pub(super) object_animation_pause_backups: [firered_data::object_events::AnimationPause;16],
    /// Live Sprite affineAnimPaused, separate from the retained ObjectEvent bit.
    pub(super) object_affine_paused: [bool;16],
    pub(super) object_jump_landing_disabled: [bool;16],
    pub(super) object_offscreen: [bool;16],
    pub(super) object_invisible: [bool;16],
    pub(super) object_sprite_invisible: [bool;16],
    pub(super) object_invisible_type_started: [bool;16],
    pub(super) object_ground: [firered_data::object_ground::GroundState;16],
    pub(super) object_coordinates: [firered_data::object_coordinates::ObjectCoordinates;16],
    pub(super) object_animation_control: [firered_data::object_animation_control::AnimationControl;16],
    pub(super) object_animation_callback_started: [bool;16],
    pub(super) player_forced_movement_active: bool,
    pub(super) object_ground_spawn_pending: [bool;16],
    pub(super) object_ground_jump_finished: [bool;16],
    // Recreated sprites start independently of saved ObjectEvent.offScreen.
    pub(super) object_sprite_offscreen: [bool;16],
    pub(super) object_visibility_callbacks: [bool;16],
    /// Native task data stores 16 object IDs plus a finished bitmask. Finished
    /// registrations keep their slot until release or same-object reuse.
    // Read-only projection retained for old tests; no production execution reads it.
    #[cfg(test)]
    pub(super) script_movement_slots: [Option<ScriptMovementRegistration>; 16],
    pub(super) object_pool_epoch: u64,
    /// Native gSelectedObjectEvent is a slot number, surviving slot reuse.
    pub(super) selected_object_slot: usize,
    /// `LockPlayerFieldControls` / `UnlockPlayerFieldControls`
    /// (src/overworld.c:648-660): a script's `lock` / `lockall` freezes the
    /// player's controls until the matching `release` / `releaseall`. The ROM
    /// scripts pair them (a `msgbox` screen usually locks first and releases
    /// last), while background scripts — the map's `ON_FRAME` checks, the
    /// record signs — run with the player still free, so this is the flag the
    /// field reads; `script_run.is_some()` alone is too broad. The port can
    /// abort a script on a command it does not model, and that abort path
    /// clears the lock so a half-run script cannot freeze the game for good.
    pub script_lock: bool,
    // CB1 installs contexts; CB2 runs them once before RunTasks.
    pub(super) cb1_script_setup_only: bool,
    /// Selected actor bookkeeping for the lock task; actual freezing belongs
    /// to each active object, including objects already midway through a step.
    pub script_lock_owner: Option<usize>,
    /// RunScriptImmediately's independent map context never ends the field lock.
    pub(super) immediate_script_context: bool,
    /// SaveBlock1 destination coordinates are available before object spawn.
    pub(super) transition_player_coords: Option<(i32, i32)>,
    pub(super) tileset_anim_gen: u32,
    pub script_lock_all: bool,
    /// A cutscene's remaining steps (M560): the hand-written scenes are the
    /// ROM's `msgbox` / `applymovement` / `waitmovement` / `removeobject`
    /// chains, so they run off this little queue.
    pub cutscene: Option<Cutscene>,
    /// The player's forced step direction while a cutscene walk runs (the
    /// actor's own step animation; cleared on arrival).
    pub player_script_dir: Option<Direction>,
    /// A scripted `player_run_*` is in flight: the actor runs instead of
    /// walking (`StartRunningAnim`, src/event_object_movement.c:5333-5337).
    pub player_script_run: bool,
    /// A ledge hop in flight (`PlayerJumpLedge`): pixels + the `sJumpY_High`
    /// arc, with the buttons off until it lands.
    pub ledge_hop: Option<LedgeHop>,
    /// A scene's own door animation (`opendoor`/`closedoor` without a warp).
    pub scene_door: Option<SceneDoor>,
    /// `special SpawnCameraObject` (src/overworld.c): the field camera stops
    /// following the player for the rest of the scene.
    pub camera_locked: bool,
    /// The scene's own camera object: `SpawnCameraObject` spawns an invisible
    /// object event at the player's tile and points the camera at it
    /// (src/field_specials.c:318-323), so `applymovement LOCALID_CAMERA, …`
    /// pans the view. This mirrors the selected camera event's pixel position;
    /// other map-local cameras remain in camera_events.
    pub camera_object: Option<(f32, f32)>,
    /// Metadata mirrored from the selected camera event for field consumers.
    /// Persistent per-instance state is held by camera_events.
    pub(super) camera_object_map: Option<String>,
    pub(super) camera_object_home: (i32, i32),
    pub(super) camera_object_facing: Direction,
    pub(super) camera_events: Vec<CameraEventState>,
    /// Index mirrored by camera_object, independently of camera_locked.
    pub(super) camera_event: Option<usize>,
    /// The Sea Cottage's teleporter animation task
    /// (`AnimateTeleporterHousing` / `AnimateTeleporterCable`,
    /// src/special_field_anim.c:223-345): which tiles are being redrawn and how
    /// far the task has come (M757).
    pub teleporter_anim: Option<TeleporterAnim>,
    /// Frames a `CutsceneStep::Delay` still owes.
    pub cutscene_delay: u32,
    /// `gDisableMapMusicChangeOnMapLoad = 2` (src/hall_of_fame.c:703): the next
    /// `enter_map` leaves the music alone (the credits warp).
    pub keep_music_on_map_load: bool,
    /// The object script running right now (M565).
    pub script_run: Option<ScriptRun>,
    pub(super) studio_scene_draft: Option<std::sync::Arc<studio_scene_preview::DraftScene>>,
    pub(super) studio_scene_error: Option<String>,
    pub(super) script_trace: Option<std::collections::VecDeque<serde_json::Value>>,
    pub(super) script_trace_watch: Vec<String>,
    pub(super) script_trace_sequence: u64,
    pub(super) script_trace_branch: Option<bool>,
    pub(super) script_debug_paused: bool,
    pub(super) script_debug_step: bool,
    pub(super) script_debug_advance: Option<(&'static str, usize)>,
    pub(super) script_debug_skip_breakpoint: bool,
    pub(super) script_breakpoints: Vec<(String, String, usize)>,
    /// The script string buffers `gStringVar1..3` (`src/scrcmd.c:1588-1596`):
    /// the `buffer*` commands fill them and a message's `{STR_VAR_n}` prints
    /// them (M574). Scratch, like the reference's own: not saved.
    pub(super) script_strings: crate::script_strings::ScriptStrings,
    /// `gSaveBlock2Ptr->gameStats` (M574): the counters `incrementgamestat` /
    /// `getgamestat` touch, on top of the port's own one-off tallies.
    pub game_stats: firered_data::game_stats::GameStats,
    /// `setfieldeffectargument`'s slots (M574) — the field effect a script asks
    /// for reads them (`gFieldEffectArguments`).
    pub(super) field_effect_args: std::collections::BTreeMap<u16, u16>,
    /// A button went down this frame (`waitbuttonpress`).
    pub(super) frame_button_pressed: bool,
    /// This frame's just-pressed buttons (the `multichoice` menu reads the
    /// edges itself, M575).
    pub(super) frame_buttons: Vec<GbButton>,
    /// The script's `multichoice` menu while it is up (M575).
    pub multichoice: Option<ScriptMultichoice>,
    pub(super) studio_interface: Option<crate::studio_ui::InterfaceState>,
    /// Script picture resources; their priority80 tasks live in FieldTasks.
    pub(super) field_pictures: Box<field_picture_game::FieldPictures>,
    pub(super) daycare_level_menu: daycare_level_menu::Menu,
    /// The `lose_text` the running `trainerbattle` carried — handed to the
    /// battle when it starts (M693).
    pub(super) pending_defeat_text: Option<String>,
    pub(super) trainer_common: Option<Box<trainer_common_game::Context>>,
    /// The `victory_text` a `trainerbattle_earlyrival` carried: the line the
    /// rival says when the *player* loses (`sTrainerVictorySpeech`, M704).
    pub(super) pending_victory_text: Option<String>,
    /// `showmoneybox x, y` (M578): the purse rides the visit until
    /// `hidemoneybox` (the ROM's `DrawMoneyBox` window at (x + 1, y + 1)).
    pub money_box: Option<(i32, i32)>,
    /// `showcoinsbox x, y` (M578): the coins box's own spot.
    pub coins_box: Option<(i32, i32)>,
    /// `gBattleOutcome` (M576): what the last battle ended as. `GetBattleOutcome`
    /// reads it back for the scripts' `B_OUTCOME_*` switches
    /// (`src/field_specials.c:153`).
    pub battle_outcome: u8,
    /// A *lost* battle that still lets the event script which was waiting on
    /// it continue: `CB2_EndTrainerBattle`'s two non-whiteout branches — the
    /// early rival's `RIVAL_BATTLE_HEAL_AFTER` and the Trainer Tower's lost
    /// scene (its own script warps the player out). Everywhere else a loss
    /// whites out and the waiting script is gone, so `ScriptWait::Battle`
    /// must not run its next statement (M591: losing to Misty still handed
    /// over TM03 through her `goto_if_unset FLAG_GOT_TM03_FROM_MISTY` tail).
    pub(super) battle_loss_keeps_script: bool,
    /// The overlay a `special` opened for the running script (M576): the
    /// script's `waitstate` holds until it closes (`ScriptContext_Stop` +
    /// the overlay's exit callback calling `ScriptContext_Enable`).
    pub(super) script_overlay: Option<ScriptOverlay>,
    /// `CreateInGameTradePokemon`'s build (M576) — the mon the trade scene
    /// hands over at its end (`gEnemyParty[0]` in the ROM).
    pub(crate) trade_mon: Option<super::npc_services::InGameTrade>,
    /// Test-only single-statement override (M578): the executor takes this
    /// instead of the asset's next statement when a test sets it, so a command
    /// whose scripts are not reachable yet can still be driven through the
    /// real dispatch. The real path never sets it.
    #[cfg(test)]
    pub(super) stub_stmt: Option<firered_data::object_scripts::Stmt>,
    /// The Fame Checker's per-person pick state (M576,
    /// `gSaveBlock1Ptr->fameChecker[].pickState`): 1 silhouette, 2 coloured.
    pub(super) native_fame_checker: Option<Box<super::fame_checker_game::FameOwner>>,
    pub fame_checker_bank: Box<firered_data::fame_checker_bank::Bank>,
    pub fame_pick_state: std::collections::BTreeMap<String, u16>,
    /// The move-tutor lesson riding through the summary's select-move page
    /// (M576): its answer goes back to the script's `VAR_RESULT`.
    pub(super) pending_tutor_learn: bool,
    /// `GAME_STAT_JUMPED_DOWN_LEDGES` (include/constants/game_stat.h:47,
    /// id 43): bumped in `CheckForObjectEventCollision` where the collision
    /// resolves to `COLLISION_LEDGE_JUMP` (src/field_player_avatar.c:573-576).
    pub ledges_hopped: u32,
    /// How far up the screen the player's jump arc has it (`sJumpY_*`).
    pub player_jump_z: i32,
    /// An object's emote bubble: who, which emote, and how far into its
    /// 60-frame animation it is (`firered_data::emotes::Emote::LIFETIME`).
    pub npc_emote: Option<(Option<usize>, firered_data::emotes::Emote, u32)>,
    pub(super) vs_seeker_emotes: Vec<((u8, u16), firered_data::emotes::Emote, u32)>,
    // Native icons retain local ID and map, then resolve the active object every frame.
    pub(super) emote_object: Option<(u8, u16)>,
    /// The rooftop's thirsty girl and her "give her which drink?" list.
    pub thirsty_girl: Option<ThirstyGirl>,
    /// The fan club's first-fans scene is playing: its closing box is what
    /// sets `VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB` to 2
    /// (`…_EventScript_MeetFirstFans`, scripts.inc:63-66).
    pub pending_fan_club_meet: bool,
    /// The slot machine the player is sitting at, if any
    /// (`playslotmachine`, src/slot_machine.c; M525).
    pub slots: Option<Box<crate::slot_machine::SlotMachine>>,
    pub(super) slot_machine_callback_started: bool,
    pub(super) slot_machine_callbacks: u64,
    pub(super) slot_machine_return: Option<slot_machine_game::SlotsFieldReturn>,
    /// The BERRY POUCH screen, if it is up (`InitBerryPouch`).
    pub pouch: Option<PouchMenu>,
    /// The MAIL read view, if it is up (`ReadMail`).
    pub mail_view: Option<MailView>,
    pub(super) native_mail_view: Option<Box<mail_game::NativeMailView>>,
    /// The EASY CHAT write-mail screen, if it is up (`DoEasyChatScreen`).
    pub easy_chat: Option<Box<MailWrite>>,
    pub(super) pending_mail_give: Option<mail_game::MailGive>,
    /// The trainer-card profile's own Easy Chat screen (M742): the Pewter
    /// Center's "Mystery Event Club" woman runs `Common_ShowEasyChatScreen`
    /// with `VAR_0x8004 = EASY_CHAT_TYPE_PROFILE`, which is the same picker as
    /// the mail's with **four** fields (`sEasyChatScreenTemplates`'s profile
    /// row: `numColumns 2 × numRows 2`, src/easy_chat_2.c:310-320 —
    /// `TRAINER_CARD_PROFILE_LENGTH` is 4) and a different destination —
    /// `gSaveBlock1Ptr->easyChatProfile`.
    pub(crate) profile_chat: Option<Box<easy_chat_field::FieldEasyChat>>,
    /// How many words `profile_chat` writes (the profile template's
    /// `numColumns * numRows`, src/easy_chat_2.c:429).
    pub profile_count: usize,
    /// End-credits roll in progress (decomp DoCredits; transient).
    pub credits: Option<Box<CreditsScreen>>,
    pub(super) authored_credits: Option<Box<AuthoredCreditsScreen>>,
    /// The Hall of Fame takes over the callback before the exterior finale.
    pub(crate) hall_of_fame_screen: Option<Box<crate::hall_of_fame::HallOfFameScreen>>,
    pub(crate) hall_of_fame_pc: Option<crate::hall_of_fame_pc::HallOfFamePc>,
    pub(super) hall_of_fame_pc_pending: bool,
    pub(super) hall_of_fame_pc_resume_choice: Option<u16>,
    /// CB2_ReturnToField dispatch(-1), Local0..4, then the field fade(5).
    pub(super) hall_of_fame_pc_return: Option<(i8, Option<crate::fade::PaletteFade>)>,
    pub(crate) pokedex_screen: Option<Box<crate::pokedex_screen::PokedexScreen>>,
    pub(super) pokedex_entry: Option<crate::fade::PaletteFade>,
    pub(super) pokedex_entry_visible: (u8, u8),
    pub(super) pokedex_return: Option<pokedex_game::PokedexFieldReturn>,
    pub(crate) trainer_card: Option<Box<crate::trainer_card::TrainerCard>>,
    pub(super) trainer_card_entry: Option<crate::fade::PaletteFade>,
    pub(super) trainer_card_return: Option<trainer_card_game::TrainerCardFieldReturn>,
    pub(super) restored_field_coeffs: Option<(u8, u8)>,
    /// SoftReset(RESET_ALL) is consumed by the native/web title owner.
    pub(super) soft_reset_requested: bool,
    /// Unit tests observe the exact forced-save payload without touching the
    /// user's fixed slot. Actual backend writes are checked in private native
    /// working directories and isolated browser storage.
    #[cfg(test)]
    pub(super) hof_test_saves: Vec<String>,
    #[cfg(test)]
    pub(super) hof_test_save_outcomes: std::collections::VecDeque<Result<(), String>>,
    /// Double battle in progress (BATTLE_TYPE_DOUBLE; transient).
    pub double_battle: Option<Box<DoubleBattle>>,
    /// Trainer Tower run in progress (challenge/floor/clock).
    pub tower: Option<firered_data::trainer_tower::TowerChallenge>,
    /// Volatile gMain.vblankCounter1 binding; distinct from saved run flags.
    pub(super) tower_timer_running: bool,
    /// Best clear time (frames, 60 fps — `TRAINER_TOWER.bestTime`) per
    /// challenge mode index (`gSaveBlock1Ptr->trainerTower[]`).
    pub tower_records: Vec<(usize, u32)>,
    /// receivedPrize persists independently in each native challenge record.
    pub tower_prize_modes: Vec<usize>,
    /// `SaveBlock2.linkBattleRecords.entries[5]` (`src/battle_records.c`).
    pub(crate) link_battle_records: [firered_data::save::LinkBattleRecord; 5],
    /// `SaveBlock1.registeredTexts[10][21]` (`src/union_room_chat.c`).
    pub(crate) union_room_registered_texts: Box<[String; 10]>,
    /// `ttower_showresults`'s TIME BOARD window (M579): the ROM's two
    /// functions `ShowResultsBoard` / `CloseResultsBoard` bracket it, and the
    /// script's `waitstate` holds while it is up.
    pub tower_board: bool,
    /// `gStringVar4` (M579): the buffer `BufferTowerOpponentSpeech` and the
    /// other tower specials fill; `msgbox gStringVar4` prints it. The
    /// reference keeps it apart from `gStringVar1..3`, so the port does too.
    pub(super) string_var4: String,
    /// The braille slab currently boxed (`braillemessage`, M580), for tests
    /// and the debug dump.
    pub braille_window: Option<String>,
    /// `gSaveBlock1Ptr->dynamicWarp` (M580): what `setdynamicwarp` points a
    /// `MAP_DYNAMIC` warp at (the elevators' floor pick). The port also keeps
    /// `dynamic_warp_origin` (where the player came from) for the return trip.
    pub dynamic_warp_dest: Option<(String, i32, i32)>,
    pub(super) dynamic_warp_dest_id: Option<i8>,
    /// Camera panning and script ownership; counters live in shared field tasks.
    pub(super) field_shake: field_shake::Screen,
    /// `DrawElevatorCurrentFloorWindow` (M580): the elevator's "now on N F"
    /// window, up until `CloseElevatorCurrentFloorWindow`.
    pub elevator_floor_window: Option<u16>,
    /// `savebgm`'s slot (`gSaveBlock1Ptr->savedMusic`, M587): the song the
    /// field comes back to — `Overworld_PlaySpecialMapMusic` plays it when a
    /// battle or a scene hands the field back (that is what the ferry scenes
    /// save it for). Persisted by Continue; ordinary map entry clears it
    /// through `Overworld_ClearSavedMusic`.
    pub saved_bgm: Option<u16>,
    pub(super) studio_map_music: std::collections::BTreeMap<String,Option<String>>,
    pub(super) deoxys_shatter: Option<crate::deoxys_puzzle::Shatter>,
    pub(super) studio_card_layout: Option<std::sync::Arc<crate::studio_ui::CardLayout>>,
    pub(super) studio_card_assets: Option<std::sync::Arc<firered_data::studio_graphics::PreviewSprites>>,
    pub(super) studio_npc_assets: Option<std::sync::Arc<firered_data::studio_graphics::PreviewSprites>>,
    pub(super) studio_map_events: std::collections::BTreeMap<String,MapEvents>,
    /// `setweather`'s saved value (`gSaveBlock1Ptr->weather`, M587) and the
    /// weather the field is running now (`doweather`'s `DoCurrentWeather`
    /// writes both through `SetSavedWeather`/the map header's default).
    pub saved_weather: Option<u8>,
    /// `WEATHER_*` (include/constants/weather.h:4-21) the field is under.
    pub field_weather: u8,
    pub(super) weather_gamma: crate::field_weather::GammaClock,
    /// `setobjectmovementtype` / `setobjectxyperm`'s writes (M587):
    /// (map, local_id, write) for the current visit. Spawn reads these after
    /// OnTransition; Continue preserves them, ordinary entry clears them
    /// (see [`ObjectTemplateWrite`]).
    pub object_template_writes: Vec<(String, String, ObjectTemplateWrite)>,
    pub object_templates: Box<firered_data::object_templates::ObjectTemplates>,
    /// A `trainerbattle_earlyrival` still to settle (M580): the trainer and
    /// the macro's flags word. `CB2_EndTrainerBattle` (src/battle_setup.c:
    /// 906-940) gives those battles their own aftermath — the answer is a
    /// boolean "the player was beaten", a loss heals instead of whiting out
    /// when `RIVAL_BATTLE_HEAL_AFTER` is set, and the trainer's flag goes up
    /// either way.
    pub early_rival_battle: Option<(String, u16)>,
    /// StartRematchBattle selects CB2_EndRematchBattle, independent of the
    /// trainer party ID (a rematch can reuse its original party).
    pub(super) rematch_battle_callback: bool,
    /// Diploma certificate on screen (decomp ShowDiploma; transient).
    pub diploma: Option<DiplomaScreen>,
    /// Open elevator floor-select menu (Dept Store / Silph / Hideout /
    /// Tower — the map's lift pad); None = closed.
    pub elevator_menu: Option<ElevatorMenu>,
    /// A save dialog in flight (`Task_SaveDialog`, src/start_menu.c:600-840):
    /// the stats window is on screen while this is `Some`.
    pub(super) save_dialog: Option<SaveDialog>,
    /// Player name (empty until the Oak naming screen finishes).
    pub player_name: String,
    /// `gSaveBlock1Ptr->easyChatProfile` (four Easy Chat words: the profile
    /// template's `numColumns * numRows`, `TRAINER_CARD_PROFILE_LENGTH`): what
    /// the Pewter Center's "Mystery Event Club" woman records, and what the
    /// trainer card prints (M742).
    pub easy_chat_profile: Vec<String>,
    pub easy_chat_profile_native_hints: Option<[Option<u16>;4]>,
    /// Labels the corpus does not carry, in the order the scripts reached them:
    /// a `msgbox`/`message` text (M742, the run ends there) or an
    /// `applymovement` sequence (M746, the movement is dropped). Transient —
    /// the audit is the permanent record.
    pub script_gaps: Vec<String>,
    /// `gSaveBlock2Ptr->playerGender`: false = male, the only value the port's
    /// own intro can produce so far (no gender question is built yet); the
    /// MAIL screen's `sGenderPals` and the summary's colours read it.
    pub player_female: bool,
    /// Rival name (empty until the rival naming screen finishes).
    pub rival_name: String,
    /// Item-triggered evolution cutscene in progress (decomp
    /// evolution_scene.c): pending stone/Rare-Candy evolution with its
    /// cancel window. Transient.
    pub evolution_scene: Option<EvolutionScene>,
    /// Level-up evolutions banked by the battle (`gLeveledUpInBattle` →
    /// `TryEvolvePokemon`, src/battle_main.c:3882-3903): (party index,
    /// pre-evolution species, target species). The scenes play one at a time
    /// before a won single battle returns to the field, which waits on each
    /// (`WaitForEvoSceneToFinish`). Transient.
    pub pending_evolutions: Vec<(usize,String,String)>,
    /// Keep the saved battle return suspended until all won-battle evolutions finish.
    pub(super) battle_evolution_return:Option<BattleEvolutionReturn>,
    /// Egg-hatch cutscene in progress (decomp daycare.c's CB2_EggHatch_1):
    /// a party egg's last step starts it from the Day-Care tick. Transient.
    pub egg_hatch: Option<EggHatchScene>,
    /// Bicycle received (decomp FLAG_GOT_BICYCLE).
    pub got_bike: bool,
    /// Currently riding the bike (`PLAYER_AVATAR_FLAG_MACH_BIKE`; not
    /// persisted — a map load puts the player back on foot, src/overworld.c's
    /// `LoadCurrentMapData` clearing the saved bike song with it).
    pub bike_riding: bool,
    /// Open name-entry overlay (FRLG naming screen), if any.
    pub name_entry: Option<NameEntry>,
    /// The NAME RATER's in-flight rename (`ChangePokemonNickname`): the party
    /// index being named plus the name it had, so the script can tell the
    /// two epilogues apart (`NameRaterWasNicknameChanged`).
    pub nickname_target: Option<(usize, String)>,
    /// `Task_NewGameScene`（src/oak_speech.c:708-795）：菜单交棒之后、Controls
    /// Guide 起来之前那 11 格。它自己画不了几帧（整屏只有底色），交棒之后才轮到
    /// [`Self::intro`]。
    pub(crate) new_game: Option<NewGameScene>,
    /// New-game cut-scene (controls guide + Pikachu pages + Oak speech +
    /// naming), drawn instead of the world until it finishes.
    pub intro: Option<Box<IntroScene>>,
    pub(super) new_game_arrival: Option<NewGameArrival>,
    /// Badge-gated tiles that refused a crossing (runtime only; cleared when
    /// the badge count changes).
    pub(super) blocked_gates: Vec<(String, i32, i32)>,
    /// Last growth notice ("Learned EMBER!"), shown as a banner on the
    /// overworld after a battle.
    pub notice: Option<String>,
    /// Door-warp cutscene in progress (see [`WarpAnim`]).
    pub(super) warp_anim: Option<WarpAnim>,
    pub(super) fall_arrival: Option<firered_data::fall_phase::PhaseState>,
    pub(super) fall_camera_pan: i16,
    pub(super) teleport_task: Option<TeleportTask>,
    pub(super) rope_task: Option<RopeTask>,
    pub(super) rope_item_pending: bool,
    pub(super) rope_sprite_state: Option<(u8,u8,u8)>,
    pub(super) player_sprite_y_offset: i16,
    pub(super) teleport_sprite_priority: Option<u8>,
    pub(super) teleport_weather_palette_state: u8,
    /// Volatile sWarpDestination: remains the previous warp until explicitly replaced.
    pub(super) warp_destination: firered_data::heal_locations::LastHealWarp,
    pub(super) ice_step: Option<IceStepTask>,
    /// Movement actions can hide the player independently of a warp task.
    pub(super) player_script_hidden: bool,
    /// Walk rhythm leg parity (SetStepAnimHandleAlternation): the leg the
    /// *next* step, walk-in-place beat or bump leads with — `false` is walk_a,
    /// toggled by every completed one of them (a step's landing, a beat's last
    /// frame; see [`FireRedGame::step_frame`] and the ROM reads in
    /// docs/regression-m998). A pause carries it: the ROM's sprite keeps the
    /// Go anim paused on the still of the leg it used, so consecutive
    /// movements alternate across standing. A map load seeds it back to leg A
    /// (`InitObjectEventStates` re-seats the sprite on the face anim, whose
    /// command index 0 `SetStepAnimHandleAlternation` reads without remapping).
    pub(super) walk_parity: bool,
    pub(super) player_animation: firered_data::object_animation::ObjectAnimation,
    pub(super) player_animation_graphics: u8,
    pub(super) player_animation_advanced: bool,
    pub(super) player_animation_pause_before_freeze: Option<bool>,
    pub(super) player_animation_error: Option<firered_data::object_animation::AnimationError>,
    /// How many frames the player has been pushing into an obstacle with a
    /// direction held (the wall-bump SE's cadence, [`BUMP_FRAMES`]).
    pub(super) bump_frames: u32,
    /// The on-foot turn beat's own clock ([`TURN_BEAT_FRAMES`]): 1..=8 while
    /// the beat plays — the frame it starts on reads 1, the pose the frame
    /// draws is [`FireRedGame::step_frame`]'s business — and 0 when there is
    /// none. The facing took the pad when it began and the held movement
    /// swallows the pad until it plays out (`TryInterruptObjectEventSpecialAnim`,
    /// src/field_player_avatar.c:146-171); the frame after the eighth reads the
    /// pad afresh.
    pub(super) turn_beat: u32,
    /// `gPlayerAvatar.runningState`'s MOVING bit as the walk's own dispatcher
    /// reads it (`CheckMovementInputNotOnBike`, src/field_player_avatar.c:
    /// 456-473): TRUE once a live pad read gave a direction (the walk branch's
    /// MOVING arm), FALSE once one found the pad empty (NOT_MOVING). The frames
    /// the pad is dead — a step in flight, a bump, a scripted walk, a hop —
    /// never touch it, which is exactly what lets a direction asked for on the
    /// frame after a step still take the walk branch instead of paying
    /// [`TURN_BEAT_FRAMES`] (`:463`'s `runningState != MOVING`).
    pub(super) walk_moving: bool,
    /// Screen fade level 0..=1 (warp cutscene: toward black; encounter
    /// intro: toward gray then black).
    pub(super) fade_level: f32,
    /// Fade target color channels (0,0,0) black / (g,g,g) battle intro.
    pub(super) fade_color: (f32, f32, f32),
    /// `fadescreen`'s own blend (`gPaletteFade`, src/palette.c:400-430): the
    /// mode, the 0..=16 step and the frames left in this step (M761).
    pub(super) screen_fade: Option<ScreenFade>,
    /// The rod's own task (`Task_Fishing`, src/field_player_avatar.c:1690):
    /// the cast, the dots, the hook and the battle that follows (M766).
    pub fishing: Option<Fishing>,
    pub(super) vs_seeker_task: Option<VsSeekerTask>,
    pub(super) vs_seeker_reset_pending: bool,
    pub(super) player_vs_seeker_graphics: Option<u8>,
    pub(super) player_fishing_graphics: Option<u8>,
    pub(super) player_fishing_offset: (i16, i16),
    /// `special AnimatePcTurnOn`'s task (`Task_AnimatePcTurnOn`,
    /// src/field_specials.c:212-240): the PC's screen flickers on/off every six
    /// frames for five states, ending lit (M763).
    pub(super) pc_anim: Option<(u8, u8)>,
    /// Trainer sight ritual in progress (see [`SightAnim`]).
    pub(super) sight_anim: Option<SightAnim>,
    /// The wild encounter's own opening (`CreateBattleStartTask(
    /// GetWildBattleTransition(), 0)`, src/battle_setup.c:254): the pending
    /// (species, level) plus the transition body the tables picked (M723).
    pub(super) encounter_intro: Option<Box<BattleIntro>>,
    /// A trainer battle's own opening (M728): the battle itself is already up
    /// (the scripts' `trainerbattle` wait and the port's own state key on it),
    /// but the field keeps the frame until the ROM's transition has played —
    /// `Task_Intro`'s two gray blinks, the row's body and `FadeScreenBlack`.
    pub(super) trainer_intro: Option<Box<TrainerIntro>>,
    /// CB2_InitBattle creates ordinary trainer OTs after the field transition.
    pub(super) trainer_party_ot_pending: bool,
    /// A wild encounter fired this step: (species, level). Consumed by the
    /// battle screen.
    pub pending_encounter: Option<(String, u8)>,
    /// Land slot selected on the field, retained through the battle intro.
    pub(super) pending_encounter_slot: Option<usize>,
    /// `setwildbattle SPECIES, LEVEL` (species, level) waiting for the script's
    /// `dowildbattle` — the ROM's `gScriptedWildBattle*` globals.
    pub(super) scripted_wild: Option<(String, u8)>,
    pub(super) field_callback_continuation: Option<(ScriptRun, bool)>,
    pub(super) map_callback_active: bool,
    pub(super) pending_map_callbacks: std::collections::VecDeque<String>,
    pub(super) pending_map_spawn: Option<DeferredMapSpawn>,
    pub(super) script_execution_depth: usize,
    pub(super) map_entry_epoch: u64,
    /// Completed connection step, consumed by the next CB1 after map priorities.
    pub(super) pending_connection_arrival: Option<(u64, i32, i32)>,
    pub(super) map_warp_continuations: Vec<(ScriptRun,bool,bool,bool)>,
    /// CreateEnemyEventMon builds this before the script starts the battle.
    pub(super) prepared_enemy_mon: Option<firered_data::Mon>,
    pub(super) deoxys_triangle: deoxys_triangle::Triangle,
    pub(super) deoxys_rock_burst: Option<DeoxysRockBurst>,
    pub(super) photo_flash: Option<crate::photo_flash::PhotoFlash>,
    /// Diagnostic task ownership only; these are not persistent game stats.
    pub(super) photo_flash_starts: u64,
    pub(super) photo_flash_last: Option<serde_json::Value>,
    /// Native priority-ordered tasks currently migrated: WingFlapSound.
    /// Other field task owners have not all migrated into this pool.
    pub(super) native_field_tasks: Box<crate::field_tasks::FieldTasks>,
    /// The pending encounter is the roaming beast (bypasses the species
    /// roll; battle end syncs HP/status back and relocates it).
    pub pending_roamer: bool,
    /// A roamer battle is in flight (its HP/status sync back at the end).
    pub(super) roamer_battle: bool,
    /// Set when the next map load comes from a map-connection walk (the
    /// roamer takes a normal move there, vs a set jump on warps).
    pub(super) roamer_via_connection: bool,
    /// The roaming legendary beast (gSaveBlock1Ptr->roamer), Some once the
    /// post-game Network Machine scene runs InitRoamer.
    pub roamer: Option<firered_data::roamer::RoamerState>,
    /// The DIPLOMA was shown by the Game Freak designer (runtime flag; the
    /// diploma screen is repeatable on talk in the decomp).
    pub diploma_shown: bool,
    /// VS SEEKER charge steps 0..=100 (trainerRematchStepCounter).
    pub vs_seeker_steps: u32,
    /// Rematches won per base trainer id.
    pub rematch_wins: Vec<(String, u32)>,
    /// Trainer ids marked READY by the last VS SEEKER use (this visit).
    pub rematch_ready: Vec<String>,
    pub(super) active_rematch_base: Option<String>,
    /// SaveBlock1.trainerRematches: native party indices, keyed by local ID.
    pub trainer_rematches: firered_data::rematches::TrainerRematches,
    /// High byte of trainerRematchStepCounter (readiness expiration).
    pub vs_seeker_ready_steps: u8,
    /// Escape warp (gSaveBlock1Ptr->escapeWarp): recorded on an outdoor ->
    /// indoor warp, consumed by DIG / ESCAPE ROPE (Overworld_ResetStateAfterDigEscRope).
    pub escape_warp: Option<(String, i32, i32)>,
    pub escape_warp_data: firered_data::escape_warp::EscapeWarp,
    /// `VAR_MASSAGE_COOLDOWN_STEP_COUNTER`: DAISY's grooming waits for 500
    /// steps (`RunMassageCooldownStepCounter`, src/field_specials.c:2067-2072).
    /// Oak's intercept dialogue finished: warp into his lab (starter scene).
    /// Cerulean rival intro finished: start the pending rival battle.
    pub(super) pending_cerulean_rival: Option<String>,
    /// Cerulean grunt intro finished: start his battle.
    pub(super) pending_cerulean_grunt: bool,
    /// Pending native legendary setup, retained through Blur and consumed by
    /// battle init for legendary AI/Seen rules; its BGM starts at the special.
    pub(super) legendary_battle: bool,
    pub(super) pending_marowak: bool,
    /// `StartOldManTutorialBattle` set this: the encounter is the catching
    /// lesson's own battle (`BATTLE_TYPE_OLD_MAN_TUTORIAL`, M587).
    pub tutorial_battle: bool,
    /// How many times the party has whited out (`DoWhiteOut`, :7560-7587).
    /// The ROM's player never needs the number, but a harness that drives the
    /// game without seeing the screen does: a loss mid-walk teleports the
    /// player to the last heal point, which otherwise looks exactly like a
    /// wrong turn (M589).
    pub whiteouts: u32,
    /// The wake-up message `Task_RushInjuredPokemonToCenter` prints: its own
    /// encoded printer (src/field_screen_effect.c:387-449). Speed-up is off,
    /// but the original terminal paragraph still waits for a new A/B press.
    pub whiteout_text: Option<whiteout::RecoveryText>,
    /// RushInjuredPokemonToCenter waits for the clear indoor map fade.
    pub(super) whiteout_recovery_fade: Option<whiteout::RecoveryRoute>,
    /// `CB2_WhiteOut`'s own black hold before `DoWhiteOut` runs: 120 frames of
    /// a black, locked field (src/overworld.c:1547, `gMain.state >= 120`) —
    /// the fade-out belongs to the battle that just ended.
    pub whiteout_blackout: Option<u32>,
    /// `HandleEndTurn_FinishBattle`'s `BeginFastPaletteFade(3)`
    /// alternates RGB555 BG/OBJ reductions and finishing calls; resource
    /// release installs the following callback before the field returns.
    pub battle_exit_fade: Option<BattleExitFade>,
    /// `FieldCB_ContinueScriptHandleMusic`'s `FadeInFromBlack`
    /// (src/field_fadetransition.c:155-161): after a battle hands the field
    /// back, the map fades in from black over 16 frames.
    pub field_fade_in: Option<u32>,
    /// `SetCB2WhiteOut` asked for the whiteout (M710): the field-poison
    /// script's last act is to hand the screen to `CB2_WhiteOut`, which
    /// resets the script context (`ScriptContext_Init`, src/overworld.c:
    /// 1545-1568), so the port drops the run and whites out one frame later.
    pub(super) pending_cb2_whiteout: bool,
    /// `gSpecialVar_LastTalked` when the *engine* set it instead of an
    /// interaction: the whiteout hands the party to this object's local id
    /// (`SetWhiteoutRespawnHealerNpcAsLastTalked`, src/heal_location.c:117-120),
    /// so `applymovement VAR_LAST_TALKED` finds the healer.
    pub last_talked_object: Option<String>,
    /// `sTrainerABattleScriptRetAddr` (src/battle_setup.c:82): the event
    /// script a `trainerbattle_single`/`_double`/`_no_intro` macro carried, and
    /// the label a *won* CONTINUE_SCRIPT battle resumes at (M588).
    pub(super) battle_end_script: Option<String>,
    /// The same script for a battle a trainer's *sight line* started: there is
    /// no run to resume, so the block is started fresh once the battle is won
    /// (`(root, entry, owner)`, M588).
    pub(super) sight_battle_end: Option<(String, String, Option<usize>)>,
    /// The Pokémon League rooms' lighting task (M587) — see
    /// [`LeagueLighting`].
    pub league_lighting: Option<LeagueLighting>,
    /// Latched BG palette slot 7 override `(champion_room, step)` written by
    /// `DoPokemonLeagueLightingEffect` / `Task_RunPokemonLeagueLightingEffect`
    /// / `Task_CancelPokemonLeagueLightingEffect` (`src/field_specials.c:2147-2196`).
    pub(super) league_lighting_bank7: Option<(bool, u8)>,
    /// Active battle (started from pending_encounter), if any.
    pub battle: Option<Box<Battle>>,
    /// Retained EWRAM, moved into the active battle and back on field return.
    /// A new game process clears it; it is not part of the cartridge save.
    pub(super) battle_actions: crate::battle::turn_actions::Memory,
    /// Open start menu (Enter/Start toggles).
    pub menu: Option<crate::battle::StartMenu>,
    /// Sound-effect bus: every `PlaySE(SE_*)` the screens make (M510). No
    /// audio backend yet — the events are logged (debug server `sfx` key).
    pub sfx: crate::sfx::SfxBus,
    /// Open mart shop (A on a clerk), if any.
    pub shop: Option<Box<ShopMenu>>,
    /// Type chart for battles (loaded once).
    pub(super) chart: firered_data::TypeChart,
    /// Pokédex entry texts (loaded once).
    pub(super) dex_entries: firered_data::DexEntries,
    /// Pokémon footprints for the dex detail page (loaded once).
    pub(super) footprints: firered_data::Footprints,
    /// Pokémon menu icons (party/dex pages; loaded once).
    pub(super) icons: firered_data::IconDb,
    /// Item database (pocket tab classification etc.).
    pub(super) items: firered_data::ItemDb,
    /// Game Corner prize tables (items + mons by coins), by map.
    pub(super) prizes: firered_data::PrizeTables,
    pub(super) show_debug: bool,
    /// The KEY ITEMS pocket's registered item (`gSaveBlock1Ptr->registeredItem`):
    /// SELECT uses it in the field.
    pub(super) registered_item: Option<String>,
    /// Exact SaveBlock1.mail records. None retains a legacy save's missing
    /// native identity; it is not reconstructed from string-only MonMail.
    pub(super) native_mail: Option<firered_data::native_mail::NativeMailBank>,
    pub(super) mystery_gift: Option<firered_data::mystery_gift_native::MysteryGiftSave876>,
    pub(super) ereader_trainer: Option<firered_data::ereader_trainer::EReaderTrainer>,
    pub(crate) ereader_trainer_tower:
        Option<firered_data::trainer_tower::EReaderTrainerTowerSet>,
    pub(crate) tower_unk9: [u8; 4],
    pub(crate) enigma_berry: Option<firered_data::enigma_berry::EnigmaBerry>,
    pub(super) ram_script: Option<firered_data::ram_script_native::RamScript1004>,
    /// When false, skip pass 3 (top layers over the player) — debug aid for
    /// verifying the walk-behind compositing.
    pub overlay_top: bool,
    /// Debug-server input queue (press / press_sequence): one queued
    /// button group is consumed per stepped frame, alternating with an
    /// all-released frame so every queued button reads as its own tap
    /// (rising edge) — consecutive press frames would read as a hold.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) debug_inputs: Vec<Vec<GbButton>>,
    /// Raw renderer pad bits delivered by the last debug-stepped callback.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) debug_last_input: u16,
    /// True while the previous debug-stepped frame pressed a queued
    /// button: the next frame must release before the next button.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) debug_pressing: bool,
    /// Where the debug server's `save` command writes (None = save errors).
    /// `pub` because the bin (a separate crate since the lib/bin split) sets
    /// it from `--save`.
    #[cfg(feature = "std")]
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub debug_save_path: Option<std::path::PathBuf>,
    /// Reusable overworld layer/priority scratch buffers (`draw` only; zero gameplay state).
    pub(super) field_render_scratch: std::sync::Mutex<Option<Box<field_render::FieldRenderScratch>>>,
}

#[cfg(test)]
mod size_budget_tests {
    use super::*;
    #[test]
    fn firered_game_and_title_screen_stay_under_stack_budgets() {
        let game_sz = std::mem::size_of::<FireRedGame>();
        let title_sz = std::mem::size_of::<crate::title::TitleScreen>();
        let root_sz = std::mem::size_of::<crate::boot::Root>();
        let battle_sz = std::mem::size_of::<crate::battle::Battle>();
        let double_sz = std::mem::size_of::<crate::double_battle::DoubleBattle>();
        let save_sz = std::mem::size_of::<firered_data::save::SaveState>();
        let map_sz = std::mem::size_of::<firered_data::GameMap>();
        let mon_sz = std::mem::size_of::<firered_data::Mon>();
        println!(
            "FireRedGame={game_sz} B, TitleScreen={title_sz} B, Root={root_sz} B, Battle={battle_sz} B, DoubleBattle={double_sz} B, SaveState={save_sz} B, GameMap={map_sz} B, Mon={mon_sz} B"
        );
        assert!(
            game_sz <= 32 * 1024,
            "FireRedGame ({game_sz} B) must stay <= 32 KiB (box large sub-owners)"
        );
        assert!(
            title_sz <= 8 * 1024,
            "TitleScreen ({title_sz} B) must stay <= 8 KiB"
        );
        assert!(root_sz <= 256, "Root ({root_sz} B) must stay tiny");
        assert!(
            battle_sz <= 24 * 1024,
            "Battle ({battle_sz} B) must stay <= 24 KiB"
        );
        assert!(
            double_sz <= 24 * 1024,
            "DoubleBattle ({double_sz} B) must stay <= 24 KiB"
        );
        assert!(
            save_sz <= 8 * 1024,
            "SaveState ({save_sz} B) must stay <= 8 KiB"
        );
        assert!(
            map_sz <= 1024,
            "GameMap ({map_sz} B) must stay <= 1 KiB"
        );
        assert!(
            mon_sz <= 432,
            "Mon ({mon_sz} B) must stay <= 432 B"
        );
    }
}
