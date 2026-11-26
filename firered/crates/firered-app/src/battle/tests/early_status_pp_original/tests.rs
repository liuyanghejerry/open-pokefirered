//! Unregistered Root diagnostic courses; no execution claim. All fixture edits
//! precede first update. Each actor is awake, has positive PP and no Pressure bearer;
//! the original effect scripts all run ppreduce before their status command.
use super::*;
fn course(name:&str,live:bool) {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    let mut b=Battle::new(dex,vec![Mon::new(dex,"SMEARGLE",50,&[name])],"PIDGEY",4,23);
    b.player.ability=None;b.enemy.ability=None;b.enemy_status=StatusCondition::Sleep(5);
    let before=b.player.moves[0].1;assert!(before>0);
    b.script=if live {b.begin_live_turn(dex,&chart,name,true)}else {b.plan_turn(dex,&chart,name)};
    b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
    let mut menu=false;
    for _ in 0..12000 {
        if matches!(b.phase,BattlePhase::Menu) {menu=true;break;}
        assert!(b.outcome.is_none(),"unexpected terminal before PP observation: {name} live={live}");
        b.update(dex,&chart,&InputState::new());
    }
    assert!(menu,"actual status turn did not retire: {name} live={live}");
    assert_eq!(b.player.moves[0].1,before-1,
        "original ppreduce comes before {name}'s status command; live={live}");
}
#[test]fn early_status_wish_eager_pays_original_pp(){course("WISH",false);}
#[test]fn early_status_wish_live_pays_original_pp(){course("WISH",true);}
#[test]fn early_status_ingrain_eager_pays_original_pp(){course("INGRAIN",false);}
#[test]fn early_status_ingrain_live_pays_original_pp(){course("INGRAIN",true);}
#[test]fn early_status_perish_song_eager_pays_original_pp(){course("PERISH_SONG",false);}
#[test]fn early_status_perish_song_live_pays_original_pp(){course("PERISH_SONG",true);}
