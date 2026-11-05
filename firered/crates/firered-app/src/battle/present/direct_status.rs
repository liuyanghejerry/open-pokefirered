//! data/battle_scripts_1.s: EffectSleep/Poison/Toxic/Paralyze/WillOWisp/Yawn.
//! Each script keeps its original check order. Major statuses share
//! SetMoveEffect; Yawn sets drowsiness and leaves sleep to the end-turn owner.
use super::{
    native_action, native_pp, Battle, Controller, Pokedex, Present, SharedController,
    StatusCondition, Step, TypeChart, NO_EFFECT,
};
use crate::battle::status_effect::Effect;

#[cfg(test)]
#[path = "yawn_original_tests.rs"]
mod yawn_original_tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::battle) enum Kind {
    Major(Effect),
    Yawn,
}
impl From<Effect> for Kind {
    fn from(effect: Effect) -> Self {
        Self::Major(effect)
    }
}
impl Kind {
    fn major(self) -> Option<Effect> {
        match self {
            Self::Major(effect) => Some(effect),
            Self::Yawn => None,
        }
    }
}

pub(in crate::battle) fn effect(mv: &firered_data::MoveData) -> Option<Kind> {
    if mv.effect == "EFFECT_YAWN" {
        return Some(Kind::Yawn);
    }
    Some(Kind::Major(match mv.effect.as_str() {
        "EFFECT_SLEEP" => Effect::Sleep,
        "EFFECT_POISON" => Effect::Poison,
        "EFFECT_TOXIC" => Effect::Toxic,
        "EFFECT_BURN" | "EFFECT_WILL_O_WISP" => Effect::Burn,
        "EFFECT_PARALYZE" => Effect::Paralysis,
        _ => return None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Mon;

    #[test]
    fn cant_make_asleep_command_scans_battler_zero_first_without_hp_gate() {
        let dex = Pokedex::shared();
        let chart = TypeChart::load();
        for player in [true, false] {
            let mut b = Battle::new_trainer(
                dex,
                vec![Mon::new(dex, "ALAKAZAM", 30, &["HYPNOSIS"])],
                vec![Mon::new(dex, "PORYGON", 30, &["HYPNOSIS"])],
                "TRAINER".into(),
                0,
            );
            b.player_uproar = 2;
            b.enemy_uproar = 2;
            b.player.hp = 0;
            b.player.ability = Some("INSOMNIA".into());
            b.enemy.ability = Some("INSOMNIA".into());
            let ctx = native_action::ActionContext::selected(&b, player, "HYPNOSIS".into(), false);
            let mut p = Present::direct_status(&b, ctx, Effect::Sleep);
            let before = (b.rng.state(), b.rng.calls());
            let result = b.direct_status_check(&mut p, dex, &chart, Check::CantSleep);
            assert!(
                matches!(result, Some(Failure::Message(id)) if id == if player {118} else {117})
            );
            assert_eq!(before, (b.rng.state(), b.rng.calls()));
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Check {
    Ability(&'static str, u16),
    Substitute,
    Status(u32, u16),
    AnyStatus,
    Type(&'static str),
    CantSleep,
    TypeCalc,
    NoEffect,
    Accuracy,
    AccuracyNoCalc,
    YawnSleep,
    SetYawn,
    Safeguard,
}

// Each entry is one original opcode, including the separate ordinary/toxic
// poison tests. A shared predicate list must not reorder competing failures.
fn checks(kind: Kind) -> &'static [Check] {
    use Check::*;
    if kind == Kind::Yawn {
        return &[
            Ability("VITAL_SPIRIT", 311),
            Ability("INSOMNIA", 311),
            Substitute,
            Safeguard,
            AccuracyNoCalc,
            YawnSleep,
            SetYawn,
        ];
    }
    match kind.major().unwrap() {
        Effect::Sleep => &[
            Substitute,
            Status(7, 37),
            CantSleep,
            AnyStatus,
            Accuracy,
            Safeguard,
        ],
        Effect::Poison => &[
            Ability("IMMUNITY", 201),
            Substitute,
            Status(8, 43),
            Status(128, 43),
            Type("TYPE_POISON"),
            Type("TYPE_STEEL"),
            AnyStatus,
            Accuracy,
            Safeguard,
        ],
        Effect::Toxic => &[
            Ability("IMMUNITY", 201),
            Substitute,
            Status(8, 43),
            Status(128, 43),
            AnyStatus,
            Type("TYPE_POISON"),
            Type("TYPE_STEEL"),
            Accuracy,
            Safeguard,
        ],
        Effect::Burn => &[
            Substitute,
            Status(16, 348),
            Type("TYPE_FIRE"),
            Ability("WATER_VEIL", 305),
            AnyStatus,
            Accuracy,
            Safeguard,
        ],
        Effect::Paralysis => &[
            Ability("LIMBER", 199),
            Substitute,
            TypeCalc,
            NoEffect,
            Status(64, 58),
            AnyStatus,
            Accuracy,
            Safeguard,
        ],
        _ => unreachable!("only direct major-status scripts"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    AttackString,
    Pp,
    Check,
    AttackAnimation,
    AnimationPause,
    AnimationReturn,
    WaitAnimation,
    DrowsyCaption,
    DrowsyWait,
    SetEffect,
    Primary,
    ResultMessage,
    ResultWait,
    AbilityCopy,
    AbilityChooser,
    AbilityCall,
    AbsorbPp,
    AbsorbAttackString,
    Pause,
    SetFlags,
    Caption,
    WaitMessage,
    Return,
    GotoMoveEnd,
    Finish,
}

#[derive(Clone, Copy, Debug)]
enum Failure {
    Failed,
    NotAffected,
    Message(u16),
    Ability(u16),
    FlashFire(u16),
    Safeguard,
}
impl Failure {
    fn pause(self) -> u16 {
        if matches!(self, Self::Message(43)) {
            64
        } else {
            32
        }
    }
    fn flags(self) -> u8 {
        match self {
            Self::Failed => 32,
            Self::NotAffected => 8,
            _ => 0,
        }
    }
}

#[derive(Clone)]
pub(super) struct Direct {
    kind: Kind,
    pc: Pc,
    check: usize,
    wait: u16,
    failure: Option<Failure>,
    result_printed: bool,
}
impl Direct {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            pc: Pc::AttackString,
            check: 0,
            wait: 0,
            failure: None,
            result_printed: false,
        }
    }
    pub(super) fn phase(&self) -> String {
        format!("{:?}", self.pc)
    }
    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({"kind":format!("{:?}",self.kind),"effect": self.kind.major().map(|e|e as u8), "check": self.check,
            "wait": self.wait, "failure": self.failure.map(|f|format!("{f:?}"))})
    }
    fn after_primary(&self) -> Pc {
        if matches!(
            self.kind,
            Kind::Major(Effect::Poison | Effect::Toxic | Effect::Paralysis)
        ) {
            Pc::ResultMessage
        } else {
            Pc::GotoMoveEnd
        }
    }
}

impl Present {
    pub(in crate::battle) fn direct_status(
        b: &Battle,
        context: native_action::ActionContext,
        kind: impl Into<Kind>,
    ) -> Self {
        let mut p = Self::new(b, context);
        p.flags = b.single_move_registers.result;
        p.miss = p.context.protected.then_some(1);
        p.direct_status = Some(Direct::new(kind.into()));
        p
    }
}

impl Battle {
    fn direct_status_check(
        &mut self,
        p: &mut Present,
        dex: &Pokedex,
        chart: &TypeChart,
        check: Check,
    ) -> Option<Failure> {
        let target = p.context.target;
        let (mon, status, toxic, sub, safeguard) = if target == 0 {
            (
                &self.player,
                self.player_status,
                self.player_toxic_turns,
                self.player_sub,
                self.player_safeguard,
            )
        } else {
            (
                &self.enemy,
                self.enemy_status,
                self.enemy_toxic_turns,
                self.enemy_sub,
                self.enemy_safeguard,
            )
        };
        // STATUS1_ANY is 0xff, excluding the toxic counter. Counter-only raw
        // states reach SetMoveEffect, whose full status1 check rejects them.
        let status1 = match status {
            StatusCondition::Sleep(n) => u32::from(n & 7),
            StatusCondition::Poison if toxic != 0 => 128,
            StatusCondition::Poison => 8,
            StatusCondition::Burn => 16,
            StatusCondition::Freeze => 32,
            StatusCondition::Paralysis => 64,
            _ => 0,
        };
        match check {
            Check::Ability(guard, id) if mon.ability.as_deref() == Some(guard) => {
                self.native_last_used_ability = native_action::ability_id(Some(guard));
                p.context.last_used_ability = self.native_last_used_ability;
                Some(Failure::Ability(id))
            }
            Check::Substitute if sub != 0 && mon.hp != 0 => Some(Failure::Failed),
            Check::Status(mask, id) if status1 & mask != 0 => Some(Failure::Message(id)),
            Check::AnyStatus if status1 != 0 => Some(Failure::Failed),
            Check::Type(kind) if dex.type_id(kind).is_some_and(|t| mon.type_ids.contains(&t)) => {
                Some(Failure::NotAffected)
            }
            Check::CantSleep | Check::YawnSleep => {
                // The command chooses the destination supplied by its script:
                // direct sleep prints a specific reason, Yawn uses ButItFailed.
                let reject = |id| {
                    if matches!(check, Check::YawnSleep) {
                        Failure::Failed
                    } else {
                        Failure::Message(id)
                    }
                };
                if mon.ability.as_deref() != Some("SOUNDPROOF") {
                    let uproar = [self.player_uproar, self.enemy_uproar]
                        .iter()
                        .position(|n| *n != 0);
                    if let Some(id) = uproar {
                        return Some(reject(if id == target { 117 } else { 118 }));
                    }
                }
                if matches!(mon.ability.as_deref(), Some("INSOMNIA" | "VITAL_SPIRIT")) {
                    self.native_last_used_ability =
                        native_action::ability_id(mon.ability.as_deref());
                    p.context.last_used_ability = self.native_last_used_ability;
                    Some(reject(119))
                } else {
                    None
                }
            }
            Check::TypeCalc => {
                self.direct_status_typecalc(p, dex, chart);
                None
            }
            Check::NoEffect if p.flags & NO_EFFECT != 0 => Some(Failure::Failed),
            Check::AccuracyNoCalc => {
                (!self.present_no_calc_accuracy(p)).then_some(Failure::Failed)
            }
            Check::SetYawn => {
                let ticks = if target == 0 {
                    &mut self.player_yawn
                } else {
                    &mut self.enemy_yawn
                };
                if *ticks != 0 || status1 != 0 {
                    Some(Failure::Failed)
                } else {
                    *ticks = 2;
                    None
                }
            }
            Check::Accuracy => {
                let ability = mon.ability.clone();
                // The first-battle and Pokédude gates precede even Protect.
                let tutorial = self.has_first_battle_tutorial()
                    && p.context.player
                    && self.oak_pages_shown & 2 == 0;
                let hit = if tutorial || self.is_pokedude() {
                    true
                } else if p.context.protected {
                    false
                } else {
                    self.future_accuracy_hits(dex, p.context.player, &p.context.current)
                };
                if hit && p.flags & NO_EFFECT == 0 {
                    // JumpIfMoveFailed calls ABILITYEFFECT_ABSORBING only on
                    // a hit. Gen III Flash Fire includes power-zero Fire;
                    // Volt/Water Absorb require power and do not stop status.
                    let mv = dex.move_(&p.context.current).unwrap();
                    self.native_last_used_ability = native_action::ability_id(ability.as_deref());
                    p.context.last_used_ability = self.native_last_used_ability;
                    if mv.move_type == "TYPE_FIRE"
                        && ability.as_deref() == Some("FLASH_FIRE")
                        && status != StatusCondition::Freeze
                    {
                        let boosted = if target == 0 {
                            &mut self.player_flash_fire
                        } else {
                            &mut self.enemy_flash_fire
                        };
                        let id = if *boosted { 311 } else { 203 };
                        *boosted = true;
                        Some(Failure::FlashFire(id))
                    } else {
                        None
                    }
                } else {
                    p.miss = Some(if p.context.protected { 1 } else { 0 });
                    p.flags |= 1;
                    self.native_single_move_result(p.flags);
                    self.native_single_clear_incoming(target);
                    Some(Failure::Failed)
                }
            }
            Check::Safeguard if safeguard != 0 => Some(Failure::Safeguard),
            _ => None,
        }
    }

    fn direct_status_typecalc(&mut self, p: &mut Present, dex: &Pokedex, chart: &TypeChart) {
        let mv = dex.move_(&p.context.current).unwrap();
        let kind = if self.single_move_registers.dynamic_type == 0 {
            mv.type_id
        } else {
            self.single_move_registers.dynamic_type & 0x3f
        };
        let actor = if p.context.player {
            &self.player
        } else {
            &self.enemy
        };
        let mut damage = self.single_move_registers.damage;
        if actor.type_ids.contains(&kind) {
            damage = damage.wrapping_mul(15) / 10;
        }
        let mut target = if p.context.target == 0 {
            self.player.clone()
        } else {
            self.enemy.clone()
        };
        if target.ability.as_deref() == Some("LEVITATE")
            && dex.type_name(kind) == Some("TYPE_GROUND")
        {
            p.flags |= 9;
            p.miss = Some(2);
            self.native_single_clear_incoming(p.context.target);
            self.native_last_used_ability = native_action::ability_id(Some("LEVITATE"));
            p.context.last_used_ability = self.native_last_used_ability;
        } else {
            let foresight = if p.context.target == 0 {
                self.player_foresight
            } else {
                self.enemy_foresight
            };
            if foresight && matches!(dex.type_name(kind), Some("TYPE_NORMAL" | "TYPE_FIGHTING")) {
                target
                    .type_ids
                    .retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
            }
            // Absorb abilities belong to accuracy's JumpIfMoveFailed, not this table.
            // Power-zero moves never set effectiveness flags or Wonder Guard.
            target.ability = None;
            damage = chart.modulate_damage_signed(dex, kind, &target, damage);
            if chart.effectiveness(dex, kind, &target) == 0 {
                p.flags = (p.flags | 8) & !6;
            }
        }
        p.immune = p.flags & 8 != 0;
        self.single_passive_hp_packet(damage);
        self.native_single_move_result(p.flags);
    }

    fn direct_status_result(&self, p: &Present) -> Option<(u16, String)> {
        if p.flags & 1 != 0 && (p.flags & 8 == 0 || p.miss.unwrap_or(0) > 2) {
            return Some(self.present_failure_text(p));
        }
        if p.flags & 8 != 0 {
            Some((
                27,
                format!(
                    "It doesn't affect\n{}…",
                    self.present_name(p.context.target == 0)
                ),
            ))
        } else if p.flags & 32 != 0 {
            Some((229, "But it failed!".into()))
        } else {
            None
        }
    }

    fn direct_status_caption(&self, p: &Present, failure: Failure) -> (u16, String) {
        let target = p.context.target == 0;
        let name = self.present_name(target);
        let mon = if target { &self.player } else { &self.enemy };
        let ability = mon.ability.as_deref().unwrap_or("NONE").replace('_', " ");
        let id = match failure {
            Failure::Message(id) | Failure::Ability(id) | Failure::FlashFire(id) => id,
            Failure::Safeguard => 80,
            _ => return self.direct_status_result(p).expect("failure flag set"),
        };
        let text = match id {
            37 => format!("{name} is\nalready asleep!"),
            43 => format!("{name} is already\npoisoned."),
            58 => format!("{name} is\nalready paralyzed!"),
            348 => format!("{name} already\nhas a burn."),
            80 => format!("{name}'s party is protected\nby SAFEGUARD!"),
            117 => format!("But {name} can't\nsleep in an UPROAR!"),
            118 => format!("But the UPROAR kept\n{name} awake!"),
            119 => format!("{name} stayed awake\nusing its {ability}!"),
            203 => format!("{name}'s {ability}\nraised its FIRE power!"),
            311 => format!(
                "{name}'s {ability}\nmade {} ineffective!",
                self.move_label(&p.context.current)
            ),
            199 | 201 | 305 => format!(
                "{name}'s {ability}\nprevents {}!",
                match id {
                    199 => "paralysis",
                    201 => "poisoning",
                    _ => "burns",
                }
            ),
            _ => unreachable!(),
        };
        (id, text)
    }

    pub(in crate::battle) fn eager_direct_status(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        steps: &mut Vec<Step>,
        ctx: &mut native_action::ActionContext,
        kind: Kind,
    ) {
        steps.extend(ctx.attack_string(self));
        ctx.pp(self, dex.move_(&ctx.current).unwrap(), false);
        let mut p = Present::direct_status(self, ctx.clone(), kind);
        for &check in checks(kind) {
            if let Some(failure) = self.direct_status_check(&mut p, dex, chart, check) {
                p.flags |= failure.flags();
                self.native_single_move_result(p.flags);
                if matches!(failure, Failure::Safeguard) {
                    self.native_single_move_skip(true);
                }
                if matches!(failure, Failure::FlashFire(_)) && !p.context.not_first_strike {
                    p.context.pp_executed = false;
                    p.context
                        .pp(self, dex.move_(&p.context.current).unwrap(), false);
                }
                let (string_id, text) = self.direct_status_caption(&p, failure);
                steps.push(Step::NativeText {
                    string_id,
                    text,
                    suffix: Vec::new(),
                });
                *ctx = p.context;
                return;
            }
        }
        if p.flags & NO_EFFECT == 0 {
            steps.push(Step::AnimationDamage(0));
            steps.push(Step::CallerAnimation {
                player: ctx.player,
                target: ctx.target,
                move_name: ctx.current.clone(),
            });
        }
        if let Some(effect) = kind.major() {
            let change = self.apply_single_major_status(effect, true, false, false, false);
            self.single_status_planned(change, steps);
        } else {
            steps.push(Step::NativeText {
                string_id: 182,
                text: self.yawn_caption(&p),
                suffix: Vec::new(),
            });
        }
        *ctx = p.context;
    }

    fn yawn_caption(&self, p: &Present) -> String {
        format!(
            "{} made\n{} drowsy!",
            self.present_name(p.context.player),
            self.present_name(p.context.target == 0)
        )
    }

    pub(super) fn direct_status_script(
        &mut self,
        p: &mut Present,
        dex: &Pokedex,
        chart: &TypeChart,
    ) -> Option<Vec<Step>> {
        if self.present_exec(p) != 0 {
            return None;
        }
        let mut d = p.direct_status.take().unwrap();
        let mut next = None;
        match d.pc {
            Pc::AttackString => {
                if p.context.marker
                    & (native_pp::NO_ATTACK_STRING | native_action::ATTACKSTRING_PRINTED)
                    == 0
                {
                    p.context.marker |= native_action::ATTACKSTRING_PRINTED;
                    self.present_register(
                        p,
                        Controller::Print(
                            4,
                            format!(
                                "{} used\n{}!",
                                self.present_name(p.context.player),
                                self.move_label(&p.context.current)
                            ),
                        ),
                        SharedController::WaitTextPrinter,
                    );
                }
                d.pc = Pc::Pp;
            }
            Pc::Pp => {
                self.present_pp(p, dex);
                d.pc = Pc::Check;
            }
            Pc::Check => {
                if let Some(failure) =
                    self.direct_status_check(p, dex, chart, checks(d.kind)[d.check])
                {
                    d.failure = Some(failure);
                    d.pc = match failure {
                        Failure::Ability(_) => Pc::AbilityCopy,
                        Failure::FlashFire(_) if !p.context.not_first_strike => Pc::AbsorbPp,
                        Failure::FlashFire(_) => Pc::AbsorbAttackString,
                        _ => Pc::Pause,
                    };
                } else {
                    d.check += 1;
                    if d.check == checks(d.kind).len() {
                        d.pc = Pc::AttackAnimation;
                    }
                }
            }
            Pc::AttackAnimation => {
                if self.anim_on && p.flags & NO_EFFECT == 0 {
                    self.present_register(
                        p,
                        Controller::HandleMove,
                        SharedController::MoveAnimation,
                    );
                    d.pc = Pc::WaitAnimation;
                } else {
                    d.pc = Pc::AnimationPause;
                }
            }
            Pc::AnimationPause => {
                d.wait += 1;
                if d.wait == 32 {
                    d.wait = 0;
                    d.pc = Pc::AnimationReturn;
                }
            }
            Pc::AnimationReturn => d.pc = Pc::WaitAnimation,
            Pc::WaitAnimation => {
                d.pc = if d.kind == Kind::Yawn {
                    Pc::DrowsyCaption
                } else {
                    Pc::SetEffect
                }
            }
            Pc::DrowsyCaption => {
                self.present_register(
                    p,
                    Controller::Print(182, self.yawn_caption(p)),
                    SharedController::WaitTextPrinter,
                );
                d.pc = Pc::DrowsyWait;
            }
            Pc::DrowsyWait => {
                d.wait += 1;
                if d.wait == 64 {
                    d.wait = 0;
                    d.pc = Pc::GotoMoveEnd;
                }
            }
            Pc::SetEffect => d.pc = Pc::Primary,
            Pc::Primary => {
                let change = self.apply_single_major_status(
                    d.kind.major().unwrap(),
                    true,
                    false,
                    false,
                    false,
                );
                d.pc = d.after_primary();
                let mut steps = Vec::new();
                self.queue_single_status(change, true, &mut steps);
                if !steps.is_empty() {
                    next = Some(steps);
                }
            }
            Pc::ResultMessage => {
                p.flags = self.single_move_registers.result;
                if let Some((id, text)) = self.direct_status_result(p) {
                    self.present_register(
                        p,
                        Controller::Print(id, text),
                        SharedController::WaitTextPrinter,
                    );
                    d.result_printed = true;
                }
                d.pc = Pc::ResultWait;
            }
            Pc::ResultWait => {
                if d.result_printed {
                    d.wait += 1;
                }
                if !d.result_printed || d.wait == 64 {
                    d.wait = 0;
                    d.pc = Pc::GotoMoveEnd;
                }
            }
            Pc::AbilityCopy => {
                d.pc = if d.kind == Kind::Yawn {
                    Pc::Pause
                } else {
                    Pc::AbilityChooser
                }
            }
            Pc::AbilityChooser => d.pc = Pc::AbilityCall,
            Pc::AbilityCall => d.pc = Pc::Pause,
            Pc::AbsorbPp => {
                p.context.pp_executed = false;
                self.present_pp(p, dex);
                d.pc = Pc::AbsorbAttackString;
            }
            // The earlier attackstring already set ATTACKSTRING_PRINTED.
            Pc::AbsorbAttackString => d.pc = Pc::Pause,
            Pc::Pause => {
                d.wait += 1;
                let failure = d.failure.unwrap();
                if d.wait == failure.pause() {
                    d.wait = 0;
                    d.pc = if failure.flags() != 0 {
                        Pc::SetFlags
                    } else {
                        Pc::Caption
                    };
                }
            }
            Pc::SetFlags => {
                p.flags |= d.failure.unwrap().flags();
                self.native_single_move_result(p.flags);
                d.pc = Pc::Caption;
            }
            Pc::Caption => {
                let (id, text) = self.direct_status_caption(p, d.failure.unwrap());
                self.present_register(
                    p,
                    Controller::Print(id, text),
                    SharedController::WaitTextPrinter,
                );
                d.pc = Pc::WaitMessage;
            }
            Pc::WaitMessage => {
                d.wait += 1;
                if d.wait == 64 {
                    d.wait = 0;
                    d.pc = match d.failure.unwrap() {
                        Failure::Ability(_) if d.kind != Kind::Yawn => Pc::Return,
                        Failure::Safeguard => Pc::Finish,
                        _ => Pc::GotoMoveEnd,
                    };
                }
            }
            Pc::Return => d.pc = Pc::GotoMoveEnd,
            Pc::GotoMoveEnd => d.pc = Pc::Finish,
            Pc::Finish => {
                if matches!(d.failure, Some(Failure::Safeguard)) {
                    self.native_single_move_skip(true);
                }
                // The shared status child may have changed flags and hit marker.
                next = Some(vec![Step::FinishChosenAction(Box::new(p.context.clone()))]);
            }
        }
        let resume = next.is_some() && d.pc != Pc::Finish;
        p.direct_status = Some(d);
        if resume {
            next.as_mut()
                .unwrap()
                .push(Step::ArmSinglePresent(Box::new(p.clone())));
        }
        next
    }
}
