//! Battler for double battles.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Player,
    Enemy,
}

impl Side {
    pub(super) fn other(self) -> Side {
        match self {
            Side::Player => Side::Enemy,
            Side::Enemy => Side::Player,
        }
    }
}

/// `gSideTimers` index for a side.
pub(super) fn side_index(side: Side) -> usize {
    match side {
        Side::Player => 0,
        Side::Enemy => 1,
    }
}

/// The battler id a (side, slot) pair carries: player left 0, opponent left
/// 1, player right 2, opponent right 3 (B_POSITION_*).
pub(super) fn battler_index(side: Side, slot: usize) -> usize {
    match side {
        Side::Player => slot * 2,
        Side::Enemy => slot * 2 + 1,
    }
}

/// The inverse of `battler_index`.
pub(super) fn battler_at(index: usize) -> (Side, usize) {
    match index {
        0 => (Side::Player, 0),
        1 => (Side::Enemy, 0),
        2 => (Side::Player, 1),
        _ => (Side::Enemy, 1),
    }
}

#[derive(Clone)]
pub struct DoubleBattler {
    pub mon: Mon,
    pub(super) entry_flags: super::entry_effects::EntryFlags,
    pub(crate) castform_form: firered_data::castform::Form,
    party_types: Vec<u8>,
    // Original party ability once Trace/Role Play/Skill Swap changes the live
    // battle bank. The outer None means no temporary change has occurred.
    party_ability: Option<Option<String>>,
    // Persistent party moves for ASSIST; temporary MIMIC/TRANSFORM copies
    // belong only to mon.moves. SKETCH updates both representations.
    pub(super) party_moves: Vec<(String, u8)>,
    pub(super) pre_transform: Option<Mon>,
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
    pub(super) bound_by: Option<(Side,usize)>,
    /// MEAN_LOOK-style escape prevention.
    pub trapped: bool,
    pub(super) trapped_by: Option<(Side,usize)>,
    /// CHARGE (STATUS3_CHARGED_UP + gDisableStructs.chargeTimer, Cmd_setcharge
    /// battle_script_commands.c:8709-8714): while the two-turn counter runs,
    /// every electric strike doubles (Cmd_damagecalc :1217). The flag is never
    /// spent by the strike — only ENDTURN_CHARGE clears it (:1022-1026).
    pub charge: u8,
    /// FLINCH_HIT landed: the action is skipped this turn.
    pub flinched: bool,
    // Native isFirstTurn: 2 on entry, decremented before each new turn.
    pub(super) first_turn: u8,
    /// Hyper Beam class: must recharge instead of acting.
    pub recharging: bool,
    /// Charge-up two-turn move prepared (SKULL_BASH class).
    pub charging: bool,
    /// The original STATUS2_MULTIPLETURNS bit. Counters and recharge are
    /// separate state and cannot reconstruct whether this bit is set.
    pub(super) multiple_turns: bool,
    pub(super) locked_action: Option<Action>,
    /// Rampage lock turns remaining (THRASH class) before confusion.
    pub rampage_left: u8,
    /// Most recent body HP loss this turn, separately by damage class.
    pub took_phys: u16,
    pub took_spec: u16,
    pub(super) physical_source: Option<(Side, usize)>,
    pub(super) special_source: Option<(Side, usize)>,
    /// ATTRACT: 50% can't act against the infatuator.
    pub infatuated: bool,
    pub(super) infatuated_by: Option<(Side,usize)>,
    /// ROLLOUT completed hits in the current five-action sequence.
    pub rollout_count: u16,
    /// STATUS2_DEFENSE_CURL: doubles Rollout power until switch-out.
    pub defense_curl: bool,
    pub minimized: bool,
    /// Successful Fury Cutter hits. The fifth and later hits use 16× base power.
    pub fury_count: u16,
    pub(super) rage: bool,
    /// Battle-only suppression and deferred MoveEnd installation have separate party writes.
    pub(super) knocked_item: Option<String>,
    pub(super) changed_item: Option<String>,
    /// BIDE: 0 = idle, 2 = first storage turn, 3 = release armed.
    /// These boundaries match singles after its end-turn preparation tick.
    pub bide_phase: u8,
    /// BIDE damage absorbed while biding (released at ×2).
    pub bide_stored: u32,
    pub(super) bide_source: Option<(Side,usize)>,
    /// ENCORE: forced (move, turns) — must repeat the locked move.
    pub encored: Option<(String, u8)>,
    /// DisableStruct keeps these cells even after the ID/timer is cleared
    /// at end turn. Execution-time replacement alone resets encore_pos.
    pub(super) encore_pos: u8,
    pub(super) encore_timer_start: u8,
    /// TAUNT: status moves blocked for N turns.
    pub taunted: u8,
    /// TORMENT: the same move can't be used twice in a row.
    pub tormented: bool,
    /// DISABLE: the named move can't be used for N turns.
    pub disabled: Option<(String, u8)>,
    /// The last move this battler executed (feeds Encore/Disable).
    pub last_move: Option<String>,
    /// gLastResultingMoves is independent of Chosen/LastMoves for calls.
    pub(super) last_resulting_move: Option<String>,
    // SKETCH reads gLastPrintedMoves, unlike MIMIC's gLastMoves.
    pub(super) last_printed_move: Option<String>,
    /// IMPRISON: this battler's moveset is barred to the foe side.
    pub imprison: bool,
    /// SNATCH armed this turn (steals a snatchable move, per-turn).
    pub snatch: bool,
    /// MAGIC_COAT armed this turn (bounces a coat-affected move).
    pub magic_coat: bool,
    /// EFFECT_TRANSFORM is in effect (a repeat against this battler
    /// fails; cleared on switch-out, decomp STATUS2_TRANSFORMED).
    pub transformed: bool,
    pub(super) transform_picture: Option<crate::battle_picture::Transform>,
    // Target personality for temporary sprite shape; Mon retains its own.
    pub(super) picture_personality: Option<u32>,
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
    /// lives on the battler; normal switches drop it, BATON PASS retains it.
    pub mud_sport: bool,
    pub water_sport: bool,
    /// INGRAIN (STATUS3_ROOTED, Cmd_trysetroots :8933-8944): heals 1/16 at
    /// turn end and blocks being dragged out (the ROAR script's
    /// `jumpifstatus3 BS_TARGET, STATUS3_ROOTED`, battle_scripts_1.s:599).
    pub rooted: bool,
    /// Target-side STATUS3_LEECHSEED_BATTLER: the receiver's battle slot
    /// survives its switch and can be shared by several seeded targets.
    pub seeded_by: Option<(Side, usize)>,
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
    /// Target-side STATUS3_ALWAYS_HITS timer, never spent by a strike.
    /// battlerWithSureHit identifies the battler position allowed to bypass
    /// accuracy against this particular target.
    pub always_hit: u8,
    pub(super) sure_hit_by: Option<(Side,usize)>,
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
    // A faint replacement enters after the current turn's residuals in the ROM.
    pub(super) truant_late_entry: bool,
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
    pub(super) fn forced_action(&self) -> Option<&Action> {
        if self.charging || self.rampage_left>0 || self.bide_phase>0 || self.uproar>0
            || self.rollout_count>0 || self.recharging {self.locked_action.as_ref()} else {None}
    }

