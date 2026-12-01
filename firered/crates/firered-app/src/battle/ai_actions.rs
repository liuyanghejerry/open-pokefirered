//! Ai actions for single battles and field menus.

use super::*;

impl Battle {

    /// AI_Roaming uses Cmd_get_ability's unknown-target species guess.
    /// Trapping abilities are known immediately; full recorded-ability history
    /// is still a separate missing AI subsystem.
    pub(super) fn roaming_target_ability(&mut self, dex: &Pokedex) -> Option<String> {
        if matches!(self.player.ability.as_deref(),Some("SHADOW_TAG"|"MAGNET_PULL"|"ARENA_TRAP")) {
            return self.player.ability.clone();
        }
        let abilities=&dex.species(&self.player.species)?.abilities;
        let first=abilities.first().filter(|name|name.as_str()!="NONE" && name.as_str()!="ABILITY_NONE");
        let second=abilities.get(1).filter(|name|name.as_str()!="NONE" && name.as_str()!="ABILITY_NONE");
        match (first,second) {
            (Some(a),Some(b))=>Some(if self.rng.next(2)!=0 {a.clone()} else {b.clone()}),
            (Some(a),None)=>Some(a.clone()),
            (None,Some(b))=>Some(b.clone()),
            _=>None,
        }
    }

    pub(super) fn choose_enemy_action(&mut self, dex: &Pokedex, chart: &TypeChart) -> EnemyChoice {
        if let Some(owner)=&mut self.pokedude {
            let tick=owner.inputs[1].tick(owner.course,1,true,0);
            let slot=usize::from(tick.answer.expect("native opponent has zero delay"));
            self.enemy_selected_move_slot=Some(slot);
            return EnemyChoice::Move(self.enemy.moves.get(slot).map(|m|m.0.clone()).unwrap_or_else(||"STRUGGLE".into()));
        }
        if !self.roamer || self.safari || self.locked_action_move(false).is_some() || self.all_moves_unusable(dex,false) {
            return EnemyChoice::Move(self.pick_enemy_move(dex,chart));
        }
        self.ai_damage_rolls(4);
        if let Some(last)=self.player_last_move.clone() {
            if self.player_used_moves.len()<8 {self.player_used_moves.push(last);}
        }
        // Even a restricted, score-zero move executes this script when PP>0.
        // An empty/exhausted slot does not (BattleAI_DoAIProcessing).
        for slot in 0..4 {
            if !self.enemy.moves.get(slot).is_some_and(|(name,pp)| *pp>0 && dex.move_(name).is_some()) {continue;}
            if self.enemy_trapped>0 || self.enemy_locked {continue;}
            if self.roaming_target_ability(dex).as_deref()==Some("SHADOW_TAG") {continue;}
            if self.enemy.ability.as_deref()==Some("LEVITATE") {return EnemyChoice::Run;}
            if self.roaming_target_ability(dex).as_deref()!=Some("ARENA_TRAP") {return EnemyChoice::Run;}
        }
        // AI_Roaming does not adjust scores: choose a legal highest-score slot.
        let winners:Vec<_>=self.enemy.moves.iter().enumerate().filter(|(_, (name,pp))|
            dex.move_(name).is_some_and(|mv| !self.ai_move_limited(name,*pp,mv)))
            .map(|(slot,(name,_))|(slot,name.clone())).collect();
        if winners.is_empty() {return EnemyChoice::Move("STRUGGLE".into());}
        let pick=self.rng.next(winners.len() as u32) as usize;
        self.enemy_selected_move_slot=Some(winners[pick].0);
        EnemyChoice::Move(winners[pick].1.clone())
    }

    /// `AI_TrySwitchOrUseItem` (battle_ai_switch_items.c:358-400): a trainer
    /// mon may spend the turn switching instead of attacking. `ShouldSwitch`
    /// (:302-356) decides, `GetMostSuitableMonToSwitchInto` (:428-544) picks
    /// who comes in. The returning index is a slot of the bench
    /// (`enemy_queue`), i.e. the port's gEnemyParty minus the active mon.
    pub(super) fn try_enemy_switch_slot(&mut self, pokedex: &Pokedex, chart: &TypeChart) -> Option<usize> {
        if !self.is_trainer || self.enemy.hp == 0 || self.locked_action_move(false).is_some() {
            return None;
        }
        self.ai_should_switch(pokedex, chart)
    }

