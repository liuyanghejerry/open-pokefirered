//! Ai viability for single battles and field menus.

use super::*;

impl Battle {

    /// `AI_CheckViability` (data/battle_ai_scripts.s:653-776 dispatch plus the
    /// `AI_CV_*` bodies): the per-effect nudges on the same flat 100 base
    /// (battle_ai_script_commands.c:298-300). Each arm names its script label
    /// and line range; the RNG draws follow the script's
    /// `if_random_less_than N` order and short-circuits, so the stream lines
    /// up with the ROM's.
    pub(super) fn ai_check_viability_penalty(
        &mut self,
        pokedex: &Pokedex,
        chart: &TypeChart,
        mv: &firered_data::MoveData,
    ) -> i32 {
        let hp = self.ai_hp_pct(false);
        let foe_hp = self.ai_hp_pct(true);
        let eff = chart.effectiveness(pokedex, mv.type_id, &self.player);
        let faster = self.ai_target_faster();
        match move_effect(mv) {
            // ---- M557: the rest of the `AI_CV_*` family
            // (data/battle_ai_scripts.s:653-776 dispatch). Each arm names its
            // script label and line range; the RNG draws follow the script's
            // `if_random_less_than` order and short-circuits. ----
            // AI_CV_AlwaysHit (:1112-1127) — SWIFT / FEINT_ATTACK class.
            MoveEffect::Hit | MoveEffect::FlinchHit { .. }
                if mv.effect == "EFFECT_ALWAYS_HIT" =>
            {
                if self.ai_foe_stage(StatKind::Evasion) > 10
                    || self.ai_stage(StatKind::Accuracy) < 2
                {
                    1
                } else if self.ai_foe_stage(StatKind::Evasion) > 8
                    || self.ai_stage(StatKind::Accuracy) < 4
                {
                    if self.rng.next(256) < 100 { 0 } else { 1 }
                } else {
                    0
                }
            }
            // AI_CV_MirrorMove (:844-859).
            MoveEffect::MirrorMove => {
                let mirrored = self
                    .player_last_move_data(pokedex)
                    .map(|m| m.name.clone())
                    .unwrap_or_default();
                let encouraged = mirror_move_encouraged(&mirrored);
                if !faster && encouraged {
                    if self.rng.next(256) < 128 { 0 } else { 2 }
                } else if encouraged {
                    0
                } else if self.rng.next(256) < 80 {
                    0
                } else {
                    -1
                }
            }
            // AI_CV_Haze (:1311-1348).
            MoveEffect::Haze => {
                let mine_high = [
                    StatKind::Attack,
                    StatKind::Defense,
                    StatKind::SpAtk,
                    StatKind::SpDef,
                    StatKind::Evasion,
                ]
                .iter()
                .any(|k| self.ai_stage(*k) > 8);
                let foe_low = [
                    StatKind::Attack,
                    StatKind::Defense,
                    StatKind::SpAtk,
                    StatKind::SpDef,
                    StatKind::Accuracy,
                ]
                .iter()
                .any(|k| self.ai_foe_stage(*k) < 4);
                let mut s = 0;
                if mine_high || foe_low {
                    if self.rng.next(256) >= 50 {
                        s -= 3;
                    }
                }
                if foe_low && self.rng.next(256) >= 50 {
                    s += 3;
                }
                s
            }
            // AI_CV_Roar (:1357-1371).
            MoveEffect::Roar => {
                let foe_high = [
                    StatKind::Attack,
                    StatKind::Defense,
                    StatKind::SpAtk,
                    StatKind::SpDef,
                    StatKind::Evasion,
                ]
                .iter()
                .any(|k| self.ai_foe_stage(*k) > 8);
                if !foe_high {
                    -3
                } else if self.rng.next(256) >= 128 {
                    2
                } else {
                    0
                }
            }
            // AI_CV_Bide (:1350-1355).
            MoveEffect::Bide => if hp > 90 { 0 } else { -2 },
            // AI_CV_Conversion (:1373-1383): only a hurt user is refused
            // outright; a healthy one is judged by the turn counter.
            MoveEffect::Conversion => {
                if hp <= 90 {
                    -2
                } else if self.battle_turn <= 1 {
                    0 // AI_CV_Conversion2's `get_turn_count == 0`
                } else if self.rng.next(256) < 200 {
                    -2
                } else {
                    0
                }
            }
            // AI_CV_DestinyBond (:1910-1928).
            MoveEffect::DestinyBond => {
                let mut s = -1;
                if faster {
                    return s;
                }
                if hp > 70 {
                    return s;
                }
                if self.rng.next(256) >= 128 {
                    s += 1;
                }
                if hp > 50 {
                    return s;
                }
                if self.rng.next(256) >= 128 {
                    s += 1;
                }
                if hp > 30 {
                    return s;
                }
                if self.rng.next(256) < 100 {
                    return s;
                }
                s + 2
            }
            // AI_CV_Flail (:1930-1954).
            MoveEffect::Flail => {
                let mut s = 0;
                if faster {
                    if hp > 60 {
                        return -1;
                    }
                    if hp > 40 {
                        return 0;
                    }
                } else {
                    if hp > 33 {
                        return -1;
                    }
                    if hp > 20 {
                        return 0;
                    }
                    if hp < 8 {
                        s += 1; // :1934 → AI_CV_Flail_ScoreUp1
                    }
                }
                // AI_CV_Flail3 (:1945-1947).
                if self.rng.next(256) < 100 {
                    s
                } else {
                    s + 1
                }
            }
            // AI_CV_Thief (:1964-1975) over the hold-effect list at
            // :1977-1985.
            MoveEffect::Thief => {
                if !ai_hold_effect_stealable(self.player.held_behavior()) {
                    -2
                } else if self.rng.next(256) < 50 {
                    0
                } else {
                    1
                }
            }
            // AI_CV_Curse (:1987-2012): a Ghost user curses the foe, anything
            // else boosts its own Defense line.
            MoveEffect::Curse => {
                let ghost = self
                    .enemy
                    .type_ids
                    .iter()
                    .any(|t| pokedex.type_name(*t) == Some("TYPE_GHOST"));
                if ghost {
                    if hp > 80 { 0 } else { -1 }
                } else {
                    let mut s = 0;
                    if self.ai_stage(StatKind::Defense) > 9 {
                        return 0;
                    }
                    if self.rng.next(256) >= 128 {
                        s += 1;
                    }
                    if self.ai_stage(StatKind::Defense) > 7 {
                        return s;
                    }
                    if self.rng.next(256) >= 128 {
                        s += 1;
                    }
                    if self.ai_stage(StatKind::Defense) > 6 {
                        return s;
                    }
                    if self.rng.next(256) < 128 {
                        return s;
                    }
                    s + 1
                }
            }
            // AI_CV_LockOn (:1898-1903).
            MoveEffect::LockOn => {
                if self.rng.next(256) < 128 { 0 } else { 2 }
            }
            // AI_CV_SleepTalk (:1905-1908).
            MoveEffect::SleepTalk => 2,
            // AI_CV_Protect (:2014-2060).
            MoveEffect::Protect => self.ai_cv_protect(pokedex),
            // AI_CV_Foresight (:2062-2079).
            MoveEffect::Foresight => {
                let ghost = self
                    .enemy
                    .type_ids
                    .iter()
                    .any(|t| pokedex.type_name(*t) == Some("TYPE_GHOST"));
                if ghost || self.ai_stage(StatKind::Evasion) > 8 {
                    if self.rng.next(256) < 80 { 0 } else { 2 }
                } else {
                    -2
                }
            }
            // AI_CV_Endure (:2081-2094).
            MoveEffect::Endure => {
                if hp < 4 {
                    -1
                } else if hp >= 35 {
                    0
                } else if self.rng.next(256) < 70 {
                    0
                } else {
                    1
                }
            }
            // AI_CV_BatonPass (:2096-2137).
            MoveEffect::BatonPass => {
                let stats = [
                    StatKind::Attack,
                    StatKind::Defense,
                    StatKind::SpAtk,
                    StatKind::SpDef,
                    StatKind::Evasion,
                ];
                let high = stats.iter().any(|k| self.ai_stage(*k) > 8);
                if high {
                    // :2104-2115: the HP gate depends on who moves first, and
                    // BatonPass4's 31% draw follows either way.
                    let gate = if faster { 70 } else { 60 };
                    if hp > gate || self.rng.next(256) < 80 {
                        0
                    } else {
                        2
                    }
                } else if !stats.iter().any(|k| self.ai_stage(*k) > 7) {
                    // :2117-2123 → AI_CV_BatonPass_ScoreDown2.
                    -2
                } else if faster {
                    // :2125-2131 AI_CV_BatonPass7/8.
                    if hp < 70 { 0 } else { -2 }
                } else if hp > 60 {
                    -2
                } else {
                    0
                }
            }
            // AI_CV_Pursuit (:2139-2157): the +1 only ever fires *after* the
            // user's first turn (`if_not_equal 0, End`).
            MoveEffect::Hit | MoveEffect::FlinchHit { .. } if mv.effect == "EFFECT_PURSUIT" => {
                if self.battle_turn <= 1 {
                    0
                } else {
                    let ghost_or_psychic = self.player.type_ids.iter().any(|t| {
                        matches!(
                            pokedex.type_name(*t),
                            Some("TYPE_GHOST") | Some("TYPE_PSYCHIC")
                        )
                    });
                    if ghost_or_psychic && self.rng.next(256) >= 128 {
                        1
                    } else {
                        0
                    }
                }
            }
            // AI_CV_RainDance (:2159-2182): a slower SWIFT_SWIM user takes the
            // +1 route straight away (:2160-2162).
            MoveEffect::SetWeather(1) => {
                let swift = self.enemy.ability.as_deref() == Some("SWIFT_SWIM");
                if !self.ai_user_faster() && swift {
                    return 1;
                }
                if hp < 40 {
                    return -1;
                }
                if matches!(self.weather, 2 | 3 | 4)
                    || self.enemy.ability.as_deref() == Some("RAIN_DISH")
                {
                    1
                } else {
                    0
                }
            }
            // AI_CV_SunnyDay (:2184-2200).
            MoveEffect::SetWeather(2) => {
                if hp < 40 {
                    -1
                } else if matches!(self.weather, 1 | 3 | 4) {
                    1
                } else {
                    0
                }
            }
            // AI_CV_Hail (:2387-2403).
            MoveEffect::SetWeather(4) => {
                if hp < 40 {
                    -1
                } else if matches!(self.weather, 1 | 2 | 3) {
                    1
                } else {
                    0
                }
            }
            // AI_CV_BellyDrum (:2202-2210).
            MoveEffect::BellyDrum => if hp < 90 { -2 } else { 0 },
            // AI_CV_PsychUp (:2212-2241).
            MoveEffect::PsychUp => {
                let foe_high = [
                    StatKind::Attack,
                    StatKind::Defense,
                    StatKind::SpAtk,
                    StatKind::SpDef,
                    StatKind::Evasion,
                ]
                .iter()
                .any(|k| self.ai_foe_stage(*k) > 8);
                if !foe_high {
                    return -2;
                }
                let mine_low = [
                    StatKind::Attack,
                    StatKind::Defense,
                    StatKind::SpAtk,
                    StatKind::SpDef,
                ]
                .iter()
                .any(|k| self.ai_stage(*k) < 7);
                if mine_low {
                    // :2232-2234 AI_CV_PsychUp3.
                    if self.rng.next(256) < 128 { 0 } else { 1 }
                } else if self.ai_stage(StatKind::Evasion) < 7 {
                    // :2225 AI_CV_PsychUp_ScoreUp1.
                    1
                } else if self.rng.next(256) < 50 {
                    0
                } else {
                    -2
                }
            }
            // AI_CV_MirrorCoat (:2243-2297) and AI_CV_Counter
            // (:1725-1779).
            MoveEffect::MirrorCoat => self.ai_cv_reflect_attack(pokedex, true),
            MoveEffect::Counter => self.ai_cv_reflect_attack(pokedex, false),
            // AI_CV_ChargeUpMove (:2310-2322) — SOLAR_BEAM, SKULL_BASH,
            // RAZOR_WIND, SKY_ATTACK share the dispatch arm.
            MoveEffect::SolarBeam | MoveEffect::ChargeUp => {
                if matches!(eff, 2 | 5) || self.player_used_effect(pokedex, "EFFECT_PROTECT") {
                    -2
                } else if hp > 38 {
                    0
                } else {
                    -1
                }
            }
            // AI_CV_SemiInvulnerable (:2324-2366). The vanilla list swap
            // between hail and sandstorm (:2329-2331) is kept as written.
            MoveEffect::SemiInvul => {
                if !self.player_used_effect(pokedex, "EFFECT_PROTECT") {
                    return -1;
                }
                let mut encourage = self.player_toxic_turns > 0
                    || self.player_cursed
                    || self.player_seeded;
                if !encourage && self.weather == 4 {
                    encourage = self.enemy.type_ids.iter().any(|t| {
                        matches!(
                            pokedex.type_name(*t),
                            Some("TYPE_GROUND") | Some("TYPE_ROCK") | Some("TYPE_STEEL")
                        )
                    });
                }
                if !encourage && self.weather == 3 {
                    encourage = self
                        .enemy
                        .type_ids
                        .iter()
                        .any(|t| pokedex.type_name(*t) == Some("TYPE_ICE"));
                }
                if !encourage && !faster {
                    // :2354-2359 — LOCK_ON answers the stall.
                    let lock_on = self
                        .player_last_move_data(pokedex)
                        .is_some_and(|m| m.effect == "EFFECT_LOCK_ON");
                    encourage = !lock_on;
                }
                if encourage && self.rng.next(256) >= 80 {
                    1
                } else {
                    0
                }
            }
            // AI_CV_FakeOut (:2374-2376).
            MoveEffect::FakeOut => 2,
            // AI_CV_SpitUp (:2378-2385).
            MoveEffect::SpitUp => {
                if self.enemy_stockpile < 2 || self.rng.next(256) < 80 {
                    0
                } else {
                    2
                }
            }
            // AI_CV_Facade (:2405-2411). The vanilla quirk is kept: the
            // *target's* status is read, not the user's.
            MoveEffect::Hit | MoveEffect::FlinchHit { .. } if mv.effect == "EFFECT_FACADE" => {
                if matches!(
                    self.player_status,
                    StatusCondition::Poison | StatusCondition::Burn | StatusCondition::Paralysis
                ) || self.player_toxic_turns > 0
                {
                    1
                } else {
                    0
                }
            }
            // AI_CV_FocusPunch (:2413-2436).
            MoveEffect::FocusPunch => {
                if matches!(eff, 2 | 5) {
                    return -1;
                }
                if matches!(self.player_status, StatusCondition::Sleep(_)) {
                    return 1;
                }
                let helpless =
                    self.player_love > 0 || (self.player_confusion > 0);
                if helpless {
                    // :2429-2433 AI_CV_FocusPunch3 → ScoreUp1.
                    return if self.rng.next(256) < 100 { 0 } else { 1 };
                }
                if self.battle_turn <= 1 || self.rng.next(256) < 100 {
                    0
                } else {
                    1
                }
            }
            // AI_CV_SmellingSalt (:2438-2446).
            MoveEffect::Hit | MoveEffect::FlinchHit { .. }
                if mv.effect == "EFFECT_SMELLINGSALT" =>
            {
                if matches!(self.player_status, StatusCondition::Paralysis) {
                    1
                } else {
                    0
                }
            }
            // AI_CV_Trick (:2448-2470) over the hold-effect lists at
            // :2472-2484.
            MoveEffect::Trick => {
                let mine = ai_hold_effect(self.enemy.held_behavior());
                let theirs = ai_hold_effect(self.player.held_behavior());
                if mine == AiHoldEffect::ChoiceBand {
                    // :2457-2461 AI_CV_Trick3.
                    if theirs == AiHoldEffect::ChoiceBand {
                        -3
                    } else {
                        5
                    }
                } else if ai_hold_effect_trick_encouraged(mine) {
                    // :2463-2467 AI_CV_Trick4.
                    if ai_hold_effect_trick_encouraged(theirs) {
                        -3
                    } else if self.rng.next(256) < 50 {
                        0
                    } else {
                        2
                    }
                } else {
                    -3
                }
            }
            // AI_CV_ChangeSelfAbility (:2486-2501) — SKILL_SWAP / ROLE_PLAY.
            MoveEffect::SkillSwap | MoveEffect::RolePlay => {
                let mine = self
                    .enemy
                    .ability
                    .as_deref()
                    .is_some_and(ability_encouraged);
                if mine {
                    -1
                } else if self.player.ability.as_deref().is_some_and(ability_encouraged) {
                    if self.rng.next(256) < 50 { 0 } else { 2 }
                } else {
                    0
                }
            }
            // AI_CV_Superpower (:2522-2537) — the port's SelfAtkDefDown.
            MoveEffect::SelfAtkDefDown => {
                if matches!(eff, 2 | 5) || self.ai_stage(StatKind::Attack) < 6 {
                    -1
                } else if !faster {
                    if hp < 60 { 0 } else { -1 }
                } else if hp > 40 {
                    -1
                } else {
                    0
                }
            }
            // AI_CV_Overheat (:2719-2733) — SelfSpAtkDown2.
            MoveEffect::SelfSpAtkDown2 => {
                if matches!(eff, 2 | 5) {
                    -1
                } else if !faster {
                    if hp > 60 { 0 } else { -1 }
                } else if hp > 80 {
                    0
                } else {
                    -1
                }
            }
            // AI_CV_MagicCoat (:2539-2560).
            MoveEffect::MagicCoat => {
                let mut s = 0;
                if !(foe_hp > 30 || self.rng.next(256) < 100) {
                    s -= 1;
                }
                if self.battle_turn <= 1 {
                    // AI_CV_MagicCoat2.
                    return if self.rng.next(256) < 150 { s } else { s + 1 };
                }
                // AI_CV_MagicCoat4.
                if self.rng.next(256) < 30 {
                    s
                } else {
                    s - 1
                }
            }
            // AI_CV_Recycle (:2562-2573) over the item list at :2575-2579.
            MoveEffect::Recycle => {
                let encouraged = self
                    .enemy_last_consumed
                    .as_deref()
                    .is_some_and(|n| matches!(n, "CHESTO_BERRY" | "LUM_BERRY" | "STARF_BERRY"));
                if !encouraged {
                    -2
                } else if self.rng.next(256) < 50 {
                    0
                } else {
                    1
                }
            }
            // AI_CV_Revenge (:2581-2593).
            MoveEffect::Revenge => {
                let helpless = matches!(self.player_status, StatusCondition::Sleep(_))
                    || self.player_love > 0
                    || (self.player_confusion > 0);
                if helpless || self.rng.next(256) < 180 {
                    -2
                } else {
                    2
                }
            }
            // AI_CV_BrickBreak (:2595-2603): the foe's REFLECT is the point.
            MoveEffect::BrickBreak => {
                if self.player_reflect > 0 { 1 } else { 0 }
            }
            // AI_CV_KnockOff (:2605-2613).
            MoveEffect::KnockOff => {
                if foe_hp < 30 || self.battle_turn <= 1 || self.rng.next(256) < 180 {
                    0
                } else {
                    1
                }
            }
            // AI_CV_Endeavor (:2615-2631).
            MoveEffect::Endeavor => {
                if foe_hp < 70 {
                    -1
                } else if !faster {
                    if hp > 40 { -1 } else { 1 }
                } else if hp > 50 {
                    -1
                } else {
                    1
                }
            }
            // AI_CV_Eruption (:2633-2647) — ERUPTION / WATER_SPOUT.
            MoveEffect::HpScaled => {
                if matches!(eff, 2 | 5) {
                    -1
                } else if !faster {
                    if foe_hp > 50 { 0 } else { -1 }
                } else if foe_hp > 70 {
                    0
                } else {
                    -1
                }
            }
            // AI_CV_Imprison (:2649-2656).
            MoveEffect::Imprison => {
                if self.battle_turn <= 1 || self.rng.next(256) < 100 {
                    0
                } else {
                    2
                }
            }
            // AI_CV_Snatch (:2668-2699).
            MoveEffect::Snatch => self.ai_cv_snatch(pokedex),
            // AI_CV_MudSport (:2701-2717) / AI_CV_WaterSport (:2735-2751).
            MoveEffect::Sport { electric } => {
                let wants = self.player.type_ids.iter().any(|t| {
                    pokedex.type_name(*t)
                        == Some(if electric { "TYPE_ELECTRIC" } else { "TYPE_FIRE" })
                });
                if hp < 50 || !wants {
                    -1
                } else {
                    1
                }
            }
            // AI_CV_DragonDance (:2753-2764).
            MoveEffect::MultiBoost { .. } if mv.effect == "EFFECT_DRAGON_DANCE" => {
                if !faster {
                    if hp > 50 {
                        0
                    } else if self.rng.next(256) < 70 {
                        0
                    } else {
                        -1
                    }
                } else if self.rng.next(256) < 128 {
                    0
                } else {
                    1
                }
            }
            // AI_CV_Refresh (:2658-2666).
            MoveEffect::Refresh => if foe_hp < 50 { -1 } else { 0 },
            // AI_CV_SpeedDownFromChance (:1180-1196): only the three riders
            // the script names reach AI_CV_SpeedDown.
            MoveEffect::StatDownHit { stat: StatKind::Speed, .. }
                if matches!(mv.name.as_str(), "ICY_WIND" | "ROCK_TOMB" | "MUD_SHOT") =>
            {
                if !faster {
                    -3
                } else if self.rng.next(256) >= 70 {
                    2
                } else {
                    0
                }
            }
            // AI_CV_VitalThrow (:1635-1646).
            MoveEffect::Hit | MoveEffect::FlinchHit { .. } if mv.effect == "EFFECT_VITAL_THROW" => {
                if faster || hp > 60 {
                    0
                } else if hp < 40 {
                    if self.rng.next(256) < 50 { 0 } else { -1 }
                } else if self.rng.next(256) < 180 {
                    0
                } else {
                    -1
                }
            }
            // AI_CV_Encore (:1793-1809) over the encouraged-effect list at
            // :1811-1874.
            MoveEffect::Encore => {
                let stranded = self.player_disabled.is_some()
                    || (!faster
                        && self
                            .player_last_move_data(pokedex)
                            .is_some_and(|m| encore_encouraged(&m.effect)));
                if stranded {
                    // AI_CV_Encore2's `if_random_less_than 30, End` keeps the
                    // score where it was; only the fall-through adds 3.
                    if self.rng.next(256) < 30 { 0 } else { 3 }
                } else {
                    -2
                }
            }

            // AI_CV_Sleep (:778-788).
            MoveEffect::InflictStatus(StatusCondition::Sleep(_)) => {
                let likes_sleep = self.player_used_effect(pokedex, "EFFECT_DREAM_EATER")
                    || self.player_used_effect(pokedex, "EFFECT_NIGHTMARE");
                if likes_sleep && self.rng.next(256) >= 128 {
                    1
                } else {
                    0
                }
            }
            // AI_CV_Absorb (:790-800).
            MoveEffect::Absorb if mv.effect == "EFFECT_ABSORB" => {
                if matches!(eff, 5 | 2) && self.rng.next(256) >= 50 {
                    -3
                } else {
                    0
                }
            }
            // AI_CV_DreamEater (:833-842).
            MoveEffect::Absorb => {
                if matches!(eff, 5 | 2) {
                    -1
                } else {
                    0
                }
            }
            // AI_CV_SelfKO (:802-831).
            MoveEffect::Explosion => {
                let mut s = 0;
                let mut encourage1 = true;
                if self.ai_foe_stage(StatKind::Evasion) >= 7 {
                    s -= 1;
                    if self.ai_foe_stage(StatKind::Evasion) < 10 {
                        encourage1 = true;
                    } else if self.rng.next(256) < 128 {
                        encourage1 = true;
                    } else {
                        s -= 1;
                    }
                }
                if !encourage1 {
                    return s;
                }
                if hp >= 80 && !faster {
                    if self.rng.next(256) < 50 {
                        return s;
                    }
                    return s - 3;
                }
                // AI_CV_SelfKO_Encourage2 (:815-818).
                if hp > 50 {
                    // AI_CV_SelfKO_Encourage4 (:826-828).
                    if self.rng.next(256) < 50 {
                        return s;
                    }
                    return s - 1;
                }
                if self.rng.next(256) < 128 {
                    // AI_CV_SelfKO_Encourage3 (:820-824).
                    if hp > 30 || self.rng.next(256) < 50 {
                        return s;
                    }
                    return s + 1;
                }
                s += 1;
                if hp > 30 || self.rng.next(256) < 50 {
                    s
                } else {
                    s + 1
                }
            }
            // AI_CV_AttackUp (:905-925) — ATTACK_UP and ATTACK_UP_2.
            MoveEffect::StatStage { stat: StatKind::Attack, stages } if stages > 0 => {
                let mut s = 0;
                if self.ai_stage(StatKind::Attack) < 9 {
                    if hp == 100 && self.rng.next(256) >= 128 {
                        s += 2;
                    }
                } else if self.rng.next(256) >= 100 {
                    s -= 1;
                }
                if hp > 70 {
                    return s;
                }
                if hp < 40 || self.rng.next(256) >= 40 {
                    return s - 2;
                }
                s
            }
            // AI_CV_DefenseUp (:927-959) — DEFENSE_UP, DEFENSE_UP_2,
            // DEFENSE_CURL.
            MoveEffect::StatStage { stat: StatKind::Defense, stages } if stages > 0 => {
                let mut s = 0;
                if self.ai_stage(StatKind::Defense) < 9 {
                    if hp == 100 && self.rng.next(256) >= 128 {
                        s += 2;
                    }
                } else if self.rng.next(256) >= 100 {
                    s -= 1;
                }
                if hp < 70 {
                    // AI_CV_DefenseUp4 (:942-950).
                    if hp < 40 {
                        return s - 2;
                    }
                    self.ai_defense_up4(pokedex, s)
                } else if self.rng.next(256) < 200 {
                    s
                } else {
                    self.ai_defense_up4(pokedex, s)
                }
            }
            // AI_CV_SpeedUp (:973-983) — SPEED_UP and SPEED_UP_2.
            MoveEffect::StatStage { stat: StatKind::Speed, stages } if stages > 0 => {
                if !faster {
                    -3
                } else if self.rng.next(256) >= 70 {
                    3
                } else {
                    0
                }
            }
            // AI_CV_SpAtkUp (:985-1005).
            MoveEffect::StatStage { stat: StatKind::SpAtk, stages } if stages > 0 => {
                let mut s = 0;
                if self.ai_stage(StatKind::SpAtk) < 9 {
                    if hp == 100 && self.rng.next(256) >= 128 {
                        s += 2;
                    }
                } else if self.rng.next(256) >= 100 {
                    s -= 1;
                }
                if hp > 70 {
                    return s;
                }
                if hp < 40 {
                    return s - 2;
                }
                if self.rng.next(256) < 70 {
                    s
                } else {
                    s - 2
                }
            }
            // AI_CV_SpDefUp (:1007-1039) and CALM_MIND's arm (:774).
            MoveEffect::StatStage { stat: StatKind::SpDef, stages } if stages > 0 => {
                let mut s = 0;
                if self.ai_stage(StatKind::SpDef) < 9 {
                    if hp == 100 && self.rng.next(256) >= 128 {
                        s += 2;
                    }
                } else if self.rng.next(256) >= 100 {
                    s -= 1;
                }
                if hp < 70 {
                    // AI_CV_SpDefUp4 (:1022-1030).
                    if hp < 40 {
                        return s - 2;
                    }
                    self.ai_spdef_up4(pokedex, s)
                } else if self.rng.next(256) < 200 {
                    s
                } else {
                    self.ai_spdef_up4(pokedex, s)
                }
            }
            // AI_CV_AccuracyUp (:1053-1063).
            MoveEffect::StatStage { stat: StatKind::Accuracy, stages } if stages > 0 => {
                let to_acc2 = self.ai_stage(StatKind::Accuracy) < 9
                    || self.rng.next(256) < 50;
                if !to_acc2 {
                    -2
                } else if hp > 70 {
                    0
                } else {
                    -2
                }
            }
            // AI_CV_EvasionUp (:1065-1110) — MINIMIZE and DOUBLE_TEAM.
            MoveEffect::StatStage { stat: StatKind::Evasion, stages } if stages > 0 => {
                let mut s = 0;
                if !(hp < 90 || self.rng.next(256) < 100) {
                    s += 3;
                }
                if self.ai_stage(StatKind::Evasion) >= 9 && self.rng.next(256) >= 128 {
                    s -= 1;
                }
                // AI_CV_EvasionUp3/4 (:1075-1082): the toxiced target's +3
                // sits behind the 50%-HP gate and one more 50/50.
                if self.player_toxic_turns > 0 {
                    let to4 = hp > 50 || self.rng.next(256) < 80;
                    if to4 && self.rng.next(256) >= 50 {
                        s += 3;
                    }
                }
                if self.player_seeded && self.rng.next(256) < 70 {
                    s += 3;
                }
                if self.enemy_ingrain && self.rng.next(256) < 128 {
                    s += 2;
                }
                if self.player_cursed && self.rng.next(256) < 70 {
                    s += 3;
                }
                if hp > 70 {
                    return s;
                }
                if self.ai_stage(StatKind::Evasion) == 6 {
                    return s;
                }
                if hp < 40 || foe_hp < 40 {
                    return s - 2;
                }
                if self.rng.next(256) < 70 {
                    s
                } else {
                    s - 2
                }
            }
            // AI_CV_AttackDown (:1129-1153) — GROWL, FEATHER_DANCE, CHARM.
            MoveEffect::StatStage { stat: StatKind::Attack, .. } => {
                let mut s = 0;
                if self.ai_foe_stage(StatKind::Attack) != 6 {
                    s -= 1;
                    if hp <= 90 {
                        s -= 1;
                        // AI_CV_AttackDown2 (:1135-1138).
                        if self.ai_foe_stage(StatKind::Attack) <= 3 && self.rng.next(256) >= 50 {
                            s -= 2;
                        }
                    }
                }
                // AI_CV_AttackDown3 (:1140-1142).
                if foe_hp <= 70 {
                    s -= 2;
                    // AI_CV_AttackDown4 (:1144-1150).
                    if !self.player_is_physical_type(pokedex) && self.rng.next(256) >= 50 {
                        s -= 2;
                    }
                }
                s
            }
            // AI_CV_DefenseDown (:1165-1178) — LEER, TAIL_WHIP, SCREECH.
            MoveEffect::StatStage { stat: StatKind::Defense, .. } => {
                let mut s = 0;
                if hp < 70 || self.ai_foe_stage(StatKind::Defense) <= 3 {
                    if self.rng.next(256) >= 50 {
                        s -= 2;
                    }
                }
                if foe_hp <= 70 {
                    s -= 2;
                }
                s
            }
            // AI_CV_SpeedDown (:1180-1196) — SCARY_FACE and the
            // SPEED_DOWN_HIT riders (ICY_WIND/ROCK_TOMB/MUD_SHOT).
            MoveEffect::StatStage { stat: StatKind::Speed, .. } => {
                if !faster {
                    -3
                } else if self.rng.next(256) >= 70 {
                    2
                } else {
                    0
                }
            }
            // AI_CV_SpAtkDown (:1198-1222). Note the vanilla bug: the first
            // test reads the TARGET's Attack stage, not its Sp.Atk (:1199).
            MoveEffect::StatStage { stat: StatKind::SpAtk, .. } => {
                let mut s = 0;
                if self.ai_foe_stage(StatKind::Attack) != 6 {
                    s -= 1;
                    if hp <= 90 {
                        s -= 1;
                        if self.ai_foe_stage(StatKind::SpAtk) <= 3 && self.rng.next(256) >= 50 {
                            s -= 2;
                        }
                    }
                }
                if foe_hp <= 70 {
                    s -= 2;
                    if !self.player_is_special_type(pokedex) && self.rng.next(256) >= 50 {
                        s -= 2;
                    }
                }
                s
            }
            // AI_CV_SpDefDown (:1235-1248).
            MoveEffect::StatStage { stat: StatKind::SpDef, .. } => {
                let mut s = 0;
                if hp < 70 || self.ai_foe_stage(StatKind::SpDef) <= 3 {
                    if self.rng.next(256) >= 50 {
                        s -= 2;
                    }
                }
                if foe_hp <= 70 {
                    s -= 2;
                }
                s
            }
            // AI_CV_AccuracyDown (:1250-1294) — SMOKESCREEN, SAND_ATTACK.
            MoveEffect::StatStage { stat: StatKind::Accuracy, .. } => {
                let mut s = 0;
                // AI_CV_AccuracyDown2 (:1254-1256) only runs when the user is
                // below 70% HP or the target is at or below 70% (the
                // "target above 70%" arm jumps straight to AccuracyDown3
                // without even drawing).
                if (hp < 70 || foe_hp <= 70) && self.rng.next(256) >= 100 {
                    s -= 1;
                }
                if !(self.ai_stage(StatKind::Accuracy) > 4 || self.rng.next(256) < 80) {
                    s -= 2;
                }
                // AI_CV_AccuracyDown4-7 (:1263-1281): the +nudges only fire
                // while the target carries the matching condition.
                if self.player_toxic_turns > 0 && self.rng.next(256) >= 70 {
                    s += 2;
                }
                if self.player_seeded && self.rng.next(256) >= 70 {
                    s += 2;
                }
                if self.enemy_ingrain && self.rng.next(256) >= 128 {
                    s += 1;
                }
                if self.player_cursed && self.rng.next(256) >= 70 {
                    s += 2;
                }
                if hp > 70 {
                    return s;
                }
                if self.ai_foe_stage(StatKind::Accuracy) == 6 {
                    return s;
                }
                if hp < 40 || foe_hp < 40 {
                    return s - 2;
                }
                if self.rng.next(256) < 70 {
                    s
                } else {
                    s - 2
                }
            }
            // AI_CV_EvasionDown (:1296-1309) — SWEET_SCENT.
            MoveEffect::StatStage { stat: StatKind::Evasion, .. } => {
                let mut s = 0;
                if hp < 70 || self.ai_foe_stage(StatKind::Evasion) <= 3 {
                    if self.rng.next(256) >= 50 {
                        s -= 2;
                    }
                }
                if foe_hp <= 70 {
                    s -= 2;
                }
                s
            }
            // AI_CV_Poison (:1612-1620) — POISON_POWDER / POISON_GAS /
            // SLUDGE-class riders stay off this arm (EFFECT_POISON only).
            MoveEffect::InflictStatus(StatusCondition::Poison)
                if mv.effect == "EFFECT_POISON" =>
            {
                if hp < 50 || foe_hp <= 50 { -1 } else { 0 }
            }
            // AI_CV_Toxic (:1428-1448): TOXIC and LEECH_SEED both land here
            // (:679, :711).
            MoveEffect::LeechSeed | MoveEffect::InflictStatus(StatusCondition::Poison) => {
                let mut s = 0;
                if self.enemy_has_attacking_moves(pokedex) {
                    let to2 = hp > 50 || self.rng.next(256) < 50;
                    if !to2 {
                        s -= 3;
                    }
                    if foe_hp > 50 || self.rng.next(256) < 50 {
                        // AI_CV_Toxic3
                    } else {
                        s -= 3;
                    }
                }
                s + self.ai_cv_toxic_tail(pokedex)
            }
            // AI_CV_Paralyze (:1622-1633).
            MoveEffect::InflictStatus(StatusCondition::Paralysis) => {
                if faster {
                    if self.rng.next(256) < 20 {
                        0
                    } else {
                        3
                    }
                } else if hp > 70 {
                    0
                } else {
                    -1
                }
            }
            // AI_CV_Confuse (:1557-1569), shared with AI_CV_Flatter
            // (:1553-1555).
            MoveEffect::InflictStatus(StatusCondition::Confusion(_)) | MoveEffect::Swagger => {
                let mut s =
                    if mv.effect == "EFFECT_FLATTER" && self.rng.next(256) >= 128 { 1 } else { 0 };
                if foe_hp > 70 {
                    return s;
                }
                if self.rng.next(256) < 128 {
                    // AI_CV_Confuse2 (:1562-1566).
                    if foe_hp > 50 {
                        return s;
                    }
                    s -= 1;
                    if foe_hp > 30 {
                        return s;
                    }
                    return s - 1;
                }
                s -= 1;
                if foe_hp > 50 {
                    return s;
                }
                s -= 1;
                if foe_hp > 30 {
                    return s;
                }
                s - 1
            }
            // AI_CV_HealWeather (:1385-1393) → AI_CV_Heal (:1395-1426).
            MoveEffect::WeatherHeal => {
                if matches!(self.weather, 1 | 3 | 4) {
                    -2
                } else {
                    self.ai_cv_heal(pokedex)
                }
            }
            // AI_CV_Heal (:1395-1426) — RECOVER, SOFTBOILED, SWALLOW.
            MoveEffect::HealHalf | MoveEffect::Swallow => self.ai_cv_heal(pokedex),
            // AI_CV_Rest (:1476-1510).
            MoveEffect::Rest => {
                if !faster {
                    if hp == 100 {
                        -8
                    } else if hp < 40 {
                        self.ai_cv_rest6(pokedex)
                    } else if hp > 50 {
                        -3
                    } else if self.rng.next(256) < 70 {
                        self.ai_cv_rest6(pokedex)
                    } else {
                        -3
                    }
                } else if hp < 60 {
                    self.ai_cv_rest6(pokedex)
                } else if hp > 70 {
                    -3
                } else if self.rng.next(256) < 50 {
                    self.ai_cv_rest6(pokedex)
                } else {
                    -3
                }
            }
            // AI_CV_LightScreen (:1451-1463).
            MoveEffect::Screen { special: true } => {
                if hp < 50 || self.player_is_special_type(pokedex) {
                    -2
                } else if self.rng.next(256) < 50 {
                    -2
                } else {
                    0
                }
            }
            // AI_CV_Reflect (:1586-1598).
            MoveEffect::Screen { special: false } => {
                if hp < 50 || self.player_is_physical_type(pokedex) {
                    -2
                } else if self.rng.next(256) < 50 {
                    -2
                } else {
                    0
                }
            }
            // AI_CV_OneHitKO (:1511-1512) is an empty script: no nudge.
            MoveEffect::Ohko => 0,
            // AI_CV_SuperFang (:1514-1519).
            MoveEffect::HalfTargetHp => {
                if foe_hp > 50 {
                    0
                } else {
                    -1
                }
            }
            // AI_CV_Trap (:1521-1533) — WRAP/BIND and MEAN_LOOK.
            MoveEffect::TrapHit { .. } | MoveEffect::MeanLook => {
                let trapped = self.player_toxic_turns > 0
                    || self.player_cursed
                    || self.player_perish > 0
                    || self.player_love > 0;
                if trapped && self.rng.next(256) >= 128 {
                    1
                } else {
                    0
                }
            }
            // AI_CV_Snore (:1894-1896).
            MoveEffect::FlinchHit { .. } if mv.effect == "EFFECT_SNORE" => 2,
            // AI_CV_HighCrit (:1535-1547): HIGH_CRITICAL / BLAZE_KICK /
            // POISON_TAIL (the dispatch sends SKY_ATTACK to the charge-up
            // arm instead, :707).
            MoveEffect::Hit | MoveEffect::FlinchHit { .. }
                if matches!(
                    mv.effect.as_str(),
                    "EFFECT_HIGH_CRITICAL" | "EFFECT_BLAZE_KICK" | "EFFECT_POISON_TAIL"
                ) =>
            {
                if matches!(eff, 5 | 2) {
                    0
                } else if matches!(eff, 20 | 40) {
                    if self.rng.next(256) >= 128 {
                        1
                    } else {
                        0
                    }
                } else if self.rng.next(256) >= 128 {
                    0
                } else if self.rng.next(256) >= 128 {
                    1
                } else {
                    0
                }
            }
            // AI_CV_HealBell (:1956-1962).
            MoveEffect::HealBell => {
                let party_status = self.party.iter().skip(1).any(|m| m.status.is_some());
                if !matches!(self.player_status, StatusCondition::None) || party_status {
                    0
                } else {
                    -5
                }
            }
            // AI_CV_Disable (:1710-1723).
            MoveEffect::Disable => {
                if faster {
                    0
                } else if self.player_last_move_power(pokedex) > 0 {
                    1
                } else if self.rng.next(256) < 100 {
                    0
                } else {
                    -1
                }
            }
            // AI_CV_Recharge (:1694-1708).
            MoveEffect::Recharge => {
                if matches!(eff, 2 | 5) {
                    -1
                } else if !faster {
                    if hp < 60 {
                        -1
                    } else {
                        0
                    }
                } else if hp > 40 {
                    -1
                } else {
                    0
                }
            }
            // AI_CV_PainSplit (:1876-1892).
            MoveEffect::PainSplit => {
                if foe_hp < 80 {
                    -1
                } else if !faster {
                    if hp > 40 {
                        -1
                    } else {
                        1
                    }
                } else if hp > 60 {
                    -1
                } else {
                    1
                }
            }
            // AI_CV_Substitute (:1648-1692).
            MoveEffect::Substitute => {
                if hp > 90 {
                    self.ai_cv_sub4(pokedex, 0)
                } else if hp > 70 {
                    self.ai_cv_sub3(pokedex, 0)
                } else if hp > 50 {
                    self.ai_cv_sub2(pokedex, 0)
                } else if self.rng.next(256) < 100 {
                    self.ai_cv_sub2(pokedex, 0)
                } else {
                    self.ai_cv_sub2(pokedex, -1)
                }
            }
            _ => 0,
        }
    }

