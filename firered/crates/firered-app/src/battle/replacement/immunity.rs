//! The moveendcase4 child uses the same status, printer and icon controllers
//! as the switch that called it. It never takes ownership of attacker/target.
use super::{Battle, Command, Phase as ReplacementPhase, Replacement};
use crate::battle::move_end::Cure;

#[derive(Default)]
pub(super) struct Scan {
    phase: Phase,
    cure: Option<Cure>,
    wait: u8,
}

#[derive(Default, Debug)]
enum Phase {
    #[default]
    Scan,
    Caption,
    Wait,
    Icon,
    Return,
}

impl Scan {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"battler":self.cure.map(|c|c.id),"wait":self.wait})
    }
}

impl Battle {
    pub(super) fn tick_single_immunity(&mut self, r: &mut Replacement) {
        let mut scan = std::mem::take(&mut r.immunity);
        match scan.phase {
            Phase::Scan => {
                if let Some(cure) = self.next_single_immunity_cure() {
                    self.apply_single_immunity_cure(cure);
                    self.emit_single_replacement_at(r, cure.id, Command::Status);
                    scan.cure = Some(cure);
                    scan.phase = Phase::Caption;
                } else {
                    r.phase = ReplacementPhase::Done;
                }
            }
            Phase::Caption => {
                let cure = scan.cure.unwrap();
                self.put_native_message(356, self.single_immunity_caption(cure), &[]);
                self.emit_single_replacement_at(r, cure.id, Command::Text);
                scan.phase = Phase::Wait;
            }
            Phase::Wait => {
                scan.wait += 1;
                if scan.wait == 64 {
                    scan.wait = 0;
                    scan.phase = Phase::Icon;
                }
            }
            Phase::Icon => {
                self.emit_single_replacement_at(r, scan.cure.unwrap().id, Command::StatusIcon);
                scan.phase = Phase::Return;
            }
            Phase::Return => {
                scan.cure = None;
                scan.phase = Phase::Scan;
            }
        }
        r.immunity = scan;
    }
}
