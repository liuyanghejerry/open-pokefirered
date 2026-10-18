//! EffectConversion2's command director. Text, physical PP acknowledgements,
//! SE gating and the full move/substitute movies use the same actual controller
//! lanes as Present; none of Present's damage or HP commands are dispatched.
use super::*;

#[cfg(test)]
#[path = "conversion2_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConversionPc {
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

pub(super) struct Conversion2 {
    pc: ConversionPc,
    counter: u16,
    type_buffer: Option<[u8; 4]>,
}

impl Conversion2 {
    fn new() -> Self {
        Self {
            pc: ConversionPc::AttackString,
            counter: 0,
            type_buffer: None,
        }
    }

    pub(super) fn pc_name(&self) -> String {
        format!("{:?}", self.pc)
    }

    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({"pc":self.pc_name(),"counter":self.counter,
            "type_buffer":self.type_buffer})
    }
}

// Literal gTypeNames, battle_main.c:428. The message uses the original short
// names rather than stripping TYPE_ from the imported constant identifiers.
const TYPE_NAMES: [&str; 18] = [
    "NORMAL", "FIGHT", "FLYING", "POISON", "GROUND", "ROCK", "BUG", "GHOST", "STEEL", "???",
    "FIRE", "WATER", "GRASS", "ELECTR", "PSYCHC", "ICE", "DRAGON", "DARK",
];

impl DoubleBattle {
    fn resolve_native_conversion2(&mut self, dex: &Pokedex, p: &Present) -> Option<u8> {
        use crate::conversion2::{Input, LastLanded};
        let receiver = self.battler(p.action.side, p.action.slot);
        let last_landed = match receiver.last_hit_move.as_deref() {
            None | Some("NONE" | "MOVE_NONE") => LastLanded::None,
            Some("UNAVAILABLE" | "MOVE_UNAVAILABLE") => LastLanded::Unavailable,
            Some(name) => LastLanded::Move {
                two_turn: dex
                    .move_(name)
                    .is_some_and(|mv| crate::conversion2::is_two_turn(&mv.effect)),
            },
        };
        let first = receiver.mon.type_ids.first().copied().unwrap_or(0);
        let input = Input {
            last_landed,
            last_hit_by_type: u16::from(receiver.last_hit_type.unwrap_or(0)),
            source_multiple_turns: receiver
                .last_hit_by
                .is_some_and(|(side, slot)| self.battler(side, slot).multiple_turns),
            types: [
                first,
                receiver.mon.type_ids.get(1).copied().unwrap_or(first),
            ],
        };
        let kind = crate::conversion2::resolve(input, || self.rng.next(65536) as u16)?;
        self.battler_mut(p.action.side, p.action.slot).mon.type_ids = vec![kind];
        Some(kind)
    }

    fn conversion2_type_message(&self, p: &Present, buffer: [u8; 4]) -> String {
        let kind = TYPE_NAMES[usize::from(buffer[2])];
        format!(
            "{} transformed\ninto the {kind} type!",
            self.prefixed_battler_name(p.action.side, p.action.slot)
        )
    }