    /// AI_CV_DefenseUp4 (:942-950).
    pub(super) fn ai_defense_up4(&mut self, pokedex: &Pokedex, s: i32) -> i32 {
        let power = self.player_last_move_power(pokedex);
        let physical = power > 0
            && self.player_last_move_data(pokedex).is_some_and(|m| is_physical(m));
        if !physical && self.rng.next(256) >= 60 {
            s
        } else {
            s - 2
        }
    }

    /// AI_CV_SpDefUp4 (:1022-1030).
    pub(super) fn ai_spdef_up4(&mut self, pokedex: &Pokedex, s: i32) -> i32 {
        let power = self.player_last_move_power(pokedex);
        let special = power > 0
            && self.player_last_move_data(pokedex).is_some_and(|m| !is_physical(m));
        if !special && self.rng.next(256) >= 60 {
            s
        } else {
            s - 2
        }
    }

    /// AI_CV_Toxic3/4 (:1439-1446): +2 (60%) when the user also carries a
    /// Sp.Def-up move or PROTECT.
    pub(super) fn ai_cv_toxic_tail(&mut self, pokedex: &Pokedex) -> i32 {
        let setup = self.enemy_has_effect(pokedex, "EFFECT_SPECIAL_DEFENSE_UP")
            || self.enemy_has_effect(pokedex, "EFFECT_PROTECT");
        if setup && self.rng.next(256) >= 60 {
            2
        } else {
            0
        }
    }

