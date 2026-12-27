//! State for single battles and field menus.

use super::*;

#[derive(Debug)]
pub enum BattlePhase {
    /// Intro message ("Wild PIDGEY appeared!").
    Intro,
    /// Action menu: FIGHT / RUN (A to choose).
    Menu,
    /// Move-select list (4 slots, PP shown; B backs out).
    MoveSelect,
    /// Bag list (use item on the lead mon / throw a ball).
    BagMenu,
    /// Party switch list (consume the turn).
    SwitchMenu,
    /// Executing one exchange this turn.
    Resolving { t: u32 },
    /// The captured mon's own YES/NO (`trygivecaughtmonnick`): Up/Down move
    /// the cursor, A confirms (row 0 = YES), B is a NO.
    NicknameAsk { cursor: usize },
    /// NamingScreen owns input while this battle retains the captured mon.
    CaughtNaming,
}

/// The capture roll result waiting for the ball animation to land.
pub struct PendingBall {
    pub outcome: firered_data::CatchOutcome,
    pub ball: String,
    pub safari: bool,
    /// The turn's own `if_random_safari_flee` roll, made when the action was
    /// picked: the mon's slot in the turn order spends it once the throw has
    /// landed (src/battle_main.c:3534-3546).
    pub safari_flee: bool,
}

// 对战消息框的打印速度（M898）：不再是写死的"每字 4 帧"，而是 OPTION 的
// `sTextSpeedFrameDelays`（SLOW 8 / MID 4 / FAST 1，M267）。真机那条路是
// `BattlePutTextOnWindow` → `GetTextSpeedSetting()` → `AddTextPrinter`
// （src/battle_message.c），所以这条盒子跟场地框一样跟着玩家设置走；读数在
// `Battle::text_speed`（`FireRedGame::update` 每帧写一次），每字帧数走
// `crate::game::text_speed_per_char`，越过一行的额外 `per - 1` 帧走
// `crate::game::glyphs_revealed`。开场问候的 34 个字在 MID 下约 136 帧，
// 就是 docs/regression-m414 量到的那个数。

/// MAGNITUDE's two pre-hit waits (M892): `BattleScript_EffectMagnitude`
/// (data/battle_scripts_1.s:1679-1688) prints the attack string, sits
/// `pause B_WAIT_TIME_SHORT` (32 frames, include/constants/battle.h:310),
/// prints `STRINGID_MAGNITUDESTRENGTH` and then `waitmessage B_WAIT_TIME_LONG`
/// (64, :308) before the hit chain runs `attackanimation`.  The port's
/// `StrikeBeat::PreText` walks the same two beats.
pub(super) const MAGNITUDE_PAUSE_FRAMES: u32 = 32;

pub(super) const MAGNITUDE_WAIT_FRAMES: u32 = 64;

/// `B_WAIT_TIME_LONG` (include/constants/battle.h:308) — the frame count every
/// `waitmessage` in the battle scripts passes (`Cmd_waitmessage`,
/// src/battle_script_commands.c:2041-2058, counts it once a frame).  A step's
/// own line stays up for this long *after* the printer has finished it, which
/// is what [`Battle::step_beat`] carries (M1014).
pub(super) const B_WAIT_TIME_LONG: u32 = 64;

/// MAGNITUDE's own line and the move it belongs to, held while
/// `StrikeBeat::PreText` runs: the animation is created when the beats end.
pub(super) struct PendingMagnitude {
    /// `STRINGID_MAGNITUDESTRENGTH`'s text: "MAGNITUDE {n}!".
    pub(super) line: String,
    pub(super) animation: PendingAnim,
}

