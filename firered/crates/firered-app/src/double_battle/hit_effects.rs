//! Hit effects for double battles.

use super::*;

impl DoubleBattle {

    /// Apply a stat-stage delta with cap guards and the classic message.
    pub(super) fn apply_stage(&mut self, side: Side, slot: usize, kind: StatKind, delta: i8) {
        let (label, _) = {
            let b = self.battler(side, slot);
            let stage = match kind {
                StatKind::Attack => b.stages.attack,
                StatKind::Defense => b.stages.defense,
                StatKind::Speed => b.stages.speed,
                StatKind::SpAtk => b.stages.sp_atk,
                StatKind::SpDef => b.stages.sp_def,
                StatKind::Accuracy => b.stages.accuracy,
                StatKind::Evasion => b.stages.evasion,
            };
            let label = match kind {
                StatKind::Attack => "ATTACK",
                StatKind::Defense => "DEFENSE",
                StatKind::Speed => "SPEED",
                StatKind::SpAtk => "SP. ATK",
                StatKind::SpDef => "SP. DEF",
                StatKind::Accuracy => "ACCURACY",
                StatKind::Evasion => "EVASION",
            };
            (label, stage)
        };
        let name = self.battler(side, slot).mon.display_name().to_string();
        let b = self.battler_mut(side, slot);
        let stage_mut = match kind {
            StatKind::Attack => &mut b.stages.attack,
            StatKind::Defense => &mut b.stages.defense,
            StatKind::Speed => &mut b.stages.speed,
            StatKind::SpAtk => &mut b.stages.sp_atk,
            StatKind::SpDef => &mut b.stages.sp_def,
            StatKind::Accuracy => &mut b.stages.accuracy,
            StatKind::Evasion => &mut b.stages.evasion,
        };
        let next = (*stage_mut + delta).clamp(-6, 6);
        if next == *stage_mut {
            self.native_move_flag(1);
            self.messages.push("But it failed!".into());
            return;
        }
        *stage_mut = next;
        let word = match delta {
            2 => "sharply rose!",
            -2 => "sharply fell!",
            1 => "rose!",
            _ => "fell!",
        };
        self.messages
            .push(format!("{name}'s {label} {text}", label = label, text = word));
    }

    /// ABILITYEFFECT_FIELD_SPORT (battle_util.c:2327-2345): the sport flag is
    /// read off *every* battler on the field, so one user weakens the type
    /// for all four.
    pub(super) fn any_sport(&self, electric: bool) -> bool {
        self.player
            .iter()
            .chain(self.enemy.iter())
            .any(|b| if electric { b.mud_sport } else { b.water_sport })
    }

    /// Whether this battler carries a SUBSTITUTE doll (STATUS2_SUBSTITUTE +
    /// a non-zero substituteHP, battle_script_commands.c:1717).
    pub(super) fn has_sub(&self, side: Side, slot: usize) -> bool {
        self.battler(side, slot).sub_hp > 0
    }

    /// The side's PROTECT-family-free stat drop (Cmd_statbuffchange's
    /// mistTimer gate, battle_script_commands.c:6680-6690): MIST blocks
    /// decreases on the shielded side, a SUBSTITUTE doll blocks them on the
    /// battler itself (SetMoveEffect, :2145).
    pub(super) fn lower_stage(
        &mut self,
        side: Side,
        slot: usize,
        kind: StatKind,
        delta: i8,
    ) -> bool {
        if self.mist[side_index(side)] > 0 {
            let name = self.battler(side, slot).mon.display_name().to_string();
            self.messages
                .push(format!("{name} is protected by MIST!"));
            return false;
        }
        if self.has_sub(side, slot) {
            let name = self.battler(side, slot).mon.display_name().to_string();
            self.messages
                .push(format!("{name}'s SUBSTITUTE blocked the stat drop!"));
            return false;
        }
        // CLEAR_BODY / WHITE_SMOKE / HYPER_CUTTER / KEEN_EYE
        // (battle_script_commands.c:6705-6751).
        let guard = {
            let b = self.battler(side, slot);
            let name = b.mon.display_name().to_string();
            match b.mon.ability.as_deref() {
                Some(ability) if abilities::stat_drop_blocked(Some(ability), kind, delta) => {
                    Some(match ability {
                        "KEEN_EYE" | "HYPER_CUTTER" => {
                            format!("{name}'s {ability} prevents {} loss!", stat_label(kind))
                        }
                        _ => format!("{name}'s {ability} prevents stat loss!"),
                    })
                }
                _ => None,
            }
        };
        if let Some(text) = guard {
            self.messages.push(text);
            return false;
        }
        self.apply_stage(side, slot, kind, delta);
        true
    }

