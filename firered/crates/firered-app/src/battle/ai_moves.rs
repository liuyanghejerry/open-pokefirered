//! Ai moves for single battles and field menus.

use super::*;

/// The `AI_CV_MirrorMove_EncouragedMovesToMirror` list
/// (data/battle_ai_scripts.s:862-903): the moves the AI wants to copy.
pub(super) fn mirror_move_encouraged(name: &str) -> bool {
    matches!(
        name,
        "SLEEP_POWDER"
            | "LOVELY_KISS"
            | "SPORE"
            | "HYPNOSIS"
            | "SING"
            | "GRASS_WHISTLE"
            | "SHADOW_PUNCH"
            | "SAND_ATTACK"
            | "SMOKESCREEN"
            | "TOXIC"
            | "GUILLOTINE"
            | "HORN_DRILL"
            | "FISSURE"
            | "SHEER_COLD"
            | "CROSS_CHOP"
            | "AEROBLAST"
            | "CONFUSE_RAY"
            | "SWEET_KISS"
            | "SCREECH"
            | "COTTON_SPORE"
            | "SCARY_FACE"
            | "FAKE_TEARS"
            | "METAL_SOUND"
            | "THUNDER_WAVE"
            | "GLARE"
            | "POISON_POWDER"
            | "SHADOW_BALL"
            | "DYNAMIC_PUNCH"
            | "HYPER_BEAM"
            | "EXTREME_SPEED"
            | "THIEF"
            | "COVET"
            | "ATTRACT"
            | "SWAGGER"
            | "TORMENT"
            | "FLATTER"
            | "TRICK"
            | "SUPERPOWER"
            | "SKILL_SWAP"
    )
}

/// `AI_CV_Encore_EncouragedMovesToEncore` (:1811-1874): encoring these
/// effects strands the target on a move that does nothing useful.
pub(super) fn encore_encouraged(effect: &str) -> bool {
    matches!(
        effect,
        "EFFECT_DREAM_EATER"
            | "EFFECT_ATTACK_UP"
            | "EFFECT_DEFENSE_UP"
            | "EFFECT_SPEED_UP"
            | "EFFECT_SPECIAL_ATTACK_UP"
            | "EFFECT_HAZE"
            | "EFFECT_ROAR"
            | "EFFECT_CONVERSION"
            | "EFFECT_TOXIC"
            | "EFFECT_LIGHT_SCREEN"
            | "EFFECT_REST"
            | "EFFECT_SUPER_FANG"
            | "EFFECT_SPECIAL_DEFENSE_UP_2"
            | "EFFECT_CONFUSE"
            | "EFFECT_POISON"
            | "EFFECT_PARALYZE"
            | "EFFECT_LEECH_SEED"
            | "EFFECT_SPLASH"
            | "EFFECT_ATTACK_UP_2"
            | "EFFECT_ENCORE"
            | "EFFECT_CONVERSION_2"
            | "EFFECT_LOCK_ON"
            | "EFFECT_HEAL_BELL"
            | "EFFECT_MEAN_LOOK"
            | "EFFECT_NIGHTMARE"
            | "EFFECT_PROTECT"
            | "EFFECT_SKILL_SWAP"
            | "EFFECT_FORESIGHT"
            | "EFFECT_PERISH_SONG"
            | "EFFECT_SANDSTORM"
            | "EFFECT_ENDURE"
            | "EFFECT_SWAGGER"
            | "EFFECT_ATTRACT"
            | "EFFECT_SAFEGUARD"
            | "EFFECT_RAIN_DANCE"
            | "EFFECT_SUNNY_DAY"
            | "EFFECT_BELLY_DRUM"
            | "EFFECT_PSYCH_UP"
            | "EFFECT_FUTURE_SIGHT"
            | "EFFECT_FAKE_OUT"
            | "EFFECT_STOCKPILE"
            | "EFFECT_SPIT_UP"
            | "EFFECT_SWALLOW"
            | "EFFECT_HAIL"
            | "EFFECT_TORMENT"
            | "EFFECT_WILL_O_WISP"
            | "EFFECT_CHARGE"
            | "EFFECT_TRICK"
            | "EFFECT_ROLE_PLAY"
            | "EFFECT_INGRAIN"
            | "EFFECT_RECYCLE"
            | "EFFECT_KNOCK_OFF"
            | "EFFECT_IMPRISON"
            | "EFFECT_REFRESH"
            | "EFFECT_GRUDGE"
            | "EFFECT_TEETER_DANCE"
            | "EFFECT_MUD_SPORT"
            | "EFFECT_WATER_SPORT"
            | "EFFECT_DRAGON_DANCE"
            | "EFFECT_CAMOUFLAGE"
    )
}

