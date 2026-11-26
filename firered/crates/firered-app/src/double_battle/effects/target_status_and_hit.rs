//! Double-battle single-target status infliction, disruption, stat drops, and standard damage.

use super::*;

impl DoubleBattle {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn execute_target_status_or_hit(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &mut Action,
        mv: &firered_data::MoveData,
        actor_name: &str,
        rebound: bool,
        disobedient_move: bool,
        skipped_first_target: Option<(Side, usize)>,
        skipped_first_move: &str,
        one_target: bool,
        resolved_target: Option<(Side, usize)>,
    ) {
        // A different move breaks the ROLLOUT streak.
        if !matches!(
            move_effect(mv),
            firered_data::battle::MoveEffect::Rollout
        ) {
            self.battler_mut(action.side, action.slot).rollout_count = 0;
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
            self.start_transform_move(dex,action,(tgt_side,target),mv);
            return;
        }
        // ATTRACT: opposite-gender foes fall in love (50% turn skip).
        if action.move_name == "ATTRACT" {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.messages.push("But nothing happened!".into());
                return;
            };
            let foe_side = tgt_side;
            if self.battler(foe_side,target).protected && mv.protect_affected {
                let name=self.battler(foe_side,target).mon.display_name().to_string();
                self.native_move_flag(1);self.messages.push(format!("{name}\nprotected itself!"));return;
            }
            if !self.sure_hit(action,foe_side,target) {
                if self.battler(foe_side,target).semi_move().is_some() {
                    self.native_move_flag(0x21);self.messages.push(format!("{actor_name}'s\nattack missed!"));return;
                }
                let actor=self.battler(action.side,action.slot);let defender=self.battler(foe_side,target);
                let chance=firered_data::battle::normal_status_accuracy(&actor.mon,actor.stages.accuracy,
                    &defender.mon,defender.stages.evasion,defender.foresight,self.eff_weather());
                if !move_hits(chance,self.rng.next(100)) {self.native_move_flag(0x21);self.messages.push(format!("{actor_name}'s\nattack missed!"));return;}
            }
            if abilities::oblivious(self.battler(foe_side,target).mon.ability.as_deref()) {
                let name=self.battler(foe_side,target).mon.display_name().to_string();
                self.messages.push(format!("{name}'s OBLIVIOUS\nprevents romance!"));return;
            }
            let actor = self.battler(action.side, action.slot).healthbox_mon();
            let defender = self.battler(foe_side, target);
            if actor.is_opposite_gender(defender.healthbox_mon()) && !defender.infatuated {
                let d = self.battler_mut(foe_side, target);
                d.infatuated = true;
                d.infatuated_by=Some((action.side,action.slot));
                let dname = d.mon.display_name().to_string();
                self.messages
                    .push(format!("{dname}\nfell in love!"));
            } else {
                self.native_but_it_failed();
            }
            return;
        }
        // COUNTER / MIRROR_COAT reflect the last body hit of their class
        // onto its living opposing source, subject to FOLLOW_ME.
        if let firered_data::battle::MoveEffect::Counter
        | firered_data::battle::MoveEffect::MirrorCoat = move_effect(mv)
        {
            let special = matches!(
                move_effect(mv),
                firered_data::battle::MoveEffect::MirrorCoat
            );
            let took = self.battler(action.side, action.slot);
            let took = if special { took.took_spec } else { took.took_phys };
            let reflects = took.saturating_mul(2);
            if reflects == 0 {
                self.native_but_it_failed();
                return;
            }
            let Some((tgt_side, target)) = self.counter_target(action) else {
                self.native_but_it_failed();
                return;
            };
            self.strike_with_fixed_damage(dex, chart, action, tgt_side, target, mv, false,
                Some(reflects));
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
            let reach: Vec<(Side, usize)> = if one_target {
                self.pick_target(action,mv).into_iter().collect()
            } else if mv.target & TARGET_FOES_AND_ALLY != 0 {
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
                if skipped_first_target == Some((foe_side, target)) && skipped_first_move == action.move_name { continue; }
                self.native_target_pass(action,(foe_side,target),mv.type_id);
                if self.soundproof_blocks(foe_side, target, &action.move_name) {
                    self.soundproof_message(foe_side, target, &action.move_name);
                    self.commit_native_move_pass();continue;
                }
                let def_name = self
                    .battler(foe_side, target)
                    .mon
                    .display_name()
                    .to_string();
                if !self.battler(foe_side, target).alive() {
                    self.native_skip_move_pass(false);continue;
                }
                if self.battler(foe_side,target).protected && mv.protect_affected {
                    self.native_move_flag(1);self.messages.push(format!("{def_name} protected itself!"));
                    self.commit_native_move_pass();continue;
                }
                // SAFEGUARD covers the whole target side (both actives).
                if self.safeguarded(foe_side) {
                    self.messages
                        .push(format!("{def_name}'s party is protected by SAFEGUARD!"));
                    // BattleScript_SafeguardProtected ends with end2 rather
                    // than MoveEnd; Teeter Dance loops without that page.
                    let end2=mv.target & (TARGET_BOTH|TARGET_FOES_AND_ALLY)==0;
                    self.native_skip_move_pass(end2);continue;
                }
                if self.has_sub(foe_side, target) {
                    self.native_move_flag(0x20);
                    self.messages
                        .push(format!("{def_name}'s SUBSTITUTE blocked the status!"));
                    self.commit_native_move_pass();continue;
                }
                // The move's own accuracy roll, per target (the ROM re-runs
                // the whole effect script for each one — TEETER_DANCE's
                // `accuracycheck` sits inside the loop, :2578).
                {
                    let a = self.battler(action.side, action.slot);
                    let d = self.battler(foe_side, target);
                    let acc = accuracy_eff(mv.accuracy, a.stages.accuracy, d.stages.evasion);
                    if !self.sure_hit(action,foe_side,target) && (self.battler(foe_side,target).semi_move().is_some() || !move_hits(acc, self.rng.next(100))) {
                        self.native_move_flag(0x21);
                        self.messages
                            .push(format!("{actor_name}'s attack missed!"));
                        self.commit_native_move_pass();continue;
                    }
                }
                let (immune, type_immune, powder_block, statused, same_status) = {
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
                    let type_immune=firered_data::battle::status_immune(dex,None,&d.mon.type_ids,st) || chart_zero;
                    let same_status=match st {
                        StatusCondition::Poison=>matches!(d.status,StatusCondition::Poison),
                        StatusCondition::Sleep(_)=>matches!(d.status,StatusCondition::Sleep(_)),
                        StatusCondition::Confusion(_)=>d.confusion>0,
                        _=>d.status==st,
                    };
                    (immune || chart_zero, type_immune, powder && is_grass, statused,same_status)
                };
                if immune || powder_block {
                    if type_immune || powder_block {self.native_move_flag(8);}
                    self.messages
                        .push(format!("It doesn't affect {def_name}..."));
                    self.commit_native_move_pass();continue;
                }
                if statused {
                    if !same_status {self.native_move_flag(0x20);}
                    self.messages
                        .push(format!("But it failed! {def_name} is already statused!"));
                    self.commit_native_move_pass();continue;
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
                    self.commit_native_move_pass();continue;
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
                        dex, false,
                        foe_side,
                        target,
                        action.side,
                        action.slot,
                        &st,
                    );
                }
                self.commit_native_move_pass();
            }
            return;
        }

        // SNATCH: arm the steal for this turn.
        if action.move_name == "SNATCH" {
            let last=self.turn_last;
            let b = self.battler_mut(action.side, action.slot);
            if !b.snatch && !last {
                b.snatch = true;
                let name = b.mon.display_name().to_string();
                self.messages
                    .push(format!("{name} shrouded itself in SNATCH!"));
            } else {
                self.native_but_it_failed();
            }
            return;
        }
        // MAGIC_COAT: arm the deflect for this turn.
        if action.move_name == "MAGIC_COAT" {
            let last=self.turn_last;
            let b = self.battler_mut(action.side, action.slot);
            if !b.magic_coat && !last {
                b.magic_coat = true;
                let name = b.mon.display_name().to_string();
                self.messages
                    .push(format!("{name} shrouded itself in MAGIC_COAT!"));
            } else {
                self.native_but_it_failed();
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
                .and_then(|n| d.mon.moves.iter().enumerate().find(|(_, (m, _))| m == n))
                .map(|(pos,(name,pp))|(pos,name.clone(),*pp));
            let free = d.encored.is_none();
            match found {
                Some((pos, name, pp)) if free && pp > 0 => {
                    let turns = 3 + self.rng.next(4) as u8;
                    let owner = self.battler_mut(tgt_side, target);
                    owner.encored = Some((name, turns));
                    owner.encore_pos = pos as u8;
                    owner.encore_timer_start = turns;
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
        // starts at 3..6 internally; the first residual decrements it before
        // damage, giving 2..5 damaging residuals and a final release tick.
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
            self.strike(dex, chart, action, foe_side, target, mv, false);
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
                    if one_target {
                        self.pick_target(action,mv).into_iter().collect()
                    } else if mv.target & firered_data::pokedex::TARGET_BOTH != 0 {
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
                    if skipped_first_target == Some((t_side, target)) && skipped_first_move == action.move_name { continue; }
                    self.native_target_pass(action,(t_side,target),mv.type_id);
                    if self.soundproof_blocks(t_side, target, &action.move_name) {
                        self.soundproof_message(t_side, target, &action.move_name);
                        self.commit_native_move_pass();continue;
                    }
                    let defender = self.battler(t_side, target);
                    if defender.protected && mv.protect_affected {
                        let caption=format!("{} protected itself!", defender.mon.display_name());
                        self.native_accuracy_missed((t_side,target),1);self.messages.push(caption);
                        self.commit_native_move_pass();continue;
                    }
                    let actor = self.battler(action.side, action.slot);
                    let sure_hit = defender.always_hit > 0
                        && defender.sure_hit_by == Some((action.side, action.slot));
                    let chance = firered_data::battle::status_accuracy(&actor.mon, actor.stages.accuracy,
                        &defender.mon, defender.stages.evasion, defender.foresight, self.eff_weather(),
                        mv.accuracy, is_physical_type(mv));
                    let semi_hidden = defender.semi_move().is_some();
                    if !sure_hit && (!move_hits(chance, self.rng.next(100)) || semi_hidden) {
                        self.native_accuracy_missed((t_side,target),1);self.messages.push(format!("{actor_name}'s attack missed!"));
                        self.commit_native_move_pass();continue;
                    }
                    let checkpoint = self.animation_checkpoint();
                    let before = self.battler(t_side,target).stages;
                    for (kind, delta) in &changes {
                        self.lower_stage(t_side, target, *kind, *delta);
                    }
                    if self.battler(t_side,target).stages != before {
                        self.queue_move_animation_at(action,t_side,target,mv,checkpoint);
                    }
                    self.commit_native_move_pass();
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
    }
