//! Normal item PSA parent callbacks from pokemon_special_anim.c.
//! Held A/B skips presentation; both exits run the saved item-use callback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Query {
    InitBusy,
    Fade,
    Zoom,
    Vertical,
    Item,
    Printer,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Init,
    FadeIn,
    Zoom(u8),
    Item,
    Cry,
    Show,
    Print,
    FadeOut,
    Cancel,
    Black,
    Return,
}
pub(super) trait Services {
    fn query(&mut self, q: Query) -> bool;
    fn effect(&mut self, e: Effect);
}
#[derive(Clone, Debug, Default)]
pub(super) struct Parent {
    pub state: u16,
    pub delay: u16,
    pub cancel_disabled: bool,
    pub cleanup: bool,
}
impl Parent {
    /// Task_EvoStone_CantEvolve: B alone can skip before the message finishes;
    /// the item animation starts without waiting for the zoom task.
    pub fn step_cant_evolve(&mut self, new: u16, held: u16, closeness: u8, s: &mut impl Services) {
        use Effect as E;
        use Query as Q;
        if self.cleanup {
            self.step(new, held, closeness, s);
            return;
        }
        if !self.cancel_disabled && held & 2 != 0 {
            // Unlike Task_UseItem_Normal this does not suppress spiral dots.
            self.cleanup = true;
            self.state = 0;
            return;
        }
        match self.state {
            0 => { s.effect(E::Init); self.state += 1; }
            1 if !s.query(Q::InitBusy) => { s.effect(E::FadeIn); self.state += 1; }
            2 if !s.query(Q::Fade) => self.state += 1,
            3 => { s.effect(E::Zoom(closeness)); self.state += 1; }
            4 => { s.effect(E::Item); self.state += 1; }
            5 if !s.query(Q::Item) => { s.effect(E::Show); self.state += 1; }
            6 => { s.effect(E::Print); self.state += 1; }
            7 if !s.query(Q::Printer) => { self.cancel_disabled = true; self.state += 1; }
            8 if new & 3 != 0 => { s.effect(E::FadeOut); self.state += 1; }
            9 if !s.query(Q::Fade) => s.effect(E::Return),
            _ => {}
        }
    }
    pub fn step(&mut self, new: u16, held: u16, closeness: u8, s: &mut impl Services) {
        use Effect as E;
        use Query as Q;
        if self.cleanup {
            match self.state {
                0 => {
                    s.effect(E::Black);
                    self.state = 1;
                }
                1 if !s.query(Q::Fade) => s.effect(E::Return),
                _ => {}
            }
            return;
        }
        if !self.cancel_disabled && held & 3 != 0 {
            s.effect(E::Cancel);
            self.cleanup = true;
            self.state = 0;
            return;
        }
        match self.state {
            0 => {
                s.effect(E::Init);
                self.state += 1;
            }
            1 if !s.query(Q::InitBusy) => {
                s.effect(E::FadeIn);
                self.state += 1;
            }
            2 if !s.query(Q::Fade) => self.state += 1,
            3 => {
                s.effect(E::Zoom(closeness));
                self.state += 1;
            }
            4 if !s.query(Q::Zoom) => {
                self.delay = 0;
                self.state += 1;
            }
            5 if !s.query(Q::Vertical) => self.state += 1,
            6 => {
                s.effect(E::Item);
                self.state += 1;
            }
            7 if !s.query(Q::Item) => {
                self.cancel_disabled = true;
                if closeness == 3 {
                    s.effect(E::Cry);
                }
                s.effect(E::Show);
                self.state += 1;
            }
            8 => {
                s.effect(E::Print);
                self.state += 1;
            }
            9 if !s.query(Q::Printer) => self.state += 1,
            10 => {
                s.effect(E::Zoom(0));
                self.state += 1;
            }
            11 if !s.query(Q::Zoom) => {
                self.cancel_disabled = true;
                self.state += 1;
            }
            12 if new & 3 != 0 => {
                s.effect(E::FadeOut);
                self.state += 1;
            }
            13 if !s.query(Q::Fade) => self.state += 1,
            14 => s.effect(E::Return),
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
                Query::Zoom => 2,
                Query::Vertical => 3,
                Query::Item => 4,
                Query::Printer => 5,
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
                Effect::Zoom(n) => 10 + n as u16,
                Effect::Item => 2,
                Effect::Cry => 3,
                Effect::Show => 4,
                Effect::Print => 5,
                Effect::FadeOut => 6,
                Effect::Cancel => 7,
                Effect::Black => 8,
                Effect::Return => 9,
            });
        }
    }
    #[test]
    fn evolution_stone_cant_evolve_parent_matches_original_c_callbacks() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../assets/evolution_stone_native/parent/cases.json")).unwrap();
        assert_eq!(rows.len(), 10752);
        for (id, row) in rows.iter().enumerate() {
            let n = |i: usize| row[i].as_u64().unwrap() as u16;
            let mut p = Parent { cleanup: n(0) != 0, state: n(1), delay: 31,
                cancel_disabled: n(2) != 0 };
            let mut s = Oracle { bits: n(6) as u8, trace: Vec::new() };
            p.step_cant_evolve(n(3), n(4), n(5) as u8, &mut s);
            assert_eq!((p.cleanup, p.state, p.delay, p.cancel_disabled),
                (n(7) != 0, n(8), n(9), n(10) != 0), "case {id}: {row}");
            assert_eq!(s.trace, serde_json::from_value::<Vec<u16>>(row[11].clone()).unwrap(),
                "case {id}: {row}");
        }
    }

    #[test]
    fn medicine_psa_parent_matches_original_c_callbacks() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../assets/medicine_native/parent/cases.json"
        ))
        .unwrap();
        assert_eq!(rows.len(), 15232);
        for (i, row) in rows.iter().enumerate() {
            let n = |i: usize| row[i].as_u64().unwrap() as u16;
            let mut p = Parent {
                cleanup: n(0) != 0,
                state: n(1),
                delay: 31,
                cancel_disabled: n(2) != 0,
            };
            let mut s = Oracle {
                bits: n(6) as u8,
                trace: Vec::new(),
            };
            p.step(n(3), n(4), n(5) as u8, &mut s);
            assert_eq!(
                (p.cleanup, p.state, p.delay, p.cancel_disabled),
                (n(7) != 0, n(8), n(9), n(10) != 0),
                "case {i}: {row}"
            );
            assert_eq!(
                s.trace,
                serde_json::from_value::<Vec<u16>>(row[11].clone()).unwrap(),
                "case {i}: {row}"
            );
        }
    }
}
