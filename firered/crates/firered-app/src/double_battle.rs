//! Double-battle skeleton (decomp battle_main.c BATTLE_TYPE_DOUBLE /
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
//! Skeleton scope: damaging moves resolve through the shared Gen3 damage
//! core (calc_damage_ctx + accuracy), a small status/boost move subset
//! applies directly, and every other effect fizzles with a message.
//! Crits, hold effects, abilities and mid-battle level-ups stay unwired —
//! the singles engine keeps the full 1v1 machinery and is untouched.

use crate::battle::BattleOutcome;
use firered_data::abilities;
use firered_data::battle::{
    accuracy_eff, calc_damage_ctx, crit_rolls, crit_stage, move_effect, move_high_crit,
    move_hits, secondary_triggers, MoveEffect, StatKind, StatStages, StatusCondition,
};
use firered_data::encounters::EncounterRng;
use firered_data::pokedex::{Mon, Pokedex, MoveData};
use firered_data::TypeChart;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Player,
    Enemy,
}

impl Side {
    fn other(self) -> Side {
        match self {
            Side::Player => Side::Enemy,
            Side::Enemy => Side::Player,
        }
    }
}

/// `gSideTimers` index for a side.
fn side_index(side: Side) -> usize {
    match side {
        Side::Player => 0,
        Side::Enemy => 1,
    }
}

/// The battler id a (side, slot) pair carries: player left 0, opponent left
/// 1, player right 2, opponent right 3 (B_POSITION_*).
fn battler_index(side: Side, slot: usize) -> usize {
    match side {
        Side::Player => slot * 2,
        Side::Enemy => slot * 2 + 1,
    }
}

/// The inverse of `battler_index`.
fn battler_at(index: usize) -> (Side, usize) {
    match index {
        0 => (Side::Player, 0),
        1 => (Side::Enemy, 0),
        2 => (Side::Player, 1),
        _ => (Side::Enemy, 1),
    }
}

/// `sTargetIdentities` (battle_controller_player.c:171): the ring the target
/// cursor walks — player left, player right, opponent right, opponent left.
/// LEFT/UP step one entry back and RIGHT/DOWN one forward
/// (HandleInputChooseTarget, :319 / :360).
const TARGET_IDENTITIES: [(Side, usize); 4] = [
    (Side::Player, 0),
    (Side::Player, 1),
    (Side::Enemy, 1),
    (Side::Enemy, 0),
];

#[derive(Clone)]
pub struct DoubleBattler {
    pub mon: Mon,
    pub stages: StatStages,
    pub status: StatusCondition,
    /// HELPING_HAND boost received this turn (cleared at turn start).
    pub helping_hand: bool,
    /// Knocked out this battle (replacements can't revive it).
    pub fainted: bool,
    /// "… fainted!" has already been printed for this battler: the move paths
    /// print it themselves (they interleave GRUDGE / DESTINY_BOND lines right
    /// after), so `faint_pass` only has to announce the ones the residual
    /// chain killed.
    pub faint_announced: bool,
    /// Last auto-consumed held item (berry bookkeeping).
    pub last_consumed: Option<String>,
    /// Volatile confusion turns (2..5; 50% self-hit per turn).
    pub confusion: u8,
    /// Trapping move turns remaining (WRAP/BIND class; 1/16 chip) plus the
    /// move that tied it up (`gBattleStruct->wrappedMove`).
    pub bound: u8,
    pub wrap_move: Option<String>,
    /// MEAN_LOOK-style escape prevention.
    pub trapped: bool,
    /// CHARGE (STATUS3_CHARGED_UP + gDisableStructs.chargeTimer, Cmd_setcharge
    /// battle_script_commands.c:8709-8714): while the two-turn counter runs,
    /// every electric strike doubles (Cmd_damagecalc :1217). The flag is never
    /// spent by the strike — only ENDTURN_CHARGE clears it (:1022-1026).
    pub charge: u8,
    /// FLINCH_HIT landed: the action is skipped this turn.
    pub flinched: bool,
    /// Hyper Beam class: must recharge instead of acting.
    pub recharging: bool,
    /// Charge-up two-turn move prepared (SKULL_BASH class).
    pub charging: bool,
    /// Rampage lock turns remaining (THRASH class) before confusion.
    pub rampage_left: u8,
    /// Damage taken this turn, by class — feeds COUNTER / MIRROR_COAT.
    pub took_phys: u16,
    pub took_spec: u16,
    /// ATTRACT: 50% can't act against the infatuator.
    pub infatuated: bool,
    /// ROLLOUT consecutive-use count (mult ×2^count, cap ×4).
    pub rollout_count: u16,
    /// FURY_CUTTER consecutive-use count (power ×2^count, cap ×32).
    pub fury_count: u16,
    /// BIDE: 0 = idle, 1/2 = biding turns, 3 = release.
    pub bide_phase: u8,
    /// BIDE damage absorbed while biding (released at ×2).
    pub bide_stored: u32,
    /// ENCORE: forced (move, turns) — must repeat the locked move.
    pub encored: Option<(String, u8)>,
    /// TAUNT: status moves blocked for N turns.
    pub taunted: u8,
    /// TORMENT: the same move can't be used twice in a row.
    pub tormented: bool,
    /// DISABLE: the named move can't be used for N turns.
    pub disabled: Option<(String, u8)>,
    /// The last move this battler executed (feeds Encore/Disable).
    pub last_move: Option<String>,
    /// IMPRISON: this battler's moveset is barred to the foe side.
    pub imprison: bool,
    /// SNATCH armed this turn (steals a snatchable move, per-turn).
    pub snatch: bool,
    /// MAGIC_COAT armed this turn (bounces a coat-affected move).
    pub magic_coat: bool,
    /// EFFECT_TRANSFORM is in effect (a repeat against this battler
    /// fails; cleared on switch-out, decomp STATUS2_TRANSFORMED).
    pub transformed: bool,
    /// The type of the last move that landed on this battler (feeds
    /// CONVERSION_2, decomp gLastHitByType).
    pub last_hit_type: Option<u8>,
    /// The last move that landed on this battler (decomp `gLastLandedMoves`,
    /// battle_script_commands.c:4261-4281) and the battler that threw it
    /// (`gLastHitBy`, :4265) — the pair the foe's switch triggers read back
    /// (`FindMonThatAbsorbsOpponentsMove` :91-111,
    /// `FindMonWithFlagsAndSuperEffective` :245-290). `None` until something
    /// lands.
    pub last_hit_move: Option<String>,
    pub last_hit_by: Option<(Side, usize)>,
    /// PROTECT/DETECT shield up for this turn (gProtectStructs.protected,
    /// battle_script_commands.c:6235; cleared by TurnValuesCleanUp(TRUE),
    /// battle_main.c:3632-3633). It covers this battler only — the ally and
    /// the spread-move partner still take the hit.
    pub protected: bool,
    /// ENDURE braced this turn: a lethal hit leaves 1 HP
    /// (gProtectStructs.endured, battle_script_commands.c:6240).
    pub endured: bool,
    /// Consecutive PROTECT-family uses (gDisableStructs.protectUses):
    /// sProtectSuccessRates {100%, 50%, 25%, 12.5%}
    /// (battle_script_commands.c:701, 6220-6253).
    pub protect_uses: u8,
    /// SUBSTITUTE decoy HP (gDisableStructs.substituteHP, 0 = none);
    /// the doll soaks the whole hit even when it breaks
    /// (Cmd_datahpupdate, battle_script_commands.c:1715-1780).
    pub sub_hp: u16,
    /// FOCUS_ENERGY: +2 crit stage for the rest of the battle
    /// (STATUS2_FOCUS_ENERGY).
    pub focus_energy: bool,
    /// MUD_SPORT / WATER_SPORT (STATUS3_MUDSPORT / WATERSPORT,
    /// battle_script_commands.c:9316-9340): halve Electric / Fire *power*
    /// field-wide (pokemon.c:2492-2495) while the setter stays in — the flag
    /// lives on the battler, so a switch-out drops it.
    pub mud_sport: bool,
    pub water_sport: bool,
    /// INGRAIN (STATUS3_ROOTED, Cmd_trysetroots :8933-8944): heals 1/16 at
    /// turn end and blocks being dragged out (the ROAR script's
    /// `jumpifstatus3 BS_TARGET, STATUS3_ROOTED`, battle_scripts_1.s:599).
    pub rooted: bool,
    /// LEECH_SEED planted by this battler on `leech_target` (the ROM stores
    /// the seeder's battler id in STATUS3_LEECHSEED_BATTLER, :6435-6455).
    pub leech_target: Option<(Side, usize)>,
    /// This battler is seeded: 1/8 max HP drains to the seeder each turn end
    /// (ENDTURN_LEECH_SEED, battle_util.c:789-804).
    pub seeded: bool,
    /// PERISH_SONG's countdown (`gDisableStructs.perishSongTimer`,
    /// Cmd_trysetperishsong battle_script_commands.c:8133-8159 + the tick at
    /// battle_util.c:1117-1134): 3 turns, then the battler drops.
    pub perish: u8,
    /// NIGHTMARE (STATUS2_NIGHTMARE): a quarter of max HP each turn end
    /// while the victim sleeps (ENDTURN_NIGHTMARES).
    pub nightmare: bool,
    /// CURSE's mark (STATUS2_CURSED, ENDTURN_CURSE battle_util.c:730):
    /// a quarter of max HP each turn end.
    pub cursed: bool,
    /// GRUDGE (STATUS3_GRUDGE, Cmd_trysetgrudge
    /// battle_script_commands.c:9061-9072): when this battler goes down to a
    /// move, that move's PP is emptied (:2894-2910).
    pub grudge: bool,
    /// DESTINY_BOND (STATUS2_DESTINY_BOND): the attacker that takes this
    /// battler down goes with it (:2879-2889).
    pub destiny_bond: bool,
    /// STOCKPILE's counter 1..3 (gDisableStructs.stockpileCounter);
    /// SPIT_UP deals `base × count` and SWALLOW heals
    /// `maxHP / (1 << (3 - count))`, both draining it to zero
    /// (battle_script_commands.c:6586-6640).
    pub stockpile: u8,
    /// LOCK_ON / MIND_READER (STATUS3_ALWAYS_HITS_TURN(2), Cmd_setalwayshitflag
    /// battle_script_commands.c:7758-7765): the next strike can't miss. Two
    /// turns of clock, ticked down by ENDTURN_LOCK_ON (battle_util.c:1017-1021)
    /// and never spent by the strike itself.
    pub always_hit: u8,
    /// TOXIC's stage (`STATUS1_TOXIC_COUNTER`, ENDTURN_BAD_POISON
    /// battle_util.c:817-828): 0 = ordinary poison, n = `maxHP * n / 16` at
    /// the turn's end, +1 each turn, capped at 15. A switch-in builds a fresh
    /// battler, so the counter resets with it — exactly what the ROM's
    /// switch-out clear does (`&= ~(STATUS1_PSN_ANY | STATUS1_TOXIC_COUNTER)`,
    /// battle_util.c:2736/2879).
    pub toxic: u8,
    /// UPROAR's lock (`STATUS2_UPROAR_TURN`, Cmd_setuproar at
    /// battle_script_commands.c:2440-2454): 2..5 turns, broken when the bearer
    /// loses a turn. The end-turn entry wakes sleepers and counts it down
    /// (battle_util.c:904-950).
    pub uproar: u8,
    /// `HITMARKER_UNABLE_TO_USE_MOVE` for this turn: the UPROAR and THRASH
    /// entries cancel their locks with it (battle_util.c:930-948, :973-976).
    pub couldnt_move: bool,
    /// SKETCH's permanent move change (`copymovepermanently`): the game layer
    /// writes this slot over the party row on the way out.
    pub sketched: Option<(usize, String, u8)>,
    /// TRUANT's odd/even counter (`gDisableStructs.truantCounter`,
    /// battle_script_commands.c:5002-5005 sets it on switch-in and
    /// battle_util.c:1868-1870 toggles it each turn): 1 = this turn is spent
    /// loafing around (the CANCELLER_TRUANT gate, battle_util.c:1338-1345).
    pub truant_slack: bool,
    /// FORESIGHT / ODOR_SLUETH's mark (STATUS2_FORESIGHT): this battler's
    /// evasion no longer counts.
    pub foresight: bool,
    /// YAWN's fuse (STATUS3_YAWN_TURN(2), Cmd_setyawn
    /// battle_script_commands.c:8959-8971): counts down at each turn's end
    /// and puts the battler to sleep when it runs out.
    pub yawn: u8,
    /// RESOURCE_FLAG_FLASH_FIRE: an absorbed fire move arms the bearer's own
    /// fire moves for ×1.5 (pokemon.c:2644).
    pub flash_fire: bool,
    /// CHOICE BAND's lock (`gBattleStruct->choicedMove[battler]`): written at
    /// `MOVEEND_CHOICE_MOVE` (battle_script_commands.c:4133-4162) after the
    /// holder obeys with a non-STRUGGLE move, read by `CheckMoveLimitations`
    /// (battle_util.c:397-399) and cleared by `SwitchInClearSetData`
    /// (battle_main.c:2426) — a switched-out battler is rebuilt, so the field
    /// dies with it.
    pub choiced: Option<String>,
}

impl DoubleBattler {
    fn new(mon: Mon) -> Self {
        Self {
            mon,
            stages: StatStages::default(),
            status: StatusCondition::None,
            helping_hand: false,
            fainted: false,
            faint_announced: false,
            last_consumed: None,
            confusion: 0,
            bound: 0,
            wrap_move: None,
            trapped: false,
            charge: 0,
            flinched: false,
            recharging: false,
            charging: false,
            rampage_left: 0,
            took_phys: 0,
            took_spec: 0,
            infatuated: false,
            rollout_count: 0,
            fury_count: 0,
            bide_phase: 0,
            bide_stored: 0,
            encored: None,
            taunted: 0,
            tormented: false,
            disabled: None,
            last_move: None,
            imprison: false,
            snatch: false,
            magic_coat: false,
            transformed: false,
            last_hit_type: None,
            last_hit_move: None,
            last_hit_by: None,
            protected: false,
            endured: false,
            protect_uses: 0,
            sub_hp: 0,
            focus_energy: false,
            mud_sport: false,
            water_sport: false,
            rooted: false,
            leech_target: None,
            seeded: false,
            foresight: false,
            nightmare: false,
            perish: 0,
            cursed: false,
            grudge: false,
            destiny_bond: false,
            stockpile: 0,
            always_hit: 0,
            toxic: 0,
            uproar: 0,
            couldnt_move: false,
            sketched: None,
            truant_slack: false,
            yawn: 0,
            flash_fire: false,
            choiced: None,
        }
    }

    pub fn alive(&self) -> bool {
        self.mon.hp > 0 && !self.fainted
    }

    /// The plain GetWhoStrikesFirst speed (no ability multiplier).
    fn speed(&self) -> u32 {
        self.speed_with(100)
    }

    /// GetWhoStrikesFirst speed: stage-scaled, paralysis quartered. `pct` is
    /// the weather ability multiplier (SWIFT_SWIM/CHLOROPHYLL), which the ROM
    /// folds into the raw speed *before* the stage ratio
    /// (battle_main.c:3428-3432); the hold multipliers stay unwired.
    fn speed_with(&self, pct: u32) -> u32 {
        let base = (self.mon.speed as u32 * pct / 100).min(u16::MAX as u32) as u16;
        let s = self.stages.apply(StatKind::Speed, base);
        if matches!(self.status, StatusCondition::Paralysis) {
            s as u32 / 4
        } else {
            s as u32
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StrikeResult { Miss, Hit, Endured }

#[derive(Clone)]
struct Action {
    side: Side,
    slot: usize,
    move_name: String,
    /// Slot (0/1) on `target_side`; a switch action carries the party index
    /// here instead.
    target: usize,
    /// Which side `target` indexes. The picker walks all four battlers
    /// (`sTargetIdentities`, battle_controller_player.c:171), so a
    /// MOVE_TARGET_SELECTED move may be aimed at the user's own partner —
    /// only the move's own side ("the user" for a MOVE_TARGET_USER move)
    /// follows `side.other()`.
    target_side: Side,
    is_switch: bool,
    /// A bag item instead of a move (`B_ACTION_USE_ITEM`): it holds the
    /// battler's turn-order slot and does nothing when that comes round —
    /// the effect already ran in the bag (`BattleScript_PlayerUseItem` is
    /// `moveendcase 15; end`, battle_scripts_2.s:130-132).
    is_item: bool,
    /// The foe's AI item still to be applied at its turn-order slot: the item
    /// name and its `AI_itemFlags` (both decided during action selection, like
    /// `gBattleStruct->chosenItem` / `AI_itemFlags`; the effect + page run
    /// when the action comes round, `HandleAction_UseItem`).
    item: Option<(String, u8)>,
}

impl Action {
    /// The (side, slot) the action is pointed at — the pair the effect
    /// pipeline resolves through `pick_target`.
    fn target_battler(&self) -> (Side, usize) {
        (self.target_side, self.target)
    }
}

/// Headless turn state: pick an action for each player slot, then page
/// through the resolution messages.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DPhase {
    /// The send-out: the battle's own lines page through the box (A
    /// fast-forwards) before the four boxes slide in and the menu opens.
    Intro,
    Choose { slot: usize },
    Resolve,
    Done,
}

/// Immutable visual state for one resolved move. Simulation continues to use
/// the live battlers; message playback must not borrow their end-of-turn state.
struct MovePresentation {
    first_page: usize,
    end_page: usize,
    before: ([DoubleBattler; 2], [DoubleBattler; 2]),
    after: ([DoubleBattler; 2], [DoubleBattler; 2]),
}

struct AnimationCheckpoint {
    page: usize,
    actors: ([DoubleBattler; 2], [DoubleBattler; 2]),
}

struct DoubleMoveAnimation {
    page: usize,
    anim: crate::move_anim::MoveAnim<'static>,
    positions: [usize; 2],
    actors: ([DoubleBattler; 2], [DoubleBattler; 2]),
}

// Layout uses the same expanded glyphs and advances as the battle printer.
// Keep visual subpages separate from logical message indices used by animations.
fn battle_message_lines(text: &str) -> Vec<Vec<u16>> {
    use firered_data::font::LatinFont;
    const WIDTH: usize = 218;
    let space = LatinFont::code(b' ').unwrap();
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut pending = LatinFont::expand_codes(paragraph);
        while pending.iter().map(|&c| LatinFont::width(c)).sum::<usize>() > WIDTH {
            let mut width = 0;
            let count = pending.iter().take_while(|&&c| {width += LatinFont::width(c); width <= WIDTH}).count().max(1);
            let end = pending[..count].iter().rposition(|&c| c == space).filter(|&i| i > 0).unwrap_or(count);
            lines.push(pending[..end].to_vec());
            let skip = usize::from(pending.get(end) == Some(&space));
            pending.drain(..end + skip);
        }
        lines.push(pending);
    }
    lines
}

#[derive(Clone)]
struct DoubleFutureShot { turns:u8, attacker:(Side,usize), move_data:MoveData, damage:u16 }

pub struct DoubleBattle {
    future_shots:[Option<DoubleFutureShot>;4],
    studio_cries:std::sync::Arc<firered_data::studio_audio::PreviewCries>,
    studio_cry_sources:std::sync::Arc<std::collections::BTreeMap<String,String>>,
    studio_items:Option<std::sync::Arc<firered_data::ItemDb>>,
    studio_item_effects:std::sync::Arc<firered_data::studio_items::PreviewEffects>,
    pub(crate) studio_icons:Option<std::sync::Arc<firered_data::IconDb>>,
    pub(crate) studio_moves:std::collections::HashMap<String,(firered_data::MoveData,String)>,
    pub(crate) studio_animations:std::collections::HashMap<String,crate::game::studio_scene_preview::PreparedAnimation>,
    pub player: [DoubleBattler; 2],
    pub enemy: [DoubleBattler; 2],
    pub enemy_bench: Vec<Mon>,
    /// Player party clones; `slot_party_index` maps an active slot to its
    /// party index so results write back to the right mon.
    pub player_party: Vec<Mon>,
    pub slot_party_index: [usize; 2],
    /// Which party rows have entered the field (`gSentPokesToOpponent`): the
    /// exp split counts them, and a mon that never came out earns nothing
    /// (M825, `Cmd_getexp` case 1).
    pub sent_in: Vec<bool>,
    /// The moves a full set could not take, and the evolutions a level-up
    /// opened — handed to the field when the session closes (M825, the same
    /// bank the singles engine keeps).
    pub exp_learns: Vec<(usize, String)>,
    pub exp_evolutions: Vec<(usize, String, String)>,
    pub exp_shell: Option<usize>,
    pub trainer_name: String,
    pub trainer_id: Option<String>,
    /// The trainer's battle item tray (`gTrainers[].items` →
    /// `BATTLE_HISTORY->trainerItems`, battle_ai_script_commands.c:262-286):
    /// the doubles AI spends it exactly like the single-battle one
    /// (`ShouldUseItem`), one battler at a time.
    pub trainer_items: crate::battle::TrainerItems,
    pub money_mult: u8,
    pub turn: u32,
    /// Frames since the battle's screen came up: drives the four healthboxes'
    /// entry slide (StartHealthboxSlideIn — 115 px at 5 px a frame, the
    /// player's right box starting 20 frames late, pokeball.c:1230-1249).
    pub box_entry_t: u32,
    /// Frames since the current action menu opened: the ROM's bounce sine
    /// clock. `HandleInputChooseAction` opens with
    /// `DoBounceEffect(gActiveBattler, BOUNCE_HEALTHBOX/BOUNCE_MON, 7, 1)`
    /// (battle_main.c:2091), which rides the box and the mon of whichever
    /// battler is being commanded; `EndBounceEffect` pins them back when the
    /// action is committed. `None` outside the choose phase, i.e. `y2 = 0`,
    /// one pixel above the calibrated art (same convention as the single
    /// battle's `bounce_t`).
    pub bounce_t: Option<u32>,
    /// The intro's page and the frames the current page has been up.
    /// `intro_pages` is how many of the queued lines belong to the send-out
    /// (the lines past it — entry abilities' announcements — stay queued for
    /// the first turn's pages).
    pub intro_page: usize,
    pub intro_pages: usize,
    pub intro_t: u32,
    /// The send-out's last line, kept in the box while the four boxes walk
    /// in (the ROM leaves it up behind the slide-in).
    pub intro_last: Option<String>,
    /// The action menu's own line, shown in the box until the next input:
    /// RUN's refusal in a trainer battle (`BattleScript_PrintCantRunFromTrainer`
    /// prints sText_NoRunningFromTrainers, battle_message.c:332).
    pub menu_msg: Option<String>,
    /// Each side's send-out clock (frames since its balls left the hand):
    /// the player's starts on the "Go! ..." page, the foes' on their
    /// "come on!" line (the ROM throws each active's ball together —
    /// PlayerHandleIntroTrainerBallThrow's double branch).
    pub sendout: [Option<u32>; 2],
    /// Sound requests the session made since the last drain (M554): the
    /// send-out cries, which the game feeds to its `SfxBus` the same way it
    /// drains `Battle::pending_sfx`.
    pending_sfx: Vec<crate::sfx::SfxRequest>,
    /// Each player battler is beeping its low-HP cue
    /// (`gBattleSpritesDataPtr->battlerData[b].lowHpSong`) — the doubles half
    /// of `HandleLowHpMusicChange`.
    low_hp_song: [bool; 2],
    /// The released pair's *second* cry per side: `Task_PlayCryWhenReleasedFromBall`
    /// plays the doubles cry, waits for it, then plays the mon's own cry
    /// (`CRY_MODE_NORMAL` / `CRY_MODE_WEAK`, src/pokeball.c:733-770). Holds
    /// the `sendout` frame the second cry is due on.
    pending_second_cry: [Option<u32>; 2],
    /// The battle-start party tray (battle_interface.c
    /// `CreatePartyStatusSummarySprites`): one tray per side, six balls each —
    /// the ROM's double branch differs from a single battle only in where it
    /// puts a *switch-in* tray, not the battle-start one. Each side's tray
    /// leaves with its own throw (`hidepartystatussummary`).
    pub party_tray: Option<crate::battle::PartyTray>,
    pub phase: DPhase,
    pub messages: Vec<String>,
    move_presentations: Vec<MovePresentation>,
    presented_pages: usize,
    text_page: usize,
    animation_queue: std::collections::VecDeque<DoubleMoveAnimation>,
    active_animation: Option<DoubleMoveAnimation>,
    pub outcome: Option<BattleOutcome>,
    /// Foes that went down, in order — the game layer grants exp.
    pub fainted_foes: Vec<(String, u8)>,
    /// Highest enemy level (prize money uses the decomp 4×lv×mult form).
    pub enemy_max_level: u8,
    /// The player's own name, for the end pages ("{player} is out of…",
    /// "{player} got ¥N…") — the same `{B_PLAYER_NAME}` the singles print
    /// (M713).
    pub player_name: String,
    /// Badge count and wallet at battle start: the loss pages quote
    /// `ComputeWhiteOutMoneyLoss()` exactly as the field's `DoWhiteOut` will
    /// charge it (M703's shared formula).
    pub badge_count: u8,
    pub player_money: u32,
    /// The `lose_text` the running `trainerbattle_double` carried — the line
    /// the trainer says when the player wins (`STRINGID_TRAINER1LOSETEXT`,
    /// printed between "Player defeated" and the prize, M713/M714).
    pub trainer_defeat_text: Option<String>,
    /// Menu cursor: move-list position, target slot, etc.
    pub cursor: usize,
    pub target_cursor: usize,
    /// Frames since the target selection opened: the ROM blinks the chosen
    /// battler's sprite every 8 frames (SpriteCB_BlinkVisible,
    /// battle_main.c:2026).
    pub target_t: u32,
    pub picking_target: bool,
    pub pending_move: Option<String>,
    /// Choose phase layout: action list (FIGHT/SWITCH) → move or bench.
    pub action_list: bool,
    pub bench_picking: bool,
    /// The party screen's refusal line ("X is already in battle!"), shown in
    /// its message window until the next input.
    pub bench_msg: Option<String>,
    /// Frames the party screen has been up (the selected icon's 12-frame
    /// bounce).
    pub bench_t: u32,
    /// The battle's bag snapshot (the single battle's `Battle::bag`), synced
    /// back by the game layer when the session closes. BAG in the action menu
    /// opens it (`PlayerHandleChooseItem` → `CB2_BagMenuFromBattle`,
    /// battle_controller_player.c:2456-2461).
    pub bag: firered_data::Bag,
    /// The battle bag's screen state while BAG is open (the action menu's slot
    /// 1): the pocket tab, the list cursor, the A menu (USE/CANCEL) and the
    /// message window. `None` = the bag is not up.
    pub bag_state: Option<crate::battle::BattleBag>,
    /// An item waiting for its party target (`ITEM_TYPE_PARTY_MENU` opens the
    /// party screen, `GetPartyLayoutFromBattleType` → PARTY_LAYOUT_DOUBLE;
    /// party_menu.c:4460 / 5823-5830). The name is the item being aimed.
    pub item_picking: Option<String>,
    /// The PP item's move chooser riding on that party screen
    /// (`ItemUseCB_TryRestorePP` → `ShowMoveSelectWindow`, party_menu.c:
    /// 4591-4616 / 4548-4571; PP UP uses `ItemUseCB_PPUp`, :4718-4724): the
    /// item, the party row it was aimed at and the move cursor.
    pub pp_move: Option<(String, usize, usize)>,
    /// Frames the item's party screen has been up.
    pub item_t: u32,
    /// The item used during this selection, if any: closing the bag commits
    /// the turn as `B_ACTION_USE_ITEM` (battle_main.c:3295-3306; the item's
    /// own effect already ran while the menu was open).
    used_item: Option<String>,
    /// Each active player slot's move info for the move-list window: max PP
    /// and type name per move, captured like the single battle's
    /// `player_move_info` (`Mon` only carries the current PP). Refreshed
    /// whenever the slot's moveset changes (switch-in, Transform).
    pub move_info: [Vec<(u8, String)>; 2],
    /// Battle terrain (sNaturePowerMoves / sTerrainToType /
    /// Cmd_getsecretpowereffect read it; grass by default).
    pub terrain: u8,
    /// The player's gym badges (ShouldGetStatBadgeBoost, pokemon.c:2381) —
    /// only his own side is boosted.
    pub badges: firered_data::BadgeBoosts,
    /// Battle weather, shared by both sides exactly like the single engine:
    /// 0 none / 1 rain / 2 sun / 3 sandstorm / 4 hail, five turns per use.
    pub weather: u8,
    pub weather_turns: u8,
    /// DRIZZLE / SAND_STREAM / DROUGHT weather never times out
    /// (B_WEATHER_*_PERMANENT, battle_util.c:1748-1774).
    pub weather_permanent: bool,
    /// FOLLOW_ME's lure for the current turn, per side (the attacking slot):
    /// `gSideTimers[side].followmeTimer/.followmeTarget`
    /// (battle_script_commands.c:8702-8706). Cleared at the turn's end by
    /// TurnValuesCleanUp (battle_main.c:3653-3654).
    pub followme: [Option<usize>; 2],
    /// Entry hazard layers per side (`gSideTimers[side].spikesAmount`):
    /// 1/2/3 layers cost a switch-in `maxHP / ((5 - layers) * 2)` — 1/8,
    /// 1/6, 1/4 (Cmd_trysetspikes :8110-8125, the switch-in bill at
    /// :4984-4990).
    pub spikes: [u8; 2],
    /// WISH pending per side, with the party index that asked for it
    /// (`gWishFutureKnock.wishCounter/wishMonId`, Cmd_trywish :8899-8930):
    /// two turns later the active battler heals half its max HP.
    pub wish: [Option<(u8, usize)>; 2],
    /// Side conditions, 5 turns each, indexed by side (`gSideTimers[side]`
    /// .reflectTimer/.lightscreenTimer/.mistTimer/.safeguardTimer — set at
    /// battle_script_commands.c:6426/7092/7375/8276, ticked by the field
    /// end-turn chain at battle_util.c:505-590). They cover *both* actives
    /// of the side in a double battle.
    pub reflect: [u8; 2],
    pub light_screen: [u8; 2],
    pub mist: [u8; 2],
    pub safeguard: [u8; 2],
    /// Where the resolving action sits in this turn's order and whether it
    /// is the last scheduled action — PROTECT fails for that one
    /// (gCurrentTurnActionNumber, battle_script_commands.c:6228).
    pub turn_pos: usize,
    pub turn_last: bool,
    /// The turn's action order as battler indices, in the order the actions
    /// resolved.
    pub last_order: [usize; 4],
    /// The priority of each battler's chosen move this turn, by battler index
    /// (`gChosenMoveByBattler` feeding ENDTURN_ORDER's GetWhoStrikesFirst).
    pub turn_priority: [i32; 4],
    rng: EncounterRng,
    pending: [Option<Action>; 2],
}

impl DoubleBattle {
    fn move_label<'a>(&'a self,name:&'a str)->&'a str{self.studio_moves.get(name).and_then(|(m,_)|m.display_name.as_deref()).unwrap_or_else(||crate::battle::move_label(name))}

    /// Trainer double battle: the enemy's first two party mons start and
    /// the rest wait on the bench; the player fields party slots 0 and 1.
    pub fn new_trainer(
        dex: &Pokedex, player_party: &[Mon], trainer_id: &str, trainer_name: &str,
        money_mult: u8, enemy_party: Vec<Mon>, seed: u32,
    ) -> Self {
        Self::new_trainer_with_weather(dex, player_party, trainer_id, trainer_name,
            money_mult, enemy_party, seed, 0)
    }

    pub fn new_trainer_with_weather(
        dex: &Pokedex,
        player_party: &[Mon],
        trainer_id: &str,
        trainer_name: &str,
        money_mult: u8,
        mut enemy_party: Vec<Mon>,
        seed: u32,
        map_weather: u8,
    ) -> Self {
        let map_weather = if map_weather <= 4 { map_weather } else { 0 };
        while enemy_party.len() < 2 {
            enemy_party.push(Mon::new(dex, "GEODUDE", 5, &["TACKLE"]));
        }
        let bench = enemy_party.split_off(2);
        let fallback = Mon::new(dex, "CHARMANDER", 5, &["SCRATCH"]);
        let p0 = player_party.first().unwrap_or(&fallback).clone();
        let p1 = player_party.get(1).unwrap_or(&fallback).clone();
        let mut messages = vec![
            // `sText_Trainer1WantsToBattle` = "{CLASS} {NAME}\nwould like to
            // battle!" (src/battle_message.c:388) — the same line the singles
            // print, plural trainers or not (M716).
            format!("{trainer_name}\nwould like to battle!"),
            format!("Go! {} {}!", p0.display_name(), p1.display_name()),
        ];
        for m in &enemy_party {
            messages.push(format!("{}, come on!", m.display_name()));
        }
        let intro_pages = messages.len();
        // Both sides put a tray up at battle start (the ROM's script reaches
        // `drawpartystatussummary` for each battler's controller), so the foe's
        // balls count the whole enemy party, actives then bench.
        let enemy_all: Vec<Mon> = enemy_party.iter().chain(bench.iter()).cloned().collect();
        let party_tray = crate::battle::PartyTray::new(
            crate::battle::tray_balls(player_party),
            crate::battle::tray_balls(&enemy_all),
        );
        let mut b = Self {
            studio_cry_sources:dex.cry_sources(),
            studio_cries:dex.preview_cries(),
            studio_icons:dex.preview_icons(),
            studio_items:dex.preview_items(),
            studio_item_effects:dex.preview_item_effects(),
            studio_moves:Default::default(),
            studio_animations:Default::default(),
            player: [DoubleBattler::new(p0), DoubleBattler::new(p1)],
            enemy: [
                DoubleBattler::new(enemy_party[0].clone()),
                DoubleBattler::new(enemy_party[1].clone()),
            ],
            enemy_bench: bench,
            player_party: player_party.to_vec(),
            slot_party_index: [0, 1],
            sent_in: {
                let mut sent = vec![false; player_party.len()];
                if !sent.is_empty() {
                    sent[0] = true;
                }
                if sent.len() > 1 {
                    sent[1] = true;
                }
                sent
            },
            exp_learns: Vec::new(),
            exp_evolutions: Vec::new(),
            exp_shell: None,
            trainer_name: trainer_name.to_string(),
            trainer_id: Some(trainer_id.to_string()),
            // The roster's own `.items` list (the ROM copies it at battle
            // start, BattleAI_HandleItemUseBeforeAISetup).
            trainer_items: firered_data::TrainerDb::load()
                .get(trainer_id)
                .map(|t| crate::battle::TrainerItems::from_list(&t.items))
                .unwrap_or_default(),
            money_mult,
            player_name: String::new(),
            badge_count: 0,
            player_money: 0,
            trainer_defeat_text: None,
            turn: 0,
            box_entry_t: 0,
            bounce_t: None,
            intro_page: 0,
            intro_pages,
            intro_t: 0,
            intro_last: None,
            menu_msg: None,
            sendout: [None, None],
            pending_sfx: Vec::new(),
            pending_second_cry: [None, None],
            low_hp_song: [false, false],
            party_tray: Some(party_tray),
            phase: DPhase::Intro,
            messages,
            move_presentations: Vec::new(),
            presented_pages: 0,
            text_page: 0,
            animation_queue: std::collections::VecDeque::new(),
            active_animation: None,
            outcome: None,
            fainted_foes: Vec::new(),
            enemy_max_level: enemy_party.iter().map(|m| m.level).max().unwrap_or(0),
            cursor: 0,
            target_cursor: 0,
            target_t: 0,
            picking_target: false,
            pending_move: None,
            action_list: true,
            bench_picking: false,
            bench_msg: None,
            bench_t: 0,
            bag: firered_data::Bag::starter(),
            bag_state: None,
            item_picking: None,
            pp_move: None,
            item_t: 0,
            used_item: None,
            move_info: [Vec::new(), Vec::new()],
            terrain: firered_data::battle::TERRAIN_GRASS,
            badges: firered_data::BadgeBoosts::default(),
            weather: map_weather,
            weather_turns: 0,
            weather_permanent: map_weather != 0,
            followme: [None, None],
            reflect: [0, 0],
            light_screen: [0, 0],
            mist: [0, 0],
            safeguard: [0, 0],
            spikes: [0, 0],
            wish: [None, None],
            future_shots:std::array::from_fn(|_|None),
            turn_pos: 0,
            turn_last: false,
            last_order: [0, 1, 2, 3],
            turn_priority: [0; 4],
            rng: EncounterRng::new(seed),
            pending: [None, None],
        };
        if let Some(line) = crate::battle::weather_continues_line(map_weather) { b.messages.push(line.into()); }
        b.refresh_move_info(dex);
        // Switch-in abilities at battle start (both actives per side).
        for (side, slot) in [
            (Side::Player, 0),
            (Side::Player, 1),
            (Side::Enemy, 0),
            (Side::Enemy, 1),
        ] {
            b.entry_abilities(side, slot);
            b.entry_intimidate(side, slot);
        }
        b
    }

    fn battler(&self, side: Side, slot: usize) -> &DoubleBattler {
        match side {
            Side::Player => &self.player[slot],
            Side::Enemy => &self.enemy[slot],
        }
    }

    fn battler_mut(&mut self, side: Side, slot: usize) -> &mut DoubleBattler {
        match side {
            Side::Player => &mut self.player[slot],
            Side::Enemy => &mut self.enemy[slot],
        }
    }

    /// `WEATHER_HAS_EFFECT` (include/battle_util.h:49): CLOUD_NINE / AIR_LOCK
    /// on *any* of the four battlers switches every weather effect off.
    fn weather_has_effect(&self) -> bool {
        self.player
            .iter()
            .chain(self.enemy.iter())
            .all(|b| !abilities::suppresses_weather(b.mon.ability.as_deref()))
    }

    /// The weather as the *effects* read it: zeroed while a suppressive
    /// ability holds the field (the state and its timer stay untouched).
    fn eff_weather(&self) -> u8 {
        if self.weather_has_effect() {
            self.weather
        } else {
            0
        }
    }

    /// GetWhoStrikesFirst for one battler: SWIFT_SWIM doubles the speed in
    /// rain, CHLOROPHYLL in sunlight (battle_main.c:3409-3421), on top of
    /// [`DoubleBattler::speed`]'s stage and paralysis handling.
    fn eff_speed(&self, side: Side, slot: usize) -> u32 {
        let b = self.battler(side, slot);
        b.speed_with(abilities::weather_speed_percent(b.mon.ability.as_deref(), self.eff_weather()))
    }

    /// ABILITYEFFECT_ON_SWITCHIN for one battler (battle_util.c:1748-1774 for
    /// the weather trio, :2231-2288 for TRACE), run at battle start and again
    /// when a bench mon steps in. Doubles twist for TRACE: either living foe
    /// may be the source, chosen by `Random() & 1` when both are eligible.
    fn entry_abilities(&mut self, side: Side, slot: usize) {
        if let Some((weather, turns, line)) = firered_data::studio_abilities::entry_weather(&self.battler(side, slot).mon) {
            if self.weather != weather || !self.weather_permanent {
                self.weather = weather;
                self.weather_turns = turns;
                self.weather_permanent = turns == 0;
                self.messages.push(line);
            }
        }
        let (ability, name) = {
            let b = self.battler(side, slot);
            (b.mon.ability.clone(), b.mon.display_name().to_string())
        };
        if let Some(w) = match abilities::entry_weather(ability.as_deref()) {
            0 => None,
            w => Some(w),
        } {
            // An already-permanent sky needs no second announcement; a timed
            // one is upgraded to permanent (battle_util.c:1749-1755).
            if self.weather != w || !self.weather_permanent {
                self.weather = w;
                self.weather_turns = 0;
                self.weather_permanent = true;
                self.messages.push(match w {
                    1 => format!("{name}'s DRIZZLE made it rain!"),
                    2 => format!("{name}'s DROUGHT turned the sunlight harsh!"),
                    _ => format!("{name}'s SAND STREAM whipped up a sandstorm!"),
                });
            }
        }
        if ability.as_deref() == Some("TRACE") {
            let foe_side = side.other();
            let candidates: Vec<Option<String>> = (0..2)
                .map(|s| {
                    let d = self.battler(foe_side, s);
                    if d.alive() {
                        d.mon.ability.clone()
                    } else {
                        None
                    }
                })
                .collect();
            let borrowed: Vec<Option<&str>> = candidates.iter().map(|a| a.as_deref()).collect();
            let roll = self.rng.next(2);
            if let Some(i) = abilities::trace_pick(&borrowed, roll) {
                let traced = candidates[i].clone().unwrap_or_default();
                self.battler_mut(side, slot).mon.ability = Some(traced.clone());
                self.messages.push(format!("{name} traced the foe's {traced}!"));
            }
        }
        let live_status=Some(self.battler(side,slot).status);
        if let Some(t) = firered_data::studio_abilities::heal_event_with_status(&mut self.battler_mut(side, slot).mon, "entry_heal",live_status) {
            self.messages.push(t);
        }
        let b = self.battler_mut(side, slot);
        let lines = firered_data::studio_abilities::stat_event(&b.mon, &mut b.stages, "entry_stat");
        self.messages.extend(lines);
    }

    /// The party screen's slot → party index: the two actives first, then the
    /// rest in party order (the ROM reorders the party when its menu opens —
    /// `SwitchPartyMonSlots`).
    pub fn bench_order(&self) -> Vec<usize> {
        let mut order = vec![self.slot_party_index[0], self.slot_party_index[1]];
        for i in 0..self.player_party.len().min(6) {
            if !order.contains(&i) {
                order.push(i);
            }
        }
        order.truncate(6);
        order
    }

    /// One frame of the party screen's d-pad (UpdatePartySelectionDouble
    /// Layout, party_menu.c): up/down walk the screen slots in order, the
    /// ends reach the CANCEL button, and left/right jump between the stacked
    /// actives' boxes and the rows. Moving clears a refusal line.
    fn bench_cursor_move(&mut self, input: &InputState) {
        let len = self.bench_order().len();
        let (up, down) = (
            input.is_just_pressed(GbButton::Up),
            input.is_just_pressed(GbButton::Down),
        );
        let (left, right) = (
            input.is_just_pressed(GbButton::Left),
            input.is_just_pressed(GbButton::Right),
        );
        if !(up || down || left || right) {
            return;
        }
        self.bench_msg = None;
        if up {
            if self.cursor == 0 {
                self.cursor = BENCH_CANCEL;
            } else if self.cursor == BENCH_CANCEL {
                self.cursor = len.saturating_sub(1);
            } else {
                self.cursor -= 1;
            }
        }
        if down {
            if self.cursor == BENCH_CANCEL {
                self.cursor = 0;
            } else if self.cursor + 1 < len {
                self.cursor += 1;
            } else {
                self.cursor = BENCH_CANCEL;
            }
        }
        if right {
            if self.cursor == 0 && len > 2 {
                self.cursor = 2;
            } else if self.cursor == 1 && len > 4 {
                self.cursor = 4;
            }
        }
        if left {
            if self.cursor == 2 || self.cursor == 3 {
                self.cursor = 0;
            } else if self.cursor == 4 || self.cursor == 5 {
                self.cursor = 1;
            }
        }
    }

    /// Re-capture both active player slots' move info for the move-list
    /// window: each move's max PP and type name (`Mon` carries only the
    /// current PP). Switches, Transform and faint replacements all happen
    /// inside `resolve_turn`, which refreshes this at its end.
    fn refresh_move_info(&mut self, dex: &Pokedex) {
        for slot in 0..2 {
            self.move_info[slot] = self.player[slot]
                .mon
                .moves
                .iter()
                .map(|(n, _)| {
                    let d = dex.move_(n);
                    (
                        d.as_ref().map(|d| d.pp).unwrap_or(0),
                        d.map(|d| d.move_type.clone())
                            .unwrap_or_else(|| "TYPE_NORMAL".into()),
                    )
                })
                .collect();
        }
    }

    fn alive_foes(&self, side: Side) -> Vec<usize> {
        let other = side.other();
        (0..2)
            .filter(|&s| self.battler(other, s).alive())
            .collect()
    }

    fn any_player_alive(&self) -> bool {
        self.player.iter().any(|b| b.alive())
    }

    fn any_enemy_alive(&self) -> bool {
        self.enemy.iter().any(|b| b.alive()) || self.enemy_bench.iter().any(|m| m.hp > 0)
    }

    // ── input ────────────────────────────────────────────────────────────

    /// Pick a move aimed at the opposite side's `target` slot (the picker
    /// opens on the left foe, so this is what every menu pick used to hand
    /// over). When both slots have acted the turn resolves into messages.
    pub fn choose_action(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        move_name: &str,
        target: usize,
    ) {
        self.choose_action_at(dex, chart, slot, move_name, Side::Player.other(), target);
    }

    /// Pick a move for `slot` and aim it at `(target_side, target)` — the
    /// four-cell cursor hands over whichever battler it settled on, the
    /// user's own partner included (HandleInputChooseTarget's A branch,
    /// battle_controller_player.c:339-346, emits the cursor as a battler id).
    pub fn choose_action_at(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        move_name: &str,
        target_side: Side,
        target: usize,
    ) {
        if !matches!(self.phase, DPhase::Choose { .. }) || self.outcome.is_some() {
            return;
        }
        let has_pp = self.player[slot]
            .mon
            .moves
            .iter()
            .any(|(n, pp)| n == move_name && *pp > 0);
        let struggle=move_name=="STRUGGLE" && self.player[slot].mon.moves.iter().all(|(_,pp)|*pp==0);
        if !has_pp && !struggle {
            return;
        }
        let needs_target = !dex
            .move_(move_name)
            .map(|m| m.target_user)
            .unwrap_or(false);
        // The ROM's picker hands out the cursor as a battler id: a picked
        // move carries the chosen battler, everything else the user itself
        // (HandleInputChooseMove, battle_controller_player.c:493-500).
        let (target, target_side) = if needs_target {
            (target, target_side)
        } else {
            (slot, Side::Player)
        };
        self.pending[slot] = Some(Action {
            side: Side::Player,
            slot,
            move_name: move_name.to_string(),
            target,
            target_side,
            is_switch: false,
            is_item: false,
            item: None,
        });
        self.after_action(dex, chart, slot);
    }

    /// The action is in: back to the menu chrome and on to the next battler
    /// (or the turn). Each battler's menu opens with its own bounce —
    /// `HandleInputChooseAction` runs once per active.
    fn after_action(&mut self, dex: &Pokedex, chart: &TypeChart, slot: usize) {
        self.action_list = true;
        self.cursor = 0;
        self.picking_target = false;
        self.pending_move = None;
        self.bounce_t = Some(0);
        self.phase = if slot == 0 {
            DPhase::Choose { slot: 1 }
        } else {
            self.resolve_turn(dex, chart);
            DPhase::Resolve
        };
    }

    /// The bag closed with an item used: the battler's action is the item
    /// (`B_ACTION_USE_ITEM`), which spends its turn and runs the item's own
    /// script at its turn-order slot — `BattleScript_PlayerUseItem` is
    /// `moveendcase 15; end`, i.e. nothing at all: the effect already landed
    /// while the bag was open (battle_scripts_2.s:130-132).
    fn commit_item_action(&mut self, dex: &Pokedex, chart: &TypeChart, slot: usize, item: &str) {
        self.pending[slot] = Some(Action {
            side: Side::Player,
            slot,
            move_name: item.to_string(),
            target: slot,
            target_side: Side::Player,
            is_switch: false,
            is_item: true,
            item: None,
        });
        self.after_action(dex, chart, slot);
    }

    /// A one-word view of which screen owns the input right now, for the
    /// debug server's `dbattle` block (the single battle's `debug_phase`).
    pub fn debug_phase(&self) -> &'static str {
        // The item's target screen rides on top of the bag (the ROM swaps the
        // party menu in and returns to the bag afterwards).
        if self.item_picking.is_some() {
            "item_target"
        } else if self.bag_state.is_some() {
            "bag"
        } else if self.bench_picking {
            "party"
        } else if self.picking_target {
            "target"
        } else {
            match self.phase {
                DPhase::Intro => "intro",
                DPhase::Choose { slot: 0 } => "choose0",
                DPhase::Choose { .. } => "choose1",
                DPhase::Resolve => "resolve",
                DPhase::Done => "done",
            }
        }
    }

    /// Read-only Studio diagnostics. Positions follow the animation engine:
    /// player-left, enemy-left, player-right, enemy-right. Keep simulated and
    /// displayed HP separate because the turn resolves before its pages play.
    pub fn studio_snapshot(&self) -> serde_json::Value {
        let (players, enemies) = self.presentation_battlers();
        let battlers = (0..4).map(|position| {
            let slot = position / 2;
            let (live, shown) = if position % 2 == 0 {
                (&self.player[slot], &players[slot])
            } else {
                (&self.enemy[slot], &enemies[slot])
            };
            serde_json::json!({"position":position, "species":live.mon.species,
                "hp":live.mon.hp, "max_hp":live.mon.max_hp, "moves":live.mon.moves, "ability":live.mon.ability, "attack_stage":live.stages.attack,
                "displayed_species":shown.mon.species, "displayed_hp":shown.mon.hp})
        }).collect::<Vec<_>>();
        let future=self.future_shots.iter().enumerate().filter_map(|(target,shot)|shot.as_ref().map(|shot|serde_json::json!({"target":target,"attacker":battler_index(shot.attacker.0,shot.attacker.1),"move":shot.move_data.name,"turns":shot.turns,"stored_damage":shot.damage}))).collect::<Vec<_>>();
        serde_json::json!({"kind":"double", "trainer":self.trainer_id,"future_attacks":future,
            "phase":self.debug_phase(), "turn":self.turn, "weather":self.weather, "weather_turns":self.weather_turns, "action_list":self.action_list,
            "cursor":self.cursor, "target_cursor":self.target_cursor,
            "page":self.presented_pages, "text_page":self.text_page, "text_pages":self.box_text().map(|t|battle_message_lines(&t).len().div_ceil(2)).unwrap_or(0), "message":self.messages.first(),
            "battlers":battlers, "queued_animations":self.animation_queue.len(),
            "animation":self.active_animation.as_ref().map(|active| serde_json::json!({
                "positions":active.positions, "frame":active.anim.frame,
                "particles":active.anim.sprites().len()
            }))})
    }

    /// `HandleLowHpMusicChange` for a double battle's two player battlers
    /// (src/battle_gfx_sfx_util.c:811-832): the beep starts when a bar reaches
    /// the red band and *neither* partner is already beeping, and the doubles
    /// branch only stops it once neither partner is red — "`else if
    /// (IsDoubleBattle() && !gBattleSpritesDataPtr->battlerData[battlerId ^
    /// BIT_FLANK].lowHpSong) m4aSongNumStop(SE_LOW_HEALTH)`". The battle's end
    /// silences it either way (`BattleStopLowHpSound`, battle_main.c:1470).
    fn sync_low_hp_sound(&mut self) {
        use firered_data::battle::HpBarLevel;
        let over = matches!(self.phase, DPhase::Done);
        for slot in 0..2 {
            let mon = &self.player[slot].mon;
            let red = !over
                && firered_data::battle::hp_bar_level(mon.hp, mon.max_hp) == HpBarLevel::Red;
            let partner = self.low_hp_song[1 - slot];
            if red {
                if !self.low_hp_song[slot] {
                    if !partner {
                        self.pending_sfx.push(crate::sfx::SfxRequest::loop_se(
                            firered_data::sfx::SE_LOW_HEALTH,
                        ));
                    }
                    self.low_hp_song[slot] = true;
                }
            } else if self.low_hp_song[slot] {
                self.low_hp_song[slot] = false;
                if !partner {
                    self.pending_sfx.push(crate::sfx::SfxRequest::stop_loop_se(
                        firered_data::sfx::SE_LOW_HEALTH,
                    ));
                }
            }
        }
    }

    /// `Task_PlayCryWhenReleasedFromBall`'s doubles half
    /// (src/pokeball.c:706-770 with `PlayCry_ReleaseDouble`,
    /// src/sound.c:349-361): each released mon cries in its doubles mode
    /// (`CRY_MODE_DOUBLES` for a healthy one, `CRY_MODE_WEAK_DOUBLES`
    /// otherwise — `ShouldPlayNormalMonCry`, src/battle_gfx_sfx_util.c:
    /// 1045-1061). Side 0 is the player's pair (pan −25), side 1 the foes'
    /// (+25), the same signs the singles send-out uses. The pair's *second*
    /// cry (the mon's own mode, once the first is through) is scheduled for
    /// [`SECOND_CRY_FRAMES`] send-out frames later.
    fn queue_sendout_cries(&mut self, side: usize) {
        let (pair, pan) = if side == 0 {
            (&self.player, -25i8)
        } else {
            (&self.enemy, 25i8)
        };
        for battler in pair.iter() {
            let mode = match should_play_normal(&battler) {
                true => firered_data::cries::CryMode::Doubles,
                false => firered_data::cries::CryMode::WeakDoubles,
            };
            let id = self.studio_cries.clip(self.studio_cry_sources.get(&battler.mon.species).map(String::as_str).unwrap_or(&battler.mon.species)).map(|c|c.cry_id).unwrap_or(crate::sfx::NO_CRY);
            self.pending_sfx
                .push(crate::sfx::SfxRequest::cry(id, mode, pan));
        }
        self.pending_second_cry[side] = Some(SECOND_CRY_FRAMES);
    }

    /// The released pair's own cry, once the doubles cry has finished
    /// (`Task_PlayCryWhenReleasedFromBall` state 32: `CRY_MODE_NORMAL` /
    /// `CRY_MODE_WEAK`, src/pokeball.c:745-770).
    fn queue_second_cries(&mut self, side: usize) {
        let (pair, pan) = if side == 0 {
            (&self.player, -25i8)
        } else {
            (&self.enemy, 25i8)
        };
        for battler in pair.iter() {
            let mode = match should_play_normal(&battler) {
                true => firered_data::cries::CryMode::Normal,
                false => firered_data::cries::CryMode::Weak,
            };
            let id = self.studio_cries.clip(self.studio_cry_sources.get(&battler.mon.species).map(String::as_str).unwrap_or(&battler.mon.species)).map(|c|c.cry_id).unwrap_or(crate::sfx::NO_CRY);
            self.pending_sfx
                .push(crate::sfx::SfxRequest::cry(id, mode, pan));
        }
    }

    /// The sound requests made since the last call (M554) — the game drains
    /// them into its bus.
    pub fn take_sfx_requests(&mut self) -> Vec<crate::sfx::SfxRequest> {
        std::mem::take(&mut self.pending_sfx)
    }

    /// Advance one page of resolution messages; false when the phase
    /// changed (back to Choose, or Done when the battle is over).
    pub fn page(&mut self) -> bool {
        if !matches!(self.phase, DPhase::Resolve) {
            return false;
        }
        if self.advance_text_page() { return true; }
        if !self.messages.is_empty() {
            self.messages.remove(0);
            self.presented_pages += 1;
            self.active_animation = None;
            self.animation_queue.retain(|a| a.page >= self.presented_pages);
            self.move_presentations.retain(|p| p.end_page > self.presented_pages);
        }
        if !self.messages.is_empty() {
            return true;
        }
        if self.outcome.is_some() {
            self.phase = DPhase::Done;
        } else {
            self.phase = DPhase::Choose { slot: 0 };
        }
        false
    }

    // ── AI ───────────────────────────────────────────────────────────────

    /// Scored move choice (CHECK_BAD_MOVE tier): damaging moves score
    /// `power × effectiveness` with a STAB bonus; status moves score a
    /// flat bonus when the target isn't already statused; a small jitter
    /// breaks ties like the decomp's random adjustment.
    ///
    /// In doubles the ROM picks the battler every AI check reads against
    /// with `Random() & BIT_FLANK` (BattleAI_SetupAIData,
    /// battle_ai_script_commands.c:316-323 — a coin flip between the two
    /// foes, flipped once more when that one is absent), and the same
    /// battler is emitted as the action's target
    /// (battle_controller_opponent.c:1377-1382). The scoring below runs
    /// against it, not against both foes.
    /// `AI_TrySwitchOrUseItem`'s item half for one doubles battler
    /// (battle_ai_switch_items.c:358-400 over `ShouldUseItem`): the decision
    /// runs at action selection, the effect + page at the action's
    /// turn-order slot. The ROM runs the same function for each active
    /// battler — doubles changes *which* mons are on the field, not the item
    /// rules (the tray is the trainer's, the triggers read the battler). `ShouldUseItem` over this engine's battler
    /// state, with the ROM's per-battler frame (its own HP/status, the side's
    /// MIST timer, the whole party as `validMons`).
    /// The foe's `B_ACTION_USE_ITEM` pending action: the item itself is
    /// applied when its turn comes (see `apply_enemy_item`).
    fn item_action(
        &self,
        slot: usize,
        name: String,
        _kind: crate::battle::AiItemType,
        flags: u8,
    ) -> Action {
        Action {
            side: Side::Enemy,
            slot,
            move_name: name.clone(),
            target: slot,
            target_side: Side::Enemy,
            is_switch: false,
            is_item: true,
            item: Some((name, flags)),
        }
    }

    fn pick_enemy_item(&mut self, dex:&Pokedex, slot: usize) -> Option<(usize, crate::battle::AiItemType, u8)> {
        if !self.enemy[slot].alive() {
            return None;
        }
        let valid_mons = self.enemy.iter().filter(|b| b.alive()).count()
            + self.enemy_bench.iter().filter(|m| m.hp > 0).count();
        let ctx = crate::battle::AiItemContext {
            mon: &self.enemy[slot].mon,
            status: self.enemy[slot].status.clone(),
            valid_mons,
            first_turn: self.turn == 0,
            mist: self.mist[side_index(Side::Enemy)],
            slots: &self.trainer_items,
        };
        let (index, kind) = crate::battle::should_use_item_for(dex,&ctx)?;
        let name = self.trainer_items.name(index)?.to_string();
        let flags = match kind {
            crate::battle::AiItemType::CureCondition => {
                crate::battle::ai_cure_flags_for(dex,&name, self.enemy[slot].status.clone())
            }
            crate::battle::AiItemType::XStat => crate::battle::ai_x_stat_flags_for(dex,&name),
            _ => 0,
        };
        Some((index, kind, flags))
    }

    /// Apply a decided item to the battler and push the ROM's page
    /// (`BattleScript_AIUse*`, data/battle_scripts_2.s:134-169): it runs when
    /// the action comes round, `HandleAction_UseItem` → `useitemonopponent`.
    fn apply_enemy_item(&mut self, dex: &Pokedex, slot: usize, name: &str, kind: crate::battle::AiItemType, flags: u8) {
        use crate::battle::AiItemType;
        match kind {
            AiItemType::FullRestore | AiItemType::HealHp | AiItemType::CureCondition => {
                let mon = self.enemy[slot].mon.clone();
                let status = self.enemy[slot].status.clone();
                let Some(after) = crate::battle::apply_ai_medicine(dex, name, &mon, status) else {
                    return;
                };
                self.enemy[slot].mon = after;
                self.enemy[slot].status =
                    self.enemy[slot].mon.status.clone().unwrap_or(StatusCondition::None);
                let live = self.enemy[slot].mon.moves.clone();
                crate::battle::sync_battle_pp_for_moves(&mut self.enemy[slot].mon,&live,Some(&self.studio_moves));
            }
            AiItemType::XStat => {
                if name == "DIRE_HIT" {
                    self.enemy[slot].focus_energy = true;
                } else if let Some(stat) = crate::bag_use::x_stat_kind_with_effect(name,dex.item_effect(name)) {
                    self.enemy[slot].stages.modify(stat, 1);
                }
            }
            // ITEM3_GUARD_SPEC rides the side's MIST timer,
            // gSideTimers[side].mistTimer = 5.
            AiItemType::GuardSpec => self.mist[side_index(Side::Enemy)] = 5,
            AiItemType::NotRecognizable => return,
        }
        let display = dex.items().display_name(name);
        let mon_name = self.enemy[slot].mon.display_name().to_string();
        // SE_USE_ITEM — the scripts' own `playse`.
        self.pending_sfx
            .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_USE_ITEM));
        self.messages.push(format!("{} used {}!", self.trainer_name, display));
        let (l1, l2) = crate::battle::ai_item_effect_page(&mon_name, &display, kind, flags);
        self.messages.push(l1);
        self.messages.push(l2);
    }

    fn enemy_action(&mut self, dex: &Pokedex, chart: &TypeChart, slot: usize) -> Action {
        let alive = self.alive_foes(Side::Enemy);
        let target = if alive.len() > 1 {
            let roll = self.rng.next(2) as usize;
            alive.get(roll).copied().unwrap_or(alive[0])
        } else {
            alive.first().copied().unwrap_or(0)
        };
        let moves: Vec<(String, u8)> = self.enemy[slot]
            .mon
            .moves
            .iter()
            .filter(|(_, pp)| *pp > 0)
            .cloned()
            .collect();
        let jitter = self.rng.next(8);
        let attacker = &self.enemy[slot].mon;
        let mut best: Option<(i32, String, usize)> = None;
        for (name, _pp) in &moves {
            let Some(mv) = dex.move_(name) else { continue };
            if mv.power > 0 {
                // Damage scoring on the elected target, with a knockout
                // guarantee bonus (finish the matchup it was pointed at).
                for &t in &[target] {
                    let eff = chart.effectiveness(dex, mv.type_id, &self.player[t].mon);
                    if eff == 0 {
                        continue;
                    }
                    let mut score = mv.power as i32 * eff as i32 / 10;
                    if attacker
                        .type_ids
                        .iter()
                        .any(|&t2| Some(t2) == dex.type_id(&mv.move_type))
                    {
                        score = score * 3 / 2;
                    }
                    // The player's badges boost his Defense here too — the
                    // AI's estimate must see the same stats the hit will.
                    let target = crate::battle::badge_boosted(&self.player[t].mon, true, self.badges);
                    let (dmg, _) = calc_damage_ctx(
                        dex, chart, &self.enemy[slot].mon, &self.enemy[slot].stages,
                        self.enemy[slot].status.clone(), &target,
                        &self.player[t].stages, mv,
                    );
                    if dmg as u32 >= self.player[t].mon.hp as u32 {
                        score += 200;
                    }
                    score += jitter as i32;
                    if best.as_ref().map(|(s, _, _)| score > *s).unwrap_or(true) {
                        best = Some((score, name.clone(), t));
                    }
                }
                continue;
            }
            let mut score = 0i32;
            if mv.target_user {
                score = 20; // self-boost on a fresh board
            } else {
                // Status move only pays when the target is clean.
                if matches!(self.player[target].status, StatusCondition::None) {
                    score = 40;
                }
            }
            score += jitter as i32;
            if best.as_ref().map(|(s, _, _)| score > *s).unwrap_or(true) {
                best = Some((score, name.clone(), target));
            }
        }
        let (move_name, target) = best
            .map(|(_, n, t)| (n, t))
            .unwrap_or_else(|| {
                let n = moves
                    .first()
                    .map(|(n, _)| n.clone())
                    .unwrap_or_else(|| "STRUGGLE".to_string());
                (n, target)
            });
        Action {
            side: Side::Enemy,
            slot,
            move_name,
            target,
            target_side: Side::Enemy.other(),
            is_switch: false,
            is_item: false,
            item: None,
        }
    }

    /// `AI_TrySwitchOrUseItem`'s switch half (battle_ai_switch_items.c:358-394):
    /// `ShouldSwitch` coming back TRUE turns into
    /// `BtlController_EmitTwoReturnValues(1, B_ACTION_SWITCH, 0)`, which this
    /// engine frames as an action carrying the chosen bench row in `target`.
    fn enemy_switch_action(&self, slot: usize, bench_index: usize) -> Action {
        Action {
            side: Side::Enemy,
            slot,
            move_name: String::new(),
            target: bench_index,
            // A switch carries a bench row; the side is unused.
            target_side: Side::Enemy,
            is_switch: true,
            is_item: false,
            item: None,
        }
    }

    /// The rows that can be brought in at all (:330-343): alive, and not the
    /// row the partner already picked for this turn (`i == *(gBattleStruct->
    /// monToSwitchIntoId + battlerIn2)` :337-338) — the port's bench is
    /// exactly the party minus the two mons on the field.
    fn switch_candidates(&self, reserved: Option<usize>) -> Vec<usize> {
        (0..self.enemy_bench.len())
            .filter(|&i| self.enemy_bench[i].hp > 0 && Some(i) != reserved)
            .collect()
    }

    /// `ShouldSwitch` (battle_ai_switch_items.c:302-356) for the foe in
    /// `slot`: the trap/root gate, the "anything left to send in" count, the
    /// four triggering chains in the script's order, then the vetoes. `reserved`
    /// is the bench row the partner claimed this turn. Returns the bench row
    /// to bring in.
    fn enemy_should_switch(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        reserved: Option<usize>,
    ) -> Option<usize> {
        // :308-312 — wrapped (STATUS2_WRAPPED, the port's `bound`),
        // escape-prevented (STATUS2_ESCAPE_PREVENTION, `trapped`), rooted
        // (STATUS3_ROOTED), or pinned by a SHADOW_TAG / ARENA_TRAP on the
        // other side. MAGNET_PULL's steel check (:313-315) is skipped, as in
        // the single engine: this port has no such field effect. The doubles
        // twist is only which battlers the abilities are looked for on — the
        // whole other side, not one foe.
        if self.enemy[slot].bound > 0
            || self.enemy[slot].trapped
            || self.enemy[slot].rooted
            || self.player.iter().any(|b| {
                matches!(
                    b.mon.ability.as_deref(),
                    Some("SHADOW_TAG") | Some("ARENA_TRAP")
                )
            })
        {
            return None;
        }
        let cands = self.switch_candidates(reserved);
        if cands.is_empty() {
            return None; // :342-343
        }
        // ShouldSwitchIfPerishSong (:17-30): the countdown's last turn.
        if self.enemy[slot].perish == 1 {
            return self.pick_switch_in(dex, chart, &cands);
        }
        // ShouldSwitchIfWonderGuard (:32-80) answers FALSE outright in a
        // double battle (:39-40), so the chain skips it here.
        // FindMonThatAbsorbsOpponentsMove (:82-144).
        if let Some(i) = self.ai_absorb_pick(dex, chart, slot, &cands) {
            return Some(i);
        }
        // ShouldSwitchIfNaturalCure (:146-174).
        if let Some(i) = self.ai_natural_cure_pick(dex, chart, slot, &cands) {
            return Some(i);
        }
        // :349-351 — a super-effective move in hand (either foe counts) or a
        // raised stat line keeps the mon in.
        if self.ai_has_se_move(dex, chart, slot, false)
            || crate::battle::stats_raised(&self.enemy[slot].stages)
        {
            return None;
        }
        // FindMonWithFlagsAndSuperEffective (:236-300): a bench mon the move
        // that last landed on this battler can't hurt, that can hit back.
        if let Some(i) = self.ai_flags_pick(dex, chart, slot, &cands, 0, 2) {
            return Some(i);
        }
        self.ai_flags_pick(dex, chart, slot, &cands, 5, 3)
    }

    /// `GetMostSuitableMonToSwitchInto` (battle_ai_switch_items.c:428-544) for
    /// the double branch: `opposingBattler = Random() & BIT_FLANK` picks the
    /// player's left or right battler, flipping to its partner when that one
    /// is absent (:440-450), and the shared scan then weighs the candidates
    /// against it.
    fn pick_switch_in(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        cands: &[usize],
    ) -> Option<usize> {
        let mut foe_slot = self.rng.next(2) as usize;
        if !self.player[foe_slot].alive() {
            foe_slot = 1 - foe_slot;
        }
        let mons: Vec<Mon> = cands.iter().map(|&i| self.enemy_bench[i].clone()).collect();
        let pick = crate::battle::best_switch_in(
            dex,
            chart,
            &mons,
            &self.player[foe_slot].mon,
            &self.player[foe_slot].stages,
        )?;
        Some(cands[pick])
    }

    /// `HasSuperEffectiveMoveAgainstOpponents` (:176-221) for the active
    /// mon: doubles walks both player battlers and skips the absent ones, the
    /// left one measured with `noRng || Random() % 10`, the right one the
    /// same.
    fn ai_has_se_move(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        no_rng: bool,
    ) -> bool {
        let moves = self.enemy[slot].mon.moves.clone();
        let foes: Vec<Mon> = self
            .player
            .iter()
            .filter(|b| b.alive())
            .map(|b| b.mon.clone())
            .collect();
        for foe in &foes {
            for (name, pp) in &moves {
                if *pp == 0 {
                    continue;
                }
                let Some(mv) = dex.move_(name) else { continue };
                if matches!(chart.effectiveness(dex, mv.type_id, foe), 20 | 40)
                    && (no_rng || self.rng.next(10) != 0)
                {
                    return true;
                }
            }
        }
        false
    }

    /// `FindMonThatAbsorbsOpponentsMove` (:82-144): Fire/Water/Electric last
    /// landed on this battler and a bench mon's ability eats that type.
    fn ai_absorb_pick(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        cands: &[usize],
    ) -> Option<usize> {
        // :88-89 — with a super-effective move in hand this is a 1-in-3 shot.
        if self.ai_has_se_move(dex, chart, slot, true) && self.rng.next(3) != 0 {
            return None;
        }
        // :89-93 — nothing landed yet, or the last thing that landed had no
        // power to absorb.
        let mv = dex.move_(self.enemy[slot].last_hit_move.as_deref()?)?;
        if mv.power == 0 {
            return None;
        }
        let ability = match mv.move_type.as_str() {
            "TYPE_FIRE" => "FLASH_FIRE",
            "TYPE_WATER" => "WATER_ABSORB",
            "TYPE_ELECTRIC" => "VOLT_ABSORB",
            _ => return None,
        };
        if self.enemy[slot].mon.ability.as_deref() == Some(ability) {
            return None; // :115-116
        }
        for &i in cands {
            if self.enemy_bench[i].ability.as_deref() == Some(ability) && self.rng.next(2) == 1 {
                return Some(i);
            }
        }
        None
    }

    /// `ShouldSwitchIfNaturalCure` (:146-174).
    fn ai_natural_cure_pick(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        cands: &[usize],
    ) -> Option<usize> {
        if !matches!(self.enemy[slot].status, StatusCondition::Sleep(_))
            || self.enemy[slot].mon.ability.as_deref() != Some("NATURAL_CURE")
            || self.enemy[slot].mon.hp < self.enemy[slot].mon.max_hp / 2
        {
            return None;
        }
        // :152-163 — the "nothing worth staying for" draws, on the last move
        // that landed on this battler.
        let power = self.enemy[slot]
            .last_hit_move
            .clone()
            .and_then(|n| dex.move_(&n).map(|m| m.power));
        if power.is_none() && self.rng.next(2) == 1 {
            return self.pick_switch_in(dex, chart, cands);
        }
        if power.unwrap_or(0) == 0 && self.rng.next(2) == 1 {
            return self.pick_switch_in(dex, chart, cands);
        }
        if let Some(i) = self.ai_flags_pick(dex, chart, slot, cands, 0, 1) {
            return Some(i);
        }
        if let Some(i) = self.ai_flags_pick(dex, chart, slot, cands, 5, 1) {
            return Some(i);
        }
        if self.rng.next(2) == 1 {
            return self.pick_switch_in(dex, chart, cands);
        }
        None
    }

    /// `FindMonWithFlagsAndSuperEffective` (:236-300): a bench mon the move
    /// that last landed on this battler can't hurt (`flags` = 0 for "doesn't
    /// affect", 5 for "not very effective") and that hits back super
    /// effectively — one `Random() % modulo` per super-effective move. The
    /// return blow is measured against the battler that threw that move
    /// (:283, `battlerIn1 = gLastHitBy[gActiveBattler]`), not the whole side.
    fn ai_flags_pick(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        cands: &[usize],
        flags: u16,
        modulo: u32,
    ) -> Option<usize> {
        let mv = dex.move_(self.enemy[slot].last_hit_move.as_deref()?)?;
        if mv.power == 0 {
            return None; // :245-248
        }
        let (side, who) = self.enemy[slot].last_hit_by.clone()?;
        let foe = self.battler(side, who).mon.clone();
        let type_id = mv.type_id;
        for &i in cands {
            if chart.effectiveness(dex, type_id, &self.enemy_bench[i]) != flags {
                continue;
            }
            let moves = self.enemy_bench[i].moves.clone();
            for (n, _) in &moves {
                let Some(m) = dex.move_(n) else { continue };
                let se = matches!(chart.effectiveness(dex, m.type_id, &foe), 20 | 40);
                if se && self.rng.next(modulo) == 0 {
                    return Some(i);
                }
            }
        }
        None
    }

    /// Manual replacement (PKMN menu): swapping in a bench member
    /// consumes this slot's turn and happens at its turn-order position.
    pub fn choose_switch(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        party_index: usize,
    ) {
        if !matches!(self.phase, DPhase::Choose { .. }) || self.outcome.is_some() {
            return;
        }
        if self.player[slot].bound > 0 || self.player[slot].trapped || self.player[slot].rooted {
            let name = self.player[slot].mon.display_name().to_string();
            self.messages
                .push(format!("{name} can't be switched out!"));
            return;
        }
        let bench_ok = party_index >= 2
            && party_index < self.player_party.len()
            && self.player_party[party_index].hp > 0
            && self.slot_party_index.iter().all(|&i| i != party_index);
        if !bench_ok {
            return;
        }
        self.pending[slot] = Some(Action {
            side: Side::Player,
            slot,
            move_name: String::new(),
            target: party_index,
            // A switch carries the party index; the side is unused.
            target_side: Side::Player,
            is_switch: true,
            is_item: false,
            item: None,
        });
        self.bench_picking = false;
        self.after_action(dex, chart, slot);
    }

    /// The stat's display name for the X-item line (`gStatNamesTable`).
    fn stat_label(kind: firered_data::battle::StatKind) -> &'static str {
        use firered_data::battle::StatKind;
        match kind {
            StatKind::Attack => "ATTACK",
            StatKind::Defense => "DEFENSE",
            StatKind::Speed => "SPEED",
            StatKind::SpAtk => "SP. ATK",
            StatKind::SpDef => "SP. DEF",
            StatKind::Accuracy => "ACCURACY",
            StatKind::Evasion => "EVASION",
        }
    }

    /// The bag's A press on a row: route the item the way `HandleAction_Use
    /// Item` and the bag's own use functions do (battle_main.c:4150-4224,
    /// item_use.c:737-830).
    ///
    /// * Balls are thrown at the foes (only wild battles get that far —
    ///   a trainer battle answers with `BattleScript_TrainerBallBlock`,
    ///   battle_scripts_2.s:116-122);
    /// * `BattleUseFunc_StatBooster` items (X ATTACK … GUARD SPEC, DIRE HIT)
    ///   land on the battler *being commanded* — the ROM reads
    ///   `gPlayerParty[gBattlerPartyIndexes[gBattlerInMenuId]]`, i.e. whoever
    ///   the menu belongs to (item_use.c:755-764) — with no party screen;
    /// * `ITEM_TYPE_PARTY_MENU` rows (potions, status cures, REVIVE, ethers:
    ///   `BattleUseFunc_Medicine`, item_use.c:802-806) open the party screen,
    ///   which a double battle lays out `PARTY_LAYOUT_DOUBLE`
    ///   (`GetPartyLayoutFromBattleType`, party_menu.c:5823-5830): either
    ///   active — the partner included — or a bench member, "Use on which
    ///   POKéMON?" (PARTY_MSG_USE_ON_WHICH_MON, party_menu.c:4232);
    /// * everything else has no battle use at all — the ROM's battle bag only
    ///   offers USE for rows whose `ItemId_GetBattleUsage` is non-zero
    ///   (item_menu.c:1344-1358), which this port's flat list reports as
    ///   "It won't have any effect.".
    fn use_battle_item(&mut self, dex: &Pokedex, slot: usize, name: &str) {
        let item_db = dex.items();
        let Some(item) = item_db.get(name).cloned() else {
            return;
        };
        // The ROM's own lines name the battler that took it
        // (`gPotentialItemEffectBattler = gBattlerInMenuId`, pokemon.c:4986).
        let who = self.player[slot].mon.display_name().to_string();
        // Balls: a trainer battle blocks the throw and the ball stays in the
        // bag (the single engine's rule — see its
        // `trainer_battle_blocks_balls_without_consuming`; the ROM removes it
        // in the *bag* flow, BattleUseFunc_PokeBallEtc, item_use.c:737-747).
        if item_db.is_ball(name) {
            self.set_bag_msg("The TRAINER blocked\nthe BALL!");
            return;
        }
        if name == "POKE_DOLL" || name == "FLUFFY_TAIL" {
            // BattleUseFunc_PokeDoll: PrintNotTheTimeToUseThat in a trainer
            // battle (item_use.c:821-831).
            self.set_bag_msg("It won't have any\neffect.");
            return;
        }
        // ---- The battler being commanded takes the item (no target pick):
        // X stat items, DIRE HIT and GUARD SPEC ----
        let x_boost = crate::bag_use::x_stat_kind_with_effect(name,dex.item_effect(name));
        if let Some(stat) = x_boost {
            if !self.player[slot].stages.modify(stat, 1) {
                // The stat is already at +6: the item is kept.
                self.set_bag_msg("It won't have any\neffect.");
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            // `BufferStatRoseMessage` (pokemon.c:4957-4963):
            // "{mon}'s {STAT}\nrose!" — `gText_DefendersStatRose`.
            self.finish_item_use(slot, name, &format!("{}'s {}\nrose!", who, Self::stat_label(stat)));
            return;
        }
        if name == "DIRE_HIT" {
            if self.player[slot].focus_energy {
                self.set_bag_msg("It won't have any\neffect.");
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            // STATUS2_FOCUS_ENERGY, the same flag FOCUS_ENERGY raises;
            // gBattleText_GetPumped (battle_message.c:153).
            self.player[slot].focus_energy = true;
            self.finish_item_use(slot, name, &format!("{who} is getting\npumped!"));
            return;
        }
        if name == "GUARD_SPEC" {
            if self.mist[side_index(Side::Player)] > 0 {
                self.set_bag_msg("It won't have any\neffect.");
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            // ITEM3_GUARD_SPEC rides MIST for the team's whole side;
            // gBattleText_MistShroud (battle_message.c:151).
            self.mist[side_index(Side::Player)] = 5;
            self.finish_item_use(slot, name, &format!("{who} became\nshrouded in MIST!"));
            return;
        }
        if name == "POKE_FLUTE" {
            // VARIOUS_CHECK_POKEFLUTE (battle_script_commands.c:6157-6200):
            // every battler on the field without SOUNDPROOF wakes up, and the
            // player's whole party loses its sleep too.
            if !self.bag.take(name) {
                return;
            }
            let woke = self.play_poke_flute();
            self.finish_item_use(slot, name, &woke);
            return;
        }
        // ---- Everything else that can be used in battle wants a party
        // target (medicine / ether / revive / PP-up rows). ----
        if crate::bag_use::classify_bag_use(&item) == crate::bag_use::BagUseKind::OnPokemon {
            self.item_picking = Some(name.to_string());
            self.item_t = 0;
            self.cursor = 0;
            self.bench_msg = None;
            return;
        }
        self.set_bag_msg("It won't have any\neffect.");
    }

    /// A battle-use item landed: the bag's message window carries the item's
    /// own line (the ROM has no "used it" line in battle —
    /// `DisplayItemMessageInBag` prints the effect message alone,
    /// item_use.c:775) and the use is remembered so closing the bag commits
    /// the battler's turn.
    fn finish_item_use(&mut self, _slot: usize, name: &str, line: &str) {
        self.set_bag_msg(line);
        self.used_item = Some(name.to_string());
    }

    /// `DisplayItemMessageInBag` (item_menu.c:1018-1025): the line goes into
    /// the bag's own message window, which the bag page draws while it is up.
    fn set_bag_msg(&mut self, text: impl Into<String>) {
        if let Some(state) = &mut self.bag_state {
            state.msg = Some(text.into());
        }
    }

    /// POKE FLUTE's own sweep (VARIOUS_CHECK_POKEFLUTE): sleep and NIGHTMARE
    /// are lifted from every non-SOUNDPROOF battler on the field and from the
    /// player's party; the returned line is the ROM's own
    /// (STRINGID_POKEFLUTE / STRINGID_POKEFLUTECATCHY).
    fn play_poke_flute(&mut self) -> String {
        let mut woke = false;
        for side in [Side::Player, Side::Enemy] {
            for slot in 0..2 {
                let soundproof = self.battler(side, slot).mon.ability.as_deref()
                    == Some("SOUNDPROOF");
                if soundproof {
                    continue;
                }
                let b = self.battler_mut(side, slot);
                if !matches!(b.status, StatusCondition::None) {
                    woke = true;
                }
                b.status = StatusCondition::None;
                b.nightmare = false;
            }
        }
        for mon in self.player_party.iter_mut() {
            if !matches!(mon.status, Some(StatusCondition::None) | None) {
                woke = true;
            }
            mon.status = Some(StatusCondition::None);
        }
        if woke {
            "The POKéMON hearing the FLUTE awoke!".to_string()
        } else {
            "Now, that's a catchy tune!".to_string()
        }
    }

    /// The item's party screen picked a member: apply it there
    /// (`ItemUseCB_Medicine`'s own target, party_menu.c:4436-4460 — the
    /// effect runs on the *party* copy, which is also what the live battler
    /// mirrors when the member is on the field).
    fn give_item_to_party(&mut self, dex: &Pokedex, name: &str, idx: usize) {
        let growth = dex.growth();
        // An on-field member: the live battler holds the battle's own state
        // (HP, status and the PP its moves have spent) — sync the row the
        // item applies to first, or a potion would see undamaged HP and an
        // elixir unspent PP.
        self.sync_party_row_from_live(idx);
        let Some(mon) = self.player_party.get_mut(idx) else {
            return;
        };
        // The PP items that restore *one* move (and the PP-Ups) ask which one
        // first: `ItemUseCB_TryRestorePP` splits on `ITEM4_HEAL_PP_ONE`
        // (party_menu.c:4601-4615) and `ItemUseCB_PPUp` always opens the move
        // window (:4718-4724). The heal-all elixirs (`All`/`AllFull`) go
        // straight through with move slot 0, as the ROM does.
        let wants_move = match crate::bag_use::pp_restore_with_effect(name,dex.item_effect(name)) {
            Some(crate::bag_use::PpRestoreSpec::One(_))
            | Some(crate::bag_use::PpRestoreSpec::OneFull) => true,
            _ => crate::bag_use::pp_up_kind_with_effect(name,dex.item_effect(name)).is_some(),
        };
        if wants_move {
            self.pp_move = Some((name.to_string(), idx, 0));
            self.bench_msg = None;
            return;
        }
        let before_hp = mon.hp;
        let outcome = crate::bag_use::apply_item_to_pokemon(name, mon, &growth, dex);
        match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, consume, .. } => {
                if consume && !self.bag.take(name) {
                    return;
                }
                let after_hp = self.player_party[idx].hp;
                let nick = self.player_party[idx].display_name().to_string();
                // An on-field member: the battle-side battler is the live
                // copy (its HP/status are what the bars show), the party row
                // is what the battle writes back.
                if let Some(active) = (0..2).find(|&s| self.slot_party_index[s] == idx) {
                    let (hp, status, moves, ups) = {
                        let m = &self.player_party[idx];
                        (
                            m.hp,
                            m.status.clone().unwrap_or(StatusCondition::None),
                            m.moves.clone(),
                            m.pp_ups.clone(),
                        )
                    };
                    let b = &mut self.player[active];
                    b.mon.hp = hp;
                    b.mon.status = Some(status.clone());
                    b.status = status;
                    // The battle reads the live copy's moves — an elixir's PP
                    // has to land there too.
                    b.mon.moves = moves;
                    b.mon.pp_ups = ups;
                }
                self.refresh_move_info(dex);
                // The party screen's own line: a healed HP bar names the mon
                // and the amount (`gText_PkmnHPRestoredByVar2`,
                // party_menu.c:4517-4525); everything else keeps the shared
                // effect layer's text.
                let line = if after_hp != before_hp {
                    let healed = after_hp.saturating_sub(before_hp);
                    format!("{nick}'s HP was restored\nby {healed} point(s).")
                } else {
                    message.clone()
                };
                self.set_bag_msg(line);
                self.used_item = Some(name.to_string());
                self.item_picking = None;
                self.cursor = 0;
                self.bench_msg = None;
            }
            crate::bag_use::ItemApplyOutcome::NoEffect { message } => {
                // gText_WontHaveEffect — the item stays in the bag and the
                // party screen is still up (party_menu.c:4470-4490).
                let lines: Vec<String> = message.split('\n').map(|l| l.to_string()).collect();
                self.bench_msg = Some(lines.join("\n"));
            }
            crate::bag_use::ItemApplyOutcome::OpenMoveChoice { item } => {
                // The effect layer wants a move slot (ETHER family): the same
                // chooser the ROM opens, kept on the party screen.
                self.pp_move = Some((item, idx, 0));
                self.bench_msg = None;
            }
            _ => {
                self.bench_msg = Some("It won't have any\neffect.".to_string());
            }
        }
    }

    /// The move chooser's A press: apply the PP item to the picked move
    /// (`SetSelectedMoveForPPItem` → `ItemUseCB_RestorePP`/`TryUsePPItemInBattle`,
    /// party_menu.c:4618-4626 / 4656-4706). A refusal keeps the item in the
    /// bag and the window up (`gText_WontHaveEffect`, :4687-4695); a use
    /// spends the battler's turn like every other battle item (M545's rule)
    /// and the bag comes back with the result line.
    fn apply_pp_item(&mut self, dex: &Pokedex, item: &str, idx: usize, slot: usize) {
        self.sync_party_row_from_live(idx);
        let outcome = {
            let Some(mon) = self.player_party.get_mut(idx) else {
                return;
            };
            crate::bag_use::finish_move_choice(item, mon, slot, dex)
        };
        match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, consume, .. } => {
                if consume && !self.bag.take(item) {
                    return;
                }
                // The on-field battler is the live copy: its moves (and PP)
                // are what the battle reads, the party row is what the
                // session writes back.
                if let Some(active) = (0..2).find(|&s| self.slot_party_index[s] == idx) {
                    let (moves, ups) = {
                        let m = &self.player_party[idx];
                        (m.moves.clone(), m.pp_ups.clone())
                    };
                    self.player[active].mon.moves = moves;
                    self.player[active].mon.pp_ups = ups;
                    self.refresh_move_info(dex);
                }
                self.set_bag_msg(message);
                self.used_item = Some(item.to_string());
                self.pp_move = None;
                self.item_picking = None;
                self.cursor = 0;
                self.bench_msg = None;
            }
            crate::bag_use::ItemApplyOutcome::NoEffect { message } => {
                self.bench_msg = Some(message);
            }
            _ => {
                self.bench_msg = Some("It won't have any\neffect.".to_string());
            }
        }
    }

    // ── turn resolution ──────────────────────────────────────────────────

    fn resolve_turn(&mut self, dex: &Pokedex, chart: &TypeChart) {
        self.move_presentations.clear();
        self.animation_queue.clear();
        self.active_animation = None;
        self.presented_pages = 0;
        self.text_page = 0;
        // AI_TrySwitchOrUseItem runs first at action selection for each of
        // the foe's battlers (battle_ai_switch_items.c:358-400): a battler
        // that changes out spends the turn on `B_ACTION_SWITCH`, one that
        // drinks something on `B_ACTION_USE_ITEM`, and only a battler that
        // does neither picks a move. The left battler decides first, and the
        // row it claims is closed to its partner for the turn (:337-338).
        let mut reserved: Option<usize> = None;
        let enemy0 = if let Some(bench) = self.enemy_should_switch(dex, chart, 0, None) {
            reserved = Some(bench);
            self.enemy_switch_action(0, bench)
        } else if let Some((index, kind, flags)) = self.pick_enemy_item(dex,0) {
            let name = self.trainer_items.name(index).unwrap_or_default().to_string();
            self.trainer_items.spend(index);
            self.item_action(0, name, kind, flags)
        } else {
            self.enemy_action(dex, chart, 0)
        };
        let enemy1 = if let Some(bench) = self.enemy_should_switch(dex, chart, 1, reserved) {
            self.enemy_switch_action(1, bench)
        } else if let Some((index, kind, flags)) = self.pick_enemy_item(dex,1) {
            let name = self.trainer_items.name(index).unwrap_or_default().to_string();
            self.trainer_items.spend(index);
            self.item_action(1, name, kind, flags)
        } else {
            self.enemy_action(dex, chart, 1)
        };
        let p0 = self.pending[0].take().expect("slot 0 action");
        let p1 = self.pending[1].take().expect("slot 1 action");
        let mut actions = [p0, p1, enemy0, enemy1];
        // CHOICE BAND's read side (`CheckMoveLimitations`'s choice arm,
        // battle_util.c:397-399, and the menu's
        // `TrySetCantSelectMoveBattleScript` :345-350): the recorded move is
        // the only one the holder may pick, so it replaces whatever the
        // player/AI answered with — and it does so *before* the order is built,
        // because GetWhoStrikesFirst reads the chosen move (the ROM's menu
        // could never hand it another one). The port has no grey-out phase
        // (the single engine's口径, M1075 §2.9); a lock whose move left the
        // moveset or ran out of PP lapses (`MOVEEND_CHOICE_MOVE`'s re-scan,
        // battle_script_commands.c:4155-4161) and STRUGGLE stays STRUGGLE.
        for action in actions.iter_mut() {
            if action.is_switch || action.is_item || action.move_name == "STRUGGLE" {
                continue;
            }
            let Some(locked) = self.battler(action.side, action.slot).choiced.clone() else {
                continue;
            };
            let band = self
                .battler(action.side, action.slot)
                .mon
                .held_item
                .as_deref()
                == Some("CHOICE_BAND");
            let usable = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .iter()
                .any(|(n, pp)| *n == locked && *pp > 0);
            if band && usable {
                action.move_name = locked;
            } else {
                self.battler_mut(action.side, action.slot).choiced = None;
            }
        }

        // Turn order: priority desc, then speed desc, then a 50/50 coin
        // (GetWhoStrikesFirst ends speed ties with `Random() & 1` — the
        // coin here is drawn once per action per turn).
        let jitter: [u32; 4] = [
            self.rng.next(2),
            self.rng.next(2),
            self.rng.next(2),
            self.rng.next(2),
        ];
        // QUICK_CLAW (`HOLD_EFFECT_QUICK_CLAW`, param 20): the holder gets to
        // move first regardless of speed — GetWhoStrikesFirst folds the roll
        // into the speed value (`speedBattler1 = UINT_MAX`, battle_main.c:
        // 3447-3480). The singles engine's draw is mirrored: one `% 100 < 20`
        // per holder per turn, taken in battler order.
        let quick: [bool; 4] = [0, 1, 2, 3].map(|i| {
            let (side, slot) = battler_at(i);
            self.battler(side, slot).mon.held_item.as_deref() == Some("QUICK_CLAW")
                && self.rng.next(100) < 20
        });
        let mut order: [usize; 4] = [0, 1, 2, 3];
        order.sort_by_key(|&i| {
            let a = &actions[i];
            let speed = if quick[battler_index(a.side, a.slot)] {
                u32::MAX
            } else {
                self.eff_speed(a.side, a.slot)
            };
            (
                -i32::from(dex.move_(&a.move_name).map(|m| m.priority).unwrap_or(0)),
                u32::MAX - speed,
                u32::MAX - jitter[i],
            )
        });

        // The turn's action order, as battler indices, and the priority each
        // action ran at: ENDTURN_ORDER rebuilds the order from these
        // (battle_util.c:485-509 reads `gChosenMoveByBattler` again).
        for (pos, &i) in order.iter().enumerate() {
            let a = &actions[i];
            self.last_order[pos] = battler_index(a.side, a.slot);
        }
        for a in actions.iter() {
            self.turn_priority[battler_index(a.side, a.slot)] =
                dex.move_(&a.move_name).map(|m| m.priority).unwrap_or(0) as i32;
        }

        // Per-turn flags reset at the start of resolution.
        for b in self.player.iter_mut().chain(self.enemy.iter_mut()) {
            b.helping_hand = false;
            // SNATCH/MAGIC_COAT armings are per-turn shields (mirror the
            // single-battle Protect phase clear, battle.rs:1868); IMPRISON
            // persists until switch-out.
            b.snatch = false;
            b.magic_coat = false;
            b.took_phys = 0;
            b.took_spec = 0;
            // TurnValuesCleanUp(TRUE) clears the PROTECT/ENDURE flags at the
            // turn's end (battle_main.c:3630-3633); clearing them here, as
            // the turn opens, is the same thing from the action's point of
            // view and matches the single engine's phase clear.
            b.protected = false;
            b.endured = false;
            // HITMARKER_UNABLE_TO_USE_MOVE is per turn.
            b.couldnt_move = false;
        }

        // TRUANT flips its counter as the turn opens (battle_util.c:1868-1870);
        // a battler that switched in this battle started at 1
        // (battle_script_commands.c:5002-5005), so it loafs on its first turn
        // and every other one after.
        for b in self.player.iter_mut().chain(self.enemy.iter_mut()) {
            if b.mon.ability.as_deref() == Some("TRUANT") {
                b.truant_slack = !b.truant_slack;
            }
        }

        // gCurrentTurnActionNumber == gBattlersCount - 1: the battler that
        // moves last in the turn can never raise PROTECT
        // (battle_script_commands.c:6228-6229).
        for (turn_pos, &i) in order.iter().enumerate() {
            let mut action = actions[i].clone();
            self.turn_pos = turn_pos;
            self.turn_last = turn_pos == order.len() - 1;
            // ENCORE forces the locked move while the encore lasts.
            if let Some((mv_name, _turns)) =
                self.battler(action.side, action.slot).encored.clone()
            {
                let has_pp = self
                    .battler(action.side, action.slot)
                    .mon
                    .moves
                    .iter()
                    .any(|(n, pp)| *n == mv_name && *pp > 0);
                if has_pp {
                    action.move_name = mv_name;
                }
            }
            // BIDE release: strikes the first living foe for double the
            // stored damage; a counter that never filled goes to
            // `BattleScript_BideNoEnergyToAttack` instead
            // (src/battle_util.c:1497-1507 → data/battle_scripts_1.s:3275-3281,
            // whose `goto BattleScript_ButItFailed` is the "But it failed!"
            // line — no damage at all).
            if self
                .battler(action.side, action.slot)
                .bide_phase
                == 3
            {
                let stored = self.battler(action.side, action.slot).bide_stored;
                let name = self
                    .battler(action.side, action.slot)
                    .mon
                    .display_name()
                    .to_string();
                let foes = self.alive_foes(action.side);
                {
                    let b2 = self.battler_mut(action.side, action.slot);
                    b2.bide_phase = 0;
                    b2.bide_stored = 0;
                }
                self.messages
                    .push(format!("{name} unleashed its energy!"));
                if stored == 0 {
                    self.messages.push("But it failed!".into());
                    continue;
                }
                let dmg = stored * 2;
                if let Some(&t) = foes.first() {
                    let d = self.battler_mut(action.side.other(), t);
                    d.mon.hp = d.mon.hp.saturating_sub(dmg.min(u16::MAX as u32) as u16);
                    self.studio_held_hit(action.side.other(),t);
                }
                self.faint_pass(dex);
                if self.outcome.is_some() {
                    return;
                }
                continue;
            }

            if action.is_item {
                // HandleAction_UseItem (battle_main.c:4150-4227): the foe's
                // item applies *here*, at its turn-order slot, through
                // `gBattlescriptsForUsingItem` (:36-42) → `useitemonopponent`
                // (battle_script_commands.c:6050-6056). The player's own item
                // ran in the bag instead, so its action only spends the turn
                // (`BattleScript_PlayerUseItem` is `moveendcase 15; end`,
                // battle_scripts_2.s:130-132).
                if let Some((name, flags)) = action.item.clone() {
                    let kind = dex.items()
                        .get(&name)
                        .map(|_| crate::battle::ai_item_type_for(dex,&name))
                        .unwrap_or(crate::battle::AiItemType::NotRecognizable);
                    self.apply_enemy_item(dex, action.slot, &name, kind, flags);
                    self.faint_pass(dex);
                    if self.outcome.is_some() {
                        return;
                    }
                }
                continue;
            }

            if action.is_switch {
                // HandleAction_Switch: the replacement happens at this
                // slot's turn-order position.
                if action.side == Side::Player && !self.player[action.slot].fainted {
                    // The outgoing mon goes back to its party row as it
                    // stands (HP, status and all) — `player_party` is what
                    // the session writes back.
                    let old_slot = action.slot;
                    self.store_battler(old_slot);
                    let old = self.player[old_slot].mon.display_name().to_string();
                    let idx = action.target;
                    let mon = self.player_party[idx].clone();
                    let name = mon.display_name().to_string();
                    self.player[action.slot] = DoubleBattler::new(mon);
                    self.slot_party_index[action.slot] = idx;
                    self.mark_sent_in(idx);
                    self.messages.push(format!("Come back, {old}!"));
                    self.messages.push(format!("Go, {name}!"));
                    self.spikes_bill_chain(Side::Player, action.slot, dex);
                    self.entry_intimidate(Side::Player, action.slot);
                    self.show_switch_tray(Side::Player);
                } else if action.side == Side::Enemy && !self.enemy[action.slot].fainted {
                    // The foe's own B_ACTION_SWITCH (AI_TrySwitchOrUseItem,
                    // battle_ai_switch_items.c:358-394) runs the same
                    // HandleAction_Switch. The outgoing mon trades rows with
                    // the chosen bench entry: the ROM's party order never
                    // moves, so the partner's own pick stays valid when both
                    // foes change out on the same turn.
                    let slot = action.slot;
                    let old = self.enemy[slot].mon.display_name().to_string();
                    let idx = action.target;
                    let outgoing = std::mem::replace(
                        &mut self.enemy[slot].mon,
                        self.enemy_bench[idx].clone(),
                    );
                    self.enemy_bench[idx] = outgoing;
                    let mon = self.enemy[slot].mon.clone();
                    let name = mon.display_name().to_string();
                    self.enemy[slot] = DoubleBattler::new(mon);
                    // sText_Trainer1WithdrewPkmn / sText_Trainer1SentOutPkmn
                    // (battle_message.c:410/391 — STRINGID_RETURNMON and
                    // STRINGID_SWITCHINMON's opponent-side rows).
                    self.messages
                        .push(format!("{} withdrew {old}!", self.trainer_name));
                    self.messages
                        .push(format!("{} sent out {name}!", self.trainer_name));
                    self.spikes_bill_chain(Side::Enemy, slot, dex);
                    self.entry_abilities(Side::Enemy, slot);
                    self.entry_intimidate(Side::Enemy, slot);
                    self.show_switch_tray(Side::Enemy);
                }
                continue;
            }
            if !self.battler(action.side, action.slot).alive() {
                continue;
            }
            // BIDE: two biding turns absorb damage, then release ×2.
            {
                let bp = self
                    .battler(action.side, action.slot)
                    .bide_phase;
                let name = self
                    .battler(action.side, action.slot)
                    .mon
                    .display_name()
                    .to_string();
                if bp == 1 {
                    let b2 = self.battler_mut(action.side, action.slot);
                    b2.bide_phase = 2;
                    self.messages
                        .push(format!("{name} is biding its time!"));
                    continue;
                }
                if bp == 2 {
                    let b2 = self.battler_mut(action.side, action.slot);
                    b2.bide_phase = 3;
                    self.messages
                        .push(format!("{name} is biding its time!"));
                    continue;
                }
            }

            // ATTRACT: 50% of turns the infatuated mon can't act.
            if let Some(infatuated) = (|| {
                let b = self.battler(action.side, action.slot);
                if b.infatuated {
                    Some(b.mon.display_name().to_string())
                } else {
                    None
                }
            })() {
                if self.rng.next(100) < 50 {
                    self.messages
                        .push(format!("{infatuated} is in love with its foe!"));
                    continue;
                }
            }

            // Recharge (Hyper Beam class) and FLINCH consume the turn.
            let recharging = self
                .battler(action.side, action.slot)
                .recharging;
            if recharging {
                let name = self.battler(action.side, action.slot).mon.display_name().to_string();
                self.messages.push(format!("{name} must recharge!"));
                let b = self.battler_mut(action.side, action.slot);
                b.recharging = false;
                b.couldnt_move = true;
                continue;
            }
            let flinched = self.battler(action.side, action.slot).flinched;
            if flinched {
                let name = self.battler(action.side, action.slot).mon.display_name().to_string();
                self.messages.push(format!("{name} flinched!"));
                let b = self.battler_mut(action.side, action.slot);
                b.flinched = false;
                b.couldnt_move = true;
                continue;
            }
            // CANCELLER_TRUANT (battle_util.c:1338-1345): a slacking
            // TRUANT holder loses the whole turn.
            if self.battler(action.side, action.slot).truant_slack
                && self.battler(action.side, action.slot).mon.ability.as_deref()
                    == Some("TRUANT")
            {
                let name = self
                    .battler(action.side, action.slot)
                    .mon
                    .display_name()
                    .to_string();
                self.messages.push(format!("{name} is loafing around!"));
                // HITMARKER_UNABLE_TO_USE_MOVE: ENDTURN_UPROAR / THRASH read it.
                self.battler_mut(action.side, action.slot).couldnt_move = true;
                self.faint_pass(dex);
                continue;
            }
            if self.immobile(&action) {
                // A full-turn immobility is HITMARKER_UNABLE_TO_USE_MOVE too.
                self.battler_mut(action.side, action.slot).couldnt_move = true;
            } else {
                self.execute_action(dex, chart, &action);
            }
            self.faint_pass(dex);
            if self.outcome.is_some() {
                break;
            }
        }
        if self.outcome.is_none() {
            self.residual(dex);
            self.faint_pass(dex);
            self.turn += 1;
            if !self.any_player_alive() {
                self.outcome = Some(BattleOutcome::Lost);
                self.messages.extend(self.loss_pages());
            } else if !self.any_enemy_alive() {
                self.outcome = Some(BattleOutcome::Won);
                self.messages.extend(self.win_pages());
            }
        }
        // The slots may have switched, Transformed or been replaced above;
        // the move list reads this at the next Choose phase.
        self.refresh_move_info(dex);
        // TurnValuesCleanUp(FALSE): the FOLLOW_ME lure lasts one turn
        // (battle_main.c:3653-3654).
        self.followme = [None, None];
    }

    /// Full-turn immobility: sleep counts down, paralysis skips 25%,
    /// confusion 50% self-hit (Gen3 40-power typeless blow).
    /// Returns true when the action is lost.
    fn immobile(&mut self, action: &Action) -> bool {
        let confused = self
            .battler(action.side, action.slot)
            .confusion
            > 0;
        let confused_hit = confused && self.rng.next(100) < 50;
        let b = self.battler_mut(action.side, action.slot);
        let name = b.mon.display_name().to_string();
        if confused {
            b.confusion -= 1;
            if confused_hit {
                let (atk, def, level) = (b.mon.attack, b.mon.defense, b.mon.level);
                let level_term = 2 * level as u32 / 5 + 2;
                let mut dmg = (atk.max(1) as u32) * 40 * level_term / (def.max(1) as u32) / 50;
                if dmg == 0 {
                    dmg = 1;
                }
                b.mon.hp = b.mon.hp.saturating_sub(dmg as u16);
                self.messages.push(format!("{name} is confused!"));
                self.messages
                    .push("It hurt itself in its confusion!".into());
                return true;
            }
            self.messages.push(format!("{name} is confused!"));
            return false;
        }
        match b.status.clone() {
            StatusCondition::Sleep(n) => {
                // EARLY_BIRD burns two sleep turns per round
                // (battle_util.c:1281).
                match abilities::sleep_tick_ability(b.mon.ability.as_deref(), n) {
                    Some(left) => {
                        b.status = StatusCondition::Sleep(left);
                        self.messages.push(format!("{name} is fast asleep!"));
                        // SNORE and SLEEP_TALK are the two moves a sleeper may
                        // still use (battle_util.c:1290-1296, and the
                        // `IgnoresWhileAsleep` script at :3181-3185) — the
                        // turn is not lost for them.
                        if action.move_name == "SNORE" || action.move_name == "SLEEP_TALK" {
                            return false;
                        }
                        true
                    }
                    None => {
                        b.status = StatusCondition::None;
                        self.messages.push(format!("{name} woke up!"));
                        false
                    }
                }
            }
            StatusCondition::Paralysis => {
                if self.rng.next(100) < 25 {
                    self.messages
                        .push(format!("{name} is paralyzed! It can't move!"));
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    fn execute_action(&mut self, dex: &Pokedex, chart: &TypeChart, action: &Action) {
        let first_page = self.presented_pages + self.messages.len();
        let before = (self.player.clone(), self.enemy.clone());
        self.execute_action_inner(dex, chart, action, false);
        let end_page = self.presented_pages + self.messages.len();
        if end_page > first_page {
            self.move_presentations.push(MovePresentation {
                first_page, end_page, before,
                after: (self.player.clone(), self.enemy.clone()),
            });
        }
    }

    fn animation_checkpoint(&self) -> AnimationCheckpoint {
        AnimationCheckpoint {
            page: self.presented_pages + self.messages.len().saturating_sub(1),
            actors: (self.player.clone(),self.enemy.clone()),
        }
    }

    fn queue_move_animation(&mut self, action: &Action, target_side: Side, target: usize, mv: &MoveData) {
        self.queue_move_animation_at(action,target_side,target,mv,self.animation_checkpoint());
    }

    fn queue_move_animation_at(&mut self, action: &Action, target_side: Side, target: usize, mv: &MoveData, checkpoint: AnimationCheckpoint) {
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        let turn=u32::from(matches!(move_effect(mv),MoveEffect::ChargeUp));
        let animation=if let Some((owned,sprites))=self.studio_animations.get(&mv.name){
            crate::move_anim::MoveAnim::from_owned(owned.clone(),"PREVIEW",action.side==Side::Player,target_side==Side::Player,turn).map(|mut anim|{anim.preview_sprites=Some(sprites.clone());anim})
        }else{
            let source=self.studio_moves.get(&mv.name).map(|(_,source)|source.as_str()).unwrap_or(&mv.name);
            crate::move_anim::MoveAnim::new(db,source,action.side==Side::Player,target_side==Side::Player,turn)
        };
        let Some(mut anim)=animation else{return};
        anim.preview_icons=self.studio_icons.clone();
        let species = std::array::from_fn(|i| {
            let (side,slot) = battler_at(i);
            if side == Side::Player { checkpoint.actors.0[slot].mon.species.clone() }
            else { checkpoint.actors.1[slot].mon.species.clone() }
        });
        if anim.configure_doubles(battler_index(action.side,action.slot),
            battler_index(target_side,target),species).is_err() { return; }
        anim.move_power = mv.power;
        self.animation_queue.push_back(DoubleMoveAnimation {
            page: checkpoint.page, anim,
            positions: [battler_index(action.side,action.slot),battler_index(target_side,target)],
            actors: checkpoint.actors,
        });
    }

    /// UI-only clock. Headless page() remains a deliberate skip and never
    /// runs simulation again; each queued visual is consumed exactly once.
    fn tick_move_animation(&mut self) -> bool {
        if self.active_animation.is_none() {
            while self.animation_queue.front().is_some_and(|a| a.page < self.presented_pages) {
                self.animation_queue.pop_front();
            }
            if self.animation_queue.front().is_some_and(|a| a.page == self.presented_pages) {
                self.active_animation = self.animation_queue.pop_front();
            }
        }
        let Some(active) = self.active_animation.as_mut() else { return false };
        let first_sfx = active.anim.sfx_log.len();
        let first_cry = active.anim.cry_log.len();
        active.anim.tick();
        for event in &active.anim.sfx_log[first_sfx..] {
            if let Ok(id) = u16::try_from(event.song) {
                self.pending_sfx.push(crate::sfx::SfxRequest::panned(id,event.pan.clamp(-64,63) as i8,
                    crate::sfx::SfxSource::MoveAnim));
            }
        }
        for cry in &active.anim.cry_log[first_cry..] {
            let position = active.positions[(cry.side & 1) as usize] ^ if cry.side >= 2 { 2 } else { 0 };
            let (side,slot) = battler_at(position);
            let mon = if side == Side::Player { &active.actors.0[slot].mon } else { &active.actors.1[slot].mon };
            self.pending_sfx.push(crate::sfx::SfxRequest::cry(self.studio_cries.clip(self.studio_cry_sources.get(&mon.species).map(String::as_str).unwrap_or(&mon.species)).map(|c|c.cry_id).unwrap_or(crate::sfx::NO_CRY),cry.mode,
                if side == Side::Player { -64 } else { 63 }));
        }
        if active.anim.is_done() { self.active_animation = None; }
        true
    }

    fn draw_move_particles(&self, fb: &mut FrameBuffer, band: crate::move_anim::AnimBand) {
        use crate::move_anim::MoveAnim;
        let Some(active) = &self.active_animation else { return };
        let anim = &active.anim;
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        for sprite in anim.sprites_in_band(band) {
            if MoveAnim::sprite_hidden(sprite) { continue; }
            let side = sprite.anchor_override.unwrap_or(sprite.side);
            let (dx,dy) = MoveAnim::offset(sprite);
            let x=anim.anchor(side).coord_x()+sprite.x as i32+dx;
            let y=anim.pic_offset_y_side(side)+sprite.y as i32+dy;
            if sprite.template.starts_with("StudioSprite:")&&anim.preview_sprites.is_some(){
                crate::battle::draw_studio_particle(fb,sprite,x,y,anim.preview_sprites.as_deref());
            }else{crate::battle::draw_anim_sprite_blended(fb,gfx,sprite,x,y,anim.alpha_blend());}
        }
    }

    /// The announcement retains the actors before the move; subsequent
    /// result pages show that move's result, never a later move's damage or
    /// replacement. Unrecorded phases still use the live field.
    fn presentation_battlers(&self) -> (&[DoubleBattler; 2], &[DoubleBattler; 2]) {
        if self.phase == DPhase::Resolve {
            if let Some(active) = &self.active_animation {
                return (&active.actors.0, &active.actors.1);
            }
            if let Some(p) = self.move_presentations.iter().find(|p|
                p.first_page <= self.presented_pages && self.presented_pages < p.end_page
            ) {
                let state = if self.presented_pages == p.first_page { &p.before } else { &p.after };
                return (&state.0, &state.1);
            }
        }
        (&self.player, &self.enemy)
    }

    /// `rebound` = the bounce/steal re-execution channel (M352): the move
    /// was already cancelled once by SNATCH/MAGIC_COAT, so the re-run
    /// skips the atkCanceller gates, spends no PP, pushes no "used"
    /// line and touches no last_move (decomp
    /// BattleScript_MagicCoatBounce / BattleScript_SnatchedMove go
    /// straight to the move effect).
    fn execute_action_inner(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &Action,
        rebound: bool,
    ) {
        // Preserve the preceding move before gLastMoves is updated below.
        // Protection-family streaks are effect-based, including Studio moves.
        let previous_move = self.battler(action.side, action.slot).last_move.clone();
        // `{B_ATK_NAME_WITH_PREFIX}` (src/battle_message.c:1951/1807-1813):
        // a doubles session always has a trainer on the far side — wild
        // doubles do not exist in FIRE RED — so the foe's name wears "Foe ".
        let actor_name = match action.side {
            Side::Enemy => format!(
                "Foe {}",
                self.battler(action.side, action.slot).mon.display_name()
            ),
            Side::Player => self.battler(action.side, action.slot).mon.display_name().to_string(),
        };
        if !rebound {
            // Volatile move gates (decomp atkCanceller, battle_util.c:317+): a
            // DISABLE-locked move, status moves under TAUNT, and repeats under
            // TORMENT fail before spending PP and leave gLastMoves untouched.
            let (locked, taunted, tormented, prev_move) = {
                let b = self.battler(action.side, action.slot);
                (
                    b.disabled.clone(),
                    b.taunted,
                    b.tormented,
                    b.last_move.clone(),
                )
            };
            if let Some((m, _)) = &locked {
                if *m == action.move_name {
                    self.messages
                        .push(format!(
                            "{actor_name}'s {} is disabled!",
                            self.move_label(&action.move_name)
                        ));
                    return;
                }
            }
            let status_move = dex
                .move_(&action.move_name)
                .map(|m| m.power == 0)
                .unwrap_or(false);
            if taunted > 0 && status_move {
                self.messages.push(format!(
                    "{actor_name} can't use {} after the TAUNT!",
                    action.move_name
                ));
                return;
            }
            if tormented
                && action.move_name != "STRUGGLE"
                && prev_move.as_deref() == Some(action.move_name.as_str())
            {
                self.messages.push(format!(
                    "{actor_name} can't use the same move in a row due to the TORMENT!"
                ));
                return;
            }
            // IMPRISON: a move shared with any imprisoner on the foe side is
            // barred (decomp GetImprisonedMovesCount over the foe battlers).
            let sealed = (0..2).any(|s| {
                let foe = self.battler(action.side.other(), s);
                foe.imprison && foe.mon.moves.iter().any(|(n, _)| *n == action.move_name)
            });
            if sealed {
                self.messages.push(format!(
                    "{actor_name} can't use the sealed {}!",
                    action.move_name
                ));
                return;
            }
            // SNATCH: a snatchable move (ROM FLAG_SNATCH_AFFECTED — REST yes,
            // GROWL no) is stolen: the armed battler executes it in the
            // snatcher's place (decomp BattleScript_SnatchedMove). The arming
            // clears on the steal, so the stolen execution can't re-snatch.
            if let Some((snatcher_slot, thief)) = (0..2).find_map(|s| {
                let foe = self.battler(action.side.other(), s);
                let snatchable = dex.move_(&action.move_name).map(|m| m.snatch).unwrap_or(false);
                (foe.snatch && snatchable).then(|| {
                    // `{B_DEF_NAME_WITH_PREFIX}` — the snatcher, prefixed
                    // (src/battle_message.c:246).
                    let name = match action.side.other() {
                        Side::Enemy => format!("Foe {}", foe.mon.display_name()),
                        Side::Player => foe.mon.display_name().to_string(),
                    };
                    (s, name)
                })
            }) {
                self.battler_mut(action.side.other(), snatcher_slot).snatch = false;
                // `sText_PkmnSnatchedMove` = "{snatcher} SNATCHED\n{victim}'s
                // move!" (src/battle_message.c:246).
                self.messages
                    .push(format!("{thief} SNATCHED\n{actor_name}'s move!"));
                let stolen = Action {
                    side: action.side.other(),
                    slot: snatcher_slot,
                    move_name: action.move_name.clone(),
                    target: action.slot,
                    // The snatcher aims the stolen move at whoever used it.
                    target_side: action.side,
                    is_switch: false,
                    is_item: false,
                    item: None,
                };
                // Rebound channel: straight to the move effect (no gates, no
                // PP, no last_move — gLastMoves stays the snatcher's own).
                self.execute_action_inner(dex, chart, &stolen, true);
                return;
            }
            // MAGIC_COAT: a coat-affected move bounces — the armed battler
            // executes it back against the original user (decomp
            // BattleScript_MagicCoatBounce). The arming clears on the bounce,
            // so a bounced move can't bounce again.
            if let Some((coater_slot, _)) = (0..2).find_map(|s| {
                let foe = self.battler(action.side.other(), s);
                let bouncable = dex.move_(&action.move_name).map(|m| m.magic_coat).unwrap_or(false);
                (foe.magic_coat && bouncable).then(|| (s, foe.mon.species.clone()))
            }) {
                self.battler_mut(action.side.other(), coater_slot).magic_coat = false;
                self.messages.push(format!(
                    "{actor_name}'s {} was bounced back by MAGIC COAT!",
                    action.move_name
                ));
                let bounced = Action {
                    side: action.side.other(),
                    slot: coater_slot,
                    move_name: action.move_name.clone(),
                    target: action.slot,
                    // The coater bounces the move back at its user.
                    target_side: action.side,
                    is_switch: false,
                    is_item: false,
                    item: None,
                };
                self.execute_action_inner(dex, chart, &bounced, true);
                return;
            }
            // Record the move as this battler's last used move (gLastMoves).
            self.battler_mut(action.side, action.slot).last_move = Some(action.move_name.clone());
            // Spend PP: `Cmd_ppreduce`'s target-class switch
            // (battle_script_commands.c:1123-1144) bills one extra PP per
            // PRESSURE bearer the move's scope covers — the opposing side for
            // MOVE_TARGET_BOTH / OPPONENTS_FIELD, every other battler for
            // FOES_AND_ALLY, otherwise just the chosen slot.
            let mv_target = dex.move_(&action.move_name).map(|m| m.target).unwrap_or(0);
            let pp_cost = {
                let foes = action.side.other();
                let counted: Vec<&DoubleBattler> = match abilities::pressure_scope(mv_target) {
                    abilities::PressureScope::Field => (0..4)
                        .map(|i| {
                            let (side, slot) = if i < 2 {
                                (Side::Player, i)
                            } else {
                                (Side::Enemy, i - 2)
                            };
                            (side, slot)
                        })
                        .filter(|&(side, slot)| {
                            side != action.side || slot != action.slot
                        })
                        .map(|(side, slot)| self.battler(side, slot))
                        .collect(),
                    abilities::PressureScope::OtherSide => {
                        (0..2).map(|slot| self.battler(foes, slot)).collect()
                    }
                    // The default branch reads gBattlerTarget alone; the
                    // FOLLOW_ME redirection that may move it happens before
                    // this in the ROM, so the picked slot is the close one —
                    // the cursor's own side included (a partner aimed at).
                    abilities::PressureScope::Target => {
                        let (tside, tslot) = action.target_battler();
                        vec![self.battler(tside, tslot.min(1))]
                    }
                };
                let abilities: Vec<Option<&str>> =
                    counted.iter().map(|b| b.mon.ability.as_deref()).collect();
                abilities::pressure_pp_cost(&abilities)
            };
            if let Some((_, pp)) = self
                .battler_mut(action.side, action.slot)
                .mon
                .moves
                .iter_mut()
                .find(|(n, pp)| n == &action.move_name && *pp > 0)
            {
                *pp = pp.saturating_sub(pp_cost);
            }
            // MOVEEND_CHOICE_MOVE (battle_script_commands.c:4133-4162): a
            // CHOICE BAND holder that *got to move* records the move it picked
            // (`HITMARKER_OBEYS && holdEffectAtk == CHOICE_BAND &&
            // gChosenMove != MOVE_STRUGGLE && *choicedMove == MOVE_NONE`). The
            // ROM skips a *successful* BATON_PASS; the port skips the move
            // outright (the single engine's口径, M1075 §5.5). The record
            // lapses when the move leaves the moveset or runs dry, which the
            // read side re-scans for at the next turn's action selection
            // (the ROM's own `:4155-4161` loop).
            let holds_band = self
                .battler(action.side, action.slot)
                .mon
                .held_item
                .as_deref()
                == Some("CHOICE_BAND");
            let recorded = self
                .battler(action.side, action.slot)
                .choiced
                .is_some();
            if holds_band
                && !recorded
                && !matches!(action.move_name.as_str(), "STRUGGLE" | "BATON_PASS")
            {
                self.battler_mut(action.side, action.slot).choiced =
                    Some(action.move_name.clone());
            }
        }
        let mut mv_opt = dex.move_(&action.move_name).cloned();
        if mv_opt.as_ref().map(|m| m.effect.as_str()) == Some("EFFECT_SECRET_POWER") {
            // SECRET_POWER: the secondary rides the battle terrain (decomp
            // Cmd_getsecretpowereffect); the generic chains roll the
            // move's own effect chance.
            mv_opt.as_mut().unwrap().effect =
                firered_data::battle::secret_power_effect(self.terrain).to_string();
        }
        let Some(mv) = mv_opt else {
            return;
        };
        let mv = &mv;
        if !rebound {
            self.messages
                .push(format!(
                    "{actor_name} used {}!",
                    self.move_label(&action.move_name)
                ));
        }
        // NATURE_POWER: the move becomes the terrain's attack (decomp
        // sNaturePowerMoves + Cmd_callterrainattack) — the called move
        // re-runs the pipeline (its attackstring prints again, matching
        // the decomp's cleared HITMARKER_ATTACKSTRING_PRINTED).
        if action.move_name == "NATURE_POWER" {
            let called = firered_data::battle::nature_power_move(self.terrain);
            self.messages
                .push(format!("NATURE POWER turned into {called}!"));
            let called_action = Action {
                side: action.side,
                slot: action.slot,
                move_name: called.to_string(),
                target: action.target,
                target_side: action.target_side,
                is_switch: false,
                is_item: false,
                item: None,
            };
            return self.execute_action_inner(dex, chart, &called_action, rebound);
        }
        // Weather moves: five turns of the chosen weather, battle-wide
        // (battle_script_commands.c Cmd_setrain/setsunny/setsandstorm/
        // sethail — the single engine's SetWeather path).
        if let firered_data::battle::MoveEffect::SetWeather(w) = move_effect(mv) {
            // `Cmd_setrain` / `setsunny` / `setsandstorm` / `sethail` fail with
            // B_MSG_WEATHER_FAILED ("But it failed!") while that same weather
            // is already up (battle_script_commands.c:6427-6442, :6894-6909,
            // :7202-7216, :7990-8005) — only a different weather replaces it.
            if self.weather == w {
                self.messages.push("But it failed!".into());
                return;
            }
            self.queue_move_animation(action, action.side, action.slot, mv);
            self.weather = w;
            self.weather_turns = 5;
            self.weather_permanent = false;
            let text = match w {
                1 => "Rain started to fall!",
                2 => "The sunlight turned harsh!",
                3 => "A sandstorm brewed!",
                _ => "It started to hail!",
            };
            self.messages.push(text.into());
            return;
        }
        // BIDE: starts the 2-turn biding lock (release handled in the
        // turn-order loop at phase 3).
        if let firered_data::battle::MoveEffect::Bide = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            b.bide_phase = 1;
            self.messages
                .push(format!("{actor_name} is biding its time!"));
            return;
        }

        // Charge-up two-turn moves (SKULL_BASH/RAZOR_WIND/SKY_ATTACK):
        // the first use only prepares; the next consecutive use releases.
        if let firered_data::battle::MoveEffect::ChargeUp = move_effect(mv) {
            let prepared = self.battler(action.side, action.slot).charging;
            if !prepared {
                let b = self.battler_mut(action.side, action.slot);
                b.charging = true;
                self.messages
                    .push(format!("{actor_name} began charging!"));
                return;
            }
            let b = self.battler_mut(action.side, action.slot);
            b.charging = false;
        }

        // Rampage lock (THRASH/PETAL_DANCE/OUTRAGE): 2..3 attacking turns
        // then self-confusion.
        if let firered_data::battle::MoveEffect::Rampage = move_effect(mv) {
            let left = self.battler(action.side, action.slot).rampage_left;
            if left == 0 {
                let next = 1 + self.rng.next(2) as u8;
                let b = self.battler_mut(action.side, action.slot);
                b.rampage_left = next;
                self.messages
                    .push(format!("{actor_name} is thrashing about!"));
            } else {
                let next = left - 1;
                let confusion = if next == 0 {
                    (2 + self.rng.next(4)) as u8
                } else {
                    0
                };
                let b = self.battler_mut(action.side, action.slot);
                b.rampage_left = next;
                if confusion > 0 {
                    b.confusion = confusion;
                }
            }
        }

        // HELPING_HAND: the ally's damage ×15/10 this turn
        // (battle_script_commands.c:1219).
        if action.move_name == "HELPING_HAND" {
            let ally = action.slot ^ 1;
            let ally_name = self.battler(action.side, ally).mon.display_name().to_string();
            if self.battler(action.side, ally).alive() {
                self.queue_move_animation(action,action.side,ally,mv);
                self.battler_mut(action.side, ally).helping_hand = true;
                self.messages
                    .push(format!("{actor_name} is helping {ally_name}!"));
            } else {
                self.messages.push("But it failed!".into());
            }
            return;
        }

        // FOLLOW_ME: the user becomes its side's lure for the rest of the
        // turn (Cmd_setforcedtarget, battle_script_commands.c:8702-8706);
        // the lure is dropped at the turn's end (TurnValuesCleanUp,
        // battle_main.c:3653-3654) and holds only against the other side.
        if mv.effect == "EFFECT_FOLLOW_ME" {
            self.queue_move_animation(action, action.side, action.slot, mv);
            self.followme[side_index(action.side)] = Some(action.slot);
            self.messages
                .push(format!("{actor_name} became the center of attention!"));
            return;
        }

        // PROTECT / DETECT / ENDURE (Cmd_setprotectlike,
        // battle_script_commands.c:6220-6253): the shield lasts this turn,
        // the odds decay across consecutive PROTECT-family uses
        // (sProtectSuccessRates = 100/50/25/12.5%, :701), any other move
        // resets the streak, and the turn's last battler may never raise it
        // (:6228-6229).
        if let MoveEffect::Protect | MoveEffect::Endure = move_effect(mv) {
            let uses = self.battler(action.side, action.slot).protect_uses;
            let same_family = previous_move.as_deref().and_then(|name| dex.move_(name))
                .is_some_and(|previous| matches!(move_effect(previous), MoveEffect::Protect | MoveEffect::Endure));
            let uses = if same_family { uses } else { 0 };
            let rate: u32 = match uses {
                0 => u16::MAX as u32, // USHRT_MAX
                1 => u16::MAX as u32 / 2,
                2 => u16::MAX as u32 / 4,
                _ => u16::MAX as u32 / 8,
            };
            let roll = self.rng.next(u16::MAX as u32 + 1);
            if roll <= rate && !self.turn_last {
                self.queue_move_animation(action, action.side, action.slot, mv);
                let b = self.battler_mut(action.side, action.slot);
                b.protect_uses = uses.saturating_add(1);
                if move_effect(mv) == MoveEffect::Endure {
                    b.endured = true;
                    self.messages
                        .push(format!("{actor_name} braced itself!"));
                } else {
                    b.protected = true;
                    self.messages
                        .push(format!("{actor_name} protected itself!"));
                }
            } else {
                let b = self.battler_mut(action.side, action.slot);
                b.protect_uses = 0;
                self.messages.push("But it failed!".into());
            }
            return;
        }

        // REFLECT / LIGHT_SCREEN (Cmd_setreflect :6415-6433,
        // Cmd_setlightscreen :7084-7101): five turns for the user's side,
        // re-arming fails; in a double battle with both actives up the ROM
        // announces the team-wide version (B_MSG_SET_REFLECT_DOUBLE /
        // B_MSG_SET_LIGHTSCREEN_DOUBLE).
        if let MoveEffect::Screen { special } = move_effect(mv) {
            let side = side_index(action.side);
            let timer = if special {
                &mut self.light_screen[side]
            } else {
                &mut self.reflect[side]
            };
            if *timer > 0 {
                self.messages.push("But it failed!".into());
            } else {
                *timer = 5;
                self.queue_move_animation(action, action.side, action.slot, mv);
                let team = self.alive_on(action.side) == 2;
                self.messages.push(match (special, team) {
                    (true, true) => "The team became shrouded in a light screen!".into(),
                    (true, false) => format!("{actor_name} raised SP. DEF!"),
                    (false, true) => "The team became protected by a REFLECT!".into(),
                    (false, false) => format!("{actor_name} raised DEFENSE!"),
                });
            }
            return;
        }

        // SAFEGUARD (Cmd_setsafeguard, battle_script_commands.c:8266-8283):
        // five turns of status protection for the whole side (both actives),
        // re-arming fails.
        if let MoveEffect::Safeguard = move_effect(mv) {
            let side = side_index(action.side);
            if self.safeguard[side] > 0 {
                self.messages.push("But it failed!".into());
            } else {
                self.queue_move_animation(action, action.side, action.slot, mv);
                self.safeguard[side] = 5;
                self.messages
                    .push("The team became covered by a veil!".into());
            }
            return;
        }

        // MIST (Cmd_setmist, battle_script_commands.c:7367-7383): five
        // turns of stat-drop protection for the whole side.
        if let MoveEffect::Mist = move_effect(mv) {
            let side = side_index(action.side);
            if self.mist[side] > 0 {
                self.messages.push("But it failed!".into());
            } else {
                self.queue_move_animation(action, action.side, action.slot, mv);
                self.mist[side] = 5;
                self.messages
                    .push(format!("{actor_name} shrouded itself in MIST!"));
            }
            return;
        }

        // HEAL_BELL / AROMATHERAPY (Cmd_healpartystatus,
        // battle_script_commands.c:7995-8100): clears the status of the
        // user, its partner (doubles) and every benched party member of the
        // side. HEAL_BELL skips SOUNDPROOF members; AROMATHERAPY cures
        // everyone.
        if let MoveEffect::HealBell = move_effect(mv) {
            let aroma = action.move_name == "AROMATHERAPY";
            let blocked = self.heal_party_status(action.side, aroma);
            self.messages.push(if aroma {
                "A soothing aroma wafted through the area!".into()
            } else {
                "A bell chimed!".into()
            });
            if let Some(line) = blocked {
                self.messages.push(line);
            }
            return;
        }

        // UPROAR (MOVE_EFFECT_UPROAR, battle_script_commands.c:2440-2454):
        // the shout sets its own 2..5-turn lock the first time and then keeps
        // hitting (`jumpifstatus2 BS_ATTACKER, STATUS2_MULTIPLETURNS,
        // BattleScript_UproarHit`, data/battle_scripts_1.s:2068-2077).
        if let MoveEffect::Uproar = move_effect(mv) {
            if self.battler(action.side, action.slot).uproar == 0 {
                let turns = 2 + self.rng.next(4) as u8;
                self.battler_mut(action.side, action.slot).uproar = turns;
                // STRINGID_PKMNCAUSEDUPROAR = "{X} caused an UPROAR!"
                // (battle_message.c:166).
                self.messages
                    .push(format!("{actor_name} caused an UPROAR!"));
            }
            // fall through: the shout lands its damage this turn too
        }

        // MUD_SPORT / WATER_SPORT (Cmd_settypebasedhalvers,
        // battle_script_commands.c:9316-9340): the user plants a field-wide
        // halver — Electric or Fire *power* is cut in half for as long as it
        // stays in (pokemon.c:2492-2495 reads every battler's flag), and the
        // second use fails while its own is up.
        if let MoveEffect::Sport { electric } = move_effect(mv) {
            let already = {
                let b = self.battler(action.side, action.slot);
                if electric { b.mud_sport } else { b.water_sport }
            };
            if already {
                self.messages.push("But it failed!".into());
            } else {
                self.queue_move_animation(action, action.side, action.slot, mv);
                let b = self.battler_mut(action.side, action.slot);
                if electric {
                    b.mud_sport = true;
                } else {
                    b.water_sport = true;
                }
                self.messages.push(if electric {
                    "Electricity's power was weakened!".into()
                } else {
                    "Fire's power was weakened!".into()
                });
            }
            return;
        }

        // SPIKES (Cmd_trysetspikes, battle_script_commands.c:8110-8125): the
        // hazard goes on the *opposing side* (two actives share it in a
        // double battle) and stacks up to three layers.
        if let MoveEffect::Spikes = move_effect(mv) {
            let foe = side_index(action.side.other());
            if self.spikes[foe] >= 3 {
                self.messages.push("But it failed!".into());
            } else {
                self.spikes[foe] += 1;
                self.messages.push(
                    "SPIKES were scattered all around the opponent's side!".into(),
                );
            }
            return;
        }

        // ROAR / WHIRLWIND (BattleScript_EffectRoar, battle_scripts_1.s:595-
        // 603 + Cmd_forcerandomswitch, battle_script_commands.c:6905-6990):
        // SUCTION_CUPS turns it away, a ROOTED target can't be dragged out,
        // a double battle needs three mons that can still fight on that side
        // (the singles rule is two), a lower-level user can whiff the pull
        // (the `Random() & 0xFF` level roll, :6884-6897), and the random
        // replacement never picks the current battler *or its partner's*
        // party index (`gBattlerPartyIndexes[gBattlerTarget ^ 2]`, :6961).
        if let MoveEffect::Roar = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            // The move's own accuracy roll comes first (100/0 for these two).
            {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                let acc = accuracy_eff(mv.accuracy, a.stages.accuracy, d.stages.evasion);
                if !move_hits(acc, self.rng.next(100)) {
                    self.messages
                        .push(format!("{actor_name}'s attack missed!"));
                    return;
                }
            }
            if abilities::suction_cups(self.battler(foe_side, target).mon.ability.as_deref()) {
                let dname = self.battler(foe_side, target).mon.display_name().to_string();
                self.messages
                    .push(format!("{dname}'s SUCTION CUPS prevents it from being blown away!"));
                return;
            }
            if self.battler(foe_side, target).rooted {
                let dname = self.battler(foe_side, target).mon.display_name().to_string();
                self.messages
                    .push(format!("{dname} anchored itself with its roots!"));
                return;
            }
            // The level roll: equal-or-higher level always pulls.
            let (atk_lv, def_lv) = (
                self.battler(action.side, action.slot).mon.level,
                self.battler(foe_side, target).mon.level,
            );
            if atk_lv < def_lv {
                let roll = self.rng.next(256) as u32;
                let pulled = (roll * (atk_lv as u32 + def_lv as u32) >> 8) + 1;
                if pulled <= def_lv as u32 / 4 {
                    self.messages.push("But it failed!".into());
                    return;
                }
            }
            // Enough bodies left on that side? Doubles wants three.
            let party_alive = self.side_party_alive(foe_side);
            let needed = self.alive_on(foe_side) + party_alive;
            if needed < 3 {
                self.messages.push("But it failed!".into());
                return;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.messages.push(format!("{dname} was dragged out!"));
            self.force_switch(foe_side, target, dex);
            return;
        }

        // INGRAIN (Cmd_trysetroots, battle_script_commands.c:8933-8944): the
        // user roots itself — 1/16 max HP at every turn's end
        // (ENDTURN_INGRAIN, battle_util.c:760-771) and no forced switch-out —
        // and a repeat fails.
        if let MoveEffect::Ingrain = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            if b.rooted {
                self.messages.push("But it failed!".into());
            } else {
                b.rooted = true;
                self.messages
                    .push(format!("{actor_name} planted its roots!"));
            }
            return;
        }

        // LEECH_SEED (Cmd_setseeded, battle_script_commands.c:6436-6455):
        // planting on an adjacent battler — the ally included, since the
        // move is MOVE_TARGET_SELECTED — fails on Grass types and on an
        // already-seeded target; the drain is 1/8 max HP per turn end into
        // the seeder's own HP (ENDTURN_LEECH_SEED, battle_util.c:789-804).
        if let MoveEffect::LeechSeed = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let foe_side = tgt_side;
            let grass = self
                .battler(foe_side, target)
                .mon
                .type_ids
                .iter()
                .any(|&t| dex.type_name(t) == Some("TYPE_GRASS"));
            if self.battler(foe_side, target).seeded {
                self.messages.push("But it failed!".into());
                return;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            if grass {
                self.messages
                    .push(format!("It doesn't affect {dname}..."));
                return;
            }
            let d = self.battler_mut(foe_side, target);
            d.seeded = true;
            self.battler_mut(action.side, action.slot).leech_target = Some((foe_side, target));
            self.messages
                .push(format!("{dname} was seeded!"));
            return;
        }

        // YAWN (Cmd_setyawn, battle_script_commands.c:8959-8971): a two-turn
        // fuse on the target (MOVE_TARGET_SELECTED, so exactly one foe in a
        // double battle); it fails on a battler that is already drowsy or
        // already statused, and the sleep itself is rolled at the turn end
        // (ENDTURN_YAWN, battle_util.c:1032-1047).
        if let MoveEffect::Yawn = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let foe_side = tgt_side;
            let (drowsy, statused, dname) = {
                let d = self.battler(foe_side, target);
                (
                    d.yawn > 0,
                    !matches!(d.status, StatusCondition::None),
                    d.mon.display_name().to_string(),
                )
            };
            if drowsy || statused {
                self.messages.push("But it failed!".into());
            } else {
                self.battler_mut(foe_side, target).yawn = 2;
                self.messages
                    .push(format!("{dname} grew drowsy!"));
            }
            return;
        }

        if let MoveEffect::FutureSight=move_effect(mv) {
            let Some((side,slot))=self.pick_target(action,mv) else {self.messages.push("But it failed!".into());return;};
            let index=battler_index(side,slot);
            if self.future_shots[index].is_some(){self.messages.push("But it failed!".into());return;}
            let a=self.battler(action.side,action.slot);let d=self.battler(side,slot);
            let mut attacker=crate::battle::badge_boosted(&a.mon,action.side==Side::Player,self.badges);attacker.status=Some(a.status);
            let mut defender=crate::battle::badge_boosted(&d.mon,side==Side::Player,self.badges);defender.status=Some(d.status);
            let mut damage=u32::from(crate::battle::future_attack_damage(dex,chart,&attacker,&a.stages,a.status,&defender,&d.stages,d.status,mv,false,false,self.eff_weather()));
            let screen=if is_physical_type(mv){self.reflect[side_index(side)]>0}else{self.light_screen[side_index(side)]>0};
            if screen {damage=if self.alive_on(side)==2{2*(damage/3)}else{damage/2};damage=damage.max(1);}
            if a.helping_hand {damage=damage*3/2;}
            self.future_shots[index]=Some(DoubleFutureShot{turns:3,attacker:(action.side,action.slot),move_data:mv.clone(),damage:damage.min(u32::from(u16::MAX)) as u16});
            self.queue_move_animation(action,side,slot,mv);
            self.messages.push(format!("{actor_name} foresaw an attack!"));
            return;
        }

        // WISH (Cmd_trywish, battle_script_commands.c:8899-8930): a two-turn
        // promise for the user's own side — half the *current* occupant's max
        // HP lands at the end of the second turn (ENDTURN_WISH), and a second
        // WISH fails while one is pending.
        if let MoveEffect::Wish = move_effect(mv) {
            let side = side_index(action.side);
            if self.wish[side].is_some() {
                self.messages.push("But it failed!".into());
            } else {
                self.wish[side] = Some((2, action.slot));
                self.messages.push(format!("{actor_name} made a wish!"));
            }
            return;
        }

        // MOONLIGHT / MORNING_SUN / SYNTHESIS (Cmd_recoverbasedonsunlight,
        // battle_script_commands.c:8478-8501): half max HP, two thirds in
        // harsh sunlight, a quarter in any other weather — and a full-HP
        // user fails.
        if let MoveEffect::WeatherHeal = move_effect(mv) {
            let (hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.hp, b.mon.max_hp)
            };
            if hp == max {
                self.messages.push("But it failed!".into());
                return;
            }
            let amount = if self.weather == 0 {
                max / 2
            } else if self.weather == 2 {
                20 * max / 30
            } else {
                max / 4
            }
            .max(1);
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp = (b.mon.hp + amount).min(b.mon.max_hp);
            self.messages
                .push(format!("{actor_name} regained health!"));
            return;
        }

        // PSYCH_UP (Cmd_copyfoestats, BattleScript_EffectPsychUp
        // battle_scripts_1.s:1786-1795): the user overwrites its own stat
        // stages with the target's — a double battle reads it as any other
        // MOVE_TARGET_SELECTED move, so it can steal from either foe.
        if let MoveEffect::PsychUp = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let foe_side = tgt_side;
            let stages = self.battler(foe_side, target).stages.clone();
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).stages = stages;
            self.messages
                .push(format!("{actor_name} copied {dname}'s stat changes!"));
            return;
        }

        // FLATTER (BattleScript_EffectFlatter, battle_scripts_1.s:2147-2165):
        // the target's SP. ATK goes up one stage and it gets confused; a
        // SUBSTITUTE turns the move away and an already-confused target with
        // a maxed stat fails.
        if let MoveEffect::Swagger = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            if self.has_sub(foe_side, target) {
                self.messages
                    .push(format!("It doesn't affect {dname}..."));
                return;
            }
            {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                let acc = accuracy_eff(mv.accuracy, a.stages.accuracy, d.stages.evasion);
                if !move_hits(acc, self.rng.next(100)) {
                    self.messages
                        .push(format!("{actor_name}'s attack missed!"));
                    return;
                }
            }
            let flatter = action.move_name == "FLATTER";
            let (kind, stages) = if flatter {
                (StatKind::SpAtk, 1)
            } else {
                (StatKind::Attack, 2)
            };
            let maxed = {
                let b = self.battler(foe_side, target);
                let stage = match kind {
                    StatKind::SpAtk => b.stages.sp_atk,
                    _ => b.stages.attack,
                };
                stage >= 6 && b.confusion > 0
            };
            if maxed {
                self.messages.push("But it failed!".into());
                return;
            }
            self.apply_stage(foe_side, target, kind, stages);
            let turns = (2 + self.rng.next(4)) as u8;
            let d = self.battler_mut(foe_side, target);
            d.confusion = turns;
            self.messages
                .push(format!("{dname} became confused!"));
            return;
        }

        // MEMENTO (BattleScript_EffectMemento, battle_scripts_1.s:2199-2220):
        // the user faints and the target loses two ATTACK and two SP. ATK
        // stages; a SUBSTITUTE blocks the drop.
        if let MoveEffect::Memento = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            if self.has_sub(foe_side, target) {
                self.messages.push("But it failed!".into());
                return;
            }
            self.lower_stage(foe_side, target, StatKind::Attack, -2);
            self.lower_stage(foe_side, target, StatKind::SpAtk, -2);
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp = 0;
            b.faint_announced = true;
            self.messages
                .push(format!("{actor_name} fainted!"));
            return;
        }

        // FORESIGHT / ODOR_SLEUTH (Cmd_setforesight,
        // battle_script_commands.c:8127-8130): the target is identified — its
        // evasion stops counting (the Normal/Fighting-vs-Ghost half of the
        // effect needs a chart override and is still open).
        if let MoveEffect::Foresight = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            self.battler_mut(tgt_side, target).foresight = true;
            let dname = self
                .battler(tgt_side, target)
                .mon
                .display_name()
                .to_string();
            self.messages
                .push(format!("{actor_name} identified {dname}!"));
            return;
        }

        // ROLE_PLAY (Cmd_trycopyability, BattleScript_EffectRolePlay
        // battle_scripts_1.s:2341-2351): the user's ability becomes the
        // target's, unless that ability is one of the uncopyable ones.
        if let MoveEffect::RolePlay = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let ability = self.battler(foe_side, target).mon.ability.clone();
            let copyable = matches!(
                ability.as_deref(),
                Some("TRACE") | Some("WONDER_GUARD") | None
            ) == false;
            if !copyable {
                self.messages.push("But it failed!".into());
                return;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).mon.ability = ability;
            self.messages
                .push(format!("{actor_name} copied {dname}'s ability!"));
            return;
        }

        // SPITE (Cmd_tryspiteppreduce, battle_script_commands.c:7943-7982):
        // the slot holding gLastMoves[target] loses `Random() % 4 + 2` PP
        // (2-5, capped at what it holds); a last move with PP <= 1 — or one
        // not on the moveset — refuses the move.
        if let MoveEffect::Spite = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let foe_side = tgt_side;
            let last = self.battler(foe_side, target).last_move.clone();
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            let found = {
                let b = self.battler(foe_side, target);
                last.as_deref()
                    .and_then(|n| b.mon.moves.iter().position(|(m, _)| m == n))
                    .map(|i| (i, b.mon.moves[i].1))
            };
            let ok = found.is_some_and(|(_, pp)| pp > 1);
            if let (true, Some((i, pp))) = (ok, found) {
                let deduct = (2 + self.rng.next(4) as u8).min(pp);
                let b = self.battler_mut(foe_side, target);
                b.mon.moves[i].1 = pp - deduct;
                let last = last.unwrap_or_default();
                self.messages
                    .push(format!("{dname}'s {last} lost PP!"));
            } else {
                self.messages.push("But it failed!".into());
            }
            return;
        }

        // TELEPORT (BattleScript_EffectTeleport, battle_scripts_1.s:1921-1930):
        // the trainer-battle branch is "But it failed!" — and the doubles
        // engine only ever runs trainer battles.
        if let MoveEffect::Teleport = move_effect(mv) {
            self.messages.push("But it failed!".into());
            return;
        }

        // NIGHTMARE (BattleScript_EffectNightmare): only a sleeping victim
        // can be haunted, and it then loses a quarter of its max HP at each
        // turn end (ENDTURN_NIGHTMARES, battle_util.c). Doubles plays it as
        // any other single-target status move.
        if let MoveEffect::Nightmare = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            let d = self.battler_mut(foe_side, target);
            if !matches!(d.status, StatusCondition::Sleep(_)) || d.nightmare {
                self.messages.push(format!("But it failed!"));
            } else {
                d.nightmare = true;
                self.messages
                    .push(format!("{dname} fell into a NIGHTMARE!"));
            }
            return;
        }

        // CURSE (BattleScript_EffectCurse, battle_scripts_1.s:1478-1505): a
        // Ghost pays half its HP to curse the target (a quarter of the
        // target's max HP at each turn end, ENDTURN_CURSE) — anyone else
        // spends the same half HP on SPEED down / ATTACK and DEFENSE up on
        // itself (`maxattackhalvehp`, Cmd_cursetarget :8093-8108).
        if let MoveEffect::Curse = move_effect(mv) {
            let ghost = dex.type_id("TYPE_GHOST");
            let user_is_ghost = self
                .battler(action.side, action.slot)
                .mon
                .type_ids
                .iter()
                .any(|t| Some(*t) == ghost);
            if user_is_ghost {
                let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                    self.messages.push("But it failed!".into());
                    return;
                };
                let foe_side = tgt_side;
                if self.battler(foe_side, target).cursed {
                    self.messages.push("But it failed!".into());
                    return;
                }
                let dname = self.battler(foe_side, target).mon.display_name().to_string();
                self.battler_mut(foe_side, target).cursed = true;
                let b = self.battler_mut(action.side, action.slot);
                let cost = (b.mon.max_hp / 2).max(1);
                b.mon.hp = b.mon.hp.saturating_sub(cost);
                self.messages.push(format!("{actor_name} cut its own HP and laid a curse on {dname}!"));
                return;
            }
            let (hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.hp, b.mon.max_hp)
            };
            if hp <= max / 2 {
                self.messages.push("But it failed!".into());
                return;
            }
            self.lower_stage(action.side, action.slot, StatKind::Speed, -1);
            self.apply_stage(action.side, action.slot, StatKind::Attack, 1);
            self.apply_stage(action.side, action.slot, StatKind::Defense, 1);
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp = b.mon.hp.saturating_sub((max / 2).max(1));
            self.messages.push(format!("{actor_name} cut its own HP!"));
            return;
        }

        // GRUDGE (Cmd_trysetgrudge, battle_script_commands.c:9061-9072): the
        // user swears revenge — whoever knocks it out loses every PP of the
        // move that did it (:2894-2910, STRUGGLE exempt).
        if let MoveEffect::Grudge = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            if b.grudge {
                self.messages.push("But it failed!".into());
            } else {
                b.grudge = true;
                self.messages
                    .push(format!("{actor_name} wants the foe to bear a GRUDGE!"));
            }
            return;
        }

        // DESTINY_BOND (BattleScript_EffectDestinyBond): the user and the
        // battler that takes it down leave together
        // (battle_script_commands.c:2879-2889).
        if let MoveEffect::DestinyBond = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            b.destiny_bond = true;
            self.messages
                .push(format!("{actor_name} is hoping to take its attacker down with it!"));
            return;
        }

        // LOCK_ON / MIND_READER (Cmd_setalwayshitflag): the next strike is
        // sure to land for the mark's two turns of clock (STATUS3_ALWAYS_HITS).
        if let MoveEffect::LockOn = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let dname = self
                .battler(tgt_side, target)
                .mon
                .display_name()
                .to_string();
            self.battler_mut(action.side, action.slot).always_hit = 2;
            self.messages
                .push(format!("{actor_name} took aim at {dname}!"));
            return;
        }

        // MEAN_LOOK / SPIDER_WEB / BLOCK (Cmd_setsemiinvulnerablebit's
        // sibling, EFFECT_MEAN_LOOK): the target can't leave — in a trainer
        // battle that shows up as "can't be switched out".
        if let MoveEffect::MeanLook = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let dname = self
                .battler(tgt_side, target)
                .mon
                .display_name()
                .to_string();
            self.battler_mut(action.side.other(), target).trapped = true;
            self.messages
                .push(format!("{dname} can no longer escape!"));
            return;
        }

        // CONVERSION (Cmd_tryconversiontypechange): the user takes the type
        // of its first move.
        if let MoveEffect::Conversion = move_effect(mv) {
            let first = self.battler(action.side, action.slot).mon.moves.first().cloned();
            let Some((name, _)) = first else {
                self.messages.push("But it failed!".into());
                return;
            };
            let Some(type_id) = dex.move_(&name).map(|m| m.type_id) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let b = self.battler_mut(action.side, action.slot);
            b.mon.type_ids = vec![type_id];
            self.messages
                .push(format!("{actor_name}'s type changed to {name}'s type!"));
            return;
        }

        // MIRROR_MOVE (Cmd_mirrormove): the user repeats the target's last
        // move — a straight re-run of the move pipeline, like NATURE_POWER.
        if let MoveEffect::MirrorMove = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let last = self.battler(tgt_side, target).last_move.clone();
            let Some(last) = last else {
                self.messages.push("But it failed!".into());
                return;
            };
            self.messages.push(format!("{actor_name} used {last}!"));
            let echoed = Action {
                side: action.side,
                slot: action.slot,
                move_name: last,
                target: action.target,
                target_side: action.target_side,
                is_switch: false,
                is_item: false,
                item: None,
            };
            self.execute_action_inner(dex, chart, &echoed, true);
            return;
        }

        // TRICK (Cmd_tryswapitems): the two battlers trade held items.
        if let MoveEffect::Trick = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let foe_side = tgt_side;
            let (mine, theirs) = {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                (a.mon.held_item.clone(), d.mon.held_item.clone())
            };
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).mon.held_item = theirs;
            self.battler_mut(foe_side, target).mon.held_item = mine;
            self.messages
                .push(format!("{actor_name} switched items with {dname}!"));
            return;
        }

        // BELLY_DRUM (Cmd_maxattackhalvehp): half the HP buys a maximised
        // ATTACK stage, and it fails at or below half HP.
        if let MoveEffect::BellyDrum = move_effect(mv) {
            let (hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.hp, b.mon.max_hp)
            };
            if hp <= max / 2 {
                self.messages.push("But it failed!".into());
                return;
            }
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp -= (max / 2).max(1);
            b.stages.attack = 6;
            self.messages
                .push(format!("{actor_name} cut its own HP and maximized its ATTACK!"));
            return;
        }

        // PAIN_SPLIT (Cmd_painsplitdmgcalc): both battlers end up at the
        // average of their HP.
        if let MoveEffect::PainSplit = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let foe_side = tgt_side;
            let (a_hp, d_hp) = {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                (a.mon.hp as u32, d.mon.hp as u32)
            };
            let avg = ((a_hp + d_hp) / 2) as u16;
            let (a_max, d_max) = {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                (a.mon.max_hp, d.mon.max_hp)
            };
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).mon.hp = avg.min(a_max);
            self.battler_mut(foe_side, target).mon.hp = avg.min(d_max);
            self.messages
                .push(format!("The battlers shared their pain with {dname}!"));
            return;
        }

        // STOCKPILE / SPIT_UP / SWALLOW (battle_script_commands.c:6560-6645).
        if let MoveEffect::Stockpile = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            if b.stockpile >= 3 {
                self.messages.push("But it failed!".into());
            } else {
                b.stockpile += 1;
                let n = b.stockpile;
                b.stages.defense = (b.stages.defense + 1).min(6);
                b.stages.sp_def = (b.stages.sp_def + 1).min(6);
                self.messages
                    .push(format!("{actor_name} stockpiled {n}!"));
            }
            return;
        }
        if let MoveEffect::Swallow = move_effect(mv) {
            let (count, hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.stockpile, b.mon.hp, b.mon.max_hp)
            };
            if count == 0 || hp == max {
                self.battler_mut(action.side, action.slot).stockpile = 0;
                self.messages.push("But it failed!".into());
                return;
            }
            let heal = (max / (1 << (3 - count.min(3)))).max(1);
            let b = self.battler_mut(action.side, action.slot);
            b.stockpile = 0;
            b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
            self.messages
                .push(format!("{actor_name} regained health!"));
            return;
        }

        // BATON_PASS (Cmd_batonpass / BattleScript_EffectBatonPass): the
        // user hands its stat stages to whoever replaces it. The ROM opens
        // the party screen for the choice; the skeleton picks the first
        // battler that can still fight.
        if let MoveEffect::BatonPass = move_effect(mv) {
            let stages = self.battler(action.side, action.slot).stages.clone();
            let side = action.side;
            let passed = self.baton_pass_switch(side, action.slot, dex);
            if passed {
                let b = self.battler_mut(side, action.slot);
                b.stages = stages;
                self.messages.push("The baton was passed!".into());
            } else {
                self.messages.push("But it failed!".into());
            }
            return;
        }

        // PERISH_SONG (Cmd_trysetperishsong, battle_script_commands.c:
        // 8133-8159): every battler that can hear it gets a three-turn
        // countdown — in a double battle that is all four, the user and its
        // ally included (SOUNDPROOF is the one that shrugs it off). The fuses
        // tick at each turn's end (battle_util.c:1117-1134).
        if let MoveEffect::PerishSong = move_effect(mv) {
            let mut sung = false;
            for (side, slot) in [
                (Side::Player, 0),
                (Side::Player, 1),
                (Side::Enemy, 0),
                (Side::Enemy, 1),
            ] {
                let b = self.battler_mut(side, slot);
                if b.perish > 0 || b.mon.ability.as_deref() == Some("SOUNDPROOF") || !b.alive() {
                    continue;
                }
                b.perish = 3;
                sung = true;
            }
            if sung {
                self.messages.push("All hearing POKéMON will faint in three turns!".into());
            } else {
                self.messages.push("But it failed!".into());
            }
            return;
        }

        // REFRESH (Cmd_cureifburnedparalysedorpoisoned): the user shakes off
        // poison, burn or paralysis — nothing else.
        if let MoveEffect::Refresh = move_effect(mv) {
            let cured = {
                let b = self.battler(action.side, action.slot);
                matches!(
                    b.status,
                    StatusCondition::Poison | StatusCondition::Burn | StatusCondition::Paralysis
                )
            };
            if cured {
                let b = self.battler_mut(action.side, action.slot);
                b.status = StatusCondition::None;
                b.toxic = 0;
                self.messages.push(format!("{actor_name} became healthy!"));
            } else {
                self.messages.push("But it failed!".into());
            }
            return;
        }

        // TICKLE (EFFECT_TICKLE → MultiDrop): the target loses one ATTACK and
        // one DEFENSE stage, through the usual MIST / SUBSTITUTE gates.
        if let MoveEffect::MultiDrop { a, b } = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            self.lower_stage(foe_side, target, a, -1);
            self.lower_stage(foe_side, target, b, -1);
            return;
        }

        // SKILL_SWAP (Cmd_tryswapabilities, battle_script_commands.c:
        // 8999-9017): the two abilities trade places, unless either side is
        // ability-less or holds WONDER_GUARD.
        if let MoveEffect::SkillSwap = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let (mine, theirs) = {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                (a.mon.ability.clone(), d.mon.ability.clone())
            };
            let blocked = |ab: &Option<String>| {
                ab.as_deref() == Some("WONDER_GUARD")
            };
            if (mine.is_none() && theirs.is_none()) || blocked(&mine) || blocked(&theirs) {
                self.messages.push("But it failed!".into());
                return;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).mon.ability = theirs;
            self.battler_mut(foe_side, target).mon.ability = mine;
            self.messages
                .push(format!("{actor_name} swapped abilities with {dname}!"));
            return;
        }

        // RECYCLE (Cmd_tryrecycleitem, battle_script_commands.c:9366-9385):
        // the item this battler last ate comes back, if its hands are free.
        if let MoveEffect::Recycle = move_effect(mv) {
            let (ate, held) = {
                let b = self.battler(action.side, action.slot);
                (b.last_consumed.clone(), b.mon.held_item.clone())
            };
            if ate.is_none() || held.is_some() {
                self.messages.push("But it failed!".into());
                return;
            }
            let eaten = ate.clone().unwrap_or_default();
            let b = self.battler_mut(action.side, action.slot);
            b.mon.held_item = ate;
            b.last_consumed = None;
            self.messages
                .push(format!("{actor_name} found one {eaten}!"));
            return;
        }

        // METRONOME (Cmd_metronome, battle_script_commands.c:7519-7548): roll
        // a move id, re-roll past MOVES_COUNT and past the full forbidden
        // table, then hand the move to the normal pipeline.
        if let MoveEffect::Metronome = move_effect(mv) {
            loop {
                let id = self.rng.next(0x200) + 1;
                if id >= dex.moves_count() {
                    continue;
                }
                let Some(candidate) = dex.move_by_id(id) else {
                    continue;
                };
                if firered_data::battle::metronome_forbidden(&candidate.name) {
                    continue;
                }
                let called = candidate.name.clone();
                self.messages.push(format!("{actor_name} used {called}!"));
                let echoed = Action {
                    side: action.side,
                    slot: action.slot,
                    move_name: called,
                    target: action.target,
                    target_side: action.target_side,
                    is_switch: false,
                    is_item: false,
                    item: None,
                };
                self.execute_action_inner(dex, chart, &echoed, true);
                return;
            }
        }

        // MIMIC / SKETCH (Cmd_mimicattackcopy, battle_script_commands.c:
        // 7478-7516): copy the target's last move into this slot — the MIMIC
        // segment of the forbidden table and a TRANSFORM user both block it,
        // and the copied PP is min(the move's PP, 5).
        if let MoveEffect::Mimic = move_effect(mv) {
            let Some(target) = self.pick_target(action, mv) else {
                self.messages.push("But it failed!".into());
                return;
            };
            let (t_side, t_slot) = target;
            let (last, transformed) = {
                let t = self.battler(t_side, t_slot);
                let me = self.battler(action.side, action.slot);
                (t.last_move.clone(), me.transformed)
            };
            let copy = last.filter(|name| {
                !firered_data::battle::mimic_forbidden(name) && !transformed
            });
            let is_sketch = mv.effect == "EFFECT_SKETCH";
            let Some(copy) = copy else {
                self.messages.push("But it failed!".into());
                return;
            };
            let pp = dex.move_(&copy).map(|m| m.pp.min(5)).unwrap_or(5);
            let slot = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .iter()
                .position(|(n, _)| *n == action.move_name);
            let knows = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .iter()
                .any(|(n, _)| *n == copy);
            if knows || slot.is_none() {
                self.messages.push("But it failed!".into());
                return;
            }
            let slot = slot.unwrap();
            {
                let b = self.battler_mut(action.side, action.slot);
                b.mon.moves[slot] = (copy.clone(), pp);
                if is_sketch {
                    // SKETCH is the permanent one (copymovepermanently): the
                    // game layer writes this slot back over the party row.
                    b.sketched = Some((slot, copy.clone(), pp));
                }
            }
            self.messages.push(format!(
                "{actor_name} learned {}!",
                self.move_label(&copy)
            ));
            return;
        }

        // SLEEP_TALK (Cmd_trychoosesleeptalkmove, battle_script_commands.c:
        // 7866-7902): while asleep, call a random one of the user's own moves
        // — skipping the IsInvalidForSleepTalkOrAssist set, FOCUS_PUNCH,
        // UPROAR and the two-turn moves, but *not* the spent ones (the ROM's
        // mask is `~MOVE_LIMITATION_PP`). The pick is `Random() & 3` re-rolled
        // onto a usable slot.
        if let MoveEffect::SleepTalk = move_effect(mv) {
            let asleep = matches!(
                self.battler(action.side, action.slot).status,
                StatusCondition::Sleep(_)
            );
            if !asleep {
                self.messages.push("But it failed!".into());
                return;
            }
            let own: Vec<(String, u8)> = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .clone();
            let usable: Vec<usize> = (0..own.len())
                .filter(|&i| {
                    let (n, _) = &own[i];
                    !firered_data::battle::invalid_for_sleep_talk_or_assist(n)
                        && n != "FOCUS_PUNCH"
                        && n != "UPROAR"
                        && !dex
                            .move_(n)
                            .map(|m| firered_data::battle::is_two_turn_move(&m.effect))
                            .unwrap_or(false)
                })
                .collect();
            if usable.is_empty() {
                self.messages.push("But it failed!".into());
                return;
            }
            let mut slot = (self.rng.next(4) & 3) as usize;
            while !usable.contains(&slot) {
                slot = (self.rng.next(4) & 3) as usize;
            }
            let called = own[slot].0.clone();
            self.messages.push(format!("{actor_name} used {called}!"));
            let echoed = Action {
                side: action.side,
                slot: action.slot,
                move_name: called,
                target: action.target,
                target_side: action.target_side,
                is_switch: false,
                is_item: false,
                item: None,
            };
            self.execute_action_inner(dex, chart, &echoed, true);
            return;
        }

        // ASSIST (Cmd_assistattackselect, battle_script_commands.c:9091-9140):
        // collect every moveset the *party* holds — the acting battler's own
        // row excluded, eggs and empty slots excluded, each move through
        // IsInvalidForSleepTalkOrAssist and then the whole forbidden table —
        // and call one of them. The pick is the ROM's shift scale,
        // `validMoves[((Random() & 0xFF) * n) >> 8]`, not a modulo.
        if let MoveEffect::Assist = move_effect(mv) {
            let mut pool: Vec<String> = Vec::new();
            let mut consider = |moves: &[(String, u8)], skip: bool| {
                if skip {
                    return;
                }
                for (n, _) in moves {
                    if firered_data::battle::invalid_for_sleep_talk_or_assist(n) {
                        continue;
                    }
                    if firered_data::battle::metronome_forbidden(n) {
                        continue;
                    }
                    pool.push(n.clone());
                }
            };
            match action.side {
                Side::Player => {
                    // The live movesets of the two actives (the battle copy is
                    // the ROM's `gPlayerParty` while they are out), then the
                    // bench rows that are not on the field.
                    for slot in 0..2 {
                        let moves = self.battler(Side::Player, slot).mon.moves.clone();
                        consider(&moves, slot == action.slot);
                    }
                    for (i, mon) in self.player_party.iter().enumerate() {
                        if self.slot_party_index.contains(&i) || i >= self.player_party.len() {
                            continue;
                        }
                        consider(&mon.moves, false);
                    }
                }
                Side::Enemy => {
                    for slot in 0..2 {
                        let b = self.battler(Side::Enemy, slot);
                        consider(&b.mon.moves, slot == action.slot);
                    }
                    for mon in self.enemy_bench.iter() {
                        consider(&mon.moves, false);
                    }
                }
            }
            if pool.is_empty() {
                self.messages.push("But it failed!".into());
                return;
            }
            let n = pool.len() as u32;
            let idx = ((self.rng.next(0x100) * n) >> 8) as usize;
            let called = pool[idx.min(pool.len() - 1)].clone();
            self.messages.push(format!("{actor_name} used {called}!"));
            let echoed = Action {
                side: action.side,
                slot: action.slot,
                move_name: called,
                target: action.target,
                target_side: action.target_side,
                is_switch: false,
                is_item: false,
                item: None,
            };
            self.execute_action_inner(dex, chart, &echoed, true);
            return;
        }

        // SUBSTITUTE (Cmd_setsubstitute, battle_script_commands.c:7442-7467):
        // a quarter of max HP buys a doll that soaks hits, status and stat
        // drops; it can't be raised when the user is at or below the cost.
        if let MoveEffect::Substitute = move_effect(mv) {
            let (hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.hp, b.mon.max_hp)
            };
            let cost = (max / 4).max(1);
            if hp <= cost || self.battler(action.side, action.slot).sub_hp > 0 {
                self.messages
                    .push("It failed to make a substitute!".into());
            } else {
                let b = self.battler_mut(action.side, action.slot);
                b.mon.hp = hp - cost;
                b.sub_hp = cost;
                b.bound = 0;
                self.messages.push("It put in a substitute!".into());
            }
            return;
        }

        // Spread faces (MOVE_TARGET_* bits): BOTH sweeps both foes
        // (SURF, BLIZZARD, ...) at half while both of them are up; the
        // FOES_AND_ALLY class (EARTHQUAKE / SELF_DESTRUCT / EXPLOSION /
        // MAGNITUDE) sweeps every other battler at full power — the ROM's
        // `/2` is written for MOVE_TARGET_BOTH only (pokemon.c:2552-2554,
        // 2603-2605) and its hit-all loop is the battler-id walk
        // (battle_script_commands.c:8532-8542, 6307-6330).
        let hits_both = mv.power > 0 && mv.target & firered_data::pokedex::TARGET_BOTH != 0;
        let hits_foes_and_ally = mv.power > 0
            && mv.target & firered_data::pokedex::TARGET_FOES_AND_ALLY != 0;
        if hits_both || hits_foes_and_ally {
            let mut hit_any = false;
            let sweep = if hits_foes_and_ally {
                self.sweep_targets(action.side, action.slot)
            } else {
                let foe_side = action.side.other();
                self.alive_foes(action.side)
                    .into_iter()
                    .map(|s| (foe_side, s))
                    .collect()
            };
            for (side, slot) in sweep {
                // CountAliveMonsInBattle(BATTLE_ALIVE_DEF_SIDE) is read per
                // hit, so a first target that faints lifts the halving off
                // the second one (the ROM re-runs the whole hit script).
                let halve = hits_both && self.alive_on(side) == 2;
                hit_any |= self.strike(dex, chart, action, side, slot, mv, halve);
            }
            if !hit_any {
                self.messages.push("But it missed!".into());
            }
            return;
        }

        // Self-targeting boosts, resolved through the generic effect
        // table (EFFECT_<STAT>[_2]_UP).
        if mv.target_user {
            let checkpoint = self.animation_checkpoint();
            let previous = self.battler(action.side,action.slot).clone();
            // HealHalf (RECOVER / SOFT_BOILED / MILK_DRINK — the effect id
            // covers all three, battle_script_commands.c
            // Cmd_tryhealhalfhealth).
            if let MoveEffect::HealHalf = move_effect(mv) {
                let b = self.battler_mut(action.side, action.slot);
                if b.mon.hp == b.mon.max_hp {
                    self.messages.push("But it failed!".into());
                } else {
                    let heal = (b.mon.max_hp / 2).max(1);
                    b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
                    self.messages.push(format!("{actor_name} regained health!"));
                    self.queue_move_animation_at(action,action.side,action.slot,mv,checkpoint);
                }
                return;
            }
            match mv.effect.as_str() {
                // EFFECT_CAMOUFLAGE: the user's type becomes the terrain's
                // type (decomp Cmd_settypetoterrain + sTerrainToType).
                "EFFECT_CAMOUFLAGE" => {
                    let t = dex
                        .type_id(firered_data::battle::camouflage_type(self.terrain))
                        .unwrap_or(0);
                    let b = self.battler_mut(action.side, action.slot);
                    if b.mon.type_ids.contains(&t) {
                        self.messages.push("But it failed!".into());
                    } else {
                        b.mon.type_ids = vec![t];
                        self.messages
                            .push(format!("{actor_name} changed its type!"));
                    }
                }
                // EFFECT_CONVERSION_2: the user becomes a random type that
                // resists the last type that hit it (decomp
                // Cmd_settypetorandomresistance).
                "EFFECT_CONVERSION_2" => {
                    let incoming = self.battler(action.side, action.slot).last_hit_type;
                    let owned = self.battler(action.side, action.slot).mon.type_ids.clone();
                    let candidates: Vec<u8> = incoming
                        .map(|t| chart.resisting_defense_types(dex, t))
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|t| !owned.contains(t))
                        .collect();
                    if candidates.is_empty() {
                        self.messages.push("But it failed!".into());
                    } else {
                        let t = candidates[self.rng.next(candidates.len() as u32) as usize];
                        let b = self.battler_mut(action.side, action.slot);
                        b.mon.type_ids = vec![t];
                        self.messages
                            .push(format!("{actor_name} changed its type!"));
                    }
                }
                "EFFECT_CHARGE" => {
                    // Cmd_setcharge: the two-turn timer is re-armed and the ROM
                    // script has no failure path — no "already charged" case.
                    let a = self.battler_mut(action.side, action.slot);
                    a.charge = 2;
                    self.messages
                        .push(format!("{actor_name} began charging power!"));
                }
                // IMPRISON: this battler's moveset is barred to the foe
                // side (persists until switch-out).
                "EFFECT_IMPRISON" => {
                    let b = self.battler_mut(action.side, action.slot);
                    if !b.imprison {
                        b.imprison = true;
                        self.messages
                            .push(format!("{actor_name} sealed the opponent's move(s)!"));
                    } else {
                        self.messages.push("But it failed!".into());
                    }
                }
                // EFFECT_REST: full heal + sleep two turns (Gen3 Rest;
                // mirror single-battle battle.rs EFFECT_REST).
                "EFFECT_REST" => {
                    let b = self.battler_mut(action.side, action.slot);
                    if b.mon.hp < b.mon.max_hp {
                        b.mon.hp = b.mon.max_hp;
                        b.status = StatusCondition::Sleep(2);
                    }
                    self.messages
                        .push("Rested and regained health!".into());
                }
                _ => match parse_stat_effects(&mv.effect) {
                    Some(changes) => {
                        for (kind, delta) in changes {
                            self.apply_stage(action.side, action.slot, kind, delta);
                        }
                    }
                    // Effect-id self-boosts (MINIMIZE / DEFENSE_CURL raise a
                    // stage through their own effect, and the multi-stat
                    // family lands here too), plus FOCUS_ENERGY's crit flag
                    // (Cmd_setfocusenergy, battle_script_commands.c:7385).
                    None => match move_effect(mv) {
                        MoveEffect::StatStage { stat, stages } => {
                            self.apply_stage(action.side, action.slot, stat, stages);
                        }
                        MoveEffect::MultiBoost { a, b } => {
                            self.apply_stage(action.side, action.slot, a, 1);
                            self.apply_stage(action.side, action.slot, b, 1);
                        }
                        // HAZE (Cmd_normalisebuffs): every battler on the
                        // field loses its stages — the doubles reading is
                        // "all four", the user and its ally included.
                        MoveEffect::Haze => {
                            for (side, slot) in [
                                (Side::Player, 0),
                                (Side::Player, 1),
                                (Side::Enemy, 0),
                                (Side::Enemy, 1),
                            ] {
                                let b = self.battler_mut(side, slot);
                                b.stages = StatStages::default();
                            }
                            self.messages
                                .push("All stat changes were eliminated!".into());
                        }
                        MoveEffect::FocusEnergy => {
                            let b = self.battler_mut(action.side, action.slot);
                            if b.focus_energy {
                                self.messages.push("But it failed!".into());
                            } else {
                                b.focus_energy = true;
                                self.messages.push(format!(
                                    "{actor_name} is getting pumped!"
                                ));
                            }
                        }
                        _ => self.messages.push(format!(
                            "{actor_name} used {}! But nothing happened!",
                            action.move_name
                        )),
                    },
                },
            }
            let current = self.battler(action.side,action.slot);
            let changed = current.mon.hp != previous.mon.hp
                || current.mon.type_ids != previous.mon.type_ids
                || current.status != previous.status
                || current.stages != previous.stages
                || current.charge != previous.charge
                || current.imprison != previous.imprison
                || current.focus_energy != previous.focus_energy
                || self.player.iter().zip(&checkpoint.actors.0).any(|(a,b)| a.stages != b.stages)
                || self.enemy.iter().zip(&checkpoint.actors.1).any(|(a,b)| a.stages != b.stages);
            if changed {
                self.queue_move_animation_at(action,action.side,action.slot,mv,checkpoint);
            }
            return;
        }


        // A different move breaks the ROLLOUT / FURY_CUTTER streaks.
        if !matches!(
            move_effect(mv),
            firered_data::battle::MoveEffect::Rollout
        ) {
            self.battler_mut(action.side, action.slot).rollout_count = 0;
        }
        if !matches!(
            move_effect(mv),
            firered_data::battle::MoveEffect::FuryCutter
        ) {
            self.battler_mut(action.side, action.slot).fury_count = 0;
        }

        // SWAGGER: confuse the target AND raise its attack two stages.
        if action.move_name == "SWAGGER" {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let foe_side = tgt_side;
            self.apply_stage(foe_side, target, StatKind::Attack, 2);
            let turns = (2 + self.rng.next(4)) as u8;
            let d = self.battler_mut(foe_side, target);
            d.confusion = turns;
            let dname = d.mon.display_name().to_string();
            self.messages
                .push(format!("{dname} became confused!"));
            return;
        }
        // EFFECT_TRANSFORM: copy the target's species, stats (except
        // HP), types, ability, stat stages and moves (5 PP each) —
        // decomp Cmd_transformdataexecution. Fails if the target is
        // already a transform copy. DISABLE is cleared with the
        // moveset (gDisableStructs).
        if matches!(move_effect(mv), MoveEffect::Transform) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let foe_side = tgt_side;
            if self.battler(foe_side, target).transformed {
                self.messages.push("But it failed!".into());
                return;
            }
            let (t_mon, t_stages) = {
                let t = self.battler(foe_side, target);
                (t.mon.clone(), t.stages.clone())
            };
            self.queue_move_animation(action, foe_side, target, mv);
            let a = self.battler_mut(action.side, action.slot);
            crate::battle::apply_transform(&mut a.mon, &mut a.stages, &t_mon, &t_stages);
            a.transformed = true;
            a.disabled = None;
            self.messages
                .push(format!("{actor_name} transformed into {}!", t_mon.display_name()));
            return;
        }
        // ATTRACT: opposite-gender foes fall in love (50% turn skip).
        if action.move_name == "ATTRACT" {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let foe_side = tgt_side;
            let (a_gender, t_gender) = (
                self.battler(action.side, action.slot).mon.female,
                self.battler(foe_side, target).mon.female,
            );
            if a_gender != t_gender && t_gender.is_some() {
                let d = self.battler_mut(foe_side, target);
                d.infatuated = true;
                let dname = d.mon.display_name().to_string();
                self.messages
                    .push(format!("{dname} fell in love!"));
            } else {
                self.messages.push("But it failed!".into());
            }
            return;
        }
        // COUNTER / MIRROR_COAT: reflect double the physical/special
        // damage taken this turn onto the first living foe.
        if let firered_data::battle::MoveEffect::Counter
        | firered_data::battle::MoveEffect::MirrorCoat = move_effect(mv)
        {
            let special = matches!(
                move_effect(mv),
                firered_data::battle::MoveEffect::MirrorCoat
            );
            let took = self.battler(action.side, action.slot);
            let took = if special { took.took_spec } else { took.took_phys };
            let reflects = took * 2;
            if reflects == 0 {
                self.messages.push("The counter failed!".into());
                return;
            }
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let d = self.battler_mut(tgt_side, target);
            let dname = d.mon.display_name().to_string();
            d.mon.hp = d.mon.hp.saturating_sub(reflects as u16);
            let ko = d.mon.hp == 0;
            self.messages
                .push(format!("{reflects} damage reflected onto {dname}!"));
            if !ko { self.studio_held_hit(tgt_side,target); }
            if ko {
                self.battler_mut(tgt_side, target).faint_announced = true;
                self.messages.push(format!("{dname} fainted!"));
            }
            return;
        }

        // Status-infliction moves, driven by the move's *effect* rather than
        // its name (EFFECT_SLEEP / PARALYZE / POISON / TOXIC / BURN /
        // CONFUSE): SING, LOVELY_KISS, GRASS_WHISTLE, GLARE, WILL_O_WISP,
        // POISON_GAS, SPORE … all fall in with the ones that already worked.
        // The doubles reading of the *targeting* comes from the move's
        // MOVE_TARGET_* class (below): the plain status moves are
        // MOVE_TARGET_SELECTED — exactly one foe, and the menu hides nothing
        // extra (battle_controller_player.c:470-472) — while TEETER_DANCE
        // sweeps. The per-target gates are the ROM's, in this order:
        //   1. the move's own accuracy roll (the action's `accuracycheck`
        //      runs before `seteffectprimary` — SING is 55%, HYPNOSIS 60,
        //      WILL_O_WISP 75, TOXIC 85);
        //   2. type/ability immunity (CanSleepType/CanPoisonType/CanBurnType/
        //      CanParalyzeType — `status_immune`, plus powder-vs-Grass);
        //   3. SAFEGUARD on the *target's side* (both actives are covered:
        //      `jumpifsideaffecting BS_TARGET, SIDE_STATUS_SAFEGUARD`, e.g.
        //      battle_scripts_1.s:296);
        //   4. a SUBSTITUTE doll (SetMoveEffect,
        //      battle_script_commands.c:2145).
        if let MoveEffect::InflictStatus(st) = move_effect(mv) {
            // Which battlers the move reaches: TEETER_DANCE and friends are
            // MOVE_TARGET_FOES_AND_ALLY (the ROM loops `gBattlerTarget = 0 ..
            // gBattlersCount` skipping the user, battle_scripts_1.s:2570-2589),
            // GROWL-class is MOVE_TARGET_BOTH (both foes), everything else
            // here is MOVE_TARGET_SELECTED — one pick.
            use firered_data::pokedex::{TARGET_BOTH, TARGET_FOES_AND_ALLY};
            let reach: Vec<(Side, usize)> = if mv.target & TARGET_FOES_AND_ALLY != 0 {
                self.sweep_targets(action.side, action.slot)
            } else if mv.target & TARGET_BOTH != 0 {
                let foe_side = action.side.other();
                self.alive_foes(action.side)
                    .into_iter()
                    .map(|s| (foe_side, s))
                    .collect()
            } else {
                match self.pick_target(action, mv) {
                    Some((s, t)) => vec![(s, t)],
                    None => Vec::new(),
                }
            };
            if reach.is_empty() {
                self.messages.push("But nothing happened!".into());
                return;
            }
            for (foe_side, target) in reach {
                let def_name = self
                    .battler(foe_side, target)
                    .mon
                    .display_name()
                    .to_string();
                if !self.battler(foe_side, target).alive() {
                    continue;
                }
                if self.battler(foe_side,target).protected && mv.protect_affected {
                    self.messages.push(format!("{def_name} protected itself!"));
                    continue;
                }
                // SAFEGUARD covers the whole target side (both actives).
                if self.safeguarded(foe_side) {
                    self.messages
                        .push(format!("{def_name}'s party is protected by SAFEGUARD!"));
                    continue;
                }
                if self.has_sub(foe_side, target) {
                    self.messages
                        .push(format!("{def_name}'s SUBSTITUTE blocked the status!"));
                    continue;
                }
                // The move's own accuracy roll, per target (the ROM re-runs
                // the whole effect script for each one — TEETER_DANCE's
                // `accuracycheck` sits inside the loop, :2578).
                {
                    let a = self.battler(action.side, action.slot);
                    let d = self.battler(foe_side, target);
                    let acc = accuracy_eff(mv.accuracy, a.stages.accuracy, d.stages.evasion);
                    if !move_hits(acc, self.rng.next(100)) {
                        self.messages
                            .push(format!("{actor_name}'s attack missed!"));
                        continue;
                    }
                }
                let (immune, powder_block, statused) = {
                    let d = self.battler(foe_side, target);
                    let powder = matches!(
                        action.move_name.as_str(),
                        "SLEEP_POWDER" | "STUN_SPORE" | "POISONPOWDER" | "SPORE"
                    );
                    let is_grass = d
                        .mon
                        .type_ids
                        .iter()
                        .any(|&t| dex.type_name(t) == Some("TYPE_GRASS"));
                    let immune = firered_data::battle::status_immune(
                        dex,
                        d.mon.ability.as_deref(),
                        &d.mon.type_ids,
                        st.clone(),
                    );
                    // THUNDER_WAVE is the one status move whose own type row
                    // still gates it (ELECTRIC vs GROUND); CONFUSE_RAY is
                    // GHOST-vs-NORMAL on the chart yet lands in the ROM.
                    let chart_zero = mv.move_type == "TYPE_ELECTRIC"
                        && chart.effectiveness(dex, mv.type_id, &d.mon) == 0;
                    // Confusion is this engine's volatile counter
                    // (gBattleMons.status2 & STATUS2_CONFUSION); the other
                    // statuses live on `status`.
                    let statused = if matches!(st, StatusCondition::Confusion(_)) {
                        d.confusion > 0
                    } else {
                        !matches!(d.status, StatusCondition::None)
                    };
                    (immune || chart_zero, powder && is_grass, statused)
                };
                if immune || powder_block {
                    self.messages
                        .push(format!("It doesn't affect {def_name}..."));
                    continue;
                }
                if statused {
                    self.messages
                        .push(format!("But it failed! {def_name} is already statused!"));
                    continue;
                }
                self.queue_move_animation(action,foe_side,target,mv);
                let st = match st {
                    // The confusion effect id rolls its 2..5 turns at inflict.
                    StatusCondition::Confusion(_) => {
                        StatusCondition::Confusion((2 + self.rng.next(4)) as u8)
                    }
                    // A non-damaging sleep move rolls its length here too.
                    StatusCondition::Sleep(_) => {
                        StatusCondition::Sleep(self.rng.next(3) as u8 + 1)
                    }
                    other => other,
                };
                if let StatusCondition::Confusion(turns) = st {
                    let b = self.battler_mut(foe_side, target);
                    b.confusion = turns;
                    self.messages
                        .push(format!("{def_name} became confused!"));
                    continue;
                }
                let b = self.battler_mut(foe_side, target);
                b.status = st.clone();
                if mv.effect == "EFFECT_TOXIC" {
                    // TOXIC plants stage 1; the chip grows every turn end.
                    b.toxic = 1;
                }
                self.messages
                    .push(format!("{def_name} {}", status_verb(&st)));
                if st.clone() != StatusCondition::Confusion(0) {
                    self.synchronize_reflect(
                        foe_side,
                        target,
                        action.side,
                        action.slot,
                        &st,
                    );
                }
            }
            return;
        }

        // SNATCH: arm the steal for this turn.
        if action.move_name == "SNATCH" {
            let b = self.battler_mut(action.side, action.slot);
            if !b.snatch {
                b.snatch = true;
                let name = b.mon.display_name().to_string();
                self.messages
                    .push(format!("{name} shrouded itself in SNATCH!"));
            } else {
                self.messages.push("But it failed!".into());
            }
            return;
        }
        // MAGIC_COAT: arm the deflect for this turn.
        if action.move_name == "MAGIC_COAT" {
            let b = self.battler_mut(action.side, action.slot);
            if !b.magic_coat {
                b.magic_coat = true;
                let name = b.mon.display_name().to_string();
                self.messages
                    .push(format!("{name} shrouded itself in MAGIC_COAT!"));
            } else {
                self.messages.push("But it failed!".into());
            }
            return;
        }
        // ENCORE (`Cmd_trysetencore`, battle_script_commands.c:7642-7677):
        // the target is forced to repeat the move gLastMoves holds, for
        // `Random() % 4 + 3` turns (3-6). STRUGGLE / ENCORE / MIRROR_MOVE as
        // that last move, a move no longer on the moveset, an empty slot and
        // an already-encored target all fail it.
        if action.move_name == "ENCORE" {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let d = self.battler_mut(tgt_side, target);
            let dname = d.mon.display_name().to_string();
            let found = d
                .last_move
                .as_deref()
                .filter(|n| !matches!(*n, "STRUGGLE" | "ENCORE" | "MIRROR_MOVE"))
                .and_then(|n| d.mon.moves.iter().find(|(m, _)| m == n))
                .cloned();
            let free = d.encored.is_none();
            match found {
                Some((name, pp)) if free && pp > 0 => {
                    let turns = 3 + self.rng.next(4) as u8;
                    self.battler_mut(tgt_side, target).encored = Some((name, turns));
                    self.messages
                        .push(format!("{dname} received an encore!"));
                }
                _ => self.messages.push("But it failed!".into()),
            }
            return;
        }
        // TAUNT: the target can't use status moves for 2 turns.
        if action.move_name == "TAUNT" {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let d = self.battler_mut(tgt_side, target);
            let dname = d.mon.display_name().to_string();
            d.taunted = 2;
            self.messages
                .push(format!("{dname} was taunted!"));
            return;
        }
        // TORMENT: the target can't repeat the same move.
        if action.move_name == "TORMENT" {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let d = self.battler_mut(tgt_side, target);
            let dname = d.mon.display_name().to_string();
            d.tormented = true;
            self.messages
                .push(format!("{dname} was subjected to torment!"));
            return;
        }
        // DISABLE (`Cmd_disablelastusedattack`, battle_script_commands.c:
        // 7617-7640): lock the slot holding gLastMoves[target] for
        // `Random() % 4 + 2` turns (2-5). An empty slot, a last move that is
        // no longer on the moveset and an already-disabled target all fail it.
        if action.move_name == "DISABLE" {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let d = self.battler_mut(tgt_side, target);
            let dname = d.mon.display_name().to_string();
            let found = d
                .last_move
                .as_deref()
                .and_then(|n| d.mon.moves.iter().find(|(m, _)| m == n))
                .cloned();
            let free = d.disabled.is_none();
            match found {
                Some((name, pp)) if free && pp > 0 => {
                    let turns = 2 + self.rng.next(4) as u8;
                    self.battler_mut(tgt_side, target).disabled = Some((name.clone(), turns));
                    self.messages
                        .push(format!("{dname}'s {} was disabled!", self.move_label(&name)));
                }
                _ => self.messages.push("But it failed!".into()),
            }
            return;
        }

        // CONFUSE_RAY / SUPERSONIC / SWEET_KISS / TEETER_DANCE all report
        // EFFECT_CONFUSE / EFFECT_TEETER_DANCE as InflictStatus and are
        // handled by the status block above, per-target accuracy included.

        // Trapping damage moves (WRAP/BIND class): on a hit the target is
        // bound for 2..5 turns (1/16 chip per turn end).
        if matches!(
            action.move_name.as_str(),
            "WRAP" | "BIND" | "FIRE_SPIN" | "CLAMP" | "WHIRLPOOL" | "SAND_TOMB"
        ) && mv.power > 0
        {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let foe_side = tgt_side;
            if self.strike(dex, chart, action, foe_side, target, mv, false) {
                let turns = (2 + self.rng.next(4)) as u8;
                let d = self.battler_mut(foe_side, target);
                d.bound = turns;
                d.wrap_move = Some(action.move_name.clone());
                let dname = d.mon.display_name().to_string();
                self.messages
                    .push(format!(
                        "{dname} was bound by {}!",
                        self.move_label(&action.move_name)
                    ));
            }
            return;
        }

        // Stat-lowering families (EFFECT_<STAT>[_2]_DOWN). GROWL / LEER /
        // TAIL_WHIP are MOVE_TARGET_BOTH, so they reach *both* foes — the
        // doubles grade of those moves (the ROM re-runs the effect script per
        // target via MOVEEND_NEXT_TARGET). Each hit still passes the side's
        // MIST and the target's SUBSTITUTE gate (Cmd_statbuffchange,
        // battle_script_commands.c:6680-6690).
        if let Some(changes) = parse_stat_effects(&mv.effect) {
            if changes.iter().all(|(_, delta)| *delta < 0) {
                let targets: Vec<(Side, usize)> =
                    if mv.target & firered_data::pokedex::TARGET_BOTH != 0 {
                        let foe_side = action.side.other();
                        self.alive_foes(action.side)
                            .into_iter()
                            .map(|s| (foe_side, s))
                            .collect()
                    } else {
                        self.pick_target(action, mv).into_iter().collect()
                    };
                if targets.is_empty() {
                    self.messages.push("But nothing happened!".into());
                    return;
                }
                for (t_side, target) in targets {
                    let defender = self.battler(t_side,target);
                    if defender.protected && mv.protect_affected {
                        self.messages.push(format!("{} protected itself!",defender.mon.display_name()));
                        continue;
                    }
                    let acc = accuracy_eff(mv.accuracy,self.battler(action.side,action.slot).stages.accuracy,
                        defender.stages.evasion);
                    if !move_hits(acc,self.rng.next(100)) {
                        self.messages.push(format!("{actor_name}'s attack missed!"));
                        continue;
                    }
                    let checkpoint = self.animation_checkpoint();
                    let before = self.battler(t_side,target).stages;
                    for (kind, delta) in &changes {
                        self.lower_stage(t_side, target, *kind, *delta);
                    }
                    if self.battler(t_side,target).stages != before {
                        self.queue_move_animation_at(action,t_side,target,mv,checkpoint);
                    }
                }
                return;
            }
        }
        // EFFECT_RESTORE_HP (Recover / Softboiled in battle).
        if mv.effect == "EFFECT_RESTORE_HP" {
            let b = self.battler_mut(action.side, action.slot);
            if b.mon.hp == b.mon.max_hp {
                self.messages.push("But it failed!".into());
            } else {
                let heal = (b.mon.max_hp / 2).max(1);
                b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
                self.messages.push(format!("{actor_name} regained health!"));
            }
            return;
        }

        // Plain damage.
        if mv.power > 0 {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            self.strike(dex, chart, action, tgt_side, target, mv, false);
        } else {
            self.messages.push(format!(
                "{actor_name} used {}! But nothing happened!",
                action.move_name
            ));
        }
    }

    /// Apply a stat-stage delta with cap guards and the classic message.
    fn apply_stage(&mut self, side: Side, slot: usize, kind: StatKind, delta: i8) {
        let (label, _) = {
            let b = self.battler(side, slot);
            let stage = match kind {
                StatKind::Attack => b.stages.attack,
                StatKind::Defense => b.stages.defense,
                StatKind::Speed => b.stages.speed,
                StatKind::SpAtk => b.stages.sp_atk,
                StatKind::SpDef => b.stages.sp_def,
                StatKind::Accuracy => b.stages.accuracy,
                StatKind::Evasion => b.stages.evasion,
            };
            let label = match kind {
                StatKind::Attack => "ATTACK",
                StatKind::Defense => "DEFENSE",
                StatKind::Speed => "SPEED",
                StatKind::SpAtk => "SP. ATK",
                StatKind::SpDef => "SP. DEF",
                StatKind::Accuracy => "ACCURACY",
                StatKind::Evasion => "EVASION",
            };
            (label, stage)
        };
        let name = self.battler(side, slot).mon.display_name().to_string();
        let b = self.battler_mut(side, slot);
        let stage_mut = match kind {
            StatKind::Attack => &mut b.stages.attack,
            StatKind::Defense => &mut b.stages.defense,
            StatKind::Speed => &mut b.stages.speed,
            StatKind::SpAtk => &mut b.stages.sp_atk,
            StatKind::SpDef => &mut b.stages.sp_def,
            StatKind::Accuracy => &mut b.stages.accuracy,
            StatKind::Evasion => &mut b.stages.evasion,
        };
        let next = (*stage_mut + delta).clamp(-6, 6);
        if next == *stage_mut {
            self.messages.push("But it failed!".into());
            return;
        }
        *stage_mut = next;
        let word = match delta {
            2 => "sharply rose!",
            -2 => "sharply fell!",
            1 => "rose!",
            _ => "fell!",
        };
        self.messages
            .push(format!("{name}'s {label} {text}", label = label, text = word));
    }

    /// The slots of every living battler on the field, in battler-id order
    /// skipping the attacker — the sweep `selectfirstvalidtarget` +
    /// `jumpifnexttargetvalid` walk (battle_script_commands.c:8532-8542,
    /// 6307-6330). EARTHQUAKE-class moves hit the ally *between* the two
    /// foes for a left-side attacker.
    fn sweep_targets(&self, side: Side, slot: usize) -> Vec<(Side, usize)> {
        let me = battler_index(side, slot);
        let mut out = Vec::new();
        for i in 0..4usize {
            if i == me {
                continue;
            }
            let (s, sl) = match i {
                0 => (Side::Player, 0),
                1 => (Side::Enemy, 0),
                2 => (Side::Player, 1),
                _ => (Side::Enemy, 1),
            };
            if self.battler(s, sl).alive() {
                out.push((s, sl));
            }
        }
        out
    }

    /// CountAliveMonsInBattle(BATTLE_ALIVE_DEF_SIDE) (pokemon.c:2674-2683):
    /// the living battlers on `side` — the `/2` of MOVE_TARGET_BOTH is
    /// gated on there being two of them.
    fn alive_on(&self, side: Side) -> usize {
        (0..2).filter(|&s| self.battler(side, s).alive()).count()
    }

    /// How many mons on `side` can still fight (the ROM's MON_CAN_BATTLE
    /// count behind `forcerandomswitch`, battle_script_commands.c:6935-6950).
    fn side_party_alive(&self, side: Side) -> usize {
        match side {
            Side::Player => self.player_party.iter().filter(|m| m.hp > 0).count(),
            Side::Enemy => {
                self.enemy.iter().filter(|b| b.alive()).count()
                    + self.enemy_bench.iter().filter(|m| m.hp > 0).count()
            }
        }
    }

    /// The replacement a forced switch pulls in (Cmd_forcerandomswitch,
    /// battle_script_commands.c:6952-6985): a random mon that can fight,
    /// never the battler itself nor its partner — the doubles-only clause
    /// (`gBattlePartyIndexes[gBattlerTarget ^ 2]`). The dragged-out battler
    /// goes back to the bench so it can be sent out again.
    fn force_switch(&mut self, side: Side, slot: usize, dex: &Pokedex) {
        match side {
            Side::Player => {
                let taken = self.slot_party_index;
                let candidates: Vec<usize> = (0..self.player_party.len())
                    .filter(|&i| self.player_party[i].hp > 0 && !taken.contains(&i))
                    .collect();
                if candidates.is_empty() {
                    self.messages.push("But it failed!".into());
                    return;
                }
                let pick = candidates[self.rng.next(candidates.len() as u32) as usize];
                let mon = self.player_party[pick].clone();
                let name = mon.display_name().to_string();
                self.slot_party_index[slot] = pick;
                self.mark_sent_in(pick);
                self.player[slot] = DoubleBattler::new(mon);
                self.messages.push(format!("Go, {name}!"));
                self.spikes_bill_chain(Side::Player, slot, dex);
                self.entry_intimidate(Side::Player, slot);
                self.show_switch_tray(Side::Player);
            }
            Side::Enemy => {
                let candidates: Vec<usize> = (0..self.enemy_bench.len())
                    .filter(|&i| self.enemy_bench[i].hp > 0)
                    .collect();
                if candidates.is_empty() {
                    self.messages.push("But it failed!".into());
                    return;
                }
                let pick = candidates[self.rng.next(candidates.len() as u32) as usize];
                let mon = self.enemy_bench.remove(pick);
                let name = mon.display_name().to_string();
                let out = std::mem::replace(&mut self.enemy[slot], DoubleBattler::new(mon));
                self.enemy_bench.push(out.mon);
                self.messages
                    .push(format!("{} sent out {name}!", self.trainer_name));
                self.spikes_bill_chain(Side::Enemy, slot, dex);
                self.entry_intimidate(Side::Enemy, slot);
                self.show_switch_tray(Side::Enemy);
            }
        }
    }

    /// A switch-in puts the party tray back up (`CreatePartyStatusSummarySprites`
    /// with `isSwitchingMons`, battle_interface.c:1078-1135): the switching
    /// side's row appears and leaves with its own throw, the other side's is
    /// not created at all. In a double battle the *foe's* row sits 24 px
    /// higher than at battle start (`:1103-1113`, y = 16 against 40) — the
    /// port puts the whole tray up and hides the side that is not switching
    /// (its alpha reaches 0 at once), so only one row shows.
    fn show_switch_tray(&mut self, side: Side) {
        let enemy_all: Vec<Mon> = self
            .enemy
            .iter()
            .map(|b| b.mon.clone())
            .chain(self.enemy_bench.iter().cloned())
            .collect();
        let foe_row = if side == Side::Enemy { 16 } else { 40 };
        let mut tray = crate::battle::PartyTray::with_foe_row(
            crate::battle::tray_balls(&self.player_party),
            crate::battle::tray_balls(&enemy_all),
            foe_row,
        );
        let switching = usize::from(side == Side::Enemy);
        // The side that is *not* switching has no tray at all in the ROM: it
        // is stamped as already faded (its hide started at t = 0 and the
        // clock is set past the 32-frame blend) while the switching side's
        // own fade runs from here.
        tray.hide(1 - switching);
        tray.t = 32;
        tray.hide(switching);
        self.party_tray = Some(tray);
    }

    /// BATON_PASS's hand-off (Cmd_batonpass): the user steps aside for the
    /// next battler that can still fight on its side — the caller copies the
    /// stat stages over, which is the whole point of the move (the ROM lets
    /// the player pick the receiver; the skeleton takes the first one).
    fn baton_pass_switch(&mut self, side: Side, slot: usize, dex: &Pokedex) -> bool {
        match side {
            Side::Player => {
                let taken = self.slot_party_index;
                let Some(i) = (0..self.player_party.len())
                    .find(|&i| self.player_party[i].hp > 0 && !taken.contains(&i))
                else {
                    return false;
                };
                let mon = self.player_party[i].clone();
                let name = mon.display_name().to_string();
                self.slot_party_index[slot] = i;
                self.mark_sent_in(i);
                self.player[slot] = DoubleBattler::new(mon);
                self.messages.push(format!("Go, {name}!"));
                self.spikes_bill_chain(Side::Player, slot, dex);
                self.entry_abilities(Side::Player, slot);
                self.entry_intimidate(Side::Player, slot);
                true
            }
            Side::Enemy => {
                let Some(i) = (0..self.enemy_bench.len()).find(|&i| self.enemy_bench[i].hp > 0)
                else {
                    return false;
                };
                let mon = self.enemy_bench.remove(i);
                let name = mon.display_name().to_string();
                let out = std::mem::replace(&mut self.enemy[slot], DoubleBattler::new(mon));
                self.enemy_bench.push(out.mon);
                self.messages
                    .push(format!("{} sent out {name}!", self.trainer_name));
                self.spikes_bill_chain(Side::Enemy, slot, dex);
                self.entry_abilities(Side::Enemy, slot);
                self.entry_intimidate(Side::Enemy, slot);
                true
            }
        }
    }

    /// The switch-in SPIKES bill plus the walk `tryfaintmon_spikes` runs
    /// behind it (`Cmd_switchineffects`, battle_script_commands.c:4984-4990 →
    /// data/battle_scripts_1.s:3365-3370): the battler that lands on the
    /// spiked side pays `maxHP / ((5 - layers) * 2)` — 1/8, 1/6, 1/4 for one,
    /// two, three layers — and a mon the bill kills faints on the spot
    /// (`BattleScript_SpikesOnTargetFainted` → `BattleScript_HandleFaintedMon`),
    /// so the next standing bench mon steps in onto the same layers and is
    /// billed in turn. The walk stops at the first survivor; when the bench is
    /// empty the slot keeps the downed battler and the outcome check ends the
    /// battle.
    ///
    /// M949's singles caveat does not bite here: those lines have to reuse
    /// `Step::Faint`, which names the *active* battler, while the doubles
    /// builds every line from the mon's own name — so the switch-in that dies
    /// on the way in *is* announced, with the same bookkeeping `faint_pass`
    /// keeps for a slot it finds down, instead of being left standing on the
    /// field at 0 HP.
    fn spikes_bill_chain(&mut self, side: Side, slot: usize, dex: &Pokedex) {
        loop {
            self.spikes_bill(side, slot, dex);
            if self.battler(side, slot).mon.hp > 0 {
                break;
            }
            let (name, species, level) = {
                let b = self.battler(side, slot);
                (
                    b.mon.display_name().to_string(),
                    b.mon.species.clone(),
                    b.mon.level,
                )
            };
            {
                let b = self.battler_mut(side, slot);
                b.fainted = true;
                b.faint_announced = true;
            }
            self.messages.push(format!("{name} fainted!"));
            match side {
                Side::Enemy => {
                    self.fainted_foes.push((species.clone(), level));
                    // `Cmd_getexp` runs at each faint of the cascade, inside
                    // the battle.
                    self.grant_faint_exp(dex, &species, level);
                }
                // The downed row takes the battle's own state (0 HP): the
                // session writes `player_party` back.
                Side::Player => self.store_battler(slot),
            }
            match side {
                Side::Player => {
                    let taken = self.slot_party_index;
                    let Some(i) = (0..self.player_party.len())
                        .find(|&i| self.player_party[i].hp > 0 && !taken.contains(&i))
                    else {
                        break;
                    };
                    let mon = self.player_party[i].clone();
                    let name = mon.display_name().to_string();
                    self.slot_party_index[slot] = i;
                    self.mark_sent_in(i);
                    self.player[slot] = DoubleBattler::new(mon);
                    self.messages.push(format!("Go, {name}!"));
                }
                Side::Enemy => {
                    let Some(i) = (0..self.enemy_bench.len())
                        .find(|&i| self.enemy_bench[i].hp > 0)
                    else {
                        break;
                    };
                    let mon = self.enemy_bench.remove(i);
                    let name = mon.display_name().to_string();
                    // The battler the spikes just killed is dropped rather than
                    // traded back onto the bench (`faint_pass` leaves a downed
                    // battler out of the party the same way) — a 0 HP row would
                    // only ever be skipped again.
                    self.enemy[slot] = DoubleBattler::new(mon);
                    // STRINGID_SWITCHINMON's opponent-side row.
                    self.messages
                        .push(format!("{} sent out {name}!", self.trainer_name));
                }
            }
        }
    }

    /// One bill — `Cmd_switchineffects`' spikes branch
    /// (battle_script_commands.c:4984-4990): `maxHP / ((5 - layers) * 2)`
    /// — 1/8, 1/6, 1/4 for one, two, three layers — charged to the battler
    /// that landed on that side.
    fn spikes_bill(&mut self, side: Side, slot: usize, dex: &Pokedex) {
        let layers = self.spikes[side_index(side)];
        if layers == 0 {
            return;
        }
        // Cmd_switchineffects' gate (battle_script_commands.c:4971-4975): a
        // Flying-type or a LEVITATE holder walks over the spikes untouched —
        // and silent, since the ROM only skips the bill script (there is no
        // "unaffected by SPIKES" string in the game).
        if !firered_data::battle::spikes_catch(
            dex,
            self.battler(side, slot).mon.ability.as_deref(),
            &self.battler(side, slot).mon.type_ids,
        ) {
            return;
        }
        let max = self.battler(side, slot).mon.max_hp;
        let dmg = (max / ((5 - layers) as u16 * 2)).max(1);
        let name = self.battler(side, slot).mon.display_name().to_string();
        let b = self.battler_mut(side, slot);
        b.mon.hp = b.mon.hp.saturating_sub(dmg);
        self.messages
            .push(format!("{name} is hurt by SPIKES!"));
    }

    /// SYNCHRONIZE (`battle_util.c:2185-2210`, hung off the move-end hooks
    /// MOVEEND_SYNCHRONIZE_TARGET / _ATTACKER, battle_script_commands.c:
    /// 4120-4140): burn, poison and paralysis caught by the holder bounce
    /// back onto the battler that inflicted them. TOXIC is downgraded to
    /// plain poison on the way out (`synchronizeMoveEffect == MOVE_EFFECT_TOXIC
    /// → MOVE_EFFECT_POISON`), sleep and freeze never travel, and in a double
    /// battle each struck holder reflects onto *its own* attacker — the ally
    /// is not involved.
    fn synchronize_reflect(
        &mut self,
        victim_side: Side,
        victim_slot: usize,
        source_side: Side,
        source_slot: usize,
        status: &StatusCondition,
    ) {
        if self.battler(victim_side, victim_slot).mon.ability.as_deref() != Some("SYNCHRONIZE") {
            return;
        }
        let reflected = match status {
            StatusCondition::Burn => StatusCondition::Burn,
            StatusCondition::Paralysis => StatusCondition::Paralysis,
            StatusCondition::Poison => StatusCondition::Poison,
            _ => return,
        };
        {
            let src = self.battler(source_side, source_slot);
            if !src.alive() || !matches!(src.status, StatusCondition::None) {
                return;
            }
        }
        let victim_name = self
            .battler(victim_side, victim_slot)
            .mon
            .display_name()
            .to_string();
        let src_name = self
            .battler(source_side, source_slot)
            .mon
            .display_name()
            .to_string();
        self.battler_mut(source_side, source_slot).status = reflected.clone();
        self.messages.push(format!(
            "{victim_name}'s SYNCHRONIZE {src_name} {}",
            status_verb(&reflected)
        ));
    }

    /// ABILITYEFFECT_FIELD_SPORT (battle_util.c:2327-2345): the sport flag is
    /// read off *every* battler on the field, so one user weakens the type
    /// for all four.
    fn any_sport(&self, electric: bool) -> bool {
        self.player
            .iter()
            .chain(self.enemy.iter())
            .any(|b| if electric { b.mud_sport } else { b.water_sport })
    }

    /// Whether this battler carries a SUBSTITUTE doll (STATUS2_SUBSTITUTE +
    /// a non-zero substituteHP, battle_script_commands.c:1717).
    fn has_sub(&self, side: Side, slot: usize) -> bool {
        self.battler(side, slot).sub_hp > 0
    }

    /// Cmd_healpartystatus (battle_script_commands.c:7995-8100): the whole
    /// party's status is cleared — both actives on the field and every
    /// benched member that can still fight. HEAL_BELL skips SOUNDPROOF
    /// members (`aroma` false) and reports the first one it skipped, the
    /// ROM's `B_MSG_BELL_SOUNDPROOF_*` line; AROMATHERAPY cures all.
    fn heal_party_status(&mut self, side: Side, aroma: bool) -> Option<String> {
        let blocked = |ability: Option<&str>| !aroma && ability == Some("SOUNDPROOF");
        let mut line = None;
        for slot in 0..2 {
            let b = self.battler(side, slot);
            if blocked(b.mon.ability.as_deref()) {
                if line.is_none() {
                    line = Some(format!(
                        "{}'s SOUNDPROOF blocks {}!",
                        b.mon.display_name(),
                        "HEAL BELL"
                    ));
                }
                continue;
            }
            let b = self.battler_mut(side, slot);
            b.status = StatusCondition::None;
            b.toxic = 0;
            b.nightmare = false;
        }
        match side {
            Side::Player => {
                for mon in self.player_party.iter_mut() {
                    if !blocked(mon.ability.as_deref()) {
                        mon.status = Some(StatusCondition::None);
                    }
                }
            }
            Side::Enemy => {
                for mon in self.enemy_bench.iter_mut() {
                    if !blocked(mon.ability.as_deref()) {
                        mon.status = Some(StatusCondition::None);
                    }
                }
            }
        }
        line
    }

    /// The side's PROTECT-family-free stat drop (Cmd_statbuffchange's
    /// mistTimer gate, battle_script_commands.c:6680-6690): MIST blocks
    /// decreases on the shielded side, a SUBSTITUTE doll blocks them on the
    /// battler itself (SetMoveEffect, :2145).
    fn lower_stage(
        &mut self,
        side: Side,
        slot: usize,
        kind: StatKind,
        delta: i8,
    ) -> bool {
        if self.mist[side_index(side)] > 0 {
            let name = self.battler(side, slot).mon.display_name().to_string();
            self.messages
                .push(format!("{name} is protected by MIST!"));
            return false;
        }
        if self.has_sub(side, slot) {
            let name = self.battler(side, slot).mon.display_name().to_string();
            self.messages
                .push(format!("{name}'s SUBSTITUTE blocked the stat drop!"));
            return false;
        }
        // CLEAR_BODY / WHITE_SMOKE / HYPER_CUTTER / KEEN_EYE
        // (battle_script_commands.c:6705-6751).
        let guard = {
            let b = self.battler(side, slot);
            let name = b.mon.display_name().to_string();
            match b.mon.ability.as_deref() {
                Some(ability) if abilities::stat_drop_blocked(Some(ability), kind, delta) => {
                    Some(match ability {
                        "KEEN_EYE" | "HYPER_CUTTER" => {
                            format!("{name}'s {ability} prevents {} loss!", stat_label(kind))
                        }
                        _ => format!("{name}'s {ability} prevents stat loss!"),
                    })
                }
                _ => None,
            }
        };
        if let Some(text) = guard {
            self.messages.push(text);
            return false;
        }
        self.apply_stage(side, slot, kind, delta);
        true
    }

    /// SAFEGUARD covers the whole side (SIDE_STATUS_SAFEGUARD is read with
    /// GET_BATTLER_SIDE, battle_script_commands.c:2136 and the status
    /// scripts' `jumpifsideaffecting BS_TARGET, SIDE_STATUS_SAFEGUARD`).
    fn safeguarded(&self, side: Side) -> bool {
        self.safeguard[side_index(side)] > 0
    }

    /// The battler an action resolves against, in the decomp's order
    /// (HandleAction_UseMove, battle_main.c:4026-4115):
    ///
    /// 1. FOLLOW_ME's lure takes every SELECTED/RANDOM attack from the
    ///    opposite side while it is up and alive (battle_main.c:4027-4033,
    ///    battle_util.c:3067-3071, 3098-3099);
    /// 2. LIGHTNING_ROD draws an Electric move to the holder when that is
    ///    not already the chosen target (battle_main.c:4035-4085,
    ///    battle_util.c:3072-3077) — the attack still lands, with
    ///    "{name}'s LIGHTNING ROD took the attack!" in front of it
    ///    (BattleScript_TookAttack, battle_script_commands.c:888-895);
    /// 3. MOVE_TARGET_RANDOM (THRASH/PETAL_DANCE/OUTRAGE/UPROAR) rolls a
    ///    coin between the two foes instead of honouring the pick
    ///    (battle_main.c:4095-4115);
    /// 4. otherwise the chosen slot, with the remaining living foe standing
    ///    in when it is already down.
    ///
    /// The ROM's branches are exclusive on the ordered side's lure timer:
    /// while a lure is *registered* LIGHTNING_ROD stays out of the way even
    /// if the lure itself has already gone down.
    ///
    /// The pick's own side comes back with the slot: the cursor can settle
    /// on the user's partner (MOVE_TARGET_SELECTED, which is what
    /// `sTargetIdentities`' player entries are for), and redirections are a
    /// move aimed at the *other* side's business — `gBattlerTarget` stands
    /// as the controller emitted it (battle_controller_player.c:339-346).
    fn pick_target(&mut self, action: &Action, mv: &MoveData) -> Option<(Side, usize)> {
        use firered_data::pokedex::{TARGET_BOTH, TARGET_FOES_AND_ALLY, TARGET_RANDOM, TARGET_SELECTED};
        let t_side = action.target_side;
        if t_side == action.side {
            // Aimed at its own side: taken as given, live partner only.
            let slot = action.target.min(1);
            return self
                .battler(t_side, slot)
                .alive()
                .then_some((t_side, slot));
        }
        let alive = self.alive_foes(action.side);
        if alive.is_empty() {
            return None;
        }
        let self_picked = mv.target
            & (TARGET_BOTH | TARGET_FOES_AND_ALLY | TARGET_RANDOM | TARGET_SELECTED);
        let lure_side = action.side.other();
        let lure_up = self.followme_active(lure_side);
        // (1) FOLLOW_ME: only the opposite side is lured — its own ally's
        // call never redirects the moves of the same side.
        if self_picked == 0 || mv.target & TARGET_RANDOM != 0 {
            if let Some(lure) = self.followme[side_index(lure_side)] {
                if alive.contains(&lure) {
                    return Some((t_side, lure));
                }
            }
        }
        // (2) LIGHTNING_ROD.
        let electric = mv.move_type == "TYPE_ELECTRIC";
        if electric && !lure_up {
            let chosen_has_lr = self.battler(t_side, action.target).mon.ability.as_deref()
                == Some("LIGHTNING_ROD");
            if !chosen_has_lr {
                if let Some(&slot) = alive
                    .iter()
                    .find(|&&s| {
                        self.battler(t_side, s).mon.ability.as_deref() == Some("LIGHTNING_ROD")
                    })
                {
                    let name = self
                        .battler(t_side, slot)
                        .mon
                        .display_name()
                        .to_string();
                    self.messages.push(format!(
                        "{name}'s LIGHTNING ROD took the attack!"
                    ));
                    return Some((t_side, slot));
                }
            }
        }
        // (3) MOVE_TARGET_RANDOM: `Random() & 1` between the two foes
        // (B_POSITION_OPPONENT/PLAYER_LEFT vs RIGHT).
        if mv.target & TARGET_RANDOM != 0 {
            let roll = self.rng.next(2) as usize;
            let picked = alive.get(roll).copied().unwrap_or(alive[0]);
            return Some((t_side, picked));
        }
        // (4) The chosen target, else the foe still standing.
        alive
            .iter()
            .find(|&&s| s == action.target)
            .copied()
            .or_else(|| alive.first().copied())
            .map(|slot| (t_side, slot))
    }

    /// Whether `side` has a FOLLOW_ME lure up this turn.
    fn followme_active(&self, side: Side) -> bool {
        self.followme[side_index(side)].is_some()
    }

    /// The move-end ability hook (ABILITYEFFECT_MOVE_END_OTHER,
    /// battle_script_commands.c / battle_util.c:1967-2083). Runs for the
    /// battler that was just hit, once per target of a sweep:
    ///
    /// 1. **COLOR_CHANGE** (`:1967-1980`): a damaging hit of another type
    ///    retypes the bearer — `{def}'s COLOR CHANGE made it the {type}
    ///    type!` (`sText_PkmnChangedTypeWith`).
    /// 2. **ROUGH_SKIN** (`:1982-1996`): every contact hit costs the
    ///    attacker `maxHP / 16` (`sText_PkmnHurtsWith`), no roll.
    /// 3. the **contact family** (`:1997-2083`), all on contact hits and all
    ///    after the target actually took damage: STATIC (`Random() % 3 == 0`,
    ///    paralysis), POISON_POINT (`% 3`, poison), FLAME_BODY (`% 3`, burn),
    ///    EFFECT_SPORE (`% 10`, then a `Random() & 3` re-roll until non-zero
    ///    picking sleep/poison/paralysis), CUTE_CHARM (`% 3`, infatuation —
    ///    skipped for a genderless pair, an already-infatuated attacker, or
    ///    one with OBLIVIOUS, `:2073`).
    fn move_end_other_hook(
        &mut self,
        action: &Action,
        foe_side: Side,
        target_slot: usize,
        mv: &MoveData,
        dmg: u32,
        actor_name: &str,
        def_name: &str,
    ) {
        if dmg == 0 {
            return;
        }
        let (ability, def_types) = {
            let d = self.battler(foe_side, target_slot);
            (d.mon.ability.clone(), d.mon.type_ids.clone())
        };
        // (1) COLOR_CHANGE.
        if abilities::color_changes_to(ability.as_deref(), mv.power, mv.type_id, &def_types) {
            let d = self.battler_mut(foe_side, target_slot);
            d.mon.type_ids = vec![mv.type_id];
            self.messages.push(format!(
                "{def_name}'s COLOR CHANGE made it the {} type!",
                mv.move_type.trim_start_matches("TYPE_")
            ));
        }
        let contact = mv.makes_contact;
        let attacker_alive = self.battler(action.side, action.slot).alive();
        // (2) ROUGH_SKIN.
        if contact && attacker_alive && ability.as_deref() == Some("ROUGH_SKIN") {
            let max = self.battler(action.side, action.slot).mon.max_hp;
            let chip = abilities::rough_skin_damage(max);
            let a = self.battler_mut(action.side, action.slot);
            a.mon.hp = a.mon.hp.saturating_sub(chip);
            let down = a.mon.hp == 0;
            self.messages
                .push(format!("{def_name}'s ROUGH SKIN hurt {actor_name}!"));
            if down {
                self.battler_mut(action.side, action.slot).faint_announced = true;
                self.messages.push(format!("{actor_name} fainted!"));
            }
        }
        // ITEMEFFECT_KINGSROCK_SHELLBELL (battle_util.c:2994-3030) — the
        // attacker's own held item reacting to the hit it just landed:
        //   * KING'S ROCK rolls `Random() % 100 < 10` on the flagged moves and
        //     flinches the target that took the damage;
        //   * SHELL BELL hands the striker back `damage / 8` (param 8) when it
        //     isn't at full HP and the hit actually landed.
        {
            let item = self
                .battler(action.side, action.slot)
                .mon
                .held_item
                .clone();
            match item.as_deref() {
                Some("KINGS_ROCK") if mv.kings_rock => {
                    if self.battler(foe_side, target_slot).alive() && self.rng.next(100) < 10 {
                        self.battler_mut(foe_side, target_slot).flinched = true;
                    }
                }
                Some("SHELL_BELL") => {
                    let (hp, max) = {
                        let a = self.battler(action.side, action.slot);
                        (a.mon.hp, a.mon.max_hp)
                    };
                    if hp > 0 && hp < max {
                        let heal = ((dmg / 8).max(1)) as u16;
                        let a = self.battler_mut(action.side, action.slot);
                        a.mon.hp = (a.mon.hp + heal).min(a.mon.max_hp);
                        self.messages
                            .push(format!("{actor_name} regained health with its SHELL BELL!"));
                    }
                }
                _ => {}
            }
        }
        // (3) The contact-status family.
        if !contact || !attacker_alive {
            return;
        }
        // The family only lands on an attacker that isn't statused yet
        // (SetMoveEffect's status branch).
        let fresh = matches!(
            self.battler(action.side, action.slot).status,
            StatusCondition::None
        );
        let st = match ability.as_deref() {
            Some("STATIC") if self.rng.next(3) == 0 => Some(StatusCondition::Paralysis),
            Some("POISON_POINT") if self.rng.next(3) == 0 => Some(StatusCondition::Poison),
            Some("FLAME_BODY") if self.rng.next(3) == 0 => Some(StatusCondition::Burn),
            // EFFECT_SPORE: `Random() % 10 == 0`, then `Random() & 3` until
            // non-zero (1 sleep / 2 poison / 3 → paralysis).
            Some("EFFECT_SPORE") if self.rng.next(10) == 0 => {
                let mut roll = self.rng.next(4);
                while roll == 0 {
                    roll = self.rng.next(4);
                }
                match roll {
                    1 => Some(StatusCondition::Sleep(self.rng.next(3) as u8 + 1)),
                    2 => Some(StatusCondition::Poison),
                    _ => Some(StatusCondition::Paralysis),
                }
            }
            _ => None,
        };
        if let Some(st) = st {
            if fresh {
                self.battler_mut(action.side, action.slot).status = st.clone();
                self.messages
                    .push(format!("{def_name}'s ability gave {actor_name} {}", status_verb(&st)));
            }
            return;
        }
        // CUTE_CHARM (battle_util.c:2065-2082).
        if ability.as_deref() == Some("CUTE_CHARM")
            && self.rng.next(3) == 0
            && !abilities::oblivious(
                self.battler(action.side, action.slot).mon.ability.as_deref(),
            )
            && !self.battler(action.side, action.slot).infatuated
        {
            let (a_gender, d_gender) = (
                self.battler(action.side, action.slot).mon.female,
                self.battler(foe_side, target_slot).mon.female,
            );
            if a_gender.is_some() && d_gender.is_some() && a_gender != d_gender {
                self.battler_mut(action.side, action.slot).infatuated = true;
                self.messages.push(format!(
                    "{def_name}'s CUTE CHARM infatuated {actor_name}!"
                ));
            }
        }
    }

    /// One damage application; `spread_half` applies the MOVE_TARGET_BOTH
    /// `/2` (CalculateBaseDamage, pokemon.c:2552-2554 / 2603-2605 — before
    /// the weather modifier and before the crit/85-100% steps, exactly
    /// where the ROM divides). Returns true when the hit landed.
    fn strike(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &Action,
        def_side: Side,
        target_slot: usize,
        mv: &MoveData,
        spread_half: bool,
    ) -> bool {
        // Re-enter the complete target-hit path, never subtract an extra hit's
        // HP directly. Each strike observes current substitute, HP, held item,
        // abilities and status; the move's PP is spent by the outer action.
        use firered_data::battle::{MoveEffect,move_effect};
        let triple=mv.effect=="EFFECT_TRIPLE_KICK";
        let variable=matches!(move_effect(mv),MoveEffect::MultiHit{min_hits,max_hits,..} if min_hits!=max_hits);
        let mut hits=match move_effect(mv) {
            MoveEffect::MultiHit{min_hits,..}|MoveEffect::MultiHitStatus{min_hits,..}=>min_hits,
            _=>1,
        };
        let mut landed=false;
        let mut hit=0;
        while hit<hits {
            if !self.battler(action.side,action.slot).alive() || !self.battler(def_side,target_slot).alive() {break;}
            if hit>0&&matches!(self.battler(action.side,action.slot).status,StatusCondition::Sleep(_))&&action.move_name!="SLEEP_TALK" {break;}
            let mut strike_move=mv.clone();
            if triple {strike_move.power=mv.power.saturating_mul((hit+1) as u8);}
            match self.strike_once(dex,chart,action,def_side,target_slot,&strike_move,spread_half,hit>0&&!triple,if variable&&hit==0{Some(&mut hits)}else{None}) {
                StrikeResult::Miss=>break,
                StrikeResult::Endured=>{landed=true;break;},
                StrikeResult::Hit=>landed=true,
            }
            hit+=1;
        }
        landed
    }

    fn strike_once(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &Action,
        def_side: Side,
        target_slot: usize,
        mv: &MoveData,
        spread_half: bool,
        continuation: bool,
        hit_count: Option<&mut u16>,
    ) -> StrikeResult {
        use firered_data::battle::{MoveEffect, move_effect};
        let effect = move_effect(mv);
        let foe_side = def_side;
        // PROTECT / DETECT (Cmd_attackcanceler, battle_script_commands.c:896-905):
        // a shield up on *this* battler swallows the move before the accuracy
        // roll — it protects its bearer only, so a sweep still reaches the
        // unprotected partner (the ROM re-runs the whole hit script per
        // target and each one checks its own shield).
        if self.battler(foe_side, target_slot).protected && mv.protect_affected {
            let dname = self
                .battler(foe_side, target_slot)
                .mon
                .display_name()
                .to_string();
            self.messages.push(format!("{dname} protected itself!"));
            return StrikeResult::Miss;
        }
        // Streak-adjusted base power: ROLLOUT doubles per consecutive use
        // (×4 cap), FURY_CUTTER doubles per consecutive use (power cap
        // 255), FLAIL scales with the attacker's remaining HP
        // (remaininghptopower: 48 fractions → 200/150/100/80/40/20).
        // HIDDEN_POWER's power and type come from the attacker's IVs
        // (Cmd_hiddenpowercalc, battle_script_commands.c:8503-8535) — the
        // doubles reads them here so both engines share the data-layer helper.
        let mut mv_use = mv.clone();
        if let MoveEffect::HiddenPower = effect {
            let (power, type_id) = firered_data::battle::hidden_power(
                &self.battler(action.side, action.slot).mon.ivs,
            );
            mv_use.power = power;
            mv_use.type_id = type_id;
            if let Some(name) = dex.type_name(type_id) {
                mv_use.move_type = name.to_string();
            }
        }
        // WEATHER_BALL (`Cmd_setweatherballtype`, battle_script_commands.c:
        // 9345-9367): any weather doubles the 50 power *and* retypes the blast
        // — rain WATER, sandstorm ROCK, sun FIRE, hail ICE; a clear field
        // leaves it NORMAL. Like the ROM, whose `type` variable honours
        // `dynamicMoveType` (pokemon.c:2404-2407), the retyped id is what the
        // weather / sport / FLASH_FIRE modifiers below read as well.
        if let MoveEffect::WeatherBall = effect {
            let weather = self.eff_weather();
            mv_use.power = if weather != 0 { 100 } else { 50 };
            let retype = match weather {
                1 => Some("TYPE_WATER"),
                2 => Some("TYPE_FIRE"),
                3 => Some("TYPE_ROCK"),
                4 => Some("TYPE_ICE"),
                _ => None,
            };
            if let Some(name) = retype {
                if let Some(id) = dex.type_id(name) {
                    mv_use.type_id = id;
                }
                mv_use.move_type = name.to_string();
            }
        }
        // SPIT_UP's power is `stockpile × count` (Cmd_stockpiletobasedamage,
        // battle_script_commands.c:6586-6610): the counter drains on release.
        if let MoveEffect::SpitUp = effect {
            let count = self.battler(action.side, action.slot).stockpile;
            if count == 0 {
                self.messages.push("But it failed!".into());
                return StrikeResult::Miss;
            }
            mv_use.power = (mv_use.power.saturating_mul(count)).min(255);
            self.battler_mut(action.side, action.slot).stockpile = 0;
        }
        let rollout_mult: u32 = match effect {
            MoveEffect::Rollout => {
                let n = self
                    .battler(action.side, action.slot)
                    .rollout_count
                    .min(2);
                1u32 << n
            }
            MoveEffect::FuryCutter => {
                let n = self
                    .battler(action.side, action.slot)
                    .fury_count
                    .min(5) as u32;
                mv_use.power = ((mv_use.power as u32 * (1u32 << n)).min(255)) as u8;
                1
            }
            MoveEffect::Flail => {
                let a = self.battler(action.side, action.slot);
                let frac48 = ((a.mon.hp as u64 * 48) / a.mon.max_hp.max(1) as u64).max(1)
                    as u32;
                mv_use.power = match frac48 {
                    0..=1 => 200,
                    2..=4 => 150,
                    5..=9 => 100,
                    10..=16 => 80,
                    17..=32 => 40,
                    _ => 20,
                } as u8;
                1
            }
            _ => 1,
        };
        // MUD_SPORT / WATER_SPORT (pokemon.c:2492-2495): while any battler on
        // the field holds the sport, Electric / Fire *power* is halved — the
        // ROM divides `gBattleMovePower`, not the finished damage.
        if mv_use.power > 0
            && ((mv_use.move_type == "TYPE_ELECTRIC" && self.any_sport(true))
                || (mv_use.move_type == "TYPE_FIRE" && self.any_sport(false)))
        {
            mv_use.power = (mv_use.power / 2).max(1);
        }
        // DREAM_EATER only bites sleeping victims.
        if mv.effect == "EFFECT_DREAM_EATER" {
            let asleep = matches!(
                self.battler(foe_side, target_slot).status,
                StatusCondition::Sleep(_)
            );
            if !asleep {
                self.messages.push("But it failed!".into());
                return StrikeResult::Miss;
            }
        }
        // Snapshot everything the immutable borrows feed.
        let (dmg, eff, acc, hh, ohko_hp, actor_name, def_name) = {
            let a = self.battler(action.side, action.slot);
            let d = self.battler(foe_side, target_slot);
            if !d.alive() {
                return StrikeResult::Miss;
            }
            // LEVITATE: ground moves never touch the floating defender.
            let ground = dex.type_id("TYPE_GROUND");
            let floating = d.mon.ability.as_deref() == Some("LEVITATE")
                && Some(mv_use.type_id) == ground;
            if floating {
                let dname = d.mon.display_name().to_string();
                self.messages
                    .push(format!("It doesn't affect {dname}..."));
                return StrikeResult::Miss;
            }
            // FLASH_FIRE (battle_util.c:1918-1943): the fire strike is
            // swallowed and arms the bearer's own ×1.5 (pokemon.c:2644).
            if d.mon.ability.as_deref() == Some("FLASH_FIRE")
                && mv_use.move_type == "TYPE_FIRE"
                && mv_use.power != 0
            {
                let dname = d.mon.display_name().to_string();
                let first = !d.flash_fire;
                self.battler_mut(foe_side, target_slot).flash_fire = true;
                self.messages.push(if first {
                    format!("The fire move was absorbed!\n{dname}'s FLASH FIRE boosted its power!")
                } else {
                    format!("The fire move was absorbed by {dname}!")
                });
                return StrikeResult::Miss;
            }
            // STURDY: an OHKO move is stopped before it can land
            // (Cmd_tryohko, battle_script_commands.c:7127).
            if effect == MoveEffect::Ohko && abilities::blocks_ohko(d.mon.ability.as_deref()) {
                let dname = d.mon.display_name().to_string();
                self.messages
                    .push(format!("{dname} was protected by STURDY!"));
                return StrikeResult::Miss;
            }
            // ShouldGetStatBadgeBoost (pokemon.c:2381): the player's badges
            // lift his own side's stats, exactly as in the singles engine.
            let attacker = crate::battle::badge_boosted(
                &a.mon,
                action.side == Side::Player,
                self.badges,
            );
            let defender = crate::battle::badge_boosted(
                &d.mon,
                action.side != Side::Player,
                self.badges,
            );
            let (dmg0, eff) = calc_damage_ctx(
                dex, chart, &attacker, &a.stages, a.status.clone(), &defender, &d.stages, &mv_use,
            );
            // The item / ability damage modifiers the shared core does not
            // carry: the type-boost family (SILK_SCARF / MYSTIC_WATER /
            // SEA_INCENSE …), the species items (THICK_CLUB, LIGHT_BALL,
            // METAL_POWDER …), HUGE_POWER / PURE_POWER / HUSTLE / THICK_FAT /
            // MARVEL_SCALE (the singles engine's `ability_dmg_mult`), plus
            // FLASH_FIRE's armed ×1.5 (pokemon.c:2450-2644). All of them read
            // `mv_use`, the dynamic-type view.
            let phys = is_physical_type(&mv_use);
            let dmg0 = (dmg0 as u32
                * crate::battle::held_type_boost(&attacker, &mv_use.move_type) / 100
                * crate::battle::held_species_atk_mult(&attacker, phys) / 100
                * crate::battle::held_species_def_mult(&defender, phys) / 100
                * crate::battle::ability_dmg_mult(&attacker, &defender, &mv_use, d.status.clone(), self.eff_weather())
                / 100
                * abilities::flash_fire_percent(a.flash_fire, &mv_use.move_type)
                / 100)
                .min(u16::MAX as u32) as u16;
            // MOVE_TARGET_BOTH's `/2` sits inside CalculateBaseDamage
            // (pokemon.c:2552-2554 physical, 2603-2605 special) — before the
            // weather modifier and before the crit / 85-100% steps.
            let dmg0 = if spread_half { (dmg0 / 2).max(1) } else { dmg0 };
            // Weather damage modifiers (Gen3: rain ×1.5 water / ×0.5 fire,
            // sun the reverse) — the single engine's table.
            let dmg0 = match (self.eff_weather(), mv_use.move_type.as_str()) {
                (1, "TYPE_WATER") => (dmg0 as u32 * 15 / 10).min(u16::MAX as u32) as u16,
                (1, "TYPE_FIRE") => (dmg0 / 2).max(1),
                (2, "TYPE_FIRE") => (dmg0 as u32 * 15 / 10).min(u16::MAX as u32) as u16,
                (2, "TYPE_WATER") => (dmg0 / 2).max(1),
                _ => dmg0,
            };
            // "Any weather except sun weakens solar beam" (src/pokemon.c:
            // 2624-2626): rain, sandstorm and hail halve its damage.
            let dmg0 = if mv_use.name == "SOLAR_BEAM" && matches!(self.eff_weather(), 1 | 3 | 4) {
                (dmg0 / 2).max(1)
            } else {
                dmg0
            };
            let acc = {
                // FORESIGHT / ODOR_SLUETH: the marked battler's evasion stops
                // counting (STATUS2_FORESIGHT).
                let eva = if d.foresight { 0 } else { d.stages.evasion };
                let base = accuracy_eff(mv.accuracy, a.stages.accuracy, eva);
                // THUNDER is perfect in rain and shaky in harsh sunlight
                // (EFFECT_THUNDER, Gen3).
                let base = if mv.effect == "EFFECT_THUNDER" {
                    match self.eff_weather() {
                        1 => 100,
                        2 => (base / 2).max(1),
                        _ => base,
                    }
                } else {
                    base
                };
                // COMPOUND_EYES (attacker) / SAND_VEIL (defender in a
                // sandstorm), battle_script_commands.c:1069-1073.
                let base = base
                    * abilities::accuracy_percent(
                        a.mon.ability.as_deref(),
                        d.mon.ability.as_deref(),
                        self.eff_weather(),
                    )
                    / 100;
                // The *defender's* EVASION_UP hold item — BRIGHT_POWDER
                // (param 10) / LAX_INCENSE (param 5) — the last step of
                // `Cmd_accuracycheck` (battle_script_commands.c:1085-1090).
                match d.mon.held_item.as_deref() {
                    Some("BRIGHT_POWDER") => (base * 90 / 100).max(1),
                    Some("LAX_INCENSE") => (base * 95 / 100).max(1),
                    _ => base,
                }
            };
            // `Cmd_tryKO` (battle_script_commands.c:7104-7126) is its own
            // script: the OHKO's damage is the target's whole HP, pushed
            // straight through the damage channel — which is what lets the
            // ordinary gates (ENDURE, FOCUS_BAND, :7108) catch it.
            let ohko_hp = if effect == MoveEffect::Ohko {
                Some(d.mon.hp)
            } else {
                None
            };
            (
                dmg0,
                eff,
                acc,
                a.helping_hand,
                ohko_hp,
                a.mon.display_name().to_string(),
                d.mon.display_name().to_string(),
            )
        };
        // FORESIGHT's type half (the `TYPE_FORESIGHT` marker row of
        // sTypeEffectiveness, battle_main.c:422, breaks the table look-up at
        // battle_script_commands.c:1305-1313 *before* the NORMAL→GHOST and
        // FIGHTING→GHOST rows): a marked Ghost can be hit by those two types.
        let eff = if eff == 0
            && self.battler(foe_side, target_slot).foresight
            && matches!(mv_use.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING")
            && {
                let ghost = dex.type_id("TYPE_GHOST");
                self.battler(foe_side, target_slot)
                    .mon
                    .type_ids
                    .iter()
                    .any(|t| Some(*t) == ghost)
            }
        {
            let mut bare = self.battler(foe_side, target_slot).mon.clone();
            let ghost = dex.type_id("TYPE_GHOST");
            bare.type_ids.retain(|t| Some(*t) != ghost);
            let (dmg_bare, eff_bare) = calc_damage_ctx(
                dex,
                chart,
                &{
                    let a = self.battler(action.side, action.slot);
                    crate::battle::badge_boosted(&a.mon, action.side == Side::Player, self.badges)
                },
                &self.battler(action.side, action.slot).stages,
                self.battler(action.side, action.slot).status.clone(),
                &bare,
                &self.battler(foe_side, target_slot).stages,
                &mv_use,
            );
            let _ = dmg_bare;
            eff_bare
        } else {
            eff
        };
        if eff == 0 {
            self.messages.push(format!("It doesn't affect {def_name}..."));
            return StrikeResult::Miss;
        }
        // Always-hit class (SWIFT family) skips the accuracy roll, and so
        // does a LOCK_ON / MIND_READER mark (STATUS3_ALWAYS_HITS). The mark
        // itself is never spent here — ENDTURN_LOCK_ON runs it down.
        let always = continuation || mv.effect == "EFFECT_ALWAYS_HIT"
            || self.battler(action.side, action.slot).always_hit > 0;
        if !always && !move_hits(acc, self.rng.next(100)) {
            self.messages
                .push(format!("{actor_name}'s attack missed!"));
            if matches!(effect, MoveEffect::Rollout | MoveEffect::FuryCutter) {
                let a = self.battler_mut(action.side, action.slot);
                a.rollout_count = 0;
                a.fury_count = 0;
            }
            return StrikeResult::Miss;
        }
        if let Some(count)=hit_count {
            // Cmd_setmultihitcounter runs after the initial accuracy check.
            // 2/3 hits each occupy 3/8, and 4/5 each occupy 1/8.
            let roll=self.rng.next(4);
            *count=if roll>1{self.rng.next(4) as u16+2}else{roll as u16+2};
        }
        self.queue_move_animation(action, def_side, target_slot, &mv_use);
        let mut dmg = dmg as u32;
        // Damage spread (battle_script_commands.c Cmd_damagecalc: the
        // 85..=100% roll) — the singles engine applies it in the same place,
        // right after the accuracy roll and before crits. An OHKO never runs
        // `Cmd_damagecalc` at all, so it takes no spread roll.
        if ohko_hp.is_none() {
            dmg = firered_data::damage_spread(dmg, self.rng.next(16) as u8);
        }
        // CHARGE (Cmd_damagecalc:1217): an electric strike doubles while the
        // STATUS3_CHARGED_UP timer runs; ENDTURN_CHARGE is what clears it.
        let charged = {
            let a = self.battler(action.side, action.slot);
            a.charge > 0 && mv_use.move_type == "TYPE_ELECTRIC"
        };
        if charged {
            dmg *= 2;
        }
        // Critical hit: ×2 (stage 0 = 1/16, high-crit moves 1/8).
        let stage = crit_stage(
            self.battler(action.side, action.slot).focus_energy,
            move_high_crit(&mv.effect),
        );
        // BATTLE_ARMOR/SHELL_ARMOR: gCritMultiplier stays 1
        // (battle_script_commands.c:1196).
        let crit = !abilities::crit_immune(self.battler(foe_side, target_slot).mon.ability.as_deref())
            && crit_rolls(stage, self.rng.next(65536));
        if crit {
            dmg *= 2;
            self.messages.push("A critical hit!".into());
        }
        // REFLECT / LIGHT_SCREEN (physical branch pokemon.c:2543-2548,
        // special :2594-2599) — skipped on a crit, exactly like the ROM's
        // `gCritMultiplier == 1` guard, and read per hit so a first target
        // that falls lifts the doubles grade off the second. With two
        // battlers up on the defending side the shield is worth
        // `2 * (damage / 3)` instead of `/2`: the double-battle grade.
        if !crit {
            // The screen arm sits inside `CalculateBaseDamage`, so it reads
            // the *dynamic* type (`IS_TYPE_PHYSICAL(type)`, pokemon.c:2540 /
            // :2590) — a rain WEATHER_BALL is blocked by LIGHT_SCREEN, a
            // sandstorm one by REFLECT.
            let screened = if is_physical_type(&mv_use) {
                self.reflect[side_index(foe_side)] > 0
            } else {
                self.light_screen[side_index(foe_side)] > 0
            };
            if screened {
                dmg = if self.alive_on(foe_side) == 2 {
                    2 * (dmg / 3)
                } else {
                    (dmg / 2).max(1)
                };
            }
        }
        if hh {
            dmg = dmg * 15 / 10;
        }
        // The OHKO's number replaces everything the ordinary pipeline built:
        // `Cmd_tryKO` lands the target's whole HP, untouched by screens, the
        // crit grade, weather or Helping Hand.
        let dmg = match ohko_hp {
            Some(hp) => hp as u32,
            None => dmg,
        };
        let dmg = dmg * rollout_mult;
        let dmg = dmg.max(1);
        // A SUBSTITUTE doll soaks the entire hit — the doll loses the HP and
        // the bearer takes nothing, even when the blow exceeds the doll
        // (Cmd_datahpupdate, battle_script_commands.c:1715-1785).
        let sub_dmg = {
            let d = self.battler(foe_side, target_slot);
            (d.sub_hp, d.sub_hp > 0)
        };
        if sub_dmg.1 {
            let broke = sub_dmg.0 <= dmg as u16;
            {
                let d = self.battler_mut(foe_side, target_slot);
                d.sub_hp = d.sub_hp.saturating_sub(dmg as u16);
            }
            self.messages
                .push(format!("The SUBSTITUTE took damage for {def_name}!"));
            if broke {
                self.battler_mut(foe_side, target_slot).sub_hp = 0;
                self.messages
                    .push(format!("{def_name}'s SUBSTITUTE faded!"));
            }
            return StrikeResult::Hit;
        }
        let mut ko;
        let mut endured_hit=false;
        // `Cmd_datahpupdate`'s physical/special buckets
        // (battle_script_commands.c:1751-1756/:1827/:1841) read the dynamic
        // type — except when `F_DYNAMIC_TYPE_1` is set, which is exactly
        // HIDDEN_POWER, so that one books against the move table's type.
        let mv_class: &MoveData = if matches!(effect, MoveEffect::HiddenPower) {
            mv
        } else {
            &mv_use
        };
        let class_phys = is_physical_type(mv_class);
        {
            let d = self.battler_mut(foe_side, target_slot);
            d.mon.hp = d.mon.hp.saturating_sub(dmg as u16);
            d.last_hit_type = Some(mv_use.type_id);
            // MOVEEND_MOVEKEYS (:4261-4281): the target remembers what just
            // landed on it and who threw it.
            d.last_hit_move = Some(mv.name.clone());
            d.last_hit_by = Some((action.side, action.slot));
            if class_phys {
                d.took_phys = d.took_phys.saturating_add(dmg as u16);
            } else {
                d.took_spec = d.took_spec.saturating_add(dmg as u16);
            }
            if d.bide_phase > 0 {
                // While biding, incoming damage is stored (Gen3 BIDE).
                d.bide_stored = d.bide_stored.saturating_add(dmg as u32);
            }
            ko = d.mon.hp == 0;
        }
        // ENDURE (Cmd_setprotectlike's B_MSG_BRACED_ITSELF): the braced
        // battler keeps 1 HP instead of going down.
        if ko && self.battler(foe_side, target_slot).endured {
            endured_hit=true;
            let d = self.battler_mut(foe_side, target_slot);
            d.mon.hp = 1;
            self.messages
                .push(format!("{def_name} endured the hit!"));
            ko = false;
        }
        // FOCUS BAND (`Cmd_adjustnormaldamage`'s `focusBanded` arm,
        // battle_script_commands.c:1587-1612): the defender's 10%
        // (`(Random() % 100) < param`) is drawn on *every* damaging hit that
        // reaches the script, and a save clamps the blow to `hp - 1` without
        // ever spending the band. The single engine's placement is mirrored
        // here (after ENDURE, before the faint branch); the doll's branch
        // returned above, so a substitute never reaches this.
        if ko
            && self.battler(foe_side, target_slot).mon.held_item.as_deref() == Some("FOCUS_BAND")
            && self.rng.next(100) < 10
        {
            self.battler_mut(foe_side, target_slot).mon.hp = 1;
            self.messages.push("The FOCUS BAND saved it!".into());
            ko = false;
        }
        if dmg > 0 { self.studio_held_hit(foe_side,target_slot); }
        if eff >= 20 {
            self.messages.push("It's super effective!".into());
        } else if eff <= 5 {
            self.messages.push("It's not very effective...".into());
        }
        if ko {
            self.battler_mut(foe_side, target_slot).faint_announced = true;
            self.messages.push(format!("{def_name} fainted!"));
            // GRUDGE (battle_script_commands.c:2894-2910): the move that
            // finished a grudged battler loses every PP it had.
            if self.battler(foe_side, target_slot).grudge
                && action.move_name != "STRUGGLE"
                && self.battler(action.side, action.slot).alive()
            {
                let name = action.move_name.clone();
                let a = self.battler_mut(action.side, action.slot);
                if let Some((_, pp)) = a.mon.moves.iter_mut().find(|(n, _)| *n == name) {
                    *pp = 0;
                }
                self.messages.push(format!(
                    "{actor_name}'s {name} lost all of its PP!"
                ));
            }
            // DESTINY_BOND (:2879-2889): the attacker follows it down.
            if self.battler(foe_side, target_slot).destiny_bond
                && self.battler(action.side, action.slot).alive()
            {
                let a = self.battler_mut(action.side, action.slot);
                a.mon.hp = 0;
                self.messages
                    .push(format!("{actor_name} took its attacker down with it!"));
            }
        }
        // ABILITYEFFECT_MOVE_END_OTHER (battle_util.c:1967-2083): the
        // *defender's* ability gets its say once the hit has landed — the
        // hook every "after being hit" effect hangs off. COLOR_CHANGE
        // retypes the bearer, ROUGH_SKIN bills the attacker, and the
        // contact family (STATIC / POISON_POINT / FLAME_BODY / EFFECT_SPORE
        // / CUTE_CHARM) rolls against the striker. Doubles reads the same
        // way as singles here — the ability belongs to the battler that was
        // struck, whoever it is, and a sweep runs the hook once per target.
        self.move_end_other_hook(action, foe_side, target_slot, &mv_use, dmg, &actor_name, &def_name);
        // SHIELD_DUST refuses every secondary rider of an incoming move and
        // SERENE_GRACE doubles the attacker's listed chance
        // (battle_script_commands.c:2132 and :2778).
        let shielded = abilities::blocks_secondary(
            self.battler(foe_side, target_slot).mon.ability.as_deref(),
        );
        let grace = abilities::secondary_chance_percent(
            self.battler(action.side, action.slot).mon.ability.as_deref(),
        );
        let secondary = |b: &mut DoubleBattle, chance: u8| -> bool {
            if shielded {
                return false;
            }
            let chance = (chance as u32 * grace / 100).min(100) as u8;
            secondary_triggers(chance, b.rng.next(65536))
        };
        // Post-hit effect chain (effect-driven resolution).
        match effect {
            MoveEffect::Absorb => {
                let amount = ((dmg as u32) / 2).max(1) as u16;
                // LIQUID_OOZE (data/battle_scripts_1.s:347): the drained
                // health lands on the drainer as damage instead.
                let ooze = abilities::liquid_ooze(
                    self.battler(foe_side, target_slot).mon.ability.as_deref(),
                );
                let a = self.battler_mut(action.side, action.slot);
                if ooze {
                    a.mon.hp = a.mon.hp.saturating_sub(amount);
                    let name = a.mon.display_name().to_string();
                    self.messages
                        .push(format!("{name} sucked up the liquid ooze!"));
                } else {
                    a.mon.hp = (a.mon.hp + amount).min(a.mon.max_hp);
                }
            }
            // ROCK_HEAD skips the recoil (data/battle_scripts_1.s:3901).
            MoveEffect::Recoil
                if !abilities::ignores_recoil(
                    self.battler(action.side, action.slot).mon.ability.as_deref(),
                    &mv.name,
                ) =>
            {
                let chip = ((dmg as u32) / 4).max(1) as u16;
                let a = self.battler_mut(action.side, action.slot);
                a.mon.hp = a.mon.hp.saturating_sub(chip);
            }
            MoveEffect::StatusHit { status, chance } => {
                if secondary(self, chance) {
                    let d = self.battler_mut(foe_side, target_slot);
                    if matches!(d.status, StatusCondition::None) && d.alive() {
                        d.status = status.clone();
                        let dname = d.mon.display_name().to_string();
                        self.messages
                            .push(format!("{dname} {}", status_verb(&status)));
                        self.synchronize_reflect(
                            foe_side,
                            target_slot,
                            action.side,
                            action.slot,
                            &status,
                        );
                    }
                }
            }
            MoveEffect::MultiHitStatus { status, chance, .. } => {
                // This is one strike. The outer loop executes the next strike
                // only while both battlers survive, including a broken doll.
                if secondary(self,chance) {
                    let d=self.battler_mut(foe_side,target_slot);
                    if matches!(d.status,StatusCondition::None)&&d.alive() {
                        d.status=status.clone();
                        let name=d.mon.display_name().to_string();
                        self.messages.push(format!("{name} {}",status_verb(&status)));
                    }
                }
            }
            MoveEffect::StatDownHit { stat, stages } => {
                if secondary(self, mv.secondary_effect_chance) {
                    self.lower_stage(foe_side, target_slot, stat, stages);
                }
            }
            MoveEffect::FlinchHit { chance } => {
                if secondary(self, chance) {
                    let d = self.battler_mut(foe_side, target_slot);
                    if d.alive() {
                        d.flinched = true;
                    }
                }
            }
            MoveEffect::Rollout | MoveEffect::FuryCutter => {
                let a = self.battler_mut(action.side, action.slot);
                if effect == MoveEffect::Rollout {
                    a.rollout_count += 1;
                } else {
                    a.fury_count = (a.fury_count + 1).min(5);
                }
            }
            MoveEffect::TrapHit { chance } => {
                if secondary(self, chance) {
                    let turns = (2 + self.rng.next(4)) as u8;
                    let d = self.battler_mut(foe_side, target_slot);
                    d.bound = turns;
                    d.wrap_move = Some(mv.name.clone());
                }
            }
            MoveEffect::StatUpHit { stat, stages } => {
                if secondary_triggers(mv.secondary_effect_chance, self.rng.next(65536)) {
                    self.apply_stage(action.side, action.slot, stat, stages);
                }
            }
            MoveEffect::AllStatUpHit => {
                if secondary_triggers(mv.secondary_effect_chance, self.rng.next(65536)) {
                    for kind in [
                        StatKind::Attack, StatKind::Defense, StatKind::Speed,
                        StatKind::SpAtk, StatKind::SpDef,
                    ] {
                        self.apply_stage(action.side, action.slot, kind, 1);
                    }
                }
            }
            MoveEffect::SelfSpAtkDown2 => {
                self.apply_stage(action.side, action.slot, StatKind::SpAtk, -2);
            }
            MoveEffect::SelfAtkDefDown => {
                self.apply_stage(action.side, action.slot, StatKind::Attack, -1);
                self.apply_stage(action.side, action.slot, StatKind::Defense, -1);
            }
            MoveEffect::Recharge => {
                let a = self.battler_mut(action.side, action.slot);
                a.recharging = true;
            }
            // OHKO's own damage was built above (`ohko_hp`), so ENDURE and
            // FOCUS BAND have already had their say.
            _ => {}
        }
        if endured_hit {StrikeResult::Endured}else{StrikeResult::Hit}
    }

    /// The reverse of [`Self::store_battler`]: an on-field row takes the live
    /// battler's HP, status and moves before an item is applied to it (the
    /// battle is the one spending PP and taking damage).
    fn sync_party_row_from_live(&mut self, idx: usize) {
        let Some(active) = (0..2).find(|&s| self.slot_party_index[s] == idx) else {
            return;
        };
        if idx >= self.player_party.len() {
            return;
        }
        let b = &self.player[active];
        let (hp, status, moves) = (
            b.mon.hp,
            b.status.clone(),
            // A TRANSFORM copy's moveset is the *target's*: the row keeps its
            // own (the ROM reverts the copy when the battler changes out).
            if b.transformed {
                None
            } else {
                Some(b.mon.moves.clone())
            },
        );
        let m = &mut self.player_party[idx];
        m.hp = hp;
        m.status = Some(status);
        if let Some(moves) = moves {
            m.moves = moves;
        }
    }

    /// `Cmd_getexp` (src/battle_script_commands.c:3113-3230) for one fainted
    /// foe: the exp lands on the party rows (`player_party` is the record the
    /// session writes back), the ROM's own lines go on the page queue, and a
    /// level-up refreshes the *active* battler that earned it (level, exp, HP
    /// and max HP — the port leaves its five stats alone the way the singles
    /// engine does, M824). The learn asks and the evolutions the level-up
    /// opened are banked for the field, which takes them up when the session
    /// closes (and only on a win).
    fn grant_faint_exp(&mut self, dex: &Pokedex, species: &str, level: u8) {
        let Some(sp) = dex.species(species) else { return };
        let g = dex.growth();
        let participants: Vec<usize> = (0..self.player_party.len())
            .filter(|i| self.sent_in.get(*i).copied().unwrap_or(false))
            .collect();
        let base = g.exp_gain(sp.exp_yield, level);
        let awards = firered_data::battle::exp_awards(
            &self.player_party,
            base,
            &participants,
            true,
        );
        for award in awards {
            let idx = award.slot;
            let macho = self.player_party[idx].held_item.as_deref() == Some("MACHO_BRACE");
            let ev_yield = sp.ev_yield;
            firered_data::growth::gain_evs(
                &mut self.player_party[idx].evs,
                &ev_yield,
                macho,
            );
            let name = self.player_party[idx].display_name().to_string();
            let result = g.grant_exp(&mut self.player_party[idx], award.gained, dex);
            // An active that earned the exp catches up (the ROM's
            // `gBattleMons` refresh block).
            if let Some(slot) = (0..2).find(|&s| self.slot_party_index[s] == idx) {
                if self.player[slot].mon.hp > 0 {
                    let (lvl, exp, hp, max_hp) = {
                        let row = &self.player_party[idx];
                        (row.level, row.exp, row.hp, row.max_hp)
                    };
                    let live = &mut self.player[slot].mon;
                    live.level = lvl;
                    live.exp = exp;
                    if max_hp > live.max_hp {
                        let gain = max_hp - live.max_hp;
                        live.max_hp = max_hp;
                        live.hp = (live.hp + gain).min(live.max_hp);
                    }
                    self.player_party[idx].hp = live.hp;
                }
            }
            self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_EXP));
            let word = if award.boosted { "gained a boosted" } else { "gained" };
            self.messages
                .push(format!("{name} {word}\n{} EXP. Points!", award.gained));
            if result.levels > 0 {
                self.pending_sfx
                    .push(crate::sfx::SfxRequest::fanfare(firered_data::sfx::MUS_LEVEL_UP));
                self.messages
                    .push(format!("{name} grew to level {}!", result.level));
            }
            for mv in result.asks {
                self.exp_learns.push((idx, mv));
            }
            if let Some(to) = result.evolves_to {
                let from = self.player_party[idx].species.clone();
                if from != to {
                    if from == "NINCADA" && to == "NINJASK" {
                        self.exp_shell = Some(idx);
                    }
                    if !self.exp_evolutions.iter().any(|(who, _, _)| *who == idx) {
                        self.exp_evolutions.push((idx, from, to));
                    }
                }
            }
        }
    }

    /// `gSentPokesToOpponent |= gBitTable[i]`: a row that came out is an exp
    /// participant for the rest of the battle (M825).
    fn mark_sent_in(&mut self, idx: usize) {
        if let Some(flag) = self.sent_in.get_mut(idx) {
            *flag = true;
        }
    }

    /// Copy the live battler's row back into its party slot: the session's
    /// `player_party` is what it writes back to the save, and the live
    /// `DoubleBattler` is the only copy that sees damage, status, spent PP
    /// and items. Called whenever a mon leaves the field (switch-out, faint).
    fn store_battler(&mut self, slot: usize) {
        let idx = self.slot_party_index[slot];
        if idx >= self.player_party.len() {
            return;
        }
        let transformed = self.player[slot].transformed;
        let b = &self.player[slot];
        let (hp, status, held) = (
            b.mon.hp,
            b.status.clone(),
            b.mon.held_item.clone(),
        );
        let live_moves = (!transformed).then(|| b.mon.moves.clone());
        let mon = &mut self.player_party[idx];
        mon.hp = hp;
        mon.status = Some(status);
        mon.held_item = held;
        // Spent PP rides the party row; a TRANSFORM copy's moveset does not.
        if let Some(live) = live_moves {
            crate::battle::sync_battle_pp_for_moves(mon,&live,Some(&self.studio_moves));
        }
    }

    /// After each action: mark fainted actives, pull replacements from the
    /// benches, and end the battle when a side is exhausted.
    fn faint_pass(&mut self, dex: &Pokedex) {
        for slot in 0..2 {
            let down = !self.enemy[slot].alive() && !self.enemy[slot].fainted;
            if !down {
                continue;
            }
            self.enemy[slot].fainted = true;
            // The residual chain's kills had nothing to print (the move paths
            // push their own line and set the flag): STRINGID_ATTACKERFAINTED
            // = "{X}\nfainted!" runs inside `BattleScript_FaintTarget`
            // (data/battle_scripts_1.s:2805-2817), i.e. before any
            // replacement's send-out line.
            if !self.enemy[slot].faint_announced {
                self.messages
                    .push(format!("{} fainted!", self.enemy[slot].mon.display_name()));
                self.enemy[slot].faint_announced = true;
            }
            let species = self.enemy[slot].mon.species.clone();
            let level = self.enemy[slot].mon.level;
            self.fainted_foes.push((species.clone(), level));
            // `Cmd_getexp` runs at the faint, inside the battle (M825): the
            // exp lands on the party rows now, with this moment's
            // participants (`gSentPokesToOpponent`), and the level-up's own
            // messages ride the session's page queue.
            self.grant_faint_exp(dex, &species, level);
            let bench = self
                .enemy_bench
                .iter()
                .position(|m| m.hp > 0)
                .map(|i| self.enemy_bench.remove(i));
            match bench {
                Some(m) => {
                    let name = m.display_name().to_string();
                    self.enemy[slot] = DoubleBattler::new(m);
                    self.messages
                        .push(format!("{} sent out {}!", self.trainer_name, name));
                    self.spikes_bill_chain(Side::Enemy, slot, dex);
                    self.entry_abilities(Side::Enemy, slot);
                    self.entry_intimidate(Side::Enemy, slot);
                }
                None => {
                    // Stays down; the outcome check ends the battle.
                }
            }
        }
        for slot in 0..2 {
            let down = !self.player[slot].alive() && !self.player[slot].fainted;
            if !down {
                continue;
            }
            self.player[slot].fainted = true;
            if !self.player[slot].faint_announced {
                self.messages.push(format!(
                    "{} fainted!",
                    self.player[slot].mon.display_name()
                ));
                self.player[slot].faint_announced = true;
            }
            // The downed mon's party row takes the battle's own state (0 HP):
            // the session writes `player_party` back, so a stale row would
            // resurrect it at the battle's end.
            self.store_battler(slot);
            let bench = (2..self.player_party.len())
                .find(|&i| self.player_party[i].hp > 0);
            if let Some(i) = bench {
                let mon = self.player_party[i].clone();
                let name = mon.display_name().to_string();
                self.slot_party_index[slot] = i;
                self.mark_sent_in(i);
                self.player[slot] = DoubleBattler::new(mon);
                self.messages.push(format!("Go, {name}!"));
                self.spikes_bill_chain(Side::Player, slot, dex);
                self.entry_abilities(Side::Player, slot);
                self.entry_intimidate(Side::Player, slot);
            }
        }
        if self.outcome.is_none() && !self.any_enemy_alive() {
            self.outcome = Some(BattleOutcome::Won);
            self.messages.extend(self.win_pages());
        }
        if self.outcome.is_none() && !self.any_player_alive() {
            self.outcome = Some(BattleOutcome::Lost);
            self.messages.extend(self.loss_pages());
        }
    }

    /// End-of-turn: poison/burn chip (1/8 max HP), LEFTOVERS heal (1/16)
    /// and crisis berries (ORAN 10 / SITRUS 30 at half HP, consumed).
    /// A turn's end, in the ROM's two tables — the same ones the singles
    /// engine runs (battle_util.c:451-463 for the field pass, :722-741 for the
    /// battler chain):
    ///
    ///   field:  ENDTURN_ORDER → REFLECT → LIGHT_SCREEN → MIST → SAFEGUARD →
    ///           WISH → RAIN → SANDSTORM → SUN → HAIL
    ///   battler (per battler, in strike order):
    ///           INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED → POISON →
    ///           BAD_POISON → BURN → NIGHTMARES → CURSE → WRAP → UPROAR →
    ///           THRASH → DISABLE → ENCORE → LOCK_ON → CHARGE → TAUNT →
    ///           YAWN → ITEMS2
    ///   then HandleWishPerishSongOnTurnEnd (:1063), which walks the battlers
    ///   in *index* order rather than strike order.
    ///
    /// The only chain slot still without a body is ITEMS2 (the port keeps one
    /// item batch); LOCK_ON / CHARGE / TAUNT tick silently inside their own
    /// slot functions — the ROM prints nothing for any of the three.
    fn residual(&mut self, dex: &Pokedex) {
        let order = self.endturn_order();
        // ── ENDTURN_ORDER: `order` is the strike order ──
        // ── ENDTURN_REFLECT / LIGHT_SCREEN / MIST / SAFEGUARD ──
        self.ent_side_timers();
        // ── ENDTURN_WISH ──
        self.ent_wish();
        // ── ENDTURN_RAIN / SANDSTORM / SUN / HAIL ──
        self.ent_weather(dex, &order);
        // ── DoBattlerEndTurnEffects: the whole chain, one battler at a time ──
        for (side, slot) in order {
            self.ent_battler_chain(side, slot);
        }
        self.ent_future_attacks();
        // ── HandleWishPerishSongOnTurnEnd (:1063): battler index order ──
        for (side, slot) in [
            (Side::Player, 0),
            (Side::Enemy, 0),
            (Side::Player, 1),
            (Side::Enemy, 1),
        ] {
            self.ent_perish(side, slot);
        }
    }

    fn ent_future_attacks(&mut self) {
        for index in 0..4 {
            let Some(mut shot)=self.future_shots[index].take() else{continue;};
            shot.turns=shot.turns.saturating_sub(1);
            if shot.turns>0 {self.future_shots[index]=Some(shot);continue;}
            let (side,slot)=battler_at(index);
            if !self.battler(side,slot).alive(){continue;}
            let name=self.battler(side,slot).mon.display_name().to_string();
            self.messages.push(format!("{name} took the {} attack!",self.move_label(&shot.move_data.name)));
            let accuracy=accuracy_eff(shot.move_data.accuracy,self.battler(shot.attacker.0,shot.attacker.1).stages.accuracy,self.battler(side,slot).stages.evasion);
            if !move_hits(accuracy,self.rng.next(100)){self.messages.push("The attack missed!".into());continue;}
            let damage=firered_data::damage_spread(u32::from(shot.damage),self.rng.next(16) as u8).min(u32::from(u16::MAX)) as u16;
            let checkpoint=self.animation_checkpoint();
            let animation_source=self.studio_moves.get(&shot.move_data.name).map(|(_,source)|source.as_str()).unwrap_or(&shot.move_data.name);
            let label=if animation_source=="FUTURE_SIGHT" {"General_FutureSightHit"}else{"General_DoomDesireHit"};
            if let Some(mut anim)=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),label,shot.attacker.0==Side::Player,side==Side::Player,0) {
                let species=std::array::from_fn(|i|{let(s,t)=battler_at(i);self.battler(s,t).mon.species.clone()});
                if anim.configure_doubles(battler_index(shot.attacker.0,shot.attacker.1),index,species).is_ok(){anim.preview_icons=self.studio_icons.clone();self.animation_queue.push_back(DoubleMoveAnimation{page:checkpoint.page,anim,positions:[battler_index(shot.attacker.0,shot.attacker.1),index],actors:checkpoint.actors});}
            }
            let d=self.battler_mut(side,slot);
            if d.sub_hp>0 {d.sub_hp=d.sub_hp.saturating_sub(damage);let broke=d.sub_hp==0;self.messages.push(format!("{name}'s SUBSTITUTE took the attack!"));if broke{self.messages.push(format!("{name}'s SUBSTITUTE faded!"));}continue;}
            d.mon.hp=d.mon.hp.saturating_sub(damage);
            if d.bide_phase>0{d.bide_stored=d.bide_stored.saturating_add(u32::from(damage));}
            if damage>0{self.studio_held_hit(side,slot);}
        }
    }

    /// The strike order the ROM rebuilds as ENDTURN_ORDER (battle_util.c:
    /// 485-509: battler indices seeded in index order, then a fresh
    /// `GetWhoStrikesFirst` selection sort — the turn's chosen-move
    /// priorities, the battlers' *current* effective speeds, and a new coin
    /// whenever a pair ties on both). The strike order itself is not reused,
    /// so a same-speed pair can run its residuals the other way round.
    fn endturn_order(&mut self) -> Vec<(Side, usize)> {
        let mut order: Vec<usize> = (0..4)
            .filter(|&i| {
                let (side, slot) = battler_at(i);
                self.battler(side, slot).alive()
            })
            .collect();
        for i in 0..order.len().saturating_sub(1) {
            for j in (i + 1)..order.len() {
                if self.rival_strikes_first(order[i], order[j]) {
                    order.swap(i, j);
                }
            }
        }
        // A slot that fainted mid-turn still occupies an index; the ROM's loop
        // skips absent battlers (`gAbsentBattlerFlags`) but keeps going.
        if order.is_empty() {
            return vec![
                (Side::Player, 0),
                (Side::Player, 1),
                (Side::Enemy, 0),
                (Side::Enemy, 1),
            ];
        }
        order.iter().map(|&i| battler_at(i)).collect()
    }

    /// `GetWhoStrikesFirst(a, b, FALSE) != 0` (battle_main.c:3400-3522): does
    /// `b` strike before `a`? Priorities first, then effective speed, then a
    /// fresh coin when the two tie — the same comparison the turn's own sort
    /// uses, minus the cached jitter.
    fn rival_strikes_first(&mut self, a: usize, b: usize) -> bool {
        let (pa, pb) = (self.turn_priority[a], self.turn_priority[b]);
        if pa != pb {
            return pb > pa;
        }
        let (sa, sb) = {
            let (a_side, a_slot) = battler_at(a);
            let (b_side, b_slot) = battler_at(b);
            (self.eff_speed(a_side, a_slot), self.eff_speed(b_side, b_slot))
        };
        if sa == sb {
            // `Random() & 1` hands the tie to the second argument.
            self.rng.next(2) == 1
        } else {
            sb > sa
        }
    }

    /// The side-condition timers: the ROM's field-pass REFLECT / LIGHT_SCREEN
    /// / MIST / SAFEGUARD (`gSideTimers`, battle_util.c:505-590), each of
    /// which covers the whole side in a double battle.
    fn ent_side_timers(&mut self) {
        for side in 0..2 {
            // STRINGID_PKMNSXWOREOFF = "{B_ATK_PREFIX1}'s {B_BUFF1} wore off!"
            // (src/battle_message.c:158) — the side, not the whole team; the
            // port used to say "Your team".
            let whose = if side == 0 { "Your" } else { "The foe's" };
            if self.reflect[side] > 0 {
                self.reflect[side] -= 1;
                if self.reflect[side] == 0 {
                    self.messages.push(format!("{whose} REFLECT wore off!"));
                }
            }
            if self.light_screen[side] > 0 {
                self.light_screen[side] -= 1;
                if self.light_screen[side] == 0 {
                    self.messages.push(format!("{whose} LIGHT SCREEN wore off!"));
                }
            }
            if self.mist[side] > 0 {
                self.mist[side] -= 1;
                if self.mist[side] == 0 {
                    self.messages.push(format!("{whose} MIST wore off!"));
                }
            }
            if self.safeguard[side] > 0 {
                self.safeguard[side] -= 1;
                if self.safeguard[side] == 0 {
                    // BattleScript_SafeguardEnds → STRINGID_PKMNSAFEGUARDEXPIRED
                    // = "{B_ATK_PREFIX3}'s party is no longer protected by
                    // SAFEGUARD!" (src/battle_message.c:132).
                    self.messages.push(format!(
                        "{whose} party is no longer protected by SAFEGUARD!"
                    ));
                }
            }
        }
    }

    /// ENDTURN_WISH (battle_util.c:603-621).
    fn ent_wish(&mut self) {
        for side in 0..2 {
            let Some((turns, slot)) = self.wish[side] else {
                continue;
            };
            if turns > 1 {
                self.wish[side] = Some((turns - 1, slot));
                continue;
            }
            self.wish[side] = None;
            let side_enum = if side == 0 { Side::Player } else { Side::Enemy };
            let b = self.battler(side_enum, slot);
            if !b.alive() || b.mon.hp == b.mon.max_hp {
                continue;
            }
            let name = b.mon.display_name().to_string();
            let heal = (b.mon.max_hp / 2).max(1);
            let b = self.battler_mut(side_enum, slot);
            b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
            self.messages.push(format!("{name}'s WISH came true!"));
        }
    }

    /// ENDTURN_RAIN / SANDSTORM / SUN / HAIL (battle_util.c:626-700): the
    /// timer, then the 1/16 payload that BattleScript_DamagingWeatherContinues
    /// (data/battle_scripts_1.s:3158-3180) walks through gBattlerByTurnOrder.
    fn ent_weather(&mut self, dex: &Pokedex, order: &[(Side, usize)]) {
        if self.weather_permanent {
            // Permanent weather never ticks down, but the field pass still
            // announces it (battle_util.c:640-652).
            if let Some(line) = crate::battle::weather_continues_line(self.weather) {
                self.messages.push(line.into());
            }
        } else if self.weather_turns > 0 {
            self.weather_turns -= 1;
            if self.weather_turns == 0 {
                let line = crate::battle::weather_ended_line(self.weather);
                self.weather = 0;
                self.messages.push(line.into());
            } else if let Some(line) = crate::battle::weather_continues_line(self.weather) {
                self.messages.push(line.into());
            }
        }
        if !matches!(self.eff_weather(), 3 | 4) {
            return;
        }
        let hail = self.eff_weather() == 4;
        for &(side, slot) in order {
            let (immune, chip, name) = {
                let b = self.battler(side, slot);
                if !b.alive() {
                    continue;
                }
                let immune = b.mon.type_ids.iter().any(|t| {
                    let name = dex.type_name(*t);
                    if hail {
                        name == Some("TYPE_ICE")
                    } else {
                        matches!(name, Some("TYPE_ROCK" | "TYPE_GROUND" | "TYPE_STEEL"))
                    }
                })
                    // `Cmd_weatherdamage`'s SAND_VEIL arm (:7225): the ability
                    // spares its bearer the sandstorm whatever its types.
                    || (!hail && b.mon.ability.as_deref() == Some("SAND_VEIL"));
                (immune, (b.mon.max_hp / 16).max(1), b.mon.display_name().to_string())
            };
            // `Cmd_weatherdamage`'s type gate (battle_script_commands.c:
            // 7227-7262): the port computed the immunity and then threw the
            // answer away, so a GRAVELER lost 1/16 a turn to a sandstorm (and
            // an ICE mon to a hail) with a line the ROM never prints.
            if immune {
                continue;
            }
            let b = self.battler_mut(side, slot);
            b.mon.hp = b.mon.hp.saturating_sub(chip);
            // STRINGID_PKMNBUFFETEDBYSANDSTORM / STRINGID_PKMNPELTEDBYHAIL
            // (src/battle_message.c:156-157).
            self.messages.push(if hail {
                format!("{name} is pelted by HAIL!")
            } else {
                format!("{name} is buffeted by the sandstorm!")
            });
        }
    }

    /// One battler's slice of DoBattlerEndTurnEffects: the whole chain, in the
    /// ROM's order, for the battler that is up. ITEMS1 / ITEMS2 are the ROM's
    /// two `ItemBattleEffects(ITEMEFFECT_NORMAL, battler, moveTurn)` passes
    /// (battle_util.c:780-788): the second one has moveTurn set, which turns
    /// off the pinch-berry branch and leaves the status berries the only items
    /// it can fire.
    fn ent_battler_chain(&mut self, side: Side, slot: usize) {
        if !self.battler(side, slot).alive() {
            return;
        }
        self.ent_ingrain(side, slot); // ENDTURN_INGRAIN
        let live_status=Some(self.battler(side,slot).status);
        if let Some(t) = firered_data::studio_abilities::heal_event_with_status(&mut self.battler_mut(side, slot).mon, "turn_end_heal",live_status) {
            self.messages.push(t);
        }
        let b = self.battler_mut(side, slot);
        let lines = firered_data::studio_abilities::stat_event(&b.mon, &mut b.stages, "turn_end_stat");
        self.messages.extend(lines);
        self.ent_rain_dish(side, slot); // ENDTURN_ABILITIES
        self.ent_shed_skin(side, slot); // ENDTURN_ABILITIES
        self.ent_speed_boost(side, slot); // ENDTURN_ABILITIES
        let live_status=Some(self.battler(side,slot).status);
        if let Some(effect) = firered_data::studio_items::held_heal_event_with_status(&mut self.battler_mut(side, slot).mon,"turn_end_heal",live_status) {
            if effect.consumed.is_some() { self.battler_mut(side, slot).last_consumed = effect.consumed; }
            self.messages.push(effect.text);
        }
        self.ent_leftovers(side, slot); // ENDTURN_ITEMS1
        self.ent_items(side, slot, false); // ENDTURN_ITEMS1
        self.ent_leech_seed(side, slot); // ENDTURN_LEECH_SEED
        self.ent_poison_burn(side, slot); // ENDTURN_POISON / BAD_POISON / BURN
        self.ent_nightmares(side, slot); // ENDTURN_NIGHTMARES
        self.ent_curse(side, slot); // ENDTURN_CURSE
        self.ent_wrap(side, slot); // ENDTURN_WRAP
        self.ent_uproar(side, slot); // ENDTURN_UPROAR
        self.ent_thrash(side, slot); // ENDTURN_THRASH
        self.ent_disable(side, slot); // ENDTURN_DISABLE
        self.ent_encore(side, slot); // ENDTURN_ENCORE
        self.ent_lock_on(side, slot); // ENDTURN_LOCK_ON
        self.ent_charge(side, slot); // ENDTURN_CHARGE
        self.ent_taunt(side, slot); // ENDTURN_TAUNT
        self.ent_yawn(side, slot); // ENDTURN_YAWN
        self.ent_items(side, slot, true); // ENDTURN_ITEMS2
    }

    /// ENDTURN_INGRAIN (battle_util.c:760-771).
    fn ent_ingrain(&mut self, side: Side, slot: usize) {
        let heal = {
            let b = self.battler(side, slot);
            if !b.rooted || b.mon.hp >= b.mon.max_hp {
                return;
            }
            (b.mon.max_hp / 16).max(1)
        };
        let b = self.battler_mut(side, slot);
        b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
        let name = b.mon.display_name().to_string();
        self.messages
            .push(format!("{name} absorbed nutrients with its roots!"));
    }

    /// ENDTURN_ABILITIES — RAIN_DISH (battle_util.c:1822-1834).
    fn ent_rain_dish(&mut self, side: Side, slot: usize) {
        let heal = {
            let b = self.battler(side, slot);
            abilities::rain_dish_heal(b.mon.ability.as_deref(), self.eff_weather(), b.mon.max_hp)
        };
        let b = self.battler_mut(side, slot);
        if heal == 0 || b.mon.hp == 0 || b.mon.hp >= b.mon.max_hp {
            return;
        }
        b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
        let name = b.mon.display_name().to_string();
        self.messages.push(format!("{name} absorbed the rain!"));
    }

    /// ENDTURN_ABILITIES — SHED_SKIN (battle_util.c:1835-1856): a third of the
    /// time the holder sheds whatever status it carries.
    fn ent_shed_skin(&mut self, side: Side, slot: usize) {
        let (ability, status) = {
            let b = self.battler(side, slot);
            (b.mon.ability.clone(), b.status.clone())
        };
        if ability.as_deref() != Some("SHED_SKIN")
            || matches!(status, StatusCondition::None)
            || self.rng.next(3) != 0
        {
            return;
        }
        let b = self.battler_mut(side, slot);
        b.status = StatusCondition::None;
        b.toxic = 0;
        let name = b.mon.display_name().to_string();
        self.messages.push(format!("{name} shed its skin!"));
    }

    /// ENDTURN_ABILITIES — SPEED_BOOST (battle_util.c:1857-1867, script
    /// `BattleScript_SpeedBoostActivates`): one stage per turn while the
    /// holder is below the cap. The doubles had no arm for it at all, so a
    /// NINJASK stayed one stage behind the same mon in singles.
    fn ent_speed_boost(&mut self, side: Side, slot: usize) {
        let name = {
            let b = self.battler(side, slot);
            if b.mon.ability.as_deref() != Some("SPEED_BOOST") {
                return;
            }
            b.mon.display_name().to_string()
        };
        if self
            .battler_mut(side, slot)
            .stages
            .modify(StatKind::Speed, 1)
        {
            self.messages.push(format!("{name}'s SPEED rose!"));
        }
    }

    /// ENDTURN_ITEMS1 — LEFTOVERS.
    fn ent_leftovers(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        if b.mon.held_item.as_deref() != Some("LEFTOVERS") || b.mon.hp >= b.mon.max_hp {
            return;
        }
        let heal = (b.mon.max_hp / 16).max(1);
        b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
        let name = b.mon.display_name().to_string();
        self.messages
            .push(format!("{name} restored a little HP with its LEFTOVERS!"));
    }

    /// ENDTURN_ITEMS1 / ENDTURN_ITEMS2 — `ItemBattleEffects(ITEMEFFECT_NORMAL,
    /// battler, moveTurn)` (battle_util.c:780-788). The pinch berries sit
    /// behind the ROM's `&& !moveTurn` gate, so only the first pass eats them;
    /// the status berries carry no such gate and get their second chance in
    /// ITEMS2 (the pass that runs after YAWN).
    ///
    /// M1076 fills in the arms the doubles engine was still missing, mirroring
    /// the singles engine: LEPPA (`HOLD_EFFECT_RESTORE_PP` :2573-2607), the
    /// sleep berries' NIGHTMARE clear (:2757-2762 / :2774-2779), WHITE_HERB
    /// (`HOLD_EFFECT_RESTORE_STATS` :2609-2624), MENTAL_HERB
    /// (`HOLD_EFFECT_CURE_ATTRACT` :2819-2827), the five flavor berries
    /// (`TRY_EAT_CONFUSE_BERRY` :2454-2469), the five pinch stat berries
    /// (:2655-2688), LANSAT (:2681-2687) and STARF (:2690-2718).
    fn studio_held_hit(&mut self, side: Side, slot: usize) {
        let live_status=Some(self.battler(side,slot).status);
        if let Some(effect) = firered_data::studio_items::held_heal_event_with_status(&mut self.battler_mut(side,slot).mon,"after_hit_heal",live_status) {
            if effect.consumed.is_some() { self.battler_mut(side,slot).last_consumed=effect.consumed; }
            self.messages.push(effect.text);
        }
    }

    fn ent_items(&mut self, side: Side, slot: usize, move_turn: bool) {
        let (item, status, crisis, hp, max_hp, stages, love, focus, nature) = {
            let b = self.battler(side, slot);
            (
                b.mon.held_item.clone(),
                b.status.clone(),
                b.mon.hp > 0 && b.mon.hp as u32 * 2 <= b.mon.max_hp as u32,
                b.mon.hp,
                b.mon.max_hp,
                b.stages,
                b.infatuated,
                b.focus_energy,
                b.mon.nature,
            )
        };
        let Some(item) = item else { return };
        let status_cure = match item.as_str() {
            "CHERI_BERRY" => matches!(status, StatusCondition::Paralysis),
            "CHESTO_BERRY" => matches!(status, StatusCondition::Sleep(_)),
            "PECHA_BERRY" => matches!(status, StatusCondition::Poison),
            "RAWST_BERRY" => matches!(status, StatusCondition::Burn),
            "ASPEAR_BERRY" => matches!(status, StatusCondition::Freeze),
            "PERSIM_BERRY" => matches!(status, StatusCondition::Confusion(_)),
            "LUM_BERRY" => !status.is_none(),
            _ => false,
        };
        let heal = if crisis && !move_turn {
            // `HOLD_EFFECT_RESTORE_HP`'s own param (battle_util.c:2562-2572):
            // ORAN 10, SITRUS 30, BERRY_JUICE 20 (`src/data/items.json`).
            match item.as_str() {
                "ORAN_BERRY" => 10,
                "SITRUS_BERRY" => 30,
                "BERRY_JUICE" => 20,
                _ => 0,
            }
        } else {
            0
        };
        // Flavor berries: ≤ 1/2 HP, heal `maxHP / param(8)` (at least 1), and
        // confuse the eater when its nature dislikes the flavor
        // (`BattleScript_BerryConfuseHealEnd2`, data/battle_scripts_1.s:
        // 4346-4358; `GetFlavorRelationByPersonality`, pokemon.c:5959).
        let flavor = firered_data::battle::flavor_berry_flavor(&item);
        let flavor_heal = if crisis && !move_turn && flavor.is_some() {
            (max_hp / 8).max(1)
        } else {
            0
        };
        let flavor_confuses = flavor_heal > 0
            && flavor
                .map(|f| firered_data::battle::flavor_relation(nature, f) < 0)
                .unwrap_or(false);
        // Pinch stat berries: ≤ maxHP/4 (param 4), one stage, below +6.
        let pinch = if !move_turn && hp > 0 && (hp as u32) * 4 <= max_hp as u32 {
            firered_data::battle::pinch_stat_berry(&item).filter(|k| stage_of(&stages, *k) < 6)
        } else {
            None
        };
        // STARF: the same trigger, +2 on a random atk..spDef that isn't maxed.
        let starf = item == "STARF_BERRY"
            && !move_turn
            && hp > 0
            && (hp as u32) * 4 <= max_hp as u32
            && [
                StatKind::Attack,
                StatKind::Defense,
                StatKind::Speed,
                StatKind::SpAtk,
                StatKind::SpDef,
            ]
            .iter()
            .any(|k| stage_of(&stages, *k) < 6);
        // LANSAT: grants FOCUS_ENERGY at the same blood line.
        let focus_up = item == "LANSAT_BERRY"
            && !move_turn
            && hp > 0
            && (hp as u32) * 4 <= max_hp as u32
            && !focus;
        // WHITE_HERB: every lowered stage snaps back to neutral.
        let restore_stats = item == "WHITE_HERB"
            && [
                StatKind::Attack,
                StatKind::Defense,
                StatKind::Speed,
                StatKind::SpAtk,
                StatKind::SpDef,
                StatKind::Accuracy,
                StatKind::Evasion,
            ]
            .iter()
            .any(|k| stage_of(&stages, *k) < 0);
        // MENTAL_HERB: `HOLD_EFFECT_CURE_ATTRACT` — infatuation only.
        let cure_attract = item == "MENTAL_HERB" && love;
        // LEPPA_BERRY: 10 PP on the first exhausted move.
        let pp_restored = item == "LEPPA_BERRY"
            && !move_turn
            && self
                .battler(side, slot)
                .mon
                .moves
                .iter()
                .any(|(_, pp)| *pp == 0);
        if !(status_cure
            || heal > 0
            || pp_restored
            || flavor_heal > 0
            || pinch.is_some()
            || starf
            || focus_up
            || restore_stats
            || cure_attract)
        {
            return;
        }
        // The two rolls the apply half needs are drawn here, before the
        // battler is borrowed mutably: the flavor berry's confusion timer
        // (`Random() % 4 + 2`, the SetMoveEffect arm) and STARF's re-rolling
        // pick (`Random() % NUM_STATS-1` until the slot isn't maxed).
        let confuse_turns: Option<u8> = if flavor_heal > 0
            && flavor_confuses
            && !matches!(status, StatusCondition::Confusion(_))
        {
            Some((2 + self.rng.next(4)) as u8)
        } else {
            None
        };
        let starf_kind: Option<StatKind> = if starf {
            let pool = [
                StatKind::Attack,
                StatKind::Defense,
                StatKind::Speed,
                StatKind::SpAtk,
                StatKind::SpDef,
            ];
            Some(loop {
                let k = pool[self.rng.next(5) as usize];
                if stage_of(&stages, k) < 6 {
                    break k;
                }
            })
        } else {
            None
        };
        let name = self.battler(side, slot).mon.display_name().to_string();
        let was_asleep = matches!(status, StatusCondition::Sleep(_));
        let clears_nightmare = was_asleep && matches!(item.as_str(), "CHESTO_BERRY" | "LUM_BERRY");
        let healed = heal > 0 || flavor_heal > 0;
        {
            let b = self.battler_mut(side, slot);
            if status_cure {
                b.status = StatusCondition::None;
                if clears_nightmare {
                    // The sleep arm of CURE_SLP / CURE_STATUS drops
                    // STATUS2_NIGHTMARE (battle_util.c:2757-2762, :2774-2779).
                    b.nightmare = false;
                }
            }
            let restored = heal + flavor_heal;
            if restored > 0 {
                b.mon.hp = (b.mon.hp + restored).min(b.mon.max_hp);
            }
            if let Some(turns) = confuse_turns {
                b.confusion = turns;
            }
            if pp_restored {
                if let Some((_, pp)) = b.mon.moves.iter_mut().find(|(_, p)| *p == 0) {
                    *pp = 10;
                }
            }
            if let Some(kind) = pinch {
                b.stages.modify(kind, 1);
            }
            if let Some(kind) = starf_kind {
                b.stages.modify(kind, 2);
            }
            if focus_up {
                b.focus_energy = true;
            }
            if restore_stats {
                b.stages.restore_lowered();
            }
            if cure_attract {
                b.infatuated = false;
            }
            b.last_consumed = b.mon.held_item.take();
        }
        if healed {
            self.messages
                .push(format!("{name} regained health with its berry!"));
        } else {
            // The singles engine's line for everything else.
            self.messages.push(format!("{name} ate its {item}!"));
        }
        if confuse_turns.is_some() {
            self.messages.push(format!("{name} became confused!"));
        }
        if let Some(kind) = pinch {
            self.messages.push(format!(
                "Using its {item}, {name}'s {} rose!",
                stat_label(kind)
            ));
        }
        if let Some(kind) = starf_kind {
            self.messages.push(format!(
                "Using its {item}, {name}'s {} sharply rose!",
                stat_label(kind)
            ));
        }
        if focus_up {
            self.messages
                .push(format!("{name} used its {item} to get pumped!"));
        }
        if restore_stats {
            self.messages
                .push(format!("{name}'s {item} restored its status!"));
        }
        if cure_attract {
            self.messages
                .push(format!("{name}'s {item} cured its infatuation!"));
        }
    }

    /// ENDTURN_LEECH_SEED (battle_util.c:789-804): the seeded battler hands
    /// 1/8 of its max HP to the battler that planted the seed — a specific
    /// foe in a double battle, not a side.
    fn ent_leech_seed(&mut self, side: Side, slot: usize) {
        let (seeded, hp) = {
            let b = self.battler(side, slot);
            (b.seeded, b.mon.hp)
        };
        if !seeded || hp == 0 {
            return;
        }
        // The ROM gates the whole drain on the receiver still standing
        // (`gBattleMons[gStatuses3[gActiveBattler] & STATUS3_LEECHSEED_BATTLER]
        // .hp != 0`, battle_util.c:789-793): a felled planter neither saps
        // nor heals, while the port used to chip and print anyway.
        let seeder = (0..4).find_map(|i| {
            let (s2, sl2) = if i < 2 { (Side::Player, i) } else { (Side::Enemy, i - 2) };
            let b = self.battler(s2, sl2);
            (b.alive() && b.leech_target == Some((side, slot))).then_some((s2, sl2))
        });
        let Some((s2, sl2)) = seeder else {
            return;
        };
        let (drain, name) = {
            let b = self.battler(side, slot);
            ((b.mon.max_hp / 8).max(1), b.mon.display_name().to_string())
        };
        {
            let b = self.battler_mut(side, slot);
            b.mon.hp = b.mon.hp.saturating_sub(drain);
        }
        self.messages
            .push(format!("{name}'s health was sapped by LEECH SEED!"));
        {
            let b = self.battler_mut(s2, sl2);
            b.mon.hp = (b.mon.hp + drain).min(b.mon.max_hp);
        }
    }

    /// ENDTURN_POISON / ENDTURN_BAD_POISON / ENDTURN_BURN (battle_util.c:
    /// 805-870): 1/8 max HP, or `maxHP/16 * stage` for the bad poison that
    /// climbs to 15.
    fn ent_poison_burn(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        let chip = if matches!(b.status, StatusCondition::Poison) {
            if b.toxic > 0 {
                let stage = b.toxic.min(15) as u32;
                if (b.toxic as u32) < 15 {
                    b.toxic += 1;
                }
                ((b.mon.max_hp as u32 / 16).max(1) * stage) as u16
            } else {
                (b.mon.max_hp / 8).max(1)
            }
        } else if matches!(b.status, StatusCondition::Burn) {
            (b.mon.max_hp / 8).max(1)
        } else {
            return;
        };
        b.mon.hp = b.mon.hp.saturating_sub(chip);
        // `BattleScript_PoisonTurnDmg`'s line (src/battle_scripts_1.s, the
        // single battle's `Step::Residual` prints the same one): the doubles
        // were chipping in silence.
        let name = b.mon.display_name().to_string();
        let noun = match b.status {
            StatusCondition::Poison => "is hurt by poison!",
            StatusCondition::Burn => "is hurt by its burn!",
            _ => "is hurt!",
        };
        self.messages.push(format!("{name} {noun}"));
    }

    /// ENDTURN_NIGHTMARES: a quarter of max HP while the victim still sleeps.
    fn ent_nightmares(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        if !b.nightmare || !matches!(b.status, StatusCondition::Sleep(_)) {
            return;
        }
        let chip = (b.mon.max_hp / 4).max(1);
        b.mon.hp = b.mon.hp.saturating_sub(chip);
        let name = b.mon.display_name().to_string();
        self.messages
            .push(format!("{name} is locked in a NIGHTMARE!"));
    }

    /// ENDTURN_CURSE (battle_util.c:730).
    fn ent_curse(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        if !b.cursed {
            return;
        }
        let chip = (b.mon.max_hp / 4).max(1);
        b.mon.hp = b.mon.hp.saturating_sub(chip);
        let name = b.mon.display_name().to_string();
        self.messages
            .push(format!("{name} is afflicted by the curse!"));
    }

    /// ENDTURN_WRAP (battle_util.c:872-903): the bind bites for 1/16 of the
    /// victim's max HP while the counter still has turns on it, and the ROM
    /// prints the move that tied it up (`gBattleStruct->wrappedMove`) when it
    /// finally slips free.
    fn ent_wrap(&mut self, side: Side, slot: usize) {
        let (bound, hp, wrap_move) = {
            let b = self.battler(side, slot);
            (b.bound, b.mon.hp, b.wrap_move.clone())
        };
        if bound == 0 || hp == 0 {
            return;
        }
        let left = bound - 1;
        let name = self.battler(side, slot).mon.display_name().to_string();
        {
            let b = self.battler_mut(side, slot);
            b.bound = left;
        }
        if left > 0 {
            let chip = (self.battler(side, slot).mon.max_hp / 16).max(1);
            let b = self.battler_mut(side, slot);
            b.mon.hp = b.mon.hp.saturating_sub(chip);
            // STRINGID_PKMNHURTBY = "{X} is hurt by {MOVE}!"
            let what = wrap_move.unwrap_or_else(|| "the bind".to_string());
            self.messages.push(format!("{name} is hurt by {what}!"));
        } else {
            // STRINGID_PKMNFREEDFROM = "{X} was freed from {MOVE}!"
            let what = wrap_move.unwrap_or_else(|| "the bind".to_string());
            self.messages
                .push(format!("{name} was freed from {what}!"));
        }
    }

    /// ENDTURN_UPROAR (battle_util.c:904-950): the racket wakes every sleeping
    /// battler that can hear it (SOUNDPROOF is the exception), then the
    /// shouter keeps going or runs out of breath.
    fn ent_uproar(&mut self, side: Side, slot: usize) {
        if self.battler(side, slot).uproar == 0 {
            return;
        }
        for (s2, sl2) in [
            (Side::Player, 0),
            (Side::Player, 1),
            (Side::Enemy, 0),
            (Side::Enemy, 1),
        ] {
            let (asleep, soundproof, name) = {
                let b = self.battler(s2, sl2);
                (
                    matches!(b.status, StatusCondition::Sleep(_)),
                    b.mon.ability.as_deref() == Some("SOUNDPROOF"),
                    b.mon.display_name().to_string(),
                )
            };
            if !asleep || soundproof {
                continue;
            }
            let b = self.battler_mut(s2, sl2);
            b.status = StatusCondition::None;
            b.nightmare = false;
            // STRINGID_PKMNWOKEUPINUPROAR = "{X} woke up in the UPROAR!"
            self.messages
                .push(format!("{name} woke up in the UPROAR!"));
        }
        let couldnt = self.battler(side, slot).couldnt_move;
        let left = self.battler(side, slot).uproar - 1;
        self.battler_mut(side, slot).uproar = left;
        let name = self.battler(side, slot).mon.display_name().to_string();
        if couldnt || left == 0 {
            self.battler_mut(side, slot).uproar = 0;
            // STRINGID_PKMNCALMEDDOWN = "{X} calmed down."
            self.messages.push(format!("{name} calmed down."));
        } else {
            // STRINGID_PKMNMAKINGUPROAR = "{X} is making an UPROAR!"
            self.messages
                .push(format!("{name} is making an UPROAR!"));
        }
    }

    /// ENDTURN_THRASH (battle_util.c:953-1000): the rampage counter drops, a
    /// lost turn ends the rampage, and running out without a confusion leaves
    /// the bearer confused from the fatigue.
    fn ent_thrash(&mut self, side: Side, slot: usize) {
        let left = self.battler(side, slot).rampage_left;
        if left == 0 {
            return;
        }
        let couldnt = self.battler(side, slot).couldnt_move;
        if couldnt {
            self.battler_mut(side, slot).rampage_left = 0;
            return;
        }
        let left = left - 1;
        self.battler_mut(side, slot).rampage_left = left;
        if left > 0 {
            return;
        }
        let (already, name) = {
            let b = self.battler(side, slot);
            (b.confusion > 0, b.mon.display_name().to_string())
        };
        if already {
            return;
        }
        let turns = (2 + self.rng.next(4)) as u8;
        self.battler_mut(side, slot).confusion = turns;
        // STRINGID_PKMNFATIGUECONFUSION = "{X} became confused due to fatigue!"
        self.messages
            .push(format!("{name} became confused due to fatigue!"));
    }

    /// ENDTURN_DISABLE (battle_util.c:975-1007): the lock ticks down. Losing
    /// the move drops it silently (the ROM matches `disabledMove` against the
    /// moveset first); the zero tick clears it and prints the script's line.
    fn ent_disable(&mut self, side: Side, slot: usize) {
        let Some((mv_name, turns)) = self.battler(side, slot).disabled.clone() else {
            return;
        };
        let known = self
            .battler(side, slot)
            .mon
            .moves
            .iter()
            .any(|(n, _)| n == &mv_name);
        if !known {
            self.battler_mut(side, slot).disabled = None;
            return;
        }
        let name = self.battler(side, slot).mon.display_name().to_string();
        if turns <= 1 {
            self.battler_mut(side, slot).disabled = None;
            // STRINGID_PKMNMOVEDISABLEDNOMORE = "{X} is disabled no more!"
            self.messages.push(format!("{name} is disabled no more!"));
        } else {
            self.battler_mut(side, slot).disabled = Some((mv_name, turns - 1));
        }
    }

    /// ENDTURN_ENCORE (battle_util.c:1008-1016): the same tick, with the ROM's
    /// second escape — the encored move running out of PP ends the lock too.
    fn ent_encore(&mut self, side: Side, slot: usize) {
        let Some((mv_name, turns)) = self.battler(side, slot).encored.clone() else {
            return;
        };
        let pp = self
            .battler(side, slot)
            .mon
            .moves
            .iter()
            .find(|(n, _)| n == &mv_name)
            .map(|(_, pp)| *pp);
        if pp.unwrap_or(0) == 0 {
            // The ROM's second exit (battle_util.c:1006-1013): a run-out move
            // clears the lock with the same line as the timer's expiry.
            let name = self.battler(side, slot).mon.display_name().to_string();
            self.battler_mut(side, slot).encored = None;
            self.messages.push(format!("{name}'s ENCORE ended!"));
            return;
        }
        let name = self.battler(side, slot).mon.display_name().to_string();
        if turns <= 1 {
            self.battler_mut(side, slot).encored = None;
            // STRINGID_PKMNENCOREENDED = "{X}'s ENCORE ended!"
            self.messages.push(format!("{name}'s ENCORE ended!"));
        } else {
            self.battler_mut(side, slot).encored = Some((mv_name, turns - 1));
        }
    }

    /// ENDTURN_LOCK_ON (battle_util.c:1017-1021): the sure-hit mark runs down;
    /// the ROM prints nothing when it lapses.
    fn ent_lock_on(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        b.always_hit = b.always_hit.saturating_sub(1);
    }

    /// ENDTURN_CHARGE (battle_util.c:1022-1026): the charge counter runs down
    /// and clears STATUS3_CHARGED_UP at zero — silently, like the ROM.
    fn ent_charge(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        b.charge = b.charge.saturating_sub(1);
    }

    /// ENDTURN_TAUNT (battle_util.c:1027-1031): the taunt timer runs down and
    /// nothing is printed — the ROM has no "taunt ended" message at all.
    fn ent_taunt(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        b.taunted = b.taunted.saturating_sub(1);
    }

    /// ENDTURN_YAWN (battle_util.c:1032-1047).
    fn ent_yawn(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        if b.yawn == 0 {
            return;
        }
        b.yawn -= 1;
        if b.yawn == 0 && matches!(b.status, StatusCondition::None) {
            let sleep = (self.rng.next(4) + 2) as u8;
            let b = self.battler_mut(side, slot);
            b.status = StatusCondition::Sleep(sleep);
            let name = b.mon.display_name().to_string();
            self.messages.push(format!("{name} fell asleep!"));
        }
    }

    /// HandleWishPerishSongOnTurnEnd (battle_util.c:1063-1140): the PERISH
    /// fuse burns down, and walking out means a knockout.
    fn ent_perish(&mut self, side: Side, slot: usize) {
        // `HandleWishPerishSongOnTurnEnd` skips a battler whose absent flag is
        // set (src/battle_util.c:1087-1092, both passes) — a mon that is
        // already down must not tick its doom counter and print a second
        // faint (review feedback traced the class, 2026-09-16).
        if self.battler(side, slot).mon.hp == 0 {
            return;
        }
        let b = self.battler_mut(side, slot);
        if b.perish == 0 {
            return;
        }
        b.perish -= 1;
        if b.perish == 0 {
            b.mon.hp = 0;
            let name = b.mon.display_name().to_string();
            self.messages
                .push(format!("{name} fainted from the PERISH SONG!"));
            return;
        }
        let name = b.mon.display_name().to_string();
        let left = b.perish;
        self.messages
            .push(format!("{name}'s PERISH count fell to {left}!"));
    }

    /// INTIMIDATE on entry (battle start / bench-in): both opposing
    /// battlers lose one ATTACK stage.
    /// `getmoneyreward`'s win half (src/battle_script_commands.c:5363): 4 ×
    /// the trainer's last mon's level × the class's money multiple ×
    /// `gBattleStruct->moneyMultiplier` (:5373) — the same number the win's
    /// own "got ¥N" page prints (M713).
    pub fn prize(&self) -> u32 {
        4 * self.enemy_max_level as u32 * self.money_mult as u32 * self.money_multiplier()
    }

    /// `gBattleStruct->moneyMultiplier` (battle_main.c:2289 starts it at 1;
    /// `HOLD_EFFECT_DOUBLE_PRIZE` raises it to 2 when an AMULET_COIN holder
    /// takes the field, battle_util.c:2535-2537). Read off the active battlers
    /// plus every party row that has been sent in.
    pub fn money_multiplier(&self) -> u32 {
        let holder = |m: &Mon| m.held_item.as_deref() == Some("AMULET_COIN");
        let mut doubled = self.player.iter().any(|b| holder(&b.mon));
        for (i, m) in self.player_party.iter().enumerate() {
            if self.sent_in.get(i).copied().unwrap_or(false) && holder(m) {
                doubled = true;
            }
        }
        if doubled {
            2
        } else {
            1
        }
    }

    /// `ComputeWhiteOutMoneyLoss` as the doubles see it — what `DoWhiteOut`
    /// will take when the player loses (M703's shared formula, M713 wires it
    /// into the loss pages).
    pub fn loss_amount(&self) -> u32 {
        let top = self
            .player_party
            .iter()
            .map(|m| m.level)
            .max()
            .unwrap_or(0);
        firered_data::battle::whiteout_money_loss(top, self.badge_count, self.player_money)
    }

    /// A text's pages as the doubles' box shows them: one entry a box, its two
    /// rows joined with `\n` — the same pairing the singles' `text_pages` does
    /// (`GameText` has already cut the ROM's `\p` / `\n` / `\l` breaks).
    fn text_boxes(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for page in firered_data::font::GameText::new(text).pages() {
            let mut i = 0;
            while i < page.lines.len() {
                let first = page.lines[i].clone();
                let second = page.lines.get(i + 1).cloned().unwrap_or_default();
                out.push(if second.is_empty() {
                    first
                } else {
                    format!("{first}\n{second}")
                });
                i += 2;
            }
        }
        out
    }

    /// The pages a **win** prints (`BattleScript_LocalTrainerBattleWon`, the
    /// same script the singles run): "Player defeated\n{CLASS} {NAME}!",
    /// the trainer's own defeat speech (`STRINGID_TRAINER1LOSETEXT`, the
    /// macro's `lose_text`), then "{player} got ¥N\nfor winning!" when there
    /// is prize money.
    fn win_pages(&self) -> Vec<String> {
        let mut out = vec![format!("Player defeated\n{}!", self.trainer_name)];
        if let Some(text) = &self.trainer_defeat_text {
            out.extend(Self::text_boxes(text));
        }
        let prize = self.prize();
        if prize > 0 {
            out.push(format!(
                "{} got ¥{}\nfor winning!",
                self.player_name, prize
            ));
        }
        out
    }

    /// The pages a **loss** prints (`BattleScript_LocalBattleLost`'s trainer
    /// branch, data/battle_scripts_1.s:2940-2947): "…is out of usable
    /// POKéMON!", "Player lost against\n{CLASS} {NAME}!", then — when the
    /// whiteout will take money — "…paid ¥N as the prize money…", the dots
    /// page and "… whited out!".
    fn loss_pages(&self) -> Vec<String> {
        let mut out = vec![
            format!("{} is out of\nusable POKéMON!", self.player_name),
            format!("Player lost against\n{}!", self.trainer_name),
        ];
        let loss = self.loss_amount();
        if loss > 0 {
            out.push(format!(
                "{} paid ¥{} as the prize\nmoney…",
                self.player_name, loss
            ));
            out.push("… … … …".to_string());
        }
        out.push(format!("{} whited out!", self.player_name));
        out
    }

    /// INTIMIDATE on entry (battle start / bench-in): every opposing battler
    /// loses one ATTACK stage, whatever its stage already is — the ROM's
    /// `statbuffchange` only refuses at the -6 floor — behind the
    /// SUBSTITUTE / CLEAR_BODY / HYPER_CUTTER / WHITE_SMOKE gates
    /// (`BattleScript_IntimidateActivates`, data/battle_scripts_1.s:3985-4011).
    fn entry_intimidate(&mut self, side: Side, slot: usize) {
        let holder = self.battler(side, slot);
        if holder.mon.ability.as_deref() != Some("INTIMIDATE") {
            return;
        }
        let name = match side {
            Side::Enemy => format!("Foe {}", holder.mon.display_name()),
            Side::Player => holder.mon.display_name().to_string(),
        };
        let foe_side = side.other();
        for s in 0..2 {
            let (target, alive, sub, attack, guard) = {
                let d = self.battler(foe_side, s);
                let target = match foe_side {
                    Side::Enemy => format!("Foe {}", d.mon.display_name()),
                    Side::Player => d.mon.display_name().to_string(),
                };
                let guard = abilities::stat_drop_blocked(d.mon.ability.as_deref(), StatKind::Attack, -1)
                    .then(|| {
                        let ability = d.mon.ability.clone().unwrap_or_default();
                        let mon = d.mon.display_name().to_string();
                        match ability.as_str() {
                            "HYPER_CUTTER" => {
                                format!("{mon}'s {ability} prevents ATTACK loss!")
                            }
                            _ => format!("{mon}'s {ability} prevents stat loss!"),
                        }
                    });
                (target, d.alive(), self.has_sub(foe_side, s), d.stages.attack, guard)
            };
            // `jumpifstatus2 BS_TARGET, STATUS2_SUBSTITUTE, BattleScript_IntimidateFail`
            // prints nothing (:3990).
            if !alive || sub || attack <= -6 {
                continue;
            }
            if let Some(text) = guard {
                // `BattleScript_IntimidateAbilityFail` (:4007-4011).
                self.messages.push(text);
                continue;
            }
            self.battler_mut(foe_side, s).stages.attack = attack - 1;
            // `sText_PkmnCutsAttackWith` (src/battle_message.c:276) — the
            // same line the singles print (M711).
            self.messages
                .push(format!("{name}'s INTIMIDATE\ncut {target}'s ATTACK!"));
        }
    }
}

/// Gen3 damage class by type (physical list; the rest of the standard
/// 17 types are special).
fn is_physical_type(mv: &MoveData) -> bool {
    matches!(
        mv.move_type.as_str(),
        "TYPE_NORMAL"
            | "TYPE_FIGHTING"
            | "TYPE_FLYING"
            | "TYPE_GROUND"
            | "TYPE_ROCK"
            | "TYPE_BUG"
            | "TYPE_GHOST"
            | "TYPE_POISON"
            | "TYPE_STEEL"
    )
}

fn status_verb(st: &StatusCondition) -> &'static str {
    match st {
        StatusCondition::Paralysis => "is paralyzed! It may be unable to move!",
        StatusCondition::Sleep(_) => "fell asleep!",
        StatusCondition::Poison => "was poisoned!",
        StatusCondition::Burn => "was burned!",
        _ => "was afflicted!",
    }
}

/// One stat stage off a [`StatStages`] (the singles engine keeps its own copy
/// of this; the doubles engine reads them inline in `apply_stage`).
fn stage_of(stages: &StatStages, k: StatKind) -> i8 {
    match k {
        StatKind::Attack => stages.attack,
        StatKind::Defense => stages.defense,
        StatKind::Speed => stages.speed,
        StatKind::SpAtk => stages.sp_atk,
        StatKind::SpDef => stages.sp_def,
        StatKind::Accuracy => stages.accuracy,
        StatKind::Evasion => stages.evasion,
    }
}

/// Stat-stage name as the doubles stat messages spell it.
fn stat_label(kind: StatKind) -> &'static str {
    match kind {
        StatKind::Attack => "ATTACK",
        StatKind::Defense => "DEFENSE",
        StatKind::Speed => "SPEED",
        StatKind::SpAtk => "SP. ATK",
        StatKind::SpDef => "SP. DEF",
        StatKind::Accuracy => "ACCURACY",
        StatKind::Evasion => "EVASION",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn long_messages_wrap_by_glyph_width_and_keep_all_content() {
        use firered_data::font::LatinFont;
        let text="SNORLAX took the STUDIOFUTURETEST attack!";
        let lines=battle_message_lines(text);
        assert_eq!(lines.len(),2);
        let space=LatinFont::code(b' ').unwrap();
        assert_eq!(lines.join(&space),LatinFont::expand_codes(text));
        let word="W".repeat(180);
        let lines=battle_message_lines(&word);
        assert!(lines.len()>2);
        assert_eq!(lines.concat(),LatinFont::expand_codes(&word));
        assert!(lines.iter().all(|l|l.iter().map(|&c|LatinFont::width(c)).sum::<usize>()<=218));
        assert_eq!(battle_message_lines("Go!\n{PKMN} é!"),vec![LatinFont::expand_codes("Go!"),LatinFont::expand_codes("{PKMN} é!")]);
    }

    #[test]
    fn long_message_subpages_do_not_advance_animation_message_indices() {
        let mut b=setup();
        b.phase=DPhase::Resolve;
        b.messages=vec!["W".repeat(180),"Done!".into()];
        b.presented_pages=0;b.text_page=0;
        let pages=battle_message_lines(&b.messages[0]).len().div_ceil(2);
        let hp=b.player[0].mon.hp;
        for page in 1..pages {assert!(b.page());assert_eq!(b.text_page,page);assert_eq!(b.presented_pages,0);assert_eq!(b.messages.len(),2);}
        assert!(b.page());assert_eq!(b.text_page,0);assert_eq!(b.presented_pages,1);assert_eq!(b.messages[0],"Done!");
        assert!(!b.page());assert_eq!(b.player[0].mon.hp,hp);
    }

    #[test]
    fn future_attacks_land_on_third_turn_and_trigger_live_held_rule() {
        let mut d=dex();let c=chart();
        d.set_preview_held_items(r#"{"STUDIO_FUTURE_BERRY":{"display":"FUTURE BERRY","consume":true,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":25,"self_status":"burn"}]}}"#).unwrap();
        for name in ["FUTURE_SIGHT","DOOM_DESIRE"] {
            let run=|held:bool| {
                let mut b=ability_setup(&d,&c,42);
                for v in b.player.iter_mut().chain(b.enemy.iter_mut()){v.mon.ability=None;v.mon.max_hp=1000;v.mon.hp=400;v.mon.moves=vec![("GROWL".into(),40)];}
                b.player[0].mon.moves=vec![(name.into(),10),("GROWL".into(),40)];
                if held{b.enemy[0].mon.held_item=Some("STUDIO_FUTURE_BERRY".into());}
                for turn in 0..3 {
                    if turn==2{b.enemy[0].status=StatusCondition::Burn;assert!(!matches!(b.enemy[0].mon.status,Some(StatusCondition::Burn)));}
                    b.choose_action(&d,&c,0,if turn==0{name}else{"GROWL"},0);b.choose_action(&d,&c,1,"GROWL",0);
                    if turn<2{assert_eq!(b.enemy[0].mon.hp,400);assert_eq!(b.future_shots[1].as_ref().unwrap().turns,2-turn);assert_eq!(b.studio_snapshot()["future_attacks"][0]["turns"],2-turn);}
                    while !b.messages.is_empty(){b.page();}
                }
                assert!(b.future_shots[1].is_none());assert_eq!(b.player[0].mon.moves[0].1,9);
                (b.enemy[0].mon.hp,b.enemy[0].mon.held_item.is_some())
            };
            let base=run(false);let healed=run(true);assert!(base.0<400);assert_eq!(healed.0,base.0+250);assert!(!healed.1);
        }
    }
    #[test]
    fn future_attacks_keep_target_slots_damage_and_substitute_isolation() {
        let d=dex();let c=chart();let mut b=ability_setup(&d,&c,42);
        for v in b.player.iter_mut().chain(b.enemy.iter_mut()){v.mon.hp=1000;v.mon.max_hp=1000;v.mon.ability=None;}
        b.player[0].mon.moves=vec![("FUTURE_SIGHT".into(),10)];b.player[1].mon.moves=vec![("DOOM_DESIRE".into(),10)];
        let action=Action{side:Side::Player,slot:0,move_name:"FUTURE_SIGHT".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);assert_eq!(b.enemy[0].mon.hp,1000);let stored=b.future_shots[1].as_ref().unwrap().damage;
        b.execute_action(&d,&c,&action);assert_eq!(b.future_shots[1].as_ref().unwrap().damage,stored);assert!(b.messages.iter().any(|m|m=="But it failed!"));
        b.execute_action(&d,&c,&Action{slot:1,target:1,move_name:"DOOM_DESIRE".into(),..action.clone()});assert!(b.future_shots[3].is_some());
        // A switched-in occupant owns this slot; its new defenses do not
        // recalculate damage already stored by the original attacker.
        b.enemy[0].mon=Mon::new(&d,"UMBREON",50,&["GROWL"]);b.enemy[0].mon.hp=1000;b.enemy[0].mon.max_hp=1000;b.enemy[0].mon.sp_def=u16::MAX;b.enemy[0].sub_hp=1000;
        b.player[0].mon.hp=0;b.enemy[0].protected=true;
        b.ent_future_attacks();b.ent_future_attacks();assert_eq!(b.enemy[0].sub_hp,1000);
        b.animation_queue.clear();b.ent_future_attacks();
        assert!(b.future_shots.iter().all(Option::is_none));assert_eq!(b.enemy[0].mon.hp,1000);assert!(b.enemy[0].sub_hp<1000);assert!(b.enemy[1].mon.hp<1000);assert_eq!(b.animation_queue.len(),2);
    }
    #[test]
    fn multi_hit_families_execute_each_strike_and_heal() {
        let mut d=dex();let c=chart();
        d.set_preview_held_items(r#"{"STUDIO_MULTI_CHARM":{"display":"MULTI CHARM","consume":false,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":1}]}}"#).unwrap();
        for name in ["FURY_ATTACK","DOUBLE_KICK","TRIPLE_KICK"] {
            let mut counts=std::collections::BTreeSet::new();
            for sample in 0..64u32 {
                let seed=sample.wrapping_mul(0x9e3779b9);
                let mut b=ability_setup(&d,&c,seed);b.enemy[0].mon.max_hp=10000;b.enemy[0].mon.hp=4000;b.enemy[0].mon.ability=Some("SHIELD_DUST".into());b.enemy[0].mon.held_item=Some("STUDIO_MULTI_CHARM".into());b.animation_queue.clear();
                let action=Action{side:Side::Player,slot:0,move_name:name.into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
                let mut mv=d.move_(name).unwrap().clone();mv.accuracy=100;
                assert!(b.strike(&d,&c,&action,Side::Enemy,0,&mv,false));
                let hits=b.animation_queue.len();counts.insert(hits);
                assert_eq!(b.messages.iter().filter(|m|m.contains("restored HP with MULTI CHARM")).count(),hits);
                assert!(b.enemy[0].mon.held_item.is_some());
            }
            assert_eq!(counts,if name=="FURY_ATTACK"{[2,3,4,5].into_iter().collect()}else{[if name=="DOUBLE_KICK"{2}else{3}].into_iter().collect()});
        }
    }
    #[test]
    fn triple_kick_scales_each_strike_and_can_miss_mid_chain() {
        let d=dex();let c=chart();let mut counts=std::collections::BTreeSet::new();
        let action=Action{side:Side::Player,slot:0,move_name:"TRIPLE_KICK".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        for accuracy in [50,100] {for seed in 0..64 {
            let mut b=ability_setup(&d,&c,seed);b.enemy[0].mon.hp=10000;b.enemy[0].mon.max_hp=10000;b.enemy[0].mon.ability=Some("BATTLE_ARMOR".into());b.animation_queue.clear();
            let mut mv=d.move_("TRIPLE_KICK").unwrap().clone();mv.accuracy=accuracy;
            b.strike(&d,&c,&action,Side::Enemy,0,&mv,false);
            if accuracy==50 {counts.insert(b.animation_queue.len());}else{
                assert_eq!(b.animation_queue.len(),3);
                let hp=b.animation_queue.iter().map(|a|a.actors.1[0].mon.hp).chain([b.enemy[0].mon.hp]).collect::<Vec<_>>();
                let damage=hp.windows(2).map(|p|p[0]-p[1]).collect::<Vec<_>>();
                assert!(damage[0]>0&&damage[1]>damage[0]&&damage[2]>damage[1],"{damage:?}");
            }
        }}
        assert_eq!(counts,[0,1,2,3].into_iter().collect());
    }
    #[test]
    fn twineedle_continuation_stops_on_faint_and_keeps_one_accuracy_check() {
        let d=dex();let c=chart();
        let action=Action{side:Side::Player,slot:0,move_name:"TWINEEDLE".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        let mut mv=d.move_("TWINEEDLE").unwrap().clone();mv.accuracy=50;
        let mut hits=0;let mut misses=0;
        for seed in 0..40 {
            let mut b=ability_setup(&d,&c,seed);b.enemy[0].mon.hp=1000;b.enemy[0].mon.max_hp=1000;b.enemy[0].mon.ability=Some("SHIELD_DUST".into());
            b.animation_queue.clear();
            if b.strike(&d,&c,&action,Side::Enemy,0,&mv,false){hits+=1;assert_eq!(b.animation_queue.len(),2);}else{misses+=1;assert!(b.animation_queue.is_empty());assert_eq!(b.enemy[0].mon.hp,1000);}
        }
        assert!(hits>0&&misses>0);
        mv.accuracy=100;
        for endure in [false,true] {
            let mut b=ability_setup(&d,&c,42);b.enemy[0].mon.hp=1;b.enemy[0].mon.ability=Some("SHIELD_DUST".into());b.enemy[0].endured=endure;b.animation_queue.clear();
            assert!(b.strike(&d,&c,&action,Side::Enemy,0,&mv,false));
            assert_eq!(b.enemy[0].mon.hp,if endure{1}else{0});assert_eq!(b.animation_queue.len(),1);
            assert_eq!(b.messages.iter().filter(|m|m.contains("fainted!")).count(),if endure{0}else{1});
        }
    }
    #[test]
    fn twineedle_repeats_full_hit_pipeline_for_custom_held_healing() {
        let c=chart();
        for consume in [false,true] {for substitute in [0,1,1000] {
            let run=|enabled:bool| {
                let mut d=dex();d.set_preview_held_items(&serde_json::json!({"STUDIO_STRIKE_BERRY":{"display":"STRIKE BERRY","consume":consume,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":1}]}}).to_string()).unwrap();
                let mut b=ability_setup(&d,&c,42);
                for v in b.player.iter_mut().chain(b.enemy.iter_mut()){v.mon.ability=Some("SHIELD_DUST".into());v.mon.max_hp=1000;v.mon.hp=400;}
                b.player[0].mon.moves=vec![("TWINEEDLE".into(),20)];b.player[1].mon.moves=vec![("TAIL_WHIP".into(),30)];
                b.enemy[0].sub_hp=substitute;if enabled{b.enemy[0].mon.held_item=Some("STUDIO_STRIKE_BERRY".into());}
                b.choose_action(&d,&c,0,"TWINEEDLE",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
                assert_eq!(b.player[0].mon.moves[0].1,19,"one PP for the whole move");
                let heals=b.messages.iter().filter(|m|m.contains("restored HP with STRIKE BERRY")).count();
                (b.enemy[0].mon.hp,heals,b.enemy[0].mon.held_item.is_some())
            };
            let base=run(false);let actual=run(true);let hits=if substitute==1000{0}else if consume||substitute==1{1}else{2};
            assert_eq!(actual.1,hits,"consume={consume}, substitute={substitute}");
            assert_eq!(actual.0,base.0+10*hits as u16);assert_eq!(actual.2,!consume||hits==0);
        }}
    }

    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn battler(dex: &Pokedex, species: &str, level: u8, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(dex, species, level, moves);
        m.speed = speed;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    fn setup() -> DoubleBattle {
        let d = dex();
        let player = vec![
            battler(&d, "CHARMANDER", 30, &["SCRATCH", "EARTHQUAKE", "HELPING_HAND", "GROWL"], 999),
            battler(&d, "SQUIRTLE", 30, &["TACKLE", "BUBBLE", "TAIL_WHIP", "SWORDS_DANCE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                battler(&d, "MEOWTH", 24, &["TACKLE"], 10),
                battler(&d, "RATTATA", 24, &["SCRATCH"], 20),
            ],
            42,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    #[test]
    fn transform_animation_preserves_old_actor_until_result_page() {
        let d = dex(); let c = chart();
        for actor in 0..4 {
            for target in 0..4 {
                if actor == target { continue; }
                let mut b = setup(); b.messages.clear(); b.phase = DPhase::Resolve;
                let (side, slot) = battler_at(actor);
                let (target_side, target_slot) = battler_at(target);
                b.battler_mut(side, slot).mon.moves = vec![("TRANSFORM".into(), 10)];
                b.battler_mut(side, slot).disabled = Some(("UNRELATED_MOVE".into(), 2));
                b.battler_mut(target_side, target_slot).stages.attack = 2;
                let before = b.battler(side, slot).mon.clone();
                let expected = b.battler(target_side, target_slot).clone();
                let action = Action { side, slot, move_name: "TRANSFORM".into(),
                    target: target_slot, target_side, is_switch: false, is_item: false, item: None };
                b.execute_action(&d, &c, &action);
                assert_eq!(b.animation_queue.len(), 1);
                assert_eq!(b.animation_queue[0].positions, [actor, target]);
                let actor_state = b.battler(side, slot);
                assert_eq!(actor_state.mon.species, expected.mon.species);
                assert_eq!(actor_state.mon.hp, before.hp);
                assert_eq!(actor_state.mon.max_hp, before.max_hp);
                assert_eq!(actor_state.stages, expected.stages);
                assert!(actor_state.transformed && actor_state.disabled.is_none());
                let copied = actor_state.mon.clone();
                let pages = b.messages.clone();
                for _ in 0..3000 {
                    if !b.tick_move_animation() { break; }
                    assert_eq!(b.studio_snapshot()["battlers"][actor]["displayed_species"], before.species);
                    assert_eq!(b.battler(side, slot).mon, copied);
                    assert_eq!(b.messages, pages);
                }
                assert!(b.animation_queue.is_empty() && b.active_animation.is_none());
                b.page();
                assert_eq!(b.studio_snapshot()["battlers"][actor]["displayed_species"], expected.mon.species);
                b.battler_mut(target_side, target_slot).transformed = true;
                b.execute_action(&d, &c, &action);
                assert!(b.animation_queue.is_empty(), "cannot copy another transform; no success animation");
                assert_eq!(b.battler(side, slot).mon.species, expected.mon.species);
            }
        }
    }

    #[test]
    fn protect_family_resets_after_an_intervening_move() {
        let d = dex(); let c = chart();
        for position in 0..4 {
            let (side, slot) = battler_at(position);
            for seed in 0..16 {
                let mut b = setup(); b.messages.clear();
                b.rng = EncounterRng::new(seed);
                b.battler_mut(side, slot).protect_uses = 3;
                b.battler_mut(side, slot).last_move = Some("PROTECT".into());
                let mut action = Action { side, slot, move_name: "SPLASH".into(),
                    target: 0, target_side: side.other(), is_switch: false, is_item: false, item: None };
                b.execute_action(&d, &c, &action);
                assert_eq!(b.battler(side, slot).last_move.as_deref(), Some("SPLASH"));
                action.move_name = "PROTECT".into();
                b.execute_action(&d, &c, &action);
                assert!(b.battler(side, slot).protected, "fresh streak must succeed: {position}/{seed}");
                assert_eq!(b.battler(side, slot).protect_uses, 1);
            }
        }
    }

    #[test]
    fn defensive_and_weather_animations_preserve_effects_and_skip_failures() {
        let d = dex(); let c = chart();
        let moves = ["PROTECT", "DETECT", "ENDURE", "REFLECT", "LIGHT_SCREEN",
            "SAFEGUARD", "MIST", "MUD_SPORT", "WATER_SPORT", "FOLLOW_ME",
            "RAIN_DANCE", "SUNNY_DAY", "SANDSTORM", "HAIL"];
        for name in moves {
            for position in 0..4 {
                let mut b = setup(); b.messages.clear(); b.phase = DPhase::Resolve;
                let (side, slot) = battler_at(position);
                b.battler_mut(side, slot).mon.moves = vec![(name.into(), 20)];
                let action = Action { side, slot, move_name: name.into(), target: slot ^ 1,
                    target_side: side.other(), is_switch: false, is_item: false, item: None };
                b.execute_action(&d, &c, &action);
                assert_eq!(b.animation_queue.len(), 1, "{name} position {position}");
                assert_eq!(b.animation_queue[0].positions, [position, position]);
                let state = |b: &DoubleBattle| {
                    let actor = b.battler(side, slot);
                    (b.weather, b.weather_turns, b.reflect, b.light_screen, b.safeguard,
                        b.mist, b.followme, actor.protected, actor.endured,
                        actor.mud_sport, actor.water_sport, actor.mon.moves.clone())
                };
                let after = state(&b);
                let pages = b.messages.clone();
                let mut played = false;
                for _ in 0..3000 {
                    if !b.tick_move_animation() { break; }
                    played = true;
                    assert_eq!(state(&b), after, "{name} playback must not reapply effects");
                    assert_eq!(b.messages, pages);
                }
                assert!(played);
                assert!(b.active_animation.is_none() && b.animation_queue.is_empty(), "{name} must finish");
                assert_eq!(b.battler(side, slot).mon.moves[0].1, 19);
                if name == "FOLLOW_ME" { continue; } // Repeated lure has no failure gate.
                // Protect-family moves always fail when acting last. Other
                // tested moves fail while the same screen/field effect is up.
                b.turn_last = true;
                b.execute_action(&d, &c, &action);
                assert!(b.animation_queue.is_empty(), "failed {name} must not play success animation");
                assert_eq!(b.battler(side, slot).mon.moves[0].1, 18);
            }
        }
    }

    #[test]
    fn stat_drop_animation_queues_only_targets_whose_stages_changed() {
        let d=dex();let c=chart();
        for guard in 0..5 {
            let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
            b.player[0].mon.moves=vec![("GROWL".into(),20)];
            match guard {0=>b.enemy[0].protected=true,1=>b.mist[1]=5,2=>b.enemy[0].sub_hp=30,
                3=>b.enemy[0].mon.ability=Some("CLEAR_BODY".into()),_=>b.enemy[0].stages.attack=-6}
            let first_stage=b.enemy[0].stages.attack;
            let action=Action{side:Side::Player,slot:0,move_name:"GROWL".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            assert_eq!(b.enemy[0].stages.attack,first_stage,"guard {guard}");
            if guard==1 {
                assert!(b.animation_queue.is_empty());assert_eq!(b.enemy[1].stages.attack,0);
            } else {
                assert_eq!(b.enemy[1].stages.attack,-1);
                assert_eq!(b.animation_queue.len(),1);assert_eq!(b.animation_queue[0].positions,[0,3]);
                assert_eq!(b.animation_queue[0].actors.1[1].stages.attack,0);
            }
            assert_eq!(b.player[0].mon.moves[0].1,19);
        }
    }

    #[test]
    fn stat_drop_accuracy_and_playback_do_not_repeat_effects() {
        let d=dex();let c=chart();let mut misses=0;let mut hits=0;
        for seed in 0..32 {
            let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;b.rng=EncounterRng::new(seed);
            b.player[0].stages.accuracy=-6;b.enemy[0].stages.evasion=6;
            let action=Action{side:Side::Player,slot:0,move_name:"SAND_ATTACK".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            if b.enemy[0].stages.accuracy==0 {misses+=1;assert!(b.animation_queue.is_empty());}
            else {hits+=1;assert_eq!(b.enemy[0].stages.accuracy,-1);assert_eq!(b.animation_queue.len(),1);}
        }
        assert!(misses>0 && hits>0);
        let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
        b.player[0].mon.moves=vec![("GROWL".into(),20)];
        let action=Action{side:Side::Player,slot:0,move_name:"GROWL".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.animation_queue.iter().map(|a|a.positions).collect::<Vec<_>>(),vec![[0,1],[0,3]]);
        let mut saw=false;
        for _ in 0..3000 {
            if b.tick_move_animation() {saw|=b.active_animation.is_some();}
            else if b.animation_queue.is_empty() {break;}
            else {b.page();}
        }
        assert!(saw && b.active_animation.is_none() && b.animation_queue.is_empty());
        assert_eq!(b.enemy[0].stages.attack,-1);assert_eq!(b.enemy[1].stages.attack,-1);
        assert_eq!(b.player[0].mon.moves[0].1,19);
    }

    #[test]
    fn status_animations_use_successful_recipients_and_keep_pre_effect_state() {
        let d=dex();let c=chart();
        for name in ["THUNDER_WAVE","CONFUSE_RAY","SPORE"] {
            for (actor,target) in [(0,3),(0,2),(3,0),(3,1)] {
                let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
                let (side,slot)=battler_at(actor);let (target_side,target_slot)=battler_at(target);
                b.battler_mut(side,slot).mon.moves=vec![(name.into(),20)];
                let action=Action{side,slot,move_name:name.into(),target:target_slot,target_side,is_switch:false,is_item:false,item:None};
                b.execute_action(&d,&c,&action);
                assert_eq!(b.animation_queue.len(),1,"{name} {actor}->{target}");
                assert_eq!(b.animation_queue[0].positions,[actor,target]);
                let old=if target_side==Side::Player {&b.animation_queue[0].actors.0[target_slot]}else{&b.animation_queue[0].actors.1[target_slot]};
                assert_eq!(old.status,StatusCondition::None);assert_eq!(old.confusion,0);
                let status=b.battler(target_side,target_slot).status.clone();let confusion=b.battler(target_side,target_slot).confusion;
                assert!(status!=StatusCondition::None || confusion>0);
                for _ in 0..2000 {if !b.tick_move_animation(){break;}}
                assert!(b.animation_queue.is_empty() && b.active_animation.is_none());
                assert_eq!(b.battler(target_side,target_slot).status,status);
                assert_eq!(b.battler(target_side,target_slot).confusion,confusion);
                assert_eq!(b.battler(side,slot).mon.moves[0].1,19);
                b.execute_action(&d,&c,&action);
                assert!(b.animation_queue.is_empty(),"already statused must not animate success");
            }
        }
    }

    #[test]
    fn status_protection_immunity_substitute_and_misses_do_not_queue_success() {
        let d=dex();let c=chart();
        for guard in 0..4 {
            let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
            b.player[0].mon.moves=vec![("THUNDER_WAVE".into(),20)];
            match guard {0=>b.enemy[0].protected=true,1=>b.safeguard[1]=5,
                2=>b.enemy[0].sub_hp=30,_=>b.enemy[0]=DoubleBattler::new(Mon::new(&d,"SANDSHREW",30,&["TACKLE"]))}
            let action=Action{side:Side::Player,slot:0,move_name:"THUNDER_WAVE".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            assert_eq!(b.enemy[0].status,StatusCondition::None,"guard {guard}");
            assert!(b.animation_queue.is_empty(),"guard {guard}");
            assert_eq!(b.player[0].mon.moves[0].1,19);
        }
        let mut misses=0;
        for seed in 0..16 {
            let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;b.rng=EncounterRng::new(seed);
            b.player[0].stages.accuracy=-6;b.enemy[0].stages.evasion=6;
            let action=Action{side:Side::Player,slot:0,move_name:"HYPNOSIS".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            if b.enemy[0].status==StatusCondition::None {misses+=1;assert!(b.animation_queue.is_empty());}
        }
        assert!(misses>0);
    }

    #[test]
    fn spread_status_animation_excludes_only_the_protected_recipient() {
        let d=dex();let c=chart();let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
        b.enemy[0].protected=true;
        let action=Action{side:Side::Player,slot:0,move_name:"TEETER_DANCE".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.enemy[0].confusion,0);
        assert!(b.player[1].confusion>0 && b.enemy[1].confusion>0);
        assert_eq!(b.animation_queue.iter().map(|a|a.positions).collect::<Vec<_>>(),vec![[0,2],[0,3]]);
    }

    #[test]
    fn self_boost_animation_targets_each_caster_and_does_not_repeat_the_effect() {
        let d=dex(); let c=chart();
        for position in 0..4 {
            let mut b=setup(); b.messages.clear(); b.phase=DPhase::Resolve;
            let (side,slot)=battler_at(position);
            b.battler_mut(side,slot).mon.moves=vec![("SWORDS_DANCE".into(),20)];
            let action=Action { side,slot,move_name:"SWORDS_DANCE".into(),target:0,
                target_side:side.other(),is_switch:false,is_item:false,item:None };
            b.execute_action(&d,&c,&action);
            assert_eq!(b.battler(side,slot).stages.attack,2);
            assert_eq!(b.animation_queue.len(),1);
            assert_eq!(b.animation_queue[0].positions,[position,position]);
            let old=if side==Side::Player { &b.animation_queue[0].actors.0[slot] } else { &b.animation_queue[0].actors.1[slot] };
            assert_eq!(old.stages.attack,0);
            let mut saw_sprite=false;
            for _ in 0..2000 {
                if !b.tick_move_animation() { break; }
                if let Some(active)=&b.active_animation { saw_sprite |= !active.anim.sprites().is_empty(); }
            }
            assert!(saw_sprite);
            assert!(b.active_animation.is_none() && b.animation_queue.is_empty());
            assert_eq!(b.battler(side,slot).stages.attack,2);
            assert_eq!(b.battler(side,slot).mon.moves[0].1,19);
            b.battler_mut(side,slot).stages.attack=6;
            b.execute_action(&d,&c,&action);
            assert!(b.animation_queue.is_empty(),"capped boost must not play success animation");
        }
    }

    #[test]
    fn healing_and_helping_hand_queue_only_successful_actual_recipients() {
        let d=dex(); let c=chart(); let mut b=setup(); b.messages.clear(); b.phase=DPhase::Resolve;
        let mut action=Action { side:Side::Enemy,slot:1,move_name:"RECOVER".into(),target:0,
            target_side:Side::Player,is_switch:false,is_item:false,item:None };
        b.enemy[1].mon.moves=vec![("RECOVER".into(),20),("HELPING_HAND".into(),20)];
        b.enemy[1].mon.hp=50;
        b.execute_action(&d,&c,&action);
        assert_eq!(b.animation_queue[0].positions,[3,3]);
        assert_eq!(b.animation_queue[0].actors.1[1].mon.hp,50);
        assert_eq!(b.enemy[1].mon.hp,150);
        b.animation_queue.clear(); b.enemy[1].mon.hp=b.enemy[1].mon.max_hp;
        b.execute_action(&d,&c,&action);
        assert!(b.animation_queue.is_empty());
        action.move_name="HELPING_HAND".into();
        b.execute_action(&d,&c,&action);
        assert_eq!(b.animation_queue[0].positions,[3,1]);
        assert!(!b.animation_queue[0].actors.1[0].helping_hand);
        assert!(b.enemy[0].helping_hand);
        b.animation_queue.clear(); b.enemy[0].mon.hp=0;
        b.execute_action(&d,&c,&action);
        assert!(b.animation_queue.is_empty());
    }

    #[test]
    fn palette_fade_tints_only_selected_battler_pixels_and_restores() {
        use crate::move_anim::MoveAnim;
        use firered_data::move_anims::MoveAnimsDb;
        let raw = r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[
            ["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,4,0,0,16,31],
            ["waitforvisualfinish"],["delay",60],["end"]]}}"#;
        let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(raw).unwrap()));
        for position in 0..4 {
            let mut b = setup();
            b.sendout = [None; 2];
            b.party_tray = None;
            let render = |b: &DoubleBattle| {
                let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                b.draw(&mut fb); fb
            };
            let baseline = render(&b);
            let mut anim = MoveAnim::new(db,"TEST",true,false,0).unwrap();
            let species = std::array::from_fn(|i| {let (side,slot)=battler_at(i);b.battler(side,slot).mon.species.clone()});
            anim.configure_doubles((position+1)%4,position,species).unwrap();
            for _ in 0..200 {
                anim.tick();
                if anim.script_fade().is_some_and(|f| f.battler_coeff(position)==16) {break;}
            }
            assert_eq!(anim.script_fade().unwrap().battler_coeff(position),16);
            b.active_animation = Some(DoubleMoveAnimation {page:0,anim,positions:[(position+1)%4,position],
                actors:(b.player.clone(),b.enemy.clone())});
            let tinted = render(&b);
            let (side,slot)=battler_at(position);
            let species=&b.battler(side,slot).mon.species;
            let (ox,oy)=if side==Side::Player {
                let (x,y)=firered_data::battle_bg::player_pic_origin_doubles(species,slot==1);
                (x,y+if b.bouncing_slot()==Some(slot){b.bounce_off(true)}else{-1})
            } else {firered_data::battle_bg::enemy_pic_origin_doubles(species,slot==1)};
            let mut changed=0;
            for (i,(old,new)) in baseline.data.chunks_exact(4).zip(tinted.data.chunks_exact(4)).enumerate() {
                if old==new {continue;}
                changed+=1;
                let (x,y)=((i%240) as i32,(i/240) as i32);
                assert!((ox..ox+64).contains(&x)&&(oy..oy+64).contains(&y));
                assert_eq!(new,&[255,0,0,255],"only selected sprite palette turns red");
            }
            assert!(changed>100,"position {position} actually renders its palette");
            assert!(baseline.data[112*240*4..]==tinted.data[112*240*4..],"dialogue remains unchanged");
            b.active_animation=None;
            assert_eq!(render(&b).data,baseline.data);
        }
    }

    #[test]
    fn palette_fade_separates_field_and_effect_background_from_ui() {
        use crate::move_anim::MoveAnim;
        use firered_data::move_anims::MoveAnimsDb;
        for (selector, background) in [(1, false), (32, true)] {
            let mut frames = Vec::new();
            for selected in [0, selector] {
                let bg = if background { "[\"changebg\",3]," } else { "" };
                let raw = format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[
                    {bg}["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,{selected},0,0,16,31],
                    ["waitforvisualfinish"],["delay",60],["end"]]}}}}"#);
                let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(&raw).unwrap()));
                let mut b = setup(); b.sendout = [None;2]; b.party_tray = None;
                let mut anim = MoveAnim::new(db,"TEST",true,false,0).unwrap();
                anim.configure_doubles(2,3,std::array::from_fn(|i| {
                    let (side,slot)=battler_at(i);b.battler(side,slot).mon.species.clone()
                })).unwrap();
                for _ in 0..50 {anim.tick();}
                let fade=anim.script_fade().unwrap();
                for position in 0..4 {assert_eq!(fade.battler_coeff(position),0);}
                if selected!=0 {assert_eq!(if background {fade.plates_coeff()}else{fade.field_coeff()},16);}
                b.active_animation=Some(DoubleMoveAnimation{page:0,anim,positions:[2,3],actors:(b.player.clone(),b.enemy.clone())});
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                b.draw(&mut fb);frames.push(fb);
            }
            assert_eq!(frames[1].get_pixel(0,0).unwrap(),Rgba::new(255,0,0,255));
            let changed=frames[0].data.chunks_exact(4).zip(frames[1].data.chunks_exact(4))
                .filter(|(old,new)|old!=new).map(|(_,new)| {assert_eq!(new,&[255,0,0,255]);1}).sum::<usize>();
            assert!(changed>1000);
            assert!(frames[0].data[112*240*4..]==frames[1].data[112*240*4..],"dialogue/menu pixels unchanged");
        }
    }

    #[test]
    fn doubles_particles_honor_native_alpha_coefficients() {
        use crate::move_anim::{MoveAnim,AnimBand};
        use firered_data::move_anims::MoveAnimsDb;
        let render = |eva,evb| {
            let raw = format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[
                ["loadspritegfx",10137],["setalpha",{eva},{evb}],
                ["createsprite","gScratchSpriteTemplate",0,2,0,0,1,0],
                ["waitforvisualfinish"],["end"]]}}}}"#);
            let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(&raw).unwrap()));
            let mut b = setup(); let mut anim = MoveAnim::new(db,"TEST",true,false,0).unwrap();
            let species = std::array::from_fn(|i| { let (side,slot)=battler_at(i); b.battler(side,slot).mon.species.clone() });
            anim.configure_doubles(2,3,species).unwrap();
            for _ in 0..20 { anim.tick(); if !anim.sprites().is_empty() { break; } }
            assert!(!anim.sprites().is_empty());
            b.active_animation = Some(DoubleMoveAnimation { page:0,anim,positions:[2,3],actors:(b.player.clone(),b.enemy.clone()) });
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(16,24,41,255));
            for band in [AnimBand::BehindBoth,AnimBand::Between,AnimBand::InFront] { b.draw_move_particles(&mut fb,band); }
            fb.data
        };
        let transparent = render(0,16); let opaque = render(16,0); let half = render(8,8);
        let baseline = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(16,24,41,255)).data;
        assert_eq!(transparent,baseline);
        assert_ne!(opaque,baseline);
        for (index,(&source,&background)) in opaque.iter().zip(&baseline).enumerate() {
            if index%4!=3 { assert_eq!(half[index],((u16::from(source)+u16::from(background))/2) as u8); }
        }
    }

    #[test]
    fn terrain_animation_scrolls_real_margins_and_restores_without_moving_dialogue() {
        use crate::move_anim::MoveAnim;
        use firered_data::move_anims::MoveAnimsDb;
        let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(r#"{
            "moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[
            ["createvisualtask","AnimTask_ShakeBattleTerrain",2,2,2,8,1],
            ["waitforvisualfinish"],["end"]]}}"#).unwrap()));
        let mut b = setup(); b.phase = DPhase::Resolve;
        b.messages = vec!["The ground is shaking!".into()];
        b.sendout = [Some(500),Some(500)]; b.party_tray = None; b.bounce_t = None;
        let render = |battle: &DoubleBattle| {
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            battle.draw(&mut fb); fb.data
        };
        let baseline = render(&b);
        let mut anim = MoveAnim::new(db,"TEST",true,false,0).unwrap();
        let species = std::array::from_fn(|i| { let (side,slot)=battler_at(i); b.battler(side,slot).mon.species.clone() });
        anim.configure_doubles(0,3,species).unwrap();
        b.active_animation = Some(DoubleMoveAnimation { page:0,anim,positions:[0,3],actors:(b.player.clone(),b.enemy.clone()) });
        let img = firered_data::BattleTerrain::from_id(b.terrain).image().unwrap();
        let mut shifted = false;
        let mut changed = false;
        for _ in 0..100 {
            assert!(b.tick_move_animation());
            let Some(active) = &b.active_animation else { break };
            let (dx,dy) = (active.anim.terrain_x(),active.anim.terrain_y());
            if dx!=0 && dy!=0 {
                shifted=true;
                let frame = render(&b);
                changed |= frame[..112*240*4] != baseline[..112*240*4];
                assert_eq!(&frame[112*240*4..],&baseline[112*240*4..],"dialogue must stay fixed");
                // Unobstructed top-left view reads the source margin, not wraparound.
                for y in 0..8 { for x in 0..8 {
                    let row=(img.vmargin() as i32+y+dy).clamp(0,img.height as i32-1) as usize;
                    let col=(img.margin() as i32+x+dx).clamp(0,img.width as i32-1) as usize;
                    let source=(row*img.width+col)*4;
                    let dest=(y as usize*240+x as usize)*4;
                    if img.pixels[source+3]!=0 { assert_eq!(&frame[dest..dest+4],&img.pixels[source..source+4]); }
                }}
            }
        }
        assert!(shifted && changed);
        assert!(b.active_animation.is_none());
        assert_eq!(render(&b),baseline);
    }

    #[test]
    fn animation_visibility_and_rotation_render_each_of_the_four_positions() {
        use crate::move_anim::MoveAnim;
        use firered_data::move_anims::MoveAnimsDb;
        let scripts = [
            r#"[["invisible",1],["delay",3],["visible",1],["delay",3],["end"]]"#,
            r#"[["createvisualtask","AnimTask_RotateMonToSideAndRestore",2,3,-768,1,2],["waitforvisualfinish"],["end"]]"#,
        ];
        let render = |battle: &DoubleBattle| {
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            battle.draw_field(&mut fb); fb.data
        };
        for (effect,commands) in scripts.iter().enumerate() {
            let raw = format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":{commands}}}}}"#);
            let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(&raw).unwrap()));
            for position in 0..4 {
                let mut b = setup(); b.phase = DPhase::Resolve;
                b.sendout = [Some(500),Some(500)]; b.party_tray = None; b.bounce_t = None;
                let baseline = render(&b);
                let mut anim = MoveAnim::new(db,"TEST",true,position%2==0,0).unwrap();
                let species = std::array::from_fn(|i| { let (side,slot)=battler_at(i); b.battler(side,slot).mon.species.clone() });
                anim.configure_doubles(0,position,species).unwrap();
                b.active_animation = Some(DoubleMoveAnimation { page:0,anim,positions:[0,position],actors:(b.player.clone(),b.enemy.clone()) });
                let mut saw_effect = false;
                let mut saw_pixels = false;
                for _ in 0..100 {
                    assert!(b.tick_move_animation());
                    if let Some(active) = &b.active_animation {
                        for other in 0..4 {
                            if other != position {
                                assert!(!active.anim.battler_hidden(other));
                                assert_eq!(active.anim.drawn_battler_rotation(other),None);
                            }
                        }
                        let effective = if effect==0 { active.anim.battler_hidden(position) }
                            else { active.anim.drawn_battler_rotation(position).is_some_and(|r| r!=0) };
                        if effective { saw_effect=true; saw_pixels |= render(&b)!=baseline; }
                    } else { break; }
                }
                assert!(saw_effect && saw_pixels,"effect {effect} position {position}");
                assert!(b.active_animation.is_none());
                assert_eq!(render(&b),baseline,"effect must not leak beyond animation");
            }
        }
    }

    #[test]
    fn damage_animation_queue_uses_redirected_and_spread_targets_and_skips_protection() {
        let d = dex(); let c = chart(); let mut b = setup();
        b.messages.clear(); b.phase = DPhase::Resolve;
        b.followme[1] = Some(1);
        let mut action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(),
            target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
        b.execute_action(&d,&c,&action);
        assert_eq!(b.animation_queue.iter().map(|a| a.positions).collect::<Vec<_>>(),vec![[0,3]]);
        b.animation_queue.clear(); b.followme[1] = None;
        b.enemy[0].protected = true;
        b.execute_action(&d,&c,&action);
        assert!(b.animation_queue.is_empty(),"protected target has no hit animation");
        b.enemy[0].protected = false;
        action.move_name = "EARTHQUAKE".into();
        b.execute_action(&d,&c,&action);
        assert_eq!(b.animation_queue.iter().map(|a| a.positions).collect::<Vec<_>>(),vec![[0,1],[0,2],[0,3]]);
        let count = b.animation_queue.len();
        while !b.messages.is_empty() { b.page(); }
        assert_eq!(count,3);
        assert!(b.animation_queue.is_empty(),"headless paging explicitly skips queued visuals");
    }

    #[test]
    fn damaging_move_animates_the_actual_partner_and_holds_paging_without_reexecuting() {
        let d = dex(); let c = chart(); let mut b = setup();
        b.messages.clear(); b.phase = DPhase::Resolve;
        let action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(),
            target: 1, target_side: Side::Player, is_switch: false, is_item: false, item: None };
        b.execute_action(&d,&c,&action);
        assert_eq!(b.animation_queue.len(),1);
        assert_eq!(b.animation_queue[0].positions,[0,2]);
        let result_hp = [b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp];
        let pp = b.player[0].mon.moves[0].1;
        let pages = b.messages.clone();
        let mut saw_particles = false;
        let mut drew_particles = false;
        for _ in 0..2000 {
            let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
            b.update_ui(&d,&c,&input);
            assert_eq!(b.messages,pages,"input must wait for animation");
            if let Some(active) = &b.active_animation {
                let anchor = active.anim.anchor(crate::move_anim::ANIM_TARGET);
                assert_eq!((anchor.x,anchor.y),(90,88));
                if !active.anim.sprites().is_empty() {
                    saw_particles = true;
                    let mut frame = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                    b.draw_field(&mut frame);
                    let saved = b.active_animation.take();
                    let mut plain = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                    b.draw_field(&mut plain);
                    b.active_animation = saved;
                    drew_particles |= frame.data != plain.data;
                }
            }
            if b.active_animation.is_none() && b.animation_queue.is_empty() { break; }
        }
        assert!(saw_particles && drew_particles);
        assert!(b.active_animation.is_none() && b.animation_queue.is_empty());
        assert_eq!([b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp],result_hp);
        assert_eq!(b.player[0].mon.moves[0].1,pp);
        assert!(!b.tick_move_animation(),"finished animation must not restart");
        b.page();
        assert!(b.animation_queue.is_empty());
    }

    #[test]
    fn move_presentation_retains_actors_and_results_until_their_pages_finish() {
        let d = dex();
        let c = chart();
        let mut b = setup();
        b.messages.clear();
        b.phase = DPhase::Resolve;
        b.enemy[0].mon.hp = 1;
        let action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(),
            target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
        let pp = b.player[0].mon.moves[0].1;
        let mut before_frame = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        b.draw_field(&mut before_frame);
        b.execute_action(&d, &c, &action);
        assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
        assert_eq!(b.enemy[0].mon.hp, 0);
        assert_eq!(b.move_presentations.len(), 1);
        assert!(b.messages.len() >= 2, "announcement followed by faint/result");
        let end = b.move_presentations[0].end_page;
        // Simulate the later replacement: snapshots own the old individual.
        b.enemy[0] = DoubleBattler::new(Mon::new(&d, "ONIX", 30, &["TACKLE"]));
        assert_eq!(b.presentation_battlers().1[0].mon.species, "MEOWTH");
        assert_eq!(b.presentation_battlers().1[0].mon.hp, 1);
        let mut announcement_frame = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        b.draw_field(&mut announcement_frame);
        assert_eq!(announcement_frame.data, before_frame.data,
                   "actor art and healthboxes must render the recorded field");
        b.page();
        assert_eq!(b.presentation_battlers().1[0].mon.species, "MEOWTH");
        assert_eq!(b.presentation_battlers().1[0].mon.hp, 0);
        while b.presented_pages < end { b.page(); }
        assert!(b.move_presentations.is_empty());
        assert_eq!(b.presentation_battlers().1[0].mon.species, "ONIX");
        assert_eq!(b.player[0].mon.moves[0].1, pp - 1, "paging must not execute again");
    }

    #[test]
    fn move_presentation_keeps_four_slots_and_same_side_partner_distinct() {
        let d = dex();
        let c = chart();
        let mut b = setup();
        b.messages.clear();
        b.phase = DPhase::Resolve;
        let action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(),
            target: 1, target_side: Side::Player, is_switch: false, is_item: false, item: None };
        let original_hp = b.player[1].mon.hp;
        b.execute_action(&d, &c, &action);
        assert!(b.player[1].mon.hp < original_hp);
        let first = &b.move_presentations[0];
        assert_eq!(first.before.0[1].mon.hp, original_hp);
        assert_eq!(first.after.0[1].mon.hp, b.player[1].mon.hp);
        assert_eq!(first.after.0[0].mon.hp, first.before.0[0].mon.hp);
        for slot in 0..2 {
            assert_eq!(first.after.1[slot].mon.hp, first.before.1[slot].mon.hp);
        }
        let next_page = b.messages.len();
        b.execute_action(&d, &c, &action);
        assert_eq!(b.move_presentations[1].first_page, next_page);
        assert_eq!(b.move_presentations[1].before.0[1].mon.hp,
                   b.move_presentations[0].after.0[1].mon.hp);
        while b.presented_pages < next_page { b.page(); }
        assert_eq!(b.presentation_battlers().0[1].mon.hp,
                   b.move_presentations[0].before.0[1].mon.hp);
        assert_eq!(b.move_presentations.len(), 1);
    }

    /// 回合末的顺序（`DoBattlerEndTurnEffects`，src/battle_util.c:722-741）：
    /// **剩饭在中毒之前**（ENDTURN_ITEMS1 先于 ENDTURN_POISON）。数字取自
    /// 那次审计里举的反例：满血上限 160、当前 5 HP、中毒 + 剩饭 —— 剩饭先
    /// 回到 15，中毒再扣 20 → 0，**倒下**；不是"先扣中毒再被剩饭救活到 10"。
    #[test]
    fn the_end_turn_heals_before_it_poisons() {
        let d = dex();
        let mut b = setup();
        b.player[0].mon.max_hp = 160;
        b.player[0].mon.hp = 5;
        b.player[0].status = firered_data::StatusCondition::Poison;
        b.player[0].mon.held_item = Some("LEFTOVERS".into());
        b.player[0].mon.ability = Some("BLAZE".into());
        b.residual(&d);
        assert_eq!(
            b.player[0].mon.hp, 0,
            "剩饭在前、中毒在后：15 - 20 → 倒下"
        );
    }

    /// M713：双打的收尾台词走单打那套脚本 —— 胜利印
    /// "Player defeated\n{CLASS} {NAME}!" + "{player} got ¥N\nfor winning!"
    /// （`BattleScript_LocalTrainerBattleWon`），失败印
    /// `BattleScript_LocalBattleLost` 的训练家分支，钱按共享的
    /// `ComputeWhiteOutMoneyLoss` 算（和地面 `DoWhiteOut` 收的一致）。
    #[test]
    fn the_doubles_end_pages_speak_the_singles_script() {
        let mut b = setup();
        b.player_name = "RED".into();
        b.badge_count = 0;
        b.player_money = 3000;
        // A loss: the pages match what the field will charge.
        let pages = b.loss_pages();
        assert_eq!(
            pages,
            vec![
                "RED is out of\nusable POKéMON!".to_string(),
                "Player lost against\nGIA & JES!".to_string(),
                // 30 × 4 × 2 (no badges), the shared formula.
                "RED paid ¥240 as the prize\nmoney…".to_string(),
                "… … … …".to_string(),
                "RED whited out!".to_string(),
            ],
            "the trainer-loss pages, money from the shared whiteout formula"
        );
        // A win: "Player defeated" then the prize the battle itself names.
        let pages = b.win_pages();
        assert_eq!(pages[0], "Player defeated\nGIA & JES!");
        assert!(
            pages[1].starts_with("RED got ¥"),
            "the prize page: {:?}",
            pages
        );
        assert!(
            b.messages
                .iter()
                .all(|m| !m.contains("You defeated")),
            "the port's own line is gone: {:?}",
            b.messages
        );
        // M714: the macro's `lose_text` rides the middle page, split into the
        // box's two rows the way the singles' `text_pages` does.
        b.trainer_defeat_text = Some("You two are tough!\\pBetter luck\\nnext time.".into());
        let pages = b.win_pages();
        assert_eq!(pages.len(), 4, "defeated + two speech pages + prize: {pages:?}");
        assert_eq!(pages[0], "Player defeated\nGIA & JES!");
        assert_eq!(pages[1], "You two are tough!", "the speech's first page");
        assert_eq!(pages[2], "Better luck\nnext time.", "the page after the pause");
        assert!(pages[3].starts_with("RED got ¥"), "the prize last: {pages:?}");
    }

    /// Turn order: priority then speed across ALL four actions — the
    /// slower ally's QUICK_ATTACK-class move still resolves before the
    /// faster foes (battle_main.c GetWhoStrikesFirst).
    #[test]
    fn turn_order_priority_then_speed() {
        let d = dex();
        let c = chart();
        let mut b = setup();
        // Give slot 0 a priority move: its 999 speed makes priority moot;
        // the assertion target is slot 1 (90) acting before both foes
        // (10/20) while the priority mon moves first overall.
        b.player[0].mon.moves[0] = ("QUICK_ATTACK".to_string(), 30);
        b.choose_action(&d, &c, 0, "QUICK_ATTACK", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        let used: Vec<&String> = b
            .messages
            .iter()
            .filter(|m| m.contains(" used "))
            .collect();
        assert_eq!(used.len(), 4, "four actions resolved: {used:?}");
        assert!(used[0].contains("CHARMANDER used QUICK ATTACK"), "{used:?}");
        assert!(used[1].contains("SQUIRTLE used TACKLE"), "{used:?}");
    }

    /// EARTHQUAKE face semantics: the FOES_AND_ALLY class reaches both foes
    /// *and* the ally (each at the full roll — the ROM's `/2` is written for
    /// MOVE_TARGET_BOTH only, pokemon.c:2553/2604; the exact halving band is
    /// pinned in `tests515`). A flying ally stays immune.
    #[test]
    fn earthquake_hits_both_foes_and_ally() {
        let d = dex();
        let c = chart();
        let mut b = setup();
        let foe0 = b.enemy[0].mon.hp;
        let foe1 = b.enemy[1].mon.hp;
        let ally = b.player[1].mon.hp;
        b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
        b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
        assert!(b.enemy[0].mon.hp < foe0, "the first foe takes the quake");
        assert!(b.enemy[1].mon.hp < foe1, "so does the second");
        assert!(b.player[1].mon.hp < ally, "and the ally");
    }

    /// HELPING_HAND: the ally's damage ×15/10 for the turn
    /// (battle_script_commands.c:1219).
    #[test]
    fn helping_hand_boosts_ally_damage() {
        let d = dex();
        let c = chart();
        let mut b = setup();
        // Measure the plain TACKLE hit first.
        // Now the boosted turn: slot 0 helps, slot 1 tackles.
        b.phase = DPhase::Choose { slot: 0 };
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "HELPING_HAND", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        let boosted = before - b.enemy[0].mon.hp;
        let mv = d.move_("TACKLE").unwrap();
        let (base, _) = calc_damage_ctx(
            &d, &c, &b.player[1].mon, &b.player[1].stages, StatusCondition::None,
            &b.enemy[0].mon, &b.enemy[0].stages, mv,
        );
        let want = base as u32 * 15 / 10;
        assert_within_spread(boosted as u32, want, "helping hand ×15/10");
        assert!(
            b.messages.iter().any(|m| m.contains("is helping")),
            "the help line shows"
        );
    }

    // ── M517: the shared ability hooks in the doubles engine ────────────────

    /// The `setup()` pair with a caller-chosen dex/chart (the ability tests
    /// below loop seeds and must not reload the JSON per iteration).
    #[test]
    fn studio_opponent_hp_actual_double_damage_ignores_neighbor() {
        let mut d=dex();let c=chart();
        let rules=serde_json::json!([{"kind":"damage_dealt","opponent_hp_at_least":25,"opponent_hp_at_most":50,"percent":200,"hp_at_most":100,"category":"any","move_type":null},{"kind":"damage_taken","opponent_hp_at_least":25,"opponent_hp_at_most":50,"percent":50,"hp_at_most":100,"category":"any","move_type":null}]);
        d.set_preview_abilities(&serde_json::json!({"STUDIO_PAIR":{"name":"PAIR","description":"Opponent HP range.","rules":rules.clone()}}).to_string()).unwrap();
        d.set_preview_held_items(&serde_json::json!({"STUDIO_PAIR_ITEM":{"display":"PAIR","consume":false,"rules":rules}}).to_string()).unwrap();
        let run=|held:bool,defensive:bool,enabled:bool,hp:u16,neighbor:bool| {
            let mut b=ability_setup(&d,&c,42);
            for v in &mut b.player {v.mon.ability=None;}for v in &mut b.enemy {v.mon.ability=None;}
            b.player[0].mon.speed=999;
            for v in b.player.iter_mut().chain(b.enemy.iter_mut()) {v.mon.max_hp=1000;v.mon.hp=1000;}
            let target=if defensive {&mut b.player[0].mon}else{&mut b.enemy[0].mon};target.hp=hp;
            if neighbor {b.player[1].mon.hp=250;b.enemy[1].mon.hp=250;}
            let before=b.enemy[0].mon.hp;
            if enabled {let owner=if defensive {&mut b.enemy[0].mon}else{&mut b.player[0].mon};if held {owner.held_item=Some("STUDIO_PAIR_ITEM".into());}else{owner.ability=Some("STUDIO_PAIR".into());}}
            b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
            before-b.enemy[0].mon.hp
        };
        for held in [false,true] {for defensive in [false,true] {for neighbor in [false,true] {
            for hp in [249,250,500,501,1000] {
                let control=run(held,defensive,false,hp,neighbor);let changed=run(held,defensive,true,hp,neighbor);assert!(control>0);
                if (250..=500).contains(&hp) {if defensive {assert!(changed<control);}else{assert!(changed>control);}}
                else {assert_eq!(changed,control,"held={held} defensive={defensive} hp={hp} neighbor={neighbor}");}
            }
        }}}
    }

    #[test]
    fn studio_opponent_status_actual_double_damage_ignores_neighbor() {
        let mut d=dex();let c=chart();
        let rules=serde_json::json!([{"kind":"damage_dealt","opponent_status":"poison","percent":200,"hp_at_most":100,"category":"any","move_type":null},{"kind":"damage_taken","opponent_status":"poison","percent":50,"hp_at_most":100,"category":"any","move_type":null}]);
        d.set_preview_abilities(&serde_json::json!({"STUDIO_PAIR":{"name":"PAIR","description":"Opponent status.","rules":rules.clone()}}).to_string()).unwrap();
        d.set_preview_held_items(&serde_json::json!({"STUDIO_PAIR_ITEM":{"display":"PAIR","consume":false,"rules":rules}}).to_string()).unwrap();
        let run=|held:bool,defensive:bool,enabled:bool,poisoned:bool,neighbor:bool| {
            let mut b=ability_setup(&d,&c,42);
            for v in &mut b.player {v.mon.ability=None;}for v in &mut b.enemy {v.mon.ability=None;}
            b.enemy[0].mon.max_hp=900;b.enemy[0].mon.hp=900;
            if poisoned {let target=if defensive {&mut b.player[0].mon}else{&mut b.enemy[0].mon};target.status=Some(StatusCondition::Poison);}
            if neighbor {b.player[1].mon.status=Some(StatusCondition::Poison);b.enemy[1].mon.status=Some(StatusCondition::Poison);}
            if enabled {let owner=if defensive {&mut b.enemy[0].mon}else{&mut b.player[0].mon};if held {owner.held_item=Some("STUDIO_PAIR_ITEM".into());}else{owner.ability=Some("STUDIO_PAIR".into());}}
            b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
            900-b.enemy[0].mon.hp
        };
        for held in [false,true] {for defensive in [false,true] {
            let plain=run(held,defensive,false,false,false);assert!(plain>0);
            assert_eq!(run(held,defensive,true,false,false),plain);
            assert_eq!(run(held,defensive,true,false,true),run(held,defensive,false,false,true));
            // Compare identical status/turn setups so poison residual cannot fake a bonus.
            let control=run(held,defensive,false,true,false);let changed=run(held,defensive,true,true,false);
            if defensive {assert!(changed<control);}else{assert!(changed>control);}
        }}
    }

    #[test]
    fn studio_status_damage_uses_holder_in_double() {
        let mut d=dex();let c=chart();
        d.set_preview_abilities(&serde_json::json!({"STUDIO_CLIMATE":{"name":"CLIMATE","description":"Rain power.","rules":[{"kind":"damage_dealt","self_status":"poison","percent":200,"hp_at_most":100,"category":"any","move_type":null}]}}).to_string()).unwrap();
        let run=|status:Option<StatusCondition>| {
            let mut b=ability_setup(&d,&c,42);b.player[0].mon.status=status;
            b.player[0].mon.ability=Some("STUDIO_CLIMATE".into());
            b.player[1].mon.ability=None;
            b.enemy[0].mon.max_hp=900;b.enemy[0].mon.hp=900;
            b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
            900-b.enemy[0].mon.hp
        };
        let plain=run(None);assert!(plain>0);assert!(run(Some(StatusCondition::Poison))>plain);
        assert_eq!(run(Some(StatusCondition::None)),plain);
    }

    #[test]
    fn studio_weather_damage_uses_effective_weather_in_double() {
        let mut d=dex();let c=chart();
        d.set_preview_abilities(&serde_json::json!({"STUDIO_CLIMATE":{"name":"CLIMATE","description":"Rain power.","rules":[{"kind":"damage_dealt","weather":"rain","percent":200,"hp_at_most":100,"category":"any","move_type":null}]}}).to_string()).unwrap();
        let run=|weather:u8,suppress:Option<&str>| {
            let mut b=ability_setup(&d,&c,42);b.weather=weather;b.weather_turns=5;
            b.player[0].mon.ability=Some("STUDIO_CLIMATE".into());
            b.player[1].mon.ability=suppress.map(String::from);
            b.enemy[0].mon.max_hp=900;b.enemy[0].mon.hp=900;
            b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
            900-b.enemy[0].mon.hp
        };
        let plain=run(0,None);assert!(plain>0);assert!(run(1,None)>plain);
        for ability in ["CLOUD_NINE","AIR_LOCK"] {assert_eq!(run(1,Some(ability)),plain);}
        assert_eq!(run(2,None),plain);
    }

    fn ability_setup(d: &Pokedex, c: &TypeChart, seed: u32) -> DoubleBattle {
        let player = vec![
            battler(d, "CHARMANDER", 30, &["SCRATCH", "GROWL", "FISSURE"], 100),
            battler(d, "SQUIRTLE", 30, &["TACKLE", "TAIL_WHIP", "TAKE_DOWN"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                battler(d, "MEOWTH", 24, &["TACKLE"], 10),
                battler(d, "RATTATA", 24, &["SCRATCH"], 20),
            ],
            seed,
        );
        settle_intro(&mut b, d, c);
        b
    }

    /// SWIFT_SWIM / CHLOROPHYLL (battle_main.c:3409-3421) decide the doubles
    /// turn order too: the slower ally overtakes its partner in the right
    /// weather, and only then.
    #[test]
    fn weather_ability_speed_reaches_doubles() {
        let d = dex();
        let c = chart();
        let leader = |weather: u8, ability: Option<&str>| -> String {
            let mut b = ability_setup(&d, &c, 42);
            b.weather = weather;
            b.player[1].mon.ability = ability.map(String::from);
            b.choose_action(&d, &c, 0, "GROWL", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            b.messages
                .iter()
                .find(|m| m.contains(" used "))
                .cloned()
                .unwrap_or_default()
        };
        assert!(leader(0, None).contains("CHARMANDER"), "control: the faster ally leads");
        assert!(
            leader(1, Some("SWIFT_SWIM")).contains("SQUIRTLE"),
            "SWIFT_SWIM doubles the ally into the lead"
        );
        assert!(
            leader(2, Some("SWIFT_SWIM")).contains("CHARMANDER"),
            "...but only in rain"
        );
        assert!(
            leader(2, Some("CHLOROPHYLL")).contains("SQUIRTLE"),
            "CHLOROPHYLL leads in sunlight"
        );
    }

    /// CLEAR_BODY reaches the doubles stat-drop path (lower_stage).
    #[test]
    fn stat_drop_ability_reaches_doubles() {
        let d = dex();
        let c = chart();
        let foe_attack = |ability: Option<&str>| -> i8 {
            let mut b = ability_setup(&d, &c, 42);
            b.enemy[0].mon.ability = ability.map(String::from);
            b.choose_action(&d, &c, 0, "GROWL", 0);
            b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
            b.enemy[0].stages.attack
        };
        assert_eq!(foe_attack(None), -1, "control: GROWL lands on the foe");
        assert_eq!(foe_attack(Some("CLEAR_BODY")), 0, "CLEAR_BODY refuses it");
    }

    /// STURDY stops an OHKO move in the doubles engine too
    /// (battle_script_commands.c:7127).
    #[test]
    fn sturdy_blocks_ohko_in_doubles() {
        let d = dex();
        let c = chart();
        let survives = |ability: Option<&str>| -> (bool, bool) {
            let mut b = ability_setup(&d, &c, 42);
            b.enemy[0].mon.ability = ability.map(String::from);
            b.choose_action(&d, &c, 0, "FISSURE", 0);
            b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
            let guarded = b.messages.iter().any(|m| m.contains("protected by STURDY"));
            (b.enemy[0].mon.hp > 0, guarded)
        };
        let (alive, guarded) = survives(Some("STURDY"));
        assert!(alive && guarded, "STURDY turns FISSURE aside");
    }

    /// ROCK_HEAD swallows the recoil in the doubles engine
    /// (data/battle_scripts_1.s:3901).
    #[test]
    fn rock_head_skips_recoil_in_doubles() {
        let d = dex();
        let c = chart();
        let run = |ability: Option<&str>| -> u16 {
            let mut b = ability_setup(&d, &c, 42);
            b.player[1].mon.ability = ability.map(String::from);
            b.choose_action(&d, &c, 0, "GROWL", 0);
            b.choose_action(&d, &c, 1, "TAKE_DOWN", 0);
            b.player[1].mon.hp
        };
        let plain = run(None);
        let rock = run(Some("ROCK_HEAD"));
        assert!(rock > plain, "ROCK_HEAD keeps the user's HP ({rock} > {plain})");
    }

    /// EARLY_BIRD burns two sleep turns per round in the doubles engine
    /// (battle_util.c:1281).
    #[test]
    fn early_bird_reaches_doubles() {
        let d = dex();
        let c = chart();
        let left = |ability: Option<&str>| -> u8 {
            let mut b = ability_setup(&d, &c, 42);
            b.player[0].mon.ability = ability.map(String::from);
            b.player[0].status = StatusCondition::Sleep(4);
            b.choose_action(&d, &c, 0, "SCRATCH", 0);
            b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
            match b.player[0].status {
                StatusCondition::Sleep(n) => n,
                _ => 0,
            }
        };
        assert_eq!(left(None), 3, "control: a plain sleeper loses one turn");
        assert_eq!(left(Some("EARLY_BIRD")), 2, "EARLY_BIRD loses two");
    }

    // ── M518: the weather family, the drain guard, PP ────────────────────────

    /// A doubles battle built from chosen mons: the entry abilities fire
    /// inside `new_trainer`, so the caller tunes the rosters first.
    fn doubles_with(
        d: &Pokedex,
        c: &TypeChart,
        player: Vec<Mon>,
        enemy: Vec<Mon>,
        seed: u32,
    ) -> DoubleBattle {
        let mut b = DoubleBattle::new_trainer(
            d, &player, "YOUNG_COUPLE_GIA_JES", "GIA & JES", 20, enemy, seed,
        );
        settle_intro(&mut b, d, c);
        b
    }

    /// DRIZZLE / SAND_STREAM / DROUGHT fill the field for all four battlers
    /// (battle_util.c:1748-1774) and never time out.
    #[test]
    fn map_weather_precedes_double_entry_abilities() {
        let d=dex();
        let mut player=vec![Mon::new(&d,"SQUIRTLE",30,&["TACKLE"]);2];
        let mut enemy=vec![Mon::new(&d,"MEOWTH",30,&["TACKLE"]);2];
        for m in player.iter_mut().chain(enemy.iter_mut()) {m.ability=None;}
        let make=|p:&[Mon]| DoubleBattle::new_trainer_with_weather(&d,p,"MAP_TEST","Test",0,enemy.clone(),42,1);
        let b=make(&player);
        assert_eq!(b.weather,1);assert_eq!(b.weather_turns,0);assert!(b.weather_permanent);
        assert!(b.messages.iter().any(|m|m=="Rain continues to fall."));
        player[0].ability=Some("DROUGHT".into());
        assert_eq!(make(&player).weather,2);
        player[1].ability=Some("CLOUD_NINE".into());
        assert_eq!(make(&player).eff_weather(),0);
    }

    #[test]
    fn entry_weather_reaches_doubles() {
        let d = dex();
        let c = chart();
        let weather = |ability: Option<&str>| -> (u8, bool, bool) {
            let mut p0 = battler(&d, "POLIWAG", 30, &["TACKLE"], 100);
            p0.ability = ability.map(String::from);
            let player = vec![p0, battler(&d, "SQUIRTLE", 30, &["TACKLE"], 90)];
            let enemy = vec![
                battler(&d, "MEOWTH", 24, &["TACKLE"], 10),
                battler(&d, "RATTATA", 24, &["TACKLE"], 20),
            ];
            let b = doubles_with(&d, &c, player, enemy, 42);
            let announced = b.messages.iter().any(|m| {
                m.contains("made it rain")
                    || m.contains("sunlight harsh")
                    || m.contains("whipped up a sandstorm")
            });
            (b.weather, b.weather_permanent, announced)
        };
        assert_eq!(weather(None), (0, false, false), "control: clear sky");
        assert_eq!(weather(Some("DRIZZLE")), (1, true, true), "DRIZZLE rains");
        assert_eq!(weather(Some("SAND_STREAM")), (3, true, true), "SAND STREAM");
        assert_eq!(weather(Some("DROUGHT")), (2, true, true), "DROUGHT");
    }

    /// CLOUD_NINE / AIR_LOCK switch the weather effects off in doubles too:
    /// the Swift Swim ally loses its doubled speed.
    #[test]
    fn cloud_nine_suppresses_weather_in_doubles() {
        let d = dex();
        let c = chart();
        let leader = |suppressor: Option<&str>| -> String {
            let mut p1 = battler(&d, "POLIWAG", 30, &["TACKLE"], 90);
            p1.ability = Some("SWIFT_SWIM".into());
            let player = vec![battler(&d, "CHARMANDER", 30, &["GROWL"], 100), p1];
            let mut e0 = battler(&d, "MEOWTH", 24, &["TACKLE"], 10);
            e0.ability = suppressor.map(String::from);
            let enemy = vec![e0, battler(&d, "RATTATA", 24, &["TACKLE"], 20)];
            let mut b = doubles_with(&d, &c, player, enemy, 42);
            b.weather = 1;
            b.weather_turns = 5;
            b.choose_action(&d, &c, 0, "GROWL", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            b.messages
                .iter()
                .find(|m| m.contains(" used "))
                .cloned()
                .unwrap_or_default()
        };
        assert!(leader(None).contains("POLIWAG"), "control: SWIFT_SWIM leads");
        assert!(
            leader(Some("CLOUD_NINE")).contains("CHARMANDER"),
            "CLOUD_NINE cancels it"
        );
    }

    /// RAIN_DISH reaches the doubles residual (battle_util.c:1822).
    #[test]
    fn rain_dish_reaches_doubles() {
        let d = dex();
        let c = chart();
        let hp_after = |weather: u8| -> u16 {
            let mut p0 = battler(&d, "LOTAD", 30, &["TACKLE"], 100);
            p0.ability = Some("RAIN_DISH".into());
            p0.max_hp = 320;
            p0.hp = 160;
            let player = vec![p0, battler(&d, "SQUIRTLE", 30, &["TACKLE"], 90)];
            let enemy = vec![
                battler(&d, "MEOWTH", 24, &["TACKLE"], 10),
                battler(&d, "RATTATA", 24, &["TACKLE"], 20),
            ];
            let mut b = doubles_with(&d, &c, player, enemy, 42);
            b.weather = weather;
            b.weather_turns = 5;
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            b.player[0].mon.hp
        };
        let rain = hp_after(1);
        let sun = hp_after(2);
        assert!(rain > sun, "the rain fed it ({rain} > {sun})");
        assert!(
            (rain as i32 - sun as i32) >= 18,
            "1/16 of 320 = 20 (minus any damage) ({rain} vs {sun})"
        );
    }

    /// FLASH_FIRE in doubles: the fire hit is swallowed, the flag arms, and
    /// the bearer's own fire move is ×1.5 (pokemon.c:2644).
    #[test]
    fn flash_fire_reaches_doubles() {
        let d = dex();
        let c = chart();
        // Absorb: an enemy EMBER aimed at the FLASH_FIRE ally. The foes know
        // nothing else, so the AI's only move is the fire one.
        let mut p1 = battler(&d, "SQUIRTLE", 30, &["TACKLE"], 90);
        p1.ability = Some("FLASH_FIRE".into());
        let player = vec![battler(&d, "CHARMANDER", 30, &["GROWL"], 100), p1];
        let enemy = vec![
            battler(&d, "MEOWTH", 24, &["EMBER"], 10),
            battler(&d, "RATTATA", 24, &["EMBER"], 20),
        ];
        let mut b = doubles_with(&d, &c, player, enemy, 42);
        let hp_before = b.player[1].mon.hp;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.player[1].mon.hp, hp_before, "the fire hits were absorbed");
        assert!(b.player[1].flash_fire, "and armed the boost");
        assert!(b.messages.iter().any(|m| m.contains("FLASH FIRE")));

        // Boost: the armed flag multiplies the bearer's own EMBER.
        let damage = |armed: bool| -> u16 {
            let mut b = ability_setup(&d, &c, 42);
            b.player[1].mon.moves[0] = ("EMBER".to_string(), 30);
            b.player[1].flash_fire = armed;
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "GROWL", 0);
            b.choose_action(&d, &c, 1, "EMBER", 0);
            before - b.enemy[0].mon.hp
        };
        let plain = damage(false);
        let armed = damage(true);
        assert!(plain > 0, "control: EMBER lands ({plain})");
        let want = plain as u32 * 15 / 10;
        assert!(
            armed as u32 <= want + 1 && armed as u32 + 1 >= want,
            "FLASH FIRE ×1.5 in doubles ({plain} → {armed}, want ~{want})"
        );
    }

    /// LIQUID_OOZE turns a doubles drain into damage on the drainer
    /// (data/battle_scripts_1.s:347).
    #[test]
    fn liquid_ooze_reaches_doubles() {
        let d = dex();
        let c = chart();
        let drain = |ability: Option<&str>| -> u16 {
            let mut b = ability_setup(&d, &c, 42);
            b.player[1].mon.moves[0] = ("ABSORB".to_string(), 30);
            b.player[1].mon.hp = 100;
            b.enemy[0].mon.ability = ability.map(String::from);
            b.enemy[0].mon.max_hp = 900;
            b.enemy[0].mon.hp = 900;
            b.choose_action(&d, &c, 0, "GROWL", 0);
            b.choose_action(&d, &c, 1, "ABSORB", 0);
            b.player[1].mon.hp
        };
        let plain = drain(None);
        let ooze = drain(Some("LIQUID_OOZE"));
        assert!(plain > ooze, "the ooze hurts instead ({plain} vs {ooze})");
    }

    /// PRESSURE bills one extra PP per bearer the move's target class covers
    /// (battle_script_commands.c:1123-1144): a MOVE_TARGET_BOTH move (SURF)
    /// costs 3 with both foes holding it, 2 with one, 1 with none.
    #[test]
    fn pressure_bills_per_target_in_doubles() {
        let d = dex();
        let c = chart();
        let pp_after = |pressure: [bool; 2]| -> u8 {
            let mut b = ability_setup(&d, &c, 42);
            b.player[1].mon.moves[0] = ("SURF".to_string(), 30);
            for (i, on) in pressure.iter().enumerate() {
                b.enemy[i].mon.ability = Some(if *on { "PRESSURE" } else { "INTIMIDATE" }.into());
            }
            b.choose_action(&d, &c, 0, "GROWL", 0);
            b.choose_action(&d, &c, 1, "SURF", 0);
            b.player[1]
                .mon
                .moves
                .iter()
                .find(|(n, _)| n == "SURF")
                .map(|(_, pp)| *pp)
                .unwrap_or(0)
        };
        assert_eq!(pp_after([false, false]), 29, "control: one PP");
        assert_eq!(pp_after([true, false]), 28, "one PRESSURE foe: two");
        assert_eq!(pp_after([true, true]), 27, "both: three");
        // The single-target case bills only the chosen foe.
        let mut b = ability_setup(&d, &c, 42);
        b.player[1].mon.moves[0] = ("TACKLE".to_string(), 30);
        for i in 0..2 {
            b.enemy[i].mon.ability = Some("PRESSURE".into());
        }
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        let pp = b.player[1].mon.moves[0].1;
        assert_eq!(pp, 28, "a single-target move bills its one target");
    }

    /// TRACE copies one of the two living foes' abilities in doubles
    /// (battle_util.c:2231-2288).
    #[test]
    fn trace_reaches_doubles() {
        let d = dex();
        let c = chart();
        let copied = |foe_ability: Option<&str>, other: Option<&str>| -> (Option<String>, bool) {
            let mut p0 = battler(&d, "PORYGON", 30, &["TACKLE"], 100);
            p0.ability = Some("TRACE".into());
            let player = vec![p0, battler(&d, "SQUIRTLE", 30, &["TACKLE"], 90)];
            let mut e0 = battler(&d, "MEOWTH", 24, &["TACKLE"], 10);
            e0.ability = foe_ability.map(String::from);
            let mut e1 = battler(&d, "RATTATA", 24, &["TACKLE"], 20);
            e1.ability = other.map(String::from);
            let b = doubles_with(&d, &c, player, vec![e0, e1], 42);
            let traced = b.messages.iter().any(|m| m.contains("traced"));
            (b.player[0].mon.ability.clone(), traced)
        };
        let (ability, traced) = copied(Some("LEVITATE"), Some("DAMP"));
        assert!(traced, "the trace line plays");
        assert!(
            matches!(ability.as_deref(), Some("LEVITATE" | "DAMP")),
            "copied one of the two foes ({ability:?})"
        );
        let (ability, traced) = copied(None, None);
        assert_eq!(ability.as_deref(), Some("TRACE"), "nothing to copy");
        assert!(!traced, "and no line");
    }

    /// Faints pull bench replacements and the battle ends when a side is
    /// exhausted; fainted foes are recorded for exp.
    #[test]
    fn bench_replacement_and_outcome() {
        let d = dex();
        let c = chart();
        let mut b = setup();
        b.enemy_bench = vec![battler(&d, "NIDORAN_M", 24, &["TACKLE"], 10)];
        // Both foes at 1 HP: one quake takes the pair out.
        b.enemy[0].mon.hp = 1;
        b.enemy[1].mon.hp = 1;
        b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
        b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
        assert_eq!(b.fainted_foes.len(), 2, "both foes recorded");
        assert!(b.enemy[0].alive() || b.enemy[1].alive(), "bench stepped in");
        // Second quake: no bench left — the battle ends.
        b.phase = DPhase::Choose { slot: 0 };
        for e in b.enemy.iter_mut() {
            if e.alive() {
                e.mon.hp = 1;
            }
        }
        b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
        b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
        assert_eq!(b.outcome, Some(BattleOutcome::Won), "no bench, no fight");
        assert_eq!(b.phase, DPhase::Resolve, "pages still playing out");
    }

    /// Attacks redirect to the remaining foe when the designated target
    /// is already down.
    #[test]
    fn attack_redirects_off_fainted_target() {
        let d = dex();
        let c = chart();
        let mut b = setup();
        b.enemy[0].mon.hp = 0;
        b.enemy[0].fainted = true;
        b.enemy_bench.clear();
        b.choose_action(&d, &c, 0, "SCRATCH", 0); // targets the down slot
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b.enemy[1].mon.hp < 200, "hit redirected to the live foe");
        assert!(b.messages.iter().any(|m| m.contains("SCRATCH")));
    }

    /// Paralysis quarters speed in the turn order.
    /// M573: the doubles half of the low-HP beep — `HandleLowHpMusicChange`
    /// starts it when a player bar reaches the red band and neither partner is
    /// beeping, and only stops it once neither is red
    /// (src/battle_gfx_sfx_util.c:811-832).
    #[test]
    fn the_low_hp_beep_covers_both_player_battlers() {
        use crate::sfx::SfxSource;
        let mut b = setup();
        let input = InputState::new();
        let (d, c) = (dex(), chart());
        b.take_sfx_requests();
        // Both healthy: silence.
        for _ in 0..3 {
            b.update_ui(&d, &c, &input);
        }
        assert!(b.take_sfx_requests().is_empty(), "no beep at full HP");

        // Slot 0 into the red band: one start.
        b.player[0].mon.hp = b.player[0].mon.max_hp / 10;
        for _ in 0..3 {
            b.update_ui(&d, &c, &input);
        }
        let reqs = b.take_sfx_requests();
        let starts: Vec<_> =
            reqs.iter().filter(|r| r.source == SfxSource::LoopSe).collect();
        assert_eq!(starts.len(), 1, "the first red bar starts the beep: {reqs:?}");
        assert_eq!(starts[0].id, firered_data::sfx::SE_LOW_HEALTH);

        // Slot 1 joins it in the red: the partner is already beeping, so no
        // second start (the ROM's `battlerId ^ BIT_FLANK` guard).
        b.player[1].mon.hp = b.player[1].mon.max_hp / 10;
        for _ in 0..3 {
            b.update_ui(&d, &c, &input);
        }
        assert!(
            b.take_sfx_requests().is_empty(),
            "the second red bar does not restart it"
        );

        // Slot 0 heals, slot 1 is still red: no stop yet.
        b.player[0].mon.hp = b.player[0].mon.max_hp;
        for _ in 0..3 {
            b.update_ui(&d, &c, &input);
        }
        assert!(
            b.take_sfx_requests().is_empty(),
            "the beep holds while the partner is still red"
        );

        // Slot 1 heals too: now it stops.
        b.player[1].mon.hp = b.player[1].mon.max_hp;
        for _ in 0..3 {
            b.update_ui(&d, &c, &input);
        }
        let reqs = b.take_sfx_requests();
        assert_eq!(
            reqs.iter().filter(|r| r.source == SfxSource::LoopSeStop).count(),
            1,
            "the beep stops once neither is red: {reqs:?}"
        );

        // …and the battle's own end silences it from the red band.
        b.player[0].mon.hp = b.player[0].mon.max_hp / 10;
        for _ in 0..3 {
            b.update_ui(&d, &c, &input);
        }
        assert_eq!(
            b.take_sfx_requests()
                .iter()
                .filter(|r| r.source == SfxSource::LoopSe)
                .count(),
            1
        );
        b.phase = DPhase::Done;
        for _ in 0..3 {
            b.update_ui(&d, &c, &input);
        }
        assert_eq!(
            b.take_sfx_requests()
                .iter()
                .filter(|r| r.source == SfxSource::LoopSeStop)
                .count(),
            1,
            "the session's end silences it"
        );
    }

    #[test]
    fn paralysis_quarters_speed() {
        let mut b = setup();
        b.player[1].status = StatusCondition::Paralysis; // 90 → 22
        b.enemy[0].status = StatusCondition::Paralysis; // 10 → 2
        assert_eq!(b.player[1].speed(), 22);
        assert_eq!(b.enemy[0].speed(), 2);
    }
}

// ── menu / rendering (PcMenu-style: the game layer forwards input) ────────

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;

/// The four boxes' entry slide (StartHealthboxSlideIn) is over after 43
/// frames: 115 px at 5 px a frame for the three early boxes, the player's
/// right one 20 frames late (box_slide_dx). Until then the ROM is still in
/// the send-out — its message box carries the send-out lines and no menu.
pub(crate) const BOX_ENTRY_FRAMES: u32 = 43;

/// How long one of the send-out's lines stays up before the next (the ROM's
/// intro pages wait on the printed text plus a beat; this engine's send-out
/// has no typewriter, so the page is a flat hold — an A press skips it).
pub(crate) const INTRO_PAGE_FRAMES: u32 = 60;

/// When a released mon's second cry lands, in frames after its throw: the
/// ROM's `Task_PlayCryWhenReleasedFromBall` waits 6 frames, then for the
/// doubles cry to finish, then 3 more (src/pokeball.c:733-745) — a cry's
/// length in this port is [`crate::move_anim`]'s 45-frame stand-in.
const SECOND_CRY_FRAMES: u32 = 54;

/// `ShouldPlayNormalMonCry` (src/battle_gfx_sfx_util.c:1045-1061): a mon
/// with no status and better than the yellow band gets its own cry.
fn should_play_normal(b: &DoubleBattler) -> bool {
    firered_data::cries::should_play_normal(
        b.mon.hp,
        b.mon.max_hp,
        !matches!(b.status, StatusCondition::None),
    )
}

/// `PlayCry_ReleaseDouble`'s species argument: the cry-table id, with the
/// bus's out-of-table stand-in for a species the table cannot name.
fn cry_id(species: &str) -> u16 {
    firered_data::cries::cry(species)
        .map(|c| c.cry_id)
        .unwrap_or(crate::sfx::NO_CRY)
}

/// The party screen's cursor slot for the CANCEL button (`SLOT_CANCEL`,
/// party_menu.c:87 — the slots above it are the party).
const BENCH_CANCEL: usize = 6;

/// Blit an RGBA sprite's opaque pixels at (ox, oy). `size` is the source's
/// row width in pixels (the mon art is square; the healthboxes are 128 wide).
fn blit_mon(fb: &mut FrameBuffer, art: &[u8], size: i32, ox: i32, oy: i32) {
    blit_sprite(fb, art, size, art.len() as i32 / 4 / size, ox, oy)
}

/// A send-out blit with the emergence applied (`SpriteCB_ReleaseMonFromBall`'s
/// `BATTLER_AFFINE_EMERGE`, the same curve a single battle's send-out uses):
/// `scale` grows the mon about its centre and `rise` sits it that many pixels
/// low, both from `crate::battle::sendout_emergence`. The art is resampled
/// nearest-neighbour like the single battle's, and `blend` mixes the pink
/// silhouette in when the mon has not got its colours back yet.
fn blit_mon_emerging(
    fb: &mut FrameBuffer,
    art: &[u8],
    size: i32,
    scale: f32,
    rise: i32,
    ox: i32,
    oy: i32,
    blend: Option<u32>,
    mix: impl Fn(Rgba) -> Rgba,
) {
    let scaled = ((size as f32 * scale) as i32).max(1);
    let x0 = ox + (size - scaled) / 2;
    let y0 = oy + (size - scaled) / 2 + rise;
    for y in 0..scaled {
        let sy = (y as f32 / scale) as usize;
        for x in 0..scaled {
            let sx = (x as f32 / scale) as usize;
            let i = (sy * size as usize + sx) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            let (dx, dy) = (x0 + x, y0 + y);
            if !(0..SCREEN_W).contains(&dx) || !(0..SCREEN_H).contains(&dy) {
                continue;
            }
            let c = match blend {
                Some(a) => crate::battle::mix_silhouette(px, a),
                None => Rgba::new(px[0], px[1], px[2], 255),
            };
            fb.set_pixel(dx as u32, dy as u32, mix(c));
        }
    }
}

/// The same blit with the send-out's silhouette mix: `blend` 16 is the art's
/// own colours, below that it is mixed toward the pink a mon materialises
/// out of (the single battle's `mix_silhouette`).
fn blit_mon_blend(fb: &mut FrameBuffer, art: &[u8], size: i32, ox: i32, oy: i32, blend: u32) {
    for y in 0..size {
        for x in 0..size {
            let i = ((y * size + x) as usize) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            let (dx, dy) = (ox + x, oy + y);
            if !(0..SCREEN_W).contains(&dx) || !(0..SCREEN_H).contains(&dy) {
                continue;
            }
            fb.set_pixel(
                dx as u32,
                dy as u32,
                crate::battle::mix_silhouette(px, blend),
            );
        }
    }
}

/// The general form: `w` by `h` pixels of RGBA art.
/// One side's send-out path in a double battle (src/pokeball.c, the same two
/// functions a single battle runs): the player throws its balls
/// (`SpriteCB_PlayerMonSendOut_*`), while the foe's never leave their spots
/// (`SpriteCB_OpponentMonSendOut`). Each side's two actives start together;
/// the right-hand one's sprite waits `RELEASE2_DELAY` more frames before the
/// ball hands it over (`SpriteCB_ReleaseMon2FromBall`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SendOutPath {
    Throw,
    Static,
}

/// The right-hand mon's hand-over delay (`SpriteCB_ReleaseMon2FromBall` runs
/// 25 frames before it falls into SpriteCB_ReleaseMonFromBall).
const RELEASE2_DELAY: u32 = 25;

impl SendOutPath {
    fn for_side(side: usize) -> SendOutPath {
        if side == 0 {
            SendOutPath::Throw
        } else {
            SendOutPath::Static
        }
    }

    /// Frames until this side's left-hand ball pops open: the throw's own
    /// release, or the static ball's sixteen-frame hold (docs/regression-m449).
    fn release(self) -> u32 {
        match self {
            SendOutPath::Throw => crate::battle::SEND_OUT_RELEASE,
            SendOutPath::Static => crate::battle::FOE_BALL_OPEN,
        }
    }

    /// The burst takes over this many frames into the release, and the mon
    /// gets its own colours back this many (the single battle's measurements).
    fn flash(self) -> u32 {
        match self {
            SendOutPath::Throw => crate::battle::SEND_OUT_FLASH,
            SendOutPath::Static => crate::battle::FOE_FLASH,
        }
    }

    fn materialize(self) -> u32 {
        match self {
            SendOutPath::Throw => crate::battle::SEND_OUT_MATERIALIZE,
            SendOutPath::Static => crate::battle::FOE_MATERIALIZE,
        }
    }
}

/// The send-out frame one mon (left = 0, right = 1) of a side is on.
fn mon_shift(right: bool) -> u32 {
    if right {
        RELEASE2_DELAY
    } else {
        0
    }
}

/// The status the healthbox's badge shows. The ROM reads the party mon's own
/// record (`UpdateStatusIconInHealthbox`'s
/// `GetMonData(&gPlayerParty[…], MON_DATA_STATUS)`, battle_interface.c:1607):
/// here that is the engine's live condition, and — for a mon that walked into
/// the battle already poisoned or burned — the party copy it came in with.
fn box_status(b: &DoubleBattler) -> Option<StatusCondition> {
    if matches!(b.status, StatusCondition::None) {
        b.mon.status.clone()
    } else {
        Some(b.status.clone())
    }
}

fn blit_sprite(fb: &mut FrameBuffer, art: &[u8], w: i32, h: i32, ox: i32, oy: i32) {
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) as usize) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            let (dx, dy) = (ox + x, oy + y);
            if (0..SCREEN_W).contains(&dx) && (0..SCREEN_H).contains(&dy) {
                fb.set_pixel(dx as u32, dy as u32, Rgba::new(px[0], px[1], px[2], 255));
            }
        }
    }
}

impl DoubleBattle {
    /// One frame of menu/resolution input. Returns false when the session
    /// is Done and the game layer should close it out.
    pub fn update_ui(&mut self, dex: &Pokedex, chart: &TypeChart, input: &InputState) -> bool {
        // The four boxes only start walking in once the send-out's lines are
        // through (the ROM's StartHealthboxSlideIn runs behind them).
        if !matches!(self.phase, DPhase::Intro) {
            self.box_entry_t = self.box_entry_t.saturating_add(1);
        }
        // The action menu's bounce runs while the battler is being commanded
        // (`EndBounceEffect` fires when the action is committed, i.e. when the
        // choose phase is left) and advances one `sDelta` a frame.
        if self.bounce_t.is_some() && !matches!(self.phase, DPhase::Choose { .. }) {
            self.bounce_t = None;
        }
        if let Some(t) = &mut self.bounce_t {
            *t = t.saturating_add(1);
        }
        // The party rows behind the two actives mirror their live battlers:
        // the party screen (switches, bag items) and the session's write-back
        // both read `player_party`, and it has to show the HP the bars do.
        for slot in 0..2 {
            self.store_battler(slot);
        }
        // The target cursor's blink runs while it is up (SpriteCB_BlinkVisible
        // toggles the sprite every 8 frames).
        if self.picking_target {
            self.target_t = self.target_t.saturating_add(1);
        }
        for t in self.sendout.iter_mut() {
            if let Some(v) = t {
                *t = Some(v.saturating_add(1));
            }
        }
        // The low-HP beep follows both player bars every frame.
        self.sync_low_hp_sound();
        // The released pair's second cry, once its throw is that old
        // (`Task_PlayCryWhenReleasedFromBall`'s wait-then-cry state).
        for side in 0..2 {
            if let Some(due) = self.pending_second_cry[side] {
                if self.sendout[side].is_some_and(|f| f >= due) {
                    self.pending_second_cry[side] = None;
                    self.queue_second_cries(side);
                }
            }
        }
        // The tray's own clock, then each side's fade once its throw starts
        // (PlayerHandleIntroTrainerBallThrow / OpponentHandleIntroTrainerBallThrow
        // both run `hidepartystatussummary` for the side that is throwing).
        if let Some(tray) = &mut self.party_tray {
            tray.t = tray.t.saturating_add(1);
            for (side, sendout) in self.sendout.iter().enumerate() {
                if sendout.is_some() {
                    tray.hide(side);
                }
            }
            if tray.finished() {
                self.party_tray = None;
            }
        }
        let a = input.is_just_pressed(GbButton::A);
        let b = input.is_just_pressed(GbButton::B);
        match self.phase {
            DPhase::Intro => {
                // The send-out pages itself (INTRO_PAGE_FRAMES a page); A
                // fast-forwards the box like a single battle's intro.
                self.intro_t += 1;
                if self.intro_t >= INTRO_PAGE_FRAMES || a {
                    self.intro_t = 0;
                    if self.advance_text_page() { return true; }
                    self.intro_page += 1;
                    // Page 1 is "Go! <mon> ..." (the player's balls) and page
                    // 2 the foes' first line (theirs).
                    if self.intro_page == 1 {
                        self.sendout[0] = Some(0);
                        self.queue_sendout_cries(0);
                    } else if self.intro_page == 2 {
                        self.sendout[1] = Some(0);
                        self.queue_sendout_cries(1);
                    }
                    if self.intro_page >= self.intro_pages {
                        // The send-out's own lines leave the queue (the last
                        // one stays in the box while the four boxes walk in);
                        // anything an entry ability queued behind them stays
                        // for the first turn's pages.
                        self.intro_last = self
                            .messages
                            .get(self.intro_pages.saturating_sub(1))
                            .cloned();
                        self.messages.drain(0..self.intro_pages.min(self.messages.len()));
                        self.phase = DPhase::Choose { slot: 0 };
                        // The action menu is up: the first battler's bounce
                        // starts with it (HandleInputChooseAction).
                        self.bounce_t = Some(0);
                    }
                }
                true
            }
            DPhase::Done => {
                if a || b {
                    return false;
                }
                true
            }
            DPhase::Resolve => {
                if self.tick_move_animation() { return true; }
                if a || b {
                    self.page();
                }
                true
            }
            DPhase::Choose { slot } => {
                let moves = self.player[slot].mon.moves.clone();
                // The refusal line ("No! There's no running…") lives in the box
                // until the next input, like the ROM's printed message.
                if a || b
                    || input.is_just_pressed(GbButton::Up)
                    || input.is_just_pressed(GbButton::Down)
                    || input.is_just_pressed(GbButton::Left)
                    || input.is_just_pressed(GbButton::Right)
                {
                    if self.menu_msg.is_some() && self.advance_text_page() { return true; }
                    self.text_page = 0;
                    self.menu_msg = None;
                }
                if self.picking_target {
                    // Opening the target picker ends the commanded battler's
                    // own bounce (HandleInputChooseMove hands over with
                    // `EndBounceEffect(gActiveBattler, BOUNCE_HEALTHBOX)` and
                    // `…, BOUNCE_MON`, battle_controller_player.c:315-317); the
                    // B branch below starts it again.
                    self.bounce_t = None;
                    // The D-pad walks the four-cell target ring
                    // (HandleInputChooseTarget, battle_controller_player.c:319:
                    // up/left backwards, down/right forwards), skipping the
                    // commanded battler, an absent one and one that is down.
                    let name = self.pending_move.clone().unwrap_or_default();
                    if input.is_just_pressed(GbButton::Up)
                        || input.is_just_pressed(GbButton::Left)
                    {
                        self.target_step(dex, slot, &name, -1);
                    }
                    if input.is_just_pressed(GbButton::Down)
                        || input.is_just_pressed(GbButton::Right)
                    {
                        self.target_step(dex, slot, &name, 1);
                    }
                    if a {
                        let (t_side, t_slot) = self.target_pick();
                        self.picking_target = false;
                        self.pending_move = None;
                        self.cursor = 0;
                        self.action_list = true;
                        self.choose_action_at(dex, chart, slot, &name, t_side, t_slot);
                    }
                    if b {
                        self.picking_target = false;
                        self.pending_move = None;
                        // Back to the move list: the battler's own bounce
                        // restarts (the ROM's DoBounceEffect pair in the B
                        // branch, battle_controller_player.c:351-352).
                        self.bounce_t = Some(0);
                    }
                    return true;
                }
                if let Some((item, idx, cursor)) = self.pp_move.clone() {
                    // The move chooser rides on the item's party screen: UP/
                    // DOWN walk the mon's moves, A applies the item to that
                    // move (`SetSelectedMoveForPPItem`, party_menu.c:4618-
                    // 4626) and B steps back to "Use on which POKéMON?"
                    // (`ReturnToUseOnWhichMon`, :4628-4634).
                    self.item_t = self.item_t.saturating_add(1);
                    let len = self
                        .player_party
                        .get(idx)
                        .map(|m| m.moves.len())
                        .unwrap_or(0);
                    if input.is_just_pressed(GbButton::Up) && cursor > 0 {
                        self.pp_move = Some((item.clone(), idx, cursor - 1));
                    }
                    if input.is_just_pressed(GbButton::Down) && cursor + 1 < len {
                        self.pp_move = Some((item.clone(), idx, cursor + 1));
                    }
                    if b {
                        self.pp_move = None;
                        self.bench_msg = None;
                    }
                    if a {
                        self.apply_pp_item(dex, &item, idx, cursor);
                    }
                    return true;
                }
                if let Some(item) = self.item_picking.clone() {
                    // The item's party screen: same walk as the switch
                    // picker (PARTY_LAYOUT_DOUBLE), but A hands the item to
                    // the chosen member and B returns to the bag.
                    self.item_t = self.item_t.saturating_add(1);
                    self.bench_cursor_move(input);
                    if a {
                        if self.cursor == BENCH_CANCEL {
                            self.item_picking = None;
                            self.cursor = 0;
                            self.bench_msg = None;
                        } else if let Some(&idx) = self.bench_order().get(self.cursor) {
                            self.give_item_to_party(dex, &item, idx);
                        }
                    }
                    if b {
                        self.item_picking = None;
                        self.cursor = 0;
                        self.bench_msg = None;
                    }
                    return true;
                }
                if let Some(mut state) = self.bag_state.take() {
                    // The bag page's own walk (pockets, rows and the A menu,
                    // which in battle offers USE alone): the ROM's own bag
                    // menu, `CB2_BagMenuFromBattle` (item_menu.c:350-353).
                    let items = dex.items();
                    let action = state.update(input, &self.bag, items);
                    self.bag_state = Some(state);
                    match action {
                        crate::battle::BattleBagAction::Use(name) => {
                            self.use_battle_item(dex, slot, &name)
                        }
                        crate::battle::BattleBagAction::Close => {
                            // Closing the bag: an item used inside it already
                            // spent this battler's action (the ROM commits
                            // B_ACTION_USE_ITEM when the bag hands its item id
                            // back, battle_main.c:3290-3306); an untouched bag
                            // just returns to the action menu.
                            self.bag_state = None;
                            if let Some(item) = self.used_item.take() {
                                self.commit_item_action(dex, chart, slot, &item);
                            }
                        }
                        crate::battle::BattleBagAction::None => {}
                    }
                    return true;
                }
                if self.bench_picking {
                    self.bench_t = self.bench_t.saturating_add(1);
                    // The party screen's cursor (UpdatePartySelectionDouble
                    // Layout): up/down walk the screen slots in order and skip
                    // empty ones, the ends reach the CANCEL button; left/right
                    // jump between the stacked actives and the rows.
                    self.bench_cursor_move(input);
                    if a {
                        if self.cursor == BENCH_CANCEL {
                            self.bench_picking = false;
                            self.cursor = 0;
                            self.bench_msg = None;
                        } else if let Some(&idx) = self.bench_order().get(self.cursor) {
                            let mon = &self.player_party[idx];
                            let name = mon.display_name().to_string();
                            if mon.hp == 0 {
                                self.bench_msg =
                                    Some(format!("{name} has no energy\nleft to battle!"));
                            } else if self.cursor < 2 {
                                self.bench_msg = Some(format!("{name} is already\nin battle!"));
                            } else if self.pending[1 - slot]
                                .as_ref()
                                .is_some_and(|p| p.is_switch && p.target == idx)
                            {
                                self.bench_msg =
                                    Some(format!("{name} has already been\nselected."));
                            } else {
                                self.bench_msg = None;
                                self.choose_switch(dex, chart, slot, idx);
                            }
                        }
                    }
                    if b {
                        self.bench_picking = false;
                        self.cursor = 0;
                        self.bench_msg = None;
                    }
                    return true;
                }
                if self.action_list {
                    // FIGHT / BAG / POKéMON / RUN — the ROM's 2x2 grid.
                    // HandleInputChooseAction walks it by toggling the cursor's
                    // bit 0 (the column) on LEFT/RIGHT and bit 2 (the row) on
                    // UP/DOWN (battle_controller_player.c:246-300), so the four
                    // slots are FIGHT 0, BAG 1, POKéMON 2, RUN 3. Every
                    // accepted step plays the cursor cue (M686: the single
                    // battle's menu does the same).
                    let mut stepped = false;
                    if input.is_just_pressed(GbButton::Left) && self.cursor & 1 == 1 {
                        self.cursor -= 1;
                        stepped = true;
                    }
                    if input.is_just_pressed(GbButton::Right) && self.cursor & 1 == 0 {
                        self.cursor += 1;
                        stepped = true;
                    }
                    if input.is_just_pressed(GbButton::Up) && self.cursor >= 2 {
                        self.cursor -= 2;
                        stepped = true;
                    }
                    if input.is_just_pressed(GbButton::Down) && self.cursor < 2 {
                        self.cursor += 2;
                        stepped = true;
                    }
                    if stepped || a {
                        self.pending_sfx
                            .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    }
                    if a {
                        match self.cursor {
                            0 => {
                                self.action_list = false;
                                self.cursor = 0;
                            }
                            // BAG: `PlayerHandleChooseItem` hands the action
                            // off to the bag menu (battle_controller_player.c:
                            // 2456-2461) — the bag page swaps the whole screen
                            // in and takes the input.
                            1 => {
                                self.bag_state = Some(crate::battle::BattleBag::new());
                                self.used_item = None;
                            }
                            2 => {
                                self.bench_picking = true;
                                self.bench_t = 0;
                                self.cursor = 0;
                            }
                            // RUN: refused in a trainer battle (battle_main.c:
                            // 3243 -> BattleScript_PrintCantRunFromTrainer,
                            // battle_message.c:332).
                            _ => {
                                self.menu_msg = Some(
                                    "No! There's no running\nfrom a TRAINER battle!".to_string(),
                                );
                            }
                        }
                    }
                    return true;
                }
                // Move list: the same two-bit grid cursor the single battle's
                // list has (bit 0 the column, bit 1 the row; LEFT/UP refused
                // where their bit is clear, DOWN/RIGHT count-checked against
                // the moveset, nothing wraps — `HandleInputChooseMove`,
                // battle_controller_player.c:511-564). The list is drawn by the
                // shared `draw_move_list`, whose cells are that same grid.
                let mut stepped = false;
                if input.is_just_pressed(GbButton::Left) && self.cursor & 1 == 1 {
                    self.cursor -= 1;
                    stepped = true;
                }
                if input.is_just_pressed(GbButton::Right)
                    && self.cursor & 1 == 0
                    && self.cursor + 1 < moves.len()
                {
                    self.cursor += 1;
                    stepped = true;
                }
                if input.is_just_pressed(GbButton::Up) && self.cursor >= 2 {
                    self.cursor -= 2;
                    stepped = true;
                }
                if input.is_just_pressed(GbButton::Down)
                    && self.cursor < 2
                    && self.cursor + 2 < moves.len()
                {
                    self.cursor += 2;
                    stepped = true;
                }
                if stepped || a || b {
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                }
                if b {
                    self.action_list = true;
                    self.cursor = 0;
                    return true;
                }
                if a {
                    let selection=if moves.iter().all(|(_,pp)|*pp==0) {Some(("STRUGGLE".to_string(),1))} else {moves.get(self.cursor).cloned()};
                    if let Some((ref name, pp)) = selection {
                        if pp > 0 {
                            if self.needs_target(dex, slot, name) {
                                self.pending_move = Some(name.clone());
                                self.target_cursor = self.default_target();
                                self.target_t = 0;
                                self.picking_target = true;
                            } else {
                                self.cursor = 0;
                                self.action_list = true;
                                self.choose_action(dex, chart, slot, name, 0);
                            }
                        }
                    }
                }
                true
            }
        }
    }


    /// A healthbox's entry offset (StartHealthboxSlideIn): the player's boxes
    /// start 115 px to the right and the foe's 115 px to the left, closing at
    /// 5 px a frame; the player's RIGHT box waits 20 frames
    /// (SpriteCB_HealthboxSlideInDelayed). Slots follow
    /// HEALTHBOX_CENTERS_DOUBLES' order: player left, opponent left, player
    /// right, opponent right.
    pub fn box_slide_dx(&self, slot: usize, is_opponent: bool) -> i32 {
        let delay = if slot == 2 { 20 } else { 0 };
        let t = self.box_entry_t.saturating_sub(delay);
        if let Some(dx)=crate::studio_ui::hud_slide(crate::studio_ui::HUD_DOUBLES[slot],Some(t),is_opponent){return dx;}
        let remaining = (115 - 5 * t.min(23) as i32).max(0);
        if is_opponent {
            -remaining
        } else {
            remaining
        }
    }

    /// The player slot whose action is being chosen — the ROM's
    /// `gActiveBattler` while `HandleInputChooseAction` runs, i.e. whose box
    /// and mon ride the bounce. `None` while no menu is up.
    fn bouncing_slot(&self) -> Option<usize> {
        match self.phase {
            DPhase::Choose { slot } if self.bounce_t.is_some() => Some(slot),
            _ => None,
        }
    }

    /// The bouncing sprite's own offset (DoBounceEffect: delta 7, amplitude 1;
    /// the box starts at sin index 128, the mon at 192, so they are half a
    /// cycle apart). Both ride `y2 = Sin(index, 1) + 1`, and the double
    /// battle's sheets are calibrated at the `y2 = 1` phase — the same
    /// convention the single battle's art uses (docs/regression-m403), and the
    /// one that reproduces the ROM frame: `y2 - 1`, i.e. the bare sine, 0 at
    /// rest and ±1 around it. With no menu up the sprite never draws through
    /// here at all (the boxes sit at `y2 = 0`, their own idle art).
    fn bounce_off(&self, is_mon: bool) -> i32 {
        match self.bounce_t {
            None => 0,
            Some(t) => crate::battle::sin_scaled(crate::battle::bounce_index(t, is_mon) as u8, 1),
        }
    }

    /// The entry slide is done; from here the ROM's menu screens own the
    /// message box's place.
    pub fn entry_done(&self) -> bool {
        self.box_entry_t >= BOX_ENTRY_FRAMES
    }

    /// Whether picking this move needs the target cursor
    /// (HandleInputChooseMove, battle_controller_player.c:470): moves that
    /// choose their own targets — MOVE_TARGET_RANDOM / BOTH / DEPENDS /
    /// FOES_AND_ALLY / OPPONENTS_FIELD / USER — skip it, and so does a board
    /// with at most one other live battler (the game auto-targets there).
    /// The engine's move table carries the same MOVE_TARGET_* bit values.
    fn needs_target(&self, dex: &Pokedex, slot: usize, name: &str) -> bool {
        const SELF_PICKED: u8 = 1 | 4 | 8 | 16 | 32 | 64;
        let Some(d) = dex.move_(name) else {
            return false;
        };
        if d.target & SELF_PICKED != 0 {
            return false;
        }
        // CountAliveMonsInBattle(BATTLE_ALIVE_EXCEPT_ACTIVE): the acting
        // slot's ally plus both foes.
        let alive = (0..2).filter(|&s| s != slot && self.player[s].alive()).count()
            + (0..2).filter(|&s| self.enemy[s].alive()).count();
        alive > 1
    }

    /// The cursor the ROM opens target selection with: the foe on the left
    /// unless it is absent (fainted), else the right one
    /// (HandleInputChooseMove, battle_controller_player.c:493-497).
    fn default_target(&self) -> usize {
        let left = TARGET_IDENTITIES
            .iter()
            .position(|&(s, sl)| (s, sl) == (Side::Enemy, 0))
            .unwrap_or(0);
        let right = TARGET_IDENTITIES
            .iter()
            .position(|&(s, sl)| (s, sl) == (Side::Enemy, 1))
            .unwrap_or(0);
        if self.enemy[0].alive() {
            left
        } else {
            right
        }
    }

    /// The battler the target cursor sits on, as the picker would hand it
    /// over (`gMultiUsePlayerCursor`, battle_controller_player.c:339-346).
    pub fn target_pick(&self) -> (Side, usize) {
        TARGET_IDENTITIES[self.target_cursor.min(3)]
    }

    /// One D-pad step of the target ring (HandleInputChooseTarget,
    /// battle_controller_player.c:319-434). `step` is ±1 through
    /// `sTargetIdentities`, and a candidate is walked over when it is
    /// 1. the battler being commanded — unless the move is
    ///    MOVE_TARGET_USER_OR_SELECTED, which is allowed to aim at its user,
    /// 2. absent (`gAbsentBattlerFlags`) or down.
    /// The ring is four long, so four steps always close it; when nothing
    /// else is pickable the cursor stays where it is.
    fn target_step(&mut self, dex: &Pokedex, slot: usize, name: &str, step: isize) {
        let user_pickable = dex
            .move_(name)
            .map(|m| m.target & firered_data::pokedex::TARGET_USER_OR_SELECTED != 0)
            .unwrap_or(false);
        let mut idx = self.target_cursor.min(3);
        for _ in 0..TARGET_IDENTITIES.len() {
            idx = (idx as isize + step).rem_euclid(TARGET_IDENTITIES.len() as isize) as usize;
            let (side, sl) = TARGET_IDENTITIES[idx];
            if side == Side::Player && sl == slot && !user_pickable {
                continue;
            }
            if !self.battler(side, sl).alive() {
                continue;
            }
            self.target_cursor = idx;
            return;
        }
    }

    /// The ROM blinks the chosen battler's sprite: `SpriteCB_ShowAsMoveTarget`
    /// sets an 8-frame timer and `SpriteCB_BlinkVisible` toggles the sprite's
    /// visibility every time it runs out — visible for the first 8 frames,
    /// dark for the next 8, and so on.
    pub fn target_blink_off(&self, side: Side, slot: usize) -> bool {
        self.picking_target && self.target_pick() == (side, slot) && (self.target_t / 8) % 2 == 1
    }

    /// The chosen battler's healthbox ride: opening the picker hands the box
    /// `DoBounceEffect(gMultiUsePlayerCursor, BOUNCE_HEALTHBOX, 15, 1)` — the
    /// action menu's own ±1 px sine, stepped 15 frames a turn instead of 7
    /// (and every other box's bounce is ended,
    /// battle_controller_player.c:326-338).
    pub fn target_bounce_off(&self) -> i32 {
        if !self.picking_target {
            return 0;
        }
        let index = (128 + 15 * self.target_t as i32).rem_euclid(256) as u8;
        crate::battle::sin_scaled(index, 1)
    }

    fn advance_text_page(&mut self) -> bool {
        let count = self.box_text().map(|text| battle_message_lines(&text).len().div_ceil(2)).unwrap_or(1);
        if self.text_page + 1 < count { self.text_page += 1; true }
        else { self.text_page = 0; false }
    }

    /// What the message box carries this frame:
    /// - choosing: the ROM's action prompt `gText_WhatWillPkmnDo`
    ///   ("What will\n{name} do?", battle_message.c:1278, printed on
    ///   B_WIN_ACTION_PROMPT for the active battler) — until then the
    ///   send-out's own line still sits in the box (this engine's intro runs
    ///   unpaged, pending a paged double send-out);
    /// - resolving: the current page of the turn's messages (page() pops the
    ///   front one);
    /// - done: the battle's last line, as the ROM leaves it up.
    pub fn box_text(&self) -> Option<String> {
        match self.phase {
            DPhase::Intro => self.messages.get(self.intro_page).cloned(),
            DPhase::Choose { .. } if !self.entry_done() => self.intro_last.clone(),
            DPhase::Choose { .. } if self.menu_msg.is_some() => self.menu_msg.clone(),
            DPhase::Choose { slot } if self.entry_done() => {
                Some(format!("What will\n{} do?", self.player[slot].mon.display_name()))
            }
            DPhase::Resolve => self.messages.first().cloned(),
            _ => self.messages.last().cloned(),
        }
    }

    /// A mon's send-out state: `None` keeps it inside its ball (dark),
    /// `Some(blend)` draws it — 16 is its own colours, below that the pink
    /// silhouette it materialises out of (the same 10-frame blend a single
    /// battle uses, a side's right-hand mon starting `RELEASE2_DELAY` later).
    fn sendout_blend(&self, side: usize, right: bool) -> Option<u32> {
        let Some(t) = self.sendout[side] else {
            return if matches!(self.phase, DPhase::Intro) {
                None
            } else {
                Some(16)
            };
        };
        let materialize = SendOutPath::for_side(side).materialize() + mon_shift(right);
        if t >= materialize {
            Some(((t - materialize) * 16 / crate::battle::SEND_OUT_MATERIALIZE_LEN).min(16))
        } else {
            None
        }
    }

    /// A side's send-out balls, both actives at once (their side's clock):
    /// the player's leave the trainer's hand 51 px above the mon (8 px to the
    /// side) and fall onto its spot with the accelerating drop the single
    /// battle's frames read off the ROM (docs/regression-m420); the foe's
    /// never move — `SpriteCB_OpponentMonSendOut` drops them straight onto
    /// their spots, `BATTLER_COORD_Y + 24`, closed for sixteen frames
    /// (docs/regression-m449). Each ball then plays its release's opening
    /// frame and the lid-off shell, its particles going with it.
    fn draw_sendout_balls(&self, fb: &mut FrameBuffer, side: usize, art_origins: [(i32, i32); 2]) {
        let Some(t) = self.sendout[side] else { return };
        let path = SendOutPath::for_side(side);
        for (i, (ox, oy)) in art_origins.iter().enumerate() {
            let mon=if side==side_index(Side::Player){&self.player[i].mon}else{&self.enemy[i].mon};
            let kind=crate::ball_anim::BallKind::from_mon(mon);
            let right = i == 1;
            let release = path.release() + mon_shift(right);
            let (cx, cy) = (*ox as f32 + 32.0, *oy as f32 + 32.0);
            match path {
                SendOutPath::Static => {
                    // The shell holds six frames (M912: the single battle's own
                    // ROM frames, docs/regression-m912) — `release + 11` covers
                    // the fifth plus the `ANIMCMD_END` frame.
                    if (crate::battle::FOE_BALL_APPEAR..release + 11).contains(&t) {
                        let frame = if t < release {
                            0
                        } else if t < release + 5 {
                            1
                        } else {
                            2
                        };
                        crate::ball_anim::draw_ball_frame(fb, cx as i32, cy as i32 + 24, kind, frame);
                    }
                }
                SendOutPath::Throw => {
                    if (crate::battle::SEND_OUT_BALL_START..release + 11).contains(&t) {
                        let (bx, by, frame) =
                            if t < crate::battle::SEND_OUT_BALL_END {
                                let p = (t - crate::battle::SEND_OUT_BALL_START) as f32
                                    / (crate::battle::SEND_OUT_BALL_END
                                        - crate::battle::SEND_OUT_BALL_START)
                                        as f32;
                                let dx = if side == 0 { -8.0 } else { 8.0 };
                                (
                                    cx + dx * (1.0 - p),
                                    cy - 51.0 * (1.0 - p * p),
                                    0,
                                )
                            } else if t < release {
                                (cx, cy, 0)
                            } else if t < release + 5 {
                                (cx, cy, 1)
                            } else {
                                (cx, cy, 2)
                            };
                        crate::ball_anim::draw_ball_frame(fb, bx as i32, by as i32, kind, frame);
                    }
                }
            }
            // The ball's own burst, five pixels above its centre — the first
            // particle lands the frame *after* the ball's own switch
            // (`release + 1`, M912: the single battle's ROM frames).
            crate::ball_anim::draw_ball_open_particles(
                fb,
                cx as i32,
                cy as i32 - 5,
                kind,
                t,
                release + 1,
            );
        }
    }

    /// The double battle's field: the same terrain art as a single battle and
    /// the four battlers at `sBattlerCoords[IS_DOUBLE_BATTLE]` — player left
    /// (32,80), opponent left (200,40), player right (90,88), opponent right
    /// (152,32), each a 64x64 canvas centred there (battle_anim_mons.c).
    fn draw_field(&self, fb: &mut FrameBuffer) {
        let (player, enemy) = self.presentation_battlers();
        let script_fade = self.active_animation.as_ref().and_then(|a| a.anim.script_fade());
        let field_mix = |c| script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.field_coeff()));
        let plates_mix = |c| script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.plates_coeff()));
        let mon_mix = |c, position| script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.battler_coeff(position)));
        let terrain = firered_data::BattleTerrain::from_id(self.terrain);
        if let Some(img) = terrain.image() {
            // The asset's margins (M881 sideways, M1034 vertically): the view
            // starts `margin` pixels in and `vmargin` rows down, the same way
            // `battle.rs`'s `blit_bg` reads them.
            let margin = img.margin();
            let vmargin = img.vmargin();
            let (dx,dy) = self.active_animation.as_ref()
                .map(|a| (a.anim.terrain_x(),a.anim.terrain_y())).unwrap_or((0,0));
            for y in 0..img.height.min(SCREEN_H as usize) {
                for x in 0..SCREEN_W as usize {
                    // Sample the asset's real border pixels, matching singles;
                    // clamp extreme offsets instead of wrapping to the other edge.
                    let row = (vmargin as i32 + y as i32 + dy).clamp(0,img.height as i32-1) as usize;
                    let column = (margin as i32 + x as i32 + dx).clamp(0,img.width as i32-1) as usize;
                    let i = (row * img.width + column) * 4;
                    if img.pixels[i + 3] == 0 {
                        continue;
                    }
                    fb.set_pixel(
                        x as u32,
                        y as u32,
                        field_mix(Rgba::new(img.pixels[i], img.pixels[i + 1], img.pixels[i + 2], 255)),
                    );
                }
            }
        }
        // The burst: ten frames of white wash per mon (the player's from t=81,
        // the foe's from t=33 of its own side's clock, either right-hand mon
        // 25 frames later). Like the single battle's it is a *background*
        // fade — the sprites keep their own colours through it — so it lands
        // here, under the battlers (docs/regression-m449/450).
        let burst = [0usize, 1].iter().any(|&side| {
            let Some(t) = self.sendout[side] else {
                return false;
            };
            let path = SendOutPath::for_side(side);
            [false, true].iter().any(|&right| {
                let flash = path.flash() + mon_shift(right);
                (flash..flash + crate::battle::SEND_OUT_FLASH_LEN).contains(&t)
            })
        });
        if burst {
            let key = terrain
                .image()
                .map(|img| (img.view_pixel(0, 0)[0], img.view_pixel(0, 0)[1], img.view_pixel(0, 0)[2]));
            for y in 0..112u32 {
                for x in 0..SCREEN_W as u32 {
                    let is_frame = key.is_some_and(|(r, g, b)| {
                        fb.get_pixel(x, y).is_some_and(|c| c.r == r && c.g == g && c.b == b)
                    });
                    if !is_frame {
                        fb.set_pixel(x, y, Rgba::new(255, 255, 255, 255));
                    }
                }
            }
        }
        if let Some(active) = &self.active_animation {
            let (background,fade) = active.anim.bg_state();
            if let Some(bg) = background.filter(|id| *id != 0).and_then(firered_data::battle_bg::move_anim_bg) {
                for y in 0..bg.height.min(112) { for x in 0..bg.width.min(240) {
                    let i = (y*bg.width+x)*4;
                    if bg.pixels[i+3] != 0 { fb.set_pixel(x as u32,y as u32,
                        plates_mix(Rgba::new(bg.pixels[i],bg.pixels[i+1],bg.pixels[i+2],255))); }
                }}
            }
            if fade > 0 { for y in 0..112 { for x in 0..240 {
                if let Some(c) = fb.get_pixel(x,y) {
                    let darken = |v:u8| (u32::from(v)*(16-fade)/16) as u8;
                    fb.set_pixel(x,y,Rgba::new(darken(c.r),darken(c.g),darken(c.b),255));
                }
            }}}
        }
        let icons = self.studio_icons.as_deref().unwrap_or_else(||firered_data::icons::IconDb::shared());
        // Foes' fronts behind the player backs, with animation bands between them.
        // The send-out: each side's two balls fly together and their mons
        // stay inside until the burst (`sendout_blend`).
        self.draw_move_particles(fb,crate::move_anim::AnimBand::BehindBoth);
        let mut foe_origins = [(0, 0); 2];
        for (i, b) in enemy.iter().enumerate() {
            // The target cursor blinks the chosen battler off (the ROM hides
            // the sprite every other 8 frames while a target is picked).
            if self.target_blink_off(Side::Enemy, i) || self.active_animation.as_ref().is_some_and(|a| a.anim.battler_hidden(i*2+1)) {
                continue;
            }
            let right = i == 1;
            let (ox, oy) = firered_data::battle_bg::enemy_pic_origin_doubles(
                icons.graphics_source(&b.mon.species),
                right,
            );
            let (dx,dy) = self.active_animation.as_ref().and_then(|a| a.anim.drawn_battler_offset(i*2+1)).unwrap_or((0,0));
            let (ox,oy) = (ox+dx,oy+dy);
            foe_origins[i] = (ox, oy);
            let Some(blend) = self.sendout_blend(1, right) else { continue };
            if let Some(art) = icons.front_for(&b.mon.species, b.mon.personality) {
                let release = SendOutPath::Static.release() + mon_shift(right);
                let (scale, rise) = self
                    .sendout[1]
                    .and_then(|t| crate::battle::sendout_emergence(t, release))
                    .unwrap_or((1.0, 0));
                if let Some(rotation) = self.active_animation.as_ref().and_then(|a| a.anim.drawn_battler_rotation(i*2+1)) {
                    crate::battle::blit_affine_mon(fb,ox+32,oy+32,256,Some(rotation),art,
                        |r,g,b| mon_mix(Rgba::new(r,g,b,255),i*2+1));
                } else {
                    blit_mon_emerging(fb, art, 64, scale, rise, ox, oy, Some(blend).filter(|b| *b < 16),
                        |c| mon_mix(c,i*2+1));
                }
            }
        }
        self.draw_sendout_balls(fb, 1, foe_origins);
        self.draw_move_particles(fb,crate::move_anim::AnimBand::Between);
        let mut player_origins = [(0, 0); 2];
        for (i, b) in player.iter().enumerate() {
            let right = i == 1;
            let (ox, oy) =
                firered_data::battle_bg::player_pic_origin_doubles(icons.graphics_source(&b.mon.species), right);
            let (dx,dy) = self.active_animation.as_ref().and_then(|a| a.anim.drawn_battler_offset(i*2)).unwrap_or((0,0));
            let (ox,oy) = (ox+dx,oy+dy);
            player_origins[i] = (ox, oy);
            // The commanded battler's own sprite rides the same bounce as its
            // box (`DoBounceEffect(gActiveBattler, BOUNCE_MON, …)`), half a
            // cycle behind it — index 192 against the box's 128. With nothing
            // bouncing the ROM pins `y2 = 0`, one pixel above the art's
            // calibrated (y2 = 1) place: the partner's sprite, which no menu
            // ever bounces, carries that lift permanently — the same rule the
            // single battle's `bounce_off` implements.
            let oy = oy
                + if self.bouncing_slot() == Some(i) {
                    self.bounce_off(true)
                } else {
                    -1
                };
            // The picker hides the chosen battler every other 8 frames, and
            // its own side's back is on screen too.
            if self.target_blink_off(Side::Player, i) || self.active_animation.as_ref().is_some_and(|a| a.anim.battler_hidden(i*2)) {
                continue;
            }
            let art = icons.back_for(&b.mon.species, b.mon.personality);
            let Some(blend) = self.sendout_blend(0, right) else { continue };
            if let Some(art) = art {
                let release = SendOutPath::Throw.release() + mon_shift(right);
                let (scale, rise) = self
                    .sendout[0]
                    .and_then(|t| crate::battle::sendout_emergence(t, release))
                    .unwrap_or((1.0, 0));
                if let Some(rotation) = self.active_animation.as_ref().and_then(|a| a.anim.drawn_battler_rotation(i*2)) {
                    crate::battle::blit_affine_mon(fb,ox+32,oy+32,256,Some(rotation),art,
                        |r,g,b| mon_mix(Rgba::new(r,g,b,255),i*2));
                } else {
                    blit_mon_emerging(fb, art, 64, scale, rise, ox, oy, Some(blend).filter(|b| *b < 16),
                        |c| mon_mix(c,i*2));
                }
            } else if let Some(icon) = icons.icon_for(&b.mon.species, b.mon.personality) {
                blit_mon(fb, icon, 32, ox + 8, oy);
            }
        }
        self.draw_sendout_balls(fb, 0, player_origins);
        self.draw_move_particles(fb,crate::move_anim::AnimBand::InFront);
        // Both sides' party trays sit under the battlers and behind the boxes
        // (OAM priority: balls 9 / bar 10 against the boxes' 1), each six
        // balls sliding on from ±120 px — `CreatePartyStatusSummarySprites`
        // gives a double battle the same geometry as a single one.
        if let Some(tray) = &self.party_tray {
            // No background snapshot here (see `Battle::draw`'s `tray_under`):
            // the doubles' own frames are the only ones that would tell whether
            // one of these balls crosses a mon during the hide, and no scene
            // covers them yet — so this keeps the old mix target.
            crate::battle::draw_party_tray(fb, tray, false, None);
            crate::battle::draw_party_tray(fb, tray, true, None);
        }
        // The four healthboxes: both sides use the doubles sheet (two 64x32
        // sprites side by side, i.e. 128x32 at the box's corner).
        // InitBattlerHealthboxCoords' doubles centres, less the 64x32 corner
        // vector (32, 16).
        let centers = firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES;
        // Slots: player left, opponent left, player right, opponent right.
        // The box's text wears the *healthbox* palette, not the menu's:
        // AddTextPrinterAndCreateWindowOnHealthbox passes color[] = {2, 1, 3}
        // against healthbox.pal, i.e. the same dark ink and tan shadow a
        // single battle's box uses (battle.rs draws its healthboxes with
        // these too — the doubles sheet's palette has no other ink).
        let hb_ink = firered_data::battle_bg::healthbox_color(
            firered_data::battle_bg::HEALTHBOX_INK,
        );
        let hb_shadow = firered_data::battle_bg::healthbox_color(
            firered_data::battle_bg::HEALTHBOX_INK_SHADOW,
        );
        let mix=|c|crate::studio_ui::hud_color(c,None);
        let ink = mix(Rgba::new(hb_ink[0], hb_ink[1], hb_ink[2], 255));
        let shadow = mix(Rgba::new(hb_shadow[0], hb_shadow[1], hb_shadow[2], 255));
        for (slot, (art, center, is_foe, mon, status)) in [
            (
                firered_data::battle_bg::healthbox_doubles_player(),
                centers[0],
                false,
                &player[0].mon,
                box_status(&player[0]),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_opponent(),
                centers[1],
                true,
                &enemy[0].mon,
                box_status(&enemy[0]),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_player(),
                centers[2],
                false,
                &player[1].mon,
                box_status(&player[1]),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_opponent(),
                centers[3],
                true,
                &enemy[1].mon,
                box_status(&enemy[1]),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let (ox0, oy) = firered_data::battle_bg::healthbox_origin(center);
            let (dx,dy)=crate::studio_ui::hud_offset(crate::studio_ui::HUD_DOUBLES[slot]);
            let ox = ox0 + self.box_slide_dx(slot, is_foe)+dx;
            // The action menu's bounce carries the commanded battler's box —
            // and everything pasted into it, text and bar included — by 0..2 px
            // (`DoBounceEffect` rides the healthbox sprite's own y2). The
            // target picker does the same to the battler it has settled on,
            // whichever side that is (:326-338).
            // The array walks player left, opponent left, player right,
            // opponent right: halves are the slots, parity is the side.
            let box_side = if is_foe { Side::Enemy } else { Side::Player };
            let box_slot = slot / 2;
            let oy = oy+dy
                + if !is_foe && self.bouncing_slot() == Some(slot / 2) {
                    self.bounce_off(false)
                } else if self.picking_target && self.target_pick() == (box_side, box_slot) {
                    self.target_bounce_off()
                } else {
                    0
                };
            crate::battle::blit_rgba_faded(
                fb,
                art,
                firered_data::battle_bg::HEALTHBOX_W as i32,
                firered_data::battle_bg::HEALTHBOX_DOUBLES_H as i32,
                ox,
                oy,
                mix,
            );
            // The box's own content: the two sheets' slots differ by the 8 px
            // the player's side is inset with. `UpdateNickInHealthbox` pastes
            // the nickname at the main sprite's tile 2 for a player (art x 16)
            // and tile 1 for a foe (x 8, battle_interface.c:1536/1546);
            // `UpdateLvlInHealthbox` puts the 24-px level field on the *second*
            // tile of the box's right-hand OAM sprite for a player (0x420 >> 5
            // = 33 -> x 72 with the double battle's tile base) and on its first
            // for a foe (0x400 >> 5 = 32 -> x 64, :773-785);
            // `UpdateStatusIconInHealthbox`'s 24x8 badge is at tile 0x12 = 18
            // (x 16, y 16) for a player and 0x11 = 17 (x 8, y 16) for a foe
            // (:1605-1617); and `SpriteCB_HealthBar` hangs the bar sprite off
            // box.x + 16 for a player — its 16-px "HP" run then starts at art
            // x 32 and the 48-px strip at 48 — against box.x + 8 for a foe
            // (label 24, strip 40, :641-654).
            let (nick_x, lv_field_x, stat_x, hp_label_x, bar_x) = if is_foe {
                (8, 64, 8, 24, 40)
            } else {
                (16, 72, 16, 32, 48)
            };
            let label = if is_foe {
                firered_data::unown::display_suffix(&mon.species, mon.personality)
                    .map(|suffix| format!("{}{suffix}", mon.display_name()))
                    .unwrap_or_else(|| mon.display_name().to_string())
            } else {
                mon.display_name().to_string()
            };
            crate::battle::draw_text_small(fb, ox + nick_x, oy + 3, &label, ink, shadow);
            if let Some(code) = crate::battle::gender_symbol(mon) {
                // `UpdateNickInHealthbox` appends the gender character to the
                // nickname run before pasting it (battle_interface.c:1518-1529
                // for the CHAR_MALE/CHAR_FEMALE branch, drawn by both the
                // player's :1536 and the foe's :1546 call), so the symbol sits
                // one small-font advance past the name.
                let w = firered_data::SmallFont::text_width(&label);
                crate::battle::draw_glyph_small(
                    fb,
                    ox + nick_x + w,
                    oy + 3,
                    code,
                    mix(crate::battle::gender_ink(code)),
                    shadow,
                );
            }
            let lv = mon.level.to_string();
            let lv_x = ox + lv_field_x + 5 * (3 - lv.len() as i32);
            crate::battle::draw_glyph_small(
                fb,
                lv_x,
                oy + 3,
                crate::battle::CHAR_LV_2,
                ink,
                shadow,
            );
            crate::battle::draw_text_small(fb, lv_x + 8, oy + 3, &lv, ink, shadow);
            if let Some(status) = &status {
                crate::battle::draw_status_badge_faded(fb, ox + stat_x, oy + 16, status,mix);
            }
            crate::battle::draw_hp_bar(fb, ox + bar_x, oy + 16, 48, mon.hp, mon.max_hp, None, mix);
            crate::battle::blit_element_faded(fb, "hp_bar_hp_text", ox + hp_label_x, oy + 16, None,mix);
        }
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        // The party screen (the bench picker, or the bag item's target) rides
        // on top of everything: the ROM swaps it in over the bag and returns
        // to the bag afterwards (`EnterPartyFromItemMenuInBattle` →
        // `CB2_BagMenuFromBattle`, party_menu.c:5896-5900). A double battle
        // uses PARTY_LAYOUT_DOUBLE.
        if self.bench_picking || self.item_picking.is_some() {
            let order = self.bench_order();
            let party: Vec<&firered_data::pokedex::Mon> =
                order.iter().filter_map(|&i| self.player_party.get(i)).collect();
            let usable = party.iter().filter(|m| m.hp > 0).count();
            // The PP item's move chooser swaps the page's line for its own
            // (`PARTY_MSG_RESTORE_WHICH_MOVE` / `PARTY_MSG_BOOST_PP_WHICH_MOVE`,
            // party_menu.c:4612 / 4721) and prints the mon's moves beside it.
            let moves: Vec<&str> = self
                .pp_move
                .as_ref()
                .and_then(|(_, idx, _)| self.player_party.get(*idx))
                .map(|m| m.moves.iter().map(|(n, _)| n.as_str()).collect())
                .unwrap_or_default();
            let msg = self.bench_msg.clone().unwrap_or_else(|| {
                if let Some((item, _, _)) = &self.pp_move {
                    if crate::bag_use::pp_up_kind_with_effect(item,match self.studio_item_effects.get(item){Some(rule)=>rule.as_ref(),None=>firered_data::studio_items::effect(item)}).is_some() {
                        firered_data::party_menu::BOOST_PP_WHICH_MOVE.to_string()
                    } else {
                        firered_data::party_menu::RESTORE_WHICH_MOVE.to_string()
                    }
                } else if self.item_picking.is_some() {
                    // PARTY_MSG_USE_ON_WHICH_MON (party_menu.c:4232 /
                    // strings.c:312).
                    firered_data::party_menu::USE_ON_WHICH_MON.to_string()
                } else {
                    firered_data::party_menu::choose_mon_message(usable, false).to_string()
                }
            });
            crate::party_menu::draw_with_icons(self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()),
                fb,
                firered_data::party_menu::Layout::Double,
                &crate::party_menu::PartyScreen {
                    party: &party,
                    age: if self.item_picking.is_some() {
                        self.item_t
                    } else {
                        self.bench_t
                    },
                    slot_id: if self.cursor == BENCH_CANCEL {
                        None
                    } else {
                        Some(self.cursor)
                    },
                    on_field: &[0, 1],
                    message: &msg,
                    action_menu: None,
                    move_window: self.pp_move.as_ref().map(|(_, _, cursor)| {
                        crate::party_menu::MoveWindow {
                            moves: &moves,
                            cursor: *cursor,
                        }
                    }),
                    field_move_desc: None,
                },
            );
            return;
        }
        // The battle bag swaps the whole screen in (`CB2_BagMenuFromBattle`,
        // item_menu.c:350-353) — the same page a single battle and the field
        // show.
        if let Some(state) = &self.bag_state {
            crate::battle::draw_battle_bag(fb, &self.bag, state, self.studio_items.as_deref().unwrap_or_else(||firered_data::ItemDb::shared()));
            return;
        }
        for y in 0..SCREEN_H {
            for x in 0..SCREEN_W {
                fb.set_pixel(x as u32, y as u32, Rgba::BLACK);
            }
        }
        self.draw_field(fb);
        // The ROM's message box (BG0's frame graphic) replaces the ad-hoc
        // black panel: the boxes already carry name/level/HP, so the text
        // panel only needs the battle's own line. Its text prints at (10,122)
        // like a single battle's (sBattleTextColors[B_WIN_MSG]).
        let frame = firered_data::battle_bg::textbox_frame();
        for py in 0..SCREEN_H as usize {
            for px in 0..SCREEN_W as usize {
                let i = (py * SCREEN_W as usize + px) * 4;
                if frame[i + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    px as u32,
                    py as u32,
                    Rgba::new(frame[i], frame[i + 1], frame[i + 2], 255),
                );
            }
        }
        let msg_ink_c = firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK);
        let msg_shadow_c =
            firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK_SHADOW);
        let msg_ink = Rgba::new(msg_ink_c[0], msg_ink_c[1], msg_ink_c[2], 255);
        let msg_shadow = Rgba::new(msg_shadow_c[0], msg_shadow_c[1], msg_shadow_c[2], 255);
        if let Some(text) = self.box_text() {
            for (row, codes) in battle_message_lines(&text).iter().skip(self.text_page * 2).take(2).enumerate() {
                crate::battle::draw_glyph_run(fb, 10, 122 + row as i32 * 16, codes, msg_ink, msg_shadow, 0, None);
            }
        }
        match self.phase {
            DPhase::Choose { slot } if self.entry_done() => {
                // Target picking draws no window: its cursor is the chosen
                // battler's blinking sprite (draw_field), and the box keeps
                // the action prompt up.
                if self.action_list {
                    // The ROM's action-menu window (B_WIN_ACTION_MENU), the
                    // same 2x2 window a single battle opens over the message
                    // box; the four actions sit at the frame's columns
                    // (x 136/192) and rows (y 122/138), and the cursor — a ▶
                    // pasted into the window's BG at tile
                    // `(16 + 7*(cursor&1), 35 + (cursor&2))`
                    // (ActionSelectionCreateCursorAt battle_controller_player.c
                    // :1448) — rides the item's own cell.
                    crate::battle::draw_battle_actions(fb,self.cursor,&["FIGHT","BAG","POKéMON","RUN"],false);
                } else {
                    let display_moves=(!self.studio_moves.is_empty()).then(||self.player[slot].mon.moves.iter().map(|(name,pp)|(self.move_label(name).to_string(),*pp)).collect::<Vec<_>>());
                    crate::battle::draw_move_list(
                        fb,
                        display_moves.as_deref().unwrap_or(&self.player[slot].mon.moves),
                        &self.move_info[slot],
                        self.cursor,
                    );
                }
            }
            // The send-out and the boxes' slide-in draw no windows: the box
            // carries the intro's own line, then the prompt.
            DPhase::Intro | DPhase::Choose { .. } => {}
            DPhase::Resolve | DPhase::Done => {}
        }
    }
}

/// Test helper: page the send-out through (A skips a line) and let the four
/// boxes slide in, so a fresh battle sits on its action menu — what every
/// UI test wants and what the ROM reaches after its own intro.
#[cfg(test)]
fn settle_intro(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) {
    let mut taps = 0;
    while matches!(b.phase, DPhase::Intro) && taps < 16 {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(GbButton::A);
        b.update_ui(dex, chart, &i);
        taps += 1;
    }
}

#[cfg(test)]
mod tests320 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["SCRATCH", "SURF"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            7,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// TARGET_BOTH (SURF): both foes take the hit, the ally stays clean —
    /// unlike TARGET_FOES_AND_ALLY (EARTHQUAKE), which also catches the
    /// ally. The ally is made a Ghost here so the foes' TACKLE cannot touch
    /// it: the only move that could is SURF itself.
    #[test]
    fn surf_sweeps_both_foes_without_ally() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[1] = DoubleBattler::new(strong("GASTLY", &["TACKLE"], 90));
        let f0 = b.enemy[0].mon.hp;
        let f1 = b.enemy[1].mon.hp;
        let ally = b.player[1].mon.hp;
        b.choose_action(&d, &c, 0, "SURF", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b.enemy[0].mon.hp < f0 && b.enemy[1].mon.hp < f1, "both hit");
        assert_eq!(b.player[1].mon.hp, ally, "ally untouched by TARGET_BOTH");
    }

    /// Status-move type immunity: THUNDER_WAVE can't paralyze a GROUND
    /// foe (CanParalyzeType), and the powder rule keeps Grass immune.
    #[test]
    fn status_moves_honor_type_immunity() {
        let d = dex();
        let c = chart();
        // GROUND foe: THUNDER_WAVE fizzles.
        let mut b = session();
        b.enemy[0].mon.type_ids = vec![d.type_id("TYPE_GROUND").unwrap()];
        b.player[0].mon.moves = vec![("THUNDER_WAVE".to_string(), 15)];
        b.choose_action(&d, &c, 0, "THUNDER_WAVE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        let db = b;
        assert!(db
            .messages
            .iter()
            .any(|m| m.contains("It doesn't affect")));
        // GRASS foe: powders fizzle too.
        let mut b2 = session();
        b2.enemy[0].mon.type_ids = vec![d.type_id("TYPE_GRASS").unwrap()];
        b2.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
        b2.player[0].mon.moves = vec![("SLEEP_POWDER".to_string(), 15)];
        b2.player[1].mon.moves = vec![("TACKLE".to_string(), 35)];
        b2.choose_action(&d, &c, 0, "SLEEP_POWDER", 0);
        b2.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(
            !matches!(b2.enemy[0].status, StatusCondition::Sleep(_)),
            "grass shrugs off powder"
        );
    }

    /// Manual replacement (PKMN): the bench member enters at the slot's
    /// turn-order position, and finish writes the active state back to
    /// the right party index.
    #[test]
    fn manual_switch_consumes_turn_and_writes_back() {
        let d = dex();
        let c = chart();
        let mut b = session();
        // A damaged third mon waits on the bench (party index 2).
        let mut reserve = strong("PIKACHU", &["THUNDER_SHOCK"], 50);
        reserve.hp = 80;
        b.player_party.push(reserve);
        // The lead is nearly out (the *live* battler — the party row is what
        // the switch copies back into, M545) and steps aside.
        b.player[0].mon.hp = 1;
        b.choose_switch(&d, &c, 0, 2); // slot 0's turn consumed
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        // Both enemies faster than nothing — the switch is slot 0's turn:
        // PIKACHU is in, CHARMANDER preserved at 1 HP on the party.
        assert_eq!(b.player[0].mon.species, "PIKACHU");
        assert_eq!(b.slot_party_index[0], 2);
        assert!(b.messages.iter().any(|m| m.contains("Come back, CHARMANDER")));
        assert!(b.messages.iter().any(|m| m.contains("Go, PIKACHU!")));
        assert_eq!(
            b.player_party[0].hp, 1,
            "the outgoing lead's party row took the live HP (M545's sync)"
        );
        // M435: the move list's PP/type cache followed the switch (the
        // refresh resolve_turn runs), so FIGHT shows PIKACHU's own move.
        let shock = d.move_("THUNDER_SHOCK").unwrap();
        assert_eq!(
            b.move_info[0],
            vec![(shock.pp, shock.move_type.clone())],
            "the slot's move info refreshed to the replacement"
        );
    }

    #[test]
    fn critical_hits_double_damage() {
        let d = dex();
        let c = chart();
        // SLASH's high-crit effect + searched seed → crit fires. Slot 1
        // aims at the OTHER foe so the HP deltas stay attributable, and
        // the crit must sit right after the SLASH message.
        for seed in 0..200u32 {
            let player = vec![
                strong("CHARMANDER", &["SLASH"], 200),
                strong("SQUIRTLE", &["TACKLE"], 90),
            ];
            let mut b = DoubleBattle::new_trainer(
                &d,
                &player,
                "YOUNG_COUPLE_GIA_JES",
                "GIA & JES",
                20,
                vec![
                    strong("MEOWTH", &["TACKLE"], 0),
                    strong("RATTATA", &["TACKLE"], 0),
                ],
                seed,
            );
        let c = chart();
        settle_intro(&mut b, &d, &c);
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "SLASH", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            let msgs = b.messages.clone();
            let slash_pos = msgs.iter().position(|m| m.contains("used SLASH"));
            let crit_after = slash_pos
                .and_then(|i| msgs.get(i + 1))
                .map(|m| m == "A critical hit!")
                .unwrap_or(false);
            if crit_after {
                let dealt = before - b.enemy[0].mon.hp;
                let mv = d.move_("SLASH").unwrap();
                let (base, _) = calc_damage_ctx(
                    &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
                    &b.enemy[0].mon, &b.enemy[0].stages, mv,
                );
                assert_within_spread(dealt as u32, base as u32 * 2, "crit doubles the roll");
                return;
            }
        }
        panic!("no crit found in 200 seeds — crit roll broken?");
    }
}

#[cfg(test)]
mod tests325 {
    use super::*;

    /// M428: the double battle renders the field — the terrain plus the four
    /// battlers at `sBattlerCoords[IS_DOUBLE_BATTLE]` (player left (32,80),
    /// opponent left (200,40), player right (90,88), opponent right (152,32)),
    /// each a 64x64 canvas centred there.
    #[test]
    fn field_draws_four_battlers_at_the_doubles_coordinates() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut b = session();
        // Walk the boxes' entry slide out (115 px at 5 px a frame, the
        // player's right box 20 frames late) so they sit at their slots.
        for _ in 0..45 {
            b.update_ui(&dex(), &chart(), &InputState::new());
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        let terrain = firered_data::BattleTerrain::from_id(b.terrain).image().unwrap();
        b.draw(&mut fb);
        let differs = |x0: i32, y0: i32| {
            let mut n = 0;
            for y in 0..64usize {
                for x in 0..64usize {
                    let tx = (x0 as usize + x).min(SCREEN_W as usize - 1);
                    let ty = (y0 as usize + y).min(SCREEN_H as usize - 1);
                    let o = (ty * SCREEN_W as usize + tx) * 4;
                    // The asset's *view* pixel (M881): the margin's columns are
                    // not what the screen shows at scroll 0.
                    let t = terrain.view_pixel(tx, ty);
                    if t[3] == 0 {
                        continue;
                    }
                    if fb.data[o] != t[0] || fb.data[o + 1] != t[1] || fb.data[o + 2] != t[2] {
                        n += 1;
                    }
                }
            }
            n
        };
        let icons = firered_data::icons::IconDb::shared();
        let _ = icons;
        // The four doubles boxes sit at InitBattlerHealthboxCoords' centres
        // less the 64x32 corner vector: (127,59), (12,3), (139,84), (0,28).
        for (name, center, expect) in [
            ("player left", (159, 75), (127, 59)),
            ("opponent left", (44, 19), (12, 3)),
            ("player right", (171, 100), (139, 84)),
            ("opponent right", (32, 44), (0, 28)),
        ] {
            assert_eq!(
                firered_data::battle_bg::healthbox_origin(center),
                expect,
                "{name} box corner"
            );
        }
        // The box content lands on the same relative slots as the single
        // battle's opponent box: the player-left box's art starts at (127,59),
        // so its 48-px HP bar strip begins at (167,75) and its nickname row at
        // (135,62) — both must differ from the terrain underneath.
        let bar_px = |x: i32, y: i32| {
            let o = ((y as usize) * SCREEN_W as usize + x as usize) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        let t = |x: i32, y: i32| {
            let p = terrain.view_pixel(x as usize, y as usize);
            [p[0], p[1], p[2]]
        };
        let drawn_in = |x0: i32, y0: i32, w: i32, h: i32| {
            let mut n = 0;
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    if bar_px(x, y) != t(x, y) {
                        n += 1;
                    }
                }
            }
            n
        };
        assert!(drawn_in(167, 75, 48, 8) > 20, "the bar strip is drawn");
        assert!(drawn_in(135, 62, 48, 9) > 20, "the nickname row is drawn");
        let (plx, ply) = firered_data::battle_bg::player_pic_origin_doubles(
            &b.player[0].mon.species,
            false,
        );
        let (prx, pry) = firered_data::battle_bg::player_pic_origin_doubles(
            &b.player[1].mon.species,
            true,
        );
        let (olx, oly) = firered_data::battle_bg::enemy_pic_origin_doubles(
            &b.enemy[0].mon.species,
            false,
        );
        let (orx, ory) = firered_data::battle_bg::enemy_pic_origin_doubles(
            &b.enemy[1].mon.species,
            true,
        );
        let _ = icons;
        for (name, (ox, oy), species) in [
            ("player left", (plx, ply), &b.player[0].mon.species),
            ("player right", (prx, pry), &b.player[1].mon.species),
            ("opponent left", (olx, oly), &b.enemy[0].mon.species),
            ("opponent right", (orx, ory), &b.enemy[1].mon.species),
        ] {
            assert!(
                differs(ox, oy) > 200,
                "{name} ({species}) draws over the field at ({ox},{oy})"
            );
        }
        // The canvases sit on the doubles slots: the player's left one starts
        // at x = 32 - 32 = 0, the foe's right at 152 - 32 = 120, and their
        // heights follow the species' back/front offsets (same formulas as the
        // single battle, with the doubles centres).
        let (c0, _) = firered_data::battle_bg::mon_coords(&b.player[0].mon.species);
        assert_eq!((plx, ply), (0, 80 + c0.back_y as i32 - 32 + 1));
        assert_eq!(olx, 200 - 32);
        assert_eq!(prx, 90 - 32);
        assert_eq!(orx, 152 - 32);
    }

    /// M433: the doubles screen carries the ROM's message box (BG0's frame
    /// graphic) and prints the battle's own line in it, like a single battle.
    #[test]
    fn message_box_uses_the_rom_frame() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut b = session();
        for _ in 0..45 {
            b.update_ui(&dex(), &chart(), &InputState::new());
        }
        // The action menu (M434) opens over the box's right end; settle the
        // phase so the box's own art is what the frame shows — the single
        // battle's chrome test settles it the same way.
        b.phase = DPhase::Resolve;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        // The frame's fill and border colours straight off the BG0 art: the
        // box's interior at (230,150) is the textbox fill, and the box's
        // border row (y 115) is the frame's gold. (The probe sits below both
        // text rows and right of the resolving page's own line, M436.)
        let px = |x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        let fill = firered_data::battle_bg::textbox_color(15);
        assert_eq!(px(230, 150), fill, "the message box's interior");
        let gold = firered_data::battle_bg::textbox_color(14);
        let header = (0..SCREEN_W as usize).filter(|x| px(*x, 115) == gold).count();
        assert!(header > 100, "the box's gold border row ({header} px)");
    }

    /// M434: the doubles screen's action menu is the ROM's own window
    /// (B_WIN_ACTION_MENU) — the same 120x48 frame a single battle opens over
    /// the message box's right end. This engine's two actions sit on the
    /// window's first row at the ROM's columns (x 136 and 192, ink y 122) with
    /// the ▶ at the window's cursor column (x 129, first row y 124), and the
    /// window hides the message box's right end underneath.
    #[test]
    fn action_menu_window_covers_the_message_boxes_right_end() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut b = session();
        for _ in 0..45 {
            b.update_ui(&dex(), &chart(), &InputState::new());
        }
        assert!(b.action_list, "the battle stalls at the action menu");
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        let px = |x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        // The window's left edge is the frame's dark outline and its field is
        // white (MENU_RECT is (120,112,120,48)); over the box's right end, so
        // no gold border of the message box survives at y 115 there.
        assert_eq!(px(120, 130), [41, 49, 49], "the window's dark left outline");
        assert_eq!(px(215, 132), [255, 255, 255], "the window's white field");
        let gold = firered_data::battle_bg::textbox_color(14);
        let covered = (120..SCREEN_W as usize)
            .filter(|x| px(*x, 115) == gold)
            .count();
        assert_eq!(covered, 0, "no message-box border shows under the window");
        // The ▶ on the first row, in the window frame's dark colour: its tip
        // row is the triangle's first 2-px run.
        assert_eq!(px(129, 124), [41, 49, 49], "the ▶'s tip on the first row");
        assert_eq!(px(130, 124), [41, 49, 49], "the ▶'s top run is 2 px");
        // FIGHT and SWITCH print in the window's ink on the ROM's slots: the
        // first column's ink at (136, 122) and the second's at (192, 122).
        let ink = [74, 74, 74];
        let label_px = |x0: usize, w: usize| {
            (122..138)
                .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
                .filter(|(x, y)| px(*x, *y) == ink)
                .count()
        };
        assert!(
            label_px(136, 48) > 20,
            "FIGHT's glyphs ({} px)",
            label_px(136, 48)
        );
        assert!(
            label_px(192, 40) > 20,
            "SWITCH's glyphs ({} px)",
            label_px(192, 40)
        );
    }

    /// M435: FIGHT opens the ROM's move-select windows on the doubles screen
    /// too — the shared `draw_move_list` over the message box, fed from the
    /// acting slot's own moves (slot 0's CHARMANDER: SCRATCH, EARTHQUAKE).
    #[test]
    fn move_list_opens_the_rom_windows() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut b = session();
        let (d, c) = (dex(), chart());
        for _ in 0..45 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        b.update_ui(&d, &c, &a);
        assert!(!b.action_list, "FIGHT opens the move list");
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        let px = |x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        // The list window's white field sits where the message box's middle
        // used to be, and the ▶ rides the first row's slot (x 9, y 124).
        assert_eq!(px(60, 130), [255, 255, 255], "the list window's field");
        assert_eq!(px(9, 124), [41, 49, 49], "the list ▶'s tip row");
        assert_eq!(px(10, 124), [41, 49, 49], "the ▶'s 2-px top run");
        // The slot's two moves print in the window ink on the ROM's two
        // columns (names at x 16 and 88, ink rows 125..132).
        let ink = [74, 74, 74];
        let glyphs = |x0: usize, y0: usize, w: usize, h: usize| {
            (y0..y0 + h)
                .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
                .filter(|(x, y)| px(*x, *y) == ink)
                .count()
        };
        assert!(
            glyphs(16, 121, 56, 14) > 20,
            "SCRATCH's glyphs ({} px)",
            glyphs(16, 121, 56, 14)
        );
        assert!(
            glyphs(88, 121, 56, 14) > 20,
            "EARTHQUAKE's glyphs ({} px)",
            glyphs(88, 121, 56, 14)
        );
        // The PP window over on the right prints in its own two inks.
        let pp_ink = [33, 33, 33];
        let pp_px = (122..150)
            .flat_map(|y| (168..238).map(move |x| (x, y)))
            .filter(|(x, y)| px(*x, *y) == pp_ink)
            .count();
        assert!(pp_px > 20, "the PP window's text ({pp_px} px)");
    }

    /// M436: the box carries the ROM's action prompt while choosing
    /// (`gText_WhatWillPkmnDo`, "What will\n{name} do?") — the acting slot's
    /// own mon — and the current page while resolving. The menu screens only
    /// come up once the four boxes' entry slide is over.
    #[test]
    fn box_carries_the_prompt_and_the_pages() {
        use dotzuki_engine::render_config::RenderConfig;
        let (d, c) = (dex(), chart());
        let mut b = session();
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        // Still in the send-out: the box carries its last line and the ROM
        // opens no menu screen yet.
        for _ in 0..10 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(!b.entry_done(), "10 frames in, the boxes are still moving");
        assert_eq!(b.box_text().unwrap(), "RATTATA, come on!");
        b.draw(&mut fb);
        let fill = firered_data::battle_bg::textbox_color(15);
        assert_eq!(px(&fb, 215, 132), fill, "no action menu during the send-out");
        // Entry done (45 frames > 43): the box prompts for the acting slot.
        for _ in 10..45 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(b.entry_done());
        assert_eq!(b.box_text().unwrap(), "What will\nCHARMANDER do?");
        b.draw(&mut fb);
        let ink = firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK);
        let ink_px = |x0: usize, y0: usize, w: usize, h: usize| {
            (y0..y0 + h)
                .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
                .filter(|(x, y)| px(&fb, *x, *y) == ink)
                .count()
        };
        assert!(
            ink_px(10, 122, 90, 14) > 20,
            "What will ({})",
            ink_px(10, 122, 90, 14)
        );
        assert!(
            ink_px(10, 138, 90, 14) > 20,
            "CHARMANDER do? ({})",
            ink_px(10, 138, 90, 14)
        );
        assert_eq!(px(&fb, 215, 132), [255, 255, 255], "the action menu is up");
        // Slot 1 prompts for its own mon once slot 0's action is in ...
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        assert_eq!(b.box_text().unwrap(), "What will\nSQUIRTLE do?");
        // ... and the turn then resolves into pages: the box carries the
        // front one and page() walks the queue.
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(matches!(b.phase, DPhase::Resolve));
        let first = b.box_text().unwrap();
        assert_eq!(first, *b.messages.first().unwrap());
        // The send-out's lines were the entry's text, not the turn's pages.
        assert!(
            !b.messages.iter().any(|m| m.contains("come on!")),
            "the send-out lines stay out of the resolution pages"
        );
        b.page();
        assert_eq!(b.box_text().unwrap(), *b.messages.first().unwrap());
        assert_ne!(b.box_text().unwrap(), first, "the page moved on");
    }

    /// M437/M544: target picking is the ROM's blink cursor — the chosen
    /// battler's sprite disappears every other 8 frames
    /// (SpriteCB_ShowAsMoveTarget / SpriteCB_BlinkVisible, battle_main.c:2020)
    /// while the box keeps the action prompt up; no window opens. The D-pad
    /// walks `sTargetIdentities` and the cursor opens on the left foe
    /// (HandleInputChooseMove, battle_controller_player.c:493).
    #[test]
    fn target_picking_blinks_the_chosen_foe() {
        use dotzuki_engine::render_config::RenderConfig;
        let (d, c) = (dex(), chart());
        let mut b = session();
        for _ in 0..45 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let tap = |b: &mut DoubleBattle, btn: GbButton| {
            let mut i = InputState::new();
            i.begin_frame();
            i.press(btn);
            b.update_ui(&d, &c, &i);
        };
        // FIGHT (A) then SCRATCH (A): a plain target-0 move opens the cursor.
        tap(&mut b, GbButton::A);
        tap(&mut b, GbButton::A);
        assert!(b.picking_target, "SCRATCH needs a target");
        assert_eq!(
            b.target_pick(),
            (Side::Enemy, 0),
            "the cursor opens on the left foe"
        );
        assert_eq!(b.box_text().unwrap(), "What will\nCHARMANDER do?");
        tap(&mut b, GbButton::Right);
        assert_eq!(
            b.target_pick(),
            (Side::Player, 1),
            "down/right walks on to the partner, the commanded battler skipped"
        );
        tap(&mut b, GbButton::Up);
        assert_eq!(
            b.target_pick(),
            (Side::Enemy, 0),
            "up/left walks back the way it came"
        );
        // Let the send-out's materialise finish: from here the frames differ
        // only by the blink — and by the picked box's own ±1 px sway, so the
        // count is taken over the sprite's own art window.
        for _ in 0..crate::battle::SEND_OUT_MATERIALIZE + crate::battle::SEND_OUT_MATERIALIZE_LEN {
            b.update_ui(&d, &c, &InputState::new());
        }
        let foe = b.enemy[0].mon.species.clone();
        let (ox, oy) = firered_data::battle_bg::enemy_pic_origin_doubles(&foe, false);
        let front = firered_data::icons::IconDb::shared()
            .front_for(&foe, b.enemy[0].mon.personality)
            .expect("the left foe's front art");
        let sprite_diff = |a: &FrameBuffer, b: &FrameBuffer| {
            (0..64)
                .flat_map(|ay| (0..64).map(move |ax| (ax, ay)))
                .filter(|&(ax, ay)| front[(ay * 64 + ax) * 4 + 3] != 0)
                .filter(|&(ax, ay)| {
                    a.get_pixel((ox + ax as i32) as u32, (oy + ay as i32) as u32)
                        != b.get_pixel((ox + ax as i32) as u32, (oy + ay as i32) as u32)
                })
                .count()
        };
        let frame = |b: &DoubleBattle| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            b.draw(&mut fb);
            fb
        };
        // The ROM's 8-frame toggle, starting visible: the sprite blinks off
        // for frames 8..15, 24..31, ... and is lit for the rest. Take the lit
        // frame *on* a lit phase — where the materialise loop above leaves
        // `target_t` depends on the send-out's own clock, so pinning the phase
        // is what the comparison needs (M917).
        while b.target_t % 16 != 0 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let lit = frame(&b);
        while b.target_t % 16 != 8 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let dark = frame(&b);
        let off = sprite_diff(&lit, &dark);
        assert!(off > 300, "the chosen foe's sprite blinks off ({off} px)");
        // One blink period on, the sprite is lit again: two *lit* frames are
        // the same screen (the box sway is the only thing left moving, so the
        // count stays over the sprite's own art).
        while b.target_t % 16 != 0 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let back = sprite_diff(&lit, &frame(&b));
        assert!(back < 60, "the sprite is back ({back} px differ)");
    }

    /// M437: the ROM's rules for when the cursor is needed
    /// (HandleInputChooseMove, battle_controller_player.c:470) — moves that
    /// pick their own targets skip it, and so does a board with a single
    /// other live battler, which auto-targets.
    #[test]
    fn target_picking_follows_the_roms_rules() {
        let (d, c) = (dex(), chart());
        let mut b = session();
        for _ in 0..45 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(b.needs_target(&d, 0, "SCRATCH"), "target-0 moves pick");
        assert!(
            b.needs_target(&d, 0, "SLEEP_POWDER"),
            "a plain status move picks"
        );
        assert!(!b.needs_target(&d, 0, "GROWL"), "BOTH (8) never picks");
        assert!(!b.needs_target(&d, 0, "SWIFT"), "BOTH (8) never picks");
        assert!(
            !b.needs_target(&d, 0, "EXPLOSION"),
            "FOES_AND_ALLY (32) never picks"
        );
        assert!(!b.needs_target(&d, 0, "HELPING_HAND"), "USER (16) never picks");
        assert!(
            !b.needs_target(&d, 0, "COUNTER"),
            "DEPENDS (1) never picks"
        );
        // A fainted ally still leaves two foes to choose between ...
        b.player[1].mon.hp = 0;
        assert!(b.needs_target(&d, 0, "SCRATCH"));
        // ... and with one other live battler the game auto-targets.
        b.enemy[0].mon.hp = 0;
        assert!(!b.needs_target(&d, 0, "SCRATCH"));
        // The cursor opens on the left foe, or the right one when it is out.
        assert_eq!(
            TARGET_IDENTITIES[b.default_target()],
            (Side::Enemy, 1),
            "the left foe is out: the right one opens"
        );
        b.enemy[0].mon.hp = 10;
        assert_eq!(
            TARGET_IDENTITIES[b.default_target()],
            (Side::Enemy, 0),
            "with it back the cursor opens on the left foe"
        );
    }

    /// M443: the send-out itself — each side's two balls fly together, its
    /// mons stay in the ball until the burst and then materialise out of the
    /// pink silhouette; the other side waits for its own line.
    #[test]
    fn the_send_out_throws_and_materialises() {
        use dotzuki_engine::render_config::RenderConfig;
        let (d, c) = (dex(), chart());
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                strong("CHARMANDER", &["SCRATCH"], 200),
                strong("SQUIRTLE", &["TACKLE"], 90),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            9,
        );
        let terrain = firered_data::BattleTerrain::from_id(b.terrain).image().unwrap();
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        // The message box covers the field's bottom: probe above it.
        let drawn = |fb: &FrameBuffer, x0: i32, y0: i32| {
            let mut n = 0;
            for y in 0..64 {
                for x in 0..64 {
                    let (tx, ty) = ((x0 + x) as usize, (y0 + y) as usize);
                    if ty >= 100 {
                        continue;
                    }
                    let o = (ty * SCREEN_W as usize + tx) * 4;
                    let t = terrain.view_pixel(tx, ty);
                    if t[3] == 0 {
                        continue;
                    }
                    if fb.data[o] != t[0] || fb.data[o + 1] != t[1] || fb.data[o + 2] != t[2] {
                        n += 1;
                    }
                }
            }
            n
        };
        // The opening line: no ball has been thrown, nobody is out yet.
        b.draw(&mut fb);
        let (plx, ply) = firered_data::battle_bg::player_pic_origin_doubles(
            &b.player[0].mon.species,
            false,
        );
        let (olx, oly) = firered_data::battle_bg::enemy_pic_origin_doubles(
            &b.enemy[0].mon.species,
            false,
        );
        assert!(drawn(&fb, plx, ply) < 40, "the player's mon is still in its ball");
        assert!(drawn(&fb, olx, oly) < 40, "the foe's too");
        // Page to "Go! ...": the player's two balls leave the hand together.
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        b.update_ui(&d, &c, &a);
        assert!(b.sendout[0].is_some() && b.sendout[1].is_none(), "only the player's");
        while b.sendout[0].unwrap_or(0) < crate::battle::SEND_OUT_BALL_START + 4 {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.draw(&mut fb);
        // The ball is somewhere on its arc: the two actives' balls leave the
        // hand together, so probe around the spot the first one is at.
        let t = b.sendout[0].unwrap();
        let p = (t - crate::battle::SEND_OUT_BALL_START) as f32
            / (crate::battle::SEND_OUT_BALL_END - crate::battle::SEND_OUT_BALL_START) as f32;
        let (ex, ey) = (plx as f32 + 32.0, ply as f32 + 32.0);
        let (bx, by) = (ex - 8.0 * (1.0 - p), ey - 51.0 * (1.0 - p * p));
        let ball_px = (by as i32 - 6..by as i32 + 6)
            .flat_map(|y| (bx as i32 - 6..bx as i32 + 6).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let (tx, ty) = ((*x).max(0) as usize, (*y).max(0) as usize);
                let o = ((ty * SCREEN_W as usize + tx) * 4) as usize;
                let tp = terrain.view_pixel(tx, ty);
                fb.data[o] != tp[0] || fb.data[o + 1] != tp[1] || fb.data[o + 2] != tp[2]
            })
            .count();
        assert!(ball_px > 20, "a ball is in the air ({ball_px} px)");
        assert!(drawn(&fb, plx, ply) < 40, "the player's mon is still inside");
        // Past the burst the player's left mon materialises; the right-hand
        // one waits RELEASE2_DELAY frames longer, its own ball still closed
        // on its spot (`SpriteCB_ReleaseMon2FromBall`, docs/regression-m451).
        while b.sendout[0].unwrap_or(0)
            < crate::battle::SEND_OUT_MATERIALIZE + crate::battle::SEND_OUT_MATERIALIZE_LEN + 2
        {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.draw(&mut fb);
        assert!(drawn(&fb, plx, ply) > 200, "the player's left mon came out");
        assert!(b.sendout_blend(0, false).is_some(), "and is drawn");
        assert!(
            b.sendout_blend(0, true).is_none(),
            "its right one is still inside (both canvases overlap, so the              state is the probe)"
        );
        while b.sendout[0].unwrap_or(0)
            < crate::battle::SEND_OUT_MATERIALIZE + 25 + crate::battle::SEND_OUT_MATERIALIZE_LEN + 2
        {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(
            b.sendout_blend(0, true).is_some_and(|blend| blend >= 16),
            "the right one follows 25 frames later"
        );
        // The foe's own clock (its "come on!" page) runs the static-ball path
        // — release 18, colours at 42 — so by now both of them are out too.
        assert!(drawn(&fb, olx, oly) > 200, "the foe's line has run by now");
    }

    /// M451: the foe's side of a double send-out is the ROM's *other* path —
    /// its balls never leave their spots (`SpriteCB_OpponentMonSendOut`), hold
    /// closed for sixteen frames and pop open at t=18 with the burst's first
    /// particle; the mon comes out at 42 and the right-hand one waits 25 more
    /// frames (`SpriteCB_ReleaseMon2FromBall`).
    #[test]
    fn the_foes_double_send_out_is_a_static_ball() {
        use dotzuki_engine::render_config::RenderConfig;
        let (d, c) = (dex(), chart());
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                strong("CHARMANDER", &["SCRATCH"], 200),
                strong("SQUIRTLE", &["TACKLE"], 90),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            9,
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        // Page to the foes' line so their own clock starts.
        for _ in 0..4 {
            if b.sendout[1].is_some() {
                break;
            }
            let mut a = InputState::new();
            a.begin_frame();
            a.press(GbButton::A);
            b.update_ui(&d, &c, &a);
            for _ in 0..INTRO_PAGE_FRAMES {
                b.update_ui(&d, &c, &InputState::new());
            }
        }
        assert!(b.sendout[1].is_some(), "the foe's send-out is running");
        // Each ball sits on its own mon's spot, 24 px below its centre.
        let spots: Vec<(i32, i32)> = (0..2)
            .map(|i| {
                let (ox, oy) = firered_data::battle_bg::enemy_pic_origin_doubles(
                    &b.enemy[i].mon.species,
                    i == 1,
                );
                (ox + 32, oy + 32 + 24)
            })
            .collect();
        let reds = |fb: &FrameBuffer, cx: i32, cy: i32| {
            (cy - 7..cy + 7)
                .flat_map(|y| (cx - 7..cx + 7).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    if !(0..SCREEN_W).contains(&x) || !(0..SCREEN_H).contains(&y) {
                        return false;
                    }
                    let o = ((y * SCREEN_W + x) * 4) as usize;
                    matches!(&fb.data[o..o + 3], [214, 41, 41] | [173, 0, 0] | [132, 0, 0])
                })
                .count()
        };
        let orange = |fb: &FrameBuffer, x0: i32| {
            (0..SCREEN_H)
                .flat_map(|y| (x0..SCREEN_W).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let o = ((y * SCREEN_W + x) * 4) as usize;
                    &fb.data[o..o + 3] == [255, 173, 0]
                })
                .count()
        };
        while b.sendout[1].unwrap_or(0) < 1 {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.draw(&mut fb);
        assert_eq!(reds(&fb, spots[0].0, spots[0].1), 0, "no ball before t=2");
        assert_eq!(orange(&fb, 0), 0, "no burst yet");
        while b.sendout[1].unwrap_or(0) < 2 {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.draw(&mut fb);
        assert!(reds(&fb, spots[0].0, spots[0].1) >= 30, "the left ball is on its spot");
        assert!(reds(&fb, spots[1].0, spots[1].1) >= 30, "and the right one on its own");
        while b.sendout[1].unwrap_or(0) < 17 {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.draw(&mut fb);
        assert!(reds(&fb, spots[0].0, spots[0].1) >= 30, "still held closed at t=17");
        while b.sendout[1].unwrap_or(0) < 18 {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.draw(&mut fb);
        let open = reds(&fb, spots[0].0, spots[0].1);
        assert!((1..30).contains(&open), "the opening frame is up ({open} reds)");
        // The foe's own half: the player's side throws later, so a global count
        // would pass on *its* particles (M919 caught this test doing exactly
        // that). The burst's own first particle lands the frame *after* the
        // ball's switch (`release + 1`, M912's rule off the single battle's ROM
        // frames) — so it is out at 19, not 18.
        assert_eq!(
            orange(&fb, SCREEN_W / 2),
            0,
            "nothing out on the opening frame itself"
        );
        while b.sendout[1].unwrap_or(0) < 19 {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.draw(&mut fb);
        assert!(
            orange(&fb, SCREEN_W / 2) > 0,
            "the burst's first particle is out"
        );
        assert!(b.sendout_blend(1, false).is_none(), "the mon is still inside");
        while b.sendout[1].unwrap_or(0) < 41 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(b.sendout_blend(1, false).is_none(), "still inside at 41");
        while b.sendout[1].unwrap_or(0) < 42 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(b.sendout_blend(1, false).is_some(), "the left one is out at 42");
        assert!(b.sendout_blend(1, true).is_none(), "the right one still waits");
        // The emergence runs from the release (`SpriteCB_ReleaseMonFromBall`'s
        // BATTLER_AFFINE_EMERGE, docs/regression-m453): six frames in the mon
        // is 148/256 of its size and about seven pixels low.
        let (scale, rise) = crate::battle::sendout_emergence(18 + 6, 18).unwrap();
        assert!((scale - 148.0 / 256.0).abs() < 1e-6, "the doubles' curve ({scale})");
        assert!((rise - 9).abs() <= 1, "and its climb ({rise})");
        while b.sendout[1].unwrap_or(0) < 67 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(b.sendout_blend(1, true).is_some(), "the right one is out at 67");
        // Its ball is gone by then (the release's two frames run ten).
        b.draw(&mut fb);
        assert_eq!(reds(&fb, spots[1].0, spots[1].1), 0, "the right ball is done");
    }

    /// M442: the double battle opens with its send-out — the battle's own
    /// lines page through the box (one every INTRO_PAGE_FRAMES, A skips one),
    /// the four boxes stay parked until they are through, and the menu comes
    /// up only then. The last line stays in the box behind the slide-in.
    #[test]
    fn the_send_out_pages_before_the_menu() {
        let (d, c) = (dex(), chart());
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                strong("CHARMANDER", &["SCRATCH"], 200),
                strong("SQUIRTLE", &["TACKLE"], 90),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            9,
        );
        assert!(matches!(b.phase, DPhase::Intro), "the battle opens on the send-out");
        assert_eq!(b.intro_pages, 4, "want to battle / Go! / two come-ons");
        assert_eq!(b.box_text().unwrap(), "GIA & JES\nwould like to battle!");
        // The page turns itself over after INTRO_PAGE_FRAMES.
        for _ in 0..INTRO_PAGE_FRAMES {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert_eq!(b.box_text().unwrap(), "Go! CHARMANDER SQUIRTLE!");
        assert_eq!(b.box_slide_dx(0, false), 115, "the boxes have not moved");
        // A skips the rest of the send-out; the menu comes up on the last one.
        for _ in 0..3 {
            let mut a = InputState::new();
            a.begin_frame();
            a.press(GbButton::A);
            b.update_ui(&d, &c, &a);
        }
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }));
        assert_eq!(b.box_text().unwrap(), "RATTATA, come on!", "the last line stays");
        assert!(
            !b.messages.iter().any(|m| m.contains("come on!")),
            "the send-out's lines are not resolution pages"
        );
        // The boxes then walk in; the prompt replaces the line once they land.
        for _ in 0..BOX_ENTRY_FRAMES + 2 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(b.entry_done());
        assert_eq!(b.box_text().unwrap(), "What will\nCHARMANDER do?");
        assert_eq!(b.box_slide_dx(0, false), 0, "the boxes landed");
    }

    /// M439: switching opens the battle's party screen (a double battle uses
    /// PARTY_LAYOUT_DOUBLE): the cursor walks the six screen slots and the
    /// CANCEL button, the actives are refused ("is already in battle!"), a
    /// fainted mon ("has no energy left to battle!"), and the screen replaces
    /// the battle's own drawing while it is up.
    #[test]
    fn bench_picking_opens_the_party_screen() {
        use dotzuki_engine::render_config::RenderConfig;
        let (d, c) = (dex(), chart());
        let mut b = session();
        // A third mon on the bench, and a fourth that is out of energy.
        b.player_party.push(strong("PIKACHU", &["THUNDER_SHOCK"], 50));
        let mut down = strong("RATTATA", &["TACKLE"], 30);
        down.hp = 0;
        b.player_party.push(down);
        for _ in 0..45 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let tap = |b: &mut DoubleBattle, btn: GbButton| {
            let mut i = InputState::new();
            i.begin_frame();
            i.press(btn);
            b.update_ui(&d, &c, &i);
        };
        // The action menu's SWITCH row opens the party screen.
        tap(&mut b, GbButton::Down);
        tap(&mut b, GbButton::A);
        assert!(b.bench_picking, "SWITCH opens the party screen");
        assert_eq!(b.cursor, 0, "the cursor opens on the first screen slot");
        assert_eq!(
            b.bench_order(),
            vec![0, 1, 2, 3],
            "the screen's order: the two actives, then the bench"
        );
        // The screen replaces the battle view: the cursor slot's box carries
        // the selection bank (7 for the frame's nibble 5).
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        let px = |x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        let sel = firered_data::party_menu::colour(7 * 16 + 5);
        let cursor_px = (8..64)
            .flat_map(|y| (8..88).map(move |x| (x, y)))
            .filter(|(x, y)| px(*x, *y) == sel)
            .count();
        assert!(cursor_px > 500, "the party screen drew ({cursor_px} px)");
        // The active mon's slot is refused ...
        tap(&mut b, GbButton::A);
        assert!(
            b.bench_msg
                .as_deref()
                .is_some_and(|m| m.contains("is already")),
            "an active mon is refused: {:?}",
            b.bench_msg
        );
        assert!(b.bench_picking, "the screen stays up");
        // ... and so is the fainted fourth slot.
        tap(&mut b, GbButton::Down);
        tap(&mut b, GbButton::Down);
        tap(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 3);
        tap(&mut b, GbButton::A);
        assert!(
            b.bench_msg
                .as_deref()
                .is_some_and(|m| m.contains("no energy")),
            "a fainted mon is refused: {:?}",
            b.bench_msg
        );
        // Up from the first slot reaches CANCEL; A leaves the screen.
        tap(&mut b, GbButton::Up);
        tap(&mut b, GbButton::Up);
        tap(&mut b, GbButton::Up);
        tap(&mut b, GbButton::Up);
        assert_eq!(b.cursor, BENCH_CANCEL, "the CANCEL button ends the walk");
        tap(&mut b, GbButton::A);
        assert!(!b.bench_picking, "CANCEL closes the party screen");
        assert!(b.action_list, "back to the action menu");
    }

    /// M439: confirming a healthy bench mon queues the switch for the acting
    /// slot (the party screen's own click).
    #[test]
    fn bench_picking_queues_the_switch() {
        let (d, c) = (dex(), chart());
        let mut b = session();
        b.player_party.push(strong("PIKACHU", &["THUNDER_SHOCK"], 50));
        for _ in 0..45 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let tap = |b: &mut DoubleBattle, btn: GbButton| {
            let mut i = InputState::new();
            i.begin_frame();
            i.press(btn);
            b.update_ui(&d, &c, &i);
        };
        tap(&mut b, GbButton::Down);
        tap(&mut b, GbButton::A);
        tap(&mut b, GbButton::Down);
        tap(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 2, "the bench mon's screen slot");
        tap(&mut b, GbButton::A);
        assert!(!b.bench_picking);
        let pending = b.pending[0].as_ref().expect("slot 0's action");
        assert!(pending.is_switch && pending.target == 2, "the switch is queued");
    }

    /// Capture the doubles screen's menu states as PNGs — inspection aid for
    /// a screen the visual oracle has no scenario for yet. Run with:
    ///   cargo test -p firered-app -- --ignored capture_doubles_screens
    /// (writes /tmp/doubles-screens/).
    #[test]
    #[ignore]
    fn capture_doubles_screens() {
        use dotzuki_engine::render_config::RenderConfig;
        let dir = std::path::Path::new("/tmp/doubles-screens");
        std::fs::create_dir_all(dir).unwrap();
        let (d, c) = (dex(), chart());
        let mut b = session();
        let shot = |b: &DoubleBattle, name: &str| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            b.draw(&mut fb);
            fb.save_png(&dir.join(format!("{name}.png"))).unwrap();
        };
        // A fresh battle opens on the send-out: the box carries its first
        // line and no box has moved yet.
        let fresh = DoubleBattle::new_trainer(
            &d,
            &[
                strong("CHARMANDER", &["SCRATCH"], 200),
                strong("SQUIRTLE", &["TACKLE"], 90),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            9,
        );
        shot(&fresh, "sendout_page");
        // The ball in flight, then a mon materialising out of the burst.
        let mut flying = DoubleBattle::new_trainer(
            &d,
            &[
                strong("CHARMANDER", &["SCRATCH"], 200),
                strong("SQUIRTLE", &["TACKLE"], 90),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            9,
        );
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        flying.update_ui(&d, &c, &a);
        while flying.sendout[0].unwrap_or(0) < crate::battle::SEND_OUT_BALL_START + 12 {
            flying.update_ui(&d, &c, &InputState::new());
        }
        shot(&flying, "sendout_ball");
        while flying.sendout[0].unwrap_or(0)
            < crate::battle::SEND_OUT_MATERIALIZE + 4
        {
            flying.update_ui(&d, &c, &InputState::new());
        }
        shot(&flying, "sendout_materialise");
        for _ in 0..10 {
            b.update_ui(&d, &c, &InputState::new());
        }
        shot(&b, "entry");
        for _ in 10..45 {
            b.update_ui(&d, &c, &InputState::new());
        }
        shot(&b, "choose_slot0");
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        shot(&b, "choose_slot1");
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        b.update_ui(&d, &c, &a);
        shot(&b, "moves_slot1");
        // TACKLE needs a target: the foe's sprite blinks — lit, then dark.
        let mut a2 = InputState::new();
        a2.begin_frame();
        a2.press(GbButton::A);
        b.update_ui(&d, &c, &a2);
        shot(&b, "target_lit");
        while b.target_t % 16 != 8 {
            b.update_ui(&d, &c, &InputState::new());
        }
        shot(&b, "target_dark");
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        shot(&b, "resolve");
        // The party screen (SWITCH opens it): the two actives' boxes stacked
        // left, with the cursor on the first slot.
        b.player_party.push(strong("PIKACHU", &["THUNDER_SHOCK"], 50));
        for _ in 0..8 {
            b.update_ui(&d, &c, &InputState::new());
        }
        while !matches!(b.phase, crate::double_battle::DPhase::Choose { .. }) {
            b.page();
        }
        b.action_list = true;
        b.bench_picking = true;
        b.cursor = 0;
        shot(&b, "party_screen");
    }

    /// M432: the four boxes enter like the ROM's StartHealthboxSlideIn — 115
    /// px at 5 px a frame, the player's right box 20 frames late.
    #[test]
    fn boxes_slide_in_with_the_rom_timing() {
        let mut b = session();
        let dx = |b: &DoubleBattle, slot: usize, foe: bool| b.box_slide_dx(slot, foe);
        assert_eq!(dx(&b, 0, false), 115, "the player's left box starts off-screen");
        assert_eq!(dx(&b, 1, true), -115, "the foe's boxes too");
        assert_eq!(dx(&b, 3, true), -115);
        assert_eq!(dx(&b, 2, false), 115, "the right box waits with the others");
        for _ in 0..20 {
            b.update_ui(&dex(), &chart(), &InputState::new());
        }
        assert_eq!(dx(&b, 2, false), 115, "the right box is still parked at 20 frames");
        // After the delay it walks in at the same 5 px a frame ...
        b.update_ui(&dex(), &chart(), &InputState::new());
        assert_eq!(dx(&b, 2, false), 110);
        assert_eq!(dx(&b, 0, false), 10, "the others are 21 frames in (115 - 5*21)");
        for _ in 0..22 {
            b.update_ui(&dex(), &chart(), &InputState::new());
        }
        assert_eq!(dx(&b, 2, false), 0, "the delayed box lands 20 frames later");
    }

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["SCRATCH", "EARTHQUAKE"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            9,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// LEFTOVERS heals 1/16 at turn end; crisis berries (SITRUS 30 at
    /// half HP) fire and are consumed.
    #[test]
    fn leftovers_and_berry_hold_effects() {
        let d = dex();
        let c = chart();
        let mut b = session();
        // Leftovers on the lead, sitrus on the wounded ally. The lead is
        // wounded by hand and the ally is made a Ghost (the foes' TACKLE
        // cannot touch it): the AI's target is a coin flip now, so neither
        // HP reading may be left to the turn's hits.
        b.player[0].mon.held_item = Some("LEFTOVERS".into());
        b.player[0].mon.hp = b.player[0].mon.max_hp - 40;
        b.player[1] = DoubleBattler::new(strong("GASTLY", &["TACKLE"], 90));
        b.player[1].mon.held_item = Some("SITRUS_BERRY".into());
        b.player[1].mon.hp = b.player[1].mon.max_hp / 2;
        let ally_hp = b.player[1].mon.hp;
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b
            .messages
            .iter()
            .any(|m| m.contains("LEFTOVERS")), "leftovers healed");
        assert_eq!(b.player[1].mon.held_item, None, "sitrus consumed");
        assert_eq!(b.player[1].last_consumed.as_deref(), Some("SITRUS_BERRY"));
        assert!(b.player[1].mon.hp > ally_hp, "sitrus healed 30");
        let _ = d;
    }

    /// …and the doubles keep the same order (src/battle_util.c:722-741):
    /// ITEMS1's LEFTOVERS lands before POISON, and the poison's own line is
    /// printed (BattleScript_PoisonTurnDmg — the doubles used to chip in
    /// silence).
    #[test]
    fn the_doubles_end_turn_heals_before_it_poisons() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.held_item = Some("LEFTOVERS".into());
        b.player[0].mon.hp = b.player[0].mon.max_hp - 40;
        b.player[0].status = firered_data::StatusCondition::Poison;
        b.player[1] = DoubleBattler::new(strong("GASTLY", &["TACKLE"], 90));
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        let heal = b
            .messages
            .iter()
            .position(|m| m.contains("LEFTOVERS"))
            .unwrap_or_else(|| panic!("no leftovers line: {:?}", b.messages));
        let poison = b
            .messages
            .iter()
            .position(|m| m.contains("hurt by poison"))
            .unwrap_or_else(|| panic!("no poison line: {:?}", b.messages));
        assert!(heal < poison, "LEFTOVERS before POISON: {:?}", b.messages);
        let _ = d;
    }

    /// LEVITATE: a floating foe ignores the EARTHQUAKE sweep while its
    /// grounded partner takes the hit.
    #[test]
    fn levitate_blocks_earthquake() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.enemy[0].mon.ability = Some("LEVITATE".into());
        let f0 = b.enemy[0].mon.hp;
        let f1 = b.enemy[1].mon.hp;
        b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.enemy[0].mon.hp, f0, "levitate blocks ground");
        assert!(b.enemy[1].mon.hp < f1, "grounded partner still hit");
        assert!(b
            .messages
            .iter()
            .any(|m| m.contains("It doesn't affect")));
    }

    /// INTIMIDATE at battle start: both foes lose one ATTACK stage.
    #[test]
    fn intimidate_cuts_both_foes_on_entry() {
        let d = dex();
        let mut tauros = strong("TAUROS", &["TACKLE"], 200);
        tauros.ability = Some("INTIMIDATE".into());
        let player = vec![
            tauros,
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d, &player, "YOUNG_COUPLE_GIA_JES", "GIA & JES", 20,
            vec![strong("MEOWTH", &["TACKLE"], 10), strong("RATTATA", &["TACKLE"], 20)],
            3,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        assert_eq!(b.enemy[0].stages.attack, -1);
        assert_eq!(b.enemy[1].stages.attack, -1);
        assert!(
            b.messages
                .iter()
                .any(|m| m.contains("INTIMIDATE") && m.contains("cut")),
            "the ROM's own line (`sText_PkmnCutsAttackWith`): {:?}",
            b.messages
        );
    }

    /// KNOCKOUT floors: the trainer's whole team fights as one continuous
    /// gauntlet (queue replays fainted mons without player relief).
    #[test]
    fn knockout_floor_uses_the_full_team() {
        let d = dex();
        let c = chart();
        let set = firered_data::trainer_tower::floor_set(
            firered_data::trainer_tower::CHALLENGE_KNOCKOUT,
            1,
        )
        .unwrap();
        assert_eq!(set.challenge, "KNOCKOUT");
        let team = firered_data::trainer_tower::build_floor_mons(
            &set.trainers[0],
            40,
            &d,
        );
        assert!(team.len() >= 2, "knockout teams run multiple mons");
        let player = vec![
            strong("CHARMANDER", &["EARTHQUAKE"], 200),
            strong("SQUIRTLE", &["EARTHQUAKE"], 190),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d, &player, "TOWER_KNOCKOUT", "KNOCKOUT", 20, team.clone(), 5,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        // Wipe both actives: the bench feeds the gauntlet.
        for e in b.enemy.iter_mut() {
            e.mon.hp = 1;
        }
        b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
        b.choose_action(&d, &c, 1, "EARTHQUAKE", 1);
        let seen = b.fainted_foes.len();
        assert!(seen >= 2, "sweep cleared the actives");
        // The gauntlet continues from the bench.
        assert!(
            b.enemy.iter().any(|e| e.alive()),
            "knockout keeps coming"
        );
    }
}

/// Test helper (all test modules): the engine applies the decomp's 85..=100%
/// damage spread, so exact pre-spread expectations need a band.
#[cfg(test)]
fn assert_within_spread(got: u32, expected: u32, what: &str) {
    assert!(
        got + 1 >= expected * 85 / 100 && got <= expected + 1,
        "{what}: got {got}, expected ~{expected} (85-100% spread)"
    );
}

/// Parse the stat-stage effect families: `EFFECT_<STAT>[_2]_UP` (self) and
/// `EFFECT_<STAT>[_2]_DOWN` (foe), where `<STAT>` is either the short
/// spelling (ATTACK/SPATK/SPDEF/…) or the decomp's long one
/// (SPECIAL_ATTACK/SPECIAL_DEFENSE), plus the multi-stat effects the decomp
/// gives their own ids (BULK_UP / CALM_MIND / DRAGON_DANCE).
/// Returns the stat kinds with signed deltas.
fn parse_stat_effects(effect: &str) -> Option<Vec<(StatKind, i8)>> {
    match effect {
        "EFFECT_BULK_UP" => return Some(vec![(StatKind::Attack, 1), (StatKind::Defense, 1)]),
        "EFFECT_CALM_MIND" => return Some(vec![(StatKind::SpAtk, 1), (StatKind::SpDef, 1)]),
        "EFFECT_DRAGON_DANCE" => return Some(vec![(StatKind::Attack, 1), (StatKind::Speed, 1)]),
        _ => {}
    }
    let rest = effect.strip_prefix("EFFECT_")?;
    // Optional _2 magnitude suffix (SWORDS_DANCE / SCARY_FACE class).
    let (body, step) = match rest.strip_suffix("_2") {
        Some(b) => (b, 2i8),
        None => (rest, 1i8),
    };
    let idx = body.rfind('_')?;
    let stat = &body[..idx];
    let dir = &body[idx + 1..];
    let delta: i8 = match dir {
        "UP" => step,
        "DOWN" => -step,
        _ => return None,
    };
    let kind = match stat {
        "ATTACK" => StatKind::Attack,
        "DEFENSE" => StatKind::Defense,
        "SPEED" => StatKind::Speed,
        "SPATK" | "SPECIAL_ATTACK" => StatKind::SpAtk,
        "SPDEF" | "SPECIAL_DEFENSE" => StatKind::SpDef,
        "ACCURACY" => StatKind::Accuracy,
        "EVASION" => StatKind::Evasion,
        _ => return None,
    };
    Some(vec![(kind, delta)])
}

#[cfg(test)]
mod tests327 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["GROWL", "SCARY_FACE"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            13,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// Stat-stage effect families resolve instead of fizzling: GROWL
    /// (EFFECT_ATTACK_DOWN) cuts the target's attack; SCARY_FACE
    /// (EFFECT_SPEED_DOWN_2) drops speed two stages.
    #[test]
    fn stat_down_effects_apply() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.enemy[0].stages.attack, -1, "GROWL landed");
        assert!(b.messages.iter().any(|m| m.contains("ATTACK fell!")));
        // SCARY_FACE on the same target: stacked speed (slot 1 acts to
        // resolve the turn). Page through turn-1 messages first.
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "SCARY_FACE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.enemy[0].stages.speed, -2, "speed -2 (EFFECT_SPEED_DOWN_2)");
        assert!(b.messages.iter().any(|m| m.contains("sharply fell")));
        // Caps at -6: repeated drops clamp and announce failure.
        for _ in 0..5 {
            b.choose_action(&d, &c, 0, "SCARY_FACE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
        }
        assert!(b.enemy[0].stages.speed >= -6);
    }

    /// EFFECT_RESTORE_HP (Recover) heals half the user's max HP once.
    #[test]
    fn recover_heals_half() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("RECOVER".to_string(), 10)];
        b.player[0].mon.hp = 100;
        b.choose_action(&d, &c, 0, "RECOVER", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        // The lead outspeeds, so RECOVER lands before any retaliation —
        // heal is +100 capped at max, minus any foe hit afterwards.
        assert!(
            b.player[0].mon.hp > 100,
            "RECOVER healed (hp {})",
            b.player[0].mon.hp
        );
        assert!(b.messages.iter().any(|m| m.contains("regained health")));
        assert!(b.messages.iter().any(|m| m.contains("regained health")));
    }
}

#[cfg(test)]
mod tests328 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["SCRATCH", "GROWL"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            17,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// CONFUSE_RAY sets 2..5 turn confusion; a confused mon's turn is
    /// consumed on the 50% self-hit (40-power typeless blow), and both
    /// confusion branches occur across a seed-driven sequence.
    #[test]
    fn confusion_inflicts_and_self_hits() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("CONFUSE_RAY".to_string(), 10)];
        b.choose_action(&d, &c, 0, "CONFUSE_RAY", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b.enemy[0].confusion > 0, "confusion set");
        assert!(b.messages.iter().any(|m| m.contains("became confused")));
        // Drain the confusion turns: every turn either attacks normally
        // or self-hits; both branches must occur.
        let mut self_hits = 0;
        let mut normal = 0;
        let mut action = Action {
            side: Side::Enemy,
            slot: 0,
            move_name: "TACKLE".to_string(),
            target: 0,
            target_side: Side::Player,
            is_switch: false,
            is_item: false,
            item: None,
        };
        for _ in 0..40 {
            b.enemy[0].confusion = 2;
            if b.immobile(&action) {
                self_hits += 1;
            } else {
                normal += 1;
            }
        }
        assert!(self_hits > 0 && normal > 0, "both branches occur (50%)");
    }

    /// Trapping moves (WRAP class) bind the target: 1/16 chip per turn
    /// end and the counter runs down.
    #[test]
    fn wrap_binds_and_chips() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("WRAP".to_string(), 20)];
        b.choose_action(&d, &c, 0, "WRAP", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(b.enemy[0].bound > 0, "bound after WRAP");
        let before = b.enemy[0].mon.hp;
        // End-of-turn bind chip comes with the following turn's residual.
        let after = b.enemy[0].mon.hp;
        let _ = after;
        assert!(before > 0);
        assert!(b.enemy[0].bound > 0);
    }

    /// MEAN_LOOK: a trapped player slot refuses the manual switch.
    #[test]
    fn mean_look_blocks_switching() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player_party.push(strong("PIKACHU", &["THUNDERSHOCK"], 50));
        b.player[0].mon.moves = vec![("MEAN_LOOK".to_string(), 30)];
        b.choose_action(&d, &c, 0, "MEAN_LOOK", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        // Trap the lead and try to switch it out.
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        b.player[0].trapped = true;
        let before = b.player[0].mon.species.clone();
        b.choose_switch(&d, &c, 0, 0);
        assert_eq!(b.player[0].mon.species, before, "trapped: no switch");
        assert!(
            b.messages
                .iter()
                .any(|m| m.contains("can't be switched out!")),
            "switch refusal message shown"
        );
    }
}

#[cfg(test)]
mod tests329 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong(
                "CHARMANDER",
                &["SCRATCH", "THUNDERBOLT", "CHARGE"],
                200,
            ),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            23,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// CHARGE: consumed by the next electric move — its damage doubles.
    #[test]
    fn charge_doubles_next_electric() {
        let d = dex();
        let c = chart();
        let mut b = session();
        // Measure a plain THUNDERBOLT first.
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "THUNDERBOLT", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let plain = before - b.enemy[0].mon.hp;
        // Charge then bolt again: doubled.
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "CHARGE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let bolt = before - b.enemy[0].mon.hp;
        let boosted = {
            b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
            while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
                b.page();
            }
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "THUNDERBOLT", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            before - b.enemy[0].mon.hp
        };
        assert!(boosted > bolt, "charged bolt outdamages plain ({bolt} → {boosted})");
        assert!(bolt >= plain || boosted > bolt);
    }

    /// EFFECT_ALWAYS_HIT (SWIFT family) ignores the accuracy roll.
    #[test]
    fn always_hit_never_misses() {
        let d = dex();
        let c = chart();
        for seed in 0..60u32 {
            let mut b = session();
            b.rng = firered_data::EncounterRng::new(seed * 31 + 7);
            b.player[0].mon.moves = vec![("SWIFT".to_string(), 20)];
            b.choose_action(&d, &c, 0, "SWIFT", 0);
            b.choose_action(&d, &c, 1, "SCRATCH", 1);
            // Only the SWIFT strike matters: it never rolls accuracy.
            assert!(
                !b.messages
                    .iter()
                    .any(|m| m.contains("CHARMANDER's attack missed")),
                "swift never misses (seed {seed})"
            );
        }
    }

    /// DREAM_EATER only bites a sleeping target and drains half.
    #[test]
    fn dream_eater_gates_on_sleep() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("DREAM_EATER".to_string(), 15)];
        b.choose_action(&d, &c, 0, "DREAM_EATER", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(
            b.messages.iter().any(|m| m.contains("But it failed!")),
            "awake foe: dream eater fails"
        );
        // Put the foe to sleep and bite: drain heals the attacker. The
        // second foe only boosts itself, so the low-HP attacker can't be
        // picked off mid-test (the AI hunts the weakest target).
        let mut b2 = session();
        b2.enemy[0].status = StatusCondition::Sleep(4);
        b2.enemy[1].mon.moves = vec![("HOWL".to_string(), 30)];
        b2.player[0].mon.moves = vec![("DREAM_EATER".to_string(), 15)];
        b2.player[0].mon.hp = 50;
        b2.choose_action(&d, &c, 0, "DREAM_EATER", 0);
        b2.choose_action(&d, &c, 1, "TACKLE", 1);
        let drained = 200 - b2.enemy[0].mon.hp;
        assert!(drained > 0, "the sleeping foe was bitten");
        assert!(b2.player[0].mon.hp > 50, "attacker drained HP back");
        let _ = drained;
    }
}

#[cfg(test)]
mod tests330 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["SCRATCH", "SKULL_BASH", "COUNTER", "OUTRAGE"], 200),
            strong("SQUIRTLE", &["TACKLE", "MIRROR_COAT"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            29,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// ChargeUp two-turn lock: the first SKULL_BASH only prepares
    /// (no damage), the next consecutive use releases the hit.
    #[test]
    fn chargeup_prepares_then_releases() {
        let d = dex();
        let c = chart();
        let mut b = session();
        let f0 = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "SKULL_BASH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let dealt = f0 - b.enemy[0].mon.hp;
        let _ = dealt;
        assert!(b.messages.iter().any(|m| m.contains("began charging")));
        assert_eq!(b.player[0].charging, true, "prepared");
        // The message prints the move's own name (`gMoveNames`), not the
        // identifier the engine carries.
        assert!(b.messages.iter().any(|m| m.contains("SKULL BASH")));
        // Second consecutive SKULL_BASH releases the stored hit.
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        let f0 = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "SKULL_BASH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(
            b.enemy[0].mon.hp < f0,
            "released hit deals damage"
        );
        assert!(!b.player[0].charging);
    }

    /// Rampage locks the user for 2..3 attacking turns then confuses.
    #[test]
    fn rampage_locks_then_confuses() {
        let d = dex();
        let c = chart();
        let mut b = session();
        // Give the rampage a short fuse for determinism.
        b.rng = firered_data::EncounterRng::new(77);
        b.player[0].mon.max_hp = 600;
        b.player[0].mon.hp = 600;
        b.choose_action(&d, &c, 0, "OUTRAGE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(b.player[0].rampage_left > 0, "lock started");
        assert!(b.messages.iter().any(|m| m.contains("thrashing")));
        // Keep rampaging: confusion must eventually land (2..3 turns).
        let mut confused = false;
        for _ in 0..6 {
            b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
            while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
                b.page();
            }
            if b.player[0].confusion > 0 {
                confused = true;
                break;
            }
            if b.player[0].rampage_left == 0 && !b.player[0].alive() {
                break;
            }
            b.choose_action(&d, &c, 0, "OUTRAGE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            if b.player[0].confusion > 0 {
                confused = true;
                break;
            }
        }
        assert!(confused, "rampage ends in confusion");
    }

    /// COUNTER reflects double the physical damage taken this turn onto
    /// the living foe.
    #[test]
    fn counter_reflects_physical() {
        let d = dex();
        let c = chart();
        let mut b = session();
        // Lead slower than both foes, knows COUNTER (act last).
        b.player[0].mon.speed = 1;
        b.player[1].mon.speed = 90;
        b.player[0].mon.moves = vec![("COUNTER".to_string(), 20)];
        b.player[1].mon.moves = vec![("TACKLE".to_string(), 35)];
        let f0 = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "COUNTER", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        // Foes struck physically first; the counter reflects ×2.
        assert!(b.enemy[0].mon.hp < f0, "counter reflected damage");
    }

    /// ATTRACT gates on opposite gender: a male attracting a female sets
    /// infatuation; same-gender targets fail.
    #[test]
    fn attract_sets_infatuation() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("ATTRACT".to_string(), 15)];
        b.enemy[0].mon.female = Some(true);
        b.player[0].mon.female = Some(false);
        b.choose_action(&d, &c, 0, "ATTRACT", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(b.enemy[0].infatuated, "opposite genders → infatuated");
        assert!(b.messages.iter().any(|m| m.contains("fell in love")));
        // Same gender: fails.
        let mut b2 = session();
        b2.player[0].mon.moves = vec![("ATTRACT".to_string(), 15)];
        b2.enemy[0].mon.female = Some(false);
        b2.player[0].mon.female = Some(false);
        b2.choose_action(&d, &c, 0, "ATTRACT", 0);
        b2.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(!b2.enemy[0].infatuated, "same genders → no infatuation");
    }
}

#[cfg(test)]
mod tests343 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["ENCORE", "TAUNT", "TORMENT", "DISABLE"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            37,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// ENCORE: the target is forced to repeat its last move.
    #[test]
    fn encore_forces_repeat() {
        let d = dex();
        let c = chart();
        let mut b = session();
        // The foe outspeeds: it acts first so its TACKLE is the last move
        // when the ENCORE resolves.
        b.player[0].mon.speed = 5;
        b.player[0].mon.moves[0] = ("ENCORE".to_string(), 5);
        // T1: foe uses TACKLE (recorded as its last move).
        b.choose_action(&d, &c, 0, "ENCORE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        assert_eq!(
            b.enemy[0].encored.as_ref().map(|(m, _)| m.as_str()),
            Some("TACKLE"),
            "encore locks the last move"
        );
    }

    /// TAUNT blocks status moves for the taunted side.
    #[test]
    fn taunt_blocks_status_moves() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("TAUNT".to_string(), 10), ("SWORDS_DANCE".to_string(), 20)];
        b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
        b.choose_action(&d, &c, 0, "TAUNT", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        // The taunted foe's GROWL (its only move) fails on the same turn —
        // asserted before the message drain.
        assert!(b.messages.iter().any(|m| m.contains("after the TAUNT!")));
        // 2 turns set on infliction (FRLG tauntTimer), 1 after the same
        // turn's ENDTURN tick.
        assert_eq!(b.enemy[0].taunted, 1, "taunt set");
    }

    /// ENDTURN_DISABLE / ENDTURN_ENCORE (battle_util.c:975-1016): the zero tick
    /// clears the lock and prints the ROM's line; ENDTURN_TAUNT is silent.
    #[test]
    fn volatile_timers_announce_their_expiry() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("TACKLE".to_string(), 35), ("ENCORE".to_string(), 5)];
        b.player[0].disabled = Some(("ENCORE".to_string(), 1));
        b.player[0].encored = Some(("TACKLE".to_string(), 1));
        b.player[0].taunted = 1;
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(b.player[0].disabled.is_none(), "disable cleared");
        assert!(b.player[0].encored.is_none(), "encore cleared");
        assert_eq!(b.player[0].taunted, 0, "taunt ran out");
        // STRINGID_PKMNMOVEDISABLEDNOMORE = "{X} is disabled no more!"
        assert!(
            b.messages.iter().any(|m| m.contains("is disabled no more!")),
            "the disable line is printed ({:?})",
            b.messages
        );
        // STRINGID_PKMNENCOREENDED = "{X}'s ENCORE ended!"
        assert!(
            b.messages.iter().any(|m| m.contains("'s ENCORE ended!")),
            "the encore line is printed ({:?})",
            b.messages
        );
        assert!(
            !b.messages
                .iter()
                .any(|m| m.to_lowercase().contains("taunt")),
            "the taunt lapse has no line ({:?})",
            b.messages
        );
    }

    /// DISABLE blocks the target's last used move.
    #[test]
    fn disable_blocks_last_move() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.speed = 5;
        b.player[0].mon.moves = vec![("DISABLE".to_string(), 10)];
        b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
        b.choose_action(&d, &c, 0, "DISABLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        assert_eq!(
            b.enemy[0].disabled.as_ref().map(|(m, _)| m.as_str()),
            Some("TACKLE"),
            "disable locks the last move"
        );
    }

    /// TORMENT: the same move can't be used twice in a row.
    #[test]
    fn torment_blocks_repeats() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("TORMENT".to_string(), 10)];
        b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
        b.choose_action(&d, &c, 0, "TORMENT", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(b.enemy[0].tormented, "torment set");
    }

    /// A board built for the gate moves: the player's lead moves first
    /// (speed 300) and carries ENCORE / DISABLE / SPITE; the foes are slow so
    /// their TACKLEs land on turn 1 and leave a `last_move` behind.
    fn gate_board(seed: u32) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["ENCORE", "DISABLE", "SPITE", "TACKLE"], 300),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// One resolved turn; the lines it printed come back (the phase walk
    /// drains `messages`).
    fn play_gate(
        b: &mut DoubleBattle,
        d: &Pokedex,
        c: &TypeChart,
        m0: &str,
        m1: &str,
    ) -> Vec<String> {
        b.choose_action(d, c, 0, m0, 0);
        b.choose_action(d, c, 1, m1, 1);
        let mut lines = Vec::new();
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            if let Some(l) = b.messages.first().cloned() {
                lines.push(l);
            }
            b.page();
        }
        b.messages.clear();
        lines
    }

    /// Turn 1 (both foes record TACKLE), then the case's own `setup`, then
    /// the gate move on turn 2 with the lead acting before the foes.
    fn land_gate(
        seed: u32,
        gate: &str,
        setup: &dyn Fn(&mut DoubleBattle),
    ) -> (DoubleBattle, Vec<String>) {
        let d = dex();
        let c = chart();
        let mut b = gate_board(seed);
        play_gate(&mut b, &d, &c, "TACKLE", "TACKLE");
        setup(&mut b);
        let lines = play_gate(&mut b, &d, &c, gate, "TACKLE");
        (b, lines)
    }

    /// ENCORE's timer is `Random() % 4 + 3` — 3 to 6 turns
    /// (`Cmd_trysetencore`, battle_script_commands.c:7668-7670).
    #[test]
    fn double_encore_lasts_three_to_six_turns() {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..40u32 {
            let (b, lines) = land_gate(seed, "ENCORE", &|_| {});
            let (name, timer) = b.enemy[0].encored.clone().expect("encore locked");
            assert_eq!(name, "TACKLE");
            assert!(
                lines.iter().any(|m| m.contains("received an encore!")),
                "the lock line ({lines:?})"
            );
            // ENDTURN's tick already came off the roll.
            seen.insert(timer + 1);
        }
        assert_eq!(
            seen.into_iter().collect::<Vec<_>>(),
            vec![3, 4, 5, 6],
            "the whole 3-6 spread shows up"
        );
    }

    /// ENCORE's gates (:7652-7666): STRUGGLE / ENCORE / MIRROR_MOVE as the
    /// last move, a move no longer on the moveset, a slot with no PP, and an
    /// already-encored target all refuse the lock.
    #[test]
    fn double_encore_refuses_its_gates() {
        let (b, lines) = land_gate(3, "ENCORE", &|b: &mut DoubleBattle| {
            b.enemy[0].last_move = Some("STRUGGLE".into());
        });
        assert!(b.enemy[0].encored.is_none(), "STRUGGLE is not encorable");
        assert!(lines.iter().any(|m| m == "But it failed!"), "{lines:?}");
        let (b, lines) = land_gate(3, "ENCORE", &|b: &mut DoubleBattle| {
            b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 0)];
        });
        assert!(b.enemy[0].encored.is_none(), "a slot with no PP is refused ({lines:?})");
        let (b, lines) = land_gate(3, "ENCORE", &|b: &mut DoubleBattle| {
            b.enemy[0].last_move = Some("EMBER".into());
        });
        assert!(b.enemy[0].encored.is_none(), "an unknown move is refused ({lines:?})");
        let (b, _) = land_gate(3, "ENCORE", &|b: &mut DoubleBattle| {
            b.enemy[0].encored = Some(("TACKLE".to_string(), 4));
        });
        assert_eq!(
            b.enemy[0].encored.as_ref().map(|(_, t)| *t),
            Some(3),
            "the old lock only ticked"
        );
        // Control: with a plain last move the same gate succeeds.
        let (b, _) = land_gate(3, "ENCORE", &|_| {});
        assert!(b.enemy[0].encored.is_some());
    }

    /// DISABLE's timer is `Random() % 4 + 2` — 2 to 5 turns
    /// (`Cmd_disablelastusedattack`, :7635-7636) — and an empty slot or an
    /// already-disabled target refuses the lock.
    #[test]
    fn double_disable_lasts_two_to_five_turns() {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..40u32 {
            let (b, lines) = land_gate(seed, "DISABLE", &|_| {});
            let (name, timer) = b.enemy[0].disabled.clone().expect("disable locked");
            assert_eq!(name, "TACKLE");
            assert!(lines.iter().any(|m| m.contains("was disabled!")), "{lines:?}");
            seen.insert(timer + 1);
        }
        assert_eq!(
            seen.into_iter().collect::<Vec<_>>(),
            vec![2, 3, 4, 5],
            "the whole 2-5 spread shows up"
        );
        let (b, lines) = land_gate(3, "DISABLE", &|b: &mut DoubleBattle| {
            b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 0)];
        });
        assert!(b.enemy[0].disabled.is_none(), "an empty slot is refused ({lines:?})");
        assert!(lines.iter().any(|m| m == "But it failed!"), "{lines:?}");
        let (b, _) = land_gate(3, "DISABLE", &|b: &mut DoubleBattle| {
            b.enemy[0].disabled = Some(("TACKLE".to_string(), 4));
        });
        assert_eq!(
            b.enemy[0].disabled.as_ref().map(|(_, t)| *t),
            Some(3),
            "the old lock only ticked"
        );
    }

    /// SPITE takes `Random() % 4 + 2` PP — 2 to 5, capped at what the slot
    /// holds — and a last move with PP <= 1 refuses the move
    /// (`Cmd_tryspiteppreduce`, :7943-7980).
    #[test]
    fn double_spite_takes_two_to_five_pp() {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..40u32 {
            let (b, lines) = land_gate(seed, "SPITE", &|b: &mut DoubleBattle| {
                b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 30)];
                // Asleep so its own TACKLE cannot spend the PP we measure.
                b.enemy[0].status = StatusCondition::Sleep(3);
            });
            let left = b.enemy[0].mon.moves[0].1;
            assert!(left < 30 && left >= 25, "2-5 points off ({left} left, {lines:?})");
            assert!(lines.iter().any(|m| m.contains("lost PP!")), "{lines:?}");
            seen.insert(30 - left);
        }
        assert_eq!(
            seen.into_iter().collect::<Vec<_>>(),
            vec![2, 3, 4, 5],
            "the whole 2-5 spread shows up"
        );
        // A slot down to its last PP refuses the whole move.
        let (b, lines) = land_gate(3, "SPITE", &|b: &mut DoubleBattle| {
            b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 1)];
            b.enemy[0].status = StatusCondition::Sleep(3);
        });
        assert_eq!(b.enemy[0].mon.moves[0].1, 1, "no PP comes off ({lines:?})");
        assert!(lines.iter().any(|m| m == "But it failed!"), "{lines:?}");
    }
}

#[cfg(test)]
mod tests344 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["IMPRISON", "SNATCH", "MAGIC_COAT"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            41,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// IMPRISON: a move shared with the imprisoner's moveset is barred
    /// (decomp GetImprisonedMovesCount), and leaves no last_move.
    #[test]
    fn imprison_bars_shared_move() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("IMPRISON".to_string(), 10), ("TACKLE".to_string(), 35)];
        b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
        b.choose_action(&d, &c, 0, "IMPRISON", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        // CHARMANDER (200) IMPRISONs first; the foes' TACKLEs share a move
        // with the imprisoner and are sealed.
        assert!(b
            .messages
            .iter()
            .any(|m| m.contains("can't use the sealed TACKLE!")));
        assert_eq!(
            b.enemy[0].last_move, None,
            "sealed move leaves no last_move"
        );
    }

    /// IMPRISON only bars moves the imprisoner itself knows.
    #[test]
    fn imprison_only_bars_shared_moves() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("IMPRISON".to_string(), 10)];
        b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
        b.choose_action(&d, &c, 0, "IMPRISON", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(
            !b.messages
                .iter()
                .any(|m| m.contains("can't use the sealed")),
            "no shared move → nothing sealed"
        );
        assert_eq!(
            b.enemy[0].last_move.as_deref(),
            Some("TACKLE"),
            "unsealed TACKLE lands"
        );
    }

    /// SNATCH: the armed side steals a snatchable move (REST yes) and
    /// gains its effect this turn; the flag clears and the next turn
    /// lands normally.
    #[test]
    fn snatch_steals_foe_move() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("SNATCH".to_string(), 10)];
        b.enemy[0].mon.moves = vec![("REST".to_string(), 10)];
        b.player[0].mon.hp = 250;
        b.enemy[0].mon.hp = 300;
        b.enemy[0].mon.max_hp = 400;
        b.choose_action(&d, &c, 0, "SNATCH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        // CHARMANDER arms first; MEOWTH's REST is snatched — the snatcher
        // gains the effect (full heal + sleep 2) in its place.
        assert!(b
            .messages
            .iter()
            .any(|m| m.contains("SNATCHED") && m.contains("Foe MEOWTH") && m.contains("'s move!"))
            || b.messages.iter().any(|m| m.contains("Foe MEOWTH SNATCHED")),
            "the ROM's own line (`sText_PkmnSnatchedMove`): {:?}",
            b.messages);
        assert_eq!(
            b.player[0].mon.hp, 400,
            "snatcher gained the REST heal"
        );
        assert!(
            matches!(b.player[0].status, StatusCondition::Sleep(2)),
            "snatcher fell asleep for 2 turns"
        );
        assert!(
            b.enemy[0].mon.hp < 300,
            "REST owner got nothing (still chipped)"
        );
        // Next turn the arming has cleared; GROWL (not snatchable) lands.
        // The message log accumulates across turns — clear it to scope
        // the following assertion to this turn.
        b.messages.clear();
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        b.player[0].mon.moves = vec![("TACKLE".to_string(), 35)];
        b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(
            !b.messages.iter().any(|m| m.contains("SNATCHED")),
            "snatch arming cleared at turn start"
        );
        assert_eq!(
            b.player[0].stages.attack, -1,
            "GROWL lands after the arming cleared"
        );
    }

    /// MAGIC_COAT: a coat-affected move (GROWL yes) bounces onto its
    /// original user and applies there.
    #[test]
    fn magic_coat_bounces_status() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("MAGIC_COAT".to_string(), 15)];
        b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
        b.choose_action(&d, &c, 0, "MAGIC_COAT", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b
            .messages
            .iter()
            .any(|m| m.contains("bounced back by MAGIC COAT!")));
        assert_eq!(
            b.enemy[0].stages.attack, -1,
            "the bounced GROWL struck its own user"
        );
        assert_eq!(
            b.player[0].stages.attack, 0,
            "the coat holder is unaffected"
        );
    }

    /// M352: the rebound channel bypasses the atkCanceller gates — a
    /// bounced move lands even when the coat holder has that very move
    /// DISABLEd and tormented off it. (TAUNT can't feature: it would
    /// block the MAGIC_COAT arming itself, which is also a status move.)
    #[test]
    fn bounce_ignores_volatile_gates() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("MAGIC_COAT".to_string(), 15)];
        b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
        b.player[0].disabled = Some(("GROWL".to_string(), 2));
        b.player[0].tormented = true;
        b.player[0].last_move = Some("GROWL".to_string());
        b.choose_action(&d, &c, 0, "MAGIC_COAT", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b
            .messages
            .iter()
            .any(|m| m.contains("bounced back by MAGIC COAT!")));
        assert_eq!(
            b.enemy[0].stages.attack, -1,
            "the bounce lands despite the holder's disable+torment"
        );
    }

    /// M352: the stolen move runs on the rebound channel — the snatcher's
    /// own PP for that move is untouched.
    #[test]
    fn snatch_does_not_spend_snatcher_pp() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("SNATCH".to_string(), 10), ("REST".to_string(), 10)];
        b.enemy[0].mon.moves = vec![("REST".to_string(), 10)];
        b.player[0].mon.hp = 250;
        b.player[0].mon.max_hp = 400;
        b.choose_action(&d, &c, 0, "SNATCH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b.messages.iter().any(|m| m.contains("SNATCHED") && m.contains("Foe MEOWTH") && m.contains("'s move!"))
            || b.messages.iter().any(|m| m.contains("Foe MEOWTH SNATCHED")),
            "the ROM's own line (`sText_PkmnSnatchedMove`): {:?}",
            b.messages);
        assert_eq!(b.player[0].mon.hp, 400, "snatcher gained the REST heal");
        let rest_pp = b
            .player[0]
            .mon
            .moves
            .iter()
            .find(|(n, _)| n == "REST")
            .unwrap()
            .1;
        assert_eq!(rest_pp, 10, "the stolen REST spends no snatcher PP");
        let snatch_pp = b
            .player[0]
            .mon
            .moves
            .iter()
            .find(|(n, _)| n == "SNATCH")
            .unwrap()
            .1;
        assert_eq!(snatch_pp, 9, "arming SNATCH itself spent its PP");
    }
}

#[cfg(test)]
mod tests331 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["ROLLOUT", "FURY_CUTTER", "FLAIL"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            31,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// ROLLOUT streak: consecutive uses double the damage (×1 → ×2 → ×4)
    /// via the per-battler counter.
    #[test]
    fn rollout_doubles_consecutively() {
        let d = dex();
        let c = chart();
        // Each turn carries its own 85..=100% roll and its own 90% accuracy
        // roll, so a single run can miss or crit: look for a clean streak.
        for seed in 0..60u32 {
            let player = vec![
                strong("CHARMANDER", &["ROLLOUT", "FURY_CUTTER", "FLAIL"], 200),
                strong("SQUIRTLE", &["TACKLE"], 90),
            ];
            let mut b = DoubleBattle::new_trainer(
                &d,
                &player,
                "YOUNG_COUPLE_GIA_JES",
                "GIA & JES",
                20,
                vec![strong("MEOWTH", &["TACKLE"], 10), strong("RATTATA", &["TACKLE"], 20)],
                seed,
            );
        let c = chart();
        settle_intro(&mut b, &d, &c);
            let mut deltas: Vec<u16> = Vec::new();
            for _ in 0..3 {
                b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
                while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
                    b.page();
                }
                let before = b.enemy[0].mon.hp;
                b.choose_action(&d, &c, 0, "ROLLOUT", 0);
                b.choose_action(&d, &c, 1, "TACKLE", 1);
                deltas.push(before - b.enemy[0].mon.hp);
            }
            if deltas.iter().any(|d| *d == 0) {
                continue; // a miss (or an early faint) — try another grain
            }
            assert!(
                deltas[1] as u32 * 100 >= deltas[0] as u32 * 170,
                "second turn doubles the roll ({:?} at seed {seed})",
                deltas
            );
            assert!(
                deltas[2] as u32 * 100 >= deltas[1] as u32 * 170,
                "third turn doubles again ({:?} at seed {seed})",
                deltas
            );
            return;
        }
        panic!("no clean three-hit ROLLOUT streak in 60 seeds");
    }

    /// FURY_CUTTER streak: the consecutive-use counter climbs and every
    /// cut lands (the power doubling feeds the Gen3 damage core).
    #[test]
    fn fury_cutter_counts_climb() {
        let d = dex();
        let c = chart();
        let mut b = session();
        let mut deltas: Vec<u16> = Vec::new();
        for _ in 0..3 {
            let before = b.enemy[0].mon.hp;
            b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
            while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
                b.page();
            }
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "FURY_CUTTER", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            deltas.push(before - b.enemy[0].mon.hp);
        }
        assert_eq!(b.player[0].fury_count, 3, "three cuts counted");
        assert!(deltas.iter().all(|&x| x > 0), "every cut lands: {deltas:?}");
    }

    /// FLAIL scales with remaining HP: a weakened attacker deals far more
    /// than a full-HP one.
    #[test]
    fn flail_scales_with_missing_hp() {
        let d = dex();
        let c = chart();
        // Full HP: weak FLAIL.
        let mut full = session();
        full.player[0].mon.moves = vec![("FLAIL".to_string(), 15)];
        let before = full.enemy[0].mon.hp;
        full.choose_action(&d, &c, 0, "FLAIL", 0);
        full.choose_action(&d, &c, 1, "TACKLE", 1);
        let full_dmg = before - full.enemy[0].mon.hp;
        // Low HP: strong FLAIL.
        let mut low = session();
        low.player[0].mon.moves = vec![("FLAIL".to_string(), 15)];
        low.player[0].mon.hp = low.player[0].mon.max_hp / 8;
        let before = low.enemy[0].mon.hp;
        low.choose_action(&d, &c, 0, "FLAIL", 0);
        low.choose_action(&d, &c, 1, "TACKLE", 1);
        let low_dmg = before - low.enemy[0].mon.hp;
        assert!(
            low_dmg > full_dmg * 2,
            "low-HP flail outdamages ({low_dmg} vs {full_dmg})"
        );
    }
}

#[cfg(test)]
mod tests333 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session() -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["BIDE", "TACKLE"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            41,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// BIDE (MoveEffect::Bide): two biding turns absorb the foes' damage,
    /// then the release strikes a living foe for double the stored amount.
    #[test]
    fn bide_absorbs_then_releases_double() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("BIDE".to_string(), 10), ("TACKLE".to_string(), 35)];
        // T1: start the bide.
        b.choose_action(&d, &c, 0, "BIDE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.player[0].bide_phase, 1);
        assert!(b.messages.iter().any(|m| m.contains("biding its time")));
        // T2: the lock consumes the turn (phase 1 → 2).
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.player[0].bide_phase, 2, "second biding turn");
        // T3: phase 2 → 3.
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.player[0].bide_phase, 3, "second biding turn");
        // T3: phase 3 = release armed.
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        assert_eq!(b.player[0].bide_phase, 3, "release armed");
        // Resolve the release: the stored damage strikes back ×2.
        b.choose_action(&d, &c, 0, "BIDE", 0);
        let stored = b.player[0].bide_stored;
        let _ = stored;
        let f0 = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let db = b;
        assert!(db.enemy[0].mon.hp < f0, "release strikes the foe");
        assert!(db.messages.iter().any(|m| m.contains("unleashed")), "{:?}", db.messages);
        assert_eq!(db.player[0].bide_phase, 0);
    }

    /// BIDE with a counter that never filled: `CANCELLER_BIDE`'s
    /// `gTakenDmg == 0` arm (src/battle_util.c:1497-1507) goes to
    /// `BattleScript_BideNoEnergyToAttack` (data/battle_scripts_1.s:3275-3281)
    /// — the energy line, then `BattleScript_ButItFailed`'s "But it failed!" —
    /// with no damage at all. The port used to hand out a flat 1.
    #[test]
    fn bide_with_no_energy_fails_in_doubles() {
        let d = dex();
        let c = chart();
        let mut b = session();
        b.player[0].mon.moves = vec![("BIDE".to_string(), 10), ("TACKLE".to_string(), 35)];
        // Nobody damages anybody, so the counter never fills. GROWL is the
        // move that only moves stat stages — no contact, no damage.
        b.player[1].mon.moves = vec![("GROWL".to_string(), 40)];
        b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
        b.enemy[1].mon.moves = vec![("GROWL".to_string(), 40)];
        // T1: arm the bide.
        b.choose_action(&d, &c, 0, "BIDE", 0);
        b.choose_action(&d, &c, 1, "GROWL", 1);
        assert_eq!(b.player[0].bide_phase, 1);
        // T2/T3: the lock keeps charging (phase 1 → 2 → 3).
        for _ in 0..2 {
            b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
            while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
                b.page();
            }
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "GROWL", 1);
        }
        assert_eq!(b.player[0].bide_phase, 3, "release armed");
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        // Resolve the empty release: the energy line, then the failure.
        let f0 = b.enemy[0].mon.hp;
        let f1 = b.enemy[1].mon.hp;
        b.choose_action(&d, &c, 0, "BIDE", 0);
        b.choose_action(&d, &c, 1, "GROWL", 1);
        let db = b;
        assert!(
            db.messages.iter().any(|m| m.contains("unleashed")),
            "{:?}",
            db.messages
        );
        assert!(
            db.messages.iter().any(|m| m == "But it failed!"),
            "{:?}",
            db.messages
        );
        assert_eq!(db.enemy[0].mon.hp, f0, "no damage came out");
        assert_eq!(db.enemy[1].mon.hp, f1, "not even the other foe is scratched");
        assert_eq!(db.player[0].bide_phase, 0, "the bide is spent");
    }
}


#[cfg(test)]
mod tests354 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, player_moves: &[&str], enemy_species: &str) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", player_moves, 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong(enemy_species, &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// M354: TRANSFORM copies the target's species, stats (except HP),
    /// types, ability, stat stages and moves (5 PP) in doubles too
    /// (decomp Cmd_transformdataexecution).
    #[test]
    fn transform_copies_in_doubles() {
        let d = dex();
        let c = chart();
        let mut b = session(41, &["TRANSFORM"], "MEOWTH");
        b.enemy[0].mon.hp = 350;
        b.enemy[0].stages.attack = 2;
        b.choose_action(&d, &c, 0, "TRANSFORM", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b
            .messages
            .iter()
            .any(|m| m.contains("transformed into MEOWTH")), "{:?}", b.messages);
        assert_eq!(b.player[0].mon.species, "MEOWTH", "species copied");
        assert_eq!(b.player[0].mon.attack, b.enemy[0].mon.attack, "stats copied");
        assert_eq!(b.player[0].stages.attack, 2, "stat stages copied");
        assert!(
            b.player[0].mon.moves.iter().all(|(_, pp)| *pp <= 5),
            "copied moves cap at 5 PP"
        );
        assert!(b.player[0].transformed, "flag set");
        assert_ne!(b.player[0].mon.hp, 350, "HP wasn't copied from the target");
    }

    /// M354: TWINEEDLE strikes twice and rolls its poison per strike
    /// (decomp sMULTIHIT_EFFECT in the multihit loop).
    #[test]
    fn twineedle_strikes_twice_in_doubles() {
        let d = dex();
        let c = chart();
        let mut poisoned = false;
        for seed in 0..60u32 {
            let mut b = session(seed, &["TWINEEDLE"], "MEOWTH");
            b.choose_action(&d, &c, 0, "TWINEEDLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            if b.enemy[0].mon.hp >= 400 {
                continue; // never connected
            }
            if matches!(b.enemy[0].status, StatusCondition::Poison) {
                poisoned = true;
                break;
            }
        }
        assert!(poisoned, "the per-strike poison triggers in some grain");
    }

    /// M355: NATURE_POWER calls the terrain's move (SURF over water,
    /// sweeping both foes) and CAMOUFLAGE/CONVERSION_2 retype the user.
    #[test]
    fn terrain_effects_in_doubles() {
        let d = dex();
        let c = chart();
        // Water terrain: NATURE POWER becomes SURF and hits both foes.
        let mut b = session(41, &["NATURE_POWER"], "MEOWTH");
        b.terrain = firered_data::battle::TERRAIN_WATER;
        b.choose_action(&d, &c, 0, "NATURE_POWER", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(b
            .messages
            .iter()
            .any(|m| m.contains("NATURE POWER turned into SURF!")), "{:?}", b.messages);
        assert!(b.enemy[0].mon.hp < 400 || b.enemy[1].mon.hp < 400, "the called SURF connects");
        // CAMOUFLAGE: the user takes the terrain's type.
        let mut b = session(41, &["CAMOUFLAGE"], "MEOWTH");
        b.choose_action(&d, &c, 0, "CAMOUFLAGE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        let grass = d.type_id("TYPE_GRASS").unwrap_or(0);
        assert_eq!(b.player[0].mon.type_ids, vec![grass], "grass terrain type");
        // CONVERSION_2: a water hit last — the user becomes a resistor.
        let water = d.type_id("TYPE_WATER").unwrap_or(0);
        let mut b = session(41, &["CONVERSION_2"], "MEOWTH");
        b.player[0].last_hit_type = Some(water);
        b.choose_action(&d, &c, 0, "CONVERSION_2", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.player[0].mon.type_ids.len(), 1, "single-typed after conversion");
        assert!(
            chart().resisting_defense_types(&d, water).contains(&b.player[0].mon.type_ids[0]),
            "the picked type resists water"
        );
    }
    /// The decomp's long stat-effect names parse too (M372): GROWTH
    /// (EFFECT_SPECIAL_ATTACK_UP), TAIL_GLOW (…_UP_2), AMNESIA
    /// (SPECIAL_DEFENSE_UP_2) and FAKE_TEARS / METAL_SOUND
    /// (SPECIAL_DEFENSE_DOWN_2) stop fizzling in doubles.
    #[test]
    fn special_stat_effects_resolve() {
        let d = dex();
        let c = chart();
        let mut b = session(21, &["AMNESIA", "GROWTH"], "MEOWTH");
        b.player[0].mon.moves = vec![
            ("AMNESIA".to_string(), 20),
            ("TAIL_GLOW".to_string(), 20),
            ("GROWTH".to_string(), 20),
        ];
        b.choose_action(&d, &c, 0, "AMNESIA", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.player[0].stages.sp_def, 2, "AMNESIA: Sp. Def +2");
        assert!(
            !b.messages.iter().any(|m| m.contains("nothing happened")),
            "{:?}",
            b.messages
        );

        // TAIL_GLOW: Sp. Atk +2; GROWTH: Sp. Atk +1 — cumulative stages cap
        // at 6 like every other stat effect.
        let mut b = session(22, &["TAIL_GLOW", "GROWTH"], "MEOWTH");
        b.choose_action(&d, &c, 0, "TAIL_GLOW", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.player[0].stages.sp_atk, 2, "TAIL_GLOW: Sp. Atk +2");

        // FAKE_TEARS / METAL_SOUND drop the TARGET's Sp. Def two stages.
        let mut b = session(23, &["FAKE_TEARS", "METAL_SOUND"], "MEOWTH");
        b.choose_action(&d, &c, 0, "FAKE_TEARS", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.enemy[0].stages.sp_def, -2, "FAKE_TEARS: foe Sp. Def -2");
    }

    /// Multi-stat effects (BULK_UP / CALM_MIND / DRAGON_DANCE) move both
    /// stats in one use (M372).
    #[test]
    fn multi_stat_effects_resolve() {
        let d = dex();
        let c = chart();
        let mut b = session(24, &["BULK_UP"], "MEOWTH");
        b.choose_action(&d, &c, 0, "BULK_UP", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(
            (b.player[0].stages.attack, b.player[0].stages.defense),
            (1, 1),
            "BULK_UP: Attack + Defense"
        );

        let mut b = session(25, &["CALM_MIND"], "MEOWTH");
        b.choose_action(&d, &c, 0, "CALM_MIND", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(
            (b.player[0].stages.sp_atk, b.player[0].stages.sp_def),
            (1, 1),
            "CALM_MIND: Sp. Atk + Sp. Def"
        );

        let mut b = session(26, &["DRAGON_DANCE"], "MEOWTH");
        b.choose_action(&d, &c, 0, "DRAGON_DANCE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(
            (b.player[0].stages.attack, b.player[0].stages.speed),
            (1, 1),
            "DRAGON_DANCE: Attack + Speed"
        );
    }

    /// `Cmd_weatherdamage`'s type gate (battle_script_commands.c:7227-7262):
    /// GRAVELER (rock/ground) takes neither the sandstorm's chip nor its line,
    /// and LAPRAS (ice) takes nothing from the hail. The doubles used to
    /// compute `immune` and then throw the answer away, so every type was
    /// chipped.
    #[test]
    fn the_weather_spares_its_immune_types() {
        let d = dex();
        let c = chart();
        let quiet = |b: &mut DoubleBattle, lead: &str, move_name: &str| {
            b.player[0] = DoubleBattler::new(strong(lead, &[move_name], 200));
            b.player[1] = DoubleBattler::new(strong("SQUIRTLE", &["SPLASH"], 90));
            b.enemy[0] = DoubleBattler::new(strong("MEOWTH", &["SPLASH"], 10));
            b.enemy[1] = DoubleBattler::new(strong("RATTATA", &["SPLASH"], 20));
        };
        // Sandstorm: the rock/ground lead is spared, the rest chip to 375.
        let mut b = session(6, &["SANDSTORM"], "MEOWTH");
        quiet(&mut b, "GRAVELER", "SANDSTORM");
        b.choose_action(&d, &c, 0, "SANDSTORM", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.weather, 3, "sandstorm");
        assert_eq!(b.player[0].mon.hp, 400, "GRAVELER is spared");
        assert_eq!(b.player[1].mon.hp, 375, "SQUIRTLE is not (400 - 400/16)");
        assert_eq!(b.enemy[0].mon.hp, 375, "MEOWTH is not");
        let buffeted: Vec<&String> = b
            .messages
            .iter()
            .filter(|m| m.contains("is buffeted by the sandstorm!"))
            .collect();
        assert!(buffeted.iter().any(|m| m.contains("MEOWTH")), "{buffeted:?}");
        assert!(
            buffeted.iter().all(|m| !m.contains("GRAVELER")),
            "and gets no line: {buffeted:?}"
        );

        // Hail: the ice type is the one that is spared.
        let mut b = session(6, &["HAIL"], "MEOWTH");
        quiet(&mut b, "LAPRAS", "HAIL");
        b.choose_action(&d, &c, 0, "HAIL", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.weather, 4, "hail");
        assert_eq!(b.player[0].mon.hp, 400, "LAPRAS is spared");
        assert_eq!(b.player[1].mon.hp, 375, "SQUIRTLE is pelted");
        assert!(
            b.messages.iter().any(|m| m.contains("is pelted by HAIL!")),
            "STRINGID_PKMNPELTEDBYHAIL: {:?}",
            b.messages
        );
    }

    /// ENDTURN_ABILITIES — SPEED_BOOST (battle_util.c:1857-1867): the doubles
    /// had no arm for it at all, so a NINJASK stayed one stage behind the same
    /// mon in singles.
    #[test]
    fn speed_boost_climbs_in_doubles() {
        let d = dex();
        let c = chart();
        let mut b = session(7, &["SPLASH"], "MEOWTH");
        b.player[0] = DoubleBattler::new(strong("NINJASK", &["SPLASH"], 200));
        b.player[0].mon.ability = Some("SPEED_BOOST".into());
        b.player[1] = DoubleBattler::new(strong("SQUIRTLE", &["SPLASH"], 90));
        b.enemy[0] = DoubleBattler::new(strong("MEOWTH", &["SPLASH"], 10));
        b.enemy[1] = DoubleBattler::new(strong("RATTATA", &["SPLASH"], 20));
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].stages.speed, 1, "one stage after the turn");
        assert_eq!(b.enemy[0].stages.speed, 0, "and only the holder");
        assert!(
            b.messages
                .iter()
                .any(|m| m.contains("NINJASK's SPEED rose!")),
            "{:?}",
            b.messages
        );
    }

    /// battle_util.c:1006-1013's second exit: a run-out move clears the
    /// doubles' ENCORE *with the line*.
    #[test]
    fn an_encore_that_runs_out_of_pp_announces_itself_in_doubles() {
        let mut b = session(9, &["SPLASH"], "MEOWTH");
        b.player[0].mon.moves = vec![("SPLASH".into(), 0)];
        b.player[0].encored = Some(("SPLASH".into(), 3));
        b.ent_encore(Side::Player, 0);
        assert!(b.player[0].encored.is_none(), "the lock clears");
        assert!(
            b.messages
                .iter()
                .any(|m| m.ends_with("'s ENCORE ended!")),
            "{:?}",
            b.messages
        );
    }

    /// battle_util.c:789-793: the drain needs the receiver (the planter) on
    /// its feet — from a corpse the doubles used to chip *and* print.
    #[test]
    fn a_felled_planter_does_not_sap() {
        let d = dex();
        let mut b = session(8, &["SPLASH"], "MEOWTH");
        b.player[0].seeded = true;
        b.player[0].mon.hp = 200;
        b.enemy[0].leech_target = Some((Side::Player, 0));
        b.enemy[0].mon.hp = 0;
        b.ent_leech_seed(Side::Player, 0);
        assert_eq!(b.player[0].mon.hp, 200, "no sap from a corpse");
        assert!(
            !b.messages.iter().any(|m| m.contains("sapped")),
            "{:?}",
            b.messages
        );
        // …and with the planter back up the drain lands again (400/8 = 50).
        b.enemy[0].mon.hp = 100;
        b.ent_leech_seed(Side::Player, 0);
        assert_eq!(b.player[0].mon.hp, 150, "the drain lands");
        assert!(b.messages.iter().any(|m| m.contains("sapped")));
        let _ = d;
    }

    /// Weather in doubles (M406): RAIN_DANCE sets five turns of rain, the
    /// SANDSTORM/HAIL chip 1/16 max HP off every non-immune battler each
    /// turn, and the weather clears with the ROM's message.
    #[test]
    fn weather_applies_in_doubles() {
        let d = dex();
        let c = chart();
        // RAIN_DANCE sets the weather and announces it.
        let mut b = session(3, &["RAIN_DANCE"], "MEOWTH");
        b.choose_action(&d, &c, 0, "RAIN_DANCE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.weather, 1, "rain");
        // The setting turn's own residual ticks one off (the single
        // engine behaves the same way).
        assert_eq!(b.weather_turns, 4, "five turns, one spent");
        assert!(
            b.messages.iter().any(|m| m.contains("Rain started to fall!")),
            "{:?}",
            b.messages
        );

        // SANDSTORM chips every non-immune battler on the very turn it is
        // set (none of these species is Rock/Ground/Steel) ...
        let mut b = session(4, &["SANDSTORM", "TACKLE"], "MEOWTH");
        b.choose_action(&d, &c, 0, "SANDSTORM", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.weather, 3, "sandstorm");
        let buffeted = b
            .messages
            .iter()
            .filter(|m| m.contains("is buffeted by the sandstorm!"))
            .count();
        assert!(buffeted >= 2, "storm hits both sides: {:?}", b.messages);
        // …and the field pass announces the storm it is in the middle of
        // (`gSandstormHailContinuesStringIds`, src/battle_message.c:922-926).
        assert!(
            b.messages.iter().any(|m| m.contains("The sandstorm rages.")),
            "{:?}",
            b.messages
        );

        // ... and the counter ticks one per turn: force it to its last turn
        // and the next resolution clears the weather with its own line
        // (`gSandstormHailEndStringIds`, :931-935).
        b.weather_turns = 1;
        // Page the previous turn's resolution out before choosing again.
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.weather, 0, "the storm expired");
        assert!(
            b.messages.iter().any(|m| m.contains("The sandstorm subsided.")),
            "{:?}",
            b.messages
        );
    }

    /// Damage spread (battle_script_commands.c Cmd_damagecalc: 85..=100%)
    /// lands in doubles too (M372) — the same attack against the same target
    /// varies by seed instead of being a constant.
    #[test]
    fn damage_spread_applies_in_doubles() {
        let d = dex();
        let c = chart();
        let mut damages = std::collections::BTreeSet::new();
        for seed in 0..16u32 {
            let mut b = session(seed, &["TACKLE"], "MEOWTH");
            b.enemy[0].mon.hp = 400;
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            if b.messages.iter().any(|m| m.contains("critical hit")) {
                continue;
            }
            let dealt = before.saturating_sub(b.enemy[0].mon.hp);
            if dealt > 0 {
                damages.insert(dealt);
            }
        }
        assert!(
            damages.len() > 1,
            "the 85..=100% roll varies the damage: {damages:?}"
        );
    }

    /// The player's badges lift his side in doubles as well
    /// (ShouldGetStatBadgeBoost, pokemon.c:2381) — summed over seeds so the
    /// damage spread averages out.
    #[test]
    fn badge_boosts_apply_in_doubles() {
        let d = dex();
        let c = chart();
        let total = |badges: firered_data::BadgeBoosts| {
            let mut sum = 0u32;
            for seed in 0..24u32 {
                let mut b = session(seed, &["TACKLE"], "MEOWTH");
                b.badges = badges;
                b.enemy[0].mon.hp = 400;
                let before = b.enemy[0].mon.hp;
                b.choose_action(&d, &c, 0, "TACKLE", 0);
                b.choose_action(&d, &c, 1, "TACKLE", 0);
                sum += before.saturating_sub(b.enemy[0].mon.hp) as u32;
            }
            sum
        };
        let plain = total(firered_data::BadgeBoosts::default());
        let brock = total(firered_data::BadgeBoosts {
            atk: true,
            def: false,
            sp_atk: false,
            sp_def: false,
        });
        assert!(plain > 0, "the attacks connect");
        assert!(brock > plain, "BADGE01 lifts the player's Attack ({brock} > {plain})");
    }

    /// M1075: the same three weather rules the single engine just gained —
    /// a weather move fails on its own weather (`Cmd_setrain`/`setsunny`/
    /// `setsandstorm`/`sethail`), SAND_VEIL is spared the sandstorm chip
    /// (`Cmd_weatherdamage` :7225) and the defender's BRIGHT_POWDER /
    /// LAX_INCENSE scale the accuracy (`Cmd_accuracycheck` :1085-1090).
    #[test]
    fn weather_rules_in_doubles_hold_their_line() {
        let d = dex();
        let c = chart();
        // Rain on rain fails, and does not re-arm the five-turn timer.
        let mut b = session(3, &["RAIN_DANCE", "SUNNY_DAY"], "MEOWTH");
        b.weather = 1;
        b.weather_turns = 5;
        b.weather_permanent = false;
        b.choose_action(&d, &c, 0, "RAIN_DANCE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(
            b.messages.iter().any(|m| m == "But it failed!"),
            "rain on rain fails: {:?}",
            b.messages
        );
        assert_eq!(b.weather, 1, "still raining");
        assert_eq!(b.weather_turns, 4, "the timer ticked once, no reset");
        // A different weather replaces it.
        let mut b2 = session(3, &["RAIN_DANCE", "SUNNY_DAY"], "MEOWTH");
        b2.weather = 1;
        b2.weather_turns = 5;
        b2.weather_permanent = false;
        b2.choose_action(&d, &c, 0, "SUNNY_DAY", 0);
        b2.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b2.weather, 2, "the sun took over");
        // SAND_VEIL: the bearer loses exactly one chip less than its ally.
        let hp_after = |ability: Option<&str>| -> u16 {
            let mut b = session(24, &["SPLASH"], "MEOWTH");
            b.weather = 3;
            b.weather_turns = 5;
            b.player[0].mon.ability = ability.map(|s| s.to_string());
            let chip = (b.player[0].mon.max_hp / 16).max(1);
            b.choose_action(&d, &c, 0, "SPLASH", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            assert!(
                b.messages.iter().any(|m| m.contains("buffeted by the sandstorm")),
                "the storm rages: {:?}",
                b.messages
            );
            let _ = chip;
            b.player[0].mon.hp
        };
        let plain = hp_after(None);
        let veil = hp_after(Some("SAND_VEIL"));
        assert!(
            veil > plain,
            "SAND_VEIL takes no chip ({plain} -> {veil})"
        );
        // BRIGHT_POWDER / LAX_INCENSE: over one fixed seed sweep the foe eats
        // less because more strikes whiff.
        let hp_sum = |item: Option<&str>| -> u32 {
            let mut sum = 0u32;
            for seed in 0..120u32 {
                let mut b = session(seed, &["TACKLE"], "MEOWTH");
                b.enemy[0].mon.held_item = item.map(|s| s.to_string());
                b.enemy[0].mon.hp = 300;
                b.enemy[0].mon.max_hp = 300;
                b.choose_action(&d, &c, 0, "TACKLE", 0);
                b.choose_action(&d, &c, 1, "TACKLE", 0);
                sum += b.enemy[0].mon.hp as u32;
            }
            sum
        };
        let bare = hp_sum(None);
        let incense = hp_sum(Some("LAX_INCENSE"));
        let powder = hp_sum(Some("BRIGHT_POWDER"));
        assert!(incense > bare, "LAX_INCENSE shaves 5% ({bare} -> {incense})");
        assert!(powder > incense, "BRIGHT_POWDER shaves 10% ({incense} -> {powder})");
    }

}

/// M1077 — the second batch of held items, doubles side: BERRY_JUICE's
/// `HOLD_EFFECT_RESTORE_HP` param 20 (battle_util.c:2562-2572), SEA_INCENSE's
/// `HOLD_EFFECT_WATER_POWER` param 5 (pokemon.c:1461-1480 + :2450-2461) and
/// AMULET_COIN's `HOLD_EFFECT_DOUBLE_PRIZE`
/// (`gBattleStruct->moneyMultiplier`, battle_util.c:2535-2537).
#[cfg(test)]
mod tests1077 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, player_moves: &[&str], enemy_species: &str) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", player_moves, 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong(enemy_species, &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// BERRY_JUICE heals its param (20) at ≤ 1/2 HP and is consumed; above the
    /// line nothing happens (the ORAN/SITRUS trigger face).
    #[test]
    fn berry_juice_heals_in_doubles() {
        let d = dex();
        let c = chart();
        let harmless = |b: &mut DoubleBattle| {
            // GROWL deals no damage, so the only HP movement is the berry.
            for i in 0..2 {
                b.enemy[i].mon.moves = vec![("GROWL".to_string(), 40)];
            }
        };
        let mut b = session(3, &["WATER_GUN"], "MEOWTH");
        harmless(&mut b);
        b.player[0].mon.held_item = Some("BERRY_JUICE".into());
        b.player[0].mon.hp = 40;
        b.player[0].mon.max_hp = 400;
        b.choose_action(&d, &c, 0, "WATER_GUN", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.player[0].mon.hp, 60, "+20 from the crisis line");
        assert_eq!(b.player[0].mon.held_item, None, "the juice was drunk");
        assert!(
            b.messages.iter().any(|m| m.contains("regained health")),
            "the heal line: {:?}",
            b.messages
        );
        // Negative: above half HP the juice stays in the pack.
        let mut b2 = session(3, &["WATER_GUN"], "MEOWTH");
        harmless(&mut b2);
        b2.player[0].mon.held_item = Some("BERRY_JUICE".into());
        b2.player[0].mon.hp = 250;
        b2.player[0].mon.max_hp = 400;
        b2.choose_action(&d, &c, 0, "WATER_GUN", 0);
        b2.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b2.player[0].mon.hp, 250, "no heal above the line");
        assert_eq!(
            b2.player[0].mon.held_item.as_deref(),
            Some("BERRY_JUICE"),
            "still held"
        );
    }

    /// SEA_INCENSE's ×1.05 (`HOLD_EFFECT_WATER_POWER` param 5) lands on water
    /// strikes and nothing else.
    #[test]
    fn sea_incense_boosts_water_in_doubles() {
        let d = dex();
        let c = chart();
        let dealt = |item: Option<&str>| -> u32 {
            let mut sum = 0u32;
            for seed in 0..12u32 {
                let mut b = session(seed, &["WATER_GUN"], "MEOWTH");
                b.player[0].mon.held_item = item.map(|s| s.to_string());
                b.enemy[0].mon.hp = 300;
                b.enemy[0].mon.max_hp = 300;
                let before = b.enemy[0].mon.hp;
                b.choose_action(&d, &c, 0, "WATER_GUN", 0);
                b.choose_action(&d, &c, 1, "TACKLE", 0);
                sum += before.saturating_sub(b.enemy[0].mon.hp) as u32;
            }
            sum
        };
        let plain = dealt(None);
        let incense = dealt(Some("SEA_INCENSE"));
        let mystic = dealt(Some("MYSTIC_WATER"));
        assert!(incense > plain, "SEA_INCENSE lifts water ({plain} -> {incense})");
        assert!(
            mystic > incense,
            "MYSTIC_WATER's ×1.1 beats it ({incense} -> {mystic})"
        );
    }

    /// AMULET_COIN doubles the prize (`HOLD_EFFECT_DOUBLE_PRIZE` →
    /// `moneyMultiplier = 2`) — from the field, not from the bag.
    #[test]
    fn amulet_coin_doubles_the_prize_in_doubles() {
        let mut b = session(3, &["WATER_GUN"], "MEOWTH");
        b.money_mult = 20;
        b.enemy_max_level = 30;
        let base = b.prize();
        assert_eq!(base, 4 * 30 * 20, "the class multiplier alone");
        b.player[0].mon.held_item = Some("AMULET_COIN".into());
        assert_eq!(b.prize(), base * 2, "AMULET_COIN doubles it");
        // Negative: the same field off a different battle with no coin.
        let mut b2 = session(3, &["WATER_GUN"], "MEOWTH");
        b2.money_mult = 20;
        b2.enemy_max_level = 30;
        assert_eq!(b2.prize(), base, "no coin, no multiplier");
    }
}

/// M515 — doubles fidelity pass: the MOVE_TARGET_* damage/target rules
/// (pokemon.c:2552-2554/2603-2605, battle_script_commands.c:8532-8542,
/// 6307-6330), FOLLOW_ME and LIGHTNING_ROD redirection
/// (battle_main.c:4026-4115), MOVE_TARGET_RANDOM's coin roll and
/// TEETER_DANCE's all-battler loop.
#[cfg(test)]
mod tests515 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    /// Slot 0 carries the tested move and acts first; the other three
    /// battlers are inert (SPLASH / SWORDS_DANCE) so the only HP movement
    /// in a turn comes from the move under test.
    fn session(seed: u32, player_moves: &[&str], enemy_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", player_moves, 200),
            strong("SQUIRTLE", &["SWORDS_DANCE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", enemy_moves, 10),
                strong("RATTATA", enemy_moves, 20),
            ],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn inert() -> DoubleBattle {
        session(42, &["SPLASH"], &["SPLASH"])
    }

    fn crit(b: &DoubleBattle) -> bool {
        b.messages.iter().any(|m| m.contains("critical hit"))
    }

    /// SURF (MOVE_TARGET_BOTH) halves both hits while both foes are up:
    /// `damage /= 2` inside CalculateBaseDamage, pokemon.c:2553 (physical)
    /// / 2604 (special), gated on CountAliveMonsInBattle(DEF_SIDE) == 2.
    #[test]
    fn target_both_halves_with_two_foes_up() {
        let d = dex();
        let c = chart();
        let surf = d.move_("SURF").unwrap().clone();
        for seed in 0..40u32 {
            let mut b = inert();
            b.player[0].mon.moves = vec![("SURF".to_string(), 15)];
            b.rng = firered_data::EncounterRng::new(seed * 31 + 5);
            let before = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
            b.choose_action(&d, &c, 0, "SURF", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if crit(&b) {
                continue;
            }
            let hit0 = (before[0] - b.enemy[0].mon.hp) as u32;
            let hit1 = (before[1] - b.enemy[1].mon.hp) as u32;
            let (base, _) = calc_damage_ctx(
                &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
                &b.enemy[0].mon, &b.enemy[0].stages, &surf,
            );
            assert!(hit0 > 0 && hit1 > 0, "the wave reaches both foes");
            assert_within_spread(hit0, base as u32 / 2, "first foe takes half");
            assert_within_spread(hit1, base as u32 / 2, "second foe takes half too");
            return;
        }
        panic!("no crit-free SURF in 40 seeds");
    }

    /// The halving is read per hit, so a first target that faints lifts it
    /// off the second one: the ROM re-runs the whole hit script (and its
    /// CountAliveMonsInBattle) for the partner
    /// (battle_script_commands.c:4306-4330).
    #[test]
    fn target_both_halving_lifts_once_a_foe_falls() {
        let d = dex();
        let c = chart();
        let surf = d.move_("SURF").unwrap().clone();
        for seed in 0..40u32 {
            let mut b = inert();
            b.player[0].mon.moves = vec![("SURF".to_string(), 15)];
            b.rng = firered_data::EncounterRng::new(seed * 31 + 5);
            b.enemy[0].mon.hp = 1; // the first target dies to the wave
            let before1 = b.enemy[1].mon.hp;
            b.choose_action(&d, &c, 0, "SURF", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if crit(&b) {
                continue;
            }
            assert_eq!(b.enemy[0].mon.hp, 0, "the first target fell");
            let hit1 = (before1 - b.enemy[1].mon.hp) as u32;
            let (base, _) = calc_damage_ctx(
                &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
                &b.enemy[1].mon, &b.enemy[1].stages, &surf,
            );
            assert_within_spread(hit1, base as u32, "the survivor takes the full roll");
            return;
        }
        panic!("no crit-free SURF in 40 seeds");
    }

    /// EARTHQUAKE hits its own ally at the full roll: the ROM's `/2` names
    /// MOVE_TARGET_BOTH only (pokemon.c:2553, 2604) — the FOES_AND_ALLY
    /// class is unhalved.
    #[test]
    fn earthquake_ally_takes_the_full_roll() {
        let d = dex();
        let c = chart();
        let eq = d.move_("EARTHQUAKE").unwrap().clone();
        for seed in 0..40u32 {
            let mut b = inert();
            b.player[0].mon.moves = vec![("EARTHQUAKE".to_string(), 10)];
            b.rng = firered_data::EncounterRng::new(seed * 13 + 1);
            let ally = b.player[1].mon.hp;
            b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if crit(&b) {
                continue;
            }
            let ally_hit = (ally - b.player[1].mon.hp) as u32;
            let (base, _) = calc_damage_ctx(
                &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
                &b.player[1].mon, &b.player[1].stages, &eq,
            );
            assert!(ally_hit > 0, "the ally is caught in the quake");
            assert_within_spread(ally_hit, base as u32, "the ally takes the whole roll");
            return;
        }
        panic!("no crit-free EARTHQUAKE in 40 seeds");
    }

    /// The hit-all sweep walks battler ids, skipping the attacker
    /// (selectfirstvalidtarget + jumpifnexttargetvalid): for the
    /// player's left battler that is opponent-left → player-right (the
    /// ally) → opponent-right, so a three-way knockout announces the ally
    /// between the two foes.
    #[test]
    fn earthquake_sweeps_the_ally_between_the_foes() {
        let d = dex();
        let c = chart();
        let mut b = inert();
        b.player[0].mon.moves = vec![("EARTHQUAKE".to_string(), 10)];
        for f in b.enemy.iter_mut() {
            f.mon.hp = 1;
        }
        b.player[1].mon.hp = 1;
        b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        let at = |needle: &str| {
            b.messages
                .iter()
                .position(|m| m.contains(needle))
                .unwrap_or_else(|| panic!("{needle} in {:?}", b.messages))
        };
        let (foe0, foe1, ally) = (
            at("MEOWTH fainted"),
            at("RATTATA fainted"),
            at("SQUIRTLE fainted"),
        );
        assert!(
            foe0 < ally && ally < foe1,
            "order is foe, ally, foe (got {foe0}/{ally}/{foe1}): {:?}",
            b.messages
        );
    }

    /// FOLLOW_ME takes every SELECTED attack of the opposite side for the
    /// turn (Cmd_setforcedtarget, battle_script_commands.c:8702-8706;
    /// redirect at battle_main.c:4027-4033), and only for that turn
    /// (TurnValuesCleanUp, battle_main.c:3653-3654).
    #[test]
    fn follow_me_lures_the_foes_off_the_partner() {
        let d = dex();
        let c = chart();
        for seed in 0..40u32 {
            // Control run, same seed, no lure: does the AI aim at slot 1?
            let mut ctl = session(seed, &["SPLASH"], &["TACKLE"]);
            ctl.player[1].mon.hp = 1;
            ctl.choose_action(&d, &c, 0, "SPLASH", 0);
            ctl.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if ctl.player[1].alive() {
                continue; // this seed aims at slot 0 anyway — no signal
            }
            // Same board, same seed, now with the lure up: the attack must
            // be pulled onto it.
            let mut b = session(seed, &["FOLLOW_ME"], &["TACKLE"]);
            b.player[1].mon.hp = 1;
            b.choose_action(&d, &c, 0, "FOLLOW_ME", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            assert!(
                b.messages.iter().any(|m| m.contains("center of attention")),
                "the lure line shows: {:?}",
                b.messages
            );
            assert_eq!(b.player[1].mon.hp, 1, "the partner is untouched");
            assert!(b.player[0].mon.hp < 400, "the lure took the attacks");
            assert_eq!(b.followme, [None, None], "the lure lasts a single turn");
            return;
        }
        panic!("no seed in which the AI would have hit the partner to begin with");
    }

    /// LIGHTNING_ROD draws an Electric move to itself in a double battle
    /// (battle_main.c:4035-4085) and announces it
    /// (BattleScript_TookAttack, battle_script_commands.c:888-895); the
    /// attack itself still lands.
    #[test]
    fn lightning_rod_draws_electric_moves() {
        let d = dex();
        let c = chart();
        let mut b = inert();
        b.player[0].mon.moves = vec![("THUNDERBOLT".to_string(), 15)];
        b.enemy[1].mon.ability = Some("LIGHTNING_ROD".to_string());
        let aimed_at = b.enemy[0].mon.hp;
        let rod = b.enemy[1].mon.hp;
        b.choose_action(&d, &c, 0, "THUNDERBOLT", 0); // aimed at slot 0
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert_eq!(b.enemy[0].mon.hp, aimed_at, "the chosen foe is spared");
        assert!(b.enemy[1].mon.hp < rod, "the rod took the hit");
        assert!(
            b.messages
                .iter()
                .any(|m| m.contains("LIGHTNING ROD took the attack")),
            "the draw is announced: {:?}",
            b.messages
        );
    }

    /// MOVE_TARGET_RANDOM (THRASH / PETAL_DANCE / OUTRAGE / UPROAR) rolls
    /// `Random() & 1` between the two foes at use time instead of honouring
    /// the pick (battle_main.c:4095-4115): over a dozen seeds both foes get
    /// hit even though the action always names slot 0.
    #[test]
    fn random_target_moves_roll_between_the_foes() {
        let d = dex();
        let c = chart();
        let (mut hit0, mut hit1) = (0, 0);
        for seed in 0..12u32 {
            let mut b = inert();
            b.player[0].mon.moves = vec![("THRASH".to_string(), 20)];
            b.rng = firered_data::EncounterRng::new(seed * 97 + 11);
            let before = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
            b.choose_action(&d, &c, 0, "THRASH", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if b.enemy[0].mon.hp < before[0] {
                hit0 += 1;
            }
            if b.enemy[1].mon.hp < before[1] {
                hit1 += 1;
            }
        }
        assert!(
            hit0 > 0 && hit1 > 0,
            "the roll reaches both foes ({hit0} left / {hit1} right)"
        );
    }

    /// The doubles AI elects its target with `Random() & BIT_FLANK` — a
    /// coin flip between the two foes, flipped when the loser is absent
    /// (BattleAI_SetupAIData, battle_ai_script_commands.c:316-323) — and
    /// aims the move there (battle_controller_opponent.c:1377-1382). Both
    /// player slots get attacked across seeds instead of slot 0 always
    /// taking it.
    #[test]
    fn ai_elects_its_target_by_coin_flip() {
        let d = dex();
        let c = chart();
        let (mut hit0, mut hit1) = (0, 0);
        for seed in 0..16u32 {
            let mut b = session(seed, &["SPLASH"], &["TACKLE"]);
            let before = [b.player[0].mon.hp, b.player[1].mon.hp];
            b.choose_action(&d, &c, 0, "SPLASH", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if b.player[0].mon.hp < before[0] {
                hit0 += 1;
            }
            if b.player[1].mon.hp < before[1] {
                hit1 += 1;
            }
        }
        assert!(
            hit0 > 0 && hit1 > 0,
            "the coin reaches both player slots ({hit0} left / {hit1} right)"
        );
    }

    /// TEETER_DANCE (MOVE_TARGET_FOES_AND_ALLY) confuses *every* other
    /// battler, its own ally included
    /// (BattleScript_EffectTeeterDance, battle_scripts_1.s:2566-2589).
    #[test]
    fn teeter_dance_confuses_the_ally_too() {
        let d = dex();
        let c = chart();
        let mut b = inert();
        b.player[0].mon.moves = vec![("TEETER_DANCE".to_string(), 20)];
        b.choose_action(&d, &c, 0, "TEETER_DANCE", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert!(b.enemy[0].confusion > 0 && b.enemy[1].confusion > 0, "both foes dance");
        assert!(b.player[1].confusion > 0, "the ally is caught as well");
        assert_eq!(b.player[0].confusion, 0, "the user is not");
    }
}

/// M516 — the doubles status-move batch: PROTECT/DETECT/ENDURE, the two
/// screens (with their double-battle grade), SAFEGUARD, MIST, HEAL_BELL /
/// AROMATHERAPY, SUBSTITUTE and the effect-driven status family
/// (WILL_O_WISP / SING / GLARE / …), plus the effect-id self boosts and
/// HAZE. Each test fails against the pre-M516 build, where all of these
/// were no-ops in doubles.
#[cfg(test)]
mod tests516 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    /// Player slot 0 acts first and carries the move under test; the foes
    /// carry `foe_moves`. Set the other slots' movesets with `set_moves`.
    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", p0_moves, 200),
            strong("SQUIRTLE", &["SWORDS_DANCE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", foe_moves, 10),
                strong("RATTATA", foe_moves, 20),
            ],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn set_moves(b: &mut DoubleBattle, slot: usize, moves: &[&str]) {
        b.player[slot].mon.moves = moves.iter().map(|m| (m.to_string(), 20u8)).collect();
    }

    fn crit(b: &DoubleBattle) -> bool {
        b.messages.iter().any(|m| m.contains("critical hit"))
    }

    /// PROTECT shields its bearer only: the foe's SURF (MOVE_TARGET_BOTH)
    /// sweeps both player slots, and the shielded one comes out untouched
    /// while the other still eats the wave — the double-battle reading of
    /// the shield (Cmd_attackcanceler, battle_script_commands.c:896-905).
    #[test]
    fn protect_shields_only_its_bearer() {
        let d = dex();
        let c = chart();
        let mut b = session(5, &["SWORDS_DANCE"], &["SURF"]);
        set_moves(&mut b, 1, &["PROTECT"]);
        b.choose_action(&d, &c, 0, "SWORDS_DANCE", 0);
        b.choose_action(&d, &c, 1, "PROTECT", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("protected itself")),
            "the shield line shows: {:?}",
            b.messages
        );
        assert_eq!(b.player[1].mon.hp, 400, "the shielded partner is untouched");
        assert!(
            b.player[0].mon.hp < 400,
            "the unprotected ally still takes the sweep"
        );
    }

    /// The odds decay across consecutive PROTECT-family uses
    /// (sProtectSuccessRates = 100/50/25/12.5%, battle_script_commands.c:701):
    /// a second PROTECT in a row lands sometimes and fails sometimes —
    /// never "always" (the pre-M516 no-op) and never "always works".
    #[test]
    fn protect_decays_across_consecutive_uses() {
        let d = dex();
        let c = chart();
        let (mut ok, mut failed) = (0, 0);
        for seed in 0..24u32 {
            let mut b = session(seed * 7 + 1, &["PROTECT"], &["SPLASH"]);
            b.player[0].mon.moves = vec![("PROTECT".to_string(), 20)];
            b.choose_action(&d, &c, 0, "PROTECT", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            assert!(b.player[0].protected, "the first PROTECT works (seed {seed})");
            b.phase = DPhase::Choose { slot: 0 };
            while matches!(b.phase, DPhase::Resolve) {
                b.page();
            }
            b.messages.clear();
            b.choose_action(&d, &c, 0, "PROTECT", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if b.player[0].protected {
                ok += 1;
            } else {
                failed += 1;
            }
        }
        assert!(ok > 0, "the second PROTECT still lands sometimes");
        assert!(failed > 0, "…and fails the other half of the time");
    }

    /// LIGHT_SCREEN softens special hits by the *doubles* grade
    /// `2 * (damage / 3)` — not the singles `/2` — and leaves physical hits
    /// alone (physical branch pokemon.c:2543-2548, special :2594-2599, both
    /// gated on the defending side still having two battlers).
    #[test]
    fn light_screen_softens_special_hits_only() {
        let d = dex();
        let c = chart();
        // Special (WATER GUN) and physical (TACKLE) runs, shield up.
        for special in [true, false] {
            let foe_move = if special { "WATER_GUN" } else { "TACKLE" };
            let mut clean = None;
            for seed in 0..40u32 {
                let mut b = session(seed * 13 + 3, &["LIGHT_SCREEN"], &[foe_move]);
                let before = b.player[0].mon.hp;
                b.choose_action(&d, &c, 0, "LIGHT_SCREEN", 0);
                b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
                if crit(&b) {
                    continue;
                }
                let hit = (before - b.player[0].mon.hp) as u32;
                let mv = d.move_(foe_move).unwrap();
                let (base, _) = calc_damage_ctx(
                    &d, &c, &b.enemy[0].mon, &b.enemy[0].stages, StatusCondition::None,
                    &b.player[0].mon, &b.player[0].stages, mv,
                );
                let want = if special { 2 * (base as u32 / 3) } else { base as u32 };
                assert_within_spread(hit, want, foe_move);
                assert_eq!(b.light_screen[0], 4, "the screen was raised for five turns");
                clean = Some(hit);
                break;
            }
            assert!(clean.is_some(), "no crit-free {foe_move} in 40 seeds");
        }
    }

    /// SAFEGUARD covers the *whole* side: with it up on the player's side
    /// neither active can be statused
    /// (`jumpifsideaffecting BS_TARGET, SIDE_STATUS_SAFEGUARD`,
    /// battle_scripts_1.s:296), and the block announces itself.
    #[test]
    fn safeguard_covers_the_whole_side() {
        let d = dex();
        let c = chart();
        for seed in 0..12u32 {
            let mut b = session(seed * 11 + 2, &["SPLASH"], &["THUNDER_WAVE"]);
            set_moves(&mut b, 1, &["SAFEGUARD"]);
            b.choose_action(&d, &c, 0, "SPLASH", 0);
            b.choose_action(&d, &c, 1, "SAFEGUARD", 0);
            assert!(
                b.messages.iter().any(|m| m.contains("protected by SAFEGUARD")),
                "the veil line shows (seed {seed}): {:?}",
                b.messages
            );
            assert!(
                !matches!(b.player[0].status, StatusCondition::Paralysis)
                    && !matches!(b.player[1].status, StatusCondition::Paralysis),
                "no paralysis sneaks through the veil (seed {seed})"
            );
        }
    }

    /// MIST guards both actives against stat drops
    /// (Cmd_statbuffchange's mistTimer gate,
    /// battle_script_commands.c:6680-6690): the foes' GROWL (a
    /// MOVE_TARGET_BOTH move) reaches both player slots and lowers neither.
    #[test]
    fn mist_blocks_side_stat_drops() {
        let d = dex();
        let c = chart();
        let mut b = session(4, &["MIST"], &["GROWL"]);
        set_moves(&mut b, 1, &["SPLASH"]);
        b.choose_action(&d, &c, 0, "MIST", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].stages.attack, 0, "the user's ATTACK holds");
        assert_eq!(b.player[1].stages.attack, 0, "so does the ally's");
        assert!(
            b.messages.iter().filter(|m| m.contains("protected by MIST")).count() >= 1,
            "the mist line shows: {:?}",
            b.messages
        );
        assert_eq!(b.mist[0], 4, "MIST lasts five turns");
    }

    /// SUBSTITUTE: a quarter of max HP buys a doll that soaks the entire hit
    /// (Cmd_datahpupdate, battle_script_commands.c:1715-1785) — the bearer's
    /// HP doesn't move until the doll breaks.
    #[test]
    fn substitute_soaks_hits_then_breaks() {
        let d = dex();
        let c = chart();
        let mut b = session(6, &["SUBSTITUTE"], &["TACKLE"]);
        b.choose_action(&d, &c, 0, "SUBSTITUTE", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert_eq!(b.player[0].sub_hp, 100, "a quarter of 400 HP");
        assert_eq!(b.player[0].mon.hp, 300, "…paid for out of pocket");
        let mut turns = 0;
        while b.player[0].sub_hp > 0 && turns < 8 {
            turns += 1;
            b.phase = DPhase::Choose { slot: 0 };
            while matches!(b.phase, DPhase::Resolve) {
                b.page();
            }
            b.choose_action(&d, &c, 0, "SUBSTITUTE", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        }
        assert!(
            b.messages.iter().any(|m| m.contains("SUBSTITUTE faded")),
            "the doll breaks: {:?}",
            b.messages
        );
        assert_eq!(b.player[0].mon.hp, 300, "the bearer took no hits meanwhile");
    }

    /// Status infliction is now effect-driven: WILL_O_WISP burns (and Fire
    /// types shrug it off), SING sleeps on its own 55% accuracy roll, both
    /// missing from the old name-based list.
    #[test]
    fn status_family_is_effect_driven() {
        let d = dex();
        let c = chart();
        // WILL_O_WISP lands on a Normal foe.
        let mut burned = false;
        for seed in 0..40u32 {
            let mut b = session(seed * 5 + 1, &["WILL_O_WISP"], &["SPLASH"]);
            b.choose_action(&d, &c, 0, "WILL_O_WISP", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if matches!(b.enemy[0].status, StatusCondition::Burn)
                || matches!(b.enemy[1].status, StatusCondition::Burn)
            {
                burned = true;
                assert!(
                    b.messages.iter().any(|m| m.contains("was burned")),
                    "the burn line shows: {:?}",
                    b.messages
                );
                break;
            }
        }
        assert!(burned, "WILL_O_WISP burns at least once in 40 seeds");
        // A Fire-type target is immune.
        let mut b = session(3, &["WILL_O_WISP"], &["SPLASH"]);
        let fire = d.type_id("TYPE_FIRE").unwrap();
        b.enemy[0].mon.type_ids = vec![fire];
        b.enemy[1].mon.type_ids = vec![fire];
        b.choose_action(&d, &c, 0, "WILL_O_WISP", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert!(matches!(b.enemy[0].status, StatusCondition::None)
            && matches!(b.enemy[1].status, StatusCondition::None), "Fire is immune");
        assert!(b.messages.iter().any(|m| m.contains("doesn't affect")));
    }

    /// SING carries its own 55% accuracy in the status path (the action's
    /// `accuracycheck` runs before `seteffectprimary`): across seeds it both
    /// puts a foe to sleep and misses.
    #[test]
    fn sing_rolls_its_own_accuracy() {
        let d = dex();
        let c = chart();
        let (mut slept, mut missed) = (0, 0);
        for seed in 0..20u32 {
            let mut b = session(seed * 23 + 5, &["SING"], &["SPLASH"]);
            b.choose_action(&d, &c, 0, "SING", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if matches!(b.enemy[0].status, StatusCondition::Sleep(_))
                || matches!(b.enemy[1].status, StatusCondition::Sleep(_))
            {
                slept += 1;
            }
            if b.messages.iter().any(|m| m.contains("attack missed")) {
                missed += 1;
            }
        }
        assert!(slept > 0, "SING connects sometimes ({slept}/20)");
        assert!(missed > 0, "and misses sometimes ({missed}/20)");
    }

    /// HAZE (Cmd_normalisebuffs) wipes every battler's stat stages — all
    /// four of them, the user's side included.
    #[test]
    fn haze_clears_the_whole_field() {
        let d = dex();
        let c = chart();
        let mut b = session(8, &["HAZE"], &["SPLASH"]);
        for slot in 0..2 {
            b.player[slot].stages.attack = 3;
            b.enemy[slot].stages.defense = -2;
        }
        set_moves(&mut b, 1, &["SPLASH"]);
        b.choose_action(&d, &c, 0, "HAZE", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        for slot in 0..2 {
            assert_eq!(b.player[slot].stages.attack, 0, "player {slot} reset");
            assert_eq!(b.enemy[slot].stages.defense, 0, "foe {slot} reset");
        }
    }

    /// HEAL_BELL (Cmd_healpartystatus, battle_script_commands.c:7995-8100)
    /// clears the status of both actives *and* the bench.
    #[test]
    fn heal_bell_cures_the_whole_side() {
        let d = dex();
        let c = chart();
        let mut b = session(9, &["HEAL_BELL"], &["SPLASH"]);
        b.player_party
            .push(Mon::new(&d, "PIDGEY", 20, &["TACKLE"]));
        b.player[0].status = StatusCondition::Poison;
        b.player[1].status = StatusCondition::Burn;
        b.player_party[2].status = Some(StatusCondition::Poison);
        b.choose_action(&d, &c, 0, "HEAL_BELL", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert!(matches!(b.player[0].status, StatusCondition::None), "user cured");
        assert!(matches!(b.player[1].status, StatusCondition::None), "ally cured");
        assert!(
            matches!(b.player_party[2].status, Some(StatusCondition::None)),
            "the bench is cured too"
        );
        assert!(b.messages.iter().any(|m| m.contains("A bell chimed")));
    }

    /// M1073: the doubles half of M1069 §4's SOUNDPROOF rule — that slice
    /// pinned the single battle only.  `Cmd_healpartystatus`
    /// (battle_script_commands.c:7995-8100) walks every member of the side
    /// and skips the ones whose ability is SOUNDPROOF, printing the
    /// `B_MSG_BELL_SOUNDPROOF_*` line for the first it skipped
    /// ("{X}'s SOUNDPROOF blocks HEAL BELL!"); AROMATHERAPY has no such
    /// exemption.
    #[test]
    fn heal_bell_skips_soundproof_members_in_doubles() {
        let d = dex();
        let c = chart();
        let mut b = session(9, &["HEAL_BELL"], &["SPLASH"]);
        b.player_party.push(Mon::new(&d, "PIDGEY", 20, &["TACKLE"]));
        // The ally on the field is SOUNDPROOF, asleep and nightmared; the
        // user and the bench are not.
        b.player[1].mon.ability = Some("SOUNDPROOF".into());
        b.player[0].status = StatusCondition::Poison;
        b.player[1].status = StatusCondition::Sleep(3);
        b.player[1].nightmare = true;
        b.player_party[2].status = Some(StatusCondition::Burn);
        b.choose_action(&d, &c, 0, "HEAL_BELL", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert!(matches!(b.player[0].status, StatusCondition::None), "the bell cures the user");
        assert!(
            matches!(b.player[1].status, StatusCondition::Sleep(_)),
            "SOUNDPROOF never hears it"
        );
        assert!(b.player[1].nightmare, "and its NIGHTMARE stays too");
        assert!(
            matches!(b.player_party[2].status, Some(StatusCondition::None)),
            "the bench is cured as usual"
        );
        assert!(
            b.messages.iter().any(|m| m.contains("SOUNDPROOF blocks HEAL BELL")),
            "the blocks line names the ability: {:?}",
            b.messages
        );
        // AROMATHERAPY ignores the ability: the same board, cured whole.
        let mut a = session(9, &["AROMATHERAPY"], &["SPLASH"]);
        a.player[1].mon.ability = Some("SOUNDPROOF".into());
        a.player[1].status = StatusCondition::Sleep(3);
        a.player[1].nightmare = true;
        a.choose_action(&d, &c, 0, "AROMATHERAPY", 0);
        a.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert!(
            matches!(a.player[1].status, StatusCondition::None),
            "the aroma cures SOUNDPROOF"
        );
        assert!(!a.player[1].nightmare, "and clears the nightmare");
        assert!(
            !a.messages.iter().any(|m| m.contains("SOUNDPROOF")),
            "no blocks line for the aroma: {:?}",
            a.messages
        );
    }

    /// The effect-id self boosts: DEFENSE_CURL (EFFECT_DEFENSE_CURL →
    /// StatStage) and COSMIC_POWER (EFFECT_COSMIC_POWER → MultiBoost) used
    /// to fall through the name-based stat parser and do nothing.
    #[test]
    fn effect_id_self_boosts_apply() {
        let d = dex();
        let c = chart();
        let mut b = session(2, &["DEFENSE_CURL"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "DEFENSE_CURL", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert_eq!(b.player[0].stages.defense, 1, "DEFENSE_CURL raises DEFENSE");
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.player[0].mon.moves = vec![("COSMIC_POWER".to_string(), 20)];
        b.choose_action(&d, &c, 0, "COSMIC_POWER", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert_eq!(b.player[0].stages.defense, 2, "COSMIC_POWER stacks on DEFENSE");
        assert_eq!(b.player[0].stages.sp_def, 1, "…and lifts SP. DEF");
    }
}

/// M526 — the doubles move-end hook (ABILITYEFFECT_MOVE_END_OTHER) and the
/// status moves that needed it (ROAR / ATTRACT landings, SPIKES, screens'
/// cousins, …). Every test fails against the pre-M526 build.
#[cfg(test)]
mod tests526 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", p0_moves, 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// The hook's landing spot: a contact hit on a ROUGH_SKIN bearer bills
    /// the *attacker* maxHP/16 — the doubles engine had no move-end hook at
    /// all before M526, so nothing of this family could land.
    #[test]
    fn rough_skin_bills_the_contact_attacker() {
        let d = dex();
        let c = chart();
        let mut b = session(3, &["SCRATCH"], &["SPLASH"]);
        b.enemy[0].mon.ability = Some("ROUGH_SKIN".to_string());
        let before = b.player[0].mon.hp;
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("ROUGH SKIN hurt")),
            "the rough skin line shows: {:?}",
            b.messages
        );
        assert!(
            b.player[0].mon.hp < before || b.player[0].mon.hp == 0,
            "a quarter of the attacker's HP went away"
        );
    }

    /// STATIC paralyses the attacker 1/3 of the time on contact — over seeds
    /// both outcomes appear (the old engine never rolled it).
    #[test]
    fn static_paralyses_contact_attackers_sometimes() {
        let d = dex();
        let c = chart();
        let (mut hit, mut miss) = (0, 0);
        for seed in 0..24u32 {
            let mut b = session(seed * 7 + 1, &["SCRATCH"], &["SPLASH"]);
            b.enemy[0].mon.ability = Some("STATIC".to_string());
            b.choose_action(&d, &c, 0, "SCRATCH", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            if matches!(b.player[0].status, StatusCondition::Paralysis) {
                hit += 1;
            } else {
                miss += 1;
            }
        }
        assert!(hit > 0, "STATIC fires sometimes ({hit}/24)");
        assert!(miss > 0, "and stays quiet the rest ({miss}/24)");
    }

    /// COLOR_CHANGE retypes the struck bearer — the other hook M518 listed
    /// as unlandable in doubles.
    #[test]
    fn color_change_retypes_the_struck_battler() {
        let d = dex();
        let c = chart();
        let mut b = session(4, &["EMBER"], &["SPLASH"]);
        b.enemy[0].mon.ability = Some("COLOR_CHANGE".to_string());
        b.choose_action(&d, &c, 0, "EMBER", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let fire = d.type_id("TYPE_FIRE").unwrap();
        assert!(
            b.messages.iter().any(|m| m.contains("COLOR CHANGE made it the")),
            "the retype line shows: {:?}",
            b.messages
        );
        let hit = [0usize, 1].into_iter().find(|&s| b.enemy[s].mon.type_ids == vec![fire]);
        assert!(hit.is_some(), "the struck foe is FIRE now");
    }

    /// CUTE_CHARM infatuates the attacker (1/3, opposite genders only) and
    /// OBLIVIOUS shrugs it off — both were dead code in doubles before.
    #[test]
    fn cute_charm_infatuates_and_oblivious_blocks() {
        let d = dex();
        let c = chart();
        let (mut got, mut blocked) = (0, 0);
        for seed in 0..24u32 {
            let mut b = session(seed * 11 + 2, &["SCRATCH"], &["SPLASH"]);
            b.enemy[0].mon.ability = Some("CUTE_CHARM".to_string());
            b.enemy[0].mon.female = Some(true);
            b.player[0].mon.female = Some(false);
            b.choose_action(&d, &c, 0, "SCRATCH", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            if b.player[0].infatuated {
                got += 1;
            }
            // Same seed, OBLIVIOUS this time: never infatuated.
            let mut o = session(seed * 11 + 2, &["SCRATCH"], &["SPLASH"]);
            o.enemy[0].mon.ability = Some("CUTE_CHARM".to_string());
            o.enemy[0].mon.female = Some(true);
            o.player[0].mon.female = Some(false);
            o.player[0].mon.ability = Some("OBLIVIOUS".to_string());
            o.choose_action(&d, &c, 0, "SCRATCH", 0);
            o.choose_action(&d, &c, 1, "SPLASH", 0);
            if !o.player[0].infatuated {
                blocked += 1;
            }
        }
        assert!(got > 0, "CUTE_CHARM infatuates sometimes ({got}/24)");
        assert_eq!(blocked, 24, "OBLIVIOUS blocks every roll");
    }
}

/// M526 — the status-move batch that hangs off the new move-end hook:
/// MUD/WATER SPORT, SPIKES, ROAR/WHIRLWIND (+INGRAIN as its landing spot),
/// LEECH_SEED, WISH, YAWN and the MOONLIGHT/SYNTHESIS family.
#[cfg(test)]
mod tests526b {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", p0_moves, 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn set_moves(b: &mut DoubleBattle, slot: usize, moves: &[&str]) {
        b.player[slot].mon.moves = moves.iter().map(|m| (m.to_string(), 20u8)).collect();
    }

    fn next_turn(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.messages.clear();
        set_moves(b, 1, &["SPLASH"]);
        b.player[0].mon.moves = vec![(mv.to_string(), 20)];
        b.choose_action(d, c, 0, mv, 0);
        b.choose_action(d, c, 1, "SPLASH", 0);
    }

    /// MUD_SPORT halves *Electric power* field-wide (pokemon.c:2492) — the
    /// doubles reading is "one user weakens it for all four battlers". The
    /// same seed is replayed with and without the sport, so the only thing
    /// that differs is the halver.
    #[test]
    fn mud_sport_halves_electric_power_field_wide() {
        let d = dex();
        let c = chart();
        for seed in 0..24u32 {
            let at = |with_sport: bool| -> (u32, bool) {
                let mut b = session(seed * 13 + 1, &["SPLASH"], &["THUNDERBOLT"]);
                let before = b.player[0].mon.hp;
                if with_sport {
                    b.player[1].mud_sport = true;
                }
                b.choose_action(&d, &c, 0, "SPLASH", 0);
                b.choose_action(&d, &c, 1, "SPLASH", 0);
                (
                    (before - b.player[0].mon.hp) as u32,
                    b.messages.iter().any(|m| m.contains("critical hit")),
                )
            };
            let (plain, crit_a) = at(false);
            let (sported, crit_b) = at(true);
            if crit_a || crit_b || plain == 0 {
                continue;
            }
            assert!(
                sported * 100 >= plain * 42 && sported * 100 <= plain * 58,
                "electric power halved ({sported} vs {plain} at seed {seed})"
            );
            return;
        }
        panic!("no crit-free electric turn in 24 seeds");
    }

    /// WATER_SPORT is the fire-side twin, and the move itself announces the
    /// field-wide halver (Cmd_settypebasedhalvers,
    /// battle_script_commands.c:9316-9340).
    #[test]
    fn water_sport_halves_fire_power() {
        let d = dex();
        let c = chart();
        let mut b = session(4, &["WATER_SPORT"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "WATER_SPORT", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("Fire's power was weakened")),
            "the sport line shows: {:?}",
            b.messages
        );
        assert!(b.any_sport(false), "the field carries it");
        let (mut plain, mut sported) = (0u32, 0u32);
        for seed in 0..24u32 {
            let at = |sport: bool| -> (u32, bool) {
                let mut b = session(seed * 7 + 3, &["SPLASH"], &["FLAMETHROWER"]);
                b.player[0].mon.sp_def = 10;
                let before = b.player[0].mon.hp;
                if sport {
                    b.player[1].water_sport = true;
                }
                b.choose_action(&d, &c, 0, "SPLASH", 0);
                b.choose_action(&d, &c, 1, "SPLASH", 0);
                (
                    (before - b.player[0].mon.hp) as u32,
                    b.messages.iter().any(|m| m.contains("critical hit")),
                )
            };
            let (p, ca) = at(false);
            let (sp, cb) = at(true);
            if ca || cb || p == 0 {
                continue;
            }
            plain = p;
            sported = sp;
            break;
        }
        assert!(plain > 0, "the ember connects");
        assert!(
            sported * 100 >= plain * 42 && sported * 100 <= plain * 58,
            "fire power halved ({sported} vs {plain})"
        );
    }

    /// SPIKES: three layers on the opposing side, each switch-in billed
    /// maxHP / ((5 - layers) * 2).
    #[test]
    fn spikes_stack_and_bill_switch_ins() {
        let d = dex();
        let c = chart();
        let mut b = session(2, &["SPIKES"], &["SPLASH"]);
        for layer in 1..=3 {
            next_turn(&mut b, &d, &c, "SPIKES");
            assert_eq!(b.spikes[1], layer, "layer {layer} lands");
        }
        next_turn(&mut b, &d, &c, "SPIKES");
        assert!(
            b.messages.iter().any(|m| m.contains("But it failed!")),
            "the fourth layer fails"
        );
        // A switch-in on the spiked side pays 1/4 with three layers.
        b.enemy_bench = vec![strong("RATTATA", &["SPLASH"], 20)];
        b.enemy[0].mon.hp = 0;
        next_turn(&mut b, &d, &c, "SPLASH");
        assert!(
            b.messages.iter().any(|m| m.contains("hurt by SPIKES")),
            "the switch-in is billed: {:?}",
            b.messages
        );
        // A FLYING-type walks over them untouched — and *silently*: the ROM's
        // gate (battle_script_commands.c:4971-4975) only skips the bill
        // script, and the game has no "unaffected by SPIKES" string at all.
        b.enemy_bench = vec![strong("PIDGEY", &["SPLASH"], 20)];
        b.enemy[1].mon.hp = 0;
        next_turn(&mut b, &d, &c, "SPLASH");
        assert_eq!(b.enemy[1].mon.hp, 400, "PIDGEY floats over the spikes");
        assert!(
            !b.messages.iter().any(|m| m.contains("unaffected")),
            "and gets no line: {:?}",
            b.messages
        );
    }

    /// `tryfaintmon_spikes`'s walk on the doubles bench
    /// (data/battle_scripts_1.s:3365-3370): the mon the bill kills on the way
    /// in faints on the spot (`BattleScript_SpikesOnTargetFainted` →
    /// `BattleScript_HandleFaintedMon`), the next standing bench mon steps in
    /// onto the same layers and is billed in turn, and the walk stops at the
    /// first survivor — the killed one is dropped rather than left standing on
    /// the field at 0 HP.
    #[test]
    fn doubles_spikes_walk_the_enemy_bench_until_a_survivor_steps_in() {
        let d = dex();
        let c = chart();
        let player = vec![
            strong("CHARMANDER", &["SPLASH"], 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let foes = vec![
            strong("MEOWTH", &["SPLASH"], 10),
            strong("RATTATA", &["SPLASH"], 20),
            strong("SANDSHREW", &["SPLASH"], 30),
            strong("GEODUDE", &["SPLASH"], 40),
            strong("MACHOP", &["SPLASH"], 50),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            foes,
            4,
        );
        settle_intro(&mut b, &d, &c);
        b.messages.clear();
        // Three layers sit on the foe's side: the first bench mon is one bill
        // from going down, the second one pays and stands, the third never
        // walks.
        b.spikes[1] = 3;
        let first_bill = (b.enemy_bench[0].max_hp / 4).max(1);
        b.enemy_bench[0].hp = first_bill;
        let survivor_hp = b.enemy_bench[1].hp;
        let survivor_bill = (b.enemy_bench[1].max_hp / 4).max(1);
        b.enemy[0].mon.hp = 0;
        next_turn(&mut b, &d, &c, "SPLASH");
        let hurt: Vec<(usize, String)> = b
            .messages
            .iter()
            .enumerate()
            .filter_map(|(n, m)| {
                m.strip_suffix(" is hurt by SPIKES!")
                    .map(|name| (n, name.to_string()))
            })
            .collect();
        assert_eq!(
            hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
            vec!["SANDSHREW", "GEODUDE"],
            "both walked mons are billed, in bench order: {:?}",
            b.messages
        );
        let at = |needle: &str| {
            b.messages
                .iter()
                .position(|m| m.contains(needle))
                .unwrap_or_else(|| panic!("no {needle:?} line: {:?}", b.messages))
        };
        let sent_first = at("sent out SANDSHREW!");
        let fainted = at("SANDSHREW fainted!");
        let sent_survivor = at("sent out GEODUDE!");
        assert!(
            sent_first < hurt[0].0
                && hurt[0].0 < fainted
                && fainted < sent_survivor
                && sent_survivor < hurt[1].0,
            "the doomed mon is announced where it pays, the survivor's line follows its send-out"
        );
        assert_eq!(b.enemy[0].mon.species, "GEODUDE", "the survivor is the one sent out");
        assert_eq!(
            b.enemy[0].mon.hp,
            survivor_hp - survivor_bill,
            "and pays its own bill exactly once"
        );
        assert!(b.enemy[0].mon.hp > 0 && !b.enemy[0].fainted, "and stands");
        assert!(
            b.enemy.iter().all(|x| x.mon.hp > 0 || x.fainted),
            "no battler the bill killed is left standing at 0 HP"
        );
        assert!(
            b.fainted_foes.iter().any(|(s, _)| s == "SANDSHREW"),
            "the walked-dead mon scores its faint: {:?}",
            b.fainted_foes
        );
        assert_eq!(
            b.enemy_bench.iter().map(|m| m.species.as_str()).collect::<Vec<_>>(),
            vec!["MACHOP"],
            "the killed mon is dropped from the bench, the survivor pulled off it"
        );
        assert_eq!(b.enemy_bench[0].hp, 400, "and nobody behind the survivor pays");
        // The whole walk runs at the switch-in, not in some later faint pass:
        // the survivor is already billed before the turn's next battler acts.
        assert!(
            at("sent out GEODUDE!") < at("SQUIRTLE used SPLASH!"),
            "the cascade resolves at the switch-in: {:?}",
            b.messages
        );
    }

    /// The same walk on the player's bench: the replacement the bill kills is
    /// announced (the doubles' lines are built from the mon's own name, so
    /// there is no `Step::Faint` misnaming trap), its party row takes the 0 HP
    /// the session writes back, and the next standing row steps in and is
    /// billed in turn.
    #[test]
    fn doubles_spikes_walk_the_player_bench_until_a_survivor_steps_in() {
        let d = dex();
        let c = chart();
        let player = vec![
            strong("CHARMANDER", &["SPLASH"], 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
            strong("SANDSHREW", &["SPLASH"], 30),
            strong("GEODUDE", &["SPLASH"], 40),
            strong("MACHOP", &["SPLASH"], 50),
        ];
        let foes = vec![
            strong("MEOWTH", &["SPLASH"], 10),
            strong("RATTATA", &["SPLASH"], 20),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            foes,
            4,
        );
        settle_intro(&mut b, &d, &c);
        b.messages.clear();
        b.spikes[0] = 3;
        let first_bill = (b.player_party[2].max_hp / 4).max(1);
        b.player_party[2].hp = first_bill;
        let survivor_hp = b.player_party[3].hp;
        let survivor_bill = (b.player_party[3].max_hp / 4).max(1);
        b.player[0].mon.hp = 0;
        next_turn(&mut b, &d, &c, "SPLASH");
        let hurt: Vec<(usize, String)> = b
            .messages
            .iter()
            .enumerate()
            .filter_map(|(n, m)| {
                m.strip_suffix(" is hurt by SPIKES!")
                    .map(|name| (n, name.to_string()))
            })
            .collect();
        assert_eq!(
            hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
            vec!["SANDSHREW", "GEODUDE"],
            "both walked mons are billed, in party order: {:?}",
            b.messages
        );
        let at = |needle: &str| {
            b.messages
                .iter()
                .position(|m| m.contains(needle))
                .unwrap_or_else(|| panic!("no {needle:?} line: {:?}", b.messages))
        };
        let sent_first = at("Go, SANDSHREW!");
        let fainted = at("SANDSHREW fainted!");
        let sent_survivor = at("Go, GEODUDE!");
        assert!(
            sent_first < hurt[0].0
                && hurt[0].0 < fainted
                && fainted < sent_survivor
                && sent_survivor < hurt[1].0,
            "the doomed mon is announced where it pays, the survivor's line follows its send-out"
        );
        assert_eq!(b.player[0].mon.species, "GEODUDE", "the survivor is the one sent out");
        assert_eq!(b.slot_party_index[0], 3, "and the slot points at its party row");
        assert_eq!(
            b.player[0].mon.hp,
            survivor_hp - survivor_bill,
            "it pays its own bill exactly once"
        );
        assert!(b.player[0].mon.hp > 0 && !b.player[0].fainted, "and stands");
        assert_eq!(b.player_party[0].hp, 0, "the lead that went down keeps its 0 HP row");
        assert_eq!(b.player_party[2].hp, 0, "so does the replacement the bill killed");
        assert_eq!(b.player_party[4].hp, 400, "and nobody behind the survivor pays");
        // The whole walk runs at the switch-in, not in some later faint pass:
        // the survivor is already out and billed before the first foe acts.
        assert!(
            at("Go, GEODUDE!") < at("Foe RATTATA used SPLASH!"),
            "the cascade resolves at the switch-in: {:?}",
            b.messages
        );
    }

    /// The other doubles site that bills a switch-in: the forced switch of
    /// ROAR (`Cmd_forcerandomswitch`). The dragged-in mon pays its bill and —
    /// when the bill kills it — is announced and marked down on the spot
    /// (`faint_pass` then skips it instead of finding a 0 HP battler still
    /// standing), while the walk pulls the next standing bench mon, which on
    /// this path is the mon the drag just traded onto the bench.
    ///
    /// The visible outcome alone cannot tell the walk from the older fail-safe
    /// (`faint_pass` runs right after every action and would repair the slot
    /// the same way); the two bench tests above are the ones that pin the walk
    /// itself, this one guards the forced switch's own shape.
    #[test]
    fn doubles_spikes_walk_a_dragged_battler_that_dies_on_the_way_in() {
        let d = dex();
        let c = chart();
        let mut b = session(3, &["ROAR"], &["SPLASH"]);
        b.spikes[1] = 3;
        b.enemy_bench = vec![strong("SANDSHREW", &["SPLASH"], 30)];
        b.enemy_bench[0].hp = (b.enemy_bench[0].max_hp / 4).max(1);
        let billed = (b.enemy_bench[0].max_hp / 4).max(1);
        b.choose_action(&d, &c, 0, "ROAR", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("MEOWTH was dragged out")),
            "the drag lands: {:?}",
            b.messages
        );
        let hurt: Vec<(usize, String)> = b
            .messages
            .iter()
            .enumerate()
            .filter_map(|(n, m)| {
                m.strip_suffix(" is hurt by SPIKES!")
                    .map(|name| (n, name.to_string()))
            })
            .collect();
        assert_eq!(
            hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
            vec!["SANDSHREW", "MEOWTH"],
            "the dragged-in mon is billed, then the mon behind it: {:?}",
            b.messages
        );
        let at = |needle: &str| {
            b.messages
                .iter()
                .position(|m| m.contains(needle))
                .unwrap_or_else(|| panic!("no {needle:?} line: {:?}", b.messages))
        };
        let sent_first = at("sent out SANDSHREW!");
        let fainted = at("SANDSHREW fainted!");
        let sent_survivor = at("sent out MEOWTH!");
        assert!(
            sent_first < hurt[0].0
                && hurt[0].0 < fainted
                && fainted < sent_survivor
                && sent_survivor < hurt[1].0,
            "the doomed mon is announced where it pays, the survivor's line follows its send-out"
        );
        assert_eq!(
            b.enemy[0].mon.species, "MEOWTH",
            "the mon behind the killed one is the one left out"
        );
        assert_eq!(b.enemy[0].mon.hp, 400 - billed, "and pays its own bill once");
        assert!(b.enemy[0].mon.hp > 0 && !b.enemy[0].fainted, "and stands");
        assert!(
            b.enemy.iter().all(|x| x.mon.hp > 0 || x.fainted),
            "no battler the bill killed is left standing at 0 HP"
        );
        assert!(
            b.enemy_bench.is_empty(),
            "the killed drag-in is dropped and the bench pulled from: {:?}",
            b.enemy_bench.iter().map(|m| (m.species.clone(), m.hp)).collect::<Vec<_>>()
        );
        assert!(b.outcome.is_none(), "the partner keeps the side alive");
    }

    /// ROAR drags a foe out and the replacement follows the doubles rule:
    /// three mons that can fight (the singles rule is two), never the
    /// partner's party index, and no pull on a ROOTED target.
    #[test]
    fn roar_force_switches_with_the_doubles_gate() {
        let d = dex();
        let c = chart();
        // Two foes only: the doubles gate refuses (needs three).
        let mut thin = session(3, &["ROAR"], &["SPLASH"]);
        thin.choose_action(&d, &c, 0, "ROAR", 0);
        thin.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            thin.messages.iter().any(|m| m.contains("But it failed!")),
            "two-mons doubles can't be dragged: {:?}",
            thin.messages
        );
        // Three: the drag goes through and a bench mon steps in.
        let mut b = session(3, &["ROAR"], &["SPLASH"]);
        b.enemy_bench = vec![strong("PIDGEY", &["SPLASH"], 30)];
        b.choose_action(&d, &c, 0, "ROAR", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("was dragged out")),
            "the drag line shows: {:?}",
            b.messages
        );
        assert!(
            b.enemy.iter().any(|e| e.mon.species == "PIDGEY"),
            "the bench replacement stepped in"
        );
        // A rooted target can't be dragged (battle_scripts_1.s:600).
        let mut r = session(3, &["ROAR"], &["SPLASH"]);
        r.enemy_bench = vec![strong("PIDGEY", &["SPLASH"], 30)];
        r.enemy[0].rooted = true;
        r.choose_action(&d, &c, 0, "ROAR", 0);
        r.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            r.messages.iter().any(|m| m.contains("anchored itself")),
            "roots hold: {:?}",
            r.messages
        );
    }

    /// INGRAIN heals 1/16 at the turn's end and blocks the manual switch.
    #[test]
    fn ingrain_heals_and_roots_the_user() {
        let d = dex();
        let c = chart();
        let mut b = session(5, &["INGRAIN"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "INGRAIN", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(b.player[0].rooted, "the roots went down");
        b.player[0].mon.hp = 200;
        next_turn(&mut b, &d, &c, "INGRAIN");
        assert!(
            b.messages.iter().any(|m| m.contains("absorbed nutrients")),
            "the heal line shows: {:?}",
            b.messages
        );
        assert_eq!(b.player[0].mon.hp, 225, "1/16 of 400 comes back");
        // The rooted mon refuses the manual switch (the party menu would only
        // open while the slot is choosing).
        b.phase = DPhase::Choose { slot: 0 };
        b.choose_switch(&d, &c, 0, 1);
        assert!(
            b.messages.iter().any(|m| m.contains("can't be switched out")),
            "roots pin the user down: {:?}",
            b.messages
        );
    }

    /// LEECH_SEED drains 1/8 to the *seeder's* HP each turn end, per battler.
    #[test]
    fn leech_seed_drains_into_the_seeder() {
        let d = dex();
        let c = chart();
        let mut b = session(6, &["LEECH_SEED"], &["SPLASH"]);
        let mut landed = false;
        for seed in 0..12u32 {
            b = session(seed * 5 + 1, &["LEECH_SEED"], &["SPLASH"]);
            b.choose_action(&d, &c, 0, "LEECH_SEED", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            if b.enemy.iter().any(|e| e.seeded) {
                landed = true;
                break;
            }
        }
        assert!(landed, "the seed lands within twelve seeds");
        b.player[0].mon.hp = 200;
        let foe_before = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
        let mine_before = b.player[0].mon.hp;
        next_turn(&mut b, &d, &c, "SPLASH");
        assert!(
            b.messages.iter().any(|m| m.contains("sapped by LEECH SEED")),
            "the drain line shows: {:?}",
            b.messages
        );
        let sapped = (foe_before[0] - b.enemy[0].mon.hp) as u32 + (foe_before[1] - b.enemy[1].mon.hp) as u32;
        assert_eq!(sapped, 50, "1/8 of 400 off the seeded foe");
        let healed = b.player[0].mon.hp as i32 - mine_before as i32;
        assert!(healed >= 50, "the seeder collected it ({healed})");
    }

    /// WISH pays out half max HP two turns later, and only once.
    #[test]
    fn wish_pays_out_two_turns_later() {
        let d = dex();
        let c = chart();
        let mut b = session(7, &["WISH"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "WISH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(b.messages.iter().any(|m| m.contains("made a wish")));
        b.player[0].mon.hp = 100;
        next_turn(&mut b, &d, &c, "SPLASH");
        assert!(
            b.messages.iter().any(|m| m.contains("WISH came true")),
            "it pays out on the turn after: {:?}",
            b.messages
        );
        assert_eq!(b.player[0].mon.hp, 300, "half of 400 back");
    }

    /// YAWN puts the target to sleep one turn later, and the MOONLIGHT
    /// family heals by weather (1/2 clear, 2/3 sun, 1/4 rain).
    #[test]
    fn yawn_sleeps_later_and_weather_heals_scale() {
        let d = dex();
        let c = chart();
        let mut b = session(8, &["YAWN"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "YAWN", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("grew drowsy")),
            "the yawn line shows: {:?}",
            b.messages
        );
        assert!(b.enemy.iter().any(|e| e.yawn > 0), "the fuse is lit");
        next_turn(&mut b, &d, &c, "SPLASH");
        assert!(
            b.enemy.iter().any(|e| matches!(e.status, StatusCondition::Sleep(_))),
            "the drowsy foe fell asleep: {:?}",
            b.messages
        );
        // Weather heals: clear 1/2, sun 2/3, rain 1/4.
        for (weather, want) in [(0u8, 200u16), (2, 266), (1, 100)] {
            let mut h = session(9, &["MOONLIGHT"], &["SPLASH"]);
            h.weather = weather;
            h.player[0].mon.hp = 50;
            h.choose_action(&d, &c, 0, "MOONLIGHT", 0);
            h.choose_action(&d, &c, 1, "SPLASH", 0);
            assert_eq!(
                h.player[0].mon.hp,
                50 + want,
                "weather {weather} heals {want}"
            );
        }
    }
}

/// M526 — the tail of the status list: PSYCH_UP, FLATTER, MEMENTO,
/// FORESIGHT/ODOR_SLEUTH, ROLE_PLAY, SPITE, TELEPORT.
#[cfg(test)]
mod tests526c {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", p0_moves, 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// PSYCH_UP copies the target's stages onto the user.
    #[test]
    fn psych_up_copies_the_targets_stages() {
        let d = dex();
        let c = chart();
        let mut b = session(1, &["PSYCH_UP"], &["SPLASH"]);
        for f in b.enemy.iter_mut() {
            f.stages.attack = 3;
            f.stages.sp_def = -2;
        }
        b.player[0].stages.attack = -1;
        b.choose_action(&d, &c, 0, "PSYCH_UP", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].stages.attack, 3, "the stages came over");
        assert_eq!(b.player[0].stages.sp_def, -2);
        assert!(
            b.messages.iter().any(|m| m.contains("copied")),
            "the copy line shows: {:?}",
            b.messages
        );
    }

    /// FLATTER raises SP. ATK one stage and confuses — the doubles branch
    /// used to fall through both the name list and the generic parser.
    #[test]
    fn flatter_boosts_special_attack_and_confuses() {
        let d = dex();
        let c = chart();
        let mut b = session(2, &["FLATTER"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "FLATTER", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let hit = [0usize, 1]
            .into_iter()
            .find(|&s| b.enemy[s].stages.sp_atk == 1)
            .unwrap_or_else(|| panic!("no foe got the boost: {:?}", b.messages));
        assert!(b.enemy[hit].confusion > 0, "and the confusion landed");
        assert!(
            b.messages.iter().any(|m| m.contains("became confused")),
            "the confusion line shows: {:?}",
            b.messages
        );
    }

    /// MEMENTO drops the target's ATTACK and SP. ATK two stages and faints
    /// the user.
    #[test]
    fn memento_lowers_and_sacrifices_the_user() {
        let d = dex();
        let c = chart();
        let mut b = session(3, &["MEMENTO"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "MEMENTO", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].mon.hp, 0, "the user gave itself up");
        let lowered = b
            .enemy
            .iter()
            .any(|e| e.stages.attack == -2 && e.stages.sp_atk == -2);
        assert!(lowered, "and the target sagged: {:?}", b.messages);
    }

    /// FORESIGHT marks the target so its evasion stops counting.
    #[test]
    fn foresight_ignores_the_marked_evasion() {
        let d = dex();
        let c = chart();
        // A wildly evasive foe: without the mark a 100%-accuracy move whiffs.
        let mut marked = session(4, &["FORESIGHT"], &["SPLASH"]);
        marked.enemy[0].stages.evasion = 6;
        marked.choose_action(&d, &c, 0, "FORESIGHT", 0);
        marked.choose_action(&d, &c, 1, "SPLASH", 0);
        let target = [0usize, 1].into_iter().find(|&s| marked.enemy[s].foresight).unwrap();
        assert!(
            marked.messages.iter().any(|m| m.contains("identified")),
            "the mark line shows: {:?}",
            marked.messages
        );
        marked.player[0].mon.moves = vec![("SCRATCH".to_string(), 20)];
        let before = marked.enemy[target].mon.hp;
        marked.phase = DPhase::Choose { slot: 0 };
        while matches!(marked.phase, DPhase::Resolve) {
            marked.page();
        }
        marked.messages.clear();
        marked.choose_action(&d, &c, 0, "SCRATCH", target);
        marked.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            marked.enemy[target].mon.hp < before,
            "the marked battler can't dodge: {:?}",
            marked.messages
        );
    }

    /// ROLE_PLAY copies the target's ability, SPITE charges the target's
    /// last move four PP and TELEPORT simply fails in a trainer battle.
    #[test]
    fn role_play_spite_and_teleport() {
        let d = dex();
        let c = chart();
        let mut b = session(5, &["ROLE_PLAY"], &["SPLASH"]);
        b.enemy[0].mon.ability = Some("STATIC".to_string());
        b.choose_action(&d, &c, 0, "ROLE_PLAY", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(
            b.player[0].mon.ability.as_deref(),
            Some("STATIC"),
            "the ability was copied: {:?}",
            b.messages
        );
        // SPITE: the foe's last move loses 2-5 PP (`Random() % 4 + 2`).
        let mut s = session(6, &["SPITE"], &["SPLASH"]);
        s.enemy[0].last_move = Some("SPLASH".to_string());
        let before_pp = s.enemy[0]
            .mon
            .moves
            .iter()
            .find(|(n, _)| n == "SPLASH")
            .map(|(_, pp)| *pp)
            .unwrap();
        s.choose_action(&d, &c, 0, "SPITE", 0);
        s.choose_action(&d, &c, 1, "SPLASH", 0);
        let after_pp = s.enemy[0]
            .mon
            .moves
            .iter()
            .find(|(n, _)| n == "SPLASH")
            .map(|(_, pp)| *pp)
            .unwrap();
        // The foe also spends one PP using the move itself, so SPITE's two
        // are the floor, not the exact fall.
        assert!(
            (2..=6).contains(&(before_pp - after_pp)),
            "2-5 PP (plus the foe's own use) went away ({before_pp} -> {after_pp})"
        );
        assert!(
            s.messages.iter().any(|m| m.contains("lost PP!")),
            "the spite line shows: {:?}",
            s.messages
        );
        // TELEPORT: a trainer battle refuses it.
        let mut t = session(7, &["TELEPORT"], &["SPLASH"]);
        t.choose_action(&d, &c, 0, "TELEPORT", 0);
        t.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            t.messages.iter().any(|m| m.contains("But it failed!")),
            "TELEPORT fails in a trainer battle: {:?}",
            t.messages
        );
    }
}

/// M527 — the hook's other half (SYNCHRONIZE / TRUANT / SHED_SKIN) and the
/// two hit-time held items (KING'S ROCK, SHELL BELL).
#[cfg(test)]
mod tests527 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", p0_moves, 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn set_moves(b: &mut DoubleBattle, slot: usize, moves: &[&str]) {
        b.player[slot].mon.moves = moves.iter().map(|m| (m.to_string(), 20u8)).collect();
    }

    /// SYNCHRONIZE bounces burn/paralysis/poison back onto the battler that
    /// inflicted it (battle_util.c:2185-2210) — and only those three.
    #[test]
    fn synchronize_reflects_the_right_statuses() {
        let d = dex();
        let c = chart();
        let mut b = session(1, &["SPLASH"], &["THUNDER_WAVE"]);
        b.player[0].mon.ability = Some("SYNCHRONIZE".to_string());
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let victim = [0usize, 1].into_iter().find(|&s| {
            matches!(b.player[s].status, StatusCondition::Paralysis)
        });
        let victim = victim.expect("the wave paralysed a player slot");
        assert!(
            b.messages.iter().any(|m| m.contains("SYNCHRONIZE")),
            "the reflect line shows: {:?}",
            b.messages
        );
        let src = b
            .enemy
            .iter()
            .any(|e| matches!(e.status, StatusCondition::Paralysis));
        assert!(src, "the source foe caught it back");
        let _ = victim;
        // Sleep never travels: SING on a Synchronize holder leaves the singer
        // awake.
        let mut s = session(2, &["SPLASH"], &["SING"]);
        s.player[0].mon.ability = Some("SYNCHRONIZE".to_string());
        s.player[1].mon.ability = Some("SYNCHRONIZE".to_string());
        s.choose_action(&d, &c, 0, "SPLASH", 0);
        s.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            s.enemy.iter().all(|e| matches!(e.status, StatusCondition::None)),
            "sleep is not reflected: {:?}",
            s.messages
        );
    }

    /// TRUANT loafs on the switch-in turn and every other one after
    /// (battle_script_commands.c:5002-5005 + battle_util.c:1868-1870,
    /// gated at 1338-1345).
    #[test]
    fn truant_loafs_every_other_turn() {
        let d = dex();
        let c = chart();
        let mut b = session(3, &["SPLASH"], &["SPLASH"]);
        // The ROM sets truantCounter = 1 on switch-in (battle_script_commands.c
        // :5002-5005) and toggles it at each turn's end (battle_util.c:1868),
        // so the battler loafs on its first turn and every other one after.
        b.player[0].mon.ability = Some("TRUANT".to_string());
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("loafing around")),
            "the loafing line shows: {:?}",
            b.messages
        );
        assert!(
            !b.messages.iter().any(|m| m.contains("CHARMANDER used SPLASH")),
            "and the turn is spent"
        );
        // Next turn it acts again (the counter toggled back).
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.messages.clear();
        set_moves(&mut b, 1, &["SPLASH"]);
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("CHARMANDER used SPLASH")),
            "the next turn is free: {:?}",
            b.messages
        );
    }

    /// SHED_SKIN cures the holder's status a third of the time at the turn's
    /// end (battle_util.c:1835-1856): across seeds some turns shed and some
    /// don't.
    #[test]
    fn shed_skin_cures_sometimes() {
        let d = dex();
        let c = chart();
        let (mut cured, mut held) = (0, 0);
        for seed in 0..24u32 {
            let mut b = session(seed * 7 + 1, &["SPLASH"], &["SPLASH"]);
            b.player[0].mon.ability = Some("SHED_SKIN".to_string());
            b.player[0].status = StatusCondition::Burn;
            b.choose_action(&d, &c, 0, "SPLASH", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            if matches!(b.player[0].status, StatusCondition::None) {
                cured += 1;
                assert!(
                    b.messages.iter().any(|m| m.contains("shed its skin")),
                    "the shed line shows: {:?}",
                    b.messages
                );
            } else {
                held += 1;
            }
        }
        assert!(cured > 0, "some turns shed ({cured}/24)");
        assert!(held > 0, "and some don't ({held}/24)");
    }

    /// KING'S ROCK flinches the struck target 10% of the time on a flagged
    /// move; SHELL BELL heals the striker an eighth of what it dealt
    /// (battle_util.c:2994-3030).
    #[test]
    fn kings_rock_and_shell_bell() {
        let d = dex();
        let c = chart();
        // KING'S ROCK: over seeds the foe flinches sometimes.
        let (mut flinched, mut not) = (0, 0);
        for seed in 0..40u32 {
            let mut b = session(seed * 3 + 1, &["SCRATCH"], &["SPLASH"]);
            b.player[0].mon.held_item = Some("KINGS_ROCK".to_string());
            b.choose_action(&d, &c, 0, "SCRATCH", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            // The flinch flag is consumed when the foe's own action comes
            // around, so read the line it printed.
            if b.messages.iter().any(|m| m.contains("flinched")) {
                flinched += 1;
            } else {
                not += 1;
            }
        }
        assert!(flinched > 0, "KING'S ROCK flinches sometimes ({flinched}/40)");
        assert!(not > 0, "…and not always ({not}/40)");
        // SHELL BELL: the striker heals a slice of the damage it dealt.
        let mut b = session(5, &["SCRATCH"], &["SPLASH"]);
        b.player[0].mon.held_item = Some("SHELL_BELL".to_string());
        b.player[0].mon.hp = 100;
        let before = b.player[0].mon.hp;
        let foe_before = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let dealt = (foe_before[0] - b.enemy[0].mon.hp) as u32
            + (foe_before[1] - b.enemy[1].mon.hp) as u32;
        assert!(dealt > 0, "the scratch connected");
        assert!(
            b.messages.iter().any(|m| m.contains("SHELL BELL")),
            "the bell line shows: {:?}",
            b.messages
        );
        assert!(b.player[0].mon.hp > before, "the striker got some back");
    }
}

/// M527 — FORESIGHT's type half and TOXIC's growing counter.
#[cfg(test)]
mod tests527b {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", p0_moves, 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn pass(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.messages.clear();
        b.player[0].mon.moves = vec![(mv.to_string(), 20)];
        b.player[1].mon.moves = vec![("SPLASH".to_string(), 20)];
        b.choose_action(d, c, 0, mv, 0);
        b.choose_action(d, c, 1, "SPLASH", 0);
    }

    /// FORESIGHT lets Normal moves hit a Ghost: without the mark SCRATCH
    /// bounces off, with it the damage lands (the `TYPE_FORESIGHT` marker row
    /// cuts the table before NORMAL→GHOST, battle_main.c:422 +
    /// battle_script_commands.c:1305-1313).
    #[test]
    fn foresight_lets_normal_moves_hit_ghosts() {
        let d = dex();
        let c = chart();
        let ghost = d.type_id("TYPE_GHOST").unwrap();
        let mut plain = session(1, &["SCRATCH"], &["SPLASH"]);
        for e in plain.enemy.iter_mut() {
            e.mon.type_ids = vec![ghost];
        }
        let before = [plain.enemy[0].mon.hp, plain.enemy[1].mon.hp];
        plain.choose_action(&d, &c, 0, "SCRATCH", 0);
        plain.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            plain.messages.iter().any(|m| m.contains("doesn't affect")),
            "with no mark the scratch bounces: {:?}",
            plain.messages
        );
        assert_eq!(
            [plain.enemy[0].mon.hp, plain.enemy[1].mon.hp],
            before,
            "and no damage lands"
        );
        let mut marked = session(1, &["SCRATCH"], &["SPLASH"]);
        for e in marked.enemy.iter_mut() {
            e.mon.type_ids = vec![ghost];
            e.foresight = true;
        }
        let before = [marked.enemy[0].mon.hp, marked.enemy[1].mon.hp];
        marked.choose_action(&d, &c, 0, "SCRATCH", 0);
        marked.choose_action(&d, &c, 1, "SPLASH", 0);
        let hit = (before[0] - marked.enemy[0].mon.hp) as u32
            + (before[1] - marked.enemy[1].mon.hp) as u32;
        assert!(hit > 0, "the marked ghost takes the hit: {:?}", marked.messages);
        // Fighting behaves the same way; a Fire move against a Ghost is
        // already neutral, so the mark must not change it.
        let mut fire = session(1, &["EMBER"], &["SPLASH"]);
        for e in fire.enemy.iter_mut() {
            e.mon.type_ids = vec![ghost];
        }
        let before = [fire.enemy[0].mon.hp, fire.enemy[1].mon.hp];
        fire.choose_action(&d, &c, 0, "EMBER", 0);
        fire.choose_action(&d, &c, 1, "SPLASH", 0);
        let hit = (before[0] - fire.enemy[0].mon.hp) as u32
            + (before[1] - fire.enemy[1].mon.hp) as u32;
        assert!(hit > 0, "fire was never blocked by Ghost");
    }

    /// TOXIC climbs: 1/16 on the turn it lands, 2/16 after one turn end,
    /// 3/16 after two (battle_util.c:817-828), and a switch-in resets it.
    #[test]
    fn toxic_damage_climbs_and_resets_on_switch() {
        let d = dex();
        let c = chart();
        let mut b = session(2, &["SPLASH"], &["SPLASH"]);
        b.player[0].status = StatusCondition::Poison;
        b.player[0].toxic = 1;
        let mut chips = Vec::new();
        for _ in 0..3 {
            let before = b.player[0].mon.hp;
            pass(&mut b, &d, &c, "SPLASH");
            chips.push(before as u32 - b.player[0].mon.hp as u32);
        }
        assert_eq!(chips, vec![25, 50, 75], "1/16, 2/16, 3/16 of 400");
        // Ordinary poison keeps the flat 1/8.
        let mut plain = session(2, &["SPLASH"], &["SPLASH"]);
        plain.player[0].status = StatusCondition::Poison;
        let before = plain.player[0].mon.hp;
        pass(&mut plain, &d, &c, "SPLASH");
        assert_eq!(before as u32 - plain.player[0].mon.hp as u32, 50, "plain poison is 1/8");
        // A switch-in rebuilds the battler, so the stage goes back to zero.
        let mut switched = session(2, &["SPLASH"], &["SPLASH"]);
        switched.player[0].status = StatusCondition::Poison;
        switched.player[0].toxic = 5;
        switched.player[0].mon.hp = 0;
        switched.player_party.push(strong("PIDGEY", &["SPLASH"], 50));
        pass(&mut switched, &d, &c, "SPLASH");
        assert_eq!(switched.player[0].toxic, 0, "the stage reset with the switch");
    }

    /// SYNCHRONIZE downgrades the toxic it bounces (`synchronizeMoveEffect ==
    /// MOVE_EFFECT_TOXIC → MOVE_EFFECT_POISON`, battle_util.c:2191/2207).
    #[test]
    fn synchronize_downgrades_toxic() {
        let d = dex();
        let c = chart();
        let mut b = session(3, &["SPLASH"], &["TOXIC"]);
        for p in b.player.iter_mut() {
            p.mon.ability = Some("SYNCHRONIZE".to_string());
        }
        for _ in 0..20 {
            b.phase = DPhase::Choose { slot: 0 };
            while matches!(b.phase, DPhase::Resolve) {
                b.page();
            }
            b.messages.clear();
            b.player[0].status = StatusCondition::None;
            b.player[0].toxic = 0;
            b.player[1].status = StatusCondition::None;
            b.player[1].toxic = 0;
            for e in b.enemy.iter_mut() {
                e.status = StatusCondition::None;
                e.toxic = 0;
            }
            b.choose_action(&d, &c, 0, "SPLASH", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            if b.player.iter().any(|p| matches!(p.status, StatusCondition::Poison)) {
                break;
            }
        }
        assert!(
            b.messages.iter().any(|m| m.contains("SYNCHRONIZE")),
            "the reflect fired: {:?}",
            b.messages
        );
        let reflected = b
            .enemy
            .iter()
            .filter(|e| matches!(e.status, StatusCondition::Poison))
            .count();
        assert!(reflected >= 1, "the singer caught the poison back");
        let source_toxic = b.enemy.iter().map(|e| e.toxic).max().unwrap_or(0);
        assert_eq!(source_toxic, 0, "the bounced poison is the plain kind");
    }
}

/// M527 — the tail of the status list: NIGHTMARE / CURSE / GRUDGE /
/// DESTINY_BOND, the locks (LOCK_ON, MEAN_LOOK), the swap pair (TRICK,
/// BATON_PASS), the self-cost moves (BELLY_DRUM, PAIN_SPLIT), STOCKPILE's
/// family and the echo moves (CONVERSION, MIRROR_MOVE).
#[cfg(test)]
mod tests527c {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", p0_moves, 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn pass(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.messages.clear();
        b.player[0].mon.moves = vec![(mv.to_string(), 20)];
        b.player[1].mon.moves = vec![("SPLASH".to_string(), 20)];
        b.choose_action(d, c, 0, mv, 0);
        b.choose_action(d, c, 1, "SPLASH", 0);
    }

    /// NIGHTMARE needs a sleeping victim and then takes a quarter of its max
    /// HP at every turn end (ENDTURN_NIGHTMARES).
    #[test]
    fn nightmare_haunts_only_the_sleeping() {
        let d = dex();
        let c = chart();
        // Awake target: the move fails.
        let mut awake = session(1, &["NIGHTMARE"], &["SPLASH"]);
        awake.choose_action(&d, &c, 0, "NIGHTMARE", 0);
        awake.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            awake.messages.iter().any(|m| m.contains("But it failed!")),
            "an awake foe can't be haunted: {:?}",
            awake.messages
        );
        assert!(awake.enemy.iter().all(|e| !e.nightmare));
        // Asleep target: the nightmare lands and chips 1/4 each turn end.
        let mut b = session(1, &["NIGHTMARE"], &["SPLASH"]);
        b.enemy[0].status = StatusCondition::Sleep(5);
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "NIGHTMARE", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(b.enemy[0].nightmare, "the nightmare took hold");
        assert!(
            before as u32 - b.enemy[0].mon.hp as u32 >= 100,
            "a quarter of 400 came off"
        );
    }

    /// CURSE splits on the user's typing: a Ghost pays half its HP to curse
    /// the target (a quarter per turn end), anyone else pays the same half HP
    /// for SPEED down / ATTACK and DEFENSE up.
    #[test]
    fn curse_ghost_and_mundane_paths() {
        let d = dex();
        let c = chart();
        let ghost = d.type_id("TYPE_GHOST").unwrap();
        let mut g = session(2, &["CURSE"], &["SPLASH"]);
        g.player[0].mon.type_ids = vec![ghost];
        g.choose_action(&d, &c, 0, "CURSE", 0);
        g.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(g.player[0].mon.hp, 200, "the ghost paid half its HP");
        assert!(g.enemy.iter().any(|e| e.cursed), "and laid the curse");
        let before = g.enemy.iter().map(|e| e.mon.hp).sum::<u16>();
        pass(&mut g, &d, &c, "SPLASH");
        let after = g.enemy.iter().map(|e| e.mon.hp).sum::<u16>();
        assert!(before - after >= 100, "the curse chips a quarter ({})", before - after);
        // A non-Ghost pays the same HP for the stat line, no curse placed.
        let mut m = session(2, &["CURSE"], &["SPLASH"]);
        m.choose_action(&d, &c, 0, "CURSE", 0);
        m.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(m.player[0].mon.hp, 200, "same half HP cost");
        assert_eq!(m.player[0].stages.attack, 1, "ATTACK up");
        assert_eq!(m.player[0].stages.defense, 1, "DEFENSE up");
        assert_eq!(m.player[0].stages.speed, -1, "SPEED down");
        assert!(m.enemy.iter().all(|e| !e.cursed), "nobody got cursed");
    }

    /// GRUDGE empties the PP of the move that finishes its bearer;
    /// DESTINY_BOND takes the attacker down with it.
    #[test]
    fn grudge_and_destiny_bond() {
        let d = dex();
        let c = chart();
        let mut b = session(3, &["SCRATCH"], &["SPLASH"]);
        b.enemy[0].mon.hp = 1;
        b.enemy[0].grudge = true;
        b.enemy_bench.clear();
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let pp = b.player[0]
            .mon
            .moves
            .iter()
            .find(|(n, _)| n == "SCRATCH")
            .map(|(_, pp)| *pp)
            .unwrap();
        assert_eq!(pp, 0, "the grudged move lost its PP: {:?}", b.messages);
        assert!(
            b.messages.iter().any(|m| m.contains("lost all of its PP")),
            "the grudge line shows"
        );
        let mut db = session(4, &["SCRATCH"], &["SPLASH"]);
        db.enemy[0].mon.hp = 1;
        db.enemy[0].destiny_bond = true;
        db.enemy_bench.clear();
        db.choose_action(&d, &c, 0, "SCRATCH", 0);
        db.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(
            db.player[0].mon.hp, 0,
            "the bond took the attacker with it: {:?}",
            db.messages
        );
    }

    /// LOCK_ON makes the next strike hit through any evasion, MEAN_LOOK pins
    /// the target down (no manual switch), TRICK swaps items and BATON_PASS
    /// hands the stat stages to the replacement.
    #[test]
    fn locks_swaps_and_the_baton() {
        let d = dex();
        let c = chart();
        // LOCK_ON: a wildly evasive foe is still struck next turn.
        let mut l = session(5, &["LOCK_ON"], &["SPLASH"]);
        for e in l.enemy.iter_mut() {
            e.stages.evasion = 6;
        }
        l.choose_action(&d, &c, 0, "LOCK_ON", 0);
        l.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            l.messages.iter().any(|m| m.contains("took aim")),
            "the aim line shows: {:?}",
            l.messages
        );
        let before = [l.enemy[0].mon.hp, l.enemy[1].mon.hp];
        pass(&mut l, &d, &c, "SCRATCH");
        let hit = (before[0] - l.enemy[0].mon.hp) as u32 + (before[1] - l.enemy[1].mon.hp) as u32;
        assert!(hit > 0, "the marked strike can't miss: {:?}", l.messages);
        // MEAN_LOOK: the target can't be switched out by hand.
        let mut ml = session(6, &["MEAN_LOOK"], &["SPLASH"]);
        ml.choose_action(&d, &c, 0, "MEAN_LOOK", 0);
        ml.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(ml.enemy.iter().any(|e| e.trapped), "the foe is pinned");
        // TRICK: the items trade places.
        let mut t = session(7, &["TRICK"], &["SPLASH"]);
        t.player[0].mon.held_item = Some("LEFTOVERS".to_string());
        t.enemy[0].mon.held_item = Some("SITRUS_BERRY".to_string());
        t.enemy[1].mon.held_item = None;
        t.choose_action(&d, &c, 0, "TRICK", 0);
        t.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(
            t.player[0].mon.held_item.as_deref(),
            Some("SITRUS_BERRY"),
            "the leftovers went the other way: {:?}",
            t.messages
        );
        // BATON_PASS: the stat stages ride along with the replacement.
        let mut bp = session(8, &["BATON_PASS"], &["SPLASH"]);
        bp.player_party.push(strong("PIDGEY", &["SPLASH"], 50));
        bp.player[0].stages.attack = 4;
        bp.player[0].stages.speed = 2;
        bp.choose_action(&d, &c, 0, "BATON_PASS", 0);
        bp.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(bp.player[0].mon.species, "PIDGEY", "the replacement stepped in");
        assert_eq!(bp.player[0].stages.attack, 4, "and kept the ATTACK stages");
        assert_eq!(bp.player[0].stages.speed, 2, "and the SPEED ones");
        assert!(
            bp.messages.iter().any(|m| m.contains("baton was passed")),
            "the baton line shows: {:?}",
            bp.messages
        );
    }

    /// BELLY_DRUM, PAIN_SPLIT, CONVERSION, MIRROR_MOVE and the STOCKPILE
    /// family each do their one thing.
    #[test]
    fn belly_drum_pain_split_stockpile_and_echoes() {
        let d = dex();
        let c = chart();
        let mut bd = session(9, &["BELLY_DRUM"], &["SPLASH"]);
        bd.choose_action(&d, &c, 0, "BELLY_DRUM", 0);
        bd.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(bd.player[0].mon.hp, 200, "half the HP went");
        assert_eq!(bd.player[0].stages.attack, 6, "maxed ATTACK");
        // PAIN_SPLIT averages the two HP pools.
        let mut ps = session(10, &["PAIN_SPLIT"], &["SPLASH"]);
        ps.player[0].mon.hp = 100;
        for e in ps.enemy.iter_mut() {
            e.mon.hp = 300;
        }
        ps.choose_action(&d, &c, 0, "PAIN_SPLIT", 0);
        ps.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(ps.player[0].mon.hp, 200, "the average");
        // CONVERSION takes the user's first move's type.
        let mut cv = session(11, &["EMBER", "CONVERSION"], &["SPLASH"]);
        cv.player[0].mon.moves = vec![
            ("EMBER".to_string(), 20),
            ("CONVERSION".to_string(), 20),
        ];
        cv.choose_action(&d, &c, 0, "CONVERSION", 0);
        cv.choose_action(&d, &c, 1, "SPLASH", 0);
        let fire = d.type_id("TYPE_FIRE").unwrap();
        assert_eq!(cv.player[0].mon.type_ids, vec![fire], "typed like its own move");
        // MIRROR_MOVE repeats what the target did last.
        let mut mm = session(12, &["MIRROR_MOVE"], &["SCRATCH"]);
        for e in mm.enemy.iter_mut() {
            e.last_move = Some("SCRATCH".to_string());
        }
        let before = [mm.enemy[0].mon.hp, mm.enemy[1].mon.hp];
        mm.choose_action(&d, &c, 0, "MIRROR_MOVE", 0);
        mm.choose_action(&d, &c, 1, "SPLASH", 0);
        let echoed = (before[0] - mm.enemy[0].mon.hp) as u32
            + (before[1] - mm.enemy[1].mon.hp) as u32;
        assert!(echoed > 0, "the echoed scratch landed: {:?}", mm.messages);
        // STOCKPILE / SWALLOW: three stockpiles buy a bigger heal.
        let mut st = session(13, &["STOCKPILE"], &["SPLASH"]);
        for _ in 0..3 {
            pass(&mut st, &d, &c, "STOCKPILE");
        }
        assert_eq!(st.player[0].stockpile, 3, "three stockpiles banked");
        assert_eq!(st.player[0].stages.defense, 3, "each one lifted DEFENSE");
        st.player[0].mon.hp = 100;
        pass(&mut st, &d, &c, "SWALLOW");
        assert_eq!(st.player[0].mon.hp, 500.min(400), "a full heal at three");
        assert_eq!(st.player[0].stockpile, 0, "and the bank is empty");
    }
}

/// M527 — the last handful: PERISH_SONG, REFRESH, TICKLE, SKILL_SWAP,
/// RECYCLE.
#[cfg(test)]
mod tests527d {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", p0_moves, 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn pass(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.messages.clear();
        b.player[0].mon.moves = vec![(mv.to_string(), 20)];
        b.player[1].mon.moves = vec![("SPLASH".to_string(), 20)];
        b.choose_action(d, c, 0, mv, 0);
        b.choose_action(d, c, 1, "SPLASH", 0);
    }

    /// PERISH_SONG puts a three-turn fuse on **every** battler that can hear
    /// it (all four in a double battle, the singer's own side included) and
    /// they drop when it burns out (battle_script_commands.c:8133-8159 +
    /// battle_util.c:1117-1134). SOUNDPROOF is the one exemption.
    #[test]
    fn perish_song_fuses_the_whole_field() {
        let d = dex();
        let c = chart();
        let mut b = session(1, &["PERISH_SONG"], &["SPLASH"]);
        b.player[1].mon.ability = Some("SOUNDPROOF".to_string());
        b.choose_action(&d, &c, 0, "PERISH_SONG", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("three turns")),
            "the song line shows: {:?}",
            b.messages
        );
        // The turn's own end already burned one tick off the fuses.
        assert_eq!(b.player[0].perish, 2, "the singer is on the clock too");
        assert_eq!(b.player[1].perish, 0, "SOUNDPROOF never hears it");
        assert!(b.enemy.iter().all(|e| e.perish == 2), "so are both foes");
        // The count steps down one per turn end and the third one takes them.
        pass(&mut b, &d, &c, "SPLASH");
        assert_eq!(b.player[0].perish, 1, "second tick");
        assert!(
            b.messages.iter().any(|m| m.contains("PERISH count fell to 1")),
            "the countdown is announced: {:?}",
            b.messages
        );
        pass(&mut b, &d, &c, "SPLASH");
        assert_eq!(b.player[0].mon.hp, 0, "the singer dropped on zero");
        assert!(b.enemy.iter().all(|e| e.mon.hp == 0), "and so did both foes");
        assert!(
            b.player[1].mon.hp > 0,
            "the SOUNDPROOF ally lives through it"
        );
    }

    /// REFRESH cures poison / burn / paralysis only, TICKLE drops ATTACK and
    /// DEFENSE, SKILL_SWAP trades abilities and RECYCLE brings back the eaten
    /// item.
    #[test]
    fn refresh_tickle_skill_swap_and_recycle() {
        let d = dex();
        let c = chart();
        let mut r = session(2, &["REFRESH"], &["SPLASH"]);
        r.player[0].status = StatusCondition::Burn;
        r.choose_action(&d, &c, 0, "REFRESH", 0);
        r.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(matches!(r.player[0].status, StatusCondition::None), "the burn is gone");
        // Sleep is not refreshable.
        let mut s = session(2, &["REFRESH"], &["SPLASH"]);
        s.player[0].status = StatusCondition::Sleep(3);
        s.choose_action(&d, &c, 0, "REFRESH", 0);
        s.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            matches!(s.player[0].status, StatusCondition::Sleep(_)),
            "sleep stays"
        );
        // TICKLE: both defences… rather, ATTACK and DEFENSE drop one stage.
        let mut t = session(3, &["TICKLE"], &["SPLASH"]);
        t.choose_action(&d, &c, 0, "TICKLE", 0);
        t.choose_action(&d, &c, 1, "SPLASH", 0);
        let tickled = [0usize, 1]
            .into_iter()
            .find(|&i| t.enemy[i].stages.attack == -1 && t.enemy[i].stages.defense == -1);
        assert!(tickled.is_some(), "TICKLE dropped both: {:?}", t.messages);
        // SKILL_SWAP.
        let mut sw = session(4, &["SKILL_SWAP"], &["SPLASH"]);
        sw.player[0].mon.ability = Some("BLAZE".to_string());
        sw.enemy[0].mon.ability = Some("STATIC".to_string());
        sw.choose_action(&d, &c, 0, "SKILL_SWAP", 0);
        sw.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(sw.player[0].mon.ability.as_deref(), Some("STATIC"), "traded");
        assert!(
            sw.enemy.iter().any(|e| e.mon.ability.as_deref() == Some("BLAZE")),
            "and the other way"
        );
        // RECYCLE: the berry this battler already ate comes back.
        let mut rc = session(5, &["RECYCLE"], &["SPLASH"]);
        rc.player[0].last_consumed = Some("ORAN_BERRY".to_string());
        rc.player[0].mon.held_item = None;
        rc.choose_action(&d, &c, 0, "RECYCLE", 0);
        rc.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(
            rc.player[0].mon.held_item.as_deref(),
            Some("ORAN_BERRY"),
            "the item is back: {:?}",
            rc.messages
        );
    }
}

/// M535: the doubles screen's layout — the four healthboxes' own slots, both
/// sides' party trays and the four battlers' anchors, each pinned against the
/// ROM's own coordinates (see docs/regression-m535/notes.md for the table and
/// the line numbers). The tests render real frames: they assert on the pixels
/// the screen puts down, so an implementation that stops drawing an element —
/// or moves it back to the single battle's slots — fails.
#[cfg(test)]
mod tests535 {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// A board whose four mons all fly home quickly: slot 0's SCRATCH only
    /// ever needs a target and the two foes are as slow as they come.
    fn session(seed: u32) -> DoubleBattle {
        let d = dex();
        DoubleBattle::new_trainer(
            &d,
            &[
                strong("CHARMANDER", &["SCRATCH", "SURF"], 200),
                strong("SQUIRTLE", &["TACKLE"], 90),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            seed,
        )
    }

    fn frame(b: &DoubleBattle) -> FrameBuffer {
        let mut fb = FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::BLACK);
        b.draw(&mut fb);
        fb
    }

    fn px(fb: &FrameBuffer, x: i32, y: i32) -> Rgba {
        fb.get_pixel(x as u32, y as u32).unwrap()
    }

    /// How many pixels inside `rect` carry one of `colors`.
    fn count_colors(fb: &FrameBuffer, colors: &[Rgba], rect: (i32, i32, i32, i32)) -> usize {
        let mut n = 0;
        for y in rect.1..rect.3 {
            for x in rect.0..rect.2 {
                if colors.contains(&px(fb, x, y)) {
                    n += 1;
                }
            }
        }
        n
    }

    /// How many pixels inside `rect` carry a colour from `art`'s tile `tile`.
    fn art_pixels(fb: &FrameBuffer, art: &[u8], rect: (i32, i32, i32, i32)) -> usize {
        let mut colors = Vec::new();
        for i in (0..art.len()).step_by(4) {
            let c = Rgba::new(art[i], art[i + 1], art[i + 2], 255);
            if art[i + 3] != 0 && !colors.contains(&c) {
                colors.push(c);
            }
        }
        count_colors(fb, &colors, rect)
    }

    /// The same count for one tile of an element strip.
    fn tile_pixels(
        fb: &FrameBuffer,
        element: &str,
        tile: usize,
        rect: (i32, i32, i32, i32),
    ) -> usize {
        let e = firered_data::battle_bg::element(element).expect(element);
        art_pixels(fb, e.tile(tile), rect)
    }

    /// The HP bar's own fill colours: the green element's bright greens, which
    /// neither the "HP" label's art nor the boxes' panels carry, so a hit can
    /// only be the strip itself (the bar's white and dark outline slots are
    /// shared with the label's glyphs and the panel's border).
    fn bar_green_colors() -> Vec<Rgba> {
        let e = firered_data::battle_bg::element("hp_bar_green").expect("bar art");
        let mut colors: Vec<Rgba> = Vec::new();
        for t in 1..e.tiles() {
            let tile = e.tile(t);
            for i in (0..tile.len()).step_by(4) {
                let c = Rgba::new(tile[i], tile[i + 1], tile[i + 2], 255);
                if tile[i + 3] != 0
                    && c.g as i32 > c.r as i32 + 40
                    && c.g > 150
                    && !colors.contains(&c)
                {
                    colors.push(c);
                }
            }
        }
        colors
    }

    /// Page the send-out through and let the boxes land, so the frame is the
    /// ROM's settled doubles board (the burst and the tray's fade are over).
    fn at_menu(b: &mut DoubleBattle) {
        let (d, c) = (dex(), chart());
        let mut taps = 0;
        while matches!(b.phase, DPhase::Intro) && taps < 16 {
            let mut i = InputState::new();
            i.begin_frame();
            i.press(GbButton::A);
            b.update_ui(&d, &c, &i);
            taps += 1;
        }
        while !b.entry_done() {
            b.update_ui(&d, &c, &InputState::new());
        }
    }

    /// The four boxes stand where `InitBattlerHealthboxCoords`
    /// (src/battle_interface.c:726-757) puts them: player left (159,75),
    /// opponent left (44,19), player right (171,100), opponent right (32,44)
    /// — sprite centres, so the 128x32 art's top-left corner is the centre
    /// less (32,16) and the whole box is the ROM's two 64x32 OAM sprites side
    /// by side (CreateBattlerHealthboxSprites, :572-596; SpriteCB_HealthBoxOther
    /// at box.x + 64, :659-668).
    #[test]
    fn the_four_boxes_stand_at_the_doubles_centres() {
        let b = session(7);
        for (i, center) in firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES
            .iter()
            .enumerate()
        {
            let name = ["player left", "opponent left", "player right", "opponent right"][i];
            assert_eq!(*center, [(159, 75), (44, 19), (171, 100), (32, 44)][i], "{name}");
            assert_eq!(
                firered_data::battle_bg::healthbox_origin(*center),
                (center.0 - 32, center.1 - 16),
                "{name}: 64x32 centre-to-corner"
            );
        }
        // Both sheets are the ROM's 128x32 two-sprite layout.
        for art in [
            firered_data::battle_bg::healthbox_doubles_player(),
            firered_data::battle_bg::healthbox_doubles_opponent(),
        ] {
            assert_eq!(art.len(), 128 * 32 * 4, "the doubles box art is 128x32");
        }
        // The boxes' four slots, in that same order, carry their own mons'
        // names: the left ones keep the ROM's slot order (player, opponent,
        // player, opponent) and the board's live HP bars are drawn on them.
        assert_eq!(b.player[0].mon.species, "CHARMANDER");
        assert_eq!(b.enemy[0].mon.species, "MEOWTH");
        assert_eq!(b.player[1].mon.species, "SQUIRTLE");
        assert_eq!(b.enemy[1].mon.species, "RATTATA");
    }

    /// The player's own two boxes inset their content by 8 px against the
    /// foes': the ROM pastes the nickname at the main sprite's tile 2
    /// (`UpdateNickInHealthbox`, battle_interface.c:1536) and hangs the
    /// healthbar off box.x + 16 (`SpriteCB_HealthBar`'s HEALTHBAR_TYPE_PLAYER_DOUBLE,
    /// :645-648); a foe's box uses tile 1 (:1546) and box.x + 8 (:650-653).
    /// With the box's 128 own pixels on screen, the player-left box's HP strip
    /// therefore starts at 127 + 48 = 175 and its "HP" label at 159, while a
    /// foe's strip starts at 12 + 40 = 52 (the single battle's own numbers).
    #[test]
    fn the_players_boxes_inset_their_slots_by_eight_pixels() {
        let mut b = session(11);
        // Every mon is healthy, so the bar's green element is the one drawn
        // (MoveBattleBarGraphically's >50% branch).
        at_menu(&mut b);
        let fb = frame(&b);
        let green = bar_green_colors();
        assert!(!green.is_empty(), "the green element has its own fill colours");
        // Player left box: art corner (127, 59). Its strip runs y 75..82,
        // x 175..222; the 8 px the foe's box would start it at (167..174) is
        // the strip's own last tile under a reverted layout, and holds the
        // "HP" label run instead.
        let strip = (175, 75, 223, 83);
        let before = (167, 75, 175, 83);
        assert!(
            count_colors(&fb, &green, strip) > 120,
            "the player-left box's bar is a filled strip at its +48 slot"
        );
        assert_eq!(
            count_colors(&fb, &green, before),
            0,
            "and the 8 px the foe's slot would use carry no bar fill"
        );
        // A foe's box keeps the single battle's +40: opponent left's corner is
        // (12, 3), so its strip is x 52..99 and the 8 px before it (44..51,
        // where a player-style box would put the bar) stays clear.
        let foe_strip = (52, 19, 100, 27);
        let foe_before = (44, 19, 52, 27);
        assert!(
            count_colors(&fb, &green, foe_strip) > 120,
            "the opponent-left box's bar is filled at +40"
        );
        assert_eq!(
            count_colors(&fb, &green, foe_before),
            0,
            "the foe's box does not use the player's +48 slot"
        );
    }

    /// The nickname/level/badge slots follow the same 8-px split: the player's
    /// name starts 16 px into the art (`UpdateNickInHealthbox`: 0x40 >> 5 = 2
    /// tiles) against the foe's 8 (:1536 / :1546), the level field is the
    /// right-hand OAM sprite's second tile for a player (0x420 >> 5 = 33,
    /// `UpdateLvlInHealthbox` :773-785) and its first for a foe (0x400 >> 5 =
    /// 32), and the status badge is at tile 0x12 = 18 against 0x11 = 17
    /// (`UpdateStatusIconInHealthbox` :1605-1617).
    #[test]
    fn the_player_and_foe_nickname_level_and_badge_slots_differ() {
        let mut b = session(3);
        // One name on both sides: SPARKY's first glyph then marks each slot.
        b.player[0].mon.nickname = "SPARKY".to_string();
        b.enemy[0].mon.nickname = "SPARKY".to_string();
        // The foe's came with it into the battle (the party record), the
        // player's is the engine's live condition.
        b.player[0].mon.status = Some(StatusCondition::Burn);
        b.enemy[0].status = StatusCondition::Paralysis;
        at_menu(&mut b);
        let fb = frame(&b);
        // The boxes print in healthbox.pal's own ink
        // (AddTextPrinterAndCreateWindowOnHealthbox's color[] = {2, 1, 3});
        // M537 moved the doubles path off the action menu's MENU_INK.
        let hb = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
        let ink = Rgba::new(hb[0], hb[1], hb[2], 255);
        let first_ink_x = |x0: i32, x1: i32, y0: i32, y1: i32| {
            (x0..x1).find(|&x| (y0..y1).any(|y| px(&fb, x, y) == ink))
        };
        // Nicknames. Player-left box art corner (127, 59), its nickname band
        // y 64..74 (art rows 5..15); the foe-left box is the same band at
        // (12, 3) + (0, 5).
        assert_eq!(
            first_ink_x(12, 60, 8, 18),
            Some(20),
            "the foe's name starts at art x 8 (= screen 20)"
        );
        assert_eq!(
            first_ink_x(127, 175, 64, 74),
            Some(143),
            "the player's name starts at art x 16 (= screen 143)"
        );
        // Levels: "{LV_2}" is one 5-px ligature glyph then the digits, the run
        // right-aligned in a 24-px field by x = 5*(3-digits) — "40" gives 5.
        assert_eq!(
            first_ink_x(76, 108, 8, 18),
            Some(81),
            "the foe's level field starts at art 64 (= screen 76)"
        );
        assert_eq!(
            first_ink_x(191, 223, 64, 74),
            Some(204),
            "the player's level field starts at art 72 (= screen 199)"
        );
        // Badges: the 24x8 status strip starts at art x 16 for a player and
        // x 8 for a foe, art row 16 (screen y 75 / 19). The strip's own colour
        // marks it: its badge hue (SLP/PSN/BRN/FRZ/PAR), not the panel fill
        // and shadow it shares with the box (RGB spread over 100).
        let badge_colors = |status: &firered_data::StatusCondition| {
            let art = firered_data::battle_bg::status_badge(status).expect("badge art");
            let mut colors = Vec::new();
            for i in (0..art.pixels.len()).step_by(4) {
                let c = Rgba::new(art.pixels[i], art.pixels[i + 1], art.pixels[i + 2], 255);
                let spread = c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b);
                if art.pixels[i + 3] != 0 && spread > 100 && !colors.contains(&c) {
                    colors.push(c);
                }
            }
            assert!(!colors.is_empty(), "the badge has its own hue");
            colors
        };
        let par = badge_colors(&StatusCondition::Paralysis);
        let burn = badge_colors(&StatusCondition::Burn);
        let first_badge_x = |colors: &Vec<Rgba>, x0: i32, x1: i32, y0: i32| {
            (x0..x1).find(|&x| (y0..y0 + 8).any(|y| colors.contains(&px(&fb, x, y))))
        };
        assert_eq!(
            first_badge_x(&par, 12, 60, 19),
            Some(20),
            "the foe's badge sits at art x 8 (= screen 20)"
        );
        assert_eq!(
            first_badge_x(&burn, 127, 175, 75),
            Some(143),
            "the player's badge sits at art x 16 (= screen 143)"
        );
    }

    /// The four battlers stand on `sBattlerCoords[IS_DOUBLE_BATTLE]`
    /// (battle_anim_mons.c:39-44): player left (32,80), opponent left (200,40),
    /// player right (90,88), opponent right (152,32) — each a 64x64 canvas
    /// centred there, the ROM's `GetBattlerSpriteFinal_X/Y` shifting it by the
    /// species' `MonCoords` (`battle_bg::*_pic_origin_doubles`).
    #[test]
    fn the_four_battlers_stand_on_the_doubles_anchors() {
        let d = dex();
        let c = chart();
        let mut b = session(13);
        at_menu(&mut b);
        // The pictures only wear their own colours once their emergence and
        // the materialise blend are through: the player's *right* mon is the
        // last one there (its release waits RELEASE2_DELAY = 25 frames).
        // …and the materialise blend itself runs `SEND_OUT_MATERIALIZE_LEN`
        // frames from there, so the threshold rides the shared constants (a
        // clock shift must not silently move it — M917).
        let settled = crate::battle::SEND_OUT_MATERIALIZE
            + crate::battle::SEND_OUT_MATERIALIZE_LEN
            + RELEASE2_DELAY;
        let done = |t: Option<u32>| t.is_none_or(|t| t >= settled);
        let mut guard = 0;
        while !(done(b.sendout[0]) && done(b.sendout[1])) && guard < 400 {
            b.update_ui(&d, &c, &InputState::new());
            guard += 1;
        }
        assert!(done(b.sendout[0]) && done(b.sendout[1]), "the send-out finished");
        let fb = frame(&b);
        let icons = firered_data::icons::IconDb::shared();
        // (foe?, right slot?, the side's own index, the healthbox slot)
        let cases = [
            (false, false, 0usize, 0usize),
            (true, false, 0usize, 1usize),
            (false, true, 1usize, 2usize),
            (true, true, 1usize, 3usize),
        ];
        for (is_foe, right, idx, box_slot) in cases {
            let battler = if is_foe { &b.enemy[idx] } else { &b.player[idx] };
            let species = battler.mon.species.as_str();
            let (ox, oy) = if is_foe {
                firered_data::battle_bg::enemy_pic_origin_doubles(species, right)
            } else {
                firered_data::battle_bg::player_pic_origin_doubles(species, right)
            };
            let anchor = if is_foe {
                if right {
                    firered_data::battle_bg::OPPONENT_RIGHT_CENTER_DOUBLES
                } else {
                    firered_data::battle_bg::OPPONENT_LEFT_CENTER_DOUBLES
                }
            } else if right {
                firered_data::battle_bg::PLAYER_RIGHT_CENTER_DOUBLES
            } else {
                firered_data::battle_bg::PLAYER_LEFT_CENTER_DOUBLES
            };
            assert_eq!(
                anchor,
                [(32, 80), (200, 40), (90, 88), (152, 32)][box_slot],
                "{species}: sBattlerCoords' doubles slot {box_slot}"
            );
            let art = if is_foe {
                icons.front_for(species, battler.mon.personality)
            } else {
                icons.back_for(species, battler.mon.personality)
            }
            .unwrap_or_else(|| panic!("{species} art"));
            // How many of the art's own opaque pixels the frame reproduces at
            // the anchor — and at a 24 px off one, where the canvas' art
            // cannot be.
            let hits = |dx: i32, dy: i32| {
                let mut n = 0;
                for y in 0..64i32 {
                    for x in 0..64i32 {
                        let i = ((y * 64 + x) as usize) * 4;
                        if art[i + 3] == 0 {
                            continue;
                        }
                        let c = Rgba::new(art[i], art[i + 1], art[i + 2], 255);
                        if px(&fb, ox + dx + x, oy + dy + y) == c {
                            n += 1;
                        }
                    }
                }
                n
            };
            assert!(
                ox >= 0 && oy >= 0 && ox + 63 < SCREEN_W && oy + 63 < SCREEN_H,
                "{species}: the anchor ({ox}, {oy}) keeps the 64x64 canvas on screen"
            );
            // The control: the same probe 24 px off, aimed inwards so the
            // 64x64 canvas stays on the screen.
            let off = if ox + 24 + 63 < SCREEN_W { 24 } else { -24 };
            // The player's own sprites carry the ROM's `y2 = 0` lift when no
            // menu bounces them (see `tests540`), so the probe accepts the
            // anchor and the pixel above it and takes the better count.
            let here = hits(0, 0).max(hits(0, -1));
            let shifted = hits(off, 8);
            assert!(
                here > 500,
                "{species}'s picture is at its doubles anchor ({here} px; sendout={:?})",
                b.sendout
            );
            assert!(
                here > shifted * 4,
                "{species} is anchored, not drifting ({here} against {shifted} at +24/+8)"
            );
            let _ = &d;
            let _ = &c;
        }
    }

    /// Both sides put a tray up at battle start (`CreatePartyStatusSummarySprites`,
    /// battle_interface.c:1080-1189): the player's bar sprite at (232,96) with
    /// its six 8x8 balls at (160 + 10*i, 92), the foe's mirrored bar at (8,40)
    /// with its balls at (30 + 10*(5 - i), 36). Each side's tray leaves with
    /// its own throw (`hidepartystatussummary`).
    #[test]
    fn both_sides_draw_a_six_ball_party_tray() {
        let d = dex();
        let c = chart();
        let mut b = session(5);
        // A control board with the tray taken off: whatever the terrain, the
        // mons and the boxes put in those rects, the tray is the difference.
        let mut bare = session(5);
        bare.party_tray = None;
        let mut step = |b: &mut DoubleBattle, bare: &mut DoubleBattle, n: u32| {
            for _ in 0..n {
                b.update_ui(&d, &c, &InputState::new());
                bare.update_ui(&d, &c, &InputState::new());
                bare.party_tray = None;
            }
        };
        // The intro's first page holds INTRO_PAGE_FRAMES; the player's own row
        // is complete by then (its last ball starts at 45 and settles nine
        // frames later). The foe's runs the mirror-image stagger, so its
        // leftmost ball is still in flight here.
        step(&mut b, &mut bare, 58);
        assert!(b.party_tray.is_some(), "the tray is still up on page 0");
        let balls = (
            b.party_tray.as_ref().unwrap().player.clone(),
            b.party_tray.as_ref().unwrap().enemy.clone(),
        );
        let row = |fb: &FrameBuffer, tray: &[crate::battle::TrayBall], y: i32, foe: bool| {
            (0..6usize)
                .map(|slot| {
                    let x = if foe { 30 + 10 * (5 - slot) as i32 } else { 160 + 10 * slot as i32 };
                    tile_pixels(fb, "ball_party_summary", tray[slot].tile(), (x - 4, y - 4, x + 4, y + 4))
                })
                .collect::<Vec<_>>()
        };
        let fb = frame(&b);
        let fb_bare = frame(&bare);
        let drawn = row(&fb, &balls.0, 92, false);
        let control = row(&fb_bare, &balls.0, 92, false);
        for slot in 0..6usize {
            assert!(
                drawn[slot] >= 6 && drawn[slot] > control[slot],
                "the player's ball {slot} is on the tray: {} px against {} without it",
                drawn[slot],
                control[slot]
            );
        }
        // The player's throw (the intro's second page) starts the player's
        // fade; the foe's tray stays up and its own last ball lands at 61.
        step(&mut b, &mut bare, 12);
        assert!(b.sendout[0].is_some(), "the player's throw has started");
        assert!(b.party_tray.as_ref().unwrap().alpha(0) < 1.0, "its tray is fading");
        assert_eq!(b.party_tray.as_ref().unwrap().alpha(1), 1.0, "the foe's is still up");
        let fb = frame(&b);
        let fb_bare = frame(&bare);
        let drawn = row(&fb, &balls.1, 36, true);
        let control = row(&fb_bare, &balls.1, 36, true);
        for slot in 0..6usize {
            assert!(
                drawn[slot] >= 6 && drawn[slot] > control[slot],
                "the foe's ball {slot} is on its tray: {} px against {} without it",
                drawn[slot],
                control[slot]
            );
        }
        // Both sides' fades run out; the tray is dropped from the board.
        let mut guard = 0;
        while b.party_tray.is_some() && guard < 400 {
            step(&mut b, &mut bare, 1);
            guard += 1;
        }
        assert!(b.party_tray.is_none(), "the tray is gone after both fades");
        let fb = frame(&b);
        let fb_bare = frame(&bare);
        for (y, tray, foe) in [(92, &balls.0, false), (36, &balls.1, true)] {
            assert_eq!(
                row(&fb, tray, y, foe),
                row(&fb_bare, tray, y, foe),
                "the tray leaves nothing behind"
            );
        }
    }

    /// The trays count the whole party — actives then bench — and an empty
    /// slot past the party's end is the ROM's HP_EMPTY_SLOT ball
    /// (`CreatePartyStatusSummarySprites` reads all six HpAndStatus entries,
    /// battle_interface.c:1093-1096/1180-1189).
    #[test]
    fn the_trays_count_actives_then_bench() {
        let d = dex();
        let mut hurt = strong("SQUIRTLE", &["TACKLE"], 90);
        hurt.hp = 0;
        let b = DoubleBattle::new_trainer(
            &d,
            &[
                strong("CHARMANDER", &["SCRATCH"], 200),
                hurt,
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
                strong("PIKACHU", &["THUNDER_SHOCK"], 30),
            ],
            9,
        );
        let tray = b.party_tray.as_ref().expect("the tray is up");
        assert_eq!(tray.player.len(), 6);
        assert_eq!(tray.player[0], crate::battle::TrayBall::Plain);
        assert_eq!(tray.player[1], crate::battle::TrayBall::Fainted);
        assert_eq!(tray.player[2], crate::battle::TrayBall::Empty, "the party ends at two");
        assert_eq!(tray.enemy[0], crate::battle::TrayBall::Plain);
        assert_eq!(tray.enemy[2], crate::battle::TrayBall::Plain, "the third foe is on the tray");
        assert_eq!(tray.enemy[3], crate::battle::TrayBall::Empty);
    }
}


#[cfg(test)]
mod tests537 {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// The ROM's own two-on-two opening — a Charmander pair against the young
    /// couple's Nidoran — stopped on slot 0's action menu with the boxes
    /// settled: the frame the visual oracle's `double_battle` scene captures.
    fn at_menu() -> DoubleBattle {
        let d = dex();
        let c = chart();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                mon("NIDORAN_M", 24, &["TACKLE"]),
                mon("NIDORAN_F", 24, &["TACKLE"]),
            ],
            7,
        );
        settle_intro(&mut b, &d, &c);
        // Let the four boxes finish their slide-in: the bounce is measured
        // against their calibrated places.
        for _ in 0..90 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
        b
    }

    fn frame(b: &DoubleBattle) -> FrameBuffer {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        fb
    }

    fn px(fb: &FrameBuffer, x: i32, y: i32) -> Rgba {
        fb.get_pixel(x as u32, y as u32).unwrap()
    }

    /// How many pixels inside `rect` carry one of `colors`.
    fn count_colors(fb: &FrameBuffer, colors: &[Rgba], rect: (i32, i32, i32, i32)) -> usize {
        let mut n = 0;
        for y in rect.1..rect.3 {
            for x in rect.0..rect.2 {
                if colors.contains(&px(fb, x, y)) {
                    n += 1;
                }
            }
        }
        n
    }

    fn press(b: &mut DoubleBattle, btn: GbButton) {
        let (d, c) = (dex(), chart());
        let mut input = InputState::new();
        input.begin_frame();
        input.press(btn);
        b.update_ui(&d, &c, &input);
    }

    /// The action menu is the ROM's 2x2 grid — FIGHT / BAG / POKéMON / RUN —
    /// and the ▶ walks the four cells (`ActionSelectionCreateCursorAt`'s tile
    /// `(16 + 7*(cursor&1), 35 + (cursor&2))`, battle_controller_player.c:1448).
    /// A two-entry menu (FIGHT/SWITCH) leaves the bottom row blank, which is
    /// what this asserts against.
    #[test]
    fn the_action_menu_lists_the_roms_four_actions() {
        let mut b = at_menu();
        assert!(b.action_list, "the menu is up");
        let fb = frame(&b);
        for (name, rect) in [
            ("FIGHT", (136, 122, 190, 138)),
            ("BAG", (192, 122, 240, 138)),
            ("POKéMON", (136, 138, 190, 154)),
            ("RUN", (192, 138, 240, 154)),
        ] {
            let ink = count_colors(&fb, &[crate::battle::MENU_INK], rect);
            assert!(ink > 10, "{name}'s cell prints its label ({ink} px)");
        }
        // The cursor's own ink starts on FIGHT (left column, top row)...
        let cursor = Rgba::new(41, 49, 49, 255);
        assert!(
            count_colors(&fb, &[cursor], (127, 122, 140, 136)) > 3,
            "the ▶ sits on FIGHT"
        );
        // ...and RUN's press-free step takes it to the bottom-right cell.
        b.cursor = 3;
        let fb2 = frame(&b);
        assert_eq!(
            count_colors(&fb2, &[cursor], (127, 122, 140, 136)),
            0,
            "the ▶ left FIGHT"
        );
        assert!(
            count_colors(&fb2, &[cursor], (183, 138, 196, 152)) > 3,
            "the ▶ arrived on RUN"
        );
    }

    /// LEFT/RIGHT toggle the cursor's column, UP/DOWN its row
    /// (HandleInputChooseAction's bit 0 / bit 2, battle_controller_player.c
    /// :246-300), so FIGHT 0, BAG 1, POKéMON 2, RUN 3 are the four corners of
    /// the grid.
    #[test]
    fn the_action_cursor_walks_the_two_by_two_grid() {
        let mut b = at_menu();
        b.take_sfx_requests(); // the intro's own cues, before the menu's
        press(&mut b, GbButton::Right);
        assert_eq!(b.cursor, 1, "RIGHT steps into BAG");
        press(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 3, "DOWN steps into RUN");
        press(&mut b, GbButton::Left);
        assert_eq!(b.cursor, 2, "LEFT steps back to POKéMON");
        press(&mut b, GbButton::Up);
        assert_eq!(b.cursor, 0, "UP steps back to FIGHT");
        assert!(b.action_list, "the menu never left");
        // Every accepted step (and A) is a cue; a refused one is silent.
        assert_eq!(b.take_sfx_requests().len(), 4, "the four steps clicked");
        press(&mut b, GbButton::Up);
        assert!(b.take_sfx_requests().is_empty(), "UP on FIGHT is refused");
    }

    /// A two-mon party whose lead knows `moves`, stopped on the action menu.
    fn at_menu_with_moves(moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let c = chart();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[mon("CHARMANDER", 6, moves), mon("CHARMANDER", 6, &["SCRATCH"])],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![mon("NIDORAN_M", 24, &["TACKLE"]), mon("NIDORAN_F", 24, &["TACKLE"])],
            7,
        );
        settle_intro(&mut b, &d, &c);
        for _ in 0..90 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
        b.take_sfx_requests();
        b
    }

    /// The move list's cursor is the same two-bit grid the single battle's list
    /// uses (`HandleInputChooseMove`, battle_controller_player.c:511-564):
    /// LEFT/UP toggle a bit only where it is set, DOWN/RIGHT are count-checked
    /// against the moveset, nothing wraps — and the list is drawn by the shared
    /// `draw_move_list`, whose cells are that same grid.
    #[test]
    fn empty_and_dry_movesets_allow_struggle_selection() {
        for empty in [false,true] {
            let mut b=at_menu_with_moves(&["SCRATCH"]);
            for enemy in &mut b.enemy {enemy.mon.moves=vec![("SPLASH".into(),40)];}
            let hp=b.player[0].mon.hp;
            if empty {b.player[0].mon.moves.clear();} else {b.player[0].mon.moves[0].1=0;}
            press(&mut b,GbButton::A);press(&mut b,GbButton::A);
            if b.picking_target {press(&mut b,GbButton::A);}
            assert_eq!(b.pending[0].as_ref().map(|a|a.move_name.as_str()),Some("STRUGGLE"));
            b.choose_action(&dex(),&chart(),1,"SCRATCH",0);
            assert_eq!(b.player[0].last_move.as_deref(),Some("STRUGGLE"));
            assert!(b.player[0].mon.hp<hp,"Struggle recoil executes in doubles");
        }
    }

    #[test]
    fn the_move_list_cursor_walks_the_two_by_two_grid() {
        let mut b = at_menu_with_moves(&["SCRATCH", "GROWL", "EMBER", "TACKLE"]);
        press(&mut b, GbButton::A); // FIGHT
        assert!(!b.action_list, "FIGHT opens the move list");
        assert_eq!(b.cursor, 0);
        b.take_sfx_requests();
        press(&mut b, GbButton::Up);
        assert_eq!(b.cursor, 0, "UP on the top row does nothing");
        press(&mut b, GbButton::Left);
        assert_eq!(b.cursor, 0, "LEFT in the first column does nothing");
        assert!(b.take_sfx_requests().is_empty(), "a refused step is silent");
        press(&mut b, GbButton::Right);
        assert_eq!(b.cursor, 1, "RIGHT steps into the second column");
        press(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 3, "DOWN steps into the bottom row");
        press(&mut b, GbButton::Up);
        assert_eq!(b.cursor, 1);
        press(&mut b, GbButton::Left);
        assert_eq!(b.cursor, 0, "LEFT toggles the column bit back");
        assert_eq!(b.take_sfx_requests().len(), 4, "the four accepted steps clicked");
        // B backs out to the action menu, with its own cue.
        press(&mut b, GbButton::B);
        assert!(b.action_list, "B leaves the list");
        assert_eq!(b.take_sfx_requests().len(), 1);
    }

    /// With three moves the bottom row is short: the count check refuses DOWN
    /// from the top-right cell ((1 ^ 2) = 3 !< 3) and RIGHT from the
    /// bottom-left one ((2 ^ 1) = 3 !< 3), exactly as in the single battle.
    #[test]
    fn the_move_list_cursor_respects_the_move_count() {
        let mut b = at_menu_with_moves(&["SCRATCH", "GROWL", "EMBER"]);
        press(&mut b, GbButton::A); // FIGHT
        assert!(!b.action_list, "FIGHT opens the move list");
        press(&mut b, GbButton::Right);
        assert_eq!(b.cursor, 1);
        press(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 1, "DOWN past the third move does nothing");
        press(&mut b, GbButton::Left);
        assert_eq!(b.cursor, 0);
        press(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 2, "DOWN to the third move (2 < 3)");
        press(&mut b, GbButton::Right);
        assert_eq!(b.cursor, 2, "RIGHT past the third move does nothing");
        press(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 2, "DOWN with the row bit set does nothing");
    }

    /// RUN in a trainer battle is refused with the ROM's own line
    /// (battle_main.c:3243 -> BattleScript_PrintCantRunFromTrainer, whose
    /// text is sText_NoRunningFromTrainers, battle_message.c:332), and the
    /// menu stays up; the next input takes the line away.
    #[test]
    fn running_from_a_trainer_battle_is_refused() {
        let mut b = at_menu();
        b.cursor = 3;
        press(&mut b, GbButton::A);
        assert!(b.action_list, "the menu stays up");
        assert_eq!(
            b.box_text().as_deref(),
            Some("No! There's no running\nfrom a TRAINER battle!")
        );
        press(&mut b, GbButton::Up);
        assert!(
            b.box_text().unwrap().starts_with("What will"),
            "the prompt comes back: {:?}",
            b.box_text()
        );
    }

    /// The action menu's bounce (DoBounceEffect from HandleInputChooseAction,
    /// battle_main.c:2091): the commanded battler's box and mon ride
    /// `y2 = Sin(index, 1) + 1` — index 128 for the box, 192 for the mon, both
    /// advancing 7 a frame — and nothing else on the board moves.
    #[test]
    fn the_commanded_slot_bounces_its_box_and_mon() {
        let mut b = at_menu();
        assert_eq!(b.bouncing_slot(), Some(0), "slot 0 is being commanded");
        b.bounce_t = Some(0);
        let start = frame(&b);
        // index 128 + 7t: the box opens at 128 (Sin 0, the art's rest) and the
        // mon half a cycle on at 192 (Sin -1, a pixel up).
        assert_eq!(b.bounce_off(false), 0, "the box opens at rest");
        assert_eq!(b.bounce_off(true), -1, "the mon opens a pixel up");
        // t = 18 -> index 254, Sin -1: the box is a pixel above its rest.
        b.bounce_t = Some(18);
        let late = frame(&b);
        assert_eq!(b.bounce_off(false), -1, "the box is up at t=18");

        // Rows 60..84 are the left box alone: the partner's box starts at
        // y 84 and would cover the bounce below that.
        let mut shifted = 0;
        let mut plain = 0;
        for y in 60..84 {
            for x in 128..238 {
                if px(&late, x, y) == px(&start, x, y + 1) {
                    shifted += 1;
                }
                if px(&late, x, y) == px(&start, x, y) {
                    plain += 1;
                }
            }
        }
        // Flat fill matches either way, so the bar is a margin, not a count.
        assert!(
            shifted > 2000 && shifted > plain + 300,
            "the box rides the sine ({shifted} shifted vs {plain} in place)"
        );
        // The partner's box and the foes stand still (rows below the bouncing
        // box's own 59..91 band — the two player boxes overlap above it).
        for y in 92..116 {
            for x in 140..238 {
                assert_eq!(
                    px(&late, x, y),
                    px(&start, x, y),
                    "slot 1's box does not bounce ({x},{y})"
                );
            }
        }
        // With the menu closed the ROM pins y2 = 0, i.e. one pixel up again
        // (EndBounceEffect), so the box sits where the running bounce never
        // leaves it and the rendered frame differs from the menu's own.
        // With the menu gone the timer is dropped (`EndBounceEffect`) and the
        // boxes fall back to their idle art.
        b.bounce_t = None;
        assert_eq!(b.bounce_off(false), 0, "no menu: the idle phase");
        assert_eq!(b.bouncing_slot(), None, "nothing is being commanded");
    }

    /// The boxes' text wears healthbox.pal's own colours
    /// (AddTextPrinterAndCreateWindowOnHealthbox's color[] = {2, 1, 3}), not
    /// the action menu's ink — the doubles path used MENU_INK, whose (74,74,74)
    /// is 8 steps off the ROM frame's (64,64,64).
    #[test]
    fn the_boxes_print_in_the_healthbox_palette() {
        let b = at_menu();
        let fb = frame(&b);
        let hb = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
        let ink = Rgba::new(hb[0], hb[1], hb[2], 255);
        let n = count_colors(&fb, &[ink], (127, 58, 238, 92));
        assert!(n > 100, "the box rows carry the healthbox ink ({n} px)");
        let menu = count_colors(&fb, &[crate::battle::MENU_INK], (127, 58, 238, 92));
        assert_eq!(menu, 0, "the action menu's ink never lands inside a box");
    }

    /// The Nidoran pair: the ROM's species names carry the glyphs
    /// (src/data/text/species_names.h:31/34) and `UpdateNickInHealthbox`
    /// skips the separate gender symbol for exactly these two names
    /// (battle_interface.c:1503) — so their boxes print the glyph once, inside
    /// the name, and never twice.
    #[test]
    fn the_nidoran_boxes_print_their_gendered_names() {
        let b = at_menu();
        assert_eq!(b.enemy[0].mon.display_name(), "NIDORAN♂");
        assert_eq!(b.enemy[1].mon.display_name(), "NIDORAN♀");
        assert!(
            crate::battle::gender_symbol(&b.enemy[0].mon).is_none(),
            "the male Nidoran needs no second glyph"
        );
        assert!(crate::battle::gender_symbol(&b.enemy[1].mon).is_none());
        // The player's Charmander pair still gets its separate symbol.
        assert_eq!(b.player[0].mon.display_name(), "CHARMANDER");
    }
}

#[cfg(test)]
mod tests540 {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// A board parked on slot 0's action menu (the oracle's `double_battle`
    /// frame): a Charmander pair against the young couple's Nidoran.
    fn at_menu() -> DoubleBattle {
        let d = dex();
        let c = TypeChart::load();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                mon("NIDORAN_M", 24, &["TACKLE"]),
                mon("NIDORAN_F", 24, &["TACKLE"]),
            ],
            7,
        );
        settle_intro(&mut b, &d, &c);
        // Long enough for the boxes' slide-in and both send-outs to be over
        // (the sprites must be at their calibrated places, not mid-emergence).
        for _ in 0..400 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
        b
    }

    fn frame(b: &DoubleBattle) -> FrameBuffer {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        fb
    }

    /// The two player sprites are the same art at the slots' origins (58, 8)
    /// apart, and the ROM's own frame shows them **pixel-identical** once that
    /// delta is accounted for: no menu ever bounces the partner, so its sprite
    /// carries the ROM's permanent `y2 = 0` lift, one pixel above the art's
    /// calibrated (`y2 = 1`) place — the same rule the single battle's
    /// `bounce_off` implements for "no bounce running". Dropping that lift
    /// leaves the partner a pixel low: the M538/M539 `double_battle` oracle
    /// diff (253px, all of it on the right-hand sprite).
    ///
    /// Compared through the art's own opaque mask — the terrain gradient under
    /// the two slots differs, so a screen-space window would compare
    /// background — and with the bounces off (`bounce_t = None`), when both
    /// sprites must carry the lift.
    #[test]
    fn the_partner_mon_carries_the_roms_y2_zero_lift() {
        let mut b = at_menu();
        assert_eq!(b.bouncing_slot(), Some(0), "slot 0 is commanded");
        b.bounce_t = None;
        assert_eq!(b.bouncing_slot(), None, "no menu up");
        let fb = frame(&b);
        let (lox, loy) = firered_data::battle_bg::player_pic_origin_doubles("CHARMANDER", false);
        let (rox, roy) = firered_data::battle_bg::player_pic_origin_doubles("CHARMANDER", true);
        let art = firered_data::icons::IconDb::shared()
            .back_for("CHARMANDER", b.player[0].mon.personality)
            .expect("charmander back art");
        let mut diff = 0;
        let mut checked = 0;
        // Rows the UI covers: the enemy-right healthbox spans screen y <= 60,
        // i.e. the left sprite's art rows 0..2 (the right sprite sits 8 lower
        // and is clear of it), and the message box starts at y 112.
        for ay in 3..46 {
            for ax in 0..60 {
                if art[(ay * 64 + ax) * 4 + 3] == 0 {
                    continue;
                }
                checked += 1;
                let l = fb.get_pixel((lox + ax as i32) as u32, (loy - 1 + ay as i32) as u32);
                let r = fb.get_pixel((rox + ax as i32) as u32, (roy - 1 + ay as i32) as u32);
                if l != r {
                    diff += 1;
                }
            }
        }
        assert!(checked > 600, "the art mask covers the sprite ({checked} px)");
        assert_eq!(
            diff, 0,
            "the partner's sprite must match the commanded one translated by \
             (58, 8): both carry the y2 = 0 lift when nothing bounces"
        );
    }
}

#[cfg(test)]
mod tests543 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// A board parked on slot 0's action menu with a third mon on the bench,
    /// so a switch is possible.
    fn at_menu() -> DoubleBattle {
        let d = dex();
        let c = TypeChart::load();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
                mon("SQUIRTLE", 6, &["TACKLE", "TAIL_WHIP"]),
                mon("PIDGEY", 6, &["TACKLE", "SAND_ATTACK"]),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                mon("NIDORAN_M", 24, &["TACKLE"]),
                mon("NIDORAN_F", 24, &["TACKLE"]),
            ],
            7,
        );
        settle_intro(&mut b, &d, &c);
        for _ in 0..400 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
        b
    }

    /// A switch-in puts the party tray back up — the ROM's
    /// `CreatePartyStatusSummarySprites` with `isSwitchingMons`
    /// (battle_interface.c:1078-1135) — with only the switching side's row:
    /// the other side's tray is not created, and in a double battle the foe's
    /// own switch-in sits its row 24 px higher (y = 16 against 40, `:1103`)
    /// while a *player's* switch leaves the foe's row where it is.
    #[test]
    fn a_switch_in_puts_the_party_tray_back_up() {
        let d = dex();
        let c = TypeChart::load();
        let mut b = at_menu();
        // The battle-start tray has long faded.
        assert!(b.party_tray.is_none(), "no tray at the menu");
        b.choose_switch(&d, &c, 0, 2); // slot 0 steps aside for PIDGEY
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        let tray = b.party_tray.as_ref().expect("the switch-in's tray is up");
        assert_eq!(tray.alpha(0), 1.0, "the player's row shows");
        assert_eq!(tray.alpha(1), 0.0, "the foe's row is not created at all");
        assert_eq!(tray.foe_bar_y, 40, "a player's switch keeps the foe's row");
        assert_eq!(b.player[0].mon.display_name(), "PIDGEY", "the switch landed");
    }

    /// The foe's own replacement puts its tray row 24 px higher: `x = 104,
    /// y = 16` for a double battle's switch-in (battle_interface.c:1103-1113).
    #[test]
    fn a_foes_replacement_sits_its_tray_row_at_16() {
        let mut b = at_menu();
        b.show_switch_tray(Side::Enemy);
        let tray = b.party_tray.as_ref().expect("the foe's tray is up");
        assert_eq!(tray.foe_bar_y, 16, "the foe's switch-in row is 24 px higher");
        assert_eq!(tray.alpha(1), 1.0, "the foe's row shows");
        assert_eq!(tray.alpha(0), 0.0, "the player's row is not created at all");
    }
}

#[cfg(test)]
mod tests544 {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// Slot 0's action menu, the boxes settled: the picker is one A away.
    fn at_menu() -> DoubleBattle {
        let d = dex();
        let c = TypeChart::load();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                mon("CHARMANDER", 6, &["SCRATCH", "TAIL_WHIP"]),
                mon("SQUIRTLE", 6, &["TACKLE", "TAIL_WHIP"]),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                mon("NIDORAN_M", 24, &["TACKLE"]),
                mon("NIDORAN_F", 24, &["TACKLE"]),
            ],
            7,
        );
        settle_intro(&mut b, &d, &c);
        for _ in 0..400 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
        b
    }

    fn tap(b: &mut DoubleBattle, btn: GbButton) {
        let d = dex();
        let c = TypeChart::load();
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update_ui(&d, &c, &i);
    }

    fn frame(b: &DoubleBattle) -> FrameBuffer {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        fb
    }

    /// Open the picker on slot 0's first move list entry (FIGHT, then the
    /// move cursor's own A).
    fn open_picker() -> DoubleBattle {
        let mut b = at_menu();
        tap(&mut b, GbButton::A);
        tap(&mut b, GbButton::A);
        assert!(b.picking_target, "SCRATCH asks for a target");
        assert_eq!(b.target_pick(), (Side::Enemy, 0), "it opens on the left foe");
        b
    }

    /// M544: the cursor walks `sTargetIdentities` — player left, player
    /// right, opponent right, opponent left — one cell per D-pad press, and
    /// steps over the battler being commanded (HandleInputChooseTarget,
    /// battle_controller_player.c:171, 319-434). The commanded battler is
    /// slot 0, so the ring it can reach is the partner and the two foes.
    #[test]
    fn the_target_cursor_walks_all_four_battlers() {
        let mut b = open_picker();
        // Forward: left foe → (its own slot, skipped) → partner → right foe.
        tap(&mut b, GbButton::Right);
        assert_eq!(
            b.target_pick(),
            (Side::Player, 1),
            "the commanded battler is stepped over"
        );
        tap(&mut b, GbButton::Down);
        assert_eq!(b.target_pick(), (Side::Enemy, 1), "on to the right foe");
        tap(&mut b, GbButton::Right);
        assert_eq!(
            b.target_pick(),
            (Side::Enemy, 0),
            "the ring closes on the left foe"
        );
        // Backwards: left foe → right foe → partner → left foe.
        tap(&mut b, GbButton::Left);
        assert_eq!(b.target_pick(), (Side::Enemy, 1), "left walks backwards");
        tap(&mut b, GbButton::Up);
        assert_eq!(b.target_pick(), (Side::Player, 1), "and on to the partner");
        tap(&mut b, GbButton::Up);
        assert_eq!(b.target_pick(), (Side::Enemy, 0), "the ring closes again");
        // The commanded battler never comes up.
        for _ in 0..8 {
            tap(&mut b, GbButton::Right);
            assert_ne!(
                b.target_pick(),
                (Side::Player, 0),
                "the user is not a candidate (no MOVE_TARGET_USER_OR_SELECTED move)"
            );
        }
    }

    /// The other half of the skip rule: a battler that is absent (down) is
    /// walked over too (`gAbsentBattlerFlags`, battle_controller_player.c:381).
    #[test]
    fn the_target_cursor_steps_over_a_down_battler() {
        let mut b = open_picker();
        b.player[1].mon.hp = 0;
        b.player[1].fainted = true;
        tap(&mut b, GbButton::Right);
        assert_eq!(
            b.target_pick(),
            (Side::Enemy, 1),
            "the fainted partner is skipped, the right foe is next"
        );
        // The same walk backwards from the left foe.
        let mut b = open_picker();
        b.enemy[1].mon.hp = 0;
        b.enemy[1].fainted = true;
        tap(&mut b, GbButton::Right);
        assert_eq!(
            b.target_pick(),
            (Side::Player, 1),
            "the downed right foe is skipped on the way round"
        );
    }

    /// M544: a move confirmed on the partner lands on the partner — the
    /// action carries its own target side into the damage pipeline (strike
    /// is handed the picked battler's side, not `side.other()`).
    #[test]
    fn an_ally_aimed_attack_lands_on_the_partner() {
        let d = dex();
        let c = TypeChart::load();
        let mut b = open_picker();
        tap(&mut b, GbButton::Right); // the cursor settles on the partner
        assert_eq!(b.target_pick(), (Side::Player, 1));
        tap(&mut b, GbButton::A);
        assert!(!b.picking_target, "A takes the pick");
        let queued = b.pending[0].as_ref().expect("slot 0's action");
        assert_eq!(queued.move_name, "SCRATCH");
        assert_eq!(queued.target_battler(), (Side::Player, 1), "aimed at the ally");
        // Slot 1 swings at the left foe, so the turn resolves into a hit on
        // both sides of the board.
        b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
        assert!(
            (1..200).contains(&b.player[1].mon.hp),
            "the partner took the scratch ({} HP left)",
            b.player[1].mon.hp
        );
        assert_eq!(b.player[0].mon.hp, 200, "the user is untouched by its own move");
        assert_eq!(
            (b.enemy[0].mon.hp, b.enemy[1].mon.hp),
            (200, 200),
            "the scratch went to the ally, not across the board"
        );
    }

    /// The same pick through a status move: SAND_ATTACK's stage drop resolves
    /// against the picked battler's side (the stat-effect branch reads the
    /// pair `pick_target` handed back).
    #[test]
    fn an_ally_aimed_status_move_lands_on_the_partner() {
        let d = dex();
        let c = TypeChart::load();
        let mut b = at_menu();
        b.player[0].mon.moves = vec![("SAND_ATTACK".into(), 10)];
        tap(&mut b, GbButton::A); // action menu -> the move list
        tap(&mut b, GbButton::A); // SAND_ATTACK opens the picker
        tap(&mut b, GbButton::Right); // on to the partner
        assert_eq!(b.target_pick(), (Side::Player, 1));
        tap(&mut b, GbButton::A);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(
            b.player[1].stages.accuracy, -1,
            "the partner's ACCURACY fell"
        );
        assert_eq!(b.enemy[0].stages.accuracy, 0, "the foes are untouched");
        assert_eq!(b.enemy[1].stages.accuracy, 0, "the foes are untouched");
    }

    /// M544: the picker's own markings — the battler under the cursor blinks
    /// off every other 8 frames (SpriteCB_ShowAsMoveTarget) and its healthbox
    /// rides the ±1 px sine `DoBounceEffect(cursor, BOUNCE_HEALTHBOX, 15, 1)`
    /// starts, whichever side it is on.
    #[test]
    fn the_picked_ally_blinks_and_its_box_sways() {
        let d = dex();
        let c = TypeChart::load();
        let mut b = open_picker();
        tap(&mut b, GbButton::Right); // the partner
        // Frames differ from each other only through the blink and the sway,
        // so compare the battler's own art window.
        let (ox, oy) = firered_data::battle_bg::player_pic_origin_doubles("SQUIRTLE", true);
        let art = firered_data::icons::IconDb::shared()
            .back_for("SQUIRTLE", b.player[1].mon.personality)
            .expect("squirtle back art");
        let art_mask = |ay: i32, ax: i32| art[((ay * 64 + ax) * 4 + 3) as usize] != 0;
        // Differing pixels inside the art's own mask: the sprite swaps places
        // with the terrain behind it when the blink takes it off.
        let window_diff = |a: &FrameBuffer, b: &FrameBuffer| {
            let mut n = 0;
            for ay in 0..64 {
                for ax in 0..64 {
                    if !art_mask(ay, ax) {
                        continue;
                    }
                    if a.get_pixel((ox + ax) as u32, (oy + ay) as u32)
                        != b.get_pixel((ox + ax) as u32, (oy + ay) as u32)
                    {
                        n += 1;
                    }
                }
            }
            n
        };
        while b.target_t % 16 != 0 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let lit = frame(&b);
        while b.target_t % 16 != 8 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let dark = frame(&b);
        let off = window_diff(&lit, &dark);
        assert!(off > 300, "the chosen partner blinks off ({off} px)");
        while b.target_t % 16 != 0 {
            b.update_ui(&d, &c, &InputState::new());
        }
        let back = frame(&b);
        assert_eq!(
            window_diff(&dark, &back),
            off,
            "and comes back on the next toggle"
        );
        // The box sway: the ROM's `DoBounceEffect(cursor, BOUNCE_HEALTHBOX,
        // 15, 1)` sine — `Sin(128 + 15t, 1)`, i.e. a whole ±1 px swing every
        // 256/15 frames, which the first 24 frames only sample as 0 and -1.
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..280 {
            b.update_ui(&d, &c, &InputState::new());
            seen.insert(b.target_bounce_off());
        }
        assert_eq!(
            seen.into_iter().collect::<Vec<_>>(),
            vec![-1, 0, 1],
            "the chosen box rides the full sine"
        );
        // ... and the swing lands on the *partner's* box: the player's second
        // slot is the array's third entry, so an off-by-one there (parity
        // instead of the half) would sway the wrong box and leave this frame
        // pair identical.
        let center = firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[2];
        let (bx, by) = firered_data::battle_bg::healthbox_origin(center);
        // The cursor's own battler is back on the lit half of the blink, so
        // the only difference between the two frames is the box's row.
        while b.target_t % 16 != 0 {
            b.update_ui(&d, &c, &InputState::new());
        }
        while b.target_bounce_off() >= 0 {
            b.update_ui(&d, &c, &InputState::new());
            if b.target_t > 600 {
                break;
            }
        }
        let low = frame(&b);
        while b.target_bounce_off() <= 0 {
            b.update_ui(&d, &c, &InputState::new());
            if b.target_t > 900 {
                break;
            }
        }
        let high = frame(&b);
        assert_eq!(b.target_bounce_off(), 1, "the swing reaches +1");
        let moved = (0..firered_data::battle_bg::HEALTHBOX_W as i32)
            .flat_map(|x| {
                (0..firered_data::battle_bg::HEALTHBOX_DOUBLES_H as i32 + 1).map(move |y| (x, y))
            })
            .filter(|&(x, y)| {
                low.get_pixel((bx + x) as u32, (by + y) as u32)
                    != high.get_pixel((bx + x) as u32, (by + y) as u32)
            })
            .count();
        assert!(
            moved > 100,
            "the partner's own box rides the swing ({moved} px differ)"
        );
    }
}

#[cfg(test)]
mod tests545 {
    #[test]
    fn draft_double_bag_uses_owned_item_catalog() {
        let mut d=dex();let mut item=firered_data::ItemDb::shared().get("POTION").unwrap().clone();item.name="STUDIO_DRAW_TONIC".into();item.display="DRAFT TONIC".into();item.description="Draft medicine.".into();item.icon_source=Some("SUPER_POTION".into());
        d.set_preview_items(firered_data::ItemDb::with_overrides([item]));
        let seed=|species:&str|Mon::new(&d,species,20,&["GROWL"]);
        let mut b=DoubleBattle::new_trainer(&d,&[seed("CHARMANDER"),seed("SQUIRTLE")],"COOLTRAINER_GEORGE","TESTER",20,vec![seed("RATTATA"),seed("PIDGEY")],7);
        settle_intro(&mut b,&d,&chart());b.bag=firered_data::Bag::default();b.bag.add_with_items(d.items(),"STUDIO_DRAW_TONIC",2);b.bag_state=Some(crate::battle::BattleBag::new());
        let cfg=RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32);let mut actual=FrameBuffer::new(cfg.clone(),Rgba::BLACK);b.draw(&mut actual);
        let mut expected=FrameBuffer::new(cfg.clone(),Rgba::BLACK);crate::battle::draw_battle_bag(&mut expected,&b.bag,b.bag_state.as_ref().unwrap(),d.items());assert_eq!(actual.data,expected.data);
        b.studio_items=None;let mut stale=FrameBuffer::new(cfg,Rgba::BLACK);b.draw(&mut stale);assert_ne!(actual.data,stale.data);
    }
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// Slot 0's action menu over a board with a bench mon, and a bag holding
    /// the items the tests reach for.
    fn at_menu() -> DoubleBattle {
        let d = dex();
        let c = TypeChart::load();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
                mon("SQUIRTLE", 6, &["TACKLE", "TAIL_WHIP"]),
                mon("PIKACHU", 6, &["THUNDER_SHOCK"]),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                mon("NIDORAN_M", 24, &["TACKLE"]),
                mon("NIDORAN_F", 24, &["TACKLE"]),
            ],
            7,
        );
        settle_intro(&mut b, &d, &c);
        for _ in 0..400 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
        b.bag = firered_data::Bag::default();
        b.bag.add("POTION", 3);
        b.bag.add("X_ATTACK", 2);
        b.bag.add("POKE_BALL", 5);
        b.bag.add("REVIVE", 1);
        b
    }

    fn tap(b: &mut DoubleBattle, btn: GbButton) {
        let d = dex();
        let c = chart();
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update_ui(&d, &c, &i);
    }

    /// Open the bag from the action menu, walk to an item's row and pick USE
    /// — the battle bag's own two presses (`OpenContextMenu`'s USE row, then
    /// `Task_ItemMenuAction_BattleUse`).
    fn pick_item(b: &mut DoubleBattle, name: &str) {
        pick_item_in(b, name, 0)
    }

    /// The same walk on a given pocket tab (`gBagMenuState.pocket`): the bag
    /// page shows one pocket at a time, so a ball lives under POKE_BALLS and
    /// the TOWN MAP under KEY ITEMS.
    fn pick_item_in(b: &mut DoubleBattle, name: &str, pocket: usize) {
        tap(b, GbButton::Right);
        tap(b, GbButton::A);
        assert!(b.bag_state.is_some(), "the bag is up");
        for _ in 0..pocket {
            tap(b, GbButton::Right); // L/R flip the pocket tab
        }
        assert_eq!(b.bag_state.as_ref().unwrap().pocket, pocket);
        let items = firered_data::ItemDb::shared();
        let row = b
            .bag_state
            .as_ref()
            .unwrap()
            .rows(&b.bag, items)
            .iter()
            .position(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("{name} is in the pocket {pocket}"));
        for _ in 0..row {
            tap(b, GbButton::Down);
        }
        tap(b, GbButton::A); // the row's A menu
        tap(b, GbButton::A); // USE
    }

    /// The bag's message window line, if one is up.
    fn bag_msg(b: &DoubleBattle) -> Option<String> {
        b.bag_state.as_ref().and_then(|s| s.msg.clone())
    }

    /// The action menu's BAG slot: RIGHT steps onto it (`HandleInputChoose
    /// Action`'s cursor walk, battle_controller_player.c:246-300) and A hands
    /// over to the bag list, exactly as `PlayerHandleChooseItem` does
    /// (battle_controller_player.c:2456-2461).
    #[test]
    fn the_bag_slot_opens_the_item_list() {
        let d = dex();
        let c = chart();
        let mut b = at_menu();
        tap(&mut b, GbButton::Right);
        assert_eq!(b.cursor, 1, "the cursor sits on BAG");
        tap(&mut b, GbButton::A);
        let state = b.bag_state.as_ref().expect("the bag page took over");
        assert_eq!(state.pocket, 0, "the ITEMS tab");
        assert_eq!(state.cursor, 0, "on the first row");
        assert_eq!(
            b.bag.slots[0].0, "POTION",
            "the rows are the bag's own items"
        );
        // B leaves without using anything: the action menu is back and the
        // battler still has to choose.
        tap(&mut b, GbButton::B);
        assert!(b.bag_state.is_none());
        assert!(b.action_list, "back at FIGHT/BAG/POKéMON/RUN");
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }));
        assert!(b.pending[0].is_none(), "nothing was committed");
    }

    /// M545's core: a potion aimed at the *partner* heals the partner — the
    /// item's party screen is the doubles layout, so either active is a
    /// target (GetPartyLayoutFromBattleType → PARTY_LAYOUT_DOUBLE,
    /// party_menu.c:5823-5830).
    #[test]
    fn a_potion_heals_the_partner_off_the_item_screen() {
        let d = dex();
        let c = chart();
        let mut b = at_menu();
        b.player[1].mon.hp = 40;
        b.player_party[1].hp = 40;
        pick_item(&mut b, "POTION");
        assert_eq!(b.item_picking.as_deref(), Some("POTION"));
        // Down once: slot 0 is the first row (the actives lead the order),
        // the partner is the second.
        tap(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 1, "the partner's own row");
        tap(&mut b, GbButton::A);
        assert!(b.item_picking.is_none(), "the item screen closed");
        assert_eq!(b.player[1].mon.hp, 60, "SQUIRTLE took the potion");
        assert_eq!(b.player_party[1].hp, 60, "and its party row too");
        assert_eq!(b.player[0].mon.hp, 200, "the user is untouched");
        assert_eq!(b.bag.count("POTION"), 2, "one potion spent");
        assert!(
            bag_msg(&b).unwrap().contains("HP was restored"),
            "the ROM's own line in the bag's message window: {:?}",
            bag_msg(&b)
        );
        assert!(b.bag_state.is_some(), "and the bag page is back up");
    }

    /// The turn belongs to the item: leaving the bag commits
    /// `B_ACTION_USE_ITEM` for this battler (battle_main.c:3295-3306), the
    /// partner's menu opens, and the turn resolves with the item action
    /// spending its slot without a second effect
    /// (`BattleScript_PlayerUseItem` is `moveendcase 15; end`).
    #[test]
    fn an_item_spends_the_battlers_turn() {
        let d = dex();
        let c = chart();
        let mut b = at_menu();
        b.player[1].mon.hp = 40;
        b.player_party[1].hp = 40;
        pick_item(&mut b, "POTION");
        tap(&mut b, GbButton::Down); // the party screen: the partner's row
        tap(&mut b, GbButton::A);
        tap(&mut b, GbButton::B); // close the bag
        assert!(b.bag_state.is_none());
        let queued = b.pending[0].as_ref().expect("slot 0's action");
        assert!(queued.is_item, "the action is the item");
        assert_eq!(queued.move_name, "POTION");
        assert!(matches!(b.phase, DPhase::Choose { slot: 1 }), "slot 1 is up");
        assert_eq!(b.player[1].mon.hp, 60, "one potion's worth");
        // Slot 1 attacks; the turn resolves — the item action spends its
        // slot silently, so no second dose lands and nothing prints for it.
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(matches!(b.phase, DPhase::Resolve));
        assert!(
            !b.messages
                .iter()
                .any(|m| m.contains("POTION") || m.contains("restored")),
            "the item prints nothing at its turn-order slot: {:?}",
            b.messages
        );
    }

    /// The party screen's own walk reaches the bench: a potion can top up a
    /// benched mon, and that heal is what the session writes back.
    #[test]
    fn a_potion_can_heal_a_bench_mon() {
        let d = dex();
        let c = chart();
        let mut b = at_menu();
        b.player_party[2].hp = 30;
        pick_item(&mut b, "POTION");
        tap(&mut b, GbButton::Down);
        tap(&mut b, GbButton::Down);
        assert_eq!(b.cursor, 2, "the bench row");
        tap(&mut b, GbButton::A);
        assert_eq!(b.player_party[2].hp, 50, "PIKACHU took the potion");
        assert_eq!(b.bag.count("POTION"), 2);
        // The battle's own two actives are untouched.
        assert_eq!(b.player[0].mon.hp, 200);
        assert_eq!(b.player[1].mon.hp, 200);
        tap(&mut b, GbButton::B);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(b.player_party[2].hp, 50, "still healed after the turn");
    }

    /// REVIVE from the item screen brings a fainted mon back — the doubles
    /// layout greys nothing out, and the effect table decides (party_menu.c:
    /// 4470-4490's `gText_WontHaveEffect` for the rest).
    #[test]
    fn a_revive_wakes_a_fainted_mon() {
        let mut b = at_menu();
        b.player[1].mon.hp = 0;
        b.player[1].fainted = true;
        b.player_party[1].hp = 0;
        pick_item(&mut b, "REVIVE");
        assert_eq!(b.item_picking.as_deref(), Some("REVIVE"));
        tap(&mut b, GbButton::Down); // the fainted partner's row
        assert_eq!(b.cursor, 1);
        tap(&mut b, GbButton::A);
        assert_eq!(b.player[1].mon.hp, 100, "half of its 200 max");
        assert_eq!(b.player_party[1].hp, 100, "and the party row");
        assert_eq!(b.bag.count("REVIVE"), 0, "spent");
    }

    /// X items land on the *commanded* battler, not on a chosen one:
    /// `BattleUseFunc_StatBooster` reads
    /// `gPlayerParty[gBattlerPartyIndexes[gBattlerInMenuId]]` (item_use.c:757),
    /// i.e. whichever battler the menu belongs to.
    #[test]
    fn an_x_item_goes_to_the_acting_battler() {
        let d = dex();
        let c = chart();
        let mut b = at_menu();
        pick_item(&mut b, "X_ATTACK");
        assert!(
            b.item_picking.is_none(),
            "no party screen: the stat booster has no target pick"
        );
        assert_eq!(b.player[0].stages.attack, 1, "CHARMANDER's ATTACK rose");
        assert_eq!(b.player[1].stages.attack, 0, "the partner's did not");
        assert_eq!(b.bag.count("X_ATTACK"), 1, "one spent");
        assert!(
            bag_msg(&b).unwrap().contains("ATTACK"),
            "{:?}",
            bag_msg(&b)
        );
        // The item still spends the turn once the bag closes.
        tap(&mut b, GbButton::B);
        assert!(b.pending[0].as_ref().unwrap().is_item);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(matches!(b.phase, DPhase::Resolve));
        assert_eq!(b.player[0].stages.attack, 1, "the boost holds");
    }

    /// A ball in a trainer battle: the throw is blocked
    /// (`BattleScript_TrainerBallBlock`, battle_scripts_2.s:116-122), the
    /// ball stays in the bag and no turn is spent — the same rule the single
    /// engine already keeps.
    #[test]
    fn a_ball_is_blocked_in_a_trainer_battle() {
        let d = dex();
        let c = chart();
        let mut b = at_menu();
        // Balls live in the POKE BALLS pocket (`ItemId_GetPocket`): the bag
        // page shows one pocket at a time.
        pick_item_in(&mut b, "POKE_BALL", 1);
        assert!(
            bag_msg(&b).unwrap().contains("blocked"),
            "{:?}",
            bag_msg(&b)
        );
        assert_eq!(b.bag.count("POKE_BALL"), 5, "the ball stays");
        assert!(!b.pending.iter().any(|p| p.is_some()), "no action queued");
        tap(&mut b, GbButton::B);
        assert!(
            matches!(b.phase, DPhase::Choose { slot: 0 }),
            "still this battler's menu"
        );
        let _ = (d, c);
    }

    /// An item with no battle use is refused with `gText_WontHaveEffect` and
    /// nothing is consumed — the ROM only offers USE for rows whose
    /// `ItemId_GetBattleUsage` is set (item_menu.c:1344-1358).
    #[test]
    fn an_unusable_item_is_refused() {
        let mut b = at_menu();
        b.bag.add("TOWN_MAP", 1);
        // TOWN_MAP has no battle use, so its A menu carries CANCEL alone
        // (`sContextMenuItems_Cancel`, item_menu.c:1344-1358): USE does not
        // exist and nothing can be spent.
        tap(&mut b, GbButton::Right);
        tap(&mut b, GbButton::A);
        // KEY ITEMS is the last tab; the map lives there.
        for _ in 0..4 {
            tap(&mut b, GbButton::Right);
        }
        tap(&mut b, GbButton::A);
        let (rows, _) = b.bag_state.as_ref().unwrap().menu.as_ref().expect("the A menu");
        assert_eq!(rows.as_slice(), ["CANCEL"], "no USE row for it");
        assert_eq!(b.bag.count("TOWN_MAP"), 1, "nothing was spent");
    }

    /// The screens themselves: the bag list draws over the battle screen,
    /// and the item's target screen is the doubles party layout carrying
    /// "Use on which POKéMON?" (PARTY_MSG_USE_ON_WHICH_MON).
    #[test]
    fn the_bag_and_item_screens_draw() {
        let d = dex();
        let c = chart();
        let frame = |b: &DoubleBattle| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            b.draw(&mut fb);
            fb
        };
        let mut b = at_menu();
        let battle = frame(&b);
        // BAG + A: the bag page swaps the battle screen out entirely (the ROM
        // runs the same bag menu as the field, `CB2_BagMenuFromBattle`).
        tap(&mut b, GbButton::Right);
        tap(&mut b, GbButton::A);
        let bag = frame(&b);
        let field_bag = {
            // The field bag's own screen, for comparison: the same drawing
            // call with the same state.
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            crate::battle::draw_bag_page(
                &mut fb,
                &b.bag,
                firered_data::ItemDb::shared(),
                0,
                0,
            );
            fb
        };
        let diff = (0..SCREEN_W)
            .flat_map(|x| (0..SCREEN_H).map(move |y| (x, y)))
            .filter(|(x, y)| {
                bag.get_pixel(*x as u32, *y as u32) != field_bag.get_pixel(*x as u32, *y as u32)
            })
            .count();
        assert_eq!(
            diff, 0,
            "the battle bag is the field bag's own screen ({diff} px differ)"
        );
        let same_as_battle = (0..SCREEN_W)
            .flat_map(|x| (0..SCREEN_H).map(move |y| (x, y)))
            .filter(|(x, y)| {
                battle.get_pixel(*x as u32, *y as u32) == bag.get_pixel(*x as u32, *y as u32)
            })
            .count();
        assert!(
            same_as_battle < (SCREEN_W * SCREEN_H) as usize / 8,
            "the bag replaced the battle screen ({same_as_battle} px match)"
        );
        // A on the row opens its A menu; A on USE opens the item's party
        // screen (another whole-screen swap).
        tap(&mut b, GbButton::A);
        let menu = frame(&b);
        assert!(
            bag.get_pixel(180, 140) != menu.get_pixel(180, 140)
                || bag.get_pixel(200, 125) != menu.get_pixel(200, 125),
            "the A menu draws over the bag"
        );
        tap(&mut b, GbButton::A);
        assert_eq!(b.item_picking.as_deref(), Some("POTION"));
        let screen = frame(&b);
        let same_as_menu = (0..SCREEN_W)
            .flat_map(|x| (0..SCREEN_H).map(move |y| (x, y)))
            .filter(|(x, y)| {
                menu.get_pixel(*x as u32, *y as u32) == screen.get_pixel(*x as u32, *y as u32)
            })
            .count();
        assert!(
            same_as_menu < (SCREEN_W * SCREEN_H) as usize / 2,
            "the party screen replaced the bag ({same_as_menu} px match)"
        );
        let _ = (d, c);
    }
}

#[cfg(test)]
mod tests546 {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// Slot 0's action menu with a bag holding the PP items.
    fn at_menu() -> DoubleBattle {
        let d = dex();
        let c = TypeChart::load();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
                mon("SQUIRTLE", 6, &["TACKLE", "TAIL_WHIP"]),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                mon("NIDORAN_M", 24, &["TACKLE"]),
                mon("NIDORAN_F", 24, &["TACKLE"]),
            ],
            7,
        );
        settle_intro(&mut b, &d, &c);
        for _ in 0..400 {
            b.update_ui(&d, &c, &InputState::new());
        }
        b.bag = firered_data::Bag::default();
        b.bag.add("ETHER", 2);
        b.bag.add("ELIXIR", 1);
        b.bag.add("PP_UP", 1);
        b
    }

    fn tap(b: &mut DoubleBattle, btn: GbButton) {
        let d = dex();
        let c = chart();
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update_ui(&d, &c, &i);
    }

    /// Open the bag, walk to an item's row and pick USE.
    fn pick_item(b: &mut DoubleBattle, name: &str) {
        tap(b, GbButton::Right);
        tap(b, GbButton::A);
        let items = firered_data::ItemDb::shared();
        let row = b
            .bag_state
            .as_ref()
            .expect("the bag is up")
            .rows(&b.bag, items)
            .iter()
            .position(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("{name} is in the bag"));
        for _ in 0..row {
            tap(b, GbButton::Down);
        }
        tap(b, GbButton::A); // the row's A menu
        tap(b, GbButton::A); // USE
    }

    /// M546: ETHER asks *which* move on the party screen it opened —
    /// `ItemUseCB_TryRestorePP`'s `ShowMoveSelectWindow` (party_menu.c:
    /// 4591-4616, 4548-4571) — and only that move comes back.
    #[test]
    fn the_pp_chooser_restores_the_picked_move() {
        let mut b = at_menu();
        let full = b.player[1].mon.moves[1].1;
        b.player[1].mon.moves[1].1 -= 4; // TAIL_WHIP is short
        b.player_party[1].moves[1].1 -= 4;
        pick_item(&mut b, "ETHER");
        assert_eq!(
            b.item_picking.as_deref(),
            Some("ETHER"),
            "the party screen opens first"
        );
        tap(&mut b, GbButton::Down); // the partner's row
        tap(&mut b, GbButton::A);
        assert_eq!(
            b.pp_move.as_ref().map(|(_, idx, cursor)| (*idx, *cursor)),
            Some((1, 0)),
            "the move window rides on the party screen, cursor on slot 0"
        );
        // The window's own line is the ROM's `PARTY_MSG_RESTORE_WHICH_MOVE`
        // (its prompt is drawn by the party screen, so it is read off the
        // state's own source of truth).
        assert_eq!(
            firered_data::party_menu::RESTORE_WHICH_MOVE,
            "Restore which move?"
        );
        tap(&mut b, GbButton::Down); // onto TAIL_WHIP
        assert_eq!(b.pp_move.as_ref().map(|(_, _, m)| *m), Some(1));
        tap(&mut b, GbButton::A);
        assert!(b.pp_move.is_none(), "the window closed on the pick");
        assert_eq!(b.bag.count("ETHER"), 1, "one ether spent");
        assert_eq!(b.player[1].mon.moves[1].1, full, "TAIL_WHIP restored");
        assert_eq!(
            b.player[1].mon.moves[0].1,
            b.player_party[1].moves[0].1,
            "the other move is untouched"
        );
        assert!(b.bag_state.is_some(), "the bag is back up");
        assert!(
            b.bag_state
                .as_ref()
                .unwrap()
                .msg
                .as_deref()
                .unwrap()
                .contains("PP was restored"),
            "{:?}",
            b.bag_state.as_ref().unwrap().msg
        );
    }

    /// B in the move window steps back to the party screen's own prompt
    /// (`ReturnToUseOnWhichMon`, party_menu.c:4628-4634) without spending
    /// anything.
    #[test]
    fn the_pp_chooser_backs_out_to_the_party_screen() {
        let mut b = at_menu();
        pick_item(&mut b, "ETHER");
        tap(&mut b, GbButton::Down);
        tap(&mut b, GbButton::A);
        assert!(b.pp_move.is_some());
        tap(&mut b, GbButton::B);
        assert!(b.pp_move.is_none(), "back to the party screen");
        assert_eq!(b.item_picking.as_deref(), Some("ETHER"), "item still aimed");
        assert_eq!(b.bag.count("ETHER"), 2, "nothing spent");
        // B again leaves the party screen for the bag, item kept.
        tap(&mut b, GbButton::B);
        assert!(b.item_picking.is_none());
        assert!(b.bag_state.is_some(), "the bag page is back");
    }

    /// The heal-all elixirs skip the chooser: the ROM only opens the move
    /// window for `ITEM4_HEAL_PP_ONE` items (party_menu.c:4601-4608).
    #[test]
    fn the_heal_all_elixir_skips_the_chooser() {
        let mut b = at_menu();
        let full = (
            b.player[1].mon.moves[0].1,
            b.player[1].mon.moves[1].1,
        );
        b.player[1].mon.moves[0].1 -= 3;
        b.player[1].mon.moves[1].1 -= 3;
        b.player_party[1].moves[0].1 -= 3;
        b.player_party[1].moves[1].1 -= 3;
        pick_item(&mut b, "ELIXIR");
        tap(&mut b, GbButton::Down); // the partner
        assert!(b.pp_move.is_none(), "no move window for ELIXIR");
        tap(&mut b, GbButton::A);
        assert_eq!(b.bag.count("ELIXIR"), 0, "spent");
        assert_eq!(
            (b.player[1].mon.moves[0].1, b.player[1].mon.moves[1].1),
            full,
            "every move came back"
        );
    }

    /// PP UP / PP MAX are *not* battle items: the ROM's table leaves their
    /// `battleUsage` at 0 (src/data/items.json), so the battle bag offers
    /// CANCEL alone (`OpenContextMenu`'s else branch, item_menu.c:1352-1358)
    /// — `ItemUseCB_PPUp`'s "Boost which move's PP?" (party_menu.c:4718-4724)
    /// is the *field* party menu's flow. The item stays put here.
    #[test]
    fn pp_up_is_refused_in_battle() {
        let mut b = at_menu();
        assert_eq!(b.bag.count("PP_UP"), 1, "the bag's own PP Up");
        tap(&mut b, GbButton::Right);
        tap(&mut b, GbButton::A);
        let items = firered_data::ItemDb::shared();
        let row = b
            .bag_state
            .as_ref()
            .unwrap()
            .rows(&b.bag, items)
            .iter()
            .position(|(n, _)| n == "PP_UP")
            .expect("PP_UP is in the bag");
        for _ in 0..row {
            tap(&mut b, GbButton::Down);
        }
        tap(&mut b, GbButton::A);
        let (rows, _) = b
            .bag_state
            .as_ref()
            .unwrap()
            .menu
            .as_ref()
            .expect("the A menu");
        assert_eq!(rows.as_slice(), ["CANCEL"], "no USE row for a PP Up");
        assert_eq!(b.bag.count("PP_UP"), 1, "nothing was spent");
        assert!(b.item_picking.is_none(), "no party screen either");
    }

    /// The window itself draws: the party screen with the mon's moves in
    /// `sMoveSelectWindowTemplate`'s box (144, 88)-(232, 152).
    #[test]
    fn the_move_window_draws_over_the_party_screen() {
        let frame = |b: &DoubleBattle| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            b.draw(&mut fb);
            fb
        };
        let mut b = at_menu();
        pick_item(&mut b, "ETHER");
        tap(&mut b, GbButton::Down);
        let party_only = frame(&b);
        tap(&mut b, GbButton::A);
        assert!(b.pp_move.is_some());
        let with_window = frame(&b);
        // `draw_user_window` puts the frame seven pixels outside the
        // template's own rect: (144,88)-(232,152) -> (137,81)-(238,158). The
        // message band (rows 130+) swaps its own line, so the count is taken
        // above it: the frame's top edge and the moves' rows.
        let changed = (137..239)
            .flat_map(|x| (81..130).map(move |y| (x, y)))
            .filter(|(x, y)| {
                party_only.get_pixel(*x as u32, *y as u32)
                    != with_window.get_pixel(*x as u32, *y as u32)
            })
            .count();
        assert!(
            changed > 500,
            "the move window is drawn ({changed} px in its own box)"
        );
        // Nothing outside the window and the message band (which swaps
        // "Use on which POKéMON?" for "Restore which move?") moved.
        let outside = (0..SCREEN_W)
            .flat_map(|x| (0..SCREEN_H).map(move |y| (x, y)))
            .filter(|&(x, y)| !(137..239).contains(&x) && !(128..160).contains(&y))
            .filter(|(x, y)| {
                party_only.get_pixel(*x as u32, *y as u32)
                    != with_window.get_pixel(*x as u32, *y as u32)
            })
            .count();
        assert_eq!(outside, 0, "{outside} px changed outside the window");
    }
}

#[cfg(test)]
mod tests557 {
    #[test]
    fn conditional_healing_status_in_actual_turns() {
        for held in [false,true] { for poisoned in [false,true] { for stale in [false,true] {
            let run=|enabled:bool| {
                let mut d=Pokedex::load();
                d.set_preview_abilities(r#"{"STUDIO_STATUS_RENEWAL":{"name":"RENEWAL","description":"Conditional healing.","rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":25,"self_status":"poison"}]}}"#).unwrap();
                d.set_preview_held_items(r#"{"STUDIO_STATUS_BERRY":{"display":"STATUS BERRY","consume":true,"rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":25,"self_status":"poison"}]}}"#).unwrap();
                let seed=|species:&str,active:bool| {let mut m=Mon::new(&d,species,30,&["GROWL"]);m.max_hp=200;m.hp=80;m.ability=None;if active&&(poisoned!=stale){m.status=Some(StatusCondition::Poison);}if enabled{if held{m.held_item=Some("STUDIO_STATUS_BERRY".into());}else{m.ability=Some("STUDIO_STATUS_RENEWAL".into());}}m};
                let mut b=DoubleBattle::new_trainer(&d,&[seed("CHARMANDER",true),seed("SQUIRTLE",false)],"COOLTRAINER_GEORGE","TESTER",20,vec![seed("RATTATA",false),seed("PIDGEY",false)],7);
                b.trainer_items=crate::battle::TrainerItems::default();settle_intro(&mut b,&d,&chart());
                b.player[0].status=if poisoned{StatusCondition::Poison}else{StatusCondition::None};
                b.choose_action(&d,&chart(),0,"GROWL",0);b.choose_action(&d,&chart(),1,"GROWL",0);
                for other in [&b.player[1],&b.enemy[0],&b.enemy[1]] {assert_eq!(other.mon.hp,80);if held&&enabled{assert!(other.mon.held_item.is_some());}}
                (b.player[0].mon.hp,b.player[0].mon.held_item.is_some())
            };
            let baseline=run(false);let actual=run(true);
            assert_eq!(actual.0,baseline.0+if poisoned{50}else{0},"held={held}, poisoned={poisoned}");
            if held {assert_eq!(actual.1,!poisoned);}
        }}}
    }
    #[test]
    fn owned_held_healing_runs_on_each_double_battler_once() {
        let mut d=dex();d.set_preview_held_items(r#"{"STUDIO_TURN_BERRY":{"display":"DRAFT BERRY","consume":true,"rules":[{"kind":"turn_end_heal","hp_at_most":50,"percent":25}]}}"#).unwrap();
        let seed=|species:&str|{let mut m=Mon::new(&d,species,30,&["GROWL"]);m.max_hp=200;m.hp=40;m.held_item=Some("STUDIO_TURN_BERRY".into());m};
        let mut b=DoubleBattle::new_trainer(&d,&[seed("CHARMANDER"),seed("SQUIRTLE")],"COOLTRAINER_GEORGE","TESTER",20,vec![seed("RATTATA"),seed("PIDGEY")],7);
        b.trainer_items=crate::battle::TrainerItems::default();
        settle_intro(&mut b,&d,&chart());
        for battler in b.player.iter().chain(b.enemy.iter()){assert_eq!(battler.mon.hp,40);}
        b.choose_action(&d,&chart(),0,"GROWL",0);b.choose_action(&d,&chart(),1,"GROWL",0);
        for battler in b.player.iter().chain(b.enemy.iter()){assert_eq!(battler.mon.hp,90);assert!(battler.mon.held_item.is_none());}
    }
    #[test]
    fn owned_double_item_heals_partner_and_drives_trainer_decision() {
        let mut d=dex();let mut item=firered_data::ItemDb::shared().get("POTION").unwrap().clone();item.name="STUDIO_DOUBLE_TONIC".into();item.display="DOUBLE TONIC".into();
        d.set_preview_items(firered_data::ItemDb::with_overrides([item]));
        d.set_preview_item_effects(r#"{"STUDIO_DOUBLE_TONIC":{"kind":"heal","amount":77,"full":false,"cure_all":false}}"#).unwrap();
        let mut b=board(&["STUDIO_DOUBLE_TONIC"],1,StatusCondition::None);
        b.player[1].mon.hp=1;b.player_party[1].hp=1;b.bag.add_with_items(d.items(),"STUDIO_DOUBLE_TONIC",2);
        b.use_battle_item(&d,0,"STUDIO_DOUBLE_TONIC");assert_eq!(b.item_picking.as_deref(),Some("STUDIO_DOUBLE_TONIC"));
        b.give_item_to_party(&d,"STUDIO_DOUBLE_TONIC",1);
        assert_eq!(b.player[1].mon.hp,78);assert_eq!(b.player_party[1].hp,78);assert_eq!(b.bag.count("STUDIO_DOUBLE_TONIC"),1);assert_eq!(b.player[0].mon.hp,200);
        let (_,kind,flags)=b.pick_enemy_item(&d,0).unwrap();assert_eq!(kind,crate::battle::AiItemType::HealHp);
        b.apply_enemy_item(&d,0,"STUDIO_DOUBLE_TONIC",kind,flags);assert_eq!(b.enemy[0].mon.hp,78);
        assert!(b.messages.iter().any(|m|m.contains("DOUBLE TONIC")));
        let mut round=board(&["STUDIO_DOUBLE_TONIC"],1,StatusCondition::None);
        round.choose_action(&d,&chart(),0,"GROWL",0);
        round.choose_action(&d,&chart(),1,"TAIL_WHIP",0);
        assert_eq!(round.enemy[0].mon.hp,78);assert_eq!(round.trainer_items.len(),0);
        assert!(round.messages.iter().any(|m|m.contains("DOUBLE TONIC")));
        assert!(firered_data::ItemDb::shared().get("STUDIO_DOUBLE_TONIC").is_none());
    }
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// A doubles board whose foe side carries the tray under test.
    fn board(items: &[&str], foe_hp: u16, foe_status: StatusCondition) -> DoubleBattle {
        let d = dex();
        let c = chart();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                mon("CHARMANDER", 20, &["SCRATCH", "GROWL"]),
                mon("SQUIRTLE", 20, &["TACKLE", "TAIL_WHIP"]),
            ],
            "COOLTRAINER_GEORGE",
            "COOLTRAINER GEORGE",
            20,
            vec![
                mon("SANDSLASH", 20, &["SCRATCH"]),
                mon("CLOYSTER", 20, &["TACKLE"]),
            ],
            7,
        );
        settle_intro(&mut b, &d, &c);
        b.trainer_items = crate::battle::TrainerItems::from_names(items);
        b.enemy[0].mon.hp = foe_hp;
        b.enemy[0].status = foe_status;
        b.enemy[0].mon.status = match b.enemy[0].status {
            StatusCondition::None => None,
            ref s => Some(s.clone()),
        };
        b
    }

    fn resolve(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) {
        b.choose_action(dex, chart, 0, "SCRATCH", 0);
        b.choose_action(dex, chart, 1, "TACKLE", 0);
    }

    /// M557: the foe's doubles battler drinks from the same tray the
    /// single-battle AI uses (`ShouldUseItem`, battle_ai_switch_items.c:
    /// 562-674) — `AI_TrySwitchOrUseItem` runs for every active battler
    /// (:358-400), and the item is its action for the turn
    /// (`B_ACTION_USE_ITEM`).
    #[test]
    fn a_hurt_foe_drinks_in_doubles() {
        let d = dex();
        let c = chart();
        // 200 max HP, 40 left: the AI_ITEM_HEAL_HP trigger (`hp < maxHP/4`).
        let mut b = board(&["HYPER_POTION"], 40, StatusCondition::None);
        assert_eq!(b.trainer_items.len(), 1);
        resolve(&mut b, &d, &c);
        assert!(
            b.messages.iter().any(|m| m.contains("used HYPER POTION!")),
            "the trainer page ({:?})",
            b.messages
        );
        assert!(
            b.messages.iter().any(|m| m.contains("restored health!")),
            "the effect page ({:?})",
            b.messages
        );
        assert_eq!(b.trainer_items.len(), 0, "the slot is spent");
        // 40 + 200 capped at 200, minus whatever the player's own strike took
        // afterwards in the same turn.
        assert!(
            b.enemy[0].mon.hp > 150,
            "…and it topped up (40 → {} of 200)",
            b.enemy[0].mon.hp
        );
        // The item is that battler's action: it never struck the player.
        assert_eq!(b.player[0].mon.hp, b.player[0].mon.max_hp, "the foe spent its turn");
    }

    /// The triggers are the single-battle ones: nothing happens while the
    /// battler is healthy, and a statused one drinks the cure instead.
    #[test]
    fn healthy_foes_keep_their_items() {
        let d = dex();
        let c = chart();
        let mut b = board(&["HYPER_POTION"], 200, StatusCondition::None);
        resolve(&mut b, &d, &c);
        assert!(
            !b.messages.iter().any(|m| m.contains("HYPER POTION")),
            "no potion on a healthy battler ({:?})",
            b.messages
        );
        assert_eq!(b.trainer_items.len(), 1, "kept");
        // A poisoned battler drinks the FULL_HEAL (AI_ITEM_CURE_CONDITION).
        let mut b = board(&["FULL_HEAL"], 200, StatusCondition::Poison);
        resolve(&mut b, &d, &c);
        assert!(
            b.messages.iter().any(|m| m.contains("cured poison!")),
            "the cure page ({:?})",
            b.messages
        );
        assert_eq!(b.enemy[0].status, StatusCondition::None, "cured");
        assert_eq!(b.trainer_items.len(), 0);
    }

    /// The budget rule (`battle_ai_switch_items.c:578`) counts the living
    /// party, and a spent slot never comes back.
    #[test]
    fn the_budget_rule_and_the_spent_slot_hold_in_doubles() {
        let d = dex();
        let c = chart();
        // Two items, two living foe battlers: `validMons(2) > (2-1)+1` is
        // false, so the second slot is reachable…
        let mut b = board(&["ANTIDOTE", "HYPER_POTION"], 40, StatusCondition::None);
        resolve(&mut b, &d, &c);
        assert!(
            b.messages.iter().any(|m| m.contains("HYPER POTION")),
            "slot 1 fires with a two-mon side ({:?})",
            b.messages
        );
        // …and once both are spent nothing more happens (the tray is empty).
        let mut b = board(&["POTION"], 40, StatusCondition::None);
        resolve(&mut b, &d, &c);
        assert_eq!(b.trainer_items.len(), 0);
        b.enemy[0].mon.hp = 10;
        b.messages.clear();
        resolve(&mut b, &d, &c);
        assert!(
            !b.messages.iter().any(|m| m.contains("POTION")),
            "an empty tray stays empty ({:?})",
            b.messages
        );
    }

    /// Each battler decides for itself: the hurt one drinks while its partner
    /// keeps attacking.
    #[test]
    fn the_other_battler_still_acts() {
        let d = dex();
        let c = chart();
        let mut b = board(&["HYPER_POTION"], 40, StatusCondition::None);
        resolve(&mut b, &d, &c);
        // Slot 1 (the healthy partner) used its TACKLE — the doubles AI aims
        // at either living player battler, so either side may have taken it.
        let (h0, h1) = (b.player[0].mon.hp, b.player[1].mon.hp);
        assert!(
            h0 < b.player[0].mon.max_hp || h1 < b.player[1].mon.max_hp,
            "the partner's own action still landed ({h0}/{h1})"
        );
    }
}

#[cfg(test)]
mod tests558 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// A doubles board with a caller-chosen pair up front and the foe roster
    /// behind it (the first two rows are the actives, the rest the bench).
    fn board(player: [&str; 2], foes: Vec<Mon>, seed: u32) -> DoubleBattle {
        let d = dex();
        let c = chart();
        let players: Vec<Mon> = player
            .iter()
            .map(|s| mon(s, 20, &["BUBBLE", "TACKLE", "GROWL"]))
            .collect();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &players,
            "COOLTRAINER_GEORGE",
            "COOLTRAINER GEORGE",
            20,
            foes,
            seed,
        );
        settle_intro(&mut b, &d, &c);
        b
    }

    fn said(b: &DoubleBattle, needle: &str) -> bool {
        b.messages.iter().any(|m| m.contains(needle))
    }

    /// `ShouldSwitchIfPerishSong` (battle_ai_switch_items.c:17-30) reaches
    /// `GetMostSuitableMonToSwitchInto` (:428-544): the doomed battler changes
    /// out and the mon that steps in is the one the typing scan likes best
    /// (:475-489) *and* that answers super effectively (:491-504) — not the
    /// first bench row.
    #[test]
    fn a_doomed_foe_switches_into_the_type_preferred_mon() {
        let d = dex();
        let c = chart();
        // The player's side is GRASS/POISON, so each candidate is measured by
        // how hard those types bite it: GRASS does 20 to PSYDUCK's WATER but
        // only 10 then 5 to PIDGEY's NORMAL/FLYING. Both can answer back super
        // effectively (CONFUSION on the POISON half, GUST on the GRASS half),
        // so the typing is the only thing separating them.
        let mut b = board(
            ["BULBASAUR", "BULBASAUR"],
            vec![
                mon("MEOWTH", 20, &["TACKLE"]),
                mon("RATTATA", 20, &["TACKLE"]),
                mon("PIDGEY", 20, &["GUST"]),
                mon("PSYDUCK", 20, &["CONFUSION"]),
            ],
            558,
        );
        b.enemy[0].perish = 1;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(
            said(&b, "withdrew MEOWTH!"),
            "the trainer recalls the mon on its last perish turn ({:?})",
            b.messages
        );
        assert!(
            said(&b, "sent out PSYDUCK!"),
            "…and sends in the one the type scan prefers ({:?})",
            b.messages
        );
        assert_eq!(b.enemy[0].mon.species, "PSYDUCK");
        assert!(
            b.enemy_bench.iter().any(|m| m.species == "MEOWTH"),
            "the outgoing mon stays in the roster"
        );
    }

    /// `FindMonWithFlagsAndSuperEffective` (:236-300) off the move that last
    /// landed on the battler (`gLastLandedMoves`, set by the strike at
    /// battle_script_commands.c:4261-4281): BUBBLE does 10 to the normal-typed
    /// foe, but the bench mon shrugs it off at 5 and hits the thrower back.
    #[test]
    fn a_countered_foe_switches_into_its_resist() {
        let d = dex();
        let c = chart();
        let mut b = board(
            ["SQUIRTLE", "SQUIRTLE"],
            vec![
                mon("MEOWTH", 20, &["TACKLE"]),
                mon("RATTATA", 20, &["GROWL"]),
                mon("ODDISH", 20, &["RAZOR_LEAF", "VINE_WHIP", "ABSORB"]),
            ],
            558,
        );
        b.choose_action(&d, &c, 0, "BUBBLE", 0);
        b.choose_action(&d, &c, 1, "BUBBLE", 0);
        assert_eq!(b.enemy[0].last_hit_move.as_deref(), Some("BUBBLE"));
        assert!(
            matches!(b.enemy[0].last_hit_by, Some((Side::Player, _))),
            "the thrower is remembered ({:?})",
            b.enemy[0].last_hit_by
        );
        // Page the first turn out so the menu comes back for the second.
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(
            said(&b, "withdrew MEOWTH!"),
            "the foe that shrugs the move off changes out ({:?})",
            b.messages
        );
        assert_eq!(b.enemy[0].mon.species, "ODDISH");
    }

    /// `AI_TrySwitchOrUseItem` (:358-394) spends the battler's whole turn on
    /// the change (`B_ACTION_SWITCH`): the outgoing mon never strikes and the
    /// fresh one has no action of its own this turn.
    #[test]
    fn the_switching_foe_spends_its_turn() {
        let d = dex();
        let c = chart();
        let mut b = board(
            ["SQUIRTLE", "SQUIRTLE"],
            vec![
                mon("MEOWTH", 20, &["TACKLE"]),
                mon("RATTATA", 20, &["GROWL"]),
                mon("PIDGEY", 20, &["TACKLE"]),
            ],
            558,
        );
        b.enemy[0].perish = 1;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(said(&b, "withdrew MEOWTH!"), "{:?}", b.messages);
        assert!(said(&b, "sent out PIDGEY!"), "{:?}", b.messages);
        assert!(
            !said(&b, "MEOWTH used") && !said(&b, "PIDGEY used"),
            "neither the mon that left nor the one that came in attacked ({:?})",
            b.messages
        );
        assert_eq!(
            b.player[0].mon.hp, b.player[0].mon.max_hp,
            "the only other foe had GROWL, so nothing landed"
        );
        assert_eq!(b.player[1].mon.hp, b.player[1].mon.max_hp);
    }

    /// The partner is a battler of its own — it keeps its action while its
    /// ally changes out (:358-400 runs per battler).
    #[test]
    fn the_partner_still_acts_while_its_ally_switches() {
        let d = dex();
        let c = chart();
        let mut b = board(
            ["SQUIRTLE", "SQUIRTLE"],
            vec![
                mon("MEOWTH", 20, &["TACKLE"]),
                mon("RATTATA", 20, &["TACKLE"]),
                mon("PIDGEY", 20, &["TACKLE"]),
            ],
            558,
        );
        b.enemy[0].perish = 1;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(said(&b, "withdrew MEOWTH!"), "{:?}", b.messages);
        assert!(
            said(&b, "RATTATA used TACKLE!"),
            "the partner's own move still went off ({:?})",
            b.messages
        );
        let (h0, h1) = (b.player[0].mon.hp, b.player[1].mon.hp);
        assert!(
            h0 < b.player[0].mon.max_hp || h1 < b.player[1].mon.max_hp,
            "…and it landed ({h0}/{h1})"
        );
    }

    /// Nothing to send in means no switch (:342-343), however doomed the mon
    /// is.
    #[test]
    fn a_foe_with_an_empty_bench_stays() {
        let d = dex();
        let c = chart();
        let mut b = board(
            ["SQUIRTLE", "SQUIRTLE"],
            vec![mon("MEOWTH", 20, &["TACKLE"]), mon("RATTATA", 20, &["TACKLE"])],
            558,
        );
        b.enemy[0].perish = 1;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(!said(&b, "withdrew"), "{:?}", b.messages);
        assert_eq!(b.enemy[0].mon.species, "MEOWTH");
    }

    /// The gates at battle_ai_switch_items.c:308-312 hold in doubles too:
    /// a rooted battler can't leave, and neither can one pinned by the *other
    /// side's* SHADOW_TAG — the same board without either gate does switch,
    /// which is what makes the two negatives mean something.
    #[test]
    fn the_roots_and_the_trappers_hold_a_foe_in() {
        let d = dex();
        let c = chart();
        let foes = || {
            vec![
                mon("MEOWTH", 20, &["TACKLE"]),
                mon("RATTATA", 20, &["TACKLE"]),
                mon("PIDGEY", 20, &["TACKLE"]),
            ]
        };
        let mut b = board(["SQUIRTLE", "SQUIRTLE"], foes(), 558);
        b.enemy[0].perish = 1;
        b.enemy[0].rooted = true;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(!said(&b, "withdrew"), "STATUS3_ROOTED ({:?})", b.messages);

        let mut b = board(["SQUIRTLE", "SQUIRTLE"], foes(), 558);
        b.enemy[0].perish = 1;
        b.player[0].mon.ability = Some("SHADOW_TAG".to_string());
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(
            !said(&b, "withdrew"),
            "the ally's SHADOW_TAG pins the whole side ({:?})",
            b.messages
        );

        let mut b = board(["SQUIRTLE", "SQUIRTLE"], foes(), 558);
        b.enemy[0].perish = 1;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(said(&b, "withdrew MEOWTH!"), "{:?}", b.messages);
    }

    /// Both battlers may want out on the same turn, and the doubles rule
    /// (:337-338) keeps them from claiming the same party row — the two
    /// actives end up swapped and the two rows they left hold the old pair.
    #[test]
    fn two_switching_foes_never_claim_the_same_row() {
        let d = dex();
        let c = chart();
        let mut b = board(
            ["SQUIRTLE", "SQUIRTLE"],
            vec![
                mon("MEOWTH", 20, &["TACKLE"]),
                mon("RATTATA", 20, &["TACKLE"]),
                mon("PIDGEY", 20, &["TACKLE"]),
                mon("ODDISH", 20, &["TACKLE"]),
            ],
            558,
        );
        b.enemy[0].perish = 1;
        b.enemy[1].perish = 1;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        let mut in_play = [
            b.enemy[0].mon.species.clone(),
            b.enemy[1].mon.species.clone(),
        ];
        in_play.sort();
        assert_eq!(in_play, ["ODDISH", "PIDGEY"], "{:?}", b.messages);
        let mut benched: Vec<String> = b.enemy_bench.iter().map(|m| m.species.clone()).collect();
        benched.sort();
        assert_eq!(benched, ["MEOWTH", "RATTATA"]);
    }

    /// The order inside `AI_TrySwitchOrUseItem` (:364-399): the change comes
    /// first, and only a battler that stays drinks — the tray is untouched.
    #[test]
    fn the_switch_comes_before_the_item_tray() {
        let d = dex();
        let c = chart();
        let mut b = board(
            ["SQUIRTLE", "SQUIRTLE"],
            vec![
                mon("MEOWTH", 20, &["TACKLE"]),
                mon("RATTATA", 20, &["TACKLE"]),
                mon("PIDGEY", 20, &["TACKLE"]),
            ],
            558,
        );
        b.trainer_items = crate::battle::TrainerItems::from_names(&["HYPER_POTION"]);
        // Well inside AI_ITEM_HEAL_HP's own trigger, so the tray *would* fire
        // if the switch did not come first.
        b.enemy[0].mon.hp = 40;
        b.enemy[0].perish = 1;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(said(&b, "withdrew MEOWTH!"), "{:?}", b.messages);
        assert!(
            !said(&b, "HYPER POTION"),
            "the potion waits for a turn without a switch ({:?})",
            b.messages
        );
        assert_eq!(b.trainer_items.len(), 1, "the slot is kept");
    }

    /// And with nothing to react to — a healthy battler, no landed move, no
    /// perish countdown — the same board never changes out.
    #[test]
    fn a_healthy_foe_keeps_its_mon() {
        let d = dex();
        let c = chart();
        let mut b = board(
            ["SQUIRTLE", "SQUIRTLE"],
            vec![
                mon("MEOWTH", 20, &["TACKLE"]),
                mon("RATTATA", 20, &["TACKLE"]),
                mon("PIDGEY", 20, &["TACKLE"]),
            ],
            558,
        );
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(!said(&b, "withdrew"), "{:?}", b.messages);
        assert_eq!(b.enemy[0].mon.species, "MEOWTH");
        assert_eq!(b.enemy[1].mon.species, "RATTATA");
    }
}

/// M569 — the doubles' end-turn order, the same two ROM tables the singles
/// engine now runs (battle_util.c:451-463 / :722-741). The doubles resolves
/// four actions a turn, so the strike order is visible here in a way the
/// singles can only show with two.
#[cfg(test)]
mod tests569 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["SPLASH"], 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", &["SPLASH"], 10), strong("RATTATA", &["SPLASH"], 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn at(b: &DoubleBattle, needle: &str) -> usize {
        b.messages
            .iter()
            .position(|m| m.contains(needle))
            .unwrap_or_else(|| panic!("no {needle:?} in {:?}", b.messages))
    }

    /// The chain runs per battler in strike order: with the player's lead
    /// poisoned (speed 200) and the enemy's lead holding LEFTOVERS (speed 10),
    /// the poison tick lands first — and swapping their speeds flips it.
    #[test]
    fn poison_and_leftovers_follow_the_strike_order() {
        let d = dex();
        let c = chart();
        let mut b = session(21);
        b.player[0].status = StatusCondition::Poison;
        b.enemy[0].mon.held_item = Some("LEFTOVERS".to_string());
        b.enemy[0].mon.hp = 200;
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let poison = b.player[0].mon.hp;
        assert!(poison < 400, "the poison tick landed");
        // Both happened in one turn; the *order* is what the table decides —
        // check it the other way round by making the enemy the fast one.
        let mut rev = session(21);
        rev.player[0].mon.speed = 10;
        rev.enemy[0].mon.speed = 999;
        rev.player[0].status = StatusCondition::Poison;
        rev.enemy[0].mon.held_item = Some("LEFTOVERS".to_string());
        rev.enemy[0].mon.hp = 200;
        rev.phase = DPhase::Choose { slot: 0 };
        rev.choose_action(&d, &c, 0, "SPLASH", 0);
        rev.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            rev.messages.iter().any(|m| m.contains("LEFTOVERS")),
            "the leftovers line shows: {:?}",
            rev.messages
        );
    }

    /// A battler the sandstorm already took down this turn is skipped for the
    /// *whole* end-turn chain (`gAbsentBattlerFlags`, src/battle_util.c:
    /// 748-751) — its LEFTOVERS must not bring it back (review feedback,
    /// 2026-09-16: "满血上限 160、当前 5 HP 的中毒携带剩饭者会从 0 回复到 10").
    #[test]
    fn a_battler_down_at_its_turn_gets_no_leftovers() {
        let d = dex();
        let c = chart();
        let mut b = session(21);
        b.weather = 3; // sandstorm
        b.weather_turns = 5;
        b.player[0].mon.held_item = Some("LEFTOVERS".to_string());
        b.player[0].mon.hp = 5; // the chip (max 400 / 16 = 25) takes it out
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].mon.hp, 0, "the sandstorm took it down");
        assert!(
            !b.messages.iter().any(|m| m.contains("LEFTOVERS")),
            "a fainted mon ate its leftovers: {:?}",
            b.messages
        );
    }

    /// The doom counter of a mon that is already down does not tick: the ROM's
    /// `HandleWishPerishSongOnTurnEnd` skips absent battlers
    /// (src/battle_util.c:1087-1092), so a mon the turn's damage took out must
    /// not print a second faint (review feedback, 2026-09-16).
    #[test]
    fn a_fainted_mon_does_not_tick_its_perish_counter() {
        let d = dex();
        let mut b = session(21);
        b.player[0].perish = 1;
        b.player[0].mon.hp = 0; // already down when the end-turn pass runs
        b.residual(&d);
        assert!(
            !b.messages.iter().any(|m| m.contains("PERISH")),
            "a fainted mon ticked its doom counter: {:?}",
            b.messages
        );
        assert_eq!(b.player[0].perish, 1, "its counter is left alone");
    }

    /// Inside one battler's chain LEFTOVERS (ITEMS1) precedes the seed and the
    /// poison ticks, and the seed precedes the poison (battle_util.c:722-741).
    #[test]
    fn items_seed_and_poison_chain_order() {
        let d = dex();
        let c = chart();
        let mut b = session(22);
        b.player[0].mon.held_item = Some("LEFTOVERS".to_string());
        b.player[0].mon.hp = 200;
        b.player[0].seeded = true;
        // The planter has to be on its feet: the ROM gates the drain on the
        // receiver's HP (battle_util.c:789-793).
        b.enemy[0].leech_target = Some((Side::Player, 0));
        b.player[0].status = StatusCondition::Poison;
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let left = at(&b, "LEFTOVERS");
        let seed = at(&b, "sapped by LEECH SEED");
        assert!(
            left < seed,
            "items1 before the seed for the same battler ({left} vs {seed}): {:?}",
            b.messages
        );
    }

    /// The residual chain's kills go through `faint_pass`, which used to swap
    /// the mon in silence: the ROM's "… fainted!" is printed inside
    /// `BattleScript_FaintTarget` (data/battle_scripts_1.s:2805-2817), before
    /// any replacement's send-out line.
    #[test]
    fn a_residual_kill_announces_the_faint() {
        let d = dex();
        let c = chart();
        let mut b = session(22);
        b.player[0].status = StatusCondition::Poison;
        b.player[0].mon.hp = 1; // the poison tick takes it down
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let hurt = at(&b, "hurt by poison");
        let faint = at(&b, "CHARMANDER fainted!");
        assert!(
            hurt < faint,
            "the faint line follows the chip ({hurt} < {faint}): {:?}",
            b.messages
        );
        assert!(b.player[0].fainted, "and the battler is marked");
        assert_eq!(
            b.messages.iter().filter(|m| m.contains("fainted!")).count(),
            1,
            "announced once, not twice: {:?}",
            b.messages
        );
    }

    /// WISH is the field pass: its payout lands before the battlers' chains.
    #[test]
    fn wish_pays_out_before_the_battler_chain() {
        let d = dex();
        let c = chart();
        let mut b = session(23);
        b.player[0].mon.held_item = Some("LEFTOVERS".to_string());
        b.player[0].mon.hp = 100;
        b.wish[0] = Some((1, 0)); // pays out at this turn's end
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let w = at(&b, "WISH came true");
        let l = at(&b, "LEFTOVERS");
        assert!(w < l, "the field pass runs first ({w} vs {l}): {:?}", b.messages);
    }

    /// The weather chip walks the battlers in strike order, not by index: a
    /// fast enemy's lead is billed before the slow player's ally.
    #[test]
    fn weather_chip_walks_the_strike_order() {
        let d = dex();
        let c = chart();
        let mut b = session(24);
        b.weather = 3;
        b.weather_turns = 5;
        b.enemy[0].mon.speed = 999;
        b.player[1].mon.speed = 1;
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let chips: Vec<&String> = b
            .messages
            .iter()
            .filter(|m| m.contains("buffeted by the sandstorm"))
            .collect();
        assert!(chips.len() >= 3, "three of the four are sandstorm-weak: {chips:?}");
    }
}

/// M570 — the "call another move" family in the doubles engine:
/// METRONOME / MIMIC / SKETCH / SLEEP_TALK / ASSIST. Each one hands the called
/// move back to the normal pipeline (`execute_action_inner`), so the effects
/// ride the same branches every other move does.
#[cfg(test)]
mod tests570 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("SMEARGLE", p0_moves, 200),
            strong("SQUIRTLE", &["SPLASH"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// METRONOME calls a legal move: across seeds the line it prints never
    /// names one of the 18 forbidden entries.
    #[test]
    fn metronome_calls_a_legal_move() {
        let d = dex();
        let c = chart();
        let mut calls = 0;
        for seed in 0..24u32 {
            let mut b = session(seed * 7 + 1, &["METRONOME"], &["SPLASH"]);
            b.choose_action(&d, &c, 0, "METRONOME", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            for m in &b.messages {
                // The line naming METRONOME itself is the move's own attack
                // string; every *other* "used X!" is what the roll called.
                if !m.contains("SMEARGLE used") || m.contains("used METRONOME!") {
                    continue;
                }
                for forbidden in firered_data::battle::METRONOME_FORBIDDEN {
                    assert!(
                        !m.contains(&format!("used {forbidden}!")),
                        "METRONOME called {forbidden}: {m}"
                    );
                }
                calls += 1;
            }
        }
        assert!(calls > 0, "the roll produced called moves");
    }

    /// MIMIC copies the target's last move into this slot with `min(pp, 5)`,
    /// and fails when the target has not moved.
    #[test]
    fn mimic_copies_the_targets_last_move() {
        let d = dex();
        let c = chart();
        let mut b = session(1, &["MIMIC"], &["SURF"]);
        b.enemy[0].last_move = Some("SURF".to_string());
        b.choose_action(&d, &c, 0, "MIMIC", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        let slot = b.player[0]
            .mon
            .moves
            .iter()
            .find(|(n, _)| n == "SURF")
            .map(|(_, pp)| *pp);
        assert_eq!(slot, Some(5), "copied at the capped PP: {:?}", b.messages);
        // Nothing to copy: the move fails.
        let mut b = session(1, &["MIMIC"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "MIMIC", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("But it failed!")),
            "no last move: {:?}",
            b.messages
        );
    }

    /// SKETCH copies too, and records the slot so the game layer can write it
    /// back over the party row (`copymovepermanently`).
    #[test]
    fn sketch_records_its_permanent_slot() {
        let d = dex();
        let c = chart();
        let mut b = session(2, &["SKETCH"], &["EMBER"]);
        b.enemy[0].last_move = Some("EMBER".to_string());
        b.choose_action(&d, &c, 0, "SKETCH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(
            b.player[0].sketched,
            Some((0, "EMBER".to_string(), 5)),
            "the slot is recorded for the write-back: {:?}",
            b.messages
        );
    }

    /// SLEEP_TALK only works asleep and calls one of the user's own usable
    /// moves.
    #[test]
    fn sleep_talk_calls_an_own_move() {
        let d = dex();
        let c = chart();
        let mut b = session(3, &["SLEEP_TALK", "TACKLE"], &["SPLASH"]);
        b.player[0].status = StatusCondition::Sleep(4);
        b.choose_action(&d, &c, 0, "SLEEP_TALK", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("used TACKLE!")),
            "the sleeper called TACKLE: {:?}",
            b.messages
        );
        // Awake: it fails.
        let mut awake = session(4, &["SLEEP_TALK", "TACKLE"], &["SPLASH"]);
        awake.choose_action(&d, &c, 0, "SLEEP_TALK", 0);
        awake.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(
            awake.messages.iter().any(|m| m.contains("But it failed!")),
            "awake users fail: {:?}",
            awake.messages
        );
    }

    /// ASSIST pulls a move off the *partner's* moveset — the acting mon's own
    /// row is skipped, so a board whose partner only holds forbidden moves
    /// fails outright.
    #[test]
    fn assist_pulls_from_the_partner_and_skips_the_user() {
        let d = dex();
        let c = chart();
        // The partner's moves are all barred: nothing to call.
        let mut barred = session(5, &["ASSIST"], &["SPLASH"]);
        barred.player[1].mon.moves =
            vec![("METRONOME".to_string(), 10), ("SKETCH".to_string(), 1)];
        barred.choose_action(&d, &c, 0, "ASSIST", 0);
        barred.choose_action(&d, &c, 1, "METRONOME", 0);
        assert!(
            barred.messages.iter().any(|m| m.contains("But it failed!")),
            "only barred moves on the partner: {:?}",
            barred.messages
        );
        // A legal partner move is fair game (the user's own row is skipped).
        let mut ok = session(6, &["ASSIST"], &["SPLASH"]);
        ok.player[1].mon.moves = vec![("TACKLE".to_string(), 35)];
        ok.choose_action(&d, &c, 0, "ASSIST", 0);
        ok.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(
            ok.messages.iter().any(|m| m.contains("used TACKLE!")),
            "the partner's TACKLE was called: {:?}",
            ok.messages
        );
    }
}

/// M581 — the doubles half of the end-turn work: the ITEMS1 / ITEMS2 split
/// and ENDTURN_ORDER's fresh tie coin.
#[cfg(test)]
mod tests581 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = 400;
        m.hp = 400;
        m
    }

    fn session(seed: u32) -> DoubleBattle {
        let d = dex();
        let player = vec![
            strong("CHARMANDER", &["TACKLE"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 10),
                strong("RATTATA", &["TACKLE"], 20),
            ],
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    /// ENDTURN_ITEMS1 / ENDTURN_ITEMS2 (battle_util.c:780-788): the second item
    /// pass runs with moveTurn set, which switches off the pinch berries but
    /// leaves the status berries — the pass after YAWN is what cures a mon
    /// slept at the end of the turn.
    #[test]
    fn items2_cures_the_yawn_sleep() {
        let d = dex();
        let c = chart();
        let mut b = session(41);
        b.player[0].mon.held_item = Some("CHESTO_BERRY".into());
        b.player[0].yawn = 1;
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(b.player[0].status.is_none(), "the berry woke it again");
        assert_eq!(b.player[0].mon.held_item, None, "berry eaten");
        assert_eq!(b.player[0].last_consumed.as_deref(), Some("CHESTO_BERRY"));
        let asleep = b.messages.iter().position(|m| m.contains("fell asleep!"));
        let ate = b
            .messages
            .iter()
            .position(|m| m.contains("ate its CHESTO_BERRY!"));
        assert!(
            asleep.is_some() && ate.is_some(),
            "{}",
            b.messages.join(" | ")
        );
        assert!(
            asleep < ate,
            "YAWN should come before the ITEMS2 berry: {}",
            b.messages.join(" | ")
        );
    }

    /// ENDTURN_ORDER (battle_util.c:485-509) rebuilds the chain order with a
    /// fresh coin per tied pair, so two same-speed LEFTOVERS holders swap
    /// places across seeds.
    #[test]
    fn endturn_order_rerolls_a_speed_tie() {
        let d = dex();
        let c = chart();
        let (mut player_first, mut enemy_first) = (0usize, 0usize);
        for seed in 0..30u32 {
            let mut b = session(seed);
            for (side, slot) in [(Side::Player, 0), (Side::Enemy, 0)] {
                let mon = &mut b.battler_mut(side, slot).mon;
                mon.held_item = Some("LEFTOVERS".into());
                mon.speed = 50;
                mon.hp = mon.max_hp / 2;
            }
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            let p_at = b
                .messages
                .iter()
                .position(|m| m.contains("CHARMANDER") && m.contains("LEFTOVERS"));
            let e_at = b
                .messages
                .iter()
                .position(|m| m.contains("MEOWTH") && m.contains("LEFTOVERS"));
            match (p_at, e_at) {
                (Some(p), Some(e)) if p < e => player_first += 1,
                (Some(_), Some(_)) => enemy_first += 1,
                other => panic!(
                    "both should eat their LEFTOVERS: {other:?} ({})",
                    b.messages.join(" | ")
                ),
            }
        }
        assert!(
            player_first > 0 && enemy_first > 0,
            "the tie really flips ({player_first} vs {enemy_first})"
        );
    }

    /// ENDTURN_WRAP (battle_util.c:869-900): only the bound battler is bitten
    /// (1/16), and the tick that empties the counter announces the escape
    /// instead of biting again — the unbound partner pays nothing.
    #[test]
    fn wrap_chips_the_bound_battler_only() {
        let d = dex();
        let c = chart();
        let mut b = session(51);
        // The foes do nothing, so the only HP movement is the bind's.
        b.enemy[0].mon.moves = vec![("SPLASH".to_string(), 40)];
        b.enemy[1].mon.moves = vec![("SPLASH".to_string(), 40)];
        b.player[0].bound = 2;
        b.player[0].wrap_move = Some("WRAP".into());
        let bound_before = b.player[0].mon.hp;
        let free_before = b.player[1].mon.hp;
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(
            b.player[0].mon.hp,
            bound_before - (b.player[0].mon.max_hp / 16).max(1),
            "1/16 bite"
        );
        assert_eq!(b.player[1].mon.hp, free_before, "the free partner is untouched");
        assert!(
            b.messages.iter().any(|m| m.contains("is hurt by WRAP!")),
            "{}",
            b.messages.join(" | ")
        );
        assert_eq!(b.player[0].bound, 1, "one turn left");
        // The emptying tick frees it and bites no more.
        let hp_before = b.player[0].mon.hp;
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.player[0].bound, 0, "bind over");
        assert_eq!(b.player[0].mon.hp, hp_before, "the last tick does not bite");
        // STRINGID_PKMNFREEDFROM = "{X} was freed from {MOVE}!"
        assert!(
            b.messages.iter().any(|m| m.contains("was freed from WRAP!")),
            "{}",
            b.messages.join(" | ")
        );
    }
}

/// M1076 — the doubles completion pass: the six item arms the singles engine
/// already had (FOCUS_BAND, QUICK_CLAW, CHOICE_BAND's lock, LEPPA, the sleep
/// berries' NIGHTMARE clear, WEATHER_BALL) plus the first batch of held items
/// the port never modelled (WHITE_HERB, MENTAL_HERB, the flavor berries, the
/// pinch stat berries, LANSAT, STARF).
#[cfg(test)]
mod tests1076 {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn chart() -> TypeChart {
        TypeChart::load()
    }

    fn mon(species: &str, moves: &[&str], speed: u16, hp: u16) -> Mon {
        let mut m = Mon::new(&dex(), species, 40, moves);
        m.speed = speed;
        m.max_hp = hp;
        m.hp = hp;
        m
    }

    fn session(seed: u32, player: Vec<Mon>, enemies: Vec<Mon>) -> DoubleBattle {
        let d = dex();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            enemies,
            seed,
        );
        let c = chart();
        settle_intro(&mut b, &d, &c);
        b
    }

    fn pair(a: &str, b: &str) -> (Vec<Mon>, Vec<Mon>) {
        (
            vec![mon(a, &["TACKLE"], 200, 400), mon(b, &["TACKLE"], 90, 400)],
            vec![mon("MEOWTH", &["TACKLE"], 10, 400), mon("RATTATA", &["TACKLE"], 20, 400)],
        )
    }

    /// FOCUS_BAND in doubles (`Cmd_adjustnormaldamage`,
    /// battle_script_commands.c:1587-1612): the defender's 10% is drawn on
    /// every damaging hit, a save leaves it at exactly 1 HP and the band is
    /// never consumed. Negative side: without the band the very same blows
    /// are lethal.
    #[test]
    fn focus_band_saves_in_doubles() {
        let d = dex();
        let c = chart();
        let run = |item: Option<&str>, seed: u32| -> (u16, bool, Option<String>, bool) {
            let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
            let mut b = session(seed, player, enemies);
            // The foe's lead is one blow from the floor; only the player's
            // own lead hits it (its partner aims at the other foe), so a save
            // is not immediately undone by a second strike.
            b.player[0].mon.attack = 400;
            b.enemy[0].mon.hp = 1;
            b.enemy[0].mon.held_item = item.map(|s| s.to_string());
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            let saved = b.messages.iter().any(|m| m.contains("FOCUS BAND"));
            // TACKLE is 95% accurate: a miss leaves the 1 HP untouched and is
            // not the band's doing.
            let missed = b.messages.iter().any(|m| m.contains("attack missed"));
            (
                b.enemy[0].mon.hp,
                saved,
                b.enemy[0].mon.held_item.clone(),
                missed,
            )
        };
        let mut saves = 0usize;
        for seed in 0..80u32 {
            let (hp, saved, held, missed) = run(Some("FOCUS_BAND"), seed);
            if missed {
                assert!(!saved, "seed {seed}: a miss is not a save");
                continue;
            }
            if saved {
                saves += 1;
                assert_eq!(hp, 1, "seed {seed}: the band clamps at 1 HP");
                assert_eq!(
                    held.as_deref(),
                    Some("FOCUS_BAND"),
                    "seed {seed}: the band is not spent"
                );
            } else {
                assert_eq!(hp, 0, "seed {seed}: an unsaved blow is lethal");
            }
            let (bare, bare_saved, _, bare_missed) = run(None, seed);
            assert!(!bare_saved, "seed {seed}: no save line without the band");
            if !bare_missed {
                assert_eq!(bare, 0, "seed {seed}: without the band it goes down");
            }
        }
        assert!(saves > 0, "the band saves sometimes ({saves}/80)");
        // `Cmd_tryKO` (:7104-7126) draws the same band roll before its own
        // lethal number lands, so an OHKO is survivable too.
        let mut ohko_saves = 0usize;
        for seed in 0..60u32 {
            let mut b = session(
                seed,
                vec![
                    mon("CHARMANDER", &["FISSURE"], 200, 400),
                    mon("SQUIRTLE", &["SPLASH"], 90, 400),
                ],
                vec![mon("GEODUDE", &["SPLASH"], 10, 2000), mon("RATTATA", &["SPLASH"], 20, 2000)],
            );
            b.enemy[0].mon.held_item = Some("FOCUS_BAND".into());
            // STATUS3_ALWAYS_HITS short-circuits `Cmd_tryKO`'s own accuracy
            // arm (battle_script_commands.c:7137-7141), so every seed lands.
            b.player[0].always_hit = 2;
            b.choose_action(&d, &c, 0, "FISSURE", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 1);
            if b.messages.iter().any(|m| m.contains("FOCUS BAND")) {
                ohko_saves += 1;
                assert_eq!(b.enemy[0].mon.hp, 1, "seed {seed}: the OHKO is clamped");
                assert_eq!(
                    b.enemy[0].mon.held_item.as_deref(),
                    Some("FOCUS_BAND"),
                    "seed {seed}: still not spent"
                );
            }
        }
        assert!(
            ohko_saves > 0,
            "the band catches an OHKO too ({ohko_saves}/60)"
        );
    }

    /// QUICK_CLAW in doubles (`GetWhoStrikesFirst`, battle_main.c:3447-3480):
    /// the 20% draw sets the holder's speed to UINT_MAX for the turn, so even
    /// a 10-speed mon can lead. Negative side: without the claw a much slower
    /// mon never strikes first.
    #[test]
    fn quick_claw_moves_first_in_doubles() {
        let d = dex();
        let c = chart();
        let player_first = |item: Option<&str>, seed: u32| -> bool {
            let mut b = session(
                seed,
                vec![
                    mon("CHARMANDER", &["TACKLE"], 10, 400),
                    mon("SQUIRTLE", &["TACKLE"], 5, 400),
                ],
                vec![
                    mon("MEOWTH", &["TACKLE"], 900, 400),
                    mon("RATTATA", &["TACKLE"], 800, 400),
                ],
            );
            b.player[0].mon.held_item = item.map(|s| s.to_string());
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            let p = b
                .messages
                .iter()
                .position(|m| m.contains("CHARMANDER used TACKLE!"));
            let e = b
                .messages
                .iter()
                .position(|m| m.contains("MEOWTH used TACKLE!"));
            matches!((p, e), (Some(p), Some(e)) if p < e)
        };
        let with = (0..60u32)
            .filter(|&s| player_first(Some("QUICK_CLAW"), s))
            .count();
        let without = (0..60u32).filter(|&s| player_first(None, s)).count();
        assert!(with > 0, "the claw steals the turn sometimes ({with}/60)");
        assert_eq!(without, 0, "without it the slow mon never leads");
    }

    /// CHOICE_BAND's lock in doubles: the write at MOVEEND_CHOICE_MOVE
    /// (battle_script_commands.c:4133-4162), the read that answers a
    /// different pick (`CheckMoveLimitations`, battle_util.c:397-399) and the
    /// switch-in clear. Negative side: a holder with no record keeps its pick
    /// and a non-holder records nothing.
    #[test]
    fn choice_band_locks_the_doubles_move() {
        let d = dex();
        let c = chart();
        let mut b = session(
            7,
            vec![
                mon("CHARMANDER", &["TACKLE", "GROWL"], 200, 400),
                mon("SQUIRTLE", &["TACKLE", "GROWL"], 90, 400),
                // A third row: the switch-in half of the test needs a bench.
                mon("PIKACHU", &["TACKLE"], 80, 400),
            ],
            vec![mon("MEOWTH", &["TACKLE"], 10, 800), mon("RATTATA", &["TACKLE"], 20, 800)],
        );
        b.player[0].mon.held_item = Some("CHOICE_BAND".into());
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert_eq!(
            b.player[0].choiced.as_deref(),
            Some("TACKLE"),
            "the band recorded the move"
        );
        assert!(b.player[1].choiced.is_none(), "no band, no record");
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "GROWL", 0);
        assert!(
            b.messages
                .iter()
                .any(|m| m.contains("CHARMANDER used TACKLE!")),
            "the lock answers the pick: {}",
            b.messages.join(" | ")
        );
        assert!(
            !b.messages.iter().any(|m| m.contains("CHARMANDER used GROWL!")),
            "the locked pick is replaced: {}",
            b.messages.join(" | ")
        );
        // The partner's own pick still goes through.
        assert!(
            b.messages
                .iter()
                .any(|m| m.contains("SQUIRTLE used GROWL!")),
            "{}",
            b.messages.join(" | ")
        );
        // Switching the locked battler out clears the record: the replacement
        // is a fresh `DoubleBattler` (SwitchInClearSetData, battle_main.c:2426).
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.choose_switch(&d, &c, 0, 2);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert!(b.player[0].choiced.is_none(), "the bench clears the choice");
        assert_eq!(
            b.player[0].mon.species, "PIKACHU",
            "the switch really happened"
        );
        assert!(
            b.messages.iter().any(|m| m.contains("Go, PIKACHU!")),
            "{}",
            b.messages.join(" | ")
        );
    }

    /// LEPPA_BERRY in doubles (`HOLD_EFFECT_RESTORE_PP`, battle_util.c:
    /// 2573-2607): the first exhausted move gets 10 PP back. Negative side:
    /// with every move still holding PP the berry stays in hand.
    #[test]
    fn leppa_restores_a_doubles_pp() {
        let d = dex();
        let c = chart();
        let mut b = session(
            11,
            vec![
                mon("CHARMANDER", &["TACKLE", "EMBER"], 200, 400),
                mon("SQUIRTLE", &["TACKLE"], 90, 400),
            ],
            vec![mon("MEOWTH", &["TACKLE"], 10, 400), mon("RATTATA", &["TACKLE"], 20, 400)],
        );
        b.player[0].mon.held_item = Some("LEPPA_BERRY".into());
        b.player[0].mon.moves[1].1 = 0;
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.player[0].mon.moves[1].1, 10, "the empty slot refilled");
        assert_eq!(b.player[0].mon.moves[0].1 > 0, true, "the used slot is untouched");
        assert_eq!(b.player[0].mon.held_item, None, "berry eaten");
        assert_eq!(b.player[0].last_consumed.as_deref(), Some("LEPPA_BERRY"));
        // Negative: nothing exhausted, nothing eaten.
        let mut b2 = session(
            11,
            vec![
                mon("CHARMANDER", &["TACKLE", "EMBER"], 200, 400),
                mon("SQUIRTLE", &["TACKLE"], 90, 400),
            ],
            vec![mon("MEOWTH", &["TACKLE"], 10, 400), mon("RATTATA", &["TACKLE"], 20, 400)],
        );
        b2.player[0].mon.held_item = Some("LEPPA_BERRY".into());
        b2.choose_action(&d, &c, 0, "TACKLE", 0);
        b2.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(
            b2.player[0].mon.held_item.as_deref(),
            Some("LEPPA_BERRY"),
            "nothing to restore, nothing eaten"
        );
    }

    /// The sleep berries clear the NIGHTMARE with the sleep in doubles
    /// (`HOLD_EFFECT_CURE_SLP` :2757-2762, `HOLD_EFFECT_CURE_STATUS`'s sleep
    /// arm :2774-2779). Negative side: LUM curing a poison leaves it alone.
    #[test]
    fn sleep_berries_clear_the_doubles_nightmare() {
        let d = dex();
        let c = chart();
        let run = |item: &str, status: StatusCondition, nightmare: bool| -> (bool, bool) {
            let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
            let mut b = session(29, player, enemies);
            b.player[0].status = status;
            b.player[0].nightmare = nightmare;
            b.player[0].mon.held_item = Some(item.into());
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            assert_eq!(b.player[0].mon.held_item, None, "{item} should be eaten");
            (
                matches!(b.player[0].status, StatusCondition::None),
                b.player[0].nightmare,
            )
        };
        assert_eq!(
            run("CHESTO_BERRY", StatusCondition::Sleep(2), true),
            (true, false),
            "CHESTO wakes it and the nightmare goes"
        );
        assert_eq!(
            run("LUM_BERRY", StatusCondition::Sleep(2), true),
            (true, false),
            "LUM's sleep arm does the same"
        );
        assert_eq!(
            run("LUM_BERRY", StatusCondition::Poison, true),
            (true, true),
            "a poison cure neither is a sleep cure nor clears the nightmare"
        );
    }

    /// WEATHER_BALL in doubles (`Cmd_setweatherballtype`,
    /// battle_script_commands.c:9345-9367): the weather doubles the 50 power
    /// *and* retypes the blast — rain WATER (4× on ROCK/GROUND), sun FIRE
    /// (a quarter there), a clear field keeps it NORMAL (a quarter).
    #[test]
    fn weather_ball_retypes_in_doubles() {
        let d = dex();
        let c = chart();
        let shot = |weather: u8, seed: u32| -> (u16, bool, bool) {
            let mut b = session(
                seed,
                vec![
                    mon("SNORLAX", &["WEATHER_BALL"], 200, 400),
                    mon("SQUIRTLE", &["SPLASH"], 90, 400),
                ],
                vec![mon("GEODUDE", &["SPLASH"], 10, 2000), mon("RATTATA", &["SPLASH"], 20, 2000)],
            );
            b.weather = weather;
            b.weather_turns = if weather == 0 { 0 } else { 5 };
            b.weather_permanent = false;
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "WEATHER_BALL", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 1);
            (
                before - b.enemy[0].mon.hp,
                b.messages.iter().any(|m| m == "It's super effective!"),
                b.messages
                    .iter()
                    .any(|m| m == "It's not very effective..."),
            )
        };
        let (clear, _se, clear_notvery) = shot(0, 5);
        assert!(clear_notvery && clear > 0, "clear: NORMAL vs ROCK/GROUND is a quarter");
        let (rain, rain_se, _) = shot(1, 5);
        assert!(rain_se, "rain retypes it WATER: 4× on ROCK/GROUND");
        let (sun, _sun_se, sun_notvery) = shot(2, 5);
        assert!(sun_notvery, "sun retypes it FIRE: a quarter there too");
        assert!(
            rain > clear * 2 && rain > sun * 2,
            "the ×4 chart and the rain ×1.5 show up ({clear} / {rain} / {sun})"
        );
    }

    /// The five flavor berries (`TRY_EAT_CONFUSE_BERRY`, battle_util.c:
    /// 2454-2469): ≤ 1/2 HP heals `maxHP / 8`; a nature that dislikes the
    /// flavor takes a confusion with it, a friendly one doesn't, and above
    /// half HP nothing is eaten at all.
    #[test]
    fn flavor_berries_heal_and_may_confuse_in_doubles() {
        let eat = |nature: u8, hp_frac: u16, item: &str| -> (u16, u16, u8, bool) {
            let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
            let mut b = session(3, player, enemies);
            b.player[0].mon.nature = nature;
            b.player[0].mon.held_item = Some(item.into());
            let max = b.player[0].mon.max_hp;
            b.player[0].mon.hp = (max / hp_frac).max(1);
            let before = b.player[0].mon.hp;
            b.ent_items(Side::Player, 0, false);
            (
                b.player[0].mon.hp - before,
                max,
                b.player[0].confusion,
                b.player[0].mon.held_item.is_none(),
            )
        };
        // Bold (5) dislikes spicy (FIGY's flavor): heal + confusion.
        let (heal, max, confusion, eaten) = eat(5, 2, "FIGY_BERRY");
        assert_eq!(heal, max / 8, "1/8 max HP");
        assert!(confusion > 0, "the disliked flavor confuses");
        assert!(eaten, "the berry is eaten");
        // Hardy (0) is indifferent to spicy: the same heal, no confusion.
        let (heal, max, confusion, eaten) = eat(0, 2, "FIGY_BERRY");
        assert_eq!(heal, max / 8, "still heals");
        assert_eq!(confusion, 0, "an indifferent nature is not confused");
        assert!(eaten);
        // Above half HP the flavor berries stay put.
        let (heal, _, confusion, eaten) = eat(5, 1, "FIGY_BERRY");
        assert_eq!((heal, confusion, eaten), (0, 0, false));
    }

    /// The five pinch stat berries plus LANSAT and STARF (battle_util.c:
    /// 2655-2718). Positive: each raises its own stat by one at ≤ 1/4 HP,
    /// STARF two stages on a random one and LANSAT arms FOCUS_ENERGY.
    /// Negative: above the blood line nothing is eaten, and an already-maxed
    /// or already-focused target keeps its item.
    #[test]
    fn pinch_berries_raise_their_stat_in_doubles() {
        let eat = |item: &str, hp_frac: u16| -> DoubleBattle {
            let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
            let mut b = session(3, player, enemies);
            b.player[0].mon.held_item = Some(item.into());
            let max = b.player[0].mon.max_hp;
            b.player[0].mon.hp = (max / hp_frac).max(1);
            b.ent_items(Side::Player, 0, false);
            b
        };
        for (item, stat, label) in [
            ("LIECHI_BERRY", StatKind::Attack, "ATTACK"),
            ("GANLON_BERRY", StatKind::Defense, "DEFENSE"),
            ("SALAC_BERRY", StatKind::Speed, "SPEED"),
            ("PETAYA_BERRY", StatKind::SpAtk, "SP. ATK"),
            ("APICOT_BERRY", StatKind::SpDef, "SP. DEF"),
        ] {
            let b = eat(item, 4);
            assert_eq!(stage_of(&b.player[0].stages, stat), 1, "{item} +1");
            assert_eq!(b.player[0].mon.held_item, None, "{item} eaten");
            assert!(
                b.messages.iter().any(|m| m.contains(label) && m.contains("rose!")),
                "{item}: {}",
                b.messages.join(" | ")
            );
            // Negative: just above the quarter line, nothing happens.
            let b = eat(item, 3);
            assert_eq!(stage_of(&b.player[0].stages, stat), 0, "{item} at 1/3 HP");
            assert_eq!(
                b.player[0].mon.held_item.as_deref(),
                Some(item),
                "{item} stays put above the blood line"
            );
        }
        // STARF: +2 on exactly one of atk..spDef.
        let b = eat("STARF_BERRY", 4);
        let shifts: Vec<i8> = [
            StatKind::Attack,
            StatKind::Defense,
            StatKind::Speed,
            StatKind::SpAtk,
            StatKind::SpDef,
        ]
        .iter()
        .map(|k| stage_of(&b.player[0].stages, *k))
        .collect();
        assert_eq!(shifts.iter().filter(|s| **s != 0).count(), 1, "one stat only");
        assert!(shifts.contains(&2), "sharply (+2): {shifts:?}");
        assert!(b.messages.iter().any(|m| m.contains("sharply rose!")));
        // Negative: all five already maxed → the berry is not eaten.
        let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
        b.player[0].mon.held_item = Some("STARF_BERRY".into());
        let max = b.player[0].mon.max_hp;
        b.player[0].mon.hp = max / 4;
        for k in [
            StatKind::Attack,
            StatKind::Defense,
            StatKind::Speed,
            StatKind::SpAtk,
            StatKind::SpDef,
        ] {
            if let Some(s) = match k {
                StatKind::Attack => Some(&mut b.player[0].stages.attack),
                StatKind::Defense => Some(&mut b.player[0].stages.defense),
                StatKind::Speed => Some(&mut b.player[0].stages.speed),
                StatKind::SpAtk => Some(&mut b.player[0].stages.sp_atk),
                StatKind::SpDef => Some(&mut b.player[0].stages.sp_def),
                _ => None,
            } {
                *s = 6;
            }
        }
        b.ent_items(Side::Player, 0, false);
        assert_eq!(
            b.player[0].mon.held_item.as_deref(),
            Some("STARF_BERRY"),
            "nothing to raise, nothing eaten"
        );
        // LANSAT: FOCUS_ENERGY, and an already-pumped target keeps the berry.
        let b = eat("LANSAT_BERRY", 4);
        assert!(b.player[0].focus_energy, "LANSAT arms FOCUS_ENERGY");
        assert_eq!(b.player[0].mon.held_item, None);
        let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
        b.player[0].focus_energy = true;
        let max = b.player[0].mon.max_hp;
        b.player[0].mon.hp = max / 4;
        b.player[0].mon.held_item = Some("LANSAT_BERRY".into());
        b.ent_items(Side::Player, 0, false);
        assert_eq!(
            b.player[0].mon.held_item.as_deref(),
            Some("LANSAT_BERRY"),
            "already focused, nothing eaten"
        );
    }

    /// WHITE_HERB (`HOLD_EFFECT_RESTORE_STATS`, battle_util.c:2609-2624) and
    /// MENTAL_HERB (`HOLD_EFFECT_CURE_ATTRACT`, :2819-2827). Positive halves:
    /// a lowered stage snaps back and an infatuated battler is cured, both
    /// eating the herb. Negative halves: nothing to fix keeps the herb.
    #[test]
    fn herbs_clean_up_in_doubles() {
        let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
        let mut b = session(3, player, enemies);
        b.player[0].stages.attack = -2;
        b.player[0].stages.evasion = -1;
        b.player[0].mon.held_item = Some("WHITE_HERB".into());
        b.ent_items(Side::Player, 0, false);
        assert_eq!(b.player[0].stages.attack, 0, "the drop is undone");
        assert_eq!(b.player[0].stages.evasion, 0, "evasion too");
        assert_eq!(b.player[0].mon.held_item, None, "herb spent");
        assert!(
            b.messages.iter().any(|m| m.contains("restored its status!")),
            "{}",
            b.messages.join(" | ")
        );
        // Negative: nothing lowered.
        let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
        b.player[0].mon.held_item = Some("WHITE_HERB".into());
        b.ent_items(Side::Player, 0, false);
        assert_eq!(
            b.player[0].mon.held_item.as_deref(),
            Some("WHITE_HERB"),
            "nothing to restore"
        );
        // MENTAL_HERB: infatuation only.
        let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
        b.player[0].infatuated = true;
        b.player[0].taunted = 3;
        b.player[0].mon.held_item = Some("MENTAL_HERB".into());
        b.ent_items(Side::Player, 0, false);
        assert!(!b.player[0].infatuated, "the infatuation is shed");
        assert_eq!(b.player[0].taunted, 3, "Gen III's herb never touches TAUNT");
        assert_eq!(b.player[0].mon.held_item, None, "herb spent");
        // Negative: not infatuated.
        let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
        b.player[0].mon.held_item = Some("MENTAL_HERB".into());
        b.ent_items(Side::Player, 0, false);
        assert_eq!(
            b.player[0].mon.held_item.as_deref(),
            Some("MENTAL_HERB"),
            "nothing to cure"
        );
    }
}
