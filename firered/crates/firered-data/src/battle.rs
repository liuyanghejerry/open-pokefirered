//! Battle core: Gen III damage formula, type effectiveness, and escape odds —
//! following the decomp's `src/pokemon.c CalculateBaseDamage`,
//! `src/battle_script_commands.c TypeCalc`, and `src/battle_main.c
//! TryRunFromBattle`. No items/abilities/weather/stat stages (all zero in this
//! simulation), which reduces the formulas to their base form.

use crate::pokedex::{Mon, MoveData};
pub mod party;
pub mod mirror_move;
pub mod escape;
pub mod yawn;
pub mod forced_switch;
pub mod wild_held_item;
pub mod rewards;

const TYPECHART_JSON: &str = include_str!("../../../assets/typechart.json");

/// Type-effectiveness table entry: (attacking type, defending type, ×10
/// multiplier — 0 immune, 5 half, 10 normal, 20 double).
pub struct TypeChart {
    triples: Vec<(String, String, u8)>,
}

// ── stat stages (Gen III) ────────────────────────────────────────────────────

/// Gen III stage ratios (`gStatStageRatios` in src/pokemon.c): stage -6..+6
/// -> (numerator, denominator). Applied as `stat * num / den`.
const STAGE_RATIOS: [(u8, u8); 13] = [
    (10, 40), (10, 35), (10, 30), (10, 25), (10, 20), (10, 15), (10, 10),
    (15, 10), (20, 10), (25, 10), (30, 10), (35, 10), (40, 10),
];

/// GetWhoStrikesFirst up to the Quick Claw check. Speed is a u32 throughout.
pub fn strike_order_speed(
    mon: &Mon, stage: i8, status: StatusCondition, weather: u8, speed_badge: bool,
) -> u32 {
    let (num, den) = STAGE_RATIOS[(stage.clamp(-6, 6) + 6) as usize];
    let weather_pct = crate::abilities::weather_speed_percent(mon.ability.as_deref(), weather);
    let mut speed = u32::from(mon.speed) * weather_pct / 100 * u32::from(num) / u32::from(den);
    if speed_badge {
        speed = speed * 110 / 100;
    }
    if mon.held_behavior() == Some("MACHO_BRACE") {
        speed /= 2;
    }
    if status == StatusCondition::Paralysis {
        speed /= 4;
    }
    speed
}

/// Which stat a stage-affecting move (or battle stat) targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatKind {
    Attack,
    Defense,
    Speed,
    SpAtk,
    SpDef,
    Accuracy,
    Evasion,
}

/// Stat stages for one battler: -6..+6 each, 0 neutral. `accuracy`/`evasion`
/// use their own ratio table (see [`accuracy_eff`]) and never feed `apply`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatStages {
    pub attack: i8,
    pub defense: i8,
    pub speed: i8,
    pub sp_atk: i8,
    pub sp_def: i8,
    pub accuracy: i8,
    pub evasion: i8,
}

impl Default for StatStages {
    fn default() -> Self {
        Self {
            attack: 0,
            defense: 0,
            speed: 0,
            sp_atk: 0,
            sp_def: 0,
            accuracy: 0,
            evasion: 0,
        }
    }
}

impl StatStages {
    fn get(&self, k: StatKind) -> i8 {
        match k {
            StatKind::Attack => self.attack,
            StatKind::Defense => self.defense,
            StatKind::Speed => self.speed,
            StatKind::SpAtk => self.sp_atk,
            StatKind::SpDef => self.sp_def,
            StatKind::Accuracy => self.accuracy,
            StatKind::Evasion => self.evasion,
        }
    }

    fn set(&mut self, k: StatKind, v: i8) {
        *match k {
            StatKind::Attack => &mut self.attack,
            StatKind::Defense => &mut self.defense,
            StatKind::Speed => &mut self.speed,
            StatKind::SpAtk => &mut self.sp_atk,
            StatKind::SpDef => &mut self.sp_def,
            StatKind::Accuracy => &mut self.accuracy,
            StatKind::Evasion => &mut self.evasion,
        } = v;
    }

    /// Apply a stage change; returns whether anything changed (clamped at ±6).
    pub fn modify(&mut self, k: StatKind, delta: i8) -> bool {
        let old = self.get(k);
        self.set(k, (old + delta).clamp(-6, 6));
        self.get(k) != old
    }

    /// Effective stat value: `base * ratio / den` (integer division, like the
    /// decomp's `APPLY_STAT_MOD`).
    pub fn apply(&self, k: StatKind, base: u16) -> u16 {
        let (num, den) = STAGE_RATIOS[(self.get(k) + 6) as usize];
        (base as u32 * num as u32 / den as u32).min(65535) as u16
    }

    /// `HOLD_EFFECT_RESTORE_STATS`'s sweep (WHITE_HERB; `ItemBattleEffects`,
    /// src/battle_util.c:2609-2624 and the ITEMEFFECT_MOVE_END copy at
    /// :2965-2990): every stage below the neutral `DEFAULT_STAT_STAGE` snaps
    /// back to zero — all `NUM_BATTLE_STATS` = 8 entries in the ROM
    /// (include/constants/pokemon.h:178), which is atk/def/spe/spAtk/spDef
    /// plus accuracy and evasion (there is no HP stage). Returns whether
    /// anything was restored; the caller only consumes the herb when it was.
    pub fn restore_lowered(&mut self) -> bool {
        let mut restored = false;
        for k in [
            StatKind::Attack,
            StatKind::Defense,
            StatKind::Speed,
            StatKind::SpAtk,
            StatKind::SpDef,
            StatKind::Accuracy,
            StatKind::Evasion,
        ] {
            if self.get(k) < 0 {
                self.set(k, 0);
                restored = true;
            }
        }
        restored
    }
}

// ── status conditions ────────────────────────────────────────────────────────

/// Primary status condition on one battler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StatusCondition {
    None,
    Poison,
    Burn,
    Paralysis,
    /// Remaining sleep turns (the decomp stores 2..5 on inflict).
    Sleep(u8),
    Freeze,
    /// Confusion with remaining turns (0 = rolled at inflict; 2..5).
    Confusion(u8),
}

impl StatusCondition {
    pub fn is_none(self) -> bool {
        matches!(self, StatusCondition::None)
    }

    /// One-letter marker for UI ("P", "B", "R", "S", "F").
    pub fn marker(self) -> &'static str {
        match self {
            StatusCondition::None => "",
            StatusCondition::Poison => "PSN",
            StatusCondition::Burn => "BRN",
            StatusCondition::Paralysis => "PAR",
            StatusCondition::Sleep(_) => "SLP",
            StatusCondition::Freeze => "FRZ",
            StatusCondition::Confusion(_) => "CNF",
        }
    }
}

/// Which gym badges the player owns, as `CalculateBaseDamage` reads them
/// (`ShouldGetStatBadgeBoost`, pokemon.c:2381): each flag lifts the player's
/// own side by 110/100 — Attack (BADGE01), Defense (BADGE05), and both
/// special stats (BADGE07). The opponent is never boosted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BadgeBoosts {
    pub atk: bool,
    pub def: bool,
    pub sp_atk: bool,
    pub sp_def: bool,
}

/// Status immunity for one victim: the ability checks plus the type
/// immunities of the infliction code (battle_script_commands.c SetMoveEffect):
/// POISON-type and STEEL-type POKéMON never poison, FIRE-type never burns,
/// ICE-type never freezes.
pub fn status_immune(
    dex: &crate::pokedex::Pokedex,
    ability: Option<&str>,
    type_ids: &[u8],
    status: StatusCondition,
) -> bool {
    let of_type = |t: &str| dex.type_id(t).is_some_and(|id| type_ids.contains(&id));
    match status {
        StatusCondition::Poison => {
            ability == Some("IMMUNITY") || of_type("TYPE_POISON") || of_type("TYPE_STEEL")
        }
        StatusCondition::Burn => {
            ability == Some("WATER_VEIL") || of_type("TYPE_FIRE")
        }
        // MAGMA_ARMOR is the freeze guard (the burn case above checks
        // WATER_VEIL only — battle_script_commands.c:2218/2233).
        StatusCondition::Freeze => {
            ability == Some("MAGMA_ARMOR") || of_type("TYPE_ICE")
        }
        StatusCondition::Paralysis => ability == Some("LIMBER"),
        StatusCondition::Sleep(_) => {
            ability == Some("INSOMNIA") || ability == Some("VITAL_SPIRIT")
        }
        _ => false,
    }
}

/// End-of-turn residual damage for poison/burn: `maxHP / 8`, min 1
/// (`ENDTURN_POISON` / `ENDTURN_BURN` in src/battle_util.c).
pub fn residual_damage(cond: StatusCondition, max_hp: u16) -> u16 {
    match cond {
        StatusCondition::Poison | StatusCondition::Burn => (max_hp / 8).max(1),
        _ => 0,
    }
}

/// Turn-start mobility check. Returns `Ok(())` to act, or a blocking reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    /// Still asleep; returns remaining turns.
    Sleep(u8),
    /// Frozen this turn (20% chance to thaw each turn: `Random() % 5 == 0`).
    Frozen,
    /// Fully paralyzed (25%: `Random() % 4 == 0`).
    Paralyzed,
}

/// Sleep tick: decrement the counter; `None` when the mon wakes this turn.
pub fn sleep_tick(sleep: u8) -> Option<u8> {
    if sleep <= 1 {
        None // wakes
    } else {
        Some(sleep - 1)
    }
}

/// Roll sleep duration on inflict: `(Random() & 3) + 2` → 2..5 turns.
pub fn roll_sleep_duration(roll4: u32) -> u8 {
    (roll4 % 4) as u8 + 2
}

// ── move effect resolution ───────────────────────────────────────────────────

/// Native multi-hit scripts share one PP charge; Triple Kick checks accuracy
/// per strike and increases its dynamic power by ten each time.
#[derive(Clone,Copy,Debug)]
pub struct MultiHitSpec { pub min:u8, pub max:u8, pub power_step:u8 }

/// Cmd_scaledamagebyhealthratio scales base power before the damage formula.
pub fn hp_scaled_power(base: u8, hp: u16, max_hp: u16) -> u16 {
    (u32::from(base) * u32::from(hp) / u32::from(max_hp.max(1))).max(1) as u16
}

/// Cmd_trydobeatup uses a healthy party member's permanent base Attack and
/// level, and the current defender species' base Defense.
pub fn beat_up_damage(dex: &crate::Pokedex, member: &Mon, defender: &Mon, power: u8, helping: bool) -> Option<u32> {
    if member.hp == 0 || member.summary_is_egg() || member.status.is_some_and(|s| !s.is_none()) {
        return None;
    }
    let attack = u32::from(dex.species(&member.species)?.base_atk);
    let defense = u32::from(dex.species(&defender.species)?.base_def).max(1);
    let damage = attack * u32::from(power) * (u32::from(member.level) * 2 / 5 + 2) / defense / 50 + 2;
    Some(if helping { damage * 15 / 10 } else { damage })
}

impl MultiHitSpec {
    pub fn from_move(mv:&MoveData)->Option<Self> {
        match move_effect(mv) {
            MoveEffect::MultiHit{min_hits,max_hits,..}=>Some(Self{min:min_hits as u8,max:max_hits as u8,power_step:if mv.effect=="EFFECT_TRIPLE_KICK"{10}else{0}}),
            MoveEffect::MultiHitStatus{min_hits,max_hits,..}=>Some(Self{min:min_hits as u8,max:max_hits as u8,power_step:0}),
            _=>None,
        }
    }
    /// Cmd_setmultihitcounter: the conditional second draw makes 2/3 hits
    /// each 3/8 and 4/5 hits each 1/8, rather than a uniform 2..5 draw.
    pub fn count(self,mut random:impl FnMut()->u32)->u8 {
        if self.min==self.max{return self.min}
        let n=random()&3;
        if n>1{((random()&3)+2) as u8}else{n as u8+2}
    }
}

#[cfg(test)] mod multi_hit_specs {
    use super::*;
    #[test] fn native_weighted_counts_and_fixed_counts_have_independent_oracles(){
        let d=crate::Pokedex::load();let spec=MultiHitSpec::from_move(d.move_("FURY_ATTACK").unwrap()).unwrap();let mut counts=[0;6];
        for first in 0..4 {for second in 0..4 {let mut input=[first,second].into_iter();counts[spec.count(||input.next().unwrap()) as usize]+=1;}}
        assert_eq!(counts,[0,0,6,6,2,2]);
        for (name,n,step) in [("DOUBLE_KICK",2,0),("TWINEEDLE",2,0),("TRIPLE_KICK",3,10)] {let spec=MultiHitSpec::from_move(d.move_(name).unwrap()).unwrap();assert_eq!(spec.count(||panic!("fixed count consumes no random draw")),n);assert_eq!(spec.power_step,step);}
        assert!(MultiHitSpec::from_move(d.move_("TACKLE").unwrap()).is_none());
    }
}

