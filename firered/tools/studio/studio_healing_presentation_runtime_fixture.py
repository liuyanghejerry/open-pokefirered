"""Frame-by-frame single-battle recovery presentation using saved AI definitions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from studio_multihit_runtime_fixture import SINGLE as BASE
TEST_FILTER='studio_healing_presentation_runtime'
SCOPE='Single-battle authored recovery damage/heal sequencing, both sides, multihits and turn-end bar gating; actual updates and rendered healthbox strips. Doubles presentation not covered.'
SINGLE=BASE[:BASE.index(' #[test]')]+r'''
 use dotzuki_engine::render_config::RenderConfig;
 fn shown(b:&Battle,enemy:bool)->u16{b.hp_anim.filter(|(side,_,_)|*side==enemy).map(|(_,n,_)|n as u16).or(b.hp_show[usize::from(enemy)]).unwrap_or(if enemy{b.enemy.hp}else{b.player.hp})}
 fn check_pixels(b:&mut Battle,want:[u16;2]){
  let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,0));b.draw(&mut actual);
  if let Ok(dir)=std::env::var("STUDIO_HP_FRAME_DIR") {let dir=std::path::Path::new(&dir);std::fs::create_dir_all(dir).unwrap();let mut ppm=b"P6\n240 160\n255\n".to_vec();for pixel in actual.data.chunks_exact(4){ppm.extend_from_slice(&pixel[..3]);}std::fs::write(dir.join(format!("{}-{}-{}-{}.ppm",b.player.moves[0].0,b.script_pos,want[0],want[1])),ppm).unwrap();}
  let (anim,hold)=(b.hp_anim,b.hp_show);b.hp_anim=None;b.hp_show=want.map(Some);
  let mut expected=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,0));b.draw(&mut expected);b.hp_anim=anim;b.hp_show=hold;
  b.hp_anim=None;b.hp_show=[Some(0),Some(0)];let mut empty=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,0));b.draw(&mut empty);b.hp_anim=anim;b.hp_show=hold;
  for (x,y)in[(52,30),(174,89)]{let mut visible=false;for yy in y..y+8{for xx in x..x+48{let i=(yy*240+xx)*4;assert_eq!(&actual.data[i..i+4],&expected.data[i..i+4],"HP bar pixel {xx},{yy}");visible|=actual.data[i..i+4]!=empty.data[i..i+4];}}assert!(visible,"sampled healthbox must be visible and distinguish nonzero HP from empty");}
 }
 fn play(b:&mut Battle,d:&Pokedex,c:&TypeChart,expected:&[(bool,u16,u16)]){
  b.box_entry=Some(23);b.foe_box_entry=Some(23);b.phase=BattlePhase::Resolving{t:0};b.script_pos=0;b.apply_step_text();let mut input=InputState::new();let mut seen=Vec::new();let mut last=usize::MAX;let mut moving=0;
  for frame in 0..10000{
   if let Some(Step::Attack{attacker_is_player,damage,..})=b.script.get(b.script_pos){if *damage>0&&matches!(b.strike,Some(StrikeBeat::Printed))&&b.hp_anim.is_none(){let enemy=*attacker_is_player;let actual=if enemy{b.enemy.hp}else{b.player.hp};assert_eq!(shown(b,enemy),b.strike_hp_endpoint(enemy,actual),"damage bar lands before the recovery step");}}
   if b.script_pos>0{if let Some(Step::HpRecovery{enemy,before,after})=b.script.get(b.script_pos-1){
    let (enemy,before,after)=(*enemy,*before,*after);let value=shown(b,enemy);assert!((before..=after).contains(&value));
    if last!=b.script_pos{last=b.script_pos;assert_eq!(value,before,"recovery begins at its own pre-heal HP");seen.push((enemy,before,after));let boxes=[shown(b,false),shown(b,true)];check_pixels(b,boxes);}
    if b.hp_anim.is_some(){moving+=1;if value>before&&value<after{let boxes=[shown(b,false),shown(b,true)];check_pixels(b,boxes);}let pos=b.script_pos;input.begin_frame();input.press(GbButton::A);b.update(d,c,&input);input.release(GbButton::A);if b.hp_anim.is_some(){assert_eq!(b.script_pos,pos,"input cannot skip an unfinished recovery bar");}continue;}
   }}
   if matches!(b.phase,BattlePhase::Menu){assert_eq!(seen,expected);assert!(moving>0);assert_eq!(shown(b,false),b.player.hp);assert_eq!(shown(b,true),b.enemy.hp);return;}
   input.begin_frame();if frame%2==0{input.press(GbButton::A);}else{input.release(GbButton::A);}b.update(d,c,&input);
  }panic!("recovery presentation stalled at {}",b.script_pos);
 }
 #[test]fn ordinary_hit_damage_lands_before_two_independent_recovery_bars(){let d=Pokedex::load();let c=TypeChart::load();for anim in [true,false]{let mut b=setup(&d,7,"SONIC_BOOM",false);b.player.hp=100;b.enemy.hp=500;b.player.ability=Some("AI_HEAL_DEALT".into());b.enemy.ability=Some("AI_HEAL_TAKEN".into());b.anim_on=anim;b.script=b.plan_turn(&d,&c,"SONIC_BOOM");assert_eq!(b.player.hp,200);assert_eq!(b.enemy.hp,730);let attack=b.script.iter().position(|s|matches!(s,Step::Attack{..})).unwrap();b.script_pos=attack;assert_eq!(b.strike_hp_endpoint(true,b.enemy.hp),480);play(&mut b,&d,&c,&[(true,480,730),(false,100,200)]);}}
 #[test]fn enemy_hit_uses_player_damage_then_enemy_recovery_without_swapping_boxes(){let d=Pokedex::load();let c=TypeChart::load();let mut b=setup(&d,7,"SPLASH",false);b.player.hp=500;b.enemy.hp=100;b.player.ability=Some("AI_HEAL_TAKEN".into());b.enemy.ability=Some("AI_HEAL_DEALT".into());b.enemy.moves=vec![("SONIC_BOOM".into(),20)];b.script=b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,730);assert_eq!(b.enemy.hp,200);play(&mut b,&d,&c,&[(false,480,730),(true,100,200)]);}
 #[test]fn multihit_preserves_damage_endpoints_and_starts_next_hit_after_recovery(){let d=Pokedex::load();let c=TypeChart::load();let mut b=setup(&d,7,"DOUBLE_KICK",false);b.player.hp=100;b.enemy.hp=500;b.player.ability=Some("AI_HEAL_DEALT".into());b.enemy.ability=Some("AI_HEAL_TAKEN".into());let steps=b.plan_turn(&d,&c,"DOUBLE_KICK");let damage=hits(&steps,"DOUBLE_KICK");assert_eq!(damage.len(),2);let a=500-damage[0];let z=a+250-damage[1];let bounds:Vec<_>=steps.iter().filter_map(|s|if let Step::HitBoundary{before,after,..}=s{Some((*before,*after))}else{None}).collect();assert_eq!(bounds[0],([100,500],[100,a]));assert_eq!(bounds[1],([200,a+250],[200,z]));b.script=steps;play(&mut b,&d,&c,&[(true,a,a+250),(false,100,200),(true,z,z+250),(false,200,300)]);}
 #[test]fn turn_end_recovery_has_a_capped_bar_and_finishes_on_live_residual_hp(){let d=Pokedex::load();let c=TypeChart::load();let mut b=setup(&d,7,"SPLASH",false);b.player.hp=975;b.player.ability=Some("AI_HEAL_ALL".into());b.player_status=StatusCondition::Burn;b.script=b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,875);play(&mut b,&d,&c,&[(false,975,1000)]);}
}
'''
DOUBLE=''
SINGLE=SINGLE.replace('mod studio_multihit_runtime','mod '+TEST_FILTER)
