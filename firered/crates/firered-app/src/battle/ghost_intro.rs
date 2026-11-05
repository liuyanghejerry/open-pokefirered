//! BattleScript_SilphScopeUnveiled. One original instruction per CB1; the
//! caller gates execution on all controller bits before calling step.
use crate::battle_text::wild_intro::GhostPage;

impl super::Battle {
    pub(crate) fn studio_ghost_observation(&self) -> serde_json::Value {
        let mosaic = self
            .native_sendout
            .as_ref()
            .map_or(0, |n| n.owner.state.backgrounds.mosaic);
        serde_json::json!({"enabled":self.ghost_battle,"concealed":self.ghost_concealed,
            "native_script":self.ghost_intro_script(),"ghost_art":self.ghost_art_visible(),
            "mosaic_size":(mosaic&15)+1})
    }

    pub(super) fn ghost_art_visible(&self) -> bool {
        if let Some(n) = self
            .native_sendout
            .as_ref()
            .filter(|n| n.owner.state.flags.ghost())
        {
            return n.owner.state.pictures[1]
                .as_ref()
                .is_none_or(|p| p.kind == crate::battle_sendout::PictureKind::Ghost);
        }
        self.ghost_concealed
    }
}

#[derive(Default)]
pub(super) struct Script {
    pc: u8,
    pause: u16,
}

pub(super) enum Command {
    Continue,
    Print(GhostPage),
    PlayAnimation,
    End,
}

impl Script {
    pub(super) fn step(&mut self) -> Command {
        match self.pc {
            0 | 4 | 6 => {
                // Cmd_pause and Cmd_waitmessage both use ++gPauseCounterBattle.
                self.pause += 1;
                let duration = if self.pc == 6 { 64 } else { 32 };
                if self.pause >= duration {
                    self.pause = 0;
                    self.pc += 1;
                }
                Command::Continue
            }
            1 | 5 => {
                let page = if self.pc == 1 {
                    GhostPage::Unveiled
                } else {
                    GhostPage::Identity
                };
                self.pc += 1;
                Command::Print(page)
            }
            2 => {
                // waitstate: the controller gate was checked by the caller.
                self.pc += 1;
                Command::Continue
            }
            3 => {
                self.pc += 1;
                Command::PlayAnimation
            }
            7 => {
                // end2 only sets B_ACTION_TRY_FINISH. The callback stack is
                // popped by RunBattleScriptCommands on the following CB1.
                self.pc = 8;
                Command::Continue
            }
            8 => Command::End,
            _ => unreachable!("Silph Scope script instruction"),
        }
    }

    pub(super) fn observation(&self) -> [u16; 2] {
        [u16::from(self.pc), self.pause]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_matches_original_busy_printers_animation_pauses_and_end2_pop() {
        let rows: Vec<Vec<u16>> = include_str!("../../tests/fixtures/ghost_unveil/script.txt")
            .lines()
            .map(|s| s.split(',').skip(1).map(|v| v.parse().unwrap()).collect())
            .collect();
        for animations_off in 0..2 {
            let mut script = Script::default();
            let (mut exec, mut busy, mut returned) = (1, 10, false);
            for row in rows.iter().filter(|r| r[0] == animations_off) {
                let mut command = 0;
                if exec == 0 {
                    match script.step() {
                        Command::Continue => {}
                        Command::Print(page) => {
                            command = match page {
                                GhostPage::Unveiled => 380,
                                GhostPage::Identity => 381,
                                _ => unreachable!(),
                            };
                            exec = 1;
                            busy = if command == 380 { 7 } else { 19 };
                        }
                        Command::PlayAnimation => {
                            command = 25;
                            exec |= 2;
                            busy = 100;
                        }
                        Command::End => {
                            returned = true;
                        }
                    }
                }
                let [pc, pause] = script.observation();
                assert_eq!(
                    [pc, pause, exec, command, u16::from(returned)],
                    row[2..],
                    "original script row {row:?}"
                );
                if busy != 0 {
                    busy -= 1;
                    if busy == 0 {
                        exec = 0;
                    }
                }
            }
            assert!(returned);
        }
    }
}