    pub(super) fn bounce_paralysis(&mut self, dex: &Pokedex, action: &Action, side: Side, slot: usize,
        had_sub: bool, chance: u8) {
        let chance = chance as u32 * abilities::secondary_chance_percent(
            self.battler(action.side, action.slot).mon.ability.as_deref()) / 100;
        let roll = self.rng.next(100);
        let target = self.battler(side, slot);
        let par = StatusCondition::Paralysis;
        if roll > chance || had_sub || !target.alive() || !target.status.is_none()
            || self.safeguarded(side) || abilities::blocks_secondary(target.mon.ability.as_deref())
            || firered_data::status_immune(dex, target.mon.ability.as_deref(), &target.mon.type_ids, par) { return; }
        let name = target.mon.display_name().to_string();
        self.battler_mut(side, slot).status = par;
        self.messages.push(format!("{name} {}", status_verb(&par)));
        self.record_major_status_visual(side,slot,par);
        self.synchronize_reflect(dex, false, side, slot, action.side, action.slot, &par);
    }

    pub(super) fn secondary_flinch(&mut self, action: &Action, side: Side, slot: usize, had_sub: bool, chance: u8) {
        let chance=chance as u32 * abilities::secondary_chance_percent(
            self.battler(action.side,action.slot).mon.ability.as_deref()) / 100;
        let roll=self.rng.next(100);
        if roll>chance {return;}
        self.apply_flinch(action, side, slot, had_sub, chance>=100);
    }

    // MOVE_EFFECT_CERTAIN skips the chance draw (Fake Out), but retains
    // secondary-effect immunities and the target's turn-order check.
    pub(super) fn apply_flinch(&mut self, action: &Action, side: Side, slot: usize, had_sub: bool, certain: bool) {
        let target=self.battler(side,slot);
        if had_sub || !target.alive()
            || abilities::blocks_secondary(target.mon.ability.as_deref()) {return;}
        if target.flinched {return;}
        if target.mon.ability.as_deref()==Some("INNER_FOCUS") {
            if certain {
                let name=self.prefixed_battler_name(side,slot);
                self.messages.push(format!("{name}'s INNER FOCUS\nprevents flinching!"));
            }
            return;
        }
        if self.target_action_pending(action,side,slot) {self.battler_mut(side,slot).flinched=true;}
    }

    pub(super) fn target_action_pending(&self, action: &Action, side: Side, slot: usize) -> bool {
        let actor_order=self.last_order.iter().position(|i|*i==battler_index(action.side,action.slot)).unwrap_or(4);
        let target_order=self.last_order.iter().position(|i|*i==battler_index(side,slot)).unwrap_or(0);
        target_order>actor_order
    }

    /// SAFEGUARD covers the whole side (SIDE_STATUS_SAFEGUARD is read with
    /// GET_BATTLER_SIDE, battle_script_commands.c:2136 and the status
    /// scripts' `jumpifsideaffecting BS_TARGET, SIDE_STATUS_SAFEGUARD`).
    pub(super) fn safeguarded(&self, side: Side) -> bool {
        self.safeguard[side_index(side)] > 0
    }

