//! Cmd_trygivecaughtmonnick's CB2 handoff and battle-owned nickname buffer.
use super::{FireRedGame, Mon, ScriptOverlay};
use crate::naming_screen::NamingScreen;
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::InputState;

pub(super) struct CaughtNaming {
    pub(super) screen: NamingScreen,
}

impl CaughtNaming {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"screen":self.screen.debug()})
    }
}

impl FireRedGame {
    pub(super) fn begin_caught_naming(&mut self, mon: &Mon) {
        self.caught_naming = Some(Box::new(CaughtNaming {
            screen: NamingScreen::new_mon_nickname(mon),
        }));
        self.script_overlay = Some(ScriptOverlay::CaughtNaming);
    }

    pub(super) fn tick_caught_naming(&mut self, input: &InputState) {
        let Some(mut host) = self.caught_naming.take() else {
            return;
        };
        match host.screen.loading_stage() {
            Some(1) => self.native_free_field_message_windows(),
            Some(2) => {
                super::field_party_return::reset_field_palette_projection(self);
                self.battle.as_mut().unwrap().reset_caught_naming_palette();
            }
            Some(3) => self.battle.as_mut().unwrap().reset_caught_naming_sprites(),
            Some(4) => self.native_field_tasks.reset(),
            _ => {}
        }
        let result = host.screen.tick(input, &mut self.sfx);
        if let Some(name) = result.commit {
            // caughtMonNick is private battle scratch, not gStringVar2/3.
            // Only DisplaySentToPCMessage expands those shared buffers.
            if self.party.len() >= 6 {
                let text = self
                    .caught_pc_transfer_native_named(name)
                    .expect("ball admission reserved a free PC slot");
                self.native_enable_text_speedup();
                host.screen.show_pc_transfer_message(
                    text.raw,
                    self.text_speed,
                    self.native_text_flags(),
                );
            }
        }
        if result.returned {
            // MainState_Exit frees naming now. Its saved BattleMainCB2 runs
            // only in the next main loop, after CB1 commits caughtMonNick.
            self.battle
                .as_mut()
                .unwrap()
                .begin_caught_naming_return(host.screen.destination().to_owned());
            self.script_overlay = None;
            return;
        }
        self.caught_naming = Some(host);
    }

    pub(super) fn draw_caught_naming(&mut self, fb: &mut FrameBuffer) -> bool {
        let Some(host) = self.caught_naming.take() else {
            return false;
        };
        if host.screen.shows_previous_screen() {
            self.draw(fb);
        } else {
            host.screen.draw(fb);
        }
        self.caught_naming = Some(host);
        true
    }
}
