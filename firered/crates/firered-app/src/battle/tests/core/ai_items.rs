//! Ai items regression tests.

use super::*;

/// AI_CV_Heal (data/battle_ai_scripts.s:1395-1426) and AI_CV_SelfKO
/// (:802-831) on the flat base: a heal at full HP is -3, a heal from a
/// slower user is -8.
#[test]
fn ai_viability_drops_heals_at_high_hp() {
    let d = dex();
    let c = chart();
    // The player is faster (level 45 PIDGEY vs RATTATA 10) so AI_CV_Heal4
    // runs instead of the -8 arm.
    let mk = |hp_frac: u32, player_level: u8| {
        let party = vec![Mon::new(&d, "PIDGEY", player_level, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 10, 4);
        b.ai_flags = 3; // CHECK_BAD_MOVE | CHECK_VIABILITY
        b.enemy.moves = vec![("TACKLE".into(), 35), ("RECOVER".into(), 20)];
        b.enemy.hp = (b.enemy.max_hp as u32 * hp_frac / 100).max(1) as u16;
        b
    };
    let score_of = |b: &mut Battle, name: &str| -> i32 {
        b.debug_ai_scores(&d, &c)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, s)| s)
            .unwrap()
    };
    let mut b = mk(100, 45);
    assert_eq!(score_of(&mut b, "RECOVER"), 97, "full HP -3");
    assert_eq!(b.pick_enemy_move(&d, &c), "TACKLE", "no heal at full HP");
    let mut b = mk(50, 45);
    assert!(score_of(&mut b, "RECOVER") >= 100, "half HP: +2");
    assert_eq!(b.pick_enemy_move(&d, &c), "RECOVER");
    // The slower user's heal is -8 whatever the HP (AI_CV_Heal5 never
    // runs): the level-5 bird is slower than the level-40 RATTATA.
    let mk_slow = |hp_frac: u32| {
        let party = vec![Mon::new(&d, "PIDGEY", 5, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 40, 4);
        b.ai_flags = 3;
        b.enemy.moves = vec![("TACKLE".into(), 35), ("RECOVER".into(), 20)];
        b.enemy.hp = (b.enemy.max_hp as u32 * hp_frac / 100).max(1) as u16;
        b
    };
    let mut b = mk_slow(50);
    assert!(!b.ai_target_faster(), "the level-5 bird is out-sped by RATTATA 40");
    assert_eq!(score_of(&mut b, "RECOVER"), 92, "slower user's heal -8");
}

/// M548: the enemy item AI follows `ShouldUseItem`
/// (battle_ai_switch_items.c:562-674). The heal types fire on the ROM's
/// own thresholds — below a quarter HP, or when the wound is larger than
/// what the item restores (:594-601) — and the effect is applied through
/// the same table the player's bag uses.
#[test]
fn ai_item_heal_thresholds_follow_should_use_item() {
    let d = dex();
    let c = chart();
    // The player only GROWLs, so the foe's HP moves purely through the
    // item it drinks.
    let mk = |hp: u16, items: &[&str]| {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["GROWL"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 28, &["TACKLE"])],
            "TESTER".into(),
            5,
        );
        b.trainer_items = TrainerItems::from_names(items);
        b.enemy.max_hp = 400;
        b.enemy.hp = hp;
        b
    };
    // Below a quarter (100/400): the potion fires.
    let mut b = mk(30, &["HYPER_POTION"]);
    let steps = b.plan_turn(&d, &c, "GROWL");
    let pages: Vec<(String, String)> = steps
        .iter()
        .filter_map(|s| match s {
            Step::ShowTextPage(a, b2) => Some((a.clone(), b2.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        pages,
        vec![
            ("TESTER".to_string(), "used HYPER POTION!".to_string()),
            ("RATTATA's HYPER POTION".to_string(), "restored health!".to_string()),
        ],
        "the ROM's page: {{trainer}} / used {{item}}!, then {{mon}}'s {{item}} / restored health!"
    );
    assert_eq!(b.enemy.hp, 230, "200 from the ROM's own param table");
    assert_eq!(b.trainer_items.len(), 0, "spent");
    // The wound-bigger-than-the-potion arm (:599): 250 missing > 200.
    let mut b = mk(150, &["HYPER_POTION"]);
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t) if t.contains("HYPER POTION"))));
    assert_eq!(b.enemy.hp, 350, "healed by 200");
    // A small wound above the quarter line stays untouched: 50 missing is
    // not worth a potion.
    let mut b = mk(350, &["HYPER_POTION"]);
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t) if t.contains("HYPER POTION"))),
        "no potion on a small wound"
    );
    assert_eq!(b.trainer_items.len(), 1, "kept");
    // FULL_RESTORE is its own class (checked before ITEM4_HEAL_HP, :548-549)
    // and also clears the status flags.
    let mut b = mk(50, &["FULL_RESTORE"]);
    b.enemy_status = StatusCondition::Burn;
    b.enemy.status = Some(StatusCondition::Burn);
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t) if t.contains("FULL RESTORE"))));
    assert_eq!(b.enemy.hp, 400, "full restore");
    assert!(matches!(b.enemy_status, StatusCondition::None), "and it cures");
}

