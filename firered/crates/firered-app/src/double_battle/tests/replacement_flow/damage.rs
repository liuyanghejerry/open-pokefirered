//! Damage regression tests.

use super::*;

#[test]
fn rollout_power_grows_before_damage_division_through_hit_five() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for curled in [false, true] {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "ROLLOUT", 50));
        b.player[0].mon.ability = None;
        b.player[0].mon.attack = 100;
        b.player[0].defense_curl = curled;
        b.player[0].stages.accuracy = 6;
        b.enemy[0].mon.ability = None;
        b.enemy[0].mon.defense = 100;
        b.enemy[0].mon.hp = 20000; b.enemy[0].mon.max_hp = 20000;
        let mut a = assist_action(Side::Player); a.move_name = "ROLLOUT".into();
        for hit in 0..5 {
            b.rng = EncounterRng::new(23); b.messages.clear();
            let before = b.enemy[0].mon.hp;
            b.execute_action(&d, &c, &a);
            assert!(!b.messages.iter().any(|m| m.contains("critical")));
            // Level 40, equal Attack/Defense, neutral Rock, no STAB:
            // floor(18 * power / 50) + 2, then 85..100% variance.
            let power = 30u32 << (hit + u32::from(curled));
            let base = 18 * power / 50 + 2;
            let damage = (before - b.enemy[0].mon.hp) as u32;
            assert!((base * 85 / 100..=base).contains(&damage),
                "hit {hit}, curl {curled}, power {power}: damage {damage}, base {base}");
        }
    }
}

#[test]
fn rollout_gates_double_protect_and_type_immunity_clear_the_sequence() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "ROLLOUT", 50));
    b.player[0].rollout_count = 2; b.enemy[0].protected = true;
    let mut a = assist_action(Side::Player); a.move_name = "ROLLOUT".into();
    b.execute_action(&d, &c, &a);
    assert_eq!(b.player[0].rollout_count, 0);
    assert_eq!(b.player[0].mon.moves[0].1, 40);
    b.enemy[0].protected = false; b.player[0].rollout_count = 3;
    // Rock has no natural type immunity. A controlled Ground-typed
    // Rollout exercises the shared typecalc failure path directly.
    let mut mv = d.move_("ROLLOUT").unwrap().clone();
    mv.type_id = d.type_id("TYPE_GROUND").unwrap(); mv.move_type = "TYPE_GROUND".into();
    b.enemy[0].mon.type_ids = vec![d.type_id("TYPE_FLYING").unwrap()];
    assert!(!b.strike(&d, &c, &a, Side::Enemy, 0, &mv, false));
    assert_eq!(b.player[0].rollout_count, 0);
}

#[test]
fn fixed_damage_double_exact_amounts_ignore_damage_modifiers() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for (name, amount) in [("SONIC_BOOM", 20), ("DRAGON_RAGE", 40),
        ("SEISMIC_TOSS", 40), ("NIGHT_SHADE", 40)] {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", name, 50));
        b.player[0].stages.accuracy = 6; b.player[0].focus_energy = true;
        b.player[0].helping_hand = true;
        b.enemy[0] = DoubleBattler::new(mon(&d, "ABRA", "SPLASH", 60));
        b.enemy[0].mon.ability = None;
        b.reflect[1] = 5; b.light_screen[1] = 5;
        let mut a = assist_action(Side::Player); a.move_name = name.into();
        b.execute_action(&d, &c, &a);
        assert_eq!(b.enemy[0].mon.hp, 500 - amount, "{name}");
        assert!(!b.messages.iter().any(|m| m.contains("critical")));
    }
}