    /// The move-end ability hook (ABILITYEFFECT_MOVE_END_OTHER,
    /// battle_script_commands.c / battle_util.c:1967-2083). Runs for the
    /// battler that was just hit, once per target of a sweep:
    ///
    /// 1. **COLOR_CHANGE** (`:1967-1980`): a damaging hit of another type
    ///    retypes the living bearer (except STRUGGLE) — `{def}'s COLOR CHANGE made it the {type}
    ///    type!` (`sText_PkmnChangedTypeWith`).
    /// 2. **ROUGH_SKIN** (`:1982-1996`): every contact hit costs the
    ///    attacker `maxHP / 16` (`sText_PkmnHurtsWith`), no roll.
    /// 3. the **contact family** (`:1997-2083`), all on contact hits and all
    ///    after the target actually took damage: STATIC (`Random() % 3 == 0`,
    ///    paralysis), POISON_POINT (`% 3`, poison), FLAME_BODY (`% 3`, burn),
    ///    EFFECT_SPORE (`% 10`, then a `Random() & 3` re-roll until non-zero
    ///    picking sleep/poison/paralysis), CUTE_CHARM (`% 3`, infatuation —
    ///    requires a living target before the roll, then vetoes genderless
    ///    pairs, existing infatuation and OBLIVIOUS, `:2065-2082`).
    /// EffectRecoil/Absorb update the user before target tryfaintmon and
    /// contact hooks. Their gHpDealt input is actual body or substitute loss.
    pub(super) fn user_hp_before_target_faint(&mut self, action: &Action, target_side: Side,
        target_slot: usize, mv: &MoveData, dealt: u16) {
        let effect=move_effect(mv);
        let recoil=if abilities::ignores_recoil(self.battler(action.side,action.slot).mon.ability.as_deref(),&mv.name) {None}
            else if effect==MoveEffect::Recoil {Some(4)} else if mv.effect=="EFFECT_DOUBLE_EDGE" {Some(3)} else {None};
        let drain=effect==MoveEffect::Absorb;
        if recoil.is_none() && !drain {return;}
        if !self.battler(action.side,action.slot).alive() {return;}
        let ooze=drain && mv.effect!="EFFECT_DREAM_EATER"
            && abilities::liquid_ooze(self.battler(target_side,target_slot).mon.ability.as_deref());
        let amount=(dealt/recoil.unwrap_or(2)).max(1);
        let harmful=recoil.is_some() || ooze;
        if let Some(capture)=&mut self.post_hp_capture {
            let mon=match action.side {Side::Player=>&self.player[action.slot].mon,Side::Enemy=>&self.enemy[action.slot].mon};
            let target=if harmful {mon.hp.saturating_sub(amount)} else {mon.hp.saturating_add(amount).min(mon.max_hp)};
            assert!(capture.is_none());*capture=Some(PostHpPlan {actor:battler_index(action.side,action.slot),start:mon.hp,target,
                kind:PostHpKind::User {action:action.clone(),target_side,target_slot,mv:mv.clone(),dealt},caption:None});
            return;
        }
        let name=self.prefixed_battler_name(action.side,action.slot);
        let target_name=self.prefixed_battler_name(target_side,target_slot);
        if harmful && action.side == Side::Player && mv.name == "STRUGGLE"
            && !self.trainer_id.as_deref().is_some_and(|id| id.starts_with("TOWER_"))
        {
            self.struggle_uses = self.struggle_uses.saturating_add(1);
        }
        let actor=self.battler_mut(action.side,action.slot);let before=actor.mon.hp;
        actor.mon.hp=if harmful {before.saturating_sub(amount)} else {before.saturating_add(amount).min(actor.mon.max_hp)};
        if harmful && actor.bide_phase>0 {
            actor.bide_stored=actor.bide_stored.saturating_add(u32::from(amount));
            actor.bide_source=Some((target_side,target_slot));
        }
        // Recoil has PASSIVE_DAMAGE; Liquid Ooze has only IGNORE_SUBSTITUTE.
        if ooze {
            let lost=before.saturating_sub(actor.mon.hp);
            if is_physical_type(mv) {actor.took_phys=lost;actor.physical_source=Some((target_side,target_slot));}
            else {actor.took_spec=lost;actor.special_source=Some((target_side,target_slot));}
        }
        let faint=harmful && actor.mon.hp==0 && !actor.faint_announced;
        if faint {actor.faint_announced=true;}
        self.messages.push(if recoil.is_some() {format!("{name} is hit\nwith recoil!")}
            else if ooze {"It sucked up the\nLIQUID OOZE!".into()} else {format!("{target_name} had its\nenergy drained!")});
        if faint {self.messages.push(format!("{name} fainted!"));self.record_faint_visual(action.side,action.slot);}
    }