    pub(super) fn semi_move(&self)->Option<&str> {
        if !self.charging {return None;}
        self.locked_action.as_ref().map(|a|a.move_name.as_str())
            .filter(|name|matches!(*name,"FLY"|"DIG"|"DIVE"|"BOUNCE"))
    }
    /// Cmd_switchineffects sets one only for an incoming TRUANT holder.
    /// Battle intro instead uses new(), whose disable state starts at zero.
    /// MOVE_IS_PERMANENT: temporary slots never replace the party move or PP.
    pub(crate) fn persistent_moves(&self) -> Vec<(String, u8)> {
        let mut moves = self.party_moves.clone();
        if !self.transformed && self.pre_transform.is_none() {
            for (index, entry) in moves.iter_mut().enumerate() {
                if let Some((name, pp)) = self.mon.moves.get(index) {
                    if name == &entry.0 { entry.1 = *pp; }
                }
            }
        }
        moves
    }

    pub(crate) fn restore_party_moves(&mut self, moves: &[(String, u8)]) {
        self.party_moves = moves.to_vec();
        if !self.transformed && self.pre_transform.is_none() {
            for (index, entry) in self.mon.moves.iter_mut().enumerate() {
                if let Some((name, pp)) = moves.get(index) {
                    if name == &entry.0 { entry.1 = *pp; }
                }
            }
        }
    }