    pub(super) fn try_enemy_switch(&mut self, pokedex: &Pokedex, chart: &TypeChart) -> Option<Step> {
        let slot = self.try_enemy_switch_slot(pokedex, chart)?;
        if self.defer_action_execution { return Some(Step::ExecuteEnemySwitch {slot}); }
        // The controller reloads the original party row on reentry. Transform
        // copies live battle fields only, and MOVE_IS_PERMANENT prevents its
        // temporary moves from writing PP back. Keep the original snapshot
        // (taken after Transform's own PP bill), while preserving live wounds,
        // primary status and held-item changes.
        self.install_enemy_from_queue(slot, true);
        self.switch_in_clear(false, false);
        Some(Step::ShowText(format!(
            "{}, switch out! Come back!\nGo, {}!",
            self.trainer_name, self.enemy.display_name()
        )))
    }

    /// `ShouldSwitch` (battle_ai_switch_items.c:302-356): the five triggering
    /// chains in the script's order, wrapped in the trap/root gate and the
    /// "I still have a super-effective move / my stats are up" vetoes.
    pub(super) fn ai_should_switch(&mut self, pokedex: &Pokedex, chart: &TypeChart) -> Option<usize> {
        // :307-318 — wrapped, escape-prevented, rooted, or pinned by the
        // other side's SHADOW_TAG / ARENA_TRAP. The original AI omits the
        // Flying/Levitate exemption, and checks MAGNET_PULL across the entire
        // field (including the switching mon itself), unlike manual recall.
        if self.enemy_trapped > 0
            || self.enemy_locked
            || self.enemy_ingrain
            || matches!(
                self.player.ability.as_deref(),
                Some("SHADOW_TAG") | Some("ARENA_TRAP")
            )
            || (self.is_type(&self.enemy, self.steel_type_id)
                && [&self.player, &self.enemy].iter()
                    .any(|mon| mon.ability.as_deref() == Some("MAGNET_PULL")))
        {
            return None;
        }
        if self.enemy_queue.is_empty() {
            return None; // :330-336
        }
        // ShouldSwitchIfPerishSong (:17-30): the countdown's last turn.
        if self.perish_song_needs_switch() {
            return self.ai_best_switch_in(pokedex, chart);
        }
        // ShouldSwitchIfWonderGuard (:32-80).
        if self.player.ability.as_deref() == Some("WONDER_GUARD") {
            if !self.ai_has_se_move(pokedex, chart, true) {
                let bench = self.enemy_queue.clone();
                for (i, m) in bench.iter().enumerate() {
                    if self.ai_mon_has_se_move(pokedex, chart, m) && self.rng.next(3) < 2 {
                        return Some(i);
                    }
                }
            }
        }
        // FindMonThatAbsorbsOpponentsMove (:82-144).
        if let Some(slot) = self.ai_switch_to_absorber(pokedex, chart) {
            return Some(slot);
        }
        // ShouldSwitchIfNaturalCure (:146-174).
        if let Some(slot) = self.ai_switch_if_natural_cure(pokedex, chart) {
            return Some(slot);
        }
        // :348-350 — a super-effective move in hand (or a raised stat line)
        // keeps the mon in.
        if self.ai_has_se_move(pokedex, chart, false) || self.ai_stats_raised() {
            return None;
        }
        // FindMonWithFlagsAndSuperEffective (:236-300): the player's last
        // landed move is one this bench mon shrugs off.
        if let Some(slot) = self.ai_switch_on_last_move(pokedex, chart, 0, 2) {
            return Some(slot);
        }
        if let Some(slot) = self.ai_switch_on_last_move(pokedex, chart, 5, 3) {
            return Some(slot);
        }
        None
    }

    /// `HasSuperEffectiveMoveAgainstOpponents` (:176-221) for the active mon.
    /// `no_rng` is the TRUE call from FindMonThatAbsorbsOpponentsMove.
    pub(super) fn ai_has_se_move(&mut self, pokedex: &Pokedex, chart: &TypeChart, no_rng: bool) -> bool {
        let moves = self.enemy.moves.clone();
        for (name, pp) in moves {
            if pp == 0 {
                continue;
            }
            let Some(mv) = pokedex.move_(&name) else { continue };
            if matches!(chart.effectiveness(pokedex, mv.type_id, &self.player), 20 | 40)
                && (no_rng || self.rng.next(10) != 0)
            {
                return true;
            }
        }
        false
    }

