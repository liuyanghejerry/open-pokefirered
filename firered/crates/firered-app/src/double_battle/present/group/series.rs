use super::*;

impl DoubleBattle {
    /// Beat Up reads party order, permanent species and status, including the
    /// two active slots. An active Transform must not lend its copied stats.
    fn beat_member(&self, side: Side, index: usize) -> Option<Mon> {
        let active = match side {
            Side::Player => self.slot_party_index.iter().position(|&i| i == index),
            Side::Enemy => self
                .enemy_party_slots
                .iter()
                .position(|&i| usize::from(i) == index),
        };
        if let Some(slot) = active {
            if !self.native_absent[battler_index(side, slot)] {
                return Some(self.battler(side, slot).outgoing_party_mon());
            }
        }
        match side {
            Side::Player => self.player_party.get(index).cloned(),
            Side::Enemy => self
                .enemy_bench_slots
                .iter()
                .position(|&i| usize::from(i) == index)
                .and_then(|i| self.enemy_bench.get(i))
                .cloned(),
        }
    }

    fn next_beat_member(
        &self,
        p: &Present,
        cursor: &mut usize,
        mv: &MoveData,
        dex: &Pokedex,
    ) -> Option<(String, u32)> {
        let target = &self.battler(p.target.0, p.target.1).mon;
        if target.hp == 0 {
            return None;
        }
        let helping = self.battler(p.action.side, p.action.slot).helping_hand;
        while *cursor < 6 {
            let index = *cursor;
            *cursor += 1;
            let Some(mon) = self.beat_member(p.action.side, index) else {
                continue;
            };
            let Some(damage) =
                firered_data::battle::beat_up_damage(dex, &mon, target, mv.power, helping)
            else {
                continue;
            };
            let prefix = if p.action.side == Side::Enemy {
                "Foe "
            } else {
                ""
            };
            return Some((format!("{prefix}{}'s attack!", mon.display_name()), damage));
        }
        None
    }

    pub(in crate::double_battle) fn plan_double_beat_up(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &Action,
        mv: &MoveData,
    ) {
        let Some(target) = self.pick_target(action, mv) else {
            return;
        };
        let mut p = Present::new(self, action, target, true, true);
        self.present_check_accuracy(&mut p, mv, dex, chart);
        if p.miss.is_some() {
            self.messages.push(self.present_failure(&p).1);
            self.present_move_end_target(&p);
            return;
        }
        let mut cursor = 0;
        let mut hits = 0;
        let mut bell = 0;
        while let Some((text, damage)) = self.next_beat_member(&p, &mut cursor, mv, dex) {
            self.native_target_pass(action, target, mv.type_id);
            self.messages.push(text);
            p.flags = 0;
            p.eff = 10;
            p.critical = self.present_critical(&p, mv);
            p.damage = damage * if p.critical { 2 } else { 1 };
            self.present_adjust(&mut p);
            let hit = self.present_prepared(&p, mv);
            self.queue_move_animation(action, target.0, target.1, mv);
            self.apply_prepared_strike(dex, hit, &mut bell);
            self.present_move_end_target(&p);
            self.commit_native_move_pass();
            hits += 1;
        }
        if hits == 0 {
            self.native_but_it_failed();
        }
    }

    pub(super) fn group_series_command(
        &mut self,
        page: &mut LiveDoubleStrike,
        p: &mut Present,
        g: &mut Group,
        dex: &Pokedex,
        mv: &MoveData,
    ) {
        match g.command {
            Command::Member => {
                self.group_begin_target(p, mv, g.targets[0]);
                if let Some((name, damage)) = self.next_beat_member(p, &mut g.member, mv, dex) {
                    p.damage = damage;
                    p.eff = 10;
                    p.print(163, name);
                    g.command = Command::BeatDamage;
                } else {
                    if g.landed == 0 {
                        p.flags |= 0x20;
                        g.caption = Some((13, "But it failed!".into()));
                    }
                    g.command = Command::End;
                }
            }
            Command::BeatDamage => {
                p.critical = self.present_critical(p, mv);
                if p.critical {
                    p.damage *= 2;
                }
                p.band = g.band;
                self.present_adjust(p);
                g.band |= p.band;
                p.pc = Pc::AttackAnimation;
                g.command = Command::Shared;
            }
            Command::BetweenHits => {
                p.print(304, String::new());
                g.wait = 1;
                g.command = Command::AfterBlank;
            }
            Command::AfterBlank => {
                page.phase = if matches!(g.kind, Kind::Ground | Kind::Magnitude) {
                    DoubleStrikePhase::Faint
                } else {
                    DoubleStrikePhase::SynchronizeTarget
                };
                g.command = Command::Shared;
            }
            Command::MultiSummary => {
                g.command = Command::MultiCount;
                if let Some(hit) = &page.committed {
                    if let Some(result) = hit.results.get(page.result_cursor) {
                        p.print(13, result.clone());
                        page.result_cursor += 1;
                        g.wait = 64;
                        g.command = Command::MultiSummary;
                    }
                }
            }
            Command::MultiCount => {
                if g.landed != 0
                    && p.flags & NO_EFFECT == 0
                    && self.battler(p.action.side, p.action.slot).alive()
                {
                    p.print(34, format!("Hit {} time(s)!", g.landed));
                    g.wait = 64;
                }
                g.command = Command::MultiEffect;
            }
            Command::MultiEffect => {
                let before = self.begin_live_post_stage();
                self.synchronize_capture = Some(Vec::new());
                self.multi_hit_effect(
                    dex,
                    &p.action,
                    mv,
                    p.target.0,
                    p.target.1,
                    g.landed != 0 && p.flags & NO_EFFECT == 0,
                );
                page.synchronize_target = self.synchronize_capture.take().unwrap();
                let next = if page.committed.is_some() {
                    DoubleStrikePhase::Faint
                } else {
                    DoubleStrikePhase::AfterHit
                };
                self.finish_live_post_stage(page, before, next);
                g.command = Command::End;
            }
            _ => unreachable!(),
        }
    }

