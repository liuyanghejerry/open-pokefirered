//! Party regression tests.

use super::*;

#[test]
fn single_rough_skin_replacements_wait_for_residual_faints() {
    let d=dex();let c=chart();
    let party=vec![Mon::new(&d,"SNORLAX",30,&["SPLASH"]),Mon::new(&d,"SNORLAX",30,&["SPLASH"])];
    let mut reserve=Mon::new(&d,"PIDGEY",30,&["SPLASH"]);reserve.hp=80;reserve.status=Some(StatusCondition::Poison);
    let mut b=Battle::new_trainer(&d,party,vec![Mon::new(&d,"PIDGEY",30,&["SCRATCH"]),reserve],"TESTER".into(),5);
    b.ai_flags=0;b.player.ability=Some("ROUGH_SKIN".into());b.enemy.ability=None;
    b.enemy.speed=250;b.player.speed=1;b.enemy_stages.accuracy=6;
    b.enemy.hp=1;b.enemy.max_hp=160;b.player.hp=200;b.player.max_hp=5000;b.player_status=StatusCondition::Poison;
    let steps=b.plan_turn(&d,&c,"SPLASH");
    assert_eq!(b.player.hp,0);assert_eq!(b.enemy.hp,80,"new reserve gets no poison residual this turn");
    assert!(!steps.iter().any(|s|matches!(s,Step::End(_))));
    let residual=steps.iter().position(|s|matches!(s,Step::Residual {is_player:true,..})).unwrap();
    let backup=steps.iter().position(|s|matches!(s,Step::AutoSwitchBackup {..})).unwrap();
    let send=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("TESTER sent out"))).unwrap();
    assert!(residual<backup && residual<send);assert_eq!(b.move_end_faints,[false;2]);
}

#[test]
fn single_fake_out_window_ticks_on_sleep_and_resets_after_manual_switch() {
    let d=dex();let c=chart();
    let party=vec![Mon::new(&d,"SNORLAX",30,&["SPLASH"]),Mon::new(&d,"SNORLAX",30,&["FAKE_OUT"])];
    let mut b=Battle::new(&d,party,"PIDGEY",30,5);
    b.enemy.moves=vec![("SPLASH".into(),40)];b.player_status=StatusCondition::Sleep(4);
    b.enemy.hp=5000;b.enemy.max_hp=5000;
    for count in [1,0] {b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player_first_turn,count);assert_eq!(b.enemy_first_turn,count);}
    b.pending_switch=Some(1);b.plan_turn(&d,&c,"SPLASH");
    assert_eq!(b.player.moves[0].0,"FAKE_OUT");assert_eq!(b.player_first_turn,2);
    for count in [1,0] {
        let hp=b.enemy.hp;let steps=b.plan_turn(&d,&c,"FAKE_OUT");assert_eq!(b.player_first_turn,count);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="But it failed!")),count==0);
        if count==1 {assert!(b.enemy.hp<hp);} else {assert_eq!(b.enemy.hp,hp);}
    }
}

/// M686: the move list's cursor is the ROM's two-bit grid cursor
/// (`PlayerHandleChooseMove`, battle_controller_player.c:511-564) — bit 0
/// the column, bit 1 the row, each direction accepted only while it stays
/// inside `gNumberOfMovesToChoose` and never wrapping.
#[test]
fn pp_display_uses_bonuses_and_single_switch_updates_rendered_window() {
    let d = dex();
    let c = chart();
    let mut lead = Mon::new(&d, "SMEARGLE", 40, &["TACKLE", "RECOVER", "SKETCH", "SPLASH"]);
    lead.pp_ups = [3, 1, 2, 3];
    lead.moves[0].1 = 48;
    let rows = summary_move_rows(Some(&lead));
    assert_eq!(rows.iter().map(|r| r.max_pp).collect::<Vec<_>>(), [56, 24, 1, 64]);
    assert_eq!(rows[0].cur_pp, 48);
    assert_eq!(move_window_info(&d, &lead).iter().map(|r| r.0).collect::<Vec<_>>(), [56, 24, 1, 64]);
    let mut reserve = Mon::new(&d, "SQUIRTLE", 40, &["SURF"]);
    reserve.pp_ups[0] = 2;
    reserve.moves[0].1 = 17;
    let mut b = Battle::new(&d, vec![lead, reserve], "MAGIKARP", 5, 0);
    settle_intro(&mut b, &d, &c);
    let framebuffer = || FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::rgb(0, 0, 0));
    for switched in [false, true] {
        if switched { b.try_switch_with(1, false).unwrap(); }
        b.phase = BattlePhase::MoveSelect;
        b.move_cursor = 0;
        let mut actual = framebuffer();
        b.draw(&mut actual);
        let mut expected = framebuffer();
        let caps = if switched { vec![(21, "TYPE_WATER".into())] }
            else { vec![(56, "TYPE_NORMAL".into()), (24, "TYPE_NORMAL".into()),
                (1, "TYPE_NORMAL".into()), (64, "TYPE_NORMAL".into())] };
        draw_move_list(&mut expected, &b.player.moves, &caps, 0);
        // Compare the PP/type window interior; its outside corner inherits the battle background.
        for y in 114..158 { for x in 162..238 {
            let i = (y * 240 + x) * 4;
            assert_eq!(&actual.data[i..i+4], &expected.data[i..i+4],
                "PP/type window after switch={switched} at {x},{y}");
        } }
    }
}

/// M686: a switch-in sends both menu cursors back to slot 0
/// (`PlayerHandleSwitchInAnim`, battle_controller_player.c:2099-2100).
#[test]
fn switch_in_clears_the_menu_cursors() {
    let d = dex();
    let party = vec![
        Mon::new(&d, "CHARMELEON", 30, &["SLASH", "EMBER", "GROWL"]),
        Mon::new(&d, "PIDGEY", 20, &["GUST"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEOT", 28, 5);
    b.cursor = 3;
    b.move_cursor = 2;
    b.try_switch_with(1, false).unwrap();
    assert_eq!(b.cursor, 0, "the action cursor restarts on FIGHT");
    assert_eq!(b.move_cursor, 0, "the move cursor restarts on slot 0");
}

/// M686: the faint auto-switch runs the same send-out as any other
/// switch-in, so it clears the cursors as well — otherwise a fresh mon
/// with fewer moves would open the list on a stale cursor and every A
/// press would be refused (`PlayerHandleSwitchInAnim`,
/// battle_controller_player.c:2099-2100).
#[test]
fn faint_auto_switch_clears_the_menu_cursors() {
    let d = dex();
    let party = vec![
        Mon::new(&d, "CHARMELEON", 30, &["SLASH", "EMBER", "GROWL"]),
        Mon::new(&d, "PIDGEY", 20, &["GUST"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEOT", 28, 5);
    b.party[0].hp = 0;
    b.cursor = 3;
    b.move_cursor = 2;
    b.script = vec![Step::AutoSwitchBackup { slot: 1 }];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.player.species, "PIDGEY", "the next healthy mon stepped out");
    assert_eq!(b.cursor, 0, "the action cursor restarts on FIGHT");
    assert_eq!(b.move_cursor, 0, "the move cursor restarts on slot 0");
}

#[test]
fn faint_auto_switch_preserves_spent_pp_and_consumed_item_in_original_slot() {
    let d = dex();
    let mut original = vec![Mon::new(&d, "ODDISH", 17, &["ABSORB"]),
                            Mon::new(&d, "RATICATE", 22, &["HYPER_FANG"])];
    original[0].held_item = Some("SITRUS_BERRY".into());
    let mut b = Battle::new(&d, original.clone(), "STARMIE", 21, 5);
    b.player.hp = 0;
    b.party[0].hp = 0;
    b.player.moves[0].1 = 13;
    b.player.held_item = None;
    b.script = vec![Step::AutoSwitchBackup { slot: 1 }];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.player.species, "RATICATE");
    assert_eq!(b.party[1].moves[0].1, 13);
    assert_eq!(b.party[1].held_item, None);
    let mut bag = b.bag.clone();
    b.finish(&mut original, &mut bag);
    assert_eq!(original[0].species, "ODDISH", "original party order survives");
    assert_eq!(original[0].hp, 0);
    assert_eq!(original[0].moves[0].1, 13, "fainting must not refill ABSORB");
    assert_eq!(original[0].held_item, None, "consumed berry must not return");
}

#[test]
fn faint_auto_switch_discards_transform_copy_but_keeps_permanent_pp() {
    let d = dex();
    let mut original = vec![Mon::new(&d, "DITTO", 17, &["TRANSFORM"]),
                            Mon::new(&d, "RATICATE", 22, &["HYPER_FANG"])];
    let mut b = Battle::new(&d, original.clone(), "STARMIE", 21, 5);
    b.party[0].hp = 0;
    b.party[0].moves[0].1 = 9;
    b.player.hp = 0;
    b.player.moves = vec![("ABSORB".into(), 1)];
    b.player_transformed = true;
    b.script = vec![Step::AutoSwitchBackup { slot: 1 }];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.party[1].moves, vec![("TRANSFORM".into(), 9)]);
    let mut bag = b.bag.clone();
    b.finish(&mut original, &mut bag);
    assert_eq!(original[0].moves, vec![("TRANSFORM".into(), 9)]);
}

#[test]
fn truant_switch_counter_resets_and_dead_battler_does_not_tick() {
    let d = dex();
    let mut b = test_battle(9);
    b.player.ability = Some("TRUANT".into());
    b.player_truant = false;
    b.switch_in_clear(true, false);
    assert!(b.player_truant, "every in-battle send-out initializes one");
    b.endturn_tables(&d, &mut Vec::new());
    assert!(!b.player_truant, "voluntary entry gets the current turn's end pass");
    b.player.hp = 0;
    b.endturn_tables(&d, &mut Vec::new());
    assert!(!b.player_truant, "fainted battlers do not tick");
    b.enemy.ability = Some("TRUANT".into());
    b.enemy_truant = true;
    b.enemy_truant_late_entry = true;
    b.endturn_tables(&d, &mut Vec::new());
    assert!(b.enemy_truant, "early planned faint replacement represents post-residual entry");
    b.endturn_tables(&d, &mut Vec::new());
    assert!(!b.enemy_truant, "the next complete turn advances normally");
}

#[test]
fn truant_pending_single_switch_allows_next_action() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "MAGIKARP", 40, &["SPLASH"]), Mon::new(&d, "SLAKING", 40, &["SPLASH"])];
    let mut b = Battle::new(&d, party, "MAGIKARP", 40, 9);
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.pending_switch = Some(1);
    b.plan_turn(&d, &c, "STRUGGLE");
    assert_eq!(b.player.species, "SLAKING");
    assert!(!b.player_truant);
    let pp = b.player.moves[0].1;
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.player.moves[0].1, pp - 1);
    assert!(!steps.iter().any(|s| matches!(s, Step::Immobile { is_player: true, reason: "is loafing around" })));
}

