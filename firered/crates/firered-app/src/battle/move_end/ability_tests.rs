use super::*;
use crate::battle::party::tests::{choose, tap};

fn battle(dex: &Pokedex, name: &str) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![Mon::new(dex, "ALAKAZAM", 30, &[name, "SPLASH"])],
        vec![Mon::new(dex, "SNORLAX", 30, &["SPLASH"])],
        "TRAINER".into(),
        15,
    );
    b.player.speed = 200;
    b.enemy.speed = 20;
    b.player.ability = None;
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
    panic!("MoveEnd ability did not return: {}", b.debug_phase());
}

#[test]
fn role_play_gaining_immunity_cures_poison_before_the_opponents_action_and_residuals() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "ROLE_PLAY");
    b.player_status = StatusCondition::Poison;
    b.player.status = Some(StatusCondition::Poison);
    b.party[0] = b.player.clone();
    let hp = b.player.hp;
    let pp = b.enemy.moves[0].1;
    let mut cure = false;
    turn(&mut b, dex, &chart, |b| {
        if b.single_replacement_debug()
            .is_some_and(|r| r["reason"] == "Immunity")
            && b.native_text_debug().is_some_and(|t| t["string_id"] == 356)
        {
            cure = true;
            assert_eq!(b.enemy.moves[0].1, pp);
        }
    });
    assert_eq!(b.player.ability.as_deref(), Some("IMMUNITY"));
    assert_eq!(b.player_status, StatusCondition::None);
    assert_eq!(b.party[0].status, None);
    assert_eq!(b.player.hp, hp);
    assert!(
        cure,
        "ordinary MoveEnd must execute the native immunity child"
    );
}

#[test]
fn skill_swap_cures_each_new_target_immunity_before_the_target_can_act() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for ability in [
        "IMMUNITY",
        "OWN_TEMPO",
        "LIMBER",
        "INSOMNIA",
        "VITAL_SPIRIT",
        "WATER_VEIL",
        "MAGMA_ARMOR",
        "OBLIVIOUS",
    ] {
        let mut b = battle(dex, "SKILL_SWAP");
        b.player.ability = Some(ability.into());
        b.enemy.ability = Some("RUN_AWAY".into());
        let major = match ability {
            "LIMBER" => StatusCondition::Paralysis,
            "INSOMNIA" | "VITAL_SPIRIT" => StatusCondition::Sleep(3),
            "WATER_VEIL" => StatusCondition::Burn,
            "MAGMA_ARMOR" => StatusCondition::Freeze,
            _ => StatusCondition::Poison,
        };
        b.enemy_status = major;
        b.enemy.status = Some(major);
        if ability == "IMMUNITY" {
            b.enemy_toxic_turns = 4;
        }
        if ability == "OWN_TEMPO" {
            b.enemy_confusion = 4;
        }
        if ability == "OBLIVIOUS" {
            b.enemy_love = 1;
        }
        b.enemy_nightmare = matches!(major, StatusCondition::Sleep(_));
        let pp = b.enemy.moves[0].1;
        let mut cured = false;
        turn(&mut b, dex, &chart, |b| {
            if b.single_replacement_debug()
                .is_some_and(|r| r["reason"] == "Immunity" && r["immunity"]["phase"] == "Wait")
            {
                cured = true;
                assert_eq!(
                    b.native_text_debug().unwrap()["string_id"],
                    356,
                    "{ability}"
                );
                assert_eq!(
                    b.enemy.moves[0].1, pp,
                    "{ability}: no action before the cure returns"
                );
                assert_eq!(b.single_action_owner.native_attacker(), 0);
                assert_eq!(b.single_move_registers.target, 1);
                assert_eq!(b.enemy_confusion, 0);
                assert_eq!(b.enemy_love, 0);
                assert!(!b.enemy_nightmare);
                let status = if matches!(ability, "OWN_TEMPO" | "OBLIVIOUS") {
                    major // Clearing a volatile condition must not clear poison.
                } else {
                    StatusCondition::None
                };
                assert_eq!(b.enemy_status, status, "{ability}");
                assert_eq!(b.enemy.status, status_option(status), "{ability}");
            }
        });
        assert!(
            cured,
            "{ability} must reach case 4 from the actual selected move"
        );
        assert_eq!(
            b.enemy.moves[0].1,
            pp - 1,
            "{ability}: the cured target acts this turn"
        );
        assert_eq!(b.enemy.ability.as_deref(), Some(ability));
        assert_eq!(b.enemy_toxic_turns, 0);
    }
}

