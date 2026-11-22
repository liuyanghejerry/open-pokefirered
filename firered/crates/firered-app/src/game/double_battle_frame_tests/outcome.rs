//! Declared party/wallet fixtures, followed by real Game battle input.
use super::*;

fn win_lia_luc(wallet: u32, coin: bool, expected_reward: u32, expected_wallet: u32) {
    let mut g = super::fixture(false, false);
    g.double_battle = None;
    g.party = ["MEWTWO", "ALAKAZAM"].map(|species| {
        let mut mon = Mon::new(&g.pokedex, species, 80, &["PSYCHIC"]);
        mon.ot_id = g.trainer_id;
        mon
    }).to_vec();
    if coin {
        g.party[0].held_item = Some("AMULET_COIN".into());
    }
    g.money = wallet;
    g.start_trainer_battle("SIS_AND_BRO_LIA_LUC");
    assert!(g.double_battle.is_some());
    let expected_text = format!("{} got ¥{expected_reward}\nfor winning!", g.player_name);
    let mut saw_reward = false;
    for frame in 0..24_000 {
        let Some(battle) = &g.double_battle else { break };
        let showing_prize = battle.studio_snapshot()["message"] == expected_text;
        if !saw_reward && !showing_prize {
            assert_eq!(g.money, wallet, "trainer speech precedes getmoneyreward");
        }
        if showing_prize {
            assert_eq!(g.money, expected_wallet, "wallet must be credited before printing the prize");
            saw_reward = true;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 && !party_transition_owns_input(battle) {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    assert!(g.double_battle.is_none(), "battle never returned to the field");
    assert_eq!(g.battle_outcome, crate::battle::BattleOutcome::Won.code());
    assert_eq!(g.money, expected_wallet);
    assert!(saw_reward, "the real winner page must quote the whole reward");
    assert!(g.defeated_trainers.iter().any(|id| id == "SIS_AND_BRO_LIA_LUC"));
    for _ in 0..120 {
        g.update(&InputState::new());
    }
    assert_eq!(g.money, expected_wallet, "field callbacks must not pay twice");
}

#[test]
fn game_double_prize_banks_the_original_reward_once() {
    win_lia_luc(1000, false, 240, 1240);
}

#[test]
fn game_double_prize_coin_stacks_with_the_double_battle_multiplier() {
    win_lia_luc(1000, true, 480, 1480);
}

#[test]
fn game_double_prize_caps_wallet_but_prints_full_reward() {
    // Original Cmd_getmoneyreward prints 240; AddMoney caps only the wallet.
    win_lia_luc(999_900, false, 240, 999_999);
}

#[test]
fn game_double_pay_day_pays_after_the_trainer_prize_and_before_return() {
    let mut g = super::fixture(false, false);
    g.double_battle = None;
    g.money = 1000;
    g.party = [("MEOWTH","PAY_DAY"),("ALAKAZAM","PSYCHIC")].map(|(species,name)| {
        let mut mon = Mon::new(&g.pokedex,species,80,&[name]);
        mon.ot_id = g.trainer_id;
        mon
    }).to_vec();
    g.party[0].held_item = Some("AMULET_COIN".into());
    g.start_trainer_battle("SIS_AND_BRO_LIA_LUC");
    let mut saw_prize = false;
    let mut bonus = None;
    for frame in 0..24_000 {
        let Some(battle) = &g.double_battle else { break; };
        let text = battle.studio_snapshot()["message"].as_str().unwrap_or_default().to_string();
        saw_prize |= text.contains("¥480\nfor winning!");
        if let Some((_, suffix)) = text.split_once("picked up\n¥") {
            let amount: u32 = suffix.trim_end_matches('!').parse().unwrap();
            assert!(saw_prize && amount >= 800 && amount % 800 == 0);
            assert_eq!(g.money, 1480 + amount, "trainer prize precedes Pay Day");
            bonus = Some(amount);
        }
        let mut input = InputState::new();
        if frame%2==0 && !party_transition_owns_input(battle) { input.press(GbButton::A); }
        g.update(&input);
    }
    assert!(g.double_battle.is_none());
    assert_eq!(g.money,1480+bonus.expect("regular doubles Pay Day page"));
    assert_eq!(g.party[0].held_item.as_deref(),Some("AMULET_COIN"));
}
