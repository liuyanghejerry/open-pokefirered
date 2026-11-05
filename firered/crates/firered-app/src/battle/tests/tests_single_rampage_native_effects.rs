use super::*;
fn board(d: &Pokedex, player: bool, name: &str, locked: bool, seed: u32) -> Battle {
    let mut b = Battle::new(d, vec![Mon::new(d, "SNORLAX", 40, &[if player { name } else { "SPLASH" }])], "SNORLAX", 40, seed);
    b.enemy.moves = vec![(if player { "SPLASH" } else { name }.into(), 20)]; b.player.moves[0].1 = 20;
    b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
    b.player.ability=None;b.enemy.ability=None;
    b.player.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];b.enemy.type_ids=b.player.type_ids.clone();
    b.player.speed=if player {999} else {1};b.enemy.speed=if player {1} else {999};
    b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
    if player {b.enemy_status=StatusCondition::Sleep(5);} else {b.player_status=StatusCondition::Sleep(5);}
    if locked {if player {b.player_rampage=2;b.forced_move=Some(name.into());}
        else {b.enemy_rampage=2;b.enemy_forced_move=Some(name.into());}}
    b.rng=EncounterRng::new(seed);b
}
fn prefix(b: &Battle, player: bool, locked: bool) -> EncounterRng {
    let mut rng=b.rng.clone();rng.next(65536);
    if player || !locked {advance_wild_opponent_choice_rng(&mut rng,&[0]);}rng
}
#[test]
fn single_rampage_native_effects_hits_and_continuations() {
    let d=Pokedex::load();let c=TypeChart::load();let mut durations=[false;2];
    for player in [true,false] {for name in ["THRASH","PETAL_DANCE","OUTRAGE"] {
        for locked in [false,true] {for guard in 0..6 {for sample in 0..8u32 {
            let mut b=board(&d,player,name,locked,sample.wrapping_mul(0x9e3779b9));
            if guard==1 {if player {b.enemy_sub=20;} else {b.player_sub=20;}}
            if guard==2 {if player {b.player_sub=20;} else {b.enemy_sub=20;}}
            if guard==3 || guard==5 {if player {b.enemy.hp=1;} else {b.player.hp=1;}}
            if guard==5 {if player {b.enemy_destiny=true;} else {b.player_destiny=true;}}
            if guard==4 {if player {b.enemy.held_item=Some("FOCUS_BAND".into());b.player.held_item=Some("KINGS_ROCK".into());}
                else {b.player.held_item=Some("FOCUS_BAND".into());b.enemy.held_item=Some("KINGS_ROCK".into());}}
            let mut expected=prefix(&b,player,locked);expected.next(100);expected.next(65536);expected.next(16);
            if guard==4 {expected.next(100);}expected.next(100);
            let turns=if locked {2} else {2+expected.next(2) as u8};
            if guard==4 {expected.next(100);}
            b.plan_turn(&d,&c,if player {name} else {"SPLASH"});
            assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"{player}/{name}/{locked}/{guard}/{sample}");
            assert_eq!(if player {b.player_rampage} else {b.enemy_rampage},if guard==3 || guard==5 {turns} else {turns-1},"battle ends before turn-end: {player}/{name}/{locked}/{guard}/{sample}");
            assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},if locked {20} else {19});
            if !locked {durations[(turns-2) as usize]=true;}
            if guard==3 || guard==5 {assert_eq!(if player {b.enemy.hp} else {b.player.hp},0);}
            if guard==5 {assert_eq!(if player {b.player.hp} else {b.enemy.hp},0);}
        }}}
    }}assert_eq!(durations,[true,true]);
}
#[test]
fn single_rampage_native_effects_immunity() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [true,false] {for name in ["THRASH","PETAL_DANCE","OUTRAGE"] {
        for locked in [false,true] {for ghost in [false,true] {if ghost && name!="THRASH" {continue;}
            for seed in 0..8 {
                let mut b=board(&d,player,name,locked,seed);let target=if player {&mut b.enemy} else {&mut b.player};
                target.type_ids=vec![d.type_id(if ghost {"TYPE_GHOST"} else {"TYPE_NORMAL"}).unwrap()];
                target.ability=if ghost {None} else {Some("WONDER_GUARD".into())};target.held_item=Some("FOCUS_BAND".into());
                let mut expected=prefix(&b,player,locked);expected.next(100);expected.next(65536);expected.next(16);expected.next(100);expected.next(100);
                let steps=b.plan_turn(&d,&c,if player {name} else {"SPLASH"});
                assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"{player}/{name}/{locked}/{ghost}/{seed}");
                assert_eq!(if player {b.enemy.hp} else {b.player.hp},5000);
                assert_eq!(if player {b.player_rampage} else {b.enemy_rampage},if locked {1} else {0});
                assert!(!steps.iter().any(|s|matches!(s,Step::ShowText(t) if t.contains("critical hit"))));
                assert!(steps.iter().any(|s|matches!(s,Step::Attack {eff_x10:0,missed:false,..})));
            }
        }}
    }}
}
#[test]
fn single_rampage_native_effects_miss_pp_and_protect() {
    let d=Pokedex::load();let c=TypeChart::load();let mut misses=0;
    for player in [true,false] {for name in ["THRASH","PETAL_DANCE","OUTRAGE"] {
        for locked in [false,true] {for guard in 0..3 {for seed in 0..16 {
            let mut b=board(&d,player,name,locked,seed);
            if guard==0 {if player {b.enemy.moves=vec![("PROTECT".into(),20)];b.enemy_status=StatusCondition::None;}
                else {b.player.moves=vec![("PROTECT".into(),20)];b.player_status=StatusCondition::None;}}
            else if guard==1 {if player {b.enemy_chargeup=Some("FLY".into());}
                else {b.invuln_lock=Some("FLY".into());b.invuln_phase=0;}}
            else {if player {b.player_stages.accuracy=-6;b.enemy_stages.evasion=6;}
                else {b.enemy_stages.accuracy=-6;b.player_stages.evasion=6;}}
            let target=if player {&mut b.enemy} else {&mut b.player};target.ability=Some("PRESSURE".into());
            let steps=b.plan_turn(&d,&c,if player {name} else if guard==0 {"PROTECT"} else {"SPLASH"});
            let missed=steps.iter().any(|s|matches!(s,Step::Attack {move_name,missed:true,..} if move_name==name))
                || steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,t) if t=="protected itself!"));
            if !missed {assert_eq!(guard,2);continue;}misses+=1;
            assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},18);
            assert_eq!(if player {b.player_rampage} else {b.enemy_rampage},if locked && guard!=0 {1} else {0});
        }}}
    }}assert!(misses>300);
}
