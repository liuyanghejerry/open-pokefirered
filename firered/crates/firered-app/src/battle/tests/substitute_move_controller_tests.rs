use super::*;
#[test]
fn substitute_move_controller_requests_and_flags_match_original_player_and_opponent() {
    let d=Pokedex::load();let c=TypeChart::load();let input=InputState::new();
    let oracle=include_str!("../../../tests/fixtures/substitute_move_controller_original.csv");
    for line in oracle.lines().skip(1) {
        let r:Vec<u8>=line.split(',').map(|v|v.parse().unwrap()).collect();let player=r[0]==0;let id=usize::from(!player);
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&["SPLASH"])],"PORYGON",40,3);b.bounce_t=None;
        if player {b.player_sub=if r[1]!=0 {20}else{0};}else{b.enemy_sub=if r[1]!=0 {20}else{0};}
        b.substitute_move_body[id]=r[2]!=0;b.substitute_picture[id]=Some(r[1]!=0 && r[2]==0);
        b.script=vec![Step::MultiAttack {attacker_is_player:player,move_name:"SPLASH".into(),damage:0,eff_x10:10,missed:false,dyn_power:None,first:true,remaining:r[3],before_hp:[100,100],after_hp:[100,100]},Step::ShowText("after".into())];
        b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.strike=Some(StrikeBeat::Anim);
        assert!(b.start_move_anim("SPLASH",player,None));let rng=(b.rng.state(),b.rng.calls());let mut segments=Vec::new();
        for _ in 0..1000 {
            if let Some(a)=&b.move_anim {
                let label=a.script_label().to_string();if segments.last()!=Some(&label) {segments.push(label);}
            }
            if let Some(controller)=&b.single_move_controller {
                assert!(!b.message_waits_for_a());
                if controller.phase==1 {assert!(!b.shown_substitute(player),"movie runs on the body");}
            }
            b.update(&d,&c,&input);
            if b.move_anim.is_none() && b.single_move_controller.is_none() {break;}
        }
        assert!(b.move_anim.is_none() && b.single_move_controller.is_none());
        assert_eq!(segments.iter().filter(|s|s.as_str()=="Special_SubstituteToMon").count(),r[4] as usize);
        assert_eq!(segments.iter().filter(|s|s.as_str()=="Move_SPLASH").count(),r[5] as usize);
        assert_eq!(segments.iter().filter(|s|s.as_str()=="Special_MonToSubstitute").count(),r[6] as usize);
        assert_eq!(b.substitute_move_body[id],r[7]!=0);assert_eq!(r[8],1);
        assert_eq!(b.shown_substitute(player),r[1]!=0 && r[3]<2);
        assert_eq!(if player {b.player_sub}else{b.enemy_sub},if r[1]!=0 {20}else{0});
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }
}
#[test]
fn substitute_move_controller_holds_hit_and_hp_until_body_and_doll_roundtrip_finish() {
    let d=Pokedex::load();let c=TypeChart::load();let mut press=InputState::new();press.press(GbButton::A);
    for player in [true,false] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&[if player {"TACKLE"}else{"SPLASH"}])],"PORYGON",40,3);
        b.enemy.moves=vec![(if player {"SPLASH"}else{"TACKLE"}.into(),35)];b.obedience.exempt=true;
        b.player.hp=200;b.enemy.hp=200;b.player.max_hp=200;b.enemy.max_hp=200;
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        if player {b.player_sub=20;}else{b.enemy_sub=20;}
        b.script=b.begin_live_turn(&d,&c,if player {"TACKLE"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.execute_deferred_single_step(&d,&c);
        single_test_tick_until(&mut b,&d,&c,|b|b.single_move_controller.is_some());
        let rng=(b.rng.state(),b.rng.calls());let mut seen=[false;4];
        while let Some(controller)=&b.single_move_controller {
            seen[controller.phase as usize]=true;
            assert_eq!(if player {b.enemy.hp}else{b.player.hp},200);assert!(b.hp_anim.is_none() && b.hit_anim.is_none());
            assert_eq!(if player {b.player_sub}else{b.enemy_sub},20);
            b.update(&d,&c,&press);
        }
        assert_eq!(seen,[true;4]);assert!(b.shown_substitute(player));assert_eq!(if player {b.enemy.hp}else{b.player.hp},200);assert!(b.hit_anim.is_some());
        assert_eq!((b.rng.state(),b.rng.calls()),rng,"swap animations use no RNG");
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySinglePostHit)));
        assert!((if player {b.enemy.hp}else{b.player.hp})<200);assert_eq!(if player {b.player_sub}else{b.enemy_sub},20);
        assert!(b.shown_substitute(player));
    }
}
#[test]
fn substitute_multihit_remaining_survives_early_ko_and_avoids_repeated_swap_out() {
    let d=Pokedex::load();let c=TypeChart::load();let input=InputState::new();
    for player in [true,false] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&[if player {"DOUBLE_KICK"}else{"SPLASH"}])],"PORYGON",40,3);
        b.enemy.moves=vec![(if player {"SPLASH"}else{"DOUBLE_KICK"}.into(),30)];b.obedience.exempt=true;
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        if player {b.player_sub=20;b.enemy.hp=1;}else{b.enemy_sub=20;b.player.hp=1;}
        let plan=b.plan_turn(&d,&c,if player {"DOUBLE_KICK"}else{"SPLASH"});
        let hits:Vec<_>=plan.iter().filter_map(|s|if let Step::MultiAttack {remaining,..}=s {Some(*remaining)}else{None}).collect();assert_eq!(hits,vec![2],"keep rolled native counter, not count of completed hit steps");
        // Run both remaining=2 and remaining=1 movies on the surviving actor.
        if player {b.player.hp=200;}else{b.enemy.hp=200;}
        b.substitute_move_body=[false;2];b.substitute_picture=[None;2];
        let mut swap_outs=0;let mut swap_backs=0;
        for remaining in [2,1] {
            b.script=vec![Step::MultiAttack {attacker_is_player:player,move_name:"SPLASH".into(),damage:0,eff_x10:10,missed:false,dyn_power:None,first:remaining==2,remaining,before_hp:[100,100],after_hp:[100,100]}];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.strike=Some(StrikeBeat::Anim);
            b.start_move_anim("SPLASH",player,None);let mut last=String::new();
            for _ in 0..1000 {
                if let Some(a)=&b.move_anim {let label=a.script_label();if label!=last {swap_outs+=usize::from(label=="Special_SubstituteToMon");swap_backs+=usize::from(label=="Special_MonToSubstitute");last=label.into();}}
                b.update(&d,&c,&input);if b.move_anim.is_none() && b.single_move_controller.is_none() {break;}
            }
            assert_eq!(b.substitute_move_body[usize::from(!player)],remaining>=2);
        }
        assert_eq!((swap_outs,swap_backs),(1,1));assert!(b.shown_substitute(player));
    }
}