/// Battle menu POKéMON entry: switch to a party backup via the
/// SwitchMenu (FIGHT/BAG/POKéMON/RUN).
#[test]
fn menu_switch_replaces_active() {
    let d = dex();
    let c = chart();
    let mut party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH"])];
    party.push(Mon::new(&d, "PIDGEOT", 28, &["GUST"]));
    let mut b = Battle::new(&d, party, "RATTATA", 5, 3);
    settle_intro(&mut b, &d, &c);
    for _ in 0..2 {
        let mut inp = InputState::new();
        inp.begin_frame();
        inp.press(GbButton::Down);
        b.update(&d, &c, &inp);
    }
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    // Wait for the native party callback, then choose SHIFT on the lead.
    assert!(matches!(b.phase, BattlePhase::SwitchMenu));
    crate::battle::party::tests::wait(&mut b, &d, &c, |b|
        b.single_party_debug().unwrap()["phase"] == "Picking");
    assert_eq!(b.debug_switch_cursor(), 0, "the cursor opens on the lead");
    crate::battle::party::tests::tap(&mut b, &d, &c, GbButton::A);
    crate::battle::party::tests::tap(&mut b, &d, &c, GbButton::A);
    assert!(
        b.debug_switch_msg()
            .is_some_and(|m| m.contains("is already")),
        "the lead is refused: {:?}",
        b.debug_switch_msg()
    );
    assert_eq!(b.debug_player_species(), "CHARMELEON", "still the lead");
    crate::battle::party::tests::wait(&mut b, &d, &c, |b|
        b.single_party_debug().unwrap()["video"]["menus"]["printer"]["waiting_new_ab"] == true);
    crate::battle::party::tests::tap(&mut b, &d, &c, GbButton::B);
    crate::battle::party::tests::wait(&mut b, &d, &c, |b|
        b.single_party_debug().unwrap()["refusal"] == false);
    crate::battle::party::tests::choose(&mut b, &d, &c, 1);
    assert_eq!(b.debug_player_species(),"CHARMELEON","selection does not run switch handler");
    single_test_tick_until(&mut b,&d,&c,|b|b.player.species=="PIDGEOT");
    assert_eq!(b.debug_player_species(), "PIDGEOT", "backup switched in");
    assert_eq!(b.debug_party_count(), 2);
}

/// M440: the switch picker is the party screen (PARTY_LAYOUT_SINGLE) —
/// it replaces the battle view, and the cursor's box carries the ROM's
/// "current selection" bank.
#[test]
fn switch_menu_draws_the_party_screen() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let party = vec![
        Mon::new(&d, "CHARMELEON", 30, &["SLASH"]),
        Mon::new(&d, "PIDGEOT", 28, &["GUST"]),
    ];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 3);
    b.phase = BattlePhase::SwitchMenu;
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::BLACK,
    );
    b.draw(&mut fb);
    let px = |x: usize, y: usize| {
        let o = (y * SCREEN_W as usize + x) * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    };
    // Slot 0's box is the left column's (8, 24); the selection bank's
    // nibble-5 colour marks the cursor.
    let sel = firered_data::party_menu::colour(7 * 16 + 5);
    let cursor_px = (24..80)
        .flat_map(|y| (8..88).map(move |x| (x, y)))
        .filter(|(x, y)| px(*x, *y) == sel)
        .count();
    assert!(cursor_px > 500, "the party screen drew ({cursor_px} px)");
    // The bench row (96, 8) keeps the default bank.
    let base = firered_data::party_menu::colour(3 * 16 + 5);
    let row_px = (8..32)
        .flat_map(|y| (96..240).map(move |x| (x, y)))
        .filter(|(x, y)| px(*x, *y) == base)
        .count();
    assert!(row_px > 500, "the bench row kept bank 3 ({row_px} px)");
}

/// M440: the party screen's cursor follows the single layout's rules:
/// down walks slot 0..5 and then the CANCEL button, up walks back, and
/// left/right jump between the current mon's box (slot 0) and the row the
/// cursor came from (UpdatePartySelectionSingleLayout).
#[test]
fn switch_menu_cursor_walks_the_single_layout() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "CHARMELEON", 30, &["SLASH"]),
        Mon::new(&d, "PIDGEOT", 28, &["GUST"]),
        Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
        Mon::new(&d, "ODDISH", 18, &["ABSORB"]),
    ];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 3);
    b.phase = BattlePhase::SwitchMenu;
    let tap = |b: &mut Battle, btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update(&d, &c, &i);
    };
    tap(&mut b, GbButton::Down);
    assert_eq!(b.debug_switch_cursor(), 1);
    tap(&mut b, GbButton::Down);
    tap(&mut b, GbButton::Down);
    assert_eq!(b.debug_switch_cursor(), 3, "slot 3 is the last mon");
    tap(&mut b, GbButton::Down);
    assert_eq!(b.debug_switch_cursor(), 6, "the CANCEL button ends the walk");
    tap(&mut b, GbButton::Up);
    assert_eq!(b.debug_switch_cursor(), 3, "up returns to the last slot");
    tap(&mut b, GbButton::Left);
    assert_eq!(b.debug_switch_cursor(), 0, "left jumps to the lead's box");
    tap(&mut b, GbButton::Right);
    assert_eq!(b.debug_switch_cursor(), 3, "right returns to the last row");
}

/// The switch screen's A sends the picked mon in: POKéMON -> Down -> A
/// must leave the screen and the picked mon must come out. The screen is
/// drawn and navigated by the harness too (M591 added the regression
/// while checking the mid-battle switch): a stall here parks the cursor
/// on a row while every A press does nothing.
#[test]
fn switch_menu_a_sends_the_picked_mon_in() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "CHARMELEON", 30, &["SLASH"]),
        Mon::new(&d, "ODDISH", 18, &["ABSORB"]),
    ];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 3);
    b.enemy.max_hp = 400;
    b.enemy.hp = 400;
    b.phase = BattlePhase::SwitchMenu;
    let tap = |b: &mut Battle, btn: GbButton| {
        let mut i = InputState::new();
        i.begin_frame();
        i.press(btn);
        b.update(&d, &c, &i);
    };
    tap(&mut b, GbButton::Down);
    assert_eq!(b.debug_switch_cursor(), 1, "the ODDISH's row");
    tap(&mut b, GbButton::A);
    assert_ne!(b.debug_phase(), "switch", "A leaves the switch screen");
    // Wait for the real text, recall and sendout controllers, then the
    // remaining action. Selecting a row no longer installs it immediately.
    single_test_tick_until(&mut b, &d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "ODDISH", "the picked mon is out");
}

