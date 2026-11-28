//! Single-battle healing, weather, semi-invulnerable, and two-turn charge moves.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn try_dispatch_charge_or_heal(
    b: &mut Battle,
    pokedex: &Pokedex,
    chart: &TypeChart,
    steps: &mut Vec<Step>,
    attacker_is_player: bool,
    mv_name: &String,
    mv: &firered_data::MoveData,
    rebound: bool,
    followup: bool,
    context: &mut native_action::ActionContext,
    semi_release: &mut bool,
    charge_release: &mut bool,
) -> bool {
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
            return true;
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
            steps.push(Step::ArmSingleMoveHeal(Box::new(prepared)));return true;
        }
        let healed = frac.min(max_hp.saturating_sub(hp));
        if attacker_is_player {
            b.player.hp = hp + healed;
        } else {
            b.enemy.hp = hp + healed;
        }
        emit_attack_step(context, steps, Step::Attack {
            attacker_is_player,
            move_name: mv_name.clone(),
            damage: 0,
            eff_x10: 10,
            missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("It regained health!".into()));
        return true;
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
            return true;
        }
        let h = (max_hp / 2).max(1);
        if b.live_strike_execution {
            context.target=usize::from(!attacker_is_player);
            let prepared=move_heal::MoveHeal::new(b,context,h,None,0);
            steps.push(Step::ArmSingleMoveHeal(Box::new(prepared)));return true;
        }
        if attacker_is_player {
            b.player.hp = (b.player.hp + h).min(b.player.max_hp);
        } else {
            b.enemy.hp = (b.enemy.hp + h).min(b.enemy.max_hp);
        }
        emit_attack_step(context, steps, Step::Attack {
            attacker_is_player,
            move_name: mv_name.clone(),
            damage: 0,
            eff_x10: 10,
            missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("Regained health!".into()));
        return true;
    }
    *semi_release = matches!(move_effect(&mv), MoveEffect::SemiInvul)
        && if attacker_is_player { invuln_active_for(b) }
           else { b.enemy_chargeup.as_deref() == Some(mv_name.as_str()) };
    if matches!(move_effect(&mv), MoveEffect::SemiInvul) {
        if *semi_release {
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
            emit_attack_step(context, steps, Step::Attack { attacker_is_player,
                move_name: mv_name.clone(), damage: 0, eff_x10: 10,
                missed: false, dyn_power: None });
            steps.push(Step::ShowText("It vanished into the distance!".into()));
            return true;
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
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        if b.weather == w {
            b.native_single_move_flag(1); steps.push(Step::ShowText("But it failed!".into()));
            return true;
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
        return true;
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
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
    }
    // SPLASH: literally nothing happens.
    if matches!(move_effect(&mv), MoveEffect::Splash) {
        // BattleScript_EffectSplash still executes attackstring and
        // ppreduce before its no-effect message. This early return
        // never reaches the generic PP block below.
        if !rebound && !followup {
            context.pp(b,&mv,false);

        }
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        steps.push(Step::ShowText("But nothing happened!".into()));
        return true;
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
            return true;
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
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
                emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
    }
    // WISH: two turns later the side's mon heals half its max HP.
    if matches!(move_effect(&mv), MoveEffect::Wish) {
        if !followup{context.pp(b,&mv,false);}
        let caster=b.original_wish_caster_name(attacker_is_player);
        let t = if attacker_is_player { &mut b.player_wish } else { &mut b.enemy_wish };
        if *t == 0 {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
    }
    // SKILL_SWAP: swap the abilities (fails on WONDER_GUARD or when both are NONE).
    if matches!(move_effect(&mv), MoveEffect::SkillSwap) {
        let p_ab = b.player.ability.as_deref().filter(|a| *a != "NONE");
        let e_ab = b.enemy.ability.as_deref().filter(|a| *a != "NONE");
        let blocked = p_ab == Some("WONDER_GUARD")
            || e_ab == Some("WONDER_GUARD")
            || (p_ab.is_none() && e_ab.is_none());
        if !blocked {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
    }
    // ROLE_PLAY: copy the target's ability (fails on NONE / WONDER_GUARD).
    if matches!(move_effect(&mv), MoveEffect::RolePlay) {
        let target_ability = if attacker_is_player {
            b.enemy.ability.clone()
        } else {
            b.player.ability.clone()
        };
        let target_ok = target_ability
            .as_deref()
            .is_some_and(|a| a != "NONE" && a != "WONDER_GUARD");
        if target_ok {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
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
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
    }
    // Two-turn charge family: charge on the first use (with the
    // SkullBash def boost), release on the second.
    *charge_release = matches!(move_effect(&mv), MoveEffect::ChargeUp | MoveEffect::SolarBeam)
        && if attacker_is_player { b.player_chargeup.as_deref() } else { b.enemy_chargeup.as_deref() }
            == Some(mv_name.as_str());
    if matches!(move_effect(&mv), MoveEffect::ChargeUp)
        || matches!(move_effect(&mv), MoveEffect::SolarBeam) && (b.eff_weather() != 2 || *charge_release)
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
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
            return true;
        }
    }
    // CONVERSION (Cmd_tryconversiontypechange, battle_script_commands.c:7265):
    // randomly adopts one of the user's known move types that the user does not
    // already possess; fails if none are eligible.
    if matches!(move_effect(&mv), MoveEffect::Conversion) {
        let (me_moves, me_types) = if attacker_is_player {
            (b.player.moves.clone(), b.player.type_ids.clone())
        } else {
            (b.enemy.moves.clone(), b.enemy.type_ids.clone())
        };
        let has_eligible = me_moves
            .iter()
            .filter_map(|(mname, _)| pokedex.move_(mname).map(|m| m.type_id))
            .any(|tid| !me_types.contains(&tid));
        if has_eligible {
            let chosen = loop {
                let idx = b.rng.next(4) as usize;
                if let Some((mname, _)) = me_moves.get(idx) {
                    if let Some(tid) = pokedex.move_(mname).map(|m| m.type_id) {
                        if !me_types.contains(&tid) {
                            break tid;
                        }
                    }
                }
            };
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            let me = if attacker_is_player { &mut b.player } else { &mut b.enemy };
            me.type_ids = vec![chosen];
            let tname = pokedex.type_name(chosen).unwrap_or("NORMAL").trim_start_matches("TYPE_");
            steps.push(Step::ShowText(format!("It transformed into the {tname} type!")));
        } else {
            // `BattleScript_EffectConversion` (:662
            // `tryconversiontypechange BattleScript_ButItFailed` < :663).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    if matches!(move_effect(&mv),MoveEffect::MirrorMove) {
        if b.live_strike_execution {
            steps.push(Step::ArmSinglePresent(Box::new(present::Present::mirror_move(b, context.clone()))));
            return true;
        }
        steps.extend(context.attack_string(b));
        if let Some(name)=b.single_history.mirror.choose(usize::from(!attacker_is_player), &mut b.rng) {
            context.set_called(b,pokedex,name,None,false);context.activate_called();
        } else {context.pp(b,&mv,true);b.native_single_move_flag(0x20); steps.push(Step::ShowText("The MIRROR MOVE failed!".into()));}
        return true;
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
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
    }
    // IMPRISON: the user's known moves are barred to the foe.
    if matches!(move_effect(&mv), MoveEffect::Imprison) {
        if !followup { context.pp(b, &mv, false); }
        let armed = if attacker_is_player { b.player_imprison } else { b.enemy_imprison };
        if !armed {
            // Cmd_tryimprison bills opposing Pressure before comparing the moves.
            b.lose_named_move_pp_to_pressure(!attacker_is_player, attacker_is_player, "IMPRISON");
        }
        if !armed && b.player.shares_move_with(&b.enemy) {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            if attacker_is_player { b.player_imprison = true; } else { b.enemy_imprison = true; }
            let actor = if attacker_is_player { b.player.display_name().to_string() } else { b.foe_name() };
            steps.push(Step::ShowText(format!("{actor} sealed the\nopponent's move(s)!")));
        } else {
            // `BattleScript_EffectImprison` (:2508
            // `tryimprison BattleScript_ButItFailed` < :2509).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // SNATCH: arm the steal for this turn.
    if matches!(move_effect(&mv), MoveEffect::Snatch) {
        // trysetsnatch sets ppNotAffectedByPressure before either exit;
        // both scripts then run attackstring/ppreduce exactly once.
        context.pp(b,&mv,true);
        let last_battler=attacker_is_player!=b.last_player_first;
        let c = if attacker_is_player { &mut b.player_snatch } else { &mut b.enemy_snatch };
        if !*c && !last_battler {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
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
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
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
            emit_attack_step(context, steps, Step::Attack {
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
        return true;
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
            return true;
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
            steps.push(Step::ShowTextPage(format!("{name} evaded"),"the attack!".into()));return true;
        }
        if target.type_ids.contains(&grass_id(pokedex)) {
            b.native_single_move_flag(1);
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowTextPage("It doesn't affect".into(),format!("{name}…")));return true;
        }
        *seeded=true;
        emit_attack_step(context, steps, Step::Attack {attacker_is_player,move_name:mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
        steps.push(Step::SeedPlant {is_player_target:!attacker_is_player});return true;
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
            steps.push(Step::ShowTextPage(target_name,"protected itself!".into()));return true;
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
            steps.push(Step::ShowTextPage(format!("{actor}'s"),"attack missed!".into()));return true;
        }
        // Cmd_tryinfatuating reads the original party species and personality, even after Transform.
        let compatible = b.healthbox_mon(attacker_is_player).is_opposite_gender(b.healthbox_mon(!attacker_is_player));
        let (target,love)=if attacker_is_player {(&b.enemy,&mut b.enemy_love)} else {(&b.player,&mut b.player_love)};
        if abilities::oblivious(target.ability.as_deref()) {
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowTextPage(format!("{target_name}'s OBLIVIOUS"),"prevents romance!".into()));return true;
        }
        if *love>0 || !compatible {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return true;
        }
        *love=1;
        emit_attack_step(context, steps, Step::Attack {attacker_is_player,move_name:mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
        steps.push(Step::ShowTextPage(target_name,"fell in love!".into()));return true;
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
            return true;
        }
        if attacker_is_player {b.enemy_locked=true;} else {b.player_locked=true;}
        emit_attack_step(context, steps, Step::Attack {attacker_is_player,move_name:mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
        let name=if attacker_is_player {b.foe_name()} else {b.player.display_name().to_string()};
        steps.push(Step::ShowTextPage(format!("{name} can't"),"escape now!".into()));
        return true;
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
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return true;
        }
        let protected=context.protected;
        if protected && mv.protect_affected {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(1);
            let name=if attacker_is_player {b.foe_name()} else {b.player.display_name().to_string()};
            steps.push(Step::ShowTextPage(name,"protected itself!".into()));return true;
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
            steps.push(Step::ShowTextPage(format!("{name}'s"),"attack missed!".into()));return true;
        }
        steps.extend(context.attack_string(b));
        if b.live_strike_execution {
            steps.push(Step::SingleTryTrick {player: attacker_is_player, move_name: mv_name.clone()});
        } else {
            b.single_try_trick(attacker_is_player, mv_name.clone(), steps);
        }
        return true;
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
    // RAGE (`BattleScript_EffectRage`, battle_scripts_1.s:1118-1129): normal
    // 20-power strike; sets STATUS2_RAGE on hit and clears it on miss.
    // REFRESH: cure own poison/burn/paralysis (fails when clean).
    if matches!(move_effect(&mv), MoveEffect::Refresh) {
        if !followup { context.pp(b, &mv, false); }
        let status = if attacker_is_player { b.player_status } else { b.enemy_status };
        if status.curable_by_refresh() {
            if b.live_strike_execution {
                steps.push(Step::ArmSingleMoveHeal(Box::new(move_heal::MoveHeal::refresh(b, context))));
                return true;
            }
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
                dyn_power: None,
            });
            if attacker_is_player {
                b.player_status = StatusCondition::None;
                b.player_toxic_turns = 0;
            } else {
                b.enemy_status = StatusCondition::None;
                b.enemy_toxic_turns = 0;
            }
            let name = if attacker_is_player { b.player.display_name().to_owned() } else { b.foe_name() };
            steps.push(Step::ShowText(format!("{name}'s status\nreturned to normal!")));
        } else {
            // `BattleScript_EffectRefresh` (:2519
            // `cureifburnedparalysedorpoisoned BattleScript_ButItFailed`
            // < :2520).
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        }
        return true;
    }
    // INGRAIN: recover 1/16 max at each turn end (fail when rooted).
    if matches!(move_effect(&mv), MoveEffect::Ingrain) {
        if !followup{context.pp(b,&mv,false);}
        let root = if attacker_is_player { &mut b.player_ingrain } else { &mut b.enemy_ingrain };
        if !*root {
            emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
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
        return true;
    }
    if matches!(move_effect(&mv),MoveEffect::SleepTalk) {
        let asleep=matches!(if attacker_is_player{b.player_status}else{b.enemy_status},StatusCondition::Sleep(_));
        if asleep {steps.push(Step::ShowText(format!("{} is fast asleep!",if attacker_is_player{b.player.display_name().to_string()}else{b.foe_name()})));}
        steps.extend(context.attack_string(b));
        context.pp(b,&mv,false);
        if !asleep {b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return true;}
        context.marker|=native_pp::NO_PP;
        if !native_action::choose_sleep_talk(b,pokedex,context) {
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));return true;
        }
        steps.push(Step::Attack{attacker_is_player,move_name: mv_name.clone(),damage:0,eff_x10:10,missed:false,dyn_power:None});
        return true;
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
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(), damage: 0, eff_x10: 10, missed: false,
            dyn_power: None,
        });
        // STRINGID_PKMNCHARGINGPOWER = "{X} began charging power!"
        steps.push(Step::ShowText(format!("{name} began charging power!")));
        return true;
    }
    false
}