/// `AI_CV_ChangeSelfAbility_AbilitiesToEncourage` (:2503-2520) — SKILL_SWAP
/// and ROLE_PLAY are worth it when the *other* side has one of these.
pub(super) fn ability_encouraged(ability: &str) -> bool {
    matches!(
        ability,
        "SPEED_BOOST"
            | "BATTLE_ARMOR"
            | "SAND_VEIL"
            | "STATIC"
            | "FLASH_FIRE"
            | "WONDER_GUARD"
            | "EFFECT_SPORE"
            | "SWIFT_SWIM"
            | "HUGE_POWER"
            | "RAIN_DISH"
            | "CUTE_CHARM"
            | "SHED_SKIN"
            | "MARVEL_SCALE"
            | "PURE_POWER"
            | "CHLOROPHYLL"
            | "SHIELD_DUST"
    )
}

/// The `holdEffect` column the three item-aware CV scripts read — the ROM's
/// `gItemEffectTable`/`ItemId_GetHoldEffect` (`HOLD_EFFECT_*`,
/// include/constants/hold_effects.h). The port carries items by name, so the
/// values those scripts actually test are spelled out here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiHoldEffect {
    None,
    CureSlp,
    CureStatus,
    RestoreHp,
    EvasionUp,
    Leftovers,
    LightBall,
    ThickClub,
    ChoiceBand,
    MachoBrace,
    ConfuseBerry,
}

pub(super) fn ai_hold_effect(name: Option<&str>) -> AiHoldEffect {
    match name {
        Some("CHESTO_BERRY") => AiHoldEffect::CureSlp,
        Some("LUM_BERRY") => AiHoldEffect::CureStatus,
        Some("ORAN_BERRY") | Some("SITRUS_BERRY") | Some("BERRY_JUICE") => AiHoldEffect::RestoreHp,
        Some("LAX_INCENSE") => AiHoldEffect::EvasionUp,
        Some("LEFTOVERS") => AiHoldEffect::Leftovers,
        Some("LIGHT_BALL") => AiHoldEffect::LightBall,
        Some("THICK_CLUB") => AiHoldEffect::ThickClub,
        Some("CHOICE_BAND") => AiHoldEffect::ChoiceBand,
        Some("MACHO_BRACE") => AiHoldEffect::MachoBrace,
        Some("FIGY_BERRY") | Some("WIKI_BERRY") | Some("MAGO_BERRY") | Some("AGUAV_BERRY")
        | Some("IAPAPA_BERRY") => AiHoldEffect::ConfuseBerry,
        _ => AiHoldEffect::None,
    }
}

/// `AI_CV_Thief_EncourageItemsToSteal` (:1977-1985).
pub(super) fn ai_hold_effect_stealable(name: Option<&str>) -> bool {
    matches!(
        ai_hold_effect(name),
        AiHoldEffect::CureSlp
            | AiHoldEffect::CureStatus
            | AiHoldEffect::RestoreHp
            | AiHoldEffect::EvasionUp
            | AiHoldEffect::Leftovers
            | AiHoldEffect::LightBall
            | AiHoldEffect::ThickClub
    )
}

/// `AI_CV_Trick_EffectsToEncourage` (:2472-2480): the five confuse berries,
/// MACHO_BRACE and CHOICE_BAND.
pub(super) fn ai_hold_effect_trick_encouraged(e: AiHoldEffect) -> bool {
    matches!(
        e,
        AiHoldEffect::MachoBrace | AiHoldEffect::ConfuseBerry | AiHoldEffect::ChoiceBand
    )
}

/// `sDiscouragedPowerfulMoveEffects` (battle_ai_script_commands.c:245-260):
/// the moves `Cmd_get_how_powerful_move_is` refuses to rank.
pub(super) fn is_discouraged_effect(effect: &str) -> bool {
    matches!(
        effect,
        "EFFECT_EXPLOSION"
            | "EFFECT_DREAM_EATER"
            | "EFFECT_RAZOR_WIND"
            | "EFFECT_SKY_ATTACK"
            | "EFFECT_RECHARGE"
            | "EFFECT_SKULL_BASH"
            | "EFFECT_SOLAR_BEAM"
            | "EFFECT_SPIT_UP"
            | "EFFECT_FOCUS_PUNCH"
            | "EFFECT_SUPERPOWER"
            | "EFFECT_ERUPTION"
            | "EFFECT_OVERHEAT"
    )
}

impl Battle {

