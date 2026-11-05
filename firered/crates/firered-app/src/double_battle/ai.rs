//! Ai for double battles.

use super::*;

impl DoubleBattle {

    pub(super) fn enemy_action(&mut self, dex: &Pokedex, chart: &TypeChart, slot: usize) -> Action {
        if !self.enemy[slot].alive() {
            return Action {side:Side::Enemy,slot,move_name:"SPLASH".into(),target:0,
                target_side:Side::Enemy,is_item:false,is_switch:false,item:None};
        }
        if let Some(action)=self.enemy[slot].forced_action().cloned() {return action;}
        if self.all_moves_unusable(dex,Side::Enemy,slot) {return self.struggle_action(Side::Enemy,slot);}
        let alive = self.alive_foes(Side::Enemy);
        let target = if alive.len() > 1 {
            let roll = self.rng.next(2) as usize;
            alive.get(roll).copied().unwrap_or(alive[0])
        } else {
            alive.first().copied().unwrap_or(0)
        };
        let moves: Vec<(usize, String, u8)> = self.enemy[slot]
            .mon
            .moves
            .iter()
            .enumerate()
            .filter(|(_, (name,pp))|dex.move_(name).is_some_and(|mv|!self.move_limited(Side::Enemy,slot,name,*pp,mv)))
            .map(|(index,(name,pp))|(index,name.clone(),*pp))
            .collect();
        let jitter = self.rng.next(8);
        let attacker = &self.enemy[slot].mon;
        let mut best: Option<(i32, usize, String, usize)> = None;
        for (position, name, _pp) in &moves {
            let Some(mv) = dex.move_(name) else { continue };
            if mv.power > 0 {
                // Damage scoring on the elected target, with a knockout
                // guarantee bonus (finish the matchup it was pointed at).
                for &t in &[target] {
                    let eff = chart.effectiveness(dex, mv.type_id, &self.player[t].mon);
                    if eff == 0 {
                        continue;
                    }
                    let mut score = mv.power as i32 * eff as i32 / 10;
                    if attacker
                        .type_ids
                        .iter()
                        .any(|&t2| Some(t2) == dex.type_id(&mv.move_type))
                    {
                        score = score * 3 / 2;
                    }
                    // The player's badges boost his Defense here too — the
                    // AI's estimate must see the same stats the hit will.
                    let target = crate::battle::badge_boosted(&self.player[t].mon, true, self.badges);
                    let (dmg, _) = calc_damage_ctx(
                        dex, chart, &self.enemy[slot].mon, &self.enemy[slot].stages,
                        self.enemy[slot].status.clone(), &target,
                        &self.player[t].stages, mv,
                    );
                    if dmg as u32 >= self.player[t].mon.hp as u32 {
                        score += 200;
                    }
                    score += jitter as i32;
                    if best.as_ref().map(|(s, _, _, _)| score > *s).unwrap_or(true) {
                        best = Some((score, *position, name.clone(), t));
                    }
                }
                continue;
            }
            let mut score = 0i32;
            if mv.target_user {
                score = 20; // self-boost on a fresh board
            } else {
                // Status move only pays when the target is clean.
                if matches!(self.player[target].status, StatusCondition::None) {
                    score = 40;
                }
            }
            score += jitter as i32;
            if best.as_ref().map(|(s, _, _, _)| score > *s).unwrap_or(true) {
                best = Some((score, *position, name.clone(), target));
            }
        }
        let (selected, move_name, target) = best
            .map(|(_, index, n, t)| (Some(index), n, t))
            .unwrap_or_else(|| {
                let selected = moves.first().map(|(index,_,_)|*index);
                let n = moves.first().map(|(_,n,_)|n.clone()).unwrap_or_else(|| "STRUGGLE".to_string());
                (selected, n, target)
            });
        self.controller_move_slots[battler_index(Side::Enemy,slot)] = selected;
        Action {
            side: Side::Enemy,
            slot,
            move_name,
            target,
            target_side: Side::Enemy.other(),
            is_switch: false,
            is_item: false,
            item: None,
        }
    }