    /// Is one of this mon's moves super effective against the player's active?
    pub(super) fn ai_mon_has_se_move(&self, pokedex: &Pokedex, chart: &TypeChart, mon: &Mon) -> bool {
        mon_has_se_move(pokedex, chart, mon, &self.player)
    }

    /// `AreStatsRaised` (:223-234) over the foe's own stat line.
    pub(super) fn ai_stats_raised(&self) -> bool {
        stats_raised(&self.enemy_stages)
    }

    /// `FindMonThatAbsorbsOpponentsMove` (:82-144): the player's last landed
    /// move is Fire/Water/Electric and a bench mon absorbs that type.
    pub(super) fn ai_switch_to_absorber(&mut self, pokedex: &Pokedex, chart: &TypeChart) -> Option<usize> {
        // :88-89 — with a super-effective move in hand this is a 1-in-3 shot.
        if self.ai_has_se_move(pokedex, chart, true) && self.rng.next(3) != 0 {
            return None;
        }
        let Some(mv) = self.player_last_move_data(pokedex) else { return None };
        if mv.power == 0 {
            return None;
        }
        let ability = match mv.move_type.as_str() {
            "TYPE_FIRE" => "FLASH_FIRE",
            "TYPE_WATER" => "WATER_ABSORB",
            "TYPE_ELECTRIC" => "VOLT_ABSORB",
            _ => return None,
        };
        if self.enemy.ability.as_deref() == Some(ability) {
            return None;
        }
        let bench = self.enemy_queue.clone();
        for (i, m) in bench.iter().enumerate() {
            if m.ability.as_deref() == Some(ability) && self.rng.next(2) == 1 {
                return Some(i);
            }
        }
        None
    }

    /// `ShouldSwitchIfNaturalCure` (:146-174).
    pub(super) fn ai_switch_if_natural_cure(&mut self, pokedex: &Pokedex, chart: &TypeChart) -> Option<usize> {
        if !matches!(self.enemy_status, StatusCondition::Sleep(_))
            || self.enemy.ability.as_deref() != Some("NATURAL_CURE")
            || self.enemy.hp < self.enemy.max_hp / 2
        {
            return None;
        }
        // :152-163 — the "nothing worth staying for" draws.
        match self.player_last_move_data(pokedex) {
            None => {
                if self.rng.next(2) == 1 {
                    return self.ai_best_switch_in(pokedex, chart);
                }
            }
            Some(mv) if mv.power == 0 => {
                if self.rng.next(2) == 1 {
                    return self.ai_best_switch_in(pokedex, chart);
                }
            }
            _ => {}
        }
        if let Some(slot) = self.ai_switch_on_last_move(pokedex, chart, 0, 1) {
            return Some(slot);
        }
        if let Some(slot) = self.ai_switch_on_last_move(pokedex, chart, 5, 1) {
            return Some(slot);
        }
        if self.rng.next(2) == 1 {
            return self.ai_best_switch_in(pokedex, chart);
        }
        None
    }

    /// `FindMonWithFlagsAndSuperEffective` (:236-300): look for a bench mon
    /// the player's last landed move can't hurt (`flags` = 0 for "doesn't
    /// affect", 5 for "not very effective") that can hit back super
    /// effectively — one draw of `Random() % modulo` per candidate move.
    pub(super) fn ai_switch_on_last_move(
        &mut self,
        pokedex: &Pokedex,
        chart: &TypeChart,
        flags: u16,
        modulo: u32,
    ) -> Option<usize> {
        let Some(last) = self.player_last_move_data(pokedex) else { return None };
        if last.power == 0 {
            return None;
        }
        let type_id = last.type_id;
        let bench = self.enemy_queue.clone();
        for (i, m) in bench.iter().enumerate() {
            if chart.effectiveness(pokedex, type_id, m) != flags {
                continue;
            }
            for (n, _) in &m.moves {
                let Some(mv) = pokedex.move_(n) else { continue };
                let se = matches!(chart.effectiveness(pokedex, mv.type_id, &self.player), 20 | 40);
                if se && self.rng.next(modulo) == 0 {
                    return Some(i);
                }
            }
        }
        None
    }

    /// `GetMostSuitableMonToSwitchInto` (battle_ai_switch_items.c:428-544) over
    /// the whole queue, with the player's active as the mon to answer.
    pub(super) fn ai_best_switch_in(&mut self, pokedex: &Pokedex, chart: &TypeChart) -> Option<usize> {
        let _ = chart;
        self.choose_enemy_replacement(pokedex)
    }
}