    pub(in crate::double_battle::present) fn group_after_critical(
        p: &mut Present,
    ) -> DoubleStrikePhase {
        if let Some(g) = &mut p.group {
            if matches!(g.kind, Kind::Multi | Kind::TripleKick) {
                g.command = Command::BetweenHits;
                return DoubleStrikePhase::NativePresent;
            }
        }
        DoubleStrikePhase::ResultRegister
    }

    pub(in crate::double_battle::present) fn group_after_result(
        p: &mut Present,
    ) -> DoubleStrikePhase {
        match &mut p.group {
            Some(g) if matches!(g.kind, Kind::Ground | Kind::Magnitude) => {
                g.command = Command::BetweenHits;
                DoubleStrikePhase::NativePresent
            }
            Some(g) if matches!(g.kind, Kind::Explosion | Kind::BeatUp) => DoubleStrikePhase::Faint,
            _ => DoubleStrikePhase::Effects,
        }
    }

    pub(in crate::double_battle) fn multi_final_faint(page: &LiveDoubleStrike) -> bool {
        page.native_present
            .as_ref()
            .and_then(|p| p.group.as_ref())
            .is_some_and(|g| {
                matches!(g.kind, Kind::Multi | Kind::TripleKick) && g.command == Command::End
            })
    }

    pub(super) fn return_series_pass(
        &mut self,
        page: &mut LiveDoubleStrike,
        dex: &Pokedex,
    ) -> bool {
        let p = page.native_present.as_mut().unwrap();
        let g = p.group.as_mut().unwrap();
        if g.command == Command::End
            || !matches!(g.kind, Kind::Multi | Kind::TripleKick | Kind::BeatUp)
        {
            return false;
        }
        if p.pc != Pc::DamageTail {
            // A miss on the first ordinary accuracy check exits through MoveEnd.
            // Triple Kick's accuracy command is inside its counter loop.
            if g.kind == Kind::TripleKick || g.kind == Kind::Multi && g.hits != 0 {
                g.command = Command::MultiEffect;
                page.phase = DoubleStrikePhase::NativePresent;
                return true;
            }
            return false;
        }
        g.landed += 1;
        let actor = self.battler(p.action.side, p.action.slot);
        let user_alive = actor.alive();
        let awake = !matches!(actor.status, StatusCondition::Sleep(_)) || p.chosen == "SLEEP_TALK";
        let target_alive = self.battler(p.target.0, p.target.1).alive();
        self.commit_native_move_pass();
        if g.kind == Kind::BeatUp {
            g.command = if target_alive {
                Command::Member
            } else {
                Command::End
            };
        } else if !user_alive
            || !awake
            || !target_alive
            || p.flags & 0x40 != 0
            || g.landed >= g.hits
        {
            g.command = Command::MultiSummary;
        } else {
            let triple = g.kind == Kind::TripleKick;
            let target = p.target;
            let mv = dex.move_(&p.action.move_name).unwrap();
            self.group_begin_target(p, mv, target);
            p.group.as_mut().unwrap().command = if triple {
                Command::Accuracy
            } else {
                Command::Critical
            };
        }
        page.hp_bar = None;
        page.result_cursor = 0;
        page.phase = DoubleStrikePhase::NativePresent;
        true
    }

    pub(in crate::double_battle) fn triple_final_faint(page: &LiveDoubleStrike) -> bool {
        page.native_present
            .as_ref()
            .and_then(|p| p.group.as_ref())
            .is_some_and(|g| g.kind == Kind::TripleKick && g.command == Command::End)
    }
}
