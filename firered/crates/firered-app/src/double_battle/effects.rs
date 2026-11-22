//! Effects for double battles.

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

        // FOLLOW_ME: the user becomes its side's lure for the rest of the
        // turn (Cmd_setforcedtarget, battle_script_commands.c:8702-8706);
        // the lure is dropped at the turn's end (TurnValuesCleanUp,
        // battle_main.c:3653-3654) and holds only against the other side.
        if mv.effect == "EFFECT_FOLLOW_ME" {
            self.queue_move_animation(action, action.side, action.slot, mv);
            self.followme[side_index(action.side)] = Some(action.slot);
            self.messages
                .push(format!("{actor_name} became the center of attention!"));
            return;
        }

        // PROTECT / DETECT / ENDURE (Cmd_setprotectlike,
        // battle_script_commands.c:6220-6253): the shield lasts this turn,
        // the odds decay across consecutive PROTECT-family uses
        // (sProtectSuccessRates = 100/50/25/12.5%, :701), any other move
        // resets the streak, and the turn's last battler may never raise it
        // (:6228-6229).
        if let MoveEffect::Protect | MoveEffect::Endure = move_effect(mv) {
            let uses = self.battler(action.side, action.slot).protect_uses;
            let same_family = previous_move.as_deref().and_then(|name| dex.move_(name))
                .is_some_and(|previous| matches!(move_effect(previous), MoveEffect::Protect | MoveEffect::Endure));
            let uses = if same_family { uses } else { 0 };
            let rate: u32 = match uses {
                0 => u16::MAX as u32, // USHRT_MAX
                1 => u16::MAX as u32 / 2,
                2 => u16::MAX as u32 / 4,
                _ => u16::MAX as u32 / 8,
            };
            let roll = self.rng.next(u16::MAX as u32 + 1);
            if roll <= rate && !self.turn_last {
                self.queue_move_animation(action, action.side, action.slot, mv);
                let b = self.battler_mut(action.side, action.slot);
                b.protect_uses = uses.saturating_add(1);
                if move_effect(mv) == MoveEffect::Endure {
                    b.endured = true;
                    self.messages
                        .push(format!("{actor_name} braced itself!"));
                } else {
                    b.protected = true;
                    self.messages
                        .push(format!("{actor_name} protected itself!"));
                }
            } else {
                let b = self.battler_mut(action.side, action.slot);
                b.protect_uses = 0;
                self.native_missed_failure();
            }
            return;
        }

        // REFLECT / LIGHT_SCREEN (Cmd_setreflect :6415-6433,
        // Cmd_setlightscreen :7084-7101): five turns for the user's side,
        // re-arming fails; in a double battle with both actives up the ROM
        // announces the team-wide version (B_MSG_SET_REFLECT_DOUBLE /
        // B_MSG_SET_LIGHTSCREEN_DOUBLE).
        if let MoveEffect::Screen { special } = move_effect(mv) {
            let side = side_index(action.side);
            let timer = if special {
                &mut self.light_screen[side]
            } else {
                &mut self.reflect[side]
            };
            if *timer > 0 {
                self.native_missed_failure();
            } else {
                *timer = 5;
                self.queue_move_animation(action, action.side, action.slot, mv);
                let team = self.alive_on(action.side) == 2;
                self.messages.push(match (special, team) {
                    (true, true) => "The team became shrouded in a light screen!".into(),
                    (true, false) => format!("{actor_name} raised SP. DEF!"),
                    (false, true) => "The team became protected by a REFLECT!".into(),
                    (false, false) => format!("{actor_name} raised DEFENSE!"),
                });
            }
            return;
        }

        // SAFEGUARD (Cmd_setsafeguard, battle_script_commands.c:8266-8283):
        // five turns of status protection for the whole side (both actives),
        // re-arming fails.
        if let MoveEffect::Safeguard = move_effect(mv) {
            let side = side_index(action.side);
            if self.safeguard[side] > 0 {
                self.native_missed_failure();
            } else {
                self.queue_move_animation(action, action.side, action.slot, mv);
                self.safeguard[side] = 5;
                self.messages
                    .push("The team became covered by a veil!".into());
            }
            return;
        }

        // MIST (Cmd_setmist, battle_script_commands.c:7367-7383): five
        // turns of stat-drop protection for the whole side.
        if let MoveEffect::Mist = move_effect(mv) {
            let side = side_index(action.side);
            if self.mist[side] > 0 {
                self.native_but_it_failed();
            } else {
                self.queue_move_animation(action, action.side, action.slot, mv);
                self.mist[side] = 5;
                self.messages
                    .push(format!("{actor_name} shrouded itself in MIST!"));
            }
            return;
        }

        // HEAL_BELL / AROMATHERAPY (Cmd_healpartystatus,
        // battle_script_commands.c:7995-8100): clears the status of the
        // user, its partner (doubles) and every benched party member of the
        // side. HEAL_BELL skips SOUNDPROOF members; AROMATHERAPY cures
        // everyone.
        if let MoveEffect::HealBell = move_effect(mv) {
            let aroma = action.move_name == "AROMATHERAPY";
            let blocked = self.heal_party_status(action.side, action.slot, aroma);
            self.messages.push(if aroma {
                "A soothing aroma wafted through the area!".into()
            } else {
                "A bell chimed!".into()
            });
            for slot in blocked {
                self.messages.push(format!("{}'s SOUNDPROOF blocks HEAL BELL!", self.prefixed_battler_name(action.side, slot)));
            }
            return;
        }

        // UPROAR (MOVE_EFFECT_UPROAR, battle_script_commands.c:2440-2454):
        // the shout sets its own 2..5-turn lock the first time and then keeps
        // hitting (`jumpifstatus2 BS_ATTACKER, STATUS2_MULTIPLETURNS,
        // BattleScript_UproarHit`, data/battle_scripts_1.s:2068-2077).
        if let MoveEffect::Uproar = move_effect(mv) {
            if self.battler(action.side, action.slot).uproar == 0 {
                let turns = 2 + self.rng.next(4) as u8;
                self.battler_mut(action.side, action.slot).uproar = turns;
                self.battler_mut(action.side,action.slot).multiple_turns=true;
                self.battler_mut(action.side,action.slot).locked_action=Some(action.clone());
                // STRINGID_PKMNCAUSEDUPROAR = "{X} caused an UPROAR!"
                // (battle_message.c:166).
                self.messages
                    .push(format!("{actor_name} caused an UPROAR!"));
            }
            // fall through: the shout lands its damage this turn too
        }

        // MUD_SPORT / WATER_SPORT (Cmd_settypebasedhalvers,
        // battle_script_commands.c:9316-9340): the user plants a field-wide
        // halver — Electric or Fire *power* is cut in half for as long as it
        // stays in (pokemon.c:2492-2495 reads every battler's flag), and the
        // second use fails while its own is up.
        if let MoveEffect::Sport { electric } = move_effect(mv) {
            let already = {
                let b = self.battler(action.side, action.slot);
                if electric { b.mud_sport } else { b.water_sport }
            };
            if already {
                self.native_but_it_failed();
            } else {
                self.queue_move_animation(action, action.side, action.slot, mv);
                let b = self.battler_mut(action.side, action.slot);
                if electric {
                    b.mud_sport = true;
                } else {
                    b.water_sport = true;
                }
                self.messages.push(if electric {
                    "Electricity's power was weakened!".into()
                } else {
                    "Fire's power was weakened!".into()
                });
            }
            return;
        }

        // SPIKES (Cmd_trysetspikes, battle_script_commands.c:8110-8125): the
        // hazard goes on the *opposing side* (two actives share it in a
        // double battle) and stacks up to three layers.
        if let MoveEffect::Spikes = move_effect(mv) {
            let foe = side_index(action.side.other());
            if self.spikes[foe] >= 3 {
                self.native_but_it_failed();
            } else {
                self.spikes[foe] += 1;
                self.messages.push(
                    "SPIKES were scattered all around the opponent's side!".into(),
                );
            }
            return;
        }

        // The phasing owner preserves the script's ability/root, accuracy,
        // party-count, level and original-party-slot selection order.
        if let MoveEffect::Roar = move_effect(mv) {
            self.execute_roar(action, mv, dex);
            return;
        }

        // INGRAIN (Cmd_trysetroots, battle_script_commands.c:8933-8944): the
        // user roots itself — 1/16 max HP at every turn's end
        // (ENDTURN_INGRAIN, battle_util.c:760-771) and no forced switch-out —
        // and a repeat fails.
        if let MoveEffect::Ingrain = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            if b.rooted {
                self.native_but_it_failed();
            } else {
                b.rooted = true;
                self.messages
                    .push(format!("{actor_name} planted its roots!"));
            }
            return;
        }

        // LEECH_SEED (Cmd_setseeded, battle_script_commands.c:6436-6455):
        // planting on an adjacent battler — the ally included, since the
        // move is MOVE_TARGET_SELECTED — fails on Grass types and on an
        // already-seeded target; the drain is 1/8 max HP per turn end into
        // the seeder's own HP (ENDTURN_LEECH_SEED, battle_util.c:789-804).
        if let MoveEffect::LeechSeed = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let foe_side = tgt_side;
            let target_mon=self.battler(foe_side,target);
            if target_mon.sub_hp>0 {
                // attackcanceler's protected MISS flag survives the script's
                // substitute jump and wins in Cmd_resultmessage.
                if target_mon.protected && mv.protect_affected {
                    let name=target_mon.mon.display_name().to_string();self.native_move_flag(1);self.messages.push(format!("{name}\nprotected itself!"));
                } else {self.native_but_it_failed();}
                return;
            }
            let hit=if target_mon.protected && mv.protect_affected {false}
                else if self.sure_hit(action,foe_side,target) {true}
                else if target_mon.semi_move().is_some() {false}
                else {
                    let actor=self.battler(action.side,action.slot);
                    let chance=firered_data::battle::status_accuracy(&actor.mon,actor.stages.accuracy,
                        &target_mon.mon,target_mon.stages.evasion,target_mon.foresight,self.eff_weather(),90,false);
                    move_hits(chance,self.rng.next(100))
                };
            let grass = self
                .battler(foe_side, target)
                .mon
                .type_ids
                .iter()
                .any(|&t| dex.type_name(t) == Some("TYPE_GRASS"));
            if !hit || self.battler(foe_side, target).seeded {
                self.native_move_flag(1);
                let name=self.battler(foe_side,target).mon.display_name().to_string();
                self.messages.push(format!("{name} evaded\nthe attack!"));
                return;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            if grass {
                self.native_move_flag(1);
                self.messages
                    .push(format!("It doesn't affect\n{dname}…"));
                return;
            }
            let d = self.battler_mut(foe_side, target);
            d.seeded = true;
            d.seeded_by = Some((action.side, action.slot));
            self.messages
                .push(format!("{dname} was seeded!"));
            return;
        }

        // YAWN (Cmd_setyawn, battle_script_commands.c:8959-8971): a two-turn
        // fuse on the target (MOVE_TARGET_SELECTED, so exactly one foe in a
        // double battle); it fails on a battler that is already drowsy or
        // already statused, and the sleep itself is rolled at the turn end
        // (ENDTURN_YAWN, battle_util.c:1032-1047).
        if let MoveEffect::Yawn = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let foe_side = tgt_side;
            let (drowsy, statused, dname) = {
                let d = self.battler(foe_side, target);
                (
                    d.yawn > 0,
                    !matches!(d.status, StatusCondition::None),
                    d.mon.display_name().to_string(),
                )
            };
            if drowsy || statused {
                self.native_but_it_failed();
            } else {
                self.battler_mut(foe_side, target).yawn = 2;
                self.messages
                    .push(format!("{dname} grew drowsy!"));
            }
            return;
        }

        if let MoveEffect::FutureSight=move_effect(mv) {
            let Some((side,slot))=self.pick_target(action,mv) else {self.native_but_it_failed();return;};
            let index=battler_index(side,slot);
            if self.future_shots[index].is_some(){self.native_but_it_failed();return;}
            let a=self.battler(action.side,action.slot);let d=self.battler(side,slot);
            let mut damage=u32::from(crate::battle::future_attack_damage(self.damage_modifiers(action.side, action.slot, side),
                &a.mon,&a.stages,a.status,&d.mon,&d.stages,d.status,mv,false,false,self.eff_weather()));
            let screen=if is_physical_type(mv){self.reflect[side_index(side)]>0}else{self.light_screen[side_index(side)]>0};
            if screen {damage=if self.alive_on(side)==2{2*(damage/3)}else{damage/2};damage=damage.max(1);}
            if a.helping_hand {damage=damage*3/2;}
            self.future_shots[index]=Some(DoubleFutureShot{turns:3,attacker:(action.side,action.slot),move_data:mv.clone(),damage:damage.min(u32::from(u16::MAX)) as u16});
            self.queue_move_animation(action,side,slot,mv);
            // gFutureMoveUsedStringIds uses a distinct Doom Desire caption.
            self.messages.push(if mv.name == "FUTURE_SIGHT" {
                format!("{actor_name} foresaw\nan attack!")
            } else {
                format!("{actor_name} chose\n{} as its destiny!", self.move_label(&mv.name))
            });
            return;
        }

        // WISH (Cmd_trywish, battle_script_commands.c:8899-8930): a two-turn
        // promise for the user's own side — half the *current* occupant's max
        // HP lands at the end of the second turn (ENDTURN_WISH), and a second
        // WISH fails while one is pending.
        if let MoveEffect::Wish = move_effect(mv) {
            let side = side_index(action.side);
            if self.wish[side].is_some() {
                self.native_but_it_failed();
            } else {
                self.wish[side] = Some((2, action.slot));
                self.messages.push(format!("{actor_name} made a wish!"));
            }
            return;
        }

        // MOONLIGHT / MORNING_SUN / SYNTHESIS (Cmd_recoverbasedonsunlight,
        // battle_script_commands.c:8478-8501): half max HP, two thirds in
        // harsh sunlight, a quarter in any other weather — and a full-HP
        // user fails.
        if let MoveEffect::WeatherHeal = move_effect(mv) {
            let (hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.hp, b.mon.max_hp)
            };
            if hp == max {
                self.native_but_it_failed();
                return;
            }
            let amount = if self.weather == 0 {
                max / 2
            } else if self.weather == 2 {
                20 * max / 30
            } else {
                max / 4
            }
            .max(1);
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp = (b.mon.hp + amount).min(b.mon.max_hp);
            self.messages
                .push(format!("{actor_name} regained health!"));
            return;
        }

        // PSYCH_UP (Cmd_copyfoestats, BattleScript_EffectPsychUp
        // battle_scripts_1.s:1786-1795): the user overwrites its own stat
        // stages with the target's — a double battle reads it as any other
        // MOVE_TARGET_SELECTED move, so it can steal from either foe.
        if let MoveEffect::PsychUp = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let foe_side = tgt_side;
            let stages = self.battler(foe_side, target).stages.clone();
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).stages = stages;
            self.messages
                .push(format!("{actor_name} copied {dname}'s stat changes!"));
            return;
        }

        // FLATTER (BattleScript_EffectFlatter, battle_scripts_1.s:2147-2165):
        // the target's SP. ATK goes up one stage and it gets confused; a
        // SUBSTITUTE turns the move away and an already-confused target with
        // a maxed stat fails.
        if let MoveEffect::Swagger = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            if self.has_sub(foe_side, target) {
                self.messages
                    .push(format!("It doesn't affect {dname}..."));
                return;
            }
            {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                let acc = accuracy_eff(mv.accuracy, a.stages.accuracy, d.stages.evasion);
                if !self.sure_hit(action,foe_side,target) && (self.battler(foe_side,target).semi_move().is_some() || !move_hits(acc, self.rng.next(100))) {
                    self.messages
                        .push(format!("{actor_name}'s attack missed!"));
                    self.native_move_flag(1);return;
                }
            }
            let flatter = action.move_name == "FLATTER";
            let (kind, stages) = if flatter {
                (StatKind::SpAtk, 1)
            } else {
                (StatKind::Attack, 2)
            };
            let maxed = {
                let b = self.battler(foe_side, target);
                let stage = match kind {
                    StatKind::SpAtk => b.stages.sp_atk,
                    _ => b.stages.attack,
                };
                stage >= 6 && b.confusion > 0
            };
            if maxed {
                self.native_but_it_failed();
                return;
            }
            self.apply_stage(foe_side, target, kind, stages);
            let turns = (2 + self.rng.next(4)) as u8;
            let d = self.battler_mut(foe_side, target);
            d.confusion = turns;
            self.messages
                .push(format!("{dname} became confused!"));
            return;
        }

        // MEMENTO (BattleScript_EffectMemento, battle_scripts_1.s:2199-2220):
        // the user faints and the target loses two ATTACK and two SP. ATK
        // stages; a SUBSTITUTE blocks the drop.
        if let MoveEffect::Memento = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            if self.has_sub(foe_side, target) {
                self.native_but_it_failed();
                return;
            }
            self.lower_stage(foe_side, target, StatKind::Attack, -2);
            self.lower_stage(foe_side, target, StatKind::SpAtk, -2);
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp = 0;
            b.faint_announced = true;
            self.messages
                .push(format!("{actor_name} fainted!"));
            return;
        }

        // FORESIGHT / ODOR_SLEUTH (Cmd_setforesight,
        // battle_script_commands.c:8127-8130): the target is identified — its
        // evasion stops counting (the Normal/Fighting-vs-Ghost half of the
        // effect needs a chart override and is still open).
        if let MoveEffect::Foresight = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            self.battler_mut(tgt_side, target).foresight = true;
            let dname = self
                .battler(tgt_side, target)
                .mon
                .display_name()
                .to_string();
            self.messages
                .push(format!("{actor_name} identified {dname}!"));
            return;
        }

        // ROLE_PLAY (Cmd_trycopyability, BattleScript_EffectRolePlay
        // battle_scripts_1.s:2341-2351): the user's ability becomes the
        // target's, unless that ability is one of the uncopyable ones.
        if let MoveEffect::RolePlay = move_effect(mv) {
            if self.live_action_callbacks && !rebound {
                if let Some((side,slot))=self.pick_target(action,mv) {self.start_live_utility_move(action,side,slot,UtilityMoveKind::RolePlay);}
                else {self.native_but_it_failed();}
                return;
            }
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let ability = self.battler(foe_side, target).mon.ability.clone();
            let copyable = matches!(
                ability.as_deref(),
                Some("NONE") | Some("WONDER_GUARD") | None
            ) == false;
            if !copyable {
                self.native_but_it_failed();
                return;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).set_temporary_ability(ability);
            self.messages
                .push(format!("{actor_name} copied {dname}'s ability!"));
            return;
        }

        // SPITE (Cmd_tryspiteppreduce, battle_script_commands.c:7943-7982):
        // the slot holding gLastMoves[target] loses `Random() % 4 + 2` PP
        // (2-5, capped at what it holds); a last move with PP <= 1 — or one
        // not on the moveset — refuses the move.
        if let MoveEffect::Spite = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let foe_side = tgt_side;
            let last = self.battler(foe_side, target).last_move.clone();
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            let found = {
                let b = self.battler(foe_side, target);
                last.as_deref()
                    .and_then(|n| b.mon.moves.iter().position(|(m, _)| m == n))
                    .map(|i| (i, b.mon.moves[i].1))
            };
            let ok = found.is_some_and(|(_, pp)| pp > 1);
            if let (true, Some((i, pp))) = (ok, found) {
                let deduct = (2 + self.rng.next(4) as u8).min(pp);
                let b = self.battler_mut(foe_side, target);
                b.mon.moves[i].1 = pp - deduct;
                let last = last.unwrap_or_default();
                self.messages
                    .push(format!("{dname}'s {last} lost PP!"));
            } else {
                self.native_but_it_failed();
            }
            return;
        }

        // TELEPORT (BattleScript_EffectTeleport, battle_scripts_1.s:1921-1930):
        // the trainer-battle branch is "But it failed!" — and the doubles
        // engine only ever runs trainer battles.
        if let MoveEffect::Teleport = move_effect(mv) {
            self.native_but_it_failed();
            return;
        }

        // NIGHTMARE (BattleScript_EffectNightmare): only a sleeping victim
        // can be haunted, and it then loses a quarter of its max HP at each
        // turn end (ENDTURN_NIGHTMARES, battle_util.c). Doubles plays it as
        // any other single-target status move.
        if let MoveEffect::Nightmare = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            let d = self.battler_mut(foe_side, target);
            if !matches!(d.status, StatusCondition::Sleep(_)) || d.nightmare {
                self.messages.push(format!("But it failed!"));
            } else {
                d.nightmare = true;
                self.messages
                    .push(format!("{dname} fell into a NIGHTMARE!"));
            }
            return;
        }

        // CURSE (BattleScript_EffectCurse, battle_scripts_1.s:1478-1505): a
        // Ghost pays half its HP to curse the target (a quarter of the
        // target's max HP at each turn end, ENDTURN_CURSE) — anyone else
        // spends the same half HP on SPEED down / ATTACK and DEFENSE up on
        // itself (`maxattackhalvehp`, Cmd_cursetarget :8093-8108).
        if let MoveEffect::Curse = move_effect(mv) {
            let ghost = dex.type_id("TYPE_GHOST");
            let user_is_ghost = self
                .battler(action.side, action.slot)
                .mon
                .type_ids
                .iter()
                .any(|t| Some(*t) == ghost);
            if user_is_ghost {
                let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                    self.native_but_it_failed();
                    return;
                };
                let foe_side = tgt_side;
                if self.battler(foe_side, target).cursed {
                    self.native_but_it_failed();
                    return;
                }
                let dname = self.battler(foe_side, target).mon.display_name().to_string();
                self.battler_mut(foe_side, target).cursed = true;
                let b = self.battler_mut(action.side, action.slot);
                let cost = (b.mon.max_hp / 2).max(1);
                b.mon.hp = b.mon.hp.saturating_sub(cost);
                self.messages.push(format!("{actor_name} cut its own HP and laid a curse on {dname}!"));
                return;
            }
            let (hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.hp, b.mon.max_hp)
            };
            if hp <= max / 2 {
                self.native_but_it_failed();
                return;
            }
            self.lower_stage(action.side, action.slot, StatKind::Speed, -1);
            self.apply_stage(action.side, action.slot, StatKind::Attack, 1);
            self.apply_stage(action.side, action.slot, StatKind::Defense, 1);
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp = b.mon.hp.saturating_sub((max / 2).max(1));
            self.messages.push(format!("{actor_name} cut its own HP!"));
            return;
        }

        // GRUDGE (Cmd_trysetgrudge, battle_script_commands.c:9061-9072): the
        // user swears revenge — whoever knocks it out loses every PP of the
        // move that did it (:2894-2910, STRUGGLE exempt).
        if let MoveEffect::Grudge = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            if b.grudge {
                self.native_but_it_failed();
            } else {
                b.grudge = true;
                self.messages
                    .push(format!("{actor_name} wants the foe to bear a GRUDGE!"));
            }
            return;
        }

        // DESTINY_BOND (BattleScript_EffectDestinyBond): the user and the
        // battler that takes it down leave together
        // (battle_script_commands.c:2879-2889).
        if let MoveEffect::DestinyBond = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            b.destiny_bond = true;
            self.messages
                .push(format!("{actor_name} is hoping to take its attacker down with it!"));
            return;
        }

        // LOCK_ON / MIND_READER (Cmd_setalwayshitflag): the next strike is
        // sure to land for the mark's two turns of clock (STATUS3_ALWAYS_HITS).
        if let MoveEffect::LockOn = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            if !self.normal_status_target_lands(action,mv,tgt_side,target) {return;}
            let dname = self
                .battler(tgt_side, target)
                .mon
                .display_name()
                .to_string();
            let marked=self.battler_mut(tgt_side,target);
            marked.always_hit=2;marked.sure_hit_by=Some((action.side,action.slot));
            self.messages
                .push(format!("{actor_name} took aim at {dname}!"));
            return;
        }

        // MEAN_LOOK / SPIDER_WEB / BLOCK (Cmd_setsemiinvulnerablebit's
        // sibling, EFFECT_MEAN_LOOK): the target can't leave — in a trainer
        // battle that shows up as "can't be switched out".
        if let MoveEffect::MeanLook = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            if self.battler(tgt_side,target).semi_move().is_some() {
                self.native_but_it_failed();return;
            }
            // NO_ACC_CALC checks protection, never rolls ordinary accuracy.
            // Target escape-prevention and substitute guards follow it.
            if self.battler(tgt_side,target).protected && mv.protect_affected {
                let name=self.battler(tgt_side,target).mon.display_name().to_string();
                self.native_move_flag(1);self.messages.push(format!("{name}\nprotected itself!"));return;
            }
            if self.battler(tgt_side,target).trapped || self.battler(tgt_side,target).sub_hp>0 {
                self.native_but_it_failed();return;
            }
            let dname = self
                .battler(tgt_side, target)
                .mon
                .display_name()
                .to_string();
            let marked=self.battler_mut(tgt_side,target);
            marked.trapped=true;marked.trapped_by=Some((action.side,action.slot));
            self.messages
                .push(format!("{dname} can't\nescape now!"));
            return;
        }

        // CONVERSION (Cmd_tryconversiontypechange): the user takes the type
        // of its first move.
        if let MoveEffect::Conversion = move_effect(mv) {
            let first = self.battler(action.side, action.slot).mon.moves.first().cloned();
            let Some((name, _)) = first else {
                self.native_but_it_failed();
                return;
            };
            let Some(type_id) = dex.move_(&name).map(|m| m.type_id) else {
                self.native_but_it_failed();
                return;
            };
            let b = self.battler_mut(action.side, action.slot);
            b.mon.type_ids = vec![type_id];
            self.messages
                .push(format!("{actor_name}'s type changed to {name}'s type!"));
            return;
        }

        // Mirror Move reads the user's incoming history, then the called
        // script pays the selected physical cell using its actual target.
        if let MoveEffect::MirrorMove = move_effect(mv) {
            self.start_mirror_move(dex,chart,action);
            return;
        }

        // TRICK (Cmd_tryswapitems): the two battlers trade held items.
        if let MoveEffect::Trick = move_effect(mv) {
            let Some((tgt_side,target))=self.pick_target(action,mv) else {
                self.native_but_it_failed();return;
            };
            if !self.normal_status_target_lands(action,mv,tgt_side,target) {return;}
            // Even a tower/opponent failure occurs after accuracycheck.
            if !self.item_transfer_allowed(action) || (self.trainer_id.as_deref() != Some("SECRET_BASE") && self.item_knocked_off(tgt_side, target)) {
                self.native_but_it_failed();return;
            }
            let foe_side = tgt_side;
            let (mine, theirs) = {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                (a.mon.held_item.clone(), d.mon.held_item.clone())
            };
            let check=firered_data::battle::trick_item_check(&self.battler(action.side,action.slot).mon,&self.battler(foe_side,target).mon);
            match check {
                firered_data::battle::TrickItemCheck::Failed => {
                    self.native_but_it_failed();return;
                }
                firered_data::battle::TrickItemCheck::StickyHold => {
                    let mon=self.battler(foe_side,target).mon.display_name();
                    let prefix=if foe_side==Side::Enemy {"Foe "} else {""};
                    self.messages.push(format!("{prefix}{mon}'s STICKY HOLD\nmade {} ineffective!",self.move_label(&mv.name)));return;
                }
                firered_data::battle::TrickItemCheck::Allowed => {}
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).mon.held_item = None;
            self.battler_mut(action.side, action.slot).changed_item = theirs;
            self.battler_mut(foe_side, target).mon.held_item = mine;
            self.write_transfer_items(action, foe_side, target);
            self.battler_mut(action.side,action.slot).choiced=None;
            self.battler_mut(foe_side,target).choiced=None;
            self.messages
                .push(format!("{actor_name} switched items with {dname}!"));
            return;
        }

        // BELLY_DRUM (Cmd_maxattackhalvehp): half the HP buys a maximised
        // ATTACK stage, and it fails at or below half HP.
        if let MoveEffect::BellyDrum = move_effect(mv) {
            let (hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.hp, b.mon.max_hp)
            };
            if hp <= max / 2 {
                self.native_but_it_failed();
                return;
            }
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp -= (max / 2).max(1);
            b.stages.attack = 6;
            self.messages
                .push(format!("{actor_name} cut its own HP and maximized its ATTACK!"));
            return;
        }

        // PAIN_SPLIT (Cmd_painsplitdmgcalc): both battlers end up at the
        // average of their HP.
        if let MoveEffect::PainSplit = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let foe_side = tgt_side;
            let (a_hp, d_hp) = {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                (a.mon.hp as u32, d.mon.hp as u32)
            };
            let avg = ((a_hp + d_hp) / 2) as u16;
            let (a_max, d_max) = {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                (a.mon.max_hp, d.mon.max_hp)
            };
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).mon.hp = avg.min(a_max);
            self.battler_mut(foe_side, target).mon.hp = avg.min(d_max);
            self.messages
                .push(format!("The battlers shared their pain with {dname}!"));
            return;
        }

        // STOCKPILE / SPIT_UP / SWALLOW (battle_script_commands.c:6560-6645).
        if let MoveEffect::Stockpile = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            if b.stockpile >= 3 {
                self.native_missed_failure();
            } else {
                b.stockpile += 1;
                let n = b.stockpile;
                b.stages.defense = (b.stages.defense + 1).min(6);
                b.stages.sp_def = (b.stages.sp_def + 1).min(6);
                self.messages
                    .push(format!("{actor_name} stockpiled {n}!"));
            }
            return;
        }
        if let MoveEffect::Swallow = move_effect(mv) {
            let (count, hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.stockpile, b.mon.hp, b.mon.max_hp)
            };
            if count == 0 || hp == max {
                self.battler_mut(action.side, action.slot).stockpile = 0;
                self.messages.push("But it failed!".into());
                return;
            }
            let heal = (max / (1 << (3 - count.min(3)))).max(1);
            let b = self.battler_mut(action.side, action.slot);
            b.stockpile = 0;
            b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
            self.messages
                .push(format!("{actor_name} regained health!"));
            return;
        }

        if let MoveEffect::BatonPass = move_effect(mv) {
            self.execute_baton_pass(action, mv, dex);
            return;
        }

        // PERISH_SONG (Cmd_trysetperishsong, battle_script_commands.c:
        // 8133-8159): every battler that can hear it gets a three-turn
        // countdown — in a double battle that is all four, the user and its
        // ally included (SOUNDPROOF is the one that shrugs it off). The fuses
        // tick at each turn's end (battle_util.c:1117-1134).
        if let MoveEffect::PerishSong = move_effect(mv) {
            self.perish_pressure(action);
            if self.set_perish_song() {
                self.messages.push("All affected POKéMON will faint in three turns!".into());
                for (side, slot) in (0..4).map(battler_at) {
                    if self.battler(side, slot).mon.ability.as_deref() == Some("SOUNDPROOF") {
                        self.messages.push(format!("{}'s SOUNDPROOF blocks PERISH SONG!", self.prefixed_battler_name(side, slot)));
                    }
                }
            } else { self.native_but_it_failed(); }
            return;
        }

        // REFRESH (Cmd_cureifburnedparalysedorpoisoned): the user shakes off
        // poison, burn or paralysis — nothing else.
        if let MoveEffect::Refresh = move_effect(mv) {
            if self.live_action_callbacks {
                self.start_live_utility_move(action, action.side, action.slot, UtilityMoveKind::Refresh);
                return;
            }
            if self.battler(action.side, action.slot).status.curable_by_refresh() {
                self.queue_move_animation(action, action.side, action.slot, mv);
                let b = self.battler_mut(action.side, action.slot);
                b.status = StatusCondition::None;
                b.toxic = 0;
                self.write_status_data(battler_index(action.side, action.slot));
                self.messages.push(format!("{actor_name}'s status\nreturned to normal!"));
            } else {
                self.native_but_it_failed();
            }
            return;
        }

        // TICKLE (EFFECT_TICKLE → MultiDrop): the target loses one ATTACK and
        // one DEFENSE stage, through the usual MIST / SUBSTITUTE gates.
        if let MoveEffect::MultiDrop { a, b } = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            self.lower_stage(foe_side, target, a, -1);
            self.lower_stage(foe_side, target, b, -1);
            return;
        }

        // SKILL_SWAP (Cmd_tryswapabilities, battle_script_commands.c:
        // 8999-9017): the two abilities trade places, unless either side is
        // ability-less or holds WONDER_GUARD.
        if let MoveEffect::SkillSwap = move_effect(mv) {
            if self.live_action_callbacks && !rebound {
                if let Some((side,slot))=self.pick_target(action,mv) {self.start_live_utility_move(action,side,slot,UtilityMoveKind::SkillSwap);}
                else {self.native_but_it_failed();}
                return;
            }
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let (mine, theirs) = {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                (a.mon.ability.clone(), d.mon.ability.clone())
            };
            let blocked = |ab: &Option<String>| {
                ab.as_deref() == Some("WONDER_GUARD")
            };
            if (matches!(mine.as_deref(),None|Some("NONE")) && matches!(theirs.as_deref(),None|Some("NONE"))) || blocked(&mine) || blocked(&theirs) {
                self.native_but_it_failed();
                return;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).set_temporary_ability(theirs);
            self.battler_mut(foe_side, target).set_temporary_ability(mine);
            self.messages
                .push(format!("{actor_name} swapped abilities with {dname}!"));
            return;
        }

        // RECYCLE (Cmd_tryrecycleitem, battle_script_commands.c:9366-9385):
        // the item this battler last ate comes back, if its hands are free.
        if let MoveEffect::Recycle = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            let Some(item) = b.last_consumed.take_if(|_| b.mon.held_item.is_none()) else {
                self.native_but_it_failed();
                return;
            };
            b.knocked_item = None;
            b.mon.held_item = Some(item.clone());
            let name = self.studio_items.as_deref().unwrap_or(firered_data::ItemDb::shared()).display_name(&item);
            let actor = self.prefixed_battler_name(action.side, action.slot);
            self.messages.push(format!("{actor} found\none {name}!"));
            return;
        }

        // METRONOME (Cmd_metronome, battle_script_commands.c:7519-7548): roll
        // a move id, re-roll past MOVES_COUNT and past the full forbidden
        // table, then hand the move to the normal pipeline.
        if let MoveEffect::Metronome = move_effect(mv) {
            loop {
                let id = self.rng.next(0x200) + 1;
                if id >= dex.moves_count() {
                    continue;
                }
                let Some(candidate) = dex.move_by_id(id) else {
                    continue;
                };
                if firered_data::battle::metronome_forbidden(&candidate.name) {
                    continue;
                }
                self.execute_called_move(dex, chart, action, candidate.name.clone());
                return;
            }
        }

        // MIMIC reads gLastMoves and caps PP at 5. SKETCH instead reads
        // gLastPrintedMoves, bars only STRUGGLE/SKETCH/empty, and writes the
        // copied move's full base PP permanently (Cmd_copymovepermanently).
        if let MoveEffect::Mimic = move_effect(mv) {
            let Some(target) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return;
            };
            let (t_side, t_slot) = target;
            let is_sketch = mv.effect == "EFFECT_SKETCH";
            let (last, transformed) = {
                let t = self.battler(t_side, t_slot);
                let me = self.battler(action.side, action.slot);
                (if is_sketch { t.last_printed_move.clone() } else { t.last_move.clone() }, me.transformed)
            };
            let subbed = self.battler(t_side, t_slot).sub_hp > 0;
            let copy = last.filter(|name| {
                !subbed && !transformed && dex.move_(name).is_some()
                    && !matches!(name.as_str(), "NONE" | "MOVE_NONE" | "UNAVAILABLE" | "MOVE_UNAVAILABLE")
                    && if is_sketch { !matches!(name.as_str(), "STRUGGLE" | "SKETCH") }
                    else { !firered_data::battle::mimic_forbidden(name) }
            });
            let Some(copy) = copy else {
                self.native_but_it_failed();
                return;
            };
            let base_pp = dex.move_(&copy).unwrap().pp;
            let pp = if is_sketch { base_pp } else { base_pp.min(5) };
            let slot = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .iter()
                .position(|(n, _)| *n == action.move_name);
            let knows = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .iter()
                .any(|(n, _)| *n == copy);
            if knows || slot.is_none() {
                self.native_but_it_failed();
                return;
            }
            let slot = slot.unwrap();
            {
                let b = self.battler_mut(action.side, action.slot);
                b.mon.moves[slot] = (copy.clone(), pp);
                if is_sketch {
                    // SKETCH is the permanent one (copymovepermanently): the
                    // game layer writes this slot back over the party row.
                    b.sketched = Some((slot, copy.clone(), pp));
                    b.party_moves[slot] = (copy.clone(), pp);
                }
            }
            if is_sketch && action.side == Side::Player {
                let index = self.slot_party_index[action.slot];
                if let Some(row) = self.player_party.get_mut(index) {
                    if let Some(entry) = row.moves.get_mut(slot) { *entry = (copy.clone(), pp); }
                }
            }
            let verb = if is_sketch { "SKETCHED" } else { "learned" };
            self.messages.push(format!("{actor_name} {verb}\n{}!", self.move_label(&copy)));
            return;
        }

        // SLEEP_TALK (Cmd_trychoosesleeptalkmove, battle_script_commands.c:
        // 7866-7902): while asleep, call a random one of the user's own moves
        // — skipping the IsInvalidForSleepTalkOrAssist set, FOCUS_PUNCH,
        // UPROAR and the two-turn moves, but *not* the spent ones (the ROM's
        // mask is `~MOVE_LIMITATION_PP`). The pick is `Random() & 3` re-rolled
        // onto a usable slot.
        if let MoveEffect::SleepTalk = move_effect(mv) {
            let asleep = matches!(
                self.battler(action.side, action.slot).status,
                StatusCondition::Sleep(_)
            );
            if !asleep {
                self.native_but_it_failed();
                return;
            }
            let own: Vec<(String, u8)> = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .clone();
            let usable: Vec<usize> = (0..own.len())
                .filter(|&i| {
                    let (n, _) = &own[i];
                    !firered_data::battle::invalid_for_sleep_talk_or_assist(n)
                        && n != "FOCUS_PUNCH"
                        && n != "UPROAR"
                        && !dex
                            .move_(n)
                            .map(|m| firered_data::battle::is_two_turn_move(&m.effect))
                            .unwrap_or(false)
                })
                .collect();
            if usable.is_empty() {
                self.native_but_it_failed();
                return;
            }
            let mut slot = (self.rng.next(4) & 3) as usize;
            while !usable.contains(&slot) {
                slot = (self.rng.next(4) & 3) as usize;
            }
            let called = own[slot].0.clone();
            self.battler_mut(action.side, action.slot).last_printed_move = Some(called.clone());
            self.messages.push(format!("{actor_name} used {called}!"));
            let echoed = Action {
                side: action.side,
                slot: action.slot,
                move_name: called,
                target: action.target,
                target_side: action.target_side,
                is_switch: false,
                is_item: false,
                item: None,
            };
            self.execute_action_checked(dex, chart, &echoed, true, true);
            return;
        }

        // ASSIST (Cmd_assistattackselect, battle_script_commands.c:9091-9140):
        // collect every moveset the *party* holds — the acting battler's own
        // row excluded, eggs and empty slots excluded, each move through
        // IsInvalidForSleepTalkOrAssist and then the whole forbidden table —
        // and call one of them. The pick is the ROM's shift scale,
        // `validMoves[((Random() & 0xFF) * n) >> 8]`, not a modulo.
        if let MoveEffect::Assist = move_effect(mv) {
            let pool = self.assist_pool(action.side, action.slot);
            if pool.is_empty() {
                self.native_but_it_failed();
                return;
            }
            let n = pool.len() as u32;
            let idx = ((self.rng.next(0x100) * n) >> 8) as usize;
            let called = pool[idx.min(pool.len() - 1)].clone();
            self.battler_mut(action.side, action.slot).last_printed_move = Some(called.clone());
            self.messages.push(format!("{actor_name} used {called}!"));
            let echoed = Action {
                side: action.side,
                slot: action.slot,
                move_name: called,
                target: action.target,
                target_side: action.target_side,
                is_switch: false,
                is_item: false,
                item: None,
            };
            self.execute_action_checked(dex, chart, &echoed, true, true);
            return;
        }

        if move_effect(mv) == MoveEffect::BeatUp {
            self.plan_double_beat_up(dex, chart, action, mv);
            return;
        }

        // SUBSTITUTE (Cmd_setsubstitute, battle_script_commands.c:7442-7467):
        // a quarter of max HP buys a doll that soaks hits, status and stat
        // drops; it can't be raised when the user is at or below the cost.
        if let MoveEffect::Substitute = move_effect(mv) {
            let (hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.hp, b.mon.max_hp)
            };
            let cost = (max / 4).max(1);
            if hp <= cost || self.battler(action.side, action.slot).sub_hp > 0 {
                self.messages
                    .push("It failed to make a substitute!".into());
            } else {
                let b = self.battler_mut(action.side, action.slot);
                b.mon.hp = hp - cost;
                b.sub_hp = cost;
                b.bound = 0;
                b.bound_by=None;b.wrap_move=None;
                self.refresh_native_substitute(battler_index(action.side, action.slot));
                self.messages.push("It put in a substitute!".into());
            }
            return;
        }

        // BattleScript_EffectExplosion: Damp scans the whole field, then
        // setatkhptozero precedes the target loop. The dead user still runs
        // every target's hit script; its faint is announced after the sweep.
        if move_effect(mv) == MoveEffect::Explosion {
            for (side, slot) in [(Side::Player, 0), (Side::Enemy, 0), (Side::Player, 1), (Side::Enemy, 1)] {
                let holder = self.battler(side, slot);
                if abilities::blocks_explosion(holder.mon.ability.as_deref()) {
                    self.messages.push(format!("{}'s DAMP prevents {actor_name} from using {}!",
                        holder.mon.display_name(), action.move_name));
                    return;
                }
            }
            let sweep = self.sweep_targets(action.side, action.slot);
            self.battler_mut(action.side, action.slot).mon.hp = 0;
            for (side, slot) in sweep {
                self.plan_spread_hit(dex, chart, action, (side, slot), mv, u16::from(mv.power));
            }
            self.battler_mut(action.side, action.slot).faint_announced = true;
            self.messages.push(format!("{actor_name} fainted!"));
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
            let (a_gender, t_gender) = (
                self.battler(action.side, action.slot).mon.female,
                self.battler(foe_side, target).mon.female,
            );
            if abilities::oblivious(self.battler(foe_side,target).mon.ability.as_deref()) {
                let name=self.battler(foe_side,target).mon.display_name().to_string();
                self.messages.push(format!("{name}'s OBLIVIOUS\nprevents romance!"));return;
            }
            if a_gender.is_some() && t_gender.is_some() && a_gender != t_gender
                && !self.battler(foe_side,target).infatuated {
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
