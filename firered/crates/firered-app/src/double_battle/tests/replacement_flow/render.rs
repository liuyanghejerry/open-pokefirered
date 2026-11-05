//! Render regression tests.

use super::*;

#[test]
fn double_selection_acceleration_cannot_confirm_on_final_glyph_or_held_button() {
    let d=Pokedex::load();let c=TypeChart::load();
    for button in [GbButton::A,GbButton::B] {
        let mut b=fixture();b.phase=DPhase::Choose {slot:0};b.action_list=true;b.cursor=0;b.text_speed=0;
        b.player[0].mon.moves=vec![("SPLASH".into(),30),("TACKLE".into(),30)];b.player[0].disabled=Some(("SPLASH".into(),4));
        let press=|b:&mut DoubleBattle,button| {let mut i=InputState::new();i.begin_frame();i.press(button);b.update_ui(&d,&c,&i);};
        press(&mut b,GbButton::A);press(&mut b,GbButton::A);b.take_sfx_requests();
        let rng=b.rng.clone();let pp=b.player[0].mon.moves.clone();
        let count=b.move_selection_page.as_ref().unwrap().printer.lines().iter().map(|l|l.chars().count()).sum::<usize>();
        assert_eq!(b.move_selection_page.as_ref().unwrap().printer.revealed(),1);
        // Native NEW clears the waiting counter without printing in this frame.
        press(&mut b,button);assert_eq!(b.move_selection_page.as_ref().unwrap().printer.revealed(),1);
        assert!(b.pending[0].is_none());
        for shown in 2..=count {
            press(&mut b,button);
            assert!(b.move_selection_page.is_some());assert_eq!(b.move_selection_page.as_ref().unwrap().printer.revealed(),shown);
            assert!(b.pending[0].is_none());assert_eq!(b.phase,DPhase::Choose {slot:0});
        }
        assert!(!b.move_selection_page.as_ref().unwrap().printer.waiting());assert!(b.take_sfx_requests().is_empty());
        let mut held=InputState::new();held.press(button);held.begin_frame();
        for _ in 0..20 {held.begin_frame();b.update_ui(&d,&c,&held);assert!(b.move_selection_page.is_some());}
        assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());assert_eq!(b.player[0].mon.moves,pp);
        press(&mut b,button);assert!(b.move_selection_page.is_some());
        for _ in 0..11 {b.update_ui(&d,&c,&InputState::new());}
        assert!(b.move_selection_page.is_none());assert_eq!(b.phase,DPhase::Choose {slot:0});assert!(!b.action_list);
        let audio=b.take_sfx_requests();assert_eq!(audio.iter().filter(|r|r.id==firered_data::sfx::SE_SELECT).count(),1);
    }
}
