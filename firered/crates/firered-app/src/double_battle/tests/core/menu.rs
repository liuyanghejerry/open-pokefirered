//! Menu regression tests.

use super::*;

#[test]
fn endturn_sleep_cancels_multi_turn_state_for_all_double_slots() {
    let d=dex();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {
        let mut b=setup();let actor=b.battler_mut(side,slot);
        actor.status=StatusCondition::Sleep(2);actor.charging=true;
        actor.locked_action=Some(Action {side,slot,move_name:"FLY".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None});
        actor.bide_phase=2;actor.bide_stored=50;actor.rampage_left=2;actor.uproar=2;actor.rollout_count=2;
        b.residual(&d);let actor=b.battler(side,slot);
        assert!(!actor.charging && actor.locked_action.is_none());
        assert_eq!((actor.bide_phase,actor.bide_stored,actor.rampage_left,actor.uproar,actor.rollout_count),(0,0,0,0,0));
        assert!(matches!(actor.status,StatusCondition::Sleep(_)));
    }}
}

#[test]
fn double_three_line_status_message_scrolls_without_popping_the_queue() {
    let mut b = setup(); b.phase = DPhase::Resolve; b.messages.clear();
    let text = "HOLDER's STATIC\nparalyzed SOURCE!\nIt may be unable to move!";
    b.messages = vec![text.into(), "NEXT".into()]; b.pending_sfx.clear();
    let render = |b: &DoubleBattle| {
        let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::BLACK);
        b.draw(&mut fb); fb
    };
    let first = render(&b);
    b.messages[0] = "HOLDER's STATIC\nparalyzed SOURCE!".into();
    let mut expected = render(&b); crate::battle::draw_battle_wait_arrow(&mut expected, "paralyzed SOURCE!", 1, 0);
    assert_eq!(first.data, expected.data, "third line must not be drawn over line two");
    b.messages[0] = text.into();
    assert!(b.page()); assert_eq!(b.messages, vec!["paralyzed SOURCE!\nIt may be unable to move!", "NEXT"]);
    assert_eq!(b.phase, DPhase::Resolve);
    assert_eq!(b.take_sfx_requests().iter().filter(|s| s.id == firered_data::sfx::SE_SELECT).count(), 1);
    let shifted = render(&b); assert_ne!(first.data, shifted.data, "scroll exposes the final line");
    assert!(b.page()); assert_eq!(b.messages, vec!["NEXT"]);
    assert!(!b.page()); assert!(matches!(b.phase, DPhase::Choose { .. }));
}

#[test]
fn semi_invulnerable_action_auto_queues_and_cancellation_clears_saved_state() {
    let d=dex();let c=chart();let mut b=setup();
    b.player[0].mon.moves=vec![("DIG".into(),1)];
    let action=Action {side:Side::Player,slot:0,move_name:"DIG".into(),target_side:Side::Enemy,target:1,is_switch:false,is_item:false,item:None};
    b.execute_action(&d,&c,&action);b.messages.clear();b.phase=DPhase::Choose {slot:0};
    b.update_ui(&d,&c,&InputState::default());
    let saved=b.pending[0].as_ref().unwrap();assert_eq!(saved.move_name,"DIG");assert_eq!(saved.target,1);
    assert!(matches!(b.phase,DPhase::Choose {slot:1}));
    b.player[0].flinched=true;b.execute_action(&d,&c,&action);
    assert_eq!(b.player[0].semi_move(),None);assert!(b.player[0].locked_action.is_none());
    b.player[0].flinched=false;b.player[0].mon.moves[0].1=1;b.execute_action(&d,&c,&action);
    b.player[0].status=StatusCondition::Paralysis;
    let seed=(0..100).find(|seed|EncounterRng::new(*seed).next(4)==0).unwrap();b.rng=EncounterRng::new(seed);
    b.execute_action(&d,&c,&action);assert!(b.player[0].locked_action.is_none());assert_eq!(b.player[0].semi_move(),None);
    b.player[0].status=StatusCondition::None;b.player[0].mon.moves[0].1=1;b.execute_action(&d,&c,&action);
    b.player_party.push(Mon::new(&d,"PIDGEY",30,&["SPLASH"]));b.force_switch(Side::Player,0,&d);
    assert!(b.player[0].locked_action.is_none());assert_eq!(b.player[0].semi_move(),None);
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {
        let mut b=setup();b.battler_mut(side,slot).mon.moves=vec![("FLY".into(),5)];
        b.live_action_callbacks=true;
        b.sendout=[None,None]; // settled sprites, not still inside intro balls
        let render=|b:&DoubleBattle| {
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);
            b.draw_field(&mut fb);fb.data
        };
        let visible=render(&b);
        let action=Action {side,slot,move_name:"FLY".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);let hidden=render(&b);
        assert!(visible.iter().zip(&hidden).filter(|(a,b)|a!=b).count()>100,"prepared sprite disappears for {side:?}/{slot}");
        b.cancel_multi_turn(side,slot);assert_eq!(render(&b),visible,"cancellation restores the full field image");
    }}
}

