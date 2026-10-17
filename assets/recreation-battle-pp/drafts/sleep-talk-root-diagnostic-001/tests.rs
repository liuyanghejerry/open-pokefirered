//! Independent original-flow diagnostics. Positive-PP, sole legal called slot;
//! fixtures are complete before the first update. No runtime state setters.
use super::*;

fn course(called: &str, live: bool) {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut battle = Battle::new(
        dex, vec![Mon::new(dex, "SMEARGLE", 50, &["SLEEP_TALK", called])],
        "PIDGEY", 4, 23,
    );
    battle.player.ability = None;
    battle.enemy.ability = None;
    battle.player_status = StatusCondition::Sleep(3);
    battle.enemy_status = StatusCondition::Sleep(5);
    let before = battle.player.moves.clone();
    assert!(before[0].1 > 1 && before[1].1 > 1);
    battle.script = if live {
        battle.begin_live_turn(dex, &chart, "SLEEP_TALK", true)
    } else {
        battle.plan_turn(dex, &chart, "SLEEP_TALK")
    };
    battle.script_pos = 0;
    battle.phase = BattlePhase::Resolving { t: 0 };
    battle.apply_step_text();
    let mut retired = false;
    for _ in 0..24000 {
        if matches!(battle.phase, BattlePhase::Menu) { retired = true; break; }
        assert!(battle.outcome.is_none(), "unexpected terminal: {called}/{live}");
        battle.update(dex, &chart, &InputState::new());
    }
    assert!(retired, "called action did not retire: {called}/{live}");
    assert_eq!(battle.player_status, StatusCondition::Sleep(2),
        "one original action/called canceller chain decrements sleep only once");
    assert_eq!(battle.player.moves[0].1, before[0].1 - 1,
        "caller SLEEP_TALK pays its own PP with no Pressure");
    assert_eq!(battle.player.moves[1].1, before[1].1,
        "called ppreduce clears NO_PPDEDUCT without charging this slot");
    match called {
        "WISH" => assert_eq!(battle.player_wish, 1,
            "called Wish installs2 then this actual end-turn decrements it once"),
        "INGRAIN" => assert!(battle.player_ingrain,
            "the sleeping actor must actually receive the called Ingrain effect"),
        "PERISH_SONG" => assert_eq!((battle.player_perish, battle.enemy_perish), (3, 3),
            "called Perish installs compact4/native3, then actual end-turn decrements both once"),
        _ => unreachable!(),
    }
}

#[test] fn sleep_talk_root_wish_eager_applies_called_effect() { course("WISH", false); }
#[test] fn sleep_talk_root_wish_live_applies_called_effect() { course("WISH", true); }
#[test] fn sleep_talk_root_ingrain_eager_applies_called_effect() { course("INGRAIN", false); }
#[test] fn sleep_talk_root_ingrain_live_applies_called_effect() { course("INGRAIN", true); }
#[test] fn sleep_talk_root_perish_eager_applies_called_effect() { course("PERISH_SONG", false); }
#[test] fn sleep_talk_root_perish_live_applies_called_effect() { course("PERISH_SONG", true); }
