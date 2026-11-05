use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn test_battle(seed: u32) -> Battle {
    let d = dex();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
    b.player.hp = 3000;
    b.player.max_hp = 3000;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b
}

/// WHITE_HERB (`HOLD_EFFECT_RESTORE_STATS`, battle_util.c:2609-2624) and
/// MENTAL_HERB (`HOLD_EFFECT_CURE_ATTRACT`, :2819-2827). Positive halves:
/// a lowered stage snaps back, an infatuated battler is cured — both eat
/// the herb. Negative halves: nothing to fix keeps the herb.
#[test]
fn herbs_clean_up_in_singles() {
    // WHITE_HERB: atk -2 and evasion -1 both go home.
    let mut b = test_battle(7);
    b.player_stages.attack = -2;
    b.player_stages.evasion = -1;
    b.player.held_item = Some("WHITE_HERB".into());
    let mut steps = Vec::new();
    b.ent_items(true, false, &mut steps);
    assert_eq!(b.player_stages.attack, 0, "the drop is undone");
    assert_eq!(b.player_stages.evasion, 0, "evasion too");
    assert!(b.player.held_item.is_none(), "herb spent");
    assert_eq!(b.player_last_consumed.as_deref(), Some("WHITE_HERB"));
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("restored its status!"))),
        "the herb announces itself"
    );
    // Negative: nothing lowered.
    let mut b = test_battle(7);
    b.player.held_item = Some("WHITE_HERB".into());
    let mut steps = Vec::new();
    b.ent_items(true, false, &mut steps);
    assert_eq!(b.player.held_item.as_deref(), Some("WHITE_HERB"));
    assert!(steps.is_empty(), "no line without a restore");
    // MENTAL_HERB: infatuation is Gen III's whole list.
    let mut b = test_battle(7);
    b.player_love = 3;
    b.player_taunted = 2;
    b.player.held_item = Some("MENTAL_HERB".into());
    let mut steps = Vec::new();
    b.ent_items(true, false, &mut steps);
    assert_eq!(b.player_love, 0, "the infatuation is shed");
    assert_eq!(b.player_taunted, 2, "TAUNT is untouched by this ROM's herb");
    assert!(b.player.held_item.is_none(), "herb spent");
    // Negative: not infatuated.
    let mut b = test_battle(7);
    b.player.held_item = Some("MENTAL_HERB".into());
    let mut steps = Vec::new();
    b.ent_items(true, false, &mut steps);
    assert_eq!(b.player.held_item.as_deref(), Some("MENTAL_HERB"));
}

/// The five flavor berries (`TRY_EAT_CONFUSE_BERRY`, battle_util.c:
/// 2454-2469): ≤ 1/2 HP heals `maxHP / 8`; a nature that dislikes the
/// flavor takes a confusion with it, a friendly one doesn't, and above
/// half HP nothing is eaten.
#[test]
fn flavor_berries_heal_and_may_confuse_in_singles() {
    let eat = |nature: u8, hp: u16, item: &str| -> (u16, bool, bool) {
        let mut b = test_battle(3);
        b.player.nature = nature;
        b.player.held_item = Some(item.into());
        b.player.hp = hp;
        let before = b.player.hp;
        let mut steps = Vec::new();
        b.ent_items(true, false, &mut steps);
        (
            b.player.hp - before,
            (b.player_confusion > 0),
            b.player.held_item.is_none(),
        )
    };
    // Bold (5) dislikes spicy — FIGY's flavor.
    let (heal, confused, eaten) = eat(5, 1500, "FIGY_BERRY");
    assert_eq!(heal, 375, "1/8 of 3000 HP");
    assert!(confused, "the disliked flavor confuses");
    assert!(eaten, "the berry is eaten");
    // Hardy (0) is indifferent to spicy.
    let (heal, confused, eaten) = eat(0, 1500, "FIGY_BERRY");
    assert_eq!(heal, 375, "still heals");
    assert!(!confused, "an indifferent nature is not confused");
    assert!(eaten);
    // Above half HP the berry stays put.
    let (heal, confused, eaten) = eat(5, 1501, "FIGY_BERRY");
    assert_eq!((heal, confused, eaten), (0, false, false));
    // The other four flavors each read their own column.
    for (item, flavor) in [
        ("WIKI_BERRY", 1u8),
        ("MAGO_BERRY", 2),
        ("AGUAV_BERRY", 3),
        ("IAPAPA_BERRY", 4),
    ] {
        let nature = (0..25u8)
            .find(|&n| firered_data::battle::flavor_relation(n, flavor) < 0)
            .expect("a hater exists");
        let (heal, confused, eaten) = eat(nature, 1500, item);
        assert_eq!(heal, 375, "{item} heals");
        assert!(confused && eaten, "{item} confuses a hater");
    }
}

