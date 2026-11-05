//! Original FieldUseFunc_Repel / Task_UseRepel callback order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Task {
    Start,
    WaitSound,
    Message,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Effect {
    PlaySound,
    RecordUse,
    SetSteps,
    RemoveItem,
    Recount,
    Clamp,
    CopyItemName,
    ExpandUsedText,
    PrintUsed,
    PrintLinger,
}
impl Task {
    pub(super) fn step(&mut self, steps: u32, sound_playing: bool) -> &'static [Effect] {
        use Effect::*;
        match self {
            Self::Start if steps == 0 => {
                *self = Self::WaitSound;
                &[PlaySound]
            }
            Self::Start => {
                *self = Self::Message;
                &[PrintLinger]
            }
            Self::WaitSound if !sound_playing => {
                *self = Self::Message;
                &[
                    RecordUse,
                    SetSteps,
                    RemoveItem,
                    Recount,
                    Clamp,
                    CopyItemName,
                    ExpandUsedText,
                    PrintUsed,
                ]
            }
            _ => &[],
        }
    }
}

#[derive(serde::Deserialize)]
pub(super) struct Item {
    pub name: String,
    pub steps: u16,
}
#[derive(serde::Deserialize)]
pub(super) struct Data {
    pub items: Vec<Item>,
    pub used_text: Vec<u8>,
    pub linger_text: Vec<u8>,
    pub sound: u16,
}
pub(super) fn data() -> &'static Data {
    static DATA: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/field_repel_native/data.json"))
            .expect("original Repel data")
    })
}
pub(super) fn used_text(player: &str, item: &str) -> Vec<u8> {
    let template = &data().used_text;
    let mut out = Vec::new();
    let mut at = 0;
    while at < template.len() {
        let byte = template[at];
        at += 1;
        if byte == 0xfd {
            let id = template[at];
            at += 1;
            let text = match id {
                1 => player,
                3 => item,
                _ => unreachable!("extracted Repel placeholder"),
            };
            let raw = firered_data::quest_log::text::encode_name(text);
            out.extend(raw.into_iter().take_while(|b| *b != 255));
        } else {
            out.push(byte);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repel_callbacks_match_original_c_effect_order_and_sound_wait() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../assets/field_repel_native/original/cases.json"
        ))
        .unwrap();
        for row in rows {
            let mut task = Task::Start;
            let mut steps = row["steps_in"].as_u64().unwrap() as u32;
            let effect_steps = row["effect_steps"].as_u64().unwrap() as u32;
            let busy = row["busy"].as_array().unwrap();
            let mut traces = vec![];
            for value in busy {
                let effects = task.step(steps, value.as_bool().unwrap());
                if effects.contains(&Effect::SetSteps) {
                    steps = effect_steps;
                }
                traces.push(serde_json::json!({"task":match task{Task::Start=>0,Task::WaitSound=>1,Task::Message=>2},"steps":steps,"effects":effects.iter().map(|e|*e as u8).collect::<Vec<_>>()}));
            }
            assert_eq!(serde_json::json!(traces), row["trace"], "{row}");
        }
    }
}