/// AI_ITEM_CURE_CONDITION (:602-631) and the message table
/// (battle_main.c:4178-4193 over gTrainerItemCuredStatusStringIds):
/// the flags carry the matched statuses and the lowest set bit names the
/// one the page reports.
#[test]
fn ai_item_cure_messages_pick_the_lowest_bit() {
    let d = dex();
    let c = chart();
    let mk = |status: StatusCondition, items: &[&str]| {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 28, &["TACKLE"])],
            "TESTER".into(),
            5,
        );
        b.trainer_items = TrainerItems::from_names(items);
        b.debug_set_enemy_status(status);
        b
    };
    let page = |b: &mut Battle| -> Option<(String, String)> {
        b.plan_turn(&d, &c, "SCRATCH").iter().find_map(|s| match s {
            Step::ShowTextPage(a, b2) if b2.contains("cured") || b2.contains("woke") || b2.contains("snapped") || b2.contains("defrosted") || b2.contains("healed its") => {
                Some((a.clone(), b2.clone()))
            }
            _ => None,
        })
    };
    let (line, suffix) = page(&mut mk(StatusCondition::Poison, &["FULL_HEAL"])).expect("cured");
    assert_eq!(line, "RATTATA's FULL HEAL");
    assert_eq!(suffix, "cured poison!", "bit 4 = poison");
    let (_, suffix) = page(&mut mk(StatusCondition::Sleep(2), &["FULL_HEAL"])).expect("cured");
    assert_eq!(suffix, "woke it from its sleep!", "bit 5 = sleep");
    let (_, suffix) = page(&mut mk(StatusCondition::Confusion(2), &["FULL_HEAL"])).expect("cured");
    assert_eq!(suffix, "snapped it out of confusion!", "confusion alone is index 0");
    let (_, suffix) = page(&mut mk(StatusCondition::Paralysis, &["FULL_HEAL"])).expect("cured");
    assert_eq!(suffix, "cured paralysis!");
    let (_, suffix) = page(&mut mk(StatusCondition::Freeze, &["FULL_HEAL"])).expect("cured");
    assert_eq!(suffix, "defrosted it!");
    let (_, suffix) = page(&mut mk(StatusCondition::Burn, &["FULL_HEAL"])).expect("cured");
    assert_eq!(suffix, "healed its burn!");
    // A single-status item only fires on the status its ITEM3 bit covers
    // — and never when the mon has nothing to cure.
    let mut b = mk(StatusCondition::Poison, &["ANTIDOTE"]);
    assert!(page(&mut b).is_some(), "ANTIDOTE cures poison");
    let mut b = mk(StatusCondition::Burn, &["ANTIDOTE"]);
    assert!(page(&mut b).is_none(), "ANTIDOTE does not touch a burn");
    assert_eq!(b.trainer_items.len(), 1, "and it stays in the tray");
    let mut b = mk(StatusCondition::None, &["FULL_HEAL"]);
    assert!(page(&mut b).is_none(), "nothing to cure");
}

/// The budget rule (battle_ai_switch_items.c:578): a later slot is only
/// considered while the party is small — `validMons > (itemsNo - i) + 1`
/// skips it.
#[test]
fn ai_item_budget_rule_skips_later_slots() {
    let d = dex();
    let c = chart();
    let mk = |bench: usize| {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        let mut mons = vec![Mon::new(&d, "RATTATA", 28, &["TACKLE"])];
        for _ in 0..bench {
            mons.push(Mon::new(&d, "PIDGEY", 20, &["GUST"]));
        }
        let mut b = Battle::new_trainer(&d, party, mons, "TESTER".into(), 5);
        // Slot 0 is a no-op for this board (a full-HP cure item), slot 1
        // is the potion that would fire.
        b.trainer_items = TrainerItems::from_names(&["ANTIDOTE", "HYPER_POTION"]);
        b.enemy.max_hp = 400;
        b.enemy.hp = 30;
        b
    };
    // One living mon: `1 > (2-1)+1` is false, so slot 1 is reached.
    let mut b = mk(0);
    let steps = b.plan_turn(&d, &c, "SCRATCH");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t) if t.contains("HYPER POTION"))),
        "the second slot fires with a one-mon party"
    );
    // Five living mons (the active + four benched): `5 > 2` skips it.
    let mut b = mk(4);
    let steps = b.plan_turn(&d, &c, "SCRATCH");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t) if t.contains("HYPER POTION"))),
        "…and is skipped once the party is big"
    );
    assert_eq!(b.trainer_items.no(), 2, "itemsNo is the battle-start count");
}