/// The pinch stat berries, LANSAT and STARF (battle_util.c:2655-2718).
/// Positive: each raises its own stat by one at ≤ maxHP/4, STARF two
/// stages on a random one, LANSAT arms FOCUS_ENERGY. Negative: above the
/// blood line nothing is eaten, and an already-maxed or already-focused
/// target keeps its item.
#[test]
fn pinch_berries_raise_their_stat_in_singles() {
    let eat = |item: &str, hp: u16| -> Battle {
        let mut b = test_battle(3);
        b.player.held_item = Some(item.into());
        b.player.hp = hp;
        let mut steps = Vec::new();
        b.ent_items(true, false, &mut steps);
        b
    };
    // maxHP 3000 → the line is 750.
    type Getter = fn(&StatStages) -> i8;
    for (item, get, label) in [
        ("LIECHI_BERRY", (|s: &StatStages| s.attack) as Getter, "ATTACK"),
        ("GANLON_BERRY", (|s: &StatStages| s.defense) as Getter, "DEFENSE"),
        ("SALAC_BERRY", (|s: &StatStages| s.speed) as Getter, "SPEED"),
        ("PETAYA_BERRY", (|s: &StatStages| s.sp_atk) as Getter, "SP. ATK"),
        ("APICOT_BERRY", (|s: &StatStages| s.sp_def) as Getter, "SP. DEF"),
    ] {
        let b = eat(item, 750);
        assert_eq!(get(&b.player_stages), 1, "{item} +1");
        assert!(b.player.held_item.is_none(), "{item} eaten");
        assert_eq!(b.player_last_consumed.as_deref(), Some(item));
        // Negative: one HP above the quarter line.
        let b = eat(item, 751);
        assert_eq!(get(&b.player_stages), 0, "{item} at 751/3000");
        assert_eq!(
            b.player.held_item.as_deref(),
            Some(item),
            "{item} stays put above the blood line"
        );
        let _ = label;
    }
    // STARF: +2 on exactly one of atk..spDef.
    let b = eat("STARF_BERRY", 750);
    let shifts = [
        b.player_stages.attack,
        b.player_stages.defense,
        b.player_stages.speed,
        b.player_stages.sp_atk,
        b.player_stages.sp_def,
    ];
    assert_eq!(shifts.iter().filter(|s| **s != 0).count(), 1, "{shifts:?}");
    assert!(shifts.contains(&2), "sharply (+2): {shifts:?}");
    assert!(b.player.held_item.is_none());
    // Negative: all five already maxed.
    let mut b = test_battle(3);
    b.player_stages.attack = 6;
    b.player_stages.defense = 6;
    b.player_stages.speed = 6;
    b.player_stages.sp_atk = 6;
    b.player_stages.sp_def = 6;
    b.player.hp = 750;
    b.player.held_item = Some("STARF_BERRY".into());
    let mut steps = Vec::new();
    b.ent_items(true, false, &mut steps);
    assert_eq!(
        b.player.held_item.as_deref(),
        Some("STARF_BERRY"),
        "nothing to raise, nothing eaten"
    );
    // LANSAT: FOCUS_ENERGY, and an already-pumped battler keeps its berry.
    let b = eat("LANSAT_BERRY", 750);
    assert!(b.player_focus, "LANSAT arms FOCUS_ENERGY");
    assert!(b.player.held_item.is_none());
    let mut b = test_battle(3);
    b.player_focus = true;
    b.player.hp = 750;
    b.player.held_item = Some("LANSAT_BERRY".into());
    let mut steps = Vec::new();
    b.ent_items(true, false, &mut steps);
    assert_eq!(
        b.player.held_item.as_deref(),
        Some("LANSAT_BERRY"),
        "already focused, nothing eaten"
    );
    let _ = chart();
}
