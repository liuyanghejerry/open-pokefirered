use super::*;
fn session(dex: &Pokedex, seed: u32, fateful: bool) -> Battle {
    let mut mon = Mon::new(dex, "DEOXYS", 100, &["PROTECT", "TACKLE"]);
    mon.modern_fateful_encounter = fateful;
    mon.ot_id = 7; mon.ot_name = "RED".into(); mon.hp = 400; mon.max_hp = 400; mon.speed = 999;
    let mut b = Battle::new(dex, vec![mon], "MAGIKARP", 5, seed);
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.enemy.hp = 1000; b.enemy.max_hp = 1000;
    b.obedience.identity = Some((7, "RED".into())); b.obedience.badge08 = true; b
}
#[test]
fn obedience_event_flag_controls_real_turn_and_protect() {
    let dex = Pokedex::load(); let chart = TypeChart::load();
    for seed in 0..32 {
        let mut illegal = session(&dex, seed, false);
        let pp = illegal.player.moves.clone();
        let steps = illegal.plan_turn(&dex, &chart, "PROTECT");
        assert!(!illegal.player_protect, "refusal cannot raise a shield");
        assert_eq!(illegal.player.moves, pp, "refusal consumes no PP");
        assert!(!steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "Protected itself!")));
        let mut legal = session(&dex, seed, true); let pp = legal.player.moves[0].1;
        let steps=legal.plan_turn(&dex, &chart, "PROTECT");
        assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="Protected itself!")),"owned event mon obeys");
        assert!(!legal.player_protect,"end-turn clears shield after successful action");
        assert_eq!(legal.player.moves[0].1, pp - 1);
    }
}
#[test]
fn obedience_traded_mon_random_move_spends_only_called_pp() {
    let dex = Pokedex::load(); let chart = TypeChart::load(); let mut found = false;
    for seed in 0..512 {
        let mut b = session(&dex, seed, true);
        b.player.ot_name = "LEAF".into(); b.obedience.badge08 = false;
        b.player.ability = Some("INSOMNIA".into());
        b.player.held_item = Some("CHOICE_BAND".into());
        let pp = b.player.moves.clone();
        let steps = b.plan_turn(&dex, &chart, "PROTECT");
        if steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t) if t == "orders!")) {
            assert!(!b.player_protect);
            assert_eq!(b.player.moves[0].1, pp[0].1);
            assert_eq!(b.player.moves[1].1, pp[1].1 - 1);
            assert!(b.enemy.hp < 1000);
            assert_eq!(b.player_choiced.as_deref(),Some(b.player.moves[1].0.as_str()), "return2 sets native OBEYS; jump0 chosen move establishes Choice Band lock");
            found = true; break;
        }
    }
    assert!(found, "exercise random-move branch");
}
#[test]
fn obedience_self_hit_display_targets_bearer_without_move_animation() {
    let dex = Pokedex::load(); let chart = TypeChart::load();
    let mut b = session(&dex, 1, false);
    b.hp_show[0] = Some(400); b.player.hp = 350;
    b.script = vec![Step::SelfHit { is_player: true, damage: 50 }, Step::ShowText("next".into())];
    b.script_pos = 0; b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    assert_eq!(b.message, ["It hurt itself in its", "confusion!"]);
    assert!(b.move_anim.is_none()); assert!(b.pending_anim.is_none());
    assert!(matches!(b.strike, Some(StrikeBeat::SelfHitText { is_player: true, .. })));
    b.update(&dex, &chart, &InputState::new());
    assert_eq!(b.hp_show[0], Some(400), "wait for the self-hit message");
    let mut saw_bar = false;
    for _ in 0..400 {
        b.update(&dex, &chart, &InputState::new());
        if let Some((enemy, _, _)) = b.hp_anim {
            assert!(!enemy, "self-hit healthbar belongs to player"); saw_bar = true;
        }
        assert!(b.move_anim.is_none());
        if b.script_pos > 0 { break; }
    }
    assert!(saw_bar); assert_eq!(b.player_hp_shown(), 350);
}
