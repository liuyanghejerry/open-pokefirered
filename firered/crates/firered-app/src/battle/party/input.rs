//! Frozen ChoosePokemon restrictions, action menu and deferred response.
use super::{Block, Menu, Purpose, Response};
use crate::battle::{Battle, BattlePhase, Step};
use crate::party_menu::battle_summary::Summary;
use crate::party_menu::input::CANCEL;
use crate::party_menu::video::Refusal;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{abilities, Pokedex, TypeChart};

impl Battle {
    pub(super) fn single_party_block(&self) -> Option<Block> {
        if self.player_trapped > 0 || self.player_locked || self.player_ingrain {
            return Some(Block::Trapped);
        }
        if !abilities::prevents_switch(
            self.enemy.ability.as_deref(),
            self.player.ability.as_deref(),
            self.is_type(&self.player, self.flying_type_id),
            self.is_type(&self.player, self.steel_type_id),
        ) {
            return None;
        }
        let ability =
            firered_data::studio_abilities::display_name(self.enemy.ability.as_deref().unwrap());
        let mut raw = firered_data::field_text_native::literal(if self.is_trainer {
            "Foe "
        } else {
            "Wild "
        })
        .unwrap();
        raw.pop();
        raw.extend(
            firered_data::hall_of_fame::encode_nickname(&self.enemy)
                .into_iter()
                .take_while(|&b| b != 255),
        );
        let suffix =
            firered_data::field_text_native::literal(&format!("'s {ability}\nprevents switching!"))
                .unwrap();
        raw.extend_from_slice(&suffix[..suffix.len() - 1]);
        raw.extend_from_slice(&[0xfb, 0xff]);
        Some(Block::Ability {
            raw,
            display: format!("{}'s {ability}\nprevents switching!", self.foe_name()),
        })
    }

    pub(super) fn single_party_input(
        &mut self,
        menu: &mut Menu,
        input: &InputState,
        readkeys: bool,
    ) {
        let video = menu.video.as_mut().expect("ready party has native video");
        if menu.refusal {
            if video.refusal_finished() {
                video.return_after_refusal();
                menu.refusal = false;
                self.switch_msg = None;
            }
            return;
        }
        let repeated = if readkeys {
            crate::game::repeated_keys()
        } else {
            input.pressed_mask()
        };
        let select = crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT);
        let action = if let Some(mut row) = menu.action {
            let summary_only = menu.party.len() == 1 || menu.party[usize::from(menu.cursor)].is_egg;
            let count = if summary_only { 2 } else { 3 };
            if !input.is_just_pressed(GbButton::A) {
                if input.is_just_pressed(GbButton::B) {
                    video.cancel_actions();
                    menu.action = None;
                    self.pending_sfx.push(select);
                    return;
                }
                let direction = repeated & 0xf0;
                let next = match direction {
                    0x40 => row.saturating_sub(1),
                    0x80 => (row + 1).min(count - 1),
                    _ => row,
                };
                if row != next {
                    self.pending_sfx.push(select);
                    row = next;
                }
                if matches!(direction, 0x40 | 0x80) {
                    video.move_action_cursor(row);
                }
                menu.action = Some(row);
                return;
            }
            self.pending_sfx.push(select);
            menu.action = None;
            row + usize::from(summary_only) // 0=send, 1=summary, 2=cancel
        } else {
            let before = menu.cursor;
            let mode = if readkeys {
                crate::game::input_button_mode()
            } else {
                0
            };
            let button = menu.navigation.buttons(
                &mut menu.cursor,
                menu.party.len() as u8,
                input.pressed_mask(),
                repeated,
                crate::mailbox_party_input::lr_from_repeat(mode, repeated),
            );
            if before != menu.cursor {
                self.pending_sfx.push(select.clone());
            }
            match button {
                1 => {
                    menu.action = Some(0);
                    video.open_actions(
                        menu.party.len() == 1 || menu.party[usize::from(menu.cursor)].is_egg,
                    );
                    self.pending_sfx.push(select);
                }
                2 if matches!(menu.purpose, Purpose::Switch | Purpose::Shift) => {
                    menu.cursor = CANCEL;
                    self.pending_sfx.push(select);
                    menu.close(Response::Cancel);
                }
                2 => self
                    .pending_sfx
                    .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_FAILURE)),
                _ => {}
            }
            return;
        };
        match action {
            2 => video.cancel_actions(),
            1 => menu.summary = Some(Summary::new(usize::from(menu.cursor), self.text_speed)),
            _ => {
                video.remove_actions();
                let index = usize::from(menu.cursor);
                let reason = if menu.party[index].hp == 0 {
                    Some((index, Refusal::NoEnergy))
                } else if index == 0 {
                    Some((index, Refusal::AlreadyInBattle))
                } else if matches!(menu.block, Some(Block::Trapped)) {
                    Some((0, Refusal::CantSwitch))
                } else {
                    None
                };
                if let Some((index, reason)) = reason {
                    let name = menu.party[index].display_name();
                    self.switch_msg = Some(match reason {
                        Refusal::NoEnergy => format!("{name} has no energy\nleft to battle!"),
                        Refusal::AlreadyInBattle => format!("{name} is already\nin battle!"),
                        Refusal::CantSwitch => format!("{name} can't be switched\nout!"),
                        Refusal::AlreadySelected => unreachable!("single has no partner choice"),
                    });
                    video.refuse(&menu.party[index], reason, self.text_speed);
                    menu.refusal = true;
                } else if let Some(Block::Ability { raw, display }) = &menu.block {
                    self.switch_msg = Some(display.clone());
                    video.refuse_raw(raw.clone(), self.text_speed);
                    menu.refusal = true;
                } else {
                    menu.close(Response::Member(index));
                }
            }
        }
    }

    pub(super) fn complete_single_party_response(
        &mut self,
        purpose: Purpose,
        response: Response,
        dex: &Pokedex,
        chart: &TypeChart,
    ) {
        self.switch_msg = None;
        match response {
            Response::Cancel => {
                if purpose == Purpose::Shift {
                    self.script_pos += 1;
                    self.phase = BattlePhase::Resolving { t: 0 };
                    self.apply_step_text();
                } else {
                    assert_eq!(purpose, Purpose::Switch);
                    self.phase = BattlePhase::Menu;
                    self.cursor = 2;
                }
            }
            Response::Member(index) => {
                self.switch_cursor = index;
                if purpose == Purpose::Required {
                    self.single_required_switch = false;
                    self.single_replacement_entry = true;
                    self.script[self.script_pos] = Step::ReplaceSingleFainted { player:true, slot: index };
                    self.phase = BattlePhase::Resolving { t: 0 };
                } else if purpose == Purpose::Shift {
                    self.script[self.script_pos] = Step::SingleShiftSwitch { slot: index };
                    self.phase = BattlePhase::Resolving { t: 0 };
                } else if purpose == Purpose::BatonPass {
                    self.script[self.script_pos] = Step::CompleteBatonPass {
                        player: true,
                        slot: index,
                    };
                    self.phase = BattlePhase::Resolving { t: 0 };
                } else {
                    self.pending_switch = Some(index);
                    self.phase = BattlePhase::Resolving { t: 0 };
                    self.script = self.begin_live_turn(dex, chart, "STRUGGLE", true);
                    self.script_pos = 0;
                }
                self.apply_step_text();
            }
        }
    }
}