    pub(super) fn healthbox_mon(&self) -> &Mon {
        self.pre_transform.as_ref().unwrap_or(&self.mon)
    }

    pub(super) fn picture_species(&self) -> &str {
        self.transform_picture.as_ref().map(|p| p.visible(self.castform_form).0.species.as_str()).unwrap_or(&self.mon.species)
    }

    pub(super) fn picture_personality(&self) -> u32 {
        self.picture_personality.unwrap_or(self.mon.personality)
    }

    pub(super) fn party_item(&self) -> Option<&String> {
        self.changed_item.as_ref().or(self.mon.held_item.as_ref()).or(self.knocked_item.as_ref())
    }

    pub(super) fn outgoing_party_mon(&self) -> Mon {
        let mut mon = self.pre_transform.clone().unwrap_or_else(|| self.mon.clone());
        if let Some(ability) = &self.party_ability { mon.ability = ability.clone(); }
        mon.type_ids = self.party_types.clone();
        mon.hp = self.mon.hp;
        mon.status = Some(self.status);
        mon.held_item = self.party_item().cloned();
        mon.moves = self.persistent_moves();
        mon
    }

    pub(super) fn set_temporary_ability(&mut self, ability: Option<String>) {
        if self.party_ability.is_none() {
            self.party_ability = Some(self.pre_transform.as_ref().unwrap_or(&self.mon).ability.clone());
        }
        self.mon.ability = ability;
    }

    pub(super) fn switch_in(mon: Mon) -> Self {
        let mut b = Self::new(mon);
        b.truant_slack = b.mon.ability.as_deref() == Some("TRUANT");
        b
    }

    pub(super) fn new(mon: Mon) -> Self {
        let status = mon.status.unwrap_or(StatusCondition::None);
        Self {
            entry_flags: Default::default(),
            castform_form: Default::default(),
            party_types: mon.type_ids.clone(),
            party_ability: None,
            party_moves: mon.moves.clone(),
            pre_transform: None,
            mon,
            stages: StatStages::default(),
            status,
            helping_hand: false,
            fainted: false,
            faint_announced: false,
            last_consumed: None,
            confusion: 0,
            bound: 0,
            wrap_move: None,
            bound_by: None,
            trapped: false,
            trapped_by: None,
            charge: 0,
            flinched: false,
            first_turn: 2,
            recharging: false,
            charging: false,
            multiple_turns: false,
            locked_action: None,
            rampage_left: 0,
            took_phys: 0,
            took_spec: 0,
            physical_source: None,
            special_source: None,
            infatuated: false,
            infatuated_by: None,
            rollout_count: 0,
            defense_curl: false,
            minimized: false,
            fury_count: 0,
            rage: false,
            knocked_item: None,
            changed_item: None,
            bide_phase: 0,
            bide_stored: 0,
            bide_source: None,
            encored: None,
            encore_pos: 0,
            encore_timer_start: 0,
            taunted: 0,
            tormented: false,
            disabled: None,
            last_move: None,
            last_resulting_move: None,
            last_printed_move: None,
            imprison: false,
            snatch: false,
            magic_coat: false,
            transformed: false,
            transform_picture: None,
            picture_personality: None,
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
            seeded_by: None,
            seeded: false,
            foresight: false,
            nightmare: false,
            perish: 0,
            cursed: false,
            grudge: false,
            destiny_bond: false,
            stockpile: 0,
            always_hit: 0,
            sure_hit_by: None,
            toxic: 0,
            uproar: 0,
            couldnt_move: false,
            sketched: None,
            truant_slack: false,
            truant_late_entry: false,
            yawn: 0,
            flash_fire: false,
            choiced: None,
        }
    }

    /// Copy the controller's retained REQUEST_ALL_BATTLE response at the
    /// DrawTrainers boundary. The constructor owns the empty volatile bank.
    pub(super) fn install_initial_mon_data(&mut self, mon: Mon) {
        self.status = mon.status.unwrap_or(StatusCondition::None);
        self.party_types = mon.type_ids.clone();
        self.party_moves = mon.moves.clone();
        self.mon = mon;
    }

    pub fn alive(&self) -> bool {
        self.mon.hp > 0 && !self.fainted
    }

    /// The plain GetWhoStrikesFirst speed (no ability multiplier).
    pub(super) fn speed(&self) -> u32 {
        self.speed_with(100)
    }

