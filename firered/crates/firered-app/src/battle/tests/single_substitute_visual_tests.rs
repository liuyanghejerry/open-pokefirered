use super::*;
fn draw_doll(b:&mut Battle,player:bool,d:&Pokedex,path:&str) {
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);
    let base=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-single-substitute/render");std::fs::create_dir_all(&base).unwrap();fb.save_png(&base.join(path)).unwrap();
    let art=Battle::substitute_art(player);let (ox,oy)=Battle::substitute_origin(player);let mut pixels=0;
    for y in 0..64 {for x in 0..64 {let i=(y*64+x)*4;if art[i+3]==0 || oy+y as i32>=112 {continue;}let at=((oy as usize+y)*240+ox as usize+x)*4;assert_eq!(&fb.data[at..at+3],&art[i..i+3],"doll pixel {player}/{x}/{y}");pixels+=1;}}
    assert!(pixels>500);
    let base=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-single-substitute/render");std::fs::create_dir_all(&base).unwrap();fb.save_png(&base.join(path)).unwrap();
    let _=d;
}
#[test]
fn single_substitute_faint_swaps_to_body_using_original_c_callbacks() {
    let d=Pokedex::load();let c=TypeChart::load();let input=InputState::new();
    let oracle:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/single_substitute_swap_original.csv").lines().skip(1).map(|line|line.split(',').map(|v|v.parse().unwrap()).collect()).collect();
    for player in [true,false] {for shiny in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&["SPLASH"])],"PORYGON",40,3);
        b.player.shiny=shiny;b.enemy.shiny=shiny;b.phase=BattlePhase::Resolving {t:0};b.sendout_t=None;
        if player {b.player.hp=0;b.player_sub=40;b.player_status=StatusCondition::Poison;}else{b.enemy.hp=0;b.enemy_sub=40;b.enemy_status=StatusCondition::Poison;}
        b.script=vec![Step::Faint {enemy_fainted:!player},Step::ShowText("after faint".into())];b.script_pos=0;b.apply_step_text();
        draw_doll(&mut b,player,&d,if player {"player-doll-before-faint.png"}else{"enemy-doll-before-faint.png"});
        let rng=(b.rng.state(),b.rng.calls());b.take_sfx_requests();
        for _ in 0..64 {b.update(&d,&c,&input);assert!(!b.take_sfx_requests().iter().any(|s|s.id==firered_data::sfx::SE_FAINT));}
        assert_eq!(b.single_faint.as_ref().unwrap().phase,4);
        for _ in 0..20 {
            if b.single_faint.as_ref().unwrap().swap.as_ref().unwrap().spawn_log.iter().any(|s|s.name=="AnimTask_SwapMonSpriteToFromSubstitute") {break;}
            b.update(&d,&c,&input);
        }
        let id=usize::from(!player);let mut prior_x=0;let mut prior_picture=true;let mut rows=0;
        for r in oracle.iter().filter(|r|r[0]==id as i32 && r[1]==1) {
            b.update(&d,&c,&input);rows+=1;
            let f=b.single_faint.as_ref().unwrap();let a=f.swap.as_deref().unwrap();
            assert!(!b.faint_picture_hidden(!player),"conversion movie remains visible");assert_eq!(a.battlers[id].x2,r[4]);assert_eq!(a.drawn_battler_offset(id).0,prior_x);
            assert_eq!(a.drawn_substitute_picture(id),Some(prior_picture));
            assert_eq!(f.visual.offset,0,"faint slide waits for swap controller");assert_eq!(if player {b.player_sub}else{b.enemy_sub},40);
            assert_eq!(if player {b.player_status}else{b.enemy_status},StatusCondition::Poison);
            assert!(!b.take_sfx_requests().iter().any(|s|s.id==firered_data::sfx::SE_FAINT));
            prior_x=r[4];prior_picture=r[5]!=0;
        }
        assert_eq!(rows,if player {43}else{41});
        for _ in 0..20 {
            if b.single_faint.as_ref().unwrap().phase==5 {break;}
            b.update(&d,&c,&input);assert_eq!(b.single_faint.as_ref().unwrap().visual.offset,0);
            assert!(!b.take_sfx_requests().iter().any(|s|s.id==firered_data::sfx::SE_FAINT));
        }
        assert_eq!(b.single_faint.as_ref().unwrap().phase,5);
        b.update(&d,&c,&input);assert_eq!(b.single_faint.as_ref().unwrap().phase,1);assert!(!b.shown_substitute(player));
        assert!(b.take_sfx_requests().iter().any(|s|s.id==firered_data::sfx::SE_FAINT));
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);
        let base=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-single-substitute/render");fb.save_png(&base.join(if player {"player-body-before-slide.png"}else{"enemy-body-before-slide.png"})).unwrap();
        for _ in 0..100 {if b.single_faint.as_ref().unwrap().phase==2 {break;}b.update(&d,&c,&input);}
        assert_eq!(b.single_faint.as_ref().unwrap().phase,2);assert_eq!(if player {b.player_sub}else{b.enemy_sub},40);
        b.update(&d,&c,&input);assert_eq!(if player {b.player_sub}else{b.enemy_sub},0);assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }}
}
#[test]
fn single_substitute_creation_and_break_fade_persist_controller_picture() {
    let d=Pokedex::load();let c=TypeChart::load();let input=InputState::new();
    let oracle:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/single_substitute_fade_original.csv").lines().skip(1).map(|line|line.split(',').map(|v|v.parse().unwrap()).collect()).collect();
    for player in [true,false] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&[if player {"SUBSTITUTE"}else{"SPLASH"}])],"PORYGON",40,3);
        b.enemy.moves=vec![(if player {"SPLASH"}else{"SUBSTITUTE"}.into(),10)];b.obedience.exempt=true;
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};b.bounce_t=None;
        b.script=b.begin_live_turn(&d,&c,if player {"SUBSTITUTE"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.execute_deferred_single_step(&d,&c);
        single_test_tick_until(&mut b,&d,&c,|b|if player {b.player_sub>0}else{b.enemy_sub>0});
        assert!(!b.shown_substitute(player),"setsubstitute does not replace the picture before animation");
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.phase,BattlePhase::Menu));b.sendout_t=None;b.bounce_t=None;
        assert!(b.shown_substitute(player));draw_doll(&mut b,player,&d,if player {"player-created-doll.png"}else{"enemy-created-doll.png"});
        if player {b.player_sub=1;b.enemy.moves=vec![("TACKLE".into(),35)];b.player.moves=vec![("SPLASH".into(),40)];b.enemy.speed=999;b.player.speed=1;}
        else {b.enemy_sub=1;b.player.moves=vec![("TACKLE".into(),35)];b.enemy.moves=vec![("SPLASH".into(),40)];b.player.speed=999;b.enemy.speed=1;}
        let hp=if player {b.player.hp}else{b.enemy.hp};
        b.script=b.begin_live_turn(&d,&c,if player {"SPLASH"}else{"TACKLE"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.execute_deferred_single_step(&d,&c);
        single_test_tick_until(&mut b,&d,&c,|b|b.move_anim.as_ref().is_some_and(|a|a.spawn_log.iter().any(|s|s.name=="AnimTask_SubstituteFadeToInvisible")));
        assert_eq!(if player {b.player_sub}else{b.enemy_sub},0);assert_eq!(if player {b.player.hp}else{b.enemy.hp},hp);
        let id=usize::from(!player);let rng=(b.rng.state(),b.rng.calls());let mut prior_alpha=16;
        for r in oracle.iter().filter(|r|r[0]==id as i32) {
            b.update(&d,&c,&input);let a=b.move_anim.as_ref().unwrap();assert_eq!(a.drawn_picture_alpha(id),prior_alpha);prior_alpha=r[2] as u8;
            if r[1]==25 {
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);
                let base=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-single-substitute/render");fb.save_png(&base.join(if player {"player-doll-fade.png"}else{"enemy-doll-fade.png"})).unwrap();
            }
            assert_eq!(if player {b.player.hp}else{b.enemy.hp},hp);
        }
        single_test_tick_until(&mut b,&d,&c,|b|b.message.join(" ").contains("substitute vanished"));
        assert!(!b.shown_substitute(player));assert!(b.move_anim.is_none());assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }
}