    /// The AI's per-move damage estimate roll: `simulatedRNG[i] = 100 -
    /// (Random() % 16)`, drawn once per move when the AI sets up
    /// (battle_ai_script_commands.c:305-311). Every damage figure the AI
    /// computes is scaled by it — `Cmd_if_can_faint` (:1475-1507) and
    /// `Cmd_get_how_powerful_move_is` (:966-1010) both multiply — so "this
    /// KOs" is an 85..100% estimate, not a certainty.
    pub(super) fn ai_damage_rolls(&mut self, _n: usize) -> [u8; 4] {
        // SetupAIData always initializes MAX_MON_MOVES, including empty and
        // exhausted slots, before any script or winner draw runs.
        [
            100 - self.rng.next(16) as u8,
            100 - self.rng.next(16) as u8,
            100 - self.rng.next(16) as u8,
            100 - self.rng.next(16) as u8,
        ]
    }

    pub(super) fn ai_move_limited(&self, name: &str, pp: u8, mv: &firered_data::MoveData) -> bool {
        self.move_limited(false,name,pp,mv)
    }

    /// The user's HP in whole percent (`100 * hp / maxHP`, the decomp's
    /// `if_hp_less_than` arithmetic, battle_ai_script_commands.c:544).
    pub(super) fn ai_hp_pct(&self, is_player: bool) -> u32 {
        let mon = if is_player { &self.player } else { &self.enemy };
        100 * mon.hp as u32 / mon.max_hp.max(1) as u32
    }

    /// `if_target_faster` (the `if_would_go_first 1` macro) — the target's
    /// effective Speed, stages and paralysis included (battle_main.c:3400).
    pub(super) fn ai_target_faster(&self) -> bool {
        self.eff_speed(true) > self.eff_speed(false)
    }

    /// The considered move's damage estimate × 100, `simulatedRNG` (`85..=100`) included
    /// (`Cmd_if_can_faint`, battle_ai_script_commands.c:1475-1507).
    pub(super) fn ai_move_damage_x100(&mut self, pokedex: &Pokedex, chart: &TypeChart, mv: &firered_data::MoveData, roll_pct: u8) -> u32 {
        self.last_calculated_power = u16::from(mv.power);
        let (dmg, _) = self.damage_modifiers(false).damage(
            pokedex, chart, &self.enemy, &self.enemy_stages, self.enemy_status,
            &self.player, &self.player_stages, self.player_status, mv, u16::from(mv.power), 1,
        );
        (u32::from(dmg) * u32::from(roll_pct)).max(100)
    }

    /// `Cmd_get_how_powerful_move_is` (battle_ai_script_commands.c:966-1010)
    /// over `sDiscouragedPowerfulMoveEffects` (:245-260): is `mv` the hardest
    /// hitting move the user owns? Discouraged effects are excluded from both
    /// sides of the comparison, each move carries its own `simulatedRNG`
    /// (`moveDmgs[i] = damage * simulatedRNG[i] / 100`, :1005), and a move of
    /// power <= 1 reports MOVE_POWER_DISCOURAGED — which the TryToFaint arm
    /// treats as "not reported", never as "not the most powerful".
    pub(super) fn ai_most_powerful(
        &mut self,
        pokedex: &Pokedex,
        chart: &TypeChart,
        mv: &firered_data::MoveData,
        roll_pct: u8,
        rolls: &[u8],
    ) -> bool {
        if mv.power <= 1 || is_discouraged_effect(&mv.effect) {
            return true;
        }
        let mine = self.ai_move_damage_x100(pokedex, chart, mv, roll_pct);
        for i in 0..self.enemy.moves.len() {
            let name = &self.enemy.moves[i].0;
            // Cmd_get_how_powerful_move_is compares all occupied damaging
            // slots, including exhausted or otherwise masked moves.
            let Some(other) = pokedex.move_(name) else { continue };
            if other.power <= 1 || is_discouraged_effect(&other.effect) {
                continue;
            }
            let r = rolls.get(i).copied().unwrap_or(100);
            if self.ai_move_damage_x100(pokedex, chart, other, r) > mine {
                return false;
            }
        }
        true
    }

    /// `if_has_move_with_effect AI_TARGET` (battle_ai_script_commands.c:1617)
    /// reads BATTLE_HISTORY's per-side used-move list, fed by
    /// `RecordLastUsedMoveByTarget` (:458-470) on every AI call — i.e. "has
    /// the player used a move of this effect lately", not "does he know one".
    /// The decomp pairs that history with the *user's* move slot in the same
    /// index (a vanilla quirk); this port keeps the plain history test.
    pub(super) fn player_used_effect(&self, pokedex: &Pokedex, effect: &str) -> bool {
        self.player_used_moves.iter().any(|n| {
            pokedex.move_(n).is_some_and(|m| m.effect == effect)
        })
    }

