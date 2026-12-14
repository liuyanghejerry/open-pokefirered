// Trainer Tower scripts are driven through field tasks and real A/B edges.
// These helpers never complete a battle or call a tower progress function.

#[test]
fn trainer_tower_both_double_approaches_print_each_trainers_intro_in_order() {
    use firered_data::trainer_tower as tt;

    let speeches = tt::floor_speeches(tt::CHALLENGE_DOUBLE, 1).unwrap();
    for (row, first) in [(12, 0), (13, 1)] {
        let mut g = game_on("TrainerTower_Lobby", 11, 8);
        tower_test_lead(&mut g);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 50, &["TACKLE"]));
        tower_enter_challenge(&mut g, tt::CHALLENGE_DOUBLE);
        g.enter_map("TrainerTower_1F", 8, row);
        settle_tower_entry(&mut g);
        step(&mut g, GbButton::Right, STEP);

        let printed = field029_drive_until(&mut g, "first-floor double introductions", |g| {
            g.double_battle.is_some()
        });
        let normalized: Vec<_> = printed.iter().map(|text| text.replace('’', "'")).collect();
        assert_eq!(normalized, [speeches[first].before.as_str(), speeches[1 - first].before.as_str()]);
    }
}

#[test]
fn trainer_tower_cleared_floor_npcs_use_their_own_post_battle_lines() {
    use firered_data::trainer_tower as tt;

    let mut g = game_on("TrainerTower_Lobby", 11, 8);
    tower_test_lead(&mut g);
    tower_enter_challenge(&mut g, tt::CHALLENGE_MIXED);
    for _ in 0..4 {
        g.tower.as_mut().unwrap().clear_floor();
    }
    let speeches = tt::floor_speeches(tt::CHALLENGE_MIXED, 4).unwrap();
    for (i, x) in [10, 11].into_iter().enumerate() {
        g.enter_map("TrainerTower_4F", x, 13);
        settle_tower_entry(&mut g);
        g.set_player_facing(Direction::Up);
        field082_tap(&mut g, GbButton::A);
        let line = field082_read_text(&mut g, "speak to a cleared fourth-floor trainer");
        assert_eq!(line.replace('’', "'"), speeches[i].after);
        field082_finish(&mut g, "return to the cleared floor");
        assert_eq!(g.tower.as_ref().unwrap().floors_cleared, 4);
    }
}

#[test]
fn trainer_tower_continue_during_the_last_knockout_step_reopens_the_corridor() {
    use firered_data::object_coordinates::ObjectCoordinates;
    use firered_data::trainer_tower as tt;

    let mut g = game_on("TrainerTower_Lobby", 11, 8);
    tower_test_lead(&mut g);
    tower_enter_challenge(&mut g, tt::CHALLENGE_MIXED);
    for _ in 0..5 {
        g.tower.as_mut().unwrap().clear_floor();
    }
    g.enter_map("TrainerTower_6F", 9, 13);
    settle_tower_entry(&mut g);
    step(&mut g, GbButton::Right, STEP);
    assert_eq!(tower_play_floor(&mut g, 6).len(), 3);
    let trainer = g.scene_object("LOCALID_TOWER_TRAINER_SINGLES").unwrap();
    let slot = g.object_slot_for(ObjectSlotOwner::Npc(trainer)).unwrap();
    let crossing = ObjectCoordinates::from_port((14, 13), (11, 12), (11, 13));
    for _ in 0..32 {
        if g.object_coordinates[slot] == crossing { break; }
        g.update(&InputState::new());
    }
    assert_eq!(g.object_coordinates[slot], crossing);
    let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
    let mut resumed = game_on("PalletTown", 12, 0);
    resumed.load_save(&saved);
    settle_tower_entry(&mut resumed);
    step(&mut resumed, GbButton::Right, STEP);
    assert_eq!(resumed.actor.tile(), (11, 13));
    assert_eq!(resumed.tower.as_ref().unwrap().floors_cleared, 6);
}

#[test]
fn trainer_tower_double_victory_clears_the_eighth_floor_corridor() {
    let mut g = game_on("TrainerTower_Lobby", 11, 8);
    tower_test_lead(&mut g);
    let mut partner = firered_data::Mon::new(&g.pokedex, "RATTATA", 50, &["SCRATCH"]);
    partner.speed = 250;
    partner.max_hp = 300;
    partner.hp = 300;
    partner.attack = 250;
    partner.ot_id = g.trainer_id;
    partner.ot_name = g.player_name.clone();
    g.party.push(partner);
    tower_enter_challenge(&mut g, 1);
    let run = g.tower.as_mut().unwrap();
    run.floors_cleared = 7;
    run.floor = 8;
    g.enter_map("TrainerTower_8F", 8, 13);
    settle_tower_entry(&mut g);
    step(&mut g, GbButton::Right, STEP);
    assert_eq!(tower_play_floor(&mut g, 8).len(), 1);
    idle_frames(&mut g, 80);
    // The raw program falls through from DoublesTrainer2OutOfWay into
    // LastKnockoutTrainerOutOfWay: right, up, face down, then step_end.
    // Stopping at the second label leaves the NPC at (11, 13), blocking
    // the only two-row corridor together with the other NPC at (10, 12).
    for x in 10..=15 {
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (x, 13), "the original post-battle walk must open the corridor");
    }
}