/// What a move does beyond (or instead of) damage, resolved from its
/// `EFFECT_*` id and secondary-effect chance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveEffect {
    /// Pure damage.
    Hit,
    /// Damage + status chance; the native command compares Random()%100 <= chance.
    StatusHit { status: StatusCondition, chance: u8 },
    /// Damage, then select burn/freeze/paralysis when the secondary triggers.
    TriAttack { chance: u8 },
    /// Damage + a stat stage change on the target.
    StatDownHit { stat: StatKind, stages: i8 },
    /// Direct status infliction (no damage).
    InflictStatus(StatusCondition),
    /// Direct stat stage change on the target (no damage).
    StatStage { stat: StatKind, stages: i8 },
    /// Sets the attacker's focus-energy flag (+2 crit stage, once per battle).
    FocusEnergy,
    /// Damaging move with a 1/4 self-recoil (TAKE_DOWN class).
    Recoil,
    /// Damaging move that heals the attacker for 1/2 the damage.
    Absorb,
    /// LEECH_SEED: plants a seed — end of turn drains 1/8 max HP to the
    /// attacker's side.
    LeechSeed,
    /// PROTECT/DETECT: shields this turn — incoming moves are absorbed.
    Protect,
    /// ENDURE: this turn the user survives a lethal hit at 1 HP.
    Endure,
    /// EFFECT_RESTORE_HP: heals the user to half of its max HP.
    HealHalf,
    /// Damaging flinch move (chance % to stop the target this turn).
    FlinchHit { chance: u8 },
    /// EFFECT_REST: full heal + self-sleep two turns.
    Rest,
    /// EFFECT_HEAL_BELL: cures all statuses on the user's side.
    HealBell,
    /// EFFECT_RECHARGE: after this hit the user must recharge (skip the
    /// next turn).
    Recharge,
    /// EFFECT_TRAP (WRAP/BIND/CLAMP/FIRE_SPIN): pins the target for 2-5
    /// turns, draining 1/16 max HP at end of each.
    TrapHit { chance: u8 },
    /// EFFECT_RAMPAGE (THRASH/PETAL_DANCE/OUTRAGE): locks the user into the
    /// move for 2-3 turns, ending in confusion.
    Rampage,
    /// EFFECT_OHKO (FISSURE/HORN_DRILL...): hitting knocks the victim out
    /// outright; the move's accuracy is the base chance.
    Ohko,
    /// EFFECT_SEMI_INVULNERABLE (FLY/DIG/DIVE): turn one prepares and
    /// evades; turn two releases the attack.
    SemiInvul,
    /// Fixed damage (SONICBOOM 20 / DRAGON_RAGE 40).
    FixedDamage(u16),
    /// Damage equals the attacker's level (SEISMIC_TOSS/NIGHT_SHADE).
    LevelDamage,
    /// Damage equals half the target's current HP (SUPER_FANG).
    HalfTargetHp,
    /// Sets the battle weather for 5 turns (RAIN/SUN/SANDSTORM/HAIL).
    SetWeather(u8),
    /// SOLAR_BEAM: instant in sunlight, charges a turn otherwise.
    SolarBeam,
    /// MOONLIGHT/MORNING_SUN/SYNTHESIS: weather-scaled heal (2/3 in
    /// favourable weather, 1/4 in unfavourable).
    WeatherHeal,
    /// SWAGGER/FLATTER: confuses the foe and boosts its attack two stages.
    Swagger,
    /// ATTRACT: infatuates an opposite-gender foe (50% of turns it can't act).
    Attract,
    /// Damaging hit that boosts the attacker's own stat (METAL_CLAW etc.).
    StatUpHit { stat: StatKind, stages: i8 },
    /// Damaging hit that boosts all of the attacker's stats (ANCIENT_POWER).
    AllStatUpHit,
    /// EXPLOSION/SELF_DESTRUCT: the user faints after the hit.
    Explosion,
    /// ROLLOUT/ICE_BALL: consecutive uses double the power (cap x4).
    Rollout,
    /// ERUPTION/WATER_SPOUT: power scales with current HP (linear, Gen3
    /// approximate).
    HpScaled,
    /// MEAN_LOOK/SPIDER_WEB/BLOCK: the target cannot escape the battle.
    MeanLook,
    /// FORESIGHT/ODOR_SLEUTH: the target can no longer evade.
    Foresight,
    /// FUTURE_SIGHT: the use stores the damage (`CalculateBaseDamage`, no
    /// `typecalc`) under a counter of 3 and the blast lands when the
    /// turn-end walk takes that counter to 0
    /// (`BattleScript_MonTookFutureAttack`; the app engine owns the landing).
    FutureSight,
    /// COUNTER: reflects double the physical damage taken this turn.
    Counter,
    /// MIRROR COAT: reflects double the special damage taken this turn.
    MirrorCoat,
    /// BIDE: charge two turns absorbing damage, then return double.
    Bide,
    /// SUBSTITUTE: creates a 1/4-HP decoy that absorbs hits/status.
    Substitute,
    /// Damaging hit that lowers the user's own special attack 2 stages
    /// (OVERHEAT/PSYCHO_BOOST).
    SelfSpAtkDown2,
    /// Damaging hit that lowers the user's own attack and defense 1 stage
    /// (SUPERPOWER).
    SelfAtkDefDown,
    /// SPLASH: does literally nothing.
    Splash,
    /// JUMP_KICK/HI_JUMP_KICK: a miss crashes the user (1/8 max HP).
    RecoilIfMiss,
    /// BELLY_DRUM: halve own HP and maximise the Attack stage (+6).
    BellyDrum,
    /// PAIN_SPLIT: both mons end up at the average of their HP.
    PainSplit,
    /// SPITE: the target's last move loses 4 PP.
    Spite,
    /// MIND_READER/LOCK_ON: the user's next strike never misses.
    LockOn,
    /// FLAIL/REVERSAL: base power 20..200 scaling with remaining HP
    /// (decomp sFlailHpScaleToPowerTable over 48 fractions).
    Flail,
    /// MIMIC/SKETCH: permanently replace the user's slot with the target's
    /// last move.
    Mimic,
    /// RAPID_SPIN: damaging hit that clears the user's own bind/leech.
    RapidSpin,
    /// MIST: 5 turns of stat-drop protection for the user's side.
    Mist,
    /// SAFEGUARD: 5 turns of status protection for the user's side.
    Safeguard,
    /// TAUNT: the target cannot use non-damaging moves for 2 turns.
    Taunt,
    /// FURY_CUTTER: consecutive hits double the power (cap 5 hits, miss
    /// resets).
    FuryCutter,
    /// MAGNITUDE: a random magnitude rolls a base power of 10..150.
    Magnitude,
    /// PSYWAVE: level-scaled random damage 50%..150% in 10% steps.
    Psywave,
    /// Multi-strike bounds. Runtime resolves each strike; TRIPLE_KICK
    /// scales base power by its strike index. `dmg_mult` is legacy metadata.
    MultiHit { min_hits: u16, max_hits: u16, dmg_mult: u32 },
    /// YAWN: the target falls asleep at the end of the next turn.
    Yawn,
    /// MEMENTO: the user faints and the target loses 2 Attack & Sp. Atk.
    Memento,
    /// STOCKPILE: bank a charge (max 3) for SPIT_UP/SWALLOW.
    Stockpile,
    /// SPIT_UP: damage = base × stored charges (consumed).
    SpitUp,
    /// SWALLOW: heal by the stored charges (consumed).
    Swallow,
    /// GRUDGE: if the user faints this turn, the killer's move loses all PP.
    Grudge,
    /// DESTINY_BOND: if the user faints this turn, the killer faints too.
    DestinyBond,
    /// FOCUS_PUNCH: a -3 priority punch that fails if the user took any
    /// damage this turn.
    FocusPunch,
    /// RECYCLE: restore a hold item used last turn.
    Recycle,
    /// Two-stat self boost (BULK_UP/CALM_MIND/COSMIC_POWER/DRAGON_DANCE).
    MultiBoost { a: StatKind, b: StatKind },
    /// HAZE: reset every stat stage on both sides.
    Haze,
    /// PSYCH_UP: copy the target's stat stages onto the user.
    PsychUp,
    /// THIEF/COVET: on a hit, steal the target's hold item.
    Thief,
    /// KNOCK_OFF: on a hit, knock the target's hold item off.
    KnockOff,
    /// ENDEAVOR: damage = the target's HP minus the user's HP.
    Endeavor,
    /// PRESENT: 40/80/120 power rolls, or heal the target 1/4 max HP.
    Present,
    /// NIGHTMARE: a sleeping target loses 1/4 max HP each night.
    Nightmare,
    /// TELEPORT: escape a wild battle (fails against trainers).
    Teleport,
    /// LIGHT_SCREEN/REFLECT: 5 turns of halved special/physical hits.
    Screen { special: bool },
    /// DISABLE: the target's last move is unusable for 2-5 turns.
    Disable,
    /// ENCORE: the target is forced to repeat its last move for 3-6 turns.
    Encore,
    /// TORMENT: the target cannot repeat its previous move.
    Torment,
    /// CURSE: ghost users curse the foe (1/4 max nightly drain); others
    /// gain Attack/Defense and lose Speed.
    Curse,
    /// WISH: two turns later the side heals half of its max HP.
    Wish,
    /// ROAR/WHIRLWIND: wild battles end; trainer battles force a switch.
    Roar,
    /// SKILL_SWAP: swap the two sides' abilities (fails if either is NONE).
    SkillSwap,
    /// ROLE_PLAY: the user copies the target's ability.
    RolePlay,
    /// METRONOME: randomly becomes another (non-forbidden) move.
    Metronome,
    /// CHARGE: the user's next electric move deals double damage.
    Charge,
    /// REVENGE: -4 priority; doubles if the user was hit this turn.
    Revenge,
    /// FAKE_OUT: first-turn strike with a guaranteed flinch.
    FakeOut,
    /// REFRESH: clear the user's own poison/burn/paralysis.
    Refresh,
    /// INGRAIN: each turn end the user recovers 1/16 max HP.
    Ingrain,
    /// SLEEP_TALK: while asleep, use a random other move (no cost).
    SleepTalk,
    /// ASSIST: calls a random move from a *party* member's moveset
    /// (Cmd_assistattackselect, battle_script_commands.c:9091-9140).
    Assist,
    /// PERISH_SONG: both sides faint in three turns (SOUNDPROOF immune).
    PerishSong,
    /// UPROAR: lock the user into the move for 3 turns.
    Uproar,
    /// RAGE: each hit taken during the rage raises Attack one stage.
    Rage,
    /// TRICK: swap the two sides' held items.
    Trick,
    /// SPIKES: the foe's incoming switch-ins take 1/8 max HP (single layer).
    Spikes,
    /// Two-stat target drop (TICKLE: Attack & Defense -1).
    MultiDrop { a: StatKind, b: StatKind },
    /// PAY_DAY scatters coins after a successful secondary effect.
    PayDay,
    /// HIDDEN_POWER: the IV-derived move — power 30..70 from the user's own
    /// IVs (`CalculateBasePower`, src/pokemon.c) and type from those same IVs;
    /// see `Battle`'s own handling.
    HiddenPower,
    /// WEATHER_BALL: 100 power on a changed weather, else 50.
    WeatherBall,
    /// BRICK_BREAK: a damaging hit that shatters the foe's screens.
    BrickBreak,
    /// MAGIC_COAT: bounce a foe's status move back (simplified: deflect).
    MagicCoat,
    /// SNATCH: steal the foe's upcoming status move (simplified: block).
    Snatch,
    /// Two-turn charge family: SKULL_BASH (def +1 while charging) /
    /// RAZOR_WIND / SKY_ATTACK.
    ChargeUp,
    /// BATON_PASS: switch out passing the stat stages (and leech/bind).
    BatonPass,
    /// IMPRISON: the user's known moves cannot be used by the foe.
    Imprison,
    /// BEAT_UP: every healthy party member strikes (5 + atk/10 each).
    BeatUp,
    /// MUD_SPORT / WATER_SPORT: 5 turns of halved electric / fire hits.
    Sport { electric: bool },
    /// MIRROR_MOVE: copy the foe's last move and play it out.
    MirrorMove,
    /// CONVERSION: the user becomes the foe's type(s).
    Conversion,
    /// RETURN/FRUSTRATION: power scales with the user's friendship —
    /// x*10/25 where x is friendship (RETURN) or 255 - friendship
    /// (FRUSTRATION); integer division, no lower clamp (Ghidra-verified
    /// `Cmd_friendshiptodamagecalculation` @ 0x0802AE24).
    FriendshipPower { frustration: bool },
    /// LOW_KICK: power scales with the target's weight
    /// (`sWeightToDamageTable`, hectograms).
    LowKick,
    /// TWINEEDLE: N strikes, each rolling the status chance (decomp
    /// sMULTIHIT_EFFECT applies the move effect after every hit of the
    /// multihit loop).
    MultiHitStatus {
        min_hits: u16,
        max_hits: u16,
        status: StatusCondition,
        chance: u8,
    },
    /// TRANSFORM: copy the target's species, stats (except HP), types,
    /// ability, stat stages and moves (5 PP each) — decomp
    /// Cmd_transformdataexecution.
    Transform,
    /// CONVERSION_2: the user becomes a random type that resists the last
    /// type that hit it — decomp Cmd_settypetorandomresistance.
    Conversion2,
    /// CAMOUFLAGE: the user's type becomes the terrain's type — decomp
    /// Cmd_settypetoterrain + sTerrainToType.
    Camouflage,
}

/// Parse a move's effect id into a [`MoveEffect`]. Covers the early-game set;
/// unknown effects fall back to plain `Hit`.
pub fn move_effect(mv: &MoveData) -> MoveEffect {
    if mv.effect == "EFFECT_STUDIO_STAT" {
        if let Some(change) = &mv.stat_change {
            let (stat, stages) = change.change();
            return MoveEffect::StatStage { stat, stages };
        }
    }
    let chance = mv.secondary_effect_chance;
    match mv.effect.as_str() {
        "EFFECT_POISON_HIT" | "EFFECT_POISON_TAIL" => MoveEffect::StatusHit {
            status: StatusCondition::Poison,
            chance,
        },
        "EFFECT_BURN_HIT" | "EFFECT_BLAZE_KICK" => MoveEffect::StatusHit {
            status: StatusCondition::Burn,
            chance,
        },
        "EFFECT_PARALYZE_HIT" | "EFFECT_THUNDER" => MoveEffect::StatusHit {
            status: StatusCondition::Paralysis,
            chance,
        },
        "EFFECT_FREEZE_HIT" => MoveEffect::StatusHit {
            status: StatusCondition::Freeze,
            chance,
        },
        "EFFECT_SLEEP_HIT" => MoveEffect::StatusHit {
            status: StatusCondition::Sleep(2),
            chance,
        },
        "EFFECT_POISON" => MoveEffect::InflictStatus(StatusCondition::Poison),
        "EFFECT_BURN" => MoveEffect::InflictStatus(StatusCondition::Burn),
        "EFFECT_PARALYZE" => MoveEffect::InflictStatus(StatusCondition::Paralysis),
        "EFFECT_SLEEP" => MoveEffect::InflictStatus(StatusCondition::Sleep(2)),
        "EFFECT_FREEZE" => MoveEffect::InflictStatus(StatusCondition::Freeze),
        "EFFECT_CONFUSE" => MoveEffect::InflictStatus(StatusCondition::Confusion(0)),
        "EFFECT_CONFUSE_HIT" => MoveEffect::StatusHit {
            status: StatusCondition::Confusion(0),
            chance,
        },
        "EFFECT_RECOIL" => MoveEffect::Recoil,
        "EFFECT_ABSORB" => MoveEffect::Absorb,
        "EFFECT_LEECH_SEED" => MoveEffect::LeechSeed,
        "EFFECT_PROTECT" => MoveEffect::Protect,
        "EFFECT_ENDURE" => MoveEffect::Endure,
        "EFFECT_RESTORE_HP" => MoveEffect::HealHalf,
        "EFFECT_FLINCH_HIT" | "EFFECT_FLINCH_MINIMIZE_HIT" => {
            MoveEffect::FlinchHit { chance }
        },
        "EFFECT_REST" => MoveEffect::Rest,
        "EFFECT_RECHARGE" => MoveEffect::Recharge,
        "EFFECT_TRAP" => MoveEffect::TrapHit { chance },
        "EFFECT_RAMPAGE" => MoveEffect::Rampage,
        "EFFECT_OHKO" => MoveEffect::Ohko,
        "EFFECT_SEMI_INVULNERABLE" => MoveEffect::SemiInvul,
        "EFFECT_ATTACK_DOWN" => MoveEffect::StatStage { stat: StatKind::Attack, stages: -1 },
        "EFFECT_DEFENSE_DOWN" => MoveEffect::StatStage { stat: StatKind::Defense, stages: -1 },
        "EFFECT_SPEED_DOWN" => MoveEffect::StatStage { stat: StatKind::Speed, stages: -1 },
        "EFFECT_SPECIAL_ATTACK_DOWN" => MoveEffect::StatStage { stat: StatKind::SpAtk, stages: -1 },
        "EFFECT_SPECIAL_DEFENSE_DOWN" => MoveEffect::StatStage { stat: StatKind::SpDef, stages: -1 },
        "EFFECT_ACCURACY_DOWN" => MoveEffect::StatStage { stat: StatKind::Accuracy, stages: -1 },
        "EFFECT_EVASION_DOWN" => MoveEffect::StatStage { stat: StatKind::Evasion, stages: -1 },
        "EFFECT_EVASION_UP" => MoveEffect::StatStage { stat: StatKind::Evasion, stages: 1 },
        "EFFECT_ATTACK_UP" => MoveEffect::StatStage { stat: StatKind::Attack, stages: 1 },
        "EFFECT_DEFENSE_UP" => MoveEffect::StatStage { stat: StatKind::Defense, stages: 1 },
        "EFFECT_SPEED_UP" => MoveEffect::StatStage { stat: StatKind::Speed, stages: 1 },
        "EFFECT_SPECIAL_ATTACK_UP" => MoveEffect::StatStage { stat: StatKind::SpAtk, stages: 1 },
        "EFFECT_SPECIAL_DEFENSE_UP" => MoveEffect::StatStage { stat: StatKind::SpDef, stages: 1 },
        "EFFECT_ACCURACY_UP" => MoveEffect::StatStage { stat: StatKind::Accuracy, stages: 1 },
        "EFFECT_ATTACK_UP_2" => MoveEffect::StatStage { stat: StatKind::Attack, stages: 2 },
        "EFFECT_DEFENSE_UP_2" => MoveEffect::StatStage { stat: StatKind::Defense, stages: 2 },
        "EFFECT_SPEED_UP_2" => MoveEffect::StatStage { stat: StatKind::Speed, stages: 2 },
        "EFFECT_SPECIAL_ATTACK_UP_2" => MoveEffect::StatStage { stat: StatKind::SpAtk, stages: 2 },
        "EFFECT_SPECIAL_DEFENSE_UP_2" => MoveEffect::StatStage { stat: StatKind::SpDef, stages: 2 },
        "EFFECT_MINIMIZE" => MoveEffect::StatStage { stat: StatKind::Evasion, stages: 1 },
        "EFFECT_DEFENSE_CURL" | "EFFECT_SCREENS" => {
            MoveEffect::StatStage { stat: StatKind::Defense, stages: 1 }
        },
        "EFFECT_FOCUS_ENERGY" => MoveEffect::FocusEnergy,
        "EFFECT_ATTACK_DOWN_HIT" => {
            MoveEffect::StatDownHit { stat: StatKind::Attack, stages: -1 }
        }
        "EFFECT_DEFENSE_DOWN_HIT" => {
            MoveEffect::StatDownHit { stat: StatKind::Defense, stages: -1 }
        }
        "EFFECT_SPECIAL_DEFENSE_DOWN_HIT" => {
            MoveEffect::StatDownHit { stat: StatKind::SpDef, stages: -1 }
        }
        "EFFECT_SPECIAL_ATTACK_DOWN_HIT" => {
            MoveEffect::StatDownHit { stat: StatKind::SpAtk, stages: -1 }
        }
        "EFFECT_SOFTBOILED" | "EFFECT_RESTORE_HP_2" => MoveEffect::HealHalf,
        "EFFECT_HEAL_BELL" => MoveEffect::HealBell,
        "EFFECT_SONICBOOM" => MoveEffect::FixedDamage(20),
        "EFFECT_DRAGON_RAGE" => MoveEffect::FixedDamage(40),
        "EFFECT_LEVEL_DAMAGE" => MoveEffect::LevelDamage,
        "EFFECT_SUPER_FANG" => MoveEffect::HalfTargetHp,
        "EFFECT_RAIN_DANCE" => MoveEffect::SetWeather(1),
        "EFFECT_SUNNY_DAY" => MoveEffect::SetWeather(2),
        "EFFECT_SANDSTORM" => MoveEffect::SetWeather(3),
        "EFFECT_HAIL" => MoveEffect::SetWeather(4),
        "EFFECT_SOLAR_BEAM" => MoveEffect::SolarBeam,
        "EFFECT_MOONLIGHT" | "EFFECT_MORNING_SUN" | "EFFECT_SYNTHESIS" => {
            MoveEffect::WeatherHeal
        },
        "EFFECT_SWAGGER" | "EFFECT_FLATTER" => MoveEffect::Swagger,
        "EFFECT_TEETER_DANCE" => MoveEffect::InflictStatus(StatusCondition::Confusion(0)),
        "EFFECT_ATTRACT" => MoveEffect::Attract,
        "EFFECT_ATTACK_UP_HIT" => MoveEffect::StatUpHit { stat: StatKind::Attack, stages: 1 },
        "EFFECT_DEFENSE_UP_HIT" => MoveEffect::StatUpHit { stat: StatKind::Defense, stages: 1 },
        "EFFECT_ATTACK_DOWN_2" => MoveEffect::StatStage { stat: StatKind::Attack, stages: -2 },
        "EFFECT_DEFENSE_DOWN_2" => MoveEffect::StatStage { stat: StatKind::Defense, stages: -2 },
        "EFFECT_SPEED_DOWN_2" => MoveEffect::StatStage { stat: StatKind::Speed, stages: -2 },
        "EFFECT_SPECIAL_DEFENSE_DOWN_2" => MoveEffect::StatStage { stat: StatKind::SpDef, stages: -2 },
        "EFFECT_ALL_STATS_UP_HIT" => MoveEffect::AllStatUpHit,
        "EFFECT_EXPLOSION" => MoveEffect::Explosion,
        "EFFECT_ROLLOUT" => MoveEffect::Rollout,
        "EFFECT_ERUPTION" | "EFFECT_WATER_SPOUT" => MoveEffect::HpScaled,
        "EFFECT_MEAN_LOOK" => MoveEffect::MeanLook,
        "EFFECT_FORESIGHT" => MoveEffect::Foresight,
        "EFFECT_FUTURE_SIGHT" => MoveEffect::FutureSight,
        "EFFECT_COUNTER" => MoveEffect::Counter,
        "EFFECT_MIRROR_COAT" => MoveEffect::MirrorCoat,
        "EFFECT_BIDE" => MoveEffect::Bide,
        "EFFECT_SUBSTITUTE" => MoveEffect::Substitute,
        "EFFECT_OVERHEAT" => MoveEffect::SelfSpAtkDown2,
        "EFFECT_SUPERPOWER" => MoveEffect::SelfAtkDefDown,
        "EFFECT_SPLASH" => MoveEffect::Splash,
        "EFFECT_RECOIL_IF_MISS" => MoveEffect::RecoilIfMiss,
        "EFFECT_BELLY_DRUM" => MoveEffect::BellyDrum,
        "EFFECT_PAIN_SPLIT" => MoveEffect::PainSplit,
        "EFFECT_SPITE" => MoveEffect::Spite,
        "EFFECT_LOCK_ON" => MoveEffect::LockOn,
        "EFFECT_DREAM_EATER" => MoveEffect::Absorb,
        "EFFECT_FLAIL" => MoveEffect::Flail,
        "EFFECT_MIMIC" | "EFFECT_SKETCH" => MoveEffect::Mimic,
        "EFFECT_RAPID_SPIN" => MoveEffect::RapidSpin,
        "EFFECT_MIST" => MoveEffect::Mist,
        "EFFECT_SAFEGUARD" => MoveEffect::Safeguard,
        "EFFECT_SNORE" => MoveEffect::FlinchHit { chance },
        "EFFECT_TAUNT" => MoveEffect::Taunt,
        "EFFECT_FURY_CUTTER" => MoveEffect::FuryCutter,
        "EFFECT_MAGNITUDE" => MoveEffect::Magnitude,
        "EFFECT_PSYWAVE" => MoveEffect::Psywave,
        "EFFECT_GRUDGE" => MoveEffect::Grudge,
        "EFFECT_FOCUS_PUNCH" => MoveEffect::FocusPunch,
        "EFFECT_RECYCLE" => MoveEffect::Recycle,
        "EFFECT_BULK_UP" => MoveEffect::MultiBoost { a: StatKind::Attack, b: StatKind::Defense },
        "EFFECT_CALM_MIND" => MoveEffect::MultiBoost { a: StatKind::SpAtk, b: StatKind::SpDef },
        "EFFECT_COSMIC_POWER" => MoveEffect::MultiBoost { a: StatKind::Defense, b: StatKind::SpDef },
        "EFFECT_DRAGON_DANCE" => MoveEffect::MultiBoost { a: StatKind::Attack, b: StatKind::Speed },
        "EFFECT_HAZE" => MoveEffect::Haze,
        "EFFECT_PSYCH_UP" => MoveEffect::PsychUp,
        "EFFECT_TORMENT" => MoveEffect::Torment,
        "EFFECT_METRONOME" => MoveEffect::Metronome,
        "EFFECT_ASSIST" => MoveEffect::Assist,
        "EFFECT_REFRESH" => MoveEffect::Refresh,
        "EFFECT_PERISH_SONG" => MoveEffect::PerishSong,
        "EFFECT_UPROAR" => MoveEffect::Uproar,
        "EFFECT_SPIKES" => MoveEffect::Spikes,
        "EFFECT_TICKLE" => MoveEffect::MultiDrop { a: StatKind::Attack, b: StatKind::Defense },
        "EFFECT_WEATHER_BALL" => MoveEffect::WeatherBall,
        "EFFECT_SNATCH" => MoveEffect::Snatch,
        "EFFECT_CONVERSION" => MoveEffect::Conversion,
        "EFFECT_RETURN" => MoveEffect::FriendshipPower { frustration: false },
        "EFFECT_FRUSTRATION" => MoveEffect::FriendshipPower { frustration: true },
        "EFFECT_LOW_KICK" => MoveEffect::LowKick,
        // PURSUIT's switch-doubling is resolved by the switch-turn model
        // (plan_turn); as a strike it is a plain Hit.
        "EFFECT_PURSUIT" => MoveEffect::Hit,
        "EFFECT_MIRROR_MOVE" => MoveEffect::MirrorMove,
        "EFFECT_MUD_SPORT" => MoveEffect::Sport { electric: true },
        "EFFECT_WATER_SPORT" => MoveEffect::Sport { electric: false },
        "EFFECT_BEAT_UP" => MoveEffect::BeatUp,
        "EFFECT_BATON_PASS" => MoveEffect::BatonPass,
        "EFFECT_IMPRISON" => MoveEffect::Imprison,
        "EFFECT_SKULL_BASH" | "EFFECT_RAZOR_WIND" | "EFFECT_SKY_ATTACK" => MoveEffect::ChargeUp,
        "EFFECT_BRICK_BREAK" => MoveEffect::BrickBreak,
        "EFFECT_MAGIC_COAT" => MoveEffect::MagicCoat,
        "EFFECT_PAY_DAY" => MoveEffect::PayDay,
        "EFFECT_HIDDEN_POWER" => MoveEffect::HiddenPower,
        "EFFECT_TRICK" => MoveEffect::Trick,
        "EFFECT_RAGE" => MoveEffect::Rage,
        "EFFECT_INGRAIN" => MoveEffect::Ingrain,
        "EFFECT_SLEEP_TALK" => MoveEffect::SleepTalk,
        "EFFECT_CHARGE" => MoveEffect::Charge,
        "EFFECT_REVENGE" => MoveEffect::Revenge,
        "EFFECT_FAKE_OUT" => MoveEffect::FakeOut,
        "EFFECT_WILL_O_WISP" => MoveEffect::InflictStatus(StatusCondition::Burn),
        "EFFECT_SKILL_SWAP" => MoveEffect::SkillSwap,
        "EFFECT_ROLE_PLAY" => MoveEffect::RolePlay,
        "EFFECT_ROAR" => MoveEffect::Roar,
        "EFFECT_CURSE" => MoveEffect::Curse,
        "EFFECT_WISH" => MoveEffect::Wish,
        "EFFECT_DISABLE" => MoveEffect::Disable,
        "EFFECT_ENCORE" => MoveEffect::Encore,
        "EFFECT_LIGHT_SCREEN" => MoveEffect::Screen { special: true },
        "EFFECT_REFLECT" => MoveEffect::Screen { special: false },
        "EFFECT_PRESENT" => MoveEffect::Present,
        "EFFECT_NIGHTMARE" => MoveEffect::Nightmare,
        "EFFECT_TELEPORT" => MoveEffect::Teleport,
        "EFFECT_THIEF" => MoveEffect::Thief,
        "EFFECT_KNOCK_OFF" => MoveEffect::KnockOff,
        "EFFECT_ENDEAVOR" => MoveEffect::Endeavor,
        "EFFECT_TOXIC" => MoveEffect::InflictStatus(StatusCondition::Poison),
        "EFFECT_DESTINY_BOND" => MoveEffect::DestinyBond,
        "EFFECT_STOCKPILE" => MoveEffect::Stockpile,
        "EFFECT_SPIT_UP" => MoveEffect::SpitUp,
        "EFFECT_SWALLOW" => MoveEffect::Swallow,
        "EFFECT_YAWN" => MoveEffect::Yawn,
        "EFFECT_MEMENTO" => MoveEffect::Memento,
        "EFFECT_MULTI_HIT" => MoveEffect::MultiHit { min_hits: 2, max_hits: 5, dmg_mult: 1 },
        "EFFECT_DOUBLE_HIT" => MoveEffect::MultiHit { min_hits: 2, max_hits: 2, dmg_mult: 1 },
        "EFFECT_TRIPLE_KICK" => MoveEffect::MultiHit { min_hits: 3, max_hits: 3, dmg_mult: 2 },
        // Twineedle stores poison in sMULTIHIT_EFFECT. The common multi-hit
        // script runs seteffectwithchance once after the hit count.
        "EFFECT_TWINEEDLE" => MoveEffect::MultiHitStatus {
            min_hits: 2,
            max_hits: 2,
            status: StatusCondition::Poison,
            chance,
        },
        "EFFECT_TRI_ATTACK" => MoveEffect::TriAttack { chance },
        "EFFECT_POISON_FANG" => MoveEffect::StatusHit {
            status: StatusCondition::Poison,
            chance,
        },
        // TWISTER: 20% flinch, and it strikes a FLYing target at ×2
        // (BattleScript_EffectTwister; the engine keys the semi-invuln
        // hit off the move name).
        "EFFECT_TWISTER" => MoveEffect::FlinchHit { chance },
        // VITAL_THROW: plain hit that simply acts last (priority -1 in
        // battle_moves.h).
        "EFFECT_VITAL_THROW" => MoveEffect::Hit,
        "EFFECT_TRANSFORM" => MoveEffect::Transform,
        "EFFECT_CONVERSION_2" => MoveEffect::Conversion2,
        "EFFECT_CAMOUFLAGE" => MoveEffect::Camouflage,
        "EFFECT_SPEED_DOWN_HIT" => {
            MoveEffect::StatDownHit { stat: StatKind::Speed, stages: -1 }
        }
        "EFFECT_ACCURACY_DOWN_HIT" => {
            MoveEffect::StatDownHit { stat: StatKind::Accuracy, stages: -1 }
        }
        _ => MoveEffect::Hit,
    }
}