#[test]
fn double_fixed_family_type_checks_follow_accuracy_and_preserve_rng() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        for (name, accuracy) in [("SONIC_BOOM", 29), ("SUPER_FANG", 29),
            ("SEISMIC_TOSS", 33), ("NIGHT_SHADE", 33), ("DRAGON_RAGE", 33)] {
            for immune in [false, true] {
                if immune && name == "DRAGON_RAGE" { continue; }
                let mut missed = false; let mut landed = false;
                for seed in 0..8 {
                    let mut b = fixture();
                    *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", name, 50));
                    let actor = b.battler_mut(side, 0);
                    actor.mon.ability = None; actor.stages.accuracy = -6;
                    let target = b.battler_mut(side.other(), 0);
                    let ty = if immune { if name == "NIGHT_SHADE" { "TYPE_NORMAL" } else { "TYPE_GHOST" } }
                        else if name == "SEISMIC_TOSS" { "TYPE_POISON" } else { "TYPE_WATER" };
                    target.mon.type_ids = vec![d.type_id(ty).unwrap()];
                    target.mon.ability = (!immune).then(|| "WONDER_GUARD".into());
                    b.rng = EncounterRng::new(seed);
                    let mut expected = b.rng.clone(); let hits = expected.next(100) < accuracy;
                    let mut action = assist_action(side); action.move_name = name.into();
                    b.messages.clear(); b.execute_action(&d, &c, &action);
                    assert_eq!(b.battler(side.other(), 0).mon.hp, 500);
                    assert_eq!(b.battler(side, 0).persistent_moves()[0].1, 39);
                    assert_eq!(b.messages.iter().any(|m| m.contains("attack missed")), !hits,
                        "{side:?} {name} immune {immune} seed {seed}: {:?}", b.messages);
                    assert_eq!(b.messages.iter().any(|m| m.contains("doesn't affect")), hits && immune);
                    assert_eq!(b.messages.iter().any(|m| m.contains("damage with WONDER GUARD")), hits && !immune);
                    assert_eq!(b.rng.next(65536), expected.next(65536));
                    missed |= !hits; landed |= hits;
                }
                assert!(missed && landed);
            }
        }
    }
}

#[test]
fn double_multi_hit_series_uses_each_strikes_damage_last_record_and_rom_count_rng() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut observed_counts = [false; 6];
    for side in [Side::Player, Side::Enemy] {
        for name in ["DOUBLE_KICK", "DOUBLE_SLAP", "TWINEEDLE", "TRIPLE_KICK"] {
            for seed_case in 0..16u32 {
                let seed = seed_case.wrapping_mul(0x9e3779b9);
                let mut b = fixture(); b.badges = Default::default();
                *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", name, 50));
                let actor = b.battler_mut(side, 0);
                actor.mon.ability = None; actor.stages.accuracy = 6;
                actor.mon.hp = 20000; actor.mon.max_hp = 20000;
                let target = b.battler_mut(side.other(), 0);
                target.mon.ability = Some("BATTLE_ARMOR".into());
                target.mon.hp = 20000; target.mon.max_hp = 20000;
                b.rng = EncounterRng::new(seed);
                let mut expected = b.rng.clone(); expected.next(100);
                let count = if name == "DOUBLE_SLAP" {
                    let first = expected.next(4);
                    if first < 2 { first + 2 } else { expected.next(4) + 2 }
                } else if name == "TRIPLE_KICK" { 3 } else { 2 };
                observed_counts[count as usize] = true;
                let mut total = 0; let mut last = 0;
                for hit in 0..count {
                    let mut mv = d.move_(name).unwrap().clone();
                    if name == "TRIPLE_KICK" {
                        if hit > 0 { expected.next(100); }
                        mv.power = (10 * (hit + 1)) as u8;
                    }
                    let actor = b.battler(side, 0); let target = b.battler(side.other(), 0);
                    let base = calc_damage_ctx(&d, &c, &actor.mon, &actor.stages,
                        StatusCondition::None, &target.mon, &target.stages, &mv).0;
                    last = firered_data::damage_spread(base as u32, expected.next(16) as u8).max(1) as u16;
                    total += last;
                }
                let poison = expected.next(100) <= 20 && name == "TWINEEDLE";
                let mut action = assist_action(side); action.move_name = name.into();
                b.messages.clear(); b.execute_action(&d, &c, &action);
                let target = b.battler(side.other(), 0);
                assert_eq!(target.mon.hp, 20000 - total, "{side:?} {name} seed {seed}");
                assert_eq!(target.took_phys, last);
                assert_eq!(target.physical_source, Some((side, 0)));
                assert_eq!(matches!(target.status, StatusCondition::Poison), poison);
                assert_eq!(b.battler(side, 0).persistent_moves()[0].1, 39);
                assert!(b.messages.iter().any(|m| m == &format!("Hit {count} time(s)!")));
                assert_eq!(b.rng.next(65536), expected.next(65536));
            }
        }
    }
    assert!(observed_counts[2..=5].iter().all(|seen| *seen), "{observed_counts:?}");
}

