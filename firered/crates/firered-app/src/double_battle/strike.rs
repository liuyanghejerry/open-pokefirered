//! Strike for double battles.

use super::{state::ScreenBreak, *};

impl DoubleBattle {

    pub(super) fn damage_modifiers(&self, side: Side, slot: usize, def_side: Side) -> firered_data::battle::DamageModifiers {
        let ability = self.battler(side, slot).mon.ability.as_deref();
        let plus_minus = firered_data::battle::complementary_ability(ability).is_some_and(|other|
            self.player.iter().chain(&self.enemy).any(|b| b.mon.ability.as_deref() == Some(other)));
        firered_data::battle::DamageModifiers::for_sides(self.badges, side == Side::Player,
            def_side == Side::Player, false, plus_minus)
    }

    fn strike_missed(&mut self, dex: &Pokedex, chart: &TypeChart, action: &Action, side: Side, slot: usize, mv: &MoveData) {
        let effect = move_effect(mv);
        match effect {
            MoveEffect::Rage => self.battler_mut(action.side, action.slot).rage = false,
            MoveEffect::FuryCutter => self.battler_mut(action.side, action.slot).fury_count = 0,
            MoveEffect::RecoilIfMiss => {
                let actor = self.battler(action.side, action.slot);
                let target = self.battler(side, slot);
                let screened = if self.reflect[side_index(side)] != 0 { self.alive_on(side) } else { 0 };
                let Some(kick) = crate::battle::kick_crash::KickCrash::calculate(dex, chart, mv,
                    self.damage_modifiers(action.side, action.slot, side), (&actor.mon, &actor.stages, actor.status),
                    (&target.mon, &target.stages, target.status), target.foresight, screened,
                    actor.helping_hand, target.sub_hp > 0, target.endured, self.eff_weather()) else {
                    self.native_move_flag(8);
                    return;
                };
                let actor_id = battler_index(action.side, action.slot);
                let name = self.prefixed_battler_name(action.side, action.slot);
                let caption = format!("{name} kept going and crashed!");
                if self.live_action_callbacks {
                    let printer = crate::game::BattleLearnPage::new_script_wait("", 0, 1);
                    let mut page = LiveDoubleStrike::new_page(self.messages.len(), printer, None);
                    page.post_messages.push(caption.clone());
                    page.post_faints.push(None);
                    page.post_visuals.push(None);
                    page.phase = DoubleStrikePhase::PostMessageRegister;
                    page.post_resume = DoubleStrikePhase::RollKickCrash { actor: actor_id, source: (side, slot), kick };
                    self.live_strike = Some(page);
                    self.messages.push(caption);
                } else {
                    self.messages.push(caption);
                    let damage = kick.roll(&mut self.rng);
                    self.commit_kick_crash(actor_id, (side, slot), damage);
                }
            }
            _ => {}
        }
    }

    pub(super) fn commit_kick_crash(&mut self, id: usize, source: (Side, usize), damage: u16) {
        let (side, slot) = battler_at(id);
        let actor = self.battler_mut(side, slot);
        let dealt = actor.mon.hp.min(damage);
        actor.mon.hp -= dealt;
        actor.took_phys = dealt;
        actor.physical_source = Some(source);
        if actor.bide_phase != 0 {
            actor.bide_stored = actor.bide_stored.saturating_add(u32::from(damage));
            actor.bide_source = Some(source);
        }
        self.native_damage_commit(id, damage, dealt, Some(true));
        if !self.battler(side, slot).alive() {
            self.native_move_fainted(side, slot);
            self.announce_faint_movie(id);
        }
    }

    /// One damage application; `spread_half` applies the MOVE_TARGET_BOTH
    /// `/2` (CalculateBaseDamage, pokemon.c:2552-2554 / 2603-2605 — before
    /// the weather modifier and before the crit/85-100% steps, exactly
    /// where the ROM divides). Returns true when the hit landed.
    pub(super) fn strike(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &Action,
        def_side: Side,
        target_slot: usize,
        mv: &MoveData,
        spread_half: bool,
    ) -> bool {
        self.strike_with_fixed_damage(dex, chart, action, def_side, target_slot, mv, spread_half, None)
    }

