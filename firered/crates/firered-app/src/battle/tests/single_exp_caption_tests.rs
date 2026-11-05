use super::*;
#[test]
fn single_exp_tiny_award_waits_for_complete_caption_at_all_text_speeds() {
    let d=Pokedex::load();let c=TypeChart::load();
    for speed in 0..=2 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",63,&["TACKLE"])],"PIDGEY",3,3);
        b.enemy.hp=1;b.player.speed=999;b.enemy.speed=1;b.obedience.exempt=true;b.set_text_speed(speed);
        let exp=b.party[0].exp;
        b.script=b.begin_live_turn(&d,&c,"TACKLE",true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};assert!(b.execute_deferred_single_step(&d,&c));
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ExpBar {text:Some(_),pass:Some(_),..})));
        let initial=b.exp_bar.as_ref().unwrap().curr;let gain=b.exp_bar.as_ref().unwrap().pass.gained;
        assert!(gain>0 && gain<50);assert!(!b.message_typed());b.take_sfx_requests();
        let input=InputState::new();let mut waits=0;
        while !b.message_typed() {
            b.update(&d,&c,&input);waits+=1;
            let bar=b.exp_bar.as_ref().unwrap();assert_eq!(bar.curr,initial);assert!(!bar.stepped && !bar.done);
            assert_eq!(b.party[0].exp,exp);assert!(b.exp_sound_pending);
            assert!(!b.take_sfx_requests().iter().any(|s|s.id==firered_data::sfx::SE_EXP));
            assert!(waits<2000);
        }
        assert!(waits>0);
        b.update(&d,&c,&input);assert!(!b.exp_sound_pending);
        assert_eq!(b.take_sfx_requests().iter().filter(|s|s.id==firered_data::sfx::SE_EXP).count(),1);
        single_test_tick_until(&mut b,&d,&c,|b|b.party[0].exp==exp+gain);
    }
}
