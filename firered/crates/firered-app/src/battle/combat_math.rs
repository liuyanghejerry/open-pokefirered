//! Combat math for single battles and field menus.

use super::*;

/// TYPE_GRASS numeric id (255 fallback — never matches real types).
pub(super) fn grass_id(dex: &Pokedex) -> u8 {
    dex.type_id("TYPE_GRASS").unwrap_or(255)
}

/// One stat-stage slot of [`StatStages`] by [`StatKind`] (the AI scripts index
/// `gBattleMons[].statStages` the same way; the decomp's 0..12 range is this
/// port's -6..+6).
pub(super) fn stage_of(stages: &StatStages, stat: StatKind) -> i8 {
    match stat {
        StatKind::Attack => stages.attack,
        StatKind::Defense => stages.defense,
        StatKind::Speed => stages.speed,
        StatKind::SpAtk => stages.sp_atk,
        StatKind::SpDef => stages.sp_def,
        StatKind::Accuracy => stages.accuracy,
        StatKind::Evasion => stages.evasion,
    }
}

/// `STAT_ATK`..`STAT_EVASION` in the decomp's order: the AI scripts sweep all
/// seven slots (AI_CBM_Haze, data/battle_ai_scripts.s:318-331).
pub(super) fn stat_kind(k: usize) -> StatKind {
    match k {
        0 => StatKind::Attack,
        1 => StatKind::Defense,
        2 => StatKind::Speed,
        3 => StatKind::SpAtk,
        4 => StatKind::SpDef,
        5 => StatKind::Accuracy,
        _ => StatKind::Evasion,
    }
}

/// Decomp sSoundMovesTable (SOUNDPROOF immunity list).
pub(crate) fn is_sound_move(name: &str) -> bool {
    matches!(
        name,
        "GROWL"
            | "ROAR"
            | "SING"
            | "SUPERSONIC"
            | "SCREECH"
            | "SNORE"
            | "UPROAR"
            | "METAL_SOUND"
            | "GRASS_WHISTLE"
            | "HYPER_VOICE"
    )
}

/// `dynamicMoveType` (include/battle.h:463-471): the two effects that retype a
/// strike at use time — HIDDEN_POWER's IVs (`Cmd_hiddenpowercalc`,
/// battle_script_commands.c:8503-8535: power 30..70, type from the IV bits) and
/// WEATHER_BALL's weather (`Cmd_setweatherballtype`, :9345-9367: any weather
/// doubles the 50 power, rain WATER / sun FIRE / sandstorm ROCK / hail ICE, a
/// clear field NORMAL). Returns the move's `MoveData` with both the power and
/// the type retyped, or `None` when the move carries no dynamic type (the
/// caller keeps the move table's own entry).
///
/// The ROM's `GET_MOVE_TYPE` macro is what every type read of a strike goes
/// through — the damage core (`CalculateBaseDamage`'s `typeOverride`,
/// pokemon.c:2404), the immunity tables (`Cmd_typecalc` :1285,
/// `CheckWonderGuardAndLevitate` :1354), the absorbing abilities / COLOR_CHANGE
/// (`AbilityBattleEffects`, battle_util.c:1696), the fire-thaw
/// (`Cmd_moveend` :4080) and the HUSTLE accuracy cut (`Cmd_accuracycheck`
/// :1073) — so callers pass this view anywhere the move's type is read.
pub(crate) fn dynamic_move_view(
    dex: &Pokedex,
    mv: &firered_data::MoveData,
    ivs: &[u8; 6],
    weather: u8,
) -> Option<firered_data::MoveData> {
    match move_effect(mv) {
        MoveEffect::HiddenPower => {
            let (power, type_id) = hidden_power(ivs);
            let mut out = mv.clone();
            out.power = power;
            out.type_id = type_id;
            if let Some(name) = dex.type_name(type_id) {
                out.move_type = name.to_string();
            }
            Some(out)
        }
        MoveEffect::WeatherBall => {
            let mut out = mv.clone();
            out.power = if weather != 0 { 100 } else { 50 };
            let name = match weather {
                1 => "TYPE_WATER",
                2 => "TYPE_FIRE",
                3 => "TYPE_ROCK",
                4 => "TYPE_ICE",
                _ => "TYPE_NORMAL",
            };
            if let Some(id) = dex.type_id(name) {
                out.type_id = id;
            }
            out.move_type = name.to_string();
            Some(out)
        }
        _ => None,
    }
}

