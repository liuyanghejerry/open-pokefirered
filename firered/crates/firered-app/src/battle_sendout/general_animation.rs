//! Player/OpponentHandleBattleAnimation share the SE gate and completion bit.
use super::{Controller, Host};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animation {
    MonScared,
    GhostGetOut,
    SilphScoped,
    SmokeBallEscape,
    StatsChange(u8),
    HeldItemEffect,
    ItemSteal,
    ItemKnockoff,
    IngrainHeal,
    WishHeal,
    Rain,
    Sun,
    Sandstorm,
    Hail,
}

impl Animation {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::MonScared => "General_MonScared",
            Self::GhostGetOut => "General_GhostGetOut",
            Self::SilphScoped => "General_SilphScoped",
            Self::SmokeBallEscape => "General_SmokeballEscape",
            Self::StatsChange(_) => "General_StatsChange",
            Self::HeldItemEffect => "General_HeldItemEffect",
            Self::ItemSteal => "General_ItemSteal",
            Self::ItemKnockoff => "General_ItemKnockoff",
            Self::IngrainHeal => "General_IngrainHeal",
            Self::WishHeal => "General_WishHeal",
            Self::Rain => "General_Rain",
            Self::Sun => "General_Sun",
            Self::Sandstorm => "General_Sandstorm",
            Self::Hail => "General_Hail",
        }
    }

    pub(crate) fn ignores_substitute(self) -> bool {
        matches!(self, Self::Rain | Self::Sun | Self::Sandstorm | Self::Hail)
    }

    pub(super) fn arg(self) -> u8 {
        match self {
            Self::StatsChange(arg) => arg,
            _ => 0,
        }
    }
}

impl Host<'_> {
    pub fn command_general_animation(&mut self, b: u8, animation: Animation) {
        self.state.exec_mask |= 1 << b;
        self.state.completed_mask &= !(1 << b);
        self.state.controllers[usize::from(b)] = Controller::GeneralAnimationStart(animation, 0);
        self.general_animation_controller(b);
    }

    pub(super) fn general_animation_controller(&mut self, b: u8) {
        match self.state.controllers[usize::from(b)] {
            Controller::GeneralAnimationStart(animation, timer) => {
                if self.sfx.native_se_playing() {
                    let timer = timer.wrapping_add(1);
                    if timer < 30 {
                        self.state.controllers[usize::from(b)] =
                            Controller::GeneralAnimationStart(animation, timer);
                        return;
                    }
                    self.sfx.request(crate::sfx::SfxRequest::stop_se_players());
                }
                if self.state.behind_substitute[usize::from(b)] && !animation.ignores_substitute() {
                    self.buffer_exec_completed(b);
                    return;
                }
                if matches!(animation, Animation::StatsChange(_)) {
                    let sprite = self.state.mon_sprites[usize::from(b)];
                    if sprite >= 64
                        || self.mon(self.party_mon(b)).hp == 0
                        || (self.state.battler_invisible[usize::from(b)]
                            && self.sprites.slot(sprite).invisible)
                    {
                        self.buffer_exec_completed(b);
                        return;
                    }
                }
                self.start_general(animation.label(), b, animation.arg());
                self.state.controllers[usize::from(b)] = Controller::GeneralAnimationWait;
            }
            Controller::GeneralAnimationWait => {
                if self.state.reaction.as_ref().is_some_and(|r| !r.active) {
                    self.buffer_exec_completed(b);
                }
            }
            _ => unreachable!("BattleAnimation controller"),
        }
    }
}
