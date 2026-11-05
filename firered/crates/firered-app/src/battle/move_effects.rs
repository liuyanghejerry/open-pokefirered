//! Move effects for single battles and field menus.

use super::*;

/// `Cmd_magnitudedamagecalculation`'s table (battle_script_commands.c:
/// 8286-8321): the 0..99 roll picks base power 10/30/50/70/90/110/150 and the
/// number the strength line prints (4/5/6/7/8/9/10 — 5, 10, 20, 30, 20, 10
/// and 5 percent of the rolls).
pub fn magnitude_power(roll: u32) -> (u16, u8) {
    match roll % 100 {
        0..=4 => (10, 4),
        5..=14 => (30, 5),
        15..=34 => (50, 6),
        35..=64 => (70, 7),
        65..=84 => (90, 8),
        85..=94 => (110, 9),
        _ => (150, 10),
    }
}

/// The same table read backwards: the magnitude a *given* power stands for.
/// The debug fixture pins a power (`gDynamicBasePower`), and the line still
/// has to print the number that power means.
pub fn magnitude_number(power: u16) -> u8 {
    match power {
        10 => 4,
        30 => 5,
        50 => 6,
        70 => 7,
        90 => 8,
        110 => 9,
        _ => 10,
    }
}

pub(super) fn dispatch_effect(
    b: &mut Battle,
    pokedex: &Pokedex,
    chart: &TypeChart,
    steps: &mut Vec<Step>,
    attacker_is_player: bool,
    mut mv_name: String,
    rebound: bool,
    mut series: Option<&mut HitSeries>,
    context:&mut native_action::ActionContext,
) {
    if b.outcome.is_some() {
        return;
    }
    let Some(mv0) = pokedex.move_(&mv_name).cloned() else { return };
    let mut mv = mv0;
    b.native_single_move_type(mv.type_id);
    if let Some(power)=context.present_power {mv.power=power as u8;}
    let followup = series.as_ref().is_some_and(|s| s.index > 0);
    let live_series = b.live_strike_execution && series.is_some();
    if mv.effect == "EFFECT_TRIPLE_KICK" {
        if let Some(s) = series.as_ref() { mv.power = 10 * (s.index + 1) as u8; }
    }
    if mv.effect == "EFFECT_PURSUIT" && b.pending_switch.is_some() && !attacker_is_player {
        mv.power = mv.power.saturating_mul(2);
    }
    // The line a move's own `attackstring` prints. A branch the ROM
    // reaches *before* `attackanimation` prints it and then stops: the
    // strike step would open the animation gate (`StrikeBeat::Anim`),
    // and the ROM runs no animation here to close it (M1046).
    macro_rules! push_attack {
        ($battle:ident, $steps:expr, $step:expr) => {{
            let step = $step;
            if let Step::Attack { attacker_is_player, move_name, .. } = &step {
                let _=(attacker_is_player,move_name);
                context.marker|=native_action::ATTACKSTRING_PRINTED;
            }
            if context.entry==native_action::Entry::Replay {
                if let Step::Attack{attacker_is_player,move_name,damage:0,..}=&step {
                    $steps.push(Step::CallerAnimation{player:*attacker_is_player,target:context.target,move_name:move_name.clone()});
                } else {$steps.push(step);}
            } else {$steps.push(step);}
        }};
    }
    // PrintMoveMissed's ppreduce is unconditional, unlike the
    // successful rampage continuation. Called moves retain NO_PPDEDUCT.
    if context.metronome_after_animation {
        context.metronome_after_animation=false;
        let called=loop{let id=b.rng.next(0x200)+1;if id>=pokedex.moves_count(){continue;}
            if let Some(m)=pokedex.move_by_id(id){if !firered_data::battle::metronome_forbidden(&m.name){break m.name.clone();}}};
        context.set_called(b,pokedex,called,None,false);context.activate_called();return;
    }
    fn rampage_miss_pp(b:&mut Battle,context:&mut native_action::ActionContext,mv:&firered_data::MoveData,bill:bool) {
        if bill{context.pp(b,mv,false);}
    }
    fn spend_copy_pp(b:&mut Battle,context:&mut native_action::ActionContext,mv:&firered_data::MoveData,suppressed:bool) {
        if !suppressed{context.pp(b,mv,false);}
    }
    // `STRINGID_PKMNHPFULL` ("{mon}'s HP is full!", src/battle_message.c:
    // 125) — the shared exit the heals take at full HP
    // (`BattleScript_AlreadyAtFullHp`) and SWALLOW's full-HP case
    // (`gSwallowFailStringIds[B_MSG_SWALLOW_FULL_HP]`) print.
    fn full_hp_line(b: &Battle, attacker_is_player: bool) -> Step {
        let name = if attacker_is_player {
            b.player.display_name().to_string()
        } else {
            b.foe_name()
        };
        Step::ShowText(format!("{name}'s HP is full!"))
    }
    // The gate prologue runs only on a normal strike — a rebound
    // (snatched/bounced) execution replays the move effect directly.
    if context.canceller==native_action::Canceller::Fresh && !followup {
        b.current_move_obeyed = true;
        if b.check_mobility(attacker_is_player, &mv, steps) { return; }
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
            return;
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
            return;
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
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("It can't repeat its previous move!".into()));
            return;
        }
        // DISABLE: the locked move fails outright (no PP spent).
        let disabled_self = if attacker_is_player {
            b.player_disabled.as_ref().and_then(|(n, _)| (n == &mv_name).then_some(()))
        } else {
            b.enemy_disabled.as_ref().and_then(|(n, _)| (n == &mv_name).then_some(()))
        };
        if disabled_self.is_some() {
            b.prevent_action(attacker_is_player);
            steps.push(Step::ShowText("It was disabled!".into()));
            return;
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
            return;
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
                    && b.enemy.moves.iter().any(|(n, _)| n == &mv_name)
            } else {
                b.player_imprison
                    && b.player.moves.iter().any(|(n, _)| n == &mv_name)
            };
            if barred {
            b.prevent_action(attacker_is_player);
                steps.push(Step::ShowText("It was imprisoned!".into()));
                return;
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
                    return;
                }
            }
        }
        let status = if attacker_is_player { b.player_status } else { b.enemy_status };
        if status == StatusCondition::Paralysis && b.rng.next(4) == 0 {
            b.prevent_action(attacker_is_player);
            steps.push(Step::Immobile { is_player: attacker_is_player, reason: "is fully paralyzed" });
            return;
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
            return;
        }
        // Infatuation: 50% chance to be stuck in love this turn.
        let love = if attacker_is_player { b.player_love } else { b.enemy_love };
        if love > 0 && b.rng.next(2) == 0 {
            b.prevent_action(attacker_is_player);
            steps.push(Step::ShowText(format!(
                "{} is in love!",
                if attacker_is_player { b.player.display_name().to_string() } else { b.enemy.display_name().to_string() }
            )));
            return;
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
        if native_action::soundproof_blocks(b,context,&mv,steps){return;}
        // PP failure also precedes obedience; forced multi-turn
        // strikes have already paid PP on their preparation turn.
        if mv_name != "STRUGGLE" && b.multi_turn_move(attacker_is_player).is_none()
        {
            let mon = if attacker_is_player { &b.player } else { &b.enemy };
            if context.current_has_no_pp(b) {
                b.native_single_move_flag(1);
                steps.extend(context.attack_string(b));
                steps.push(Step::ShowText("But there was no PP left for the move!".into()));
                return;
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
                    return; // native first attackcanceler returns2 before target replay gates
                },
                Decision::IgnoreAsleep => {
                    steps.push(Step::ShowTextPage(format!("{name} ignored"), "orders while asleep!".into()));
                    return;
                },
                Decision::Nap => {
                    b.player_status = StatusCondition::Sleep((2 + b.rng.next(4)) as u8);
                    steps.push(Step::ShowText(format!("{name} began to nap!")));
                    return;
                },
                Decision::SelfHit => {
                    // The other return2 case also gets OBEYS before its script.
                    context.obeyed=true;context.marker|=native_action::OBEYS;
                    context.target=usize::from(!attacker_is_player);b.current_move_obeyed=true;
                    steps.push(Step::ShowText(loaf_message(&name, 1)));
                    b.self_hit(true, &mv_name, steps);
                    return;
                },
                Decision::Loaf(index) => {
                    steps.push(Step::ShowText(loaf_message(&name, index)));
                    return;
                },
            }
        }
        context.obeyed=b.current_move_obeyed;
        if context.obeyed {context.marker|=native_action::OBEYS;}
        if context.current!=mv_name {
            context.current=mv_name.clone();
            context.current_slot=if attacker_is_player {b.player.moves.iter().position(|(n,_)|n==&mv_name)}else{context.current_slot};
        }
        context.canceller=native_action::Canceller::Complete;

    }

    if !live_series && context.entry!=native_action::Entry::Selected && !followup && context.present_power.is_none() {
        if native_action::called_cancel(b,context,&mv,steps){return;}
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
                b.reduce_interception_pressure(attacker_is_player,!attacker_is_player,"SNATCH");
                if attacker_is_player {
                    b.enemy_snatch = false;
                } else {
                    b.player_snatch = false;
                }
                steps.extend(context.attack_string(b));
                steps.push(Step::ShowText(format!("{thief} SNATCHED {user}'s move!")));
                context.pp(b,&mv,false);

                context.snatch_handoff(!attacker_is_player);
                return;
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
                b.reduce_interception_pressure(attacker_is_player,!attacker_is_player,"MAGIC_COAT");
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
                return;
            }
        }

    }
    if !live_series { context.protected=native_action::protection(b,context,&mv); }
    if b.live_strike_execution && series.is_none()
        && matches!(move_effect(&mv), MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. }) {
        b.start_single_multi_hit(context.clone(), &mv, steps);
        return;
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
        return;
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
        return;
    }
    if matches!(mv_name.as_str(),"METRONOME"|"ASSIST"|"NATURE_POWER") {
        steps.extend(context.attack_string(b));
        if mv_name=="METRONOME" {
            steps.push(Step::CallerAnimation{player:attacker_is_player,target:context.target,move_name:mv_name.clone()});
            context.metronome_after_animation=true;context.call_pending=true;return;
        }
        let called=if mv_name=="ASSIST" {
            let party:Vec<&Mon>=if attacker_is_player{b.party.iter().skip(1).collect()}else{b.enemy_queue.iter().collect()};
            let mut pool=Vec::new();
            for mon in party {if mon.is_egg{continue;}for (name,_) in &mon.moves {
                if !firered_data::battle::invalid_for_sleep_talk_or_assist(name)&&!firered_data::battle::metronome_forbidden(name){pool.push(name.clone());}
            }}
            if pool.is_empty(){None}else{let i=((b.rng.next(256)*pool.len()as u32)>>8)as usize;Some(pool[i].clone())}
        } else {Some(firered_data::battle::nature_power_move(b.terrain).to_string())};
        let Some(called)=called else{context.pp(b,&mv,false);b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return;};
        if mv_name!="NATURE_POWER" {
            steps.push(Step::CallerAnimation{player:attacker_is_player,target:context.target,move_name:mv_name.clone()});
        } else {steps.push(Step::ShowText(format!("NATURE POWER turned into {}!",called)));}
        context.set_called(b,pokedex,called,None,false);if mv_name=="NATURE_POWER"{context.activate_called();}return;
    }
    if matches!(move_effect(&mv),MoveEffect::Present) && mv.move_type=="TYPE_NORMAL" && context.present_power.is_none() {
        if b.live_strike_execution {steps.push(Step::ArmSinglePresent(Box::new(present::Present::new(b,context.clone()))));}
        else {b.eager_present(pokedex,chart,steps,context);}
        return;
    }
    if matches!(move_effect(&mv), MoveEffect::Conversion2) {
        if b.live_strike_execution {
            steps.push(Step::ArmSinglePresent(Box::new(present::Present::conversion2(b, context.clone()))));
        } else { b.eager_conversion2(pokedex, steps, context); }
        return;
    }
    if matches!(move_effect(&mv), MoveEffect::BatonPass) {
        b.prepare_single_baton_pass(context, &mv, steps);
        return;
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


    let status = if attacker_is_player { b.player_status } else { b.enemy_status };
    if mv.effect == "EFFECT_SNORE" && !matches!(status, StatusCondition::Sleep(_)) {
        steps.extend(context.attack_string(b));
        if !rebound && !followup {
            context.pp(b,&mv,false);
        }
        b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        return;
    }

    if !matches!(move_effect(&mv), MoveEffect::Protect | MoveEffect::Endure) {
        if attacker_is_player { b.player_protect_uses = 0; }
        else { b.enemy_protect_uses = 0; }
    }

    // The three sunlight heals share one native script (:1726-1733):
    // attackcanceler -> attackstring -> ppreduce -> recoverbasedonsunlight.
    if matches!(move_effect(&mv), MoveEffect::WeatherHeal) {
        if !followup {context.pp(b,&mv,false);}
        context.target=usize::from(!attacker_is_player);
        let (hp, max_hp) = if attacker_is_player {
            (b.player.hp, b.player.max_hp)
        } else {
            (b.enemy.hp, b.enemy.max_hp)
        };
        // `recoverbasedonsunlight BattleScript_AlreadyAtFullHp`
        // (data/battle_scripts_1.s:1726-1733): at full HP the script
        // jumps to the ROM's shared "…'s HP is full!" exit
        // (:2038-2042) and never reaches `BattleScript_PresentHealTarget`
        // — so, like the other heals in this family, a full-HP use
        // prints its lines and runs no `attackanimation`.
        if hp >= max_hp {
            steps.extend(context.attack_string(b));
            steps.push(full_hp_line(b, attacker_is_player));
            return;
        }
        if b.weather!=0 {
            // WEATHER_HAS_EFFECT short-circuits at weather0/full HP. Each
            // CHECK_ON_FIELD first sets LastUsedAbility from battler0,
            // then replaces it only upon an alive matching field ability.
            let alive_has=|name:&str| (b.player.hp!=0&&b.player.ability.as_deref()==Some(name))
                ||(b.enemy.hp!=0&&b.enemy.ability.as_deref()==Some(name));
            context.last_used_ability=if alive_has("CLOUD_NINE") {native_action::ability_id(Some("CLOUD_NINE"))}
                else if alive_has("AIR_LOCK") {native_action::ability_id(Some("AIR_LOCK"))}
                else {native_action::ability_id(b.player.ability.as_deref())};
            b.native_last_used_ability=context.last_used_ability;
        }
        // Original C promotes maxHP before multiplication. Moonlight has
        // exactly the same weather rules, including sandstorm and hail.
        let frac = match b.eff_weather() {
            0 => max_hp/2,
            2 => (20*u32::from(max_hp)/30) as u16,
            _ => max_hp/4,
        }.max(1);
        if b.live_strike_execution {
            let prepared=move_heal::MoveHeal::new(b,context,frac,None,0);
            steps.push(Step::ArmSingleMoveHeal(Box::new(prepared)));return;
        }
        let healed = frac.min(max_hp.saturating_sub(hp));
        if attacker_is_player {
            b.player.hp = hp + healed;
        } else {
            b.enemy.hp = hp + healed;
        }
        push_attack!(b, steps, Step::Attack {
            attacker_is_player,
            move_name: mv_name.clone(),
            damage: 0,
            eff_x10: 10,
            missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("It regained health!".into()));
        return;
    }
    // EFFECT_RESTORE_HP: self-heal half of max HP.
    if matches!(move_effect(&mv), MoveEffect::HealHalf) {
        // Both EffectRestoreHp (:673-677) and EffectSoftboiled
        // (:2023-2027) execute ppreduce before tryhealhalfhealth, including
        // its full-HP failure. Called entries already paid; Replay's native
        // NO_PP marker and pp_executed keep their existing single bill.
        if !followup {context.pp(b,&mv,false);}
        let (hp, max_hp) = if attacker_is_player {
            (b.player.hp, b.player.max_hp)
        } else {
            (b.enemy.hp, b.enemy.max_hp)
        };
        // `BattleScript_EffectSoftboiled` (data/battle_scripts_1.s:
        // 2023-2036) for SOFT_BOILED, and the same
        // `EFFECT_RESTORE_HP` shape for RECOVER:
        // `tryhealhalfhealth BattleScript_AlreadyAtFullHp, BS_TARGET`
        // — the full-HP exit (`:2038-2042`) prints "…'s HP is full!" and
        // stops before `BattleScript_PresentHealTarget`'s
        // `attackanimation` (`:2029`).
        if hp >= max_hp {
            steps.extend(context.attack_string(b));
            steps.push(full_hp_line(b, attacker_is_player));
            return;
        }
        let h = (max_hp / 2).max(1);
        if b.live_strike_execution {
            context.target=usize::from(!attacker_is_player);
            let prepared=move_heal::MoveHeal::new(b,context,h,None,0);
            steps.push(Step::ArmSingleMoveHeal(Box::new(prepared)));return;
        }
        if attacker_is_player {
            b.player.hp = (b.player.hp + h).min(b.player.max_hp);
        } else {
            b.enemy.hp = (b.enemy.hp + h).min(b.enemy.max_hp);
        }
        push_attack!(b, steps, Step::Attack {
            attacker_is_player,
            move_name: mv_name.clone(),
            damage: 0,
            eff_x10: 10,
            missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("Regained health!".into()));
        return;
    }
    let semi_release = matches!(move_effect(&mv), MoveEffect::SemiInvul)
        && if attacker_is_player { invuln_active_for(b) }
           else { b.enemy_chargeup.as_deref() == Some(mv_name.as_str()) };
    if matches!(move_effect(&mv), MoveEffect::SemiInvul) {
        if semi_release {
            if attacker_is_player { b.invuln_lock = None; b.invuln_phase = 2; }
            else { b.enemy_chargeup = None; }
        } else {
            // Preparation pays PP once; release sets NO_PPDEDUCT.
            if !rebound && !followup {context.pp(b,&mv,false);}
            if attacker_is_player {
                b.invuln_lock = Some(mv_name.clone()); b.invuln_phase = 0;
            } else {
                b.enemy_chargeup = Some(mv_name.clone());
            }
            push_attack!(b, steps, Step::Attack { attacker_is_player,
                move_name: mv_name.clone(), damage: 0, eff_x10: 10,
                missed: false, dyn_power: None });
            steps.push(Step::ShowText("It vanished into the distance!".into()));
            return;
        }
    }
    // Weather moves: set 5-turn weather + message. The move overwrites
    // the permanent ability weather with its own timed bits
    // (battle_script_commands.c:6408/7209 write the _TEMPORARY flag) —
    // but only when that weather is not already up: `Cmd_setrain` /
    // `Cmd_setsunny` / `Cmd_setsandstorm` / `Cmd_sethail`
    // (:6427-6442, :6894-6909, :7202-7216, :7990-8005) fail with
    // B_MSG_WEATHER_FAILED ("But it failed!", gWeatherMoveStringIds)
    // otherwise, leaving the timer untouched.
    if let MoveEffect::SetWeather(w) = move_effect(&mv) {
        if !followup {context.pp(b,&mv,false);}
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if b.weather == w {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
            return;
        }
        b.weather = w;
        b.weather_turns = 5;
        b.weather_permanent = false;
        let name = match w {
            1 => "Rain started to fall!",
            2 => "The sunlight turned harsh!",
            3 => "A sandstorm brewed!",
            _ => "It started to hail!",
        };
        b.single_weather_move_caption(name, steps);
        return;
    }
    // HEAL BELL / AROMATHERAPY (`Cmd_healpartystatus`,
    // src/battle_script_commands.c:7995-8100): the user's *whole*
    // party — the actives and every bench member — loses its status
    // (and NIGHTMARE). HEAL BELL skips SOUNDPROOF members (active and
    // bench alike, :8008-8026); AROMATHERAPY cures everyone.
    if matches!(move_effect(&mv), MoveEffect::HealBell) {
        if !followup {context.pp(b,&mv,false);}
        let aroma = mv_name == "AROMATHERAPY";
        let blocked_by = |ability: Option<&str>| !aroma && ability == Some("SOUNDPROOF");
        let mut blocked_line = None;
        if attacker_is_player {
            // The active slot reads its *field* ability (SKILL SWAP /
            // TRACE can move it off the party record), the bench each
            // record's own.
            if blocked_by(b.player.ability.as_deref()) {
                blocked_line = Some(format!(
                    "{}'s SOUNDPROOF blocks {}!",
                    b.player.display_name(),
                    move_label(&mv_name)
                ));
            } else {
                b.player_status = StatusCondition::None;
                b.player_nightmare = false;
                if let Some(first) = b.party.first_mut() {
                    first.status = None;
                }
            }
            for m in b.party.iter_mut().skip(1) {
                if !blocked_by(m.ability.as_deref()) {
                    m.status = None;
                }
            }
        } else {
            if blocked_by(b.enemy.ability.as_deref()) {
                blocked_line = Some(format!(
                    "{}'s SOUNDPROOF blocks {}!",
                    b.enemy.display_name(),
                    move_label(&mv_name)
                ));
            } else {
                b.enemy_status = StatusCondition::None;
                b.enemy_nightmare = false;
            }
            for m in b.enemy_queue.iter_mut() {
                if !blocked_by(m.ability.as_deref()) {
                    m.status = None;
                }
            }
        }
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        // `printfromtable gPartyStatusHealStringIds` comes first, the
        // SOUNDPROOF block line after it (:1365-1372).
        steps.push(Step::ShowText(if aroma {
            "A soothing aroma wafted through the area!".into()
        } else {
            "A bell chimed!".into()
        }));
        if let Some(line) = blocked_line {
            steps.push(Step::ShowText(line));
        }
        return;
    }
    // SPLASH: literally nothing happens.
    if matches!(move_effect(&mv), MoveEffect::Splash) {
        // BattleScript_EffectSplash still executes attackstring and
        // ppreduce before its no-effect message. This early return
        // never reaches the generic PP block below.
        if !rebound && !followup {
            context.pp(b,&mv,false);

        }
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("But nothing happened!".into()));
        return;
    }
    // DREAM_EATER: only a sleeping (and unsubbed) target is hit.
    if mv.effect == "EFFECT_DREAM_EATER" {
        let sleeping = if attacker_is_player {
            matches!(b.enemy_status, StatusCondition::Sleep(_))
        } else {
            matches!(b.player_status, StatusCondition::Sleep(_))
        };
        let subbed = if attacker_is_player { b.enemy_sub > 0 } else { b.player_sub > 0 };
        if !sleeping || subbed {
            // The ROM's own failure path (`BattleScript_DreamEaterNoEffect`
            // → `goto BattleScript_WasntAffected`, data/battle_scripts_1.s:
            // 431-435 / 309-313): `attackstring`, `ppreduce`,
            // `waitmessage`, then "…wasn't affected!" — there is **no**
            // `attackanimation`/`hitanimation` on this branch at all.
            // The port used to push a `Step::Attack` here, which opens
            // the strike chain (`StrikeBeat::Anim` and friends) and
            // hands the wall-clock to the animation's own gates — the
            // animation the ROM never plays had to be waited out and
            // could leave the battle parked in `resolving` (M1044 §4.1:
            // the foe's HAUNTER picked DREAM_EATER against an awake
            // NORMAL backup — both sides out of effective moves, the AI
            // scores it above a 0-damage move — and the turn never came
            // back). Printing the two lines instead of animating them
            // is what `BattleScript_WasntAffected` does.
            let name = if attacker_is_player {
                b.player.display_name().to_string()
            } else {
                b.foe_name()
            };
            steps.push(Step::ShowTextPage(
                format!("{name} used"),
                format!("{}!", move_label(&mv_name)),
            ));
            steps.push(Step::ShowText("It wasn't affected!".into()));
            return;
        }
    }
    // CURSE: ghost users curse the foe; others gain Attack/Defense
    // and lose Speed (decomp jumpiftype2 BS_ATTACKER, TYPE_GHOST).
    if matches!(move_effect(&mv), MoveEffect::Curse) {
        let atk_side = if attacker_is_player { &b.player } else { &b.enemy };
        let is_ghost = atk_side.type_ids.iter().any(|t| pokedex.type_name(*t) == Some("TYPE_GHOST"));
        if is_ghost {
            let target_cursed = if attacker_is_player {
                b.enemy_cursed
            } else {
                b.player_cursed
            };
            if target_cursed {
                steps.extend(context.attack_string(b));
                b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            } else {
                // `BattleScript_GhostCurse` (data/battle_scripts_1.s:
                // 1507-1526): `cursetarget BattleScript_ButItFailed`
                // (:1516) sits ahead of :1523's `attackanimation`, so
                // only the curse that lands animates.
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                    dyn_power: None,
                });
                if attacker_is_player {
                    b.enemy_cursed = true;
                } else {
                    b.player_cursed = true;
                }
                // The user cuts half its HP to lay the curse
                // (`BattleScript_DoGhostCurse`'s own
                // `datahpupdate BS_ATTACKER`, :1521-1522 — it carries
                // HITMARKER_IGNORE_SUBSTITUTE).
                let cut = (atk_side.max_hp / 2).max(1);
                b.bide_feed(attacker_is_player, cut as u32);
                if attacker_is_player {
                    b.player.hp = b.player.hp.saturating_sub(cut);
                } else {
                    b.enemy.hp = b.enemy.hp.saturating_sub(cut);
                }
                steps.push(Step::ShowText("It cut its HP and cursed the foe!".into()));
            }
        } else {
            let (stages_self, is_player_self) = if attacker_is_player {
                (&mut b.player_stages, true)
            } else {
                (&mut b.enemy_stages, false)
            };
            let speed_ok = stages_self.modify(StatKind::Speed, -1);
            let atk_ok = stages_self.modify(StatKind::Attack, 1);
            let def_ok = stages_self.modify(StatKind::Defense, 1);
            if speed_ok || atk_ok || def_ok {
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                    dyn_power: None,
                });
                steps.push(Step::StatChange {
                    is_player_target: is_player_self,
                    text: "Its Speed fell and its Attack and Defense rose!".into(),
                });
            } else {
                // `BattleScript_EffectCurse` (data/battle_scripts_1.s:
                // 1478-1489): the `jumpifstat … BattleScript_ButItFailed`
                // at :1485 is ahead of `BattleScript_CurseTrySpeed`'s
                // `attackanimation` (:1489).
                steps.extend(context.attack_string(b));
                b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            }
        }
        return;
    }
    // WISH: two turns later the side's mon heals half its max HP.
    if matches!(move_effect(&mv), MoveEffect::Wish) {
        if !followup{context.pp(b,&mv,false);}
        let caster=b.original_wish_caster_name(attacker_is_player);
        let t = if attacker_is_player { &mut b.player_wish } else { &mut b.enemy_wish };
        if *t == 0 {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *t = 2;
            b.wish_names[usize::from(!attacker_is_player)]=Some(caster);
        } else {
            // `BattleScript_EffectWish` (:2357 `trywish 0,
            // BattleScript_ButItFailed`) turns the move away ahead of
            // :2358's `attackanimation`.
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // SKILL_SWAP: swap the abilities (fails if either is NONE).
    if matches!(move_effect(&mv), MoveEffect::SkillSwap) {
        if b.player.ability.is_some() && b.enemy.ability.is_some() {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            std::mem::swap(&mut b.player.ability, &mut b.enemy.ability);
            steps.push(Step::ShowText("The two mons swapped abilities!".into()));
        } else {
            // `BattleScript_EffectSkillSwap` (:2497
            // `tryswapabilities BattleScript_ButItFailed` < :2498).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // ROLE_PLAY: copy the target's ability (fails on NONE/same).
    if matches!(move_effect(&mv), MoveEffect::RolePlay) {
        let (self_ability, target_ability) = if attacker_is_player {
            (b.player.ability.clone(), b.enemy.ability.clone())
        } else {
            (b.enemy.ability.clone(), b.player.ability.clone())
        };
        if target_ability.is_some() && target_ability != self_ability {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            if attacker_is_player {
                b.player.ability = target_ability;
            } else {
                b.enemy.ability = target_ability;
            }
            steps.push(Step::ShowText("It copied its foe's ability!".into()));
        } else {
            // `BattleScript_EffectRolePlay` (:2346
            // `trycopyability BattleScript_ButItFailed` < :2347).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // PERISH_SONG: both sides get a 3-turn countdown (SOUNDPROOF
    // sides are skipped; an already-sung side fails).
    if matches!(move_effect(&mv), MoveEffect::PerishSong) {
        if !followup{context.pp(b,&mv,false);}
        let affected=b.try_set_perish_song();
        // Native Cmd_trysetperishsong calls this separate leaf even when all
        // battlers already have Perish Song or SOUNDPROOF rejects the effect.
        b.reduce_perish_pressure(attacker_is_player);
        if affected {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("All affected POKéMON will\nfaint in three turns!".into()));
            // Original BattleScript_PerishSongLoop visits each SOUNDPROOF
            // bearer after the success message, independently of old status.
            for player in [true,false] {
                let mon=if player {&b.player}else {&b.enemy};
                if mon.ability.as_deref()==Some("SOUNDPROOF") {
                    let name=if player {mon.display_name().to_string()}else {b.foe_name()};
                    steps.push(Step::ShowTextPage(format!("{name}'s SOUNDPROOF"),"blocks PERISH SONG!".into()));
                }
            }
        } else {
            // `BattleScript_EffectPerishSong` (:1567
            // `trysetperishsong BattleScript_ButItFailed` < :1568).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // Two-turn charge family: charge on the first use (with the
    // SkullBash def boost), release on the second.
    let charge_release = matches!(move_effect(&mv), MoveEffect::ChargeUp | MoveEffect::SolarBeam)
        && if attacker_is_player { b.player_chargeup.as_deref() } else { b.enemy_chargeup.as_deref() }
            == Some(mv_name.as_str());
    if matches!(move_effect(&mv), MoveEffect::ChargeUp)
        || matches!(move_effect(&mv), MoveEffect::SolarBeam) && (b.eff_weather() != 2 || charge_release)
    {
        let charge = if attacker_is_player {
            &mut b.player_chargeup
        } else {
            &mut b.enemy_chargeup
        };
        if charge.as_deref() == Some(mv_name.as_str()) {
            *charge = None; // release turn: fall through to damage
        } else {
            *charge = Some(mv_name.clone());
            if !rebound && !followup {
                context.pp(b,&mv,false);

            }
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            if mv.effect == "EFFECT_SKULL_BASH" {
                let (stages_self, is_player_self) = if attacker_is_player {
                    (&mut b.player_stages, true)
                } else {
                    (&mut b.enemy_stages, false)
                };
                if stages_self.modify(StatKind::Defense, 1) {
                    steps.push(Step::StatChange {
                        is_player_target: is_player_self,
                        text: "Defense rose!".into(),
                    });
                }
                steps.push(Step::ShowText("It tightened its shell!".into()));
            } else if mv.name == "SOLAR_BEAM" {
                steps.push(Step::ShowText("The light was absorbed!".into()));
            } else {
                steps.push(Step::ShowText("It is charging!".into()));
            }
            return;
        }
    }
    // CONVERSION: the user becomes the foe's type(s).
    if matches!(move_effect(&mv), MoveEffect::Conversion) {
        let foe_types = if attacker_is_player {
            b.enemy.type_ids.clone()
        } else {
            b.player.type_ids.clone()
        };
        let me = if attacker_is_player { &mut b.player } else { &mut b.enemy };
        if !foe_types.is_empty() {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            me.type_ids = foe_types;
            steps.push(Step::ShowText("It transformed into the foe's type!".into()));
        } else {
            // `BattleScript_EffectConversion` (:662
            // `tryconversiontypechange BattleScript_ButItFailed` < :663).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    if matches!(move_effect(&mv),MoveEffect::MirrorMove) {
        if b.live_strike_execution {
            steps.push(Step::ArmSinglePresent(Box::new(present::Present::mirror_move(b, context.clone()))));
            return;
        }
        steps.extend(context.attack_string(b));
        if let Some(name)=b.single_history.mirror.choose(usize::from(!attacker_is_player), &mut b.rng) {
            context.set_called(b,pokedex,name,None,false);context.activate_called();
        } else {context.pp(b,&mv,true);b.native_single_move_flag(0x20); steps.push(Step::ShowText("The MIRROR MOVE failed!".into()));}
        return;
    }
    // MUD_SPORT / WATER_SPORT: 5-turn field halvers (the side
    // owning the sport is protected; repeat fails).
    if let MoveEffect::Sport { electric } = move_effect(&mv) {
        let t = if attacker_is_player {
            if electric { &mut b.player_mud_sport } else { &mut b.player_water_sport }
        } else if electric {
            &mut b.enemy_mud_sport
        } else {
            &mut b.enemy_water_sport
        };
        if *t == 0 {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *t = 5;
            steps.push(Step::ShowText(if electric {
                "A MUD SPORT was raised!".into()
            } else {
                "A WATER SPORT was raised!".into()
            }));
        } else {
            // `BattleScript_EffectWaterSport` (:2625
            // `settypebasedhalvers BattleScript_ButItFailed` < :2626).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // IMPRISON: the user's known moves are barred to the foe.
    if matches!(move_effect(&mv), MoveEffect::Imprison) {
        let f = if attacker_is_player { &mut b.player_imprison } else { &mut b.enemy_imprison };
        if !*f {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *f = true;
            steps.push(Step::ShowText("It imprisoned the foe's moves!".into()));
        } else {
            // `BattleScript_EffectImprison` (:2508
            // `tryimprison BattleScript_ButItFailed` < :2509).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // SNATCH: arm the steal for this turn.
    if matches!(move_effect(&mv), MoveEffect::Snatch) {
        // trysetsnatch sets ppNotAffectedByPressure before either exit;
        // both scripts then run attackstring/ppreduce exactly once.
        context.pp(b,&mv,true);
        let last_battler=attacker_is_player!=b.last_player_first;
        let c = if attacker_is_player { &mut b.player_snatch } else { &mut b.enemy_snatch };
        if !*c && !last_battler {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *c = true;
            steps.push(Step::ShowText("It waited for a move to SNATCH!".into()));
        } else {
            // `BattleScript_EffectSnatch` (:2540
            // `trysetsnatch BattleScript_ButItFailedAtkStringPpReduce`
            // < :2543).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // MAGIC_COAT: arm the deflect for this turn.
    if matches!(move_effect(&mv), MoveEffect::MagicCoat) {
        // Cmd_trysetmagiccoat first targets its user and exempts setup
        // from Pressure, including the final-action failure path.
        context.target=usize::from(!attacker_is_player);
        context.pp(b,&mv,true);
        let last_battler=attacker_is_player!=b.last_player_first;
        let c = if attacker_is_player { &mut b.player_magic_coat } else { &mut b.enemy_magic_coat };
        if !*c && !last_battler {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *c = true;
            steps.push(Step::ShowText("It prepared a MAGIC COAT!".into()));
        } else {
            // `BattleScript_EffectMagicCoat` (:2389
            // `trysetmagiccoat BattleScript_ButItFailedAtkStringPpReduce`
            // < :2392).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // SPIKES: lay a layer on the foe's side; only a third layer
    // already down turns the move away (`Cmd_trysetspikes`,
    // src/battle_script_commands.c:8110-8124), and every successful
    // layer prints the scatter line (`BattleScript_EffectSpikes`,
    // data/battle_scripts_1.s:1540-1548).
    if matches!(move_effect(&mv), MoveEffect::Spikes) {
        let l = if attacker_is_player { &mut b.player_spikes } else { &mut b.enemy_spikes };
        if *l >= 3 {
            // `trysetspikes BattleScript_ButItFailedAtkStringPpReduce`
            // (data/battle_scripts_1.s:1540-1549): the three-layer exit
            // prints the attack string and fails; the `attackanimation`
            // stands after it, on the layer-laid path alone.
            steps.extend(context.attack_string(b));
            context.pp(b, &mv, false);
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        } else {
            *l += 1;
            push_attack!(b, steps, Step::Attack {
                attacker_is_player,
                move_name: mv_name.clone(),
                damage: 0,
                eff_x10: 10,
                missed: false,
                dyn_power: None,
            });
            context.pp(b, &mv, false);
            steps.push(Step::ShowText("Spikes were scattered around the foe's side!".into()));
        }
        return;
    }
    // Leech Seed: substitute first, then accuracy, then the native
    // seeded/Grass string table. Grass accuracy is not HUSTLE-lowered.
    if matches!(move_effect(&mv),MoveEffect::LeechSeed) {
        spend_copy_pp(b,context,&mv,rebound || followup);
        let sub=if attacker_is_player {b.enemy_sub} else {b.player_sub};
        if sub>0 {
            b.native_single_move_flag(0x20);
            steps.extend(context.attack_string(b));
            let protected=context.protected;
            if protected && mv.protect_affected {
                let name=if attacker_is_player {b.foe_name()} else {b.player.display_name().to_string()};
                steps.push(Step::ShowTextPage(name,"protected itself!".into()));
            } else {steps.push(Step::ShowText("But it failed!".into()));}
            return;
        }
        let protected=context.protected;
        let locked=if attacker_is_player {b.player_lock_enemy>0} else {b.enemy_lock_player>0};
        let semi=semi_target_move(b, attacker_is_player).is_some();
        let hit=if protected && mv.protect_affected {false} else if locked {true} else if semi {false} else {
            let (actor,target,acc,evasion,foresight)=if attacker_is_player {
                (&b.player,&b.enemy,b.player_stages.accuracy,b.enemy_stages.evasion,b.enemy_foresight)
            } else {(&b.enemy,&b.player,b.enemy_stages.accuracy,b.player_stages.evasion,b.player_foresight)};
            let chance=firered_data::battle::status_accuracy(actor,acc,target,evasion,foresight,b.eff_weather(),90,false);
            move_hits(chance,b.rng.next(100))
        };
        if !hit { b.native_single_move_flag(1); b.native_single_clear_incoming(context.target); }
        let (target,seeded)=if attacker_is_player {(&b.enemy,&mut b.enemy_seeded)} else {(&b.player,&mut b.player_seeded)};
        let name=target.display_name().to_string();
        if !hit || *seeded {
            b.native_single_move_flag(1);
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowTextPage(format!("{name} evaded"),"the attack!".into()));return;
        }
        if target.type_ids.contains(&grass_id(pokedex)) {
            b.native_single_move_flag(1);
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowTextPage("It doesn't affect".into(),format!("{name}…")));return;
        }
        *seeded=true;
        push_attack!(b,steps,Step::Attack {attacker_is_player,move_name:mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
        steps.push(Step::SeedPlant {is_player_target:!attacker_is_player});return;
    }
    // Attract: accuracy precedes ability/gender/repeat gates. It
    // targets the bearer even through a substitute, unlike TRICK.
    if matches!(move_effect(&mv),MoveEffect::Attract) {
        spend_copy_pp(b,context,&mv,rebound || followup);
        let protected=context.protected;
        let target_name=if attacker_is_player {b.foe_name()} else {b.player.display_name().to_string()};
        if protected && mv.protect_affected {
            b.native_single_move_flag(1); b.native_single_clear_incoming(context.target);
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowTextPage(target_name,"protected itself!".into()));return;
        }
        let locked=if attacker_is_player {b.player_lock_enemy>0} else {b.enemy_lock_player>0};
        let semi=semi_target_move(b, attacker_is_player).is_some();
        let hit=if locked {true} else if semi {false} else {
            let (actor,target,acc,evasion,foresight)=if attacker_is_player {
                (&b.player,&b.enemy,b.player_stages.accuracy,b.enemy_stages.evasion,b.enemy_foresight)
            } else {(&b.enemy,&b.player,b.enemy_stages.accuracy,b.player_stages.evasion,b.player_foresight)};
            let chance=firered_data::battle::normal_status_accuracy(actor,acc,target,evasion,foresight,b.eff_weather());
            move_hits(chance,b.rng.next(100))
        };
        if !hit {
            b.native_single_move_flag(1); b.native_single_clear_incoming(context.target);
            steps.extend(context.attack_string(b));
            let actor=if attacker_is_player {b.player.display_name().to_string()} else {b.foe_name()};
            steps.push(Step::ShowTextPage(format!("{actor}'s"),"attack missed!".into()));return;
        }
        let (actor,target,love)=if attacker_is_player {(&b.player,&b.enemy,&mut b.enemy_love)}
            else {(&b.enemy,&b.player,&mut b.player_love)};
        if abilities::oblivious(target.ability.as_deref()) {
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowTextPage(format!("{target_name}'s OBLIVIOUS"),"prevents romance!".into()));return;
        }
        if *love>0 || !matches!((actor.female,target.female),(Some(a),Some(d)) if a!=d) {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return;
        }
        *love=1;
        push_attack!(b,steps,Step::Attack {attacker_is_player,move_name:mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
        steps.push(Step::ShowTextPage(target_name,"fell in love!".into()));return;
    }
    // EffectMeanLook uses NO_ACC_CALC, not the move's listed 100:
    // semi-invulnerability -> protection -> existing trap/substitute.
    if matches!(move_effect(&mv),MoveEffect::MeanLook) {
        spend_copy_pp(b,context,&mv,rebound || followup);
        let semi=semi_target_move(b, attacker_is_player).is_some();
        let protected=context.protected;
        let locked=if attacker_is_player {b.enemy_locked} else {b.player_locked};
        let sub=if attacker_is_player {b.enemy_sub} else {b.player_sub};
        if semi || (protected && mv.protect_affected) || locked || sub>0 {
            steps.extend(context.attack_string(b));
            if !semi && protected && mv.protect_affected {
                let name=if attacker_is_player {b.foe_name()} else {b.player.display_name().to_string()};
                steps.push(Step::ShowTextPage(name,"protected itself!".into()));
            } else {b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));}
            return;
        }
        if attacker_is_player {b.enemy_locked=true;} else {b.player_locked=true;}
        push_attack!(b,steps,Step::Attack {attacker_is_player,move_name:mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
        let name=if attacker_is_player {b.foe_name()} else {b.player.display_name().to_string()};
        steps.push(Step::ShowTextPage(format!("{name} can't"),"escape now!".into()));
        return;
    }
    // TRICK: swap the held items (STICKY_HOLD blocks; a double
    // empty pair fails, decomp tryswapitems).
    if matches!(move_effect(&mv), MoveEffect::Trick) {
        // ppreduce precedes tryswapitems, including its tower failure.
        spend_copy_pp(b,context,&mv,rebound || followup);
        // Script order: substitute -> accuracycheck -> tryswapitems.
        let sub=if attacker_is_player {b.enemy_sub} else {b.player_sub};
        if sub>0 {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return;
        }
        let protected=context.protected;
        if protected && mv.protect_affected {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(1);
            let name=if attacker_is_player {b.foe_name()} else {b.player.display_name().to_string()};
            steps.push(Step::ShowTextPage(name,"protected itself!".into()));return;
        }
        let locked=if attacker_is_player {b.player_lock_enemy>0} else {b.enemy_lock_player>0};
        let semi=semi_target_move(b, attacker_is_player).is_some();
        let hit=if locked {true} else if semi {false} else {
            let (actor,target,acc,evasion,foresight)=if attacker_is_player {
                (&b.player,&b.enemy,b.player_stages.accuracy,b.enemy_stages.evasion,b.enemy_foresight)
            } else {(&b.enemy,&b.player,b.enemy_stages.accuracy,b.player_stages.evasion,b.player_foresight)};
            let chance=firered_data::battle::normal_status_accuracy(actor,acc,target,evasion,foresight,b.eff_weather());
            move_hits(chance,b.rng.next(100))
        };
        if !hit {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(1);
            let name=if attacker_is_player {b.player.display_name().to_string()} else {b.foe_name()};
            steps.push(Step::ShowTextPage(format!("{name}'s"),"attack missed!".into()));return;
        }
        steps.extend(context.attack_string(b));
        if b.live_strike_execution {
            steps.push(Step::SingleTryTrick {player: attacker_is_player, move_name: mv_name});
        } else {
            b.single_try_trick(attacker_is_player, mv_name, steps);
        }
        return;
    }
    // UPROAR: the shout locks its user in for 2..5 turns. The ROM's
    // script sets the lock (`MOVE_EFFECT_UPROAR`,
    // battle_script_commands.c:2440-2454) and then **hits** either way
    // (`jumpifstatus2 BS_ATTACKER, STATUS2_MULTIPLETURNS,
    // BattleScript_UproarHit`, data/battle_scripts_1.s:2068-2077) — the
    // port used to swallow the damage on the locked turns.
    if matches!(move_effect(&mv), MoveEffect::Uproar) {
        let fresh = if attacker_is_player {
            b.player_uproar == 0
        } else {
            b.enemy_uproar == 0
        };
        if fresh {
            // STATUS2_UPROAR_TURN((Random() & 3) + 2) — 2..5 turns.
            let turns = 2 + b.rng.next(4) as u8;
            if attacker_is_player {
                b.player_uproar = turns;
            } else {
                b.enemy_uproar = turns;
            }
            // STRINGID_PKMNCAUSEDUPROAR = "{X} caused an UPROAR!"
            // (battle_message.c:166, BattleScript_MoveEffectUproar).
            let name = if attacker_is_player {
                b.player.display_name().to_string()
            } else {
                b.enemy.display_name().to_string()
            };
            steps.push(Step::ShowText(format!("{name} caused an UPROAR!")));
        }
        // fall through: the shout lands its damage this turn too
    }
    // RAGE: while raging, each hit taken raises Attack one stage.
    if matches!(move_effect(&mv), MoveEffect::Rage) {
        let r = if attacker_is_player { &mut b.player_rage } else { &mut b.enemy_rage };
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if !*r {
            *r = true;
            steps.push(Step::ShowText("It flew into a rage!".into()));
        } else {
            steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // REFRESH: cure own poison/burn/paralysis (fails when clean).
    if matches!(move_effect(&mv), MoveEffect::Refresh) {
        let status = if attacker_is_player { b.player_status } else { b.enemy_status };
        if matches!(status, StatusCondition::Poison | StatusCondition::Burn | StatusCondition::Paralysis) {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            if attacker_is_player {
                b.player_status = StatusCondition::None;
            } else {
                b.enemy_status = StatusCondition::None;
            }
            steps.push(Step::ShowText("It was refreshed!".into()));
        } else {
            // `BattleScript_EffectRefresh` (:2519
            // `cureifburnedparalysedorpoisoned BattleScript_ButItFailed`
            // < :2520).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // INGRAIN: recover 1/16 max at each turn end (fail when rooted).
    if matches!(move_effect(&mv), MoveEffect::Ingrain) {
        if !followup{context.pp(b,&mv,false);}
        let root = if attacker_is_player { &mut b.player_ingrain } else { &mut b.enemy_ingrain };
        if !*root {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *root = true;
            steps.push(Step::ShowText("It planted its roots!".into()));
        } else {
            // `BattleScript_EffectIngrain` (:2376
            // `trysetroots BattleScript_ButItFailed` < :2377).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    if matches!(move_effect(&mv),MoveEffect::SleepTalk) {
        let asleep=matches!(if attacker_is_player{b.player_status}else{b.enemy_status},StatusCondition::Sleep(_));
        if asleep {steps.push(Step::ShowText(format!("{} is fast asleep!",if attacker_is_player{b.player.display_name().to_string()}else{b.foe_name()})));}
        steps.extend(context.attack_string(b));
        context.pp(b,&mv,false);
        if !asleep {b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return;}
        context.marker|=native_pp::NO_PP;
        if !native_action::choose_sleep_talk(b,pokedex,context) {
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return;
        }
        steps.push(Step::Attack{attacker_is_player,move_name:mv_name,damage:0,eff_x10:10,missed:false,dyn_power:None});
        return;
    }
    // CHARGE (Cmd_setcharge, battle_script_commands.c:8709-8714): the
    // two-turn STATUS3_CHARGED_UP timer is re-armed; the ROM's script
    // has no failure path, so a second CHARGE just resets it.
    if matches!(move_effect(&mv), MoveEffect::Charge) {
        let name = if attacker_is_player {
            b.player.display_name().to_string()
        } else {
            b.enemy.display_name().to_string()
        };
        if attacker_is_player {
            b.player_charged = 2;
        } else {
            b.enemy_charged = 2;
        }
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        // STRINGID_PKMNCHARGINGPOWER = "{X} began charging power!"
        steps.push(Step::ShowText(format!("{name} began charging power!")));
        return;
    }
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
        return;
    }
    // TORMENT: the target may not repeat its previous move.
    if matches!(move_effect(&mv), MoveEffect::Torment) {
        let t = if attacker_is_player { &mut b.enemy_tormented } else { &mut b.player_tormented };
        if !*t {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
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
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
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
            return;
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
        return;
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
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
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
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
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
        if b.is_trainer {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        } else {
            push_attack!(b, steps, Step::Attack {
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
        return;
    }
    // HAZE: every stat stage on both sides resets (normalisebuffs).
    if matches!(move_effect(&mv), MoveEffect::Haze) {
        b.player_stages = StatStages::default();
        b.enemy_stages = StatStages::default();
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("All stat changes were eliminated!".into()));
        return;
    }
    // PSYCH_UP: copy the foe's stat stages (fails when equal).
    if matches!(move_effect(&mv), MoveEffect::PsychUp) {
        let (mine, theirs) = if attacker_is_player {
            (&mut b.player_stages, &b.enemy_stages)
        } else {
            (&mut b.enemy_stages, &b.player_stages)
        };
        if *mine != *theirs {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *mine = *theirs;
            steps.push(Step::ShowText("It copied the foe's stat changes!".into()));
        } else {
            // `BattleScript_EffectPsychUp` (:1790 `copyfoestats
            // BattleScript_ButItFailed` < :1791).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // jumpifnodamage reads the current physical/special buckets;
    // substitute and passive damage never fill them. On failure the
    // script pays PP and prints lost focus without an attack animation.
    if mv.effect == "EFFECT_FOCUS_PUNCH" && b.took_body_damage(attacker_is_player) {
        if !rebound && !followup {spend_copy_pp(b,context,&mv, false);}
        steps.push(Step::ShowText("It lost its focus!".into()));
        return;
    }
    // RECYCLE: restore the hold item consumed last turn (fails when
    // nothing was consumed or an item is already held).
    if matches!(move_effect(&mv), MoveEffect::Recycle) {
        let (held, last) = if attacker_is_player {
            (&mut b.player.held_item, &mut b.player_last_consumed)
        } else {
            (&mut b.enemy.held_item, &mut b.enemy_last_consumed)
        };
        if held.is_none() && last.is_some() {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            *held = last.take();
            let item = held.clone();
            b.write_single_item_packet(usize::from(!attacker_is_player), item);
            steps.push(Step::ShowText("It recycled the item!".into()));
        } else {
            // `BattleScript_EffectRecycle` (:2402
            // `tryrecycleitem BattleScript_ButItFailed` < :2403).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // GRUDGE: arm the revenge flag (fails if already armed).
    if matches!(move_effect(&mv), MoveEffect::Grudge) {
        let armed = if attacker_is_player { &mut b.player_grudge } else { &mut b.enemy_grudge };
        if !*armed {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
    }
    // DESTINY_BOND: arm the tandem flag.
    if matches!(move_effect(&mv), MoveEffect::DestinyBond) {
        let armed = if attacker_is_player { &mut b.player_destiny } else { &mut b.enemy_destiny };
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if !*armed {
            *armed = true;
            steps.push(Step::ShowText("The foe is trying to take its attacker with it!".into()));
        } else {
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // STOCKPILE: bank a charge (max 3).
    if matches!(move_effect(&mv), MoveEffect::Stockpile) {
        if !followup {context.pp(b,&mv,false);}
        let count = if attacker_is_player { &mut b.player_stockpile } else { &mut b.enemy_stockpile };
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if *count < 3 {
            *count += 1;
            steps.push(Step::ShowText("It stockpiled!".into()));
        } else {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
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
                steps.push(Step::ArmSingleMoveHeal(Box::new(prepared)));return;
            }
            *hp += heal.min(max_hp.saturating_sub(*hp));
            *count = 0;
            push_attack!(b, steps, Step::Attack {
                attacker_is_player,
                move_name: mv_name.clone(),
                damage: 0,
                eff_x10: 10,
                missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("It regained health!".into()));
        }
        return;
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
            return;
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
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
    }
    // TAUNT: the target can't use non-damaging moves for 2 turns.
    if matches!(move_effect(&mv), MoveEffect::Taunt) {
        let t = if attacker_is_player { &mut b.enemy_taunted } else { &mut b.player_taunted };
        if *t == 0 {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
    }
    // MIST: 5 turns of stat-drop protection for the user's side.
    if matches!(move_effect(&mv), MoveEffect::Mist) {
        let t = if attacker_is_player { &mut b.player_mist } else { &mut b.enemy_mist };
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if *t == 0 {
            *t = 5;
            steps.push(Step::ShowText("A mist shrouded the team!".into()));
        } else {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
    }
    // SAFEGUARD: 5 turns of status protection for the user's side.
    if matches!(move_effect(&mv), MoveEffect::Safeguard) {
        let t = if attacker_is_player { &mut b.player_safeguard } else { &mut b.enemy_safeguard };
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if *t == 0 {
            *t = 5;
            steps.push(Step::ShowText("The team became cloaked in a mystical veil!".into()));
        } else {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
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
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
    }
    // MIND_READER/LOCK_ON (Cmd_setalwayshitflag): the user's next
    // strike never misses — a two-turn mark, ticked by ENDTURN_LOCK_ON.
    if matches!(move_effect(&mv), MoveEffect::LockOn) {
        if attacker_is_player {
            b.player_lock_enemy = 2;
        } else {
            b.enemy_lock_player = 2;
        }
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("It took aim!".into()));
        return;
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
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return;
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
            return;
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
            return;
        }
        if let Some(slot) = context.current_slot {
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
    }
    // PAIN_SPLIT: both mons end at the average HP (fails on equal HP).
    if matches!(move_effect(&mv), MoveEffect::PainSplit) {
        if b.player.hp != b.enemy.hp {
            let avg = ((b.player.hp as u32 + b.enemy.hp as u32) / 2) as u16;
            // `BattleScript_EffectPainSplit` (:1245/:1248) is a pair of
            // `datahpupdate`s: the side the split *drops* banks the
            // difference, the side it heals does not (`gBattleMoveDamage
            // < 0` never accumulates).
            b.bide_feed(true, b.player.hp.saturating_sub(avg) as u32);
            b.bide_feed(false, b.enemy.hp.saturating_sub(avg) as u32);
            b.player.hp = avg;
            b.enemy.hp = avg;
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            steps.push(Step::ShowText("The two mons shared their pain!".into()));
        } else {
            // `BattleScript_EffectPainSplit` (:1239 `accuracycheck` and
            // :1240 `painsplitdmgcalc`, both `BattleScript_ButItFailed`,
            // `< :1241`'s `attackanimation`).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return;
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
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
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
            return;
        }
        let ability=if attacker_is_player {b.player.ability.as_deref()}else {b.enemy.ability.as_deref()};
        if ability!=Some("SOUNDPROOF")&&(b.player_uproar!=0||b.enemy_uproar!=0) {
            steps.extend(context.attack_string(b));
            let first_uproar_is_player=b.player_uproar!=0;
            // gUproarAwakeStringIds: battle_message.c:172-174.
            steps.push(Step::ShowText(if first_uproar_is_player==attacker_is_player {
                format!("But {actor} can't\nsleep in an UPROAR!")
            } else {format!("But the UPROAR kept\n{actor} awake!")}));
            return;
        }
        if matches!(ability,Some("INSOMNIA"|"VITAL_SPIRIT")) {
            context.last_used_ability=native_action::ability_id(ability);
            b.native_last_used_ability=context.last_used_ability;
            let label=ability.unwrap().replace('_'," ");
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowText(format!("{actor} stayed awake\nusing its {label}!")));
            return;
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
            return;
        }
        if b.live_strike_execution {
            let status=if attacker_is_player {b.player_status}else {b.enemy_status};
            let prepared=move_heal::MoveHeal::new(b,context,max_hp,Some(!matches!(status,StatusCondition::None|StatusCondition::Sleep(_))),0);
            steps.push(Step::ArmSingleMoveHeal(Box::new(prepared)));return;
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
        push_attack!(b, steps, Step::Attack {
            attacker_is_player,
            move_name: mv_name.clone(),
            damage: 0,
            eff_x10: 10,
            missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("Rested and regained health!".into()));
        return;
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
            return;
        }
        push_attack!(b, steps, Step::Attack {attacker_is_player, move_name: mv_name.clone(),
            damage:0, eff_x10:10, missed:false, dyn_power:None});
        let text = b.copy_single_transform(pokedex, attacker_is_player, false)
            .unwrap_or_else(|| "But it failed!".into());
        steps.push(Step::ShowText(text));
        return;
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
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return;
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
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(),
            damage: 0, eff_x10: 10, missed: false, dyn_power: None });
        if !success { b.native_single_move_flag(1); }
        steps.push(Step::ShowText(if !success { "But it failed!" }
            else if move_effect(&mv) == MoveEffect::Endure { "Braced itself!" }
            else { "Protected itself!" }.into()));
        return;
    }
    // Move scripts set their semi-invulnerable damage multiplier
    // before accuracycheck. Lock-On bypasses the miss, not this bonus.
    let invuln_mult = semi_invul_bonus(&mv_name, semi_target_move(b, attacker_is_player));
    let locked_target = if attacker_is_player { b.player_lock_enemy > 0 }
        else { b.enemy_lock_player > 0 };
    let semi_miss = invuln_mult == 0
        && semi_target_move(b, attacker_is_player).is_some() && !locked_target;
    // PP comes off *before* the target-side ability blocks: the ROM's
    // `ppreduce` sits at the head of every move script, so a strike
    // that DAMP / STURDY / SOUNDPROOF / a shield turns aside still
    // costs its PP (BattleScript_EffectExplosion:379,
    // BattleScript_SoundproofProtected:4121-4123).
    //
    // The cost follows `Cmd_ppreduce`'s target-class switch
    // (battle_script_commands.c:1123-1144): one, plus one per PRESSURE
    // bearer the move's scope covers — the opposing side for
    // MOVE_TARGET_BOTH / OPPONENTS_FIELD, every other battler for
    // FOES_AND_ALLY, otherwise just the chosen target.
    //
    // The rebound channel (snatched/bounced replay) spends no PP and
    // leaves gLastMoves untouched (M352 semantics).
    let rampage_continuing = move_effect(&mv) == MoveEffect::Rampage
        && (if attacker_is_player { b.player_rampage } else { b.enemy_rampage }) > 0;
    let bide_continuing = move_effect(&mv) == MoveEffect::Bide
        && (if attacker_is_player { b.bide_phase } else { b.enemy_bide_phase }) != 0;
    if !rebound && !followup && !semi_release && !charge_release && !bide_continuing {
        // Single battle: every scope collapses onto the one foe, and a
        // self-directed move has no second battler to bill (the ROM's
        // `gBattlerAttacker != gBattlerTarget` guard).
        let counter_failed = match (attacker_is_player, move_effect(&mv)) {
            (true, MoveEffect::Counter) => b.player_took_phys == 0 || b.enemy.hp == 0,
            (false, MoveEffect::Counter) => b.enemy_took_phys == 0 || b.player.hp == 0,
            (true, MoveEffect::MirrorCoat) => b.player_took_special == 0 || b.enemy.hp == 0,
            (false, MoveEffect::MirrorCoat) => b.enemy_took_special == 0 || b.player.hp == 0,
            _ => false,
        };
        if !rampage_continuing && (mv.effect!="EFFECT_ROLLOUT"||if attacker_is_player{b.rollout_count==0}else{b.enemy_rollout_count==0}) {
            context.pp(b,&mv,counter_failed);
        }
        // Record the move each side truly attempted (TORMENT uses it).

    }

    // Bide's storing/empty-counter scripts never run accuracycheck.
    // Continuations enter through CANCELLER_BIDE and have no ppreduce;
    // clear the lock before the damaging release's target gates.
    let bide_damage = if move_effect(&mv) == MoveEffect::Bide {
        let (phase, stored, lock) = if attacker_is_player {
            (&mut b.bide_phase, &mut b.bide_stored, &mut b.bide_lock)
        } else {
            (&mut b.enemy_bide_phase, &mut b.enemy_bide_stored, &mut b.enemy_bide_lock)
        };
        if *phase < 3 {
            if *phase == 0 {
                *phase = 1;
                *stored = 0;
                *lock = Some(mv_name.clone());
            } else {
                *phase += 1;
            }
            if bide_continuing {
                // CANCELLER_BIDE's storing return precedes the original
                // attackcanceler OBEYS assignment. The release re-enters it.
                context.obeyed = false;
                context.marker &= !native_action::OBEYS;
            }
            if !bide_continuing {
                push_attack!(b, steps, Step::Attack { attacker_is_player,
                    move_name: mv_name.clone(), damage: 0, eff_x10: 10,
                    missed: false, dyn_power: None });
            }
            steps.push(Step::ShowText("Biding its time!".into()));
            return;
        }
        let damage = stored.saturating_mul(2).min(u16::MAX as u32) as u16;
        *phase = 0;
        *stored = 0;
        *lock = None;
        steps.push(Step::ShowText("The bide attack returned!".into()));
        if damage == 0 {
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return;
        }
        damage
    } else { 0 };

    // TripleKick initializes its series before the accuracy gate,
    // including a first miss or a Protect result.
    if mv.effect == "EFFECT_TRIPLE_KICK" {
        if let Some(s) = series.as_deref_mut() { s.entered = true; }
    }
    // Failed damage calculators mark ppNotAffectedByPressure and
    // branch before accuracycheck, even if the target used Protect.
    if matches!(move_effect(&mv), MoveEffect::Counter | MoveEffect::MirrorCoat) {
        let taken = match (attacker_is_player, move_effect(&mv)) {
            (true, MoveEffect::Counter) => b.player_took_phys,
            (false, MoveEffect::Counter) => b.enemy_took_phys,
            (true, _) => b.player_took_special,
            (false, _) => b.enemy_took_special,
        };
        let target_hp = if attacker_is_player { b.enemy.hp } else { b.player.hp };
        if taken == 0 || target_hp == 0 {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return;
        }
    }

    // Endeavor checks the health difference after spending PP but
    // before accuracy/typecalc (including the ability notice).
    if mv.effect == "EFFECT_ENDEAVOR" {
        let (user, target) = if attacker_is_player { (&b.player, &b.enemy) }
            else { (&b.enemy, &b.player) };
        if target.hp <= user.hp {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return;
        }
    }
    // DAMP (Cmd_tryexplosion, battle_script_commands.c:6261-6289):
    // any battler on the field with DAMP stops EXPLOSION/SELF_DESTRUCT
    // before the user can spend its HP.
    if matches!(move_effect(&mv), MoveEffect::Explosion) {
        let (atk_mon_name, def_mon_name) = if attacker_is_player {
            (b.player.display_name().to_string(), b.enemy.display_name().to_string())
        } else {
            (b.enemy.display_name().to_string(), b.player.display_name().to_string())
        };
        let (atk_ability, def_ability) = if attacker_is_player {
            (b.player.ability.as_deref(), b.enemy.ability.as_deref())
        } else {
            (b.enemy.ability.as_deref(), b.player.ability.as_deref())
        };
        let holder = if abilities::blocks_explosion(atk_ability) {
            Some(atk_mon_name.clone())
        } else if abilities::blocks_explosion(def_ability) {
            Some(def_mon_name.clone())
        } else {
            None
        };
        if let Some(holder) = holder {
            // `BattleScript_DampStopsExplosion` (:4035-4039) is a bare
            // `printstring`; nothing animates.
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowText(format!(
                "{holder}'s DAMP prevents {atk_mon_name} from using {mv_name}!"
            )));
            return;
        }
    }
    let exploding = matches!(move_effect(&mv), MoveEffect::Explosion);
    if exploding {
        steps.extend(context.attack_string(b));
        steps.push(Step::ExplosionHpZero { is_player: attacker_is_player });
        if attacker_is_player { b.player.hp = 0; b.party[0].hp = 0; }
        else { b.enemy.hp = 0; }
    }
    // The defender shielded this turn: absorb the strike — but
    // only moves flagged PROTECT_AFFECTED (self-boosts and the like
    // pass through, Gen3 rules).
    let defender_protected=context.protected;
    if defender_protected && mv.protect_affected && (!mv.target_user || bide_damage > 0) {
        b.native_single_move_flag(1);
        b.native_single_clear_incoming(context.target);
        rampage_miss_pp(b,context,&mv, rampage_continuing && !rebound);
        if matches!(move_effect(&mv), MoveEffect::Rollout | MoveEffect::Rampage) { b.cancel_multi_turn(attacker_is_player); }
        // `Cmd_attackcanceler` (src/battle_script_commands.c:896-906)
        // marks the strike `MOVE_RESULT_MISSED` and
        // `gBattleCommunication[MISS_TYPE] = B_MSG_PROTECTED`, then
        // only steps its own command.  `accuracycheck` hands the PC to
        // `JumpIfMoveFailed`'s *failure* address, because
        // `MOVE_RESULT_MISSED` is one of `MOVE_RESULT_NO_EFFECT`'s own
        // bits (include/constants/battle.h:203) — so the script lands on
        // `BattleScript_PrintMoveMissed` (data/battle_scripts_1.s:
        // 276-285): `attackstring` → `ppreduce` (above) → pause →
        // `resultmessage` → `waitmessage`, and **never reaches
        // `attackanimation`**.  "X used MOVE!" then
        // `sText_PkmnProtectedItself` ("{defender}\nprotected itself!",
        // src/battle_message.c:66) — the shield shows no move animation
        // (the counter-evidence is M1051 §4.1).
        let defender = if attacker_is_player {
            b.foe_name()
        } else {
            b.player.display_name().to_string()
        };
        if !exploding { steps.extend(context.attack_string(b)); }
        steps.push(Step::ShowTextPage(defender, "protected itself!".to_string()));
        return;
    }
    // attackstring/ppreduce and Protect precede the accuracy miss.
    if semi_miss {
        b.native_single_move_flag(1);
        b.native_single_clear_incoming(context.target);
        rampage_miss_pp(b,context,&mv, rampage_continuing && !rebound);
        push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(),
            damage: 0, eff_x10: 10, missed: true, dyn_power: None });
        steps.push(Step::ShowText("It missed because of evasiveness!".into()));
        return;
    }
    // Riders (stat/status effects) collected here, appended after the
    // Attack step in order.
    let mut riders: Vec<Step> = Vec::new();
    let mut pending_flinch=None;
    let mut pending_confusion=false;
    let mut target_faint_announced=false;
    let mut flinch_focus_band=None;
    let mut ohko_results: Vec<Step> = Vec::new();
    let mut ohko_sound = None;
    // Crit check happens before damage (attacker focus + high-crit move).
    // FORESIGHT / ODOR_SLEUTH: the *marked* battler's evasion stops
    // counting — whichever side carries the mark (`STATUS2_FORESIGHT`,
    // the accuracy half at battle_script_commands.c:1045-1052).
    let (attacker_focus, attacker_acc, attacker_eva) = if attacker_is_player {
        let eva = if b.enemy_foresight { 0 } else { b.enemy_stages.evasion };
        (b.player_focus, b.player_stages.accuracy, eva)
    } else {
        let eva = if b.player_foresight { 0 } else { b.player_stages.evasion };
        (b.enemy_focus, b.enemy_stages.accuracy, eva)
    };
    // ALWAYS_HIT (SWIFT/AERIAL_ACE): never misses.
    let mut acc_pct = if mv.effect == "EFFECT_ALWAYS_HIT" {
        100
    } else {
        accuracy_eff(mv.accuracy, attacker_acc, attacker_eva)
    };
    // MIND_READER/LOCK_ON (STATUS3_ALWAYS_HITS): the locked-in strike
    // never misses. The mark is a timer, not a one-shot — the ROM
    // never spends it on the hit, ENDTURN_LOCK_ON does.
    let locked = (attacker_is_player && b.player_lock_enemy > 0)
        || (!attacker_is_player && b.enemy_lock_player > 0);
    if locked {
        acc_pct = 100;
    }
    // Weather accuracy: THUNDER is perfect in rain and shaky in
    // harsh sunlight (Gen3).
    if mv.effect == "EFFECT_THUNDER" {
        acc_pct = match b.eff_weather() {
            1 => 100,
            2 => 50,
            _ => acc_pct,
        };
    }
    // `dynamicMoveType` for this strike (HIDDEN_POWER's IVs /
    // WEATHER_BALL's weather): every type read below — the HUSTLE
    // accuracy cut, the immunity tables, the damage core's item / sport
    // / weather / FLASH_FIRE modifiers — goes through this view, like
    // the ROM's `GET_MOVE_TYPE` (include/battle.h:463-471). `None` for
    // every move without a dynamic type.
    let mv_dyn = dynamic_move_view(
        pokedex,
        &mv,
        if attacker_is_player { &b.player.ivs } else { &b.enemy.ivs },
        b.eff_weather(),
    );
    // `mv_use` is that view for the whole strike (the damage core, the
    // item/ability chain, sports, weather, FLASH_FIRE, the immunity and
    // COLOR_CHANGE tables); `mv_dmg_class` is `Cmd_datahpupdate`'s
    // narrower one (see below).
    let mv_use = mv_dyn.clone().unwrap_or_else(|| mv.clone());
    b.native_single_move_type(mv_use.type_id);
    if mv_dyn.is_some() && (move_effect(&mv) != MoveEffect::WeatherBall || b.weather_has_effect()) {
        b.single_move_registers.dynamic_type = mv_use.type_id | 0x80
            | if matches!(move_effect(&mv), MoveEffect::HiddenPower) { 0x40 } else { 0 };
    }
    // `Cmd_datahpupdate` (battle_script_commands.c:1751-1756) splits
    // damage into the physical/special buckets Counter and Mirror Coat
    // read — through the dynamic type, *except* when
    // `F_DYNAMIC_TYPE_1` is set, which is exactly HIDDEN_POWER
    // (`Cmd_hiddenpowercalc` :8527 sets both flags,
    // `Cmd_setweatherballtype` :9352 only flag 2), so a hidden-power
    // strike books against the move table's type.
    let mv_dmg_class = if matches!(move_effect(&mv), MoveEffect::HiddenPower) {
        mv.clone()
    } else {
        mv_use.clone()
    };
    // HUSTLE: physical moves lose 20% accuracy (decomp ×80/100 —
    // `Cmd_accuracycheck`'s `IS_TYPE_PHYSICAL(type)` reads the dynamic
    // type, battle_script_commands.c:1073).
    let mv_phys = match &mv_dyn {
        Some(d) => is_physical_type(&d.move_type),
        None => is_physical(&mv),
    };
    if (if attacker_is_player { b.player.ability.as_deref() } else { b.enemy.ability.as_deref() }) == Some("HUSTLE")
        && mv_phys
    {
        acc_pct = acc_pct * 80 / 100;
    }
    // COMPOUND_EYES (attacker ×130/100) and SAND_VEIL (defender
    // ×80/100 in a sandstorm) ride on the same stage-scaled accuracy
    // (battle_script_commands.c:1069-1073).
    {
        let (atk_ability, def_ability) = if attacker_is_player {
            (b.player.ability.as_deref(), b.enemy.ability.as_deref())
        } else {
            (b.enemy.ability.as_deref(), b.player.ability.as_deref())
        };
        acc_pct = acc_pct
            * abilities::accuracy_percent(atk_ability, def_ability, b.eff_weather())
            / 100;
    }
    // The *defender's* EVASION_UP hold item (BRIGHT_POWDER param 10,
    // LAX_INCENSE param 5) scales the finished accuracy down by
    // `(100 - param)/100` — the last step of `Cmd_accuracycheck`
    // (battle_script_commands.c:1085-1090), after COMPOUND_EYES /
    // SAND_VEIL / HUSTLE.
    {
        let def_item = if attacker_is_player {
            b.enemy.held_behavior()
        } else {
            b.player.held_behavior()
        };
        let param = match def_item {
            Some("BRIGHT_POWDER") => 10,
            Some("LAX_INCENSE") => 5,
            _ => 0,
        };
        if param > 0 {
            acc_pct = acc_pct * (100 - param) / 100;
        }
    }
    // SCOPE_LENS (+1 crit stage), LUCKY_PUNCH/STICK (+2 for
    // CHANSEY/FARFETCHD) — decomp critChance accumulation.
    let held_crit = {
        let mon = if attacker_is_player { &b.player } else { &b.enemy };
        match mon.held_behavior() {
            Some("SCOPE_LENS") => 1,
            Some("LUCKY_PUNCH") if mon.species == "CHANSEY" => 2,
            Some("STICK") if mon.species == "FARFETCHD" => 2,
            _ => 0,
        }
    };
    let stage = crit_stage(attacker_focus, move_high_crit(&mv.effect))
        .saturating_add(held_crit).min(4);
    // `gDynamicBasePower` for this strike (M892): the value the
    // damage and the animation share.  Declared out here so the
    // damage block below can fill it in and the step can carry it.
    let mut dyn_power: Option<DynPower> = if let Some(power)=context.present_power {Some(DynPower {power,magnitude:None})}
    else if mv.effect == "EFFECT_PURSUIT" && b.pending_switch.is_some() && !attacker_is_player {
        Some(DynPower { power: mv.power as u16, magnitude: None })
    } else if mv.effect == "EFFECT_TRIPLE_KICK" && series.is_some() {
        Some(DynPower { power: mv.power as u16, magnitude: None })
    } else { None };
    let (damage, eff_x10, missed, crit) = if let Some(p)=context.present_damage.clone() {
        flinch_focus_band=p.band;
        if p.crit {riders.push(Step::ShowText("A critical hit!".into()));}
        if !b.live_strike_execution {
            (pending_flinch,pending_confusion,flinch_focus_band)=apply_single_riders(b,pokedex,attacker_is_player,mv_name.clone(),mv.clone(),mv_use.clone(),mv_dmg_class.clone(),p.eff_x10,&mut riders,pending_flinch,pending_confusion,flinch_focus_band,false,false);
        }
        (p.damage,p.eff_x10,false,p.crit)
    } else {match move_effect(&mv) {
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
                return;
            }
            // Native self boosts do not execute accuracycheck.
            let hit = mv.target_user || b.native_accuracy_hits(acc_pct);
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
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
                    dyn_power: None,
                });
            }
            (0, 10, false, false)
        }
        MoveEffect::MultiDrop { a: da, b: db } => {
            // TICKLE: target Attack & Defense -1 (fails at both min).
            let hit = b.native_accuracy_hits(acc_pct);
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
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
                    dyn_power: None,
                });
            }
            (0, 10, false, false)
        }
        MoveEffect::MultiBoost { a: sa, b: sb } => {
            // Two-stat self boost (BULK_UP family); fails when
            // both stats are already maxed (CantRaiseMultipleStats).
            let hit = b.native_accuracy_hits(acc_pct);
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
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
                    dyn_power: None,
                });
            }
            (0, 10, false, false)
        }
        MoveEffect::FocusEnergy => {
            // hit chance is always 100 for this move; set the flag once.
            let hit = b.native_accuracy_hits(acc_pct);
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
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: true,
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
                return;
            }
            let hit = b.native_accuracy_hits(acc_pct);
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
                return;
            }
            if let Some(turns) = b.try_confuse(target_player) {
                riders.push(Step::StatusInflict { is_player_target: target_player,
                    status: StatusCondition::Confusion(turns) });
            }
            (0, 10, false, false)
        }
        MoveEffect::InflictStatus(status) => {
            let hit = b.native_accuracy_hits(acc_pct);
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
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: !hit || immune,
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
            if subbed || !b.native_accuracy_hits(acc_pct) {
                push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(),
                    damage: 0, eff_x10: 10, missed: true, dyn_power: None });
                return;
            }
            let (stat, delta) = if mv.effect == "EFFECT_FLATTER" { (StatKind::SpAtk, 1) }
                else { (StatKind::Attack, 2) };
            let already = if target_player { b.player_confusion > 0 } else { b.enemy_confusion > 0 };
            let stages = if target_player { &mut b.player_stages } else { &mut b.enemy_stages };
            if already && stage_of(stages, stat) == 6 {
                steps.extend(context.attack_string(b));
                b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
                return;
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
            let hit = b.native_accuracy_hits(acc_pct);
            if !hit {b.native_single_move_flag(1); b.native_single_clear_incoming(context.target);}
            if hit {
                if attacker_is_player {
                    b.enemy_foresight = true;
                } else {
                    b.player_foresight = true;
                }
                riders.push(Step::ShowText("The target lost its evasiveness!".into()));
            }
            push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: !hit,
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
                return;
            }
            // The damage is *stored*, not fixed: `CalculateBaseDamage`
            // runs at the use (with the levels, stats, stages, burn and
            // GUTS of that moment) and the landing only spreads it —
            // `BattleScript_MonTookFutureAttack` runs no `typecalc`, so
            // neither STAB nor the type matchup is part of the stored
            // number. Helping Hand ×1.5 comes on top of it (:8562).
            let (atk_mon, def_mon) = if attacker_is_player {
                (badge_boosted(&b.player, true, b.badges), badge_boosted(&b.enemy, false, b.badges))
            } else {
                (badge_boosted(&b.enemy, false, b.badges), badge_boosted(&b.player, true, b.badges))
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
                pokedex,
                chart,
                &atk_mon,
                &a_stages,
                a_status,
                &def_mon,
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
            if !b.native_accuracy_hits(acc_pct) {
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
                    push_attack!(b, steps, Step::Attack { attacker_is_player,
                        move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                        missed: false, dyn_power: None });
                    steps.push(Step::ShowTextPage(format!("{name} avoided"),
                        "damage with WONDER GUARD!".into()));
                    return;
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
                return;
            } else {
                let band = target.held_behavior() == Some("FOCUS_BAND") && b.rng.next(100) < 10;
                if abilities::blocks_ohko(target.ability.as_deref()) {
                    b.native_single_move_flag(1);
                    steps.extend(context.attack_string(b));
                    steps.push(Step::ShowText(format!("{} was protected by STURDY!", target.display_name())));
                    return;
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
                    return;
                }
                let endured = if attacker_is_player {b.enemy_endure} else {b.player_endure};
                let defender = if attacker_is_player { b.foe_name() } else { b.player.display_name().to_string() };
                let mut super_effective=false;let mut not_effective=false;
                for ty in &target.type_ids {
                    let mut mono=target.clone();mono.type_ids=vec![*ty];
                    let eff=chart.effectiveness(pokedex,mv.type_id,&mono);
                    super_effective |= eff>10;not_effective |= eff<10;
                }
                ohko_sound=Some(if super_effective {20} else if not_effective {5} else {10});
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
            if !locked && !b.native_accuracy_hits(acc_pct) {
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
                    push_attack!(b, steps, Step::Attack { attacker_is_player,
                        move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                        missed: false, dyn_power: None });
                    steps.push(Step::ShowTextPage(format!("{name} avoided"),
                        "damage with WONDER GUARD!".into()));
                    return;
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
                        push_attack!(b,steps,Step::Attack {attacker_is_player,move_name:mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
                        steps.push(Step::ShowText(format!("{name} made\na SUBSTITUTE!")));
                        steps.push(Step::FinishSubstituteMove(Box::new(payload())));return;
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
                    return;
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
                    | MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. } | MoveEffect::Rampage)
                    && firered_data::wonder_guard_blocks(pokedex, chart, &mv_use, def_mon) {
                    let defender_name = def_mon.display_name().to_string();
                    b.native_single_move_flag(1);
                    b.native_single_clear_incoming(context.target);
                    push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 0, missed: false,
                        dyn_power: None,
                    });
                    steps.push(Step::ShowText(
                        format!("{} can only be hit\nby super effective moves!", defender_name),
                    ));
                    if mv.effect == "EFFECT_ROLLOUT" { b.cancel_multi_turn(attacker_is_player); }
                    return;
                }
                // Absorb abilities: the type immunity comes from the
                // chart; here the absorbing side heals 1/4 max HP
                // instead of taking nothing silently (battle ability
                // slot, Cmd_typeimmunity heal branch).
                let move_type = pokedex.type_name(mv_use.type_id);
                let absorbed = match (def_mon.ability.as_deref(), move_type) {
                    (Some("WATER_ABSORB"), Some("TYPE_WATER")) => true,
                    (Some("VOLT_ABSORB"), Some("TYPE_ELECTRIC")) => true,
                    (Some("LIGHTNING_ROD"), Some("TYPE_ELECTRIC")) => {
                        // LIGHTNING_ROD (solo battle): the draw
                        // raises Sp.Atk one stage instead of healing.
                        if !mv.target_user {
                            let (stages, is_target) = if attacker_is_player {
                                (&mut b.enemy_stages, false)
                            } else {
                                (&mut b.player_stages, true)
                            };
                            stages.modify(StatKind::SpAtk, 1);
                            riders.push(Step::StatChange {
                                is_player_target: is_target,
                                text: "SP. ATK rose!".into(),
                            });
                            riders.push(Step::ShowText("The electric move was drawn in!".into()));
                        }
                        false
                    }
                    _ => false,
                };
                // FLASH_FIRE (battle_util.c:1918-1943): the fire strike
                // is swallowed and arms the bearer's own ×1.5 boost
                // (pokemon.c:2644). A second hit is absorbed silently —
                // the RESOURCE_FLAG is read, not written, twice.
                if def_mon.ability.as_deref() == Some("FLASH_FIRE")
                    && move_type == Some("TYPE_FIRE")
                    && mv.power != 0
                {
                    push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 0, missed: false,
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
                    return;
                }
                if absorbed {
                    // Both MoveHPDrain and MonMadeMoveUseless explicitly
                    // OR DOESNT_AFFECT after the ability's healing/result.
                    b.native_single_move_flag(8);
                    push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 0, missed: false,
                        dyn_power: None,
                    });
                    let (d_hp, d_max, d_name) = if attacker_is_player {
                        let name = b.enemy.display_name().to_string();
                        (&mut b.enemy.hp, b.enemy.max_hp, name)
                    } else {
                        let name = b.player.display_name().to_string();
                        (&mut b.player.hp, b.player.max_hp, name)
                    };
                    let heal = (d_max / 4).max(1);
                    *d_hp = (*d_hp + heal).min(d_max);
                    riders.push(Step::ShowText(format!(
                        "The {} move was absorbed!\n{} restored {} HP!",
                        move_type.unwrap_or("?"), d_name, heal
                    )));
                    return;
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
                dyn_power = Some(DynPower { power, magnitude: Some(magnitude) });
            }
            let missed = if context.present_power.is_some() || followup && mv.effect != "EFFECT_TRIPLE_KICK" { false }
                else { !b.native_accuracy_hits(acc_pct) };
            if missed {
                b.native_single_move_flag(1);
                b.native_single_clear_incoming(context.target);
                rampage_miss_pp(b,context,&mv, rampage_continuing && !rebound);
                // FURY_CUTTER: a miss resets the consecutive-hit streak.
                if matches!(move_effect(&mv), MoveEffect::FuryCutter) {
                    b.fury_count = 0;
                }
                // JUMP_KICK/HI_JUMP_KICK crash the user for 1/8 max
                // HP (decomp DMG_RECOIL_FROM_MISS halves the computed
                // self-damage; net ~ max/8, cap max/2).
                if matches!(move_effect(&mv), MoveEffect::RecoilIfMiss) {
                    let crash = ((if attacker_is_player { b.player.max_hp } else { b.enemy.max_hp }) / 8).max(1);
                    // `BattleScript_MoveMissedDoDamage` (:868) is a
                    // `datahpupdate BS_ATTACKER` too.
                    b.bide_feed(attacker_is_player, crash as u32);
                    let dead = if attacker_is_player {
                        b.player.hp = b.player.hp.saturating_sub(crash);
                        b.player.hp == 0
                    } else {
                        b.enemy.hp = b.enemy.hp.saturating_sub(crash);
                        b.enemy.hp == 0
                    };
                    steps.push(Step::ShowText("It crashed!".into()));
                    if dead {
                        if attacker_is_player {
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
                                    // The walk ran dry: the last entry died
                                    // on its own bill too, so it still gets
                                    // the pass every walked mon before it
                                    // gets (`BattleScript_SpikesOnFaintedBattler`,
                                    // data/battle_scripts_1.s:3371-3390) —
                                    // hurt line, then `tryfaintmon` — and
                                    // only then the loss.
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
                            b.note_enemy_fainted();
                            steps.push(Step::Faint { enemy_fainted: true });
                            // `Cmd_getexp` runs at the faint, inside the battle (M824).
                            steps.extend(b.grant_faint_exp(pokedex));
                            steps.push(Step::End(BattleOutcome::Won));
                        }
                    }
                }
                (0, 10, true, false)
            } else {
                if let Some(s) = series.as_deref_mut() {
                    if s.index == 0 {
                        s.entered = true;
                        s.count = firered_data::battle::MultiHitSpec::from_move(&mv)
                            .map_or(1, |spec| u16::from(spec.count(|| b.rng.next(65536))));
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
                // ShouldGetStatBadgeBoost (pokemon.c:2381/2440-2446):
                // the player's own badges lift his side's stats by
                // 110/100 inside CalculateBaseDamage. Applied to local
                // copies so every damage branch below uses them.
                let atk_mon = &badge_boosted(atk_mon, attacker_is_player, b.badges);
                let def_mon = badge_boosted(def_mon, !attacker_is_player, b.badges);
                // FORESIGHT's type half (`Cmd_typecalc`'s walk over
                // sTypeEffectiveness, src/battle_script_commands.c:
                // 1305-1313 + src/battle_main.c:422): the marked
                // battler's `TYPE_FORESIGHT` row cuts the table before
                // the NORMAL→GHOST and FIGHTING→GHOST immunity rows, so
                // a marked Ghost takes those two types. Dropping the
                // GHOST id from the defender copy is that same cut —
                // the only way either type reads 0 against it.
                let marked = if attacker_is_player { b.enemy_foresight } else { b.player_foresight };
                let def_mon = if marked
                    && matches!(mv_use.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING")
                {
                    let ghost = pokedex.type_id("TYPE_GHOST");
                    let mut bare = def_mon;
                    bare.type_ids.retain(|t| Some(*t) != ghost);
                    bare
                } else {
                    def_mon
                };
                let def_mon = &def_mon;
                // Fixed-damage scripts run typecalc after accuracy;
                // FORESIGHT's cut above also applies to WONDER GUARD.
                // A chart immunity takes its own result-message path.
                if matches!(move_effect(&mv), MoveEffect::FixedDamage(_)
                    | MoveEffect::LevelDamage | MoveEffect::HalfTargetHp
                    | MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. })
                    && chart.effectiveness(pokedex, mv_use.type_id, def_mon) != 0
                    && firered_data::wonder_guard_blocks(pokedex, chart, &mv_use, def_mon)
                {
                    let name = if attacker_is_player { b.foe_name() }
                        else { b.player.display_name().to_string() };
                    b.native_single_move_flag(1);
                    b.native_single_clear_incoming(context.target);
                    push_attack!(b, steps, Step::Attack { attacker_is_player,
                        move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                        missed: false, dyn_power: None });
                    steps.push(Step::ShowTextPage(format!("{name} avoided"),
                        "damage with WONDER GUARD!".into()));
                    return;
                }
                // Type-boost/species/ability modifiers (SILK_SCARF
                // ×1.1, THICK_CLUB ×2, HUGE_POWER ×2, ...).
                let mut boost = held_type_boost(atk_mon, &mv_use.move_type)
                    * held_species_atk_mult(atk_mon, is_physical(&mv_use)) / 100
                    * held_species_def_mult(def_mon, is_physical(&mv_use)) / 100
                    * ability_dmg_mult(atk_mon, def_mon, &mv_use, d_status, b.eff_weather()) / 100
                    // FLASH_FIRE's armed ×1.5 (pokemon.c:2644).
                    * abilities::flash_fire_percent(
                        if attacker_is_player { b.player_flash_fire } else { b.enemy_flash_fire },
                        &mv_use.move_type,
                    ) / 100;
                // CHARGE (Cmd_damagecalc:1217): an electric strike
                // doubles while the STATUS3_CHARGED_UP timer runs; the
                // timer is not spent here — ENDTURN_CHARGE clears it.
                // The ROM reads the move *table*'s type on this one
                // (:1217 `gBattleMoves[gCurrentMove].type`), so a
                // retyped strike does not arm it — kept static.
                // REVENGE: doubled when hit this turn.
                let charged = if attacker_is_player { b.player_charged } else { b.enemy_charged };
                if charged > 0 && mv.move_type == "TYPE_ELECTRIC" {
                    boost *= 2;
                }
                if matches!(move_effect(&mv), MoveEffect::Revenge)
                    && b.took_body_damage(attacker_is_player)
                {
                    boost *= 2;
                }
                // Move-effect damage multipliers: FACADE ×2 while the
                // user is poisoned/burned/paralyzed (decomp sets
                // sDMG_MULTIPLIER 2); SMELLINGSALT ×2 against a
                // paralyzed target (blocked by a substitute).
                if mv.effect == "EFFECT_FACADE"
                    && matches!(a_status, StatusCondition::Poison | StatusCondition::Burn | StatusCondition::Paralysis)
                {
                    boost *= 2;
                }
                if mv.effect == "EFFECT_SMELLINGSALT"
                    && matches!(d_status, StatusCondition::Paralysis)
                    && (if attacker_is_player { b.enemy_sub } else { b.player_sub }) == 0
                {
                    boost *= 2;
                }
                let (d, e) = match move_effect(&mv) {
                    MoveEffect::HpScaled => {
                        let base = calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                                    def_mon, d_stages, &mv);
                        let pct = (atk_mon.hp as u32 * 100 / atk_mon.max_hp.max(1) as u32).min(100);
                        ((base.0 as u32 * boost / 100 * pct / 100).max(1) as u16, base.1)
                    }
                    MoveEffect::Rollout => {
                        let (count, curled) = if attacker_is_player {
                            (b.rollout_count, b.player_defense_curl)
                        } else { (b.enemy_rollout_count, b.enemy_defense_curl) };
                        let power = (mv.power as u16) << (count.min(4) + u32::from(curled));
                        dyn_power = Some(DynPower { power, magnitude: None });
                        let base = calc_damage_ctx_with_power(pokedex, chart, atk_mon,
                            a_stages, a_status, def_mon, d_stages, &mv, power);
                        ((base.0 as u32 * boost / 100).min(u16::MAX as u32) as u16, base.1)
                    }
                    MoveEffect::FriendshipPower { frustration } => {
                        // Ghidra-verified (Cmd_friendshiptodamagecalculation
                        // 0x0802AE24): x = friendship / 255-friendship,
                        // power = x*10/25 via the SWI divide helper —
                        // integer division, no lower clamp (f=0 → 0).
                        let f = if frustration {
                            255 - atk_mon.friendship
                        } else {
                            atk_mon.friendship
                        };
                        let mut mv2 = mv.clone();
                        mv2.power =
                            firered_data::battle::friendship_damage_power(f, false) as u8;
                        calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                        def_mon, d_stages, &mv2)
                    }
                    MoveEffect::LowKick => {
                        // decomp Cmd_weightdamagecalculation +
                        // sWeightToDamageTable: target weight picks
                        // 20..100, heavier than 2000 hg → 120.
                        let weight = firered_data::pokedex_entries::DexEntries::load()
                            .get(&def_mon.species)
                            .map(|e| e.weight)
                            .unwrap_or(0);
                        let mut mv2 = mv.clone();
                        mv2.power =
                            firered_data::battle::low_kick_power(weight) as u8;
                        calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                        def_mon, d_stages, &mv2)
                    }
                    MoveEffect::Flail => {
                        // decomp remaininghptopower: HP fraction
                        // scaled to 48 picks 200/150/100/80/40/20.
                        let frac48 = ((atk_mon.hp as u64 * 48)
                            / atk_mon.max_hp.max(1) as u64).max(1) as u32;
                        let power = match frac48 {
                            0..=1 => 200,
                            2..=4 => 150,
                            5..=9 => 100,
                            10..=16 => 80,
                            17..=32 => 40,
                            _ => 20,
                        };
                        let mut mv2 = mv.clone();
                        mv2.power = power as u8;
                        calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                        def_mon, d_stages, &mv2)
                    }
                    MoveEffect::FuryCutter => {
                        // Consecutive hits double the power (decomp
                        // furycuttercalc: counter 0..5 -> 2^(n-1)x).
                        let m = 2u32.pow(b.fury_count.min(5));
                        let mut mv2 = mv.clone();
                        mv2.power = ((mv.power as u32 * m).min(255)) as u8;
                        b.fury_count = (b.fury_count + 1).min(5);
                        calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                        def_mon, d_stages, &mv2)
                    }
                    // MAGNITUDE rolls one bucket up (M892), so `mv`
                    // already carries the power the script picked and
                    // the plain path computes with it.
                    MoveEffect::Magnitude => {
                        calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                        def_mon, d_stages, &mv)
                    }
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
                            push_attack!(b, steps, Step::Attack { attacker_is_player,
                                move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                                missed: false, dyn_power: None });
                            steps.push(Step::ShowTextPage(format!("{name} avoided"),
                                "damage with WONDER GUARD!".into()));
                            return;
                        }
                        if immune { (0, 0) } else {
                            ((atk_mon.level as u32 * (roll * 10 + 50) / 100).max(1) as u16, 10)
                        }
                    }
                    MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. } => {
                        // Every strike uses the move's whole power;
                        // repetition is owned by strike_inner's series.
                        calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                            def_mon, d_stages, &mv)
                    }
                    MoveEffect::SpitUp => {
                        // decomp stockpiletobasedamage: base damage
                        // × the stored charges; consumed on use.
                        let count = if attacker_is_player { b.player_stockpile } else { b.enemy_stockpile };
                        if count == 0 {
                            (0, 0)
                        } else {
                            let base = calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                                        def_mon, d_stages, &mv);
                            if attacker_is_player {
                                b.player_stockpile = 0;
                            } else {
                                b.enemy_stockpile = 0;
                            }
                            ((base.0 as u32 * count as u32).min(u16::MAX as u32) as u16, base.1)
                        }
                    }
                    MoveEffect::WeatherBall => {
                        // `Cmd_setweatherballtype`
                        // (battle_script_commands.c:9345-9367): any
                        // weather doubles the 50 power *and* retypes the
                        // blast — rain WATER, sandstorm ROCK, sun FIRE,
                        // hail ICE; a clear field leaves it NORMAL.
                        // `mv_use` already carries both halves (built
                        // above), and the item/ability chain rides it
                        // like any other strike — `CalculateBaseDamage`
                        // reads the retyped `type` on every one of them.
                        let base = calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                        def_mon, d_stages, &mv_use);
                        ((base.0 as u32 * boost / 100) as u16, base.1)
                    }
                    MoveEffect::HiddenPower => {
                        // Cmd_hiddenpowercalc (battle_script_commands.c:
                        // 8503-8535): both the power (30..70) and the
                        // type come from the attacker's IVs — bit 1 of
                        // each IV for the power, bit 0 for the type.
                        // Same as WEATHER_BALL: `mv_use` is the IV-typed
                        // view the item/ability chain reads.
                        let base = calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                        def_mon, d_stages, &mv_use);
                        ((base.0 as u32 * boost / 100) as u16, base.1)
                    }
                    MoveEffect::BeatUp => {
                        // Every healthy party member strikes once
                        // (each 5 + attack/10, no stat stages).
                        let total = b.party
                            .iter()
                            .filter(|m| m.hp > 0)
                            .map(|m| 5u32 + m.attack as u32 / 10)
                            .sum::<u32>();
                        ((total.max(1)).min(u16::MAX as u32) as u16, 10)
                    }
                    MoveEffect::Endeavor => {
                        if chart.effectiveness(pokedex, mv_use.type_id, def_mon) != 0
                            && firered_data::wonder_guard_blocks(pokedex, chart, &mv_use, def_mon) {
                            let name = if attacker_is_player { b.foe_name() }
                                else { b.player.display_name().to_string() };
                            b.native_single_move_flag(1);
                            b.native_single_clear_incoming(context.target);
                            push_attack!(b, steps, Step::Attack { attacker_is_player,
                                move_name: mv_name.clone(), damage: 0, eff_x10: 0,
                                missed: false, dyn_power: None });
                            steps.push(Step::ShowTextPage(format!("{name} avoided"),
                                "damage with WONDER GUARD!".into()));
                            return;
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
                            let mut mv2 = mv.clone();
                            mv2.power = power;
                            calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                            def_mon, d_stages, &mv2)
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
                    _ => {
                        let base = calc_damage_ctx(pokedex, chart, atk_mon, a_stages, a_status,
                                                def_mon, d_stages, &mv);
                        ((base.0 as u32 * boost / 100) as u16, base.1)
                    }
                };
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
                            | MoveEffect::Psywave
                            | MoveEffect::HalfTargetHp
                            | MoveEffect::Endeavor
                            | MoveEffect::Ohko
                    )
                    && !abilities::crit_immune(def_mon.ability.as_deref())
                    && (context.present_power.is_none() || !b.old_man)
                    && crit_rolls(stage, b.rng.next(65536))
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
                            | MoveEffect::Psywave
                            | MoveEffect::HalfTargetHp
                            | MoveEffect::Ohko
                            | MoveEffect::Endeavor
                            | MoveEffect::BeatUp
                    )
                {
                    dmg = (firered_data::damage_spread(dmg as u32, b.rng.next(16) as u8)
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
                    push_attack!(b, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(),
                        damage: 0, eff_x10: 0, missed: false, dyn_power: None });
                    steps.extend(riders);
                    return;
                }
                if !b.live_strike_execution || exploding {
                    (pending_flinch,pending_confusion,flinch_focus_band)=apply_single_riders(b,pokedex,attacker_is_player,mv_name.clone(),mv.clone(),mv_use.clone(),mv_dmg_class.clone(),e,&mut riders,pending_flinch,pending_confusion,flinch_focus_band,false,false);
                }
                (dmg, e, false, crit)
            }
        }
    }};

    // Command-produced typecalc immunity is distinct from JumpIfMoveFailed:
    // a pure matrix immunity retains the previous incoming type. Levitate's
    // explicit command arm clears the incoming pair before MoveEnd.
    if !missed && (mv.power != 0 || matches!(move_effect(&mv), MoveEffect::Bide)) {
        let mut target = if context.target == 0 { b.player.clone() } else { b.enemy.clone() };
        let foresight = if context.target == 0 { b.player_foresight } else { b.enemy_foresight };
        if foresight && matches!(mv_use.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING") {
            target.type_ids.retain(|t| Some(*t) != pokedex.type_id("TYPE_GHOST"));
        }
        if chart.effectiveness(pokedex, mv_use.type_id, &target) == 0 {
            b.native_single_move_flag(8);
        }
        if mv_use.move_type == "TYPE_GROUND" && target.ability.as_deref() == Some("LEVITATE") {
            b.native_single_move_flag(8);
            b.native_single_move_flag(1);
            b.native_single_clear_incoming(context.target);
        }
    }
    if missed {
        b.native_single_move_flag(1);
        b.native_single_clear_incoming(context.target);
    }
    if let Some(sound_eff)=ohko_sound {steps.push(Step::PlannedAttackResult {sound_eff});}
    if let Some(p)=&context.present_damage {steps.push(Step::AnimationDamage(p.animation_damage));}
    push_attack!(b, steps, Step::Attack {
        attacker_is_player,
        move_name: mv_name.clone(),
        damage,
        eff_x10,
        missed,
        dyn_power,
    });
    steps.extend(riders);
    let _ = crit;

    // The rollout script advances before HP/substitute/faint work,
    // including hits that break the doll or knock out the target.
    if matches!(move_effect(&mv), MoveEffect::Rollout) {
        let count = if attacker_is_player { &mut b.rollout_count }
            else { &mut b.enemy_rollout_count };
        *count = if missed || eff_x10 == 0 { 0 } else { (*count + 1) % 5 };
        let lock = if attacker_is_player { &mut b.forced_move }
            else { &mut b.enemy_forced_move };
        *lock = (*count > 0).then(|| mv_name.clone());
    }

    let mut prepared=SinglePreparedDamage {attacker_is_player,mv_name,mv,mv_use,mv_dmg_class,
        damage,eff_x10,missed,pending_confusion,pending_flinch,flinch_focus_band,ohko_results,preview_hp:0,exploding,target_faint_announced,pursuit_switch:b.pending_switch.is_some(),pre_faint_committed:false,data_committed:false,before_hp:0,before_sub:0,live_secondary:b.live_strike_execution && series.is_none() && !exploding};
    if b.live_strike_execution && !missed && eff_x10>0 && damage>0
        && move_effect(&prepared.mv)!=MoveEffect::Explosion {
        let (target,sub,endure)=if attacker_is_player {(&b.enemy,b.enemy_sub,b.enemy_endure)} else {(&b.player,b.player_sub,b.player_endure)};
        if prepared.mv.effect!="EFFECT_SUPER_FANG" && move_effect(&prepared.mv)!=MoveEffect::Ohko
            && target.held_behavior()==Some("FOCUS_BAND") && prepared.flinch_focus_band.is_none() {
            prepared.flinch_focus_band=Some(b.rng.next(100)<10);
        }
        let effective=if prepared.mv.effect=="EFFECT_FALSE_SWIPE" {damage.min(target.hp.saturating_sub(1))} else {damage};
        let mut hp=target.hp.saturating_sub(effective);
        if sub>0 {hp=target.hp;}
        else if hp==0 && prepared.mv.effect!="EFFECT_SUPER_FANG"
            && (endure || move_effect(&prepared.mv)!=MoveEffect::Ohko && prepared.flinch_focus_band==Some(true)) {hp=1;}
        prepared.preview_hp=hp;
        let at=steps.iter().rposition(|step|matches!(step,Step::Attack {..})).expect("prepared hit attack step");
        steps.insert(at,Step::ArmSingleDamage(Box::new(prepared)));
        if series.is_none() {
            if eff_x10<10 {steps.push(Step::ShowText("It's not very effective…".into()));}
            else if eff_x10>10 {steps.push(Step::ShowText("It's super effective!".into()));}
        }
        steps.push(Step::ApplySinglePostHit);
    } else if !live_series {apply_single_damage_tail(b,pokedex,steps,prepared,series);}
}