/// M711：进场能力的台词是**动作菜单之前**的一页框（
/// `BattleScript_IntimidateActivates`，data/battle_scripts_1.s:3985-4002），
/// 用原作自己的句子：`sText_PkmnCutsAttackWith` =
/// "{attacker} {ABILITY}\ncut {target} ATTACK!"（src/battle_message.c:276），
/// 两个名字各带 wild/foe 前缀。
#[test]
fn the_switch_in_ability_line_is_a_box_before_the_menu() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "TAUROS", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    assert_eq!(b.player.ability.as_deref(), Some("INTIMIDATE"));
    let mut a = InputState::new();
    let mut seen: Vec<Vec<String>> = Vec::new();
    for _ in 0..(2 * (SEND_OUT_LEN as usize + 140) + 80) {
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if seen.last() != Some(&b.message) {
            seen.push(b.message.clone());
        }
    }
    assert!(matches!(b.phase, BattlePhase::Menu), "the menu came up");
    assert!(
        seen.iter().any(|m| m
            == &vec![
                "TAUROS's INTIMIDATE".to_string(),
                "cut Wild PIDGEY's ATTACK!".to_string(),
            ]),
        "the intimidate box is up before the menu: {seen:?}"
    );
}

/// M547: the battle's PP is written back to the party record, but a
/// MIMIC copy is not — the ROM writes `gBattleMons`' slot and discards the
/// battle mon at the end, so the party keeps its own MIMIC slot and the PP
/// that slot had (`Cmd_ppreduce` → `SetMonData(MON_DATA_PP1 + n)`,
/// battle_script_commands.c:1147-1162, battle_controller_player.c:1933-1937).
#[test]
fn a_mimic_copy_does_not_reach_the_party() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIMIC", "TACKLE"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.moves = vec![("GROWL".into(), 30), ("GUST".into(), 20)];
    b.enemy_last_move = Some("GUST".into());
    b.player.speed = 200; b.enemy.speed = 1; // consume prior LastMove before target sleeping MoveEnd invalidates it
    b.plan_turn(&d, &c, "MIMIC");
    assert_eq!(b.player.moves[0].0, "GUST", "the copy landed in battle");
    let mut party = party;
    let mut bag = firered_data::Bag::default();
    b.finish(&mut party, &mut bag);
    assert_eq!(party[0].moves[0].0, "MIMIC", "the party keeps its own slot");
    assert_ne!(party[0].moves[0].1, 5, "the copy's 5 PP did not leak");
    assert!(
        party[0].moves[0].1 >= 9,
        "and the slot's own PP stands ({})",
        party[0].moves[0].1
    );
}

/// M547: a switched-out mon keeps the PP it spent (the party row is the
/// battle's own record in the ROM) — the port copies it out with HP and
/// status when the mon leaves the field.
#[test]
fn switching_out_keeps_the_spent_pp() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "CHARMANDER", 20, &["SCRATCH"]),
        Mon::new(&d, "SQUIRTLE", 20, &["TACKLE"]),
    ];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    settle_intro(&mut b, &d, &c);
    let before = b.player.moves[0].1;
    b.player.moves[0].1 -= 1; // one move spent
    b.try_switch_with(1, false).expect("the swap lands");
    assert_eq!(
        b.party[1].moves[0].1,
        before - 1,
        "the outgoing mon's row kept the spent PP"
    );
}

/// SPIKES: one layer the player laid — the foe's switch-ins (faint backup
/// and ROAR forced switch) take the layer's 1/8 max HP bill.
#[test]
fn spikes_prick_switch_ins() {
    let d = dex();
    let c = chart();
    // Lay spikes, then force a trainer switch: the new enemy is pricked.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SPIKES", "ROAR"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    b.admit_test_enemy(Mon::new(&d, "RATTATA", 10, &["TACKLE"]));
    let _steps = b.plan_turn(&d, &c, "SPIKES");
    assert!(b.player_spikes > 0, "spikes laid");
    let _steps = b.plan_turn(&d, &c, "ROAR");
    assert_eq!(b.enemy.hp, b.enemy.max_hp - (b.enemy.max_hp / 8).max(1), "switch-in pricked");
    // Faint-order switch-in also gets pricked.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 5;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.admit_test_enemy(Mon::new(&d, "RATTATA", 10, &["TACKLE"]));
    b.player_spikes = 1;
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.enemy.hp, b.enemy.max_hp - (b.enemy.max_hp / 8).max(1), "faint switch-in pricked");
}

/// The bill's gate (Cmd_switchineffects, src/battle_script_commands.c:
/// 4971-4975): a switch-in that floats over the layers takes nothing, and
/// the ROM prints no line at all for it — while a grounded mon over the
/// same three layers loses a quarter.
#[test]
fn spikes_skip_a_floating_switch_in_without_a_line() {
    let d = dex();
    let c = chart();
    let prick = |species: &str, ability: Option<&str>, layers: u8| -> (u16, bool) {
        let mut party = vec![Mon::new(&d, "CHARMANDER", 30, &["TACKLE"])];
        party.push(Mon::new(&d, species, 30, &["TACKLE"]));
        if let Some(a) = ability {
            party[1].ability = Some(a.to_string());
        }
        let max = party[1].max_hp;
        let mut b = Battle::new(&d, party, "RATTATA", 30, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_spikes = layers;
        b.player.hp = 1;
        let steps = b.plan_turn(&d, &c, "TACKLE");
        (
            max - b.party[1].hp,
            steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.ends_with("is hurt by SPIKES!"))),
        )
    };
    assert_eq!(prick("PIDGEY", None, 3), (0, false), "a Flying-type floats over, silently");
    assert_eq!(prick("GEODUDE", Some("LEVITATE"), 3), (0, false), "LEVITATE floats over too");
    let geodude = Mon::new(&d, "GEODUDE", 30, &["TACKLE"]);
    assert_eq!(
        prick("GEODUDE", None, 3),
        ((geodude.max_hp / 4).max(1), true),
        "a grounded mon over three layers loses a quarter"
    );
}