/// Battle terrain ids (include/constants/battle.h). The engines default
/// to TERRAIN_GRASS (the ROM's value for ordinary outdoor grass maps).
pub const TERRAIN_GRASS: u8 = 0;
pub const TERRAIN_LONG_GRASS: u8 = 1;
pub const TERRAIN_SAND: u8 = 2;
pub const TERRAIN_UNDERWATER: u8 = 3;
pub const TERRAIN_WATER: u8 = 4;
pub const TERRAIN_POND: u8 = 5;
pub const TERRAIN_MOUNTAIN: u8 = 6;
pub const TERRAIN_CAVE: u8 = 7;
pub const TERRAIN_BUILDING: u8 = 8;
pub const TERRAIN_PLAIN: u8 = 9;

/// sNaturePowerMoves (battle_script_commands.c:741): the move NATURE_POWER
/// becomes on each terrain.
pub fn nature_power_move(terrain: u8) -> &'static str {
    match terrain {
        TERRAIN_GRASS => "STUN_SPORE",
        TERRAIN_LONG_GRASS => "RAZOR_LEAF",
        TERRAIN_SAND => "EARTHQUAKE",
        TERRAIN_UNDERWATER => "HYDRO_PUMP",
        TERRAIN_WATER => "SURF",
        TERRAIN_POND => "BUBBLE_BEAM",
        TERRAIN_MOUNTAIN => "ROCK_SLIDE",
        TERRAIN_CAVE => "SHADOW_BALL",
        _ => "SWIFT", // BUILDING / PLAIN
    }
}

/// sTerrainToType (battle_script_commands.c:793): the type CAMOUFLAGE
/// grants on each terrain.
pub fn camouflage_type(terrain: u8) -> &'static str {
    match terrain {
        TERRAIN_GRASS | TERRAIN_LONG_GRASS => "TYPE_GRASS",
        TERRAIN_SAND => "TYPE_GROUND",
        TERRAIN_UNDERWATER | TERRAIN_WATER | TERRAIN_POND => "TYPE_WATER",
        TERRAIN_MOUNTAIN | TERRAIN_CAVE => "TYPE_ROCK",
        _ => "TYPE_NORMAL", // BUILDING / PLAIN
    }
}

/// Cmd_getsecretpowereffect: SECRET_POWER's terrain-dependent secondary as
/// an effect-string rewrite (the move's own effectChance rides along).
pub fn secret_power_effect(terrain: u8) -> &'static str {
    match terrain {
        TERRAIN_GRASS => "EFFECT_POISON_HIT",
        TERRAIN_LONG_GRASS => "EFFECT_SLEEP_HIT",
        TERRAIN_SAND => "EFFECT_ACCURACY_DOWN_HIT",
        TERRAIN_UNDERWATER => "EFFECT_DEFENSE_DOWN_HIT",
        TERRAIN_WATER => "EFFECT_ATTACK_DOWN_HIT",
        TERRAIN_POND => "EFFECT_SPEED_DOWN_HIT",
        TERRAIN_MOUNTAIN => "EFFECT_CONFUSE_HIT",
        TERRAIN_CAVE => "EFFECT_FLINCH_HIT",
        _ => "EFFECT_PARALYZE_HIT", // BUILDING / PLAIN
    }
}

/// The five flavor berries that heal and may confuse
/// (`HOLD_EFFECT_CONFUSE_SPICY`..`_SOUR`, src/battle_util.c:2640-2654):
/// the item's flavor in the ROM's FLAVOR_* order (include/berry.h:16-23 —
/// spicy, dry, sweet, bitter, sour). The ROM's `TRY_EAT_CONFUSE_BERRY` macro
/// (:2454-2469) is the whole trigger.
pub fn flavor_berry_flavor(item: &str) -> Option<u8> {
    match item {
        "FIGY_BERRY" => Some(0),   // FLAVOR_SPICY
        "WIKI_BERRY" => Some(1),   // FLAVOR_DRY
        "MAGO_BERRY" => Some(2),   // FLAVOR_SWEET
        "AGUAV_BERRY" => Some(3),  // FLAVOR_BITTER
        "IAPAPA_BERRY" => Some(4), // FLAVOR_SOUR
        _ => None,
    }
}

/// The five pinch stat berries (`HOLD_EFFECT_ATTACK_UP`..`_SP_DEFENSE_UP`,
/// src/battle_util.c:2655-2688): each raises one stage by one when the
/// holder is at or below `maxHP / holdEffectParam` (4 for all of them —
/// src/data/items.json) and that stat isn't at +6 yet.
pub fn pinch_stat_berry(item: &str) -> Option<StatKind> {
    match item {
        "LIECHI_BERRY" => Some(StatKind::Attack),
        "GANLON_BERRY" => Some(StatKind::Defense),
        "SALAC_BERRY" => Some(StatKind::Speed),
        "PETAYA_BERRY" => Some(StatKind::SpAtk),
        "APICOT_BERRY" => Some(StatKind::SpDef),
        _ => None,
    }
}

/// `GetFlavorRelationByPersonality` (src/pokemon.c:5959-5963) over
/// `sPokeblockFlavorCompatibilityTable` (src/pokemon.c:1398-1426), rows in
/// `NATURE_*` order and columns in flavor order: -1 means the nature dislikes
/// that flavor (the confusion berries' confusion arm), +1 that it likes it.
pub fn flavor_relation(nature: u8, flavor: u8) -> i8 {
    const TABLE: [[i8; 5]; 25] = [
        [0, 0, 0, 0, 0],    // Hardy
        [1, 0, 0, 0, -1],   // Lonely
        [1, 0, -1, 0, 0],   // Brave
        [1, -1, 0, 0, 0],   // Adamant
        [1, 0, 0, -1, 0],   // Naughty
        [-1, 0, 0, 0, 1],   // Bold
        [0, 0, 0, 0, 0],    // Docile
        [0, 0, -1, 0, 1],   // Relaxed
        [0, -1, 0, 0, 1],   // Impish
        [0, 0, 0, -1, 1],   // Lax
        [-1, 0, 1, 0, 0],   // Timid
        [0, 0, 1, 0, -1],   // Hasty
        [0, 0, 0, 0, 0],    // Serious
        [0, -1, 1, 0, 0],   // Jolly
        [0, 0, 1, -1, 0],   // Naive
        [-1, 1, 0, 0, 0],   // Modest
        [0, 1, 0, 0, -1],   // Mild
        [0, 1, -1, 0, 0],   // Quiet
        [0, 0, 0, 0, 0],    // Bashful
        [0, 1, 0, -1, 0],   // Rash
        [-1, 0, 0, 1, 0],   // Calm
        [0, 0, 0, 1, -1],   // Gentle
        [0, 0, -1, 1, 0],   // Sassy
        [0, -1, 0, 1, 0],   // Careful
        [0, 0, 0, 0, 0],    // Quirky
    ];
    TABLE[(nature % 25) as usize][(flavor % 5) as usize]
}

/// Secondary effects apply `chance`% of the time (0 = 100% for direct-effect
/// moves like THUNDER_WAVE; on *_HIT moves the decomp rolls the listed %).
pub fn secondary_triggers(chance: u8, roll: u32) -> bool {
    if chance == 0 {
        return true;
    }
    roll % 100 < chance as u32
}

/// RETURN/FRUSTRATION dynamic base power. Ghidra-verified byte level
/// (`Cmd_friendshiptodamagecalculation` 0x0802AE24, thumb_disasm): the
/// branch picks `friendship` (RETURN) or `0xFF - friendship`
/// (FRUSTRATION), then `(x*4 + x) << 1` = x*10 feeds the SWI divide
/// helper with divisor 0x19 (25) — integer division, **no lower clamp**
/// (friendship 0 yields power 0; the generic min-damage floor applies
/// downstream in `calc_damage_ctx`).
pub fn friendship_damage_power(friendship: u8, frustration: bool) -> u32 {
    let x = if frustration { 255 - friendship } else { friendship };
    x as u32 * 10 / 25
}

/// LOW_KICK dynamic base power by target weight (decomp
/// `Cmd_weightdamagecalculation` + `sWeightToDamageTable`, hectograms:
/// `<100 -> 20, <250 -> 40, <500 -> 60, <1000 -> 80, <2000 -> 100,
/// else 120`).
pub fn low_kick_power(weight_hg: u16) -> u16 {
    const TABLE: [(u16, u16); 5] =
        [(100, 20), (250, 40), (500, 60), (1000, 80), (2000, 100)];
    for (min_weight, power) in TABLE {
        if min_weight > weight_hg {
            return power;
        }
    }
    120
}

impl TypeChart {
    /// Defense types that resist (×1/2) or are immune (×0) to the
    /// attacking type — CONVERSION_2's candidate pool (decomp
    /// Cmd_settypetorandomresistance picks among
    /// TYPE_EFFECT_MULTIPLIER <= TYPE_MUL_NOT_EFFECTIVE).
    pub fn resisting_defense_types(&self, pokedex: &crate::pokedex::Pokedex, atk_type: u8) -> Vec<u8> {
        let mut out = Vec::new();
        for def in 0..64u8 {
            if pokedex.type_name(def).is_none() {
                continue;
            }
            if self.mul_vs(pokedex, atk_type, def).is_some_and(|m| m <= 5) {
                out.push(def);
            }
        }
        out
    }

