use super::*;

#[test]
fn teachy_pokedude_four_courses_use_live_moves_and_ordered_voiceovers_without_awards() {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    for course in 0..4 {
        let mut b=Battle::new_pokedude(dex,course,0x12345678,0x12345678);
        let mut demos=Vec::new();let mut seen_messages=0;let mut frame=0;
        for t in 0..30000 {
            let mut input=InputState::new();
            // Only the actual voiceover printer receives A. Directions and
            // held A during the ordinary command UI cannot alter the tables.
            if t%2==0 {input.press(GbButton::A);}input.press(GbButton::Left);
            b.update(dex,&chart,&input);
            seen_messages=seen_messages.max(b.pokedude.as_ref().unwrap().message_no);
            if let Some(demo)=b.take_pokedude_demo_request() {
                demos.push(demo);assert!(b.take_pokedude_demo_request().is_none());
                b.finish_pokedude_demo(dex,&chart);
            }
            frame=t;
            if b.is_over() {break;}
        }
        assert!(b.is_over(),"course{course} stuck frame{frame} phase{:?} text{:?} owner{:?} script{}/{} hp{},{}",b.phase,b.message,b.pokedude_debug(),b.script_pos,b.script.len(),b.player.hp,b.enemy.hp);
        assert_eq!(b.outcome,Some(if course==3 {BattleOutcome::Caught}else{BattleOutcome::Won}),"course{course}");
        assert_eq!(seen_messages,[4,5,7,6][course as usize],"course{course}");
        assert_eq!(demos.len(),usize::from(course!=0));
        assert!(b.caught.is_none());assert!(b.dex_registration_request.is_none());
        assert!(b.take_caught_delivery_request().is_none());assert!(!b.capture_stat_requested);
    }
}

#[test]
fn teachy_pokedude_b_held_cancels_animations_text_and_menu_as_drew() {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    for phase in [BattlePhase::Intro,BattlePhase::Menu,BattlePhase::MoveSelect,BattlePhase::BagMenu,BattlePhase::SwitchMenu,BattlePhase::Resolving{t:0}] {
        let mut b=Battle::new_pokedude(dex,0,1,2);b.phase=phase;
        let mut input=InputState::new();input.press(GbButton::B);input.begin_frame();
        assert!(!input.is_just_pressed(GbButton::B));b.update(dex,&chart,&input);
        assert_eq!(b.outcome,Some(BattleOutcome::Drew));assert!(b.pokedude_cancelled());
    }
}

#[test]
fn teachy_pokedude_finish_never_writes_original_party_or_inventory() {
    let dex=Pokedex::shared();let mut party=vec![Mon::new(dex,"BULBASAUR",11,&["GROWL"])];
    party[0].nickname="actual save".into();party[0].hp=3;
    let mut bag=firered_data::Bag::starter();bag.add("RARE_CANDY",17);
    let expected_party=serde_json::to_value(&party).unwrap();let expected_bag=bag.clone();
    for course in 0..4 {let mut b=Battle::new_pokedude(dex,course,1,2);b.finish(&mut party,&mut bag);
        assert_eq!(serde_json::to_value(&party).unwrap(),expected_party);assert_eq!(bag,expected_bag);}
}

#[test]
fn teachy_pokedude_accuracy_skips_rng_and_critical_hits_are_suppressed() {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    for seed in 0..64 {
        let mut b=Battle::new_pokedude(dex,0,seed,0x1234);
        let before=b.rng.calls();assert!(b.native_accuracy_hits(true, 1));assert_eq!(before,b.rng.calls());
        b.player_stages.accuracy=-6;b.enemy_stages.evasion=6;
        let steps=b.plan_turn(dex,&chart,"HYPER_FANG");
        assert!(!steps.iter().any(|s|matches!(s,Step::Attack{missed:true,..})),"seed{seed}");
        assert!(!steps.iter().any(|s|matches!(s,Step::ShowText(text) if text.contains("critical"))),"seed{seed}");
    }
}

#[test]
fn teachy_pokedude_cancel_fades_every_native_intro_object_and_command_window() {
    let dex=Pokedex::shared();
    for (phase,sendout) in [(0,None),(0,Some(40)),(0,Some(86)),(0,Some(104)),(1,None),(2,None)] {
        let mut b=Battle::new_pokedude(dex,0,1,2);
        b.phase=match phase {0=>BattlePhase::Intro,1=>BattlePhase::Menu,_=>BattlePhase::MoveSelect};
        b.intro_frame=INTRO_LEAD_FRAMES;b.sendout_t=sendout;b.frame=200;
        b.cancel_pokedude();b.set_pokedude_exit_fade(Some((16,16)),None);
        let mut screen=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        b.draw(&mut screen);
        let remaining=screen.data.chunks_exact(4).filter(|p|p[..3]!=[0,0,0]).count();
        assert_eq!(remaining,0,"phase{phase} sendout{sendout:?}");
    }
}
