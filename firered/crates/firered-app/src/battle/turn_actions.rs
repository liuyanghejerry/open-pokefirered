//! The EWRAM action/order arrays survive ReturnFromBattleToOverworld.
//! SetActionsAndBattlersTurnOrder only overwrites gBattlersCount entries.
//! In particular, a later single battle still reads the previous slot 2
//! after its second ActionFinished (battle_main.c, original 037335f4).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Action {
    #[default]
    Move = 0,
    Item = 1,
    Switch = 2,
    Run = 3,
    Watch = 4,
    Ball = 5,
    Bait = 6,
    Rock = 7,
    SafariRun = 8,
    OldMan = 9,
    Script = 10,
    TryFinish = 11,
    Finished = 12, // CANCEL_PARTNER is the same action, not another value.
    NothingFainted = 13,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Memory {
    actions: [Action; 4],
    battlers: [usize; 4],
}

impl Memory {
    pub(crate) fn select<const N: usize>(&mut self, ordered: [(usize, Action); N]) {
        assert!(N <= 4);
        for (slot, (battler, action)) in ordered.into_iter().enumerate() {
            assert!(battler < 4);
            self.actions[slot] = action;
            self.battlers[slot] = battler;
        }
    }

    pub(crate) fn at(&self, slot: usize) -> Action {
        self.actions[slot]
    }

    /// Cmd_switchineffects / Cmd_jumpifpursuit match the frozen turn order,
    /// not the physical battler index or the currently running action.
    pub(crate) fn replace(&mut self, count: usize, battler: usize, action: Action) {
        for slot in 0..count {
            if self.battlers[slot] == battler {
                self.actions[slot] = action;
            }
        }
    }

    pub(crate) fn cancel_all(&mut self, count: usize) {
        self.actions[..count].fill(Action::Finished);
    }

    #[cfg(test)]
    pub(crate) fn snapshot(&self) -> ([u8; 4], [usize; 4]) {
        (self.actions.map(|action| action as u8), self.battlers)
    }
}

impl super::Battle {
    pub(super) fn select_single_actions(
        &mut self,
        player: Action,
        enemy: Action,
        player_first: bool,
    ) {
        let special = |action| matches!(action, Action::Item | Action::Switch);
        let first = player == Action::Run || special(player) || !special(enemy) && player_first;
        let choices = [(0, player), (1, enemy)];
        self.turn_actions.select(if first {
            choices
        } else {
            [choices[1], choices[0]]
        });
    }
}
