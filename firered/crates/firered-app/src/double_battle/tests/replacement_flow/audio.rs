//! Audio regression tests.

use super::*;

#[test]
fn double_selection_printer_obeys_three_speeds_and_confirm_sound() {
    let d=Pokedex::load();let c=TypeChart::load();
    for slot in 0..2 {for speed in 0..3 {for no_moves in [false,true] {
        let mut b=fixture();b.messages.clear();b.admit_test_enemy_bench(Vec::new());b.text_speed=speed;
        for actor in b.player.iter_mut().chain(b.enemy.iter_mut()) {actor.mon.hp=4000;actor.mon.max_hp=4000;actor.mon.moves=vec![("SPLASH".into(),30)];}
        if no_moves {b.player[slot].mon.moves[0].1=0;}
        else {b.player[slot].mon.moves.push(("TACKLE".into(),30));b.player[slot].disabled=Some(("SPLASH".into(),4));}
        if slot==1 {let mut action=assist_action(Side::Player);action.move_name="SPLASH".into();b.pending[0]=Some(action);}
        b.phase=DPhase::Choose {slot};b.action_list=true;b.cursor=0;
        let press=|b:&mut DoubleBattle,button| {let mut i=InputState::new();i.begin_frame();i.press(button);b.update_ui(&d,&c,&i);};
        press(&mut b,GbButton::A);if !no_moves {press(&mut b,GbButton::A);}
        b.take_sfx_requests();let rng=b.rng.clone();let pp=b.player[slot].mon.moves.clone();let turn=b.turn;
        let lines=b.move_selection_page.as_ref().unwrap().text.split('\n').map(|l|l.chars().count()).collect::<Vec<_>>();
        let per=match speed {0=>8,1=>4,_=>1};let second_start=lines[0]*per+per-1;
        let finish=second_start+(lines[1]-1)*per;
        for frame in 0..=finish {
            let expected=if frame<second_start {(1+frame/per).min(lines[0])}
                else {lines[0]+1+(frame-second_start)/per};
            let page=b.move_selection_page.as_ref().unwrap();
            assert_eq!(page.printer.revealed(),expected,"slot {slot} speed {speed} frame {frame}");
            assert!(!page.printer.waiting());
            assert!(b.pending[slot].is_none());assert_eq!(b.turn,turn);assert_eq!(b.player[slot].mon.moves,pp);
            assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
            if frame<finish {b.update_ui(&d,&c,&InputState::new());}
        }
        let audio=b.take_sfx_requests();assert!(!audio.iter().any(|r|r.id==firered_data::sfx::SE_SELECT),"printing has no SELECT sound");
        for _ in 1..per {b.update_ui(&d,&c,&InputState::new());assert!(!b.move_selection_page.as_ref().unwrap().printer.waiting());}
        b.update_ui(&d,&c,&InputState::new());assert!(b.move_selection_page.as_ref().unwrap().printer.waiting());
        for phase in 1..=4 {
            for _ in 0..9 {b.update_ui(&d,&c,&InputState::new());}
            assert_eq!(b.move_selection_page.as_ref().unwrap().printer.arrow_dy(),[0,-1,0,1][(phase-1)%4]);
        }
        press(&mut b,GbButton::B);assert!(b.move_selection_page.is_some());
        for _ in 0..per+3 {b.update_ui(&d,&c,&InputState::new());}
        assert!(b.move_selection_page.is_none());
        let audio=b.take_sfx_requests();assert_eq!(audio.iter().filter(|r|r.id==firered_data::sfx::SE_SELECT).count(),1);
        if no_moves {
            if slot==0 {assert_eq!(b.phase,DPhase::Choose {slot:1});assert_eq!(b.pending[0].as_ref().unwrap().move_name,"STRUGGLE");}
            else {assert_eq!(b.phase,DPhase::Resolve);assert!(b.messages.iter().any(|t|t.contains("used STRUGGLE")));}
        } else {assert_eq!(b.phase,DPhase::Choose {slot});assert!(!b.action_list);assert_eq!(b.cursor,0);}
    }}}
}

#[test]
fn sketch_rules_read_printed_soundproof_move_after_a_later_cancelled_action() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "SMEARGLE", "SKETCH", 40));
    for player in &mut b.player { player.mon.ability = Some("SOUNDPROOF".into()); }
    b.enemy[0].mon.moves = vec![("GROWL".into(), 40)];
    let mut growl = assist_action(Side::Enemy); growl.move_name = "GROWL".into();
    b.execute_action(&d, &c, &growl);
    assert_eq!(b.enemy[0].last_move.as_deref(), Some("UNAVAILABLE"),
        "the pre-obedience Soundproof pass records UNAVAILABLE in gLastMoves");
    assert_eq!(b.enemy[0].last_printed_move.as_deref(), Some("GROWL"));
    b.enemy[0].status = StatusCondition::Sleep(3);
    b.execute_action(&d, &c, &growl);
    assert_eq!(b.enemy[0].last_printed_move.as_deref(), Some("GROWL"));
    let mut sketch = assist_action(Side::Player); sketch.move_name = "SKETCH".into();
    b.execute_action(&d, &c, &sketch);
    assert_eq!(b.player[0].mon.moves[0], ("GROWL".into(), d.move_("GROWL").unwrap().pp));
}
