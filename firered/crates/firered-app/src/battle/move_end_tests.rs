//! Differential command tests use the frozen literal-C inputs and outputs.
//! They admit the saved native command boundary, not a fabricated prior turn.
//! Full queued action/AF/controller coverage belongs to the separate drivers.
use super::*;
use serde_json::Value;

fn name(dex: &Pokedex, id: u64) -> Option<String> {
    match id {
        0 => None,
        65535 => Some("UNAVAILABLE".into()),
        _ => Some(dex.move_by_id(id as u32).unwrap().name.clone()),
    }
}

fn fixture(dex: &Pokedex) -> Battle {
    Battle::new(
        dex,
        vec![Mon::new(
            dex,
            "PORYGON",
            50,
            &["AGILITY", "CONVERSION_2", "PSYBEAM", "METRONOME"],
        )],
        "PORYGON",
        50,
        29,
    )
}

fn get<'a>(value: &'a Value, first: &str, alternative: &str) -> &'a Value {
    value.get(first).unwrap_or_else(|| &value[alternative])
}

fn admit(b: &mut Battle, dex: &Pokedex, before: &Value) -> native_action::ActionContext {
    let actor = get(before, "attacker", "actor").as_u64().unwrap() as usize;
    let current = name(dex, before["current"].as_u64().unwrap()).unwrap_or("NONE".into());
    let chosen = name(dex, before["chosen"].as_u64().unwrap());
    let mut ctx = native_action::ActionContext::selected(
        b,
        actor == 0,
        chosen.clone().unwrap_or("NONE".into()),
        false,
    );
    ctx.native_chosen = chosen;
    ctx.current = current.clone();
    ctx.target = before["target"].as_u64().unwrap() as usize;
    ctx.marker = before["marker"].as_u64().unwrap() as u32;
    ctx.obeyed = ctx.marker & native_action::OBEYS != 0;
    for id in 0..2 {
        b.single_history.landed[id] = name(
            dex,
            get(before, "last_landed", "landed")[id].as_u64().unwrap(),
        );
        b.single_history.resulting[id] = name(
            dex,
            get(before, "last_resulting", "resulting")[id]
                .as_u64()
                .unwrap(),
        );
        b.single_history.source[id] =
            match get(before, "last_hit_by", "source")[id].as_u64().unwrap() {
                255 => None,
                n => Some(n as usize),
            };
        let hit_type = get(before, "last_hit_by_type", "hit_type")[id]
            .as_u64()
            .unwrap() as u8;
        let last = name(dex, get(before, "last_moves", "last")[id].as_u64().unwrap());
        let printed = name(
            dex,
            get(before, "last_printed", "printed")[id].as_u64().unwrap(),
        );
        if id == 0 {
            b.player_last_hit_type = Some(hit_type);
            b.player_last_move = last;
            b.player_last_printed_move = printed;
        } else {
            b.enemy_last_hit_type = Some(hit_type);
            b.enemy_last_move = last;
            b.enemy_last_printed_move = printed;
        }
        b.single_absent[id] =
            before.get("absent").and_then(Value::as_u64).unwrap_or(0) & (1 << id) != 0;
        b.single_selected_absent[id] = before
            .get("struct_absent")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            & (1 << id)
            != 0;
    }
    let dynamic = before["dynamic_type"].as_u64().unwrap_or(0) as u8;
    let current_type = if dynamic & 0xc0 != 0 {
        dynamic & 0x3f
    } else {
        dex.move_(&current).map_or(0, |m| m.type_id)
    };
    b.native_single_move_begin(current_type);
    b.native_single_move_result(before["flags"].as_u64().unwrap() as u8);
    for id in 0..2 {
        if ctx.marker & (1 << (28 + id)) != 0 {
            b.native_single_move_fainted(id);
        }
    }
    ctx
}

