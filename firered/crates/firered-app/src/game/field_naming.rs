//! Field nickname specials, their saved callback, and local field restoration.
//! Naming edits STR_VAR_2; only Change{Box}PokemonNickname_CB writes the mon.
use super::field_party_return::{reset_field_palette_projection, FieldReturn};
use super::{FireRedGame, NameTarget, ScriptEngine, ScriptOverlay};
use crate::naming_screen::NamingScreen;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;

enum Phase {
    Naming(NamingScreen),
    Commit,
    Return(FieldReturn),
}

pub(super) struct FieldNaming {
    target: NameTarget,
    phase: Phase,
}

impl FieldNaming {
    pub(super) fn naming(&self) -> Option<&NamingScreen> {
        match &self.phase {
            Phase::Naming(naming) => Some(naming),
            _ => None,
        }
    }

    pub(super) fn debug(&self) -> serde_json::Value {
        let (scene, returning) = match &self.phase {
            Phase::Naming(_) => ("Naming", None),
            Phase::Commit => ("Commit", None),
            Phase::Return(r) => (
                "Return",
                Some(serde_json::json!({
                "stage":r.state,"weather_active":r.weather_fading_in,
                "palette_active":r.fade.as_ref().is_some_and(|f|f.active()),
                "visible":r.visible})),
            ),
        };
        serde_json::json!({"scene":scene,"naming":self.naming().map(NamingScreen::debug),
            "field_return":returning})
    }
}

impl FireRedGame {
    pub(super) fn begin_field_naming(&mut self, target: NameTarget, caller: ScriptEngine) {
        let mon = match target {
            NameTarget::Party(slot) => self.party.get(slot),
            NameTarget::Boxed(box_id, slot) => {
                self.pc_boxes.get(box_id).and_then(|b| b.get_slot(slot))
            }
        };
        let Some(mon) = mon.filter(|_| self.field_naming.is_none()) else {
            self.script_field_engine_fault(Some(caller), "Invalid field nickname entry".into());
            return;
        };
        let naming = NamingScreen::new_mon_nickname(mon);
        // Both buffers are copied by the special, before CB2_LoadNamingScreen.
        // Empty legacy save nicknames mean the native species display name.
        self.script_strings[2] = naming.destination().to_owned();
        self.script_strings[1] = naming.destination().to_owned();
        self.field_naming = Some(Box::new(FieldNaming {
            target,
            phase: Phase::Naming(naming),
        }));
        self.script_overlay = Some(ScriptOverlay::FieldNaming);
        // DoNamingScreen only installs CB2. The script still executes its own
        // following waitstate in the field callback that invoked this special.
    }

    pub(super) fn tick_field_naming(&mut self, input: &InputState) {
        let Some(mut host) = self.field_naming.take() else {
            return;
        };
        match &mut host.phase {
            Phase::Naming(naming) => {
                match naming.loading_stage() {
                    Some(1) => self.native_free_field_message_windows(),
                    Some(2) => reset_field_palette_projection(self),
                    Some(4) => self.native_field_tasks.reset(),
                    _ => {}
                }
                let result = naming.tick(input, &mut self.sfx);
                if let Some(name) = result.commit {
                    self.script_strings[1] = name;
                }
                if result.returned {
                    // MainState_Exit frees naming and schedules, rather than
                    // calls, ChangePokemonNickname_CB / its boxed equivalent.
                    host.phase = Phase::Commit;
                }
            }
            Phase::Commit => {
                // The original saved callback reads the selection globals
                // again; the naming icon/initial buffer were frozen on entry.
                let target = match host.target {
                    NameTarget::Party(_) => {
                        NameTarget::Party(usize::from(self.vars.get("VAR_0x8004")))
                    }
                    NameTarget::Boxed(_, _) => NameTarget::Boxed(
                        usize::from(self.vars.get("VAR_MON_BOX_ID")),
                        usize::from(self.vars.get("VAR_MON_BOX_POS")),
                    ),
                };
                self.set_name_target_nickname(target, self.script_strings[1].clone());
                // This saved callback calls ReturnToField immediately, which
                // installs ReturnToFieldLocal without running loader state 0.
                host.phase = Phase::Return(FieldReturn::new());
            }
            Phase::Return(returning) => {
                if returning.step(self) {
                    return;
                }
            }
        }
        self.field_naming = Some(host);
    }

    pub(super) fn field_naming_vblank(&mut self) {
        let Some(mut host) = self.field_naming.take() else {
            return;
        };
        if let Phase::Return(returning) = &mut host.phase {
            returning.vblank(self);
        }
        self.field_naming = Some(host);
    }

    pub(super) fn draw_field_naming(&mut self, fb: &mut FrameBuffer) -> bool {
        let Some(host) = self.field_naming.take() else {
            return false;
        };
        match &host.phase {
            Phase::Naming(naming) if naming.shows_previous_screen() => self.draw(fb),
            Phase::Naming(naming) => naming.draw(fb),
            Phase::Commit => fb.clear(Rgba::BLACK),
            Phase::Return(returning) if returning.state < 5 => fb.clear(Rgba::BLACK),
            Phase::Return(returning) => {
                self.draw(fb);
                super::field_tutor_game::blend_field(fb, returning.visible);
            }
        }
        self.field_naming = Some(host);
        true
    }
}
