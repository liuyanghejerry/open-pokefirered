#[test]
fn daycare_three_slots_roundtrip_independently_and_content_migrations_visit_all() {
    let mut saved = sample_state();
    let dex = Pokedex::shared();
    for (index, target) in [
        &mut saved.daycare,
        &mut saved.daycare_four_island,
        &mut saved.daycare2,
    ]
    .into_iter()
    .enumerate()
    {
        let mut mon = Mon::new(dex, "RATTATA", 12, &["TACKLE"]);
        mon.nickname = format!("BOARD{index}");
        mon.ot_id = index as u32 + 100;
        *target = Some(DaycareSlot {
            mail: None,
            mon,
            steps: (index as u32 + 1) * 123,
        });
    }
    assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(), saved);
    saved.migrate_move_names(&[("TACKLE".into(), "POUND".into())].into_iter().collect());
    for slot in [&saved.daycare, &saved.daycare_four_island, &saved.daycare2] {
        assert_eq!(slot.as_ref().unwrap().mon.moves[0].0, "POUND");
    }
}

#[test]
fn daycare_legacy_shared_slot_is_preserved_once_and_breeding_pair_stays_together() {
    for (second, egg) in [(false, false), (true, false), (false, true)] {
        let mut saved = sample_state();
        let slot = DaycareSlot {
            mail: None,
            mon: saved.party[0].clone(),
            steps: 4567,
        };
        saved.daycare = Some(slot.clone());
        saved.daycare2 = second.then(|| slot.clone());
        saved.daycare_egg = egg.then(|| slot.mon.clone());
        let mut old = serde_json::to_value(&saved).unwrap();
        old.as_object_mut().unwrap().remove("daycare_four_island");
        let loaded = SaveState::from_json(&old.to_string()).unwrap();
        if second || egg {
            assert_eq!(loaded.daycare_four_island, saved.daycare);
            assert!(loaded.daycare.is_none());
        } else {
            assert_eq!(loaded.daycare, saved.daycare);
            assert!(loaded.daycare_four_island.is_none());
        }
        assert_eq!(loaded.daycare2, saved.daycare2);
        assert_eq!(loaded.daycare_egg, saved.daycare_egg);
        assert_eq!(SaveState::from_json(&loaded.to_json()).unwrap(), loaded);
    }
}

#[test]
fn daycare_native_letters_roundtrip_separately_from_the_reused_party_bank() {
    use crate::{
        daycare::DaycareMail,
        native_mail::{NativeMail, NativeMailBank},
    };
    let mut saved = sample_state();
    saved.native_mail = Some(NativeMailBank::cleared());
    let mon = saved.party[0].clone();
    for (index, slot) in [
        &mut saved.daycare,
        &mut saved.daycare_four_island,
        &mut saved.daycare2,
    ]
    .into_iter()
    .enumerate()
    {
        let letter = DaycareMail {
            message: NativeMail(std::array::from_fn(|byte| (index * 47 + byte * 17) as u8)),
            ot_name: [index as u8; 8],
            mon_name: [index as u8 + 8; 11],
            languages: 0xba,
        };
        *slot = Some(DaycareSlot {
            mon: mon.clone(),
            steps: 500 + index as u32,
            mail: Some(letter),
        });
    }
    assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(), saved);
    let mut raw = serde_json::to_value(&saved).unwrap();
    for field in ["message", "ot_name", "mon_name"] {
        let mut bad = raw.clone();
        bad["daycare"]["mail"][field].as_array_mut().unwrap().pop();
        assert!(SaveState::from_json(&bad.to_string()).is_err(), "{field}");
    }
    raw["daycare"]["mail"]["languages"] = serde_json::json!(256);
    assert!(SaveState::from_json(&raw.to_string()).is_err());
}

#[test]
fn daycare_pending_personality_and_hatch_cadence_roundtrip_without_rerolling_legacy_eggs() {
    use crate::daycare::BreedingState;
    let mut saved = sample_state();
    for low in [0, 1, 0x8000, 0xffff] {
        for step in [0, 254, 255] {
            saved.daycare_breeding = BreedingState {
                offspring_personality: low,
                step_counter: step,
            };
            assert_eq!(SaveState::from_json(&saved.to_json()).unwrap(), saved);
        }
    }
    let mut egg = saved.party[0].clone();
    egg.is_egg = true;
    egg.personality = 0xabcdef12;
    egg.ivs = [1, 2, 3, 4, 5, 6];
    saved.daycare_egg = Some(egg.clone());
    let mut old = serde_json::to_value(&saved).unwrap();
    old.as_object_mut().unwrap().remove("daycare_breeding");
    let loaded = SaveState::from_json(&old.to_string()).unwrap();
    assert_eq!(loaded.daycare_breeding, BreedingState::default());
    assert_eq!(loaded.daycare_egg, Some(egg));
    for malformed in [
        serde_json::json!({}),
        serde_json::json!({"offspring_personality": 1}),
        serde_json::json!({"offspring_personality": 65536, "step_counter": 0}),
        serde_json::json!({"offspring_personality": 1, "step_counter": 256}),
        serde_json::Value::Null,
    ] {
        old["daycare_breeding"] = malformed;
        assert!(SaveState::from_json(&old.to_string()).is_err());
    }
}
