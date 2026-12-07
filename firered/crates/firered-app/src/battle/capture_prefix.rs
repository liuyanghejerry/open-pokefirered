//! Ordinary ThrowBall's original print257 -> global controller ACK ->
//! handleballthrow prefix. The movie/result tail still has its own owner.
use super::*;
use crate::battle_sendout::Controller as SharedController;

#[derive(Clone, Debug)]
pub(super) struct Policy {
    ball: String,
    display: String,
    effect: Option<firered_data::studio_items::Effect>,
    bonus: Option<u8>,
    behavior: String,
    native_item: Option<u16>,
}
impl Policy {
    pub(super) fn new(dex: &Pokedex, ball: &str) -> Box<Self> {
        let item = dex.items().get(ball).expect("admitted physical ball");
        let effect = dex.item_effect(ball).cloned();
        Box::new(Self {
            ball: ball.into(), display: dex.items().display_name(ball).into(),
            bonus: item.ball_bonus, behavior: dex.items().behavior_name(ball).into(),
            native_item: dex.items().index_of(ball)
                .filter(|id| (1..=12).contains(id) && effect.is_none()).map(|id| id as u16),
            effect,
        })
    }
}

#[derive(Clone, Copy, Debug)]
enum Pc { CheckOldMan, CheckPokedude, Used(u16), HandleThrow }
#[derive(Clone, Copy, Debug)]
enum Controller { Idle, Print, Printer }
pub(super) struct Prefix {
    policy: Box<Policy>, pc: Pc, controller: Controller, local_exec: u32,
}

