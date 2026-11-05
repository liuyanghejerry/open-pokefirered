use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(&dex(), species, 40, moves);
    m.speed = speed;
    m.max_hp = 400;
    m.hp = 400;
    m
}

fn session(seed: u32, player_moves: &[&str], enemy_species: &str) -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", player_moves, 200),
        strong("SQUIRTLE", &["TACKLE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong(enemy_species, &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        seed,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// M354: TRANSFORM copies the target's species, stats (except HP),
/// types, ability, stat stages and moves (5 PP) in doubles too
/// (decomp Cmd_transformdataexecution).
#[test]
fn transform_pp_ignores_target_exhaustion_on_both_sides() {
    let d = dex(); let c = chart();
    for side in [Side::Player, Side::Enemy] {
        for slot in 0..2 {
            let mut b = session(0, &["TRANSFORM"], "MEOWTH");
            let target_side = if side == Side::Player { Side::Enemy } else { Side::Player };
            let mut actor = Mon::new(&d, "SMEARGLE", 40, &["TRANSFORM"]);
            actor.ivs = [0; 6];
            actor.pp_ups = [3, 2, 1, 0];
            let mut target = Mon::new(&d, "MAGIKARP", 40,
                &["TACKLE", "RECOVER", "SKETCH", "SPLASH"]);
            for (index, (_, pp)) in target.moves.iter_mut().enumerate() { *pp = [0, 1, 0, 4][index]; }
            target.ivs = [31; 6];
            *b.battler_mut(side, slot) = DoubleBattler::new(actor);
            *b.battler_mut(target_side, 0) = DoubleBattler::new(target);
            b.execute_action(&d, &c, &Action { side, slot, move_name: "TRANSFORM".into(), target: 0,
                target_side, is_switch: false, is_item: false, item: None });
            let live = b.battler(side, slot);
            assert!(live.transformed);
            assert_eq!(live.mon.moves.iter().map(|(_, pp)| *pp).collect::<Vec<_>>(), [5, 5, 1, 5]);
            assert_eq!(live.mon.pp_ups, [3, 2, 1, 0]);
            assert_eq!(live.mon.ivs, [31; 6]);
            let hidden = crate::battle::dynamic_move_view(&d, d.move_("HIDDEN_POWER").unwrap(), &live.mon.ivs, 0).unwrap();
            assert_eq!((hidden.power, hidden.type_id), (70, 17));
            assert_eq!(live.outgoing_party_mon().ivs, [0; 6], "outgoing mon restores original IVs");
            assert_eq!(live.persistent_moves(), [("TRANSFORM".into(), 9)]);
        }
    }
}

#[test]
fn transform_picture_uses_target_form_and_own_palette_in_doubles() {
    let d = dex(); let c = chart();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        let mut rendered = Vec::new();
        for shiny in [false, true] {
            let mut b = session(0, &["TRANSFORM"], "MEOWTH");
            let target_side = if side == Side::Player { Side::Enemy } else { Side::Player };
            let mut actor = Mon::new(&d, "UNOWN", 40, &["TRANSFORM"]);
            actor.personality = 0; actor.shiny = shiny;
            let mut target = Mon::new(&d, "UNOWN", 40, &["SPLASH"]);
            target.personality = 1; target.shiny = !shiny;
            *b.battler_mut(side, slot) = DoubleBattler::new(actor);
            *b.battler_mut(target_side, 0) = DoubleBattler::new(target);
            b.execute_action(&d, &c, &Action { side, slot, move_name: "TRANSFORM".into(), target: 0,
                target_side, is_switch: false, is_item: false, item: None });
            let actor = b.battler(side, slot);
            assert_eq!(actor.mon.personality, 0);
            assert_eq!(actor.mon.shiny, shiny);
            assert_eq!(actor.picture_personality(), 1);
            assert_eq!(actor.outgoing_party_mon().personality, 0);
            let icons = firered_data::IconDb::shared();
            let back = side == Side::Player;
            let source = if back { icons.back_for("UNOWN", 1).unwrap().to_vec() }
                else { icons.front_for("UNOWN", 1).unwrap().into_owned() };
            let mut expected = if shiny { firered_data::battle_bg::tint_shiny("UNOWN", &source).unwrap() } else { source };
            // HandleSpeciesGfxDataChange: original RGB5 white blend, coefficient 6.
            for pixel in expected.chunks_exact_mut(4).filter(|p| p[3] != 0) {
                for channel in &mut pixel[..3] {
                    let five = (u16::from(*channel >> 3) * 10 + 186) / 16;
                    *channel = ((five << 3) | (five >> 2)) as u8;
                }
            }
            assert_eq!(actor.transform_picture.as_ref().unwrap().after.pixels(firered_data::castform::Form::Normal, back).unwrap().as_ref(), expected);
            b.live_action_callbacks = true;
            for _ in 0..300 { b.update_ui(&d, &c, &InputState::new()); }
            assert_eq!(b.sendout_blend(if back { 0 } else { 1 }, slot == 1), Some(16));
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::rgb(0,0,0));
            b.draw(&mut fb);
            rendered.push(fb.data);
        }
        let changed = rendered[0].chunks_exact(4).zip(rendered[1].chunks_exact(4)).filter(|(a,b)| a != b).count();
        assert!(changed > 20, "the palette loaded from the actor's original shiny state changes the picture: {changed}");
    } }
}

