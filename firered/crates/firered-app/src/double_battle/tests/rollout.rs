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

fn session() -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["ROLLOUT", "FURY_CUTTER", "FLAIL"], 200),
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
        31,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// ROLLOUT streak: consecutive uses double the damage (×1 → ×2 → ×4)
/// via the per-battler counter.
#[test]
fn rollout_doubles_consecutively() {
    let d = dex();
    let c = chart();
    // Each turn carries its own 85..=100% roll and its own 90% accuracy
    // roll, so a single run can miss or crit: look for a clean streak.
    for seed in 0..60u32 {
        let player = vec![
            strong("CHARMANDER", &["ROLLOUT", "FURY_CUTTER", "FLAIL"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ];
        let mut b = DoubleBattle::new_trainer(
            &d,
            &player,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![strong("MEOWTH", &["TACKLE"], 10), strong("RATTATA", &["TACKLE"], 20)],
            seed,
        );
    let c = chart();
    settle_intro(&mut b, &d, &c);
        let mut deltas: Vec<u16> = Vec::new();
        for _ in 0..3 {
            b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
            while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
                b.page();
            }
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "ROLLOUT", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 1);
            deltas.push(before - b.enemy[0].mon.hp);
        }
        if deltas.iter().any(|d| *d == 0) {
            continue; // a miss (or an early faint) — try another grain
        }
        assert!(
            deltas[1] as u32 * 100 >= deltas[0] as u32 * 170,
            "second turn doubles the roll ({:?} at seed {seed})",
            deltas
        );
        assert!(
            deltas[2] as u32 * 100 >= deltas[1] as u32 * 170,
            "third turn doubles again ({:?} at seed {seed})",
            deltas
        );
        return;
    }
    panic!("no clean three-hit ROLLOUT streak in 60 seeds");
}

/// FURY_CUTTER streak: the consecutive-use counter climbs and every
/// cut lands (the power doubling feeds the Gen3 damage core).
#[test]
fn fury_cutter_counts_climb() {
    let d = dex();
    let c = chart();
    let mut b = session();
    let mut deltas: Vec<u16> = Vec::new();
    for _ in 0..3 {
        let before = b.enemy[0].mon.hp;
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "FURY_CUTTER", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        deltas.push(before - b.enemy[0].mon.hp);
    }
    assert_eq!(b.player[0].fury_count, 3, "three cuts counted");
    assert!(deltas.iter().all(|&x| x > 0), "every cut lands: {deltas:?}");
}

#[test]
fn fury_cutter_animation_snapshots_this_hit_before_damage() {
    let d = dex();
    let c = chart();
    for live in [false, true] {
        let mut b = session();
        b.anim_on = true;
        b.live_action_callbacks = live;
        b.enemy[1].fury_count = 3;
        b.enemy[1].stages.accuracy = 6;
        let action = Action { side: Side::Enemy, slot: 1, move_name: "FURY_CUTTER".into(),
            target_side: Side::Player, target: 0, is_switch: false, is_item: false, item: None };
        assert!(b.strike(&d, &c, &action, Side::Player, 0, d.move_("FURY_CUTTER").unwrap(), false));
        let count = if live {
            b.live_strike.as_ref().unwrap().anim.as_ref().unwrap().fury_cutter_count
        } else {
            b.animation_queue.back().unwrap().anim.fury_cutter_count
        };
        assert_eq!(count, 4);
        assert_eq!(b.enemy[1].fury_count, 4);
    }
}

/// FLAIL scales with remaining HP: a weakened attacker deals far more
/// than a full-HP one.
#[test]
fn flail_scales_with_missing_hp() {
    let d = dex();
    let c = chart();
    // Full HP: weak FLAIL.
    let mut full = session();
    full.player[0].mon.moves = vec![("FLAIL".to_string(), 15)];
    let before = full.enemy[0].mon.hp;
    full.choose_action(&d, &c, 0, "FLAIL", 0);
    full.choose_action(&d, &c, 1, "TACKLE", 1);
    let full_dmg = before - full.enemy[0].mon.hp;
    // Low HP: strong FLAIL.
    let mut low = session();
    low.player[0].mon.moves = vec![("FLAIL".to_string(), 15)];
    low.player[0].mon.hp = low.player[0].mon.max_hp / 8;
    let before = low.enemy[0].mon.hp;
    low.choose_action(&d, &c, 0, "FLAIL", 0);
    low.choose_action(&d, &c, 1, "TACKLE", 1);
    let low_dmg = before - low.enemy[0].mon.hp;
    assert!(
        low_dmg > full_dmg * 2,
        "low-HP flail outdamages ({low_dmg} vs {full_dmg})"
    );
}
