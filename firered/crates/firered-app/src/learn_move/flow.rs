//! learn_move.c's state machine. Resource ownership lives in the game host;
//! this controller preserves one source switch arm per callback.
use super::list::Choice;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Text {
    Which,
    Teach,
    Learned,
    Trying,
    Stop,
    Poof,
    Forgot,
    GiveUp,
    ForgetWhich,
}
impl Text {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Which => "gText_TeachWhichMoveToMon",
            Self::Teach => "gText_TeachMoveQues",
            Self::Learned => "gText_MonLearnedMove",
            Self::Trying => "gText_MonIsTryingToLearnMove",
            Self::Stop => "gText_StopLearningMove",
            Self::Poof => "gText_1_2_and_Poof",
            Self::Forgot => "gText_MonForgotOldMoveAndMonLearnedNewMove",
            Self::GiveUp => "gText_GiveUpTryingToTeachNewMove",
            Self::ForgetWhich => "gText_WhichMoveShouldBeForgotten",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    FadeIn,
    FadeOut,
    SetupList { resume: bool },
    RefreshList,
    YesNo,
    Print(Text),
    SelectMove(usize),
    Result(bool),
    Summary,
    Field,
    Overwrite,
    Fanfare,
    SelectSound,
}

pub(crate) trait Services {
    fn printer_active(&self) -> bool;
    fn fade_active(&self) -> bool;
    fn fanfare_active(&self) -> bool;
    fn new_a(&self) -> bool;
    fn summary_slot(&self) -> u8;
    fn yes_no(&mut self) -> i8;
    fn list_input(&mut self) -> Option<Choice>;
    fn give_move(&mut self) -> bool;
    fn effect(&mut self, effect: Effect);
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Flow {
    /// Original MENU_STATE_* values, including the source's unused arms.
    pub stage: u8,
}
impl Flow {
    pub(crate) fn step(&mut self, s: &mut impl Services) {
        use Effect::*;
        if s.printer_active() {
            return;
        }
        match self.stage {
            0 | 28 => {
                s.effect(FadeIn);
                let resume = self.stage == 28;
                self.stage += 1;
                s.effect(SetupList { resume });
            }
            1 if !s.fade_active() => self.stage = 4,
            2 => self.stage = 3,
            3 => {
                s.effect(RefreshList);
                self.stage = 4;
            }
            4 => match s.list_input() {
                Some(Choice::Move(row)) => {
                    self.stage = 8;
                    s.effect(SelectMove(row));
                    s.effect(Print(Text::Teach));
                }
                Some(Choice::GiveUp) => {
                    s.effect(Print(Text::GiveUp));
                    self.stage = 12;
                }
                None => {}
            },
            8 | 12 | 17 | 25 => {
                s.effect(YesNo);
                self.stage += 1;
            }
            9 => match s.yes_no() {
                0 => {
                    if s.give_move() {
                        s.effect(Print(Text::Learned));
                        s.effect(Result(true));
                        self.stage = 31;
                    } else {
                        self.stage = 16;
                    }
                }
                1 | -1 => self.stage = 3,
                _ => {}
            },
            13 => match s.yes_no() {
                0 => {
                    s.effect(Result(false));
                    self.stage = 14;
                }
                1 | -1 => self.stage = 3,
                _ => {}
            },
            14 | 19 => {
                // State19 assigns the next state before starting the fade.
                if self.stage == 19 {
                    self.stage = 20;
                    s.effect(FadeOut);
                } else {
                    s.effect(FadeOut);
                    self.stage = 15;
                }
            }
            15 if !s.fade_active() => s.effect(Field),
            16 => {
                s.effect(Print(Text::Trying));
                self.stage = 17;
            }
            18 => match s.yes_no() {
                0 => {
                    s.effect(Print(Text::ForgetWhich));
                    self.stage = 19;
                }
                1 | -1 => self.stage = 24,
                _ => {}
            },
            20 if !s.fade_active() => {
                s.effect(Summary);
                self.stage = 28;
            }
            21 => self.stage = 14,
            22 => s.effect(FadeIn),
            24 => {
                s.effect(Print(Text::Stop));
                self.stage = 25;
            }
            26 => match s.yes_no() {
                0 => self.stage = 27,
                1 | -1 => self.stage = 16,
                _ => {}
            },
            27 => self.stage = 3,
            29 if !s.fade_active() => {
                if s.summary_slot() == 4 {
                    self.stage = 24;
                } else {
                    s.effect(Overwrite);
                    s.effect(Print(Text::Poof));
                    self.stage = 30;
                    s.effect(Result(true));
                }
            }
            30 => {
                s.effect(Print(Text::Forgot));
                self.stage = 31;
                s.effect(Fanfare);
            }
            31 => {
                s.effect(Fanfare);
                self.stage = 32;
            }
            32 if !s.fanfare_active() => self.stage = 33,
            33 if s.new_a() => {
                s.effect(SelectSound);
                self.stage = 14;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
