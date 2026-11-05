use super::*;
use crate::battle::party::tests::{choose, tap};

fn battle(dex: &Pokedex, player_move: &str) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![
            Mon::new(dex, "ALAKAZAM", 30, &[player_move, "SPLASH"]),
            Mon::new(dex, "PIKACHU", 30, &["SPLASH"]),
        ],
        vec![
            Mon::new(dex, "SNORLAX", 30, &["SPLASH"]),
            Mon::new(dex, "MAGIKARP", 30, &["SPLASH"]),
        ],
        "TRAINER".into(),
        15,
    );
    b.player.speed = 200;
    b.enemy.speed = 20;
    b.enemy.ability = Some("IMMUNITY".into());
    b.anim_on = false;
    b.battle_style_set = true;
    b.text_speed = 2;
    b.phase = BattlePhase::Menu;
    b
}

fn turn(b: &mut Battle, dex: &Pokedex, chart: &TypeChart, mut observe: impl FnMut(&Battle)) {
    tap(b, dex, chart, GbButton::A);
    tap(b, dex, chart, GbButton::A);
    settle(b, dex, chart, &mut observe);
}

fn settle(b: &mut Battle, dex: &Pokedex, chart: &TypeChart, mut observe: impl FnMut(&Battle)) {
    for frame in 0..12000 {
        observe(b);
        if matches!(b.phase, BattlePhase::Menu) {
            return;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update(dex, chart, &input);
    }
    panic!(
        "item transfer never returned to the action menu: {}",
        b.debug_phase()
    );
}

#[test]
fn trick_acquiring_choice_band_does_not_lock_the_trick_that_acquired_it() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "TRICK");
    b.player.held_item = Some("CHARCOAL".into());
    b.party[0] = b.player.clone();
    b.enemy.held_item = Some("CHOICE_BAND".into());
    let pp = b.player.moves[0].1;
    let mut packet = false;
    let mut paragraph = false;
    turn(&mut b, dex, &chart, |b| {
        if b.single_items.changed[0].as_deref() == Some("CHOICE_BAND") {
            assert_eq!(
                b.player.held_item, None,
                "new item is not live before case 7"
            );
            if b.party[0].held_item.as_deref() == Some("CHOICE_BAND") {
                packet = true;
            }
        }
        if b.native_text_debug().is_some_and(|v| v["string_id"] == 360)
            && b.single_replacement_debug()
                .is_some_and(|r| r["transfer"]["command"] == "Text")
        {
            paragraph = true;
            assert_eq!(b.player.held_item, None);
            assert!(b
                .debug_native_message_raw_for_name_test()
                .unwrap()
                .contains(&0xfb));
        }
    });
    assert_eq!(b.player.held_item.as_deref(), Some("CHOICE_BAND"));
    assert_eq!(b.enemy.held_item.as_deref(), Some("CHARCOAL"));
    assert_eq!(b.player.moves[0].1, pp - 1);
    assert_eq!(
        b.player_choiced, None,
        "Choice precedes changedItems in Cmd_moveend"
    );
    assert!(
        packet && paragraph,
        "party response and original two-paragraph result must execute"
    );
}

#[test]
fn transferred_restore_items_activate_in_moveend_before_the_next_action() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for name in ["TRICK", "THIEF", "COVET"] {
        let mut b = battle(dex, name);
        b.player_status = StatusCondition::Poison;
        b.player.status = Some(StatusCondition::Poison);
        b.party[0] = b.player.clone();
        b.enemy.held_item = Some("LUM_BERRY".into());
        let enemy_pp = b.enemy.moves[0].1;
        let mut pending = false;
        let mut restored = false;
        turn(&mut b, dex, &chart, |b| {
            if b.single_items.changed[0].is_some() {
                pending = true;
                assert_eq!(b.player_status, StatusCondition::Poison);
                assert_eq!(b.player.held_item, None);
            }
            if b.single_replacement
                .held
                .as_ref()
                .is_some_and(|a| a.item == "LUM_BERRY")
            {
                restored = true;
                assert_eq!(
                    b.enemy.moves[0].1, enemy_pp,
                    "case 8 precedes the opponent's action"
                );
                assert_eq!(b.player_status, StatusCondition::None);
            }
        });
        assert!(pending && restored, "{name}");
        assert_eq!(b.player_status, StatusCondition::None);
        assert_eq!(b.player.held_item, None);
        assert_eq!(b.party[0].held_item, None);
        assert_eq!(b.enemy.held_item, None);
        assert_eq!(b.player_last_consumed.as_deref(), Some("LUM_BERRY"));
    }

    let mut b = battle(dex, "TRICK");
    b.player.held_item = Some("WHITE_HERB".into());
    b.party[0] = b.player.clone();
    b.enemy_stages.attack = -2;
    let pp = b.enemy.moves[0].1;
    let mut target_restore = false;
    turn(&mut b, dex, &chart, |b| {
        if b.single_replacement
            .held
            .as_ref()
            .is_some_and(|a| a.id == 1 && a.item == "WHITE_HERB")
        {
            target_restore = true;
            assert_eq!(b.enemy.moves[0].1, pp);
        }
    });
    assert!(target_restore);
    assert_eq!(b.enemy_stages.attack, 0);
    assert_eq!(b.enemy.held_item, None);
}