    /// GetWhoStrikesFirst speed: stage-scaled, paralysis quartered. `pct` is
    /// the weather ability multiplier (SWIFT_SWIM/CHLOROPHYLL), which the ROM
    /// folds into the raw speed *before* the stage ratio
    /// (battle_main.c:3428-3432); the hold multipliers stay unwired.
    pub(super) fn speed_with(&self, pct: u32) -> u32 {
        let base = (self.mon.speed as u32 * pct / 100).min(u16::MAX as u32) as u16;
        let s = self.stages.apply(StatKind::Speed, base);
        if matches!(self.status, StatusCondition::Paralysis) {
            s as u32 / 4
        } else {
            s as u32
        }
    }
}

/// Gen3 damage class by type (physical list; the rest of the standard
/// 17 types are special).
pub(super) fn is_physical_type(mv: &MoveData) -> bool {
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

pub(super) fn status_verb(st: &StatusCondition) -> &'static str {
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
pub(super) fn stage_of(stages: &StatStages, k: StatKind) -> i8 {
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
pub(super) fn stat_label(kind: StatKind) -> &'static str {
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

impl DoubleBattle {

    pub(super) fn battler(&self, side: Side, slot: usize) -> &DoubleBattler {
        match side {
            Side::Player => &self.player[slot],
            Side::Enemy => &self.enemy[slot],
        }
    }

    pub(super) fn battler_mut(&mut self, side: Side, slot: usize) -> &mut DoubleBattler {
        match side {
            Side::Player => &mut self.player[slot],
            Side::Enemy => &mut self.enemy[slot],
        }
    }

    /// `WEATHER_HAS_EFFECT` (include/battle_util.h:49): CLOUD_NINE / AIR_LOCK
    /// on any living battler switches every weather effect off.
    pub(super) fn weather_has_effect(&self) -> bool {
        self.player
            .iter()
            .chain(self.enemy.iter())
            .all(|b| b.mon.hp==0 || !abilities::suppresses_weather(b.mon.ability.as_deref()))
    }

    /// The weather as the *effects* read it: zeroed while a suppressive
    /// ability holds the field (the state and its timer stay untouched).
    pub(super) fn eff_weather(&self) -> u8 {
        if self.weather_has_effect() {
            self.weather
        } else {
            0
        }
    }

    /// GetWhoStrikesFirst for one battler: SWIFT_SWIM doubles the speed in
    /// rain, CHLOROPHYLL in sunlight (battle_main.c:3409-3421), on top of
    /// [`DoubleBattler::speed`]'s stage and paralysis handling.
    pub(crate) fn eff_speed(&self, side: Side, slot: usize) -> u32 {
        let b=self.battler(side,slot);
        firered_data::battle::strike_order_speed(&b.mon, b.stages.speed, b.status,
            self.eff_weather(), side == Side::Player && self.speed_badge)
    }

    pub(super) fn alive_foes(&self, side: Side) -> Vec<usize> {
        let other = side.other();
        (0..2)
            .filter(|&s| self.battler(other, s).alive())
            .collect()
    }

    /// Party identities remain stable when field slots change. Eligibility
    /// follows TrySwitchInPokemon / MON_CAN_BATTLE, never the initial row number.
    pub(super) fn player_bench_candidate(&self, index: usize) -> bool {
        !self.slot_party_index.contains(&index)
            && self.player_party.get(index).is_some_and(|m| m.hp > 0 && !m.is_egg)
    }

    /// Cmd_assistattackselect reads party move IDs, even for fainted members
    /// or moves at zero PP. Temporary battle copies never enter this pool.
    pub(super) fn assist_pool(&self, side: Side, actor_slot: usize) -> Vec<String> {
        let mut pool = Vec::new();
        let mut add = |mon: &Mon, moves: &[(String, u8)]| {
            if mon.is_egg || mon.species.is_empty() || mon.species == "NONE" { return; }
            for (name, _) in moves.iter().take(4) {
                if name.is_empty() || name == "NONE" || name == "MOVE_NONE"
                    || firered_data::battle::invalid_for_sleep_talk_or_assist(name)
                    || firered_data::battle::metronome_forbidden(name) { continue; }
                pool.push(name.clone());
            }
        };
        match side {
            Side::Player => {
                for (index, mon) in self.player_party.iter().enumerate().take(6) {
                    if index == self.slot_party_index[actor_slot] { continue; }
                    let active = self.slot_party_index.iter().position(|&i| i == index);
                    let moves = active.map(|slot| self.player[slot].party_moves.as_slice())
                        .unwrap_or(&mon.moves);
                    add(mon, moves);
                }
            }
            Side::Enemy => {
                // Stable enemy party identities/order remain a separate gap.
                for slot in 0..2 {
                    if slot == actor_slot { continue; }
                    let b = &self.enemy[slot];
                    add(&b.mon, &b.party_moves);
                }
                for mon in &self.enemy_bench { add(mon, &mon.moves); }
            }
        }
        pool
    }

    pub(super) fn any_player_alive(&self) -> bool {
        self.player.iter().any(|b| b.alive()) || (0..self.player_party.len())
            .any(|i| self.player_bench_candidate(i))
    }

    pub(super) fn any_enemy_alive(&self) -> bool {
        self.enemy.iter().any(|b| b.alive()) || self.enemy_bench.iter().any(|m| m.hp > 0 && !m.is_egg)
    }

    /// The stat's display name for the X-item line (`gStatNamesTable`).
    pub(super) fn stat_label(kind: firered_data::battle::StatKind) -> &'static str {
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

    /// CountAliveMonsInBattle(BATTLE_ALIVE_DEF_SIDE) (pokemon.c:2674-2683):
    /// the living battlers on `side` — the `/2` of MOVE_TARGET_BOTH is
    /// gated on there being two of them.
    pub(super) fn alive_on(&self, side: Side) -> usize {
        (0..2).filter(|&s| self.battler(side, s).alive()).count()
    }

    /// How many mons on `side` can still fight (the ROM's MON_CAN_BATTLE
    /// count behind `forcerandomswitch`, battle_script_commands.c:6935-6950).
    pub(super) fn side_party_alive(&self, side: Side) -> usize {
        match side {
            Side::Player => self.player.iter().filter(|b| b.alive()).count()
                + (0..self.player_party.len()).filter(|&i| self.player_bench_candidate(i)).count(),
            Side::Enemy => {
                self.enemy.iter().filter(|b| b.alive()).count()
                    + self.enemy_bench.iter().filter(|m| m.hp > 0 && !m.is_egg).count()
            }
        }
    }

    pub(super) fn prefixed_battler_name(&self, side: Side, slot: usize) -> String {
        let name = self.battler(side, slot).healthbox_mon().display_name();
        if side == Side::Enemy { format!("Foe {name}") } else { name.to_string() }
    }

    pub(super) fn ability_status_text(source: &str, ability: &str, target: &str, status: StatusCondition) -> String {
        let ability = ability.replace('_', " ");
        let effect = match status {
            StatusCondition::Sleep(_) => format!("made {target} sleep!"),
            StatusCondition::Poison => format!("poisoned {target}!"),
            StatusCondition::Burn => format!("burned {target}!"),
            StatusCondition::Paralysis => format!(r"paralyzed {target}!\lIt may be unable to move!"),
            _ => unreachable!("ability status table supports sleep, poison, burn and paralysis"),
        };
        format!("{source}'s {ability}\n{effect}")
    }

    /// Copy the live battler's row back into its party slot: the session's
    /// `player_party` is what it writes back to the save, and the live
    /// `DoubleBattler` is the only copy that sees damage, status, spent PP
    /// and items. Called whenever a mon leaves the field (switch-out, faint).
    pub(super) fn store_battler(&mut self, slot: usize) {
        let idx = self.slot_party_index[slot];
        if idx >= self.player_party.len() {
            return;
        }
        let b = &self.player[slot];
        let (hp, status, held) = (
            b.mon.hp,
            b.status.clone(),
            b.party_item().cloned(),
        );
        let live_moves = b.persistent_moves();
        let mon = &mut self.player_party[idx];
        mon.hp = hp;
        mon.status = Some(status);
        mon.held_item = held;
        // Spent PP rides the party row; a TRANSFORM copy's moveset does not.
        // SetMonData's physical PP cells are already validated native bytes.
        // A name search aliases duplicate slots, and a base-PP clamp repairs
        // untouched permanent data (e.g. a temporary Mimic slot) on every UI
        // tick. Keep each persistent cell and its original byte instead.
        for ((name,pp),(live_name,live_pp)) in mon.moves.iter_mut().zip(&live_moves) {
            if name==live_name {*pp=*live_pp;}
        }
    }
}