/// try_switch: the active-switch API swaps the lead with a healthy
/// bench mon, resets combat state and sheds the outgoing locks.
#[test]
fn try_switch_api() {
    let d = dex();
    let _c = chart();
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
        Mon::new(&d, "PIDGEY", 20, &["GUST"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    // Coat the lead with drains and locks, then switch.
    b.player_stages.attack = 3;
    b.player_trapped = 4;
    b.player_seeded = true;
    b.player_perish = 2;
    b.player_uproar = 1;
    b.player_encore = Some(("TACKLE".into(), 2));
    b.player_cursed = true;
    let r = b.try_switch(1);
    assert!(r.is_ok(), "switch ok: {r:?}");
    assert_eq!(b.player.species, "PIDGEY", "bench mon out");
    assert_eq!(b.player_stages.attack, 0, "stages reset");
    assert_eq!(b.player_trapped, 0, "bind cleared");
    assert!(!b.player_seeded, "seed cleared");
    assert_eq!(b.player_perish, 0, "perish cleared");
    assert_eq!(b.player_uproar, 0, "uproar cleared");
    assert!(b.player_encore.is_none(), "encore cleared");
    // Errors: slot 0 (current), fainted bench, out of range.
    assert!(b.try_switch(0).is_err(), "slot 0 rejected");
    assert!(b.try_switch(7).is_err(), "out of range rejected");
    b.party[1].hp = 0;
    assert!(b.try_switch(1).is_err(), "fainted bench rejected");
}

/// BATON_PASS carries exactly the ROM's whitelist (`SwitchInClearSetData`,
/// src/battle_main.c:2362-2376 + :2387-2392): stat stages, confusion,
/// FOCUS_ENERGY, SUBSTITUTE, escape prevention and cursed on `status2`,
/// leech seed / always-hits / perish song / rooted / the two sports on
/// `statuses3` — while WRAPPED, ENCORE, STOCKPILE and the rest go.
#[test]
fn baton_pass_keeps_buffs() {
    let d = dex();
    let _c = chart();
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
        Mon::new(&d, "PIDGEY", 20, &["GUST"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_stages.attack = 2;
    b.player_seeded = true;
    b.player_perish = 2;
    b.player_encore = Some(("TACKLE".into(), 2));
    b.player_trapped = 3;
    b.player_sub = 25;
    b.player_focus = true;
    b.player_cursed = true;
    b.player_ingrain = true;
    b.player_locked = true;
    b.player_stockpile = 2;
    b.player_nightmare = true;
    b.player_confusion = 3;
    // Baton swap: the whitelist rides along, everything else is shed.
    b.try_switch_with(1, true).unwrap();
    assert_eq!(b.player_stages.attack, 2, "stages passed");
    assert!(b.player_seeded, "leech seed passed");
    assert_eq!(b.player_perish, 2, "the perish counter passed");
    assert_eq!(b.player_sub, 25, "the substitute passed");
    assert!(b.player_focus, "focus energy passed");
    assert!(b.player_cursed, "curse passed");
    assert!(b.player_ingrain, "rooted passed");
    assert!(b.player_locked, "escape prevention passed");
    assert!(
        (b.player_confusion > 0),
        "confusion passed, got {:?}",
        b.player_status
    );
    assert_eq!(b.player_trapped, 0, "bind is not passed");
    assert!(b.player_encore.is_none(), "encore not passed");
    assert_eq!(b.player_stockpile, 0, "stockpile not passed");
    assert!(!b.player_nightmare, "nightmare not passed");
}

/// A switch-in clears the whole volatile set (`SwitchInClearSetData`,
/// src/battle_main.c:2329-2441): the ENCORE-through-switch case the old
/// reset list missed, plus the incoming mon's own primary status coming
/// up off its party row (`switchindataupdate`,
/// data/battle_scripts_1.s:2874-2884).
#[test]
fn a_switch_in_clears_the_volatile_set() {
    let d = dex();
    let c = chart();
    let party = || {
        vec![
            Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
            Mon::new(&d, "PIDGEY", 20, &["GUST"]),
        ]
    };
    let mut b = Battle::new(&d, party(), "ODDISH", 20, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(9);
    b.player.speed = 200;
    // The lead wears one of each volatile the ROM's list names.
    b.player_encore = Some(("TACKLE".into(), 3));
    b.player_disabled = Some(("GUST".into(), 3));
    b.player_taunted = 3;
    b.player_tormented = true;
    b.player_sub = 40;
    b.player_ingrain = true;
    b.player_nightmare = true;
    b.player_stockpile = 2;
    b.player_love = 2;
    b.player_focus = true;
    b.player_cursed = true;
    b.player_locked = true;
    b.player_imprison = true;
    b.player_destiny = true;
    b.player_grudge = true;
    b.player_chargeup = Some("SOLAR_BEAM".into());
    b.player_last_move = Some("TACKLE".into());
    b.bide_phase = 1;
    b.try_switch(1).expect("the swap lands");
    assert!(b.player_encore.is_none(), "ENCORE is shed");
    assert!(b.player_disabled.is_none(), "DISABLE is shed");
    assert_eq!(b.player_taunted, 0, "TAUNT is shed");
    assert!(!b.player_tormented, "TORMENT is shed");
    assert_eq!(b.player_sub, 0, "SUBSTITUTE is shed");
    assert!(!b.player_ingrain, "INGRAIN is shed");
    assert!(!b.player_nightmare, "NIGHTMARE is shed");
    assert_eq!(b.player_stockpile, 0, "STOCKPILE is shed");
    assert_eq!(b.player_love, 0, "infatuation is shed");
    assert!(!b.player_focus, "FOCUS_ENERGY is shed");
    assert!(!b.player_cursed, "CURSE is shed");
    assert!(!b.player_locked, "escape prevention is shed");
    assert!(!b.player_imprison, "IMPRISON is shed");
    assert!(!b.player_destiny, "DESTINY_BOND is shed");
    assert!(!b.player_grudge, "GRUDGE is shed");
    assert!(b.player_chargeup.is_none(), "the charge is shed");
    assert!(b.player_last_move.is_none(), "gLastMoves is MOVE_NONE");
    assert_eq!(b.bide_phase, 0, "BIDE is shed");
    // …so the successor is not dragged into the old ENCORE's move, which
    // it never knew.
    b.player.moves = vec![("GUST".to_string(), 20)];
    let steps = b.plan_turn(&d, &c, "GUST");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "GUST")),
        "the fresh mon picks its own move"
    );
    // A poisoned mon that switches out and back keeps its poison.
    let mut b = Battle::new(&d, party(), "ODDISH", 20, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(9);
    b.player_status = StatusCondition::Poison;
    b.try_switch(1).expect("out");
    assert_eq!(b.player_status, StatusCondition::None, "the fresh mon is healthy");
    assert_eq!(b.party[1].status, Some(StatusCondition::Poison), "the poison stayed on the row");
    b.try_switch(1).expect("back in");
    assert_eq!(b.player_status, StatusCondition::Poison, "…and comes back up with it");
}

/// The foe's own switch-in runs the same clear, and the mon that steps
/// out keeps its primary status on the party row — a poisoned foe that
/// comes back is still poisoned.
#[test]
fn an_enemy_switch_keeps_the_status_and_sheds_the_volatiles() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 30, &["GROWL"])];
    let bench = vec![
        Mon::new(&d, "ODDISH", 28, &["TACKLE"]),
        Mon::new(&d, "SQUIRTLE", 28, &["WATER_GUN"]),
    ];
    let mut b = Battle::new_trainer(&d, party, bench, "TESTER".into(), 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Poison;
    b.enemy_encore = Some(("TACKLE".into(), 3));
    b.enemy_taunted = 3;
    b.enemy_sub = 30;
    b.enemy_last_move = Some("TACKLE".into());
    b.enemy_perish = 1; // ShouldSwitchIfPerishSong drags the mon out
    b.plan_turn(&d, &c, "GROWL");
    assert!(
        b.enemy_queue
            .iter()
            .any(|m| m.status == Some(StatusCondition::Poison)),
        "the outgoing mon kept its poison on the row: {:?}",
        b.enemy_queue.iter().map(|m| (&m.species, m.status)).collect::<Vec<_>>()
    );
    assert_eq!(b.enemy_status, StatusCondition::None, "the fresh mon is healthy");
    assert!(b.enemy_encore.is_none(), "the successor is not encored");
    assert_eq!(b.enemy_taunted, 0, "…nor taunted");
    assert_eq!(b.enemy_sub, 0, "…nor behind the old substitute");
    assert!(b.enemy_last_move.is_none(), "…and its gLastMoves is MOVE_NONE");
}

/// PURSUIT on a switch turn: the foe's chosen pursuit strikes the
/// outgoing mon ×2 before the fresh one steps out.
#[test]
fn pursuit_hits_outgoing_switch() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
        Mon::new(&d, "PIDGEY", 20, &["GUST"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("PURSUIT".into(), 5)];
    b.pending_switch = Some(1);
    // The pre-spread pursuit base against the OUTGOING defender
    // (plan_turn swaps the defender out mid-resolution, and each hit
    // rolls its own 85-100% spread).
    let mv = d.move_("PURSUIT").unwrap();
    let pre = calc_damage_ctx(&d, &c, &b.enemy, &StatStages::default(), StatusCondition::None,
                              &b.player, &StatStages::default(), mv).0;
    let steps = b.plan_turn(&d, &c, "STRUGGLE");
    let dmg = steps.iter().find_map(|st| match st {
        Step::Attack { attacker_is_player, move_name, damage, .. } if !attacker_is_player && move_name == "PURSUIT" => Some(*damage),
        _ => None,
    }).unwrap_or(0);
    assert!(dmg > 0, "pursuit lands");
    assert_within_spread(dmg as u32, pre as u32 * 2, "pursuit doubles on a switch");
    // The switch completes with the fresh mon out.
    assert_eq!(b.player.species, "PIDGEY", "fresh mon out");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.starts_with("Go, "))), "go message");
}

/// A voluntary (battle-menu) switch-in pays for the spikes it landed on:
/// the switch script runs `switchineffects BS_ATTACKER` right after
/// `STRINGID_SWITCHINMON` (data/battle_scripts_1.s:1696-1708). The menu
/// path used to ignore the layers completely.
#[test]
fn a_voluntary_switch_in_pays_for_the_spikes() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
        Mon::new(&d, "MANKEY", 20, &["SCRATCH"]),
    ];
    let mut b = Battle::new(&d, party, "RATTATA", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("GROWL".into(), 5)]; // no damage, so the bill is the only hit
    b.enemy_spikes = 3;
    b.pending_switch = Some(1);
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player.species, "MANKEY", "the fresh mon is out");
    let go = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.starts_with("Go, ")))
        .expect("the send-out line");
    let hurt = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.contains("hurt by SPIKES")))
        .expect("the bill");
    assert!(go < hurt, "the bill follows the send-out ({go} < {hurt})");
    assert_eq!(
        b.player.hp,
        b.player.max_hp - (b.player.max_hp / 4).max(1),
        "three layers take maxHP / ((5 - 3) * 2)"
    );
    assert_eq!(b.party[0].hp, b.player.hp, "and the party row agrees");
}