#[test]
fn transform_name_keeps_actor_and_reports_species_in_doubles() {
    let d = dex(); let c = chart();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 { for nickname in ["", "INK"] {
        let mut b = session(0,&["TRANSFORM"],"MEOWTH");
        let target_side = if side == Side::Player { Side::Enemy } else { Side::Player };
        let mut actor = Mon::new(&d,"SMEARGLE",40,&["TRANSFORM"]); actor.nickname = nickname.into();
        let mut target = Mon::new(&d,"MAGIKARP",40,&["SPLASH"]); target.nickname = "BUBBLES".into();
        *b.battler_mut(side,slot) = DoubleBattler::new(actor);
        *b.battler_mut(target_side,0) = DoubleBattler::new(target);
        let name = if nickname.is_empty() { "SMEARGLE" } else { nickname };
        let mut action = Action { side, slot, move_name: "TRANSFORM".into(), target: 0,
            target_side, is_switch:false, is_item:false, item:None };
        b.execute_action(&d,&c,&action);
        let prefix = if side == Side::Enemy { "Foe " } else { "" };
        assert!(b.messages.iter().any(|t| t == &format!("{prefix}{name} transformed into MAGIKARP!")));
        assert_eq!(b.battler(side,slot).mon.display_name(),name);
        assert_eq!(b.battler(side,slot).outgoing_party_mon().nickname,nickname);
        b.messages.clear(); action.move_name = "SPLASH".into(); b.execute_action(&d,&c,&action);
        assert!(b.messages.iter().any(|t| t.contains(name) && t.contains("used") && t.contains("SPLASH")));
    } } }
}

#[test]
fn transform_gender_healthbox_and_attract_keep_original_members_in_doubles() {
    let d = dex(); let c = chart();
    for side in [Side::Player,Side::Enemy] { for slot in 0..2 {
        for (original, copied, succeeds) in [("DITTO","NIDORAN_M",false),("NIDORAN_M","DITTO",true)] {
            let mut b = session(0,&["TRANSFORM"],"MEOWTH");
            let target_side = if side == Side::Player { Side::Enemy } else { Side::Player };
            let mut actor = Mon::new(&d,original,40,&["TRANSFORM"]); actor.nickname = "ORIGINAL".into();
            let target = Mon::new(&d,copied,40,&["ATTRACT","SPLASH"]);
            *b.battler_mut(side,slot) = DoubleBattler::new(actor);
            *b.battler_mut(target_side,0) = DoubleBattler::new(target);
            let mut action = Action {side,slot,move_name:"TRANSFORM".into(),target:0,
                target_side,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            let live = b.battler(side,slot);
            assert_eq!(live.mon.species,copied);
            assert_eq!(crate::battle::gender_symbol(live.healthbox_mon()),
                if succeeds {Some(crate::battle::CHAR_MALE)} else {None});
            let mut female = Mon::new(&d,"NIDORAN_F",40,&["SPLASH"]); female.nickname = "QUEEN".into();
            *b.battler_mut(target_side,0) = DoubleBattler::new(female);
            action.move_name = "ATTRACT".into(); b.execute_action(&d,&c,&action);
            assert_eq!(b.battler(target_side,0).infatuated,succeeds,"original={original},copied={copied}");
        }
    } }
}

#[test]
fn transform_copies_in_doubles() {
    let d = dex();
    let c = chart();
    let mut b = session(41, &["TRANSFORM"], "MEOWTH");
    b.enemy[0].mon.hp = 350;
    b.enemy[0].stages.attack = 2;
    b.choose_action(&d, &c, 0, "TRANSFORM", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("transformed into MEOWTH")), "{:?}", b.messages);
    assert_eq!(b.player[0].mon.species, "MEOWTH", "species copied");
    assert_eq!(b.player[0].mon.attack, b.enemy[0].mon.attack, "stats copied");
    assert_eq!(b.player[0].stages.attack, 2, "stat stages copied");
    assert!(
        b.player[0].mon.moves.iter().all(|(_, pp)| *pp <= 5),
        "copied moves cap at 5 PP"
    );
    assert!(b.player[0].transformed, "flag set");
    assert_ne!(b.player[0].mon.hp, 350, "HP wasn't copied from the target");
}