#[test]
fn double_multi_hit_breaks_substitute_then_records_only_last_body_hit_for_counter() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        let mut b = fixture(); b.badges = Default::default();
        *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", "DOUBLE_KICK", 50));
        b.battler_mut(side, 0).mon.ability = None;
        b.battler_mut(side, 0).stages.accuracy = 6;
        *b.battler_mut(side.other(), 0) = DoubleBattler::new(mon(&d, "RATTATA", "COUNTER", 60));
        let target = b.battler_mut(side.other(), 0);
        target.mon.ability = Some("BATTLE_ARMOR".into()); target.sub_hp = 1;
        let mut action = assist_action(side); action.move_name = "DOUBLE_KICK".into();
        b.execute_action(&d, &c, &action);
        let target = b.battler(side.other(), 0);
        assert_eq!(target.sub_hp, 0);
        let dealt = 500 - target.mon.hp; assert!(dealt > 0);
        assert_eq!(target.took_phys, dealt);
        let mut counter = assist_action(side.other()); counter.move_name = "COUNTER".into();
        b.battler_mut(side.other(), 0).stages.accuracy = 6;
        b.execute_action(&d, &c, &counter);
        assert_eq!(b.battler(side, 0).mon.hp, 500 - dealt * 2);
    }
}

#[test]
fn special_damage_double_super_fang_and_endeavor_use_current_body_hp() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for (name, actor_hp, target_hp, remaining) in [
        ("SUPER_FANG", 500, 101, 51), ("SUPER_FANG", 500, 1, 0),
        ("ENDEAVOR", 20, 101, 20), ("ENDEAVOR", 101, 101, 101),
        ("ENDEAVOR", 102, 101, 101)] {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", name, 50));
        b.player[0].mon.hp = actor_hp; b.player[0].stages.accuracy = 6;
        b.player[0].helping_hand = true; b.reflect[1] = 5;
        b.enemy[0].mon.hp = target_hp;
        let mut a = assist_action(Side::Player); a.move_name = name.into();
        b.execute_action(&d, &c, &a);
        assert_eq!(b.enemy[0].mon.hp, remaining, "{name}, {actor_hp}, {target_hp}");
        assert_eq!(b.player[0].persistent_moves()[0].1, 39);
        if name == "ENDEAVOR" && actor_hp >= target_hp {
            assert!(b.messages.iter().any(|m| m == "But it failed!"));
        }
    }
    let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "ENDEAVOR", 50));
    b.player[0].mon.hp = 20; b.enemy[0].sub_hp = 10;
    let mut a = assist_action(Side::Player); a.move_name = "ENDEAVOR".into();
    b.execute_action(&d, &c, &a);
    assert_eq!(b.enemy[0].mon.hp, 500); assert_eq!(b.enemy[0].sub_hp, 0);
}

