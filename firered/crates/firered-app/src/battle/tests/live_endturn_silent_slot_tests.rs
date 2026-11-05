use super::*;
#[test]
fn no_effect_endturn_slots_share_one_invocation_like_original_while_loop() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",63,&["SPLASH"])],"PIDGEY",5,7);
    b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;
    b.player.speed=999;b.enemy.speed=1;b.player_taunted=3;b.enemy_taunted=4;
    b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
    let hp=(b.player.hp,b.enemy.hp);let turn=b.battle_turn;
    b.update(&d,&c,&idle);assert_eq!(b.battle_turn,turn);
    b.update(&d,&c,&idle);assert!(matches!(b.phase,BattlePhase::Menu));assert_eq!(b.battle_turn,turn+1);
    assert_eq!((b.player_taunted,b.enemy_taunted),(2,3));assert_eq!((b.player.hp,b.enemy.hp),hp);
}