/// `AI_ITEM_NOT_RECOGNIZABLE` aborts the whole scan
/// (battle_ai_switch_items.c:655-656): an item the AI has no case for
/// hides every slot behind it.
#[test]
fn ai_item_unknown_item_aborts_the_scan() {
    let d = dex();
    let c = chart();
    let mk = |items: &[&str]| {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 28, &["TACKLE"])],
            "TESTER".into(),
            5,
        );
        b.trainer_items = TrainerItems::from_names(items);
        b.enemy.max_hp = 400;
        b.enemy.hp = 30; // the potion's own trigger is satisfied
        b
    };
    let used = |b: &mut Battle| {
        b.plan_turn(&d, &c, "SCRATCH")
            .iter()
            .any(|s| matches!(s, Step::ShowTextPage(_, t) if t.contains("HYPER POTION")))
    };
    assert!(used(&mut mk(&["HYPER_POTION"])), "control: the potion fires");
    // ETHER carries ITEM4_HEAL_PP only — no AI case at all.
    let mut b = mk(&["ETHER", "HYPER_POTION"]);
    assert!(!used(&mut b), "the unknown slot aborts the scan");
    assert_eq!(b.trainer_items.len(), 2, "nothing was spent");
    // REVIVE is ITEM4_REVIVE | ITEM4_HEAL_HP, so it is classed as HEAL_HP
    // and does not abort — it simply never fires (the shared table has
    // nothing to do for a living mon).
    let mut b = mk(&["REVIVE", "HYPER_POTION"]);
    assert!(!used(&mut b), "REVIVE is a heal-class no-op here");
}

/// AI_ITEM_X_STAT and AI_ITEM_GUARD_SPEC (:632-654) only on the user's
/// first turn, with the pages from `gStatUpStringIds` /
/// `gMistUsedStringIds`.
#[test]
fn ai_item_x_stat_and_guard_spec_only_on_the_first_turn() {
    let d = dex();
    let c = chart();
    // The player only SPLASHes: the foe's stat stages are then the item's
    // own doing (GROWL would lower Attack over it).
    let mk = |items: &[&str], turn: u32| {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SPLASH"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 28, &["TACKLE"])],
            "TESTER".into(),
            5,
        );
        b.trainer_items = TrainerItems::from_names(items);
        b.battle_turn = turn;
        b
    };
    // GROWL keeps the player's half of the turn away from the foe's HP.
    let pages = |b: &mut Battle| -> Vec<(String, String)> {
        b.plan_turn(&d, &c, "SPLASH")
            .iter()
            .filter_map(|s| match s {
                Step::ShowTextPage(a, b2) => Some((a.clone(), b2.clone())),
                _ => None,
            })
            .collect()
    };
    let mut b = mk(&["X_ATTACK"], 1);
    assert_eq!(
        pages(&mut b),
        vec![
            ("TESTER".to_string(), "used X ATTACK!".to_string()),
            ("Using X ATTACK, the ATTACK".to_string(), "of RATTATA rose!".to_string()),
        ]
    );
    assert_eq!(b.enemy_stages.attack, 1, "the stage rose");
    // Turn 2: `gDisableStructs.isFirstTurn` is gone.
    let mut b = mk(&["X_ATTACK"], 2);
    assert!(pages(&mut b).is_empty(), "no X item after the first turn");
    // DIRE_HIT goes down the same class but prints "to hustle!".
    let mut b = mk(&["DIRE_HIT"], 1);
    let p = pages(&mut b);
    assert_eq!(p[1], ("RATTATA used".to_string(), "DIRE HIT to hustle!".to_string()));
    assert!(b.enemy_focus, "focus energy");
    // GUARD_SPEC rides MIST, needs an empty mist timer, first turn only.
    let mut b = mk(&["GUARD_SPEC"], 1);
    let p = pages(&mut b);
    assert_eq!(p[1], ("RATTATA became".to_string(), "shrouded in MIST!".to_string()));
    assert!(b.enemy_mist >= 4, "MIST was set to 5 and the turn ticked one off");
    let mut b = mk(&["GUARD_SPEC"], 1);
    b.enemy_mist = 3;
    assert!(pages(&mut b).is_empty(), "MIST already up");
}

/// A spent slot never repeats, and the item spends the foe's turn
/// (`B_ACTION_USE_ITEM`): no enemy strike comes out of that turn.
#[test]
fn ai_item_spends_the_turn_and_the_slot() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 30, &["GROWL"])];
    let mut b = Battle::new_trainer(
        &d,
        party,
        vec![Mon::new(&d, "RATTATA", 28, &["TACKLE"])],
        "TESTER".into(),
        5,
    );
    b.trainer_items = TrainerItems::from_names(&["POTION", "POTION"]);
    b.enemy.max_hp = 400;
    b.enemy.hp = 30;
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, .. })),
        "the item is the foe's action for the turn"
    );
    assert_eq!(b.trainer_items.len(), 1, "one potion spent");
    assert_eq!(b.enemy.hp, 50, "30 + 20");
    // The second turn spends the second one; the third has nothing left.
    b.enemy.hp = 20;
    b.trainer_items.spend(1);
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t) if t.contains("POTION"))),
        "the tray is empty"
    );
}