    /// `if_user_has_no_attacking_moves` (:892-900).
    pub(super) fn enemy_has_attacking_moves(&self, pokedex: &Pokedex) -> bool {
        self.enemy
            .moves
            .iter()
            .any(|(n, _)| pokedex.move_(n).is_some_and(|m| m.power != 0))
    }

    /// `if_has_move_with_effect AI_USER` (:1605-1616) — the user's own moveset.
    pub(super) fn enemy_has_effect(&self, pokedex: &Pokedex, effect: &str) -> bool {
        self.enemy
            .moves
            .iter()
            .any(|(n, _)| pokedex.move_(n).is_some_and(|m| m.effect == effect))
    }

    /// `get_last_used_move AI_TARGET` + `get_move_power_from_result`.
    pub(super) fn player_last_move_data<'a>(
        &self,
        pokedex: &'a Pokedex,
    ) -> Option<&'a firered_data::MoveData> {
        pokedex.move_(self.player_last_move.as_deref()?)
    }

    /// AI_CheckBadMove (data/battle_ai_scripts.s:52-602) as the script's own
    /// `Score_MinusX` values on the decomp's flat 100 base
    /// (battle_ai_script_commands.c:298-300). Each branch below names the
    /// script label and its line range; a branch that does not fire returns 0.
    pub(super) fn ai_check_bad_move_penalty(
        &self,
        pokedex: &Pokedex,
        chart: &TypeChart,
        mv: &firered_data::MoveData,
    ) -> i32 {
        // MOVE_POWER_DISCOURAGED jumps directly to CheckSoundproof. In
        // particular, status/fixed-power and the discouraged effect list
        // must not pass through the damaging move's type/ability veto.
        if mv.power > 1 && !is_discouraged_effect(&mv.effect) {
            // TypeCalc handles Levitate and Foresight here, but absorb/Flash
            // Fire are tested later by the script's separate -12 branches.
            let mut target = self.player.clone();
            if matches!(target.ability.as_deref(), Some("FLASH_FIRE" | "WATER_ABSORB" | "VOLT_ABSORB")) {
                target.ability = None;
            }
            if self.player_foresight && matches!(pokedex.type_name(mv.type_id), Some("TYPE_NORMAL" | "TYPE_FIGHTING")) {
                let ghost = pokedex.type_id("TYPE_GHOST");
                target.type_ids.retain(|id| Some(*id) != ghost);
            }
            let eff = chart.effectiveness(pokedex, mv.type_id, &target);
            if eff == 0 { return -10; }
            let absorbed = matches!((self.player.ability.as_deref(), pokedex.type_name(mv.type_id)),
                (Some("VOLT_ABSORB"), Some("TYPE_ELECTRIC")) |
                (Some("WATER_ABSORB"), Some("TYPE_WATER")) |
                (Some("FLASH_FIRE"), Some("TYPE_FIRE")));
            if absorbed { return -12; }
            // The AI script accepts exactly x2 here, even when x4 would also
            // damage Wonder Guard during actual move execution.
            if self.player.ability.as_deref() == Some("WONDER_GUARD") && eff != 20 {
                return -10;
            }
        }
        // AI's Soundproof script has its own nine-move list. It does not use
        // the larger runtime table (e.g. Hyper Voice / Heal Bell / Perish Song).
        if self.player.ability.as_deref() == Some("SOUNDPROOF") && matches!(mv.name.as_str(),
            "GROWL" | "ROAR" | "SING" | "SUPERSONIC" | "SCREECH" | "SNORE" |
            "UPROAR" | "METAL_SOUND" | "GRASS_WHISTLE") {
            return -10;
        }
        let hp_pct = self.ai_hp_pct(false);
        // Some effects share a variant with a differently-conditioned move;
        // the raw effect id separates them.
        if mv.effect == "EFFECT_SNORE" {
            // AI_CBM_DamageDuringSleep (:430-432).
            return if matches!(self.enemy_status, StatusCondition::Sleep(_)) { 0 } else { -8 };
        }
        if mv.effect == "EFFECT_DREAM_EATER" {
            // AI_CBM_DreamEater (:242-245).
            return if matches!(self.player_status, StatusCondition::Sleep(_)) { 0 } else { -8 };
        }
        let foe_bench = self.party.iter().skip(1).any(|m| m.hp > 0);
        match move_effect(mv) {
            // AI_CBM_AttackUp / DefenseUp / ... (:250-276): the user's stat is
            // already maxed ("if_stat_level_equal AI_USER, <stat>, 12"; the
            // decomp stores stages 0..12, this port -6..+6).
            MoveEffect::StatStage { stat, stages } if stages > 0 => {
                if stage_of(&self.enemy_stages, stat) >= 6 { -10 } else { 0 }
            }
            // AI_CBM_AttackDown / DefenseDown / ... (:278-310): the target's
            // stat is already at the floor.
            MoveEffect::StatStage { stat, .. } => {
                if stage_of(&self.player_stages, stat) <= -6 { -10 } else { 0 }
            }
            // AI_CBM_Confuse (:390-395): -5 when the target is already
            // confused, -10 for OWN_TEMPO. SWAGGER and FLATTER take the same
            // branch (:169, :193).
            MoveEffect::InflictStatus(StatusCondition::Confusion(_)) | MoveEffect::Swagger => {
                if self.player_confusion > 0 {
                    -5
                } else if self.player.ability.as_deref() == Some("OWN_TEMPO") {
                    -10
                } else {
                    0
                }
            }
            // AI_CBM_Sleep (:216-222) / AI_CBM_Poison (:344-355) /
            // AI_CBM_Paralyze (:401-407) / AI_CBM_WillOWisp (:535-543): the
            // ability/type immunity table plus "already has a status".
            MoveEffect::InflictStatus(s) => {
                if firered_data::status_immune(
                    pokedex,
                    self.player.ability.as_deref(),
                    &self.player.type_ids,
                    s,
                ) || !matches!(self.player_status, StatusCondition::None)
                {
                    -10
                } else {
                    0
                }
            }
            // AI_CBM_Explosion (:224-235): the losing trade — the user on its
            // last mon while the target still has a bench — is -10, and the
            // both-last case lands on Score_Minus1 (:232). A DAMP target
            // (or user) voids the move outright (:227).
            MoveEffect::Explosion => {
                if abilities::blocks_explosion(self.player.ability.as_deref())
                    || abilities::blocks_explosion(self.enemy.ability.as_deref())
                {
                    -10
                } else {
                    let own_bench = !self.enemy_queue.is_empty();
                    if !own_bench && foe_bench {
                        -10
                    } else {
                        -1
                    }
                }
            }
            // AI_CBM_Nightmare (:237-240).
            MoveEffect::Nightmare => {
                if self.player_nightmare {
                    -10
                } else if matches!(self.player_status, StatusCondition::Sleep(_)) {
                    0
                } else {
                    -8
                }
            }
            // AI_CBM_BellyDrum (:247-248).
            MoveEffect::BellyDrum => if hp_pct < 51 { -10 } else { 0 },
            // AI_CBM_Haze (:317-335) / AI_CBM_PsychUp (:181, same label):
            // nothing on either side to reset.
            MoveEffect::Haze | MoveEffect::PsychUp => {
                let flat = (0..7).all(|k| stage_of(&self.enemy_stages, stat_kind(k)) == 0)
                    && (0..7).all(|k| stage_of(&self.player_stages, stat_kind(k)) == 0);
                if flat { -10 } else { 0 }
            }
            // AI_CBM_Roar (data/battle_ai_scripts.s:337-342, BPRE 0x1DA14A):
            // a target with no bench or SUCTION_CUPS can't be dragged out.
            MoveEffect::Roar => {
                if !foe_bench || abilities::suction_cups(self.player.ability.as_deref()) {
                    -10
                } else {
                    0
                }
            }
            // AI_CBM_LightScreen (:357-359) / AI_CBM_Reflect (:397-399).
            MoveEffect::Screen { special } => {
                let up = if special { self.enemy_light_screen > 0 } else { self.enemy_reflect > 0 };
                if up { -8 } else { 0 }
            }
            // AI_CBM_OneHitKO (:361-366).
            MoveEffect::Ohko => {
                if self.player.level > self.enemy.level
                    || self.player.ability.as_deref() == Some("STURDY")
                {
                    -10
                } else {
                    0
                }
            }
            // AI_CBM_Mist (:382-384).
            MoveEffect::Mist => if self.enemy_mist > 0 { -8 } else { 0 },
            // AI_CBM_FocusEnergy (:386-388).
            MoveEffect::FocusEnergy => if self.enemy_focus { -10 } else { 0 },
            // AI_CBM_Substitute (:409-412).
            MoveEffect::Substitute => {
                if self.enemy_sub > 0 {
                    -8
                } else if hp_pct < 26 {
                    -10
                } else {
                    0
                }
            }
            // AI_CBM_LeechSeed (:414-420): an already-seeded or Grass target.
            MoveEffect::LeechSeed => {
                if self.player_seeded || self.player.type_ids.contains(&grass_id(pokedex)) {
                    -10
                } else {
                    0
                }
            }
            // AI_CBM_Disable (:422-424) / AI_CBM_Encore (:426-428).
            MoveEffect::Disable => if self.player_disabled.is_some() { -8 } else { 0 },
            MoveEffect::Encore => if self.player_encore.is_some() { -8 } else { 0 },
            // AI_CBM_CantEscape (:434-436) / AI_CBM_Foresight (:447-449).
            // The foresight check reads the *target* — the AI is the user, so
            // the mark that makes the move pointless is the player's own.
            MoveEffect::MeanLook => if self.player_locked { -10 } else { 0 },
            MoveEffect::Foresight => if self.player_foresight { -10 } else { 0 },
            // AI_CBM_PerishSong (:451-453).
            MoveEffect::PerishSong => if self.player_perish > 0 { -10 } else { 0 },
            // AI_CBM_Attract (:460-480): Cmd_get_gender uses current battle
            // species; actual Attract checks the original party members.
            MoveEffect::Attract => {
                let infatuated = self.player_love > 0
                    || self.player.ability.as_deref() == Some("OBLIVIOUS")
                    || !matches!(
                        (battle_gender(&self.enemy), battle_gender(&self.player)),
                        (Some(a), Some(b)) if a != b
                    );
                if infatuated { -10 } else { 0 }
            }
            // AI_CBM_Memento (:486-488).
            MoveEffect::Memento => {
                if stage_of(&self.player_stages, StatKind::Attack) <= -6 {
                    -10
                } else if stage_of(&self.player_stages, StatKind::SpAtk) <= -6 {
                    -8
                } else {
                    0
                }
            }
            // AI_CBM_BatonPass (:490-493): no bench to pass to.
            MoveEffect::BatonPass => if self.enemy_queue.is_empty() { -10 } else { 0 },
            // AI_CBM_Stockpile (:515-518) / AI_CBM_SpitUpAndSwallow (:520-524).
            MoveEffect::Stockpile => if self.enemy_stockpile >= 3 { -10 } else { 0 },
            MoveEffect::SpitUp | MoveEffect::Swallow => {
                if self.enemy_stockpile == 0 { -10 } else { 0 }
            }
            // AI_CBM_Torment (:531-533).
            MoveEffect::Torment => if self.player_tormented { -10 } else { 0 },
            // AI_CBM_Ingrain (:554-556) / AI_CBM_Recycle (:558-561).
            MoveEffect::Ingrain => if self.enemy_ingrain { -10 } else { 0 },
            MoveEffect::Recycle => if self.enemy_last_consumed.is_none() { -10 } else { 0 },
            // AI_CBM_Imprison (:563-565) / AI_CBM_Refresh (:567-569).
            MoveEffect::Imprison => if self.enemy_imprison { -10 } else { 0 },
            MoveEffect::Refresh => {
                if matches!(self.enemy_status, StatusCondition::None) { -10 } else { 0 }
            }
            // AI_CBM_MudSport (:571-573) / AI_CBM_WaterSport (:590-592).
            MoveEffect::Sport { electric } => {
                let up = if electric { self.enemy_mud_sport > 0 } else { self.enemy_water_sport > 0 };
                if up { -10 } else { 0 }
            }
            // AI_CBM_RainDance (:495-498) / SunnyDay (:500-503) / Sandstorm
            // (:455-458) / Hail (:526-529): the weather is already up.
            MoveEffect::SetWeather(w) => {
                if self.weather == w && self.weather_turns > 0 { -8 } else { 0 }
            }
            // AI_CBM_Sandstorm's neighbour: PSYCH_UP shares AI_CBM_Haze.
            // AI_CBM_FakeOut (:510-513): only the user's first turn.
            MoveEffect::FakeOut => if self.enemy_first_turn == 0 { -10 } else { 0 },
            // AI_CBM_FutureSight (:505-508): a shot is already in the air.
            MoveEffect::FutureSight => if self.has_future_attack(false) { -10 } else { 0 },
            // AI_CBM_Spikes (:443-445) / AI_CBM_Safeguard (:482-484).
            MoveEffect::Spikes => if self.player_spikes > 0 { -10 } else { 0 },
            MoveEffect::Safeguard => if self.enemy_safeguard > 0 { -8 } else { 0 },
            // AI_CBM_TrickAndKnockOff (:549-552).
            MoveEffect::Trick | MoveEffect::KnockOff => {
                if self.player.ability.as_deref() == Some("STICKY_HOLD") { -10 } else { 0 }
            }
            // AI_CBM_Tickle (:575-578) / AI_CBM_Curse (:438-441) /
            // AI_CBM_CosmicPower / BulkUp / CalmMind / DragonDance
            // (:580-602): two-stat moves whose first stat is worth -10 and
            // whose second is worth -8.
            MoveEffect::MultiBoost { a, b } => {
                if stage_of(&self.enemy_stages, a) >= 6 {
                    -10
                } else if stage_of(&self.enemy_stages, b) >= 6 {
                    -8
                } else {
                    0
                }
            }
            // EFFECT_TELEPORT is Score_Minus10 outright (:185).
            MoveEffect::Teleport => -10,
            // Everything else (the AI_CBM_HighRiskForDamage family among them)
            // only ever fires on the type-immunity arms handled above.
            _ => 0,
        }
    }

    /// The decomp's stat stage for one of the user's stats (0..12).
    pub(super) fn ai_stage(&self, s: StatKind) -> i32 {
        stage_of(&self.enemy_stages, s) as i32 + 6
    }

    /// Same for the target's stats.
    pub(super) fn ai_foe_stage(&self, s: StatKind) -> i32 {
        stage_of(&self.player_stages, s) as i32 + 6
    }

    /// `get_last_used_move AI_TARGET` + `get_move_power_from_result`.
    pub(super) fn player_last_move_power(&self, pokedex: &Pokedex) -> u8 {
        self.player_last_move_data(pokedex).map(|m| m.power).unwrap_or(0)
    }

    /// The target's own type list intersects the script's physical list
    /// (AI_CV_AttackDown's `PhysicalTypeList`, :1156-1163).
    pub(super) fn player_is_physical_type(&self, pokedex: &Pokedex) -> bool {
        self.player.type_ids.iter().any(|t| {
            pokedex.type_name(*t).is_some_and(is_physical_type)
        })
    }

    /// ... and the script's special list (AI_CV_LightScreen, :1465-1474).
    pub(super) fn player_is_special_type(&self, pokedex: &Pokedex) -> bool {
        self.player.type_ids.iter().any(|t| {
            pokedex.type_name(*t).is_some_and(|n| {
                matches!(
                    n,
                    "TYPE_FIRE"
                        | "TYPE_WATER"
                        | "TYPE_GRASS"
                        | "TYPE_ELECTRIC"
                        | "TYPE_PSYCHIC"
                        | "TYPE_ICE"
                        | "TYPE_DRAGON"
                        | "TYPE_DARK"
                )
            })
        })
    }

    /// Trainer AI: `BattleAI_ChooseMoveOrAction` (src/battle_ai_script_commands
    /// .c:363-409). Every legal move starts at the flat 100 the decomp seeds
    /// (:298-300); the trainer's flags then run the matching AI scripts — logic
    /// id 0/1/2 of `gBattleAI_ScriptsTable` (data/battle_ai_scripts.s:19-21) =
    /// CheckBadMove / CheckViability / TryToFaint — each of which adds its own
    /// Score_MinusX/Score_PlusX nudge (`Cmd_score`, :525-533, clamps at 0 after
    /// every step), and one of the best-scoring moves is drawn at random
    /// (:389-408). FRLG trainers only ever carry the low three bits (657 of 742
    /// rows = CHECK_BAD_MOVE alone, the other 85 = those three), so the other
    /// six scripts are moot for this game.
    pub fn pick_enemy_move(&mut self, pokedex: &Pokedex, chart: &TypeChart) -> String {
        if let Some(locked) = self.locked_action_move(false) { return locked.to_string(); }
        if self.all_moves_unusable(pokedex,false) {self.enemy_selected_move_slot=None;return "STRUGGLE".into();}
        if !self.is_trainer && self.ai_flags == 0 && !self.safari && !self.roamer {
            // OpponentHandleChooseMove's ordinary wild branch draws a native
            // slot with Random() & 3, rejecting MOVE_NONE only. PP and other
            // move restrictions are resolved by the later action controller.
            loop {
                let slot = self.rng.next(4) as usize;
                if let Some((name, _)) = self.enemy.moves.get(slot) {
                    if pokedex.move_(name).is_some() {self.enemy_selected_move_slot=Some(slot);return name.clone();}
                }
            }
        }
        let scored = self.ai_score_moves(pokedex, chart);
        if scored.is_empty() {
            // AreAllMovesUnusable: nothing to consider.
            return "STRUGGLE".into();
        }
        // :389-408 — collect every best-scoring move and draw one.
        let top = scored.iter().map(|(_, s)| *s).max().unwrap_or(0);
        let slots:Vec<_>=self.enemy.moves.iter().enumerate().filter(|(_, (name,_))|pokedex.move_(name).is_some()).map(|(slot,_)|slot).collect();
        let winners:Vec<_>=scored.iter().enumerate().filter(|(_,(_,score))|*score==top).map(|(i,_)|i).collect();
        let pick=winners[self.rng.next(winners.len() as u32) as usize];
        self.enemy_selected_move_slot=Some(slots[pick]);scored[pick].0.clone()
    }

    /// `GetAiScriptPointer` + `BattleAI_ChooseMoveOrAction`'s scoring pass
    /// (battle_ai_script_commands.c:296-381).
    pub(super) fn ai_score_moves(&mut self, pokedex: &Pokedex, chart: &TypeChart) -> Vec<(String, i32)> {
        let check_bad_move = self.ai_flags & 1 != 0;
        let check_viability = self.ai_flags & 2 != 0;
        let try_to_faint = self.ai_flags & 4 != 0;
        // `RecordLastUsedMoveByTarget` (:458-470) feeds the per-side used-move
        // history the `if_has_move_with_effect AI_TARGET` tests read.
        if let Some(last) = self.player_last_move.clone() {
            if self.player_used_moves.len() < 8 {
                self.player_used_moves.push(last);
            }
        }
        let moves = self.enemy.moves.clone();
        // simulatedRNG[] (:305-311): one 85..100% roll per move slot.
        let rolls = self.ai_damage_rolls(moves.len());
        let mut scored: Vec<(String, i32)> = Vec::new();
        for (i, (name, pp)) in moves.iter().enumerate() {
            let Some(mv) = pokedex.move_(name) else { continue };
            // CheckMoveLimitations (:302-311) zeroes the slot; the scripts
            // still run on it (only a no-PP slot is skipped entirely, :422-425),
            // so a masked move can pick up a bonus and come back.
            let mut score = if self.ai_move_limited(name, *pp, mv) { 0 } else { 100 };
            if *pp != 0 {
                if check_bad_move {
                    score = (score + self.ai_check_bad_move_penalty(pokedex, chart, mv)).max(0);
                }
                if check_viability {
                    score =
                        (score + self.ai_check_viability_penalty(pokedex, chart, mv)).max(0);
                }
                if try_to_faint {
                    let r = rolls.get(i).copied().unwrap_or(100);
                    score = (score
                        + self.ai_try_to_faint(pokedex, chart, mv, r, &rolls[..moves.len().min(4)]))
                        .max(0);
                }
            }
            scored.push((name.clone(), score));
        }
        scored
    }

    /// `Cmd_if_can_faint` (battle_ai_script_commands.c:1475-1507): a damaging
    /// move whose `simulatedRNG`-scaled estimate reaches the target's HP.
    /// Immune hits land on the decomp's "always at least 1" clamp.
    pub(super) fn ai_can_faint(
        &mut self,
        pokedex: &Pokedex,
        chart: &TypeChart,
        mv: &firered_data::MoveData,
        roll_pct: u8,
    ) -> bool {
        mv.power >= 2 && self.ai_move_damage_x100(pokedex, chart, mv, roll_pct) >= u32::from(self.player.hp) * 100
    }

    /// AI_TryToFaint (data/battle_ai_scripts.s:2767-2789) over
    /// `Cmd_if_can_faint` and `Cmd_get_how_powerful_move_is`.
    pub(super) fn ai_try_to_faint(
        &mut self,
        pokedex: &Pokedex,
        chart: &TypeChart,
        mv: &firered_data::MoveData,
        roll_pct: u8,
        rolls: &[u8],
    ) -> i32 {
        if self.ai_can_faint(pokedex, chart, mv, roll_pct) {
            // :2781 — the self-KO moves leave the bonus chain with no score at
            // all ("if_effect EFFECT_EXPLOSION, AI_TryToFaint_End").
            if matches!(move_effect(mv), MoveEffect::Explosion) {
                return 0;
            }
            // :2780-2786 — a priority strike banks +2 and then +4.
            if mv.priority > 0 {
                6
            } else {
                4
            }
        } else if !self.ai_most_powerful(pokedex, chart, mv, roll_pct, rolls) {
            -1 // :2769-2770
        } else {
            0
        }
    }
}
