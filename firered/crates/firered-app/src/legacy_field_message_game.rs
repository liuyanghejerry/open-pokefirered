//! Decoded Legacy script statements using the same raw field printer as Native.
//! No decorative Dialogue, duplicate printer clock, source-error fallback or
//! callback timer. Window0 and Task80 remain owned by FieldMessageBox.
use super::*;
use firered_data::field_text_native as text;

#[derive(Default)]
pub(super) struct LegacyFieldText {
    pub(super) fault: Option<String>,
    buffer4: Option<QualifiedBuffer>,
}
struct QualifiedBuffer {
    decoded: String,
    raw: Vec<u8>,
}
/// Complete three-command data/event_scripts.s1166-1169. This source is shared
/// rather than synthesizing an A or clearing the waiting caller's flag.
pub(super) fn cancel_script(label: &str) -> Option<&'static firered_data::object_scripts::Script> {
    use std::{collections::HashMap, sync::OnceLock};
    static SCRIPT: OnceLock<firered_data::object_scripts::Script> = OnceLock::new();
    (label == "EventScript_CancelMessageBox").then(|| {
        SCRIPT.get_or_init(|| {
            use firered_data::object_scripts::{Script, Stmt};
            Script {
                runnable: true,
                stmts: HashMap::from([(
                    "EventScript_CancelMessageBox",
                    vec![
                        Stmt {
                            cmd: "special",
                            args: vec!["DoPicboxCancel"],
                        },
                        Stmt {
                            cmd: "release",
                            args: vec![],
                        },
                        Stmt {
                            cmd: "end",
                            args: vec![],
                        },
                    ],
                )]),
            }
        })
    })
}
impl FireRedGame {
    pub(super) fn script_field_text_context(&self) -> Result<text::Context, String> {
        Ok(text::Context {
            player: text::literal_buffer(&self.player_name)?,
            rival: text::literal_buffer(&self.rival_name)?,
            strings: [
                self.script_strings.buffer(0)?,
                self.script_strings.buffer(1)?,
                self.script_strings.buffer(2)?,
            ],
            female: self.player_female,
        })
    }
    /// Resolve current caller pointer and owned authored override before touching
    /// any printer/task/window. Original labels never go through text_lines.
    pub(super) fn prepare_script_field_message(
        &self,
        run: &ScriptRun,
        operand: &str,
    ) -> Result<(String, Vec<u8>), String> {
        let label = if matches!(operand, "0" | "0x0" | "0x00") {
            run.text_pointer
                .as_deref()
                .ok_or("message0 lacks caller text pointer")?
        } else {
            operand
        };
        let source = if let Some(authored) = self
            .studio_scene_draft
            .as_ref()
            .and_then(|draft| draft.texts.get(label))
        {
            // A real current override wins even when the original label exists.
            text::authored_source(authored).map_err(|e| format!("{label}: authored source: {e}"))?
        } else if label == "gStringVar4" {
            self.script_field_buffer4_source()?
        } else {
            text::current_source(label).map_err(|e| format!("{label}: {e}"))?
        };
        Ok((
            label.to_owned(),
            self.admit_script_field_source(label, &source)?,
        ))
    }
    fn script_field_buffer4_source(&self) -> Result<Vec<u8>, String> {
        if let Some(buffer) = self
            .legacy_field_text
            .buffer4
            .as_ref()
            .filter(|buffer| buffer.decoded == self.string_var4)
        {
            return Ok(buffer.raw.clone());
        }
        // Declared/generated source is never retried as literal text after a
        // syntax failure. Names and STR_VAR_n have their literal-only API.
        text::authored_source(&self.string_var4)
            .map_err(|e| format!("gStringVar4: generated source: {e}"))
    }
    fn admit_script_field_source(&self, label: &str, source: &[u8]) -> Result<Vec<u8>, String> {
        text::validate_encoded_source(source).map_err(|e| format!("{label}: {e}"))?;
        let raw = text::expand(source, &self.script_field_text_context()?)
            .map_err(|e| format!("{label}: original expansion: {e}"))?;
        let (font, fg) = self.script_field_message_style();
        crate::mail_message::MailMessage::admit_field_raw(&raw, font, fg)
            .map_err(|e| format!("{label}: expanded field admission: {e:?}"))?;
        Ok(raw)
    }
    pub(super) fn legacy_field_text_source_buffer4(&self) -> Result<Vec<u8>, String> {
        self.admit_script_field_source("gStringVar4", &self.script_field_buffer4_source()?)
    }
    pub(super) fn legacy_set_buffer4_original(&mut self, label: &str) -> Result<(), String> {
        let raw = text::current_source(label)?;
        text::validate_encoded_source(&raw)?;
        let decoded = firered_data::text_lines::line(label)
            .ok_or_else(|| format!("qualified original buffer lacks debug source {label}"))?
            .to_owned();
        self.legacy_field_text.buffer4 = Some(QualifiedBuffer {
            decoded: decoded.clone(),
            raw,
        });
        self.string_var4 = decoded;
        Ok(())
    }
    pub(super) fn legacy_set_buffer4_authored(&mut self, source: String) -> Result<(), String> {
        let raw = text::authored_source(&source)?;
        self.legacy_field_text.buffer4 = Some(QualifiedBuffer {
            decoded: source.clone(),
            raw,
        });
        self.string_var4 = source;
        Ok(())
    }
    /// A native service owns the encoded source. Its display projection is
    /// diagnostic only: the field printer receives raw bytes, including the
    /// Easy Chat formatter's trailing spaces and PROMPT_SCROLL.
    pub(super) fn legacy_set_buffer4_native(&mut self, raw: Vec<u8>, display: String) -> Result<(), String> {
        text::validate_encoded_source(&raw)?;
        self.legacy_field_text.buffer4 = Some(QualifiedBuffer { decoded: display.clone(), raw });
        self.string_var4 = display;
        Ok(())
    }
    pub(super) fn record_legacy_text_fault(&mut self, error: String) {
        self.note_script_gap(&error);
        self.legacy_field_text.fault = Some(error);
        // A named paused caller is inspectable; do not drop it, print nothing
        // as success, enable an unrelated Native bank or retry another printer.
        self.script_debug_paused = true;
    }
    pub(super) fn script_field_runtime_fault(&mut self, error: String) {
        self.script_field_engine_fault(self.native_field_message_engine(), error);
    }
    pub(super) fn script_field_engine_fault(
        &mut self,
        engine: Option<ScriptEngine>,
        error: String,
    ) {
        if engine == Some(ScriptEngine::Legacy) {
            self.record_legacy_text_fault(error);
            if let Some(run) = self.script_run.as_mut() {
                run.wait = ScriptWait::FieldTextFault;
            }
        } else {
            self.native_script_fault(error);
        }
    }
    pub(super) fn legacy_field_message_command(
        &mut self,
        run: &mut ScriptRun,
        command: &str,
        arguments: &[&str],
    ) -> Option<ScriptFlow> {
        if self.legacy_field_text.fault.is_some() {
            run.wait = ScriptWait::FieldTextFault;
            return Some(ScriptFlow::Wait);
        }
        let arg = |i: usize| arguments.get(i).copied().unwrap_or("");
        match command {
            "message" | "messageautoscroll" => {
                // Same original hidden-first ordering as ShowFieldMessage.
                if !self.native_field_message.hidden() {
                    return Some(ScriptFlow::Continue);
                }
                match self
                    .prepare_script_field_message(run, arg(0))
                    .and_then(|(label, raw)| {
                        self.show_script_field_message(
                            raw,
                            command == "messageautoscroll",
                            ScriptEngine::Legacy,
                            Some(label),
                        )
                    }) {
                    Ok(_) => Some(ScriptFlow::Continue),
                    Err(error) => {
                        self.record_legacy_text_fault(error);
                        run.wait = ScriptWait::FieldTextFault;
                        Some(ScriptFlow::Wait)
                    }
                }
            }
            "special" if arg(0) == "DoPicboxCancel" => {
                match self.native_cancel_field_picture_printer() {
                    Ok(()) => Some(ScriptFlow::Continue),
                    Err(error) => {
                        self.record_legacy_text_fault(error);
                        run.wait = ScriptWait::FieldTextFault;
                        Some(ScriptFlow::Wait)
                    }
                }
            }
            "loadword" if arg(0) == "0" => {
                run.text_pointer = Some(arg(1).into());
                Some(ScriptFlow::Continue)
            }
            "callstd" => {
                let result = field_message_game::msgbox_standard_label(arg(0))
                    .ok_or_else(|| {
                        format!("unconnected Legacy standard field-message ID {}", arg(0))
                    })
                    .and_then(|label| run.call_compiled(label.into()));
                match result {
                    Ok(()) => Some(ScriptFlow::Continue),
                    Err(error) => {
                        self.record_legacy_text_fault(error);
                        run.wait = ScriptWait::FieldTextFault;
                        Some(ScriptFlow::Wait)
                    }
                }
            }
            "waitmessage" => {
                run.wait = ScriptWait::FieldPrinter;
                Some(ScriptFlow::Wait)
            }
            "closemessage" => {
                self.native_hide_field_message();
                Some(ScriptFlow::Continue)
            }
            "release" | "releaseall" => {
                // Release also performs its real field-control work in the
                // outer interpreter. Retire only this shared script resource.
                // ScrCmd_release* calls the global HideFieldMessageBox even
                // when the preceding window was registered by another engine.
                self.native_hide_field_message();
                None
            }
            "yesnobox" => match self.script_field_yes_no(ScriptEngine::Legacy) {
                Ok(true) => {
                    run.wait = ScriptWait::FieldYesNo;
                    Some(ScriptFlow::Wait)
                }
                Ok(false) => Some(ScriptFlow::Continue),
                Err(error) => {
                    self.record_legacy_text_fault(error);
                    run.wait = ScriptWait::FieldTextFault;
                    Some(ScriptFlow::Wait)
                }
            },
            _ => None,
        }
    }
    /// Original CB1 field-input cancellation replaces the script context. It
    /// does not satisfy a waitbuttonpress, close a generic textbox, or reuse a
    /// direction edge as A/B. Start-menu's separate Quest Log task is outside
    /// this direction-cancel path and is not manufactured here.
    pub(super) fn legacy_field_message_walkaway(&mut self, input: &InputState) -> bool {
        if self.battle.is_some()
            || self.double_battle.is_some()
            || self.trainer_intro.is_some()
            || self.encounter_intro.is_some()
        {
            return false;
        }
        if !self.legacy_field_window_owned()
            || !self.msgbox_cancelable
            || self.legacy_field_text.fault.is_some()
            || !self
                .script_run
                .as_ref()
                .is_some_and(|run| run.engine == ScriptEngine::Legacy)
        {
            return false;
        }
        if self.walkaway_inhibit > 0 {
            self.walkaway_inhibit -= 1;
            return false;
        }
        if !self.msgbox_walkaway_disabled
            && Self::held_direction(input).is_some_and(|direction| direction != self.actor.facing())
        {
            self.reset_script_debug_progress();
            self.msgbox_cancelable = false;
            self.msgbox_walkaway_disabled = false;
            self.native_script.input.setup();
            self.script_lock = true;
            self.script_run = Some(ScriptRun {
                ram: Default::default(),
                engine: ScriptEngine::Legacy,
                label: "EventScript_CancelMessageBox".into(),
                owner: None,
                frames: vec![("EventScript_CancelMessageBox".into(), 0)],
                last_trainer: None,
                text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
            return true;
        }
        false
    }
    pub(super) fn legacy_field_text_debug(&self) -> serde_json::Value {
        serde_json::json!({"fault":self.legacy_field_text.fault,
            "resource_owner":self.native_field_message.debug(),
            "engine":self.script_run.as_ref().map(|run|format!("{:?}",run.engine)),
            "has_decorative_dialogue":self.dialogue.as_ref().is_some_and(|d|d.script_message)})
    }
}
