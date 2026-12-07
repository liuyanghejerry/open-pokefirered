//! End turn for double battles.

use super::*;

mod flow;
pub(super) use flow::Runtime;

impl DoubleBattle {

    /// Run the same ordered residual owner in live and synchronous callers.
    pub(super) fn residual(&mut self, dex: &Pokedex) -> bool {
        assert!(self.end_turn.is_none());
        for side in [Side::Player, Side::Enemy] {
            for slot in 0..2 {
                let b = self.battler(side, slot);
                if matches!(b.status, StatusCondition::Sleep(_))
                    && (b.charging || b.bide_phase > 0 || b.rampage_left > 0 || b.uproar > 0 || b.rollout_count > 0) {
                    self.cancel_multi_turn(side, slot);
                }
            }
        }
        self.end_turn = Some(flow::Runtime::new(self.endturn_order()));
        self.resume_residual(dex)
    }

    #[inline(never)]
    pub(super) fn ent_future_attacks(&mut self) {
        for index in 0..4 {
            let Some(mut shot)=self.future_shots[index].take() else{continue;};
            shot.turns=shot.turns.saturating_sub(1);
            if shot.turns>0 {self.future_shots[index]=Some(shot);continue;}
            let (side,slot)=battler_at(index);
            if !self.battler(side,slot).alive(){continue;}
            self.native_global_target = index as u8;
            self.native_action_item_actor(battler_index(shot.attacker.0, shot.attacker.1));
            self.script_registers.special[index].first_damage = u16::MAX;
            self.native_passive_hp_packet(i32::from(shot.damage));
            let name=self.battler(side,slot).mon.display_name().to_string();
            self.messages.push(format!("{name} took the {} attack!",self.move_label(&shot.move_data.name)));
            let locked = self.battler(side, slot).always_hit > 0
                && self.battler(side, slot).sure_hit_by == Some(shot.attacker);
            let hit = if locked {
                true
            } else if self.battler(side, slot).semi_move().is_some() {
                false
            } else {
                let a = self.battler(shot.attacker.0, shot.attacker.1);
                let d = self.battler(side, slot);
                let evasion = if d.foresight { 0 } else { d.stages.evasion };
                let mut calc = accuracy_eff(shot.move_data.accuracy, a.stages.accuracy, evasion);
                if a.mon.ability.as_deref() == Some("COMPOUND_EYES") {
                    calc = calc * 130 / 100;
                }
                if d.mon.ability.as_deref() == Some("SAND_VEIL") && self.eff_weather() == 3 {
                    calc = calc * 80 / 100;
                }
                if a.mon.ability.as_deref() == Some("HUSTLE") && is_physical_type(&shot.move_data) {
                    calc = calc * 80 / 100;
                }
                let param = match d.mon.held_behavior() {
                    Some("BRIGHT_POWDER") => 10,
                    Some("LAX_INCENSE") => 5,
                    _ => 0,
                };
                calc = calc * (100 - param) / 100;
                self.rng.next(100) + 1 <= calc
            };
            if !hit {
                self.messages.push("But it failed!".into());
                continue;
            }
            let mut damage=firered_data::damage_spread(u32::from(shot.damage),self.rng.next(16) as u8).min(u32::from(u16::MAX)) as u16;
            let band_chance = u32::from(self.battler(side, slot).mon.held_enigma_param().unwrap_or(10));
            let band_saved = self.battler(side, slot).mon.held_behavior() == Some("FOCUS_BAND")
                && self.rng.next(100) < band_chance;
            let endured = self.battler(side, slot).endured;
            let mut survival = 0u8;
            if self.battler(side, slot).sub_hp == 0
                && (endured || band_saved)
                && self.battler(side, slot).mon.hp <= damage
            {
                damage = self.battler(side, slot).mon.hp.saturating_sub(1);
                survival = if endured { 1 } else { 2 };
            }
            let checkpoint=self.animation_checkpoint();
            let animation_source=self.studio_moves.get(&shot.move_data.name).map(|(_,source)|source.as_str()).unwrap_or(&shot.move_data.name);
            let label=crate::battle::future_attack_label(animation_source);
            if let Some(mut anim)=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),label,shot.attacker.0==Side::Player,side==Side::Player,0) {
                let species=std::array::from_fn(|i|{let(s,t)=battler_at(i);self.battler(s,t).mon.species.clone()});
                if anim.configure_doubles(battler_index(shot.attacker.0,shot.attacker.1),index,species).is_ok(){anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());self.animation_queue.push_back(DoubleMoveAnimation{page:checkpoint.page,anim,positions:[battler_index(shot.attacker.0,shot.attacker.1),index],actors:checkpoint.actors.clone()});}
            }
            if self.battler(side, slot).sub_hp > 0 {
                let broke = {
                    let d = self.battler_mut(side, slot);
                    d.sub_hp = d.sub_hp.saturating_sub(damage);
                    d.sub_hp == 0
                };
                self.messages.push(format!("{name}'s SUBSTITUTE took the attack!"));
                if broke {
                    let fade_checkpoint = self.animation_checkpoint();
                    if let Some(mut anim) = crate::move_anim::MoveAnim::from_label(
                        firered_data::move_anims::MoveAnimsDb::shared(),
                        "General_SubstituteFade",
                        side == Side::Player,
                        side == Side::Player,
                        0,
                    ) {
                        let species = std::array::from_fn(|i| {
                            let (s, t) = battler_at(i);
                            self.battler(s, t).mon.species.clone()
                        });
                        if anim.configure_doubles(index, index, species).is_ok() {
                            anim.preview_icons = self.studio_icons.clone();
                            anim.bind_picture_forms(self.animation_forms());
                            let mut pictures = std::array::from_fn(|i| {
                                let (s, t) = battler_at(i);
                                self.battler(s, t).sub_hp > 0
                            });
                            pictures[index] = true;
                            anim.bind_substitute_pictures(pictures);
                            self.animation_queue.push_back(DoubleMoveAnimation {
                                page: fade_checkpoint.page,
                                anim,
                                positions: [index, index],
                                actors: fade_checkpoint.actors,
                            });
                        }
                    }
                    self.messages.push(format!("{name}'s SUBSTITUTE faded!"));
                }
                continue;
            }
            self.battler_mut(side, slot).mon.hp = self.battler(side, slot).mon.hp.saturating_sub(damage);
            let defender = if side == Side::Enemy { format!("Foe {name}") } else { name.clone() };
            if survival == 1 {
                self.messages.push(format!("{defender} ENDURED\nthe hit!"));
            } else if survival == 2 {
                let band_checkpoint = self.animation_checkpoint();
                if let Some(mut anim) = crate::move_anim::MoveAnim::from_label(
                    firered_data::move_anims::MoveAnimsDb::shared(),
                    "General_FocusBand",
                    side == Side::Player,
                    side == Side::Player,
                    0,
                ) {
                    let species = std::array::from_fn(|i| {
                        let (s, t) = battler_at(i);
                        self.battler(s, t).mon.species.clone()
                    });
                    if anim.configure_doubles(index, index, species).is_ok() {
                        anim.preview_icons = self.studio_icons.clone();
                        anim.bind_picture_forms(self.animation_forms());
                        self.animation_queue.push_back(DoubleMoveAnimation {
                            page: band_checkpoint.page,
                            anim,
                            positions: [index, index],
                            actors: band_checkpoint.actors,
                        });
                    }
                }
                let item_label = self.battler(side, slot).mon.held_item.as_deref()
                    .map(|it| firered_data::ItemDb::shared().display_name(it))
                    .unwrap_or_else(|| "FOCUS BAND".into());
                self.messages.push(format!("{defender} hung on\nusing its {item_label}!"));
            }
            if damage>0 {
                self.studio_held_hit(side,slot);
                self.authored_hit_effects(side,slot,AbilityTrigger::DamageTaken,&shot.move_data,is_physical_type(&shot.move_data));
                self.authored_hit_effects(shot.attacker.0,shot.attacker.1,AbilityTrigger::DamageDealt,&shot.move_data,is_physical_type(&shot.move_data));
            }
        }
    }

    /// The strike order the ROM rebuilds as ENDTURN_ORDER (battle_util.c:
    /// 485-509: battler indices seeded in index order, then a fresh
    /// `GetWhoStrikesFirst` selection sort — the turn's chosen-move
    /// priorities, the battlers' *current* effective speeds, and a new coin
    /// whenever a pair ties on both). The strike order itself is not reused,
    /// so a same-speed pair can run its residuals the other way round.
    pub(super) fn endturn_order(&mut self) -> Vec<(Side, usize)> {
        // Native sorts every battler id, including fainted/absent slots;
        // the weather and battler-effect handlers skip their effects later.
        let mut order: Vec<usize> = (0..4).collect();
        for i in 0..order.len().saturating_sub(1) {
            for j in (i + 1)..order.len() {
                if self.rival_strikes_first(order[i], order[j]) {
                    order.swap(i, j);
                }
            }
        }
        order.iter().map(|&i| battler_at(i)).collect()
    }

    /// `GetWhoStrikesFirst(a, b, FALSE) != 0` (battle_main.c:3400-3522): does
    /// `b` strike before `a`? Priorities first, then effective speed, then a
    /// fresh coin when the two tie — the same comparison the turn's own sort
    /// uses, with the same shared turn value and fresh tie draws.
    pub(super) fn rival_strikes_first(&mut self, a: usize, b: usize) -> bool {
        let (pa, pb) = (self.turn_priority[a], self.turn_priority[b]);
        if pa != pb {
            return pb > pa;
        }
        let (sa, sb) = {
            let (a_side, a_slot) = battler_at(a);
            let (b_side, b_slot) = battler_at(b);
            (self.turn_order_speed(a_side, a_slot), self.turn_order_speed(b_side, b_slot))
        };
        if sa == sb {
            // `Random() & 1` hands the tie to the second argument.
            self.rng.next(2) == 1
        } else {
            sb > sa
        }
    }

    /// The side-condition timers: the ROM's field-pass REFLECT / LIGHT_SCREEN
    /// / MIST / SAFEGUARD (`gSideTimers`, battle_util.c:505-590), each of
    /// which covers the whole side in a double battle.
    #[inline(never)]
    pub(super) fn ent_side_timers(&mut self) {
        for side in 0..2 {
            // STRINGID_PKMNSXWOREOFF = "{B_ATK_PREFIX1}'s {B_BUFF1} wore off!"
            // (src/battle_message.c:158) — the side, not the whole team; the
            // port used to say "Your team".
            let whose = if side == 0 { "Your" } else { "The foe's" };
            if self.reflect[side] > 0 {
                self.reflect[side] -= 1;
                if self.reflect[side] == 0 {
                    self.messages.push(format!("{whose} REFLECT wore off!"));
                }
            }
            if self.light_screen[side] > 0 {
                self.light_screen[side] -= 1;
                if self.light_screen[side] == 0 {
                    self.messages.push(format!("{whose} LIGHT SCREEN wore off!"));
                }
            }
            if self.mist[side] > 0 {
                self.mist[side] -= 1;
                if self.mist[side] == 0 {
                    self.messages.push(format!("{whose} MIST wore off!"));
                }
            }
            if self.safeguard[side] > 0 {
                self.safeguard[side] -= 1;
                if self.safeguard[side] == 0 {
                    // BattleScript_SafeguardEnds → STRINGID_PKMNSAFEGUARDEXPIRED
                    // = "{B_ATK_PREFIX3}'s party is no longer protected by
                    // SAFEGUARD!" (src/battle_message.c:132).
                    self.messages.push(format!(
                        "{whose} party is no longer protected by SAFEGUARD!"
                    ));
                }
            }
        }
    }

    /// ENDTURN_WISH (battle_util.c:603-621).
    #[inline(never)]
    pub(super) fn ent_wish(&mut self) {
        for side in 0..2 {
            let Some((turns, slot)) = self.wish[side] else {
                continue;
            };
            if turns > 1 {
                self.wish[side] = Some((turns - 1, slot));
                continue;
            }
            self.wish[side] = None;
            let side_enum = if side == 0 { Side::Player } else { Side::Enemy };
            let b = self.battler(side_enum, slot);
            if !b.alive() || b.mon.hp == b.mon.max_hp {
                continue;
            }
            let name = b.mon.display_name().to_string();
            let heal = (b.mon.max_hp / 2).max(1);
            let b = self.battler_mut(side_enum, slot);
            b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
            self.messages.push(format!("{name}'s WISH came true!"));
        }
    }

    /// ENDTURN_RAIN / SANDSTORM / SUN / HAIL (battle_util.c:626-700): the
    /// timer, then the 1/16 payload that BattleScript_DamagingWeatherContinues
    /// (data/battle_scripts_1.s:3158-3180) walks through gBattlerByTurnOrder.
    #[inline(never)]
    pub(super) fn ent_weather(&mut self, dex: &Pokedex, order: &[(Side, usize)]) {
        if self.weather_permanent {
            // Permanent weather never ticks down, but the field pass still
            // announces it (battle_util.c:640-652).
            if let Some(line) = crate::battle::weather_continues_line(self.weather) {
                self.messages.push(line.into());
            }
        } else if self.weather_turns > 0 {
            self.weather_turns -= 1;
            if self.weather_turns == 0 {
                let line = crate::battle::weather_ended_line(self.weather);
                self.weather = 0;
                self.messages.push(line.into());
            } else if let Some(line) = crate::battle::weather_continues_line(self.weather) {
                self.messages.push(line.into());
            }
        }
        if !matches!(self.eff_weather(), 3 | 4) {
            return;
        }
        let hail = self.eff_weather() == 4;
        for &(side, slot) in order {
            let (immune, chip, name) = {
                let b = self.battler(side, slot);
                if !b.alive() {
                    continue;
                }
                let immune = b.mon.type_ids.iter().any(|t| {
                    let name = dex.type_name(*t);
                    if hail {
                        name == Some("TYPE_ICE")
                    } else {
                        matches!(name, Some("TYPE_ROCK" | "TYPE_GROUND" | "TYPE_STEEL"))
                    }
                })
                    // `Cmd_weatherdamage`'s SAND_VEIL arm (:7225): the ability
                    // spares its bearer the sandstorm whatever its types.
                    || (!hail && b.mon.ability.as_deref() == Some("SAND_VEIL"));
                (immune, (b.mon.max_hp / 16).max(1), b.mon.display_name().to_string())
            };
            // `Cmd_weatherdamage`'s type gate (battle_script_commands.c:
            // 7227-7262): the port computed the immunity and then threw the
            // answer away, so a GRAVELER lost 1/16 a turn to a sandstorm (and
            // an ICE mon to a hail) with a line the ROM never prints.
            if immune {
                continue;
            }
            let b = self.battler_mut(side, slot);
            b.mon.hp = b.mon.hp.saturating_sub(chip);
            // STRINGID_PKMNBUFFETEDBYSANDSTORM / STRINGID_PKMNPELTEDBYHAIL
            // (src/battle_message.c:156-157).
            self.messages.push(if hail {
                format!("{name} is pelted by HAIL!")
            } else {
                format!("{name} is buffeted by the sandstorm!")
            });
        }
    }

    #[cfg(test)]
    pub(super) fn ent_battler_chain(&mut self, side: Side, slot: usize) {
        for step in 0..flow::BATTLER_STEPS {
            self.ent_battler_step(side, slot, step);
        }
    }

    #[inline(never)]
    fn ent_battler_step(&mut self, side: Side, slot: usize, step: usize) {
        // DoBattlerEndTurnEffects assigns ATTACKER even on a skipped bank.
        self.native_action_item_actor(battler_index(side, slot));
        if !self.battler(side, slot).alive() || self.native_absent[battler_index(side, slot)] { return; }
        match step {
            0 => self.ent_ingrain(side, slot),
            1 => self.ent_abilities(side, slot),
            2 => self.ent_items(side, slot, false),
            3 => self.ent_leech_seed(side, slot),
            4 => self.ent_poison_burn(side, slot),
            5 => self.ent_nightmares(side, slot),
            6 => self.ent_curse(side, slot),
            7 => self.ent_wrap(side, slot),
            8 => self.ent_uproar(side, slot),
            9 => self.ent_thrash(side, slot),
            10 => self.ent_disable(side, slot),
            11 => self.ent_encore(side, slot),
            12 => self.ent_lock_on(side, slot),
            13 => self.ent_charge(side, slot),
            14 => self.ent_taunt(side, slot),
            15 => self.ent_yawn(side, slot),
            16 => self.ent_items(side, slot, true),
            _ => unreachable!(),
        }
    }

    fn ent_abilities(&mut self, side: Side, slot: usize) {
        self.authored_stat_effects(side, slot, AbilityTrigger::TurnEnd);
        let live_status=Some(self.battler(side,slot).status);
        if let Some(t) = firered_data::studio_abilities::heal_event_with_status(&mut self.battler_mut(side, slot).mon, "turn_end_heal",live_status) {
            self.messages.push(t);
        }
        let b = self.battler_mut(side, slot);
        let lines = firered_data::studio_abilities::stat_event(&b.mon, &mut b.stages, "turn_end_stat");
        self.messages.extend(lines);
        self.ent_rain_dish(side, slot); // ENDTURN_ABILITIES
        self.ent_shed_skin(side, slot); // ENDTURN_ABILITIES
        self.ent_speed_boost(side, slot); // ENDTURN_ABILITIES
        let live_status=Some(self.battler(side,slot).status);
        if let Some(effect) = firered_data::studio_items::held_heal_event_with_status(&mut self.battler_mut(side, slot).mon,"turn_end_heal",live_status) {
            if effect.consumed.is_some() { self.battler_mut(side, slot).last_consumed = effect.consumed; }
            self.messages.push(effect.text);
        }
        let b = self.battler_mut(side, slot);
        if b.alive() && b.mon.ability.as_deref() == Some("TRUANT") && !b.truant_late_entry {
            b.truant_slack = !b.truant_slack;
        }
    }

    /// ENDTURN_INGRAIN (battle_util.c:760-771).
    pub(super) fn ent_ingrain(&mut self, side: Side, slot: usize) {
        let heal = {
            let b = self.battler(side, slot);
            if !b.rooted || b.mon.hp >= b.mon.max_hp {
                return;
            }
            (b.mon.max_hp / 16).max(1)
        };
        let b = self.battler_mut(side, slot);
        b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
        let name = b.mon.display_name().to_string();
        self.messages
            .push(format!("{name} absorbed nutrients with its roots!"));
    }

    /// ENDTURN_ABILITIES — RAIN_DISH (battle_util.c:1822-1834).
    pub(super) fn ent_rain_dish(&mut self, side: Side, slot: usize) {
        let heal = {
            let b = self.battler(side, slot);
            abilities::rain_dish_heal(b.mon.ability.as_deref(), self.eff_weather(), b.mon.max_hp)
        };
        let b = self.battler_mut(side, slot);
        if heal == 0 || b.mon.hp == 0 || b.mon.hp >= b.mon.max_hp {
            return;
        }
        b.mon.hp = (b.mon.hp + heal).min(b.mon.max_hp);
        let name = b.mon.display_name().to_string();
        self.messages.push(format!("{name} absorbed the rain!"));
    }

    /// ENDTURN_ABILITIES — SHED_SKIN (battle_util.c:1835-1856): a third of the
    /// time the holder sheds whatever status it carries.
    pub(super) fn ent_shed_skin(&mut self, side: Side, slot: usize) {
        let (ability, status) = {
            let b = self.battler(side, slot);
            (b.mon.ability.clone(), b.status.clone())
        };
        if ability.as_deref() != Some("SHED_SKIN")
            || matches!(status, StatusCondition::None)
            || self.rng.next(3) != 0
        {
            return;
        }
        let b = self.battler_mut(side, slot);
        b.status = StatusCondition::None;
        b.mon.status = None;
        b.toxic = 0;
        b.nightmare = false;
        let name = b.mon.display_name().to_string();
        self.messages.push(format!("{name} shed its skin!"));
    }

    /// ENDTURN_ABILITIES — SPEED_BOOST (battle_util.c:1857-1867, script
    /// `BattleScript_SpeedBoostActivates`): one stage per turn while the
    /// holder is below the cap (`isFirstTurn != 2`).
    pub(super) fn ent_speed_boost(&mut self, side: Side, slot: usize) {
        let name = {
            let b = self.battler(side, slot);
            if b.mon.ability.as_deref() != Some("SPEED_BOOST") || b.first_turn == 2 {
                return;
            }
            b.mon.display_name().to_string()
        };
        if self
            .battler_mut(side, slot)
            .stages
            .modify(StatKind::Speed, 1)
        {
            self.messages.push(format!("{name}'s SPEED rose!"));
        }
    }

    pub(super) fn studio_held_hit(&mut self, side: Side, slot: usize) {
        let live_status=Some(self.battler(side,slot).status);
        if let Some(effect) = firered_data::studio_items::held_heal_event_with_status(&mut self.battler_mut(side,slot).mon,"after_hit_heal",live_status) {
            if effect.consumed.is_some() { self.battler_mut(side,slot).last_consumed=effect.consumed; }
            self.messages.push(effect.text);
        }
    }

    /// ITEMS1 includes HP/PP/pinch items; ITEMS2 only restoration rules.
    pub(super) fn ent_items(&mut self, side: Side, slot: usize, move_turn: bool) {
        if let Some(effect) = self.prepare_normal_item(side, slot, move_turn) {
            self.dispatch_held_item(effect);
        }
    }

    /// ENDTURN_LEECH_SEED (battle_util.c:789-804): the seeded battler hands
    /// 1/8 of its max HP to the battler that planted the seed — a specific
    /// foe in a double battle, not a side.
    pub(super) fn ent_leech_seed(&mut self, side: Side, slot: usize) {
        let (seeded, hp) = {
            let b = self.battler(side, slot);
            (b.seeded, b.mon.hp)
        };
        if !seeded || hp == 0 {
            return;
        }
        // The ROM gates the whole drain on the receiver still standing
        // (`gBattleMons[gStatuses3[gActiveBattler] & STATUS3_LEECHSEED_BATTLER]
        // .hp != 0`, battle_util.c:789-793): a felled planter neither saps
        // nor heals, while the port used to chip and print anyway.
        let seeder = self.battler(side,slot).seeded_by
            .filter(|&(s2,sl2)| self.battler(s2,sl2).alive());
        let Some((s2, sl2)) = seeder else {
            return;
        };
        self.native_global_target = battler_index(s2, sl2) as u8;
        let (drain, name, ooze) = {
            let b = self.battler(side, slot);
            ((b.mon.max_hp / 8).max(1), b.mon.display_name().to_string(), abilities::liquid_ooze(b.mon.ability.as_deref()))
        };
        let transferred = drain.min(hp);
        {
            let b = self.battler_mut(side, slot);
            b.mon.hp = b.mon.hp.saturating_sub(drain);
            // First residual HP update consumes SKIP_DMG_TRACK.
        }
        {
            let b = self.battler_mut(s2, sl2);
            if ooze {
                b.mon.hp = b.mon.hp.saturating_sub(transferred);
                if b.bide_phase > 0 { b.bide_stored = b.bide_stored.saturating_add(transferred as u32); b.bide_source=Some((side,slot)); }
            } else {
                b.mon.hp = (b.mon.hp + transferred).min(b.mon.max_hp);
            }
        }
        self.messages.push(if ooze { "It sucked up the\nLIQUID OOZE!".into() }
            else { format!("{name}'s health was sapped by LEECH SEED!") });
        // BattleScript_LeechSeedTurnDrain tries the victim, then the planter.
        for (s, sl) in [(side, slot), (s2, sl2)] {
            let b = self.battler_mut(s, sl);
            if !b.alive() && !b.faint_announced {
                let name = b.mon.display_name().to_string();
                b.faint_announced = true;
                self.messages.push(format!("{name} fainted!"));
            }
        }
    }

    /// ENDTURN_POISON / ENDTURN_BAD_POISON / ENDTURN_BURN (battle_util.c:
    /// 805-870): 1/8 max HP, or `maxHP/16 * stage` for the bad poison that
    /// climbs to 15.
    pub(super) fn ent_poison_burn(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        let chip = if matches!(b.status, StatusCondition::Poison) {
            if b.toxic > 0 {
                let stage = b.toxic.min(15) as u32;
                if (b.toxic as u32) < 15 {
                    b.toxic += 1;
                }
                ((b.mon.max_hp as u32 / 16).max(1) * stage) as u16
            } else {
                (b.mon.max_hp / 8).max(1)
            }
        } else if matches!(b.status, StatusCondition::Burn) {
            (b.mon.max_hp / 8).max(1)
        } else {
            return;
        };
        b.mon.hp = b.mon.hp.saturating_sub(chip);
        // `BattleScript_PoisonTurnDmg`'s line (src/battle_scripts_1.s, the
        // single battle's `Step::Residual` prints the same one): the doubles
        // were chipping in silence.
        let name = b.mon.display_name().to_string();
        let noun = match b.status {
            StatusCondition::Poison => "is hurt by poison!",
            StatusCondition::Burn => "is hurt by its burn!",
            _ => "is hurt!",
        };
        self.messages.push(format!("{name} {noun}"));
    }

    /// ENDTURN_NIGHTMARES: a quarter of max HP while the victim still sleeps.
    pub(super) fn ent_nightmares(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        if !b.nightmare || !matches!(b.status, StatusCondition::Sleep(_)) {
            return;
        }
        let chip = (b.mon.max_hp / 4).max(1);
        b.mon.hp = b.mon.hp.saturating_sub(chip);
        let name = b.mon.display_name().to_string();
        self.messages
            .push(format!("{name} is locked in a NIGHTMARE!"));
    }

    /// ENDTURN_CURSE (battle_util.c:730).
    pub(super) fn ent_curse(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        if !b.cursed {
            return;
        }
        let chip = (b.mon.max_hp / 4).max(1);
        b.mon.hp = b.mon.hp.saturating_sub(chip);
        let name = b.mon.display_name().to_string();
        self.messages
            .push(format!("{name} is afflicted by the curse!"));
    }

    /// Cmd_rapidspinfree: user-side effects survive hitting a substitute.
    pub(super) fn rapid_spin_free(&mut self,side:Side,slot:usize) {
        let user=self.battler(side,slot);
        let name=user.mon.display_name().to_string();
        let bound=user.bound;
        let source=user.bound_by.map(|(s,i)|self.battler(s,i).mon.display_name().to_string());
        let label=user.wrap_move.as_deref().map(|mv|self.move_label(mv).to_string()).unwrap_or_else(||"the bind".into());
        let seeded=user.seeded;
        let user=self.battler_mut(side,slot);
        user.bound=0;user.bound_by=None;user.wrap_move=None;
        user.seeded=false;user.seeded_by=None;
        if bound>0 {self.messages.push(format!("{name} got free of\n{}'s {label}!",source.unwrap_or_else(||"the foe".into())));}
        if seeded {self.messages.push(format!("{name} shed\nLEECH SEED!"));}
        let idx=usize::from(side==Side::Enemy);
        if self.spikes[idx]>0 {self.spikes[idx]=0;self.messages.push(format!("{name} blew away\nSPIKES!"));}
    }

    /// ENDTURN_WRAP (battle_util.c:872-903): the bind bites for 1/16 of the
    /// victim's max HP while the counter still has turns on it, and the ROM
    /// prints the move that tied it up (`gBattleStruct->wrappedMove`) when it
    /// finally slips free.
    pub(super) fn ent_wrap(&mut self, side: Side, slot: usize) {
        let (bound, hp, wrap_move) = {
            let b = self.battler(side, slot);
            (b.bound, b.mon.hp, b.wrap_move.clone())
        };
        if bound == 0 || hp == 0 {
            return;
        }
        let left = bound - 1;
        let name = self.battler(side, slot).mon.display_name().to_string();
        {
            let b = self.battler_mut(side, slot);
            b.bound = left;
            if left==0 {b.bound_by=None;b.wrap_move=None;}
        }
        if left > 0 {
            let chip = (self.battler(side, slot).mon.max_hp / 16).max(1);
            let b = self.battler_mut(side, slot);
            b.mon.hp = b.mon.hp.saturating_sub(chip);
            // STRINGID_PKMNHURTBY = "{X} is hurt by {MOVE}!"
            let what = wrap_move.unwrap_or_else(|| "the bind".to_string());
            self.messages.push(format!("{name} is hurt by {what}!"));
        } else {
            // STRINGID_PKMNFREEDFROM = "{X} was freed from {MOVE}!"
            let what = wrap_move.unwrap_or_else(|| "the bind".to_string());
            self.messages
                .push(format!("{name} was freed from {what}!"));
        }
    }

    /// ENDTURN_UPROAR (battle_util.c:904-950): the racket wakes every sleeping
    /// battler that can hear it (SOUNDPROOF is the exception), then the
    /// shouter keeps going or runs out of breath.
    pub(super) fn ent_uproar(&mut self, side: Side, slot: usize) {
        if self.battler(side, slot).uproar == 0 {
            return;
        }
        for (s2, sl2) in [
            (Side::Player, 0),
            (Side::Player, 1),
            (Side::Enemy, 0),
            (Side::Enemy, 1),
        ] {
            let (asleep, soundproof, name) = {
                let b = self.battler(s2, sl2);
                (
                    matches!(b.status, StatusCondition::Sleep(_)),
                    b.mon.ability.as_deref() == Some("SOUNDPROOF"),
                    b.mon.display_name().to_string(),
                )
            };
            if !asleep || soundproof {
                continue;
            }
            let b = self.battler_mut(s2, sl2);
            b.status = StatusCondition::None;
            b.nightmare = false;
            // STRINGID_PKMNWOKEUPINUPROAR = "{X} woke up in the UPROAR!"
            self.messages
                .push(format!("{name} woke up in the UPROAR!"));
        }
        let couldnt = self.battler(side, slot).couldnt_move;
        let left = self.battler(side, slot).uproar - 1;
        self.battler_mut(side, slot).uproar = left;
        let name = self.battler(side, slot).mon.display_name().to_string();
        if couldnt || left == 0 {
            let actor=self.battler_mut(side,slot);
            actor.uproar=0;actor.multiple_turns=false;actor.locked_action=None;
            // STRINGID_PKMNCALMEDDOWN = "{X} calmed down."
            self.messages.push(format!("{name} calmed down."));
        } else {
            // STRINGID_PKMNMAKINGUPROAR = "{X} is making an UPROAR!"
            self.messages
                .push(format!("{name} is making an UPROAR!"));
        }
    }

    /// ENDTURN_THRASH (battle_util.c:953-1000): the rampage counter drops, a
    /// lost turn ends the rampage, and running out without a confusion leaves
    /// the bearer confused from the fatigue.
    pub(super) fn ent_thrash(&mut self, side: Side, slot: usize) {
        let left = self.battler(side, slot).rampage_left;
        if left == 0 {
            return;
        }
        let couldnt = self.battler(side, slot).couldnt_move;
        if couldnt {
            self.cancel_multi_turn(side, slot);
            return;
        }
        let left = left - 1;
        self.battler_mut(side, slot).rampage_left = left;
        if left > 0 {
            return;
        }
        self.battler_mut(side, slot).locked_action = None;
        self.battler_mut(side,slot).multiple_turns=false;
        let (blocked, name) = {
            let b = self.battler(side, slot);
            (b.confusion > 0 || b.mon.ability.as_deref() == Some("OWN_TEMPO"), b.mon.display_name().to_string())
        };
        if blocked {
            return;
        }
        let turns = (2 + self.rng.next(4)) as u8;
        self.battler_mut(side, slot).confusion = turns;
        // STRINGID_PKMNFATIGUECONFUSION = "{X} became confused due to fatigue!"
        self.messages
            .push(format!("{name} became confused due to fatigue!"));
    }

    /// ENDTURN_DISABLE (battle_util.c:975-1007): the lock ticks down. Losing
    /// the move drops it silently (the ROM matches `disabledMove` against the
    /// moveset first); the zero tick clears it and prints the script's line.
    pub(super) fn ent_disable(&mut self, side: Side, slot: usize) {
        let Some((mv_name, turns)) = self.battler(side, slot).disabled.clone() else {
            return;
        };
        let known = self
            .battler(side, slot)
            .mon
            .moves
            .iter()
            .any(|(n, _)| n == &mv_name);
        if !known {
            self.battler_mut(side, slot).disabled = None;
            return;
        }
        let name = self.battler(side, slot).mon.display_name().to_string();
        if turns <= 1 {
            self.battler_mut(side, slot).disabled = None;
            // STRINGID_PKMNMOVEDISABLEDNOMORE = "{X} is disabled no more!"
            self.messages.push(format!("{name} is disabled no more!"));
        } else {
            self.battler_mut(side, slot).disabled = Some((mv_name, turns - 1));
        }
    }

    /// ENDTURN_ENCORE (battle_util.c:1008-1016): the same tick, with the ROM's
    /// second escape — the encored move running out of PP ends the lock too.
    pub(super) fn ent_encore(&mut self, side: Side, slot: usize) {
        let Some((mv_name, turns)) = self.battler(side, slot).encored.clone() else {
            return;
        };
        if turns == 0 { return; }
        let owner = self.battler(side,slot);
        let current = owner.mon.moves.get(usize::from(owner.encore_pos));
        if current.is_none_or(|(name,_)|name!=&mv_name) {
            // ENDTURN_ENCORE clears only ID/timer here. The original slot
            // and timer-start cells survive, even if the name moved elsewhere.
            self.battler_mut(side,slot).encored=None;
            return;
        }
        let pp = current.unwrap().1;
        if pp == 0 {
            // The ROM's second exit (battle_util.c:1006-1013): a run-out move
            // clears the lock with the same line as the timer's expiry.
            let name = self.battler(side, slot).mon.display_name().to_string();
            self.battler_mut(side, slot).encored = None;
            self.messages.push(format!("{name}'s ENCORE ended!"));
            return;
        }
        let name = self.battler(side, slot).mon.display_name().to_string();
        if turns <= 1 {
            self.battler_mut(side, slot).encored = None;
            // STRINGID_PKMNENCOREENDED = "{X}'s ENCORE ended!"
            self.messages.push(format!("{name}'s ENCORE ended!"));
        } else {
            self.battler_mut(side, slot).encored = Some((mv_name, turns - 1));
        }
    }

    /// ENDTURN_LOCK_ON (battle_util.c:1017-1021): the sure-hit mark runs down;
    /// the ROM prints nothing when it lapses.
    pub(super) fn ent_lock_on(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        b.always_hit = b.always_hit.saturating_sub(1);
        if b.always_hit==0 {b.sure_hit_by=None;}
    }

    /// ENDTURN_CHARGE (battle_util.c:1022-1026): the charge counter runs down
    /// and clears STATUS3_CHARGED_UP at zero — silently, like the ROM.
    pub(super) fn ent_charge(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        b.charge = b.charge.saturating_sub(1);
    }

    /// ENDTURN_TAUNT (battle_util.c:1027-1031): the taunt timer runs down and
    /// nothing is printed — the ROM has no "taunt ended" message at all.
    pub(super) fn ent_taunt(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        b.taunted = b.taunted.saturating_sub(1);
    }

    /// ENDTURN_YAWN (battle_util.c:1032-1047).
    pub(super) fn ent_yawn(&mut self, side: Side, slot: usize) {
        let b = self.battler_mut(side, slot);
        if b.yawn == 0 {
            return;
        }
        b.yawn -= 1;
        let safeguarded = self.safeguard[side_index(side)] > 0;
        let b = self.battler(side, slot);
        if b.yawn == 0
            && matches!(b.status, StatusCondition::None)
            && !safeguarded
            && !matches!(b.mon.ability.as_deref(), Some("INSOMNIA" | "VITAL_SPIRIT"))
        {
            let sleep = (self.rng.next(4) + 2) as u8;
            let b = self.battler_mut(side, slot);
            b.status = StatusCondition::Sleep(sleep);
            let name = b.mon.display_name().to_string();
            self.messages.push(format!("{name} fell asleep!"));
        }
    }

    /// HandleWishPerishSongOnTurnEnd (battle_util.c:1063-1140): the PERISH
    /// fuse burns down, and walking out means a knockout.
    pub(super) fn ent_perish(&mut self, side: Side, slot: usize) {
        self.native_action_item_actor(battler_index(side, slot));
        // `HandleWishPerishSongOnTurnEnd` skips a battler whose absent flag is
        // set (src/battle_util.c:1087-1092, both passes) — a mon that is
        // already down must not tick its doom counter and print a second
        // faint (review feedback traced the class, 2026-09-16).
        if self.battler(side, slot).mon.hp == 0 {
            return;
        }
        let b = self.battler_mut(side, slot);
        if b.perish == 0 {
            return;
        }
        b.perish -= 1;
        if b.perish == 0 {
            b.mon.hp = 0;
            let name = b.mon.display_name().to_string();
            self.messages.push(format!("{name}'s PERISH count fell to 0!"));
            self.messages
                .push(format!("{name} fainted from the PERISH SONG!"));
            return;
        }
        let name = b.mon.display_name().to_string();
        let left = b.perish;
        self.messages
            .push(format!("{name}'s PERISH count fell to {left}!"));
    }
}
