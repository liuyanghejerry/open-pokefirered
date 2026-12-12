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
    m.max_hp = 200;
    m.hp = 200;
    m
}

fn session() -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["SCRATCH", "SURF"], 200),
        strong("SQUIRTLE", &["TACKLE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        7,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// TARGET_BOTH (SURF): both foes take the hit, the ally stays clean —
/// unlike TARGET_FOES_AND_ALLY (EARTHQUAKE), which also catches the
/// ally. The ally is made a Ghost here so the foes' TACKLE cannot touch
/// it: the only move that could is SURF itself.
#[test]
fn surf_sweeps_both_foes_without_ally() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[1] = DoubleBattler::new(strong("GASTLY", &["TACKLE"], 90));
    let f0 = b.enemy[0].mon.hp;
    let f1 = b.enemy[1].mon.hp;
    let ally = b.player[1].mon.hp;
    b.choose_action(&d, &c, 0, "SURF", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b.enemy[0].mon.hp < f0 && b.enemy[1].mon.hp < f1, "both hit");
    assert_eq!(b.player[1].mon.hp, ally, "ally untouched by TARGET_BOTH");
}

#[test]
fn live_surf_applies_each_targets_hp_on_its_own_controller_return() {
    let dex = dex();
    let chart = chart();
    let mut b = session();
    b.live_action_callbacks = true;
    b.anim_on = false;
    b.phase = DPhase::Resolve;
    b.messages.clear();
    let action = Action {
        side: Side::Player, slot: 0, move_name: "SURF".into(), target_side: Side::Enemy,
        target: 0, is_switch: false, is_item: false, item: None,
    };
    let before = b.enemy.each_ref().map(|m| m.mon.hp);
    let ally = b.player[1].mon.hp;
    b.execute_action(&dex, &chart, &action);
    assert_eq!(b.enemy.each_ref().map(|m| m.mon.hp), before, "attack text precedes damage");
    let mut hit = [false; 2];
    for _ in 0..5000 {
        let input = InputState::default();
        b.update_ui(&dex, &chart, &input);
        b.native_present_text_printer(&input, false);
        if !hit[0] && b.enemy[0].mon.hp < before[0] {
            assert_eq!(b.enemy[1].mon.hp, before[1], "right-hand target still waiting");
            hit[0] = true;
        }
        if b.enemy[1].mon.hp < before[1] { hit[1] = true; }
        if b.live_strike.is_none() { break; }
    }
    assert_eq!(hit, [true, true]);
    assert!(b.live_strike.is_none(), "returned to the action owner");
    assert_eq!(b.player[1].mon.hp, ally);
}

#[test]
fn magnitude_selects_one_original_power_before_all_three_targets() {
    let dex = dex();
    let chart = chart();
    let mut b = session();
    b.messages.clear();
    b.player[0].mon.moves = vec![("MAGNITUDE".into(), 30)];
    b.rng = EncounterRng::new(6);
    let mut reference = b.rng.clone();
    let (_, number) = crate::battle::magnitude_power(reference.next(100));
    let action = Action {
        side: Side::Player, slot: 0, move_name: "MAGNITUDE".into(), target_side: Side::Enemy,
        target: 0, is_switch: false, is_item: false, item: None,
    };
    b.execute_action(&dex, &chart, &action);
    let strengths: Vec<_> = b.messages.iter().filter(|s| s.starts_with("MAGNITUDE ")).collect();
    assert_eq!(strengths, vec![&format!("MAGNITUDE {number}!")]);
    assert!(b.player[1].mon.hp < 200 && b.enemy.iter().all(|m| m.mon.hp < 200));
    assert_eq!(b.player[0].mon.moves[0].1, 29);
}

fn grouped_action(b: &mut DoubleBattle, dex: &Pokedex, side: Side, slot: usize, name: &str, target: usize) -> Action {
    b.live_action_callbacks = true;
    b.anim_on = false;
    b.phase = DPhase::Resolve;
    b.messages.clear();
    let user = b.battler_mut(side, slot);
    user.mon.moves = vec![(name.into(), dex.move_(name).unwrap().pp)];
    user.party_moves = user.mon.moves.clone();
    if name == "RAZOR_WIND" { user.charging = true; }
    for id in 0..4 {
        let (s, i) = battler_at(id);
        let mon = b.battler_mut(s, i);
        mon.mon.ability = None;
        mon.mon.type_ids = vec![dex.type_id("TYPE_NORMAL").unwrap()];
        mon.always_hit = 2;
        mon.sure_hit_by = Some((side, slot));
    }
    Action { side, slot, move_name: name.into(), target_side: side.other(), target,
        is_switch: false, is_item: false, item: None }
}

fn hp_banks(b: &DoubleBattle) -> [u16; 4] {
    std::array::from_fn(|id| { let (s, i) = battler_at(id); b.battler(s, i).mon.hp })
}

#[test]
fn native_group_commands_match_original_power_rng_and_target_order() {
    // FNV-1a over little-endian command outputs from pret/pokefirered 037335f4.
    fn add(hash: &mut u64, value: u32, bytes: usize) {
        for byte in &value.to_le_bytes()[..bytes] {
            *hash = (*hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3);
        }
    }
    const START: u64 = 0xcbf29ce484222325;
    let d = dex();
    let spec = firered_data::battle::MultiHitSpec::from_move(d.move_("FURY_ATTACK").unwrap()).unwrap();
    let mut hash = START;
    for seed in 0..65536 {
        let mut rng = EncounterRng::from_native_state(seed);
        let (power, level) = crate::battle::magnitude_power(rng.next(100));
        let hits = spec.count(|| rng.next(65536));
        add(&mut hash, u32::from(power), 2);
        add(&mut hash, u32::from(level), 1);
        add(&mut hash, u32::from(hits), 1);
        add(&mut hash, rng.state(), 4);
        add(&mut hash, rng.calls() as u32, 1);
    }
    assert_eq!(hash, 0x61e6441525ebdd72);
    hash = START;
    let mut b = session();
    for actor in 0..4 {
        for mask in 0..16 {
            b.native_absent = std::array::from_fn(|id| mask & (1 << id) != 0);
            let (side, slot) = battler_at(actor);
            for (s, i) in b.sweep_targets(side, slot) { add(&mut hash, battler_index(s,i) as u32, 1); }
            add(&mut hash, 255, 1);
        }
    }
    assert_eq!(hash, 0x8aa0f51901e293a1);
    hash = START;
    for max_hp in 1..=511 {
        for hp in 0..=max_hp {
            add(&mut hash, u32::from(firered_data::battle::hp_scaled_power(150, hp, max_hp)), 2);
        }
    }
    assert_eq!(hash, 0xe177f32febbdc398);

    let species = ["CHARMANDER", "SQUIRTLE", "PIKACHU", "GEODUDE", "EEVEE", "SNORLAX"];
    let defenders = species.map(|name| Mon::new(&d, name, 50, &["GROWL"]));
    hash = START;
    for side in 0..2 {
        for mask in 0..64 {
            let members: [Mon; 6] = std::array::from_fn(|slot| {
                let name = species[if side == 0 { slot } else { 5 - slot }];
                let mut mon = Mon::new(&d, name, 10 + 17 * slot as u8, &["GROWL"]);
                if mask & (1 << slot) == 0 {
                    match slot % 3 {
                        0 => mon.hp = 0,
                        1 => mon.is_egg = true,
                        _ => mon.status = Some(StatusCondition::Burn),
                    }
                }
                mon
            });
            for helping in [false, true] {
                for defender in &defenders {
                    let mut end = 254;
                    for (slot, member) in members.iter().enumerate() {
                        if let Some(damage) = firered_data::battle::beat_up_damage(&d, member, defender, 10, helping) {
                            add(&mut hash, slot as u32, 1);
                            add(&mut hash, damage, 4);
                            end = 255;
                        }
                    }
                    add(&mut hash, end, 1);
                }
            }
        }
    }
    assert_eq!(hash, 0xd9d8d71d8b32840d);

}

fn drive_group(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart, action: &Action) -> (Vec<usize>, Vec<String>) {
    let mut previous = hp_banks(b);
    let mut order = Vec::new();
    let mut text = Vec::new();
    b.execute_action(dex, chart, action);
    let mut input = InputState::default();
    for frame in 0..16000 {
        if b.live_strike.is_none() { return (order, text); }
        input.begin_frame();
        if frame % 4 == 0 { input.press(GbButton::A); } else { input.release(GbButton::A); }
        b.update_ui(dex, chart, &input);
        b.native_present_text_printer(&input, false);
        if b.native_present_animation().is_some() {
            assert!(b.move_animation_vblank(), "{} frame {frame}", action.move_name);
        }
        let current = hp_banks(b);
        for id in 0..4 {
            if previous[id] != current[id] { order.push(id); }
        }
        previous = current;
        if let Some(line) = b.messages.first() {
            if !line.is_empty() && text.last() != Some(line) { text.push(line.clone()); }
        }
    }
    panic!("{} never returned: {:?}", action.move_name, b.double_present_projection());
}

#[test]
fn live_spread_table_covers_both_flanks_and_all_four_users() {
    let dex = dex();
    let chart = chart();
    let mut damaging = 0;
    let mut status = 0;
    for id in 1..dex.moves_count() {
        let Some(mv) = dex.move_by_id(id) else { continue; };
        if !matches!(mv.target, 8 | 32) { continue; }
        if mv.power == 0 { status += 1; } else { damaging += 1; }
        for animate in [false, true] {
            for actor in 0..4 {
                let mut b = session();
                let (side, slot) = battler_at(actor);
                let action = grouped_action(&mut b, &dex, side, slot, &mv.name, 1);
                b.anim_on = animate;
                let (actual, text) = drive_group(&mut b, &dex, &chart, &action);
                let foe = battler_index(side.other(), 1);
                let expected: Vec<_> = if mv.target == 8 { vec![foe, foe ^ 2] }
                    else { (0..4).filter(|&i| i != actor).collect() };
                if mv.power != 0 {
                    let mut order = expected;
                    if mv.effect == "EFFECT_EXPLOSION" { order.insert(0, actor); }
                    assert_eq!(actual, order, "{} from {actor}: {text:?}", mv.name);
                } else if mv.name == "TEETER_DANCE" {
                    for id in 0..4 {
                        let (s,i) = battler_at(id);
                        assert_eq!(b.battler(s,i).confusion != 0, id != actor);
                    }
                } else {
                    let stat = super::effects::parse_stat_effects(&mv.effect).unwrap()[0].0;
                    for id in 0..4 {
                        let (s,i) = battler_at(id);
                        assert_eq!(stage_of(&b.battler(s,i).stages, stat), if expected.contains(&id) { -1 } else { 0 }, "{}", mv.name);
                    }
                }
                let cost = u8::from(mv.name != "RAZOR_WIND");
                assert_eq!(b.battler(side,slot).mon.moves[0].1, mv.pp - cost, "{} from {actor}", mv.name);
            }
        }
    }
    assert_eq!((damaging, status), (21, 6));
}

#[test]
fn live_spread_absorb_protect_substitute_and_ko_are_local_to_the_target() {
    let dex = dex();
    let chart = chart();
    for mode in ["WATER_ABSORB", "PROTECT", "SUBSTITUTE", "FAINT"] {
        let mut b = session();
        let action = grouped_action(&mut b, &dex, Side::Player, 1, "SURF", 1);
        let target = &mut b.enemy[1];
        match mode {
            "WATER_ABSORB" => { target.mon.ability = Some(mode.into()); target.mon.hp = 75; }
            "PROTECT" => target.protected = true,
            "SUBSTITUTE" => target.sub_hp = 1,
            _ => target.mon.hp = 1,
        }
        let (order, _) = drive_group(&mut b, &dex, &chart, &action);
        let expected = if matches!(mode, "WATER_ABSORB" | "FAINT") { vec![3, 1] } else { vec![1] };
        assert_eq!(order, expected, "{mode}");
        assert_eq!(b.enemy[1].mon.hp, match mode { "WATER_ABSORB" => 125, "FAINT" => 0, _ => 200 });
        assert_eq!(b.enemy[1].sub_hp, 0);
    }
}

#[test]
fn live_series_commits_one_hit_per_controller_and_names_eligible_beat_up_members() {
    let dex = dex();
    let chart = chart();
    for (name, min, max) in [("DOUBLE_KICK", 2, 2), ("FURY_ATTACK", 2, 5), ("TRIPLE_KICK", 3, 3), ("TWINEEDLE", 2, 2), ("BEAT_UP", 3, 3)] {
        let mut b = session();
        let action = grouped_action(&mut b, &dex, Side::Player, 0, name, 1);
        b.enemy[1].mon.max_hp = 1000;
        b.enemy[1].mon.hp = 1000;
        b.player_party.push(strong("PIKACHU", &["GROWL"], 15));
        let mut ill = strong("ABRA", &["TELEPORT"], 15);
        ill.status = Some(StatusCondition::Burn);
        b.player_party.push(ill);
        let mut egg = strong("TOGEPI", &["GROWL"], 15);
        egg.is_egg = true;
        b.player_party.push(egg);
        let (order, text) = drive_group(&mut b, &dex, &chart, &action);
        assert!((min..=max).contains(&order.len()) && order.iter().all(|&target| target == 3), "{name}: {order:?} {text:?}");
        if name == "BEAT_UP" {
            let attacks: Vec<_> = text.iter().filter(|s| s.ends_with("'s attack!")).map(String::as_str).collect();
            assert_eq!(attacks, ["CHARMANDER's attack!", "SQUIRTLE's attack!", "PIKACHU's attack!"]);
        } else {
            assert!(text.contains(&format!("Hit {} time(s)!", order.len())), "{name}: {text:?}");
        }
        assert_eq!(b.player[0].mon.moves[0].1, dex.move_(name).unwrap().pp - 1);
    }
}

#[test]
fn live_every_repeated_move_can_target_either_flank_or_its_partner() {
    let dex = dex();
    let chart = chart();
    let mut moves = 0;
    for mv in (1..dex.moves_count()).filter_map(|id| dex.move_by_id(id)) {
        let spec = firered_data::battle::MultiHitSpec::from_move(mv);
        if spec.is_none() && mv.name != "BEAT_UP" { continue; }
        moves += 1;
        for animate in [false, true] {
            for actor in 0..4 {
                let (side, slot) = battler_at(actor);
                let mut b = session();
                let mut action = grouped_action(&mut b, &dex, side, slot, &mv.name, slot ^ 1);
                b.anim_on = animate;
                if slot == 1 { action.target_side = side; }
                let target = b.battler_mut(action.target_side, action.target);
                target.mon.hp = 2000;
                target.mon.max_hp = 2000;
                let (order, text) = drive_group(&mut b, &dex, &chart, &action);
                let (lo, hi) = spec.as_ref().map_or((2, 2), |s| (s.min, s.max));
                assert!((usize::from(lo)..=usize::from(hi)).contains(&order.len()), "{} {actor} {text:?}", mv.name);
                assert!(order.iter().all(|&id| id == battler_index(action.target_side, action.target)), "{} {order:?}", mv.name);
                assert_eq!(b.battler(side, slot).mon.moves[0].1, mv.pp - 1);
            }
        }
    }
    assert_eq!(moves, 17);
}

#[test]
fn live_damp_teeter_dance_and_endure_stop_only_the_native_targets_and_hits() {
    let dex = dex();
    let chart = chart();
    for holder in 0..4 {
        let mut b = session();
        let action = grouped_action(&mut b, &dex, Side::Enemy, 1, "EXPLOSION", 1);
        let (s, i) = battler_at(holder);
        b.battler_mut(s, i).mon.ability = Some("DAMP".into());
        let (order, text) = drive_group(&mut b, &dex, &chart, &action);
        assert!(order.is_empty() && text.iter().any(|s| s.contains("DAMP")), "{holder} {text:?}");
        assert_eq!(b.enemy[1].mon.moves[0].1, dex.move_("EXPLOSION").unwrap().pp - 1);
    }
    let mut b = session();
    let action = grouped_action(&mut b, &dex, Side::Player, 0, "TEETER_DANCE", 0);
    b.enemy[0].mon.ability = Some("OWN_TEMPO".into());
    b.safeguard[side_index(Side::Enemy)] = 4;
    b.player[1].sub_hp = 20;
    let (order, text) = drive_group(&mut b, &dex, &chart, &action);
    assert!(order.is_empty());
    for word in ["OWN TEMPO", "But it failed!", "SAFEGUARD"] {
        assert!(text.iter().any(|s| s.contains(word)), "{text:?}");
    }
    assert!((0..4).map(battler_at).all(|(s,i)| b.battler(s,i).confusion == 0));

    for name in ["DOUBLE_KICK", "TRIPLE_KICK", "TWINEEDLE", "FURY_ATTACK"] {
        let mut b = session();
        let action = grouped_action(&mut b, &dex, Side::Player, 0, name, 0);
        b.enemy[0].mon.hp = 2;
        b.enemy[0].endured = true;
        let (order, text) = drive_group(&mut b, &dex, &chart, &action);
        assert_eq!(order, [1], "{name} {text:?}");
        assert_eq!(b.enemy[0].mon.hp, 1);
        assert!(text.contains(&"Hit 1 time(s)!".to_string()), "{text:?}");
    }
}

#[test]
fn live_party_and_field_moves_use_active_abilities_party_slots_and_field_pressure() {
    let dex = dex();
    let chart = chart();
    for (name, aroma) in [("AROMATHERAPY", true), ("HEAL_BELL", false)] {
        let mut b = session();
        let action = grouped_action(&mut b, &dex, Side::Player, 1, name, 1);
        for slot in [0, 1] {
            b.player[slot].mon.ability = Some("SOUNDPROOF".into());
            b.player[slot].status = StatusCondition::Poison;
            b.player_party[slot].status = Some(StatusCondition::Poison);
        }
        for (species, soundproof) in [("WHISMUR", true), ("PIKACHU", false)] {
            let mut mon = strong(species, &["GROWL"], 5);
            mon.status = Some(StatusCondition::Burn);
            mon.ability = soundproof.then(|| "SOUNDPROOF".into());
            b.player_party.push(mon);
        }
        let (_, text) = drive_group(&mut b, &dex, &chart, &action);
        assert_eq!(text.iter().filter(|s| s.contains("SOUNDPROOF")).count(), if aroma { 0 } else { 2 }, "{name} {text:?}");
        assert_eq!(b.player[0].status, if aroma { StatusCondition::None } else { StatusCondition::Poison });
        assert_eq!(b.player[1].status, b.player[0].status);
        assert_eq!(b.player_party[2].status, Some(if aroma { StatusCondition::None } else { StatusCondition::Burn }));
        assert_eq!(b.player_party[3].status, Some(StatusCondition::None));
    }
    let mut b = session();
    let mut action = grouped_action(&mut b, &dex, Side::Enemy, 1, "PERISH_SONG", 1);
    action.target_side = action.side;
    b.enemy[0].mon.ability = Some("PRESSURE".into());
    b.player[0].mon.ability = Some("PRESSURE".into());
    b.player[1].mon.ability = Some("SOUNDPROOF".into());
    let (_, text) = drive_group(&mut b, &dex, &chart, &action);
    assert!(text.iter().any(|s| s.contains("SOUNDPROOF")), "{text:?}");
    assert_eq!([b.player[0].perish,b.enemy[0].perish,b.player[1].perish,b.enemy[1].perish], [4,4,0,4]);
    assert_eq!(b.enemy[1].mon.moves[0].1, dex.move_("PERISH_SONG").unwrap().pp - 3);

    let action = grouped_action(&mut b, &dex, Side::Player, 1, "HAZE", 1);
    for (s, i) in (0..4).map(battler_at) { b.battler_mut(s, i).stages.attack = 3; }
    drive_group(&mut b, &dex, &chart, &action);
    assert!((0..4).map(battler_at).all(|(s,i)| b.battler(s,i).stages.attack == 0));
    let action = grouped_action(&mut b, &dex, Side::Player, 1, "HELPING_HAND", 1);
    let (_, text) = drive_group(&mut b, &dex, &chart, &action);
    assert!(b.player[0].helping_hand && text.iter().any(|s| s.contains("help")), "{text:?}");
    let action = grouped_action(&mut b, &dex, Side::Player, 0, "HELPING_HAND", 1);
    let (_, text) = drive_group(&mut b, &dex, &chart, &action);
    assert!(!b.player[1].helping_hand && text.iter().any(|s| s.contains("failed")), "{text:?}");
}

#[test]
fn immediate_and_live_group_damage_agree_on_hp_pp_and_game_rng() {
    let dex = dex();
    let chart = chart();
    for name in ["SURF", "ICY_WIND", "MUDDY_WATER", "MAGNITUDE", "EARTHQUAKE", "ERUPTION"] {
        let play = |live| {
            let mut b = session();
            let action = grouped_action(&mut b, &dex, Side::Player, 1, name, 1);
            if name == "SURF" {
                b.enemy[1].mon.ability = Some("WATER_ABSORB".into());
                b.enemy[1].mon.hp = 80;
            }
            if name == "ERUPTION" { b.player[1].mon.hp = 25; }
            b.live_action_callbacks = live;
            if live { drive_group(&mut b, &dex, &chart, &action); }
            else { b.execute_action(&dex, &chart, &action); }
            (hp_banks(&b), b.player[1].mon.moves[0].1, b.rng.state(), b.rng.calls())
        };
        assert_eq!(play(false), play(true), "{name}");
    }
}

#[test]
fn live_spread_reflection_retargets_the_second_pass_and_bills_only_the_original_user() {
    let dex = dex();
    let chart = chart();
    let mut b = session();
    let action = grouped_action(&mut b, &dex, Side::Player, 0, "TAIL_WHIP", 1);
    b.enemy[1].magic_coat = true;
    b.followme[side_index(Side::Player)] = Some(1);
    b.enemy[0].mon.hp = 0;
    b.native_absent[1] = true;
    let (_, text) = drive_group(&mut b, &dex, &chart, &action);
    assert!(text.iter().any(|s| s.contains("MAGIC COAT")), "{text:?}");
    assert_eq!([b.player[0].stages.defense, b.player[1].stages.defense], [-1, -1]);
    assert_eq!(b.enemy[1].stages.defense, 0);
    assert!(!b.enemy[1].magic_coat);
    assert_eq!(b.player[0].mon.moves[0].1, dex.move_("TAIL_WHIP").unwrap().pp - 1);
}

/// Status-move type immunity: THUNDER_WAVE can't paralyze a GROUND
/// foe (CanParalyzeType), and the powder rule keeps Grass immune.
#[test]
fn status_moves_honor_type_immunity() {
    let d = dex();
    let c = chart();
    // GROUND foe: THUNDER_WAVE fizzles.
    let mut b = session();
    b.enemy[0].mon.type_ids = vec![d.type_id("TYPE_GROUND").unwrap()];
    b.player[0].mon.moves = vec![("THUNDER_WAVE".to_string(), 15)];
    b.choose_action(&d, &c, 0, "THUNDER_WAVE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    let db = b;
    assert!(db
        .messages
        .iter()
        .any(|m| m.contains("It doesn't affect")));
    // INSOMNIA foe: sleep powders fail against sleep immunity, whereas Gen 3
    // GRASS types without INSOMNIA can fall asleep to powders.
    let mut b2 = session();
    b2.enemy[0].mon.ability = Some("INSOMNIA".into());
    b2.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
    b2.player[0].mon.moves = vec![("SLEEP_POWDER".to_string(), 15)];
    b2.player[1].mon.moves = vec![("TACKLE".to_string(), 35)];
    b2.choose_action(&d, &c, 0, "SLEEP_POWDER", 0);
    b2.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(
        !matches!(b2.enemy[0].status, StatusCondition::Sleep(_)),
        "INSOMNIA shrugs off sleep powder"
    );
}

/// Manual replacement (PKMN): the bench member enters at the slot's
/// turn-order position, and finish writes the active state back to
/// the right party index.
#[test]
fn manual_switch_consumes_turn_and_writes_back() {
    let d = dex();
    let c = chart();
    let mut b = session();
    // A damaged third mon waits on the bench (party index 2).
    let mut reserve = strong("PIKACHU", &["THUNDER_SHOCK"], 50);
    reserve.hp = 80;
    b.player_party.push(reserve);
    // The lead is nearly out (the *live* battler — the party row is what
    // the switch copies back into, M545) and steps aside.
    b.player[0].mon.hp = 1;
    b.choose_switch(&d, &c, 0, 2); // slot 0's turn consumed
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    // Both enemies faster than nothing — the switch is slot 0's turn:
    // PIKACHU is in, CHARMANDER preserved at 1 HP on the party.
    assert_eq!(b.player[0].mon.species, "PIKACHU");
    assert_eq!(b.slot_party_index[0], 2);
    // Original STRINGID_RETURNMON / STRINGID_SWITCHINMON text.
    assert!(b.messages.iter().any(|m| m == "CHARMANDER, that's enough!\nCome back!"));
    assert!(b.messages.iter().any(|m| m == "Go! PIKACHU!"));
    assert_eq!(
        b.player_party[0].hp, 1,
        "the outgoing lead's party row took the live HP (M545's sync)"
    );
    // M435: the move list's PP/type cache followed the switch (the
    // refresh resolve_turn runs), so FIGHT shows PIKACHU's own move.
    let shock = d.move_("THUNDER_SHOCK").unwrap();
    assert_eq!(
        b.move_info[0],
        vec![(shock.pp, shock.move_type.clone())],
        "the slot's move info refreshed to the replacement"
    );
}

#[test]
fn pp_window_refreshes_both_live_slots_with_bonuses() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("TACKLE".into(), 45)];
    b.player[0].mon.pp_ups[0] = 3;
    b.player[1].mon.moves = vec![("RECOVER".into(), 21)];
    b.player[1].mon.pp_ups[0] = 1;
    b.refresh_move_info(&d);
    assert_eq!(b.move_info[0][0].0, 56);
    assert_eq!(b.move_info[1][0].0, 24);
    // The switch path refreshes the live replacement's own bonus slots.
    let mut reserve = Mon::new(&d, "PIKACHU", 50, &["THUNDER_SHOCK"]);
    reserve.pp_ups[0] = 2;
    b.player_party.push(reserve);
    b.choose_switch(&d, &c, 0, 2);
    b.choose_action(&d, &c, 1, "RECOVER", 1);
    assert_eq!(b.player[0].mon.species, "PIKACHU");
    assert_eq!(b.move_info[0][0].0, 42);
}

