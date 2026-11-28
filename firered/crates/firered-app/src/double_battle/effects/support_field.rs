//! Double-battle support, field barriers, weather/healing, and destiny/grudge effects.

use super::*;

impl DoubleBattle {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn try_execute_support_or_field(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &mut Action,
        mv: &firered_data::MoveData,
        actor_name: &str,
        previous_move: Option<&str>,
        rebound: bool,
        disobedient_move: bool,
        skipped_first_target: Option<(Side, usize)>,
        one_target: bool,
        resolved_target: Option<(Side, usize)>,
    ) -> bool {
        // FOLLOW_ME: the user becomes its side's lure for the rest of the
        // turn (Cmd_setforcedtarget, battle_script_commands.c:8702-8706);
        // the lure is dropped at the turn's end (TurnValuesCleanUp,
        // battle_main.c:3653-3654) and holds only against the other side.
        if mv.effect == "EFFECT_FOLLOW_ME" {
            self.queue_move_animation(action, action.side, action.slot, mv);
            self.followme[side_index(action.side)] = Some(action.slot);
            self.messages
                .push(format!("{actor_name} became the center of attention!"));
            return true;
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
            return true;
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
            return true;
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
            return true;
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
            return true;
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
            return true;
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
            return true;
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
            return true;
        }

        // The phasing owner preserves the script's ability/root, accuracy,
        // party-count, level and original-party-slot selection order.
        if let MoveEffect::Roar = move_effect(mv) {
            self.execute_roar(action, mv, dex);
            return true;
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
            return true;
        }

        // LEECH_SEED (Cmd_setseeded, battle_script_commands.c:6436-6455):
        // planting on an adjacent battler — the ally included, since the
        // move is MOVE_TARGET_SELECTED — fails on Grass types and on an
        // already-seeded target; the drain is 1/8 max HP per turn end into
        // the seeder's own HP (ENDTURN_LEECH_SEED, battle_util.c:789-804).
        if let MoveEffect::LeechSeed = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            let foe_side = tgt_side;
            let target_mon=self.battler(foe_side,target);
            if target_mon.sub_hp>0 {
                // attackcanceler's protected MISS flag survives the script's
                // substitute jump and wins in Cmd_resultmessage.
                if target_mon.protected && mv.protect_affected {
                    let name=target_mon.mon.display_name().to_string();self.native_move_flag(1);self.messages.push(format!("{name}\nprotected itself!"));
                } else {self.native_but_it_failed();}
                return true;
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
                return true;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            if grass {
                self.native_move_flag(1);
                self.messages
                    .push(format!("It doesn't affect\n{dname}…"));
                return true;
            }
            let d = self.battler_mut(foe_side, target);
            d.seeded = true;
            d.seeded_by = Some((action.side, action.slot));
            self.messages
                .push(format!("{dname} was seeded!"));
            return true;
        }

        // YAWN (Cmd_setyawn, battle_script_commands.c:8959-8971): a two-turn
        // fuse on the target (MOVE_TARGET_SELECTED, so exactly one foe in a
        // double battle); it fails on a battler that is already drowsy or
        // already statused, and the sleep itself is rolled at the turn end
        // (ENDTURN_YAWN, battle_util.c:1032-1047).
        if let MoveEffect::Yawn = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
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
            return true;
        }

        if let MoveEffect::FutureSight=move_effect(mv) {
            let Some((side,slot))=self.pick_target(action,mv) else {self.native_but_it_failed();return true;};
            let index=battler_index(side,slot);
            if self.future_shots[index].is_some(){self.native_but_it_failed();return true;}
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
            return true;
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
            return true;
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
                return true;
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
            return true;
        }