fn check(b: &Battle, dex: &Pokedex, expected: &Value, case: &str) {
    for id in 0..2 {
        assert_eq!(
            b.single_history.landed[id],
            name(
                dex,
                get(expected, "last_landed", "landed")[id].as_u64().unwrap()
            ),
            "{case}: landed[{id}]"
        );
        assert_eq!(
            b.single_history.resulting[id],
            name(
                dex,
                get(expected, "last_resulting", "resulting")[id]
                    .as_u64()
                    .unwrap()
            ),
            "{case}: resulting[{id}]"
        );
        let source = match get(expected, "last_hit_by", "source")[id].as_u64().unwrap() {
            255 => None,
            n => Some(n as usize),
        };
        assert_eq!(b.single_history.source[id], source, "{case}: source[{id}]");
        let (hit_type, last, printed) = if id == 0 {
            (
                b.player_last_hit_type,
                &b.player_last_move,
                &b.player_last_printed_move,
            )
        } else {
            (
                b.enemy_last_hit_type,
                &b.enemy_last_move,
                &b.enemy_last_printed_move,
            )
        };
        assert_eq!(
            hit_type.unwrap_or(0) as u64,
            get(expected, "last_hit_by_type", "hit_type")[id]
                .as_u64()
                .unwrap(),
            "{case}: type[{id}]"
        );
        assert_eq!(
            *last,
            name(
                dex,
                get(expected, "last_moves", "last")[id].as_u64().unwrap()
            ),
            "{case}: last[{id}]"
        );
        assert_eq!(
            *printed,
            name(
                dex,
                get(expected, "last_printed", "printed")[id]
                    .as_u64()
                    .unwrap()
            ),
            "{case}: printed[{id}]"
        );
    }
}

#[test]
fn original_update_last_command_rows_and_commit_once() {
    let dex = Pokedex::load();
    let mut checked = 0;
    for line in
        include_str!("../../../../assets/recreation-battle-pp/moveend-history-native/trace.jsonl")
            .lines()
    {
        let row: Value = serde_json::from_str(line).unwrap();
        let before = &row["before_moveend"];
        let after = &row["after_moveend"];
        if [before, after]
            .iter()
            .any(|v| v["attacker"].as_u64().unwrap() > 1 || v["target"].as_u64().unwrap() > 1)
        {
            continue;
        }
        // Single currently owns valid u8 type IDs, not the entire raw u16 bank.
        if row["case"] == "raw-u16-type-bank-width-control" {
            continue;
        }
        let mut b = fixture(&dex);
        let ctx = admit(&mut b, &dex, before);
        b.native_single_move_context(&ctx);
        assert!(b.native_single_move_commit());
        check(&b, &dex, after, row["case"].as_str().unwrap());
        assert!(!b.native_single_move_commit());
        let mut stale = ctx.clone();
        stale.player = !stale.player;
        stale.current = "SPLASH".into();
        stale.target ^= 1;
        b.native_single_move_finish(&stale);
        check(&b, &dex, after, row["case"].as_str().unwrap());
        checked += 1;
    }
    assert_eq!(
        checked, 24,
        "all two-bank original command rows except raw-width control"
    );
}

#[test]
fn original_choice_precedes_swap_and_failed_does_not_suppress_lock() {
    let dex = Pokedex::load();
    let mut checked = 0;
    for line in include_str!(
        "../../../../assets/recreation-battle-pp/choice-moveend-history-native/trace.jsonl"
    )
    .lines()
    {
        let row: Value = serde_json::from_str(line).unwrap();
        let before = &row["before_choice"];
        let after = &row["after_update_last"];
        if [before, after]
            .iter()
            .any(|v| v["attacker"].as_u64().unwrap() > 1 || v["target"].as_u64().unwrap() > 1)
        {
            continue;
        }
        let mut b = fixture(&dex);
        let ctx = admit(&mut b, &dex, before);
        for id in 0..2 {
            let mon = if id == 0 { &mut b.player } else { &mut b.enemy };
            mon.held_item =
                (row["held_items_before_choice"][id] == 186).then(|| "CHOICE_BAND".into());
            let book = if row["case"] == "selected-psych-up-snatch-thief-band-not-knows" && id == 1
            {
                "SPLASH"
            } else {
                ctx.native_chosen.as_deref().unwrap_or("SPLASH")
            };
            mon.moves = vec![(book.into(), 10)];
        }
        b.native_single_move_finish(&ctx);
        check(&b, &dex, after, row["case"].as_str().unwrap());
        for (id, lock) in [&b.player_choiced, &b.enemy_choiced]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                *lock,
                name(&dex, row["choice_after_update_last"][id].as_u64().unwrap()),
                "{} Choice[{id}]",
                row["case"]
            );
        }
        checked += 1;
    }
    assert_eq!(checked, 10);
}

#[test]
fn original_prefix_command_outputs_feed_same_moveend_without_inferred_flags() {
    let dex = Pokedex::load();
    let mut checked = 0;
    for line in include_str!(
        "../../../../assets/recreation-battle-pp/moveend-prefix-history-native/trace.jsonl"
    )
    .lines()
    {
        let row: Value = serde_json::from_str(line).unwrap();
        let before = &row["before_moveend"];
        let after = &row["after_moveend"];
        if [before, after]
            .iter()
            .any(|v| v["actor"].as_u64().unwrap() > 1 || v["target"].as_u64().unwrap() > 1)
        {
            continue;
        }
        let mut b = fixture(&dex);
        let ctx = admit(&mut b, &dex, before);
        b.native_single_move_finish(&ctx);
        check(&b, &dex, after, row["case"].as_str().unwrap());
        checked += 1;
    }
    assert_eq!(checked, 40);
}