    pub fn load() -> Self {
        let raw: Vec<[serde_json::Value; 3]> =
            serde_json::from_str(TYPECHART_JSON).expect("typechart parses");
        let triples = raw
            .into_iter()
            .map(|t| {
                (
                    t[0].as_str().unwrap().to_string(),
                    t[1].as_str().unwrap().to_string(),
                    t[2].as_u64().unwrap() as u8,
                )
            })
            .collect();
        Self { triples }
    }

    /// ×10 multiplier of `move_type_id` against one defender type.
    fn mul_vs(&self, dex: &crate::pokedex::Pokedex, atk_type_id: u8, def_type_id: u8) -> Option<u8> {
        let atk_name = dex.type_name(atk_type_id)?;
        let def_name = dex.type_name(def_type_id)?;
        self.triples
            .iter()
            .find(|(a, d, _)| *a == atk_name && *d == def_name)
            .map(|(_, _, m)| *m)
            .or(Some(10))
    }

    /// Cmd_typecalc walks the ROM's type table, not the defender's type
    /// slot order. Each entry truncates damage separately and floors a
    /// nonimmune hit at one; a combined x10 summary cannot represent 1/4.
    pub fn modulate_damage(&self, dex: &crate::pokedex::Pokedex,
        move_type_id: u8, defender: &Mon, mut damage: u32) -> u32
    {
        let Some(atk) = dex.type_name(move_type_id) else { return damage };
        for (a, d, multiplier) in &self.triples {
            if a == atk && defender.type_ids.iter().any(|t| dex.type_name(*t) == Some(d.as_str())) {
                damage = damage * *multiplier as u32 / 10;
                if *multiplier != 0 { damage = damage.max(1); }
            }
        }
        damage
    }

    /// Signed script damage register, including status moves' typecalc.
    /// A negative HP packet remains negative; only zero rounds up to one.
    pub fn modulate_damage_signed(&self, dex: &crate::pokedex::Pokedex,
        move_type_id: u8, defender: &Mon, mut damage: i32) -> i32
    {
        let Some(atk) = dex.type_name(move_type_id) else { return damage };
        for (a, d, multiplier) in &self.triples {
            if a == atk && defender.type_ids.iter().any(|t| dex.type_name(*t) == Some(d.as_str())) {
                damage = damage.wrapping_mul(i32::from(*multiplier)) / 10;
                if damage == 0 && *multiplier != 0 { damage = 1; }
            }
        }
        damage
    }

    /// Combined ×10 multiplier of a move type against a mon (both type slots).
    /// LEVITATE makes the defender immune to Ground moves entirely.
    pub fn effectiveness(
        &self,
        dex: &crate::pokedex::Pokedex,
        move_type_id: u8,
        defender: &Mon,
    ) -> u16 {
        if defender.ability.as_deref() == Some("LEVITATE")
            && dex.type_name(move_type_id) == Some("TYPE_GROUND")
        {
            return 0;
        }
        // FLASH_FIRE (Gen3 simplified): immune to Fire moves.
        if defender.ability.as_deref() == Some("FLASH_FIRE")
            && dex.type_name(move_type_id) == Some("TYPE_FIRE")
        {
            return 0;
        }
        // Absorb abilities: WATER_ABSORB / VOLT_ABSORB (immunity part;
        // the healing part is not modelled).
        if matches!(defender.ability.as_deref(), Some("WATER_ABSORB" | "VOLT_ABSORB")) {
            let t = dex.type_name(move_type_id);
            if (t == Some("TYPE_WATER") && defender.ability.as_deref() == Some("WATER_ABSORB"))
                || (t == Some("TYPE_ELECTRIC")
                    && defender.ability.as_deref() == Some("VOLT_ABSORB"))
            {
                return 0;
            }
        }
        let mut acc: u16 = 10;
        // The ROM's species data stores a single-typed species' type twice and
        // its loop skips the twin (`if (type1 != type2)`,
        // src/battle_script_commands.c:1543) — counting it twice would square
        // the matchup (Water vs CHARMANDER would read 4x, not 2x).
        let mut seen: Vec<u8> = Vec::new();
        for &def_type in &defender.type_ids {
            if seen.contains(&def_type) {
                continue;
            }
            seen.push(def_type);
            acc = acc * self.mul_vs(dex, move_type_id, def_type).unwrap_or(10) as u16 / 10;
        }
        acc
    }
}

/// `CalculateBaseDamage`'s own result (pokemon.c:2385-2634): the base formula
/// with the stat stages, the burn / GUTS halves and boosts and the trailing
/// `+2`, **before** the move script's separate `typecalc` step (STAB and the
/// type matchup, `Cmd_typecalc`, battle_script_commands.c:1274).  Callers that
/// want the whole strike want [`calc_damage_ctx`]; the ones that mirror a
/// script stopping at `CalculateBaseDamage` — `Cmd_trysetfutureattack`'s
/// `gWishFutureKnock.futureSightDmg` (battle_script_commands.c:8556-8560),
/// whose landing script runs no `typecalc` — read this half.
///
/// Returns `(damage, effectiveness_x10)`; an immune matchup returns `(0, 0)`
/// exactly like the whole calculation does.
pub fn calc_base_damage_ctx(
    dex: &crate::pokedex::Pokedex,
    chart: &TypeChart,
    attacker: &Mon,
    attacker_stages: &StatStages,
    attacker_status: StatusCondition,
    defender: &Mon,
    defender_stages: &StatStages,
    mv: &MoveData,
) -> (u32, u16) {
    calc_base_damage_with_power(dex, chart, attacker, attacker_stages, attacker_status,
        defender, defender_stages, mv, mv.power as u16)
}

fn calc_base_damage_with_power(
    dex: &crate::pokedex::Pokedex, chart: &TypeChart, attacker: &Mon,
    attacker_stages: &StatStages, attacker_status: StatusCondition,
    defender: &Mon, defender_stages: &StatStages, mv: &MoveData, power: u16,
) -> (u32, u16) {
    // Cmd_typecalc returns before the type table for Struggle. Its base
    // damage still uses the move's ordinary physical attack/defense stats.
    let eff_x10 = if mv.name == "STRUGGLE" { 10 } else {
        chart.effectiveness(dex, mv.type_id, defender)
    };
    if eff_x10 == 0 {
        return (0, 0);
    }

    (calc_base_damage_untyped_with_power(attacker,attacker_stages,attacker_status,defender,defender_stages,mv,power),eff_x10)
}

/// Native base arithmetic without matchup or STAB, for delayed attack storage.
pub fn calc_base_damage_untyped_ctx(
    attacker:&Mon, attacker_stages:&StatStages, attacker_status:StatusCondition,
    defender:&Mon, defender_stages:&StatStages, mv:&MoveData,
)->u32 {
    calc_base_damage_untyped_with_power(attacker,attacker_stages,attacker_status,defender,defender_stages,mv,mv.power as u16)
}

fn calc_base_damage_untyped_with_power(
    attacker:&Mon, attacker_stages:&StatStages, attacker_status:StatusCondition,
    defender:&Mon, defender_stages:&StatStages, mv:&MoveData, power:u16,
)->u32 {
    let mut power = power;
    // CalculateBaseDamage modifies gBattleMovePower before the formula.
    if attacker.hp <= attacker.max_hp / 3 {
        let pinch = matches!(
            (attacker.ability.as_deref(), mv.move_type.as_str()),
            (Some("OVERGROW"), "TYPE_GRASS")
                | (Some("BLAZE"), "TYPE_FIRE")
                | (Some("TORRENT"), "TYPE_WATER")
                | (Some("SWARM"), "TYPE_BUG")
        );
        if pinch {
            power = (power as u32 * 150 / 100) as u16;
        }
    }

    // Physical vs special split: Gen III physical types are
    // NORMAL/FIGHTING/FLYING/GROUND/ROCK/BUG/GHOST/POISON/STEEL.
    let physical = matches!(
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
    );
    let (atk, def) = if physical {
        // CHOICE BAND multiplies the physical Attack *stat* by 1.5 before the
        // stage modifier (`CalculateBaseDamage`, src/pokemon.c:2463-2464:
        // `attack = (150 * attack) / 100` — the special branch reads spAttack,
        // so only physical moves are boosted).
        let mut raw_attack = if attacker.held_behavior() == Some("CHOICE_BAND") {
            (attacker.attack as u32 * 150 / 100) as u16
        } else {
            attacker.attack
        };
        // CalculateBaseDamage boosts raw Attack for GUTS before stages;
        // its burn damage division below explicitly excludes GUTS.
        if attacker.ability.as_deref() == Some("GUTS")
            && !matches!(attacker_status, StatusCondition::None)
        {
            raw_attack = (raw_attack as u32 * 150 / 100) as u16;
        }
        let a = attacker_stages.apply(StatKind::Attack, raw_attack);
        // CalculateBaseDamage halves the raw Defense for explosion before
        // applying its stat stages; doubling the finished hit changes floors
        // and incorrectly doubles the trailing +2.
        let raw_defense = if mv.effect == "EFFECT_EXPLOSION" { defender.defense / 2 } else { defender.defense };
        (a as u32, defender_stages.apply(StatKind::Defense, raw_defense) as u32)
    } else {
        (
            attacker_stages.apply(StatKind::SpAtk, attacker.sp_atk) as u32,
            defender_stages.apply(StatKind::SpDef, defender.sp_def) as u32,
        )
    };

    // Base damage: every intermediate step is integer division (like the C).
    let level_term = 2 * attacker.level as u32 / 5 + 2;
    let mut dmg = atk * power as u32;
    dmg *= level_term;
    // agbcc's ARM __divsi3 returns zero on a zero divisor. Very small
    // Defense with explosion/negative stages can reach that path.
    dmg = dmg.checked_div(def).unwrap_or(0);
    dmg /= 50;
    if physical && matches!(attacker_status, StatusCondition::Burn)
        && attacker.ability.as_deref() != Some("GUTS")
    {
        dmg /= 2;
    }
    if dmg == 0 && physical {
        dmg = 1;
    }
    dmg += 2; // the trailing +2 of CalculateBaseDamage
    dmg
}

/// Ordered authored formula multipliers: attacker first, then defender,
/// each checking its own HP and using the same per-rule integer rounding.
pub fn apply_authored_damage_rules(mut dmg:u32,attacker:&crate::Mon,defender:&crate::Mon,mv:&MoveData)->u32 {
    let physical=matches!(mv.move_type.as_str(),"TYPE_NORMAL"|"TYPE_FIGHTING"|"TYPE_FLYING"|"TYPE_POISON"|"TYPE_GROUND"|"TYPE_ROCK"|"TYPE_BUG"|"TYPE_GHOST"|"TYPE_STEEL");
    use crate::authored_abilities::{get_for,DamageDirection};
    if let Some(ability)=get_for(attacker){dmg=ability.damage_amount(dmg,DamageDirection::Outgoing,mv,physical,attacker.hp,attacker.max_hp);}
    if let Some(ability)=get_for(defender){dmg=ability.damage_amount(dmg,DamageDirection::Incoming,mv,physical,defender.hp,defender.max_hp);}
    dmg
}

/// One damage calculation: [`calc_base_damage_ctx`] followed by the move
/// script's `typecalc` — STAB then the type table via `TypeCalc`.  Returns `(damage, effectiveness_x10)`; damage is 0 when the
/// move is immune.  This is the ordinary strike's number (`Cmd_damagecalc`,
/// battle_script_commands.c:1209-1223); a script that stops at
/// `CalculateBaseDamage` reads [`calc_base_damage_ctx`] directly.
pub fn calc_damage_ctx(
    dex: &crate::pokedex::Pokedex,
    chart: &TypeChart,
    attacker: &Mon,
    attacker_stages: &StatStages,
    attacker_status: StatusCondition,
    defender: &Mon,
    defender_stages: &StatStages,
    mv: &MoveData,
) -> (u16, u16) {
    calc_damage_ctx_with_power(dex, chart, attacker, attacker_stages, attacker_status,
        defender, defender_stages, mv, mv.power as u16)
}

/// Script-computed 16-bit base power (gDynamicBasePower), before integer
/// damage division and the trailing +2. The ROM move table remains 8-bit.
pub fn calc_damage_ctx_with_power(
    dex: &crate::pokedex::Pokedex, chart: &TypeChart, attacker: &Mon,
    attacker_stages: &StatStages, attacker_status: StatusCondition,
    defender: &Mon, defender_stages: &StatStages, mv: &MoveData, power: u16,
) -> (u16, u16) {
    let (base, eff_x10) = calc_base_damage_with_power(
        dex,
        chart,
        attacker,
        attacker_stages,
        attacker_status,
        defender,
        defender_stages,
        mv,
        power,
    );
    if eff_x10 == 0 {
        return (0, 0);
    }
    let mut dmg = base;
    // Cmd_typecalc applies STAB first, then each matching table entry.
    if mv.name != "STRUGGLE" {
        if attacker.type_ids.contains(&mv.type_id) {
            dmg = dmg * 15 / 10;
        }
        dmg = chart.modulate_damage(dex, mv.type_id, defender, dmg);
    }
    // Studio formula multipliers apply once after native type/STAB arithmetic.
    dmg=apply_authored_damage_rules(dmg,attacker,defender,mv);
    (dmg.min(u16::MAX as u32) as u16, eff_x10)
}

/// Back-compat wrapper with neutral stages and no status.
pub fn calc_damage(
    dex: &crate::pokedex::Pokedex,
    chart: &TypeChart,
    attacker: &Mon,
    defender: &Mon,
    mv: &MoveData,
) -> (u16, u16) {
    calc_damage_ctx(
        dex,
        chart,
        attacker,
        &StatStages::default(),
        StatusCondition::None,
        defender,
        &StatStages::default(),
        mv,
    )
}

#[cfg(test)]
mod spread_tests {
    use super::damage_spread;

    #[test]
    fn damage_spread_matches_decomp() {
        // randPercent = 100 - rand%16 (ApplyRandomDmgMultiplier).
        assert_eq!(damage_spread(100, 0), 100);
        assert_eq!(damage_spread(100, 7), 93);
        assert_eq!(damage_spread(100, 15), 85);
        // Floored at 1; zero passes through.
        assert_eq!(damage_spread(1, 15), 1);
        assert_eq!(damage_spread(0, 0), 0);
    }
}

/// Accuracy check: `rand % 100 < accuracy` (accuracy 0 means never-miss,
/// and effective accuracy above 100 from stages always hits).
pub fn move_hits(accuracy: u32, roll: u32) -> bool {
    if accuracy == 0 {
        return true;
    }
    roll % 100 < accuracy
}

/// FRLG damage spread (ApplyRandomDmgMultiplier,
/// battle_script_commands.c:1558): the final hit takes
/// `100 - rand%16` percent (85..=100 in 1% steps), floored at 1.
/// `roll_mod16` is the raw `rand % 16` draw (0..15). Zero damage passes
/// through unchanged (the decomp guards on `gBattleMoveDamage != 0`).
pub fn damage_spread(dmg: u32, roll_mod16: u8) -> u32 {
    if dmg == 0 {
        return 0;
    }
    let pct = 100u32 - (roll_mod16 % 16) as u32;
    let v = dmg * pct / 100;
    v.max(1)
}

/// Accuracy/evasion stage ratio table (`sAccuracyStageRatios` in
/// battle_script_commands.c): buff -6..+6 -> (dividend, divisor) applied to
/// the move's base accuracy.
const ACC_EFF_STAGE_RATIOS: [(u32, u32); 13] = [
    (33, 100),
    (36, 100),
    (43, 100),
    (50, 100),
    (60, 100),
    (75, 100),
    (1, 1),
    (133, 100),
    (166, 100),
    (2, 1),
    (233, 100),
    (133, 50),
    (3, 1),
];

/// Effective accuracy percentage after accuracy/evasion stages (decomp
/// `Cmd_accuracycheck`): `buff = acc_stage - eva_stage` clamped to -6..+6,
/// then `ratio_dividend * base_acc / ratio_divisor`. Base accuracy 0
/// (never-miss sentinel) stays always-hit.
pub fn accuracy_eff(accuracy: u8, acc_stage: i8, eva_stage: i8) -> u32 {
    if accuracy == 0 {
        return 101; // always hits: `roll % 100 < 101`
    }
    let buff = (acc_stage - eva_stage).clamp(-6, 6);
    let (num, den) = ACC_EFF_STAGE_RATIOS[(buff + 6) as usize];
    num as u32 * accuracy as u32 / den
}

/// Critical-hit stage from focus energy / high-crit moves
/// (decomp `Cmd_critcalc` - the held-item effects are omitted here).
pub fn crit_stage(focus_energy: bool, high_crit: bool) -> u8 {
    let mut stage = 2 * (focus_energy as u8) + (high_crit as u8);
    if usize::from(stage) >= CRIT_CHANCES.len() {
        stage = (CRIT_CHANCES.len() - 1) as u8;
    }
    stage
}

/// `sCriticalHitChance`: 1/N chance per stage. Crit if `roll % N == 0`.
pub const CRIT_CHANCES: [u32; 5] = [16, 8, 4, 3, 2];

/// Roll the critical hit (decomp: `!(Random() % sCriticalHitChance[stage])`).
pub fn crit_rolls(stage: u8, roll: u32) -> bool {
    let n = CRIT_CHANCES[stage as usize];
    roll % n == 0
}

/// Whether the move's effect id grants a +1 high-crit stage (decomp
/// `Cmd_critcalc`: HIGH_CRITICAL / SKY_ATTACK / BLAZE_KICK / POISON_TAIL).
pub fn move_high_crit(effect: &str) -> bool {
    matches!(
        effect,
        "EFFECT_HIGH_CRITICAL" | "EFFECT_SKY_ATTACK" | "EFFECT_BLAZE_KICK" | "EFFECT_POISON_TAIL"
    )
}

/// The runner's own half of `IsRunningFromBattleImpossible`
/// (src/battle_main.c:3002-3050). The two ability/type facts the caller owns
/// (the port's type ids come from the dex) plus the volatile bits the engine
/// keeps beside the battle mon.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RunState {
    /// The runner is a Steel type — MAGNET_PULL only holds it then
    /// (`IS_BATTLER_OF_TYPE(TYPE_STEEL)`, :3037-3040).
    pub is_steel: bool,
    /// The runner is neither FLYING-typed nor LEVITATE — ARENA_TRAP only
    /// holds it then (`:3026-3028`).
    pub is_grounded: bool,
    /// `status2 & (STATUS2_ESCAPE_PREVENTION | STATUS2_WRAPPED)
    /// | status3 & STATUS3_ROOTED` (:3045-3049).
    pub forbidden: bool,
}

