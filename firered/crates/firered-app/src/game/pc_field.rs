//! Original pc.inc owns terminal dialogue, choices and HELP restoration.
//! Existing storage/player-PC/Hall-of-Fame owners return to its stopped caller.
use super::{FireRedGame, PcKind, PcMenu, ScriptEngine, ScriptFlow, ScriptRun, ScriptWait};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Service {
    Storage,
    Player,
    HallOfFame,
}

#[derive(Default)]
pub(super) struct FieldPc {
    owner: Option<(ScriptEngine, Service)>,
    wait: Option<ScriptEngine>,
    pub(super) box_to_send_mon: u8,
}

impl FieldPc {
    pub(super) fn owns(&self, service: Service) -> bool {
        self.owner.is_some_and(|(_, active)| active == service)
    }

    pub(super) fn take_wait(&mut self, caller: ScriptEngine) -> bool {
        if self.wait != Some(caller) { return false; }
        self.wait = None;
        true
    }
}

impl FireRedGame {
    pub(super) fn begin_script_pc_service(&mut self, run: &ScriptRun, service: Service, bedroom: bool) -> ScriptFlow {
        self.field_pc.owner = Some((run.engine, service));
        self.field_pc.wait = Some(run.engine);
        match service {
            Service::Storage => {
                let mut pc = PcMenu::new(PcKind::Field);
                pc.selecting = false;
                self.pc_menu = Some(pc);
            }
            Service::Player => {
                let mut pc = PcMenu::new(PcKind::Bedroom);
                pc.nested = !bedroom;
                self.pc_menu = Some(pc);
            }
            Service::HallOfFame => self.begin_hall_of_fame_pc(),
        }
        ScriptFlow::Continue
    }

    /// Called by the actual service exit, never by observing a missing window.
    pub(super) fn finish_script_pc_service(&mut self, service: Service) {
        if !self.field_pc.owns(service) { return; }
        let (caller, _) = self.field_pc.owner.take().unwrap();
        self.native_hide_field_message();
        let Some(run) = self.script_run.as_mut().filter(|run| run.engine == caller) else {
            self.note_script_gap("PC service lost its script caller");
            return;
        };
        if run.wait == ScriptWait::PcService { run.wait = ScriptWait::None; }
        self.script_lock = true;
        if caller == ScriptEngine::Native { self.native_script_enable(); }
    }
}

#[cfg(test)]
mod tests;
