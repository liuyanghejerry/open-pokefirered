// The Tower story uses actual encounter input, trainer sight, postbattle
// scripts, stairs and Fuji's warp. No injected outcomes or mid-battle stats.
fn tower_story_fixture(scope: bool) -> FireRedGame {
    let mut g = game_on("PokemonTower_6F", 12, 15);
    g.text_speed = 2;
    g.battle_anim = false;
    let mut mon = Mon::new(&g.pokedex, "STARMIE", 50, &["SURF"]);
    mon.ot_id = g.trainer_id;
    g.party = vec![mon];
    if scope {
        assert!(g.bag.add("SILPH_SCOPE", 1));
    }
    g
}

fn tower_start_marowak(g: &mut FireRedGame) {
    step(g, GbButton::Down, STEP);
    for _ in 0..4000 {
        if g.battle.is_some() {
            break;
        }
        field082_text_step(g);
    }
    let b = g
        .battle
        .as_ref()
        .expect("6F coordinate script starts Marowak");
    assert!(b.ghost_battle && b.marowak_event);
    assert_eq!((b.enemy.species.as_str(), b.enemy.level), ("MAROWAK", 30));
}

fn tower_finish_battle(g: &mut FireRedGame, expected: u8) {
    for _ in 0..20000 {
        if g.battle.is_none() {
            break;
        }
        mash_frame(g, GbButton::A);
    }
    assert!(
        g.battle.is_none(),
        "battle has not returned: {:?}",
        g.battle
            .as_ref()
            .map(|b| (b.debug_phase(), &b.message, b.native_text_debug()))
    );
    assert_eq!(g.battle_outcome, expected);
    assert_eq!(g.native_script.error, None);
}

fn tower_walk_to(g: &mut FireRedGame, direction: GbButton, tile: (i32, i32)) {
    let mut input = InputState::new();
    input.press(direction);
    for _ in 0..2000 {
        if g.battle.is_some() {
            tower_escape_random_encounter(g);
        }
        if g.actor.tile() == tile {
            break;
        }
        g.update(&input);
    }
    // A destination step on 7F can itself roll a wild encounter. Let the
    // transition finish and run away before pressing A on Fuji's tile.
    for _ in 0..1000 {
        g.update(&InputState::new());
        if g.battle.is_some() { tower_escape_random_encounter(g); }
        if !g.actor.is_moving() && !g.walk_moving
            && g.pending_encounter.is_none() && g.encounter_intro.is_none()
        {
            assert_eq!(g.actor.tile(), tile, "walk stops at the actual field tile");
            return;
        }
    }
    panic!("Tower destination {tile:?} never returned control");
}

fn tower_next_rocket(g: &mut FireRedGame, trainer: &str) {
    for _ in 0..6000 {
        if let Some(b) = g.battle.as_ref() {
            if b.trainer_id.is_none() {
                tower_escape_random_encounter(g);
                continue;
            }
            assert_eq!(b.trainer_id.as_deref(), Some(trainer));
            return;
        }
        if g.script_lock || g.script_run.is_some() || g.sight_anim.is_some() {
            field082_text_step(g);
        } else {
            let mut input = InputState::new();
            input.press(GbButton::Up);
            g.update(&input);
        }
        assert_eq!(g.native_script.error, None);
    }
    panic!(
        "7F trainer sight did not engage {trainer} at {:?}",
        g.actor.tile()
    );
}

fn tower_escape_random_encounter(g: &mut FireRedGame) {
    let b = g.battle.as_ref().unwrap();
    assert!(b.trainer_id.is_none() && !b.marowak_event && !b.ghost_concealed);
    march_to_menu(g);
    battle_action_to(g, 3);
    tap_frame(g, GbButton::A);
    tower_finish_battle(g, 4);
    field082_finish(g, "Tower random encounter return");
}

