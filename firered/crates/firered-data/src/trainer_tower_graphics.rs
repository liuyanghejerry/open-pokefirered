//! Facility tables shared by SetTrainerTowerNPCGraphics and TrainerTowerGetOpponentTextColor.

use crate::{object_graphics::ObjectGraphics, trainer_tower::FloorSet, vars::VarStore};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

#[derive(serde::Deserialize)]
struct Tables {
    single: BTreeMap<String, String>,
    double: BTreeMap<String, [String; 2]>,
    single_female: BTreeSet<String>,
    double_female: BTreeMap<String, [bool; 2]>,
}
fn tables() -> &'static Tables {
    static TABLE: OnceLock<Tables> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/trainer_tower_graphics.json"))
            .expect("tower graphics table parses")
    })
}
fn class_key(class: &str) -> String {
    let class = class.trim().trim_end_matches(',');
    if class.starts_with("FACILITY_CLASS_") {
        class.to_string()
    } else {
        format!("FACILITY_CLASS_{class}")
    }
}
pub fn single_graphics(class: &str) -> u8 {
    ObjectGraphics::shared()
        .num(
            tables()
                .single
                .get(&class_key(class))
                .map(String::as_str)
                .unwrap_or("OBJ_EVENT_GFX_YOUNGSTER"),
        )
        .unwrap()
}
pub fn double_graphics(class: &str) -> [u8; 2] {
    let graphics = ObjectGraphics::shared();
    tables()
        .double
        .get(&class_key(class))
        .map(|pair| pair.each_ref().map(|name| graphics.num(name).unwrap()))
        .unwrap_or([graphics.num("OBJ_EVENT_GFX_YOUNGSTER").unwrap(); 2])
}

/// Doubles uses the first trainer's pair class and VAR_TEMP_3 to select a speaker.
pub fn speech_color(set: &FloorSet, trainer: usize, second: bool) -> u16 {
    let female = if set.challenge == "DOUBLE" {
        set.trainers.first()
            .and_then(|t| tables().double_female.get(&class_key(&t.class)))
            .is_some_and(|pair| pair[usize::from(second)])
    } else {
        set.trainers.get(trainer)
            .is_some_and(|t| tables().single_female.contains(&class_key(&t.class)))
    };
    u16::from(female)
}
/// SINGLE touches only slot1; DOUBLE uses the first trainer's paired class
/// and slots0/3; KNOCKOUT's three trainers write slots2/0/1. Other slots keep
/// their previous values, exactly as the original switch does.
pub fn prepare_floor_graphics(set: &FloorSet, vars: &mut VarStore) {
    match set.challenge.as_str() {
        "SINGLE" => {
            if let Some(trainer) = set.trainers.first() {
                vars.set(
                    "VAR_OBJ_GFX_ID_1",
                    u16::from(single_graphics(&trainer.class)),
                );
            }
        }
        "DOUBLE" => {
            if let Some(trainer) = set.trainers.first() {
                let [first, second] = double_graphics(&trainer.class);
                vars.set("VAR_OBJ_GFX_ID_0", u16::from(first));
                vars.set("VAR_OBJ_GFX_ID_3", u16::from(second));
            }
        }
        "KNOCKOUT" => {
            for (trainer, slot) in set.trainers.iter().take(3).zip([2, 0, 1]) {
                vars.set(
                    &format!("VAR_OBJ_GFX_ID_{slot}"),
                    u16::from(single_graphics(&trainer.class)),
                );
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trainer_tower::{floor_set, CHALLENGE_DOUBLE, CHALLENGE_KNOCKOUT, CHALLENGE_MIXED, CHALLENGE_SINGLE};

    #[test]
    fn native_class_tables_keep_fallback_and_distinct_double_partners() {
        assert_eq!(single_graphics("SCIENTIST,"), 55);
        assert_eq!(single_graphics("FACILITY_CLASS_COOLTRAINER_F"), 42);
        assert_eq!(single_graphics("UNKNOWN"), 18);
        assert_eq!(double_graphics("SR_AND_JR,"), [29, 23]);
        assert_eq!(double_graphics("COOL_COUPLE"), [41, 42]);
        assert_eq!(double_graphics("UNKNOWN"), [18, 18]);
        for token in tables()
            .single
            .values()
            .chain(tables().double.values().flat_map(|pair| pair.iter()))
        {
            assert!(ObjectGraphics::shared().num(token).unwrap() < 152);
            let id = ObjectGraphics::shared().num(token).unwrap();
            let vars = VarStore::new();
            let name = ObjectGraphics::shared().sprite_name(id, &vars);
            let sheet = crate::SpriteSheet::npc(name)
                .unwrap_or_else(|| panic!("tower class sprite missing: {name}"));
            let (width, height) = sheet.frame_size();
            assert!(
                (0..height).any(|y| (0..width).any(|x| sheet.pixel(0, x, y).a != 0)),
                "tower class sprite is blank: {name}"
            );
        }
    }

    #[test]
    fn floor_graphics_write_exact_native_slots_and_keep_other_values() {
        let couple = floor_set(CHALLENGE_MIXED, 4).unwrap();
        assert_eq!(speech_color(couple, 1, false), 0);
        assert_eq!(speech_color(couple, 0, true), 1);
        let twins = floor_set(CHALLENGE_DOUBLE, 1).unwrap();
        assert_eq!(speech_color(twins, 0, false), 1);
        assert_eq!(speech_color(twins, 1, true), 1);
        for (mode, expected) in [
            (CHALLENGE_SINGLE, vec![(1, "sailor")]),
            (
                CHALLENGE_DOUBLE,
                vec![(0, "little_girl"), (3, "little_girl")],
            ),
            (
                CHALLENGE_KNOCKOUT,
                vec![(2, "biker"), (0, "biker"), (1, "biker")],
            ),
        ] {
            let mut vars = VarStore::new();
            for i in 0..16 {
                vars.set(&format!("VAR_OBJ_GFX_ID_{i:X}"), 0xab);
            }
            vars.set("VAR_RESULT", 77);
            prepare_floor_graphics(floor_set(mode, 1).unwrap(), &mut vars);
            for i in 0..16 {
                let value = vars.get(&format!("VAR_OBJ_GFX_ID_{i:X}"));
                if let Some((_, name)) = expected.iter().find(|(slot, _)| *slot == i) {
                    assert_eq!(
                        ObjectGraphics::shared().sprite_name(value as u8, &vars),
                        *name
                    );
                } else {
                    assert_eq!(value, 0xab);
                }
            }
            assert_eq!(vars.get("VAR_RESULT"), 77);
        }
    }
}