#[test]
fn critical_hits_double_damage() {
    let d = dex();
    let c = chart();
    // SLASH's high-crit effect + searched seed → crit fires. Slot 1
    // aims at the OTHER foe so the HP deltas stay attributable, and
    // the crit must sit right after the SLASH message.
    for seed in 0..200u32 {
        let player = vec![
            strong("CHARMANDER", &["SLASH"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                strong("MEOWTH", &["TACKLE"], 0),
                strong("RATTATA", &["TACKLE"], 0),
            ],
            seed,
        );
    let c = chart();
    settle_intro(&mut b, &d, &c);
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "SLASH", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let msgs = b.messages.clone();
        let slash_pos = msgs.iter().position(|m| m.contains("used SLASH"));
        let crit_after = slash_pos
            .and_then(|i| msgs.get(i + 1))
            .map(|m| m == "A critical hit!")
            .unwrap_or(false);
        if crit_after {
            let dealt = before - b.enemy[0].mon.hp;
            let mv = d.move_("SLASH").unwrap();
            let (base, _) = calc_damage_ctx(
                &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
                &b.enemy[0].mon, &b.enemy[0].stages, mv,
            );
            assert_within_spread(dealt as u32, base as u32 * 2, "crit doubles the roll");
            return;
        }
    }
    panic!("no crit found in 200 seeds — crit roll broken?");
}
