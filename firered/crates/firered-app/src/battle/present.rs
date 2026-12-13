//! Single move-script host with shared text, PP and animation controllers.
//! Present keeps its chooser outside damage calculation; Conversion2, Mirror
//! Move, direct status and Roar scripts own their distinct command sequences.
use super::*;
use crate::battle_sendout::Controller as SharedController;

#[path = "present/conversion2.rs"]
mod conversion2;
#[path = "present/mirror.rs"]
mod mirror;
#[path = "present/move_animation.rs"]
mod move_animation;
#[path = "present/direct_status.rs"]
mod direct_status;
#[path = "present/accuracy.rs"]
mod accuracy;
#[path = "present/roar.rs"]
mod roar;
#[path = "present/magnitude.rs"]
mod magnitude;
#[path = "present/attack_prefix.rs"]
mod attack_prefix;
pub(super) use direct_status::effect as direct_status_effect;
#[cfg(test)]
#[path = "present/direct_status_tests.rs"]
mod direct_status_tests;

const NO_EFFECT: u8 = 0x29;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    Accuracy,
    AttackString,
    Pp,
    TypeCalc,
    Choice,
    CritCalc,
    DamageCalc,
    DamageType,
    AdjustDamage,
    DamageReady,
    NoEffectAnimation,
    NoEffectPause,
    NoEffectReturn,
    NoEffectCommands,
    MissPause,
    MissString,
    WaitMessage,
    Finish,
}
#[derive(Clone, Debug)]
pub(super) struct Damage {
    pub damage: u16,
    pub animation_damage: i32,
    pub eff_x10: u16,
    pub crit: bool,
    pub band: Option<bool>,
}
#[derive(Clone, Debug)]
enum Controller {
    Idle,
    Print(u16, String),
    WaitPrinter,
    PartyPp(usize, u8),
    HandleMove,
    DoMove(u8),
}
#[derive(Clone)]
pub struct Present {
    context: native_action::ActionContext,
    pc: Pc,
    controllers: [Controller; 2],
    local_exec: u32,
    flags: u8,
    immune: bool,
    miss: Option<u8>,
    counter: u16,
    critical: bool,
    damage: u32,
    enemy_party_pp: [u8; 4],
    conversion2: Option<conversion2::Conversion2>,
    mirror: Option<mirror::Call>,
    animation: move_animation::Animation,
    direct_status: Option<direct_status::Direct>,
    roar: Option<roar::Roar>,
    magnitude: Option<magnitude::Magnitude>,
    attack_prefix: Option<attack_prefix::AttackPrefix>,
}
impl Present {
    pub(super) fn new(b: &Battle, context: native_action::ActionContext) -> Self {
        Self {
            context,
            pc: Pc::Accuracy,
            controllers: [Controller::Idle, Controller::Idle],
            local_exec: 0,
            flags: 0,
            immune: false,
            miss: None,
            counter: 0,
            critical: false,
            damage: 0,
            enemy_party_pp: std::array::from_fn(|i| {
                b.enemy_party_mon().moves.get(i).map_or(0, |(_, pp)| *pp)
            }),
            conversion2: None,
            mirror: None,
            animation: move_animation::Animation::default(),
            direct_status: None,
            roar: None,
            magnitude: None,
            attack_prefix: None,
        }
    }
}
impl Battle {
    fn present_name(&self, player: bool) -> String {
        if player {
            self.player.display_name().to_owned()
        } else {
            self.foe_name()
        }
    }
    pub(super) fn present_accuracy(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        ctx: &mut native_action::ActionContext,
    ) -> Result<(), (u8, u8)> {
        let tutorial =
            self.has_first_battle_tutorial() && ctx.player && self.oak_pages_shown & 2 == 0;
        let result = if tutorial || self.pokedude.is_some() {
            Ok(())
        } else if ctx.protected {
            Err((1, 1))
        } else {
            match self.future_accuracy_gate(dex, ctx.player, &ctx.current) {
                FutureAccuracyGate::Hit => Ok(()),
                FutureAccuracyGate::Miss => Err((0, 1)),
                FutureAccuracyGate::Roll(calc) => {
                    if self.rng.next(100) + 1 <= calc {
                        Ok(())
                    } else {
                        // CheckWonderGuardAndLevitate runs only after an actual
                        // failed Random comparison. JumpIfMoveFailed below also
                        // runs on Protect/semi misses, after this optional check.
                        let flags = 1 | (self.present_type_flags(dex, chart, ctx) & 8);
                        let target = if ctx.target == 0 {
                            &self.player
                        } else {
                            &self.enemy
                        };
                        let kind = if target.ability.as_deref() == Some("WONDER_GUARD") {
                            self.native_last_used_ability =
                                native_action::ability_id(Some("WONDER_GUARD"));
                            ctx.last_used_ability = self.native_last_used_ability;
                            3
                        } else {
                            0
                        };
                        Err((kind, flags))
                    }
                }
            }
        };
        if let Err((_, flags)) = result {
            // Literal JumpIfMoveFailed, not merely CheckWonderGuardAndLevitate:
            // every failed accuracy exit clears the incoming pair immediately.
            self.native_single_clear_incoming(ctx.target);
            self.native_single_move_result(flags);
        } else {
            self.native_single_move_result(0);
        }
        result
    }
    fn present_record_type(&mut self, ctx: &mut native_action::ActionContext, flags: u8) {
        self.native_single_move_result(flags);
        // Cmd_typecalc's matrix immunity only sets bit8. Its explicit Wonder
        // Guard MISSED arm clears both registers; a successful typecalc does
        // not produce an incoming move/type before UPDATE_LAST_MOVES.
        if flags & 1 != 0 {
            self.native_single_clear_incoming(ctx.target);
            self.native_last_used_ability = native_action::ability_id(Some("WONDER_GUARD"));
            ctx.last_used_ability = self.native_last_used_ability;
        }
    }
    fn present_type_flags(
        &self,
        dex: &Pokedex,
        chart: &TypeChart,
        ctx: &native_action::ActionContext,
    ) -> u8 {
        let mut target = if ctx.target == 0 {
            self.player.clone()
        } else {
            self.enemy.clone()
        };
        let foresight = if ctx.target == 0 {
            self.player_foresight
        } else {
            self.enemy_foresight
        };
        if foresight {
            target
                .type_ids
                .retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
        }
        let mv = dex.move_(&ctx.current).expect("Present move");
        let eff = chart.effectiveness(dex, mv.type_id, &target);
        let mut flags = if eff == 0 {
            8
        } else if eff < 10 {
            4
        } else if eff > 10 {
            2
        } else {
            0
        };
        if target.ability.as_deref() == Some("WONDER_GUARD") && eff <= 10 {
            flags |= 1;
        }
        flags
    }
    fn present_choice(
        &mut self,
        ctx: &native_action::ActionContext,
        flags: u8,
    ) -> (u16, u16, u8, bool) {
        let draw = self.rng.next(256);
        let mon = if ctx.target == 0 {
            &self.player
        } else {
            &self.enemy
        };
        let power = if draw < 102 {
            40
        } else if draw < 178 {
            80
        } else if draw < 204 {
            120
        } else {
            0
        };
        let amount = if power == 0 {
            (mon.max_hp / 4).max(1)
        } else {
            0
        };
        let full = power == 0 && mon.hp == mon.max_hp;
        let final_flags = if power == 0 && !full {
            flags & !8
        } else {
            flags
        };
        self.native_single_move_result(final_flags);
        self.present_trace = Some(
            serde_json::json!({"draw":draw,"power":power,"flags":final_flags,
            "target":ctx.target,"actor":usize::from(!ctx.player),"target_not_affected":flags&8!=0,
            "raw_damage":if power==0 {Some(-i32::from(amount))}else {None},
            "branch":if power!=0 {"Damage"}else if full {"FullHp"}else {"Heal"},
            "rng_state":self.rng.state(),"rng_calls":self.rng.calls()}),
        );
        (power, amount, final_flags, full)
    }
    pub(super) fn present_critical(&mut self, player: bool) -> bool {
        let (actor, target, focus) = if player {
            (&self.player, &self.enemy, self.player_focus)
        } else {
            (&self.enemy, &self.player, self.enemy_focus)
        };
        if abilities::crit_immune(target.ability.as_deref()) || self.old_man {
            return false;
        }
        let item = match actor.held_behavior() {
            Some("SCOPE_LENS") => 1,
            Some("LUCKY_PUNCH") if actor.species == "CHANSEY" => 2,
            Some("STICK") if actor.species == "FARFETCHD" => 2,
            _ => 0,
        };
        let stage = crit_stage(focus, false).saturating_add(item).min(4);
        crit_rolls(stage, self.rng.next(65536)) && self.pokedude.is_none()
    }
    fn present_damage_type(
        &self,
        dex: &Pokedex,
        chart: &TypeChart,
        ctx: &native_action::ActionContext,
        mut damage: u32,
    ) -> (u32, u16) {
        let actor = if ctx.player {
            &self.player
        } else {
            &self.enemy
        };
        let mut target = if ctx.target == 0 {
            self.player.clone()
        } else {
            self.enemy.clone()
        };
        if if ctx.target == 0 {
            self.player_foresight
        } else {
            self.enemy_foresight
        } {
            target
                .type_ids
                .retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
        }
        let mv = dex.move_(&ctx.current).unwrap();
        if actor.type_ids.contains(&mv.type_id) {
            damage = damage.wrapping_mul(15) / 10;
        }
        damage = chart.modulate_damage(dex, mv.type_id, &target, damage);
        if damage != 0 {
            // Preserve the ordinary pipeline's owned extension order after
            // native STAB/typecalc. present_base_damage included the native items and abilities.
            damage = firered_data::battle::apply_authored_damage_rules(damage, actor, &target, mv);
            let physical = is_physical(mv);
            let weather = self.eff_weather();
            let percent = firered_data::studio_abilities::damage_percent(
                100, actor, &target, mv, physical, weather,
            );
            let percent = firered_data::studio_items::held_damage_percent(
                percent, actor, &target, mv, physical, weather,
            );
            damage = (u64::from(damage) * u64::from(percent) / 100).min(u64::from(u32::MAX)) as u32;
        }
        (damage, chart.effectiveness(dex, mv.type_id, &target))
    }
    fn present_adjust_damage(
        &mut self,
        ctx: &mut native_action::ActionContext,
        damage: u32,
        eff_x10: u16,
        crit: bool,
    ) {
        let raw_damage = firered_data::damage_spread(damage, self.rng.next(16) as u8);
        let damage = raw_damage.min(u32::from(u16::MAX)) as u16;
        let target = if ctx.target == 0 {
            &self.player
        } else {
            &self.enemy
        };
        let band_chance = u32::from(target.held_enigma_param().unwrap_or(10));
        let band = (target.held_behavior() == Some("FOCUS_BAND")).then(|| self.rng.next(100) < band_chance);
        let sub = if ctx.target == 0 {
            self.player_sub
        } else {
            self.enemy_sub
        };
        let endure = if ctx.target == 0 {
            self.player_endure
        } else {
            self.enemy_endure
        };
        let animation_damage =
            if sub == 0 && (endure || band == Some(true)) && u32::from(target.hp) <= raw_damage {
                i32::from(target.hp.wrapping_sub(1))
            } else {
                raw_damage as i32
            };
        // The shared data owner applies survival and its result text. The
        // animation packet keeps the native signed 32-bit register, including
        // adjustnormaldamage's hp-1 clamp, before the shared u16 HP adapter.
        ctx.present_damage = Some(Damage {
            damage,
            animation_damage,
            eff_x10,
            crit,
            band,
        });
        if let Some(p) = &mut self.present_trace {
            p["animation_damage"] = serde_json::json!(animation_damage);
            p["rng_after_adjust"] = serde_json::json!(self.rng.calls());
        }
    }
    fn present_failure_text(&self, p: &Present) -> (u16, String) {
        let target = p.context.target == 0;
        if p.miss == Some(1) {
            (
                24,
                format!("{}\nprotected itself!", self.present_name(target)),
            )
        } else if p.miss == Some(3) || p.miss.is_none() && p.flags & 1 != 0 {
            (
                26,
                format!(
                    "{} avoided\ndamage with WONDER GUARD!",
                    self.present_name(target)
                ),
            )
        } else if p.flags & 8 != 0 {
            (
                27,
                format!("It doesn't affect\n{}…", self.present_name(target)),
            )
        } else {
            (
                23,
                format!("{}'s\nattack missed!", self.present_name(p.context.player)),
            )
        }
    }
    pub(super) fn eager_present(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        steps: &mut Vec<Step>,
        ctx: &mut native_action::ActionContext,
    ) {
        self.present_trace = None;
        let miss = self.present_accuracy(dex, chart, ctx).err();
        steps.extend(ctx.attack_string(self));
        ctx.pp(self, dex.move_(&ctx.current).unwrap(), false);
        if let Some((kind, flags)) = miss {
            let mut p = Present::new(self, ctx.clone());
            p.flags = flags;
            p.immune = flags & 8 != 0;
            p.miss = Some(kind);
            let (id, text) = self.present_failure_text(&p);
            steps.push(Step::NativeText {
                string_id: id,
                text,
                suffix: Vec::new(),
            });
            return;
        }
        let flags = self.present_type_flags(dex, chart, ctx);
        self.present_record_type(ctx, flags);
        let (power, amount, flags, full) = self.present_choice(ctx, flags);
        if power != 0 {
            ctx.present_power = Some(power);
            let critical = self.present_critical(ctx.player);
            let base = self
                .present_base_damage(ctx.player, power, critical)
                .wrapping_mul(if critical { 2 } else { 1 });
            let (damage, eff) = self.present_damage_type(dex, chart, ctx, base);
            self.present_adjust_damage(ctx, damage, eff, critical);
            if flags & NO_EFFECT != 0 {
                let mut p = Present::new(self, ctx.clone());
                p.flags = flags;
                let (id, text) = self.present_failure_text(&p);
                steps.push(Step::NativeText {
                    string_id: id,
                    text,
                    suffix: Vec::new(),
                });
            } else {
                steps.push(Step::AttackStringComplete);
                dispatch_effect(
                    self,
                    dex,
                    chart,
                    steps,
                    ctx.player,
                    ctx.current.clone(),
                    ctx.entry == native_action::Entry::Replay,
                    None,
                    ctx,
                );
            }
            return;
        }
        let target = ctx.target == 0;
        let name = self.present_name(target);
        if full {
            steps.push(Step::NativeText {
                string_id: 76,
                text: format!("{name}'s\nHP is full!"),
                suffix: Vec::new(),
            });
            return;
        }
        if flags & NO_EFFECT == 0 {
            let mon = if target {
                &mut self.player
            } else {
                &mut self.enemy
            };
            let before = mon.hp;
            mon.hp = mon.hp.wrapping_add(amount).min(mon.max_hp);
            let after = mon.hp;
            if target {
                self.party[0].hp = after;
            } else if let Some(mon) = &mut self.enemy_transform_original {
                mon.hp = after;
            }
            steps.push(Step::HoldHp {
                enemy: !target,
                hp: before,
            });
            steps.push(Step::AnimationDamage(-i32::from(amount)));
            steps.push(Step::CallerAnimation {
                player: ctx.player,
                target: ctx.target,
                move_name: ctx.current.clone(),
            });
            steps.push(Step::ChangeHp {
                enemy: !target,
                before,
                after,
            });
        }
        steps.push(Step::NativeText {
            string_id: 75,
            text: format!("{name} regained\nhealth!"),
            suffix: Vec::new(),
        });
    }
    fn present_exec(&self, p: &Present) -> u32 {
        self.native_sendout
            .as_ref()
            .map_or(p.local_exec, |n| n.owner.state.exec_mask)
    }
    fn present_register(&mut self, p: &mut Present, c: Controller, shared: SharedController) {
        let id = usize::from(!p.context.player);
        assert!(matches!(p.controllers[id], Controller::Idle));
        p.controllers[id] = c;
        if let Some(n) = &mut self.native_sendout {
            n.owner.state.exec_mask |= 1 << id;
            n.owner.state.completed_mask &= !(1 << id);
            n.owner.state.controllers[id] = shared;
        } else {
            p.local_exec |= 1 << id;
        }
    }
    fn present_ack(&mut self, p: &mut Present, id: usize) {
        p.controllers[id] = Controller::Idle;
        if let Some(n) = &mut self.native_sendout {
            n.owner.state.exec_mask &= !(1 << id);
            n.owner.state.completed_mask |= 1 << id;
            n.owner.state.controllers[id] = SharedController::RunCommand;
        } else {
            p.local_exec &= !(1 << id);
        }
    }
    fn present_pp(&mut self, p: &mut Present, dex: &Pokedex) {
        self.present_pp_with_pressure(p, dex, false);
    }
    fn present_pp_with_pressure(&mut self, p: &mut Present, dex: &Pokedex, ignore_pressure: bool) {
        let slot = p.context.current_slot;
        let before = if p.context.player {
            slot.and_then(|i| self.party[0].moves.get(i))
                .map(|(_, v)| *v)
        } else if !self.enemy_transformed {
            slot.and_then(|i| p.enemy_party_pp.get(i)).copied()
        } else {
            None
        };
        p.context
            .pp(self, dex.move_(&p.context.current).unwrap(), ignore_pressure);
        // The command changes BattlePokemon; its emitted permanent party byte
        // is consumed by the ascending controller callback in this same CB1.
        if let Some((slot, before)) = slot.zip(before) {
            let value = if p.context.player {
                self.party[0].moves[slot].1
            } else {
                self.enemy.moves[slot].1
            };
            if value != before {
                if p.context.player {
                    self.party[0].moves[slot].1 = before;
                }
                self.present_register(
                    p,
                    Controller::PartyPp(slot, value),
                    SharedController::SetMonData,
                );
            }
        }
    }
    fn present_script(
        &mut self,
        p: &mut Present,
        dex: &Pokedex,
        chart: &TypeChart,
    ) -> Option<Vec<Step>> {
        if p.roar.is_some() { return self.roar_script(p, dex); }
        if p.magnitude.is_some() { return self.magnitude_script(p, dex, chart); }
        if p.attack_prefix.is_some() { return self.attack_prefix_script(p, dex, chart); }
        if p.direct_status.is_some() {
            return self.direct_status_script(p, dex, chart);
        }
        if p.conversion2.is_some() {
            return self.conversion2_script(p, dex);
        }
        if p.mirror.is_some() {
            return self.single_mirror_script(p, dex);
        }
        if self.present_exec(p) != 0 {
            return None;
        }
        match p.pc {
            Pc::Accuracy => {
                if let Err((kind, flags)) = self.present_accuracy(dex, chart, &mut p.context) {
                    p.miss = Some(kind);
                    p.flags = flags;
                    p.immune = flags & 8 != 0;
                }
                p.pc = Pc::AttackString;
            }
            Pc::AttackString => {
                if p.context.marker
                    & (native_pp::NO_ATTACK_STRING | native_action::ATTACKSTRING_PRINTED)
                    == 0
                {
                    p.context.marker |= native_action::ATTACKSTRING_PRINTED;
                    let text = format!(
                        "{} used\n{}!",
                        self.present_name(p.context.player),
                        self.move_label(&p.context.current)
                    );
                    self.present_register(
                        p,
                        Controller::Print(4, text),
                        SharedController::WaitTextPrinter,
                    );
                }
                p.pc = Pc::Pp;
            }
            Pc::Pp => {
                self.present_pp(p, dex);
                p.pc = if p.miss.is_some() {
                    Pc::MissPause
                } else {
                    Pc::TypeCalc
                };
            }
            Pc::TypeCalc => {
                p.flags = self.present_type_flags(dex, chart, &p.context);
                p.immune = p.flags & 8 != 0;
                self.present_record_type(&mut p.context, p.flags);
                p.pc = Pc::Choice;
            }
            Pc::Choice => {
                let (power, amount, flags, full) = self.present_choice(&p.context, p.flags);
                p.flags = flags;
                if power == 0 {
                    let heal =
                        move_heal::MoveHeal::present(self, &mut p.context, amount, flags, full);
                    return Some(vec![
                        Step::ArmSingleMoveHeal(Box::new(heal)),
                        Step::FinishChosenAction(Box::new(p.context.clone())),
                    ]);
                }
                p.context.present_power = Some(power);
                p.pc = Pc::CritCalc;
            }
            Pc::CritCalc => {
                p.critical = self.present_critical(p.context.player);
                p.pc = Pc::DamageCalc;
            }
            Pc::DamageCalc => {
                p.damage = self
                    .present_base_damage(
                        p.context.player,
                        p.context.present_power.unwrap(),
                        p.critical,
                    )
                    .wrapping_mul(if p.critical { 2 } else { 1 });
                p.pc = Pc::DamageType;
            }
            Pc::DamageType => {
                let (damage, _) = self.present_damage_type(dex, chart, &p.context, p.damage);
                p.damage = damage;
                p.pc = Pc::AdjustDamage;
            }
            Pc::AdjustDamage => {
                let (_, eff) = self.present_damage_type(dex, chart, &p.context, 0);
                self.present_adjust_damage(&mut p.context, p.damage, eff, p.critical);
                p.pc = if p.flags & NO_EFFECT != 0 {
                    Pc::NoEffectAnimation
                } else {
                    Pc::DamageReady
                };
            }
            Pc::DamageReady => {
                // The generic continuation may add survival/contact result
                // bits. Supply this prefix now, never overwrite those later.
                self.native_single_move_result(p.flags);
                let mut steps = vec![Step::AttackStringComplete];
                self.live_strike_execution = true;
                dispatch_effect(
                    self,
                    dex,
                    chart,
                    &mut steps,
                    p.context.player,
                    p.context.current.clone(),
                    p.context.entry == native_action::Entry::Replay,
                    None,
                    &mut p.context,
                );
                self.live_strike_execution = false;
                steps.push(Step::FinishChosenAction(Box::new(p.context.clone())));
                return Some(steps);
            }
            Pc::NoEffectAnimation => {
                p.counter = 0;
                p.pc = Pc::NoEffectPause;
            }
            Pc::NoEffectPause => {
                p.counter += 1;
                if p.counter >= 32 {
                    p.counter = 0;
                    p.pc = Pc::NoEffectReturn;
                }
            }
            Pc::NoEffectReturn => {
                p.pc = Pc::NoEffectCommands;
            }
            // waitanimation/effectivenesssound/hitanimation/waitstate/bar/data/
            // critmessage/waitmessage each dispatch once without a controller.
            Pc::NoEffectCommands => {
                p.counter += 1;
                if p.counter >= 8 {
                    p.counter = 0;
                    p.pc = Pc::MissString;
                }
            }
            Pc::MissPause => {
                p.counter += 1;
                if p.counter >= 32 {
                    p.counter = 0;
                    p.pc = Pc::MissString;
                }
            }
            Pc::MissString => {
                let (id, text) = self.present_failure_text(p);
                self.present_register(
                    p,
                    Controller::Print(id, text),
                    SharedController::WaitTextPrinter,
                );
                p.pc = Pc::WaitMessage;
            }
            Pc::WaitMessage => {
                p.counter += 1;
                if p.counter >= 64 {
                    p.counter = 0;
                    p.pc = Pc::Finish;
                }
            }
            Pc::Finish => {
                self.native_single_move_result(p.flags);
                return Some(vec![Step::FinishChosenAction(Box::new(p.context.clone()))]);
            }
        }
        None
    }
    pub(super) fn tick_present(&mut self, dex: &Pokedex, chart: &TypeChart) -> bool {
        let Some(mut p) = self.single_present.take() else {
            return false;
        };
        self.frame += 1;
        if let Some(steps) = self.present_script(&mut p, dex, chart) {
            self.script.splice(self.script_pos..=self.script_pos, steps);
            self.phase = BattlePhase::Resolving { t: 0 };
            self.apply_step_text();
            return true;
        }
        for id in 0..2 {
            match p.controllers[id].clone() {
                Controller::Idle => {}
                Controller::Print(id, text) => {
                    self.put_native_message(id, text, &[]);
                    p.controllers[usize::from(!p.context.player)] = Controller::WaitPrinter;
                }
                Controller::WaitPrinter => {
                    if let Some(text) = &mut self.native_text {
                        text.controller();
                    }
                    if self.native_text.as_ref().is_some_and(|v| v.complete()) {
                        self.present_ack(&mut p, id);
                    }
                }
                Controller::PartyPp(slot, value) => {
                    if p.context.player {
                        self.party[0].moves[slot].1 = value;
                    } else {
                        p.enemy_party_pp[slot] = value;
                    }
                    self.present_ack(&mut p, id);
                }
                Controller::HandleMove | Controller::DoMove(_) => {
                    self.present_move_controller(&mut p, id)
                }
            }
        }
        if p.conversion2.is_some() || p.direct_status.is_some() || p.roar.is_some() {
            self.present_animation_tail(&mut p);
        }
        self.single_present = Some(p);
        true
    }
    pub(super) fn present_projection(&self) -> Option<serde_json::Value> {
        self.single_present.as_ref().map(|p|{let mut value=serde_json::json!({"pc":format!("{:?}",p.pc),"exec":self.present_exec(p),
            "controllers":p.controllers.iter().map(|v|format!("{v:?}")).collect::<Vec<_>>(),"actor":usize::from(!p.context.player),
            "target":p.context.target,"flags":p.flags,"target_not_affected":p.immune,"counter":p.counter,
            "chosen":p.context.chosen,"current":p.context.current,"slot":p.context.current_slot,"miss_type":p.miss,"enemy_party_pp":p.enemy_party_pp});
            if let Some(c)=&p.conversion2 {value["script"]="Conversion2".into();value["pc"]=c.pc_name().into();value["conversion2"]=c.projection();
                value["counter"]=c.counter().into();value["movie"]=p.animation.movie_name().into();value["sound_timer"]=serde_json::json!(p.animation.sound_timer());
                value["animation_state"]=p.controllers.iter().find_map(|v|if let Controller::DoMove(n)=v{Some(*n)}else{None}).into();
                value["raw_damage"]=0.into();value["power"]=0.into();value["bar"]=serde_json::Value::Null;
                value["physical_pp"]=p.context.current_slot.and_then(|cell|if p.context.player {self.player.moves.get(cell)}else{self.enemy.moves.get(cell)}).map(|(_,pp)|*pp).into();
                value["party_pp"]=p.context.current_slot.and_then(|cell|if p.context.player {self.party[0].moves.get(cell).map(|(_,pp)|*pp)}else{p.enemy_party_pp.get(cell).copied()}).into();
                value["native_chosen"]=p.context.native_chosen.clone().into();value["chosen_slot"]=p.context.chosen_slot.into();
                value["history"]=serde_json::json!({"landed":self.single_history.landed,"resulting":self.single_history.resulting,
                    "source":self.single_history.source,"hit_type":[u16::from(self.player_last_hit_type.unwrap_or(0)),u16::from(self.enemy_last_hit_type.unwrap_or(0))]});
                value["types"]=serde_json::json!([self.player.type_ids,self.enemy.type_ids]);
                value["battle_hp"]=serde_json::json!([self.player.hp,self.enemy.hp]);value["party_hp"]=serde_json::json!([self.party[0].hp,self.enemy_party_mon().hp]);
                value["native_text"]=self.native_text_debug().into();value["rng_state"]=self.rng.state().into();value["rng_calls"]=self.rng.calls().into();
            }
            if let Some(call) = &p.mirror {
                value["script"] = "MirrorMove".into();
                value["pc"] = call.phase().into();
            }
            if let Some(direct) = &p.direct_status {
                value["script"] = "DirectStatus".into();
                value["pc"] = direct.phase().into();
                value["direct_status"] = direct.projection();
                value["movie"] = p.animation.movie_name().into();
            }
            if let Some(roar) = &p.roar {
                value["script"] = "Roar".into();
                value["pc"] = roar.phase().into();
                value["roar"] = roar.projection();
                value["movie"] = p.animation.movie_name().into();
            }
            if let Some(mag) = &p.magnitude {
                value["script"] = "Magnitude".into();
                value["pc"] = mag.phase().into();
                value["magnitude"] = mag.projection();
            }
            if let Some(ap) = &p.attack_prefix {
                value["script"] = "AttackPrefix".into();
                value["pc"] = ap.phase().into();
                value["attack_prefix"] = ap.projection();
            }
            value})
    }
}
