//! EffectConversion2's original script carried by the real Single controller.
//! History qualification is independent of the hit-type register, and the
//! selector is the shared literal-table command. No damage/bar opcode belongs
//! to this script. The normal action continuation owns MoveEnd and completion.
use super::*;

#[cfg(test)]
#[path = "conversion2_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    AttackString,
    Pp,
    Resolve,
    AttackAnimation,
    AnimationPause,
    AnimationReturn,
    WaitAnimation,
    PrintType,
    FailedPause,
    SetFailed,
    ResultMessage,
    WaitMessage,
    GotoMoveEnd,
    MoveEnd,
}

#[derive(Clone)]
pub(super) struct Conversion2 {
    pc: Pc,
    counter: u16,
    type_buffer: Option<[u8; 4]>,
}
impl Conversion2 {
    fn new() -> Self {
        Self {
            pc: Pc::AttackString,
            counter: 0,
            type_buffer: None,
        }
    }
    pub(super) fn pc_name(&self) -> String {
        format!("{:?}", self.pc)
    }
    pub(super) fn counter(&self) -> u16 {
        self.counter
    }
    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({"pc":self.pc_name(),"counter":self.counter,"type_buffer":self.type_buffer})
    }
}

// Literal gTypeNames, battle_main.c:428. Native73 uses these abbreviations.
const TYPE_NAMES: [&str; 18] = [
    "NORMAL", "FIGHT", "FLYING", "POISON", "GROUND", "ROCK", "BUG", "GHOST", "STEEL", "???",
    "FIRE", "WATER", "GRASS", "ELECTR", "PSYCHC", "ICE", "DRAGON", "DARK",
];

impl Present {
    pub(in crate::battle) fn conversion2(
        b: &Battle,
        context: native_action::ActionContext,
    ) -> Self {
        let mut carrier = Self::new(b, context);
        carrier.conversion2 = Some(Conversion2::new());
        carrier
    }
}

impl Battle {
    fn resolve_single_conversion2(&mut self, dex: &Pokedex, player: bool) -> Option<[u8; 4]> {
        use crate::conversion2::{Input, LastLanded};
        let id = usize::from(!player);
        let landed = match self.single_history.landed[id].as_deref() {
            None | Some("NONE" | "MOVE_NONE") => LastLanded::None,
            Some("UNAVAILABLE" | "MOVE_UNAVAILABLE") => LastLanded::Unavailable,
            Some(name) => LastLanded::Move {
                two_turn: self
                    .studio_moves
                    .get(name)
                    .map(|(mv, _)| mv)
                    .or_else(|| dex.move_(name))
                    .is_some_and(|mv| crate::conversion2::is_two_turn(&mv.effect)),
            },
        };
        let mon = if player { &self.player } else { &self.enemy };
        let first = mon.type_ids.first().copied().unwrap_or(0);
        let input = Input {
            last_landed: landed,
            // None is the original zero type, not an eligibility predicate.
            last_hit_by_type: u16::from(
                if player {
                    self.player_last_hit_type
                } else {
                    self.enemy_last_hit_type
                }
                .unwrap_or(0),
            ),
            source_multiple_turns: self.single_history.source[id]
                .is_some_and(|source| self.single_source_multiple_turns(source)),
            types: [first, mon.type_ids.get(1).copied().unwrap_or(first)],
        };
        let kind = crate::conversion2::resolve(input, || self.rng.next(65536) as u16)?;
        if player {
            self.player.type_ids = vec![kind];
        } else {
            self.enemy.type_ids = vec![kind];
        }
        Some([0xfd, 3, kind, 0xff])
    }

    fn conversion2_type_text(&self, player: bool, buffer: [u8; 4]) -> String {
        format!(
            "{} transformed\ninto the {} type!",
            self.present_name(player),
            TYPE_NAMES[usize::from(buffer[2])]
        )
    }