    /// `if_user_faster` (the `if_would_go_first 0` macro).
    pub(super) fn ai_user_faster(&self) -> bool {
        !self.ai_target_faster()
    }

    /// AI_CV_Protect (data/battle_ai_scripts.s:2014-2060): the consecutive
    /// protect counter first, then the "the foe is in trouble / I am in
    /// trouble" reads; the +2 is followed by the counter's own -1s.
    pub(super) fn ai_cv_protect(&mut self, pokedex: &Pokedex) -> i32 {
        // :2015-2016 → AI_CV_Protect_ScoreDown2.
        if self.enemy_protect_uses > 1 {
            return -2;
        }
        let lock_on = self
            .player_last_move_data(pokedex)
            .is_some_and(|m| m.effect == "EFFECT_LOCK_ON");
        // :2017-2024 → AI_CV_Protect3: LOCK_ON pierces the shield, so a foe
        // that is about to fire one keeps the -2.
        let mine_bad = self.enemy_toxic_turns > 0
            || self.enemy_cursed
            || self.enemy_perish > 0
            || self.enemy_love > 0
            || self.enemy_seeded
            || self.enemy_yawn > 0
            || self.player_used_effect(pokedex, "EFFECT_RESTORE_HP")
            || self.player_used_effect(pokedex, "EFFECT_DEFENSE_CURL");
        if mine_bad {
            return if lock_on { -2 } else { 0 };
        }
        // :2025-2037 → AI_CV_Protect_ScoreUp2.
        let foe_bad = self.player_toxic_turns > 0
            || self.player_cursed
            || self.player_perish > 0
            || self.player_love > 0
            || self.player_seeded
            || self.player_yawn > 0
            || !lock_on;
        let mut s = if foe_bad { 2 } else { 0 };
        // :2043-2049 AI_CV_Protect4: every use after the first is punished.
        if self.enemy_protect_uses == 0 {
            return s;
        }
        s -= 1;
        if self.rng.next(256) < 128 {
            return s;
        }
        s - 1
    }