#[test]
fn trainer_tower_double_observation_reads_actual_levels_without_advancing() {
    let mut g = game_on("PalletTown", 8, 8);
    tower_test_lead(&mut g);
    g.party.push(firered_data::Mon::new(&g.pokedex, "ZAPDOS", 50, &["DRILL_PECK"]));
    g.tower = Some(firered_data::trainer_tower::TowerChallenge::start(1));
    g.enter_map("TrainerTower_1F", 8, 13);
    settle_tower_entry(&mut g);
    g.start_tower_battle(0);
    let rng = (g.rng.state(), g.rng.calls());
    let run = g.tower.clone();
    let state = g.debug_server_state();
    assert_eq!(state["dbattle"]["players"][0]["lv"], 60);
    assert_eq!(state["dbattle"]["players"][1]["lv"], 50);
    for opponent in state["dbattle"]["foes"].as_array().unwrap() {
        assert_eq!(opponent["lv"], 60);
        assert_eq!(opponent["hp"], opponent["max"]);
    }
    assert_eq!(state, g.debug_server_state());
    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
    assert_eq!(run, g.tower);
}

#[test]
fn trainer_tower_single_and_knockout_returns_preserve_the_field_bag() {
    for mode in [0, 2] {
        let mut g = game_on("TrainerTower_Lobby", 11, 8);
        tower_test_lead(&mut g);
        g.bag.slots.clear();
        for (item, count) in [("HYPER_POTION", 7), ("ULTRA_BALL", 19),
                              ("RAINBOW_PASS", 1), ("HM03", 1)] {
            assert!(g.bag.add(item, count));
        }
        let inventory = g.bag.clone();
        tower_enter_challenge(&mut g, mode);
        g.enter_map("TrainerTower_1F", 11, 13);
        settle_tower_entry(&mut g);
        step(&mut g, GbButton::Left, STEP);
        let encounters = tower_play_floor(&mut g, 1);
        assert_eq!(encounters.len(), if mode == 2 { 3 } else { 1 });
        assert_eq!(g.bag.slots, inventory.slots,
            "a tower win must not replace the bag with constructor defaults");
    }
}

#[test]
fn trainer_tower_continue_retains_challenge_before_map_resume() {
    use firered_data::trainer_tower as tt;
    for mode in 0..4 {
        let mut g = game_on("TrainerTower_Lobby", 11, 8);
        tower_enter_challenge(&mut g, mode);
        g.tower.as_mut().unwrap().floors_cleared = 3;
        g.enter_map("TrainerTower_4F", 4, 7);
        settle_tower_entry(&mut g);
        g.tower.as_mut().unwrap().clock_frames = 12345;
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut cold = game_on("PalletTown", 8, 8);
        cold.load_save(&saved);
        assert_eq!(cold.tower, g.tower);
        assert_eq!(cold.map.layout_id(), g.map.layout_id());
        assert!(cold.tower_timer_running, "OnResume binds the restored timer");
        cold.update(&InputState::new());
        assert_eq!(cold.tower.as_ref().unwrap().clock_frames, 12346);

        // The VBlank pointer is not SAVE data: a completed or expired run
        // must not inherit the previous session's active timer binding.
        for (spoke, time) in [(true, 12345), (false, tt::MAX_TIME)] {
            let mut stopped = saved.clone();
            let run = stopped.tower_challenge.as_mut().unwrap();
            run.spoke_to_owner = spoke;
            run.checked_final_time = spoke;
            run.received_prize = spoke;
            run.clock_frames = time;
            cold.load_save(&stopped);
            assert_eq!(cold.tower, stopped.tower_challenge);
            assert!(!cold.tower_timer_running);
            cold.update(&InputState::new());
            assert_eq!(cold.tower.as_ref().unwrap().clock_frames, time);
        }

        let mut old_json = serde_json::to_value(&saved).unwrap();
        old_json.as_object_mut().unwrap().remove("tower_challenge");
        let legacy: SaveState = serde_json::from_value(old_json).unwrap();
        cold.load_save(&legacy);
        assert!(cold.tower.is_none(), "legacy saves cannot inherit another run");
        assert!(!cold.tower_timer_running);
        assert_eq!(cold.tower_records, saved.tower_records);
        assert_eq!(cold.tower_prize_modes, saved.tower_prize_modes);
    }
}

