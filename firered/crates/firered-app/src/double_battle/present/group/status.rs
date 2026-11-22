use super::*;

impl DoubleBattle {
    pub(in crate::double_battle) fn group_hit_effect(
        &mut self,
        dex: &Pokedex,
        page: &LiveDoubleStrike,
    ) -> bool {
        if !page
            .native_present
            .as_ref()
            .and_then(|p| p.group.as_ref())
            .is_some_and(|g| g.kind == Kind::Both)
        {
            return false;
        }
        self.spread_secondary_effect(dex, page.committed.as_ref().unwrap());
        true
    }

    pub(in crate::double_battle) fn spread_secondary_effect(
        &mut self,
        dex: &Pokedex,
        hit: &CommittedDoubleStrike,
    ) {
        let prepared = &hit.prepared;
        match move_effect(&prepared.mv) {
            MoveEffect::StatDownHit { stat, stages } => {
                // Cmd_seteffectwithchance rolls before Shield Dust, a
                // fainted target or its Substitute can reject the rider.
                let action = &prepared.action;
                let chance = u32::from(prepared.mv.secondary_effect_chance)
                    * abilities::secondary_chance_percent(
                        self.battler(action.side, action.slot)
                            .mon
                            .ability
                            .as_deref(),
                    )
                    / 100;
                let roll = self.rng.next(100);
                let target = self.battler(prepared.foe_side, prepared.target_slot);
                if roll <= chance
                    && hit.sub_hp.is_none()
                    && target.alive()
                    && !abilities::blocks_secondary(target.mon.ability.as_deref())
                {
                    self.lower_stage(prepared.foe_side, prepared.target_slot, stat, stages);
                }
            }
            MoveEffect::StatusHit { .. } | MoveEffect::FlinchHit { .. } => {
                self.apply_hit_riders(dex, hit)
            }
            _ => {
                self.rng.next(100);
                self.apply_hit_riders(dex, hit);
                self.apply_hit_script_effects(hit);
            }
        }
    }

    pub(super) fn absorbing_group_result(
        &mut self,
        p: &mut Present,
        mv: &MoveData,
    ) -> Option<(u16, String)> {
        let target = self.battler(p.target.0, p.target.1);
        let name = self.prefixed_battler_name(p.target.0, p.target.1);
        let move_name = self.move_label(&mv.name).to_owned();
        let ability = match (target.mon.ability.as_deref(), mv.move_type.as_str()) {
            (Some("WATER_ABSORB"), "TYPE_WATER") => "WATER ABSORB",
            (Some("VOLT_ABSORB"), "TYPE_ELECTRIC") => "VOLT ABSORB",
            (Some("FLASH_FIRE"), "TYPE_FIRE") if target.status != StatusCondition::Freeze => {
                let boosted = target.flash_fire;
                self.battler_mut(p.target.0, p.target.1).flash_fire = true;
                return Some(if boosted {
                    (
                        327,
                        format!("{name}'s FLASH FIRE\nmade {move_name} useless!"),
                    )
                } else {
                    (203, format!("{name}'s FLASH FIRE\nraised its FIRE power!"))
                });
            }
            _ => return None,
        };
        p.flags |= 8;
        Some(if target.mon.hp >= target.mon.max_hp {
            (
                327,
                format!("{name}'s {ability}\nmade {move_name} useless!"),
            )
        } else {
            p.raw_damage = -i32::from((target.mon.max_hp / 4).max(1));
            p.final_hp = target
                .mon
                .hp
                .saturating_add((-p.raw_damage) as u16)
                .min(target.mon.max_hp);
            (197, format!("{name} restored HP\nusing its {ability}!"))
        })
    }

    pub(super) fn group_absorbed(&mut self, p: &mut Present, g: &mut Group, mv: &MoveData) -> bool {
        let Some(text) = self.absorbing_group_result(p, mv) else {
            return false;
        };
        g.wait = 32;
        if p.raw_damage < 0 {
            g.status_caption = Some(text);
            g.command = Command::Drain;
        } else {
            g.caption = Some(text);
            p.pc = Pc::Finish;
            g.command = Command::Shared;
        }
        true
    }

    fn group_status_movie(&self, p: &mut Present, name: &'static str, arg: u16) {
        if !self.anim_on || self.battler(p.target.0, p.target.1).semi_move().is_some() {
            return;
        }
        let target = p.target_id();
        let mut movie = crate::move_anim::MoveAnim::from_label(
            firered_data::move_anims::MoveAnimsDb::shared(),
            name,
            target & 1 == 0,
            target & 1 == 0,
            self.turn,
        )
        .expect("native target animation");
        self.present_bind_movie(&mut movie, p, target, target);
        movie.bind_battle_animation_arg(arg);
        p.animation = Some(movie);
        p.movie = Some(Movie::Special);
        p.register(target, Controller::WaitMovie);
    }