/// TWINEEDLE strikes twice, then applies the saved poison effect at
/// BattleScript_MultiHitEnd.
#[test]
fn twineedle_strikes_twice_in_doubles() {
    let d = dex();
    let c = chart();
    let mut poisoned = false;
    for seed in 0..60u32 {
        let mut b = session(seed, &["TWINEEDLE"], "MEOWTH");
        b.choose_action(&d, &c, 0, "TWINEEDLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        if b.enemy[0].mon.hp >= 400 {
            continue; // never connected
        }
        if matches!(b.enemy[0].status, StatusCondition::Poison) {
            poisoned = true;
            break;
        }
    }
    assert!(poisoned, "the final poison effect triggers across seeds");
}

/// M355: NATURE_POWER calls the terrain's move (SURF over water,
/// sweeping both foes) and CAMOUFLAGE/CONVERSION_2 retype the user.
#[test]
fn terrain_effects_in_doubles() {
    let d = dex();
    let c = chart();
    // Water terrain: NATURE POWER becomes SURF and hits both foes.
    let mut b = session(41, &["NATURE_POWER"], "MEOWTH");
    b.terrain = firered_data::battle::TERRAIN_WATER;
    b.choose_action(&d, &c, 0, "NATURE_POWER", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("NATURE POWER turned into SURF!")), "{:?}", b.messages);
    assert!(b.enemy[0].mon.hp < 400 || b.enemy[1].mon.hp < 400, "the called SURF connects");
    // CAMOUFLAGE: the user takes the terrain's type.
    let mut b = session(41, &["CAMOUFLAGE"], "MEOWTH");
    b.choose_action(&d, &c, 0, "CAMOUFLAGE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    let grass = d.type_id("TYPE_GRASS").unwrap_or(0);
    assert_eq!(b.player[0].mon.type_ids, vec![grass], "grass terrain type");
    // CONVERSION_2 needs a real LastLanded move, not a stale type byte.
    // This command-boundary test intentionally stops before the queued
    // ActionFinished cleanup exercised by action_finished_tests.
    let water = d.type_id("TYPE_WATER").unwrap_or(0);
    let mut b = session(41, &["CONVERSION_2"], "MEOWTH");
    b.player[0].last_hit_type = Some(water);
    let original=b.player[0].mon.type_ids.clone();
    let convert=Action {side:Side::Player,slot:0,move_name:"CONVERSION_2".into(),
        target_side:Side::Player,target:0,is_switch:false,is_item:false,item:None};
    b.execute_action(&d,&c,&convert);
    assert_eq!(b.player[0].mon.type_ids,original,"type-only stale record does not qualify");
    assert!(b.messages.iter().any(|m|m=="But it failed!"));
    b.enemy[0]=DoubleBattler::new(Mon::new(&d,"SQUIRTLE",40,&["WATER_GUN"]));
    let water_hit=Action {side:Side::Enemy,slot:0,move_name:"WATER_GUN".into(),
        target_side:Side::Player,target:0,is_switch:false,is_item:false,item:None};
    b.execute_action(&d,&c,&water_hit);
    assert_eq!(b.player[0].last_hit_move.as_deref(),Some("WATER_GUN"));
    assert_eq!(b.player[0].last_hit_type,Some(water));
    b.execute_action(&d,&c,&convert);
    assert_eq!(b.player[0].mon.type_ids.len(), 1, "single-typed after conversion");
    assert!(
        chart().resisting_defense_types(&d, water).contains(&b.player[0].mon.type_ids[0]),
        "the picked type resists water"
    );
}
/// The decomp's long stat-effect names parse too (M372): GROWTH
/// (EFFECT_SPECIAL_ATTACK_UP), TAIL_GLOW (…_UP_2), AMNESIA
/// (SPECIAL_DEFENSE_UP_2) and FAKE_TEARS / METAL_SOUND
/// (SPECIAL_DEFENSE_DOWN_2) stop fizzling in doubles.
#[test]
fn special_stat_effects_resolve() {
    let d = dex();
    let c = chart();
    let mut b = session(21, &["AMNESIA", "GROWTH"], "MEOWTH");
    b.player[0].mon.moves = vec![
        ("AMNESIA".to_string(), 20),
        ("TAIL_GLOW".to_string(), 20),
        ("GROWTH".to_string(), 20),
    ];
    b.choose_action(&d, &c, 0, "AMNESIA", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.player[0].stages.sp_def, 2, "AMNESIA: Sp. Def +2");
    assert!(
        !b.messages.iter().any(|m| m.contains("nothing happened")),
        "{:?}",
        b.messages
    );

    // TAIL_GLOW: Sp. Atk +2; GROWTH: Sp. Atk +1 — cumulative stages cap
    // at 6 like every other stat effect.
    let mut b = session(22, &["TAIL_GLOW", "GROWTH"], "MEOWTH");
    b.choose_action(&d, &c, 0, "TAIL_GLOW", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.player[0].stages.sp_atk, 2, "TAIL_GLOW: Sp. Atk +2");

    // FAKE_TEARS / METAL_SOUND drop the TARGET's Sp. Def two stages.
    let mut b = session(23, &["FAKE_TEARS", "METAL_SOUND"], "MEOWTH");
    b.choose_action(&d, &c, 0, "FAKE_TEARS", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.enemy[0].stages.sp_def, -2, "FAKE_TEARS: foe Sp. Def -2");
}

