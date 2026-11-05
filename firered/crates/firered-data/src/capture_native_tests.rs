use super::*;

#[test]
fn all_1061_actual_rom_commands_match_calculation_rng_packet_and_write_requests() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/recreation-battle-pp/capture-command-rom/fixtures.json")).unwrap();
    let literals = &fixture["literals"];
    let mut checked = 0;
    for row in fixture["cases"].as_array().unwrap() {
        let v = &row["input"];
        let n = |k: &str| v[k].as_u64().unwrap() as u32;
        let input = Input {
            item: n("item") as u16, flags: n("flags"), exec: n("exec"),
            attacker: n("attacker") as u8, party_index: n("party_index") as usize,
            party_count: n("party_count") as usize,
            // For special/busy branches the ROM never reads a rate.
            catch_rate: row["catch_rate"].as_u64().unwrap_or(0) as u8,
            safari_factor: n("safari_factor") as u8, level: n("level") as u8,
            types: [v["types"][0].as_u64().unwrap() as u8, v["types"][1].as_u64().unwrap() as u8],
            map_type: n("map_type") as u8, caught: v["caught"].as_bool().unwrap(),
            turn: n("turn") as u8, max_hp: n("max_hp") as u16, hp: n("hp") as u16,
            status: n("status"),
        };
        let mut results = Results { attempts: [n("attempts") as u8; 11], used_master: false };
        let before = results.clone();
        let mut rng = EncounterRng::from_native_state(n("seed"));
        let out = execute(input, &mut results, &mut rng);
        assert_eq!(rng.state(), row["seed"].as_u64().unwrap() as u32, "{}", row["label"]);
        let draws = row["events"].as_array().unwrap().iter().filter(|e| e[0] == "random").count();
        assert_eq!(rng.calls(), draws as u64, "{}", row["label"]);
        assert_eq!(serde_json::to_value(results.attempts).unwrap(), row["attempts"], "{}", row["label"]);
        assert_eq!(results.used_master, row["used_master"].as_bool().unwrap());
        if input.exec != 0 {
            assert_eq!(out, None); assert_eq!(results, before);
            assert_eq!(row["active"], 3); assert_eq!(row["target"], 2);
            assert_eq!(row["chooser"], 165); assert!(row["events"].as_array().unwrap().is_empty());
        } else {
            let out = out.unwrap();
            assert_eq!(serde_json::to_value(out.packet).unwrap(), row["packet"], "{}", row["label"]);
            assert_eq!(u64::from(out.active), row["active"].as_u64().unwrap());
            assert_eq!(u64::from(out.target), row["target"].as_u64().unwrap());
            assert_eq!(u64::from(out.exec), row["exec"].as_u64().unwrap());
            assert_eq!(out.chooser.unwrap_or(165) as u64, row["chooser"].as_u64().unwrap());
            assert_eq!(serde_json::to_value(out.catch_rate).unwrap(), row["catch_rate"]);
            assert_eq!(serde_json::to_value(out.multiplier).unwrap(), row["multiplier"]);
            assert_eq!(serde_json::to_value(out.odds).unwrap(), row["odds"]);
            assert_eq!(serde_json::to_value(out.threshold).unwrap(), row["threshold"]);
            let script = match out.script { Script::Ghost => "ghost_script", Script::Trainer => "trainer_script",
                Script::Tutorial => "tutorial_script", Script::Success => "success_script", Script::Shake => "shake_script" };
            assert_eq!(literals[script], row["script"]);
            for b in 0..4 {
                assert_eq!(row["buffer_a"][b], if b == usize::from(out.active) {
                    serde_json::to_value(out.packet).unwrap()
                } else { serde_json::json!([165, 165]) });
            }
            let mut balls = [0u16; 6];
            if let Some((slot, item)) = out.caught_ball { balls[slot] = item; }
            assert_eq!(serde_json::to_value(balls).unwrap(), row["enemy_ball_values"]);
            let slots: Vec<_> = out.caught_ball.into_iter().map(|(slot, _)| slot).collect();
            assert_eq!(serde_json::to_value(slots).unwrap(), row["enemy_changed_slots"]);
        }
        checked += 1;
    }
    assert_eq!(checked, 1061);
}
