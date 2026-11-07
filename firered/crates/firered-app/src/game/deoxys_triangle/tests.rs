use super::super::native_script_game::Status;
use super::*;

fn fixture(stage: u16, steps: u16, awakened: bool) -> (FireRedGame, usize, usize) {
    let mut g = FireRedGame::new("BirthIsland_Exterior").unwrap();
    g.native_field_tasks.reset();
    let npc = g
        .npcs
        .iter()
        .position(|n| n.local_id.as_deref() == Some(ROCK))
        .unwrap();
    let slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
    let (x, y) = firered_data::deoxys::COORDS[usize::from(stage)];
    g.npcs[npc].px = (x * 16) as f32;
    g.npcs[npc].py = (y * 16) as f32;
    g.object_coordinates[slot].set_port_pair((x, y), (x, y));
    g.object_ground[slot].on_stop = false;
    g.object_template_writes.clear();
    g.vars.set("VAR_DEOXYS_INTERACTION_NUM", stage);
    g.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER", steps);
    g.vars.set("VAR_RESULT", 99);
    if awakened {
        g.set_flag("FLAG_SYS_DEOXYS_AWAKENED");
    }
    g.native_script_stop();
    (g, npc, slot)
}

#[test]
fn original_c_triangle_tasks_match_all_34_cases_and_862_snapshots() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../assets/deoxys/triangle-tasks.original.json"
    ))
    .unwrap();
    let cases = oracle["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 34);
    let mut count = 0;
    for case in cases {
        let stage = case["stage"].as_u64().unwrap() as u16;
        let (mut g, npc, slot) = fixture(
            stage,
            case["steps"].as_u64().unwrap() as u16,
            case["awakened"] == 1,
        );
        if case["present"] == 0 {
            g.npcs[npc].active = false;
        }
        let sound_base = g.sfx.recent().len();
        g.begin_deoxys_triangle(ScriptEngine::Native);
        for row in case["rows"].as_array().unwrap() {
            let expected: Vec<i64> = row
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect();
            let frame = expected[0];
            if frame >= 0 {
                g.tick_native_field_tasks();
            }
            let c = g.object_coordinates[slot];
            let current = ObjectCoordinates::port(c.current);
            let previous = ObjectCoordinates::port(c.previous);
            let template = g
                .object_template_writes
                .iter()
                .rev()
                .find_map(|(_, local, write)| {
                    if local == ROCK {
                        if let ObjectTemplateWrite::Position(x, y) = write {
                            return Some((*x, *y));
                        }
                    }
                    None
                })
                .unwrap_or(firered_data::deoxys::COORDS[usize::from(stage)]);
            let task = |function| {
                g.native_field_tasks
                    .pool
                    .slots
                    .iter()
                    .position(|t| t.active && t.function == function)
                    .map_or(-1, |i| i as i64)
            };
            let recent = g.sfx.recent();
            let sounds: Vec<_> = recent.iter().skip(sound_base).collect();
            let sound = sounds.last().map_or(0, |e| match e.name.as_ref() {
                "SE_M_CONFUSE_RAY" => 1,
                "SE_DEOXYS_MOVE" => 2,
                name => panic!("unexpected sound {name}"),
            });
            let actual = vec![
                frame,
                i64::from(g.vars.get("VAR_DEOXYS_INTERACTION_NUM")),
                i64::from(g.vars.get("VAR_DEOXYS_INTERACTION_STEP_COUNTER")),
                i64::from(g.vars.get("VAR_RESULT")),
                i64::from(g.has_flag("FLAG_SYS_DEOXYS_AWAKENED")),
                i64::from(g.native_script.status == Status::Running),
                i64::from(g.deoxys_triangle.moving()),
                g.npcs[npc].px as i64,
                g.npcs[npc].py as i64,
                i64::from(current.0),
                i64::from(current.1),
                i64::from(previous.0),
                i64::from(previous.1),
                i64::from(template.0),
                i64::from(template.1),
                i64::from(g.object_ground[slot].on_stop),
                task(Function::DeoxysInteraction),
                task(Function::DeoxysWait),
                task(Function::DeoxysMove),
                sounds.len() as i64,
                sound,
            ];
            assert_eq!(
                actual, expected,
                "stage={stage}, steps={}, frame={frame}",
                case["steps"]
            );
            for t in g.native_field_tasks.pool.slots.iter().filter(|t| t.active) {
                assert_eq!(
                    t.priority,
                    if t.function == Function::DeoxysMove {
                        80
                    } else {
                        8
                    }
                );
            }
            count += 1;
        }
    }
    assert_eq!(count, 862);
}

#[test]
fn missing_triangle_tasks_do_not_complete_the_wait_or_clear_the_effect() {
    for lost in [
        Function::DeoxysInteraction,
        Function::DeoxysWait,
        Function::DeoxysMove,
    ] {
        let (mut g, _, _) = fixture(0, 0, false);
        g.begin_deoxys_triangle(ScriptEngine::Native);
        if lost != Function::DeoxysInteraction {
            g.tick_native_field_tasks();
        }
        let id = g
            .native_field_tasks
            .pool
            .slots
            .iter()
            .position(|t| t.active && t.function == lost)
            .unwrap();
        // Declared resource-loss fault. Only the real completion callback
        // removes the active effect and enables the waiting script.
        g.native_field_tasks.pool.destroy(id as u8);
        for _ in 0..100 {
            g.tick_native_field_tasks();
        }
        assert_eq!(g.native_script.status, Status::Waiting);
        assert_eq!(g.deoxys_triangle.moving(), lost == Function::DeoxysMove);
    }
}
