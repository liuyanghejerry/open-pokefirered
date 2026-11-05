//! Commands borrow the current battle's resource and task pools. Data replies
//! are copied once by the controller and installed by the next script pass.
use super::{Battle, Command, FieldTasks, Pokedex, Reason, Replacement, SfxBus};
use crate::battle_sendout::Controller;

impl Battle {
    pub(super) fn single_replacement_controllers(
        &mut self,
        r: &mut Replacement,
        dex: &Pokedex,
        tasks: &mut FieldTasks,
        sfx: &mut SfxBus,
        seen: &[String],
        caught: &[String],
    ) {
        let growth = dex.growth();
        if let Some((b, command)) = r.command.take() {
            match command {
                Command::Text => {
                    self.native_sendout
                        .as_mut()
                        .unwrap()
                        .owner
                        .state
                        .controllers[usize::from(b)] = Controller::WaitTextPrinter;
                }
                Command::GeneralAnimation(animation) => self.sendout_host(tasks,sfx,&growth,seen,caught).unwrap().command_general_animation(b,animation),
                Command::Status => {
                    if b == 0 {
                        self.party[0].status = self.player.status;
                    }
                    self.ack_single_replacement(b);
                }
                Command::HeldItem => {
                    let item = if b == 0 { self.player.held_item.clone() } else { self.enemy.held_item.clone() };
                    self.write_single_item_packet(usize::from(b), item);
                    self.ack_single_replacement(b);
                }
                Command::HeldItems(items) => {
                    // Cmd_tryswapitems/STEAL_ITEM emit both packets before
                    // the ascending controller pass. The actor's packet is
                    // the received item, not its still-empty live Mon.
                    for (id, item) in items.into_iter().enumerate() {
                        self.write_single_item_packet(id, item);
                        self.ack_single_replacement(id as u8);
                    }
                }
                Command::StatusIcon => {
                    if sfx.native_se_playing() {
                        r.sound_wait += 1;
                        if r.sound_wait <= 90 {
                            r.command = Some((b, Command::StatusIcon));
                            return;
                        }
                        sfx.request(crate::sfx::SfxRequest::stop_se_players());
                    }
                    r.sound_wait = 0;
                    let status = if b == 0 { self.player.status } else { self.enemy.status };
                    self.sendout_host(tasks, sfx, &growth, seen, caught).unwrap()
                        .update_status_icon(b, status);
                    // CompleteOnFinishedStatusAnimation is the next CB1,
                    // after this handler clears statusAnimActive.
                    self.native_sendout.as_mut().unwrap().owner.state.controllers[usize::from(b)] = Controller::StatusIcon;
                    r.icon_ack = Some(b);
                }
                Command::GetData => {
                    r.packet = Some(if r.player {
                        self.party[r.slot].clone()
                    } else {
                        self.enemy_queue[r.slot].clone()
                    });
                    self.ack_single_replacement(b);
                }
                Command::Return => {
                    let mut host = self
                        .sendout_host(tasks, sfx, &growth, seen, caught)
                        .unwrap();
                    if r.reason == Reason::BatonPass {
                        host.command_return_to_ball_immediate(b);
                    } else {
                        host.command_return_to_ball(b);
                    }
                }
                Command::DrawSummary => self
                    .sendout_host(tasks, sfx, &growth, seen, caught)
                    .unwrap()
                    .command_draw_party_summary(b, 1),
                Command::HideSummary => self
                    .sendout_host(tasks, sfx, &growth, seen, caught)
                    .unwrap()
                    .command_hide_party_summary(b),
                Command::SwitchIn => {
                    self.sendout_host(tasks, sfx, &growth, seen, caught)
                        .unwrap()
                        .command_switch_in(b, r.party_index, r.reason == Reason::BatonPass);
                }
                Command::HealthBar(damage) => self
                    .sendout_host(tasks, sfx, &growth, seen, caught)
                    .unwrap()
                    .command_health_bar(b, damage),
                Command::Hp => {
                    if b == 0 {
                        self.party[0].hp = self.player.hp;
                    }
                    self.ack_single_replacement(b);
                }
                Command::Visible(visible) => {
                    let owner = &mut self.native_sendout.as_mut().unwrap().owner;
                    if let Some(sprite) = owner.live_battler_sprite(b) {
                        owner.sprites.slot_mut(sprite).invisible = !visible;
                    }
                    self.ack_single_replacement(b);
                }
                Command::FaintCry => self
                    .sendout_host(tasks, sfx, &growth, seen, caught)
                    .unwrap()
                    .command_faint_cry(b),
                Command::Faint => self
                    .sendout_host(tasks, sfx, &growth, seen, caught)
                    .unwrap()
                    .command_faint(b),
            }
        } else {
            self.sendout_host(tasks, sfx, &growth, seen, caught)
                .unwrap()
                .run_controllers();
            if let Some(b) = r.icon_ack.take() { self.ack_single_replacement(b); }
            if let Some(text) = &mut self.native_text {
                text.controller();
            }
            if let Some(done) = self.oak_run_warning_controller() {
                if done {self.ack_single_replacement(u8::from(!r.player));}
            } else {
                if self.native_text.as_ref().is_some_and(|text| text.complete()) {
                    for b in 0..2 {
                        if self.native_sendout.as_ref().unwrap().owner.state.controllers[usize::from(b)]
                            == Controller::WaitTextPrinter {
                            self.ack_single_replacement(b);
                        }
                    }
                }
            }
        }
    }

    fn ack_single_replacement(&mut self, b: u8) {
        let state = &mut self.native_sendout.as_mut().unwrap().owner.state;
        state.exec_mask &= !(1 << b);
        state.completed_mask |= 1 << b;
        state.controllers[usize::from(b)] = Controller::RunCommand;
    }
}