    pub(super) fn commit_rough_skin_hp(&mut self,action:&Action,foe_side:Side,target_slot:usize,_actor_name:&str,_def_name:&str) {
            let actor_name=self.prefixed_battler_name(action.side,action.slot);
            let def_name=self.prefixed_battler_name(foe_side,target_slot);
            let max = self.battler(action.side, action.slot).mon.max_hp;
            let chip = abilities::rough_skin_damage(max);
            let a = self.battler_mut(action.side, action.slot);
            a.mon.hp = a.mon.hp.saturating_sub(chip);
            // RoughSkinActivates ignores Substitute but marks passive damage:
            // gTakenDmg includes the full chip, even on overkill; Counter and
            // Mirror Coat retain their previous physical/special records.
            if a.bide_phase > 0 {
                a.bide_stored = a.bide_stored.saturating_add(u32::from(chip));
                a.bide_source = Some((foe_side, target_slot));
            }
            let down = a.mon.hp == 0;
            self.messages
                .push(format!("{def_name}'s ROUGH SKIN\nhurt {actor_name}!"));
            if down {
                self.battler_mut(action.side, action.slot).faint_announced = true;
                self.messages.push(format!("{actor_name} fainted!"));
                self.record_faint_visual(action.side,action.slot);
            }
    }