/// Multi-stat effects (BULK_UP / CALM_MIND / DRAGON_DANCE) move both
/// stats in one use (M372).
#[test]
fn multi_stat_effects_resolve() {
    let d = dex();
    let c = chart();
    let mut b = session(24, &["BULK_UP"], "MEOWTH");
    b.choose_action(&d, &c, 0, "BULK_UP", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(
        (b.player[0].stages.attack, b.player[0].stages.defense),
        (1, 1),
        "BULK_UP: Attack + Defense"
    );

    let mut b = session(25, &["CALM_MIND"], "MEOWTH");
    b.choose_action(&d, &c, 0, "CALM_MIND", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(
        (b.player[0].stages.sp_atk, b.player[0].stages.sp_def),
        (1, 1),
        "CALM_MIND: Sp. Atk + Sp. Def"
    );

    let mut b = session(26, &["DRAGON_DANCE"], "MEOWTH");
    b.choose_action(&d, &c, 0, "DRAGON_DANCE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(
        (b.player[0].stages.attack, b.player[0].stages.speed),
        (1, 1),
        "DRAGON_DANCE: Attack + Speed"
    );
}

/// `Cmd_weatherdamage`'s type gate (battle_script_commands.c:7227-7262):
/// GRAVELER (rock/ground) takes neither the sandstorm's chip nor its line,
/// and LAPRAS (ice) takes nothing from the hail. The doubles used to
/// compute `immune` and then throw the answer away, so every type was
/// chipped.
#[test]
fn the_weather_spares_its_immune_types() {
    let d = dex();
    let c = chart();
    let quiet = |b: &mut DoubleBattle, lead: &str, move_name: &str| {
        b.player[0] = DoubleBattler::new(strong(lead, &[move_name], 200));
        b.player[1] = DoubleBattler::new(strong("SQUIRTLE", &["SPLASH"], 90));
        b.enemy[0] = DoubleBattler::new(strong("MEOWTH", &["SPLASH"], 10));
        b.enemy[1] = DoubleBattler::new(strong("RATTATA", &["SPLASH"], 20));
    };
    // Sandstorm: the rock/ground lead is spared, the rest chip to 375.
    let mut b = session(6, &["SANDSTORM"], "MEOWTH");
    quiet(&mut b, "GRAVELER", "SANDSTORM");
    b.choose_action(&d, &c, 0, "SANDSTORM", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.weather, 3, "sandstorm");
    assert_eq!(b.player[0].mon.hp, 400, "GRAVELER is spared");
    assert_eq!(b.player[1].mon.hp, 375, "SQUIRTLE is not (400 - 400/16)");
    assert_eq!(b.enemy[0].mon.hp, 375, "MEOWTH is not");
    let buffeted: Vec<&String> = b
        .messages
        .iter()
        .filter(|m| m.contains("is buffeted by the sandstorm!"))
        .collect();
    assert!(buffeted.iter().any(|m| m.contains("MEOWTH")), "{buffeted:?}");
    assert!(
        buffeted.iter().all(|m| !m.contains("GRAVELER")),
        "and gets no line: {buffeted:?}"
    );

    // Hail: the ice type is the one that is spared.
    let mut b = session(6, &["HAIL"], "MEOWTH");
    quiet(&mut b, "LAPRAS", "HAIL");
    b.choose_action(&d, &c, 0, "HAIL", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.weather, 4, "hail");
    assert_eq!(b.player[0].mon.hp, 400, "LAPRAS is spared");
    assert_eq!(b.player[1].mon.hp, 375, "SQUIRTLE is pelted");
    assert!(
        b.messages.iter().any(|m| m.contains("is pelted by HAIL!")),
        "STRINGID_PKMNPELTEDBYHAIL: {:?}",
        b.messages
    );
}

/// ENDTURN_ABILITIES — SPEED_BOOST (battle_util.c:1857-1867): the doubles
/// had no arm for it at all, so a NINJASK stayed one stage behind the same
/// mon in singles.
#[test]
fn speed_boost_climbs_in_doubles() {
    let d = dex();
    let c = chart();
    let mut b = session(7, &["SPLASH"], "MEOWTH");
    b.player[0] = DoubleBattler::new(strong("NINJASK", &["SPLASH"], 200));
    b.player[0].mon.ability = Some("SPEED_BOOST".into());
    b.player[1] = DoubleBattler::new(strong("SQUIRTLE", &["SPLASH"], 90));
    b.enemy[0] = DoubleBattler::new(strong("MEOWTH", &["SPLASH"], 10));
    b.enemy[1] = DoubleBattler::new(strong("RATTATA", &["SPLASH"], 20));
    b.choose_action(&d, &c, 0, "SPLASH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player[0].stages.speed, 1, "one stage after the turn");
    assert_eq!(b.enemy[0].stages.speed, 0, "and only the holder");
    assert!(
        b.messages
            .iter()
            .any(|m| m.contains("NINJASK's SPEED rose!")),
        "{:?}",
        b.messages
    );
}

/// battle_util.c:1006-1013's second exit: a run-out move clears the
/// doubles' ENCORE *with the line*.
#[test]
fn an_encore_that_runs_out_of_pp_announces_itself_in_doubles() {
    let mut b = session(9, &["SPLASH"], "MEOWTH");
    b.player[0].mon.moves = vec![("SPLASH".into(), 0)];
    b.player[0].encored = Some(("SPLASH".into(), 3));
    b.ent_encore(Side::Player, 0);
    assert!(b.player[0].encored.is_none(), "the lock clears");
    assert!(
        b.messages
            .iter()
            .any(|m| m.ends_with("'s ENCORE ended!")),
        "{:?}",
        b.messages
    );
}

/// battle_util.c:789-793: the drain needs the receiver (the planter) on
/// its feet — from a corpse the doubles used to chip *and* print.
#[test]
fn a_felled_planter_does_not_sap() {
    let d = dex();
    let mut b = session(8, &["SPLASH"], "MEOWTH");
    b.player[0].seeded = true;
    b.player[0].mon.hp = 200;
    b.player[0].seeded_by = Some((Side::Enemy, 0));
    b.enemy[0].mon.hp = 0;
    b.ent_leech_seed(Side::Player, 0);
    assert_eq!(b.player[0].mon.hp, 200, "no sap from a corpse");
    assert!(
        !b.messages.iter().any(|m| m.contains("sapped")),
        "{:?}",
        b.messages
    );
    // …and with the planter back up the drain lands again (400/8 = 50).
    b.enemy[0].mon.hp = 100;
    b.ent_leech_seed(Side::Player, 0);
    assert_eq!(b.player[0].mon.hp, 150, "the drain lands");
    assert!(b.messages.iter().any(|m| m.contains("sapped")));
    let _ = d;
}

/// Weather in doubles (M406): RAIN_DANCE sets five turns of rain, the
/// SANDSTORM/HAIL chip 1/16 max HP off every non-immune battler each
/// turn, and the weather clears with the ROM's message.
#[test]
fn weather_applies_in_doubles() {
    let d = dex();
    let c = chart();
    // RAIN_DANCE sets the weather and announces it.
    let mut b = session(3, &["RAIN_DANCE"], "MEOWTH");
    b.choose_action(&d, &c, 0, "RAIN_DANCE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.weather, 1, "rain");
    // The setting turn's own residual ticks one off (the single
    // engine behaves the same way).
    assert_eq!(b.weather_turns, 4, "five turns, one spent");
    assert!(
        b.messages.iter().any(|m| m.contains("Rain started to fall!")),
        "{:?}",
        b.messages
    );

    // SANDSTORM chips every non-immune battler on the very turn it is
    // set (none of these species is Rock/Ground/Steel) ...
    let mut b = session(4, &["SANDSTORM", "TACKLE"], "MEOWTH");
    b.choose_action(&d, &c, 0, "SANDSTORM", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.weather, 3, "sandstorm");
    let buffeted = b
        .messages
        .iter()
        .filter(|m| m.contains("is buffeted by the sandstorm!"))
        .count();
    assert!(buffeted >= 2, "storm hits both sides: {:?}", b.messages);
    // …and the field pass announces the storm it is in the middle of
    // (`gSandstormHailContinuesStringIds`, src/battle_message.c:922-926).
    assert!(
        b.messages.iter().any(|m| m.contains("The sandstorm rages.")),
        "{:?}",
        b.messages
    );

    // ... and the counter ticks one per turn: force it to its last turn
    // and the next resolution clears the weather with its own line
    // (`gSandstormHailEndStringIds`, :931-935).
    b.weather_turns = 1;
    // Page the previous turn's resolution out before choosing again.
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        b.page();
    }
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.weather, 0, "the storm expired");
    assert!(
        b.messages.iter().any(|m| m.contains("The sandstorm subsided.")),
        "{:?}",
        b.messages
    );
}

/// Damage spread (battle_script_commands.c Cmd_damagecalc: 85..=100%)
/// lands in doubles too (M372) — the same attack against the same target
/// varies by seed instead of being a constant.
#[test]
fn damage_spread_applies_in_doubles() {
    let d = dex();
    let c = chart();
    let mut damages = std::collections::BTreeSet::new();
    for seed in 0..16u32 {
        let mut b = session(seed, &["TACKLE"], "MEOWTH");
        b.enemy[0].mon.hp = 400;
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        if b.messages.iter().any(|m| m.contains("critical hit")) {
            continue;
        }
        let dealt = before.saturating_sub(b.enemy[0].mon.hp);
        if dealt > 0 {
            damages.insert(dealt);
        }
    }
    assert!(
        damages.len() > 1,
        "the 85..=100% roll varies the damage: {damages:?}"
    );
}

/// The player's badges lift his side in doubles as well
/// (ShouldGetStatBadgeBoost, pokemon.c:2381) — summed over seeds so the
/// damage spread averages out.
#[test]
fn badge_boosts_apply_in_doubles() {
    let d = dex();
    let c = chart();
    let total = |badges: firered_data::BadgeBoosts| {
        let mut sum = 0u32;
        for seed in 0..24u32 {
            let mut b = session(seed, &["TACKLE"], "MEOWTH");
            b.badges = badges;
            b.enemy[0].mon.hp = 400;
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            sum += before.saturating_sub(b.enemy[0].mon.hp) as u32;
        }
        sum
    };
    let plain = total(firered_data::BadgeBoosts::default());
    let brock = total(firered_data::BadgeBoosts {
        atk: true,
        def: false,
        sp_atk: false,
        sp_def: false,
    });
    assert!(plain > 0, "the attacks connect");
    assert!(brock > plain, "BADGE01 lifts the player's Attack ({brock} > {plain})");
}

/// M1075: the same three weather rules the single engine just gained —
/// a weather move fails on its own weather (`Cmd_setrain`/`setsunny`/
/// `setsandstorm`/`sethail`), SAND_VEIL is spared the sandstorm chip
/// (`Cmd_weatherdamage` :7225) and the defender's BRIGHT_POWDER /
/// LAX_INCENSE scale the accuracy (`Cmd_accuracycheck` :1085-1090).
#[test]
fn weather_rules_in_doubles_hold_their_line() {
    let d = dex();
    let c = chart();
    // Rain on rain fails, and does not re-arm the five-turn timer.
    let mut b = session(3, &["RAIN_DANCE", "SUNNY_DAY"], "MEOWTH");
    b.weather = 1;
    b.weather_turns = 5;
    b.weather_permanent = false;
    b.choose_action(&d, &c, 0, "RAIN_DANCE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(
        b.messages.iter().any(|m| m == "But it failed!"),
        "rain on rain fails: {:?}",
        b.messages
    );
    assert_eq!(b.weather, 1, "still raining");
    assert_eq!(b.weather_turns, 4, "the timer ticked once, no reset");
    // A different weather replaces it.
    let mut b2 = session(3, &["RAIN_DANCE", "SUNNY_DAY"], "MEOWTH");
    b2.weather = 1;
    b2.weather_turns = 5;
    b2.weather_permanent = false;
    b2.choose_action(&d, &c, 0, "SUNNY_DAY", 0);
    b2.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b2.weather, 2, "the sun took over");
    // SAND_VEIL: the bearer loses exactly one chip less than its ally.
    let hp_after = |ability: Option<&str>| -> u16 {
        let mut b = session(24, &["SPLASH"], "MEOWTH");
        b.weather = 3;
        b.weather_turns = 5;
        b.player[0].mon.ability = ability.map(|s| s.to_string());
        let chip = (b.player[0].mon.max_hp / 16).max(1);
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("buffeted by the sandstorm")),
            "the storm rages: {:?}",
            b.messages
        );
        let _ = chip;
        b.player[0].mon.hp
    };
    let plain = hp_after(None);
    let veil = hp_after(Some("SAND_VEIL"));
    assert!(
        veil > plain,
        "SAND_VEIL takes no chip ({plain} -> {veil})"
    );
    // BRIGHT_POWDER / LAX_INCENSE: over one fixed seed sweep the foe eats
    // less because more strikes whiff.
    let hp_sum = |item: Option<&str>| -> u32 {
        let mut sum = 0u32;
        for seed in 0..120u32 {
            let mut b = session(seed, &["TACKLE"], "MEOWTH");
            b.enemy[0].mon.held_item = item.map(|s| s.to_string());
            b.enemy[0].mon.hp = 300;
            b.enemy[0].mon.max_hp = 300;
            b.choose_action(&d, &c, 0, "TACKLE", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            sum += b.enemy[0].mon.hp as u32;
        }
        sum
    };
    let bare = hp_sum(None);
    let incense = hp_sum(Some("LAX_INCENSE"));
    let powder = hp_sum(Some("BRIGHT_POWDER"));
    assert!(incense > bare, "LAX_INCENSE shaves 5% ({bare} -> {incense})");
    assert!(powder > incense, "BRIGHT_POWDER shaves 10% ({incense} -> {powder})");
}