    pub(super) fn strike_with_fixed_damage(
        &mut self, dex: &Pokedex, chart: &TypeChart, action: &Action,
        def_side: Side, target_slot: usize, mv: &MoveData, spread_half: bool,
        reflected_damage: Option<u16>,
    ) -> bool {
        use firered_data::battle::{MoveEffect, move_effect};
        self.native_target_pass(action,(def_side,target_slot),mv.type_id);
        if self.live_action_callbacks
            && !matches!(move_effect(mv),MoveEffect::MultiHit {..}|MoveEffect::MultiHitStatus {..}|MoveEffect::Explosion)
            && mv.target & (firered_data::pokedex::TARGET_BOTH|firered_data::pokedex::TARGET_FOES_AND_ALLY)==0 {
            let Some(matched)=self.match_strike(dex,chart,action,def_side,target_slot,mv,
                spread_half,reflected_damage,false,None,&mut 0) else {return false;};
            let animation_turn = if move_effect(mv) == MoveEffect::BrickBreak {
                u32::from(matched.broken_screen.is_some())
            } else { self.turn };
            let mut anim=self.animation_for_move(&mv.name,action.side==Side::Player,def_side==Side::Player,animation_turn);
            if let Some(anim)=&mut anim {
                anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(battler_index(action.side,action.slot),battler_index(def_side,target_slot),
                    std::array::from_fn(|id|{let (side,slot)=battler_at(id);self.battler(side,slot).mon.species.clone()}));
                anim.move_power=matched.mv_use.power;
                anim.fury_cutter_count = self.battler(action.side, action.slot).fury_count as u8;
            }
            let position=self.messages.len().saturating_sub(1);
            let text=self.messages.get(position).cloned().unwrap_or_default();
            let per=crate::game::text_speed_per_char(self.text_speed) as usize;
            let mut page=LiveDoubleStrike::new_page(position,crate::game::BattleLearnPage::new_script_wait(&text.replace(char::from(10),r"\n"),1,per),anim);
            page.matched=Some(matched);self.live_strike=Some(page);
            return true;
        }
        let mut bell_record=0;
        if !matches!(move_effect(mv), MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. }) {
            let hit=self.strike_once(dex, chart, action, def_side, target_slot, mv,
                spread_half, reflected_damage, false, None, &mut bell_record);
            self.commit_native_move_pass();
            return hit;
        }
        let triple_kick = mv.effect == "EFFECT_TRIPLE_KICK";
        let sleep_talk = self.current_chosen_move.as_deref() == Some("SLEEP_TALK");
        let mut hits = 1;
        let mut landed = 0;
        let mut no_effect = false;
        while landed < hits {
            if (!self.battler(action.side, action.slot).alive() && move_effect(mv) != MoveEffect::Explosion)
                || !self.battler(def_side, target_slot).alive()
                || (!sleep_talk && matches!(self.battler(action.side, action.slot).status, StatusCondition::Sleep(_)))
            { break; }
            let had_sub = self.battler(def_side, target_slot).sub_hp > 0;
            let mut strike = mv.clone();
            if triple_kick { strike.power = 10 * (landed + 1) as u8; }
            let before_messages = self.messages.len();
            let success = self.strike_once(dex, chart, action, def_side, target_slot,
                &strike, spread_half, None, landed > 0 && !triple_kick,
                if landed == 0 { Some(&mut hits) } else { None }, &mut bell_record);
            if !success {
                no_effect = self.messages[before_messages..].iter().any(|m|
                    m.contains("doesn't affect") || m.contains("damage with WONDER GUARD"));
                // A later Triple Kick accuracy miss ends its series; the ROM
                // prints the landed count instead of an ordinary miss line.
                if triple_kick && landed > 0 && self.messages.len() > before_messages
                    && self.messages.last().is_some_and(|m| m.ends_with("'s attack missed!"))
                {
                    self.messages.pop();
                }
                break;
            }
            landed += 1;
            let target = self.battler(def_side, target_slot);
            if !had_sub && target.endured && target.mon.hp == 1 { break; }
        }
        if landed > 0 && !no_effect && self.battler(action.side, action.slot).alive() {
            self.messages.push(format!("Hit {landed} time(s)!"));
        }
        // Both series end scripts call seteffectwithchance once, including
        // the zero-effect random draw for ordinary multi-hit / Triple Kick.
        if hits > 1 || triple_kick {
            self.multi_hit_effect(dex, action, mv, def_side, target_slot, landed > 0 && !no_effect);
        }
        self.commit_native_move_pass();
        landed > 0
    }

    pub(super) fn multi_hit_effect(&mut self, dex: &Pokedex, action: &Action, mv: &MoveData, def_side: Side, target_slot: usize, affected: bool) {
        let roll = self.rng.next(100);
        if let MoveEffect::MultiHitStatus { status, chance, .. } = move_effect(mv) {
            let chance = chance as u32 * abilities::secondary_chance_percent(
                self.battler(action.side, action.slot).mon.ability.as_deref()) / 100;
            let target = self.battler(def_side, target_slot);
            if affected && roll <= chance && target.alive() && target.sub_hp == 0
                && matches!(target.status, StatusCondition::None)
                && !abilities::blocks_secondary(target.mon.ability.as_deref())
                && !self.safeguarded(def_side)
                && !firered_data::status_immune(dex, target.mon.ability.as_deref(), &target.mon.type_ids, status)
            {
                let name = target.mon.display_name().to_string();
                self.battler_mut(def_side, target_slot).status = status.clone();
                self.messages.push(format!("{name} {}", status_verb(&status)));
                self.record_major_status_visual(def_side, target_slot, status);
                self.synchronize_reflect(dex, false, def_side, target_slot, action.side, action.slot, &status);
            }
        }
    }

    /// Rampage's Cmd_seteffectwithchance always draws, including an already
    /// locked continuation or a typecalc NO_EFFECT result. The duration draw
    /// follows only a first successful hit, before tryfaintmon/contact hooks.
    pub(super) fn rampage_hit_effect(&mut self, action: &Action, mv: &MoveData, affected: bool) {
        if move_effect(mv) != MoveEffect::Rampage { return; }
        self.rng.next(100);
        let actor = self.battler(action.side, action.slot);
        if !affected || !actor.alive() || actor.rampage_left > 0 { return; }
        let turns = 2 + self.rng.next(2) as u8;
        let actor = self.battler_mut(action.side, action.slot);
        actor.rampage_left = turns;
        actor.multiple_turns=true;
        actor.locked_action = Some(action.clone());
    }

    /// The miss script has an unconditional ppreduce even when the successful
    /// rampage script would skip it for MULTIPLETURNS.
    pub(super) fn rampage_miss_pp(&mut self, dex: &Pokedex, action: &Action, mv: &MoveData, def_side: Side, target_slot: usize) {
        if self.rampage_pp_allowed && move_effect(mv) == MoveEffect::Rampage
            && self.battler(action.side, action.slot).rampage_left > 0 {
            let mut picked = action.clone(); picked.target_side = def_side; picked.target = target_slot;
            self.spend_move_pp(dex, &picked);
        }
    }

    pub(super) fn strike_once(
        &mut self, dex: &Pokedex, chart: &TypeChart, action: &Action,
        def_side: Side, target_slot: usize, mv: &MoveData, spread_half: bool,
        reflected_damage: Option<u16>, skip_accuracy: bool, hit_count: Option<&mut u16>,
        bell_record: &mut u16,
    ) -> bool {
        let Some(prepared)=self.prepare_strike(dex,chart,action,def_side,target_slot,mv,
            spread_half,reflected_damage,skip_accuracy,hit_count,bell_record) else {return false;};
        // The component preview consumes a visual snapshot for each landed
        // hit. Live battles keep their existing controller-owned animation.
        let damage=self.strike_animation_damage(&prepared);
        self.queue_move_animation_packet_at(action,def_side,target_slot,mv,self.animation_checkpoint(),Some(damage));
        self.apply_prepared_strike(dex,prepared,bell_record)
    }

    /// CONTROLLER_MOVEANIMATION carries the signed gBattleMoveDamage before
    /// datahpupdate, not the HP eventually lost. The survival adjustment is
    /// already before attackanimation in the original script; Substitute and
    /// ordinary overkill retain the full raw value, and survival at 1 HP is 0.
    pub(super) fn strike_animation_damage(&self, hit: &PreparedDoubleStrike) -> i32 {
        let target=self.battler(hit.foe_side,hit.target_slot);
        let survives=hit.mv.effect=="EFFECT_FALSE_SWIPE"
            || (move_effect(&hit.mv)!=MoveEffect::HalfTargetHp && target.endured)
            || hit.focus_banded;
        if target.sub_hp==0 && survives && u32::from(target.mon.hp)<=hit.dmg {
            i32::from(target.mon.hp.saturating_sub(1))
        } else {hit.dmg as i32}
    }

    pub(super) fn prepare_strike(
        &mut self, dex: &Pokedex, chart: &TypeChart, action: &Action,
        def_side: Side, target_slot: usize, mv: &MoveData, spread_half: bool,
        reflected_damage: Option<u16>, skip_accuracy: bool, hit_count: Option<&mut u16>,
        bell_record: &mut u16,
    ) -> Option<PreparedDoubleStrike> {
        let matched=self.match_strike(dex,chart,action,def_side,target_slot,mv,
            spread_half,reflected_damage,skip_accuracy,hit_count,bell_record)?;
        self.calculate_strike(dex,chart,matched)
    }

    pub(super) fn match_strike(
        &mut self, dex: &Pokedex, chart: &TypeChart, action: &Action,
        def_side: Side, target_slot: usize, mv: &MoveData, spread_half: bool,
        reflected_damage: Option<u16>, skip_accuracy: bool, hit_count: Option<&mut u16>,
        bell_record: &mut u16,
    ) -> Option<MatchedDoubleStrike> {
        use firered_data::battle::{MoveEffect, move_effect};
        let effect = move_effect(mv);
        if self.rampage_pp_allowed && effect == MoveEffect::Rampage
            && self.battler(action.side,action.slot).rampage_left == 0 {
            let mut picked = action.clone(); picked.target_side = def_side; picked.target = target_slot;
            self.spend_move_pp(dex, &picked);
        }
        let multi_hit = matches!(effect, MoveEffect::MultiHit { .. } | MoveEffect::MultiHitStatus { .. });
        if effect == MoveEffect::Endeavor
            && self.battler(def_side, target_slot).mon.hp <= self.battler(action.side, action.slot).mon.hp
        {
            self.native_but_it_failed();
            return None;
        }
        let mut fixed_damage = reflected_damage.or_else(|| match effect {
            MoveEffect::FixedDamage(amount) => Some(amount),
            MoveEffect::LevelDamage => Some(self.battler(action.side, action.slot).mon.level as u16),
            MoveEffect::HalfTargetHp => Some((self.battler(def_side, target_slot).mon.hp / 2).max(1)),
            MoveEffect::Endeavor => Some(self.battler(def_side, target_slot).mon.hp
                - self.battler(action.side, action.slot).mon.hp),
            MoveEffect::Psywave => Some(0), // roll after the accuracy gate
            _ => None,
        });
        let foe_side = def_side;
        // PROTECT / DETECT (Cmd_attackcanceler, battle_script_commands.c:896-905):
        // a shield up on *this* battler swallows the move before the accuracy
        // roll — it protects its bearer only, so a sweep still reaches the
        // unprotected partner (the ROM re-runs the whole hit script per
        // target and each one checks its own shield).
        if self.battler(foe_side, target_slot).protected && mv.protect_affected {
            self.native_accuracy_missed((foe_side,target_slot),1);
            self.rampage_miss_pp(dex, action, mv, foe_side, target_slot);
            if matches!(effect, MoveEffect::Rollout | MoveEffect::Rampage) { self.cancel_multi_turn(action.side, action.slot); }
            let dname = self
                .battler(foe_side, target_slot)
                .mon
                .display_name()
                .to_string();
            self.messages.push(format!("{dname} protected itself!"));
            self.strike_missed(dex, chart, action, foe_side, target_slot, mv);
            return None;
        }
        let semi_mult=match (self.battler(foe_side,target_slot).semi_move(),action.move_name.as_str()) {
            (Some("FLY"|"BOUNCE"),"GUST"|"TWISTER")
            | (Some("DIG"),"EARTHQUAKE"|"MAGNITUDE")
            | (Some("DIVE"),"SURF"|"WHIRLPOOL")=>2,
            (Some("FLY"|"BOUNCE"),"THUNDER"|"SKY_UPPERCUT")=>1,
            (Some(_),_)=>0,
            (None,_)=>1,
        };
        if semi_mult==0 && !self.sure_hit(action,foe_side,target_slot) {
            self.native_accuracy_missed((foe_side,target_slot),1);
            self.rampage_miss_pp(dex, action, mv, foe_side, target_slot);
            self.messages.push(format!("{}'s attack missed!",self.battler(action.side,action.slot).mon.display_name()));
            self.strike_missed(dex, chart, action, foe_side, target_slot, mv);
            return None;
        }
        let actor = self.battler(action.side, action.slot);
        let mut mv_use = crate::battle::dynamic_move_view(dex, mv, &actor.mon.ivs, self.eff_weather())
            .unwrap_or_else(|| mv.clone());
        let mut spit_up_power: Option<u16> = None;
        // SPIT_UP's power is `100 × stockpile` (Cmd_stockpiletobasedamage,
        // battle_script_commands.c:6586-6610): the counter drains on release.
        if let MoveEffect::SpitUp = effect {
            let count = self.battler(action.side, action.slot).stockpile;
            if count == 0 {
                self.native_but_it_failed();
                return None;
            }
            spit_up_power = Some(u16::from(mv_use.power) * u16::from(count));
            mv_use.power = (mv_use.power.saturating_mul(count)).min(255);
            self.battler_mut(action.side, action.slot).stockpile = 0;
        }
        self.native_move_type(mv_use.type_id);
        if matches!(effect, MoveEffect::HiddenPower | MoveEffect::WeatherBall) {
            self.script_registers.dynamic_type = Some(mv_use.type_id);
        }
        let mut dynamic_power = spit_up_power.or_else(|| match effect {
            MoveEffect::Rollout => {
                let actor = self.battler(action.side, action.slot);
                Some((mv_use.power as u16) << (actor.rollout_count.min(4)
                    + u16::from(actor.defense_curl)))
            }
            _ => {
                let actor = self.battler(action.side, action.slot);
                firered_data::battle::variable_strike_power(dex, mv, &actor.mon,
                    &self.battler(foe_side, target_slot).mon, u32::from(actor.fury_count))
            }
        });
        if let Some(power) = dynamic_power {
            mv_use.power = power.min(u16::from(u8::MAX)) as u8;
        }
        // MUD_SPORT / WATER_SPORT (pokemon.c:2492-2495): while any battler on
        // the field holds the sport, Electric / Fire *power* is halved — the
        // ROM divides `gBattleMovePower`, not the finished damage.
        if mv_use.power > 0
            && ((mv_use.move_type == "TYPE_ELECTRIC" && self.any_sport(true))
                || (mv_use.move_type == "TYPE_FIRE" && self.any_sport(false)))
        {
            mv_use.power = (mv_use.power / 2).max(1);
            dynamic_power = dynamic_power.map(|power| (power / 2).max(1));
        }
        // DREAM_EATER only bites sleeping victims.
        if mv.effect == "EFFECT_DREAM_EATER" {
            let asleep = matches!(
                self.battler(foe_side, target_slot).status,
                StatusCondition::Sleep(_)
            );
            if !asleep || self.battler(foe_side,target_slot).sub_hp>0 {
                self.native_but_it_failed();
                return None;
            }
        }
        // Snapshot everything the immutable borrows feed.
        // typecalc/typecalc2 test the current dynamic type, independently
        // for each target. Status moves and ordinary type immunity take
        // their own script paths rather than Wonder Guard's notice.
        let mut defender = self.battler(foe_side, target_slot).mon.clone();
        if self.battler(foe_side, target_slot).status == StatusCondition::Freeze
            && defender.ability.as_deref() == Some("FLASH_FIRE")
        {
            defender.ability = None;
        }
        if self.battler(foe_side, target_slot).foresight
            && matches!(mv_use.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING")
        {
            defender.type_ids.retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
        }
        let wonder_guard_blocked = chart.effectiveness(dex, mv_use.type_id, &defender) != 0
            && firered_data::wonder_guard_blocks(dex, chart, &mv_use, &defender);
        // Fixed-damage scripts run typecalc/typecalc2 after accuracy.
        // Psywave still rolls its number before reporting those flags.
        let typecalc_after_accuracy = fixed_damage.is_some() || multi_hit || matches!(effect,
            MoveEffect::Rampage | MoveEffect::BrickBreak | MoveEffect::Rage | MoveEffect::RecoilIfMiss);
        if wonder_guard_blocked && !typecalc_after_accuracy {
            self.native_move_flag(1);
            self.native_clear_incoming((foe_side,target_slot));
            let name = if foe_side == Side::Enemy { format!("Foe {}", defender.display_name()) }
                else { defender.display_name().to_string() };
            if effect == MoveEffect::Rollout { self.cancel_multi_turn(action.side, action.slot); }
            if effect == MoveEffect::FuryCutter { self.battler_mut(action.side, action.slot).fury_count = 0; }
            self.messages.push(format!("{name} avoided\ndamage with WONDER GUARD!"));
            return None;
        }
        let (dmg, eff, acc, hh, ohko_hp, actor_name, def_name) = {
            let a = self.battler(action.side, action.slot);
            let d = self.battler(foe_side, target_slot);
            if !d.alive() {
                return None;
            }
            // LEVITATE: ground moves never touch the floating defender.
            let ground = dex.type_id("TYPE_GROUND");
            let floating = d.mon.ability.as_deref() == Some("LEVITATE")
                && Some(mv_use.type_id) == ground;
            if floating && !multi_hit {
                let dname = d.mon.display_name().to_string();
                self.native_move_flag(9);
                if fixed_damage.is_none() {self.native_clear_incoming((foe_side,target_slot));}
                self.messages
                    .push(format!("It doesn't affect {dname}..."));
                return None;
            }
            // FLASH_FIRE (battle_util.c:1918-1943): the fire strike is
            // swallowed (unless frozen!) and arms the bearer's own ×1.5 (pokemon.c:2644).
            if d.mon.ability.as_deref() == Some("FLASH_FIRE")
                && mv_use.move_type == "TYPE_FIRE"
                && mv_use.power != 0
                && d.status != StatusCondition::Freeze
            {
                let dname = d.mon.display_name().to_string();
                let first = !d.flash_fire;
                self.battler_mut(foe_side, target_slot).flash_fire = true;
                self.messages.push(if first {
                    format!("The fire move was absorbed!\n{dname}'s FLASH FIRE boosted its power!")
                } else {
                    format!("The fire move was absorbed by {dname}!")
                });
                return None;
            }
            let mods = self.damage_modifiers(action.side, action.slot, def_side);
            let (dmg0, eff) = mods.damage(dex, chart, &a.mon, &a.stages, a.status, &defender,
                &d.stages, d.status, &mv_use, dynamic_power.unwrap_or(u16::from(mv_use.power)),
                firered_data::battle::status_damage_multiplier(mv, a.status, d.status, d.sub_hp != 0));
            let dmg0 = (u32::from(dmg0)
                * crate::battle::studio_damage_percent(&a.mon, &defender, &mv_use, self.eff_weather()) / 100
                * abilities::flash_fire_percent(a.flash_fire, &mv_use.move_type) / 100)
                .min(u32::from(u16::MAX)) as u16;
            // MOVE_TARGET_BOTH's `/2` sits inside CalculateBaseDamage
            // (pokemon.c:2552-2554 physical, 2603-2605 special) — before the
            // weather modifier and before the crit / 85-100% steps.
            let dmg0 = if spread_half { (dmg0 / 2).max(1) } else { dmg0 };
            // Weather damage modifiers (Gen3: rain ×1.5 water / ×0.5 fire,
            // sun the reverse) — the single engine's table.
            let dmg0 = match (self.eff_weather(), mv_use.move_type.as_str()) {
                (1, "TYPE_WATER") => (dmg0 as u32 * 15 / 10).min(u16::MAX as u32) as u16,
                (1, "TYPE_FIRE") => (dmg0 / 2).max(1),
                (2, "TYPE_FIRE") => (dmg0 as u32 * 15 / 10).min(u16::MAX as u32) as u16,
                (2, "TYPE_WATER") => (dmg0 / 2).max(1),
                _ => dmg0,
            };
            // "Any weather except sun weakens solar beam" (src/pokemon.c:
            // 2624-2626): rain, sandstorm and hail halve its damage.
            let dmg0 = if mv_use.name == "SOLAR_BEAM" && matches!(self.eff_weather(), 1 | 3 | 4) {
                (dmg0 / 2).max(1)
            } else {
                dmg0
            };
            let acc = {
                // FORESIGHT / ODOR_SLUETH: the marked battler's evasion stops
                // counting (STATUS2_FORESIGHT).
                let eva = if d.foresight { 0 } else { d.stages.evasion };
                let base = accuracy_eff(mv.accuracy, a.stages.accuracy, eva);
                // THUNDER is perfect in rain and shaky in harsh sunlight
                // (EFFECT_THUNDER, Gen3).
                let base = if mv.effect == "EFFECT_THUNDER" {
                    match self.eff_weather() {
                        1 => 100,
                        2 => (base / 2).max(1),
                        _ => base,
                    }
                } else {
                    base
                };
                // COMPOUND_EYES (attacker) / SAND_VEIL (defender in a
                // sandstorm), battle_script_commands.c:1069-1073.
                let base = base
                    * abilities::accuracy_percent(
                        a.mon.ability.as_deref(),
                        d.mon.ability.as_deref(),
                        self.eff_weather(),
                    )
                    / 100;
                // HUSTLE (battle_script_commands.c:1081-1082): physical strikes
                // multiply calc by 80/100.
                let base = if a.mon.ability.as_deref() == Some("HUSTLE")
                    && is_physical_type(&mv_use)
                {
                    (base * 80 / 100).max(1)
                } else {
                    base
                };
                // The *defender's* EVASION_UP hold item — BRIGHT_POWDER
                // (param 10) / LAX_INCENSE (param 5) — the last step of
                // `Cmd_accuracycheck` (battle_script_commands.c:1085-1090).
                match d.mon.held_behavior() {
                    Some("BRIGHT_POWDER") => (base * 90 / 100).max(1),
                    Some("LAX_INCENSE") => (base * 95 / 100).max(1),
                    _ => base,
                }
            };
            // Snapshot the full-HP OHKO number; Cmd_tryKO below chooses
            // success and replaces it with its own survival-adjusted value.
            let ohko_hp = if effect == MoveEffect::Ohko {
                Some(d.mon.hp)
            } else {
                None
            };
            (
                dmg0,
                eff,
                acc,
                a.helping_hand,
                ohko_hp,
                a.mon.display_name().to_string(),
                d.mon.display_name().to_string(),
            )
        };
        let absorbed_ability = {
            let d = self.battler(foe_side, target_slot);
            match (d.mon.ability.as_deref(), mv_use.move_type.as_str()) {
                (Some("VOLT_ABSORB"), "TYPE_ELECTRIC") if mv_use.power != 0 => Some("VOLT ABSORB"),
                (Some("WATER_ABSORB"), "TYPE_WATER") if mv_use.power != 0 => Some("WATER ABSORB"),
                _ => None,
            }
        };
        if absorbed_ability.is_none() && eff == 0 && !typecalc_after_accuracy {
            self.native_move_flag(8);
            if effect == MoveEffect::Rollout { self.cancel_multi_turn(action.side, action.slot); }
            if effect == MoveEffect::FuryCutter { self.battler_mut(action.side, action.slot).fury_count = 0; }
            self.messages.push(format!("It doesn't affect {def_name}..."));
            return None;
        }
        // OHKO's NO_ACC_CALC_CHECK_LOCK_ON has already checked Protect
        // and semi-invulnerability. Cmd_tryKO draws the band before Sturdy
        // and its own level-based chance, without accuracy/evasion modifiers.
        let mut ohko_survival = None;
        if effect == MoveEffect::Ohko {
            let band_chance = u32::from(self.battler(foe_side, target_slot).mon.held_enigma_param().unwrap_or(10));
            let band = self.battler(foe_side, target_slot).mon.held_behavior() == Some("FOCUS_BAND")
                && self.rng.next(100) < band_chance;
            if abilities::blocks_ohko(self.battler(foe_side, target_slot).mon.ability.as_deref()) {
                self.messages.push(format!("{def_name} was protected by STURDY!"));
                return None;
            }
            let level = i32::from(self.battler(action.side, action.slot).mon.level);
            let target_level = i32::from(self.battler(foe_side, target_slot).mon.level);
            let hit = if self.sure_hit(action, foe_side, target_slot) && level >= target_level {
                true
            } else {
                let draw = self.rng.next(100) + 1;
                (draw as i32) < i32::from(mv.accuracy) + level - target_level && level >= target_level
            };
            if !hit {
                let defender=if foe_side==Side::Enemy {format!("Foe {def_name}")} else {def_name.clone()};
                let actor=if action.side==Side::Enemy {format!("Foe {actor_name}")} else {actor_name.clone()};
                self.messages.push(if level < target_level { format!("{defender} is\nunaffected!") }
                    else { format!("{actor}'s\nattack missed!") });
                return None;
            }
            let target = self.battler(foe_side, target_slot);
            let endured = target.endured;
            fixed_damage = Some(if endured || band { target.mon.hp.saturating_sub(1) } else { target.mon.hp });
            if endured || band { ohko_survival = Some(endured); }
        }
        // Always-hit class (SWIFT family) skips the accuracy roll, and so
        // does a LOCK_ON / MIND_READER mark (STATUS3_ALWAYS_HITS). The mark
        // itself is never spent here — ENDTURN_LOCK_ON runs it down.
        let always = mv.effect == "EFFECT_ALWAYS_HIT"
            || self.sure_hit(action,foe_side,target_slot);
        if effect != MoveEffect::Ohko && !skip_accuracy && !always && !move_hits(acc, self.rng.next(100)) {
            self.native_accuracy_missed((foe_side,target_slot),1);
            self.rampage_miss_pp(dex, action, mv, foe_side, target_slot);
            self.messages
                .push(format!("{actor_name}'s attack missed!"));
            self.strike_missed(dex, chart, action, foe_side, target_slot, mv);
            if effect == MoveEffect::Rollout {
                let a = self.battler_mut(action.side, action.slot);
                a.rollout_count = 0;
                a.multiple_turns = false;
            }
            return None;
        }
        if let Some(ab_label) = absorbed_ability {
            self.native_move_flag(8);
            let d = self.battler_mut(foe_side, target_slot);
            if d.mon.hp >= d.mon.max_hp {
                let msg = format!("{def_name}'s {ab_label}\nmade {} useless!", mv.name);
                self.messages.push(msg);
            } else {
                let heal = (d.mon.max_hp / 4).max(1);
                d.mon.hp = (d.mon.hp + heal).min(d.mon.max_hp);
                self.messages.push(format!("{def_name}'s {ab_label}\nrestored HP!"));
            }
            return None;
        }
        let opposing = side_index(action.side.other());
        let broken_screen = if effect == MoveEffect::BrickBreak && (self.reflect[opposing] != 0 || self.light_screen[opposing] != 0) {
            self.reflect[opposing] = 0;
            self.light_screen[opposing] = 0;
            Some(if eff == 0 {
                ScreenBreak::Blocked { flag: 8, message: format!("It doesn't affect {def_name}...") }
            } else if wonder_guard_blocked {
                let target = self.prefixed_battler_name(foe_side, target_slot);
                ScreenBreak::Blocked { flag: 1, message: format!("{target} avoided\ndamage with WONDER GUARD!") }
            } else { ScreenBreak::Hit })
        } else { None };
        if effect == MoveEffect::Rage && self.battler(foe_side, target_slot).sub_hp == 0 {
            self.battler_mut(action.side, action.slot).rage = true;
        }
        if let Some(count) = hit_count {
            *count = match effect {
                MoveEffect::MultiHit { min_hits, max_hits, .. } if min_hits != max_hits => {
                    // Cmd_setmultihitcounter: first Random()&3 selects 2/3
                    // directly, or a second draw selects 2..5.
                    let first = self.rng.next(4) as u16;
                    if first < 2 { first + 2 } else { self.rng.next(4) as u16 + 2 }
                }
                MoveEffect::MultiHit { min_hits, .. }
                | MoveEffect::MultiHitStatus { min_hits, .. } => min_hits,
                _ => 1,
            };
        }
        if (fixed_damage.is_some() && effect != MoveEffect::Psywave) || multi_hit
            || (effect == MoveEffect::BrickBreak && broken_screen.is_none())
            || matches!(effect, MoveEffect::Rage | MoveEffect::RecoilIfMiss) {
            if eff == 0 {
                self.native_move_flag(8);
                self.messages.push(format!("It doesn't affect {def_name}..."));
                return None;
            }
            if wonder_guard_blocked {
                self.native_move_flag(1);
                let name = if foe_side == Side::Enemy { format!("Foe {def_name}") }
                    else { def_name.clone() };
                self.messages.push(format!("{name} avoided\ndamage with WONDER GUARD!"));
                return None;
            }
        }
        // Rollout's script advances before damage reaches a substitute,
        // secondary effects or tryfaintmon, not only after a body hit.
        if effect == MoveEffect::Rollout {
            let a = self.battler_mut(action.side, action.slot);
            a.rollout_count = (a.rollout_count + 1) % 5;
            a.multiple_turns=a.rollout_count!=0;
            a.locked_action=if a.rollout_count>0 {Some(action.clone())} else {None};
        }
        if effect == MoveEffect::FuryCutter {
            // Cmd_furycuttercalc publishes this hit before attackanimation.
            let actor = self.battler_mut(action.side, action.slot);
            actor.fury_count = (actor.fury_count + 1).min(5);
        }
        if effect == MoveEffect::Psywave {
            // Cmd_psywavedamageeffect rejects 11..15 from Random()%16,
            // then computes level*(50 + bucket*10)/100, using integers.
            let bucket = loop {
                let draw = self.rng.next(16);
                if draw <= 10 { break draw; }
            };
            let level = self.battler(action.side, action.slot).mon.level as u32;
            fixed_damage = Some((level * (50 + bucket * 10) / 100) as u16);
            // typecalc only sets flags: Psywave still rolls before the
            // script reports immunity/Wonder Guard, after successful accuracy.
            if wonder_guard_blocked {
                self.native_move_flag(1);
                let name = if foe_side == Side::Enemy { format!("Foe {def_name}") }
                    else { def_name.clone() };
                self.messages.push(format!("{name} avoided\ndamage with WONDER GUARD!"));
                return None;
            }
            if eff == 0 {
                self.native_move_flag(8);
                self.messages.push(format!("It doesn't affect {def_name}..."));
                return None;
            }
        }
        Some(MatchedDoubleStrike {action:action.clone(),mv:mv.clone(),mv_use,foe_side,target_slot,
            dmg:dmg as u32,eff,hh,ohko_hp,actor_name,def_name,fixed_damage,semi_mult,
            defender,wonder_guard_blocked,ohko_survival,broken_screen})
    }

    pub(super) fn calculate_strike(&mut self,dex:&Pokedex,chart:&TypeChart,matched:MatchedDoubleStrike)->Option<PreparedDoubleStrike> {
        let MatchedDoubleStrike {action,mv,mv_use,foe_side,target_slot,dmg,eff,hh,ohko_hp,
            actor_name,def_name,fixed_damage,semi_mult,defender,wonder_guard_blocked,ohko_survival,broken_screen}=matched;
        let action=&action;let mv=&mv;let effect=move_effect(mv);
        let mut dmg = dmg;
        if fixed_damage.is_none() {
            dmg *= semi_mult.max(1);

            // BattleScript_EffectStomp sets sDMG_MULTIPLIER before damagecalc.
            // Gen3 does not bypass accuracy/evasion or apply this to Body Slam.
            if mv.effect=="EFFECT_FLINCH_MINIMIZE_HIT" && self.battler(foe_side,target_slot).minimized {dmg*=2;}
        }
        // CHARGE (Cmd_damagecalc:1217): an electric strike doubles while the
        // STATUS3_CHARGED_UP timer runs; ENDTURN_CHARGE is what clears it.
        let charged = {
            let a = self.battler(action.side, action.slot);
            a.charge > 0 && mv_use.move_type == "TYPE_ELECTRIC"
        };
        if charged {
            dmg *= 2;
        }
        // Revenge's script matches each nonzero class bucket to the actual
        // target (after Follow Me), including a selected ally.
        if fixed_damage.is_none() && effect==MoveEffect::Revenge {
            let actor=self.battler(action.side,action.slot);
            let target=Some((foe_side,target_slot));
            if actor.took_phys!=0 && actor.physical_source==target
                || actor.took_spec!=0 && actor.special_source==target {
                dmg*=2;
            }
        }
        // Cmd_critcalc adds live-species held-item stages to Focus Energy
        // and the move's critical stage, then clamps to the five-entry table.
        let actor = self.battler(action.side, action.slot);
        let held_crit = match actor.mon.held_behavior() {
            Some("SCOPE_LENS") => 1,
            Some("LUCKY_PUNCH") if actor.mon.species == "CHANSEY" => 2,
            Some("STICK") if actor.mon.species == "FARFETCHD" => 2,
            _ => 0,
        };
        let stage = crit_stage(actor.focus_energy, move_high_crit(&mv.effect))
            .saturating_add(held_crit).min(4);
        // BATTLE_ARMOR/SHELL_ARMOR: gCritMultiplier stays 1
        // (battle_script_commands.c:1196).
        let rampage_no_effect = effect == MoveEffect::Rampage && (eff == 0 || wonder_guard_blocked);
        let crit = fixed_damage.is_none()
            && effect != MoveEffect::SpitUp
            && !abilities::crit_immune(self.battler(foe_side, target_slot).mon.ability.as_deref())
            && crit_rolls(stage, self.rng.next(65536));
        if crit {
            dmg *= 2;

        }
        // REFLECT / LIGHT_SCREEN (physical branch pokemon.c:2543-2548,
        // special :2594-2599) — skipped on a crit, exactly like the ROM's
        // `gCritMultiplier == 1` guard, and read per hit so a first target
        // that falls lifts the doubles grade off the second. With two
        // battlers up on the defending side the shield is worth
        // `2 * (damage / 3)` instead of `/2`: the double-battle grade.
        if !crit {
            // The screen arm sits inside `CalculateBaseDamage`, so it reads
            // the *dynamic* type (`IS_TYPE_PHYSICAL(type)`, pokemon.c:2540 /
            // :2590) — a rain WEATHER_BALL is blocked by LIGHT_SCREEN, a
            // sandstorm one by REFLECT.
            let screened = if is_physical_type(&mv_use) {
                self.reflect[side_index(foe_side)] > 0
            } else {
                self.light_screen[side_index(foe_side)] > 0
            };
            if screened {
                dmg = if self.alive_on(foe_side) == 2 {
                    2 * (dmg / 3)
                } else {
                    (dmg / 2).max(1)
                };
            }
        }
        if hh {
            dmg = dmg * 15 / 10;
        }
        // Hit scripts run critcalc before damagecalc/typecalc, then apply
        // the 100-(Random()%16) spread in adjustnormaldamage. In particular,
        // screens and Helping Hand must be rounded before this final roll.
        if ohko_hp.is_none() && fixed_damage.is_none() && effect != MoveEffect::SpitUp {
            dmg = firered_data::damage_spread(dmg, self.rng.next(16) as u8);
        }
        // The OHKO's number replaces everything the ordinary pipeline built:
        // `Cmd_tryKO` lands the target's whole HP, untouched by screens, the
        // crit grade, weather or Helping Hand.
        let dmg = match ohko_hp {
            Some(hp) => hp as u32,
            None => dmg,
        };
        // setword/dmgtolevel/Counter scripts enter at attackanimation:
        // no critical, spread, STAB, weather, screen or Helping Hand scaling.
        let dmg = fixed_damage.map(u32::from).unwrap_or(dmg);
        let dmg = if effect == MoveEffect::Ohko { dmg } else { dmg.max(1) };
        // adjustnormaldamage/adjustsetdamage draw Focus Band before testing
        // Substitute or whether the hit is lethal. Super Fang has neither
        // adjustment command; OHKO already drew its band in Cmd_tryKO.
        let band_chance = u32::from(self.battler(foe_side, target_slot).mon.held_enigma_param().unwrap_or(10));
        let focus_banded = effect != MoveEffect::HalfTargetHp && effect != MoveEffect::Ohko
            && self.battler(foe_side, target_slot).mon.held_behavior() == Some("FOCUS_BAND")
            && self.rng.next(100) < band_chance;
        if rampage_no_effect {
            self.native_move_flag(if eff==0 {8}else{1});
            if wonder_guard_blocked {self.native_clear_incoming((foe_side,target_slot));}
            self.messages.push(if wonder_guard_blocked {
                let name = if foe_side == Side::Enemy {format!("Foe {def_name}")} else {def_name.clone()};
                format!("{name} avoided\ndamage with WONDER GUARD!")
            } else {format!("It doesn't affect {def_name}...")});
            self.rampage_hit_effect(action, mv, false);
            return None;
        }
        let ohko_result = if effect == MoveEffect::Ohko {
            let defender=if foe_side==Side::Enemy {format!("Foe {def_name}")} else {def_name.clone()};
            Some(match ohko_survival {
                Some(true)=>format!("{defender} ENDURED\nthe hit!"),
                Some(false)=>format!("{defender} hung on\nusing its FOCUS BAND!"),
                None=>"It's a one-hit KO!".into(),
            })
        } else {None};
        let ohko_effectiveness = if effect==MoveEffect::Ohko && ohko_survival.is_some() {
            let target=self.battler(foe_side,target_slot);
            let mut positive=false;let mut negative=false;
            for ty in &defender.type_ids {
                let mut mono=target.mon.clone();mono.type_ids=vec![*ty];
                let eff=chart.effectiveness(dex,mv_use.type_id,&mono);
                positive |= eff>10;negative |= eff<10;
            }
            if positive && !negative {Some("It's super effective!")}
            else if negative && !positive {Some("It's not very effective…")} else {None}
        } else {None};
        Some(PreparedDoubleStrike {
            action: action.clone(), mv: mv.clone(), mv_use, foe_side, target_slot,
            dmg, eff, fixed_damage, actor_name, def_name, ohko_result,
            ohko_effectiveness, focus_banded, critical: crit, broken_screen,
        })
    }

    pub(super) fn shatter_screen(&mut self, wall: ScreenBreak, messages: &mut Vec<String>) -> bool {
        messages.push("The wall shattered!".into());
        if let ScreenBreak::Blocked { flag, message } = wall {
            self.native_move_flag(flag);
            messages.push(message);
            return false;
        }
        true
    }

    pub(super) fn apply_prepared_strike(&mut self,dex:&Pokedex,mut prepared:PreparedDoubleStrike,bell_record:&mut u16)->bool {
        if let Some(wall) = prepared.broken_screen.take() {
            let mut pages = Vec::new();
            let hit = self.shatter_screen(wall, &mut pages);
            self.messages.extend(pages);
            if !hit { return false; }
        }
        let committed=self.commit_strike_hp(prepared);
        if committed.prepared.critical {self.messages.push("A critical hit!".into());}
        self.messages.extend(committed.results.iter().cloned());
        self.finish_strike_effects(dex,committed,bell_record)
    }

    pub(super) fn commit_strike_hp(&mut self, prepared: PreparedDoubleStrike)->CommittedDoubleStrike {
        let action=&prepared.action;let mv=&prepared.mv;let mv_use=&prepared.mv_use;
        let effect=move_effect(mv);let foe_side=prepared.foe_side;let target_slot=prepared.target_slot;
        let dmg=prepared.dmg;let hp_packet=if mv.effect=="EFFECT_PRESENT" {dmg.min(u32::from(u16::MAX)) as u16}else{dmg as u16};let eff=prepared.eff;let fixed_damage=prepared.fixed_damage;
        let focus_banded=prepared.focus_banded;let def_name=&prepared.def_name;
        let ohko_result=prepared.ohko_result.clone();let ohko_effectiveness=prepared.ohko_effectiveness;
        let mut results=Vec::new();
        // A SUBSTITUTE doll soaks the entire hit — the doll loses the HP and
        // the bearer takes nothing, even when the blow exceeds the doll
        // (Cmd_datahpupdate, battle_script_commands.c:1715-1785).
        let sub_dmg = {
            let d = self.battler(foe_side, target_slot);
            (d.sub_hp, d.sub_hp > 0)
        };
        if sub_dmg.1 {
            let broke = sub_dmg.0 <= hp_packet;
            {
                let d = self.battler_mut(foe_side, target_slot);
                d.sub_hp = d.sub_hp.saturating_sub(hp_packet);
            }
            results
                .push(format!("The SUBSTITUTE took damage for {def_name}!"));
            if broke {
                self.battler_mut(foe_side, target_slot).sub_hp = 0;
                results
                    .push(format!("{def_name}'s SUBSTITUTE faded!"));
            }
            if let Some(result)=ohko_result {results.push(result);}
            if let Some(result)=ohko_effectiveness {results.push(result.into());}
            let hp_before=self.battler(foe_side,target_slot).mon.hp;
            self.native_damage_commit(battler_index(foe_side,target_slot), hp_packet, sub_dmg.0.min(hp_packet), None);
            return CommittedDoubleStrike {prepared,hp_before,ko:false,sub_hp:Some(sub_dmg.0),results};
        }
        let hp_before = self.battler(foe_side, target_slot).mon.hp;
        let dmg = if mv.effect == "EFFECT_FALSE_SWIPE" {
            dmg.min(u32::from(hp_before.saturating_sub(1)))
        } else { dmg };
        let mut ko;
        let mut endured_hit=false;
        // `Cmd_datahpupdate`'s physical/special buckets
        // (battle_script_commands.c:1751-1756/:1827/:1841) read the dynamic
        // type — except when `F_DYNAMIC_TYPE_1` is set, which is exactly
        // HIDDEN_POWER, so that one books against the move table's type.
        let mv_class: &MoveData = if matches!(effect, MoveEffect::HiddenPower) {
            mv
        } else {
            &mv_use
        };
        let class_phys = is_physical_type(mv_class);
        {
            let d = self.battler_mut(foe_side, target_slot);
            d.mon.hp = d.mon.hp.saturating_sub(if mv.effect=="EFFECT_PRESENT" {dmg.min(u32::from(u16::MAX)) as u16}else{dmg as u16});
            ko = d.mon.hp == 0;
        }
        // ENDURE (Cmd_setprotectlike's B_MSG_BRACED_ITSELF): the braced
        // battler keeps 1 HP instead of going down.
        if ko && effect != MoveEffect::HalfTargetHp && self.battler(foe_side, target_slot).endured {
            endured_hit = true;
            let d = self.battler_mut(foe_side, target_slot);
            d.mon.hp = 1;
            results
                .push(format!("{def_name} endured the hit!"));
            ko = false;
        }
        // Endure takes precedence over a successful band roll's message.
        if ko && focus_banded {
            endured_hit = true;
            self.battler_mut(foe_side, target_slot).mon.hp = 1;
            results.push("The FOCUS BAND saved it!".into());
            ko = false;
        }
        if dmg > 0 { self.studio_held_hit(foe_side,target_slot); }
        if dmg > 0 {
            self.authored_hit_effects(foe_side, target_slot, AbilityTrigger::DamageTaken, mv_use, class_phys);
            self.authored_hit_effects(action.side, action.slot, AbilityTrigger::DamageDealt, mv_use, class_phys);
        }
        if eff >= 20 && fixed_damage.is_none() {
            results.push("It's super effective!".into());
        } else if eff <= 5 && fixed_damage.is_none() {
            results.push("It's not very effective...".into());
        }
        {
            let d = self.battler_mut(foe_side, target_slot);
            let dealt = hp_before.saturating_sub(d.mon.hp);
            if d.bide_phase>0 {
                // gTakenDmg uses adjusted gBattleMoveDamage, while Counter
                // uses gHpDealt. Preserve unadjusted overkill when no survival
                // clamp applied; substitute returned before either record.
                let tracked = if d.mon.hp == 1 { dmg.min(u32::from(hp_before.saturating_sub(1))) }
                    else { dmg };
                d.bide_stored=d.bide_stored.saturating_add(tracked);
                d.bide_source=Some((action.side,action.slot));
            }
            if class_phys {
                d.took_phys = dealt; d.physical_source = Some((action.side, action.slot));
            } else {
                d.took_spec = dealt; d.special_source = Some((action.side, action.slot));
            }
        }
        if let Some(result)=ohko_result {results.push(result);}
        if let Some(result)=ohko_effectiveness {results.push(result.into());}
        let native_packet = if endured_hit { dmg.min(u32::from(hp_before.saturating_sub(1))) }
            else { dmg }.min(u32::from(u16::MAX)) as u16;
        self.native_damage_commit(battler_index(foe_side,target_slot), native_packet,
            hp_before.saturating_sub(self.battler(foe_side,target_slot).mon.hp), Some(class_phys));
        CommittedDoubleStrike {prepared,hp_before,ko,sub_hp:None,results}
    }

    pub(super) fn finish_strike_effects(&mut self,dex:&Pokedex,hit:CommittedDoubleStrike,bell_record:&mut u16)->bool {
        match hit.prepared.mv.target {
            firered_data::pokedex::TARGET_BOTH => self.spread_secondary_effect(dex, &hit),
            firered_data::pokedex::TARGET_FOES_AND_ALLY => {}
            _ => {
                self.apply_hit_riders(dex,&hit);
                self.apply_hit_script_effects(&hit);
            }
        }
        self.apply_hit_user_hp(&hit);
        self.announce_hit_faint(&hit);
        self.apply_hit_rage(&hit);
        self.apply_hit_contact(dex,&hit);
        self.apply_hit_attacker_item(&hit,bell_record);
        true
    }

    pub(super) fn apply_hit_riders(&mut self,dex:&Pokedex,hit:&CommittedDoubleStrike) {
        let prepared=&hit.prepared;
        let action=&prepared.action;
        let mv=&prepared.mv;
        let mv_use=&prepared.mv_use;
        let foe_side=prepared.foe_side;
        let target_slot=prepared.target_slot;
        let effect=move_effect(mv);
        if effect == MoveEffect::PayDay {
            // seteffectwithchance draws before SetMoveEffect tests Substitute.
            let chance = u32::from(mv.secondary_effect_chance)
                * abilities::secondary_chance_percent(self.battler(action.side, action.slot).mon.ability.as_deref()) / 100;
            if self.rng.next(100) <= chance && hit.sub_hp.is_none() && prepared.eff != 0 {
                if action.side == Side::Player {
                    self.battle_money.scatter(self.battler(action.side, action.slot).mon.level);
                }
                self.messages.push("Coins scattered everywhere!".into());
            }
            return;
        }
        let had_sub=hit.sub_hp.is_some();
        if mv.effect == "EFFECT_SMELLINGSALT" && !had_sub && !hit.ko
            && self.battler(foe_side, target_slot).status == StatusCondition::Paralysis {
            self.battler_mut(foe_side, target_slot).status = StatusCondition::None;
            self.write_status_data(battler_index(foe_side, target_slot));
            self.messages.push(format!("{} was cured of paralysis!", prepared.def_name));
        }
        if matches!(effect, MoveEffect::Thief | MoveEffect::KnockOff) {
            // seteffectwithchance draws before Substitute and HP gates.
            let chance = u32::from(mv.secondary_effect_chance) * abilities::secondary_chance_percent(
                self.battler(action.side, action.slot).mon.ability.as_deref()) / 100;
            if self.rng.next(100) <= chance && !had_sub && (effect == MoveEffect::Thief || !hit.ko) {
                self.transfer_hit_item(action, foe_side, target_slot, mv, effect);
            }
            return;
        }
        // EffectHit applies the user-side certain effect before tryfaintmon
        // and move-end contact hooks, including a lethal hit on the target.
        if effect == MoveEffect::Uproar && prepared.eff != 0 && self.battler(action.side, action.slot).uproar == 0 {
            let turns = 2 + self.rng.next(4) as u8;
            let actor_name = self.prefixed_battler_name(action.side, action.slot);
            let actor = self.battler_mut(action.side, action.slot);
            actor.uproar = turns;
            actor.multiple_turns = true;
            actor.locked_action = Some(action.clone());
            self.messages.push(format!("{actor_name} caused an UPROAR!"));
        }
        self.rampage_hit_effect(action, mv, true);
        self.secondary_status_hit(dex, action, foe_side, target_slot, &mv_use, had_sub);
        if effect==MoveEffect::RapidSpin {self.rapid_spin_free(action.side,action.slot);}
        if mv.name == "BOUNCE" { self.bounce_paralysis(dex, action, foe_side, target_slot, had_sub, mv.secondary_effect_chance); }
        if mv.name == "SKY_ATTACK" { self.secondary_flinch(action, foe_side, target_slot, had_sub, mv.secondary_effect_chance); }
        if let MoveEffect::FlinchHit {chance}=effect {self.secondary_flinch(action,foe_side,target_slot,had_sub,chance);}
        if effect == MoveEffect::FakeOut {self.apply_flinch(action,foe_side,target_slot,had_sub,true);}
    }

    pub(super) fn apply_hit_user_hp(&mut self,hit:&CommittedDoubleStrike) {
        let prepared=&hit.prepared;
        let action=&prepared.action;
        let mv_use=&prepared.mv_use;
        let foe_side=prepared.foe_side;
        let target_slot=prepared.target_slot;
        let hp_before=hit.hp_before;
        let dealt=hit.sub_hp.map_or_else(||hp_before.saturating_sub(self.battler(foe_side,target_slot).mon.hp),
            |sub|u32::from(sub).min(prepared.dmg) as u16);
        self.user_hp_before_target_faint(action,foe_side,target_slot,mv_use,dealt);
    }

    pub(super) fn hit_rage_needed(&self, hit: &CommittedDoubleStrike) -> bool {
        if hit.sub_hp.is_some() {
            return false;
        }
        let prepared = &hit.prepared;
        let foe_side = prepared.foe_side;
        let target_slot = prepared.target_slot;
        let target = self.battler(foe_side, target_slot);
        let dealt = hit.hp_before.saturating_sub(target.mon.hp);
        target.rage
            && target.alive()
            && prepared.action.side != foe_side
            && dealt > 0
            && prepared.mv.power != 0
            && target.stages.attack < 6
    }

    pub(super) fn apply_hit_rage(&mut self, hit: &CommittedDoubleStrike) {
        if !self.hit_rage_needed(hit) {
            return;
        }
        let prepared = &hit.prepared;
        let target = self.battler_mut(prepared.foe_side, prepared.target_slot);
        target.stages.modify(StatKind::Attack, 1);
        self.messages.push(format!("{}'s rage is building!", prepared.def_name));
    }

    pub(super) fn apply_hit_contact(&mut self,dex:&Pokedex,hit:&CommittedDoubleStrike) {
        let prepared=&hit.prepared;
        let action=&prepared.action;
        let mv_use=&prepared.mv_use;
        let foe_side=prepared.foe_side;
        let target_slot=prepared.target_slot;
        let actor_name=&prepared.actor_name;
        let def_name=&prepared.def_name;
        let hp_before=hit.hp_before;
        if hit.sub_hp.is_some() {return;}
        let dealt=hp_before.saturating_sub(self.battler(foe_side,target_slot).mon.hp);
        self.move_end_other_hook(dex,action,foe_side,target_slot,mv_use,u32::from(dealt),actor_name,def_name);
    }

    pub(super) fn apply_hit_attacker_item(&mut self,hit:&CommittedDoubleStrike,bell_record:&mut u16) {
        // Synchronous spread/multihit paths reach the same rule boundary;
        // the live hit already awaited each child before arriving here.
        self.moveend_held_restore_immediate();
        let prepared=&hit.prepared;
        let action=&prepared.action;
        let mv_use=&prepared.mv_use;
        let foe_side=prepared.foe_side;
        let target_slot=prepared.target_slot;
        let actor_name=&prepared.actor_name;
        let hp_before=hit.hp_before;
        let item_dealt=hit.sub_hp.map_or_else(||hp_before.saturating_sub(self.battler(foe_side,target_slot).mon.hp),
            |sub|u32::from(sub).min(prepared.dmg) as u16);
        if *bell_record==0 {*bell_record=item_dealt;}
        let before_item=self.battler(action.side,action.slot).mon.hp;
        let bell=self.battler(action.side,action.slot).mon.held_behavior()==Some("SHELL_BELL");
        if item_dealt>0 {
            self.move_end_attacker_item(action,foe_side,target_slot,mv_use,
                if bell {*bell_record} else {item_dealt},hit.sub_hp.is_none(),actor_name);
        }
        if bell && self.battler(action.side,action.slot).mon.hp>before_item {*bell_record=0;}
    }

    /// EffectHit executes seteffectwithchance before tryfaintmon/moveend.
    pub(super) fn apply_hit_script_effects(&mut self,hit:&CommittedDoubleStrike) {
        let prepared=&hit.prepared;
        let action=&prepared.action;
        let mv=&prepared.mv;
        let foe_side=prepared.foe_side;
        let target_slot=prepared.target_slot;
        let effect=move_effect(mv);
        // A target's Substitute does not suppress AFFECTS_USER effects.
        if hit.sub_hp.is_some() && !matches!(effect,MoveEffect::SelfSpAtkDown2|MoveEffect::SelfAtkDefDown|
            MoveEffect::StatUpHit{..}|MoveEffect::AllStatUpHit|MoveEffect::Recharge) {return;}
        // SHIELD_DUST refuses every secondary rider of an incoming move and
        // SERENE_GRACE doubles the attacker's listed chance
        // (battle_script_commands.c:2132 and :2778).
        let shielded = abilities::blocks_secondary(
            self.battler(foe_side, target_slot).mon.ability.as_deref(),
        );
        let grace = abilities::secondary_chance_percent(
            self.battler(action.side, action.slot).mon.ability.as_deref(),
        );
        let secondary = |b: &mut DoubleBattle, chance: u8| -> bool {
            if shielded {
                return false;
            }
            let chance = (chance as u32 * grace / 100).min(100) as u8;
            secondary_triggers(chance, b.rng.next(65536))
        };
        // Post-hit effect chain (effect-driven resolution).
        match effect {
            MoveEffect::Absorb | MoveEffect::Recoil => {} // Already applied before target faint.
            MoveEffect::StatusHit { .. } | MoveEffect::TriAttack { .. } => {} // Applied before faint/contact hooks above.
            // Multi-hit secondary effects are applied once by the series
            // wrapper, after the last strike (BattleScript_MultiHitEnd).
            MoveEffect::MultiHitStatus { .. } => {}
            MoveEffect::StatDownHit { stat, stages } => {
                if secondary(self, mv.secondary_effect_chance) {
                    self.lower_stage(foe_side, target_slot, stat, stages);
                }
            }
            MoveEffect::FlinchHit { .. } => {} // Applied before faint/contact hooks.
            MoveEffect::TrapHit { chance } => {
                // Cmd_seteffectwithchance still draws before SetMoveEffect's
                // already-wrapped guard. SHIELD DUST's native effect range
                // excludes WRAP, so it does not veto this rider.
                let chance=(chance as u32*grace/100).min(100) as u8;
                if secondary_triggers(chance,self.rng.next(65536)) && self.battler(foe_side,target_slot).bound==0 {
                    let turns = (3 + self.rng.next(4)) as u8;
                    let d = self.battler_mut(foe_side, target_slot);
                    d.bound = turns;
                    d.wrap_move = Some(mv.name.clone());
                    d.bound_by=Some((action.side,action.slot));
                    let name=d.mon.display_name().to_string();
                    self.messages.push(format!("{name} was bound by {}!",self.move_label(&mv.name)));
                }
            }
            MoveEffect::StatUpHit { stat, stages } => {
                if secondary_triggers(mv.secondary_effect_chance, self.rng.next(65536)) {
                    self.apply_stage(action.side, action.slot, stat, stages);
                }
            }
            MoveEffect::AllStatUpHit => {
                if secondary_triggers(mv.secondary_effect_chance, self.rng.next(65536)) {
                    for kind in [
                        StatKind::Attack, StatKind::Defense, StatKind::Speed,
                        StatKind::SpAtk, StatKind::SpDef,
                    ] {
                        self.apply_stage(action.side, action.slot, kind, 1);
                    }
                }
            }
            MoveEffect::SelfSpAtkDown2 => {
                self.apply_stage(action.side, action.slot, StatKind::SpAtk, -2);
            }
            MoveEffect::SelfAtkDefDown => {
                self.apply_stage(action.side, action.slot, StatKind::Attack, -1);
                self.apply_stage(action.side, action.slot, StatKind::Defense, -1);
            }
            MoveEffect::Recharge => {
                let a = self.battler_mut(action.side, action.slot);
                a.recharging = true;
                a.locked_action=Some(action.clone());
            }
            // OHKO's Cmd_tryKO branch already handled Endure and Focus Band.
            _ => {}
        }
    }
}