#[test]
fn double_endeavor_accuracy_precedes_type_and_wonder_guard_checks() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        for kind in 0..7 {
            let mut missed = false; let mut landed = false;
            for seed in 0..16 {
                let mut b = fixture();
                *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", "ENDEAVOR", 50));
                let actor = b.battler_mut(side, 0);
                actor.mon.hp = 20; actor.mon.ability = None;
                actor.stages.accuracy = -6; actor.focus_energy = true; actor.helping_hand = true;
                let target = b.battler_mut(side.other(), 0);
                target.mon.hp = 101;
                target.mon.type_ids = vec![d.type_id(match kind {
                    0 | 4 | 5 => "TYPE_GHOST", 3 => "TYPE_ROCK", _ => "TYPE_NORMAL",
                }).unwrap()];
                target.mon.ability = match kind {
                    1 | 3 | 4 => Some("WONDER_GUARD".into()),
                    6 => Some("PRESSURE".into()), _ => None,
                };
                target.foresight = kind == 4 || kind == 5;
                b.reflect[side_index(side.other())] = 5;
                b.rng = EncounterRng::new(seed);
                let mut expected = b.rng.clone(); let hits = expected.next(100) < 33;
                let blocked = matches!(kind, 0 | 1 | 3 | 4);
                let mut action = assist_action(side); action.move_name = "ENDEAVOR".into();
                b.messages.clear(); b.execute_action(&d, &c, &action);
                assert_eq!(b.battler(side.other(), 0).mon.hp,
                    if hits && !blocked { 20 } else { 101 }, "{side:?} kind {kind} seed {seed}");
                assert_eq!(b.battler(side, 0).persistent_moves()[0].1, if kind == 6 { 38 } else { 39 });
                assert_eq!(b.messages.iter().any(|m| m.contains("attack missed")), !hits);
                assert_eq!(b.messages.iter().any(|m| m.contains("doesn't affect")), hits && kind == 0);
                assert_eq!(b.messages.iter().any(|m| m.contains("damage with WONDER GUARD")),
                    hits && matches!(kind, 1 | 3 | 4));
                assert!(!b.messages.iter().any(|m| m.contains("effective") || m.contains("critical")));
                assert_eq!(b.rng.next(65536), expected.next(65536));
                missed |= !hits; landed |= hits;
            }
            assert!(missed && landed);
        }
    }
}

#[test]
fn double_endeavor_hp_failure_precedes_protect_accuracy_and_type_checks() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        for hp in [101, 102] {
            for pressure in [false, true] {
                let mut b = fixture();
                *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", "ENDEAVOR", 50));
                b.battler_mut(side, 0).mon.hp = hp;
                b.battler_mut(side, 0).mon.ability = None;
                let target = b.battler_mut(side.other(), 0);
                target.mon.hp = 101; target.protected = true;
                target.mon.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()];
                target.mon.ability = Some(if pressure { "PRESSURE" } else { "WONDER_GUARD" }.into());
                let mut expected = b.rng.clone();
                let mut action = assist_action(side); action.move_name = "ENDEAVOR".into();
                b.messages.clear(); b.execute_action(&d, &c, &action);
                assert_eq!(b.battler(side.other(), 0).mon.hp, 101);
                assert_eq!(b.battler(side, 0).persistent_moves()[0].1, if pressure { 38 } else { 39 });
                assert!(b.messages.iter().any(|m| m == "But it failed!"));
                assert!(!b.messages.iter().any(|m| m.contains("protected itself")
                    || m.contains("doesn't affect") || m.contains("WONDER GUARD") || m.contains("missed")));
                assert_eq!(b.rng.next(65536), expected.next(65536));
            }
        }
    }
}