/// Type-boost hold items (decomp `sHoldEffectToType`, pokemon.c:1461-1480 +
/// the param read at :2450-2461): the held item boosts moves of its type only,
/// and by its **own** `holdEffectParam` — the ten-percent family plus
/// SEA_INCENSE's `HOLD_EFFECT_WATER_POWER` param 5 (×1.05, `src/data/items.json`
/// :3525-3575). Shared by both engines.
pub(crate) fn held_type_boost(mon: &firered_data::Mon, mv_type: &str) -> u32 {
    const BOOSTS: &[(&str, &str, u32)] = &[
        ("SILVER_POWDER", "TYPE_BUG", 110),
        ("METAL_COAT", "TYPE_STEEL", 110),
        ("SOFT_SAND", "TYPE_GROUND", 110),
        ("HARD_STONE", "TYPE_ROCK", 110),
        ("MIRACLE_SEED", "TYPE_GRASS", 110),
        ("BLACK_GLASSES", "TYPE_DARK", 110),
        ("BLACK_BELT", "TYPE_FIGHTING", 110),
        ("MAGNET", "TYPE_ELECTRIC", 110),
        ("MYSTIC_WATER", "TYPE_WATER", 110),
        ("SEA_INCENSE", "TYPE_WATER", 105),
        ("SHARP_BEAK", "TYPE_FLYING", 110),
        ("POISON_BARB", "TYPE_POISON", 110),
        ("NEVER_MELT_ICE", "TYPE_ICE", 110),
        ("SPELL_TAG", "TYPE_GHOST", 110),
        ("TWISTED_SPOON", "TYPE_PSYCHIC", 110),
        ("CHARCOAL", "TYPE_FIRE", 110),
        ("DRAGON_FANG", "TYPE_DRAGON", 110),
        ("SILK_SCARF", "TYPE_NORMAL", 110),
    ];
    let Some(item) = mon.held_behavior() else { return 100 };
    for (it, ty, percent) in BOOSTS {
        if *it == item && *ty == mv_type {
            return *percent;
        }
    }
    100
}

/// Species-specific attack-side hold items (decomp CalculateBaseDamage):
/// THICK_CLUB doubles attack, the others double the special attack.
pub(crate) fn held_species_atk_mult(mon: &firered_data::Mon, physical: bool) -> u32 {
    let Some(item) = mon.held_behavior() else { return 100 };
    match (item, mon.species.as_str(), physical) {
        ("THICK_CLUB", "CUBONE" | "MAROWAK", true) => 200,
        ("LIGHT_BALL", "PIKACHU", false) => 200,
        ("DEEP_SEA_TOOTH", "CLAMPERL", false) => 200,
        ("SOUL_DEW", "LATIAS" | "LATIOS", false) => 150,
        _ => 100,
    }
}

/// Defense-side species hold items: DEEP_SEA_SCALE doubles CLAMPERL
/// spDef, SOUL_DEW ×1.5 for the Lati twins — the incoming hit scales by
/// the inverse (50 ~ ×2 spDef, 67 ≈ 2/3 of ×1.5). METAL_POWDER doubles a
/// DITTO's Defense for physical strikes (`pokemon.c:2476-2477`), which the
/// species check makes "untransformed only": TRANSFORM copies the target's
/// species into the battle mon (`Cmd_transformdataexecution`, :7420-7422).
pub(crate) fn held_species_def_mult(mon: &firered_data::Mon, physical: bool) -> u32 {
    let Some(item) = mon.held_behavior() else { return 100 };
    match (item, mon.species.as_str(), physical) {
        ("DEEP_SEA_SCALE", "CLAMPERL", false) => 50,
        ("SOUL_DEW", "LATIAS" | "LATIOS", false) => 67,
        ("METAL_POWDER", "DITTO", true) => 50,
        _ => 100,
    }
}

pub(crate) fn ability_dmg_mult(
    atk_mon: &firered_data::Mon,
    def_mon: &firered_data::Mon,
    mv: &firered_data::MoveData,
    def_status: StatusCondition,
    weather: u8,
) -> u32 {
    let physical = is_physical(mv);
    let mut m: u32 = 100;
    if physical && matches!(atk_mon.ability.as_deref(), Some("HUGE_POWER" | "PURE_POWER")) {
        m *= 2;
    }
    if physical && atk_mon.ability.as_deref() == Some("HUSTLE") {
        m = m * 15 / 10;
    }
    if matches!(def_mon.ability.as_deref(), Some("THICK_FAT"))
        && matches!(mv.move_type.as_str(), "TYPE_FIRE" | "TYPE_ICE")
    {
        m = m * 50 / 100;
    }
    if physical
        && !matches!(def_status, StatusCondition::None)
        && def_mon.ability.as_deref() == Some("MARVEL_SCALE")
    {
        m = m * 67 / 100;
    }
    let m = firered_data::studio_abilities::damage_percent(m, atk_mon, def_mon, mv, physical, weather);
    firered_data::studio_items::held_damage_percent(m, atk_mon, def_mon, mv, physical, weather)
}

/// `CalculateBaseDamage`'s badge boosts (pokemon.c:2440-2446) on one side's
/// copy of a battler: only the player's side carries badges, each boosting
/// the stat the decomp multiplies. Cloned so the damage branches never touch
/// the live battler.
pub(crate) fn badge_boosted(
    mon: &firered_data::Mon,
    player_side: bool,
    badges: firered_data::BadgeBoosts,
) -> firered_data::Mon {
    let mut m = mon.clone();
    if !player_side {
        return m;
    }
    if badges.atk {
        m.attack = m.attack * 110 / 100;
    }
    if badges.def {
        m.defense = m.defense * 110 / 100;
    }
    if badges.sp_atk {
        m.sp_atk = m.sp_atk * 110 / 100;
    }
    if badges.sp_def {
        m.sp_def = m.sp_def * 110 / 100;
    }
    m
}