#[test]
fn final_actual_context_refresh_and_explicit_current_override_are_separate() {
    let dex = Pokedex::load();
    let mut b = fixture(&dex);
    let mut ctx = native_action::ActionContext::selected(&b, true, "METRONOME".into(), false);
    ctx.obeyed = true;
    ctx.marker |= native_action::ATTACKSTRING_PRINTED;
    b.native_single_move_begin(14);
    b.native_single_move_context(&ctx);
    ctx.current = "AGILITY".into();
    ctx.target = 0;
    b.native_single_move_finish(&ctx);
    assert_eq!(b.single_history.landed[0].as_deref(), Some("AGILITY"));
    assert_eq!(b.single_history.resulting[0].as_deref(), Some("AGILITY"));
    assert_eq!(b.player_last_move.as_deref(), Some("METRONOME"));
    b.native_single_move_begin(0);
    b.native_single_move_context(&ctx);
    b.native_single_move_current(None);
    b.native_single_move_finish(&ctx);
    assert_eq!(
        b.single_history.resulting[0], None,
        "original switchindata Current=NONE survives a deferred clone"
    );
}

#[test]
fn end2_and_pursuit_partial_range_never_run_update_last() {
    let dex = Pokedex::load();
    for partial in [false, true] {
        let mut b = fixture(&dex);
        b.player.held_item = Some("CHOICE_BAND".into());
        let mut ctx = native_action::ActionContext::selected(&b, true, "AGILITY".into(), false);
        ctx.obeyed = true;
        ctx.marker |= native_action::ATTACKSTRING_PRINTED;
        b.native_single_move_begin(14);
        b.native_single_move_context(&ctx);
        if partial {
            b.single_pursuit_subscript = true;
        } else {
            b.native_single_move_skip(true);
        }
        b.native_single_move_finish(&ctx);
        assert_eq!(b.single_history.landed, [None, None]);
        assert_eq!(b.single_history.resulting, [None, None]);
        assert_eq!(b.player_last_move, None);
        assert_eq!(b.player_last_printed_move, None);
        assert_eq!(b.player_choiced.as_deref(), partial.then_some("AGILITY"));
    }
}

// These exercise the real dispatch/helper predicates with initial declared
// battlers and a selected/called entry. No incoming history is injected.
fn dispatch_fixture(
    dex: &Pokedex,
    move_name: &str,
    enemy: &str,
    seed: u32,
    prepare: impl FnOnce(&mut Battle),
    called: bool,
) -> (Battle, native_action::ActionContext) {
    let mut b = Battle::new(
        dex,
        vec![Mon::new(dex, "SMEARGLE", 50, &[move_name])],
        enemy,
        50,
        seed,
    );
    prepare(&mut b);
    let mut ctx = native_action::ActionContext::selected(&b, true, move_name.into(), false);
    if called {
        ctx.canceller = native_action::Canceller::Complete;
        ctx.entry = native_action::Entry::Called;
        ctx.obeyed = true;
        ctx.marker |= native_action::OBEYS;
    }
    b.native_single_move_begin(dex.move_(move_name).unwrap().type_id);
    let mut steps = Vec::new();
    dispatch_effect(
        &mut b,
        dex,
        &TypeChart::load(),
        &mut steps,
        true,
        move_name.into(),
        false,
        None,
        &mut ctx,
    );
    b.native_single_move_finish(&ctx);
    (b, ctx)
}

#[test]
fn actual_absorbing_scripts_set_noeffect_but_flashfire_does_not() {
    let dex = Pokedex::load();
    for (mv, enemy, ability) in [
        ("WATER_GUN", "VAPOREON", "WATER_ABSORB"),
        ("THUNDER_SHOCK", "JOLTEON", "VOLT_ABSORB"),
    ] {
        for full in [false, true] {
            let (b, _) = dispatch_fixture(
                &dex,
                mv,
                enemy,
                0,
                |b| {
                    b.enemy.ability = Some(ability.into());
                    if !full {
                        b.enemy.hp /= 2;
                    }
                },
                false,
            );
            assert_eq!(
                b.single_move_end.as_ref().unwrap().flags & 0x29,
                8,
                "{mv} full={full}"
            );
            assert_eq!(b.single_history.landed[1].as_deref(), Some("UNAVAILABLE"));
            assert_eq!(b.single_history.source[1], Some(0));
        }
    }
    let (b, _) = dispatch_fixture(
        &dex,
        "EMBER",
        "NINETALES",
        0,
        |b| {
            b.enemy.ability = Some("FLASH_FIRE".into());
        },
        false,
    );
    assert_eq!(b.single_move_end.as_ref().unwrap().flags & 0x29, 0);
    assert_eq!(b.single_history.landed[1].as_deref(), Some("EMBER"));
}

