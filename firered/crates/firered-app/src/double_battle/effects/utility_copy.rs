//! Double-battle lock-on, trapping, item/ability swap, copy/call, stockpile, and explosion effects.

use super::*;

impl DoubleBattle {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn try_execute_utility_or_copy(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &mut Action,
        mv: &firered_data::MoveData,
        actor_name: &str,
        rebound: bool,
        disobedient_move: bool,
        skipped_first_target: Option<(Side, usize)>,
        one_target: bool,
        resolved_target: Option<(Side, usize)>,
    ) -> bool {
        // LOCK_ON / MIND_READER (Cmd_setalwayshitflag): the next strike is
        // sure to land for the mark's two turns of clock (STATUS3_ALWAYS_HITS).
        if let MoveEffect::LockOn = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            if !self.normal_status_target_lands(action,mv,tgt_side,target) {return true;}
            let dname = self
                .battler(tgt_side, target)
                .mon
                .display_name()
                .to_string();
            let marked=self.battler_mut(tgt_side,target);
            marked.always_hit=2;marked.sure_hit_by=Some((action.side,action.slot));
            self.messages
                .push(format!("{actor_name} took aim at {dname}!"));
            return true;
        }

        // MEAN_LOOK / SPIDER_WEB / BLOCK (Cmd_setsemiinvulnerablebit's
        // sibling, EFFECT_MEAN_LOOK): the target can't leave — in a trainer
        // battle that shows up as "can't be switched out".
        if let MoveEffect::MeanLook = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            if self.battler(tgt_side,target).semi_move().is_some() {
                self.native_but_it_failed();return true;
            }
            // NO_ACC_CALC checks protection, never rolls ordinary accuracy.
            // Target escape-prevention and substitute guards follow it.
            if self.battler(tgt_side,target).protected && mv.protect_affected {
                let name=self.battler(tgt_side,target).mon.display_name().to_string();
                self.native_move_flag(1);self.messages.push(format!("{name}\nprotected itself!"));return true;
            }
            if self.battler(tgt_side,target).trapped || self.battler(tgt_side,target).sub_hp>0 {
                self.native_but_it_failed();return true;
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
            return true;
        }

        // CONVERSION (Cmd_tryconversiontypechange, battle_script_commands.c:7265):
        // randomly adopts one of the user's known move types that the user does
        // not already possess; fails if none are eligible.
        if let MoveEffect::Conversion = move_effect(mv) {
            let (me_moves, me_types) = {
                let b = self.battler(action.side, action.slot);
                (b.mon.moves.clone(), b.mon.type_ids.clone())
            };
            let has_eligible = me_moves
                .iter()
                .filter_map(|(mname, _)| dex.move_(mname).map(|m| m.type_id))
                .any(|tid| !me_types.contains(&tid));
            if !has_eligible {
                self.native_but_it_failed();
                return true;
            }
            let (type_id, name) = loop {
                let idx = self.rng.next(4) as usize;
                if let Some((mname, _)) = me_moves.get(idx) {
                    if let Some(tid) = dex.move_(mname).map(|m| m.type_id) {
                        if !me_types.contains(&tid) {
                            break (tid, mname.clone());
                        }
                    }
                }
            };
            let b = self.battler_mut(action.side, action.slot);
            b.mon.type_ids = vec![type_id];
            self.messages
                .push(format!("{actor_name}'s type changed to {name}'s type!"));
            return true;
        }

        // Mirror Move reads the user's incoming history, then the called
        // script pays the selected physical cell using its actual target.
        if let MoveEffect::MirrorMove = move_effect(mv) {
            self.start_mirror_move(dex,chart,action);
            return true;
        }

        // TRICK (Cmd_tryswapitems): the two battlers trade held items.
        if let MoveEffect::Trick = move_effect(mv) {
            let Some((tgt_side,target))=self.pick_target(action,mv) else {
                self.native_but_it_failed();return true;
            };
            if !self.normal_status_target_lands(action,mv,tgt_side,target) {return true;}
            // Even a tower/opponent failure occurs after accuracycheck.
            if !self.item_transfer_allowed(action) || (self.trainer_id.as_deref() != Some("SECRET_BASE") && self.item_knocked_off(tgt_side, target)) {
                self.native_but_it_failed();return true;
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
                    self.native_but_it_failed();return true;
                }
                firered_data::battle::TrickItemCheck::StickyHold => {
                    let mon=self.battler(foe_side,target).mon.display_name();
                    let prefix=if foe_side==Side::Enemy {"Foe "} else {""};
                    self.messages.push(format!("{prefix}{mon}'s STICKY HOLD\nmade {} ineffective!",self.move_label(&mv.name)));return true;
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
            return true;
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
                return true;
            }
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp -= (max / 2).max(1);
            b.stages.attack = 6;
            self.messages
                .push(format!("{actor_name} cut its own HP and maximized its ATTACK!"));
            return true;
        }