/// The animation a strike's chain has not created yet because its attack
/// string is still printing (M1014): the payload `StrikeBeat::Anim` consumes
/// the frame the line is up.  A move's own script is the ordinary case; a
/// general-table label is the delayed landing's `playanimation` (M1072).
#[derive(Clone)]
pub(super) enum PendingAnim {
    /// The command branches to BattleScript_Pausex20 without a controller.
    Pause { hit_sound: Option<(u16, bool)> },
    /// `attackanimation`: the move's own script (`MoveAnim::new`).
    Move {
        name: String,
        attacker_is_player: bool,
        /// `gDynamicBasePower` for this strike (M892); `None` = the move
        /// table's own power.
        power: Option<u16>,
    },
    /// `playanimation BS_ATTACKER, B_ANIM_…_HIT`: the general table's script,
    /// by label (`MoveAnim::from_label`).  `target_is_player` is the battler
    /// the script's opening `AnimTask_SetAnimTargetToBattlerTarget` would
    /// point the animation at — the landing's own target, since a
    /// general-table animation launches with attacker == target and is
    /// redirected by that task (`battle_gfx_sfx_util.c:230-231`,
    /// `battle_anim_utility_funcs.c:935-939`).
    Label {
        label: &'static str,
        attacker_is_player: bool,
        target_is_player: bool,
        // Captured when this script step was planned, before later actions
        // can break or create a substitute in the eager logical state.
        controller_behind_substitute: bool,
    },
    StatChange {
        target_is_player: bool,
        arg: u16,
        controller_behind_substitute: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BattleOutcome {
    Won,
    Caught,
    Ran,
    PlayerTeleported,
    Fled,
    Lost,
    Drew,
}

impl BattleOutcome {
    pub fn code(self) -> u8 {
        match self { Self::Caught => 7, Self::Won => 1, Self::Lost => 2, Self::Drew => 3, Self::Ran => 4, Self::PlayerTeleported => 5, Self::Fled => 6 }
    }
}

/// Cmd_trysetcaughtmondexflags only writes owned. The subsequent
/// DexScreen_RegisterMonToPokedex call writes seen as well as owned.
#[derive(Clone, Debug)]
pub(crate) enum DexFlagRequest {
    CaughtOnly { species: String, personality: u32 },
    RegisterScreen { species: String },
}

/// `gDynamicBasePower` for the move a step runs (M892): the moves whose
/// damage comes from a roll or from the battlers' own state rather than the
/// move table's `power`.  The writers in `battle_script_commands.c` are
/// `Cmd_magnitudedamagecalculation` (:8284, MAGNITUDE), `Cmd_remaininghptopower`
/// (:7928, FLAIL/REVERSAL), `Cmd_rolloutdamagecalculation` (:8161,
/// ROLLOUT/ICE_BALL), `Cmd_furycuttercalc` (:8205), `Cmd_friendshiptodamagecalculation`
/// (:8228, RETURN/FRUSTRATION), `Cmd_presentdamagecalculation` (:8240),
/// `Cmd_scaledamagebyhealthratio` (:8988, ERUPTION/WATER_SPOUT) and
/// `Cmd_weightdamagecalculation` (LOW_KICK).  The battle hands it to *both*
/// the damage and the animation: `CalculateBaseDamage`'s `powerOverride` is
/// what `gBattleMovePower` becomes (src/pokemon.c:2396-2401) and
/// `Cmd_attackanimation` passes that into `BtlController_EmitMoveAnimation`
/// (battle_script_commands.c:1688) — which is how MAGNITUDE's shake knows the
/// power (M882 measured an amplitude of 12 = 90/10 + 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DynPower {
    /// `gDynamicBasePower` itself.
    pub power: u16,
    /// MAGNITUDE's own line, `STRINGID_MAGNITUDESTRENGTH` ("MAGNITUDE {n}!"),
    /// prints the number 4..10 the roll picked.  `None` for the other moves:
    /// their scripts print nothing extra.
    pub magnitude: Option<u8>,
}

#[derive(Clone)]
pub enum Step {
    /// Presentation identity, independent of the already planned replacement.
    EnemyDisplay { mon: Box<Mon>, status: StatusCondition, reset_hp: bool },
    /// Display-only HP timeline for a planned multi-hit strike. Never changes Mon HP.
    StrikeHp { enemy: bool, before: u16, after: u16 },
    /// A post-hit HP change displayed with its own message.
    ChangeHp { enemy: bool, before: u16, after: u16 },
    /// Hold the attacker before its contact reaction is presented.
    HoldHp { enemy: bool, hp: u16 },
    ArmSingleDamage(Box<SinglePreparedDamage>),
    ArmSingleMoveHeal(Box<move_heal::MoveHeal>),
    ArmSinglePresent(Box<present::Present>),
    AttackStringComplete,
    AnimationDamage(i32),
    ApplySinglePostHit,
    ApplySingleConfusion { player: bool },
    AdvanceSingleMultiHit,
    FinishSubstituteMove(Box<SinglePreparedDamage>),
    ArmSubstituteCost {player:bool,start:u16,cost:u16},
    SubstituteRefusal {player:bool,already:bool},
    ApplySinglePreFaint,
    ApplySingleTryFaint,
    ApplySingleMoveEnd,
    ApplySingleDefrost,
    ApplySingleDamageTail,
    /// Native action handler runs only after the preceding controller finishes.
    ExecuteSingleAction {player:bool,move_name:String,rebound:bool,selection:Option<native_action::SelectedAction>},
    ExecuteSingleTryFinishSlot {player:bool},
    FinishPlayerItemAction {terminal:action_finished::Terminal},
    ExecutePlayerRun,
    SingleRunFailure { player: bool },
    SingleSelectionRefusal(super::run::Refusal),
    ResumeCalledAction(Box<native_action::ActionContext>),
    FinishChosenAction(Box<native_action::ActionContext>),
    TryFinishSingleAction,
    SingleFaintReplacements { cursor: u8 },
    SingleSpikesFaint { player: bool },
    SingleSpikesReplacements { cursor: u8 },
    SingleUseNext,
    SingleShiftOffer { slot: usize },
    ChooseSingleShift,
    SingleShiftSwitch { slot: usize },
    ResetSingleSentMons { include_absent: bool },
    ChooseSingleReplacement,
    ChooseBatonPass { player: bool },
    CompleteBatonPass { player: bool, slot: usize },
    ForceSingleSwitch { player: bool, selection: forced_switch::Selection },
    FinishSingleForcedExit,
    FinishSingleForcedEntry { player: bool },
    PrintSingleSwitchOut { player: bool },
    ReplaceSingleFainted { player: bool, slot: usize },
    RecordSingleSwitchHp { player: bool },
    SingleReplacementEntry { player: bool },
    EndSingleSwitch,
    SingleSwitchTail,
    SingleReplacementMoveEnd,
    SingleReplacementDefrost,
    SingleReplacementChoice,
    SingleReplacementVisible,
    SingleReplacementHistory,
    SingleImmunityScan,
    SingleSynchronize { attacker: bool },
    SingleStatusEffect,
    SingleGhostTurn { player: bool },
    SingleStatusAnimation,
    SingleStatusReturn,
    SingleContact,
    SingleContactReturn,
    SingleMoveEndItems,
    SingleChangedItems,
    SingleTryTrick { player: bool, move_name: String },
    SingleItemData([Option<String>; 2]),
    SingleItemAnimation { player: bool, label: &'static str },
    SingleItemText { id: u16, pages: Vec<String> },
    SingleReplacementAttackerItem,
    SingleHeldItemAnimation,
    SingleHeldItemReturn,
    SingleMirrorMoveEnd,
    CancelSingleRemainingActions,
    SingleEntryEffects { player: bool },
    SingleInitialEntry { cursor: u8, order: [bool; 2] },
    SingleForecast,
    SingleWeather(Box<weather::Effect>),
    SingleTransform { player: bool },
    FinishSingleAction,
    /// Actual Safari capture script writes Outcome before its pending finishturn.
    CallerAnimation {player:bool,target:usize,move_name:String},
    ExecutePursuitSingle {player_attacker:bool,slot:usize,move_name:String},
    ExecutePlayerSwitch {slot:usize,baton:bool},
    ExecuteEnemySwitch {slot:usize},
    ExecuteTrainerItem {name:String,kind:AiItemType,flags:u8},
    FinishSingleTurn,
    RollKickCrash { player: bool, kick: super::kick_crash::KickCrash },
    ApplyKickCrash { player: bool, damage: u16 },
    ApplySingleFutureDamage {player:bool,damage:u16},
    ArmSingleFutureAttack(FutureShot),
    FinishSingleFutureAttack {player:bool},
    AdvanceSingleEndTurn {cursor:u8,order:[bool;2],was_alive:[bool;2]},
    ArmSingleResidual {is_player:bool,start:u16,damage:u16,status:StatusCondition},
    ArmSingleVolatileResidual {player:bool,start:u16,damage:u16,nightmare:bool},
    ArmSinglePerish {player:bool,start:u16},
    FinishSinglePerish {player:bool},
    ArmSingleWrapResidual {player:bool,start:u16,damage:u16,move_name:String,freed:bool},
    ArmSingleShedSkin {player:bool,old_status:StatusCondition},
    ArmSingleEndTurnHeal {player:bool,start:u16,target:u16,kind:u8},
    ArmSingleEndTurnWeather {weather:u8,caption:&'static str},
    TrySingleResidualFaint {player:bool},
    ExecuteSingleRun,
    BeginBallThrow {policy:Box<capture_prefix::Policy>},
    /// A mon is immobilized (sleep/freeze/paralysis) and loses its strike.
    Immobile { is_player: bool, reason: &'static str },
    /// A self-inflicted hit has no attack string or move animation.
    SelfHit { is_player: bool, damage: u16 },
    /// The next attack has explicit result pages; retain its type-flag sound.
    PlannedAttackResult { sound_eff: u16 },
    /// A mon uses a move: damage / stat / status outcome.
    Attack {
        attacker_is_player: bool,
        move_name: String,
        damage: u16,
        eff_x10: u16,
        missed: bool,
        /// `gDynamicBasePower` for this strike (M892); `None` = the move
        /// table's own `power` is the whole story.
        dyn_power: Option<DynPower>,
    },
    /// One hit of a series, with its own displayed HP endpoints.
    MultiAttack {
        attacker_is_player: bool, move_name: String, damage: u16,
        eff_x10: u16, missed: bool, dyn_power: Option<DynPower>,
        first: bool, remaining: u8, before_hp: [u16; 2], after_hp: [u16; 2],
    },
    /// `playanimation BS_ATTACKER, B_ANIM_…_HIT` (M1072): a delayed landing's
    /// own animation out of the **general** table (`gBattleAnims_General`) —
    /// the pair FUTURE_SIGHT's `General_FutureSightHit` / DOOM_DESIRE's
    /// `General_DoomDesireHit` (`BattleScript_MonTookFutureAttack`,
    /// data/battle_scripts_1.s:3471-3480).  Unlike [`Step::Attack`] there is
    /// no line to print and no damage to carry: the "took the … attack!" page
    /// is its own step before this one, and the strike chain below waits the
    /// animation out.
    PlayLabelAnim {
        /// The general table's label (`General_FutureSightHit` /
        /// `General_DoomDesireHit`).
        label: &'static str,
        /// The landing script's `BS_ATTACKER` — the side the delayed move was
        /// used from, which is the animation's attacker.
        attacker_is_player: bool,
        /// The battler the script's opening `AnimTask_SetAnimTargetToBattlerTarget`
        /// points the animation at: the landing's `BS_TARGET`, the side the
        /// blast struck.
        target_is_player: bool,
        // Captured when this script step was planned, before later actions
        // can break or create a substitute in the eager logical state.
        controller_behind_substitute: bool,
    },
    /// `playanimation BS_TARGET, B_ANIM_STATS_CHANGE, sB_ANIM_ARG1`.
    PlayStatChangeAnim {
        target_is_player: bool,
        arg: u16,
        controller_behind_substitute: bool,
    },
    /// tryexplosion / setatkhptozero: instant user HP drop before animation.
    ExplosionHpZero { is_player: bool },
    /// A stat stage changed ("ATTACK fell!").
    StatChange { is_player_target: bool, text: String },
    /// A status was inflicted ("was poisoned!").
    StatusInflict { is_player_target: bool, status: StatusCondition },
    /// End-of-turn poison/burn damage.
    Residual { is_player: bool, damage: u16, status: StatusCondition },
    /// LEECH_SEED planted on a side.
    SeedPlant { is_player_target: bool },
    /// End-of-turn LEECH_SEED drain (victim loses, attacker's side gains).
    SeedDrain { is_player: bool, damage: u16 },
    /// End-of-turn chip damage whose sentence is neither the seed's nor the
    /// poison's: the weather's "is buffeted by the sandstorm!" and the WRAP
    /// tick's "is hurt by {MOVE}!" (STRINGID_PKMNBUFFETEDBYSANDSTORM /
    /// STRINGID_PKMNPELTEDBYHAIL / STRINGID_PKMNHURTBY).
    Chip {
        is_player: bool,
        damage: u16,
        text: String,
    },
    /// BattleScript_DestinyBondTakesLife: printer/wait, body HP bar, data HP.
    DestinyBond { is_player: bool },
    /// A mon fainted.
    Faint { enemy_fainted: bool },
    /// A faint the engine must announce for a mon that is *not* the active
    /// battler — a replacement `tryfaintmon_spikes` killed on its way in. The
    /// existing `Step::Faint` reads the name/species off the field, which would
    /// name the wrong mon (`data/battle_scripts_1.s:3365-3390`).
    FaintNamed { is_player: bool, name: String, species: String },
    /// Player's lead fainted but a party backup exists: swap `slot` in
    /// automatically (FRLG switch-in after a faint). The slot is the plan's
    /// pick, so the send-out is the mon the plan already billed for SPIKES
    /// (M945); the display no longer derives one of its own.
    AutoSwitchBackup { slot: usize },
    /// Cmd_getexp case 2's music transition, including eligible fainted
    /// recipients that receive no EXP line. Executes after the faint replay.
    WildVictoryMusic,
    /// Plain message line.
    ShowText(String),
    /// Native controller text, including its actual terminal control codes.
    NativeText { string_id:u16, text:String, suffix:Vec<u8> },
    /// printstring followed by waitmessage B_WAIT_TIME_LONG.
    PrintAndWait { string_id:u16, text:String, suffix:Vec<u8> },
    /// `trysetcaughtmondexflags`: a synchronous script command between the
    /// completed Gotcha printer and the DATA ADDED printer, never a page.
    TrySetCaughtDexFlags { species: String, personality: u32 },
    /// A two-row message page — the ROM's `printstring` of a string that
    /// carries its own line break (`{TRAINER}\nused {ITEM}!`, the item-use
    /// pages: data/battle_scripts_2.s:134-172). Both rows print together.
    ShowTextPage(String, String),
    TrainerPrize(u32),
    NativePcText(crate::battle_text::PcTransferText),
    /// Learn strings carry PAUSE/PLAY_SE/WAIT_SE and a terminal page prompt.
    LearnMoveText { text: String, learned: bool },
    /// `displaydexinfo` (src/battle_script_commands.c:9662-9723): the dex's
    /// own registration page over the battle, and the screen the battle is
    /// rebuilt into under it. The battle is **not** over while it runs — the
    /// caught line is this same script's earlier step and the nickname ask is
    /// its next one (M861).
    DexInfo { species: String },
    /// `trygivecaughtmonnick` (src/battle_script_commands.c:9789-9850): the
    /// YES/NO window under `sText_GiveNicknameCaptured`
    /// ("Give a nickname to the\ncaptured {mon}?") — YES hands the caught mon
    /// to the field's naming screen once the battle is over.
    NicknameAsk,
    GiveCaughtMon,
    /// The PC message's goto; the next CB1 writes the capture outcome.
    CaughtPcDone,
    CaughtOutcome,
    /// One beat of the exp bar's own timeline (`MoveBattleBar`'s exp half with
    /// the tasks around it): a pass of the crawl, the healthbox redraw a
    /// level-up brings, or — for a mon that is not the one on screen — the
    /// line alone.
    ExpBar {
        /// The line this beat prints, when the ROM prints one —
        /// `sText_PkmnGainedEXP` with the award's first pass,
        /// `STRINGID_PKMNGREWTOLV` with a level-up. `None` keeps the line that
        /// is already up: the award prints once however many passes it takes.
        text: Option<String>,
        /// The pass the beat runs. `None` = no bar to move: a bench mon's
        /// award is given silently (`Task_GiveExpToMon`'s first branch,
        /// src/battle_controller_player.c:1032).
        pass: Option<ExpPass>,
        /// A level-up's beat: `playfanfare MUS_LEVEL_UP` rides it
        /// (`BattleScript_LevelUp`, data/battle_scripts_1.s:3114).
        level_up: bool,
        /// Record written when this pass lands; None for the redraw beat.
        grant: Option<ExpGrant>,
    },
    /// `drawlvlupbox`'s own box (`Cmd_drawlvlupbox`, src/battle_script_
    /// commands.c:5665-5765): the six stat rows over the healthbox, the
    /// deltas on page 1 and the new values on page 2, a press per page.
    LevelUpBox {
        /// The rows the box draws (`[after - before, after]` per stat).
        rows: [(i16, u16); 6],
    },
    /// Check one current-level row against the live moveset. Free slots
    /// learn immediately; full sets pause the live battle for Summary.
    LearnMoveAsk { party_slot: usize, name: String },
    /// Battle ends.
    End(BattleOutcome),
}

#[derive(Clone)]
pub struct SinglePreparedDamage {
    pub(super) attacker_is_player:bool, pub(super) mv_name:String, pub(super) mv:firered_data::MoveData,
    pub(super) mv_use:firered_data::MoveData, pub(super) mv_dmg_class:firered_data::MoveData,
    pub(super) damage:u16,pub(super) eff_x10:u16,pub(super) missed:bool, pub(super) pending_confusion:bool,
    pub(super) pending_flinch:Option<bool>,pub(super) flinch_focus_band:Option<bool>,pub(super) ohko_results:Vec<Step>,
    pub(super) preview_hp:u16,pub(super) exploding:bool,pub(super) target_faint_announced:bool,pub(super) pursuit_switch:bool,
    pub(super) pre_faint_committed:bool,pub(super) data_committed:bool,pub(super) before_hp:u16,pub(super) before_sub:u16,pub(super) live_secondary:bool,
}

#[derive(Clone,Copy)]
pub(super) struct SingleSubstituteCost {pub(super) player:bool,pub(super) start:u16,pub(super) cost:u16,pub(super) phase:u8,pub(super) pause:u32,pub(super) failure:Option<bool>}

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(super) enum SubstituteRefusal {Already,TooWeak}

pub(super) struct SingleMoveController {pub(super) player:bool,pub(super) phase:u8,pub(super) remaining:u8,pub(super) main:Option<Box<crate::move_anim::MoveAnim<'static>>>}

#[derive(Clone)]
pub(super) struct SingleDestinyBond {pub(super) player:bool,pub(super) hp:u16,pub(super) phase:u8,pub(super) wait:u32}

#[derive(Clone,Copy)]
pub(super) struct SingleResidual {pub(super) player:bool,pub(super) start:u16,pub(super) damage:u16,pub(super) status:StatusCondition,pub(super) kind:u8,pub(super) phase:u8,pub(super) wait:u32}

#[derive(Clone,Copy)]
pub(super) struct SingleShedSkin {pub(super) player:bool,pub(super) old_status:StatusCondition,pub(super) phase:u8,pub(super) wait:u32}

#[derive(Clone,Copy)]
pub(super) struct SingleEndTurnHeal {pub(super) player:bool,pub(super) start:u16,pub(super) target:u16,pub(super) kind:u8,pub(super) phase:u8,pub(super) wait:u32}

#[derive(Clone,Copy)]
pub(super) struct SingleEndTurnWeather {pub(super) weather:u8,pub(super) phase:u8,pub(super) wait:u32}

#[derive(Clone)]
pub(super) struct SingleFutureAttack {pub(super) shot:FutureShot,pub(super) phase:u8,pub(super) wait:u32,pub(super) start:u16,pub(super) sub_start:u16,pub(super) damage:u16,pub(super) survival:u8,pub(super) blink_count:u8,pub(super) blink_hidden:bool}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum FutureAccuracyGate {Hit,Miss,Roll(u32)}

pub(super) struct SingleFaint {pub(super) enemy:bool,pub(super) phase:u8,pub(super) pause:u32,pub(super) visual:crate::faint_visual::FaintVisual,pub(super) caption:Vec<String>,pub(super) swap:Option<Box<crate::move_anim::MoveAnim<'static>>>}

/// M867: the beats of a strike's own battle-script chain
/// (`BattleScript_HitFromAtkString`).  `attackstring` is the step's own
/// message; this walks what follows it, one beat per frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StrikeBeat {
    /// Self-hit message, then the bearer's hit feedback and healthbar.
    SelfHitText { frames: u32, is_player: bool },
    /// MAGNITUDE's own two beats before the hit chain (M892):
    /// `pause B_WAIT_TIME_SHORT` (32 frames with the attack string up) then
    /// `printstring` + `waitmessage B_WAIT_TIME_LONG` ("MAGNITUDE {n}!" for 64
    /// frames, or until a press).  The move's animation does not exist yet —
    /// `pending_magnitude` holds it.
    PreText { frames: u32 },
    AnimationPause { remaining: u8, hit_sound: Option<(u16, bool)> },
    /// `attackanimation` + `waitanimation`: the move's anim script is still
    /// running, and the script sits here until it ends (the ROM's
    /// `gBattleControllerExecFlags` clearing).
    Anim,
    /// `hitanimation`/`waitstate` + `healthbarupdate`/`datahpupdate`: the
    /// victim's own shake and the healthbox bar crawling to the new HP.  The
    /// next line waits for both (the ROM's `waitstate` and the bar task the
    /// controller exec flag covers).
    Hit {victim_enemy:bool},
    Bar,
    /// `resultmessage` is up (or there was nothing to print, on a plain
    /// effective hit): the ordinary message beat carries the script on.
    Printed,
}

/// The asset column `blit_bg` reads for screen column `x` at scroll `dx`
/// (M881): the view's own column (`margin + x`) shifted by the scroll, clamped
/// to the asset.
///
/// The terrain assets carry `margin` pixels of the map's real neighbouring
/// columns on either side, so every scroll the port actually shows (the
/// shake's `|dx| <= 13` for Earthquake/Fissure, `gBattle_BG3_X` in general)
/// lands inside the art and the clamp never fires; wider scrolls run out of
/// asset and clamp — the ROM would wrap through the map's screen blocks there,
/// which the asset does not carry.
pub(super) fn terrain_column(margin: i32, width: usize, x: i32, dx: i32) -> usize {
    (margin + x + dx).clamp(0, width as i32 - 1) as usize
}

/// Turn number and opponent action selected on entering the Action Menu
/// (`BattleBeginFirstTurn`/`BattleTurnPassed` + `HandleTurnActionSelectionState`),
/// before the player selects a move, switch, item or run.
#[derive(Clone)]
pub(super) struct PreselectedTurn {
    pub(super) switch_slot: Option<usize>,
    pub(super) item_steps: Vec<Step>,
    pub(super) enemy_choice: EnemyChoice,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum EnemyChoice {
    Move(String),
    Run,
}

/// One pending FUTURE_SIGHT / DOOM_DESIRE, the `gWishFutureKnock` entry of the
/// target battler the port's singles engine fields
/// (src/battle_util.c:1081-1095).
#[derive(Clone)]
pub(super) struct FutureShot {
    /// `futureSightAttacker`: the side the landing script's `BS_ATTACKER` is —
    /// the mon the miss line names, and the one whose
    /// `playanimation … B_ANIM_FUTURE_SIGHT_HIT` beat belongs to that side
    /// (M1072 wires that beat up; before it the port had no path to a
    /// general-table animation at all, docs/regression-m1048 §5).
    pub(super) attacker_is_player: bool,
    /// `futureSightCounter`: 3 at the use (`Cmd_trysetfutureattack`,
    /// battle_script_commands.c:8557), one off per turn end; the turn it
    /// reaches 0 the blast lands.
    pub(super) turns: u8,
    /// `futureSightDmg`: the damage `CalculateBaseDamage` returned *at use*,
    /// not a constant (`adjustnormaldamage2` only spreads it at the landing).
    pub(super) damage: u16,
    /// The stored move, for the animation / message half
    /// (`futureSightMove`).
    pub(super) move_name: String,
}

pub(super) struct SingleMoveSelectionPage {
    pub(super) struggle: bool,
    pub(super) printer: crate::game::BattleLearnPage,
    pub(super) se_left: u32,
}

pub struct Battle {
    pub(super) studio_habitats:std::sync::Arc<firered_data::dex_habitats::DexHabitats>,
    pub(super) studio_cries:std::sync::Arc<firered_data::studio_audio::PreviewCries>,
    pub(super) studio_cry_sources:std::sync::Arc<std::collections::BTreeMap<String,String>>,
    pub(super) studio_items:Option<std::sync::Arc<firered_data::ItemDb>>,
    pub(super) studio_item_effects:std::sync::Arc<firered_data::studio_items::PreviewEffects>,
    pub(crate) studio_icons:Option<std::sync::Arc<firered_data::IconDb>>,
    pub(super) growth:std::sync::Arc<firered_data::Growth>,
    pub player: Mon,
    pub enemy: Mon,
    /// Remaining trainer mons after the current enemy (trainer battles).
    pub(crate) enemy_queue: Vec<Mon>,
    /// Stable original party slots, independent of recall/queue order.
    pub(super) enemy_slot: u8,
    pub(super) enemy_queue_slots: Vec<u8>,
    /// Defeated opponents retain their original physical party rows. They
    /// are not replacement candidates, but still belong to controller data.
    pub(super) enemy_retired: Vec<(u8, Mon)>,
    /// SKETCH's permanent slot change (`copymovepermanently`): `finish` writes
    /// it over the party row of the mon that sketched.
    pub sketched: Option<(usize, String, u8)>,
    /// A pinned `gDynamicBasePower` for the *next* strike (M892's scene
    /// fixture): the ROM's bucket is decided by its own RNG stream, which the
    /// port's own stream cannot be made to follow, so the oracle drive asks
    /// the battle for one specific bucket instead.  Taken (and cleared) by the
    /// first strike whose move has a dynamic power.
    pub forced_move_power: Option<u16>,
    /// Whether this is a trainer battle (no capture, no run).
    pub(super) is_trainer: bool,
    /// Cmd_getexp case 0: facility and other excluded battle types award
    /// neither EXP nor EVs. Set by the session's battle-type entry point.
    pub grants_exp: bool,
    /// Cmd_tryswapitems: Trainer Tower forbids TRICK by either side.
    pub trick_allowed: bool,
    /// The win's own lines were already spliced in (`Step::End` runs once).
    pub(super) victory_shown: bool,
    /// Native wildVictorySong / trainer victory transition: stop the red-HP
    /// loop and keep it stopped until battle graphics are released.
    pub(super) victory_music_started: bool,
    /// The loss's own lines were already spliced in (`Step::End` runs once).
    pub(super) loss_shown: bool,
    /// The wallet as it stood when the battle began — `getmoneyreward`'s
    /// whiteout branch prints `ComputeWhiteOutMoneyLoss()`, which caps the
    /// penalty at what the player actually carries (M703).
    pub player_money: u32,
    /// ON_SWITCH_IN latches Amulet Coin for the entire battle; EXP
    /// participation is reset independently for each opposing Pokémon.
    pub(super) prize_doubled: bool,
    pub(crate) battle_money: firered_data::battle::rewards::BattleMoney,
    pub(crate) struggle_uses: u32,
    /// Badge count at battle start, for the same formula.
    pub badge_count: u8,
    /// `gBattleCommunication[MULTISTRING_CHOOSER]` when the player is beaten
    /// (`HandleEndTurn_BattleLost`, src/battle_main.c:3786-3792): 0 for an
    /// ordinary battle, 1 for an early rival fight that heals afterwards
    /// (`RIVAL_BATTLE_HEAL_AFTER` — no whiteout text at all), 2 for one that
    /// does white the player out. It picks the losing script.
    pub loss_multistring: u8,
    /// BATTLE_TYPE_FIRST_BATTLE belongs to this encounter, independently
    /// of the loss-message/healing selector.
    pub(super) first_battle_tutorial: bool,
    /// OPTION's saved battle style; false is the original SHIFT default.
    pub(crate) battle_style_set: bool,
    /// Original trainer id / name for the victory banner.
    pub trainer_name: String,
    /// `{B_TRAINER1_NAME}` — the same name without its class prefix
    /// (battle_message.c:2050-2085). Only the recall line prints it.
    pub trainer_name_only: String,
    /// `sTrainerVictorySpeech` — the line the trainer says when the *player*
    /// loses. Only an early rival battle loads it (`sEarlyRivalBattleParams`,
    /// src/battle_setup.c:155-166; the other parameter tables clear it).
    pub trainer_win_text: Option<String>,
    /// Trainer rostersheet id (`LASS_ROBIN`, `LEADER_BROCK`, ...) — set for
    /// trainer battles so the overworld can record the defeat.
    pub trainer_id: Option<String>,
    /// Level of the trainer's last party mon at battle creation (the prize
    /// formula uses this: 4 * lastLevel * classMoneyMult).
    pub trainer_last_level: u8,
    /// The trainer class's prize multiple (`gTrainerMoneyTable`), set with the
    /// battle so the win can name the amount the ROM does.
    pub trainer_money_mult: u32,
    /// The trainer's own defeat speech — the `lose_text` the `trainerbattle`
    /// macro carried (`EventScript_…`, resolved through the text corpus). The
    /// ROM prints it inside the battle (`STRINGID_TRAINER1LOSETEXT`).
    pub trainer_defeat_text: Option<String>,
    /// The player's name for battle messages (`{B_PLAYER_NAME}`).
    pub player_name: String,
    pub player_female: bool,
    /// AI script flags of the current trainer (battle_ai.h mask): bit0
    /// CHECK_BAD_MOVE, bit1 CHECK_VIABILITY, bit2 TRY_TO_FAINT. Ordinary wild
    /// battles have none and use the controller's random occupied-slot loop.
    pub ai_flags: u8,
    /// The player's gym badges (ShouldGetStatBadgeBoost, pokemon.c:2381):
    /// BADGE01 lifts his Attack, BADGE05 his Defense and BADGE07 both special
    /// stats, each by 110/100.
    pub badges: firered_data::BadgeBoosts,
    pub(crate) speed_badge: bool,
    pub obedience: firered_data::obedience::TrainerContext,
    /// The trainer's battle item tray (decomp `.items`, four slots) — the AI
    /// spends one on the rules in `ShouldUseItem`
    /// (battle_ai_switch_items.c:562-674).
    pub trainer_items: TrainerItems,
    /// Tower spirit battles dodge every ball, even after the Scope reveals them.
    pub ghost_battle: bool,
    /// The unidentified Tower ghost cannot exchange moves or reveal its species.
    pub ghost_concealed: bool,
    /// StartMarowakBattle returns a Boolean result instead of the usual outcome ID.
    pub marowak_event: bool,
    /// Safari Zone mode: no FIGHT/SWITCH — THROW BALL / RUN only.
    pub safari: bool,
    /// BATTLE_TYPE_ROAMER selects the special AI controller, not wild RNG.
    pub roamer: bool,
    /// Safari Zone bounce-escape chance (%) — per species
    /// (safariZoneFleeRate, decomp safariEscapeFactor formula).
    pub safari_flee_pct: u8,
    /// `safariEscapeFactor` itself: `safariZoneFleeRate * 100 / 1275`, floored
    /// at 2 (src/battle_main.c:2285-2287). The per-turn table is built from
    /// *this* number, in `Cmd_if_random_safari_flee`'s own integer order.
    pub(super) safari_escape_factor: u32,
    /// `gNumSafariBalls == 0` when the ball script asked
    /// (`BattleScript_ShakeBallThrow`, data/battle_scripts_2.s:107-113): the
    /// field runs `CB2_EndSafariBattle`'s out-of-balls branch.
    pub safari_no_balls: bool,
    /// Safari steps remaining (visit snapshot for the status panel).
    pub safari_steps_left: u32,
    /// Thrown-rock / bait counters (decomp safariRockThrowCounter).
    pub(super) safari_rock: u32,
    pub(super) safari_bait: u32,
    /// Safari capture factor (decomp safariCatchFactor): catchRate*100/1275
    /// at battle start; rock doubles it (cap 20), bait halves it (min 3);
    /// the rock counter expiring resets it to base.
    pub(super) safari_catch_factor: u32,
    /// The battle-start catch factor (reset target, battle_main.c:2284).
    pub(super) safari_catch_base: u32,
    /// Running ball-throw animation (ball_anim.rs choreography) plus the
    /// rolled capture outcome it resolves into.
    pub ball_anim: Option<crate::ball_anim::BallAnim>,
    pub(super) pending_ball: Option<PendingBall>,
    pub(super) pending_ball_enemy_action: Option<EnemyChoice>,
    pub(super) preselected_turn: Option<PreselectedTurn>,
    /// Original 6-frame `HandleInputChooseMove` -> `PlayerBufferExecCompleted` ->
    /// `HandleTurnActionSelectionState` -> `SetActionsAndBattlersTurnOrder` ->
    /// `CheckFocusPunch` -> `RunTurnActionsFunctions` handoff after confirming a move.
    pub(super) turn_handoff: u8,
    pub(super) trainer_ball: Option<Box<trainer_ball::TrainerBall>>,
    pub(super) capture_prefix: Option<Box<capture_prefix::Prefix>>,
    pub(super) native_capture_results: firered_data::capture_native::Results,
    pub(super) capture_storage_full: bool,
    pub(super) capture_capacity_refusal: bool,
    pub(super) safari_selection: Option<Box<safari_selection::Owner>>,
    pub(super) pending_ball_safari_generation: Option<u64>,
    /// HP bar scroll: side, currently-shown HP, target HP. The original
    /// scrolls the bar a pixel at a time (battle_interface.c MoveHPBar).
    pub hp_anim: Option<(bool, i32, u16)>,
    pub(super) hp_native:Option<(bool,crate::hp_bar::HpBar)>,
    /// M583: the HP the healthboxes show while a strike's own animation is in
    /// flight — `Some(v)` draws `v` instead of the live HP.  The decomp lands
    /// a strike's damage when its animation ends (the healthbox scrolls from
    /// there, `healthbarupdate`), so the port holds the pre-strike value on
    /// screen and catches up at the same beat.  [player, enemy].
    pub hp_show: [Option<u16>; 2],
    pub(super) strike_hp_target: [Option<u16>; 2],
    /// Whether a side's held box belongs to a **recoil** rather than to a
    /// strike's own damage (M1014).  The victim's box is let go at the end of
    /// the animation that just played; a *recoiling* attacker's own box is let
    /// go with it (M875's STRING SHOT replay) — but a side whose HP change
    /// belongs to a *later* strike of the same turn keeps holding.  The port
    /// used to release both sides at the first animation's end, which jumped
    /// the player's box before the foe's own move played (docs/regression-
    /// m1014 §1.4).
    pub(super) hp_hold_recoil: [bool; 2],
    pub(super) legacy_strike_hp_target: Option<(bool,u16)>,
    pub(super) hp_timeline_active: bool,
    pub(super) enemy_display: Option<(Mon, StatusCondition)>,
    /// The side whose strike animation is running (it catches up when the
    /// animation ends).  true = the enemy is the one about to be updated.
    pub(super) strike_show_side: Option<bool>,
    /// M583: a scripted strike's hit feedback (the victim's jitter + the
    /// effectiveness tint) is armed when the step applies and starts when the
    /// strike's animation ends — the same beat the damage lands on.
    pub(super) pending_hit: Option<(u32, bool)>,
    /// M867: the strike's own chain (`BattleScript_HitFromAtkString`,
    /// data/battle_scripts_1.s:253-272) — `attackstring` is the message that
    /// comes up with the step, and this tracks the beats *after* it:
    /// `waitanimation` (the move's anim script is still running), then the
    /// damage beats (`hitanimation`/`waitstate` + `healthbarupdate`/
    /// `datahpupdate`, the victim's shake and its bar), then `resultmessage`.
    /// `None` outside a strike.
    pub(super) strike: Option<StrikeBeat>,
    /// MAGNITUDE's strength line and the move whose animation is waiting for
    /// it (M892); `None` for every other strike.
    pub(super) pending_magnitude: Option<PendingMagnitude>,
    /// The animation that has not been created yet because its attack string
    /// is still printing (M1014), consumed by `StrikeBeat::Anim` the frame the
    /// line is up — a move's own script, or (M1072) a general-table label a
    /// delayed landing plays.  `None` the rest of the time — the same shape
    /// `pending_magnitude` gives MAGNITUDE.
    pub(super) pending_anim: Option<PendingAnim>,
    /// The first battle's Oak tutorial page while it owns the frame (M1014).
    /// `BATTLE_TYPE_FIRST_BATTLE` hands the controllers to
    /// `battle_controller_oak_old_man.c` / `battle_controller_opponent.c`,
    /// whose hooks insert one of the `gText_*` pages — the lab rival battle
    /// shows `gText_InflictingDamageIsKey` the moment the foe's HP bar lands.
    pub(super) oak_page: Option<Box<OakPage>>,
    /// The `FIRST_BATTLE_MSG_FLAG_*` bits of the pages already shown (M1014):
    /// the ROM keeps them in `gBattleStruct->simulatedInputState` and each
    /// hook is one-shot.
    pub(super) oak_pages_shown: u8,
    /// Which side's healthbox bar the running strike armed (`hp_anim`'s own
    /// side): `Some(true)` = the **foe's**, which is what the first battle's
    /// `gText_InflictingDamageIsKey` hook hangs off (M1014). Cleared when the
    /// bar lands and the page has had its look.
    pub(super) strike_bar_enemy: Option<bool>,
    /// The side of the last `Step::Attack` applied (M1014): the "…'s stat
    /// fell!" rider's own controller is this one, which is what decides
    /// whether the first battle's `gText_LoweringStats` hook fires (the ROM's
    /// hook lives in the *player's* controller alone).
    pub(super) last_attack_is_player: bool,
    /// `resultmessage`'s own line (`sText_NotVeryEffective` and friends),
    /// printed once the animation and the bar have landed.  `None` for a plain
    /// effective hit: the ROM prints nothing there and leaves the "used MOVE!"
    /// line up (`Cmd_resultmessage`'s `MSG_DISPLAY = 0`).
    pub(super) strike_result: Option<Vec<String>>,
    /// The player's exp strip while a gain is playing out (`battleBars[]`,
    /// src/battle_interface.c:1857-1884). `None` = the healthbox draws the
    /// live record's own fill; `Some` = the drawn strip is the animation's,
    /// and no press moves the script on until it lands
    /// (`Task_GiveExpWithExpBar` owns the battler, battle_controller_player.c:
    /// 1092-1131). A gain walks the bar once per level it passes through:
    /// fill to the end, the level-up's own beat, then the new level's range.
    pub exp_bar: Option<ExpBar>,
    /// The level-up's flash on the player's healthbox (`B_ANIM_LVL_UP`),
    /// running from the frame the bar's crawl landed until the ROM redraws
    /// the box (`LevelFlash`). The script waits it out — `Task_LaunchLvlUpAnim`
    /// keeps the battler until the redraw (`Task_UpdateLvlInHealthbox`).
    pub level_flash: Option<LevelFlash>,
    /// `drawlvlupbox`'s box while it is up: the pages sit on the player's
    /// healthbox and a press walks them (`Cmd_drawlvlupbox` states 6/8).
    pub level_box: Option<LevelUpBox>,
    /// Battle-side move chooser for Ether/PP-Up (FRLG opens the move
    /// selection menu in battle too): the bag item awaiting a slot pick.
    pub(super) pp_choice: Option<String>,
    /// Selection printer and controller return; commits STRUGGLE or restores moves.
    pub(super) move_selection_page: Option<SingleMoveSelectionPage>,
    /// Sound events fired so far, with battle-relative frames (the audio
    /// backend is not wired; the differential harness pins these).
    pub sfx_log: Vec<(u32, crate::ball_anim::BallSfx)>,
    /// The sound requests this battle made since the last drain, in the
    /// game's own event shape (M511): the game's `SfxBus` logs them with the
    /// frame and the ROM's player gates. Every battle-side cue ends up here —
    /// the ball choreography, the move animation's `playsound`s, the
    /// effectiveness/faint/exp cues and the battle's BGM changes — while the
    /// two legacy logs above/below keep their own (battle-relative) records.
    pub(super) pending_sfx: Vec<crate::sfx::SfxRequest>,
    pub(super) flute_script: Option<Box<crate::poke_flute::PokeFluteScript>>,
    /// The battle-start party tray (trainer battles only — wild battles never
    /// draw one, battle_main.c BattleIntroDrawPartySummaryScreens). It is
    /// created once the intro's lead-in has played (`tray_pending` holds the
    /// two sides' balls until then).
    pub party_tray: Option<PartyTray>,
    pub(super) tray_pending: Option<(Vec<TrayBall>, Vec<TrayBall>)>,
    /// The intro's own clock: the lead-in (the pictures slide in) runs to
    /// INTRO_LEAD_FRAMES, then the tray/greeting appear. A press skips it.
    pub intro_frame: u32,
    /// A wild battle's foe cried once its intro slide landed (M529).
    pub(super) wild_intro_cry: bool,
    /// The player's active mon is beeping its low-HP cue
    /// (`gBattleSpritesDataPtr->battlerData[player].lowHpSong`).
    pub(super) low_hp_song: bool,
    /// Frames into the healthbox entry slide (StartHealthboxSlideIn): None
    /// while the intro message holds the boxes off-screen, then 0..23 for the
    /// 115-px slide at 5 px/frame. Each side slides in with its own send-out.
    pub box_entry: Option<u32>,
    pub foe_box_entry: Option<u32>,
    /// Frames since the player's action menu opened — the bounce's sine clock
    /// (DoBounceEffect BOUNCE_HEALTHBOX/BOUNCE_MON from HandleInputChooseAction);
    /// None while the player's side is not bouncing.
    pub bounce_t: Option<u32>,
    /// The intro's send-out clock: None until "Go! <mon>!" has typed out (plus
    /// SEND_OUT_LEAD), then SEND_OUT_LEN frames of trainer slide-out / ball /
    /// flash / materialise / fade (docs/regression-m420). The phase stays
    /// `Intro` throughout.
    pub sendout_t: Option<u32>,
    /// "{Rival} sent out <mon>!" is up and typing; the foe's throw follows.
    pub foe_sendout_t: Option<u32>,
    pub(super) foe_sendout_pending: bool,
    /// "Go! <mon>!" is up and typing; the throw starts when it finishes.
    pub(super) sendout_pending: bool,
    pub(super) native_sendout_enabled: bool,
    pub(super) native_sendout_flags: u32,
    pub(super) native_sendout: Option<Box<battle_bridge::NativeSendout>>,
    /// Frame counter for the SFX log timebase.
    pub frame: u32,
    /// Hit animation: ticks remaining + target (true = the enemy side).
    pub hit_anim: Option<(u32, bool)>,
    /// Attacker dash: ticks remaining + whether the PLAYER is the attacker.
    pub dash_anim: Option<(u32, bool)>,
    /// Running move animation (move_anim.rs: the decomp battle-anim script
    /// interpreter) for the move currently resolving.
    pub move_anim: Option<Box<crate::move_anim::MoveAnim<'static>>>,
    pub(crate) studio_animations:std::collections::HashMap<String,crate::game::studio_scene_preview::PreparedAnimation>,
    pub(crate) studio_moves:std::collections::HashMap<String,(firered_data::MoveData,String)>,
    /// OPTION battle animation: off doubles the tick step (faster screen).
    pub anim_on: bool,
    /// Type-effectiveness of the LAST landed hit (5 / 10 / 20) — drives the
    /// panel tint (bluish for "not very", reddish for "super effective").
    pub last_eff: u16,
    pub(super) next_attack_result_sound: Option<u16>,
    pub(super) player_stages: StatStages,
    pub(super) enemy_stages: StatStages,
    pub(super) player_status: StatusCondition,
    // STATUS2_CONFUSION is volatile and never belongs in a party/save row.
    pub(super) player_confusion: u8,
    pub(super) enemy_confusion: u8,
    /// Active enemy status (roamer battles sync it back post-fight).
    pub enemy_status: StatusCondition,
    /// STATUS2_FOCUS_ENERGY equivalents (cleared on switch/battle start).
    pub(super) player_focus: bool,
    pub(super) enemy_focus: bool,
    /// TRUANT loaf toggle (Slaking alternates act/loaf).
    pub(super) player_truant: bool,
    pub(super) enemy_truant: bool,
    // Faint replacements are planned before residuals; their ROM entry is after them.
    pub(super) enemy_truant_late_entry: bool,
    /// LEECH_SEED planted on each side (end-of-turn 1/8 drain both ways).
    pub(super) player_seeded: bool,
    pub(super) enemy_seeded: bool,
    /// A PROTECT/DETECT shield active this turn (strike is absorbed).
    pub(super) player_protect: bool,
    pub(super) enemy_protect: bool,
    /// `gBattleCommunication[MISS_TYPE] == B_MSG_PROTECTED` (M1051): the
    /// strike this script is about to run was turned aside by the shield, so
    /// Consecutive protect-family uses (gDisableStructs.protectUses): each
    /// success halves the next one's odds, and a non-protect move resets it.
    pub(super) player_protect_uses: u8,
    pub(super) enemy_protect_uses: u8,
    /// ENDURE: this side survives a lethal hit at 1 HP this turn.
    pub(super) player_endure: bool,
    pub(super) enemy_endure: bool,
    /// Flinched this turn: the strike is skipped.
    pub(super) player_flinched: bool,
    pub(super) enemy_flinched: bool,
    pub(super) move_end_faints: [bool; 2],
    pub(super) move_end_turn_stopped: bool,
    // Native isFirstTurn: reset to 2 on entry, tick before each new turn.
    pub(super) player_first_turn: u8,
    pub(super) enemy_first_turn: u8,
    /// The foe spent its action on an item or a switch (`B_ACTION_USE_ITEM` /
    /// `B_ACTION_SWITCH`): it has no move action this turn at all — not even
    /// the "flinched!" line the flinch path prints.
    pub(super) enemy_action_spent: bool,
    /// Whether the player's action resolved first this turn. The fallback for
    /// `endturn_order` when the turn left no move choices behind.
    pub(super) last_player_first: bool,
    /// The moves each side picked this turn (`gChosenMoveByBattler`): the
    /// end-turn pass rebuilds the strike order from these (battle_util.c:
    /// 485-509), not from the order the turn actually ran in.
    pub(super) turn_player_move: Option<String>,
    pub(super) turn_enemy_move: Option<String>,
    /// The turn's shared QUICK_CLAW draw. The ROM rolls it once per turn
    /// (`gRandomTurnNumber`) and both the strike order and ENDTURN_ORDER read
    /// the same roll.
    pub(super) random_turn_number: u16,
    pub(super) player_quick_claw: bool,
    pub(super) enemy_quick_claw: bool,
    /// Must recharge next turn (HYPER_BEAM class; consumed on skip).
    pub(super) player_recharging: bool,
    pub(super) enemy_recharging: bool,
    /// MOVE_EFFECT_RECHARGE stores gCurrentMove, independently of LastMoves
    /// (a Metronome caller retains METRONOME in that history).
    pub(super) player_recharge_move: Option<String>,
    pub(super) enemy_recharge_move: Option<String>,
    /// Original controller chosenMovePositions survive a locked action.
    pub(super) native_chosen_move_positions: [Option<usize>;2],
    pub(super) enemy_selected_move_slot: Option<usize>,
    /// Trap turns remaining (WRAP/BIND...; 0 = free) and the move holding each
    /// side (the ROM's `wrappedMove`, read back by STRINGID_PKMNFREEDFROM).
    pub(super) player_trapped: u8,
    pub(super) enemy_trapped: u8,
    pub(super) player_wrap_move: Option<String>,
    pub(super) enemy_wrap_move: Option<String>,
    /// Infatuation flag (ATTRACT / CUTE_CHARM; no duration, 50% action skip).
    pub(super) player_love: u8,
    pub(super) enemy_love: u8,
    /// Player's completed hits in the current five-action ROLLOUT sequence.
    pub(super) rollout_count: u32,
    pub(super) enemy_rollout_count: u32,
    pub(super) player_defense_curl: bool,
    pub(super) enemy_defense_curl: bool,
    pub(super) player_minimized: bool,
    pub(super) enemy_minimized: bool,
    /// HITMARKER_OBEYS inherited by called/rebound moves.
    pub(super) current_move_obeyed: bool,
    /// MEAN_LOOK: the player cannot flee this battle.
    pub(super) player_locked: bool,
    /// MEAN_LOOK: the enemy stays (informational).
    pub(super) enemy_locked: bool,
    /// FORESIGHT / ODOR_SLEUTH (`STATUS2_FORESIGHT`, `Cmd_setforesight`,
    /// src/battle_script_commands.c:8127-8130): the *marked* battler's evasion
    /// stops counting and NORMAL/FIGHTING stop bouncing off its GHOST side
    /// (the `TYPE_FORESIGHT` marker row of sTypeEffectiveness,
    /// src/battle_main.c:422, cuts the table before the two GHOST-immunity
    /// rows). The mark sits on the target, either side can carry it.
    pub(super) player_foresight: bool,
    pub(super) enemy_foresight: bool,
    /// MIND_READER/LOCK_ON (STATUS3_ALWAYS_HITS_TURN(2), Cmd_setalwayshitflag):
    /// the player's next strike never misses. A two-turn counter ticked by
    /// ENDTURN_LOCK_ON, not a one-shot flag — the ROM spends it on the clock,
    /// so a lock whose strike never came still lapses on schedule.
    pub(super) player_lock_enemy: u8,
    /// MIND_READER/LOCK_ON: the enemy's next strike never misses.
    pub(super) enemy_lock_player: u8,
    /// MIST turns left (stat-drop protection) per side.
    pub(super) player_mist: u8,
    pub(super) enemy_mist: u8,
    /// SAFEGUARD turns left (status protection) per side.
    pub(super) player_safeguard: u8,
    pub(super) enemy_safeguard: u8,
    /// TAUNT turns left (the taunted side can't use status moves).
    pub(super) player_taunted: u8,
    pub(super) enemy_taunted: u8,
    /// YAWN pending per side (2 when set, ticks each turn; the side falls
    /// asleep when it reaches zero — i.e. at the end of the next turn).
    pub(super) player_yawn: u8,
    pub(super) enemy_yawn: u8,
    /// STOCKPILE charges per side (0..3, consumed by SPIT_UP/SWALLOW).
    pub(super) player_stockpile: u8,
    pub(super) enemy_stockpile: u8,
    /// GRUDGE/DESTINY_BOND armed flags (clear at end of the turn).
    pub(super) player_grudge: bool,
    pub(super) enemy_grudge: bool,
    pub(super) player_destiny: bool,
    pub(super) enemy_destiny: bool,
    /// Last hold item consumed per side (RECYCLE restore target).
    pub(super) player_last_consumed: Option<String>,
    pub(super) enemy_last_consumed: Option<String>,
    /// TOXIC accumulator per side (0 = regular poison; ticks up 1/16 max).
    pub(super) player_toxic_turns: u8,
    pub(super) enemy_toxic_turns: u8,
    /// NIGHTMARE flag per side (max/4 residual while asleep).
    pub(super) player_nightmare: bool,
    pub(super) enemy_nightmare: bool,
    /// REFLECT/LIGHT_SCREEN turns per side (halve non-crit hits).
    pub(super) player_reflect: u8,
    pub(super) enemy_reflect: u8,
    pub(super) player_light_screen: u8,
    pub(super) enemy_light_screen: u8,
    /// DISABLE lock per side: (move, turns left).
    pub(super) player_disabled: Option<(String, u8)>,
    pub(super) enemy_disabled: Option<(String, u8)>,
    /// ENCORE lock per side: (move, turns left).
    pub(super) player_encore: Option<(String, u8)>,
    pub(super) enemy_encore: Option<(String, u8)>,
    pub(super) player_encore_pos: usize,
    pub(super) enemy_encore_pos: usize,
    pub(super) player_encore_timer_start: u8,
    pub(super) enemy_encore_timer_start: u8,
    /// TORMENT per side + the last move each side actually used.
    pub(super) player_tormented: bool,
    pub(super) enemy_tormented: bool,
    pub(super) player_last_move: Option<String>,
    pub(super) enemy_last_move: Option<String>,
    pub(super) player_last_printed_move: Option<String>,
    pub(super) enemy_last_printed_move: Option<String>,
    /// `gBattleStruct->choicedMove` (include/battle.h:440) — the move a CHOICE
    /// BAND holder is locked into. Written once by `MOVEEND_CHOICE_MOVE`
    /// (src/battle_script_commands.c:4133-4162) and cleared by a switch-in
    /// (`SwitchInClearSetData`, src/battle_main.c:2426) or a faint
    /// (`FaintClearSetData`, :2490).
    pub(super) player_choiced: Option<String>,
    pub(super) enemy_choiced: Option<String>,
    /// The player's used-move history (decomp BATTLE_HISTORY.usedMoves fed by
    /// `RecordLastUsedMoveByTarget`, battle_ai_script_commands.c:458-470): the
    /// AI's `if_has_move_with_effect AI_TARGET` tests read this list, not the
    /// player's live moveset. Capped at 8 entries like the original.
    pub(super) player_used_moves: Vec<String>,
    /// CURSE flag per side (1/4 max night drain) + WISH countdown per side.
    pub(super) player_cursed: bool,
    pub(super) enemy_cursed: bool,
    pub(super) player_wish: u8,
    pub(super) enemy_wish: u8,
    pub(super) wish_names:[Option<String>;2],
    /// CHARGE per side (STATUS3_CHARGED_UP + chargeTimer, Cmd_setcharge
    /// battle_script_commands.c:8709-8714): while the two-turn counter runs,
    /// every electric strike doubles (Cmd_damagecalc :1217) and the flag is
    /// never spent by the strike — only ENDTURN_CHARGE clears it.
    pub(super) player_charged: u8,
    pub(super) enemy_charged: u8,
    /// The battle's turn tap (bumped once per resolved turn).
    pub(super) battle_turn: u32,
    /// Pokédex caught species at encounter creation. Repeat Ball checks
    /// the current battle species, which may change through Transform.
    pub caught_species: Vec<String>,
    /// Test-only enemy HP floor applied on queue refills
    /// (debug_weaken_enemies). Never read outside #[cfg(test)] builds.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) weaken_to: Option<u16>,
    /// INGRAIN per side (1/16 max recover at turn end; escape limit is
    /// not modelled).
    pub(super) player_ingrain: bool,
    pub(super) enemy_ingrain: bool,
    /// PERISH_SONG encoded status/timer:0 inactive;4..1 encode native3..0.
    pub(super) player_perish: u8,
    pub(crate) enemy_perish: u8,
    /// UPROAR lock turns per side + RAGE flag per side.
    pub(super) player_uproar: u8,
    pub(super) enemy_uproar: u8,
    pub(super) follow_me: [bool; 2],
    pub(super) player_rage: bool,
    pub(super) enemy_rage: bool,
    /// SPIKES layers per side (`gSideTimers[side].spikesAmount`, 0..=3):
    /// `player_spikes` counts the ones the player laid, which stand on the
    /// foe's side. Every switch-in is billed `maxHP / ((5 - layers) * 2)`.
    pub(super) player_spikes: u8,
    pub(super) enemy_spikes: u8,
    /// MAGIC_COAT armed this turn (deflects a foe status move).
    pub(super) player_magic_coat: bool,
    pub(super) enemy_magic_coat: bool,
    /// SNATCH armed this turn (steals a foe's upcoming status move).
    pub(super) player_snatch: bool,
    pub(super) enemy_snatch: bool,
    /// Two-turn charge pending per side (the charged move name).
    pub(super) player_chargeup: Option<String>,
    pub(super) enemy_chargeup: Option<String>,
    /// A pending battle-turn switch (resolved inside plan_turn so the foe's
    /// PURSUIT can strike first).
    pub(super) pending_switch: Option<usize>,
    pub(super) enemy_pending_switch: Option<usize>,
    /// IMPRISON used flags: the user's known moves are barred to the foe
    /// until the user switches out.
    pub(super) player_imprison: bool,
    pub(super) enemy_imprison: bool,
    /// EFFECT_TRANSFORM is in effect for this side (a repeat fails;
    /// cleared on switch-out, decomp STATUS2_TRANSFORMED).
    pub(super) player_transformed: bool,
    // Faint clears STATUS2_TRANSFORMED before the battle copy is discarded.
    // Retain PP provenance so the copied moves cannot update the party row.
    pub(super) player_fainted_transform: bool,
    pub(super) enemy_transformed: bool,
    // Transform uses the target for sprite shape, while original personality
    // stays on Mon for palette/gender and permanent party identity.
    pub(super) player_picture_personality: Option<u32>,
    pub(super) enemy_picture_personality: Option<u32>,
    pub(super) enemy_transform_original: Option<Box<Mon>>,
    /// Battle terrain (sNaturePowerMoves / sTerrainToType /
    /// Cmd_getsecretpowereffect read it; grass by default). The value is the
    /// `BATTLE_TERRAIN_*` id (src/battle_setup.c BattleSetup_GetTerrainId +
    /// src/battle_bg.c GetBattleTerrainOverride), so it also selects the
    /// battle background.
    pub terrain: u8,
    /// The win's trainer slide, as **frames elapsed** since it started
    /// (`OpponentHandleTrainerSlide` rebuilds the portrait with `x2 = 96` and
    /// walks it to 0 at -2 px a frame, src/battle_controller_opponent.c:
    /// 1151-1179) — `None` outside the win.
    pub(super) win_slide: Option<u32>,
    /// The opponent's `TRAINER_PIC_*` portrait (trainer battles, set by the
    /// overworld from the roster); shown while the intro text plays.
    pub trainer_pic: Option<String>,
    /// Lazily built shiny recolours of the two battle pictures (M381); the
    /// species tag invalidates the cache when a switch swaps the mon.
    pub(super) enemy_shiny: Option<(String, u32, Vec<u8>)>,
    pub(super) player_shiny: Option<(String, u32, Vec<u8>)>,
    /// The type of the last move that landed on this side (feeds
    /// CONVERSION_2, decomp gLastHitByType).
    pub(super) player_last_hit_type: Option<u8>,
    pub(super) enemy_last_hit_type: Option<u8>,
    pub(super) single_history: Box<move_end::History>,
    pub(super) single_move_end: Option<move_end::Pass>,
    pub(super) single_move_registers: Box<move_end::Registers>,
    pub(super) single_items: Box<move_end::ItemState>,
    /// Original gCurrentMove survives MoveEnd; ActionFinished/switch-in clear it.
    pub(super) native_current_move: Option<String>,
    pub(super) native_move_marker: u32,
    pub(super) single_action_owner: action_finished::Owner,
    pub(crate) turn_actions: turn_actions::Memory,
    pub(super) single_pending_faints: [bool; 2],
    pub(super) single_exp_due: bool,
    pub(super) single_required_switch: bool,
    pub(super) single_replacement_entry: bool,
    pub(super) single_pursuit_subscript: bool,
    pub(super) single_try_finish_returned: bool,
    // Native gBattleOutcome while the remaining selected slots still drain.
    // `outcome` is delivered to Game only after their actual AF callbacks.
    pub(super) single_pending_outcome: Option<BattleOutcome>,
    pub(super) single_absent: [bool; 2],
    pub(super) single_selected_absent: [bool; 2],
    /// MUD/WATER SPORT turns per side (halve electric/fire incoming hits).
    pub(super) player_mud_sport: u8,
    pub(super) enemy_mud_sport: u8,
    pub(super) player_water_sport: u8,
    pub(super) enemy_water_sport: u8,
    /// FURY_CUTTER consecutive-hit counter (0..5, resets on a miss).
    pub(super) fury_count: [u32; 2],
    /// One pending FUTURE_SIGHT / DOOM_DESIRE
    /// (`gWishFutureKnock.futureSight*`).  The ROM keys those arrays by
    /// *target* battler; the singles engine has exactly one target battler, so
    /// one slot covers it (a second use while one is pending fails, which is
    /// that same one-slot rule).
    pub(super) future_shot: Option<FutureShot>,
    /// A concurrent shot aimed at the other native battler position.
    pub(super) future_shot_other: Option<FutureShot>,
    /// Physical damage each side took this turn (COUNTER reflection).
    pub(super) player_took_phys: u16,
    pub(super) enemy_took_phys: u16,
    /// Special damage each side took this turn (MIRROR COAT).
    pub(super) player_took_special: u16,
    pub(super) enemy_took_special: u16,
    /// BIDE state: 0 idle, 1/2 charging (absorb), 3 release. Both sides
    /// carry the lock (`Cmd_setbide` writes `gLockedMoves` for either
    /// battler, src/battle_script_commands.c:6839-6846).
    pub(super) bide_phase: u8,
    pub(super) bide_stored: u32,
    pub(super) bide_lock: Option<String>,
    pub(super) enemy_bide_phase: u8,
    pub(super) enemy_bide_stored: u32,
    pub(super) enemy_bide_lock: Option<String>,
    /// SUBSTITUTE decoys' remaining HP (0 = none).
    pub(super) player_sub: u16,
    pub(super) enemy_sub: u16,
    /// Battle weather: 0 none / 1 rain / 2 sun / 3 sandstorm / 4 hail,
    /// with turns remaining (decomp gBattleWeather — simplified).
    pub(super) weather_forms: Box<weather::Runtime>,
    pub(super) transform: Box<transform::Runtime>,
    pub(super) weather: u8,
    pub(super) weather_turns: u8,
    /// The weather came from DRIZZLE / SAND_STREAM / DROUGHT: the ROM's
    /// B_WEATHER_*_PERMANENT bits, which the end-turn timers skip
    /// (battle_util.c:626-655) — it never runs out.
    pub(super) weather_permanent: bool,
    pub(super) map_weather_line: Option<String>,
    /// RESOURCE_FLAG_FLASH_FIRE per side: the bearer has absorbed a fire move,
    /// so its own fire moves are ×1.5 (pokemon.c:2644).
    pub(super) player_flash_fire: bool,
    pub(super) enemy_flash_fire: bool,
    /// RAMPAGE lock: the player is forced into this move for the remaining
    /// turns (0 = not raging).
    pub(super) forced_move: Option<String>,
    /// The enemy's own rampage lock (the port used to lock only the player).
    pub(super) enemy_forced_move: Option<String>,
    pub(super) player_rampage: u8,
    pub(super) enemy_rampage: u8,
    /// `HITMARKER_UNABLE_TO_USE_MOVE` per side: the end-turn chain's UPROAR and
    /// THRASH entries cancel their locks when the bearer lost the turn
    /// (battle_util.c:930-948, :973-976).
    pub(super) player_couldnt_move: bool,
    pub(super) enemy_couldnt_move: bool,
    /// SEMI_INVULNERABLE lock: phase 0 = preparing (evasive), 1 = release
    /// turn, 2 = none.
    pub(super) invuln_lock: Option<String>,
    pub(super) invuln_phase: u8,
    pub(super) phase: BattlePhase,
    /// 0 = FIGHT, 1 = RUN (action menu); move cursor in MoveSelect.
    pub(super) cursor: usize,
    pub(super) move_cursor: usize,
    pub(super) native_last_used_ability:u8,
    /// Message lines shown in the message box.
    pub message: Vec<String>,
    /// The current message types out (the ROM's text printer; menu prompts
    /// appear whole). `typed_frames` counts the frames since it was set.
    pub typing: bool,
    pub typed_frames: u32,
    /// The OPTION's TEXT SPEED (0 = SLOW, 1 = MID, 2 = FAST) — the printer's
    /// `sTextSpeedFrameDelays` reading (8/4/1 frames a character, M267/M898).
    /// The ROM's battle box takes it per message (`BattlePutTextOnWindow` →
    /// `GetTextSpeedSetting()`), so the game writes this every frame from its
    /// own option (`FireRedGame::update`); a `Battle` built by a test keeps
    /// the default MID.
    pub text_speed: u8,
    /// The switch-in abilities' lines still to show *before* the action menu
    /// (M711): the weather / TRACE / INTIMIDATE lines the intro's own script
    /// prints (`BattleScript_IntimidateActivates`, data/battle_scripts_1.s:
    /// 3985-4002). Each entry is one box; a `\n` inside it is the second row.
    pub(super) intro_ability_lines: Vec<String>,
    /// The intro's ability boxes are up and the action menu waits behind the
    /// last of them (M711).
    pub(super) abilities_pending: bool,
    /// One-shot note for a single-move PP restorer (ETHER line) — replaces
    /// the default "HP restored!" line.
    pub(super) pp_restored_note: Option<String>,
    /// Frames the current step's beat lasts when nothing is pressed (M1014):
    /// the ROM's own rhythm for that step — a line's printing time plus the
    /// `waitmessage B_WAIT_TIME_LONG` that follows it, or the plain count for
    /// a step with no line. Set by [`Battle::apply_step_text`]; the old fixed
    /// 60-frame hold it replaces did not depend on the step at all.
    pub(super) step_beat: u32,
    pub(super) learn_page: Option<crate::game::BattleLearnPage>,
    pub(super) learn_se_left: u32,
    pub(super) native_text: Option<crate::battle_text::Message>,
    pub(super) native_text_pool: Option<crate::battle_text::WindowPool>,
    pub(super) native_text_epoch_seed: u64,
    /// Original Cmd_waitmessage counter; None until the PC printer registers.
    pub(super) native_message_wait: Option<u16>,
    pub(super) native_text_audio: Vec<crate::mail_message::Sound>,
    pub(super) native_se_playing: bool,
    pub(super) nickname_prompt_ready: bool,
    pub(super) native_nickname_command:crate::battle_text::NicknameCommand,
    /// The current port has no linked-battle host; an eventual link host must
    /// set this actual mode before registration, never synthesize A presses.
    pub(crate) native_text_link: bool,
    pub(crate) native_text_quest_log_playback: bool,
    pub(super) pending_exp_grant: Option<ExpGrant>,
    pub(super) exp_sound_pending: bool,
    pub(super) planned_exp_records: Vec<Option<Mon>>,
    /// Turn resolution steps (pre-computed, replayed on input).
    pub(super) live_strike_execution: bool,
    pub(super) pending_single_damage:Option<Box<SinglePreparedDamage>>,
    pub(super) pending_single_post:Option<Box<SinglePreparedDamage>>,
    pub(super) pending_defrost_icon:Option<bool>,
    pub(super) single_faint:Option<SingleFaint>,
    pub(super) single_destiny_bond:Option<SingleDestinyBond>,
    pub(super) single_residual:Option<SingleResidual>,
    pub(super) single_future_attack:Option<SingleFutureAttack>,
    pub(super) wrap_residual_caption:Option<Vec<String>>,
    pub(super) single_shed_skin:Option<SingleShedSkin>,
    pub(super) single_endturn_heal:Option<SingleEndTurnHeal>,
    pub(super) single_endturn_weather:Option<SingleEndTurnWeather>,
    pub(super) single_move_heal:Option<move_heal::MoveHeal>,
    pub(super) single_present:Option<Box<present::Present>>,
    pub(super) single_multi_hit:Option<multi_hit::Sequence>,
    pub(super) present_trace:Option<serde_json::Value>,
    pub(super) next_attack_printed:bool,
    pub(super) next_animation_damage:Option<i32>,
    /// gBattleMovePower survives fixed-damage commands. AI damage estimates
    /// and the regular damage formula both write this animation input.
    pub(super) last_calculated_power: u16,
    pub(super) move_heal_main_tail:Option<Box<crate::move_anim::MoveAnim<'static>>>,
    pub(super) present_main_tail:Option<Box<crate::move_anim::MoveAnim<'static>>>,
    pub(super) live_endturn_execution:bool,
    pub(super) faint_hidden:[bool;2],
    pub(super) substitute_picture:[Option<bool>;2],
    pub(super) single_move_controller:Option<SingleMoveController>,
    pub(super) single_substitute_cost:Option<SingleSubstituteCost>,
    pub(super) substitute_move_body:[bool;2],
    pub(super) defer_action_execution: bool,
    pub(super) live_switch_cancelled: bool,
    pub(super) script: Vec<Step>,
    pub(super) script_pos: usize,
    pub(super) run_tries: u8,
    pub outcome: Option<BattleOutcome>,
    pub(crate) rng: EncounterRng,
    /// The party (index 0 is the active battler); switches swap to the front.
    pub(super) party: Vec<Mon>,
    /// Bag snapshot for this battle (counts synced on finish).
    pub bag: firered_data::Bag,
    /// The battle bag's own screen state (pocket tab, list cursor, A menu):
    /// the ROM runs the same bag menu here as in the field
    /// (`CB2_BagMenuFromBattle`, item_menu.c:350-353).
    pub bag_state: Box<BattleBag>,
    pub(super) old_man: bool,
    pub(super) old_man_clock: u16,
    pub(super) old_man_throw_pending: bool,
    pub(super) old_man_caught: bool,
    pub(super) old_man_caught_ball: Option<(crate::ball_anim::BallKind, crate::ball_anim::BallFrame)>,
    pub(super) old_man_saved_bag: Option<firered_data::Bag>,
    /// Native POKEDUDE battle controller; its party/bag never belongs to the
    /// actual save and it has its own action, move and voiceover scripts.
    pub(super) pokedude: Option<Box<crate::teachy_battle::Pokedude>>,
    pub(super) pokedude_caught_ball: Option<(crate::ball_anim::BallKind, crate::ball_anim::BallFrame)>,
    /// The PP item's party screen (`EnterPartyFromItemMenuInBattle`,
    /// party_menu.c:5883-5900): (item, party cursor, frames up). Set while
    /// its move chooser is on top too.
    pub(super) item_party: Option<(String, usize, u32)>,
    pub(super) item_party_input: crate::mailbox_party_input::Cursor,
    /// The move chooser's own state: (item, party index, move cursor)
    /// (`ShowMoveSelectWindow` on the party screen, party_menu.c:4548-4571).
    pub(super) item_move: Option<(String, usize, usize)>,
    /// M868: the party screen's HP while an item heals it
    /// (`Task_PartyMenuModifyHP`, party_menu.c:1674-1690 — one point a frame,
    /// and it *writes the party mon* as it goes): (slot, shown, target,
    /// recovered).
    pub(super) item_party_hp: Option<(usize, u16, u16, u16)>,
    /// The line the party screen's band prints once that crawl lands
    /// (`Task_DisplayHPRestoredMessage`, :4525-4537):
    /// "{mon}'s HP was restored\nby {n} point(s)."  `None` = the usual
    /// "Use on which POKéMON?" band.
    pub(crate) item_party_line: Option<String>,
    /// The line is a *spent* item's (a press closes the party screen and the
    /// turn goes to the foe); a refusal's line just clears, the screen stays
    /// up for another pick (`ItemUseCB_Medicine`'s no-effect path,
    /// party_menu.c:4449-4455).
    pub(super) item_party_used: bool,
    /// Cursor in the switch list.
    pub(super) single_party: Option<Box<super::party::Menu>>,
    pub(super) single_replacement: Box<super::replacement::Runtime>,
    pub(super) switch_cursor: usize,
    /// The party screen's CANCEL-side cursor memory: the row the cursor came
    /// from when it jumped to the current mon's box (`lastSelectedSlot`).
    pub(super) switch_last_slot: usize,
    /// The party screen's refusal line ("X is already in battle!").
    pub(super) switch_msg: Option<String>,
    /// Frames the party screen has been up (the selected icon's 12-frame
    /// bounce, `SpriteCB_BouncePartyMonIcon`).
    pub(super) switch_t: u32,
    /// Caught mon, handed to the caller on finish.
    pub caught: Option<Mon>,
    /// The caught mon did not fit the party: `finish` leaves it in `caught`
    /// and sets this, and the caller sends it to the PC (`SendMonToPC`,
    /// src/pokemon.c:3708-3740).
    pub caught_to_pc: bool,
    pub(super) caught_delivery_requested: bool,
    pub(super) caught_delivered: bool,
    pub(super) caught_skip_pc_message: bool,
    pub(super) caught_naming_enter_fade: Option<crate::fade::FastBlackFade>,
    pub(super) caught_naming_ready: bool,
    pub(super) caught_naming_return: capture::NamingReturn,
    pub(super) caught_ending: capture::Ending,
    /// The ball that made the catch was a SAFARI BALL (`jumpifhalfword CMP_EQUAL,
    /// gLastUsedItem, ITEM_SAFARI_BALL`, data/battle_scripts_2.s:73-77): the
    /// capture counter skips it.
    pub caught_in_safari: bool,
    pub(super) capture_stat_requested: bool,
    /// The caught species is new to the Pokédex (`trysetcaughtmondexflags`):
    /// the ball script prints "…data was added to the POKéDEX." only then.
    pub caught_new_dex: bool,
    /// The caller supplies the complete original magic/var/flag predicate.
    pub national_dex_enabled: bool,
    /// The line `givecaughtmon` prints when the caught mon cannot fit the
    /// party: the *caller* owns the PC boxes, so it composes the whole
    /// sentence ahead of time (`gCaughtMonStringIds`,
    /// src/battle_message.c:1245-1251 + data/text/pc_transfer.inc:1-8).
    pub transfer_line: Option<String>,
    /// YES is waiting on the naming callback; the captured mon stays here.
    pub nicknaming: bool,
    /// `Cmd_displaydexinfo`'s page while the catch script is sitting on it
    /// (M861): the battle is still here, the page is an overlay over it.
    pub dex_info: Option<DexInfo>,
    /// Original trysetcaughtmondexflags/Register writes, consumed by Game.
    pub(super) dex_registration_request: Option<DexFlagRequest>,
    /// displaydexinfo leaves its rebuilt backdrop up after the page closes.
    pub(super) caught_backdrop: bool,
    /// The TYPE_STEEL type id (set from the dex on update; MAGNET_PULL
    /// escape screen).
    pub steel_type_id: u8,
    /// The TYPE_FLYING type id (set from the dex on update). `Cmd_switchineffects`
    /// (:4971-4975) needs it in the *display* path, where no Pokedex is at hand.
    pub flying_type_id: u8,
    /// origin[battle slot] = game party slot the mon came from (switches
    /// permute the battle copy; identity-correct write-back at finish).
    pub origin: Vec<usize>,
    /// Tracks which original party slots (`0..6`) already had their faint friendship
    /// penalty settled (or entered battle already at `0 HP`).
    pub(super) faint_friendship_settled: [bool; 6],
    /// sent_in[battle slot]: the mon entered battle (exp participants).
    pub sent_in: Vec<bool>,
    /// Every fainted enemy as (species, level, sent-in game slots snapshot)
    /// — Cmd_getexp runs per faint (M824: the exp lands here, in the battle).
    pub fainted_enemies: Vec<(String, u8, Vec<usize>)>,
    /// Legacy settlement queue. Single battles now request full-set learning
    /// at Step::LearnMoveAsk while the battle is still resolving.
    pub exp_learns: Vec<(usize, String)>,
    pub move_learn: Option<(usize, String)>,
    /// The evolutions the level-ups opened, `(game slot, from, to)`: the
    /// field plays them after the battle (`TryEvolvePokemon`) and only on a
    /// win.
    pub exp_evolutions: Vec<(usize, String, String)>,
}