#[test]
fn move_presentation_retains_actors_and_results_until_their_pages_finish() {
    let d = dex();
    let c = chart();
    let mut b = setup();
    b.messages.clear();
    b.phase = DPhase::Resolve;
    b.enemy[0].mon.hp = 1;
    let action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    let pp = b.player[0].mon.moves[0].1;
    let mut before_frame = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
    b.draw_field(&mut before_frame);
    b.execute_action(&d, &c, &action);
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    assert_eq!(b.enemy[0].mon.hp, 0);
    assert_eq!(b.move_presentations.len(), 1);
    assert!(b.messages.len() >= 2, "announcement followed by faint/result");
    let end = b.move_presentations[0].end_page;
    // Simulate the later replacement: snapshots own the old individual.
    b.enemy[0] = DoubleBattler::new(Mon::new(&d, "ONIX", 30, &["TACKLE"]));
    assert_eq!(b.presentation_battlers().1[0].mon.species, "MEOWTH");
    assert_eq!(b.presentation_battlers().1[0].mon.hp, 1);
    let mut announcement_frame = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
    b.draw_field(&mut announcement_frame);
    assert_eq!(announcement_frame.data, before_frame.data,
               "actor art and healthboxes must render the recorded field");
    b.page();
    assert_eq!(b.presentation_battlers().1[0].mon.species, "MEOWTH");
    assert_eq!(b.presentation_battlers().1[0].mon.hp, 0);
    while b.presented_pages < end { b.page(); }
    assert!(b.move_presentations.is_empty());
    assert_eq!(b.presentation_battlers().1[0].mon.species, "ONIX");
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1, "paging must not execute again");
}

/// M713：双打的收尾台词走单打那套脚本 —— 胜利印
/// "Player defeated\n{CLASS} {NAME}!" + "{player} got ¥N\nfor winning!"
/// （`BattleScript_LocalTrainerBattleWon`），失败印
/// `BattleScript_LocalBattleLost` 的训练家分支，钱按共享的
/// `ComputeWhiteOutMoneyLoss` 算（和地面 `DoWhiteOut` 收的一致）。
#[test]
fn the_doubles_end_pages_speak_the_singles_script() {
    let mut b = setup();
    b.player_name = "RED".into();
    b.badge_count = 0;
    b.player_money = 3000;
    // A loss: the pages match what the field will charge.
    let pages = b.loss_pages();
    assert_eq!(
        pages,
        vec![
            "RED is out of\nusable POKéMON!".to_string(),
            "Player lost against\nGIA & JES!".to_string(),
            // 30 × 4 × 2 (no badges), the shared formula.
            "RED paid ¥240 as the prize\nmoney…".to_string(),
            "… … … …".to_string(),
            "RED whited out!".to_string(),
        ],
        "the trainer-loss pages, money from the shared whiteout formula"
    );
    // A win: "Player defeated" then the prize the battle itself names.
    let pages = b.win_pages();
    assert_eq!(pages[0], "Player defeated\nGIA & JES!");
    assert!(
        pages[1].starts_with("RED got ¥"),
        "the prize page: {:?}",
        pages
    );
    assert!(
        b.messages
            .iter()
            .all(|m| !m.contains("You defeated")),
        "the port's own line is gone: {:?}",
        b.messages
    );
    // M714: the macro's `lose_text` rides the middle page, split into the
    // box's two rows the way the singles' `text_pages` does.
    b.trainer_defeat_text = Some("You two are tough!\\pBetter luck\\nnext time.".into());
    let pages = b.win_pages();
    assert_eq!(pages.len(), 4, "defeated + two speech pages + prize: {pages:?}");
    assert_eq!(pages[0], "Player defeated\nGIA & JES!");
    assert_eq!(pages[1], "You two are tough!", "the speech's first page");
    assert_eq!(pages[2], "Better luck\nnext time.", "the page after the pause");
    assert!(pages[3].starts_with("RED got ¥"), "the prize last: {pages:?}");
}