impl Battle {
    pub(super) fn start_capture_prefix(&mut self, policy: Box<Policy>) {
        // After the retained opponent choice and any Focus Punch preparation,
        // at the actual player's admitted UseItem entry, not at Bag selection.
        if !self.single_action_active() {
            self.begin_single_action(0, action_finished::Kind::Item);
        }
        self.native_single_action_actor(0);
        self.clear_player_fury_destiny_grudge();
        // A different controller can still own B_WIN_MSG. Keep its printer
        // until the global barrier permits our printstring command.
        self.phase = BattlePhase::Resolving { t: 0 };
        self.capture_prefix = Some(Box::new(Prefix { policy, pc: Pc::CheckOldMan,
            controller: Controller::Idle, local_exec: 0 }));
    }
    fn capture_prefix_exec(&self, prefix: &Prefix) -> u32 {
        self.native_sendout.as_ref().map_or(prefix.local_exec, |n| n.owner.state.exec_mask)
    }
    fn capture_prefix_print(&mut self, prefix: &mut Prefix) {
        prefix.controller = Controller::Print;
        if let Some(n) = &mut self.native_sendout {
            n.owner.state.exec_mask |= 1;
            n.owner.state.completed_mask &= !1;
            n.owner.state.controllers[0] = SharedController::WaitTextPrinter;
        } else { prefix.local_exec |= 1; }
    }
    fn capture_prefix_ack(&mut self, prefix: &mut Prefix) {
        prefix.controller = Controller::Idle;
        if let Some(n) = &mut self.native_sendout {
            n.owner.state.exec_mask &= !1;
            n.owner.state.completed_mask |= 1;
            n.owner.state.controllers[0] = SharedController::RunCommand;
        } else { prefix.local_exec &= !1; }
    }
    pub(super) fn tick_capture_prefix(&mut self, dex: &Pokedex) -> bool {
        let Some(mut prefix) = self.capture_prefix.take() else { return false; };
        self.frame += 1;
        // BattleMainCB1: script samples the entry exec mask BEFORE the
        // controller pass. A printer ACK cannot dispatch the next opcode in
        // this same callback; every battler's outstanding bit is a barrier.
        if self.capture_prefix_exec(&prefix) == 0 {
            match prefix.pc {
                // ThrowBall starts with two real jumpifbattletype commands.
                // Each consumes its own globally guarded BattleMainCB1 pass.
                Pc::CheckOldMan => {
                    prefix.pc = if self.old_man { Pc::Used(258) } else { Pc::CheckPokedude };
                }
                Pc::CheckPokedude => {
                    prefix.pc = Pc::Used(if self.pokedude.is_some() { 371 } else { 257 });
                }
                Pc::Used(_) => {
                    self.capture_prefix_print(&mut prefix);
                }
                Pc::HandleThrow => {
                    let outcome = self.capture_outcome_for_policy(dex, &prefix.policy);
                    let item=prefix.policy.native_item;
                    let case=match outcome {firered_data::CatchOutcome::Caught=>4,firered_data::CatchOutcome::BrokeOut(n)=>n};
                    self.start_ball_anim_for(dex, prefix.policy.ball, outcome, false, false);
                    if !self.ghost_battle {
                        if item.is_some_and(|item|self.queue_native_capture(item,case)) {
                            // The actual shared sprite/task callbacks own this
                            // throw; never tick/draw the aggregate fallback.
                            self.ball_anim=None;
                        }
                    }
                    return true;
                }
            }
        }
        match prefix.controller {
            Controller::Idle => {},
            Controller::Print => {
                let Pc::Used(id) = prefix.pc else { unreachable!("printstring owns its string ID"); };
                let speaker = match id {
                    258 => "The old man",
                    371 => "The POKé DUDE",
                    _ => &self.player_name,
                };
                self.put_native_message(id, format!("{} used\n{}!", speaker, prefix.policy.display), &[]);
                prefix.pc = Pc::HandleThrow;
                prefix.controller = Controller::Printer;
            }
            Controller::Printer => {
                if let Some(text) = &mut self.native_text { text.controller(); }
                if self.native_text.as_ref().is_some_and(|text| text.complete()) {
                    self.capture_prefix_ack(&mut prefix);
                }
            }
        }
        self.capture_prefix = Some(prefix);
        true
    }
    fn capture_outcome_for_policy(&mut self, dex: &Pokedex, policy: &Policy) -> firered_data::CatchOutcome {
        // Ghost precedence is unchanged; selected-ghost choice/movie ownership
        // remains a separate migration. No Master/stat/random writes here.
        if self.ghost_battle { return firered_data::CatchOutcome::BrokeOut(0); }
        if let Some(item) = policy.native_item { return self.native_ball_outcome(dex, item); }
        // Authored rules retain their admitted item definition across printing.
        let custom = firered_data::studio_items::ball_bonus_with_effect(policy.effect.as_ref(),
            self.enemy.level, self.enemy.type_ids.iter().any(|t| matches!(*t, 6 | 11)),
            self.caught_species.iter().any(|s| s == &self.enemy.species), self.battle_turn as u32);
        let bonus = custom.or(policy.bonus).unwrap_or_else(|| self.conditional_ball_bonus_for(dex, &policy.ball));
        if matches!(policy.effect, Some(firered_data::studio_items::Effect::Ball { guaranteed: true, .. }))
            || (policy.effect.is_none() && policy.behavior == "MASTER_BALL") {
            if policy.effect.is_none() && policy.behavior == "MASTER_BALL" { self.rng.next(65536); }
            return firered_data::CatchOutcome::Caught;
        }
        firered_data::try_capture_with_rng(self.enemy_catch_rate_for(dex), bonus,
            self.enemy.max_hp, self.enemy.hp,
            matches!(self.enemy_status, StatusCondition::Sleep(_) | StatusCondition::Freeze),
            matches!(self.enemy_status, StatusCondition::Poison | StatusCondition::Burn | StatusCondition::Paralysis),
            || self.rng.next(65536))
    }
    #[cfg(test)]
    pub(super) fn finish_capture_prefix_for_test(&mut self, dex: &Pokedex) {
        let chart = TypeChart::load();
        for _ in 0..4096 {
            if self.capture_prefix.is_none() { return; }
            self.update(dex, &chart, &InputState::new());
        }
        panic!("capture prefix did not receive its real printer/controller ACK");
    }
}
