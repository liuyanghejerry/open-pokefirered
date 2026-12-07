//! Strike for single battles and field menus.

use super::*;

// One side's move execution: the volatile-gate prologue
// (immobility rolls + decomp atkCanceller), then the effect.
// `rebound` is the snatched/bounced replay channel: the armed
// side executes the move in the user's place, skipping the
// completed prologue and PP payment while preserving MoveEnd (decomp
// BattleScript_SnatchedMove / BattleScript_MagicCoatBounce with
// swapattackerwithtarget / setmagiccoattarget).
pub(super) struct HitSeries { pub(super) index: u16, pub(super) count: u16, pub(super) entered: bool, pub(super) bell_record: u16 }

pub(super) fn finish_explosion(b: &mut Battle, pokedex: &Pokedex, steps: &mut Vec<Step>, start: usize) {
    let Some(actor) = steps[start..].iter().find_map(|s| {
        if let Step::ExplosionHpZero { is_player } = s { Some(*is_player) } else { None }
    }) else { return };
    // Target's tryfaintmon precedes the attacker's. Replacements and
    // team outcomes are resolved after both active HP values are known.
    let target_down = if actor { b.enemy.hp == 0 } else { b.player.hp == 0 };
    if target_down { steps.push(Step::Faint { enemy_fainted: actor }); }
    steps.push(Step::Faint { enemy_fainted: !actor });
    b.resolve_residual_faints(pokedex, [true, true], steps);
}

pub(super) fn strike_inner(b: &mut Battle, pokedex: &Pokedex, chart: &TypeChart,
    steps: &mut Vec<Step>, attacker_is_player: bool, mv_name: String, rebound: bool)
{
    strike_selected_inner(b,pokedex,chart,steps,attacker_is_player,mv_name,rebound,None);
}

pub(super) fn strike_selected_inner(b:&mut Battle,pokedex:&Pokedex,chart:&TypeChart,steps:&mut Vec<Step>,attacker_is_player:bool,mv_name:String,rebound:bool,selection:Option<native_action::SelectedAction>) {
    // RunTurnActionsFunctions (:3704-3710) dispatches FINISHED after a
    // terminal attack, before HandleAction_UseMove can select/retarget.
    // Keep deferred queue construction intact; only a dispatched action
    // may consume input or enter GetMoveTarget.
    if !b.defer_action_execution && (b.move_end_turn_stopped || steps.iter().any(|s|matches!(s,Step::End(_)|Step::ExplosionHpZero {..}))) {return;}
    let selection=if rebound {None}else {selection.or_else(||Some(b.selected_single_action(attacker_is_player,&mv_name)))};
    if b.defer_action_execution {
        steps.push(Step::ExecuteSingleAction {player:attacker_is_player,move_name:mv_name,rebound,selection});return;
    }
    let mut context=if let Some(input)=selection {
        let mut context=native_action::ActionContext::selected_input(b,attacker_is_player,mv_name,input);
        context.begin_selected_execution(b,pokedex,input);context
    } else {native_action::ActionContext::selected(b,attacker_is_player,mv_name,rebound)};
    let current_type=b.studio_moves.get(&context.current).map(|(m,_)|m.type_id)
        .or_else(||pokedex.move_(&context.current).map(|m|m.type_id)).unwrap_or(0);
    // The synchronous compatibility planner has no ActionFinished callback
    // between selected moves. Its next selection observes the same cleanup;
    // replayed moves and an interrupted switch keep their parent's markers.
    if !b.live_strike_execution && !rebound && b.pending_switch.is_none() && b.enemy_pending_switch.is_none() {
        b.native_move_marker &= !(move_end::STATUS_ABILITY_EFFECT | move_end::SYNCHRONIZE_PENDING);
    }
    b.native_single_move_begin(current_type);
    b.native_single_move_context(&context);
    strike_action_sequence(b,pokedex,chart,steps,&mut context);
}

pub(super) fn strike_action_sequence(b:&mut Battle,pokedex:&Pokedex,chart:&TypeChart,steps:&mut Vec<Step>,context:&mut native_action::ActionContext) {
    loop {
        context.activate_called();
    if b.move_end_turn_stopped || steps.iter().any(|s| matches!(s, Step::End(_) | Step::ExplosionHpZero { .. })) { return; }
    let mv_name=context.current.clone();let attacker_is_player=context.player;let rebound=context.entry==native_action::Entry::Replay;
    let Some(mv) = pokedex.move_(&mv_name).cloned() else { return };
    if b.live_strike_execution || !matches!(move_effect(&mv), MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. }) {
        let start = steps.len();
        dispatch_effect(b, pokedex, chart, steps, attacker_is_player, mv_name, rebound, None,context);
        b.native_single_move_context(context);
        if steps[start..].iter().any(|s|matches!(s,Step::ArmSinglePresent(_)|Step::AdvanceSingleMultiHit)) {return;}
        if !context.call_pending && !steps[start..].iter().any(|s|matches!(s,Step::ArmSingleDamage(_)|Step::FinishSubstituteMove(_)|Step::ResumeCalledAction(_))) {
            if !b.live_strike_execution {
                if b.single_move_end_synchronize(false) { b.single_synchronize_planned(false, steps); }
                if b.single_move_end_immunity(context) { b.single_immunity_cures_planned(steps); }
                if b.single_move_end_synchronize(true) { b.single_synchronize_planned(true, steps); }
            }
            finish_explosion(b,pokedex,steps,start);
        }
        if context.call_pending {
            context.call_pending=false;
            if b.live_strike_execution {steps.push(Step::ResumeCalledAction(Box::new(context.clone())));return;}
            continue;
        }
        if b.live_strike_execution{steps.push(Step::FinishChosenAction(Box::new(context.clone())));}else{context.finish(b);}return;
    }
    let triple = mv.effect == "EFFECT_TRIPLE_KICK";
    let started_asleep = matches!(if attacker_is_player { b.player_status } else { b.enemy_status }, StatusCondition::Sleep(_));
    let mut series = HitSeries { index: 0, count: 1, entered: false, bell_record: 0 };
    let mut landed = 0; let mut no_effect = false; let mut target_fainted = false;
    let start = steps.len();
    while series.index < series.count {
        if b.player.hp == 0 || b.enemy.hp == 0 { break; }
        if !started_asleep && matches!(if attacker_is_player { b.player_status } else { b.enemy_status }, StatusCondition::Sleep(_)) { break; }
        b.single_move_end_legacy_next_hit();
        let had_sub = if attacker_is_player { b.enemy_sub > 0 } else { b.player_sub > 0 };
        let before = steps.len();
        let before_hp = [b.player.hp, b.enemy.hp];
        let outgoing_enemy = (b.enemy.clone(), b.enemy_status, b.enemy_queue.len());
        dispatch_effect(b, pokedex, chart, steps, attacker_is_player, mv_name.clone(), rebound, Some(&mut series),context);
        if b.enemy_queue.len() < outgoing_enemy.2 {
            steps.insert(before, Step::EnemyDisplay { mon: Box::new(outgoing_enemy.0), status: outgoing_enemy.1, reset_hp: false });
        }
        let hit = steps[before..].iter().any(|s| matches!(s, Step::Attack { missed: false, eff_x10, damage, .. } if *eff_x10 > 0 && *damage > 0));
        no_effect = steps[before..].iter().any(|s| matches!(s, Step::Attack { missed: false, eff_x10: 0, .. }));
        if triple && landed > 0 && !hit && !no_effect {
            steps.truncate(before);
        } else {
            let mut after_hp = [b.player.hp, b.enemy.hp];
            for step in &steps[before..] {
                if let Step::Faint { enemy_fainted } = step { after_hp[usize::from(*enemy_fainted)] = 0; }
            }
            for step in &mut steps[before..] {
                if let Step::Attack { attacker_is_player, move_name, damage, eff_x10, missed, dyn_power } = step.clone() {
                    *step = Step::MultiAttack { attacker_is_player, move_name, damage, eff_x10, missed, dyn_power,
                        first: series.index == 0, remaining:(series.count-series.index).min(255) as u8, before_hp, after_hp };
                }
            }
        }
        if !hit { break; }
        landed += 1; series.index += 1;
        target_fainted = steps[before..].iter().any(|s| matches!(s, Step::Faint { enemy_fainted } if *enemy_fainted == attacker_is_player));
        if target_fainted || steps[before..].iter().any(|s| matches!(s, Step::Faint { .. } | Step::End(_))) { break; }
        if !had_sub && (if attacker_is_player { b.enemy_endure && b.enemy.hp == 1 } else { b.player_endure && b.player.hp == 1 }) { break; }
    }
    let actor_alive = if attacker_is_player { b.player.hp > 0 } else { b.enemy.hp > 0 };
    if landed > 0 && !no_effect && actor_alive {
        let at = steps[start..].iter().position(|s| matches!(s, Step::Faint { .. }))
            .map(|n| start + n).unwrap_or(steps.len());
        steps.insert(at, Step::ShowText(format!("Hit {landed} time(s)!")));
        let result = steps[start..at].iter().rev().find_map(|s| {
            if let Step::MultiAttack { eff_x10, .. } = s { Some(*eff_x10) } else { None }
        });
        if let Some(line) = match result {
            Some(n) if n > 0 && n < 10 => Some("It's not very effective…"),
            Some(n) if n > 10 => Some("It's super effective!"),
            _ => None,
        } {
            steps.insert(at, Step::ShowText(line.into()));
        }
    }
    b.single_move_end_legacy_restart();
    if series.entered {
        let roll = b.rng.next(100);
        if let MoveEffect::MultiHitStatus { status, chance, .. } = move_effect(&mv) {
            let (actor, target, target_status, sub, safe) = if attacker_is_player {
                (&b.player, &b.enemy, b.enemy_status, b.enemy_sub, b.enemy_safeguard)
            } else { (&b.enemy, &b.player, b.player_status, b.player_sub, b.player_safeguard) };
            let chance = chance as u32 * abilities::secondary_chance_percent(actor.ability.as_deref()) / 100;
            if landed > 0 && !no_effect && !target_fainted && roll <= chance
                && target.hp > 0 && target_status.is_none() && sub == 0 && safe == 0
                && !abilities::blocks_secondary(target.ability.as_deref())
                && !firered_data::status_immune(pokedex, target.ability.as_deref(), &target.type_ids, status)
            {
                if attacker_is_player { b.enemy_status = status; } else { b.player_status = status; }
                steps.push(Step::StatusInflict { is_player_target: !attacker_is_player, status });
                b.record_single_status_effect(status, false);
            }
        }
    }
    if !b.live_strike_execution {
        if b.single_move_end_synchronize(false) { b.single_synchronize_planned(false, steps); }
        if b.single_move_end_immunity(context) { b.single_immunity_cures_planned(steps); }
        if b.single_move_end_synchronize(true) { b.single_synchronize_planned(true, steps); }
    }
        finish_explosion(b, pokedex, steps, start);
    if b.live_strike_execution{steps.push(Step::FinishChosenAction(Box::new(context.clone())));}else{context.finish(b);}return;
    }
}