    /// AI_CV_Counter (:1725-1779) / AI_CV_MirrorCoat (:2243-2297): one script
    /// shape over the physical / special type lists.
    pub(super) fn ai_cv_reflect_attack(&mut self, pokedex: &Pokedex, special: bool) -> i32 {
        // :1726-1728 / :2244-2246 — a helpless target cannot be hit back.
        if matches!(self.player_status, StatusCondition::Sleep(_))
            || self.player_love > 0
            || (self.player_confusion > 0)
        {
            return -1;
        }
        let mut s = 0;
        // :1729-1732 / :2247-2250.
        if !(self.ai_hp_pct(false) > 30 || self.rng.next(256) < 10) {
            s -= 1;
        }
        // :1733-1736 / :2251-2254.
        if !(self.ai_hp_pct(false) > 50 || self.rng.next(256) < 100) {
            s -= 1;
        }
        let power = self.player_last_move_power(pokedex);
        let not_taunted = self.player_taunted == 0;
        if power == 0 {
            // :1755-1776 AI_CV_Counter5/6: no damaging last move — read the
            // target's own typing instead.
            if !(not_taunted || self.rng.next(256) >= 100) {
                s += 1;
            }
            let typed = self
                .player
                .type_ids
                .iter()
                .any(|t| pokedex.type_name(*t).is_some_and(|n| is_physical_type(n) != special));
            if typed || self.rng.next(256) < 50 {
                return s;
            }
            return s - 1;
        }
        // :1738-1753 AI_CV_Counter3/4.
        if !(not_taunted || self.rng.next(256) >= 100) {
            s += 1;
        }
        let matching = self
            .player_last_move_data(pokedex)
            .is_some_and(|m| is_physical(m) != special);
        if !matching {
            return s - 1;
        }
        if self.rng.next(256) < 100 {
            return s;
        }
        s + 1
    }

