use super::*;
fn board(d:&Pokedex,seed:u32)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"DRATINI",63,&["SPLASH"])],"DRATINI",30,seed);
    b.player.hp=180;b.player.max_hp=180;b.enemy.hp=180;b.enemy.max_hp=180;
    b.player.speed=999;b.enemy.speed=1;b.player.held_item=None;b.enemy.held_item=None;b
}
fn status(kind:u16)->StatusCondition {match kind {0=>StatusCondition::None,1|2=>StatusCondition::Poison,3=>StatusCondition::Burn,4=>StatusCondition::Freeze,5=>StatusCondition::Paralysis,_=>StatusCondition::Sleep(3)}}
fn raw(s:StatusCondition,toxic:bool)->u16 {match s {StatusCondition::None=>0,StatusCondition::Poison=>if toxic {128}else {8},StatusCondition::Burn=>16,StatusCondition::Freeze=>32,StatusCondition::Paralysis=>64,StatusCondition::Sleep(n)=>u16::from(n),_=>panic!("primary status")}}
#[test]
fn shed_skin_matches_original_status_word_nightmare_party_and_rng() {
    let d=Pokedex::load();let seeds:Vec<_>=(0..3).map(|roll|(0..100u32).find(|s|{let b=board(&d,*s);let mut rng=b.rng.clone();rng.next(3)==roll}).unwrap()).collect();
    for line in include_str!("../../../tests/fixtures/shed_skin_original.csv").lines().skip(1) {
        let v:Vec<u16>=line.split(',').map(|s|s.parse().unwrap()).collect();
        for player in [true,false] {
            let mut b=board(&d,seeds[v[3] as usize]);let before=status(v[0]);
            let ticks=if v[0]==2 {(v[1]+1).min(15) as u8}else if v[0]==1 {0}else {v[1] as u8};
            if player {b.player_status=before;b.party[0].status=Some(before);b.player_toxic_turns=ticks;b.player_nightmare=v[2]>0;b.player_confusion=3;}
            else {b.enemy_status=before;b.enemy_toxic_turns=ticks;b.enemy_nightmare=v[2]>0;b.enemy_confusion=3;}
            let mut expected=b.rng.clone();if v[9]>0 {expected.next(3);}
            let mut steps=Vec::new();b.ent_shed_skin(player,&mut steps);
            let current=if player {b.player_status}else {b.enemy_status};
            assert_eq!(raw(current,v[0]==2),v[5],"{player}/{line}");
            assert_eq!(if player {b.player_toxic_turns}else {b.enemy_toxic_turns},if v[4]>0 {0}else {ticks});
            assert_eq!(if player {b.player_nightmare}else {b.enemy_nightmare},v[7]>0);
            assert_eq!(if player {b.player_confusion}else {b.enemy_confusion},v[8] as u8);
            if player {assert_eq!(raw(b.party[0].status.unwrap_or(StatusCondition::None),v[0]==2),v[11]);}
            assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
            assert_eq!(!steps.is_empty(),v[4]>0);assert_eq!((b.player.hp,b.enemy.hp),(180,180));
            if v[4]>0 {let mut residual=Vec::new();b.ent_poison_burn(player,&mut residual);assert!(residual.is_empty());assert_eq!((b.player.hp,b.enemy.hp),(180,180));}
        }
    }
}
#[test]
fn stale_toxic_counter_cannot_poison_non_poison_statuses() {
    let d=Pokedex::load();
    for player in [true,false] {for s in [StatusCondition::None,StatusCondition::Burn,StatusCondition::Freeze,StatusCondition::Sleep(3),StatusCondition::Paralysis] {for ticks in 1..=15 {
        let mut b=board(&d,7);if player {b.player_status=s;b.player_toxic_turns=ticks;}else {b.enemy_status=s;b.enemy_toxic_turns=ticks;}
        let mut steps=Vec::new();b.ent_poison_burn(player,&mut steps);
        assert_eq!(if player {b.player.hp}else {b.enemy.hp},if s==StatusCondition::Burn {158}else {180});
        assert_eq!(if player {b.player_toxic_turns}else {b.enemy_toxic_turns},ticks);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::Residual {..})),s==StatusCondition::Burn);
    }}}
}
#[test]
fn live_shed_skin_waits_before_icon_update_and_prevents_same_turn_toxic_damage() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();let mut press=InputState::new();press.press(GbButton::A);
    for player in [true,false] {for old in [StatusCondition::Poison,StatusCondition::Burn,StatusCondition::Freeze,StatusCondition::Paralysis,StatusCondition::Sleep(3)] {for speed in [0,2] {
        let seed=(0..100u32).find(|s|{let b=board(&d,*s);let mut r=b.rng.clone();r.next(3)==0}).unwrap();let mut b=board(&d,seed);b.set_text_speed(speed);
        if player {b.player_status=old;b.party[0].status=Some(old);b.player_toxic_turns=3;b.player_nightmare=true;b.enemy.ability=None;}
        else {b.enemy_status=old;b.enemy_toxic_turns=3;b.enemy_nightmare=true;b.player.ability=None;}
        b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        for _ in 0..100 {if b.single_shed_skin.is_some() {break;}b.update(&d,&c,&idle);}
        assert!(b.single_shed_skin.is_some());assert_eq!(if player {b.player_status}else {b.enemy_status},StatusCondition::None);
        assert_eq!(if player {b.player_toxic_turns}else {b.enemy_toxic_turns},0);assert!(!(if player {b.player_nightmare}else {b.enemy_nightmare}));
        if player {assert_eq!(b.party[0].status,None);}
        assert_eq!(b.message,b.shed_skin_caption(player,old));let mut wait=0;
        for _ in 0..1000 {
            let Some(p)=b.single_shed_skin else {break;};
            assert_eq!(b.healthbox_status(player),if p.phase<3 {old}else {StatusCondition::None});
            assert_eq!((b.player.hp,b.enemy.hp),(180,180));assert!(b.single_residual.is_none());assert!(!b.message_waits_for_a());
            if p.phase==1 {wait+=1;}b.update(&d,&c,&press);
        }
        assert!(b.single_shed_skin.is_none());assert_eq!(wait,B_WAIT_TIME_LONG-1);
        for _ in 0..100 {if matches!(b.phase,BattlePhase::Menu) {break;}b.update(&d,&c,&idle);}
        assert!(matches!(b.phase,BattlePhase::Menu));assert_eq!((b.player.hp,b.enemy.hp),(180,180));
        assert!(!b.script.iter().any(|s|matches!(s,Step::ArmSingleResidual {..})));
    }}}
}