    /// `AI_TrySwitchOrUseItem`'s switch half (battle_ai_switch_items.c:358-394):
    /// `ShouldSwitch` coming back TRUE turns into
    /// `BtlController_EmitTwoReturnValues(1, B_ACTION_SWITCH, 0)`, which this
    /// engine frames as an action carrying the chosen bench row in `target`.
    pub(super) fn enemy_switch_action(&mut self, slot: usize, bench_index: usize) -> Action {
        let party_slot = self.enemy_bench_slots[bench_index];
        self.enemy_ai_choice[slot] = party_slot;
        self.enemy_switch_pending[slot] = party_slot;
        Action {
            side: Side::Enemy,
            slot,
            move_name: String::new(),
            target: usize::from(party_slot),
            // Original party ID, not a mutable bench offset.
            target_side: Side::Enemy,
            is_switch: true,
            is_item: false,
            item: None,
        }
    }

    /// The rows that can be brought in at all (:330-343): alive, and not the
    /// row the partner already picked for this turn (`i == *(gBattleStruct->
    /// monToSwitchIntoId + battlerIn2)` :337-338) — the port's bench is
    /// exactly the party minus the two mons on the field.
    pub(super) fn switch_candidates(&self, reserved: Option<usize>) -> Vec<usize> {
        let mut candidates: Vec<_> = (0..self.enemy_bench.len())
            .filter(|&i| self.enemy_bench[i].hp > 0 && !self.enemy_bench[i].is_egg && Some(i) != reserved)
            .collect();
        candidates.sort_by_key(|&i| self.enemy_bench_slots[i]);
        candidates
    }

    /// `ShouldSwitch` (battle_ai_switch_items.c:302-356) for the foe in
    /// `slot`: the trap/root gate, the "anything left to send in" count, the
    /// four triggering chains in the script's order, then the vetoes. `reserved`
    /// is the bench row the partner claimed this turn. Returns the bench row
    /// to bring in.
    pub(super) fn enemy_should_switch(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        reserved: Option<usize>,
    ) -> Option<usize> {
        if self.enemy[slot].forced_action().is_some() {return None;}
        // ShouldSwitch: opposing Shadow Tag / Arena Trap, but field-wide
        // Magnet Pull for Steel types, including allies and the switching mon.
        // Preserve the original AI's missing Flying/Levitate exemption.
        if self.enemy[slot].bound > 0
            || self.enemy[slot].trapped
            || self.enemy[slot].rooted
            || self.player.iter().any(|b| {
                matches!(
                    b.mon.ability.as_deref(),
                    Some("SHADOW_TAG") | Some("ARENA_TRAP")
                )
            })
            || (dex.type_id("TYPE_STEEL").is_some_and(|t| self.enemy[slot].mon.type_ids.contains(&t))
                && self.player.iter().chain(self.enemy.iter())
                    .any(|b| b.mon.ability.as_deref() == Some("MAGNET_PULL")))
        {
            return None;
        }
        let cands = self.switch_candidates(reserved);
        if cands.is_empty() {
            return None; // :342-343
        }
        // ShouldSwitchIfPerishSong (:17-30): the countdown's last turn.
        if self.enemy[slot].perish == 1 {
            return self.pick_switch_in(dex, slot);
        }
        // ShouldSwitchIfWonderGuard (:32-80) answers FALSE outright in a
        // double battle (:39-40), so the chain skips it here.
        // FindMonThatAbsorbsOpponentsMove (:82-144).
        if let Some(i) = self.ai_absorb_pick(dex, chart, slot, &cands) {
            return Some(i);
        }
        // ShouldSwitchIfNaturalCure (:146-174).
        if let Some(i) = self.ai_natural_cure_pick(dex, chart, slot, &cands) {
            return Some(i);
        }
        // :349-351 — a super-effective move in hand (either foe counts) or a
        // raised stat line keeps the mon in.
        if self.ai_has_se_move(dex, chart, slot, false)
            || crate::battle::stats_raised(&self.enemy[slot].stages)
        {
            return None;
        }
        // FindMonWithFlagsAndSuperEffective (:236-300): a bench mon the move
        // that last landed on this battler can't hurt, that can hit back.
        if let Some(i) = self.ai_flags_pick(dex, chart, slot, &cands, 0, 2) {
            return Some(i);
        }
        self.ai_flags_pick(dex, chart, slot, &cands, 5, 3)
    }

    /// `HasSuperEffectiveMoveAgainstOpponents` (:176-221) for the active
    /// mon: doubles walks both player battlers and skips the absent ones, the
    /// left one measured with `noRng || Random() % 10`, the right one the
    /// same.
    pub(super) fn ai_has_se_move(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        no_rng: bool,
    ) -> bool {
        let moves = self.enemy[slot].mon.moves.clone();
        let foes: Vec<Mon> = self
            .player
            .iter()
            .filter(|b| b.alive())
            .map(|b| b.mon.clone())
            .collect();
        for foe in &foes {
            for (name, pp) in &moves {
                if *pp == 0 {
                    continue;
                }
                let Some(mv) = dex.move_(name) else { continue };
                if matches!(chart.effectiveness(dex, mv.type_id, foe), 20 | 40)
                    && (no_rng || self.rng.next(10) != 0)
                {
                    return true;
                }
            }
        }
        false
    }