#[test]
fn skill_swap_cures_both_banks_in_order_before_either_lum_berry_is_used() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "SKILL_SWAP");
    b.player.ability = Some("WATER_VEIL".into());
    b.player_status = StatusCondition::Poison;
    b.player.status = Some(StatusCondition::Poison);
    b.player.held_item = Some("LUM_BERRY".into());
    b.party[0] = b.player.clone();
    b.enemy_status = StatusCondition::Burn;
    b.enemy.status = Some(StatusCondition::Burn);
    b.enemy.held_item = Some("LUM_BERRY".into());
    let hp = [b.player.hp, b.enemy.hp];
    let pp = b.enemy.moves[0].1;
    let mut order = Vec::new();
    turn(&mut b, dex, &chart, |b| {
        if let Some(scan) = b
            .single_replacement_debug()
            .filter(|r| r["reason"] == "Immunity")
        {
            if let Some(id) = scan["immunity"]["battler"].as_u64() {
                if order.last() != Some(&id) {
                    order.push(id);
                }
                assert_eq!(b.enemy.moves[0].1, pp);
                assert_eq!(
                    b.party[0].status, None,
                    "status data precedes the cure caption"
                );
                if id == 0 {
                    assert_eq!(
                        b.enemy_status,
                        StatusCondition::Burn,
                        "bank 1 waits for bank 0's status icon acknowledgement"
                    );
                }
            }
        }
    });
    assert_eq!(
        order,
        [0, 1],
        "each cure returns before the next bank is scanned"
    );
    assert_eq!([b.player.hp, b.enemy.hp], hp);
    assert_eq!(b.player_status, StatusCondition::None);
    assert_eq!(b.enemy_status, StatusCondition::None);
    assert_eq!(b.player.held_item.as_deref(), Some("LUM_BERRY"));
    assert_eq!(b.party[0].held_item.as_deref(), Some("LUM_BERRY"));
    assert_eq!(b.enemy.held_item.as_deref(), Some("LUM_BERRY"));
    assert!(b.player_last_consumed.is_none() && b.enemy_last_consumed.is_none());
}

#[test]
fn failed_moves_run_immunity_but_safeguards_end2_only_script_skips_it() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for name in ["SPLASH", "CONFUSE_RAY"] {
        let mut b = battle(dex, name);
        b.player.ability = Some("IMMUNITY".into());
        b.player_status = StatusCondition::Poison;
        b.player.status = Some(StatusCondition::Poison);
        b.party[0] = b.player.clone();
        b.enemy.ability = None;
        b.enemy_safeguard = 4;
        let pp = b.enemy.moves[0].1;
        let mut cured = false;
        let mut skipped = false;
        turn(&mut b, dex, &chart, |b| {
            skipped |= b.single_move_end.as_ref().is_some_and(|p| p.skip && p.end2);
            if b.single_replacement_debug()
                .is_some_and(|r| r["reason"] == "Immunity" && r["immunity"]["phase"] == "Wait")
            {
                cured = true;
                // Safeguard returns without MoveEnd. Only the opponent's
                // subsequent Splash can reach the cure in that scenario.
                let actor = usize::from(name == "CONFUSE_RAY");
                assert_eq!(b.single_action_owner.native_attacker(), actor, "{name}");
                assert_eq!(b.enemy.moves[0].1, pp - actor as u8, "{name}");
            }
        });
        assert!(cured);
        assert_eq!(skipped, name == "CONFUSE_RAY");
        assert_eq!(b.player_status, StatusCondition::None);
    }
}

#[test]
fn switching_pursuit_cures_the_outgoing_battler_before_recall_and_keeps_its_roles() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = Battle::new_trainer(
        dex,
        vec![
            Mon::new(dex, "ALAKAZAM", 50, &["SPLASH"]),
            Mon::new(dex, "PIKACHU", 50, &["SPLASH"]),
        ],
        vec![Mon::new(dex, "MAGIKARP", 10, &["PURSUIT"])],
        "TRAINER".into(),
        15,
    );
    b.anim_on = false;
    b.battle_style_set = true;
    b.text_speed = 2;
    b.phase = BattlePhase::Menu;
    b.player.ability = Some("IMMUNITY".into());
    b.player_status = StatusCondition::Poison;
    b.player.status = Some(StatusCondition::Poison);
    b.party[0] = b.player.clone();
    let pp = b.enemy.moves[0].1;
    tap(&mut b, dex, &chart, GbButton::Down);
    tap(&mut b, dex, &chart, GbButton::A);
    choose(&mut b, dex, &chart, 1);
    let mut cured = false;
    for frame in 0..8000 {
        if b.single_replacement_debug()
            .is_some_and(|r| r["reason"] == "Immunity" && r["immunity"]["phase"] == "Wait")
        {
            cured = true;
            assert_eq!(b.native_text_debug().unwrap()["string_id"], 356);
            assert_eq!(
                b.player.species, "ALAKAZAM",
                "Pursuit's cure precedes recall"
            );
            assert_eq!(b.player_status, StatusCondition::None);
            assert_eq!(b.party[0].status, None);
            assert_eq!(b.enemy.moves[0].1, pp - 1);
            assert_eq!(b.single_action_owner.native_attacker(), 1);
            assert_eq!(b.single_move_registers.target, 0);
            assert!(b.single_pursuit_subscript);
        }
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update(dex, &chart, &input);
    }
    assert!(cured && matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "PIKACHU");
    assert_eq!(
        b.party
            .iter()
            .find(|m| m.species == "ALAKAZAM")
            .unwrap()
            .status,
        None
    );
}