/// `IsRunningFromBattleImpossible`'s verdict: which side of the check refuses
/// (the ROM picks a different line for each, `MULTISTRING_CHOOSER` 2 vs 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunCheck {
    /// `BATTLE_RUN_SUCCESS` — the speed formula decides.
    Success,
    /// A foe ability pins the runner: SHADOW_TAG, ARENA_TRAP on a grounded
    /// runner, MAGNET_PULL on a Steel one (:3018-3040). The ROM prints
    /// STRINGID_PREVENTSESCAPE ("{foe} prevents escape with {ability}!").
    Prevented,
    /// ESCAPE_PREVENTION / WRAPPED / ROOTED hold the runner (:3045-3049):
    /// STRINGID_CANTESCAPE ("Can't escape!").
    Forbidden,
}

/// The foe-ability half of the check, in the ROM's order
/// (src/battle_main.c:3018-3040).
pub fn run_check(player: &Mon, enemy: &Mon, state: RunState) -> RunCheck {
    if player.held_behavior() == Some("SMOKE_BALL") || crate::abilities::run_away(player.ability.as_deref()) {
        return RunCheck::Success;
    }
    match enemy.ability.as_deref() {
        Some("SHADOW_TAG") => return RunCheck::Prevented,
        Some("ARENA_TRAP") if state.is_grounded => return RunCheck::Prevented,
        Some("MAGNET_PULL") if state.is_steel => return RunCheck::Prevented,
        _ => {}
    }
    if state.forbidden {
        return RunCheck::Forbidden;
    }
    RunCheck::Success
}

/// Whether an admitted ordinary escape needs no RNG. A faster runner still
/// increments runTries; see [`escape::attempt`] for the command's accounting.
pub fn run_is_free(player: &Mon, enemy: &Mon) -> bool {
    player.held_behavior() == Some("SMOKE_BALL")
        || crate::abilities::run_away(player.ability.as_deref())
        || player.speed >= enemy.speed
}

/// Compatibility wrapper for ordinary RUN admission plus the speed command.
/// Faint-replacement NO calls [`escape::attempt`] directly, bypassing traps.
pub fn try_run(player: &Mon, enemy: &Mon, run_tries: u8, rand256: u32, state: RunState) -> bool {
    run_check(player, enemy, state) == RunCheck::Success
        && escape::attempt(player, enemy, run_tries, false, || rand256).escaped
}

/// One recipient's share of one fainted foe's exp — `Cmd_getexp`'s own
/// redistribution (src/battle_script_commands.c:3113-3187).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpAward {
    /// Index into the party given to [`exp_awards`].
    pub slot: usize,
    pub gained: u32,
    /// `IsTradedMon(mon)`: the message says "gained a boosted" instead of
    /// "gained" (STRINGID_ABOOSTED, :3279-3286).
    pub boosted: bool,
}

/// `Cmd_getexp` case 1/2: `base = expYield * level / 7` is split over the
/// ALIVE participants sent in; while any EXP_SHARE holder is alive the
/// participant slice halves (`(base/2)/participants`) and every holder
/// additionally earns `(base/2)/holders` even sitting out. Then a LUCKY_EGG
/// holder's take is ×1.5, a trainer battle ×1.5 and a traded mon ×1.5 — each
/// step truncating. Fainted, level-100 and non-participating non-holders earn
/// nothing, and a missing recipient (`gPlayerParty[i]` empty) is skipped by
/// the caller's own party length.
///
/// Both engines share this: the singles battle's faint step and the doubles
/// session's own `grant_faint_exp` (M824/M825).
pub fn exp_awards(
    party: &[Mon],
    base: u32,
    participants: &[usize],
    is_trainer: bool,
) -> Vec<ExpAward> {
    let alive: Vec<usize> = (0..party.len()).filter(|&i| party[i].hp > 0).collect();
    let via_sent_in = alive
        .iter()
        .filter(|i| participants.contains(i))
        .count()
        .max(1);
    let share_holders = alive
        .iter()
        .copied()
        .filter(|&i| party[i].held_behavior() == Some("EXP_SHARE"))
        .collect::<Vec<_>>();
    let (part_exp, share_exp) = if !share_holders.is_empty() {
        (
            (base / 2 / via_sent_in as u32).max(1),
            (base / 2 / share_holders.len() as u32).max(1),
        )
    } else {
        ((base / via_sent_in as u32).max(1), 0)
    };
    let mut out = Vec::new();
    for (i, mon) in party.iter().enumerate() {
        let participant = participants.contains(&i);
        let shares = mon.held_behavior() == Some("EXP_SHARE");
        if (!participant && !shares) || mon.hp == 0 || mon.level >= 100 {
            continue;
        }
        let mut value =
            if participant { part_exp } else { 0 } + if shares { share_exp } else { 0 };
        if mon.held_behavior() == Some("LUCKY_EGG") {
            value = value * 150 / 100;
        }
        if is_trainer {
            value = value * 150 / 100;
        }
        let boosted = mon.traded;
        if boosted {
            value = value * 150 / 100;
        }
        out.push(ExpAward { slot: i, gained: value, boosted });
    }
    out
}

/// Cmd_accuracycheck for TRICK / LOCK_ON / MIND_READER (100 accuracy, Normal type). Ability and
/// item multipliers truncate separately; HUSTLE applies even at zero power
/// because the native check tests the move's physical type, not damage.
pub fn normal_status_accuracy(actor:&Mon,acc:i8,target:&Mon,evasion:i8,foresight:bool,weather:u8)->u32 {
    status_accuracy(actor,acc,target,evasion,foresight,weather,100,true)
}

/// Native status accuracy after protection/sure-hit gates. The caller supplies
/// the listed base and Gen III physical type classification; zero power alone
/// does not exempt a physical type from HUSTLE. Thunder's weather override and
/// custom ENIGMA hold effects are outside this fixed-status calculation.
pub fn status_accuracy(actor:&Mon,acc:i8,target:&Mon,evasion:i8,foresight:bool,weather:u8,base:u8,physical:bool)->u32 {
    let mut calc=accuracy_eff(base,acc,if foresight {0} else {evasion});
    if actor.ability.as_deref()==Some("COMPOUND_EYES") {calc=calc*130/100;}
    if target.ability.as_deref()==Some("SAND_VEIL") && weather==3 {calc=calc*80/100;}
    if physical && actor.ability.as_deref()==Some("HUSTLE") {calc=calc*80/100;}
    match target.held_behavior() {
        Some("BRIGHT_POWDER")=>calc*90/100,
        Some("LAX_INCENSE")=>calc*95/100,
        _=>calc,
    }
}

/// Cmd_tryswapitems' item/ability gates, after battle-type and knocked-off
/// checks. The ability check belongs only to the target, and runs after
/// forbidden items so mail/ENIGMA never display a STICKY HOLD activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrickItemCheck { Allowed, Failed, StickyHold }

pub fn trick_item_check(actor:&Mon,target:&Mon)->TrickItemCheck {
    let forbidden=|item:Option<&str>| item.is_some_and(|name|
        name=="ENIGMA_BERRY" || crate::mail::index_of(name).is_some());
    if (actor.held_item.is_none() && target.held_item.is_none())
        || forbidden(actor.held_behavior()) || forbidden(target.held_behavior()) {
        TrickItemCheck::Failed
    } else if target.ability.as_deref()==Some("STICKY_HOLD") {
        TrickItemCheck::StickyHold
    } else {TrickItemCheck::Allowed}
}

/// WONDER_GUARD (battle_main.c IsTypesWonderGuardImmune): only SUPER
/// EFFECTIVE hits land. Everything else — including status moves and
/// weather — is blocked (the decomp checks the type effectiveness of the
/// move against the defender's types).
pub fn wonder_guard_blocks(dex: &crate::pokedex::Pokedex, chart: &TypeChart, mv: &MoveData, defender: &Mon) -> bool {
    if mv.name == "STRUGGLE" || defender.ability.as_deref() != Some("WONDER_GUARD") {
        return false;
    }
    // The ROM's guard also requires `gBattleMoves[move].power`
    // (battle_script_commands.c:1554-1556): a status move walks right past
    // WONDER_GUARD's line.
    mv.power != 0 && chart.effectiveness(dex, mv.type_id, defender) <= 10
}

/// `sMovesForbiddenToCopy` (src/battle_script_commands.c:707-729). The ROM
/// keeps one table with two sentinels: the first four names are the MIMIC /
/// SKETCH segment (`MIMIC_FORBIDDEN_END` = 0xFFFE) and the rest extend the
/// list for METRONOME / ASSIST (`METRONOME_FORBIDDEN_END` ==
/// `ASSIST_FORBIDDEN_END` = 0xFFFF).
pub const MIMIC_FORBIDDEN: &[&str] = &["METRONOME", "STRUGGLE", "SKETCH", "MIMIC"];

/// The full list — METRONOME and ASSIST scan all the way to the second
/// sentinel.
pub const METRONOME_FORBIDDEN: &[&str] = &[
    "METRONOME",
    "STRUGGLE",
    "SKETCH",
    "MIMIC",
    "COUNTER",
    "MIRROR_COAT",
    "PROTECT",
    "DETECT",
    "ENDURE",
    "DESTINY_BOND",
    "SLEEP_TALK",
    "THIEF",
    "FOLLOW_ME",
    "SNATCH",
    "HELPING_HAND",
    "COVET",
    "TRICK",
    "FOCUS_PUNCH",
];

/// `IsMoveUncopyableByMimic` (:7469-7476): the scan stops at the first
/// sentinel, so only the four-name segment gates MIMIC / SKETCH.
pub fn mimic_forbidden(move_name: &str) -> bool {
    MIMIC_FORBIDDEN.contains(&move_name)
}

/// METRONOME's and ASSIST's scan (:7527-7541, :9116).
pub fn metronome_forbidden(move_name: &str) -> bool {
    METRONOME_FORBIDDEN.contains(&move_name)
}

/// `IsTwoTurnsMove` (src/battle_util.c): the charge-up family Sleep Talk
/// refuses to call — SOLAR_BEAM, the semi-invulnerable pairs, SKULL_BASH,
/// RAZOR_WIND and SKY_ATTACK all carry one of these effect ids.
pub fn is_two_turn_move(effect: &str) -> bool {
    matches!(
        effect,
        "EFFECT_SOLAR_BEAM"
            | "EFFECT_SEMI_INVULNERABLE"
            | "EFFECT_SKULL_BASH"
            | "EFFECT_RAZOR_WIND"
            | "EFFECT_SKY_ATTACK"
    )
}

/// `IsInvalidForSleepTalkOrAssist` (:7834-7844): the moves neither the
/// sleeper nor the assister may call for themselves.
pub fn invalid_for_sleep_talk_or_assist(move_name: &str) -> bool {
    matches!(
        move_name,
        "NONE" | "SLEEP_TALK" | "ASSIST" | "MIRROR_MOVE" | "METRONOME"
    )
}

/// The switch-in SPIKES bill's gate (Cmd_switchineffects,
/// src/battle_script_commands.c:4971-4975): the hurt lands on everything that
/// walks in *except* a Flying-type and anything holding LEVITATE — the entry
/// hazard never touches a floater.
pub fn spikes_catch(
    dex: &crate::pokedex::Pokedex,
    ability: Option<&str>,
    type_ids: &[u8],
) -> bool {
    if ability == Some("LEVITATE") {
        return false;
    }
    let flying = dex.type_id("TYPE_FLYING");
    !type_ids.iter().any(|t| Some(*t) == flying)
}

/// HIDDEN_POWER's IV-derived power and type — `Cmd_hiddenpowercalc`,
/// src/battle_script_commands.c:8503-8535 (the FR/LG revision: bit 1 of each
/// IV feeds the power, bit 0 the type, both read HP / Atk / Def / Spe / SpA /
/// SpD). Returns (power 30..70, TYPE_* id) — the type id skips NORMAL and
/// MYSTERY, so it lands in 1..=17 with TYPE_NORMAL never produced.
pub fn hidden_power(ivs: &[u8; 6]) -> (u8, u8) {
    let power_bits = u32::from((ivs[0] & 2) >> 1)
        | u32::from(ivs[1] & 2)
        | u32::from((ivs[2] & 2) << 1)
        | u32::from((ivs[3] & 2) << 2)
        | u32::from((ivs[4] & 2) << 3)
        | u32::from((ivs[5] & 2) << 4);
    let type_bits = u32::from(ivs[0] & 1)
        | u32::from((ivs[1] & 1) << 1)
        | u32::from((ivs[2] & 1) << 2)
        | u32::from((ivs[3] & 1) << 3)
        | u32::from((ivs[4] & 1) << 4)
        | u32::from((ivs[5] & 1) << 5);

    let power = (40 * power_bits / 63 + 30) as u8;
    // NUMBER_OF_MON_TYPES (18) - 3 keeps NORMAL and MYSTERY out of the range.
    let mut type_id = ((18 - 3) * type_bits / 63 + 1) as u8;
    if type_id >= 9 {
        // TYPE_MYSTERY is skipped by the ROM's `if (type >= TYPE_MYSTERY) type++`.
        type_id += 1;
    }
    (power, type_id)
}

/// `GetHPBarLevel` (src/battle_interface.c:2165-2184): the healthbar's five
/// readings — full HP, then the 48-pixel bar's `> 24` green / `> 9` yellow /
/// `> 0` red bands, and empty for a fainted mon (`GetScaledHPFraction`,
/// :2155-2163, shows any living HP as at least one pixel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HpBarLevel {
    Full,
    Green,
    Yellow,
    Red,
    Empty,
}

/// `GetScaledHPFraction(hp, max_hp, 48)`.
pub fn scaled_hp_fraction(hp: u16, max_hp: u16) -> u32 {
    if max_hp == 0 {
        return 0;
    }
    let result = hp as u32 * 48 / max_hp as u32;
    if result == 0 && hp > 0 {
        1
    } else {
        result
    }
}

/// `sWhiteOutMoneyLossMultipliers` (src/overworld.c:227): the badge tier
/// multiplier of the whiteout penalty.
pub const WHITEOUT_LOSS_MULT: [u32; 9] = [2, 4, 6, 9, 12, 16, 20, 25, 30];

/// `ComputeWhiteOutMoneyLoss` (src/overworld.c:260): the highest party level
/// × 4 × the badge-tier multiplier, capped at the wallet. The battle's
/// `getmoneyreward` prints the same number the overworld later takes away
/// (src/battle_script_commands.c:5403), so both sides share this.
pub fn whiteout_money_loss(top_level: u8, badge_count: u8, money: u32) -> u32 {
    let loss = top_level as u32 * 4 * WHITEOUT_LOSS_MULT[(badge_count as usize).min(8)];
    loss.min(money)
}

