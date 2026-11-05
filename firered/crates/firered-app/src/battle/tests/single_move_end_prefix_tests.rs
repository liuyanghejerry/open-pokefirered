use super::*;
fn capture(b:&mut Battle,name:&str)->Vec<u8> {
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));
    b.draw(&mut fb);
    if let Some(path)=std::env::var_os("FIRERED_MOVE_END_CAPTURE") {
        let path=std::path::Path::new(&path);
        std::fs::create_dir_all(path).unwrap();
        fb.save_png(&path.join(format!("{name}.png"))).unwrap();
    }
    fb.data
}
fn badge(data:&[u8],player_target:bool)->Vec<u8> {
    let (x,y)=if player_target {(142,96)}else{(20,30)};
    (y..y+8).flat_map(|row|data[(row*240+x)*4..(row*240+x+24)*4].iter().copied()).collect()
}
#[test]
fn single_move_end_rage_and_defrost_pages_block_contact_and_defer_icon_update() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [true,false] {for cap in [false,true] {for doll in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",40,&[if player {"FLAME_WHEEL"}else{"SPLASH"}])],"RATTATA",40,7);
        b.enemy.moves=vec![(if player {"SPLASH"}else{"FLAME_WHEEL"}.into(),25)];b.obedience.exempt=true;
        for m in [&mut b.player,&mut b.enemy] {m.hp=300;m.max_hp=300;m.held_item=None;}
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        if player {b.player.ability=Some("SHELL_ARMOR".into());b.enemy.ability=Some("ROUGH_SKIN".into());b.enemy_status=StatusCondition::Freeze;b.enemy_rage=true;b.enemy_stages.attack=if cap {6}else{5};b.enemy_sub=u16::from(doll);}
        else {b.enemy.ability=Some("SHELL_ARMOR".into());b.player.ability=Some("ROUGH_SKIN".into());b.player_status=StatusCondition::Freeze;b.player_rage=true;b.player_stages.attack=if cap {6}else{5};b.player_sub=u16::from(doll);}
        b.box_entry=Some(23);b.foe_box_entry=Some(23);
        b.script=b.begin_live_turn(&d,&c,if player {"FLAME_WHEEL"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        assert!(b.execute_deferred_single_step(&d,&c));
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySingleMoveEnd)));
        let rng=(b.rng.state(),b.rng.calls());let input=InputState::new();
        assert_eq!(if player {b.enemy_status}else{b.player_status},StatusCondition::Freeze);
        assert_eq!(if player {b.enemy_stages.attack}else{b.player_stages.attack},if cap {6}else{5});
        b.update(&d,&c,&input);
        if doll {
            assert!(b.pending_single_post.is_none());
            assert_eq!((b.player.hp,b.enemy.hp),(300,300));
            assert_eq!(if player {b.enemy_status}else{b.player_status},StatusCondition::Freeze);
            assert_eq!(if player {b.enemy_stages.attack}else{b.player_stages.attack},if cap {6}else{5});
            continue;
        }
        assert_eq!(if player {b.enemy_stages.attack}else{b.player_stages.attack},6);
        let mut frozen_pixels=None;
        if !cap {
            assert!(b.message.join(" ").contains("rage is building!"));
            assert_eq!(if player {b.enemy_status}else{b.player_status},StatusCondition::Freeze,"defrost must wait for rage page");
            assert_eq!(if player {b.player.hp}else{b.enemy.hp},300);
            single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySingleDefrost)));
            assert_eq!(if player {b.enemy_status}else{b.player_status},StatusCondition::Freeze);
            frozen_pixels=Some(badge(&capture(&mut b,if player {"enemy-rage"}else{"player-rage"}),!player));
            b.update(&d,&c,&input);
        }
        assert!(b.message.join(" ").contains("defrosted!"));
        assert_eq!(if player {b.enemy_status}else{b.player_status},StatusCondition::None);
        assert_eq!(b.healthbox_status(!player),StatusCondition::Freeze,"update icon comes after waitmessage");
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300);
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySingleDamageTail)));
        assert_eq!(b.healthbox_status(!player),StatusCondition::Freeze);
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300,"rough skin cannot run during defrost page");
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
        if let Some(pixels)=&frozen_pixels {
            let drawn=capture(&mut b,if player {"enemy-defrost"}else{"player-defrost"});
            assert_eq!(&badge(&drawn,!player),pixels,"the real healthbox keeps FRZ during defrost wait");
        }
        b.update(&d,&c,&input);
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300,"contact admission does not commit HP before its controller");
        assert_eq!(b.healthbox_status(!player),StatusCondition::None);
        single_test_tick_until(&mut b,&d,&c,|b| b.single_replacement_debug().is_some_and(|r|r["contact"]["phase"]=="Caption"));
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},282);
        if let Some(pixels)=&frozen_pixels {
            let drawn=capture(&mut b,if player {"enemy-contact"}else{"player-contact"});
            assert_ne!(&badge(&drawn,!player),pixels,"update icon removes FRZ after the wait");
        }
    }}}
}