fn tower_lobby_ready(g: &mut FireRedGame) {
    for _ in 0..240 {
        g.update(&InputState::new());
        if g.vars.get("VAR_TEMP_0") == 1
            && g.script_run.is_none()
            && !g.field_controls_locked()
            && g.pending_on_frame_map_script().is_none()
        {
            return;
        }
    }
    panic!(
        "tower lobby entry did not release: {}",
        field082_diagnostic(g)
    );
}

fn tower_enter_challenge(g: &mut FireRedGame, mode: usize) {
    assert_eq!(g.map.name(), "TrainerTower_Lobby");
    tower_lobby_ready(g);
    g.teleport(10, 7);
    step(g, GbButton::Left, STEP);
    let mut welcome = false;
    let mut start = false;
    for _ in 0..5000 {
        assert_eq!(g.native_script.error, None, "{}", field082_diagnostic(g));
        if let Some(text) = field082_registered_text(g) {
            welcome |= text.contains("Welcome to TRAINER TOWER");
            start |= text.contains("clock") || text.contains("Get set");
        }
        if let Some(tw) = &g.tower {
            assert_eq!(tw.mode, mode);
            if g.script_run.is_none() && !g.field_controls_locked() {
                assert!(
                    welcome && start,
                    "welcome and clock announcement must precede entry"
                );
                assert!(g.tower_timer_running);
                return;
            }
        }
        if let Some(menu) = &g.multichoice {
            let target = match menu.rows().len() {
                3 => 0, // YES / NO / INFO
                5 => mode,
                _ => panic!("unexpected tower choice: {:?}", menu.rows()),
            };
            let key = if menu.cursor() == target {
                GbButton::A
            } else {
                GbButton::Down
            };
            field082_tap(g, key);
        } else {
            field082_text_step(g);
        }
    }
    panic!(
        "tower receptionist did not start mode {mode}: {}",
        field082_diagnostic(g)
    );
}

fn tower_test_lead(g: &mut FireRedGame) {
    let mut lead = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 60, &["SCRATCH"]);
    lead.speed = 250;
    lead.max_hp = 300;
    lead.hp = 300;
    lead.attack = 250;
    lead.ot_id = g.trainer_id;
    lead.ot_name = g.player_name.clone();
    g.party[0] = lead;
    g.text_speed = 2;
    g.battle_anim = false;
}

/// Combat stats are a fixture, installed once at admission before GetMonData.
/// Selection, both battle engines, return and floor advancement remain live.
fn tower_play_floor(g: &mut FireRedGame, cleared: u8) -> Vec<String> {
    let mut encounters = Vec::new();
    for _ in 0..24000 {
        assert_eq!(g.native_script.error, None, "{}", field082_diagnostic(g));
        let combat_frame = g.battle.is_some() || g.double_battle.is_some();
        if let Some(b) = &mut g.battle {
            let id = b.trainer_id.clone().unwrap();
            assert!(!b.grants_exp && !b.trick_allowed);
            if !encounters.contains(&id) {
                b.debug_weaken_enemies(1);
                encounters.push(id);
            }
            // Decline optional SHIFT without entering a loop that keeps
            // choosing the already active Pokémon in the party menu.
            let key = if b.debug_phase() == "switch" {
                GbButton::B
            } else {
                GbButton::A
            };
            mash_frame(g, key);
        } else if let Some(b) = &mut g.double_battle {
            let id = b.trainer_id.clone().unwrap();
            assert!(!b.grants_exp && !b.trick_allowed);
            if !encounters.contains(&id) {
                for enemy in &mut b.enemy {
                    enemy.mon.hp = 1;
                }
                encounters.push(id);
            }
            let phase = b.debug_phase();
            if matches!(
                phase,
                "battle_to_party"
                    | "party_enter"
                    | "party_to_battle"
                    | "battle_reshow"
                    | "battle_enter"
            ) {
                g.update(&InputState::new());
                continue;
            }
            let key = if phase == "party" {
                let target = b
                    .bench_order()
                    .iter()
                    .position(|index| {
                        let mon = &b.player_party[*index];
                        mon.hp > 0 && !mon.is_egg && !b.slot_party_index.contains(index)
                    })
                    .expect("a required replacement has a healthy reserve");
                if b.cursor == target {
                    GbButton::A
                } else if b
                    .required_party_debug()
                    .is_some_and(|p| !p["action_cursor"].is_null())
                {
                    GbButton::B
                } else {
                    GbButton::Down
                }
            } else {
                GbButton::A
            };
            mash_frame(g, key);
        } else {
            if g.tower.as_ref().unwrap().floors_cleared == cleared
                && g.script_run.is_none()
                && !g.field_controls_locked()
            {
                return encounters;
            }
            field082_text_step(g);
        }
        if combat_frame && g.battle.is_none() && g.double_battle.is_none() {
            assert_eq!(g.battle_outcome, 1, "each encounter is actually won");
            assert_eq!(
                g.vars.get("VAR_RESULT"),
                1,
                "the battle return publishes B_OUTCOME_WON"
            );
        }
    }
    panic!(
        "tower floor {cleared} did not finish: field={}, single={:?}, double={:?}",
        field082_diagnostic(g),
        g.battle.as_ref().map(|b| (b.debug_phase(), &b.message)),
        g.double_battle.as_ref().map(|b| {
            let snapshot = b.studio_snapshot();
            serde_json::json!({
                "phase": b.debug_phase(), "turn": snapshot["turn"], "cursor": b.cursor,
                "party": b.required_party_debug().map(|p| serde_json::json!({
                    "phase":p["phase"], "action_cursor":p["action_cursor"], "refusal":p["refusal"]
                })),
                "battlers": snapshot["battlers"], "present": snapshot["present"],
                "replacement": snapshot["replacement"], "action_finished": snapshot["action_finished"],
                "strike": b.debug_strike_controller(), "message": b.box_text()
            })
        })
    );
}