/// The level `hp`/`max_hp` shows on the healthbar.
pub fn hp_bar_level(hp: u16, max_hp: u16) -> HpBarLevel {
    if hp == max_hp {
        return HpBarLevel::Full;
    }
    let fraction = scaled_hp_fraction(hp, max_hp);
    if fraction > 48 * 50 / 100 {
        HpBarLevel::Green
    } else if fraction > 48 * 20 / 100 {
        HpBarLevel::Yellow
    } else if fraction > 0 {
        HpBarLevel::Red
    } else {
        HpBarLevel::Empty
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn leech_seed_accuracy_keeps_special_type_and_integer_modifier_order() {
        let d=crate::Pokedex::load();let mut actor=Mon::new(&d,"SNORLAX",30,&["LEECH_SEED"]);
        let mut target=Mon::new(&d,"SNORLAX",30,&["SPLASH"]);
        actor.ability=Some("HUSTLE".into());target.ability=None;target.held_item=None;
        assert_eq!(status_accuracy(&actor,0,&target,6,false,0,90,false),29);
        assert_eq!(status_accuracy(&actor,0,&target,6,false,0,90,true),23);
        assert_eq!(status_accuracy(&actor,0,&target,6,true,0,90,false),90);
        actor.ability=Some("COMPOUND_EYES".into());target.ability=Some("SAND_VEIL".into());target.held_item=Some("BRIGHT_POWDER".into());
        assert_eq!(status_accuracy(&actor,0,&target,6,false,3,90,false),26,"29 -> 37 -> 29 -> 26");
    }

    #[test]
    fn trick_accuracy_uses_native_stages_and_separate_integer_modifiers() {
        let d=crate::Pokedex::load();
        let mut actor=Mon::new(&d,"SNORLAX",30,&["TRICK"]);
        let mut target=Mon::new(&d,"SNORLAX",30,&["SPLASH"]);
        actor.ability=None;target.ability=None;
        assert_eq!(normal_status_accuracy(&actor,0,&target,6,false,0),33);
        assert_eq!(normal_status_accuracy(&actor,0,&target,6,true,0),100);
        actor.ability=Some("COMPOUND_EYES".into());target.ability=Some("SAND_VEIL".into());
        assert_eq!(normal_status_accuracy(&actor,0,&target,6,false,3),33,"33 -> 42 -> 33, not 34");
        target.held_item=Some("BRIGHT_POWDER".into());
        assert_eq!(normal_status_accuracy(&actor,0,&target,6,false,3),29);
        actor.ability=Some("HUSTLE".into());target.held_item=Some("LAX_INCENSE".into());
        assert_eq!(normal_status_accuracy(&actor,0,&target,6,false,3),19,"zero power does not exempt Normal TRICK from HUSTLE");
        actor.ability=None;target.ability=None;target.held_item=None;
        assert_eq!(normal_status_accuracy(&actor,6,&target,-6,false,0),300);
    }

    #[test]
    fn trick_forbidden_items_precede_target_sticky_hold() {
        let d=crate::Pokedex::load();
        let mut actor=Mon::new(&d,"SNORLAX",30,&["TRICK"]);
        let mut target=Mon::new(&d,"SNORLAX",30,&["SPLASH"]);
        actor.held_item=Some("CHARCOAL".into());target.held_item=Some("SILK_SCARF".into());
        actor.ability=Some("STICKY_HOLD".into());target.ability=None;
        assert_eq!(trick_item_check(&actor,&target),TrickItemCheck::Allowed);
        target.ability=Some("STICKY_HOLD".into());
        assert_eq!(trick_item_check(&actor,&target),TrickItemCheck::StickyHold);
        for item in crate::mail::MAIL_ITEMS.into_iter().chain(["ENIGMA_BERRY"]) {
            for actor_holds in [false,true] {
                actor.held_item=Some(if actor_holds {item} else {"CHARCOAL"}.into());
                target.held_item=Some(if actor_holds {"SILK_SCARF"} else {item}.into());
                assert_eq!(trick_item_check(&actor,&target),TrickItemCheck::Failed,"{item}, actor={actor_holds}");
            }
        }
        actor.held_item=None;target.held_item=None;
        assert_eq!(trick_item_check(&actor,&target),TrickItemCheck::Failed);
    }

    use super::*;

    /// M1076: the held-item tables the two engines now share. The flavor
    /// table is `sPokeblockFlavorCompatibilityTable` (pokemon.c:1398-1426,
    /// rows in NATURE_* order) and the pinch berries are
    /// `HOLD_EFFECT_ATTACK_UP`..`_SP_DEFENSE_UP` (battle_util.c:2655-2688).
    #[test]
    fn held_item_tables_match_the_decomp() {
        // Bold (5) dislikes spicy; Rash (19) dislikes smart (bitter); Lonely
        // (1) likes cool (spicy) and dislikes tough (sour).
        assert_eq!(flavor_relation(5, 0), -1, "Bold dislikes spicy");
        assert_eq!(flavor_relation(19, 3), -1, "Rash dislikes bitter");
        assert_eq!(flavor_relation(1, 0), 1, "Lonely likes spicy");
        assert_eq!(flavor_relation(1, 4), -1, "Lonely dislikes sour");
        assert_eq!(flavor_relation(0, 0), 0, "Hardy is indifferent");
        // Every nature has a hater column somewhere (the berries rely on it).
        for flavor in 0..5u8 {
            assert!(
                (0..25u8).any(|n| flavor_relation(n, flavor) < 0),
                "some nature dislikes flavor {flavor}"
            );
        }
        assert_eq!(flavor_berry_flavor("FIGY_BERRY"), Some(0));
        assert_eq!(flavor_berry_flavor("IAPAPA_BERRY"), Some(4));
        assert_eq!(flavor_berry_flavor("SITRUS_BERRY"), None);
        assert_eq!(pinch_stat_berry("LIECHI_BERRY"), Some(StatKind::Attack));
        assert_eq!(pinch_stat_berry("APICOT_BERRY"), Some(StatKind::SpDef));
        assert_eq!(pinch_stat_berry("STARF_BERRY"), None);
        // WHITE_HERB's sweep: every negative stage snaps back, positives and
        // accuracy/evasion included in the wipe stay as they were.
        let mut st = StatStages {
            attack: -2,
            defense: 1,
            evasion: -1,
            ..StatStages::default()
        };
        assert!(st.restore_lowered());
        assert_eq!((st.attack, st.defense, st.evasion), (0, 1, 0));
        assert!(!StatStages::default().restore_lowered(), "nothing to do");
    }

    /// M1048: `calc_damage_ctx` is [`calc_base_damage_ctx`] plus the move
    /// script's `typecalc` — the split `Cmd_trysetfutureattack` reads (its
    /// `futureSightDmg` stops at `CalculateBaseDamage`, and
    /// `BattleScript_MonTookFutureAttack` never runs `typecalc`). The whole
    /// hit applies STAB first, then the matching type-table entries.
    #[test]
    fn typecalc_uses_stab_then_table_order_and_exact_quarter_damage() {
        let d = Pokedex::load(); let c = TypeChart::load();
        let fire = d.type_id("TYPE_FIRE").unwrap();
        let water = d.type_id("TYPE_WATER").unwrap();
        let dragon = d.type_id("TYPE_DRAGON").unwrap();
        let grass = d.type_id("TYPE_GRASS").unwrap();
        let bug = d.type_id("TYPE_BUG").unwrap();
        let mut target = Mon::new(&d, "SQUIRTLE", 10, &[]); target.ability = None;
        target.type_ids = vec![water, dragon];
        assert_eq!(c.modulate_damage(&d, fire, &target, 20), 5, "quarter, not one fifth");
        assert_eq!(c.modulate_damage(&d, fire, &target, 1), 1, "each nonimmune step floors at one");
        for types in [vec![water, grass], vec![grass, water]] {
            target.type_ids = types;
            assert_eq!(c.modulate_damage(&d, fire, &target, 15), 14, "water precedes grass in ROM table");
        }
        target.type_ids = vec![water, water];
        assert_eq!(c.modulate_damage(&d, fire, &target, 20), 10, "duplicate type applies once");
        let mut actor = Mon::new(&d, "CHARMANDER", 10, &[]);
        actor.sp_atk = 50; actor.ability = None; target.sp_def = 50;
        let mut mv = d.move_("EMBER").unwrap().clone(); mv.power = 45;
        let stages = StatStages::default();
        assert_eq!(calc_base_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv).0, 7);
        assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv), (5, 5), "7 -> STAB 10 -> half 5");
        target.type_ids = vec![water, dragon];
        assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv), (2, 2), "7 -> 10 -> 5 -> 2, summary remains truncated x10");
        target.type_ids = vec![grass, bug];
        assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv), (40, 40));
    }

    #[test]
    fn struggle_uses_base_damage_against_every_type_and_ignores_wonder_guard() {
        let dex = Pokedex::load();
        let chart = TypeChart::load();
        let actor = Mon::new(&dex, "RATICATE", 40, &[]);
        let mut target = Mon::new(&dex, "HAUNTER", 33, &[]);
        let mv = dex.move_("STRUGGLE").unwrap();
        let stages = StatStages::default();
        let base = calc_base_damage_untyped_ctx(&actor, &stages, StatusCondition::None, &target, &stages, mv);
        assert!(base > 0);
        target.ability = Some("WONDER_GUARD".into());
        for kind in ["TYPE_GHOST", "TYPE_ROCK", "TYPE_STEEL", "TYPE_NORMAL"] {
            target.type_ids = vec![dex.type_id(kind).unwrap()];
            assert!(!wonder_guard_blocks(&dex, &chart, mv, &target));
            assert_eq!(calc_damage_ctx(&dex, &chart, &actor, &stages, StatusCondition::None,
                &target, &stages, mv), (base as u16, 10), "{kind}");
        }
    }

    #[test]
    fn the_typecalc_split_leaves_the_whole_hit_alone() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let ala = Mon::new(&d, "ALAKAZAM", 30, &[]); // PSYCHIC: STAB on PSYCHIC
        let lax = Mon::new(&d, "SNORLAX", 40, &[]);
        let mv = d.move_("PSYCHIC").unwrap().clone();
        let st = StatStages::default();
        let (base, eff) =
            calc_base_damage_ctx(&d, &c, &ala, &st, StatusCondition::None, &lax, &st, &mv);
        let (whole, whole_eff) =
            calc_damage_ctx(&d, &c, &ala, &st, StatusCondition::None, &lax, &st, &mv);
        assert_eq!(eff, whole_eff);
        assert_eq!(whole as u32, base * 15 / 10 * eff as u32 / 10, "base × STAB × type");
        assert!(whole > base as u16, "STAB and the matchup are the tail's");
        // Pinch abilities are already applied to power in the base half;
        // this full-health Psychic example does not activate any of them.
        assert_eq!(
            calc_base_damage_ctx(&d, &c, &ala, &st, StatusCondition::None, &lax, &st, &mv).0,
            base,
            "the base half is deterministic"
        );
    }

    #[test]
    fn wonder_guard_only_blocks_non_supereffective() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        // SHEDINJA carries WONDER_GUARD (Bug/Ghost).
        let shed = Mon::new(&d, "SHEDINJA", 50, &[]);
        assert_eq!(shed.ability.as_deref(), Some("WONDER_GUARD"));
        let psychic = d.move_("PSYCHIC").unwrap().clone(); // vs Poison-half: SE
        let normal = d.move_("TACKLE").unwrap().clone();
        // Shedinja's types: Bug/Ghost — Psychic is ×2 (Ghost weakness? no:
        // Psychic vs Ghost is neutral; vs Bug ×2 via ... verify via the
        // helper itself for both polarities on real chart data).
        let se = c.effectiveness(&d, psychic.type_id, &shed);
        let neutral = c.effectiveness(&d, normal.type_id, &shed);
        // One of them is >10: the block applies only to the ≤10 one.
        assert_ne!(se, neutral, "the two moves must differ against Shedinja");
        assert_eq!(
            wonder_guard_blocks(&d, &c, &psychic, &shed),
            se <= 10
        );
        assert_eq!(
            wonder_guard_blocks(&d, &c, &normal, &shed),
            neutral <= 10
        );
        // A non-Wonder Guard mon never blocks.
        let mut rat = Mon::new(&d, "RATTATA", 5, &[]);
        rat.ability = None;
        assert!(!wonder_guard_blocks(&d, &c, &normal, &rat));
        // The ROM's guard carries a `&& power` term
        // (battle_script_commands.c:1554-1556): a 0-power status move walks
        // straight past it even when its type would be "not very effective".
        let mut status = normal.clone();
        status.power = 0;
        assert!(
            !wonder_guard_blocks(&d, &c, &status, &shed),
            "a status move is never stopped by WONDER_GUARD"
        );
    }

    /// HIDDEN_POWER reads bit 1 of every IV for the power and bit 0 for the
    /// type (Cmd_hiddenpowercalc, src/battle_script_commands.c:8503-8535).
    /// `sMovesForbiddenToCopy`'s two segments (battle_script_commands.c:
    /// 707-729): the four-name MIMIC block, then the rest up to the second
    /// sentinel that METRONOME and ASSIST scan.
    #[test]
    fn forbidden_tables_keep_their_two_segments() {
        assert_eq!(
            MIMIC_FORBIDDEN,
            &["METRONOME", "STRUGGLE", "SKETCH", "MIMIC"],
            "the first segment ends at MIMIC_FORBIDDEN_END"
        );
        assert_eq!(METRONOME_FORBIDDEN.len(), 18, "the full table");
        for name in MIMIC_FORBIDDEN {
            assert!(
                METRONOME_FORBIDDEN.contains(name),
                "{name} opens both segments"
            );
        }
        // The segment boundary is what MIMIC and METRONOME disagree about.
        for name in ["COUNTER", "PROTECT", "SLEEP_TALK", "FOCUS_PUNCH"] {
            assert!(!mimic_forbidden(name), "{name} is copyable by MIMIC");
            assert!(metronome_forbidden(name), "{name} is barred to METRONOME");
        }
        // IsInvalidForSleepTalkOrAssist (:7834-7844).
        for name in ["NONE", "SLEEP_TALK", "ASSIST", "MIRROR_MOVE", "METRONOME"] {
            assert!(invalid_for_sleep_talk_or_assist(name), "{name} is out");
        }
        for name in ["TACKLE", "SURF", "STRUGGLE"] {
            assert!(!invalid_for_sleep_talk_or_assist(name), "{name} is fine");
        }
    }

    #[test]
    fn hidden_power_follows_the_ivs() {
        // All 31s: every power bit and every type bit is set → the maximum
        // power and the last type in the table (DARK, id 17).
        assert_eq!(hidden_power(&[31; 6]), (70, 17));
        // All 0s: no bits at all → the minimum power, and type id 1 (the
        // first slot after NORMAL is skipped by the `+ 1`).
        assert_eq!(hidden_power(&[0; 6]), (30, 1));
        // Bit 1 of HP alone is the lowest power step; no type bit is set.
        assert_eq!(hidden_power(&[2, 0, 0, 0, 0, 0]), (30, 1));
        // Bit 0 of SpD is typeBits 32 → (15*32)/63 + 1 = 8 (STEEL).
        assert_eq!(hidden_power(&[0, 0, 0, 0, 0, 1]), (30, 8));
        // Bit 0 of Atk (2) plus bit 0 of SpD (32) is typeBits 34 →
        // (15*34)/63 + 1 = 9, which the ROM bumps past TYPE_MYSTERY to 10
        // (FIRE) — the only hole in the mapping.
        assert_eq!(hidden_power(&[0, 1, 0, 0, 0, 1]), (30, 10));
        // Every IV spread lands in the legal type range and never on NORMAL
        // or MYSTERY.
        for a in [0u8, 1, 2, 3, 17, 31] {
            for b in [0u8, 7, 31] {
                let ivs = [a, b, a ^ b, b, a, 31 - a];
                let (power, type_id) = hidden_power(&ivs);
                assert!((30..=70).contains(&power), "power {power} for {ivs:?}");
                assert!((1..=17).contains(&type_id), "type {type_id} for {ivs:?}");
                assert_ne!(type_id, 9, "TYPE_MYSTERY is skipped");
            }
        }
    }

    #[test]
    fn run_blockers_stop_flight() {
        let d = Pokedex::load();
        let fast = Mon::new(&d, "PIDGEY", 10, &[]);
        let mut slow = Mon::new(&d, "GEODUDE", 5, &[]);
        slow.speed = 1;
        let steel = RunState { is_steel: true, ..Default::default() };
        let ground = RunState { is_grounded: true, ..Default::default() };
        assert!(try_run(&fast, &slow, 0, 255, ground), "faster always escapes");
        // ARENA_TRAP blocks a grounded runner, flying (or LEVITATE) shrugs it
        // off (`IS_BATTLER_OF_TYPE(TYPE_FLYING)` / ABILITY_LEVITATE, :3026).
        slow.ability = Some("ARENA_TRAP".into());
        assert!(!try_run(&fast, &slow, 0, 0, ground));
        assert!(try_run(&fast, &slow, 0, 0, Default::default()), "PIDGEY flies away");
        slow.ability = Some("SHADOW_TAG".into());
        assert!(!try_run(&fast, &slow, 0, 0, ground));
        // MAGNET_PULL blocks only a Steel player.
        slow.ability = Some("MAGNET_PULL".into());
        assert!(try_run(&fast, &slow, 0, 0, ground));
        assert!(!try_run(&fast, &slow, 0, 0, steel));
    }

    use crate::pokedex::Pokedex;

    #[test]
    fn signed_typecalc_preserves_hp_packets_and_rounds_only_zero() {
        let c = TypeChart::load();
        let d = Pokedex::shared();
        let electric = d.type_id("TYPE_ELECTRIC").unwrap();
        let mut mon = Mon::new(d, "PIDGEY", 5, &[]);
        mon.type_ids = vec![d.type_id("TYPE_GRASS").unwrap(), d.type_id("TYPE_DRAGON").unwrap()];
        assert_eq!(c.modulate_damage_signed(d, electric, &mon, -12), -3);
        assert_eq!(c.modulate_damage_signed(d, electric, &mon, -3), 1);
        assert_eq!(c.modulate_damage_signed(d, electric, &mon, 0), 1);
        mon.type_ids = vec![d.type_id("TYPE_GROUND").unwrap()];
        assert_eq!(c.modulate_damage_signed(d, electric, &mon, -12), 0);
        mon.type_ids = vec![d.type_id("TYPE_WATER").unwrap(), d.type_id("TYPE_FLYING").unwrap()];
        assert_eq!(c.modulate_damage_signed(d, electric, &mon, -3), -12);
        assert_eq!(c.modulate_damage_signed(d, electric, &mon, 0), 2);
    }

    #[test]
    fn type_chart_loads_and_matches_decomp_values() {
        let c = TypeChart::load();
        assert!(c.triples.len() >= 110);
        let d = Pokedex::load();
        let eff = |atk: &str, def: &str| -> u16 {
            let atk_id = d.type_id(atk).unwrap();
            let def_id = d.type_id(def).unwrap();
            // build a fake mon with a single type
            let mut m = Mon::new(&d, "PIDGEY", 5, &[]);
            m.type_ids = vec![def_id];
            c.effectiveness(&d, atk_id, &m)
        };
        assert_eq!(eff("TYPE_FIRE", "TYPE_ROCK"), 5);
        assert_eq!(eff("TYPE_ELECTRIC", "TYPE_GROUND"), 0);
        assert_eq!(eff("TYPE_WATER", "TYPE_FIRE"), 20);
        assert_eq!(eff("TYPE_NORMAL", "TYPE_GRASS"), 10);
        // dual type multiplies: FIRE vs (GRASS, WATER...) typical cases
        assert_eq!(eff("TYPE_FIGHTING", "TYPE_NORMAL"), 20);
        // …but a single-typed species' own doubled slot must not count twice
        // (`if (type1 != type2)`, src/battle_script_commands.c:1543): the
        // species data stores CHARMANDER as (FIRE, FIRE).
        let charmander = Mon::new(&d, "CHARMANDER", 5, &[]);
        assert_eq!(charmander.type_ids.len(), 2, "the ROM's own doubled slot");
        assert_eq!(charmander.type_ids[0], charmander.type_ids[1]);
        let water = d.type_id("TYPE_WATER").unwrap();
        assert_eq!(c.effectiveness(&d, water, &charmander), 20, "2x, not 4x");
        // …and a really dual-typed mon still multiplies: WATER vs ROCK/GROUND.
        let dual = Mon::new(&d, "GEODUDE", 5, &[]);
        assert_eq!(c.effectiveness(&d, water, &dual), 40, "4x for the real pair");
    }

    #[test]
    fn damage_matches_hand_computed_value() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        // Charmander lv5 Scratch (35, NORMAL) vs Pidgey lv3.
        let atk_mon = Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"]);
        let def_mon = Mon::new(&d, "PIDGEY", 3, &[]);
        let scratch = d.move_("SCRATCH").unwrap().clone();
        // atk = floor(2*52*5/100)+5 = 10; def = floor(2*40*3/100)+5 = 7
        assert_eq!(atk_mon.attack, 10);
        assert_eq!(def_mon.defense, 7);
        let (dmg, eff) = calc_damage(&d, &c, &atk_mon, &def_mon, &scratch);
        // base = 10*35*(2*5/5+2)=350*4=1400; /7=200; /50=4; +2=6
        // NORMAL vs NORMAL/FIGHTING: eff=10 -> 6; no STAB (CHARMANDER is FIRE)
        assert_eq!((dmg, eff), (6, 10));
    }

    #[test]
    fn stab_and_effectiveness_apply() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        // Charmander lv5 EMBER (FIRE, 40) vs Pidgey (NORMAL/FLYING): eff 10,
        // STAB applies -> boosted vs the plain-type case.
        let atk_mon = Mon::new(&d, "CHARMANDER", 5, &[]);
        let def_mon = Mon::new(&d, "PIDGEY", 3, &[]);
        let ember = d.move_("EMBER").unwrap().clone();
        let (dmg, eff) = calc_damage(&d, &c, &atk_mon, &def_mon, &ember);
        assert_eq!(eff, 10);
        assert!(dmg > 0);
        // vs a GEODUDE (ROCK/GROUND) EMBER is not very effective.
        let rock = Mon::new(&d, "GEODUDE", 3, &[]);
        let (dmg_rock, eff_rock) = calc_damage(&d, &c, &atk_mon, &rock, &ember);
        assert_eq!(eff_rock, 5);
        assert!(dmg_rock < dmg);
        // GUST (FLYING) vs GEODUDE (ROCK/GROUND): FLYING->ROCK 0.5x,
        // FLYING->GROUND neutral => net 5 (Gen III has no flying-vs-ground row).
        let gust = d.move_("GUST").unwrap().clone();
        let (_, eff_gust) = calc_damage(&d, &c, &def_mon, &rock, &gust);
        assert_eq!(eff_gust, 5);
    }

    #[test]
    fn immunity_deals_zero() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        // THUNDERBOLT vs a pure GROUND mon: immune.
        let atk = Mon::new(&d, "PIKACHU", 10, &[]);
        let mut ground = Mon::new(&d, "GEODUDE", 5, &[]);
        ground.type_ids = vec![d.type_id("TYPE_GROUND").unwrap()];
        let tb = d.move_("THUNDERBOLT").unwrap().clone();
        let (dmg, eff) = calc_damage(&d, &c, &atk, &ground, &tb);
        assert_eq!((dmg, eff), (0, 0));
    }

    #[test]
    fn escape_follows_speed_rule() {
        let d = Pokedex::load();
        // RATTATA carries RUN_AWAY, which short-circuits the whole check —
        // strip it so the speed formula itself is what is measured.
        let mut fast = Mon::new(&d, "RATTATA", 10, &[]);
        let mut slow = Mon::new(&d, "RATTATA", 3, &[]);
        fast.ability = None;
        slow.ability = None;
        // Faster player always escapes.
        assert!(try_run(&fast, &slow, 0, 0, Default::default()));
        // Slower player: odds grow with run tries; check both bounds.
        let mut escaped_ever = false;
        for r in 0..8u8 {
            for roll in 0..=255u32 {
                if try_run(&slow, &fast, r, roll, Default::default()) {
                    escaped_ever = true;
                    // At speedVar = 128*3/10... = 38+30r; escape iff roll < speedVar
                }
            }
        }
        assert!(escaped_ever);
        // Deterministic point: RATTATA lv3 speed 9, lv10 speed 19.
        // speedVar(0 tries) = 9*128/19 = 60 -> roll 59 escapes, 60 doesn't.
        assert_eq!(slow.speed, 9);
        assert_eq!(fast.speed, 19);
        assert!(try_run(&slow, &fast, 0, 59, Default::default()));
        assert!(!try_run(&slow, &fast, 0, 60, Default::default()));
    }

    /// MEAN_LOOK / WRAP / INGRAIN (`STATUS2_ESCAPE_PREVENTION`,
    /// `STATUS2_WRAPPED`, `STATUS3_ROOTED`): the holder's own bit set refuses
    /// the run whatever the speed (battle_main.c:3045-3049), and the verdict
    /// is FORBIDDEN, not the ability line (:3026).
    #[test]
    fn trapped_runners_cannot_flee() {
        let d = Pokedex::load();
        let mut fast = Mon::new(&d, "PIDGEY", 10, &[]);
        let slow = Mon::new(&d, "GEODUDE", 5, &[]);
        fast.ability = None;
        assert_eq!(run_check(&fast, &slow, Default::default()), RunCheck::Success);
        let forbidden = RunState { forbidden: true, ..Default::default() };
        assert_eq!(run_check(&fast, &slow, forbidden), RunCheck::Forbidden);
        assert!(!try_run(&fast, &slow, 0, 0, forbidden), "locked out of the run");
        assert!(try_run(&fast, &slow, 0, 0, Default::default()), "control: free runner");
        // A foe ability outranks the runner's own state (the ROM returns at
        // the first refusal), and RUN_AWAY still beats both.
        let mut trapper = Mon::new(&d, "GEODUDE", 5, &[]);
        trapper.ability = Some("SHADOW_TAG".into());
        assert_eq!(run_check(&fast, &trapper, forbidden), RunCheck::Prevented);
        fast.ability = Some("RUN_AWAY".into());
        assert_eq!(run_check(&fast, &trapper, forbidden), RunCheck::Success);
    }

    /// RUN_AWAY (battle_main.c:3011-3013): its bearer escapes a wild battle
    /// on any roll, however slow it is — and before the foe is even consulted,
    /// so even a trapper cannot hold it.
    #[test]
    fn run_away_always_escapes() {
        let d = Pokedex::load();
        let mut runner = Mon::new(&d, "PIDGEY", 3, &[]);
        let fast = Mon::new(&d, "RATTATA", 10, &[]);
        runner.ability = None;
        assert!(!try_run(&runner, &fast, 0, 255, Default::default()), "control: the roll fails");
        runner.ability = Some("RUN_AWAY".into());
        assert!(try_run(&runner, &fast, 0, 255, Default::default()), "RUN_AWAY escapes");
        let mut trapper = Mon::new(&d, "DIGLETT", 10, &[]);
        trapper.ability = Some("ARENA_TRAP".into());
        assert!(try_run(&runner, &trapper, 0, 255, Default::default()), "RUN_AWAY outruns the trapper");
        // Without it the same trapper pins a grounded mon — but PIDGEY is
        // FLYING, so ARENA_TRAP never holds it (:3026-3028).
        runner.ability = None;
        assert!(try_run(&runner, &trapper, 0, 0, Default::default()), "the flyer slips the trap");
        let mut walker = Mon::new(&d, "RATTATA", 3, &[]);
        walker.ability = None;
        let ground = RunState { is_grounded: true, ..Default::default() };
        assert!(!try_run(&walker, &trapper, 0, 0, ground), "ARENA_TRAP holds the walker");
    }

    #[test]
    fn accuracy_roll() {
        assert!(move_hits(95, 0));
        assert!(!move_hits(50, 50));
        // 100% accuracy always hits (any roll % 100 < 100).
        assert!(move_hits(100, 100));
        assert!(move_hits(100, 99));
        // accuracy 0 = never-miss sentinel in our data model.
        assert!(move_hits(0, 12345));
    }

    #[test]
    fn accuracy_stage_ratios_follow_decomp() {
        // Neutral: unchanged.
        assert_eq!(accuracy_eff(75, 0, 0), 75);
        // +1 acc: 133/100.
        assert_eq!(accuracy_eff(75, 1, 0), 75 * 133 / 100);
        // -1 eva on the defender = +1 buff for the attacker.
        assert_eq!(accuracy_eff(75, 0, -1), 75 * 133 / 100);
        // -1 acc: 75/100.
        assert_eq!(accuracy_eff(75, -1, 0), 75 * 75 / 100);
        // Buff clamped at +6 (3x).
        assert_eq!(accuracy_eff(75, 6, 0), 225);
        assert_eq!(accuracy_eff(75, 6, -6), 225);
        // Never-miss sentinel stays always-hit even with -6 acc.
        assert!(move_hits(accuracy_eff(0, -6, 0), 0));
        assert!(move_hits(accuracy_eff(0, -6, 0), 999));
        // Stage-modified accuracy: 50% at -1 acc of a 70% move -> 52 (70*75/100).
        assert_eq!(accuracy_eff(70, -1, 0), 52);
        assert!(!move_hits(accuracy_eff(70, -1, 0), 52));
        assert!(move_hits(accuracy_eff(70, -1, 0), 51));
    }

    #[test]
    fn crit_chance_table_follows_decomp() {
        // sCriticalHitChance = {16, 8, 4, 3, 2}; crit iff roll % N == 0.
        assert_eq!(CRIT_CHANCES, [16, 8, 4, 3, 2]);
        assert_eq!(crit_stage(false, false), 0);
        assert_eq!(crit_stage(true, false), 2);
        assert_eq!(crit_stage(false, true), 1);
        assert_eq!(crit_stage(true, true), 3);
        assert_eq!(crit_stage(true, true), 3);
        assert!(crit_rolls(0, 0) && crit_rolls(0, 16));
        assert!(!crit_rolls(0, 1));
        assert!(crit_rolls(1, 8));
        assert!(!crit_rolls(4, 1));
        assert!(crit_rolls(4, 2));
    }

    #[test]
    fn high_crit_move_ids() {
        assert!(move_high_crit("EFFECT_HIGH_CRITICAL"));
        assert!(move_high_crit("EFFECT_SKY_ATTACK"));
        assert!(move_high_crit("EFFECT_BLAZE_KICK"));
        assert!(move_high_crit("EFFECT_POISON_TAIL"));
        assert!(!move_high_crit("EFFECT_HIT"));
        assert!(!move_high_crit("EFFECT_TACKLE"));
    }

    #[test]
    fn stat_stages_follow_decomp_ratios() {
        let mut s = StatStages::default();
        assert_eq!(s.apply(StatKind::Attack, 100), 100); // neutral
        s.modify(StatKind::Attack, -1);
        assert_eq!(s.apply(StatKind::Attack, 100), 66); // 10/15
        s.modify(StatKind::Attack, -6);
        assert_eq!(s.attack, -6);
        assert_eq!(s.apply(StatKind::Attack, 100), 100 * 10 / 40); // 25
        let mut p = StatStages::default();
        for _ in 0..6 {
            p.modify(StatKind::Defense, 1);
        }
        assert_eq!(p.apply(StatKind::Defense, 50), 50 * 40 / 10);
        assert!(!p.modify(StatKind::Defense, 1)); // clamped: no change
    }

    #[test]
    fn strike_order_uses_weather_stage_badge_brace_then_paralysis_at_full_width() {
        let mut mon = Mon::new(crate::Pokedex::shared(),"HORSEA",20,&["BUBBLE"]);
        mon.speed = 103;
        mon.ability = Some("SWIFT_SWIM".into());
        mon.held_item = Some("MACHO_BRACE".into());
        assert_eq!(strike_order_speed(&mon,1,StatusCondition::Paralysis,1,true),42);
        assert_eq!(strike_order_speed(&mon,1,StatusCondition::None,0,true),84);
        mon.held_item = None;
        mon.ability = Some("CHLOROPHYLL".into());
        mon.speed = u16::MAX;
        assert_eq!(strike_order_speed(&mon,6,StatusCondition::None,2,true),576_708);
    }

    #[test]
    fn explosion_halves_raw_defense_before_stages_and_handles_zero_divisor() {
        let d = Pokedex::load(); let c = TypeChart::load();
        let mut actor = Mon::new(&d, "RATTATA", 10, &[]);
        actor.attack = 50; actor.type_ids.clear(); actor.ability = None;
        let mut target = Mon::new(&d, "RATTATA", 10, &[]); target.ability = None;
        let stages = StatStages::default(); let mut def_stages = StatStages::default();
        for name in ["SELF_DESTRUCT", "EXPLOSION"] {
            let mut mv = d.move_(name).unwrap().clone(); mv.power = 100;
            target.defense = 51;
            assert_eq!(calc_base_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &def_stages, &mv).0, 26, "Defense 51 -> 25, then formula +2");
            def_stages.defense = 1;
            assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &def_stages, &mv).0, 18, "raw 25 -> stage 37, not stage 76 -> half 38");
            def_stages.defense = 0; target.defense = 1;
            assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &def_stages, &mv).0, 3, "ARM divide by zero returns 0, physical minimum 1 then +2");
            target.defense = 3; def_stages.defense = -6;
            assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &def_stages, &mv).0, 3);
            def_stages.defense = 0;
        }
    }

    #[test]
    fn burn_divides_base_damage_and_guts_boosts_raw_attack_before_stages() {
        let d = Pokedex::load(); let c = TypeChart::load();
        let mut actor = Mon::new(&d, "RATTATA", 10, &[]);
        actor.attack = 17; actor.sp_atk = 50; actor.type_ids.clear(); actor.ability = None;
        let mut target = Mon::new(&d, "RATTATA", 10, &[]);
        target.defense = 5; target.sp_def = 50; target.ability = None;
        let mut mv = d.move_("TACKLE").unwrap().clone(); mv.power = 250;
        let mut stages = StatStages::default(); let def_stages = StatStages::default();
        let damage = |actor: &Mon, stages: &StatStages, status, mv: &MoveData| {
            let base = calc_base_damage_ctx(&d, &c, actor, stages, status, &target, &def_stages, mv).0;
            assert_eq!(calc_damage_ctx(&d, &c, actor, stages, status, &target, &def_stages, mv).0 as u32, base);
            base
        };
        assert_eq!(damage(&actor, &stages, StatusCondition::None, &mv), 104);
        assert_eq!(damage(&actor, &stages, StatusCondition::Burn, &mv), 53, "102 / 2 + 2, not halving Attack 17");
        stages.attack = -3;
        actor.ability = Some("GUTS".into());
        assert_eq!(damage(&actor, &stages, StatusCondition::None, &mv), 38);
        for status in [StatusCondition::Burn, StatusCondition::Poison, StatusCondition::Paralysis,
            StatusCondition::Sleep(2), StatusCondition::Freeze] {
            assert_eq!(damage(&actor, &stages, status, &mv), 62, "Attack 17 -> GUTS 25 -> stage 10; burn exempt");
        }
        actor.held_item = Some("CHOICE_BAND".into());
        assert_eq!(damage(&actor, &stages, StatusCondition::Burn, &mv), 86, "Choice 25 -> GUTS 37 -> stage 14");
        let mut special = d.move_("EMBER").unwrap().clone(); special.power = 250;
        assert_eq!(damage(&actor, &stages, StatusCondition::Burn, &special), 32, "special ignores burn and GUTS Attack");
    }

    #[test]
    fn damage_responds_to_stages_and_burn() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let atk_mon = Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"]);
        let def_mon = Mon::new(&d, "PIDGEY", 3, &[]);
        let scratch = d.move_("SCRATCH").unwrap().clone();
        let neutral =
            calc_damage_ctx(&d, &c, &atk_mon, &StatStages::default(), StatusCondition::None,
                            &def_mon, &StatStages::default(), &scratch).0;

        // GROWL once: attack 10 -> 10*10/15 = 6.
        let mut stages = StatStages::default();
        stages.modify(StatKind::Attack, -1);
        let lowered =
            calc_damage_ctx(&d, &c, &atk_mon, &stages, StatusCondition::None,
                            &def_mon, &StatStages::default(), &scratch).0;
        assert!(lowered < neutral);

        // Burn halves physical base damage before the trailing +2.
        let burned =
            calc_damage_ctx(&d, &c, &atk_mon, &StatStages::default(), StatusCondition::Burn,
                            &def_mon, &StatStages::default(), &scratch).0;
        assert!(burned < neutral);

        // Defense down raises damage.
        let mut dstages = StatStages::default();
        dstages.modify(StatKind::Defense, -2);
        let pierced =
            calc_damage_ctx(&d, &c, &atk_mon, &StatStages::default(), StatusCondition::None,
                            &def_mon, &dstages, &scratch).0;
        assert!(pierced > neutral);
    }

    #[test]
    fn status_mechanics() {
        // Residual damage: poison/burn = maxHP/8 (min 1).
        assert_eq!(residual_damage(StatusCondition::Poison, 64), 8);
        assert_eq!(residual_damage(StatusCondition::Burn, 7), 1);
        assert_eq!(residual_damage(StatusCondition::None, 64), 0);
        assert_eq!(residual_damage(StatusCondition::Paralysis, 64), 0);

        // Sleep duration 2..5 and tick-down to wake.
        assert_eq!(roll_sleep_duration(0), 2);
        assert_eq!(roll_sleep_duration(3), 5);
        assert_eq!(sleep_tick(1), None); // wakes on last turn
        assert_eq!(sleep_tick(3), Some(2));

        // Secondary chance rolls (POISON_STING 30%).
        assert!(secondary_triggers(30, 0));
        assert!(secondary_triggers(30, 29));
        assert!(!secondary_triggers(30, 30));
        // Direct-effect moves (chance 0) always trigger.
        assert!(secondary_triggers(0, 9999));
    }

    /// Ghidra-verified RETURN/FRUSTRATION formula (x*10/25, integer
    /// division, no lower clamp) and the LOW_KICK weight table.
    #[test]
    fn friendship_and_low_kick_power_formulas() {
        // x*10/25: 255 -> 102, 70 -> 28, 0 -> 0 (no clamp).
        assert_eq!(friendship_damage_power(255, false), 102);
        assert_eq!(friendship_damage_power(70, false), 28);
        assert_eq!(friendship_damage_power(0, false), 0);
        // FRUSTRATION mirrors: 0 -> 102, 255 -> 0.
        assert_eq!(friendship_damage_power(0, true), 102);
        assert_eq!(friendship_damage_power(255, true), 0);
        assert_eq!(friendship_damage_power(70, true), 74);
        // sWeightToDamageTable (hectograms).
        assert_eq!(low_kick_power(0), 20); // GASTLY 8 hg
        assert_eq!(low_kick_power(99), 20);
        assert_eq!(low_kick_power(100), 40); // 10.0 kg
        assert_eq!(low_kick_power(250), 60);
        assert_eq!(low_kick_power(999), 80);
        assert_eq!(low_kick_power(1999), 100);
        assert_eq!(low_kick_power(2000), 120); // SNORLAX 4600 hg
    }

    /// RETURN/FRUSTRATION/LOW_KICK resolve from data, and the ROM flag
    /// bits land on the right moves (spot checks against the extracted
    /// truth in rom_truth/{moves,base_stats}.json).
    #[test]
    fn dynamic_power_effects_and_rom_flags_parse() {
        let d = Pokedex::load();
        let ret = d.move_("RETURN").unwrap();
        assert_eq!(
            move_effect(ret),
            MoveEffect::FriendshipPower { frustration: false }
        );
        let fr = d.move_("FRUSTRATION").unwrap();
        assert_eq!(
            move_effect(fr),
            MoveEffect::FriendshipPower { frustration: true }
        );
        assert_eq!(move_effect(d.move_("LOW_KICK").unwrap()), MoveEffect::LowKick);
        // Magic-coatable status moves vs. non-affected ones.
        assert!(d.move_("GROWL").unwrap().magic_coat);
        assert!(d.move_("THUNDER_WAVE").unwrap().magic_coat);
        assert!(!d.move_("PROTECT").unwrap().magic_coat);
        assert!(!d.move_("MAGIC_COAT").unwrap().magic_coat);
        // Snatchable vs not.
        assert!(d.move_("REST").unwrap().snatch);
        assert!(!d.move_("GROWL").unwrap().snatch);
        // Mirror-move copyable: damage moves yes, PROTECT no.
        assert!(d.move_("TACKLE").unwrap().mirror_move);
        assert!(!d.move_("PROTECT").unwrap().mirror_move);
        // King's Rock flagged hit (data-first; consumer unwired).
        assert!(d.move_("TACKLE").unwrap().kings_rock);
    }

    /// Species base friendship comes from gBaseStats 0x12
    /// (rom_truth/base_stats.json, per-species ROM-verified).
    #[test]
    fn base_friendship_matches_rom() {
        let d = Pokedex::load();
        assert_eq!(d.species("BULBASAUR").unwrap().base_friendship, 70);
        assert_eq!(d.species("CHANSEY").unwrap().base_friendship, 140);
        assert_eq!(d.species("MEW").unwrap().base_friendship, 100);
        assert_eq!(d.species("MEWTWO").unwrap().base_friendship, 0);
        assert_eq!(d.species("ARTICUNO").unwrap().base_friendship, 35);
        assert_eq!(d.species("LATIAS").unwrap().base_friendship, 90);
        // A caught mon starts at its species base.
        let m = Mon::new(&d, "CHANSEY", 10, &[]);
        assert_eq!(m.friendship, 140);
        // Old saves without the field load as the modal base 70.
        let legacy: Mon =
            serde_json::from_str(r#"{"species":"PIDGEY","level":3,"max_hp":15,"hp":15,"attack":7,"defense":6,"speed":9,"sp_atk":6,"sp_def":6,"type_ids":[2],"moves":[["TACKLE",35]],"status":null,"exp":0}"#)
                .expect("legacy mon parses");
        assert_eq!(legacy.friendship, 70);
    }

    #[test]
    fn move_effects_parse() {
        let d = Pokedex::load();
        let growl = d.move_("GROWL").unwrap().clone();
        assert_eq!(
            move_effect(&growl),
            MoveEffect::StatStage { stat: StatKind::Attack, stages: -1 }
        );
        let sting = d.move_("POISON_STING").unwrap().clone();
        assert_eq!(
            move_effect(&sting),
            MoveEffect::StatusHit { status: StatusCondition::Poison, chance: 30 }
        );
        let twave = d.move_("THUNDER_WAVE").unwrap().clone();
        assert_eq!(
            move_effect(&twave),
            MoveEffect::InflictStatus(StatusCondition::Paralysis)
        );
        let ember = d.move_("EMBER").unwrap().clone();
        assert_eq!(
            move_effect(&ember),
            MoveEffect::StatusHit { status: StatusCondition::Burn, chance: 10 }
        );
        let scratch = d.move_("SCRATCH").unwrap().clone();
        assert_eq!(move_effect(&scratch), MoveEffect::Hit);
    }

    /// Pinch abilities: OVERGROW at 1/3 HP boosts Grass power ×1.5; full
    /// HP gets no boost. FLASH_FIRE makes its bearer immune to Fire.
    #[test]
    fn pinch_abilities_boost_power_before_division_and_plus_two() {
        let d = Pokedex::load(); let c = TypeChart::load(); let stages = StatStages::default();
        for (ability, move_type) in [("OVERGROW", "TYPE_GRASS"), ("BLAZE", "TYPE_FIRE"),
            ("TORRENT", "TYPE_WATER"), ("SWARM", "TYPE_BUG")] {
            let mut actor = Mon::new(&d, "RATTATA", 10, &[]);
            actor.attack = 50; actor.sp_atk = 50; actor.max_hp = 10; actor.type_ids.clear();
            actor.ability = Some(ability.into());
            let mut target = Mon::new(&d, "RATTATA", 10, &[]);
            target.defense = 50; target.sp_def = 50; target.ability = None;
            let mut mv = d.move_("EMBER").unwrap().clone();
            mv.power = 35; mv.move_type = move_type.into(); mv.type_id = d.type_id(move_type).unwrap();
            for (hp, expected) in [(4, 6), (3, 8)] {
                actor.hp = hp;
                assert_eq!(calc_base_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv).0,
                    expected, "{ability}: power 35 -> 52 before division, then +2");
                assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv).0 as u32,
                    expected, "no tail damage boost");
            }
            actor.type_ids = vec![mv.type_id];
            assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv).0, 12, "8 then STAB 12");
            actor.type_ids.clear();
            assert_eq!(calc_damage_ctx_with_power(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv, 300).0,
                56, "dynamic 16-bit power 300 -> 450, no 8-bit clamp");
            mv.move_type = "TYPE_NORMAL".into(); mv.type_id = d.type_id("TYPE_NORMAL").unwrap();
            assert_eq!(calc_damage_ctx(&d, &c, &actor, &stages, StatusCondition::None, &target, &stages, &mv).0, 6, "other type gets no boost");
        }
    }

    #[test]
    fn pinch_abilities_and_flash_fire() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let mut bulb = Mon::new(&d, "BULBASAUR", 20, &["VINE_WHIP"]);
        assert_eq!(bulb.ability.as_deref(), Some("OVERGROW"));
        let vine = d.move_("VINE_WHIP").unwrap().clone();
        let target = Mon::new(&d, "RATTATA", 19, &["TACKLE"]);
        let stages = StatStages::default();
        let (dmg_full, _) = calc_damage_ctx(
            &d, &c, &bulb, &stages, StatusCondition::None,
            &target, &stages, &vine,
        );
        bulb.hp = (bulb.max_hp / 3).max(1);
        let (dmg_low, _) = calc_damage_ctx(
            &d, &c, &bulb, &stages, StatusCondition::None,
            &target, &stages, &vine,
        );
        assert_eq!((dmg_full, dmg_low), (21, 28), "VINE_WHIP power 35 -> 52 before base +2 and STAB");
        // FLASH_FIRE (VULPIX) blocks Fire moves outright.
        let vulpix = Mon::new(&d, "VULPIX", 15, &["EMBER"]);
        assert_eq!(vulpix.ability.as_deref(), Some("FLASH_FIRE"));
        let fire_id = d.type_id("TYPE_FIRE").unwrap();
        assert_eq!(c.effectiveness(&d, fire_id, &vulpix), 0, "flash fire blocks");
    }

    /// WATER_ABSORB / VOLT_ABSORB immunity, and GUTS boosting a statused
    /// attacker's physical damage.
    #[test]
    fn absorb_and_guts_abilities() {
        let d = Pokedex::load();
        let c = TypeChart::load();
        let poliwag = Mon::new(&d, "POLIWAG", 10, &["WATER_GUN"]);
        assert_eq!(poliwag.ability.as_deref(), Some("WATER_ABSORB"));
        let water_id = d.type_id("TYPE_WATER").unwrap();
        assert_eq!(c.effectiveness(&d, water_id, &poliwag), 0, "water absorb");
        let jolteon = Mon::new(&d, "JOLTEON", 20, &["THUNDERBOLT"]);
        assert_eq!(jolteon.ability.as_deref(), Some("VOLT_ABSORB"));
        let elec_id = d.type_id("TYPE_ELECTRIC").unwrap();
        assert_eq!(c.effectiveness(&d, elec_id, &jolteon), 0, "volt absorb");
        // GUTS (MACHOP): status boosts its physical Low Kick.
        let ratta = Mon::new(&d, "MACHOP", 20, &["TAKE_DOWN"]);
        assert_eq!(ratta.ability.as_deref(), Some("GUTS"));
        let target = Mon::new(&d, "PIKACHU", 19, &["THUNDERSHOCK"]);
        let stages = StatStages::default();
        let qa = d.move_("TAKE_DOWN").unwrap().clone();
        let (d1, _) = calc_damage_ctx(
            &d, &c, &ratta, &stages, StatusCondition::None,
            &target, &stages, &qa,
        );
        let (d2, _) = calc_damage_ctx(
            &d, &c, &ratta, &stages, StatusCondition::Poison,
            &target, &stages, &qa,
        );
        assert!(
            d2 > d1 && d2 >= d1 * 15 / 10 - 1,
            "guts boosts (clean {d1} statused {d2})"
        );
    }
    /// Status-immunity abilities: LIMBER blocks paralysis, IMMUNITY poison,
    /// WATER_VEIL burn, MAGMA_ARMOR freeze, INSOMNIA sleep; non-matching
    /// statuses still land.
    #[test]
    fn status_immunity_abilities() {
        let dex = crate::pokedex::Pokedex::load();
        let none: Vec<u8> = Vec::new();
        assert!(status_immune(&dex, Some("LIMBER"), &none, StatusCondition::Paralysis));
        assert!(status_immune(&dex, Some("IMMUNITY"), &none, StatusCondition::Poison));
        assert!(status_immune(&dex, Some("WATER_VEIL"), &none, StatusCondition::Burn));
        assert!(status_immune(&dex, Some("MAGMA_ARMOR"), &none, StatusCondition::Freeze));
        assert!(status_immune(&dex, Some("INSOMNIA"), &none, StatusCondition::Sleep(3)));
        assert!(status_immune(&dex, Some("VITAL_SPIRIT"), &none, StatusCondition::Sleep(2)));
        assert!(!status_immune(&dex, Some("LIMBER"), &none, StatusCondition::Poison));
        assert!(!status_immune(&dex, None, &none, StatusCondition::Paralysis));
    }

    /// Type immunity (battle_script_commands.c SetMoveEffect): the type
    /// alone blocks the status before any accuracy roll.
    #[test]
    fn status_immunity_types() {
        let dex = crate::pokedex::Pokedex::load();
        let t = |names: &[&str]| {
            names.iter().filter_map(|n| dex.type_id(n)).collect::<Vec<u8>>()
        };
        assert!(status_immune(&dex, None, &t(&["TYPE_FIRE"]), StatusCondition::Burn));
        assert!(status_immune(&dex, None, &t(&["TYPE_ICE"]), StatusCondition::Freeze));
        assert!(status_immune(&dex, None, &t(&["TYPE_POISON"]), StatusCondition::Poison));
        assert!(status_immune(&dex, None, &t(&["TYPE_STEEL"]), StatusCondition::Poison));
        assert!(status_immune(&dex, None, &t(&["TYPE_FIRE", "TYPE_FLYING"]), StatusCondition::Burn));
        // Not immune: a fire mon still freezes; water still burns.
        assert!(!status_immune(&dex, None, &t(&["TYPE_FIRE"]), StatusCondition::Freeze));
        assert!(!status_immune(&dex, None, &t(&["TYPE_WATER"]), StatusCondition::Burn));
        assert!(!status_immune(&dex, None, &t(&["TYPE_NORMAL"]), StatusCondition::Paralysis));
        assert!(!status_immune(&dex, None, &t(&["TYPE_STEEL"]), StatusCondition::Burn));
    }

    /// `GetHPBarLevel` (src/battle_interface.c:2165-2184): full HP is its own
    /// reading, then the 48-pixel bar's `> 24` green / `> 9` yellow / `> 0`
    /// red bands, and empty at 0 HP. The battle's low-HP beep is the red band
    /// only — a fainted mon is *empty*, not red (M556).
    #[test]
    fn the_healthbar_levels_follow_the_rom_bands() {
        assert_eq!(hp_bar_level(100, 100), HpBarLevel::Full);
        // 48 * 48 / 100 = 23 → yellow; 53 → 25 → green.
        assert_eq!(hp_bar_level(53, 100), HpBarLevel::Green);
        assert_eq!(hp_bar_level(52, 100), HpBarLevel::Yellow);
        assert_eq!(hp_bar_level(50, 100), HpBarLevel::Yellow);
        // 21 → 10 (> 9) yellow, 20 → 9 red.
        assert_eq!(hp_bar_level(21, 100), HpBarLevel::Yellow);
        assert_eq!(hp_bar_level(20, 100), HpBarLevel::Red);
        // A sliver of HP still shows one pixel: `result == 0 && hp > 0 → 1`.
        assert_eq!(hp_bar_level(1, 100), HpBarLevel::Red);
        assert_eq!(hp_bar_level(1, 1000), HpBarLevel::Red);
        assert_eq!(hp_bar_level(0, 100), HpBarLevel::Empty);
        // A full bar is full at any max (the ROM tests hp == maxhp first).
        assert_eq!(hp_bar_level(7, 7), HpBarLevel::Full);
        assert_eq!(hp_bar_level(0, 0), HpBarLevel::Full);
        assert_eq!(hp_bar_level(0, 100), HpBarLevel::Empty);
    }
}

