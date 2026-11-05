use super::*;
#[test]
fn nightmare_and_curse_table_guards_damage_and_awake_clear_match_verbatim_c() {
    let d=Pokedex::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",63,&["SPLASH"])],"PIDGEY",3,7);
    for line in include_str!("../../../tests/fixtures/volatile_residual_original.csv").lines().skip(1) {
        let v:Vec<u16>=line.split(',').map(|s|s.parse().unwrap()).collect();
        for player in [true,false] {
            b.player.hp=v[2];b.player.max_hp=v[1];b.enemy.hp=v[2];b.enemy.max_hp=v[1];
            let status=if v[3]>0 {StatusCondition::Sleep(3)}else {StatusCondition::None};
            b.player_status=status;b.enemy_status=status;b.player_nightmare=v[4]>0;b.enemy_nightmare=v[4]>0;b.player_cursed=v[4]>0;b.enemy_cursed=v[4]>0;
            b.player_sub=31;b.enemy_sub=29;b.bide_phase=1;b.enemy_bide_phase=1;b.bide_stored=23;b.enemy_bide_stored=19;
            let rng=(b.rng.state(),b.rng.calls());let mut steps=Vec::new();
            if v[0]==0 {b.ent_nightmares(player,&mut steps);}else {b.ent_curse(player,&mut steps);}
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},v[2].saturating_sub(v[5]),"{player}/{line}");
            assert_eq!(if v[0]==0 {if player {b.player_nightmare}else {b.enemy_nightmare}}else {if player {b.player_cursed}else {b.enemy_cursed}},v[6]>0);
            assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowText(_))),v[7]>0);
            assert_eq!(steps.iter().any(|s|matches!(s,Step::Faint {..})),v[5]>0 && v[5]>=v[2]);
            assert_eq!((b.player_sub,b.enemy_sub,b.bide_stored,b.enemy_bide_stored),(31,29,23,19));assert_eq!((b.rng.state(),b.rng.calls()),rng);
        }
    }
}
#[test]
fn live_nightmare_then_curse_waits_for_each_data_write_and_stops_after_faint() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();
    for fatal in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",63,&["SPLASH"])],"PIDGEY",3,7);
        b.player.hp=if fatal {20}else {100};b.player.max_hp=180;b.player_status=StatusCondition::Sleep(3);b.player_nightmare=true;b.player_cursed=true;
        b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;b.player.speed=999;b.enemy.speed=1;b.player_taunted=3;
        b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};let mut kinds=Vec::new();let mut last=None;let mut faint=false;
        for _ in 0..2500 {
            if let Some(p)=b.single_residual {
                if last!=Some(p.kind) {kinds.push(p.kind);last=Some(p.kind);}
                assert_eq!(b.player.hp,if p.phase<6 {p.start}else {p.start.saturating_sub(p.damage)});
                assert_eq!(b.player_taunted,3);
                if p.kind==2 {assert_eq!(p.start,55);}
            }
            if b.single_faint.is_some() {faint=true;assert_eq!(kinds,vec![1]);}
            if b.outcome.is_some() || matches!(b.phase,BattlePhase::Menu) {break;}
            b.update(&d,&c,&idle);
        }
        if fatal {assert!(faint);assert_eq!(kinds,vec![1]);assert_eq!(b.player.hp,0);assert_eq!(b.outcome,Some(BattleOutcome::Lost));}
        else {assert!(!faint);assert_eq!(kinds,vec![1,2]);assert_eq!(b.player.hp,10);assert_eq!(b.player_taunted,2);}
    }
}