#[test]
fn special_damage_double_psywave_matches_rejection_rng_and_integer_formula() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut observed_rejection = false;
    for seed in 0..32 {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "PSYWAVE", 50));
        b.player[0].mon.level = 7; b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0));
        b.player[0].focus_energy = true; b.player[0].helping_hand = true;
        b.light_screen[1] = 5;
        b.enemy[0].mon.ability = None;
        b.rng = EncounterRng::new(seed);
        let mut expected = b.rng.clone();
        let bucket = loop {
            let n = expected.next(16);
            if n <= 10 { break n; }
            observed_rejection = true;
        };
        let amount = (7 * (50 + bucket * 10) / 100).max(1) as u16;
        let mut a = assist_action(Side::Player); a.move_name = "PSYWAVE".into();
        b.execute_action(&d, &c, &a);
        assert_eq!(b.enemy[0].mon.hp, 500 - amount, "seed {seed}");
        assert_eq!(b.rng.next(65536), expected.next(65536), "no variance/crit draws, seed {seed}");
    }
    assert!(observed_rejection);
}

#[test]
fn special_exception_psywave_immunity_still_consumes_power_rng() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for species in ["UMBREON", "SHEDINJA"] {
        for seed in 0..16 {
            let mut b = fixture();
            b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "PSYWAVE", 50));
            b.enemy[0] = DoubleBattler::new(mon(&d, species, "SPLASH", 60));
            b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0));
            b.rng = EncounterRng::new(seed);
            let mut expected = b.rng.clone();
            while expected.next(16) > 10 {}
            let mut a = assist_action(Side::Player); a.move_name = "PSYWAVE".into();
            b.execute_action(&d, &c, &a);
            assert_eq!(b.enemy[0].mon.hp, 500);
            assert_eq!(b.rng.next(65536), expected.next(65536), "{species} seed {seed}");
            assert_eq!(b.messages.iter().any(|m| m.contains("WONDER GUARD")), species == "SHEDINJA");
        }
    }
}

#[test]
fn special_exception_psywave_accuracy_precedes_immune_power_sampling() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let accuracy = d.move_("PSYWAVE").unwrap().accuracy as u32;
    let mut missed = false; let mut hit = false;
    for seed in 0..64 {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "PSYWAVE", 50));
        b.enemy[0] = DoubleBattler::new(mon(&d, "UMBREON", "SPLASH", 60));
        b.rng = EncounterRng::new(seed);
        let mut expected = b.rng.clone();
        let lands = move_hits(accuracy, expected.next(100));
        if lands { while expected.next(16) > 10 {} hit = true; }
        else { missed = true; }
        let mut a = assist_action(Side::Player); a.move_name = "PSYWAVE".into();
        b.execute_action(&d, &c, &a);
        assert_eq!(b.enemy[0].mon.hp, 500);
        assert_eq!(b.rng.next(65536), expected.next(65536), "seed {seed}");
        assert_eq!(b.messages.iter().any(|m| m.contains("attack missed")), !lands);
    }
    assert!(missed && hit);
}

#[test]
fn special_exception_super_fang_one_hp_bypasses_damage_adjustment() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut final_rng = None;
    for band in [false, true] {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "SUPER_FANG", 50));
        b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0));
        b.enemy[0].mon.hp = 1; b.enemy[0].endured = true;
        b.enemy[0].mon.ability = None;
        b.enemy[0].mon.held_item = band.then(|| "FOCUS_BAND".into());
        b.rng = EncounterRng::new(23);
        let mut a = assist_action(Side::Player); a.move_name = "SUPER_FANG".into();
        b.execute_action(&d, &c, &a);
        assert_eq!(b.enemy[0].mon.hp, 0);
        assert!(!b.messages.iter().any(|m| m.contains("endured") || m.contains("BAND saved")));
        let next = b.rng.next(65536);
        if let Some(expected) = final_rng { assert_eq!(next, expected); }
        final_rng = Some(next);
    }
    let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "DRAGON_RAGE", 50));
    b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0)); b.enemy[0].mon.hp = 20; b.enemy[0].endured = true;
    let mut a = assist_action(Side::Player); a.move_name = "DRAGON_RAGE".into();
    b.execute_action(&d, &c, &a);
    assert_eq!(b.enemy[0].mon.hp, 1, "other fixed scripts call adjustsetdamage");
}

