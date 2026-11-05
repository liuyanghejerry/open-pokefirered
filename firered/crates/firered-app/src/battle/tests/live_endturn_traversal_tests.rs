use super::*;
#[test]
fn surviving_team_waits_for_poison_faint_before_opponents_item_slot() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",63,&["SPLASH"]),Mon::new(&d,"ODDISH",18,&["SPLASH"])],"PIDGEY",5,7);
    b.player.hp=1;b.player.max_hp=180;b.player_status=StatusCondition::Poison;b.player_sub=31;
    b.enemy.hp=100;b.enemy.max_hp=180;b.enemy_status=StatusCondition::Poison;b.enemy.held_item=Some("LEFTOVERS".into());
    b.player.held_item=None;b.player.ability=None;b.enemy.ability=None;b.player.speed=999;b.enemy.speed=1;
    b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
    let mut faint_seen=false;let mut enemy_seen=false;
    for _ in 0..3000 {
        if b.single_faint.is_some() {faint_seen=true;assert_eq!(b.enemy.hp,100,"opponent's healing cannot precede faint acknowledgement");}
        if let Some(p)=b.single_residual.filter(|p|!p.player) {
            assert!(faint_seen);assert_eq!(p.start,111,"opponent's LEFTOVERS runs only on its own later slot");
            assert_eq!(b.player.hp,0);assert_eq!(b.party[0].hp,0);assert_eq!(b.player_status,StatusCondition::None);enemy_seen=true;break;
        }
        b.update(&d,&c,&idle);
    }
    assert!(faint_seen && enemy_seen);
}