    pub(super) fn move_end_other_hook(
        &mut self,
        dex: &Pokedex,
        action: &Action,
        foe_side: Side,
        target_slot: usize,
        mv: &MoveData,
        dmg: u32,
        actor_name: &str,
        def_name: &str,
    ) {
        if dmg == 0 {
            return;
        }
        let (ability, def_types) = {
            let d = self.battler(foe_side, target_slot);
            (d.mon.ability.clone(), d.mon.type_ids.clone())
        };
        // (1) COLOR_CHANGE.
        if self.battler(foe_side, target_slot).alive()
            && mv.name != "STRUGGLE"
            && abilities::color_changes_to(ability.as_deref(), mv.power, mv.type_id, &def_types) {
            let d = self.battler_mut(foe_side, target_slot);
            d.mon.type_ids = vec![mv.type_id];
            self.messages.push(format!(
                "{def_name}'s COLOR CHANGE made it the {} type!",
                mv.move_type.trim_start_matches("TYPE_")
            ));
        }
        let contact = mv.makes_contact;
        let attacker_alive = self.battler(action.side, action.slot).alive();
        // (2) ROUGH_SKIN.
        if contact && attacker_alive && ability.as_deref() == Some("ROUGH_SKIN") {
            if let Some(capture)=&mut self.post_hp_capture {
                let mon=match action.side {Side::Player=>&self.player[action.slot].mon,Side::Enemy=>&self.enemy[action.slot].mon};
                let chip=abilities::rough_skin_damage(mon.max_hp);
                assert!(capture.is_none());*capture=Some(PostHpPlan {actor:battler_index(action.side,action.slot),start:mon.hp,target:mon.hp.saturating_sub(chip),
                    kind:PostHpKind::RoughSkin {action:action.clone(),target_side:foe_side,target_slot,actor_name:actor_name.into(),def_name:def_name.into()},caption:None});
                return;
            }
            self.commit_rough_skin_hp(action,foe_side,target_slot,actor_name,def_name);
        }
        // (3) The contact-status family.
        if !contact || !attacker_alive {
            return;
        }
        // The family only lands on an attacker that isn't statused yet
        // (SetMoveEffect's status branch).
        let fresh = matches!(
            self.battler(action.side, action.slot).status,
            StatusCondition::None
        );
        let st = match ability.as_deref() {
            Some("STATIC") if self.rng.next(3) == 0 => Some(StatusCondition::Paralysis),
            Some("POISON_POINT") if self.rng.next(3) == 0 => Some(StatusCondition::Poison),
            Some("FLAME_BODY") if self.rng.next(3) == 0 => Some(StatusCondition::Burn),
            // EFFECT_SPORE: `Random() % 10 == 0`, then `Random() & 3` until
            // non-zero (1 sleep / 2 poison / 3 → paralysis).
            Some("EFFECT_SPORE") if self.rng.next(10) == 0 => {
                let mut roll = self.rng.next(4);
                while roll == 0 {
                    roll = self.rng.next(4);
                }
                match roll {
                    // Duration is drawn only after SetMoveEffect accepts sleep.
                    1 => Some(StatusCondition::Sleep(0)),
                    2 => Some(StatusCondition::Poison),
                    _ => Some(StatusCondition::Paralysis),
                }
            }
            _ => None,
        };
        if let Some(mut st) = st {
            let actor = self.battler(action.side, action.slot);
            let immune = firered_data::status_immune(dex, actor.mon.ability.as_deref(), &actor.mon.type_ids, st);
            let sleeping = matches!(st, StatusCondition::Sleep(_));
            // Ability status effects bypass Safeguard and Shield Dust, but
            // keep SetMoveEffect's type/ability/existing-status and Uproar gates.
            let uproar_blocks = sleeping && actor.mon.ability.as_deref() != Some("SOUNDPROOF")
                && self.player.iter().chain(self.enemy.iter()).any(|b| b.uproar > 0);
            if fresh && !immune && !uproar_blocks {
                if sleeping {
                    self.cancel_multi_turn(action.side, action.slot);
                    st = StatusCondition::Sleep(firered_data::roll_sleep_duration(self.rng.next(4)));
                }
                self.battler_mut(action.side, action.slot).status = st;
                let source_name = self.prefixed_battler_name(foe_side, target_slot);
                let target_name = self.prefixed_battler_name(action.side, action.slot);
                self.messages.push(Self::ability_status_text(&source_name, ability.as_deref().unwrap(), &target_name, st));
                self.record_major_status_visual(action.side,action.slot,st);
                // MOVEEND_SYNCHRONIZE_ATTACKER follows on-damage abilities.
                // The status source is the struck bearer, even if it fainted;
                // SetMoveEffect then rejects a fainted or immune receiver.
                self.synchronize_reflect(dex, true, action.side, action.slot, foe_side, target_slot, &st);
            }
            return;
        }
        // CUTE_CHARM (battle_util.c:2065-2082).
        if ability.as_deref() == Some("CUTE_CHARM")
            // Native target-HP gate precedes the contact roll. Other contact
            // abilities may still trigger after their bearer has fainted.
            && self.battler(foe_side, target_slot).alive()
            && self.rng.next(3) == 0
            && !abilities::oblivious(
                self.battler(action.side, action.slot).mon.ability.as_deref(),
            )
            && !self.battler(action.side, action.slot).infatuated
        {
            let (a_gender, d_gender) = (
                self.battler(action.side, action.slot).mon.female,
                self.battler(foe_side, target_slot).mon.female,
            );
            if a_gender.is_some() && d_gender.is_some() && a_gender != d_gender {
                let marked=self.battler_mut(action.side,action.slot);
                marked.infatuated=true;marked.infatuated_by=Some((foe_side,target_slot));
                let source_name=self.prefixed_battler_name(foe_side,target_slot);
                let target_name=self.prefixed_battler_name(action.side,action.slot);
                self.messages.push(format!("{source_name}'s CUTE CHARM\ninfatuated {target_name}!"));
                self.record_status_visual(action.side,action.slot,"Status_Infatuation",false);
            }
        }
    }