    /// AI_CV_Snatch (:2668-2699).
    pub(super) fn ai_cv_snatch(&mut self, pokedex: &Pokedex) -> i32 {
        if self.battle_turn <= 1 {
            return self.ai_cv_snatch3(); // :2669-2670
        }
        if self.rng.next(256) < 30 {
            return 0;
        }
        if self.ai_target_faster() {
            // :2678-2682 AI_CV_Snatch2: a healthy foe is not worth snatching
            // from unless it can heal itself.
            if self.ai_hp_pct(true) > 25 {
                return self.ai_cv_snatch5();
            }
            if self.player_used_effect(pokedex, "EFFECT_RESTORE_HP")
                || self.player_used_effect(pokedex, "EFFECT_DEFENSE_CURL")
            {
                return self.ai_cv_snatch3();
            }
            return self.ai_cv_snatch4();
        }
        // :2672-2676.
        let to5 = self.ai_hp_pct(false) != 100
            || self.ai_hp_pct(true) < 70
            || self.rng.next(256) >= 60;
        if to5 {
            self.ai_cv_snatch5()
        } else {
            0
        }
    }

    /// :2684-2687 — 58% → 0, else +2.
    pub(super) fn ai_cv_snatch3(&mut self) -> i32 {
        if self.rng.next(256) < 150 {
            0
        } else {
            2
        }
    }

