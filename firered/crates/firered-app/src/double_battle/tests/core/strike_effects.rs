use super::*;

fn board(d: &Pokedex, c: &TypeChart) -> DoubleBattle {
    let mon = || battler(d, "RATTATA", 50, &["SPLASH"], 60);
    let mut b = doubles_with(
        d,
        c,
        vec![mon(), mon(), mon()],
        vec![mon(), mon(), mon()],
        17,
    );
    for actor in b.player.iter_mut().chain(&mut b.enemy) {
        actor.mon.ability = Some("BATTLE_ARMOR".into());
        actor.mon.held_item = None;
        actor.mon.type_ids.clear();
        actor.mon.hp = 2000;
        actor.mon.max_hp = 2000;
        actor.mon.attack = 100;
        actor.mon.sp_atk = 100;
        actor.mon.defense = 100;
        actor.mon.sp_def = 100;
    }
    b
}

fn action(actor: usize, target: usize, name: &str) -> Action {
    let (side, slot) = battler_at(actor);
    let (target_side, target) = battler_at(target);
    Action {
        side,
        slot,
        move_name: name.into(),
        target_side,
        target,
        is_switch: false,
        is_item: false,
        item: None,
    }
}

fn hit(
    b: &mut DoubleBattle,
    d: &Pokedex,
    c: &TypeChart,
    actor: usize,
    target: usize,
    name: &str,
) -> u16 {
    let a = action(actor, target, name);
    let (side, slot) = battler_at(target);
    let before = b.battler(side, slot).mon.hp;
    b.rng = EncounterRng::new(7);
    b.strike(d, c, &a, side, slot, d.move_(name).unwrap(), false);
    before - b.battler(side, slot).mon.hp
}

#[test]
fn dynamic_power_reads_the_actual_user_target_and_dex() {
    let mut d = dex();
    let c = chart();
    let mut b = board(&d, &c);
    let mut draw = EncounterRng::new(7);
    draw.next(100);
    let roll = draw.next(16) as u8;
    let expected =
        |power: u32| firered_data::damage_spread((22 * power / 50).max(1) + 2, roll) as u16;
    let mut entry = firered_data::DexEntries::load()
        .get("RATTATA")
        .unwrap()
        .clone();
    entry.weight = 251;
    d.set_preview_dex_entries(vec![("RATTATA".into(), entry)])
        .unwrap();
    b.enemy[0].mon.species = "SNORLAX".into();
    b.player[1].mon.friendship = 255;
    b.enemy[1].mon.friendship = 0;
    assert_eq!(hit(&mut b, &d, &c, 2, 1, "RETURN"), expected(102));
    assert_eq!(hit(&mut b, &d, &c, 2, 1, "FRUSTRATION"), expected(1));
    assert_eq!(hit(&mut b, &d, &c, 3, 2, "FRUSTRATION"), expected(102));
    assert_eq!(hit(&mut b, &d, &c, 2, 1, "LOW_KICK"), expected(120));
    assert_eq!(hit(&mut b, &d, &c, 2, 3, "LOW_KICK"), expected(60));
}

#[test]
fn brick_break_checks_accuracy_then_breaks_both_opposing_screens_before_damage() {
    let d = dex();
    let c = chart();
    let mut b = board(&d, &c);
    let plain = hit(&mut b, &d, &c, 2, 3, "BRICK_BREAK");
    b.reflect = [3, 2];
    b.light_screen = [2, 5];
    b.enemy[1].protected = true;
    assert_eq!(hit(&mut b, &d, &c, 2, 3, "BRICK_BREAK"), 0);
    assert_eq!((b.reflect, b.light_screen), ([3, 2], [2, 5]));
    b.enemy[1].protected = false;
    assert_eq!(hit(&mut b, &d, &c, 2, 3, "BRICK_BREAK"), plain);
    assert!(plain > 0);
    assert_eq!((b.reflect, b.light_screen), ([3, 0], [2, 0]));
    b.enemy[1].mon.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()];
    b.reflect[1] = 2;
    assert_eq!(hit(&mut b, &d, &c, 2, 3, "BRICK_BREAK"), 0);
    assert_eq!(b.reflect[1], 0);
}

#[test]
fn live_brick_break_shows_the_wall_after_animation_before_the_targets_hp() {
    let d = dex();
    let c = chart();
    for immune in [false, true] {
        let mut b = board(&d, &c);
        b.live_action_callbacks = true;
        b.anim_on = false;
        b.messages.clear();
        b.phase = DPhase::Resolve;
        b.reflect[1] = 3;
        b.player[0].mon.moves = vec![("BRICK_BREAK".into(), 10)];
        if immune {
            b.enemy[1].mon.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()];
        }
        b.execute_action(&d, &c, &action(0, 3, "BRICK_BREAK"));
        let mut animated = false;
        let mut printed = false;
        let mut input = InputState::new();
        for _ in 0..2000 {
            let Some(page) = b.live_strike.as_ref() else {
                break;
            };
            if page.position > 0 {
                b.remove_front_message();
                continue;
            }
            if page.phase == DoubleStrikePhase::AnimationController {
                animated = true;
            }
            if page.phase == DoubleStrikePhase::PostMessageWait
                && page.post_messages[page.post_cursor] == "The wall shattered!"
            {
                assert!(animated);
                assert_eq!((b.reflect[1], b.enemy[1].mon.hp), (0, 2000));
                printed = true;
            }
            input.begin_frame();
            input.press(GbButton::A);
            b.update_live_strike_with_chart(&d, &c, &input);
            input.release(GbButton::A);
        }
        assert!(printed && b.live_strike.is_none());
        assert_eq!(b.enemy[1].mon.hp == 2000, immune);
    }
}