    /// `FindMonThatAbsorbsOpponentsMove` (:82-144): Fire/Water/Electric last
    /// landed on this battler and a bench mon's ability eats that type.
    pub(super) fn ai_absorb_pick(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        cands: &[usize],
    ) -> Option<usize> {
        // :88-89 — with a super-effective move in hand this is a 1-in-3 shot.
        if self.ai_has_se_move(dex, chart, slot, true) && self.rng.next(3) != 0 {
            return None;
        }
        // :89-93 — nothing landed yet, or the last thing that landed had no
        // power to absorb.
        let mv = dex.move_(self.enemy[slot].last_hit_move.as_deref()?)?;
        if mv.power == 0 {
            return None;
        }
        let ability = match mv.move_type.as_str() {
            "TYPE_FIRE" => "FLASH_FIRE",
            "TYPE_WATER" => "WATER_ABSORB",
            "TYPE_ELECTRIC" => "VOLT_ABSORB",
            _ => return None,
        };
        if self.enemy[slot].mon.ability.as_deref() == Some(ability) {
            return None; // :115-116
        }
        for &i in cands {
            if self.enemy_bench[i].ability.as_deref() == Some(ability) && self.rng.next(2) == 1 {
                return Some(i);
            }
        }
        None
    }

    /// `ShouldSwitchIfNaturalCure` (:146-174).
    pub(super) fn ai_natural_cure_pick(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        cands: &[usize],
    ) -> Option<usize> {
        if !matches!(self.enemy[slot].status, StatusCondition::Sleep(_))
            || self.enemy[slot].mon.ability.as_deref() != Some("NATURAL_CURE")
            || self.enemy[slot].mon.hp < self.enemy[slot].mon.max_hp / 2
        {
            return None;
        }
        // :152-163 — the "nothing worth staying for" draws, on the last move
        // that landed on this battler.
        let power = self.enemy[slot]
            .last_hit_move
            .clone()
            .and_then(|n| dex.move_(&n).map(|m| m.power));
        if power.is_none() && self.rng.next(2) == 1 {
            return self.pick_switch_in(dex, slot);
        }
        if power.unwrap_or(0) == 0 && self.rng.next(2) == 1 {
            return self.pick_switch_in(dex, slot);
        }
        if let Some(i) = self.ai_flags_pick(dex, chart, slot, cands, 0, 1) {
            return Some(i);
        }
        if let Some(i) = self.ai_flags_pick(dex, chart, slot, cands, 5, 1) {
            return Some(i);
        }
        if self.rng.next(2) == 1 {
            return self.pick_switch_in(dex, slot);
        }
        None
    }

    /// `FindMonWithFlagsAndSuperEffective` (:236-300): a bench mon the move
    /// that last landed on this battler can't hurt (`flags` = 0 for "doesn't
    /// affect", 5 for "not very effective") and that hits back super
    /// effectively — one `Random() % modulo` per super-effective move. The
    /// return blow is measured against the battler that threw that move
    /// (:283, `battlerIn1 = gLastHitBy[gActiveBattler]`), not the whole side.
    pub(super) fn ai_flags_pick(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        cands: &[usize],
        flags: u16,
        modulo: u32,
    ) -> Option<usize> {
        let mv = dex.move_(self.enemy[slot].last_hit_move.as_deref()?)?;
        if mv.power == 0 {
            return None; // :245-248
        }
        let (side, who) = self.enemy[slot].last_hit_by.clone()?;
        let foe = self.battler(side, who).mon.clone();
        let type_id = mv.type_id;
        for &i in cands {
            if chart.effectiveness(dex, type_id, &self.enemy_bench[i]) != flags {
                continue;
            }
            let moves = self.enemy_bench[i].moves.clone();
            for (n, _) in &moves {
                let Some(m) = dex.move_(n) else { continue };
                let se = matches!(chart.effectiveness(dex, m.type_id, &foe), 20 | 40);
                if se && self.rng.next(modulo) == 0 {
                    return Some(i);
                }
            }
        }
        None
    }
}
