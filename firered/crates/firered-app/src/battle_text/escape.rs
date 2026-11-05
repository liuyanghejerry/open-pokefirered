//! Original escape strings, including PLAY_SE and the paragraph confirmation.
use super::double_intro::Text;

pub(crate) fn text(flee_type: u8, battler: u8, name: &str, item: &str, ability: &str) -> Text {
    let name: String = name.chars().take(10).collect();
    let name = if battler == 0 {
        name
    } else {
        format!("Wild {name}")
    };
    let (template, display, id): (&[u8], String, u16) = match flee_type {
        1 => (
            include_bytes!("../../../../assets/battle_native_text/escape_item.bin"),
            format!("{name} fled\nusing its {item}!"),
            338,
        ),
        2 => (
            include_bytes!("../../../../assets/battle_native_text/escape_ability.bin"),
            format!("{name} fled\nusing {ability}!"),
            339,
        ),
        _ => (
            include_bytes!("../../../../assets/battle_native_text/escape_speed.bin"),
            "Got away safely!".into(),
            223,
        ),
    };
    expand(
        template,
        id,
        battler,
        display,
        &[(0x0f, &name), (0x16, item), (0x18, ability)],
    )
}

pub(crate) fn refusal(id: u16, foe: &str, ability: &str) -> Text {
    let (template, display): (&[u8], String) = match id {
        33 => (
            include_bytes!("../../../../assets/battle_native_text/escape_prevented.bin"),
            format!("{foe} prevents\nescape with {ability}!"),
        ),
        225 => (
            include_bytes!("../../../../assets/battle_native_text/escape_trainer.bin"),
            "No! There's no running\nfrom a TRAINER battle!".into(),
        ),
        226 => (
            include_bytes!("../../../../assets/battle_native_text/escape_forbidden.bin"),
            "Can't escape!".into(),
        ),
        227 => (
            include_bytes!("../../../../assets/battle_native_text/escape_tutorial.bin"),
            String::new(),
        ),
        _ => unreachable!("RUN selection string"),
    };
    expand(template, id, 0, display, &[(0x13, foe), (0x1a, ability)])
}

pub(crate) fn opponent(name: &str, failed: bool) -> Text {
    let name: String = name.chars().take(10).collect();
    let prefix = format!("Wild {name}");
    let (template, display, id): (&[u8], String, u16) = if failed {
        (
            include_bytes!("../../../../assets/battle_native_text/escape_opponent_failed.bin"),
            format!("{prefix} can't escape!"),
            357,
        )
    } else {
        (
            include_bytes!("../../../../assets/battle_native_text/escape_opponent.bin"),
            format!("Wild {name} fled!"),
            224,
        )
    };
    expand(template, id, 1, display, &[(0, &name), (0x0f, &prefix)])
}

fn expand(template: &[u8], id: u16, battler: u8, display: String, values: &[(u8, &str)]) -> Text {
    let mut raw = Vec::new();
    let mut at = 0;
    while at < template.len() {
        if template[at] == 0xfd {
            let value = values
                .iter()
                .find(|(token, _)| *token == template[at + 1])
                .expect("known escape placeholder")
                .1;
            raw.extend(super::expanded(value));
            at += 2;
        } else {
            raw.push(template[at]);
            at += 1;
        }
    }
    Text {
        raw,
        display,
        id,
        battler,
    }
}