#[test]
fn stolen_shell_bell_heals_from_the_same_hit_after_the_item_becomes_live() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for faint in [false, true] {
        let mut b = battle(dex, "THIEF");
        b.player.hp -= 30;
        b.party[0] = b.player.clone();
        b.enemy.held_item = Some("SHELL_BELL".into());
        if faint {
            b.enemy.hp = 1;
        }
        let before = b.player.hp;
        let mut dealt = 0;
        let mut received = false;
        let mut healing = false;
        turn(&mut b, dex, &chart, |b| {
            if b.single_items.changed[0].as_deref() == Some("SHELL_BELL") {
                received = true;
                dealt = b.single_move_registers.special[1].first_damage;
                assert_eq!(b.player.hp, before);
                assert_eq!(b.player.held_item, None);
            }
            if b.single_replacement
                .held
                .as_ref()
                .is_some_and(|a| a.item == "SHELL_BELL")
            {
                healing = true;
                assert_eq!(b.player.held_item.as_deref(), Some("SHELL_BELL"));
                assert_eq!(b.single_move_registers.special[1].first_damage, 0);
            }
        });
        assert!(received && healing && dealt > 0, "faint={faint}");
        assert_eq!(b.player.hp, before + (dealt as u16 / 8).max(1));
        assert_eq!(b.party[0].held_item.as_deref(), Some("SHELL_BELL"));
    }
}

#[test]
fn stolen_lucky_egg_is_in_the_party_before_the_fainted_targets_exp_uses_it() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "THIEF");
    b.enemy.held_item = Some("LUCKY_EGG".into());
    b.enemy.hp = 1;
    let initial = b.party[0].exp;
    // Original Cmd_getexp: yield * level / 7, then Lucky Egg, then trainer.
    let expected =
        u32::from(dex.species("SNORLAX").unwrap().exp_yield) * 30 / 7 * 150 / 100 * 150 / 100;
    let mut packet_before_exp = false;
    turn(&mut b, dex, &chart, |b| {
        if b.single_items.changed[0].is_some()
            && b.party[0].held_item.as_deref() == Some("LUCKY_EGG")
        {
            packet_before_exp = true;
            assert_eq!(b.player.held_item, None);
            // Ordinary FaintTarget returns to MoveEnd. GiveExp runs later;
            // unlike Spikes' faint script, it does not run before MoveEnd.
            assert_eq!(b.party[0].exp, initial);
        }
    });
    assert!(packet_before_exp);
    assert_eq!(b.party[0].exp - initial, expected);
}

#[test]
fn knocked_off_lucky_egg_still_boosts_party_experience() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "SPLASH");
    b.player.moves[1] = ("THIEF".into(), 25);
    b.player.held_item = Some("LUCKY_EGG".into());
    b.party[0] = b.player.clone();
    b.enemy.moves = vec![("KNOCK_OFF".into(), 20)];
    b.enemy.hp = 1;
    let initial = b.party[0].exp;
    turn(&mut b, dex, &chart, |_| {});
    assert_eq!(b.player.held_item, None);
    tap(&mut b, dex, &chart, GbButton::A);
    tap(&mut b, dex, &chart, GbButton::Right);
    tap(&mut b, dex, &chart, GbButton::A);
    settle(&mut b, dex, &chart, |_| {});
    let expected =
        u32::from(dex.species("SNORLAX").unwrap().exp_yield) * 30 / 7 * 150 / 100 * 150 / 100;
    assert_eq!(
        b.party[0].exp - initial,
        expected,
        "Cmd_getexp reads the party item which Knock Off does not remove"
    );
    assert_eq!(b.player.held_item, None);
    assert_eq!(b.party[0].held_item.as_deref(), Some("LUCKY_EGG"));
}