#[cfg(test)] mod studio_untyped_damage {
 use super::*;
 #[test]fn untyped_base_does_not_cancel_on_dark_but_normal_psychic_damage_still_does(){
  let d=crate::Pokedex::load();let c=TypeChart::load();let mut atk=crate::Mon::new(&d,"RATTATA",30,&["PSYBEAM"]);atk.sp_atk=50;atk.ability=None;let mut def=crate::Mon::new(&d,"UMBREON",30,&["SPLASH"]);def.sp_def=50;def.ability=None;let mut mv=d.move_("PSYBEAM").unwrap().clone();mv.power=25;let st=StatStages::default();
  assert_eq!(calc_base_damage_untyped_ctx(&atk,&st,StatusCondition::None,&def,&st,&mv),9);
  assert_eq!(calc_base_damage_ctx(&d,&c,&atk,&st,StatusCondition::None,&def,&st,&mv),(0,0));
  assert_eq!(calc_damage_ctx(&d,&c,&atk,&st,StatusCondition::None,&def,&st,&mv),(0,0));
  let mut neutral=crate::Mon::new(&d,"MAGIKARP",30,&["SPLASH"]);neutral.sp_def=50;
  assert_eq!(calc_base_damage_ctx(&d,&c,&atk,&st,StatusCondition::None,&neutral,&st,&mv),(9,10));
 }
 #[test]fn physical_choice_band_burn_guts_integer_order_is_unchanged(){
  let d=crate::Pokedex::load();let c=TypeChart::load();let mut atk=crate::Mon::new(&d,"RATTATA",30,&["TACKLE"]);atk.attack=55;atk.held_item=Some("CHOICE_BAND".into());atk.ability=Some("GUTS".into());let mut def=crate::Mon::new(&d,"MAGIKARP",30,&["SPLASH"]);def.defense=47;let mv=d.move_("TACKLE").unwrap();let st=StatStages::default();let expected=(55u32*150/100*150/100)*mv.power as u32*14/47/50+2;
  // Native GUTS boosts raw Attack after Choice Band and exempts burn;
  // the obsolete helper halved it for burn before applying GUTS.
  assert_eq!(expected,27);
  assert_eq!(calc_base_damage_untyped_ctx(&atk,&st,StatusCondition::Burn,&def,&st,mv),expected);
  assert_eq!(calc_base_damage_ctx(&d,&c,&atk,&st,StatusCondition::Burn,&def,&st,mv),(expected,10));
 }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DelayedSurvival { None, Endure, FocusBand }

