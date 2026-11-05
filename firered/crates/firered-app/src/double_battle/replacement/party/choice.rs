//! ChoosePokemon's admission packet and response for voluntary switching.
use super::*;
use crate::party_menu::video::Refusal;
use firered_data::{field_text_native as text, TypeChart};

#[derive(Clone, Copy, Debug)]
pub(super) enum Block {
    Trapped,
    Ability {
        battler: usize,
        ability: &'static str,
    },
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Purpose {
    Replacement,
    Switch {
        slot: usize,
        block: Option<Block>,
        already_selected: Option<usize>,
    },
}

impl Purpose {
    pub(super) fn is_switch(self) -> bool {
        matches!(self, Self::Switch { .. })
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Response {
    Member(usize),
    Cancel,
}

impl DoubleBattle {
    pub(in crate::double_battle) fn open_switch_party_transition(
        &mut self,
        dex: &Pokedex,
        slot: usize,
    ) {
        if !self.replacement.connected {
            return;
        }
        // battle_main.c freezes this ChoosePokemon packet before the menu.
        // Binding/Ingrain takes precedence over ability checks; blocked
        // packets do not carry the partner's already-selected party index.
        let actor = &self.player[slot];
        let block = if actor.bound > 0 || actor.trapped || actor.rooted {
            Some(Block::Trapped)
        } else {
            self.switch_blocker(dex, slot)
                .map(|(battler, ability)| Block::Ability { battler, ability })
        };
        let already_selected = block
            .is_none()
            .then(|| {
                self.pending[1 - slot]
                    .as_ref()
                    .filter(|action| action.is_switch)
                    .map(|action| action.target)
            })
            .flatten();
        self.open_party_transition(
            Purpose::Switch {
                slot,
                block,
                already_selected,
            },
            None,
        );
    }

    pub(in crate::double_battle) fn ordinary_party_slot(&self) -> Option<usize> {
        match self.replacement.menu.as_ref()?.purpose {
            Purpose::Switch { slot, .. } => Some(slot),
            Purpose::Replacement => None,
        }
    }

    pub(in crate::double_battle) fn cancel_switch_party(&mut self) {
        assert!(self.ordinary_party_slot().is_some());
        self.cursor = BENCH_CANCEL; // HandleChooseMonCancel also moves to CANCEL.
        self.close_party_with_response(Response::Cancel);
    }

    /// HP, already-in-battle, and egg checks precede this original tail of
    /// TrySwitchInPokemon. No gameplay changes while the message is printing.
    pub(in crate::double_battle) fn refuse_switch_party_choice(&mut self, index: usize) -> bool {
        let Some(menu) = self.replacement.menu.as_ref() else {
            return false;
        };
        let Purpose::Switch {
            slot,
            block,
            already_selected,
        } = menu.purpose
        else {
            return false;
        };
        let (mon_index, reason, display) = if already_selected == Some(index) {
            (
                index,
                Refusal::AlreadySelected,
                format!(
                    "{} has already been\nselected.",
                    self.player_party[index].display_name()
                ),
            )
        } else {
            match block {
                None => return false,
                Some(Block::Trapped) => {
                    let active = self.slot_party_index[slot];
                    (
                        active,
                        Refusal::CantSwitch,
                        format!(
                            "{} can't be switched\nout!",
                            self.player_party[active].display_name()
                        ),
                    )
                }
                Some(Block::Ability { battler, ability }) => {
                    // SetMonPreventsSwitchingString / gText_PkmnsXPreventsSwitching:
                    // the battle-string form ends in PROMPT_CLEAR (FB), unlike
                    // ordinary party refusals' PAUSE_UNTIL_PRESS (FC09).
                    let (side, bearer) = battler_at(battler);
                    let mon = if side == Side::Player {
                        &self.player_party[self.slot_party_index[bearer]]
                    } else {
                        &self.enemy[bearer].mon
                    };
                    let prefix = if side == Side::Enemy { "Foe " } else { "" };
                    let ability = firered_data::studio_abilities::display_name(ability);
                    let display = format!(
                        "{prefix}{}'s {ability}\nprevents switching!",
                        mon.display_name()
                    );
                    let mut raw = text::literal(prefix).expect("original foe prefix");
                    raw.pop();
                    raw.extend(
                        firered_data::hall_of_fame::encode_nickname(mon)
                            .into_iter()
                            .take_while(|&b| b != 255),
                    );
                    let suffix =
                        text::literal(&format!("'s {ability}")).expect("original ability name");
                    raw.extend_from_slice(&suffix[..suffix.len() - 1]);
                    raw.push(0xfe);
                    let suffix = text::literal("prevents switching!").unwrap();
                    raw.extend_from_slice(&suffix[..suffix.len() - 1]);
                    raw.extend_from_slice(&[0xfb, 0xff]);
                    self.required_refusal = true;
                    self.bench_msg = Some(display);
                    let speed = self.text_speed;
                    self.required_party_video_mut()
                        .unwrap()
                        .refuse_raw(raw, speed);
                    return true;
                }
            }
        };
        self.required_refusal = true;
        self.bench_msg = Some(display);
        self.required_party_refuse(mon_index, reason);
        true
    }

    pub(super) fn complete_party_response(
        &mut self,
        purpose: Purpose,
        response: Response,
        dex: &Pokedex,
        chart: &TypeChart,
    ) {
        match (purpose, response) {
            (Purpose::Replacement, Response::Member(index)) => {
                self.commit_required_party_selection(dex, index)
            }
            (Purpose::Replacement, Response::Cancel) => {
                unreachable!("mandatory replacement cannot cancel")
            }
            (Purpose::Switch { slot, .. }, response) => {
                // Ordinary action rendering resumes, but the physical
                // resource/palette owner survives the menu's callback.
                if let Some(scene) = self.replacement.menu_scene.take() {
                    self.replacement.idle_scene = Some(scene);
                }
                self.required_action_cursor = None;
                self.required_refusal = false;
                self.bench_msg = None;
                self.bench_picking = false;
                match response {
                    Response::Member(index) => self.choose_switch(dex, chart, slot, index),
                    Response::Cancel => {
                        self.cursor = 2; // each battler retains its POKéMON action cursor
                        self.action_list = true;
                        self.bounce_t = Some(0);
                    }
                }
            }
        }
    }
}