    pub(super) fn group_status_command(
        &mut self,
        _page: &mut LiveDoubleStrike,
        p: &mut Present,
        g: &mut Group,
        dex: &Pokedex,
        chart: &TypeChart,
        mv: &MoveData,
    ) {
        let (side, slot) = p.target;
        let name = self.prefixed_battler_name(side, slot);
        let actor = (p.action.side, p.action.slot);
        let dance = g.kind == Kind::Dance;
        if g.command == Command::StatusApply {
            if dance {
                if self.battler(side, slot).alive() {
                    self.battler_mut(side, slot).confusion = 2 + self.rng.next(4) as u8;
                    self.group_status_movie(p, "Status_Confusion", 0);
                    g.caption = Some((67, format!("{name} became\nconfused!")));
                }
            } else {
                let (kind, delta) =
                    super::super::super::effects::parse_stat_effects(&mv.effect).unwrap()[0];
                let stat = match kind {
                    StatKind::Attack => 1,
                    StatKind::Defense => 2,
                    StatKind::Speed => 3,
                    StatKind::SpAtk => 4,
                    StatKind::SpDef => 5,
                    StatKind::Accuracy => 6,
                    StatKind::Evasion => 7,
                };
                self.group_status_movie(
                    p,
                    "General_StatsChange",
                    if delta == -2 { 45 + stat } else { 21 + stat },
                );
                g.caption = g.status_caption.take();
            }
            p.pc = Pc::Finish;
            g.command = Command::Shared;
            return;
        }
        let target = self.battler(side, slot);
        if dance && p.target == actor {
            p.pc = Pc::Finish;
            g.command = Command::Shared;
            return;
        }
        if !dance && self.soundproof_blocks(side, slot, &mv.name) {
            g.caption = Some((
                306,
                format!("{name}'s SOUNDPROOF\nblocks {}!", self.move_label(&mv.name)),
            ));
        } else if !dance && mv.magic_coat && target.magic_coat {
            self.lose_named_move_pp_to_pressure(actor, p.target, "MAGIC_COAT");
            self.battler_mut(side, slot).magic_coat = false;
            let reflected = self.followme[side_index(side.other())]
                .filter(|&s| self.battler(side.other(), s).alive())
                .map_or(actor, |s| (side.other(), s));
            let user = self.prefixed_battler_name(actor.0, actor.1);
            g.caption = Some((
                190,
                format!(
                    "{user}'s {} was bounced\nback by MAGIC COAT!",
                    self.move_label(&mv.name)
                ),
            ));
            p.action.side = side;
            p.action.slot = slot;
            p.action.target_side = reflected.0;
            p.action.target = reflected.1;
            g.targets[g.index] = reflected;
            g.command = Command::Select;
            return;
        } else if dance && target.mon.ability.as_deref() == Some("OWN_TEMPO") {
            g.caption = Some((202, format!("{name}'s OWN TEMPO\nprevents confusion!")));
        } else if target.sub_hp != 0 {
            p.flags |= 0x20;
            g.caption = Some((13, "But it failed!".into()));
        } else if dance && target.confusion != 0 {
            g.caption = Some((68, format!("{name} is\nalready confused!")));
        } else {
            if !std::mem::take(&mut g.stat_accuracy) {
                self.present_check_accuracy(p, mv, dex, chart);
            }
            if p.miss.is_some() {
                p.pc = Pc::MissPause;
                g.command = Command::Shared;
                return;
            }
            if dance && self.safeguarded(side) {
                g.caption = Some((80, format!("{name}'s party is protected\nby SAFEGUARD!")));
            } else {
                if !dance {
                    let (stat, delta) =
                        super::super::super::effects::parse_stat_effects(&mv.effect).unwrap()[0];
                    let stage = stage_of(&self.battler(side, slot).stages, stat);
                    let before = self.messages.len();
                    self.lower_stage(side, slot, stat, delta);
                    let change = self.messages.split_off(before).into_iter().next();
                    if stage != stage_of(&self.battler(side, slot).stages, stat) {
                        g.status_caption = Some((
                            216,
                            format!("{name}'s {}\nfell!", Self::boost_stat_label(stat)),
                        ));
                    } else {
                        g.caption = change.map(|s| (13, s));
                        g.wait = 32;
                        p.pc = Pc::Finish;
                        g.command = Command::Shared;
                        return;
                    }
                }
                p.pc = Pc::AttackAnimation;
                g.command = Command::Shared;
                return;
            }
        }
        g.wait = 32;
        p.pc = Pc::Finish;
        g.command = Command::Shared;
    }
}