    /// HitFromAtkAnimation applies seteffectwithchance before tryfaintmon and
    /// move-end contact/item hooks. Roll before SetMoveEffect's rejection gates.
    pub(super) fn record_faint_visual(&mut self,side:Side,slot:usize) {
        self.native_move_fainted(side,slot);
        if let Some(capture)=&mut self.faint_visual_capture {capture.push((self.messages.len().saturating_sub(1),battler_index(side,slot)));}
    }

    pub(super) fn record_status_visual(&mut self,side:Side,slot:usize,label:&'static str,major:bool) {
        if let Some(capture)=&mut self.status_visual_capture {
            let battler=battler_index(side,slot);
            capture.events.push((self.messages.len().saturating_sub(1),StatusVisual {battler,label,major,old_icon:capture.old_icons[battler]}));
        }
    }
    pub(super) fn record_major_status_visual(&mut self,side:Side,slot:usize,status:StatusCondition) {
        let label=match status {
            StatusCondition::Poison=>"Status_Poison",StatusCondition::Burn=>"Status_Burn",
            StatusCondition::Paralysis=>"Status_Paralysis",StatusCondition::Freeze=>"Status_Freeze",
            StatusCondition::Sleep(_)=>"Status_Sleep",_=>return,
        };
        self.record_status_visual(side,slot,label,true);
    }

    pub(super) fn secondary_status_hit(&mut self, dex: &Pokedex, action: &Action, side: Side,
        slot: usize, mv: &MoveData, had_sub: bool) {
        use firered_data::battle::{move_effect, MoveEffect};
        let (mut status, chance) = match move_effect(mv) {
            MoveEffect::StatusHit { status, chance } => (status, chance),
            MoveEffect::TriAttack { chance } => (StatusCondition::None, chance),
            _ => return,
        };
        let percent = u32::from(chance) * abilities::secondary_chance_percent(
            self.battler(action.side, action.slot).mon.ability.as_deref()) / 100;
        if self.rng.next(100) > percent { return; }
        let target = self.battler(side, slot);
        if had_sub || !target.alive() || abilities::blocks_secondary(target.mon.ability.as_deref()) { return; }
        let tri = mv.effect == "EFFECT_TRI_ATTACK";
        // Tri Attack's outer effect is outside Safeguard's range; it first
        // rejects existing status, then rolls burn/freeze/paralysis and recurses.
        if tri {
            if !target.status.is_none() { return; }
            status = match self.rng.next(3) { 0 => StatusCondition::Burn,
                1 => StatusCondition::Freeze, _ => StatusCondition::Paralysis };
        }
        if self.safeguarded(side) { return; }
        let target = self.battler(side, slot);
        let name = self.prefixed_battler_name(side, slot);
        if matches!(status, StatusCondition::Confusion(_)) {
            if target.confusion > 0 || target.mon.ability.as_deref() == Some("OWN_TEMPO") { return; }
            let turns = self.rng.next(4) as u8 + 2;
            self.battler_mut(side, slot).confusion = turns;
            self.messages.push(format!("{name} became\nconfused!"));
            self.record_status_visual(side,slot,"Status_Confusion",false);
            return;
        }
        let immune = firered_data::status_immune(dex, target.mon.ability.as_deref(), &target.mon.type_ids, status);
        if immune {
            // Certain ordinary effects print ability prevention, unlike
            // Tri Attack's recursive SetMoveEffect(FALSE, 0) and type immunity.
            let prevention = match status { StatusCondition::Poison => Some(("IMMUNITY", "poisoning")),
                StatusCondition::Burn => Some(("WATER_VEIL", "burns")),
                StatusCondition::Paralysis => Some(("LIMBER", "paralysis")), _ => None };
            if percent >= 100 && !tri {
                if let Some((ability, effect)) = prevention.filter(|(a, _)| target.mon.ability.as_deref() == Some(*a)) {
                    self.messages.push(format!("{name}'s {}\nprevents {effect}!", ability.replace('_', " ")));
                }
            }
            return;
        }
        if !target.status.is_none() { return; }
        if matches!(status, StatusCondition::Sleep(_)) {
            if target.mon.ability.as_deref() != Some("SOUNDPROOF")
                && self.player.iter().chain(self.enemy.iter()).any(|b| b.uproar > 0) { return; }
            self.cancel_multi_turn(side, slot);
            status = StatusCondition::Sleep(firered_data::roll_sleep_duration(self.rng.next(4)));
        } else if status == StatusCondition::Freeze {
            if self.eff_weather() == 2 { return; }
            self.cancel_multi_turn(side, slot);
        }
        let toxic = mv.effect == "EFFECT_POISON_FANG";
        let target = self.battler_mut(side, slot); target.status = status;
        if toxic { target.toxic = 1; }
        let text = match status {
            StatusCondition::Sleep(_) => format!("{name}\nfell asleep!"),
            StatusCondition::Poison if toxic => format!("{name} is badly\npoisoned!"),
            StatusCondition::Poison => format!("{name}\nwas poisoned!"),
            StatusCondition::Burn => format!("{name} was burned!"),
            StatusCondition::Freeze => format!("{name} was\nfrozen solid!"),
            StatusCondition::Paralysis => format!("{name} is paralyzed!\nIt may be unable to move!"),
            _ => unreachable!(),
        };
        self.messages.push(text);
        self.record_major_status_visual(side,slot,status);
        self.synchronize_reflect(dex, false, side, slot, action.side, action.slot, &status);
    }