#[test]
fn thief_keeps_original_battle_type_item_and_sticky_hold_gate_order() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    // (player actor, tower, item, Sticky Hold, already holding, stole, ability message)
    for (player, tower, item, sticky, occupied, success, ability) in [
        (true, false, "SILK_SCARF", false, false, true, false),
        (false, false, "SILK_SCARF", false, false, false, false),
        (true, true, "SILK_SCARF", false, false, false, false),
        (true, false, "ENIGMA_BERRY", false, false, false, false),
        (true, false, "ORANGE_MAIL", false, false, false, false),
        (true, false, "ORANGE_MAIL", true, false, false, true),
        (true, false, "SILK_SCARF", true, true, false, true),
        (true, false, "SILK_SCARF", false, true, false, false),
    ] {
        let mut b = battle(dex, if player { "THIEF" } else { "SPLASH" });
        b.trick_allowed = !tower;
        if !player {
            b.enemy.moves = vec![("THIEF".into(), 25)];
        }
        let (actor, target) = if player {
            (&mut b.player, &mut b.enemy)
        } else {
            (&mut b.enemy, &mut b.player)
        };
        if occupied {
            actor.held_item = Some("CHARCOAL".into());
        }
        target.held_item = Some(item.into());
        if sticky {
            target.ability = Some("STICKY_HOLD".into());
        }
        b.party[0] = b.player.clone();
        let mut saw_ability = false;
        turn(&mut b, dex, &chart, |b| {
            saw_ability |= b.message.iter().any(|s| s.contains("STICKY HOLD"));
        });
        let (actor, target) = if player {
            (&b.player, &b.enemy)
        } else {
            (&b.enemy, &b.player)
        };
        assert_eq!(
            actor.held_item.as_deref(),
            if occupied {
                Some("CHARCOAL")
            } else if success {
                Some(item)
            } else {
                None
            },
            "{player}/{tower}/{item}/{sticky}/{occupied}"
        );
        assert_eq!(target.held_item.as_deref(), (!success).then_some(item));
        assert_eq!(saw_ability, ability);
    }
}

#[test]
fn item_transfer_general_animations_return_to_the_same_action_before_equipping() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for name in ["THIEF", "COVET", "KNOCK_OFF"] {
        let mut b = battle(dex, name);
        b.anim_on = true;
        b.enemy.held_item = Some("SILK_SCARF".into());
        let label = if name == "KNOCK_OFF" {
            "General_ItemKnockoff"
        } else {
            "General_ItemSteal"
        };
        let mut movie = false;
        let mut data = false;
        turn(&mut b, dex, &chart, |b| {
            if matches!(b.script.get(b.script_pos), Some(Step::PlayLabelAnim {label: current, ..}) if *current == label)
                && b.move_anim.is_some()
            {
                movie = true;
                assert_eq!(b.player.held_item, None);
                assert_eq!(b.enemy.held_item, None);
                if name != "KNOCK_OFF" {
                    data = b.party[0].held_item.as_deref() == Some("SILK_SCARF");
                }
            }
        });
        assert!(movie, "{name} must execute its original general animation");
        assert_eq!(
            b.player.held_item.as_deref(),
            if name == "KNOCK_OFF" {
                None
            } else {
                Some("SILK_SCARF")
            }
        );
        if name != "KNOCK_OFF" {
            assert!(data);
        }
    }
}

#[test]
fn knocked_off_item_stays_disabled_through_real_switches_but_returns_after_battle() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "SPLASH");
    b.player
        .moves
        .extend([("THIEF".into(), 25), ("TRICK".into(), 10)]);
    b.player.held_item = Some("CHARCOAL".into());
    b.party[0] = b.player.clone();
    b.enemy.moves = vec![("KNOCK_OFF".into(), 20)];
    b.enemy.held_item = Some("SILK_SCARF".into());
    let mut overworld = b.party.clone();
    turn(&mut b, dex, &chart, |_| {});
    assert_eq!(b.player.held_item, None);
    assert_eq!(b.party[0].held_item.as_deref(), Some("CHARCOAL"));
    for expected in ["PIKACHU", "ALAKAZAM"] {
        tap(&mut b, dex, &chart, GbButton::Down);
        tap(&mut b, dex, &chart, GbButton::A);
        choose(&mut b, dex, &chart, 1);
        settle(&mut b, dex, &chart, |_| {});
        assert_eq!(b.player.species, expected);
        assert_eq!(b.player.held_item, None);
    }
    assert_eq!(b.origin[0], 0);
    for slot in [2, 3] {
        tap(&mut b, dex, &chart, GbButton::A);
        for _ in 0..3 {
            if b.move_cursor == slot {
                break;
            }
            let key = if b.move_cursor % 2 != slot % 2 {
                GbButton::Right
            } else {
                GbButton::Down
            };
            tap(&mut b, dex, &chart, key);
        }
        assert_eq!(b.move_cursor, slot);
        tap(&mut b, dex, &chart, GbButton::A);
        settle(&mut b, dex, &chart, |_| {});
        assert_eq!(
            b.player.held_item, None,
            "knocked-off physical slot cannot steal/swap"
        );
        assert_eq!(b.enemy.held_item.as_deref(), Some("SILK_SCARF"));
    }
    let mut bag = b.bag.clone();
    b.finish(&mut overworld, &mut bag);
    assert_eq!(overworld[0].held_item.as_deref(), Some("CHARCOAL"));
    assert_eq!(overworld[1].held_item, None);
}
