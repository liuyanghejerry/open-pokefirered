//! Effects for double battles.

mod support_field;
mod utility_copy;
mod target_status_and_hit;

use super::*;

/// Parse the stat-stage effect families: `EFFECT_<STAT>[_2]_UP` (self) and
/// `EFFECT_<STAT>[_2]_DOWN` (foe), where `<STAT>` is either the short
/// spelling (ATTACK/SPATK/SPDEF/…) or the decomp's long one
/// (SPECIAL_ATTACK/SPECIAL_DEFENSE), plus the multi-stat effects the decomp
/// gives their own ids (BULK_UP / CALM_MIND / DRAGON_DANCE).
/// Returns the stat kinds with signed deltas.
pub(super) fn parse_stat_effects(effect: &str) -> Option<Vec<(StatKind, i8)>> {
    match effect {
        "EFFECT_BULK_UP" => return Some(vec![(StatKind::Attack, 1), (StatKind::Defense, 1)]),
        "EFFECT_CALM_MIND" => return Some(vec![(StatKind::SpAtk, 1), (StatKind::SpDef, 1)]),
        "EFFECT_DRAGON_DANCE" => return Some(vec![(StatKind::Attack, 1), (StatKind::Speed, 1)]),
        _ => {}
    }
    let rest = effect.strip_prefix("EFFECT_")?;
    // Optional _2 magnitude suffix (SWORDS_DANCE / SCARY_FACE class).
    let (body, step) = match rest.strip_suffix("_2") {
        Some(b) => (b, 2i8),
        None => (rest, 1i8),
    };
    let idx = body.rfind('_')?;
    let stat = &body[..idx];
    let dir = &body[idx + 1..];
    let delta: i8 = match dir {
        "UP" => step,
        "DOWN" => -step,
        _ => return None,
    };
    let kind = match stat {
        "ATTACK" => StatKind::Attack,
        "DEFENSE" => StatKind::Defense,
        "SPEED" => StatKind::Speed,
        "SPATK" | "SPECIAL_ATTACK" => StatKind::SpAtk,
        "SPDEF" | "SPECIAL_DEFENSE" => StatKind::SpDef,
        "ACCURACY" => StatKind::Accuracy,
        "EVASION" => StatKind::Evasion,
        _ => return None,
    };
    Some(vec![(kind, delta)])
}

impl DoubleBattle {

