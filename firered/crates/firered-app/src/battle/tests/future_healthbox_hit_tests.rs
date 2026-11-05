use super::*;
fn tick(b:&mut Battle,d:&Pokedex,c:&TypeChart) {let mut i=InputState::new();i.press(GbButton::A);b.update(d,c,&i);}
fn until(b:&mut Battle,d:&Pokedex,c:&TypeChart,phase:u8) {
    for _ in 0..2000 {if b.single_future_attack.as_ref().is_some_and(|p|p.phase==phase) {return;}tick(b,d,c);}
    panic!("future phase {phase} not reached");
}
fn board(d:&Pokedex,c:&TypeChart,player:bool,sub:u16)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,7);
    for _ in 0..2000 {if matches!(b.phase,BattlePhase::Menu) {break;}tick(&mut b,d,c);}
    assert!(matches!(b.phase,BattlePhase::Menu));
    b.player.hp=180;b.player.max_hp=180;b.enemy.hp=180;b.enemy.max_hp=180;
    if player {b.player_sub=sub;b.player_status=StatusCondition::Poison;b.enemy_stages.accuracy=6;b.player_stages.evasion=-6;}
    else {b.enemy_sub=sub;b.enemy_status=StatusCondition::Poison;b.player_stages.accuracy=6;b.enemy_stages.evasion=-6;}
    b.script=vec![Step::ArmSingleFutureAttack(FutureShot {attacker_is_player:!player,turns:0,damage:9,move_name:"FUTURE_SIGHT".into()})];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();b
}
fn frame(b:&mut Battle)->FrameBuffer {
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);fb
}
fn save(fb:&FrameBuffer,name:&str) {
    if let Ok(dir)=std::env::var("FIRERED_HEALTHBOX_FRAMES") {
        let path=std::path::Path::new(&dir);std::fs::create_dir_all(path).unwrap();fb.save_png(&path.join(format!("{name}.png"))).unwrap();
    }
}
#[test]
fn future_healthbox_original_21_callbacks_run_alongside_blink_and_leave_mon_offsets_unchanged() {
    let d=Pokedex::load();let c=TypeChart::load();let rows:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/future_healthbox_hit_original.csv").lines().map(|l|l.split(',').map(|v|v.parse().unwrap()).collect()).collect();assert_eq!(rows.len(),21);
    for player in [false,true] {for sub in [0,7] {
        let mut b=board(&d,&c,player,sub);until(&mut b,&d,&c,5);
        for v in &rows {
            if v[0]>1 {tick(&mut b,&d,&c);}
            assert_eq!(b.future_healthbox_y(player),v[4]);assert_eq!(b.future_healthbox_y(!player),0);
            assert_eq!(b.single_future_attack.as_ref().unwrap().blink_count,i32::from(v[0]-1) as u8);
            assert_eq!(b.debug_mon_sprite_offsets(),(0,0,0,0),"healthbox effect is not mon translation");
            assert!(b.hp_anim.is_none());assert_eq!((b.player.hp,b.enemy.hp),(180,180));
        }
        assert_eq!(b.future_healthbox_y(player),0);assert_eq!(b.single_future_attack.as_ref().unwrap().phase,5,"healthbox settles before blink completes");
        until(&mut b,&d,&c,6);assert_eq!(b.future_healthbox_y(player),0);
    }}
}
#[test]
fn future_healthbox_art_text_status_and_hp_pixels_move_together_and_other_panel_stays_fixed() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,&c,player,0);until(&mut b,&d,&c,5);
        b.single_future_attack.as_mut().unwrap().phase=4;let baseline=frame(&mut b);b.single_future_attack.as_mut().unwrap().phase=5;
        let prefix=if player {"player"}else {"foe"};save(&baseline,&format!("{prefix}-baseline"));
        for count in [0,1,20] {
            b.single_future_attack.as_mut().unwrap().blink_count=count;
            // Isolate the independently moving healthbox for pixel comparison.
            b.single_future_attack.as_mut().unwrap().blink_hidden=false;
            let dy=b.future_healthbox_y(player);let shown=frame(&mut b);
            let (x0,x1,y0,y1)=if player {(142,222,76,104)}else {(20,100,18,35)};
            for y in y0..y1 {for x in x0..x1 {assert_eq!(shown.get_pixel(x,(y as i32+dy) as u32),baseline.get_pixel(x,y),"complete panel contents x{x} y{y} dy{dy}");}}
            let (x0,x1,y0,y1)=if player {(12,116,14,42)}else {(126,240,72,111)};
            for y in y0..y1 {for x in x0..x1 {assert_eq!(shown.get_pixel(x,y),baseline.get_pixel(x,y),"other panel stays fixed");}}
            // Both battler regions exclude the full transparent healthbox
            // sprite rectangles (opponent extends through screen row45).
            for (x0,x1,y0,y1) in [(0,120,48,112),(140,240,0,70)] {
                for y in y0..y1 {for x in x0..x1 {assert_eq!(shown.get_pixel(x,y),baseline.get_pixel(x,y),"mon region stays fixed x{x} y{y}");}}
            }
            save(&shown,&format!("{prefix}-{}",if count==0 {"down-one"}else if count==1 {"up-one"}else {"settled"}));
        }
    }
}
#[test]
fn invisible_future_target_acknowledges_hit_without_healthbox_effect() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,&c,player,0);
        if player {b.invuln_lock=Some("FLY".into());b.invuln_phase=0;b.enemy_lock_player=1;}
        else {b.enemy_chargeup=Some("DIVE".into());b.player_lock_enemy=1;}
        let mut bar_seen=false;
        for _ in 0..2000 {
            tick(&mut b,&d,&c);assert_eq!(b.future_healthbox_y(player),0);
            if let Some(p)=&b.single_future_attack {assert_ne!(p.phase,5,"invisible target does not enter blink");if p.phase==8 {bar_seen=true;break;}}
        }
        assert!(bar_seen);
    }
}