        // PSYCH_UP (Cmd_copyfoestats, BattleScript_EffectPsychUp
        // battle_scripts_1.s:1786-1795): the user overwrites its own stat
        // stages with the target's — a double battle reads it as any other
        // MOVE_TARGET_SELECTED move, so it can steal from either foe.
        if let MoveEffect::PsychUp = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            let foe_side = tgt_side;
            let stages = self.battler(foe_side, target).stages.clone();
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).stages = stages;
            self.messages
                .push(format!("{actor_name} copied {dname}'s stat changes!"));
            return true;
        }

        // FLATTER (BattleScript_EffectFlatter, battle_scripts_1.s:2147-2165):
        // the target's SP. ATK goes up one stage and it gets confused; a
        // SUBSTITUTE turns the move away and an already-confused target with
        // a maxed stat fails.
        if let MoveEffect::Swagger = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            if self.has_sub(foe_side, target) {
                self.messages
                    .push(format!("It doesn't affect {dname}..."));
                return true;
            }
            {
                let a = self.battler(action.side, action.slot);
                let d = self.battler(foe_side, target);
                let acc = accuracy_eff(mv.accuracy, a.stages.accuracy, d.stages.evasion);
                if !self.sure_hit(action,foe_side,target) && (self.battler(foe_side,target).semi_move().is_some() || !move_hits(acc, self.rng.next(100))) {
                    self.messages
                        .push(format!("{actor_name}'s attack missed!"));
                    self.native_move_flag(1);return true;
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
                return true;
            }
            self.apply_stage(foe_side, target, kind, stages);
            if self.safeguard[side_index(foe_side)] > 0 {
                self.messages
                    .push(format!("{dname} is protected by SAFEGUARD!"));
            } else if self.battler(foe_side, target).mon.ability.as_deref() == Some("OWN_TEMPO") {
                self.messages
                    .push(format!("{dname}'s OWN TEMPO prevents confusion!"));
            } else if self.battler(foe_side, target).confusion == 0 {
                let turns = (2 + self.rng.next(4)) as u8;
                let d = self.battler_mut(foe_side, target);
                d.confusion = turns;
                self.messages
                    .push(format!("{dname} became confused!"));
            }
            return true;
        }

        // MEMENTO (BattleScript_EffectMemento, battle_scripts_1.s:2199-2220):
        // the user faints and the target loses two ATTACK and two SP. ATK
        // stages; a SUBSTITUTE blocks the drop.
        if let MoveEffect::Memento = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            if self.has_sub(foe_side, target) {
                self.native_but_it_failed();
                return true;
            }
            self.lower_stage(foe_side, target, StatKind::Attack, -2);
            self.lower_stage(foe_side, target, StatKind::SpAtk, -2);
            let b = self.battler_mut(action.side, action.slot);
            b.mon.hp = 0;
            b.faint_announced = true;
            self.messages
                .push(format!("{actor_name} fainted!"));
            return true;
        }

        // FORESIGHT / ODOR_SLEUTH (Cmd_setforesight,
        // battle_script_commands.c:8127-8130): the target is identified — its
        // evasion stops counting (the Normal/Fighting-vs-Ghost half of the
        // effect needs a chart override and is still open).
        if let MoveEffect::Foresight = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            self.battler_mut(tgt_side, target).foresight = true;
            let dname = self
                .battler(tgt_side, target)
                .mon
                .display_name()
                .to_string();
            self.messages
                .push(format!("{actor_name} identified {dname}!"));
            return true;
        }

        // ROLE_PLAY (Cmd_trycopyability, BattleScript_EffectRolePlay
        // battle_scripts_1.s:2341-2351): the user's ability becomes the
        // target's, unless that ability is one of the uncopyable ones.
        if let MoveEffect::RolePlay = move_effect(mv) {
            if self.live_action_callbacks && !rebound {
                if let Some((side,slot))=self.pick_target(action,mv) {self.start_live_utility_move(action,side,slot,UtilityMoveKind::RolePlay);}
                else {self.native_but_it_failed();}
                return true;
            }
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
            };
            let ability = self.battler(foe_side, target).mon.ability.clone();
            let copyable = matches!(
                ability.as_deref(),
                Some("NONE") | Some("WONDER_GUARD") | None
            ) == false;
            if !copyable {
                self.native_but_it_failed();
                return true;
            }
            let dname = self.battler(foe_side, target).mon.display_name().to_string();
            self.battler_mut(action.side, action.slot).set_temporary_ability(ability);
            self.messages
                .push(format!("{actor_name} copied {dname}'s ability!"));
            return true;
        }

        // SPITE (Cmd_tryspiteppreduce, battle_script_commands.c:7943-7982):
        // the slot holding gLastMoves[target] loses `Random() % 4 + 2` PP
        // (2-5, capped at what it holds); a last move with PP <= 1 — or one
        // not on the moveset — refuses the move.
        if let MoveEffect::Spite = move_effect(mv) {
            let Some((tgt_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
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
            return true;
        }

        // TELEPORT (BattleScript_EffectTeleport, battle_scripts_1.s:1921-1930):
        // the trainer-battle branch is "But it failed!" — and the doubles
        // engine only ever runs trainer battles.
        if let MoveEffect::Teleport = move_effect(mv) {
            self.native_but_it_failed();
            return true;
        }

        // NIGHTMARE (BattleScript_EffectNightmare): only a sleeping victim
        // can be haunted, and it then loses a quarter of its max HP at each
        // turn end (ENDTURN_NIGHTMARES, battle_util.c). Doubles plays it as
        // any other single-target status move.
        if let MoveEffect::Nightmare = move_effect(mv) {
            let Some((foe_side, target)) = self.pick_target(action, mv) else {
                self.native_but_it_failed();
                return true;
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
            return true;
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
                    return true;
                };
                let foe_side = tgt_side;
                if self.battler(foe_side, target).cursed {
                    self.native_but_it_failed();
                    return true;
                }
                let dname = self.battler(foe_side, target).mon.display_name().to_string();
                self.battler_mut(foe_side, target).cursed = true;
                let b = self.battler_mut(action.side, action.slot);
                let cost = (b.mon.max_hp / 2).max(1);
                b.mon.hp = b.mon.hp.saturating_sub(cost);
                self.messages.push(format!("{actor_name} cut its own HP and laid a curse on {dname}!"));
                return true;
            }
            let all_capped = {
                let b = self.battler(action.side, action.slot);
                b.stages.speed <= -6 && b.stages.attack >= 6 && b.stages.defense >= 6
            };
            if all_capped {
                self.native_but_it_failed();
                return true;
            }
            self.lower_stage(action.side, action.slot, StatKind::Speed, -1);
            self.apply_stage(action.side, action.slot, StatKind::Attack, 1);
            self.apply_stage(action.side, action.slot, StatKind::Defense, 1);
            return true;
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
            return true;
        }

        // DESTINY_BOND (BattleScript_EffectDestinyBond): the user and the
        // battler that takes it down leave together
        // (battle_script_commands.c:2879-2889).
        if let MoveEffect::DestinyBond = move_effect(mv) {
            let b = self.battler_mut(action.side, action.slot);
            b.destiny_bond = true;
            self.messages
                .push(format!("{actor_name} is hoping to take its attacker down with it!"));
            return true;
        }
        false
    }
}