#[test]
fn double_focus_all_four_ui_scripts_finish_in_native_id_order_before_pp_or_damage() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.admit_test_enemy_bench(Vec::new()); b.messages.clear(); b.text_speed = 2;
    for id in 0..4 {
        let (side, slot) = battler_at(id);
        let actor = b.battler_mut(side, slot);
        *actor = DoubleBattler::new(mon(&d, "SNORLAX", "FOCUS_PUNCH", (id + 1) as u16 * 100));
        actor.mon.hp = 4000; actor.mon.max_hp = 4000; actor.mon.ability = None;
    }
    for slot in 0..2 { let mut a = assist_action(Side::Player); a.slot = slot; a.move_name = "FOCUS_PUNCH".into(); b.pending[slot] = Some(a); }
    b.resolve_turn(&d, &c); b.phase = DPhase::Resolve;
    let rng = (b.rng.state(), b.rng.calls());
    let pp: Vec<_> = (0..4).map(|id| { let (s, p) = battler_at(id); b.battler(s, p).mon.moves[0].1 }).collect();
    let mut seen = Vec::new();
    for _ in 0..3000 {
        if b.focus_events.is_empty() { break; }
        b.update_ui(&d, &c, &InputState::new());
        if let Some(page) = &b.focus_page {
            let id = battler_index(page.side, page.slot);
            if seen.last() != Some(&id) { seen.push(id); }
        }
        if !b.focus_events.is_empty() {
            assert_eq!((b.rng.state(), b.rng.calls()), rng);
            for id in 0..4 { let (s, p) = battler_at(id); assert_eq!(b.battler(s, p).mon.hp, 4000); assert_eq!(b.battler(s, p).mon.moves[0].1, pp[id]); }
        }
    }
    assert_eq!(seen, vec![0, 1, 2, 3]); assert!(b.focus_events.is_empty());
    assert!(b.messages.iter().any(|text| text.contains("used FOCUS PUNCH")));
}

#[test]
fn double_revenge_matches_each_class_source_to_actual_target() {
    let d=Pokedex::load();let c=TypeChart::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for target_kind in 0..3 {for source_kind in 0..4 {for class in 0..3 {for redirect in [true,false] {
        let mut b=fixture();
        for ts in [Side::Player,Side::Enemy] {for i in 0..2 {
            let t=b.battler_mut(ts,i);*t=DoubleBattler::new(mon(&d,"SNORLAX","REVENGE",50));
            t.mon.hp=20000;t.mon.max_hp=20000;t.mon.ability=None;t.stages.accuracy=6;
        }}
        let target=if target_kind==2 {(side,slot^1)} else {(side.other(),target_kind)};
        let source=match source_kind {0=>Some((side.other(),0)),1=>Some((side.other(),1)),2=>Some((side,slot^1)),_=>None};
        let mut a=assist_action(side);a.slot=slot;a.move_name="REVENGE".into();a.target_side=target.0;a.target=target.1;
        b.rng=EncounterRng::new(23);let mut control=fixture();
        for ts in [Side::Player,Side::Enemy] {for i in 0..2 {
            *control.battler_mut(ts,i)=DoubleBattler::new(b.battler(ts,i).mon.clone());
            control.battler_mut(ts,i).stages.accuracy=6;
        }}
        control.rng=EncounterRng::new(23);
        if redirect {b.followme[side_index(side.other())]=Some(1);control.followme[side_index(side.other())]=Some(1);}
        let target=if redirect && target.0!=side {(side.other(),1)} else {target};
        let actor=b.battler_mut(side,slot);
        actor.took_phys=if class!=1 {7} else {0};actor.physical_source=source;
        actor.took_spec=if class!=0 {9} else {0};actor.special_source=if class==2 {Some((side.other(),1))} else {source};
        let doubled=(class!=1 && source==Some(target)) || (class!=0 && (if class==2 {Some((side.other(),1))} else {source})==Some(target));
        b.execute_action(&d,&c,&a);control.execute_action(&d,&c,&a);
        let base=20000-u32::from(control.battler(target.0,target.1).mon.hp);
        let damage=20000-u32::from(b.battler(target.0,target.1).mon.hp);
        assert!(base>0);
        if doubled {assert!(damage>=base*2-4 && damage<=base*2+4,"{side:?}/{slot}/{target_kind}/{source_kind}/{class}: {base}/{damage}");}
        else {assert_eq!(damage,base);}
        assert_eq!(b.rng.calls(),control.rng.calls());assert_eq!(b.rng.state(),control.rng.state());
    }}}}}}
}

