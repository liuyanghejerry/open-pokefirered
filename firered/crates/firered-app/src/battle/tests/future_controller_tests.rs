use super::*;
fn tick(b:&mut Battle,d:&Pokedex,c:&TypeChart) {let mut i=InputState::new();i.press(GbButton::A);b.update(d,c,&i);}
fn until(b:&mut Battle,d:&Pokedex,c:&TypeChart,phase:u8) {
    for _ in 0..2000 {if b.single_future_attack.as_ref().is_some_and(|p|p.phase==phase) {return;}tick(b,d,c);}
    panic!("future phase {phase} not reached");
}
fn board(d:&Pokedex,c:&TypeChart,player:bool,name:&str,max:u16,hp:u16,sub:u16,seed:u32)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,seed);
    b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;b.grants_exp=false;
    for _ in 0..2000 {if matches!(b.phase,BattlePhase::Menu) {break;}tick(&mut b,d,c);}
    assert!(matches!(b.phase,BattlePhase::Menu));
    if player {b.player.hp=hp;b.player.max_hp=max;b.party[0].hp=hp;b.player_sub=sub;b.enemy_stages.accuracy=6;b.player_stages.evasion=-6;}
    else {b.enemy.hp=hp;b.enemy.max_hp=max;b.enemy_sub=sub;b.player_stages.accuracy=6;b.enemy_stages.evasion=-6;}
    b.bide_stored=23;b.enemy_bide_stored=19;
    b.script=vec![Step::ArmSingleFutureAttack(FutureShot {attacker_is_player:!player,turns:0,damage:9,move_name:name.into()})];
    b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();b
}
fn capture(b:&mut Battle,name:&str) {
    if let Ok(dir)=std::env::var("FIRERED_FUTURE_FRAMES") {
        let path=std::path::Path::new(&dir);std::fs::create_dir_all(path).unwrap();
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);fb.save_png(&path.join(format!("{name}.png"))).unwrap();
    }
}
#[test]
fn future_prefix_wait_rng_blink_bar_and_datahp_match_original_callbacks() {
    let d=Pokedex::load();let c=TypeChart::load();
    let blink:Vec<Vec<u32>>=include_str!("../../../tests/fixtures/future_blink_original.csv").lines().map(|l|l.split(',').map(|n|n.parse().unwrap()).collect()).collect();
    let bars:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/future_bar_original.csv").lines().map(|l|l.split(',').map(|n|n.parse().unwrap()).collect()).collect();
    for player in [false,true] {for name in ["FUTURE_SIGHT","DOOM_DESIRE"] {for max in [7,47,48,180,714] {for hp in [max,1] {
        let mut b=board(&d,&c,player,name,max,hp,0,7);let rng=(b.rng.state(),b.rng.calls());
        until(&mut b,&d,&c,1);assert_eq!(b.single_future_attack.as_ref().unwrap().wait,1);
        for n in 2..=64 {tick(&mut b,&d,&c);assert_eq!((b.rng.state(),b.rng.calls()),rng,"no accuracy/spread draws during prefix wait");assert_eq!(b.single_future_attack.as_ref().unwrap().phase,if n==64 {2}else {1});}
        tick(&mut b,&d,&c);assert_eq!(b.single_future_attack.as_ref().unwrap().phase,3);
        if player && name=="FUTURE_SIGHT" && max==180 && hp==max {for _ in 0..18 {tick(&mut b,&d,&c);}capture(&mut b,"landing-movie-old-hp");}
        until(&mut b,&d,&c,5);
        for v in &blink {
            tick(&mut b,&d,&c);let p=b.single_future_attack.as_ref().unwrap();
            assert_eq!(u32::from(p.blink_count),v[1]);assert_eq!(u32::from(p.blink_hidden),v[2]);assert_eq!(u32::from(p.phase==6),v[3]);
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},hp);assert!(b.hp_anim.is_none());
        }
        tick(&mut b,&d,&c);let p=b.single_future_attack.as_ref().unwrap();assert_eq!(p.phase,8);let target=hp.saturating_sub(p.damage);
        let case=bars.iter().find(|v|v[1]==i32::from(max) && v[2]==i32::from(hp) && v[3]==i32::from(target)).unwrap()[0];
        for v in bars.iter().filter(|v|v[0]==case) {
            tick(&mut b,&d,&c);
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},hp,"model waits through native -1 terminal callback");
            assert_eq!((b.bide_stored,b.enemy_bide_stored),(23,19));
            if v[5]>=0 {let bar=&b.hp_native.as_ref().unwrap().1;assert_eq!(bar.current,v[6]);assert_eq!(i32::from(bar.shown),v[7]);assert_eq!(i32::from(bar.pixels()),v[8]);}
            else {assert!(b.hp_anim.is_none());assert_eq!(b.single_future_attack.as_ref().unwrap().phase,9);}
            if player && name=="FUTURE_SIGHT" && max==180 && hp==max && v[4]==3 {capture(&mut b,"bar-moving-model-hp-held");}
        }
        let shots=player && name=="FUTURE_SIGHT" && max==180 && hp==max;
        if shots {capture(&mut b,"bar-terminal-before-datahp");}
        assert!(!b.script.iter().any(|s|matches!(s,Step::Faint {..})));
        tick(&mut b,&d,&c);assert_eq!(b.single_future_attack.as_ref().unwrap().phase,10);assert_eq!(if player {b.player.hp}else {b.enemy.hp},target);
        if player {assert_eq!(b.party[0].hp,target);}
        if shots {capture(&mut b,"datahp-written-before-ack");}
        assert!(!b.script.iter().any(|s|matches!(s,Step::Faint {..})),"no faint until result/ack finishes");
        until(&mut b,&d,&c,16);tick(&mut b,&d,&c);assert!(matches!(b.script[b.script_pos],Step::FinishSingleFutureAttack {..}));
        tick(&mut b,&d,&c);assert_eq!(b.script.iter().any(|s|matches!(s,Step::Faint {..})),target==0);
    }}}}
}
#[test]
fn future_miss_has_original_pause_failed_caption_and_unskippable_wait() {
    let d=Pokedex::load();let c=TypeChart::load();let mut found=false;
    for seed in 1..=100 {
        let mut b=board(&d,&c,true,"DOOM_DESIRE",180,180,7,seed);b.enemy_stages.accuracy=-6;b.player_stages.evasion=6;
        until(&mut b,&d,&c,2);tick(&mut b,&d,&c);
        if b.single_future_attack.as_ref().unwrap().phase!=20 {continue;}
        found=true;let rng=(b.rng.state(),b.rng.calls());
        for n in 1..=32 {tick(&mut b,&d,&c);assert_eq!(b.single_future_attack.as_ref().unwrap().phase,if n==32 {21}else {20});assert_eq!((b.player.hp,b.player_sub),(180,7));assert!(b.move_anim.is_none() && b.hp_anim.is_none());}
        assert_eq!(b.message,vec!["But it failed!"]);until(&mut b,&d,&c,22);
        for n in 2..=64 {tick(&mut b,&d,&c);assert_eq!(b.single_future_attack.as_ref().unwrap().phase,if n==64 {16}else {22});assert_eq!((b.rng.state(),b.rng.calls()),rng);}
        break;
    }
    assert!(found);
}
#[test]
fn future_endure_and_focus_band_survival_follow_result_controllers() {
    let d=Pokedex::load();let c=TypeChart::load();let mut band_saves=0;
    for player in [false,true] {for band in [false,true] {for seed in 1..=30 {
        let mut b=board(&d,&c,player,"FUTURE_SIGHT",180,1,0,seed);
        if band {if player {b.player.held_item=Some("FOCUS_BAND".into());}else {b.enemy.held_item=Some("FOCUS_BAND".into());}}
        else {if player {b.player_endure=true;}else {b.enemy_endure=true;}}
        until(&mut b,&d,&c,2);tick(&mut b,&d,&c);let saved=b.single_future_attack.as_ref().unwrap().survival;
        if band && saved==0 {continue;}assert_eq!(saved,if band {2}else {1});band_saves+=usize::from(band);
        until(&mut b,&d,&c,10);assert_eq!(if player {b.player.hp}else {b.enemy.hp},1);assert_eq!((b.bide_stored,b.enemy_bide_stored),(23,19));
        if band {until(&mut b,&d,&c,17);assert_eq!(b.move_anim.as_ref().unwrap().script_label(),"General_FocusBand");}
        until(&mut b,&d,&c,14);assert_eq!(b.message[1],if band {"using its FOCUS BAND!"}else {"the hit!"});until(&mut b,&d,&c,15);
        for n in 2..=64 {tick(&mut b,&d,&c);assert_eq!(b.single_future_attack.as_ref().unwrap().phase,if n==64 {16}else {15});}
        assert_eq!(if player {b.player.held_item.as_deref()}else {b.enemy.held_item.as_deref()},if band {Some("FOCUS_BAND")}else {None});
    }}}
    assert!(band_saves>0);
}