    /// :2689-2692 — 89% → Snatch5, else +1.
    pub(super) fn ai_cv_snatch4(&mut self) -> i32 {
        if self.rng.next(256) < 230 {
            self.ai_cv_snatch5()
        } else {
            1
        }
    }

    /// :2694-2696 — 11% → 0, else -2.
    pub(super) fn ai_cv_snatch5(&mut self) -> i32 {
        if self.rng.next(256) < 30 {
            0
        } else {
            -2
        }
    }

    /// AI_CV_Heal (:1395-1426) over AI_CV_Heal5/6.
    pub(super) fn ai_cv_heal(&mut self, pokedex: &Pokedex) -> i32 {
        let hp = self.ai_hp_pct(false);
        if hp == 100 {
            return -3; // AI_CV_Heal3
        }
        if !self.ai_target_faster() {
            return -8;
        }
        if hp >= 70 && self.rng.next(256) >= 30 {
            return -3; // AI_CV_Heal4
        }
        // AI_CV_Heal5 (:1417-1423).
        let snatch = self.player_used_effect(pokedex, "EFFECT_SNATCH");
        if snatch && self.rng.next(256) < 100 {
            return 0;
        }
        if self.rng.next(256) < 20 {
            0
        } else {
            2
        }
    }

    /// AI_CV_Rest6/7 (:1500-1506).
    pub(super) fn ai_cv_rest6(&mut self, pokedex: &Pokedex) -> i32 {
        let snatch = self.player_used_effect(pokedex, "EFFECT_SNATCH");
        if snatch && self.rng.next(256) < 50 {
            return 0;
        }
        if self.rng.next(256) < 10 {
            0
        } else {
            3
        }
    }