#[test]
fn counter_source_follow_me_controls_target_and_pressure_pp() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "COUNTER", 50));
    b.player[0].took_phys = 30; b.player[0].physical_source = Some((Side::Enemy, 1));
    b.enemy[0].mon.ability = Some("PRESSURE".into()); b.followme[1] = Some(0);
    let mut a = assist_action(Side::Player); a.move_name = "COUNTER".into(); a.target = 1;
    b.execute_action(&d, &c, &a);
    assert_eq!(b.enemy[0].mon.hp, 440); assert_eq!(b.enemy[1].mon.hp, 500);
    assert_eq!(b.player[0].persistent_moves()[0].1, 38);
}

#[test]
fn counter_source_ally_or_fainted_attacker_fails_without_pressure_cost() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for source in [(Side::Player, 1), (Side::Enemy, 1)] {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "COUNTER", 50));
        b.player[0].took_phys = 30; b.player[0].physical_source = Some(source);
        if source.0 == Side::Enemy { b.enemy[1].mon.hp = 0; }
        b.enemy[0].mon.ability = Some("PRESSURE".into());
        let mut a = assist_action(Side::Player); a.move_name = "COUNTER".into();
        b.execute_action(&d, &c, &a);
        assert_eq!(b.enemy[0].mon.hp, 500);
        assert_eq!(b.player[0].persistent_moves()[0].1, 39);
        assert!(b.messages.iter().any(|m| m == "But it failed!"));
    }
}

#[test]
fn fixed_damage_double_counter_uses_immunity_substitutes_and_rom_protect_flags() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for (name, special, immune_species) in [("COUNTER", false, "GASTLY"),
        ("MIRROR_COAT", true, "UMBREON")] {
        for gate in 0..4 {
            let mut b = fixture();
            b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", name, 50));
            if special {
                b.player[0].took_spec = 30; b.player[0].special_source = Some((Side::Enemy, 0));
            } else {
                b.player[0].took_phys = 30; b.player[0].physical_source = Some((Side::Enemy, 0));
            }
            b.enemy[0] = DoubleBattler::new(mon(&d,
                if gate == 0 { immune_species } else { "MEOWTH" }, "SPLASH", 60));
            b.enemy[0].mon.ability = if gate == 3 { Some("WONDER_GUARD".into()) } else { None };
            b.enemy[0].protected = gate == 1;
            b.enemy[0].sub_hp = if gate == 2 { 1 } else { 0 };
            let mut a = assist_action(Side::Player); a.move_name = name.into();
            b.execute_action(&d, &c, &a);
            // Counter is super effective on Normal; Mirror Coat is neutral.
            // These two moves lack FLAG_PROTECT_AFFECTED in the ROM.
            let blocked = gate == 0 || gate == 2 || (gate == 3 && special);
            assert_eq!(b.enemy[0].mon.hp, if blocked { 500 } else { 440 }, "{name} gate {gate}");
            if gate == 2 { assert_eq!(b.enemy[0].sub_hp, 0); }
            assert_eq!(b.player[0].persistent_moves()[0].1, 39);
        }
    }
}
