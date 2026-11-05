//! Expectations come from the pinned original C switch, including RNG state.
use super::*;
use crate::EncounterRng;

#[test]
fn original_on_damage_branches_and_rng() {
    let abilities = [
        "COLOR_CHANGE",
        "ROUGH_SKIN",
        "EFFECT_SPORE",
        "POISON_POINT",
        "STATIC",
        "FLAME_BODY",
        "CUTE_CHARM",
    ];
    let mut rows = 0;
    for line in include_str!("../../../tests/fixtures/contact_abilities/trace.csv").lines() {
        let row: Vec<i64> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let (kind, actor, profile, seed) = (row[0] as usize, row[1], row[2], row[3] as u32);
        let types = if profile == 10 { [0, 1] } else { [0, 0] };
        let input = Input {
            ability: Some(abilities[kind]),
            move_name: if profile == 11 { "STRUGGLE" } else { "POUND" },
            power: if profile == 12 { 0 } else { 40 },
            move_type: 1,
            contact: profile != 7,
            result: match profile {
                1 => 1,
                2 => 32,
                3 => 8,
                _ => 0,
            },
            damaged: profile != 6,
            actor_hp: if profile == 4 { 0 } else { 100 },
            actor_max_hp: match profile {
                20 => 1,
                21 => 15,
                22 => 16,
                23 => 65535,
                _ => 500,
            },
            target_hp: if profile == 8 { 0 } else { 100 },
            target_types: &types,
            confusion_self_damage: profile == 5,
            oblivious: profile == 13,
            infatuated: profile == 14,
            actor_gender: (profile != 16).then_some(false),
            target_gender: (profile != 17).then_some(profile != 15),
        };
        let mut rng = EncounterRng::from_native_state(seed);
        let mut draws = 0;
        let actual = reaction(input, |n| {
            draws += 1;
            rng.next(n)
        });
        let expected = match row[11] {
            0 => None,
            1 => Some(Reaction::ColorChange(row[8] as u8)),
            2 => Some(Reaction::RoughSkin(row[7] as u16)),
            3 => Some(Reaction::Status(match row[5] & 63 {
                1 => StatusCondition::Sleep(0),
                2 => StatusCondition::Poison,
                3 => StatusCondition::Burn,
                5 => StatusCondition::Paralysis,
                _ => panic!("unknown original effect: {line}"),
            })),
            4 => Some(Reaction::Infatuation),
            _ => panic!("unknown original script: {line}"),
        };
        assert_eq!(actual, expected, "{line}");
        assert_eq!(draws, row[13], "{line}");
        assert_eq!(i64::from(rng.state()), row[12], "{line}");
        assert_eq!(row[4] != 0, actual.is_some(), "{line}");
        if let Some(Reaction::ColorChange(t)) = actual {
            assert_eq!(row[9], i64::from(t));
        }
        if let Some(Reaction::Status(_)) = actual {
            assert_eq!(row[6], 1 << 13);
        }
        if let Some(Reaction::Infatuation) = actual {
            assert_eq!(row[10], 1 << (16 + (actor ^ 1)));
        }
        rows += 1;
    }
    assert_eq!(rows, 5376);
}
