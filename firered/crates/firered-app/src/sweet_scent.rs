//! Task_TrySweetScentEncounter / Task_FailSweetScentEncounter.
use crate::fade::PaletteFade;

pub(crate) struct Effect {
    pub fade: PaletteFade,
    pub hold: u8,
    pub returning: bool,
    pub waiting_battle: bool,
}
pub(crate) enum Action { Wait, Encounter, Failed }
impl Effect {
    pub fn new() -> Self {
        Self { fade: PaletteFade::begin_target5(4,0,8,[31,0,0],false),
            hold:0,returning:false,waiting_battle:false }
    }
    pub fn tick(&mut self) -> Action {
        // Tasks read active before UpdatePaletteFade, which runs later in
        // the native frame. The first idle task call increments zero to one.
        if self.fade.active() { self.fade.tick(); return Action::Wait; }
        if self.returning { return Action::Failed; }
        if self.hold == 64 { return Action::Encounter; }
        self.hold += 1;
        Action::Wait
    }
    pub fn fail(&mut self) {
        self.hold=0;self.returning=true;
        self.fade=PaletteFade::begin_target5(4,8,0,[31,0,0],false);
    }
}