    /// MOVEEND_KINGSROCK_SHELLBELL follows contact abilities and Synchronize.
    /// `dealt` is the HP actually removed from the body or substitute.
    pub(super) fn move_end_attacker_item(&mut self, action: &Action, target_side: Side,
        target_slot: usize, mv: &MoveData, dealt: u16, body_damaged: bool, actor_name: &str) {
        if dealt == 0 { return; }
        let item = self.battler(action.side, action.slot).mon.held_behavior().map(str::to_owned);
        match item.as_deref() {
            Some("KINGS_ROCK") if body_damaged => {
                // Native draw precedes the affected-move and target-HP gates;
                // even an unflagged move or a KO spends this draw.
                if self.rng.next(100) < 10 && mv.kings_rock
                    && self.battler(target_side, target_slot).alive()
                    && self.battler(target_side, target_slot).mon.ability.as_deref() != Some("INNER_FOCUS")
                    && !abilities::blocks_secondary(self.battler(target_side, target_slot).mon.ability.as_deref())
                    && self.target_action_pending(action, target_side, target_slot) {
                    self.battler_mut(target_side, target_slot).flinched = true;
                }
            }
            Some("SHELL_BELL") if dealt != u16::MAX
                && (action.side, action.slot) != (target_side, target_slot) => {
                if let Some(capture)=&mut self.post_hp_capture {
                    let mon=match action.side {Side::Player=>&self.player[action.slot].mon,Side::Enemy=>&self.enemy[action.slot].mon};
                    if mon.hp>0 && mon.hp<mon.max_hp {
                        let target=mon.hp.saturating_add((dealt/8).max(1)).min(mon.max_hp);
                        self.script_registers.special[battler_index(target_side,target_slot)].first_damage = 0;
                        assert!(capture.is_none());*capture=Some(PostHpPlan {actor:battler_index(action.side,action.slot),start:mon.hp,target,kind:PostHpKind::ShellBell,
                            caption:Some(format!("{actor_name}'s SHELL BELL\nrestored its HP a little!"))});
                    }
                    return;
                }
                let actor = self.battler_mut(action.side, action.slot);
                if actor.mon.hp > 0 && actor.mon.hp < actor.mon.max_hp {
                    let heal = (dealt / 8).max(1);
                    actor.mon.hp = actor.mon.hp.saturating_add(heal).min(actor.mon.max_hp);
                    self.script_registers.special[battler_index(target_side,target_slot)].first_damage = 0;
                    self.messages.push(format!("{actor_name} regained health with its SHELL BELL!"));
                }
            }
            _ => {}
        }
    }
}
