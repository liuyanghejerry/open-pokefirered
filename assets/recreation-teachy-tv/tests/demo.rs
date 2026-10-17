use super::*;

#[test]
fn source_bag_counter_services_pause_and_cancellation_precede_scripted_action() {
    for kind in [Kind::RegisterBag,Kind::TmsBag,Kind::StatusBag,Kind::CatchingBag] {
        let mut d=Demo::new(kind);
        for _ in 0..102 {assert!(d.callback(Inputs::default()).is_empty());}
        for i in [Inputs {fade_active:true,..Default::default()},Inputs {services_busy:true,..Default::default()}] {
            assert!(d.callback(i).is_empty());assert_eq!(d.timer,102);
        }
        assert_eq!(d.callback(Inputs {new_keys:2,..Default::default()}),vec![Effect::RestoreBag]);
        assert_eq!(d.timer,102);assert!(!d.done());
        assert_eq!(d.callback(Inputs::default()),vec![Effect::Fade {mask:u32::MAX,delay:-2,start:0,end:16}]);
        assert!(d.callback(Inputs {fade_active:true,..Default::default()}).is_empty());
        assert_eq!(d.callback(Inputs::default()),vec![Effect::Finish {outcome:Outcome::Tv,cancelled:true}]);
        assert!(d.callback(Inputs::default()).is_empty());
    }
}

#[test]
fn tm_cancel_is_new_b_even_while_palette_busy_and_waits_for_real_completion() {
    let mut d=Demo::new(Kind::TmCase);d.callback(Inputs::default());
    d.callback(Inputs::default());assert_eq!(d.state,1);
    assert!(d.callback(Inputs {new_keys:2,fade_active:true,..Default::default()}).is_empty());
    assert_eq!(d.state,21);assert!(d.cancelled);
    assert_eq!(d.callback(Inputs::default()),vec![Effect::RestoreTm,Effect::Fade {mask:u32::MAX,delay:-2,start:0,end:16}]);
    assert!(d.callback(Inputs {fade_active:true,..Default::default()}).is_empty());
    assert_eq!(d.callback(Inputs::default()),vec![Effect::Finish {outcome:Outcome::Tv,cancelled:true}]);
}