/// INTIMIDATE rides `ABILITYEFFECT_ON_SWITCHIN` (battle_util.c:1748): a
/// voluntary switch-in fires the *fresh* mon's own. When the spikes claim
/// the switch-in, `Cmd_switchineffects` never reaches that branch
/// (battle_script_commands.c:5014-5016 is the `else`), so it doesn't run.
#[test]
fn a_voluntary_switch_in_fires_intimidate_unless_spikes_claim_it() {
    let d = dex();
    let c = chart();
    let build = |spikes: u8| {
        let mut party = vec![
            Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
            Mon::new(&d, "GROWLITHE", 20, &["BITE"]),
        ];
        party[1].ability = Some("INTIMIDATE".into());
        let mut b = Battle::new(&d, party, "RATTATA", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy.moves = vec![("GROWL".into(), 5)];
        b.enemy_spikes = spikes;
        b.pending_switch = Some(1);
        b
    };
    let mut b = build(0);
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player.species, "GROWLITHE", "the fresh mon is out");
    assert_eq!(b.enemy_stages.attack, -1, "its INTIMIDATE lands");
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("INTIMIDATE"))),
        "and it says so"
    );

    let mut b = build(1);
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.enemy_stages.attack, 0, "the spikes claimed the switch-in");
    assert!(
        !steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("INTIMIDATE"))),
        "so the ability never runs"
    );
}

/// Each healthy member uses its own base Attack and level, before the
/// independent critical multiplier and random damage roll.
#[test]
fn beat_up_sums_party() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["BEAT_UP"]),
        Mon::new(&d, "RATTATA", 10, &["TACKLE"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "BEAT_UP");
    let hits: Vec<_> = steps.iter().filter_map(|st| match st {
        Step::MultiAttack { move_name, damage, .. } if move_name == "BEAT_UP" => Some(*damage as u32),
        _ => None,
    }).collect();
    assert_eq!(hits.len(), 2);
    let dmg: u32 = hits.iter().sum();
    assert_eq!(u32::from(500 - b.enemy.hp), dmg);
    for (hit, base) in hits.iter().zip([9u32, 3]) {
        assert!((base * 85 / 100..=base).contains(hit) || (2 * base * 85 / 100..=2 * base).contains(hit));
    }
    // Fainted members do not strike.
    b.party[1].hp = 0;
    let hp_before = b.enemy.hp;
    let second = b.plan_turn(&d, &c, "BEAT_UP");
    let hits: Vec<_> = second.iter().filter_map(|s| match s {
        Step::MultiAttack { move_name, damage, .. } if move_name == "BEAT_UP" => Some(*damage),
        _ => None,
    }).collect();
    assert_eq!(hits, [hp_before - b.enemy.hp], "the fainted member is skipped");
}

/// NATURAL_CURE: when a mon is withdrawn (faint backup swap) it sheds
/// its status before leaving the field.
#[test]
fn natural_cure_on_switch_out() {
    let d = dex();
    let c = chart();
    let mut party = vec![Mon::new(&d, "CHANSEY", 30, &["TACKLE"])];
    party.push(Mon::new(&d, "PIDGEY", 20, &["TACKLE"]));
    let mut b = Battle::new(&d, party, "RATTATA", 5, 7);
    b.player_status = StatusCondition::Poison;
    b.party[0].status = Some(StatusCondition::Poison);
    b.player.hp = 0;
    // Drive the auto-switch script directly (apply-step path).
    b.script = vec![Step::AutoSwitchBackup { slot: 1 }];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text(); // enter the declared step before its presentation ticks
    single_test_tick_until(&mut b, &d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    // The outgoing CHANSEY shed its poison; the backup PIDGEY is out.
    assert_eq!(b.debug_player_species(), "PIDGEY", "backup out");
    let chansey = b.party.iter().find(|m| m.species == "CHANSEY").unwrap();
    assert_eq!(chansey.status, None, "chi: natural cure shed");
}

/// The auto-switch path shares the switch script's tail: the fresh mon's own
/// ON_SWITCHIN ability fires (INTIMIDATE drops the foe's ATTACK) — unless
/// the spikes claimed the switch-in (`Cmd_switchineffects`,
/// battle_script_commands.c:4968-5016).
#[test]
fn the_auto_switch_fires_intimidate_unless_spikes_claim_it() {
    let d = dex();
    let c = chart();
    let drive = |spikes: u8| {
        let mut party = vec![Mon::new(&d, "CHANSEY", 30, &["TACKLE"])];
        party.push(Mon::new(&d, "GROWLITHE", 20, &["BITE"]));
        party[1].ability = Some("INTIMIDATE".into());
        let mut b = Battle::new(&d, party, "RATTATA", 5, 7);
        b.player.hp = 0;
        b.enemy_spikes = spikes;
        b.script = vec![Step::AutoSwitchBackup { slot: 1 }];
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
        single_test_tick_until(&mut b, &d, &c, |b| matches!(b.phase, BattlePhase::Menu));
        b
    };
    let b = drive(0);
    assert_eq!(b.debug_player_species(), "GROWLITHE", "the backup is out");
    assert_eq!(b.enemy_stages.attack, -1, "its INTIMIDATE lands");
    let b = drive(1);
    assert_eq!(b.debug_player_species(), "GROWLITHE", "the backup is out");
    assert_eq!(b.enemy_stages.attack, 0, "and the spikes silence it");
}

/// M945: the plan picks the replacement and bills it, and the step now
/// carries that slot — `Cmd_switchineffects` bills the mon it sends out
/// (battle_script_commands.c:4961-5000) — so the bill's line and the
/// send-out can no longer name different mons. The walk
/// `tryfaintmon_spikes` runs (data/battle_scripts_1.s:3341-3390) means the
/// step carries the *survivor* of that bill. The display still guards a
/// slot that is already down (a stale or hand-written step): it falls back
/// to the next standing mon instead of putting a 0 HP mon on the field.
#[test]
fn auto_switch_backup_carries_the_planned_slot() {
    let d = dex();
    let c = chart();
    // The lead sacrifices itself (MEMENTO) with the first standing backup
    // at 1 HP and a layer of spikes down: the bill takes that mon to 0 HP,
    // so the plan's walk hands the send-out to the next standing one.
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["MEMENTO"]),
        Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
        Mon::new(&d, "GEODUDE", 10, &["TACKLE"]),
    ];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.enemy_spikes = 1;
    b.party[1].hp = 1;
    let steps = b.plan_turn(&d, &c, "MEMENTO");
    let slot = steps
        .iter()
        .find_map(|s| match s {
            Step::AutoSwitchBackup { slot } => Some(*slot),
            _ => None,
        })
        .expect("the plan pins the backup it picked");
    let billed = steps
        .iter()
        .filter_map(|s| match s {
            Step::ShowText(t) => t.strip_suffix(" is hurt by SPIKES!").map(|n| n.to_string()),
            _ => None,
        })
        .last()
        .expect("the standing backup pays for the spikes");
    assert_eq!(slot, 2, "the first standing mon died on its bill, so the walk moved on");
    assert_eq!(billed, b.party[slot].display_name(), "the last bill names the slot the plan pinned");
    assert_eq!(b.party[1].hp, 0, "the bill took the first standing mon down");
    assert!(b.party[slot].hp > 0, "and the mon the step sends out is standing");
    // The walker the bill took is announced before the send-out: the
    // player's side runs the same `tryfaintmon BS_FAINTED` beat the foe's
    // walk does (data/battle_scripts_1.s:3376-3384).
    let switch_at = steps
        .iter()
        .position(|s| matches!(s, Step::AutoSwitchBackup { .. }))
        .expect("the send-out step");
    assert_walker_faints_where_it_drops(
        &steps,
        b.party[1].display_name(),
        b.party[1].species.as_str(),
        switch_at,
    );
    // Handing the display a step whose slot died — the plan's own walk never
    // produces one, so this pins the handler's safety net.
    b.script = vec![Step::AutoSwitchBackup { slot: 1 }];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.debug_player_species(), "GEODUDE", "a pick the bill killed falls back");
    // The display follows the carried slot instead of re-deriving one. The
    // script here is hand-written (the plan's own rule would pick slot 1):
    // slot 2 is the one sent out, where the old handler sent RATTATA.
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 9);
    b.party[0].hp = 0;
    b.script = vec![Step::AutoSwitchBackup { slot: 2 }];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.debug_player_species(), "GEODUDE", "the plan's slot is the one sent out");
    // A slot the party no longer has (a stale step) falls back to the old
    // rule instead of panicking.
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.party[0].hp = 0;
    b.script = vec![Step::AutoSwitchBackup { slot: 9 }];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.debug_player_species(), "RATTATA", "a stale slot falls back");
}