        // PAIN_SPLIT (Cmd_painsplitdmgcalc): both battlers end up at the
        // average of their HP.
        if let MoveEffect::PainSplit = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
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
            return true;
        }

        // STOCKPILE / SPIT_UP / SWALLOW (battle_script_commands.c:6560-6645).
        if let MoveEffect::Stockpile = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            if b.stockpile >= 3 {
                self.native_missed_failure();
            } else {
                b.stockpile += 1;
                let n = b.stockpile;
                self.messages
                    .push(format!("{actor_name} stockpiled {n}!"));
            }
            return true;
        }
        if let MoveEffect::Swallow = move_effect(mv) {
            let (count, hp, max) = {
                let b = self.battler(action.side, action.slot);
                (b.stockpile, b.mon.hp, b.mon.max_hp)
            };
            if count == 0 || hp == max {
                self.battler_mut(action.side, action.slot).stockpile = 0;
                self.messages.push("But it failed!".into());
                return true;
            }
            let heal = (max / (1 << (3 - count.min(3)))).max(1);
            let b = self.battler_mut(action.side, action.slot);
            b.stockpile = 0;
            b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
            self.messages
                .push(format!("{actor_name} regained health!"));
            return true;
        }

        if let MoveEffect::BatonPass = move_effect(mv) {
            self.execute_baton_pass(action, mv, dex);
            return true;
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
            return true;
        }

        // REFRESH (Cmd_cureifburnedparalysedorpoisoned): the user shakes off
        // poison, burn or paralysis — nothing else.
        if let MoveEffect::Refresh = move_effect(mv) {
            if self.live_action_callbacks {
                self.start_live_utility_move(action, action.side, action.slot, UtilityMoveKind::Refresh);
                return true;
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
            return true;
        }

        // TICKLE (EFFECT_TICKLE → MultiDrop): the target loses one ATTACK and
        // one DEFENSE stage, through the usual MIST / SUBSTITUTE gates.
        if let MoveEffect::MultiDrop { a, b } = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            self.lower_stage(foe_side, target, a, -1);
            self.lower_stage(foe_side, target, b, -1);
            return true;
        }

        // SKILL_SWAP (Cmd_tryswapabilities, battle_script_commands.c:
        // 8999-9017): the two abilities trade places, unless either side is
        // ability-less or holds WONDER_GUARD.
        if let MoveEffect::SkillSwap = move_effect(mv) {
            if self.live_action_callbacks && !rebound {
                if let Some((side,slot))=self.pick_target(action,mv) {self.start_live_utility_move(action,side,slot,UtilityMoveKind::SkillSwap);}
                else {self.native_but_it_failed();}
                return true;
            }
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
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
                return true;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).set_temporary_ability(theirs);
            self.battler_mut(foe_side, target).set_temporary_ability(mine);
            self.messages
                .push(format!("{actor_name} swapped abilities with {dname}!"));
            return true;
        }

        // RECYCLE (Cmd_tryrecycleitem, battle_script_commands.c:9366-9385):
        // the item this battler last ate comes back, if its hands are free.
        if let MoveEffect::Recycle = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            let Some(item) = b.last_consumed.take_if(|_| b.mon.held_item.is_none()) else {
                self.native_but_it_failed();
                return true;
            };
            b.knocked_item = None;
            b.mon.held_item = Some(item.clone());
            let name = self.studio_items.as_deref().unwrap_or(firered_data::ItemDb::shared()).display_name(&item);
            let actor = self.prefixed_battler_name(action.side, action.slot);
            self.messages.push(format!("{actor} found\none {name}!"));
            return true;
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
                return true;
            }
        }

        // MIMIC reads gLastMoves and caps PP at 5. SKETCH instead reads
        // gLastPrintedMoves, bars only STRUGGLE/SKETCH/empty, and writes the
        // copied move's full base PP permanently (Cmd_copymovepermanently).
        if let MoveEffect::Mimic = move_effect(mv) {
            let Some(target) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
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
                return true;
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
                return true;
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
            return true;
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
                return true;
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
                return true;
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
            return true;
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
                return true;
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
            return true;
        }

        if move_effect(mv) == MoveEffect::BeatUp {
            self.plan_double_beat_up(dex, chart, action, mv);
            return true;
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
            return true;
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
                    return true;
                }
            }
            let sweep = self.sweep_targets(action.side, action.slot);
            self.battler_mut(action.side, action.slot).mon.hp = 0;
            for (side, slot) in sweep {
                self.plan_spread_hit(dex, chart, action, (side, slot), mv, u16::from(mv.power));
            }
            self.battler_mut(action.side, action.slot).faint_announced = true;
            self.messages.push(format!("{actor_name} fainted!"));
            return true;
        }
        false
    }
}