pub(super) fn apply_single_damage_tail(b:&mut Battle,pokedex:&Pokedex,steps:&mut Vec<Step>,prepared:SinglePreparedDamage,mut series:Option<&mut HitSeries>) {
    let SinglePreparedDamage {attacker_is_player,mv_name,mv,mv_use,mv_dmg_class,damage,eff_x10,missed,
        pending_confusion,pending_flinch,flinch_focus_band,mut ohko_results,exploding,mut target_faint_announced,pre_faint_committed,data_committed,before_hp,before_sub,pursuit_switch,..}=prepared;
    // Legacy multi-hit planning still executes case 9 inside each hit.
    // Ordinary live strikes now let MoveEnd own it, after changedItems.
    let deferred_attacker_item = pre_faint_committed && series.is_none();
    if !deferred_attacker_item && !pursuit_switch {
        if let Some(pass) = &mut b.single_move_end { pass.attacker_item_done = true; }
    }
    // A type-immune hit still reaches datahpupdate; an accuracy miss jumps
    // directly to MoveEnd and must not write this sentinel.
    if !missed && eff_x10 == 0 {
        let bank = &mut b.single_move_registers.special[usize::from(attacker_is_player)];
        if bank.first_damage == 0 { bank.first_damage = 0xFFFF; }
    }
    if !missed && eff_x10 > 0 && damage > 0 {
        if attacker_is_player {
            // `Cmd_datahpupdate`'s substitute branch
            // (battle_script_commands.c:1763-1785) never touches
            // `gTakenDmg`: a hit the doll ate does not feed a BIDE
            // counter, even when the doll breaks on it. Captured here
            // because the branch below can zero `enemy_sub`.
            let enemy_had_sub=if data_committed {before_sub>0}else{b.enemy_sub>0};
            let enemy_sub_before=if data_committed {before_sub}else{b.enemy_sub};
            let enemy_hp_before=if data_committed {before_hp}else{b.enemy.hp};
            if !data_committed {
            let enemy_had_sub = b.enemy_sub > 0;
            let enemy_sub_before = b.enemy_sub;
            let enemy_hp_before = b.enemy.hp;
            if b.enemy_sub > 0 {
                let take = damage.min(b.enemy_sub);
                b.enemy_sub -= take;
                if b.enemy_sub == 0 {
                    steps.push(Step::PlayLabelAnim {label:"General_SubstituteFade",attacker_is_player:false,target_is_player:false,controller_behind_substitute:true});
                    steps.push(Step::ShowText("The substitute vanished!".into()));
                }
            } else {
                // FALSE_SWIPE: never knocks the target out (skipped
                // against a substitute, decomp hp-1 clamp).
                let dmg_eff = if mv.effect == "EFFECT_FALSE_SWIPE" {
                    damage.min(b.enemy.hp.saturating_sub(1))
                } else {
                    damage
                };
                if b.hp_show[1].is_none() {
                    b.hp_show[1] = Some(b.enemy.hp);
                    b.hp_hold_recoil[1] = false;
                }
                b.enemy.hp = b.enemy.hp.saturating_sub(dmg_eff);
            }
            // `Cmd_datahpupdate`'s buckets (`IS_TYPE_PHYSICAL(moveType)`
            // :1827/1841) — through the dynamic type except for
            // HIDDEN_POWER's `F_DYNAMIC_TYPE_1`.
            // Cmd_moveend owns incoming move/type history after all hit controllers.
            if b.enemy.hp == 0 && b.enemy_endure && mv.effect != "EFFECT_SUPER_FANG" {
                b.enemy.hp = 1;
                steps.push(Step::ShowText("The foe's mon endured the hit!".into()));
            }
            if b.enemy_rage && !pursuit_switch {
                b.enemy_stages.modify(StatKind::Attack, 1);
            }
            // FOCUS BAND: `Cmd_adjustnormaldamage`
            // (battle_script_commands.c:1587-1612) draws the 10%
            // (`(Random() % 100) < param`) on *every* damaging hit that
            // reaches the script — the hit above is exactly that point
            // in the sequence — and the band is **not** consumed: the
            // save clamps the blow to `hp - 1` (`MOVE_RESULT_FOE_HUNG_ON`)
            // and the item stays put.
            let enemy_band_chance = u32::from(b.enemy.held_enigma_param().unwrap_or(10));
            if mv.effect != "EFFECT_SUPER_FANG" && move_effect(&mv) != MoveEffect::Ohko
                && b.enemy.held_behavior() == Some("FOCUS_BAND")
                && flinch_focus_band.unwrap_or_else(|| b.rng.next(100) < enemy_band_chance)
                && b.enemy.hp == 0
                && b.enemy_sub == 0
            {
                b.enemy.hp = 1;
                steps.push(Step::ShowText("The FOCUS BAND saved it!".into()));
            }
            if !enemy_had_sub {
                // adjustnormaldamage/adjustsetdamage clamps survival
                // before datahpupdate adds gBattleMoveDamage to Bide.
                // A lethal hit without survival still tracks overkill,
                // unlike gHpDealt and Counter's actual HP-loss bucket.
                let tracked = if b.enemy.hp == 1 {
                    damage.min(enemy_hp_before.saturating_sub(1))
                } else { damage };
                b.bide_feed(false, tracked as u32);
                let dealt = enemy_hp_before.saturating_sub(b.enemy.hp);
                if is_physical(&mv_dmg_class) { b.enemy_took_phys = dealt; }
                else { b.enemy_took_special = dealt; }
            }
            }
            if !data_committed {
                b.single_strike_data_record(true, damage, enemy_hp_before, enemy_sub_before, is_physical(&mv_dmg_class));
            }
            if pending_confusion && !enemy_had_sub {
                if let Some(turns) = b.try_confuse(false) {
                    steps.push(Step::StatusInflict { is_player_target: false, status: StatusCondition::Confusion(turns) });
                }
            }
            b.rampage_hit_effect(true, &mv, &mv_name, true);
            if mv_name == "BOUNCE" && !pre_faint_committed {
                bounce_paralysis(b, pokedex, true, enemy_had_sub, mv.secondary_effect_chance, steps);
            }
            if let Some(certain)=pending_flinch {
                apply_flinch(b, true, enemy_had_sub, certain, steps);
            }
            if move_effect(&mv) == MoveEffect::FakeOut {
                fake_out_flinch(b, true, enemy_had_sub, steps);
            }
            // KING'S_ROCK: `HOLD_EFFECT_FLINCH` — the draw comes first
            // (`(Random() % 100) < battlerHoldEffectParam`,
            // battle_script_commands.c:2995-3007), then the gate needs
            // a living target and a `FLAG_KINGS_ROCK_AFFECTED` move
            // (the ROM's `&& gBattleMoves[gCurrentMove].flags &
            // FLAG_KINGS_ROCK_AFFECTED`).
            steps.append(&mut ohko_results);
            if !pre_faint_committed && move_effect(&mv)!=MoveEffect::Explosion {
                let dealt=if enemy_had_sub {enemy_sub_before.saturating_sub(b.enemy_sub)}
                    else {enemy_hp_before.saturating_sub(b.enemy.hp)};
                recoil_before_target_faint(b, true, &mv, dealt, steps);
                drain_before_target_faint(b, true, &mv, dealt, is_physical(&mv_dmg_class), steps);
                target_faint_announced=target_faint_before_contact(b, true, &mv_name, false, steps);
            }
            if !enemy_had_sub && enemy_hp_before>b.enemy.hp {
            if !pre_faint_committed && !pursuit_switch && b.single_move_end_synchronize(false) {
                b.single_synchronize_planned(false, steps);
            }
            if !b.single_move_end.as_ref().is_some_and(|pass| pass.contact_done) {
            // COLOR_CHANGE (battle_util.c:1966-1980): a damaging hit
            // retypes the bearer to the striking type — the *dynamic*
            // one (`gLastHitByType[target] = GET_MOVE_TYPE(...)`,
            // battle_script_commands.c:4274; the power gate stays the
            // move table's, `gBattleMoves[move].power`).
            if mv_name!="STRUGGLE" && b.enemy.hp > 0
                && abilities::color_changes_to(
                    b.enemy.ability.as_deref(),
                    mv.power,
                    mv_use.type_id,
                    &b.enemy.type_ids,
                )
            {
                b.enemy.type_ids = vec![mv_use.type_id];
                steps.push(Step::ShowText(format!(
                    "{}'s COLOR CHANGE made it the {} type!",
                    b.enemy.display_name(),
                    mv_use.move_type.strip_prefix("TYPE_").unwrap_or(&mv_use.move_type)
                )));
            }
            let actor_before = b.player.hp;
            let contact_page = steps.len();
            rough_skin_after_hit(b, true, enemy_had_sub, mv.makes_contact, steps);
            if series.is_some() && b.player.hp != actor_before {
                steps.insert(contact_page, Step::ChangeHp { enemy: false, before: actor_before, after: b.player.hp });
            }
            contact_status_after_hit(b, pokedex, true, enemy_had_sub, mv.makes_contact, steps);
            }
            if !deferred_attacker_item {
                b.single_immunity_cures_planned(steps);
                b.single_synchronize_planned(true, steps);
                b.single_move_end_legacy_abilities_done();
            }
            let authored_body_hit = !enemy_had_sub && b.enemy.hp < enemy_hp_before;
            if !enemy_had_sub && b.enemy.hp > 0 && b.enemy.hp < enemy_hp_before { b.studio_held_hit_timed(false, steps); }
            if authored_body_hit {
                steps.extend(b.authored_hit_steps(false, AbilityTrigger::DamageTaken, &mv_use, is_physical(&mv_dmg_class)));
                steps.extend(b.authored_hit_steps(true, AbilityTrigger::DamageDealt, &mv_use, is_physical(&mv_dmg_class)));
            }
            if !pursuit_switch && !deferred_attacker_item { kings_rock_flinch(b, true, enemy_had_sub, mv.kings_rock, steps); }
            }
            // SHELL_BELL: the attacker heals 1/8 of the damage dealt
            // (param 8; a zero heal rounds up to 1).
            let bell_dealt=if enemy_had_sub {enemy_sub_before.saturating_sub(b.enemy_sub)}
                else {enemy_hp_before.saturating_sub(b.enemy.hp)};
            let recorded=if let Some(s)=series.as_deref_mut() {
                if s.bell_record==0 {s.bell_record=bell_dealt;}
                s.bell_record
            } else {bell_dealt};
            let actor_before = b.player.hp;
            let heal_page = steps.len();
            if !pursuit_switch && !deferred_attacker_item && bell_dealt>0 && shell_bell_after_hit(b, true, recorded, steps) {
                if let Some(s)=series.as_deref_mut() {
                    s.bell_record=0;
                    steps.insert(heal_page, Step::ChangeHp { enemy: false, before: actor_before, after: b.player.hp });
                }
            }
            // SMELLINGSALT: cures the target's paralysis (a
            // substitute blocks the cure, decomp).
            // A live multi-hit script returns from this per-hit MoveEnd
            // before its loop's single final tryfaintmon command.
            if b.single_multi_hit.is_some() { return; }
            if mv.effect == "EFFECT_SMELLINGSALT"
                && b.enemy_sub == 0
                && matches!(b.enemy_status, StatusCondition::Paralysis)
            {
                b.enemy_status = StatusCondition::None;
            }
            // GRUDGE: the dying side zeroes the killer's move PP
            // (`sText_PkmnLostPPGrudge` names the *attacker* and the
            // move it lost, battle_message.c:242).
            steps.append(&mut ohko_results);
            if b.enemy.hp == 0 && b.enemy_grudge {
                b.enemy_grudge = false;
                if let Some((_, pp)) = b.player.moves.iter_mut().find(|(n, _)| *n == mv_name) {
                    *pp = 0;
                }
                steps.push(Step::ShowText(format!(
                    "{}'s {} lost all its PP due to the GRUDGE!",
                    b.player.display_name(),
                    move_label(&mv_name)
                )));
            }
            // DESTINY_BOND: the dying side takes the attacker too.
            if b.enemy.hp == 0 && b.enemy_destiny && !b.single_action_active() {
                b.enemy_destiny = false;
                b.player.hp = 0;
                steps.push(Step::ShowText("The foe took its attacker with it!".into()));
                steps.push(Step::Faint { enemy_fainted: false });
                if b.party.iter().skip(1).any(|m| m.hp > 0) {
                    // SPIKES: the incoming backup is billed as it lands
                    // (Cmd_switchineffects, src/battle_script_commands.c:
                    // 4961-5000) — maxHP / ((5 - layers) * 2) for the
                    // layers the foe laid; the line follows the send-out,
                    // as `switchineffects` comes after the switch-in
                    // string (data/battle_scripts_1.s:2878-2884).
                    // `tryfaintmon_spikes` then walks the bench
                    // (data/battle_scripts_1.s:3341-3390): one the bill
                    // kills faints on the spot
                    // (`BattleScript_SpikesOnTargetFainted` →
                    // `BattleScript_HandleFaintedMon`) and the next
                    // standing mon is billed in turn. A killed
                    // replacement is billed but never sent out — its
                    // own faint still runs where it drops, named off
                    // the step (`Step::FaintNamed`).
                    let chain = b.backup_spikes_chain(pokedex);
                    let (doomed, survivor) = chain.split_at(chain.len().saturating_sub(1));
                    for (name, species, i, dmg, _) in doomed {
                        if *dmg > 0 {
                            steps.push(Step::ShowText(format!(
                                "{} is hurt by SPIKES!",
                                b.party[*i].display_name()
                            )));
                        }
                        // The same `tryfaintmon` beat the foe's walk
                        // gets (`tryfaintmon BS_FAINTED` runs
                        // `BattleScript_FaintTarget` on either side,
                        // data/battle_scripts_1.s:3376-3384), ahead of
                        // the switch-out prompt and the send-out.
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
                        // The walk ran dry: the last entry died on its
                        // own bill too, so it still gets the pass every
                        // walked mon before it gets
                        // (`BattleScript_SpikesOnFaintedBattler`,
                        // data/battle_scripts_1.s:3371-3390) — hurt
                        // line, then `tryfaintmon` — and only then the
                        // loss.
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
            }
            if b.enemy.hp == 0 && !exploding && !b.defer_single_faint(true, !target_faint_announced, steps) {
                b.note_enemy_fainted();
                if !target_faint_announced {steps.push(Step::Faint { enemy_fainted: true });}
                // `Cmd_getexp` runs at the faint, inside the battle (M824).
                steps.extend(b.grant_faint_exp(pokedex));
                if b.is_trainer && !b.enemy_queue.is_empty() {
                    // SPIKES: the fresh switch-in is billed on the way
                    // in (Cmd_switchineffects,
                    // src/battle_script_commands.c:4961-5000), and
                    // `tryfaintmon_spikes` walks the trainer's queue
                    // behind it (data/battle_scripts_1.s:3365-3370): a
                    // mon the bill kills never takes the field — its own
                    // `tryfaintmon` beat still runs where it drops, and
                    // its `getexp` pays (:3365-3390) — and the next one
                    // is billed in turn. The survivor's line lands after
                    // the send-out, as the script's `switchineffects`
                    // follows the switch-in string
                    // (data/battle_scripts_1.s:2878-2884).
                    let chain = b.enemy_spikes_chain(pokedex);
                    let (doomed, survivor) =
                        chain.split_at(chain.len().saturating_sub(1));
                    for (name, species, dmg, _, exp) in doomed {
                        if *dmg > 0 {
                            // The row's own prefix (sText_FoePkmnPrefix,
                            // src/battle_message.c:413).
                            steps.push(Step::ShowText(format!(
                                "Foe {name} is hurt by SPIKES!"
                            )));
                        }
                        // A doomed entry is one the bill killed, so it
                        // gets its own faint beat — `Step::FaintNamed`
                        // carries the name and species the active
                        // battler would have misnamed.
                        steps.push(Step::FaintNamed {
                            is_player: false,
                            name: format!("Foe {name}"),
                            species: species.clone(),
                        });
                        steps.extend(exp.iter().cloned());
                    }
                    if let Some((name, _, dmg, false, _)) = survivor.first() {
                        #[cfg(test)]
                        if let Some(hp) = b.weaken_to {
                            b.enemy.hp = hp.max(1);
                        }
                        steps.push(Step::EnemyDisplay { mon: Box::new(b.enemy.clone()), status: b.enemy_status, reset_hp: true });
                        steps.push(Step::ShowText(format!(
                            "{} sent out {}!",
                            b.trainer_name, name
                        )));
                        if *dmg > 0 {
                            let foe = b.foe_name();
                            steps.push(Step::ShowText(format!("{foe} is hurt by SPIKES!")));
                        } else {
                            // The spikes branch returns before the
                            // battler's own ON_SWITCHIN ability
                            // (battle_script_commands.c:5014-5016).
                            for line in b.switchin_lines(false) {
                                steps.push(Step::ShowText(line));
                            }
                        }
                    } else {
                        // The queue ran out on the spikes: the last mon
                        // died on its bill too, so its hurt line prints
                        // before its own `tryfaintmon` and `getexp` like
                        // every other walked mon's
                        // (`BattleScript_SpikesOnFaintedBattler` →
                        // `BattleScript_PrintHurtBySpikes`,
                        // data/battle_scripts_1.s:3371-3390) — and the
                        // trainer is done.
                        for (name, species, dmg, _, exp) in survivor {
                            if *dmg > 0 {
                                // The row's own prefix (sText_FoePkmnPrefix,
                                // src/battle_message.c:413).
                                steps.push(Step::ShowText(format!(
                                    "Foe {name} is hurt by SPIKES!"
                                )));
                            }
                            steps.push(Step::FaintNamed {
                                is_player: false,
                                name: format!("Foe {name}"),
                                species: species.clone(),
                            });
                            steps.extend(exp.iter().cloned());
                        }
                        steps.push(Step::End(BattleOutcome::Won));
                    }
                } else {
                    steps.push(Step::End(BattleOutcome::Won));
                }
            }
        } else {
            // Same substitute rule as the player-strikes branch above:
            // `Cmd_datahpupdate`'s doll branch never feeds `gTakenDmg`.
            let player_had_sub=if data_committed {before_sub>0}else{b.player_sub>0};
            let player_sub_before=if data_committed {before_sub}else{b.player_sub};
            let player_hp_before=if data_committed {before_hp}else{b.player.hp};
            if !data_committed {
            let player_had_sub = b.player_sub > 0;
            let player_sub_before = b.player_sub;
            let player_hp_before = b.player.hp;
            if b.player_sub > 0 {
                let take = damage.min(b.player_sub);
                b.player_sub -= take;
                if b.player_sub == 0 {
                    steps.push(Step::PlayLabelAnim {label:"General_SubstituteFade",attacker_is_player:true,target_is_player:true,controller_behind_substitute:true});
                    steps.push(Step::ShowText("The substitute vanished!".into()));
                }
            } else {
                let dmg_eff = if mv.effect == "EFFECT_FALSE_SWIPE" {
                    damage.min(b.player.hp.saturating_sub(1))
                } else {
                    damage
                };
                if b.hp_show[0].is_none() {
                    b.hp_show[0] = Some(b.player.hp);
                    b.hp_hold_recoil[0] = false;
                }
                b.player.hp = b.player.hp.saturating_sub(dmg_eff);
            }
            // Cmd_moveend owns incoming move/type history after all hit controllers.
            if b.player.hp == 0 && b.player_endure && mv.effect != "EFFECT_SUPER_FANG" {
                b.player.hp = 1;
                steps.push(Step::ShowText("The foe's mon endured the hit!".into()));
            }
            if b.player_rage && !pursuit_switch {
                b.player_stages.modify(StatKind::Attack, 1);
            }
            // FOCUS BAND, player side: same `Cmd_adjustnormaldamage`
            // draw (battle_script_commands.c:1587-1612) — one roll per
            // damaging hit, no consumption.
            let player_band_chance = u32::from(b.player.held_enigma_param().unwrap_or(10));
            if mv.effect != "EFFECT_SUPER_FANG" && move_effect(&mv) != MoveEffect::Ohko
                && b.player.held_behavior() == Some("FOCUS_BAND")
                && flinch_focus_band.unwrap_or_else(|| b.rng.next(100) < player_band_chance)
                && b.player.hp == 0
                && b.player_sub == 0
            {
                b.player.hp = 1;
                steps.push(Step::ShowText("The FOCUS BAND saved it!".into()));
            }
            if !player_had_sub {
                // adjustnormaldamage/adjustsetdamage clamps survival
                // before datahpupdate adds gBattleMoveDamage to Bide.
                // A lethal hit without survival still tracks overkill,
                // unlike gHpDealt and Counter's actual HP-loss bucket.
                let tracked = if b.player.hp == 1 {
                    damage.min(player_hp_before.saturating_sub(1))
                } else { damage };
                b.bide_feed(true, tracked as u32);
                let dealt = player_hp_before.saturating_sub(b.player.hp);
                if is_physical(&mv_dmg_class) { b.player_took_phys = dealt; }
                else { b.player_took_special = dealt; }
            }
            }
            if !data_committed {
                b.single_strike_data_record(false, damage, player_hp_before, player_sub_before, is_physical(&mv_dmg_class));
            }
            if pending_confusion && !player_had_sub {
                if let Some(turns) = b.try_confuse(true) {
                    steps.push(Step::StatusInflict { is_player_target: true, status: StatusCondition::Confusion(turns) });
                }
            }
            b.rampage_hit_effect(false, &mv, &mv_name, true);
            if mv_name == "BOUNCE" && !pre_faint_committed {
                bounce_paralysis(b, pokedex, false, player_had_sub, mv.secondary_effect_chance, steps);
            }
            if let Some(certain)=pending_flinch {
                apply_flinch(b, false, player_had_sub, certain, steps);
            }
            if move_effect(&mv) == MoveEffect::FakeOut {
                fake_out_flinch(b, false, player_had_sub, steps);
            }
            // KING'S_ROCK / SHELL_BELL, defender side (see above).
            steps.append(&mut ohko_results);
            if !pre_faint_committed && move_effect(&mv)!=MoveEffect::Explosion {
                let dealt=if player_had_sub {player_sub_before.saturating_sub(b.player_sub)}
                    else {player_hp_before.saturating_sub(b.player.hp)};
                recoil_before_target_faint(b, false, &mv, dealt, steps);
                drain_before_target_faint(b, false, &mv, dealt, is_physical(&mv_dmg_class), steps);
                target_faint_announced=target_faint_before_contact(b, false, &mv_name, false, steps);
            }
            if !player_had_sub && player_hp_before>b.player.hp {
            if !pre_faint_committed && !pursuit_switch && b.single_move_end_synchronize(false) {
                b.single_synchronize_planned(false, steps);
            }
            if !b.single_move_end.as_ref().is_some_and(|pass| pass.contact_done) {
            // COLOR_CHANGE (battle_util.c:1966-1980) — the dynamic
            // striking type, as on the player's side above.
            if mv_name!="STRUGGLE" && b.player.hp > 0
                && abilities::color_changes_to(
                    b.player.ability.as_deref(),
                    mv.power,
                    mv_use.type_id,
                    &b.player.type_ids,
                )
            {
                b.player.type_ids = vec![mv_use.type_id];
                steps.push(Step::ShowText(format!(
                    "{}'s COLOR CHANGE made it the {} type!",
                    b.player.display_name(),
                    mv_use.move_type.strip_prefix("TYPE_").unwrap_or(&mv_use.move_type)
                )));
            }
            let actor_before = b.enemy.hp;
            let contact_page = steps.len();
            rough_skin_after_hit(b, false, player_had_sub, mv.makes_contact, steps);
            if series.is_some() && b.enemy.hp != actor_before {
                steps.insert(contact_page, Step::ChangeHp { enemy: true, before: actor_before, after: b.enemy.hp });
            }
            contact_status_after_hit(b, pokedex, false, player_had_sub, mv.makes_contact, steps);
            }
            if !deferred_attacker_item {
                b.single_immunity_cures_planned(steps);
                b.single_synchronize_planned(true, steps);
                b.single_move_end_legacy_abilities_done();
            }
            let authored_body_hit = !player_had_sub && b.player.hp < player_hp_before;
            if !player_had_sub && b.player.hp > 0 && b.player.hp < player_hp_before { b.studio_held_hit_timed(true, steps); }
            if authored_body_hit {
                steps.extend(b.authored_hit_steps(true, AbilityTrigger::DamageTaken, &mv_use, is_physical(&mv_dmg_class)));
                steps.extend(b.authored_hit_steps(false, AbilityTrigger::DamageDealt, &mv_use, is_physical(&mv_dmg_class)));
            }
            if !pursuit_switch && !deferred_attacker_item { kings_rock_flinch(b, false, player_had_sub, mv.kings_rock, steps); }
            }
            let bell_dealt=if player_had_sub {player_sub_before.saturating_sub(b.player_sub)}
                else {player_hp_before.saturating_sub(b.player.hp)};
            let recorded=if let Some(s)=series.as_deref_mut() {
                if s.bell_record==0 {s.bell_record=bell_dealt;}
                s.bell_record
            } else {bell_dealt};
            let actor_before = b.enemy.hp;
            let heal_page = steps.len();
            if !pursuit_switch && !deferred_attacker_item && bell_dealt>0 && shell_bell_after_hit(b, false, recorded, steps) {
                if let Some(s)=series.as_deref_mut() {
                    s.bell_record=0;
                    steps.insert(heal_page, Step::ChangeHp { enemy: true, before: actor_before, after: b.enemy.hp });
                }
            }
            if b.single_multi_hit.is_some() { return; }
            if mv.effect == "EFFECT_SMELLINGSALT"
                && b.player_sub == 0
                && matches!(b.player_status, StatusCondition::Paralysis)
            {
                b.player_status = StatusCondition::None;
            }
            steps.append(&mut ohko_results);
            if b.player.hp == 0 && b.player_grudge {
                b.player_grudge = false;
                if let Some((_, pp)) = b.enemy.moves.iter_mut().find(|(n, _)| *n == mv_name) {
                    *pp = 0;
                }
                steps.push(Step::ShowText(format!(
                    "{}'s {} lost all its PP due to the GRUDGE!",
                    b.foe_name(),
                    move_label(&mv_name)
                )));
            }
            if b.player.hp == 0 && b.player_destiny && !b.single_action_active() {
                b.player_destiny = false;
                b.enemy.hp = 0;
                steps.push(Step::ShowText("The player's mon took its attacker with it!".into()));
                b.note_enemy_fainted();
                steps.push(Step::Faint { enemy_fainted: true });
                // `Cmd_getexp` runs at the faint, inside the battle (M824).
                steps.extend(b.grant_faint_exp(pokedex));
                steps.push(Step::End(BattleOutcome::Won));
            }
            if b.player.hp == 0 && !exploding && !b.defer_single_faint(false, !target_faint_announced, steps) {
                if !target_faint_announced {steps.push(Step::Faint { enemy_fainted: false });}
                // A healthy backup takes over instead of a whiteout
                // (FRLG: the next party mon is sent out).
                if b.party.iter().skip(1).any(|m| m.hp > 0) {
                    // SPIKES: the incoming backup is billed as it lands
                    // (Cmd_switchineffects, src/battle_script_commands.c:
                    // 4961-5000) — maxHP / ((5 - layers) * 2) for the
                    // layers the foe laid; the line follows the send-out,
                    // as `switchineffects` comes after the switch-in
                    // string (data/battle_scripts_1.s:2878-2884).
                    // `tryfaintmon_spikes` then walks the bench
                    // (data/battle_scripts_1.s:3341-3390): one the bill
                    // kills faints on the spot
                    // (`BattleScript_SpikesOnTargetFainted` →
                    // `BattleScript_HandleFaintedMon`) and the next
                    // standing mon is billed in turn. A killed
                    // replacement is billed but never sent out — its
                    // own faint still runs where it drops, named off
                    // the step (`Step::FaintNamed`).
                    let chain = b.backup_spikes_chain(pokedex);
                    let (doomed, survivor) = chain.split_at(chain.len().saturating_sub(1));
                    for (name, species, i, dmg, _) in doomed {
                        if *dmg > 0 {
                            steps.push(Step::ShowText(format!(
                                "{} is hurt by SPIKES!",
                                b.party[*i].display_name()
                            )));
                        }
                        // The same `tryfaintmon` beat the foe's walk
                        // gets (`tryfaintmon BS_FAINTED` runs
                        // `BattleScript_FaintTarget` on either side,
                        // data/battle_scripts_1.s:3376-3384), ahead of
                        // the switch-out prompt and the send-out.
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
                        // The walk ran dry: the last entry died on its
                        // own bill too, so it still gets the pass every
                        // walked mon before it gets
                        // (`BattleScript_SpikesOnFaintedBattler`,
                        // data/battle_scripts_1.s:3371-3390) — hurt
                        // line, then `tryfaintmon` — and only then the
                        // loss.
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
            }
        }
        if matches!(move_effect(&mv), MoveEffect::Recharge) {
            if attacker_is_player {
                b.player_recharging = true;
                b.player_recharge_move=Some(mv_name.clone());
            } else {
                b.enemy_recharging = true;
                b.enemy_recharge_move=Some(mv_name.clone());
            }
        }
        if !matches!(move_effect(&mv), MoveEffect::Rollout) && attacker_is_player {
            b.rollout_count = 0;
        } else if !matches!(move_effect(&mv), MoveEffect::Rollout) {
            b.enemy_rollout_count = 0;
        }

    }
    // A successful hp-1 OHKO at one HP still has a result message,
    // although there is no positive damage application above.
    steps.append(&mut ohko_results);
}

pub(super) fn apply_single_riders(b:&mut Battle,pokedex:&Pokedex,attacker_is_player:bool,mv_name:String,
    mv:firered_data::MoveData,mv_use:firered_data::MoveData,mv_dmg_class:firered_data::MoveData,e:u16,
    riders:&mut Vec<Step>,mut pending_flinch:Option<bool>,mut pending_confusion:bool,
    mut flinch_focus_band:Option<bool>,live:bool,had_sub:bool)->(Option<bool>,bool,Option<bool>) {
    let def_mon=if attacker_is_player {b.enemy.clone()}else{b.player.clone()};
    // Sleep-hit is the port's terrain rewrite for Secret Power, not a native
    // EFFECT_* table entry. Its script still executes seteffectwithchance.
    let (uses_chance,certain,has_effect)=if mv.effect == "EFFECT_SLEEP_HIT" {(true,false,true)}
        else {crate::single_effect_meta::flags(&mv.effect)};
    let percent=u32::from(mv.secondary_effect_chance)*abilities::secondary_chance_percent(if attacker_is_player {b.player.ability.as_deref()}else{b.enemy.ability.as_deref()})/100;
    let (passed,effect_certain)=if live&&uses_chance {crate::single_effect_meta::decision(percent,certain,has_effect,false,||b.rng.next(100))}else{(true,certain)};
    if b.pokedude.is_some() && attacker_is_player && mv.effect != "EFFECT_SLEEP_HIT" {
        return (None,false,flinch_focus_band);
    }
    let target_allowed=!live || def_mon.hp>0 && !had_sub;
                // Survival's draw precedes seteffectwithchance, which
                // precedes move-end contact draws. Defer only the effect
                // until the real HP/substitute update below.
                let flinch_percent=if mv_name=="SKY_ATTACK" {Some(mv.secondary_effect_chance)}
                    else if let MoveEffect::FlinchHit {chance}=move_effect(&mv) {Some(chance)} else {None};
                if let Some(chance)=flinch_percent {
                    if !live && def_mon.held_behavior()==Some("FOCUS_BAND") {
                        let band_chance=u32::from(def_mon.held_enigma_param().unwrap_or(10));
                        flinch_focus_band=Some(b.rng.next(100)<band_chance);
                    }
                    pending_flinch=if live {passed.then_some(effect_certain)}else{flinch_chance(b,attacker_is_player,chance)};
                }
        // MOVEEND_DEFROST (`Cmd_moveend`'s defrosting check,
        // battle_script_commands.c:4099-4117): the frozen *target*
        // thaws when the strike that damaged it was FIRE — the check
        // is on `moveType` (`GET_MOVE_TYPE` :4080), i.e. the dynamic
        // type — **and** on `gSpecialStatuses[target].specialDmg`
        // (:4104), the bucket `Cmd_datahpupdate` fills from that same
        // `moveType` with its `F_DYNAMIC_TYPE_1` exception. A fire
        // HIDDEN_POWER therefore books as NORMAL/physical and never
        // thaws; a fire WEATHER_BALL does. (The user's own
        // `EFFECT_THAW_HIT` self-thaw is the attack-canceller's
        // CANCELLER_THAW, `battle_util.c:1513-1524`.)
                if !live && mv_use.move_type == "TYPE_FIRE"
                    && e > 0
                    && !is_physical(&mv_dmg_class)
                {
                    if attacker_is_player {
                        if matches!(b.enemy_status, StatusCondition::Freeze) {
                            b.enemy_status = StatusCondition::None;
                            riders.push(Step::ShowText("It thawed the foe!".into()));
                        }
                    } else if matches!(b.player_status, StatusCondition::Freeze) {
                        b.player_status = StatusCondition::None;
                        riders.push(Step::ShowText("It thawed the foe!".into()));
                    }
                }
                // Rider effects.
                match move_effect(&mv) {
                    MoveEffect::StatusHit { status: StatusCondition::Confusion(_), chance } if e > 0 => {
                        if !live && def_mon.held_behavior() == Some("FOCUS_BAND") {
                            let band_chance = u32::from(def_mon.held_enigma_param().unwrap_or(10));
                            flinch_focus_band = Some(b.rng.next(100) < band_chance);
                        }
                        let fires = if live {passed && target_allowed}else{flinch_chance(b, attacker_is_player, chance).is_some()};
                        let safeguard = if attacker_is_player { b.enemy_safeguard > 0 } else { b.player_safeguard > 0 };
                        pending_confusion = fires && !safeguard && !abilities::blocks_secondary(def_mon.ability.as_deref());
                    }
                    effect @ (MoveEffect::StatusHit { .. } | MoveEffect::TriAttack { .. }) if e > 0 => {
                        let (effect, chance) = match effect {
                            MoveEffect::StatusHit { status, chance } => (
                                status_effect::Effect::from_status(status, mv.effect == "EFFECT_POISON_FANG").unwrap(), chance),
                            MoveEffect::TriAttack { chance } => (status_effect::Effect::TriAttack, chance),
                            _ => unreachable!(),
                        };
                        // Even rejected effects consume the chance draw. Tri
                        // Attack's second draw belongs inside SetMoveEffect.
                        let admitted = if live { passed.then_some(effect_certain) }
                            else { flinch_chance(b, attacker_is_player, chance) };
                        if let Some(certain) = admitted {
                            let change = b.apply_single_major_status(effect, false, certain, false, had_sub);
                            b.queue_single_status(change, live, riders);
                        }
                    }
                    MoveEffect::TrapHit { chance } if e > 0 && target_allowed && if live {passed}else{secondary_fires(b, attacker_is_player, chance, 1)} => {
                        let (trapped, wrap_move) = if attacker_is_player {
                            (&mut b.enemy_trapped, &mut b.enemy_wrap_move)
                        } else {
                            (&mut b.player_trapped, &mut b.player_wrap_move)
                        };
                        if *trapped == 0 {
                            // FRLG: (Random() & 3) + 3 → 3-6 turns
                            // (battle_script_commands.c:2490).
                            *trapped = 3 + b.rng.next(4) as u8;
                            *wrap_move = Some(mv_name.clone());
                            riders.push(Step::ShowText("The target was trapped!".into()));
                        }
                    }
                    MoveEffect::StatUpHit { stat, stages } if e > 0 && (!live || passed) => {
                        let (stages_self, is_player_self) = if attacker_is_player {
                            (&mut b.player_stages, true)
                        } else {
                            (&mut b.enemy_stages, false)
                        };
                        stages_self.modify(stat, stages);
                        riders.push(Step::StatChange {
                            is_player_target: is_player_self,
                            text: format!("{} rose!", stat_label(stat)),
                        });
                    }
                    MoveEffect::AllStatUpHit if e > 0 && (!live || passed) => {
                        for stat in [StatKind::Attack, StatKind::Defense, StatKind::Speed, StatKind::SpAtk, StatKind::SpDef] {
                            if attacker_is_player {
                                b.player_stages.modify(stat, 1);
                            } else {
                                b.enemy_stages.modify(stat, 1);
                            }
                        }
                        riders.push(Step::ShowText("All stats rose!".into()));
                    }
                    MoveEffect::SelfSpAtkDown2 if e > 0 => {
                        let (stages_self, is_player_self) = if attacker_is_player {
                            (&mut b.player_stages, true)
                        } else {
                            (&mut b.enemy_stages, false)
                        };
                        stages_self.modify(StatKind::SpAtk, -2);
                        riders.push(Step::StatChange {
                            is_player_target: is_player_self,
                            text: "Sp. Atk harshly fell!".into(),
                        });
                    }
                    MoveEffect::SelfAtkDefDown if e > 0 => {
                        let (stages_self, is_player_self) = if attacker_is_player {
                            (&mut b.player_stages, true)
                        } else {
                            (&mut b.enemy_stages, false)
                        };
                        stages_self.modify(StatKind::Attack, -1);
                        stages_self.modify(StatKind::Defense, -1);
                        riders.push(Step::StatChange {
                            is_player_target: is_player_self,
                            text: "Its Attack and Defense fell!".into(),
                        });
                    }
                    MoveEffect::RapidSpin if e > 0 => {
                        riders.extend(b.rapid_spin_free(attacker_is_player));
                    }
                    MoveEffect::BrickBreak => {}
                    MoveEffect::Uproar if e > 0 => {
                        let fresh = if attacker_is_player {
                            b.player_uproar == 0
                        } else {
                            b.enemy_uproar == 0
                        };
                        if fresh {
                            let turns = 2 + b.rng.next(4) as u8;
                            if attacker_is_player {
                                b.player_uproar = turns;
                            } else {
                                b.enemy_uproar = turns;
                            }
                            let name = if attacker_is_player {
                                b.player.display_name().to_string()
                            } else {
                                b.enemy.display_name().to_string()
                            };
                            riders.push(Step::ShowText(format!("{name} caused an UPROAR!")));
                        }
                    }
                    MoveEffect::PayDay if e > 0 && !had_sub && passed => {
                        if attacker_is_player { b.battle_money.scatter(b.player.level); }
                        riders.push(Step::PrintAndWait {string_id:250,text:"Coins scattered everywhere!".into(),suffix:vec![]});
                    }
                    MoveEffect::Thief if e > 0 && (!live || !had_sub && passed) => {
                        b.single_steal_item(attacker_is_player, &mv_name, riders);
                    }
                    MoveEffect::KnockOff if e > 0 && target_allowed && (!live || passed) => {
                        b.single_knock_off(attacker_is_player, &mv_name, riders);
                    }
                    MoveEffect::FlinchHit { .. } => {} // Prepared before contact, applied after HP.
                    MoveEffect::FakeOut => {} // Certain effect after HP/substitute update.
                    MoveEffect::StatDownHit { stat, stages: delta } if e > 0 && target_allowed && (!live || passed) => {
                        let is_player_target = !attacker_is_player;
                        // MIST: stat drops are blocked on that side.
                        let mist_blocked = delta < 0
                            && if is_player_target { b.player_mist > 0 } else { b.enemy_mist > 0 };
                        // SHIELD_DUST also swallows this rider
                        // (Cmd_statbuffchange's `flags == 0` arm).
                        let shielded = abilities::blocks_secondary(if is_player_target {
                            b.player.ability.as_deref()
                        } else {
                            b.enemy.ability.as_deref()
                        });
                        let ability_guard = if shielded {
                            None
                        } else {
                            stat_drop_guard(
                                if is_player_target { &b.player } else { &b.enemy },
                                stat,
                                delta,
                            )
                        };
                        if let Some(text) = ability_guard {
                            riders.push(Step::ShowText(text));
                        } else if !shielded && !mist_blocked {
                            let (target_stages, _) =
                                if attacker_is_player { (&mut b.enemy_stages, false) } else { (&mut b.player_stages, true) };
                            if target_stages.modify(stat, delta) {
                                riders.push(Step::StatChange {
                                    is_player_target,
                                    text: format!("{} fell!", stat_label(stat)),
                                });
                            }
                        } else if !shielded {
                            riders.push(Step::ShowText("The mist protected it!".into()));
                        }
                    }
                    _ => {}
                }
    (pending_flinch,pending_confusion,flinch_focus_band)
}

pub(super) fn commit_single_data_only(b:&mut Battle,steps:&mut Vec<Step>,prepared:&mut SinglePreparedDamage) {
    let mv=&prepared.mv;let mv_use=&prepared.mv_use;let mv_dmg_class=&prepared.mv_dmg_class;
    let damage=prepared.damage;let flinch_focus_band=prepared.flinch_focus_band;
    prepared.before_hp=if prepared.attacker_is_player {b.enemy.hp}else{b.player.hp};
    prepared.before_sub=if prepared.attacker_is_player {b.enemy_sub}else{b.player_sub};
    if prepared.attacker_is_player {
            let enemy_had_sub = b.enemy_sub > 0;
            let enemy_sub_before = b.enemy_sub;
            let enemy_hp_before = b.enemy.hp;
            if b.enemy_sub > 0 {
                let take = damage.min(b.enemy_sub);
                b.enemy_sub -= take;
                if b.enemy_sub == 0 {
                    steps.push(Step::PlayLabelAnim {label:"General_SubstituteFade",attacker_is_player:false,target_is_player:false,controller_behind_substitute:true});
                    steps.push(Step::ShowText("The substitute vanished!".into()));
                }
            } else {
                // FALSE_SWIPE: never knocks the target out (skipped
                // against a substitute, decomp hp-1 clamp).
                let dmg_eff = if mv.effect == "EFFECT_FALSE_SWIPE" {
                    damage.min(b.enemy.hp.saturating_sub(1))
                } else {
                    damage
                };
                if b.hp_show[1].is_none() {
                    b.hp_show[1] = Some(b.enemy.hp);
                    b.hp_hold_recoil[1] = false;
                }
                b.enemy.hp = b.enemy.hp.saturating_sub(dmg_eff);
            }
            // `Cmd_datahpupdate`'s buckets (`IS_TYPE_PHYSICAL(moveType)`
            // :1827/1841) — through the dynamic type except for
            // HIDDEN_POWER's `F_DYNAMIC_TYPE_1`.
            // Cmd_moveend owns incoming move/type history after all hit controllers.
            if b.enemy.hp == 0 && b.enemy_endure && mv.effect != "EFFECT_SUPER_FANG" {
                b.enemy.hp = 1;
                steps.push(Step::ShowText("The foe's mon endured the hit!".into()));
            }
            // FOCUS BAND: `Cmd_adjustnormaldamage`
            // (battle_script_commands.c:1587-1612) draws the 10%
            // (`(Random() % 100) < param`) on *every* damaging hit that
            // reaches the script — the hit above is exactly that point
            // in the sequence — and the band is **not** consumed: the
            // save clamps the blow to `hp - 1` (`MOVE_RESULT_FOE_HUNG_ON`)
            // and the item stays put.
            let enemy_band_chance = u32::from(b.enemy.held_enigma_param().unwrap_or(10));
            if mv.effect != "EFFECT_SUPER_FANG" && move_effect(&mv) != MoveEffect::Ohko
                && b.enemy.held_behavior() == Some("FOCUS_BAND")
                && flinch_focus_band.unwrap_or_else(|| b.rng.next(100) < enemy_band_chance)
                && b.enemy.hp == 0
                && b.enemy_sub == 0
            {
                b.enemy.hp = 1;
                steps.push(Step::ShowText("The FOCUS BAND saved it!".into()));
            }
            if !enemy_had_sub {
                // adjustnormaldamage/adjustsetdamage clamps survival
                // before datahpupdate adds gBattleMoveDamage to Bide.
                // A lethal hit without survival still tracks overkill,
                // unlike gHpDealt and Counter's actual HP-loss bucket.
                let tracked = if b.enemy.hp == 1 {
                    damage.min(enemy_hp_before.saturating_sub(1))
                } else { damage };
                b.bide_feed(false, tracked as u32);
                let dealt = enemy_hp_before.saturating_sub(b.enemy.hp);
                if is_physical(&mv_dmg_class) { b.enemy_took_phys = dealt; }
                else { b.enemy_took_special = dealt; }
            }
    }else {
            let player_had_sub = b.player_sub > 0;
            let player_sub_before = b.player_sub;
            let player_hp_before = b.player.hp;
            if b.player_sub > 0 {
                let take = damage.min(b.player_sub);
                b.player_sub -= take;
                if b.player_sub == 0 {
                    steps.push(Step::PlayLabelAnim {label:"General_SubstituteFade",attacker_is_player:true,target_is_player:true,controller_behind_substitute:true});
                    steps.push(Step::ShowText("The substitute vanished!".into()));
                }
            } else {
                let dmg_eff = if mv.effect == "EFFECT_FALSE_SWIPE" {
                    damage.min(b.player.hp.saturating_sub(1))
                } else {
                    damage
                };
                if b.hp_show[0].is_none() {
                    b.hp_show[0] = Some(b.player.hp);
                    b.hp_hold_recoil[0] = false;
                }
                b.player.hp = b.player.hp.saturating_sub(dmg_eff);
            }
            // Cmd_moveend owns incoming move/type history after all hit controllers.
            if b.player.hp == 0 && b.player_endure && mv.effect != "EFFECT_SUPER_FANG" {
                b.player.hp = 1;
                steps.push(Step::ShowText("The foe's mon endured the hit!".into()));
            }
            // FOCUS BAND, player side: same `Cmd_adjustnormaldamage`
            // draw (battle_script_commands.c:1587-1612) — one roll per
            // damaging hit, no consumption.
            let player_band_chance = u32::from(b.player.held_enigma_param().unwrap_or(10));
            if mv.effect != "EFFECT_SUPER_FANG" && move_effect(&mv) != MoveEffect::Ohko
                && b.player.held_behavior() == Some("FOCUS_BAND")
                && flinch_focus_band.unwrap_or_else(|| b.rng.next(100) < player_band_chance)
                && b.player.hp == 0
                && b.player_sub == 0
            {
                b.player.hp = 1;
                steps.push(Step::ShowText("The FOCUS BAND saved it!".into()));
            }
            if !player_had_sub {
                // adjustnormaldamage/adjustsetdamage clamps survival
                // before datahpupdate adds gBattleMoveDamage to Bide.
                // A lethal hit without survival still tracks overkill,
                // unlike gHpDealt and Counter's actual HP-loss bucket.
                let tracked = if b.player.hp == 1 {
                    damage.min(player_hp_before.saturating_sub(1))
                } else { damage };
                b.bide_feed(true, tracked as u32);
                let dealt = player_hp_before.saturating_sub(b.player.hp);
                if is_physical(&mv_dmg_class) { b.player_took_phys = dealt; }
                else { b.player_took_special = dealt; }
            }
    }
    // Cmd_datahpupdate emits REQUEST_HP_BATTLE after the final survival
    // clamp. Its controller writes the permanent party HP in this same CB1;
    // the next healthbarupdate must read that wounded row, including after
    // Transform. A substitute hit emits no party HP packet.
    if prepared.before_sub==0 {
        if prepared.attacker_is_player {
            if let Some(mon)=&mut b.enemy_transform_original {mon.hp=b.enemy.hp;}
        }else {
            b.party[0].hp=b.player.hp;
        }
    }
    b.single_strike_data_record(prepared.attacker_is_player, damage,
        prepared.before_hp, prepared.before_sub, is_physical(&mv_dmg_class));
    prepared.data_committed=true;
}
