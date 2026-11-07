#[test]
fn ordinary_trainer_prize_is_capped_once_without_truncating_the_message() {
    // Controlled wallet-boundary fixtures, separate from ordinary save runs.
    // Original FISHERMAN NOLAN: last mon GOLDEEN Lv33, class multiplier 9,
    // Cmd_getmoneyreward pays 4 * 33 * 9 = 1188. money.c:AddMoney caps the
    // wallet at 999999, while the battle message still names the full prize.
    for (wallet, expected) in [
        (3000, 4188),
        (998_810, 999_998),
        (998_811, 999_999),
        (998_812, 999_999),
        (999_999, 999_999),
    ] {
        let mut g = game_on("PalletTown", 12, 8);
        g.text_speed = 2;
        g.battle_anim = false;
        let mut mon = Mon::new(&g.pokedex, "SNORLAX", 100, &["POUND"]);
        mon.ot_id = g.trainer_id;
        mon.personality = 10000;
        g.party = vec![mon];
        g.money = wallet;
        g.start_trainer_battle("FISHERMAN_NOLAN");
        assert_eq!(g.battle.as_ref().unwrap().prize(), 1188);

        let mut announced_full_prize = false;
        let mut attacked = false;
        let initial_pp = g.battle.as_ref().unwrap().player.moves[0].1;
        for frame in 0..32_000 {
            let Some(battle) = &g.battle else { break };
            assert!(!battle.has_first_battle_tutorial());
            announced_full_prize |= battle.message.join(" ").contains("got ¥1188");
            attacked |= battle.player.moves[0].1 < initial_pp;
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        assert!(g.battle.is_none(), "ordinary battle must finish");
        assert!(attacked && announced_full_prize);
        assert_eq!(g.battle_outcome, crate::battle::BattleOutcome::Won.code());
        assert!(g.defeated_trainers.iter().any(|id| id == "FISHERMAN_NOLAN"));
        assert_eq!(g.money, expected, "wallet before battle: {wallet}");

        for _ in 0..120 {
            g.update(&InputState::new());
        }
        assert_eq!(
            g.money, expected,
            "field callbacks cannot pay the prize again"
        );
        let saved = g.to_save();
        let mut restored = FireRedGame::new("PalletTown").unwrap();
        restored.load_save(&saved);
        assert_eq!(
            restored.money, expected,
            "Continue retains the settled wallet"
        );
    }
}
