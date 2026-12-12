//! Single-battle tactical, item/ability manipulation, copy, and protection moves.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn try_dispatch_tactical(
    b: &mut Battle,
    pokedex: &Pokedex,
    chart: &TypeChart,
    steps: &mut Vec<Step>,
    attacker_is_player: bool,
    mv_name: &mut String,
    mv: &mut firered_data::MoveData,
    rebound: bool,
    followup: bool,
    series: &mut Option<&mut HitSeries>,
    context: &mut native_action::ActionContext,
) -> bool {
    // FAKE_OUT: first turn only (any later use fails).
    if mv.effect == "EFFECT_FAKE_OUT"
        && (if attacker_is_player {b.player_first_turn} else {b.enemy_first_turn}) == 0 {
        // `BattleScript_EffectFakeOut` (data/battle_scripts_1.s:2044-2053):
        // `jumpifnotfirstturn BattleScript_ButItFailedAtkStringPpReduce`
        // — attack string, `ppreduce`, `ButItFailed`; the animation is
        // on `BattleScript_EffectHit`, which this exit never reaches.
        spend_copy_pp(b,context,&mv, rebound || followup);
        if !rebound && !followup {

        }
        steps.extend(context.attack_string(b));
        b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        return true;
    }
    // TORMENT: the target may not repeat its previous move.
    if matches!(move_effect(&mv), MoveEffect::Torment) {
        let t = if attacker_is_player { &mut b.enemy_tormented } else { &mut b.player_tormented };
        if !*t {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *t = true;
            steps.push(Step::ShowText("The foe was subjected to a torment!".into()));
        } else {
            // `BattleScript_EffectTorment` (:2140
            // `settorment BattleScript_ButItFailed` < :2141).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // DISABLE: the move the target last *used* is locked for 2-5
    // turns (`Cmd_disablelastusedattack`, src/battle_script_commands.c:
    // 7617-7640: the slot is the one holding `gLastMoves[target]`, and
    // a last move that isn't in the moveset fails the whole move).
    if matches!(move_effect(&mv), MoveEffect::Disable) {
        let (last_move, target_moves, slot) = if attacker_is_player {
            (b.enemy_last_move.clone(), &b.enemy.moves, &mut b.enemy_disabled)
        } else {
            (b.player_last_move.clone(), &b.player.moves, &mut b.player_disabled)
        };
        let found = last_move
            .as_deref()
            .and_then(|name| target_moves.iter().find(|(n, _)| n == name))
            .cloned();
        match (found, slot.is_none()) {
            (Some((name, pp)), true) if pp > 0 => {
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                    dyn_power: None,
                });
                *slot = Some((name, 2 + b.rng.next(4) as u8));
                steps.push(Step::ShowText("The foe's move was disabled!".into()));
            }
            _ => {
                // `BattleScript_EffectDisable` (:1184
                // `disablelastusedattack BattleScript_ButItFailed`
                // < :1185).
                steps.extend(context.attack_string(b));
                b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            }
        }
        return true;
    }
    // ENCORE: the target is forced to repeat the move it last used,
    // 3-6 turns (`Cmd_trysetencore`, src/battle_script_commands.c:
    // 7642-7677: same `gLastMoves[target]` slot lookup as DISABLE,
    // plus the STRUGGLE / ENCORE / MIRROR_MOVE refusal and the PP==0
    // one).
    if matches!(move_effect(&mv), MoveEffect::Encore) {
        // EffectEncore runs its own accuracycheck before attackstring /
        // ppreduce / trysetencore. Miss, Protect and an invalid last move
        // all still pay exactly once; called/replayed PP keeps its marker.
        let protected=context.protected&&mv.protect_affected;
        let locked=if attacker_is_player {b.player_lock_enemy>0}else {b.enemy_lock_player>0};
        let hit=if protected {false}else if b.pokedude.is_some()||locked {true}
            else if semi_target_move(b,attacker_is_player).is_some() {false}
            else {
                let (actor,target,accuracy,evasion,foresight)=if attacker_is_player {
                    (&b.player,&b.enemy,b.player_stages.accuracy,b.enemy_stages.evasion,b.enemy_foresight)
                } else {(&b.enemy,&b.player,b.enemy_stages.accuracy,b.player_stages.evasion,b.player_foresight)};
                let chance=firered_data::battle::status_accuracy(actor,accuracy,target,evasion,foresight,b.eff_weather(),mv.accuracy,is_physical(&mv));
                b.rng.next(100)+1<=chance
            };
        steps.extend(context.attack_string(b));
        if !followup {context.pp(b,&mv,false);}
        if !hit {
            if protected {
                let target=if attacker_is_player {b.foe_name()}else {b.player.display_name().to_string()};
                steps.push(Step::ShowTextPage(target,"protected itself!".into()));
            } else {
                let actor=if attacker_is_player {b.player.display_name().to_string()}else {b.foe_name()};
                steps.push(Step::ShowTextPage(format!("{actor}'s"),"attack missed!".into()));
            }
            return true;
        }
        let (last_move, target_moves, slot, encore_pos, timer_start) = if attacker_is_player {
            (b.enemy_last_move.clone(), &b.enemy.moves, &mut b.enemy_encore, &mut b.enemy_encore_pos, &mut b.enemy_encore_timer_start)
        } else {
            (b.player_last_move.clone(), &b.player.moves, &mut b.player_encore, &mut b.player_encore_pos, &mut b.player_encore_timer_start)
        };
        let found = last_move
            .as_deref()
            .filter(|name| !matches!(*name, "ENCORE" | "MIRROR_MOVE" | "STRUGGLE"))
            .and_then(|name| target_moves.iter().enumerate().find(|(_, (n, _))| n == name))
            .map(|(pos,(name,pp))|(pos,name.clone(),*pp));
        match (found, slot.is_none()) {
            (Some((pos,name,pp)), true) if pp > 0 => {
                let turns=3+b.rng.next(4) as u8;
                *slot=Some((name,turns));*encore_pos=pos;*timer_start=turns;
                // The attack string has already completed before
                // trysetencore; this beat owns only attackanimation.
                steps.push(Step::CallerAnimation {player:attacker_is_player,target:context.target,move_name:mv_name.clone()});
                steps.push(Step::ShowText("The foe got an ENCORE!".into()));
            }
            _ => {
                // `BattleScript_EffectEncore` (:1228
                // `trysetencore BattleScript_ButItFailed` < :1229).
                steps.extend(context.attack_string(b));
                b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            }
        }
        return true;
    }
    // LIGHT_SCREEN/REFLECT: 5-turn side shields (re-arm fails).
    if let MoveEffect::Screen { special } = move_effect(&mv) {
        let t = if attacker_is_player {
            if special { &mut b.player_light_screen } else { &mut b.player_reflect }
        } else if special {
            &mut b.enemy_light_screen
        } else {
            &mut b.enemy_reflect
        };
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if *t == 0 {
            *t = 5;
            steps.push(Step::ShowText(
                if special { "The team became shrouded in a light screen!".into() }
                else { "The team became protected by a REFLECT!".into() },
            ));
        } else {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // NIGHTMARE: a sleeping (unsubbed) target dreams its worst
    // dream; fails otherwise.
    if matches!(move_effect(&mv), MoveEffect::Nightmare) {
        let (sleeping, subbed, already) = if attacker_is_player {
            (matches!(b.enemy_status, StatusCondition::Sleep(_)), b.enemy_sub > 0, b.enemy_nightmare)
        } else {
            (matches!(b.player_status, StatusCondition::Sleep(_)), b.player_sub > 0, b.player_nightmare)
        };
        if sleeping && !subbed && !already {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            if attacker_is_player {
                b.enemy_nightmare = true;
            } else {
                b.player_nightmare = true;
            }
            // STRINGID_PKMNFELLINTONIGHTMARE = "{X} fell into a
            // NIGHTMARE!" (src/battle_message.c:198).
            let who = if attacker_is_player {
                b.foe_name()
            } else {
                b.player.display_name().to_string()
            };
            steps.push(Step::ShowText(format!("{who} fell into a NIGHTMARE!")));
        } else {
            // `BattleScript_EffectNightmare` (:1459/:1460/:1462 all jump
            // to `BattleScript_ButItFailed`, ahead of
            // `BattleScript_NightmareWorked`'s `attackanimation`
            // (:1464)).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // TELEPORT: the original script writes PLAYER_TELEPORTED=5, distinct
    // from RUN=4 and a wild mon's ability flee=6 (trainer battles fail).
    if matches!(move_effect(&mv), MoveEffect::Teleport) {
        // `BattleScript_EffectTeleport` (data/battle_scripts_1.s:
        // 1921-1933): `attackstring`, `ppreduce`, then
        // `jumpifbattletype BATTLE_TYPE_TRAINER, BattleScript_ButItFailed`
        // — the trainer exit prints "But it failed!" with no animation
        // (the `attackanimation` sits after the escape checks, on the
        // fleeing path alone).
        let (me, foe, locked, ingrained) = if attacker_is_player {
            (&b.player, &b.enemy, b.player_locked, b.player_ingrain)
        } else {
            (&b.enemy, &b.player, b.enemy_locked, b.enemy_ingrain)
        };
        let flying = pokedex.type_id("TYPE_FLYING").is_some_and(|t| me.type_ids.contains(&t));
        let steel = pokedex.type_id("TYPE_STEEL").is_some_and(|t| me.type_ids.contains(&t));
        let trapped = locked
            || ingrained
            || abilities::prevents_switch(
                foe.ability.as_deref(),
                me.ability.as_deref(),
                flying,
                steel,
            );
        if b.is_trainer || trapped {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        } else {
            emit_attack_step(context, steps, Step::Attack {
                attacker_is_player,
                move_name: mv_name.clone(),
                damage: 0,
                eff_x10: 10,
                missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("It fled from battle!".into()));
            steps.push(Step::End(BattleOutcome::PlayerTeleported));
        }
        return true;
    }
    // HAZE: every stat stage on both sides resets (normalisebuffs).
    if matches!(move_effect(&mv), MoveEffect::Haze) {
        b.player_stages = StatStages::default();
        b.enemy_stages = StatStages::default();
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("All stat changes were eliminated!".into()));
        return true;
    }
    // Cmd_copyfoestats consumes its unused jump pointer and always advances.
    if matches!(move_effect(&mv), MoveEffect::PsychUp) {
        if !followup { context.pp(b, &mv, false); }
        if attacker_is_player { b.player_stages = b.enemy_stages; } else { b.enemy_stages = b.player_stages; }
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        let (player, foe) = (b.player.display_name().to_string(), b.foe_name());
        let (actor, target) = if attacker_is_player { (player, foe) } else { (foe, player) };
        steps.push(Step::ShowText(format!("{actor} copied\n{target}'s stat changes!")));
        return true;
    }
    // jumpifnodamage reads the current physical/special buckets;
    // substitute and passive damage never fill them. On failure the
    // script pays PP and prints lost focus without an attack animation.
    if mv.effect == "EFFECT_FOCUS_PUNCH" && b.took_body_damage(attacker_is_player) {
        if !rebound && !followup {spend_copy_pp(b,context,&mv, false);}
        steps.push(Step::ShowText("It lost its focus!".into()));
        return true;
    }
    // RECYCLE: restore the hold item consumed last turn (fails when
    // nothing was consumed or an item is already held).
    if matches!(move_effect(&mv), MoveEffect::Recycle) {
        let (held, last) = if attacker_is_player {
            (&mut b.player.held_item, &mut b.player_last_consumed)
        } else {
            (&mut b.enemy.held_item, &mut b.enemy_last_consumed)
        };
        if let Some(item) = last.take_if(|_| held.is_none()) {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *held = Some(item.clone());
            b.write_single_item_packet(usize::from(!attacker_is_player), Some(item.clone()));
            b.single_recycle_message(attacker_is_player, &item, steps);
        } else {
            // `BattleScript_EffectRecycle` (:2402
            // `tryrecycleitem BattleScript_ButItFailed` < :2403).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // GRUDGE: arm the revenge flag (fails if already armed).
    if matches!(move_effect(&mv), MoveEffect::Grudge) {
        let armed = if attacker_is_player { &mut b.player_grudge } else { &mut b.enemy_grudge };
        if !*armed {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *armed = true;
            steps.push(Step::ShowText("The foe wants to bear a grudge!".into()));
        } else {
            // `BattleScript_EffectGrudge` (:2531
            // `trysetgrudge BattleScript_ButItFailed` < :2532).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // DESTINY_BOND: arm the tandem flag.
    if matches!(move_effect(&mv), MoveEffect::DestinyBond) {
        let armed = if attacker_is_player { &mut b.player_destiny } else { &mut b.enemy_destiny };
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if !*armed {
            *armed = true;
            steps.push(Step::ShowText("The foe is trying to take its attacker with it!".into()));
        } else {
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // STOCKPILE: bank a charge (max 3).
    if matches!(move_effect(&mv), MoveEffect::Stockpile) {
        if !followup {context.pp(b,&mv,false);}
        let count = if attacker_is_player { &mut b.player_stockpile } else { &mut b.enemy_stockpile };
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if *count < 3 {
            *count += 1;
            steps.push(Step::ShowText("It stockpiled!".into()));
        } else {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // SWALLOW: heal max/(1 << (3-count)); fails with no stock or
    // at full HP (decomp also resets the counter).
    if matches!(move_effect(&mv), MoveEffect::Swallow) {
        if !followup {context.pp(b,&mv,false);}
        let count = if attacker_is_player { &mut b.player_stockpile } else { &mut b.enemy_stockpile };
        let (hp, max_hp) = if attacker_is_player {
            (&mut b.player.hp, b.player.max_hp)
        } else {
            (&mut b.enemy.hp, b.enemy.max_hp)
        };
        // `BattleScript_EffectSwallow` (data/battle_scripts_1.s:
        // 2115-2126): `stockpiletohpheal BattleScript_SwallowFail` —
        // the empty-stock and full-HP exits jump *past* the
        // `goto BattleScript_PresentHealTarget` that carries the
        // animation (M1015 §3.6's full-HP heal family). The two exits
        // also print different lines: `gSwallowFailStringIds` maps
        // B_MSG_SWALLOW_FAILED to STRINGID_FAILEDTOSWALLOW and
        // B_MSG_SWALLOW_FULL_HP to STRINGID_PKMNHPFULL
        // (src/battle_message.c:996-1001).
        if *count == 0 || *hp >= max_hp {
            let full = *count != 0;
            *count = 0;
            steps.extend(context.attack_string(b));
            if full {
                steps.push(full_hp_line(b, attacker_is_player));
            } else {
                steps.push(Step::ShowText("But it failed!".into()));
            }
        } else {
            let heal = (max_hp / (1 << (3 - *count))).max(1);
            if b.live_strike_execution {
                let turn=u32::from(*count);*count=0;
                context.target=usize::from(!attacker_is_player);
                let prepared=move_heal::MoveHeal::new(b,context,heal,None,turn);
                steps.push(Step::ArmSingleMoveHeal(Box::new(prepared)));return true;
            }
            *hp += heal.min(max_hp.saturating_sub(*hp));
            *count = 0;
            emit_attack_step(context, steps, Step::Attack {
                attacker_is_player,
                move_name: mv_name.clone(),
                damage: 0,
                eff_x10: 10,
                missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("It regained health!".into()));
        }
        return true;
    }
    // MEMENTO: the user faints; the target's Attack and Sp. Atk
    // drop 2 stages (setatkhptozero + statbuffchange ATK|SPATK). A
    // doll on the target skips the drops but not the faint (:2209
    // `jumpifstatus2 BS_TARGET, STATUS2_SUBSTITUTE,
    // BattleScript_EffectMementoPrintNoEffect`).
    if matches!(move_effect(&mv), MoveEffect::Memento) {
        // Native script pays PP before trymemento, including floor failure.
        // This branch always returns before common PP handling below.
        if !rebound && !followup {
            context.pp(b,&mv,false);
            // Existing attempt bookkeeping; original MOVEEND writes later
            // after its absent/obeys gates, whose timing is not migrated.

        }
        let protected=context.protected;
        if !b.memento_pre_faint_allowed(attacker_is_player,protected) {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return true;
        }
        let target_sub = if attacker_is_player { b.enemy_sub > 0 } else { b.player_sub > 0 };
        let guard = stat_drop_guard(
            if attacker_is_player { &b.enemy } else { &b.player },
            StatKind::Attack,
            -2,
        );
        let target_stages = if attacker_is_player {
            &mut b.enemy_stages
        } else {
            &mut b.player_stages
        };
        let a = guard.is_none() && !target_sub && target_stages.modify(StatKind::Attack, -2);
        let s2 = guard.is_none() && !target_sub && target_stages.modify(StatKind::SpAtk, -2);
        if let Some(text) = guard {
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowText(text));
        } else if target_sub {
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowText("But it had no effect!".into()));
        } else if a || s2 {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("The foe's Attack and Sp. Atk fell!".into()));
        } else {
            // `BattleScript_EffectMemento` (:2204 `trymemento
            // BattleScript_ButItFailed` < :2206); the stat-drop guard
            // exit (`BattleScript_AbilityNoStatLoss`, :4079-4084) is a
            // bare print too.
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        if attacker_is_player {
            b.player.hp = 0;
            steps.push(Step::Faint { enemy_fainted: false });
            if b.party.iter().skip(1).any(|m| m.hp > 0) {
                // SPIKES: the incoming backup is billed as it lands
                // (Cmd_switchineffects, src/battle_script_commands.c:
                // 4961-5000) — maxHP / ((5 - layers) * 2) for the
                // layers the foe laid; the line follows the send-out,
                // as `switchineffects` comes after the switch-in string
                // (data/battle_scripts_1.s:2878-2884).
                // `tryfaintmon_spikes` then walks the bench
                // (data/battle_scripts_1.s:3341-3390): one the bill
                // kills faints on the spot
                // (`BattleScript_SpikesOnTargetFainted` →
                // `BattleScript_HandleFaintedMon`) and the next standing
                // mon is billed in turn. A killed replacement is billed
                // but never sent out — its own faint still runs where it
                // drops, named off the step (`Step::FaintNamed`).
                let chain = b.backup_spikes_chain(pokedex);
                let (doomed, survivor) = chain.split_at(chain.len().saturating_sub(1));
                for (name, species, i, dmg, _) in doomed {
                    if *dmg > 0 {
                        steps.push(Step::ShowText(format!(
                            "{} is hurt by SPIKES!",
                            b.party[*i].display_name()
                        )));
                    }
                    // The same `tryfaintmon` beat the foe's walk gets
                    // (`tryfaintmon BS_FAINTED` runs `BattleScript_FaintTarget`
                    // on either side, data/battle_scripts_1.s:3376-3384),
                    // ahead of the switch-out prompt and the send-out.
                    steps.push(Step::FaintNamed {
                        is_player: true,
                        name: name.clone(),
                        species: species.clone(),
                    });
                }
                if let Some((_, _, i, dmg, false)) = survivor.first() {
                    steps.push(Step::AutoSwitchBackup { slot: *i });
                    if *dmg > 0 {
                        steps.push(Step::ShowText(format!(
                            "{} is hurt by SPIKES!",
                            b.party[*i].display_name()
                        )));
                    }
                } else {
                    // The walk ran dry: the last entry died on its own
                    // bill too, so it still gets the pass every walked
                    // mon before it gets
                    // (`BattleScript_SpikesOnFaintedBattler`,
                    // data/battle_scripts_1.s:3371-3390) — hurt line,
                    // then `tryfaintmon` — and only then the loss.
                    if let Some((name, species, i, dmg, true)) = survivor.first() {
                        if *dmg > 0 {
                            steps.push(Step::ShowText(format!(
                                "{} is hurt by SPIKES!",
                                b.party[*i].display_name()
                            )));
                        }
                        steps.push(Step::FaintNamed {
                            is_player: true,
                            name: name.clone(),
                            species: species.clone(),
                        });
                    }
                    steps.push(Step::End(BattleOutcome::Lost));
                }
            } else {
                steps.push(Step::End(BattleOutcome::Lost));
            }
        } else {
            b.enemy.hp = 0;
            b.note_enemy_fainted();
            steps.push(Step::Faint { enemy_fainted: true });
            // `Cmd_getexp` runs at the faint, inside the battle (M824).
            steps.extend(b.grant_faint_exp(pokedex));
            steps.push(Step::End(BattleOutcome::Won));
        }
        return true;
    }
    // TAUNT: the target can't use non-damaging moves for 2 turns.
    if matches!(move_effect(&mv), MoveEffect::Taunt) {
        let t = if attacker_is_player { &mut b.enemy_taunted } else { &mut b.player_taunted };
        if *t == 0 {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *t = 2;
            steps.push(Step::ShowText("The foe fell for the taunt!".into()));
        } else {
            // `BattleScript_EffectTaunt` (:2307 `accuracycheck`, :2308
            // `settaunt`, both `BattleScript_ButItFailed`, `< :2309`).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // MIST: 5 turns of stat-drop protection for the user's side.
    if matches!(move_effect(&mv), MoveEffect::Mist) {
        let t = if attacker_is_player { &mut b.player_mist } else { &mut b.enemy_mist };
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if *t == 0 {
            *t = 5;
            steps.push(Step::ShowText("A mist shrouded the team!".into()));
        } else {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // SAFEGUARD: 5 turns of status protection for the user's side.
    if matches!(move_effect(&mv), MoveEffect::Safeguard) {
        let t = if attacker_is_player { &mut b.player_safeguard } else { &mut b.enemy_safeguard };
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if *t == 0 {
            *t = 5;
            steps.push(Step::ShowText("The team became cloaked in a mystical veil!".into()));
        } else {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // SPITE: the move the target last *used* loses `(Random() & 3) + 2`
    // PP (`Cmd_tryspiteppreduce`, src/battle_script_commands.c:7943-
    // 7982: the slot is the one holding `gLastMoves[target]`, a last
    // move with PP <= 1 refuses the whole move, and the draw is capped
    // at what the slot still holds).
    if matches!(move_effect(&mv), MoveEffect::Spite) {
        let (last_move, target_moves) = if attacker_is_player {
            (b.enemy_last_move.clone(), &mut b.enemy.moves)
        } else {
            (b.player_last_move.clone(), &mut b.player.moves)
        };
        let found = last_move
            .as_deref()
            .and_then(|name| target_moves.iter().position(|(n, _)| n == name))
            .map(|i| (i, target_moves[i].1));
        let mut applied = false;
        if let Some((i, pp)) = found {
            if pp > 1 {
                let deduct = (2 + b.rng.next(4) as u8).min(pp);
                target_moves[i].1 = pp - deduct;
                applied = true;
            }
        }
        if applied {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("The foe's last move was PP-reduced!".into()));
        } else {
            // `BattleScript_EffectSpite` (:1349 `accuracycheck` and
            // :1350 `tryspiteppreduce`, both `BattleScript_ButItFailed`,
            // `< :1351`'s `attackanimation`).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // MIND_READER/LOCK_ON (Cmd_setalwayshitflag): the user's next
    // strike never misses — a two-turn mark, ticked by ENDTURN_LOCK_ON.
    if matches!(move_effect(&mv), MoveEffect::LockOn) {
        if attacker_is_player {
            b.player_lock_enemy = 2;
        } else {
            b.enemy_lock_player = 2;
        }
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("It took aim!".into()));
        return true;
    }
    // MIMIC reads gLastMoves and caps PP at five. SKETCH reads
    // gLastPrintedMoves, uses its own exclusions and full base PP.
    if matches!(move_effect(&mv), MoveEffect::Mimic) {
        // ppreduce precedes substitute/copy failure and the slot rename.
        spend_copy_pp(b,context,&mv, rebound);
        let is_sketch = mv_name == "SKETCH";
        let last = if attacker_is_player {
            if is_sketch { b.enemy_last_printed_move.clone() } else { b.enemy_last_move.clone() }
        } else {
            if is_sketch { b.player_last_printed_move.clone() } else { b.player_last_move.clone() }
        };
        let transformed = if attacker_is_player {
            b.player_transformed
        } else {
            b.enemy_transformed
        };
        let subbed = if attacker_is_player { b.enemy_sub > 0 } else { b.player_sub > 0 };
        // Both scripts branch on Substitute before the copy command. MIMIC
        // then runs NO_ACC_CALC_CHECK_LOCK_ON; SKETCH has no accuracycheck.
        // These failures never execute the command's ChosenMove write.
        let locked=if attacker_is_player {b.player_lock_enemy>0}else{b.enemy_lock_player>0};
        let copy_hit=is_sketch||locked||(!context.protected&&semi_target_move(b,attacker_is_player).is_none());
        if subbed||!copy_hit {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return true;
        }
        context.chosen_unavailable(); // first statement in both actual copy commands
        let copy = last.filter(|name| {
            !subbed && !transformed && pokedex.move_(name).is_some()
                && !matches!(name.as_str(), "NONE" | "MOVE_NONE" | "UNAVAILABLE" | "MOVE_UNAVAILABLE")
                && if is_sketch { !matches!(name.as_str(), "SKETCH" | "STRUGGLE") }
                else { !firered_data::battle::mimic_forbidden(name) }
        });
        let Some(copy) = copy else {
            // `BattleScript_EffectMimic` (:1134 `jumpifstatus2`, :1135
            // `accuracycheck`, :1136 `mimicattackcopy` — the first two
            // and this one target `BattleScript_ButItFailed`, all ahead
            // of :1137's `attackanimation`).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return true;
        };
        let base_pp = pokedex.move_(&copy).unwrap().pp;
        let pp = if is_sketch { base_pp } else { base_pp.min(5) };
        // The ROM's two `T1_READ_PTR` jumps out of `Cmd_mimicattackcopy`
        // (src/battle_script_commands.c:7518-7548) both land on
        // `BattleScript_ButItFailed`, which is ahead of :1137's
        // `attackanimation` — every way MIMIC can fail prints and stops.
        let failed_used = context.attack_string(b);
        let own = if attacker_is_player { &b.player.moves } else { &b.enemy.moves };
        if own.iter().any(|(n, _)| *n == copy) {
            // Already knows it: `Cmd_mimicattackcopy` takes the same
            // failure exit, so nothing animates here either.
            steps.extend(failed_used);
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return true;
        }
        if let Some(slot) = context.current_slot {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            let own = if attacker_is_player { &mut b.player.moves } else { &mut b.enemy.moves };
            own[slot] = (copy.clone(), pp);
            let actor = if attacker_is_player { b.player.display_name().to_string() } else { b.foe_name() };
            let verb = if is_sketch { "SKETCHED" } else { "learned" };
            steps.push(Step::ShowTextPage(format!("{actor} {verb}"), format!("{}!", move_label(&copy))));
            if mv_name == "SKETCH" && attacker_is_player {
                // SKETCH is the permanent one (`copymovepermanently`
                // writes MON_DATA_MOVE1 + pos), while a MIMIC copy dies
                // with the battle — `finish` applies this one slot.
                b.sketched = Some((slot, copy.clone(), pp));
                if let Some(row) = b.party.first_mut() {
                    if let Some(entry) = row.moves.get_mut(slot) { *entry = (copy.clone(), pp); }
                }
            }
        } else {
            steps.extend(failed_used);
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // PAIN_SPLIT (Cmd_painsplitdmgcalc, battle_script_commands.c:7676):
    // fails on Substitute or semi-invuln/Protect (unless Lock-On); succeeds
    // even at equal HP, clamping to each battler's max_hp (e.g. Shedinja 1/1).
    if matches!(move_effect(&mv), MoveEffect::PainSplit) {
        let subbed = if attacker_is_player { b.enemy_sub > 0 } else { b.player_sub > 0 };
        let locked = if attacker_is_player { b.player_lock_enemy > 0 } else { b.enemy_lock_player > 0 };
        let reachable = locked || (!context.protected && semi_target_move(b, attacker_is_player).is_none());
        if !subbed && reachable {
            let before = [b.player.hp, b.enemy.hp];
            let avg = ((b.player.hp as u32 + b.enemy.hp as u32) / 2).max(1) as u16;
            let new_player_hp = avg.min(b.player.max_hp);
            let new_enemy_hp = avg.min(b.enemy.max_hp);
            b.bide_feed(true, b.player.hp.saturating_sub(new_player_hp) as u32);
            b.bide_feed(false, b.enemy.hp.saturating_sub(new_enemy_hp) as u32);
            b.player.hp = new_player_hp;
            b.enemy.hp = new_enemy_hp;
            if let Some(lead) = b.party.first_mut() {
                lead.hp = b.player.hp;
            }
            // The animation precedes both healthbar updates. The action
            // planner already knows the final HP, so hold both old values.
            let after = [new_player_hp, new_enemy_hp];
            for (side, hp) in before.into_iter().enumerate() {
                if hp != after[side] { steps.push(Step::HoldHp { enemy: side == 1, hp }); }
            }
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            for enemy in [attacker_is_player, !attacker_is_player] {
                let i = usize::from(enemy);
                if before[i] != after[i] {
                    steps.push(Step::ChangeHp { enemy, before: before[i], after: after[i] });
                }
            }
            steps.push(Step::ShowText("The two mons shared their pain!".into()));
        } else {
            // `BattleScript_EffectPainSplit` (:1239 `accuracycheck` and
            // :1240 `painsplitdmgcalc`, both `BattleScript_ButItFailed`,
            // `< :1241`'s `attackanimation`).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // BELLY_DRUM: halve own HP, maximise the Attack stage (+6);
    // fails when HP is too low or Attack is already at max.
    if matches!(move_effect(&mv), MoveEffect::BellyDrum) {
        let (hp, max_hp, atk_stage, name) = if attacker_is_player {
            let name = b.player.display_name().to_string();
            (b.player.hp, b.player.max_hp, b.player_stages.attack, name)
        } else {
            let name = b.enemy.display_name().to_string();
            (b.enemy.hp, b.enemy.max_hp, b.enemy_stages.attack, name)
        };
        let half = (max_hp / 2).max(1);
        if hp > half && atk_stage < 6 {
            steps.push(Step::HoldHp { enemy: !attacker_is_player, hp });
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            if attacker_is_player {
                b.player.hp = hp - half;
                b.player_stages.attack = 6;
            } else {
                b.enemy.hp = hp - half;
                b.enemy_stages.attack = 6;
            }
            // `BattleScript_EffectBellyDrum`'s `datahpupdate
            // BS_ATTACKER` (:1780-1781) banks the self-cut too.
            b.bide_feed(attacker_is_player, half as u32);
            steps.push(Step::ChangeHp { enemy: !attacker_is_player, before: hp, after: hp - half });
            steps.push(Step::ShowText(format!(
                "{} cut its own HP and maximized its ATTACK!",
                name
            )));
        } else {
            // `BattleScript_EffectBellyDrum` (:1776 `maxattackhalvehp
            // BattleScript_ButItFailed` < :1778).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // BattleScript_EffectRest (:735-759) pays PP, then tests existing
    // sleep, Uproar/ability eligibility and finally full HP. trysetrest
    // writes three sleep ticks; the following action gates consume them.
    if matches!(move_effect(&mv), MoveEffect::Rest) {
        if !followup {context.pp(b,&mv,false);}
        context.target=usize::from(!attacker_is_player);
        let actor=if attacker_is_player {b.player.display_name().to_string()}else {b.foe_name()};
        if matches!(if attacker_is_player {b.player_status}else {b.enemy_status},StatusCondition::Sleep(_)) {
            steps.extend(context.attack_string(b));
            // battle_message.c:86, sText_PkmnAlreadyAsleep2.
            steps.push(Step::ShowText(format!("{actor} is\nalready asleep!")));
            return true;
        }
        let ability=if attacker_is_player {b.player.ability.as_deref()}else {b.enemy.ability.as_deref()};
        if ability!=Some("SOUNDPROOF")&&(b.player_uproar!=0||b.enemy_uproar!=0) {
            steps.extend(context.attack_string(b));
            let first_uproar_is_player=b.player_uproar!=0;
            // gUproarAwakeStringIds: battle_message.c:172-174.
            steps.push(Step::ShowText(if first_uproar_is_player==attacker_is_player {
                format!("But {actor} can't\nsleep in an UPROAR!")
            } else {format!("But the UPROAR kept\n{actor} awake!")}));
            return true;
        }
        if matches!(ability,Some("INSOMNIA"|"VITAL_SPIRIT")) {
            context.last_used_ability=native_action::ability_id(ability);
            b.native_last_used_ability=context.last_used_ability;
            let label=ability.unwrap().replace('_'," ");
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowText(format!("{actor} stayed awake\nusing its {label}!")));
            return true;
        }
        let (hp, max_hp) = if attacker_is_player {
            (b.player.hp, b.player.max_hp)
        } else {
            (b.enemy.hp, b.enemy.max_hp)
        };
        // `BattleScript_EffectRest` (data/battle_scripts_1.s:735-747):
        // `trysetrest BattleScript_AlreadyAtFullHp` — the full-HP exit
        // shares the heals' "...'s HP is full!" line (:2038-2042) and
        // never reaches the `goto BattleScript_PresentHealTarget` that
        // carries the animation.
        if hp >= max_hp {
            steps.extend(context.attack_string(b));
            steps.push(full_hp_line(b, attacker_is_player));
            return true;
        }
        if b.live_strike_execution {
            let status=if attacker_is_player {b.player_status}else {b.enemy_status};
            let prepared=move_heal::MoveHeal::new(b,context,max_hp,Some(!matches!(status,StatusCondition::None|StatusCondition::Sleep(_))),0);
            steps.push(Step::ArmSingleMoveHeal(Box::new(prepared)));return true;
        }
        if attacker_is_player {
            b.player.hp = b.player.max_hp;
            b.player_status = StatusCondition::Sleep(3);
            b.player_toxic_turns=0;
        } else {
            b.enemy.hp = b.enemy.max_hp;
            b.enemy_status = StatusCondition::Sleep(3);
            b.enemy_toxic_turns=0;
        }
        emit_attack_step(context, steps, Step::Attack {
            attacker_is_player,
            move_name: mv_name.clone(),
            damage: 0,
            eff_x10: 10,
            missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("Rested and regained health!".into()));
        return true;
    }
    // EFFECT_TRANSFORM: copy the target's species, stats (except
    // HP), types, ability, stat stages and moves (5 PP each) —
    // decomp Cmd_transformdataexecution. Fails if the target is
    // already a transform copy or semi-invulnerable. DISABLE is
    // cleared with the moveset (gDisableStructs).
    if matches!(move_effect(&mv), MoveEffect::Transform) {
        spend_copy_pp(b,context,&mv, rebound);
        context.chosen_unavailable();
        if b.live_strike_execution {
            steps.extend(context.attack_string(b));
            steps.push(Step::SingleTransform {player: attacker_is_player});
            return true;
        }
        emit_attack_step(context, steps, Step::Attack {attacker_is_player, move_name: mv_name.clone(),
            damage:0, eff_x10:10, missed:false, dyn_power:None});
        let text = b.copy_single_transform(pokedex, attacker_is_player, false)
            .unwrap_or_else(|| "But it failed!".into());
        steps.push(Step::ShowText(text));
        return true;
    }

    // EFFECT_CAMOUFLAGE: the user's type becomes the terrain's
    // type (decomp Cmd_settypetoterrain + sTerrainToType); fails
    // if it already has it.
    if matches!(move_effect(&mv), MoveEffect::Camouflage) {
        let t = pokedex
            .type_id(firered_data::battle::camouflage_type(b.terrain))
            .unwrap_or(0);
        let types =
            if attacker_is_player { b.player.type_ids.clone() } else { b.enemy.type_ids.clone() };
        if types.contains(&t) {
            // `BattleScript_EffectCamouflage` (:2794
            // `settypetoterrain BattleScript_ButItFailed` < :2795).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        } else {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            if attacker_is_player {
                b.player.type_ids = vec![t];
            } else {
                b.enemy.type_ids = vec![t];
            }
            let actor = if attacker_is_player {
                b.player.display_name().to_string()
            } else {
                b.enemy.display_name().to_string()
            };
            steps.push(Step::ShowText(format!("{actor} changed its type!")));
        }
        return true;
    }
    // setprotectlike runs after obedience, at the user's turn.
    if matches!(move_effect(&mv), MoveEffect::Protect | MoveEffect::Endure) {
        let (last, uses) = if attacker_is_player {
            (b.player_last_move.as_deref(), b.player_protect_uses)
        } else { (b.enemy_last_move.as_deref(), b.enemy_protect_uses) };
        let uses = if matches!(last, Some("PROTECT" | "DETECT" | "ENDURE")) { uses } else { 0 };
        if !rebound && !followup {
            context.pp(b,&mv,false);
        }
        let roll = b.rng.next(65536);
        let last_battler = attacker_is_player != b.last_player_first;
        let success = !last_battler && roll < (65536u32 >> uses.min(3));
        if attacker_is_player {
            b.player_protect_uses = if success { uses.saturating_add(1) } else { 0 };
            b.player_endure = success && move_effect(&mv) == MoveEffect::Endure;
            b.player_protect = success && move_effect(&mv) == MoveEffect::Protect;
        } else {
            b.enemy_protect_uses = if success { uses.saturating_add(1) } else { 0 };
            b.enemy_endure = success && move_effect(&mv) == MoveEffect::Endure;
            b.enemy_protect = success && move_effect(&mv) == MoveEffect::Protect;
        }
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(),
            damage: 0, eff_x10: 10, missed: false, dyn_power: None });
        if !success { b.native_single_move_flag(1); }
        steps.push(Step::ShowText(if !success { "But it failed!" }
            else if move_effect(&mv) == MoveEffect::Endure { "Braced itself!" }
            else { "Protected itself!" }.into()));
        return true;
    }
    false
}