    pub(in crate::double_battle) fn start_native_conversion2(
        &mut self,
        dex: &Pokedex,
        action: &Action,
        replay: bool,
        printed: bool,
    ) {
        // USER is the current native actor, including a Snatch handoff. No
        // second target chooser or accuracy draw belongs to this script.
        let mut p = Present::new(self, action, (action.side, action.slot), replay, printed);
        p.conversion2 = Some(Conversion2::new());
        if !self.live_action_callbacks {
            self.conversion2_eager(dex, p);
            return;
        }
        let position = self.messages.len();
        self.messages.push(String::new());
        let printer = crate::game::BattleLearnPage::new_script_wait(
            "",
            1,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = DoubleStrikePhase::NativePresent;
        page.native_present = Some(p);
        self.live_strike = Some(page);
    }

    fn conversion2_eager(&mut self, dex: &Pokedex, mut p: Present) {
        if p.print {
            self.record_attack_string(&p.action);
            self.messages.push(format!(
                "{} used\n{}!",
                self.prefixed_battler_name(p.action.side, p.action.slot),
                self.move_label(&p.action.move_name)
            ));
        }
        self.present_pp(&mut p);
        self.present_controllers(&mut p, None);
        if let Some(kind) = self.resolve_native_conversion2(dex, &p) {
            let buffer = [0xfd, 3, kind, 0xff];
            let checkpoint = self.animation_checkpoint();
            let mv = dex.move_(&p.action.move_name).expect("Conversion 2 data");
            self.queue_move_animation_packet_at(
                &p.action,
                p.target.0,
                p.target.1,
                mv,
                checkpoint,
                Some(0),
            );
            self.messages
                .push(self.conversion2_type_message(&p, buffer));
        } else {
            p.flags |= 0x20;
            self.messages.push("But it failed!".into());
        }
        self.present_move_end_target(&p);
    }

    pub(super) fn conversion2_script(
        &mut self,
        page: &mut LiveDoubleStrike,
        p: &mut Present,
        dex: &Pokedex,
    ) {
        if p.exec | p.external_exec != 0 {
            return;
        }
        let mut c = p.conversion2.take().expect("typed Conversion 2 script");
        match c.pc {
            ConversionPc::AttackString => {
                if p.print {
                    self.record_attack_string(&p.action);
                    p.print(
                        4,
                        format!(
                            "{} used\n{}!",
                            self.prefixed_battler_name(p.action.side, p.action.slot),
                            self.move_label(&p.action.move_name)
                        ),
                    );
                }
                c.pc = ConversionPc::Pp;
            }
            ConversionPc::Pp => {
                self.present_pp(p);
                c.pc = ConversionPc::Resolve;
            }
            ConversionPc::Resolve => {
                c.pc = if let Some(kind) = self.resolve_native_conversion2(dex, p) {
                    c.type_buffer = Some([0xfd, 3, kind, 0xff]);
                    ConversionPc::AttackAnimation
                } else {
                    ConversionPc::FailedPause
                };
            }
            ConversionPc::AttackAnimation => {
                if self.anim_on {
                    p.register(p.actor(), Controller::HandleMove);
                    c.pc = ConversionPc::WaitAnimation;
                } else {
                    c.counter = 0;
                    c.pc = ConversionPc::AnimationPause;
                }
            }
            ConversionPc::AnimationPause | ConversionPc::FailedPause => {
                c.counter += 1;
                if c.counter >= 32 {
                    c.counter = 0;
                    c.pc = if c.pc == ConversionPc::AnimationPause {
                        ConversionPc::AnimationReturn
                    } else {
                        ConversionPc::SetFailed
                    };
                }
            }
            ConversionPc::AnimationReturn => c.pc = ConversionPc::WaitAnimation,
            ConversionPc::WaitAnimation => c.pc = ConversionPc::PrintType,
            ConversionPc::PrintType => {
                p.print(
                    73,
                    self.conversion2_type_message(
                        p,
                        c.type_buffer.expect("resolver freezes PREPARE_TYPE_BUFFER"),
                    ),
                );
                c.pc = ConversionPc::WaitMessage;
            }
            ConversionPc::SetFailed => {
                p.flags |= 0x20;
                c.pc = ConversionPc::ResultMessage;
            }
            ConversionPc::ResultMessage => {
                p.print(229, "But it failed!".into());
                c.pc = ConversionPc::WaitMessage;
            }
            ConversionPc::WaitMessage => {
                c.counter += 1;
                if c.counter >= 64 {
                    c.counter = 0;
                    c.pc = ConversionPc::GotoMoveEnd;
                }
            }
            ConversionPc::GotoMoveEnd => c.pc = ConversionPc::MoveEnd,
            ConversionPc::MoveEnd => {
                self.remove_front_message();
                page.phase = DoubleStrikePhase::AfterHit;
            }
        }
        p.conversion2 = Some(c);
    }
}