    /// AI_CV_Substitute2 (:1655-1657).
    pub(super) fn ai_cv_sub2(&mut self, pokedex: &Pokedex, s: i32) -> i32 {
        if self.rng.next(256) < 100 {
            self.ai_cv_sub3(pokedex, s)
        } else {
            self.ai_cv_sub3(pokedex, s - 1)
        }
    }

    /// AI_CV_Substitute3 (:1659-1661).
    pub(super) fn ai_cv_sub3(&mut self, pokedex: &Pokedex, s: i32) -> i32 {
        if self.rng.next(256) < 100 {
            self.ai_cv_sub4(pokedex, s)
        } else {
            self.ai_cv_sub4(pokedex, s - 1)
        }
    }

    /// AI_CV_Substitute4-8 (:1663-1689): the doll is worth +1 (at 61%) when
    /// the target's last move was a status the target does not carry yet.
    pub(super) fn ai_cv_sub4(&mut self, pokedex: &Pokedex, s: i32) -> i32 {
        if self.ai_target_faster() {
            return s;
        }
        let Some(last) = self.player_last_move_data(pokedex).map(|m| m.effect.clone()) else {
            return s;
        };
        let s = match last.as_str() {
            "EFFECT_SLEEP" | "EFFECT_TOXIC" | "EFFECT_POISON" | "EFFECT_PARALYZE"
            | "EFFECT_WILL_O_WISP" => {
                if !matches!(self.player_status, StatusCondition::None) {
                    return s;
                }
                s
            }
            "EFFECT_CONFUSE" => {
                if self.player_confusion > 0 {
                    return s;
                }
                s
            }
            "EFFECT_LEECH_SEED" => {
                if self.player_seeded {
                    return s;
                }
                s
            }
            _ => return s,
        };
        if self.rng.next(256) < 100 {
            s
        } else {
            s + 1
        }
    }
}