    /// Planning callers retain their existing immediate mechanics API. Actual
    /// live execution enters the native carrier before attackstring/ppreduce.
    pub(in crate::battle) fn eager_conversion2(
        &mut self,
        dex: &Pokedex,
        steps: &mut Vec<Step>,
        ctx: &mut native_action::ActionContext,
    ) {
        if ctx.marker & (native_pp::NO_ATTACK_STRING | native_action::ATTACKSTRING_PRINTED) == 0 {
            ctx.marker |= native_action::ATTACKSTRING_PRINTED;
            steps.push(Step::NativeText {
                string_id: 4,
                text: format!(
                    "{} used\n{}!",
                    self.present_name(ctx.player),
                    self.move_label(&ctx.current)
                ),
                suffix: Vec::new(),
            });
        }
        ctx.pp(
            self,
            dex.move_(&ctx.current).expect("Conversion 2 move"),
            false,
        );
        if let Some(buffer) = self.resolve_single_conversion2(dex, ctx.player) {
            self.native_single_move_result(0);
            steps.push(Step::AnimationDamage(0));
            steps.push(Step::CallerAnimation {
                player: ctx.player,
                target: ctx.target,
                move_name: ctx.current.clone(),
            });
            steps.push(Step::NativeText {
                string_id: 73,
                text: self.conversion2_type_text(ctx.player, buffer),
                suffix: Vec::new(),
            });
        } else {
            self.native_single_move_result(0x20);
            steps.push(Step::NativeText {
                string_id: 229,
                text: "But it failed!".into(),
                suffix: Vec::new(),
            });
        }
    }

    pub(super) fn conversion2_script(
        &mut self,
        p: &mut Present,
        dex: &Pokedex,
    ) -> Option<Vec<Step>> {
        if self.present_exec(p) != 0 {
            return None;
        }
        let mut c = p.conversion2.take().expect("actual C2 script carrier");
        let mut next = None;
        match c.pc {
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
                c.pc = Pc::Pp;
            }
            Pc::Pp => {
                self.present_pp(p, dex);
                c.pc = Pc::Resolve;
            }
            Pc::Resolve => {
                c.pc = if let Some(buffer) = self.resolve_single_conversion2(dex, p.context.player)
                {
                    c.type_buffer = Some(buffer);
                    Pc::AttackAnimation
                } else {
                    Pc::FailedPause
                };
            }
            Pc::AttackAnimation => {
                if self.anim_on {
                    self.present_register(
                        p,
                        Controller::HandleMove,
                        SharedController::MoveAnimation,
                    );
                    c.pc = Pc::WaitAnimation;
                } else {
                    c.counter = 0;
                    c.pc = Pc::AnimationPause;
                }
            }
            Pc::AnimationPause | Pc::FailedPause => {
                c.counter += 1;
                if c.counter >= 32 {
                    c.counter = 0;
                    c.pc = if c.pc == Pc::AnimationPause {
                        Pc::AnimationReturn
                    } else {
                        Pc::SetFailed
                    };
                }
            }
            Pc::AnimationReturn => c.pc = Pc::WaitAnimation,
            Pc::WaitAnimation => c.pc = Pc::PrintType,
            Pc::PrintType => {
                let text = self.conversion2_type_text(
                    p.context.player,
                    c.type_buffer.expect("frozen PREPARE_TYPE_BUFFER"),
                );
                self.present_register(
                    p,
                    Controller::Print(73, text),
                    SharedController::WaitTextPrinter,
                );
                c.pc = Pc::WaitMessage;
            }
            Pc::SetFailed => {
                p.flags |= 0x20;
                c.pc = Pc::ResultMessage;
            }
            Pc::ResultMessage => {
                self.present_register(
                    p,
                    Controller::Print(229, "But it failed!".into()),
                    SharedController::WaitTextPrinter,
                );
                c.pc = Pc::WaitMessage;
            }
            Pc::WaitMessage => {
                c.counter += 1;
                if c.counter >= 64 {
                    c.counter = 0;
                    c.pc = Pc::GotoMoveEnd;
                }
            }
            Pc::GotoMoveEnd => c.pc = Pc::MoveEnd,
            Pc::MoveEnd => {
                self.native_single_move_result(p.flags);
                next = Some(vec![Step::FinishChosenAction(Box::new(p.context.clone()))]);
            }
        }
        p.conversion2 = Some(c);
        next
    }

}