/// The forced switch (`Cmd_forcerandomswitch`) is the other site that bills
/// the foe's incoming mon: ROAR's replacement steps in over the player's
/// layers and the same walk runs when its bill kills it.
#[test]
fn roar_spikes_replacement_can_recall_the_original_lead() {
    let d = dex();
    let c = chart();
    let queue = vec![
        Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
        Mon::new(&d, "GEODUDE", 20, &["TACKLE"]),
    ];
    let first_bill = (queue[0].max_hp / 4).max(1);
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["ROAR"])], "PIDGEY", 22, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    b.player_spikes = 3;
    b.admit_test_enemy_bench(queue.clone());
    b.enemy_queue[0].hp = first_bill;
    let steps = b.plan_turn(&d, &c, "ROAR");
    let hurt: Vec<(usize, String)> = steps
        .iter()
        .enumerate()
        .filter_map(|(n, s)| match s {
            Step::ShowText(t) => t
                .strip_suffix(" is hurt by SPIKES!")
                .map(|name| (n, name.to_string())),
            _ => None,
        })
        .collect();
    assert_eq!(
        hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
        vec!["Foe RATTATA"],
        "Rattata faints on entry; the original slot0 Pidgey is still eligible and is immune to Spikes"
    );
    let sent_out = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.ends_with("sent out PIDGEY!")))
        .expect("the survivor is the one sent out");
    assert!(
        hurt[0].0 < sent_out,
        "the doomed mon's line prints before the AI-selected survivor returns"
    );
    assert_eq!((b.enemy_slot,b.enemy.species.as_str()), (0,"PIDGEY"), "native C's fixed-slot damage tie selects the recalled original lead");
    assert_eq!(b.enemy.hp, 500, "the flying survivor pays no Spikes bill");
    assert_eq!(b.enemy_queue_slots,vec![2]);
    assert_eq!(b.enemy_queue[0].species,"GEODUDE");
    assert_eq!(b.enemy_queue[0].hp,queue[1].hp,"the unselected bench member is untouched");
    // The killed replacement is announced off its own step, never off the
    // active battler (`Step::Faint` would name PIDGEY, the mon that took
    // its place).
    let rat_beat = steps
        .iter()
        .position(|s| matches!(s, Step::ExpBar { text: Some(t), .. }
            if t == "SNORLAX gained\n243 EXP. Points!"))
        .expect("the kill's getexp reaches the party");
    assert_walker_faints_where_it_drops(&steps, "Foe RATTATA", "RATTATA", rat_beat);
    assert!(
        !steps.iter().any(|s| matches!(s, Step::Faint { .. })),
        "no active-battler faint step is spent on a mon the field never showed"
    );
    assert_eq!(
        steps.iter().filter(|s| matches!(s, Step::FaintNamed { .. })).count(),
        1,
        "and the survivor's own step is not a faint"
    );
    // Even with no other reserve, the living recalled lead is still part
    // of the trainer's team. Killing the forced replacement is not a win.
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["ROAR"])], "PIDGEY", 22, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    b.player_spikes = 3;
    b.admit_test_enemy_bench(vec![queue[0].clone()]);
    b.enemy_queue[0].hp = first_bill;
    let steps = b.plan_turn(&d, &c, "ROAR");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::Won))),
        "the original lead survives on the bench and must return"
    );
    assert_eq!((b.enemy_slot,b.enemy.species.as_str(),b.enemy.hp),(0,"PIDGEY",500));
    assert!(b.enemy_queue.is_empty(), "and the queue is empty");
    let rat_beat = steps
        .iter()
        .position(|s| matches!(s, Step::ExpBar { text: Some(t), .. }
            if t == "SNORLAX gained\n243 EXP. Points!"))
        .expect("the last walker pays too");
    assert_walker_faints_where_it_drops(&steps, "Foe RATTATA", "RATTATA", rat_beat);
}

/// PERISH_SONG's faint is the third site that sends the trainer's next mon
/// out (`BattleScript_PerishSongTakesLife` → `BattleScript_HandleFaintedMon`,
/// data/battle_scripts_1.s:3391-3398), and its send-out runs
/// `switchineffects` like the other two, so the replacement is billed on the
/// way in and the walk spills onto the mon behind it when the bill kills it.
#[test]
fn perish_walks_a_doomed_switch_in_onto_the_next_queued_mon() {
    let d = dex();
    let c = chart();
    let queue = vec![
        Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
        Mon::new(&d, "GEODUDE", 20, &["TACKLE"]),
    ];
    let first_bill = (queue[0].max_hp / 4).max(1);
    let survivor_bill = (queue[1].max_hp / 4).max(1);
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])], "PIDGEY", 22, 5);
    // Asleep over a deep pool: the player's TACKLE cannot take the foe down
    // first, so the countdown is what ends it. MEAN_LOOK pins the foe —
    // without it `ShouldSwitchIfPerishSong` (battle_ai_switch_items.c:17-30)
    // has the AI dodge the faint and this site never runs.
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_locked = true;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    b.player_spikes = 3;
    b.enemy_perish = 1;
    b.admit_test_enemy_bench(queue.clone());
    // The first queued mon sits exactly on its bill, so the bill takes it.
    b.enemy_queue[0].hp = first_bill;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    let hurt: Vec<(usize, String)> = steps
        .iter()
        .enumerate()
        .filter_map(|(n, s)| match s {
            Step::ShowText(t) => t
                .strip_suffix(" is hurt by SPIKES!")
                .map(|name| (n, name.to_string())),
            _ => None,
        })
        .collect();
    assert_eq!(
        hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
        vec!["Foe RATTATA", "Foe GEODUDE"],
        "the perished foe's replacement and its survivor are billed in turn"
    );
    let sent_out = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.ends_with("sent out GEODUDE!")))
        .expect("the survivor is the one sent out");
    assert!(
        hurt[0].0 < sent_out && sent_out < hurt[1].0,
        "the doomed mon's line prints where it pays, the survivor's after its send-out"
    );
    assert_eq!(b.enemy.species, "GEODUDE", "the survivor stands in for the queue");
    assert_eq!(
        b.enemy.hp,
        queue[1].max_hp - survivor_bill,
        "the survivor pays its own bill exactly once"
    );
    assert!(b.enemy.hp > 0, "and stands");
    assert!(
        steps.iter().filter(|s| matches!(s, Step::Faint { .. })).count() == 1,
        "the perished mon's own faint is the only active-battler one"
    );
    // The walker's own beat: its hurt line, its faint, its getexp. The 243
    // beat is RATTATA's award (57 * 20 / 7 * 1.5); PERISH_SONG's own victim
    // pays the 258 one first.
    let rat_beat = steps
        .iter()
        .position(|s| matches!(s, Step::ExpBar { text: Some(t), .. }
            if t == "SNORLAX gained\n243 EXP. Points!"))
        .expect("the kill's exp gets its own beat");
    assert_walker_faints_where_it_drops(&steps, "Foe RATTATA", "RATTATA", rat_beat);
    // Two lines for a two-mon queue: every walked mon (the doomed first one
    // included) was billed once, and neither is left on the queue.
    assert!(b.enemy_queue.is_empty(), "both walked mons are off the queue");
}

/// `tryfaintmon_spikes`'s walk can run the whole party dry when every
/// standing mon sits on a bill it cannot pay. The last walker is a walker
/// like any other — `BattleScript_SpikesOnFaintedBattler` runs the hurt
/// line and `tryfaintmon` for it too
/// (data/battle_scripts_1.s:3371-3390) — so the loss that ends that battle
/// still prints both, in that order, for the last mon the spikes took.
#[test]
fn spikes_bill_wiping_the_party_announces_its_last_walker() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["MEMENTO"]),
        Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
        Mon::new(&d, "GEODUDE", 10, &["TACKLE"]),
    ];
    let first = party[1].display_name();
    let last = party[2].display_name();
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.enemy_spikes = 3;
    // Three layers bill a quarter of max HP, and both standing mons sit
    // exactly on their bill: the walk has nobody left to stop at.
    b.party[1].hp = (party[1].max_hp / 4).max(1);
    b.party[2].hp = (party[2].max_hp / 4).max(1);
    let steps = b.plan_turn(&d, &c, "MEMENTO");
    assert_eq!(b.party[1].hp, 0, "the first standing mon dies on its bill");
    assert_eq!(b.party[2].hp, 0, "and the last one as well");
    let bills: Vec<&str> = steps
        .iter()
        .filter_map(|s| match s {
            Step::ShowText(t) => t.strip_suffix(" is hurt by SPIKES!"),
            _ => None,
        })
        .collect();
    assert_eq!(bills, vec![first, last], "both walkers pay, in walk order");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { .. })),
        "no standing mon is left to send out"
    );
    let lost = steps
        .iter()
        .position(|s| matches!(s, Step::End(BattleOutcome::Lost)))
        .expect("the wipe ends the battle");
    // The last walker's own beat — hurt line, then its `tryfaintmon` —
    // lands before that loss instead of being dropped with the send-out.
    assert_walker_faints_where_it_drops(&steps, last, party[2].species.as_str(), lost);
    assert!(
        matches!(steps.get(lost - 1), Some(Step::FaintNamed { is_player: true, .. })),
        "its faint is the step right before the loss"
    );
    assert_eq!(
        steps
            .iter()
            .filter(|s| matches!(s, Step::FaintNamed { is_player: true, .. }))
            .count(),
        2,
        "both walkers are announced on the player's side"
    );
}

