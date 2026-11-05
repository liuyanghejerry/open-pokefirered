//! TM branches of pokemon_special_anim.c. Queries retain the original call order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Task {
    NoForget,
    Forget,
    Machine,
    Cleanup,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Query {
    InitBusy,
    Fade,
    Printer,
    Poof,
    Wobble,
    Zoom,
    Fanfare,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Init,
    FadeIn,
    Show,
    Hide,
    Print(u8),
    Darken,
    Clear,
    Item,
    Wobble,
    Zoom,
    Cancel,
    Black,
    Fanfare,
    Sound(u16),
    Return(bool),
}
pub(super) trait Services {
    fn query(&mut self, q: Query) -> bool;
    fn effect(&mut self, e: Effect);
}
#[derive(Clone, Debug)]
pub(super) struct Tasks {
    pub task: Task,
    pub state: u16,
    pub delay: u16,
    pub cancel_disabled: bool,
}
impl Tasks {
    pub fn new(forget: bool) -> Self {
        Self {
            task: if forget { Task::Forget } else { Task::NoForget },
            state: 0,
            delay: 0,
            cancel_disabled: false,
        }
    }
    fn change(&mut self, task: Task) {
        self.task = task;
        self.state = 0;
    }
    pub fn step(&mut self, keys: u16, s: &mut impl Services) {
        use Effect as E;
        use Query as Q;
        if keys & 2 != 0
            && (self.task == Task::NoForget
                || (self.task == Task::Machine && !self.cancel_disabled))
        {
            if self.task == Task::Machine {
                s.effect(E::Cancel);
            }
            self.change(Task::Cleanup);
            return;
        }
        match (self.task, self.state) {
            (Task::NoForget | Task::Forget, 0) => {
                s.effect(E::Init);
                self.state += 1;
            }
            (Task::NoForget | Task::Forget, 1) => {
                if !s.query(Q::InitBusy) {
                    s.effect(E::FadeIn);
                    self.state += 1;
                }
            }
            (Task::NoForget | Task::Forget, 2) => {
                if !s.query(Q::Fade) {
                    self.delay = 0;
                    self.state += 1;
                }
            }
            (Task::NoForget, 3) => {
                self.delay = self.delay.wrapping_add(1);
                if self.delay > 20 {
                    self.change(Task::Machine);
                }
            }
            (Task::Forget, 3) => {
                self.delay = self.delay.wrapping_add(1);
                if self.delay > 30 {
                    s.effect(E::Show);
                    self.state += 1;
                }
            }
            (Task::Forget, 4) => {
                s.effect(E::Print(2));
                self.state += 1;
            }
            (Task::Forget, 5 | 7) => {
                if !s.query(Q::Printer) {
                    self.delay = 0;
                    self.state += 1;
                }
            }
            (Task::Forget, 6) => {
                self.delay = self.delay.wrapping_add(1);
                if self.delay > 30 {
                    s.effect(E::Print(3));
                    self.state += 1;
                }
            }
            (Task::Forget, 8) => {
                self.delay = self.delay.wrapping_add(1);
                if self.delay > 30 {
                    s.effect(E::Sound(225 /* SE_M_SPIT_UP */));
                    s.effect(E::Print(4));
                    s.effect(E::Darken);
                    self.state += 1;
                }
            }
            (Task::Forget, 9) => {
                let poof = s.query(Q::Poof);
                let text = s.query(Q::Printer);
                if !(poof | text) {
                    s.effect(E::Clear);
                    self.state += 1;
                }
            }
            (Task::Forget, 10) => {
                s.effect(E::Print(5));
                self.state += 1;
            }
            (Task::Forget, 11) => {
                if !s.query(Q::Printer) {
                    s.effect(E::Print(6));
                    self.state += 1;
                }
            }
            (Task::Forget, 12) => {
                if !s.query(Q::Printer) {
                    s.effect(E::Hide);
                    self.state += 1;
                }
            }
            (Task::Forget, 13) => self.change(Task::Machine),
            (Task::Machine, 0) => {
                s.effect(E::Item);
                self.delay = 0;
                self.state += 1;
            }
            (Task::Machine, 1) => {
                s.effect(E::Show);
                s.effect(E::Print(7));
                self.state += 1;
            }
            (Task::Machine, 2) => {
                if !s.query(Q::Printer) {
                    s.effect(E::Hide);
                    self.state += 1;
                }
            }
            (Task::Machine, 3) => {
                s.effect(E::Wobble);
                self.state += 1;
            }
            (Task::Machine, 4) => {
                if !s.query(Q::Wobble) {
                    self.state += 1;
                }
            }
            (Task::Machine, 5) => {
                s.effect(E::Zoom);
                self.state += 1;
            }
            (Task::Machine, 6) => {
                if !s.query(Q::Zoom) {
                    self.delay = 0;
                    self.state += 1;
                }
            }
            (Task::Machine, 7) => {
                self.delay = self.delay.wrapping_add(1);
                if self.delay > 30 {
                    s.effect(E::Show);
                    s.effect(E::Print(9));
                    self.state += 1;
                }
            }
            (Task::Machine, 8) => {
                if !s.query(Q::Printer) {
                    s.effect(E::Fanfare);
                    self.cancel_disabled = true;
                    self.state += 1;
                }
            }
            (Task::Machine, 9) => {
                if !s.query(Q::Fanfare) {
                    self.change(Task::Cleanup);
                }
            }
            (Task::Cleanup, 0) => {
                s.effect(E::Black);
                self.state += 1;
            }
            // field_00a4 remains zero for both TM entry points (no cry gate).
            (Task::Cleanup, 1) => {
                if !s.query(Q::Fade) {
                    s.effect(E::Return(self.cancel_disabled));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Oracle {
        bits: u8,
        trace: Vec<u16>,
    }
    impl Services for Oracle {
        fn query(&mut self, q: Query) -> bool {
            let id = match q {
                Query::InitBusy => 0,
                Query::Fade => 1,
                Query::Printer => 2,
                Query::Poof => 3,
                Query::Wobble => 4,
                Query::Zoom => 5,
                Query::Fanfare => 6,
            };
            if id != 1 {
                self.trace.push(200 + id);
            }
            self.bits & (1 << id) != 0
        }
        fn effect(&mut self, e: Effect) {
            self.trace.push(match e {
                Effect::Init => 0,
                Effect::FadeIn => 1,
                Effect::Show => 2,
                Effect::Hide => 3,
                Effect::Print(id) => 100 + u16::from(id),
                Effect::Darken => 4,
                Effect::Clear => 5,
                Effect::Item => 6,
                Effect::Wobble => 7,
                Effect::Zoom => 8,
                Effect::Cancel => 9,
                Effect::Black => 10,
                Effect::Fanfare => 11,
                Effect::Sound(id) => 1000 + id,
                Effect::Return(done) => 12 + u16::from(done),
            });
        }
    }
    #[test]
    fn psa_tm_parent_matches_12960_original_c_callback_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../assets/tm_learning_native/tasks/cases.json"
        ))
        .unwrap();
        assert_eq!(cases.len(), 12960);
        let kinds = [Task::NoForget, Task::Forget, Task::Machine, Task::Cleanup];
        for (case, row) in cases.iter().enumerate() {
            let n = |i: usize| row[i].as_u64().unwrap() as u16;
            let mut t = Tasks {
                task: kinds[n(0) as usize],
                state: n(1),
                cancel_disabled: n(2) != 0,
                delay: n(4),
            };
            let mut s = Oracle {
                bits: n(5) as u8,
                trace: Vec::new(),
            };
            t.step(n(3), &mut s);
            assert_eq!(
                (t.task, t.state, t.delay, t.cancel_disabled),
                (kinds[n(6) as usize], n(7), n(8), n(9) != 0),
                "case {case}: {row}"
            );
            let expected: Vec<u16> = serde_json::from_value(row[10].clone()).unwrap();
            assert_eq!(s.trace, expected, "case {case}: {row}");
        }
    }
}