#[test]
fn trainer_tower_receptionist_native_input_starts_all_four_challenges() {
    for mode in 0..4 {
        let mut g = game_on("TrainerTower_Lobby", 11, 8);
        g.text_speed = 2;
        g.party[0].hp = 1;
        tower_enter_challenge(&mut g, mode);
        assert_eq!(
            g.party[0].hp, g.party[0].max_hp,
            "HealPlayerParty before the clock"
        );
        assert_eq!(g.vars.get("VAR_MAP_SCENE_TRAINER_TOWER"), 1);
        let tw = g.tower.as_ref().unwrap();
        assert_eq!((tw.floor, tw.floors_cleared), (1, 0));
    }
}

#[test]
fn trainer_tower_single_opening_uses_facility_picture_and_delays_reserve_seen() {
    use firered_data::trainer_tower as tt;
    let mut g = game_on("PalletTown", 8, 8);
    g.text_speed = 2;
    g.tower = Some(tt::TowerChallenge::start(tt::CHALLENGE_SINGLE));
    g.enter_map("TrainerTower_1F", 11, 13);
    settle_tower_entry(&mut g);
    g.start_tower_battle(0);
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.trainer_pic.as_deref(), Some("TRAINER_PIC_SAILOR"));
    assert_eq!(b.native_sendout_debug().unwrap()["flags"], 8 | (1 << 19));
    assert!(b.trainer_opening_debug().is_some());
    let active = b.enemy.species.clone();
    let reserve = b.enemy_queue[0].species.clone();
    assert_ne!(active, reserve);
    assert!(!g.dex_seen.contains(&active) && !g.dex_seen.contains(&reserve));
    for frame in 0..1000 {
        g.update(&InputState::new());
        if g.dex_seen.contains(&active) {
            assert_eq!(
                g.battle.as_ref().unwrap().trainer_opening_debug().unwrap()["stage"],
                "DrawSummary"
            );
            assert!(!g.dex_seen.contains(&reserve));
            break;
        }
        assert!(frame < 999, "tower did not reach native trainer draw");
    }
    for _ in 0..2000 {
        g.update(&InputState::new());
        let b = g.battle.as_ref().unwrap();
        let opening = b.trainer_opening_debug().unwrap();
        assert!(b.debug_oak_page().is_none());
        assert!(!g.dex_seen.contains(&reserve));
        if opening["text"]["waiting_new_ab"] == true {
            assert_eq!(opening["mon_count"], 0, "trainers precede their Pokémon");
            let rng = (g.rng.state(), g.rng.calls());
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            g.draw(&mut fb);
            let pixels = fb.data.clone();
            g.draw(&mut fb);
            assert_eq!(pixels, fb.data);
            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
            assert_eq!(
                opening,
                g.battle.as_ref().unwrap().trainer_opening_debug().unwrap()
            );
            if let Ok(dir) = std::env::var("FIRERED_TOWER_OPENING_CAPTURE") {
                fb.save_png(&std::path::Path::new(&dir).join("tower_sailor.png"))
                    .unwrap();
            }
            return;
        }
    }
    panic!("tower opening did not reach its native challenge prompt");
}