/// M407: the battle-start party tray's timeline, straight off the captured
/// ROM frames (docs/regression-m407). The tray lands 20 frames after it is
/// created (100 px at 5 px/frame), the balls 19..54 depending on the slot
/// (10 + 7*i frames of hold, then 3, 6, 9, ... px/frame).
#[test]
fn party_tray_timeline_matches_the_rom_frames() {
    // The tray: 5 px/frame in from 100 px out (SpriteCB_PartySummaryBar).
    assert_eq!(tray_bar_x2(0, None, false), 100);
    assert_eq!(tray_bar_x2(1, None, false), 95);
    assert_eq!(tray_bar_x2(19, None, false), 5);
    assert_eq!(tray_bar_x2(20, None, false), 0);
    assert_eq!(tray_bar_x2(80, None, false), 0);
    assert_eq!(tray_bar_x2(0, None, true), -100);
    assert_eq!(tray_bar_x2(20, None, true), 0);
    // The balls hold for 10 + 7*i frames, then accelerate: the ROM frame
    // 21261 (creation + 17) shows the player's first ball 36 px out, 21264
    // (creation + 20) lands it.
    assert_eq!(tray_ball_x2(10, 10, false), 120);
    assert_eq!(tray_ball_x2(11, 10, false), 117);
    assert_eq!(tray_ball_x2(13, 10, false), 102);
    assert_eq!(tray_ball_x2(17, 10, false), 36);
    assert_eq!(tray_ball_x2(19, 10, false), 0);
    // Slot 5: delay 45, so the ROM's frame 21297 mid-slide (12 px, 8
    // steps) is t = 53 and it lands at 54.
    assert_eq!(tray_ball_x2(52, 45, false), 36);
    assert_eq!(tray_ball_x2(53, 45, false), 12);
    assert_eq!(tray_ball_x2(54, 45, false), 0);
    // The foe's side mirrors: slot 0 is sprite 5 (17 frames), slot 5 is
    // sprite 0 (52 frames).
    assert_eq!(tray_ball_delay(0, true), 17);
    assert_eq!(tray_ball_delay(5, true), 52);
    assert_eq!(tray_ball_delay(0, false), 10);
    assert_eq!(tray_ball_delay(5, false), 45);
    assert_eq!(tray_ball_x2(17, 17, true), -120);
    assert_eq!(tray_ball_x2(18, 17, true), -117);
    // The exit keeps drifting the way the ball came in, restarted at
    // 56/frame (SpriteCB_PartySummaryBall_Exit).
    assert_eq!(tray_ball_exit_x2(0, false), 0);
    assert_eq!(tray_ball_exit_x2(1, false), -3);
    assert_eq!(tray_ball_exit_x2(2, false), -9);
    assert_eq!(tray_ball_exit_x2(3, true), 18);
    // The tray's own exit adds 2 px/frame on top of the slide-in
    // (sEnterSpeed /= 2, SpriteCB_PartySummaryBar_Exit).
    assert_eq!(tray_bar_x2(21, Some(20), false), -2);
    assert_eq!(tray_bar_x2(22, Some(20), false), -4);
}

/// M407: which ball tile a slot uses — the ROM's HpAndStatus read
/// (Cmd_drawpartystatussummary): the plain ball, the status ball, the
/// fainted ball, and the empty-slot ball past the party's end.
#[test]
fn party_tray_balls_follow_the_party() {
    let d = dex();
    assert_eq!(tray_balls(&[]), vec![TrayBall::Empty; 6]);
    let mut fainted = Mon::new(&d, "PIDGEY", 5, &["TACKLE"]);
    fainted.hp = 0;
    let mut poisoned = Mon::new(&d, "RATTATA", 5, &["TACKLE"]);
    poisoned.status = Some(StatusCondition::Poison);
    let party = vec![
        Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"]),
        fainted,
        poisoned,
    ];
    assert_eq!(
        tray_balls(&party),
        vec![
            TrayBall::Plain,
            TrayBall::Fainted,
            TrayBall::Status,
            TrayBall::Empty,
            TrayBall::Empty,
            TrayBall::Empty,
        ]
    );
}