#[test]
fn actual_no_pp_and_ohko_failure_commands_do_not_produce_landed_moves() {
    let dex = Pokedex::load();
    for called in [false, true] {
        let (b, _) = dispatch_fixture(
            &dex,
            "TACKLE",
            "RATTATA",
            0,
            |b| {
                b.player.moves[0].1 = 0;
            },
            called,
        );
        assert_eq!(b.single_move_end.as_ref().unwrap().flags & 0x29, 1);
        assert_eq!(b.single_history.landed[1].as_deref(), Some("UNAVAILABLE"));
    }
    for (enemy, ability, seed) in [
        ("MAGNEMITE", Some("STURDY"), 0),
        // Constructor seed 1 mixes to 0x9e3779b2; native Random yields
        // 38495 (95 modulo 100), beyond the same-level Fissure threshold.
        ("RATTATA", None, 1),
        ("SHEDINJA", Some("WONDER_GUARD"), 0),
    ] {
        let (b, _) = dispatch_fixture(
            &dex,
            "FISSURE",
            enemy,
            seed,
            |b| {
                b.enemy.ability = ability.map(str::to_string);
            },
            false,
        );
        assert_ne!(b.single_move_end.as_ref().unwrap().flags & 1, 0, "{enemy}");
        assert_eq!(
            b.single_history.landed[1].as_deref(),
            Some("UNAVAILABLE"),
            "{enemy}"
        );
    }
}

#[test]
fn actual_bide_storing_obeys_differs_from_initial_entry() {
    let dex = Pokedex::load();
    for (phase, expected_obeys) in [(0, true), (1, false)] {
        let (b, ctx) = dispatch_fixture(
            &dex,
            "BIDE",
            "RATTATA",
            0,
            |b| {
                b.bide_phase = phase;
                if phase != 0 {
                    b.bide_lock = Some("BIDE".into());
                }
            },
            false,
        );
        assert_eq!(ctx.obeyed, expected_obeys);
        assert_eq!(
            b.single_history.landed[ctx.target].as_deref(),
            Some(if expected_obeys {
                "BIDE"
            } else {
                "UNAVAILABLE"
            })
        );
    }
}

#[test]
fn actual_seeded_grass_and_confuse_miss_use_their_original_failure_flags() {
    let dex = Pokedex::load();
    let (b, _) = dispatch_fixture(&dex, "LEECH_SEED", "BULBASAUR", 0, |_| {}, false);
    assert_eq!(b.single_move_end.as_ref().unwrap().flags & 0x29, 1);
    // This is a Battle constructor seed, not an un-mixed gRngValue.
    // Seed 1's first native draw is 38495: 95 modulo 100 misses Supersonic 55.
    let (b, _) = dispatch_fixture(&dex, "SUPERSONIC", "RATTATA", 1, |_| {}, false);
    assert_eq!(b.single_move_end.as_ref().unwrap().flags & 0x29, 0x21);
}

#[test]
fn actual_fixed_and_multihit_typecalc_wonderguard_exits_produce_unavailable() {
    let dex = Pokedex::load();
    for mv in [
        "DRAGON_RAGE",
        "SEISMIC_TOSS",
        "SUPER_FANG",
        "DOUBLE_SLAP",
        "THRASH",
    ] {
        let (b, _) = dispatch_fixture(
            &dex,
            mv,
            "SHEDINJA",
            0,
            |b| {
                b.enemy.ability = Some("WONDER_GUARD".into());
                // Admitted original Foresight status: permits the Normal/Fighting
                // typecalc to reach WG, rather than the matrix Ghost immunity.
                b.enemy_foresight = true;
            },
            false,
        );
        assert_ne!(b.single_move_end.as_ref().unwrap().flags & 1, 0, "{mv}");
        assert_eq!(
            b.single_history.landed[1].as_deref(),
            Some("UNAVAILABLE"),
            "{mv}"
        );
        assert_eq!(b.single_history.source[1], Some(0), "{mv}");
    }
}