/// Cmd_adjustnormaldamage2's survival stage, after the damage-spread roll.
/// Focus Band draws even on nonlethal/substitute hits; Endure wins the message.
/// The caller excludes empty targets and only invokes this on a landed hit.
pub fn delayed_survival_damage(mut damage:u16,hp:u16,substitute:bool,endured:bool,focus_band:bool,mut roll:impl FnMut()->u32)->(u16,DelayedSurvival) {
    let band=focus_band&&roll()%100<10;
    let mut reason=DelayedSurvival::None;
    if !substitute&&hp>0&&damage>=hp {
        if endured {damage=hp-1;reason=DelayedSurvival::Endure;}
        else if band {damage=hp-1;reason=DelayedSurvival::FocusBand;}
    }
    (damage,reason)
}

#[cfg(test)] mod studio_delayed_survival {
 use super::*;
 #[test]fn focus_band_uses_exact_ten_percent_and_never_changes_other_damage(){
  let mut saves=0;let mut calls=0;
  for roll in 0..100{let (d,r)=delayed_survival_damage(100,10,false,false,true,||{calls+=1;roll});if roll<10{assert_eq!((d,r),(9,DelayedSurvival::FocusBand));saves+=1;}else{assert_eq!((d,r),(100,DelayedSurvival::None));}}
  assert_eq!((saves,calls),(10,100));
  for (sub,damage)in[(true,100),(false,2)]{let mut draws=0;assert_eq!(delayed_survival_damage(damage,10,sub,false,true,||{draws+=1;0}),(damage,DelayedSurvival::None));assert_eq!(draws,1);}
 }
 #[test]fn endure_priority_and_one_hp_zero_loss_keep_item_roll_contract(){
  assert_eq!(delayed_survival_damage(100,10,false,true,false,||panic!("no item must not draw")),(9,DelayedSurvival::Endure));
  let mut draws=0;assert_eq!(delayed_survival_damage(100,10,false,true,true,||{draws+=1;0}),(9,DelayedSurvival::Endure));assert_eq!(draws,1);
  assert_eq!(delayed_survival_damage(100,1,false,true,false,||panic!()),(0,DelayedSurvival::Endure));
  assert_eq!(delayed_survival_damage(100,1,false,false,true,||0),(0,DelayedSurvival::FocusBand));
  assert_eq!(delayed_survival_damage(100,1,true,true,false,||panic!()),(100,DelayedSurvival::None));
 }
}
