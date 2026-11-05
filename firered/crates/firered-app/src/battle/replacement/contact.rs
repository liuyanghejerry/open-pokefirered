//! Color Change / Rough Skin / Cute Charm script children. Status abilities
//! use SetMoveEffect's existing data, animation, printer and icon child.
use super::{Battle, Command, Phase as OwnerPhase, Reason, Replacement, SfxBus, Step};
use firered_data::abilities::contact::Reaction;

#[derive(Default)]
pub(super) struct Script {
    phase: Phase,
    wait: u8,
}
#[derive(Default, Debug)]
enum Phase {
    #[default]
    Begin,
    DataHp,
    Caption,
    Wait,
    Return,
}

impl Script {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"wait":self.wait})
    }
}

impl Battle {
    pub(super) fn tick_single_contact(&mut self, r: &mut Replacement, sfx: &mut SfxBus) {
        let contact = self.single_replacement.contact.as_ref().unwrap();
        match r.contact.phase {
            Phase::Begin if r.reason == Reason::ContactReturn => r.contact.phase = Phase::Caption,
            Phase::Begin => match contact.reaction {
                Reaction::RoughSkin(damage) => {
                    self.native_move_marker |= (1 << 8) | (1 << 20);
                    self.emit_single_replacement_at(
                        r,
                        contact.actor,
                        Command::HealthBar(damage.min(10000) as i16),
                    );
                    r.contact.phase = Phase::DataHp;
                }
                Reaction::Infatuation => {
                    let player = contact.actor == 0;
                    let animate = self.anim_on
                        && self.native_move_marker & (1 << 7) == 0
                        && (if player {
                            self.player_sub
                        } else {
                            self.enemy_sub
                        }) == 0
                        && crate::battle::semi_target_move(self, !player).is_none();
                    if animate && sfx.native_se_playing() {
                        r.sound_wait += 1;
                        if r.sound_wait <= 90 {
                            return;
                        }
                        sfx.request(crate::sfx::SfxRequest::stop_se_players());
                    }
                    if animate {
                        r.transfer.followups.push(Step::PlayLabelAnim {
                            label: "Status_Infatuation",
                            attacker_is_player: player,
                            target_is_player: player,
                            controller_behind_substitute: false,
                        });
                    }
                    r.transfer.followups.push(Step::SingleContactReturn);
                    r.phase = OwnerPhase::Done;
                }
                Reaction::ColorChange(_) => r.contact.phase = Phase::Caption,
                Reaction::Status(_) => unreachable!("major statuses have their own child"),
            },
            Phase::DataHp => {
                let actor = self.commit_single_contact_hp();
                self.emit_single_replacement_at(r, actor, Command::Hp);
                r.contact.phase = Phase::Caption;
            }
            Phase::Caption => {
                // Cmd_printstring passes gBattlerAttacker to PrepareStringBattle.
                let actor = contact.actor;
                self.put_native_message(contact.string_id, contact.caption.clone(), &[]);
                self.emit_single_replacement_at(r, actor, Command::Text);
                r.contact.phase = Phase::Wait;
            }
            Phase::Wait => {
                r.contact.wait += 1;
                if r.contact.wait == 64 {
                    r.contact.phase = Phase::Return;
                }
            }
            Phase::Return => {
                self.finish_single_contact(&mut r.transfer.followups);
                r.phase = OwnerPhase::Done;
            }
        }
    }
}
