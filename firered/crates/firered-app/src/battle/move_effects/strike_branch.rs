//! Single-battle status-effect branches and dynamic/base damage calculation.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_strike_branch(
    b: &mut Battle,
    pokedex: &Pokedex,
    chart: &TypeChart,
    steps: &mut Vec<Step>,
    attacker_is_player: bool,
    mv_name: &String,
    mv: &mut firered_data::MoveData,
    mv_use: &firered_data::MoveData,
    mv_dmg_class: &firered_data::MoveData,
    mv_phys: bool,
    rebound: bool,
    followup: bool,
    live_series: bool,
    rampage_continuing: bool,
    bide_damage: u16,
    exploding: bool,
    defender_protected: bool,
    semi_miss: bool,
    invuln_mult: u32,
    acc_pct: u32,
    locked: bool,
    stage: u8,
    dyn_power: &mut Option<DynPower>,
    riders: &mut Vec<Step>,
    pending_flinch: &mut Option<bool>,
    pending_confusion: &mut bool,
    target_faint_announced: &mut bool,
    flinch_focus_band: &mut Option<bool>,
    ohko_results: &mut Vec<Step>,
    ohko_sound: &mut Option<u16>,
    series: &mut Option<&mut HitSeries>,
    context: &mut native_action::ActionContext,
) -> Option<(u16, u16, bool, bool)> {
    let pre_rolled = context.pre_rolled.take();
    let res = match move_effect(&mv) {
        MoveEffect::StatStage { stat, stages: delta } => {
            if mv.effect == "EFFECT_MINIMIZE" && b.current_move_obeyed {
                if attacker_is_player { b.player_minimized = true; } else { b.enemy_minimized = true; }
            }
            if mv.effect == "EFFECT_DEFENSE_CURL" {
                if attacker_is_player { b.player_defense_curl = true; }
                else { b.enemy_defense_curl = true; }
            }
            // `BattleScript_EffectStatDown` (:536-538): the substitute
            // guard sits ahead of the accuracy roll, so a doll on the
            // target eats the drop with "But it failed!" — and no roll
            // is spent.
            let target_sub = if attacker_is_player { b.enemy_sub > 0 } else { b.player_sub > 0 };
            if delta < 0 && target_sub {
                steps.extend(context.attack_string(b));
                b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
                return None;
            }
            // Native self boosts do not execute accuracycheck.
            let hit = mv.target_user
                || pre_rolled.as_ref().and_then(|r| r.accuracy_hit).unwrap_or_else(|| b.native_accuracy_hits(attacker_is_player, acc_pct));
            if hit {
                let is_player_target = if mv.target_user {attacker_is_player} else {!attacker_is_player};
                // MIST: a stat drop on the shielded side is blocked.
                let mist_blocked = delta < 0
                    && if is_player_target { b.player_mist > 0 } else { b.enemy_mist > 0 };
                let ability_guard = stat_drop_guard(
                    if is_player_target { &b.player } else { &b.enemy },
                    stat,
                    delta,
                );
                if let Some(text) = ability_guard {
                    riders.push(Step::ShowText(text));
                } else if !mist_blocked {
                    let (target_stages, _) =
                        if is_player_target { (&mut b.player_stages, true) } else { (&mut b.enemy_stages, false) };
                    let changed = target_stages.modify(stat, delta);
                    if !changed { b.native_single_move_flag(1); }
                    let stat_name = stat_label(stat);
                    let text = if changed {
                        if delta < 0 { format!("{} fell!", stat_name) } else { format!("{} rose!", stat_name) }
                    } else {
                        format!("{} won't go {}!", stat_name, if delta < 0 { "lower" } else { "higher" })
                    };
                    riders.push(Step::StatChange { is_player_target, text });
                } else {
                    riders.push(Step::ShowText("The mist protected it!".into()));
                }
            } else {
                b.native_single_move_flag(1);
                b.native_single_clear_incoming(context.target);
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
                    dyn_power: None,
                });
            }
            (0, 10, false, false)
        }
        MoveEffect::MultiDrop { a: da, b: db } => {
            // TICKLE: target Attack & Defense -1 (fails at both min).
            let hit = b.native_accuracy_hits(attacker_is_player, acc_pct);
            if hit {
                let guard = stat_drop_guard(
                    if attacker_is_player { &b.enemy } else { &b.player },
                    da,
                    -1,
                );
                let blocked = guard.is_some();
                let (target_stages, is_player_target) =
                    if attacker_is_player { (&mut b.enemy_stages, false) } else { (&mut b.player_stages, true) };
                let r1 = !blocked && target_stages.modify(da, -1);
                let r2 = !blocked && target_stages.modify(db, -1);
                if let Some(text) = guard {
                    riders.push(Step::ShowText(text));
                } else if r1 || r2 {
                    riders.push(Step::StatChange {
                        is_player_target,
                        text: format!("{} and {} fell!", stat_label(da), stat_label(db)),
                    });
                } else {
                    b.native_single_move_flag(1);
                    riders.push(Step::ShowText("But it failed!".into()));
                }
            } else {
                b.native_single_move_flag(1);
                b.native_single_clear_incoming(context.target);
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
                    dyn_power: None,
                });
            }
            (0, 10, false, false)
        }
        MoveEffect::MultiBoost { a: sa, b: sb } => {
            // Two-stat self boost (BULK_UP family); fails when
            // both stats are already maxed (CantRaiseMultipleStats).
            // Self-targeting boosts skip accuracycheck in BPRE.
            let hit = mv.target_user || b.native_accuracy_hits(attacker_is_player, acc_pct);
            if hit {
                let (stages_self, is_player_self) = if attacker_is_player {
                    (&mut b.player_stages, true)
                } else {
                    (&mut b.enemy_stages, false)
                };
                let r1 = stages_self.modify(sa, 1);
                let r2 = stages_self.modify(sb, 1);
                if r1 || r2 {
                    riders.push(Step::StatChange {
                        is_player_target: is_player_self,
                        text: format!("{} and {} rose!", stat_label(sa), stat_label(sb)),
                    });
                } else {
                    b.native_single_move_flag(1);
                    riders.push(Step::ShowText("But it failed!".into()));
                }
            } else {
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
                    dyn_power: None,
                });
            }
            (0, 10, false, false)
        }
        MoveEffect::FocusEnergy => {
            // Self-targeting Focus Energy skips accuracycheck in BPRE.
            let hit = mv.target_user || b.native_accuracy_hits(attacker_is_player, acc_pct);
            let (focus, is_player_target) = if attacker_is_player {
                (&mut b.player_focus, true)
            } else {
                (&mut b.enemy_focus, false)
            };
            if hit && !*focus {
                *focus = true;
                riders.push(Step::ShowText("is getting pumped!".into()));
            } else if hit {
                b.native_single_move_flag(1);
                riders.push(Step::StatChange {
                    is_player_target,
                    text: "is already pumped!".into(),
                });
            } else {
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
                    dyn_power: None,
                });
            }
            (0, 10, false, false)
        }
        MoveEffect::InflictStatus(StatusCondition::Confusion(_)) => {
            let target_player = !attacker_is_player;
            let (own_tempo, subbed, already, safeguard) = if target_player {
                (b.player.ability.as_deref() == Some("OWN_TEMPO"), b.player_sub > 0,
                    b.player_confusion > 0, b.player_safeguard > 0)
            } else {
                (b.enemy.ability.as_deref() == Some("OWN_TEMPO"), b.enemy_sub > 0,
                    b.enemy_confusion > 0, b.enemy_safeguard > 0)
            };
            // EffectConfuse checks ability, substitute and existing
            // confusion before accuracy; Safeguard comes after it.
            if own_tempo || subbed || already {
                if subbed {b.native_single_move_flag(0x20);}
                steps.extend(context.attack_string(b));
                steps.push(Step::ShowText(if own_tempo { "It's immune through OWN TEMPO!" }
                    else if subbed { "The substitute took the status!" }
                    else { "It's already confused!" }.into()));
                return None;
            }
            let hit = b.native_accuracy_hits(attacker_is_player, acc_pct);
            if !hit || safeguard {
                if !hit {
                    b.native_single_move_flag(0x21);
                    b.native_single_clear_incoming(context.target);
                } else {
                    b.native_single_move_skip(true);
                }
                steps.extend(context.attack_string(b));
                steps.push(Step::ShowText(if !hit { "But it failed!" }
                    else { "The safeguard protected it!" }.into()));
                return None;
            }
            if let Some(turns) = b.try_confuse(target_player) {
                riders.push(Step::StatusInflict { is_player_target: target_player,
                    status: StatusCondition::Confusion(turns) });
            }
            (0, 10, false, false)
        }
        MoveEffect::InflictStatus(status) => {
            let hit = b.native_accuracy_hits(attacker_is_player, acc_pct);
            if !hit { b.native_single_move_flag(0x21); b.native_single_clear_incoming(context.target); }
            let target_player = !attacker_is_player;
            let (old_status, sub, safeguard) = if target_player {
                (b.player_status, b.player_sub, b.player_safeguard)
            } else { (b.enemy_status, b.enemy_sub, b.enemy_safeguard) };
            if sub > 0 || (!old_status.is_none() && std::mem::discriminant(&old_status) != std::mem::discriminant(&status)) {
                b.native_single_move_flag(0x20);
            } else if hit && safeguard > 0 && old_status.is_none() {
                b.native_single_move_skip(true);
            }
            let (target_status, is_player_target) =
                if attacker_is_player { (&mut b.enemy_status, false) } else { (&mut b.player_status, true) };
            // OWN_TEMPO never gets confused; other abilities block
            // their status outright.
            let ability = if is_player_target {
                b.player.ability.as_deref()
            } else {
                b.enemy.ability.as_deref()
            };
            let type_ids =
                if is_player_target { &b.player.type_ids } else { &b.enemy.type_ids };
            let immune =
                firered_data::status_immune(pokedex, ability, type_ids, status)
                    // SAFEGUARD blocks all status infliction.
                    || (if is_player_target { b.player_safeguard > 0 } else { b.enemy_safeguard > 0 });
            let subbed = if is_player_target {
                b.player_sub > 0
            } else {
                b.enemy_sub > 0
            };
            if hit && target_status.is_none() && !immune && !subbed {
                let s = match status {
                    StatusCondition::Sleep(_) => {
                        StatusCondition::Sleep(roll_sleep_duration(b.rng.next(4)))
                    }
                    other => other,
                };
                // TOXIC also arms the escalating badly-poison counter.
                if mv.effect == "EFFECT_TOXIC" {
                    if attacker_is_player {
                        b.enemy_toxic_turns = 1;
                    } else {
                        b.player_toxic_turns = 1;
                    }
                }
                *target_status = s;
                riders.push(Step::StatusInflict { is_player_target, status: s });
                b.record_single_status_effect(s, mv.effect == "EFFECT_TOXIC");
            } else {
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: !hit || immune,
                    dyn_power: None,
                });
                if immune {
                    riders.push(Step::ShowText("It's immune through OWN TEMPO!".into()));
                } else if subbed {
                    riders.push(Step::ShowText("The substitute took the status!".into()));
                }
            }
            (0, 10, false, false)
        }
        MoveEffect::Swagger => {
            let target_player = !attacker_is_player;
            let subbed = if target_player { b.player_sub > 0 } else { b.enemy_sub > 0 };
            let hit = pre_rolled.as_ref().and_then(|r| r.accuracy_hit)
                .unwrap_or_else(|| b.native_accuracy_hits(attacker_is_player, acc_pct));
            if subbed || !hit {
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(),
                    damage: 0, eff_x10: 10, missed: true, dyn_power: None });
                return None;
            }
            let (stat, delta) = if mv.effect == "EFFECT_FLATTER" { (StatKind::SpAtk, 1) }
                else { (StatKind::Attack, 2) };
            let already = if target_player { b.player_confusion > 0 } else { b.enemy_confusion > 0 };
            let stages = if target_player { &mut b.player_stages } else { &mut b.enemy_stages };
            if already && stage_of(stages, stat) == 6 {
                steps.extend(context.attack_string(b));
                b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
                return None;
            }
            if stages.modify(stat, delta) {
                riders.push(Step::StatChange { is_player_target: target_player,
                    text: format!("{} rose{}!", stat_label(stat), if delta == 2 { " sharply" } else { "" }) });
            }
            let safeguard = if target_player { b.player_safeguard > 0 } else { b.enemy_safeguard > 0 };
            let own_tempo = if target_player { b.player.ability.as_deref() } else { b.enemy.ability.as_deref() } == Some("OWN_TEMPO");
            if own_tempo {
                riders.push(Step::ShowText("It's immune through OWN TEMPO!".into()));
            } else if safeguard {
                riders.push(Step::ShowText("The safeguard protected it!".into()));
            } else if b.live_strike_execution {
                // SetMoveEffect(CONFUSION) rolls turns after attackanimation in BPRE.
                riders.push(Step::ApplySingleConfusion { player: target_player });
            } else if let Some(turns) = b.try_confuse(target_player) {
                riders.push(Step::StatusInflict { is_player_target: target_player,
                    status: StatusCondition::Confusion(turns) });
            }
            (0, 10, false, false)
        }
        MoveEffect::Foresight => {
            // `BattleScript_EffectForesight` (:1551-1561): accuracy,
            // then `Cmd_setforesight` marks the *target* — the mark
            // rides on whoever was identified.
            let hit = b.native_accuracy_hits(attacker_is_player, acc_pct);
            if !hit {b.native_single_move_flag(1); b.native_single_clear_incoming(context.target);}
            if hit {
                if attacker_is_player {
                    b.enemy_foresight = true;
                } else {
                    b.player_foresight = true;
                }
                riders.push(Step::ShowText("The target lost its evasiveness!".into()));
            }
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: !hit,
                dyn_power: None,
            });
            (0, 10, false, false)
        }
        MoveEffect::FutureSight => {
            // `Cmd_trysetfutureattack` (battle_script_commands.c:
            // 8544-8574). A shot already pending on the target jumps
            // to `BattleScript_ButItFailed` — and that jump sits
            // *before* `BattleScript_EffectFutureSight`'s
            // `attackanimation` (:1881-1882), so the attack string and
            // the failure text are the whole beat.
            if b.has_future_attack(attacker_is_player) {
                steps.extend(context.attack_string(b));
                b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
                return None;
            }
            // The damage is *stored*, not fixed: `CalculateBaseDamage`
            // runs at the use (with the levels, stats, stages, burn and
            // GUTS of that moment) and the landing only spreads it —
            // `BattleScript_MonTookFutureAttack` runs no `typecalc`, so
            // neither STAB nor the type matchup is part of the stored
            // number. Helping Hand ×1.5 comes on top of it (:8562).
            let (atk_mon, def_mon) = if attacker_is_player {
                (&b.player, &b.enemy)
            } else {
                (&b.enemy, &b.player)
            };
            let (a_stages, a_status, d_stages, d_status) = if attacker_is_player {
                (b.player_stages, b.player_status, b.enemy_stages, b.enemy_status)
            } else {
                (b.enemy_stages, b.enemy_status, b.player_stages, b.player_status)
            };
            // CalculateBaseDamage's own screen arm reads the *target*
            // side's SIDE_STATUS_* (`gSideStatuses[GET_BATTLER_SIDE(
            // gBattlerTarget)]`, battle_script_commands.c:8556) — and
            // `Cmd_trysetfutureattack` passes typeOverride 0 there, so
            // this one screen pick stays on the move table's type.
            let screen_half = if is_physical(&mv) {
                if attacker_is_player { b.enemy_reflect > 0 } else { b.player_reflect > 0 }
            } else if attacker_is_player {
                b.enemy_light_screen > 0
            } else {
                b.player_light_screen > 0
            };
            let dmg = future_attack_damage(
                b.damage_modifiers(attacker_is_player),
                atk_mon,
                &a_stages,
                a_status,
                def_mon,
                &d_stages,
                d_status,
                &mv,
                // The singles engine has no partner to aid the user;
                // `gProtectStructs[].helpingHand` is the doubles field.
                false,
                screen_half,
                b.eff_weather(),
            );
            b.store_future_attack(FutureShot {
                attacker_is_player,
                turns: 3,
                damage: dmg,
                move_name: mv_name.clone(),
            });
            // gFutureMoveUsedStringIds selects the original use caption;
            // the delayed landing has its own separate message table.
            let actor = if attacker_is_player {
                b.player.display_name().to_string()
            } else { b.foe_name() };
            let (first, second) = if mv_name == "FUTURE_SIGHT" {
                (format!("{actor} foresaw"), "an attack!".to_string())
            } else {
                (format!("{actor} chose"), format!("{} as its destiny!", move_label(&mv_name)))
            };
            riders.push(Step::ShowTextPage(first, second));
            (0, 10, false, false)
        }
        MoveEffect::MirrorCoat | MoveEffect::Counter => {
            // Both scripts calculate from the current turn's last body
            // hit, then accuracycheck, typecalc2 and adjustsetdamage.
            // Use the shared HP/substitute/faint pipeline below.
            let taken = match (attacker_is_player, move_effect(&mv)) {
                (true, MoveEffect::Counter) => b.player_took_phys,
                (false, MoveEffect::Counter) => b.enemy_took_phys,
                (true, _) => b.player_took_special,
                (false, _) => b.enemy_took_special,
            };
            if !b.native_accuracy_hits(attacker_is_player, acc_pct) {
                (0, 10, true, false)
            } else {
                let mut target = if attacker_is_player { b.enemy.clone() } else { b.player.clone() };
                let foresight = if attacker_is_player { b.enemy_foresight } else { b.player_foresight };
                if foresight && mv.move_type == "TYPE_FIGHTING" {
                    target.type_ids.retain(|t| Some(*t) != pokedex.type_id("TYPE_GHOST"));
                }
                let eff = chart.effectiveness(pokedex, mv.type_id, &target);
                if eff == 0 { (0, 0, false, false) }
                else if firered_data::wonder_guard_blocks(pokedex, chart, &mv, &target) {
                    let name = if attacker_is_player { b.foe_name() }
                        else { b.player.display_name().to_string() };
                    // Cmd_typecalc2 clears only LastLanded on this arm.
                    b.native_single_move_flag(1);
                    b.single_history.landed[context.target] = None;
                    emit_attack_step(context, steps, Step::Attack { attacker_is_player,
                        move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                        missed: false, dyn_power: None });
                    steps.push(Step::ShowTextPage(format!("{name} avoided"),
                        "damage with WONDER GUARD!".into()));
                    return None;
                } else {
                    // typecalc2 tests immunity and WONDER GUARD but does
                    // not scale damage or emit effectiveness messages.
                    (taken.saturating_mul(2), 10, false, false)
                }
            }
        }
        MoveEffect::Ohko => {
            // NO_ACC_CALC_CHECK_LOCK_ON already passed Protect/semi.
            // typecalc precedes tryKO; immune targets spend no band
            // or level-chance draw. Accuracy stages/items do not apply.
            let mut target = if attacker_is_player { b.enemy.clone() } else { b.player.clone() };
            let foresight = if attacker_is_player { b.enemy_foresight } else { b.player_foresight };
            if foresight && matches!(mv.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING") {
                target.type_ids.retain(|t| Some(*t) != pokedex.type_id("TYPE_GHOST"));
            }
            if chart.effectiveness(pokedex, mv.type_id, &target) == 0
                || (mv.move_type == "TYPE_GROUND" && target.ability.as_deref() == Some("LEVITATE")) {
                (0, 0, false, false)
            } else if firered_data::wonder_guard_blocks(pokedex, chart, &mv, &target) {
                let name = if attacker_is_player { b.foe_name() } else { b.player.display_name().to_string() };
                b.native_single_move_flag(1);
                b.native_single_clear_incoming(context.target);
                steps.extend(context.attack_string(b));
                steps.push(Step::ShowTextPage(format!("{name} avoided"), "damage with WONDER GUARD!".into()));
                return None;
            } else {
                let band_chance = u32::from(target.held_enigma_param().unwrap_or(10));
                let band = target.held_behavior() == Some("FOCUS_BAND") && b.rng.next(100) < band_chance;
                if abilities::blocks_ohko(target.ability.as_deref()) {
                    b.native_single_move_flag(1);
                    steps.extend(context.attack_string(b));
                    steps.push(Step::ShowText(format!("{} was protected by STURDY!", target.display_name())));
                    return None;
                }
                let level = i32::from(if attacker_is_player {b.player.level} else {b.enemy.level});
                let target_level = i32::from(target.level);
                let hit = if locked && level >= target_level { true } else {
                    let draw = b.rng.next(100) + 1;
                    (draw as i32) < i32::from(mv.accuracy) + level - target_level && level >= target_level
                };
                if !hit {
                    b.native_single_move_flag(1);
                    steps.extend(context.attack_string(b));
                    if level < target_level {
                        let defender = if attacker_is_player { b.foe_name() } else { b.player.display_name().to_string() };
                        steps.push(Step::ShowTextPage(format!("{defender} is"), "unaffected!".into()));
                    } else {
                        let actor = if attacker_is_player { b.player.display_name().to_string() } else { b.foe_name() };
                        steps.push(Step::ShowTextPage(format!("{actor}'s"), "attack missed!".into()));
                    }
                    return None;
                }
                let endured = if attacker_is_player {b.enemy_endure} else {b.player_endure};
                let defender = if attacker_is_player { b.foe_name() } else { b.player.display_name().to_string() };
                let mut super_effective=false;let mut not_effective=false;
                for ty in &target.type_ids {
                    let mut mono=target.clone();mono.type_ids=vec![*ty];
                    let eff=chart.effectiveness(pokedex,mv.type_id,&mono);
                    super_effective |= eff>10;not_effective |= eff<10;
                }
                *ohko_sound = Some(if super_effective {20} else if not_effective {5} else {10});
                ohko_results.push(if endured {Step::ShowTextPage(format!("{defender} ENDURED"), "the hit!".into())}
                    else if band {Step::ShowTextPage(format!("{defender} hung on"), "using its FOCUS BAND!".into())}
                    else {Step::ShowText("It's a one-hit KO!".into())});
                if endured || band {
                    if super_effective && !not_effective {ohko_results.push(Step::ShowText("It's super effective!".into()));}
                    else if not_effective && !super_effective {ohko_results.push(Step::ShowText("It's not very effective…".into()));}
                }
                (if endured || band {target.hp.saturating_sub(1)} else {target.hp}, 10, false, false)
            }
        }
        MoveEffect::Bide => {
            if !locked && !b.native_accuracy_hits(attacker_is_player, acc_pct) {
                (0, 10, true, false)
            } else {
                let mut target = if attacker_is_player { b.enemy.clone() } else { b.player.clone() };
                let foresight = if attacker_is_player { b.enemy_foresight } else { b.player_foresight };
                if foresight {
                    target.type_ids.retain(|t| Some(*t) != pokedex.type_id("TYPE_GHOST"));
                }
                // typecalc establishes immunity; its effectiveness
                // flags are then cleared before the fixed Bide damage.
                if chart.effectiveness(pokedex, mv.type_id, &target) == 0 {
                    (0, 0, false, false)
                } else if firered_data::wonder_guard_blocks(pokedex, chart, &mv, &target) {
                    let name = if attacker_is_player { b.foe_name() }
                        else { b.player.display_name().to_string() };
                    emit_attack_step(context, steps, Step::Attack { attacker_is_player,
                        move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                        missed: false, dyn_power: None });
                    steps.push(Step::ShowTextPage(format!("{name} avoided"),
                        "damage with WONDER GUARD!".into()));
                    return None;
                } else {
                    (bide_damage, 10, false, false)
                }
            }
        }
        MoveEffect::Substitute => {
            let payload=||SinglePreparedDamage {attacker_is_player,mv_name:mv_name.clone(),mv:mv.clone(),mv_use:mv_use.clone(),mv_dmg_class:mv_dmg_class.clone(),damage:0,eff_x10:10,missed:false,pending_confusion:false,pending_flinch:None,flinch_focus_band:None,ohko_results:Vec::new(),preview_hp:0,exploding:false,target_faint_announced:false,pursuit_switch:false,pre_faint_committed:false,data_committed:false,before_hp:0,before_sub:0,live_secondary:false};
            match b.set_single_substitute(attacker_is_player) {
                Ok((start,cost))=>{
                    let name=if attacker_is_player {b.player.display_name().to_string()}else{b.foe_name()};
                    if b.live_strike_execution {
                        steps.push(Step::ArmSubstituteCost {player:attacker_is_player,start,cost});
                        emit_attack_step(context, steps, Step::Attack {attacker_is_player,move_name:mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
                        steps.push(Step::ShowText(format!("{name} made\na SUBSTITUTE!")));
                        steps.push(Step::FinishSubstituteMove(Box::new(payload())));return None;
                    }
                    b.commit_single_substitute_cost(attacker_is_player,start,cost);
                    riders.push(Step::ShowText(format!("{name} made\na SUBSTITUTE!")));
                }
                Err(reason)=>{
                    let line=context.attack_string(b);
                    if b.live_strike_execution {
                        steps.push(Step::SubstituteRefusal {player:attacker_is_player,already:reason==SubstituteRefusal::Already});
                        steps.push(Step::FinishSubstituteMove(Box::new(payload())));
                    } else {
                        steps.extend(line);
                        let name=if attacker_is_player {b.player.display_name().to_string()}else{b.foe_name()};
                        steps.push(Step::ShowText(if reason==SubstituteRefusal::Already {format!("{name} already\nhas a SUBSTITUTE!")}else{"It was too weak to make\na SUBSTITUTE!".into()}));
                    }
                    return None;
                }
            }
            (0,10,false,false)
        }
        _ => {
            // `dynamicMoveType` (include/battle.h:463-471): the two
            // effects that retype a move at use time — HIDDEN_POWER's
            // IVs and WEATHER_BALL's weather — feed **every** type read
            // of the strike, not just the damage core: the immunity
            // tables (`CheckWonderGuardAndLevitate` :1354,
            // `Cmd_typecalc` :1285), the absorbing abilities and
            // COLOR_CHANGE (`AbilityBattleEffects`, battle_util.c:
            // 1897-1976), the fire-thaw (`Cmd_moveend` :4080) and
            // everything `CalculateBaseDamage` reads `type` for —
            // type-boost items, the physical/special split, THICK_FAT,
            // the sports, the pinch abilities, weather and FLASH_FIRE
            // (pokemon.c:2404-2632). `mv_use` (built above) is that
            // view; the move-table reads that survive are the ones the
            // ROM itself makes statically (CHARGE's ×2 at
            // `Cmd_damagecalc` :1217, and `Cmd_datahpupdate`'s
            // Counter/Mirror Coat bookkeeping — `mv_dmg_class`).
            // WONDER_GUARD (IsTypesWonderGuardImmune): only super
            // effective strikes land; everything else is blocked
            // with the "it doesn't affect" message.
            {
                let def_mon = if attacker_is_player { &b.enemy } else { &b.player };
                if !matches!(move_effect(&mv), MoveEffect::Psywave | MoveEffect::Endeavor
                    | MoveEffect::FixedDamage(_) | MoveEffect::LevelDamage | MoveEffect::HalfTargetHp
                    | MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. } | MoveEffect::Rampage | MoveEffect::RecoilIfMiss)
                    && firered_data::wonder_guard_blocks(pokedex, chart, &mv_use, def_mon) {
                    let defender_name = def_mon.display_name().to_string();
                    b.native_single_move_flag(1);
                    b.native_single_clear_incoming(context.target);
                    emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 0, missed: false,
                        dyn_power: None,
                    });
                    steps.push(Step::ShowText(
                        format!("{} can only be hit\nby super effective moves!", defender_name),
                    ));
                    if mv.effect == "EFFECT_ROLLOUT" { b.cancel_multi_turn(attacker_is_player); }
                    if move_effect(&mv) == MoveEffect::FuryCutter {
                        b.fury_count[usize::from(!attacker_is_player)] = 0;
                    }
                    return None;
                }
                // Absorb abilities: the type immunity comes from the
                // chart; here the absorbing side heals 1/4 max HP
                // instead of taking nothing silently (battle ability
                // slot, Cmd_typeimmunity heal branch).
                let move_type = pokedex.type_name(mv_use.type_id);
                let absorbed = match (def_mon.ability.as_deref(), move_type) {
                    (Some("WATER_ABSORB"), Some("TYPE_WATER")) => true,
                    (Some("VOLT_ABSORB"), Some("TYPE_ELECTRIC")) => true,
                    _ => false,
                };
                // FLASH_FIRE (battle_util.c:1918-1943): the fire strike
                // is swallowed (unless frozen!) and arms the bearer's own ×1.5 boost
                // (pokemon.c:2644). A second hit is absorbed silently —
                // the RESOURCE_FLAG is read, not written, twice.
                let def_frozen = if attacker_is_player {
                    b.enemy_status == StatusCondition::Freeze
                } else {
                    b.player_status == StatusCondition::Freeze
                };
                if def_mon.ability.as_deref() == Some("FLASH_FIRE")
                    && move_type == Some("TYPE_FIRE")
                    && mv.power != 0
                    && !def_frozen
                {
                    emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 0, missed: false,
                        dyn_power: None,
                    });
                    let armed = if attacker_is_player {
                        let was = b.enemy_flash_fire;
                        b.enemy_flash_fire = true;
                        !was
                    } else {
                        let was = b.player_flash_fire;
                        b.player_flash_fire = true;
                        !was
                    };
                    steps.push(Step::ShowText(if armed {
                        "The fire move was absorbed!\nFLASH FIRE boosted its power!".into()
                    } else {
                        "The fire move was absorbed!".into()
                    }));
                    return None;
                }
                if absorbed && mv.power != 0 {
                    let ab_label = def_mon.ability.as_deref().unwrap_or("ABILITY").replace('_', " ");
                    // Check accuracy before absorbing (battle_util.c:1895).
                    let absorb_hit = context.present_power.is_some()
                        || (followup && mv.effect != "EFFECT_TRIPLE_KICK")
                        || pre_rolled.as_ref().and_then(|r| r.accuracy_hit).unwrap_or_else(|| b.native_accuracy_hits(attacker_is_player, acc_pct));
                    if !absorb_hit {
                        b.native_single_move_flag(1);
                        b.native_single_clear_incoming(context.target);
                        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
                            dyn_power: None,
                        });
                        return None;
                    }
                    // Both MoveHPDrain and MonMadeMoveUseless explicitly
                    // OR DOESNT_AFFECT after the ability's healing/result.
                    b.native_single_move_flag(8);
                    emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 0, missed: false,
                        dyn_power: None,
                    });
                    let (d_hp, d_max, d_name) = if attacker_is_player {
                        let name = b.enemy.display_name().to_string();
                        (&mut b.enemy.hp, b.enemy.max_hp, name)
                    } else {
                        let name = b.player.display_name().to_string();
                        (&mut b.player.hp, b.player.max_hp, name)
                    };
                    if *d_hp >= d_max {
                        steps.push(Step::ShowText(format!(
                            "{d_name}'s {ab_label}\nmade {mv_name} useless!"
                        )));
                    } else {
                        let heal = (d_max / 4).max(1);
                        *d_hp = (*d_hp + heal).min(d_max);
                        if !attacker_is_player {
                            if let Some(lead) = b.party.first_mut() {
                                lead.hp = *d_hp;
                            }
                        }
                        steps.push(Step::ShowText(format!(
                            "The {} move was absorbed!\n{} restored {} HP!",
                            move_type.unwrap_or("?"), d_name, heal
                        )));
                    }
                    return None;
                }
            }
            // Damaging move (with possible stat/status rider).
            // `magnitudedamagecalculation` runs *before* the accuracy
            // check (data/battle_scripts_1.s:1679-1688 rolls and prints
            // the strength line, and only then falls into the hit
            // chain): the bucket it picks is `gDynamicBasePower`, which
            // the damage (as `CalculateBaseDamage`'s `powerOverride`)
            // and the animation (`gBattleMovePower`) both read.
            if matches!(move_effect(&mv), MoveEffect::Magnitude) {
                let (power, magnitude) = b
                    .forced_move_power
                    .take()
                    .map(|p| (p, magnitude_number(p)))
                    .unwrap_or_else(|| magnitude_power(b.rng.next(100)));
                mv.power = power as u8;
                *dyn_power = Some(DynPower { power, magnitude: Some(magnitude) });
            }
            let missed = if context.present_power.is_some() || followup && mv.effect != "EFFECT_TRIPLE_KICK" { false }
                else { !pre_rolled.as_ref().and_then(|r| r.accuracy_hit).unwrap_or_else(|| b.native_accuracy_hits(attacker_is_player, acc_pct)) };
            if missed {
                b.native_single_move_flag(1);
                b.native_single_clear_incoming(context.target);
                rampage_miss_pp(b,context,&mv, rampage_continuing && !rebound);
                if move_effect(&mv) == MoveEffect::FuryCutter {
                    b.fury_count[usize::from(!attacker_is_player)] = 0;
                }
                if move_effect(&mv) == MoveEffect::Rage {
                    if attacker_is_player { b.player_rage = false; } else { b.enemy_rage = false; }
                }
                if move_effect(&mv) == MoveEffect::RecoilIfMiss {
                    steps.extend(context.attack_string(b));
                    let name = if attacker_is_player { b.player.display_name().to_string() } else { b.foe_name() };
                    steps.push(Step::ShowText(format!("{name}'s attack missed!")));
                    b.missed_kick(pokedex, chart, &mv, attacker_is_player, steps);
                    return None;
                }
                (0, 10, true, false)
            } else {
                if move_effect(&mv) == MoveEffect::Rage
                    && (if attacker_is_player { b.enemy_sub } else { b.player_sub }) == 0
                {
                    if attacker_is_player { b.player_rage = true; } else { b.enemy_rage = true; }
                }
                // BattleScript_EffectBrickBreak (:2418): shatters Reflect/Light Screen
                // after accuracy succeeds and BEFORE damage / Reflect halving / Ghost check.
                if move_effect(&mv) == MoveEffect::BrickBreak {
                    let shattered = if attacker_is_player {
                        let had = b.enemy_reflect > 0 || b.enemy_light_screen > 0;
                        b.enemy_reflect = 0;
                        b.enemy_light_screen = 0;
                        had
                    } else {
                        let had = b.player_reflect > 0 || b.player_light_screen > 0;
                        b.player_reflect = 0;
                        b.player_light_screen = 0;
                        had
                    };
                    if shattered {
                        riders.push(Step::ShowText("The wall shattered!".into()));
                    }
                }
                if let Some(s) = series.as_deref_mut() {
                    if s.index == 0 {
                        s.entered = true;
                        s.count = pre_rolled
                            .as_ref()
                            .and_then(|r| r.multi_hit_count)
                            .map(u16::from)
                            .unwrap_or_else(|| {
                                firered_data::battle::MultiHitSpec::from_move(&mv)
                                    .map_or(1, |spec| u16::from(spec.count(|| b.rng.next(65536))))
                            });
                    }
                }
                if live_series {
                    // movevaluescleanup follows accuracycheck (each time
                    // for Triple Kick). Damage banks survive this command.
                    b.native_single_move_begin(mv.type_id);
                    let clear=(1 << 6) | move_end::SYNCHRONIZE_PENDING;
                    b.native_move_marker &= !clear;
                    context.marker &= !clear;
                    b.native_single_move_context(context);
                }
                let (a_stages, a_status, d_stages, d_status) = if attacker_is_player {
                    (&b.player_stages, b.player_status, &b.enemy_stages, b.enemy_status)
                } else {
                    (&b.enemy_stages, b.enemy_status, &b.player_stages, b.player_status)
                };
                let (atk_mon, def_mon) = if attacker_is_player {
                    (&b.player, &b.enemy)
                } else {
                    (&b.enemy, &b.player)
                };
                let mods = b.damage_modifiers(attacker_is_player);
                // FORESIGHT's type half (`Cmd_typecalc`'s walk over
                // sTypeEffectiveness, src/battle_script_commands.c:
                // 1305-1313 + src/battle_main.c:422): the marked
                // battler's `TYPE_FORESIGHT` row cuts the table before
                // the NORMAL→GHOST and FIGHTING→GHOST immunity rows, so
                // a marked Ghost takes those two types. Dropping the
                // GHOST id from the defender copy is that same cut —
                // the only way either type reads 0 against it.
                let marked = if attacker_is_player { b.enemy_foresight } else { b.player_foresight };
                let mut defender = def_mon.clone();
                if d_status == StatusCondition::Freeze && defender.ability.as_deref() == Some("FLASH_FIRE") {
                    defender.ability = None;
                }
                if marked && matches!(mv_use.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING") {
                    let ghost = pokedex.type_id("TYPE_GHOST");
                    defender.type_ids.retain(|t| Some(*t) != ghost);
                }
                let def_mon = &defender;
                // Fixed-damage scripts run typecalc after accuracy;
                // FORESIGHT's cut above also applies to WONDER GUARD.
                // A chart immunity takes its own result-message path.
                if matches!(move_effect(&mv), MoveEffect::FixedDamage(_)
                    | MoveEffect::LevelDamage | MoveEffect::HalfTargetHp
                    | MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. } | MoveEffect::RecoilIfMiss)
                    && chart.effectiveness(pokedex, mv_use.type_id, def_mon) != 0
                    && firered_data::wonder_guard_blocks(pokedex, chart, &mv_use, def_mon)
                {
                    let name = if attacker_is_player { b.foe_name() }
                        else { b.player.display_name().to_string() };
                    b.native_single_move_flag(1);
                    b.native_single_clear_incoming(context.target);
                    emit_attack_step(context, steps, Step::Attack { attacker_is_player,
                        move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                        missed: false, dyn_power: None });
                    steps.push(Step::ShowTextPage(format!("{name} avoided"),
                        "damage with WONDER GUARD!".into()));
                    return None;
                }
                let boost = studio_damage_percent(atk_mon, def_mon, &mv_use, b.eff_weather())
                    * abilities::flash_fire_percent(
                        if attacker_is_player { b.player_flash_fire } else { b.enemy_flash_fire },
                        &mv_use.move_type) / 100;
                // CHARGE (Cmd_damagecalc:1217): an electric strike
                // doubles while the STATUS3_CHARGED_UP timer runs; the
                // timer is not spent here — ENDTURN_CHARGE clears it.
                // The ROM reads the move *table*'s type on this one
                // (:1217 `gBattleMoves[gCurrentMove].type`), so a
                // retyped strike does not arm it — kept static.
                // REVENGE: doubled when hit this turn.
                let charged = if attacker_is_player { b.player_charged } else { b.enemy_charged };
                let mut multiplier = firered_data::battle::status_damage_multiplier(&mv, a_status, d_status,
                    (if attacker_is_player { b.enemy_sub } else { b.player_sub }) != 0);
                if charged > 0 && mv.move_type == "TYPE_ELECTRIC" { multiplier *= 2; }
                if move_effect(&mv) == MoveEffect::Revenge && b.took_body_damage(attacker_is_player) { multiplier *= 2; }
                let mut calculated_power = None;
                let mut formula = |power: u16, count: u32| {
                    calculated_power = Some(power);
                    let (base, eff) = mods.damage(pokedex, chart, atk_mon, a_stages, a_status,
                        def_mon, d_stages, d_status, &mv_use, power, multiplier * count);
                    ((u32::from(base) * boost / 100).min(u32::from(u16::MAX)) as u16, eff)
                };
                let (d, e) = match move_effect(&mv) {
                    MoveEffect::HpScaled => {
                        let power = firered_data::battle::hp_scaled_power(mv.power, atk_mon.hp, atk_mon.max_hp);
                        *dyn_power = Some(DynPower { power, magnitude: None });
                        formula(power, 1)
                    }
                    MoveEffect::Rollout => {
                        let (count, curled) = if attacker_is_player {
                            (b.rollout_count, b.player_defense_curl)
                        } else { (b.enemy_rollout_count, b.enemy_defense_curl) };
                        let power = u16::from(mv.power) << (count.min(4) + u32::from(curled));
                        *dyn_power = Some(DynPower { power, magnitude: None });
                        formula(power, 1)
                    }
                    MoveEffect::FuryCutter | MoveEffect::Flail | MoveEffect::FriendshipPower { .. } | MoveEffect::LowKick => {
                        let cuts = &mut b.fury_count[usize::from(!attacker_is_player)];
                        let power = firered_data::battle::variable_strike_power(pokedex, &mv, atk_mon, def_mon, *cuts).unwrap();
                        if move_effect(&mv) == MoveEffect::FuryCutter {
                            *cuts = if chart.effectiveness(pokedex, mv.type_id, def_mon) == 0 { 0 } else { (*cuts + 1).min(5) };
                        }
                        *dyn_power = Some(DynPower { power, magnitude: None });
                        formula(power, 1)
                    }
                    MoveEffect::Magnitude => formula(u16::from(mv.power), 1),
                    MoveEffect::Psywave => {
                        // decomp psywavedamageeffect: re-roll until
                        // the 0..15 roll is ≤10, then level ×
                        // (roll*10 + 50)/100.
                        let mut roll = b.rng.next(16);
                        while roll > 10 {
                            roll = b.rng.next(16);
                        }
                        let immune = chart.effectiveness(pokedex, mv_use.type_id, def_mon) == 0;
                        if !immune && firered_data::wonder_guard_blocks(pokedex, chart, &mv_use, def_mon) {
                            let name = if attacker_is_player { b.foe_name() }
                                else { b.player.display_name().to_string() };
                            b.native_single_move_flag(1);
                            b.native_single_clear_incoming(context.target);
                            emit_attack_step(context, steps, Step::Attack { attacker_is_player,
                                move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                                missed: false, dyn_power: None });
                            steps.push(Step::ShowTextPage(format!("{name} avoided"),
                                "damage with WONDER GUARD!".into()));
                            return None;
                        }
                        if immune { (0, 0) } else {
                            ((atk_mon.level as u32 * (roll * 10 + 50) / 100).max(1) as u16, 10)
                        }
                    }
                    MoveEffect::SpitUp => {
                        let count = if attacker_is_player { &mut b.player_stockpile } else { &mut b.enemy_stockpile };
                        let count = std::mem::take(count);
                        if count == 0 {
                            steps.extend(context.attack_string(b));
                            b.native_single_move_flag(0x20);
                            steps.push(Step::ShowText("But it failed to spit up a thing!".into()));
                            return None;
                        }
                        formula(u16::from(mv.power), u32::from(count))
                    }
                    MoveEffect::Endeavor => {
                        if chart.effectiveness(pokedex, mv_use.type_id, def_mon) != 0
                            && firered_data::wonder_guard_blocks(pokedex, chart, &mv_use, def_mon) {
                            let name = if attacker_is_player { b.foe_name() }
                                else { b.player.display_name().to_string() };
                            b.native_single_move_flag(1);
                            b.native_single_clear_incoming(context.target);
                            emit_attack_step(context, steps, Step::Attack { attacker_is_player,
                                move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                                missed: false, dyn_power: None });
                            steps.push(Step::ShowTextPage(format!("{name} avoided"),
                                "damage with WONDER GUARD!".into()));
                            return None;
                        }
                        // setdamagetohealthdifference: the HP gap
                        // between target and user (fails at 0).
                        if def_mon.hp > atk_mon.hp {
                            ((def_mon.hp - atk_mon.hp) as u16, 10)
                        } else {
                            (0, 0)
                        }
                    }
                    MoveEffect::Present => {
                        // Retain the existing authored non-NORMAL effect
                        // adapter. Native NORMAL Present was already admitted
                        // to its script owner above and never reaches here.
                        let r = b.rng.next(256);
                        if r < 204 {
                            let power = if r < 102 { 40 } else if r < 178 { 80 } else { 120 };
                            formula(power, 1)
                        } else {
                            // The foe heals 1/4 (fails at full HP).
                            let (thp, tmax) = if attacker_is_player {
                                (b.enemy.hp, b.enemy.max_hp)
                            } else {
                                (b.player.hp, b.player.max_hp)
                            };
                            if thp < tmax {
                                let heal = (tmax / 4).max(1);
                                if attacker_is_player {
                                    b.enemy.hp = (thp + heal).min(tmax);
                                } else {
                                    b.player.hp = (thp + heal).min(tmax);
                                }
                                riders.push(Step::ShowText("It regained health!".into()));
                            }
                            (0, 10)
                        }
                    }
                    MoveEffect::FixedDamage(v) => (v, 10),
                    MoveEffect::LevelDamage => (atk_mon.level as u16, 10),
                    MoveEffect::HalfTargetHp => ((def_mon.hp / 2).max(1), 10),
                    _ => formula(u16::from(mv_use.power), 1),
                };
                if let Some(power) = calculated_power { b.last_calculated_power = power; }
                let (d, e) = if matches!(move_effect(&mv), MoveEffect::HalfTargetHp
                    | MoveEffect::FixedDamage(_) | MoveEffect::LevelDamage | MoveEffect::Endeavor)
                    && chart.effectiveness(pokedex, mv_use.type_id, def_mon) == 0 {
                    (0, 0)
                } else { (d, e) };
                // Semi-invuln strike bonus (GUST/TWISTER/EARTHQUAKE/
                // MAGNITUDE ×2; SKY_UPPERCUT ×1): decomp
                // sDMG_MULTIPLIER feeds damagecalc before crits.
                let d = if invuln_mult > 1 {
                    ((d as u32 * invuln_mult).min(u16::MAX as u32)) as u16
                } else {
                    d
                };
                // Sport halvers: electric vs MUD SPORT, fire vs
                // WATER SPORT (the defender's side owns it) — read off
                // the dynamic type, like the ROM's `type` at
                // pokemon.c:2487-2490.
                let d = match (
                    mv_use.move_type.as_str(),
                    if attacker_is_player { (b.enemy_mud_sport, b.enemy_water_sport) } else { (b.player_mud_sport, b.player_water_sport) },
                ) {
                    ("TYPE_ELECTRIC", (m, _)) if m > 0 => d / 2,
                    ("TYPE_FIRE", (_, w)) if w > 0 => d / 2,
                    _ => d,
                };
                // Weather damage modifiers (`CalculateBaseDamage`,
                // src/pokemon.c:2608-2636 — applied to the number the
                // base calc returned, i.e. after its trailing +2).
                // Read off the dynamic type: rain WEATHER_BALL is a
                // WATER strike and eats the ×1.5 (the M1076 doubles
                // fix's singles half).
                let d = match (b.eff_weather(), mv_use.move_type.as_str()) {
                    (1, "TYPE_WATER") => (d as u32 * 15 / 10).min(u16::MAX as u32) as u16,
                    (1, "TYPE_FIRE") => (d as u32 / 2) as u16,
                    (2, "TYPE_FIRE") => (d as u32 * 15 / 10).min(u16::MAX as u32) as u16,
                    (2, "TYPE_WATER") => (d as u32 / 2) as u16,
                    _ => d,
                };
                // "Any weather except sun weakens solar beam"
                // (src/pokemon.c:2624-2626): rain, sandstorm and hail
                // all halve SOLAR_BEAM's damage (sunlight alone leaves
                // it whole).
                let d = if mv_name == "SOLAR_BEAM"
                    && matches!(b.eff_weather(), 1 | 3 | 4)
                {
                    (d as u32 / 2) as u16
                } else {
                    d
                };
                // Crit roll (decomp critcalc): only meaningful when the
                // move actually deals damage and isn't a fixed-value
                // hit (SONICBOOM/PSYWAVE/SEISMIC_TOSS never crit).
                // BATTLE_ARMOR/SHELL_ARMOR force gCritMultiplier = 1
                // (battle_script_commands.c:1196) — no roll at all.
                let crit = (e > 0 || move_effect(&mv) == MoveEffect::Rampage)
                    && !matches!(
                        move_effect(&mv),
                        MoveEffect::FixedDamage(_)
                            | MoveEffect::LevelDamage
                            | MoveEffect::SpitUp
                            | MoveEffect::Psywave
                            | MoveEffect::HalfTargetHp
                            | MoveEffect::Endeavor
                            | MoveEffect::Ohko
                    )
                    && !abilities::crit_immune(def_mon.ability.as_deref())
                    && (context.present_power.is_none() || !b.old_man)
                    && crit_rolls(stage, pre_rolled.as_ref().and_then(|r| r.crit_roll).unwrap_or_else(|| b.rng.next(65536)))
                    && b.pokedude.is_none();
                let mut dmg = if crit { (d as u32 * 2).min(u16::MAX as u32) as u16 } else { d };
                if mv.effect == "EFFECT_FLINCH_MINIMIZE_HIT"
                    && if attacker_is_player {b.enemy_minimized} else {b.player_minimized} {
                    dmg=(dmg as u32*2).min(u16::MAX as u32) as u16;
                }
                // REFLECT/LIGHT_SCREEN halve the hit unless it crits
                // (decomp Apply Reflect under gCritMultiplier == 1) —
                // the arm sits inside CalculateBaseDamage and reads the
                // dynamic type (pokemon.c:2540 / :2590).
                if !crit && !matches!(move_effect(&mv), MoveEffect::HalfTargetHp
                    | MoveEffect::FixedDamage(_) | MoveEffect::LevelDamage | MoveEffect::Psywave
                    | MoveEffect::Endeavor) {
                    let shield_up = if attacker_is_player {
                        if is_physical(&mv_use) { b.enemy_reflect > 0 } else { b.enemy_light_screen > 0 }
                    } else if is_physical(&mv_use) {
                        b.player_reflect > 0
                    } else {
                        b.player_light_screen > 0
                    };
                    if shield_up {
                        dmg = (dmg / 2).max(1);
                    }
                }
                // FRLG damage spread (ApplyRandomDmgMultiplier):
                // 85..100% in 1% steps on every variable-damage hit.
                // Fixed-value hits (and BeatUp/Endeavor, which set
                // damage directly) bypass adjustnormaldamage.
                if (e > 0 || move_effect(&mv) == MoveEffect::Rampage)
                    && !matches!(
                        move_effect(&mv),
                        MoveEffect::FixedDamage(_)
                            | MoveEffect::LevelDamage
                            | MoveEffect::SpitUp
                            | MoveEffect::Psywave
                            | MoveEffect::HalfTargetHp
                            | MoveEffect::Ohko
                            | MoveEffect::Endeavor
                            | MoveEffect::BeatUp
                    )
                {
                    let roll = pre_rolled
                        .as_ref()
                        .and_then(|r| r.damage_roll)
                        .unwrap_or_else(|| b.rng.next(16) as u8);
                    dmg = (firered_data::damage_spread(dmg as u32, roll)
                        .min(u16::MAX as u32)) as u16;
                }
                let rampage_wg = move_effect(&mv) == MoveEffect::Rampage
                    && firered_data::wonder_guard_blocks(pokedex, chart, &mv_use, def_mon);
                let rampage_no_effect = move_effect(&mv) == MoveEffect::Rampage
                    && (e == 0 || rampage_wg);
                if crit && !rampage_no_effect {
                    riders.insert(0, Step::ShowText("A critical hit!".into()));
                }
                if rampage_no_effect {
                    if def_mon.held_behavior() == Some("FOCUS_BAND") { b.rng.next(100); }
                    if e == 0 { b.native_single_move_flag(8); }
                    if rampage_wg {
                        // This is the delayed rampage typecalc WG arm;
                        // pure matrix immunity below retains the old type.
                        b.native_single_move_flag(1);
                        b.native_single_clear_incoming(context.target);
                        let name = if attacker_is_player { b.foe_name() }
                            else { b.player.display_name().to_string() };
                        riders.push(Step::ShowTextPage(format!("{name} avoided"),
                            "damage with WONDER GUARD!".into()));
                    }
                    b.rampage_hit_effect(attacker_is_player, &mv, &mv_name, false);
                    emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(),
                        damage: 0, eff_x10: 0, missed: false, dyn_power: None });
                    steps.extend(std::mem::take(riders));
                    return None;
                }
                if !b.live_strike_execution || exploding {
                    (*pending_flinch,*pending_confusion,*flinch_focus_band)=apply_single_riders(b,pokedex,attacker_is_player,mv_name.clone(),mv.clone(),mv_use.clone(),mv_dmg_class.clone(),e,riders,*pending_flinch,*pending_confusion,*flinch_focus_band,false,false);
                }
                (dmg, e, false, crit)
            }
        }
    };
    Some(res)
}