#[test]
fn smelling_salt_and_facade_use_live_status_and_respect_the_substitute() {
    let d = dex();
    let c = chart();
    let mut b = board(&d, &c);
    let plain = hit(&mut b, &d, &c, 1, 2, "SMELLING_SALT");
    b.player[1].status = StatusCondition::Paralysis;
    b.player[1].sub_hp = 1;
    assert_eq!(hit(&mut b, &d, &c, 1, 2, "SMELLING_SALT"), 0);
    assert_eq!(
        (b.player[1].sub_hp, b.player[1].status),
        (0, StatusCondition::Paralysis)
    );
    let boosted = hit(&mut b, &d, &c, 1, 2, "SMELLING_SALT");
    assert!((2 * plain..=2 * plain + 1).contains(&boosted));
    assert_eq!(b.player[1].status, StatusCondition::None);
    assert_eq!(
        b.player_party[b.slot_party_index[1]].status,
        Some(StatusCondition::None)
    );
    let plain = hit(&mut b, &d, &c, 1, 2, "FACADE");
    for status in [StatusCondition::Poison, StatusCondition::Paralysis] {
        b.enemy[0].status = status;
        let boosted = hit(&mut b, &d, &c, 1, 2, "FACADE");
        assert!((2 * plain..=2 * plain + 1).contains(&boosted));
    }
    b.enemy[0].status = StatusCondition::Freeze;
    assert_eq!(hit(&mut b, &d, &c, 1, 2, "FACADE"), plain);
}

#[test]
fn plus_minus_scans_battler_records_for_the_opposite_ability_only() {
    let d = dex();
    let c = chart();
    let mut b = board(&d, &c);
    for (ability, complement) in [("PLUS", "MINUS"), ("MINUS", "PLUS")] {
        b.player[0].mon.ability = Some(ability.into());
        b.player[1].mon.ability = Some(ability.into());
        let plain = hit(&mut b, &d, &c, 0, 3, "WATER_GUN");
        let physical = hit(&mut b, &d, &c, 0, 3, "POUND");
        b.player[0].mon.sp_atk = 150;
        let expected = hit(&mut b, &d, &c, 0, 3, "WATER_GUN");
        b.player[0].mon.sp_atk = 100;
        b.player[1].mon.ability = Some(complement.into());
        assert!(expected > plain);
        assert_eq!(hit(&mut b, &d, &c, 0, 3, "WATER_GUN"), expected);
        assert_eq!(hit(&mut b, &d, &c, 0, 3, "POUND"), physical);
        b.player[1].mon.ability = None;
        b.enemy[0].mon.ability = Some(complement.into());
        assert_eq!(hit(&mut b, &d, &c, 0, 3, "WATER_GUN"), expected);
        b.enemy[0].mon.ability = None;
    }
}

#[test]
fn rage_builds_per_enemy_body_hit_and_a_miss_clears_the_user() {
    let d = dex();
    let c = chart();
    let mut b = board(&d, &c);
    hit(&mut b, &d, &c, 2, 3, "RAGE");
    assert!(b.player[1].rage);
    hit(&mut b, &d, &c, 0, 2, "POUND");
    assert_eq!(b.player[1].stages.attack, 0);
    b.player[1].sub_hp = 1;
    hit(&mut b, &d, &c, 1, 2, "POUND");
    assert_eq!(b.player[1].stages.attack, 0);
    hit(&mut b, &d, &c, 3, 2, "DOUBLE_KICK");
    assert_eq!(b.player[1].stages.attack, 2);
    b.enemy[1].protected = true;
    hit(&mut b, &d, &c, 2, 3, "RAGE");
    assert!(!b.player[1].rage);
}