/// M407: the tray's geometry against the ROM frames — the player's balls
/// at (160 + 10*i, 92), the foe's at (30 + 10*i, 36), the tray art 24 px
/// off the screen edge — and its fade: the intro message clears, the
/// blend runs 32 frames, then the sprites are gone. Trainer battles only
/// (wild battles never draw one).
#[test]
fn party_tray_draws_at_the_rom_coordinates() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
    let wild = Battle::new(&d, party.clone(), "PIDGEY", 4, 3);
    assert!(wild.party_tray.is_none(), "wild battles draw no tray");

    let mons = vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])];
    let mut b = Battle::new_trainer(&d, party, mons, "RIVAL".into(), 3);
    // The tray is built once the intro's lead-in has played.
    let mut lead = InputState::new();
    for _ in 0..INTRO_LEAD_FRAMES {
        lead.begin_frame();
        b.update(&d, &c, &lead);
    }
    assert_eq!(
        b.party_tray.as_ref().map(|t| t.player.clone()),
        Some(vec![
            TrayBall::Plain,
            TrayBall::Empty,
            TrayBall::Empty,
            TrayBall::Empty,
            TrayBall::Empty,
            TrayBall::Empty,
        ])
    );
    let mut fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    // The intro holds the tray on screen: step 80 frames of idle.
    let mut idle = InputState::new();
    for _ in 0..80 {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert!(b.party_tray.as_ref().is_some_and(|t| t.hide_at == [None, None]));
    let mut f = fb();
    b.draw(&mut f);
    // Every ball lands on its slot's ROM position: the player's slot i at
    // (156 + 10*i, 88), the foe's slot i at (26 + 10*(5 - i), 32) — the
    // (-4, -4) centre-to-corner offset of 8x8 sprites at (160 + 10*i, 92)
    // and (30 + 10*i, 36). Slot 0 is the coloured ball, the rest the
    // empty-slot art.
    let ball = firered_data::battle_bg::element("ball_party_summary").unwrap();
    let at = |x: usize, y: usize| {
        let o = (y * 240 + x) * 4;
        f.data[o..o + 3].to_vec()
    };
    for (is_opponent, side) in [(false, "player"), (true, "foe")] {
        for slot in 0..6usize {
            let tile = ball.tile(if slot == 0 { 0 } else { 1 });
            let (x0, y0) = if is_opponent {
                (26 + 10 * (5 - slot), 32)
            } else {
                (156 + 10 * slot, 88)
            };
            for py in 0..8 {
                for px in 0..8 {
                    let i = (py * 8 + px) * 4;
                    if tile[i + 3] == 0 {
                        continue;
                    }
                    assert_eq!(
                        at(x0 + px, y0 + py),
                        tile[i..i + 3].to_vec(),
                        "{side} ball {slot} art at ({x0}, {y0}) pixel ({px}, {py})"
                    );
                }
            }
        }
    }
    // The tray art itself: the player's line starts 24 px off the left of
    // its sprite anchor (232 - 96 + x2), so art (4, 2) lands on (140, 98).
    let art = firered_data::battle_bg::party_summary_bar();
    assert_eq!(
        at(140, 98),
        art[(2 * 128 + 4) * 4..(2 * 128 + 4) * 4 + 3].to_vec(),
        "player tray art at (136, 96)"
    );
    // The foe's tray is h-flipped: screen x = 103 - art_x (the art's tab
    // at x 2..7 lands at the right end, 96..101, and its row-3 body at
    // 0..103 comes from the art's own 0..103).
    assert_eq!(
        at(97, 42),
        art[(2 * 128 + 6) * 4..(2 * 128 + 6) * 4 + 3].to_vec(),
        "foe tray art is the mirror of the player's (art x 6 at screen 97)"
    );
    assert_eq!(
        at(0, 43),
        art[(3 * 128 + 103) * 4..(3 * 128 + 103) * 4 + 3].to_vec(),
        "foe tray art reaches screen x 0 (art x 103)"
    );
    // The intro clears -> the blend runs 32 frames, then the tray is gone.
    // (The greeting types out: the first A fast-forwards, the second pages.)
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    a.release(GbButton::A);
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    assert!(b.foe_sendout_pending, "the intro message cleared into the foe's throw");
    // The foe's line and throw come first; the next press that lands puts
    // "Go! <mon>!" up, and the tray leaves with the player's throw
    // (HidePartyStatusSummary).
    let mut a = InputState::new();
    for _ in 0..400 {
        if b.sendout_pending {
            break;
        }
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if b.foe_sendout_pending {
            b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
        }
    }
    assert!(b.sendout_pending, "the foe's throw done and 'Go!' is up");
    b.typed_frames = b.typed_cost() + SEND_OUT_LEAD;
    idle.begin_frame();
    b.update(&d, &c, &idle);
    assert!(b.sendout_t.is_some(), "the player's throw is running");
    let a = b.party_tray.as_ref().unwrap().alpha(0);
    assert_eq!(a, 1.0, "the fade starts at full alpha");
    idle.begin_frame();
    b.update(&d, &c, &idle);
    let a = b.party_tray.as_ref().unwrap().alpha(0);
    assert_eq!(a, 15.0 / 16.0, "`BLDALPHA_BLEND(w, 16 - w)`: the first step is one 16th");
    // …and each step is **held for two frames**
    // (`if ((gTasks[taskId].tTimer++ % 2) == 0)` in
    // Task_HidePartyStatusSummary_BattleStart_1, src/battle_interface.c): the
    // next frame shows the same weight, the one after it steps again. M921
    // measured the per-frame ramp this replaces as ~340 px of residual on
    // every odd frame of the send-out's first twenty; M970 solved the ROM's
    // own weights out of its tray pixels frame by frame — 16, 15, 15, 14,
    // 14, … which is what these assertions walk.
    idle.begin_frame();
    b.update(&d, &c, &idle);
    assert_eq!(
        b.party_tray.as_ref().unwrap().alpha(0),
        15.0 / 16.0,
        "the step holds"
    );
    idle.begin_frame();
    b.update(&d, &c, &idle);
    assert_eq!(
        b.party_tray.as_ref().unwrap().alpha(0),
        14.0 / 16.0,
        "then it steps again"
    );
    for _ in 0..33 {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert!(b.party_tray.is_none(), "the tray is dropped after the fade");
}

/// M1005: the tray's semi-transparent sprites mix with the **background**,
/// not with whatever the frame's sprite layer has already put under them.
/// The ROM's `SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT2_ALL |
/// BLDCNT_EFFECT_BLEND)` (src/battle_interface.c:1266) names every layer as
/// the 2nd target, and the 2nd target of a semi-transparent OBJ pixel is
/// the topmost **BG** below it — so a ball on its way out across the
/// trainer's picture mixes with the field behind both. The send-out's own
/// first frames are where that shows (docs/regression-m1005 §2.1: the port
/// read (72,64,72) where the ROM's blend of the same art over the field
/// reads (112,112,128), 45 px over five frames).
#[test]
fn party_tray_blends_with_the_background_not_the_sprite_layer() {
    use dotzuki_engine::render_config::RenderConfig;
    let cfg = RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32);
    let field = Rgba::rgb(0x28, 0x50, 0x88);
    // One step into the hide: `BLDALPHA_BLEND(15, 1)`, i.e. a pixel that
    // really reads its 2nd target.
    let tray = PartyTray {
        foe_bar_y: 40,
        t: 1,
        hide_at: [Some(0), None],
        player: vec![TrayBall::Plain; 6],
        enemy: vec![TrayBall::Empty; 6],
    };
    assert_eq!(tray.weight(0), 15);
    let base = FrameBuffer::new(cfg, field).data;
    // Where the tray paints at all: the first pixel its own art covers.
    let mut bare = FrameBuffer::new(cfg, field);
    draw_party_tray(&mut bare, &tray, false, None);
    let at = (0..SCREEN_W as usize * SCREEN_H as usize)
        .find(|i| bare.data[i * 4..i * 4 + 3] != base[i * 4..i * 4 + 3])
        .expect("the tray paints something");
    let (x, y) = ((at % SCREEN_W as usize) as u32, (at / SCREEN_W as usize) as u32);

    // The same picture over a *sprite* pixel, with the field named as the
    // layer below …
    let under = FrameBuffer::new(cfg, field).data;
    let mut over_sprite = FrameBuffer::new(cfg, field);
    over_sprite.set_pixel(x, y, Rgba::rgb(0xF8, 0x00, 0x00));
    draw_party_tray(&mut over_sprite, &tray, false, Some(&under));
    // … is what the tray draws over the bare field.
    let mut over_field = FrameBuffer::new(cfg, field);
    draw_party_tray(&mut over_field, &tray, false, None);
    assert_eq!(
        over_sprite.data, over_field.data,
        "the tray's mix must read the background, not the sprite at ({x}, {y})"
    );
    // …and reading the framebuffer instead (the pre-M1005 mix) does not.
    let mut framebuffer_mix = FrameBuffer::new(cfg, field);
    framebuffer_mix.set_pixel(x, y, Rgba::rgb(0xF8, 0x00, 0x00));
    draw_party_tray(&mut framebuffer_mix, &tray, false, None);
    assert_ne!(
        framebuffer_mix.data, over_field.data,
        "the sprite under the tray has to change the old mix for this test to bite"
    );
}

/// M868: the party screen's heal — `PartyMenuModifyHP`'s own beat (one
/// point a frame, the mon written as it goes, party_menu.c:1674-1690) and
/// the line that follows it (`Task_DisplayHPRestoredMessage`,
/// :4525-4537).  A spent item's line waits for a press and then hands the
/// turn over; a refusal's line just clears (the test above).
#[test]
fn the_party_screens_heal_crawls_a_point_a_frame() {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    b.player.hp = 8;
    b.party[0].hp = 8;
    b.bag.add("SUPER_POTION", 1);
    b.use_item(&dex(), "SUPER_POTION");
    assert!(b.item_party.is_some(), "the party screen takes the mon first");
    b.apply_medicine(&d, "SUPER_POTION", 0);
    // A SUPER POTION heals 50, so 8 HP walks to this Lv10 CHARMANDER's
    // 27 max: 19 points.
    assert_eq!(
        b.item_party_hp.map(|(_, shown, target, n)| (shown, target, n)),
        Some((8, 27, 19))
    );
    for i in 1..19 {
        b.tick_item_party_hp();
        assert_eq!(b.party[0].hp, 8 + i, "one point a frame");
        assert_eq!(b.player.hp, 8 + i, "and the battle's copy with it");
        assert!(b.item_party_line.is_none(), "the line waits for the landing");
    }
    b.tick_item_party_hp();
    assert_eq!(b.party[0].hp, 27, "it lands on the max");
    assert!(b.item_party_hp.is_none());
    assert_eq!(
        b.item_party_line.as_deref(),
        Some("CHARMANDER's HP was restored\nby 19 point(s).")
    );
    assert!(b.item_party_used, "a press after it closes the screen");
}

/// M511: the battle hands the game the same cues in the bus's unified
/// shape. The two legacy logs keep their own (battle/anim-relative)
/// records — the ball's `BallSfx` enum and the animation's
/// `{frame, song, pan}` — while `take_sfx_requests` carries the ids (and
/// pans) the bus stamps with the game frame.
/// M556: the party tray's own cues — `CreatePartyStatusSummarySprites`
/// plays `SE_BALL_TRAY_ENTER` as the tray is built
/// (src/battle_interface.c:1247), and each ball's slide-off plays
/// `SE_BALL_TRAY_EXIT` (:1428-1432; the port fires one per side as the
/// slide starts — see `queue_tray_exit_se`).
#[test]
fn the_party_tray_plays_its_own_cues() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "CHARMANDER", 20, &["SCRATCH"]),
        Mon::new(&d, "RATTATA", 8, &["TACKLE"]),
    ];
    let foes = vec![Mon::new(&d, "PIDGEY", 10, &["TACKLE"])];
    let mut b = Battle::new_trainer(&d, party, foes, "YOUNGSTER".into(), 21);
    b.take_sfx_requests();
    let mut input = InputState::new();
    let mut names: Vec<&'static str> = Vec::new();
    for _ in 0..600 {
        input.begin_frame();
        input.press(GbButton::A);
        b.update(&d, &c, &input);
        input.release(GbButton::A);
        for req in b.take_sfx_requests() {
            names.push(firered_data::sfx::name_of(req.id));
        }
        if names.contains(&"SE_BALL_TRAY_EXIT") {
            break;
        }
    }
    assert!(names.contains(&"SE_BALL_TRAY_ENTER"), "{names:?}");
    assert!(names.contains(&"SE_BALL_TRAY_EXIT"), "{names:?}");
    for name in ["SE_BALL_TRAY_ENTER", "SE_BALL_TRAY_EXIT"] {
        let id = firered_data::sfx::id_of(name).unwrap();
        assert!(firered_data::sfx::se_for(id).is_some(), "{name} has a sample");
    }
}