    pub(super) fn execute_action_target(
        &mut self, dex: &Pokedex, chart: &TypeChart, action: &Action,
        rebound: bool, obedience_checked: bool, resolved_target: Option<(Side,usize)>, one_target: bool,
    ) {
        // Magic Coat's setmagiccoattarget supplies its final target directly.
        // Other called/rebound entries retain their existing target producer.
        self.obedience_random_target = resolved_target;
        if !rebound && !obedience_checked {self.current_move_obeyed=true;}
        self.rampage_pp_allowed = !rebound;
        let mut actual_action = action.clone();
        let mut disobedient_move = false;
        let mut first_script_printed = false;
        let mut skipped_first_target = None;
        let mut skipped_first_move = String::new();
        let action = &mut actual_action;
        if !rebound && !obedience_checked && action.move_name != "STRUGGLE"
            && self.battler(action.side, action.slot).bide_phase > 0 {
            action.move_name = "BIDE".into();
        }
        if !rebound && !obedience_checked {
            self.current_chosen_move=Some(action.move_name.clone());
        }
        self.observe_native_action(action);
        // Preserve the preceding move before gLastMoves is updated below.
        // Protection-family streaks are effect-based, including Studio moves.
        let previous_move = self.battler(action.side, action.slot).last_move.clone();
        // `{B_ATK_NAME_WITH_PREFIX}` (src/battle_message.c:1951/1807-1813):
        // a doubles session always has a trainer on the far side — wild
        // doubles do not exist in FIRE RED — so the foe's name wears "Foe ".
        let actor_name = match action.side {
            Side::Enemy => format!(
                "Foe {}",
                self.battler(action.side, action.slot).mon.display_name()
            ),
            Side::Player => self.battler(action.side, action.slot).mon.display_name().to_string(),
        };
        if rebound {
            let only_target=if one_target {resolved_target}else{None};
            let (blocked, all_blocked) = self.first_soundproof_gate_at(dex, &action, true, true,only_target);
            if all_blocked { return; }
            skipped_first_target = blocked;
            skipped_first_move = action.move_name.clone();
            if self.try_snatch_action(dex, chart, action, true, true, true) { return; }
            if !one_target && dex.move_(&action.move_name).is_some_and(|mv|mv.target==firered_data::pokedex::TARGET_BOTH && mv.magic_coat) {
                if self.start_group_move(dex,action,true,true,blocked,false) { return; }
                self.execute_spread_script(dex,chart,action,true,true,true,blocked,resolved_target,false);return;
            }
            self.announce_lightning_rod(action);
        }
        if !rebound {
            if !obedience_checked {
                if self.immobile(action, dex) { return; }
                let b = self.battler(action.side, action.slot);
                let reason = if b.mon.ability.as_deref() == Some("TRUANT") && b.truant_slack {
                    Some("is loafing around!")
                } else if b.recharging { Some("must recharge!") }
                else if b.flinched { Some("flinched!") } else { None };
                if let Some(reason) = reason {
                    let b = self.battler_mut(action.side, action.slot);
                    if reason == "must recharge!" { b.recharging = false; }
                    if reason == "flinched!" { b.flinched = false; }
                    b.couldnt_move = true;
                    self.cancel_multi_turn(action.side, action.slot);
                    self.messages.push(format!("{actor_name} {reason}"));
                    return;
                }
            }
            if !obedience_checked {
            // Volatile move gates (decomp atkCanceller, battle_util.c:317+): a
            // DISABLE-locked move, status moves under TAUNT, and repeats under
            // TORMENT fail before spending PP and leave gLastMoves untouched.
            let (locked, taunted, tormented, prev_move) = {
                let b = self.battler(action.side, action.slot);
                (
                    b.disabled.clone(),
                    b.taunted,
                    b.tormented,
                    b.last_move.clone(),
                )
            };
            if let Some((m, _)) = &locked {
                if *m == action.move_name {
                    self.cancel_multi_turn(action.side, action.slot);
                    self.battler_mut(action.side, action.slot).couldnt_move = true;
                    self.messages
                        .push(format!(
                            "{actor_name}'s {} is disabled!",
                            self.move_label(&action.move_name)
                        ));
                    return;
                }
            }
            let status_move = dex
                .move_(&action.move_name)
                .map(|m| m.power == 0)
                .unwrap_or(false);
            if taunted > 0 && status_move {
                self.cancel_multi_turn(action.side, action.slot);
                    self.battler_mut(action.side, action.slot).couldnt_move = true;
                self.messages.push(format!(
                    "{actor_name} can't use {} after the TAUNT!",
                    action.move_name
                ));
                return;
            }
            if tormented
                && action.move_name != "STRUGGLE"
                && prev_move.as_deref() == Some(action.move_name.as_str())
            {
                self.messages.push(format!(
                    "{actor_name} can't use the same move in a row due to the TORMENT!"
                ));
                return;
            }
            // IMPRISON: a move shared with any imprisoner on the foe side is
            // barred (decomp GetImprisonedMovesCount over the foe battlers).
            let sealed = (0..2).any(|s| {
                let foe = self.battler(action.side.other(), s);
                foe.imprison && foe.mon.moves.iter().any(|(n, _)| *n == action.move_name)
            });
            if sealed {
                self.cancel_multi_turn(action.side, action.slot);
                    self.battler_mut(action.side, action.slot).couldnt_move = true;
                self.messages.push(format!(
                    "{actor_name} can't use the sealed {}!",
                    action.move_name
                ));
                return;
            }
            if !obedience_checked && self.late_immobile(&action) { return; }
            if !obedience_checked && self.bide_gate(dex,chart,&action) { return; }
            let b = self.battler(action.side, action.slot);
            if b.status == StatusCondition::Freeze && dex.move_(&action.move_name).is_some_and(|m| m.effect == "EFFECT_THAW_HIT") {
                self.battler_mut(action.side, action.slot).status = StatusCondition::None;
                self.messages.push(format!("{actor_name} was\ndefrosted by {}!", self.move_label(&action.move_name)));
            }
            }
            let locked_multi = {
                let b = self.battler(action.side, action.slot);
                b.charging || b.rampage_left > 0 || b.bide_phase > 0 || b.uproar > 0
                    || b.rollout_count > 0
            };
            let (blocked, all_blocked) = self.first_soundproof_gate(dex, &action, locked_multi, false);
            if all_blocked { return; }
            if blocked.is_some() {
                skipped_first_target = blocked;
                skipped_first_move = action.move_name.clone();
                first_script_printed = true;
            }
            if !first_script_printed && !locked_multi && action.move_name != "STRUGGLE"
                && self.action_move_slot(action).and_then(|pos|
                    self.battler(action.side, action.slot).mon.moves.get(pos))
                    .is_some_and(|(_, pp)| *pp == 0)
            {
                self.record_attack_string(action);
                self.messages.push(format!("{actor_name} used {}!", self.move_label(&action.move_name)));
                self.messages.push("But there was no PP left for the move!".into());
                // NoPPForMove also goes through MOVEEND_NEXT_TARGET. The
                // partner's script has NO_ATTACKSTRING and may proceed with
                // zero PP, or stop at its own Soundproof gate.
                let Some(mv) = dex.move_(&action.move_name).filter(|m| m.target == firered_data::pokedex::TARGET_BOTH) else { return; };
                let targets = self.spread_targets(action, mv, false);
                let [first, second] = targets.as_slice() else { return; };
                self.native_move_target(*first);
                self.commit_native_move_pass();
                self.native_target_pass(action, *second, mv.type_id);
                skipped_first_target = Some(*first);
                skipped_first_move = action.move_name.clone();
                first_script_printed = true;
                if self.soundproof_blocks(second.0, second.1, &action.move_name) {
                    self.soundproof_message(second.0, second.1, &action.move_name);
                    self.record_last_move(action,None);
                    return;
                }
            }
            if action.side == Side::Player && !locked_multi && !obedience_checked {
                use firered_data::obedience::{Check, Decision, decide, loaf_message};
                let b = self.battler(action.side, action.slot);
                let mut forbidden = 15u8;
                for (slot, (name, pp)) in b.mon.moves.iter().take(4).enumerate() {
                    let barred = name == &action.move_name || *pp == 0
                        || b.disabled.as_ref().is_some_and(|(n, _)| n == name)
                        || (b.tormented && b.last_move.as_ref() == Some(name))
                        || (b.taunted > 0 && dex.move_(name).is_some_and(|m| m.power == 0))
                        || (0..2).any(|s| { let foe = self.battler(Side::Enemy, s);
                            foe.imprison && foe.mon.moves.iter().any(|(n, _)| n == name) })
                        || b.encored.as_ref().is_some_and(|(n, _)| n != name)
                        || (b.mon.held_behavior() == Some("CHOICE_BAND")
                            && b.choiced.as_ref().is_some_and(|n| n != name));
                    if !barred { forbidden &= !(1 << slot); }
                }
                let can_nap = matches!(b.status, StatusCondition::None | StatusCondition::Confusion(_))
                    && !matches!(b.mon.ability.as_deref(), Some("VITAL_SPIRIT" | "INSOMNIA"))
                    && self.player.iter().chain(self.enemy.iter()).all(|b| b.uproar == 0);
                let level = b.mon.level;
                let limit = self.obedience.limit(&b.mon);
                let asleep = matches!(b.status, StatusCondition::Sleep(_));
                let decision = decide(Check { level, limit, move_name: &action.move_name,
                    forbidden, asleep, can_nap }, |bound| self.rng.next(bound));
                match decision {
                    Decision::Obey => {},
                    Decision::RandomMove(slot) => {
                        self.current_move_obeyed=false;
                        self.obedience_random_target = None;
                        self.current_move_slot = Some((action.side,action.slot,slot));
                        action.move_name = self.battler(action.side, action.slot).mon.moves[slot].0.clone();
                        self.observe_native_action(action);
                        let mv = dex.move_(&action.move_name).expect("legal move");
                        action.target_side = Side::Enemy;
                        action.target = 0;
                        if mv.target == firered_data::pokedex::TARGET_SELECTED {
                            if let Some(lure) = self.followme[side_index(Side::Enemy)]
                                .filter(|&s| self.enemy[s].alive()) {
                                action.target = lure;
                            } else {
                                loop {
                                    let id = self.rng.next(4) as usize;
                                    if id & 1 != 0 && self.enemy[id / 2].alive() {
                                        action.target = id / 2; break;
                                    }
                                }
                            }
                        } else if mv.target & firered_data::pokedex::TARGET_RANDOM != 0 {
                            action.target = if let Some(lure) = self.followme[side_index(Side::Enemy)]
                                .filter(|&s| self.enemy[s].alive()) { lure }
                            else {
                                let picked = if self.rng.next(2) != 0 { 0 } else { 1 };
                                if self.enemy[picked].alive() { picked } else { picked ^ 1 }
                            };
                            self.obedience_random_target = Some((Side::Enemy, action.target));
                        } else if mv.target_user
                            || mv.target & firered_data::pokedex::TARGET_USER_OR_SELECTED != 0 {
                            action.target_side = Side::Player;
                            action.target = action.slot;
                        }
                        disobedient_move = true;
                        self.messages.push(format!("{actor_name} ignored\norders!"));
                    },
                    Decision::IgnoreAsleep => {
                        self.messages.push(format!("{actor_name} ignored\norders while asleep!"));
                        return;
                    },
                    Decision::Nap => {
                        let sleep = (2 + self.rng.next(4)) as u8;
                        self.battler_mut(action.side, action.slot).status = StatusCondition::Sleep(sleep);
                        self.messages.push(format!("{actor_name} began to nap!"));
                        return;
                    },
                    Decision::SelfHit => {
                        self.messages.push(loaf_message(&actor_name, 1));
                        self.self_hit(&action);
                        return;
                    },
                    Decision::Loaf(index) => {
                        self.messages.push(loaf_message(&actor_name, index)); return;
                    },
                }
            }
            if disobedient_move {
                let (blocked, all_blocked) = self.first_soundproof_gate(dex, &action, locked_multi, first_script_printed);
                if all_blocked { return; }
                if blocked.is_some() {
                    skipped_first_target = blocked;
                    skipped_first_move = action.move_name.clone();
                    first_script_printed = true;
                }
            }
            self.native_canceller_obeyed();
            if self.try_snatch_action(dex, chart, action, false, first_script_printed, locked_multi) { return; }
            if dex.move_(&action.move_name).is_some_and(|mv|mv.target==firered_data::pokedex::TARGET_BOTH && mv.magic_coat) {
                let skipped=skipped_first_target.filter(|_|skipped_first_move==action.move_name);
                if self.start_group_move(dex,action,first_script_printed,locked_multi,skipped,false) { return; }
                self.execute_spread_script(dex,chart,action,false,first_script_printed,locked_multi,skipped,None,disobedient_move);return;
            }
            // Cmd_attackcanceler checks bounceMove only on gBattlerTarget,
            // after the ordinary target redirections, on either side.
            let coat_target=dex.move_(&action.move_name).filter(|m|m.magic_coat)
                .and_then(|mv|self.pick_target(action,mv));
            if let Some((side,slot))=coat_target {
                action.target_side=side;action.target=slot;
                self.obedience_random_target=coat_target;
            }
            if let Some((coater_side,coater_slot))=coat_target.filter(|&(side,slot)|self.battler(side,slot).magic_coat) {
                self.lose_named_move_pp_to_pressure((action.side,action.slot),(coater_side,coater_slot),"MAGIC_COAT");
                self.battler_mut(coater_side, coater_slot).magic_coat = false;
                // BattleScript_MagicCoatBounce pays/prints the original
                // action before installing the no-PP replay marker.
                if !first_script_printed {
                    self.record_attack_string(action);
                    self.messages.push(format!("{actor_name} used {}!",self.move_label(&action.move_name)));
                    if !locked_multi {self.spend_move_pp(dex,action);}
                }
                self.messages.push(format!(
                    "{actor_name}'s {} was bounced back by MAGIC COAT!",
                    action.move_name
                ));
                // VARIOUS_SET_MAGIC_COAT_TARGET checks only Follow Me on
                // the coater's opposite side, otherwise the original user.
                // It does not run Lightning Rod / GetMoveTarget again.
                let lure_side=coater_side.other();
                let reflected_target=self.followme[side_index(lure_side)]
                    .filter(|&slot|self.battler(lure_side,slot).alive())
                    .map(|slot|(lure_side,slot)).unwrap_or((action.side,action.slot));
                let bounced = Action {
                    side: coater_side,
                    slot: coater_slot,
                    move_name: action.move_name.clone(),
                    target: reflected_target.1,
                    target_side: reflected_target.0,
                    is_switch: false,
                    is_item: false,
                    item: None,
                };
                self.record_last_move(action,Some(action.move_name.clone()));
                self.execute_action_resolved(dex,chart,&bounced,true,false,Some(reflected_target));
                return;
            }
            // Cmd_attackcanceler:888 checks this only after mobility,
            // Soundproof/no-PP, obedience and interception have returned.
            self.announce_lightning_rod(action);
            if dex.move_(&action.move_name).is_some_and(|m|m.effect=="EFFECT_PRESENT") {
                self.start_native_present(dex,chart,action,rebound,first_script_printed||locked_multi);return;
            }
            if dex.move_(&action.move_name).is_some_and(|m|m.effect=="EFFECT_CONVERSION_2") {
                self.start_native_conversion2(dex,action,rebound,first_script_printed||locked_multi);return;
            }
            // Record the move as this battler's last used move (gLastMoves).
            let skipped = skipped_first_target.filter(|_| skipped_first_move == action.move_name);
            if self.start_group_move(dex, action, first_script_printed, locked_multi, skipped, one_target) {
                return;
            }
            self.record_last_move(action,Some(action.move_name.clone()));
            if matches!(action.move_name.as_str(), "COUNTER" | "MIRROR_COAT") {
                if let Some((side, slot)) = self.counter_target(action) {
                    action.target_side = side; action.target = slot;
                    self.obedience_random_target = Some((side,slot));
                }
            }
            // Charge-up's second-turn script sets NO_PPDEDUCT; Rampage,
            // Uproar and Rollout skip ppreduce while MULTIPLETURNS is set.
            // EffectMetronome and EffectNaturePower have no parent
            // ppreduce: the called script pays the original physical cell.
            if !first_script_printed && !locked_multi
                && action.move_name != "NATURE_POWER"
                && !dex.move_(&action.move_name).is_some_and(|m|matches!(move_effect(m),MoveEffect::Metronome|MoveEffect::MirrorMove))
                && !dex.move_(&action.move_name).is_some_and(|m|move_effect(m)==MoveEffect::Rampage) {
                self.spend_move_pp(dex, action);
            }
            // MOVEEND_CHOICE_MOVE (battle_script_commands.c:4133-4162): a
            // CHOICE BAND holder that *got to move* records the move it picked
            // (`HITMARKER_OBEYS && holdEffectAtk == CHOICE_BAND &&
            // gChosenMove != MOVE_STRUGGLE && *choicedMove == MOVE_NONE`). The
            // ROM skips a *successful* BATON_PASS; the port skips the move
            // outright (the single engine's口径, M1075 §5.5). The record
            // lapses when the move leaves the moveset or runs dry, which the
            // read side re-scans for at the next turn's action selection
            // (the ROM's own `:4155-4161` loop).
            if action.move_name != "NATURE_POWER"
                && !dex.move_(&action.move_name).is_some_and(|m|matches!(move_effect(m),MoveEffect::Metronome|MoveEffect::BatonPass|MoveEffect::MirrorMove)) {
                self.record_choice_move(action,disobedient_move);
            }
        }
        if rebound && self.start_group_move(dex, action, true, true, skipped_first_target, one_target) {
            return;
        }
        if rebound && dex.move_(&action.move_name).is_some_and(|m|m.effect=="EFFECT_PRESENT") {
            self.start_native_present(dex,chart,action,true,true);return;
        }
        if rebound && dex.move_(&action.move_name).is_some_and(|m|m.effect=="EFFECT_CONVERSION_2") {
            self.start_native_conversion2(dex,action,true,true);return;
        }
        let mut mv_opt = dex.move_(&action.move_name).cloned();
        if mv_opt.as_ref().map(|m| m.effect.as_str()) == Some("EFFECT_SECRET_POWER") {
            // SECRET_POWER: the secondary rides the battle terrain (decomp
            // Cmd_getsecretpowereffect); the generic chains roll the
            // move's own effect chance.
            mv_opt.as_mut().unwrap().effect =
                firered_data::battle::secret_power_effect(self.terrain).to_string();
        }
        let Some(mv) = mv_opt else {
            return;
        };
        let mv = &mv;
        if move_effect(mv) != MoveEffect::FuryCutter { self.battler_mut(action.side, action.slot).fury_count = 0; }
        // EffectFocusPunch prints no attack string/animation on interruption;
        // its PP was paid above, after the attack-canceller gates.
        if mv.effect=="EFFECT_FOCUS_PUNCH" {
            let actor=self.battler(action.side,action.slot);
            if actor.took_phys!=0 || actor.took_spec!=0 {
                self.messages.push(format!("{actor_name} lost its\nfocus and couldn't move!"));
                return;
            }
        }
        if !rebound && !first_script_printed {
            self.record_attack_string(action);
            self.messages
                .push(format!(
                    "{actor_name} used {}!",
                    self.move_label(&action.move_name)
                ));
        }
        // BattleScript_EffectFakeOut tests isFirstTurn after attackcanceler;
        // its failure script still prints the attack and deducts PP above.
        if move_effect(mv) == firered_data::battle::MoveEffect::FakeOut
            && self.battler(action.side, action.slot).first_turn == 0
        {
            self.native_but_it_failed();
            return;
        }
        // Cmd_callterrainattack preserves Chosen, gCurrMovePos and the
        // completed attack-canceller tracker. Only Current and its one
        // GetMoveTarget result change; the called script prints and pays.
        if action.move_name == "NATURE_POWER" {
            let called = firered_data::battle::nature_power_move(self.terrain);
            self.messages
                .push(format!("NATURE POWER turned into {called}!"));
            return self.execute_called_move(dex, chart, action, called.to_string());
        }
        // Weather moves: five turns of the chosen weather, battle-wide
        // (battle_script_commands.c Cmd_setrain/setsunny/setsandstorm/
        // sethail — the single engine's SetWeather path).
        if let firered_data::battle::MoveEffect::SetWeather(w) = move_effect(mv) {
            // `Cmd_setrain` / `setsunny` / `setsandstorm` / `sethail` fail with
            // B_MSG_WEATHER_FAILED ("But it failed!") while that same weather
            // is already up (battle_script_commands.c:6427-6442, :6894-6909,
            // :7202-7216, :7990-8005) — only a different weather replaces it.
            if self.weather == w {
                self.native_missed_failure();
                return;
            }
            self.weather = w;
            self.weather_turns = 5;
            self.weather_permanent = false;
            let text = match w {
                1 => "Rain started to fall!",
                2 => "The sunlight turned harsh!",
                3 => "A sandstorm brewed!",
                _ => "It started to hail!",
            };
            self.start_weather_move(action,mv,text);
            return;
        }
        // Cmd_setbide starts a two-turn counter; the late cancellation
        // gate releases it on the third action (phase 3).
        if let firered_data::battle::MoveEffect::Bide = move_effect(mv) {
            self.native_switch_hitmarker |= firered_data::opponent_switch::native::HITMARKER_CHARGING;
            let b = self.battler_mut(action.side, action.slot);
            b.bide_phase = 2; b.bide_stored=0; b.bide_source=None;b.multiple_turns=true;
            b.locked_action=Some(action.clone());
            self.messages
                .push(format!("{actor_name} is biding its time!"));
            return;
        }

        // Charge-up two-turn moves (SKULL_BASH/RAZOR_WIND/SKY_ATTACK):
        // the first use only prepares; the next consecutive use releases.
        if matches!(move_effect(mv),MoveEffect::ChargeUp | MoveEffect::SemiInvul)
            || move_effect(mv)==MoveEffect::SolarBeam
                && (self.eff_weather()!=2 || self.battler(action.side,action.slot).charging)
        {
            let prepared = self.battler(action.side, action.slot).charging;
            if !prepared {
                self.native_switch_hitmarker |= firered_data::opponent_switch::native::HITMARKER_CHARGING;
                let b = self.battler_mut(action.side, action.slot);
                b.charging = true;
                b.multiple_turns=true;
                b.locked_action=Some(action.clone());
                let line=match action.move_name.as_str() {
                    "FLY"=>format!("{actor_name} flew\nup high!"),
                    "DIG"=>format!("{actor_name} dug a hole!"),
                    "DIVE"=>format!("{actor_name} hid\nunderwater!"),
                    "BOUNCE"=>format!("{actor_name} sprang up!"),
                    "RAZOR_WIND"=>format!("{actor_name} whipped up\na whirlwind!"),
                    "SOLAR_BEAM"=>format!("{actor_name} absorbed
light!"),
                    _=>format!("{actor_name} began charging!"),
                };
                self.messages.push(line);
                return;
            }
            let b = self.battler_mut(action.side, action.slot);
            b.charging = false;
            b.multiple_turns=false;
            b.locked_action=None;
        }
        // SolarBeamOnFirstTurn sets CHARGING even when sunlight skips the
        // charging turn. ActionFinished, not the second-turn script, clears it.
        if move_effect(mv) == MoveEffect::SolarBeam && self.eff_weather() == 2 {
            self.native_switch_hitmarker |= firered_data::opponent_switch::native::HITMARKER_CHARGING;
        }

        // HELPING_HAND: the ally's damage ×15/10 this turn
        // (battle_script_commands.c:1219).
        if action.move_name == "HELPING_HAND" {
            let ally = action.slot ^ 1;
            let ally_name = self.battler(action.side, ally).mon.display_name().to_string();
            if self.can_help_partner(action) {
                self.queue_move_animation(action,action.side,ally,mv);
                self.battler_mut(action.side, ally).helping_hand = true;
                self.messages
                    .push(format!("{actor_name} is helping {ally_name}!"));
            } else {
                self.native_but_it_failed();
            }
            return;
        }

        if self.try_execute_support_or_field(
            dex, chart, action, mv, &actor_name, previous_move.as_deref(), rebound,
            disobedient_move, skipped_first_target, one_target, resolved_target,
        ) {
            return;
        }
        if self.try_execute_utility_or_copy(
            dex, chart, action, mv, &actor_name, rebound, disobedient_move,
            skipped_first_target, one_target, resolved_target,
        ) {
            return;
        }
        // Spread faces (MOVE_TARGET_* bits): BOTH sweeps both foes
        // (SURF, BLIZZARD, ...) at half while both of them are up; the
        // FOES_AND_ALLY class (EARTHQUAKE / SELF_DESTRUCT / EXPLOSION /
        // MAGNITUDE) sweeps every other battler at full power — the ROM's
        // `/2` is written for MOVE_TARGET_BOTH only (pokemon.c:2552-2554,
        // 2603-2605) and its hit-all loop is the battler-id walk
        // (battle_script_commands.c:8532-8542, 6307-6330).
        let hits_both = mv.power > 0 && mv.target & firered_data::pokedex::TARGET_BOTH != 0;
        let hits_foes_and_ally = mv.power > 0
            && mv.target & firered_data::pokedex::TARGET_FOES_AND_ALLY != 0;
        if hits_both || hits_foes_and_ally {
            let sweep = self.spread_targets(action, mv, one_target);
            let power = if mv.effect == "EFFECT_MAGNITUDE" {
                let (power, level) = crate::battle::magnitude_power(self.rng.next(100));
                self.messages.push(format!("MAGNITUDE {level}!"));
                power
            } else if move_effect(mv) == MoveEffect::HpScaled {
                let actor = &self.battler(action.side, action.slot).mon;
                firered_data::battle::hp_scaled_power(mv.power, actor.hp, actor.max_hp)
            } else { u16::from(mv.power) };
            for target in sweep {
                if skipped_first_target == Some(target) && skipped_first_move == action.move_name { continue; }
                if self.soundproof_blocks(target.0, target.1, &action.move_name) {
                    self.soundproof_message(target.0, target.1, &action.move_name);
                } else {
                    self.plan_spread_hit(dex, chart, action, target, mv, power);
                }
            }
            return;
        }

        // Self-targeting boosts, resolved through the generic effect
        // table (EFFECT_<STAT>[_2]_UP).
        if mv.target_user {
            // Cmd_setminimize precedes attackstring/statbuffchange and is
            // conditional on HITMARKER_OBEYS, including called-move context.
            if mv.effect=="EFFECT_MINIMIZE" && self.current_move_obeyed {self.battler_mut(action.side,action.slot).minimized=true;}
            if self.live_action_callbacks {
                if let MoveEffect::MultiBoost {a,b}=move_effect(mv) {
                    self.start_live_stat_boost(action,vec![(a,1),(b,1)],false);return;
                }
                let single=parse_stat_effects(&mv.effect).filter(|v|v.len()==1&&v[0].1>0).or_else(||if mv.effect=="EFFECT_DEFENSE_CURL" {Some(vec![(StatKind::Defense,1)])}else if mv.effect=="EFFECT_MINIMIZE" {Some(vec![(StatKind::Evasion,1)])}else{None});
                if let Some(changes)=single {self.start_live_stat_boost(action,changes,true);return;}
            }
            let checkpoint = self.animation_checkpoint();
            let previous = self.battler(action.side,action.slot).clone();
            // HealHalf (RECOVER / SOFT_BOILED / MILK_DRINK — the effect id
            // covers all three, battle_script_commands.c
            // Cmd_tryhealhalfhealth).
            if let MoveEffect::HealHalf = move_effect(mv) {
                let b = self.battler_mut(action.side, action.slot);
                if b.mon.hp == b.mon.max_hp {
                    self.messages.push("But it failed!".into());
                } else {
                    let heal = (b.mon.max_hp / 2).max(1);
                    b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
                    self.messages.push(format!("{actor_name} regained health!"));
                    self.queue_move_animation_at(action,action.side,action.slot,mv,checkpoint);
                }
                return;
            }
            match mv.effect.as_str() {
                // EFFECT_CAMOUFLAGE: the user's type becomes the terrain's
                // type (decomp Cmd_settypetoterrain + sTerrainToType).
                "EFFECT_CAMOUFLAGE" => {
                    let t = dex
                        .type_id(firered_data::battle::camouflage_type(self.terrain))
                        .unwrap_or(0);
                    let b = self.battler_mut(action.side, action.slot);
                    if b.mon.type_ids.contains(&t) {
                        self.native_but_it_failed();
                    } else {
                        b.mon.type_ids = vec![t];
                        self.messages
                            .push(format!("{actor_name} changed its type!"));
                    }
                }
                "EFFECT_CHARGE" => {
                    // Cmd_setcharge: the two-turn timer is re-armed and the ROM
                    // script has no failure path — no "already charged" case.
                    let a = self.battler_mut(action.side, action.slot);
                    a.charge = 2;
                    self.messages
                        .push(format!("{actor_name} began charging power!"));
                }
                // IMPRISON: this battler's moveset is barred to the foe
                // side (persists until switch-out).
                "EFFECT_IMPRISON" => {
                    let user = (action.side, action.slot);
                    if self.battler(user.0, user.1).imprison {
                        self.native_but_it_failed();
                        return;
                    }
                    let foe = action.side.other();
                    for slot in 0..2 {
                        self.lose_named_move_pp_to_pressure((foe, slot), user, "IMPRISON");
                    }
                    if (0..2).any(|slot| self.battler(user.0, user.1).mon
                        .shares_move_with(&self.battler(foe, slot).mon)) {
                        self.battler_mut(user.0, user.1).imprison = true;
                        self.messages.push(format!("{actor_name} sealed the\nopponent's move(s)!"));
                    } else {
                        self.native_but_it_failed();
                    }
                }
                // EFFECT_REST: full heal + sleep two turns (Gen3 Rest;
                // mirror single-battle battle.rs EFFECT_REST).
                "EFFECT_REST" => {
                    let b = self.battler_mut(action.side, action.slot);
                    if b.mon.hp < b.mon.max_hp {
                        b.mon.hp = b.mon.max_hp;
                        b.status = StatusCondition::Sleep(2);
                    }
                    self.messages
                        .push("Rested and regained health!".into());
                }
                _ => match parse_stat_effects(&mv.effect) {
                    Some(changes) => {
                        for (kind, delta) in changes {
                            self.apply_stage(action.side, action.slot, kind, delta);
                        }
                    }
                    // Effect-id self-boosts (MINIMIZE / DEFENSE_CURL raise a
                    // stage through their own effect, and the multi-stat
                    // family lands here too), plus FOCUS_ENERGY's crit flag
                    // (Cmd_setfocusenergy, battle_script_commands.c:7385).
                    None => match move_effect(mv) {
                        MoveEffect::StatStage { stat, stages } => {
                            if mv.effect == "EFFECT_DEFENSE_CURL" {
                                self.battler_mut(action.side, action.slot).defense_curl = true;
                            }
                            self.apply_stage(action.side, action.slot, stat, stages);
                        }
                        MoveEffect::MultiBoost { a, b } => {
                            self.apply_stage(action.side, action.slot, a, 1);
                            self.apply_stage(action.side, action.slot, b, 1);
                        }
                        // HAZE (Cmd_normalisebuffs): every battler on the
                        // field loses its stages — the doubles reading is
                        // "all four", the user and its ally included.
                        MoveEffect::Haze => {
                            for (side, slot) in [
                                (Side::Player, 0),
                                (Side::Player, 1),
                                (Side::Enemy, 0),
                                (Side::Enemy, 1),
                            ] {
                                let b = self.battler_mut(side, slot);
                                b.stages = StatStages::default();
                            }
                            self.messages
                                .push("All stat changes were eliminated!".into());
                        }
                        MoveEffect::FocusEnergy => {
                            let b = self.battler_mut(action.side, action.slot);
                            if b.focus_energy {
                                self.native_but_it_failed();
                            } else {
                                b.focus_energy = true;
                                self.messages.push(format!(
                                    "{actor_name} is getting pumped!"
                                ));
                            }
                        }
                        _ => self.messages.push(format!(
                            "{actor_name} used {}! But nothing happened!",
                            action.move_name
                        )),
                    },
                },
            }
            let current = self.battler(action.side,action.slot);
            let changed = current.mon.hp != previous.mon.hp
                || current.mon.type_ids != previous.mon.type_ids
                || current.status != previous.status
                || current.stages != previous.stages
                || current.charge != previous.charge
                || current.imprison != previous.imprison
                || current.focus_energy != previous.focus_energy
                || self.player.iter().zip(&checkpoint.actors.0).any(|(a,b)| a.stages != b.stages)
                || self.enemy.iter().zip(&checkpoint.actors.1).any(|(a,b)| a.stages != b.stages);
            if changed {
                self.queue_move_animation_at(action,action.side,action.slot,mv,checkpoint);
            }
            return;
        }


        self.execute_target_status_or_hit(
            dex, chart, action, mv, &actor_name, rebound, disobedient_move,
            skipped_first_target, &skipped_first_move, one_target, resolved_target,
        );
    }
}
