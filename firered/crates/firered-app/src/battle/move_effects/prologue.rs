//! Single-battle move prologue: mobility, obedience, confusion, and early special delegates.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn try_dispatch_prologue(
    b: &mut Battle,
    pokedex: &Pokedex,
    chart: &TypeChart,
    steps: &mut Vec<Step>,
    attacker_is_player: bool,
    mv_name: &mut String,
    mv: &mut firered_data::MoveData,
    rebound: bool,
    followup: bool,
    live_series: bool,
    series: &Option<&mut HitSeries>,
    context: &mut native_action::ActionContext,
) -> bool {
    // The gate prologue runs only on a normal strike — a rebound
    // (snatched/bounced) execution replays the move effect directly.
    if context.canceller==native_action::Canceller::Fresh && !followup {
        if attacker_is_player {
            b.player_destiny = false;
            b.player_grudge = false;
        } else {
            b.enemy_destiny = false;
            b.enemy_grudge = false;
        }
        b.current_move_obeyed = true;
        if b.check_mobility(attacker_is_player, &mv, steps) { return true; }
        // Recharging: this turn is spent regaining energy.
        let recharging = if attacker_is_player { b.player_recharging } else { b.enemy_recharging };
        if recharging {
            b.prevent_action(attacker_is_player);
            if attacker_is_player {
                b.player_recharging = false;
                b.player_couldnt_move = true;
            } else {
                b.enemy_recharging = false;
                b.enemy_couldnt_move = true;
            }
            steps.push(Step::ShowText("It's recharging!".into()));
            return true;
        }
        // Flinched: the strike is skipped this turn — but INNER_FOCUS
        // never flinches (battle ability slot on the flinched side).
        let flinched = if attacker_is_player { b.player_flinched } else { b.enemy_flinched };
        let inner_focus = if attacker_is_player {
            b.player.ability.as_deref() == Some("INNER_FOCUS")
        } else {
            b.enemy.ability.as_deref() == Some("INNER_FOCUS")
        };
        if flinched && !inner_focus {
            b.prevent_action(attacker_is_player);
            steps.push(Step::ShowText(format!(
                "{} flinched!",
                if attacker_is_player { b.player.display_name().to_string() } else { b.enemy.display_name().to_string() }
            )));
            return true;
        }
        // atkCanceller move restrictions precede IsMonDisobedient.
        // TORMENT: repeating the previous move fails (STRUGGLE gets a
        // pass, decomp battle_util.c:317).
        let tormented_self = if attacker_is_player { b.player_tormented } else { b.enemy_tormented };
        let last_move = if attacker_is_player {
            b.player_last_move.clone()
        } else {
            b.enemy_last_move.clone()
        };
        if tormented_self && mv_name != "STRUGGLE" && last_move.as_deref() == Some(mv_name.as_str()) {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("It can't repeat its previous move!".into()));
            return true;
        }
        // DISABLE: the locked move fails outright (no PP spent).
        let disabled_self = if attacker_is_player {
            b.player_disabled.as_ref().and_then(|(n, _)| (n == mv_name.as_str()).then_some(()))
        } else {
            b.enemy_disabled.as_ref().and_then(|(n, _)| (n == mv_name.as_str()).then_some(()))
        };
        if disabled_self.is_some() {
            b.prevent_action(attacker_is_player);
            steps.push(Step::ShowText("It was disabled!".into()));
            return true;
        }
        // TAUNT: the taunted side cannot use non-damaging (power 0)
        // moves while the timer runs (decomp tauntTimer check).
        let taunted_self = if attacker_is_player { b.player_taunted > 0 } else { b.enemy_taunted > 0 };
        if taunted_self && mv.power == 0 {
            b.prevent_action(attacker_is_player);
            // `BattleScript_MoveUsedIsTaunted` (data/battle_scripts_1.s:
            // 3528-3532, reached from `atkCanceller_UnableToUseMove`,
            // src/battle_util.c:1386-1391): one printstring — **no**
            // `attackstring` and no `attackanimation`. The attack string
            // the other failure branches carry is not printed here.
            steps.push(Step::ShowText("It can't use status moves while taunted!".into()));
            return true;
        }
        // IMPRISON: a move shared with the imprisoner is barred —
        // barred to the *attacker* are the moves the **other side's**
        // IMPRISON user knows (`GetImprisonedMovesCount`,
        // src/battle_util.c:426-448 walks the imprisonee's move list
        // against every opposing battler whose STATUS3_IMPRISONED_OTHERS
        // is up).  The player-side arm read the player's own list here
        // until M1057 — a list the move name always comes from — so any
        // foe that had used IMPRISON barred every move and the battle
        // became unwinnable (Cinnabar's QUINN leads NINETALES into it).
        {
            let barred = if attacker_is_player {
                b.enemy_imprison
                    && b.enemy.moves.iter().any(|(n, _)| n == mv_name.as_str())
            } else {
                b.player_imprison
                    && b.player.moves.iter().any(|(n, _)| n == mv_name.as_str())
            };
            if barred {
            b.prevent_action(attacker_is_player);
                steps.push(Step::ShowText("It was imprisoned!".into()));
                return true;
            }
        }
        // Confusion counts down at its cancellation gate, not at
        // end turn. The final count clears without a probability draw.
        let mut turns = if attacker_is_player { b.player_confusion } else { b.enemy_confusion };
        if turns > 0 {
            use firered_data::obedience::{tick_confusion, ConfusionAction};
            let outcome = tick_confusion(&mut turns, |bound| b.rng.next(bound));
            if attacker_is_player { b.player_confusion = turns; } else { b.enemy_confusion = turns; }
            let name = if attacker_is_player { b.player.display_name().to_string() }
                else { format!("Foe {}", b.enemy.display_name()) };
            if outcome == ConfusionAction::Clear {
                steps.push(Step::ShowText(format!("{name} snapped out of its confusion!")));
            } else {
                steps.push(Step::ShowText(format!("{name} is confused!")));
                if outcome == ConfusionAction::SelfHit {
                    b.self_hit(attacker_is_player, &mv_name, steps);
                    return true;
                }
            }
        }
        let status = if attacker_is_player { b.player_status } else { b.enemy_status };
        if status == StatusCondition::Paralysis && b.rng.next(4) == 0 {
            b.prevent_action(attacker_is_player);
            steps.push(Step::Immobile { is_player: attacker_is_player, reason: "is fully paralyzed" });
            return true;
        }
        // CANCELLER_GHOST is after primary status/confusion/paralysis, but
        // before infatuation, Bide, move-induced thawing, PP and obedience.
        // It does not set UNABLE_TO_USE_MOVE or cancel a multi-turn lock;
        // both ghost scripts return through the ordinary MoveEnd owner.
        if b.ghost_concealed {
            if b.live_strike_execution && b.native_reshow_supported() {
                steps.push(Step::SingleGhostTurn {player:attacker_is_player});
            } else {
                steps.push(Step::ShowText(if attacker_is_player {
                    format!("{} is too scared\nto move!", b.player.display_name())
                } else { "GHOST: Get out... Get out...".into() }));
            }
            return true;
        }
        // Infatuation: 50% chance to be stuck in love this turn.
        let love = if attacker_is_player { b.player_love } else { b.enemy_love };
        if love > 0 && b.rng.next(2) == 0 {
            b.prevent_action(attacker_is_player);
            steps.push(Step::ShowText(format!(
                "{} is in love!",
                if attacker_is_player { b.player.display_name().to_string() } else { b.enemy.display_name().to_string() }
            )));
            return true;
        }
        // CANCELLER_BIDE precedes outer ability/current-PP/Protect gates.
        // This single-battler-pair host banks only the other participant as
        // datahpupdate source (including BS_ATTACKER recoil/ooze updates).
        let (bide_phase,bide_stored)=if attacker_is_player {(b.bide_phase,b.bide_stored)}else{(b.enemy_bide_phase,b.enemy_bide_stored)};
        if mv.effect=="EFFECT_BIDE"&&bide_phase>=3&&bide_stored!=0 {context.target=usize::from(attacker_is_player);}
        let frozen = if attacker_is_player { b.player_status } else { b.enemy_status };
        if frozen == StatusCondition::Freeze && mv.effect == "EFFECT_THAW_HIT" {
            if attacker_is_player { b.player_status = StatusCondition::None; } else { b.enemy_status = StatusCondition::None; }
            let name = if attacker_is_player { b.player.display_name().to_string() } else { b.foe_name() };
            steps.push(Step::ShowTextPage(format!("{name} was"), format!("defrosted by {}!", move_label(&mv_name))));
        }
        if native_action::soundproof_blocks(b,context,&mv,steps){return true;}
        // PP failure also precedes obedience; forced multi-turn
        // strikes have already paid PP on their preparation turn.
        if mv_name != "STRUGGLE" && b.multi_turn_move(attacker_is_player).is_none()
        {
            let mon = if attacker_is_player { &b.player } else { &b.enemy };
            if context.current_has_no_pp(b) {
                b.native_single_move_flag(1);
                steps.extend(context.attack_string(b));
                steps.push(Step::ShowText("But there was no PP left for the move!".into()));
                return true;
            }
        }
        if attacker_is_player && b.pokedude.is_none() && b.bide_lock.is_none() && !invuln_active_for(b)
            && b.forced_move.is_none() && b.player_uproar == 0 && b.player_chargeup.is_none()
        {
            use firered_data::obedience::{Check, Decision, decide, loaf_message};
            let forbidden=native_action::disobedience_mask(b,pokedex,context);
            let decision = decide(Check {
                level: b.player.level, limit: b.obedience.limit(&b.player),
                move_name: &mv_name, forbidden,
                asleep: matches!(b.player_status, StatusCondition::Sleep(_)),
                can_nap: b.player_status.is_none()
                    && !matches!(b.player.ability.as_deref(), Some("VITAL_SPIRIT" | "INSOMNIA"))
                    && b.player_uproar == 0 && b.enemy_uproar == 0,
            }, |bound| b.rng.next(bound));
            let name = b.player.display_name().to_string();
            if decision != Decision::Obey && mv_name == "RAGE" { b.player_rage = false; }
            match decision {
                Decision::Obey => {},
                Decision::RandomMove(slot) => {
                    context.disobedient_called(b,pokedex,slot);
                    steps.push(Step::ShowTextPage(format!("{name} ignored"), "orders!".into()));
                    return true; // native first attackcanceler returns2 before target replay gates
                },
                Decision::IgnoreAsleep => {
                    steps.push(Step::ShowTextPage(format!("{name} ignored"), "orders while asleep!".into()));
                    return true;
                },
                Decision::Nap => {
                    b.player_status = StatusCondition::Sleep((2 + b.rng.next(4)) as u8);
                    steps.push(Step::ShowText(format!("{name} began to nap!")));
                    return true;
                },
                Decision::SelfHit => {
                    // The other return2 case also gets OBEYS before its script.
                    context.obeyed=true;context.marker|=native_action::OBEYS;
                    context.target=usize::from(!attacker_is_player);b.current_move_obeyed=true;
                    steps.push(Step::ShowText(loaf_message(&name, 1)));
                    b.self_hit(true, &mv_name, steps);
                    return true;
                },
                Decision::Loaf(index) => {
                    steps.push(Step::ShowText(loaf_message(&name, index)));
                    return true;
                },
            }
        }
        context.obeyed=b.current_move_obeyed;
        if context.obeyed {context.marker|=native_action::OBEYS;}
        if context.current != *mv_name {
            context.current=mv_name.clone();
            context.current_slot=if attacker_is_player {b.player.moves.iter().position(|(n,_)|n == mv_name.as_str())}else{context.current_slot};
        }
        context.canceller=native_action::Canceller::Complete;

    }

    if !live_series && context.entry!=native_action::Entry::Selected && !followup && context.present_power.is_none() {
        if native_action::called_cancel(b,context,&mv,steps){return true;}
    }
    if !followup && !live_series {
        // SECRET_POWER: the secondary rides the battle terrain (decomp
        // Cmd_getsecretpowereffect); the generic machinery rolls the
        // move's own effect chance.
        if mv_name == "SECRET_POWER" {
            mv.effect =
                firered_data::battle::secret_power_effect(b.terrain).to_string();
        }
        // SNATCH: a snatchable move (ROM FLAG_SNATCH_AFFECTED — REST
        // yes, GROWL no) is stolen: the armed side executes it in the
        // user's place and gains the effect (decomp
        // BattleScript_SnatchedMove). The arming clears on the steal,
        // so that flag cannot steal twice. The same context re-enters the
        // completed canceler; PP is suppressed and MoveEnd keeps its owner.
        if mv.snatch {
            let (armed, thief, user) = if attacker_is_player {
                (b.enemy_snatch, b.enemy.display_name().to_string(), b.player.display_name().to_string())
            } else {
                (b.player_snatch, b.player.display_name().to_string(), b.enemy.display_name().to_string())
            };
            if armed {
                b.lose_named_move_pp_to_pressure(attacker_is_player,!attacker_is_player,"SNATCH");
                if attacker_is_player {
                    b.enemy_snatch = false;
                } else {
                    b.player_snatch = false;
                }
                steps.extend(context.attack_string(b));
                steps.push(Step::ShowText(format!("{thief} SNATCHED {user}'s move!")));
                context.pp(b,&mv,false);

                context.snatch_handoff(!attacker_is_player);
                return true;
            }
        }
        // MAGIC_COAT: a coat-affected move (ROM
        // FLAG_MAGIC_COAT_AFFECTED) bounces — the coated side executes
        // it back against its user (decomp
        // BattleScript_MagicCoatBounce + setmagiccoattarget). The
        // arming clears on the bounce; the bounced move runs on the
        // rebound channel.
        if mv.magic_coat {
            let (coated, user) = if attacker_is_player {
                (b.enemy_magic_coat, b.player.display_name().to_string())
            } else {
                (b.player_magic_coat, b.enemy.display_name().to_string())
            };
            if coated {
                b.lose_named_move_pp_to_pressure(attacker_is_player,!attacker_is_player,"MAGIC_COAT");
                if attacker_is_player {
                    b.enemy_magic_coat = false;
                } else {
                    b.player_magic_coat = false;
                }
                steps.extend(context.attack_string(b));
                steps.push(Step::ShowText(format!(
                    "{user}'s {} was bounced back by MAGIC COAT!",
                    mv_name
                )));
                context.pp(b,&mv,false);

                context.magic_coat_handoff();
                return true;
            }
        }

    }
    if !live_series { context.protected=native_action::protection(b,context,&mv); }
    if b.live_strike_execution
        && !rebound
        && !followup
        && !live_series
        && series.is_none()
        && context.present_power.is_none()
        && context.pre_rolled.is_none()
        && context.entry == native_action::Entry::Selected
    {
        if let Some(prefix) = present::Present::attack_prefix(b, context.clone(), &mv) {
            steps.push(Step::ArmSinglePresent(Box::new(prefix)));
            return true;
        }
    }
    if b.live_strike_execution && series.is_none()
        && matches!(move_effect(&mv), MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. } | MoveEffect::BeatUp) {
        b.start_single_multi_hit(context.clone(), &mv, steps);
        return true;
    }
    if move_effect(&mv) == MoveEffect::BeatUp {
        b.plan_beat_up(context, pokedex, chart, &mv, steps);
        return true;
    }
    if let Some(effect) = present::direct_status_effect(&mv) {
        if attacker_is_player { b.player_protect_uses = 0; } else { b.enemy_protect_uses = 0; }
        if context.protected {
            b.cancel_multi_turn(attacker_is_player);
            b.native_single_move_flag(1);
            b.native_single_clear_incoming(context.target);
        }
        if b.live_strike_execution {
            steps.push(Step::ArmSinglePresent(Box::new(present::Present::direct_status(b, context.clone(), effect))));
        } else { b.eager_direct_status(pokedex, chart, steps, context, effect); }
        return true;
    }
    if matches!(move_effect(&mv), MoveEffect::Roar) {
        if attacker_is_player { b.player_protect_uses = 0; } else { b.enemy_protect_uses = 0; }
        if context.protected {
            b.cancel_multi_turn(attacker_is_player);
            b.native_single_move_flag(1);
            b.native_single_clear_incoming(context.target);
        }
        if b.live_strike_execution {
            steps.push(Step::ArmSinglePresent(Box::new(present::Present::roar(b, context.clone()))));
        } else { b.eager_roar(pokedex, steps, context); }
        return true;
    }
    if matches!(mv_name.as_str(),"METRONOME"|"ASSIST"|"NATURE_POWER") {
        steps.extend(context.attack_string(b));
        if mv_name=="METRONOME" {
            steps.push(Step::CallerAnimation{player:attacker_is_player,target:context.target,move_name:mv_name.clone()});
            context.metronome_after_animation=true;context.call_pending=true;return true;
        }
        let called=if mv_name=="ASSIST" {
            let party:Vec<&Mon>=if attacker_is_player{b.party.iter().skip(1).collect()}else{b.enemy_queue.iter().collect()};
            let mut pool=Vec::new();
            for mon in party {if mon.is_egg{continue;}for (name,_) in &mon.moves {
                if !firered_data::battle::invalid_for_sleep_talk_or_assist(name)&&!firered_data::battle::metronome_forbidden(name){pool.push(name.clone());}
            }}
            if pool.is_empty(){None}else{let i=((b.rng.next(256)*pool.len()as u32)>>8)as usize;Some(pool[i].clone())}
        } else {Some(firered_data::battle::nature_power_move(b.terrain).to_string())};
        let Some(called)=called else{context.pp(b,&mv,false);b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return true;};
        if mv_name!="NATURE_POWER" {
            steps.push(Step::CallerAnimation{player:attacker_is_player,target:context.target,move_name:mv_name.clone()});
        } else {steps.push(Step::ShowText(format!("NATURE POWER turned into {}!",called)));}
        context.set_called(b,pokedex,called,None,false);if mv_name=="NATURE_POWER"{context.activate_called();}return true;
    }
    if matches!(move_effect(&mv),MoveEffect::Present) && mv.move_type=="TYPE_NORMAL" && context.present_power.is_none() {
        if b.live_strike_execution {steps.push(Step::ArmSinglePresent(Box::new(present::Present::new(b,context.clone()))));}
        else {b.eager_present(pokedex,chart,steps,context);}
        return true;
    }
    if matches!(move_effect(&mv), MoveEffect::Magnitude) && context.present_power.is_none() && b.live_strike_execution {
        steps.push(Step::ArmSinglePresent(Box::new(present::Present::magnitude(b, context.clone()))));
        return true;
    }
    if matches!(move_effect(&mv), MoveEffect::Conversion2) {
        if b.live_strike_execution {
            steps.push(Step::ArmSinglePresent(Box::new(present::Present::conversion2(b, context.clone()))));
        } else { b.eager_conversion2(pokedex, steps, context); }
        return true;
    }
    if matches!(move_effect(&mv), MoveEffect::BatonPass) {
        b.prepare_single_baton_pass(context, &mv, steps);
        return true;
    }
    // Called scripts now have their own actual attackcanceler/attackstring/PP
    // entry. Most portable effects return early, so run this shared ppreduce
    // before their effect; its marker and actual current slot are authoritative.
    if context.entry==native_action::Entry::Called && !followup && !matches!(move_effect(&mv),MoveEffect::Encore) {
        let no_pressure=match move_effect(&mv) {
            MoveEffect::Snatch|MoveEffect::MagicCoat=>true,
            MoveEffect::Counter=>if attacker_is_player{b.player_took_phys==0||b.enemy.hp==0}else{b.enemy_took_phys==0||b.player.hp==0},
            MoveEffect::MirrorCoat=>if attacker_is_player{b.player_took_special==0||b.enemy.hp==0}else{b.enemy_took_special==0||b.player.hp==0},
            _=>false,
        };
        context.pp(b,&mv,no_pressure);
    }
    false
}
