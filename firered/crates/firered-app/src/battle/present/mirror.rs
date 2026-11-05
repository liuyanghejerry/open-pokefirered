//! EffectMirrorMove shares the live script/controller host with Present and
//! Conversion2. Selection happens after its printer and 64-frame pause.
use super::*;

#[derive(Clone, Copy, Debug)]
enum Phase {
    AttackString,
    Pause,
    Choose,
    FailedPp,
    Failure,
    Wait,
    Finish,
}

#[derive(Clone)]
pub(super) struct Call {
    phase: Phase,
}

impl Call {
    pub(super) fn phase(&self) -> String {
        format!("{:?}", self.phase)
    }
}

impl Present {
    pub(in crate::battle) fn mirror_move(
        b: &Battle,
        context: native_action::ActionContext,
    ) -> Self {
        let mut carrier = Self::new(b, context);
        carrier.mirror = Some(Call {
            phase: Phase::AttackString,
        });
        carrier
    }
}

impl Battle {
    pub(super) fn single_mirror_script(
        &mut self,
        p: &mut Present,
        dex: &Pokedex,
    ) -> Option<Vec<Step>> {
        if self.present_exec(p) != 0 {
            return None;
        }
        let mut call = p.mirror.take().unwrap();
        match call.phase {
            Phase::AttackString => {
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
                call.phase = Phase::Pause;
            }
            Phase::Pause => {
                p.counter += 1;
                if p.counter == 64 {
                    p.counter = 0;
                    call.phase = Phase::Choose;
                }
            }
            Phase::Choose => {
                let id = usize::from(!p.context.player);
                if let Some(name) = self.single_history.mirror.choose(id, &mut self.rng) {
                    p.context.set_called(self, dex, name, None, false);
                    p.context.activate_called();
                    p.context.call_pending = false;
                    self.native_single_move_context(&p.context);
                    return Some(vec![Step::ResumeCalledAction(Box::new(p.context.clone()))]);
                }
                call.phase = Phase::FailedPp;
            }
            Phase::FailedPp => {
                self.present_pp_with_pressure(p, dex, true);
                call.phase = Phase::Failure;
            }
            Phase::Failure => {
                self.native_single_move_flag(0x20);
                self.present_register(
                    p,
                    Controller::Print(231, "The MIRROR MOVE failed!".into()),
                    SharedController::WaitTextPrinter,
                );
                call.phase = Phase::Wait;
            }
            Phase::Wait => {
                p.counter += 1;
                if p.counter == 64 {
                    p.counter = 0;
                    call.phase = Phase::Finish;
                }
            }
            Phase::Finish => {
                return Some(vec![Step::FinishChosenAction(Box::new(p.context.clone()))])
            }
        }
        p.mirror = Some(call);
        None
    }
}