fn tower_story_capture(g: &mut FireRedGame, name: &str) {
    let before = (
        g.rng.state(),
        g.rng.calls(),
        g.actor.tile(),
        g.battle_outcome,
    );
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert!(fb.data == pixels, "drawing cannot advance the Tower scene");
    assert_eq!(
        (
            g.rng.state(),
            g.rng.calls(),
            g.actor.tile(),
            g.battle_outcome
        ),
        before
    );
    if let Ok(dir) = std::env::var("FIRERED_TOWER_CAPTURE") {
        fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

#[test]
fn tower_ghost_scope_and_flute() {
    let mut concealed = tower_story_fixture(false);
    tower_start_marowak(&mut concealed);
    assert!(concealed.battle.as_ref().unwrap().ghost_concealed);
    march_to_menu(&mut concealed);
    battle_action_to(&mut concealed, 3);
    tap_frame(&mut concealed, GbButton::A);
    // A field-message driver cannot acknowledge the battle's FB paragraph.
    // Wait through the real escape printer, exit fade and field continuation.
    tower_finish_battle(&mut concealed, 4);
    field082_finish(&mut concealed, "concealed Marowak retreat");
    assert!(!concealed.dex_seen.contains(&"MAROWAK".to_string()));
    assert_eq!(concealed.actor.tile(), (12, 15));
    assert_eq!(concealed.vars.get("VAR_MAP_SCENE_POKEMON_TOWER_6F"), 0);

    // A post-Scope checkpoint: the trained mon is created before admission.
    let mut g = tower_story_fixture(true);
    tower_start_marowak(&mut g);
    let b = g.battle.as_ref().unwrap();
    assert!(!b.ghost_concealed);
    assert_eq!(b.enemy.ivs, [31; 6]);
    assert_eq!(b.enemy.personality % 25, 12); // Serious
    assert_eq!(
        firered_data::pokedex::gender_of("MAROWAK", b.enemy.personality),
        firered_data::pokedex::Gender::Female
    );
    march_to_menu(&mut g);
    tower_story_capture(&mut g, "revealed-marowak");
    tower_finish_battle(&mut g, 1);
    let text = field082_finish(&mut g, "Marowak's spirit rests").join(" ");
    assert!(text.contains("CUBONE") && text.contains("calmed"), "{text}");
    assert_eq!(g.vars.get("VAR_MAP_SCENE_POKEMON_TOWER_6F"), 1);
    assert!(!g.script_lock);
    tower_story_capture(&mut g, "spirit-calmed");

    // Walk through the actual staircase. All three Rocket encounters start
    // from trainer sight, then their original movement removes each object.
    let mut left = InputState::new();
    left.press(GbButton::Left);
    for _ in 0..1000 {
        if g.map.name() == "PokemonTower_7F" {
            break;
        }
        // The staircase takes a held direction after the encounter check.
        // An ordinary wild battle can interrupt this approach on 6F.
        if g.battle.is_some() {
            tower_escape_random_encounter(&mut g);
            continue;
        }
        g.update(&left);
    }
    pump_warp(&mut g);
    assert_eq!(
        g.map.name(),
        "PokemonTower_7F",
        "stair approach at {:?}, moving={}, locked={}",
        g.actor.tile(),
        g.actor.is_moving(),
        g.script_lock
    );
    for (number, trainer) in [
        (1, "TEAM_ROCKET_GRUNT_19"),
        (2, "TEAM_ROCKET_GRUNT_20"),
        (3, "TEAM_ROCKET_GRUNT_21"),
    ] {
        tower_next_rocket(&mut g, trainer);
        tower_finish_battle(&mut g, 1);
        field082_finish(&mut g, "Rocket postbattle departure");
        assert!(g.defeated_trainers.contains(&trainer.to_string()));
        assert!(g.has_flag(&format!("FLAG_HIDE_TOWER_ROCKET_{number}")));
        assert!(!on_field(&g).any(|n| n.trainer_id.as_deref() == Some(trainer)));
    }
    tower_walk_to(&mut g, GbButton::Up, (11, 5));
    tower_story_capture(&mut g, "fuji-rescued");
    field082_tap(&mut g, GbButton::A);
    let text = field082_finish(&mut g, "Fuji's original escort").join(" ");
    assert!(text.contains("Follow me"), "{text}");
    assert_eq!(g.map.name(), "LavenderTown_VolunteerPokemonHouse");
    assert_eq!(g.actor.tile(), (4, 7));
    assert!(g.has_flag("FLAG_HIDE_TOWER_FUJI"));
    assert!(g.has_flag("FLAG_RESCUED_MR_FUJI"));
    assert!(!g.has_flag("FLAG_HIDE_POKEHOUSE_FUJI"));

    tower_walk_to(&mut g, GbButton::Up, (4, 4));
    tower_walk_to(&mut g, GbButton::Left, (3, 4));
    step(&mut g, GbButton::Up, STEP); // Fuji occupies the tile above us.
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "Fuji's Poke Flute gift");
    assert_eq!(g.bag.count("POKE_FLUTE"), 1);
    assert!(g.has_flag("FLAG_GOT_POKE_FLUTE"));
    tower_story_capture(&mut g, "flute-received");
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "Fuji repeat dialogue");
    assert_eq!(g.bag.count("POKE_FLUTE"), 1);

    let save = SaveState::from_json(&g.to_save().to_json()).unwrap();
    let mut loaded = FireRedGame::new("LavenderTown_VolunteerPokemonHouse").unwrap();
    loaded.load_save(&save);
    assert_eq!(loaded.vars.get("VAR_MAP_SCENE_POKEMON_TOWER_6F"), 1);
    assert!(loaded.has_flag("FLAG_RESCUED_MR_FUJI"));
    assert!(loaded.has_flag("FLAG_GOT_POKE_FLUTE"));
    assert_eq!(loaded.bag.count("POKE_FLUTE"), 1);
    for n in 1..=3 {
        assert!(loaded.has_flag(&format!("FLAG_HIDE_TOWER_ROCKET_{n}")));
    }
}