/// Gen III physical type list (same as calc_damage_ctx).
pub(super) fn is_physical(mv: &firered_data::MoveData) -> bool {
    is_physical_type(&mv.move_type)
}

/// The same list keyed by a bare type name (the AI scripts test a *type*, e.g.
/// AI_CV_AttackDown's `PhysicalTypeList`).
pub(super) fn is_physical_type(type_name: &str) -> bool {
    matches!(
        type_name,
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

/// Semi-invulnerable lock is active (either phase) for the player.
pub(super) fn invuln_active_for(b: &Battle) -> bool {
    b.invuln_phase < 2 && b.invuln_lock.is_some()
}

/// Hidden target state remains active until its own release action.
pub(super) fn semi_target_move(b: &Battle, attacker_is_player: bool) -> Option<&str> {
    let locked = if attacker_is_player { b.enemy_chargeup.as_deref() }
        else if invuln_active_for(b) { b.invuln_lock.as_deref() } else { None };
    locked.filter(|name| matches!(*name, "FLY" | "DIG" | "DIVE" | "BOUNCE"))
}

/// Native semi-invulnerable hit exceptions. Zero leaves accuracycheck's
/// semi-invulnerable miss in place; Lock-On can still bypass that miss.
pub(super) fn semi_invul_bonus(move_name: &str, locked: Option<&str>) -> u32 {
    match (move_name, locked) {
        ("GUST" | "TWISTER", Some("FLY" | "BOUNCE"))
        | ("EARTHQUAKE" | "MAGNITUDE", Some("DIG"))
        | ("SURF" | "WHIRLPOOL", Some("DIVE")) => 2,
        ("THUNDER" | "SKY_UPPERCUT", Some("FLY" | "BOUNCE")) => 1,
        _ => 0,
    }
}

/// The party row's status slot for a battle-side mirror (`None` stays `None`
/// instead of `Some(None)`).
pub(crate) fn primary_status(status: Option<StatusCondition>) -> StatusCondition {
    match status { None | Some(StatusCondition::Confusion(_)) => StatusCondition::None, Some(s) => s }
}

pub(super) fn status_option(s: StatusCondition) -> Option<StatusCondition> {
    match s {
        StatusCondition::None => None,
        s => Some(s),
    }
}

/// Display name for a stat stage (battle messages).
pub(super) fn stat_label(k: StatKind) -> &'static str {
    match k {
        StatKind::Attack => "ATTACK",
        StatKind::Defense => "DEFENSE",
        StatKind::Speed => "SPEED",
        StatKind::SpAtk => "SP.ATK",
        StatKind::SpDef => "SP.DEF",
        StatKind::Accuracy => "ACCURACY",
        StatKind::Evasion => "EVASION",
    }
}

impl Battle {

    pub(super) fn native_accuracy_hits(&mut self,chance:u32)->bool {
        self.pokedude.is_some() || move_hits(chance,self.rng.next(100))
    }

    /// try_switch with BATON_PASS semantics: `keep_buffs` carries the ROM's
    /// own whitelist to the successor — stat stages, confusion, FOCUS_ENERGY,
    /// substitute, escape prevention, cursed, leech seed, always-hits,
    /// PERISH_SONG, rooted and the two sports — while everything else is shed
    /// as in a normal switch (`SwitchInClearSetData`, src/battle_main.c:
    /// 2362-2392).
    #[allow(dead_code)]
    /// Does this mon carry the given type id?
    pub(super) fn is_type(&self, mon: &Mon, type_id: u8) -> bool {
        type_id != 255 && mon.type_ids.contains(&type_id)
    }

    /// Effective speed for turn order. `GetWhoStrikesFirst` folds the weather
    /// ability multiplier (SWIFT_SWIM/CHLOROPHYLL, battle_main.c:3409-3421)
    /// into the raw speed first, then applies the stage ratio and the
    /// paralysis /4 (:3428-3464) — the integer order matters.
    pub(super) fn eff_speed(&self, is_player: bool) -> u16 {
        let (mon, stages, status) = if is_player {
            (&self.player, &self.player_stages, self.player_status)
        } else {
            (&self.enemy, &self.enemy_stages, self.enemy_status)
        };
        let base = (mon.speed as u32
            * abilities::weather_speed_percent(mon.ability.as_deref(), self.eff_weather())
            / 100)
            .min(u16::MAX as u32) as u16;
        let s = stages.apply(StatKind::Speed, base);
        if matches!(status, StatusCondition::Paralysis) {
            s / 4
        } else {
            s
        }
    }
}