#[test]
fn theft_installs_after_choice_and_knock_off_follows_the_party_slot() {
    let d = dex();
    let c = chart();
    for name in ["THIEF", "COVET"] {
        let mut b = board(&d, &c);
        b.enemy[1].mon.held_item = Some("CHOICE_BAND".into());
        b.player[1].mon.moves = vec![(name.into(), 10)];
        b.execute_action(&d, &c, &action(2, 3, name));
        assert_eq!(b.player[1].mon.held_item.as_deref(), Some("CHOICE_BAND"));
        assert_eq!(b.player[1].choiced, None);
        assert_eq!(
            b.player_party[b.slot_party_index[1]].held_item,
            b.player[1].mon.held_item
        );
        assert_eq!(b.enemy[1].mon.held_item, None);
    }
    let mut b = board(&d, &c);
    b.player[1].mon.held_item = Some("LUCKY_EGG".into());
    b.player[1].mon.ability = Some("STICKY_HOLD".into());
    hit(&mut b, &d, &c, 1, 2, "KNOCK_OFF");
    assert!(b.player[1].mon.held_item.is_some());
    b.player[1].mon.ability = None;
    b.player[1].sub_hp = 1;
    hit(&mut b, &d, &c, 1, 2, "KNOCK_OFF");
    assert!(b.player[1].mon.held_item.is_some());
    hit(&mut b, &d, &c, 1, 2, "KNOCK_OFF");
    let original = b.slot_party_index[1];
    b.store_battler(1);
    assert_eq!(b.player[1].mon.held_item, None);
    assert_eq!(
        b.player_party[original].held_item.as_deref(),
        Some("LUCKY_EGG")
    );
    for reserve in [2, original] {
        b.install_forced_replacement(
            forced_switch::Selection {
                side: Side::Player,
                slot: 1,
                reserve,
            },
            &d,
        );
    }
    assert_eq!(b.player[1].mon.held_item, None);
    b.enemy[0].mon.held_item = Some("QUICK_CLAW".into());
    hit(&mut b, &d, &c, 2, 1, "THIEF");
    assert_eq!(b.enemy[0].mon.held_item.as_deref(), Some("QUICK_CLAW"));
}

#[test]
fn missed_kick_bypasses_the_users_substitute_and_caps_on_the_selected_target() {
    let d = dex();
    let c = chart();
    for (id, target, name) in [(1, 2, "HI_JUMP_KICK"), (2, 3, "JUMP_KICK")] {
        let mut b = board(&d, &c);
        let (side, slot) = battler_at(id);
        let (ts, ti) = battler_at(target);
        b.battler_mut(side, slot).sub_hp = 80;
        b.battler_mut(ts, ti).mon.max_hp = 19;
        b.battler_mut(ts, ti).mon.hp = 19;
        b.battler_mut(ts, ti).protected = true;
        assert_eq!(hit(&mut b, &d, &c, id, target, name), 0);
        assert_eq!(
            (b.battler(side, slot).mon.hp, b.battler(side, slot).sub_hp),
            (1991, 80)
        );
        assert_eq!(b.battler(ts.other(), 1 - slot).mon.hp, 2000);
    }
}

#[test]
fn live_kick_crash_rolls_after_its_caption_and_faints_only_the_kicker() {
    let d = dex();
    let c = chart();
    for hp in [1, 2000] {
        let mut b = board(&d, &c);
        b.phase = DPhase::Resolve;
        b.live_action_callbacks = true;
        b.messages.clear();
        b.enemy[1].mon.hp = hp;
        b.enemy[1].mon.moves = vec![("JUMP_KICK".into(), 10)];
        b.player[1].protected = true;
        b.execute_action(&d, &c, &action(3, 2, "JUMP_KICK"));
        let calls = b.rng.calls();
        let mut draw = b.rng.clone();
        let base = 22 * u32::from(d.move_("JUMP_KICK").unwrap().power) / 50 + 2;
        let loss = firered_data::damage_spread(base, draw.next(16) as u8) as u16 / 2;
        let mut saw_bar = false;
        let mut saw_faint = false;
        let mut input = InputState::new();
        for _ in 0..3000 {
            let Some(page) = b.live_strike.as_ref() else {
                break;
            };
            if page.position > 0 {
                b.remove_front_message();
                continue;
            }
            match page.phase {
                DoubleStrikePhase::PostMessageWait | DoubleStrikePhase::RollKickCrash { .. }
                    if !saw_bar =>
                {
                    assert_eq!((b.enemy[1].mon.hp, b.rng.calls()), (hp, calls));
                }
                DoubleStrikePhase::PostHpBar => {
                    saw_bar = true;
                    assert_eq!((b.enemy[1].mon.hp, b.rng.calls()), (hp, calls + 1));
                }
                DoubleStrikePhase::FaintCry => {
                    saw_faint = true;
                    assert_eq!(b.enemy[1].mon.hp, 0);
                }
                _ => {}
            }
            input.begin_frame();
            input.press(GbButton::A);
            b.update_live_strike_with_chart(&d, &c, &input);
            input.release(GbButton::A);
        }
        assert!(saw_bar && b.live_strike.is_none());
        assert_eq!(saw_faint, hp == 1);
        assert_eq!(b.enemy[1].mon.hp, hp.saturating_sub(loss));
        assert_eq!(
            [b.player[0].mon.hp, b.player[1].mon.hp, b.enemy[0].mon.hp],
            [2000; 3]
        );
    }
}
